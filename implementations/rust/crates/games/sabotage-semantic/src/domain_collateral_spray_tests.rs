//! P77o sidecar: has the collateral spray at `$4B2F` ever been stimulated
//! naturally?
//!
//! P77l showed that deleting the collateral spray leaves the two deep rides
//! byte-identical, i.e. no fixture ever ran that leg (腿). This module answers
//! the two questions that follow, on the machine side only:
//!
//! 1. does any reachable state arrive at `$4B2F`, and if not which guard turns
//!    it away;
//! 2. where does the ladder stop — the overshoot, the free-fall latch, the
//!    nonzero ground column, or the two fortress exemptions.
//!
//! # The granularity this rig can claim
//!
//! `$4ABE update_paras` is hand-written in `semantic_routines.rs`, so one whole
//! pass (遍) over the eight para slots — landing branch and the nested `$4BCB`
//! and `$4BE0` draws included — runs inside **one** `step()`. The program
//! counter is never observed between `$4ABE` and `$4BC2`, so the finest
//! attribution unit for the spray is "the step entered at `$4ABE`".
//! [`the_pass_is_one_step_so_the_spray_pc_is_never_observed`] pins that limit,
//! and everything else attributes a leg by its **side effects** at that
//! boundary: the ground column, the sound pair, the score, the para records and
//! the page.
//!
//! # The three legs and what each leaves at the boundary
//!
//! | leg | ground column | `$6CD5/$6CD6` | score | bursts | page ink at the boundary |
//! |-----|---------------|----------------|-------|--------|--------------------------|
//! | `$4B6B` SafeLanding | `+1` (`$4B73`) | `0/0` (`$4B6D`,`$4B70`) | `+0` | none | six-row no-chute body at the stop row (P295) |
//! | `$4B4E` NoCollateral | unchanged | `7/0` (`$4B50`,`$4B57`) | `+2` | one | none (P293) |
//! | `$4B2F` Collateral | `-1` (`$4B2F`) | `7/0` (falls through) | `+4` | two | six-row spray body one step lower (P293) |
//!
//! The boundary-ink column is measured, not read off the listing. Two of the
//! three legs leave six rows of `$4BCB` art in the landing column within one
//! `step()` at `$4ABE`: the SafeLanding leg's `$4B76` store sets the draw latch
//! to `$FF` (bit 7 set), so its sprite merge picks the no-chute body over the
//! ten-row chute and lays it at the stop row the record fell to; the Collateral
//! leg's `$4B3D` merge paints the spray body one table step lower. Only the
//! NoCollateral refusal leaves the column alone.
//!
//! The spray leg runs `JSR $5BB8` twice (`$4B44`, `$4B61`) and `JSR $4D36` twice
//! (`$4B4B`, `$4B5A`) because `$4B47` falls through into `$4B4E`: a spray is
//! witnessed three ways at once — a column one unit lower, a score four higher,
//! a sound pair armed with 7.
//!
//! # The rung a fired ride adds
//!
//! Firing arms the latch the quiet rides never saw: [`Census::armed_steps`] shows
//! a step writing `$FF` into a record, [`Census::free_fall_frames`] shows such a
//! record crossing a frame, and [`Census::free_fall_landings`] shows it reaching
//! its stop row - once in sixteen fixed-aim rides, fourteen times across the
//! sweep rides. The latch is therefore not what the game withholds. The spray is
//! refused one rung later: every one of those landings found a zero-height
//! column, `$4B25` turned it away, and `fall_on_pile` stays 0. See
//! [`a_fired_ride_arms_the_latch_once_and_still_never_sprays`] and
//! [`a_sweeping_gun_reaches_the_free_fall_rung_but_still_not_the_spray`].
//!
//! # What this module does **not** do
//!
//! No ride pokes the board to serve the branch: the fixtures are the
//! `boot_quiet_game` rides the rest of the line uses, plus fire-button tapes —
//! a fixed aim and a paddle that sweeps every angle.
//! The two `forced` tests are **positive controls for the instrument** — they
//! wind the state up by hand so the witnesses have to fire — and say nothing
//! about whether the game ever gets there by itself.

use crate::domain_bomb_dispatch_naming_tests::listing_text;
use crate::domain_ground_band_tests::{page_of, ride};
use crate::domain_shrapnel_chain_tests::{para, write_paras};
use crate::domain_shrapnel_draw_tests::{
    arm_call, dark_page, page_bytes, poke_record, step_until, FRAME_ENTRY, GUN_EXPLODING,
    RECORD_SPAN, RETURN_STUB, RNG,
};
use crate::domain_state_family_naming_tests::{listing, Line, Listing};
use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::rules::shrapnel_bitmap;
use sabotage_domain::rules::{shrapnel_hits_para, ShrapnelParaHit};
use sabotage_domain::{
    shrapnel_draw_leg, shrapnel_erase_pass, update_shrapnel_with_page_and_tails, Bcd16,
    DomainSnapshot, Flier, Para, Screen, Shrapnel, ShrapnelPageWorld, ShrapnelTailReport,
    ShrapnelTails, FLIER_SLOTS, SHRAPNEL_SLOTS,
};
use sabotage_domain::{SCORE_FIRST_COLUMN, SCORE_FIRST_ROW, SCORE_GLYPHS, SCORE_GLYPH_ROWS};
use std::collections::{BTreeMap, BTreeSet};

/// `$4ABE update_paras`: one pass (遍) over the eight para slots, and the only
/// step boundary at which the landing branch can be attributed.
const UPDATE_PARAS: u16 = 0x4abe;
/// The pass's own address range: no pc inside it is ever seen at a step
/// boundary, because the whole pass is one step.
const PASS_FIRST: u16 = 0x4abe;
const PASS_LAST: u16 = 0x4bc2;
/// `$4B2F DEC $43E5,X` — the spray leg's own write, the pc in question.
const COLLATERAL_DEC: u16 = 0x4b2f;
/// `$4B25 BEQ $4B4E` — refuses a spray on a flat column.
const GUARD_FLAT: u16 = 0x4b25;
/// `$427A do_updates`: the frame's update fan-out. A fired ride's latch writes
/// become visible at this step boundary, because the fan-out reaches
/// `test_shrp_hit_para $550C` and the boundary cannot show anything finer.
const DO_UPDATES: u16 = 0x427a;
/// `$4B27 CPX #$10` / `$4B2B CPX #$15` — refuse a spray on a fortress edge.
const GUARD_EDGE_LEFT: u16 = 0x4b27;
const GUARD_EDGE_RIGHT: u16 = 0x4b2b;

/// `para_status`/`para_old_status`/`x`/`y`/`old_y`, eight slots at stride `$05`.
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: usize = 5;
const PARA_SLOTS: usize = 8;
const F_STATUS: usize = 0;
const F_OLD_STATUS: usize = 1;
const F_X: usize = 2;
const F_Y: usize = 3;
const F_OLD_Y: usize = 4;
/// `$4AE6` reads a slot as inactive only when `$436D+X` **and** `$436E+X` are
/// both zero, and the landing branch (`$4B16`, `$4B19`) is the only writer of
/// that pair inside a pass.
const PARA_BYTES: usize = PARA_SLOTS * PARA_STRIDE;

/// `ground_height_0 $43E5`, scanned 40 columns wide.
const GROUND_BASE: u16 = 0x43e5;
const GROUND_SCAN: usize = 40;
/// The fortress block: `init_game` writes `$43F5`=3, `$43F6..$43F9`=4 and
/// `$43FA`=3 (`$5D6A..$5D80`) **after** its zeroing loop `$5D5F..$5D68`, so
/// ground columns 16..=21 — the same address family as `$43E5+16..$43E5+21` —
/// start at 3/4/4/4/4/3.
const FORTRESS_FIRST: usize = 16;
const FORTRESS_LAST: usize = 21;
const EXEMPT_LEFT: u8 = 0x10;
const EXEMPT_RIGHT: u8 = 0x15;

/// `$5C12` draws the scoreboard's four BCD digits at columns
/// [`SCORE_FIRST_COLUMN`]..=its third neighbour, rows 180..=186
/// ([`SCORE_FIRST_ROW`]); the rightmost is the units — the column the
/// `$5C47`-`$5C4D` leading-zero suppression never spares. P297: the forced
/// board scores 0, so the $85 leg's score adds leave `glyph(0) ^ glyph(4)`
/// in those rows at column 20 — see the sweep witness.
const SCORE_UNITS_COLUMN: u8 = SCORE_FIRST_COLUMN + 3;

/// `$5C9D + digit * 8`: the machine's digit-glyph table stride — seven glyph
/// rows, then a pad byte that is code.
const SCORE_GLYPH_STRIDE: usize = 8;

/// `$42EB`/`$42EC`: the current score, packed BCD (lo = units/tens,
/// hi = hundreds/thousands). P298 pokes controlled states before a forced pass
/// — the same instrument move `force_one_pass` makes on the para records, and
/// the seed the para-gate tests already use.
const CUR_SCORE_LO: u16 = 0x42eb;
const CUR_SCORE_HI: u16 = 0x42ec;

/// `$4D4A para_stop_row`: 12 landing rows (`$B4..$7D`, five rows per height
/// unit), then `$4D56` holds an unrelated bit-mask table.
const STOP_ROW_TABLE: u16 = 0x4d4a;
const STOP_ROW_LANDING: usize = 12;
const STOP_ROW_SCAN: usize = 40;
const LANDING_ROWS: [u8; STOP_ROW_LANDING] = [
    0xb4, 0xaf, 0xaa, 0xa5, 0xa0, 0x9b, 0x96, 0x91, 0x8c, 0x87, 0x82, 0x7d,
];
/// `$460C para_fall_dist`: the byte `drop_para` hands a fresh record
/// (`$4587`/`$458A`), indexed by a difficulty byte.
const FALL_DIST_TABLE: u16 = 0x460c;
const FALL_DIST_ENTRIES: usize = 8;
const FALL_DIST_BYTES: [u8; FALL_DIST_ENTRIES] = [0x85, 0x89, 0x8e, 0x93, 0x97, 0x9c, 0xa1, 0xa5];

const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
/// The permanent free-fall latch. `check_fall_hit` stores it into **another**
/// slot at `$4D1F`; `test_shrp_hit_para $550C` stores it into the slot whose
/// chute was hit. `$4AF5`/`$4AF7` refuse to decrement `$FF`, so such a record
/// drops `$03` rows per frame for the rest of its life — the only way a record
/// can still be falling free when it reaches its stop row.
const FREE_FALL: u8 = 0xff;
/// Rows a plain `$460C` latch stays negative for: `$A5 - $7F` frames.
const LONGEST_FREE_FALL_FRAMES: u16 = 0xa5 - 0x7f;
/// Rows one free-fall frame adds (`$4AFC..$4AFF`).
const FREE_FALL_RATE: u16 = 3;

/// HIRES page window, as in the page sweeps.
const PAGE: usize = 0x2000;
/// `$4D5E`/`$4E1E`, the ROM's own row table.
const ROW_HI_TABLE: u16 = 0x4d5e;
const ROW_LO_TABLE: u16 = 0x4e1e;
/// The six bytes `$4BCB` paints down one page column, top row first: `$4BCB`
/// skips four rows (`INX` x 4), XORs `$08`, then falls into `$4C32`, whose
/// stores are `$3E`, `$5D`, `$1C`, `$14`, `$22`. Both arms of the `$7E` test at
/// `$4C48` paint these same six rows — `$7E` decides only whether
/// `check_fall_hit` runs, never the art.
const BODY_MASK: [u8; 6] = [0x08, 0x3e, 0x5d, 0x1c, 0x14, 0x22];
/// Rows `$4BCB` reaches from a row latch: its four leading `INX`.
const BODY_HEAD_ROWS: u8 = 4;

/// The fixtures the deep sweeps ride.
const SEEDS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Frames per seed for the pinned census: 900 clears both deep lives (seed 7
/// runs 822 frames, seed 0 runs 864) and rides on past them.
const DEEP_FRAMES: u32 = 900;
/// Frames for the fire tapes; a fired ride dies sooner, so the count is the cap.
const FIRE_FRAMES: u32 = 900;

/// The two ROM tables this module reads, taken from a live board.
#[derive(Clone, Debug)]
struct Tables {
    /// `$4D4A + i`, [`STOP_ROW_SCAN`] bytes; the first [`STOP_ROW_LANDING`] are
    /// landing rows.
    stop_row: Vec<u8>,
    /// `$460C + i`, [`FALL_DIST_ENTRIES`] bytes.
    fall_dist: Vec<u8>,
}

fn read_tables(m: &SemanticMachine) -> Tables {
    Tables {
        stop_row: (0..STOP_ROW_SCAN as u16)
            .map(|i| m.peek(STOP_ROW_TABLE + i))
            .collect(),
        fall_dist: (0..FALL_DIST_ENTRIES as u16)
            .map(|i| m.peek(FALL_DIST_TABLE + i))
            .collect(),
    }
}

/// The row base the ROM itself uses.
fn line(m: &SemanticMachine, row: u8) -> u16 {
    let hi = u16::from(m.peek(ROW_HI_TABLE + u16::from(row)));
    let lo = u16::from(m.peek(ROW_LO_TABLE + u16::from(row)));
    (hi << 8) | lo
}

/// Everything a pass can read and the landing branch can write, captured at one
/// step boundary.
#[derive(Clone, Debug)]
struct Edge {
    /// Flattened para records: `slot * 5 + field`.
    records: Vec<u8>,
    ground: Vec<u8>,
    sound: [u8; 2],
    /// `current_score()`, BCD decoded.
    score: u32,
    rng: [u8; 2],
}

fn read_edge(m: &SemanticMachine) -> Edge {
    Edge {
        records: (0..PARA_BYTES as u16)
            .map(|i| m.peek(PARA_BASE + i))
            .collect(),
        ground: (0..GROUND_SCAN as u16)
            .map(|i| m.peek(GROUND_BASE + i))
            .collect(),
        sound: [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        score: m.current_score(),
        rng: [m.peek(RNG_LO), m.peek(RNG_HI)],
    }
}

impl Edge {
    fn field(&self, slot: usize, field: usize) -> u8 {
        self.records[slot * PARA_STRIDE + field]
    }
    fn height(&self, column: u8) -> u8 {
        self.ground[usize::from(column) % GROUND_SCAN]
    }
    /// Slots carrying a live record.
    fn alive(&self) -> Vec<usize> {
        (0..PARA_SLOTS)
            .filter(|s| self.field(*s, F_STATUS) != 0 || self.field(*s, F_OLD_STATUS) != 0)
            .collect()
    }
    /// Slots whose status byte is the permanent free-fall latch.
    fn free_falling(&self) -> Vec<usize> {
        (0..PARA_SLOTS)
            .filter(|s| self.field(*s, F_STATUS) == FREE_FALL)
            .collect()
    }
}

/// Which leg a landing took, named with the address of the branch that ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leg {
    /// `$4B6B`: the chute was open, the column gains one unit of height.
    SafeLanding,
    /// `$4B4E`: free fall, but a spray guard refused it.
    NoCollateral,
    /// `$4B2F`: free fall onto a pile, outside the fortress edges.
    Collateral,
}

impl Leg {
    fn name(self) -> &'static str {
        match self {
            Leg::SafeLanding => "$4B6B SafeLanding",
            Leg::NoCollateral => "$4B4E NoCollateral",
            Leg::Collateral => "$4B2F Collateral",
        }
    }
    /// What the leg's `JSR $5BB8` calls add to the score.
    fn score(self) -> u32 {
        match self {
            Leg::SafeLanding => 0,
            Leg::NoCollateral => 2,
            Leg::Collateral => 4,
        }
    }
}

/// One landing, read off the two edges of a pass.
#[derive(Clone, Debug)]
struct Landing {
    slot: usize,
    column: u8,
    /// The latched pre-motion status `$79` (`$4ADE`), which decides the leg.
    entry_status: u8,
    y_before: u8,
    y_after: u8,
    height_before: u8,
    height_after: u8,
    /// `$4D4A[height_before]`, while the height is inside the landing rows.
    stop_row: Option<u8>,
    leg: Leg,
    /// For a refused free-fall landing: the guard that refused it.
    refused_at: Option<u16>,
}

/// What one pass (遍) did, as read from its two edges.
#[derive(Clone, Debug, Default)]
struct Pass {
    landings: Vec<Landing>,
    /// Records that went to `$FF` during the pass, as `(column, y on entry)`:
    /// inside `$4ABE` the only writer of that byte is `check_fall_hit $4D1F`,
    /// and `$4D1F` stores it into a **different** slot than the one that was
    /// drawn, which is why the instrument reports the column, not the slot.
    armed: Vec<(u8, u8)>,
    visits: usize,
    /// Alive slots whose latched status had bit7 set.
    free_fall_visits: usize,
    /// Of those, the ones still **above** their column's stop row after the
    /// motion, and the ones whose column was too high to answer.
    free_fall_above_stop: usize,
    free_fall_off_table: usize,
    /// Rows still to fall for the closest such slot.
    closest_margin: Option<u16>,
    score_delta: u32,
    sound_after: [u8; 2],
    ground_deltas: Vec<(u8, i16)>,
    /// The RNG word on either side of the pass: every burst spends it.
    rng_before: [u8; 2],
    rng_after: [u8; 2],
}

/// Attribute one pass from its two edges.
///
/// The status/height readings are the pass's own inputs only for the **first**
/// slot of the loop: a slot later in the pass sees whatever an earlier slot's
/// leg wrote (`$4B73`/`$4B2F`), and the pass-entry edge cannot show that. The
/// leg attribution below is checked against the machine's own score, sound and
/// ground deltas on every pass, which is what keeps the shortcut honest.
fn classify(pre: &Edge, post: &Edge, tables: &Tables) -> Pass {
    let mut pass = Pass {
        score_delta: post.score.wrapping_sub(pre.score),
        sound_after: post.sound,
        rng_before: pre.rng,
        rng_after: post.rng,
        ground_deltas: (0..GROUND_SCAN)
            .filter_map(|c| {
                let delta = i16::from(post.ground[c]) - i16::from(pre.ground[c]);
                (delta != 0).then(|| (u8::try_from(c).expect("column fits a byte"), delta))
            })
            .collect(),
        ..Pass::default()
    };
    for slot in 0..PARA_SLOTS {
        let entry = pre.field(slot, F_STATUS);
        if entry == 0 {
            continue;
        }
        pass.visits += 1;
        let free_fall = entry & 0x80 != 0;
        if free_fall {
            pass.free_fall_visits += 1;
        }
        let column = pre.field(slot, F_X);
        if entry != FREE_FALL && post.field(slot, F_STATUS) == FREE_FALL {
            pass.armed.push((column, pre.field(slot, F_Y)));
        }
        // $4B16/$4B19 clear both status bytes; nothing else in the pass does.
        let landed = post.field(slot, F_STATUS) == 0 && post.field(slot, F_OLD_STATUS) == 0;
        let height_before = pre.height(column);
        let stop_row = (usize::from(height_before) < STOP_ROW_LANDING)
            .then(|| tables.stop_row[usize::from(height_before)]);
        if !landed {
            if free_fall {
                match stop_row {
                    None => pass.free_fall_off_table += 1,
                    Some(row) => {
                        if u16::from(row) >= u16::from(post.field(slot, F_Y)) {
                            pass.free_fall_above_stop += 1;
                            let margin = u16::from(row) - u16::from(post.field(slot, F_Y));
                            pass.closest_margin =
                                Some(pass.closest_margin.map_or(margin, |m| m.min(margin)));
                        }
                    }
                }
            }
            continue;
        }
        let (leg, refused_at) = if !free_fall {
            (Leg::SafeLanding, None)
        } else if height_before == 0 {
            (Leg::NoCollateral, Some(GUARD_FLAT))
        } else if column == EXEMPT_LEFT {
            (Leg::NoCollateral, Some(GUARD_EDGE_LEFT))
        } else if column == EXEMPT_RIGHT {
            (Leg::NoCollateral, Some(GUARD_EDGE_RIGHT))
        } else {
            (Leg::Collateral, None)
        };
        pass.landings.push(Landing {
            slot,
            column,
            entry_status: entry,
            y_before: pre.field(slot, F_Y),
            y_after: post.field(slot, F_Y),
            height_before,
            height_after: post.height(column),
            stop_row,
            leg,
            refused_at,
        });
    }
    pass
}

/// The stimulus a ride applies to the machine.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tape {
    /// Nothing at all — the fixture every other module rides.
    Quiet,
    /// Paddle 0 parked at `aim`, paddle button 0 held `on` frames out of every
    /// `period`. Firing is the game's own verb; no board byte is touched.
    Fire { aim: f64, on: u32, period: u32 },
    /// The same fire duty while paddle 0 sweeps a full period every `sweep`
    /// frames, i.e. the gun covers every angle instead of one.
    Sweep { on: u32, period: u32, sweep: f64 },
}

/// The census ladder. Every rung is a guard on the road to `$4B2F` and implies
/// the rung before it.
#[derive(Clone, Debug, Default)]
struct Census {
    /// Frames run (a ride stops early when the game reaches `KEYLOOP`).
    frames: u32,
    /// Rides folded into this census.
    rides: u32,
    /// pc the ride ended at. Only meaningful on a single ride; [`Census::merge`]
    /// does not carry it across seeds.
    end_pc: u16,
    /// `$4ABE` steps seen.
    passes: u32,
    /// Slots alive at pass entry.
    visits: u32,
    /// Alive slots with the free-fall latch set (bit7 of `$79`).
    free_fall_visits: u32,
    /// Free-fall slots still above their column's stop row after the motion.
    free_fall_above_stop: u32,
    /// Free-fall slots whose column height sat past the landing table.
    free_fall_off_table: u32,
    /// Rows the closest non-landing free-fall visit still had to fall before its
    /// column's stop row. `None` until a visit can answer.
    ff_closest_rows: Option<u16>,
    /// Landings: both status bytes cleared by `$4B16`/`$4B19`.
    landings: u32,
    /// Landings whose latched status had bit7 set.
    free_fall_landings: u32,
    safe: u32,
    no_collateral: u32,
    /// Free-fall landings that found a nonzero column, fortress edges included.
    fall_on_pile: u32,
    /// ... and stood off columns 16/21: the spray leg ran.
    collateral: u32,
    /// `$FF` written into a record during a pass (`check_fall_hit $4D1F`).
    armed: u32,
    /// One line per in-pass `$FF` write, for the print probes.
    arm_notes: Vec<String>,
    /// Frame boundaries carrying a live `$FF` record.
    free_fall_frames: u32,
    /// Frame boundaries at which a shell record was still alive: the non-empty
    /// witness that a fire or sweep tape actually launched something.
    shells_alive_frames: u32,
    /// Narrowest and widest gun angle the tape reached, so a sweep tape can
    /// show that the aim was not the reason a spray is missing.
    gun_angle_min: Option<u8>,
    gun_angle_max: Option<u8>,
    /// Passes whose score delta matched the legs' own arithmetic.
    score_matches: u32,
    score_mismatches: u32,
    max_height: u8,
    /// Step-boundary pcs seen inside `$4ABE..$4BC2`.
    pass_pcs: BTreeSet<u16>,
    /// Entry pc of every step that wrote the permanent latch into a para record.
    /// Empty on a quiet ride; a fired ride fills it with `$427A do_updates`, and a
    /// sweeping gun adds `$5EAC`, the shell-hit tails that carry the same chute
    /// hit test. This is how the module names who arms a record.
    armed_steps: BTreeSet<u16>,
    /// Free-fall landings, one line each, for the print probes.
    notes: Vec<String>,
    /// Every pass that landed something, with its witnesses side by side.
    witnesses: Vec<String>,
}

impl Census {
    fn merge(&mut self, other: &Census) {
        self.frames += other.frames;
        self.rides += 1;
        self.passes += other.passes;
        self.visits += other.visits;
        self.free_fall_visits += other.free_fall_visits;
        self.free_fall_above_stop += other.free_fall_above_stop;
        self.free_fall_off_table += other.free_fall_off_table;
        self.ff_closest_rows = match (self.ff_closest_rows, other.ff_closest_rows) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.landings += other.landings;
        self.free_fall_landings += other.free_fall_landings;
        self.safe += other.safe;
        self.no_collateral += other.no_collateral;
        self.fall_on_pile += other.fall_on_pile;
        self.collateral += other.collateral;
        self.armed += other.armed;
        for line in &other.arm_notes {
            if self.arm_notes.len() < 40 {
                self.arm_notes.push(line.clone());
            }
        }
        self.free_fall_frames += other.free_fall_frames;
        self.shells_alive_frames += other.shells_alive_frames;
        self.gun_angle_min = match (self.gun_angle_min, other.gun_angle_min) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.gun_angle_max = match (self.gun_angle_max, other.gun_angle_max) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        self.score_matches += other.score_matches;
        self.score_mismatches += other.score_mismatches;
        self.max_height = self.max_height.max(other.max_height);
        self.pass_pcs.extend(other.pass_pcs.iter().copied());
        self.armed_steps.extend(other.armed_steps.iter().copied());
        for line in &other.witnesses {
            if self.witnesses.len() < 40 {
                self.witnesses.push(line.clone());
            }
        }
    }

    fn summary(&self) -> String {
        format!(
            "rides {} frames {} end {:04X} passes {} visits {} ff_visits {} ff_above_stop {} ff_off_table {} closest_margin {} landings {} ff_landings {} [safe {} no_collateral {} spray {}] fall_on_pile {} armed_ff {} ff_frames {} shells_alive {} gun_angle {:02X}..{:02X} score_witness {}/{} max_height {} pass_pcs {:04X?} armed_pcs {:04X?}",
            self.rides,
            self.frames,
            self.end_pc,
            self.passes,
            self.visits,
            self.free_fall_visits,
            self.free_fall_above_stop,
            self.free_fall_off_table,
            self.ff_closest_rows.map_or_else(|| "-".to_string(), |m| m.to_string()),
            self.landings,
            self.free_fall_landings,
            self.safe,
            self.no_collateral,
            self.collateral,
            self.fall_on_pile,
            self.armed,
            self.free_fall_frames,
            self.shells_alive_frames,
            self.gun_angle_min.unwrap_or(0),
            self.gun_angle_max.unwrap_or(0),
            self.score_matches,
            self.score_matches + self.score_mismatches,
            self.max_height,
            self.pass_pcs,
            self.armed_steps,
        )
    }
}

/// Seed the RNG the way the rig's `ride` does, so a machine-only ride follows
/// the same trajectory; [`a_machine_only_ride_follows_the_rig`] is the witness
/// that this copy has not drifted.
fn seed_rng(m: &mut SemanticMachine, seed: u32) {
    m.poke(RNG_LO, (seed.wrapping_mul(0x21).wrapping_add(0x13)) as u8);
    m.poke(RNG_HI, (seed.wrapping_mul(0x5f).wrapping_add(0x7b)) as u8);
}

/// Ride `frames` machine frames, running [`classify`] over every `$4ABE` pass.
///
/// The domain is deliberately absent: it is a read-only projection, and
/// [`a_machine_only_ride_follows_the_rig`] shows the two agree byte for byte,
/// which is what licenses running the census without it.
fn ride_census(seed: u32, frames: u32, tape: Tape) -> Census {
    let mut m = boot_quiet_game(seed);
    seed_rng(&mut m, seed);
    let tables = read_tables(&m);
    let mut census = Census::default();
    for frame in 0..frames {
        match tape {
            Tape::Quiet => {}
            Tape::Fire { aim, on, period } => {
                m.set_paddle(0, aim);
                m.button_down(0, frame % period < on);
            }
            Tape::Sweep { on, period, sweep } => {
                let phase = std::f64::consts::TAU * f64::from(frame) / sweep;
                m.set_paddle(0, 0.5 + 0.45 * phase.sin());
                m.button_down(0, frame % period < on);
            }
        }
        run_frame_census(&mut m, &tables, &mut census, frame);
        census.frames += 1;
        let edge = read_edge(&m);
        census.free_fall_frames += u32::from(!edge.free_falling().is_empty());
        census.max_height = census
            .max_height
            .max(edge.ground.iter().copied().max().unwrap_or(0));
        let snap = m.domain_snapshot();
        census.shells_alive_frames += u32::from(snap.shells.iter().any(|s| s.is_active()));
        let angle = snap.current_gun_angle;
        census.gun_angle_min = Some(census.gun_angle_min.map_or(angle, |a| a.min(angle)));
        census.gun_angle_max = Some(census.gun_angle_max.map_or(angle, |a| a.max(angle)));
        if census.end_pc != MAIN {
            break;
        }
    }
    census
}

/// The eight para status bytes: all this tracking needs to see a latch appear.
fn read_status(m: &SemanticMachine) -> [u8; PARA_SLOTS] {
    let mut out = [0u8; PARA_SLOTS];
    for (slot, value) in out.iter_mut().enumerate() {
        *value = m.peek(PARA_BASE + (slot * PARA_STRIDE) as u16);
    }
    out
}

/// One machine frame, stepped by hand so every pass can be attributed.
fn run_frame_census(m: &mut SemanticMachine, tables: &Tables, census: &mut Census, frame: u32) {
    let mut steps = 0u64;
    loop {
        let entered_at = m.cpu.pc;
        if (PASS_FIRST..=PASS_LAST).contains(&entered_at) {
            census.pass_pcs.insert(entered_at);
        }
        let status_before = read_status(m);
        if entered_at == UPDATE_PARAS {
            let pre = read_edge(m);
            m.step();
            let post = read_edge(m);
            record_pass(census, &classify(&pre, &post, tables), frame);
        } else {
            m.step();
        }
        let status_after = read_status(m);
        for slot in 0..PARA_SLOTS {
            if status_after[slot] == FREE_FALL && status_before[slot] != FREE_FALL {
                census.armed_steps.insert(entered_at);
            }
        }
        steps += 1;
        census.end_pc = m.cpu.pc;
        if m.cpu.pc == MAIN || m.cpu.pc == KEYLOOP || steps >= 400_000 {
            return;
        }
    }
}

fn record_pass(census: &mut Census, pass: &Pass, frame: u32) {
    census.passes += 1;
    if !pass.landings.is_empty() {
        let legs = pass
            .landings
            .iter()
            .map(|l| format!("{}@{}", l.leg.name(), l.column))
            .collect::<Vec<_>>()
            .join(",");
        census.witnesses.push(format!(
            "f{frame} legs {legs} score +{} sound {:02X}/{:02X} ground {:?} rng {:02X}{:02X}->{:02X}{:02X}",
            pass.score_delta,
            pass.sound_after[0],
            pass.sound_after[1],
            pass.ground_deltas,
            pass.rng_before[0],
            pass.rng_before[1],
            pass.rng_after[0],
            pass.rng_after[1],
        ));
    }
    census.visits += pass.visits as u32;
    census.free_fall_visits += pass.free_fall_visits as u32;
    census.free_fall_above_stop += pass.free_fall_above_stop as u32;
    census.free_fall_off_table += pass.free_fall_off_table as u32;
    census.ff_closest_rows = match (census.ff_closest_rows, pass.closest_margin) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    census.armed += pass.armed.len() as u32;
    for (column, y) in &pass.armed {
        if census.arm_notes.len() < 40 {
            census.arm_notes.push(format!(
                "f{frame} $FF armed in-pass at col {column} y {y} (check_fall_hit $4D1F)"
            ));
        }
    }
    let predicted: u32 = pass.landings.iter().map(|l| l.leg.score()).sum();
    if predicted == pass.score_delta {
        census.score_matches += 1;
    } else {
        census.score_mismatches += 1;
    }
    for landing in &pass.landings {
        census.landings += 1;
        if landing.entry_status & 0x80 != 0 {
            census.free_fall_landings += 1;
        }
        match landing.leg {
            Leg::SafeLanding => census.safe += 1,
            Leg::NoCollateral => {
                census.no_collateral += 1;
                if landing.height_before != 0 {
                    census.fall_on_pile += 1;
                }
            }
            Leg::Collateral => {
                census.collateral += 1;
                census.fall_on_pile += 1;
            }
        }
        if landing.entry_status & 0x80 != 0 && census.notes.len() < 60 {
            census.notes.push(format!(
                "f{frame} slot {} col {} status {:02X} y {}->{} stop {:?} height {}->{} leg {} refused {}",
                landing.slot,
                landing.column,
                landing.entry_status,
                landing.y_before,
                landing.y_after,
                landing.stop_row,
                landing.height_before,
                landing.height_after,
                landing.leg.name(),
                landing
                    .refused_at
                    .map_or_else(|| "-".to_string(), |pc| format!("{pc:04X}")),
            ));
        }
    }
}

/// Rows the `$4BCB` body occupies for a spray at `height_before`: `$4B32`/`$4B33`
/// index the table with the **pre-decrement** height minus one — `DEC $43E5,X`
/// is a memory read-modify-write and leaves `A` holding what `$4B22` loaded —
/// and `$4BCB`'s four `INX` shift the paint down.
fn spray_rows(tables: &Tables, height_before: u8) -> Option<(u8, u8)> {
    let index = height_before.checked_sub(1)?;
    let row = tables.stop_row.get(usize::from(index)).copied()?;
    Some((row + BODY_HEAD_ROWS, row + BODY_HEAD_ROWS + 5))
}

/// Rows the record's own new-position paint occupies: `$4B9D LDX $7D`, and
/// `$7D` was clamped to the stop row at `$4B12`.
fn body_rows(latch: u8) -> (u8, u8) {
    (latch + BODY_HEAD_ROWS, latch + BODY_HEAD_ROWS + 5)
}

/// The page's XOR mask for one byte column over rows `lo..=hi`, against the page
/// as it was before the pass.
fn column_mask(m: &SemanticMachine, before: &[u8], lo: u8, hi: u8, column: u8) -> Vec<(u8, u8)> {
    let ram = m.ram();
    (lo..=hi)
        .map(|row| {
            let addr = usize::from(line(m, row)) + usize::from(column);
            (row, before[addr - PAGE] ^ ram[addr])
        })
        .collect()
}

/// Park the board on a frame whose eight para records are all empty, so a forced
/// pass has exactly one writer.
fn empty_board_frame(seed: u32, limit: u32) -> SemanticMachine {
    let mut m = boot_quiet_game(seed);
    seed_rng(&mut m, seed);
    for _ in 0..limit {
        if read_edge(&m).alive().is_empty() {
            return m;
        }
        assert_eq!(m.run_frame(400_000), MAIN, "the ride left the main loop");
    }
    panic!("no empty para board inside {limit} frames of seed {seed}");
}

/// Wind the board up so one pass must take the leg a record at `column`/`height`
/// takes with `status`, then run exactly that pass. Returns the page as it was on
/// entry and the pass report. The seed puts the record one row past its stop row
/// after the first motion: a countdown (`$85` style) falls three rows, so it
/// seeds `stop_row - 2` (saturating — P293: height 12's `$01` stop row wrapped
/// to 255 in `u8`); a chute falls one row, so it seeds `stop_row` itself and
/// lands within the same pass (P295).
fn force_one_pass(m: &mut SemanticMachine, column: u8, height: u8, status: u8) -> (Vec<u8>, Pass) {
    let tables = read_tables(m);
    for index in 0..PARA_BYTES as u16 {
        m.poke(PARA_BASE + index, 0);
    }
    let stop_row = tables.stop_row[usize::from(height)];
    m.poke(GROUND_BASE + u16::from(column), height);
    m.poke(PARA_BASE + F_STATUS as u16, status);
    m.poke(PARA_BASE + F_X as u16, column);
    let seed_y = if (status as i8) > 0 {
        stop_row
    } else {
        stop_row.saturating_sub(2)
    };
    m.poke(PARA_BASE + F_Y as u16, seed_y);
    m.poke(PARA_BASE + F_OLD_Y as u16, seed_y);
    let pre = read_edge(m);
    let before = page_of(m);
    run_the_pass(m);
    let post = read_edge(m);
    (before, classify(&pre, &post, &tables))
}

/// Enter `$4ABE` the way a `JSR` would. One `step()` is the whole pass, which is
/// the granularity claim of this module.
fn run_the_pass(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, 0xfe);
    m.poke(0x01ff, 0x02);
    m.cpu.pc = UPDATE_PARAS;
    m.step();
    assert_eq!(
        m.cpu.pc, 0x02ff,
        "the pass did not return where it was sent"
    );
}

/// The pinned shape of a census: every rung at once, so a change anywhere in the
/// ladder shows up as a named diff instead of a magic number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct Counts {
    frames: u32,
    passes: u32,
    visits: u32,
    ff_visits: u32,
    ff_above_stop: u32,
    ff_off_table: u32,
    landings: u32,
    ff_landings: u32,
    safe: u32,
    no_collateral: u32,
    fall_on_pile: u32,
    collateral: u32,
    armed: u32,
    ff_frames: u32,
    score_mismatches: u32,
    max_height: u8,
}

fn counts(c: &Census) -> Counts {
    Counts {
        frames: c.frames,
        passes: c.passes,
        visits: c.visits,
        ff_visits: c.free_fall_visits,
        ff_above_stop: c.free_fall_above_stop,
        ff_off_table: c.free_fall_off_table,
        landings: c.landings,
        ff_landings: c.free_fall_landings,
        safe: c.safe,
        no_collateral: c.no_collateral,
        fall_on_pile: c.fall_on_pile,
        collateral: c.collateral,
        armed: c.armed,
        ff_frames: c.free_fall_frames,
        score_mismatches: c.score_mismatches,
        max_height: c.max_height,
    }
}

/// The quiet ladder, measured on [`SEEDS`] x [`DEEP_FRAMES`] with [`Tape::Quiet`].
/// Alive up to the landing rung (41 landings and 276 free-fall visits over eight
/// deep rides) and dead from the free-fall landing onward.
const QUIET_DEEP: Counts = Counts {
    frames: 6226,
    passes: 6226,
    visits: 6504,
    ff_visits: 276,
    ff_above_stop: 276,
    ff_off_table: 0,
    landings: 41,
    ff_landings: 0,
    safe: 41,
    no_collateral: 0,
    fall_on_pile: 0,
    collateral: 0,
    armed: 0,
    ff_frames: 0,
    score_mismatches: 0,
    max_height: 4,
};

fn quiet_deep_census() -> Census {
    let mut all = Census::default();
    for seed in SEEDS {
        all.merge(&ride_census(seed, DEEP_FRAMES, Tape::Quiet));
    }
    all
}

/// The rig the line rides does not need the domain to be the same machine: with
/// the same seeding, a machine-only ride ends on the same 8 KiB page and the same
/// whole RAM image. This is what lets the census run without the domain tick
/// in the loop.
#[test]
fn a_machine_only_ride_follows_the_rig() {
    for seed in [0u32, 7] {
        let frames = 240u32;
        let (rig, _game) = ride(seed, frames);
        let mut plain = boot_quiet_game(seed);
        seed_rng(&mut plain, seed);
        for _ in 0..frames {
            assert_eq!(plain.run_frame(400_000), MAIN, "seed {seed} left the loop");
        }
        assert_eq!(
            page_of(&plain),
            page_of(&rig),
            "seed {seed}: the page drifted once the domain left the loop"
        );
        assert_eq!(
            plain.ram(),
            rig.ram(),
            "seed {seed}: RAM drifted once the domain left the loop"
        );
    }
}

/// `$4ABE..$4BC2` is one step, so the spray's own pc is outside what any step
/// boundary can show: over both deep fixtures the only pc of that range ever
/// seen at a step boundary is the pass entry itself.
#[test]
fn the_pass_is_one_step_so_the_spray_pc_is_never_observed() {
    let mut all = Census::default();
    for seed in [0u32, 7] {
        all.merge(&ride_census(seed, DEEP_FRAMES, Tape::Quiet));
    }
    let seen: Vec<u16> = all.pass_pcs.iter().copied().collect();
    assert_eq!(
        seen,
        vec![UPDATE_PARAS],
        "a pc inside the pass was observed, so the pass is not atomic"
    );
    assert!(!seen.contains(&COLLATERAL_DEC), "$4B2F was observed");
    assert!(all.passes > 1_500, "only {} passes ran", all.passes);
    assert_eq!(
        all.passes, all.frames,
        "the pass does not run exactly once per frame"
    );
}

/// The headliner: eight deep rides, no spray. Every rung is pinned, so the rungs
/// that *do* move are named even though the last one never moves.
#[test]
fn the_quiet_deep_rides_never_take_the_spray_leg() {
    let all = quiet_deep_census();
    println!("quiet deep census: {}", all.summary());
    for note in &all.notes {
        println!("  free-fall landing: {note}");
    }
    assert_eq!(
        counts(&all),
        QUIET_DEEP,
        "the quiet ladder moved: {}",
        all.summary()
    );
    assert_eq!(all.collateral, 0, "the spray leg ran");
    assert_eq!(
        all.score_mismatches, 0,
        "a pass's score disagreed with its legs"
    );
}

/// Where the ladder stops on a quiet ride: the free-fall latch is live in every
/// ride, but no record is still free-falling when it reaches its column's stop
/// row, so `$4B20 BPL` is never even asked with bit7 set. A fired ride gets one
/// record past that rung - see
/// [`a_fired_ride_arms_the_latch_once_and_still_never_sprays`].
#[test]
fn the_free_fall_latch_is_live_but_never_lands() {
    let all = quiet_deep_census();
    assert!(
        all.free_fall_visits > 0,
        "no free-fall visit at all: the rig would prove nothing"
    );
    assert_eq!(
        all.free_fall_above_stop + all.free_fall_off_table,
        all.free_fall_visits - all.free_fall_landings,
        "a free-falling record reached its stop row without being counted as a landing"
    );
    assert_eq!(all.free_fall_landings, 0, "a record landed under bit7");
    assert_eq!(all.safe, all.landings, "not every landing took $4B6B");
}

/// Who writes the permanent latch, and what it buys.
///
/// `$FF` - which `$4AF7` refuses to decrement - comes from `check_fall_hit
/// `$4D1F` or `test_shrp_hit_para `$550C` only. Inside the pass the first of
/// those never fires (`armed` stays 0), yet a fired ride does arm records: every
/// arming step enters at `$427A` `do_updates`, the frame fan-out that reaches the
/// shrapnel-chute hit test. So the latch is **not** what the game withholds.
///
/// What it buys is one landing under bit7 in sixteen rides - and that landing
/// found a zero-height column, so `$4B25` refused the spray. Numbers pinned as
/// measured on [`SEEDS`] x quiet [`DEEP_FRAMES`] plus [`FIRE_FRAMES`] at aim 0.5,
/// three frames of every four on the button.
#[test]
fn a_fired_ride_arms_the_latch_once_and_still_never_sprays() {
    let mut all = Census::default();
    for seed in SEEDS {
        all.merge(&ride_census(seed, DEEP_FRAMES, Tape::Quiet));
        all.merge(&ride_census(
            seed,
            FIRE_FRAMES,
            Tape::Fire {
                aim: 0.5,
                on: 3,
                period: 4,
            },
        ));
    }
    println!("quiet+fire census: {}", all.summary());
    assert_eq!(
        all.armed, 0,
        "check_fall_hit armed a record inside the pass"
    );
    let armed_pcs: Vec<u16> = all.armed_steps.iter().copied().collect();
    assert_eq!(
        armed_pcs,
        vec![DO_UPDATES],
        "the latch came from a step other than the do_updates fan-out"
    );
    assert_eq!(all.free_fall_frames, 11, "the latch rung moved");
    assert_eq!(all.free_fall_landings, 1, "the landing rung moved");
    assert_eq!(
        all.no_collateral, all.free_fall_landings,
        "the latched landing did not take the $4B4E refusal"
    );
    assert_eq!(all.fall_on_pile, 0, "a latched landing found a pile");
    assert_eq!(all.collateral, 0, "the spray leg ran");
}

/// The tables the spray leg reads, taken off a live board rather than a listing:
/// the landing rows and where they stop being landing rows, the fall-distance
/// bytes every fresh record gets, how long that latch can possibly stay set, and
/// the fortress columns that start nonzero.
#[test]
fn the_tables_that_gate_the_spray_read_as_listed() {
    let m = boot_quiet_game(0);
    let tables = read_tables(&m);
    assert_eq!(&tables.stop_row[..STOP_ROW_LANDING], &LANDING_ROWS);
    assert_eq!(
        &tables.stop_row[STOP_ROW_LANDING..STOP_ROW_LANDING + 8],
        &[0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80],
        "$4D56 is a bit-mask table, not more landing rows"
    );
    assert_eq!(tables.fall_dist, FALL_DIST_BYTES);
    assert!(
        tables.fall_dist.iter().all(|b| b & 0x80 != 0),
        "a fresh record would start with its chute already open"
    );
    // The longest latch the table can hand out decrements every frame and buys
    // three rows each: a budget of 114 rows against a landing range that spans 55.
    // A latched record can fall clean through the landing rows, so the spray is
    // not structurally impossible - only never met on the board.
    let longest_rows = LONGEST_FREE_FALL_FRAMES * FREE_FALL_RATE;
    let landing_span = u16::from(LANDING_ROWS[0]) - u16::from(LANDING_ROWS[STOP_ROW_LANDING - 1]);
    assert_eq!(longest_rows, 114, "the free-fall row budget moved");
    assert_eq!(landing_span, 55, "the landing rows span moved");
    assert!(
        longest_rows > landing_span,
        "a latched record could not outfall the landing rows"
    );
    let edge = read_edge(&m);
    assert_eq!(
        &edge.ground[FORTRESS_FIRST..=FORTRESS_LAST],
        &[3, 4, 4, 4, 4, 3],
        "the fortress columns are not what $5D6A..$5D80 writes"
    );
    assert!(edge.ground[..FORTRESS_FIRST].iter().all(|h| *h == 0));
    assert!(edge.ground[FORTRESS_LAST + 1..].iter().all(|h| *h == 0));
    // One table step is five rows, so the spray body is always painted five rows
    // below the top the falling record itself stopped at.
    for height in 1..STOP_ROW_LANDING {
        let rows = spray_rows(&tables, height as u8).expect("a landing height");
        let own = body_rows(tables.stop_row[height]);
        assert_eq!(
            rows.0,
            own.0 + 5,
            "height {height} does not sit one step lower"
        );
    }
}

/// **Positive control for the instrument, forced.** Nothing here is an incentive
/// claim: the board is wound up so one pass must take the spray leg, and the
/// point is that the three witnesses fire together and that the extra body lands
/// where the ROM's own arithmetic puts it. `$4B2F` is a memory read-modify-write
/// (`DE E5 43`), so `A` still holds what `$4B22` loaded when `$4B32 TAY` runs:
/// the table index is the **pre-decrement** height minus one, which is the height
/// the column was dug down to.
///
/// P293 swept every height `1..=16` — the twelve landing rows plus the four
/// bit-mask bytes at `$4D56`, which the landing check reads mechanically. At the
/// deep heights the record's stop row is `$01/$02/$04/$08`, so `force_one_pass`
/// seeds `y` with `saturating_sub(2)`: at height 12 a plain `stop_row - 2`
/// would wrap to 255 in `u8`. The ink window is the **whole column**: a
/// measured probe found the spray body is the only paint any of the sixteen
/// passes leaves in column 5 anywhere in rows 0..=191 — the score digits and
/// the shrapnel bursts write no paint into the column at this step boundary.
#[test]
fn a_forced_spray_is_witnessed_three_ways() {
    for height in 1u8..=16 {
        let mut m = empty_board_frame(0, 400);
        let column = 5;
        let score_before = m.current_score();
        let (before, pass) = force_one_pass(&mut m, column, height, 0x85);
        let only = pass.landings.first().expect("one landing");
        assert_eq!(pass.landings.len(), 1, "height {height}: extra landing");
        assert_eq!(only.leg, Leg::Collateral, "height {height}: wrong leg");
        assert_eq!(
            m.peek(GROUND_BASE + u16::from(column)),
            height - 1,
            "height {height}: the column was not dug"
        );
        assert_eq!(
            m.current_score() - score_before,
            Leg::Collateral.score(),
            "height {height}: two JSR $5BB8 calls did not add four"
        );
        assert_eq!(
            read_edge(&m).sound,
            [7, 0],
            "height {height}: the fall sound was not armed"
        );

        let tables = read_tables(&m);
        // Measured (P293 probe, all sixteen heights, whole column): the spray
        // body is the only ink this step boundary leaves in the column. The
        // falling record paints its own body from its row latch in the draw
        // pass, so the pass that retires it paints nothing of its own.
        let spray = spray_rows(&tables, height).expect("a landing height");
        let mut want = [0u8; 192];
        for (row, byte) in (spray.0..).zip(&BODY_MASK) {
            want[usize::from(row)] ^= *byte;
        }
        let got = column_mask(&m, &before, 0, 191, column);
        let expected: Vec<(u8, u8)> = (0u8..192)
            .map(|row| (row, want[usize::from(row)]))
            .collect();
        assert_eq!(got, expected, "height {height}: the column's paint");
        let highest = got
            .iter()
            .filter(|(_, mask)| *mask != 0)
            .map(|(row, _)| *row)
            .max()
            .expect("some ink");
        assert_eq!(
            highest, spray.1,
            "height {height}: the spray body is not six rows from the dug height"
        );
    }
}

/// The other arm of the control, same winding, one byte of ground: at height
/// zero `$4B25 BEQ $4B4E` refuses the spray, and then there is no body and no
/// dig. Without this the ink assertions above could be satisfied by a pass that
/// always paints once.
#[test]
fn a_forced_flat_column_refuses_the_spray() {
    let mut m = empty_board_frame(0, 400);
    let column = 5;
    let score_before = m.current_score();
    let (before, pass) = force_one_pass(&mut m, column, 0, 0x85);
    let only = pass.landings.first().expect("one landing");
    assert_eq!(only.leg, Leg::NoCollateral);
    assert_eq!(only.refused_at, Some(GUARD_FLAT));
    assert_eq!(
        m.peek(GROUND_BASE + u16::from(column)),
        0,
        "a flat column was dug anyway"
    );
    assert_eq!(
        m.current_score() - score_before,
        Leg::NoCollateral.score(),
        "one burst should add two"
    );
    assert_eq!(read_edge(&m).sound, [7, 0]);
    // Measured (window widened to the whole column in P293, matching the
    // witness): a refusal leaves the column of the page exactly as it was,
    // which makes the ink in the control above a discriminator - one body for
    // a spray, none for a refusal, at the same winding.
    let got = column_mask(&m, &before, 0, 191, column);
    let expected: Vec<(u8, u8)> = (0u8..192).map(|row| (row, 0u8)).collect();
    assert_eq!(got, expected, "a refused spray still left ink");
}

/// The third leg's boundary ink, measured (P295): a chute record's SafeLanding
/// lifts the column (`$4B73`, `+1` — at height 16 the lift writes 17, past the
/// debt threshold: the lift is a write, not a read, P289b's W2 law), arms the
/// sound `0/0`, scores nothing — and paints the **landed soldier** into the
/// column at the step boundary. The `$4B76` store sets the draw latch to `$FF`
/// (bit 7 set), so the sprite merge picks the six-row no-chute body (`$4BCB`)
/// over the ten-row chute and lays it at the stop row the record fell to — rows
/// `stop_row+4..=stop_row+9`, and nothing else in the column. With P293's
/// collateral spray body and the flat refusal's zero, all three legs now have
/// their boundary ink attributed.
#[test]
fn a_forced_safe_landing_paints_the_no_chute_body_at_the_stop_row() {
    for height in 1u8..=16 {
        let mut m = empty_board_frame(0, 400);
        let column = 5;
        let score_before = m.current_score();
        let (before, pass) = force_one_pass(&mut m, column, height, 0x7F);
        let only = pass.landings.first().expect("one landing");
        assert_eq!(pass.landings.len(), 1, "height {height}: extra landing");
        assert_eq!(only.leg, Leg::SafeLanding, "height {height}: wrong leg");
        assert_eq!(
            m.peek(GROUND_BASE + u16::from(column)),
            height + 1,
            "height {height}: the column was not lifted"
        );
        assert_eq!(
            m.current_score() - score_before,
            Leg::SafeLanding.score(),
            "height {height}: a safe landing scored"
        );
        assert_eq!(
            read_edge(&m).sound,
            [0, 0],
            "height {height}: the safe sound pair was not armed"
        );
        // The `$4B76` store ($FF) makes the sprite merge paint the no-chute body
        // at the stop row the record fell to: rows stop_row+4..=stop_row+9. The
        // erase leg is inert (the forced record's old_status is 0), so this body
        // is the whole-column ink — measured the same way as the spray witness.
        let tables = read_tables(&m);
        let body = body_rows(tables.stop_row[usize::from(height)]);
        let mut want = [0u8; 192];
        for (row, byte) in (body.0..).zip(&BODY_MASK) {
            want[usize::from(row)] ^= *byte;
        }
        let got = column_mask(&m, &before, 0, 191, column);
        let expected: Vec<(u8, u8)> = (0u8..192)
            .map(|row| (row, want[usize::from(row)]))
            .collect();
        assert_eq!(got, expected, "height {height}: the column's paint");
    }
}

/// The net page XOR the scoreboard leaves in its units column over one pass's
/// score adds (P297): every add erases the old digit and draws the new one
/// (`$5BB8` calls `$5C12` twice per change), so a chain's middle passes cancel
/// and only the two endpoints remain. The units column is drawn whatever it
/// holds — the `$5C47`-`$5C4D` leading-zero suppression spares only the other
/// three — so no suppression edge arises at this column. The forced board
/// scores 0, which makes the $85 leg's chain glyph(0) ^ glyph(4): derived
/// from [`SCORE_GLYPHS`], the machine's own `$5C9D` table, and measured
/// byte-for-byte at column 20, rows 180..=186, under every height.
fn score_units_ink(score_before: u32, score_after: u32) -> [u8; SCORE_GLYPH_ROWS] {
    let mut ink = [0u8; SCORE_GLYPH_ROWS];
    for units in [score_before % 10, score_after % 10] {
        let base = usize::try_from(units).expect("a decimal digit") * SCORE_GLYPH_STRIDE;
        for (row, &byte) in SCORE_GLYPHS[base..base + SCORE_GLYPH_ROWS]
            .iter()
            .enumerate()
        {
            ink[row] ^= byte;
        }
    }
    ink
}

/// The scoreboard's net page XOR across a score change, per digit column
/// (P298): `$5C12` draws four BCD digits at columns [`SCORE_FIRST_COLUMN`]
/// (thousands) ..=its third neighbour (units), rows 180..=186, and every add
/// erases the old digit and draws the new one — so a chain's middle passes
/// cancel column-for-column (draw and erase of the same value XOR to nothing)
/// and only the two endpoints remain. A digit is drawn when it is nonzero, once
/// a more significant digit was nonzero (`$5BE2`'s `significant` flag), or when
/// it is the units column (the `$5C47`-`$5C4D` rule the units never spares); a
/// suppressed digit XORs nothing. Returns four columns (thousands first), seven
/// rows each — the whole scoreboard law in one table.
fn scoreboard_ink(old: u32, new: u32) -> [[u8; SCORE_GLYPH_ROWS]; 4] {
    let places = [1000u32, 100, 10, 1];
    let mut ink = [[0u8; SCORE_GLYPH_ROWS]; 4];
    for (index, &place) in places.iter().enumerate() {
        let mut net = [0u8; SCORE_GLYPH_ROWS];
        for score in [old, new] {
            let digit = score / place % 10;
            let significant = places[..index].iter().any(|&p| score / p % 10 != 0);
            if digit == 0 && !significant && place != 1 {
                continue;
            }
            let base = usize::try_from(digit).expect("a decimal digit") * SCORE_GLYPH_STRIDE;
            for (row, &byte) in SCORE_GLYPHS[base..base + SCORE_GLYPH_ROWS]
                .iter()
                .enumerate()
            {
                net[row] ^= byte;
            }
        }
        ink[index] = net;
    }
    ink
}

/// The full-sweep leg and ink law (P297): the two six-row ink laws measured at
/// column 5 — the spray body (P293) and the no-chute body (P295) — re-measured
/// at **every** column 0..=39, at all 16 heights, under both forced statuses:
/// 40 × 16 × 2 = 1280 forced passes. Nothing in the landing arithmetic names
/// a column: the stop-row table is read by height (`LDX $4D4A,Y`), the ground
/// write lands at the record's own x (`$43E5,X`), and the body paint follows
/// the record's x.
///
/// P296's four columns {0, 5, 19, 39} happened to miss the two places where
/// the full sweep found more than "body only" — a discovery, never a weakening
/// (the P295 PIVOT shape):
///
/// 1. **The two fortress columns do not dig.** The $85 leg is not `Collateral`
///    at every column: columns 16 and 21 refuse the dig at
///    `$4B27 CPX #$10` / `$4B2B CPX #$15` — the ledger's「列 16 与列 21 不许挖」
///    precedent — and fall through to NoCollateral: ground unchanged, +2,
///    [7,0], zero ink in the column itself. The domain has always modeled the
///    exemption (`para.x != 16 && para.x != 21`); this sweep is the machine-
///    side closure. The other 38 columns: dug one, +4, [7,0], spray body.
///
/// 2. **Column 20 is the scoreboard's units column.** `$5C12` draws four BCD
///    digits at columns `$11..=$14`, rows 180..=186 ([`SCORE_FIRST_COLUMN`]
///    and its three neighbours), and the $85 branch's score adds erase the old
///    digit and draw the new one — the chain's middle cancels, so the units
///    column carries glyph(old) ^ glyph(new). The forced board scores 0, so
///    the 0→4 chain leaves glyph(0) ^ glyph(4) = `[0c,3a,36,30,1c,32,0c]` in
///    rows 180..=186 — measured byte-for-byte at every height (h=1/2 overlap
///    the spray body, which XORs; h≥3 disjoint, 13 ink rows). The pre-pass
///    board holds `0x7f ^ glyph(0)` there (score 0, drawn once at init) and
///    the post-pass `0x7f ^ glyph(4)`; columns 17..=19 never move (no carry),
///    and SafeLanding — which scores nothing — leaves rows 180..=186
///    untouched. This is not the walker's art: the probe's `walk_x_hi = 0` had
///    already excluded the saboteur standing at column 20.
///
/// The $7F leg is SafeLanding at every column — lift +1, score +0, [0,0], the
/// no-chute body at the stop row, no scoreboard ink (no add, no pass). Same
/// winding as the two single-column witnesses — one fresh empty board per
/// pass, heights `1..=16`, statuses `$85`/`$7F` — so a red names the exact
/// column/height combination. Statuses beyond `$85`/`$7F` and non-empty
/// boards remain queued (P292's walker law owns that world).

#[test]
fn the_two_ink_laws_hold_at_every_scanned_column() {
    for column in 0u8..=39 {
        for height in 1u8..=16 {
            // The free-fall leg ($85): the two fortress columns refuse the dig
            // (NoCollateral, +2, zero column ink); the other 38 dig one and
            // take the spray body — plus, at the units column, the scoreboard's
            // net digit XOR.
            let mut m = empty_board_frame(0, 400);
            let score_before = m.current_score();
            let (before, pass) = force_one_pass(&mut m, column, height, 0x85);
            let score_after = m.current_score();
            let only = pass.landings.first().expect("one landing");
            assert_eq!(pass.landings.len(), 1, "c{column} h{height}: extra landing");
            let exempt = column == EXEMPT_LEFT || column == EXEMPT_RIGHT;
            if exempt {
                let guard = if column == EXEMPT_LEFT {
                    GUARD_EDGE_LEFT
                } else {
                    GUARD_EDGE_RIGHT
                };
                assert_eq!(
                    only.leg,
                    Leg::NoCollateral,
                    "c{column} h{height}: wrong leg"
                );
                assert_eq!(
                    only.refused_at,
                    Some(guard),
                    "c{column} h{height}: refused at"
                );
                assert_eq!(
                    m.peek(GROUND_BASE + u16::from(column)),
                    height,
                    "c{column} h{height}: the refused column was dug"
                );
            } else {
                assert_eq!(only.leg, Leg::Collateral, "c{column} h{height}: wrong leg");
                assert_eq!(
                    only.refused_at, None,
                    "c{column} h{height}: refused without cause"
                );
                assert_eq!(
                    m.peek(GROUND_BASE + u16::from(column)),
                    height - 1,
                    "c{column} h{height}: the column was not dug"
                );
            }
            assert_eq!(
                score_after - score_before,
                if exempt {
                    Leg::NoCollateral.score()
                } else {
                    Leg::Collateral.score()
                },
                "c{column} h{height}: the free-fall score"
            );
            assert_eq!(
                read_edge(&m).sound,
                [7, 0],
                "c{column} h{height}: fall sound"
            );
            let tables = read_tables(&m);
            let mut want = [0u8; 192];
            if !exempt {
                let spray = spray_rows(&tables, height).expect("a landing height");
                for (row, byte) in (spray.0..).zip(&BODY_MASK) {
                    want[usize::from(row)] ^= *byte;
                }
            }
            if column == SCORE_UNITS_COLUMN {
                let ink = score_units_ink(score_before, score_after);
                for (row, byte) in (SCORE_FIRST_ROW..).zip(&ink) {
                    want[usize::from(row)] ^= byte;
                }
            }
            let got = column_mask(&m, &before, 0, 191, column);
            let expected: Vec<(u8, u8)> = (0u8..192)
                .map(|row| (row, want[usize::from(row)]))
                .collect();
            assert_eq!(got, expected, "c{column} h{height}: $85 column ink");

            // The chute leg ($7F): SafeLanding at every column — lift one,
            // score nothing, the no-chute body at the stop row, and no
            // scoreboard ink (a landing that scores nothing runs no pass).
            let mut m = empty_board_frame(0, 400);
            let score_before = m.current_score();
            let (before, pass) = force_one_pass(&mut m, column, height, 0x7F);
            let only = pass.landings.first().expect("one landing");
            assert_eq!(pass.landings.len(), 1, "c{column} h{height}: extra landing");
            assert_eq!(only.leg, Leg::SafeLanding, "c{column} h{height}: wrong leg");
            assert_eq!(
                m.peek(GROUND_BASE + u16::from(column)),
                height + 1,
                "c{column} h{height}: the column was not lifted"
            );
            assert_eq!(
                m.current_score() - score_before,
                Leg::SafeLanding.score(),
                "c{column} h{height}: a safe landing scored"
            );
            assert_eq!(
                read_edge(&m).sound,
                [0, 0],
                "c{column} h{height}: safe sound pair"
            );
            let tables = read_tables(&m);
            let body = body_rows(tables.stop_row[usize::from(height)]);
            let mut want = [0u8; 192];
            for (row, byte) in (body.0..).zip(&BODY_MASK) {
                want[usize::from(row)] ^= *byte;
            }
            let got = column_mask(&m, &before, 0, 191, column);
            let expected: Vec<(u8, u8)> = (0u8..192)
                .map(|row| (row, want[usize::from(row)]))
                .collect();
            assert_eq!(got, expected, "c{column} h{height}: $7F column ink");
        }
    }
}

/// The scoreboard's full ink law (P298): the score-draw pass's net page XOR is
/// the suppression-aware endpoint glyph formula at all four digit columns, for
/// any score transition — measured on poked score states, at a non-score record
/// column so the spray body never touches the scoreboard band. This closes the
/// score half of P293's queue (2) "score/shrapnel draw-pass ink attribution":
/// P297 measured the units column's no-carry shape (0→4); this witness widens
/// to carry (9→13), multi-digit carry (99→103), and an unchanged nonzero digit
/// (40→44), and pins the four-column extent (columns 16/21 stay dark). A
/// single-add leg (NoCollateral, +2) reduces to the same endpoint formula with
/// no middle to cancel, so the two-add chains measured here carry it whole.
#[test]
fn the_scoreboard_ink_law_holds_across_score_transitions() {
    // (score, shape) — poked before the pass; the $85 Collateral leg adds 4.
    let cases: [(u32, &str); 4] = [
        (0, "no carry, leading zeros suppressed"),
        (9, "carry at the first add"),
        (99, "multi-digit carry"),
        (40, "unchanged nonzero digit"),
    ];
    for (score, shape) in cases {
        let mut m = empty_board_frame(0, 400);
        let lo = (((score % 100) / 10) << 4) | ((score % 100) % 10);
        let hi = (((score / 100) / 10) << 4) | ((score / 100) % 10);
        m.poke(CUR_SCORE_LO, lo as u8);
        m.poke(CUR_SCORE_HI, hi as u8);
        let score_before = m.current_score();
        assert_eq!(score_before, score, "score {score}: the poke did not take");
        // A non-score column at a height whose spray rows (12..=17) stay far
        // from the scoreboard band (180..=186): the only ink in the band is the
        // scoreboard's.
        let column = 5;
        let height = 16;
        let (before, pass) = force_one_pass(&mut m, column, height, 0x85);
        let score_after = m.current_score();
        let only = pass.landings.first().expect("one landing");
        assert_eq!(pass.landings.len(), 1, "score {score}: extra landing");
        assert_eq!(only.leg, Leg::Collateral, "score {score}: wrong leg");
        assert_eq!(
            score_after - score_before,
            Leg::Collateral.score(),
            "score {score}: the spray did not score four"
        );
        let want = scoreboard_ink(score_before, score_after);
        let after = page_of(&m);
        for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
            let line_addr = usize::from(line(&m, row));
            for offset in 0u8..6 {
                let col = SCORE_FIRST_COLUMN - 1 + offset;
                let addr = line_addr + usize::from(col);
                let got = before[addr - PAGE] ^ after[addr - PAGE];
                let expected = if !(SCORE_FIRST_COLUMN..=SCORE_FIRST_COLUMN + 3).contains(&col) {
                    0
                } else {
                    want[usize::from(col - SCORE_FIRST_COLUMN)][usize::from(row - SCORE_FIRST_ROW)]
                };
                assert_eq!(
                    got, expected,
                    "score {score} ({shape}), row {row} col {col}: the scoreboard ink"
                );
            }
        }
    }
}

/// The single-add leg's scoreboard ink (P300): P298's endpoint formula was
/// measured on the two-add `Collateral` chain (+4 = two `JSR $5BB8` calls, the
/// middle passes cancelling column-for-column); the `NoCollateral` leg at the
/// two fortress columns is the formula's minimal shape — **one** add (+2), one
/// erase and one draw per digit column, no middle to cancel. The P298 doc
/// predicted exactly this reduction; this witness measures it. The instrument
/// winds at columns 16 and 21, where `$4B27`/`$4B2B` refuse the dig (the
/// domain's `para.x != 16 && para.x != 21` model of the same guard — the
/// landing side below is the machine ROM's, as P297 closed): the poked score's
/// +2 lands on the scoreboard while the record's own column stays dark —
/// ground not dug, sound `[7, 0]`, zero ink across the whole record column
/// (P297 measured that dark column at all 16 heights; the `$00` latch draws no
/// sprite and the erase leg is inert), and the band (rows 180..=186, columns
/// 16..=21) equal to `scoreboard_ink(before, before + 2)` cell for cell. The
/// cases mirror P298's at +2: no carry (0→2, leading zeros suppressed), carry
/// at the single add (8→10), unchanged nonzero digit (40→42). Height 16, as
/// in P298 — the refused leg's stop row draws nothing at any height, so the
/// band's only ink is the scoreboard's.
#[test]
fn the_no_collateral_single_add_leg_carries_the_endpoint_formula_alone() {
    // (score, shape) — poked before the pass; the NoCollateral leg adds 2 once.
    let cases: [(u32, &str); 3] = [
        (0, "no carry, leading zeros suppressed"),
        (8, "carry at the single add"),
        (40, "unchanged nonzero digit"),
    ];
    for (score, shape) in cases {
        for column in [EXEMPT_LEFT, EXEMPT_RIGHT] {
            let mut m = empty_board_frame(0, 400);
            let lo = (((score % 100) / 10) << 4) | ((score % 100) % 10);
            let hi = (((score / 100) / 10) << 4) | ((score / 100) % 10);
            m.poke(CUR_SCORE_LO, lo as u8);
            m.poke(CUR_SCORE_HI, hi as u8);
            let score_before = m.current_score();
            assert_eq!(
                score_before, score,
                "c{column} score {score}: the poke did not take"
            );
            let height = 16;
            let (before, pass) = force_one_pass(&mut m, column, height, 0x85);
            let score_after = m.current_score();
            let only = pass.landings.first().expect("one landing");
            assert_eq!(
                pass.landings.len(),
                1,
                "c{column} score {score}: extra landing"
            );
            assert_eq!(
                only.leg,
                Leg::NoCollateral,
                "c{column} score {score}: wrong leg"
            );
            let guard = if column == EXEMPT_LEFT {
                GUARD_EDGE_LEFT
            } else {
                GUARD_EDGE_RIGHT
            };
            assert_eq!(
                only.refused_at,
                Some(guard),
                "c{column} score {score}: refused at"
            );
            assert_eq!(
                m.peek(GROUND_BASE + u16::from(column)),
                height,
                "c{column} score {score}: the refused column was dug"
            );
            assert_eq!(
                score_after - score_before,
                Leg::NoCollateral.score(),
                "c{column} score {score}: the single add did not score two"
            );
            assert_eq!(
                read_edge(&m).sound,
                [7, 0],
                "c{column} score {score}: the single add did not sound the fall"
            );
            // The whole record column stays dark: no spray body (the dig was
            // refused), no sprite (the `$00` latch), no erase (old_status 0),
            // and the scoreboard never draws at columns 16/21.
            let got = column_mask(&m, &before, 0, 191, column);
            let dark: Vec<(u8, u8)> = (0u8..192).map(|row| (row, 0)).collect();
            assert_eq!(
                got, dark,
                "c{column} score {score}: the single-add leg left column ink"
            );
            // The band: the four digit columns carry the endpoint XOR, the two
            // guard columns stay dark.
            let want = scoreboard_ink(score_before, score_after);
            let after = page_of(&m);
            for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
                let line_addr = usize::from(line(&m, row));
                for offset in 0u8..6 {
                    let col = SCORE_FIRST_COLUMN - 1 + offset;
                    let addr = line_addr + usize::from(col);
                    let got = before[addr - PAGE] ^ after[addr - PAGE];
                    let expected = if !(SCORE_FIRST_COLUMN..=SCORE_FIRST_COLUMN + 3).contains(&col)
                    {
                        0
                    } else {
                        want[usize::from(col - SCORE_FIRST_COLUMN)]
                            [usize::from(row - SCORE_FIRST_ROW)]
                    };
                    assert_eq!(
                        got, expected,
                        "c{column} score {score} ({shape}), row {row} col {col}: the scoreboard ink"
                    );
                }
            }
        }
    }
}

/// The status-dimension forced scan (P301): P297 closed the column dimension
/// at two status values (`$85`/`$7F`); this batch winds the same instrument
/// across the status byte's category boundaries and pins the machine's
/// observations at each: **the landing leg keys on the status's sign, not its
/// value**. The pre-registered law (the domain's own model, `entities.rs`):
/// `(status as i8) > 0` is an open chute — it falls one row per pass and takes
/// SafeLanding at every column (the dig/edge guards refuse only the spray,
/// never the lift); `(status as i8) < 0` is the free-fall family — the
/// countdown (`$80..$FE`, which the machine decrements mid-motion, `$4AF5`/
/// `$4AF7`) and the `$FF` latch (decrement refused) — falling three rows per
/// pass and taking the free-fall leg at the record's own column (Collateral,
/// or NoCollateral at the fortress edges / on flat ground). `$80` is the
/// sharpest case: its mid-motion decrement crosses the sign boundary
/// (`$80 → $7F`), yet the landing names the pre-motion status — the scan pins
/// that the machine agrees. `$FF` had never been force-wound before (the
/// census sees it in natural play, where it never lands); this batch lands it
/// for the first time. Height 16 (P297/P298/P300's height) across the three
/// leg columns (5/16/21), plus the flat cross at height 0 (`$4B25 BEQ $4B4E`
/// runs before the edge guards — the refusal names GUARD_FLAT at every column)
/// and the chute contrast there (the SafeLanding lift has no flat guard). The
/// status decrement itself is a mid-motion fact the landing pass clears
/// (`$4B12` zeroes both status bytes) — the motion/census line owns it, not
/// this witness.
#[test]
fn the_landing_leg_keys_on_the_status_sign_across_the_scanned_values() {
    // (status, shape) — the sign law pre-registered value by value; the
    // machine's observations must match at every one.
    let scan: [(u8, &str); 9] = [
        (0x01, "lowest chute"),
        (0x7e, "chute below the boundary"),
        (0x7f, "highest chute — P295/P297's known value"),
        (0x80, "most negative countdown — the sign boundary"),
        (0x81, "countdown"),
        (
            0x85,
            "countdown — P297's known value, difficulty table's first",
        ),
        (0xa5, "countdown — difficulty table's last"),
        (0xfe, "countdown below the latch"),
        (0xff, "free-fall latch — first forced landing"),
    ];
    for (status, _shape) in scan {
        let chute = (status as i8) > 0;
        for height in [16u8, 0] {
            for column in [5u8, EXEMPT_LEFT, EXEMPT_RIGHT] {
                let mut m = empty_board_frame(0, 400);
                let score_before = m.current_score();
                let (before, pass) = force_one_pass(&mut m, column, height, status);
                let score_after = m.current_score();
                let only = pass.landings.first().expect("one landing");
                assert_eq!(
                    pass.landings.len(),
                    1,
                    "s${status:02x} h{height} c{column}: extra landing"
                );
                // The motion rate, by category: the chute adds one row, the
                // free-fall family adds three.
                let drop = only.y_after.wrapping_sub(only.y_before);
                assert_eq!(
                    drop,
                    if chute { 1 } else { 3 },
                    "s${status:02x} h{height} c{column}: the drop rate"
                );
                // The pre-registered shape, by (sign, height, column).
                let (want_leg, want_refused, want_ground, want_score, want_sound) = if chute {
                    (Leg::SafeLanding, None, height.wrapping_add(1), 0, [0, 0])
                } else if height == 0 {
                    (Leg::NoCollateral, Some(GUARD_FLAT), height, 2, [7, 0])
                } else if column == EXEMPT_LEFT {
                    (Leg::NoCollateral, Some(GUARD_EDGE_LEFT), height, 2, [7, 0])
                } else if column == EXEMPT_RIGHT {
                    (Leg::NoCollateral, Some(GUARD_EDGE_RIGHT), height, 2, [7, 0])
                } else {
                    (Leg::Collateral, None, height.wrapping_sub(1), 4, [7, 0])
                };
                assert_eq!(
                    only.leg, want_leg,
                    "s${status:02x} h{height} c{column}: wrong leg"
                );
                assert_eq!(
                    only.refused_at, want_refused,
                    "s${status:02x} h{height} c{column}: refused at"
                );
                assert_eq!(
                    m.peek(GROUND_BASE + u16::from(column)),
                    want_ground,
                    "s${status:02x} h{height} c{column}: the ground"
                );
                assert_eq!(
                    score_after - score_before,
                    want_score,
                    "s${status:02x} h{height} c{column}: the score"
                );
                assert_eq!(
                    read_edge(&m).sound,
                    want_sound,
                    "s${status:02x} h{height} c{column}: the sound"
                );
                // The column ink, by shape: the chute's no-chute body at its
                // stop row, the collateral spray body, or — for every refused
                // free-fall leg — a dark column (P295/P293/P297's laws,
                // re-measured at each status).
                let tables = read_tables(&m);
                let mut want = [0u8; 192];
                if chute {
                    let body = body_rows(tables.stop_row[usize::from(height)]);
                    for (row, byte) in (body.0..).zip(&BODY_MASK) {
                        want[usize::from(row)] ^= *byte;
                    }
                } else if height != 0 && column != EXEMPT_LEFT && column != EXEMPT_RIGHT {
                    let spray = spray_rows(&tables, height).expect("a landing height");
                    for (row, byte) in (spray.0..).zip(&BODY_MASK) {
                        want[usize::from(row)] ^= *byte;
                    }
                }
                let got = column_mask(&m, &before, 0, 191, column);
                let expected: Vec<(u8, u8)> = (0u8..192)
                    .map(|row| (row, want[usize::from(row)]))
                    .collect();
                assert_eq!(
                    got, expected,
                    "s${status:02x} h{height} c{column}: the column ink"
                );
            }
        }
    }
}

/// P302: the synthesis of P298's score half and P299's shrapnel half — the
/// whole event chain's page ink, attributed half by half, on one machine in
/// one session. P298 measured the scoreboard's endpoint formula as a band XOR
/// inside the landing step; P299 measured the burst's draw-pass ink as a
/// whole 8K on a dark page in a fresh session. Neither saw the other half's
/// ink sharing the page. This witness runs the same real landing (seed 0,
/// column 5, height 16, `$85`), then puts the same burst through the fused
/// `$52EE` frame drawer **on the live page of the same session**, and pins
/// three laws:
///
/// 1. the landing step's whole-page delta is exactly the two-region
///    composition — six rows of spray body at the landing column's stop rows,
///    the scoreboard's endpoint glyph at the units column, and nothing else
///    in all 8192 bytes: thirteen inked bytes, region-exhaustive;
/// 2. the frame's whole-page delta on the live page is exactly
///    `shrapnel_erase_pass` + one `shrapnel_draw_leg` per slot, and the
///    fresh burst's erase is inert (`touched == [false; 14]`) — P299's law
///    re-measured on the board the burst actually fell into;
/// 3. neither half ever touches the other's ink: across the frame the score
///    band (rows 180..=186, columns 16..=21) and the body rows stay
///    byte-identical — the score half survives the shrapnel frame.
#[test]
fn the_two_halves_attribute_the_whole_landing_chain_page() {
    // The chain's premise: the same real landing P299 witnessed.
    let mut m = empty_board_frame(0, 400);
    let score_before = m.current_score();
    assert_eq!(score_before, 0, "the forced board scores zero");
    let (before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the collateral leg");
    assert_eq!(
        pass.score_delta,
        Leg::Collateral.score(),
        "the spray scores four"
    );
    let score_after = m.current_score();
    assert_eq!(score_after, 4, "the score is four");

    // Law 1: the landing step's whole-page delta, region-exhaustive.
    let after1 = page_of(&m);
    let tables = read_tables(&m);
    let spray = spray_rows(&tables, 16).expect("a landing height");
    let mut want = vec![0u8; after1.len()];
    for (row, byte) in (spray.0..=spray.1).zip(&BODY_MASK) {
        let addr = usize::from(line(&m, row)) + 5;
        want[addr - PAGE] ^= *byte;
    }
    let ink = scoreboard_ink(score_before, score_after);
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        for (digit, col) in (SCORE_FIRST_COLUMN..=SCORE_FIRST_COLUMN + 3).enumerate() {
            let addr = usize::from(line(&m, row)) + usize::from(col);
            want[addr - PAGE] ^= ink[digit][usize::from(row - SCORE_FIRST_ROW)];
        }
    }
    // The two regions' page offsets, captured before the frame moves anything.
    let body_addrs: Vec<usize> = (spray.0..=spray.1)
        .map(|row| usize::from(line(&m, row)) + 5 - PAGE)
        .collect();
    let mut band_addrs: Vec<(u8, u8, usize)> = Vec::new();
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        let base = usize::from(line(&m, row));
        for col in (SCORE_FIRST_COLUMN - 1)..=(SCORE_FIRST_COLUMN + 4) {
            band_addrs.push((row, col, base + usize::from(col) - PAGE));
        }
    }
    let delta: Vec<u8> = before.iter().zip(&after1).map(|(&b, &a)| b ^ a).collect();
    let inked = delta.iter().filter(|&&b| b != 0).count();
    assert_eq!(
        inked, 13,
        "thirteen inked bytes: six rows of body, seven of glyph"
    );
    assert_eq!(
        delta,
        want,
        "the landing step's whole-page ink, all {} bytes",
        after1.len()
    );

    // The chain's second premise: the burst P299 characterized.
    let burst = m.domain_snapshot().shrapnel;
    let active = burst.iter().filter(|s| s.is_active()).count();
    assert_eq!(
        active, SHRAPNEL_SLOTS,
        "both bursts fill all fourteen slots"
    );
    assert!(
        burst.iter().all(|s| !s.is_active() || s.old_status == 0),
        "a fresh burst carries no erase mirror"
    );

    // Law 2: the frame's whole-page delta on the live page.
    let before2 = page_bytes(&m);
    arm_call(&mut m, FRAME_ENTRY);
    step_until(&mut m, RETURN_STUB, 8000);
    let after2 = page_bytes(&m);
    let mut page = Screen::from_page(&before2).expect("the live page is a whole page");
    let touched = shrapnel_erase_pass(&mut page, &burst);
    for rec in &burst {
        shrapnel_draw_leg(&mut page, rec);
    }
    assert_eq!(
        page.page(),
        &after2[..],
        "the frame's draw-pass ink on the live page, whole 8K"
    );
    assert_eq!(
        touched, [false; SHRAPNEL_SLOTS],
        "a fresh burst erases nothing"
    );

    // Law 3: neither half touches the other's ink across the frame.
    for (i, row) in (spray.0..=spray.1).enumerate() {
        let addr = body_addrs[i];
        assert_eq!(
            after1[addr], after2[addr],
            "body r{row} c5: the leg half survives the frame"
        );
    }
    for &(row, col, addr) in &band_addrs {
        assert_eq!(
            after1[addr], after2[addr],
            "band r{row} c{col}: the score half survives the frame"
        );
    }
}

/// P303: the multi-frame `$52EE` chain — P302 pinned one frame of the burst
/// on the live page; this witness keeps the same session running and pins
/// what frames 2 and 3 add. Three laws, measured over a three-frame chain on
/// the same real landing (seed 0, column 5, height 16, `$85`):
///
/// 1. **the per-frame formula carries** — every frame's whole-page delta is
///    exactly `shrapnel_erase_pass` + one `shrapnel_draw_leg` per slot on the
///    records as they stood **before that frame**, and the erase leg wakes
///    up: frame 1's fresh mirrors leave it inert (`touched == [false; 14]`),
///    frames 2 and 3 light it (`touched == [true; 14]`) — each frame erases
///    what the previous frame drew;
/// 2. **the mirror copy is exact** — after every frame all fourteen slots'
///    five `old_*` mirrors equal the previous frame's live fields
///    (x pixel, column, y, status, color), byte for byte: the erase source
///    of frame N+1 is precisely frame N's draw state;
/// 3. **integration drifts the field** — all fourteen slots move every frame
///    (the draw positions of law 1 are the post-integration ones, since the
///    machine integrates after drawing), and nothing retires inside three
///    frames: the chain stays fourteen slots wide across the whole measurement.
#[test]
fn the_shrapnel_frame_chain_erases_the_previous_frame_and_draws_its_own_position() {
    // The chain's premise: the same real landing P302 witnessed.
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the collateral leg");

    let mut prev = m.domain_snapshot().shrapnel;
    assert_eq!(
        prev.iter().filter(|s| s.is_active()).count(),
        SHRAPNEL_SLOTS,
        "both bursts fill all fourteen slots"
    );
    assert!(
        prev.iter().all(|s| !s.is_active() || s.old_status == 0),
        "a fresh burst carries no erase mirror"
    );
    let mut page_before = page_bytes(&m);

    for frame in 1u32..=3 {
        arm_call(&mut m, FRAME_ENTRY);
        step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let cur = m.domain_snapshot().shrapnel;

        // Law 1: the frame's whole-page delta == erase(prev) + draw(prev).
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let touched = shrapnel_erase_pass(&mut page, &prev);
        for rec in &prev {
            shrapnel_draw_leg(&mut page, rec);
        }
        assert_eq!(
            page.page(),
            &page_after[..],
            "frame {frame}: the chain's ink, whole 8K"
        );
        let touched_count = touched.iter().filter(|&&t| t).count();
        assert_eq!(
            touched_count,
            if frame == 1 { 0 } else { SHRAPNEL_SLOTS },
            "frame {frame}: the erase leg's activation"
        );

        // Law 2: the mirror copy is exact, all five fields, all slots.
        for (slot, (c, p)) in cur.iter().zip(&prev).enumerate() {
            assert_eq!(
                c.old_x_pixel_x8, p.x_pixel_x8,
                "frame {frame} slot {slot}: the mirror x pixel"
            );
            assert_eq!(
                c.old_x_column, p.x_column,
                "frame {frame} slot {slot}: the mirror x column"
            );
            assert_eq!(c.old_y, p.y, "frame {frame} slot {slot}: the mirror y");
            assert_eq!(
                c.old_status, p.status,
                "frame {frame} slot {slot}: the mirror status"
            );
            assert_eq!(
                c.old_color, p.color,
                "frame {frame} slot {slot}: the mirror color"
            );
        }

        // Law 3: integration drifts every slot; nothing retires in three frames.
        let mut moved = 0usize;
        for (c, p) in cur.iter().zip(&prev) {
            if p.y != c.y || p.x_column != c.x_column || p.x_pixel_x8 != c.x_pixel_x8 {
                moved += 1;
            }
            assert!(p.is_active(), "frame {frame}: a slot died before the frame");
            assert!(c.is_active(), "frame {frame}: a slot retired in it");
        }
        assert_eq!(
            moved, SHRAPNEL_SLOTS,
            "frame {frame}: all fourteen slots drift"
        );

        prev = cur;
        page_before = page_after;
    }
}

/// P304: the retirement regime of the `$52EE` chain — P303 pinned the first
/// three frames, where nothing retired and the erase leg's steady state was
/// only queued; this witness keeps the same session running for **forty**
/// frames on the same real landing (seed 0, column 5, height 16, `$85`) and
/// measures what the retirement regime does to the chain. Four laws, every
/// frame pinned:
///
/// 1. **the per-frame formula carries** — every frame's whole-page delta is
///    still exactly `shrapnel_erase_pass` + one `shrapnel_draw_leg` per slot
///    on the records as they stood **before that frame**: forty frames, zero
///    deviation, retirements included;
/// 2. **the erase leg's activation walks the retirements with a two-frame
///    lag** — fresh mirrors leave it inert (frame 1), the field burns full
///    while it lives, and the frame after a retirement still erases that
///    slot's last ink through the mirror (the mirror is the only place a
///    retired fragment's last pixels can come from) before the frame after
///    that finds the mirror blank: the measured count walks
///    0, 14, 14, …, 1, 1, 0, 0, … (the table below pins it);
/// 3. **the mirror copy is exact** — after every frame all fourteen slots'
///    five `old_*` mirrors equal the previous frame's live fields
///    (x pixel, column, y, status, color), byte for byte, for the whole
///    regime;
/// 4. **the chain drains on a measured schedule and the frame goes no-op** —
///    fourteen retirements across frames 5..32 (schedule pinned below), the
///    first at frame 5, the field empty from frame 32 on, a retired slot
///    never returns, and from frame 34 on the page delta is empty: the
///    frame does nothing at all. That is P303's queued "erase-leg steady
///    state", measured.
///
/// The retirement **cause** is inferred, not asserted: every retiring slot's
/// pre-frame y (9..151) sits far above the bottom row `$BE` and its column
/// (1..8) stays within bounds, so the readings point at the random-fizzle
/// leg — but the bottom/column retirement paths never fired in this burst
/// and stay unmeasured. This witness claims only that the retirements happen,
/// on the pinned schedule, and that the laws hold through them.
#[test]
fn the_shrapnel_chain_retires_all_fourteen_slots_and_settles_into_a_no_op_frame() {
    // The chain's premise: the same real landing P302/P303 witnessed.
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the collateral leg");

    let mut prev = m.domain_snapshot().shrapnel;
    assert_eq!(
        prev.iter().filter(|s| s.is_active()).count(),
        SHRAPNEL_SLOTS,
        "both bursts fill all fourteen slots"
    );
    let mut page_before = page_bytes(&m);

    // The measured retirement schedule: (frame, slot) in run order — every
    // retirement this burst produces, and the only ones it produces.
    const RETIREMENTS: [(u32, usize); 14] = [
        (5, 12),
        (7, 10),
        (9, 8),
        (11, 6),
        (13, 4),
        (15, 2),
        (17, 0),
        (20, 13),
        (22, 11),
        (24, 9),
        (26, 7),
        (28, 3),
        (28, 5),
        (32, 1),
    ];
    // The measured erase-leg activation, frames 1..=40: inert fresh mirrors,
    // full burn while the field lives, then one count per retirement lagging
    // two frames behind it, and zero once the last mirror ink is gone.
    const TOUCHED: [usize; 40] = [
        0, 14, 14, 14, 14, 14, 13, 13, 12, 12, 11, 11, 10, 10, 9, 9, 8, 8, 7, 7, 7, 6, 6, 5, 5, 4,
        4, 3, 3, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0,
    ];
    // The measured end states: the field is empty from frame 32 (the last
    // retirement) on, and the frame is a no-op — empty page delta — from
    // frame 34 on.
    const EMPTY_FROM: u32 = 32;
    const NOOP_FROM: u32 = 34;

    let mut dead = [false; SHRAPNEL_SLOTS];
    let mut total_retirements = 0usize;
    let mut first_retirement: Option<u32> = None;
    for (idx, frame) in (1u32..=40).enumerate() {
        arm_call(&mut m, FRAME_ENTRY);
        step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let cur = m.domain_snapshot().shrapnel;

        // Law 1: the frame's whole-page delta == erase(prev) + draw(prev).
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let touched = shrapnel_erase_pass(&mut page, &prev);
        for rec in &prev {
            shrapnel_draw_leg(&mut page, rec);
        }
        assert_eq!(
            page.page(),
            &page_after[..],
            "frame {frame}: the chain's ink, whole 8K"
        );

        // Law 2: the erase leg's activation walk.
        let touched_count = touched.iter().filter(|&&t| t).count();
        assert_eq!(
            touched_count, TOUCHED[idx],
            "frame {frame}: the erase leg's activation"
        );

        // Law 3: the mirror copy is exact — and a retired slot never
        // returns (`dead` carries the retirements seen so far).
        for (slot, (c, p)) in cur.iter().zip(&prev).enumerate() {
            assert_eq!(
                c.old_x_pixel_x8, p.x_pixel_x8,
                "frame {frame} slot {slot}: the mirror x pixel"
            );
            assert_eq!(
                c.old_x_column, p.x_column,
                "frame {frame} slot {slot}: the mirror x column"
            );
            assert_eq!(c.old_y, p.y, "frame {frame} slot {slot}: the mirror y");
            assert_eq!(
                c.old_status, p.status,
                "frame {frame} slot {slot}: the mirror status"
            );
            assert_eq!(
                c.old_color, p.color,
                "frame {frame} slot {slot}: the mirror color"
            );
            if dead[slot] {
                assert!(
                    !c.is_active(),
                    "frame {frame} slot {slot}: a retired slot returned"
                );
            }
        }

        // Law 4: the retirements happen exactly on the pinned schedule —
        // detected as pre-active and post-inactive, slot by slot.
        let mut retired_now: Vec<usize> = Vec::new();
        for (slot, (c, p)) in cur.iter().zip(&prev).enumerate() {
            if p.is_active() && !c.is_active() {
                retired_now.push(slot);
                dead[slot] = true;
            }
        }
        let scheduled: Vec<usize> = RETIREMENTS
            .iter()
            .filter(|(f, _)| *f == frame)
            .map(|(_, s)| *s)
            .collect();
        assert_eq!(retired_now, scheduled, "frame {frame}: the retirement set");
        if !retired_now.is_empty() {
            if first_retirement.is_none() {
                first_retirement = Some(frame);
            }
            total_retirements += retired_now.len();
        }

        // The end states: the empty field, then the no-op frames.
        let active = cur.iter().filter(|s| s.is_active()).count();
        if frame >= EMPTY_FROM {
            assert_eq!(active, 0, "frame {frame}: the field is empty");
        }
        if frame >= NOOP_FROM {
            assert_eq!(
                page_after, page_before,
                "frame {frame}: the no-op frame, whole 8K"
            );
        }

        prev = cur;
        page_before = page_after;
    }

    // The named readings: the first retirement lands at frame 5, and every
    // one of the fourteen slots retires across the run.
    assert_eq!(
        first_retirement,
        Some(5),
        "the first retirement lands at frame 5"
    );
    assert_eq!(
        total_retirements, SHRAPNEL_SLOTS,
        "all fourteen slots retire within the forty frames"
    );
}

/// P305: the collision leg on the chain's built board — P302-P304 ran the
/// `$52EE` chain on fresh fragments alone (status 1/2), where the `$5354`
/// parity compare skips every slot and neither hit leg ever fired; this
/// witness builds the board the chain has never had — one promoted fragment
/// (status 3, the parity gate), one open-chute para five rows above it (the
/// body-row recipe, dy 5: the scan opens at para row 5 and the first
/// diagonal contact lands at row 6, in the body (row >= 4)), and one lit
/// pixel under the fragment's
/// gate block — and runs the fused frame twice: the hit frame and the
/// aftermath. The lit pixel is not cosmetic: the probe's unlit variants
/// (promoted fragment, same para, no page ink under the sprite) never hit —
/// the gate (`$5460`) opens only on a sprite bit over page ink. Four laws:
///
/// 1. **the hit frame is the domain composition's, byte for byte** — the hit
///    tail rewrites slots mid-frame, so the plain erase+draw law does not
///    apply to it; the law here is machine ==
///    `update_shrapnel_with_page_and_tails` on the same pre-frame state:
///    the whole 8K page, the fourteen slots, the paras, the fliers, the RNG
///    pair, the score and the cursor, all equal;
/// 2. **the BodyShot signature** — the chute para dies by status (1→0) with
///    its mirror keeping the pre-hit byte (old_status 1) and its position
///    untouched (x 5, y 13, old_y 13); the hit scores two (4→6, the units
///    glyph redrawn in the score band); the cursor walks nine (1→$0A) —
///    the type-0 burst's nine scheduled fragments, all nine claiming slots
///    ahead of the loop (attempts 9, frags 9, ahead 9, overwritten 9, self
///    0, behind 0); the frame's RNG pair lands at $17B6;
/// 3. **the hit does not retire** — the hitting fragment keeps status 3 and
///    moves on (column 5→4, y 18→16); the nine overwritten slots (2..=10)
///    take the burst's records and its color ($08→$03) and are drawn this
///    same frame by the loop's own passes; the un-hit fresh slots keep
///    their color ($08) and move normally; slot $B leaves the frame dead
///    (status $00) through the chain's own status leg — the frame-1 fizzle
///    reading P304's retirements walked, cause inferred as there; the
///    frame's 28 page bytes sit inside the draw rows 17..=26 or the score
///    band's units column, nothing else in all 8192;
/// 4. **the aftermath frame returns to the plain law** — no tail fires (the
///    para is dead), the frame's whole-page delta is exactly
///    `shrapnel_erase_pass` + one `shrapnel_draw_leg` per slot on the
///    post-hit records, the machine matches the domain composition again
///    (RNG and cursor included), the dead para stays dead, the dead slot's
///    live fields are a no-op, and the score and cursor hold.
///
/// What this batch does **not** claim: the flier hit leg and the ChutePop
/// leg never fire here (the board has no fliers; the only para is shot from
/// the body row), and the board is the poked one — whether a natural chain
/// ever meets a live para under a status≥3 fragment stays open.
#[test]
fn the_body_shot_kills_the_chute_scores_two_and_the_chain_returns_to_its_plain_law() {
    // The chain's premise: the same real landing P302-P304 witnessed.
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the collateral leg");
    assert_eq!(m.current_score(), 4, "the spray scores four");

    // The built board: the landing's slot 0 promoted to status 3 — the
    // parity rule's gate, which the fresh chain (status 1/2) never passes —
    // with an open-chute para five rows above it and one lit pixel in the
    // gate block.
    let land = m.domain_snapshot();
    let rec = land.shrapnel[0];
    assert_eq!(
        (rec.x_column, rec.y, rec.status, rec.color),
        (5, 18, 1, 0x08),
        "slot 0: the fresh fragment at column 5, row 18"
    );
    poke_record(&mut m, 0, &Shrapnel { status: 3, ..rec });
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 5, 13);
    write_paras(&mut m, &paras);
    // The lit pixel: the promoted fragment's window (status 3, fine 0) has
    // sprite byte 2 as its first $7F-nonzero byte — gate-block cell (5, 19).
    let bits = shrapnel_bitmap(3, 0);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    assert_eq!(lit, 2, "the first lit sprite byte of window (3, fine 0)");
    let gate_addr = line(&m, rec.y + (lit / 2) as u8) + u16::from(rec.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);

    // The built board's state — the frame's and the domain's shared premise.
    let pre = m.domain_snapshot();
    assert_eq!(pre.shrapnel[0].status, 3, "the promoted fragment");
    assert_eq!(pre.shrapnel_cursor, 0x01, "the cursor starts at one");
    assert_eq!(pre.score.lo, 4, "the score starts at four");
    assert_eq!(
        (
            pre.paras[0].status,
            pre.paras[0].old_status,
            pre.paras[0].x,
            pre.paras[0].y,
            pre.paras[0].old_y
        ),
        (1, 1, 5, 13, 13),
        "the open chute five rows above"
    );
    assert!(
        pre.fliers.iter().all(|f| !f.is_active()),
        "the board has no fliers"
    );
    assert_eq!(m.peek(GUN_EXPLODING), 0, "the gun is quiet");
    assert_eq!(
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        0xa344,
        "the landing leaves the RNG pair at $A344"
    );

    // ---- Frame 1: the hit frame. ----
    let page_before = page_bytes(&m);
    let mut d_slots = pre.shrapnel;
    let mut d_paras = pre.paras;
    let mut d_fliers = pre.fliers;
    let mut d_rng = u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8);
    let mut d_score = pre.score;
    let mut d_cursor = pre.shrapnel_cursor;
    let gun = m.peek(GUN_EXPLODING);
    arm_call(&mut m, FRAME_ENTRY);
    step_until(&mut m, RETURN_STUB, 8000);
    let page_after = page_bytes(&m);
    let post = m.domain_snapshot();

    // The domain composition on the same pre-frame state.
    let mut page = Screen::from_page(&page_before).expect("a whole page");
    let report = {
        let mut world = ShrapnelPageWorld {
            paras: &mut d_paras,
            fliers: &mut d_fliers,
        };
        let mut tails = ShrapnelTails {
            score: &mut d_score,
            shrapnel_cursor: &mut d_cursor,
            report: ShrapnelTailReport::default(),
        };
        update_shrapnel_with_page_and_tails(
            &mut d_slots,
            &mut d_rng,
            gun,
            &mut world,
            &mut tails,
            &mut page,
        );
        tails.report
    };

    // Law 1: the hit frame is the domain composition's, byte for byte.
    assert_eq!(page.page(), &page_after[..], "frame 1: the whole 8K");
    assert_eq!(d_slots, post.shrapnel, "frame 1: the fourteen slots");
    assert_eq!(d_paras, post.paras, "frame 1: the paras");
    assert_eq!(d_fliers, post.fliers, "frame 1: the fliers");
    assert_eq!(
        d_rng,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "frame 1: the RNG pair"
    );
    assert_eq!(d_score, post.score, "frame 1: the score");
    assert_eq!(d_cursor, post.shrapnel_cursor, "frame 1: the cursor");

    // Law 2: the BodyShot signature — the report's counts, the dead chute,
    // the two points, the nine-step cursor walk, the RNG endpoint.
    assert_eq!(report.hit_tails, 1, "frame 1: exactly one hit tail ran");
    assert_eq!(report.frag_attempts, 9, "frame 1: nine scheduled fragments");
    assert_eq!(report.frags, 9, "frame 1: nine claims placed");
    assert_eq!(report.frags_ahead, 9, "frame 1: all nine ahead of the loop");
    assert_eq!(report.frags_self, 0, "frame 1: none in the hitting slot");
    assert_eq!(report.frags_behind, 0, "frame 1: none behind the loop");
    assert_eq!(
        report.frags_overwritten, 9,
        "frame 1: all nine overwrote live records"
    );
    assert_eq!(
        (post.paras[0].status, post.paras[0].old_status),
        (0, 1),
        "frame 1: the body shot kills the chute, the mirror keeps the byte"
    );
    assert_eq!(
        (post.paras[0].x, post.paras[0].y, post.paras[0].old_y),
        (5, 13, 13),
        "frame 1: the body shot does not move the para"
    );
    assert_eq!(m.current_score(), 6, "frame 1: the hit scores two");
    assert_eq!(post.shrapnel_cursor, 0x0a, "frame 1: the cursor walks nine");
    assert_eq!(d_rng, 0x17b6, "frame 1: the RNG pair lands at $17B6");
    // The score band's units glyph, redrawn 4→6 — P298's law, the hit's two
    // points' only page ink outside the draw rows.
    let units_ink = score_units_ink(4, 6);
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        let addr = usize::from(line(&m, row)) + usize::from(SCORE_UNITS_COLUMN);
        assert_eq!(
            page_after[addr - PAGE] ^ page_before[addr - PAGE],
            units_ink[usize::from(row - SCORE_FIRST_ROW)],
            "score band r{row}: the units glyph 4→6"
        );
    }

    // Law 3: the hit does not retire — and the burst recolors nine ahead.
    assert_eq!(
        post.shrapnel[0].status, 3,
        "frame 1: the hit does not retire the fragment"
    );
    assert_eq!(
        (post.shrapnel[0].x_column, post.shrapnel[0].y),
        (4, 16),
        "frame 1: the hitting fragment moves on"
    );
    for (slot, rec) in post.shrapnel.iter().enumerate().skip(2).take(9) {
        assert_eq!(
            rec.color, 0x03,
            "frame 1 slot {slot}: the burst's color over the fresh"
        );
    }
    for &slot in &[1usize, 12, 13] {
        assert_eq!(
            post.shrapnel[slot].color, 0x08,
            "frame 1 slot {slot}: the un-hit fresh color"
        );
    }
    assert_eq!(
        post.shrapnel[11].status, 0,
        "frame 1 slot 11: dead by the frame's own status leg"
    );

    // The frame-1 page delta, region-exhaustive: twenty-eight bytes in all
    // 8192, every one inside the draw rows 17..=26 or the score band's
    // units column.
    let inked = page_before
        .iter()
        .zip(&page_after)
        .filter(|(&b, &a)| b != a)
        .count();
    assert_eq!(inked, 28, "frame 1: the inked bytes, whole 8K");
    for row in 0u8..192 {
        let base = usize::from(line(&m, row));
        for col in 0u8..40 {
            let addr = base + usize::from(col);
            if page_before[addr - PAGE] == page_after[addr - PAGE] {
                continue;
            }
            let in_draw = (17..=26).contains(&row);
            let in_band = col == SCORE_UNITS_COLUMN
                && (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row);
            assert!(
                in_draw || in_band,
                "frame 1: ink outside the two regions at r{row} c{col}"
            );
        }
    }

    // ---- Frame 2: the aftermath — the plain law returns. ----
    let page_before2 = page_bytes(&m);
    let mut d_slots2 = post.shrapnel;
    let mut d_paras2 = post.paras;
    let mut d_fliers2 = post.fliers;
    let mut d_rng2 = u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8);
    let mut d_score2 = post.score;
    let mut d_cursor2 = post.shrapnel_cursor;
    let gun2 = m.peek(GUN_EXPLODING);
    arm_call(&mut m, FRAME_ENTRY);
    step_until(&mut m, RETURN_STUB, 8000);
    let page_after2 = page_bytes(&m);
    let post2 = m.domain_snapshot();

    let mut page2 = Screen::from_page(&page_before2).expect("a whole page");
    let report2 = {
        let mut world = ShrapnelPageWorld {
            paras: &mut d_paras2,
            fliers: &mut d_fliers2,
        };
        let mut tails = ShrapnelTails {
            score: &mut d_score2,
            shrapnel_cursor: &mut d_cursor2,
            report: ShrapnelTailReport::default(),
        };
        update_shrapnel_with_page_and_tails(
            &mut d_slots2,
            &mut d_rng2,
            gun2,
            &mut world,
            &mut tails,
            &mut page2,
        );
        tails.report
    };

    // Law 4: the composition matches the machine again, and no tail fires.
    assert_eq!(page2.page(), &page_after2[..], "frame 2: the whole 8K");
    assert_eq!(d_slots2, post2.shrapnel, "frame 2: the fourteen slots");
    assert_eq!(d_paras2, post2.paras, "frame 2: the paras");
    assert_eq!(d_fliers2, post2.fliers, "frame 2: the fliers");
    assert_eq!(
        d_rng2,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "frame 2: the RNG pair"
    );
    assert_eq!(d_score2, post2.score, "frame 2: the score");
    assert_eq!(d_cursor2, post2.shrapnel_cursor, "frame 2: the cursor");
    assert_eq!(
        (
            report2.hit_tails,
            report2.frag_attempts,
            report2.frags,
            report2.frags_ahead,
            report2.frags_self,
            report2.frags_behind,
            report2.frags_overwritten
        ),
        (0, 0, 0, 0, 0, 0, 0),
        "frame 2: no tail fires"
    );

    // The plain law: the frame's whole-page delta is exactly erase + draw
    // of the post-hit records — P303/P304's law 1 on the mixed board.
    let mut plain = Screen::from_page(&page_before2).expect("a whole page");
    let _erased2 = shrapnel_erase_pass(&mut plain, &post.shrapnel);
    for rec in &post.shrapnel {
        shrapnel_draw_leg(&mut plain, rec);
    }
    assert_eq!(
        plain.page(),
        &page_after2[..],
        "frame 2: the plain law, whole 8K"
    );

    // The named readings: the dead para stays dead, the score and cursor
    // hold, the dead slot's live fields are a no-op, and the mixed board
    // keeps moving.
    assert_eq!(
        (
            post2.paras[0].status,
            post2.paras[0].old_status,
            post2.paras[0].x,
            post2.paras[0].y,
            post2.paras[0].old_y
        ),
        (0, 1, 5, 13, 13),
        "frame 2: the dead para stays dead"
    );
    assert_eq!(m.current_score(), 6, "frame 2: the score holds");
    assert_eq!(post2.shrapnel_cursor, 0x0a, "frame 2: the cursor holds");
    assert_eq!(d_rng2, 0x40d1, "frame 2: the RNG pair lands at $40D1");
    let dead1 = post.shrapnel[11];
    let dead2 = post2.shrapnel[11];
    assert_eq!(
        (
            dead2.x_column,
            dead2.x_pixel_x8,
            dead2.y,
            dead2.status,
            dead2.color
        ),
        (
            dead1.x_column,
            dead1.x_pixel_x8,
            dead1.y,
            dead1.status,
            dead1.color
        ),
        "frame 2 slot 11: the dead slot's live fields are a no-op"
    );
    assert_eq!(
        post2.shrapnel[0].status, 3,
        "frame 2: the promoted fragment is still in the field"
    );
    for (slot, rec) in post2.shrapnel.iter().enumerate().skip(2).take(9) {
        assert_eq!(
            rec.color, 0x03,
            "frame 2 slot {slot}: the burst color persists"
        );
    }
}

/// P306: the built board the three chute-pop witnesses share — P302-P305's
/// real `$85` landing at column 5 promoted at slot 0 to status 3 (the `$5354`
/// large-fragment gate) with one lit pixel under its `$5460` gate block, plus
/// one para parked so that the sweep's row offset is `dy = fragment.y -
/// para.old_y`. `freefall` hands that para over as a record that already fell
/// free (`$FF`/`$FF`) — the state the strip's unconditional `STA` (`$5504`)
/// cannot change.
fn p306_board(dy: i16, freefall: bool) -> (SemanticMachine, Shrapnel, [u8; 10]) {
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the spray leg");
    assert_eq!(m.current_score(), 4, "the spray scores four");
    let rec = m.domain_snapshot().shrapnel[0];
    assert_eq!(
        (rec.x_column, rec.y, rec.status, rec.color),
        (5, 18, 1, 0x08),
        "slot 0: the fresh fragment at column 5, row 18"
    );
    let frag = Shrapnel { status: 3, ..rec };
    poke_record(&mut m, 0, &frag);
    let mut target = para(1, frag.x_column, frag.y.wrapping_sub(dy as u8));
    if freefall {
        target.status = 0xff;
        target.old_status = 0xff;
    }
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = target;
    write_paras(&mut m, &paras);
    // P305's law: the gate needs a sprite bit **and** page ink, and the
    // chain's own ink never reaches the gate block — so poke one cell.
    let bits = shrapnel_bitmap(3, frag.x_pixel_x8 >> 3);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    assert_eq!(lit, 2, "the first lit sprite byte of window (3, fine 0)");
    let gate_addr = line(&m, frag.y + (lit / 2) as u8) + u16::from(frag.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);
    let pre = m.domain_snapshot();
    assert_eq!(
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        0xa344,
        "the landing leaves the RNG pair at $A344"
    );
    assert_eq!(pre.shrapnel_cursor, 0x01, "the cursor starts at one");
    assert_eq!(m.peek(GUN_EXPLODING), 0, "the gun is quiet");
    assert!(
        pre.fliers.iter().all(|f| !f.is_active()),
        "the board has no fliers",
    );
    (m, frag, bits)
}

/// One `$52EE` frame on a built board: the machine's fused frame, and the
/// domain composition [`update_shrapnel_with_page_and_tails`] run on the same
/// pre-frame state. The first law of every P306 witness is that the two agree
/// on everything the frame can touch.
struct P306Frame {
    page_before: Vec<u8>,
    page_after: Vec<u8>,
    /// The domain's own page after the frame — the other half of law 1.
    page: Screen,
    /// What the board says after the frame.
    post: DomainSnapshot,
    /// What the domain composition says, on the same premise.
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    paras: [Para; PARA_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    rng: u16,
    score: Bcd16,
    cursor: u8,
    report: ShrapnelTailReport,
}

fn p306_frame(m: &mut SemanticMachine) -> P306Frame {
    let pre = m.domain_snapshot();
    let page_before = page_bytes(m);
    let mut slots = pre.shrapnel;
    let mut paras = pre.paras;
    let mut fliers = pre.fliers;
    let mut rng = u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8);
    let mut score = pre.score;
    let mut cursor = pre.shrapnel_cursor;
    let gun = m.peek(GUN_EXPLODING);
    arm_call(m, FRAME_ENTRY);
    step_until(m, RETURN_STUB, 8000);
    let page_after = page_bytes(m);
    let post = m.domain_snapshot();
    let mut page = Screen::from_page(&page_before).expect("a whole page");
    let report = {
        let mut world = ShrapnelPageWorld {
            paras: &mut paras,
            fliers: &mut fliers,
        };
        let mut tails = ShrapnelTails {
            score: &mut score,
            shrapnel_cursor: &mut cursor,
            report: ShrapnelTailReport::default(),
        };
        update_shrapnel_with_page_and_tails(
            &mut slots, &mut rng, gun, &mut world, &mut tails, &mut page,
        );
        tails.report
    };
    P306Frame {
        page_before,
        page_after,
        page,
        post,
        slots,
        paras,
        fliers,
        rng,
        score,
        cursor,
        report,
    }
}

/// Every changed pixel of a frame's page delta, as `(row, column)`.
fn p306_ink(m: &SemanticMachine, before: &[u8], after: &[u8]) -> Vec<(u8, u8)> {
    let mut inked = Vec::new();
    for row in 0u8..192 {
        let base = usize::from(line(m, row));
        for col in 0u8..40 {
            let addr = base + usize::from(col);
            if before[addr - PAGE] != after[addr - PAGE] {
                inked.push((row, col));
            }
        }
    }
    inked
}

/// Law 1 (the frame): a hit frame is the domain composition's, byte for byte —
/// the whole 8K, the fourteen slots, the paras, the fliers, the RNG pair, the
/// score and the cursor. On a hit frame the plain erase-then-draw law does
/// not apply (the tail rewrote slots mid-frame), so the composition *is* the
/// law here, as in P305.
///
/// Law 2 (`$5504`-`$5511`): a **chute-row** contact strips the chute —
/// `status ← $FF`, the record survives as free fall, its position unmoved, the
/// `old_status` mirror left alone.
///
/// Law 3 (`$5527`-`$553B`): the strip's tail is a type-1 burst at the para's
/// drawn position and **no score**: four fragments, every one ahead of the
/// hitting slot, each overwriting a live record; the cursor walks four
/// (1 → `$05`); the frame's page ink stays inside the shrapnel draw rows, with
/// nothing at all in the score band — the two points' glyph P305's body shot
/// had to pay for is simply absent here.
///
/// Law 4: the strip does not retire the record from the sweep. The same
/// fragment, one frame later and two rows higher, meets the same `$FF` record
/// again through the negative (`$FC`-`$FF`) window and pops it again: the
/// `STA` writes the byte the record already holds, yet the burst runs a second
/// time (three fragments, cursor `$05` → `$08`) and still pays nothing.
#[test]
fn a_chute_row_hit_strips_the_chute_for_free_and_the_same_fragment_pops_again() {
    // dy = fragment.y - para.old_y = +1: the sweep's first AND lands on
    // para_row 2, inside the chute rows.
    let (mut m, frag, bits) = p306_board(1, false);
    let pre = m.domain_snapshot();
    assert_eq!(
        (
            pre.paras[0].status,
            pre.paras[0].old_status,
            pre.paras[0].x,
            pre.paras[0].y,
            pre.paras[0].old_y
        ),
        (1, 1, 5, 17, 17),
        "the open chute one row above the fragment"
    );
    assert_eq!(
        shrapnel_hits_para(&frag, &pre.paras, &bits),
        Some(ShrapnelParaHit::ChutePop { slot: 0 }),
        "the classifier's own answer for this geometry"
    );

    // ---- Frame 1: the strip. ----
    let f1 = p306_frame(&mut m);
    assert_eq!(f1.slots, f1.post.shrapnel, "frame 1: the fourteen slots");
    assert_eq!(f1.paras, f1.post.paras, "frame 1: the paras");
    assert_eq!(f1.fliers, f1.post.fliers, "frame 1: the fliers");
    assert_eq!(
        f1.rng,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "frame 1: the RNG pair"
    );
    assert_eq!(f1.score, f1.post.score, "frame 1: the score");
    assert_eq!(f1.cursor, f1.post.shrapnel_cursor, "frame 1: the cursor");
    assert_eq!(f1.page.page(), &f1.page_after[..], "frame 1: the whole 8K");

    // Law 2: the strip itself.
    assert_eq!(
        (
            f1.post.paras[0].status,
            f1.post.paras[0].old_status,
            f1.post.paras[0].x,
            f1.post.paras[0].y,
            f1.post.paras[0].old_y
        ),
        (0xff, 1, 5, 17, 17),
        "frame 1: the chute is stripped, the record survives, nothing moves"
    );
    assert!(
        f1.post.paras[0].is_freefall(),
        "frame 1: the stripped para is free fall"
    );

    // Law 3: the type-1 tail, paid in fragments and not in points.
    assert_eq!(f1.report.hit_tails, 1, "frame 1: exactly one hit tail ran");
    assert_eq!(f1.report.frag_attempts, 4, "frame 1: four scheduled");
    assert_eq!(f1.report.frags, 4, "frame 1: four claims placed");
    assert_eq!(f1.report.frags_ahead, 4, "frame 1: all four ahead");
    assert_eq!(f1.report.frags_self, 0, "frame 1: none in the hitting slot");
    assert_eq!(f1.report.frags_behind, 0, "frame 1: none behind the loop");
    assert_eq!(
        f1.report.frags_overwritten, 4,
        "frame 1: all four overwrote live records"
    );
    assert_eq!(
        f1.post.shrapnel_cursor, 0x05,
        "frame 1: the cursor walks four"
    );
    assert_eq!(f1.rng, 0x0a4c, "frame 1: the RNG pair lands at $0A4C");
    assert_eq!(m.current_score(), 4, "frame 1: the strip scores nothing");
    for (slot, rec) in f1.post.shrapnel.iter().enumerate().skip(2).take(4) {
        assert_eq!(
            rec.color, 0x04,
            "frame 1 slot {slot}: the type-1 burst's color"
        );
    }
    for slot in [0usize, 1, 6, 11, 12, 13] {
        assert_eq!(
            f1.post.shrapnel[slot].color, 0x08,
            "frame 1 slot {slot}: untouched by the burst"
        );
    }
    assert_eq!(
        (
            f1.post.shrapnel[0].status,
            f1.post.shrapnel[0].x_column,
            f1.post.shrapnel[0].y
        ),
        (3, 4, 16),
        "frame 1: the hit does not retire the fragment, and it moves on"
    );

    // Law 3's page half: eighteen bytes, all of them in the draw rows, and
    // not one in the score band.
    let ink1 = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink1.len(), 18, "frame 1: the inked bytes, whole 8K");
    assert!(
        ink1.iter().all(|&(row, _)| (18..=26).contains(&row)),
        "frame 1: ink outside the shrapnel draw rows: {ink1:?}"
    );
    let band = SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8;
    assert!(
        !ink1.iter().any(|&(row, _)| band.contains(&row)),
        "frame 1: an unpaid hit drew no score glyph"
    );

    // ---- Frame 2: the same fragment pops the same record again. ----
    let f2 = p306_frame(&mut m);
    assert_eq!(f2.slots, f2.post.shrapnel, "frame 2: the fourteen slots");
    assert_eq!(f2.paras, f2.post.paras, "frame 2: the paras");
    assert_eq!(f2.fliers, f2.post.fliers, "frame 2: the fliers");
    assert_eq!(
        f2.rng,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "frame 2: the RNG pair"
    );
    assert_eq!(f2.score, f2.post.score, "frame 2: the score");
    assert_eq!(f2.cursor, f2.post.shrapnel_cursor, "frame 2: the cursor");
    assert_eq!(f2.page.page(), &f2.page_after[..], "frame 2: the whole 8K");
    // The record the strip left behind is still a sweep target: `status` is
    // not the gate, `status == 0 || old_status == 0` is, and the mirror still
    // holds 1. dy is now 16 - 17 = -1, so this contact comes through the
    // negative window at para_row 0.
    assert_eq!(
        (f2.post.paras[0].status, f2.post.paras[0].old_status),
        (0xff, 1),
        "frame 2: the second pop writes the byte the record already holds"
    );
    assert_eq!(f2.report.hit_tails, 1, "frame 2: a second hit tail ran");
    assert_eq!(f2.report.frags, 3, "frame 2: three more fragments");
    assert_eq!(f2.report.frags_ahead, 3, "frame 2: all three ahead");
    assert_eq!(
        f2.report.frags_overwritten, 3,
        "frame 2: all three overwrote live records"
    );
    assert_eq!(
        f2.post.shrapnel_cursor, 0x08,
        "frame 2: the cursor walks three"
    );
    assert_eq!(f2.rng, 0xa1d8, "frame 2: the RNG pair lands at $A1D8");
    assert_eq!(m.current_score(), 4, "frame 2: still nothing paid");
    // The three claims landed on slots 6, 7, 8 — the cursor's walk ends on 8.
    for (slot, rec) in f2.post.shrapnel.iter().enumerate().skip(6).take(3) {
        assert_eq!(
            rec.color, 0x07,
            "frame 2 slot {slot}: the second burst's color"
        );
    }
    assert_eq!(
        (f2.post.shrapnel[9].status, f2.post.shrapnel[9].color),
        (0, 0x08),
        "frame 2 slot 9: the slot frame 1's motion had killed keeps its old byte",
    );
    let ink2 = p306_ink(&m, &f2.page_before, &f2.page_after);
    assert_eq!(ink2.len(), 32, "frame 2: the inked bytes, whole 8K");
    assert!(
        ink2.iter().all(|&(row, _)| (16..=28).contains(&row)),
        "frame 2: ink outside the draw rows: {ink2:?}"
    );
    assert!(
        !ink2.iter().any(|&(row, _)| band.contains(&row)),
        "frame 2: still no score glyph"
    );
}

/// The classifier's `para_row < 4` cut, measured from both sides on the same
/// built board, with the payment as the observable:
///
/// - `dy = +2` — the sweep's first AND **skips** para_row 3 (window byte 2 is
///   `$88`, the row-3 mask `$41` does not touch it) and lands on para_row 4.
///   The machine answers with the body leg: the record is cleared, two points
///   are paid, the cursor walks nine and the units glyph is redrawn in the
///   score band (rows 180-186). Same fragment, same gate, one row further.
/// - `dy = -4` — one step past the negative window's reach for this sprite:
///   the byte the sweep would read (window byte 8) is `$80`, which masks to
///   nothing. The frame is a plain frame: no tail, no burst, the cursor stays
///   at 1, the score stays at four, the para is not touched.
#[test]
fn the_row_offset_four_separates_the_chute_pop_from_the_body_shot() {
    // ---- dy +2: the body side of the cut. ----
    let (mut m, frag, bits) = p306_board(2, false);
    let pre = m.domain_snapshot();
    assert_eq!(
        (pre.paras[0].y, pre.paras[0].old_y),
        (16, 16),
        "the open chute two rows above the fragment"
    );
    assert_eq!(
        shrapnel_hits_para(&frag, &pre.paras, &bits),
        Some(ShrapnelParaHit::BodyShot { slot: 0 }),
        "the first AND skips row 3 and lands on para_row 4"
    );
    let f1 = p306_frame(&mut m);
    assert_eq!(f1.slots, f1.post.shrapnel, "body side: the fourteen slots");
    assert_eq!(f1.paras, f1.post.paras, "body side: the paras");
    assert_eq!(
        f1.page.page(),
        &f1.page_after[..],
        "body side: the whole 8K"
    );
    assert_eq!(
        (f1.post.paras[0].status, f1.post.paras[0].old_status),
        (0, 1),
        "body side: the record is killed, the mirror keeps the byte"
    );
    assert_eq!(m.current_score(), 6, "body side: two points paid");
    assert_eq!(
        f1.post.shrapnel_cursor, 0x0a,
        "body side: the kind-0 burst walks nine"
    );
    assert_eq!(f1.rng, 0x17b6, "body side: the RNG pair lands at $17B6");
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 27, "body side: the inked bytes, whole 8K");
    let units_ink = score_units_ink(4, 6);
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        let addr = usize::from(line(&m, row)) + usize::from(SCORE_UNITS_COLUMN);
        assert_eq!(
            f1.page_after[addr - PAGE] ^ f1.page_before[addr - PAGE],
            units_ink[usize::from(row - SCORE_FIRST_ROW)],
            "body side r{row}: the units glyph 4→6"
        );
        assert!(
            ink.iter()
                .any(|&(r, c)| r == row && c == SCORE_UNITS_COLUMN),
            "body side r{row}: the paid glyph shows in the delta"
        );
    }

    // ---- dy -4: past the window, no leg runs at all. ----
    let (mut m, frag, bits) = p306_board(-4, false);
    let pre = m.domain_snapshot();
    assert_eq!(
        (pre.paras[0].y, pre.paras[0].old_y),
        (22, 22),
        "the open chute four rows below the fragment"
    );
    assert_eq!(
        shrapnel_hits_para(&frag, &pre.paras, &bits),
        None,
        "window byte 8 masks to nothing: no contact"
    );
    let f1 = p306_frame(&mut m);
    assert_eq!(
        f1.slots, f1.post.shrapnel,
        "no-hit side: the fourteen slots"
    );
    assert_eq!(f1.paras, f1.post.paras, "no-hit side: the paras");
    assert_eq!(
        f1.page.page(),
        &f1.page_after[..],
        "no-hit side: the whole 8K"
    );
    assert_eq!(f1.report.hit_tails, 0, "no-hit side: no tail ran");
    assert_eq!(f1.report.frags, 0, "no-hit side: no fragment spawned");
    assert_eq!(
        f1.post.shrapnel_cursor, 0x01,
        "no-hit side: the cursor never moved"
    );
    assert_eq!(m.current_score(), 4, "no-hit side: nothing paid");
    assert_eq!(
        (
            f1.post.paras[0].status,
            f1.post.paras[0].old_status,
            f1.post.paras[0].x,
            f1.post.paras[0].y,
            f1.post.paras[0].old_y
        ),
        (1, 1, 5, 22, 22),
        "no-hit side: the para is not touched"
    );
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 20, "no-hit side: the frame still draws");
    assert!(
        ink.iter().all(|&(row, _)| (18..=28).contains(&row)),
        "no-hit side: ink outside the draw rows: {ink:?}"
    );
}

/// `$5504`'s `LDA #$FF`/`STA` pair is unconditional, so for a record that has
/// **already** fallen free the strip's only visible effect is its tail:
///
/// - `dy = +1` on a `$FF`/`$FF` record: both bytes come out exactly as they
///   went in, yet the frame is not plain — one hit tail ran, four fragments
///   landed (cursor 1 → `$05`), the score stayed at four and the score band
///   stayed blank. A burst the record cannot show.
/// - `dy = +5` on the same record: the body leg's write is guarded by
///   `$5517 beq` only for the byte, so the kill shows ($FF → 0) and the two
///   points are paid regardless, with the nine-step cursor and the redrawn
///   glyph. Same `$FF` record, same gate, two different legs.
#[test]
fn the_strip_writes_ff_over_a_free_falling_para_and_still_bursts_for_free() {
    // ---- dy +1: the no-op strip with a live tail. ----
    let (mut m, frag, bits) = p306_board(1, true);
    let pre = m.domain_snapshot();
    assert_eq!(
        (pre.paras[0].status, pre.paras[0].old_status),
        (0xff, 0xff),
        "a record that already fell free",
    );
    assert_eq!(
        shrapnel_hits_para(&frag, &pre.paras, &bits),
        Some(ShrapnelParaHit::ChutePop { slot: 0 }),
        "the strip still classifies this contact"
    );
    let f1 = p306_frame(&mut m);
    assert_eq!(f1.slots, f1.post.shrapnel, "strip side: the fourteen slots");
    assert_eq!(f1.paras, f1.post.paras, "strip side: the paras");
    assert_eq!(
        f1.page.page(),
        &f1.page_after[..],
        "strip side: the whole 8K"
    );
    assert_eq!(
        (f1.post.paras[0].status, f1.post.paras[0].old_status),
        (0xff, 0xff),
        "strip side: the unconditional write changed neither byte"
    );
    assert_eq!(f1.report.hit_tails, 1, "strip side: the tail still ran");
    assert_eq!(f1.report.frags, 4, "strip side: four fragments anyway");
    assert_eq!(
        f1.post.shrapnel_cursor, 0x05,
        "strip side: the cursor still walks four"
    );
    assert_eq!(
        f1.rng, 0x0a4c,
        "strip side: the same RNG endpoint as the paid-for-nothing pop"
    );
    assert_eq!(m.current_score(), 4, "strip side: nothing paid");
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 18, "strip side: the inked bytes, whole 8K");
    let band = SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8;
    assert!(
        !ink.iter().any(|&(row, _)| band.contains(&row)),
        "strip side: a free-fall strip drew no score glyph: {ink:?}"
    );

    // ---- dy +5: the body leg on the same $FF record. ----
    let (mut m, frag, bits) = p306_board(5, true);
    let pre = m.domain_snapshot();
    assert_eq!(
        (pre.paras[0].status, pre.paras[0].old_status, pre.paras[0].y),
        (0xff, 0xff, 13),
        "the same kind of record, five rows up"
    );
    assert_eq!(
        shrapnel_hits_para(&frag, &pre.paras, &bits),
        Some(ShrapnelParaHit::BodyShot { slot: 0 }),
        "and a body row"
    );
    let f1 = p306_frame(&mut m);
    assert_eq!(f1.slots, f1.post.shrapnel, "kill side: the fourteen slots");
    assert_eq!(f1.paras, f1.post.paras, "kill side: the paras");
    assert_eq!(
        f1.page.page(),
        &f1.page_after[..],
        "kill side: the whole 8K"
    );
    assert_eq!(
        (f1.post.paras[0].status, f1.post.paras[0].old_status),
        (0, 0xff),
        "kill side: the guarded write clears the byte, the mirror keeps $FF"
    );
    assert_eq!(
        m.current_score(),
        6,
        "kill side: the two points are paid anyway"
    );
    assert_eq!(f1.post.shrapnel_cursor, 0x0a, "kill side: nine fragments");
    assert_eq!(f1.rng, 0x17b6, "kill side: the RNG pair lands at $17B6");
}

#[test]
#[ignore = "P299 probe: the collateral spray's shrapnel burst"]
fn probe_p299_spray_shrapnel_burst() {
    let mut m = empty_board_frame(0, 400);
    let before_active = m
        .domain_snapshot()
        .shrapnel
        .iter()
        .filter(|s| s.is_active())
        .count();
    let (_before_page, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    let landing_leg = pass.landings.first().map(|l| l.leg);
    let snap = m.domain_snapshot();
    println!(
        "before_active={before_active} leg={landing_leg:?} score_delta={} rng_before={:?} rng_after={:?}",
        pass.score_delta, pass.rng_before, pass.rng_after
    );
    let active_slots: Vec<usize> = snap
        .shrapnel
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_active())
        .map(|(i, _)| i)
        .collect();
    println!(
        "after active slot count={} slots={:?}",
        active_slots.len(),
        active_slots
    );
    for (slot, s) in snap.shrapnel.iter().enumerate() {
        if s.is_active() {
            println!(
                "  slot {slot}: x_col={} y={} status={:#04x} color={:#04x} xvel={} yvel={} old_status={:#04x} old_y={}",
                s.x_column, s.y, s.status, s.color, s.x_velocity, s.y_velocity, s.old_status, s.old_y
            );
        }
    }
}

#[test]
#[ignore = "P302 probe: the landing step's whole-page delta, then the same-session $52EE frame"]
fn probe_p302_chain_ink_attribution() {
    // Step 1: the real landing on the empty board; the whole-page delta.
    let mut m = empty_board_frame(0, 400);
    let (before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    println!(
        "step1: leg={:?} score_delta={} rng_before={:?} rng_after={:?}",
        pass.landings.first().map(|l| l.leg),
        pass.score_delta,
        pass.rng_before,
        pass.rng_after
    );
    let after1 = page_of(&m);
    let total_diff = before.iter().zip(&after1).filter(|(&b, &a)| b != a).count();
    println!(
        "step1: whole-page diff bytes = {total_diff} / {}",
        after1.len()
    );
    let mut cells: Vec<(u8, u8)> = Vec::new();
    for row in 0u8..192 {
        let base = usize::from(line(&m, row));
        for col in 0u8..40 {
            let addr = base + usize::from(col);
            if before[addr - PAGE] != after1[addr - PAGE] {
                cells.push((row, col));
            }
        }
    }
    println!("step1: in-line diff cells = {}", cells.len());
    let cols: BTreeSet<u8> = cells.iter().map(|&(_, c)| c).collect();
    for col in cols {
        let rows: Vec<u8> = cells
            .iter()
            .filter(|&&(_, c)| c == col)
            .map(|&(r, _)| r)
            .collect();
        println!("  col {col}: rows {rows:?}");
    }
    // The expected delta: spray body at the stop rows, the scoreboard band
    // formula, nothing else.
    let tables = read_tables(&m);
    let spray = spray_rows(&tables, 16);
    println!(
        "step1: spray_rows(h16) = {spray:?} stop_row[15] = {}",
        tables.stop_row[15]
    );
    let mut want = vec![0u8; after1.len()];
    if let Some((lo, hi)) = spray {
        for (row, byte) in (lo..=hi).zip(&BODY_MASK) {
            let addr = usize::from(line(&m, row)) + 5;
            want[addr - PAGE] ^= *byte;
        }
    }
    let ink = scoreboard_ink(0, 4);
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        for (digit, col) in (SCORE_FIRST_COLUMN..=SCORE_FIRST_COLUMN + 3).enumerate() {
            let addr = usize::from(line(&m, row)) + usize::from(col);
            want[addr - PAGE] ^= ink[digit][usize::from(row - SCORE_FIRST_ROW)];
        }
    }
    let mut mism1_total = 0usize;
    let mut mism1_first: Vec<(u8, u8, u8, u8)> = Vec::new();
    for row in 0u8..192 {
        let base = usize::from(line(&m, row));
        for col in 0u8..40 {
            let addr = base + usize::from(col);
            let got = before[addr - PAGE] ^ after1[addr - PAGE];
            if got != want[addr - PAGE] {
                mism1_total += 1;
                if mism1_first.len() < 12 {
                    mism1_first.push((row, col, want[addr - PAGE], got));
                }
            }
        }
    }
    println!(
        "step1: formula mismatches = {mism1_total}, first 12 (row, col, want, got) = {mism1_first:?}"
    );

    // The board state at frame time.
    let snap = m.domain_snapshot();
    let active_paras = snap.paras.iter().filter(|p| p.is_active()).count();
    let active_fliers = snap.fliers.iter().filter(|f| f.is_active()).count();
    let burst = snap.shrapnel;
    let burst_active = burst.iter().filter(|s| s.is_active()).count();
    println!(
        "frame state: paras={active_paras} fliers={active_fliers} shrapnel_active={burst_active} gun_exploding={gun:#04x} rng=[{rng_lo:#04x},{rng_hi:#04x}]",
        gun = m.peek(GUN_EXPLODING),
        rng_lo = m.peek(RNG),
        rng_hi = m.peek(RNG + 1)
    );

    // Step 2: the same-session $52EE frame on the live page.
    let before2 = page_bytes(&m);
    arm_call(&mut m, FRAME_ENTRY);
    let steps = step_until(&mut m, RETURN_STUB, 8000);
    let after2 = page_bytes(&m);
    println!("step2: the frame took {steps} steps to reach the stub");
    let mut page = Screen::from_page(&before2).expect("the live page is a whole page");
    let touched = shrapnel_erase_pass(&mut page, &burst);
    for rec in &burst {
        shrapnel_draw_leg(&mut page, rec);
    }
    let mut mism2_total = 0usize;
    let mut mism2_first: Option<(usize, u8, u8)> = None;
    for (i, (&w, &g)) in page.page().iter().zip(&after2).enumerate() {
        if w != g {
            mism2_total += 1;
            if mism2_first.is_none() {
                mism2_first = Some((i, w, g));
            }
        }
    }
    println!(
        "step2: formula mismatches = {mism2_total} / 8192, first = {mism2_first:?}, touched = {} of 14",
        touched.iter().filter(|&&t| t).count()
    );
    // Post-frame record drift (the integrate), for reading only.
    let after_snap = m.domain_snapshot();
    for (slot, (b, a)) in burst.iter().zip(&after_snap.shrapnel).enumerate() {
        if b.is_active() && (b.y != a.y || b.x_column != a.x_column) {
            println!(
                "  slot {slot}: moved ({}, {}) -> ({}, {})",
                b.x_column, b.y, a.x_column, a.y
            );
        }
    }
}

#[test]
#[ignore = "P303 probe: the multi-frame $52EE chain — formula, mirrors, drift, retirements"]
fn probe_p303_chain_frames() {
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    let mut prev = m.domain_snapshot().shrapnel;
    let mut page_before = page_bytes(&m);
    for frame in 1u32..=3 {
        arm_call(&mut m, FRAME_ENTRY);
        step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let cur = m.domain_snapshot().shrapnel;
        // The frame formula on the pre-frame records.
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let touched = shrapnel_erase_pass(&mut page, &prev);
        for rec in &prev {
            shrapnel_draw_leg(&mut page, rec);
        }
        let mut mism = 0usize;
        let mut first: Option<(usize, u8, u8)> = None;
        for (i, (&w, &g)) in page.page().iter().zip(&page_after).enumerate() {
            if w != g {
                mism += 1;
                if first.is_none() {
                    first = Some((i, w, g));
                }
            }
        }
        println!(
            "frame {frame}: formula mismatches={mism} first={first:?} touched={}/14 prev_active={}",
            touched.iter().filter(|&&t| t).count(),
            prev.iter().filter(|s| s.is_active()).count()
        );
        // The mirror law: this frame's old_* mirrors == the previous frame's live fields.
        let mut mirror_bad = 0;
        for (i, (c, p)) in cur.iter().zip(&prev).enumerate() {
            if c.old_x_pixel_x8 != p.x_pixel_x8
                || c.old_x_column != p.x_column
                || c.old_y != p.y
                || c.old_status != p.status
                || c.old_color != p.color
            {
                mirror_bad += 1;
                println!(
                    "  slot {i}: mirror=({:#04x},{},{},{:#04x},{:#04x}) prev_live=({:#04x},{},{},{:#04x},{:#04x})",
                    c.old_x_pixel_x8, c.old_x_column, c.old_y, c.old_status, c.old_color,
                    p.x_pixel_x8, p.x_column, p.y, p.status, p.color
                );
            }
        }
        println!("frame {frame}: mirror mismatches = {mirror_bad} / 14");
        // Drift and retirement readings.
        let mut moved = 0usize;
        let mut retired = 0usize;
        for (i, (c, p)) in cur.iter().zip(&prev).enumerate() {
            if p.y != c.y || p.x_column != c.x_column || p.x_pixel_x8 != c.x_pixel_x8 {
                moved += 1;
            }
            if p.is_active() && !c.is_active() {
                retired += 1;
                println!(
                    "  slot {i}: retired in frame {frame} (status {:#04x} -> 0)",
                    p.status
                );
            }
        }
        println!(
            "frame {frame}: moved={moved} retired={retired} active_now={}",
            cur.iter().filter(|s| s.is_active()).count()
        );
        prev = cur;
        page_before = page_after;
    }
}

#[test]
#[ignore = "P304 probe: the retirement regime of the $52EE chain — forty frames"]
fn probe_p304_retirement_regime() {
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    let mut prev = m.domain_snapshot().shrapnel;
    let mut page_before = page_bytes(&m);
    let mut total_retirements = 0usize;
    let mut first_retirement: Option<u32> = None;
    for frame in 1u32..=40 {
        arm_call(&mut m, FRAME_ENTRY);
        step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let cur = m.domain_snapshot().shrapnel;
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let touched = shrapnel_erase_pass(&mut page, &prev);
        for rec in &prev {
            shrapnel_draw_leg(&mut page, rec);
        }
        let mism = page
            .page()
            .iter()
            .zip(&page_after)
            .filter(|(&w, &g)| w != g)
            .count();
        let mirror_bad = cur
            .iter()
            .zip(&prev)
            .filter(|(c, p)| {
                c.old_x_pixel_x8 != p.x_pixel_x8
                    || c.old_x_column != p.x_column
                    || c.old_y != p.y
                    || c.old_status != p.status
                    || c.old_color != p.color
            })
            .count();
        let retired: Vec<usize> = cur
            .iter()
            .zip(&prev)
            .enumerate()
            .filter(|(_, (c, p))| p.is_active() && !c.is_active())
            .map(|(i, _)| i)
            .collect();
        let active = cur.iter().filter(|s| s.is_active()).count();
        if !retired.is_empty() {
            if first_retirement.is_none() {
                first_retirement = Some(frame);
            }
            total_retirements += retired.len();
            for i in &retired {
                let p = &prev[*i];
                println!(
                    "  frame {frame} slot {i}: retired pre=(status {:#04x}, xcol {}, xpix {:#04x}, y {}, yvel {:#04x}, color {:#04x})",
                    p.status, p.x_column, p.x_pixel_x8, p.y, p.y_velocity, p.color
                );
            }
        }
        if frame <= 6 || frame % 5 == 0 || !retired.is_empty() {
            println!(
                "frame {frame}: mism={mism} mirror_bad={mirror_bad} touched={}/14 active={active}",
                touched.iter().filter(|&&t| t).count()
            );
        }
        prev = cur;
        page_before = page_after;
    }
    println!(
        "P304: first_retirement={first_retirement:?} total_retirements={total_retirements} over 40 frames"
    );
}

#[test]
#[ignore = "P305 probe: the collision leg on the chain's built board — a promoted fragment under a poked para"]
fn probe_p305_collision_on_chain() {
    // The chain's premise in every variant: the same real landing P302-P304
    // witnessed. The built board adds one promoted fragment (status 3 — the
    // parity rule's gate), one poked chute para five rows above it, and —
    // in the lit variant — one pixel under its gate block. Two frames run:
    // the hit frame and the aftermath.
    p305_probe_run("A slot0 unlit", 0, false);
    p305_probe_run("B slot0 lit", 0, true);
    p305_probe_run("C slot13 unlit", 13, false);
}

fn p305_probe_run(name: &str, promote: usize, light: bool) {
    println!("=== P305 variant {name} ===");
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    let land = m.domain_snapshot();
    println!(
        "landing: score={:?} rng=[{:#04x},{:#04x}] cursor={:#04x}",
        land.score,
        m.peek(RNG),
        m.peek(RNG + 1),
        land.shrapnel_cursor
    );
    let rec = land.shrapnel[promote];
    println!(
        "  target: xcol {} xpix {:#04x} (fine {}) y {} status {:#04x} color {:#04x} xvel {:#04x} yvel {:#04x}",
        rec.x_column,
        rec.x_pixel_x8,
        rec.x_pixel_x8 >> 3,
        rec.y,
        rec.status,
        rec.color,
        rec.x_velocity,
        rec.y_velocity
    );
    // Promote the fragment: the same record at status 3.
    poke_record(&mut m, promote, &Shrapnel { status: 3, ..rec });
    // The para: an open chute five rows above the fragment — the body-row
    // recipe (dy 5).
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, rec.x_column, rec.y.wrapping_sub(5));
    write_paras(&mut m, &paras);
    // The optional lit pixel: one gate-block cell whose sprite bit is set.
    if light {
        let bits = shrapnel_bitmap(3, rec.x_pixel_x8 >> 3);
        match (0..10usize).find(|&k| bits[k] & 0x7f != 0) {
            Some(k) => {
                let row = rec.y.wrapping_add((k / 2) as u8);
                let col = rec.x_column.wrapping_add((k % 2) as u8);
                let addr = line(&m, row) + u16::from(col);
                m.poke(addr, m.peek(addr) | 0x7f);
                println!("  lit cell ({col}, {row}) from bitmap byte {k}");
            }
            None => println!("  no lit cell: every sprite byte masks to zero"),
        }
    }
    // The built board's state — the frame's and the domain's shared premise.
    let mut pre = m.domain_snapshot();
    println!(
        "built: score={:?} rng=[{:#04x},{:#04x}] cursor={:#04x} gun={:#04x} paras={} fliers={}",
        pre.score,
        m.peek(RNG),
        m.peek(RNG + 1),
        pre.shrapnel_cursor,
        m.peek(GUN_EXPLODING),
        pre.paras.iter().filter(|p| p.is_active()).count(),
        pre.fliers.iter().filter(|f| f.is_active()).count()
    );
    for frame in 1u32..=2 {
        // The machine's fused $52EE frame.
        let page_before = page_bytes(&m);
        let mut d_slots = pre.shrapnel;
        let mut d_paras = pre.paras;
        let mut d_fliers = pre.fliers;
        let mut d_rng = u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8);
        let mut d_score = pre.score;
        let mut d_cursor = pre.shrapnel_cursor;
        let gun = m.peek(GUN_EXPLODING);
        arm_call(&mut m, FRAME_ENTRY);
        let steps = step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let post = m.domain_snapshot();
        // The domain composition on the same pre-frame state.
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let report = {
            let mut world = ShrapnelPageWorld {
                paras: &mut d_paras,
                fliers: &mut d_fliers,
            };
            let mut tails = ShrapnelTails {
                score: &mut d_score,
                shrapnel_cursor: &mut d_cursor,
                report: ShrapnelTailReport::default(),
            };
            update_shrapnel_with_page_and_tails(
                &mut d_slots,
                &mut d_rng,
                gun,
                &mut world,
                &mut tails,
                &mut page,
            );
            tails.report
        };
        println!("  frame {frame}: {steps} steps to the stub");
        let mism = page
            .page()
            .iter()
            .zip(&page_after)
            .filter(|(&w, &g)| w != g)
            .count();
        println!(
            "  frame {frame} parity: page {mism}/8192; score machine={:?} domain={d_score:?}; cursor machine={:#04x} domain={d_cursor:#04x}; rng machine=[{:#04x},{:#04x}] domain={d_rng:#06x}",
            post.score,
            post.shrapnel_cursor,
            m.peek(RNG),
            m.peek(RNG + 1)
        );
        println!(
            "  frame {frame} parity: slots {} / paras {} / fliers {}",
            if d_slots == post.shrapnel {
                "match"
            } else {
                "DIFF"
            },
            if d_paras == post.paras {
                "match"
            } else {
                "DIFF"
            },
            if d_fliers == post.fliers {
                "match"
            } else {
                "DIFF"
            }
        );
        for (i, (w, g)) in d_slots.iter().zip(&post.shrapnel).enumerate() {
            if w != g {
                println!("    frame {frame} slot {i}: domain={w:?} machine={g:?}");
            }
        }
        println!("  frame {frame} report: hit_tails={} attempts={} frags={} ahead={} self={} behind={} overwritten={}",
            report.hit_tails, report.frag_attempts, report.frags, report.frags_ahead,
            report.frags_self, report.frags_behind, report.frags_overwritten);
        for (i, (a, b)) in pre.paras.iter().zip(&post.paras).enumerate() {
            if *a != *b || a.is_active() || b.is_active() {
                println!(
                    "  frame {frame} para {i}: ({:#04x}, x {}, y {}, old_y {}, old_status {:#04x}) -> ({:#04x}, x {}, y {}, old_y {}, old_status {:#04x})",
                    a.status, a.x, a.y, a.old_y, a.old_status,
                    b.status, b.x, b.y, b.old_y, b.old_status
                );
            }
        }
        let mut changed = 0usize;
        for (a, b) in pre.shrapnel.iter().zip(&post.shrapnel) {
            if a != b {
                changed += 1;
            }
        }
        println!("  frame {frame} frag board: {changed} slots changed vs built board");
        for (i, (a, b)) in pre.shrapnel.iter().zip(&post.shrapnel).enumerate() {
            if a != b {
                println!(
                    "    frame {frame} frag {i}: (xcol {}, xpix {:#04x}, y {}, st {:#04x}, co {:#04x}) -> (xcol {}, xpix {:#04x}, y {}, st {:#04x}, co {:#04x})",
                    a.x_column, a.x_pixel_x8, a.y, a.status, a.color,
                    b.x_column, b.x_pixel_x8, b.y, b.status, b.color
                );
            }
        }
        // The page delta: count, bounding box, per-row histogram.
        let mut rows: BTreeMap<u8, usize> = BTreeMap::new();
        let (mut rlo, mut rhi) = (255u8, 0u8);
        let (mut clo, mut chi) = (255u8, 0u8);
        let mut total = 0usize;
        for row in 0u8..192 {
            let base = usize::from(line(&m, row));
            for col in 0u8..40 {
                let addr = base + usize::from(col);
                if page_before[addr - PAGE] != page_after[addr - PAGE] {
                    total += 1;
                    *rows.entry(row).or_insert(0) += 1;
                    rlo = rlo.min(row);
                    rhi = rhi.max(row);
                    clo = clo.min(col);
                    chi = chi.max(col);
                }
            }
        }
        println!("  frame {frame} page delta: {total} bytes, rows {rlo}..{rhi}, cols {clo}..{chi}");
        println!("  frame {frame} page delta rows: {rows:?}");
        // The next frame starts from this state.
        pre.shrapnel = post.shrapnel;
        pre.paras = post.paras;
        pre.fliers = post.fliers;
        pre.score = post.score;
        pre.shrapnel_cursor = post.shrapnel_cursor;
    }
}

#[test]
#[ignore = "P306 probe: the chute-pop leg on the chain's built board - the para_row < 4 half of the classifier plus the $FC..$FF window pair"]
fn probe_p306_chute_pop_on_chain() {
    // The board is P305's (empty board, the same real `$85` landing at column 5,
    // row 18, slot 0 promoted to status 3, one lit gate pixel); only the para's
    // row moves. `dy = fragment.y - para.old_y` is the classifier's row offset,
    // and for the window this landing leaves (status 3, fine 0) the sweep
    // predicts:
    //   dy +1 -> first AND at para_row 2 (chute)      dy 0 -> para_row 1 (chute)
    //   dy -1/-2/-3 -> para_row 0 through the $FC..$FF window (chute)
    //   dy +2 -> the first AND skips para_row 3 and lands on 4 (body) - the
    //            `para_row < 4` boundary seen from the other side
    //   dy -4 -> window byte 8 is blank: no hit at all
    // Variants H/I run the same recipe against a para already in free fall
    // ($FF/$FF), where the chute-pop's `STA` writes the byte it already holds.
    p306_probe_run("A dy +1 open chute", 1, false);
    p306_probe_run("B dy 0 open chute", 0, false);
    p306_probe_run("C dy -1 open chute (negative window)", -1, false);
    p306_probe_run("D dy -2 open chute (negative window)", -2, false);
    p306_probe_run("E dy -3 open chute (negative window)", -3, false);
    p306_probe_run("F dy +2 open chute (body-boundary control)", 2, false);
    p306_probe_run("G dy -4 open chute (window edge, no hit)", -4, false);
    p306_probe_run("H dy +1 free-fall para (no-op write)", 1, true);
    p306_probe_run("I dy +5 free-fall para (body control)", 5, true);
}

fn p306_probe_run(name: &str, dy: i16, freefall: bool) {
    println!("=== P306 variant {name} (dy {dy:+}, freefall {freefall}) ===");
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    let land = m.domain_snapshot();
    let rec = land.shrapnel[0];
    let rec3 = Shrapnel { status: 3, ..rec };
    poke_record(&mut m, 0, &rec3);
    let old_y = rec.y.wrapping_sub(dy as u8);
    let mut target = para(1, rec.x_column, old_y);
    if freefall {
        target.status = 0xff;
        target.old_status = 0xff;
    }
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = target;
    write_paras(&mut m, &paras);
    // The lit pixel: the promoted fragment's window needs page ink under its
    // gate block for $5460 to answer at all (P305's law).
    let bits = shrapnel_bitmap(3, rec.x_pixel_x8 >> 3);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    let gate_addr = line(&m, rec.y + (lit / 2) as u8) + u16::from(rec.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);
    // The classifier's own answer for this geometry, printed next to the
    // machine's readout below.
    let predicted = sabotage_domain::rules::shrapnel_hits_para(&rec3, &paras, &bits);
    println!(
        "  built: frag (xcol {}, y {}, st {:#04x}) para (st {:#04x} old_st {:#04x} x {}, y {}, old_y {}) rng={:#06x} cursor={:#04x} score={:?}",
        rec.x_column,
        rec.y,
        rec3.status,
        target.status,
        target.old_status,
        target.x,
        target.y,
        target.old_y,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        land.shrapnel_cursor,
        land.score,
    );
    println!("  classifier says: {predicted:?}");
    let mut pre = m.domain_snapshot();
    for frame in 1u32..=2 {
        let page_before = page_bytes(&m);
        let mut d_slots = pre.shrapnel;
        let mut d_paras = pre.paras;
        let mut d_fliers = pre.fliers;
        let mut d_rng = u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8);
        let mut d_score = pre.score;
        let mut d_cursor = pre.shrapnel_cursor;
        let gun = m.peek(GUN_EXPLODING);
        arm_call(&mut m, FRAME_ENTRY);
        let steps = step_until(&mut m, RETURN_STUB, 8000);
        let page_after = page_bytes(&m);
        let post = m.domain_snapshot();
        let mut page = Screen::from_page(&page_before).expect("a whole page");
        let report = {
            let mut world = ShrapnelPageWorld {
                paras: &mut d_paras,
                fliers: &mut d_fliers,
            };
            let mut tails = ShrapnelTails {
                score: &mut d_score,
                shrapnel_cursor: &mut d_cursor,
                report: ShrapnelTailReport::default(),
            };
            update_shrapnel_with_page_and_tails(
                &mut d_slots,
                &mut d_rng,
                gun,
                &mut world,
                &mut tails,
                &mut page,
            );
            tails.report
        };
        let mism = page
            .page()
            .iter()
            .zip(&page_after)
            .filter(|(&w, &g)| w != g)
            .count();
        println!(
            "  frame {frame}: {steps} steps; parity page {mism}/8192, slots {}, paras {}, fliers {}, score machine={:?} domain={d_score:?}, cursor machine={:#04x} domain={d_cursor:#04x}, rng machine=[{:#04x},{:#04x}] domain={d_rng:#06x}",
            if d_slots == post.shrapnel { "match" } else { "DIFF" },
            if d_paras == post.paras { "match" } else { "DIFF" },
            if d_fliers == post.fliers { "match" } else { "DIFF" },
            post.score,
            post.shrapnel_cursor,
            m.peek(RNG),
            m.peek(RNG + 1),
        );
        println!(
            "  frame {frame}: report hit_tails={} attempts={} frags={} ahead={} self={} behind={} overwritten={}",
            report.hit_tails, report.frag_attempts, report.frags, report.frags_ahead,
            report.frags_self, report.frags_behind, report.frags_overwritten
        );
        for (i, (a, b)) in pre.paras.iter().zip(&post.paras).enumerate() {
            if a != b || a.is_active() {
                println!(
                    "  frame {frame} para {i}: (st {:#04x}, old_st {:#04x}, x {}, y {}, old_y {}) -> (st {:#04x}, old_st {:#04x}, x {}, y {}, old_y {})",
                    a.status, a.old_status, a.x, a.y, a.old_y,
                    b.status, b.old_status, b.x, b.y, b.old_y
                );
            }
        }
        println!(
            "  frame {frame} machine readout: score {:?} -> {:?}; cursor {:#04x} -> {:#04x}",
            pre.score, post.score, pre.shrapnel_cursor, post.shrapnel_cursor
        );
        let mut rows: BTreeMap<u8, usize> = BTreeMap::new();
        let mut total = 0usize;
        for row in 0u8..192 {
            let base = usize::from(line(&m, row));
            for col in 0u8..40 {
                let addr = base + usize::from(col);
                if page_before[addr - PAGE] != page_after[addr - PAGE] {
                    total += 1;
                    *rows.entry(row).or_insert(0) += 1;
                }
            }
        }
        println!("  frame {frame} page delta: {total} bytes; rows {rows:?}");
        for (i, (a, b)) in pre.shrapnel.iter().zip(&post.shrapnel).enumerate() {
            if a != b {
                println!(
                    "    frame {frame} frag {i}: (xcol {}, xpix {:#04x}, y {}, st {:#04x}, co {:#04x}) -> (xcol {}, xpix {:#04x}, y {}, st {:#04x}, co {:#04x})",
                    a.x_column, a.x_pixel_x8, a.y, a.status, a.color,
                    b.x_column, b.x_pixel_x8, b.y, b.status, b.color
                );
            }
        }
        pre.shrapnel = post.shrapnel;
        pre.paras = post.paras;
        pre.fliers = post.fliers;
        pre.score = post.score;
        pre.shrapnel_cursor = post.shrapnel_cursor;
    }
}

/// P299: the shrapnel half of P293's queue (2) "score/shrapnel draw-pass ink
/// attribution". The `$85` Collateral landing falls through `$4B47` into
/// `$4B4E`, so the spray fires two kind-0 bursts and this seed fills the whole
/// 14-slot field with fresh active fragments (`old_status == 0`) — yet the
/// `$4ABE` boundary paints none of them (P293). This witness spawns the burst
/// for real, then replays the exact field through the fused `$52EE` frame
/// drawer on a dark page and pins the whole 8K as `shrapnel_erase_pass` + one
/// `shrapnel_draw_leg` per slot: the burst's draw-pass ink is the frame
/// drawer's, byte for byte, and the fresh burst's erase leg paints nothing.
#[test]
fn the_collateral_spray_shrapnel_burst_is_attributed_to_the_frame_draw_legs() {
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(pass.landings[0].leg, Leg::Collateral, "the collateral leg");
    assert_eq!(
        pass.score_delta,
        Leg::Collateral.score(),
        "the spray scores four"
    );
    let burst = m.domain_snapshot().shrapnel;
    let active = burst.iter().filter(|s| s.is_active()).count();
    assert!(
        active >= 12,
        "two kind-0 bursts must fill the field, got {active}"
    );
    assert!(
        burst.iter().all(|s| !s.is_active() || s.old_status == 0),
        "a fresh burst carries no erase mirror"
    );

    let mut d = boot_quiet_game(0);
    dark_page(&mut d);
    for addr in RECORD_SPAN {
        d.poke(addr, 0);
    }
    for (index, rec) in burst.iter().enumerate() {
        poke_record(&mut d, index, rec);
    }
    d.poke(RNG, 0x34);
    d.poke(RNG + 1, 0x12);
    d.poke(GUN_EXPLODING, 0);
    let d_before = page_bytes(&d);

    arm_call(&mut d, FRAME_ENTRY);
    step_until(&mut d, RETURN_STUB, 8000);
    let d_machine = page_bytes(&d);

    let mut page = Screen::from_page(&d_before).expect("dark page is a whole page");
    let touched = shrapnel_erase_pass(&mut page, &burst);
    for rec in &burst {
        shrapnel_draw_leg(&mut page, rec);
    }
    assert_eq!(
        page.page(),
        &d_machine[..],
        "the burst's draw-pass ink, whole 8K"
    );
    assert_eq!(
        touched, [false; SHRAPNEL_SLOTS],
        "a fresh burst erases nothing"
    );
}

/// Print probe: the whole ladder, seed by seed, plus every free-fall landing the
/// census saw (normally none).
#[test]
#[ignore = "print probe: the collateral ladder, seed by seed"]
fn observe_collateral_ladder() {
    for seed in SEEDS {
        let census = ride_census(seed, DEEP_FRAMES, Tape::Quiet);
        println!("seed {seed}: {}", census.summary());
        for line in &census.witnesses {
            println!("  seed {seed} {line}");
        }
        for note in &census.notes {
            println!("  seed {seed} {note}");
        }
    }
}

/// Print probe: the same ladder under fire tapes, at several aims and duty
/// cycles, to see whether shooting ever arms the `$FF` latch that the spray leg
/// needs.
#[test]
#[ignore = "print probe: the collateral ladder under fire tapes"]
fn observe_fire_tape_ladder() {
    let tapes = [
        Tape::Fire {
            aim: 0.5,
            on: 3,
            period: 4,
        },
        Tape::Fire {
            aim: 0.5,
            on: 1,
            period: 8,
        },
        Tape::Fire {
            aim: 0.1,
            on: 6,
            period: 6,
        },
        Tape::Fire {
            aim: 0.9,
            on: 6,
            period: 6,
        },
    ];
    for tape in tapes {
        let mut all = Census::default();
        for seed in SEEDS {
            all.merge(&ride_census(seed, FIRE_FRAMES, tape));
        }
        println!("{tape:?}: {}", all.summary());
        for note in &all.notes {
            println!("  {tape:?} {note}");
        }
    }
}

/// Print probe: the same ladder under a sweep tape, which walks the turret across
/// every angle while firing at the usual duty cycle. Read the gun_angle field to pick
/// the sweep period the real test should ride.
#[test]
#[ignore = "print probe: the collateral ladder under a sweeping gun"]
fn observe_sweep_tape_ladder() {
    for sweep in [48.0f64, 96.0, 240.0] {
        let mut all = Census::default();
        for seed in SEEDS {
            all.merge(&ride_census(
                seed,
                FIRE_FRAMES,
                Tape::Sweep {
                    on: 3,
                    period: 4,
                    sweep,
                },
            ));
        }
        println!("sweep {sweep:6.0}: {}", all.summary());
        for note in &all.notes {
            println!("  sweep {sweep:6.0} {note}");
        }
    }
}

/// Frames for one full paddle period on the sweep tapes. Both rungs are ridden
/// so the result does not hang on one gun speed.
const SWEEP_FRAMES: [f64; 2] = [48.0, 96.0];

/// The widest stimulus this rig applies: fire at the usual duty cycle while the
/// paddle covers every angle.
fn sweep_census() -> Census {
    let mut all = Census::default();
    for sweep in SWEEP_FRAMES {
        for seed in SEEDS {
            all.merge(&ride_census(
                seed,
                FIRE_FRAMES,
                Tape::Sweep {
                    on: 3,
                    period: 4,
                    sweep,
                },
            ));
        }
    }
    all
}

/// The sweep rung, in two halves.
///
/// Non-empty first: the tape fired (a shell record is alive on nearly every
/// frame), the turret really covered its range, steps armed records with the
/// permanent latch, 472 frame boundaries carried a live latch, and 14 records
/// landed with bit7 still set - fourteen times what the fixed-aim rides managed.
///
/// Then the half the module is about: every free-fall landing still found a
/// zero-height column, so `$4B25` refused the spray. The leg at `$4B2F` stays
/// unwitnessed under the widest stimulus available here, and the rung that turns
/// it away is the flat column, not the latch.
#[test]
fn a_sweeping_gun_reaches_the_free_fall_rung_but_still_not_the_spray() {
    let all = sweep_census();
    println!("sweep census: {}", all.summary());
    assert!(
        all.shells_alive_frames > 6000,
        "the sweep tape barely fired: shells alive on {} frames",
        all.shells_alive_frames
    );
    let span = all
        .gun_angle_max
        .unwrap_or(0)
        .saturating_sub(all.gun_angle_min.unwrap_or(0));
    assert!(
        span >= 0x28,
        "the gun covered {span:#04X} angle units ({}..{}): not a sweep",
        all.gun_angle_min.unwrap_or(0),
        all.gun_angle_max.unwrap_or(0)
    );
    assert!(
        !all.armed_steps.is_empty(),
        "no step armed a record: the ladder never left the latch rung"
    );
    assert_eq!(all.free_fall_frames, 472, "the latch rung moved");
    assert_eq!(all.free_fall_landings, 14, "the landing rung moved");
    assert_eq!(all.fall_on_pile, 0, "a latched landing found a pile");
    assert_eq!(
        all.no_collateral, all.free_fall_landings,
        "a latched landing did not take the $4B4E refusal"
    );
    assert_eq!(all.collateral, 0, "the spray leg ran");
}

/// The tape corpus for the P294 ceiling census: `(name, tape, frames, ridden
/// frames, left detection-sum max, right detection-sum max, armed walk frames)`
/// — every number measured on the machine (probe run, 56 rides), the quiet
/// row cross-pinning [`QUIET_DEEP`]'s frame total.
const TAPE_CEILINGS: [(&str, Tape, u32, u32, u32, u32, u32); 7] = [
    ("quiet", Tape::Quiet, DEEP_FRAMES, 6226, 5, 5, 796),
    (
        "fire_a75",
        Tape::Fire {
            aim: 0.5,
            on: 3,
            period: 4,
        },
        FIRE_FRAMES,
        5928,
        4,
        5,
        617,
    ),
    (
        "fire_a50",
        Tape::Fire {
            aim: 0.5,
            on: 1,
            period: 8,
        },
        FIRE_FRAMES,
        5519,
        4,
        4,
        826,
    ),
    (
        "fire_a10",
        Tape::Fire {
            aim: 0.1,
            on: 6,
            period: 6,
        },
        FIRE_FRAMES,
        6226,
        5,
        5,
        796,
    ),
    (
        "fire_a90",
        Tape::Fire {
            aim: 0.9,
            on: 6,
            period: 6,
        },
        FIRE_FRAMES,
        6012,
        4,
        0,
        950,
    ),
    (
        "sweep48",
        Tape::Sweep {
            on: 3,
            period: 4,
            sweep: 48.0,
        },
        FIRE_FRAMES,
        6951,
        2,
        1,
        100,
    ),
    (
        "sweep96",
        Tape::Sweep {
            on: 3,
            period: 4,
            sweep: 96.0,
        },
        FIRE_FRAMES,
        7200,
        2,
        4,
        0,
    ),
];

/// Measured (P294): the natural ground ceiling across the whole tape corpus.
///
/// 56 rides — seven tapes (quiet, four fixed-aim fire tapes, two sweep tapes)
/// times the eight seeds, ~45k frame boundaries — never let a ground column
/// pass **4**: the drop guard's own threshold (`ground + lane_counts >= 4`
/// refuses the column in `drop_para`), which keeps the natural lift chain
/// (`$4B73` SafeLanding +1; the value itself is pinned by P95b's landing
/// witness and P292's deep-half lockstep) twelve rows below the height debt
/// 16. P289b's `HeightOutsideTable` decline is therefore corpus-unreachable,
/// and its six per-frame refusal asserts already prove no corpus frame ever
/// read a debt. The per-ride running maximum is 4 from frame zero — the
/// fortress columns 17..20 are born at 4 ([`the_tables_that_gate_the_spray_read_as_listed`])
/// — so the substantive fact is the ceiling, never the equality.
///
/// The detection sums (`sabo_detect`'s 1..=15 / 22..=36, threshold 4) reach
/// **5** on both sides of the corpus, and walks arm on 30 of the 56 rides
/// (4085 armed frames) — natural play does stimulate the walker, yet the
/// ceiling holds: no lift ever found a column at 4 (measured consequence;
/// the busy-scan deferral reading is P292's law, and its sharpest instance is
/// `sweep96`, whose right sum reaches 4 while the tape arms zero walks).
/// `fire_a10` rides frame-identical ground trajectories to `quiet` (aim 0.1
/// never lands a kill that matters): the tape consistency shows up as
/// identical numbers, not as a claim.
///
/// What this does **not** prove: the ceiling is a corpus measurement, not a
/// law proof (a straggler landing on a column that reached 4 is
/// contract-reachable — P289b's reachability note); `walk_frames` counts
/// armed frames, not completed reseats; the busy-scan attribution stays a
/// reading, not a measurement of this batch.
#[test]
fn the_natural_ground_ceiling_holds_at_four_across_the_tape_corpus() {
    for (name, tape, frames, want_ridden, want_left, want_right, want_walk) in TAPE_CEILINGS {
        let mut ridden_total = 0u32;
        let mut tape_left = 0u32;
        let mut tape_right = 0u32;
        let mut tape_walk = 0u32;
        for seed in SEEDS {
            let mut m = boot_quiet_game(seed);
            seed_rng(&mut m, seed);
            let mut ridden = 0u32;
            for frame in 0..frames {
                match tape {
                    Tape::Quiet => {}
                    Tape::Fire { aim, on, period } => {
                        m.set_paddle(0, aim);
                        m.button_down(0, frame % period < on);
                    }
                    Tape::Sweep { on, period, sweep } => {
                        let phase = std::f64::consts::TAU * f64::from(frame) / sweep;
                        m.set_paddle(0, 0.5 + 0.45 * phase.sin());
                        m.button_down(0, frame % period < on);
                    }
                }
                let mut steps = 0u64;
                loop {
                    m.step();
                    steps += 1;
                    if m.cpu.pc == MAIN || m.cpu.pc == KEYLOOP || steps >= 400_000 {
                        break;
                    }
                }
                ridden += 1;
                let edge = read_edge(&m);
                let frame_max = edge.ground.iter().copied().max().unwrap_or(0);
                assert!(
                    frame_max <= 4,
                    "{name} seed {seed} frame {frame}: ground column {frame_max} passed the ceiling"
                );
                let left: u32 = edge.ground[1..=15].iter().map(|h| u32::from(*h)).sum();
                let right: u32 = edge.ground[22..=36].iter().map(|h| u32::from(*h)).sum();
                tape_left = tape_left.max(left);
                tape_right = tape_right.max(right);
                let snap = m.domain_snapshot();
                tape_walk += u32::from(snap.saboteur.walk_in_progress != 0);
                if m.cpu.pc != MAIN {
                    break;
                }
            }
            ridden_total += ridden;
        }
        assert_eq!(ridden_total, want_ridden, "{name}: the ridden frames moved");
        assert_eq!(tape_left, want_left, "{name}: the left detection sum moved");
        assert_eq!(
            tape_right, want_right,
            "{name}: the right detection sum moved"
        );
        assert_eq!(tape_walk, want_walk, "{name}: the armed walk frames moved");
    }
}

// ---------------------------------------------------------------------------
// P307: the flier leg (`$5552` test, `$560B-$562F` tail) on the built board.
// ---------------------------------------------------------------------------

/// `$4345`: the four flier records, ten bytes each — `old_status`/`old_y`/
/// `old_x_column`/`old_x_pixel`/`status`/`y`/`x_column`/`x_pixel`/`x_velocity`/
/// `y_velocity`.
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;

fn p307_write_fliers(m: &mut SemanticMachine, fliers: &[Flier; FLIER_SLOTS]) {
    for slot in 0..FLIER_SLOTS as u16 {
        for field in 0..FLIER_STRIDE {
            m.poke(FLIER_BASE + slot * FLIER_STRIDE + field, 0);
        }
    }
    for (slot, flier) in fliers.iter().enumerate() {
        let base = FLIER_BASE + slot as u16 * FLIER_STRIDE;
        m.poke(base, flier.old_status);
        m.poke(base + 1, flier.old_y);
        m.poke(base + 2, flier.old_x_column);
        m.poke(base + 3, flier.old_x_pixel);
        m.poke(base + 4, flier.status);
        m.poke(base + 5, flier.y);
        m.poke(base + 6, flier.x_column);
        m.poke(base + 7, flier.x_pixel);
        m.poke(base + 8, flier.x_velocity);
        m.poke(base + 9, flier.y_velocity);
    }
}

/// P305/P306's board with **no** target family written yet: the same real
/// `$85` landing (empty board, column 5, height 16, seed 0), slot 0 promoted
/// to status 3, one lit pixel under its gate block. Returns the machine and
/// the promoted record.
fn p307_base() -> (SemanticMachine, Shrapnel, [u8; 10]) {
    let mut m = empty_board_frame(0, 400);
    let (_before, pass) = force_one_pass(&mut m, 5, 16, 0x85);
    assert_eq!(pass.landings.len(), 1, "one landing");
    assert_eq!(m.current_score(), 4, "the spray scores four");
    let rec = m.domain_snapshot().shrapnel[0];
    let frag = Shrapnel { status: 3, ..rec };
    poke_record(&mut m, 0, &frag);
    let bits = shrapnel_bitmap(3, frag.x_pixel_x8 >> 3);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    let gate_addr = line(&m, frag.y + (lit / 2) as u8) + u16::from(frag.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);
    let pre = m.domain_snapshot();
    assert!(
        pre.paras.iter().all(|p| !p.is_active()),
        "the board has no paras",
    );
    assert!(
        pre.fliers.iter().all(|f| !f.is_active()),
        "the board has no fliers yet",
    );
    (m, frag, bits)
}

/// A flier parked at `xdiff = fragment.x_column - old_x_column` and
/// `dy = fragment.y - old_y` from the promoted fragment, with its live fields
/// equal to its mirror (`old_*`) and its own `x_velocity`.
fn p307_parked(
    frag: &Shrapnel,
    old_status: u8,
    old_x_pixel: u8,
    dy: i16,
    xdiff: i8,
    vx: u8,
) -> Flier {
    Flier {
        old_status,
        old_y: frag.y.wrapping_sub(dy as u8),
        old_x_column: frag.x_column.wrapping_sub(xdiff as u8),
        old_x_pixel,
        status: old_status,
        y: frag.y.wrapping_sub(dy as u8),
        x_column: frag.x_column.wrapping_sub(xdiff as u8),
        x_pixel: old_x_pixel,
        x_velocity: vx,
        y_velocity: 0,
    }
}

/// One flier in slot 0, the other three empty.
fn p307_only(target: Flier) -> [Flier; FLIER_SLOTS] {
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = target;
    fliers
}

/// P305's built board with a flier board and a para board written in.
fn p307_rig(
    fliers: [Flier; FLIER_SLOTS],
    paras: [Para; PARA_SLOTS],
) -> (SemanticMachine, Shrapnel) {
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &fliers);
    write_paras(&mut m, &paras);
    (m, frag)
}

/// Where `$5552`'s sweep first lands: `(fragment byte, window byte)` of the
/// first non-zero AND, mirroring [`shrapnel_hits_flier`]'s walk. Only used by
/// the probe to describe a hit; the witnesses ask the routine itself.
fn p307_first_touch(
    frag: &Shrapnel,
    bits: &[u8; 10],
    target: &Flier,
    window: &[u8; sabotage_domain::FLIER_BMP_WINDOW],
) -> Option<(usize, usize)> {
    if target.old_status == 0 || target.status == 0 {
        return None;
    }
    let xdiff = frag.x_column.wrapping_sub(target.old_x_column);
    if xdiff >= 4 && xdiff != 0xff {
        return None;
    }
    let dy = frag.y.wrapping_sub(target.old_y);
    let (xrow, yrow) = if dy >= 0xfc {
        (dy.wrapping_neg(), 0)
    } else if dy >= 10 {
        return None;
    } else {
        (0, dy)
    };
    let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
    let mut frag_byte = xrow as usize * 2;
    let mut step = 0i16;
    loop {
        if offset >= 0 {
            let index = (offset + 4 * step) as usize;
            if bits[frag_byte] & 0x7f & window[index] != 0 {
                return Some((frag_byte, index));
            }
        }
        frag_byte += 1;
        if offset != 3 {
            let index = (offset + 4 * step + 1) as usize;
            if bits[frag_byte] & 0x7f & window[index] != 0 {
                return Some((frag_byte, index));
            }
        }
        frag_byte += 1;
        if offset + 4 * (step + 1) >= 40 || frag_byte >= 10 {
            return None;
        }
        step += 1;
    }
}

/// The geometry sweep: what the promoted fragment at (column 5, row 18) sees
/// for each flier parked at `xdiff = 5 - old_x_column` and `dy = 18 - old_y`.
#[test]
#[ignore = "P307 probe: which flier geometry the $5552 sweep clashes with on P305's board"]
fn probe_p307_flier_geometry_sweep() {
    let (_m, frag, bits) = p307_base();
    println!(
        "promoted fragment: (xcol {}, xpix {:#04x}, y {}, st {:#04x}) window {:?}",
        frag.x_column, frag.x_pixel_x8, frag.y, frag.status, bits
    );
    for &old_status in &[2u8, 4, 6, 8] {
        for &old_x_pixel in &[0u8, 3, 6] {
            let mut line = String::new();
            for &dy in &[-2i16, -1, 0, 1, 2, 3, 4, 5, 8, 9, 10, 11] {
                for &xdiff in &[-1i8, 0, 1, 2, 3, 4] {
                    let target = Flier {
                        old_status,
                        old_y: frag.y.wrapping_sub(dy as u8),
                        old_x_column: frag.x_column.wrapping_sub(xdiff as u8),
                        old_x_pixel,
                        status: old_status,
                        y: frag.y.wrapping_sub(dy as u8),
                        x_column: frag.x_column.wrapping_sub(xdiff as u8),
                        x_pixel: old_x_pixel,
                        ..Flier::default()
                    };
                    let window = sabotage_domain::flier_art::flier_bitmaps(&{
                        let mut f = [Flier::default(); FLIER_SLOTS];
                        f[0] = target;
                        f
                    })[0];
                    let hit = p307_first_touch(&frag, &bits, &target, &window);
                    let machine_agrees = {
                        let fliers = {
                            let mut f = [Flier::default(); FLIER_SLOTS];
                            f[0] = target;
                            f
                        };
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &{
                            sabotage_domain::flier_art::flier_bitmaps(&fliers)
                        })
                        .is_some()
                    };
                    assert_eq!(
                        hit.is_some(),
                        machine_agrees,
                        "my walk and the routine disagree at st {old_status} pixel {old_x_pixel} dy {dy:+} xdiff {xdiff}"
                    );
                    match hit {
                        Some((fb, wi)) => {
                            line.push_str(&format!("dy{dy:+}/x{xdiff}:+{fb}.{wi:02} "))
                        }
                        None => line.push_str(&format!("dy{dy:+}/x{xdiff}:-      ")),
                    }
                }
            }
            println!("st {old_status:02} old_x_pixel {old_x_pixel}: {line}");
        }
    }
}

/// One named scenario for the probe: a flier board plus (optionally) a para.
fn p307_probe_run(name: &str, fliers: [Flier; FLIER_SLOTS], paras: [Para; PARA_SLOTS]) {
    let (mut m, _frag, _) = p307_base();
    p307_write_fliers(&mut m, &fliers);
    write_paras(&mut m, &paras);
    println!("=== P307 variant {name} ===");
    let pre_fliers = m.domain_snapshot().fliers;
    let pre_paras = m.domain_snapshot().paras;
    for frame in 0..2 {
        let f = p306_frame(&mut m);
        let ink = p306_ink(&m, &f.page_before, &f.page_after);
        let rows: BTreeMap<u8, usize> = ink.iter().fold(BTreeMap::new(), |mut acc, &(row, _)| {
            *acc.entry(row).or_insert(0) += 1;
            acc
        });
        let band = ink
            .iter()
            .filter(|&&(row, _)| (180..=186).contains(&row))
            .count();
        println!(
            "  frame {frame}: parity slots {} paras {} fliers {} page {} score machine={:?} domain={:?} cursor machine={:#04x} domain={:#04x} rng machine=[{:#04x},{:#04x}] domain={:#06x}",
            if f.slots == f.post.shrapnel { "match" } else { "DIFF" },
            if f.paras == f.post.paras { "match" } else { "DIFF" },
            if f.fliers == f.post.fliers { "match" } else { "DIFF" },
            {
                let diff = f
                    .page
                    .page()
                    .iter()
                    .zip(&f.page_after)
                    .filter(|(&w, &g)| w != g)
                    .count();
                if diff == 0 { "match".to_string() } else { format!("{diff} DIFF") }
            },
            f.post.score, f.score, f.post.shrapnel_cursor, f.cursor,
            m.peek(RNG), m.peek(RNG + 1), f.rng,
        );
        println!(
            "  frame {frame}: report hit_tails={} attempts={} frags={} ahead={} self={} behind={} overwritten={}",
            f.report.hit_tails, f.report.frag_attempts, f.report.frags, f.report.frags_ahead,
            f.report.frags_self, f.report.frags_behind, f.report.frags_overwritten,
        );
        println!(
            "  frame {frame}: ink {} bytes, band {} bytes, rows {:?}",
            ink.len(),
            band,
            rows,
        );
        for (i, (a, b)) in pre_fliers.iter().zip(&f.post.fliers).enumerate() {
            if a != b || a.is_active() {
                println!(
                    "  frame {frame} flier {i}: (st {:#04x} old_st {:#04x} old_y {} old_col {} old_pix {} vx {:#04x}) -> (st {:#04x} old_st {:#04x} old_y {} old_col {} old_pix {} vx {:#04x})",
                    a.status, a.old_status, a.old_y, a.old_x_column, a.old_x_pixel, a.x_velocity,
                    b.status, b.old_status, b.old_y, b.old_x_column, b.old_x_pixel, b.x_velocity,
                );
            }
        }
        for (i, (a, b)) in pre_paras.iter().zip(&f.post.paras).enumerate() {
            if a != b || a.is_active() {
                println!(
                    "  frame {frame} para {i}: (st {:#04x} old_st {:#04x} x {} y {} old_y {}) -> (st {:#04x} old_st {:#04x} x {} y {} old_y {})",
                    a.status, a.old_status, a.x, a.y, a.old_y,
                    b.status, b.old_status, b.x, b.y, b.old_y,
                );
            }
        }
    }
}

/// P307: the flier clash on the machine's own frame. Which geometries clash
/// and what the `$560B-$562F` tail leaves behind.
#[test]
#[ignore = "P307 probe: the $5552 clash and its $560B-$562F tail on P305's built board"]
fn probe_p307_flier_hit_on_chain() {
    let (_m, frag, _bits) = p307_base();
    let parked = |old_status: u8, old_x_pixel: u8, dy: i16, xdiff: i8, vx: u8| {
        p307_parked(&frag, old_status, old_x_pixel, dy, xdiff, vx)
    };
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    let only = |f: Flier| {
        let mut a = none;
        a[0] = f;
        a
    };
    p307_probe_run(
        "A st02 pixel0 dy+1 xdiff0 vx$20",
        only(parked(2, 0, 1, 0, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "B st02 pixel0 dy0 xdiff0",
        only(parked(2, 0, 0, 0, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "C st02 pixel0 dy+4 (stride quirk)",
        only(parked(2, 0, 4, 0, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "D st02 pixel0 dy+1 xdiff4 (gate)",
        only(parked(2, 0, 1, 4, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "E st02 pixel0 dy+1 xdiff-1",
        only(parked(2, 0, 1, -1, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "F st08 pixel0 dy+1 xdiff0",
        only(parked(8, 0, 1, 0, 0x20)),
        no_paras,
    );
    p307_probe_run(
        "G st02 pixel0 dy+1 xdiff0 vx$E0",
        only(parked(2, 0, 1, 0, 0xE0)),
        no_paras,
    );
    let mut two = none;
    two[0] = parked(2, 0, 1, 0, 0x20);
    two[1] = parked(4, 0, 1, 0, 0x20);
    p307_probe_run("H two clashing fliers (0 then 1)", two, no_paras);
    let mut pop = no_paras;
    pop[0] = para(1, frag.x_column, frag.y.wrapping_sub(1));
    p307_probe_run(
        "I a para chute-pop AND a clashing flier (dy +1)",
        only(parked(2, 0, 1, 0, 0x20)),
        pop,
    );
    let mut body = no_paras;
    body[0] = para(1, frag.x_column, frag.y.wrapping_sub(2));
    p307_probe_run(
        "J a para body-shot AND a clashing flier (dy +2)",
        only(parked(2, 0, 1, 0, 0x20)),
        body,
    );
}

/// The readout table the witnesses are written against: for one scenario, the
/// frame's scalars plus the fourteen fragment records and the burst colors.
fn p307_readout(name: &str, fliers: [Flier; FLIER_SLOTS], paras: [Para; PARA_SLOTS]) {
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &fliers);
    write_paras(&mut m, &paras);
    println!(
        "=== P307 readout {name} (fragment at col {}, row {}) ===",
        frag.x_column, frag.y
    );
    for frame in 0..2 {
        let pre = m.domain_snapshot();
        let f = p306_frame(&mut m);
        let ink = p306_ink(&m, &f.page_before, &f.page_after);
        let band: Vec<u8> = ink
            .iter()
            .filter(|&&(row, _)| (180..=186).contains(&row))
            .map(|&(_, col)| col)
            .collect();
        let rows: BTreeMap<u8, usize> = ink.iter().fold(BTreeMap::new(), |mut acc, &(row, _)| {
            *acc.entry(row).or_insert(0) += 1;
            acc
        });
        println!(
            "  frame {frame}: parity slots {} paras {} fliers {} page {} | score {:#04x}->{:#04x} cursor {:#04x}->{:#04x} rng {:#06x} report {}/{} frags {} ahead {} behind {} over {}",
            if f.slots == f.post.shrapnel { "match" } else { "DIFF" },
            if f.paras == f.post.paras { "match" } else { "DIFF" },
            if f.fliers == f.post.fliers { "match" } else { "DIFF" },
            {
                let diff = f.page.page().iter().zip(&f.page_after).filter(|(&w, &g)| w != g).count();
                if diff == 0 { "match" } else { "DIFF" }
            },
            pre.score.lo,
            f.post.score.lo,
            pre.shrapnel_cursor,
            f.post.shrapnel_cursor,
            f.rng,
            f.report.hit_tails,
            f.report.frag_attempts,
            f.report.frags,
            f.report.frags_ahead,
            f.report.frags_behind,
            f.report.frags_overwritten,
        );
        println!(
            "  frame {frame}: ink {} bytes rows {:?}; band cols {:?}",
            ink.len(),
            rows,
            band
        );
        for (i, rec) in f.post.shrapnel.iter().enumerate() {
            println!(
                "    frame {frame} slot {i:02}: (xcol {}, xpix {:#04x}, y {}, st {:#04x}, co {:#04x}, vx {:#04x}, vy {:#04x}) old(st {:#04x}, y {}, col {}, pix {:#04x})",
                rec.x_column, rec.x_pixel_x8, rec.y, rec.status, rec.color,
                rec.x_velocity, rec.y_velocity,
                rec.old_status, rec.old_y, rec.x_column, rec.old_x_pixel_x8,
            );
        }
        for (i, fl) in f.post.fliers.iter().enumerate() {
            if fl.old_status != 0 {
                println!(
                    "    frame {frame} flier {i}: st {:#04x} old_st {:#04x} old(y {}, col {}, pix {:#04x}) live(y {}, col {}, pix {:#04x}) vx {:#04x}",
                    fl.status, fl.old_status, fl.old_y, fl.old_x_column, fl.old_x_pixel,
                    fl.y, fl.x_column, fl.x_pixel, fl.x_velocity,
                );
            }
        }
        for (i, para) in f.post.paras.iter().enumerate() {
            if para.is_active() || para.old_status != 0 {
                println!(
                    "    frame {frame} para {i}: st {:#04x} old_st {:#04x} x {} y {} old_y {}",
                    para.status, para.old_status, para.x, para.y, para.old_y,
                );
            }
        }
    }
}

/// Same numbers, machine only: what the ROM leaves on the board when a promoted
/// fragment clashes with a flier.
#[test]
#[ignore = "P307 probe: the $560B-$562F tail's named readouts"]
fn probe_p307_flier_burst_readout() {
    let (_m, frag, _bits) = p307_base();
    let parked = |old_status: u8, old_x_pixel: u8, dy: i16, xdiff: i8, vx: u8| {
        p307_parked(&frag, old_status, old_x_pixel, dy, xdiff, vx)
    };
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    let only = |f: Flier| {
        let mut a = none;
        a[0] = f;
        a
    };
    p307_readout(
        "A st02 dy+1 xdiff0 vx$20",
        only(parked(2, 0, 1, 0, 0x20)),
        no_paras,
    );
    p307_readout(
        "G st02 dy+1 xdiff0 vx$E0",
        only(parked(2, 0, 1, 0, 0xE0)),
        no_paras,
    );
    p307_readout(
        "C st02 dy+4 xdiff0 (stride quirk)",
        only(parked(2, 0, 4, 0, 0x20)),
        no_paras,
    );
    p307_readout(
        "D st02 dy+1 xdiff4 (gate)",
        only(parked(2, 0, 1, 4, 0x20)),
        no_paras,
    );
    p307_readout(
        "E st02 dy+1 xdiff-1",
        only(parked(2, 0, 1, -1, 0x20)),
        no_paras,
    );
    p307_readout(
        "K st02 dy+1 xdiff0 vx$04 (bias $20)",
        only(parked(2, 0, 1, 0, 0x04)),
        no_paras,
    );
    p307_readout(
        "L st02 dy+1 xdiff0 vx$00 (no bias)",
        only(parked(2, 0, 1, 0, 0x00)),
        no_paras,
    );
    p307_readout(
        "M st02 pixel3 dy+1 xdiff0 vx$00 (col_lo 3)",
        only(parked(2, 3, 1, 0, 0x00)),
        no_paras,
    );
    // The mirror is where the flier was drawn last frame; the live fields have
    // since moved. The tail's row/column must come from the mirror.
    let moved = Flier {
        old_status: 2,
        old_y: frag.y - 1,
        old_x_column: frag.x_column,
        old_x_pixel: 0,
        status: 2,
        y: frag.y + 6,
        x_column: frag.x_column + 2,
        x_pixel: 0x18,
        x_velocity: 0x20,
        y_velocity: 0,
    };
    p307_readout("N mirror stays, live moved", only(moved), no_paras);
    let mut two = none;
    two[0] = parked(2, 0, 1, 0, 0x20);
    two[1] = parked(4, 0, 1, 0, 0x20);
    p307_readout("H two clashing fliers", two, no_paras);
    let mut pop = no_paras;
    pop[0] = para(1, frag.x_column, frag.y.wrapping_sub(1));
    p307_readout(
        "I para chute-pop (dy +1) preempts the flier",
        only(parked(2, 0, 1, 0, 0x20)),
        pop,
    );
    let mut body = no_paras;
    body[0] = para(1, frag.x_column, frag.y.wrapping_sub(2));
    p307_readout(
        "J para body-shot (dy +2) then the flier next frame",
        only(parked(2, 0, 1, 0, 0x20)),
        body,
    );
}

/// 律 1 的复用形（P307 加）：这一帧的机器侧与域合成八项逐字节相同——
/// 十四槽、paras、fliers、RNG 对、分数、游标、整 8K 页。P306 把它写在证人
/// 正文里；P307 的几何变体多，每跑都要问一遍，否则域侧的几何就没人管。
fn p307_law_one(m: &SemanticMachine, f: &P306Frame, name: &str) {
    assert_eq!(f.slots, f.post.shrapnel, "{name}：十四槽");
    assert_eq!(f.paras, f.post.paras, "{name}：paras");
    assert_eq!(f.fliers, f.post.fliers, "{name}：fliers");
    assert_eq!(
        f.rng,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "{name}：RNG 对"
    );
    assert_eq!(f.score, f.post.score, "{name}：分数");
    assert_eq!(f.cursor, f.post.shrapnel_cursor, "{name}：游标");
    assert_eq!(f.page.page(), &f.page_after[..], "{name}：整 8K");
}

/// 这一遍兑现的是 flier 命中支本体（`$5552` 扫掠 + `$560B-$562F` 尾）：
///
/// - **律 1（帧）**：命中帧＝域合成的逐字节——整 8K 页＋14 槽＋paras＋fliers＋
///   RNG 对＋分数＋游标全等。命中帧里尾改写了槽位，plain 擦＋画律不适用，
///   合成即律（与 P305/P306 同口径）。
/// - **律 2（`$560B`-`$560F`）**：命中即**退役**——`status ← 0`，`old_status` 镜像
///   照留（这里留 2），镜像与 live 位置都不动。这是 para 两支都没有的形状：
///   剥伞写 `$FF`、body 支写 0 但**不**动镜像；flier 支写 0 且镜像留存。
/// - **律 3（`$5612`-`$5628`）**：尾是 **type-2** 爆，落在 flier 自己的**镜像**位置
///   （`old_y`/`old_x_column`/`old_x_pixel`），带 flier 自己的 `x_velocity` 作 x bias、
///   y bias 0；12 发全在命中槽之前落位、全部覆盖现役记录，游标 1 → `$0D`，
///   爆片色 `$04`（命中槽与 slot 1 的 `$08` 不受扰）。
/// - **律 4（`$562B`-`$562F`）**：**＋5 分在爆之后**——与 para body 支（先加分后爆）
///   反序；次序通过 RNG 可见（`IncreaseScore` 是第二个 RNG 写者），本证人的
///   `$8620` 读数就是它的钉子。分数从 4 走到 9，记分板带（行 180..=186 × 列 20）
///   留下 4→9 的个位字形，逐行 ≡ `score_units_ink(4, 9)`。
/// - **律 5（次帧）**：尾只跑一次——次帧无尾、游标恒 `$0D`、带零墨，退役的 flier
///   恒退役。
#[test]
fn a_flier_clash_retires_the_record_and_pays_five_after_the_burst() {
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0x20)));
    let pre = m.domain_snapshot();
    assert_eq!(
        (
            pre.fliers[0].status,
            pre.fliers[0].old_status,
            pre.fliers[0].old_y,
            pre.fliers[0].old_x_column,
            pre.fliers[0].old_x_pixel,
        ),
        (2, 2, 17, 5, 0),
        "一枚 flier 停在弹片的镜像格上（dy +1、xdiff 0）"
    );
    assert_eq!(pre.shrapnel_cursor, 1, "游标在链首");
    assert_eq!(m.current_score(), 4, "造板本身已花四分");

    // ---- 帧 1：命中。 ----
    let f1 = p306_frame(&mut m);
    assert_eq!(f1.slots, f1.post.shrapnel, "帧 1：十四个槽");
    assert_eq!(f1.paras, f1.post.paras, "帧 1：paras");
    assert_eq!(f1.fliers, f1.post.fliers, "帧 1：fliers");
    assert_eq!(
        f1.rng,
        u16::from(m.peek(RNG)) | (u16::from(m.peek(RNG + 1)) << 8),
        "帧 1：RNG 对"
    );
    assert_eq!(f1.score, f1.post.score, "帧 1：分数");
    assert_eq!(f1.cursor, f1.post.shrapnel_cursor, "帧 1：游标");
    assert_eq!(f1.page.page(), &f1.page_after[..], "帧 1：整 8K");

    // 律 2：退役，镜像留存，位置不动。
    assert_eq!(
        (f1.post.fliers[0].status, f1.post.fliers[0].old_status),
        (0, 2),
        "帧 1：`$560B` 写下 0，镜像仍持 2"
    );
    assert_eq!(
        (
            f1.post.fliers[0].old_y,
            f1.post.fliers[0].old_x_column,
            f1.post.fliers[0].old_x_pixel,
            f1.post.fliers[0].y,
            f1.post.fliers[0].x_column,
        ),
        (17, 5, 0, 17, 5),
        "帧 1：命中不挪动 flier 的任何位置字段"
    );

    // 律 3：type-2 尾的具名读数。
    assert_eq!(f1.report.hit_tails, 1, "帧 1：恰一枚尾");
    assert_eq!(f1.report.frag_attempts, 12, "帧 1：十二次排期");
    assert_eq!(f1.report.frags, 12, "帧 1：十二发落位");
    assert_eq!(f1.report.frags_ahead, 12, "帧 1：十二发全在命中槽之前");
    assert_eq!(f1.report.frags_self, 0, "帧 1：命中槽自己没有复得");
    assert_eq!(f1.report.frags_behind, 0, "帧 1：无发落在循环之后");
    assert_eq!(f1.report.frags_overwritten, 12, "帧 1：十二发全覆盖现役");
    assert_eq!(f1.post.shrapnel_cursor, 0x0d, "帧 1：游标走十二（1 → $0D）");
    for (slot, rec) in f1.post.shrapnel.iter().enumerate().skip(2) {
        assert_eq!(rec.color, 0x04, "帧 1 slot {slot}: type-2 爆的色");
    }
    for slot in [0usize, 1] {
        assert_eq!(
            f1.post.shrapnel[slot].color, 0x08,
            "帧 1 slot {slot}: 爆没碰的槽保持原色"
        );
    }
    assert_eq!(
        (
            f1.post.shrapnel[0].status,
            f1.post.shrapnel[0].x_column,
            f1.post.shrapnel[0].y
        ),
        (3, 4, 16),
        "帧 1：命中槽自己照旧存活续动",
    );

    // 律 4：＋5 分在爆之后 ⇒ 落点 $8620；带上的个位字形 4→9。
    assert_eq!(f1.rng, 0x8620, "帧 1：RNG 落在 $8620（爆先于加分的钉子）");
    assert_eq!(m.current_score(), 9, "帧 1：＋5 付讫（4 → 9）");
    assert_eq!(f1.post.score.lo, 0x09, "帧 1：BCD 个位在 9");
    let ink1 = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink1.len(), 31, "帧 1：整 8K 的墨字节数");
    let units_ink = score_units_ink(4, 9);
    for row in SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8 {
        let addr = usize::from(line(&m, row)) + usize::from(SCORE_UNITS_COLUMN);
        assert_eq!(
            f1.page_after[addr - PAGE] ^ f1.page_before[addr - PAGE],
            units_ink[usize::from(row - SCORE_FIRST_ROW)],
            "帧 1 带 r{row}: 个位字形 4→9"
        );
        assert!(
            ink1.iter()
                .any(|&(r, c)| r == row && c == SCORE_UNITS_COLUMN),
            "帧 1 带 r{row}: 付讫的字形出现在增量里"
        );
    }
    assert!(
        ink1.iter().all(|&(row, _)| (18..=27).contains(&row)
            || (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)),
        "帧 1：墨只在弹片画行与记分板带：{ink1:?}"
    );

    // ---- 帧 2：尾只跑一次，次帧归 plain 律。 ----
    let f2 = p306_frame(&mut m);
    assert_eq!(f2.slots, f2.post.shrapnel, "帧 2：十四个槽");
    assert_eq!(f2.fliers, f2.post.fliers, "帧 2：fliers");
    assert_eq!(f2.score, f2.post.score, "帧 2：分数");
    assert_eq!(f2.cursor, f2.post.shrapnel_cursor, "帧 2：游标");
    assert_eq!(f2.page.page(), &f2.page_after[..], "帧 2：整 8K");
    assert_eq!(f2.report.hit_tails, 0, "帧 2：没有第二枚尾");
    assert_eq!(f2.report.frags, 0, "帧 2：零发");
    assert_eq!(
        f2.post.shrapnel_cursor, 0x0d,
        "帧 2：游标恒 $0D（没有尾去走它）"
    );
    assert_eq!(f2.rng, 0xaf3b, "帧 2：RNG 落在 $AF3B");
    assert_eq!(m.current_score(), 9, "帧 2：分数不再动");
    assert_eq!(
        (f2.post.fliers[0].status, f2.post.fliers[0].old_status),
        (0, 2),
        "帧 2：退役的 flier 恒退役，镜像留存"
    );
    let ink2 = p306_ink(&m, &f2.page_before, &f2.page_after);
    assert_eq!(ink2.len(), 28, "帧 2：整 8K 的墨字节数");
    assert!(
        !ink2.iter().any(
            |&(row, _)| (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)
        ),
        "帧 2：记分板带零墨（没有第二笔加分）"
    );
}

/// 尾的**落点**取自 flier 的哪一组字段——这一遍把它钉在镜像（`old_*`）上，
/// 顺带钉下 `$5229` 偏置的字节宽度与 `$5552` 门的两翼：
///
/// - **镜像律**：把同一枚 flier 的 live 字段挪远（y 24、列 7、像素 `$18`）而镜像
///   原样留在弹片格上 ⇒ 整帧与"live 即镜像"的那一跑**逐字节相同**（十四槽数组
///   相等、游标 `$0D`、RNG `$8620`、分 9、墨 31 且行只在 18..=27 ∪ 记分板带）。
///   尾看的是"上帧画在哪儿"，不看这帧它在哪儿。
/// - **`col_lo`＝`old_x_pixel`**：像素 0 → 3 的两跑，游标/RNG/分/七元报告**全同**，
///   十二发爆片的 `y`/`status`/`color`/`x_velocity`/`y_velocity` 逐项相等，只有
///   x 字段（列与像素）被搬走——`$51CB` 的 `x_total = x_off + col_lo` 只搬 x。
/// - **偏置只有五位**：`$5229` 把 flier 的 `x_velocity` 乘 8 后加进片速 ⇒
///   vx `$04` 相对 `$00` 让十二发的 `x_velocity` 各多 `$20`；而 vx `$20` 与 `$E0`
///   低五位皆零，两跑**观测全等**（乘 8 在字节里把高三位挤掉了）。
/// - **两翼皆零命中**：`dy +4`（×10 步距把窗口字节推到 40 以上，那里只剩被 `$7F`
///   掩死的第 0/1 片段字节）与 `xdiff 4`（`$5552` 的门）都不开尾：报告全零、
///   游标恒 `$01`、分恒 4、flier 恒 st 2、帧仍有 20 字节的链墨。
#[test]
fn the_flier_tail_bursts_at_the_mirror_and_only_five_bits_of_bias_survive() {
    // ---- 镜像律：live 挪远，整帧不变。 ----
    let (mut plain_m, frag, _bits) = p307_base();
    p307_write_fliers(
        &mut plain_m,
        &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0x20)),
    );
    let plain = p306_frame(&mut plain_m);
    let moved = Flier {
        y: frag.y + 6,
        x_column: frag.x_column + 2,
        x_pixel: 0x18,
        ..p307_parked(&frag, 2, 0, 1, 0, 0x20)
    };
    let (mut moved_m, _frag) = p307_rig(p307_only(moved), [Para::default(); PARA_SLOTS]);
    let moved_frame = p306_frame(&mut moved_m);
    p307_law_one(&moved_m, &moved_frame, "live 挪远那一帧");
    assert_eq!(moved_frame.post.fliers[0].status, 0, "live 挪远也照样退役");
    assert_eq!(
        moved_frame.post.shrapnel, plain.post.shrapnel,
        "十四槽逐字节：尾落点在镜像，不在 live 位置"
    );
    assert_eq!(moved_frame.rng, 0x8620, "同一枚尾，同一个 $8620");
    assert_eq!(moved_frame.post.shrapnel_cursor, 0x0d, "游标照走十二");
    assert_eq!(moved_m.current_score(), 9, "加分照付");
    let moved_ink = p306_ink(&moved_m, &moved_frame.page_before, &moved_frame.page_after);
    assert_eq!(moved_ink.len(), 31, "整帧的墨与 live 位置无关");
    assert!(
        moved_ink.iter().all(|&(row, _)| row <= 27
            || (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)),
        "尾的画行以镜像行 17 为心（live 已在 24）：{moved_ink:?}"
    );

    // ---- `col_lo`＝`old_x_pixel`：只搬 x。 ----
    let (mut zero_m, frag, _bits) = p307_base();
    p307_write_fliers(&mut zero_m, &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0)));
    let zero = p306_frame(&mut zero_m);
    let (mut three_m, _frag) = p307_rig(
        p307_only(p307_parked(&frag, 2, 3, 1, 0, 0)),
        [Para::default(); PARA_SLOTS],
    );
    let three = p306_frame(&mut three_m);
    p307_law_one(&zero_m, &zero, "col_lo 0 那一帧");
    p307_law_one(&three_m, &three, "col_lo 3 那一帧");
    assert_eq!(three.rng, zero.rng, "col_lo 不动 RNG");
    assert_eq!(
        three.post.shrapnel_cursor, zero.post.shrapnel_cursor,
        "col_lo 不动游标"
    );
    assert_eq!(three.report, zero.report, "col_lo 不动七元报告");
    for slot in 2..SHRAPNEL_SLOTS {
        let a = zero.post.shrapnel[slot];
        let b = three.post.shrapnel[slot];
        assert_eq!(
            (b.y, b.status, b.color, b.x_velocity, b.y_velocity),
            (a.y, a.status, a.color, a.x_velocity, a.y_velocity),
            "slot {slot}: 只有 x 被 col_lo 搬走"
        );
        assert_ne!(
            (b.x_column, b.x_pixel_x8),
            (a.x_column, a.x_pixel_x8),
            "slot {slot}: 镜像像素 3 把这一发搬走了"
        );
    }

    // ---- 偏置宽度：vx 的低五位进入片速，高三位被乘 8 挤掉。 ----
    let (mut bias_m, frag, _bits) = p307_base();
    p307_write_fliers(
        &mut bias_m,
        &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0x04)),
    );
    let biased = p306_frame(&mut bias_m);
    p307_law_one(&bias_m, &biased, "vx $04 那一帧");
    for slot in 2..SHRAPNEL_SLOTS {
        assert_eq!(
            biased.post.shrapnel[slot].x_velocity,
            zero.post.shrapnel[slot].x_velocity.wrapping_add(0x20),
            "slot {slot}: vx $04 ×8 = $20 加进片速"
        );
        assert_eq!(
            biased.post.shrapnel[slot].y_velocity, zero.post.shrapnel[slot].y_velocity,
            "slot {slot}: y bias 仍是 0"
        );
    }
    let (mut high_m, _frag) = p307_rig(
        p307_only(p307_parked(&frag, 2, 0, 1, 0, 0xe0)),
        [Para::default(); PARA_SLOTS],
    );
    let high = p306_frame(&mut high_m);
    p307_law_one(&high_m, &high, "vx $E0 那一帧");
    assert_eq!(
        high.post.shrapnel, plain.post.shrapnel,
        "vx $E0 与 $20 的低五位皆零：乘 8 之后观测全等"
    );
    assert_eq!(high.rng, plain.rng, "同一个 $8620");

    // ---- 门的两翼：dy +4 与 xdiff 4 都不开尾。 ----
    for (name, dy, xdiff) in [("dy +4", 4i16, 0i8), ("xdiff 4", 1, 4)] {
        let (mut m, frag, bits) = p307_base();
        let target = p307_parked(&frag, 2, 0, dy, xdiff, 0x20);
        p307_write_fliers(&mut m, &p307_only(target));
        let windows = sabotage_domain::flier_art::flier_bitmaps(&m.domain_snapshot().fliers);
        assert_eq!(
            sabotage_domain::shrapnel_hits_flier(
                &frag,
                &m.domain_snapshot().fliers,
                &bits,
                &windows
            ),
            None,
            "{name}: 分类器说无接触"
        );
        let f = p306_frame(&mut m);
        p307_law_one(&m, &f, "{name} 那一帧");
        assert_eq!(f.report.hit_tails, 0, "{name}: 没有尾");
        assert_eq!(f.report.frags, 0, "{name}: 零发");
        assert_eq!(
            f.post.shrapnel_cursor, 0x01,
            "{name}: 游标恒 $01（没有东西去走它）"
        );
        assert_eq!(m.current_score(), 4, "{name}: 分恒 4");
        assert_eq!(f.post.fliers[0].status, 2, "{name}: flier 存活");
        assert_eq!(f.rng, 0xcc5f, "{name}: 无尾帧的 RNG 与命中帧不同");
        let ink = p306_ink(&m, &f.page_before, &f.page_after);
        assert_eq!(ink.len(), 20, "{name}: 链墨仍在");
        assert!(
            !ink.iter().any(|&(row, _)| (SCORE_FIRST_ROW
                ..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8)
                .contains(&row)),
            "{name}: 未付分 ⇒ 记分板带零墨"
        );
    }

    // 一行之隔的分界：dy +3 仍开尾（×10 步距在 +4 处才断）。
    let (mut near_m, frag, bits) = p307_base();
    let near = p307_parked(&frag, 2, 0, 3, 0, 0x20);
    p307_write_fliers(&mut near_m, &p307_only(near));
    let windows = sabotage_domain::flier_art::flier_bitmaps(&near_m.domain_snapshot().fliers);
    assert_eq!(
        sabotage_domain::shrapnel_hits_flier(
            &frag,
            &near_m.domain_snapshot().fliers,
            &bits,
            &windows
        ),
        Some(0),
        "dy +3 仍在窗口里（片段字节 4、窗口字节 38）"
    );
}

/// 同帧的**抢占**：`$550C` 的 para 测试与 `$5552` 的 flier 测试在同一个槽的通过里
/// 是 `if/else if`——弹片碰得上伞兵就轮不着 flier。
///
/// - **剥伞当帧**：伞兵 `1 → $FF`、零分、四发、游标 `$01` → `$05`、RNG `$0A4C`，
///   而**同一格里那枚 flier 整帧存活**（st 2）；次帧同一条弹片经负窗再剥一次
///   （游标 `$05` → `$08`、RNG `$A1D8`），flier 照旧活着——链还长，它一直轮不上。
/// - **body 支当帧**：伞兵 `1 → 0`、＋2 分（4→6、个位字形带 7 字节）、九发、
///   游标 `$01` → `$0A`、RNG `$17B6`，flier 仍活；**次帧**伞兵已死 ⇒ flier 尾才跑：
///   6 → `0x11`（十进制 11）、游标 `$0A` → `$0D`、RNG `$9988`、
///   一枚尾／十四次排期／十三发（ahead 13、覆盖 12）、50 字节墨、带上 13 字节
///   （十位与个位两列同时改写——＋5 把 6 抬成 11）。
/// - 两支的**先后**在这里是可见的：para 支先加分后爆（P305/P306 读数），flier 支
///   先爆后加分（上一证人的 `$8620`）；本证人读的是"谁能进这一帧"。
#[test]
fn a_para_contact_in_the_same_frame_preempts_the_flier_tail() {
    // ---- 剥伞当帧：flier 整帧存活。 ----
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0x20)));
    let mut pop = [Para::default(); PARA_SLOTS];
    pop[0] = para(1, frag.x_column, frag.y - 1);
    write_paras(&mut m, &pop);
    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "剥伞当帧");
    assert_eq!(
        (f1.post.paras[0].status, f1.post.paras[0].old_status),
        (0xff, 1),
        "帧 1：伞兵被剥成自由落体"
    );
    assert_eq!(
        f1.post.fliers[0].status, 2,
        "帧 1：同格 flier 整帧存活——para 命中吃掉出口"
    );
    assert_eq!(f1.report.hit_tails, 1, "帧 1：只有 para 那一枚尾");
    assert_eq!(f1.report.frags, 4, "帧 1：四发（type-1）");
    assert_eq!(f1.post.shrapnel_cursor, 0x05, "帧 1：游标走四");
    assert_eq!(f1.rng, 0x0a4c, "帧 1：剥伞的 RNG $0A4C");
    assert_eq!(m.current_score(), 4, "帧 1：剥伞不付分");
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "再剥一次那帧");
    assert_eq!(f2.report.frags, 3, "帧 2：再剥一次，三发");
    assert_eq!(f2.post.shrapnel_cursor, 0x08, "帧 2：游标 $05 → $08");
    assert_eq!(f2.rng, 0xa1d8, "帧 2：RNG $A1D8");
    assert_eq!(
        f2.post.fliers[0].status, 2,
        "帧 2：flier 还活着——它排在 para 之后，两帧都没轮到"
    );

    // ---- body 支当帧；它把伞兵打死，尾才轮到 flier。 ----
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &p307_only(p307_parked(&frag, 2, 0, 1, 0, 0x20)));
    let mut body = [Para::default(); PARA_SLOTS];
    body[0] = para(1, frag.x_column, frag.y - 2);
    write_paras(&mut m, &body);
    let g1 = p306_frame(&mut m);
    p307_law_one(&m, &g1, "body 支当帧");
    assert_eq!(
        (g1.post.paras[0].status, g1.post.paras[0].old_status),
        (0, 1),
        "帧 1：body 命中打死伞兵，镜像留 1"
    );
    assert_eq!(
        g1.post.fliers[0].status, 2,
        "帧 1：同帧的 flier 不被测——if/else 的 else 没跑"
    );
    assert_eq!(g1.report.frags, 9, "帧 1：九发（type-0）");
    assert_eq!(g1.post.shrapnel_cursor, 0x0a, "帧 1：游标走九");
    assert_eq!(g1.rng, 0x17b6, "帧 1：body 支的 RNG $17B6");
    assert_eq!(m.current_score(), 6, "帧 1：＋2 分");
    let ink1 = p306_ink(&m, &g1.page_before, &g1.page_after);
    assert_eq!(ink1.len(), 27, "帧 1：墨 27 字节");
    assert_eq!(
        ink1.iter()
            .filter(
                |&&(row, _)| (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8)
                    .contains(&row)
            )
            .count(),
        7,
        "帧 1：记分板带 7 字节（个位字形 4→6）"
    );
    assert_eq!(g1.fliers[0].status, 2, "帧 1：域侧同样让 flier 活着");

    let g2 = p306_frame(&mut m);
    assert_eq!(g2.slots, g2.post.shrapnel, "帧 2：十四个槽");
    assert_eq!(g2.fliers, g2.post.fliers, "帧 2：fliers");
    assert_eq!(g2.score, g2.post.score, "帧 2：分数");
    assert_eq!(g2.cursor, g2.post.shrapnel_cursor, "帧 2：游标");
    assert_eq!(g2.page.page(), &g2.page_after[..], "帧 2：整 8K");
    assert_eq!(
        (g2.post.fliers[0].status, g2.post.fliers[0].old_status),
        (0, 2),
        "帧 2：伞兵已死 ⇒ 这帧 flier 尾才跑，flier 退役"
    );
    assert_eq!(g2.report.hit_tails, 1, "帧 2：一枚尾");
    assert_eq!(g2.report.frag_attempts, 14, "帧 2：十四次排期");
    assert_eq!(g2.report.frags, 13, "帧 2：十三发落位");
    assert_eq!(g2.report.frags_ahead, 13, "帧 2：十三发全在命中槽之前");
    assert_eq!(g2.report.frags_overwritten, 12, "帧 2：其中十二发覆盖现役");
    assert_eq!(g2.post.shrapnel_cursor, 0x0d, "帧 2：游标 $0A → $0D");
    assert_eq!(g2.rng, 0x9988, "帧 2：RNG $9988");
    assert_eq!(m.current_score(), 11, "帧 2：＋5 分（6 → 11）");
    assert_eq!(
        g2.post.score.lo, 0x11,
        "帧 2：BCD 个位在 $11（十进制 11 的 packed 形）"
    );
    let ink2 = p306_ink(&m, &g2.page_before, &g2.page_after);
    assert_eq!(ink2.len(), 50, "帧 2：墨 50 字节");
    assert_eq!(
        ink2.iter()
            .filter(
                |&&(row, _)| (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8)
                    .contains(&row)
            )
            .count(),
        13,
        "帧 2：带 13 字节——6 → 11 要同时改十位与个位"
    );
    assert_eq!(
        ink2.iter()
            .filter(
                |&&(row, _)| (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8)
                    .contains(&row)
            )
            .map(|&(_, col)| col)
            .collect::<BTreeSet<u8>>(),
        BTreeSet::from([19, 20]),
        "帧 2：带墨只在十位与个位两列"
    );
}

/// P308 工装：在 P305 的板上写好 flier／para 两副牌，连跑 `frames` 帧，
/// 把每一帧"扫掠问了什么、答了什么"打出来（parity＋报告＋分＋游标＋RNG＋墨）。
fn p308_frames(name: &str, fliers: [Flier; FLIER_SLOTS], paras: [Para; PARA_SLOTS], frames: usize) {
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &fliers);
    write_paras(&mut m, &paras);
    println!(
        "=== P308 {name}（弹片在列 {}、行 {}）===",
        frag.x_column, frag.y
    );
    for frame in 0..frames {
        let score_before = m.current_score();
        let cursor_before = m.domain_snapshot().shrapnel_cursor;
        let f = p306_frame(&mut m);
        let ink = p306_ink(&m, &f.page_before, &f.page_after);
        let band: Vec<u8> = ink
            .iter()
            .filter(|&&(row, _)| {
                (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)
            })
            .map(|&(_, col)| col)
            .collect();
        let rows: BTreeMap<u8, usize> = ink.iter().fold(BTreeMap::new(), |mut acc, &(row, _)| {
            *acc.entry(row).or_insert(0) += 1;
            acc
        });
        println!(
            "  帧 {frame}：parity slots {} paras {} fliers {} page {}｜分 {:>3}(${:04x})→{:>3}(${:04x}) 游标 {:#04x}→{:#04x} rng {:#06x}｜报告 尾{}/试{}/片{} 前{} 后{} 覆{}",
            if f.slots == f.post.shrapnel { "同" } else { "DIFF" },
            if f.paras == f.post.paras { "同" } else { "DIFF" },
            if f.fliers == f.post.fliers { "同" } else { "DIFF" },
            {
                let diff = f
                    .page
                    .page()
                    .iter()
                    .zip(&f.page_after)
                    .filter(|(&w, &g)| w != g)
                    .count();
                if diff == 0 { "同".to_string() } else { format!("{diff} DIFF") }
            },
            score_before,
            f.post.score.lo,
            m.current_score(),
            f.post.score.lo,
            cursor_before,
            f.post.shrapnel_cursor,
            f.rng,
            f.report.hit_tails,
            f.report.frag_attempts,
            f.report.frags,
            f.report.frags_ahead,
            f.report.frags_behind,
            f.report.frags_overwritten,
        );
        println!(
            "  帧 {frame}：墨 {} 字节，行 {:?}；带列 {:?}",
            ink.len(),
            rows,
            band
        );
        for (i, fl) in f.post.fliers.iter().enumerate() {
            if fl.status != 0 || fl.old_status != 0 {
                println!(
                    "    帧 {frame} flier {i}: st {:#04x} old_st {:#04x} old(y {}, col {}, pix {:#04x}) live(y {}, col {}, pix {:#04x}) vx {:#04x}",
                    fl.status, fl.old_status, fl.old_y, fl.old_x_column, fl.old_x_pixel,
                    fl.y, fl.x_column, fl.x_pixel, fl.x_velocity,
                );
            }
        }
    }
}

/// P308 探针：一条链上的弹片**每帧**都重新问一遍——哪些格子第 0 帧扫不到、
/// 后面某帧才扫到（尾不是单帧事件）。
#[test]
#[ignore = "P308 probe: which cells the chain's fragments clash with only in a later frame"]
fn probe_p308_clash_grid_across_frames() {
    let (_m, frag, _bits) = p307_base();
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    for dy in -2i16..=4 {
        for xdiff in -2i8..=2 {
            let mut fliers = none;
            fliers[0] = p307_parked(&frag, 2, 0, dy, xdiff, 0x20);
            p308_frames(
                &format!("单枚 dy{dy:+} xdiff{xdiff:+}"),
                fliers,
                no_paras,
                3,
            );
        }
    }
}

/// P308 探针：多枚 flier 的同帧／跨帧谱——同格两枚、异格两枚（一枚当帧中、
/// 一枚次帧中）、以及退役那枚会不会被后面的弹片再问一次。
#[test]
#[ignore = "P308 probe: two live fliers, one frame apart"]
fn probe_p308_two_fliers_across_frames() {
    let (_m, frag, _bits) = p307_base();
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    let mut same_cell = none;
    same_cell[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
    same_cell[1] = p307_parked(&frag, 4, 0, 1, 0, 0x20);
    p308_frames("同格两枚 st2+st4", same_cell, no_paras, 3);
    for second_dy in 0i16..=4 {
        let mut two = none;
        two[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
        two[1] = p307_parked(&frag, 2, 0, second_dy, 0, 0x20);
        p308_frames(
            &format!("slot0 dy+1 与 slot1 dy{second_dy:+}（同列）"),
            two,
            no_paras,
            3,
        );
    }
    for second_xdiff in -2i8..=2 {
        let mut two = none;
        two[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
        two[1] = p307_parked(&frag, 2, 0, 1, second_xdiff, 0x20);
        p308_frames(
            &format!("slot0 xdiff0 与 slot1 xdiff{second_xdiff:+}（同行）"),
            two,
            no_paras,
            3,
        );
    }
}

/// P308 读数表：证人就是照这张表写的。
#[test]
#[ignore = "P308 probe: the named readouts behind the two-flier witnesses"]
fn probe_p308_two_flier_readout() {
    let (_m, frag, _bits) = p307_base();
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    let mut same_cell = none;
    same_cell[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
    same_cell[1] = p307_parked(&frag, 4, 0, 1, 0, 0x20);
    p307_readout("P 同格两枚 st2+st4（同帧两尾）", same_cell, no_paras);
    let mut late = none;
    late[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
    late[1] = p307_parked(&frag, 2, 0, 4, 0, 0x20);
    p307_readout(
        "Q slot0 dy+1 与 slot1 dy+4（第二尾迟到一帧）",
        late,
        no_paras,
    );
    let mut single_late = none;
    single_late[0] = p307_parked(&frag, 2, 0, 3, 2, 0x20);
    p307_readout("R 单枚 dy+3 xdiff+2（次帧才中）", single_late, no_paras);
    let mut third = none;
    third[0] = p307_parked(&frag, 2, 0, 4, 0, 0x20);
    p308_frames("S 单枚 dy+4 xdiff0（第三帧才中）", third, no_paras, 3);
    let mut neighbour = none;
    neighbour[0] = p307_parked(&frag, 2, 0, 1, 1, 0x20);
    p308_frames(
        "N 单枚 dy+1 xdiff+1（邻格皆中它不中）",
        neighbour,
        no_paras,
        3,
    );
}

/// 记分板带的预期墨格（P298 端点律的复用形）：把 [`scoreboard_ink`] 的四列七行
/// 摊成 `(行, 列)` 集合，证人拿它直接对整页增量的带部分。
fn p308_band_cells(old: u32, new: u32) -> BTreeSet<(u8, u8)> {
    let mut cells = BTreeSet::new();
    for (index, column) in scoreboard_ink(old, new).iter().enumerate() {
        for (row, &byte) in column.iter().enumerate() {
            if byte != 0 {
                cells.insert((
                    SCORE_FIRST_ROW + u8::try_from(row).expect("seven glyph rows"),
                    SCORE_FIRST_COLUMN + u8::try_from(index).expect("four digit columns"),
                ));
            }
        }
    }
    cells
}

/// 帧内增量的记分板带部分，摊成 `(行, 列)` 集合。
fn p308_band_ink(ink: &[(u8, u8)]) -> BTreeSet<(u8, u8)> {
    ink.iter()
        .filter(|&&(row, _)| {
            (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)
        })
        .copied()
        .collect()
}
/// 一帧的粗读数（P308 的逐帧谱证人用）：尾数、发数、分、游标、RNG、墨数、
/// 槽 0 那枚 flier 的 status。
#[derive(Clone, Copy)]
struct P308CellFrame {
    tails: u16,
    frags: u16,
    score: u32,
    cursor: u8,
    rng: u16,
    ink: usize,
    flier_status: u8,
}

/// 单枚 flier 停在 `dy`/`xdiff` 的格上，连跑三帧的粗读数。
fn p308_run_cell(dy: i16, xdiff: i8) -> [P308CellFrame; 3] {
    let (mut m, frag, _bits) = p307_base();
    p307_write_fliers(
        &mut m,
        &p307_only(p307_parked(&frag, 2, 0, dy, xdiff, 0x20)),
    );
    let blank = P308CellFrame {
        tails: 0,
        frags: 0,
        score: 0,
        cursor: 0,
        rng: 0,
        ink: 0,
        flier_status: 0,
    };
    let mut out = [blank; 3];
    for slot in out.iter_mut() {
        let f = p306_frame(&mut m);
        *slot = P308CellFrame {
            tails: f.report.hit_tails,
            frags: f.report.frags,
            score: m.current_score(),
            cursor: f.post.shrapnel_cursor,
            rng: f.rng,
            ink: p306_ink(&m, &f.page_before, &f.page_after).len(),
            flier_status: f.post.fliers[0].status,
        };
    }
    out
}

/// 这一遍钉**同帧两枚**：一枚弹片在同一格里碰上两枚 flier ⇒ 尾跑两次（每枚一次）。
///
/// - **一帧两尾**：报告 2 枚尾／25 次排期／20 发——第二尾的排期是 13 发，但环上
///   只剩 8 格可占（第一尾刚把 12 格占满），其余排期在 15 探针扫描里放弃。
/// - **`frags_behind` 在这条线上第一次非零**：14 发在命中槽之前、**6 发在命中槽之后**
///   （`ahead`/`behind` 是相对**命中那一槽**而非游标，见 `ShrapnelTailReport`）——
///   第二尾的命中记录不再是槽 0，而是第一尾刚写出来的那一枚。
/// - **两笔 ＋5 在同一帧里走完**：分 4 → 14（BCD `$14`），而带墨只有**十位一列**的
///   七字节——个位 4 → 4 相消，正是 P298 端点律；`{4 → 14}` 的带 ≡ [`scoreboard_ink]`。
/// - **次帧不再开尾**：两枚都退役之后，下一帧报告全零、分与游标恒、带零墨。ROM
///   的读法是 `$5552` 的扫掠跳过 `status == 0` 的记录，可**本板没能让这条守卫可区分**：
///   只留 `old_status == 0` 的牙全绿（台账 F1 空变异）——次帧没有任何弹片的扫掠还压得
///   到那两格镜像，于是"不开尾"既是观察到的事实，也是本板几何的巧合。
#[test]
fn two_fliers_in_one_cell_both_retire_and_only_the_tens_digit_moves() {
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
    fliers[1] = p307_parked(&frag, 4, 0, 1, 0, 0x20);
    p307_write_fliers(&mut m, &fliers);

    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "同帧两尾");
    assert_eq!(
        (
            f1.report.hit_tails,
            f1.report.frag_attempts,
            f1.report.frags
        ),
        (2, 25, 20),
        "两枚尾、25 次排期只占下 20 格"
    );
    assert_eq!(
        (
            f1.report.frags_ahead,
            f1.report.frags_self,
            f1.report.frags_behind,
            f1.report.frags_overwritten,
        ),
        (14, 0, 6, 20),
        "六发落在命中槽之后——这条线上 `behind` 首次非零"
    );
    assert_eq!(m.current_score(), 14, "两笔 ＋5 在同一帧里走完：4 → 14");
    assert_eq!(f1.post.score.lo, 0x14, "BCD `$14`＝十进制 14");
    assert_eq!(f1.post.shrapnel_cursor, 0x03, "游标 1 → `$03`");
    assert_eq!(f1.rng, 0x0f64, "两尾的 RNG 终点");
    for (slot, mirror) in [(0usize, 2u8), (1, 4)] {
        assert_eq!(
            (
                f1.post.fliers[slot].status,
                f1.post.fliers[slot].old_status,
                f1.post.fliers[slot].y,
                f1.post.fliers[slot].old_y,
            ),
            (0, mirror, 17, 17),
            "枚 {slot} 退役、镜像留原值、位置不动"
        );
    }
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 34, "墨 34＝弹片画行 27 ＋ 记分板带 7");
    assert_eq!(
        p308_band_ink(&ink),
        p308_band_cells(4, 14),
        "带＝P298 端点律：个位 4 → 4 相消，只点十位"
    );

    // 次帧：两枚都退役 ⇒ 这一帧不再开尾。观察事实如此；`status == 0` 守卫本身在
    // 本板上不可区分（去掉它的牙全绿，见台账 F1）。
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "退役之后的那一帧");
    assert_eq!(
        (
            f2.report.hit_tails,
            f2.report.frag_attempts,
            f2.report.frags
        ),
        (0, 0, 0),
        "次帧不开尾：两枚都退役 ⇒ 报告全零"
    );
    assert_eq!(m.current_score(), 14, "次帧不再加分");
    assert_eq!(f2.post.shrapnel_cursor, 0x03, "游标恒 `$03`");
    assert_eq!(f2.rng, 0x387f, "次帧 RNG `$387F`");
    assert_eq!(
        (f2.post.fliers[0].status, f2.post.fliers[1].status),
        (0, 0),
        "退役恒退役"
    );
    let ink2 = p306_ink(&m, &f2.page_before, &f2.page_after);
    assert_eq!(ink2.len(), 31, "次帧墨 31（链照画）");
    assert!(
        p308_band_ink(&ink2).is_empty(),
        "次帧不带墨——没加分就没字形"
    );
}

/// 这一遍钉**迟到的一尾**：同列两枚 flier，一枚在弹片的窗口里、一枚在窗口外
/// （`dy +4` 被 ×10 步距推出）。第一帧只跑一尾且与 P307 的 A 案逐字节相同
/// （第二枚不参与就不扰动）；次帧链上的弹片**重新问一遍**，那枚窗口外的 flier
/// 被别的弹片撞上——它的尾落在环的后半，**七发里六发在命中槽之后**。
#[test]
fn the_second_flier_pays_its_five_one_frame_late_mostly_behind_the_hitting_slot() {
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p307_parked(&frag, 2, 0, 1, 0, 0x20);
    fliers[1] = p307_parked(&frag, 2, 0, 4, 0, 0x20);
    p307_write_fliers(&mut m, &fliers);

    // 帧 1：只有槽 0 那一枚在窗口里——读数与 P307 的 A 案逐字节相同。
    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "窗口内那枚当帧");
    assert_eq!(
        (
            f1.report.hit_tails,
            f1.report.frag_attempts,
            f1.report.frags
        ),
        (1, 12, 12),
        "窗口外那枚不参与，就不扰动这一尾"
    );
    assert_eq!(
        (
            f1.report.frags_ahead,
            f1.report.frags_self,
            f1.report.frags_behind,
            f1.report.frags_overwritten,
        ),
        (12, 0, 0, 12),
        "命中槽是槽 0 ⇒ 十二发全在它之前"
    );
    assert_eq!(m.current_score(), 9, "只有一笔 ＋5：4 → 9");
    assert_eq!(f1.post.shrapnel_cursor, 0x0d, "游标 1 → `$0D`");
    assert_eq!(f1.rng, 0x8620, "P307 的 A 案同一个 RNG 终点");
    assert_eq!(
        (f1.post.fliers[0].status, f1.post.fliers[1].status),
        (0, 2),
        "窗口内那枚退役，窗口外那枚整帧活着"
    );

    // 帧 2：链上的弹片重新问一遍——迟到的那一尾在环的后半落位。
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "迟到那一尾");
    assert_eq!(
        (
            f2.report.hit_tails,
            f2.report.frag_attempts,
            f2.report.frags
        ),
        (1, 13, 7),
        "迟到那一尾排期 13 发只占下 7 格"
    );
    assert_eq!(
        (
            f2.report.frags_ahead,
            f2.report.frags_self,
            f2.report.frags_behind,
            f2.report.frags_overwritten,
        ),
        (1, 1, 5, 6),
        "七发：一发在命中槽之前、**一发正好压在命中那一格**（`frags_self` 首次非零）、五发在它之后"
    );
    assert_eq!(m.current_score(), 14, "第二笔 ＋5 迟到一帧：9 → 14");
    assert_eq!(f2.post.score.lo, 0x14, "BCD `$14`＝十进制 14");
    assert_eq!(
        f2.post.shrapnel_cursor, 0x01,
        "游标 `$0D` → `$01`（绕回环首）"
    );
    assert_eq!(f2.rng, 0x3877, "迟到那一尾的 RNG 终点");
    assert_eq!(
        (
            f2.post.fliers[0].status,
            f2.post.fliers[0].old_status,
            f2.post.fliers[1].status,
            f2.post.fliers[1].old_status,
        ),
        (0, 2, 0, 2),
        "两枚各自退役——迟到的那枚也退役"
    );
    let ink = p306_ink(&m, &f2.page_before, &f2.page_after);
    assert_eq!(ink.len(), 44, "墨 44＝画行 30 ＋ 带 14");
    assert_eq!(
        p308_band_ink(&ink),
        p308_band_cells(9, 14),
        "带＝端点律：9 → 14 个位与十位两列同改"
    );
}

/// 这一遍钉**扫掠每帧都重新问一遍**：`dy`／`xdiff` 的命中格阵不是单调矩形，
/// 而且弹片每帧都在动——今天问不中的格子，明天、后天可能问中。
///
/// - `dy +3, xdiff +2`：帧 1 不中（RNG `$CC5F`、零尾），**帧 2 中**（一尾／14 排期／
///   13 发全在命中槽之前、游标 `$01`→`$03`、RNG `$4E2F`、分 4→9）。
/// - `dy +4, xdiff 0`：帧 1、帧 2 都不中（RNG `$CC5F`、`$F57A`），**帧 3 中**
///   （13 发、游标 `$01`→`$02`、RNG `$7754`、墨 48）。
/// - `dy +1, xdiff +1`：它的四个邻格（`xdiff 0`／`+2`、`dy` 加减一档）皆中，
///   它**三帧皆不中**（RNG `$CC5F`/`$F57A`/`$1E95`、报告恒零、flier 恒 st 2、
///   分恒 4）——窗口字节与片段字节的与律在这里是棋盘形的。
/// - 三案的**未被触碰帧**逐字节相同（RNG 与墨数一致）⇒ 一枚不参与命中的 flier
///   对链本身毫无扰动。
#[test]
fn a_flier_the_sweep_misses_is_asked_again_the_next_frame_or_the_one_after() {
    let (_probe, frag, bits) = p307_base();
    for (dy, xdiff, want) in [(1i16, 0i8, true), (1, 1, false), (3, 2, false)] {
        let (mut m, _frag, _bits) = p307_base();
        p307_write_fliers(
            &mut m,
            &p307_only(p307_parked(&frag, 2, 0, dy, xdiff, 0x20)),
        );
        let fliers = m.domain_snapshot().fliers;
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let hit = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
        if want {
            assert_eq!(hit, Some(0), "dy {dy:+} xdiff {xdiff:+} 应当命中");
        } else {
            assert_eq!(hit, None, "dy {dy:+} xdiff {xdiff:+} 应当问不中");
        }
    }

    // ---- 帧 2 才中的那一格。 ----
    let (mut m, _frag, _bits) = p307_base();
    p307_write_fliers(&mut m, &p307_only(p307_parked(&frag, 2, 0, 3, 2, 0x20)));
    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "dy+3 xdiff+2 帧 1");
    assert_eq!(f1.report.hit_tails, 0, "帧 1 问不中");
    assert_eq!(f1.rng, 0xcc5f, "帧 1 的 RNG（零尾）");
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "dy+3 xdiff+2 帧 2");
    assert_eq!(
        (
            f2.report.hit_tails,
            f2.report.frag_attempts,
            f2.report.frags
        ),
        (1, 14, 13),
        "同一枚 flier，次帧被链上的弹片撞上"
    );
    assert_eq!(
        (
            f2.report.frags_ahead,
            f2.report.frags_self,
            f2.report.frags_behind,
            f2.report.frags_overwritten,
        ),
        (13, 0, 0, 13),
        "命中记录在环首 ⇒ 十三发全在它之前"
    );
    assert_eq!(m.current_score(), 9, "分迟到来一笔：4 → 9");
    assert_eq!(f2.post.shrapnel_cursor, 0x03, "游标 `$01` → `$03`");
    assert_eq!(f2.rng, 0x4e2f, "这一尾的 RNG `$4E2F`");
    assert_eq!(
        (f2.post.fliers[0].status, f2.post.fliers[0].old_status),
        (0, 2),
        "迟到那一尾同样退役"
    );

    // ---- 帧 3 才中的那一格，以及它的对照组：邻格棋盘格里三帧皆不中。 ----
    let late = p308_run_cell(4, 0);
    let miss = p308_run_cell(1, 1);
    for frame in 0..2 {
        let (a, b) = (&late[frame], &miss[frame]);
        assert_eq!(a.rng, b.rng, "帧 {frame}：不中的 flier 不扰动链——RNG 相同");
        assert_eq!(a.ink, b.ink, "帧 {frame}：墨数也相同");
        assert_eq!(a.tails, 0, "帧 {frame}：两案都还没开尾");
    }
    assert_eq!(late[2].tails, 1, "`dy +4` 那一格第三帧才中");
    assert_eq!(late[2].rng, 0x7754, "第三帧才中的那一尾 RNG `$7754`");
    assert_eq!(late[2].frags, 13, "十三发");
    assert_eq!(late[2].score, 9, "分 4 → 9");
    assert_eq!(late[2].cursor, 0x02, "游标 `$01` → `$02`");
    assert_eq!(late[2].ink, 48, "墨 48");
    assert_eq!(miss[2].tails, 0, "`dy +1, xdiff +1` 三帧皆不中");
    assert_eq!(miss[2].rng, 0x1e95, "第三帧的 RNG `$1E95`");
    assert_eq!(miss[2].score, 4, "分恒 4");
    assert_eq!(miss[2].ink, 43, "墨 43（链照画）");
    assert_eq!(miss[2].flier_status, 2, "那枚 flier 三帧之后还活着");
}

/// P309 工装：一枚停在 `dy`/`xdiff` 格上的 flier，`status`／`old_status`／镜像像素／自身
/// `x_velocity` 全部由调用方给（live＝镜像仍是构造前提）。
///
/// ★`old_x_pixel` **不是屏幕像素，是精灵槽号**：`$55B4`/`$55C2` 的指针＝
/// `FLIER_BMP_OFF_TABLE[姿态 × 7 + 槽]`，合法域只有 `0..=6`（P77q 的三段姿态 × 七槽）。
/// 越界的槽取不到指针 ⇒ `$55D0` 把整窗填 `$FF` ⇒ 域侧"必中"而 ROM 不中 ⇒ 逐字节 DIFF。
/// 上一轮探针拿 `0x18`(=24) 当"显眼的像素"，那批板因此作废，本文件一律用 `0..=6`。
fn p309_at(
    frag: &Shrapnel,
    status: u8,
    old_status: u8,
    old_x_pixel: u8,
    dy: i16,
    xdiff: i8,
    vx: u8,
) -> Flier {
    Flier {
        old_status,
        old_y: frag.y.wrapping_sub(dy as u8),
        old_x_column: frag.x_column.wrapping_sub(xdiff as u8),
        old_x_pixel,
        status,
        y: frag.y.wrapping_sub(dy as u8),
        x_column: frag.x_column.wrapping_sub(xdiff as u8),
        x_pixel: old_x_pixel,
        x_velocity: vx,
        y_velocity: 0,
    }
}

/// P309 工装：两枚异格 flier 同帧的粗读数——尾数、发数、分、游标、RNG、墨数，
/// 外加每枚 flier 的 status 与那笔尾用的字段（来自 `post.fliers` 的镜像）。
fn p309_probe_pair(
    name: &str,
    a: (i16, i8, u8, u8),
    b: (i16, i8, u8, u8),
) -> [(u16, u16, u16, u32, u8, u16, usize); 2] {
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(&frag, 2, 2, a.2, a.0, a.1, a.3);
    fliers[1] = p309_at(&frag, 2, 2, b.2, b.0, b.1, b.3);
    p307_write_fliers(&mut m, &fliers);
    let mut out = [(0, 0, 0, 0, 0, 0, 0); 2];
    for (frame, slot) in out.iter_mut().enumerate() {
        let f = p306_frame(&mut m);
        *slot = (
            f.report.hit_tails,
            f.report.frag_attempts,
            f.report.frags,
            m.current_score(),
            f.post.shrapnel_cursor,
            f.rng,
            p306_ink(&m, &f.page_before, &f.page_after).len(),
        );
        println!(
            "  {name} 帧 {frame}: 尾{}/试{}/片{} 前{} 自{} 后{} 覆{}｜分 {:>3} 游标 {:#04x} rng {:#06x} 墨 {:>3}｜枚 0 st {:#04x} 枚 1 st {:#04x}",
            f.report.hit_tails,
            f.report.frag_attempts,
            f.report.frags,
            f.report.frags_ahead,
            f.report.frags_self,
            f.report.frags_behind,
            f.report.frags_overwritten,
            m.current_score(),
            f.post.shrapnel_cursor,
            f.rng,
            slot.6,
            f.post.fliers[0].status,
            f.post.fliers[1].status,
        );
    }
    out
}

/// P309 探针：退役记录挡在活记录之前——`$5552` 的 `status == 0` 守卫到底让谁被问中。
#[test]
#[ignore = "P309 probe: a retired record parked before a live one in the same cell"]
fn probe_p309_retired_before_live() {
    let (_probe, frag, _bits) = p307_base();
    let no_paras = [Para::default(); PARA_SLOTS];
    for (dy, xdiff) in [(1i16, 0i8), (1, -1), (1, 2), (0, 0), (3, 2)] {
        for (retire_slot, live_slot) in [(0usize, 1usize), (1usize, 0usize)] {
            let mut fliers = [Flier::default(); FLIER_SLOTS];
            let retired = p309_at(&frag, 0, 2, 0x03, dy, xdiff, 0x04);
            let live = p309_at(&frag, 4, 4, 0x00, dy, xdiff, 0x20);
            fliers[retire_slot] = retired;
            fliers[live_slot] = live;
            println!("---- dy {dy:+} xdiff {xdiff:+}：退役在枚 {retire_slot}，活在枚 {live_slot}");
            p307_readout(
                &format!("dy{dy:+} xdiff{xdiff:+} 退役枚{retire_slot} 活枚{live_slot}"),
                fliers,
                no_paras,
            );
        }
    }
}

/// P309 探针：`xdiff +3`（最右一列，门内）——`offset == 3` 那条"右边缘"支走不走得成。
///
/// ★`status` 只跑 `{2, 4}`：先前这一圈还带 `status == 3`，11 行 DIFF 全落在 `st 3` 的板上
/// （`st 2`/`st 4` 逐字节干净，单线程复跑确认）。3 不在骑乘能到的姿态域 `{0, 2, 4}`（P77q）
/// 里——`flier_sprite_ptr(3, _)` 的指针落在另一段美术块上，与上面 `p309_at` 文档里那条槽号越界同类的
/// **越界退化**，不是新 bug；板上的 `st 3` 与域侧的 `st 3` 不同形，本探针因此不再摆它。
#[test]
#[ignore = "P309 probe: the offset-3 right-edge skip, one column inside the gate \
            (pose domain {2, 4} only: st 3 is off P77q and degrades out of domain)"]
fn probe_p309_right_edge_gate() {
    let none = [Flier::default(); FLIER_SLOTS];
    let no_paras = [Para::default(); PARA_SLOTS];
    let (_probe, frag, _bits) = p307_base();
    for dy in -4i16..=3 {
        // 姿态域 `{0, 2, 4}`（P77q）内的两档；`3` 见函数头说明。
        for status in [2u8, 4] {
            for pix in [0u8, 0x03] {
                let mut fliers = none;
                fliers[0] = p309_at(&frag, status, status, pix, dy, 3, 0x20);
                println!("---- dy {dy:+} xdiff +3 st {status} pix {pix:#04x}");
                p308_frames(
                    &format!("xdiff+3 dy{dy:+} st{status} pix{pix:#04x}"),
                    fliers,
                    no_paras,
                    2,
                );
            }
        }
    }
}

/// P309 探针：两枚**异格**且都带自己的字段（像素／vx 各异）——同帧能不能都中，
/// 两笔尾是否各抄自己那一枚。
#[test]
#[ignore = "P309 probe: two fliers in different cells, each with its own pixel and vx"]
fn probe_p309_two_cells_own_fields() {
    for b in [
        (1i16, 2i8, 0x03u8, 0x04u8),
        (1, -1, 0x03, 0x04),
        (0, 1, 0x03, 0x04),
        (2, 1, 0x03, 0x04),
        (3, 0, 0x03, 0x04),
        (0, 2, 0x03, 0x04),
        (-1, 1, 0x03, 0x04),
        (2, 0, 0x03, 0x04),
    ] {
        p309_probe_pair("A(dy+1,0,pix0,vx$20)＋B", (1, 0, 0x00, 0x20), b);
    }
}

/// P309 探针：两枚异格 flier 同帧时，**逐槽**看那两笔尾各自抄了谁的字段。
#[test]
#[ignore = "P309 probe: per-slot fields of the two tails, which flier did each copy"]
fn probe_p309_pair_slot_fields() {
    // 别名只为把这枚四字元组钉在类型上（clippy 嫌它复杂，值域本身没变化）。
    type Case<'a> = (&'a str, (i16, i8, u8, u8));
    let cases: [Case; 4] = [
        ("B=(dy+1,+2,pix$00,vx$20) 与 A 同字段", (1, 2, 0x00, 0x20)),
        ("B=(dy+1,+2,pix$03,vx$04)", (1, 2, 0x03, 0x04)),
        ("B=(dy+1,-1,pix$03,vx$04)", (1, -1, 0x03, 0x04)),
        ("B=(dy+2,+1,pix$03,vx$04)", (2, 1, 0x03, 0x04)),
    ];
    for (name, b) in cases {
        let (mut m, frag, _bits) = p307_base();
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, 2, 2, 0x00, 1, 0, 0x20);
        fliers[1] = p309_at(&frag, 2, 2, b.2, b.0, b.1, b.3);
        p307_write_fliers(&mut m, &fliers);
        println!(
            "=== {name}：枚 0 镜像 pix $00 vx $20，枚 1 镜像 pix {:#04x} vx {:#04x}",
            b.2, b.3
        );
        for frame in 0..2 {
            let f = p306_frame(&mut m);
            println!(
                "  帧 {frame}: 尾{} 游标 {:#04x} rng {:#06x}",
                f.report.hit_tails, f.post.shrapnel_cursor, f.rng,
            );
            let mut row = String::new();
            for (i, rec) in f.post.shrapnel.iter().enumerate() {
                row.push_str(&format!(
                    "{}[{}:{:#04x}/{:#04x} v{:#04x} st{:#04x}] ",
                    if i == usize::from(f.post.shrapnel_cursor) {
                        ">"
                    } else {
                        " "
                    },
                    i,
                    rec.x_column,
                    rec.x_pixel_x8,
                    rec.x_velocity,
                    rec.status,
                ));
            }
            println!("    {row}");
            for (i, fl) in f.post.fliers.iter().enumerate() {
                if fl.old_status != 0 {
                    println!(
                        "    枚 {i}: st {:#04x} old_st {:#04x} 镜像(y {} col {} pix {:#04x}) vx {:#04x}",
                        fl.status, fl.old_status, fl.old_y, fl.old_x_column, fl.old_x_pixel,
                        fl.x_velocity,
                    );
                }
            }
        }
    }
}

/// P309 工装：[`shrapnel_hits_flier`] 的逐行克隆，只多两个开关——`guard` 关掉时
/// 撤掉 `$5552` 循环的 `status == 0`／`old_status == 0` 守卫，`gate` 关掉时撤掉
/// "右边缘"那条 `offset != 3` 的第二测门。仅用于找板：哪块板真的由这两条决定成败。
fn p309_sweep_variant(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    guard: bool,
    gate: bool,
    second: bool,
) -> Option<u8> {
    for (slot, flier) in fliers.iter().enumerate() {
        if guard && (flier.old_status == 0 || flier.status == 0) {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let mut frag_byte = xrow as usize * 2;
        let mut step = 0i16;
        loop {
            if offset >= 0 {
                let index = (offset + 4 * step) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            if second && (!gate || offset != 3) {
                let index = (offset + 4 * step + 1) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            let next_offset = offset + 4 * (step + 1);
            if next_offset >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    None
}

/// P309 探针：合法姿态域（`status ∈ {2,4}`、`x_pixel 0..=6`）的命中表，标出
/// **由门决定成败**的格子——`x` 两版皆中，`.` 两版皆不中，`G` 只有撤门才中。
#[test]
#[ignore = "P309 probe: the legal-pose clash table, and which cells the offset-3 gate decides"]
fn probe_p309_gate_flip_scan() {
    let (_probe, frag, bits) = p307_base();
    println!("图例：每格 5 列 = xdiff -1/0/+1/+2/+3，每 14 格一组 = dy -4..+9");
    for status in [2u8, 4] {
        for pix in 0u8..=6 {
            let mut line = String::new();
            let mut flips = Vec::new();
            for dy in -4i16..=9 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let gated =
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                    let open =
                        p309_sweep_variant(&frag, &fliers, &bits, &windows, true, false, true);
                    let mark = match (gated.is_some(), open.is_some()) {
                        (false, false) => '.',
                        (true, true) => 'x',
                        (false, true) => {
                            flips.push((dy, xdiff));
                            'G'
                        }
                        (true, false) => unreachable!("撤门只会增加命中"),
                    };
                    line.push(mark);
                }
                line.push('|');
            }
            println!(
                "st {status} pix {pix}: {line} 门翻面格 {flips:?}",
                line = line,
                flips = flips
            );
        }
    }
}

/// P309 探针：退役记录挡在活记录之前，**且退役那枚的镜像姿态真的与弹片相撞**——
/// 机器按 `old_status`/`old_x_pixel` 建指针，所以板上有亮窗，跳过它只能是守卫干的。
#[test]
#[ignore = "P309 probe: a retired record with a clashing mirror pose parked before a live one"]
fn probe_p309_guard_lit_window() {
    let (_probe, frag, bits) = p307_base();
    for (dy, xdiff) in [(1i16, 0i8), (1, -1), (1, 2), (0, 0), (2, 1)] {
        for retire_pix in 0u8..=6 {
            for live_pix in 0u8..=6 {
                let mut fliers = [Flier::default(); FLIER_SLOTS];
                fliers[0] = p309_at(&frag, 0, 2, retire_pix, dy, xdiff, 0x04);
                fliers[1] = p309_at(&frag, 4, 4, live_pix, dy, xdiff, 0x20);
                let dark = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                // 机器读的是镜像姿态：把退役那枚的 status 临时抬回 old_status 取窗。
                let mut mirror = [Flier::default(); FLIER_SLOTS];
                mirror[0] = Flier {
                    status: fliers[0].old_status,
                    ..fliers[0]
                };
                mirror[1] = fliers[1];
                let lit = sabotage_domain::flier_art::flier_bitmaps(&mirror);
                let with_guard = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &lit);
                let no_guard = p309_sweep_variant(&frag, &fliers, &bits, &lit, false, true, true);
                let dark_hit = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &dark);
                if with_guard == no_guard {
                    continue;
                }
                println!(
                    "dy {dy:+} xdiff {xdiff:+} 退役 pix {retire_pix:#04x} 活 pix {live_pix:#04x}：\
                     暗窗 {dark_hit:?}｜亮窗带守卫 {with_guard:?}｜亮窗撤守卫 {no_guard:?}"
                );
            }
        }
    }
}

/// P309 探针：枚 0 固定在 A 案格（`dy+1, xdiff 0`），枚 1 扫全合法姿态域——
/// 同一帧**两笔尾**的板，逐槽看两笔尾各抄了谁的字段。
#[test]
#[ignore = "P309 probe: two fliers in different cells, both dead in one frame"]
fn probe_p309_pair_frame_scan() {
    let mut found = 0usize;
    for status_b in [2u8, 4] {
        for pix_b in 0u8..=6 {
            for dy_b in -4i16..=9 {
                for xdiff_b in [-1i8, 0, 1, 2, 3] {
                    let (mut m, frag, _bits) = p307_base();
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, 2, 2, 0, 1, 0, 0x20);
                    fliers[1] = p309_at(&frag, status_b, status_b, pix_b, dy_b, xdiff_b, 0x04);
                    p307_write_fliers(&mut m, &fliers);
                    let f = p306_frame(&mut m);
                    if f.report.hit_tails != 2 {
                        continue;
                    }
                    let clean = f.slots == f.post.shrapnel
                        && f.paras == f.post.paras
                        && f.fliers == f.post.fliers
                        && f.page.page() == &f.page_after[..];
                    let ink = p306_ink(&m, &f.page_before, &f.page_after).len();
                    found += 1;
                    println!(
                        "B=st {status_b} pix {pix_b:#04x} dy {dy_b:+} xdiff {xdiff_b:+}：\
                         parity {}｜游标 {:#04x} rng {:#06x} 分 {} 墨 {ink}｜\
                         尾{}/试{}/片{} 前{} 自{} 后{} 覆{}｜枚 0 st {:#04x} 枚 1 st {:#04x}",
                        if clean { "净" } else { "DIFF" },
                        f.post.shrapnel_cursor,
                        f.rng,
                        m.current_score(),
                        f.report.hit_tails,
                        f.report.frag_attempts,
                        f.report.frags,
                        f.report.frags_ahead,
                        f.report.frags_self,
                        f.report.frags_behind,
                        f.report.frags_overwritten,
                        f.post.fliers[0].status,
                        f.post.fliers[1].status,
                    );
                }
            }
        }
    }
    println!("同帧两尾的板共 {found} 块");
}

/// P309 探针：换**弹片自己的图形**找门翻面的板——本线的造板器固定用 set 3／
/// fine 0 那套片段字节，门（`offset == 3` 跳第二测）在这套字节上从不决定成败
/// （`probe_p309_gate_flip_scan` 的十四行全是空翻面表）。这里把片段图形当旋钮，
/// 扫遍 `$5658` 的七套 × `$5651` 的七个次列，找哪套片段字节能让门说了算。
#[test]
#[ignore = "P309 probe: which fragment art makes the offset-3 gate decide the outcome"]
fn probe_p309_gate_flip_across_frag_art() {
    let (_probe, frag, _base_bits) = p307_base();
    let mut total = 0usize;
    for frag_set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(frag_set, fine);
            let mut flips = Vec::new();
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    for dy in -4i16..=9 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let mut fliers = [Flier::default(); FLIER_SLOTS];
                            fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                            let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                            let gated = sabotage_domain::shrapnel_hits_flier(
                                &frag, &fliers, &bits, &windows,
                            );
                            let open = p309_sweep_variant(
                                &frag, &fliers, &bits, &windows, true, false, true,
                            );
                            if gated.is_none() && open.is_some() {
                                flips.push((frag_set, fine, status, pix, dy, xdiff));
                            }
                        }
                    }
                }
            }
            total += flips.len();
            if flips.is_empty() {
                continue;
            }
            for (set, f, status, pix, dy, xdiff) in flips.iter().take(12) {
                println!(
                    "set {set} fine {f} 姿态 st {status} pix {pix}：dy {dy:+} xdiff {xdiff:+} \
                     关门不中、撤门中"
                );
            }
            println!("set {frag_set} fine {fine}：共 {} 块翻面板", flips.len());
        }
    }
    println!("全表翻面板 {total} 块");
}

/// P309 探针：把弹片挪到 `$5651` 的 fine 5 次列（片段图形仍是本线一贯的 set 3），
/// 三态命中标：`.` 三版皆不中；`F` 首测就中（撤不撤门、有没有第二测都中）；
/// `S` 只有第二测在时才中（`offset != 3` ⇒ 第二测照跑）；`G` 只有撤掉右边缘门才中。
#[test]
#[ignore = "P309 probe: the fine-5 clash table, split by which of the two tests decides"]
fn probe_p309_fine5_grid() {
    let (_probe, frag, _base) = p307_base();
    for fine in [0u8, 5, 6] {
        let bits = shrapnel_bitmap(3, fine);
        println!(
            "=== set 3 fine {fine}（x_pixel_x8 = {}）片段字节 {bits:02x?}",
            fine * 8
        );
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                let mut line = String::new();
                for dy in -4i16..=9 {
                    for xdiff in [-1i8, 0, 1, 2, 3] {
                        let mut fliers = [Flier::default(); FLIER_SLOTS];
                        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                        let prod =
                            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                        let open =
                            p309_sweep_variant(&frag, &fliers, &bits, &windows, true, false, true);
                        let only_first =
                            p309_sweep_variant(&frag, &fliers, &bits, &windows, true, true, false);
                        let mark = match (prod.is_some(), open.is_some(), only_first.is_some()) {
                            (false, false, _) => '.',
                            (false, true, _) => 'G',
                            (true, true, false) => 'S',
                            (true, true, true) => 'F',
                            (true, false, _) => unreachable!("撤门只会增加命中"),
                        };
                        line.push(mark);
                    }
                    line.push('|');
                }
                println!("  st {status} pix {pix}: {line}");
            }
        }
    }
}

/// P309 工装：`p307_base` 的换次列版——弹片仍是 `$5658` 的 set 3，只把它挪到
/// `$5651` 的 `fine` 次列（`x_pixel_x8 = fine * 8`，镜像同步），闸门墨按新的
/// 片段字节重算。fine 0 逐字节等于 `p307_base`。
fn p309_fine_board(fine: u8) -> (SemanticMachine, Shrapnel, [u8; 10]) {
    let (mut m, promoted, _bits) = p307_base();
    let frag = Shrapnel {
        x_pixel_x8: fine * 8,
        old_x_pixel_x8: fine * 8,
        ..promoted
    };
    poke_record(&mut m, 0, &frag);
    let bits = shrapnel_bitmap(3, frag.x_pixel_x8 >> 3);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    let gate_addr = line(&m, frag.y + (lit / 2) as u8) + u16::from(frag.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);
    (m, frag, bits)
}

/// P309 探针：fine 5 板上核对 `probe_p309_fine5_grid` 挑出的对照格——
/// `offset == 3` 那两格（`dy 0/+3`、`dy -1/+3`）机器该零尾，
/// `offset == 2` 那两格该命中并退役。
#[test]
#[ignore = "P309 probe: verify the fine-5 right-edge pair against the machine"]
fn probe_p309_fine5_pair_board() {
    let no_paras = [Para::default(); PARA_SLOTS];
    for (dy, xdiff) in [(0i16, 2i8), (0, 3), (-1, 2), (-1, 3), (-2, 3), (1, 3)] {
        let (mut m, frag, _bits) = p309_fine_board(5);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, 2, 2, 0, dy, xdiff, 0x20);
        p307_write_fliers(&mut m, &fliers);
        write_paras(&mut m, &no_paras);
        println!("---- fine 5：dy {dy:+} xdiff {xdiff:+} st 2 pix 0（offset 奇偶见探针表）");
        for frame in 0..2 {
            let f = p306_frame(&mut m);
            let ink = p306_ink(&m, &f.page_before, &f.page_after).len();
            println!(
                "  帧 {frame}: parity slots {} paras {} fliers {} page {}｜尾{}/试{}/片{} \
                 分 {}→{} 游标 {:#04x}→{:#04x} rng {:#06x} 墨 {ink}｜枚 0 st {:#04x}/old {:#04x}",
                if f.slots == f.post.shrapnel {
                    "同"
                } else {
                    "DIFF"
                },
                if f.paras == f.post.paras {
                    "同"
                } else {
                    "DIFF"
                },
                if f.fliers == f.post.fliers {
                    "同"
                } else {
                    "DIFF"
                },
                {
                    let diff = f
                        .page
                        .page()
                        .iter()
                        .zip(&f.page_after)
                        .filter(|(&w, &g)| w != g)
                        .count();
                    if diff == 0 {
                        "同".to_string()
                    } else {
                        format!("{diff} DIFF")
                    }
                },
                f.report.hit_tails,
                f.report.frag_attempts,
                f.report.frags,
                f.score.lo,
                f.post.score.lo,
                f.cursor,
                f.post.shrapnel_cursor,
                f.rng,
                f.post.fliers[0].status,
                f.post.fliers[0].old_status,
            );
        }
    }
}

/// P309 探针：两笔异格尾的**逐槽**归属。枚 0 固定在 A 案格（`dy+1, xdiff 0`，镜像
/// pix `$00`、vx `$20`），枚 1 摆在 `dy+1, xdiff +2`（st 4、pix `$03`、vx `$04`）。
/// 三份读数：只有 A、只有 B、A＋B，外加"A＋B 相对单枚版改了哪些槽"。
#[test]
#[ignore = "P309 probe: per-slot fields of two tails from two different records"]
fn probe_p309_two_tail_slot_fields() {
    let ring_of = |a_live: bool, b_live: bool| -> [sabotage_domain::Shrapnel; SHRAPNEL_SLOTS] {
        let (mut m, frag, _bits) = p307_base();
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        if a_live {
            fliers[0] = p309_at(&frag, 2, 2, 0, 1, 0, 0x20);
        }
        if b_live {
            fliers[1] = p309_at(&frag, 4, 4, 3, 1, 2, 0x04);
        }
        p307_write_fliers(&mut m, &fliers);
        let f = p306_frame(&mut m);
        f.post.shrapnel
    };
    let print_ring = |name: &str, ring: &[sabotage_domain::Shrapnel; SHRAPNEL_SLOTS]| {
        for (i, rec) in ring.iter().enumerate() {
            println!(
                "  {name} slot {i:02}: col {} pix {:#04x} vx {:#04x} y {} st {:#04x} co {:#04x} \
                 ｜old(st {:#04x} y {} col {} pix {:#04x})",
                rec.x_column,
                rec.x_pixel_x8,
                rec.x_velocity,
                rec.y,
                rec.status,
                rec.color,
                rec.old_status,
                rec.old_y,
                rec.old_x_column,
                rec.old_x_pixel_x8,
            );
        }
    };
    let only_a = ring_of(true, false);
    let only_b = ring_of(false, true);
    let both = ring_of(true, true);
    print_ring("只有 A", &only_a);
    print_ring("只有 B", &only_b);
    print_ring("A＋B", &both);
    let a_diff: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|&i| both[i] != only_a[i])
        .collect();
    let b_diff: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|&i| both[i] != only_b[i])
        .collect();
    println!("A＋B 相对只有 A 改了槽 {a_diff:?}");
    println!("A＋B 相对只有 B 改了槽 {b_diff:?}");
    let quiet: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|&i| both[i] == only_a[i] && both[i] == only_b[i])
        .collect();
    println!("两版皆同的槽 {quiet:?}");
}

/// P309 探针：同一格里摆"退役＋活"两枚，枚序两个方向都跑——机器到底问哪一枚。
#[test]
#[ignore = "P309 probe: retired and live in one cell, which one does the ROM ask"]
fn probe_p309_guard_board() {
    for (retire_slot, live_slot) in [(0usize, 1usize), (1usize, 0usize)] {
        let (mut m, frag, _bits) = p307_base();
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[retire_slot] = p309_at(&frag, 0, 2, 3, 1, 0, 0x04);
        fliers[live_slot] = p309_at(&frag, 4, 4, 0, 1, 0, 0x20);
        p307_write_fliers(&mut m, &fliers);
        println!("---- 退役枚 {retire_slot}（镜像 st 2 pix $03 vx $04）＋活枚 {live_slot}（st 4 pix $00 vx $20），同在 A 案格");
        for frame in 0..2 {
            let f = p306_frame(&mut m);
            let ink = p306_ink(&m, &f.page_before, &f.page_after).len();
            println!(
                "  帧 {frame}: parity slots {} fliers {} page {}｜尾{}/试{}/片{} 前{} 自{} 后{} 覆{} \
                 分 {}→{} 游标 {:#04x} rng {:#06x} 墨 {ink}",
                if f.slots == f.post.shrapnel { "同" } else { "DIFF" },
                if f.fliers == f.post.fliers { "同" } else { "DIFF" },
                {
                    let diff = f
                        .page
                        .page()
                        .iter()
                        .zip(&f.page_after)
                        .filter(|(&w, &g)| w != g)
                        .count();
                    if diff == 0 { "同".to_string() } else { format!("{diff} DIFF") }
                },
                f.report.hit_tails,
                f.report.frag_attempts,
                f.report.frags,
                f.report.frags_ahead,
                f.report.frags_self,
                f.report.frags_behind,
                f.report.frags_overwritten,
                f.score.lo,
                f.post.score.lo,
                f.post.shrapnel_cursor,
                f.rng,
            );
            for (i, fl) in f.post.fliers.iter().enumerate() {
                if fl.old_status != 0 || fl.status != 0 {
                    println!(
                        "    枚 {i}: st {:#04x} old_st {:#04x} 镜像(y {} col {} pix {:#04x}) vx {:#04x}",
                        fl.status, fl.old_status, fl.old_y, fl.old_x_column, fl.old_x_pixel,
                        fl.x_velocity,
                    );
                }
            }
        }
    }
}

/// P309 探针：写证人前的最后一轮读数——三块板各跑若干帧，把要写进断言的数一次取全。
#[test]
#[ignore = "P309 probe: the numbers the three P309 witnesses will assert"]
fn probe_p309_witness_numbers() {
    let run = |name: &str, board: &mut SemanticMachine, frames: usize| {
        for frame in 0..frames {
            let f = p306_frame(board);
            let ink = p306_ink(board, &f.page_before, &f.page_after);
            println!(
                "  {name} 帧 {frame}: parity slots {} fliers {} page {}｜尾{}/试{}/片{} 前{} 自{} 后{} 覆{} \
                 分 {}→{} 游标 {:#04x} rng {:#06x} 墨 {} 带列 {:?}",
                if f.slots == f.post.shrapnel { "同" } else { "DIFF" },
                if f.fliers == f.post.fliers { "同" } else { "DIFF" },
                {
                    let diff = f
                        .page
                        .page()
                        .iter()
                        .zip(&f.page_after)
                        .filter(|(&w, &g)| w != g)
                        .count();
                    if diff == 0 { "同".to_string() } else { format!("{diff} DIFF") }
                },
                f.report.hit_tails,
                f.report.frag_attempts,
                f.report.frags,
                f.report.frags_ahead,
                f.report.frags_self,
                f.report.frags_behind,
                f.report.frags_overwritten,
                f.score.lo,
                f.post.score.lo,
                f.post.shrapnel_cursor,
                f.rng,
                ink.len(),
                ink.iter()
                    .filter(|&&(row, _)| {
                        (SCORE_FIRST_ROW..SCORE_FIRST_ROW + SCORE_GLYPH_ROWS as u8).contains(&row)
                    })
                    .map(|&(_, col)| col)
                    .collect::<Vec<_>>(),
            );
            for (i, rec) in f.post.shrapnel.iter().enumerate() {
                println!(
                    "    {name} 帧 {frame} slot {i:02}: col {} pix {:#04x} vx {:#04x} y {} st {:#04x} co {:#04x}",
                    rec.x_column, rec.x_pixel_x8, rec.x_velocity, rec.y, rec.status, rec.color,
                );
            }
            for (i, fl) in f.post.fliers.iter().enumerate() {
                if fl.old_status != 0 || fl.status != 0 {
                    println!(
                        "    {name} 帧 {frame} 枚 {i}: st {:#04x} old {:#04x} 镜像(y {} col {} pix {:#04x}) vx {:#04x}",
                        fl.status, fl.old_status, fl.old_y, fl.old_x_column, fl.old_x_pixel,
                        fl.x_velocity,
                    );
                }
            }
        }
    };

    // ---- 板一：同格"退役＋活"，以及只有那一枚活记录的对照。 ----
    for (name, retired_first) in [("守卫-同格两枚", true), ("守卫-只有活枚", false)] {
        let (mut m, frag, _bits) = p307_base();
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        if retired_first {
            fliers[0] = p309_at(&frag, 0, 2, 3, 1, 0, 0x04);
        }
        fliers[if retired_first { 1 } else { 0 }] = p309_at(&frag, 4, 4, 0, 1, 0, 0x20);
        p307_write_fliers(&mut m, &fliers);
        println!("== {name}");
        run(name, &mut m, 2);
    }

    // ---- 板二：fine 5 的对照格 / 门格 / 空板基线。 ----
    for (name, cell) in [
        ("门格 dy0+3", Some((0i16, 3i8))),
        ("控制 dy0+1", Some((0, 1))),
        ("控制 dy-1+1", Some((-1, 1))),
        ("门格 dy-1+3", Some((-1, 3))),
        ("行2格 dy1+3", Some((1, 3))),
        ("空板", None),
    ] {
        let (mut m, frag, _bits) = p309_fine_board(5);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        if let Some((dy, xdiff)) = cell {
            fliers[0] = p309_at(&frag, 2, 2, 0, dy, xdiff, 0x20);
        }
        p307_write_fliers(&mut m, &fliers);
        println!("== {name}");
        run(name, &mut m, 3);
    }

    // ---- 板三：异格两枚，各抄自己字段。 ----
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(&frag, 2, 2, 0, 1, 0, 0x20);
    fliers[1] = p309_at(&frag, 4, 4, 3, 1, 2, 0x04);
    p307_write_fliers(&mut m, &fliers);
    println!("== 异格两枚 A＋B");
    run("A＋B", &mut m, 2);
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(&frag, 2, 2, 0, 1, 0, 0x20);
    p307_write_fliers(&mut m, &fliers);
    println!("== 异格对照 只有 A");
    run("只有 A", &mut m, 2);
}

/// 这一遍把 P308 记下的**空变异 F1**（`$5552` 扫掠里那句 `status == 0` 守卫）转成板。
/// 板子＝P307 的 A 案格（弹片在列 5、行 18；flier 停在 `dy +1, xdiff 0`），格里摆两枚：
/// **枚 0 已退役**（`status $00`、镜像 `old_status $02`、镜像像素 `$03`、vx `$04`），
/// **枚 1 活着**（`status $04`、镜像像素 `$00`、vx `$20`）。两枚的镜像姿态都与弹片相撞。
///
/// - **机器只问活的那一枚**：一尾、十二发、游标 `$0D`、RNG `$8620`、分 4 → 9，与
///   "格里只有那枚活的"**逐槽逐字节相同**——退役那枚连自己的字段都没进尾（它的像素
///   `$03`／vx `$04` 在十四槽里一处都找不到）。
/// - **守卫在窗口之前**：`$55B4`/`$55C2` 的精灵指针只由**镜像对** `old_status`/`old_x_pixel`
///   建成，所以板上那一格的窗是亮的（把 `status` 抬回 `old_status` 就取到它）。用这扇
///   亮窗直接问例程：只摆退役那枚 ⇒ `None`；把同一枚抬成活 ⇒ `Some(0)`。同一扇窗、
///   同一个格子，只差 `status == 0` 一句。撤掉那句牙（F1）在这里翻红。
/// - **不是"先摆的先中"**：把两枚的枚序对调（活在枚 0、退役在枚 1），亮窗问出的仍是
///   **活的那一枚**（`Some(0)`），机器的读数也逐槽不变。
#[test]
fn a_retired_record_shares_the_cell_but_never_answers_the_sweep() {
    let retired = |frag: &Shrapnel| p309_at(frag, 0, 2, 0x03, 1, 0, 0x04);
    let live = |frag: &Shrapnel| p309_at(frag, 4, 4, 0x00, 1, 0, 0x20);

    // ---- 规则级：同一扇**镜像亮窗**，只差守卫那一句。 ----
    let (_probe, frag, bits) = p307_base();
    let mut solo_retired = [Flier::default(); FLIER_SLOTS];
    solo_retired[0] = retired(&frag);
    // 机器按镜像对建指针：把 status 抬回 old_status 就是板上那一格真正亮着的窗。
    let mirror_window = {
        let mut raised = solo_retired;
        raised[0].status = raised[0].old_status;
        sabotage_domain::flier_art::flier_bitmaps(&raised)
    };
    assert!(
        mirror_window[0].iter().any(|&byte| byte & 0x7f != 0),
        "退役那枚的镜像姿态在格上是亮的——窗里有点"
    );
    assert_eq!(
        sabotage_domain::shrapnel_hits_flier(&frag, &solo_retired, &bits, &mirror_window),
        None,
        "亮窗也问不中：`status == 0` 的记录在求与之前就被跳过"
    );
    let mut raised = solo_retired;
    raised[0].status = raised[0].old_status;
    assert_eq!(
        sabotage_domain::shrapnel_hits_flier(&frag, &raised, &bits, &mirror_window),
        Some(0),
        "同一扇窗、同一格，把 status 抬回 2 就中——差别只在守卫那一句"
    );
    let mut swapped = [Flier::default(); FLIER_SLOTS];
    swapped[0] = live(&frag);
    swapped[1] = retired(&frag);
    let swapped_window = {
        let mut raised = swapped;
        raised[1].status = raised[1].old_status;
        sabotage_domain::flier_art::flier_bitmaps(&raised)
    };
    assert_eq!(
        sabotage_domain::shrapnel_hits_flier(&frag, &swapped, &bits, &swapped_window),
        Some(0),
        "枚序对调：先摆的退役记录仍然不被问中"
    );

    // ---- 机器级：同格"退役＋活"。 ----
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = retired(&frag);
    fliers[1] = live(&frag);
    p307_write_fliers(&mut m, &fliers);
    let (mut solo, frag2, _bits2) = p307_base();
    let mut solo_fliers = [Flier::default(); FLIER_SLOTS];
    solo_fliers[1] = live(&frag2);
    p307_write_fliers(&mut solo, &solo_fliers);

    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "同格退役＋活：命中帧");
    assert_eq!(
        (
            f1.report.hit_tails,
            f1.report.frag_attempts,
            f1.report.frags
        ),
        (1, 12, 12),
        "只开一尾——退役那枚没有被问中"
    );
    assert_eq!(
        (
            f1.report.frags_ahead,
            f1.report.frags_self,
            f1.report.frags_behind,
            f1.report.frags_overwritten,
        ),
        (12, 0, 0, 12),
        "十二发全在命中槽之前"
    );
    assert_eq!(m.current_score(), 9, "只有一笔 ＋5：4 → 9");
    assert_eq!(f1.post.shrapnel_cursor, 0x0d, "游标 1 → `$0D`");
    assert_eq!(f1.rng, 0x8620, "这一尾的 RNG `$8620`");
    assert_eq!(
        (
            f1.post.fliers[1].status,
            f1.post.fliers[1].old_status,
            f1.post.fliers[1].old_y,
            f1.post.fliers[1].old_x_column,
        ),
        (0, 4, 17, 5),
        "活的那枚退役，镜像留着"
    );
    assert_eq!(
        (
            f1.post.fliers[0].status,
            f1.post.fliers[0].old_status,
            f1.post.fliers[0].old_x_pixel,
            f1.post.fliers[0].x_velocity,
        ),
        (0, 2, 0x03, 0x04),
        "退役那枚整帧没被碰过：像素 `$03`／vx `$04` 原样"
    );
    let s1 = p306_frame(&mut solo);
    p307_law_one(&solo, &s1, "对照：格里只有活的那枚");
    assert_eq!(
        f1.post.shrapnel, s1.post.shrapnel,
        "十四槽逐字节相同——尾抄的全是活那枚的字段"
    );
    assert_eq!(
        (f1.rng, f1.post.score.lo),
        (s1.rng, s1.post.score.lo),
        "RNG 与分也相同"
    );
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 31, "墨 31");
    assert_eq!(
        p308_band_ink(&ink),
        p308_band_cells(4, 9),
        "带墨＝P298 端点律那一格：4 → 9 只换个位"
    );

    // ---- 次帧：两枚皆退役 ⇒ 不再开尾；与对照仍然逐槽相同。 ----
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "同格退役＋活：次帧");
    assert_eq!(
        (
            f2.report.hit_tails,
            f2.report.frag_attempts,
            f2.report.frags
        ),
        (0, 0, 0),
        "次帧报告全零"
    );
    assert_eq!(f2.rng, 0xaf3b, "次帧 RNG `$AF3B`");
    assert_eq!(f2.post.shrapnel_cursor, 0x0d, "游标恒 `$0D`");
    let s2 = p306_frame(&mut solo);
    p307_law_one(&solo, &s2, "对照的次帧");
    assert_eq!(f2.post.shrapnel, s2.post.shrapnel, "次帧十四槽仍逐字节相同");
    let ink2 = p306_ink(&m, &f2.page_before, &f2.page_after);
    assert_eq!(ink2.len(), 28, "次帧墨 28（链照画）");
    assert!(p308_band_ink(&ink2).is_empty(), "次帧不带墨");
}

/// 这一遍把 P308 记下的**空变异 F6**（第二测外面那句 `offset != 3`，即"窗口右边缘"
/// 那一支）转成板。造板器换一次弹片的**次列**：`p309_fine_board(5)` 仍是 `$5658` 的
/// set 3，只是把它挪到 `$5651` 的 fine 5——片段字节成了
/// `[80,80,80,82,80,8f,80,86,80,80]`，只有低几位有点，于是命中几乎全靠**第二测**
/// （`offset + 4*step + 1` 那一次求与）。flier 一律 `st $02`、镜像槽 `$00`、vx `$20`，
/// 于是"哪一格中"只剩 `offset = 10*yrow + xdiff` 一个变量。标表见
/// [`probe_p309_fine5_grid`]：`.` 三版皆不中，`S` 只有第二测在才中，`G` 只有撤掉门才中。
///
/// - **门格两支都问不中**：`dy 0, xdiff +3`（正窗支）与 `dy -1, xdiff +3`（负窗支，
///   `xrow = |dy|`、`yrow = 0`）都满足 `10*yrow + xdiff == 3` ⇒ 第二测整条支在每个
///   `step` 上都被跳过，只剩首测，而首测在这套片段字节上从不命中。机器侧这两格的
///   扫掠读数与"板上根本没摆 flier"的空板**逐格相同**（三帧 RNG `$CC5F`/`$F57A`/
///   `$1E95`、墨
///   18/29/42，十四槽＋墨账逐格＋分数＋游标全同；整页只差在它自己那枚精灵占的格子
///   上——那枚冻在原地，每帧把同一批字节重画一遍，因此一笔墨都不进账）。
/// - **同一行的邻格中**：`dy 0, xdiff +1`（`offset == 1`）与 `dy -1, xdiff +1` 不受门
///   管束 ⇒ 第二测照跑 ⇒ 当帧即被链上的弹片问中：一尾、十二发（前 12 覆 12）、游标
///   `$01`→`$0D`、RNG `$8620`、分 4 → 9、那一枚退役。标表里邻格是 `S`（第二测删掉就不
///   中）、门格是 `G`（门撤掉就中）⇒ 那两条牙各自在这一证的两侧翻红。
/// - **门只管第一行的那个偏移**：同一列 `xdiff +3`，只把 `dy` 换成 `+1` ⇒ `offset` 从
///   `3` 变 `13` ⇒ 门不触发，当帧同样中（一尾、十二发、RNG `$8620`、分 4 → 9）。门认
///   的是那个**偏移值**，不是最右那一列，也不是那一枚 flier。
#[test]
fn the_right_edge_of_the_window_skips_the_second_test_only_in_the_first_row() {
    let pose = |frag: &Shrapnel, dy: i16, xdiff: i8| p309_at(frag, 2, 2, 0x00, dy, xdiff, 0x20);

    // ---- 规则级：中不中只差那一格的偏移。 ----
    let (_probe, frag, bits) = p309_fine_board(5);
    for (dy, xdiff, want) in [
        (0i16, 1i8, Some(0)),
        (-1, 1, Some(0)),
        (0, 3, None),
        (-1, 3, None),
        (1, 3, Some(0)),
    ] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = pose(&frag, dy, xdiff);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        assert_eq!(
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            want,
            "dy {dy:+} xdiff {xdiff:+}：offset 由 `10*yrow + xdiff` 定"
        );
    }

    // ---- 机器级：整帧读数，让"等于没摆"是逐字节而不是一个墨数。 ----
    #[derive(Debug, PartialEq, Eq)]
    struct P309QuietFrame {
        rng: u16,
        ink: Vec<(u8, u8)>,
        slots: [Shrapnel; SHRAPNEL_SLOTS],
        score: sabotage_domain::Bcd16,
        cursor: u8,
    }
    let read = |board: &mut SemanticMachine, count: usize, quiet: bool| -> Vec<P309QuietFrame> {
        (0..count)
            .map(|_| {
                let f = p306_frame(board);
                p307_law_one(board, &f, "fine 5 板");
                if quiet {
                    assert_eq!(
                        (f.report.hit_tails, f.report.frag_attempts, f.report.frags,),
                        (0, 0, 0),
                        "门格不该开尾"
                    );
                }
                P309QuietFrame {
                    rng: f.rng,
                    ink: p306_ink(board, &f.page_before, &f.page_after),
                    slots: f.post.shrapnel,
                    score: f.post.score,
                    cursor: f.post.shrapnel_cursor,
                }
            })
            .collect()
    };
    let lean = |rows: &[P309QuietFrame]| -> Vec<(u16, usize)> {
        rows.iter().map(|r| (r.rng, r.ink.len())).collect()
    };

    // ---- 门格：正窗支＝空板，负窗支＝空板。 ----
    let (mut gated, frag, _bits) = p309_fine_board(5);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = pose(&frag, 0, 3);
    p307_write_fliers(&mut gated, &fliers);
    let gate = read(&mut gated, 3, true);
    assert_eq!(
        lean(&gate),
        vec![(0xcc5f, 18), (0xf57a, 29), (0x1e95, 42)],
        "门格三帧的 RNG 与墨数"
    );
    let (mut empty, _frag, _bits) = p309_fine_board(5);
    p307_write_fliers(&mut empty, &[Flier::default(); FLIER_SLOTS]);
    assert_eq!(
        read(&mut empty, 3, true),
        gate,
        "空板的三帧读数与门格逐字节相同——扫掠里那一枚等于没摆"
    );
    let (mut negative, frag, _bits) = p309_fine_board(5);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = pose(&frag, -1, 3);
    p307_write_fliers(&mut negative, &fliers);
    assert_eq!(
        read(&mut negative, 3, true),
        gate,
        "负窗支的 `offset == 3` 同样被门跳过"
    );

    // ---- 邻格：`offset == 1`，正负两支当帧即中。 ----
    for (dy, hit_ink, next_ink) in [(0i16, 34usize, 22usize), (-1, 36, 24)] {
        let (mut m, frag, _bits) = p309_fine_board(5);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = pose(&frag, dy, 1);
        p307_write_fliers(&mut m, &fliers);
        let f1 = p306_frame(&mut m);
        p307_law_one(&m, &f1, &format!("邻格 dy {dy:+}：命中帧"));
        assert_eq!(
            (
                f1.report.hit_tails,
                f1.report.frag_attempts,
                f1.report.frags
            ),
            (1, 12, 12),
            "邻格第一帧就被链上的弹片问中"
        );
        assert_eq!(
            (
                f1.report.frags_ahead,
                f1.report.frags_self,
                f1.report.frags_behind,
                f1.report.frags_overwritten,
            ),
            (12, 0, 0, 12),
            "十二发全在命中槽之前"
        );
        assert_eq!(m.current_score(), 9, "分 4 → 9");
        assert_eq!(f1.post.shrapnel_cursor, 0x0d, "游标 → `$0D`");
        assert_eq!(f1.rng, 0x8620, "命中帧 RNG `$8620`");
        assert_eq!(
            (f1.post.fliers[0].status, f1.post.fliers[0].old_status),
            (0, 2),
            "邻格那一枚退役"
        );
        let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
        assert_eq!(ink.len(), hit_ink, "命中帧墨数（两支的爆片落点差一行）");
        assert_eq!(
            p308_band_ink(&ink),
            p308_band_cells(4, 9),
            "带墨＝个位 4 → 9"
        );
        let f2 = p306_frame(&mut m);
        p307_law_one(&m, &f2, &format!("邻格 dy {dy:+}：次帧"));
        assert_eq!(
            (
                f2.report.hit_tails,
                f2.report.frag_attempts,
                f2.report.frags
            ),
            (0, 0, 0),
            "次帧报告全零"
        );
        assert_eq!(f2.rng, 0xaf3b, "次帧 RNG `$AF3B`");
        assert_eq!(f2.post.shrapnel_cursor, 0x0d, "游标恒 `$0D`");
        let ink2 = p306_ink(&m, &f2.page_before, &f2.page_after);
        assert_eq!(ink2.len(), next_ink, "次帧墨数（链照画）");
        assert!(p308_band_ink(&ink2).is_empty(), "次帧不带墨");
    }

    // ---- 同一列、下一行：`offset == 13`，门不触发。 ----
    let (mut row_two, frag, _bits) = p309_fine_board(5);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = pose(&frag, 1, 3);
    p307_write_fliers(&mut row_two, &fliers);
    let f1 = p306_frame(&mut row_two);
    p307_law_one(&row_two, &f1, "第二行的 +3：命中帧");
    assert_eq!(
        (
            f1.report.hit_tails,
            f1.report.frag_attempts,
            f1.report.frags
        ),
        (1, 12, 12),
        "同一列换成 dy +1 就当帧中——门只管 offset 3"
    );
    assert_eq!(f1.rng, 0x8620, "命中帧 RNG `$8620`");
    assert_eq!(f1.post.shrapnel_cursor, 0x0d, "游标 → `$0D`");
    assert_eq!(row_two.current_score(), 9, "分 4 → 9");
    assert_eq!(
        (f1.post.fliers[0].status, f1.post.fliers[0].old_status),
        (0, 2),
        "那一枚退役"
    );
    let ink = p306_ink(&row_two, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 46, "命中帧墨 46");
    assert_eq!(
        p308_band_ink(&ink),
        p308_band_cells(4, 9),
        "带墨＝个位 4 → 9"
    );
    let f2 = p306_frame(&mut row_two);
    p307_law_one(&row_two, &f2, "第二行的 +3：次帧");
    assert_eq!(f2.rng, 0xaf3b, "次帧 RNG `$AF3B`");
    assert_eq!(
        p306_ink(&row_two, &f2.page_before, &f2.page_after).len(),
        29,
        "次帧墨 29"
    );
}

/// 这一遍把 P308 记下的**空变异 E1/E2**（尾的 spawn 把列／x 偏置改读 `fliers[0]`）
/// 转成板：**两枚异格 flier，各自带自己的字段**。枚 0＝A 案（`dy +1, xdiff 0`、
/// `st $02`、镜像像素 `$00`、vx `$20`）；枚 1＝左移两格（`dy +1, xdiff +2`、
/// `st $04`、镜像像素 `$03`、vx `$04`）。
///
/// - **同一帧两尾**：2 尾／25 次排期／20 发，前 14 后 6，分 4 → 14（BCD `$14`），
///   游标 `$01`→`$03`，RNG `$0F64`。
/// - **第二尾只改八槽，且八槽抄的是枚 1**：与"格里只有 A"的对照比，十四槽里恰好
///   `{0,1,2,3,4,7,10,13}` 八槽不同，其余六槽逐字节相同。那八槽的落列在 3..=5（枚 1
///   的镜像列 3 张开出来的），x 偏置带着 `$04 × 8 = $20`，爆片色 `$07`——把 spawn 的
///   `col_hi`／`x_velocity_bias_raw` 改读 `fliers[0]`（牙 E1／E2）在这里全部翻红。
#[test]
fn two_fliers_in_two_cells_spawn_two_bursts_from_their_own_fields() {
    let (mut m, frag, _bits) = p307_base();
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(&frag, 2, 2, 0x00, 1, 0, 0x20);
    fliers[1] = p309_at(&frag, 4, 4, 0x03, 1, 2, 0x04);
    p307_write_fliers(&mut m, &fliers);
    // 对照：同板、同枚序，只把枚 1 撤掉。
    let (mut solo, frag2, _bits2) = p307_base();
    let mut solo_fliers = [Flier::default(); FLIER_SLOTS];
    solo_fliers[0] = p309_at(&frag2, 2, 2, 0x00, 1, 0, 0x20);
    p307_write_fliers(&mut solo, &solo_fliers);

    let f1 = p306_frame(&mut m);
    p307_law_one(&m, &f1, "异格两枚：同帧两尾");
    assert_eq!(
        (
            f1.report.hit_tails,
            f1.report.frag_attempts,
            f1.report.frags
        ),
        (2, 25, 20),
        "两枚各开一尾，25 次排期占下 20 格"
    );
    assert_eq!(
        (
            f1.report.frags_ahead,
            f1.report.frags_self,
            f1.report.frags_behind,
            f1.report.frags_overwritten,
        ),
        (14, 0, 6, 20),
        "六发落在命中槽之后"
    );
    assert_eq!(m.current_score(), 14, "两笔 ＋5：4 → 14");
    assert_eq!(f1.post.score.lo, 0x14, "BCD `$14`");
    assert_eq!(f1.post.shrapnel_cursor, 0x03, "游标 1 → `$03`");
    assert_eq!(f1.rng, 0x0f64, "两尾的 RNG 终点 `$0F64`");
    assert_eq!(
        (f1.post.fliers[0].status, f1.post.fliers[1].status),
        (0, 0),
        "两枚同帧退役"
    );
    let ink = p306_ink(&m, &f1.page_before, &f1.page_after);
    assert_eq!(ink.len(), 35, "两尾的帧墨 35");
    assert_eq!(
        p308_band_ink(&ink),
        p308_band_cells(4, 14),
        "带＝端点律：个位 4 → 4 相消，只点十位"
    );

    // 第二尾落在那八格，字段全是枚 1 的。
    let s1 = p306_frame(&mut solo);
    p307_law_one(&solo, &s1, "对照：只有 A");
    let second_tail: BTreeMap<usize, (u8, u8, u8, u8, u8, u8)> = (0..SHRAPNEL_SLOTS)
        .map(|slot| {
            let rec = f1.post.shrapnel[slot];
            (
                slot,
                (
                    rec.x_column,
                    rec.x_pixel_x8,
                    rec.x_velocity,
                    rec.y,
                    rec.status,
                    rec.color,
                ),
            )
        })
        .filter(|(slot, _)| f1.post.shrapnel[*slot] != s1.post.shrapnel[*slot])
        .collect();
    assert_eq!(
        second_tail.keys().copied().collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4, 7, 10, 13],
        "第二尾恰好改八槽——环容量两尾共享"
    );
    let expect: BTreeMap<usize, (u8, u8, u8, u8, u8, u8)> = [
        (0, (4, 0x20, 0x27, 17, 0x03, 0x07)),
        (1, (4, 0x28, 0x22, 21, 0x04, 0x07)),
        (2, (3, 0x30, 0x1a, 24, 0x05, 0x07)),
        (3, (4, 0x10, 0x1a, 17, 0x03, 0x07)),
        (4, (5, 0x00, 0x24, 18, 0x06, 0x07)),
        (7, (4, 0x28, 0x23, 21, 0x04, 0x07)),
        (10, (4, 0x37, 0x1f, 18, 0x03, 0x07)),
        (13, (5, 0x28, 0x20, 22, 0x05, 0x07)),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        second_tail, expect,
        "那八槽逐字段＝枚 1 自己的落位与 `$04 × 8` 偏置"
    );
    for slot in [5usize, 6, 8, 9, 11, 12] {
        assert_eq!(
            f1.post.shrapnel[slot], s1.post.shrapnel[slot],
            "槽 {slot} 属于第一尾——枚 1 不扰动它"
        );
    }

    // 次帧：两枚都退役 ⇒ 不再开尾，八槽照常各自飞。
    let f2 = p306_frame(&mut m);
    p307_law_one(&m, &f2, "异格两枚：次帧");
    assert_eq!(
        (
            f2.report.hit_tails,
            f2.report.frag_attempts,
            f2.report.frags
        ),
        (0, 0, 0),
        "次帧报告全零"
    );
    assert_eq!(f2.rng, 0x387f, "次帧 RNG `$387F`");
    assert_eq!(f2.post.shrapnel_cursor, 0x03, "游标恒 `$03`");
    assert_eq!(
        p306_ink(&m, &f2.page_before, &f2.page_after).len(),
        37,
        "次帧墨 37"
    );
}

// ---------------------------------------------------------------------------
// P310：`offset < 0` 的首测跳过支——`xdiff == -1` 那一列上，扫掠只读奇数片段字节。
// ---------------------------------------------------------------------------

/// P310 工装：[`shrapnel_hits_flier`] 的第四枚开关——`skip_negative` 关掉时撤掉首测的
/// `offset >= 0` 跳过，只用于找板。
///
/// `offset` 只可能是 `-1`：`offset = 10 * yrow + xdiff`，`yrow >= 1` 时最小是 9，
/// 所以负的只有 `yrow == 0` 且 `xdiff == -1` 那一列（正窗支的 `dy 0` 与负窗支的 `dy -1..-4`
/// 都算）。撤掉跳过之后步 0 的首测下标是 `-1`——那是窗口之前的内存，95 字节的窗口表达不了，
/// 工装因此把下标夹到窗口首字节（`.max(0)`）。★步 ≥ 1 的首测下标是 `4 * step - 1`
/// （3／7／11／15），本来就落在窗口里（窗口本就是为"越 40 字节往后的读"开到 95 的），
/// 那部分与 ROM 真不跳过时读到的是同一个字节——因此本批**只认步 ≥ 1 的翻面**，
/// [`p310_skipped_first_reads`] 逐格给出归因。
fn p310_sweep_variant(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    skip_negative: bool,
) -> Option<u8> {
    p310_sweep_trace(frag, fliers, bits, windows, skip_negative).map(|(slot, ..)| slot)
}

/// [`p310_sweep_variant`] 的"为什么中"版本：第一次两与非零时的
/// `(槽号, 步, 片段字节, 原始窗口下标)`。
///
/// ★下标按 `offset + 4 * step`（第二测再 `+ 1`）**原样**返回，允许是 `-1`——那是窗口之前的
/// 内存，正是要暴露的东西；访问窗口时仍按下标夹到 0，与 ROM 不跳过时的行为逐字节同形。
/// 归因只认 `step >= 1`（下标 3／7／11／15 落在 95 字节窗口内），见
/// [`p310_skipped_first_reads`]。
fn p310_sweep_trace(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    skip_negative: bool,
) -> Option<(u8, i16, usize, i16)> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let mut frag_byte = xrow as usize * 2;
        let mut step = 0i16;
        loop {
            if !skip_negative || offset >= 0 {
                let raw = offset + 4 * step;
                if bits[frag_byte] & 0x7f & window[raw.max(0) as usize] != 0 {
                    return Some((slot as u8, step, frag_byte, raw));
                }
            }
            frag_byte += 1;
            if offset != 3 {
                let raw = offset + 4 * step + 1;
                if bits[frag_byte] & 0x7f & window[raw.max(0) as usize] != 0 {
                    return Some((slot as u8, step, frag_byte, raw));
                }
            }
            frag_byte += 1;
            let next_offset = offset + 4 * (step + 1);
            if next_offset >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    None
}

/// P310 工装：`offset == -1` 那一列上，ROM 因 `offset >= 0` 而**没做**的那些首测，
/// 逐条抄成 `(片段字节, 窗口下标, 两与是否非零)`。
///
/// 循环与 [`p310_sweep_variant`] 逐步同形（首测用 `frag_byte`、第二测用 `frag_byte + 1`、
/// 步末 `frag_byte += 2`，退出条件 `next_offset >= 40 || frag_byte >= 10`），只保留被跳过
/// 的那一支。★下标 `-1`（步 0）不列——窗口之外的内存不是一条可断言的读数。
fn p310_skipped_first_reads(
    xrow: u8,
    bits: &[u8; 10],
    window: &[u8; sabotage_domain::FLIER_BMP_WINDOW],
) -> Vec<(usize, usize, bool)> {
    let offset = -1i16;
    let mut out = Vec::new();
    let mut frag_byte = usize::from(xrow) * 2;
    let mut step = 0i16;
    loop {
        let index = offset + 4 * step;
        if index >= 0 {
            let hit = bits[frag_byte] & 0x7f & window[index as usize] != 0;
            out.push((frag_byte, index as usize, hit));
        }
        frag_byte += 2;
        let next_offset = offset + 4 * (step + 1);
        if next_offset >= 40 || frag_byte >= 10 {
            break;
        }
        step += 1;
    }
    out
}

/// `p307_base` 的换图形版——同一次真落地，只把槽 0 那条弹片的 set（`status`，必须 ≥ 3
/// 才过 `$5354` 的大弹片门）与 fine（`x_pixel_x8 >> 3`）换成要的档位，门块 lit 像素按新的
/// 片段字节重算。`(3, 0)` 逐字节等于 `p307_base`，`(3, fine)` 逐字节等于 `p309_fine_board`。
fn p310_art_board(set: u8, fine: u8) -> (SemanticMachine, Shrapnel, [u8; 10]) {
    let (mut m, promoted, _bits) = p307_base();
    let frag = Shrapnel {
        status: set,
        x_pixel_x8: fine * 8,
        old_x_pixel_x8: fine * 8,
        ..promoted
    };
    poke_record(&mut m, 0, &frag);
    let bits = shrapnel_bitmap(set, fine);
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("a lit sprite byte");
    let gate_addr = line(&m, frag.y + (lit / 2) as u8) + u16::from(frag.x_column + (lit % 2) as u8);
    m.poke(gate_addr, m.peek(gate_addr) | 0x7f);
    (m, frag, bits)
}

/// P310 探针：`xdiff == -1` 那一列，扫遍 49 张片段图形 × 姿态域 × 七档槽号 × `dy`，
/// 标出**由"负偏移跳过首测"决定成败**的格子，并把归因写清楚：
/// `窗口内`＝撤掉跳过后被首测命中的那个字节确实在 95 字节窗口里（步 ≥ 1，可断言）；
/// `窗口外`＝只有步 0 的 `-1` 匹配（落在窗口之前，不可断言）。
#[test]
#[ignore = "P310 probe: which fragment art makes the negative-offset first-test skip decide it"]
fn probe_p310_negative_offset_flip_scan() {
    let (_probe, frag, _base) = p307_base();
    let mut total_in = 0usize;
    let mut total_out = 0usize;
    for frag_set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(frag_set, fine);
            let mut boardable = String::new();
            let mut in_window = 0usize;
            let mut out_window = 0usize;
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    for dy in -4i16..=9 {
                        let mut fliers = [Flier::default(); FLIER_SLOTS];
                        fliers[0] = p309_at(&frag, status, status, pix, dy, -1, 0x20);
                        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                        let prod =
                            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                        let unskipped = p310_sweep_variant(&frag, &fliers, &bits, &windows, false);
                        if prod.is_some() || unskipped.is_none() {
                            continue;
                        }
                        let xrow = if dy < 0 { (-dy) as u8 } else { 0 };
                        let skipped = p310_skipped_first_reads(xrow, &bits, &windows[0]);
                        let matched: Vec<(usize, usize)> = skipped
                            .iter()
                            .filter(|&&(_, _, hit)| hit)
                            .map(|&(fb, index, _)| (fb, index))
                            .collect();
                        if matched.is_empty() {
                            out_window += 1;
                        } else {
                            in_window += 1;
                            if boardable.len() < 400 {
                                boardable.push_str(&format!(
                                    "    st {status} pix {pix} dy {dy:+}：片段字节/窗口下标 {matched:?}\n"
                                ));
                            }
                        }
                    }
                }
            }
            total_in += in_window;
            total_out += out_window;
            if in_window == 0 && out_window == 0 {
                continue;
            }
            println!(
                "=== set {frag_set} fine {fine} 片段字节 {bits:02x?}：窗口内翻面 {in_window}，只有窗口外 {out_window}"
            );
            print!("{boardable}");
        }
    }
    println!("全表：窗口内可归因的翻面 {total_in} 格，只有窗口外的 {total_out} 格");
}

/// P310 探针：49 张片段图形上的六态标表——`.` 皆不中；`F` 首测就中（撤不撤跳过都中）；
/// `S` 只有第二测在时才中；`G` 只有撤掉右边缘门才中；★`N` **只有撤掉"负偏移跳过首测"才中，
/// 且归因落在窗口内**（`probe_p310_negative_offset_flip_scan` 给逐格的字节/下标）；
/// `X` 撤掉跳过才中但归因只在窗口外（步 0 的下标 `-1`，不可断言）。
///
/// 标表每行是 14 个 `dy`（`-4..=+9`）× 5 个 `xdiff`（`-1..=+3`），`|` 分隔 `dy`。
#[test]
#[ignore = "P310 probe: the six-state clash table over all 49 fragment arts"]
fn probe_p310_negative_grid() {
    let (_probe, frag, _base) = p307_base();
    let mut best: Vec<(u8, u8, usize)> = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            let mut lines = String::new();
            let mut n_cells = 0usize;
            let mut x_cells = 0usize;
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    let mut line = String::new();
                    for dy in -4i16..=9 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let mut fliers = [Flier::default(); FLIER_SLOTS];
                            fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                            let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                            let prod = sabotage_domain::shrapnel_hits_flier(
                                &frag, &fliers, &bits, &windows,
                            );
                            let no_skip =
                                p310_sweep_variant(&frag, &fliers, &bits, &windows, false);
                            let no_gate = p309_sweep_variant(
                                &frag, &fliers, &bits, &windows, true, false, true,
                            );
                            let only_first = p309_sweep_variant(
                                &frag, &fliers, &bits, &windows, true, true, false,
                            );
                            let xrow = if dy < 0 { (-dy) as u8 } else { 0 };
                            let skipped_hit = xdiff == -1
                                && p310_skipped_first_reads(xrow, &bits, &windows[0])
                                    .iter()
                                    .any(|&(_, _, hit)| hit);
                            let mark = match (prod.is_some(), no_skip.is_some(), skipped_hit) {
                                (false, false, _) => '.',
                                (false, true, true) => {
                                    n_cells += 1;
                                    'N'
                                }
                                (false, true, false) => {
                                    x_cells += 1;
                                    'X'
                                }
                                (true, true, _) if no_gate.is_some() && only_first.is_none() => 'S',
                                (true, true, _) => 'F',
                                (true, false, _) => unreachable!("撤跳过只会增加命中"),
                            };
                            let mark = if mark == '.' && no_gate.is_some() {
                                'G'
                            } else {
                                mark
                            };
                            line.push(mark);
                        }
                        line.push('|');
                    }
                    lines.push_str(&format!("  st {status} pix {pix}: {line}\n"));
                }
            }
            best.push((set, fine, n_cells));
            println!(
                "=== set {set} fine {fine} 片段字节 {bits:02x?}：N 格 {n_cells}，X 格 {x_cells}"
            );
            if n_cells > 0 {
                print!("{lines}");
            }
        }
    }
    best.sort_by_key(|&(set, fine, cells)| (std::cmp::Reverse(cells), set, fine));
    println!("按 N 格数排序的前八张图：");
    for (set, fine, cells) in best.iter().take(8) {
        println!("  set {set} fine {fine}：N {cells} 格");
    }
}

/// P310 工装：一格上摆一枚 flier（或不摆）跑若干帧的具名读数——尾七元、分、游标、RNG、
/// 墨账集合，外加那一枚帧后的字段。给 P310 的证人与对照用。
#[derive(Debug, PartialEq, Eq)]
struct P310Frame {
    report: sabotage_domain::ShrapnelTailReport,
    score: sabotage_domain::Bcd16,
    cursor: u8,
    rng: u16,
    ink: Vec<(u8, u8)>,
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
}

/// P310 工装：`(st, pix, dy, xdiff, vx)` 摆在 `(set, fine)` 的图形上跑 `frames` 帧；
/// `cell` 给 `None` 就是同一块板不摆 flier（"等于没摆"的对照板）。
///
/// 每帧都先过 `p307_law_one`（机器 ≡ 域合成），所以探针同时是 parity 检查。
fn p310_frames(
    set: u8,
    fine: u8,
    cell: Option<(u8, u8, i16, i8, u8)>,
    frames: usize,
) -> Vec<P310Frame> {
    let (mut m, frag, _bits) = p310_art_board(set, fine);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    if let Some((st, pix, dy, xdiff, vx)) = cell {
        fliers[0] = p309_at(&frag, st, st, pix, dy, xdiff, vx);
    }
    p307_write_fliers(&mut m, &fliers);
    (0..frames)
        .map(|_| {
            let f = p306_frame(&mut m);
            p307_law_one(&m, &f, &format!("set {set} fine {fine} 板"));
            P310Frame {
                report: f.report,
                score: f.post.score,
                cursor: f.post.shrapnel_cursor,
                rng: f.rng,
                ink: p306_ink(&m, &f.page_before, &f.page_after),
                slots: f.post.shrapnel,
                fliers: f.post.fliers,
            }
        })
        .collect()
}

/// 一帧读数的紧凑一行，探针用。
fn p310_lean(row: &P310Frame) -> String {
    let r = &row.report;
    format!(
        "尾{}/试{}/片{} 前{}自{}后{}覆{}｜分 {} 游标 {:#04x} rng {:#06x} 墨 {:>3}｜枚 0 st {:#04x} (y {}, col {}, pix {:#04x}) vx {:#04x}",
        r.hit_tails,
        r.frag_attempts,
        r.frags,
        r.frags_ahead,
        r.frags_self,
        r.frags_behind,
        r.frags_overwritten,
        row.score.lo,
        row.cursor,
        row.rng,
        row.ink.len(),
        row.fliers[0].status,
        row.fliers[0].old_y,
        row.fliers[0].old_x_column,
        row.fliers[0].old_x_pixel,
        row.fliers[0].x_velocity,
    )
}

/// P310 探针：`xdiff == -1` 那一列在**本线一贯的图形**（set 3、fine 0）上的机器级谱，
/// 外加同列换成 fine 5（奇数字节亮）的对照，以及"同板不摆 flier"的对照板。
#[test]
#[ignore = "P310 probe: the machine's three-frame readouts on the negative-offset column"]
fn probe_p310_machine_column() {
    let cells: [(u8, u8, u8, u8, i16, i8); 7] = [
        (3, 0, 2, 6, 0, -1),
        (3, 0, 2, 6, 1, -1),
        (3, 0, 2, 6, 3, -1),
        (3, 0, 2, 1, 0, -1),
        (3, 0, 2, 1, 1, -1),
        (3, 0, 2, 1, 0, 0),
        (3, 0, 2, 1, -2, 0),
    ];
    for (set, fine, st, pix, dy, xdiff) in cells {
        println!("---- set {set} fine {fine} st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}");
        let rows = p310_frames(set, fine, Some((st, pix, dy, xdiff, 0x20)), 3);
        for (frame, row) in rows.iter().enumerate() {
            println!("  摆枚 帧 {frame}: {}", p310_lean(row));
        }
        let quiet = p310_frames(set, fine, None, 3);
        for (frame, row) in quiet.iter().enumerate() {
            println!("  空板 帧 {frame}: {}", p310_lean(row));
        }
        println!(
            "  与空板：逐帧 slots {} fliers {} 墨 {}",
            if rows.iter().zip(&quiet).all(|(a, b)| a.slots == b.slots) {
                "同"
            } else {
                "DIFF"
            },
            if rows.iter().zip(&quiet).all(|(a, b)| a.fliers == b.fliers) {
                "同"
            } else {
                "DIFF"
            },
            if rows.iter().zip(&quiet).all(|(a, b)| a.ink == b.ink) {
                "同"
            } else {
                "DIFF"
            },
        );
    }
}

/// P310 探针：`xdiff == -1` 那一列在 fine 0 与 fine 5 两张图上的逐姿态状态。
///
/// `.` 两版皆不中；`S` **生产就中**（`dy <= 0` 时这一列 `offset == -1`，生产能中的只可能是
/// 第二测；`dy >= +1` 起首测开门，中读来自首测）；`N` 只有撤掉负偏移跳过才中，且★归因落在
/// 窗口内（步 ≥ 1）；`X` 只有撤掉跳过才中，但唯一会中的那次读在**窗口之外**（步 0 的下标
/// `-1`，是工装把它夹到 0 才撞上的 ⇒ 不是一条可断言的读数）。
#[test]
#[ignore = "P310 probe: which poses answer at xdiff -1 on fine 0 versus fine 5"]
fn probe_p310_fine5_column() {
    let (_probe, frag, _base) = p307_base();
    println!(
        "片段字节 fine 0 = {:02x?}（奇数字节掩码后 {:?}）",
        shrapnel_bitmap(3, 0),
        shrapnel_bitmap(3, 0)
            .iter()
            .skip(1)
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect::<Vec<_>>()
    );
    println!(
        "片段字节 fine 5 = {:02x?}（奇数字节掩码后 {:?}）",
        shrapnel_bitmap(3, 5),
        shrapnel_bitmap(3, 5)
            .iter()
            .skip(1)
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect::<Vec<_>>()
    );
    println!(
        "偶数字节 fine 0 掩码后 {:?}；fine 5 {:?}",
        shrapnel_bitmap(3, 0)
            .iter()
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect::<Vec<_>>(),
        shrapnel_bitmap(3, 5)
            .iter()
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect::<Vec<_>>()
    );
    for fine in [0u8, 5] {
        let bits = shrapnel_bitmap(3, fine);
        println!("=== set 3 fine {fine} 的 `xdiff -1` 列（`dy -4..=+3`）");
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                let mut line = String::new();
                for dy in -4i16..=3 {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, -1, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let prod =
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                    let no_skip = p310_sweep_variant(&frag, &fliers, &bits, &windows, false);
                    let xrow = if dy < 0 { (-dy) as u8 } else { 0 };
                    let skipped = p310_skipped_first_reads(xrow, &bits, &windows[0]);
                    let in_win = skipped.iter().any(|&(_, _, hit)| hit);
                    let out_win = bits[usize::from(xrow) * 2] & 0x7f & windows[0][0] != 0;
                    let mark = match (prod.is_some(), no_skip.is_some(), in_win) {
                        (true, true, _) => 'S',
                        (false, true, true) => 'N',
                        (false, true, false) => {
                            if out_win {
                                'X'
                            } else {
                                unreachable!("撤跳过翻面却两条都不中")
                            }
                        }
                        (false, false, _) => '.',
                        (true, false, _) => unreachable!("撤跳过只会增加命中"),
                    };
                    line.push(mark);
                }
                println!("  st {status} pix {pix}: {line}");
            }
        }
    }
}

/// P310 探针：同一格（`xdiff -1`）换片段图形——fine 0（奇数字节全 `$80` ⇒ 只有首测能答话，
/// 首测被跳过 ⇒ 整列哑火）对 fine 5（偶数字节全 `$80` ⇒ 只有第二测能答话 ⇒ 跳过无所事事）。
#[test]
#[ignore = "P310 probe: the same cell on fine 0 versus fine 5, machine side"]
fn probe_p310_art_ab() {
    let cells: [(u8, u8, u8, i16); 8] = [
        (0, 4, 0, 0),
        (0, 4, 0, -1),
        (0, 4, 0, -2),
        (0, 4, 0, 1),
        (5, 4, 0, -1),
        (5, 4, 0, -2),
        (5, 4, 0, 0),
        (5, 4, 0, 1),
    ];
    for (fine, st, pix, dy) in cells {
        let set = 3u8;
        println!("---- set {set} fine {fine} st {st} pix {pix} dy {dy:+} xdiff -1");
        let rows = p310_frames(set, fine, Some((st, pix, dy, -1, 0x20)), 3);
        for (frame, row) in rows.iter().enumerate() {
            println!("  摆枚 帧 {frame}: {}", p310_lean(row));
        }
        let quiet = p310_frames(set, fine, None, 3);
        println!(
            "  空板三帧：{} / {} / {}",
            p310_lean(&quiet[0]),
            p310_lean(&quiet[1]),
            p310_lean(&quiet[2])
        );
        println!(
            "  与空板：slots {} 墨 {}",
            if rows.iter().zip(&quiet).all(|(a, b)| a.slots == b.slots) {
                "同"
            } else {
                "DIFF"
            },
            if rows.iter().zip(&quiet).all(|(a, b)| a.ink == b.ink) {
                "同"
            } else {
                "DIFF"
            },
        );
    }
}

/// P310 探针工装：牙 **N6** 的克隆——首测的片段字节起点从 `xrow * 2` 挪到 `0`
/// （负窗支里"弹片往下数第 `xrow` 行"这一步被抹掉），其余与 [`p310_sweep_variant`] 逐字节同形。
fn p310_frag_start_shift(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
) -> Option<u8> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let _ = xrow;
        let mut frag_byte = 0usize;
        let mut step = 0i16;
        loop {
            if offset >= 0 {
                let index = (offset + 4 * step) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            if offset != 3 {
                let index = (offset + 4 * step + 1) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            if offset + 4 * (step + 1) >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    None
}

/// P310 探针：牙 N6（片段字节起点 `xrow * 2` → `0`）在 P310＋P309 七枚证人是**空变异**
/// （`/tmp/p310_fangs.log` 照登）——这里扫遍 49 张片段图形 × 姿态域 × `dy -4..=+9` ×
/// `xdiff -1..=+3`，数出这条挪位在**哪些格上真有可观察后果**，给下一批当造板配方。
#[test]
#[ignore = "P310 probe: which cells notice that the fragment byte starts at xrow * 2"]
fn probe_p310_frag_start_shift() {
    let (_probe, frag, _base) = p307_base();
    let mut flips = 0usize;
    let mut listed = 0usize;
    let mut per_art: Vec<(u8, u8, usize)> = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            let mut hits = 0usize;
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    for dy in -4i16..=9 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let mut fliers = [Flier::default(); FLIER_SLOTS];
                            fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                            let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                            let prod = sabotage_domain::shrapnel_hits_flier(
                                &frag, &fliers, &bits, &windows,
                            );
                            let shifted = p310_frag_start_shift(&frag, &fliers, &bits, &windows);
                            if prod == shifted {
                                continue;
                            }
                            hits += 1;
                            flips += 1;
                            if listed < 40 {
                                listed += 1;
                                println!(
                                    "  set {set} fine {fine}：st {status} pix {pix} dy {dy:+} \
                                     xdiff {xdiff:+} 片段字节 {bits:02x?} 生产 {prod:?} → 挪位 {shifted:?}"
                                );
                            }
                        }
                    }
                }
            }
            per_art.push((set, fine, hits));
        }
    }
    per_art.sort_by_key(|&(set, fine, hits)| (std::cmp::Reverse(hits), set, fine));
    println!("全表：把片段字节起点挪到 0 之后翻面的格 {flips} 个");
    for (set, fine, hits) in per_art.iter().filter(|&&(_, _, h)| h > 0).take(12) {
        println!("  set {set} fine {fine}：{hits} 格");
    }
}

/// P310 证人一：本线一贯的那张片段图形（set 3、fine 0）上，弹片**右边一列**（`xdiff == -1`）
/// 的 flier 一句都不答——只要行距不把 `offset` 推出负数；而它自己的精灵里明明有一次读会中。
#[test]
fn the_column_right_of_the_fragment_answers_nothing_while_the_row_keeps_the_offset_negative() {
    // ---- 片段字节的奇偶律：首测评片段的偶数字节，第二测评奇数字节（`frag_byte` 每测 +1）。 ----
    let even_of = |fine: u8| -> Vec<u8> {
        shrapnel_bitmap(3, fine)
            .iter()
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect()
    };
    let odd_of = |fine: u8| -> Vec<u8> {
        shrapnel_bitmap(3, fine)
            .iter()
            .skip(1)
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect()
    };
    assert_eq!(
        even_of(0),
        vec![0x00, 0x08, 0x3c, 0x18, 0x00],
        "fine 0 的偶数片段字节（首测读的那一半）掩码后仍亮着三格"
    );
    assert_eq!(
        odd_of(0),
        vec![0x00; 5],
        "fine 0 的奇数片段字节（第二测读的那一半）全是 `$80` ⇒ 被 `$7f` 掩空 ⇒ 这张图上只有首测能答话"
    );

    let (_probe, frag, bits) = p310_art_board(3, 0);
    let ask = |status: u8, pix: u8, dy: i16, xdiff: i8| {
        let fliers = p307_only(p309_at(&frag, status, status, pix, dy, xdiff, 0x20));
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        (
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            fliers,
            windows,
        )
    };

    // ---- 十四枚合法姿态 × 五行负偏移：`xdiff -1` 整列句句沉默；行距抬到 `dy +1` 就句句答话。 ----
    for status in [2u8, 4] {
        for pix in 0u8..=6 {
            for dy in [0i16, -1, -2, -3, -4] {
                let (hit, ..) = ask(status, pix, dy, -1);
                assert_eq!(
                    hit, None,
                    "st {status} pix {pix} dy {dy:+} xdiff -1：offset 是负的 ⇒ 首测整条支不跑，\
                     而这张图的奇数字节全 `$80` ⇒ 第二测也答不出"
                );
            }
            let (hit, ..) = ask(status, pix, 1, -1);
            assert_eq!(
                hit,
                Some(0),
                "st {status} pix {pix} dy +1 xdiff -1：同一列，`offset = 10*1 + (-1) = 9` 非负 ⇒ 首测开门"
            );
        }
    }

    // ---- 逐字节归因：被跳过的那几次首测里，唯一会中的那次总是步 1 的 `4*1 - 1 == 3`。 ----
    for (dy, frag_byte) in [(0i16, 2usize), (-1, 4), (-2, 6)] {
        for pix in [4u8, 6] {
            let xrow = (-dy) as u8;
            let (_, _, windows) = ask(2, pix, dy, -1);
            let skipped = p310_skipped_first_reads(xrow, &bits, &windows[0]);
            assert_eq!(
                skipped.len(),
                4usize.saturating_sub(usize::from(xrow)),
                "dy {dy:+}：这一列本该做 {} 次首测，ROM 一次都没做",
                skipped.len()
            );
            let matched: Vec<(usize, usize)> = skipped
                .iter()
                .filter(|&&(_, _, hit)| hit)
                .map(|&(fb, index, _)| (fb, index))
                .collect();
            assert_eq!(
                matched,
                vec![(frag_byte, 3)],
                "st 2 pix {pix} dy {dy:+}：漏掉的首测里唯一会中的那次＝片段字节 {frag_byte} × 窗口下标 3\
                 （精灵首行最右那字节）"
            );
            assert!(
                !skipped
                    .iter()
                    .any(|&(fb, index, _)| index == 0 && fb == usize::from(xrow) * 2),
                "步 0 的下标是 `-1`，落在 95 字节窗口之前，本证人因此不把它算作读数"
            );
        }
    }

    // ---- 机器级：那一枚等于没摆——三帧的 RNG、墨账、十四槽、分、游标全同。 ----
    let posed = p310_frames(3, 0, Some((2, 6, 0, -1, 0x20)), 3);
    let empty = p310_frames(3, 0, None, 3);
    for (frame, (hit, quiet)) in posed.iter().zip(&empty).enumerate() {
        assert_eq!(
            (
                hit.report.hit_tails,
                hit.report.frag_attempts,
                hit.report.frags
            ),
            (0, 0, 0),
            "帧 {frame}：那一列上的 flier 开不了尾"
        );
        assert_eq!(
            hit.rng, quiet.rng,
            "帧 {frame}：RNG 与不摆 flier 的同一块板相同"
        );
        assert_eq!(hit.ink, quiet.ink, "帧 {frame}：墨账与空板逐字节相同");
        assert_eq!(hit.slots, quiet.slots, "帧 {frame}：十四槽逐字节相同");
        assert_eq!(hit.score, quiet.score, "帧 {frame}：分恒");
        assert_eq!(hit.cursor, quiet.cursor, "帧 {frame}：游标恒");
    }
    assert_eq!(
        posed.iter().map(|r| r.rng).collect::<Vec<_>>(),
        vec![0xcc5f, 0xf57a, 0x1e95],
        "三帧 RNG `$CC5F`/`$F57A`/`$1E95`——与板上根本没摆 flier 完全同一条链"
    );
    assert_eq!(
        posed.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
        vec![20, 36, 43],
        "三帧墨数 20／36／43（全是链自己的墨）"
    );
    let alive = &posed[0].fliers[0];
    assert_eq!(
        (
            alive.status,
            alive.old_status,
            alive.old_y,
            alive.old_x_column,
            alive.old_x_pixel
        ),
        (2, 2, 18, 6, 6),
        "那一枚原样活着：镜像 (行 18、列 6、槽 6)——比弹片低 0 行、右一列"
    );
}

/// P310 证人二：跳过认的是那个**偏移值**，不是那一列，也不是那一枚——
/// `offset = 10 * yrow + xdiff` 恰好为 0 时首测照开（`dy >= 0xfc` 的负窗支与 `0..=9` 的正窗支
/// 共用这条门），差一格到 `-1` 就整条支不跑。
///
/// ★归因分两头钉：**槽 1** 的沉默不由这条门决定——它唯一会中的那次首测落在步 0 的下标 `-1`
/// （95 字节窗口之前，不是可断言的读数），撤掉跳过这格照样不中；真正由那条 `BMI` 单独决定的是
/// **pix 6** 的三格（`dy 0/−1/−2`）：只撤跳过就翻面，且命中的那次读在窗口内（步 1、下标 3）。
#[test]
fn the_first_test_opens_at_offset_zero_on_both_sides_of_the_row_test() {
    let (_probe, frag, bits) = p310_art_board(3, 0);
    let ask = |pix: u8, dy: i16, xdiff: i8| {
        let fliers = p307_only(p309_at(&frag, 2, 2, pix, dy, xdiff, 0x20));
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        (
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            p310_sweep_trace(&frag, &fliers, &bits, &windows, false),
            p309_sweep_variant(&frag, &fliers, &bits, &windows, true, true, false),
            windows,
        )
    };
    //        dy     xdiff  期望     offset
    let table = [
        (0i16, -1i8, None, "正窗支 dy 0 ⇒ -1"),
        (-1, -1, None, "负窗支 dy -1 ⇒ -1"),
        (-4, -1, None, "负窗支最远一行 dy -4 ⇒ 还是 -1"),
        (0, 0, Some(0), "正窗支 dy 0 xdiff 0 ⇒ 0 ⇒ 门开"),
        (-2, 0, Some(0), "负窗支 dy -2 xdiff 0 ⇒ 0 ⇒ 同一条门"),
        (1, -1, Some(0), "dy +1 xdiff -1 ⇒ 9 ⇒ 门开"),
        (
            2,
            -1,
            None,
            "dy +2 xdiff -1 ⇒ 19：门开了也还要窗口字节对得上（pix 1 在这一格没有）",
        ),
    ];
    for (dy, xdiff, want, why) in table {
        let (prod, unskipped, first_only, _windows) = ask(1, dy, xdiff);
        assert_eq!(prod, want, "dy {dy:+} xdiff {xdiff:+}：{why}");
        if want.is_some() {
            assert_eq!(
                first_only, want,
                "dy {dy:+} xdiff {xdiff:+}：关掉第二测照样中 ⇒ 决定这一格的是**首测**"
            );
        } else {
            // 槽 1 的精灵首行最右字节只可能撞在**步 0** 的首测上，而那次的下标是
            // `offset + 4 * 0 == -1`——在 95 字节窗口之前，不是一条可断言的读数；步 >= 1 的
            // 下标 3／7／11／15 对这一枚句句落空 ⇒ **撤掉跳过这格也不翻面**。
            // ⇒ 槽 1 的沉默不能记在那条 `BMI` 账上；它单独决定的格在下面换 pix 6 钉。
            assert_eq!(
                unskipped, None,
                "dy {dy:+} xdiff {xdiff:+}：槽 1 在这一列撤掉负偏移跳过也一句不答"
            );
        }
    }

    // ---- ★那条 `BMI` 单独决定的格：同一列换 pix 6（精灵首行最右那字节亮在步 1 的首测上）。 ----
    // 生产例程句句 `None`；只撤掉 `offset >= 0` 就句句中，且命中的那次读**确实在窗口里**。
    for (dy, frag_byte) in [(0i16, 2usize), (-1, 4), (-2, 6)] {
        let (prod, unskipped, _first_only, windows) = ask(6, dy, -1);
        assert_eq!(prod, None, "pix 6 dy {dy:+} xdiff -1：ROM 现状一句不答");
        assert_eq!(
            unskipped,
            Some((0, 1, frag_byte, 3)),
            "pix 6 dy {dy:+} xdiff -1：只撤掉负偏移跳过就翻面，而那次读数是槽 0 的**步 1 首测** \
             × 片段字节 {frag_byte} × **窗口下标 3**（精灵首行最右那字节）——\
             步号与下标都在窗口内，不是步 0 那个越界的 `-1`"
        );
        let xrow = if dy < 0 { (-dy) as u8 } else { 0 };
        let matched: Vec<(usize, usize)> = p310_skipped_first_reads(xrow, &bits, &windows[0])
            .iter()
            .filter(|&&(_, _, hit)| hit)
            .map(|&(fb, index, _)| (fb, index))
            .collect();
        assert_eq!(
            matched,
            vec![(frag_byte, 3)],
            "pix 6 dy {dy:+} xdiff -1：被跳过的那几次首测里会中的只有这一次"
        );
    }

    // ---- 机器级：同一枚姿态 (st 2、槽 1) 只挪一格一行。 ----
    let quiet = p310_frames(3, 0, None, 3);
    let silent = p310_frames(3, 0, Some((2, 1, 0, -1, 0x20)), 3);
    assert_eq!(
        silent.iter().map(|r| r.rng).collect::<Vec<_>>(),
        vec![0xcc5f, 0xf57a, 0x1e95],
        "`offset -1`：三帧 RNG 与空板同"
    );
    for (frame, (hit, empty)) in silent.iter().zip(&quiet).enumerate() {
        assert_eq!(
            (
                hit.report.hit_tails,
                hit.report.frag_attempts,
                hit.report.frags
            ),
            (0, 0, 0),
            "帧 {frame}：`offset -1` 零尾"
        );
        assert_eq!(hit.ink, empty.ink, "帧 {frame}：墨账与空板逐字节相同");
        assert_eq!(hit.slots, empty.slots, "帧 {frame}：十四槽逐字节相同");
    }

    // `(行距, 列距, 三帧墨数, 帧后镜像)`——正窗支的 `offset 0`、负窗支的 `offset 0`、以及 `offset 9`。
    for (dy, xdiff, ink, mirror) in [
        (0i16, 0i8, [36usize, 28, 33], (18u8, 5u8)),
        (-2, 0, [38, 30, 35], (20, 5)),
        (1, -1, [42, 38, 35], (17, 6)),
    ] {
        let rows = p310_frames(3, 0, Some((2, 1, dy, xdiff, 0x20)), 3);
        let f0 = &rows[0];
        assert_eq!(
            (
                f0.report.hit_tails,
                f0.report.frag_attempts,
                f0.report.frags,
                f0.report.frags_ahead,
                f0.report.frags_self,
                f0.report.frags_behind,
                f0.report.frags_overwritten,
            ),
            (1, 12, 12, 12, 0, 0, 12),
            "dy {dy:+} xdiff {xdiff:+}：首测开门的那一帧一尾十二发全 ahead"
        );
        assert_eq!(
            u16::from(f0.score.lo),
            9,
            "dy {dy:+}：那笔 +5 到账（4 → 9）"
        );
        assert_eq!(f0.score.hi, 0, "dy {dy:+}：分的十位仍零");
        assert_eq!(f0.cursor, 0x0d, "dy {dy:+} xdiff {xdiff:+}：游标走到 `$0D`");
        assert_eq!(
            rows.iter().map(|r| r.rng).collect::<Vec<_>>(),
            vec![0x8620, 0xaf3b, 0xd856],
            "dy {dy:+} xdiff {xdiff:+}：三帧 RNG `$8620`/`$AF3B`/`$D856`"
        );
        assert_eq!(
            rows.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
            ink.to_vec(),
            "dy {dy:+} xdiff {xdiff:+}：三帧墨数"
        );
        let retired = &f0.fliers[0];
        assert_eq!(
            (retired.status, retired.old_y, retired.old_x_column),
            (0, mirror.0, mirror.1),
            "dy {dy:+} xdiff {xdiff:+}：那一枚退役在 (行 {}, 列 {})——正是它自己的镜像格",
            mirror.0,
            mirror.1
        );
    }
}

/// P310 证人三：**漏掉那次读要不要紧，是弹片自己的片段字节决定的**。
/// 同一枚姿态同一格（`st 4`、槽 0、`xdiff -1`）：fine 0 上奇数字节全 `$80` ⇒ 第二测是哑的 ⇒
/// 首测被跳过＝整列哑火（`dy <= 0` 三帧等于没摆）；fine 5 上偶数字节全 `$80` ⇒ 能答话的本来就
/// 只有第二测 ⇒ 同一条跳过无所事事，`dy -2/-1/0/+1` 四行当帧全中。
#[test]
fn whether_the_skipped_first_test_is_missed_is_the_fragments_own_choice() {
    let masked = |fine: u8, odd: bool| -> Vec<u8> {
        shrapnel_bitmap(3, fine)
            .iter()
            .skip(usize::from(odd))
            .step_by(2)
            .map(|b| b & 0x7f)
            .collect()
    };
    assert_eq!(
        (masked(0, false), masked(0, true)),
        (vec![0x00, 0x08, 0x3c, 0x18, 0x00], vec![0x00; 5]),
        "fine 0：偶数字节亮、奇数字节全 `$80` ⇒ 只有首测能答话"
    );
    assert_eq!(
        (masked(5, false), masked(5, true)),
        (vec![0x00; 5], vec![0x00, 0x02, 0x0f, 0x06, 0x00]),
        "fine 5：偶数字节全 `$80`、奇数字节亮 ⇒ 只有第二测能答话"
    );

    // 规则级：同一格 (st 4、槽 0、dy -1) 换图形 ⇒ 换答案。
    for fine in [0u8, 5] {
        let (_probe, frag, bits) = p310_art_board(3, fine);
        let fliers = p307_only(p309_at(&frag, 4, 4, 0, -1, -1, 0x20));
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        assert_eq!(
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows).is_some(),
            fine == 5,
            "dy -1 xdiff -1 在 fine {fine} 上"
        );
    }

    // 机器级 · fine 0：`dy 0/-1/-2` 三行全部等于没摆。
    let empty0 = p310_frames(3, 0, None, 3);
    for dy in [0i16, -1, -2] {
        let rows = p310_frames(3, 0, Some((4, 0, dy, -1, 0x20)), 3);
        for (frame, (hit, quiet)) in rows.iter().zip(&empty0).enumerate() {
            assert_eq!(
                (
                    hit.report.hit_tails,
                    hit.report.frag_attempts,
                    hit.report.frags
                ),
                (0, 0, 0),
                "fine 0 dy {dy:+} 帧 {frame}：零尾"
            );
            assert_eq!(
                hit.ink, quiet.ink,
                "fine 0 dy {dy:+} 帧 {frame}：墨账 ≡ 空板"
            );
            assert_eq!(
                hit.slots, quiet.slots,
                "fine 0 dy {dy:+} 帧 {frame}：十四槽 ≡ 空板"
            );
        }
    }
    // 同一块板把行距抬到 `dy +1`（`offset 9`）⇒ 当帧即中。
    let woke = p310_frames(3, 0, Some((4, 0, 1, -1, 0x20)), 3);
    assert_eq!(
        (
            woke[0].report.hit_tails,
            woke[0].report.frags,
            u16::from(woke[0].score.lo),
            woke[0].cursor,
            woke[0].rng,
            woke[0].ink.len(),
        ),
        (1, 12, 9, 0x0d, 0x8620, 41),
        "fine 0 dy +1：门开了就当帧中（墨 41，次帧 32，三帧 32）"
    );
    assert_eq!(
        woke.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
        vec![41, 32, 32],
        "fine 0 dy +1：三帧墨数"
    );
    assert_eq!(
        (woke[0].fliers[0].status, woke[0].fliers[0].old_y),
        (0, 17),
        "fine 0 dy +1：那一枚退役在自己的镜像行 17"
    );

    // 机器级 · fine 5：同一个姿态同一列，四行当帧全中，墨账各不相同。
    let empty5 = p310_frames(3, 5, None, 3);
    assert_eq!(
        empty5.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
        vec![18, 29, 42],
        "fine 5 的空板三帧墨数（P309 的同一张表）"
    );
    for (dy, ink) in [
        (-2i16, [43usize, 29, 32]),
        (-1, [42, 29, 34]),
        (0, [41, 28, 32]),
        (1, [41, 27, 32]),
    ] {
        let rows = p310_frames(3, 5, Some((4, 0, dy, -1, 0x20)), 3);
        assert_eq!(
            (
                rows[0].report.hit_tails,
                rows[0].report.frag_attempts,
                rows[0].report.frags,
                rows[0].report.frags_overwritten,
            ),
            (1, 12, 12, 12),
            "fine 5 dy {dy:+}：第二测当帧就答话"
        );
        assert_eq!(u16::from(rows[0].score.lo), 9, "fine 5 dy {dy:+}：+5 到账");
        assert_eq!(
            rows.iter().map(|r| r.rng).collect::<Vec<_>>(),
            vec![0x8620, 0xaf3b, 0xd856],
            "fine 5 dy {dy:+}：三帧 RNG"
        );
        assert_eq!(
            rows.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
            ink.to_vec(),
            "fine 5 dy {dy:+}：三帧墨数"
        );
        assert_eq!(
            rows[0].fliers[0].status, 0,
            "fine 5 dy {dy:+}：那一枚当帧退役"
        );
        assert_ne!(
            rows[0].ink, empty5[0].ink,
            "fine 5 dy {dy:+}：这一帧的墨与空板不同——同格同枚在 fine 0 上等于没摆"
        );
    }
}

// ---------------------------------------------------------------------------
// P311：首测的片段字节起点 `xrow * 2`——行距决定读片段图形的哪一列（P310 牙 `N6` 转正）。
// ---------------------------------------------------------------------------

/// P311 工装：把 P310 牙 `N6` 那条挪位做成**可调开关**的归因扫描。
///
/// 与 [`p310_sweep_trace`] 逐行同形，只有一处不同：`start_at_zero` 为真时片段字节从 `0`
/// 起走，而不是从 `xrow * 2` 起走。★窗口那一侧的下标一位没动——挪的只是片段那一侧，
/// 所以两版的 `(槽, 步, 下标)` 相同，只差 `片段字节` 那一个数（差值恒 `2 * xrow`）。
/// 负偏移跳过（`offset >= 0`）两版都留着：本批只问起点，不问 [`p310_sweep_trace`] 那条门。
/// P311 工装：一次首测的完整读数 `(槽, 步, 片段字节, 窗口下标)`。
type P311Read = (u8, i16, usize, i16);
/// P311 工装：表行 `(dy, 生产答话的那一次读（步／片段字节／窗口下标）)`。
type P311Row = (i16, Option<(i16, usize, i16)>);

fn p311_sweep_trace(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    start_at_zero: bool,
) -> Option<P311Read> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let mut frag_byte = if start_at_zero {
            0usize
        } else {
            usize::from(xrow) * 2
        };
        let mut step = 0i16;
        loop {
            if offset >= 0 {
                let raw = offset + 4 * step;
                if bits[frag_byte] & 0x7f & window[raw.max(0) as usize] != 0 {
                    return Some((slot as u8, step, frag_byte, raw));
                }
            }
            frag_byte += 1;
            if offset != 3 {
                let raw = offset + 4 * step + 1;
                if bits[frag_byte] & 0x7f & window[raw.max(0) as usize] != 0 {
                    return Some((slot as u8, step, frag_byte, raw));
                }
            }
            frag_byte += 1;
            let next_offset = offset + 4 * (step + 1);
            if next_offset >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    None
}

/// P311 工装：同一格上"生产"与"起点抹平成 `0`"两版结论折成一个标。
///
/// `.` 两版皆不中；`P` **只有生产中**（生产读到更靠后的亮字节，抹平之后那一格读的是空字节）；
/// `S` 只有起点抹平版中（生产已经走进片段图形的空列，抹平之后撞上前面的亮字节）；
/// `B` 两版都中（那一格对这条挪位无所谓）。★`P` 与 `S` 是仅有的两种"有后果"，
/// 一条律若只数 `P` 会漏掉一半。
fn p311_mark(prod: Option<u8>, shifted: Option<u8>) -> char {
    match (prod.is_some(), shifted.is_some()) {
        (false, false) => '.',
        (true, false) => 'P',
        (false, true) => 'S',
        (true, true) => 'B',
    }
}

/// P311 探针：片段字节**阶梯**——首测沿步走的字节序列是 `2 * (xrow + step)`，
/// 行距 `xrow` 只是把整条阶梯往前推 `2 * xrow`。这里把本线一贯图形（set 3、fine 0）
/// 上每一档 `xrow` 依次读到的片段字节连同掩码后的值一起打出来。
#[test]
#[ignore = "P311 probe: which fragment bytes the first test walks through, per xrow"]
fn probe_p311_fragment_byte_ladder() {
    for (set, fine) in [(3u8, 0u8), (3, 5), (4, 2)] {
        let bits = shrapnel_bitmap(set, fine);
        println!("片段字节 set {set} fine {fine} = {bits:02x?}");
        for xrow in 0u8..=4 {
            let mut reads: Vec<(usize, u8)> = Vec::new();
            let mut frag_byte = usize::from(xrow) * 2;
            let mut step = 0i16;
            loop {
                reads.push((frag_byte, bits[frag_byte] & 0x7f));
                frag_byte += 2;
                if 4 * (step + 1) >= 40 || frag_byte >= 10 {
                    break;
                }
                step += 1;
            }
            let lit = reads.iter().filter(|&&(_, m)| m != 0).count();
            println!(
                "  xrow {xrow}（起点 {}）：依次读 {reads:02x?}｜亮的 {lit} 个{}",
                usize::from(xrow) * 2,
                if lit == 0 {
                    "  ★整条阶梯全空 ⇒ 这一行首测句句不答"
                } else {
                    ""
                }
            );
            let flat: Vec<(usize, u8)> = {
                let mut v = Vec::new();
                let mut fb = 0usize;
                let mut st = 0i16;
                loop {
                    v.push((fb, bits[fb] & 0x7f));
                    fb += 2;
                    if 4 * (st + 1) >= 40 || fb >= 10 {
                        break;
                    }
                    st += 1;
                }
                v
            };
            println!(
                "    抹平之后（起点 0）：依次读 {flat:02x?}｜亮的 {} 个",
                flat.iter().filter(|&&(_, m)| m != 0).count()
            );
        }
    }
}

/// P311 探针：本线一贯的那块板（set 3、fine 0）上，**起点挪位**在哪些格上有可观察后果。
///
/// 五个 `dy`（`-4`…`0` ⇒ `xrow` 4…0）各出一张 14 枚姿态 × `xdiff -1..=+3` 的标表，
/// 标见 [`p311_mark`]；每表尾行给出该 `dy` 上 `P`/`S`/`B` 的格数。
#[test]
#[ignore = "P311 probe: which cells on the usual board notice the xrow * 2 fragment start"]
fn probe_p311_frag_start_grid() {
    let (_probe, frag, bits) = p307_base();
    println!(
        "片段字节 set 3 fine 0 = {bits:02x?}（偶数下标掩码后 {:?}）",
        bits.iter().step_by(2).map(|b| b & 0x7f).collect::<Vec<_>>()
    );
    for dy in [-4i16, -3, -2, -1, 0] {
        let xrow = if dy < 0 { (-dy) as u8 } else { 0 };
        println!(
            "  dy {dy:+}（xrow {xrow} ⇒ 首测从片段字节 {} 起走）",
            usize::from(xrow) * 2
        );
        let (mut p, mut s, mut b) = (0usize, 0usize, 0usize);
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                let mut row = format!("    st {status} pix {pix}: ");
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let prod =
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                    let shifted = p311_sweep_trace(&frag, &fliers, &bits, &windows, true)
                        .map(|(slot, ..)| slot);
                    let mark = p311_mark(prod, shifted);
                    row.push(mark);
                    match mark {
                        'P' => p += 1,
                        'S' => s += 1,
                        'B' => b += 1,
                        _ => {}
                    }
                }
                println!("{row}");
            }
        }
        println!("    dy {dy:+}：P {p} 格／S {s} 格／B {b} 格");
    }
}

/// P311 探针：片段图形的**最后一列**（字节 8 与 9）是不是在 49 张图上恒空。
///
/// 首测与第二测读的是同一行的偶／奇两个字节，所以"最后一列恒空"＝"`xrow == 4`
/// （`dy == -4`）那一行在任何图形上都句句不答"——阶梯律的天花板。
#[test]
#[ignore = "P311 probe: are the last two fragment bytes empty on every shrapnel bitmap"]
fn probe_p311_fragment_edge_columns() {
    let mut edge_empty = 0usize;
    let mut first_empty = 0usize;
    let mut odd_last = Vec::new();
    let mut odd_first = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            if bits[8] & 0x7f == 0 && bits[9] & 0x7f == 0 {
                edge_empty += 1;
            } else {
                odd_last.push((set, fine, bits[8], bits[9]));
            }
            if bits[0] & 0x7f == 0 && bits[1] & 0x7f == 0 {
                first_empty += 1;
            } else {
                odd_first.push((set, fine, bits[0], bits[1]));
            }
        }
    }
    println!("49 张图里最后一列（字节 8/9）掩码后全空的：{edge_empty} 张；例外 {odd_last:?}");
    println!("49 张图里第一列（字节 0/1）掩码后全空的：{first_empty} 张；例外 {odd_first:?}");
}

/// P311 探针：`dy == -4`（`xrow == 4`）那一行在 49 张图上是否**整行沉默**。
#[test]
#[ignore = "P311 probe: does xrow 4 go silent on every shrapnel bitmap"]
fn probe_p311_row_four_silence() {
    let (_probe, frag, _base) = p307_base();
    let mut loud: Vec<(u8, u8, u8, u8, i8)> = Vec::new();
    let mut cells = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    for xdiff in [-1i8, 0, 1, 2, 3] {
                        let mut fliers = [Flier::default(); FLIER_SLOTS];
                        fliers[0] = p309_at(&frag, status, status, pix, -4, xdiff, 0x20);
                        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                        cells += 1;
                        let prod =
                            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                        if prod.is_some() {
                            loud.push((set, fine, status, pix, xdiff));
                        }
                    }
                }
            }
        }
    }
    println!("`dy -4` 全表 {cells} 格：生产中会答的 {loud:?}");
}

/// P311 探针：几组代表格的**两侧归因**——生产中哪一次读答话（片段字节几、窗口下标几），
/// 起点抹平之后又是哪一次读答话。★两版的 `(步, 下标)` 相同，片段字节差 `2 * xrow`。
#[test]
#[ignore = "P311 probe: which read answers on each side of the fragment-start shift"]
fn probe_p311_frag_start_trace() {
    let (_probe, frag, bits) = p307_base();
    let cells: [(u8, u8, i16, i8); 10] = [
        (2, 3, -3, 1),
        (2, 3, -3, 0),
        (2, 4, -3, 3),
        (2, 4, -3, 1),
        (2, 5, -3, 1),
        (2, 3, -2, 1),
        (2, 3, -1, 1),
        (4, 4, -3, 0),
        (2, 6, -4, 3),
        (2, 0, -4, 0),
    ];
    for (status, pix, dy, xdiff) in cells {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
        let prod_read = p311_sweep_trace(&frag, &fliers, &bits, &windows, false);
        let flat_read = p311_sweep_trace(&frag, &fliers, &bits, &windows, true);
        println!(
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：生产 {:?} 读 {:?}｜抹平 {:?} 读 {:?}｜片段 {:?}",
            prod.map(|s| s.to_string()),
            prod_read,
            flat_read.is_some(),
            flat_read,
            p311_mark(prod, flat_read.map(|(slot, ..)| slot)),
        );
    }
}

/// P311 探针：起点挪位在**真板**上的三帧读数——`P` 格（只有生产中）当帧退役，
/// `S` 格与 `dy -4` 那一行等于没摆，最后一列亮的图形（set 4、fine 3）在同一格又会答。
#[test]
#[ignore = "P311 probe: three-frame machine readouts for the fragment-start shift"]
fn probe_p311_frag_start_machine() {
    let empty30 = p310_frames(3, 0, None, 3);
    let empty43 = p310_frames(4, 3, None, 3);
    println!(
        "set 3 fine 0 空板三帧：{}",
        empty30
            .iter()
            .map(p310_lean)
            .collect::<Vec<_>>()
            .join(" ｜ ")
    );
    println!(
        "set 4 fine 3 空板三帧：{}",
        empty43
            .iter()
            .map(p310_lean)
            .collect::<Vec<_>>()
            .join(" ｜ ")
    );
    let cells: [(u8, u8, u8, u8, i16, i8); 7] = [
        (3, 0, 2, 3, -3, 1),
        (3, 0, 2, 4, -3, 3),
        (3, 0, 4, 4, -3, 0),
        (3, 0, 2, 3, -3, 0),
        (3, 0, 2, 0, -4, 0),
        (3, 0, 2, 6, -4, 3),
        (4, 3, 2, 0, -4, 1),
    ];
    for (set, fine, st, pix, dy, xdiff) in cells {
        let rows = p310_frames(set, fine, Some((st, pix, dy, xdiff, 0x20)), 3);
        let empty = if (set, fine) == (4, 3) {
            &empty43
        } else {
            &empty30
        };
        let same = rows.iter().zip(empty.iter()).all(|(a, b)| {
            a.rng == b.rng
                && a.ink == b.ink
                && a.slots == b.slots
                && a.score == b.score
                && a.cursor == b.cursor
        });
        println!(
            "set {set} fine {fine} st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：{} ｜ 与空板 {}",
            rows.iter().map(p310_lean).collect::<Vec<_>>().join(" ｜ "),
            if same { "同" } else { "DIFF" }
        );
    }
}

/// P311 探针：证人一那条"同一列只拧行距"的读逐格打印——`(st, pix)` 四枚 × `dy -4..=0`
/// × `xdiff -1..=+1`，生产与起点抹平两版并排，步号与窗口下标一起给（证人一的先测量尺）。
#[test]
#[ignore = "P311 probe: full read tuples along the ladder column, both variants"]
fn probe_p311_ladder_read_tuples() {
    let (_probe, frag, bits) = p307_base();
    let read = |status: u8, pix: u8, dy: i16, xdiff: i8, flat: bool| {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        p311_sweep_trace(&frag, &fliers, &bits, &windows, flat)
    };
    for (status, pix) in [(2u8, 3u8), (4, 3), (2, 0), (2, 6)] {
        for dy in -4i16..=0 {
            let row: Vec<String> = [-1i8, 0, 1]
                .iter()
                .map(|xdiff| {
                    format!(
                        "xdiff {xdiff:+}：生产 {:?} ／ 抹平 {:?}",
                        read(status, pix, dy, *xdiff, false),
                        read(status, pix, dy, *xdiff, true)
                    )
                })
                .collect();
            println!("st {status} pix {pix} dy {dy:+}：{}", row.join(" ｜ "));
        }
    }
}

/// P311 证人一：**片段字节阶梯**——首测每走一步读片段图形的下一个字节，而行距 `xrow`
/// 把整条阶梯往前推 `2 * xrow` 个字节（`frag_byte` 的起点）。
///
/// 于是阶梯的天花板由**图形自己**给出：`xrow == 4`（`dy == -4`，`$5552` 只往下问四行）时
/// 只剩片段图形的最后一列（字节 8 与 9），那一列在 49 张图里 32 张是空的 ⇒ **整行哑**，
/// 其余 17 张（set 4 的 fine 3/4/5 与 set 5／set 6 全部）会答。★把起点抹成 `0`
/// （P310 牙 `N6`）之后这一行照样句句有读——沉默不是几何给的，是起点＋图形边界给的。
#[test]
fn the_fragment_ladder_walks_two_bytes_per_row_and_dies_at_the_last_column() {
    let (_probe, frag, bits) = p307_base();

    // ---- 阶梯本身：同一枚精灵、同一列，只拧行距 ⇒ 答话的片段字节 = 2 * (xrow + 步)。 ----
    let ask = |status: u8,
               pix: u8,
               dy: i16,
               xdiff: i8,
               start_at_zero: bool|
     -> Option<(u8, i16, usize, i16)> {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        p311_sweep_trace(&frag, &fliers, &bits, &windows, start_at_zero)
    };
    let ladder: Vec<(i16, i16, usize)> = (-3i16..=0)
        .filter_map(|dy| {
            let (_, step, frag_byte, _) = ask(2, 3, dy, 1, false)?;
            Some((dy, step, frag_byte))
        })
        .collect();
    assert_eq!(
        ladder,
        vec![(-3, 0, 6), (-2, 0, 4), (-1, 0, 2)],
        "同一枚精灵（pix 3）、同一列（xdiff +1）只拧行距：答话的片段字节随 `xrow` 走 6／4／2\
         （`dy 0` 那一行这一格不答，见 P310 证人一的奇偶律）"
    );

    // ---- 换一列：`xdiff == 0`（`offset == 0`，正窗支）时各行在生产里的读数。 ----
    let zero_column: Vec<P311Row> = (-4i16..=0)
        .map(|dy| {
            (
                dy,
                ask(2, 3, dy, 0, false).map(|(_, step, byte, index)| (step, byte, index)),
            )
        })
        .collect();
    assert_eq!(
        zero_column,
        vec![
            (-4, None),
            (-3, None),
            (-2, None),
            (-1, None),
            (0, Some((3, 6, 12)))
        ],
        "`st 2 pix 3 xdiff 0`：`dy -4..=-1` 四行生产全哑——阶梯被行距整体推到片段的空列上，\
         只有起点本来就是 0 的 `dy 0` 答话，答在步 3 × 片段字节 6 × 窗口下标 12"
    );
    // ★反读：把起点抹平，`xdiff == 0` 那一列的**每一行**都退回 `dy 0` 那一行的生产读数
    //   （步／字节／下标三位全同）⇒ 行距对片段侧的全部影响就是把阶梯往前推 `2 * xrow`
    //   个字节，一步不多，一步不少。
    for dy in -4i16..=0 {
        for (status, pix) in [(2u8, 3u8), (4, 3), (2, 0)] {
            assert_eq!(
                ask(status, pix, dy, 0, true),
                ask(status, pix, 0, 0, false),
                "st {status} pix {pix}：起点抹平之后 `dy {dy:+}` 的读 ≡ `dy 0` 的生产读\
                 ——阶梯只是被行距整体平移 {row_start}",
                row_start = 2 * usize::try_from(-dy).unwrap(),
            );
        }
    }

    // ---- 天花板：49 张图上的 `dy == -4` 那一行，哑与答由最后一列决定。 ----
    let mut silent_art = 0usize;
    let mut loud_art = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let art = shrapnel_bitmap(set, fine);
            let last_column_empty = art[8] & 0x7f == 0 && art[9] & 0x7f == 0;
            let mut answers = Vec::new();
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    for xdiff in [-1i8, 0, 1, 2, 3] {
                        let mut fliers = [Flier::default(); FLIER_SLOTS];
                        fliers[0] = p309_at(&frag, status, status, pix, -4, xdiff, 0x20);
                        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                        if sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &art, &windows)
                            .is_some()
                        {
                            answers.push((status, pix, xdiff));
                        }
                    }
                }
            }
            if last_column_empty {
                assert!(
                    answers.is_empty(),
                    "set {set} fine {fine}：最后一列（字节 8/9）掩码后全空 ⇒ `dy -4` 这一行 70 格\
                     应句句不答，实测会答 {answers:?}"
                );
                silent_art += 1;
            } else {
                assert!(
                    !answers.is_empty(),
                    "set {set} fine {fine}：最后一列亮着 ⇒ `dy -4` 这一行至少该有一格答话"
                );
                loud_art += 1;
            }
        }
    }
    assert_eq!(
        (silent_art, loud_art),
        (32, 17),
        "49 张片段图形里 32 张的最后一列是空的（`dy -4` 整行哑），17 张会答"
    );

    // ---- 反证：起点抹平成 0 之后，这一行立刻有读——而且归因在窗口内。 ----
    let flat_read = |status: u8, pix: u8, dy: i16, xdiff: i8| ask(status, pix, dy, xdiff, true);
    assert_eq!(
        flat_read(2, 0, -4, 0),
        Some((0, 2, 4, 8)),
        "`dy -4`、`st 2 pix 0 xdiff 0`：生产沉默，起点抹平之后是步 2 的片段字节 4 × 窗口下标 8 答话"
    );
    assert_eq!(
        ask(2, 0, -4, 0, false),
        None,
        "同一格生产不答——生产在这一行只读片段字节 8（`$80`，被 `$7f` 掩空）"
    );
}

/// P311 探针：`B` 格（两版都答）上两版的**完整读数**——步号／片段字节／窗口下标是否同源。
#[test]
#[ignore = "P311 probe: full read tuples on cells where both variants answer"]
fn probe_p311_both_answer_reads() {
    let (_probe, frag, bits) = p307_base();
    for dy in [-3i16, -1] {
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let prod = p311_sweep_trace(&frag, &fliers, &bits, &windows, false);
                    let flat = p311_sweep_trace(&frag, &fliers, &bits, &windows, true);
                    if prod.is_some() && flat.is_some() {
                        println!(
                            "dy {dy:+} st {status} pix {pix} xdiff {xdiff:+}：生产 {prod:?} ｜ 抹平 {flat:?}"
                        );
                    }
                }
            }
        }
    }
}

/// P311 证人二：起点挪位（`xrow * 2` → `0`）在 `xrow >= 1` 的格上**双向**翻面——
/// 既有"只有生产中"的格（`P`：生产读到更靠后的亮字节），也有"只有抹平版中"的格
/// （`S`：生产已经走进空列，抹平之后撞上前面的亮字节），只数一个方向会漏掉一半；
/// 而 `xrow == 0` 那一行 `P`/`S` 双双为零 ⇒ 这条起点在正窗支上完全不可观察。
#[test]
fn moving_the_fragment_start_backwards_flips_cells_in_both_directions() {
    let (_probe, frag, bits) = p307_base();
    let tally = |dy: i16| -> (usize, usize, usize, usize) {
        let (mut p, mut s, mut b, mut n) = (0usize, 0usize, 0usize, 0usize);
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let prod =
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                    let flat = p311_sweep_trace(&frag, &fliers, &bits, &windows, true)
                        .map(|(slot, ..)| slot);
                    match p311_mark(prod, flat) {
                        'P' => p += 1,
                        'S' => s += 1,
                        'B' => b += 1,
                        _ => n += 1,
                    }
                }
            }
        }
        (p, s, b, n)
    };
    assert_eq!(
        tally(-4),
        (0, 32, 0, 38),
        "`dy -4`（xrow 4）：一个 `P` 也没有——生产这一行读不到亮字节；抹平版多答 32 格"
    );
    assert_eq!(
        tally(-3),
        (6, 17, 15, 32),
        "`dy -3`（xrow 3）：`P` 与 `S` 同时存在 ⇒ 挪位不是单向的变严或变松"
    );
    assert_eq!(
        tally(-2),
        (6, 15, 17, 32),
        "`dy -2`（xrow 2）：与 `dy -3` 同样两头翻，只是 `B` 与 `S` 换了 2 格"
    );
    assert_eq!(
        tally(-1),
        (5, 14, 18, 33),
        "`dy -1`（xrow 1）：行距只差 1 行也照样两头翻——`P` 少 1 格"
    );
    assert_eq!(
        tally(0),
        (0, 0, 32, 38),
        "`dy 0`（xrow 0）：起点本来就是 0 ⇒ 这条挪位在这里一格也翻不动"
    );

    // ---- `P` 格：答话的那一次读，片段字节随 `xrow` 走，窗口下标一位不动。 ----
    for (status, pix, dy, xdiff, byte, index) in [
        (2u8, 3u8, -1i16, 1i8, 2usize, 1i16),
        (2, 3, -2, 1, 4, 1),
        (2, 3, -3, 1, 6, 1),
        (2, 4, -3, 3, 6, 3),
        (4, 4, -3, 0, 6, 0),
    ] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
        let read = p311_sweep_trace(&frag, &fliers, &bits, &windows, false);
        let flat = p311_sweep_trace(&frag, &fliers, &bits, &windows, true);
        assert_eq!(
            prod,
            Some(0),
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：生产中"
        );
        assert_eq!(
            read,
            Some((0, 0, byte, index)),
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：答话的读＝步 0 × 片段字节 {byte} × 窗口下标 {index}"
        );
        assert_eq!(
            flat, None,
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：起点抹平之后这一格哑了（`P`）"
        );
    }

    // ---- `S` 格：生产沉默，但精灵里明明有一次读对得上前面那几列的亮字节。 ----
    for (status, pix, dy, xdiff, step, byte, index) in [
        (2u8, 3u8, -3i16, 0i8, 3i16, 6usize, 12i16),
        (2, 0, -4, 0, 2, 4, 8),
        (2, 6, -4, 3, 3, 6, 15),
    ] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        assert_eq!(
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            None,
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：生产不答"
        );
        assert_eq!(
            p311_sweep_trace(&frag, &fliers, &bits, &windows, true),
            Some((0, step, byte, index)),
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：起点抹平之后由步 {step} × 片段字节 {byte} × 窗口下标 {index} 答话（`S`）"
        );
    }

    // ---- `B` 格：两版都答。答法只有两种形，两种都只是"同一条阶梯被整体平移"。 ----
    // 形一：**同一步、同一窗口下标**，片段字节只差 `2 * xrow`——起点挪多少，读的就差多少。
    for (status, pix, dy, xdiff, prod_byte, flat_byte, step, index) in [
        (2u8, 2u8, -1i16, 0i8, 6usize, 4usize, 2i16, 8i16),
        (4, 0, -1, 2, 6, 4, 2, 10),
    ] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        assert_eq!(
            p311_sweep_trace(&frag, &fliers, &bits, &windows, false),
            Some((0, step, prod_byte, index)),
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：生产读步 {step} × 片段字节 {prod_byte} × 窗口下标 {index}"
        );
        assert_eq!(
            p311_sweep_trace(&frag, &fliers, &bits, &windows, true),
            Some((0, step, flat_byte, index)),
            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：起点抹平之后步与窗口下标一位不动，\
             只有片段字节从 {prod_byte} 退回 {flat_byte}"
        );
    }
    // 形二：两版读到**同一个片段字节**，只是抹平版要多走 `xrow` 步 ⇒ 窗口下标多走 `4 * xrow`。
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(&frag, 2, 2, 0, -3, 2, 0x20);
    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
    let prod = p311_sweep_trace(&frag, &fliers, &bits, &windows, false).expect("生产应答");
    let flat = p311_sweep_trace(&frag, &fliers, &bits, &windows, true).expect("抹平应答");
    assert_eq!(prod, (0, 0, 6, 2), "生产在步 0 就撞上阶梯的第一个亮字节 6");
    assert_eq!(flat, (0, 3, 6, 14), "抹平版走满三步才追上同一个字节 6");
    assert_eq!(flat.1 - prod.1, 3, "步号之差 = xrow＝3");
    assert_eq!(
        flat.3 - prod.3,
        4 * 3,
        "窗口下标之差 = 4 * xrow＝12——每进一步窗口那侧走 4 字节"
    );
    assert_eq!(flat.2, prod.2, "两版最终读的是同一个片段字节");
}

/// P311 证人三：起点在**真板**上有生死——`P` 格当帧退役（一尾十二发、分 4→9、游标 `$0D`），
/// `S` 格与 `dy -4` 那一行等于没摆（三帧的 RNG／墨账／十四槽／分／游标与空板逐字节相同），
/// 而把弹片换成最后一列亮的图形（set 4、fine 3）同一格又会答。
#[test]
fn the_board_retires_only_where_the_ladder_start_reaches_a_lit_fragment_byte() {
    let empty = p310_frames(3, 0, None, 3);
    let quiet_rng = empty.iter().map(|r| r.rng).collect::<Vec<_>>();
    assert_eq!(
        quiet_rng,
        vec![0xcc5f, 0xf57a, 0x1e95],
        "空板（set 3、fine 0）三帧 RNG"
    );

    // ---- `P` 格：起点走到亮字节那一格，当帧退役。 ----
    for (st, pix, dy, xdiff, ink, retired) in [
        (2u8, 3u8, -3i16, 1i8, [37usize, 35, 30], (21u8, 4u8, 3u8)),
        (2, 4, -3, 3, [43, 38, 34], (21, 2, 4)),
        (4, 4, -3, 0, [40, 38, 27], (21, 5, 4)),
    ] {
        let rows = p310_frames(3, 0, Some((st, pix, dy, xdiff, 0x20)), 3);
        assert_eq!(
            (
                rows[0].report.hit_tails,
                rows[0].report.frag_attempts,
                rows[0].report.frags,
                rows[0].report.frags_ahead,
                rows[0].report.frags_overwritten,
            ),
            (1, 12, 12, 12, 12),
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：当帧一尾十二发全 ahead"
        );
        assert_eq!(rows[0].score.lo, 9, "st {st} pix {pix}：分 4 → 9");
        assert_eq!(rows[0].cursor, 0x0d, "st {st} pix {pix}：游标 `$0D`");
        assert_eq!(
            rows.iter().map(|r| r.rng).collect::<Vec<_>>(),
            vec![0x8620, 0xaf3b, 0xd856],
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：三帧 RNG 走了花过钱的那条链"
        );
        assert_eq!(
            rows.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
            ink.to_vec(),
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：三帧墨数"
        );
        assert_eq!(
            rows[0].fliers[0].status, 0,
            "st {st} pix {pix}：那一枚当帧退役"
        );
        assert_eq!(
            (
                rows[0].fliers[0].old_y,
                rows[0].fliers[0].old_x_column,
                rows[0].fliers[0].old_x_pixel,
            ),
            retired,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：退役在自己的镜像格"
        );
    }

    // ---- `S` 格与 `dy -4` 那一行：等于没摆。 ----
    for (st, pix, dy, xdiff) in [
        (2u8, 3u8, -3i16, 0i8),
        (2, 0, -4, 0),
        (2, 6, -4, 3),
        (4, 3, -4, 1),
    ] {
        let rows = p310_frames(3, 0, Some((st, pix, dy, xdiff, 0x20)), 3);
        for (frame, (hit, quiet)) in rows.iter().zip(&empty).enumerate() {
            assert_eq!(
                (
                    hit.report.hit_tails,
                    hit.report.frag_attempts,
                    hit.report.frags
                ),
                (0, 0, 0),
                "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+} 帧 {frame}：开不了尾"
            );
            assert_eq!(hit.rng, quiet.rng, "帧 {frame}：RNG 与空板同");
            assert_eq!(hit.ink, quiet.ink, "帧 {frame}：墨账与空板逐字节相同");
            assert_eq!(hit.slots, quiet.slots, "帧 {frame}：十四槽逐字节相同");
            assert_eq!(hit.score, quiet.score, "帧 {frame}：分恒 4");
            assert_eq!(hit.cursor, quiet.cursor, "帧 {frame}：游标恒 `$01`");
        }
        assert_eq!(
            rows[0].fliers[0].status, st,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：那一枚原样活着"
        );
    }

    // ---- 换图重问：最后一列亮的图形（set 4、fine 3）在同一格会答。 ----
    let swapped = p310_frames(4, 3, Some((2, 0, -4, 1, 0x20)), 3);
    let empty43 = p310_frames(4, 3, None, 3);
    assert_eq!(
        swapped.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
        vec![40, 30, 31],
        "set 4 fine 3、`st 2 pix 0 dy -4 xdiff +1`：三帧墨数——同一格换一张图就退役"
    );
    assert_eq!(swapped[0].fliers[0].status, 0, "那一枚当帧退役");
    assert_eq!(swapped[0].score.lo, 9, "分 4 → 9");
    assert_ne!(
        swapped[0].ink, empty43[0].ink,
        "这一帧的墨与空板不同——`dy -4` 那一行的沉默是**图形边界**给的，不是几何给的"
    );
}

// ---------------------------------------------------------------------------
// P312：正窗支（`yrow >= 1`）——行距在那里换的是**窗口**（`offset = 10 * yrow + xdiff`），
// 片段阶梯冻在起点 `0`；两枚循环上界（片段走完 10 字节 / 窗口走过 40）在 `offset`
// 的哪一侧换人（P311 排队 (1) 与 (3)）。
// ---------------------------------------------------------------------------

/// P312 工装：一次扫掠里**每一步问的两次读**的完整台账（含没答话的步），外加循环
/// 是被哪一枚上界结束的。与 `rules.rs` 的 `$5552` 逐行同形（含首测的 `offset >= 0`
/// 门与第二测的 `offset != 3` 门），只是把答话那一次的坐标也记下来——生产在那里返回，
/// 本工装也在那里停，所以 [`P312Sweep::asks`] 恰好是"为了那一次答话一共问了什么"。
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct P312Ask {
    step: i16,
    first_index: i16,
    first_frag: usize,
    first_ran: bool,
    second_index: i16,
    second_frag: usize,
    second_ran: bool,
}

/// P312 工装：答话那一次的坐标（`test` 0＝首测／1＝第二测）。
#[derive(Debug, PartialEq, Eq)]
struct P312Hit {
    slot: u8,
    step: i16,
    test: u8,
    frag: usize,
    index: i16,
}

/// P312 工装：整条扫掠的台账。
#[derive(Debug, PartialEq, Eq)]
struct P312Sweep {
    offset: i16,
    xrow: u8,
    yrow: u8,
    asks: Vec<P312Ask>,
    answered: Option<P312Hit>,
    stopped_by_window: bool,
    stopped_by_fragment: bool,
}

/// P312 工装：把 [`shrapnel_hits_flier`] 那条循环摊开成台账（不挪任何旋钮，纯记录）。
fn p312_sweep(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
) -> P312Sweep {
    let mut sweep = P312Sweep {
        offset: 0,
        xrow: 0,
        yrow: 0,
        asks: Vec::new(),
        answered: None,
        stopped_by_window: false,
        stopped_by_fragment: false,
    };
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        sweep.offset = offset;
        sweep.xrow = xrow;
        sweep.yrow = yrow;
        let window = &windows[slot];
        let read = |index: i16| -> u8 {
            window[usize::try_from(index).expect("P312 工装：窗口下标恒在 0..95 内")]
        };
        let mut frag_byte = usize::from(xrow) * 2;
        let mut step = 0i16;
        loop {
            let ask = P312Ask {
                step,
                first_index: offset + 4 * step,
                first_frag: frag_byte,
                first_ran: offset >= 0,
                second_index: offset + 4 * step + 1,
                second_frag: frag_byte + 1,
                second_ran: offset != 3,
            };
            if ask.first_ran && bits[ask.first_frag] & 0x7f & read(ask.first_index) != 0 {
                sweep.asks.push(ask);
                sweep.answered = Some(P312Hit {
                    slot: slot as u8,
                    step,
                    test: 0,
                    frag: ask.first_frag,
                    index: ask.first_index,
                });
                return sweep;
            }
            frag_byte += 1;
            if ask.second_ran && bits[ask.second_frag] & 0x7f & read(ask.second_index) != 0 {
                sweep.asks.push(ask);
                sweep.answered = Some(P312Hit {
                    slot: slot as u8,
                    step,
                    test: 1,
                    frag: ask.second_frag,
                    index: ask.second_index,
                });
                return sweep;
            }
            frag_byte += 1;
            sweep.asks.push(ask);
            let next_offset = offset + 4 * (step + 1);
            let window_out = next_offset >= 40;
            let fragment_out = frag_byte >= 10;
            if window_out || fragment_out {
                sweep.stopped_by_window = window_out;
                sweep.stopped_by_fragment = fragment_out;
                break;
            }
            step += 1;
        }
    }
    sweep
}

/// P312 工装：一枚摆好的精灵（`p309_at` 同形）+ 解析出的窗口，返回扫掠台账。
fn p312_sweep_cell(
    frag: &Shrapnel,
    bits: &[u8; 10],
    status: u8,
    pix: u8,
    dy: i16,
    xdiff: i8,
) -> P312Sweep {
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(frag, status, status, pix, dy, xdiff, 0x20);
    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
    p312_sweep(frag, &fliers, bits, &windows)
}

/// P312 探针：正窗支（`dy 0..=+9`）上起点挪位（`xrow * 2` → `0`）**到底有没有后果**。
/// 每行 70 格（14 姿态 × 5 列）折成 `(P, S, B, 不中)`，另数 `B` 格里两版读数
/// **逐字段相同**的有几格。
#[test]
#[ignore = "P312 probe: is the fragment-start move observable anywhere on the positive branch"]
fn probe_p312_positive_branch_identity() {
    let (_probe, frag, bits) = p307_base();
    let ask = |status: u8, pix: u8, dy: i16, xdiff: i8, flat: bool| {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        p311_sweep_trace(&frag, &fliers, &bits, &windows, flat)
    };
    for dy in 0i16..=9 {
        let (mut p, mut s, mut b, mut n, mut same) = (0usize, 0usize, 0usize, 0usize, 0usize);
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let prod = ask(status, pix, dy, xdiff, false);
                    let flat = ask(status, pix, dy, xdiff, true);
                    match p311_mark(prod.map(|r| r.0), flat.map(|r| r.0)) {
                        'P' => p += 1,
                        'S' => s += 1,
                        'B' => {
                            b += 1;
                            if prod == flat {
                                same += 1;
                            }
                        }
                        _ => n += 1,
                    }
                }
            }
        }
        println!(
            "dy {dy:+}（offset {}..={}）：P {p} S {s} B {b} 不中 {n}｜B 格里两版读数逐字段相同 {same}",
            10 * dy - 1,
            10 * dy + 3
        );
    }
}

/// P312 探针：**步数预算**——固定一枚精灵，`dy 0..=9` × 5 列，把 `offset`、实际走了
/// 几步、每步的片段字节与窗口下标、以及循环被哪一枚上界结束全打出来。
#[test]
#[ignore = "P312 probe: how many steps the sweep gets, and which ceiling ends it, per row"]
fn probe_p312_step_budget() {
    let (_probe, frag, bits) = p307_base();
    for (status, pix) in [(2u8, 3u8), (2, 0)] {
        println!("---- st {status} pix {pix} ----");
        for dy in 0i16..=9 {
            let row: Vec<String> = [-1i8, 0, 1, 2, 3]
                .iter()
                .map(|xdiff| {
                    let w = p312_sweep_cell(&frag, &bits, status, pix, dy, *xdiff);
                    let frag_bytes: Vec<usize> = w
                        .asks
                        .iter()
                        .flat_map(|a| [a.first_frag, a.second_frag])
                        .collect();
                    let last = w.asks.last().expect("至少问一步");
                    format!(
                        "xdiff {xdiff:+}: off {:>2} 步 {} 末({},{}) 片段 {:?} {}{}",
                        w.offset,
                        w.asks.len(),
                        last.step,
                        last.second_frag,
                        frag_bytes,
                        if w.stopped_by_fragment {
                            "片段界"
                        } else {
                            ""
                        },
                        if w.stopped_by_window { "窗口界" } else { "" }
                    )
                })
                .collect();
            println!("dy {dy:+}：{}", row.join(" ｜ "));
        }
    }
}

/// P312 探针：`offset >= 40`（`yrow >= 4`）那一步读的是**下一段子图**的字节还是 `$FF`
/// ——把 14 枚姿态的窗口第 36..60 字节打出来。
#[test]
#[ignore = "P312 probe: what lives at window bytes 40 and beyond for every pose"]
fn probe_p312_window_past_forty() {
    let (_probe, frag, _bits) = p307_base();
    for status in [2u8, 4] {
        for pix in 0u8..=6 {
            let mut fliers = [Flier::default(); FLIER_SLOTS];
            fliers[0] = p309_at(&frag, status, status, pix, 1, 0, 0x20);
            let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
            let w = &windows[0];
            let hex = |range: std::ops::Range<usize>| -> String {
                range
                    .map(|i| format!("{:02x}", w[i]))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            println!(
                "st {status} pix {pix}：窗 32..40 [{}] ｜ 40..48 [{}] ｜ 48..56 [{}]",
                hex(32..40),
                hex(40..48),
                hex(48..56)
            );
        }
    }
}

/// P312 探针：同一枚精灵在正窗支各行读到的**片段字节序列**是否逐位相同
/// （行距只平移窗口下标，平移量恒 `10 * 行差`）。
#[test]
#[ignore = "P312 probe: the fragment-byte sequence is the same on every positive row"]
fn probe_p312_row_ladder_identity() {
    let (_probe, frag, bits) = p307_base();
    for (status, pix) in [(2u8, 3u8), (4, 0), (2, 6)] {
        for xdiff in [-1i8, 0, 1] {
            let base = p312_sweep_cell(&frag, &bits, status, pix, 0, xdiff);
            let base_frags: Vec<usize> = base
                .asks
                .iter()
                .flat_map(|a| [a.first_frag, a.second_frag])
                .collect();
            let base_idx: Vec<i16> = base
                .asks
                .iter()
                .flat_map(|a| [a.first_index, a.second_index])
                .collect();
            let mut lines = Vec::new();
            for dy in 1i16..=9 {
                let w = p312_sweep_cell(&frag, &bits, status, pix, dy, xdiff);
                let frags: Vec<usize> = w
                    .asks
                    .iter()
                    .flat_map(|a| [a.first_frag, a.second_frag])
                    .collect();
                let idx: Vec<i16> = w
                    .asks
                    .iter()
                    .flat_map(|a| [a.first_index, a.second_index])
                    .collect();
                lines.push(format!(
                    "dy {dy:+} 片段同={} 下标差={:?}",
                    frags == base_frags,
                    idx.iter()
                        .zip(&base_idx)
                        .map(|(a, b)| a - b)
                        .collect::<Vec<_>>()
                ));
            }
            println!(
                "st {status} pix {pix} xdiff {xdiff:+}：基准片段 {base_frags:?} 下标 {base_idx:?}"
            );
            for l in lines {
                println!("    {l}");
            }
        }
    }
}

/// P312 探针：正窗支每一行有多少格会答（14 姿态 × 5 列＝70），随 `yrow` 怎么走；
/// 另答话格最后一次读的窗口下标是否 >= 40。
#[test]
#[ignore = "P312 probe: how many of the 70 cells answer on each positive row"]
fn probe_p312_answer_cells_by_row() {
    let (_probe, frag, bits) = p307_base();
    for dy in 0i16..=9 {
        let mut answering = 0usize;
        let mut past_forty = 0usize;
        let mut by_test = [0usize, 0usize];
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let w = p312_sweep_cell(&frag, &bits, status, pix, dy, xdiff);
                    if let Some(hit) = &w.answered {
                        answering += 1;
                        by_test[usize::from(hit.test)] += 1;
                        if hit.index >= 40 {
                            past_forty += 1;
                        }
                    }
                }
            }
        }
        println!(
            "dy {dy:+}（offset {}..={}）：答 {answering}/70｜首测 {} 第二测 {}｜答在 >=40 的 {past_forty}",
            10 * dy - 1,
            10 * dy + 3,
            by_test[0],
            by_test[1]
        );
    }
}

/// P312 探针：机器级——正窗支各行的三帧读数（含空板对照）。
#[test]
#[ignore = "P312 probe: the machine's three-frame readouts down the positive branch"]
fn probe_p312_machine_rows() {
    let empty = p310_frames(3, 0, None, 3);
    println!(
        "空板三帧：{}",
        empty.iter().map(p310_lean).collect::<Vec<_>>().join(" || ")
    );
    for (st, pix, dy, xdiff) in [
        (2u8, 3u8, 1i16, 0i8),
        (2, 3, 2, 0),
        (2, 3, 3, 0),
        (2, 3, 4, 0),
        (2, 3, 5, 0),
        (2, 3, 6, 0),
        (2, 3, 7, 0),
        (2, 3, 8, 0),
        (2, 3, 9, 0),
        (2, 4, 3, 2),
        (4, 4, 3, 2),
        (4, 6, 2, 1),
    ] {
        let rows = p310_frames(3, 0, Some((st, pix, dy, xdiff, 0x20)), 3);
        println!(
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：{}",
            rows.iter().map(p310_lean).collect::<Vec<_>>().join(" || ")
        );
    }
}

/// P312 探针：**暗片段**下的纯预算台账——把片段图形换成全 `$80`（掩码后全 0），
/// 于是没有一次读会答话，整条循环一定走到上界 ⇒ 台账只由 `offset` 与 `xrow` 决定。
/// 另核"步数公式"：`steps = min(5, ceil((40 - offset)/4))`（`offset >= 36` 只剩 1 步）。
#[test]
#[ignore = "P312 probe: the pure step budget on the positive branch, art-independent"]
fn probe_p312_dark_budget() {
    let (_probe, frag, _bits) = p307_base();
    let dark = [0x80u8; 10];
    let mut bad = 0usize;
    for dy in 0i16..=9 {
        let mut row = Vec::new();
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let steps = i64::try_from(w.asks.len()).unwrap();
            let expect = {
                let o = i64::from(w.offset);
                if o >= 36 {
                    1
                } else {
                    // 本仓工具链无 `int_roundings`（E0658）：手算向上取整，`40 - o >= 5 > 0`。
                    let window_steps = (40 - o + 3) / 4;
                    window_steps.min(5)
                }
            };
            if steps != expect {
                bad += 1;
            }
            row.push(format!(
                "off {:>2} 步 {}(公式 {}){}",
                w.offset,
                steps,
                expect,
                if w.stopped_by_fragment && w.stopped_by_window {
                    "两界同"
                } else if w.stopped_by_fragment {
                    "片段界"
                } else if w.stopped_by_window {
                    "窗口界"
                } else {
                    "未止!?"
                }
            ));
        }
        println!("dy {dy:+}：{}", row.join(" ｜ "));
    }
    println!("公式不符的格数：{bad}");
    let w = p312_sweep_cell(&frag, &dark, 2, 3, 0, 0);
    println!(
        "offset 0 的完整台账：片段 {:?} 下标 {:?}",
        w.asks.iter().map(|a| a.first_frag).collect::<Vec<_>>(),
        w.asks.iter().map(|a| a.first_index).collect::<Vec<_>>()
    );
    let w = p312_sweep_cell(&frag, &dark, 2, 3, 9, 3);
    println!(
        "offset 93 的完整台账：片段 {:?} 下标 {:?}",
        w.asks.iter().map(|a| a.first_frag).collect::<Vec<_>>(),
        w.asks.iter().map(|a| a.first_index).collect::<Vec<_>>()
    );
}

/// P312 探针：`offset >= 40`（`yrow >= 4`）那一格读的已经是**下一段子图**的字节——
/// 换一张片段头字节亮着的图形，看还有没有格在 `index >= 40` 上答话，并列出具体读数。
#[test]
#[ignore = "P312 probe: does any cell answer at a window index past the 40-byte sub-image"]
fn probe_p312_past_the_sub_image() {
    let (_probe, frag, _bits) = p307_base();
    let mut arts = 0usize;
    let mut cells = 0usize;
    let mut sample = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let art = shrapnel_bitmap(set, fine);
            let mut found = Vec::new();
            for dy in 4i16..=9 {
                for status in [2u8, 4] {
                    for pix in 0u8..=6 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let w = p312_sweep_cell(&frag, &art, status, pix, dy, xdiff);
                            if let Some(hit) = &w.answered {
                                found
                                    .push((set, fine, status, pix, dy, xdiff, hit.frag, hit.index));
                            }
                        }
                    }
                }
            }
            if !found.is_empty() {
                arts += 1;
                cells += found.len();
                if sample.len() < 12 {
                    sample.extend(found.into_iter().take(3));
                }
            }
        }
    }
    println!("49 张图形里有 {arts} 张在 `yrow 4..=9` 上能答，共 {cells} 格");
    for s in sample {
        println!(
            "  set {} fine {}：st {} pix {}/dy {:+} xdiff {:+} 答在片段 {} × 窗口 {}",
            s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.7
        );
    }
}

/// P312 探针：正窗支 `yrow 4..=9` 那六行的"能不能答"是不是**只由片段首列**（字节 0/1）决定——
/// 列出首列亮的图形，以及对每张图形在该六行上答话格的片段字节／窗口下标范围。
#[test]
#[ignore = "P312 probe: is the silence of rows 4..=9 decided by the first fragment column alone"]
fn probe_p312_first_column_link() {
    let (_probe, frag, bits) = p307_base();
    println!(
        "本板片段 {bits:02x?}｜首列（字节 0/1）掩码后 [{:#04x}, {:#04x}]",
        bits[0] & 0x7f,
        bits[1] & 0x7f
    );
    let mut lit_first: Vec<(u8, u8)> = Vec::new();
    let mut answers: Vec<(u8, u8)> = Vec::new();
    let mut detail: Vec<(u8, u8, usize, i16, i16, Vec<usize>)> = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let art = shrapnel_bitmap(set, fine);
            let lit = (art[0] | art[1]) & 0x7f != 0;
            if lit {
                lit_first.push((set, fine));
            }
            let mut hits: Vec<(usize, i16)> = Vec::new();
            for dy in 4i16..=9 {
                for status in [2u8, 4] {
                    for pix in 0u8..=6 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let w = p312_sweep_cell(&frag, &art, status, pix, dy, xdiff);
                            if let Some(hit) = &w.answered {
                                hits.push((hit.frag, hit.index));
                            }
                        }
                    }
                }
            }
            if !hits.is_empty() {
                answers.push((set, fine));
                let idx: Vec<i16> = hits.iter().map(|h| h.1).collect();
                let frags: Vec<usize> = hits
                    .iter()
                    .map(|h| h.0)
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect();
                detail.push((
                    set,
                    fine,
                    hits.len(),
                    *idx.iter().min().expect("至少一问"),
                    *idx.iter().max().expect("至少一问"),
                    frags,
                ));
            }
        }
    }
    println!("首列亮的图形 {} 张：{lit_first:?}", lit_first.len());
    println!("六行上能答的图形 {} 张：{answers:?}", answers.len());
    for d in &detail {
        println!(
            "  set {} fine {}：{} 格答话｜窗口下标 {}..={}｜片段字节 {:?}",
            d.0, d.1, d.2, d.3, d.4, d.5
        );
    }
    let mut only_first = 0usize;
    let mut total_cells = 0usize;
    for (set, fine, cells, ..) in &detail {
        total_cells += cells;
        let art = shrapnel_bitmap(*set, *fine);
        if (art[0] | art[1]) & 0x7f != 0 {
            only_first += 1;
        }
    }
    println!("能答的图形里首列亮的：{only_first}／{total_cells} 格");
}

/// P312 探针：机器级那九行的**逐帧间距轨迹**——每帧后的片段 `y`／枚 0 的镜像 `old_y`／
/// 两者的差（折成有符号），用来说明"+4/+5/+6 在第几帧才响"响在什么间距上。
#[test]
#[ignore = "P312 probe: per-frame gap trace behind the machine-level positive rows"]
fn probe_p312_gap_trace() {
    for (st, pix, dy, xdiff) in [
        (2u8, 3u8, 1i16, 0i8),
        (2, 3, 4, 0),
        (2, 3, 5, 0),
        (2, 3, 6, 0),
        (2, 3, 7, 0),
        (2, 4, 3, 2),
        (4, 4, 3, 2),
    ] {
        let rows = p310_frames(3, 0, Some((st, pix, dy, xdiff, 0x20)), 3);
        let trace: Vec<String> = rows
            .iter()
            .map(|r| {
                let gap = r.slots[0].y.wrapping_sub(r.fliers[0].old_y) as i8;
                format!(
                    "片(st {:#04x} y {}) 枚(st {:#04x} old_y {}) 差 {:+}｜尾{}",
                    r.slots[0].status,
                    r.slots[0].y,
                    r.fliers[0].status,
                    r.fliers[0].old_y,
                    gap,
                    r.report.hit_tails
                )
            })
            .collect();
        println!(
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：{}",
            trace.join(" ｜ ")
        );
    }
}

/// P312 证人一：**正窗支上起点律整个是惰性的**。`dy 0..=+9` 那十行把 `xrow` 钉在 `0`
/// （`rules.rs` 的 `$5552` 分支给的是 `(0, dy)`），于是片段阶梯的起点 `2 * xrow` 恒等于 `0`
/// ⇒ 把这条起点律整条抹掉（`xrow * 2` → `0`）在 **700 格**（10 行 × 14 枚姿态 × 5 列）上
/// 一格也翻不动：既没有"只有生产中"的格，也没有"只有抹平版中"的格，两版连答话的
/// `(槽, 步, 片段字节, 窗口下标)` 四元组都逐字段相同。
///
/// 行距在那里换的是**窗口**：暗片段（全 `$80`，掩码后句句不答）下台账纯粹由 `offset`
/// 决定——同 `offset` 的 14 枚姿态台账逐字段相同，换一行只是把窗口下标整体平移
/// `10 * 行差`，片段字节一位不差（步数少的那一行是步数多的那一行的**前缀**）。
#[test]
fn the_fragment_start_rule_is_inert_on_every_positive_row() {
    let (_probe, frag, bits) = p307_base();
    let cell = |status: u8, pix: u8, dy: i16, xdiff: i8| {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        (
            p312_sweep(&frag, &fliers, &bits, &windows),
            sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            p311_sweep_trace(&frag, &fliers, &bits, &windows, false),
            p311_sweep_trace(&frag, &fliers, &bits, &windows, true),
        )
    };

    let expect_row = [32usize, 58, 41, 35, 0, 0, 0, 0, 0, 0];
    let mut census = Vec::new();
    let mut by_test = [0usize, 0usize];
    let mut past_sub_image = 0usize;
    let mut flipped = 0usize;
    for dy in 0i16..=9 {
        let mut answering = 0usize;
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let (sweep, prod, prod_read, flat_read) = cell(status, pix, dy, xdiff);
                    // 分支形状：正窗支上 `xrow` 恒 0、`yrow` 就是 `dy`、`offset = 10 * yrow + xdiff`。
                    assert_eq!(
                        (sweep.xrow, sweep.yrow, sweep.offset),
                        (
                            0,
                            u8::try_from(dy).expect("dy 在 0..=9"),
                            10 * dy + i16::from(xdiff)
                        ),
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：正窗支的三元组"
                    );
                    // 记录式扫掠必须与生产、与 P311 那台工装同结论同归因。
                    assert_eq!(
                        sweep.answered.as_ref().map(|h| (h.slot, h.step, h.frag, h.index)),
                        prod_read,
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：记录式扫掠与 P311 工装归因不同"
                    );
                    assert_eq!(
                        sweep.answered.as_ref().map(|h| h.slot),
                        prod,
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：记录式扫掠与生产结论不同"
                    );
                    assert_eq!(
                        prod_read.is_some(),
                        flat_read.is_some(),
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：起点抹平翻不动这一格"
                    );
                    flipped += usize::from(prod_read.is_some() != flat_read.is_some());
                    if let Some(hit) = &sweep.answered {
                        answering += 1;
                        by_test[usize::from(hit.test)] += 1;
                        past_sub_image += usize::from(hit.index >= 40);
                        assert_eq!(
                            prod_read, flat_read,
                            "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：两版都答的格上\
                             `(槽, 步, 片段字节, 窗口下标)` 应逐字段相同"
                        );
                    }
                }
            }
        }
        assert_eq!(
            answering,
            expect_row[usize::try_from(dy).expect("行号")],
            "dy {dy:+}：这一行 70 格里的答话格数"
        );
        census.push(answering);
    }
    assert_eq!(
        census,
        vec![32, 58, 41, 35, 0, 0, 0, 0, 0, 0],
        "正窗支十行的答话格数（每行 70 格）：`dy 0..=+3` 有答，`dy +4..=+9` 整行哑"
    );
    assert_eq!(
        (flipped, by_test, past_sub_image),
        (0, [166, 0], 0),
        "起点律在 700 格上零翻面、答话格四元组零差异；答话全在首测（第二测 0），\
         本板图形上没有一格答在子图之外"
    );

    // ---- 暗片段下的纯台账：只由 `offset` 决定。 ----
    let dark = [0x80u8; 10];
    let ledger = |status: u8, pix: u8, dy: i16, xdiff: i8| {
        p312_sweep_cell(&frag, &dark, status, pix, dy, xdiff)
    };
    for dy in 0i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = ledger(2, 3, dy, xdiff);
            let offset = 10 * dy + i16::from(xdiff);
            assert!(
                w.answered.is_none(),
                "暗片段（掩码后全 0）下 offset {offset} 不该有答"
            );
            let budget = ((40 - offset + 3) / 4).clamp(1, 5);
            assert_eq!(
                i16::try_from(w.asks.len()).expect("步数在 i16 内"),
                budget,
                "offset {offset}：步数预算 = clamp(ceil((40 - offset)/4), 1, 5)——下限 1 是\
                 循环体先问后判（do-while）给的，`offset >= 36` 也至少问一次"
            );
            for (i, ask) in w.asks.iter().enumerate() {
                let stride = 4 * i16::try_from(i).expect("步号在 i16 内");
                assert_eq!(
                    (
                        ask.step,
                        ask.first_frag,
                        ask.first_index,
                        ask.second_frag,
                        ask.second_index
                    ),
                    (
                        i16::try_from(i).expect("步号在 i16 内"),
                        2 * i,
                        offset + stride,
                        2 * i + 1,
                        offset + stride + 1
                    ),
                    "offset {offset} 步 {i}：阶梯每步片段走 2 字节、窗口走 4 字节"
                );
                assert_eq!(ask.first_ran, offset >= 0, "首测的门是 `offset >= 0`");
                assert_eq!(ask.second_ran, offset != 3, "第二测的门是 `offset != 3`");
            }
            // 同 `offset` 的 14 枚姿态：台账逐字段相同。
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    assert_eq!(
                        ledger(status, pix, dy, xdiff).asks,
                        w.asks,
                        "offset {offset}：暗片段下台账与姿态无关（st {status} pix {pix}）"
                    );
                }
            }
        }
    }

    // ---- 行距平移律：换行只挪窗口，且平移量恒 `10 * 行差`。 ----
    for xdiff in [-1i8, 0, 1, 2, 3] {
        let mut prev: Option<(i16, Vec<P312Ask>)> = None;
        for dy in 0i16..=9 {
            let w = ledger(2, 3, dy, xdiff);
            if let Some((prev_dy, prev_asks)) = &prev {
                let shift = 10 * (dy - prev_dy);
                assert!(
                    w.asks.len() <= prev_asks.len(),
                    "xdiff {xdiff:+}：步数预算随行距单调不增（dy {prev_dy:+} → {dy:+}）"
                );
                for i in 0..w.asks.len() {
                    assert_eq!(
                        (w.asks[i].first_frag, w.asks[i].second_frag),
                        (prev_asks[i].first_frag, prev_asks[i].second_frag),
                        "xdiff {xdiff:+} dy {dy:+} 步 {i}：片段字节一位没动"
                    );
                    assert_eq!(
                        w.asks[i].first_index - prev_asks[i].first_index,
                        shift,
                        "xdiff {xdiff:+} dy {prev_dy:+} → {dy:+}：窗口下标差恒 10 × 行差"
                    );
                    assert_eq!(
                        w.asks[i].second_index - prev_asks[i].second_index,
                        shift,
                        "xdiff {xdiff:+} dy {prev_dy:+} → {dy:+}：第二测同一个平移量"
                    );
                }
            }
            prev = Some((dy, w.asks));
        }
    }

    // ---- 真图（set 3、fine 0）上同一条平移律的实例。 ----
    let frags = |w: &P312Sweep| -> Vec<usize> {
        w.asks
            .iter()
            .flat_map(|a| [a.first_frag, a.second_frag])
            .collect()
    };
    let index = |w: &P312Sweep| -> Vec<i16> {
        w.asks
            .iter()
            .flat_map(|a| [a.first_index, a.second_index])
            .collect()
    };
    let base = p312_sweep_cell(&frag, &bits, 2, 3, 0, 1);
    let next = p312_sweep_cell(&frag, &bits, 2, 3, 1, 1);
    assert_eq!(
        frags(&base),
        (0..=9).collect::<Vec<_>>(),
        "`st 2 pix 3 xdiff +1`、`dy 0`：整条阶梯读满片段 0..=9"
    );
    assert_eq!(
        index(&base),
        vec![1, 2, 5, 6, 9, 10, 13, 14, 17, 18],
        "同一格的窗口下标（offset 1，每步 +4）"
    );
    assert_eq!(
        frags(&next),
        frags(&base),
        "同一格换到 `dy +1`：片段字节一位不差"
    );
    assert_eq!(
        index(&next)
            .iter()
            .zip(index(&base))
            .map(|(a, b)| a - b)
            .collect::<Vec<_>>(),
        vec![10; 10],
        "`dy +1` 相对 `dy 0`：十个下标全部 +10——行距换的只有窗口"
    );
}

/// P312 证人二：两枚循环上界的**换人点**。暗片段下 50 格（10 行 × 5 列）的步数预算
/// 恰是 `clamp(ceil((40 - offset)/4), 1, 5)`（下限 1 是循环体先问后判给的）：`offset <= 19` 由片段那侧先耗尽（走满 5 步）、
/// `offset 20..=23` **两界同至**、`offset >= 29`（正窗支够得着的下一档）由窗口那侧先到，
/// 预算掉到 3／2／1。★预算 **4 在正窗支上不可达**——`xdiff` 只到 `+3`，可达的 `offset`
/// 跳过了 24..=28，那里才是 4 步与 5 步真正的分界。
///
/// 窗口那侧的 `40` 只是**一枚子图的宽度**（`FLIER_SUB_IMAGE`）：窗口有 95 字节，40 之后
/// 仍是图上的字节——`FLIER_BMP_OFF_TABLE` 的子图步长恰是 40，把姿态的 `x_pixel` 拧一格整张
/// 窗口正好平移 40 字节 ⇒ `offset >= 40` 那一步读的是**同一状态块里下一张子图**的字节，
/// 不是 `$FF` 填充，也和旁边有没有别的精灵无关。本板（set 3、fine 0）在 `dy +4..=+9`
/// 整行哑，真正的因由是那一行只剩一步、只问片段**首列**两个字节，而这张图的首列是 `$80`。
#[test]
fn the_two_sweep_ceilings_trade_places_at_one_sub_image() {
    let (_probe, frag, bits) = p307_base();
    let dark = [0x80u8; 10];
    let table: Vec<(i16, i16, char)> = (0i16..=9)
        .flat_map(|dy| [-1i8, 0, 1, 2, 3].iter().map(move |&xdiff| (dy, xdiff)))
        .map(|(dy, xdiff)| {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let ender = match (w.stopped_by_fragment, w.stopped_by_window) {
                (true, true) => 'B',
                (true, false) => 'F',
                (false, true) => 'W',
                (false, false) => panic!("循环必然结束在某一枚上界上"),
            };
            (
                w.offset,
                i16::try_from(w.asks.len()).expect("步数在 i16 内"),
                ender,
            )
        })
        .collect();
    assert_eq!(
        table,
        vec![
            (-1, 5, 'F'),
            (0, 5, 'F'),
            (1, 5, 'F'),
            (2, 5, 'F'),
            (3, 5, 'F'),
            (9, 5, 'F'),
            (10, 5, 'F'),
            (11, 5, 'F'),
            (12, 5, 'F'),
            (13, 5, 'F'),
            (19, 5, 'F'),
            (20, 5, 'B'),
            (21, 5, 'B'),
            (22, 5, 'B'),
            (23, 5, 'B'),
            (29, 3, 'W'),
            (30, 3, 'W'),
            (31, 3, 'W'),
            (32, 2, 'W'),
            (33, 2, 'W'),
            (39, 1, 'W'),
            (40, 1, 'W'),
            (41, 1, 'W'),
            (42, 1, 'W'),
            (43, 1, 'W'),
            (49, 1, 'W'),
            (50, 1, 'W'),
            (51, 1, 'W'),
            (52, 1, 'W'),
            (53, 1, 'W'),
            (59, 1, 'W'),
            (60, 1, 'W'),
            (61, 1, 'W'),
            (62, 1, 'W'),
            (63, 1, 'W'),
            (69, 1, 'W'),
            (70, 1, 'W'),
            (71, 1, 'W'),
            (72, 1, 'W'),
            (73, 1, 'W'),
            (79, 1, 'W'),
            (80, 1, 'W'),
            (81, 1, 'W'),
            (82, 1, 'W'),
            (83, 1, 'W'),
            (89, 1, 'W'),
            (90, 1, 'W'),
            (91, 1, 'W'),
            (92, 1, 'W'),
            (93, 1, 'W'),
        ],
        "暗片段下 50 格的（offset, 步数, 谁结束循环）全表：F＝片段界先到，W＝窗口界先到，\
         B＝两界同至"
    );
    for (offset, steps, _) in &table {
        assert_eq!(
            *steps,
            ((40 - offset + 3) / 4).clamp(1, 5),
            "offset {offset}：预算公式 clamp(ceil((40 - offset)/4), 1, 5)"
        );
    }
    assert_eq!(
        table.iter().filter(|&&(_, _, ender)| ender == 'W').count(),
        35,
        "窗口界先到的 35 格＝`offset >= 29` 的全部可达格（其中 `offset >= 36` 的 25 格只剩一步）"
    );
    assert!(
        !table.iter().any(|&(_, steps, _)| steps == 4),
        "正窗支可达的 50 格里没有一格只走 4 步——换人点 24..=28 被 `xdiff <= 3` 跳过了"
    );
    let both: Vec<i16> = table
        .iter()
        .filter(|&&(_, _, ender)| ender == 'B')
        .map(|&(offset, ..)| offset)
        .collect();
    assert_eq!(
        both,
        vec![20, 21, 22, 23],
        "两枚上界同至的恰是 offset 20..=23：`offset + 20` 走到 40，同时片段第 10 字节用完"
    );

    // ---- `40` 是子图宽度，不是窗口的尽头。 ----
    assert_eq!(
        (
            sabotage_domain::FLIER_SUB_IMAGE,
            sabotage_domain::FLIER_BMP_WINDOW
        ),
        (40, 95),
        "窗口上界 40 ＝一枚子图的宽度；窗口本身有 95 字节"
    );
    let mut one = [Flier::default(); FLIER_SLOTS];
    one[0] = p309_at(&frag, 2, 2, 3, 1, 0, 0x20);
    let win = sabotage_domain::flier_art::flier_bitmaps(&one);
    assert_eq!(
        win[0][32..40],
        [0x00, 0x00, 0x11, 0x04, 0x00, 0x60, 0x7f, 0x03],
        "`st 2 pix 3` 子图自己的尾巴（32..40）"
    );
    assert_eq!(
        win[0][40..48],
        [0x00, 0x00, 0x7c, 0x0f, 0x00, 0x00, 0x04, 0x00],
        "同一枚精灵 40 之后的字节——仍是图上的字节，不是 erased-code 的 `$FF`"
    );
    assert!(
        win[0][40..].iter().any(|&byte| byte != 0xff),
        "40 之后没有整体落到 `$FF` 填充"
    );
    // 子图步长恰是 40（`FLIER_BMP_OFF_TABLE` 相邻两项差 `0x28`）⇒ 把姿态的 `x_pixel` 拧一格，
    // 整张窗口正好平移 40 字节：`offset >= 40` 那一步读的是**同一状态块里下一张子图**的字节。
    let off = sabotage_domain::flier_art::FLIER_BMP_OFF_TABLE;
    assert!(
        off.windows(2)
            .all(|pair| u16::from(pair[1]) - u16::from(pair[0]) == 40),
        "`FLIER_BMP_OFF_TABLE` 的子图步长恒 40：{off:?}"
    );
    for pix in 0..=5u8 {
        let mut duo = [Flier::default(); FLIER_SLOTS];
        duo[0] = p309_at(&frag, 2, 2, pix, 1, 0, 0x20);
        duo[1] = p309_at(&frag, 2, 2, pix + 1, 1, 0, 0x20);
        let w = sabotage_domain::flier_art::flier_bitmaps(&duo);
        assert_eq!(
            w[0][40..],
            w[1][..55],
            "x_pixel {pix} 的窗口 40 之后 ≡ x_pixel {} 的窗口头 55 字节\
             ——越过 40 就是另一张姿态图的字节",
            pix + 1
        );
    }
    // 旁边有没有别的精灵与这段字节无关：窗口只由这一枚的 `(old_status, old_x_pixel)` 解析。
    let mut pair = [Flier::default(); FLIER_SLOTS];
    pair[0] = p309_at(&frag, 2, 2, 3, 1, 0, 0x20);
    pair[1] = p309_at(&frag, 2, 2, 3, 1, 0, 0x20);
    let twin = sabotage_domain::flier_art::flier_bitmaps(&pair);
    assert_eq!(twin[0], twin[1], "同姿态的两枚精灵窗口逐字节相同");

    // ---- 本板首列哑 ⇒ `dy +4..=+9` 六行只剩一步、只问首列 ⇒ 整行哑。 ----
    assert_eq!(
        (bits[0] & 0x7f, bits[1] & 0x7f),
        (0, 0),
        "set 3 fine 0 的片段首列（字节 0/1）掩码后全空：[{bits:02x?}]"
    );
    for dy in 4i16..=9 {
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    let w = p312_sweep_cell(&frag, &bits, status, pix, dy, xdiff);
                    assert_eq!(w.asks.len(), 1, "dy {dy:+}：只剩一步");
                    assert_eq!(
                        (w.asks[0].first_frag, w.asks[0].second_frag),
                        (0, 1),
                        "dy {dy:+} st {status} pix {pix} xdiff {xdiff:+}：只问片段首列"
                    );
                    assert!(
                        w.answered.is_none(),
                        "dy {dy:+} st {status} pix {pix} xdiff {xdiff:+}：首列哑 ⇒ 这一格不答"
                    );
                }
            }
        }
    }

    // ---- 换图重问：能答的图形恰是首列亮着的那 13 张。 ----
    let mut lit_first = Vec::new();
    let mut answering = Vec::new();
    let mut cells = 0usize;
    let mut bytes = std::collections::BTreeSet::new();
    let mut low = i16::MAX;
    let mut high = i16::MIN;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let art = shrapnel_bitmap(set, fine);
            if (art[0] | art[1]) & 0x7f != 0 {
                lit_first.push((set, fine));
            }
            for dy in 4i16..=9 {
                for status in [2u8, 4] {
                    for pix in 0u8..=6 {
                        for xdiff in [-1i8, 0, 1, 2, 3] {
                            let w = p312_sweep_cell(&frag, &art, status, pix, dy, xdiff);
                            if let Some(hit) = &w.answered {
                                if !answering.contains(&(set, fine)) {
                                    answering.push((set, fine));
                                }
                                cells += 1;
                                bytes.insert(hit.frag);
                                low = low.min(hit.index);
                                high = high.max(hit.index);
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        lit_first,
        vec![
            (4, 0),
            (4, 1),
            (5, 0),
            (5, 1),
            (5, 2),
            (5, 4),
            (6, 0),
            (6, 1),
            (6, 2),
            (6, 3),
            (6, 4),
            (6, 5),
            (6, 6),
        ],
        "49 张片段图形里首列（字节 0/1）亮着的 13 张"
    );
    assert_eq!(
        answering, lit_first,
        "六行上能答的图形 ≡ 首列亮着的图形——六行的答与哑**只由首列决定**"
    );
    assert_eq!(cells, 2258, "六行 × 70 格 × 13 张图里会答的格数");
    assert_eq!(
        bytes.into_iter().collect::<Vec<_>>(),
        vec![0, 1],
        "答话只可能落在片段首列那两个字节上"
    );
    assert_eq!(
        (low, high),
        (39, 94),
        "答话的窗口下标跨到子图之外：最深一问正落在 95 字节窗口的最后一字节上"
    );
}

/// P312 证人三：正窗支在**真板**上的谱（set 3、fine 0、`st 2 pix 3 xdiff 0`）——
/// `dy +1`／`+3` 当帧退役（一尾十二发全 ahead、分 4→9、游标 `$0D`、三帧 RNG 走花过钱的链），
/// `dy +2` 与 `+7/+8/+9` 三帧逐字段等于没摆（RNG／墨账／十四槽／分／游标全同），
/// `+4/+5/+6` 在第三／二／三帧才响。★响帧的先后**与行距不成单调关系**，
/// 而逐帧间距轨迹显示精灵每帧都在追上来——哪一帧响由那一次的字节对齐决定，不由行距决定。
#[test]
fn the_positive_rows_fire_on_the_board_in_no_monotonic_order() {
    let empty = p310_frames(3, 0, None, 3);
    assert_eq!(
        empty.iter().map(|r| r.rng).collect::<Vec<_>>(),
        vec![0xcc5f, 0xf57a, 0x1e95],
        "空板（set 3、fine 0）三帧 RNG"
    );
    assert_eq!(
        empty.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
        vec![20, 36, 43],
        "空板三帧墨数"
    );
    let quiet_frame = |rows: &[P310Frame], i: usize, what: String| {
        assert_eq!(
            (
                rows[i].report.hit_tails,
                rows[i].report.frag_attempts,
                rows[i].report.frags
            ),
            (0, 0, 0),
            "{what} 帧 {i}：开不了尾"
        );
        assert_eq!(rows[i].rng, empty[i].rng, "{what} 帧 {i}：RNG 与空板同");
        assert_eq!(
            rows[i].ink, empty[i].ink,
            "{what} 帧 {i}：墨账与空板逐字节相同"
        );
        assert_eq!(
            rows[i].slots, empty[i].slots,
            "{what} 帧 {i}：十四槽逐字节相同"
        );
        assert_eq!(rows[i].score, empty[i].score, "{what} 帧 {i}：分恒 4");
        assert_eq!(
            rows[i].cursor, empty[i].cursor,
            "{what} 帧 {i}：游标恒 `$01`"
        );
    };
    let fire_frames = |rows: &[P310Frame]| -> Vec<usize> {
        rows.iter()
            .enumerate()
            .filter(|(_, r)| r.report.hit_tails == 1)
            .map(|(i, _)| i)
            .collect()
    };

    let rows: Vec<Vec<P310Frame>> = (1i16..=9)
        .map(|dy| p310_frames(3, 0, Some((2, 3, dy, 0, 0x20)), 3))
        .collect();
    assert_eq!(
        rows.iter().map(|row| fire_frames(row.as_slice())).collect::<Vec<_>>(),
        vec![
            vec![0],
            vec![],
            vec![0],
            vec![2],
            vec![1],
            vec![2],
            vec![],
            vec![],
            vec![],
        ],
        "`st 2 pix 3 xdiff 0` 沿 `dy +1..=+9` 的响帧序号：+1/+3 当帧、+4/+5/+6 拖到第三/第二/第三帧、\
         +2 与 +7/+8/+9 三帧全哑——响在哪一帧与行距不成单调关系"
    );

    // ---- 哑的九行里取五行：逐字段等于没摆，且那一枚原样活着。 ----
    for (dy, alive) in [(2i16, 2u8), (7, 2), (8, 2), (9, 2)] {
        let row = &rows[usize::try_from(dy - 1).expect("行号")];
        for i in 0..3 {
            quiet_frame(row, i, format!("dy {dy:+}"));
        }
        assert_eq!(
            row[0].fliers[0].status, alive,
            "dy {dy:+}：那一枚三帧都活着"
        );
    }

    // ---- 当帧退役的两行：一尾十二发全 ahead、分 9、游标 `$0D`、退役在自家镜像格。 ----
    for (dy, mirror) in [(1i16, 17u8), (3, 15)] {
        let row = &rows[usize::try_from(dy - 1).expect("行号")];
        assert_eq!(
            (
                row[0].report.hit_tails,
                row[0].report.frag_attempts,
                row[0].report.frags,
                row[0].report.frags_ahead,
                row[0].report.frags_self,
                row[0].report.frags_behind,
                row[0].report.frags_overwritten,
            ),
            (1, 12, 12, 12, 0, 0, 12),
            "dy {dy:+}：当帧一尾十二发全 ahead"
        );
        assert_eq!(row[0].score.lo, 9, "dy {dy:+}：分 4 → 9");
        assert_eq!(row[0].cursor, 0x0d, "dy {dy:+}：游标 `$0D`");
        assert_eq!(
            row.iter().map(|r| r.rng).collect::<Vec<_>>(),
            vec![0x8620, 0xaf3b, 0xd856],
            "dy {dy:+}：三帧 RNG 走花过钱的那条链"
        );
        assert_eq!(
            row.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
            vec![37, 30, 31],
            "dy {dy:+}：三帧墨数"
        );
        assert_eq!(row[0].fliers[0].status, 0, "dy {dy:+}：那一枚当帧退役");
        assert_eq!(
            (
                row[0].fliers[0].old_y,
                row[0].fliers[0].old_x_column,
                row[0].fliers[0].old_x_pixel,
            ),
            (mirror, 5, 3),
            "dy {dy:+}：退役在自己的镜像格"
        );
    }

    // ---- 拖到账的三行：哑帧逐字节等于空板，响帧各有自己的具名读数。 ----
    for (dy, fire, cursor, rng, ink, mirror) in [
        (4i16, 2usize, 0x02u8, 0x7754u16, 48usize, 14u8),
        (5, 1, 0x03, 0x4e2f, 52, 13),
        (6, 2, 0x02, 0x7754, 50, 12),
    ] {
        let row = &rows[usize::try_from(dy - 1).expect("行号")];
        for i in 0..fire {
            quiet_frame(row, i, format!("dy {dy:+}"));
        }
        assert_eq!(
            (
                row[fire].report.hit_tails,
                row[fire].report.frag_attempts,
                row[fire].report.frags,
                row[fire].report.frags_ahead,
                row[fire].report.frags_overwritten,
            ),
            (1, 14, 13, 13, 13),
            "dy {dy:+}：响在帧 {fire}，一尾十四发里十三发 ahead"
        );
        assert_eq!(row[fire].score.lo, 9, "dy {dy:+}：分 4 → 9");
        assert_eq!(row[fire].cursor, cursor, "dy {dy:+}：游标 {cursor:#04x}");
        assert_eq!(row[fire].rng, rng, "dy {dy:+}：响帧 RNG {rng:#06x}");
        assert_eq!(row[fire].ink.len(), ink, "dy {dy:+}：响帧墨数 {ink}");
        assert_eq!(row[fire].fliers[0].status, 0, "dy {dy:+}：响那一帧退役");
        assert_eq!(
            (
                row[fire].fliers[0].old_y,
                row[fire].fliers[0].old_x_column,
                row[fire].fliers[0].old_x_pixel,
            ),
            (mirror, 5, 3),
            "dy {dy:+}：退役在镜像格 y {mirror}"
        );
        if fire + 1 < 3 {
            // 响过之后账已经花掉：余波帧与空板**不同**（分数停在 9，链换了分支）。
            assert_eq!(
                row[fire + 1].score.lo,
                9,
                "dy {dy:+} 帧 {}:分停在 9",
                fire + 1
            );
            assert_ne!(
                row[fire + 1].rng,
                empty[fire + 1].rng,
                "dy {dy:+} 帧 {}:响过之后 RNG 换了分支",
                fire + 1
            );
            assert_ne!(
                row[fire + 1].ink,
                empty[fire + 1].ink,
                "dy {dy:+} 帧 {}:响过之后墨账不同",
                fire + 1
            );
        }
    }

    // ---- `dy +5` 的余波帧具名读数（响过之后账已花掉，链换分支）。 ----
    assert_eq!(
        (
            rows[4][2].rng,
            rows[4][2].cursor,
            rows[4][2].score.lo,
            rows[4][2].ink.len()
        ),
        (0x774a, 0x03, 9, 29),
        "dy +5 第三帧：响过之后游标留在 `$03`、分留在 9、RNG 走 `{:#06x}`",
        0x774a
    );

    // ---- 换姿态：同一条正窗支上响帧与色阶都换谱。 ----
    for (st, pix, dy, xdiff, ink, mirror) in [
        (2u8, 4u8, 3i16, 2i8, vec![20usize, 36, 51], (15u8, 3u8, 4u8)),
        (4, 4, 3, 2, vec![20, 45, 26], (15, 3, 4)),
        (4, 6, 2, 1, vec![29, 27, 30], (16, 4, 6)),
    ] {
        let row = p310_frames(3, 0, Some((st, pix, dy, xdiff, 0x20)), 3);
        assert_eq!(
            row.iter().map(|r| r.ink.len()).collect::<Vec<_>>(),
            ink,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：三帧墨数"
        );
        let fired = fire_frames(&row);
        assert_eq!(
            fired.len(),
            1,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：三帧里恰响一帧"
        );
        let i = fired[0];
        assert_eq!(
            row[i].fliers[0].status, 0,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：响帧退役"
        );
        assert_eq!(
            (
                row[i].fliers[0].old_y,
                row[i].fliers[0].old_x_column,
                row[i].fliers[0].old_x_pixel,
            ),
            mirror,
            "st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}：退役格"
        );
    }

    // ---- 逐帧间距轨迹：精灵每帧在追上来，所以"哪一帧响"不是行距的单调函数。 ----
    for (dy, gaps) in [
        (1i16, vec![-1i8, -2, -3]),
        (4, vec![2, 1, 0]),
        (5, vec![3, 3, 3]),
        (6, vec![4, 3, 2]),
        (7, vec![5, 4, 3]),
    ] {
        let row = &rows[usize::try_from(dy - 1).expect("行号")];
        assert_eq!(
            row.iter()
                .map(|r| r.slots[0].y.wrapping_sub(r.fliers[0].old_y) as i8)
                .collect::<Vec<_>>(),
            gaps,
            "dy {dy:+}：帧后间距（片段 `y` 减镜像 `old_y`）"
        );
    }
}

// ---------------------------------------------------------------------------
// P313：**第二测（奇数字节）那条阶梯**——在"偶数列空、奇数列亮"的那类片段图形
// （fine 5 一族）上，答话只可能出自第二测，于是 `offset != 3` 那道右边缘门第一次
// 成了沉默的**唯一**因由；顺带把两枚循环上界在**负窗支**上谁先到问干净
// （P311 排队 (2)(3) 与 P312 排队 (5) 的负窗支那一半）。
// ---------------------------------------------------------------------------

/// P313 探针：49 张片段图形按"偶数列亮／奇数列亮"分四类，各列出名单。
#[test]
#[ignore = "P313 probe: which fragment art can answer on which of the two tests"]
fn probe_p313_parity_census() {
    let mut only_first = Vec::new();
    let mut only_second = Vec::new();
    let mut both = Vec::new();
    let mut neither = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            let ev: Vec<u8> = (0..5).map(|k| bits[2 * k] & 0x7f).collect();
            let od: Vec<u8> = (0..5).map(|k| bits[2 * k + 1] & 0x7f).collect();
            let cls = match (ev.iter().any(|&b| b != 0), od.iter().any(|&b| b != 0)) {
                (true, false) => {
                    only_first.push((set, fine));
                    "只首测能答"
                }
                (false, true) => {
                    only_second.push((set, fine));
                    "只第二测能答"
                }
                (true, true) => {
                    both.push((set, fine));
                    "两测都能答"
                }
                (false, false) => {
                    neither.push((set, fine));
                    "全哑"
                }
            };
            println!(
                "set {set} fine {fine}：偶 {:02x?} 奇 {:02x?} ⇒ {cls}",
                ev, od
            );
        }
    }
    println!("只首测 {} 张：{:?}", only_first.len(), only_first);
    println!("只第二测 {} 张：{:?}", only_second.len(), only_second);
    println!("两测都能 {} 张：{:?}", both.len(), both);
    println!("全哑 {} 张：{:?}", neither.len(), neither);
}

/// P313 探针：fine 5 上两支（`dy -4..=+9`）的答话谱，按"第几测"归因；外加暗片段下
/// 每一步两次读落在哪个片段字节／哪个窗口下标。
#[test]
#[ignore = "P313 probe: the odd-byte ladder and which test answers on fine 5"]
fn probe_p313_odd_ladder() {
    let (_probe, frag, _bits) = p307_base();
    let art = shrapnel_bitmap(3, 5);
    let ev: Vec<u8> = (0..5).map(|k| art[2 * k] & 0x7f).collect();
    let od: Vec<u8> = (0..5).map(|k| art[2 * k + 1] & 0x7f).collect();
    println!("set 3 fine 5 片段 [{art:02x?}]｜偶 {ev:02x?} 奇 {od:02x?}");
    let mut by_test = [0usize; 2];
    for dy in -4i16..=9 {
        let mut line = format!("dy {dy:+}：");
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &art, 2, 3, dy, xdiff);
            match &w.answered {
                Some(h) => {
                    by_test[usize::from(h.test)] += 1;
                    line.push_str(&format!(
                        " off{}→t{}步{}片{}窗{} ｜",
                        w.offset, h.test, h.step, h.frag, h.index
                    ));
                }
                None => line.push_str(&format!(" off{}哑 ｜", w.offset)),
            }
        }
        println!("{line}");
    }
    println!("答话按测计数：首测 {} 第二测 {}", by_test[0], by_test[1]);
    println!("---- 暗片段下每一步两次读的坐标 ----");
    for dy in [-4i16, -2, -1, 0, 2, 5] {
        let w = p312_sweep_cell(&frag, &[0x80u8; 10], 2, 3, dy, 0);
        println!(
            "dy {dy:+}：xrow {} yrow {} offset {} 步数 {} 片段界 {:?} 窗口界 {:?}",
            w.xrow,
            w.yrow,
            w.offset,
            w.asks.len(),
            w.stopped_by_fragment,
            w.stopped_by_window
        );
        for a in &w.asks {
            println!(
                "   步 {}：首测 片{:>2} 窗{:>2} 门{:?} ｜ 第二测 片{:>2} 窗{:>2} 门{:?}",
                a.step,
                a.first_frag,
                a.first_index,
                a.first_ran,
                a.second_frag,
                a.second_index,
                a.second_ran
            );
        }
    }
}

/// P313 探针：**负窗支**上两枚上界谁先到（暗片段，`dy -4..-1` × `xdiff -1..=+3`）。
#[test]
#[ignore = "P313 probe: which sweep ceiling bites first on the negative branch"]
fn probe_p313_negative_ceilings() {
    let (_probe, frag, _bits) = p307_base();
    let dark = [0x80u8; 10];
    let mut table = Vec::new();
    for dy in -4i16..=-1 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let ender = match (w.stopped_by_fragment, w.stopped_by_window) {
                (true, true) => 'B',
                (true, false) => 'F',
                (false, true) => 'W',
                (false, false) => panic!("循环必然结束在某一枚上界上"),
            };
            for a in &w.asks {
                assert_eq!(a.first_ran, w.offset >= 0, "首测的门");
                assert_eq!(a.second_ran, w.offset != 3, "第二测的门");
            }
            table.push((
                i16::from(w.xrow),
                i16::from(w.yrow),
                w.offset,
                i16::try_from(w.asks.len()).expect("步数在 i16 内"),
                ender,
            ));
        }
    }
    for row in &table {
        println!(
            "xrow {} yrow {} offset {:>2} 步 {} 止于 '{}'（公式 5 - xrow = {}）",
            row.0,
            row.1,
            row.2,
            row.3,
            row.4,
            5 - row.0
        );
    }
    println!(
        "负窗支 20 格：止于片段界 {}／窗口界 {}／两界同至 {}",
        table.iter().filter(|r| r.4 == 'F').count(),
        table.iter().filter(|r| r.4 == 'W').count(),
        table.iter().filter(|r| r.4 == 'B').count()
    );
    println!(
        "负窗支 offset 谱：{:?}",
        table.iter().map(|r| r.2).collect::<Vec<_>>()
    );
}

/// P313 探针：三类图形（只第二测／只首测／两测）上，`offset == 3` 那一列与邻列的
/// 答话格数（每格 14 枚姿态）。
#[test]
#[ignore = "P313 probe: the right-edge gate as the only cause of silence"]
fn probe_p313_gate_three_silence() {
    let (_probe, frag, _bits) = p307_base();
    for &(set, fine) in &[(3u8, 5u8), (3u8, 0u8), (5u8, 5u8)] {
        let art = shrapnel_bitmap(set, fine);
        let ev: Vec<u8> = (0..5).map(|k| art[2 * k] & 0x7f).collect();
        let od: Vec<u8> = (0..5).map(|k| art[2 * k + 1] & 0x7f).collect();
        println!("=== set {set} fine {fine} [{art:02x?}]｜偶 {ev:02x?} 奇 {od:02x?}");
        for dy in -4i16..=9 {
            let mut line = format!("dy {dy:+}：");
            for xdiff in [-1i8, 0, 1, 2, 3] {
                let mut answering = 0usize;
                let mut offset = 0i16;
                let mut tests = [0usize; 2];
                for status in [2u8, 4] {
                    for pix in 0u8..=6 {
                        let w = p312_sweep_cell(&frag, &art, status, pix, dy, xdiff);
                        offset = w.offset;
                        if let Some(h) = &w.answered {
                            answering += 1;
                            tests[usize::from(h.test)] += 1;
                        }
                    }
                }
                line.push_str(&format!(
                    " off{offset:+}:{answering:2}(首{}/二{}) ｜",
                    tests[0], tests[1]
                ));
            }
            println!("{line}");
        }
    }
}

/// P313 探针：每一步两次读的**奇偶配对**——片段字节奇偶 × 窗口下标奇偶，随
/// `offset` 的奇偶怎么换。
#[test]
#[ignore = "P313 probe: parity pairing between fragment byte and window index"]
fn probe_p313_parity_pairing() {
    let (_probe, frag, _bits) = p307_base();
    let dark = [0x80u8; 10];
    let mut seen: BTreeSet<(i16, usize, i16, usize, i16)> = BTreeSet::new();
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            for a in &w.asks {
                seen.insert((
                    w.offset.rem_euclid(2),
                    a.first_frag % 2,
                    a.first_index.rem_euclid(2),
                    a.second_frag % 2,
                    a.second_index.rem_euclid(2),
                ));
            }
        }
    }
    for row in &seen {
        println!(
            "offset 奇偶 {}：首测（片段奇偶 {}，窗口奇偶 {}）第二测（片段奇偶 {}，窗口奇偶 {}）",
            row.0, row.1, row.2, row.3, row.4
        );
    }
    println!("不同的奇偶配对共 {} 种", seen.len());
}

/// P313 探针：fine 5 板上的机器级——第二测答话的那几格当帧发生什么，`offset == 3`
/// 那一列是否等于没摆。
#[test]
#[ignore = "P313 probe: machine-level reads on the odd-byte-only art"]
fn probe_p313_odd_machine() {
    let empty = p310_frames(3, 5, None, 3);
    let show = |tag: String, rows: &[P310Frame]| {
        let mut line = format!("{tag}：");
        for r in rows {
            line.push_str(&format!(
                "尾{}/试{}/片{} 前{}自{}后{}覆{}｜分 {} 游标 {:#04x} rng {:#06x} 墨{:>3}｜枚 st {:#04x} 镜(y {}, col {}, pix {:#04x}) ｜",
                r.report.hit_tails,
                r.report.frag_attempts,
                r.report.frags,
                r.report.frags_ahead,
                r.report.frags_self,
                r.report.frags_behind,
                r.report.frags_overwritten,
                r.score.lo,
                r.cursor,
                r.rng,
                r.ink.len(),
                r.fliers[0].status,
                r.fliers[0].old_y,
                r.fliers[0].old_x_column,
                r.fliers[0].old_x_pixel,
            ));
        }
        println!("{line}");
    };
    show("空板 set 3 fine 5".to_string(), &empty);
    for (st, pix, dy, xdiff) in [
        (2u8, 3u8, 0i16, 2i8),
        (2, 3, 0, 3),
        (2, 3, -1, 0),
        (2, 3, -1, 3),
        (2, 3, 1, 3),
        (2, 3, -4, 0),
        (4, 4, -2, 1),
    ] {
        let rows = p310_frames(3, 5, Some((st, pix, dy, xdiff, 0x20)), 3);
        show(
            format!("st {st} pix {pix} dy {dy:+} xdiff {xdiff:+}"),
            &rows,
        );
    }
}

/// P313 工装：一张片段图形在 14 行（`dy -4..=+9`）× 5 列（`xdiff -1..=+3`）上，
/// 每格 14 枚姿态（`st ∈ {2,4}` × 槽 `0..=6`）里有多少格会答，按**第几测**分开数。
type P313Cell = (usize, usize);

fn p313_test_census(frag: &Shrapnel, bits: &[u8; 10]) -> [[P313Cell; 5]; 14] {
    let mut grid = [[(0usize, 0usize); 5]; 14];
    for (row, dy) in (-4i16..=9).enumerate() {
        for (col, xdiff) in [-1i8, 0, 1, 2, 3].iter().enumerate() {
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    if let Some(hit) = p312_sweep_cell(frag, bits, status, pix, dy, *xdiff).answered
                    {
                        let cell = &mut grid[row][col];
                        cell.0 += usize::from(hit.test == 0);
                        cell.1 += usize::from(hit.test == 1);
                    }
                }
            }
        }
    }
    grid
}

/// P313 证人一：**第二测走的是奇数那条阶梯**，而"哪一列亮"决定了哪一测有声。
///
/// 每一步的两次读落在**相邻**的两个片段字节上（`2 * (xrow + step)` 与它 `+ 1`），
/// 窗口那一侧同一步只差一格（`offset + 4 * step` 与 `+ 1`）⇒ 片段那侧的奇偶由**测**
/// 决定，窗口那侧的奇偶由**测与 offset** 一起决定：`offset` 偶 ⇒（偶片段×偶窗，奇片段×奇窗），
/// `offset` 奇 ⇒ 两者互换，全场只有这两种配对。
///
/// 图形自己按奇偶分成四类（49 张：全哑 7／只首测 16／只第二测 11／两测都能 15），
/// 于是在 set 3 fine 5 这种"偶数列全空"的图上**答话只出自第二测**（14 行 × 5 列 × 14 枚
/// 姿态＝980 格里首测 0 格、第二测 233 格）；P311 那条阶梯律（行距把阶梯往前推 `2 * xrow`
/// 字节）在这里换到奇数列上复现：`dy -1/-2/-3` 的 `xdiff 0` 那一列答在片段 **3/5/7**，
/// 窗口下标恒 1。
#[test]
fn the_second_test_walks_the_odd_ladder_and_only_odd_columns_can_answer() {
    let (_probe, frag, _bits) = p307_base();
    let dark = [0x80u8; 10];

    // ---- 49 张图形按"偶数列／奇数列"分四类。 ----
    let mut only_first: Vec<(u8, u8)> = Vec::new();
    let mut only_second: Vec<(u8, u8)> = Vec::new();
    let mut both: Vec<(u8, u8)> = Vec::new();
    let mut neither: Vec<(u8, u8)> = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let art = shrapnel_bitmap(set, fine);
            let even_lit = (0..5).any(|k| art[2 * k] & 0x7f != 0);
            let odd_lit = (0..5).any(|k| art[2 * k + 1] & 0x7f != 0);
            match (even_lit, odd_lit) {
                (true, false) => only_first.push((set, fine)),
                (false, true) => only_second.push((set, fine)),
                (true, true) => both.push((set, fine)),
                (false, false) => neither.push((set, fine)),
            }
        }
    }
    assert_eq!(
        neither,
        vec![(0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)],
        "全哑的七张恰是 set 0（第一个片段集十个字节全 `$80`）"
    );
    assert_eq!(
        only_first,
        vec![
            (1, 0),
            (1, 1),
            (1, 2),
            (1, 3),
            (2, 0),
            (2, 1),
            (2, 2),
            (2, 3),
            (3, 0),
            (3, 1),
            (4, 0),
            (4, 1),
            (5, 0),
            (5, 1),
            (6, 0),
            (6, 1)
        ],
        "只有偶数列亮着的 16 张：这些图形上第二测永远读空列"
    );
    assert_eq!(
        only_second,
        vec![
            (1, 4),
            (1, 5),
            (1, 6),
            (2, 4),
            (2, 5),
            (2, 6),
            (3, 5),
            (3, 6),
            (4, 6),
            (5, 6),
            (6, 6)
        ],
        "只有奇数列亮着的 11 张：这些图形上首测永远读空列"
    );
    assert_eq!(both.len(), 15, "两测都能答的 15 张");

    // ---- 恒等式：两次读在相邻片段字节与相邻窗口字节上，起点是 `2 * xrow`。 ----
    let mut pairings: BTreeSet<(i16, usize, i16, usize, i16)> = BTreeSet::new();
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let xrow = i16::from(w.xrow);
            for ask in &w.asks {
                assert_eq!(
                    (ask.first_frag, ask.second_frag),
                    (
                        usize::try_from(2 * (xrow + ask.step)).expect("片段字节下标非负"),
                        usize::try_from(2 * (xrow + ask.step) + 1).expect("片段字节下标非负")
                    ),
                    "dy {dy:+} xdiff {xdiff:+} 步 {}：阶梯是 `2 * (xrow + step)` 与它 +1",
                    ask.step
                );
                assert_eq!(
                    (ask.first_index, ask.second_index),
                    (w.offset + 4 * ask.step, w.offset + 4 * ask.step + 1),
                    "dy {dy:+} xdiff {xdiff:+} 步 {}：窗口那一侧同一步只差一格",
                    ask.step
                );
                pairings.insert((
                    w.offset.rem_euclid(2),
                    ask.first_frag % 2,
                    ask.first_index.rem_euclid(2),
                    ask.second_frag % 2,
                    ask.second_index.rem_euclid(2),
                ));
            }
        }
    }
    assert_eq!(
        pairings.into_iter().collect::<Vec<_>>(),
        vec![(0, 0, 0, 1, 1), (1, 0, 1, 1, 0)],
        "全场只有两种奇偶配对：`offset` 偶 ⇒（偶片段×偶窗）（奇片段×奇窗）；`offset` 奇 ⇒ 窗口侧互换"
    );

    // ---- fine 5（只第二测能答）：14 行 × 5 列的答话谱，首测恒 0。 ----
    let census = p313_test_census(&frag, &shrapnel_bitmap(3, 5));
    let zero = (0usize, 0usize);
    let expect: [[P313Cell; 5]; 14] = [
        [zero, zero, zero, zero, zero],
        [(0, 2), (0, 8), (0, 8), (0, 3), zero],
        [(0, 2), (0, 8), (0, 9), (0, 4), zero],
        [(0, 2), (0, 8), (0, 9), (0, 4), zero],
        [(0, 4), (0, 11), (0, 11), (0, 7), zero],
        [(0, 14), (0, 9), (0, 6), (0, 14), (0, 14)],
        [(0, 3), (0, 12), (0, 14), (0, 7), (0, 4)],
        [(0, 11), (0, 5), (0, 3), (0, 7), (0, 10)],
        [zero, zero, zero, zero, zero],
        [zero, zero, zero, zero, zero],
        [zero, zero, zero, zero, zero],
        [zero, zero, zero, zero, zero],
        [zero, zero, zero, zero, zero],
        [zero, zero, zero, zero, zero],
    ];
    assert_eq!(
        census, expect,
        "set 3 fine 5 的 14 × 5 答话网格（每格 14 枚姿态，写成（首测／第二测））"
    );
    for cell in census.iter().flatten() {
        assert_eq!(cell.0, 0, "偶数列全空的图形上首测一格也不答");
    }
    assert_eq!(
        census
            .iter()
            .flatten()
            .map(|cell| cell.0 + cell.1)
            .sum::<usize>(),
        233,
        "980 格里会答的 233 格，全在第二测"
    );

    // ---- 三方对照：记录式扫掠 ≡ 生产结论 ≡ P311 工装的归因。 ----
    let art = shrapnel_bitmap(3, 5);
    let mut answered = 0usize;
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let sweep = p312_sweep(&frag, &fliers, &art, &windows);
                    let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &art, &windows);
                    let traced = p311_sweep_trace(&frag, &fliers, &art, &windows, false);
                    assert_eq!(
                        sweep.answered.as_ref().map(|h| (h.slot, h.step, h.frag, h.index)),
                        traced,
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：记录式与 P311 工装归因不同"
                    );
                    assert_eq!(
                        sweep.answered.as_ref().map(|h| h.slot),
                        prod,
                        "st {status} pix {pix} dy {dy:+} xdiff {xdiff:+}：记录式与生产结论不同"
                    );
                    if let Some(hit) = &sweep.answered {
                        answered += 1;
                        assert_eq!(hit.test, 1, "fine 5 上答话只能出自第二测");
                        assert_eq!(hit.frag % 2, 1, "答话的片段字节恒为奇数");
                        assert_eq!(usize::from(hit.slot), 0, "本板只摆一枚，命中的就是槽 0");
                    }
                }
            }
        }
    }
    assert_eq!(answered, 233, "fine 5 上 980 格里会答的格数（全在第二测）");

    // ---- 阶梯的具体读数（`st 2 pix 3`）：负窗支的奇数阶梯由行距推 `2 * xrow`。 ----
    let read = |dy: i16, xdiff: i8| -> Option<(i16, usize, i16)> {
        p312_sweep_cell(&frag, &art, 2, 3, dy, xdiff)
            .answered
            .map(|h| (h.step, h.frag, h.index))
    };
    assert_eq!(
        (read(-1, 0), read(-2, 0), read(-3, 0)),
        (Some((0, 3, 1)), Some((0, 5, 1)), Some((0, 7, 1))),
        "`xdiff 0` 那一列上 `dy -1/-2/-3` 全在**步 0** 答，片段字节 3/5/7、窗口下标恒 1：\
         行距把阶梯往前推 `2 * xrow`，第二测走的是 `2 * xrow + 1`"
    );
    assert_eq!(
        (read(-1, 1), read(-2, 1), read(-3, 1)),
        (Some((0, 3, 2)), Some((0, 5, 2)), Some((0, 7, 2))),
        "`xdiff +1` 那一列同一个阶梯，窗口下标整体 +1（就是 `xdiff` 那一格）"
    );
    assert_eq!(
        read(-4, 0),
        None,
        "`dy -4`（`xrow 4`）只剩一步，第二测只能读片段字节 9——fine 5 那一位是 `$80` ⇒ 哑"
    );
    assert_eq!(
        (read(0, 0), read(0, 1)),
        (Some((2, 5, 9)), Some((1, 3, 6))),
        "正窗支 `dy 0`：首测一路读空偶数列，直到步 2／步 1 才在奇数列上撞上"
    );
    assert_eq!(
        (read(1, -1), read(1, 0), read(1, 2), read(1, 3)),
        (
            Some((1, 3, 14)),
            Some((2, 5, 19)),
            Some((2, 5, 21)),
            Some((1, 3, 18))
        ),
        "`dy +1` 那一行四格答话的归因（`xdiff +1` 那一格本图不答）"
    );
    assert_eq!(
        (read(2, 0), read(2, 1), read(2, 2)),
        (Some((1, 3, 25)), Some((1, 3, 26)), Some((1, 3, 27))),
        "`dy +2`：同一枚精灵在相邻三列上都走在步 1 的片段字节 3 上，只是窗口下标挪一格"
    );
}

/// P313 证人二：**右边缘门 `offset != 3` 在"偶数列全空"的图形上是沉默的唯一因由**。
///
/// 两道门各关一次读：`offset >= 0` 关首测，`offset != 3` 关第二测。P310 在 fine 0（只
/// 首测有声）上量过前一道——那里 `xdiff -1` 在 `offset == -1` 的四行上整列哑；本批换到
/// fine 5（只第二测有声）量后一道——`xdiff +3` 那一列在 `offset == 3` 的四行
/// （`dy -4..=0`）上 **56 格全哑**，而**同一列**在 `offset ∈ {13, 23, 33}` 的行上句句有声
/// ⇒ 门认的是那个**偏移值**，不是最右一列。
/// 对偶的一面也钉死：fine 0 上 `offset == 3` 那列照样答（门关的是不相干的那次读），
/// fine 5 上 `xdiff -1` 那一列照样答（首测被跳过与它无关）。机器级：`dy -1 xdiff +3`
/// 三帧逐字节等于没摆，`dy +1 xdiff +3`（`offset 13`）当帧退役。
#[test]
fn the_right_edge_gate_is_the_only_cause_of_silence_when_even_columns_are_empty() {
    let (_probe, frag, _bits) = p307_base();
    let zero = (0usize, 0usize);

    // ---- fine 5：`offset == 3` 的四行整列哑；同列在 off 13/23/33 上有声。 ----
    let odd_only = p313_test_census(&frag, &shrapnel_bitmap(3, 5));
    for (row, gate) in odd_only[..=4].iter().map(|cells| cells[4]).enumerate() {
        let dy = i16::try_from(row).expect("行号在 i16 内") - 4;
        assert_eq!(
            gate, zero,
            "fine 5 第 {row} 行（dy {dy:+}）：`xdiff +3` ⇒ `offset == 3`，14 枚姿态全哑"
        );
    }
    assert_eq!(
        (odd_only[5][4], odd_only[6][4], odd_only[7][4]),
        ((0, 14), (0, 4), (0, 10)),
        "同一列在 `offset 13/23/33` 上分别答 14/4/10 格——门认的是偏移值，不是列"
    );
    // `offset == -1` 只关首测：fine 5 上 `xdiff -1` 那一列（仅存在于 `dy -4..=0`）全靠第二测出声。
    assert_eq!(
        odd_only[1..=4]
            .iter()
            .map(|cells| cells[0])
            .collect::<Vec<_>>(),
        vec![(0, 2), (0, 2), (0, 2), (0, 4)],
        "`offset == -1` 的另四格（dy -3..=0）在 fine 5 上照样有声——首测那道门与第二测无关"
    );
    // 再往下三行的同一列已经是 `offset 9/19/29`，本就不受首测门管辖。
    assert_eq!(
        odd_only[5..8]
            .iter()
            .map(|cells| cells[0])
            .collect::<Vec<_>>(),
        vec![(0, 14), (0, 3), (0, 11)],
        "`xdiff -1` 那一列在 `dy +1/+2/+3` 上是 `offset 9/19/29`，答 14/3/11 格"
    );

    // ---- fine 0（只首测有声）：同两道门的对偶面。 ----
    let even_only = p313_test_census(&frag, &shrapnel_bitmap(3, 0));
    for cell in even_only.iter().flatten() {
        assert_eq!(cell.1, 0, "偶数列亮、奇数列全空的图形上第二测一格也不答");
    }
    for (row, gate) in even_only[..=4].iter().map(|cells| cells[0]).enumerate() {
        let dy = i16::try_from(row).expect("行号在 i16 内") - 4;
        assert_eq!(
            gate, zero,
            "fine 0 第 {row} 行（dy {dy:+}）：`xdiff -1` ⇒ `offset < 0` ⇒ 首测被跳过，奇数列本来就空 ⇒ 整列哑"
        );
    }
    assert_eq!(
        (even_only[5][0], even_only[6][0], even_only[7][0]),
        ((14, 0), (4, 0), (11, 0)),
        "同一列在 `offset 9/19/29` 上答 14/4/11 格——首测门认的也只是那个负值"
    );
    assert_eq!(
        (
            even_only[1][4],
            even_only[2][4],
            even_only[3][4],
            even_only[4][4]
        ),
        ((2, 0), (2, 0), (2, 0), (4, 0)),
        "fine 0 上 `offset == 3` 那列照样答——`offset != 3` 关的是第二测，这里没人靠它"
    );

    // ---- 两测都能答的图（set 5 fine 5）：两列门各自只吃掉一半。 ----
    let mixed = p313_test_census(&frag, &shrapnel_bitmap(5, 5));
    assert_eq!(
        mixed,
        [
            [(0, 2), (0, 8), (0, 9), (0, 4), zero],
            [(0, 2), (5, 3), (8, 2), (5, 0), zero],
            [(0, 4), (0, 9), (1, 10), (0, 5), zero],
            [(0, 5), (0, 12), (2, 10), (0, 9), zero],
            [(0, 5), (2, 11), (4, 10), (6, 5), zero],
            [(2, 12), (2, 10), (0, 7), (0, 14), (0, 14)],
            [(0, 5), (0, 14), (0, 14), (1, 9), (0, 6)],
            [(0, 11), (0, 5), (0, 5), (0, 9), (0, 10)],
            [zero; 5],
            [zero; 5],
            [zero; 5],
            [zero; 5],
            [zero; 5],
            [zero; 5],
        ],
        "set 5 fine 5：两道门只吃掉各自那一半（`off -1` 四行的首测计数为 0，`off 3` 四行的第二测计数为 0）"
    );
    for (row, gate) in mixed[..=4].iter().map(|cells| cells[4]).enumerate() {
        let dy = i16::try_from(row).expect("行号在 i16 内") - 4;
        assert_eq!(
            gate.1, 0,
            "两测都能答的图上 dy {dy:+}：`offset == 3` 也只吃掉第二测"
        );
    }
    for (row, gate) in mixed[..=4].iter().map(|cells| cells[0]).enumerate() {
        let dy = i16::try_from(row).expect("行号在 i16 内") - 4;
        assert_eq!(
            gate.0, 0,
            "两测都能答的图上 dy {dy:+}：`offset == -1` 也只吃掉首测"
        );
    }

    // ---- 机器级：门的生死在真板上可见。 ----
    let empty = p310_frames(3, 5, None, 3);
    assert_eq!(
        empty.iter().map(|row| row.rng).collect::<Vec<_>>(),
        vec![0xcc5f, 0xf57a, 0x1e95],
        "空板 set 3 fine 5 三帧 RNG"
    );
    assert_eq!(
        empty.iter().map(|row| row.ink.len()).collect::<Vec<_>>(),
        vec![18, 29, 42],
        "空板三帧墨数"
    );
    let quiet = |dy: i16, xdiff: i8, mirror: (u8, u8, u8)| {
        let rows = p310_frames(3, 5, Some((2, 3, dy, xdiff, 0x20)), 3);
        for (frame, row) in rows.iter().enumerate() {
            assert_eq!(
                (
                    row.report.hit_tails,
                    row.report.frag_attempts,
                    row.report.frags
                ),
                (0, 0, 0),
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：开不了尾"
            );
            assert_eq!(
                row.rng, empty[frame].rng,
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：RNG 与空板同"
            );
            assert_eq!(
                row.ink, empty[frame].ink,
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：墨账逐字节同"
            );
            assert_eq!(
                row.slots, empty[frame].slots,
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：十四槽同"
            );
            assert_eq!(
                row.score, empty[frame].score,
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：分恒 4"
            );
            assert_eq!(
                row.cursor, empty[frame].cursor,
                "dy {dy:+} xdiff {xdiff:+} 帧 {frame}：游标恒 `$01`"
            );
            assert_eq!(
                row.fliers[0].status, 2,
                "dy {dy:+} xdiff {xdiff:+}：那一枚三帧都活着"
            );
        }
        assert_eq!(
            (
                rows[0].fliers[0].old_y,
                rows[0].fliers[0].old_x_column,
                rows[0].fliers[0].old_x_pixel,
            ),
            mirror,
            "dy {dy:+} xdiff {xdiff:+}：镜像格"
        );
    };
    // `offset == 3` 的门；`offset == -1` 的首测门；`xrow 4` 的阶梯天花板。
    quiet(-1, 3, (19, 2, 3));
    quiet(0, 3, (18, 2, 3));
    quiet(0, 2, (18, 3, 3));
    quiet(-4, 0, (22, 5, 3));
    let offspec = p310_frames(3, 5, Some((4, 4, -2, 1, 0x20)), 3);
    for (frame, row) in offspec.iter().enumerate() {
        assert_eq!(
            row.rng, empty[frame].rng,
            "st 4 pix 4 dy -2 xdiff +1 帧 {frame}：这一枚姿态不在谱上"
        );
        assert_eq!(row.fliers[0].status, 4, "那一枚三帧都活着");
    }

    // 生死对照：同一列，`offset 3` 哑／`offset 13` 当帧退役。
    let fired = p310_frames(3, 5, Some((2, 3, 1, 3, 0x20)), 3);
    assert_eq!(
        (
            fired[0].report.hit_tails,
            fired[0].report.frag_attempts,
            fired[0].report.frags,
            fired[0].report.frags_ahead,
            fired[0].report.frags_self,
            fired[0].report.frags_behind,
            fired[0].report.frags_overwritten,
        ),
        (1, 12, 12, 12, 0, 0, 12),
        "`dy +1 xdiff +3`（`offset 13`）：当帧一尾十二发全 ahead"
    );
    assert_eq!(fired[0].score.lo, 9, "分 4 → 9");
    assert_eq!(fired[0].cursor, 0x0d, "游标 `$0D`");
    assert_eq!(
        fired.iter().map(|row| row.rng).collect::<Vec<_>>(),
        vec![0x8620, 0xaf3b, 0xd856],
        "三帧 RNG 走花过钱的那条链"
    );
    assert_eq!(
        fired.iter().map(|row| row.ink.len()).collect::<Vec<_>>(),
        vec![45, 31, 35],
        "三帧墨数"
    );
    assert_eq!(fired[0].fliers[0].status, 0, "那一枚当帧退役");
    assert_eq!(
        (
            fired[0].fliers[0].old_y,
            fired[0].fliers[0].old_x_column,
            fired[0].fliers[0].old_x_pixel,
        ),
        (17, 2, 3),
        "退役在自己的镜像格"
    );
    assert_ne!(
        fired[0].ink, empty[0].ink,
        "同一列的门格（`dy -1 xdiff +3`）等于没摆，这一格当帧花钱——门认的是偏移值"
    );

    // 第二测答话在机器级同样兑现（`dy -1 xdiff 0`：步 0 片段字节 3、窗口下标 1）。
    let second = p310_frames(3, 5, Some((2, 3, -1, 0, 0x20)), 3);
    assert_eq!(
        (
            second[0].report.hit_tails,
            second[0].report.frags,
            second[0].report.frags_ahead,
        ),
        (1, 12, 12),
        "`dy -1 xdiff 0`：答话出自**第二测**，机器级照样当帧退役"
    );
    assert_eq!(second[0].score.lo, 9, "分 4 → 9");
    assert_eq!(
        second.iter().map(|row| row.ink.len()).collect::<Vec<_>>(),
        vec![39, 29, 32],
        "三帧墨数"
    );
    assert_eq!(second[0].fliers[0].status, 0, "当帧退役");
}

/// P313 证人三：**负窗支上窗口那枚上界永远轮不到先到**。
///
/// 负窗支（`dy -4..-1`）的 `(xrow, yrow)` 是 `(|dy|, 0)` ⇒ `offset = xdiff ∈ {-1..=3}`，
/// 于是下一步的 `next_offset = offset + 4 * (step + 1)` 最多走到 `3 + 4 * 4 = 19`，离 `40`
/// 还差二十一格；而片段那一侧从 `2 * xrow` 起走，只剩 `5 - xrow` 步 ⇒ **暗片段下 20 格全部
/// 止于片段界**，步数恰是 `5 - |dy|`（1/2/3/4）。P312 在正窗支上证的"两枚上界换人"在这里
/// 根本不存在：那里窗口界先到 35 格、两界同至 4 格，这里 0/0。
/// 天花板落在片段行号上——`dy -4` 只剩一步，只能读片段最后一列（字节 8/9）：fine 5 那两位
/// 都是 `$80` ⇒ 整行 70 格全哑，换 set 5 fine 5（片段字节 9 = `$87`）同一行立刻有 23 格答话，
/// 而其中 `xdiff +3`（`offset == 3`）那一列仍被门整列吃掉。
#[test]
fn the_window_ceiling_never_bites_first_where_rows_come_from_the_fragment_start() {
    let (_probe, frag, _bits) = p307_base();
    let dark = [0x80u8; 10];

    // ---- 暗片段 + 负窗支：20 格的（offset, 步数, 谁止）全表。 ----
    let mut table: Vec<(i16, i16, i16, char)> = Vec::new();
    for dy in -4i16..=-1 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let w = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let ender = match (w.stopped_by_fragment, w.stopped_by_window) {
                (true, true) => 'B',
                (true, false) => 'F',
                (false, true) => 'W',
                (false, false) => panic!("循环必然结束在某一枚上界上"),
            };
            assert_eq!(
                (w.xrow, w.yrow),
                (u8::try_from(dy.unsigned_abs()).expect("行距在 u8 内"), 0),
                "dy {dy:+}：负窗支给的行距是 |dy|，列距恒 0"
            );
            for ask in &w.asks {
                assert!(
                    ask.first_index >= -1 && ask.second_index >= 0,
                    "dy {dy:+} xdiff {xdiff:+}：负窗支最负的读数 {}/{}",
                    ask.first_index,
                    ask.second_index
                );
            }
            table.push((
                i16::from(w.xrow),
                w.offset,
                i16::try_from(w.asks.len()).expect("步数在 i16 内"),
                ender,
            ));
        }
    }
    assert_eq!(
        table,
        vec![
            (4, -1, 1, 'F'),
            (4, 0, 1, 'F'),
            (4, 1, 1, 'F'),
            (4, 2, 1, 'F'),
            (4, 3, 1, 'F'),
            (3, -1, 2, 'F'),
            (3, 0, 2, 'F'),
            (3, 1, 2, 'F'),
            (3, 2, 2, 'F'),
            (3, 3, 2, 'F'),
            (2, -1, 3, 'F'),
            (2, 0, 3, 'F'),
            (2, 1, 3, 'F'),
            (2, 2, 3, 'F'),
            (2, 3, 3, 'F'),
            (1, -1, 4, 'F'),
            (1, 0, 4, 'F'),
            (1, 1, 4, 'F'),
            (1, 2, 4, 'F'),
            (1, 3, 4, 'F'),
        ],
        "负窗支 20 格：（xrow, offset, 步数, 谁止）——**全部止于片段界**"
    );
    assert_eq!(
        table.iter().filter(|row| row.3 == 'F').count(),
        20,
        "止于片段界 20 格"
    );
    assert_eq!(
        table.iter().filter(|row| row.3 == 'W').count(),
        0,
        "窗口界一次也没先到（P312 正窗支上它是 35 格）"
    );
    for (xrow, offset, steps, _) in &table {
        assert_eq!(*steps, 5 - xrow, "xrow {xrow}：步数 = 5 - xrow");
        assert!(
            (-1..=3).contains(offset),
            "负窗支的 offset 只有 -1..=3：{offset}"
        );
        let next = offset + 4 * steps;
        assert!(
            next < 40,
            "就算再走一步，next_offset 也只有 {next}——窗口上界从未先到"
        );
    }

    // ---- 最深的一次读数（`xdiff 0`，暗片段 ⇒ 走满步数）离 40 还差得远。 ----
    let deepest = |dy: i16| -> i16 {
        p312_sweep_cell(&frag, &dark, 2, 3, dy, 0)
            .asks
            .iter()
            .map(|ask| ask.second_index)
            .max()
            .expect("至少一步")
    };
    assert_eq!(
        (deepest(-4), deepest(-3), deepest(-2), deepest(-1)),
        (1, 5, 9, 13),
        "`xdiff 0` 那一列走满步数也只读到窗口第 1/5/9/13 格"
    );

    // ---- 每一步两次读的坐标：`dy -1`（四步）与 `dy -4`（一步）。 ----
    let w = p312_sweep_cell(&frag, &dark, 2, 3, -1, 0);
    assert_eq!(
        w.asks
            .iter()
            .map(|ask| (
                ask.step,
                ask.first_frag,
                ask.first_index,
                ask.second_frag,
                ask.second_index
            ))
            .collect::<Vec<_>>(),
        vec![
            (0, 2, 0, 3, 1),
            (1, 4, 4, 5, 5),
            (2, 6, 8, 7, 9),
            (3, 8, 12, 9, 13),
        ],
        "`dy -1 xdiff 0`：起点 2、每步片段 +2 窗口 +4，最后一步读满片段 8/9"
    );
    let w4 = p312_sweep_cell(&frag, &dark, 2, 3, -4, 0);
    assert_eq!(
        w4.asks
            .iter()
            .map(|ask| (
                ask.step,
                ask.first_frag,
                ask.first_index,
                ask.second_frag,
                ask.second_index
            ))
            .collect::<Vec<_>>(),
        vec![(0, 8, 0, 9, 1)],
        "`dy -4`：只剩一步，只读片段最后一列"
    );
    // 两道门在负窗支上的形状：`offset >= 0` 关首测，`offset != 3` 关第二测。
    for xdiff in [-1i8, 0, 1, 2, 3] {
        let cell = p312_sweep_cell(&frag, &dark, 2, 3, -2, xdiff);
        for ask in &cell.asks {
            assert_eq!(ask.first_ran, cell.offset >= 0, "xdiff {xdiff:+}：首测的门");
            assert_eq!(
                ask.second_ran,
                cell.offset != 3,
                "xdiff {xdiff:+}：第二测的门"
            );
        }
    }

    // ---- 天花板落在片段行号上：换一张最后一列亮着的图，同一列立刻有答。 ----
    assert_eq!(
        shrapnel_bitmap(3, 5)[8] & 0x7f,
        0,
        "fine 5 的片段字节 8 掩码后为空"
    );
    assert_eq!(
        shrapnel_bitmap(3, 5)[9] & 0x7f,
        0,
        "fine 5 的片段字节 9 也是 `$80` ⇒ `dy -4` 整行哑"
    );
    let swap = shrapnel_bitmap(5, 5);
    assert_eq!(swap[9] & 0x7f, 0x07, "set 5 fine 5 的片段字节 9 亮着");
    let mut swapped = [0usize; 5];
    for (col, xdiff) in [-1i8, 0, 1, 2, 3].iter().enumerate() {
        for status in [2u8, 4] {
            for pix in 0u8..=6 {
                let cell = p312_sweep_cell(&frag, &swap, status, pix, -4, *xdiff);
                if let Some(hit) = &cell.answered {
                    swapped[col] += 1;
                    assert_eq!(hit.step, 0, "`dy -4` 只有一步");
                    assert_eq!(hit.frag, 9, "只能答在片段最后一列的奇数那一半");
                    assert_eq!(hit.test, 1, "字节 8 空 ⇒ 只能是第二测");
                }
            }
        }
    }
    assert_eq!(
        swapped,
        [2, 8, 9, 4, 0],
        "set 5 fine 5 上 `dy -4` 那一行按列的答话格数（每列 14 枚姿态）——最右一列被门整列吃掉"
    );
    assert_eq!(
        swapped.iter().sum::<usize>(),
        23,
        "fine 5 上整行 70 格全哑，换成字节 9 亮着的图就有 23 格答话"
    );
    // ---- 生产件对照：负窗支上记录式 ≡ `shrapnel_hits_flier`（本证人也要直接咬得到生产）。 ----
    let mut answering = 0usize;
    for dy in -4i16..=-1 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                    let sweep = p312_sweep(&frag, &fliers, &swap, &windows);
                    let prod =
                        sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &swap, &windows);
                    assert_eq!(
                        sweep.answered.as_ref().map(|hit| hit.slot),
                        prod,
                        "负窗支 dy {dy:+} xdiff {xdiff:+} st {status} pix {pix}：记录式与生产结论不同"
                    );
                    if let Some(hit) = &sweep.answered {
                        answering += 1;
                        assert!(
                            hit.index < 40,
                            "答话的窗口下标 {index} 仍在这一张子图内",
                            index = hit.index
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        answering, 115,
        "负窗支（dy -4..=-1）280 格里会答的格数，全在 `offset -1..=2` 的四列上"
    );

    let same_column: Vec<Option<(i16, usize, i16)>> = [-1i8, 0, 1, 2, 3]
        .iter()
        .map(|&xdiff| {
            p312_sweep_cell(&frag, &swap, 2, 3, -4, xdiff)
                .answered
                .map(|hit| (hit.step, hit.frag, hit.index))
        })
        .collect();
    assert_eq!(
        same_column,
        vec![None, Some((0, 9, 1)), Some((0, 9, 2)), None, None],
        "同一行同一姿态（`st 2 pix 3`）：窗口最前四字节里只有第 1/2 格亮着，于是 `xdiff 0/+1`          两格答在片段字节 9，`xdiff -1/+2` 两格读空，`offset == 3` 那一格连读都不给读"
    );
}

// ---------------------------------------------------------------------------
// P314：扫掠里的**次序**。P313 排队 (1)「"两测都能答"的 15 张图上"首测先答会不会吃掉
// 第二测"只有格数，没有逐格次序归因」与 P313 排队 (5) 里的"异格两枚的槽序 vs 命中次序
// 穷尽"——同一格里那两次读谁先问、早一步与晚一步谁先问，都改不了返回值；唯一有可观察
// 后果的先后是**槽号**（低槽吃掉高槽，另一枚要等下一帧）。
// ---------------------------------------------------------------------------

/// P314 工装：一枚的摆位——`status`、`x_pixel` 格、行差 `dy`、列差 `xdiff`。
type P314Place = (u8, u8, i16, i8);

/// P314 工装：一个带槽号的摆位（本线一律只摆槽 1／槽 2，槽 0 那个位置留给"不摆"）。
type P314SlotPlace = (usize, P314Place);

/// P314 工装：[`shrapnel_hits_flier`] 的逐行克隆（P309 那件的扩展），三个开关——
/// `first`／`second` 各自关掉一测（另一测的字节配对与门一位不动），`last_slot`
/// 撤掉跨槽的提前返回（四枚扫完，记下**最后**命中的那枚）。
fn p314_sweep_variant(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    first: bool,
    second: bool,
    last_slot: bool,
) -> Option<u8> {
    let mut answer: Option<u8> = None;
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let mut frag_byte = usize::from(xrow) * 2;
        let mut step = 0i16;
        loop {
            if first && offset >= 0 {
                let index = (offset + 4 * step) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    if !last_slot {
                        return Some(slot as u8);
                    }
                    answer = Some(slot as u8);
                    break;
                }
            }
            frag_byte += 1;
            if second && offset != 3 {
                let index = (offset + 4 * step + 1) as usize;
                if bits[frag_byte] & 0x7f & window[index] != 0 {
                    if !last_slot {
                        return Some(slot as u8);
                    }
                    answer = Some(slot as u8);
                    break;
                }
            }
            frag_byte += 1;
            let next_offset = offset + 4 * (step + 1);
            if next_offset >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    answer
}

/// P314 工装：**独立算尺**——完全不看那条循环。先把"这一格一共会问到哪些读"用闭式列出来
/// （步数＝`min(max(1, ceil((40 - offset) / 4)), 5 - xrow)`，P312/P313 两张表在这里合成
/// 一条），再逐读问"有没有人答话"。它与生产的 do-while 结构、与两次读的先后、与跨槽的
/// 提前返回**都无关**，因此能当反事实对照用。
fn p314_any_read_answers(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
    first: bool,
    second: bool,
) -> Option<u8> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let window_steps = ((40 - offset) + 3).div_euclid(4).max(1);
        let fragment_steps = 5 - i16::from(xrow);
        let steps = window_steps.min(fragment_steps);
        let start = usize::from(xrow) * 2;
        for step in 0..steps {
            let first_byte = start + 2 * usize::try_from(step).expect("P314 算尺：步数非负");
            let second_byte = first_byte + 1;
            if first
                && offset >= 0
                && bits[first_byte] & 0x7f & window[(offset + 4 * step) as usize] != 0
            {
                return Some(slot as u8);
            }
            if second
                && offset != 3
                && bits[second_byte] & 0x7f & window[(offset + 4 * step + 1) as usize] != 0
            {
                return Some(slot as u8);
            }
        }
    }
    None
}

/// P314 工装：一格（一枚摆在槽 0 的精灵）在四种算尺下的答案。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct P314Cell {
    /// 生产件本体（两支都开＋跨槽提前返回）。
    prod: Option<u8>,
    /// 只开首测。
    first_only: Option<u8>,
    /// 只开第二测。
    second_only: Option<u8>,
    /// 独立算尺（闭式步数＋两支都开）。
    oracle: Option<u8>,
}

/// P314 工装：把一枚精灵（`p309_at` 同形）摆进槽 0，四种算尺各问一遍。
fn p314_cell(
    frag: &Shrapnel,
    bits: &[u8; 10],
    status: u8,
    pix: u8,
    dy: i16,
    xdiff: i8,
) -> P314Cell {
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = p309_at(frag, status, status, pix, dy, xdiff, 0x20);
    let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
    P314Cell {
        prod: sabotage_domain::shrapnel_hits_flier(frag, &fliers, bits, &windows),
        first_only: p314_sweep_variant(frag, &fliers, bits, &windows, true, false, false),
        second_only: p314_sweep_variant(frag, &fliers, bits, &windows, false, true, false),
        oracle: p314_any_read_answers(frag, &fliers, bits, &windows, true, true),
    }
}

/// P314 工装：一张片段图形在 14 行 × 5 列 × 14 枚姿态（980 格）上的**次序普查**——
/// 按"关掉另一测之后这格还答不答"分四类，外加"生产与独立算尺不符"的格数。
/// 四类：`B` 两支都能救（先后吃掉一次读）／`F` 只有首测能救／`S` 只有第二测能救／
/// `N` 都救不了。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct P314Census {
    both: usize,
    only_first: usize,
    only_second: usize,
    neither: usize,
    /// 生产 ≢ 独立算尺 的格数（期望 0）。
    oracle_mismatch: usize,
    /// 生产答话的 `(步, 第几测)` 求和用的两个累加器。
    answered_first: usize,
    answered_second: usize,
    /// 生产答在首测、**同一步**的第二测那一次读也会中的格数（真正的同步步遮挡）。
    same_step_double: usize,
    /// 关掉另一测之后答话**跑到更晚的步**上的格数（跨步遮挡）。
    later_step: usize,
    /// 关掉另一测之后答话反而**跑到更早的步**上的格数——按扫掠的程序序这不可能发生
    /// （被掩掉的那一测只会让扫掠走得更远），本字段是给证人用的反证：期望恒 0。
    earlier_step: usize,
}

/// P314 工装：把片段字节按奇偶**掩掉一半**——只掩字节，不动循环、不动门、不动
/// `frag_byte` 的步进，于是台账里的 `(步, 片段字节, 窗口下标)` 与生产逐字段同源，
/// 只是某一测永远读空。掩偶数＝"只有第二测有声"，掩奇数＝"只有首测有声"。
///
/// 静音用本线一贯的**暗片段字节** `$80`（bit7 置位、低七位清零）：生产的读式是
/// `bits[k] & 0x7f & window[i]`，`$80 & 0x7f == 0` ⇒ 那一测永远读空。★自记：先前写成
/// `*byte |= 0x80`，保留了低七位 ⇒ 对**亮**字节是空操作，三方台账因此完全同值
/// （"遮挡"数恰等于答话数、"跨步"恒 0），这正是不动旋钮的掩码必须**改值**而不是**改标志位**。
fn p314_mask_parity(bits: &[u8; 10], even_to_zero: bool) -> [u8; 10] {
    let mut out = *bits;
    for (index, byte) in out.iter_mut().enumerate() {
        if (index % 2 == 0) == even_to_zero {
            *byte = 0x80;
        }
    }
    out
}

/// P314 工装：一格的三份台账（生产／掩奇数＝只有首测有声／掩偶数＝只有第二测有声）。
#[derive(Debug)]
struct P314Ledgers {
    prod: P312Sweep,
    first_only: P312Sweep,
    second_only: P312Sweep,
}

fn p314_ledgers(
    frag: &Shrapnel,
    bits: &[u8; 10],
    status: u8,
    pix: u8,
    dy: i16,
    xdiff: i8,
) -> P314Ledgers {
    P314Ledgers {
        prod: p312_sweep_cell(frag, bits, status, pix, dy, xdiff),
        first_only: p312_sweep_cell(frag, &p314_mask_parity(bits, false), status, pix, dy, xdiff),
        second_only: p312_sweep_cell(frag, &p314_mask_parity(bits, true), status, pix, dy, xdiff),
    }
}

impl P314Census {
    /// 把"只留另一测"的那次答话按**步**归进遮挡三档（同步／更晚／更早）。
    fn absorb_step(&mut self, other: Option<P312Hit>, answered_step: i16) {
        let Some(other) = other else { return };
        match other.step.cmp(&answered_step) {
            std::cmp::Ordering::Equal => self.same_step_double += 1,
            std::cmp::Ordering::Greater => self.later_step += 1,
            std::cmp::Ordering::Less => self.earlier_step += 1,
        }
    }
}

fn p314_order_census(frag: &Shrapnel, bits: &[u8; 10]) -> P314Census {
    let mut out = P314Census::default();
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    let cell = p314_cell(frag, bits, status, pix, dy, xdiff);
                    match (cell.first_only.is_some(), cell.second_only.is_some()) {
                        (true, true) => out.both += 1,
                        (true, false) => out.only_first += 1,
                        (false, true) => out.only_second += 1,
                        (false, false) => out.neither += 1,
                    }
                    if cell.prod != cell.oracle {
                        out.oracle_mismatch += 1;
                    }
                    let ledgers = p314_ledgers(frag, bits, status, pix, dy, xdiff);
                    let Some(hit) = ledgers.prod.answered else {
                        continue;
                    };
                    if hit.test == 0 {
                        out.answered_first += 1;
                        out.absorb_step(ledgers.second_only.answered, hit.step);
                    } else {
                        out.answered_second += 1;
                        out.absorb_step(ledgers.first_only.answered, hit.step);
                    }
                }
            }
        }
    }
    out
}

/// P314 探针 1：49 张片段图形 × 980 格（14 行 `dy -4..=+9` × 5 列 `xdiff -1..=+3`
/// × 14 枚姿态）的**次序普查**——四类计数、答话按测的分布、"吃掉另一测"的两种形状
/// （同一步／晚一步），外加生产与独立算尺不符的格数（期望恒 0）。
#[test]
#[ignore = "P314 probe: does the order of the two reads ever change the returned answer"]
fn probe_p314_oracle_census() {
    let (_probe, frag, _base) = p307_base();
    let mut sums = [0usize; 6];
    let mut mismatch = 0usize;
    let mut earlier = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            let c = p314_order_census(&frag, &bits);
            mismatch += c.oracle_mismatch;
            sums[0] += c.both;
            sums[1] += c.only_first;
            sums[2] += c.only_second;
            sums[3] += c.neither;
            sums[4] += c.answered_first + c.answered_second;
            sums[5] += c.same_step_double + c.later_step;
            earlier += c.earlier_step;
            println!(
                "set {set} fine {fine}：两支都能救 {:>3}／只首测 {:>3}／只第二测 {:>3}／都救不了 {:>3}｜答首测 {:>3} 答第二测 {:>3}｜同步 {:>3} 更晚 {:>3} 更早 {:>2}｜算尺不符 {}",
                c.both,
                c.only_first,
                c.only_second,
                c.neither,
                c.answered_first,
                c.answered_second,
                c.same_step_double,
                c.later_step,
                c.earlier_step,
                c.oracle_mismatch
            );
        }
    }
    println!(
        "总计 48,020 格：两支 {:>5}／只首测 {:>5}／只第二测 {:>5}／都救不了 {:>5}｜答话 {:>5}｜遮挡（同步＋更晚）{:>5}｜更早 {earlier}｜生产≢算尺 {mismatch}",
        sums[0], sums[1], sums[2], sums[3], sums[4], sums[5]
    );
}

/// P314 探针 2：两张代表图形（`set 6 fine 3` 两支都能／`set 5 fine 5` 只奇数列）上，
/// 70 格（`(st 2 pix 3)`）的三方读数（生产／掩奇＝只有首测有声／掩偶＝只有第二测有声），
/// 外加每一格的三份台账尾条——答在首测时那一步的第二读在台账里的形状。
#[test]
#[ignore = "P314 probe: named cells where masking one test moves the answer"]
fn probe_p314_mask_rows() {
    let (_probe, frag, _base) = p307_base();
    for &(set, fine) in &[(6u8, 3u8), (5u8, 5u8)] {
        let bits = shrapnel_bitmap(set, fine);
        println!("=== set {set} fine {fine} 片段 [{bits:02x?}] ===");
        for dy in -4i16..=9 {
            let mut line = format!("dy {dy:+}：");
            for xdiff in [-1i8, 0, 1, 2, 3] {
                let cell = p314_cell(&frag, &bits, 2, 3, dy, xdiff);
                let say = |o: Option<u8>| match o {
                    Some(s) => format!("槽{s}"),
                    None => "哑".to_string(),
                };
                let offset = if dy < 0 {
                    i16::from(xdiff)
                } else {
                    10 * i16::from(dy as u8) + i16::from(xdiff)
                };
                line.push_str(&format!(
                    " off{offset:>2} 生{} 首{} 二{} 尺{} ｜",
                    say(cell.prod),
                    say(cell.first_only),
                    say(cell.second_only),
                    say(cell.oracle),
                ));
            }
            println!("{line}");
        }
        println!("---- 三方台账尾条（只列两测各自都能答的格）----");
        for dy in -4i16..=9 {
            for xdiff in [-1i8, 0, 1, 2, 3] {
                let ledgers = p314_ledgers(&frag, &bits, 2, 3, dy, xdiff);
                let both =
                    ledgers.prod.answered.is_some() && ledgers.second_only.answered.is_some();
                if !both {
                    continue;
                }
                let tail = |sweep: &P312Sweep| -> String {
                    let last = sweep.asks.last().expect("台账至少有一步");
                    format!(
                        "步{}首(片{}窗{}门{})第二(片{}窗{}门{})",
                        last.step,
                        last.first_frag,
                        last.first_index,
                        last.first_ran,
                        last.second_frag,
                        last.second_index,
                        last.second_ran
                    )
                };
                let hit = |sweep: &P312Sweep| -> String {
                    match &sweep.answered {
                        Some(h) => format!("答步{}测{}片{}窗{}", h.step, h.test, h.frag, h.index),
                        None => "无".to_string(),
                    }
                };
                println!(
                    "dy {dy:+} xdiff {xdiff:+} offset {}：生产 {}｜步 {} 尾[{}]；只有首测 {}｜步 {} 尾[{}]；只有第二测 {}｜步 {} 尾[{}]",
                    ledgers.prod.offset,
                    hit(&ledgers.prod),
                    ledgers.prod.asks.len(),
                    tail(&ledgers.prod),
                    hit(&ledgers.first_only),
                    ledgers.first_only.asks.len(),
                    tail(&ledgers.first_only),
                    hit(&ledgers.second_only),
                    ledgers.second_only.asks.len(),
                    tail(&ledgers.second_only),
                );
            }
        }
    }
}

/// P314 工装：把两枚精灵（各给自己的 `(status, pix, dy, xdiff)`）摆进指定两槽。
fn p314_two_slot_fliers(
    frag: &Shrapnel,
    a: (u8, u8, i16, i8),
    slot_a: usize,
    b: (u8, u8, i16, i8),
    slot_b: usize,
) -> [Flier; FLIER_SLOTS] {
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[slot_a] = p309_at(frag, a.0, a.0, a.1, a.2, a.3, 0x20);
    fliers[slot_b] = p309_at(frag, b.0, b.0, b.1, b.2, b.3, 0x20);
    fliers
}

/// P314 探针 3：两枚都能答时的**槽序 vs 命中次序**——四槽 12 个有序对 × 多种格子对，
/// 生产恒答 `min(slot)`；把两枚换槽 ⇒ 答案跟着槽号翻转；`last_slot` 变体答 `max(slot)`。
/// 同时打出两枚**各自**的命中步（谁早谁晚），看命中次序是否 ever 越过槽序。
#[test]
#[ignore = "P314 probe: two answering fliers — slot order beats hit order"]
fn probe_p314_two_slot_pairs() {
    let (_probe, frag, _base) = p307_base();
    let bits = shrapnel_bitmap(6, 3);
    let mut rows = 0usize;
    let mut min_holds = 0usize;
    let mut last_holds = 0usize;
    let mut hit_order_conflict = 0usize;
    for &(dy_a, xd_a, pix_a, dy_b, xd_b, pix_b) in &[
        (0i16, 0i8, 3u8, 1i16, 0i8, 3u8),
        (0, 0, 3, 2, 1, 4),
        (-1, 0, 3, 0, 1, 3),
        (-2, 1, 2, 3, 2, 5),
        (0, 0, 3, 0, 0, 4),
        (-1, 0, 3, -1, 0, 2),
    ] {
        let a = (2u8, pix_a, dy_a, xd_a);
        let b = (2u8, pix_b, dy_b, xd_b);
        let solo_a = p314_cell(&frag, &bits, a.0, a.1, a.2, a.3);
        let solo_b = p314_cell(&frag, &bits, b.0, b.1, b.2, b.3);
        if solo_a.prod.is_none() || solo_b.prod.is_none() {
            println!("格子对 A{a:?} B{b:?}：有一枚单独就不答，跳过");
            continue;
        }
        let lead_a = p312_sweep_cell(&frag, &bits, a.0, a.1, a.2, a.3)
            .answered
            .expect("A 答话");
        let lead_b = p312_sweep_cell(&frag, &bits, b.0, b.1, b.2, b.3)
            .answered
            .expect("B 答话");
        for slot_a in 0..FLIER_SLOTS {
            for slot_b in 0..FLIER_SLOTS {
                if slot_a == slot_b {
                    continue;
                }
                let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
                let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                let last = p314_sweep_variant(&frag, &fliers, &bits, &windows, true, true, true);
                let first_only =
                    p314_sweep_variant(&frag, &fliers, &bits, &windows, true, false, false);
                let second_only =
                    p314_sweep_variant(&frag, &fliers, &bits, &windows, false, true, false);
                let lo = slot_a.min(slot_b);
                let hi = slot_a.max(slot_b);
                rows += 1;
                min_holds += usize::from(prod == Some(lo as u8));
                last_holds += usize::from(last == Some(hi as u8));
                let earlier_is_a = (lead_a.step, lead_a.test) < (lead_b.step, lead_b.test);
                let answer_follows_hit =
                    prod == Some(if earlier_is_a { slot_a } else { slot_b } as u8);
                hit_order_conflict += usize::from(!answer_follows_hit);
                println!(
                    "A{a:?}(槽{slot_a} 步{}测{}) B{b:?}(槽{slot_b} 步{}测{})：生产 {:?}／last_slot {:?}／只首测 {:?}／只第二测 {:?}｜早的那枚在槽 {}",
                    lead_a.step,
                    lead_a.test,
                    lead_b.step,
                    lead_b.test,
                    prod,
                    last,
                    first_only,
                    second_only,
                    if earlier_is_a { slot_a } else { slot_b }
                );
            }
        }
    }
    println!(
        "共 {rows} 个摆位：生产 == min(slot) {min_holds}／last_slot == max(slot) {last_holds}／生产**不**跟着命中早晚走 {hit_order_conflict}"
    );
}

/// P314 工装：把 `(xrow, yrow, offset)` 换成闭式步数（P312/P313 的两枚上界合成一条）。
fn p314_closed_steps(xrow: u8, offset: i16) -> (i16, i16, i16) {
    let window_steps = ((40 - offset) + 3).div_euclid(4).max(1);
    let fragment_steps = 5 - i16::from(xrow);
    (
        window_steps,
        fragment_steps,
        window_steps.min(fragment_steps),
    )
}

/// P314 探针 4：**步数截断谱**——70 格每格的闭式步数与台账步数对拍，谁那枚上界先换人，
/// 以及撤掉两枚上界之后会不会多答出一格（截断到底有没有吃掉答案）。
#[test]
#[ignore = "P314 probe: the step budget and what the two ceilings truncate"]
fn probe_p314_step_truncation() {
    let (_probe, frag, _base) = p307_base();
    let dark = [0x80u8; 10];
    let mut mismatch = 0usize;
    let mut window_first = 0usize;
    let mut fragment_first = 0usize;
    let mut both_at_once = 0usize;
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            let sweep = p312_sweep_cell(&frag, &dark, 2, 3, dy, xdiff);
            let (w, f, steps) = p314_closed_steps(sweep.xrow, sweep.offset);
            let asked = i16::try_from(sweep.asks.len()).expect("步数在 i16 内");
            if asked != steps {
                mismatch += 1;
            }
            match (sweep.stopped_by_window, sweep.stopped_by_fragment) {
                (true, true) => both_at_once += 1,
                (true, false) => window_first += 1,
                (false, true) => fragment_first += 1,
                (false, false) => panic!("循环必然结束在某一枚上界上"),
            }
            println!(
                "dy {dy:+} xdiff {xdiff:+}：xrow {} yrow {} offset {:>2}｜闭式 窗{w} 片{f} ⇒ {steps}｜台账 {asked}｜止于 窗{:?} 片{:?}｜窗口先 {} 片段先 {} 同时 {}",
                sweep.xrow,
                sweep.yrow,
                sweep.offset,
                sweep.stopped_by_window,
                sweep.stopped_by_fragment,
                w < f,
                f < w,
                w == f,
            );
        }
    }
    println!(
        "70 格：闭式≢台账 {mismatch}｜止于窗口界 {window_first}／止于片段界 {fragment_first}／两界同至 {both_at_once}"
    );
    println!("---- 撤掉两枚上界（放开到窗 95 字节／片 10 字节）之后多答的格 ----");
    let mut extra = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = shrapnel_bitmap(set, fine);
            for dy in -4i16..=9 {
                for xdiff in [-1i8, 0, 1, 2, 3] {
                    for status in [2u8, 4] {
                        for pix in 0u8..=6 {
                            let mut fliers = [Flier::default(); FLIER_SLOTS];
                            fliers[0] = p309_at(&frag, status, status, pix, dy, xdiff, 0x20);
                            let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                            let prod = sabotage_domain::shrapnel_hits_flier(
                                &frag, &fliers, &bits, &windows,
                            );
                            let uncapped = p314_uncapped(&frag, &fliers, &bits, &windows);
                            if prod.is_none() && uncapped.is_some() {
                                extra += 1;
                                if extra <= 12 {
                                    println!(
                                        "多答一格：set {set} fine {fine} dy {dy:+} xdiff {xdiff:+} st {status} pix {pix} ⇒ 槽 {uncapped:?}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("48,020 格里被两枚上界截断掉的答案共 {extra} 格");
}

/// P314 工装：**撤掉两枚上界**的扫掠克隆——只要 `frag_byte` 还在 10 字节内、窗口下标还在
/// 95 字节窗口内就一直走，用来量"截断本身吃掉了多少答案"。
fn p314_uncapped(
    frag: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bits: &[u8; 10],
    windows: &[[u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS],
) -> Option<u8> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = frag.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = frag.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &windows[slot];
        let mut frag_byte = usize::from(xrow) * 2;
        let mut step = 0i16;
        while frag_byte < 10 {
            let first = offset + 4 * step;
            let second = first + 1;
            if offset >= 0 && first < 95 && bits[frag_byte] & 0x7f & window[first as usize] != 0 {
                return Some(slot as u8);
            }
            if frag_byte + 1 >= 10 {
                break;
            }
            if offset != 3
                && second < 95
                && bits[frag_byte + 1] & 0x7f & window[second as usize] != 0
            {
                return Some(slot as u8);
            }
            frag_byte += 2;
            step += 1;
        }
    }
    None
}

/// P314 探针 5：返回的**槽号**决定了尾那笔用谁的字段——把两枚能答的精灵摆进不同槽，
/// 打印生产返回的槽与该槽精灵的 `(old_y, old_x_column, old_x_pixel, x_velocity)`，
/// 再换槽对拍：同一对格子换槽 ⇒ 尾字段整套跟着换。
#[test]
#[ignore = "P314 probe: the returned slot decides which record the tail spends"]
fn probe_p314_slot_swap_domain() {
    let (_probe, frag, _base) = p307_base();
    let bits = shrapnel_bitmap(6, 3);
    let a = (2u8, 3u8, 0i16, 0i8);
    let b = (2u8, 4u8, 2i16, 1i8);
    for (slot_a, slot_b) in [(0usize, 1usize), (2usize, 0usize), (3usize, 1usize)] {
        let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let Some(slot) = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows)
        else {
            println!("槽 ({slot_a},{slot_b})：生产不答话");
            continue;
        };
        let spent = fliers[usize::from(slot)];
        let other = fliers[if usize::from(slot) == slot_a {
            slot_b
        } else {
            slot_a
        }];
        println!(
            "槽 ({slot_a},{slot_b})：返回槽 {slot} ⇒ 尾用 A{:?} 字段 (y {}, col {}, pix {:#04x}, vx {:#04x})；另一枚 (y {}, col {}, pix {:#04x}) 留着",
            if usize::from(slot) == slot_a {
                "格 A"
            } else {
                "格 B"
            },
            spent.old_y,
            spent.old_x_column,
            spent.old_x_pixel,
            spent.x_velocity,
            other.old_y,
            other.old_x_column,
            other.old_x_pixel,
        );
    }
}

/// P314 工装：`(set, fine)` 图形板上**只留槽 0 那一发弹片**——其余 13 个槽位的记录整条
/// 抹平（`$534A` 的 `status >= 3` 门因此对它们关着），于是"一帧内谁先吃掉谁"完全由
/// `shrapnel_hits_flier` 的**槽序**决定，不会被别的弹片各吃一枚混掉。
fn p314_solo_frag_board(set: u8, fine: u8) -> (SemanticMachine, Shrapnel, [u8; 10]) {
    let (mut m, frag, bits) = p310_art_board(set, fine);
    for slot in 1..SHRAPNEL_SLOTS {
        poke_record(&mut m, slot, &Shrapnel::default());
    }
    let after = m.domain_snapshot();
    assert_eq!(
        after.shrapnel.iter().filter(|s| s.status >= 3).count(),
        1,
        "只有槽 0 那一发过大弹片门"
    );
    (m, frag, bits)
}

/// P314 工装：在**单发板**上摆好精灵跑 `frames` 帧；除槽 0 记录以外的槽位一律抹平。
fn p314_solo_frames(
    set: u8,
    fine: u8,
    fliers: &[Flier; FLIER_SLOTS],
    frames: usize,
) -> Vec<P310Frame> {
    let (mut m, _frag, _bits) = p314_solo_frag_board(set, fine);
    p307_write_fliers(&mut m, fliers);
    (0..frames)
        .map(|_| {
            let f = p306_frame(&mut m);
            p307_law_one(&m, &f, &format!("set {set} fine {fine} 单发板"));
            P310Frame {
                report: f.report,
                score: f.post.score,
                cursor: f.post.shrapnel_cursor,
                rng: f.rng,
                ink: p306_ink(&m, &f.page_before, &f.page_after),
                slots: f.post.shrapnel,
                fliers: f.post.fliers,
            }
        })
        .collect()
}

/// P314 探针 6：机器级——**单发板**（只槽 0 一发弹片过 `$5354` 门）上两枚都能答的板，
/// 帧 0 只退役**低槽**那枚（另一枚活着），帧 1 才可能轮到它；四块"只摆一枚"的板做对照，
/// 外加"整板多发"的对照——那一板上一帧退役两枚，因为**每发弹片各吃一枚**，
/// "一帧一枚"是**每次调用**的限额，不是整帧的限额。
#[test]
#[ignore = "P314 probe: one fragment retires one flier per frame, low slot first"]
fn probe_p314_two_flier_machine() {
    let (_m, frag, bits) = p314_solo_frag_board(3, 3);
    let a = (2u8, 3u8, 0i16, 0i8);
    let b = (2u8, 4u8, 2i16, 1i8);
    println!(
        "单发板 set 3 fine 3 片段 [{bits:02x?}]｜弹片 y {} col {}",
        frag.y, frag.x_column
    );
    for (tag, cell) in [("A dy0 col0 pix3", a), ("B dy+2 col+1 pix4", b)] {
        let one = p314_cell(&frag, &bits, cell.0, cell.1, cell.2, cell.3);
        let sweep = p312_sweep_cell(&frag, &bits, cell.0, cell.1, cell.2, cell.3);
        let hit = sweep.answered.expect("探针前提：两枚单独都能答");
        println!(
            "{tag}：生产 {:?}／只首测 {:?}／只第二测 {:?}／算尺 {:?}｜答在步 {} 测 {} 片段字节 {} 窗口下标 {}（offset {}）",
            one.prod, one.first_only, one.second_only, one.oracle, hit.step, hit.test, hit.frag, hit.index, sweep.offset
        );
    }
    let none = [Flier::default(); FLIER_SLOTS];
    let boards: [(&str, [P314SlotPlace; 2]); 6] = [
        ("两枚：A 在槽 1（低），B 在槽 2（高）", [(1, a), (2, b)]),
        ("两枚换槽：B 在槽 1（低），A 在槽 2（高）", [(1, b), (2, a)]),
        ("只摆 A，在槽 1", [(1, a), (0, (0, 0, 0, 0))]),
        ("只摆 A，在槽 2", [(2, a), (0, (0, 0, 0, 0))]),
        ("只摆 B，在槽 1", [(1, b), (0, (0, 0, 0, 0))]),
        ("只摆 B，在槽 2", [(2, b), (0, (0, 0, 0, 0))]),
    ];
    for (tag, pairs) in boards {
        let mut fliers = none;
        for (slot, cell) in pairs {
            if slot != 0 {
                fliers[slot] = p309_at(&frag, cell.0, cell.0, cell.1, cell.2, cell.3, 0x20);
            }
        }
        let rows = p314_solo_frames(3, 3, &fliers, 3);
        println!("---- {tag} ----");
        for (index, row) in rows.iter().enumerate() {
            let r = &row.report;
            println!(
                "帧 {index}：尾{}/试{}/片{} 前{}自{}后{}覆{}｜分 {} 游标 {:#04x} rng {:#06x} 墨{:>3}｜枚 0 st {:#04x}｜枚 1 st {:#04x} (镜 y {}, col {}, pix {:#04x})｜枚 2 st {:#04x} (镜 y {}, col {}, pix {:#04x})｜枚 3 st {:#04x}",
                r.hit_tails,
                r.frag_attempts,
                r.frags,
                r.frags_ahead,
                r.frags_self,
                r.frags_behind,
                r.frags_overwritten,
                row.score.lo,
                row.cursor,
                row.rng,
                row.ink.len(),
                row.fliers[0].status,
                row.fliers[1].status,
                row.fliers[1].old_y,
                row.fliers[1].old_x_column,
                row.fliers[1].old_x_pixel,
                row.fliers[2].status,
                row.fliers[2].old_y,
                row.fliers[2].old_x_column,
                row.fliers[2].old_x_pixel,
                row.fliers[3].status,
            );
        }
    }
    println!("---- 对照：整板多发（不清其它弹片）同一对摆位 ----");
    let (mut m, frag2, _bits2) = p310_art_board(3, 3);
    let mut two = none;
    two[1] = p309_at(&frag2, a.0, a.0, a.1, a.2, a.3, 0x20);
    two[2] = p309_at(&frag2, b.0, b.0, b.1, b.2, b.3, 0x20);
    p307_write_fliers(&mut m, &two);
    for index in 0..3 {
        let f = p306_frame(&mut m);
        p307_law_one(&m, &f, "整板多发对照");
        println!(
            "帧 {index}：尾{}/试{}/片{}｜分 {}｜枚 1 st {:#04x}｜枚 2 st {:#04x}",
            f.report.hit_tails,
            f.report.frag_attempts,
            f.report.frags,
            m.current_score(),
            f.post.fliers[1].status,
            f.post.fliers[2].status,
        );
    }
}

// ---------------------------------------------------------------------------
// P314 证人
// ---------------------------------------------------------------------------

/// P314 证人一：同一格里那**两次读的先后**在返回值上不留痕迹。
///
/// 把 P305–P313 那一次真落地造板上的弹片图形逐张搬到 980 格（14 行 `dy -4..=+9` × 5 列
/// `xdiff -1..=+3` × 14 枚姿态 `st ∈ {2,4}` × `pix 0..=6`）上问一遍，49 张图形共 48,020 格，
/// 每格问四种算尺（生产／把奇数字节静音＝只剩首测有声／把偶数字节静音＝只剩第二测有声／
/// 完全不看那条循环的闭式算尺）。三件事同时成立：
/// ① 生产 ≡ 独立算尺 **48,020 格零例外**——算尺只问"这一格里存不存在一次会中的读"，
///    不问谁先问、不问循环是 do-while、也不问跨槽有没有提前返回 ⇒ **先后与提前返回改不了"哪一格答"**；
/// ② 每张图形上"答话格数 == 两支合起来能救的格数"（`答首测 + 答第二测 == 两支 + 只首测 + 只第二测`），
///    而且**遮挡总数 == 两支都能救的格数**（`同一步 + 晚一步 == 两支`，总计 2,689 == 2,689）——
///    先问的那一次真的吃掉后一次，但吃掉的只是"台账记为第几测"，不是答案本身；
/// ③ 把另一测静音**永远不会把答案提前**（`更早 == 0`，49 张全零）：被掩掉的那一测只会让扫掠
///    走得更远（`dy -3 xdiff 0` 生产答在步 0 测 1，只留首测就一路跑到步 1 的片段字节 8/窗口 4 才停）。
#[test]
fn the_order_of_the_two_reads_leaves_no_trace_in_the_answer() {
    let (_probe, frag, _base) = p307_base();
    // 每张图形一行：[fine, 两支都能救, 只首测能救, 只第二测能救, 都救不了, 答首测, 答第二测, 同步步遮挡, 晚一步遮挡]
    const CENSUS: [[usize; 9]; 49] = [
        [0, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [1, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [2, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [3, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [4, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [5, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [6, 0, 0, 0, 980, 0, 0, 0, 0],             // set 0
        [0, 0, 101, 0, 879, 101, 0, 0, 0],         // set 1
        [1, 0, 101, 0, 879, 101, 0, 0, 0],         // set 1
        [2, 0, 103, 0, 877, 103, 0, 0, 0],         // set 1
        [3, 0, 101, 0, 879, 101, 0, 0, 0],         // set 1
        [4, 0, 0, 107, 873, 0, 107, 0, 0],         // set 1
        [5, 0, 0, 105, 875, 0, 105, 0, 0],         // set 1
        [6, 0, 0, 104, 876, 0, 104, 0, 0],         // set 1
        [0, 0, 162, 0, 818, 162, 0, 0, 0],         // set 2
        [1, 0, 170, 0, 810, 170, 0, 0, 0],         // set 2
        [2, 0, 133, 0, 847, 133, 0, 0, 0],         // set 2
        [3, 0, 168, 0, 812, 168, 0, 0, 0],         // set 2
        [4, 0, 0, 208, 772, 0, 208, 0, 0],         // set 2
        [5, 0, 0, 170, 810, 0, 170, 0, 0],         // set 2
        [6, 0, 0, 164, 816, 0, 164, 0, 0],         // set 2
        [0, 0, 233, 0, 747, 233, 0, 0, 0],         // set 3
        [1, 0, 225, 0, 755, 225, 0, 0, 0],         // set 3
        [2, 100, 119, 7, 754, 211, 15, 46, 54],    // set 3
        [3, 149, 59, 23, 749, 197, 34, 69, 80],    // set 3
        [4, 98, 3, 131, 748, 52, 180, 45, 53],     // set 3
        [5, 0, 0, 233, 747, 0, 233, 0, 0],         // set 3
        [6, 0, 0, 229, 751, 0, 229, 0, 0],         // set 3
        [0, 0, 382, 0, 598, 382, 0, 0, 0],         // set 4
        [1, 0, 382, 0, 598, 382, 0, 0, 0],         // set 4
        [2, 141, 98, 20, 721, 232, 27, 53, 88],    // set 4
        [3, 157, 71, 18, 734, 221, 25, 65, 92],    // set 4
        [4, 149, 9, 113, 709, 78, 193, 61, 88],    // set 4
        [5, 116, 15, 123, 726, 46, 208, 31, 85],   // set 4
        [6, 0, 0, 236, 744, 0, 236, 0, 0],         // set 4
        [0, 0, 510, 0, 470, 510, 0, 0, 0],         // set 5
        [1, 0, 488, 0, 492, 488, 0, 0, 0],         // set 5
        [2, 195, 242, 18, 525, 427, 28, 66, 129],  // set 5
        [3, 224, 49, 61, 646, 233, 101, 150, 74],  // set 5
        [4, 194, 14, 245, 527, 100, 353, 74, 120], // set 5
        [5, 99, 6, 203, 672, 38, 270, 28, 71],     // set 5
        [6, 0, 0, 320, 660, 0, 320, 0, 0],         // set 5
        [0, 0, 520, 0, 460, 520, 0, 0, 0],         // set 6
        [1, 0, 504, 0, 476, 504, 0, 0, 0],         // set 6
        [2, 196, 298, 12, 474, 483, 23, 61, 135],  // set 6
        [3, 329, 142, 80, 429, 450, 101, 262, 67], // set 6
        [4, 350, 48, 119, 463, 353, 164, 278, 72], // set 6
        [5, 192, 10, 307, 471, 89, 420, 68, 124],  // set 6
        [6, 0, 0, 467, 513, 0, 467, 0, 0],         // set 6
    ];
    let mut seen: Vec<[usize; 9]> = Vec::new();
    let mut earlier = 0usize;
    let mut mismatch = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let c = p314_order_census(&frag, &shrapnel_bitmap(set, fine));
            assert_eq!(
                c.both + c.only_first + c.only_second + c.neither,
                980,
                "set {set} fine {fine}：四类必须铺满 980 格"
            );
            assert_eq!(
                c.answered_first + c.answered_second,
                c.both + c.only_first + c.only_second,
                "set {set} fine {fine}：答话格数 == 两测合起来能救的格数（先后不增不减）"
            );
            assert_eq!(
                c.same_step_double + c.later_step,
                c.both,
                "set {set} fine {fine}：每一格「两支都能」都被真吃掉一次读"
            );
            assert_eq!(
                (c.earlier_step, c.oracle_mismatch),
                (0, 0),
                "set {set} fine {fine}：静音另一测从不提前答案，生产从不符独立算尺"
            );
            earlier += c.earlier_step;
            mismatch += c.oracle_mismatch;
            seen.push([
                usize::from(fine),
                c.both,
                c.only_first,
                c.only_second,
                c.neither,
                c.answered_first,
                c.answered_second,
                c.same_step_double,
                c.later_step,
            ]);
        }
    }
    assert_eq!(seen, CENSUS.to_vec(), "49 张图形的次序普查与硬码不同");
    let total = |column: usize| -> usize { seen.iter().map(|row| row[column]).sum() };
    assert_eq!(
        (
            total(1),
            total(2),
            total(3),
            total(4),
            total(5) + total(6),
            total(7),
            total(8)
        ),
        (2689, 5466, 3823, 36042, 11978, 1357, 1332),
        "48,020 格的总计：两支 2,689／只首测 5,466／只第二测 3,823／都救不了 36,042｜答话 11,978｜同步 1,357＋更晚 1,332"
    );
    assert_eq!(
        total(1) + total(2) + total(3) + total(4),
        49 * 980,
        "总计铺满 48,020 格"
    );
    assert_eq!(
        (total(7) + total(8), earlier, mismatch),
        (total(1), 0, 0),
        "★遮挡总数 == 两支都能救的格数，更早恒 0，生产 ≡ 独立算尺"
    );

    // ---- 具名格：两张"只有一半有声"的图形把先后照出来。 ----
    let bits = shrapnel_bitmap(6, 3);
    assert_eq!(
        bits,
        [0xf0, 0x81, 0xf8, 0x83, 0xf8, 0x87, 0x98, 0x86, 0x90, 0x82],
        "set 6 fine 3 的片段图形"
    );
    // `dy -4 xdiff 0`：步 0 首测读片段字节 8（`$80`＝暗）读空，第二测读字节 9 中窗口第 1 格。
    assert_eq!(
        p314_cell(&frag, &bits, 2, 3, -4, 0),
        P314Cell {
            prod: Some(0),
            first_only: None,
            second_only: Some(0),
            oracle: Some(0),
        },
        "`dy -4 xdiff 0`：首测读空、第二测答，生产答的正是第二测那一次"
    );
    // 对偶面：`dy -1 xdiff +2` 只有首测能答。
    assert_eq!(
        p314_cell(&frag, &bits, 2, 3, -1, 2),
        P314Cell {
            prod: Some(0),
            first_only: Some(0),
            second_only: None,
            oracle: Some(0),
        },
        "`dy -1 xdiff +2`：反过来只有首测有声——两道门与奇偶配对在 P313 已钉死"
    );
    for (dy, xdiff) in [(1i16, 1i8), (2, -1), (4, 0)] {
        assert_eq!(
            p314_cell(&frag, &bits, 2, 3, dy, xdiff),
            P314Cell {
                prod: None,
                first_only: None,
                second_only: None,
                oracle: None,
            },
            "dy {dy:+} xdiff {xdiff:+}：四把算尺齐哑——先不问的东西不存在，谈不上先后"
        );
    }

    // ---- 具名台账：静音另一测只会把扫掠推远，不会提前答案。 ----
    let ledgers = p314_ledgers(&frag, &bits, 2, 3, -3, 0);
    let hit = ledgers
        .prod
        .answered
        .as_ref()
        .expect("前提：生产在这一格答话");
    assert_eq!(
        (
            hit.step,
            hit.test,
            hit.frag,
            hit.index,
            ledgers.prod.asks.len()
        ),
        (0, 1, 7, 1, 1),
        "dy -3 xdiff 0：生产答步 0 测 1 片段字节 7 窗口 1，一步就停"
    );
    assert_eq!(
        ledgers.second_only.answered.as_ref(),
        Some(hit),
        "只剩第二测：答话逐字段同一次"
    );
    assert!(
        ledgers.first_only.answered.is_none() && ledgers.first_only.asks.len() == 2,
        "只剩首测：一路走到步 1（片段字节 8/窗口 4 与 9/窗口 5）才止于片段界，一格也不答"
    );
    let crossed = p314_ledgers(&frag, &bits, 2, 3, -1, 0);
    let crossed_hit = crossed
        .first_only
        .answered
        .expect("前提：只剩首测时这一格仍然答话");
    assert_eq!(
        (crossed_hit.step, crossed_hit.test, crossed_hit.frag, crossed_hit.index),
        (3, 0, 8, 12),
        "dy -1 xdiff 0：答案本在步 0 测 1；抹掉第二测后同一枚要走到步 3 才撞上首测——这就是遮挡里那 1,332 格"
    );
}

/// P314 证人二：**槽号是这台机器唯一看得见的先后**。
///
/// 同一次扫掠里两枚都能答时，返回值只跟槽号走：把 P313 那张"两支都能答"的图（`set 6 fine 3`）
/// 摆上 5 对格子（另有一对里有一枚单独就不答，照登）× 12 个有序槽对 ＝ 60 个摆位，
/// 生产 60/60 等于 `min(slot)`，撤掉跨槽提前返回的变体 60/60 等于 `max(slot)`——
/// 提前返回就是"低槽吃掉高槽"的全部因由。命中早晚不是因由：**只有 30/60 摆位碰巧与槽序一致**，
/// 另外 30 个摆位里更早答的那枚明明在高槽，生产照样返回低槽。
/// 机器级同一件事：尾那笔花的是**返回槽**那枚的字段，与谁先命中无关（三格对拍）。
#[test]
fn the_slot_number_is_the_only_order_the_machine_can_see() {
    let (_probe, frag, _base) = p307_base();
    let bits = shrapnel_bitmap(6, 3);
    // (dy_a, xdiff_a, pix_a, dy_b, xdiff_b, pix_b)
    const PAIRS: [(i16, i8, u8, i16, i8, u8); 6] = [
        (0, 0, 3, 1, 0, 3),
        (0, 0, 3, 2, 1, 4),
        (-1, 0, 3, 0, 1, 3),
        (-2, 1, 2, 3, 2, 5),
        (0, 0, 3, 0, 0, 4),
        (-1, 0, 3, -1, 0, 2),
    ];
    let mut rows = 0usize;
    let mut min_holds = 0usize;
    let mut last_holds = 0usize;
    let mut follows_hit = 0usize;
    let mut single_test_min = 0usize;
    let mut skipped: Vec<(P314Place, P314Place)> = Vec::new();
    for &(dy_a, xd_a, pix_a, dy_b, xd_b, pix_b) in PAIRS.iter() {
        let a = (2u8, pix_a, dy_a, xd_a);
        let b = (2u8, pix_b, dy_b, xd_b);
        if p314_cell(&frag, &bits, a.0, a.1, a.2, a.3).prod.is_none()
            || p314_cell(&frag, &bits, b.0, b.1, b.2, b.3).prod.is_none()
        {
            skipped.push((a, b));
            continue;
        }
        let lead_a = p312_sweep_cell(&frag, &bits, a.0, a.1, a.2, a.3)
            .answered
            .expect("A 单独能答");
        let lead_b = p312_sweep_cell(&frag, &bits, b.0, b.1, b.2, b.3)
            .answered
            .expect("B 单独能答");
        let earlier_is_a = (lead_a.step, lead_a.test) < (lead_b.step, lead_b.test);
        for slot_a in 0..FLIER_SLOTS {
            for slot_b in 0..FLIER_SLOTS {
                if slot_a == slot_b {
                    continue;
                }
                let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
                let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
                let lo = slot_a.min(slot_b) as u8;
                let hi = slot_a.max(slot_b) as u8;
                let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
                let last = p314_sweep_variant(&frag, &fliers, &bits, &windows, true, true, true);
                let first_only =
                    p314_sweep_variant(&frag, &fliers, &bits, &windows, true, false, false);
                let second_only =
                    p314_sweep_variant(&frag, &fliers, &bits, &windows, false, true, false);
                rows += 1;
                min_holds += usize::from(prod == Some(lo));
                last_holds += usize::from(last == Some(hi));
                let earlier_slot = if earlier_is_a {
                    slot_a as u8
                } else {
                    slot_b as u8
                };
                follows_hit += usize::from(prod == Some(earlier_slot));
                single_test_min += usize::from(first_only == Some(lo) && second_only == Some(lo));
                assert_eq!(
                    (prod, last),
                    (Some(lo), Some(hi)),
                    "A{a:?} 槽 {slot_a}／B{b:?} 槽 {slot_b}：生产答低槽、撤掉提前返回就答高槽"
                );
            }
        }
    }
    assert_eq!(
        skipped,
        vec![((2, 2, -2, 1), (2, 5, 3, 2))],
        "唯一被跳过的一对：`B(2, 5, +3, +2)` 单独摆时就不答（`offset` 与片段字节对不上），拿不到两枚都能答的前提"
    );
    assert_eq!(
        (rows, min_holds, last_holds),
        (60, 60, 60),
        "60 个摆位：生产恒 == min(slot)，撤掉提前返回恒 == max(slot)"
    );
    assert_eq!(
        follows_hit, 30,
        "★只有半数摆位与命中早晚一致——命中次序不是因由，一致的那 30 格是巧合"
    );
    assert_eq!(
        single_test_min, 48,
        "两支都开时恒 min(slot)；只留一测时有 12 格落到高槽——那一测让低槽那枚根本读不中"
    );

    // 具名反例：A 与 B 同步（步 0），B 在测 0 答（早于测 1），A 在低槽照样吃掉 B。
    let a = (2u8, 3u8, 0i16, 0i8);
    let b = (2u8, 4u8, 2i16, 1i8);
    let lead_a = p312_sweep_cell(&frag, &bits, a.0, a.1, a.2, a.3)
        .answered
        .expect("A 能答");
    let lead_b = p312_sweep_cell(&frag, &bits, b.0, b.1, b.2, b.3)
        .answered
        .expect("B 能答");
    assert_eq!(
        ((lead_a.step, lead_a.test), (lead_b.step, lead_b.test)),
        ((0, 1), (0, 0)),
        "A 答在步 0 测 1、B 答在步 0 测 0——同一步里 B 先"
    );
    for (slot_a, slot_b, want) in [(0usize, 1usize, 0u8), (1usize, 0usize, 0u8), (3, 1, 1)] {
        let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
        assert_eq!(
            prod,
            Some(want),
            "A 槽 {slot_a}／B 槽 {slot_b}：返回的只是低槽，B 更早也轮不到它"
        );
    }

    // ---- 机器级：返回的槽号决定尾那笔花谁的字段。 ----
    let spend = |slot_a: usize, slot_b: usize| -> (u8, (u8, u8, u8), (u8, u8, u8)) {
        let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let slot = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows)
            .expect("这两枚单独都能答");
        let spent = fliers[usize::from(slot)];
        let other = fliers[if usize::from(slot) == slot_a {
            slot_b
        } else {
            slot_a
        }];
        assert_eq!(spent.x_velocity, 0x20, "被花掉的那枚带着摆进去的速度字段");
        (
            slot,
            (spent.old_y, spent.old_x_column, spent.old_x_pixel),
            (other.old_y, other.old_x_column, other.old_x_pixel),
        )
    };
    assert_eq!(
        spend(0, 1),
        (0, (18, 5, 3), (16, 4, 4)),
        "槽 (0,1)：尾花 A 的字段，B 留着"
    );
    assert_eq!(
        spend(2, 0),
        (0, (16, 4, 4), (18, 5, 3)),
        "槽 (2,0)：同样的两格换槽 ⇒ 尾改花 B 的字段"
    );
    assert_eq!(
        spend(3, 1),
        (1, (16, 4, 4), (18, 5, 3)),
        "槽 (3,1)：低槽换成 1，尾仍跟着槽号走"
    );
}

/// P314 证人三：**"一帧一枚"是每次调用的限额，不是整帧的限额**。
///
/// 调用级：一次 `shrapnel_hits_flier` 只返回一个槽——把跨槽的提前返回撤掉（`last_slot`），
/// 同一块板就多出一个**不同**的槽（`max`），说明"另一枚本来也中，只是轮不到"。
///
/// ★帧级实测**推翻**了本批原先的设计意图：在一块"只有槽 0 一发弹片过 `$534A` 门"的单发板上
/// 摆两枚都能答的精灵，**帧 0 就把两枚一起退役**（尾 2），换槽也一样。原因不在扫掠——
/// `tails.burst` 的 `AddShrapnel` 在本帧的后续槽位又造出新弹片记录，那一枚被**别的弹片槽位**吃掉。
/// 于是"低槽先吃、另一枚等下一帧"这条命题只在**单次调用级**成立（上面的 60 摆位已钉死），
/// 在帧级**没有证到**；要证帧级得另设一块禁 burst 的域侧板（排队项 (1)）。
/// 这里照登帧级数据，包括"只摆一枚"与"整板多发"两块对照。
#[test]
fn one_call_retires_one_flier_but_a_frame_can_retire_two() {
    let (_m, frag, bits) = p314_solo_frag_board(3, 3);
    assert_eq!(
        (frag.y, frag.x_column),
        (18, 5),
        "单发板：槽 0 那一发弹片的位置"
    );
    let a = (2u8, 3u8, 0i16, 0i8);
    let b = (2u8, 4u8, 2i16, 1i8);
    assert_eq!(
        p314_cell(&frag, &bits, a.0, a.1, a.2, a.3),
        P314Cell {
            prod: Some(0),
            first_only: None,
            second_only: Some(0),
            oracle: Some(0),
        },
        "A（dy 0 列 0 像素 3）靠第二测答"
    );
    assert_eq!(
        p314_cell(&frag, &bits, b.0, b.1, b.2, b.3),
        P314Cell {
            prod: Some(0),
            first_only: Some(0),
            second_only: Some(0),
            oracle: Some(0),
        },
        "B（dy +2 列 +1 像素 4）两支都能答"
    );
    let lead_a = p312_sweep_cell(&frag, &bits, a.0, a.1, a.2, a.3)
        .answered
        .expect("A 能答");
    let lead_b = p312_sweep_cell(&frag, &bits, b.0, b.1, b.2, b.3)
        .answered
        .expect("B 能答");
    assert_eq!(
        (lead_a.step, lead_a.test, lead_a.frag, lead_a.index),
        (2, 1, 5, 9),
        "A 答在步 2 测 1（offset 0）"
    );
    assert_eq!(
        (lead_b.step, lead_b.test, lead_b.frag, lead_b.index),
        (1, 0, 2, 25),
        "B 答在步 1 测 0（offset 21）——B 更早"
    );

    // ---- 调用级：一次调用只花一枚，撤掉提前返回就露出另一枚。 ----
    for (slot_a, slot_b) in [(1usize, 2usize), (2, 1)] {
        let fliers = p314_two_slot_fliers(&frag, a, slot_a, b, slot_b);
        let windows = sabotage_domain::flier_art::flier_bitmaps(&fliers);
        let prod = sabotage_domain::shrapnel_hits_flier(&frag, &fliers, &bits, &windows);
        let last = p314_sweep_variant(&frag, &fliers, &bits, &windows, true, true, true);
        assert_eq!(
            (prod, last),
            (
                Some(slot_a.min(slot_b) as u8),
                Some(slot_a.max(slot_b) as u8)
            ),
            "槽 ({slot_a},{slot_b})：生产只答低槽，撤掉提前返回才露出高槽"
        );
    }

    // ---- 帧级实测（★没证到"一帧一枚"，照登反例数据）。 ----
    let place = |pairs: [P314SlotPlace; 2]| -> [Flier; FLIER_SLOTS] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        for (slot, cell) in pairs {
            if slot != 0 {
                fliers[slot] = p309_at(&frag, cell.0, cell.0, cell.1, cell.2, cell.3, 0x20);
            }
        }
        fliers
    };
    let both = place([(1, a), (2, b)]);
    let frames = p314_solo_frames(3, 3, &both, 3);
    let first = &frames[0];
    assert_eq!(
        (
            first.report.hit_tails,
            first.report.frag_attempts,
            first.report.frags,
            first.report.frags_ahead,
            first.report.frags_self,
            first.report.frags_behind,
            first.report.frags_overwritten,
        ),
        (2, 25, 20, 14, 0, 6, 7),
        "★单发板两枚都能答：帧 0 就开两条尾——一帧两枚，扫掠的限额不是帧的限额"
    );
    assert_eq!(
        (first.score.lo, first.cursor, first.rng, first.ink.len()),
        (20, 0x03, 0x0f64, 32),
        "那一帧的分/游标/RNG/墨"
    );
    assert!(
        first.fliers[1].status == 0 && first.fliers[2].status == 0,
        "两枚都在帧 0 退役（镜像格 A (18,5,3)／B (16,4,4) 留在原位）"
    );
    assert_eq!(
        (
            first.fliers[1].old_y,
            first.fliers[1].old_x_column,
            first.fliers[1].old_x_pixel
        ),
        (18, 5, 3),
        "A 的镜像格"
    );
    assert_eq!(
        (
            first.fliers[2].old_y,
            first.fliers[2].old_x_column,
            first.fliers[2].old_x_pixel
        ),
        (16, 4, 4),
        "B 的镜像格"
    );
    for (frame, row) in frames[1..].iter().enumerate() {
        assert_eq!(
            (row.report.hit_tails, row.score.lo, row.cursor),
            (0, 20, 0x03),
            "帧 {n}：之后再无尾",
            n = frame + 1
        );
    }
    // 换槽：整条链跟着变（分恒 20，游标与 RNG 全不同）。
    let swapped = place([(1, b), (2, a)]);
    let rows = p314_solo_frames(3, 3, &swapped, 1);
    assert_eq!(
        (
            rows[0].report.hit_tails,
            rows[0].report.frag_attempts,
            rows[0].report.frags,
            rows[0].report.frags_ahead,
            rows[0].report.frags_behind,
            rows[0].report.frags_overwritten,
            rows[0].score.lo,
            rows[0].cursor,
            rows[0].rng,
            rows[0].ink.len(),
        ),
        (2, 26, 19, 17, 2, 6, 20, 0x02, 0xdedd, 40),
        "换槽（B 低 A 高）：照样帧 0 两尾，游标 `0x02`、RNG `0xdedd`、墨 40"
    );
    // 对照一：只摆一枚（低槽或高槽）——帧上处处相同，槽号在单枚时完全不留痕迹。
    for solo in [
        place([(1, a), (0, (0, 0, 0, 0))]),
        place([(2, a), (0, (0, 0, 0, 0))]),
    ] {
        let rows = p314_solo_frames(3, 3, &solo, 3);
        assert_eq!(
            (
                rows[0].report.hit_tails,
                rows[0].report.frag_attempts,
                rows[0].score.lo,
                rows[0].cursor,
                rows[0].rng,
            ),
            (1, 12, 9, 0x0d, 0x8620),
            "只摆 A：一尾十二发全 ahead、分 9、游标 `0x0d`"
        );
        assert_eq!(
            rows.iter().map(|row| row.ink.len()).collect::<Vec<_>>(),
            vec![33, 29, 29],
            "只摆 A 的三帧墨账（摆低槽与摆高槽逐字节同）"
        );
    }
    for solo in [
        place([(1, b), (0, (0, 0, 0, 0))]),
        place([(2, b), (0, (0, 0, 0, 0))]),
    ] {
        let rows = p314_solo_frames(3, 3, &solo, 3);
        assert_eq!(
            rows.iter().map(|row| row.ink.len()).collect::<Vec<_>>(),
            vec![28, 28, 25],
            "只摆 B 的三帧墨账（同样与槽号无关）"
        );
    }
    // 对照二：整板多发（不清其它弹片）同一对摆位。
    let (mut m, frag2, _bits2) = p310_art_board(3, 3);
    let mut board = [Flier::default(); FLIER_SLOTS];
    board[1] = p309_at(&frag2, a.0, a.0, a.1, a.2, a.3, 0x20);
    board[2] = p309_at(&frag2, b.0, b.0, b.1, b.2, b.3, 0x20);
    p307_write_fliers(&mut m, &board);
    let frame = p306_frame(&mut m);
    p307_law_one(&m, &frame, "整板多发对照");
    assert_eq!(
        (
            frame.report.hit_tails,
            frame.report.frag_attempts,
            frame.report.frags,
            m.current_score(),
        ),
        (2, 25, 20, 14),
        "整板多发：帧 0 两尾、分 14——每发弹片各吃一枚"
    );
}

// ---------------------------------------------------------------------------
// P315：扫掠的两枚**终止上界**。P312/P313 把"谁先到"在两支上各穷尽过一次，P314 排队 (2)
// 要的是**分账**——只撤窗口界与只撤片段界各多答几格、交集几格。这一批把两枚上界当对象看：
// `$55F5 CPY #$28`（窗口下标 ≥ 40 就停）与 `$55F9 CPX #$0A`（片段字节 ≥ 10 就停）。
// 它们**不是一回事**：窗口那枚的"界外"仍是图形（`$641F`/`$6418` 造出的指针后面就是下一张
// 子图，域侧用 `FLIER_BMP_WINDOW = 95` 供得上），片段那枚的"界外"是 `$0076..$007F` 这块
// 零页暂存区的尽头——`$5402` 只搬十字节，第 11 个字节起是本例程自己的 scratch（`$80`/`$81`
// 窗口指针、`$82` 行距、`$85` 弹片槽、`$8B` 窗口偏移…），域侧**根本无法表达**：
// `shrapnel_hits_flier` 收的是定长 `&[u8; 10]`。
// 更要紧的是：**这两枚上界是那条循环的全部终止条件**。只撤一枚，尽头换成另一枚；
// 两枚都撤，ROM 里 `INY` 在 `$FF → $00` 绕回、`BCS` 再也不会置位——循环不再终止。
// ---------------------------------------------------------------------------

/// P315 工装：工装侧的窗口宽度。两枚上界只撤窗口界时最深要读到
/// `offset 93 + 4 * 10 + 1 = 134`；两枚都撤到步天花板 16 时是 `93 + 4 * 15 + 1 = 154`。
/// 取 176 兜住，越出 `FLIER_ART` 的部分照 `fill_window` 填 `$FF`（＝机器的已擦码填充）。
const P315_WINDOW: usize = 176;

/// P315 工装：工装侧的片段缓冲宽度。步天花板 16 下最深读到 `8 + 2 * 15 + 1 = 39`。
const P315_FRAG: usize = 64;

/// P315 工装：**两枚都撤**时工装自设的步天花板。它不是 ROM 的东西——ROM 在那个改动下
/// 根本不终止，本常量只是让探针能活着走出循环并数出"天花板到了还没停"的格数。
const P315_STEP_CEILING: i16 = 16;

/// P315 工装：一次答话的坐标 `(槽, 步, 第几测, 片段字节, 窗口下标)`。
type P315Answer = (u8, i16, u8, usize, i16);

/// P315 工装：一格的准备件——摆好的四枚精灵、解析出的宽窗口，外加这格的
/// `(offset, xrow, yrow)`。窗口与精灵都只由 `(姿态, dy, xdiff)` 决定，与片段图形无关，
/// 所以 980 格只算一次，49 张图形 × 11 种掩码都在这份准备件上跑。
#[derive(Clone)]
struct P315Cell {
    status: u8,
    pix: u8,
    dy: i16,
    xdiff: i8,
    fliers: [Flier; FLIER_SLOTS],
    window: [u8; P315_WINDOW],
    offset: i16,
    xrow: u8,
    yrow: u8,
}

/// P315 工装：宽窗口供应——照 `flier_art::fill_window` 的规矩把 art 拷进 176 字节，
/// 越出 `FLIER_ART` 的尾部填 `$FF`（机器读到的是已擦码填充），空槽整窗填暗。
fn p315_wide_window(record: &Flier) -> [u8; P315_WINDOW] {
    use sabotage_domain::flier_art::{
        flier_sprite_ptr, FLIER_ART, FLIER_ART_BASE, FLIER_ART_BYTES,
    };
    if record.status == 0 || record.old_status == 0 {
        return [0; P315_WINDOW];
    }
    let mut window = [0xFF; P315_WINDOW];
    let Some(ptr) = flier_sprite_ptr(record.old_status, record.old_x_pixel) else {
        return window;
    };
    let start = usize::from(ptr)
        .checked_sub(usize::from(FLIER_ART_BASE))
        .map_or(0, |start| start.min(FLIER_ART_BYTES));
    let n = (FLIER_ART_BYTES - start).min(P315_WINDOW);
    window[..n].copy_from_slice(&FLIER_ART[start..start + n]);
    window
}

/// P315 工装：造 980 格的准备件（14 行 `dy -4..=+9` × 5 列 `xdiff -1..=+3` × 14 枚姿态），
/// 顺序与 `p314_order_census` 逐格一致。
fn p315_cells(frag: &Shrapnel) -> Vec<P315Cell> {
    let mut out = Vec::with_capacity(980);
    for dy in -4i16..=9 {
        for xdiff in [-1i8, 0, 1, 2, 3] {
            for status in [2u8, 4] {
                for pix in 0u8..=6 {
                    let mut fliers = [Flier::default(); FLIER_SLOTS];
                    fliers[0] = p309_at(frag, status, status, pix, dy, xdiff, 0x20);
                    let window = p315_wide_window(&fliers[0]);
                    let xdiff_byte = frag.x_column.wrapping_sub(fliers[0].old_x_column);
                    let dy_byte = frag.y.wrapping_sub(fliers[0].old_y);
                    let (xrow, yrow) = if dy_byte >= 0xfc {
                        (dy_byte.wrapping_neg(), 0)
                    } else {
                        (0, dy_byte)
                    };
                    out.push(P315Cell {
                        status,
                        pix,
                        dy,
                        xdiff,
                        window,
                        offset: i16::from(yrow) * 10 + i16::from(xdiff_byte as i8),
                        xrow,
                        yrow,
                        fliers,
                    });
                }
            }
        }
    }
    out
}

/// P315 工装：[`shrapnel_hits_flier`] 的逐行克隆，两枚上界各做成一个**可挪动的数值**
/// （`None`＝撤掉这枚上界；生产是 `Some(40)`／`Some(10)`）；`ceiling` 是工装自设的步
/// 天花板（`Some` 时到了就停，只给"两枚都撤"的跑法兜底）。返回 `(答话, 实际走了几步)`。
fn p315_sweep_variant(
    cell: &P315Cell,
    bits: &[u8; P315_FRAG],
    window_cap: Option<i16>,
    frag_cap: Option<usize>,
    ceiling: Option<i16>,
) -> (Option<P315Answer>, i16) {
    let mut step = 0i16;
    let mut frag_byte = usize::from(cell.xrow) * 2;
    loop {
        if cell.offset >= 0 {
            let index = cell.offset + 4 * step;
            if bits[frag_byte] & 0x7f & cell.window[usize::from(index as u16)] != 0 {
                return (Some((0, step, 0, frag_byte, index)), step);
            }
        }
        frag_byte += 1;
        if cell.offset != 3 {
            let index = cell.offset + 4 * step + 1;
            if bits[frag_byte] & 0x7f & cell.window[usize::from(index as u16)] != 0 {
                return (Some((0, step, 1, frag_byte, index)), step);
            }
        }
        frag_byte += 1;
        let next_offset = cell.offset + 4 * (step + 1);
        if window_cap.is_some_and(|limit| next_offset >= limit) {
            return (None, step);
        }
        if frag_cap.is_some_and(|limit| frag_byte >= limit) {
            return (None, step);
        }
        if ceiling.is_some_and(|limit| step + 1 >= limit) {
            return (None, step + 1);
        }
        step += 1;
    }
}

/// P315 工装：把工装宽窗口的头 95 字节交回生产件本身跑一遍（工装自核用）。
///
/// 准备件里的宽窗口只比生产件的 `FLIER_BMP_WINDOW = 95` 长，头 95 字节逐字节相同；
/// 片段图形取工装宽缓冲的头 10 字节。两枚上界都开着时两者必须逐格同值。
fn p315_prod(frag: &Shrapnel, cell: &P315Cell, bits: &[u8; P315_FRAG]) -> Option<u8> {
    let mut narrow = [[0u8; sabotage_domain::FLIER_BMP_WINDOW]; FLIER_SLOTS];
    narrow[0].copy_from_slice(&cell.window[..sabotage_domain::FLIER_BMP_WINDOW]);
    let mut ten = [0u8; 10];
    ten.copy_from_slice(&bits[..10]);
    sabotage_domain::shrapnel_hits_flier(frag, &cell.fliers, &ten, &narrow)
}

/// P315 工装：把一张十字节片段图形铺进 64 字节的宽缓冲——**只有前 10 字节是图形**，
/// 后面填 `$00`（暗）。第 (2) 问要的就是这个形状：撤掉片段界之后多问的那几个字节，
/// 在 ROM 里是 `$0080` 往前的 scratch，域侧没有对应的东西可填，只能填暗并照登。
fn p315_widen(bits: &[u8; 10]) -> [u8; P315_FRAG] {
    let mut out = [0u8; P315_FRAG];
    out[..10].copy_from_slice(bits);
    out
}

/// P315 工装：把宽缓冲的第 `index` 个字节钉成 `value`（逐字节载荷位谱用）。
fn p315_poke_frag(bits: &mut [u8; P315_FRAG], index: usize, value: u8) {
    bits[index] = value;
}

/// P315 工装：一格的四种跑法——生产上界／只撤窗口界／只撤片段界／两枚都撤（带天花板）。
#[derive(Clone, Copy, Debug)]
struct P315Quartet {
    /// 生产件本体（两枚上界都开着）的答话坐标。
    prod: Option<P315Answer>,
    /// 只撤窗口那枚（`next_offset >= 40` 不再停）。
    no_window: Option<P315Answer>,
    /// 只撤片段那枚（`frag_byte >= 10` 不再停）。
    no_fragment: Option<P315Answer>,
    /// 两枚都撤（工装步天花板 16 兜底）。
    uncapped: Option<P315Answer>,
    /// 两枚都撤时撞到了工装天花板——这条循环在真实 ROM 里**根本不会停**。
    hit_ceiling: bool,
    /// 工装克隆与生产件本体不符的格数标记（期望恒 false；本批 48,020 格逐格核）。
    harness_mismatch: bool,
}

/// P315 工装：对一格跑四种上界组合，并顺手核一次"克隆 ≡ 生产件"。
fn p315_quartet(frag: &Shrapnel, cell: &P315Cell, bits: &[u8; P315_FRAG]) -> P315Quartet {
    let prod = p315_sweep_variant(cell, bits, Some(40), Some(10), None).0;
    let no_window = p315_sweep_variant(cell, bits, None, Some(10), None).0;
    let no_fragment = p315_sweep_variant(cell, bits, Some(40), None, None).0;
    let (uncapped, steps) = p315_sweep_variant(cell, bits, None, None, Some(P315_STEP_CEILING));
    P315Quartet {
        prod,
        no_window,
        no_fragment,
        uncapped,
        hit_ceiling: uncapped.is_none() && steps >= P315_STEP_CEILING,
        harness_mismatch: p315_prod(frag, cell, bits) != prod.map(|answer| answer.0),
    }
}

/// P315 探针 1：**只撤窗口界**与**只撤片段界**的分账——49 张片段图形 × 980 格，
/// 四种上界组合各问一遍，数"生产哑、撤掉某枚才答"的格数，外加两枚都撤时撞到工装
/// 天花板（＝ROM 里那条循环不再终止）的格数。
#[test]
#[ignore = "P315 probe: how many cells does each of the two loop bounds alone account for"]
fn probe_p315_bound_split() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut prod = [0usize; 2];
    let mut only_window = 0usize;
    let mut only_frag = 0usize;
    let mut both_only = 0usize;
    let mut ceiling = 0usize;
    let mut mismatch = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            let mut answered = 0usize;
            for cell in &cells {
                let q = p315_quartet(&frag, cell, &bits);
                mismatch += usize::from(q.harness_mismatch);
                if q.prod.is_some() {
                    answered += 1;
                    continue;
                }
                match (q.no_window.is_some(), q.no_fragment.is_some()) {
                    (true, true) => both_only += 1,
                    (true, false) => only_window += 1,
                    (false, true) => only_frag += 1,
                    (false, false) => {}
                }
                ceiling += usize::from(q.hit_ceiling);
            }
            prod[0] += answered;
            prod[1] += cells.len() - answered;
            println!(
                "set {set} fine {fine}：生产答 {:>3}／哑 {:>3}｜只撤窗口界多答 {:>3}／只撤片段界多答 {:>3}／两枚都撤才多答 {:>3}｜撞天花板 {:>3}",
                answered,
                cells.len() - answered,
                only_window,
                only_frag,
                both_only,
                ceiling,
            );
            only_window = 0;
            only_frag = 0;
            both_only = 0;
            ceiling = 0;
        }
    }
    println!(
        "总计 48,020 格：生产答 {}／哑 {}｜工装≢生产 {mismatch}",
        prod[0], prod[1]
    );
}

/// P315 探针 2：**逐条多答格的证据**。对每张图形把"生产哑、只撤某一枚上界才答"的格
/// 打成 `(步, 测, 片段字节是否 ≥ 10, 窗口下标是否 ≥ 40)` 四元组，按上界归属分堆列出。
#[test]
#[ignore = "P315 probe: per-cell evidence for each bound-relaxed extra answer"]
fn probe_p315_extra_answer_evidence() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            let mut rows: Vec<String> = Vec::new();
            for cell in &cells {
                let q = p315_quartet(&frag, cell, &bits);
                if q.prod.is_some() {
                    continue;
                }
                let note = |answer: Option<P315Answer>| {
                    answer.map(|(_, step, test, frag_byte, index)| {
                        format!(
                            "步{step}测{test}片{frag_byte}{}",
                            if frag_byte >= 10 { "★片越界" } else { "" }
                        ) + if index >= 40 { "★窗越界" } else { "" }
                    })
                };
                let (Some(w), Some(f)) = (note(q.no_window), note(q.no_fragment)) else {
                    continue;
                };
                if q.no_window.is_none() && q.no_fragment.is_none() {
                    continue;
                }
                rows.push(format!(
                    "  姿态({},{}) dy {:+} xdiff {:+} off {} xrow {}：撤窗口→{w}｜撤片段→{f}｜都撤→{}",
                    cell.status,
                    cell.pix,
                    cell.dy,
                    cell.xdiff,
                    cell.offset,
                    cell.xrow,
                    note(q.uncapped).unwrap_or_else(|| "仍哑".to_string()),
                ));
            }
            if !rows.is_empty() {
                println!("set {set} fine {fine}：{} 格多答", rows.len());
                for row in rows {
                    println!("{row}");
                }
            }
        }
    }
}

/// P315 探针 3：**逐字节载荷位谱**。把宽片段缓冲的第 `i` 个字节钉成 `$7f`（亮），
/// 其余保持图形原样，数 980 格里多答几格——`i = 0..=9` 是图形本来的十个字节，
/// `i = 10..=13` 是**只有撤掉片段界才问得到**的位置（ROM 在那里读到的是 `$0080..$0083`
/// 的 scratch，域侧只能填暗，所以这几行读出的"0"含义是**域侧无法表达**，不是"机器读空"）。
#[test]
#[ignore = "P315 probe: per-fragment-byte payload census, in-bound versus past-the-bound"]
fn probe_p315_fragment_byte_census() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    for &(set, fine) in &[(3u8, 3u8), (5u8, 5u8), (6u8, 3u8)] {
        let base_bits = shrapnel_bitmap(set, fine);
        println!("=== set {set} fine {fine} 片段 [{base_bits:02x?}] ===");
        for index in 0..14usize {
            let mut bits = p315_widen(&base_bits);
            let mut prod_bits = p315_widen(&base_bits);
            for b in bits.iter_mut().skip(10) {
                *b = 0x00;
            }
            p315_poke_frag(&mut bits, index, 0x7f);
            p315_poke_frag(&mut prod_bits, index, 0x7f);
            let mut gained = 0usize;
            let mut lost = 0usize;
            for cell in &cells {
                let plain =
                    p315_sweep_variant(cell, &p315_widen(&base_bits), Some(40), Some(10), None).0;
                let poked = p315_sweep_variant(cell, &prod_bits, Some(40), Some(10), None).0;
                let past = p315_sweep_variant(cell, &bits, Some(40), None, None).0;
                if plain.is_none() && poked.is_some() {
                    gained += 1;
                }
                if plain.is_some() && poked.is_none() {
                    lost += 1;
                }
                if index >= 10 && plain.is_none() && past.is_some() {
                    gained += 1;
                }
            }
            let in_bound = index < 10;
            println!(
                "  字节 {index:>2}{}：钉亮多答 {:>4}／少答 {:>4}",
                if in_bound { "  " } else { " ★界外" },
                gained,
                lost,
            );
        }
    }
}

/// P315 探针 4：**窗口那枚上界挪到 95**（域侧供得起的宽度）与**挪到 40**（生产）的差——
/// 首条新答的 `(offset, 步)` 谱，看"多答"集中在哪一段 offset。
#[test]
#[ignore = "P315 probe: what does raising the window bound from 40 to 95 buy"]
#[allow(clippy::type_complexity)]
fn probe_p315_window_bound_ninety_five() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut hist: BTreeMap<i16, usize> = BTreeMap::new();
    let mut firsts: Vec<(u8, u8, String)> = Vec::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                let prod = p315_sweep_variant(cell, &bits, Some(40), Some(10), None).0;
                let wide = p315_sweep_variant(cell, &bits, Some(95), Some(10), None).0;
                if prod.is_some() || wide.is_none() {
                    continue;
                }
                *hist.entry(cell.offset).or_default() += 1;
                if firsts.len() < 6 {
                    let (_, step, test, frag_byte, index) = wide.expect("上面判过 Some");
                    firsts.push((set, fine, format!(
                        "set {set} fine {fine} 姿态({},{}) dy {:+} xdiff {:+} off {} → 步{step}测{test}片{frag_byte}窗{index}",
                        cell.status, cell.pix, cell.dy, cell.xdiff, cell.offset
                    )));
                }
            }
        }
    }
    println!("窗口界 40 → 95 的新答按 offset 分布：");
    for (offset, count) in &hist {
        println!("  offset {offset:>2}：{count} 格");
    }
    println!("总计 {} 格", hist.values().sum::<usize>());
    for (_, _, row) in firsts {
        println!("  首例 {row}");
    }
}

/// P315 探针 5：**两枚上界谁先到**的逐格分账——把每一格（生产哑的那些）走到终止时
/// 那一步的 `(下一窗口下标, 下一片段字节)` 打出来，按"窗口先到／片段先到／同时到"分堆。
#[test]
#[ignore = "P315 probe: which bound fires first on every silent cell"]
fn probe_p315_which_bound_fires_first() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut only_window = 0usize;
    let mut only_frag = 0usize;
    let mut both = 0usize;
    let mut firsts: BTreeMap<u8, String> = BTreeMap::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                let (answer, steps) = p315_sweep_variant(cell, &bits, Some(40), Some(10), None);
                if answer.is_some() {
                    continue;
                }
                let stepped = usize::try_from(steps + 1).unwrap_or_default();
                let next_offset = cell.offset + 4 * (steps + 1);
                let next_frag = usize::from(cell.xrow) * 2 + 2 * stepped;
                let (key, counter) = match (next_offset >= 40, next_frag >= 10) {
                    (true, true) => (2u8, &mut both),
                    (true, false) => (1, &mut only_window),
                    (false, true) => (0, &mut only_frag),
                    (false, false) => continue,
                };
                *counter += 1;
                firsts.entry(key).or_insert_with(|| {
                    format!(
                        "set {set} fine {fine} dy {:+} xdiff {:+}（xrow {} yrow {} offset {:>2}，走了 {steps} 步）",
                        cell.dy,
                        cell.xdiff,
                        cell.xrow,
                        cell.yrow,
                        cell.offset
                    )
                });
            }
        }
    }
    println!(
        "生产哑格（49 × 980 累计）的终止归因：只片段到界 {only_frag}／只窗口到界 {only_window}／同时到界 {both}"
    );
    for (key, row) in &firsts {
        let label = match key {
            0 => "只片段到界",
            1 => "只窗口到界",
            _ => "同时到界",
        };
        println!("  {label} 首例：{row}");
    }
}

/// P315 探针 6：**两枚都撤**时那条循环还停不停——数撞工装步天花板（16 步）的格数，
/// 并按 `offset` 列出，验证"窗口那枚是唯一的终止条件"这句话的**反面**：撤掉窗口界后
/// 片段界仍然终止一切；只撤片段界时窗口界也终止一切；两枚同时撤才出现不终止。
#[test]
#[ignore = "P315 probe: with both bounds gone the loop never terminates"]
fn probe_p315_both_gone_never_terminates() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut hung: BTreeMap<i16, usize> = BTreeMap::new();
    let mut answered: BTreeMap<i16, usize> = BTreeMap::new();
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                let (answer, steps) =
                    p315_sweep_variant(cell, &bits, None, None, Some(P315_STEP_CEILING));
                match answer {
                    Some(_) => {
                        *answered.entry(cell.offset).or_default() += 1;
                    }
                    None => {
                        if steps >= P315_STEP_CEILING {
                            *hung.entry(cell.offset).or_default() += 1;
                        }
                    }
                }
            }
        }
    }
    println!("两枚都撤：16 步天花板内答话的格按 offset 分布");
    for (offset, count) in &answered {
        println!(
            "  off {offset:>2}：答 {count:>4} 格／不终止 {:>4} 格",
            hung.get(offset).copied().unwrap_or(0)
        );
    }
    println!(
        "合计：答 {} 格／撞到天花板（不终止）{} 格",
        answered.values().sum::<usize>(),
        hung.values().sum::<usize>()
    );
}

/// P315 探针 7：**界外的东西域侧到底供不起供得起**——把"只撤窗口界"多答的格按答话用的
/// 窗口下标是否还在 `FLIER_BMP_WINDOW = 95` 里分堆，再按片段字节是否还在十字节图形里分堆；
/// 反过来把"只撤片段界"多答的格做同样的两堆。两侧的可表达性由此不再靠嘴说。
#[test]
#[ignore = "P315 probe: is what lies past each bound expressible on the domain side"]
fn probe_p315_domain_side_expressibility() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut w_in_window = 0usize;
    let mut w_past_window = 0usize;
    let mut w_in_fragment = 0usize;
    let mut w_past_fragment = 0usize;
    let mut w_total = 0usize;
    let mut f_total = 0usize;
    let mut f_in_window = 0usize;
    let mut f_past_window = 0usize;
    let mut f_in_fragment = 0usize;
    let mut f_past_fragment = 0usize;
    let mut ceiling_single = 0usize;
    let mut ceiling_both = 0usize;
    let mut answered_both = 0usize;
    let mut total = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                total += 1;
                let q = p315_quartet(&frag, cell, &bits);
                ceiling_both += usize::from(q.hit_ceiling);
                answered_both += usize::from(q.uncapped.is_some());
                for variant in [
                    p315_sweep_variant(cell, &bits, None, Some(10), Some(P315_STEP_CEILING)),
                    p315_sweep_variant(cell, &bits, Some(40), None, Some(P315_STEP_CEILING)),
                ] {
                    ceiling_single +=
                        usize::from(variant.0.is_none() && variant.1 >= P315_STEP_CEILING);
                }
                if q.prod.is_some() {
                    continue;
                }
                if let Some((_, _, _, frag_byte, index)) = q.no_window {
                    w_total += 1;
                    if usize::try_from(index).unwrap_or(usize::MAX)
                        < sabotage_domain::FLIER_BMP_WINDOW
                    {
                        w_in_window += 1;
                    } else {
                        w_past_window += 1;
                    }
                    if frag_byte < 10 {
                        w_in_fragment += 1;
                    } else {
                        w_past_fragment += 1;
                    }
                }
                if let Some((_, _, _, frag_byte, index)) = q.no_fragment {
                    f_total += 1;
                    if usize::try_from(index).unwrap_or(usize::MAX)
                        < sabotage_domain::FLIER_BMP_WINDOW
                    {
                        f_in_window += 1;
                    } else {
                        f_past_window += 1;
                    }
                    if frag_byte < 10 {
                        f_in_fragment += 1;
                    } else {
                        f_past_fragment += 1;
                    }
                }
            }
        }
    }
    println!("只撤窗口界多答 {w_total} 格：窗口下标 <95 {w_in_window}／≥95 {w_past_window}｜片段字节 <10 {w_in_fragment}／≥10 {w_past_fragment}");
    println!("只撤片段界多答 {f_total} 格：窗口下标 <95 {f_in_window}／≥95 {f_past_window}｜片段字节 <10 {f_in_fragment}／≥10 {f_past_fragment}");
    println!(
        "单撤任一枚上界（各跑一遍，共 {} 次）撞工装天花板：{ceiling_single}",
        total * 2
    );
    println!("两枚都撤：答 {answered_both}／撞天花板 {ceiling_both}／合计 {total}");
}

// ---------------------------------------------------------------------------
// P315 证人
// ---------------------------------------------------------------------------

/// P315 证人一：**两枚上界的"多答"分账一边倒**。
///
/// 49 张片段图形 × 980 格（14 行 `dy -4..=+9` × 5 列 `xdiff -1..=+3` × 姿态
/// `st ∈ {2,4}` × `pix 0..=6`）＝ 48,020 格，每格跑四种上界组合。表里逐行是
/// `[fine, 生产答, 只撤窗口界多答, 两枚都撤撞天花板]`（实测）。三条同时成立：
/// ① 只撤**窗口**那枚（`$55F5 CPY #$28`）多答 **8,911** 格；
/// ② 只撤**片段**那枚（`$55F9 CPX #$0A`）多答 **0** 格——不是那枚上界没用，而是它的
///    界外域侧供不出东西（见证人二），工装的宽缓冲只能填暗；
/// ③ "两枚都撤才多答"也 **0** 格 ⇒ 撤窗口一枚就已经拿到全部可拿的多答，**两枚不叠加**。
/// 另外每格都用生产件本体复核过（`harness_mismatch`），48,020 格零例外。
#[test]
fn the_two_sweep_bounds_split_their_extra_answers_one_sided() {
    // [fine, 生产答, 只撤窗口界多答, 两枚都撤撞天花板]
    const CENSUS: [[usize; 4]; 49] = [
        [0, 0, 0, 980],     // set 0 fine 0
        [1, 0, 0, 980],     // set 0 fine 1
        [2, 0, 0, 980],     // set 0 fine 2
        [3, 0, 0, 980],     // set 0 fine 3
        [4, 0, 0, 980],     // set 0 fine 4
        [5, 0, 0, 980],     // set 0 fine 5
        [6, 0, 0, 980],     // set 0 fine 6
        [0, 101, 142, 737], // set 1 fine 0
        [1, 101, 142, 737], // set 1 fine 1
        [2, 103, 142, 735], // set 1 fine 2
        [3, 101, 143, 736], // set 1 fine 3
        [4, 107, 158, 715], // set 1 fine 4
        [5, 105, 158, 717], // set 1 fine 5
        [6, 104, 164, 712], // set 1 fine 6
        [0, 162, 191, 627], // set 2 fine 0
        [1, 170, 236, 574], // set 2 fine 1
        [2, 133, 187, 660], // set 2 fine 2
        [3, 168, 226, 586], // set 2 fine 3
        [4, 208, 239, 533], // set 2 fine 4
        [5, 170, 233, 577], // set 2 fine 5
        [6, 164, 210, 606], // set 2 fine 6
        [0, 233, 275, 472], // set 3 fine 0
        [1, 225, 255, 500], // set 3 fine 1
        [2, 226, 263, 491], // set 3 fine 2
        [3, 231, 259, 490], // set 3 fine 3
        [4, 232, 270, 478], // set 3 fine 4
        [5, 233, 280, 467], // set 3 fine 5
        [6, 229, 279, 472], // set 3 fine 6
        [0, 382, 151, 447], // set 4 fine 0
        [1, 382, 155, 443], // set 4 fine 1
        [2, 259, 291, 430], // set 4 fine 2
        [3, 246, 281, 453], // set 4 fine 3
        [4, 271, 285, 424], // set 4 fine 4
        [5, 254, 307, 419], // set 4 fine 5
        [6, 236, 279, 465], // set 4 fine 6
        [0, 510, 145, 325], // set 5 fine 0
        [1, 488, 158, 334], // set 5 fine 1
        [2, 455, 182, 343], // set 5 fine 2
        [3, 334, 339, 307], // set 5 fine 3
        [4, 453, 155, 372], // set 5 fine 4
        [5, 308, 330, 342], // set 5 fine 5
        [6, 320, 345, 315], // set 5 fine 6
        [0, 520, 150, 310], // set 6 fine 0
        [1, 504, 112, 364], // set 6 fine 1
        [2, 506, 114, 360], // set 6 fine 2
        [3, 551, 163, 266], // set 6 fine 3
        [4, 517, 137, 326], // set 6 fine 4
        [5, 509, 167, 304], // set 6 fine 5
        [6, 467, 213, 300], // set 6 fine 6
    ];
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut rows: Vec<[usize; 4]> = Vec::with_capacity(49);
    let mut frag_only = 0usize;
    let mut both_only = 0usize;
    let mut mismatch = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            let (mut answered, mut window_only, mut hung) = (0usize, 0usize, 0usize);
            for cell in &cells {
                let q = p315_quartet(&frag, cell, &bits);
                mismatch += usize::from(q.harness_mismatch);
                hung += usize::from(q.hit_ceiling);
                if q.prod.is_some() {
                    answered += 1;
                    continue;
                }
                window_only += usize::from(q.no_window.is_some());
                frag_only += usize::from(q.no_fragment.is_some());
                both_only += usize::from(q.no_window.is_some() && q.no_fragment.is_some());
            }
            rows.push([usize::from(fine), answered, window_only, hung]);
        }
    }
    assert_eq!(rows, CENSUS.to_vec(), "49 张图形的分账表必须逐行复现");
    assert_eq!(frag_only, 0, "只撤片段界在 48,020 格里一格也不多答");
    assert_eq!(
        both_only, 0,
        "两枚都撤并不比只撤窗口界多答——两枚上界的多答不叠加"
    );
    assert_eq!(mismatch, 0, "工装克隆与生产件本体必须逐格同值");
    assert_eq!(
        rows.iter().map(|row| row[1]).sum::<usize>(),
        11_978,
        "生产件在这 48,020 格上答 11,978 格"
    );
    assert_eq!(
        rows.iter().map(|row| row[2]).sum::<usize>(),
        8_911,
        "只撤窗口界累计多答 8,911 格"
    );
}

/// P315 证人二：**两枚上界的界外不是一回事**。
///
/// * 窗口那枚的界外仍是**图形**：`FLIER_BMP_WINDOW = 95` 装得下。只撤窗口界多答的
///   8,911 格里，答话用的窗口下标 **7,089 格 < 95**（域侧缓冲里就是真图形字节）、
///   **1,822 格 ≥ 95**（越出域侧缓冲，工装照 `fill_window` 填 `$FF`）；而这些格的
///   片段字节**全部 < 10**——窗口侧多答的没有一格需要界外片段。
/// * 片段那枚的界外**域侧根本无法表达**：生产件的签名收 `&[u8; 10]`，第 11 个字节起
///   在 ROM 里是 `$0080..` 的本例程 scratch。工装只能填暗，于是"只撤片段界多答 0 格"
///   读作**无法表达**而不是"界外读空"。反证：把界外字节钉成 `$7f`（＝假设 scratch 有亮位），
///   撤掉片段界后 set 3 fine 3 的字节 10／11／12／13 各能多答 110／111／132／132 格，
///   而**同样这四处钉亮在生产上界下多答 0 格**——被吃掉的是能答的格，不是空读。
#[test]
fn what_lies_past_the_window_bound_is_still_art_while_the_fragment_bound_is_not() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    // (1) 只撤窗口界的多答：窗口下标在/不在域侧 95 字节里，片段字节是否越界。
    let mut window_in = 0usize;
    let mut window_out = 0usize;
    let mut fragment_past_ten = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                let q = p315_quartet(&frag, cell, &bits);
                if q.prod.is_some() {
                    continue;
                }
                let Some((_, _, _, frag_byte, index)) = q.no_window else {
                    continue;
                };
                if usize::try_from(index).unwrap_or(usize::MAX) < sabotage_domain::FLIER_BMP_WINDOW
                {
                    window_in += 1;
                } else {
                    window_out += 1;
                }
                fragment_past_ten += usize::from(frag_byte >= 10);
            }
        }
    }
    assert_eq!(
        window_in, 7_089,
        "窗口界外仍是域侧 95 字节窗口里的真图形：7,089 格"
    );
    assert_eq!(
        window_out, 1_822,
        "越出 95 字节的那部分是工装填充，不是域侧图形：1,822 格"
    );
    assert_eq!(fragment_past_ten, 0, "窗口侧多答的格不需要任何界外片段字节");
    // (2) 具名格：窗口下标 40 落在真图形里，且这格确实是工装与生产件同源的哑格。
    let bits = p315_widen(&shrapnel_bitmap(1, 0));
    let named = cells
        .iter()
        .find(|cell| cell.status == 2 && cell.pix == 6 && cell.dy == 3 && cell.xdiff == 2)
        .expect("dy +3 xdiff +2 姿态 (2,6) 必须在表内");
    let q = p315_quartet(&frag, named, &bits);
    assert_eq!(q.prod, None, "这格生产件答不出来");
    assert_eq!(
        q.no_window,
        Some((0, 2, 0, 4, 40)),
        "只撤窗口界后它答在步 2 首测、片段字节 4、窗口下标 40"
    );
    use sabotage_domain::flier_art::{
        flier_sprite_ptr, FLIER_ART, FLIER_ART_BASE, FLIER_ART_BYTES,
    };
    let ptr = flier_sprite_ptr(named.fliers[0].old_status, named.fliers[0].old_x_pixel)
        .expect("姿态 (2,6) 该有精灵指针");
    let start = usize::from(ptr)
        .checked_sub(usize::from(FLIER_ART_BASE))
        .expect("指针应落在图形区里");
    assert!(
        40 < FLIER_ART_BYTES - start,
        "窗口下标 40 仍在拷进来的精灵图形里，不是填充字节"
    );
    assert_eq!(
        named.window[40],
        FLIER_ART[start + 40],
        "生产件的 95 字节窗口在第 40 格读到的就是这段真图形"
    );
    assert_eq!(
        p315_sweep_variant(named, &bits, Some(95), Some(10), None).0,
        q.no_window,
        "窗口界挪到域侧宽度 95 就已经能拿到这格——界外不是虚无，是图形"
    );
    // (3) 片段界外：钉亮界外字节后，只有撤掉片段界才问得到。
    let base_bits = shrapnel_bitmap(3, 3);
    let mut extra_with_bound = 0usize;
    let mut extra_without_bound = [0usize; 4];
    for (slot, index) in (10usize..14).enumerate() {
        let mut bits = p315_widen(&base_bits);
        p315_poke_frag(&mut bits, index, 0x7f);
        for cell in &cells {
            let plain =
                p315_sweep_variant(cell, &p315_widen(&base_bits), Some(40), Some(10), None).0;
            let bounded = p315_sweep_variant(cell, &bits, Some(40), Some(10), None).0;
            let relaxed = p315_sweep_variant(cell, &bits, Some(40), None, None).0;
            extra_with_bound += usize::from(plain.is_none() && bounded.is_some());
            extra_without_bound[slot] += usize::from(plain.is_none() && relaxed.is_some());
        }
    }
    assert_eq!(
        extra_with_bound, 0,
        "界外字节再亮，生产上界（片段界 10）也从不问第 11 个字节"
    );
    assert_eq!(
        extra_without_bound,
        [110, 111, 132, 132],
        "撤掉片段界才问得到：字节 10/11/12/13 各多答这么多格"
    );
}

/// P315 证人三：**这两枚上界是那条扫掠的全部终止条件**。
///
/// 48,020 格 × 三种跑法：
/// ① 只撤窗口界（片段界 10 还在）与只撤片段界（窗口界 40 还在）**各跑一遍，共 96,040 次，
///    撞工装步天花板 16 的次数是 0** —— 剩下那枚独自就把循环收住了；
/// ② 两枚都撤：**27,131 格**在 16 步里根本没停过（ROM 里 `INY` 从 `$FF` 绕回 `$00`，
///    `CPY #$28` 的 `BCS` 再也置不起来），20,889 格靠运气在天花板内撞上亮位。
///    不终止的格子铺满全部 50 个 `offset`，最密的 `offset 3` 有 3,258 格；
/// ③ 生产哑的 36,042 格里，终止那一步的归因是**只片段到界 14,436／只窗口到界 20,357／
///    同时到界 1,249** —— 两枚上界各自都是相当一部分格的唯一刹车。
#[test]
fn taking_both_sweep_bounds_away_leaves_the_sweep_with_no_stopping_condition() {
    let (_probe, frag, _base) = p307_base();
    let cells = p315_cells(&frag);
    let mut single_ceiling = 0usize;
    let mut hung = 0usize;
    let mut answered = 0usize;
    let mut worst_offset = (-1i16, 0usize);
    let mut hung_by_offset: BTreeMap<i16, usize> = BTreeMap::new();
    let mut only_window = 0usize;
    let mut only_frag = 0usize;
    let mut both = 0usize;
    for set in 0u8..7 {
        for fine in 0u8..7 {
            let bits = p315_widen(&shrapnel_bitmap(set, fine));
            for cell in &cells {
                for variant in [
                    p315_sweep_variant(cell, &bits, None, Some(10), Some(P315_STEP_CEILING)),
                    p315_sweep_variant(cell, &bits, Some(40), None, Some(P315_STEP_CEILING)),
                ] {
                    single_ceiling +=
                        usize::from(variant.0.is_none() && variant.1 >= P315_STEP_CEILING);
                }
                let uncapped =
                    p315_sweep_variant(cell, &bits, None, None, Some(P315_STEP_CEILING)).0;
                match uncapped {
                    Some(_) => answered += 1,
                    None => {
                        hung += 1;
                        let row = hung_by_offset.entry(cell.offset).or_default();
                        *row += 1;
                        if *row > worst_offset.1 {
                            worst_offset = (cell.offset, *row);
                        }
                    }
                }
                let (prod, prod_steps) = p315_sweep_variant(cell, &bits, Some(40), Some(10), None);
                if prod.is_some() {
                    continue;
                }
                let stepped = usize::try_from(prod_steps + 1).unwrap_or_default();
                match (
                    cell.offset + 4 * (prod_steps + 1) >= 40,
                    usize::from(cell.xrow) * 2 + 2 * stepped >= 10,
                ) {
                    (true, true) => both += 1,
                    (true, false) => only_window += 1,
                    (false, true) => only_frag += 1,
                    (false, false) => {}
                }
            }
        }
    }
    assert_eq!(
        single_ceiling, 0,
        "只撤一枚上界时另一枚独自终止一切：96,040 次跑法零次撞天花板"
    );
    assert_eq!(answered + hung, 48_020, "两种结局铺满全部格");
    assert_eq!(
        answered, 20_889,
        "两枚都撤也只有 20,889 格侥幸在天花板内撞上亮位"
    );
    assert_eq!(hung, 27_131, "两枚都撤：27,131 格在 16 步里根本没停过");
    assert_eq!(hung_by_offset.len(), 50, "不终止的格铺满全部 50 个 offset");
    assert_eq!(
        hung_by_offset[&3], 3_258,
        "最密的 offset 3 有 3,258 格不终止"
    );
    assert_eq!(worst_offset, (3, 3_258), "不终止最密的是 offset 3");
    assert_eq!(
        (only_frag, only_window, both),
        (14_436, 20_357, 1_249),
        "生产哑格的终止归因：只片段到界／只窗口到界／同时到界"
    );
    assert_eq!(
        only_frag + only_window + both,
        48_020 - 11_978,
        "归因三堆合起来 == 生产哑格 36,042"
    );
}

// ---------------------------------------------------------------------------
// P316：片段那枚上界的**界外真值**（机器自己读到的那一段零页）。
//
// P315 把"第 11 个字节起是 `$0080..` 的本例程 scratch、域侧收 `&[u8; 10]` 根本无法表达"
// 写成了结论，但它证的其实是反事实的另一半——"若那里有亮位，撤掉片段界就多答
// 110/111/132/132 格"。机器在那里到底读到什么，P315 没有读。这一批把它读出来：
// 拆熔（[`SemanticMachine::defuse_routines`]）让 ROM 自己从 `$52EE` 走到 `$5552` 的
// 两条读片段字节的指令跟前（正偏移支 `$55D9 LDA $76,X`／第二测 `$55E9`），再一条一条
// 走到 `$560A` 返回，把 `$0076..$0095` 整段抄下来，并记下每一次读的 X／Y。四件事一次问清：
//   ① 头十字节是不是域侧那张图（`sprite_assets_match_the_machine` 已单独钉过，这里当对照）；
//   ② 第 11 个字节起机器读到的是**谁**——`$80`/`$81` 是 `$5460` 停在的那一行**屏幕地址**
//      （★不是 P315 说的"窗口指针"，窗口指针是 `$89`/`$8A`），而 `$89`/`$8A` 本身是
//      **ROM 美术里的直接指针**（域侧那份 95 字节窗口是拷贝，机器没有窗口这个东西）；
//      `$82` = 2·yrow、`$83` = fine、`$84` = 弹片行、`$85` = 弹片槽、`$86` = set、
//      `$87` = 弹片列、`$88` = flier 槽、`$8B` = 窗口偏移、`$8C` = 2·xrow；`$8D` 以远
//      这条扫掠没有写入者；
//   ③ 这些字节 `& $7f` 之后还剩不剩亮位——剩，则 P315 那句"若"要改成"机器在那里读的是亮位"；
//   ④ 机器自己报出的第一次答话坐标（pc＝第几测、X＝片段字节、Y＝窗口下标）与工装台账、
//      生产件三方对照——P314 排队 (5) 说的"测归因仍是单源"在**答话那一次读**上不再单源。
//
// ★拆熔的理由（`lib.rs` 的 `defused` 字段要求写明）：`$52EE` 与 `$5552` 都在融合层里，
// `step()` 平时一口吞掉整条例程，pc 从不在扫掠内部出现（`p306_frame` 一步就走完一整帧）。
// 本工装要的恰恰是"pc 站在那次读片段字节的指令跟前"，只能关掉融合层让 RAM 里的指令一条条走。
// 同一个 RAM、同一套指令，融合层是抄近路不是改语义，所以抄下来的零页就是真机那一刻读到的东西。
// ---------------------------------------------------------------------------

/// P316 工装：真机零页读窗的底。`$0076` ＝ `$5402` 搬来的十字节弹片副本的头。
const P316_ZP_BASE: u16 = 0x0076;

/// P316 工装：读窗宽度。撤掉片段界后扫掠最深读到 `2 * xrow + 2 * (steps - 1) + 1`：
/// `xrow` 最大 3、步数最大 `ceil((40 + 1) / 4) = 11` ⇒ 下标 27 ⇒ `$0091`。读到 `$0095` 兜住。
const P316_ZP_BYTES: usize = 32;

/// P316 工装：扫掠里那两条读片段字节的指令——正偏移支 `$55D9`，第二测 `$55E9`。
const P316_READ_FIRST: u16 = 0x55d9;
const P316_READ_SECOND: u16 = 0x55e9;

/// P316 工装：`$5552` 的两条出口——`$560A` 正常返回（本例程不写零页），`$560B` 命中支
/// （第一件事就是 `$5641 JSR $5402` 把 `$0076..` 重抄一遍，故零页比对必须停在它之前）。
const P316_FLYER_RETURN: u16 = 0x560a;
const P316_FLYER_CLASH: u16 = 0x560b;

/// P316 工装：`$5552` 建窗口指针用的两张 ROM 表——`$641F`/`$6420` 是按 `old_status` 取的
/// 美术基址（lo／hi），`$6418` 是按 `old_x_pixel`（精灵槽号）取的子图偏移。
const P316_FLIER_ADDRS_LO: u16 = 0x641f;
const P316_FLIER_ADDRS_HI: u16 = 0x6420;
const P316_FLIER_BMP_OFF: u16 = 0x6418;

/// P316 工装：一块板在"摆 flier 之前"的完整状态。拆熔走查会真跑 `$52EE` 的第一趟
/// （移动＋擦＋画），RAM 与弹片记录必然被改；下一格必须从同一块板出发——实测不复位
/// 则第 2 格起弹片已被上一趟挪走，`$5460` 的屏幕门关，`$5552` 根本不被调用。
struct P316State {
    ram: Vec<u8>,
    cpu: crate::Cpu,
    accesses: u64,
    video: crate::VideoState,
    key: u8,
    key_latched: bool,
}

/// P316 工装：抄一块板的完整状态。
fn p316_state(m: &SemanticMachine) -> P316State {
    P316State {
        ram: m.ram().to_vec(),
        cpu: m.cpu.clone(),
        accesses: m.bus.accesses,
        video: m.bus.video,
        key: m.bus.key,
        key_latched: m.bus.key_latched,
    }
}

/// P316 工装：把一块板放回抄本那一刻。
fn p316_restore(m: &mut SemanticMachine, state: &P316State) {
    m.bus.ram[..].copy_from_slice(&state.ram);
    m.cpu = state.cpu.clone();
    m.bus.accesses = state.accesses;
    m.bus.video = state.video;
    m.bus.key = state.key;
    m.bus.key_latched = state.key_latched;
}

/// P316 工装：抄 `$0076..$0095`——片段界内与界外，机器实际读得到的那一段零页。
fn p316_zeropage(m: &SemanticMachine) -> [u8; P316_ZP_BYTES] {
    std::array::from_fn(|k| m.peek(P316_ZP_BASE + u16::try_from(k).expect("读窗在 u16 内")))
}

/// P316 工装：门 `$5460` 停下来的那一行屏幕地址——它把 hires 行指针写进 `$80`/`$81`，
/// 停在**第一个**"片段位 ∧ 页墨"的字节上，而那一行就是 `$0076 + 字节下标 / 2` 那一行。
/// 本板只在 `p310_art_board` 钉过那一处墨，所以停下的行可由片段图形算出：头一个亮字节的
/// 行号 `lit / 2`。★P315 把 `$80`/`$81` 记成"窗口指针"不准——窗口指针是 `$89`/`$8A`。
fn p316_gate(m: &SemanticMachine, frag: &Shrapnel, bits: &[u8; 10]) -> u16 {
    let lit = (0..10usize)
        .find(|&k| bits[k] & 0x7f != 0)
        .expect("板上有亮字节才有门");
    line(m, frag.y.wrapping_add((lit / 2) as u8))
}

/// P316 工装：一格扫掠的机器实录。`reads` 是每一次读片段字节的 `(pc, X, Y)`——
/// `pc` 分第几测（`$55D9` 首测／`$55E9` 第二测），`X` 就是它读的片段字节下标，
/// `Y` 就是它读的窗口下标（ROM 自己的两个变址寄存器，不经过任何工装换算）。
/// `answer` 是把控制流送去 `$560B` 的那一次读；`drift` 是扫掠途中零页与首次抄本不同的
/// 读数次数（期望恒 0——这条扫掠不写 `$0076..$0095`）。
#[derive(Clone, Debug)]
struct P316Sweep {
    reads: Vec<(u16, u8, u8)>,
    answer: Option<(u16, u8, u8)>,
    first_zp: [u8; P316_ZP_BYTES],
    last_zp: [u8; P316_ZP_BYTES],
    drift: usize,
    steps: u32,
}

/// P316 工装：把一格放回板上，摆上这格唯一的那枚 flier，拆熔，让 ROM 从 `$52EE` 自己
/// 走到 `$5552` 走完（`$560A` 返回或 `$560B` 命中），沿途记录每一次读片段字节。
fn p316_sweep_walk(m: &mut SemanticMachine, state: &P316State, cell: &P315Cell) -> P316Sweep {
    p316_restore(m, state);
    p307_write_fliers(m, &cell.fliers);
    let was_fused = m.defuse_routines(true);
    arm_call(m, FRAME_ENTRY);
    let mut sweep = P316Sweep {
        reads: Vec::new(),
        answer: None,
        first_zp: [0; P316_ZP_BYTES],
        last_zp: [0; P316_ZP_BYTES],
        drift: 0,
        steps: 0,
    };
    for steps in 0..400_000u32 {
        let pc = m.cpu.pc;
        if pc == P316_READ_FIRST || pc == P316_READ_SECOND {
            let zp = p316_zeropage(m);
            if sweep.reads.is_empty() {
                sweep.first_zp = zp;
            } else if zp != sweep.first_zp {
                sweep.drift += 1;
            }
            sweep.reads.push((pc, m.cpu.x, m.cpu.y));
        } else if pc == P316_FLYER_CLASH {
            sweep.answer = sweep.reads.last().copied();
            sweep.steps = steps;
            sweep.last_zp = p316_zeropage(m);
            break;
        } else if pc == P316_FLYER_RETURN {
            sweep.steps = steps;
            sweep.last_zp = p316_zeropage(m);
            break;
        } else if pc == RETURN_STUB {
            panic!("从 $52EE 走到 RTS 也没进 $5552 的扫掠：屏幕门或 parity 门没开");
        }
        m.step();
    }
    m.defuse_routines(was_fused);
    assert!(
        !sweep.reads.is_empty(),
        "400,000 条指令内没走到扫掠的第一次读（pc {:04X}）",
        m.cpu.pc
    );
    sweep
}

/// P316 工装：把机器实录折成工装口径的答话坐标 `(槽, 步, 第几测, 片段字节, 窗口下标)`。
/// 片段字节阶梯 `X = 2 * xrow + 2 * step + 测`，反解即得步与测；`Y` 是 ROM 的字节变址，
/// 非负时与工装口径同值（负偏移的首测 ROM 根本不读，见 `$55D7 BMI`）。
fn p316_answer(cell: &P315Cell, read: (u16, u8, u8)) -> Option<P315Answer> {
    let (pc, x, y) = read;
    let test = if pc == P316_READ_FIRST { 0u8 } else { 1u8 };
    let base = usize::from(cell.xrow) * 2;
    let asked = usize::from(x);
    if asked < base + usize::from(test) {
        return None;
    }
    let step = i16::try_from((asked - base - usize::from(test)) / 2).unwrap_or(i16::MAX);
    Some((0, step, test, asked, i16::from(y)))
}

/// P316 工装：把真机零页抄本铺成工装宽的片段缓冲——`$0076` 起那 32 字节就是机器在片段
/// 界内／界外读得到的东西；`$0096` 以远这格根本读不到（最深下标 27），填暗并照登。
fn p316_scratch_bits(zp: &[u8; P316_ZP_BYTES]) -> [u8; P315_FRAG] {
    let mut out = [0u8; P315_FRAG];
    out[..P316_ZP_BYTES].copy_from_slice(zp);
    out
}

/// P316 工装：一格里 `$0080..$008C` 这十三字节**应该**是谁——按反汇编的写入者算，不给机器
/// 打分，只用来判断"抄本里的这个字节确实是本帧某个已知写入者留下的，而不是上一帧的残渣"。
/// `None` ＝这一段里没有本例程的写入者，值属于更早的代码。
///
/// ★`gate` 是 [`p316_gate`]：`$80`/`$81` 装的是 `$5460` 停在的那一行**屏幕地址**，
/// P315 把它记成"窗口指针"不准——窗口指针是 `$89`/`$8A`，且那是 ROM 美术的直接指针。
fn p316_zp_owner(
    cell: &P315Cell,
    frag: &Shrapnel,
    gate: u16,
) -> [(usize, Option<u8>); P316_ZP_BYTES] {
    use sabotage_domain::flier_art::flier_sprite_ptr;
    let ptr = flier_sprite_ptr(cell.status, cell.pix).expect("表内姿态都有精灵指针");
    let mut owners = [(0usize, None); P316_ZP_BYTES];
    owners[10] = (10, Some(gate as u8));
    owners[11] = (11, Some((gate >> 8) as u8));
    owners[12] = (12, Some(cell.yrow * 2));
    owners[13] = (13, Some(frag.x_pixel_x8 >> 3));
    owners[14] = (14, Some(frag.y));
    owners[15] = (15, Some(0));
    owners[16] = (16, Some(frag.status));
    owners[17] = (17, Some(frag.x_column));
    owners[18] = (18, Some(0));
    owners[19] = (19, Some(ptr as u8));
    owners[20] = (20, Some((ptr >> 8) as u8));
    owners[21] = (21, Some(cell.offset as u8));
    owners[22] = (22, Some(cell.xrow * 2));
    owners
}

/// P316 工装：ROM 自己按 `$55B8`/`$55BD` 那两条指令算法建出来的窗口指针。
fn p316_rom_window_ptr(m: &SemanticMachine, old_status: u8, old_x_pixel: u8) -> u16 {
    let lo = u16::from(m.peek(P316_FLIER_ADDRS_LO + u16::from(old_status)));
    let hi = u16::from(m.peek(P316_FLIER_ADDRS_HI + u16::from(old_status)));
    let off = u16::from(m.peek(P316_FLIER_BMP_OFF + u16::from(old_x_pixel)));
    let sum = lo + off;
    let carry = u16::from(sum > 0xff);
    (sum & 0xff) | ((hi + carry) << 8)
}

/// P316 探针 1：真机在扫掠里的 `$0076..$0095`——逐字节归因＋亮位普查＋零页稳定性＋
/// 机器/工装/生产三方答话对照。板＝`p310_art_board(3, 3)`，980 格。
#[test]
#[ignore = "P316 probe: attribute the machine's own zero page during the sweep"]
fn probe_p316_machine_scratch_attribution() {
    let (mut m, frag, bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let gate = p316_gate(&m, &frag, &bits);
    let wide = p315_widen(&bits);
    println!(
        "板 set 3 fine 3：frag.y {} 列 {} 像素 x8 {}｜门停在行地址 {:04X}",
        frag.y, frag.x_column, frag.x_pixel_x8, gate
    );
    let mut copy_bad = 0usize;
    let mut owner_bad: BTreeMap<usize, usize> = BTreeMap::new();
    let mut lit: BTreeMap<usize, usize> = BTreeMap::new();
    let mut values: [BTreeSet<u8>; P316_ZP_BYTES] = std::array::from_fn(|_| BTreeSet::new());
    let mut gate_variants: BTreeSet<u16> = BTreeSet::new();
    let mut ptr_variants: BTreeSet<u16> = BTreeSet::new();
    let mut pc_bad = 0usize;
    let mut drift = 0usize;
    let mut beyond = 0usize;
    let mut deepest = 0u8;
    let mut answered = 0usize;
    let mut answer_bad = 0usize;
    let mut harness_bad = 0usize;
    let mut reads_total = 0usize;
    for (index, cell) in cells.iter().enumerate() {
        let sweep = p316_sweep_walk(&mut m, &state, cell);
        let zp = sweep.first_zp;
        reads_total += sweep.reads.len();
        gate_variants.insert(u16::from(zp[10]) | (u16::from(zp[11]) << 8));
        ptr_variants.insert(u16::from(zp[19]) | (u16::from(zp[20]) << 8));
        copy_bad += usize::from(zp[..10] != bits[..]);
        drift += sweep.drift;
        for (pc, x, _y) in &sweep.reads {
            beyond += usize::from(*x >= 10);
            deepest = deepest.max(*x);
            let expect = if *pc == P316_READ_FIRST {
                cell.offset >= 0
            } else {
                cell.offset != 3
            };
            pc_bad += usize::from(!expect);
        }
        for (slot, owner) in p316_zp_owner(cell, &frag, gate).iter().enumerate() {
            if let Some(want) = owner.1 {
                if zp[slot] != want {
                    *owner_bad.entry(slot).or_default() += 1;
                }
            }
        }
        for (slot, byte) in zp.iter().enumerate() {
            values[slot].insert(*byte);
            if slot >= 10 && byte & 0x7f != 0 {
                *lit.entry(slot).or_default() += 1;
            }
        }
        let variant = p315_sweep_variant(cell, &wide, Some(40), Some(10), None).0;
        harness_bad += usize::from(p315_prod(&frag, cell, &wide) != variant.map(|a| a.0));
        match (sweep.answer, variant) {
            (Some(read), Some(want)) => {
                answered += 1;
                if p316_answer(cell, read).as_ref() != Some(&want) {
                    answer_bad += 1;
                    if answer_bad <= 4 {
                        println!(
                            "  答话不符 姿态({},{}) dy {:+} xdiff {:+} off {}：机器 {:?} → {:?}｜工装 {:?}",
                            cell.status, cell.pix, cell.dy, cell.xdiff, cell.offset, read,
                            p316_answer(cell, read), want
                        );
                    }
                }
            }
            (None, None) => {}
            (Some(read), None) => {
                answer_bad += 1;
                println!(
                    "  机器答话而工装沉默 姿态({},{}) dy {:+} xdiff {:+}：{:?}",
                    cell.status, cell.pix, cell.dy, cell.xdiff, read
                );
            }
            (None, Some(want)) => {
                answer_bad += 1;
                println!(
                    "  工装答话而机器沉默 姿态({},{}) dy {:+} xdiff {:+}：{:?}",
                    cell.status, cell.pix, cell.dy, cell.xdiff, want
                );
            }
        }
        if index < 2 {
            println!(
                "姿态({},{}) dy {:+} xdiff {:+} off {} xrow {} yrow {}｜首读 {:04X}｜读 {} 次｜走了 {} 条",
                cell.status, cell.pix, cell.dy, cell.xdiff, cell.offset, cell.xrow, cell.yrow,
                sweep.reads[0].0, sweep.reads.len(), sweep.steps
            );
            let owners = p316_zp_owner(cell, &frag, gate);
            for (slot, byte) in zp.iter().enumerate() {
                println!(
                    "  {} 下标 {:>2} ${:02X} = {:02X}｜{}｜亮{}",
                    if slot < 10 { "  " } else { "★" },
                    slot,
                    P316_ZP_BASE + u16::try_from(slot).expect("下标在 u16 内"),
                    byte,
                    match owners[slot].1 {
                        Some(want) => format!("应 {:02X}", want),
                        None => "无写入者".to_string(),
                    },
                    if byte & 0x7f != 0 { "是" } else { "否" },
                );
            }
        }
    }
    println!(
        "980 格：头十字节与域侧图形不符 {copy_bad}｜归因不符 {owner_bad:?}｜零页漂移 {drift}｜界外读次数 {beyond}｜最深片段字节 {deepest}｜总读次数 {reads_total}"
    );
    println!(
        "答话：机器 {answered}｜机器≠工装 {answer_bad}｜工装≠生产 {harness_bad}｜首测 pc 与门不符 {pc_bad}"
    );
    println!("门行地址取值 {gate_variants:04X?}｜窗口指针取值 {ptr_variants:04X?}");
    println!("界外各下标亮位格数：{lit:?}");
    for (slot, set) in values.iter().enumerate().skip(10) {
        println!(
            "  下标 {slot:>2} ${:02X} 取值 {set:02X?}",
            P316_ZP_BASE + u16::try_from(slot).expect("下标在 u16 内")
        );
    }
}

/// P316 探针 2：拿**真 scratch** 重问 P315 的第 (2) 问——980 格 × 四张片段图形，片段界
/// 撤掉之后界外读的是机器自己的 scratch（不是填暗），各多答几格。
#[test]
#[ignore = "P316 probe: re-ask the fragment-bound relaxation with the machine's real scratch"]
fn probe_p316_real_scratch_extra_answers() {
    for &(set, fine) in &[(3u8, 3u8), (3u8, 5u8), (3u8, 0u8), (6u8, 6u8)] {
        let (mut m, frag, bits) = p310_art_board(set, fine);
        let cells = p315_cells(&frag);
        let state = p316_state(&m);
        let dark = p315_widen(&bits);
        let mut prod = 0usize;
        let mut extra_dark = 0usize;
        let mut extra_real = 0usize;
        let mut differ = 0usize;
        let mut lit_outside = 0usize;
        let mut by_byte: BTreeMap<usize, usize> = BTreeMap::new();
        let mut by_cell: BTreeMap<(i16, i8), usize> = BTreeMap::new();
        let mut rows: Vec<String> = Vec::new();
        for cell in &cells {
            let sweep = p316_sweep_walk(&mut m, &state, cell);
            let real = p316_scratch_bits(&sweep.first_zp);
            lit_outside += usize::from((10..P316_ZP_BYTES).any(|k| real[k] & 0x7f != 0));
            let plain = p315_sweep_variant(cell, &dark, Some(40), Some(10), None).0;
            let relaxed_dark = p315_sweep_variant(cell, &dark, Some(40), None, None).0;
            let relaxed_real = p315_sweep_variant(cell, &real, Some(40), None, None).0;
            prod += usize::from(plain.is_some());
            extra_dark += usize::from(plain.is_none() && relaxed_dark.is_some());
            let extra = usize::from(plain.is_none() && relaxed_real.is_some());
            extra_real += extra;
            differ += usize::from(relaxed_dark != relaxed_real);
            if extra != 0 {
                if let Some((_slot, _step, _test, frag_byte, _index)) = relaxed_real {
                    *by_byte.entry(frag_byte).or_default() += 1;
                    *by_cell.entry((cell.dy, cell.xdiff)).or_default() += 1;
                }
            }
            if plain.is_none() && rows.len() < 8 {
                if let Some((_slot, step, test, frag_byte, index)) = relaxed_real {
                    rows.push(format!(
                        "  姿态({},{}) dy {:+} xdiff {:+} off {} → 步{step}测{test}片{frag_byte}窗{index}｜片段字节 {:02X} 窗口 {:02X}",
                        cell.status, cell.pix, cell.dy, cell.xdiff, cell.offset,
                        real[frag_byte],
                        cell.window[usize::try_from(index).unwrap_or(0)]
                    ));
                }
            }
        }
        println!(
            "set {set} fine {fine}：生产答 {prod}｜填暗撤片段界多答 {extra_dark}｜真 scratch 撤片段界多答 {extra_real}｜两者答话不同的格 {differ}｜界外有亮位的格 {lit_outside}"
        );
        println!("  多答的片段字节：{by_byte:?}");
        println!("  多答的格子（dy,xdiff）：{by_cell:?}");
        for row in rows {
            println!("{row}");
        }
    }
}

/// P316 探针 3：`40` 这枚上界与 flier 美术几何的关系（P315 排队 (5)）。
/// 读 ROM 自己的两张表＋`$688A test_flier_shot` 的指令字节，并核真机 `$89`/`$8A` 是不是
/// **ROM 美术里的直接指针**（域侧那份 95 字节窗口是拷贝）。
#[test]
#[ignore = "P316 probe: the ROM geometry behind the 40-byte window bound"]
fn probe_p316_rom_art_geometry() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let bases: Vec<(u8, u16)> = (0..8u8)
        .map(|status| {
            let lo = u16::from(m.peek(P316_FLIER_ADDRS_LO + u16::from(status)));
            let hi = u16::from(m.peek(P316_FLIER_ADDRS_HI + u16::from(status)));
            (status, lo | (hi << 8))
        })
        .collect();
    println!("flier_addrs（ROM 按 old_status 取的那对字节）：{bases:04X?}");
    let distinct: Vec<(u8, u16)> = bases
        .iter()
        .step_by(2)
        .map(|(status, base)| (*status, *base))
        .collect();
    let deltas: Vec<i32> = distinct
        .windows(2)
        .map(|w| i32::from(w[1].1) - i32::from(w[0].1))
        .collect();
    println!("偶 status 的基址 {distinct:04X?}｜相邻差 {deltas:?}");
    let steps: Vec<u16> = (0..7u8)
        .map(|k| u16::from(m.peek(P316_FLIER_BMP_OFF + u16::from(k))))
        .collect();
    let step_deltas: Vec<u16> = steps.windows(2).map(|w| w[1] - w[0]).collect();
    println!("flier_bmp_off（按 old_x_pixel 槽号）{steps:02X?}｜步长 {step_deltas:?}");
    let shrp: Vec<u16> = (0..7u8)
        .map(|k| {
            let lo = u16::from(m.peek(0x5658 + 2 * u16::from(k)));
            let hi = u16::from(m.peek(0x5659 + 2 * u16::from(k)));
            lo | (hi << 8)
        })
        .collect();
    let shrp_deltas: Vec<i32> = shrp
        .windows(2)
        .map(|w| i32::from(w[1]) - i32::from(w[0]))
        .collect();
    println!("shrapnel_addrs（按 set）{shrp:04X?}｜相邻差 {shrp_deltas:?}");
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut pointer_bad = 0usize;
    let mut inside_art = 0usize;
    let mut ptr_set: BTreeSet<u16> = BTreeSet::new();
    for cell in &cells {
        let sweep = p316_sweep_walk(&mut m, &state, cell);
        let zp = sweep.first_zp;
        let ptr = u16::from(zp[19]) | (u16::from(zp[20]) << 8);
        pointer_bad += usize::from(
            ptr != p316_rom_window_ptr(&m, cell.fliers[0].old_status, cell.fliers[0].old_x_pixel),
        );
        inside_art += usize::from((0x642A_u16..=0x6772 + 0xF0).contains(&ptr));
        ptr_set.insert(ptr);
    }
    println!(
        "980 格：窗口指针≠ROM 表算出的指针 {pointer_bad}｜指针落在美术段内 {inside_art}｜指针取值 {ptr_set:04X?}"
    );
    println!(
        "相邻指针差：{:?}",
        ptr_set
            .iter()
            .zip(ptr_set.iter().skip(1))
            .map(|(a, b)| i16::try_from(i32::from(*b) - i32::from(*a)).unwrap_or(i16::MAX))
            .collect::<Vec<i16>>()
    );
    let erased: Vec<u8> = (0x688au16..0x688au16 + 4).map(|a| m.peek(a)).collect();
    println!("$688A test_flier_shot 头四字节 {erased:02X?}（代码段被擦成 $FF，指令字节问不出来）");
}

/// P316 证人一：**片段界外那二十来个字节是谁的**——机器自己在扫掠那一刻的零页台账。
///
/// 板＝`p310_art_board(3, 3)`（弹片行 18、列 5、像素 x8 24），格集＝980 格。每格先把**整块板**
/// 复位（★拆熔走查会真跑 `$52EE` 的第一趟：移动＋擦＋画，弹片记录被挪走；不复位则第 2 格起
/// 屏幕门 `$5460` 关，`$5552` 根本不被调用），再摆上这格唯一的那枚 flier、拆熔，让 RAM 里的
/// 指令从 `$52EE` 自己走到 `$5552` 的扫掠（实测走到第一次读片段字节约 3155 条指令），在第一次
/// 读那一刻抄下 `$0076..$0095` 整段。钉七件事（全部 980 格实测）：
///
/// * `$80`/`$81` ＝ **`$5460` 停在的那一行 hires 屏幕地址**，980 格恒 `$2D00`（＝ `line(19)`，
///   本板唯一亮字节在第 1 行）。★不是 P315 记的"窗口指针"——窗口指针是 `$89`/`$8A`；
/// * `$89`/`$8A` 是 **ROM 美术里的直接指针**：与按 `$55B8`/`$55BD` 那两条指令（`$641F`/`$6420`
///   基址＋`$6418` 偏移）算出的指针 **980 格零例外相同**，取值只有 14 个且正是 `$642A + 40k`。
///   域侧那份 95 字节窗口是**拷贝**——机器没有"窗口"这个东西；
/// * `40` 这枚窗口上界与 `FLIER_SUB_IMAGE` 相等**不是巧合**（P315 排队 (5) 的答复）：`$6418`
///   那七字节按精灵槽号给 `[00,28,50,78,A0,C8,F0]`，相邻差**恒 40**；`$641F` 的偶 status 基址
///   相邻差**恒 280 = 7 × 40**；整段美术 `FLIER_ART_BYTES = 1120 = 4 块 × 7 槽 × 40 字节`。
///   片段那枚同理：`$5658` 的弹片子图基址相邻差**恒 70 = 7 × 10**，10 就是片段图形的字节宽度
///   ⇒ 两枚上界各等于**自己那张子图的字节数**，扫掠"到界"就是"走完这张子图"；
/// * 头十字节 ≡ 域侧那张片段图形（0 例不符）；
/// * `$82..$8C` 的归因表 980 格零例外（`$82` = 2·yrow、`$83` = fine、`$84` = 弹片行、
///   `$85` = 弹片槽、`$86` = set、`$87` = 弹片列、`$88` = flier 槽、`$89`/`$8A` = 美术指针、
///   `$8B` = 窗口偏移、`$8C` = 2·xrow），且扫掠途中零页**不漂移**（0 次）；
/// * 机器自己**从不**越片段上界：3,231 次读里下标 ≥ 10 的 0 次，最深 9；
/// * `$8D`/`$8E` 恒 `$FF` 且这段里没有本例程的写入者（照登，归属留白）。
#[test]
fn what_lies_past_the_fragment_bound_is_this_routines_own_scratch() {
    let (mut m, frag, bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let gate = p316_gate(&m, &frag, &bits);
    assert_eq!(
        gate,
        line(&m, frag.y + 1),
        "本板唯一的亮字节在片段第 1 行，门必须停在 frag.y + 1 那一行"
    );
    assert_eq!(gate, 0x2d00, "门行地址实测 $2D00");

    // ---- ROM 侧几何：三张表既是 ROM 字节，也与域侧常量逐字节相同 ----
    let rom_off: Vec<u8> = (0..7u8)
        .map(|slot| m.peek(P316_FLIER_BMP_OFF + u16::from(slot)))
        .collect();
    assert_eq!(
        rom_off,
        sabotage_domain::FLIER_BMP_OFF_TABLE.to_vec(),
        "$6418 那七字节就是域侧 FLIER_BMP_OFF_TABLE"
    );
    let off_diffs: Vec<u16> = rom_off
        .windows(2)
        .map(|pair| u16::from(pair[1]) - u16::from(pair[0]))
        .collect();
    assert_eq!(
        off_diffs,
        vec![40; 6],
        "相邻精灵槽的子图偏移差恒 40 == FLIER_SUB_IMAGE ⇒ 窗口上界就是子图宽度"
    );
    let rom_addrs: Vec<u8> = (0..10u8)
        .map(|k| m.peek(P316_FLIER_ADDRS_LO + u16::from(k)))
        .collect();
    assert_eq!(
        rom_addrs,
        sabotage_domain::FLIER_ADDRS_TABLE.to_vec(),
        "$641F 那十字节（重叠字节对）就是域侧 FLIER_ADDRS_TABLE"
    );
    let mut blocks: Vec<u16> = Vec::new();
    for status in [0u8, 2, 4, 6, 8] {
        blocks.push(p316_rom_window_ptr(&m, status, 0));
    }
    assert_eq!(
        blocks,
        vec![0x642a, 0x642a, 0x6542, 0x665a, 0x6772],
        "姿态块基址：status 0 与 2 共用第一块"
    );
    let block_diffs: Vec<i32> = blocks
        .windows(2)
        .map(|pair| i32::from(pair[1]) - i32::from(pair[0]))
        .collect();
    assert_eq!(
        block_diffs,
        vec![0, 280, 280, 280],
        "相邻姿态块差 280 = 7 槽 × 40 字节"
    );
    assert_eq!(
        sabotage_domain::FLIER_ART_BYTES,
        4 * 7 * sabotage_domain::FLIER_SUB_IMAGE,
        "整段美术 1120 = 4 块 × 7 槽 × 40 字节"
    );
    let rom_shrp: Vec<u16> = (0..7u8)
        .map(|set| {
            let lo = u16::from(m.peek(0x5658 + 2 * u16::from(set)));
            let hi = u16::from(m.peek(0x5659 + 2 * u16::from(set)));
            lo | (hi << 8)
        })
        .collect();
    assert_eq!(
        rom_shrp,
        sabotage_domain::rules::SHRAPNEL_SET_BASES.to_vec(),
        "$5658 那七对字节就是域侧 SHRAPNEL_SET_BASES"
    );
    let shrp_diffs: Vec<i32> = rom_shrp
        .windows(2)
        .map(|pair| i32::from(pair[1]) - i32::from(pair[0]))
        .collect();
    assert_eq!(
        shrp_diffs,
        vec![70; 6],
        "弹片侧子图基址相邻差恒 70 = 7 行 × 10 字节 ⇒ 片段上界就是那张子图的字节数"
    );
    assert_eq!(
        70,
        7 * bits.len(),
        "10 = 片段图形的字节宽度（生产件签名收的 `&[u8; 10]`）"
    );

    // ---- 980 格走查：机器自己的零页 ----
    let mut copy_bad = 0usize;
    let mut owner_bad = 0usize;
    let mut gate_bad = 0usize;
    let mut ptr_bad = 0usize;
    let mut drift = 0usize;
    let mut beyond = 0usize;
    let mut deepest = 0u8;
    let mut reads_total = 0usize;
    let mut ptr_set: BTreeSet<u16> = BTreeSet::new();
    let mut values: [BTreeSet<u8>; P316_ZP_BYTES] = std::array::from_fn(|_| BTreeSet::new());
    for cell in &cells {
        let sweep = p316_sweep_walk(&mut m, &state, cell);
        let zp = sweep.first_zp;
        copy_bad += usize::from(zp[..10] != bits[..]);
        let row_addr = u16::from(zp[10]) | (u16::from(zp[11]) << 8);
        let window_ptr = u16::from(zp[19]) | (u16::from(zp[20]) << 8);
        gate_bad += usize::from(row_addr != gate);
        ptr_bad += usize::from(
            window_ptr
                != p316_rom_window_ptr(&m, cell.fliers[0].old_status, cell.fliers[0].old_x_pixel),
        );
        ptr_set.insert(window_ptr);
        drift += sweep.drift;
        for (_pc, x, _y) in &sweep.reads {
            beyond += usize::from(*x >= 10);
            deepest = deepest.max(*x);
        }
        reads_total += sweep.reads.len();
        for (slot, owner) in p316_zp_owner(cell, &frag, gate).iter().enumerate() {
            if let Some(want) = owner.1 {
                owner_bad += usize::from(zp[slot] != want);
            }
        }
        for (slot, byte) in zp.iter().enumerate() {
            values[slot].insert(*byte);
        }
    }
    assert_eq!(copy_bad, 0, "头十字节 980 格全等于域侧那张片段图形");
    assert_eq!(owner_bad, 0, "$82..$8C 的写入者归因 980 格零例外");
    assert_eq!(
        gate_bad, 0,
        "$80/$81 恒等于门 $5460 停在的那一行屏幕地址，不是窗口指针"
    );
    assert_eq!(
        ptr_bad, 0,
        "$89/$8A 恒等于 ROM 两张表算出的直接指针，也等于域侧 flier_sprite_ptr"
    );
    assert_eq!(drift, 0, "这条扫掠不写 $0076..$0095：零页在扫掠途中不漂移");
    assert_eq!(beyond, 0, "机器自己从不读片段第 11 个字节之后");
    assert_eq!(deepest, 9, "最深只到第 10 个字节");
    assert_eq!(reads_total, 3231, "980 格总读次数");

    let ptrs: Vec<u16> = ptr_set.iter().copied().collect();
    assert_eq!(ptrs.len(), 14, "窗口指针只有 14 个取值");
    assert_eq!(
        ptrs[0],
        sabotage_domain::FLIER_ART_BASE,
        "最小取值是美术段头"
    );
    let ptr_diffs: Vec<i16> = ptrs
        .windows(2)
        .map(|pair| i16::try_from(i32::from(pair[1]) - i32::from(pair[0])).unwrap_or(i16::MAX))
        .collect();
    assert_eq!(
        ptr_diffs,
        vec![40; 13],
        "14 个指针＝同一张子图上按槽号步进 40 的直接指针"
    );

    let single = |byte: u8| -> BTreeSet<u8> { [byte].into_iter().collect() };
    assert_eq!(values[10], single(0x00), "$80 ＝ 门行地址 lo");
    assert_eq!(values[11], single(0x2d), "$81 ＝ 门行地址 hi");
    assert_eq!(values[13], single(3), "$83 ＝ 片段图的 fine 档");
    assert_eq!(values[14], single(18), "$84 ＝ 弹片行 frag.y");
    assert_eq!(values[16], single(3), "$86 ＝ 片段图的 set 档");
    assert_eq!(values[17], single(5), "$87 ＝ 弹片列 frag.x_column");
    assert_eq!(
        values[18],
        single(0),
        "$88 ＝ flier 槽（本板只有槽 0 有精灵）"
    );
    assert_eq!(
        values[20],
        [0x64, 0x65, 0x66].into_iter().collect::<BTreeSet<u8>>(),
        "$8A ＝ 美术指针 hi 的三个取值"
    );
    assert_eq!(
        values[22],
        [0u8, 2, 4, 6, 8].into_iter().collect::<BTreeSet<u8>>(),
        "$8C ＝ 2·xrow"
    );
    assert_eq!(
        values[23],
        single(0xff),
        "$8D 恒 $FF：这段里没有本例程的写入者"
    );
    assert_eq!(
        values[24],
        single(0xff),
        "$8E 恒 $FF：这段里没有本例程的写入者"
    );
    assert_eq!(
        values[12],
        (0..10u8).map(|k| k * 2).collect::<BTreeSet<u8>>(),
        "$82 ＝ 2·yrow，走满 0..9 十档"
    );
}

/// P316 证人二：**答话那一次读的归因不再单源**——机器自己的 `pc`/`X`/`Y` 就是台账。
///
/// P314 排队 (5) 说"遮挡的测归因仍是镜像单源"：`(第几测, 片段字节, 窗口下标)` 此前只有
/// 工装克隆一家说话。本证人让 **ROM 自己**报：`pc` 落在 `$55D9` 还是 `$55E9` 决定第几测，
/// `X` 就是它读的片段字节下标，`Y` 就是它读的窗口下标——ROM 自己的变址寄存器，不经过任何
/// 工装换算。板＝`p310_art_board(3, 3)`，980 格：
/// * 机器答话 **231** 格，与工装台账、生产件 [`shrapnel_hits_flier`] **三方 0 不符**；
/// * 两道门在 `pc` 上的形状 0 不符：首读出现在 `$55D9` ⇒ `offset >= 0`（否则 `$55D7 BMI`
///   跳过首测），出现在 `$55E9` ⇒ `offset != 3`（`$55E5 CMP #$03`／`$55E7 BEQ` 跳过第二测）；
/// * ★**首读落在第二测 ⇔ 窗口偏移为负**，两个计数各 **70** 且相等——负偏移只出自
///   `xdiff -1` 那一列（列差 `-1`）且 `yrow == 0` 的档：`dy -4/-3/-2/-1` 走 `xrow` 分支把
///   `yrow` 归零，`dy == 0` 本来就 `yrow == 0`；5 档 dy × 2 姿态 × 7 槽 ＝ 70 格；
/// * 答话的 231 格里 **197** 格出自首测那条读指令、**34** 格出自第二测；
/// * 两枚具名格的读台账逐条钉死（各只读 1 次，拆熔后从 `$52EE` 走到收尾 3155 条指令）：
///   (2,0)/dy -4/xdiff -1 读 `X=9, Y=0` 后被片段上界 `CPX #$0A` 收住，机器与工装**同哑**；
///   表内第一枚答话的格 (4,0)/dy -3/xdiff -1 读 `X=7, Y=0` → 槽 0、步 0、第二测、窗口第 0 字节。
#[test]
fn the_sweeps_own_index_registers_are_the_ledger_everyone_agrees_on() {
    let (mut m, frag, bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let wide = p315_widen(&bits);
    let mut answered = 0usize;
    let mut answer_bad = 0usize;
    let mut harness_bad = 0usize;
    let mut pc_bad = 0usize;
    let mut first_second = 0usize;
    let mut offset_negative = 0usize;
    let mut answer_first = 0usize;
    let mut answer_second = 0usize;
    for cell in &cells {
        let sweep = p316_sweep_walk(&mut m, &state, cell);
        let variant = p315_sweep_variant(cell, &wide, Some(40), Some(10), None).0;
        harness_bad += usize::from(p315_prod(&frag, cell, &wide) != variant.map(|answer| answer.0));
        offset_negative += usize::from(cell.offset < 0);
        first_second += usize::from(sweep.reads[0].0 == P316_READ_SECOND);
        for (pc, _x, _y) in &sweep.reads {
            let expect = if *pc == P316_READ_FIRST {
                cell.offset >= 0
            } else {
                cell.offset != 3
            };
            pc_bad += usize::from(!expect);
        }
        match (sweep.answer, variant) {
            (Some(read), Some(want)) => {
                answered += 1;
                answer_bad += usize::from(p316_answer(cell, read).as_ref() != Some(&want));
                answer_first += usize::from(read.0 == P316_READ_FIRST);
                answer_second += usize::from(read.0 == P316_READ_SECOND);
            }
            (None, None) => {}
            (Some(_), None) | (None, Some(_)) => answer_bad += 1,
        }
    }
    assert_eq!(answered, 231, "机器自己答话 231 格");
    assert_eq!(answer_bad, 0, "机器自报的答话坐标 ≡ 工装台账：980 格零不符");
    assert_eq!(harness_bad, 0, "工装台账 ≡ 生产件本体：980 格零不符");
    assert_eq!(pc_bad, 0, "两次读的 pc 与 ROM 那两道门的条件式完全一致");
    assert_eq!(
        offset_negative, 70,
        "窗口偏移为负的格：xdiff -1 列 × dy -4..0 五档 × 2 姿态 × 7 槽"
    );
    assert_eq!(first_second, 70, "首读落在 $55E9（第二测）的格");
    assert_eq!(
        first_second, offset_negative,
        "★首读落在第二测 ⇔ 窗口偏移为负（$55D7 BMI 跳过首测）"
    );
    assert_eq!(
        answer_first + answer_second,
        231,
        "答话必出自这两条读指令之一"
    );

    let named = cells
        .iter()
        .find(|cell| cell.status == 2 && cell.pix == 0 && cell.dy == -4 && cell.xdiff == -1)
        .expect("dy -4 xdiff -1 姿态 (2,0) 必须在表内");
    assert!(named.offset < 0, "这格的窗口偏移为负");
    let sweep = p316_sweep_walk(&mut m, &state, named);
    assert_eq!(sweep.reads.len(), 1, "这格整趟扫掠只读一次片段字节");
    assert_eq!(
        sweep.reads[0].0, P316_READ_SECOND,
        "首读就是第二测那条读指令——首测被 $55D7 BMI 跳过"
    );
    assert_eq!(
        sweep.steps, 3155,
        "拆熔后从 $52EE 走到扫掠收尾共 3155 条指令"
    );
    let variant = p315_sweep_variant(named, &wide, Some(40), Some(10), None).0;
    let machine = sweep.answer.and_then(|read| p316_answer(named, read));
    assert_eq!(machine, variant, "这格机器自报的答话坐标与工装台账同值");
    assert_eq!(
        p315_prod(&frag, named, &wide),
        variant.map(|answer| answer.0),
        "生产件本体的答话槽号与工装一致"
    );
    assert_eq!(
        (answer_first, answer_second),
        (197, 34),
        "231 格答话里 197 格出自首测那条读指令、34 格出自第二测"
    );
    assert_eq!(
        sweep.reads[0],
        (P316_READ_SECOND, 9, 0),
        "具名格的读台账：X = 2·xrow + 2·步 0 + 第二测 = 9，Y = 窗口第 0 字节"
    );
    assert_eq!(
        p316_answer(named, sweep.reads[0]),
        Some((0, 0, 1, 9, 0)),
        "把机器实录折成工装口径：槽 0、步 0、第二测、片段字节 9、窗口下标 0"
    );
    assert_eq!(
        machine, None,
        "这格机器与工装同哑：读完第 10 个字节（X=9）后 X 进位到 10，片段上界 CPX #$0A 收住"
    );
    let hitter = cells
        .iter()
        .find(|cell| cell.status == 4 && cell.pix == 0 && cell.dy == -3 && cell.xdiff == -1)
        .expect("dy -3 xdiff -1 姿态 (4,0) 必须在表内");
    let hit = p316_sweep_walk(&mut m, &state, hitter);
    assert_eq!(
        hit.reads,
        vec![(P316_READ_SECOND, 7, 0)],
        "这格也只读一次片段字节"
    );
    assert_eq!(
        hit.answer.and_then(|read| p316_answer(hitter, read)),
        Some((0, 0, 1, 7, 0)),
        "机器自报：槽 0、步 0、第二测、片段字节 7、窗口下标 0"
    );
    assert_eq!(
        p315_prod(&frag, hitter, &wide),
        Some(0),
        "生产件本体对这格答槽 0——三方在具名格上同值"
    );
}

/// P316 证人三：**撤掉片段界，只有拿机器自己的 scratch 才多答**。
///
/// P315 证人二只证到反事实的一半："**若**界外有亮位，撤掉片段界就多答 110/111/132/132 格"。
/// 界外到底有没有亮位，P315 没读。本证人读完了——四块板 × 980 格，每格用**它自己**那趟
/// 扫掠抄下来的 `$0076..$0095` 当片段缓冲：
///
/// * 界外**处处有亮位**：980/980 格的 `$0080..$0095` 里都有 `& $7f != 0` 的字节；
/// * 填暗（P315 的工装口径）撤片段界多答 **0** 格；换成真 scratch 多答 **214/211/213/143**
///   格 ⇒ P315 那句"若"要改成"机器在那里读到的就是亮位"；
/// * 多答用的界外字节**全部有名有姓**：`(set,fine) = (3,3)` 那 214 格里 210 格的字节值等于
///   本例程自己的归因值——`$87` 弹片列、`$89` 窗口指针 lo、`$8B` 窗口偏移…⇒
///   **"撤掉片段界"= 让 ROM 拿自己的零页指针当片段图形来答话**；
/// * 剩 4 格用的是 `$8D`/`$8E`（恒 `$FF`，这段里没有本例程的写入者），照登为归属留白；
/// * ★同一片刻机器**自己**的界外读次数是 **0**——"多答"是改 ROM 才有的反事实，不是机器现状。
#[test]
fn relaxing_the_fragment_bound_extra_answers_only_with_the_machines_own_scratch() {
    // 每行＝[生产答, 填暗撤片段界多答, 真 scratch 撤片段界多答, 两者答话不同, 界外有亮位格数]
    const CENSUS: [[usize; 5]; 4] = [
        [231, 0, 214, 214, 980], // set 3 fine 3
        [233, 0, 211, 211, 980], // set 3 fine 5
        [233, 0, 213, 213, 980], // set 3 fine 0
        [467, 0, 143, 143, 980], // set 6 fine 6
    ];
    let mut rows: Vec<[usize; 5]> = Vec::new();
    let mut expect_bytes: BTreeMap<usize, usize> = BTreeMap::new();
    let mut expect_cells: BTreeMap<(i16, i8), usize> = BTreeMap::new();
    let mut owner_named = 0usize;
    let mut owner_none = 0usize;
    let mut value_bad = 0usize;
    let mut stale_pair = 0usize;
    let mut beyond = 0usize;
    for &(set, fine) in &[(3u8, 3u8), (3u8, 5u8), (3u8, 0u8), (6u8, 6u8)] {
        let (mut m, frag, bits) = p310_art_board(set, fine);
        let cells = p315_cells(&frag);
        let state = p316_state(&m);
        let gate = p316_gate(&m, &frag, &bits);
        let dark = p315_widen(&bits);
        let detail = set == 3 && fine == 3;
        let mut by_byte: BTreeMap<usize, usize> = BTreeMap::new();
        let mut by_cell: BTreeMap<(i16, i8), usize> = BTreeMap::new();
        let mut prod = 0usize;
        let mut extra_dark = 0usize;
        let mut extra_real = 0usize;
        let mut differ = 0usize;
        let mut lit_outside = 0usize;
        for cell in &cells {
            let sweep = p316_sweep_walk(&mut m, &state, cell);
            let real = p316_scratch_bits(&sweep.first_zp);
            lit_outside += usize::from((10..P316_ZP_BYTES).any(|k| real[k] & 0x7f != 0));
            beyond += usize::from(sweep.reads.iter().any(|(_pc, x, _y)| *x >= 10));
            let plain = p315_sweep_variant(cell, &dark, Some(40), Some(10), None).0;
            let relaxed_dark = p315_sweep_variant(cell, &dark, Some(40), None, None).0;
            let relaxed_real = p315_sweep_variant(cell, &real, Some(40), None, None).0;
            prod += usize::from(plain.is_some());
            extra_dark += usize::from(plain.is_none() && relaxed_dark.is_some());
            let extra = usize::from(plain.is_none() && relaxed_real.is_some());
            extra_real += extra;
            differ += usize::from(relaxed_dark != relaxed_real);
            let used = if extra != 0 && detail {
                relaxed_real
            } else {
                None
            };
            if let Some((_slot, _step, _test, frag_byte, _index)) = used {
                *by_byte.entry(frag_byte).or_default() += 1;
                *by_cell.entry((cell.dy, cell.xdiff)).or_default() += 1;
                stale_pair += usize::from(sweep.first_zp[23] == 0xff && sweep.first_zp[24] == 0xff);
                match p316_zp_owner(cell, &frag, gate)[frag_byte].1 {
                    Some(want) => {
                        owner_named += 1;
                        value_bad += usize::from(real[frag_byte] != want);
                    }
                    None => owner_none += 1,
                }
            }
        }
        rows.push([prod, extra_dark, extra_real, differ, lit_outside]);
        if detail {
            expect_bytes = by_byte;
            expect_cells = by_cell;
        }
    }
    assert_eq!(rows, CENSUS.to_vec(), "四块板的分账表必须逐行复现");
    assert_eq!(
        CENSUS.iter().map(|row| row[1]).sum::<usize>(),
        0,
        "填暗口径下撤片段界一格也不多答——那读的是工装填出来的虚无"
    );
    assert_eq!(
        CENSUS.iter().map(|row| row[4]).sum::<usize>(),
        3_920,
        "四块板 3,920 格界外全都有亮位"
    );
    assert_eq!(
        beyond, 0,
        "机器自己的 3,920 次走查里界外读次数 0 ⇒ 撤界是改 ROM 的反事实"
    );
    assert_eq!(
        expect_bytes,
        [
            (11usize, 91usize),
            (12, 1),
            (13, 18),
            (14, 60),
            (16, 12),
            (17, 10),
            (19, 10),
            (20, 1),
            (21, 7),
            (23, 3),
            (24, 1)
        ]
        .into_iter()
        .collect::<BTreeMap<usize, usize>>(),
        "set 3 fine 3 的 214 格多答用的界外字节普查"
    );
    assert_eq!(owner_named + owner_none, 214, "多答的 214 格每一格都归过因");
    assert_eq!(owner_named, 210, "210 格用的是本例程自己写下的字节");
    assert_eq!(
        value_bad, 0,
        "这些字节的值与归因写入者逐格相同：机器答的是自己的指针/偏移"
    );
    assert_eq!(
        owner_none, 4,
        "4 格用的是 $8D/$8E——这段里没有本例程写入者的 $FF"
    );
    assert_eq!(stale_pair, 214, "这 214 格里 $8D/$8E 恒 $FF");
    assert_eq!(
        expect_cells.values().sum::<usize>(),
        214,
        "多答的格子按 (dy, xdiff) 汇总仍是 214"
    );
    assert_eq!(expect_cells.len(), 27, "多答铺在 27 个 (dy, xdiff) 上");
    assert_eq!(
        expect_cells[&(-4, 2)],
        14,
        "最密的一档 dy -4 xdiff +2 有 14 格"
    );
    assert_eq!(
        expect_cells[&(2, -1)],
        4,
        "最疏的角落 dy +2 xdiff -1 有 4 格"
    );
}

// ---------------------------------------------------------------------------
// P317：`$008D`/`$008E` 到底是谁写的——P316 那 4 格"没有写入者的 $FF"要收口。
//
// P316 只看了 `$5552` 那一段，于是把这对零页记成"本段里没有写入者"。反汇编里
// 全 ROM 有**两枚**写入者，而且**含义不同**：
//   * `$5420 draw_shrap_frag`：`$542C STA $8D`／`$5431 STA $8E` 取的是
//     `colors_even $5646,X`／`colors_odd $5647,X`——**弹片的偶列／奇列颜色掩码**；
//     `$5449 AND $8D`／`$5453 AND $8E` 拿它去遮弹片位。
//   * `$6368 erase_draw_flier`：`$63A3 STA $8E`／`$63A8 STA $8D` 取的是
//     `hires_addr_hi $4D5E,X`／`hires_addr_lo $4E1E,X`——**第二枚屏幕行指针**。
// 同一个零页地址被两条例程按两种意思复用 ⇒ "值相等"根本不足以定归因，必须问
// **最后一次写入者是谁**。本批的工装就把这件事做成机器自报：逐条指令比对
// `$0076..$0095`，每一次变化归到刚执行的那条指令的 pc 上。
//
// ★拆熔的理由同 P316（`lib.rs` 的 `defused` 字段要求写明）：`$52EE`／`$5552`／`$5420`
// 都在融合层里，`step()` 平时一口吞掉整条例程，pc 从不在这些地址上出现；要问
// "哪条指令写的"只能关掉融合层，让 RAM 里的指令一条条走。同一个语义，抄近路不是改语义。
// ---------------------------------------------------------------------------

/// P317 工装：一次零页变化的实录——写它的那条指令的 pc、`$0076..$0095` 里的下标、前后值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct P317Write {
    pc: u16,
    index: usize,
    from: u8,
    to: u8,
}

/// P317 工装：要盯着"到底有没有执行"的六条指令——两枚 `$8D`/`$8E` 写入者的入口
/// （`$5420 draw_shrap_frag`／`$6368 erase_draw_flier`）和它们手里那四条 `STA`。
/// ★`STA` 写进去的值与原值相同时 RAM 一点没变，光比对零页变化**看不见它**；
/// "从没被写"与"写了个同值"只有 pc 到访次数能把两者分开。
const P317_WATCH: [u16; 6] = [0x5420, 0x542C, 0x5431, 0x6368, 0x63A3, 0x63A8];

/// P318 工装：再盯八条——`$8F` 的两枚写入者（`$530A` 在 `update_shrapnel` 第一趟里取
/// `shrp_old_color $58EA,X`、`$536A` 在第二趟的 `UpdateShrapnel_NoColl` 里取 `shrp_color
/// $58A4,X`），以及飞艇擦画一族（`$6301` 是 `$6368` 全 ROM 唯一的调用点，`$6368` 是入口，
/// `$63A3`/`$63A8` 是那两条把屏幕行地址写进 `$8E`/`$8D` 的 `STA`）。★再加两条用**别的
/// 意义**碰这段零页的：`$636C STA $85`（弹片路上 `$85` 是槽号，在擦画里是 sprite 字节 0）
/// 与 `$6387 STA $88`（弹片路上 `$88` 是 flier 槽计数器，在擦画里也是 sprite 字节）。
/// ★并入 [`p317_zp_trace`] 的到访表：同一条走查同时回答 P317 与 P318 的问题，不重跑。
const P318_WATCH: [u16; 8] = [
    0x530A, 0x536A, 0x6301, 0x6368, 0x63A3, 0x63A8, 0x636C, 0x6387,
];

/// P317 工装：一格（`$52EE` → `$5552` 出口）的实录。
struct P317Trace {
    /// 整帧里 `$0076..$0095` 每一次**值变了**的实录，按发生顺序。
    writes: Vec<P317Write>,
    /// ★归因窗口的截止线：`writes` 的前多少条发生在扫掠第一次读片段字节**之前**。
    /// 只有这一段里的"末写值"才谈得上等于机器读到的值。
    until_first_read: usize,
    /// [`P317_WATCH`] 里每条指令整帧被执行了几次——与"零页有没有因此变化"无关。
    visits: BTreeMap<u16, usize>,
    /// P316 那套扫掠实录；`first_zp` 就是首次读那一刻的 `$0076..$0095`。
    sweep: P316Sweep,
}

impl P317Trace {
    /// 扫掠首次读之前的那些写入——只有这一段能和"读到的值"对账。
    fn before_first_read(&self) -> &[P317Write] {
        &self.writes[..self.until_first_read]
    }

    /// 某条指令整帧被执行的次数。
    fn executions(&self, pc: u16) -> usize {
        self.visits.get(&pc).copied().unwrap_or_default()
    }
}

/// P317 工装：把一段写入实录折成"每个下标最后一次被写的 pc 与末写值"，没写过是 `None`。
fn p317_last_writers(writes: &[P317Write]) -> [Option<(u16, u8)>; P316_ZP_BYTES] {
    let mut last = [None; P316_ZP_BYTES];
    for write in writes {
        last[write.index] = Some((write.pc, write.to));
    }
    last
}

/// P317 工装：走一格（`$52EE` → `$5552` 出口），逐条指令比对 `$0076..$0095`，
/// 把每一次变化归到刚执行的那条指令上；同时记下 [`P317_WATCH`] 的执行次数，
/// 并带回 P316 那套扫掠实录与"首次读之前"这条截止线。
fn p317_zp_trace(m: &mut SemanticMachine, state: &P316State, cell: &P315Cell) -> P317Trace {
    p316_restore(m, state);
    p307_write_fliers(m, &cell.fliers);
    let was_fused = m.defuse_routines(true);
    arm_call(m, FRAME_ENTRY);
    let mut sweep = P316Sweep {
        reads: Vec::new(),
        answer: None,
        first_zp: [0; P316_ZP_BYTES],
        last_zp: [0; P316_ZP_BYTES],
        drift: 0,
        steps: 0,
    };
    let mut writes: Vec<P317Write> = Vec::new();
    let mut visits: BTreeMap<u16, usize> = P317_WATCH
        .iter()
        .chain(P318_WATCH.iter())
        .map(|pc| (*pc, 0usize))
        .collect::<BTreeMap<u16, usize>>();
    let mut until_first_read = 0usize;
    let mut before = p316_zeropage(m);
    for steps in 0..400_000u32 {
        let pc = m.cpu.pc;
        if let Some(count) = visits.get_mut(&pc) {
            *count += 1;
        }
        if pc == P316_READ_FIRST || pc == P316_READ_SECOND {
            let zp = p316_zeropage(m);
            if sweep.reads.is_empty() {
                sweep.first_zp = zp;
                until_first_read = writes.len();
            } else if zp != sweep.first_zp {
                sweep.drift += 1;
            }
            sweep.reads.push((pc, m.cpu.x, m.cpu.y));
        } else if pc == P316_FLYER_CLASH {
            sweep.answer = sweep.reads.last().copied();
            sweep.steps = steps;
            sweep.last_zp = p316_zeropage(m);
            break;
        } else if pc == P316_FLYER_RETURN {
            sweep.steps = steps;
            sweep.last_zp = p316_zeropage(m);
            break;
        } else if pc == RETURN_STUB {
            panic!("从 $52EE 走到 RTS 也没进 $5552 的扫掠：屏幕门或 parity 门没开");
        }
        m.step();
        let after = p316_zeropage(m);
        for (index, (old, now)) in before.into_iter().zip(after).enumerate() {
            if old != now {
                writes.push(P317Write {
                    pc,
                    index,
                    from: old,
                    to: now,
                });
            }
        }
        before = after;
    }
    m.defuse_routines(was_fused);
    assert!(
        !sweep.reads.is_empty(),
        "400,000 条指令内没走到扫掠的第一次读（pc {:04X}）",
        m.cpu.pc
    );
    P317Trace {
        writes,
        until_first_read,
        visits,
        sweep,
    }
}

/// P317 探针 1：一格（板 (3,3) 的第一枚答话格）的整帧实录——`$8D`/`$8E`/`$8F`
/// 的写入序列、六条被盯指令的执行次数、两张 ROM 颜色/行表的真值。
#[test]
#[ignore = "P317 probe: who writes $8D/$8E during the frame, instruction by instruction"]
fn probe_p317_pair_8d_8e_writer_trace() {
    let (mut m, frag, bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let cell = cells
        .iter()
        .find(|c| p315_prod(&frag, c, &p315_widen(&bits)).is_some() && c.dy == -3 && c.xdiff == -1)
        .expect("表内第一枚答话格");
    let trace = p317_zp_trace(&mut m, &state, cell);
    println!(
        "姿态({},{}) dy {:+} xdiff {:+}：整帧零页写入 {} 次｜其中首读之前 {} 次｜扫掠读 {} 次｜steps {}",
        cell.status,
        cell.pix,
        cell.dy,
        cell.xdiff,
        trace.writes.len(),
        trace.until_first_read,
        trace.sweep.reads.len(),
        trace.sweep.steps
    );
    for pc in P317_WATCH {
        println!("  pc {:04X} 整帧执行 {} 次", pc, trace.executions(pc));
    }
    for (label, index) in [("$8D", 23usize), ("$8E", 24usize), ("$8F", 25usize)] {
        let seq: Vec<String> = trace
            .writes
            .iter()
            .filter(|w| w.index == index)
            .map(|w| format!("{:04X}:{:02X}->{:02X}", w.pc, w.from, w.to))
            .collect();
        println!(
            "  {label}（下标 {index}）写入序列：{seq:?}｜首读 {:02X} 出口 {:02X}",
            trace.sweep.first_zp[index], trace.sweep.last_zp[index]
        );
    }
    println!(
        "  $5646..$564A={:02X?}｜$4D5E/$4E1E 头两字节={:02X?}/{:02X?}",
        (0u16..5).map(|k| m.peek(0x5646 + k)).collect::<Vec<u8>>(),
        (0u16..2).map(|k| m.peek(0x4d5e + k)).collect::<Vec<u8>>(),
        (0u16..2).map(|k| m.peek(0x4e1e + k)).collect::<Vec<u8>>(),
    );
}

/// P317 探针 2：980 格上"最后一个写入者"普查，两个窗口对拍——
/// 截到扫掠首次读之前 vs 整帧；顺带看两枚 `$8D`/`$8E` 写入者的执行次数。
#[test]
#[ignore = "P317 probe: last-writer census over 980 cells, first-read window vs whole frame"]
fn probe_p317_writer_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut window_last: BTreeMap<(usize, u16), usize> = BTreeMap::new();
    let mut frame_last: BTreeMap<(usize, u16), usize> = BTreeMap::new();
    let mut window_bad = [0usize; P316_ZP_BYTES];
    let mut frame_bad = [0usize; P316_ZP_BYTES];
    let mut moved = [0usize; P316_ZP_BYTES];
    let mut per_index = [0usize; P316_ZP_BYTES];
    let mut after_first_read = [0usize; P316_ZP_BYTES];
    let mut hist88: BTreeMap<(u16, bool), usize> = BTreeMap::new();
    let mut value_hist: BTreeMap<(usize, u8), usize> = BTreeMap::new();
    let mut draw_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut after_hist: BTreeMap<(bool, usize), usize> = BTreeMap::new();
    let mut total_writes = 0usize;
    let mut total_before = 0usize;
    let mut exec: BTreeMap<u16, usize> = P317_WATCH
        .iter()
        .map(|pc| (*pc, 0usize))
        .collect::<BTreeMap<u16, usize>>();
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        total_writes += trace.writes.len();
        total_before += trace.until_first_read;
        for pc in P317_WATCH {
            if let Some(count) = exec.get_mut(&pc) {
                *count += trace.executions(pc);
            }
        }
        let window = p317_last_writers(trace.before_first_read());
        let frame = p317_last_writers(&trace.writes);
        for (index, ((last, whole), read_value)) in window
            .into_iter()
            .zip(frame)
            .zip(trace.sweep.first_zp)
            .enumerate()
        {
            let key = |who: Option<(u16, u8)>| who.map_or(0, |(pc, _)| pc);
            *window_last.entry((index, key(last))).or_default() += 1;
            *frame_last.entry((index, key(whole))).or_default() += 1;
            window_bad[index] += usize::from(last.is_some_and(|(_, value)| value != read_value));
            frame_bad[index] += usize::from(whole.is_some_and(|(_, value)| value != read_value));
            moved[index] += usize::from(last != whole);
        }
        for (rank, write) in trace.writes.iter().enumerate() {
            per_index[write.index] += 1;
            let before = rank < trace.until_first_read;
            if !before {
                after_first_read[write.index] += 1;
            }
            if write.index == 18 {
                *hist88.entry((write.pc, before)).or_default() += 1;
            }
        }
        for index in [23usize, 24, 25] {
            *value_hist
                .entry((index, trace.sweep.first_zp[index]))
                .or_default() += 1;
        }
        *draw_hist.entry(trace.executions(0x542C)).or_default() += 1;
        let after = trace.writes.len() - trace.until_first_read;
        *after_hist
            .entry((trace.sweep.answer.is_some(), after))
            .or_default() += 1;
    }
    println!(
        "980 格：整帧零页写入 {total_writes} 次｜其中首读之前 {total_before} 次｜末写值≠首读值：截窗 {:?}｜整帧 {:?}",
        window_bad.iter().sum::<usize>(),
        frame_bad.iter().sum::<usize>()
    );
    println!("  两枚写入者整帧执行次数：{exec:04X?}");
    println!("  逐下标写入次数：{per_index:?}");
    println!("  逐下标首读之后的写入次数：{after_first_read:?}");
    println!("  $88 的写入者（pc × 首读之前?）：{hist88:04X?}");
    println!("  $8D/$8E/$8F 首次读到的值分布：{value_hist:?}");
    println!("  $542C 每格执行次数分布（次数→格数）：{draw_hist:?}");
    println!("  首读之后的写入次数（答话?→次数→格数）：{after_hist:?}");
    for index in 0..P316_ZP_BYTES {
        let row = |hist: &BTreeMap<(usize, u16), usize>| -> Vec<(String, usize)> {
            hist.range((index, u16::MIN)..=(index, u16::MAX))
                .map(|((_, pc), n)| (format!("{pc:04X}"), *n))
                .collect()
        };
        println!(
            "  下标 {index:02}（${:02X}）截窗 {:?}｜整帧 {:?}｜两窗末写者不同 {} 格｜末写值≠首读值 截窗 {} 整帧 {}",
            0x76 + index,
            row(&window_last),
            row(&frame_last),
            moved[index],
            window_bad[index],
            frame_bad[index]
        );
    }
}

/// P317 证人一：**"`$8D`/`$8E` 从没被写过"只是工装的口径，不是机器的口径**。
///
/// P316 把扫掠读窗里那 4 格用到的 `$8D`/`$8E`（恒 `$FF`）记成"本段里没有写入者的
/// `$FF`"，并留了归属空白，还把收口留给排队 (5)："写入者要到全 ROM 里问"。现在问完了——
/// 全 ROM 只有两枚 `$8D`/`$8E` 写入者，而**其中一枚每一格都在跑**：
///
/// * `$5420 draw_shrap_frag` 的 `STA` 对 `$542C`/`$5431` 在 980 格里**每格执行 14 次**
///   （与入口 `$5420` 逐格同数——中间没有分支），980 格合计 **13,720** 次；
/// * 可这 13,720 次里 `$8D`/`$8E` 的**值一次都没变过**：它俩写的是
///   `colors_even $5646`／`colors_odd $5647`，而这张颜色掩码表在 ROM 里就是 `$FF,$FF,$FF`
///   （rig 实读 `$5646..$564A = [FF,FF,FF,2A,55]`，与 listing 逐字节相同），
///   `$8D`/`$8E` 的初值也正好是 `$FF` ⇒ 每次写入都是**同值覆写**，RAM 不留痕迹；
/// * 第二枚 `$6368 erase_draw_flier`（把 `$8D`/`$8E` 当第二枚屏幕行指针用）
///   在这 980 格里**一次都没跑**（`$63A3`/`$63A8` 执行 0 次）。
///
/// ★所以 P316 那句要改成：那 4 格用的 `$FF` **不是"没有写入者的 `$FF`"**，而是
/// "跑满每格的第一枚写入者每次都写 `$FF`、第二枚本帧压根没跑"。答话本身不变
/// （值仍是 `$FF`），但**归因的话说反了**：不是没有写入者，是写入者不留痕。
/// ★这也给整条线立了一条工装纪律：**零页 diff 看不见同值覆写**，凡要说"没被写过"，
/// 必须同时报 pc 到访次数——本证人的 `writes == 0` 与 `executions == 14` 就是同一件事的两面。
#[test]
fn a_writer_that_ran_every_cell_can_still_leave_no_trace_in_ram() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut ran_together = 0usize;
    let mut silent_cells = 0usize;
    let mut other_writer_runs = 0usize;
    let mut pair_changed = 0usize;
    let mut value_bad = 0usize;
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        let entry = trace.executions(0x5420);
        let even = trace.executions(0x542C);
        let odd = trace.executions(0x5431);
        assert_eq!(
            (entry, even, odd),
            (14, 14, 14),
            "每格 draw_shrap_frag 的入口与两条 STA 都执行 14 次：入口 {:04X} 写偶列 {:04X} 写奇列 {:04X}",
            entry,
            even,
            odd
        );
        ran_together += even;
        for pc in [0x6368u16, 0x63A3, 0x63A8] {
            other_writer_runs += trace.executions(pc);
        }
        let changed = trace
            .writes
            .iter()
            .filter(|write| write.index == 23 || write.index == 24)
            .count();
        pair_changed += changed;
        silent_cells += usize::from(even > 0 && changed == 0);
        value_bad += usize::from(
            trace.sweep.first_zp[23] != 0xff
                || trace.sweep.first_zp[24] != 0xff
                || trace.sweep.first_zp[25] != 0x00,
        );
    }
    assert_eq!(
        ran_together, 13_720,
        "980 格 × 14 次：STA $8D 一共执行 13,720 次（14 × 980）"
    );
    assert_eq!(
        other_writer_runs, 0,
        "第二枚写入者 $6368 一族在这 980 格里一次没跑"
    );
    assert_eq!(pair_changed, 0, "可 $8D/$8E 的值整帧一次都没变过");
    assert_eq!(
        silent_cells, 980,
        "★逐格都是「跑了写入者、零痕迹」：980 格无一例外"
    );
    assert_eq!(
        value_bad, 0,
        "980 格里首次读到的 $8D/$8E 恒 $FF、$8F 恒 $00"
    );
    let table: Vec<u8> = (0u16..5).map(|k| m.peek(0x5646 + k)).collect();
    assert_eq!(
        table,
        vec![0xff, 0xff, 0xff, 0x2a, 0x55],
        "★同值覆写的来源：colors_even/colors_odd 就是 $FF,$FF,$FF（后两字节是 ground_color，顺带核对表没读错位）"
    );
}

/// P317 证人二的硬码表：`$0076..$0095` 每个下标**在扫掠首次读之前**的最后一个写入者，
/// `pc = 0000` 表示"首读之前从没被写过"；每行 `(pc, 格数)` 之和 ≡ 980。
/// 名字取自反汇编：`$5419 STA $76,X`（十字节弹片副本）、`$546B/$5470`（门 `$5460` 循环体里的
/// 行指针）、`$5464 STX $82`、`$531D/$5337/$533C`（第二趟碎片循环）、`$5496/$549B`
/// （`test_shrp_hit_para` 取 `shrp_y`/`shrp_xhi`）、`$5560 STX $88`（flier 槽计数器）、
/// `$5580/$55A4/$55A8/$55B0/$55BB/$55CB/$55C0/$55CF`（窗口指针与窗口偏移）。
const P317_LAST_WRITERS: [&[(u16, usize)]; P316_ZP_BYTES] = [
    &[(0x5419, 980)],                // $76 弹片副本循环
    &[(0x5419, 980)],                // $77
    &[(0x5419, 980)],                // $78
    &[(0x5419, 980)],                // $79
    &[(0x5419, 980)],                // $7A
    &[(0x5419, 980)],                // $7B
    &[(0x5419, 980)],                // $7C
    &[(0x5419, 980)],                // $7D
    &[(0x5419, 980)],                // $7E
    &[(0x5419, 980)],                // $7F
    &[(0x5470, 980)],                // $80 hires 行指针 lo
    &[(0x546B, 980)],                // $81 hires 行指针 hi
    &[(0x5464, 70), (0x55A8, 910)],  // $82 步长暂存
    &[(0x5337, 980)],                // $83 shrp_xlo_x8 >> 3
    &[(0x5496, 980)],                // $84 shrp_y
    &[(0x531D, 980)],                // $85 碎片槽计数器
    &[(0x533C, 980)],                // $86 shrp_status
    &[(0x549B, 980)],                // $87 shrp_xhi
    &[(0x5560, 980)],                // $88 ★flier 槽计数器（证人三）
    &[(0x55BB, 140), (0x55CB, 840)], // $89 窗口指针 lo
    &[(0x55C0, 770), (0x55CF, 210)], // $8A 窗口指针 hi
    &[(0x5580, 350), (0x55B0, 630)], // $8B 窗口偏移
    &[(0x0000, 700), (0x55A4, 280)], // $8C 行内偏移（700 格没写过）
    &[(0x0000, 980)],                // $8D ★证人一
    &[(0x0000, 980)],                // $8E ★证人一
    &[(0x0000, 980)],                // $8F draw_shrap_frag 的 ADC 数
    &[(0x0000, 980)],                // $90
    &[(0x0000, 980)],                // $91
    &[(0x0000, 980)],                // $92
    &[(0x0000, 980)],                // $93
    &[(0x0000, 980)],                // $94
    &[(0x0000, 980)],                // $95
];

/// P317 证人二：**每个 scratch 字节的归因要落到"首读之前最后一个写入者"这一条指令上**。
///
/// P316 的归因是"值相等即归因"——把机器读到的字节值和工装算出的期望值对上就算数。本证人
/// 换成逐条指令的问法：980 格 × 32 字节，每一次零页变化都归到**刚执行的那条指令**的 pc 上，
/// 再把窗口截在扫掠第一次读片段字节那一刻，取每个下标的最后一个写入者。结果是一张
/// [`P317_LAST_WRITERS`] 硬码表，并且**末写值 ≡ 机器读到的值，31,360 个位置零不符**。
///
/// ★两处自纠：
/// 1. P316 说"`$80`/`$81` 由门 `$5460` 写"——不准。`$5460` 只是入口，真正最后落笔的是它
///    循环体里的 `$546B STA $81`／`$5470 STA $80`（980 格全是这两条）。
/// 2. P316 那张"应该归谁"的表只覆盖了 `$80..$8C`，`$8D` 往上算不出来。现在算完了：
///    `$8D..$95` 首读之前**从没被写过**（`$8D`/`$8E` 为何恒 `$FF` 见证人一，`$8F` 恒 `$00`），
///    所以扫掠撤掉片段界之后读到它们，读的是**开机遗留值**，不是本帧任何指令的产物。
#[test]
fn the_last_writer_of_each_scratch_byte_is_named_before_the_first_read() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut hist: BTreeMap<(usize, u16), usize> = BTreeMap::new();
    let mut value_bad = 0usize;
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        for (index, (last, read_value)) in p317_last_writers(trace.before_first_read())
            .into_iter()
            .zip(trace.sweep.first_zp)
            .enumerate()
        {
            *hist
                .entry((index, last.map_or(0, |(pc, _)| pc)))
                .or_default() += 1;
            value_bad += usize::from(last.is_some_and(|(_, value)| value != read_value));
        }
    }
    for (index, expect) in P317_LAST_WRITERS.into_iter().enumerate() {
        let got: Vec<(u16, usize)> = hist
            .range((index, u16::MIN)..=(index, u16::MAX))
            .map(|((_, pc), count)| (*pc, *count))
            .collect();
        assert_eq!(
            got,
            expect,
            "下标 {index:02}（$00{:02X}）首读之前的最后一个写入者",
            0x76 + index
        );
    }
    assert_eq!(
        value_bad, 0,
        "窗口截在首次读那一刻：末写值 ≡ 机器读到的值，32 × 980 = 31,360 个位置零不符"
    );
}

/// P317 证人三：**"整帧最后一个写入者"只在自家循环计数器这一格上说谎**。
///
/// 证人二把窗口截在扫掠首次读那一刻，于是末写值与读到的值零冲突。本证人是那枚反证：
/// 同一个工装、同 980 格，把窗口退回整帧（P316 的原始口径），就有 **749** 个位置的
/// "末写值"不等于机器首次读到的值——而且**全部集中在一个下标** `$88`，全部出自一条指令：
///
/// * `$5560 STX $88` 是 `test_shrp_hit_flier` 自己的 **flier 槽计数器**；扫掠 `$55D5..$55FB`
///   就嵌在这条循环的体内，读完之后 `$55FD LDA $88` 把槽号取回来加一，继续下一槽；
/// * 所以**哑格**（四槽跑完都没命中，一路走到 `$560A` 出口）在首次读之后还会写 `$88`
///   **三次**（槽 1/2/3），749 格 × 3 = **2,247** 次；★而**答话格**在 `$560B` 命中支当场退出，
///   231 格在首读之后**一次都没写**；
/// * `$88` 整帧共写 10,087 次：`$549F STX $88`（`test_shrp_hit_para` 的槽计数器）6,860 次
///   ＋ `$5560` 首读之前 980 次 ＋ `$5560` 首读之后 2,247 次。首读之前 `$88` 恒为槽 0，
///   整帧末写值却是最后一槽的槽号 ⇒ 差值正好是那 749 格。
///
/// ★结论要写进整条线的口径里：**"值相等"和"最后一个写入者"都不是免费的**——归因窗口
/// 必须截在机器真正去读的那一刻，否则报出来的 pc 属于后面那一轮循环，答的是另一件事。
#[test]
fn the_frame_last_writer_lies_only_about_its_own_loop_counter() {
    // 顺序按 `BTreeMap<(pc, 首读之前?)>` 的键序：`(5560, false)` 排在 `(5560, true)` 前。
    const WRITERS_88: [((u16, bool), usize); 3] = [
        ((0x549F, true), 6_860),
        ((0x5560, false), 2_247),
        ((0x5560, true), 980),
    ];
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut window_bad = [0usize; P316_ZP_BYTES];
    let mut frame_bad = [0usize; P316_ZP_BYTES];
    let mut after_read = [0usize; P316_ZP_BYTES];
    let mut writers_88: BTreeMap<(u16, bool), usize> = BTreeMap::new();
    let mut answered = 0usize;
    let mut answered_after = 0usize;
    let mut silent_after = 0usize;
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        let window = p317_last_writers(trace.before_first_read());
        let whole = p317_last_writers(&trace.writes);
        for (index, ((short, full), read_value)) in window
            .into_iter()
            .zip(whole)
            .zip(trace.sweep.first_zp)
            .enumerate()
        {
            window_bad[index] += usize::from(short.is_some_and(|(_, v)| v != read_value));
            frame_bad[index] += usize::from(full.is_some_and(|(_, v)| v != read_value));
        }
        for (rank, write) in trace.writes.iter().enumerate() {
            let before = rank < trace.until_first_read;
            if !before {
                after_read[write.index] += 1;
            }
            if write.index == 18 {
                *writers_88.entry((write.pc, before)).or_default() += 1;
            }
        }
        let late = trace.writes.len() - trace.until_first_read;
        if trace.sweep.answer.is_some() {
            answered += 1;
            answered_after += late;
        } else {
            silent_after += late;
        }
    }
    assert_eq!(
        window_bad.iter().sum::<usize>(),
        0,
        "截窗口径：31,360 个位置末写值全部等于读到的值"
    );
    assert_eq!(
        frame_bad.iter().sum::<usize>(),
        749,
        "整帧口径：749 个位置的「末写值」不是机器读到的值"
    );
    assert_eq!(
        frame_bad[18], 749,
        "★这 749 处全在下标 18（$0088）——其余 31 个下标整帧口径也与截窗同值"
    );
    assert_eq!(
        after_read.iter().sum::<usize>(),
        2_247,
        "首读之后的零页写入共 2,247 次"
    );
    assert_eq!(
        after_read[18], 2_247,
        "★首读之后的写入 2,247 次也全在 $0088——别处一次都没有"
    );
    let got: Vec<((u16, bool), usize)> = writers_88
        .iter()
        .map(|(key, count)| (*key, *count))
        .collect();
    assert_eq!(
        got, WRITERS_88,
        "$88 的写入者只有两条 STX $88：para 槽计数器 6,860 次、flier 槽计数器 980 + 2,247 次"
    );
    assert_eq!(
        answered, 231,
        "答话格 231 格——与 P316 在板 (3,3) 上的普查同数"
    );
    assert_eq!(
        (answered_after, silent_after),
        (0, 2_247),
        "★答话格从 $560B 当场退出，首读之后一次不写；749 格哑格各写 3 次（槽 1/2/3）"
    );
}

// ---------------------------------------------------------------------------
// P318：P317 排队 (7) 与 (8) 的账——`$8F` 那个 `$00` 也有主，`$8D`/`$8E` 的第二枚主人在
// 它自己的帧里真落笔。
//
// P317 留了两笔在下批：(7) "`$8F` 恒 `$00` 只到 rig 口径——`$008F` 在稀疏表 `data::DATA`
// 里没有条目，rig 分不开"ROM 里真是 0"与"表里没这条""；(8) "`$6368 erase_draw_flier` 在
// 哪些帧里真跑——它一跑就把 `$8D`/`$8E` 改成屏幕行地址，那时"恒 `$FF`"就出界了"。这一批
// 两笔都问到板上，各翻出一条机理：
//   ① ★**`$8F` 在 listing 里有两枚写入者**：`$530A STA $8F`（`update_shrapnel` 第一趟，
//      取 `shrp_old_color $58EA,X`）与 `$536A STA $8F`（第二趟的 `UpdateShrapnel_NoColl`，
//      取 `shrp_color $58A4,X`）。★第一枚所在的那个循环是 `$52EE..$5319` 的 `CPX #$0E`
//      十四槽循环 ⇒ 它和 `$5420` 一族一样**逐格跑满 14 次**；第二枚在 `$5552` 出口**之后**
//      的路径上，而 P316/P317 的窗口恰在出口停表 ⇒ 窗口内 0 次。于是 `$8F` 的 `$00` 与
//      `$8D`/`$8E` 的 `$FF` 是**同一件东西**：写入者跑满每格、写下去的值与原值相同，
//      零页 diff 看不见——"表里没这条"只是它的第一层掩护。
//   ② ★**`$6368` 全 ROM 唯一的调用点是 `$6301 JSR $6368`**（`update_fliers $628A` 的槽
//      循环体内；`docs/DISASSEMBLY.md` 除区间表头外只命中这一条 `JSR`）⇒ "哪些帧真跑"的
//      listing 答案是"每帧每枚在场飞艇一次"。本工装把门从 `$52EE` 挪到 `$628A`，在同一条
//      P310 板上摆好 flier 后逐条指令走一遍：★`$8D`/`$8E` 立刻被 `$63A8`/`$63A3` 写成
//      `hires_addr_lo $4E1E,X`／`hires_addr_hi $4D5E,X` 给的**屏幕行地址** ⇒ P317 那句
//      "恒 `$FF`"的出界条件今天有了板级读数。★顺带一条更狠的：同一个擦画循环还把 `$82`/`$83`
//      改写成另一枚行指针（`$6397`/`$6392`，取 `[$007E]` 那一行）、把 `$85`/`$86`/`$88`/`$8C`
//      拿去当 sprite 字节——★同一批零页地址在两条路上是**两套 vocabulary**，P317 那张逐下标
//      末写表只在弹片那一路里成立。
//
// ★拆熔的理由同 P316/P317（`lib.rs` 的 `defused` 字段要求写明）：`$628A` 与 `$6368` 在
// 融合层 `semantic_routines` 里都有手臂，`step()` 平时一口吞掉整条例程，pc 从不在
// `$6368..$6417` 内部出现；本工装要的恰恰是"`$8D`/`$8E` 被哪条指令改的"，只能关掉融合层，
// 让同一份 RAM 上的 generated 指令流一条条走。融合层是抄近路不是改语义，抄下来的零页
// 就是真机那一刻的值。
// ---------------------------------------------------------------------------

/// P318 工装：`$628A update_fliers` 的入口（`$628A..$6367`；槽循环头在 `$6292`，
/// `$6301` 调擦画，`$6367 RTS`）。
const P318_FLIERS_ENTRY: u16 = 0x628A;

/// P318 工装：擦画那两条 `STA` 手里的两张 hires 行地址表（lo／hi），按精灵行号索引。
const P318_HIRES_LO: u16 = 0x4E1E;
const P318_HIRES_HI: u16 = 0x4D5E;

/// P318 工装：`update_shrapnel` 第一趟给 `$8F` 喂的那张表——`shrp_old_color $58EA`，十四槽。
const P318_SHRP_OLD_COLOR: u16 = 0x58EA;
const P318_SHRP_SLOTS: usize = 14;

/// P318 工装：冷启稀疏表 `data::DATA` 里某个地址的条目。`None`＝表里没这条 ⇒ rig 的
/// RAM 停在 `Apple2Bus::new()` 的默认 0，rig 侧问不出真 ROM 的 boot 值。
fn p318_data_entry(addr: u16) -> Option<u8> {
    crate::data::DATA
        .as_chunks::<3>()
        .0
        .iter()
        .find(|triple| u16::from_le_bytes([triple[0], triple[1]]) == addr)
        .map(|triple| triple[2])
}

/// P318 工装：一次 `update_fliers`（`$628A`）的零页实录。口径与 [`P317Trace`] 相同——
/// ★只记**值真的变了**的那次，同值覆写要靠 [`P318FlierRun::visits`] 才看得见。
struct P318FlierRun {
    writes: Vec<P317Write>,
    visits: BTreeMap<u16, usize>,
    steps: u32,
    entry_zp: [u8; P316_ZP_BYTES],
    exit_zp: [u8; P316_ZP_BYTES],
}

impl P318FlierRun {
    /// 某条指令在这次走查里被执行的次数。
    fn executions(&self, pc: u16) -> usize {
        self.visits.get(&pc).copied().unwrap_or_default()
    }

    /// 某个零页下标这次有没有真的变过值。
    fn changed(&self, index: usize) -> bool {
        self.writes.iter().any(|write| write.index == index)
    }
}

/// P318 工装：把一块板复位、摆好 flier，拆熔后从 `$628A` 逐条指令走到返回桩，
/// 一路把 `$0076..$0095` 的变化归到刚执行的那条 pc 上。
fn p318_flier_run(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
) -> P318FlierRun {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    arm_call(m, P318_FLIERS_ENTRY);
    let mut visits: BTreeMap<u16, usize> = P317_WATCH
        .iter()
        .chain(P318_WATCH.iter())
        .map(|pc| (*pc, 0usize))
        .collect::<BTreeMap<u16, usize>>();
    let mut writes: Vec<P317Write> = Vec::new();
    let entry_zp = p316_zeropage(m);
    let mut before = entry_zp;
    let mut exit_zp = entry_zp;
    let mut reached = false;
    let mut steps = 0u32;
    for step_index in 0..400_000u32 {
        let pc = m.cpu.pc;
        if let Some(count) = visits.get_mut(&pc) {
            *count += 1;
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            exit_zp = p316_zeropage(m);
            break;
        }
        m.step();
        let after = p316_zeropage(m);
        for (index, (old, now)) in before.into_iter().zip(after).enumerate() {
            if old != now {
                writes.push(P317Write {
                    pc,
                    index,
                    from: old,
                    to: now,
                });
            }
        }
        before = after;
    }
    m.defuse_routines(was_fused);
    assert!(
        reached,
        "从 $628A 走 400,000 条指令也没回到返回桩（pc {:04X}）",
        m.cpu.pc
    );
    P318FlierRun {
        writes,
        visits,
        steps,
        entry_zp,
        exit_zp,
    }
}

/// P318 探针 1：`$8F` 的两枚写入者在 980 格窗口里的到访次数，加上它们喂的那张表和
/// `data::DATA` 里 `$8D`/`$8E`/`$8F` 三条的有无。
#[test]
#[ignore = "P318 probe: who writes $8F inside the P316/P317 window, and what value"]
fn probe_p318_8f_writer_census() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut first_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut second_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut writes_8f = 0usize;
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        *first_hist.entry(trace.executions(0x530A)).or_default() += 1;
        *second_hist.entry(trace.executions(0x536A)).or_default() += 1;
        writes_8f += trace
            .writes
            .iter()
            .filter(|write| write.index == 25)
            .count();
    }
    let old_colors: Vec<u8> = (0..P318_SHRP_SLOTS)
        .map(|k| m.peek(P318_SHRP_OLD_COLOR + u16::try_from(k).expect("槽位在 u16 内")))
        .collect();
    println!(
        "980 格：$530A 每格执行次数分布 {first_hist:?}｜$536A 每格执行次数分布 {second_hist:?}"
    );
    println!("  窗口内 $8F（下标 25）值变次数：{writes_8f}");
    println!("  shrp_old_color $58EA..$58F7 = {old_colors:02X?}");
    for addr in [0x008Du16, 0x008E, 0x008F] {
        println!(
            "  data::DATA 里 {:04X}：{:02X?}",
            addr,
            p318_data_entry(addr).map(|v| vec![v]).unwrap_or_default()
        );
    }
}

/// P318 探针 2：把门挪到 `$628A`，看擦画那一族在同一条板上怎么写 `$8D`/`$8E`（以及
/// `$82`/`$83`、`$85`/`$86`/`$88`/`$8C` 那套完全不同的用法）。
#[test]
#[ignore = "P318 probe: $6368 erases/draws fliers and repurposes $8D/$8E as a screen row pointer"]
fn probe_p318_update_fliers_moves_the_pair() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let run = p318_flier_run(&mut m, &state, &cells[0].fliers);
    println!(
        "摆 cells[0] 的 flier（st {} pix {}）后跑 $628A：steps {}｜零页写入 {} 次",
        cells[0].status,
        cells[0].pix,
        run.steps,
        run.writes.len()
    );
    let seen: Vec<String> = P318_WATCH
        .iter()
        .chain(P317_WATCH.iter())
        .map(|pc| format!("{pc:04X}:{}", run.executions(*pc)))
        .collect();
    println!("  到访：{}", seen.join(" "));
    for index in [12usize, 13, 15, 16, 18, 28, 23, 24] {
        let trail: Vec<String> = run
            .writes
            .iter()
            .filter(|write| write.index == index)
            .map(|write| format!("{:04X}:{:02X}->{:02X}", write.pc, write.from, write.to))
            .collect();
        println!(
            "  下标 {index:02}（${:02X}）入口 {:02X} 出口 {:02X}｜写入 {} 次：{}",
            P316_ZP_BASE + u16::try_from(index).expect("下标在 u16 内"),
            run.entry_zp[index],
            run.exit_zp[index],
            trail.len(),
            trail.join(" ")
        );
    }
    let lo: Vec<u8> = (0..12u16).map(|k| m.peek(P318_HIRES_LO + k)).collect();
    let hi: Vec<u8> = (0..12u16).map(|k| m.peek(P318_HIRES_HI + k)).collect();
    println!("  hires_addr_lo $4E1E..$4E29 = {lo:02X?}");
    println!("  hires_addr_hi $4D5E..$4D69 = {hi:02X?}");
}

/// P318 证人一：★窗口里那个"从没人写"的 `$8F` **也有主人，而且逐格跑满 14 次**。
///
/// P317 把 `$8D`/`$8E` 的"零痕迹"钉成了一条工装纪律，但对 `$8F` 只留下一句"恒 `$00`、
/// 只到 rig 口径（`data::DATA` 里没条目）"。listing 说 `$8F` 有**两枚**写入者：
/// `$530A STA $8F`（`update_shrapnel` 第一趟，取 `shrp_old_color $58EA,X`）与 `$536A STA $8F`
/// （第二趟 `UpdateShrapnel_NoColl`，取 `shrp_color $58A4,X`）。本证人在 P317 那 980 格的同一条
/// 窗口里量出来：
/// * ★第一枚**逐格 14 次**（`{14: 980}`，和 `$5420`/`$542C`/`$5431` 同数——它就在 `$52EE..$5319`
///   那个 `CPX #$0E` 的十四槽循环里），980 格合计 **13,720** 次；
/// * ★窗口内 `$8F` 值变 **0** 次，且本板 14 槽的 `shrp_old_color` 实测**全 `$00`** ⇒ 每一次都是
///   **同值覆写**，与 `$8D`/`$8E` 的 `$FF` 完全同一种东西；
/// * ★第二枚在窗口内 **0** 次——它在 `$5552` 出口**之后**的路径上，而工装的停表规矩就在出口；
/// * ★`data::DATA` 里 `$008D`/`$008E`/`$008F` **三条都没有条目**（rig 冷启全 0）⇒ P317 那句
///   "`$8D`/`$8E` 的初值也恰是 `$FF`"要说清是**板上抄本那一刻**的初值（此前那帧写入者留下的），
///   不是冷启值；真 ROM 的 boot 值仍然问不到（★排队照登）。
#[test]
fn the_zero_byte_in_the_window_has_a_writer_in_every_cell_too() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut first_runs = 0usize;
    let mut second_runs = 0usize;
    let mut touched = 0usize;
    let mut silent_cells = 0usize;
    let mut exit_bad = 0usize;
    for cell in &cells {
        let trace = p317_zp_trace(&mut m, &state, cell);
        let first = trace.executions(0x530A);
        let second = trace.executions(0x536A);
        assert_eq!(
            (first, second),
            (14, 0),
            "每格第一枚 $8F 写入者跑满十四槽、第二枚一次不跑：第一枚 {first} 次，第二枚 {second} 次"
        );
        first_runs += first;
        second_runs += second;
        let changed = trace
            .writes
            .iter()
            .filter(|write| write.index == 25)
            .count();
        touched += changed;
        silent_cells += usize::from(first > 0 && changed == 0);
        exit_bad += usize::from(trace.sweep.last_zp[25] != 0x00);
    }
    assert_eq!(
        first_runs, 13_720,
        "980 格 × 14 次：STA $8F（第一枚）一共执行 13,720 次"
    );
    assert_eq!(
        second_runs, 0,
        "第二枚 $536A 在窗口内一次没跑——它在 $5552 出口之后"
    );
    assert_eq!(touched, 0, "可 $8F 的值整帧一次都没变过");
    assert_eq!(
        silent_cells, 980,
        "★逐格都是「跑了写入者、零痕迹」：980 格无一例外（与 $8D/$8E 同一种东西）"
    );
    assert_eq!(
        exit_bad, 0,
        "出口那一刻 $8F 仍是 $00——同值覆写没有把窗口内改成别的值"
    );
    let old_colors: Vec<u8> = (0..P318_SHRP_SLOTS)
        .map(|k| m.peek(P318_SHRP_OLD_COLOR + u16::try_from(k).expect("槽位在 u16 内")))
        .collect();
    assert_eq!(
        old_colors,
        vec![0u8; P318_SHRP_SLOTS],
        "★写入者喂进去的值本来就是 $00：十四槽的 shrp_old_color 实测全 $00"
    );
    assert_eq!(
        [
            p318_data_entry(0x008D),
            p318_data_entry(0x008E),
            p318_data_entry(0x008F)
        ],
        [None, None, None],
        "★rig 的冷启稀疏表里 $8D/$8E/$8F 三条都没有条目 ⇒ 冷启全 0；板上读到的 $FF 是本板历史"
    );
}

/// P318 证人二：★`$8D`/`$8E` 的第二枚主人在它自己的帧里真落笔，写进去的是**屏幕行地址**。
///
/// 把工装的门从 `$52EE` 挪到 `$628A update_fliers`（同一条 P310 板、摆 `cells[0]` 那枚 flier），
/// 逐条指令走到返回桩，量到的是：
/// * `$6301`（★全 ROM 唯一的调用点）到访 **4** 次、`$6368` 入口 **4** 次、`$63A3`/`$63A8` 各
///   **40** 次 ⇒ 四个飞艇槽、每槽十行，每行把 `$8E`/`$8D` 重写一次；
/// * ★`$8E`（下标 24）**40 次全部改了值**，写入者只有 `$63A3`；★`$8D`（下标 23）40 次执行只有
///   **8 次**真的改值 ⇒ **32 次同值覆写**——P317 那条纪律在第二枚主人手里同样成立（行地址的低
///   字节八行一轮，连续八行的 lo 相同）；
/// * 出口那一对 `(hi << 8) | lo` 落在 hires 页里且是**行首**（页内偏移是 `$80` 的整数倍）——
///   实测 `$2480`，正是 hires 第 9 行的行首；每一次写入的值都取自 `hires_addr_hi $4D5E`／
///   `hires_addr_lo $4E1E` 这两张表；
/// * ★同一段零页在这里被换了一套用法：`$82`/`$83` 是**另一枚**行指针（旧 y，`$6395`/`$639A`）、
///   `$85`/`$86` 是 sprite 字节 0／1（`$636C` 40 次执行只改值 21 次、`$6375` 改 32 次）、
///   ★`$88` 被 `$6387` 执行 **40** 次却**一次值都没变**——它在弹片那一路里是 flier 槽计数器，
///   在这里是 sprite 字节，本板这张图的字节 0 恒 `$00`。
///
/// ⇒ ★P317 那句"`$8D`/`$8E` 恒 `$FF`"的**出界条件**今天有板级读数：**同一帧里 `update_fliers`
/// 跑过一次就出界**；P317 那张逐下标末写表只在那一帧的弹片那一路里成立。
#[test]
fn the_second_owner_of_the_pair_writes_screen_row_addresses() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let run = p318_flier_run(&mut m, &state, &cells[0].fliers);
    assert_eq!(
        (
            run.executions(0x6301),
            run.executions(0x6368),
            run.executions(0x63A3),
            run.executions(0x63A8)
        ),
        (4, 4, 40, 40),
        "★$6301 是 $6368 唯一的调用点：四枚飞艇槽各调一次，每枚十行各写一次 $8E/$8D"
    );
    let hi_rows: Vec<u8> = (0..64u16).map(|k| m.peek(P318_HIRES_HI + k)).collect();
    let lo_rows: Vec<u8> = (0..64u16).map(|k| m.peek(P318_HIRES_LO + k)).collect();
    let pair_writes: Vec<&P317Write> = run
        .writes
        .iter()
        .filter(|write| write.index == 23 || write.index == 24)
        .collect();
    assert_eq!(
        pair_writes.iter().filter(|w| w.index == 24).count(),
        40,
        "$8E 的 40 次执行全部改了值"
    );
    assert!(
        pair_writes
            .iter()
            .all(|write| write.pc == if write.index == 24 { 0x63A3 } else { 0x63A8 }),
        "$8E 只由 $63A3 写、$8D 只由 $63A8 写"
    );
    assert!(
        pair_writes
            .iter()
            .filter(|write| write.index == 24)
            .all(|write| hi_rows.contains(&write.to)),
        "每一次 $8E 的取值都取自 hires_addr_hi $4D5E 那张表"
    );
    assert!(
        pair_writes
            .iter()
            .filter(|write| write.index == 23)
            .all(|write| lo_rows.contains(&write.to)),
        "每一次 $8D 的取值都取自 hires_addr_lo $4E1E 那张表"
    );
    assert_eq!(
        run.writes.iter().filter(|write| write.index == 23).count(),
        8,
        "★$8D 执行 40 次只改值 8 次：其余 32 次是同值覆写（lo 八行一轮）"
    );
    let base = (u16::from(run.exit_zp[24]) << 8) | u16::from(run.exit_zp[23]);
    assert!(
        (0x2000..0x4000).contains(&base) && (base - 0x2000) % 0x80 == 0,
        "★出口那对 ($8E,$8D) = {base:#06X} 是 hires 页里的一枚**行首**，不是弹片路的那个 $FF",
    );
    assert_ne!(
        (run.exit_zp[23], run.exit_zp[24]),
        (run.entry_zp[23], run.entry_zp[24]),
        "★入口那对是弹片路留下的 $FF/$FF；跑一次 update_fliers 就把它换掉 ⇒ P317 那句的出界条件"
    );
    assert_eq!(
        run.executions(0x6387),
        40,
        "$88 在这里被 $6387 执行 40 次——它在弹片那一路里是 flier 槽计数器"
    );
    assert!(
        !run.changed(18),
        "★可 40 次里一次值都没变（本板这张图的 sprite 字节 0 恒 $00）⇒ 同值覆写第三例"
    );
    assert_eq!(
        run.writes.iter().filter(|write| write.index == 15).count(),
        21,
        "$85 在这里是 sprite 字节 0（$636C 执行 40 次、改值 21 次）"
    );
    assert_eq!(
        run.writes.iter().filter(|write| write.index == 16).count(),
        32,
        "$86 在这里是 sprite 字节 1（$6375 改值 32 次）"
    );
    assert!(
        run.writes
            .iter()
            .filter(|write| write.index == 15 || write.index == 16)
            .all(|write| matches!(write.pc, 0x636C | 0x6375)),
        "$85/$86 的写入者只有擦画那两条 STA"
    );
}

/// P318 证人三：★同一批零页地址在两条路里是**两套 vocabulary**——把两路的主人并起来才叫全部。
///
/// 同一块板上把两条路各跑一遍：弹片那一路（`$52EE` → `$5552` 出口，一格）与飞艇那一路
/// （`$628A` → 返回桩）。比三件事：
/// * ★`$8D`/`$8E` 的主人**互不相交**——弹片路只执行 `$542C`/`$5431`（各 14 次、写 `$FF`），
///   飞艇路只执行 `$63A8`/`$63A3`（各 40 次、写行地址）；任一路单独报"末写者"都漏掉另一路；
/// * ★`$88` 的主人也不相交——弹片路是两条 `STX $88` 槽计数器（`$549F`/`$5560`，P317 数到
///   10,087 次），飞艇路是 `$6387`（40 次、值全同）；
/// * 两路各自的"零痕迹"位点不同：弹片路零痕迹在 `$8D`/`$8E`/`$8F`，飞艇路零痕迹在 `$88`。
#[test]
fn the_same_scratch_addresses_speak_two_languages_in_the_two_routines() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let cell = cells
        .iter()
        .find(|cell| cell.status % 2 == 0)
        .expect("板 (3,3) 上有偶 status 的格");
    let shrapnel = p317_zp_trace(&mut m, &state, cell);
    let fliers = p318_flier_run(&mut m, &state, &cells[0].fliers);
    let mut shrapnel_owners: BTreeSet<u16> = BTreeSet::new();
    let mut flier_owners: BTreeSet<u16> = BTreeSet::new();
    for pc in [0x542Cu16, 0x5431, 0x63A8, 0x63A3] {
        if shrapnel.executions(pc) > 0 {
            shrapnel_owners.insert(pc);
        }
        if fliers.executions(pc) > 0 {
            flier_owners.insert(pc);
        }
    }
    assert_eq!(
        (shrapnel_owners.len(), flier_owners.len()),
        (2, 2),
        "两路各自只有一枚主人：弹片路 $542C/$5431，飞艇路 $63A8/$63A3"
    );
    assert!(
        shrapnel_owners.is_disjoint(&flier_owners),
        "★$8D/$8E 的主人两路互不相交：{:?} vs {:?}",
        shrapnel_owners,
        flier_owners
    );
    assert_eq!(
        (shrapnel.executions(0x542C), shrapnel.executions(0x63A3)),
        (14, 0),
        "弹片那一路里第二枚一次不跑"
    );
    assert_eq!(
        (fliers.executions(0x63A3), fliers.executions(0x542C)),
        (40, 0),
        "飞艇那一路里第一枚一次不跑"
    );
    let shrapnel_88: BTreeSet<u16> = shrapnel
        .writes
        .iter()
        .filter(|write| write.index == 18)
        .map(|write| write.pc)
        .collect();
    assert!(
        !shrapnel_88.is_empty() && shrapnel_88.iter().all(|pc| *pc == 0x549F || *pc == 0x5560),
        "弹片那一路对 $88 的写入者只有那两条 `STX $88` 槽计数器，且至少跑过一条：{:?}",
        shrapnel_88
    );
    let fliers_88: BTreeSet<u16> = [0x6387u16]
        .into_iter()
        .filter(|pc| fliers.executions(*pc) > 0)
        .collect();
    assert_eq!(
        fliers_88.len(),
        1,
        "飞艇那一路对 $88 有到访的写入者只有 $6387（40 次）"
    );
    assert!(
        shrapnel_88.is_disjoint(&fliers_88),
        "★$88 的主人两路也互不相交：弹片路 {:?} 里没有 $6387",
        shrapnel_88
    );
    assert!(
        shrapnel
            .writes
            .iter()
            .all(|write| write.pc != 0x6387 && write.pc != 0x63A3 && write.pc != 0x63A8),
        "★弹片那一路里擦画一族一条指令都没进来 ⇒ 同一块板上两路各说各话"
    );
    assert!(
        fliers
            .writes
            .iter()
            .all(|write| write.pc != 0x542C && write.pc != 0x5431),
        "★飞艇那一路里弹片那两条 STA 一条也没进来"
    );
}

// ════════════════════════════════════════════════════════════════════════════
// P319：合帧口径——P318 排队 (10)「`update_fliers` 与弹片扫掠同帧的先后次序，以及
// `$8D/$8E` 末写者的合帧账」。
//
// listing（只读 `docs/DISASSEMBLY.md` 的 `$427A do_updates`）把一帧的扇出钉成：
//   `$427A JSR $628A`（`update_fliers`）→ `$427D JSR $423F`（`check_button`）→
//   `$4280 JSR $6C5C`（`make_sounds`）→ `$4283 JSR $52EE`（`update_shrapnel`）→
//   `$4286 INC $42BB`（拷贝保护计数器）＋`BNE` 立刻返回——每 256 帧才查一次洞。
// ⇒ 次序是**飞艇先、弹片后**。P318 只把两路分开跑过，这句话当时没有板级读数。
// ════════════════════════════════════════════════════════════════════════════

/// P319 工装：`do_updates` 的入口。
const P319_UPDATES_ENTRY: u16 = 0x427A;

/// P319 工装：`$4286 INC $42BB` 那个拷贝保护计数器——用它判"洞检那一截有没有跑"。
const P319_CP_CTR: u16 = 0x42BB;

/// P319 工装：一帧里要盯的十五个点——`do_updates` 的四条 `JSR`、两条例程入口、
/// `$8D`/`$8E` 的四枚写入者（`$542C`/`$5431` 与 `$63A3`/`$63A8`）、`$8F` 的两枚写入者
/// （`$530A` 与 `$536A`）、`$5552` 的扫掠入口与它的两条出口（[`P316_FLYER_RETURN`]／
/// [`P316_FLYER_CLASH`]）。★第九到十一这六枚是 P318 的盲点所在：两条出口正是分帧工装
/// 的停表点，把它们的首次时刻量出来，才知道"$536A 读成 0 次"是谁给的口径。
const P319_WATCH: [u16; 15] = [
    0x427A, 0x427D, 0x4280, 0x4283, 0x628A, 0x52EE, 0x542C, 0x5431, 0x63A3, 0x63A8, 0x530A, 0x536A,
    0x5552, 0x560A, 0x560B,
];

/// P319 工装：一次 `do_updates`（`$427A`→返回桩）的实录。零页口径同 [`P317Trace`]／
/// [`P318FlierRun`]：★只记**值真的变了**的那次，同值覆写靠 [`P319Frame::visits`]。
struct P319Frame {
    writes: Vec<P317Write>,
    visits: BTreeMap<u16, usize>,
    /// [`P319_WATCH`] 里每条 pc **第一次**出现在哪条指令上——合帧的先后次序就钉在这里。
    first_at: BTreeMap<u16, u32>,
    steps: u32,
    entry_zp: [u8; P316_ZP_BYTES],
    exit_zp: [u8; P316_ZP_BYTES],
    cp_ctr_before: u8,
    cp_ctr_after: u8,
}

impl P319Frame {
    /// 某条指令在这次走查里被执行的次数。
    fn executions(&self, pc: u16) -> usize {
        self.visits.get(&pc).copied().unwrap_or_default()
    }

    /// 某条被盯 pc 第一次出现于第几条指令（没到访是 `None`）。
    fn first(&self, pc: u16) -> Option<u32> {
        self.first_at.get(&pc).copied()
    }
}

/// P319 工装：把一块板复位、摆好 flier，拆熔后从 `$427A` **一帧扇出**走到返回桩，
/// 一路把 `$0076..$0095` 的变化归到刚执行的那条 pc 上，并记下被盯 pc 的首次出现时刻。
fn p319_frame_run(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
) -> P319Frame {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let cp_ctr_before = m.peek(P319_CP_CTR);
    arm_call(m, P319_UPDATES_ENTRY);
    let mut visits: BTreeMap<u16, usize> = P317_WATCH
        .iter()
        .chain(P318_WATCH.iter())
        .chain(P319_WATCH.iter())
        .map(|pc| (*pc, 0usize))
        .collect::<BTreeMap<u16, usize>>();
    let mut first_at: BTreeMap<u16, u32> = BTreeMap::new();
    let mut writes: Vec<P317Write> = Vec::new();
    let entry_zp = p316_zeropage(m);
    let mut before = entry_zp;
    let mut exit_zp = entry_zp;
    let mut reached = false;
    let mut steps = 0u32;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if let Some(count) = visits.get_mut(&pc) {
            *count += 1;
            first_at.entry(pc).or_insert(step_index);
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            exit_zp = p316_zeropage(m);
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "合帧走查把机器跑崩在 pc {:#06X}（第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
        let after = p316_zeropage(m);
        for (index, (old, now)) in before.into_iter().zip(after).enumerate() {
            if old != now {
                writes.push(P317Write {
                    pc,
                    index,
                    from: old,
                    to: now,
                });
            }
        }
        before = after;
    }
    let cp_ctr_after = m.peek(P319_CP_CTR);
    m.defuse_routines(was_fused);
    assert!(
        reached,
        "从 $427A 走 1,200,000 条指令也没回到返回桩（pc {:#06X}）",
        m.cpu.pc
    );
    P319Frame {
        writes,
        visits,
        first_at,
        steps,
        entry_zp,
        exit_zp,
        cp_ctr_before,
        cp_ctr_after,
    }
}

/// P319 工装：某个零页下标的写入者按 pc 折成 `(执行到的写入次数, 写入者 pc)`。
fn p319_writers_by_pc(writes: &[P317Write], index: usize) -> Vec<(u16, usize)> {
    let mut tally: BTreeMap<u16, usize> = BTreeMap::new();
    for write in writes.iter().filter(|write| write.index == index) {
        *tally.entry(write.pc).or_default() += 1;
    }
    tally.into_iter().collect()
}

/// P319 探针 1：一次 `do_updates` 的合帧读数——次序、两路各自的到访、`$8D`/`$8E`/`$8F`
/// 的写入者与值变次数、拷贝保护计数器有没有挪。
#[test]
#[ignore = "P319 probe: one do_updates pass — fliers before shrapnel, and the frame-level $8D/$8E/$8F ledger"]
fn probe_p319_one_frame_runs_fliers_then_shrapnel() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, cell) in [
        ("cells[0]", &cells[0]),
        ("cells[1]", &cells[1]),
        ("cells[490]", &cells[490]),
    ] {
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        println!(
            "=== {label}（status {}、pix {}、dy {}、xdiff {}）：steps {}、零页值变 {} 次、cp_ctr {:02X}->{:02X}",
            cell.status, cell.pix, cell.dy, cell.xdiff, frame.steps, frame.writes.len(),
            frame.cp_ctr_before, frame.cp_ctr_after
        );
        let seen: Vec<String> = P319_WATCH
            .iter()
            .map(|pc| format!("{pc:04X}:{}@{:?}", frame.executions(*pc), frame.first(*pc)))
            .collect();
        println!("  到访（次数@首次指令）{}", seen.join("  "));
        for (tag, index) in [("$8D", 23usize), ("$8E", 24), ("$8F", 25)] {
            println!(
                "  {tag}（下标 {index}）：入口 {:02X} 出口 {:02X}，值变 {:?}（按写入者）",
                frame.entry_zp[index],
                frame.exit_zp[index],
                p319_writers_by_pc(&frame.writes, index)
            );
        }
        println!(
            "  弹片那两条 STA 的首次时刻 {:?} / {:?}；擦画那两条 {:?} / {:?}",
            frame.first(0x542C),
            frame.first(0x5431),
            frame.first(0x63A8),
            frame.first(0x63A3)
        );
    }
}

/// P319 探针 2：把合帧那一趟里 `$8D`/`$8E`/`$8F` 的**逐笔**写入按发生顺序打出来
/// （第几笔、第几条指令、哪条 pc、从什么值改成什么值），看清两趟之间的分界。
#[test]
#[ignore = "P319 probe: the per-write sequence for $8D/$8E/$8F inside one do_updates pass"]
fn probe_p319_frame_pair_write_sequence() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let frame = p319_frame_run(&mut m, &state, &cells[0].fliers);
    let mut order = frame
        .writes
        .iter()
        .enumerate()
        .filter(|(_, write)| (23..=25).contains(&write.index))
        .peekable();
    let mut nth = 0usize;
    for (position, write) in order.by_ref() {
        nth += 1;
        println!(
            "  第 {nth:02} 笔（第 {position:04} 次值变、pc {:#06X}）下标 {}：{:02X} -> {:02X}",
            write.pc, write.index, write.from, write.to
        );
    }
    println!(
        "  合计 {nth} 笔；入口 {:02X?} 出口 {:02X?}",
        &frame.entry_zp[23..26],
        &frame.exit_zp[23..26]
    );
    println!(
        "  两趟的分界：$530A 首次 {:?}、$542C 首次 {:?}、$536A 首次 {:?}、返回桩在第 {} 条",
        frame.first(0x530A),
        frame.first(0x542C),
        frame.first(0x536A),
        frame.steps
    );
    for (label, cell) in [
        ("cells[0]", &cells[0]),
        ("cells[1]", &cells[1]),
        ("cells[490]", &cells[490]),
    ] {
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        for (tag, index, shrapnel_pc, flier_pc) in [
            ("$8D", 23usize, 0x542Cu16, 0x63A8u16),
            ("$8E", 24, 0x5431, 0x63A3),
            ("$8F", 25, 0x536A, 0x530A),
        ] {
            let mine: Vec<&P317Write> = frame
                .writes
                .iter()
                .filter(|write| write.index == index)
                .collect();
            let first_shrapnel = mine.iter().position(|write| write.pc == shrapnel_pc);
            println!(
                "  {label} {tag}：值变 {} 笔；弹片写入者 {shrapnel_pc:04X} 首次在第 {:?} 笔（其前有 {:?} 笔别家：{:04X}）；末笔 {:?}；入口 {:02X} 出口 {:02X}",
                mine.len(),
                first_shrapnel.map(|p| p + 1),
                first_shrapnel,
                flier_pc,
                mine.last().map(|write| (write.pc, write.from, write.to)),
                frame.entry_zp[index],
                frame.exit_zp[index]
            );
            println!(
                "    弹片写入者逐笔：{:?}",
                mine.iter()
                    .filter(|write| write.pc == shrapnel_pc)
                    .map(|write| format!("{:02X}->{:02X}", write.from, write.to))
                    .collect::<Vec<String>>()
            );
        }
        println!(
            "  {label} 停表点：5552 {}次@{:?}｜560A {}次@{:?}｜560B {}次@{:?}｜536A 首次 {:?}｜530A 首次 {:?}",
            frame.executions(0x5552),
            frame.first(0x5552),
            frame.executions(0x560A),
            frame.first(0x560A),
            frame.executions(0x560B),
            frame.first(0x560B),
            frame.first(0x536A),
            frame.first(0x530A)
        );
    }
}

/// P319 探针 3：把合帧口径铺到 980 格——四条 `JSR` 的到访、`cp_ctr` 的增量、
/// 两路各自的写入次数、`$536A` 的到访与改值、停表点与 `$536A` 的先后，全部分布打印。
#[test]
#[ignore = "P319 probe: the whole-frame census over all 980 cells"]
fn probe_p319_whole_frame_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut jsr_hist: BTreeMap<(usize, usize, usize, usize), usize> = BTreeMap::new();
    let mut cp_hist: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let mut flier_pair_hist: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut shrap_pair_hist: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut second_writer_hist: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut stop_after_second_writer = 0usize;
    let mut no_stop = 0usize;
    let mut order_bad = 0usize;
    let mut first_shrapnel_erase_not_ff = 0usize;
    let mut ff_first = 0usize;
    for cell in &cells {
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        *jsr_hist
            .entry((
                frame.executions(0x427A),
                frame.executions(0x427D),
                frame.executions(0x4280),
                frame.executions(0x4283),
            ))
            .or_default() += 1;
        *cp_hist
            .entry((frame.cp_ctr_before, frame.cp_ctr_after))
            .or_default() += 1;
        *flier_pair_hist
            .entry((frame.executions(0x63A3), frame.executions(0x63A8)))
            .or_default() += 1;
        *shrap_pair_hist
            .entry((frame.executions(0x542C), frame.executions(0x5431)))
            .or_default() += 1;
        *second_writer_hist
            .entry((
                frame.executions(0x536A),
                frame
                    .writes
                    .iter()
                    .filter(|write| write.index == 25 && write.pc == 0x536A)
                    .count(),
            ))
            .or_default() += 1;
        let stop = [frame.first(0x560A), frame.first(0x560B)]
            .into_iter()
            .flatten()
            .min();
        match (stop, frame.first(0x536A)) {
            (Some(stop), Some(second)) if stop < second => {}
            (Some(_), _) => stop_after_second_writer += 1,
            (None, _) => no_stop += 1,
        }
        let mut ordered: Vec<u32> = Vec::new();
        for pc in [0x628Au16, 0x427D, 0x4280, 0x4283] {
            if let Some(at) = frame.first(pc) {
                ordered.push(at);
            }
        }
        if ordered.windows(2).any(|pair| pair[0] >= pair[1]) {
            order_bad += 1;
        }
        match frame
            .writes
            .iter()
            .find(|write| write.index == 23 && write.pc == 0x542C)
        {
            Some(write) if write.to == 0xFF => ff_first += 1,
            Some(_) => first_shrapnel_erase_not_ff += 1,
            None => {}
        }
    }
    println!("四条 JSR 到访分布：{jsr_hist:?}");
    println!("cp_ctr 前后分布：{cp_hist:?}");
    println!("擦画那两条 ($63A3,$63A8) 分布：{flier_pair_hist:?}");
    println!("弹片那两条 ($542C,$5431) 分布：{shrap_pair_hist:?}");
    println!("($536A 到访, $536A 改值) 分布：{second_writer_hist:?}");
    println!(
        "停表点晚于 $536A 首次的格数 {stop_after_second_writer}｜没有停表点的格数 {no_stop}｜次序乱掉的格数 {order_bad}"
    );
    println!(
        "弹片那一路首笔写 $8D 就写 $FF 的格数 {ff_first}｜首笔不写 $FF 的格数 {first_shrapnel_erase_not_ff}"
    );
}

/// P319 证人一：★一帧的扇出把两路钉成**飞艇先、弹片后**——980 格无一例外。
///
/// listing（只读 `docs/DISASSEMBLY.md` 的 `$427A do_updates`）把一帧写成五条动作：
/// `$427A JSR $628A`（`update_fliers`）→ `$427D JSR $423F`（`check_button`）→
/// `$4280 JSR $6C5C`（`make_sounds`）→ `$4283 JSR $52EE`（`update_shrapnel`）→
/// `$4286 INC $42BB`＋`BNE $42BA`（拷贝保护计数器，每 256 帧才回头查一次洞）。
/// P318 只把两路**分开**跑过，"谁先落笔"当时没有板级读数。本证人把工装的门搬到 `$427A`，
/// 从入口一帧扇出走到返回桩，在 P315 那 980 格上逐格量：
/// * ★四条 `JSR` **各执行一次**、首次时刻严格递增 `$628A < $427D < $4280 < $4283`
///   （`cells[0]`：`1 < 2524 < 2528 < 3629`）⇒ 弹片那一路（`$52EE@3630`）第一次落笔时，
///   擦画那两条早已各写过 40 次（`$63A3@80`／`$63A8@82`）；★乱序的格数 **0**；
/// * ★`$42BB` 一帧只 `+1`（`01->02`，980 格全同）⇒ 这帧没跑洞检那一截，读数面就是这五条；
/// * ★两路的执行次数与分帧口径**一字不差**：擦画 `$63A3/$63A8` 各 **40**（四枚飞艇槽 × 十行）、
///   弹片 `$542C/$5431` 各 **28** ＝ 两趟各 14、`$8F` 的两枚写入者 `$530A`/`$536A` 各 **14**
///   ⇒ ★合帧不改变任何一条的执行次数，只改变"谁在它前面落过笔"——那正是 P317/P318 的
///   分帧读数看不到的东西（下面两枚证人结账）；
/// * ★`$536A`（P318 读成 0 次的那枚）在 980 格里**全部**晚于分帧工装的停表点
///   （`$560A`/`$560B`）首次露面，且每格都真的改值；★`$530A` 的首次时刻又全部早于
///   `$5552` 的扫掠入口——两枚写入者一前一后夹着扫掠，这帧的节奏没有第三种读法；
/// * ★弹片那一路对 `$8D` 落的**第一笔**在 980 格里全是擦除值 `$FF`（980/980）——
///   分帧里那句"13,720 次写入零痕迹"的口径由 [`P319Frame`] 的合帧读数当场反证。
#[test]
fn one_frame_runs_the_flier_routine_before_the_shrapnel_routine() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut second_speaks = 0usize;
    let mut erase_ff = 0usize;
    let mut frames = 0usize;
    for cell in &cells {
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        frames += 1;
        assert_eq!(
            (
                frame.executions(0x427A),
                frame.executions(0x427D),
                frame.executions(0x4280),
                frame.executions(0x4283)
            ),
            (1, 1, 1, 1),
            "一帧只扇出一次：do_updates 的四条 JSR 各执行一次"
        );
        assert_eq!(
            frame.cp_ctr_after.wrapping_sub(frame.cp_ctr_before),
            1,
            "★$42BB 这一帧只 +1 ⇒ 每 256 帧一次的洞检那一截没跑"
        );
        let mut marks: Vec<(u16, u32)> = Vec::new();
        for pc in [0x628Au16, 0x427D, 0x4280, 0x4283] {
            let at = frame.first(pc).expect("四条 JSR 的落点这一帧都到过");
            marks.push((pc, at));
        }
        for pair in marks.windows(2) {
            assert!(
                pair[0].1 < pair[1].1,
                "★一帧的扇出次序乱序：{:?} 不在 {:?} 之前",
                pair[0],
                pair[1]
            );
        }
        assert_eq!(
            (
                frame.executions(0x63A3),
                frame.executions(0x63A8),
                frame.executions(0x542C),
                frame.executions(0x5431)
            ),
            (40, 40, 28, 28),
            "★擦画那两条各 40 次、弹片那两条各 28 次＝两趟各 14；合帧不增减任何一条"
        );
        assert_eq!(
            (
                frame.executions(0x530A),
                frame.executions(0x536A),
                frame.executions(0x5552) > 0
            ),
            (14, 14, true),
            "★$8F 的两枚写入者各满十四次，$5552 的扫掠这一帧也真跑"
        );
        let stop = [frame.first(0x560A), frame.first(0x560B)]
            .into_iter()
            .flatten()
            .min()
            .expect("合帧里分帧的停表点一定被路过");
        assert!(
            stop < frame.first(0x536A).expect("第二枚写入者这一帧跑过"),
            "★停表点第 {stop} 条早于第二枚写入者的首次"
        );
        assert!(
            frame.first(0x530A).expect("第一枚写入者跑过")
                < frame.first(0x5552).expect("扫掠入口跑过"),
            "★第一枚写入者早于 $5552 的扫掠入口"
        );
        let opener = frame
            .writes
            .iter()
            .find(|write| write.index == 23 && write.pc == 0x542C)
            .expect("弹片那一路这一帧对 $8D 落过笔");
        erase_ff += usize::from(opener.to == 0xFF);
        second_speaks += usize::from(
            frame
                .writes
                .iter()
                .any(|write| write.index == 25 && write.pc == 0x536A),
        );
    }
    assert_eq!(frames, 980, "P315 的板 (3,3) 有 980 格");
    assert_eq!(
        erase_ff, 980,
        "★980 格里弹片那一路对 $8D 的第一笔全是擦除值 $FF"
    );
    assert_eq!(second_speaks, 980, "★980 格里 $536A 每格都真的改值一次以上");
    let frame = p319_frame_run(&mut m, &state, &cells[0].fliers);
    assert_eq!(
        (
            frame.first(0x628A),
            frame.first(0x427D),
            frame.first(0x4280),
            frame.first(0x4283),
            frame.first(0x52EE)
        ),
        (Some(1), Some(2524), Some(2528), Some(3629), Some(3630)),
        "★cells[0] 一帧扇出的首次时刻——弹片那一路比擦画那两条晚了三千多条指令"
    );
    assert_eq!(
        (
            frame.first(0x63A3),
            frame.first(0x63A8),
            frame.first(0x542C),
            frame.first(0x530A)
        ),
        (Some(80), Some(82), Some(3715), Some(3704)),
        "★cells[0]：擦画第 80 条就落笔，弹片那两条要到第 3715 条"
    );
}

/// P319 证人二：★合帧那一帧里 `$8D`/`$8E` 的账本——擦画那一家先写满，弹片那一路
/// 第一笔就把它改回擦除值 `$FF`，末笔仍是弹片那一路，但**出口不是 `$FF`**。
///
/// P317 在分帧窗口里把 `$8D`/`$8E` 钉成"恒 `$FF`、13,720 次写入零痕迹"；P318 证人二
/// 找到第二枚主人（擦画那族）并说"同一帧里 `update_fliers` 跑过一次就出界"。本证人把
/// 两路放进**同一帧**按真实次序跑，逐笔对账（三块板实测）：
/// * `$8D`（下标 23）的值变笔数＝`cells[0]`/`cells[1]` **14** 笔（擦画 8 ＋ 弹片 6）、
///   `cells[490]` **17** 笔（擦画 9 ＋ 弹片 8）；★擦画那几笔**全部**排在弹片首笔之前
///   （首笔分别在第 9／9／10 笔）；`$8E`（下标 24）＝**46**／**46**／**48** 笔，
///   擦画的 40 笔全排在弹片首笔（第 41 笔）之前；
/// * ★弹片那一路的第一笔把擦画留下的行地址低字节改回 `$FF`（`$8D 80->FF`、`$8E 24->FF`）
///   ⇒ 分帧里那 13,720 次"同值覆写"是**冷启 `$FF` 遇上 `$FF`**，合帧里同一笔 STA 第一次真的落痕；
/// * ★末笔还是弹片那一路（`$542C`/`$5431`），但出口值是**颜色字节**不是地址：
///   `cells[0]`/`cells[1]` 出口 `($8D,$8E) = AA/D5`、`cells[490]` 出口 `55/2A`，
///   而且擦除之后的每一笔都落在那四枚 hires 颜色字节 `{AA,D5,55,2A}` 里两两交替；
/// * ★同一次擦画在合帧里仍写满 40 次（`$63A3` 40 笔全改值、`$63A8` 改值 8／8／9 笔）
///   ⇒ P318 证人二那两条"40 次／8 次"不是分帧摆位造成的。
#[test]
fn the_frame_level_ledger_of_the_pair_ends_on_a_shrapnel_color() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, cell, steps, changes, exit_8d, exit_8e, by_542c, by_63a8, by_5431) in [
        (
            "cells[0]", &cells[0], 11_764u32, 1_299usize, 0xAAu8, 0xD5u8, 6usize, 8usize, 6usize,
        ),
        ("cells[1]", &cells[1], 11_764, 1_313, 0xAA, 0xD5, 6, 8, 6),
        (
            "cells[490]",
            &cells[490],
            13_565,
            1_365,
            0x55,
            0x2A,
            8,
            9,
            8,
        ),
    ] {
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        assert_eq!(
            (frame.steps, frame.writes.len()),
            (steps, changes),
            "{label}：一帧扇出走的指令条数与零页值变笔数"
        );
        assert_eq!(
            (frame.entry_zp[23], frame.entry_zp[24]),
            (0xFF, 0xFF),
            "{label}：入口那对仍是弹片那一路的擦除值——本板历史，不是冷启值"
        );
        assert_eq!(
            p319_writers_by_pc(&frame.writes, 23),
            vec![(0x542Cu16, by_542c), (0x63A8u16, by_63a8)],
            "{label}：$8D 的值变只有两枚写入者，弹片那一路的笔数在合帧里不为零"
        );
        assert_eq!(
            p319_writers_by_pc(&frame.writes, 24),
            vec![(0x5431, by_5431), (0x63A3, 40)],
            "{label}：$8E 的 40 笔擦画一笔不少，弹片那一路另写 {by_5431} 笔"
        );
        let pair: Vec<Vec<&P317Write>> = [23usize, 24]
            .into_iter()
            .map(|index| {
                frame
                    .writes
                    .iter()
                    .filter(move |write| write.index == index)
                    .collect()
            })
            .collect();
        for (index, mine) in [23usize, 24].into_iter().zip(pair.iter()) {
            let shrapnel_pc = if index == 23 { 0x542C } else { 0x5431 };
            let flier_first = mine
                .iter()
                .position(|write| write.pc == shrapnel_pc)
                .unwrap_or_else(|| {
                    panic!("{label}：弹片写入者 {:04X} 这一帧一次没落笔", shrapnel_pc)
                });
            assert_eq!(
                flier_first,
                if index == 23 { by_63a8 } else { 40 },
                "★{label}：弹片首笔之前恰好排着擦画那一路的全部 {flier_first} 笔"
            );
            let opener = mine[flier_first];
            assert_eq!(
                (opener.pc, opener.from, opener.to),
                (shrapnel_pc, if index == 23 { 0x80 } else { 0x24 }, 0xFF),
                "★{label}：弹片那一路的第一笔把擦画留下的行地址换回擦除值 $FF"
            );
            let last = mine.last().expect("这一帧这对零页至少落过一笔");
            assert_eq!(
                (last.pc, last.to),
                (shrapnel_pc, if index == 23 { exit_8d } else { exit_8e }),
                "★{label}：末笔仍是弹片那一路，且写的是一枚颜色字节"
            );
            assert!(
                mine.iter()
                    .skip(flier_first + 1)
                    .all(|write| matches!(write.to, 0xAA | 0xD5 | 0x55 | 0x2A)),
                "{label}：擦除之后那几笔只写 hires 的四枚颜色字节：{:?}",
                mine.iter()
                    .skip(flier_first)
                    .map(|w| w.to)
                    .collect::<Vec<u8>>()
            );
        }
        assert_ne!(
            (frame.exit_zp[23], frame.exit_zp[24]),
            (0xFF, 0xFF),
            "★{label}：整帧跑完这对不是 $FF/$FF ⇒ P317 那句恒 $FF 只在分帧窗口里成立"
        );
    }
}

/// P319 证人三：★`$8F` 的第二枚写入者只在**整帧**里说话——它比合帧工装自己的停表点晚到。
///
/// P318 证人一在分帧窗口里量到"`$530A` 逐格 14 次、`$536A` 一次不跑"，并留下一句"第二枚
/// 在 `$5552` 出口之后的路径上"。本证人在同一条板上把两种口径各跑一遍，把那句话变成读数：
/// * ★分帧（门在 `$52EE`、停在 `$560A`/`$560B`）：`$530A` 14 次、`$536A` **0** 次、
///   `$8F` 值变 **0** 次、出口仍 `$00`——P318 的数原样复现；
/// * ★合帧（门在 `$427A`、走到返回桩）：`$530A` 仍是 14 次、`$536A` 也跑满 **14** 次，
///   而 `$8F` 的值变**全部**出自 `$536A`：`cells[0]`/`cells[1]` 一笔 `00->08`、
///   `cells[490]` 两笔 `00->08`、`08->04`；`$530A` 那 14 次照样一笔不改值（`shrp_old_color` 全 `$00`）；
/// * ★口径的物证：合帧里分帧停表点（`$560A`/`$560B`）的首次时刻**早于** `$536A` 的首次时刻
///   （`cells[0]`：`$560A@6785` 早于 `$536A@6790`，只差五条指令；`cells[490]`：`$560B@6775`
///   早于 `$536A@8311`）⇒ 分帧读到 0 次是停表规矩给的，不是这枚写入者不存在；
/// * ★两枚写入者的分工也一并钉住：`$530A` 的首次时刻在 `$5552` 的扫掠**之前**，
///   `$536A` 在扫掠出口**之后**。
#[test]
fn the_second_writer_of_the_zero_byte_only_speaks_when_the_frame_runs_whole() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, cell, second_runs, exit_8f) in [
        ("cells[0]", &cells[0], 1usize, 0x08u8),
        ("cells[1]", &cells[1], 1, 0x08),
        ("cells[490]", &cells[490], 2, 0x04),
    ] {
        let split = p317_zp_trace(&mut m, &state, cell);
        assert_eq!(
            (split.executions(0x530A), split.executions(0x536A)),
            (14, 0),
            "{label}：分帧窗口里第一枚跑满十四槽、第二枚一次不跑（P318 证人一的数）"
        );
        assert_eq!(
            split
                .writes
                .iter()
                .filter(|write| write.index == 25)
                .count(),
            0,
            "{label}：分帧窗口里 $8F 一次值都没变"
        );
        assert_eq!(
            split.sweep.last_zp[25], 0x00,
            "{label}：分帧出口 $8F 仍是 $00"
        );
        let frame = p319_frame_run(&mut m, &state, &cell.fliers);
        assert_eq!(
            (frame.executions(0x530A), frame.executions(0x536A)),
            (14, 14),
            "★{label}：整帧跑起来两枚写入者各满十四次——分帧那个 0 是停表规矩给的"
        );
        let by_first = frame
            .writes
            .iter()
            .filter(|write| write.index == 25 && write.pc == 0x530A)
            .count();
        let by_second: Vec<(u8, u8)> = frame
            .writes
            .iter()
            .filter(|write| write.index == 25 && write.pc == 0x536A)
            .map(|write| (write.from, write.to))
            .collect();
        assert_eq!(by_first, 0, "{label}：$530A 那十四次依旧一笔不改值");
        assert_eq!(
            by_second.len(),
            second_runs,
            "★{label}：$8F 的值变全部出自第二枚 $536A"
        );
        assert_eq!(by_second[0].0, 0x00, "{label}：第二枚的第一笔从 $00 起步");
        assert_eq!(
            (
                frame.exit_zp[25],
                by_second.last().expect("有值变就有末笔").1
            ),
            (exit_8f, exit_8f),
            "★{label}：出口 $8F = {exit_8f:02X} 出自 $536A，不是分帧里那个恒 $00"
        );
        let stop = [frame.first(0x560A), frame.first(0x560B)]
            .into_iter()
            .flatten()
            .min()
            .expect("合帧里分帧的停表点一定被路过");
        let second = frame.first(0x536A).expect("第二枚写入者这一帧跑过");
        assert!(
            stop < second,
            "★{label}：分帧停表点在第 {stop} 条指令，第二枚写入者第 {second} 条才第一次露面",
        );
        assert!(
            frame.first(0x530A).expect("第一枚写入者跑过")
                < frame.first(0x5552).expect("扫掠入口跑过"),
            "{label}：第一枚在 $5552 的扫掠之前，第二枚在它的出口之后"
        );
    }
}

// ── P320：一帧里 `draw_shrap_frag` 被叫两趟——擦循环与画循环的分界与两趟颜色来源 ──

/// P320 工装：`$5429 LDA $5646,X`／`$542E LDA $5647,X` 那张**颜色对表**的首地址。
const P320_COLOR_TABLE: u16 = 0x5646;

/// P320 工装：[`P320_COLOR_TABLE`] 起采多少字节。
const P320_COLOR_TABLE_BYTES: usize = 32;

/// P320 工装：★擦循环（`$52F2`..`$5319`，逐槽读 `shrp_old_*`）里那枚 `JSR $5420`。
const P320_JSR_ERASE: u16 = 0x5310;

/// P320 工装：★画循环（`$531D`..`$53FC`，逐槽读 `shrp_*` 再把新值抄进 `shrp_old_*`）里那枚 `JSR $5420`。
const P320_JSR_DRAW: u16 = 0x5370;

/// P320 工装：一次调用里要采样的十个点——两枚 `JSR`（[`P320_JSR_ERASE`]／[`P320_JSR_DRAW`]）、
/// `$8F` 的两枚写入者、`draw_shrap_frag` 的入口、算下标的 `ADC $8F`、取两枚掩码的两条 `LDA`、
/// 落笔的两条 `STA`（[`P317_WATCH`] 里那两枚），再加两笔落完之后的 `$5433`
/// （★那一刻读 `[$8D,$8E]` 就是这一趟真正留在零页上的那对掩码）。
const P320_WATCH: [u16; 10] = [
    0x530A, 0x5310, 0x536A, 0x5370, 0x5420, 0x5426, 0x5429, 0x542C, 0x5431, 0x5433,
];

/// P320 工装：被盯指令**将要执行**那一刻的寄存器与相关内存快照。
struct P320Sample {
    step: u32,
    pc: u16,
    a: u8,
    x: u8,
    y: u8,
    /// `[$008F]`——这一刻的下标基数（[`P319_WATCH`] 里那两枚写入者之一刚摆好它）。
    base: u8,
    /// `[$0085]`——槽游标（`draw_shrap_frag` 自己不碰它）。
    slot: u8,
    /// `shrp_old_color $58EA,slot`。
    old_color: u8,
    /// `shrp_color $58A4,slot`。
    new_color: u8,
    /// `[$008D,$008E]`——这一刻零页上那对掩码。
    pair: [u8; 2],
}

/// P320 工装：一次 `draw_shrap_frag` 调用里那对掩码的来龙去脉。
struct P320Event {
    /// `$542C` 将要落笔那一刻是第几条指令。
    step: u32,
    /// ★`1`＝擦趟（从 [`P320_JSR_ERASE`] 进来），`2`＝画趟（从 [`P320_JSR_DRAW`] 进来）。
    pass: u8,
    slot: u8,
    /// 下标基数＝`[$8F]`。
    base: u8,
    /// 下标的另一半＝`Y & 1`。
    parity: u8,
    /// 真正的表下标＝`base + parity`（也是 `$5429` 取数时的 X）。
    index: u8,
    /// `$542C` 存进 `$8D` 的那枚掩码。
    mask_even: u8,
    /// `$5431` 存进 `$8E` 的那枚掩码。
    mask_odd: u8,
    /// 两笔落完之后零页上实际那对（在 `$5433` 采样）。
    landed: [u8; 2],
    /// 表里第 `index`／`index + 1` 枚。
    table: [u8; 2],
    old_color: u8,
    new_color: u8,
}

/// P320 工装：一次合帧（`$427A`→返回桩）里与这两趟画线有关的采样实录。
struct P320Frame {
    steps: u32,
    samples: Vec<P320Sample>,
    table: [u8; P320_COLOR_TABLE_BYTES],
}

impl P320Frame {
    /// 某条被盯 pc 的全部采样（按时刻升序）。
    fn at(&self, pc: u16) -> Vec<&P320Sample> {
        self.samples
            .iter()
            .filter(|sample| sample.pc == pc)
            .collect()
    }
}

/// P320 工装：把一块板复位、摆好 flier，拆熔后从 `$427A` 走一整帧，
/// 沿途在 [`P320_WATCH`] 那十点上做快照（★只采样，不逐条比零页）。
fn p320_frame_run(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
) -> P320Frame {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let mut table = [0u8; P320_COLOR_TABLE_BYTES];
    for (offset, byte) in table.iter_mut().enumerate() {
        *byte = m.peek(P320_COLOR_TABLE + offset as u16);
    }
    arm_call(m, P319_UPDATES_ENTRY);
    let mut samples: Vec<P320Sample> = Vec::new();
    let mut reached = false;
    let mut steps = 0u32;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P320_WATCH.contains(&pc) {
            let slot = m.peek(0x0085);
            samples.push(P320Sample {
                step: step_index,
                pc,
                a: m.cpu.a,
                x: m.cpu.x,
                y: m.cpu.y,
                base: m.peek(0x008F),
                slot,
                old_color: m.peek(0x58EA + u16::from(slot)),
                new_color: m.peek(0x58A4 + u16::from(slot)),
                pair: [m.peek(0x008D), m.peek(0x008E)],
            });
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P320 合帧走查把机器跑崩在 pc {:#06X}（第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
    }
    m.defuse_routines(was_fused);
    assert!(reached, "P320：从 $427A 走 1,200,000 条指令也没回到返回桩");
    P320Frame {
        steps,
        samples,
        table,
    }
}

/// P320 工装：★把 `$542C` 的每一笔落笔按"最近一次进 `draw_shrap_frag` 是从哪枚 `JSR` 来的"
/// 记上趟号——[`P320_JSR_ERASE`] 是擦趟，[`P320_JSR_DRAW`] 是画趟。
/// 两枚 `STA` 与 `$5433` 的采样按调用配成一对掩码，落笔后的零页读回来钉在 [`P320Event::landed`]。
fn p320_events(frame: &P320Frame) -> Vec<P320Event> {
    let mut events: Vec<P320Event> = Vec::new();
    let mut pass = 0u8;
    let mut pending: Option<&P320Sample> = None;
    for sample in &frame.samples {
        match sample.pc {
            P320_JSR_ERASE => pass = 1,
            P320_JSR_DRAW => pass = 2,
            0x542C => pending = Some(sample),
            0x5431 => {
                let first = pending.take().expect("$5431 之前必然先采样到 $542C");
                assert_ne!(pass, 0, "P320：$542C 落笔之前没采到两枚 JSR 里的任何一枚");
                let index = usize::from(sample.x);
                let table_even = *frame.table.get(index).unwrap_or_else(|| {
                    panic!("P320：表下标 {index} 出界（$542C 第 {} 条）", first.step)
                });
                let table_odd = *frame.table.get(index + 1).unwrap_or_else(|| {
                    panic!(
                        "P320：表下标 {} 出界（$5431 第 {} 条）",
                        index + 1,
                        sample.step
                    )
                });
                events.push(P320Event {
                    step: first.step,
                    pass,
                    slot: sample.slot,
                    base: sample.base,
                    parity: sample.y & 1,
                    index: sample.x,
                    mask_even: first.a,
                    mask_odd: sample.a,
                    landed: [0, 0],
                    table: [table_even, table_odd],
                    old_color: sample.old_color,
                    new_color: sample.new_color,
                });
            }
            0x5433 => {
                if let Some(last) = events.last_mut() {
                    assert_eq!(
                        last.landed,
                        [0, 0],
                        "P320：$5433 多采了一次（第 {} 条）",
                        sample.step
                    );
                    last.landed = sample.pair;
                }
            }
            _ => {}
        }
    }
    events
}

/// P320 探针 1：三块板的两趟分界与每笔掩码的来路（要 `--ignored` 才跑）。
#[test]
#[ignore = "P320 probe: the two draw passes inside one frame — boundary, slot order, and where each mask comes from"]
fn probe_p320_two_pass_boundary_and_color_index() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, index) in [("cells[0]", 0usize), ("cells[1]", 1), ("cells[490]", 490)] {
        let frame = p320_frame_run(&mut m, &state, &cells[index].fliers);
        let events = p320_events(&frame);
        let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
        let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
        println!(
            "── {label}：一帧 {} 条指令；颜色对表 ${:04X} = {:02X?}",
            frame.steps, P320_COLOR_TABLE, frame.table
        );
        println!(
            "   JSR 到访：擦趟 {:>2} 次／画趟 {:>2} 次；$5420 入口 {:>2} 次；$8F 两枚 {:>2}/{:>2} 次",
            frame.at(P320_JSR_ERASE).len(),
            frame.at(P320_JSR_DRAW).len(),
            frame.at(0x5420).len(),
            frame.at(0x530A).len(),
            frame.at(0x536A).len()
        );
        println!(
            "   擦趟 {} 笔（第 {}..第 {} 条）／画趟 {} 笔（第 {}..第 {} 条）",
            erase.len(),
            erase.first().map_or(0, |event| event.step),
            erase.last().map_or(0, |event| event.step),
            draw.len(),
            draw.first().map_or(0, |event| event.step),
            draw.last().map_or(0, |event| event.step)
        );
        for event in &events {
            println!(
                "   第 {:>6} 条 趟{} 槽{:>2} base={:02X} parity={} index={:>2} 掩码=({:02X},{:02X}) 零页=({:02X},{:02X}) 表=({:02X},{:02X}) old={:02X} new={:02X}",
                event.step,
                event.pass,
                event.slot,
                event.base,
                event.parity,
                event.index,
                event.mask_even,
                event.mask_odd,
                event.landed[0],
                event.landed[1],
                event.table[0],
                event.table[1],
                event.old_color,
                event.new_color
            );
        }
    }
}

/// P320 探针 2：★980 格普查——两趟的分界、下标算式、掩码是否就是表里那两枚、
/// 以及两趟各自的下标基数是不是那两枚 `shrp_*_color`（要 `--ignored` 才跑）。
#[test]
#[ignore = "P320 probe: census over the 980 cells — pass split, index arithmetic, table identity, colour source"]
fn probe_p320_two_pass_invariants_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut splits: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut crossings: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    let mut bad_index = 0usize;
    let mut bad_table = 0usize;
    let mut bad_landed = 0usize;
    let mut bad_base_erase = 0usize;
    let mut bad_base_draw = 0usize;
    let mut bad_slot_order = 0usize;
    let mut mask_erase: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let mut mask_draw: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let mut base_erase: BTreeMap<u8, usize> = BTreeMap::new();
    let mut base_draw: BTreeMap<u8, usize> = BTreeMap::new();
    let mut parity_erase: BTreeMap<u8, usize> = BTreeMap::new();
    let mut parity_draw: BTreeMap<u8, usize> = BTreeMap::new();
    let mut index_draw: BTreeMap<u8, usize> = BTreeMap::new();
    let mut draw_base_zero_frames = 0usize;
    let mut erase_last_steps: BTreeMap<u32, usize> = BTreeMap::new();
    let mut frames = 0usize;
    for cell in &cells {
        let frame = p320_frame_run(&mut m, &state, &cell.fliers);
        let events = p320_events(&frame);
        frames += 1;
        let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
        let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
        if draw.iter().all(|event| event.base == 0) {
            draw_base_zero_frames += 1;
        }
        *splits.entry((erase.len(), draw.len())).or_default() += 1;
        if let (Some(last_erase), Some(first_draw)) = (erase.last(), draw.first()) {
            let key = (last_erase.step, first_draw.step);
            *crossings.entry(key).or_default() += 1;
        }
        if let Some(last_erase) = erase.last() {
            *erase_last_steps.entry(last_erase.step).or_default() += 1;
        }
        for (pass, events_pass, tally) in
            [(1u8, &erase, &mut mask_erase), (2u8, &draw, &mut mask_draw)]
        {
            let slots: Vec<u8> = events_pass.iter().map(|event| event.slot).collect();
            if slots != (0u8..14).collect::<Vec<u8>>() {
                bad_slot_order += 1;
            }
            for event in events_pass.iter() {
                if usize::from(event.index) != usize::from(event.base) + usize::from(event.parity) {
                    bad_index += 1;
                }
                if event.mask_even != event.table[0] || event.mask_odd != event.table[1] {
                    bad_table += 1;
                }
                if event.landed != [event.mask_even, event.mask_odd] {
                    bad_landed += 1;
                }
                if pass == 1 && event.base != event.old_color {
                    bad_base_erase += 1;
                }
                if pass == 2 && event.base != event.new_color {
                    bad_base_draw += 1;
                }
                if pass == 1 {
                    *base_erase.entry(event.base).or_default() += 1;
                    *parity_erase.entry(event.parity).or_default() += 1;
                } else {
                    *base_draw.entry(event.base).or_default() += 1;
                    *parity_draw.entry(event.parity).or_default() += 1;
                    *index_draw.entry(event.index).or_default() += 1;
                }
                *tally.entry((event.mask_even, event.mask_odd)).or_default() += 1;
            }
        }
    }
    println!("普查 {frames} 格");
    println!("两趟笔数分布 (擦,画): {splits:?}");
    println!("分界点 (擦末笔,画首笔) 分布: {crossings:?}");
    println!(
        "下标算式破口 {bad_index}／掩码不等于表里那两枚 {bad_table}／落笔与掩码不合 {bad_landed}"
    );
    println!(
        "擦趟基数不等于 shrp_old_color {bad_base_erase}／画趟基数不等于 shrp_color {bad_base_draw}"
    );
    println!("槽序不是 0..13 的趟数 {bad_slot_order}");
    println!("擦趟掩码对分布: {mask_erase:?}");
    println!("画趟掩码对分布: {mask_draw:?}");
    println!("擦趟基数分布: {base_erase:?}／画趟基数分布: {base_draw:?}");
    println!("擦趟奇偶分布: {parity_erase:?}／画趟奇偶分布: {parity_draw:?}");
    println!("画趟下标分布: {index_draw:?}");
    println!("画趟基数全 0 的格数: {draw_base_zero_frames}");
    println!("擦趟末笔步数分布: {erase_last_steps:?}");
}

/// P320 证人：`$5646` 颜色对表在本板上的实测快照（32 字节，三块板与 980 格全等）。
const P320_TABLE_SNAPSHOT: [u8; P320_COLOR_TABLE_BYTES] = [
    0xFF, 0xFF, 0xFF, 0x2A, 0x55, 0x2A, 0x55, 0xAA, 0xD5, 0xAA, 0xD5, 0x09, 0x13, 0x1D, 0x27, 0x31,
    0x3B, 0x45, 0x66, 0x56, 0xAC, 0x56, 0xF2, 0x56, 0x38, 0x57, 0x7E, 0x57, 0xC4, 0x57, 0x0A, 0x58,
];

/// P320 证人一：★一帧里 `$5420 draw_shrap_frag` 被叫**两趟**，两趟各十四笔，
/// 分界在两枚不同的 `JSR` 上——擦循环那枚 `$5310`、画循环那枚 `$5370`。
///
/// P317 数到"`$542C/$5431` 各 14 次"、P319 数到"合帧一帧里各 **28** 次＝两趟各 14"，
/// 但都没说这两趟**从哪儿进来、在什么时候换档**。本证人用 [`p320_events`] 把趟号
/// 记在每笔落笔上（趟号＝最近一次进 `draw_shrap_frag` 之前路过的那枚 `JSR`），三块板实测：
/// * `cells[0]`/`cells[1]` 一帧 **11,764** 条指令：擦趟十四笔在第 **3715..6341** 条、
///   画趟十四笔在第 **6801..11592** 条；`cells[490]`（走命中支）一帧 **13,565** 条：
///   擦趟同在第 3715..6341 条、画趟推迟到第 **8322..13414** 条——★两趟的间距由
///   命中那一截的长短决定，擦趟的位置却一格不差；
/// * 两枚 `JSR` 各到访 **14** 次、`$5420` 入口 **28** 次、`$8F` 的两枚写入者 `$530A`/`$536A`
///   各 **14** 次——★每笔落笔都排在它自己那枚 `JSR` 之后（逐笔配对核验，不是总量巧合）；
/// * 两趟的槽序都恰为 `0..13` 各一次（擦趟按槽升序擦旧痕，画趟按同一顺序画新痕）；
/// * ★擦趟末笔严格早于画趟首笔 ⇒ 同一帧里"先把上一帧的痕擦掉、再画这一帧的痕"，
///   中间隔着几千条别的指令，不存在交错。
#[test]
fn one_frame_draws_shrapnel_twice_fourteen_strokes_apiece() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, cell_index, steps, erase_first, erase_last, draw_first, draw_last) in [
        (
            "cells[0]", 0usize, 11764u32, 3715u32, 6341u32, 6801u32, 11592u32,
        ),
        ("cells[1]", 1, 11764, 3715, 6341, 6801, 11592),
        ("cells[490]", 490, 13565, 3715, 6341, 8322, 13414),
    ] {
        let frame = p320_frame_run(&mut m, &state, &cells[cell_index].fliers);
        let events = p320_events(&frame);
        let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
        let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
        assert_eq!(
            frame.table, P320_TABLE_SNAPSHOT,
            "{label}：颜色对表 $5646 的快照"
        );
        assert_eq!(frame.steps, steps, "{label}：一帧的指令总数");
        assert_eq!(
            (
                frame.at(P320_JSR_ERASE).len(),
                frame.at(P320_JSR_DRAW).len(),
                frame.at(0x5420).len(),
                frame.at(0x530A).len(),
                frame.at(0x536A).len(),
            ),
            (14, 14, 28, 14, 14),
            "★{label}：两枚 JSR 各 14 次、$5420 入口 28 次＝两趟各 14；$8F 的两枚写入者各 14 次"
        );
        assert_eq!(
            (erase.len(), draw.len()),
            (14, 14),
            "★{label}：一帧 28 笔落笔，擦趟与画趟各分到 14 笔"
        );
        assert_eq!(
            (
                erase.first().expect("擦趟有笔").step,
                erase.last().expect("擦趟有末笔").step,
                draw.first().expect("画趟有笔").step,
                draw.last().expect("画趟有末笔").step,
            ),
            (erase_first, erase_last, draw_first, draw_last),
            "★{label}：两趟的分界（擦趟首末／画趟首末，单位＝一帧里的第几条指令）"
        );
        for (name, strokes) in [("擦趟", &erase), ("画趟", &draw)] {
            let slots: Vec<u8> = strokes.iter().map(|event| event.slot).collect();
            assert_eq!(
                slots,
                (0u8..14).collect::<Vec<u8>>(),
                "★{label}：{name}的槽序恰为 0..13 各一次"
            );
        }
        for (name, visits, strokes) in [
            ("擦趟", frame.at(P320_JSR_ERASE), &erase),
            ("画趟", frame.at(P320_JSR_DRAW), &draw),
        ] {
            assert_eq!(
                visits.len(),
                strokes.len(),
                "{label}：{name}的 JSR 数与落笔数相配"
            );
            for (visit, stroke) in visits.iter().zip(strokes.iter()) {
                assert!(
                    visit.step < stroke.step,
                    "★{label}：{name}第 {} 笔（第 {} 条）没有排在它自己那枚 JSR（第 {} 条）之后",
                    stroke.slot,
                    stroke.step,
                    visit.step
                );
            }
        }
        assert!(
            erase.last().expect("擦趟有末笔").step < draw.first().expect("画趟有首笔").step,
            "★{label}：擦趟末笔晚于画趟首笔 ⇒ 两趟交错"
        );
    }
}

/// P320 证人二：★每笔落笔的那对掩码是**表里取来的**，下标＝`[$008F] + (Y & 1)`，
/// 而 `$8F` 的两枚写入者正好按趟喂不同的东西——擦趟喂 `shrp_old_color`、画趟喂 `shrp_color`。
///
/// P317 说"`$8D/$8E` 恒 `$FF`、13,720 次写入零痕迹"；P318 说"喂进去的 `shrp_old_color`
/// 实测全 `$00`"；P319 说"弹片那一路的末笔出口是颜色字节"。本证人把这三句接成一条链，
/// 三块板 84 笔逐笔核验（★无一破口）：
/// * `index == base + (Y & 1)`、`(mask_even, mask_odd) == (table[index], table[index + 1])`、
///   `landed == (mask_even, mask_odd)`——落笔后从 `$5433` 读回的零页就是这一对，没有第三手；
/// * ★擦趟十四笔：`base == shrp_old_color`（本板全 `$00`）且 `Y & 1` 全为 `1` ⇒ 下标恒 `1`
///   ⇒ 掩码恒 `($FF,$FF)`＝表里第 1/2 枚——★这就是 P317 那句"恒 `$FF`"的出处；
/// * ★画趟十四笔：`base == shrp_color`（`cells[0]`/`cells[1]` 全 `$08`、`cells[490]` 是
///   `$08`/`$04` 混合）⇒ 下标挪到 `8`/`9` 或 `4`/`5` ⇒ 掩码落在 hires 颜色字节上：
///   `cells[0]`/`cells[1]` 是 `12 × (AA,D5) + 2 × (D5,AA)`（槽 8、11 因 `Y` 为偶数换序），
///   `cells[490]` 是 `2 × (AA,D5) + 7 × (2A,55) + 5 × (55,2A)`。
#[test]
fn each_stroke_pair_comes_from_the_color_table_indexed_by_color_and_parity() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let erase_index: [u8; 14] = [1u8; 14];
    let draw_index_flat: [u8; 14] = [9, 9, 9, 9, 9, 9, 9, 9, 8, 9, 9, 8, 9, 9];
    let draw_index_hit: [u8; 14] = [9, 9, 5, 5, 5, 4, 5, 5, 4, 4, 5, 5, 4, 4];
    let flat_masks: BTreeMap<(u8, u8), usize> =
        [((0xAAu8, 0xD5u8), 12usize), ((0xD5u8, 0xAAu8), 2)]
            .into_iter()
            .collect();
    let hit_masks: BTreeMap<(u8, u8), usize> = [
        ((0xAAu8, 0xD5u8), 2usize),
        ((0x2Au8, 0x55u8), 7),
        ((0x55u8, 0x2Au8), 5),
    ]
    .into_iter()
    .collect();
    let all_ff: BTreeMap<(u8, u8), usize> = [((0xFFu8, 0xFFu8), 14usize)].into_iter().collect();
    for (label, cell_index, want_draw_index, want_draw_masks) in [
        ("cells[0]", 0usize, &draw_index_flat, &flat_masks),
        ("cells[1]", 1, &draw_index_flat, &flat_masks),
        ("cells[490]", 490, &draw_index_hit, &hit_masks),
    ] {
        let frame = p320_frame_run(&mut m, &state, &cells[cell_index].fliers);
        assert_eq!(
            frame.table, P320_TABLE_SNAPSHOT,
            "{label}：颜色对表 $5646 的快照"
        );
        let events = p320_events(&frame);
        for event in &events {
            assert_eq!(
                usize::from(event.index),
                usize::from(event.base) + usize::from(event.parity),
                "★{label} 第 {} 条：下标应等于 [$8F]({:02X}) + (Y & 1)({})",
                event.step,
                event.base,
                event.parity
            );
            assert_eq!(
                [event.mask_even, event.mask_odd],
                event.table,
                "★{label} 第 {} 条：掩码对应等于表里第 {} 与 {} 枚",
                event.step,
                event.index,
                event.index + 1
            );
            assert_eq!(
                event.landed,
                [event.mask_even, event.mask_odd],
                "★{label} 第 {} 条：两笔落完后零页上就是这一对",
                event.step
            );
        }
        let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
        let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
        let mut erase_masks: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        for event in &erase {
            assert_eq!(
                event.base, event.old_color,
                "★{label}：擦趟槽 {} 的下标基数应就是 shrp_old_color",
                event.slot
            );
            assert_eq!(
                event.parity, 1,
                "★{label}：擦趟槽 {} 的 Y & 1 应恒为 1（⇒ 下标恒 1）",
                event.slot
            );
            *erase_masks
                .entry((event.mask_even, event.mask_odd))
                .or_default() += 1;
        }
        assert_eq!(
            erase.iter().map(|event| event.index).collect::<Vec<u8>>(),
            erase_index.to_vec(),
            "★{label}：擦趟十四笔的表下标全为 1 ⇒ 掩码取表的第 1/2 枚"
        );
        assert_eq!(
            erase_masks, all_ff,
            "★{label}：擦趟十四笔的掩码对全是 ($FF,$FF)＝P317 那句恒 $FF 的出处"
        );
        assert_eq!(
            draw.iter().map(|event| event.index).collect::<Vec<u8>>(),
            want_draw_index.to_vec(),
            "★{label}：画趟十四笔按槽 0..13 的下标序列"
        );
        let mut draw_masks: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        for event in &draw {
            assert_eq!(
                event.base, event.new_color,
                "★{label}：画趟槽 {} 的下标基数应就是 shrp_color",
                event.slot
            );
            *draw_masks
                .entry((event.mask_even, event.mask_odd))
                .or_default() += 1;
        }
        assert_eq!(
            draw_masks, *want_draw_masks,
            "★{label}：画趟十四笔的颜色分布由 shrp_color 决定"
        );
    }
}

/// P320 证人三：★上面那两条在 980 格上**全部**成立——两趟各十四笔、下标算式、
/// 掩码即表里那两枚、落笔即掩码、两趟的基数分别等于 `shrp_old_color`/`shrp_color`。
///
/// 980 格实测（[`p320_frame_run`] 走完整帧，★一格都不例外）：
/// * 两趟笔数分布只有 `(14, 14)` 一种，共 980 格；每格 28 笔 ⇒ 27,440 笔；
/// * 六项破口计数全为 **0**：下标算式／掩码不等于表里那两枚／落笔与掩码不合／
///   擦趟基数不等于 `shrp_old_color`／画趟基数不等于 `shrp_color`／槽序不是 `0..13`（1,960 趟）；
/// * ★擦趟 13,720 笔的基数全为 `$00`、`Y & 1` 全为 `1`、掩码对全是 `($FF,$FF)`
///   ⇒ P317 的"13,720 次写入零痕迹／恒 `$FF`"在 980 格上无一例外，其成因是本板
///   `shrp_old_color` 全 `$00` 把下标钉在表的第 1 枚；
/// * 画趟 13,720 笔的基数只有 `$04`（2,772 笔）与 `$08`（10,948 笔）两种，★基数全为 `$00`
///   的格数 **0**；下标只落在 `4`/`5`/`8`/`9` 四枚，掩码对恰是表里那四对：
///   `(2A,55)` 1,394／`(55,2A)` 1,378／`(AA,D5)` 9,450／`(D5,AA)` 1,498；
/// * 擦趟末笔只有第 **6341**（770 格）与第 **6343**（210 格）两条，★每格的画趟首笔都晚于它。
#[test]
fn the_two_pass_split_and_index_arithmetic_hold_on_all_nine_hundred_eighty_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut split_counts: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut erase_masks: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let mut draw_masks: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let mut erase_base: BTreeMap<u8, usize> = BTreeMap::new();
    let mut erase_parity: BTreeMap<u8, usize> = BTreeMap::new();
    let mut draw_base: BTreeMap<u8, usize> = BTreeMap::new();
    let mut draw_index: BTreeMap<u8, usize> = BTreeMap::new();
    let mut erase_last_steps: BTreeMap<u32, usize> = BTreeMap::new();
    let mut bad_index = 0usize;
    let mut bad_table = 0usize;
    let mut bad_landed = 0usize;
    let mut bad_base_erase = 0usize;
    let mut bad_base_draw = 0usize;
    let mut bad_slot_order = 0usize;
    let mut frames = 0usize;
    let mut draw_base_zero_frames = 0usize;
    for cell in &cells {
        let frame = p320_frame_run(&mut m, &state, &cell.fliers);
        assert_eq!(
            frame.table, P320_TABLE_SNAPSHOT,
            "颜色对表 $5646 的快照逐格相同"
        );
        frames += 1;
        let events = p320_events(&frame);
        let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
        let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
        *split_counts.entry((erase.len(), draw.len())).or_default() += 1;
        let slots_ok = |strokes: &[&P320Event]| strokes.iter().map(|event| event.slot).eq(0u8..14);
        for strokes in [&erase, &draw] {
            if !slots_ok(strokes) {
                bad_slot_order += 1;
            }
        }
        if let (Some(last_erase), Some(first_draw)) = (erase.last(), draw.first()) {
            assert!(
                last_erase.step < first_draw.step,
                "★第 {frames} 格：擦趟末笔 {} 没有早于画趟首笔 {}",
                last_erase.step,
                first_draw.step
            );
            *erase_last_steps.entry(last_erase.step).or_default() += 1;
        }
        if draw.iter().all(|event| event.base == 0) {
            draw_base_zero_frames += 1;
        }
        for (pass, strokes) in [(1u8, &erase), (2u8, &draw)] {
            for event in strokes {
                if usize::from(event.index) != usize::from(event.base) + usize::from(event.parity) {
                    bad_index += 1;
                }
                if event.mask_even != event.table[0] || event.mask_odd != event.table[1] {
                    bad_table += 1;
                }
                if event.landed != [event.mask_even, event.mask_odd] {
                    bad_landed += 1;
                }
                if pass == 1 {
                    if event.base != event.old_color {
                        bad_base_erase += 1;
                    }
                    *erase_base.entry(event.base).or_default() += 1;
                    *erase_parity.entry(event.parity).or_default() += 1;
                    *erase_masks
                        .entry((event.mask_even, event.mask_odd))
                        .or_default() += 1;
                } else {
                    if event.base != event.new_color {
                        bad_base_draw += 1;
                    }
                    *draw_base.entry(event.base).or_default() += 1;
                    *draw_index.entry(event.index).or_default() += 1;
                    *draw_masks
                        .entry((event.mask_even, event.mask_odd))
                        .or_default() += 1;
                }
            }
        }
    }
    assert_eq!(frames, 980, "P315 的板 (3,3) 有 980 格");
    let want_splits: BTreeMap<(usize, usize), usize> =
        [((14usize, 14usize), 980usize)].into_iter().collect();
    assert_eq!(
        split_counts, want_splits,
        "★980 格的两趟笔数全是 (擦 14, 画 14)：{:?}",
        split_counts
    );
    assert_eq!(
        bad_index, 0,
        "★980 格 27,440 笔里下标算式 index = base + (Y & 1) 无一破口"
    );
    assert_eq!(
        bad_table, 0,
        "★980 格里掩码对不等于表里第 index/index+1 枚的笔数"
    );
    assert_eq!(bad_landed, 0, "★980 格里两笔落完后零页与掩码对不合的笔数");
    assert_eq!(
        bad_base_erase, 0,
        "★擦趟的下标基数在 980 格里全等于 shrp_old_color"
    );
    assert_eq!(
        bad_base_draw, 0,
        "★画趟的下标基数在 980 格里全等于 shrp_color"
    );
    assert_eq!(bad_slot_order, 0, "★1,960 趟的槽序全是 0..13 各一次");
    let want_erase_masks: BTreeMap<(u8, u8), usize> =
        [((0xFFu8, 0xFFu8), 13720usize)].into_iter().collect();
    assert_eq!(
        erase_masks, want_erase_masks,
        "★擦趟 13,720 笔的掩码对全是 ($FF,$FF)：{:?}",
        erase_masks
    );
    let want_draw_masks: BTreeMap<(u8, u8), usize> = [
        ((0x2Au8, 0x55u8), 1394usize),
        ((0x55u8, 0x2Au8), 1378),
        ((0xAAu8, 0xD5u8), 9450),
        ((0xD5u8, 0xAAu8), 1498),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        draw_masks, want_draw_masks,
        "★画趟 13,720 笔的颜色只出自表里那四对：{:?}",
        draw_masks
    );
    let want_erase_base: BTreeMap<u8, usize> = [(0u8, 13720usize)].into_iter().collect();
    let want_erase_parity: BTreeMap<u8, usize> = [(1u8, 13720usize)].into_iter().collect();
    let want_draw_base: BTreeMap<u8, usize> =
        [(4u8, 2772usize), (8u8, 10948)].into_iter().collect();
    let want_draw_index: BTreeMap<u8, usize> =
        [(4u8, 1378usize), (5u8, 1394), (8u8, 1498), (9u8, 9450)]
            .into_iter()
            .collect();
    let want_erase_last: BTreeMap<u32, usize> =
        [(6341u32, 770usize), (6343u32, 210)].into_iter().collect();
    assert_eq!(
        erase_base, want_erase_base,
        "★擦趟的下标基数 980 格里全是 $00"
    );
    assert_eq!(
        erase_parity, want_erase_parity,
        "★擦趟的 Y & 1 980 格里全是 1 ⇒ 下标恒 1"
    );
    assert_eq!(
        draw_base, want_draw_base,
        "★画趟的下标基数只有 $04/$08 两种"
    );
    assert_eq!(
        draw_index, want_draw_index,
        "★画趟的表下标只落在 4/5/8/9 四枚"
    );
    assert_eq!(
        erase_last_steps, want_erase_last,
        "★擦趟末笔只有第 6341/6343 两条"
    );
    assert_eq!(
        draw_base_zero_frames, 0,
        "★画趟基数全为 $00 的格数＝0 ⇒ 颜色一定来自 shrp_color"
    );
}

// ── P321：同一块板连跑两帧——擦趟那对掩码是不是上一帧画趟留下的那对 ──

/// P321 工装：`shrp_y $587A`。
const P321_SHRP_Y: u16 = 0x587A;

/// P321 工装：`shrp_status $5896`。
const P321_SHRP_STATUS: u16 = 0x5896;

/// P321 工装：`shrp_color $58A4`——画趟那笔 `STA $8F` 的来处。
const P321_SHRP_COLOR: u16 = 0x58A4;

/// P321 工装：`shrp_old_y $58CE`——擦趟那笔 `LDA $58CE,X` 的去处。
const P321_SHRP_OLD_Y: u16 = 0x58CE;

/// P321 工装：`shrp_old_status $58DC`。
const P321_SHRP_OLD_STATUS: u16 = 0x58DC;

/// P321 工装：★画循环末尾那段拷贝指令的首地址 `$5375 LDA $58A4,X`（紧跟 `$5378 STA $58EA,X`，
/// 一路到 `$5390 STA $58DC,X` 抄满五条）。★这一刻画趟刚返回、运动段（`$5393` 之后）还没跑，
/// 是"上一帧的 live 抄成这一帧的 old"这条律**唯一能被直接看见**的瞬间。
const P321_COPY_HEAD: u16 = 0x5375;

/// P321 工装：[`P320_WATCH`] 那十点再加 [`P321_COPY_HEAD`]。★只有 [`p321_frame_now`] 用这份；
/// [`p320_events`] 对认不出的 pc 一律跳过，所以多出来的一点不打乱它的配对。
const P321_WATCH: [u16; 11] = [
    0x530A, 0x5310, 0x536A, 0x5370, 0x5420, 0x5426, 0x5429, 0x542C, 0x5431, 0x5433, 0x5375,
];

/// P321 工装：十四槽某一条弹片数组的整条快照。
fn p321_bytes(m: &SemanticMachine, base: u16) -> [u8; P318_SHRP_SLOTS] {
    std::array::from_fn(|k| m.peek(base + u16::try_from(k).expect("槽位在 u16 内")))
}

/// P321 工装：帧边界上十四槽的 `color/old_color`、`y/old_y`、`status/old_status` 六条数组。
/// ★[`P315Cell`] 只给每格一次的准备件，这里给的是**跑完之后**板上真正留下的那六条，
/// 用来把拷贝律钉在 RAM 上，而不是只从落笔事件反推。
#[derive(Clone)]
struct P321Slots {
    color: [u8; P318_SHRP_SLOTS],
    old_color: [u8; P318_SHRP_SLOTS],
    y: [u8; P318_SHRP_SLOTS],
    old_y: [u8; P318_SHRP_SLOTS],
    status: [u8; P318_SHRP_SLOTS],
    old_status: [u8; P318_SHRP_SLOTS],
}

impl P321Slots {
    /// P321 工装：抄当前板上这六条数组。
    fn capture(m: &SemanticMachine) -> P321Slots {
        P321Slots {
            color: p321_bytes(m, P321_SHRP_COLOR),
            old_color: p321_bytes(m, P318_SHRP_OLD_COLOR),
            y: p321_bytes(m, P321_SHRP_Y),
            old_y: p321_bytes(m, P321_SHRP_OLD_Y),
            status: p321_bytes(m, P321_SHRP_STATUS),
            old_status: p321_bytes(m, P321_SHRP_OLD_STATUS),
        }
    }

    /// P321 工装：同一时刻 `old_* != live_*` 的槽数，按 `color`/`y`/`status` 分列。
    /// ★不为零才是常态——拷贝之后运动段还要改 live（P305 的重力/命中都在那一段）。
    fn gaps(&self) -> (usize, usize, usize) {
        let mut out = (0usize, 0usize, 0usize);
        for k in 0..P318_SHRP_SLOTS {
            if self.color[k] != self.old_color[k] {
                out.0 += 1;
            }
            if self.y[k] != self.old_y[k] {
                out.1 += 1;
            }
            if self.status[k] != self.old_status[k] {
                out.2 += 1;
            }
        }
        out
    }

    /// P321 工装：★拷贝律的帧边界口径——本快照的 `old_*` 三条逐槽等于 `earlier` 的 `live_*`
    /// 三条吗？返回三条各自的破口槽数（`color`/`y`/`status`）。
    fn carry_gaps(&self, earlier: &P321Slots) -> (usize, usize, usize) {
        let mut out = (0usize, 0usize, 0usize);
        for k in 0..P318_SHRP_SLOTS {
            if self.old_color[k] != earlier.color[k] {
                out.0 += 1;
            }
            if self.old_y[k] != earlier.y[k] {
                out.1 += 1;
            }
            if self.old_status[k] != earlier.status[k] {
                out.2 += 1;
            }
        }
        out
    }

    /// P321 工装：两份快照逐槽逐条不同的字节位数（六条 × 14 槽 ＝ 84 个位）。
    fn diff(&self, other: &P321Slots) -> usize {
        let mut gaps = 0usize;
        for (mine, theirs) in [
            (&self.color, &other.color),
            (&self.old_color, &other.old_color),
            (&self.y, &other.y),
            (&self.old_y, &other.old_y),
            (&self.status, &other.status),
            (&self.old_status, &other.old_status),
        ] {
            for k in 0..P318_SHRP_SLOTS {
                if mine[k] != theirs[k] {
                    gaps += 1;
                }
            }
        }
        gaps
    }
}

/// P321 工装：一次连跑两帧的实录——两帧各自的 [`P320Frame`]（★[`p320_events`] 直接可喂），
/// 加上帧边界上的三张槽快照：跑第一帧之前／第一帧之后＝第二帧之前／第二帧之后。
struct P321Run {
    first: P320Frame,
    second: P320Frame,
    before: P321Slots,
    mid: P321Slots,
    after: P321Slots,
}

/// P321 工装：★在**当前板**上再走一帧——不复位、不摆 flier、不动拆熔开关。
/// 采样点用 [`P321_WATCH`]，结构沿用 [`P320Frame`]，所以 [`p320_events`]、[`P320Event`]
/// 那一整套读法在第二帧上一字不改地能用。
fn p321_frame_now(m: &mut SemanticMachine) -> P320Frame {
    let mut table = [0u8; P320_COLOR_TABLE_BYTES];
    for (offset, byte) in table.iter_mut().enumerate() {
        *byte = m.peek(P320_COLOR_TABLE + offset as u16);
    }
    arm_call(m, P319_UPDATES_ENTRY);
    let mut samples: Vec<P320Sample> = Vec::new();
    let mut reached = false;
    let mut steps = 0u32;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P321_WATCH.contains(&pc) {
            let slot = m.peek(0x0085);
            samples.push(P320Sample {
                step: step_index,
                pc,
                a: m.cpu.a,
                x: m.cpu.x,
                y: m.cpu.y,
                base: m.peek(0x008F),
                slot,
                old_color: m.peek(P318_SHRP_OLD_COLOR + u16::from(slot)),
                new_color: m.peek(P321_SHRP_COLOR + u16::from(slot)),
                pair: [m.peek(0x008D), m.peek(0x008E)],
            });
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P321 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
    }
    assert!(reached, "P321：从 $427A 走 1,200,000 条指令也没回到返回桩");
    P320Frame {
        steps,
        samples,
        table,
    }
}

/// P321 工装：把一块板复位、摆好 flier、拆熔，★连着走两帧 `$427A`——
/// 两帧之间不复位、不重摆 flier、不重抄零页；末了把拆熔开关还原。
fn p321_two_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
) -> P321Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let before = P321Slots::capture(m);
    let first = p321_frame_now(m);
    let mid = P321Slots::capture(m);
    let second = p321_frame_now(m);
    let after = P321Slots::capture(m);
    m.defuse_routines(was_fused);
    P321Run {
        first,
        second,
        before,
        mid,
        after,
    }
}

/// P321 工装：一帧里两趟的落笔按趟分开（★`p320_events` 的返回按 pc 顺序排，趟号已钉好）。
fn p321_split(events: &[P320Event]) -> (Vec<&P320Event>, Vec<&P320Event>) {
    let erase: Vec<&P320Event> = events.iter().filter(|event| event.pass == 1).collect();
    let draw: Vec<&P320Event> = events.iter().filter(|event| event.pass == 2).collect();
    (erase, draw)
}

/// P321 工装：一帧里 [`P321_COPY_HEAD`] 那枚采样的槽序（应为 `0..13` 各一次）。
fn p321_copy_head(frame: &P320Frame) -> Vec<&P320Sample> {
    frame.at(P321_COPY_HEAD)
}

/// P321 探针 1：三块板连跑两帧——两帧分界、逐槽拷贝律、掩码对复现（要 `--ignored` 才跑）。
#[test]
#[ignore = "P321 probe: two frames on one board — the copy law at $5375 and how the erase mask carries over"]
fn probe_p321_two_frame_carry_over() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, index) in [("cells[0]", 0usize), ("cells[1]", 1), ("cells[490]", 490)] {
        let run = p321_two_frames(&mut m, &state, &cells[index].fliers);
        let ev1 = p320_events(&run.first);
        let ev2 = p320_events(&run.second);
        let (erase1, draw1) = p321_split(&ev1);
        let (erase2, draw2) = p321_split(&ev2);
        let edge = |strokes: &[&P320Event]| -> (u32, u32) {
            (
                strokes.first().map_or(0, |event| event.step),
                strokes.last().map_or(0, |event| event.step),
            )
        };
        println!(
            "── {label}：帧 1 {} 条 擦 {:?} 画 {:?}｜帧 2 {} 条 擦 {:?} 画 {:?}",
            run.first.steps,
            edge(&erase1),
            edge(&draw1),
            run.second.steps,
            edge(&erase2),
            edge(&draw2)
        );
        println!(
            "   两帧笔数：帧 1 (擦,画)=({},{}) 帧 2 (擦,画)=({},{})；拷贝头采样 帧 1 {} 次／帧 2 {} 次",
            erase1.len(),
            draw1.len(),
            erase2.len(),
            draw2.len(),
            p321_copy_head(&run.first).len(),
            p321_copy_head(&run.second).len()
        );
        println!(
            "   old_color：before={:?} → mid={:?} → after={:?}",
            run.before.old_color, run.mid.old_color, run.after.old_color
        );
        println!(
            "   live color：before={:?} → mid={:?} → after={:?}",
            run.before.color, run.mid.color, run.after.color
        );
        println!(
            "   同时刻破口 (color,y,status)：before={:?} mid={:?} after={:?}",
            run.before.gaps(),
            run.mid.gaps(),
            run.after.gaps()
        );
        println!(
            "   ★拷贝律破口：mid.old vs before.live={:?} after.old vs mid.live={:?}",
            run.mid.carry_gaps(&run.before),
            run.after.carry_gaps(&run.mid)
        );
        println!(
            "   快照差异：before→mid={} after→mid={}（84 位里）",
            run.before.diff(&run.mid),
            run.after.diff(&run.mid)
        );
        println!(
            "   y/old_y：mid={:?}/{:?} after={:?}/{:?}",
            run.mid.y, run.mid.old_y, run.after.y, run.after.old_y
        );
        println!(
            "   status/old_status：mid={:?}/{:?} after={:?}/{:?}",
            run.mid.status, run.mid.old_status, run.after.status, run.after.old_status
        );
        let head1 = p321_copy_head(&run.first);
        for slot in 0..P318_SHRP_SLOTS {
            let d = draw1[slot];
            let e = erase2[slot];
            let h = head1[slot];
            println!(
                "   槽 {:>2}：帧1画 new=${:02X} par={} 掩码=({:02X},{:02X}) idx={} ‖ 拷贝头 slot={} new=${:02X} old=${:02X} ‖ 帧2擦 old=${:02X} base=${:02X} par={} 掩码=({:02X},{:02X}) idx={} ‖ 同par={} 同掩码={} ‖ mid old=${:02X} color=${:02X}｜帧2画 new=${:02X} par={} 掩码=({:02X},{:02X})",
                slot,
                d.new_color,
                d.parity,
                d.mask_even,
                d.mask_odd,
                d.index,
                h.slot,
                h.new_color,
                h.old_color,
                e.old_color,
                e.base,
                e.parity,
                e.mask_even,
                e.mask_odd,
                e.index,
                d.parity == e.parity,
                (d.mask_even, d.mask_odd) == (e.mask_even, e.mask_odd),
                run.mid.old_color[slot],
                run.mid.color[slot],
                draw2[slot].new_color,
                draw2[slot].parity,
                draw2[slot].mask_even,
                draw2[slot].mask_odd,
            );
        }
    }
}

/// P321 工装：980 格两帧口径的普查累加器——证人三与探针 2 共用一份，
/// 免得两处各写一遍判据（写了两次就会有一次是错的）。
#[derive(Default)]
struct P321Census {
    /// 跑了多少格（一格＝连跑两帧）。
    cells: usize,
    /// 两趟笔数分布，下标 `0`＝帧 1、`1`＝帧 2。
    split: [BTreeMap<(usize, usize), usize>; 2],
    /// 一帧指令数的最小/最大值，下标同上。
    steps: [(u32, u32); 2],
    /// ★六项落笔破口（两帧合并计数）：下标算式／掩码不合表／落笔不合掩码／
    /// 擦趟基数不合 `shrp_old_color`／画趟基数不合 `shrp_color`／槽序不是 `0..13`。
    bad_index: usize,
    bad_table: usize,
    bad_landed: usize,
    bad_base_erase: usize,
    bad_base_draw: usize,
    bad_slot_order: usize,
    /// ★[`P321_COPY_HEAD`] 三查（两帧合并）：槽序不是 `0..13`／那一刻的 `old_color`
    /// 不等于本帧擦趟基数／那一刻的 `new_color` 不等于本帧画趟新色。
    bad_head_order: usize,
    bad_head_old: usize,
    bad_head_new: usize,
    /// ★帧末 `old_color[slot]` 不等于该槽拷贝头的 `new_color` 的槽次（＝拷贝没兑现）。
    bad_head_copied: usize,
    /// ★帧末 `old_color != color` 的槽次（拷贝律的帧边界口径）。
    bad_copy_law: usize,
    /// 帧边界拷贝律 `本帧末.old_* != 上一帧.live_*` 的槽次，按 `color`/`y`/`status`；
    /// 下标 `0`＝帧 1 末 vs 帧 1 前、`1`＝帧 2 末 vs 帧 1 末。★破了的那些就是"拷贝之后
    /// 运动/命中又把 live 改掉"的槽——不是拷贝律破了，是 live 又动了。
    carry_color: [usize; 2],
    carry_y: [usize; 2],
    carry_status: [usize; 2],
    /// 擦趟/画趟的基数、奇偶、下标、掩码分布，下标同上。
    erase_base: [BTreeMap<u8, usize>; 2],
    erase_parity: [BTreeMap<u8, usize>; 2],
    erase_index: [BTreeMap<u8, usize>; 2],
    erase_masks: [BTreeMap<(u8, u8), usize>; 2],
    draw_base: [BTreeMap<u8, usize>; 2],
    draw_parity: [BTreeMap<u8, usize>; 2],
    draw_index: [BTreeMap<u8, usize>; 2],
    draw_masks: [BTreeMap<(u8, u8), usize>; 2],
    /// ★帧 2 擦趟 vs 帧 1 画趟逐槽：基数／奇偶／掩码对不合的槽次。
    carry_base: usize,
    carry_parity: usize,
    carry_mask: usize,
    /// 每格"帧 2 擦趟里 `Y & 1 == 0` 的槽数"分布。
    erase2_even_slots: BTreeMap<usize, usize>,
    /// 每格"帧 2 擦趟掩码对 == 帧 1 画趟掩码对"的槽数分布。
    mask_same_slots: BTreeMap<usize, usize>,
    /// 擦趟基数全为 `$00` 的格数，下标同上。
    erase_all_zero: [usize; 2],
    /// 每格 live `color`/`status`/`y` 在两帧之间改动的槽数分布（帧 1 末 → 帧 2 末）。
    color_moves: BTreeMap<usize, usize>,
    status_moves: BTreeMap<usize, usize>,
    y_moves: BTreeMap<usize, usize>,
    /// 帧末同时刻破口 `(color, y, status)` 的分布，下标同上。
    gaps: [BTreeMap<(usize, usize, usize), usize>; 2],
}

impl P321Census {
    /// P321 工装：吞下一帧——落笔六项、趟内分布、拷贝头三查、帧末拷贝律。
    fn absorb_frame(&mut self, index: usize, frame: &P320Frame, end: &P321Slots) {
        let events = p320_events(frame);
        let (erase, draw) = p321_split(&events);
        *self.split[index]
            .entry((erase.len(), draw.len()))
            .or_default() += 1;
        let (lo, hi) = self.steps[index];
        let lo = if lo == 0 {
            frame.steps
        } else {
            lo.min(frame.steps)
        };
        self.steps[index] = (lo, hi.max(frame.steps));
        *self.gaps[index].entry(end.gaps()).or_default() += 1;
        if erase.iter().all(|event| event.base == 0) {
            self.erase_all_zero[index] += 1;
        }
        for (pass, strokes) in [(1u8, &erase), (2u8, &draw)] {
            if !strokes.iter().map(|event| event.slot).eq(0u8..14) {
                self.bad_slot_order += 1;
            }
            for event in strokes {
                if usize::from(event.index) != usize::from(event.base) + usize::from(event.parity) {
                    self.bad_index += 1;
                }
                if event.mask_even != event.table[0] || event.mask_odd != event.table[1] {
                    self.bad_table += 1;
                }
                if event.landed != [event.mask_even, event.mask_odd] {
                    self.bad_landed += 1;
                }
                let map_base = if pass == 1 {
                    &mut self.erase_base[index]
                } else {
                    &mut self.draw_base[index]
                };
                *map_base.entry(event.base).or_default() += 1;
                if pass == 1 {
                    if event.base != event.old_color {
                        self.bad_base_erase += 1;
                    }
                    *self.erase_parity[index].entry(event.parity).or_default() += 1;
                    *self.erase_index[index].entry(event.index).or_default() += 1;
                    *self.erase_masks[index]
                        .entry((event.mask_even, event.mask_odd))
                        .or_default() += 1;
                } else {
                    if event.base != event.new_color {
                        self.bad_base_draw += 1;
                    }
                    *self.draw_parity[index].entry(event.parity).or_default() += 1;
                    *self.draw_index[index].entry(event.index).or_default() += 1;
                    *self.draw_masks[index]
                        .entry((event.mask_even, event.mask_odd))
                        .or_default() += 1;
                }
            }
        }
        // ★拷贝头三查 + 帧末拷贝兑现。
        let head = p321_copy_head(frame);
        if !head.iter().map(|sample| sample.slot).eq(0u8..14) {
            self.bad_head_order += 1;
        }
        if head.len() != draw.len() {
            self.bad_head_new += 1;
            return;
        }
        for (sample, stroke) in head.iter().zip(draw.iter()) {
            if usize::from(sample.slot) >= P318_SHRP_SLOTS {
                self.bad_head_order += 1;
                continue;
            }
            let slot = usize::from(sample.slot);
            if sample.old_color != erase[slot].base {
                self.bad_head_old += 1;
            }
            if sample.new_color != stroke.new_color {
                self.bad_head_new += 1;
            }
            if end.old_color[slot] != sample.new_color {
                self.bad_head_copied += 1;
            }
            if end.old_color[slot] != end.color[slot] {
                self.bad_copy_law += 1;
            }
        }
    }

    /// P321 工装：吞下一格（两帧 + 帧边界两条拷贝律 + 帧 2 擦趟 vs 帧 1 画趟）。
    fn absorb(&mut self, run: &P321Run) {
        self.cells += 1;
        self.absorb_frame(0, &run.first, &run.mid);
        self.absorb_frame(1, &run.second, &run.after);
        for (index, (later, earlier)) in [(&run.mid, &run.before), (&run.after, &run.mid)]
            .iter()
            .enumerate()
        {
            let (color, y, status) = later.carry_gaps(earlier);
            self.carry_color[index] += color;
            self.carry_y[index] += y;
            self.carry_status[index] += status;
        }
        let ev1 = p320_events(&run.first);
        let ev2 = p320_events(&run.second);
        let (_, draw1) = p321_split(&ev1);
        let (erase2, _) = p321_split(&ev2);
        if erase2.len() == draw1.len() {
            let mut even = 0usize;
            let mut same = 0usize;
            for (earlier, later) in draw1.iter().zip(erase2.iter()) {
                if earlier.new_color != later.base {
                    self.carry_base += 1;
                }
                if earlier.parity != later.parity {
                    self.carry_parity += 1;
                }
                if (earlier.mask_even, earlier.mask_odd) != (later.mask_even, later.mask_odd) {
                    self.carry_mask += 1;
                } else {
                    same += 1;
                }
                if later.parity == 0 {
                    even += 1;
                }
            }
            *self.erase2_even_slots.entry(even).or_default() += 1;
            *self.mask_same_slots.entry(same).or_default() += 1;
        }
        let mut moved = (0usize, 0usize, 0usize);
        for k in 0..P318_SHRP_SLOTS {
            if run.mid.color[k] != run.after.color[k] {
                moved.0 += 1;
            }
            if run.mid.status[k] != run.after.status[k] {
                moved.1 += 1;
            }
            if run.mid.y[k] != run.after.y[k] {
                moved.2 += 1;
            }
        }
        *self.color_moves.entry(moved.0).or_default() += 1;
        *self.status_moves.entry(moved.1).or_default() += 1;
        *self.y_moves.entry(moved.2).or_default() += 1;
    }
}

/// P321 探针 2：980 格两帧普查——拷贝律、掩码复现、帧间改动，全部照登实数（要 `--ignored`）。
#[test]
#[ignore = "P321 probe: the two-frame copy law and mask carry-over as a census over all 980 cells"]
fn probe_p321_two_frame_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut census = P321Census::default();
    for cell in &cells {
        let run = p321_two_frames(&mut m, &state, &cell.fliers);
        census.absorb(&run);
    }
    println!("── 格数：{}", census.cells);
    println!("   两趟笔数 帧 1={:?}", census.split[0]);
    println!("   两趟笔数 帧 2={:?}", census.split[1]);
    println!(
        "   一帧指令数 帧 1={:?} 帧 2={:?}",
        census.steps[0], census.steps[1]
    );
    println!(
        "   六项破口 index={} table={} landed={} base_erase={} base_draw={} slot_order={}",
        census.bad_index,
        census.bad_table,
        census.bad_landed,
        census.bad_base_erase,
        census.bad_base_draw,
        census.bad_slot_order
    );
    println!(
        "   拷贝头破口 order={} old_vs_erase_base={} new_vs_draw_new={} copied_at_frame_end={} copy_law={}",
        census.bad_head_order,
        census.bad_head_old,
        census.bad_head_new,
        census.bad_head_copied,
        census.bad_copy_law
    );
    println!(
        "   帧边界拷贝律破口 color={:?} y={:?} status={:?}",
        census.carry_color, census.carry_y, census.carry_status
    );
    println!(
        "   帧 2 擦趟 vs 帧 1 画趟 base={} parity={} mask={}｜掩码对相同的槽数分布={:?}",
        census.carry_base, census.carry_parity, census.carry_mask, census.mask_same_slots
    );
    println!(
        "   擦趟基数 帧 1={:?} 帧 2={:?}",
        census.erase_base[0], census.erase_base[1]
    );
    println!(
        "   擦趟奇偶 帧 1={:?} 帧 2={:?}",
        census.erase_parity[0], census.erase_parity[1]
    );
    println!(
        "   擦趟下标 帧 1={:?} 帧 2={:?}",
        census.erase_index[0], census.erase_index[1]
    );
    println!(
        "   画趟奇偶 帧 1={:?} 帧 2={:?}",
        census.draw_parity[0], census.draw_parity[1]
    );
    println!(
        "   擦趟掩码 帧 1={:?} 帧 2={:?}",
        census.erase_masks[0], census.erase_masks[1]
    );
    println!(
        "   画趟基数 帧 1={:?} 帧 2={:?}",
        census.draw_base[0], census.draw_base[1]
    );
    println!(
        "   画趟下标 帧 1={:?} 帧 2={:?}",
        census.draw_index[0], census.draw_index[1]
    );
    println!(
        "   画趟掩码 帧 1={:?} 帧 2={:?}",
        census.draw_masks[0], census.draw_masks[1]
    );
    println!(
        "   擦趟基数全 $00 的格数 帧 1={} 帧 2={}",
        census.erase_all_zero[0], census.erase_all_zero[1]
    );
    println!(
        "   帧 2 擦趟 parity==0 槽数分布={:?}",
        census.erase2_even_slots
    );
    println!(
        "   帧间改动槽数分布 color={:?} status={:?} y={:?}",
        census.color_moves, census.status_moves, census.y_moves
    );
    println!(
        "   帧末同时刻破口 帧 1={:?} 帧 2={:?}",
        census.gaps[0], census.gaps[1]
    );
}

/// P321 证人一：★画循环末尾那段 `$5375`..`$5390` 把**本帧画趟用的那枚颜色**抄进
/// `shrp_old_color`，抄的时点在画趟返回之后、运动段之前——三块板逐槽钉住。
///
/// P320 只看了一个冷启板：擦趟基数全 `$00`、掩码恒 `($FF,$FF)`，于是"擦趟的颜色从哪来"
/// 这一半没有证人。本证人在同一块板上**连跑两帧**（[`p321_two_frames`]：两帧之间不复位、
/// 不重摆精灵、不重抄零页），把 [`P321_COPY_HEAD`] 加进采样点，三块板 42 笔逐槽实测：
/// * 拷贝头 `$5375` 每帧恰好 **14** 次、槽序 `0..13` 各一次；那一刻 `[$85]` 就是槽号，
///   `shrp_old_color[slot]` **还是上一帧的值**（帧 1 ＝ rig 摆下的 `$00`），
///   `shrp_color[slot]` 恰是本帧画趟那一笔的下标基数；
/// * ★帧末 `shrp_old_color[slot]` 等于该槽拷贝头那一刻的 `shrp_color`——★三块板 28 笔无一破口；
/// * ★帧末 `old_color == color` 逐槽成立（`cells[490]` 的 `mid`：`[08,08,04×12]`＝这一帧
///   命中尾改过色之后再抄，改色在拷贝之前）；同时刻 `status` 也一样，只有 `y` 被运动段挪走
///   （`mid` 差 10~11 槽、`after` 差 11~13 槽）⇒ **old 抄的是画趟当时的 live，不是帧末的 live**；
/// * `after.old_y` 逐槽等于 `mid.y`、`after.old_status` 逐槽等于 `mid.status`；
///   ★`status` 全程只有一个例外：`cells[490]` 槽 `13` 在帧 1 的拷贝**之后**退役（`3`→`0`），
///   那一格帧末 `status != old_status`——980 格普查里它就是 `gaps` 那枚 `status=1` 的分量；
/// * 两帧各 28 笔落笔（擦 14／画 14）；帧 2 的指令数比帧 1 少（`cells[0]` 11,764→11,610、
///   `cells[490]` 13,565→11,766，★命中那一截没有再跑）。
#[test]
fn the_copy_at_5375_moves_this_frames_color_into_shrp_old_by_the_frame_end() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let flat_color: [u8; P318_SHRP_SLOTS] = [8u8; P318_SHRP_SLOTS];
    let hit_color: [u8; P318_SHRP_SLOTS] = [8, 8, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
    let flat_y: [u8; P318_SHRP_SLOTS] = [16, 23, 18, 24, 23, 25, 17, 22, 16, 18, 22, 19, 24, 22];
    let flat_y_next: [u8; P318_SHRP_SLOTS] =
        [15, 24, 18, 25, 25, 26, 15, 23, 14, 17, 24, 18, 26, 23];
    let hit_y: [u8; P318_SHRP_SLOTS] = [16, 23, 17, 22, 20, 22, 15, 21, 22, 17, 20, 16, 15, 19];
    let hit_y_next: [u8; P318_SHRP_SLOTS] =
        [15, 24, 17, 22, 21, 23, 14, 23, 23, 16, 21, 15, 14, 19];
    let flat_status: [u8; P318_SHRP_SLOTS] = [3, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 2, 1];
    let hit_status: [u8; P318_SHRP_SLOTS] = [3, 2, 4, 3, 1, 5, 3, 1, 5, 3, 2, 6, 4, 0];
    let flat_old_status: [u8; P318_SHRP_SLOTS] = [3, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 2, 1];
    let hit_old_status: [u8; P318_SHRP_SLOTS] = [3, 2, 4, 3, 1, 5, 3, 1, 5, 3, 2, 6, 4, 2];
    for (
        label,
        cell_index,
        first_steps,
        second_steps,
        want_color,
        want_y,
        want_y_next,
        want_status,
        want_mid_old_status,
    ) in [
        (
            "cells[0]",
            0usize,
            11764u32,
            11610u32,
            &flat_color,
            &flat_y,
            &flat_y_next,
            &flat_status,
            &flat_old_status,
        ),
        (
            "cells[1]",
            1,
            11764,
            11675,
            &flat_color,
            &flat_y,
            &flat_y_next,
            &flat_status,
            &flat_old_status,
        ),
        (
            "cells[490]",
            490,
            13565,
            11766,
            &hit_color,
            &hit_y,
            &hit_y_next,
            &hit_status,
            &hit_old_status,
        ),
    ] {
        let run = p321_two_frames(&mut m, &state, &cells[cell_index].fliers);
        assert_eq!(
            (run.first.steps, run.second.steps),
            (first_steps, second_steps),
            "{label}：两帧的指令数"
        );
        assert_eq!(
            run.before.old_color, [0u8; P318_SHRP_SLOTS],
            "{label}：rig 摆下的 `shrp_old_color` 全 $00——P320 那句恒 $FF 的历史值"
        );
        assert_eq!(
            run.before.gaps(),
            (14, 14, 14),
            "{label}：冷启板三条数组逐槽都不相等（old 从没抄过）"
        );
        assert_eq!(
            run.mid.old_color, *want_color,
            "★{label}：帧 1 之后 `shrp_old_color` ＝这一帧画趟用的颜色"
        );
        assert_eq!(
            run.after.old_color, run.mid.old_color,
            "★{label}：帧 2 之后 `shrp_old_color` 仍是同一枚——颜色两帧没动"
        );
        assert_eq!(
            run.mid.status, *want_status,
            "{label}：帧 1 之后的 `shrp_status`"
        );
        assert_eq!(
            run.after.old_status, run.mid.status,
            "★{label}：帧 2 之后 `shrp_old_status` 逐槽等于帧 1 末的 `shrp_status`"
        );
        assert_eq!(
            run.after.old_y, run.mid.y,
            "★{label}：帧 2 之后 `shrp_old_y` 逐槽等于帧 1 末的 `shrp_y`"
        );
        assert_eq!(run.mid.y, *want_y, "{label}：帧 1 末的 `shrp_y`");
        assert_eq!(run.after.y, *want_y_next, "{label}：帧 2 末的 `shrp_y`");
        assert_ne!(
            run.after.y, run.after.old_y,
            "★{label}：帧末 `y != old_y`——拷贝之后运动段又挪了 `y`"
        );
        assert_eq!(
            (run.mid.gaps().0, run.after.gaps().0),
            (0, 0),
            "★{label}：帧末 `old_color == color` 逐槽成立（两帧）"
        );
        assert_eq!(
            run.mid.old_status, *want_mid_old_status,
            "★{label}：帧 1 末的 `shrp_old_status` 就是拷贝下来的那一枚；`cells[490]` 槽 13              在这里露出全程唯一一处帧末 `status != old_status`——它在拷贝**之后**退役（3→0）"
        );
        assert_eq!(
            run.after.gaps().2,
            0,
            "★{label}：帧 2 末 `old_status == status` 逐槽成立（上一帧的退役已被抄平）"
        );
        for (tag, frame) in [("帧 1", &run.first), ("帧 2", &run.second)] {
            let head = p321_copy_head(frame);
            let events = p320_events(frame);
            let (erase, draw) = p321_split(&events);
            assert_eq!(
                (head.len(), erase.len(), draw.len()),
                (14, 14, 14),
                "★{label}：{tag}拷贝头 14 次、两趟各 14 笔"
            );
            assert!(
                head.iter().map(|sample| sample.slot).eq(0u8..14),
                "★{label}：{tag}拷贝头的槽序不是 0..13"
            );
            for slot in 0..P318_SHRP_SLOTS {
                assert_eq!(
                    head[slot].old_color, erase[slot].base,
                    "★{label}：{tag}槽 {slot} 拷贝头上的 old_color 应就是本帧擦趟的基数"
                );
                assert_eq!(
                    head[slot].new_color, draw[slot].new_color,
                    "★{label}：{tag}槽 {slot} 拷贝头上的 color 应就是本帧画趟的基数"
                );
            }
        }
    }
}

/// P321 证人二：★下一帧擦趟的那对掩码**逐槽等于**上一帧画趟的那对——基数、奇偶、
/// 表下标、两枚掩码四项全等；而帧 1 的擦趟仍是 P320 那副 `$00 → ($FF,$FF)` 的样子。
///
/// P320 只跑了一帧，看到"擦趟基数全 `$00`、`Y & 1` 恒 `1`、掩码恒 `($FF,$FF)`"，
/// 但没说这是**律**还是**这一帧的历史值**。本证人连跑两帧，三块板 42 笔逐槽实测：
/// * 帧 1 擦趟：基数 `$00`、下标 `1`、掩码 `($FF,$FF)` ×42 笔——P320 的口径一位不动；
/// * ★帧 2 擦趟：基数变成 `$04`/`$08`（＝帧 1 画趟那笔的 `shrp_color`）、下标挪到 `4/5/8/9`、
///   掩码是表里那四对之一，★逐槽等于帧 1 画趟的对应笔（42/42 全等，无一枚例外）；
/// * ★`Y & 1` 也跟着复现：帧 1 擦趟 42 笔全为 `1`，帧 2 擦趟在 `cells[0]`/`cells[1]` 的
///   槽 `8`/`11`、`cells[490]` 的槽 `5`/`8`/`9`/`12`/`13` 上是 `0` ⇒ 掩码对**换序**
///   （`(AA,D5)`↔`(D5,AA)`、`(2A,55)`↔`(55,2A)`）——★P320 那句"擦趟 parity 恒 1"就此
///   限定为第一帧专有（擦趟的 `Y` 来自 `shrp_old_xhi`，抄的是上一帧画趟当时的 `shrp_xhi`）；
/// * ★帧 2 画趟的奇偶又不等于帧 2 擦趟：`cells[0]` 的槽 `5` 在帧 2 画趟翻成 `0`——
///   画趟读的是**运动之后**的 `shrp_xhi`，擦趟读的是拷贝下来的那枚。
#[test]
fn the_next_frames_erase_pass_replays_the_previous_frames_draw_pairs_exactly() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let flat_parity: [u8; P318_SHRP_SLOTS] = [1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1];
    let flat_parity_draw2: [u8; P318_SHRP_SLOTS] = [1, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1];
    let hit_parity: [u8; P318_SHRP_SLOTS] = [1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 0, 0];
    let hit_parity_draw2: [u8; P318_SHRP_SLOTS] = [1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 1, 1, 0, 0];
    for (label, cell_index, want_carry_parity, want_draw2_parity) in [
        ("cells[0]", 0usize, &flat_parity, &flat_parity_draw2),
        ("cells[1]", 1, &flat_parity, &flat_parity_draw2),
        ("cells[490]", 490, &hit_parity, &hit_parity_draw2),
    ] {
        let run = p321_two_frames(&mut m, &state, &cells[cell_index].fliers);
        let ev1 = p320_events(&run.first);
        let ev2 = p320_events(&run.second);
        let (erase1, draw1) = p321_split(&ev1);
        let (erase2, draw2) = p321_split(&ev2);
        for slot in 0..P318_SHRP_SLOTS {
            assert_eq!(
                (erase1[slot].base, erase1[slot].index, erase1[slot].parity),
                (0, 1, 1),
                "★{label}：帧 1 擦趟槽 {slot} 仍是 P320 那副基数 $00、下标 1、奇偶 1",
            );
            assert_eq!(
                (erase1[slot].mask_even, erase1[slot].mask_odd),
                (0xFF, 0xFF),
                "★{label}：帧 1 擦趟槽 {slot} 的掩码恒 ($FF,$FF)"
            );
            assert_eq!(
                erase2[slot].base, draw1[slot].new_color,
                "★{label}：帧 2 擦趟槽 {slot} 的基数应就是帧 1 画趟画下去的那枚颜色"
            );
            assert_eq!(
                erase2[slot].base, run.mid.old_color[slot],
                "★{label}：帧 2 擦趟槽 {slot} 的基数应就是 `shrp_old_color` 里抄好的那枚"
            );
            assert_eq!(
                (erase2[slot].parity, erase2[slot].index),
                (want_carry_parity[slot], draw1[slot].index),
                "★{label}：帧 2 擦趟槽 {slot} 的奇偶与表下标应逐槽复现帧 1 画趟"
            );
            assert_eq!(
                (
                    erase2[slot].mask_even,
                    erase2[slot].mask_odd,
                    erase2[slot].landed
                ),
                (
                    draw1[slot].mask_even,
                    draw1[slot].mask_odd,
                    draw1[slot].landed
                ),
                "★{label}：帧 2 擦趟槽 {slot} 的掩码对与零页落点应逐枚等于帧 1 画趟"
            );
            assert_ne!(
                (erase2[slot].mask_even, erase2[slot].mask_odd),
                (0xFF, 0xFF),
                "★{label}：帧 2 擦趟槽 {slot} 不该再是 ($FF,$FF)"
            );
            assert_eq!(
                draw2[slot].parity, want_draw2_parity[slot],
                "★{label}：帧 2 画趟槽 {slot} 的奇偶由运动后的 shrp_xhi 决定"
            );
        }
    }
}

/// P321 证人三：★上面那两条在 980 格上**全部**成立，并且把"擦趟复现上一帧画趟"
/// 钉成四个分布的逐枚相等。
///
/// 980 格每格连跑两帧（[`P321Census`]，★一格都不例外）：
/// * 两帧的两趟笔数分布都只有 `(14, 14)`；一帧指令数帧 1 `11,760..13,864`、帧 2
///   `11,227..14,348`；
/// * ★落笔六项破口在 54,880 笔上全为 **0**（下标算式／掩码不合表／落笔不合掩码／
///   擦趟基数不合 `shrp_old_color`／画趟基数不合 `shrp_color`／槽序不是 `0..13`）；
/// * ★拷贝头三查与拷贝律破口全为 **0**：`$5375` 每帧 14 次槽序 `0..13`、那一刻的
///   `old_color` ＝本帧擦趟基数、`color` ＝本帧画趟基数、帧末 `old_color` ＝那一刻的 `color`、
///   帧末 `old_color == color`（27,440 槽次）；
/// * ★帧 2 擦趟与帧 1 画趟逐槽比：基数破口 **0**、奇偶破口 **0**、掩码对破口 **0**，
///   "14 槽全等"的格数＝**980**；四个分布逐枚相等——基数 `{4:2772, 8:10948}`、
///   奇偶 `{0:2876, 1:10844}`、下标 `{4:1378, 5:1394, 8:1498, 9:9450}`、
///   掩码 `{(2A,55):1394, (55,2A):1378, (AA,D5):9450, (D5,AA):1498}`；
/// * ★对比帧 1 擦趟：基数全 `$00`（13,720 笔）、奇偶全 `1`、下标全 `1`、掩码全 `($FF,$FF)`，
///   擦趟基数全 `$00` 的格数帧 1＝**980**、帧 2＝**0**；帧 2 擦趟里奇偶为 `0` 的槽数在
///   980 格上是 `2`(749 格)/`4`(50)/`5`(51)/`6`(34)/`7`(49)/`8`(47)——★P320 的"恒 1／恒 $FF"
///   只属于第一帧；
/// * ★帧间的 live 改动照登（别把拷贝律念成"帧间不变"）：live `color` 改动 0 槽 864 格／
///   13 槽 116 格，`status` 0 槽 864 格／11 槽 116 格，`y` 在 10..13 槽之间动；
///   帧边界上 `old != 上一帧 live` 的槽次 color `[2772, 1508]`／`y` `[2360, 1404]`／
///   `status` `[2541, 1160]` ⇒ 帧 2 的画趟基数与帧 1 不同（`{4:4280, 8:9440}`）。
#[test]
fn both_frames_and_the_copy_law_hold_on_all_nine_hundred_eighty_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut census = P321Census::default();
    for cell in &cells {
        let run = p321_two_frames(&mut m, &state, &cell.fliers);
        census.absorb(&run);
    }
    assert_eq!(census.cells, 980, "P315 的板 (3,3) 有 980 格");
    let want_split: BTreeMap<(usize, usize), usize> =
        [((14usize, 14usize), 980usize)].into_iter().collect();
    assert_eq!(
        (census.split[0].clone(), census.split[1].clone()),
        (want_split.clone(), want_split),
        "★两帧的两趟笔数全是 (擦 14, 画 14)"
    );
    assert_eq!(
        census.steps[0],
        (11760, 13864),
        "★帧 1 一帧指令数的最小/最大"
    );
    assert_eq!(
        census.steps[1],
        (11227, 14348),
        "★帧 2 一帧指令数的最小/最大"
    );
    assert_eq!(
        (
            census.bad_index,
            census.bad_table,
            census.bad_landed,
            census.bad_base_erase,
            census.bad_base_draw,
            census.bad_slot_order
        ),
        (0, 0, 0, 0, 0, 0),
        "★54,880 笔落笔的六项破口全为 0"
    );
    assert_eq!(
        (
            census.bad_head_order,
            census.bad_head_old,
            census.bad_head_new,
            census.bad_head_copied,
            census.bad_copy_law
        ),
        (0, 0, 0, 0, 0),
        "★拷贝头三查 + 帧末拷贝兑现 + `old_color == color` 的破口全为 0"
    );
    assert_eq!(
        (census.carry_base, census.carry_parity, census.carry_mask),
        (0, 0, 0),
        "★帧 2 擦趟逐槽复现帧 1 画趟：基数/奇偶/掩码对无一破口"
    );
    let want_same: BTreeMap<usize, usize> = [(14usize, 980usize)].into_iter().collect();
    assert_eq!(
        census.mask_same_slots, want_same,
        "★980 格每格 14 槽的掩码对全部复现"
    );
    let want_erase_base1: BTreeMap<u8, usize> = [(0u8, 13720usize)].into_iter().collect();
    let want_draw_base1: BTreeMap<u8, usize> =
        [(4u8, 2772usize), (8u8, 10948)].into_iter().collect();
    assert_eq!(
        census.erase_base[0], want_erase_base1,
        "★帧 1 擦趟基数 13,720 笔全 $00"
    );
    assert_eq!(
        (census.erase_base[1].clone(), census.draw_base[0].clone()),
        (want_draw_base1.clone(), want_draw_base1),
        "★帧 2 擦趟的基数分布逐枚等于帧 1 画趟"
    );
    assert_eq!(
        (
            census.erase_parity[1].clone(),
            census.draw_parity[0].clone()
        ),
        (
            [(0u8, 2876usize), (1u8, 10844)]
                .into_iter()
                .collect::<BTreeMap<u8, usize>>(),
            [(0u8, 2876usize), (1u8, 10844)]
                .into_iter()
                .collect::<BTreeMap<u8, usize>>()
        ),
        "★帧 2 擦趟的奇偶分布逐枚等于帧 1 画趟；帧 1 擦趟却是全 1"
    );
    assert_eq!(
        (census.erase_index[1].clone(), census.draw_index[0].clone()),
        (
            [(4u8, 1378usize), (5u8, 1394), (8u8, 1498), (9u8, 9450)]
                .into_iter()
                .collect::<BTreeMap<u8, usize>>(),
            [(4u8, 1378usize), (5u8, 1394), (8u8, 1498), (9u8, 9450)]
                .into_iter()
                .collect::<BTreeMap<u8, usize>>()
        ),
        "★帧 2 擦趟的表下标分布逐枚等于帧 1 画趟"
    );
    let want_pairs: BTreeMap<(u8, u8), usize> = [
        ((0x2Au8, 0x55u8), 1394usize),
        ((0x55u8, 0x2Au8), 1378),
        ((0xAAu8, 0xD5u8), 9450),
        ((0xD5u8, 0xAAu8), 1498),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        (census.erase_masks[1].clone(), census.draw_masks[0].clone()),
        (want_pairs.clone(), want_pairs),
        "★帧 2 擦趟的掩码对分布逐枚等于帧 1 画趟"
    );
    let want_erase1: BTreeMap<(u8, u8), usize> =
        [((0xFFu8, 0xFFu8), 13720usize)].into_iter().collect();
    let want_parity1: BTreeMap<u8, usize> = [(1u8, 13720usize)].into_iter().collect();
    let want_index1: BTreeMap<u8, usize> = [(1u8, 13720usize)].into_iter().collect();
    assert_eq!(
        (
            census.erase_masks[0].clone(),
            census.erase_parity[0].clone(),
            census.erase_index[0].clone()
        ),
        (want_erase1, want_parity1, want_index1),
        "★帧 1 擦趟 13,720 笔仍是 P320 那副奇偶恒 1、下标恒 1、掩码恒 ($FF,$FF)"
    );
    assert_eq!(
        census.erase_all_zero,
        [980, 0],
        "★擦趟基数全 $00 的格数：帧 1 全部、帧 2 一格也没有"
    );
    let want_even: BTreeMap<usize, usize> = [
        (2usize, 749usize),
        (4, 50),
        (5, 51),
        (6, 34),
        (7, 49),
        (8, 47),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        census.erase2_even_slots, want_even,
        "★帧 2 擦趟里奇偶为 0 的槽数分布（掩码换序的槽数）"
    );
    let want_color_moves: BTreeMap<usize, usize> =
        [(0usize, 864usize), (13, 116)].into_iter().collect();
    let want_status_moves: BTreeMap<usize, usize> =
        [(0usize, 864usize), (11, 116)].into_iter().collect();
    let want_y_moves: BTreeMap<usize, usize> = [(10usize, 12usize), (11, 268), (12, 5), (13, 695)]
        .into_iter()
        .collect();
    assert_eq!(
        (
            census.color_moves.clone(),
            census.status_moves.clone(),
            census.y_moves.clone()
        ),
        (want_color_moves, want_status_moves, want_y_moves),
        "★帧 2 的 live color/status/y 相对帧 1 末的改动槽数分布：116 格被命中尾改了色"
    );
    let want_draw_base2: BTreeMap<u8, usize> =
        [(4u8, 4280usize), (8u8, 9440)].into_iter().collect();
    assert_eq!(
        census.draw_base[1], want_draw_base2,
        "★帧 2 画趟的基数与帧 1 不同——改色之后的新颜色"
    );
    let want_gaps1: BTreeMap<(usize, usize, usize), usize> =
        [((0usize, 10usize, 1usize), 231usize), ((0, 11, 0), 749)]
            .into_iter()
            .collect();
    let want_gaps2: BTreeMap<(usize, usize, usize), usize> = [
        ((0usize, 7usize, 1usize), 116usize),
        ((0, 11, 0), 231),
        ((0, 13, 0), 633),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        (census.gaps[0].clone(), census.gaps[1].clone()),
        (want_gaps1, want_gaps2),
        "★帧末同时刻破口：color 分量恒 0，只有 y（与偶发的一枚 status）在拷贝后被运动/退役改掉"
    );
    assert_eq!(
        (census.carry_color, census.carry_y, census.carry_status),
        ([2772, 1508], [2360, 1404], [2541, 1160]),
        "★帧边界上 `old != 上一帧 live` 的槽次——拷贝律之外，帧间 live 本身也会改"
    );
}

// ── P322：弹片数组族的字面写入者穷尽 + 一帧内 live/old 的逐笔归因 ──

/// P322 工装：弹片数组族在页上的起点。listing 的 `.byte` 行把 `$5850`..`$58F7` 排成
/// **十二条 14 槽数组**（live 七条＋old 五条），P318/P321 盯的 `color`/`old_color` 只是其中两格。
/// ★`$5842`..`$584F` 是碎片位图数据、不在族内；`$58F8` 起是 `check_sabotage` 的代码。
const P322_FAMILY_BASE: u16 = 0x5850;

/// P322 工装：族内数组条数。
const P322_FAMILY_ARRAYS: usize = 12;

/// P322 工装：listing 里那十二条数组的名字，顺序＝地址升序。
const P322_ARRAY_NAMES: [&str; P322_FAMILY_ARRAYS] = [
    "shrp_xlo_x8",
    "shrp_xhi",
    "shrp_xvel",
    "shrp_y",
    "shrp_yvel",
    "shrp_status",
    "shrp_color",
    "shrp_old_xlo_x8",
    "shrp_old_xhi",
    "shrp_old_y",
    "shrp_old_status",
    "shrp_old_color",
];

/// P322 工装：会**改内存**的助记符族——存储族加读-改-写族。
/// ★`ADC abs,X`（如 `$53DA 7D 7A 58 ADC $587A,X`）在 6502 上是 RMW，
/// 它自己就把和数写回了 `shrp_y`，紧跟的 `$53DD STA $587A,X` 只是把同一个值再存一遍。
const P322_WRITE_FAMILY: [&str; 20] = [
    "STA", "STX", "STY", "SXA", "SHA", "SHX", "SHY", "ASL", "LSR", "ROL", "ROR", "DEC", "INC",
    "ADC", "SBC", "AND", "ORA", "EOR", "DCP", "ISC",
];

/// P322 工装：从一条助记符/操作数里取出**绝对地址**。
/// 认 `$5896`、`$5896,X`、`$5896,Y` 三种；`($12),Y`、`($34,X)`、`#..`、零页一律返回 `None`
/// （本探针只穷尽**字面**绝对寻址，间接寻址不在射程——探针自己把这条口径说清楚）。
fn p322_operand_addr(operand: &str) -> Option<u16> {
    let head = operand.split(',').next()?;
    let hex = head.trim().strip_prefix('$')?;
    if hex.len() != 4 {
        return None;
    }
    u16::from_str_radix(hex, 16).ok()
}

/// P322 工装：族内下标——`addr` 落在第几条数组的第几槽。
fn p322_slot_of(addr: u16) -> Option<(usize, usize)> {
    let offset = addr.checked_sub(P322_FAMILY_BASE)?;
    if usize::from(offset) >= P322_FAMILY_ARRAYS * P318_SHRP_SLOTS {
        return None;
    }
    Some((
        usize::from(offset) / P318_SHRP_SLOTS,
        usize::from(offset) % P318_SHRP_SLOTS,
    ))
}

/// P322 探针 1：listing 全文扫描——谁在写这十二条数组（要 `--ignored` 才跑）。
#[test]
#[ignore = "P322 probe: exhaustive literal writers of the twelve shrapnel arrays in DISASSEMBLY.md"]
fn probe_p322_listing_writers() {
    let l = listing();
    let mut rows: Vec<(u16, crate::domain_state_family_naming_tests::Line)> = l
        .rows
        .iter()
        .filter_map(|(addr, line)| {
            let addr = *addr;
            (!line.data).then(|| (addr, line.clone()))
        })
        .filter(|(_, line)| {
            line.operand.contains('$')
                && p322_slot_of(p322_operand_addr(&line.operand).unwrap_or(0xFFFF)).is_some()
        })
        .collect();
    rows.sort_by_key(|(addr, _)| *addr);
    println!(
        "── 族范围 ${P322_FAMILY_BASE:04X}..${:04X}",
        P322_FAMILY_BASE + (P322_FAMILY_ARRAYS * P318_SHRP_SLOTS) as u16 - 1
    );
    let mut hist: BTreeMap<&str, usize> = BTreeMap::new();
    for (addr, line) in &rows {
        *hist.entry(line.mnemonic.as_str()).or_default() += 1;
        let (array, slot) = p322_slot_of(p322_operand_addr(&line.operand).unwrap()).unwrap();
        let write = P322_WRITE_FAMILY.contains(&line.mnemonic.as_str());
        println!(
            "  {:>4} ${addr:04X}  {:<6} {:<14} {:<26} {}",
            if write { "WRITE" } else { "read" },
            line.mnemonic,
            line.operand,
            format!("[{} 槽 {slot}]", P322_ARRAY_NAMES[array]),
            line.note,
        );
    }
    println!("── 助记符分布：{hist:?}");
    println!("── 写入者（按数组分列）");
    for (array, array_name) in P322_ARRAY_NAMES.iter().enumerate() {
        let mut pcs: Vec<String> = Vec::new();
        for (addr, line) in &rows {
            if !P322_WRITE_FAMILY.contains(&line.mnemonic.as_str()) {
                continue;
            }
            let (mine, _) = p322_slot_of(p322_operand_addr(&line.operand).unwrap()).unwrap();
            if mine == array {
                pcs.push(format!("${addr:04X} {}", line.mnemonic));
            }
        }
        println!("   {:<18} {array_name}", pcs.join(" "));
    }
    println!("── 关键 pc 的标签");
    for pc in [
        0x51A0u16, 0x51CE, 0x5226, 0x5257, 0x5378, 0x53A1, 0x53AD, 0x53DA, 0x53DD, 0x53F6, 0x5D21,
        0x5D24, 0x5D35, 0x5D3B, 0x5D3E, 0x51F8,
    ] {
        println!(
            "   ${pc:04X} labels={:?} line={:?}",
            l.labels.get(&pc).cloned().unwrap_or_default(),
            l.rows
                .get(&pc)
                .map(|line| format!("{} {}", line.mnemonic, line.operand)),
        );
    }
    println!("── mentions of $58A4 / $58EA");
    for pc in [0x58A4u16, 0x58EA] {
        // ★`mentions` 的 Vec 是顺着 `HashMap` 拼出来的，打印前按地址排一次才可比。
        let mut ms = l.mentions.get(&pc).cloned().unwrap_or_default();
        ms.sort_by_key(|(addr, _)| *addr);
        println!(
            "   ${pc:04X}: {}",
            ms.iter()
                .map(|(addr, line)| format!("${addr:04X} {}", line.mnemonic))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}

/// P322 工装：例程索引里与本批有关的六条例程范围（`listing_text()` 的表行，`(start, end, name)`）。
const P322_ROUTINES: [(u16, u16, &str); 6] = [
    (0x4D36, 0x4D4A, "explode_para"),
    (0x510E, 0x526C, "add_shrapnel"),
    (0x52EE, 0x5420, "update_shrapnel"),
    (0x5420, 0x5491, "draw_shrap_frag"),
    (0x5491, 0x5552, "test_shrp_hit_para"),
    (0x5CEC, 0x5DE9, "init_game"),
];

/// P322 工装：把 `pc` 归到 [`P322_ROUTINES`] 的哪一条例程里（**范围端点取自 listing 自己的表**）。
fn p322_routine_of(pc: u16) -> Option<&'static str> {
    P322_ROUTINES
        .iter()
        .find(|(start, end, _)| *start <= pc && pc < *end)
        .map(|(_, _, name)| *name)
}

/// P322 工装：`listing_text()` 里例程索引表的行——
/// `| \`$510E\` | \`$526C\` | shrapnel | \`add_shrapnel\` | JS | … |`，
/// 六列＝地址／结束／域／例程／实现／作用，★例程名在**第四列**（第三列是域）。
/// 返回 `(start, end, name)`；证人一用它核对 [`P322_ROUTINES`] 抄的是 listing 的原表。
fn p322_index_rows() -> Vec<(u16, u16, String)> {
    let mut out: Vec<(u16, u16, String)> = Vec::new();
    for line in listing_text().lines() {
        if !line.starts_with("| `$") {
            continue;
        }
        let cells: Vec<&str> = line
            .split('|')
            .map(|cell| cell.trim().trim_matches('`').trim())
            .collect();
        if cells.len() < 5 {
            continue;
        }
        let parse =
            |cell: &str| -> Option<u16> { u16::from_str_radix(cell.strip_prefix('$')?, 16).ok() };
        let (Some(start), Some(end)) = (parse(cells[1]), parse(cells[2])) else {
            continue;
        };
        if cells[4].is_empty() || cells[4].contains(' ') {
            continue;
        }
        out.push((start, end, cells[4].to_string()));
    }
    out
}

/// P322 工装：一次合帧里要采样的二十一个点＝[`P321_WATCH`] 十一点 ＋ 十条写入者
/// （三条 live 数组 `color`/`y`/`status` 的全部游戏内写入者，再加 `shrp_xhi` 的四条）。
const P322_WATCH: [u16; 21] = [
    0x530A, 0x5310, 0x536A, 0x5370, 0x5420, 0x5426, 0x5429, 0x542C, 0x5431, 0x5433, 0x5375, 0x51CE,
    0x51F8, 0x5226, 0x5257, 0x51A0, 0x53DA, 0x53DD, 0x53F6, 0x53A1, 0x53AD,
];

/// P322 工装：一条写入者指令的**写值算式**——`STA` 写 `A`，`INC`/`DEC` 写原值 ±1，
/// `ADC abs,X` 是读-改-写，写 `原值 + A + C`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum P322Kind {
    Store,
    Inc,
    Dec,
    Adc,
}

impl P322Kind {
    /// 这一刻**将要**写回 target 的值。
    fn value(self, before: u8, a: u8, carry: bool) -> u8 {
        match self {
            P322Kind::Store => a,
            P322Kind::Inc => before.wrapping_add(1),
            P322Kind::Dec => before.wrapping_sub(1),
            P322Kind::Adc => before.wrapping_add(a).wrapping_add(u8::from(carry)),
        }
    }
}

/// P322 工装：`pc → (族内数组下标, 写值算式)`。★表里没有的 pc＝不是写入者。
fn p322_writer(pc: u16) -> Option<(usize, P322Kind)> {
    Some(match pc {
        0x51A0 => (5, P322Kind::Store), // shrp_status ← A
        0x51CE => (1, P322Kind::Store), // shrp_xhi ← A
        0x51F8 => (1, P322Kind::Inc),   // shrp_xhi + 1
        0x5226 => (3, P322Kind::Store), // shrp_y ← A
        0x5257 => (6, P322Kind::Store), // shrp_color ← A
        0x53A1 => (1, P322Kind::Dec),   // shrp_xhi − 1
        0x53AD => (1, P322Kind::Inc),   // shrp_xhi + 1
        0x53DA => (3, P322Kind::Adc),   // shrp_y ← shrp_y + A + C
        0x53DD => (3, P322Kind::Store), // shrp_y ← A
        0x53F6 => (5, P322Kind::Store), // shrp_status ← A
        _ => return None,
    })
}

/// P322 工装：写入者指令**将要执行**那一刻的实录。
struct P322Write {
    step: u32,
    pc: u16,
    /// `X`＝这一笔写的槽号（★`add_shrapnel` 那几枚的槽号是它自己的循环变元，
    /// 不等于槽游标 `[$85]`；`update_shrapnel` 那几枚才两者相同）。
    slot: u8,
    /// 写之前 target 上的值。
    before: u8,
    /// 这一刻的槽游标 `[$85]`——★`add_shrapnel` 那几枚写的槽号是它自己的循环变元 `X`，
    /// 与游标不是一回事。
    cursor: u8,
    /// 按 [`P322Kind`] 算出的写值。
    written: u8,
    /// ★内存窥视（逐条指令比对页上那 168 字节）实录的实际写值；`None`＝这一笔没落地。
    snooped: Option<u8>,
}

/// P322 工装：一帧里的两类实录——`samples` 沿用 [`P320Sample`] 的十一点（[`p320_events`] 照吃），
/// `writes` 是十条写入者的写值实录。
struct P322Frame {
    steps: u32,
    samples: Vec<P320Sample>,
    writes: Vec<P322Write>,
    /// ★逐条指令窥视族范围记到的**全部**落地写：`(step, pc, 族内偏移, 写值)`。
    snoops: Vec<(u32, u16, usize, u8)>,
    /// 这一帧有没有开逐条指令窥视（★九百八十格的普查不开——每步多读 168 字节太贵）。
    snoop: bool,
}

impl P322Frame {
    /// 某条被盯 pc 的全部采样（升序）。
    fn at(&self, pc: u16) -> Vec<&P320Sample> {
        self.samples
            .iter()
            .filter(|sample| sample.pc == pc)
            .collect()
    }

    /// 某条写入者的全部实录（升序）。
    fn writes_at(&self, pc: u16) -> Vec<&P322Write> {
        self.writes.iter().filter(|write| write.pc == pc).collect()
    }
}

/// P322 工装：★在**当前板**上再走一帧，二十一点采样 ＋ 十条写入者写值 ＋ 逐条指令窥视族范围。
/// 拆熔开关由调用方负责（[`p322_two_frames`]）。
fn p322_frame_now(m: &mut SemanticMachine, snoop: bool) -> P322Frame {
    arm_call(m, P319_UPDATES_ENTRY);
    let family_bytes = P322_FAMILY_ARRAYS * P318_SHRP_SLOTS;
    let mut last: Vec<u8> = (0..family_bytes)
        .map(|offset| m.peek(P322_FAMILY_BASE + offset as u16))
        .collect();
    let mut samples: Vec<P320Sample> = Vec::new();
    let mut writes: Vec<P322Write> = Vec::new();
    let mut snoops: Vec<(u32, u16, usize, u8)> = Vec::new();
    let mut reached = false;
    let mut steps = 0u32;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P322_WATCH.contains(&pc) {
            let slot = m.peek(0x0085);
            samples.push(P320Sample {
                step: step_index,
                pc,
                a: m.cpu.a,
                x: m.cpu.x,
                y: m.cpu.y,
                base: m.peek(0x008F),
                slot,
                old_color: m.peek(P318_SHRP_OLD_COLOR + u16::from(slot)),
                new_color: m.peek(P321_SHRP_COLOR + u16::from(slot)),
                pair: [m.peek(0x008D), m.peek(0x008E)],
            });
        }
        if let Some((array, kind)) = p322_writer(pc) {
            let slot = m.cpu.x;
            let offset = array * P318_SHRP_SLOTS + usize::from(slot);
            let before = m.peek(P322_FAMILY_BASE + offset as u16);
            writes.push(P322Write {
                step: step_index,
                pc,
                slot,
                before,
                cursor: m.peek(0x0085),
                written: kind.value(before, m.cpu.a, m.cpu.c),
                snooped: None,
            });
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P322 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
        if snoop {
            for (offset, prev) in last.iter_mut().enumerate() {
                let now = m.peek(P322_FAMILY_BASE + offset as u16);
                if now != *prev {
                    snoops.push((step_index, pc, offset, now));
                    *prev = now;
                }
            }
        }
    }
    assert!(reached, "P322：从 $427A 走 1,200,000 条指令也没回到返回桩");
    // ★把窥视结果贴回写入者实录：同一 step、同一 target 的那一笔。
    for write in &mut writes {
        write.snooped = snoops
            .iter()
            .find(|(step, _, offset, _)| {
                *step == write.step
                    && *offset
                        == p322_writer(write.pc).expect("写入者必有数组").0 * P318_SHRP_SLOTS
                            + usize::from(write.slot)
            })
            .map(|(_, _, _, value)| *value);
    }
    P322Frame {
        steps,
        samples,
        writes,
        snoops,
        snoop,
    }
}

/// P322 工装：一次连跑两帧的实录（帧边界快照沿用 [`P321Slots`]）。
struct P322Run {
    first: P322Frame,
    second: P322Frame,
    before: P321Slots,
    mid: P321Slots,
    after: P321Slots,
}

/// P322 工装：复位、摆 flier、拆熔，★连走两帧（两帧之间不复位）。
fn p322_two_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
    snoop: bool,
) -> P322Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let before = P321Slots::capture(m);
    let first = p322_frame_now(m, snoop);
    let mid = P321Slots::capture(m);
    let second = p322_frame_now(m, snoop);
    let after = P321Slots::capture(m);
    m.defuse_routines(was_fused);
    P322Run {
        first,
        second,
        before,
        mid,
        after,
    }
}

/// P322 工装：[`P321Slots`] 里存着的字段，按 [`P322_FAMILY_BASE`] 族内下标取。
/// ★只三条 live（`y`/`status`/`color`）加它们对应的三条 old 在快照里——
/// `xvel`/`yvel`/`xhi`/`old_x*` 不在这批的口径里。
fn p321_field(slots: &P321Slots, array: usize) -> &[u8; P318_SHRP_SLOTS] {
    match array {
        3 => &slots.y,
        5 => &slots.status,
        6 => &slots.color,
        9 => &slots.old_y,
        10 => &slots.old_status,
        11 => &slots.old_color,
        other => panic!("P322：{other} 号数组不在帧边界快照里"),
    }
}

/// P322 工装：本批逐笔归因的三条数组——`(live 族内下标, old 族内下标, 名字)`。
const P322_TRACKED: [(usize, usize, &str); 3] = [
    (6, 11, "shrp_color"),
    (3, 9, "shrp_y"),
    (5, 10, "shrp_status"),
];

/// P322 工装：listing 全文扫描得到的★四十二条字面写入者——`(pc, 族内数组下标, 助记符)`。
/// 这既是证人一硬码的名单，也是运行时逐条指令窥视的名单：谁在动这 168 字节，只认这张表。
const P322_LISTING_WRITERS: [(u16, usize, &str); 42] = [
    (0x51A0, 5, "STA"),
    (0x51AA, 2, "STA"),
    (0x51BB, 4, "STA"),
    (0x51C5, 4, "ASL"),
    (0x51C8, 2, "ASL"),
    (0x51CE, 1, "STA"),
    (0x51EB, 2, "STA"),
    (0x51F8, 1, "INC"),
    (0x5202, 0, "STA"),
    (0x521E, 4, "STA"),
    (0x5226, 3, "STA"),
    (0x522D, 2, "ADC"),
    (0x5230, 2, "STA"),
    (0x5237, 4, "ADC"),
    (0x523A, 4, "STA"),
    (0x5257, 6, "STA"),
    (0x5378, 11, "STA"),
    (0x537E, 7, "STA"),
    (0x5384, 8, "STA"),
    (0x538A, 9, "STA"),
    (0x5390, 10, "STA"),
    (0x5399, 2, "ADC"),
    (0x53A1, 1, "DEC"),
    (0x53AD, 1, "INC"),
    (0x53B0, 0, "STA"),
    (0x53C6, 4, "INC"),
    (0x53C9, 4, "INC"),
    (0x53DA, 3, "ADC"),
    (0x53DD, 3, "STA"),
    (0x53F6, 5, "STA"),
    (0x5D21, 6, "STA"),
    (0x5D24, 11, "STA"),
    (0x5D27, 5, "STA"),
    (0x5D2A, 10, "STA"),
    (0x5D2D, 2, "STA"),
    (0x5D30, 4, "STA"),
    (0x5D35, 3, "STA"),
    (0x5D38, 9, "STA"),
    (0x5D3B, 1, "STA"),
    (0x5D3E, 1, "STA"),
    (0x5D41, 7, "STA"),
    (0x5D44, 8, "STA"),
];

/// P322 工装：listing 按 6502 语义算作写入（`ADC abs,X` 是读-改-写）、★但本后端的解码把它当
/// 纯读的 pc——`Mne::Adc` 只做 `let v = self.opnd(bus, md); self.adc(v)`，内存原值一个字都不回写。
/// 于是 `$53DA ADC $587A,X` 在机器里**从不**改 `shrp_y`，真正落地的只有紧跟的 `$53DD STA $587A,X`
/// （两者算出的和相同，所以归因不受影响）。
const P322_READ_ONLY_HERE: [u16; 4] = [0x522D, 0x5237, 0x5399, 0x53DA];

/// P322 工装：把一次到访/落地次数并进 `(min, max)`。
fn p322_bump(map: &mut BTreeMap<u16, (usize, usize)>, pc: u16, hits: usize) {
    let entry = map.entry(pc).or_insert((usize::MAX, 0));
    entry.0 = entry.0.min(hits);
    entry.1 = entry.1.max(hits);
}

/// P322 工装：一帧的逐笔归因累加器——证人二／三与探针 2 共用一份判据。
#[derive(Default)]
struct P322Tally {
    /// 吞下的帧数。
    frames: usize,
    /// ★帧末 `old[k]` 不等于"拷贝头之前最后一条写入者的写值（一条没有＝帧初 `live[k]`）"的槽次。
    bad_old: usize,
    /// ★帧末 `live[k]` 不等于"拷贝头之后最后一条写入者的写值（一条没有＝拷进 `old` 的那枚）"的槽次。
    bad_live: usize,
    /// 拷贝头采样缺席的槽次（P321 证过每帧 14 次槽序 `0..13`，这里只是兜底）。
    bad_old_head: usize,
    /// ★拷贝头那一步同时又是一枚被盯写者的执行步——结构性应为 0（`$5375` 是 `LDA` 纯读）。
    /// 它为 0 才说明归因里 `< copy_step`／`> copy_step` 的**边界开闭**无关紧要。
    bad_boundary_coincide: usize,
    /// ★逐条指令窥视族范围看到的落地写总数。
    snoops: usize,
    /// ★落地写的 pc **不在** [`P322_LISTING_WRITERS`] 里——listing 之外还有谁在写这块页。
    bad_snoop_unlisted: usize,
    /// ★窥视到的偏移与该笔写入者的目标槽对不上。
    bad_snoop_target: usize,
    /// ★窥视到的写值与 [`P322Kind`] 算式不符。
    bad_snoop_value: usize,
    /// 落地写来自本批没盯的写入者（表内 42 枚减去盯的 10 枚）。
    snoops_unwatched: usize,
    /// ★写入者到访了、内存没变、且写值不等于原值 ⇒ 这一笔的口径出了错。
    bad_no_landing: usize,
    /// 到访了但写回同一枚字节（内存无差异，窥视看不见）。
    no_landing_same: usize,
    /// 到访了但 [`P322_READ_ONLY_HERE`] 那几枚在后端里不落地。
    no_landing_readonly: usize,
    /// 十条写入者每帧**到访**次数的最小/最大，键＝pc。
    visits: BTreeMap<u16, (usize, usize)>,
    /// ★十条写入者每帧**落地**次数的最小/最大。
    lands: BTreeMap<u16, (usize, usize)>,
    /// ★帧末 `old[k] != 帧初 live[k]` 里，拷贝头**之前**确有该数组写入者到访的槽次。
    gap_old_attributed: [usize; 2],
    /// ★同一破口里拷贝头之前没有任何写入者的槽次（归因不上的那部分，应为 0）。
    gap_old_unexplained: [usize; 2],
    /// ★拷贝头之前有写入者、但写回的值恰好与帧初相同 ⇒ 破口没露出来。
    gap_old_masked: [usize; 2],
    /// ★帧末 `live[k] != old[k]` 里，拷贝头**之后**确有写入者到访的槽次。
    gap_live_attributed: [usize; 2],
    /// ★同一破口里拷贝头之后没有写入者的槽次（应为 0）。
    gap_live_unexplained: [usize; 2],
    /// ★拷贝头之后有写入者、但值绕回了 `old[k]`。
    gap_live_masked: [usize; 2],
    /// 破口总数：帧末 `old != 帧初 live`（下标＝帧号）。
    gap_old_total: [usize; 2],
    /// 破口总数：帧末 `live != old`。
    gap_live_total: [usize; 2],
    /// ★`add_shrapnel` 那四枚到访时 `X == [$85]` 的条数（★它写的槽号是自己的循环变元，
    /// 撞上正被画的那枚只是巧合）。
    add_slot_eq_cursor: usize,
    /// ★`update_shrapnel` 那几枚到访时 `X != [$85]` 的条数。
    update_slot_ne_cursor: usize,
    /// 每帧"被归因到的破口槽次总数"分布。
    per_frame_gap: BTreeMap<usize, usize>,
}

impl P322Tally {
    /// P322 工装：吞下一帧——三条数组逐槽归因 ＋ 写入者实录对账逐条指令窥视。
    fn absorb_frame(
        &mut self,
        index: usize,
        frame: &P322Frame,
        start: &P321Slots,
        end: &P321Slots,
    ) {
        self.frames += 1;
        let mut visit_hits: BTreeMap<u16, usize> = BTreeMap::new();
        let mut land_hits: BTreeMap<u16, usize> = BTreeMap::new();
        for write in &frame.writes {
            *visit_hits.entry(write.pc).or_default() += 1;
            if write.snooped.is_some() {
                *land_hits.entry(write.pc).or_default() += 1;
            }
        }
        if frame.snoop {
            self.absorb_write_cursors(frame);
            self.absorb_snoops(frame);
            self.absorb_landings(frame);
        }
        for (pc, hits) in &visit_hits {
            p322_bump(&mut self.visits, *pc, *hits);
        }
        for (pc, hits) in &land_hits {
            p322_bump(&mut self.lands, *pc, *hits);
        }
        // ── 三条数组逐槽归因 ──
        let mut attributed = 0usize;
        let head = frame.at(0x5375);
        // ★一步只有一个 pc：拷贝头采在 `$5375 LDA $58A4,X`（纯读），它自己不在
        // [`p322_writer`] 表里 ⇒ 下面按 `step < copy_step`／`step > copy_step` 切两截，
        // 换成 `<=`／`>=` 结果不变。这条不是想当然，是这里逐帧数出来的。
        for sample in &head {
            if frame.writes.iter().any(|write| write.step == sample.step) {
                self.bad_boundary_coincide += 1;
            }
        }
        for (live_array, old_array, _) in P322_TRACKED {
            let start_live = p321_field(start, live_array);
            let end_live = p321_field(end, live_array);
            let end_old = p321_field(end, old_array);
            for slot in 0..P318_SHRP_SLOTS {
                let Some(sample) = head.iter().find(|mine| usize::from(mine.slot) == slot) else {
                    self.bad_old_head += 1;
                    continue;
                };
                let copy_step = sample.step;
                let before: Vec<&P322Write> = frame
                    .writes
                    .iter()
                    .filter(|write| {
                        p322_writer(write.pc).expect("写入者必有表项").0 == live_array
                            && usize::from(write.slot) == slot
                            && write.step < copy_step
                    })
                    .collect();
                let after: Vec<&P322Write> = frame
                    .writes
                    .iter()
                    .filter(|write| {
                        p322_writer(write.pc).expect("写入者必有表项").0 == live_array
                            && usize::from(write.slot) == slot
                            && write.step > copy_step
                    })
                    .collect();
                // ★拷进 `old` 的那枚＝拷贝头之前最后一笔写入者的写值；一笔没有＝帧初的 live。
                let carried = before
                    .last()
                    .map_or(start_live[slot], |write| write.written);
                // ★帧末 live＝拷贝之后最后一笔写入者的写值；一笔没有＝拷进 `old` 的那枚。
                let landed = after.last().map_or(carried, |write| write.written);
                if end_old[slot] != carried {
                    self.bad_old += 1;
                }
                if end_live[slot] != landed {
                    self.bad_live += 1;
                }
                if end_old[slot] != start_live[slot] {
                    self.gap_old_total[index] += 1;
                    if before.is_empty() {
                        self.gap_old_unexplained[index] += 1;
                    } else {
                        self.gap_old_attributed[index] += 1;
                        attributed += 1;
                    }
                } else if !before.is_empty() {
                    self.gap_old_masked[index] += 1;
                }
                if end_live[slot] != end_old[slot] {
                    self.gap_live_total[index] += 1;
                    if after.is_empty() {
                        self.gap_live_unexplained[index] += 1;
                    } else {
                        self.gap_live_attributed[index] += 1;
                        attributed += 1;
                    }
                } else if !after.is_empty() {
                    self.gap_live_masked[index] += 1;
                }
            }
        }
        *self.per_frame_gap.entry(attributed).or_default() += 1;
    }

    /// P322 工装：写入者实录里的槽号与游标 `[$85]` 的关系——
    /// ★`add_shrapnel` 写的是它自己挑中的槽，`update_shrapnel` 写的才是游标那一枚。
    fn absorb_write_cursors(&mut self, frame: &P322Frame) {
        for write in &frame.writes {
            let is_add = p322_routine_of(write.pc) == Some("add_shrapnel");
            if is_add {
                if write.cursor == write.slot {
                    self.add_slot_eq_cursor += 1;
                }
            } else if write.cursor != write.slot {
                self.update_slot_ne_cursor += 1;
            }
        }
    }

    /// P322 工装：逐条指令窥到的每一笔落地写都要落进 [`P322_LISTING_WRITERS`]，
    /// 且与本批盯到的那笔实录对上（同一 step、同一目标槽、同一个写值）。
    fn absorb_snoops(&mut self, frame: &P322Frame) {
        for (step, pc, offset, value) in &frame.snoops {
            self.snoops += 1;
            let Some(hit) = P322_LISTING_WRITERS
                .iter()
                .find(|(listed_pc, _, _)| listed_pc == pc)
            else {
                self.bad_snoop_unlisted += 1;
                continue;
            };
            let listed = hit.1;
            let Some(write) = frame
                .writes
                .iter()
                .find(|mine| mine.step == *step && mine.pc == *pc)
            else {
                self.snoops_unwatched += 1;
                continue;
            };
            let want = p322_writer(*pc).expect("本批盯的一定在表内").0;
            if want != listed || *offset != want * P318_SHRP_SLOTS + usize::from(write.slot) {
                self.bad_snoop_target += 1;
            }
            if write.snooped != Some(*value) || write.written != *value {
                self.bad_snoop_value += 1;
            }
        }
    }

    /// P322 工装：到访了却没让内存变样的那些笔——只许是"写回同一枚字节"或
    /// [`P322_READ_ONLY_HERE`]（后端的 `ADC abs,X` 纯读）两种口径。
    fn absorb_landings(&mut self, frame: &P322Frame) {
        for write in &frame.writes {
            if write.snooped.is_some() {
                continue;
            }
            if P322_READ_ONLY_HERE.contains(&write.pc) {
                self.no_landing_readonly += 1;
            } else if write.written == write.before {
                self.no_landing_same += 1;
            } else {
                self.bad_no_landing += 1;
            }
        }
    }

    /// P322 工装：吞下一格（两帧）。
    fn absorb(&mut self, run: &P322Run) {
        self.absorb_frame(0, &run.first, &run.before, &run.mid);
        self.absorb_frame(1, &run.second, &run.mid, &run.after);
    }
}

/// P322 探针 2：三块板连跑两帧——帧末 `old`/`live` 的逐笔归因、写入者与窥视对账（要 `--ignored`）。
#[test]
#[ignore = "P322 probe: per-write attribution of the frame-end old/live on three boards"]
fn probe_p322_frame_attribution() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, index) in [("cells[0]", 0usize), ("cells[1]", 1), ("cells[490]", 490)] {
        let run = p322_two_frames(&mut m, &state, &cells[index].fliers, true);
        let mut tally = P322Tally::default();
        tally.absorb(&run);
        println!(
            "── {label}：帧 1 {} 条 帧 2 {} 条",
            run.first.steps, run.second.steps
        );
        println!(
            "   归因例外 old={} live={} head={}｜窥视 unlisted={} target={} value={} 总笔数={} 未盯={}",
            tally.bad_old,
            tally.bad_live,
            tally.bad_old_head,
            tally.bad_snoop_unlisted,
            tally.bad_snoop_target,
            tally.bad_snoop_value,
            tally.snoops,
            tally.snoops_unwatched
        );
        println!(
            "   没落地的到访：same={} read-only={} 例外={}",
            tally.no_landing_same, tally.no_landing_readonly, tally.bad_no_landing
        );
        println!(
            "   破口 old 归因={:?} 归不上={:?} 同值盖住={:?} 总数={:?}",
            tally.gap_old_attributed,
            tally.gap_old_unexplained,
            tally.gap_old_masked,
            tally.gap_old_total
        );
        println!(
            "   破口 live 归因={:?} 归不上={:?} 绕回={:?} 总数={:?}",
            tally.gap_live_attributed,
            tally.gap_live_unexplained,
            tally.gap_live_masked,
            tally.gap_live_total
        );
        println!(
            "   add X==[$85] {} 条｜update X!=$85 {} 条",
            tally.add_slot_eq_cursor, tally.update_slot_ne_cursor
        );
        println!("   每枚写入者 到访(min..max) 落地(min..max)：");
        for (pc, (lo, hi)) in &tally.visits {
            let (lolo, hihi) = tally.lands.get(pc).copied().unwrap_or((0, 0));
            let array = p322_writer(*pc).expect("本批盯的一定在表内").0;
            println!(
                "     ${pc:04X} {:<16} {:<18} 到访 {lo:>3}..{hi:<3} 落地 {lolo:>3}..{hihi:<3}",
                p322_routine_of(*pc).unwrap_or("?"),
                P322_ARRAY_NAMES[array],
            );
        }
        for (tag, frame, start, end) in [
            ("帧 1", &run.first, &run.before, &run.mid),
            ("帧 2", &run.second, &run.mid, &run.after),
        ] {
            let head = frame.at(0x5375);
            for (live_array, old_array, name) in P322_TRACKED {
                let start_live = p321_field(start, live_array);
                let end_live = p321_field(end, live_array);
                let end_old = p321_field(end, old_array);
                for slot in 0..P318_SHRP_SLOTS {
                    let copy_step = head
                        .iter()
                        .find(|mine| usize::from(mine.slot) == slot)
                        .map_or(u32::MAX, |mine| mine.step);
                    let writers: Vec<String> = frame
                        .writes
                        .iter()
                        .filter(|write| {
                            p322_writer(write.pc).expect("写入者必有表项").0 == live_array
                                && usize::from(write.slot) == slot
                        })
                        .map(|write| {
                            let side = if write.step < copy_step {
                                "<"
                            } else if write.step > copy_step {
                                ">"
                            } else {
                                "="
                            };
                            let landed = if write.snooped.is_some() { "↓" } else { "·" };
                            format!("{}{}${:02X}", side, landed, write.written)
                        })
                        .collect();
                    let (was, now_old, now_live) =
                        (start_live[slot], end_old[slot], end_live[slot]);
                    println!(
                        "   {tag} {name:<11} 槽 {slot:>2}：帧初 live=${was:02X} 拷贝头 step={copy_step:>6} 帧末 old=${now_old:02X} live=${now_live:02X} 写入 {:>2} 笔 {}",
                        writers.len(),
                        writers.join(" ")
                    );
                }
            }
        }
    }
}

/// P322 探针 3：980 格两帧普查——逐笔归因的例外、破口的双向构成、写入者的到访／落地次数
/// （要 `--ignored`；★不开逐条指令窥视，九百八十格每步多读 168 字节太贵）。
#[test]
#[ignore = "P322 probe: the per-write attribution as a census over all 980 cells"]
fn probe_p322_attribution_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut tally = P322Tally::default();
    for cell in &cells {
        let run = p322_two_frames(&mut m, &state, &cell.fliers, false);
        tally.absorb(&run);
    }
    println!("── 帧数：{}", tally.frames);
    println!(
        "   归因例外 old={} live={} head={}",
        tally.bad_old, tally.bad_live, tally.bad_old_head
    );
    println!(
        "   破口 old 归因={:?} 归不上={:?} 同值盖住={:?} 总数={:?}",
        tally.gap_old_attributed,
        tally.gap_old_unexplained,
        tally.gap_old_masked,
        tally.gap_old_total
    );
    println!(
        "   破口 live 归因={:?} 归不上={:?} 绕回={:?} 总数={:?}",
        tally.gap_live_attributed,
        tally.gap_live_unexplained,
        tally.gap_live_masked,
        tally.gap_live_total
    );
    println!("   每帧归因到的破口槽次分布={:?}", tally.per_frame_gap);
    println!("   写入者到访次数 (min,max)：");
    for (pc, (lo, hi)) in &tally.visits {
        let (lolo, hihi) = tally.lands.get(pc).copied().unwrap_or((0, 0));
        println!(
            "     ${pc:04X} {:<16} {:<18} 到访 {lo:>3}..{hi:<4} 落地 {lolo:>3}..{hihi}",
            p322_routine_of(*pc).unwrap_or("?"),
            P322_ARRAY_NAMES[p322_writer(*pc).expect("本批盯的一定在表内").0],
        );
    }
}

// ── P322 证人 ──

/// P322 证人一：★页上那 168 字节（`$5850`..`$58F7`＝十二条 14 槽数组，live 七条＋old 五条）
/// 的字面写入者**只有** listing 印出来的那四十二枚，一枚不多一枚不少。
///
/// 判据全部取自 [`listing()]，不碰机器：
/// * 操作数落在族内的指令行 **75** 条——写 **42**／读 **33**；写侧助记符只能是
///   `STA` 31／`ADC` 4／`INC` 4／`ASL` 2／`DEC` 1，读侧只能是 `LDA` 29／`LDY` 4；
/// * ★四十二枚逐枚等于 [`P322_LISTING_WRITERS`]（`pc`、族内数组号、助记符三样全对）；
/// * ★例程归属只有三处：`add_shrapnel` **16** 枚、`update_shrapnel` **14** 枚、
///   `init_game` **12** 枚——范围端点抄的是 listing 自己的例程索引表（[`p322_index_rows`]）；
/// * 族的两端钉死：十二条数组的基址各有一行 `.byte`，`$58F8` 是 `check_sabotage` 的代码行；
///   槽数 14 由 `$5187`/`$53FA` 的 `CPX #$0E` 与冷启环的 `LDX #$0D` 三处共同钉住；
/// * ★冷启清零环 `InitGame_Loop_5D1F` 一次转圈 **12 枚 STA 抄满十一条数组**
///   （`$5D21`..`$5D44`＝`$5D33 LDA #$03` 前六后六），★唯独 `$5850 shrp_xlo_x8` 一枚都没有；
///   其中 `$5D3B`/`$5D3E` 是**同一操作数** `STA $585E,X` 的双写——`shrp_xhi` 冷启被抄两遍；
///   `$5D33 LDA #$03` 之后才抄 `y`/`old_y`，所以 `y`/`old_y` 冷启是 `$03` 而不是 `$00`；
/// * ★`add_shrapnel` 那 16 枚**一枚都不落在 old_\***（数组号全 `< 7`）——新 spawn 的槽只被写 live；
/// * ★`shrp_old_color` 全 ROM 只有两枚写者：`$5378`（画循环末尾的拷贝）与 `$5D24`（冷启）。
///   `shrp_xlo_x8` 也只有 `$5202`（spawn）与 `$53B0`（每帧运动段）两枚。
///
/// ⇒ 一个刚被 `add_shrapnel` 占下的槽，**第一帧擦趟用的是它上一辈子的 `old_color`**：
/// 除了冷启那一圈，没有任何路径在 spawn 时同步 `old`。
#[test]
fn only_the_forty_two_listing_writers_ever_touch_the_twelve_shrapnel_arrays() {
    let l = listing();
    let mut writes: Vec<(u16, usize, String)> = Vec::new();
    let mut reads: BTreeMap<&str, usize> = BTreeMap::new();
    let mut touched = 0usize;
    for (addr, line) in &l.rows {
        if line.data {
            continue;
        }
        let Some(target) = p322_operand_addr(&line.operand) else {
            continue;
        };
        let Some((array, _)) = p322_slot_of(target) else {
            continue;
        };
        touched += 1;
        if P322_WRITE_FAMILY.contains(&line.mnemonic.as_str()) {
            writes.push((*addr, array, line.mnemonic.clone()));
        } else {
            *reads.entry(line.mnemonic.as_str()).or_default() += 1;
        }
    }
    assert_eq!(touched, 75, "★触及族内的指令行总数");
    assert_eq!(writes.len(), 42, "★其中的写入者枚数");
    let want_reads: BTreeMap<&str, usize> = [("LDA", 29usize), ("LDY", 4)].into_iter().collect();
    assert_eq!(reads, want_reads, "★读侧只能是 LDA/LDY 两种助记符");
    writes.sort();
    let listed: Vec<(u16, usize, String)> = P322_LISTING_WRITERS
        .iter()
        .map(|(pc, array, mnemonic)| (*pc, *array, (*mnemonic).to_string()))
        .collect();
    assert_eq!(
        writes, listed,
        "★四十二枚字面写入者逐枚相等（pc、数组号、助记符）"
    );
    let mut by_routine: BTreeMap<&str, usize> = BTreeMap::new();
    for (pc, _, _) in &P322_LISTING_WRITERS {
        *by_routine
            .entry(p322_routine_of(*pc).unwrap_or("(不在任何例程里)"))
            .or_default() += 1;
    }
    let want_routine: BTreeMap<&str, usize> = [
        ("add_shrapnel", 16usize),
        ("update_shrapnel", 14),
        ("init_game", 12),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        by_routine, want_routine,
        "★写者只出自这三条例程，枚数 16/14/12"
    );
    let index = p322_index_rows();
    for (start, end, name) in &P322_ROUTINES {
        assert!(
            index.contains(&(*start, *end, (*name).to_string())),
            "★[`P322_ROUTINES`] 抄的必须是 listing 的原表：${start:04X}..${end:04X} {name}"
        );
    }
    assert!(
        index.contains(&(0x58F8, 0x5A6B, "check_sabotage".to_string())),
        "★族的右端之外就是 `check_sabotage`"
    );
    for (array, array_name) in P322_ARRAY_NAMES.iter().enumerate() {
        let base = P322_FAMILY_BASE + (array * P318_SHRP_SLOTS) as u16;
        assert!(
            l.at(base, "P322 证人一：数组基址").data,
            "★{array} 号数组 `{array_name}` 的基址 ${base:04X} 必须是 listing 的 `.byte` 数据行"
        );
    }
    assert!(
        !l.at(0x58F8, "P322 证人一：族右端之外").data,
        "★$58F8 是代码行——族到 $58F7 为止"
    );
    assert_eq!(P322_FAMILY_ARRAYS * P318_SHRP_SLOTS, 168, "★族内 168 字节");
    assert!(
        l.at(0x5187, "P322 证人一：spawn 找空槽的环")
            .is("CPX", "#$0E")
            && l.at(0x53FA, "P322 证人一：运动段的环").is("CPX", "#$0E"),
        "★两枚 `CPX #$0E` 钉住 14 槽"
    );
    assert_eq!(
        l.labels.get(&0x5D1F).cloned().unwrap_or_default(),
        vec!["InitGame_Loop_5D1F".to_string()],
        "★冷启环有 ROM 自己的标签"
    );
    assert!(
        l.at(0x5D1D, "P322 证人一：冷启环的变元").is("LDX", "#$0D")
            && l.at(0x5D1F, "P322 证人一：冷启环的环头").is("LDA", "#$00")
            && l.at(0x5D33, "P322 证人一：改抄 $03").is("LDA", "#$03")
            && l.at(0x5D47, "P322 证人一：冷启环收变元").is("DEX", "")
            && l.at(0x5D48, "P322 证人一：冷启环回跳").is("BPL", "$5D1F"),
        "★冷启环的形状：`LDX #$0D`→`LDA #$00`→六条 STA→`LDA #$03`→六条 STA→`DEX`→`BPL`"
    );
    assert_eq!(
        l.at(0x5D3B, "P322 证人一").operand,
        l.at(0x5D3E, "P322 证人一").operand,
        "★$5D3B/$5D3E 同一操作数——冷启把 shrp_xhi 抄两遍"
    );
    let mut cold: Vec<(u16, usize)> = Vec::new();
    for (addr, line) in &l.rows {
        if line.data || !(0x5D1F..=0x5D46).contains(addr) {
            continue;
        }
        if !P322_WRITE_FAMILY.contains(&line.mnemonic.as_str()) {
            continue;
        }
        if let Some((array, _)) = p322_operand_addr(&line.operand).and_then(p322_slot_of) {
            cold.push((*addr, array));
        }
    }
    cold.sort();
    assert_eq!(
        cold.iter().filter(|(addr, _)| *addr < 0x5D33).count(),
        6,
        "★`$5D33 LDA #$03` 之前有六枚 STA（抄 `$00`）"
    );
    assert_eq!(
        cold.iter().filter(|(addr, _)| *addr > 0x5D33).count(),
        6,
        "★`$5D33 LDA #$03` 之后有六枚 STA——`y`/`old_y` 冷启是 `$03`（`shrp_xhi` 也是）"
    );
    let cold_arrays: BTreeSet<usize> = cold.iter().map(|(_, array)| *array).collect();
    let want_cold: BTreeSet<usize> = (1..P322_FAMILY_ARRAYS).collect();
    assert_eq!(
        cold_arrays, want_cold,
        "★冷启那一圈抄满除 `{}` 之外的十一条数组——★`$5850` 一枚都没有",
        P322_ARRAY_NAMES[0]
    );
    assert_eq!(
        cold.iter().filter(|(_, array)| *array == 1).count(),
        2,
        "★`shrp_xhi` 在冷启那一圈被抄两枚"
    );
    for (pc, array, _) in &P322_LISTING_WRITERS {
        if p322_routine_of(*pc) == Some("add_shrapnel") {
            assert!(
                *array < 7,
                "★add_shrapnel 的 ${pc:04X} 越界写进了 old_ 数组（{} 号）",
                P322_ARRAY_NAMES[*array]
            );
        }
    }
    let only_two = |array: usize, want: &[u16]| {
        let got: Vec<u16> = P322_LISTING_WRITERS
            .iter()
            .filter(|(_, mine, _)| *mine == array)
            .map(|(pc, _, _)| *pc)
            .collect();
        assert_eq!(
            got,
            want.to_vec(),
            "★`{}` 的写者名单",
            P322_ARRAY_NAMES[array]
        );
    };
    only_two(11, &[0x5378, 0x5D24]);
    only_two(0, &[0x5202, 0x53B0]);
    only_two(6, &[0x5257, 0x5D21]);
}

/// P322 证人二：★三块板上连跑两帧，帧末那六条数组的**每一枚值都归因到某一次到访的写者**，
/// 归不上的 0 笔；逐条指令窥视到的每一笔落地写也都在那四十二枚之内。
///
/// 判据（[`P322Tally`]）：对每条被盯数组的第 k 槽，以该槽 [`P321_COPY_HEAD`] 那一步为界——
/// 帧末 `old[k]` ＝界**之前**最后一条该数组写者的写值（一条没有＝帧初 `live[k]`）；
/// 帧末 `live[k]` ＝界**之后**最后一条写者的写值（一条没有＝界前那枚）。实测：
///
/// | 板 | 帧 1/帧 2 指令数 | 窥视总笔／未盯 | 没落地：同值／纯读 | 破口 old | 破口 live | live 绕回 |
/// |---|---|---|---|---|---|---|
/// | `cells[0]` | 11,764／11,610 | 204／176 | 4／28 | [0,0] | [11,13] | [3,1] |
/// | `cells[1]` | 11,764／11,675 | 204／176 | 4／28 | [0,0] | [11,13] | [3,1] |
/// | `cells[490]` | 13,565／11,766 | 286／209 | 8／26 | [35,0] | [11,11] | [3,2] |
///
/// * ★十项例外计数（`bad_old`/`bad_live`/`bad_old_head`/`bad_boundary_coincide`/
///   `bad_snoop_unlisted`/`bad_snoop_target`/`bad_snoop_value`/`bad_no_landing` 与两个游标项）
///   **逐枚为 0**；★`bad_boundary_coincide == 0` 说的是拷贝头那一步（`$5375` 纯读）从来不落写者，
///   ⇒ 归因按 step 切两截时**边界开不开**都同解（牙咬不动的那处，此判据把它闭合）；
/// * ★`bad_snoop_unlisted == 0` 意味着这块页上的**每一笔**落地写都在那四十二枚里——
///   没有间接寻址、没有融合层偷写；
/// * ★没落地的到访只有两种口径：写回同一枚字节，或 [`P322_READ_ONLY_HERE`]——
///   ★本后端的 `ADC abs,X` 只做 `opnd()` 不回写内存，于是 `$53DA` 每帧到访 13/14 次而
///   **落地 0 次**，真正改 `shrp_y` 的只有紧跟的 `$53DD`（两者算出的和相同，归因不受影响）；
/// * ★空板上 `add_shrapnel` 那五枚写者一次都不到访（`writes_at` 逐枚为空）；`cells[490]`
///   帧 1 里它们到访 12/12/9/12/12 次；
/// * ★`cells[490]` 帧 1 的 35 笔 old 破口：命中尾落在早槽，画趟里就地 spawn，
///   新槽 2..13 的 `color` 被 `$5257` 改成 `$04` **在拷贝头之前** ⇒ 帧末 old 带的是
///   **新 spawn 的色**（`run.mid.old_color` ＝ `[08,08,04×12]`），槽 13 的 `status` 另有
///   一笔拷贝**之后**的退役（`old $02`／`live $00`）。
#[test]
fn every_frame_end_old_and_live_value_belongs_to_a_listed_writer_on_three_boards() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let spawn_pcs: [u16; 5] = [0x51A0, 0x51CE, 0x51F8, 0x5226, 0x5257];
    struct Case {
        label: &'static str,
        index: usize,
        steps: [u32; 2],
        snoops: usize,
        unwatched: usize,
        no_landing: [usize; 2],
        gap_old: [usize; 2],
        gap_old_masked: [usize; 2],
        gap_live: [usize; 2],
        gap_live_masked: [usize; 2],
        adc_visits: usize,
        y_lands: [usize; 2],
        spawn: bool,
    }
    let flat = [8u8; P318_SHRP_SLOTS];
    for case in [
        Case {
            label: "cells[0]",
            index: 0,
            steps: [11764, 11610],
            snoops: 204,
            unwatched: 176,
            no_landing: [4, 28],
            gap_old: [0, 0],
            gap_old_masked: [0, 0],
            gap_live: [11, 13],
            gap_live_masked: [3, 1],
            adc_visits: 14,
            y_lands: [11, 13],
            spawn: false,
        },
        Case {
            label: "cells[1]",
            index: 1,
            steps: [11764, 11675],
            snoops: 204,
            unwatched: 176,
            no_landing: [4, 28],
            gap_old: [0, 0],
            gap_old_masked: [0, 0],
            gap_live: [11, 13],
            gap_live_masked: [3, 1],
            adc_visits: 14,
            y_lands: [11, 13],
            spawn: false,
        },
        Case {
            label: "cells[490]",
            index: 490,
            steps: [13565, 11766],
            snoops: 286,
            unwatched: 209,
            no_landing: [8, 26],
            gap_old: [35, 0],
            gap_old_masked: [1, 0],
            gap_live: [11, 11],
            gap_live_masked: [3, 2],
            adc_visits: 13,
            y_lands: [10, 11],
            spawn: true,
        },
    ] {
        let run = p322_two_frames(&mut m, &state, &cells[case.index].fliers, true);
        let mut tally = P322Tally::default();
        tally.absorb(&run);
        assert_eq!(
            (run.first.steps, run.second.steps),
            (case.steps[0], case.steps[1]),
            "{}：两帧的指令数",
            case.label
        );
        assert_eq!(
            (
                tally.bad_old,
                tally.bad_live,
                tally.bad_old_head,
                tally.bad_boundary_coincide,
                tally.bad_snoop_unlisted,
                tally.bad_snoop_target,
                tally.bad_snoop_value,
                tally.bad_no_landing,
                tally.add_slot_eq_cursor,
                tally.update_slot_ne_cursor,
            ),
            (0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
            "★{}：逐笔归因与逐条指令窥视的十项例外全为 0",
            case.label
        );
        assert_eq!(
            (tally.snoops, tally.snoops_unwatched),
            (case.snoops, case.unwatched),
            "★{}：窥视到的落地写总数／来自本批没盯的写者",
            case.label
        );
        assert_eq!(
            (tally.no_landing_same, tally.no_landing_readonly),
            (case.no_landing[0], case.no_landing[1]),
            "★{}：到访却没改内存的两种口径——写回同值／后端纯读",
            case.label
        );
        assert_eq!(
            (
                tally.gap_old_attributed,
                tally.gap_old_unexplained,
                tally.gap_old_masked,
                tally.gap_old_total,
            ),
            (case.gap_old, [0, 0], case.gap_old_masked, case.gap_old),
            "★{}：old 的破口全部归因得上，无一笔归不上",
            case.label
        );
        assert_eq!(
            (
                tally.gap_live_attributed,
                tally.gap_live_unexplained,
                tally.gap_live_masked,
                tally.gap_live_total,
            ),
            (case.gap_live, [0, 0], case.gap_live_masked, case.gap_live),
            "★{}：live 的破口全部归因得上，无一笔归不上",
            case.label
        );
        let spawn_visits: Vec<usize> = spawn_pcs
            .iter()
            .map(|pc| run.first.writes_at(*pc).len() + run.second.writes_at(*pc).len())
            .collect();
        if case.spawn {
            assert!(
                spawn_visits.iter().all(|hits| *hits > 0),
                "★{}：命中尾就地 spawn ⇒ add_shrapnel 那五枚都要到访，实录 {:?}",
                case.label,
                spawn_visits
            );
        } else {
            assert_eq!(
                spawn_visits,
                vec![0; 5],
                "★{}：板面上没有命中尾，add_shrapnel 那五枚一次都不该到访",
                case.label
            );
        }
        assert!(
            run.first
                .writes_at(0x53F6)
                .iter()
                .all(|write| usize::from(write.cursor) < P318_SHRP_SLOTS),
            "★{}：退役那枚写者的游标必须落在 14 槽内",
            case.label
        );
        let adc = run.first.writes_at(0x53DA);
        assert_eq!(
            adc.len(),
            case.adc_visits,
            "★{}：`$53DA ADC $587A,X` 帧 1 的到访次数",
            case.label
        );
        assert!(
            adc.iter().all(|write| write.snooped.is_none()),
            "★{}：后端的 `ADC abs,X` 纯读，一笔都不回写内存",
            case.label
        );
        let y_landed: Vec<usize> = [&run.first, &run.second]
            .iter()
            .map(|frame| {
                frame
                    .writes_at(0x53DD)
                    .iter()
                    .filter(|write| write.snooped.is_some())
                    .count()
            })
            .collect();
        assert_eq!(
            y_landed,
            vec![case.y_lands[0], case.y_lands[1]],
            "★{}：真正落地改 `shrp_y` 的是 `$53DD`，逐帧笔数",
            case.label
        );
        if case.index == 490 {
            let want_spawn: [usize; 5] = [12, 12, 9, 12, 12];
            for (pc, want) in spawn_pcs.iter().zip(want_spawn) {
                assert_eq!(
                    run.first.writes_at(*pc).len(),
                    want,
                    "★cells[490] 帧 1：spawn 那枚 ${pc:04X} 的到访次数"
                );
            }
            let mut mid_color = flat;
            mid_color[2..].fill(4);
            assert_eq!(
                run.mid.color, mid_color,
                "★cells[490] 帧 1：画趟就地 spawn 把槽 2..13 的 live 色改成 $04"
            );
            assert_eq!(
                run.mid.old_color, mid_color,
                "★cells[490] 帧 1：★拷贝在 spawn 之后 ⇒ 帧末 old 带的是**新 spawn 的色**"
            );
            assert_eq!(
                (run.mid.status[13], run.mid.old_status[13]),
                (0, 2),
                "★cells[490] 帧 1：槽 13 的退役在拷贝**之后**，那一格 old 追不上 live"
            );
        }
    }
}

/// P322 证人三：★九百八十格 × 两帧＝**1,960 帧**的普查上，逐笔归因依然一枚不漏。
///
/// * 四项归因例外（`bad_old`/`bad_live`/`bad_old_head`/`bad_boundary_coincide`）**全 0**；
/// * ★old 破口 `[7673, 4072]` 笔**全部**归因得上（归不上 `[0,0]`），另有同值盖住
///   `[643, 452]` 笔；live 破口 `[10780, 11698]` 笔同样全部归因得上，绕回 `[2940, 1791]` 笔；
/// * ★与 P321 的帧边界口径**交叉对账**：old 侧 `[2772,2360,2541]`／`[1508,1404,1160]`
///   两条数组分量之和正是这里的 7,673／4,072；live 侧 P321 那三档
///   `231×11＋749×11` ＝ 10,780、`116×8＋231×11＋633×13` ＝ 11,698 也逐枚对上；
/// * ★每帧被归因到的破口槽次只有七种取值 `{11, 13, 40, 42, 43, 44, 46}`——
///   980 格帧 1 全是 11（帧初没有 spawn），帧 2 多出 633 格 13，命中尾那 100 格跳到 40 以上；
/// * ★十条被盯写者的每帧到访次数区间硬码（`$51F8` 的进位环最多 **68** 次，
///   `$53F6` 的退役每帧恰好 **1** 次）。
#[test]
fn the_per_write_attribution_holds_on_all_nine_hundred_eighty_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut tally = P322Tally::default();
    for cell in &cells {
        let run = p322_two_frames(&mut m, &state, &cell.fliers, false);
        tally.absorb(&run);
    }
    assert_eq!(tally.frames, 1960, "★980 格 × 2 帧");
    assert_eq!(
        (
            tally.bad_old,
            tally.bad_live,
            tally.bad_old_head,
            tally.bad_boundary_coincide,
        ),
        (0, 0, 0, 0),
        "★1,960 帧 × 42 槽次的归因例外全为 0（★含拷贝那头一步不落写者＝边界开闭无关）"
    );
    assert_eq!(
        (
            tally.gap_old_attributed,
            tally.gap_old_unexplained,
            tally.gap_old_masked
        ),
        ([7673, 4072], [0, 0], [643, 452]),
        "★old 破口全部归因得上；同值盖住的那部分是另一本账"
    );
    assert_eq!(
        (
            tally.gap_live_attributed,
            tally.gap_live_unexplained,
            tally.gap_live_masked
        ),
        ([10780, 11698], [0, 0], [2940, 1791]),
        "★live 破口同样全部归因得上"
    );
    assert_eq!(
        (
            tally.gap_old_attributed[0],
            tally.gap_old_attributed[1],
            tally.gap_live_attributed[0],
            tally.gap_live_attributed[1],
        ),
        (
            2772 + 2360 + 2541,
            1508 + 1404 + 1160,
            231 * 11 + 749 * 11,
            116 * 8 + 231 * 11 + 633 * 13,
        ),
        "★与 P321 证人三的帧边界实数交叉对账：三条数组分量之和逐枚相等"
    );
    let want_gap: BTreeMap<usize, usize> = [
        (11usize, 980usize),
        (13, 633),
        (40, 5),
        (42, 31),
        (43, 180),
        (44, 27),
        (46, 104),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.per_frame_gap, want_gap,
        "★每帧归因到的破口槽次只有这七种取值（合计 1,960 帧）"
    );
    let want_visits: BTreeMap<u16, (usize, usize)> = [
        (0x51A0u16, (12usize, 14usize)),
        (0x51CE, (12, 14)),
        (0x51F8, (9, 68)),
        (0x5226, (12, 14)),
        (0x5257, (12, 14)),
        (0x53A1, (1, 2)),
        (0x53AD, (1, 2)),
        (0x53DA, (13, 14)),
        (0x53DD, (13, 14)),
        (0x53F6, (1, 1)),
    ]
    .into_iter()
    .collect();
    assert_eq!(tally.visits, want_visits, "★十条被盯写者的每帧到访次数区间");
}

// ── P323：★整族 168 字节的逐笔**重放**（补上 P322 没盯的六条）＋ spawn 的 ÷7 除法与运动段的回绕 ──

/// P323 工装：写值算式——比 [`P322Kind`] 多一枚 `ASL`（`$51C5`/`$51C8` 那两枚移位）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum P323Kind {
    Store,
    Inc,
    Dec,
    Adc,
    Asl,
}

impl P323Kind {
    /// 这一刻**将要**写回 target 的值。
    fn value(self, before: u8, a: u8, carry: bool) -> u8 {
        match self {
            P323Kind::Store => a,
            P323Kind::Inc => before.wrapping_add(1),
            P323Kind::Dec => before.wrapping_sub(1),
            P323Kind::Adc => before.wrapping_add(a).wrapping_add(u8::from(carry)),
            P323Kind::Asl => before.wrapping_mul(2),
        }
    }
}

/// P323 工装：★四十二枚字面写入者的完整表 `pc → (族内数组号, 写值算式)`。
/// [`p322_writer`] 只是其中被 P322 盯住的十枚；本表补上拷贝头那五枚、`add_shrapnel`
/// 剩下的那些、运动段的 `$5202`/`$53B0`/`$53C6`/`$53C9` 与冷启那十一枚。
/// 证人一把它与 [`P322_LISTING_WRITERS`] 逐枚对账（数组号与助记符都必须一致）。
fn p323_writer(pc: u16) -> Option<(usize, P323Kind)> {
    use P323Kind::{Adc, Asl, Dec, Inc, Store};
    Some(match pc {
        0x51A0 => (5, Store),  // shrp_status  ← A
        0x51AA => (2, Store),  // shrp_xvel    ← A
        0x51BB => (4, Store),  // shrp_yvel    ← A
        0x51C5 => (4, Asl),    // shrp_yvel    ← 左移一位
        0x51C8 => (2, Asl),    // shrp_xvel    ← 左移一位
        0x51CE => (1, Store),  // shrp_xhi     ← A（= `shrp_col_hi`）
        0x51EB => (2, Store),  // shrp_xvel    ← 取负
        0x51F8 => (1, Inc),    // shrp_xhi     + 1（÷7 环每减掉一个 7 加一枚）
        0x5202 => (0, Store),  // shrp_xlo_x8  ← 余数 ×8
        0x521E => (4, Store),  // shrp_yvel    ← 取负
        0x5226 => (3, Store),  // shrp_y       ← A
        0x522D => (2, Adc),    // shrp_xvel    ← xvel + A + C（★本后端纯读）
        0x5230 => (2, Store),  // shrp_xvel    ← A
        0x5237 => (4, Adc),    // shrp_yvel    ← yvel + A + C（★本后端纯读）
        0x523A => (4, Store),  // shrp_yvel    ← A
        0x5257 => (6, Store),  // shrp_color   ← A
        0x5378 => (11, Store), // shrp_old_color  ← 拷贝头
        0x537E => (7, Store),  // shrp_old_xlo_x8 ← 拷贝头
        0x5384 => (8, Store),  // shrp_old_xhi    ← 拷贝头
        0x538A => (9, Store),  // shrp_old_y      ← 拷贝头
        0x5390 => (10, Store), // shrp_old_status ← 拷贝头（★顺带把 Z 交给 `$5393`）
        0x5399 => (2, Adc),    // shrp_xvel    ← xvel + xlo + C（★本后端纯读）
        0x53A1 => (1, Dec),    // shrp_xhi     − 1（向左绕回一列）
        0x53AD => (1, Inc),    // shrp_xhi     + 1（向右绕回一列）
        0x53B0 => (0, Store),  // shrp_xlo_x8  ← 回绕后的位置
        0x53C6 => (4, Inc),    // shrp_yvel    + 1
        0x53C9 => (4, Inc),    // shrp_yvel    + 1（同一枚连加两次）
        0x53DA => (3, Adc),    // shrp_y       ← y + A + C（★本后端纯读）
        0x53DD => (3, Store),  // shrp_y       ← A
        0x53F6 => (5, Store),  // shrp_status  ← #$00（退役）
        0x5D21 => (6, Store),  // 冷启
        0x5D24 => (11, Store),
        0x5D27 => (5, Store),
        0x5D2A => (10, Store),
        0x5D2D => (2, Store),
        0x5D30 => (4, Store),
        0x5D35 => (3, Store),
        0x5D38 => (9, Store),
        0x5D3B => (1, Store),
        0x5D3E => (1, Store),
        0x5D41 => (7, Store),
        0x5D44 => (8, Store),
        _ => return None,
    })
}

/// P323 工装：拷贝头那五枚 `STA`——`(STA 的 pc, old 数组号, 配对的 live 数组号)`。
/// 配对不是猜的：证人一从 listing 里那五对相邻的 `LDA`/`STA` 现推，再与本表对账。
const P323_COPY_HEADS: [(u16, usize, usize); 5] = [
    (0x5378, 11, 6),
    (0x537E, 7, 0),
    (0x5384, 8, 1),
    (0x538A, 9, 3),
    (0x5390, 10, 5),
];

/// P323 工装：一帧里要采的十个结构点（★采的是**执行前**的状态，所以要看某条指令算出的
/// 值就采它的下一条）：
/// * `$51F6` `SBC #$07`／`$51FB` `CMP #$07`／`$51FF` `ASL A`——spawn 的 ÷7 环，
///   `$51FB` 的 `A` 就是每次判定的被除数、`$51FF` 的 `A` 是最后的余数；
/// * `$5367` `LDA $58A4,X`——运动段进槽（`$5364 LDY $585E,X` 的下一条），`Y`＝本槽
///   进段前的 `xhi`；
/// * `$5395` `LDA $5850,X`——运动段起点（`status == 0` 的槽被 `$5393` 直接跳过）；
/// * `$5398` `CLC` 的 `A`＝回绕前的 `xlo_x8`；`$539C` `BPL` 的 `A`＝`xlo_x8 + xvel`；
/// * `$53A7` `CMP #$38` 的 `A`＝同一枚和（只在非负支出现）；`$53AB` `SBC #$38` 的 `A`
///   ＝同一枚和（只在 `>= $38` 支出现）；
/// * `$53B6` `BMI $53F4`——`$53B3 LDA $585E,X` 的下一条，`A`＝这一槽绕完之后、
///   判退之前的 `xhi`。
const P323_WATCH: [u16; 10] = [
    0x51F6, 0x51FB, 0x51FF, 0x5367, 0x5395, 0x5398, 0x539C, 0x53A7, 0x53AB, 0x53B6,
];

/// P323 工装：一个结构点**执行前**的实录。
#[derive(Clone, Copy)]
struct P323Probe {
    step: u32,
    pc: u16,
    a: u8,
    x: u8,
    y: u8,
    /// 槽游标 `[$85]`——`update_shrapnel` 里它与 `X` 相同，`add_shrapnel` 里不是。
    cursor: u8,
}

/// P323 工装：一枚写入者**将要执行**那一刻的实录。
#[derive(Clone, Copy)]
struct P323Write {
    step: u32,
    pc: u16,
    /// 槽号＝这一刻的 `X`。
    slot: u8,
    cursor: u8,
    before: u8,
    written: u8,
    /// ★逐条指令窥视实录的实际写值；`None`＝这一笔没让内存变样。
    snooped: Option<u8>,
    /// ★拷贝头那五枚才有：同一刻**配对 live 数组**该槽的值。
    source: Option<u8>,
}

/// P323 工装：一帧的实录——帧初/帧末的**整族**快照 ＋ 四十二枚写者 ＋ 十个结构点 ＋ 窥视。
struct P323Frame {
    steps: u32,
    snoop: bool,
    start: [[u8; P318_SHRP_SLOTS]; P322_FAMILY_ARRAYS],
    end: [[u8; P318_SHRP_SLOTS]; P322_FAMILY_ARRAYS],
    writes: Vec<P323Write>,
    probes: Vec<P323Probe>,
    snoops: Vec<(u32, u16, usize, u8)>,
}

/// P323 工装：抄当前板上整族 168 字节。
fn p323_capture(m: &SemanticMachine) -> [[u8; P318_SHRP_SLOTS]; P322_FAMILY_ARRAYS] {
    let mut out = [[0u8; P318_SHRP_SLOTS]; P322_FAMILY_ARRAYS];
    for (array, row) in out.iter_mut().enumerate() {
        let base = P322_FAMILY_BASE + (array * P318_SHRP_SLOTS) as u16;
        for (slot, byte) in row.iter_mut().enumerate() {
            *byte = m.peek(base + slot as u16);
        }
    }
    out
}

impl P323Frame {
    /// 某个结构点的全部采样（升序）。
    fn at(&self, pc: u16) -> Vec<&P323Probe> {
        self.probes.iter().filter(|probe| probe.pc == pc).collect()
    }

    /// 某枚写入者的全部实录（升序）。
    fn writes_at(&self, pc: u16) -> Vec<&P323Write> {
        self.writes.iter().filter(|write| write.pc == pc).collect()
    }

    /// ★★把帧内那四十二枚写者的序列**重放**在帧初快照上，看能不能抄出帧末那 168 字节。
    /// 一笔写者到底改不改内存，按后端口径判：窥视记到就算落地；[`P322_READ_ONLY_HERE`]
    /// 那四枚 `ADC abs,X` 在本后端里纯读；写回同一枚字节等于没改。
    fn replay(&self) -> [[u8; P318_SHRP_SLOTS]; P322_FAMILY_ARRAYS] {
        let mut out = self.start;
        for write in &self.writes {
            let (array, _) = p323_writer(write.pc).expect("写者必有表项");
            let slot = usize::from(write.slot);
            if slot >= P318_SHRP_SLOTS {
                continue;
            }
            let landed = if let Some(value) = write.snooped {
                Some(value)
            } else if P322_READ_ONLY_HERE.contains(&write.pc) || write.written == write.before {
                None
            } else {
                Some(write.written)
            };
            if let Some(value) = landed {
                out[array][slot] = value;
            }
        }
        out
    }
}

/// P323 工装：★在**当前板**上再走一帧——整族快照 ＋ 四十二枚写者 ＋ 十个结构点 ＋ 窥视。
fn p323_frame_now(m: &mut SemanticMachine, snoop: bool) -> P323Frame {
    arm_call(m, P319_UPDATES_ENTRY);
    let start = p323_capture(m);
    let mut last: Vec<u8> = start.iter().flatten().copied().collect();
    let mut probes: Vec<P323Probe> = Vec::new();
    let mut writes: Vec<P323Write> = Vec::new();
    let mut snoops: Vec<(u32, u16, usize, u8)> = Vec::new();
    let mut steps = 0u32;
    let mut reached = false;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P323_WATCH.contains(&pc) {
            probes.push(P323Probe {
                step: step_index,
                pc,
                a: m.cpu.a,
                x: m.cpu.x,
                y: m.cpu.y,
                cursor: m.peek(0x0085),
            });
        }
        if let Some((array, kind)) = p323_writer(pc) {
            let slot = m.cpu.x;
            let before =
                m.peek(P322_FAMILY_BASE + (array * P318_SHRP_SLOTS + usize::from(slot)) as u16);
            let source = P323_COPY_HEADS
                .iter()
                .find(|(head, old, _)| *head == pc && *old == array)
                .map(|(_, _, live)| {
                    m.peek(P322_FAMILY_BASE + (*live * P318_SHRP_SLOTS + usize::from(slot)) as u16)
                });
            writes.push(P323Write {
                step: step_index,
                pc,
                slot,
                cursor: m.peek(0x0085),
                before,
                written: kind.value(before, m.cpu.a, m.cpu.c),
                snooped: None,
                source,
            });
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P323 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
        if snoop {
            for (offset, prev) in last.iter_mut().enumerate() {
                let now = m.peek(P322_FAMILY_BASE + offset as u16);
                if now != *prev {
                    snoops.push((step_index, pc, offset, now));
                    *prev = now;
                }
            }
        }
    }
    assert!(reached, "P323：从 $427A 走 1,200,000 条指令也没回到返回桩");
    let end = p323_capture(m);
    for write in &mut writes {
        write.snooped = snoops
            .iter()
            .find(|(step, _, offset, _)| {
                *step == write.step
                    && *offset
                        == p323_writer(write.pc).expect("写者必有数组").0 * P318_SHRP_SLOTS
                            + usize::from(write.slot)
            })
            .map(|(_, _, _, value)| *value);
    }
    P323Frame {
        steps,
        snoop,
        start,
        end,
        writes,
        probes,
        snoops,
    }
}

/// P323 工装：一次连跑 `frames` 帧的实录（帧与帧之间不复位）。
struct P323Run {
    frames: Vec<P323Frame>,
}

/// P323 工装：复位、摆 flier、拆熔，★连走 `frames` 帧。
fn p323_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
    frames: usize,
    snoop: bool,
) -> P323Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let frames = (0..frames).map(|_| p323_frame_now(m, snoop)).collect();
    m.defuse_routines(was_fused);
    P323Run { frames }
}

/// P323 工装：一帧的**整族重放**累加器——两枚证人与两枚探针共用一份判据。
#[derive(Default)]
struct P323Tally {
    /// 吞下的帧数。
    frames: usize,
    /// ★★帧末 168 字节里重放**对不上**的格数（整族 12 条 × 14 槽全口径）。
    bad_replay: usize,
    /// ★帧末 != 帧初 的格数，按数组分列。
    changed: [usize; P322_FAMILY_ARRAYS],
    /// ★上面这些里帧内确有一笔该槽写者的格数。
    changed_attributed: [usize; P322_FAMILY_ARRAYS],
    /// ★帧内没有该槽写者＝重放归不上的格数（★应为 0）。
    changed_unexplained: [usize; P322_FAMILY_ARRAYS],
    /// ★帧内有写者但末值绕回帧初（破口没露出来）。
    changed_masked: [usize; P322_FAMILY_ARRAYS],
    /// ★拷贝头 STA 落笔的枚数（每帧每对应为 14）。
    copy_heads: usize,
    /// ★拷贝头写进去的值 != 同一刻配对 live 数组该槽的值。
    bad_copy_source: usize,
    /// ★[`P323_COPY_HEADS`] 记的 old 数组号与 [`p323_writer`] 对不上。
    bad_copy_target: usize,
    /// ★拷贝头写 `old_status` 时 `!= 0` 的枚数（下一枚 `BEQ` 因此放行运动段）。
    copied_live: usize,
    /// ★`old_status` 拷成 `0` 却仍然进了该槽运动段（`$5395` 到访）的次数——应为 0。
    bad_dead_slot_moved: usize,
    /// ★`old_status` 拷成非 `0` 却没进运动段的次数（该槽在拷贝之后才退役等，只许出现在
    /// 拷贝之后被 `$53F6` 写 `0` 的槽上）。
    live_but_no_motion: usize,
    /// ── 窥视侧 ──
    snoops: usize,
    /// 窥视到的 pc 不在四十二枚里。
    bad_snoop_unlisted: usize,
    /// 窥视到的偏移与该笔写者的目标槽对不上。
    bad_snoop_target: usize,
    /// 窥视到的写值与算式不符。
    bad_snoop_value: usize,
    /// ★窥视记到落地、但本帧的写者序列里没有这一笔——★四十二枚全盯之后应为 0
    /// （P322 那里这一项是 176/209，因为只盯了十条）。
    snoops_unrecorded: usize,
    no_landing_same: usize,
    no_landing_readonly: usize,
    bad_no_landing: usize,
    /// ★`add_shrapnel` 那批写者到访时游标 `[$85]` 恰好撞上自己的循环变元 `X` 的枚数
    /// （P322 数过：撞上是巧合，不是同一条游标）。
    add_slot_eq_cursor: usize,
    /// ★`update_shrapnel` 那批写者到访时 `X != [$85]` 的枚数——★应为 0。
    bad_update_slot_ne_cursor: usize,
    /// ★十个结构点里运动段那七个 `X != [$85]` 的次数——★应为 0。
    bad_probe_cursor: usize,
    /// 结构点里 spawn 那三个 `X == [$85]` 的次数（同样只是巧合）。
    add_probe_cursor_eq_x: usize,
    /// 四十二枚写者每帧到访／落地次数，键＝pc。
    visits: BTreeMap<u16, (usize, usize)>,
    lands: BTreeMap<u16, (usize, usize)>,
    /// ── spawn 的 ÷7 环 ──
    /// 数完的 spawn 段数（`$51CE` 起、`$5202` 收）。
    episodes: usize,
    /// `$5202` 没有配对的 `$51CE`（段头丢了）。
    bad_div_no_open: usize,
    /// 段里找不到 `$51FB` 判定（被除数取不到）。
    bad_div_no_entry: usize,
    /// ★INC 枚数 != 被除数 ÷ 7。
    bad_div_count: usize,
    /// ★段内 `xhi` 链断了（前一笔的写值 != 后一笔的原值，或首笔原值 != 段头写的）。
    bad_div_chain: usize,
    /// ★段末 `xhi` != `col_hi + 枚数`。
    bad_div_xhi: usize,
    /// ★`$5202` 写下的 != (被除数 mod 7) × 8。
    bad_div_xlo: usize,
    /// ★`$51FF`（三次 `ASL A` 的第一条）的 `A` != 被除数 mod 7。
    bad_div_remainder: usize,
    /// 每段 INC 枚数的分布。
    div_counts: BTreeMap<usize, usize>,
    /// 被除数取到的全部值（min/max 从它读）。
    div_entries: BTreeSet<u8>,
    /// 每段收下的 `xlo_x8` 取值集合大小与升序表。
    div_xlo: BTreeSet<u8>,
    /// ── 运动段的回绕 ──
    /// 数完的运动段（一枚 `$5395` 一段）。
    passes: usize,
    /// 段里找不到 `$5398`/`$539C`。
    bad_pass_probe: usize,
    /// ★`$53B0` 写下的 != 按 `$38` 回绕算出的位置。
    bad_wrap_value: usize,
    /// ★该段的 `xhi` 增减与走的分支不符。
    bad_wrap_delta: usize,
    /// ★`$53B3` 的 `A` != 进段时的 `xhi` + 该段的增减。
    bad_pass_xhi: usize,
    /// 一段里没有 `$53B0`（★只许是判退支）。
    bad_pass_no_store: usize,
    /// 三支分支计数：`stay`（和留在 `[0,$38)`）／`neg`（和为负 → 加 `$38`、`xhi −1`）／
    /// `over`（和 `>= $38` → 减 `$38`、`xhi +1`）。
    wrap_kinds: BTreeMap<&'static str, usize>,
    /// 每段 `xhi` 增减的分布。
    wrap_delta: BTreeMap<i32, usize>,
    /// 每段收下的 `xlo_x8` 与回绕前位置相等的格数（回绕没起作用）。
    wrap_same: usize,
}

impl P323Tally {
    /// P323 工装：吞下一帧——整族重放 ＋ 拷贝头 ＋ 窥视 ＋ ÷7 ＋ 回绕。
    fn absorb(&mut self, frame: &P323Frame) {
        self.frames += 1;
        self.absorb_cursors(frame);
        self.absorb_replay(frame);
        self.absorb_copy_heads(frame);
        if frame.snoop {
            self.absorb_snoops(frame);
            self.absorb_landings(frame);
        }
        let mut visit_hits: BTreeMap<u16, usize> = BTreeMap::new();
        let mut land_hits: BTreeMap<u16, usize> = BTreeMap::new();
        for write in &frame.writes {
            *visit_hits.entry(write.pc).or_default() += 1;
            if write.snooped.is_some() {
                *land_hits.entry(write.pc).or_default() += 1;
            }
        }
        for (pc, hits) in visit_hits {
            p322_bump(&mut self.visits, pc, hits);
        }
        for (pc, hits) in land_hits {
            p322_bump(&mut self.lands, pc, hits);
        }
        self.absorb_division(frame);
        self.absorb_wrap(frame);
    }

    /// 游标：★`update_shrapnel` 写的一定是游标那一枚，`add_shrapnel` 写的是它自己挑中的槽。
    fn absorb_cursors(&mut self, frame: &P323Frame) {
        for write in &frame.writes {
            match p322_routine_of(write.pc) {
                Some("add_shrapnel") if write.cursor == write.slot => {
                    self.add_slot_eq_cursor += 1;
                }
                Some("update_shrapnel") if write.cursor != write.slot => {
                    self.bad_update_slot_ne_cursor += 1;
                }
                _ => {}
            }
        }
        for probe in &frame.probes {
            if probe.pc >= 0x5367 {
                if probe.cursor != probe.x {
                    self.bad_probe_cursor += 1;
                }
            } else if probe.cursor == probe.x {
                self.add_probe_cursor_eq_x += 1;
            }
        }
    }

    /// 整族重放：帧末 168 字节逐格对 [`P323Frame::replay`]。
    fn absorb_replay(&mut self, frame: &P323Frame) {
        let replay = frame.replay();
        for array in 0..P322_FAMILY_ARRAYS {
            for slot in 0..P318_SHRP_SLOTS {
                if replay[array][slot] != frame.end[array][slot] {
                    self.bad_replay += 1;
                }
                let hits: Vec<&P323Write> = frame
                    .writes
                    .iter()
                    .filter(|write| {
                        p323_writer(write.pc).expect("写者必有表项").0 == array
                            && usize::from(write.slot) == slot
                    })
                    .collect();
                if frame.start[array][slot] != frame.end[array][slot] {
                    self.changed[array] += 1;
                    if hits.is_empty() {
                        self.changed_unexplained[array] += 1;
                    } else {
                        self.changed_attributed[array] += 1;
                    }
                } else if !hits.is_empty() {
                    self.changed_masked[array] += 1;
                }
            }
        }
    }

    /// 拷贝头：五对 `live → old` 逐枚验"抄的就是那一格 live"。
    fn absorb_copy_heads(&mut self, frame: &P323Frame) {
        for write in &frame.writes {
            let Some((_, old, _)) = P323_COPY_HEADS
                .iter()
                .find(|(head, _, _)| *head == write.pc)
            else {
                continue;
            };
            self.copy_heads += 1;
            if write.source != Some(write.written) {
                self.bad_copy_source += 1;
            }
            if p323_writer(write.pc).expect("拷贝头必是写者").0 != *old {
                self.bad_copy_target += 1;
            }
            if write.pc == 0x5390 {
                if write.written == 0 {
                    let moved = frame
                        .at(0x5395)
                        .iter()
                        .any(|probe| probe.x == write.slot && probe.step > write.step);
                    if moved {
                        self.bad_dead_slot_moved += 1;
                    }
                } else {
                    self.copied_live += 1;
                    let moved = frame
                        .at(0x5395)
                        .iter()
                        .any(|probe| probe.x == write.slot && probe.step > write.step);
                    if !moved {
                        self.live_but_no_motion += 1;
                    }
                }
            }
        }
    }

    /// 窥视的每一笔都要落进四十二枚写者与本帧实录。
    fn absorb_snoops(&mut self, frame: &P323Frame) {
        for (step, pc, offset, value) in &frame.snoops {
            self.snoops += 1;
            let Some((array, _)) = p323_writer(*pc) else {
                self.bad_snoop_unlisted += 1;
                continue;
            };
            let Some(write) = frame
                .writes
                .iter()
                .find(|mine| mine.step == *step && mine.pc == *pc)
            else {
                self.snoops_unrecorded += 1;
                continue;
            };
            if *offset != array * P318_SHRP_SLOTS + usize::from(write.slot) {
                self.bad_snoop_target += 1;
            }
            if write.snooped != Some(*value) || write.written != *value {
                self.bad_snoop_value += 1;
            }
        }
    }

    /// 到访却没让内存变样的：只许"写回同值"或四枚纯读 `ADC`。
    fn absorb_landings(&mut self, frame: &P323Frame) {
        for write in &frame.writes {
            if write.snooped.is_some() {
                continue;
            }
            if P322_READ_ONLY_HERE.contains(&write.pc) {
                self.no_landing_readonly += 1;
            } else if write.written == write.before {
                self.no_landing_same += 1;
            } else {
                self.bad_no_landing += 1;
            }
        }
    }

    /// ★spawn 的 ÷7：`$51CE`（`xhi ← shrp_col_hi`）开一段，段里的 `$51F6`/`$51FB`/`$51F8`
    /// 是"减掉一个 7、`xhi` 加一枚"，`$51FF` 收下余数，`$5202` 写 `xlo_x8 = 余数 × 8`。
    fn absorb_division(&mut self, frame: &P323Frame) {
        let mut open: BTreeMap<u8, usize> = BTreeMap::new();
        for (index, write) in frame.writes.iter().enumerate() {
            match write.pc {
                0x51CE => {
                    open.insert(write.slot, index);
                }
                0x5202 => {
                    let Some(head) = open.remove(&write.slot) else {
                        self.bad_div_no_open += 1;
                        continue;
                    };
                    self.episodes += 1;
                    let head_write = &frame.writes[head];
                    let incs: Vec<&P323Write> = frame
                        .writes
                        .iter()
                        .filter(|mine| {
                            mine.pc == 0x51F8
                                && mine.slot == write.slot
                                && mine.step > head_write.step
                                && mine.step < write.step
                        })
                        .collect();
                    let entry = frame.probes.iter().find(|probe| {
                        probe.pc == 0x51FB
                            && probe.x == write.slot
                            && probe.step > head_write.step
                            && probe.step < write.step
                    });
                    let Some(entry) = entry else {
                        self.bad_div_no_entry += 1;
                        continue;
                    };
                    let entry = usize::from(entry.a);
                    self.div_entries.insert(entry as u8);
                    *self.div_counts.entry(incs.len()).or_default() += 1;
                    if incs.len() != entry / 7 {
                        self.bad_div_count += 1;
                    }
                    let mut expect = u32::from(head_write.written);
                    for inc in &incs {
                        if u32::from(inc.before) != expect {
                            self.bad_div_chain += 1;
                        }
                        expect = u32::from(inc.written);
                    }
                    if expect != u32::from(head_write.written) + incs.len() as u32 {
                        self.bad_div_xhi += 1;
                    }
                    if write.written != ((entry % 7) * 8) as u8 {
                        self.bad_div_xlo += 1;
                    }
                    if let Some(shift) = frame.probes.iter().find(|probe| {
                        probe.pc == 0x51FF
                            && probe.x == write.slot
                            && probe.step > head_write.step
                            && probe.step < write.step
                    }) {
                        if usize::from(shift.a) != entry % 7 {
                            self.bad_div_remainder += 1;
                        }
                    } else {
                        self.bad_div_remainder += 1;
                    }
                    self.div_xlo.insert(write.written);
                }
                _ => {}
            }
        }
        self.bad_div_no_open += open.len();
    }

    /// ★运动段的回绕：`xlo_x8 += xvel`，和为负 ⇒ `+ $38` 且 `xhi − 1`；
    /// 和 `>= $38` ⇒ `− $38` 且 `xhi + 1`；否则原地不动。
    fn absorb_wrap(&mut self, frame: &P323Frame) {
        for start in frame.at(0x5395) {
            self.passes += 1;
            let slot = start.x;
            let found = |pc: u16| {
                frame
                    .probes
                    .iter()
                    .find(|probe| probe.pc == pc && probe.x == slot && probe.step >= start.step)
                    .map(|probe| (probe.step, probe.a))
            };
            let (Some((_, before)), Some((_, sum))) = (found(0x5398), found(0x539C)) else {
                self.bad_pass_probe += 1;
                continue;
            };
            let Some(store) = frame
                .writes
                .iter()
                .find(|write| write.pc == 0x53B0 && write.slot == slot && write.step >= start.step)
            else {
                self.bad_pass_no_store += 1;
                continue;
            };
            let (kind, want, delta) = if (sum as i8) < 0 {
                ("neg", sum.wrapping_add(0x38), -1)
            } else if sum >= 0x38 {
                ("over", sum.wrapping_sub(0x38), 1)
            } else {
                ("stay", sum, 0)
            };
            *self.wrap_kinds.entry(kind).or_default() += 1;
            if kind == "stay" && store.written == before {
                self.wrap_same += 1;
            }
            if store.written != want {
                self.bad_wrap_value += 1;
            }
            let mut change = 0i32;
            for pc in [0x53A1u16, 0x53AD] {
                change += frame
                    .writes
                    .iter()
                    .filter(|write| write.pc == pc && write.slot == slot && write.step > start.step)
                    .count() as i32
                    * if pc == 0x53A1 { -1 } else { 1 };
            }
            *self.wrap_delta.entry(change).or_default() += 1;
            if change != delta {
                self.bad_wrap_delta += 1;
            }
            let entered = frame
                .probes
                .iter()
                .rev()
                .find(|probe| probe.pc == 0x5367 && probe.x == slot && probe.step <= start.step)
                .map(|probe| i32::from(probe.y));
            let after = frame
                .probes
                .iter()
                .find(|probe| probe.pc == 0x53B6 && probe.x == slot && probe.step > store.step)
                .map(|probe| i32::from(probe.a));
            if let (Some(entered), Some(after)) = (entered, after) {
                if after != entered + change {
                    self.bad_pass_xhi += 1;
                }
            } else {
                self.bad_pass_xhi += 1;
            }
        }
    }
}

/// P323 探针 1：三块板连跑两帧、开逐条指令窥视——整族 168 字节的逐笔重放、拷贝头配对、
/// 四十二枚写者的到访／落地、÷7 与回绕的例外计数（要 `--ignored`）。
#[test]
#[ignore = "P323 probe: replay all 168 family bytes frame by frame on three boards"]
fn probe_p323_family_replay() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for (label, index) in [("cells[0]", 0usize), ("cells[1]", 1), ("cells[490]", 490)] {
        let run = p323_frames(&mut m, &state, &cells[index].fliers, 2, true);
        let mut tally = P323Tally::default();
        for frame in &run.frames {
            tally.absorb(frame);
        }
        println!(
            "── {label}：帧 1 {} 条 帧 2 {} 条",
            run.frames[0].steps, run.frames[1].steps
        );
        println!(
            "   重放破口={}｜拷贝头 {} 枚 source={} target={}",
            tally.bad_replay, tally.copy_heads, tally.bad_copy_source, tally.bad_copy_target
        );
        println!(
            "   拷贝后 status=0 却动了={}｜status!=0 却没动={}",
            tally.bad_dead_slot_moved, tally.live_but_no_motion
        );
        println!(
            "   游标：add 撞上 [$85] {} 枚／{} 点｜update 离开 [$85] {} 枚／{} 点",
            tally.add_slot_eq_cursor,
            tally.add_probe_cursor_eq_x,
            tally.bad_update_slot_ne_cursor,
            tally.bad_probe_cursor
        );
        println!(
            "   窥视 总={} 表外={} 未记={} 目标不符={} 值不符={}｜没落地 same={} 纯读={} 例外={}",
            tally.snoops,
            tally.bad_snoop_unlisted,
            tally.snoops_unrecorded,
            tally.bad_snoop_target,
            tally.bad_snoop_value,
            tally.no_landing_same,
            tally.no_landing_readonly,
            tally.bad_no_landing
        );
        println!("   逐条数组 变化／归因／归不上／绕回：");
        for (array, name) in P322_ARRAY_NAMES.iter().enumerate() {
            if tally.changed[array] == 0 && tally.changed_masked[array] == 0 {
                continue;
            }
            println!(
                "     {:<18} 变化 {:>3}  归因 {:>3}  归不上 {:>3}  绕回 {:>3}",
                name,
                tally.changed[array],
                tally.changed_attributed[array],
                tally.changed_unexplained[array],
                tally.changed_masked[array],
            );
        }
        println!(
            "   ÷7：段数={} 无头={} 无被除数={} 枚数错={} 链错={} xhi错={} xlo错={} 余数错={} 枚数分布={:?}",
            tally.episodes,
            tally.bad_div_no_open,
            tally.bad_div_no_entry,
            tally.bad_div_count,
            tally.bad_div_chain,
            tally.bad_div_xhi,
            tally.bad_div_xlo,
            tally.bad_div_remainder,
            tally.div_counts
        );
        println!(
            "   被除数集合={:?} 收下的 xlo_x8={:?}",
            tally.div_entries, tally.div_xlo
        );
        println!(
            "   回绕：段数={} 探针缺={} 无落笔={} 值错={} 增减错={} xhi错={} 分支={:?} 增减={:?} 原地={}",
            tally.passes,
            tally.bad_pass_probe,
            tally.bad_pass_no_store,
            tally.bad_wrap_value,
            tally.bad_wrap_delta,
            tally.bad_pass_xhi,
            tally.wrap_kinds,
            tally.wrap_delta,
            tally.wrap_same
        );
        println!("   四十二枚写者：到访(min..max) 落地(min..max)");
        for (pc, (lo, hi)) in &tally.visits {
            let (lolo, hihi) = tally.lands.get(pc).copied().unwrap_or((0, 0));
            let array = p323_writer(*pc).expect("到访者必在表内").0;
            println!(
                "     ${pc:04X} {:<16} {:<18} 到访 {lo:>3}..{hi:<3} 落地 {lolo:>3}..{hihi:<3}",
                p322_routine_of(*pc).unwrap_or("(不在表内例程)"),
                P322_ARRAY_NAMES[array],
            );
        }
    }
}

/// P323 探针 2：九百八十格两帧普查——整族重放、÷7 除法与运动段回绕的分布（要 `--ignored`；
/// ★不开逐条指令窥视，重放按"到访即落笔"记账）。
#[test]
#[ignore = "P323 probe: the ÷7 spawn division and the $38 wrap as a census over all 980 cells"]
fn probe_p323_division_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut tally = P323Tally::default();
    for cell in &cells {
        let run = p323_frames(&mut m, &state, &cell.fliers, 2, false);
        for frame in &run.frames {
            tally.absorb(frame);
        }
    }
    println!("── 帧数：{}", tally.frames);
    println!("   重放破口={}", tally.bad_replay);
    println!(
        "   游标：add 撞上 [$85] {} 枚／{} 点｜update 离开 [$85] {} 枚／{} 点",
        tally.add_slot_eq_cursor,
        tally.add_probe_cursor_eq_x,
        tally.bad_update_slot_ne_cursor,
        tally.bad_probe_cursor
    );
    println!(
        "   拷贝头={} source={} target={} status=0 却动了={} status!=0 却没动={}",
        tally.copy_heads,
        tally.bad_copy_source,
        tally.bad_copy_target,
        tally.bad_dead_slot_moved,
        tally.live_but_no_motion
    );
    println!("   逐条数组 变化／归因／归不上／绕回：");
    for (array, name) in P322_ARRAY_NAMES.iter().enumerate() {
        println!(
            "     {:<18} 变化 {:>6}  归因 {:>6}  归不上 {:>6}  绕回 {:>6}",
            name,
            tally.changed[array],
            tally.changed_attributed[array],
            tally.changed_unexplained[array],
            tally.changed_masked[array],
        );
    }
    println!(
        "   ÷7：段数={} 无头={} 无被除数={} 枚数错={} 链错={} xhi错={} xlo错={} 余数错={}",
        tally.episodes,
        tally.bad_div_no_open,
        tally.bad_div_no_entry,
        tally.bad_div_count,
        tally.bad_div_chain,
        tally.bad_div_xhi,
        tally.bad_div_xlo,
        tally.bad_div_remainder
    );
    println!("   每段 INC 枚数分布={:?}", tally.div_counts);
    let entries: Vec<u8> = tally.div_entries.iter().copied().collect();
    println!(
        "   被除数 {}..{}（{} 种）={:?}",
        entries.first().copied().unwrap_or(0),
        entries.last().copied().unwrap_or(0),
        entries.len(),
        entries
    );
    let xlo: Vec<u8> = tally.div_xlo.iter().copied().collect();
    println!("   spawn 收下的 xlo_x8（{} 种）={:?}", xlo.len(), xlo);
    println!(
        "   回绕：段数={} 探针缺={} 无落笔={} 值错={} 增减错={} xhi错={} 原地={} 分支={:?} 增减={:?}",
        tally.passes,
        tally.bad_pass_probe,
        tally.bad_pass_no_store,
        tally.bad_wrap_value,
        tally.bad_wrap_delta,
        tally.bad_pass_xhi,
        tally.wrap_same,
        tally.wrap_kinds,
        tally.wrap_delta
    );
    println!("   四十二枚写者：到访(min..max)");
    for (pc, (lo, hi)) in &tally.visits {
        let array = p323_writer(*pc).expect("到访者必在表内").0;
        println!(
            "     ${pc:04X} {:<16} {:<18} 到访 {lo:>4}..{hi:<4}",
            p322_routine_of(*pc).unwrap_or("(不在表内例程)"),
            P322_ARRAY_NAMES[array],
        );
    }
}

// ── P323 证人 ──

/// P323 证人一：★画循环末尾那五对相邻的 `LDA`/`STA` 把**五条 live 数组**抄进**五条
/// `old_` 数组**，配对一枚一枚钉死；★`add_shrapnel` 给一枚新弹片摆位置那一截是一台
/// **除以 7** 的机器（`xhi`＝商、`xlo_x8`＝余数 ×8）；★运动段按 `$38` 回绕，绕出一格
/// 就给 `xhi` 加／减一枚。判据全部取自 [`listing()]，不碰机器：
///
/// * ★拷贝头＝五条 `LDA abs,X`（`$5375`/`$537B`/`$5381`/`$5387`/`$538D`）紧跟五条
///   `STA abs,X`（`$5378`/`$537E`/`$5384`/`$538A`/`$5390`，★每条只差三个字节），
///   配对 `color→old_color`、`xlo_x8→old_xlo_x8`、`xhi→old_xhi`、`y→old_y`、
///   `status→old_status`——五条 live 是 `{0,1,3,5,6}`、五条 old 是 `{7,8,9,10,11}`，
///   两边各自不重不漏；★`xvel`/`yvel` **没有** old 副本（擦趟只按位置／颜色擦，速度不需要）；
/// * ★往 old 五条里写的字面指令只有这五枚加冷启那五枚（`$5D24`/`$5D2A`/`$5D38`/`$5D41`/
///   `$5D44`）——★除冷启那一圈，`old` 的唯一出处就是拷贝头；
/// * ★最后一条拷贝 `$5390 STA $58DC,X` 之后紧跟 `$5393 BEQ $53F9`：★这一枚 `STA` 置的
///   零标志就是那扇"死槽不进运动段"的门；
/// * ★÷7 环：`$51CB LDA $52E9`（listing 注作 `[shrp_col_hi]`）→ `$51CE STA $585E,X` 先把
///   `xhi` 摆成商的高位，环体 `$51F6 SBC #$07` ＋ `$51F8 INC $585E,X`，判定 `$51FB CMP #$07`
///   ＋ `$51FD BCS $51F6`（★回跳目标就是环体首址）⇒ ★每减掉一个 7、`xhi` 恰好加一枚；
///   收工时 `$51FF`/`$5200`/`$5201` 三条 `ASL A`（★×8）再 `$5202 STA $5850,X`
///   ⇒ ★`xlo_x8` 只能是 `{0,8,16,24,32,40,48}` 七枚之一；
/// * ★回绕：`$5395 LDA $5850,X` → `$5398 CLC` → `$5399 ADC $586C,X`（`+ xvel`）→
///   `$539C BPL $53A7`；负支 `$539E CLC`＋`$539F ADC #$38`＋`$53A1 DEC $585E,X`；
///   非负支 `$53A7 CMP #$38`＋`$53A9 BCC $53B0`＋`$53AB SBC #$38`＋`$53AD INC $585E,X`；
///   两支汇到 `$53B0 STA $5850,X` ⇒ ★模数 `$38`（＝56＝7×8）与 `xhi` 的 ∓1 成对出现；
/// * ★判退：`$53B3 LDA $585E,X`＋`$53B6 BMI $53F4`＋`$53B8 BEQ $53F4`＋`$53BA CMP #$26`＋
///   `$53BC BCS $53F4` ⇒ ★`xhi` 只有落在 `[1, $25]` 才留下，否则走 `$53F4 LDA #$00` →
///   `$53F6 STA $5896,X` 退役；
/// * ★[`p323_writer`] 那四十二枚与 [`P322_LISTING_WRITERS`] 逐枚同表（同 pc、同数组号、
///   助记符与算式对得上），且 [`p322_writer`] 是它的真子集。
#[test]
fn the_copy_head_pairs_five_live_arrays_and_the_spawn_divides_the_column_by_seven() {
    let l = listing();
    // ── ① 拷贝头：五条 LDA 紧跟五条 STA，配对一枚一枚钉死 ──
    let mut live_arrays: BTreeSet<usize> = BTreeSet::new();
    let mut old_arrays: BTreeSet<usize> = BTreeSet::new();
    for (head, old, live) in P323_COPY_HEADS {
        let sta = l.at(head, "P323 证人一：拷贝头 STA");
        let lda = l.at(head - 3, "P323 证人一：拷贝头 LDA");
        assert_eq!(sta.mnemonic, "STA", "★${head:04X} 必须是 STA");
        assert_eq!(lda.mnemonic, "LDA", "★${:04X} 必须是 LDA", head - 3);
        let sta_addr = p322_operand_addr(&sta.operand).expect("拷贝头 STA 有绝对操作数");
        let lda_addr = p322_operand_addr(&lda.operand).expect("拷贝头 LDA 有绝对操作数");
        let (old_array, old_slot) = p322_slot_of(sta_addr).expect("STA 落在族内");
        let (live_array, live_slot) = p322_slot_of(lda_addr).expect("LDA 落在族内");
        assert_eq!(
            (old_array, live_array),
            (old, live),
            "★${head:04X} 这一对配对不符"
        );
        assert_eq!(
            old_slot, live_slot,
            "★拷贝头抄的是同一槽：{old} 号槽 {old_slot} vs {live} 号槽 {live_slot}"
        );
        live_arrays.insert(live_array);
        old_arrays.insert(old_array);
    }
    assert_eq!(
        live_arrays,
        [0usize, 1, 3, 5, 6].into_iter().collect::<BTreeSet<_>>(),
        "★被抄的五条 live：xlo_x8/xhi/y/status/color——★xvel/yvel 没有 old 副本"
    );
    assert_eq!(
        old_arrays,
        [7usize, 8, 9, 10, 11].into_iter().collect::<BTreeSet<_>>(),
        "★抄进去的五条 old"
    );
    let mut old_writers: Vec<u16> = P322_LISTING_WRITERS
        .iter()
        .filter(|(_, array, _)| *array >= 7)
        .map(|(pc, _, _)| *pc)
        .collect();
    old_writers.sort_unstable();
    assert_eq!(
        old_writers,
        vec![0x5378u16, 0x537E, 0x5384, 0x538A, 0x5390, 0x5D24, 0x5D2A, 0x5D38, 0x5D41, 0x5D44],
        "★往 old 五条里写的字面指令只有拷贝头五枚＋冷启五枚"
    );
    assert!(
        l.at(0x5393, "P323 证人一：死槽门").is("BEQ", "$53F9"),
        "★`$5390 STA old_status` 的零标志直接喂给 `$5393 BEQ $53F9`"
    );
    // ── ② ÷7 环 ──
    let seed = l.at(0x51CB, "P323 证人一：商的初值");
    assert!(
        seed.is("LDA", "$52E9") && seed.expands("shrp_col_hi", 0x52E9),
        "★`$51CB` 读的是 listing 注作 `shrp_col_hi` 的那枚：{seed:?}"
    );
    for (pc, mnemonic, operand) in [
        (0x51CE, "STA", "$585E,X"),
        (0x51F6, "SBC", "#$07"),
        (0x51F8, "INC", "$585E,X"),
        (0x51FB, "CMP", "#$07"),
        (0x51FD, "BCS", "$51F6"),
        (0x51FF, "ASL", "A"),
        (0x5200, "ASL", "A"),
        (0x5201, "ASL", "A"),
        (0x5202, "STA", "$5850,X"),
    ] {
        let line = l.at(pc, "P323 证人一：÷7 环");
        assert!(
            line.is(mnemonic, operand),
            "★÷7 环的 ${pc:04X} 应当是 `{mnemonic} {operand}`，实际 {line:?}"
        );
    }
    assert_eq!(
        p322_writer(0x51F8).map(|(array, _)| array),
        Some(1),
        "★环里唯一改内存的那枚写的是 shrp_xhi"
    );
    // ── ③ 运动段的 $38 回绕 ──
    for (pc, mnemonic, operand) in [
        (0x5395, "LDA", "$5850,X"),
        (0x5398, "CLC", ""),
        (0x5399, "ADC", "$586C,X"),
        (0x539C, "BPL", "$53A7"),
        (0x539E, "CLC", ""),
        (0x539F, "ADC", "#$38"),
        (0x53A1, "DEC", "$585E,X"),
        (0x53A4, "JMP", "$53B0"),
        (0x53A7, "CMP", "#$38"),
        (0x53A9, "BCC", "$53B0"),
        (0x53AB, "SBC", "#$38"),
        (0x53AD, "INC", "$585E,X"),
        (0x53B0, "STA", "$5850,X"),
    ] {
        let line = l.at(pc, "P323 证人一：回绕");
        assert!(
            line.is(mnemonic, operand),
            "★回绕那截的 ${pc:04X} 应当是 `{mnemonic} {operand}`，实际 {line:?}"
        );
    }
    // ── ④ 判退窗口 ──
    for (pc, mnemonic, operand) in [
        (0x53B3, "LDA", "$585E,X"),
        (0x53B6, "BMI", "$53F4"),
        (0x53B8, "BEQ", "$53F4"),
        (0x53BA, "CMP", "#$26"),
        (0x53BC, "BCS", "$53F4"),
        (0x53F4, "LDA", "#$00"),
        (0x53F6, "STA", "$5896,X"),
    ] {
        let line = l.at(pc, "P323 证人一：判退");
        assert!(
            line.is(mnemonic, operand),
            "★判退那截的 ${pc:04X} 应当是 `{mnemonic} {operand}`，实际 {line:?}"
        );
    }
    // ── ⑤ 四十二枚表：p323 ↔ P322_LISTING_WRITERS ↔ p322_writer ──
    let kind_of = |mnemonic: &str| match mnemonic {
        "STA" => P323Kind::Store,
        "INC" => P323Kind::Inc,
        "DEC" => P323Kind::Dec,
        "ADC" => P323Kind::Adc,
        "ASL" => P323Kind::Asl,
        other => panic!("★没给 {other} 定过算式"),
    };
    let mut covered = 0usize;
    for (pc, array, mnemonic) in P322_LISTING_WRITERS {
        let (mine, kind) = p323_writer(pc).unwrap_or_else(|| panic!("★${pc:04X} 不在表里"));
        assert_eq!(mine, array, "★${pc:04X} 的数组号两表不符");
        assert_eq!(
            kind,
            kind_of(mnemonic),
            "★${pc:04X} `{mnemonic}` 的算式应当是 {kind:?}"
        );
        covered += 1;
    }
    assert_eq!(covered, 42, "★四十二枚逐枚同表");
    let mut extra = 0usize;
    for pc in 0x5000u16..0x5F00 {
        if let Some((array, kind)) = p322_writer(pc) {
            let (mine, mine_kind) = p323_writer(pc).expect("★p322_writer 必是 p323_writer 的子集");
            assert_eq!(mine, array, "★${pc:04X} 两表数组号不符");
            assert_eq!(
                (mine_kind, pc),
                (
                    match kind {
                        P322Kind::Store => P323Kind::Store,
                        P322Kind::Inc => P323Kind::Inc,
                        P322Kind::Dec => P323Kind::Dec,
                        P322Kind::Adc => P323Kind::Adc,
                    },
                    pc
                ),
                "★${pc:04X} 两表算式不符"
            );
        }
        if p323_writer(pc).is_some() {
            extra += 1;
        }
    }
    assert_eq!(extra, 42, "★整页扫下来也只有这四十二枚");
    for (head, old, _) in P323_COPY_HEADS {
        assert_eq!(
            p323_writer(head),
            Some((old, P323Kind::Store)),
            "★拷贝头 ${head:04X} 在表里必须是 old {old} 号的 Store"
        );
    }
}

/// P323 证人二：★三块板各连跑两帧、开逐条指令窥视——★帧末那 168 字节逐格等于把帧内
/// 四十二枚写者的序列重放在帧初快照上（[`P323Frame::replay`] 的落人口径：窥视记到＝落地、
/// [`P322_READ_ONLY_HERE`] 那四枚纯读、写回同值＝没改）。判据与实数全取自
/// `probe_p323_family_replay`：
///
/// * ★重放破口 `0`——★含 P322 只盯五条时没查的 `xlo_x8`/`xhi`/`xvel`/`yvel`/`old_xlo_x8`/
///   `old_xhi` 六条，`changed_unexplained` 十二条全 `0`；
/// * ★拷贝头两帧 140 枚，每枚抄的都是配对 live 数组同一槽（`bad_copy_source`/`bad_copy_target`
///   `0`）；★`$5390` 把 `old_status` 抄成 `0` 的槽下一枚 `$5393 BEQ $53F9` 一律挡在运动段外
///   （`bad_dead_slot_moved` `0`），抄成非 `0` 的一律进了运动段（`live_but_no_motion` `0`）；
/// * ★★窥视记到的落地写没有一枚在那四十二枚之外（`snoops_unrecorded` `0`）——P322 只盯十枚时
///   这一项是 176/176/209，四十二枚全盯之后归零；到访却没落地的只许是同值或四枚纯读 `ADC`；
/// * ★游标 `[$85]` 只属于 `update_shrapnel`：它的每一枚写者、运动段那七个结构点全都落在
///   `[$85]` 上；`add_shrapnel` 的循环变元 `X` 在两帧里★一次都没撞上 `[$85]`；
/// * ★÷7 环在 `cells[0]`/`cells[1]` 上★一枚都没到访（段数 `0`，`$51CE`/`$51F8`/`$5202`
///   全空＝这两帧根本没有 spawn）；`cells[490]` 走命中支、两帧 spawn 十二段，★每段的 INC
///   枚数＝被除数 ÷ 7、`xlo_x8`＝余数 × 8、`xhi` 链逐枚相接；
/// * ★回绕 28/28/27 段全按 `$38` 的闭式，`xhi` 的 ∓1 与所走分支逐枚相符。
#[test]
fn every_byte_of_the_family_replays_from_the_forty_two_writers_on_three_boards() {
    struct Want {
        label: &'static str,
        index: usize,
        steps: [u32; 2],
        changed: [usize; P322_FAMILY_ARRAYS],
        masked: [usize; P322_FAMILY_ARRAYS],
        snoops: usize,
        same: usize,
        readonly: usize,
        episodes: usize,
        div_counts: Vec<(usize, usize)>,
        div_entries: Vec<u8>,
        div_xlo: Vec<u8>,
        passes: usize,
        wrap_kinds: Vec<(&'static str, usize)>,
        wrap_delta: Vec<(i32, usize)>,
        wrap_same: usize,
        visits: Vec<(u16, usize, usize)>,
        lands: Vec<(u16, usize, usize)>,
    }
    let empty_boards = || {
        // cells[0] 与 cells[1]：两帧的 tallies 除指令条数外逐枚相同
        (
            [28, 4, 0, 24, 28, 0, 0, 24, 15, 25, 14, 14],
            [0, 0, 28, 4, 0, 0, 0, 4, 13, 3, 14, 14],
        )
    };
    let empty_visits = || {
        (
            vec![
                (0x5378u16, 14usize, 14usize),
                (0x537E, 14, 14),
                (0x5384, 14, 14),
                (0x538A, 14, 14),
                (0x5390, 14, 14),
                (0x5399, 14, 14),
                (0x53A1, 1, 1),
                (0x53AD, 2, 2),
                (0x53B0, 14, 14),
                (0x53C6, 14, 14),
                (0x53C9, 14, 14),
                (0x53DA, 14, 14),
                (0x53DD, 14, 14),
            ],
            vec![
                (0x5378u16, 14usize, 14usize),
                (0x537E, 10, 14),
                (0x5384, 1, 14),
                (0x538A, 11, 14),
                (0x5390, 14, 14),
                (0x53A1, 1, 1),
                (0x53AD, 2, 2),
                (0x53B0, 14, 14),
                (0x53C6, 14, 14),
                (0x53C9, 14, 14),
                (0x53DD, 11, 13),
            ],
        )
    };
    let (quiet_changed, quiet_masked) = empty_boards();
    let (quiet_visits, quiet_lands) = empty_visits();
    let wants = [
        Want {
            label: "cells[0]",
            index: 0,
            steps: [11764, 11610],
            changed: quiet_changed,
            masked: quiet_masked,
            snoops: 204,
            same: 52,
            readonly: 56,
            episodes: 0,
            div_counts: vec![],
            div_entries: vec![],
            div_xlo: vec![],
            passes: 28,
            wrap_kinds: vec![("neg", 2), ("over", 2), ("stay", 24)],
            wrap_delta: vec![(-1, 2), (0, 24), (1, 2)],
            wrap_same: 0,
            visits: quiet_visits.clone(),
            lands: quiet_lands.clone(),
        },
        Want {
            label: "cells[1]",
            index: 1,
            steps: [11764, 11675],
            changed: quiet_changed,
            masked: quiet_masked,
            snoops: 204,
            same: 52,
            readonly: 56,
            episodes: 0,
            div_counts: vec![],
            div_entries: vec![],
            div_xlo: vec![],
            passes: 28,
            wrap_kinds: vec![("neg", 2), ("over", 2), ("stay", 24)],
            wrap_delta: vec![(-1, 2), (0, 24), (1, 2)],
            wrap_same: 0,
            visits: quiet_visits,
            lands: quiet_lands,
        },
        Want {
            label: "cells[490]",
            index: 490,
            steps: [13565, 11766],
            changed: [26, 11, 12, 23, 27, 11, 12, 23, 15, 24, 15, 14],
            masked: [1, 1, 15, 4, 0, 1, 0, 5, 13, 4, 13, 14],
            snoops: 286,
            same: 88,
            readonly: 77,
            episodes: 12,
            div_counts: vec![(0, 4), (1, 7), (2, 1)],
            div_entries: vec![0, 2, 4, 6, 7, 9, 10, 11, 13, 14],
            div_xlo: vec![0, 16, 24, 32, 48],
            passes: 27,
            wrap_kinds: vec![("neg", 1), ("stay", 26)],
            wrap_delta: vec![(-1, 1), (0, 26)],
            wrap_same: 2,
            visits: vec![
                (0x51A0u16, 12usize, 12usize),
                (0x51AA, 12, 12),
                (0x51BB, 12, 12),
                (0x51CE, 12, 12),
                (0x51EB, 5, 5),
                (0x51F8, 9, 9),
                (0x5202, 12, 12),
                (0x521E, 5, 5),
                (0x5226, 12, 12),
                (0x522D, 12, 12),
                (0x5230, 12, 12),
                (0x5237, 12, 12),
                (0x523A, 12, 12),
                (0x5257, 12, 12),
                (0x5378, 14, 14),
                (0x537E, 14, 14),
                (0x5384, 14, 14),
                (0x538A, 14, 14),
                (0x5390, 14, 14),
                (0x5399, 13, 14),
                (0x53A1, 1, 1),
                (0x53B0, 13, 14),
                (0x53C6, 13, 13),
                (0x53C9, 13, 13),
                (0x53DA, 13, 13),
                (0x53DD, 13, 13),
                (0x53F6, 1, 1),
            ],
            lands: vec![
                (0x51A0u16, 11usize, 11usize),
                (0x51AA, 12, 12),
                (0x51BB, 10, 10),
                (0x51CE, 10, 10),
                (0x51EB, 4, 4),
                (0x51F8, 9, 9),
                (0x5202, 11, 11),
                (0x521E, 4, 4),
                (0x5226, 12, 12),
                (0x5257, 12, 12),
                (0x5378, 14, 14),
                (0x537E, 10, 13),
                (0x5384, 1, 14),
                (0x538A, 10, 14),
                (0x5390, 1, 14),
                (0x53A1, 1, 1),
                (0x53B0, 12, 13),
                (0x53C6, 13, 13),
                (0x53C9, 13, 13),
                (0x53DD, 10, 11),
                (0x53F6, 1, 1),
            ],
        },
    ];
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    for want in wants {
        let run = p323_frames(&mut m, &state, &cells[want.index].fliers, 2, true);
        assert_eq!(run.frames.len(), 2, "★连跑两帧不复位");
        assert_eq!(
            [run.frames[0].steps, run.frames[1].steps],
            want.steps,
            "★{}：两帧的指令条数",
            want.label
        );
        for (number, frame) in run.frames.iter().enumerate() {
            assert_eq!(
                frame.replay(),
                frame.end,
                "★★{} 帧 {}：帧末 168 字节逐格等于四十二枚写者的重放",
                want.label,
                number + 1
            );
        }
        if want.episodes == 0 {
            for frame in &run.frames {
                assert!(
                    frame.writes_at(0x51CE).is_empty()
                        && frame.writes_at(0x51F8).is_empty()
                        && frame.writes_at(0x5202).is_empty(),
                    "★{}：这两帧根本没有 spawn——÷7 那三枚一枚都没到访",
                    want.label
                );
            }
        }
        let mut tally = P323Tally::default();
        for frame in &run.frames {
            tally.absorb(frame);
        }
        assert_eq!(tally.bad_replay, 0, "★{}：整族重放逐格全等", want.label);
        assert_eq!(
            (
                tally.copy_heads,
                tally.bad_copy_source,
                tally.bad_copy_target
            ),
            (140, 0, 0),
            "★{}：两帧 × 五枚拷贝头 × 14 槽；每枚抄的都是配对 live 数组那一格",
            want.label
        );
        assert_eq!(
            (tally.bad_dead_slot_moved, tally.live_but_no_motion),
            (0, 0),
            "★{}：$5390 抄下的 old_status 就是运动段那扇门",
            want.label
        );
        assert_eq!(
            (
                tally.snoops,
                tally.bad_snoop_unlisted,
                tally.snoops_unrecorded,
                tally.bad_snoop_target,
                tally.bad_snoop_value
            ),
            (want.snoops, 0, 0, 0, 0),
            "★{}：窥视记到的落地写全在四十二枚里（★P322 只盯十枚时未记项是 176/176/209）",
            want.label
        );
        assert_eq!(
            (
                tally.no_landing_same,
                tally.no_landing_readonly,
                tally.bad_no_landing
            ),
            (want.same, want.readonly, 0),
            "★{}：到访却没落地只许是同值或四枚纯读 ADC",
            want.label
        );
        assert_eq!(
            (
                tally.add_slot_eq_cursor,
                tally.add_probe_cursor_eq_x,
                tally.bad_update_slot_ne_cursor,
                tally.bad_probe_cursor
            ),
            (0, 0, 0, 0),
            "★{}：游标 [$85] 只属于 update_shrapnel——add 的循环变元一次都没撞上它",
            want.label
        );
        assert_eq!(
            tally.changed, want.changed,
            "★{}：逐条数组帧末≠帧初的格数",
            want.label
        );
        assert_eq!(
            tally.changed_attributed, want.changed,
            "★★{}：变化的每一格都归得上一笔该槽写者",
            want.label
        );
        assert_eq!(
            tally.changed_unexplained, [0usize; P322_FAMILY_ARRAYS],
            "★★{}：归不上的格子十二条数组一条都没有",
            want.label
        );
        assert_eq!(
            tally.changed_masked, want.masked,
            "★{}：有写者但末值绕回帧初（同值盖住）的格数",
            want.label
        );
        assert_eq!(
            (
                tally.episodes,
                tally.bad_div_no_open,
                tally.bad_div_no_entry,
                tally.bad_div_count,
                tally.bad_div_chain,
                tally.bad_div_xhi,
                tally.bad_div_xlo,
                tally.bad_div_remainder
            ),
            (want.episodes, 0, 0, 0, 0, 0, 0, 0),
            "★★{}：spawn 那一截就是除以 7——INC 枚数=商、xlo_x8=余数×8、xhi 链逐枚相接",
            want.label
        );
        let counts: Vec<(usize, usize)> = tally.div_counts.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(
            counts, want.div_counts,
            "★{}：每段 INC 枚数的分布",
            want.label
        );
        let entries: Vec<u8> = tally.div_entries.iter().copied().collect();
        assert_eq!(
            entries, want.div_entries,
            "★{}：被除数取到的全部值",
            want.label
        );
        let xlo: Vec<u8> = tally.div_xlo.iter().copied().collect();
        assert_eq!(
            xlo, want.div_xlo,
            "★{}：$5202 收下的 xlo_x8 只能是 8 的倍数、余数最大 6",
            want.label
        );
        assert_eq!(
            (
                tally.passes,
                tally.bad_pass_probe,
                tally.bad_pass_no_store,
                tally.bad_wrap_value,
                tally.bad_wrap_delta,
                tally.bad_pass_xhi
            ),
            (want.passes, 0, 0, 0, 0, 0),
            "★★{}：运动段按 $38 回绕的闭式",
            want.label
        );
        let kinds: Vec<(&'static str, usize)> =
            tally.wrap_kinds.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(kinds, want.wrap_kinds, "★{}：三支分支的计数", want.label);
        let deltas: Vec<(i32, usize)> = tally.wrap_delta.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(
            deltas, want.wrap_delta,
            "★{}：xhi 的增减与所走分支逐枚相符",
            want.label
        );
        assert_eq!(
            tally.wrap_same, want.wrap_same,
            "★{}：原地且值未变的段数",
            want.label
        );
        let visits: Vec<(u16, usize, usize)> = tally
            .visits
            .iter()
            .map(|(pc, (lo, hi))| (*pc, *lo, *hi))
            .collect();
        assert_eq!(
            visits, want.visits,
            "★{}：这两帧真正到访过的写者与每帧次数区间",
            want.label
        );
        let lands: Vec<(u16, usize, usize)> = tally
            .lands
            .iter()
            .map(|(pc, (lo, hi))| (*pc, *lo, *hi))
            .collect();
        assert_eq!(
            lands, want.lands,
            "★{}：真正落地的写者与每帧次数区间（★纯读那四枚不在这里）",
            want.label
        );
    }
}

/// P323 证人三：★九百八十格 × 两帧＝1,960 帧的普查——★整族 168 字节逐笔重放、spawn 的
/// ÷7 除法、运动段的 `$38` 回绕三件事在★全部 329,280 格字节上没有一枚例外。实数全取自
/// `probe_p323_division_census_over_cells`（★不开逐条指令窥视，落人口径＝"到访即落笔、
/// 同值与四枚纯读 `ADC` 不算改"）：
///
/// * ★重放破口 `0`、`changed_unexplained` 十二条全 `0`——★P322 没盯的六条数组一并收口；
/// * ★拷贝头 137,200 枚（＝1,960 帧 × 70）抄的来源／目标零破口，`$5390` 那扇门零破口；
/// * ★÷7 段数 4,396：每段 INC 枚数＝被除数 ÷ 7、`xhi` ＝段头值 + 枚数、
///   `xlo_x8` ＝(被除数 mod 7) × 8、`$51FF` 的 `A` ＝余数，七项破口全 `0`；
///   ★被除数只取到 43 种（`0..20` 与 `25..46`，★`21`～`24` 一次都没出现），
///   `$5202` 收下的 `xlo_x8` 恰为 `{0,8,16,24,32,40,48}` 七枚；
/// * ★回绕 27,209 段：`{neg 1,620｜over 1,585｜stay 24,004}` 与 `xhi` 的 `{-1｜0｜+1}`
///   逐项相等（★每段一枚），原地且值未变 694 段；
/// * ★`$51F8`（环里唯一改内存的那枚）每帧到访 `9..68` 次——P322 只数到上限 68，
///   本批逐次归因到了槽。
#[test]
fn the_spawn_division_by_seven_and_the_wrap_by_fifty_six_hold_on_all_nine_hundred_eighty_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let mut tally = P323Tally::default();
    for cell in &cells {
        let run = p323_frames(&mut m, &state, &cell.fliers, 2, false);
        for frame in &run.frames {
            tally.absorb(frame);
        }
    }
    assert_eq!(tally.frames, 1960, "★980 格 × 2 帧");
    assert_eq!(
        tally.bad_replay, 0,
        "★★329,280 格字节（12 条 × 14 槽 × 1,960 帧）逐格重放全等"
    );
    assert_eq!(
        (
            tally.copy_heads,
            tally.bad_copy_source,
            tally.bad_copy_target
        ),
        (137_200, 0, 0),
        "★1,960 帧 × 五枚拷贝头 × 14 槽，抄的全是配对那一格"
    );
    assert_eq!(
        (tally.bad_dead_slot_moved, tally.live_but_no_motion),
        (0, 0),
        "★$5390 抄下的 old_status 与运动段的进出在全 980 格上也是同一扇门"
    );
    assert_eq!(
        (
            tally.add_slot_eq_cursor,
            tally.add_probe_cursor_eq_x,
            tally.bad_update_slot_ne_cursor,
            tally.bad_probe_cursor
        ),
        (0, 0, 0, 0),
        "★游标 [$85] 只属于 update_shrapnel：980 格里 add 的循环变元一次都没撞上它"
    );
    assert_eq!(
        tally.changed,
        [26912, 6430, 4280, 23027, 27093, 3817, 4280, 23368, 15821, 24499, 15111, 15228],
        "★逐条数组帧末≠帧初的格数"
    );
    assert_eq!(
        tally.changed_attributed,
        [26912, 6430, 4280, 23027, 27093, 3817, 4280, 23368, 15821, 24499, 15111, 15228],
        "★★变化的每一格都归得上一笔该槽写者"
    );
    assert_eq!(
        tally.changed_unexplained, [0usize; P322_FAMILY_ARRAYS],
        "★★归不上的格子十二条数组一条都没有（★含 P322 没盯的六条）"
    );
    assert_eq!(
        tally.changed_masked,
        [297, 698, 22929, 4066, 0, 579, 0, 4072, 11619, 2941, 12329, 12212],
        "★有写者但末值绕回帧初（同值盖住）的格数是另一本账"
    );
    assert_eq!(
        (
            tally.episodes,
            tally.bad_div_no_open,
            tally.bad_div_no_entry,
            tally.bad_div_count,
            tally.bad_div_chain,
            tally.bad_div_xhi,
            tally.bad_div_xlo,
            tally.bad_div_remainder
        ),
        (4396, 0, 0, 0, 0, 0, 0, 0),
        "★★4,396 段 spawn：INC 枚数=被除数÷7、xhi=段头+枚数、xlo_x8=余数×8、A=余数"
    );
    let want_counts: BTreeMap<usize, usize> = [
        (0usize, 529usize),
        (1, 1292),
        (2, 951),
        (3, 120),
        (4, 795),
        (5, 547),
        (6, 162),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.div_counts, want_counts,
        "★每段 INC 枚数只有 0..=6 七种（商的上界），合计 4,396 段"
    );
    assert_eq!(
        tally.div_counts.values().sum::<usize>(),
        tally.episodes,
        "★每段都被数到了一次"
    );
    let entries: Vec<u8> = tally.div_entries.iter().copied().collect();
    let want_entries: Vec<u8> = (0u8..=20).chain(25u8..=46).collect();
    assert_eq!(
        entries, want_entries,
        "★★被除数只有 43 种：0..20 与 25..46（★21～24 一次都没出现）"
    );
    let xlo: Vec<u8> = tally.div_xlo.iter().copied().collect();
    assert_eq!(
        xlo,
        vec![0u8, 8, 16, 24, 32, 40, 48],
        "★★$5202 收下的 xlo_x8 恰为余数 ×8 的七枚"
    );
    assert_eq!(
        (
            tally.passes,
            tally.bad_pass_probe,
            tally.bad_pass_no_store,
            tally.bad_wrap_value,
            tally.bad_wrap_delta,
            tally.bad_pass_xhi
        ),
        (27209, 0, 0, 0, 0, 0),
        "★★27,209 段运动：和为负 ⇒ +$38 且 xhi−1；和 >= $38 ⇒ −$38 且 xhi+1；否则原地"
    );
    let want_kinds: BTreeMap<&'static str, usize> =
        [("neg", 1620usize), ("over", 1585), ("stay", 24004)]
            .into_iter()
            .collect();
    assert_eq!(tally.wrap_kinds, want_kinds, "★三支分支的计数");
    let want_delta: BTreeMap<i32, usize> = [(-1i32, 1620usize), (0, 24004), (1, 1585)]
        .into_iter()
        .collect();
    assert_eq!(
        tally.wrap_delta, want_delta,
        "★★xhi 的增减分布与分支计数逐项相等——绕一列正好一枚"
    );
    assert_eq!(tally.wrap_same, 694, "★原地且值未变的段数");
    let want_visits: BTreeMap<u16, (usize, usize)> = [
        (0x51A0u16, (12usize, 14usize)),
        (0x51AA, (12, 14)),
        (0x51BB, (12, 14)),
        (0x51CE, (12, 14)),
        (0x51EB, (5, 8)),
        (0x51F8, (9, 68)),
        (0x5202, (12, 14)),
        (0x521E, (5, 7)),
        (0x5226, (12, 14)),
        (0x522D, (12, 14)),
        (0x5230, (12, 14)),
        (0x5237, (12, 14)),
        (0x523A, (12, 14)),
        (0x5257, (12, 14)),
        (0x5378, (14, 14)),
        (0x537E, (14, 14)),
        (0x5384, (14, 14)),
        (0x538A, (14, 14)),
        (0x5390, (14, 14)),
        (0x5399, (13, 14)),
        (0x53A1, (1, 2)),
        (0x53AD, (1, 2)),
        (0x53B0, (13, 14)),
        (0x53C6, (13, 14)),
        (0x53C9, (13, 14)),
        (0x53DA, (13, 14)),
        (0x53DD, (13, 14)),
        (0x53F6, (1, 1)),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.visits, want_visits,
        "★28 枚到访过的写者（★冷启那十一枚不在帧内）的每帧次数区间"
    );
    assert_eq!(
        tally.snoops, 0,
        "★普查不开逐条指令窥视——这一本账全靠四十二枚写者的重放"
    );
}

// ── P324 工装：★被除数的出处（P323 排队 (18)′）──

/// P324 工装：ROM 里按 `shrp_type` 取的两张工具表基址——`shrp_xpos_mask`（`$52C6`，
/// listing 注作"碎片 X 位置掩码"）与 `shrp_xpos_half`（`$52CB`，"碎片 X 半格偏移"）。
/// ★表值一律现抄 ROM，不在工装里硬码。
const P324_XPOS_MASK: u16 = 0x52C6;
const P324_XPOS_HALF: u16 = 0x52CB;
/// P324 工装：`$51DB`/`$51DE` 用的那两张表各五枚（★`Y`＝`shrp_type`）。
const P324_TYPES: usize = 5;

/// P324 工装：出处链上的三个结构点（★采的是**执行前**的状态）：
/// * `$51CB LDA $52E9`——`shrp_col_hi` 还没取进 `A`，但 `$52E2/$52E8/$52E9` 三枚此刻
///   已经由调用者摆好，★这一段头随后被 `$51CE` 原样抄进 `shrp_xhi`；
/// * `$51EF CLC`——★两支（`$51E1 BCS` 直接来／`$51E3..$51EE` 把 `xvel` 取负后绕回来）
///   在这里汇流，`A` ＝ `$51DB AND $52C6,Y` 掩码后的那枚位移；
/// * `$51FB CMP #$07`——★`A` ＝被除数（`$51F0 ADC $52E8` 加完 `shrp_col_lo` 的结果）。
const P324_SOURCE_WATCH: [u16; 3] = [0x51CB, 0x51EF, 0x51FB];

/// P324 工装：listing 里全部七枚 `JSR $510E` 的现场——★哪一截在造弹片，直接决定
/// `$52E2/$52E8/$52E9`（`type`／`col_lo`／`col_hi`）是谁摆的。
const P324_CALLERS: [u16; 7] = [0x4D46, 0x553B, 0x5628, 0x6089, 0x690F, 0x6B45, 0x6C2D];

/// P324 证人一：一枚"应当是这样的取数指令"＝`(地址, 助记符, 操作数)`。
type P324LineWant = (u16, &'static str, &'static str);

/// P324 工装：一枚出处点的实录——`A`/`X` 之外★再当场读七枚出处的字节。
#[derive(Clone, Copy)]
struct P324Sample {
    step: u32,
    pc: u16,
    a: u8,
    x: u8,
    /// `[$52E2]` `shrp_type`。
    frag_type: u8,
    /// `[$52E8]` `shrp_col_lo`。
    col_lo: u8,
    /// `[$52E9]` `shrp_col_hi`。
    col_hi: u8,
    /// `[$42E4]`/`[$42E5]` RNG 两字节。
    rng_lo: u8,
    rng_hi: u8,
    /// `[$585E+X]`＝此刻的 `shrp_xhi`（★`$51CE` 刚写下、环体还没加过）。
    xhi: u8,
    /// ★本帧里最近一枚到访过的 `JSR $510E` 现场（`$510E` 由 JSR 进来，★返回地址之下那六枚
    /// 就是这一截摆的）；没见过任何调用现场＝`0xFFFF`。
    caller: u16,
}

/// P324 工装：一帧的出处实录。
struct P324Frame {
    steps: u32,
    samples: Vec<P324Sample>,
    /// ★`$51EB STA $586C,X`（取负支唯一的落笔）的到访步号——只有 `$51DE/$51E1` 判负才路过。
    neg: Vec<u32>,
    /// ★七枚 `JSR $510E` 里实际到访过的现场（★同一枚可以到访多次）。
    callers: Vec<u16>,
}

/// P324 工装：在当前板上走一帧，只记出处链上的东西（★不抄整族、不开窥视，比
/// [`p323_frame_now`] 便宜得多，够铺到 980 格）。
fn p324_frame_now(m: &mut SemanticMachine) -> P324Frame {
    arm_call(m, P319_UPDATES_ENTRY);
    let mut samples: Vec<P324Sample> = Vec::new();
    let mut neg: Vec<u32> = Vec::new();
    let mut callers: Vec<u16> = Vec::new();
    let mut steps = 0u32;
    let mut reached = false;
    // ★本帧内最近一枚到访过的 `JSR $510E`（★没到访＝`0xFFFF`）。
    let mut last_caller = 0xFFFFu16;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P324_SOURCE_WATCH.contains(&pc) {
            let x = m.cpu.x;
            samples.push(P324Sample {
                step: step_index,
                pc,
                a: m.cpu.a,
                x,
                frag_type: m.peek(0x52E2),
                col_lo: m.peek(0x52E8),
                col_hi: m.peek(0x52E9),
                rng_lo: m.peek(0x42E4),
                rng_hi: m.peek(0x42E5),
                xhi: m.peek(0x585E + u16::from(x)),
                caller: last_caller,
            });
        }
        if pc == 0x51EB {
            neg.push(step_index);
        }
        if P324_CALLERS.contains(&pc) {
            callers.push(pc);
            last_caller = pc;
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P324 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
    }
    assert!(reached, "P324：从 $427A 走 1,200,000 条指令也没回到返回桩");
    P324Frame {
        steps,
        samples,
        neg,
        callers,
    }
}

/// P324 工装：一次连跑 `frames` 帧（帧与帧之间不复位）。
struct P324Run {
    frames: Vec<P324Frame>,
}

/// P324 工装：复位、摆 flier、拆熔，★连走 `frames` 帧的出处实录。
fn p324_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
    frames: usize,
) -> P324Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let frames = (0..frames).map(|_| p324_frame_now(m)).collect();
    m.defuse_routines(was_fused);
    P324Run { frames }
}

/// P324 工装：现抄 ROM 的两张表。
fn p324_tables(m: &SemanticMachine) -> ([u8; P324_TYPES], [u8; P324_TYPES]) {
    let mut mask = [0u8; P324_TYPES];
    let mut half = [0u8; P324_TYPES];
    for (index, (mask_slot, half_slot)) in mask.iter_mut().zip(half.iter_mut()).enumerate() {
        *mask_slot = m.peek(P324_XPOS_MASK + index as u16);
        *half_slot = m.peek(P324_XPOS_HALF + index as u16);
    }
    (mask, half)
}

/// P324 工装：★一本账——把一帧的出处样本配成段（`$51CB`→`$51EF`→第一次 `$51FB`），
/// 逐枚验出处闭式。判据与 [`p324_frame_now`] 的采样口径共用一份。
#[derive(Default)]
struct P324Tally {
    /// 吞下的帧数。
    frames: usize,
    /// 配成的段数。
    episodes: usize,
    /// ★`$51EF` 之后没有同槽的 `$51FB`（★出处链断在加 `col_lo` 之前）。
    bad_no_dividend: usize,
    /// ★`$51EF` 与 `$51CB` 不同槽（★中间换了人＝配对口径错）。
    bad_slot_switch: usize,
    /// ★掩码闭式破口：`A($51EF) != (rng_lo ^ rng_hi) & mask[type]`。
    bad_masked: usize,
    /// ★被除数闭式破口：`A($51FB) != (masked + col_lo) & 0xFF`。
    bad_dividend: usize,
    /// ★段头出处破口：`$585E+X` 此刻 != `[$52E9]`（★`$51CE` 抄错了）。
    bad_col_hi: usize,
    /// ★取负支破口：`$51EB` 到访 != (`masked < half[type]`)。
    bad_neg_branch: usize,
    /// ★`shrp_type` 越出那张五枚表。
    bad_type_range: usize,
    /// 见过的 `type`。
    types: BTreeSet<u8>,
    /// 见过的 `col_lo`。
    col_lo: BTreeSet<u8>,
    /// 见过的 `col_hi`。
    col_hi: BTreeSet<u8>,
    /// 见过的掩码后位移。
    masked: BTreeSet<u8>,
    /// 见过的被除数。
    dividends: BTreeSet<u8>,
    /// 见过的 `rng_lo ^ rng_hi`。
    xors: BTreeSet<u8>,
    /// 见过的 `(rng_lo, rng_hi)` 对子。
    rng_pairs: BTreeSet<(u8, u8)>,
    /// 见过的 `(type, col_lo)` 对子。
    combos: BTreeSet<(u8, u8)>,
    /// ★每个 `(type, col_lo)` 各自见过的被除数。
    dividends_by_combo: BTreeMap<(u8, u8), BTreeSet<u8>>,
    /// ★七枚调用现场各自到访了几次（★其余六枚恒 0＝那几截在本批的板上根本不造弹片）。
    caller_counts: BTreeMap<u16, usize>,
    /// ★每个调用现场各自摆过哪些 `shrp_type`（listing 里那七截的 `PHA` 各不相同）。
    caller_types: BTreeMap<(u16, u8), usize>,
    /// ★每个调用现场各自摆过哪些 `shrp_col_lo`——★被除数那格空洞的第一层就在这儿。
    caller_col_lo: BTreeMap<(u16, u8), usize>,
    /// ★每个调用现场各自见过哪些被除数。
    dividends_by_caller: BTreeMap<u16, BTreeSet<u8>>,
    /// ★`col_lo` 按"本格第几帧"分家（★`absorb` 自己数帧，每格两帧 ⇒ `0`＝首帧、`1`＝次帧）。
    col_lo_by_frame: BTreeMap<(usize, u8), usize>,
    /// 掩码后位移的枚数分布。
    masked_counts: BTreeMap<u8, usize>,
    /// 被除数的枚数分布。
    dividend_counts: BTreeMap<u8, usize>,
}

impl P324Tally {
    /// 一个集合在其 `[min, max]` 区间里缺掉的数。
    fn holes(set: &BTreeSet<u8>) -> Vec<u8> {
        let (Some(lo), Some(hi)) = (set.iter().copied().min(), set.iter().copied().max()) else {
            return Vec::new();
        };
        (lo..=hi).filter(|value| !set.contains(value)).collect()
    }

    /// 吞下一帧：配对（`$51CB`→`$51EF`→同槽第一次 `$51FB`）＋逐枚验算。
    fn absorb(&mut self, frame: &P324Frame, mask: &[u8; P324_TYPES], half: &[u8; P324_TYPES]) {
        // ★调用方每格连喂两帧，故 `frames % 2` 恰是"本格第几帧"（`0`＝首帧）。
        let frame_no = self.frames % 2;
        self.frames += 1;
        for pc in &frame.callers {
            *self.caller_counts.entry(*pc).or_default() += 1;
        }
        let mut open: Option<P324Sample> = None;
        let mut pending: Option<(P324Sample, P324Sample)> = None;
        for sample in &frame.samples {
            match sample.pc {
                0x51CB => open = Some(*sample),
                0x51EF => {
                    if pending.is_some() {
                        // ★上一枚出处到 `$51F0/$51F3` 就断了，没走到判定那一步。
                        self.bad_no_dividend += 1;
                    }
                    let Some(head) = open else {
                        self.bad_slot_switch += 1;
                        continue;
                    };
                    if head.x != sample.x || head.frag_type != sample.frag_type {
                        self.bad_slot_switch += 1;
                    }
                    if sample.x >= P318_SHRP_SLOTS as u8 {
                        pending = None;
                        continue;
                    }
                    let index = usize::from(sample.frag_type);
                    if index >= P324_TYPES {
                        self.bad_type_range += 1;
                        pending = None;
                        continue;
                    }
                    if sample.xhi != sample.col_hi {
                        self.bad_col_hi += 1;
                    }
                    let xor = sample.rng_lo ^ sample.rng_hi;
                    if sample.a != xor & mask[index] {
                        self.bad_masked += 1;
                    }
                    self.types.insert(sample.frag_type);
                    self.col_lo.insert(sample.col_lo);
                    self.col_hi.insert(sample.col_hi);
                    self.masked.insert(sample.a);
                    self.xors.insert(xor);
                    self.rng_pairs.insert((sample.rng_lo, sample.rng_hi));
                    self.combos.insert((sample.frag_type, sample.col_lo));
                    *self
                        .caller_types
                        .entry((sample.caller, sample.frag_type))
                        .or_default() += 1;
                    *self
                        .caller_col_lo
                        .entry((sample.caller, sample.col_lo))
                        .or_default() += 1;
                    *self
                        .col_lo_by_frame
                        .entry((frame_no, sample.col_lo))
                        .or_default() += 1;
                    self.dividends_by_caller.entry(sample.caller).or_default();
                    *self.masked_counts.entry(sample.a).or_default() += 1;
                    self.dividends_by_combo
                        .entry((sample.frag_type, sample.col_lo))
                        .or_default();
                    pending = Some((head, *sample));
                }
                0x51FB => {
                    let Some((source_head, source)) = pending else {
                        continue;
                    };
                    if source.x != sample.x {
                        self.bad_slot_switch += 1;
                        pending = None;
                        continue;
                    }
                    let index = usize::from(source.frag_type).min(P324_TYPES - 1);
                    self.episodes += 1;
                    if sample.a != source.a.wrapping_add(source.col_lo) {
                        self.bad_dividend += 1;
                    }
                    // ★取负支：`$51DE/$51E1` 判负才路过 `$51EB`——★那一截在 `$51EF`
                    // **之前**（`$51E3 PHA`…`$51EB STA`…`$51EE PLA` 才汇到 `$51EF`）。
                    let negated = frame
                        .neg
                        .iter()
                        .any(|step| *step > source_head.step && *step < source.step);
                    if negated != (source.a < half[index]) {
                        self.bad_neg_branch += 1;
                    }
                    self.dividends.insert(sample.a);
                    *self.dividend_counts.entry(sample.a).or_default() += 1;
                    self.dividends_by_combo
                        .entry((source.frag_type, source.col_lo))
                        .or_default()
                        .insert(sample.a);
                    self.dividends_by_caller
                        .entry(source.caller)
                        .or_default()
                        .insert(sample.a);
                    pending = None;
                    open = None;
                }
                _ => {}
            }
        }
        if pending.is_some() {
            // ★帧尾还挂着一枚没等到判定的出处。
            self.bad_no_dividend += 1;
        }
    }
}

// ── P324 探针 ──

/// P324 探针：★三块板上把被除数的出处摊开——`type`／`col_lo`／掩码后的位移／RNG 对子／
/// 取负支，逐枚打印，先看那格空洞（21~24）出在哪一层。
#[test]
#[ignore = "P324 probe: where the dividend of the spawn division comes from, on three boards"]
fn probe_p324_dividend_provenance() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let (mask, half) = p324_tables(&m);
    println!(
        "── ROM 表：shrp_xpos_mask($52C6)={:?}  shrp_xpos_half($52CB)={:?}",
        mask, half
    );
    let mut tally = P324Tally::default();
    for index in [0usize, 1, 490] {
        let run = p324_frames(&mut m, &state, &cells[index].fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &mask, &half);
        }
        println!(
            "   cells[{}] 两帧指令数={} {}  样本数={} {}",
            index,
            run.frames[0].steps,
            run.frames[1].steps,
            run.frames[0].samples.len(),
            run.frames[1].samples.len(),
        );
    }
    println!(
        "   帧数={} 段数={} 无被除数={} 换人={} 掩码错={} 被除数错={} 段头错={} 取负支错={} 越表={}",
        tally.frames,
        tally.episodes,
        tally.bad_no_dividend,
        tally.bad_slot_switch,
        tally.bad_masked,
        tally.bad_dividend,
        tally.bad_col_hi,
        tally.bad_neg_branch,
        tally.bad_type_range,
    );
    let types: Vec<u8> = tally.types.iter().copied().collect();
    let col_lo: Vec<u8> = tally.col_lo.iter().copied().collect();
    let col_hi: Vec<u8> = tally.col_hi.iter().copied().collect();
    let masked: Vec<u8> = tally.masked.iter().copied().collect();
    let xors: Vec<u8> = tally.xors.iter().copied().collect();
    let dividends: Vec<u8> = tally.dividends.iter().copied().collect();
    println!("   type（{} 种）={:?}", types.len(), types);
    println!("   col_lo（{} 种）={:?}", col_lo.len(), col_lo);
    println!("   col_hi（{} 种）={:?}", col_hi.len(), col_hi);
    println!("   掩码后位移（{} 种）={:?}", masked.len(), masked);
    println!("   rng_lo^rng_hi（{} 种）={:?}", xors.len(), xors);
    println!("   (rng_lo,rng_hi) 对子 {} 种", tally.rng_pairs.len());
    println!("   被除数（{} 种）={:?}", dividends.len(), dividends);
    println!(
        "   ★调用现场（JSR $510E 七枚）到访数={:?}",
        tally.caller_counts
    );
    println!("   ★每个调用现场的 type={:?}", tally.caller_types);
    println!("   ★每个调用现场的 col_lo={:?}", tally.caller_col_lo);
    println!("   掩码后位移分布={:?}", tally.masked_counts);
    println!("   被除数分布={:?}", tally.dividend_counts);
    println!("   (type,col_lo) 对子 {} 种：", tally.combos.len());
    for combo in &tally.combos {
        let seen: Vec<u8> = tally.dividends_by_combo[combo].iter().copied().collect();
        let index = usize::from(combo.0).min(P324_TYPES - 1);
        println!(
            "     type {} col_lo {:>3}（掩码 {:02X}）⇒ 见过 {} 种被除数 {:?}",
            combo.0,
            combo.1,
            mask[index],
            seen.len(),
            seen,
        );
    }
    let holes: Vec<u8> = tally
        .dividends
        .iter()
        .copied()
        .min()
        .map(|lo| {
            let hi = tally.dividends.iter().copied().max().unwrap_or(lo);
            (lo..=hi)
                .filter(|value| !tally.dividends.contains(value))
                .collect()
        })
        .unwrap_or_default();
    println!("   ★被除数区间里的空洞={:?}", holes);
    let mut reach: BTreeSet<u8> = BTreeSet::new();
    for (frag_type, col_lo) in &tally.combos {
        let index = usize::from(*frag_type).min(P324_TYPES - 1);
        let slot_mask = mask[index];
        for xor in &tally.xors {
            reach.insert((xor & slot_mask).wrapping_add(*col_lo));
        }
    }
    let unseen: Vec<u8> = reach.difference(&tally.dividends).copied().collect();
    println!(
        "   按★见过的 RNG 异或集现算的可达被除数 {} 种，其中本次没落地的 {} 种={:?}",
        reach.len(),
        unseen.len(),
        unseen
    );
}

/// P324 探针：★980 格普查——被除数那格空洞（21~24）到底出在哪一层：调用者给的
/// `col_lo`、ROM 掩码，还是 RNG 那圈走得薄。
#[test]
#[ignore = "P324 probe: the dividend provenance and the 21..24 hole as a census over all 980 cells"]
fn probe_p324_dividend_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let (mask, half) = p324_tables(&m);
    let mut tally = P324Tally::default();
    for cell in &cells {
        let run = p324_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &mask, &half);
        }
    }
    println!("── 帧数={} 段数={}", tally.frames, tally.episodes);
    println!(
        "   破口：无被除数={} 换人={} 掩码错={} 被除数错={} 段头错={} 取负支错={} 越表={}",
        tally.bad_no_dividend,
        tally.bad_slot_switch,
        tally.bad_masked,
        tally.bad_dividend,
        tally.bad_col_hi,
        tally.bad_neg_branch,
        tally.bad_type_range,
    );
    let types: Vec<u8> = tally.types.iter().copied().collect();
    let col_lo: Vec<u8> = tally.col_lo.iter().copied().collect();
    let col_hi: Vec<u8> = tally.col_hi.iter().copied().collect();
    let masked: Vec<u8> = tally.masked.iter().copied().collect();
    let xors: Vec<u8> = tally.xors.iter().copied().collect();
    let dividends: Vec<u8> = tally.dividends.iter().copied().collect();
    println!("   type（{} 种）={:?}", types.len(), types);
    println!("   col_lo（{} 种）={:?}", col_lo.len(), col_lo);
    println!("   col_hi（{} 种）={:?}", col_hi.len(), col_hi);
    println!("   掩码后位移（{} 种）={:?}", masked.len(), masked);
    println!("   rng_lo^rng_hi（{} 种）={:?}", xors.len(), xors);
    println!("   (rng_lo,rng_hi) 对子 {} 种", tally.rng_pairs.len());
    println!("   被除数（{} 种）={:?}", dividends.len(), dividends);
    println!(
        "   ★被除数区间里的空洞={:?}",
        P324Tally::holes(&tally.dividends)
    );
    println!(
        "   静态可达（col_lo + 0..=mask[type]）区间里的空洞={:?}",
        {
            let mut reach: BTreeSet<u8> = BTreeSet::new();
            for (frag_type, lo) in &tally.combos {
                let slot_mask = usize::from(mask[usize::from(*frag_type).min(P324_TYPES - 1)]);
                for step in 0..=slot_mask {
                    reach.insert(u8::wrapping_add(*lo, step as u8));
                }
            }
            P324Tally::holes(&reach)
        }
    );
    println!("   (type,col_lo) 对子 {} 种：", tally.combos.len());
    for combo in &tally.combos {
        let seen: Vec<u8> = tally.dividends_by_combo[combo].iter().copied().collect();
        let index = usize::from(combo.0).min(P324_TYPES - 1);
        println!(
            "     type {} col_lo {:>3}（掩码 {:02X}／半格 {:>2}）⇒ 见过 {:>2} 种被除数 {:?}",
            combo.0,
            combo.1,
            mask[index],
            half[index],
            seen.len(),
            seen,
        );
    }
    println!(
        "   ★调用现场（JSR $510E 七枚）到访数={:?}",
        tally.caller_counts
    );
    println!("   ★每个调用现场的 type={:?}", tally.caller_types);
    println!("   ★每个调用现场的 col_lo={:?}", tally.caller_col_lo);
    println!("   ★col_lo 按格内帧号分家={:?}", tally.col_lo_by_frame);
    println!("   ★每个调用现场的被除数：");
    for (caller, seen) in &tally.dividends_by_caller {
        let list: Vec<u8> = seen.iter().copied().collect();
        println!("     {:#06X} ⇒ {} 种 {:?}", caller, list.len(), list);
    }
    println!("   掩码后位移分布={:?}", tally.masked_counts);
    println!("   被除数分布={:?}", tally.dividend_counts);
}

// ── P324 证人一用的两件 listing 工装 ──

/// P324 工装：往回走一枚指令的上一条——★候选起点只有恰好"末字节撞上 `pc`"的那一枚，
/// 出现两枚就当场报错（宁可让证人喊疼，也不猜）。
fn p324_prev_instruction(l: &Listing, pc: u16, asked_by: &str) -> u16 {
    let mut found: Option<u16> = None;
    for back in 1u16..=4 {
        let Some(candidate) = pc.checked_sub(back) else {
            continue;
        };
        let Some(line) = l.rows.get(&candidate) else {
            continue;
        };
        if line.data || line.bytes.is_empty() {
            continue;
        }
        if usize::from(back) == line.bytes.len() {
            assert!(
                found.is_none(),
                "{asked_by}：${pc:04X} 的上一条有两枚候选起点"
            );
            found = Some(candidate);
        }
    }
    found.unwrap_or_else(|| panic!("{asked_by}：${pc:04X} 的上一条指令不在表里"))
}

/// P324 工装：一枚 `JSR $510E` 之前那截★摆料窗口——从最先压栈的那枚 `PHA` 起，一路列到
/// `JSR` 前一刻（★含整六枚 `PHA`，正好对上 `add_shrapnel` 头部弹出的那六枚）。
fn p324_push_window(l: &Listing, caller: u16) -> Vec<(u16, Line)> {
    let asked = format!("P324 证人一：{caller:#06X} 的摆料窗口");
    let mut cursor = caller;
    let mut pushes = 0usize;
    let mut start = caller;
    while pushes < 6 {
        cursor = p324_prev_instruction(l, cursor, &asked);
        if l.at(cursor, &asked).mnemonic == "PHA" {
            pushes += 1;
            start = cursor;
        }
    }
    let mut window: Vec<(u16, Line)> = Vec::new();
    let mut pc = start;
    while pc < caller {
        let line = l.at(pc, &asked);
        assert!(
            !line.data && !line.bytes.is_empty(),
            "{asked}：${pc:04X} 不是一条指令"
        );
        let width = u16::try_from(line.bytes.len()).unwrap_or(1);
        window.push((pc, line));
        pc += width;
    }
    assert_eq!(
        window
            .iter()
            .filter(|(_, line)| line.mnemonic == "PHA")
            .count(),
        6,
        "{asked}：窗口里的 `PHA` 必须是六枚"
    );
    window
}

/// P324 工装：摆料窗口里第 `push` 枚（★从 `1` 起按★压栈顺序）`PHA` 的★取数指令——从它往回
/// 找最近一枚改 `A` 的（★跳过中间的 `PHA`：连着两枚 `PHA` 压的是同一个 `A`）；窗口里找不到
/// ＝压的是★调用者自己的 `A`（入参／分支带来的），返回 `None`。
fn p324_push_source(window: &[(u16, Line)], push: usize) -> Option<(u16, Line)> {
    let writers = [
        "LDA", "ADC", "SBC", "AND", "ORA", "EOR", "ASL", "LSR", "ROL", "ROR", "INC", "DEC", "PLA",
    ];
    let index = window
        .iter()
        .enumerate()
        .filter(|(_, (_, line))| line.mnemonic == "PHA")
        .nth(push - 1)
        .map(|(index, _)| index)?;
    for (pc, line) in window[..index].iter().rev() {
        if line.mnemonic == "PHA" {
            continue;
        }
        if writers.contains(&line.mnemonic.as_str()) {
            return Some((*pc, line.clone()));
        }
    }
    None
}

/// P324 工装：把一截窗口渲染成 `"$4D37 LDA $436F,X"` 那样的单行，好跟硬码逐枚对。
fn p324_render_window(window: &[(u16, Line)]) -> Vec<String> {
    window
        .iter()
        .map(|(pc, line)| {
            if line.operand.is_empty() {
                format!("${pc:04X} {}", line.mnemonic)
            } else {
                format!("${pc:04X} {} {}", line.mnemonic, line.operand)
            }
        })
        .collect()
}

/// P324 证人一：★纯静态——被除数那枚数是从哪儿来的，全在 listing 里钉死。
///
/// ① ★`add_shrapnel` 头部那八枚 `PLA`：先吃掉 `JSR` 的返回地址两枚，剩下六枚按
///   `$52EC`（★×8）／`$52EB`（★×8）／`shrp_row`／★`shrp_col_lo`／★`shrp_col_hi`／★`shrp_type`
///   的顺序落进零页——★所以调用者★最先压的那枚就是 `type`，第三枚就是 `col_lo`；
/// ② ★两张按 `type` 取值的 ROM 表（`$52C6` 掩码、`$52CB` 半格）★枚数与枚值现抄 listing 的
///   机器码，各五枚；
/// ③ 出处链逐行：`$51CB` 取 `col_hi` → `$51CE` 摆进 `shrp_xhi` → `$51D1/$51D4` 把 RNG 两枚
///   异或 → `$51D8/$51DB` 按 `type` ★掩码 → `$51DE/$51E1` 拿它跟★半格比，`A >= half` 直接
///   `BCS` 到 `$51EF`；不走这扇门才绕 `$51E3..$51EE` 把 `shrp_xvel` 取负——★那一截在 `$51EF`
///   **之前**；`$51EF CLC` 两支汇流 → `$51F0 ADC shrp_col_lo` → `$51F3 JMP $51FB`；
/// ④ ★`$510E` 的调用者在整个 listing 里只有★七枚 `JSR`，逐枚把摆料窗口与三枚来路（`type`／
///   `col_hi`／★`col_lo`）钉死：三截打中 para 的把 `col_lo` ★摆成常量 `#$00`，两截打中 flier
///   的摆成★`flier_old_x_lo $4348,X`，炸弹那截摆 `bomb_x_lo + 3`，大炮那截摆 `#$02`。
#[test]
fn the_seven_callers_of_add_shrapnel_lay_their_own_low_column_under_the_masked_xor() {
    let l = listing();
    // ── ① 入口弹料：六枚零页落点的顺序 ──
    assert!(
        l.at(0x510E, "P324 证人一：入口").is("STX", "$52E3")
            && l.at(0x5111, "P324 证人一：入口").is("STY", "$52E4"),
        "★★$510E 头两枚先把 X/Y 存进 shrp_save_x/shrp_save_y"
    );
    for pc in [0x5114u16, 0x5116, 0x5118] {
        assert!(
            l.at(pc, "P324 证人一：弹料").is("PLA", ""),
            "★★${pc:04X} 必须是 PLA（★头两枚弹的是 JSR 的返回地址）"
        );
    }
    assert!(
        l.at(0x5115, "P324 证人一：弹料").is("TAX", "")
            && l.at(0x5117, "P324 证人一：弹料").is("TAY", ""),
        "★★$5115 TAX / $5117 TAY 把返回地址的两枚接成 PCL/PCH"
    );
    for (pc, operand, symbol, addr) in [
        (0x511Cu16, "$52EC", "", 0x52ECu16),
        (0x5123, "$52EB", "", 0x52EB),
        (0x5127, "$52EA", "shrp_row", 0x52EA),
        (0x512B, "$52E8", "shrp_col_lo", 0x52E8),
        (0x512F, "$52E9", "shrp_col_hi", 0x52E9),
        (0x5133, "$52E2", "shrp_type", 0x52E2),
    ] {
        let line = l.at(pc, "P324 证人一：弹料落点");
        assert!(
            line.is("STA", operand),
            "★★弹料落点 ${pc:04X} 应当是 `STA {operand}`，实际 {line:?}"
        );
        if !symbol.is_empty() {
            assert!(
                line.expands(symbol, addr),
                "★★${pc:04X} 的注应当展开成 [{symbol} ${addr:04X}]：{line:?}"
            );
        }
    }
    for pc in [0x5119u16, 0x511A, 0x511B, 0x5120, 0x5121, 0x5122] {
        assert!(
            l.at(pc, "P324 证人一：速度的 ×8").is("ASL", "A"),
            "★★${pc:04X} 必须是 ASL A——★弹进来的两枚速度各乘八"
        );
    }
    // ── ② 两张按 type 取值的表：枚数与枚值现抄 listing 的机器码 ──
    for (addr, note, want) in [
        (0x52C6u16, "碎片 X 位置掩码", [7u8, 7, 15, 3, 7]),
        (0x52CB, "碎片 X 半格偏移", [4, 4, 8, 2, 4]),
    ] {
        let row = l.at(addr, "P324 证人一：ROM 表");
        assert!(row.data, "★${addr:04X} 在 listing 里是数据行");
        assert_eq!(row.note, note, "★${addr:04X} 的注");
        assert_eq!(row.bytes, want, "★★${addr:04X}（{note}）的枚值现抄 listing");
        assert_eq!(
            row.bytes.len(),
            P324_TYPES,
            "★★${addr:04X} 恰五枚＝P324_TYPES"
        );
    }
    // ── ③ 出处链逐行 ──
    let seed = l.at(0x51CB, "P324 证人一：段头");
    assert!(
        seed.is("LDA", "$52E9") && seed.expands("shrp_col_hi", 0x52E9),
        "★`$51CB` 取的是 shrp_col_hi：{seed:?}"
    );
    for (pc, mnemonic, operand) in [
        (0x51CE, "STA", "$585E,X"),
        (0x51D1, "LDA", "$42E4"),
        (0x51D4, "EOR", "$42E5"),
        (0x51D7, "PHA", ""),
        (0x51D8, "LDY", "$52E2"),
        (0x51DB, "AND", "$52C6,Y"),
        (0x51DE, "CMP", "$52CB,Y"),
        (0x51E1, "BCS", "$51EF"),
        (0x51E3, "PHA", ""),
        (0x51E4, "LDA", "$586C,X"),
        (0x51E7, "EOR", "#$FF"),
        (0x51E9, "ADC", "#$01"),
        (0x51EB, "STA", "$586C,X"),
        (0x51EE, "PLA", ""),
        (0x51EF, "CLC", ""),
        (0x51F0, "ADC", "$52E8"),
        (0x51F3, "JMP", "$51FB"),
        (0x51FB, "CMP", "#$07"),
    ] {
        let line = l.at(pc, "P324 证人一：出处链");
        assert!(
            line.is(mnemonic, operand),
            "★出处链的 ${pc:04X} 应当是 `{mnemonic} {operand}`，实际 {line:?}"
        );
    }
    assert!(
        l.at(0x51DB, "P324 证人一：掩码")
            .expands("shrp_xpos_mask", 0x52C6)
            && l.at(0x51DE, "P324 证人一：半格")
                .expands("shrp_xpos_half", 0x52CB)
            && l.at(0x51F0, "P324 证人一：加列尾")
                .expands("shrp_col_lo", 0x52E8),
        "★★掩码／半格／列尾三枚的注各自展开成自己的符号"
    );
    assert!(
        l.at(0x51C3, "P324 证人一：炸弹支门").is("BCC", "$51CB"),
        "★`$51C1 CMP #$03` 之后 `BCC $51CB`——★type < 3 才跳过那两条速度 ×2"
    );
    // ── ④ 调用者只有这七枚 JSR ──
    let mut callers: Vec<u16> = l
        .mentions
        .get(&0x510E)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JSR" && line.operand == "$510E")
                .map(|(pc, _)| *pc)
                .collect()
        })
        .unwrap_or_default();
    callers.sort_unstable();
    let mut want_callers = Vec::from(P324_CALLERS);
    want_callers.sort_unstable();
    assert_eq!(
        callers, want_callers,
        "★★全 listing 里点名的 `JSR $510E` 只有这七枚（★没有 JMP 进 add_shrapnel 的）"
    );
    // ── ④′ 逐枚摆料窗口 ──
    let windows: [(u16, &[&str]); 7] = [
        (
            0x4D46,
            &[
                "$4D36 PHA",
                "$4D37 LDA $436F,X",
                "$4D3A PHA",
                "$4D3B LDA #$00",
                "$4D3D PHA",
                "$4D3E LDA $4370,X",
                "$4D41 PHA",
                "$4D42 LDA #$00",
                "$4D44 PHA",
                "$4D45 PHA",
            ],
        ),
        (
            0x553B,
            &[
                "$5529 PHA",
                "$552A LDA $436F,X",
                "$552D PHA",
                "$552E LDA #$00",
                "$5530 PHA",
                "$5531 LDA $4371,X",
                "$5534 PHA",
                "$5535 LDA #$00",
                "$5537 PHA",
                "$5538 LDA #$01",
                "$553A PHA",
            ],
        ),
        (
            0x5628,
            &[
                "$5614 PHA",
                "$5615 LDA $4347,X",
                "$5618 PHA",
                "$5619 LDA $4348,X",
                "$561C PHA",
                "$561D LDA $4346,X",
                "$5620 PHA",
                "$5621 LDA $434D,X",
                "$5624 PHA",
                "$5625 LDA #$00",
                "$5627 PHA",
            ],
        ),
        (
            0x6089,
            &[
                "$6065 PHA",
                "$6066 CMP #$00",
                "$6068 BEQ $606E",
                "$606A LDA #$03",
                "$606C BNE $6070",
                "$606E LDA #$04",
                "$6070 STA $6CD5",
                "$6073 LDA #$00",
                "$6075 STA $6CD6",
                "$6078 LDA $436F,X",
                "$607B PHA",
                "$607C LDA #$00",
                "$607E PHA",
                "$607F LDA $4371,X",
                "$6082 PHA",
                "$6083 LDA #$00",
                "$6085 PHA",
                "$6086 LDA #$02",
                "$6088 PHA",
            ],
        ),
        (
            0x690F,
            &[
                "$68FA PHA",
                "$68FB LDA $4347,X",
                "$68FE PHA",
                "$68FF LDA $4348,X",
                "$6902 PHA",
                "$6903 LDA $4346,X",
                "$6906 PHA",
                "$6907 LDA $434D,X",
                "$690A PHA",
                "$690B LDA $434E,X",
                "$690E PHA",
            ],
        ),
        (
            0x6B45,
            &[
                "$6B31 PHA",
                "$6B32 LDA $6B55,X",
                "$6B35 PHA",
                "$6B36 LDA $6B53,X",
                "$6B39 CLC",
                "$6B3A ADC #$03",
                "$6B3C PHA",
                "$6B3D LDA $6B57,X",
                "$6B40 PHA",
                "$6B41 LDA #$00",
                "$6B43 PHA",
                "$6B44 PHA",
            ],
        ),
        (
            0x6C2D,
            &[
                "$6C1D PHA",
                "$6C1E LDA #$12",
                "$6C20 PHA",
                "$6C21 LDA #$02",
                "$6C23 PHA",
                "$6C24 LDA #$A4",
                "$6C26 PHA",
                "$6C27 LDA #$00",
                "$6C29 PHA",
                "$6C2A LDA #$FC",
                "$6C2C PHA",
            ],
        ),
    ];
    for (caller, want) in windows {
        let got = p324_render_window(&p324_push_window(&l, caller));
        assert_eq!(
            got,
            want.iter()
                .map(|row| row.to_string())
                .collect::<Vec<String>>(),
            "★★${caller:#06X} 的摆料窗口逐枚不符"
        );
    }
    // ── ④″ 三枚来路：type（★最先压）／col_hi（第二）／col_lo（第三）──
    let sources: [(u16, Option<P324LineWant>, P324LineWant, P324LineWant); 7] = [
        (
            0x4D46,
            None,
            (0x4D37, "LDA", "$436F,X"),
            (0x4D3B, "LDA", "#$00"),
        ),
        (
            0x553B,
            None,
            (0x552A, "LDA", "$436F,X"),
            (0x552E, "LDA", "#$00"),
        ),
        (
            0x5628,
            None,
            (0x5615, "LDA", "$4347,X"),
            (0x5619, "LDA", "$4348,X"),
        ),
        (
            0x6089,
            None,
            (0x6078, "LDA", "$436F,X"),
            (0x607C, "LDA", "#$00"),
        ),
        (
            0x690F,
            None,
            (0x68FB, "LDA", "$4347,X"),
            (0x68FF, "LDA", "$4348,X"),
        ),
        (
            0x6B45,
            None,
            (0x6B32, "LDA", "$6B55,X"),
            (0x6B3A, "ADC", "#$03"),
        ),
        (
            0x6C2D,
            None,
            (0x6C1E, "LDA", "#$12"),
            (0x6C21, "LDA", "#$02"),
        ),
    ];
    for (caller, want_type, want_hi, want_lo) in sources {
        let window = p324_push_window(&l, caller);
        let (want_hi_pc, want_hi_mnemonic, want_hi_operand) = want_hi;
        let (want_lo_pc, want_lo_mnemonic, want_lo_operand) = want_lo;
        let hi = p324_push_source(&window, 2).expect("col_hi 的取数在窗口里");
        let lo = p324_push_source(&window, 3).expect("col_lo 的取数在窗口里");
        assert_eq!(
            (hi.0, hi.1.mnemonic.as_str(), hi.1.operand.as_str()),
            (want_hi_pc, want_hi_mnemonic, want_hi_operand),
            "★★${caller:#06X} 第二枚压栈（col_hi）的来路不符"
        );
        assert_eq!(
            (lo.0, lo.1.mnemonic.as_str(), lo.1.operand.as_str()),
            (want_lo_pc, want_lo_mnemonic, want_lo_operand),
            "★★${caller:#06X} 第三枚压栈（col_lo）的来路不符"
        );
        match want_type {
            Some((pc, mnemonic, operand)) => {
                let ty = p324_push_source(&window, 1).expect("type 的取数在窗口里");
                assert_eq!(
                    (ty.0, ty.1.mnemonic.as_str(), ty.1.operand.as_str()),
                    (pc, mnemonic, operand),
                    "★★${caller:#06X} 第一枚压栈（type）的来路不符"
                );
            }
            None => assert!(
                p324_push_source(&window, 1).is_none(),
                "★★${caller:#06X} 第一枚压的应是调用者自己的 A（★入参／分支带来的）"
            ),
        }
    }
    // ── ④‴ 两处 flier 现场的 col_lo／col_hi 符号与 type 字面量 ──
    for (caller, hi_addr, lo_addr) in [(0x5628u16, 0x4347u16, 0x4348u16), (0x690F, 0x4347, 0x4348)]
    {
        let window = p324_push_window(&l, caller);
        let hi = p324_push_source(&window, 2).expect("flier 现场的 col_hi");
        let lo = p324_push_source(&window, 3).expect("flier 现场的 col_lo");
        assert!(
            hi.1.expands("flier_old_x_hi", hi_addr) && lo.1.expands("flier_old_x_lo", lo_addr),
            "★★${caller:#06X} 摆的 col_hi/col_lo 就是 flier 的旧列与旧★尾数：{lo:?}",
        );
        let ty_addr = p324_prev_instruction(&l, window[0].0, "P324 证人一：type 字面量");
        let ty = l.at(ty_addr, "P324 证人一：type 字面量");
        assert!(
            ty.is("LDA", "#$02"),
            "★★${caller:#06X} 的 type 是字面量 #$02（★窗口再往上一枚）：{ty:?}"
        );
    }
    // ── ④‴′ 四截的 type 是字面量，另三截压的是自己的 A ──
    for (caller, literal) in [
        (0x5628u16, "#$02"),
        (0x690F, "#$02"),
        (0x6B45, "#$03"),
        (0x6C2D, "#$04"),
    ] {
        let window = p324_push_window(&l, caller);
        let pc = p324_prev_instruction(&l, window[0].0, "P324 证人一：type 字面量");
        let line = l.at(pc, "P324 证人一：type 字面量");
        assert!(
            line.is("LDA", literal),
            "★★${caller:#06X} 的 type 应当是字面量 {literal}，实际 ${pc:04X} {line:?}"
        );
    }
    for caller in [0x4D46u16, 0x553B, 0x6089] {
        let window = p324_push_window(&l, caller);
        assert!(
            p324_push_source(&window, 1).is_none(),
            "★★${caller:#06X} 的 type 该是调用者自己的 A（★打中身体的 0／打中别处的 1）"
        );
    }
    // ── ④⁗ 炸弹那截的 col_lo 是 bomb_x_lo + 3 ──
    let bomb = p324_push_window(&l, 0x6B45);
    let bomb_lo = p324_push_source(&bomb, 3).expect("炸弹现场的 col_lo");
    let load = p324_prev_instruction(&l, p324_prev_instruction(&l, bomb_lo.0, "x"), "x");
    assert!(
        l.at(load, "P324 证人一：炸弹列尾")
            .expands("bomb_x_lo", 0x6B53),
        "★炸弹那截的 col_lo ＝ bomb_x_lo + 3"
    );
    assert!(
        bomb_lo.1.is("ADC", "#$03"),
        "★中间还隔一枚 CLC，★加的是常数三"
    );
}

/// P324 证人二：★三块板各连跑两帧——被除数的★四条出处闭式一枚不破，且这一批上
/// ★只有 `$5628`（弹片击中 flier 那一截）在造弹片。判据与实数全取自
/// `probe_p324_dividend_provenance`：
///
/// * ★`type`／`col_lo`／`col_hi`／RNG 两枚★全在段头当场读出来，四条闭式
///   （`$585E+X == col_hi`、`A($51EF) == (rng_lo ^ rng_hi) & mask[type]`、
///   `A($51FB) == masked + col_lo`、`$51EB` 到访 ⟺ `masked < half[type]`）★七项破口全 `0`；
/// * ★取负支 `$51E3..$51EE` 在 `$51EF` **之前**——窗口写反就会冒出五枚假破口；
/// * ★`cells[0]`/`cells[1]` 两帧★一枚样本都没有（这两块板根本不 spawn）；`cells[490]` 首帧
///   45 枚样本、★次帧 0 枚，配成★十二段；
/// * ★调用现场只到访过★`$5628` ★一枚（一次 `JSR` 造十二段——环体自己数够 `count_tab` 那几枚），
///   它摆的 `type` 恒 `#$02`、`col_lo` 恒 `#$00`（★窗口里第三枚压栈是 `LDA #$00`… 见证人一：
///   ★这一截压的第三枚是 `flier_old_x_lo`，此处该 flier 的尾数恰为 `0`）；
/// * ★这一段上 `col_lo == 0` ⇒ ★被除数集与掩码后位移集★逐枚相同（10 种），
///   区间里的空洞 `[1,3,5,8,12]` 全是★掩码 `#$0F` 之后 RNG 那圈没走到的格子；
///   ★按本批见过的 RNG 异或集现算的可达被除数★一枚不差。
#[test]
fn the_dividend_of_a_spawn_is_the_masked_xor_plus_the_column_low_on_three_boards() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    // ★ROM 里那两张表：现抄，与证人一从 listing 机器码抄下来的应当同一枚。
    let (mask, half) = p324_tables(&m);
    assert_eq!(
        mask,
        [7u8, 7, 15, 3, 7],
        "★★shrp_xpos_mask($52C6) 五枚＝listing 的机器码"
    );
    assert_eq!(
        half,
        [4u8, 4, 8, 2, 4],
        "★★shrp_xpos_half($52CB) 五枚＝listing 的机器码"
    );
    let mut tally = P324Tally::default();
    let mut seen: Vec<(usize, usize, usize)> = Vec::new();
    for index in [0usize, 1, 490] {
        let run = p324_frames(&mut m, &state, &cells[index].fliers, 2);
        let samples: usize = run.frames.iter().map(|frame| frame.samples.len()).sum();
        seen.push((index, run.frames[0].samples.len(), samples));
        for frame in &run.frames {
            tally.absorb(frame, &mask, &half);
        }
    }
    assert_eq!(
        seen,
        vec![(0, 0, 0), (1, 0, 0), (490, 45, 45)],
        "★★只有 cells[490] 造弹片，且全在首帧（★次帧一枚样本都没有）"
    );
    assert_eq!(tally.frames, 6, "★三块板 × 两帧");
    assert_eq!(
        (
            tally.bad_no_dividend,
            tally.bad_slot_switch,
            tally.bad_masked,
            tally.bad_dividend,
            tally.bad_col_hi,
            tally.bad_neg_branch,
            tally.bad_type_range,
        ),
        (0, 0, 0, 0, 0, 0, 0),
        "★★十二段的七项出处破口全 0（★含取负支那扇门：`$51EB` 到访 ⟺ masked < half[type]）"
    );
    assert_eq!(
        tally.episodes, 12,
        "★十二段——一次 JSR 就把环体数够的那几枚全造出来"
    );
    assert!((11..=14).contains(&tally.episodes), "★段数在 14 槽之内");
    let types: Vec<u8> = tally.types.iter().copied().collect();
    assert_eq!(types, vec![2u8], "★★这三块板上 type 恒 2");
    let col_lo: Vec<u8> = tally.col_lo.iter().copied().collect();
    assert_eq!(col_lo, vec![0u8], "★★这一段上调用者给的 col_lo 恒 0");
    let col_hi: Vec<u8> = tally.col_hi.iter().copied().collect();
    assert_eq!(
        col_hi,
        vec![6u8],
        "★col_hi（＝段头写进 shrp_xhi 的那枚）恒 6"
    );
    let masked: Vec<u8> = tally.masked.iter().copied().collect();
    assert_eq!(
        masked,
        vec![0u8, 2, 4, 6, 7, 9, 10, 11, 13, 14],
        "★掩码后的位移十种（★type 2 的掩码是 #$0F）"
    );
    let dividends: Vec<u8> = tally.dividends.iter().copied().collect();
    assert_eq!(
        dividends, masked,
        "★★col_lo 恒 0 ⇒ 被除数集与掩码后位移集逐枚相同"
    );
    let xors: Vec<u8> = tally.xors.iter().copied().collect();
    assert_eq!(
        xors,
        vec![39u8, 41, 66, 75, 122, 157, 158, 176, 202, 228, 230],
        "★两帧里 RNG 那两枚异或出来的十一种"
    );
    assert_eq!(tally.rng_pairs.len(), 12, "★见过的 (rng_lo,rng_hi) 对子");
    assert_eq!(
        P324Tally::holes(&tally.dividends),
        vec![1u8, 3, 5, 8, 12],
        "★这一批上被除数区间里的空洞＝掩码后 RNG 没走到的格子"
    );
    let want_callers: BTreeMap<u16, usize> = [(0x5628u16, 1usize)].into_iter().collect();
    assert_eq!(
        tally.caller_counts, want_callers,
        "★★七枚 JSR 里只到访过 $5628（★弹片击中 flier 那一截）"
    );
    let want_types: BTreeMap<(u16, u8), usize> =
        [((0x5628u16, 2u8), 12usize)].into_iter().collect();
    assert_eq!(
        tally.caller_types, want_types,
        "★★$5628 摆的 type 恒 #$02（★证人一：那是窗口外一枚 LDA #$02）"
    );
    let want_col_lo: BTreeMap<(u16, u8), usize> =
        [((0x5628u16, 0u8), 12usize)].into_iter().collect();
    assert_eq!(
        tally.caller_col_lo, want_col_lo,
        "★★$5628 摆的 col_lo 就是那枚 flier_old_x_lo，此处为 0"
    );
    let want_masked: BTreeMap<u8, usize> = [
        (0u8, 1usize),
        (2, 1),
        (4, 1),
        (6, 1),
        (7, 1),
        (9, 1),
        (10, 2),
        (11, 2),
        (13, 1),
        (14, 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(tally.masked_counts, want_masked, "★十二段各自的掩码后位移");
    assert_eq!(
        tally.dividend_counts, want_masked,
        "★★被除数分布与掩码后位移分布逐枚相等（★col_lo 恒 0）"
    );
    let mut reach: BTreeSet<u8> = BTreeSet::new();
    for (frag_type, lo) in &tally.combos {
        let slot_mask = mask[usize::from(*frag_type)];
        for xor in &tally.xors {
            reach.insert((xor & slot_mask).wrapping_add(*lo));
        }
    }
    assert_eq!(
        reach, tally.dividends,
        "★★按本批见过的 RNG 异或集现算的可达被除数＝落地的被除数，一枚不差"
    );
}

/// P324 证人三：★九百八十格 × 两帧＝1,960 帧的普查——★P323 留下的那格空洞（21～24）
/// 由★调用者给的 `col_lo` 那一阶梯子决定，与 RNG 无关。实数全取自
/// `probe_p324_dividend_census_over_cells`：
///
/// * ★段数★ **4,396**——与 P323 数到的 ÷7 段数★逐枚对上；★四条闭式七项破口全 `0`；
/// * ★`type` 恒 `2`、★`col_lo` 只有★十四枚 `{0..6}` ∪ `{25..31}`（★低族只在格内首帧、
///   高族只在次帧，高族＝低族 + 25）、`col_hi` 只有 `{2..6}`；
/// * ★静态可达集（`col_lo + 0..=mask[2]`）的空洞＝`[22,23,24]`——★低族加满掩码 15 只到 21，
///   高族从 25 起跳，★中间那三格★任何 RNG 都到不了；
/// * ★观测到的被除数 43 种＝`0..20` ∪ `25..46`，★与 P323 的 `div_entries` 同一枚表；
///   ★观测空洞 `[21,22,23,24]` 比静态空洞多那一枚 `21`，因为 `21` 要 `col_lo == 6` ★且
///   `masked == 15` 同框，而本批里 `col_lo 6` 的三百八十四段里★从未出现 `masked 15`；
/// * ★掩码后位移十五种（★缺 12），低族每组十枚、高族每组十一枚（★两族走的是不同的 RNG 子集）；
/// * ★调用现场仍然只有 `$5628` 一枚到访 347 次，四十三种被除数全出自它。
#[test]
fn the_callers_low_column_ladder_leaves_the_spawn_dividend_hole_at_twenty_one_to_twenty_four() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let (mask, half) = p324_tables(&m);
    let mut tally = P324Tally::default();
    for cell in &cells {
        let run = p324_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &mask, &half);
        }
    }
    assert_eq!(tally.frames, 1960, "★980 格 × 2 帧");
    assert_eq!(
        (
            tally.bad_no_dividend,
            tally.bad_slot_switch,
            tally.bad_masked,
            tally.bad_dividend,
            tally.bad_col_hi,
            tally.bad_neg_branch,
            tally.bad_type_range,
        ),
        (0, 0, 0, 0, 0, 0, 0),
        "★★4,396 段的七项出处破口全 0"
    );
    assert_eq!(
        tally.episodes, 4396,
        "★★段数与 P323 的 ÷7 段数逐枚对上（同一批 spawn）"
    );
    let types: Vec<u8> = tally.types.iter().copied().collect();
    assert_eq!(
        types,
        vec![2u8],
        "★★980 格上 type 恒 2（★只有弹片击中 flier 那一截造弹片）"
    );
    let col_lo: Vec<u8> = tally.col_lo.iter().copied().collect();
    let want_col_lo: Vec<u8> = (0u8..=6).chain(25u8..=31).collect();
    assert_eq!(
        col_lo, want_col_lo,
        "★★调用者给的 col_lo 只有十四枚：低族 0..6 与高族 25..31"
    );
    let col_hi: Vec<u8> = tally.col_hi.iter().copied().collect();
    assert_eq!(col_hi, vec![2u8, 3, 4, 5, 6], "★col_hi 五枚");
    let masked: Vec<u8> = tally.masked.iter().copied().collect();
    let want_masked: Vec<u8> = (0u8..=15).filter(|value| *value != 12).collect();
    assert_eq!(
        masked, want_masked,
        "★★掩码后位移十五种（★区间里只缺 12 那一枚）"
    );
    assert_eq!(P324Tally::holes(&tally.masked), vec![12u8], "★缺的那一枚");
    let dividends: Vec<u8> = tally.dividends.iter().copied().collect();
    let want_dividends: Vec<u8> = (0u8..=20).chain(25u8..=46).collect();
    assert_eq!(
        dividends, want_dividends,
        "★★被除数 43 种＝0..20 与 25..46，与 P323 的 div_entries 同一枚表"
    );
    assert_eq!(
        P324Tally::holes(&tally.dividends),
        vec![21u8, 22, 23, 24],
        "★★观测空洞 21~24"
    );
    // ★静态可达：col_lo + 0..=mask[type]，★完全不看 RNG。
    let mut reach: BTreeSet<u8> = BTreeSet::new();
    for (frag_type, lo) in &tally.combos {
        let slot_mask = usize::from(mask[usize::from(*frag_type)]);
        for step in 0..=slot_mask {
            reach.insert(lo.wrapping_add(u8::try_from(step).unwrap_or(0)));
        }
    }
    assert_eq!(
        P324Tally::holes(&reach),
        vec![22u8, 23, 24],
        "★★静态空洞只有 22/23/24：低族 0..6 加满 #$0F 只到 21，高族从 25 起跳"
    );
    let only_21: Vec<u8> = reach.difference(&tally.dividends).copied().collect();
    assert_eq!(
        only_21,
        vec![21u8],
        "★★静态可达减落地只剩一枚 21——那枚要 col_lo 6 与 masked 15 同框"
    );
    assert!(
        !tally.dividends_by_combo[&(2u8, 6u8)].contains(&21),
        "★★col_lo 6 那三百八十四段里从未同框 masked 15"
    );
    let combos: Vec<(u8, u8)> = tally.combos.iter().copied().collect();
    assert_eq!(
        combos,
        want_col_lo
            .iter()
            .map(|lo| (2u8, *lo))
            .collect::<Vec<(u8, u8)>>(),
        "★★(type,col_lo) 对子恰十四种，type 全 2"
    );
    // ★低族每组的被除数＝同一枚 masked 集 + col_lo；高族同理但换了另一枚 masked 集。
    let low_masked: BTreeSet<u8> = [0u8, 2, 4, 6, 7, 9, 10, 11, 13, 14].into_iter().collect();
    let high_masked: BTreeSet<u8> = [0u8, 1, 3, 4, 5, 8, 9, 10, 11, 14, 15]
        .into_iter()
        .collect();
    for (frag_type, lo) in &tally.combos {
        let seen = tally
            .dividends_by_combo
            .get(&(*frag_type, *lo))
            .expect("这一组的账在配对时必然建起来");
        let source: &BTreeSet<u8> = if *lo <= 6 { &low_masked } else { &high_masked };
        let want: BTreeSet<u8> = source
            .iter()
            .map(|masked| masked.wrapping_add(*lo))
            .collect();
        assert_eq!(
            seen, &want,
            "★type {frag_type} col_lo {lo} 这一组的被除数应当是同一枚掩码后位移集平移 {lo}"
        );
    }
    let frame_low: Vec<u8> = tally
        .col_lo_by_frame
        .keys()
        .filter(|(frame_no, _)| *frame_no == 0)
        .map(|(_, lo)| *lo)
        .collect();
    let frame_high: Vec<u8> = tally
        .col_lo_by_frame
        .keys()
        .filter(|(frame_no, _)| *frame_no == 1)
        .map(|(_, lo)| *lo)
        .collect();
    assert_eq!(
        (frame_low, frame_high),
        (
            (0u8..=6).collect::<Vec<u8>>(),
            (25u8..=31).collect::<Vec<u8>>()
        ),
        "★★低族只在格内首帧、高族只在次帧（★次帧那枚尾数是首帧的 +25）"
    );
    assert_eq!(
        tally.col_lo_by_frame.values().sum::<usize>(),
        tally.episodes,
        "★每一段都被帧号这本账数到了一次"
    );
    let want_frame_counts: BTreeMap<(usize, u8), usize> = [
        ((0usize, 0u8), 384usize),
        ((0, 1), 408),
        ((0, 2), 408),
        ((0, 3), 408),
        ((0, 4), 384),
        ((0, 5), 396),
        ((0, 6), 384),
        ((1, 25), 252),
        ((1, 26), 224),
        ((1, 27), 252),
        ((1, 28), 224),
        ((1, 29), 210),
        ((1, 30), 238),
        ((1, 31), 224),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.col_lo_by_frame, want_frame_counts,
        "★★十四枚 col_lo 各落在哪一帧、各几段"
    );
    assert_eq!(
        tally.xors.len(),
        23,
        "★见过的 RNG 异或 23 种（★比掩码后位移的 15 种多，★差的那几枚掩掉了）"
    );
    assert_eq!(
        tally.rng_pairs.len(),
        26,
        "★见过的 (rng_lo,rng_hi) 对子 26 种"
    );
    let want_callers: BTreeMap<u16, usize> = [(0x5628u16, 347usize)].into_iter().collect();
    assert_eq!(
        tally.caller_counts, want_callers,
        "★★980 格里也只到访过 $5628：347 次 JSR 造出 4,396 段"
    );
    let want_types: BTreeMap<(u16, u8), usize> =
        [((0x5628u16, 2u8), 4396usize)].into_iter().collect();
    assert_eq!(
        tally.caller_types, want_types,
        "★★type 全出自 $5628 的 #$02"
    );
    assert_eq!(
        tally
            .dividends_by_caller
            .keys()
            .copied()
            .collect::<Vec<u16>>(),
        vec![0x5628u16],
        "★四十三种被除数全出自这一枚调用现场"
    );
    let want_masked_counts: BTreeMap<u8, usize> = [
        (0u8, 347usize),
        (1, 232),
        (2, 231),
        (3, 232),
        (4, 463),
        (5, 116),
        (6, 231),
        (7, 231),
        (8, 116),
        (9, 347),
        (10, 578),
        (11, 578),
        (13, 231),
        (14, 347),
        (15, 116),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.masked_counts, want_masked_counts,
        "★掩码后位移的枚数分布（★合计 4,396）"
    );
    assert_eq!(
        tally.masked_counts.values().sum::<usize>(),
        tally.episodes,
        "★每段只记一次掩码后位移"
    );
}

// ── P325 工装：★一次 `JSR $510E` 造几枚＋RNG 怎么走（P324 排队 (18)⁴）──

/// P325 工装：ROM 里那三张表的基址——`shrp_count_tab`（`$52D0`，★索引＝`shrp_type`，listing
/// 注作"碎片数量表"）、`shrp_frag_type`（`$526C`，★索引＝`(rng_lo & $0F) + type × 16`，
/// "碎片类型表"）、`shrp_color_sets`（`$52DC`，★索引＝`(rng_lo ^ rng_hi) & 3`，"碎片颜色组"）。
/// ★表值一律现抄 ROM，工装里不硬码。
const P325_COUNT_TAB: u16 = 0x52D0;
const P325_FRAG_TAB: u16 = 0x526C;
const P325_COLOR_TAB: u16 = 0x52DC;
/// P325 工装：三张表各自的枚数（★数量表与 P324 那两张一样按 `shrp_type` 取＝五枚）。
const P325_TYPES: usize = 5;
const P325_FRAG_ROWS: usize = 80;
const P325_COLORS: usize = 4;
/// P325 工装：弹片槽数（`$5187 CPX #$0E` 那一圈，与 [`P318_SHRP_SLOTS`] 同口径）与每枚弹片
/// 的槽扫描预算（`$5182 LDA #$0F` → `$5184 STA $74`，★只在撞上占用的槽时才减）。
const P325_SLOTS: u16 = 14;
const P325_BUDGET: i32 = 15;
/// P325 工装：RNG 每造一枚推进的基准增量——`$5167 ADC #$7B` 与 `$516F ADC #$CF` 合起来＝
/// `$CF7B`，★再加一枚进场的进位。
const P325_RNG_STEP: u16 = 0xCF7B;

/// P325 工装：枚数、槽扫描、RNG 那台机器上的十个结构点（★采的都是**执行前**的状态）：
///
/// * `$514C BNE`——`A` ＝ `(rng_hi >> 1) & 3`，★`shrp_pos75` 的那道门；
/// * `$515E STA $52E6`——`A` ＝★这一次 `JSR` 要造的枚数；
/// * `$5164 LDA $42E4`——★环体开头，RNG 还没推进；
/// * `$5182 LDA #$0F`——`Y` ＝碎片种类，`$0074` 还没摆预算；
/// * `$518D LDA $5896,X`——`X` ＝本枚试到的槽，`$0074` 是这一枚此刻的预算；
/// * `$519C JMP $525A`——★放弃这一枚（仍算一枚）；
/// * `$51CB LDA $52E9`——★用下这个槽（＝P324 口径的一段头）；
/// * `$5237 ADC $5888,X`——★复用颜色那一支带进下一枚的进位就从这枚 ADC 出来；
/// * `$523D LDA $52E0`——`pos75`；
/// * `$5257 STA $58A4,X`——写进 `shrp_color` 的那枚颜色。
const P325_WATCH: [u16; 10] = [
    0x514C, 0x515E, 0x5164, 0x5182, 0x518D, 0x519C, 0x51CB, 0x5237, 0x523D, 0x5257,
];

/// P325 工装：一枚结构点的实录（★表值在采样那一刻现抄 ROM）。
#[derive(Clone, Copy)]
struct P325Sample {
    pc: u16,
    a: u8,
    x: u8,
    y: u8,
    /// `[$42E4]`/`[$42E5]`。
    rng_lo: u8,
    rng_hi: u8,
    /// `[$52E2]` `shrp_type`（★调用者摆的，不是碎片种类）。
    spawn_type: u8,
    /// `[$52E7]` `shrp_type_x16`（＝`type × 16`）。
    type_x16: u8,
    /// `[$52E6]` 本枚开工时还欠的枚数。
    owed: u8,
    /// `[$52E0]` `shrp_pos75`。
    pos75: u8,
    /// `[$52E1]` `shrp_color_tmp`。
    color_tmp: u8,
    /// `[$0074]` 槽扫描预算。
    budget: u8,
    /// `[$5896+X]` 该槽 `shrp_status`。
    slot_status: u8,
    /// `[$5888+X]` 该槽 `shrp_yvel`。
    slot_yvel: u8,
    /// 采样那一刻现抄的表值：`$515E`→数量表、`$5182`→碎片种类表、`$523D`→颜色组。
    table: u8,
    /// 本帧最近一枚到访过的 `JSR $510E` 现场；没见过＝`0xFFFF`。
    caller: u16,
}

/// P325 工装：一帧的实录。
struct P325Frame {
    steps: u32,
    samples: Vec<P325Sample>,
}

/// P325 工装：在当前板上走一帧，只盯 [`P325_WATCH`] 那十个点。
fn p325_frame_now(m: &mut SemanticMachine) -> P325Frame {
    arm_call(m, P319_UPDATES_ENTRY);
    let mut samples: Vec<P325Sample> = Vec::new();
    let mut steps = 0u32;
    let mut reached = false;
    let mut last_caller = 0xFFFFu16;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P325_WATCH.contains(&pc) {
            let x = m.cpu.x;
            let spawn_type = m.peek(0x52E2);
            let type_x16 = m.peek(0x52E7);
            let rng_lo = m.peek(0x42E4);
            let rng_hi = m.peek(0x42E5);
            let table = match pc {
                0x515E => {
                    let index = usize::from(spawn_type).min(P325_TYPES - 1);
                    m.peek(P325_COUNT_TAB + index as u16)
                }
                0x5182 => {
                    let index = (usize::from(rng_lo & 0x0F) + usize::from(type_x16))
                        .min(P325_FRAG_ROWS - 1);
                    m.peek(P325_FRAG_TAB + index as u16)
                }
                _ => {
                    let index = usize::from(rng_lo ^ rng_hi) & 3;
                    m.peek(P325_COLOR_TAB + index as u16)
                }
            };
            samples.push(P325Sample {
                pc,
                a: m.cpu.a,
                x,
                y: m.cpu.y,
                rng_lo,
                rng_hi,
                spawn_type,
                type_x16,
                owed: m.peek(0x52E6),
                pos75: m.peek(0x52E0),
                color_tmp: m.peek(0x52E1),
                budget: m.peek(0x0074),
                slot_status: m.peek(0x5896 + u16::from(x)),
                slot_yvel: m.peek(0x5888 + u16::from(x)),
                table,
                caller: last_caller,
            });
        }
        if P324_CALLERS.contains(&pc) {
            last_caller = pc;
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P325 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
    }
    assert!(reached, "P325：从 $427A 走 1,200,000 条指令也没回到返回桩");
    P325Frame { steps, samples }
}

/// P325 工装：一次连跑 `frames` 帧（帧与帧之间不复位）。
struct P325Run {
    frames: Vec<P325Frame>,
}

/// P325 工装：复位、摆 flier、拆熔，★连走 `frames` 帧的实录。
fn p325_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
    frames: usize,
) -> P325Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let frames = (0..frames).map(|_| p325_frame_now(m)).collect();
    m.defuse_routines(was_fused);
    P325Run { frames }
}

/// P325 工装：现抄 ROM 的三张表。
struct P325Tables {
    count: [u8; P325_TYPES],
    frag: [u8; P325_FRAG_ROWS],
    color: [u8; P325_COLORS],
}

/// P325 工装：把三张表整张抄下来（★证人拿它与 listing 的机器码对）。
fn p325_tables(m: &SemanticMachine) -> P325Tables {
    let mut count = [0u8; P325_TYPES];
    let mut frag = [0u8; P325_FRAG_ROWS];
    let mut color = [0u8; P325_COLORS];
    for (index, slot) in count.iter_mut().enumerate() {
        *slot = m.peek(P325_COUNT_TAB + index as u16);
    }
    for (index, slot) in frag.iter_mut().enumerate() {
        *slot = m.peek(P325_FRAG_TAB + index as u16);
    }
    for (index, slot) in color.iter_mut().enumerate() {
        *slot = m.peek(P325_COLOR_TAB + index as u16);
    }
    P325Tables { count, frag, color }
}

/// P325 工装：一次 `JSR $510E` 的账（探针要逐次打印，证人只看破口与分布）。
#[derive(Clone, Copy)]
struct P325CallRecord {
    caller: u16,
    rng_lo: u8,
    rng_hi: u8,
    /// `(rng_hi >> 1) & 3`。
    gate: u8,
    /// `$52E6` 的初值＝这一次要造的枚数。
    count: u8,
    /// 环体到访次数（`$5164`）。
    iterations: u8,
    /// 用上下槽的枚数（`$51CB`＝P324 口径的一段）。
    segments: u8,
    /// 放弃的枚数（`$519C`）。
    giveups: u8,
    /// 这一次进场时的 `pos75`。
    pos75: u8,
    /// 新配色（`pos75 != 0`）的枚数。
    fresh: u8,
}

/// P325 工装：★一枚一次 `JSR` 的账本——枚数闭式、环体计数、槽扫描、RNG 增量、`pos75` 链条、
/// 颜色来源，判据与 [`p325_frame_now`] 的采样口径共用一份。
#[derive(Default)]
struct P325Tally {
    /// 吞下的帧数。
    frames: usize,
    /// `JSR` 次数（★`$515E` 到访＝每次调用恰好一次）。
    calls: usize,
    /// ★各次 `JSR` 枚数初值之和（★拿来与 P324 的段数对账）。
    sum_count: usize,
    /// 环体到访总次数。
    iterations: usize,
    /// 用上下槽的枚数（＝P324 口径的段数）。
    segments: usize,
    /// 放弃的枚数。
    giveups: usize,
    /// 新配颜色的枚数。
    fresh: usize,
    /// 复用上一枚颜色的枚数。
    reused: usize,
    /// ★`$5237` 那枚 `ADC` 出了进位的次数（★带进下一枚 `$5167` 的就是它）。
    adc_carries: usize,
    // ── 破口 ──
    /// ★`A($514C) != (rng_hi >> 1) & 3`。
    bad_gate: usize,
    /// ★`$5143` 之后 `pos75` 不是 `1`。
    bad_pos75_reset: usize,
    /// ★`$515E` 那一刻的 `pos75` 与门的读数不合。
    bad_pos75_value: usize,
    /// ★`$523D` 看到的 `pos75` 与链条上的期望不合。
    bad_pos75_step: usize,
    /// ★`A($515E) != (rng_lo & 3) + count_tab[type]`。
    bad_count_formula: usize,
    /// ★`shrp_type`／碎片种类表的索引越出表外。
    bad_index_range: usize,
    /// ★`$52E7 != type × 16`。
    bad_type_x16: usize,
    /// ★`$52E6` 倒数的步数与枚数不合。
    bad_count_down: usize,
    /// ★一次调用的环体次数 != 枚数初值。
    bad_iteration_count: usize,
    /// ★一次调用的「用槽＋放弃」!= 枚数初值。
    bad_split: usize,
    /// ★环体的出口既没写颜色也没放弃（★环体断在半路）。
    bad_iteration_end: usize,
    /// ★`$5164` 之间的 RNG 增量 != `$CF7B` + 预测的进位。
    bad_rng_delta: usize,
    /// ★同一枚弹片里 RNG 在 `$5164` 与 `$523D` 之间动了。
    bad_rng_moved: usize,
    /// ★`Y($5182) != frag_tab[(rng_lo & $0F) + type × 16]`。
    bad_frag_kind: usize,
    /// ★槽扫描不连续，或预算减得不对。
    bad_slot_scan: usize,
    /// ★`$51CB` 那一刻 `shrp_status[X]` 不是碎片种类（★`$51A0` 写错）。
    bad_slot_status: usize,
    /// ★用槽既不是空槽也不是「预算耗尽且种类 >= 3」的强占。
    bad_forced_slot: usize,
    /// ★`$519C` 到访时预算不为 `0` 或种类不为 `<= 2`。
    bad_giveup_guard: usize,
    /// ★`A($5257)` 与预测的颜色不合。
    bad_color: usize,
    /// ★`$5164` 到访时没有开着的调用（★配账口径错）。
    bad_no_call: usize,
    // ── 分布 ──
    /// 每次调用的枚数初值分布。
    count_hist: BTreeMap<u8, usize>,
    /// 调用现场到访次数。
    caller_counts: BTreeMap<u16, usize>,
    /// ★`$52E6` 初值按调用现场分家。
    count_by_caller: BTreeMap<(u16, u8), usize>,
    /// ★RNG 增量分布。
    delta_hist: BTreeMap<u16, usize>,
    /// ★`$CF7C` 那一档各是从哪一截带来的进位。
    carry_source: BTreeMap<(&'static str, u16), usize>,
    /// 进场的 `pos75` 分布。
    pos75_hist: BTreeMap<u8, usize>,
    /// ★调用那一刻的 RNG 对子分布（★枚数闭式里那枚进位只看 `rng_hi` 的最低位）。
    rng_at_call: BTreeMap<(u8, u8), usize>,
    /// 调用者摆的 `shrp_type`。
    type_hist: BTreeMap<u8, usize>,
    /// 碎片种类分布。
    frag_kinds: BTreeMap<u8, usize>,
    /// 每枚弹片试过的槽数分布。
    scan_len_hist: BTreeMap<u8, usize>,
    /// 用上槽的槽号分布。
    slots_used: BTreeMap<u8, usize>,
    /// 写进 `shrp_color` 的颜色分布。
    colors: BTreeMap<u8, usize>,
    /// 逐次调用的账。
    calls_log: Vec<P325CallRecord>,
}

impl P325Tally {
    /// 破口清单（★只列非零的那几枚）——证人钉的就是「这张表为空」。
    fn breaches(&self) -> Vec<(&'static str, usize)> {
        let rows: [(&'static str, usize); 20] = [
            ("pos75 的门算错", self.bad_gate),
            ("pos75 没复位成 1", self.bad_pos75_reset),
            ("pos75 读数与门不合", self.bad_pos75_value),
            ("pos75 链条错位", self.bad_pos75_step),
            ("枚数闭式错", self.bad_count_formula),
            ("表索引越界", self.bad_index_range),
            ("type_x16 不是 type×16", self.bad_type_x16),
            ("$52E6 倒数错位", self.bad_count_down),
            ("环体次数 != 枚数", self.bad_iteration_count),
            ("用槽+放弃 != 枚数", self.bad_split),
            ("环体断在半路", self.bad_iteration_end),
            ("RNG 增量错", self.bad_rng_delta),
            ("一枚弹片里 RNG 动了", self.bad_rng_moved),
            ("碎片种类闭式错", self.bad_frag_kind),
            ("槽扫描不连续/预算错", self.bad_slot_scan),
            ("status 写的不是种类", self.bad_slot_status),
            ("用槽的来路不正", self.bad_forced_slot),
            ("放弃那支的门不合", self.bad_giveup_guard),
            ("颜色闭式错", self.bad_color),
            ("环体没有对应的调用", self.bad_no_call),
        ];
        rows.into_iter().filter(|(_, count)| *count != 0).collect()
    }

    /// 吞下一帧（★一次 `JSR` 不跨帧：`$510E..$526B` 是一截子程序）。
    fn absorb(&mut self, frame: &P325Frame, tables: &P325Tables) {
        self.frames += 1;
        let mut walker = P325Walker {
            tally: self,
            tables,
            open_call: false,
            record: P325CallRecord {
                caller: 0xFFFF,
                rng_lo: 0,
                rng_hi: 0,
                gate: 0,
                count: 0,
                iterations: 0,
                segments: 0,
                giveups: 0,
                pos75: 0,
                fresh: 0,
            },
            pos75: 0,
            rng_anchor: 0,
            expect_gap: 0,
            gap_label: "JSR 入口（$515E..$5161 不碰 RNG）",
            next_carry: 0,
            next_carry_label: "JSR 入口（$5149 LSR 留下的 C＝rng_hi 最低位）",
            open_iteration: false,
            start_x: 0,
            scan_len: 0,
            last_slot: None,
            last_status: 0,
            pending_color: None,
            iter_fresh: false,
            iter_carry: false,
            iter_terminated: false,
        };
        for sample in &frame.samples {
            walker.feed(sample);
        }
        walker.close_call();
    }
}

/// P325 工装：一帧账本的下手机——★一次调用与一枚弹片的临时状态都寄在这儿。
struct P325Walker<'a> {
    tally: &'a mut P325Tally,
    tables: &'a P325Tables,
    // ── 一次调用的账 ──
    open_call: bool,
    record: P325CallRecord,
    /// 下一枚 `$523D` 该看到的 `pos75`。
    pos75: u8,
    /// 上一次看到 RNG 的那一刻的读数。
    rng_anchor: u16,
    /// 到下一次看到 RNG 为止★应当推进了多少（`0`＝这一段根本不碰 RNG）。
    expect_gap: u16,
    /// 那一步（或不推进）的来路。
    gap_label: &'static str,
    /// ★下一枚弹片进场时带进 `$5167` 的那枚进位，与它的来路。
    next_carry: u16,
    next_carry_label: &'static str,
    // ── 一枚弹片的账 ──
    open_iteration: bool,
    start_x: u8,
    scan_len: u8,
    last_slot: Option<u8>,
    last_status: u8,
    pending_color: Option<u8>,
    iter_fresh: bool,
    iter_carry: bool,
    iter_terminated: bool,
}

impl<'a> P325Walker<'a> {
    /// RNG 的两字节拼成一枚 16 位读数（`$42E5` 是高字节）。
    fn rng(sample: &P325Sample) -> u16 {
        (u16::from(sample.rng_hi) << 8) | u16::from(sample.rng_lo)
    }

    /// 量一次 RNG 的增量：★到这一刻为止应当走的步数写在 [`Self::expect_gap`] 上。
    fn check_gap(&mut self, now: u16) {
        let delta = now.wrapping_sub(self.rng_anchor);
        if delta != self.expect_gap {
            if self.expect_gap == 0 {
                self.tally.bad_rng_moved += 1;
            } else {
                self.tally.bad_rng_delta += 1;
            }
        }
        if self.expect_gap >= P325_RNG_STEP {
            // ★这一步就是「每造一枚推进一次」那一步。
            *self.tally.delta_hist.entry(delta).or_default() += 1;
            let extra = delta.wrapping_sub(P325_RNG_STEP);
            *self
                .tally
                .carry_source
                .entry((self.gap_label, extra))
                .or_default() += 1;
        }
        self.rng_anchor = now;
    }

    /// 结束一枚弹片：★两处出口（`$519C` 放弃／`$5257` 落颜色）必到其一。
    fn close_iteration(&mut self) {
        if !self.open_iteration {
            return;
        }
        self.open_iteration = false;
        if !self.iter_terminated {
            self.tally.bad_iteration_end += 1;
        }
        *self.tally.scan_len_hist.entry(self.scan_len).or_default() += 1;
    }

    /// 结束一次调用：★枚数＝环体次数，且＝「用槽＋放弃」。
    fn close_call(&mut self) {
        if !self.open_call {
            return;
        }
        self.close_iteration();
        self.open_call = false;
        if usize::from(self.record.iterations) != usize::from(self.record.count) {
            self.tally.bad_iteration_count += 1;
        }
        if usize::from(self.record.segments) + usize::from(self.record.giveups)
            != usize::from(self.record.count)
        {
            self.tally.bad_split += 1;
        }
        self.tally.calls_log.push(self.record);
    }

    /// 开一次新调用（`$515E STA $52E6`）。
    fn open_call(&mut self, sample: &P325Sample) {
        let index = usize::from(sample.spawn_type);
        if index >= P325_TYPES {
            self.tally.bad_index_range += 1;
        } else {
            let want = (sample.rng_lo & 3)
                .wrapping_add(self.tables.count[index])
                .wrapping_add(sample.rng_hi & 1);
            if sample.a != want {
                self.tally.bad_count_formula += 1;
            }
        }
        if sample.type_x16 != sample.spawn_type.wrapping_shl(4) {
            self.tally.bad_type_x16 += 1;
        }
        let gate = (sample.rng_hi >> 1) & 3;
        let want_pos75 = if gate == 0 { 0xFF } else { 1 };
        if sample.pos75 != want_pos75 {
            self.tally.bad_pos75_value += 1;
        }
        self.tally.calls += 1;
        self.tally.sum_count += usize::from(sample.a);
        *self.tally.count_hist.entry(sample.a).or_default() += 1;
        *self.tally.caller_counts.entry(sample.caller).or_default() += 1;
        *self
            .tally
            .count_by_caller
            .entry((sample.caller, sample.a))
            .or_default() += 1;
        *self.tally.pos75_hist.entry(want_pos75).or_default() += 1;
        *self
            .tally
            .rng_at_call
            .entry((sample.rng_lo, sample.rng_hi))
            .or_default() += 1;
        *self.tally.type_hist.entry(sample.spawn_type).or_default() += 1;
        self.record = P325CallRecord {
            caller: sample.caller,
            rng_lo: sample.rng_lo,
            rng_hi: sample.rng_hi,
            gate,
            count: sample.a,
            iterations: 0,
            segments: 0,
            giveups: 0,
            pos75: want_pos75,
            fresh: 0,
        };
        self.pos75 = want_pos75;
        self.rng_anchor = Self::rng(sample);
        self.expect_gap = 0;
        self.gap_label = "JSR 入口（$515E..$5161 不碰 RNG）";
        // ★枚数那一枚 `ADC`（`$515B`）把 C 换成了自己的进位出——和最大只有 `3+14+1`，
        // ★永远溢不出 `u8` ⇒ 头一枚弹片进场时 `C == 0`。
        self.next_carry = 0;
        self.next_carry_label = "JSR 入口（$515B ADC 的和不溢出 ⇒ 交出的 C=0）";
        self.open_call = true;
    }

    /// 开一枚新弹片（`$5164`＝环体开头）。
    fn open_iteration(&mut self, sample: &P325Sample) {
        self.close_iteration();
        if !self.open_call {
            self.tally.bad_no_call += 1;
            return;
        }
        self.tally.iterations += 1;
        self.record.iterations += 1;
        let want_owed = u16::from(self.record.count) + 1 - u16::from(self.record.iterations);
        if u16::from(sample.owed) != want_owed {
            self.tally.bad_count_down += 1;
        }
        // ★上一枚的收尾到这一枚的 `$5164` 之间不该再推进 RNG。
        self.check_gap(Self::rng(sample));
        self.expect_gap = P325_RNG_STEP + self.next_carry;
        self.gap_label = self.next_carry_label;
        self.start_x = sample.x;
        self.scan_len = 0;
        self.last_slot = None;
        self.last_status = 0;
        self.pending_color = None;
        self.iter_fresh = false;
        self.iter_carry = false;
        self.iter_terminated = false;
        self.open_iteration = true;
    }

    /// 走一步账。
    fn feed(&mut self, sample: &P325Sample) {
        match sample.pc {
            0x514C => {
                if sample.a != ((sample.rng_hi >> 1) & 3) {
                    self.tally.bad_gate += 1;
                }
                if sample.pos75 != 1 {
                    self.tally.bad_pos75_reset += 1;
                }
            }
            0x515E => {
                self.close_call();
                self.open_call(sample);
            }
            0x5164 => self.open_iteration(sample),
            0x5182 => {
                let index = usize::from(sample.rng_lo & 0x0F) + usize::from(sample.type_x16);
                if index >= P325_FRAG_ROWS {
                    self.tally.bad_index_range += 1;
                } else if sample.y != sample.table {
                    self.tally.bad_frag_kind += 1;
                }
                *self.tally.frag_kinds.entry(sample.y).or_default() += 1;
            }
            0x518D => {
                self.scan_len += 1;
                let from = match self.last_slot {
                    Some(previous) => u16::from(previous) + 1,
                    None => u16::from(self.start_x) + 1,
                };
                if from % P325_SLOTS != u16::from(sample.x) {
                    self.tally.bad_slot_scan += 1;
                }
                if i32::from(sample.budget) != P325_BUDGET - (i32::from(self.scan_len) - 1) {
                    self.tally.bad_slot_scan += 1;
                }
                self.last_status = sample.slot_status;
                self.last_slot = Some(sample.x);
            }
            0x519C => {
                self.tally.giveups += 1;
                self.record.giveups += 1;
                self.iter_terminated = true;
                if sample.budget != 0 || sample.y > 2 {
                    self.tally.bad_giveup_guard += 1;
                }
                self.next_carry = 0;
                self.next_carry_label = "放弃那一枚（$5198 CPY 判小，C=0）";
            }
            0x51CB => {
                self.tally.segments += 1;
                self.record.segments += 1;
                if sample.slot_status != sample.y {
                    self.tally.bad_slot_status += 1;
                }
                let free = self.last_status < 3;
                let forced = self.last_status >= 3 && sample.budget == 0 && sample.y >= 3;
                if !(free || forced) {
                    self.tally.bad_forced_slot += 1;
                }
                *self.tally.slots_used.entry(sample.x).or_default() += 1;
            }
            0x5237 => {
                self.iter_carry = u16::from(sample.a) + u16::from(sample.slot_yvel) > 0xFF;
                if self.iter_carry {
                    self.tally.adc_carries += 1;
                }
            }
            0x523D => {
                // ★环体开头到这里，RNG 正好推进了一枚。
                self.check_gap(Self::rng(sample));
                self.expect_gap = 0;
                self.gap_label = "同一枚弹片内部（$523D 到下一枚 $5164 不碰 RNG）";
                if sample.pos75 != self.pos75 {
                    self.tally.bad_pos75_step += 1;
                }
                self.iter_fresh = sample.pos75 != 0;
                if self.iter_fresh {
                    self.tally.fresh += 1;
                    self.record.fresh += 1;
                } else {
                    self.tally.reused += 1;
                }
                self.pos75 = if self.iter_fresh {
                    sample.pos75.wrapping_sub(1)
                } else {
                    sample.pos75
                };
                self.pending_color = Some(if self.iter_fresh {
                    sample.table
                } else {
                    sample.color_tmp
                });
            }
            0x5257 => {
                match self.pending_color {
                    Some(want) => {
                        if sample.a != want {
                            self.tally.bad_color += 1;
                        }
                    }
                    None => self.tally.bad_iteration_end += 1,
                }
                *self.tally.colors.entry(sample.a).or_default() += 1;
                self.iter_terminated = true;
                // ★两条颜色支（新配／复用）从 `$5237` 到 `$525F` 一路没有一枚动 C 的指令
                // （`DEC`、`LDA`、`STA`、`EOR`、`AND`、分支都不动），★所以带进下一枚 `$5167`
                // 的进位一律是 `$5237` 那枚 `ADC` 自己的进位出。
                self.next_carry = u16::from(self.iter_carry);
                self.next_carry_label = "上一枚的 $5237 ADC（两条颜色支都不清 C）";
            }
            _ => {}
        }
    }
}

// ── P325 探针 ──

/// P325 探针：★三块板上把「一次 `JSR` 造几枚」与「RNG 怎么走」摊开——逐次调用的账、
/// 枚数闭式、RNG 增量、`pos75` 链条、颜色与槽扫描。
#[test]
#[ignore = "P325 probe: how many fragments one JSR $510E makes and how the RNG steps, on three boards"]
fn probe_p325_fragment_count_and_rng() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p325_tables(&m);
    println!(
        "── ROM 表：count($52D0)={:?}  color($52DC)={:?}",
        tables.count, tables.color
    );
    println!(
        "   frag($526C) 80 枚按十六枚一组：\n     {:?}",
        tables.frag.chunks(16).collect::<Vec<&[u8]>>()
    );
    let mut tally = P325Tally::default();
    for index in [0usize, 1, 490] {
        let run = p325_frames(&mut m, &state, &cells[index].fliers, 2);
        let samples: usize = run.frames.iter().map(|frame| frame.samples.len()).sum();
        println!(
            "   cells[{}] 两帧指令数={} {}  样本数={}",
            index, run.frames[0].steps, run.frames[1].steps, samples,
        );
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    println!("   ★逐次调用：");
    for record in &tally.calls_log {
        println!(
            "     caller {:#06X} rng {:02X}/{:02X} 门={} 枚数={:>2} 环体={:>2} 用槽={:>2} 放弃={} pos75={:#04X} 新配={}",
            record.caller,
            record.rng_lo,
            record.rng_hi,
            record.gate,
            record.count,
            record.iterations,
            record.segments,
            record.giveups,
            record.pos75,
            record.fresh,
        );
    }
    println!(
        "   帧数={} 调用={} 枚数合计={} 环体={} 用槽={} 放弃={} 新配={} 复用={}",
        tally.frames,
        tally.calls,
        tally.sum_count,
        tally.iterations,
        tally.segments,
        tally.giveups,
        tally.fresh,
        tally.reused,
    );
    println!("   ★$5237 出进位的次数={}", tally.adc_carries);
    println!("   ★破口清单={:?}", tally.breaches());
    println!("   枚数初值分布={:?}", tally.count_hist);
    println!("   ★RNG 增量分布={:?}", tally.delta_hist);
    println!("   ★进位来路={:?}", tally.carry_source);
    println!("   pos75 进场分布={:?}", tally.pos75_hist);
    println!("   ★调用那一刻的 RNG 对子={:?}", tally.rng_at_call);
    println!("   ★$5237 出进位的次数={}", tally.adc_carries);
    println!(
        "   type={:?} 碎片种类={:?}",
        tally.type_hist, tally.frag_kinds
    );
    println!("   每枚试槽数={:?}", tally.scan_len_hist);
    println!("   用上槽的槽号={:?}", tally.slots_used);
    println!("   写进 shrp_color 的颜色={:?}", tally.colors);
}

/// P325 探针：★980 格普查——★枚数合计是否恰等于 P324 的段数 4,396，以及 RNG 增量的两档
/// 各是从哪一截带来的进位。
#[test]
#[ignore = "P325 probe: the per-JSR fragment count as a census over all 980 cells"]
fn probe_p325_fragment_count_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p325_tables(&m);
    let mut tally = P325Tally::default();
    for cell in &cells {
        let run = p325_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    println!(
        "── 帧数={} 调用={} 枚数合计={}",
        tally.frames, tally.calls, tally.sum_count
    );
    println!(
        "   环体={} 用槽={} 放弃={} 新配={} 复用={}",
        tally.iterations, tally.segments, tally.giveups, tally.fresh, tally.reused
    );
    println!("   ★$5237 出进位的次数={}", tally.adc_carries);
    println!("   ★破口清单={:?}", tally.breaches());
    println!("   枚数初值分布={:?}", tally.count_hist);
    println!("   枚数按调用现场分家={:?}", tally.count_by_caller);
    println!("   ★RNG 增量分布={:?}", tally.delta_hist);
    println!("   ★进位来路={:?}", tally.carry_source);
    println!("   pos75 进场分布={:?}", tally.pos75_hist);
    println!("   ★调用那一刻的 RNG 对子={:?}", tally.rng_at_call);
    println!("   ★$5237 出进位的次数={}", tally.adc_carries);
    println!("   type={:?}", tally.type_hist);
    println!("   碎片种类={:?}", tally.frag_kinds);
    println!("   调用现场到访={:?}", tally.caller_counts);
    println!("   每枚试槽数={:?}", tally.scan_len_hist);
    println!("   用上槽的槽号={:?}", tally.slots_used);
    println!("   写进 shrp_color 的颜色={:?}", tally.colors);
    println!("   每次调用的枚数与用槽（★前若干次）：");
    for record in tally.calls_log.iter().take(12) {
        println!(
            "     caller {:#06X} rng {:02X}/{:02X} 门={} 枚数={:>2} 环体={:>2} 用槽={:>2} 放弃={} pos75={:#04X} 新配={}",
            record.caller,
            record.rng_lo,
            record.rng_hi,
            record.gate,
            record.count,
            record.iterations,
            record.segments,
            record.giveups,
            record.pos75,
            record.fresh,
        );
    }
}

// ── P325 证人 ──

/// P325 证人一：一枚"应当是这样的取数指令"＝`(地址, 助记符, 操作数)`。
type P325LineWant = (u16, &'static str, &'static str);

/// P325 工装：会写进位标志的助记符——★`AND`/`EOR`/`ORA`/`BIT`/`INC`/`DEC`/分支/`LDA`/`STA`
/// 都不在其中（★`AND` 清 C 是 65C02 手册的说法，本后端不这么办，见证人一④）。
const P325_CARRY_WRITERS: [&str; 13] = [
    "ADC", "SBC", "ASL", "LSR", "ROL", "ROR", "CMP", "CPX", "CPY", "CLC", "SEC", "PLP", "RTI",
];

/// P325 工装：listing 里一截窗口内★会动进位标志的指令（按地址升序）。
fn p325_carry_writers(l: &Listing, from: u16, to: u16) -> Vec<(u16, String)> {
    let mut rows: Vec<(u16, String)> = Vec::new();
    for pc in from..=to {
        if let Some(line) = l.rows.get(&pc) {
            if P325_CARRY_WRITERS.contains(&line.mnemonic.as_str()) {
                rows.push((pc, line.mnemonic.clone()));
            }
        }
    }
    rows
}

/// P325 证人一：★只吃 listing，不跑机器——★"一次 `JSR $510E` 造几枚"这截机器逐行钉死。
///
/// * ①★枚数那截：`$5136..$513A` 四枚 `ASL A` 把 `type` 乘十六摆进 `shrp_type_x16`，
///   `$513D..$5140` 把 `Y`/`X` 压回栈里补上刚被 `PLA` 掉的返回地址，`$5141/$5143` 先把
///   `shrp_pos75` 摆成 `1`；
/// * ②★门的三枚：`$5146 LDA $42E5` → `$5149 LSR A` → `$514A AND #$03` → `$514C BNE $5153`，
///   ★不跳才走 `$514E/$5150` 把 `pos75` 改成 `$FF` ⇒ ★`pos75 == $FF ⟺ ((rng_hi >> 1) & 3) == 0`；
/// * ③★枚数那三枚：`$5156 LDA $42E4` → `$5159 AND #$03` → `$515B ADC $52D0,Y` → `$515E STA $52E6`，
///   紧跟 `$5161 LDX $52E5`＝★槽扫描从上一趟的结束处续；
/// * ④★三扇"谁会动 C"的窗（★这就是枚数闭式里那枚进位的出处）；
/// * ⑤★环体开头 `$5164..$5171` 六枚＝RNG 加 `$CF7B` 再加一枚进场的进位；★全 listing 里
///   `$42E4/$42E5` 在 `add_shrapnel` 内的写入者★只有这两枚；
/// * ⑥★碎片种类那截 `$5174..$5184`（`Y = frag_tab[(rng_lo & $0F) + type × 16]`，★预算 `$0F`）；
/// * ⑦★试槽那截 `$5186..$519C`（★到 14 回绕、`status < 3` 才用、占用就减预算、★预算归零后
///   `CPY #$03` 判大才强占，判小就 `JMP $525A`＝★放弃但仍算一枚）；
/// * ⑧★收尾 `$525A..$526B`（★`DEC $52E6` 由"用上下槽"与"放弃"两支★共用一个落点 ⇒
///   ★枚数与找不找得到槽无关）。
#[test]
fn the_count_of_a_spawn_comes_from_the_rng_pair_while_the_loop_counts_it_down_regardless_of_slots()
{
    let l = listing();
    // ── ① 入口到 pos75 复位 ──
    let head: [P325LineWant; 10] = [
        (0x5136, "ASL", "A"),
        (0x5137, "ASL", "A"),
        (0x5138, "ASL", "A"),
        (0x5139, "ASL", "A"),
        (0x513A, "STA", "$52E7"),
        (0x513D, "TYA", ""),
        (0x513E, "PHA", ""),
        (0x513F, "TXA", ""),
        (0x5140, "PHA", ""),
        (0x5141, "LDA", "#$01"),
    ];
    for (pc, mnemonic, operand) in head {
        let line = l.at(pc, "P325 证人一：入口那截");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x5143, "P325 证人一：pos75 复位")
            .expands("shrp_pos75", 0x52E0),
        "★★$5143 写的就是 shrp_pos75"
    );
    // ── ② pos75 那道门 ──
    let gate: [P325LineWant; 6] = [
        (0x5146, "LDA", "$42E5"),
        (0x5149, "LSR", "A"),
        (0x514A, "AND", "#$03"),
        (0x514C, "BNE", "$5153"),
        (0x514E, "LDA", "#$FF"),
        (0x5150, "STA", "$52E0"),
    ];
    for (pc, mnemonic, operand) in gate {
        let line = l.at(pc, "P325 证人一：pos75 的门");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ── ③ 枚数那三枚＋槽扫描的续点 ──
    let count: [P325LineWant; 6] = [
        (0x5153, "LDY", "$52E2"),
        (0x5156, "LDA", "$42E4"),
        (0x5159, "AND", "#$03"),
        (0x515B, "ADC", "$52D0,Y"),
        (0x515E, "STA", "$52E6"),
        (0x5161, "LDX", "$52E5"),
    ];
    for (pc, mnemonic, operand) in count {
        let line = l.at(pc, "P325 证人一：枚数那截");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ── ④★谁会动 C：三扇窗 ──
    // 门到枚数 ADC 之间★只有 `$5149 LSR A` 动 C ⇒ 枚数那枚 ADC 进场带的就是 rng_hi 的最低位。
    assert_eq!(
        p325_carry_writers(&l, 0x5146, 0x5159),
        vec![(0x5149u16, "LSR".to_string())],
        "★★枚数 ADC 之前唯一动 C 的是 $5149 LSR（★AND 在本后端不动 C）"
    );
    // 枚数 ADC 之后到环体的 `ADC #$7B` 之间★没人动 C ⇒ 头一枚弹片带的是枚数加法自己交出的进位。
    assert_eq!(
        p325_carry_writers(&l, 0x515C, 0x5166),
        Vec::<(u16, String)>::new(),
        "★★$515E STA/$5161 LDX 都不动 C"
    );
    // 放弃那一支：最后一枚动 C 的是 `$5198 CPY #$03`，★走得到 $519C 就说明它判小 ⇒ C=0。
    assert_eq!(
        p325_carry_writers(&l, 0x5191, 0x519B),
        vec![(0x5198u16, "CPY".to_string())],
        "★★走到放弃那一支时 C 由 CPY #$03 给定，★判小才走得到 $519C ⇒ C=0"
    );
    // 两条颜色支从 $523A 一路到 $525D★没有一枚动 C ⇒ 带进下一枚的就是 $5237 那枚 ADC 的进位出。
    assert_eq!(
        p325_carry_writers(&l, 0x523A, 0x525D),
        Vec::<(u16, String)>::new(),
        "★★$523D LDA/$5242 DEC/$5248 EOR/$524B AND/$5257 STA/$525A DEC 全都不动 C"
    );
    // ── ⑤ 环体开头＝RNG 推进，且★这是 add_shrapnel 里唯一写 RNG 的两枚 ──
    let loop_head: [P325LineWant; 6] = [
        (0x5164, "LDA", "$42E4"),
        (0x5167, "ADC", "#$7B"),
        (0x5169, "STA", "$42E4"),
        (0x516C, "LDA", "$42E5"),
        (0x516F, "ADC", "#$CF"),
        (0x5171, "STA", "$42E5"),
    ];
    for (pc, mnemonic, operand) in loop_head {
        let line = l.at(pc, "P325 证人一：环体开头");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    let inside = |pc: &u16| (0x510E..=0x526B).contains(pc);
    for rng_addr in [0x42E4u16, 0x42E5] {
        let writers: Vec<u16> = l
            .mentions
            .get(&rng_addr)
            .expect("RNG 两字节总有指名它的指令")
            .iter()
            .filter(|(pc, line)| inside(pc) && line.mnemonic == "STA")
            .map(|(pc, _line)| *pc)
            .collect();
        let want = if rng_addr == 0x42E4 { 0x5169 } else { 0x5171 };
        assert_eq!(
            writers,
            vec![want],
            "★★add_shrapnel（$510E..$526B）里写 {rng_addr:#06X} 的只有环体开头那一枚"
        );
    }
    // ── ⑥ 碎片种类与扫描预算 ──
    let kind: [P325LineWant; 9] = [
        (0x5174, "LDA", "$42E4"),
        (0x5177, "AND", "#$0F"),
        (0x5179, "CLC", ""),
        (0x517A, "ADC", "$52E7"),
        (0x517D, "TAY", ""),
        (0x517E, "LDA", "$526C,Y"),
        (0x5181, "TAY", ""),
        (0x5182, "LDA", "#$0F"),
        (0x5184, "STA", "$74"),
    ];
    for (pc, mnemonic, operand) in kind {
        let line = l.at(pc, "P325 证人一：碎片种类那截");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ── ⑦ 试槽那一圈 ──
    let scan: [P325LineWant; 12] = [
        (0x5186, "INX", ""),
        (0x5187, "CPX", "#$0E"),
        (0x5189, "BCC", "$518D"),
        (0x518B, "LDX", "#$00"),
        (0x518D, "LDA", "$5896,X"),
        (0x5190, "CMP", "#$03"),
        (0x5192, "BCC", "$519F"),
        (0x5194, "DEC", "$74"),
        (0x5196, "BNE", "$5186"),
        (0x5198, "CPY", "#$03"),
        (0x519A, "BCS", "$519F"),
        (0x519C, "JMP", "$525A"),
    ];
    for (pc, mnemonic, operand) in scan {
        let line = l.at(pc, "P325 证人一：试槽那一圈");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        l.at(0x5194, "P325 证人一：预算")
            .bytes
            .first()
            .copied()
            .unwrap_or_default(),
        0xC6,
        "★预算只被 `DEC $74` 减，★DEC 不动 C"
    );
    // ── ⑧ 收尾：★枚数由这里倒数，与找不找得到槽无关 ──
    let tail: [P325LineWant; 7] = [
        (0x525A, "DEC", "$52E6"),
        (0x525D, "BEQ", "$5262"),
        (0x525F, "JMP", "$5164"),
        (0x5262, "STX", "$52E5"),
        (0x5265, "LDX", "$52E3"),
        (0x5268, "LDY", "$52E4"),
        (0x526B, "RTS", ""),
    ];
    for (pc, mnemonic, operand) in tail {
        let line = l.at(pc, "P325 证人一：收尾那截");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ★`$5257`（写颜色）与 `$519C`（放弃）落在同一枚 `DEC $52E6` 上。
    assert_eq!(
        l.at(0x5257, "P325 证人一：写颜色").bytes.len() + l.at(0x525A, "x").bytes.len(),
        6,
        "★★$5257 是三字节 STA，紧接 $525A DEC ⇒ 用上下槽那一支也过这枚倒数"
    );
    // ★回环是 `JMP` 不是 `JSR`——★标志位原样带进下一枚的 `ADC #$7B`。
    assert!(
        l.at(0x525F, "P325 证人一：回环").is("JMP", "$5164"),
        "★★回环是 JMP（★不是 JSR）⇒ 上一枚的 C 直接落到下一枚的 ADC 上"
    );
    // ── ⑨ 三张表的机器码 + 槽扫描续点是两字节 ──
    let counts = l.at(0x52D0, "P325 证人一：数量表");
    assert!(counts.data, "★shrp_count_tab($52D0) 是数据行");
    assert_eq!(
        counts.bytes,
        vec![6u8, 3, 11, 14, 14],
        "★★shrp_count_tab($52D0) 五枚＝type 0..4 的枚数底"
    );
    let colors = l.at(0x52DC, "P325 证人一：颜色组");
    assert_eq!(
        colors.bytes,
        vec![7u8, 3, 8, 4],
        "★★shrp_color_sets($52DC) 四枚，★索引＝(rng_lo ^ rng_hi) & 3"
    );
    let speeds = l.at(0x52D5, "P325 证人一：速度掩码");
    assert_eq!(
        speeds.bytes.len(),
        7,
        "★★shrp_vel_mask($52D5) 是七枚（★按碎片种类取，不是按 type）"
    );
    let mut kinds: Vec<u8> = Vec::new();
    for row in 0..10u16 {
        let line = l.at(0x526C + row * 8, "P325 证人一：碎片种类表");
        assert!(line.data, "★★$526C 起十行都是数据行");
        kinds.extend_from_slice(&line.bytes);
    }
    assert_eq!(
        kinds.len(),
        P325_FRAG_ROWS,
        "★★shrp_frag_type($526C) 整表 80 枚"
    );
    assert_eq!(
        &kinds[32..48],
        [1u8, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6].as_slice(),
        "★★type 2 那一组十六枚（★本批只有 type 2 在造弹片）"
    );
    let slot_row = l.at(0x52E5, "P325 证人一：槽扫描的续点");
    assert!(
        slot_row.data && slot_row.bytes.len() == 2,
        "★shrp_prev_slot($52E5) 是两字节（listing 写 `.byte $00,$00`）"
    );
}

/// P325 证人二：★三块板各连跑两帧——★一次 `JSR $510E` 就是十二枚，一枚一环，每枚把 RNG
/// 推进 `$CF7B`。判据与实数全取自 `probe_p325_fragment_count_and_rng`：
///
/// * ★只有 `cells[490]` 造弹片，★一次调用（`$5628`）＝★86 枚样本＝`2 + 12 × 7`；
/// * ★枚数 `12 = (rng_lo & 3) + count_tab[2] + (rng_hi & 1)`（此处 `rng_lo=$10`、`rng_hi=$DD`
///   ⇒ `0 + 11 + 1`）——★那枚进位是 `$5149 LSR A` 留下的，★`AND` 在本后端不动它（证人一④）；
/// * ★环体十二次、★用槽十二次、★放弃零次 ⇒ ★枚数＝环体＝用槽；
/// * ★十二次 RNG 增量★全为 `$CF7B`（★`$CF7C` 一枚没有——每次进场的 C 都是 0）；
/// * ★`pos75` 进门是 `1`（门的读数 `(rng_hi >> 1) & 3 = 2 ≠ 0`）⇒ ★头一枚新配色、
///   余下十一枚复用同一枚 `$52E1` ⇒ ★`shrp_color` 十二枚全是 `$04`（`color_sets[3]`）；
/// * ★十二枚各试一格就中（槽 2..=13 依次各一枚）——★`shrp_prev_slot` 的续点在环里一路续着走。
#[test]
fn one_spawn_call_makes_its_fragments_one_loop_turn_each_and_steps_the_rng_once_each() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p325_tables(&m);
    assert_eq!(
        tables.count,
        [6u8, 3, 11, 14, 14],
        "★★shrp_count_tab($52D0) 现抄 ROM＝listing 的机器码"
    );
    assert_eq!(
        tables.color,
        [7u8, 3, 8, 4],
        "★★shrp_color_sets($52DC) 现抄 ROM＝listing 的机器码"
    );
    assert_eq!(
        &tables.frag[32..48],
        [1u8, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6].as_slice(),
        "★★shrp_frag_type($526C) 里 type 2 那一组"
    );
    let mut tally = P325Tally::default();
    let mut seen: Vec<(usize, usize)> = Vec::new();
    for index in [0usize, 1, 490] {
        let run = p325_frames(&mut m, &state, &cells[index].fliers, 2);
        let samples: usize = run.frames.iter().map(|frame| frame.samples.len()).sum();
        seen.push((index, samples));
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    assert_eq!(
        seen,
        vec![(0, 0), (1, 0), (490, 86)],
        "★★只有 cells[490] 造弹片；86 枚样本＝门 1＋枚数 1＋十二枚 × 七个结构点"
    );
    let breaches = tally.breaches();
    assert!(
        breaches.is_empty(),
        "★★十二枚的账本破口清单应为空，实际 {breaches:?}"
    );
    assert_eq!(tally.frames, 6, "★三块板 × 两帧");
    assert_eq!(
        (
            tally.calls,
            tally.sum_count,
            tally.iterations,
            tally.segments,
            tally.giveups
        ),
        (1, 12, 12, 12, 0),
        "★★一次 JSR 造十二枚：环体十二次、用槽十二次、放弃零次"
    );
    assert_eq!(
        tally.count_hist,
        [(12u8, 1usize)].into_iter().collect(),
        "★★枚数初值 12＝(rng_lo 0x10 & 3) + count_tab[2] 11 + C 1"
    );
    assert_eq!(
        tally.rng_at_call,
        [((0x10u8, 0xDDu8), 1usize)].into_iter().collect(),
        "★★调用那一刻的 RNG 对子"
    );
    assert_eq!(
        tally.delta_hist,
        [(P325_RNG_STEP, 12usize)].into_iter().collect(),
        "★★十二次推进全为 $CF7B（★$CF7C 一次都没出现）"
    );
    assert_eq!(
        tally.carry_source,
        [
            (
                ("JSR 入口（$515B ADC 的和不溢出 ⇒ 交出的 C=0）", 0u16),
                1usize
            ),
            (("上一枚的 $5237 ADC（两条颜色支都不清 C）", 0u16), 11usize),
        ]
        .into_iter()
        .collect(),
        "★十二步的进场进位全是 0"
    );
    assert_eq!(
        tally.adc_carries, 0,
        "★$5237 那枚 ADC 在这十二枚里一次都没出进位"
    );
    assert_eq!(
        tally.pos75_hist,
        [(1u8, 1usize)].into_iter().collect(),
        "★★进门 pos75 全为 1（★$FF 那一支本批没走过）"
    );
    assert_eq!(
        (tally.fresh, tally.reused),
        (1, 11),
        "★头一枚新配色、余下十一枚复用"
    );
    assert_eq!(
        tally.colors,
        [(4u8, 12usize)].into_iter().collect(),
        "★十二枚 shrp_color 全同＝color_sets[3] = $04"
    );
    assert_eq!(
        tally.scan_len_hist,
        [(1u8, 12usize)].into_iter().collect(),
        "★每枚都只试一格就找到空槽"
    );
    let want_slots: BTreeMap<u8, usize> = (2u8..=13).map(|slot| (slot, 1usize)).collect();
    assert_eq!(
        tally.slots_used, want_slots,
        "★★槽 2..=13 依次各一枚（★从 shrp_prev_slot 的下一格起）"
    );
    let kinds: Vec<u8> = tally.frag_kinds.keys().copied().collect();
    assert_eq!(kinds, vec![1u8, 2, 3, 4, 5, 6], "★碎片种类六枚全用上了");
    assert_eq!(
        tally.frag_kinds.values().sum::<usize>(),
        tally.segments,
        "★每枚记一次种类"
    );
    assert_eq!(
        tally.type_hist,
        [(2u8, 1usize)].into_iter().collect(),
        "★type 恒 2"
    );
}

/// P325 证人三：★九百八十格 × 两帧＝1,960 帧的普查——★"一次 `JSR` 造几枚"与 P324 的段数
/// ★逐枚对账。实数全取自 `probe_p325_fragment_count_census_over_cells`：
///
/// * ★调用★ **347** 次，★枚数合计★ **4,396** ＝ P324 证人三数到的段数★一枚不差；
///   ★算术也闭合：`231 × 12 + 116 × 14 = 4,396`；★放弃★零枚 ⇒ ★枚数＝环体＝用槽；
/// * ★枚数只有两档：`{12: 231, 14: 116}`，各自对应调用那一刻的两枚 RNG 对子
///   `($10,$DD) → 0 + 11 + 1` 与 `($2B,$06) → 3 + 11 + 0`——★`rng_hi` 一奇一偶，
///   ★闭式里那枚进位★两个方向都被钉住；
/// * ★RNG 增量★ **4,396** 步★全是 `$CF7B`（★`$CF7C` 一步都没有）；★来路账本
///   `入口 347 + $5237 那枚 ADC 4,049 = 4,396`，★而 `$5237` 出进位的次数★为 `0`；
/// * ★`pos75` 进门★全为 `1` ⇒ ★每调用恰一枚新配色（347 枚）＋★复用 4,049 枚，
///   ★`shrp_color` 四十三枚... （见下）全写成 `$04`；
/// * ★试槽 `{1 格: 4,164, 2 格: 232}`；★用上的槽 1..=13 全用上，★槽 3 最多（463）。
#[test]
fn every_spawn_over_the_nine_hundred_eighty_cell_ladder_pays_exactly_four_thousand_three_hundred_ninety_six(
) {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p325_tables(&m);
    let mut tally = P325Tally::default();
    for cell in &cells {
        let run = p325_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    assert_eq!(tally.frames, 1960, "★980 格 × 2 帧");
    let breaches = tally.breaches();
    assert!(
        breaches.is_empty(),
        "★★4,396 枚的账本破口清单应为空，实际 {breaches:?}"
    );
    assert_eq!(
        tally.calls, 347,
        "★347 次 JSR（★与 P324 数到的调用次数同一枚）"
    );
    assert_eq!(tally.sum_count, 4396, "★★枚数合计与 P324 的段数逐枚对上");
    assert_eq!(
        tally.segments, tally.sum_count,
        "★★放弃为零 ⇒ 每一枚都占上了一格，枚数＝用槽数＝段数"
    );
    assert_eq!(tally.giveups, 0, "★没有一枚被放弃");
    assert_eq!(tally.iterations, tally.sum_count, "★每枚恰好一圈环体");
    let want_count: BTreeMap<u8, usize> = [(12u8, 231usize), (14, 116)].into_iter().collect();
    assert_eq!(
        tally.count_hist, want_count,
        "★★枚数只有两档（count_tab[2] = 11 加上 (rng_lo & 3) 与那枚进位）"
    );
    assert_eq!(
        231 * 12 + 116 * 14,
        tally.sum_count,
        "★★算术闭合：231 × 12 + 116 × 14 = 4,396"
    );
    let want_rng: BTreeMap<(u8, u8), usize> = [((0x10u8, 0xDDu8), 231usize), ((0x2B, 0x06), 116)]
        .into_iter()
        .collect();
    assert_eq!(
        tally.rng_at_call, want_rng,
        "★★两枚 RNG 对子：rng_hi 一奇一偶 ⇒ 闭式里那枚进位两个方向都被钉住"
    );
    assert_eq!(
        tally.caller_counts,
        [(0x5628u16, 347usize)].into_iter().collect(),
        "★★仍然只有 $5628（弹片击中 flier 那一截）在造弹片"
    );
    assert_eq!(
        tally.delta_hist,
        [(P325_RNG_STEP, 4396usize)].into_iter().collect(),
        "★★4,396 步全为 $CF7B（★$CF7C 一步都没有）"
    );
    assert_eq!(
        tally.adc_carries, 0,
        "★$5237 那枚 ADC 一次都没出进位 ⇒ 这一批分不出「复用支带 C」与「新配支清 C」"
    );
    let want_carry: BTreeMap<(&str, u16), usize> = [
        (
            ("JSR 入口（$515B ADC 的和不溢出 ⇒ 交出的 C=0）", 0u16),
            347usize,
        ),
        (
            ("上一枚的 $5237 ADC（两条颜色支都不清 C）", 0u16),
            4049usize,
        ),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.carry_source, want_carry,
        "★★进场进位的来路：入口 347 ＋ 上一枚的 $5237 = 4,396"
    );
    assert_eq!(
        tally.pos75_hist,
        [(1u8, 347usize)].into_iter().collect(),
        "★★pos75 进门全为 1（★$FF 那一支本批没走过）"
    );
    assert_eq!(
        (tally.fresh, tally.reused),
        (347, 4049),
        "★每调用恰一枚新配色，余下复用"
    );
    assert_eq!(
        tally.fresh + tally.reused,
        tally.segments,
        "★每枚记一次颜色来路"
    );
    assert_eq!(
        tally.colors,
        [(4u8, 4396usize)].into_iter().collect(),
        "★★4,396 枚 shrp_color 全写成 $04"
    );
    let want_scan: BTreeMap<u8, usize> = [(1u8, 4164usize), (2, 232)].into_iter().collect();
    assert_eq!(
        tally.scan_len_hist, want_scan,
        "★★试槽格数：一格中 4,164 枚、两格才中 232 枚"
    );
    assert_eq!(
        tally.scan_len_hist.values().sum::<usize>(),
        tally.segments,
        "★每枚记一次试槽数"
    );
    let mut want_slots: BTreeMap<u8, usize> = (1u8..=13).map(|slot| (slot, 347usize)).collect();
    *want_slots
        .get_mut(&1)
        .unwrap_or_else(|| panic!("★槽 1 该有用上的时候")) = 116;
    *want_slots
        .get_mut(&3)
        .unwrap_or_else(|| panic!("★槽 3 该有用上的时候")) = 463;
    assert_eq!(
        tally.slots_used, want_slots,
        "★★槽 1..=13 全用上（★槽 1 只有 116 枚、槽 3 有 463 枚，其余各 347 枚）"
    );
    assert_eq!(
        tally.slots_used.values().sum::<usize>(),
        tally.segments,
        "★每枚记一次槽号"
    );
    let want_kinds: BTreeMap<u8, usize> = [
        (1u8, 694usize),
        (2, 810),
        (3, 1041),
        (4, 694),
        (5, 694),
        (6, 463),
    ]
    .into_iter()
    .collect();
    assert_eq!(tally.frag_kinds, want_kinds, "★★碎片种类的分布");
    assert_eq!(
        tally.type_hist,
        [(2u8, 347usize)].into_iter().collect(),
        "★type 恒 2"
    );
}

// ── P326 工装：★每枚弹片的两枚速度从哪来（排队：`xvel`/`yvel` 的闭式＋`vel_mask` 按种类核对）──

/// P326 工装：五张工具表的基址——★`shrp_vel_mask`（`$52D5`，**索引＝碎片种类**，七枚）、
/// `shrp_ypos_mask`（`$52BC`）与 `shrp_ypos_half`（`$52C1`）、`shrp_xpos_mask`（`$52C6`）与
/// `shrp_xpos_half`（`$52CB`）——★后四枚按调用者摆的 `type` 取。★表值一律现抄 ROM。
const P326_VEL_TAB: u16 = 0x52D5;
const P326_YPOS_MASK_TAB: u16 = 0x52BC;
const P326_YPOS_HALF_TAB: u16 = 0x52C1;
const P326_XPOS_MASK_TAB: u16 = 0x52C6;
const P326_XPOS_HALF_TAB: u16 = 0x52CB;
/// P326 工装：按 `type` 取的那四张表各有五枚；★速度掩码按碎片种类取＝七枚。
const P326_TYPES: usize = 5;
const P326_VEL_ENTRIES: usize = 7;

/// P326 工装：速度那截机器上的十二枚结构点（★采的都是**执行前**的状态）：
///
/// * `$51A4 LDA $42E5`——★一枚弹片的速度从这里开始，`Y`＝碎片种类；
/// * `$51AA STA $586C,X`——`A`＝写进 `shrp_xvel` 的那枚＝`rng_hi & vel_mask[种类]`；
/// * `$51B8 AND $52D5,Y`——`A`＝★五位穿 C 循环右移的结果，★还没掩码；
/// * `$51BB STA $5888,X`——`A`＝写进 `shrp_yvel` 的那枚；
/// * `$51C3 BCC`——`A`＝`shrp_type`，★`type >= 3` 才走那两枚 `ASL`；
/// * `$51C5 ASL $5888,X`／`$51C8 ASL $586C,X`——★两枚 `ASL`（★先 y 后 x）；
/// * `$51EB STA $586C,X`——★x 取负那一支的写回；
/// * `$521E STA $5888,X`——★y 取负那一支的写回；
/// * `$5222 CLC`——`A`＝弹片的 y 位置（★与 y 取负用的是同一枚数），此刻槽里那两枚速度已定；
/// * `$5230 STA $586C,X`——★终值 `shrp_xvel`（调用者的速度底已加进来）；
/// * `$523A STA $5888,X`——★终值 `shrp_yvel`。
const P326_WATCH: [u16; 12] = [
    0x51A4, 0x51AA, 0x51B8, 0x51BB, 0x51C3, 0x51C5, 0x51C8, 0x51EB, 0x521E, 0x5222, 0x5230, 0x523A,
];

/// P326 工装：`$51B0 ROL A` → `$51B1 LDA $42E4` → `$51B4..$51B7` 四枚 `ROR A`＝★五位穿 C 的
/// 循环右移。`ROL` 的 `A` 被紧跟的 `LDA` 盖掉，它交出的只有 `rng_hi` 的 bit7；`LDA` 不动 C
/// ⇒ 那枚位从最高位灌进 `rng_lo`，四步之后落到 bit4。
fn p326_rotate5(rng_lo: u8, rng_hi: u8) -> u8 {
    let mut carry = rng_hi >> 7;
    let mut value = rng_lo;
    for _ in 0..4 {
        let next = value & 1;
        value = (value >> 1) | (carry << 7);
        carry = next;
    }
    value
}

/// P326 工装：一枚结构点的实录（★表值在采样那一刻现抄 ROM）。
#[derive(Clone, Copy)]
struct P326Sample {
    pc: u16,
    a: u8,
    x: u8,
    y: u8,
    /// ★采样那一刻的进位旗——本批只有 `$523A` 那一枚承重（★`$5237 ADC` 交出的进位）。
    c: bool,
    /// `[$42E4]`/`[$42E5]`（★这一枚弹片从头到尾 RNG 不动，P325 已证）。
    rng_lo: u8,
    rng_hi: u8,
    /// `[$52E2]` `shrp_type`（★调用者摆的）。
    spawn_type: u8,
    /// `[$586C+X]` 该槽 `shrp_xvel`（采样那一刻的内存值）。
    slot_xvel: u8,
    /// `[$5888+X]` 该槽 `shrp_yvel`。
    slot_yvel: u8,
    /// `[$52EB]` 调用者摆的 x 轴速度底。
    base_x: u8,
    /// `[$52EC]` 调用者摆的 y 轴速度底。
    base_y: u8,
    /// 采样那刻现抄的表值：前八枚结构点→`vel_mask[Y]`（★`Y` 此刻是碎片种类），
    /// 后四枚→`ypos_mask[type]`（★`$51D8 LDY $52E2` 之后 `Y` 换成了 `type`）。
    table: u8,
    /// 本帧最近一枚到访过的 `JSR $510E` 现场；没见过＝`0xFFFF`。
    caller: u16,
}

/// P326 工装：一帧的实录。
struct P326Frame {
    steps: u32,
    samples: Vec<P326Sample>,
}

/// P326 工装：在当前板上走一帧，只盯 [`P326_WATCH`] 那十二个点。
fn p326_frame_now(m: &mut SemanticMachine) -> P326Frame {
    arm_call(m, P319_UPDATES_ENTRY);
    let mut samples: Vec<P326Sample> = Vec::new();
    let mut steps = 0u32;
    let mut reached = false;
    let mut last_caller = 0xFFFFu16;
    for step_index in 0..1_200_000u32 {
        let pc = m.cpu.pc;
        if P326_WATCH.contains(&pc) {
            let x = m.cpu.x;
            let spawn_type = m.peek(0x52E2);
            let table = match pc {
                0x521E | 0x5222 | 0x5230 | 0x523A => {
                    m.peek(P326_YPOS_MASK_TAB + usize::from(spawn_type).min(P326_TYPES - 1) as u16)
                }
                _ => m.peek(P326_VEL_TAB + usize::from(m.cpu.y).min(P326_VEL_ENTRIES - 1) as u16),
            };
            samples.push(P326Sample {
                pc,
                a: m.cpu.a,
                x,
                y: m.cpu.y,
                c: m.cpu.c,
                rng_lo: m.peek(0x42E4),
                rng_hi: m.peek(0x42E5),
                spawn_type,
                slot_xvel: m.peek(0x586C + u16::from(x)),
                slot_yvel: m.peek(0x5888 + u16::from(x)),
                base_x: m.peek(0x52EB),
                base_y: m.peek(0x52EC),
                table,
                caller: last_caller,
            });
        }
        if P324_CALLERS.contains(&pc) {
            last_caller = pc;
        }
        if pc == RETURN_STUB {
            reached = true;
            steps = step_index;
            break;
        }
        m.step();
        if m.cpu.crashed {
            panic!(
                "P326 连跑走查把机器跑崩在 pc {:#06X}（帧内第 {} 条指令）",
                m.cpu.pc, step_index
            );
        }
    }
    assert!(reached, "P326：从 $427A 走 1,200,000 条指令也没回到返回桩");
    P326Frame { steps, samples }
}

/// P326 工装：一次连跑 `frames` 帧（帧与帧之间不复位）。
struct P326Run {
    frames: Vec<P326Frame>,
}

/// P326 工装：复位、摆 flier、拆熔，★连走 `frames` 帧的实录。
fn p326_frames(
    m: &mut SemanticMachine,
    state: &P316State,
    fliers: &[Flier; FLIER_SLOTS],
    frames: usize,
) -> P326Run {
    p316_restore(m, state);
    p307_write_fliers(m, fliers);
    let was_fused = m.defuse_routines(true);
    let frames = (0..frames).map(|_| p326_frame_now(m)).collect();
    m.defuse_routines(was_fused);
    P326Run { frames }
}

/// P326 工装：把一截表整段抄下来。
fn p326_copy_table(m: &SemanticMachine, base: u16, out: &mut [u8]) {
    for (index, slot) in out.iter_mut().enumerate() {
        *slot = m.peek(base + index as u16);
    }
}

/// P326 工装：现抄 ROM 的五张表。
struct P326Tables {
    vel: [u8; P326_VEL_ENTRIES],
    ypos_mask: [u8; P326_TYPES],
    ypos_half: [u8; P326_TYPES],
    xpos_mask: [u8; P326_TYPES],
    xpos_half: [u8; P326_TYPES],
}

/// P326 工装：五张表一起抄（★证人拿它与 listing 的机器码对）。
fn p326_tables(m: &SemanticMachine) -> P326Tables {
    let mut vel = [0u8; P326_VEL_ENTRIES];
    let mut ypos_mask = [0u8; P326_TYPES];
    let mut ypos_half = [0u8; P326_TYPES];
    let mut xpos_mask = [0u8; P326_TYPES];
    let mut xpos_half = [0u8; P326_TYPES];
    p326_copy_table(m, P326_VEL_TAB, &mut vel);
    p326_copy_table(m, P326_YPOS_MASK_TAB, &mut ypos_mask);
    p326_copy_table(m, P326_YPOS_HALF_TAB, &mut ypos_half);
    p326_copy_table(m, P326_XPOS_MASK_TAB, &mut xpos_mask);
    p326_copy_table(m, P326_XPOS_HALF_TAB, &mut xpos_half);
    P326Tables {
        vel,
        ypos_mask,
        ypos_half,
        xpos_mask,
        xpos_half,
    }
}

/// P326 工装：一枚弹片速度的账（探针逐枚打印，证人只看破口与分布）。
#[derive(Clone, Copy, Debug)]
struct P326FragmentRecord {
    caller: u16,
    slot: u8,
    kind: u8,
    mask: u8,
    spawn_type: u8,
    rng_lo: u8,
    rng_hi: u8,
    /// `$51AA` 写进 `shrp_xvel` 的那枚。
    x_pre: u8,
    /// `$51B8` 那一刻的 `A`（★还没掩码）。
    rotated: u8,
    /// `$51BB` 写进 `shrp_yvel` 的那枚。
    y_pre: u8,
    /// `type >= 3` 那两枚 `ASL` 是否到访。
    asl: bool,
    x_neg: bool,
    y_neg: bool,
    /// `$5222` 那一刻的 `A`＝弹片的 y 位置。
    ypos: u8,
    base_x: u8,
    base_y: u8,
    /// `$5230`／`$523A` 写回的终值。
    x_final: u8,
    y_final: u8,
}

/// P326 工装：★一枚一帧的账本——★速度闭式、两支取负、双 `ASL` 的门、调用者的速度底。
#[derive(Default)]
struct P326Tally {
    /// 吞下的帧数。
    frames: usize,
    /// 走完的弹片枚数（★到 `$523A`）。
    fragments: usize,
    /// x 取负那一支的到访次数。
    x_neg_visits: usize,
    /// y 取负那一支的到访次数。
    y_neg_visits: usize,
    /// ★`type >= 3` 那两枚 `ASL` 的到访次数（★本批应为 0＝盲点）。
    asl_visits: usize,
    // ── 破口 ──
    /// ★`A($51AA) != rng_hi & vel_mask[种类]`。
    bad_x_pre: usize,
    /// ★`A($51B8)` 与五位穿 C 的循环右移不合。
    bad_rotate: usize,
    /// ★`A($51BB) != 移位结果 & vel_mask[种类]`。
    bad_y_pre: usize,
    /// ★`A($51BB) != (rng_lo >> 4) & vel_mask[种类]`（★掩码把穿 C 那枚位全抹掉的等价式）。
    bad_y_shortcut: usize,
    /// ★采样那一刻现抄的表值与按种类/按 type 算的不合（★索引走错寄存器）。
    bad_table_index: usize,
    /// ★碎片种类越出七枚速度掩码之外。
    bad_kind_range: usize,
    /// ★两枚 `ASL` 的到访与 `type >= 3` 不合，或只到访一枚。
    bad_asl_gate: usize,
    /// ★`A($51EB) != -xvel`（★含进场的那枚 C）。
    bad_x_neg: usize,
    /// ★`A($521E) != -yvel`（★`type == 4` 那一支多带一枚进场位）。
    bad_y_neg: usize,
    /// ★x 取负支的到访 ⟺ `masked_x < xpos_half[type]` 不合。
    bad_x_sign_link: usize,
    /// ★y 取负支的到访 ⟺ `type == 4` 或 `ypos < ypos_half[type]` 不合。
    bad_y_sign_link: usize,
    /// ★`A($5222) != ((rng_lo ^ rng_hi) >> 4) & ypos_mask[type]`。
    bad_ypos: usize,
    /// ★`$5222` 读回的槽速度 ≠ 缩放＋取负之后的预测。
    bad_slot_store: usize,
    /// ★`A($5230) != 调用者的 x 底 + 带符号 xvel`。
    bad_x_final: usize,
    /// ★`A($523A) != 调用者的 y 底 + 带符号 yvel`。
    bad_y_final: usize,
    /// ★`$5237` 交出进位的枚数——★P327 的对照组承重在这儿。
    carries_at_523a: usize,
    /// ★调用者的 y 底是 `$00` 却交出进位（★P327 的闭式：★`$00 + 带符号速度 < $100`★恒成立）。
    bad_carry_on_a_zero_base: usize,
    /// ★上一枚弹片没走到 `$523A` 就开了下一枚（★配账口径错）。
    bad_unclosed: usize,
    /// ★采到样本却没有对应的弹片开头（★`$51A4` 漏采）。
    bad_orphan: usize,
    // ── 分布 ──
    /// 碎片种类分布。
    kinds: BTreeMap<u8, usize>,
    /// ★`(种类, 掩码)` 分布——★掩码按种类取值这件事的实数账。
    mask_by_kind: BTreeMap<(u8, u8), usize>,
    /// `$51AA` 写进去的 x 初值分布。
    x_pre_hist: BTreeMap<u8, usize>,
    /// `$51BB` 写进去的 y 初值分布。
    y_pre_hist: BTreeMap<u8, usize>,
    /// 终值 `shrp_xvel` 分布。
    x_final_hist: BTreeMap<u8, usize>,
    /// 终值 `shrp_yvel` 分布。
    y_final_hist: BTreeMap<u8, usize>,
    /// 弹片 y 位置分布。
    ypos_hist: BTreeMap<u8, usize>,
    /// ★调用者摆的两枚速度底 `(x, y)` 分布。
    bases: BTreeMap<(u8, u8), usize>,
    /// 调用现场到访次数。
    caller_counts: BTreeMap<u16, usize>,
    /// 调用者摆的 `shrp_type`。
    type_hist: BTreeMap<u8, usize>,
    /// 逐枚弹片的账。
    log: Vec<P326FragmentRecord>,
}

impl P326Tally {
    /// 破口清单（★只列非零的那几枚）——证人钉的就是「这张表为空」。
    fn breaches(&self) -> Vec<(&'static str, usize)> {
        let rows: [(&'static str, usize); 17] = [
            ("x 初值闭式错", self.bad_x_pre),
            ("五位穿 C 的移位算错", self.bad_rotate),
            ("y 初值闭式错", self.bad_y_pre),
            ("y 的 >>4 等价式错", self.bad_y_shortcut),
            ("表索引走错寄存器", self.bad_table_index),
            ("种类越出掩码表", self.bad_kind_range),
            ("双 ASL 的门不合", self.bad_asl_gate),
            ("x 取负算错", self.bad_x_neg),
            ("y 取负算错", self.bad_y_neg),
            ("x 取负支的来路不正", self.bad_x_sign_link),
            ("y 取负支的来路不正", self.bad_y_sign_link),
            ("y 位置闭式错", self.bad_ypos),
            ("槽里读回的速度不合", self.bad_slot_store),
            ("x 终值闭式错", self.bad_x_final),
            ("y 终值闭式错", self.bad_y_final),
            ("y 底为 0 却出了进位", self.bad_carry_on_a_zero_base),
            ("弹片没收尾/样本没开头", self.bad_unclosed + self.bad_orphan),
        ];
        rows.into_iter().filter(|(_, count)| *count != 0).collect()
    }

    /// 吞下一帧（★一枚弹片不跨帧：`$510E..$526B` 是一截子程序）。
    fn absorb(&mut self, frame: &P326Frame, tables: &P326Tables) {
        self.frames += 1;
        let mut walker = P326Walker {
            tally: self,
            tables,
            open: false,
            slot: 0,
            kind: 0,
            mask: 0,
            spawn_type: 0,
            rng_lo: 0,
            rng_hi: 0,
            x_pre: 0,
            rotated: 0,
            y_pre: 0,
            asl_seen: 0,
            asl: false,
            x_neg: false,
            y_neg: false,
            ypos: 0,
            base_x: 0,
            base_y: 0,
            x_final: 0,
            caller: 0xFFFF,
        };
        for sample in &frame.samples {
            walker.feed(sample);
        }
        walker.close_fragment();
    }
}

/// P326 工装：一帧账本的下手机——★一枚弹片的速度账寄在这儿。
struct P326Walker<'a> {
    tally: &'a mut P326Tally,
    tables: &'a P326Tables,
    open: bool,
    slot: u8,
    kind: u8,
    mask: u8,
    spawn_type: u8,
    rng_lo: u8,
    rng_hi: u8,
    x_pre: u8,
    rotated: u8,
    y_pre: u8,
    /// `$51C5`/`$51C8` 各自到访过没有（★两枚必须同来同去）。
    asl_seen: u8,
    asl: bool,
    x_neg: bool,
    y_neg: bool,
    ypos: u8,
    base_x: u8,
    base_y: u8,
    /// `$5230` 写回的终值 `shrp_xvel`（★下一枚 `$523A` 才配成整对）。
    x_final: u8,
    caller: u16,
}

impl<'a> P326Walker<'a> {
    /// 种类 → 掩码（★越界算破口，取值按最后一枚夹住以免 panic）。
    fn mask_of(&mut self, kind: u8) -> u8 {
        if usize::from(kind) >= P326_VEL_ENTRIES {
            self.tally.bad_kind_range += 1;
            return self.tables.vel[P326_VEL_ENTRIES - 1];
        }
        self.tables.vel[usize::from(kind)]
    }

    /// `type` → 按 type 取的那四张表的下标（★越界算破口）。
    fn type_index(&mut self) -> usize {
        let index = usize::from(self.spawn_type);
        if index >= P326_TYPES {
            self.tally.bad_kind_range += 1;
            return P326_TYPES - 1;
        }
        index
    }

    /// `type >= 3` 那两枚 `ASL` 之后的缩放值。
    fn scaled(&self) -> (u8, u8) {
        if self.asl {
            (self.x_pre << 1, self.y_pre << 1)
        } else {
            (self.x_pre, self.y_pre)
        }
    }

    /// 结束一枚弹片：★没走到 `$523A` 就是配账口径错。
    fn close_fragment(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        self.tally.bad_unclosed += 1;
    }

    /// 走一步账。
    fn feed(&mut self, sample: &P326Sample) {
        match sample.pc {
            0x51A4 => {
                self.close_fragment();
                self.slot = sample.x;
                self.kind = sample.y;
                let mask = self.mask_of(sample.y);
                self.mask = mask;
                self.spawn_type = sample.spawn_type;
                self.rng_lo = sample.rng_lo;
                self.rng_hi = sample.rng_hi;
                self.x_pre = 0;
                self.rotated = 0;
                self.y_pre = 0;
                self.asl_seen = 0;
                self.asl = false;
                self.x_neg = false;
                self.y_neg = false;
                self.ypos = 0;
                self.base_x = sample.base_x;
                self.base_y = sample.base_y;
                self.x_final = 0;
                self.caller = sample.caller;
                if sample.table != self.mask {
                    self.tally.bad_table_index += 1;
                }
                *self.tally.kinds.entry(self.kind).or_default() += 1;
                *self
                    .tally
                    .mask_by_kind
                    .entry((self.kind, self.mask))
                    .or_default() += 1;
                *self.tally.type_hist.entry(self.spawn_type).or_default() += 1;
                *self.tally.caller_counts.entry(self.caller).or_default() += 1;
                self.open = true;
            }
            0x51AA => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                if sample.table != self.mask {
                    self.tally.bad_table_index += 1;
                }
                if sample.a != self.rng_hi & self.mask {
                    self.tally.bad_x_pre += 1;
                }
                self.x_pre = sample.a;
                *self.tally.x_pre_hist.entry(sample.a).or_default() += 1;
            }
            0x51B8 => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                let want = p326_rotate5(self.rng_lo, self.rng_hi);
                if sample.a != want {
                    self.tally.bad_rotate += 1;
                }
                self.rotated = sample.a;
            }
            0x51BB => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                if sample.a != self.rotated & self.mask {
                    self.tally.bad_y_pre += 1;
                }
                if sample.a != (self.rng_lo >> 4) & self.mask {
                    self.tally.bad_y_shortcut += 1;
                }
                self.y_pre = sample.a;
                *self.tally.y_pre_hist.entry(sample.a).or_default() += 1;
            }
            0x51C3 => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                self.asl = sample.a >= 3;
                if sample.a != self.spawn_type {
                    self.tally.bad_asl_gate += 1;
                }
            }
            0x51C5 => {
                self.asl_seen |= 1;
                self.tally.asl_visits += 1;
            }
            0x51C8 => {
                self.asl_seen |= 2;
                if self.asl_seen != 3 {
                    self.tally.bad_asl_gate += 1;
                }
            }
            0x51EB => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                let (scaled_x, _) = self.scaled();
                if sample.a != scaled_x.wrapping_neg() {
                    self.tally.bad_x_neg += 1;
                }
                if sample.slot_xvel != scaled_x {
                    self.tally.bad_slot_store += 1;
                }
                self.x_neg = true;
                self.tally.x_neg_visits += 1;
            }
            0x521E => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                let (_, scaled_y) = self.scaled();
                // ★`$520D CPY #$04` 在 `type == 4` 时交出 C=1（`BEQ` 只看 Z，那枚 C 一路带到
                // ★`$521C ADC #$01`）⇒ 那一支算出的是 `1 - yvel`，不是 `-yvel`。
                let carry_in = u8::from(self.spawn_type == 4);
                if sample.a != scaled_y.wrapping_neg().wrapping_add(carry_in) {
                    self.tally.bad_y_neg += 1;
                }
                if sample.slot_yvel != scaled_y {
                    self.tally.bad_slot_store += 1;
                }
                self.y_neg = true;
                self.tally.y_neg_visits += 1;
            }
            0x5222 => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                let index = self.type_index();
                let xor = self.rng_lo ^ self.rng_hi;
                if sample.a != (xor >> 4) & self.tables.ypos_mask[index] {
                    self.tally.bad_ypos += 1;
                }
                if sample.table != self.tables.ypos_mask[index] {
                    self.tally.bad_table_index += 1;
                }
                self.ypos = sample.a;
                *self.tally.ypos_hist.entry(sample.a).or_default() += 1;
                // ★两支取负各自的门：x 看 P324 那枚掩码后位移，y 看这一枚 y 位置。
                let masked_x = xor & self.tables.xpos_mask[index];
                let want_x_neg = masked_x < self.tables.xpos_half[index];
                if want_x_neg != self.x_neg {
                    self.tally.bad_x_sign_link += 1;
                }
                let want_y_neg = self.spawn_type == 4 || self.ypos < self.tables.ypos_half[index];
                if want_y_neg != self.y_neg {
                    self.tally.bad_y_sign_link += 1;
                }
                let (scaled_x, scaled_y) = self.scaled();
                let want_x = if self.x_neg {
                    scaled_x.wrapping_neg()
                } else {
                    scaled_x
                };
                let want_y = if self.y_neg {
                    scaled_y
                        .wrapping_neg()
                        .wrapping_add(u8::from(self.spawn_type == 4))
                } else {
                    scaled_y
                };
                if sample.slot_xvel != want_x || sample.slot_yvel != want_y {
                    self.tally.bad_slot_store += 1;
                }
            }
            0x5230 => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                if sample.a != self.base_x.wrapping_add(sample.slot_xvel) {
                    self.tally.bad_x_final += 1;
                }
                self.x_final = sample.a;
                *self.tally.x_final_hist.entry(sample.a).or_default() += 1;
            }
            0x523A => {
                if !self.open {
                    self.tally.bad_orphan += 1;
                    return;
                }
                if sample.a != self.base_y.wrapping_add(sample.slot_yvel) {
                    self.tally.bad_y_final += 1;
                }
                // ★P327：`$5237 ADC $5888,X`★就在这一刻交出进位。★调用者的 y 底是 `$00`
                // ★⇒ `[$52EC] + 带符号速度 < $100`★恒成立 ⇒ 这一列★必须一枚进位都没有。
                if sample.c {
                    self.tally.carries_at_523a += 1;
                    if self.base_y == 0 {
                        self.tally.bad_carry_on_a_zero_base += 1;
                    }
                }
                *self.tally.y_final_hist.entry(sample.a).or_default() += 1;
                *self
                    .tally
                    .bases
                    .entry((self.base_x, self.base_y))
                    .or_default() += 1;
                self.open = false;
                self.tally.fragments += 1;
                self.tally.log.push(P326FragmentRecord {
                    caller: self.caller,
                    slot: self.slot,
                    kind: self.kind,
                    mask: self.mask,
                    spawn_type: self.spawn_type,
                    rng_lo: self.rng_lo,
                    rng_hi: self.rng_hi,
                    x_pre: self.x_pre,
                    rotated: self.rotated,
                    y_pre: self.y_pre,
                    asl: self.asl,
                    x_neg: self.x_neg,
                    y_neg: self.y_neg,
                    ypos: self.ypos,
                    base_x: self.base_x,
                    base_y: self.base_y,
                    x_final: self.x_final,
                    y_final: sample.a,
                });
            }
            _ => {}
        }
    }
}

// ── P326 探针 ──

/// P326 探针：★三块板上把「每枚弹片的两枚速度从哪来」摊开——逐枚的速度账、两支取负、
/// 双 `ASL` 的门、调用者摆的速度底。
#[test]
#[ignore = "P326 probe: where a fragment's two velocities come from, on three boards"]
fn probe_p326_fragment_velocities() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p326_tables(&m);
    println!(
        "── ROM 表：vel($52D5)={:?}  ypos_mask($52BC)={:?}  ypos_half($52C1)={:?}",
        tables.vel, tables.ypos_mask, tables.ypos_half
    );
    println!(
        "   xpos_mask($52C6)={:?}  xpos_half($52CB)={:?}",
        tables.xpos_mask, tables.xpos_half
    );
    let mut tally = P326Tally::default();
    for index in [0usize, 1, 490] {
        let run = p326_frames(&mut m, &state, &cells[index].fliers, 2);
        let samples: usize = run.frames.iter().map(|frame| frame.samples.len()).sum();
        println!(
            "   cells[{}] 两帧指令数={} {}  样本数={}",
            index, run.frames[0].steps, run.frames[1].steps, samples,
        );
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    println!("   ★逐枚弹片：");
    for record in &tally.log {
        println!(
            "     现场{:#06X} 槽{:>2} 种类{} 掩码{:02X} type{} rng {:02X}/{:02X} x初{:>3} 移位{:02X} y初{:>3} ASL={} x负={} y负={} ypos={:>2} 底({:>3},{:>3}) 终({:>3},{:>3})",
            record.caller,
            record.slot,
            record.kind,
            record.mask,
            record.spawn_type,
            record.rng_lo,
            record.rng_hi,
            record.x_pre,
            record.rotated,
            record.y_pre,
            record.asl,
            record.x_neg,
            record.y_neg,
            record.ypos,
            record.base_x,
            record.base_y,
            record.x_final,
            record.y_final,
        );
    }
    println!(
        "   帧数={} 弹片={} x取负={} y取负={} 双ASL={}",
        tally.frames, tally.fragments, tally.x_neg_visits, tally.y_neg_visits, tally.asl_visits
    );
    println!("   ★破口清单={:?}", tally.breaches());
    println!("   ★(种类,掩码)={:?}", tally.mask_by_kind);
    println!("   x 初值={:?}", tally.x_pre_hist);
    println!("   y 初值={:?}", tally.y_pre_hist);
    println!("   ★终值 xvel={:?}", tally.x_final_hist);
    println!("   ★终值 yvel={:?}", tally.y_final_hist);
    println!("   ypos={:?}", tally.ypos_hist);
    println!("   ★调用者的速度底={:?}", tally.bases);
    println!("   type={:?} 种类={:?}", tally.type_hist, tally.kinds);
    println!("   调用现场到访={:?}", tally.caller_counts);
}

/// P326 探针：★980 格普查——★速度闭式、两支取负的门、`vel_mask` 按种类取值是否一枚不破。
#[test]
#[ignore = "P326 probe: the fragment velocity closed form as a census over all 980 cells"]
fn probe_p326_velocity_census_over_cells() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p326_tables(&m);
    let mut tally = P326Tally::default();
    for cell in &cells {
        let run = p326_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    println!(
        "── 帧数={} 弹片={} x取负={} y取负={} 双ASL={}",
        tally.frames, tally.fragments, tally.x_neg_visits, tally.y_neg_visits, tally.asl_visits
    );
    println!("   ★破口清单={:?}", tally.breaches());
    println!("   ★(种类,掩码)={:?}", tally.mask_by_kind);
    println!("   种类={:?}", tally.kinds);
    println!("   x 初值={:?}", tally.x_pre_hist);
    println!("   y 初值={:?}", tally.y_pre_hist);
    println!("   ★终值 xvel={:?}", tally.x_final_hist);
    println!("   ★终值 yvel={:?}", tally.y_final_hist);
    println!("   ypos={:?}", tally.ypos_hist);
    println!("   ★调用者的速度底={:?}", tally.bases);
    println!("   type={:?}", tally.type_hist);
    println!("   调用现场到访={:?}", tally.caller_counts);
    println!("   逐枚（★前若干枚）：");
    for record in tally.log.iter().take(12) {
        println!(
            "     现场{:#06X} 槽{:>2} 种类{} 掩码{:02X} type{} rng {:02X}/{:02X} x初{:>3} 移位{:02X} y初{:>3} ASL={} x负={} y负={} ypos={:>2} 底({:>3},{:>3}) 终({:>3},{:>3})",
            record.caller,
            record.slot,
            record.kind,
            record.mask,
            record.spawn_type,
            record.rng_lo,
            record.rng_hi,
            record.x_pre,
            record.rotated,
            record.y_pre,
            record.asl,
            record.x_neg,
            record.y_neg,
            record.ypos,
            record.base_x,
            record.base_y,
            record.x_final,
            record.y_final,
        );
    }
}

// ── P326 证人 ──

/// P326 工装：会写进位标志的助记符（★`LDA`/`STA`/`PHA`/`PLA`/`EOR`/`AND`/`BIT`/`DEC`/分支都不
/// 在其中——★这正是 `$51AD..$51B7` 那五位能穿 C 串起来的前提）。
const P326_CARRY_WRITERS: [&str; 13] = [
    "ADC", "SBC", "ASL", "LSR", "ROL", "ROR", "CMP", "CPX", "CPY", "CLC", "SEC", "PLP", "RTI",
];

/// P326 工装：listing 里一截窗口内★会动进位标志的指令（按地址升序）。
fn p326_carry_writers(l: &Listing, from: u16, to: u16) -> Vec<(u16, String)> {
    let mut rows: Vec<(u16, String)> = Vec::new();
    for pc in from..=to {
        if let Some(line) = l.rows.get(&pc) {
            if P326_CARRY_WRITERS.contains(&line.mnemonic.as_str()) {
                rows.push((pc, line.mnemonic.clone()));
            }
        }
    }
    rows.sort_unstable();
    rows
}

/// P326 工装：listing 里 `add_shrapnel`（`$510E..$526B`）之内★点名某个槽数组的所有地址。
fn p326_slot_writers(l: &Listing, addr: u16) -> Vec<u16> {
    let inside = |pc: &u16| (0x510E..=0x526B).contains(pc);
    let mut rows: Vec<u16> = l
        .mentions
        .get(&addr)
        .expect("槽数组总有指名它的指令")
        .iter()
        .filter(|(pc, _line)| inside(pc))
        .map(|(pc, _line)| *pc)
        .collect();
    rows.sort_unstable();
    rows
}

/// P326 证人一：★只吃 listing，不跑机器——★"一枚弹片的两枚速度从哪来"这截机器逐行钉死。
///
/// * ①★用槽那一支的开头 `$519F/$51A0/$51A3`：★`shrp_status` 写的是碎片种类，`TAY` 之后
///   ★`Y` 就是种类——★后面两枚 `AND $52D5,Y` 拿它当速度掩码的下标；
/// * ②★x 初值三枚 `$51A4/$51A7/$51AA`：`shrp_xvel = rng_hi & vel_mask[种类]`；
/// * ③★五位穿 C 那九枚 `$51AD..$51BB`：`ROL A` 交出 `rng_hi` 的 bit7，`LDA $42E4`★不动 C，
///   四枚 `ROR A` 把它一路送到 bit4 ⇒ `shrp_yvel = 移位结果 & vel_mask[种类]`；
/// * ④★七枚速度掩码★全不超过 `$0F` ⇒ ★穿进来的那枚 bit4★永远被掩码抹掉 ⇒
///   ★`shrp_yvel` 根本不吃 `rng_hi`，且等价于 `(rng_lo >> 4) & vel_mask[种类]`；
/// * ⑤★`type >= 3` 才走的两枚 `ASL`（★先 `yvel` 后 `xvel`）；
/// * ⑥★x 取负支 `$51DE..$51EB`：★进场那枚 C 是 `$51DE CMP` 交的，`BCS` 没跳就是 0；
/// * ⑦★y 位置与 y 取负支 `$5205..$5222`：★`$520D CPY #$04` 在 `type == 4` 时交出 C=1，
///   而 `$520F` 是看 Z 的 `BEQ` ⇒ ★那一支算出的是 `1 - yvel`（★本批零到访＝盲点）；
/// * ⑧★速度两枚在 `add_shrapnel` 里各有★六枚到访者，★一一对称；
/// * ⑨★终值两截：加调用者的速度底之前各有一枚 `CLC`。
#[test]
fn a_fragment_takes_both_velocities_from_the_rng_pair_under_a_mask_indexed_by_its_kind() {
    let l = listing();
    // ── ① 用槽那一支的开头：status 写种类，TAY 把种类交出去当掩码下标 ──
    let head: [P325LineWant; 3] = [
        (0x519F, "TYA", ""),
        (0x51A0, "STA", "$5896,X"),
        (0x51A3, "TAY", ""),
    ];
    for (pc, mnemonic, operand) in head {
        let line = l.at(pc, "P326 证人一：用槽的开头");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x51A0, "P326 证人一：status")
            .expands("shrp_status", 0x5896),
        "★★$51A0 写的就是 shrp_status"
    );
    // ── ② x 初值：rng_hi 按种类掩码 ──
    let x_head: [P325LineWant; 3] = [
        (0x51A4, "LDA", "$42E5"),
        (0x51A7, "AND", "$52D5,Y"),
        (0x51AA, "STA", "$586C,X"),
    ];
    for (pc, mnemonic, operand) in x_head {
        let line = l.at(pc, "P326 证人一：x 初值");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x51A7, "P326 证人一：速度掩码的下标")
            .expands("shrp_vel_mask", 0x52D5),
        "★★$51A7 取的是 shrp_vel_mask，★下标寄存器是 Y（＝种类，不是 type）"
    );
    assert!(
        l.at(0x51AA, "P326 证人一：x 初值落槽")
            .expands("shrp_xvel", 0x586C),
        "★★$51AA 写的就是 shrp_xvel"
    );
    // ── ③ 五位穿 C 的循环右移 ──
    let shift: [P325LineWant; 9] = [
        (0x51AD, "LDA", "$42E5"),
        (0x51B0, "ROL", "A"),
        (0x51B1, "LDA", "$42E4"),
        (0x51B4, "ROR", "A"),
        (0x51B5, "ROR", "A"),
        (0x51B6, "ROR", "A"),
        (0x51B7, "ROR", "A"),
        (0x51B8, "AND", "$52D5,Y"),
        (0x51BB, "STA", "$5888,X"),
    ];
    for (pc, mnemonic, operand) in shift {
        let line = l.at(pc, "P326 证人一：穿 C 的移位");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ★这九枚里动 C 的只有 `ROL` 与四枚 `ROR`——★`LDA` 不动 C 是那枚位能穿过来的全部理由。
    assert_eq!(
        p326_carry_writers(&l, 0x51AD, 0x51B7),
        vec![
            (0x51B0u16, "ROL".to_string()),
            (0x51B4, "ROR".to_string()),
            (0x51B5, "ROR".to_string()),
            (0x51B6, "ROR".to_string()),
            (0x51B7, "ROR".to_string()),
        ],
        "★★$51AD..$51B7 里动 C 的恰是 ROL＋四枚 ROR（★夹在中间的 $51B1 LDA 不动 C）"
    );
    assert!(
        l.at(0x51BB, "P326 证人一：y 初值落槽")
            .expands("shrp_yvel", 0x5888),
        "★★$51BB 写的就是 shrp_yvel"
    );
    // ── ④★七枚掩码全不超过 $0F ⇒ 穿进来的 bit4 永远看不见 ──
    let masks = l.at(0x52D5, "P326 证人一：速度掩码表");
    assert!(masks.data, "★shrp_vel_mask($52D5) 是数据行");
    assert_eq!(
        masks.bytes,
        vec![0u8, 0x0F, 0x0F, 0x07, 0x07, 0x07, 0x07],
        "★★shrp_vel_mask($52D5) 七枚＝按碎片种类取（★种类 0 那一枚根本没人取过）"
    );
    assert_eq!(
        masks.note, "碎片速度掩码",
        "★listing 自己的注就说这是★碎片★速度掩码"
    );
    assert!(
        masks.bytes.iter().all(|mask| mask & 0xF0 == 0),
        "★★七枚掩码全只占低四枚 ⇒ ★移位结果里 bit4..bit7★一枚都活不下来 ⇒ \
         ★`ROL` 从 `rng_hi` 交出的那枚位（★移位后正落在 bit4）★永远被抹掉 ⇒ shrp_yvel 不吃 rng_hi"
    );
    // ── ⑤ type >= 3 才走的那两枚 ASL ──
    let asl: [P325LineWant; 6] = [
        (0x51BE, "LDA", "$52E2"),
        (0x51C1, "CMP", "#$03"),
        (0x51C3, "BCC", "$51CB"),
        (0x51C5, "ASL", "$5888,X"),
        (0x51C8, "ASL", "$586C,X"),
        (0x51CB, "LDA", "$52E9"),
    ];
    for (pc, mnemonic, operand) in asl {
        let line = l.at(pc, "P326 证人一：双 ASL");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ★先 y 后 x（$51C5 是 yvel，$51C8 才是 xvel），★与 x/y 的常规顺序相反。
    assert!(
        l.at(0x51C5, "P326 证人一：双 ASL 的次序")
            .expands("shrp_yvel", 0x5888)
            && l.at(0x51C8, "P326 证人一：双 ASL 的次序")
                .expands("shrp_xvel", 0x586C),
        "★★两枚 ASL 是 yvel 在前、xvel 在后"
    );
    // ── ⑥ x 取负支：进场那枚 C 由 $51DE CMP 给定 ──
    let x_neg: [P325LineWant; 7] = [
        (0x51DE, "CMP", "$52CB,Y"),
        (0x51E1, "BCS", "$51EF"),
        (0x51E3, "PHA", ""),
        (0x51E4, "LDA", "$586C,X"),
        (0x51E7, "EOR", "#$FF"),
        (0x51E9, "ADC", "#$01"),
        (0x51EB, "STA", "$586C,X"),
    ];
    for (pc, mnemonic, operand) in x_neg {
        let line = l.at(pc, "P326 证人一：x 取负");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_carry_writers(&l, 0x51DE, 0x51E8),
        vec![(0x51DEu16, "CMP".to_string())],
        "★★走到 $51E9 那枚 ADC 时 C 还是 $51DE CMP 交的；★BCS 没跳 ⇒ C=0 ⇒ 取负就是补码"
    );
    assert_eq!(
        p326_carry_writers(&l, 0x51EC, 0x51EF),
        vec![(0x51EFu16, "CLC".to_string())],
        "★★$51EE PLA 不动 C，★紧接着 $51EF CLC 清掉 ⇒ 取负交出的 C 不进后面那圈 ÷7"
    );
    // ── ⑦ y 位置与 y 取负支 ──
    let y_neg: [P325LineWant; 13] = [
        (0x5205, "PLA", ""),
        (0x5206, "LSR", "A"),
        (0x5207, "LSR", "A"),
        (0x5208, "LSR", "A"),
        (0x5209, "LSR", "A"),
        (0x520A, "AND", "$52BC,Y"),
        (0x520D, "CPY", "#$04"),
        (0x520F, "BEQ", "$5216"),
        (0x5211, "CMP", "$52C1,Y"),
        (0x5214, "BCS", "$5222"),
        (0x5217, "LDA", "$5888,X"),
        (0x521A, "EOR", "#$FF"),
        (0x521E, "STA", "$5888,X"),
    ];
    for (pc, mnemonic, operand) in y_neg {
        let line = l.at(pc, "P326 证人一：y 取负");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    // ★y 位置的来源：`$51D7 PHA` 压的是★没掩码的 `rng_lo ^ rng_hi`（P324 已钉），这里四枚
    // ★`LSR` 取的就是它的★高四枚，再按 type 掩码。
    assert_eq!(
        p326_carry_writers(&l, 0x5205, 0x520C),
        vec![
            (0x5206u16, "LSR".to_string()),
            (0x5207, "LSR".to_string()),
            (0x5208, "LSR".to_string()),
            (0x5209, "LSR".to_string())
        ],
        "★★$5205 PLA 之后四枚 LSR 各动一次 C，$520A AND 不动 C"
    );
    // ★`$520F` 是看 Z 的 `BEQ`：★`type == 4` 时 `$520D CPY #$04` 交出 C=1（Z 也为 1），
    // ★那支★绕过 `$5211 CMP`★直接落到取负那一截 ⇒ 带进 `$521C ADC #$01` 的是 1。
    assert!(
        l.at(0x520F, "P326 证人一：type==4 那支").is("BEQ", "$5216"),
        "★★$520F 必须是 BEQ（★看 Z 不看 C）——type==4 那支就是这样把 CPY 交出的 C=1 带下去的"
    );
    assert_eq!(
        p326_carry_writers(&l, 0x520E, 0x521B),
        vec![(0x5211u16, "CMP".to_string())],
        "★★type != 4 才经过 $5211 CMP（★它交出 C＝ypos >= half）；★type == 4 那一支绕开它"
    );
    // ── ⑧★速度两枚在 add_shrapnel 里的全部到访者，★一一对称 ──
    assert_eq!(
        p326_slot_writers(&l, 0x586C),
        vec![0x51AAu16, 0x51C8, 0x51E4, 0x51EB, 0x522D, 0x5230],
        "★★shrp_xvel 六枚到访者：写初值 / ASL / 读回来取负 / 写回取负 / 加底 / 写回终值"
    );
    assert_eq!(
        p326_slot_writers(&l, 0x5888),
        vec![0x51BBu16, 0x51C5, 0x5217, 0x521E, 0x5237, 0x523A],
        "★★shrp_yvel 六枚到访者与 x 轴逐位对称（★只有 ASL 的次序反过来）"
    );
    // ── ⑨ 终值：加调用者的速度底之前各有一枚 CLC ──
    let tail: [P325LineWant; 8] = [
        (0x5229, "LDA", "$52EB"),
        (0x522C, "CLC", ""),
        (0x522D, "ADC", "$586C,X"),
        (0x5230, "STA", "$586C,X"),
        (0x5233, "LDA", "$52EC"),
        (0x5236, "CLC", ""),
        (0x5237, "ADC", "$5888,X"),
        (0x523A, "STA", "$5888,X"),
    ];
    for (pc, mnemonic, operand) in tail {
        let line = l.at(pc, "P326 证人一：加速度底");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_carry_writers(&l, 0x5229, 0x522C),
        vec![(0x522Cu16, "CLC".to_string())],
        "★★加 x 底之前 $522C CLC ⇒ 终值就是「底 + 带符号速度」，★不带上游的进位"
    );
    assert_eq!(
        p326_carry_writers(&l, 0x5234, 0x5236),
        vec![(0x5236u16, "CLC".to_string())],
        "★★加 y 底之前 $5236 CLC ⇒ ★P325 说的那枚 `$5237 ADC` 进场★恒 0，★清 C 的就是它"
    );
    // ── ⑩ 另四张表的机器码（★四张都按 type 取）──
    let ypos_mask = l.at(0x52BC, "P326 证人一：y 位置掩码");
    assert_eq!(
        ypos_mask.bytes,
        vec![7u8, 3, 7, 3, 7],
        "★★shrp_ypos_mask($52BC) 五枚，★索引＝type"
    );
    assert_eq!(ypos_mask.note, "碎片 Y 位置掩码", "★listing 的注");
    let ypos_half = l.at(0x52C1, "P326 证人一：y 半格");
    assert_eq!(
        ypos_half.bytes,
        vec![4u8, 2, 4, 2, 4],
        "★★shrp_ypos_half($52C1) 五枚＝y 取负的门"
    );
    let xpos_mask = l.at(0x52C6, "P326 证人一：x 位置掩码");
    assert_eq!(
        xpos_mask.bytes,
        vec![7u8, 7, 15, 3, 7],
        "★★shrp_xpos_mask($52C6) 五枚（P324 已抄，★这里与速度那枚取负的门一起对）"
    );
    let xpos_half = l.at(0x52CB, "P326 证人一：x 半格");
    assert_eq!(
        xpos_half.bytes,
        vec![4u8, 4, 8, 2, 4],
        "★★shrp_xpos_half($52CB) 五枚＝x 取负的门"
    );
}

/// P326 证人二：★三块板各连跑两帧——★一枚弹片的两枚速度全走闭式，★两支取负的门、
/// ★`type >= 3` 的双 `ASL`、★调用者摆的速度底一并钉死。实数取自
/// `probe_p326_fragment_velocities`：
///
/// * ★只有 `cells[490]` 造弹片，★一次调用十二枚＝★106 枚样本＝`12 × 8 + 5 + 5`
///   （★一枚八枚基本样本，★走进取负支才多一枚）；
/// * ★`vel_mask($52D5) = [00,0F,0F,07,07,07,07]`——★下标是★碎片种类：本板六种种类里
///   种类 1/2 取 `$0F`、种类 3..6 取 `$07`，★`(种类, 掩码)` 只有这两档；
/// * ★`shrp_xvel = rng_hi & mask`、★`shrp_yvel = (rng_lo >> 4) & mask`（★等价式，破口 0）；
/// * ★x 取负 5 枚、y 取负 5 枚，★两支的到访与 P324 那枚掩码后位移／本批 y 位置★逐枚吻合；
/// * ★`type` 恒 2 ⇒ ★两枚 `ASL`★零到访（★盲点，照登）；★`$5628` 摆的速度底 `(0, 0)`
///   ＝该 flier 本板静止（★`flier_x_vel` 为零）；
/// * ★终值里 252/254/255/249/250/251 就是补码写的负速度。
#[test]
fn the_two_sign_branches_and_the_caller_base_finish_a_fragment_velocity_on_three_boards() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p326_tables(&m);
    assert_eq!(
        tables.vel,
        [0u8, 15, 15, 7, 7, 7, 7],
        "★★shrp_vel_mask($52D5) 现抄 ROM＝listing 的机器码（★按碎片种类取）"
    );
    assert_eq!(
        tables.ypos_mask,
        [7u8, 3, 7, 3, 7],
        "★★shrp_ypos_mask($52BC) 现抄 ROM"
    );
    assert_eq!(
        tables.ypos_half,
        [4u8, 2, 4, 2, 4],
        "★★shrp_ypos_half($52C1) 现抄 ROM＝y 取负的门"
    );
    assert_eq!(
        tables.xpos_mask,
        [7u8, 7, 15, 3, 7],
        "★★shrp_xpos_mask($52C6) 现抄 ROM"
    );
    assert_eq!(
        tables.xpos_half,
        [4u8, 4, 8, 2, 4],
        "★★shrp_xpos_half($52CB) 现抄 ROM＝x 取负的门"
    );
    let mut tally = P326Tally::default();
    let mut sample_counts: Vec<usize> = Vec::new();
    for index in [0usize, 1, 490] {
        let run = p326_frames(&mut m, &state, &cells[index].fliers, 2);
        sample_counts.push(run.frames.iter().map(|frame| frame.samples.len()).sum());
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    assert_eq!(
        sample_counts,
        vec![0usize, 0, 106],
        "★★只有 cells[490] 造弹片：★106 枚样本＝`12 × 8 + 5 + 5`（★一枚八枚基本样本＋\
         ★走进 x/y 取负支各多一枚）"
    );
    assert_eq!(tally.fragments, 12, "★★一次调用十二枚弹片");
    assert_eq!(tally.x_neg_visits, 5, "★★十二枚里五枚走 x 取负");
    assert_eq!(tally.y_neg_visits, 5, "★★十二枚里五枚走 y 取负");
    assert_eq!(
        tally.asl_visits, 0,
        "★★type 恒 2 ⇒ 双 ASL 零到访（★本批盲点）"
    );
    assert_eq!(tally.breaches(), Vec::new(), "★★破口清单为空");
    let rows: Vec<String> = tally
        .log
        .iter()
        .map(|record| {
            format!(
                "现场{:#06X} 槽{:>2} 种类{} 掩码{:02X} type{} rng {:02X}/{:02X} x初{:>3} 移位{:02X} y初{:>3} ASL={} x负={} y负={} ypos={:>2} 底({:>3},{:>3}) 终({:>3},{:>3})",
                record.caller,
                record.slot,
                record.kind,
                record.mask,
                record.spawn_type,
                record.rng_lo,
                record.rng_hi,
                record.x_pre,
                record.rotated,
                record.y_pre,
                record.asl,
                record.x_neg,
                record.y_neg,
                record.ypos,
                record.base_x,
                record.base_y,
                record.x_final,
                record.y_final,
            )
        })
        .collect();
    let want: [&str; 12] = [
                "现场0x5628 槽 2 种类4 掩码07 type2 rng 8B/AC x初  4 移位78 y初  0 ASL=false x负=true y负=true ypos= 2 底(  0,  0) 终(252,  0)",
                "现场0x5628 槽 3 种类3 掩码07 type2 rng 06/7C x初  4 移位C0 y初  0 ASL=false x负=false y负=false ypos= 7 底(  0,  0) 终(  4,  0)",
                "现场0x5628 槽 4 种类1 掩码0F type2 rng 81/4B x初 11 移位28 y初  8 ASL=false x负=false y负=false ypos= 4 底(  0,  0) 终( 11,  8)",
                "现场0x5628 槽 5 种类5 掩码07 type2 rng FC/1A x初  2 移位8F y初  7 ASL=false x负=true y负=false ypos= 6 底(  0,  0) 终(254,  7)",
                "现场0x5628 槽 6 种类3 掩码07 type2 rng 77/EA x初  2 移位F7 y初  7 ASL=false x负=false y负=true ypos= 1 底(  0,  0) 终(  2,249)",
                "现场0x5628 槽 7 种类1 掩码0F type2 rng F2/B9 x初  9 移位5F y初 15 ASL=false x负=false y负=false ypos= 4 底(  0,  0) 终(  9, 15)",
                "现场0x5628 槽 8 种类5 掩码07 type2 rng 6D/89 x初  1 移位B6 y初  6 ASL=false x负=true y负=false ypos= 6 底(  0,  0) 终(255,  6)",
                "现场0x5628 槽 9 种类3 掩码07 type2 rng E8/58 x初  0 移位0E y初  6 ASL=false x负=true y负=true ypos= 3 底(  0,  0) 终(  0,250)",
                "现场0x5628 槽10 种类2 掩码0F type2 rng 63/28 x初  8 移位66 y初  6 ASL=false x负=false y负=false ypos= 4 底(  0,  0) 终(  8,  6)",
                "现场0x5628 槽11 种类6 掩码07 type2 rng DE/F7 x初  7 移位DD y初  5 ASL=false x负=false y负=true ypos= 2 底(  0,  0) 终(  7,251)",
                "现场0x5628 槽12 种类4 掩码07 type2 rng 59/C7 x初  7 移位35 y初  5 ASL=false x负=false y负=true ypos= 1 底(  0,  0) 终(  7,251)",
                "现场0x5628 槽13 种类2 掩码0F type2 rng D4/96 x初  6 移位9D y初 13 ASL=false x负=true y负=false ypos= 4 底(  0,  0) 终(250, 13)"
    ];
    assert_eq!(
        rows.join("\n"),
        want.join("\n"),
        "★★十二枚弹片逐枚的速度账（★槽号／种类／掩码／RNG 对子／两枚初值／★还没掩码的移位\
         结果／两支取负／y 位置／调用者的速度底／两枚终值）"
    );
    let want_masks: BTreeMap<(u8, u8), usize> = [
        ((1u8, 15u8), 2usize),
        ((2, 15), 2),
        ((3, 7), 3),
        ((4, 7), 2),
        ((5, 7), 2),
        ((6, 7), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.mask_by_kind, want_masks,
        "★★掩码按★碎片种类取值：种类 1/2 是 `$0F`，种类 3..=6 是 `$07`"
    );
    assert_eq!(
        tally.bases,
        [((0u8, 0u8), 12usize)]
            .into_iter()
            .collect::<BTreeMap<(u8, u8), usize>>(),
        "★★调用者摆的两枚速度底全 (0,0)＝★本板那枚 flier 静止（`flier_x_vel` 为零）"
    );
    assert_eq!(
        tally.type_hist,
        [(2u8, 12usize)].into_iter().collect(),
        "★type 恒 2"
    );
    assert_eq!(
        tally.caller_counts,
        [(0x5628u16, 12usize)].into_iter().collect(),
        "★调用现场只有 $5628（弹片击中 flier）"
    );
    for record in &tally.log {
        assert_eq!(
            record.x_pre & !record.mask,
            0,
            "★★x 初值只能落在掩码留下的位里：{:?}",
            record
        );
        assert_eq!(
            record.y_pre & !record.mask,
            0,
            "★★y 初值同理（★种类 {} 的掩码是 {:02X}）",
            record.kind,
            record.mask
        );
    }
}

/// P326 证人三：★980 格普查——★4,396 枚弹片的速度闭式与两支取负的门★一枚不破。
/// 实数取自 `probe_p326_velocity_census_over_cells`：
///
/// * ★弹片★**4,396** 枚（＝P325 的枚数合计＝P324 的段数＝P323 的 ÷7 段数，★四条账同数）；
/// * ★x 取负★**2,083** 枚、★y 取负★**1,967** 枚、★双 `ASL`★**0** 枚；
/// * ★`ypos < ypos_half[2] = 4` 的枚数恰★**1,967**——★y 取负的门就是这一枚；
/// * ★种类 1/2（1,504 枚）取 `$0F`、★种类 3..=6（2,892 枚）取 `$07`，★合计 4,396；
/// * ★终值里大于 127 的：x 轴 1,736 枚、★y 轴 1,504 枚——★与「走了取负且初值不为零」的枚数\
///   ★逐枚相等（★初值为零时补码还是零）；
/// * ★调用者速度底全 `(0,0)`；★`type` 恒 2；★调用现场只有 `$5628`。
#[test]
fn every_fragment_over_the_nine_hundred_eighty_cell_ladder_pays_the_masked_velocity_closed_form() {
    let (mut m, frag, _bits) = p310_art_board(3, 3);
    let cells = p315_cells(&frag);
    let state = p316_state(&m);
    let tables = p326_tables(&m);
    let mut tally = P326Tally::default();
    for cell in &cells {
        let run = p326_frames(&mut m, &state, &cell.fliers, 2);
        for frame in &run.frames {
            tally.absorb(frame, &tables);
        }
    }
    assert_eq!(
        tally.fragments, 4396,
        "★★980 格共 4,396 枚弹片（★与 P325 的枚数同数）"
    );
    assert_eq!(tally.breaches(), Vec::new(), "★★十七项破口全为 0");
    assert_eq!(
        tally.carries_at_523a, 0,
        "★★★对照组（★GitHub issue #1 的 P0）：★$5628★摆给 $52EC 的 y 底是 $00 ⇒ ★`$5237 ADC`★\
         ★在这 4,396 枚上★一枚进位都不该有（★P327 证人二那张纯算术表★第一档 $00★零格）——\
         ★P325 数到★一步 `$CF7C`★都没有★不是 ROM 出不了进位，★是★这一处★永远出不了"
    );
    assert_eq!(tally.x_neg_visits, 2083, "★★走 x 取负那一支的枚数");
    assert_eq!(tally.y_neg_visits, 1967, "★★走 y 取负那一支的枚数");
    assert_eq!(
        tally.asl_visits, 0,
        "★★双 ASL 零到访（★type 恒 2＝本批盲点）"
    );
    let want_masks: BTreeMap<(u8, u8), usize> = [
        ((1u8, 15u8), 694usize),
        ((2, 15), 810),
        ((3, 7), 1041),
        ((4, 7), 694),
        ((5, 7), 694),
        ((6, 7), 463),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.mask_by_kind, want_masks,
        "★★★掩码按碎片种类取值在 4,396 枚上一枚不差（★只有 `$0F`/`$07` 两档）"
    );
    let want_kinds: BTreeMap<u8, usize> = [
        (1u8, 694usize),
        (2, 810),
        (3, 1041),
        (4, 694),
        (5, 694),
        (6, 463),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.kinds, want_kinds,
        "★★碎片种类的分布（★与 P325 同分布）"
    );
    assert_eq!(
        tally.kinds.values().sum::<usize>(),
        tally.fragments,
        "★每枚弹片只记一次种类"
    );
    let wide: usize = tally
        .mask_by_kind
        .iter()
        .filter(|((_kind, mask), _count)| *mask == 15)
        .map(|(_key, count)| count)
        .sum();
    assert_eq!(wide, 1504, "★★取 `$0F` 的是种类 1/2＝1,504 枚");
    assert_eq!(
        tally.mask_by_kind.values().sum::<usize>() - wide,
        2892,
        "★★取 `$07` 的是种类 3..=6＝2,892 枚"
    );
    let want_x_pre: BTreeMap<u8, usize> = [
        (0u8, 463usize),
        (1, 347),
        (2, 694),
        (3, 232),
        (4, 694),
        (5, 232),
        (6, 231),
        (7, 694),
        (8, 231),
        (9, 231),
        (11, 231),
        (14, 116),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.x_pre_hist, want_x_pre,
        "★★x 初值分布（★`rng_hi & mask`：★大于 7 的只有 8/9/11/14 四枚，★只可能来自 `$0F` 那两档）"
    );
    let want_y_pre: BTreeMap<u8, usize> = [
        (0u8, 810usize),
        (1, 232),
        (2, 232),
        (5, 462),
        (6, 925),
        (7, 810),
        (8, 231),
        (9, 116),
        (13, 231),
        (14, 116),
        (15, 231),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.y_pre_hist, want_y_pre,
        "★★y 初值分布（★`(rng_lo >> 4) & mask`：★13/14/15 同样只来自 `$0F`）"
    );
    assert_eq!(
        tally.x_pre_hist.values().sum::<usize>(),
        tally.fragments,
        "★每枚只记一次初值"
    );
    let want_x_final: BTreeMap<u8, usize> = [
        (0u8, 463usize),
        (1, 116),
        (2, 347),
        (3, 116),
        (4, 347),
        (7, 462),
        (8, 231),
        (9, 231),
        (11, 231),
        (14, 116),
        (249, 232),
        (250, 231),
        (251, 232),
        (252, 347),
        (253, 116),
        (254, 347),
        (255, 231),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.x_final_hist, want_x_final,
        "★★终值 shrp_xvel 分布（★249..=255 就是补码写的负速度）"
    );
    let want_y_final: BTreeMap<u8, usize> = [
        (0u8, 810usize),
        (1, 232),
        (2, 116),
        (6, 694),
        (7, 347),
        (8, 231),
        (13, 231),
        (15, 231),
        (242, 116),
        (247, 116),
        (249, 463),
        (250, 231),
        (251, 462),
        (254, 116),
    ]
    .into_iter()
    .collect();
    assert_eq!(tally.y_final_hist, want_y_final, "★★终值 shrp_yvel 分布");
    let want_ypos: BTreeMap<u8, usize> = [
        (0u8, 464usize),
        (1, 462),
        (2, 578),
        (3, 463),
        (4, 924),
        (5, 348),
        (6, 810),
        (7, 347),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        tally.ypos_hist, want_ypos,
        "★★弹片的 y 位置分布（★`ypos_mask[2] = 7` ⇒ 只有 0..=7 八档）"
    );
    let under_gate: usize = tally
        .ypos_hist
        .iter()
        .filter(|(ypos, _count)| **ypos < tables.ypos_half[2])
        .map(|(_ypos, count)| count)
        .sum();
    assert_eq!(
        under_gate, tally.y_neg_visits,
        "★★★y 取负的门就是 `ypos < shrp_ypos_half[type]`：★ypos < 4 的枚数与取负枚数★逐枚相等"
    );
    let neg_x: usize = tally
        .x_final_hist
        .iter()
        .filter(|(value, _count)| **value > 127)
        .map(|(_value, count)| count)
        .sum();
    assert_eq!(
        neg_x, 1736,
        "★★终值 xvel 为负的 1,736 枚＝走了 x 取负★且初值不为零★的枚数"
    );
    assert_eq!(
        neg_x,
        tally
            .log
            .iter()
            .filter(|record| record.x_neg && record.x_pre != 0)
            .count(),
        "★★补码把非零初值送到 249..=255；★初值为零那 347 枚取负之后还是零"
    );
    let neg_y: usize = tally
        .y_final_hist
        .iter()
        .filter(|(value, _count)| **value > 127)
        .map(|(_value, count)| count)
        .sum();
    assert_eq!(neg_y, 1504, "★★终值 yvel 为负的 1,504 枚");
    assert_eq!(
        neg_y,
        tally
            .log
            .iter()
            .filter(|record| record.y_neg && record.y_pre != 0)
            .count(),
        "★★同一个口径：★y 初值为零的 463 枚取负之后还是零"
    );
    assert_eq!(
        tally.bases,
        [((0u8, 0u8), 4396usize)]
            .into_iter()
            .collect::<BTreeMap<(u8, u8), usize>>(),
        "★★980 格里调用者摆的速度底★全 (0,0)——★本板的 flier 没有一枚在动"
    );
    assert_eq!(
        tally.type_hist,
        [(2u8, 4396usize)].into_iter().collect(),
        "★type 恒 2（★双 ASL 与 type 4 那一支本批零到访＝盲点）"
    );
    let want_callers: BTreeMap<u16, usize> = [(22056u16, 4396usize)].into_iter().collect();
    assert_eq!(tally.caller_counts, want_callers, "★调用现场只有 $5628");
    for record in &tally.log {
        assert_eq!(
            record.y_pre,
            (record.rng_lo >> 4) & record.mask,
            "★★y 初值的等价闭式（★穿 C 的五位移位被掩码削成 `rng_lo >> 4`）：{:?}",
            record
        );
        assert_eq!(
            record.x_pre,
            record.rng_hi & record.mask,
            "★★x 初值闭式（★同一枚 RNG 对子的另一枚字节）：{:?}",
            record
        );
    }
}

// ============================================================================================
// P327（★GitHub issue #1 的 P0）：★`$5237 ADC` 到底能不能出进位——★枪炸现场 `$6C2D`
// ============================================================================================
//
// P325 的账是「每造一枚弹片推进一步 `$CF7B + 进场的 C`」，而那一枚进场 C 的来路是上一枚弹片
// `$5237 ADC $5888,X`（★`$523A STA`／`$523D LDA`／`$5240 BEQ`／`$5242 DEC`／`$5245..$5257`
// 全都不碰 C ⇒ 那枚位一路活到下一枚的 `$5167 ADC #$7B`）。P325 跑了 4,396 枚★一步 `$CF7C`
// 都没有，本批把「为什么」和「什么时候会有」一次算清：
//
//   * `$5233 LDA $52EC` → `$5236 CLC` → `$5237 ADC $5888,X` ⇒ ★出进位 ⟺ `[$52EC] + 带符号 y 速度 ≥ $100`；
//   * `$52EC` ★只在 `$511C` 被写过一次★，值＝★调用者压栈的第三枚数据（★`<< 3`）；
//   * ★七枚调用现场★现抄机器码 ⇒ `[$52EC] ∈ {$00, $08, $10, $E0}`，★`$E0` 只有 `explode_gun`
//     （`$6C2D` 压 `#$FC`）一处；
//   * 带符号 y 速度＝`1 - v`（★`type == 4` 的取负支）或 `0 - v`／`+v`，`v ≤ $0F`，★`type >= 3`
//     再 `<< 1` ⇒ `v ≤ $1E`；
//   * ⇒ 取负支的加数是 `256 + 1 - v` ⇒ ★出进位 ⟺ `v ≥ 1` 且 `[$52EC] ≥ v - 1`——
//     `$00` 那四处（含 P325 的 `$5628`）★永不出进位（★P325 的 4,396 步全 `$CF7B` 由此得证）；
//     `$E0 ≥ $1E` ⇒ ★枪炸那一处★只要 y 走了取负支且 `v != 0` 就必出进位 ⇒ ★下一枚必走 `$CF7C`。
//
// ★同一处还是 P326 两枚零到访盲点的唯一藏身处：`type` 恒 `#$04` ⇒ ★双 `ASL`（`type >= 3`）与
// ★`1 - yvel` 的 off-by-one（`$520D CPY #$04` → `BEQ`）★都在这一处，本批两枚盲点★转红。
//
// ★顺手补上 P325/P326 都没点名的一截：`add_shrapnel` 的★头两枚 `PLA`（`$5114`/`$5116`）出的
// 根本不是调用者的 `X`/`Y`——`X`/`Y` 早在 `$510E`/`$5111` 存进了零页，那两枚 `PLA`★捞的是
// `JSR` 自己压的返回地址， routine 在 `$513D..$5140` 把这两枚★原样压回去给 `$526B RTS` 用。

/// P327 工装：`explode_gun`（`$6C06`）与它摆在 `$6C2D` 的那枚 `JSR $510E`，★返回点 `$6C30`。
const P327_EXPLODE_GUN: u16 = 0x6C06;
const P327_GUN_CALL: u16 = 0x6C2D;
const P327_GUN_RETURN: u16 = 0x6C30;

/// P327 工装：★RNG 那两步的进出口。`$5164 LDA $42E4`★不动 C★ ⇒ 在这里读到的 C 就是
/// ★上一枚 `$5237` 带下来的那一枚（★放弃支则是 `$5198 CPY` 交的 0）；`$5174` 是两步走完后的
/// 下一枚指令。
const P327_RNG_IN: u16 = 0x5164;
const P327_RNG_OUT: u16 = 0x5174;

/// P327 工装：`shrp_pos75` 的两条开局支——`$5141 LDA #$01`（★首枚之后回收颜色）与
/// `$514E LDA #$FF`（★`[$42E5 >> 1] & 3 == 0` 时★每枚都现算颜色，★issue #1 的 P1 那一条）。
const P327_POS75_ONE: u16 = 0x5141;
const P327_POS75_FF: u16 = 0x514E;

/// P327 工装：一枚弹片速度侧的采样点（★全采于指令执行前，★口径同 P326）。
const P327_USE_SLOT: u16 = 0x51A4;
const P327_Y_PRE: u16 = 0x51BB;
const P327_ASL_Y: u16 = 0x51C5;
const P327_ASL_X: u16 = 0x51C8;
const P327_AFTER_ASL: u16 = 0x51CB;
const P327_Y_NEG: u16 = 0x521E;
const P327_Y_JOIN: u16 = 0x5222;
const P327_Y_FINAL: u16 = 0x523A;
const P327_GIVE_UP_GATE: u16 = 0x5198;
const P327_FRESH_COLOR: u16 = 0x5245;

/// P327 工装：枪炸现场要盯的十一枚点（★两枚 pos75 支与 `$5164` 另算，★`$5174` 在这列里）。
const P327_WATCH: [u16; 11] = [
    P327_RNG_OUT,
    P327_USE_SLOT,
    P327_Y_PRE,
    P327_ASL_Y,
    P327_ASL_X,
    P327_AFTER_ASL,
    P327_Y_NEG,
    P327_Y_JOIN,
    P327_Y_FINAL,
    P327_GIVE_UP_GATE,
    P327_FRESH_COLOR,
];

/// P327 工装：一步 create-loop 迭代＝★一枚弹片或一次放弃的逐枚账。★全部在指令执行前采样。
#[derive(Clone, Copy, Default)]
struct P327Step {
    /// `$5164` 那一刻的 C＝★上一枚 `$5237` 交下来的（★上一枚放弃时＝`$5198 CPY` 的 0）。
    c_in: bool,
    /// `$5164` 之前的 RNG 两枚／`$5174` 之前的 RNG 两枚＝★这一步走的那一步。
    rng_lo: u8,
    rng_hi: u8,
    out_lo: u8,
    out_hi: u8,
    /// 走到 `$51A4`＝★真造出一枚弹片。
    made: bool,
    /// 走到 `$5198` 且★`CPY #$03` 之后 C=0（★种类 < 3 且★十五格扫光）＝★放弃这一枚。
    gave_up: bool,
    slot: u8,
    kind: u8,
    mask: u8,
    spawn_type: u8,
    base_x: u8,
    base_y: u8,
    /// `$51BB` 的 A＝掩码后的 y 初值（★双 `ASL` 之前）。
    y_pre: u8,
    /// `$51C5`/`$51C8` 两枚 `ASL` 的到访位图（★两枚必须同来同去）。
    asl_seen: u8,
    /// `$51CB` 之前槽里的 `shrp_yvel`＝★双 `ASL` 之后的缩放值（★取负之前）。
    scaled: u8,
    /// `$521E` 的 A＝★准备写回的带符号 y 速度（★`type == 4` 那一支是 `1 - 缩放值`）。
    a_neg: u8,
    /// `$5222` 之前槽里的 `shrp_yvel`＝★两支汇合时的带符号 y 速度。
    signed: u8,
    /// `$523A` 之前槽里的 `shrp_yvel`＝★`$5237` 的加数。
    stored: u8,
    /// `$523A` 的 A＝★`$5237` 算出的终值 y 速度。
    final_yvel: u8,
    /// ★`$523A` 那一刻的 C＝★`$5237` 交出的那枚进位＝★下一枚 `$CF7B`／`$CF7C` 的分岔。
    c_out: bool,
    /// 走过 `$5245`＝★这一枚现算颜色（★`shrp_pos75 != 0`）；没走＝★回收上一枚的颜色组。
    fresh_color: bool,
    /// `$5216..$5221` 那截取负支到访过没有。
    neg_visited: bool,
}

/// P327 工装：一次枪炸（★一枚 `JSR $510E`）的整本账。
#[derive(Default)]
struct P327Burst {
    /// ★调用进来时的 RNG（★第一枚 `$5164` 之前读＝★枚数公式的自变量）。
    entry_lo: u8,
    entry_hi: u8,
    /// ★`$6C2D` 现场栈上六枚（★浅→深）＝`y 底原值 / x 底原值 / row / col_lo / col_hi / type`。
    stack: Vec<u8>,
    steps: Vec<P327Step>,
    /// `$5141`／`$514E`★各自到访过没有（★两枚只能到访一枚）。
    saw_pos75_one: bool,
    saw_pos75_ff: bool,
}

impl P327Burst {
    /// 造出的弹片数／放弃数／`C=0` 的步数／`C=1` 的步数／现算颜色的枚数。
    fn counts(&self) -> (usize, usize, usize, usize, usize) {
        let frags = self.steps.iter().filter(|s| s.made).count();
        let gave = self.steps.iter().filter(|s| s.gave_up).count();
        let c0 = self.steps.iter().filter(|s| !s.c_in).count();
        let c1 = self.steps.iter().filter(|s| s.c_in).count();
        let fresh = self.steps.iter().filter(|s| s.fresh_color).count();
        (frags, gave, c0, c1, fresh)
    }

    /// 逐枚的账（★证人拿它与冻结实数对，★口径同 P326 的那十二行）。
    fn rows(&self) -> Vec<String> {
        self.steps
            .iter()
            .enumerate()
            .map(|(index, s)| {
                format!(
                    "步{index:>2} 槽{:>2} 种类{} 掩码{:02X} type{} rng {:02X}/{:02X}->{:02X}/{:02X} C进={} y初{:>2} 缩放{:>2} 取负写回{:>3} 带符号{:>3} 底({:>3},{:>3}) 终值{:>3} C出={} ASL={} 取负={} 新色={} 放弃={}",
                    s.slot,
                    s.kind,
                    s.mask,
                    s.spawn_type,
                    s.rng_lo,
                    s.rng_hi,
                    s.out_lo,
                    s.out_hi,
                    u8::from(s.c_in),
                    s.y_pre,
                    s.scaled,
                    s.a_neg,
                    s.signed,
                    s.base_x,
                    s.base_y,
                    s.final_yvel,
                    u8::from(s.c_out),
                    s.asl_seen,
                    u8::from(s.neg_visited),
                    u8::from(s.fresh_color),
                    u8::from(s.gave_up),
                )
            })
            .collect()
    }

    /// ★闭式审计（★枚枚过一遍，★破口清单为空＝证人钉的东西）。`count_tab`＝现抄的
    /// `shrp_count_tab[type]`（`$52D0`）。
    fn audit(&self, count_tab: u8) -> Vec<(&'static str, usize)> {
        let mut rows: [(&'static str, usize); 12] = [
            ("枪炸现场的速度底不是 (00,E0)", 0),
            ("枪炸现场的 type 不是 4", 0),
            ("双 ASL 没成对到访", 0),
            ("缩放值 != y 初值 << 1", 0),
            ("取负写回 != 1 - 缩放值", 0),
            ("两支汇合的带符号速度不合", 0),
            ("终值 != y 底 + 带符号速度", 0),
            ("C 出 != base+signed >= $100", 0),
            ("C 出 != (y 初值 != 0)", 0),
            ("RNG 步 != +$CF7B + C 进", 0),
            ("C 的接力断在一枚弹片之后", 0),
            ("枚数/pos75/放弃的账不合", 0),
        ];
        let mut bump = |index: usize| rows[index].1 += 1;
        for s in &self.steps {
            if s.made {
                if (s.base_x, s.base_y) != (0x00, 0xE0) {
                    bump(0);
                }
                if s.spawn_type != 4 {
                    bump(1);
                }
                if s.asl_seen != 3 {
                    bump(2);
                }
                if s.scaled != s.y_pre << 1 {
                    bump(3);
                }
                if s.neg_visited && s.a_neg != s.scaled.wrapping_neg().wrapping_add(1) {
                    bump(4);
                }
                let want_signed = if s.neg_visited {
                    s.scaled.wrapping_neg().wrapping_add(1)
                } else {
                    s.scaled
                };
                if s.signed != want_signed || s.stored != s.signed {
                    bump(5);
                }
                if s.final_yvel != s.base_y.wrapping_add(s.signed) {
                    bump(6);
                }
                let want_carry = u16::from(s.base_y) + u16::from(s.signed) >= 0x100;
                if s.c_out != want_carry {
                    bump(7);
                }
                if s.c_out != (s.y_pre != 0) {
                    bump(8);
                }
                if s.gave_up {
                    bump(11);
                }
            }
            let lo = s.rng_lo as u16 + 0x7B + u16::from(s.c_in);
            let hi = s.rng_hi as u16 + 0xCF + (lo >> 8);
            if s.out_lo != lo as u8 || s.out_hi != hi as u8 {
                bump(9);
            }
        }
        for index in 1..self.steps.len() {
            let previous = &self.steps[index - 1];
            let want = if previous.made { previous.c_out } else { false };
            if self.steps[index].c_in != want {
                bump(10);
            }
        }
        if let Some(first) = self.steps.first() {
            if first.c_in {
                bump(10);
            }
        }
        let (frags, gave, _c0, _c1, fresh) = self.counts();
        if self.steps.len()
            != usize::from(self.entry_lo & 3)
                + usize::from(count_tab)
                + usize::from(self.entry_hi & 1)
            || frags + gave != self.steps.len()
        {
            bump(11);
        }
        if !self.saw_pos75_one {
            bump(11);
        }
        if self.saw_pos75_ff != ((self.entry_hi >> 1) & 3 == 0) {
            bump(11);
        }
        let pos75 = if self.saw_pos75_ff { 0xFFusize } else { 1usize };
        if fresh != frags.min(pos75) {
            bump(11);
        }
        rows.into_iter().filter(|(_, count)| *count != 0).collect()
    }
}

/// P327 工装：把一块板推到★枪炸边（`$42E8 <- $FF` 那一枚边），再逐指令走完 `$6C2D` 那枚
/// `JSR $510E`，交回整本账。★`$6C2D` 现场栈上六枚＝调用者摆的六枚参数（★浅→深）。
fn p327_gun_burst(seed: u32) -> P327Burst {
    let mut m = boot_quiet_game(seed);
    m.poke(RNG, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG + 1, seed.wrapping_mul(0x5F).wrapping_add(0x7B) as u8);
    seed_bomber_wave(&mut m);
    let was_fused = m.defuse_routines(true);
    let reached_edge = m.run_until(|pc| pc == P327_EXPLODE_GUN, 40_000_000).is_ok();
    assert!(reached_edge, "P327 种子 {seed}：走不到枪炸边 `$6C06`");
    assert_eq!(
        m.peek(GUN_EXPLODING),
        0xFF,
        "P327 种子 {seed}：停下的不是 `$42E8 == $FF` 那一枚边"
    );
    let hit_call = m
        .run_until(|pc| pc == P327_GUN_CALL, 400_000)
        .is_ok_and(|_| m.cpu.pc == P327_GUN_CALL);
    assert!(hit_call, "P327 种子 {seed}：`explode_gun` 没走到 `$6C2D`");
    let sp = m.cpu.sp;
    let stack: Vec<u8> = (1..=6u16)
        .map(|k| m.peek(0x0100 + u16::from(sp) + k))
        .collect();
    let mut burst = P327Burst {
        stack,
        ..Default::default()
    };
    let mut reached_return = false;
    for step_index in 0..2_000_000u64 {
        let pc = m.cpu.pc;
        if pc == P327_GUN_RETURN {
            reached_return = true;
            break;
        }
        match pc {
            P327_POS75_ONE => burst.saw_pos75_one = true,
            P327_POS75_FF => burst.saw_pos75_ff = true,
            P327_RNG_IN => {
                if burst.steps.is_empty() {
                    burst.entry_lo = m.peek(RNG);
                    burst.entry_hi = m.peek(RNG + 1);
                }
                burst.steps.push(P327Step {
                    c_in: m.cpu.c,
                    rng_lo: m.peek(RNG),
                    rng_hi: m.peek(RNG + 1),
                    ..Default::default()
                });
            }
            _ => {
                if P327_WATCH.contains(&pc) {
                    if let Some(cur) = burst.steps.last_mut() {
                        let x = m.cpu.x;
                        let yvel = 0x5888 + u16::from(x);
                        match pc {
                            P327_RNG_OUT => {
                                cur.out_lo = m.peek(RNG);
                                cur.out_hi = m.peek(RNG + 1);
                            }
                            P327_USE_SLOT => {
                                cur.made = true;
                                cur.slot = x;
                                cur.kind = m.cpu.y;
                                cur.mask = m.peek(
                                    P326_VEL_TAB
                                        + u16::from(m.cpu.y.min(P326_VEL_ENTRIES as u8 - 1)),
                                );
                                cur.spawn_type = m.peek(0x52E2);
                                cur.base_x = m.peek(0x52EB);
                                cur.base_y = m.peek(0x52EC);
                            }
                            P327_Y_PRE => cur.y_pre = m.cpu.a,
                            P327_ASL_Y => cur.asl_seen |= 1,
                            P327_ASL_X => cur.asl_seen |= 2,
                            P327_AFTER_ASL => cur.scaled = m.peek(yvel),
                            P327_Y_NEG => {
                                cur.neg_visited = true;
                                cur.a_neg = m.cpu.a;
                            }
                            P327_Y_JOIN => cur.signed = m.peek(yvel),
                            P327_Y_FINAL => {
                                cur.stored = m.peek(yvel);
                                cur.final_yvel = m.cpu.a;
                                cur.c_out = m.cpu.c;
                            }
                            P327_GIVE_UP_GATE => cur.gave_up = m.cpu.y < 3,
                            P327_FRESH_COLOR => cur.fresh_color = true,
                            _ => {}
                        }
                    }
                }
            }
        }
        m.step();
        assert!(
            !m.cpu.crashed,
            "P327 种子 {seed}：走查把机器跑崩在 pc {:#06X}（第 {step_index} 条）",
            m.cpu.pc
        );
    }
    assert!(
        reached_return,
        "P327 种子 {seed}：两百万条指令也没回到 `$6C30`"
    );
    m.defuse_routines(was_fused);
    burst
}

/// P327 工装：现抄的 `shrp_count_tab[type]`（`$52D0`，★五枚 `type` 一格）。
fn p327_count_tab(m: &SemanticMachine, spawn_type: u8) -> u8 {
    m.peek(0x52D0 + u16::from(spawn_type.min(4)))
}

/// P327 探针（★`#[ignore]`）：★种子普查——枪炸现场的枚数公式、`$CF7C` 的步数、pos75 两条支、
/// ★以及有没有一枚 `y 初值 == 0` 的弹片（★那一枚★不出进位＝闭式的另一侧）。
#[test]
#[ignore = "P327 probe: gun-explosion carry census over seeds"]
fn p327_probe_the_gun_explosion_pays_a_real_carry() {
    let (probe, _frag, _bits) = p310_art_board(3, 3);
    let tab = p327_count_tab(&probe, 4);
    for seed in 0..48u32 {
        let burst =
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p327_gun_burst(seed))) {
                Ok(burst) => burst,
                Err(_) => {
                    println!("★种子{seed:>2} 走不到枪炸现场");
                    continue;
                }
            };
        let (frags, gave, c0, c1, fresh) = burst.counts();
        let zero_y = burst
            .steps
            .iter()
            .filter(|s| s.made && s.y_pre == 0)
            .count();
        let carries = burst.steps.iter().filter(|s| s.c_out).count();
        println!(
            "★种子{seed:>2} 入场 rng {:02X},{:02X} 栈={:02X?} 步数={:>2}（枚数公式={:>2}，表{:>2}）弹片={:>2} 放弃={} C进0={:>2} C进1={:>2} C出={} 新色={} pos75={} y初零={} 破口={:?}",
            burst.entry_lo,
            burst.entry_hi,
            burst.stack,
            burst.steps.len(),
            usize::from(burst.entry_lo & 3) + usize::from(tab) + usize::from(burst.entry_hi & 1),
            tab,
            frags,
            gave,
            c0,
            c1,
            carries,
            fresh,
            if burst.saw_pos75_ff { "FF" } else { "01" },
            zero_y,
            burst.audit(tab),
        );
    }
    for seed in [0u32, 1, 2, 3, 5, 9] {
        let burst = p327_gun_burst(seed);
        println!("★种子{seed} 逐枚账（★表 {tab}）");
        for row in burst.rows() {
            println!("  {row}");
        }
    }
}

// ============================================================================================
// P327 证人（★GitHub issue #1 的 P0：★逼出一枚★真出进位的 `$5237`）
// ============================================================================================

/// P327 证人一：★只吃 listing，不跑机器——★`$5237 ADC $5888,X` 交出的那枚进位★走完的整条走廊。
///
/// * ①★`$5233 LDA $52EC` → `$5236 CLC` → `$5237 ADC $5888,X` ⇒ ★进场 C 恒 0 ⇒
///   ★出进位 ⟺ `[$52EC] + 带符号 y 速度 ≥ $100`，★纯是两枚补码相加溢出，★跟上一次的 RNG 无关；
/// * ②★`$523A` 到 `$525F JMP $5164`★一整截走廊里★一枚动 C 的都没有 ⇒ 那枚进位★原封不动★活到
///   ★下一枚弹片的 `$5167 ADC #$7B`（★`$5164 LDA` 同样不动 C）——★P325 那句「RNG 每枚走
///   `$CF7B + 进场的 C`」里的 C★就是它；
/// * ③★RNG 那一行＝先 `+$7B` 再 `+$CF + 低字节的进位` ⇒ ★进场 C=1 的那一步★就是 `$CF7C`；
/// * ④★放弃那一支 `$5198 CPY #$03`／`$519A BCS $519F`／`$519C JMP $525A`：★走廊里★唯一动 C 的
///   就是 `$5198 CPY`，★而走到放弃＝`Y < 3` ⇒ 交出去的是★一枚 0；
/// * ⑤★`add_shrapnel` 头部★八枚 `PLA` 的★头两枚★捞的是★`JSR` 自己压的返回地址——★X/Y 早在
///   `$510E/$5111` 存进零页，routine 在 `$513D..$5140`★把这两枚原样压回去★给 `$526B RTS` 用，
///   ★所以★第三枚 `PLA`★起才是真正的六枚现场料；
/// * ⑥★第三枚 `<< 3` → `$52EC`（★y 速度底），★第四枚 `<< 3` → `$52EB`（★x 速度底）；
///   ★`$52EC` 在整个 listing 里★只有 `$511C`★一枚写者★与 `$5233`★一枚读者；
/// * ⑦★`shrp_pos75` 的两条支与★枚数那枚 C★的来路：★`$515B ADC $52D0,Y`★带进去的 C★是
///   `$5149 LSR A` 交出的 `rng_hi`★最低位（★`$514A AND`★与 `$514C BNE`★都不动 C）。
#[test]
fn the_carry_out_of_the_velocity_add_survives_the_walk_back_to_the_rng() {
    let l = listing();
    // ── ① 加法语义：进场 C 恒 0 ⇒ 出进位＝两枚补码相加溢出 ──
    let head: [P325LineWant; 4] = [
        (0x5233, "LDA", "$52EC"),
        (0x5236, "CLC", ""),
        (0x5237, "ADC", "$5888,X"),
        (0x523A, "STA", "$5888,X"),
    ];
    for (pc, mnemonic, operand) in head {
        let line = l.at(pc, "P327 证人一：y 终值那一加");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x5237, "P327 证人一：加数")
            .expands("shrp_yvel", 0x5888),
        "★★$5237 加的正是槽里的 shrp_yvel（★带符号 y 速度）"
    );
    // ── ② 进位走廊：$523A 到 $525F 一枚动 C 的都没有，而 $525F 就跳回 create-loop 的开头 ──
    assert_eq!(
        p326_carry_writers(&l, 0x523A, 0x525F),
        Vec::<(u16, String)>::new(),
        "★★$523A..$525F★一枚动 C 的都没有（★STA/LDA/BEQ/DEC/EOR/AND/TAY/JMP★全不碰 C）⇒ \
         ★$5237 交出的进位★一路活到下一枚弹片的 RNG 那一步"
    );
    let jump = l.at(0x525F, "P327 证人一：回 create-loop");
    assert!(
        jump.is("JMP", "$5164"),
        "★★$525F 应当是 JMP $5164，实际 {} {}",
        jump.mnemonic,
        jump.operand
    );
    let rng_head = l.at(0x5164, "P327 证人一：RNG 行的头一枚");
    assert!(
        rng_head.is("LDA", "$42E4"),
        "★★$5164 应当是 LDA $42E4（★不动 C★⇒ 进场那枚位还活着），实际 {} {}",
        rng_head.mnemonic,
        rng_head.operand
    );
    // ── ③ RNG 那一行：+$7B 再 +$CF + 低字节进位 ⇒ C 进 1 就是 $CF7C ──
    let rng: [P325LineWant; 6] = [
        (0x5164, "LDA", "$42E4"),
        (0x5167, "ADC", "#$7B"),
        (0x5169, "STA", "$42E4"),
        (0x516C, "LDA", "$42E5"),
        (0x516F, "ADC", "#$CF"),
        (0x5171, "STA", "$42E5"),
    ];
    for (pc, mnemonic, operand) in rng {
        let line = l.at(pc, "P327 证人一：RNG 那一行");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_carry_writers(&l, 0x5164, 0x5174),
        vec![(0x5167u16, "ADC".to_string()), (0x516F, "ADC".to_string())],
        "★★$5164..$5174 里动 C 的恰是两枚 ADC ⇒ ★进场 C=1 ⇒ 低字节 +$7C、高字节 +$D0，\
         ★也就是 P325 数过★一枚都没有的那步 `$CF7C`"
    );
    // ── ④ 放弃那一支：带下去的 C 来自 CPY，而 CPY 在 Y < 3 时交出 0 ──
    let give_up: [P325LineWant; 3] = [
        (0x5198, "CPY", "#$03"),
        (0x519A, "BCS", "$519F"),
        (0x519C, "JMP", "$525A"),
    ];
    for (pc, mnemonic, operand) in give_up {
        let line = l.at(pc, "P327 证人一：放弃那一支");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_carry_writers(&l, 0x5198, 0x519C),
        vec![(0x5198u16, "CPY".to_string())],
        "★★放弃那一支里动 C 的只有 `$5198 CPY #$03`（★BCS/JMP★不动）⇒ ★下一枚进场的那枚位\
         ★是 CPY 交的：★走到放弃＝种类 < 3 ⇒ C=0"
    );
    // ── ⑤ 头部八枚 PLA：头两枚捞的是 JSR 的返回地址 ──
    let prologue: [P325LineWant; 6] = [
        (0x510E, "STX", "$52E3"),
        (0x5111, "STY", "$52E4"),
        (0x5114, "PLA", ""),
        (0x5115, "TAX", ""),
        (0x5116, "PLA", ""),
        (0x5117, "TAY", ""),
    ];
    for (pc, mnemonic, operand) in prologue {
        let line = l.at(pc, "P327 证人一：入口弹料");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x510E, "P327 证人一：存 X")
            .expands("shrp_save_x", 0x52E3)
            && l.at(0x5111, "P327 证人一：存 Y")
                .expands("shrp_save_y", 0x52E4),
        "★★X/Y 在 $510E/$5111★就存进了零页 ⇒ 头两枚 PLA 捞的★不可能是★调用者的寄存器"
    );
    let epilogue: [P325LineWant; 7] = [
        (0x513D, "TYA", ""),
        (0x513E, "PHA", ""),
        (0x513F, "TXA", ""),
        (0x5140, "PHA", ""),
        (0x5265, "LDX", "$52E3"),
        (0x5268, "LDY", "$52E4"),
        (0x526B, "RTS", ""),
    ];
    for (pc, mnemonic, operand) in epilogue {
        let line = l.at(pc, "P327 证人一：返回前一截");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    let mut pops: Vec<u16> = Vec::new();
    for pc in 0x510Eu16..=0x5136 {
        if l.rows.get(&pc).is_some_and(|line| line.mnemonic == "PLA") {
            pops.push(pc);
        }
    }
    assert_eq!(
        pops,
        vec![0x5114u16, 0x5116, 0x5118, 0x511F, 0x5126, 0x512A, 0x512E, 0x5132],
        "★★$510E..$5136 里★恰好八枚 PLA——★去掉两枚返回地址，★剩下六枚★正好是★调用者压的六枚现场料"
    );
    // ── ⑥ 第三枚 <<3 → $52EC（y 底），第四枚 <<3 → $52EB（x 底）──
    let bases: [P325LineWant; 8] = [
        (0x5118, "PLA", ""),
        (0x5119, "ASL", "A"),
        (0x511A, "ASL", "A"),
        (0x511B, "ASL", "A"),
        (0x511C, "STA", "$52EC"),
        (0x511F, "PLA", ""),
        (0x5120, "ASL", "A"),
        (0x5123, "STA", "$52EB"),
    ];
    for (pc, mnemonic, operand) in bases {
        let line = l.at(pc, "P327 证人一：两枚速度底");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_slot_writers(&l, 0x52EC),
        vec![0x511Cu16, 0x5233],
        "★★$52EC（★y 速度底）在 routine 里★只有 $511C★一枚写者★与 $5233★一枚读者 ⇒ \
         ★$5237 的加数★除了调用者压的那枚底★没有第二个来源"
    );
    assert_eq!(
        p326_slot_writers(&l, 0x52EB),
        vec![0x5123u16, 0x5229],
        "★★$52EB（★x 速度底）对称：★只有 $5123★写、$5229★读"
    );
    // ── ⑦ pos75 的两条支，与枚数那枚 C 的来路 ──
    let pos75: [P325LineWant; 8] = [
        (0x5141, "LDA", "#$01"),
        (0x5143, "STA", "$52E0"),
        (0x5146, "LDA", "$42E5"),
        (0x5149, "LSR", "A"),
        (0x514A, "AND", "#$03"),
        (0x514C, "BNE", "$5153"),
        (0x514E, "LDA", "#$FF"),
        (0x5150, "STA", "$52E0"),
    ];
    for (pc, mnemonic, operand) in pos75 {
        let line = l.at(pc, "P327 证人一：pos75 的两条支");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert!(
        l.at(0x5143, "P327 证人一：pos75")
            .expands("shrp_pos75", 0x52E0)
            && l.at(0x5150, "P327 证人一：pos75 的 FF 支")
                .expands("shrp_pos75", 0x52E0),
        "★★$5143/$5150 写的正是 shrp_pos75（★$01＝回收上一枚的颜色组，★$FF＝现算）"
    );
    let counts: [P325LineWant; 5] = [
        (0x5153, "LDY", "$52E2"),
        (0x5156, "LDA", "$42E4"),
        (0x5159, "AND", "#$03"),
        (0x515B, "ADC", "$52D0,Y"),
        (0x515E, "STA", "$52E6"),
    ];
    for (pc, mnemonic, operand) in counts {
        let line = l.at(pc, "P327 证人一：枚数那三行");
        assert!(
            line.is(mnemonic, operand),
            "★★${pc:04X} 应当是 {mnemonic} {operand}，实际 {} {}",
            line.mnemonic,
            line.operand
        );
    }
    assert_eq!(
        p326_carry_writers(&l, 0x5146, 0x515B),
        vec![(0x5149u16, "LSR".to_string()), (0x515B, "ADC".to_string())],
        "★★$5146..$515B 里动 C 的只有 $5149 LSR 与 $515B ADC★本身 ⇒ ★枚数公式里那枚 C\
         ★就是 LSR 交出的 rng_hi★最低位（★P325 的实数账）"
    );
    let table = l.at(0x52D0, "P327 证人一：枚数表");
    assert!(table.data, "★shrp_count_tab($52D0) 是数据行");
    assert_eq!(
        table.bytes,
        vec![6u8, 3, 0x0B, 0x0E, 0x0E],
        "★★shrp_count_tab($52D0) 五枚——★type 4 那一枚是 $0E＝14（★枪炸现场用的就是它）"
    );
}

/// P327 工装：一枚调用现场的★最后一枚 `PHA`★（＝`add_shrapnel`★第三枚弹出★的 y 速度底）
/// 现抄成 `"$6C2A LDA #$FC"` 那样的一行，连同★它落在 `$52EC` 上的值★一起交出。
fn p327_y_base(l: &Listing, caller: u16) -> (String, u8) {
    let window = p324_push_window(l, caller);
    let (pc, line) = p324_push_source(&window, 6)
        .unwrap_or_else(|| panic!("P327 工装：${caller:04X} 的第六枚 PHA 找不到取数指令"));
    let rendered = if line.operand.is_empty() {
        format!("${pc:04X} {}", line.mnemonic)
    } else {
        format!("${pc:04X} {} {}", line.mnemonic, line.operand)
    };
    let asked = format!("P327 工装：${caller:04X} 的 y 底");
    let raw = if line.mnemonic == "LDA" && line.operand.starts_with("#$") {
        // ★压的是立即数：★`add_shrapnel` 在 $5119..$511B 把它 <<3 之后交给 $52EC。
        u8::from_str_radix(line.operand.trim_start_matches("#$"), 16)
            .unwrap_or_else(|_| panic!("{asked}：立即数读不出：{}", line.operand))
    } else if line.is("LDA", "$434E,X") {
        // ★压的是 flier_y_vel：★见证人二③——★整个 listing 里它恒被写成 $00。
        0u8
    } else {
        panic!("{asked}：没料到的取数形式 {}", rendered);
    };
    (rendered, raw << 3)
}

/// P327 证人二：★七枚调用现场压的★y 速度底★逐枚现抄 ⇒ ★全 ROM 只有★枪炸那一枚★出得了进位。
///
/// * ①★点名的调用现场★恰好是 P324 钉过的那七枚 `JSR $510E`；
/// * ②★每枚现场★最后压栈的那枚 `PHA`★正是 `add_shrapnel`★第三枚弹出★的那枚料（★`<< 3` 之后
///   ★落 `$52EC`＝y 速度底）——★逐枚现抄它的取数指令，★不许用 P324 的窗口糊过去；
/// * ③★`$690F`★那一枚压的是 `flier_y_vel($434E,X)`，★而★整个 listing 里★以 STA 点名 `$434E`
///   ★的只有 `$6259`，★它的 A 来自★紧邻的 `$6257 LDA #$00`（★`$624F` 的分支落 `$6254`★也直落
///   ★这两枚）⇒ ★那一支的 y 底★同样是 `$00`；
/// * ④★于是 `[$52EC] ∈ {$00, $08, $10, $E0}`，★`$E0`★只有 `$6C2D`（★压 `#$FC`）一处；
/// * ⑤★纯算术（★不跑机器）：★四枚 y 底 × 十六枚 y 初值 × 三种带符号形式★的完整进位表——
///   ★y 底 `$00`★三支全不进位（★P325 那 4,396 步★一枚 `$CF7C`★都没有的全部理由）、
///   ★「加原值」那一支★四枚底★全不进位、★y 底 `$E0`★走取负且★初值非零★时★必进位。
#[test]
fn every_caller_of_add_shrapnel_lays_a_y_base_that_can_only_carry_at_the_gun() {
    let l = listing();
    // ── ① 调用现场就是那七枚 JSR ──
    let mut callers: Vec<u16> = l
        .mentions
        .get(&0x510E)
        .expect("★总得有人调用 add_shrapnel")
        .iter()
        .filter(|(_pc, line)| line.mnemonic == "JSR" && line.operand == "$510E")
        .map(|(pc, _line)| *pc)
        .collect();
    callers.sort_unstable();
    let mut want_callers = Vec::from(P324_CALLERS);
    want_callers.sort_unstable();
    assert_eq!(
        callers, want_callers,
        "★★$510E 的调用现场★只有 P324 钉过的那七枚 JSR"
    );
    // ── ② 逐枚现抄最后一枚 PHA 的取数指令，以及它 <<3 之后的 y 底 ──
    let sites: [(u16, &str, u8); 7] = [
        (0x4D46, "$4D42 LDA #$00", 0x00),
        (0x553B, "$5538 LDA #$01", 0x08),
        (0x5628, "$5625 LDA #$00", 0x00),
        (0x6089, "$6086 LDA #$02", 0x10),
        (0x690F, "$690B LDA $434E,X", 0x00),
        (0x6B45, "$6B41 LDA #$00", 0x00),
        (0x6C2D, "$6C2A LDA #$FC", 0xE0),
    ];
    let mut bases: BTreeMap<u16, u8> = BTreeMap::new();
    for (caller, want_source, want_base) in sites {
        let (rendered, base) = p327_y_base(&l, caller);
        assert_eq!(
            rendered,
            want_source.to_string(),
            "★★${caller:04X}★压 y 底之前的取数指令应当是 {want_source}"
        );
        assert_eq!(
            base, want_base,
            "★★${caller:04X}★摆给 $52EC 的 y 速度底应当是 {want_base:#04X}"
        );
        bases.insert(caller, base);
    }
    assert!(
        l.at(0x6C2C, "P327 证人二：枪炸压 y 底").is("PHA", "")
            && l.at(0x6C2A, "P327 证人二：枪炸的 y 底立即数")
                .is("LDA", "#$FC"),
        "★★$6C2D 现场：$6C2A LDA #$FC → $6C2C PHA ⇒ ★全 ROM 唯一一枚★非零以外的 y 底"
    );
    // ── ③ $690F 那一枚压的是 flier_y_vel，而它恒为 $00 ──
    assert!(
        l.at(0x690B, "P327 证人二：flier 那一支")
            .expands("flier_y_vel", 0x434E),
        "★★$690B 取的是 flier_y_vel"
    );
    let mut writers: Vec<u16> = l
        .mentions
        .get(&0x434E)
        .expect("★flier_y_vel 总得有人写")
        .iter()
        .filter(|(_pc, line)| line.mnemonic == "STA")
        .map(|(pc, _line)| *pc)
        .collect();
    writers.sort_unstable();
    assert_eq!(
        writers,
        vec![0x6259u16],
        "★★整个 listing 里★以 STA 点名 $434E 的★只有 $6259★一枚"
    );
    assert!(
        l.at(0x6259, "P327 证人二：flier_y_vel 的写者")
            .expands("flier_y_vel", 0x434E)
            && l.at(0x6257, "P327 证人二：flier_y_vel 的值")
                .is("LDA", "#$00")
            && l.at(0x6254, "P327 证人二：写入前的落点")
                .is("STA", "$4349,X"),
        "★★$6257 LDA #$00 与 $6259 STA $434E,X★紧邻无分支（★$624F 的分支落 $6254★也直落这两枚）\
         ⇒ ★flier_y_vel★创建时★恒写 $00"
    );
    // ── ④ 七枚现场的 y 底全集 ──
    let values: BTreeSet<u8> = bases.values().copied().collect();
    assert_eq!(
        values,
        [0u8, 0x08, 0x10, 0xE0]
            .into_iter()
            .collect::<BTreeSet<u8>>(),
        "★★七枚现场压的 y 速度底★只有这四档"
    );
    let guns: Vec<u16> = bases
        .iter()
        .filter(|(_caller, base)| **base == 0xE0)
        .map(|(caller, _base)| *caller)
        .collect();
    assert_eq!(
        guns,
        vec![0x6C2Du16],
        "★★能出进位的那档 $E0★只有 explode_gun 一处（★其余六处的 y 底 ≤ $10）"
    );
    // ── ⑤ 纯算术的完整进位表 ──
    let mut carrying = 0usize;
    let mut per_base: BTreeMap<u8, usize> = BTreeMap::new();
    for base in [0u8, 0x08, 0x10, 0xE0] {
        for raw in 0..=0x0Fu8 {
            let scaled = raw << 1;
            let forms: [(&str, u8); 3] = [
                ("加原值", scaled),
                ("取负", scaled.wrapping_neg()),
                ("取负且多带一枚一", scaled.wrapping_neg().wrapping_add(1)),
            ];
            for (name, signed) in forms {
                let carry = u16::from(base) + u16::from(signed) >= 0x100;
                assert!(
                    !(base == 0 && carry),
                    "★★y 底 $00 时三支里★任何一枚★都不该出进位：\
                     ★初值 {raw} 形式 {name} 带符号 {signed}"
                );
                assert!(
                    !(name == "加原值" && carry),
                    "★★「加原值」那一支★四枚底★全不出进位（★$E0 + $1E = $FE）：★底 {base:#04X}"
                );
                if base == 0xE0 && name != "加原值" {
                    let want = scaled != 0;
                    assert!(
                        carry == want,
                        "★★y 底 $E0★走 {name}★时★出进位 ⟺ 缩放后的初值非零：\
                         ★初值 {raw} 带符号 {signed}"
                    );
                }
                if carry {
                    carrying += 1;
                    *per_base.entry(base).or_default() += 1;
                }
            }
        }
    }
    assert_eq!(
        per_base,
        [(0x08, 8), (0x10, 16), (0xE0, 30),]
            .into_iter()
            .collect::<BTreeMap<u8, usize>>(),
        "★★四枚底各自的进位格数（★每枚底 16×3＝48 格）：★$00★零格⇒表上连这一枚键都不出现、\
         ★$08★只有缩放值 ≤ $08★的取负两支、★$10 ≤ $10、★$E0★只要取负且初值非零★全包"
    );
    assert!(
        !per_base.contains_key(&0u8),
        "★★y 底 $00★那一档★一格都不进位（★计数表里连这枚键都不该有）⇒★P325 的 4,396 枚★枚枚 `$CF7B`★全靠这一条"
    );
    assert_eq!(
        carrying, 54,
        "★★192 格里出进位的★恰好 54 格★全在 $08/$10/$E0 三档上"
    );
}

/// P327 证人三：★冻结下来的★一枚枪炸的整本账（★口径＝`P327Burst::counts`＋`audit`＋
/// ★y 初值为零的枚数——★那一枚★正是闭式里★不出进位的一侧）。
#[derive(Clone, Copy)]
struct P327Frozen {
    /// `boot_quiet_game` 的种子。
    seed: u32,
    /// ★第一枚 `$5164` 之前★读到的 RNG 两枚＝枚数公式与 pos75 的自变量。
    entry_lo: u8,
    entry_hi: u8,
    /// create-loop 的步数。
    steps: usize,
    frags: usize,
    gave_up: usize,
    /// 进场 C=0 的步数／进场 C=1 的步数（★后者＝★实测到的 `$CF7C`）。
    carry_in_zero: usize,
    carry_in_one: usize,
    /// `$5237`★交出进位的枚数。
    carry_out: usize,
    /// 现算颜色（★走过 `$5245`★）的枚数。
    fresh_color: usize,
    /// 走过 `$514E LDA #$FF`（★而不是 `$5141 LDA #$01`★）那一支。
    pos75_ff: bool,
    /// ★y 初值为零★（⇒★不出进位★那一侧）的弹片枚数。
    y_zero: usize,
}

/// P327 证人三：★机测——★枪炸那一枚 `JSR $510E`★真出进位，★且那枚位★一枚不漏★接力给下一枚。
///
/// * ①★四枚冻结种子★（`0`／`1`／`6`／`7`）★逐枚把★入场 RNG、栈上六枚、步数、弹片/放弃、
///   ★进场 C 的两档、`$5237`★的出进位枚数、现算颜色枚数、pos75★走的那条支★钉死；
/// * ②★十二项审计★（★速度底 `(00,E0)`、`type == 4`、双 `ASL` 成对、`缩放 = y 初值 << 1`、
///   ★取负写回 `= 1 - 缩放`、两支汇合、`终值 = y 底 + 带符号速度`、`C 出 ⟺ 底 + 带符号 ≥ $100`、
///   ★`C 出 ⟺ y 初值非零`、★RNG 步 `= +$CF7B + C 进`、★C 的接力、★枚数/pos75/放弃的账）★全空；
/// * ③★issue #1 的 P0★就在这儿闭合：★进场 C=1 的步数★四枚种子合计 52＞0 ⇒ ★`$CF7C`★实测存在；
/// * ④★出进位枚数★＝★弹片枚数★−★y 初值为零的枚数★（★`$E0` 加上★非零补码必溢出）；
/// * ⑤★种子 0★那★十七行★逐枚账★整列冻结（★P326 那十二行的口径）。
#[test]
fn the_gun_explosion_pays_a_real_carry_and_hands_it_to_the_next_fragment() {
    let (probe, _frag, _bits) = p310_art_board(3, 3);
    let tab = p327_count_tab(&probe, 4);
    assert_eq!(tab, 14, "★★现抄的 shrp_count_tab[4] = $0E = 14");
    let frozen: [P327Frozen; 4] = [
        P327Frozen {
            seed: 0,
            entry_lo: 0xEB,
            entry_hi: 0xE6,
            steps: 17,
            frags: 17,
            gave_up: 0,
            carry_in_zero: 1,
            carry_in_one: 16,
            carry_out: 17,
            fresh_color: 1,
            pos75_ff: false,
            y_zero: 0,
        },
        P327Frozen {
            seed: 1,
            entry_lo: 0x0C,
            entry_hi: 0x46,
            steps: 14,
            frags: 14,
            gave_up: 0,
            carry_in_zero: 2,
            carry_in_one: 12,
            carry_out: 13,
            fresh_color: 1,
            pos75_ff: false,
            y_zero: 1,
        },
        P327Frozen {
            seed: 6,
            entry_lo: 0x2C,
            entry_hi: 0xF1,
            steps: 15,
            frags: 15,
            gave_up: 0,
            carry_in_zero: 5,
            carry_in_one: 10,
            carry_out: 11,
            fresh_color: 15,
            pos75_ff: true,
            y_zero: 4,
        },
        P327Frozen {
            seed: 7,
            entry_lo: 0x43,
            entry_hi: 0xEF,
            steps: 18,
            frags: 17,
            gave_up: 1,
            carry_in_zero: 4,
            carry_in_one: 14,
            carry_out: 14,
            fresh_color: 1,
            pos75_ff: false,
            y_zero: 3,
        },
    ];
    let mut carry_in_total = 0usize;
    let mut carry_out_total = 0usize;
    let mut frag_total = 0usize;
    let mut zero_total = 0usize;
    for case in frozen {
        let burst = p327_gun_burst(case.seed);
        let (frags, gave, c0, c1, fresh) = burst.counts();
        let y_zero = burst
            .steps
            .iter()
            .filter(|s| s.made && s.y_pre == 0)
            .count();
        let carry_out = burst.steps.iter().filter(|s| s.c_out).count();
        assert_eq!(
            (burst.entry_lo, burst.entry_hi),
            (case.entry_lo, case.entry_hi),
            "★★种子 {}：★入场 RNG 两枚应当是 {:02X},{:02X}",
            case.seed,
            case.entry_lo,
            case.entry_hi
        );
        assert_eq!(
            burst.stack,
            vec![0xFCu8, 0x00, 0xA4, 0x02, 0x12, 0x04],
            "★★种子 {}：★$6C2D★栈上六枚（★浅→深）应当是 y 底 $FC／x 底 $00／row $A4／\
             ★col_lo $02／col_hi $12／type $04",
            case.seed
        );
        assert_eq!(
            (
                burst.steps.len(),
                frags,
                gave,
                c0,
                c1,
                carry_out,
                fresh,
                y_zero
            ),
            (
                case.steps,
                case.frags,
                case.gave_up,
                case.carry_in_zero,
                case.carry_in_one,
                case.carry_out,
                case.fresh_color,
                case.y_zero
            ),
            "★★种子 {}：★那本账的八个计数一枚都不许动",
            case.seed
        );
        assert_eq!(
            burst.saw_pos75_ff,
            case.pos75_ff,
            "★★种子 {}：★pos75 应当走 {} 那一支",
            case.seed,
            if case.pos75_ff {
                "$FF（现算）"
            } else {
                "$01（回收）"
            }
        );
        assert!(
            burst.saw_pos75_one,
            "★★种子 {}：$5141 那一支每次调用★总得过一次",
            case.seed
        );
        assert_eq!(
            burst.audit(tab),
            Vec::new(),
            "★★种子 {}：★十二项审计★全空",
            case.seed
        );
        assert!(
            usize::from(case.entry_lo & 3) + usize::from(tab) + usize::from(case.entry_hi & 1)
                == burst.steps.len(),
            "★★种子 {}：★步数 = (rng_lo & 3) + count_tab[4] + (rng_hi & 1)",
            case.seed
        );
        carry_in_total += c1;
        carry_out_total += carry_out;
        frag_total += frags;
        zero_total += y_zero;
    }
    assert!(
        carry_in_total > 0,
        "★★issue #1 的 P0：★进场 C=1 的步数★必须数得出来（★实测 ★52★步，★全在枪炸现场）——\
         ★P325 那 4,396 枚★一枚都没有★不是 ROM 不出进位，★是那七枚现场★六枚的 y 底是 $00"
    );
    assert_eq!(
        carry_out_total,
        frag_total - zero_total,
        "★★出进位枚数 = 弹片枚数 − y 初值为零的枚数（★$E0 + 非零补码★必溢出）"
    );
    // ── ⑤ 种子 0 的逐枚账整列冻结 ──
    let seed0 = p327_gun_burst(0);
    assert_eq!(
        seed0.rows(),
        P327_SEED0_ROWS
            .iter()
            .map(|row| (*row).to_string())
            .collect::<Vec<String>>(),
        "★★种子 0★那枚枪炸的★十七行逐枚账★一枚都不许动"
    );
}

/// P327 证人三⑤：★种子 0★那枚枪炸的★十七行逐枚账（★冻结的实数，★口径＝`P327Burst::rows`）。
const P327_SEED0_ROWS: [&str; 17] = [
    "步 0 槽 2 种类1 掩码0F type4 rng EB/E6->66/B6 C进=0 y初 6 缩放12 取负写回245 带符号245 底(  0,224) 终值213 C出=1 ASL=3 取负=1 新色=1 放弃=0",
    "步 1 槽 3 种类3 掩码07 type4 rng 66/B6->E2/85 C进=1 y初 6 缩放12 取负写回245 带符号245 底(  0,224) 终值213 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 2 槽 4 种类3 掩码07 type4 rng E2/85->5E/55 C进=1 y初 5 缩放10 取负写回247 带符号247 底(  0,224) 终值215 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 3 槽 5 种类5 掩码07 type4 rng 5E/55->DA/24 C进=1 y初 5 缩放10 取负写回247 带符号247 底(  0,224) 终值215 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 4 槽 6 种类1 掩码0F type4 rng DA/24->56/F4 C进=1 y初 5 缩放10 取负写回247 带符号247 底(  0,224) 终值215 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 5 槽 7 种类3 掩码07 type4 rng 56/F4->D2/C3 C进=1 y初 5 缩放10 取负写回247 带符号247 底(  0,224) 终值215 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 6 槽 8 种类3 掩码07 type4 rng D2/C3->4E/93 C进=1 y初 4 缩放 8 取负写回249 带符号249 底(  0,224) 终值217 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 7 槽 9 种类5 掩码07 type4 rng 4E/93->CA/62 C进=1 y初 4 缩放 8 取负写回249 带符号249 底(  0,224) 终值217 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 8 槽10 种类1 掩码0F type4 rng CA/62->46/32 C进=1 y初 4 缩放 8 取负写回249 带符号249 底(  0,224) 终值217 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步 9 槽11 种类3 掩码07 type4 rng 46/32->C2/01 C进=1 y初 4 缩放 8 取负写回249 带符号249 底(  0,224) 终值217 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步10 槽12 种类3 掩码07 type4 rng C2/01->3E/D1 C进=1 y初 3 缩放 6 取负写回251 带符号251 底(  0,224) 终值219 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步11 槽13 种类5 掩码07 type4 rng 3E/D1->BA/A0 C进=1 y初 3 缩放 6 取负写回251 带符号251 底(  0,224) 终值219 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步12 槽 0 种类1 掩码0F type4 rng BA/A0->36/70 C进=1 y初 3 缩放 6 取负写回251 带符号251 底(  0,224) 终值219 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步13 槽 1 种类3 掩码07 type4 rng 36/70->B2/3F C进=1 y初 3 缩放 6 取负写回251 带符号251 底(  0,224) 终值219 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步14 槽 2 种类3 掩码07 type4 rng B2/3F->2E/0F C进=1 y初 2 缩放 4 取负写回253 带符号253 底(  0,224) 终值221 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步15 槽 6 种类5 掩码07 type4 rng 2E/0F->AA/DE C进=1 y初 2 缩放 4 取负写回253 带符号253 底(  0,224) 终值221 C出=1 ASL=3 取负=1 新色=0 放弃=0",
    "步16 槽10 种类1 掩码0F type4 rng AA/DE->26/AE C进=1 y初 2 缩放 4 取负写回253 带符号253 底(  0,224) 终值221 C出=1 ASL=3 取负=1 新色=0 放弃=0"
];
