//! The restart transition: the warm-init key loop, the `init_game` board
//! reset and the reload tail that follows it.
//!
//! The gun-timer tail (`$41E8`) raises the sticky `restart_pending` flag
//! when its DEC hits zero — the machine leaves the frame for `warm_init`
//! (`$400E`), whose prologue copies the score into the high score (the tick
//! mirrors that copy) and then parks in the key loop (`$4044`). The tick
//! cannot leave the frame, so the caller runs the restart transition when
//! the game restarts; [`restart_step`] is that transition: one pass of the
//! key loop, then — on a steer key — `init_game` (`$5CEC`) plus the reload
//! tail (`$405F-$40B1`).
//!
//! Machine facts the slice pins:
//!
//! - KEYLOOP (`$4044-$405B`): a key with bit 7 set stores 0 to KBDSTRB
//!   (`$C010`, out of domain) and to is_steerable (`$60AD`), then `$CE`
//!   proceeds as-is, `$D9` increments is_steerable to 1 and proceeds, and
//!   any other key re-enters the wait loop with is_steerable latched to 0.
//!   A bit-7-clear read (`$4047` BPL) spins without writing anything.
//! - `init_game` (`$5CEC-$5DE9`) clears, in domain order: the eight shell
//!   records (`$42F4+X`, X=`$48..0` — the `$42F4` pre-byte has no snapshot
//!   field), the bombs' eight fields per slot (`$6B49-$6B58`; the
//!   velocity-index pair `$6B59/$6B5A` survives), the four flier records
//!   (`$4344+X`, X=`$28..0` — the `$4344` pre-byte has no snapshot field),
//!   the twelve shrapnel arrays (velocities, status and colors ← 0; y,
//!   old-y, x-column, old-x-pixel and old-x-column ← 3; the x-pixel ×8
//!   array `$5850` survives — and the x-column store fires twice,
//!   `$5D3B`/`$5D3E`, a duplicate write with no effect), the gun angle
//!   (`$42EA` ← `$34`, which the tail overwrites to 4), the gun timer,
//!   sabotage side and walk-in-progress flag (`$42E8`/`$5B28`/`$5B27` ← 0),
//!   the ground columns 1..=36 (`$43E5+X`, X=`$24..0` — the store loop
//!   writes X=`$24..$01` before its BNE stops, so column 0 and columns
//!   37..=39 survive) with the turret-base bump (16 ← 3, 17..20 ← 4, 21 ← 3), and
//!   the score (`$42EB/$42EC` ← 0).
//! - The paratrooper records (`$436D`), the shrapnel scan cursor (`$52E5`),
//!   the RNG word, the high score, the drop thresholds, the bomber and
//!   helicopter counts (`$42D5`/`$6429`), the bomb-drop counter (`$42DB`),
//!   the old gun angle (`$42E9`) and the rest of the saboteur walk block
//!   survive the restart — the machine does not reset them. The count words
//!   have no writer outside `UpdateFliers` (the entry zeroing `$628C`/
//!   `$628F`, the scan increments `$62B2`/`$62B7` and the ×4 rotor
//!   write-back `$634F-$6354`; the only other references are the read-only
//!   occupancy ORA `$5954`/`$5957` and the sound `SBC` `$635C`): warm init,
//!   cold init and `init_game` never touch them, so the stale words persist
//!   through the game-over window until the restart frame's own
//!   `UpdateFliers` run recounts them (the P46 code forensics; the routine
//!   "survivors" assertions and the frame-level restart zero-diff pin both
//!   ends).
//! - The reload tail (`$405F-$40B1`) writes the two cooldowns (`$42D6`/
//!   `$42D7` ← `$1E`), the gun and target angles (← 4), the fire/delay/
//!   wave counters, the bomber mode, the heli-mode counter and the
//!   difficulty (← 0), clears the paddle sel flag, calibrates the paddles
//!   (paddle_num ← 0, read paddle 0 into `$42DC`, paddle_num ← 1, read
//!   paddle 1 into `$42DD` — the byte ends at 1) and tails into `late_entry`
//!   (`$40DD`) with X=`$FF` and the last paddle reading in A.
//! - Out of domain: the KBDSTRB write, the video-mode soft switches, the
//!   two `delay_41k` calls, the `$43BD` pre-ground array and the `$6C5B`
//!   once flag (both cleared, no snapshot field), the HIRES page clear
//!   (`$2000-$3FFF`), the ground/box repaint, the gun-base XOR and the
//!   DrawScore tail.
//! - The late-entry header (`$40DD-$4127`) runs between the restart tail
//!   and the frame's UpdateGame entry: the `INX` difficulty restack
//!   (X=`$FF`→0 on restart), the `$42DB` ← A store (the last paddle
//!   reading), the threshold-table reads (`$440D`/`$4413` indexed by the
//!   post-INX X), and the heli-mode/wave counter logic. [`late_entry_step`]
//!   implements it; the restart path enters with X=`$FF` and A = the last
//!   `read_paddle` result, the difficulty-progression path enters with
//!   X = difficulty.

use crate::entities::{Flier, Shell};
use crate::input::read_paddle_value;
use crate::rules::{FLIER_THRESHOLDS, PARA_THRESHOLDS};
use crate::score::Bcd16;
use crate::screen::Screen;
use crate::state::{store_low_byte, DomainSnapshot, FLIER_SLOTS, SHELL_SLOTS};

/// What one restart pass consumes: the key-loop key and the two paddle
/// counter counts the calibration reads, in machine order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestartInput {
    /// The `$C000` byte (bit 7 = strobe). Bit 7 clear means the machine is
    /// still waiting in the key loop — the pass writes nothing.
    pub keyboard: u8,
    /// The `$C064`/`$C065` counter counts: paddle 0 first, then paddle 1.
    pub paddle_counts: [u8; 2],
}

/// The key-loop verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartOutcome {
    /// No key, or a key that is neither `$CE` nor `$D9`: the machine
    /// re-enters the wait loop (a keyed press latches is_steerable to 0)
    /// and the board stays as it was.
    StillWaiting,
    /// The steer key was accepted: `init_game` cleared the board and the
    /// tail reloaded the counters. The next frame is the new game.
    Restarted,
}

/// `$4044-$40B1`: one key-loop pass, then — on `$CE`/`$D9` — the
/// `init_game` board reset and the reload tail. Consumes the sticky
/// `restart_pending` flag the tick raises on the gun timer's restart.
/// `$4044-$40B1` with the page in hand: the same transition, and the page
/// writes that belong to it (`$5D8B-$5DE6`).
///
/// This is the only author a fresh game's page has. Before it, the domain could
/// say the pedestal is lit on a new game (P77h read that off the listing) but
/// could not produce it; with it, the clear, the ground strip, the turret block,
/// the ungated pedestal and the score glyphs all come out of the domain, in the
/// machine's order, so the fresh page is a prediction rather than an assumption.
///
/// The two branches that do not reach `init_game` (no key, or a key that is not
/// a steer key) leave the page exactly as they found it, which is the machine's
/// behaviour too: the key loop spins without writing.
pub fn restart_step_with_page(
    snapshot: &mut DomainSnapshot,
    input: RestartInput,
    page: &mut Screen,
) -> RestartOutcome {
    restart_inner(snapshot, input, Some(page))
}

/// The records-and-zero-page half of the transition, for callers that hold no
/// page. See [`restart_step_with_page`] for the page-owning form.
pub fn restart_step(snapshot: &mut DomainSnapshot, input: RestartInput) -> RestartOutcome {
    restart_inner(snapshot, input, None)
}

fn restart_inner(
    snapshot: &mut DomainSnapshot,
    input: RestartInput,
    page: Option<&mut Screen>,
) -> RestartOutcome {
    // `$4044-$4047`: bit 7 clear — the wait loop spins without writing.
    if input.keyboard & 0x80 == 0 {
        return RestartOutcome::StillWaiting;
    }
    // `$404B` KBDSTRB (out of domain) + `$404E`: any keyed press latches
    // is_steerable to 0.
    snapshot.is_steerable = 0;
    // `$4051-$4059`: `$CE` proceeds as-is; `$D9` arms steering; anything
    // else re-enters the wait loop.
    let steer_right = match input.keyboard {
        0xd9 => true,
        0xce => false,
        _ => return RestartOutcome::StillWaiting,
    };
    if steer_right {
        snapshot.is_steerable = 1;
    }

    // `init_game` (`$5CEC-$5DE9`), in-domain surface.
    // `$5CF0`: the shell records (`$42F4+X`, X=`$48..0`).
    snapshot.shells = [Shell::default(); SHELL_SLOTS];
    // `$5CF8`: the bombs' eight fields per slot (`$6B49-$6B58`); the
    // velocity-index pair survives.
    for bomb in snapshot.bombs.iter_mut() {
        bomb.old_status = 0;
        bomb.old_x_lo = 0;
        bomb.old_x_hi = 0;
        bomb.old_y = 0;
        bomb.status = 0;
        bomb.x_lo = 0;
        bomb.x_hi = 0;
        bomb.y = 0;
    }
    // `$5D17`: the flier records (`$4344+X`, X=`$28..0`).
    snapshot.fliers = [Flier::default(); FLIER_SLOTS];
    // `$5D1F-$5D48`: the twelve shrapnel arrays — velocities, status and
    // colors clear; the position fields preset to 3; the x-pixel ×8 array
    // survives.
    for fragment in snapshot.shrapnel.iter_mut() {
        fragment.x_velocity = 0;
        fragment.y_velocity = 0;
        fragment.status = 0;
        fragment.color = 0;
        fragment.old_status = 0;
        fragment.old_color = 0;
        fragment.x_column = 3;
        fragment.y = 3;
        fragment.old_x_pixel_x8 = 3;
        fragment.old_x_column = 3;
        fragment.old_y = 3;
    }
    // `$5D4A-$5D5A`: the gun timer, the sabotage side and the
    // walk-in-progress flag. The gun angle also lands here (`$34`) but the
    // tail overwrites it to 4, so the domain keeps the net value.
    snapshot.exploding_gun_counter = 0;
    snapshot.sabotage_side = 0;
    snapshot.saboteur.walk_in_progress = 0;
    // `$5D4F LDA #$00` … `$5D5A STA $6C5B`: the same `LDA #$00` also clears
    // `explode_gun`'s pedestal once flag, so a restarted game may paint the
    // pedestal again on its first explosion. What stays out of the domain is
    // the *ungated* pedestal draw further down this same pass at `$5DDB` —
    // `restart_step` owns records and zero page, not a page.
    snapshot.gun_base_drawn = false;
    // `$5D61-$5D80`: the ground columns 1..=36 clear (the store loop writes
    // X=`$24..$01` before its BNE stops, so column 0 and columns 37..=39
    // survive), then the turret-base bump. The `$43BD` pre-ground array
    // clears beside them (from its second byte) and has no snapshot field.
    for column in &mut snapshot.ground[1..37] {
        *column = 0;
    }
    snapshot.ground[16] = 3;
    snapshot.ground[17] = 4;
    snapshot.ground[18] = 4;
    snapshot.ground[19] = 4;
    snapshot.ground[20] = 4;
    snapshot.ground[21] = 3;
    // `$5DDE`: the score clears, and `$5DE6` tails into DrawScore. The page
    // tail runs here because that is where its reader is: the four writes before
    // `$5DE6` never look at the score, and the DrawScore glyph does, so running
    // [`Screen::init_page_pass`] against the cleared value reproduces the
    // machine's order exactly. `$405F-$40B1` (the reload tail) writes no page
    // byte at all, which is what lets the whole tail sit inside this function.
    snapshot.score = Bcd16::ZERO;
    if let Some(page) = page {
        page.init_page_pass(snapshot.score);
    }

    // The reload tail (`$405F-$40B1`), in-domain surface. The video-mode
    // soft switches and the two `delay_41k` calls stay out.
    snapshot.flier_create_counter = 0x1e;
    snapshot.drop_event_counter = 0x1e;
    // `$4077`: the net gun angle — the tail overwrites init_game's `$34`.
    snapshot.current_gun_angle = 4;
    snapshot.desired_gun_angle = 4;
    snapshot.button_fire_counter = 0;
    snapshot.wave_counter = 0;
    snapshot.delay_counter = 0;
    snapshot.bomber_mode = 0;
    snapshot.heli_mode_counter = 0;
    snapshot.difficulty = 0;
    snapshot.paddle_sel_flag = 0;
    // `$4094-$40A9`: paddle calibration — paddle_num ← 0, read paddle 0,
    // paddle_num ← 1, read paddle 1; the byte ends at 1.
    snapshot.paddle_num = 1;
    snapshot.paddle_prev = [
        read_paddle_value(input.paddle_counts[0]),
        read_paddle_value(input.paddle_counts[1]),
    ];
    // The machine tails into late_entry (`$40DD`) with X=`$FF` and the last
    // paddle reading in A; the first-frame entry (the difficulty restack and
    // the `$42DB` ← A store) belongs to the next frame — pending slice.
    snapshot.restart_pending = false;
    RestartOutcome::Restarted
}

/// ★【P134a】The X the reload tail hands the late-entry header at `$40DD`.
///
/// Measured mid-frame on **every** restart boundary of both ride seeds
/// (`domain_game_restart_tests` reads the same 46 instructions with `X=$FF` each time,
/// and `cross_the_boundary` pins it on every death of every band), and the value the
/// standalone replay has always had to be **handed** as part of its latch. The reason a
/// caller can stop reading it off a CPU is that the domain already models what it
/// belongs to: the header's first instruction is `INX`, and the restart leaves
/// [`DomainSnapshot::difficulty`] at 0 — so this byte is exactly one below the
/// difficulty the restart leaves behind, which is what [`restart_late_entry`] checks
/// rather than assumes.
pub const RESTART_LATE_ENTRY_X: u8 = 0xff;

/// ★【P185a】Which paddle port the **reload tail** leaves behind — and therefore which port the
/// restart frame's body reads.
///
/// This is **not** the port the dead session was left on. 【P134a】 derived the tail's order from
/// the disassembly (write `paddle_num ← 0`, read into `$42DC`, write `paddle_num ← 1`, read into
/// `$42DD` — the byte ends at 1 and `A` keeps the **second** reading), 【P137a】 measured that order
/// with the two ports moved apart on a live board, and 【P142a】 then read the pair that reaches the
/// restart frame's body and recorded it as `(port 1, count 75)` for two knobs parked apart. The tail
/// overwrites `$42DE` before the body runs, so the only port a caller can name for that one frame
/// without a CPU in the room is this one.
///
/// A different law from [`crate::player_policy::STEERING_PADDLE`], which happens to hold the same
/// byte. That one is **wiring**: where the hand sits while a life is being played, stated by the
/// front end before [`crate::Game::policy_input`] can turn an ask into a frame. This one is the
/// reload tail's own bookkeeping: which of its two calibration reads is the last. No witness equates
/// them and none should — a harness that moved the hand to the other port would change that one
/// number and leave this one alone.
///
/// ★【P185a】 measured the two apart rather than merely asserting them. A ride whose life had read
/// port 0 on 1,049 of its 1,051 frames dies with `paddle_num == 0`; feeding the restart frame's body
/// the count for **that** port leaves five fields out of step with the board on the restart boundary
/// itself (`desired_gun_angle` 52 vs 4, `current_gun_angle` 8 vs 4, `paddle_prev` `[52, 52]` vs
/// `[52, 42]`, `paddle_num` 1 vs 0, `paddle_sel_flag` 1 vs 0), while the same ride driven from this
/// port matches field for field and page byte for byte. Both directions are witnesses: the
/// board-side one is `domain_host_position_tests::a_whole_life_rides_on_positions_alone` in
/// `sabotage-semantic`, and
/// `lifecycle_tests::the_restart_door_at_positions_reads_the_tails_knob_not_the_dead_sessions` says
/// the same thing with no board in the room.
///
/// One consequence worth stating, because it is why this byte has to be **named** rather than looked
/// up: it is not readable afterwards. The body this write arms flips `$42DE` again on a small move
/// (【P139a】's alternation), so a restarted session opens its *next* frame on the other port — which
/// is exactly what that ride's new life records by opening on port 0. By the time a caller could ask
/// the session, the answer has been written once more.
pub const RELOAD_TAIL_BODY_PADDLE: u8 = 1;

/// ★【P134a】Derive the late-entry latch from the session's **own** state, so that restarting
/// a game is no longer an operation that requires a 6502 to be standing next to it.
///
/// Every caller of [`crate::Game::restart_frame`] had to arrive holding the X and A
/// registers of a live CPU: the harness read them mid-frame at `$40DD` and handed them
/// over, so the pair was a measured latch (the replay's `LATE_ENTRY_LATCH = { x: $FF,
/// a: $34 }`) rather than something the model could produce. Both halves are already
/// the domain's own business:
///
/// * **X** is [`RESTART_LATE_ENTRY_X`]; its doc says why it is one below the difficulty
///   the restart stores.
/// * **A** is the **last** `read_paddle` of the calibration pair at `$4094-$40A9`, which
///   [`restart_inner`] stores into [`DomainSnapshot::paddle_prev`] — paddle 1, because
///   the tail reads paddle 0 first and paddle 1 second, and `A` keeps the second
///   reading. That is the same byte 【P131a】 found arming the drop budget on 18 of 18
///   crossings: at a resting paddle it is `read_paddle_value(0)` = `$34`, and the
///   restart's `$40E1` store is what makes it the new wave's first drop budget.
///
/// 【P137a】that order stopped being an inference in the same session that turned the pair
/// into a pin. With the two ports moved apart on the board
/// (`sabotage-semantic`'s `domain_paddle_band_tests`), `X` — which is also the port index
/// the call reads — walks `0, 1` at `$4225`; port 0's count goes far past the dead band
/// and `A` still lands on the resting `$34`; port 1's count moves `A` down to `$04`. The
/// second reading is the one that survives, on eight bands.
///
/// 【P137a】one caution that only shows up once the ports move: `paddle_prev` is a *shared*
/// byte. The first frame body reads a port again and overwrites both halves of it, while
/// `$42DB` keeps the calibration byte — so this function reports the latch only until a
/// frame body has run, which is exactly the moment [`crate::Game::restart_after_death`]
/// reads it. Handing it a snapshot from further along reports the frame's own reading.
///
/// Read it **after** the restart step (that is when the calibration pair exists), which
/// is how [`crate::Game::restart_after_death`] uses it.
#[must_use]
pub fn restart_late_entry(snapshot: &DomainSnapshot) -> LateEntryInput {
    LateEntryInput {
        x: RESTART_LATE_ENTRY_X,
        a: snapshot.paddle_prev[1],
    }
}

/// What the late-entry header consumes: the X and A register values at
/// `$40DD` entry. The restart tail leaves X=`$FF` and A = the last
/// `read_paddle` result; the difficulty-progression path leaves
/// X = difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LateEntryInput {
    /// The X register at `$40DD` (before the `INX`).
    pub x: u8,
    /// The A register at `$40DD` (the last paddle reading).
    pub a: u8,
}

/// `$40DD-$4127`: the late-entry header that runs between the restart
/// tail (or the difficulty-progression dispatch) and the frame's
/// UpdateGame entry. The machine always falls through to `$412A`;
/// this function applies the in-domain writes and returns.
pub fn late_entry_step(snapshot: &mut DomainSnapshot, input: LateEntryInput) {
    // `$40DD`: INX (X ← X+1).
    let x = input.x.wrapping_add(1);
    // `$40DE`: STX $42E0 (difficulty ← X).
    snapshot.difficulty = x;
    // `$40E1`: STA $42DB (bomb_drop_counter ← A).
    snapshot.bomb_drop_counter = input.a;
    // `$40E4/$40E7`: para_drop_threshold ← para_thresholds[X].
    snapshot.para_drop_threshold = PARA_THRESHOLDS[x as usize % 6];
    // `$40EA/$40ED`: flier_create_threshold ← flier_thresholds[X].
    snapshot.flier_create_threshold = FLIER_THRESHOLDS[x as usize % 6];
    // `$40F0`: INC $42E2 (heli_mode lo ← +1).
    let lo = ((snapshot.heli_mode_counter & 0xFF) as u8).wrapping_add(1);
    snapshot.heli_mode_counter = store_low_byte(snapshot.heli_mode_counter, lo);
    // `$40F3`: BNE $412A — if lo != 0 the wave logic is skipped.
    if lo != 0 {
        return;
    }
    // `$40F5`: INC $42E3 (heli_mode hi ← +1).
    let hi = (((snapshot.heli_mode_counter >> 8) & 0xFF) as u8).wrapping_add(1);
    snapshot.heli_mode_counter = (hi as u16) << 8;
    // `$40FB/$40FD`: CMP #$03 / BCC $412A — if hi < 3, skip the wave reset.
    if hi < 3 {
        return;
    }
    // `$40FF-$4101`: hi ← 0 (the counter wraps to zero).
    snapshot.heli_mode_counter = 0;
    // `$4104-$4106`: delay ← 6.
    snapshot.delay_counter = 6;
    // `$4109`: INC $42EF (wave ← +1).
    snapshot.wave_counter = snapshot.wave_counter.wrapping_add(1);
    // `$410F/$4111`: CMP #$06 / BCC $412A — if wave < 6, skip the reset.
    if snapshot.wave_counter < 6 {
        return;
    }
    // `$4113-$4115`: wave ← 1.
    snapshot.wave_counter = 1;
    // `$4118-$411D`: delay ← 100, bomber_mode ← 100.
    snapshot.delay_counter = 100;
    snapshot.bomber_mode = 100;
    // `$4120-$4127`: bomb_drop ← (difficulty+1) * 4 (the difficulty
    // restack value doubled twice).
    snapshot.bomb_drop_counter = x.wrapping_add(1).wrapping_mul(4);
}

#[cfg(test)]
mod restart_tests {
    use super::{
        late_entry_step, restart_step, restart_step_with_page, LateEntryInput, RestartInput,
        RestartOutcome,
    };
    use crate::entities::{Bomb, Flier, Para, Shell, Shrapnel};
    use crate::input::read_paddle_value;
    use crate::score::Bcd16;
    use crate::screen::{
        hires_line, Screen, GUN_BASE_FIRST_COLUMN, GUN_BASE_FIRST_ROW, GUN_BASE_MASKS,
        GUN_BASE_ROWS, HIRES_PAGE_SIZE,
    };
    use crate::state::{
        DomainSnapshot, SaboteurWalk, BOMB_SLOTS, FLIER_SLOTS, GROUND_COLUMNS, PARA_SLOTS,
        SHELL_SLOTS, SHRAPNEL_SLOTS,
    };

    /// The garbage seed: every field the transition touches starts away from
    /// its reset value, and every field the machine leaves alone starts
    /// nonzero too — the survive assertions have teeth.
    fn seeded() -> DomainSnapshot {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[0] = 2;
        ground[5] = 4;
        ground[16] = 9;
        ground[17] = 1;
        ground[18] = 2;
        ground[19] = 3;
        ground[20] = 7;
        ground[21] = 6;
        ground[36] = 3;
        ground[37] = 8;
        ground[38] = 1;
        ground[39] = 5;
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0].active = 1;
        shells[3].active = 1;
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0].status = 2;
        fliers[2].status = 6;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0].status = 5;
        paras[3].status = 0xff;
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0].status = 5;
        bombs[0].velocity_index = 0x11;
        bombs[1].status = 0xff;
        bombs[1].x_lo = 0x33;
        bombs[1].velocity_index = 0x22;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        shrapnel[0].x_pixel_x8 = 0xa5;
        shrapnel[0].x_column = 0x11;
        shrapnel[0].status = 5;
        shrapnel[13].x_pixel_x8 = 0x5c;
        shrapnel[13].y = 0x22;
        shrapnel[13].old_status = 3;
        DomainSnapshot {
            score: Bcd16::new(0x34, 0x12),
            high_score: Bcd16::new(0x56, 0x78),
            restart_pending: true,
            printout: None, // the restart path authors no printout
            // Set on purpose: `$5D5A` clears this byte on the restart path, so
            // a seeded snapshot has to start lit for the clear to be a claim
            // rather than a no-op.
            gun_base_drawn: true,
            difficulty: 3,
            desired_gun_angle: 0x28,
            current_gun_angle: 0x20,
            old_gun_angle: 0x18,
            exploding_gun_counter: 1,
            is_steerable: 1,
            active_bomber_count: 2,
            active_bomb_count: 3,
            sound_pair: [0x07, 0x05],
            drop_event_counter: 0x14,
            flier_create_counter: 7,
            button_fire_counter: 0x0c,
            delay_counter: 0x64,
            bomber_mode: 1,
            bomb_drop_counter: 0x0a,
            paddle_prev: [0x10, 0x20],
            paddle_num: 0,
            paddle_sel_flag: 1,
            sabotage_side: 1,
            saboteur: SaboteurWalk {
                horizontal_mvmt: 5,
                walk_in_progress: 1,
                walk_x_hi: 0x12,
                walk_x_lo: 3,
                walk_y: 0x40,
                anim_mode: 2,
                extra_drop: 0x0a,
            },
            helicopter_count: 1,
            heli_mode_counter: 0x0102,
            rng_state: 0xabcd,
            para_drop_threshold: 0x11,
            flier_create_threshold: 0x22,
            wave_counter: 3,
            ground,
            shells,
            fliers,
            paras,
            bombs,
            shrapnel,
            shrapnel_cursor: 9,
            // Set on purpose: `$5CF0` clears `$42F4..$433C`, which stops **short**
            // of `$4340`, so a restart has to leave this byte alone.
            shell_window_tail: 0xa5,
        }
    }

    fn input(keyboard: u8) -> RestartInput {
        RestartInput {
            keyboard,
            paddle_counts: [0, 0],
        }
    }

    #[test]
    fn a_keyless_call_writes_nothing() {
        let mut snapshot = seeded();
        let before = snapshot.clone();
        let outcome = restart_step(&mut snapshot, input(0x41));
        assert_eq!(outcome, RestartOutcome::StillWaiting);
        assert_eq!(snapshot, before);
    }

    #[test]
    fn a_stray_key_latches_steering_off_and_waits() {
        let mut snapshot = seeded();
        let before = snapshot.clone();
        let outcome = restart_step(&mut snapshot, input(0xc1));
        assert_eq!(outcome, RestartOutcome::StillWaiting);
        // Everything else — including the pending flag — stays.
        let mut expected = before;
        expected.is_steerable = 0;
        assert_eq!(snapshot, expected);
    }

    #[test]
    fn the_left_steer_key_restarts_the_board() {
        let mut snapshot = seeded();
        let before = snapshot.clone();
        let outcome = restart_step(&mut snapshot, input(0xce));
        assert_eq!(outcome, RestartOutcome::Restarted);
        assert!(!snapshot.restart_pending);
        assert_eq!(snapshot.is_steerable, 0);
        // Entities: shells and fliers clear; the bombs lose their eight
        // fields but keep the velocity indexes; the paras survive whole.
        assert_eq!(snapshot.shells, [Shell::default(); SHELL_SLOTS]);
        // `$4340` sits past the clear loop's last store (`$42F4+$48 == $433C`), so
        // the kill scan's outside-the-table twin byte is a survivor of restart.
        assert_eq!(snapshot.shell_window_tail, before.shell_window_tail);
        assert_eq!(snapshot.fliers, [Flier::default(); FLIER_SLOTS]);
        assert_eq!(snapshot.paras, before.paras);
        for (slot, bomb) in snapshot.bombs.iter().enumerate() {
            assert_eq!(
                *bomb,
                Bomb {
                    velocity_index: before.bombs[slot].velocity_index,
                    ..Bomb::default()
                }
            );
        }
        // Shrapnel: velocities/status/colors clear, positions preset to 3,
        // the x-pixel ×8 bytes survive; the cursor survives.
        for (slot, fragment) in snapshot.shrapnel.iter().enumerate() {
            assert_eq!(
                *fragment,
                Shrapnel {
                    x_pixel_x8: before.shrapnel[slot].x_pixel_x8,
                    x_column: 3,
                    y: 3,
                    old_x_pixel_x8: 3,
                    old_x_column: 3,
                    old_y: 3,
                    ..Shrapnel::default()
                }
            );
        }
        assert_eq!(snapshot.shrapnel_cursor, 9);
        // Ground: 1..=36 clear with the turret-base bump; column 0 and
        // 37..=39 survive.
        let mut expected_ground = [0u8; GROUND_COLUMNS];
        expected_ground[0] = before.ground[0];
        expected_ground[16] = 3;
        expected_ground[17] = 4;
        expected_ground[18] = 4;
        expected_ground[19] = 4;
        expected_ground[20] = 4;
        expected_ground[21] = 3;
        expected_ground[37] = before.ground[37];
        expected_ground[38] = before.ground[38];
        expected_ground[39] = before.ground[39];
        assert_eq!(snapshot.ground, expected_ground);
        // Counters and angles.
        assert!(
            before.gun_base_drawn,
            "the fixture must start with the pedestal flag spent"
        );
        assert!(
            !snapshot.gun_base_drawn,
            "$5D5A stores the pass's own LDA #$00 into $6C5B, re-arming the pedestal"
        );
        assert_eq!(snapshot.score, Bcd16::ZERO);
        assert_eq!(snapshot.current_gun_angle, 4);
        assert_eq!(snapshot.desired_gun_angle, 4);
        assert_eq!(snapshot.exploding_gun_counter, 0);
        assert_eq!(snapshot.drop_event_counter, 0x1e);
        assert_eq!(snapshot.flier_create_counter, 0x1e);
        assert_eq!(snapshot.button_fire_counter, 0);
        assert_eq!(snapshot.delay_counter, 0);
        assert_eq!(snapshot.wave_counter, 0);
        assert_eq!(snapshot.bomber_mode, 0);
        assert_eq!(snapshot.heli_mode_counter, 0);
        assert_eq!(snapshot.difficulty, 0);
        assert_eq!(snapshot.paddle_sel_flag, 0);
        assert_eq!(snapshot.sabotage_side, 0);
        assert_eq!(snapshot.saboteur.walk_in_progress, 0);
        // Paddle calibration: released paddles read `$34`, num ends at 1.
        assert_eq!(snapshot.paddle_prev, [read_paddle_value(0); 2]);
        assert_eq!(snapshot.paddle_num, 1);
        // Survivors.
        assert_eq!(snapshot.high_score, before.high_score);
        assert_eq!(snapshot.old_gun_angle, before.old_gun_angle);
        assert_eq!(snapshot.bomb_drop_counter, before.bomb_drop_counter);
        assert_eq!(snapshot.active_bomber_count, before.active_bomber_count);
        assert_eq!(snapshot.active_bomb_count, before.active_bomb_count);
        assert_eq!(snapshot.sound_pair, before.sound_pair);
        assert_eq!(snapshot.helicopter_count, before.helicopter_count);
        assert_eq!(snapshot.rng_state, before.rng_state);
        assert_eq!(snapshot.para_drop_threshold, before.para_drop_threshold);
        assert_eq!(
            snapshot.flier_create_threshold,
            before.flier_create_threshold
        );
        assert_eq!(
            snapshot.saboteur.horizontal_mvmt,
            before.saboteur.horizontal_mvmt
        );
        assert_eq!(snapshot.saboteur.walk_x_hi, before.saboteur.walk_x_hi);
        assert_eq!(snapshot.saboteur.walk_x_lo, before.saboteur.walk_x_lo);
        assert_eq!(snapshot.saboteur.walk_y, before.saboteur.walk_y);
        assert_eq!(snapshot.saboteur.anim_mode, before.saboteur.anim_mode);
        assert_eq!(snapshot.saboteur.extra_drop, before.saboteur.extra_drop);
    }

    #[test]
    fn the_right_steer_key_arms_steering_and_restarts() {
        let mut snapshot = seeded();
        let outcome = restart_step(&mut snapshot, input(0xd9));
        assert_eq!(outcome, RestartOutcome::Restarted);
        assert_eq!(snapshot.is_steerable, 1);
        assert!(!snapshot.restart_pending);
        assert_eq!(snapshot.shells, [Shell::default(); SHELL_SLOTS]);
        assert_eq!(snapshot.score, Bcd16::ZERO);
        assert_eq!(snapshot.current_gun_angle, 4);
    }

    #[test]
    fn the_calibration_follows_the_paddle_counts() {
        let mut snapshot = seeded();
        restart_step(
            &mut snapshot,
            RestartInput {
                keyboard: 0xce,
                paddle_counts: [0xff, 0x00],
            },
        );
        assert_eq!(read_paddle_value(0xff), 0x04);
        assert_eq!(read_paddle_value(0x00), 0x34);
        assert_eq!(
            snapshot.paddle_prev,
            [read_paddle_value(0xff), read_paddle_value(0x00)]
        );
    }

    #[test]
    fn the_restart_path_restacks_difficulty_and_seeds_bomb_drop() {
        let mut snapshot = seeded();
        snapshot.heli_mode_counter = 0;
        late_entry_step(&mut snapshot, LateEntryInput { x: 0xff, a: 0x34 });
        assert_eq!(snapshot.difficulty, 0);
        assert_eq!(snapshot.bomb_drop_counter, 0x34);
        assert_eq!(snapshot.para_drop_threshold, 0x50);
        assert_eq!(snapshot.flier_create_threshold, 0x40);
        assert_eq!(snapshot.heli_mode_counter, 1);
    }

    #[test]
    fn the_progression_path_increments_difficulty() {
        let mut snapshot = seeded();
        snapshot.heli_mode_counter = 0;
        late_entry_step(&mut snapshot, LateEntryInput { x: 2, a: 0x20 });
        assert_eq!(snapshot.difficulty, 3);
        assert_eq!(snapshot.bomb_drop_counter, 0x20);
        assert_eq!(snapshot.para_drop_threshold, 0xc8);
        assert_eq!(snapshot.flier_create_threshold, 0xae);
        assert_eq!(snapshot.heli_mode_counter, 1);
    }

    #[test]
    fn the_heli_wrap_increments_the_high_byte_and_stops() {
        let mut snapshot = seeded();
        snapshot.heli_mode_counter = 0x00ff;
        snapshot.delay_counter = 0xaa;
        late_entry_step(&mut snapshot, LateEntryInput { x: 0xff, a: 0x34 });
        assert_eq!(snapshot.heli_mode_counter, 0x0100);
        assert_eq!(snapshot.delay_counter, 0xaa);
    }

    #[test]
    fn the_wave_reset_fires_when_heli_reaches_three() {
        let mut snapshot = seeded();
        snapshot.heli_mode_counter = 0x02ff;
        snapshot.wave_counter = 0;
        snapshot.delay_counter = 0xaa;
        late_entry_step(&mut snapshot, LateEntryInput { x: 0xff, a: 0x34 });
        assert_eq!(snapshot.heli_mode_counter, 0);
        assert_eq!(snapshot.delay_counter, 6);
        assert_eq!(snapshot.wave_counter, 1);
        assert_eq!(snapshot.bomber_mode, 1);
    }

    #[test]
    fn the_wave_counter_wrap_restacks_bomb_drop() {
        let mut snapshot = seeded();
        snapshot.heli_mode_counter = 0x02ff;
        snapshot.wave_counter = 5;
        snapshot.delay_counter = 0xaa;
        snapshot.bomber_mode = 0;
        late_entry_step(&mut snapshot, LateEntryInput { x: 0xff, a: 0x34 });
        assert_eq!(snapshot.heli_mode_counter, 0);
        assert_eq!(snapshot.delay_counter, 100);
        assert_eq!(snapshot.wave_counter, 1);
        assert_eq!(snapshot.bomber_mode, 100);
        assert_eq!(snapshot.bomb_drop_counter, 4);
    }
    /// A key that never reaches `init_game` must not touch the page either: the
    /// key loop spins without writing.
    #[test]
    fn a_stray_key_leaves_the_page_exactly_as_it_found_it() {
        let mut snapshot = seeded();
        snapshot.restart_pending = true;
        let mut page = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
        let before = *page.page();
        for key in [0x00u8, 0x41, 0xc1] {
            let outcome = restart_step_with_page(&mut snapshot, input(key), &mut page);
            assert_eq!(outcome, RestartOutcome::StillWaiting, "key {key:02X}");
        }
        assert_eq!(page.page(), &before, "a still-wait pass drew on the page");
    }

    /// The quirk P77h could only read off the listing, now produced: after a
    /// restart the pedestal is **lit** on the page while `gun_base_drawn` is
    /// still zero, because `$5DDB` draws ungated and `$5D5A` clears the flag on
    /// the same pass. That pairing is what makes the first explosion of every
    /// game erase the pedestal instead of drawing it.
    #[test]
    fn a_restart_paints_the_pedestal_while_the_once_flag_is_still_zero() {
        let mut snapshot = seeded();
        snapshot.restart_pending = true;
        let mut page = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
        let outcome = restart_step_with_page(&mut snapshot, input(0xce), &mut page);
        assert_eq!(outcome, RestartOutcome::Restarted);
        assert!(
            !snapshot.gun_base_drawn,
            "$5D5A clears the flag on the same pass that paints"
        );
        for row in 0..GUN_BASE_ROWS {
            for (column, &mask) in GUN_BASE_MASKS.iter().enumerate() {
                assert_eq!(
                    page.byte_at(
                        hires_line(GUN_BASE_FIRST_ROW + row as u8)
                            + u16::from(GUN_BASE_FIRST_COLUMN + column as u8)
                    ),
                    mask,
                    "pedestal row {}, column {}",
                    row,
                    column
                );
            }
        }
        // And the pageless entry still agrees on the records, since both forms
        // share one body: a fresh snapshot from each must be identical.
        let mut pageless = seeded();
        pageless.restart_pending = true;
        assert_eq!(
            restart_step(&mut pageless, input(0xce)),
            RestartOutcome::Restarted
        );
        assert_eq!(pageless, snapshot, "the page handle changed the records");
    }
}
