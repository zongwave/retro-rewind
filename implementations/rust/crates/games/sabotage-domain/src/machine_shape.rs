//! 【P276a】The machine-shape boundary: the four input-shape types, the four
//! free stepping-stone functions and the seven `Game` doors through which a
//! caller could hand this crate a raw device reading — quarantined behind a
//! single module, so the census (【P274a】) and everything that leans on it has
//! one place to point at.
//!
//! **Why a module boundary and not a feature.** The production frame mechanism
//! (`clock::tick` / `clock::update_game`) consumes the same shape types and the
//! same turret step, so the items cannot be cfg-gated off without taking the
//! frame with them. What the boundary claims instead is the census's premise:
//! the counted surface has **zero** production callers and **zero** front-end
//! callers (【P274a】 inventory); a front end reaches the domain only through
//! the semantic doors — `Game::press_key`, `Game::tick_positions`, the two
//! `*_at_positions` restarts, the player-policy pair — and the seven doors here
//! are reached only by the differential harness in `sabotage-semantic`.
//!
//! **The measurement rule (P274a, restated so the count is reproducible).** A
//! *machine-shape type* is a public struct whose public fields carry a raw
//! device reading or bundle other machine-shape types: [`GunInput`],
//! [`RestartInput`], [`LateEntryInput`], [`OpeningInput`] — **4** of them. A
//! *machine-shape door* is a public function that takes one of those types, or
//! a raw reading (`u8` count, `[bool; 2]` buttons, an `x`/`a` register pair),
//! as an **input**: the seven [`MachineShape`] doors on [`Game`] and the four
//! free stepping stones [`turret_input_step`], [`restart_step`],
//! [`restart_step_with_page`], [`late_entry_step`] — **7 + 4**.
//! `machine_shape_census_tests` pins the count and the signatures; this module
//! is where the counted surface lives.

use crate::entities::{Flier, Shell};
use crate::game::Game;
use crate::input::{read_paddle_value, TurretInputWorld, KEY_STROBE_BIT};
use crate::restart::{restart_late_entry, RestartOutcome};
use crate::rules::{FLIER_THRESHOLDS, PARA_THRESHOLDS};
use crate::score::Bcd16;
use crate::screen::Screen;
use crate::state::{store_low_byte, DomainSnapshot, FLIER_SLOTS, SHELL_SLOTS};

// ————————————————————————————————————————————————————————————————
// The four machine-shape types — the census's count of **4** (【P274a】).
// ————————————————————————————————————————————————————————————————

/// The raw input readings of one machine frame.
///
/// `keyboard` is the byte the machine reads from `$C000` (KBD): bit 7 set
/// means a key is strobed and bits 0-6 carry its ASCII code; bit 7 clear
/// is the machine's "no key" case (`BPL` at `$416F`) and the low bits are
/// ignored then, exactly like the hardware.
///
/// `paddle_count` is the value the `$C064`/`$C065` busy-wait loop leaves in
/// Y when it exits (the count the backend observes after triggering the
/// paddle through `$C070`), capped at `$FF` when the count wraps. Since
/// 【P144a】 the loop's timing is modelled too:
/// [`read_paddle_count_in_window`](crate::input::read_paddle_count_in_window)
/// turns a paddle *position*'s one-shot window into that count, and
/// [`read_paddle_value`] consumes the count the way `$4225` does.
///
/// `paddle_buttons` carries the `$C061`/`$C062` button states (bit 7 set =
/// pressed); [`check_button_step`](crate::input::check_button_step) reads the entry the selected paddle
/// number (`$42DE`) indexes, exactly like the machine's `LDA $C061,X`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GunInput {
    /// The `$C000` byte (bit 7 = strobe).
    pub keyboard: u8,
    /// The paddle counter count (0..=$FF).
    pub paddle_count: u8,
    /// The `$C061`/`$C062` button states, indexed by paddle number.
    pub paddle_buttons: [bool; 2],
}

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

/// What the opening frame reads from the outside world.
///
/// All three are the same kind of thing [`GunInput`] is: hardware readings the
/// program takes without producing them. `restart` is the `$C000` strobe byte
/// the key loop accepts plus the two paddle calibration counts, `late` is the
/// X and A the reload tail leaves at `$40DD`, and `frame` is that frame's
/// in-frame readings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningInput {
    /// The key-loop pass: the accepted steer key and the paddle counts.
    pub restart: RestartInput,
    /// The register values `late_entry_step` enters with.
    pub late: LateEntryInput,
    /// The readings the frame body sees.
    pub frame: GunInput,
}

// ————————————————————————————————————————————————————————————————
// The four free stepping stones — the census's count of **4**: the turret input
// step and the three restart walks. `restart_inner` is private: it belongs to
// `restart_step_with_page` and has no door of its own.
// ————————————————————————————————————————————————————————————————

/// `$416C`–`$41BA`: the turret input ports — the keyboard scan and the
/// paddle movement detection the machine runs between the flier-create
/// gate and the turret rotation step of every frame.
///
/// The keyboard section runs first: a strobed `$C4` raises the desired
/// angle by six (clamped at `$34`), a strobed `$C6` lowers it by six
/// (clamped at `$04`), and any other strobed key requests a shell — the
/// request runs [`fire_shell_step`](crate::updates::fire_shell_step). The
/// arithmetic is the machine's 8-bit
/// `ADC`/`SBC` — wrapping, so a desired angle seeded outside the
/// `4..=$34` play range wraps exactly like the hardware would (unreachable
/// in normal play, pinned by the unit tests anyway).
///
/// The paddle section runs unconditionally after it: the normalized
/// reading ([`read_paddle_value`]) is compared against the selected
/// paddle's previous reading; a difference of 2..=$FE (a real move — 0, 1
/// and the backwards one-step `$FF` are the small cases) latches the
/// reading as the new previous value, drives the desired angle to it and
/// sets the sel flag. A small move flips the paddle number instead — but
/// only while the sel flag is clear.
///
/// Returns whether a strobed key requested a shell (a key that is neither
/// `$C4` nor `$C6` with bit 7 set).
pub fn turret_input_step(world: &mut TurretInputWorld<'_>, input: GunInput) -> bool {
    // `$416C-$419E`: the keyboard scan. The strobe bit is the machine's
    // `BPL` test — a byte without bit 7 is "no key", however the low bits
    // look.
    let mut fire_requested = false;
    if input.keyboard & KEY_STROBE_BIT != 0 {
        match input.keyboard {
            // `$4176-$4185`: left — +6 (the `ADC #$05` rides the carry the
            // equal `CMP #$C4` set), clamped at $34.
            0xC4 => {
                let raised = world.desired_gun_angle.wrapping_add(6);
                *world.desired_gun_angle = if raised >= 0x35 { 0x34 } else { raised };
            }
            // `$4187-$4196`: right — −6 (the `SBC #$06` rides the carry
            // the equal `CMP #$C6` set), clamped at $04 — a borrow (result
            // ≥ $80) counts as "below the floor" too.
            0xC6 => {
                let lowered = world.desired_gun_angle.wrapping_sub(6);
                // `$4190` BMI: the subtraction borrowed (result ≥ $80) —
                // the floor. `$4192-$4194` CMP #$04/BCS keeps $04..=$7F;
                // the fall-through (`$4196`) clamps the rest.
                *world.desired_gun_angle = if lowered >= 0x80 {
                    4
                } else if lowered >= 4 {
                    lowered
                } else {
                    4
                };
            }
            // `$419E`: any other key — JSR $5DEA fire_shell (the machine's
            // fire_shell is gated on $42E8 == 0 and writes shell records,
            // the RNG and the score).
            _ => fire_requested = true,
        }
    }

    // `$41A1-$41BA`: the paddle movement detection. read_paddle (`$4212`)
    // loaded X with the paddle number; the domain indexes the previous
    // readings the same way.
    let reading = read_paddle_value(input.paddle_count);
    debug_assert!(
        *world.paddle_num < 2,
        "machine invariant: $42DE only ever holds 0 or 1"
    );
    let selected = usize::from(*world.paddle_num);
    let diff = reading.wrapping_sub(world.paddle_prev[selected]);
    if (2..=0xFE).contains(&diff) {
        // `$41B1-$41BA`: a real move — latch the reading, drive the
        // desired angle to it, set the sel flag.
        world.paddle_prev[selected] = reading;
        *world.desired_gun_angle = reading;
        *world.paddle_sel_flag = 1;
    } else if *world.paddle_sel_flag == 0 {
        // `$41BD-$41C7` (SmallMove): the sel flag gates the flip — with
        // it set (the paddle has driven the gun), the paddle number stays.
        *world.paddle_num ^= 1;
    }
    fire_requested
}

/// `$4044-$40B1`: one key-loop pass, then — on `$CE`/`$D9` — the
/// `init_game` board reset and the reload tail. Consumes the sticky
/// `awaits_key` flag the tick raises on the gun timer's restart.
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
    snapshot.awaits_key = false;
    RestartOutcome::Restarted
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

// ————————————————————————————————————————————————————————————————
// The seven machine-shape doors on [`Game`] — the census's count of **7**.
// ————————————————————————————————————————————————————————————————

/// The seven machine-shape doors on [`Game`], quarantined as a trait so the
/// census's claim — *the production path needs no machine-shape door* — is a
/// statement about imports: nothing on the production path names this trait,
/// and the only callers of these seven are the differential harness in
/// `sabotage-semantic`. Each door's doc carries its 【P###a】 provenance.
pub trait MachineShape {
    /// The first frame boundary of a fresh game, produced without a board.
    ///
    /// This is not a convenience wrapper around [`Game::attract`]: it is the
    /// machine's own shape. The frame that leaves the attract loop is the frame
    /// that leaves a destroyed gun - `$4044` key loop, `init_game` (`$5CEC`),
    /// the reload tail, the late-entry header `$40DD`, and the frame body
    /// **without the frame head**,
    /// (`update_game_with_screen`, no head) - so one code path opens both a
    /// first game and a restarted one, and the witnesses that hold for
    /// [`Game::restart_frame`] hold here for the same reason.
    ///
    /// # Panics
    ///
    /// If `input.restart` does not carry a key the loop accepts (`$CE`/`$D9`
    /// with bit 7 set): asking to open a game while declining to press the
    /// steer key has no machine counterpart. The waiting case is
    /// [`Game::attract`] plus [`Game::restart_frame`], which reports
    /// [`RestartOutcome::StillWaiting`].
    fn opening(high_score: Bcd16, input: OpeningInput) -> Self;

    /// ★【P136a】The opening frame a **player** can be given: the same frame as
    /// [`Game::opening`], but with the late-entry latch **derived** the way
    /// [`Game::restart_after_death`] derives it ([`crate::restart_late_entry`]) instead of
    /// handed in by a caller holding a live 6502.
    ///
    /// This closes 【P134a】’s sibling gap on the side that mattered more: [`Game::opening`]
    /// is how **every** board-free session in this workspace is built
    /// (`domain_opening_tests::domain_opening` and `domain_opening_seeded`, and through
    /// them every pure-domain ride and the standalone replay), and until now each of those
    /// began by being handed `{ x: $FF, a: $34 }` — two bytes of a machine that was not
    /// there. The two constructors now differ only in where the latch comes from, which is
    /// what makes their agreement a witness instead of a tautology
    /// (`lifecycle_tests::the_opening_frame_needs_no_cpu_registers`).
    ///
    /// Note **when** the A half is read: after the key loop accepted the steer key and the
    /// reload tail ran its paddle calibration, which is where the machine’s `A` comes
    /// from. This is not a detail a caller may move earlier: [`Game::attract`]’s snapshot
    /// has `paddle_prev` = `[0, 0]` there, because no `read_paddle` has run yet, so a latch
    /// read from the state the constructor *starts* with would arm the first drop budget
    /// with 0 — 【P132a】 measured that an empty budget lets the bomber reset run on the
    /// frame body, i.e. it opens the game on difficulty 1. Both halves of that are pinned in
    /// `lifecycle_tests::the_opening_frame_needs_no_cpu_registers`, which also pokes uneven
    /// paddle counts to show the header takes the **second** calibration reading.
    ///
    /// # Panics
    ///
    /// Exactly as [`Game::opening`] does: a key the loop declines has no machine
    /// counterpart here, and the waiting shape is [`Game::attract`] plus
    /// [`Game::restart_after_death`].
    fn opening_after_keyloop(high_score: Bcd16, restart: RestartInput, frame: GunInput) -> Self;

    /// ★【P177a】/【P180a】The opening a **hand** can be given: the same first frame as
    /// [`Game::opening_after_keyloop`], built by pressing the steer **code** and holding two knobs,
    /// so the opening names **no** `$C000` byte at all — the press, the two calibration counts, and
    /// the frame's paddle half are the whole input.
    ///
    /// The point is not the sugar — it is that the opening runs through the same door as every
    /// later life: the press goes into the session's own
    /// [`KeyLatch`](crate::input::KeyLatch) and
    /// [`Game::restart_from_press_by_hand`] reads it back at `$4044`'s moment, so a front end is
    /// built out of one kind of event only (a press between frames, plus what the hand holds on the
    /// two knobs). The board-free ride in `lifecycle_tests` is the witness that
    /// attract-play-die-restart needs nothing else: its six lives all open on presses, the first one
    /// included.
    ///
    /// `steer_code` is a seven-bit code — `$D9`/`$CE`'s other half, `0x59` or `0x4E`. Handing a
    /// strobed byte is the hardware's direction, not the hand's
    /// ([`KeyLatch::press`](crate::input::KeyLatch::press) masks it for
    /// exactly that reason). ★【P186a】 deleted the byte-shaped sibling this door grew from
    /// (`opening_from_press`, which no caller outside the crate had left), so the doors that still
    /// let a caller name a `$C000` reading are exactly the machine-shaped ones —
    /// [`Game::opening`]/[`Game::opening_after_keyloop`]/[`Game::restart_after_death`] — whose docs
    /// say they are reproducing a run rather than being played.
    ///
    /// # Panics
    ///
    /// Exactly as [`Game::opening_after_keyloop`] does, when `steer_code` is not a code the loop
    /// accepts: the waiting shape is [`Game::attract`] plus [`Game::press_key`] and
    /// [`Game::restart_from_press_by_hand`].
    /// # Panics
    ///
    /// Exactly as [`Game::opening_after_keyloop`] does, when `steer_code` is not a code the loop
    /// accepts.
    fn opening_from_press_by_hand(
        high_score: Bcd16,
        steer_code: u8,
        paddle_counts: [u8; 2],
        paddle_count: u8,
        paddle_buttons: [bool; 2],
    ) -> Self;

    /// One machine frame, driven by a **hand**: the caller supplies the paddle half —
    /// a count and the two button states — and the keyboard half comes out of this
    /// session's own [`KeyLatch`](crate::input::KeyLatch). ★【P181a】this is the **only** door into a frame body,
    /// and it replaced [`Game::tick`] (【P175a】) outright: the board-level byte
    /// door that used to sit next to it (`tick(GunInput)`) is gone, so there is no way
    /// left to name a frame's `$C000` reading. What a caller can say is that a key was
    /// **pressed** ([`Game::press_key`]) and where the paddle was.
    ///
    /// The paddle half stays a reading for a measured reason, not an unfinished one: a
    /// paddle count belongs to a `read_paddle` *call* and one frame makes two of them
    /// against two ports (【P137a】, recorded on `SemanticMachine::device_readings`),
    /// whereas a key press belongs to a **frame** and can therefore be modelled. A front
    /// end that knows the port *position* turns it into a count with
    /// [`crate::read_paddle_count_in_window`], which is how the rides feed this call
    /// without ever reading a CPU.
    ///
    /// Returns the [`GunInput`] the frame ran on — the record of what the latch answered
    /// and what the ports were polled at — so a ride can log the event instead of
    /// reconstructing it afterwards. The `sabotage-semantic` rides compare that keyboard
    /// byte against the emulator's own `$C000` on every boundary they cross
    /// (`SemanticMachine::key_latch_byte`; 【P178a】/【P179a】). It is deliberately **not**
    /// `#[must_use]`: a caller that only wants the frame to run has said everything it
    /// knows already (it pressed the keys and named the paddle), so the record is an
    /// excerpt for the witness, not an obligation on the hand.
    ///
    /// A frame body runs only where the board runs one: a session whose latch is already
    /// raised is parked at `$4044`, where the machine has no frame body, and the
    /// `debug_assert` inside says so instead of drawing a frame the board never drew.
    fn tick(&mut self, paddle_count: u8, paddle_buttons: [bool; 2]) -> GunInput;

    /// The restart frame: the key-loop pass, the late-entry latch, and the
    /// frame body - one call, with the same domain-resolved flier supply
    /// [`Game::tick`] uses. The session is **reset in place**: the same `Game`
    /// value goes on riding, because on the machine the same program restarts
    /// rather than a new one being loaded.
    ///
    /// This is the machine's shape, not a convenience. `$4044` spins in the key
    /// loop until a steer key arrives; on `$CE`/`$D9` it runs `init_game` (which
    /// is the only author a fresh game's opening page has), the reload tail
    /// falls into the late-entry header `$40DD`, and *that* falls through to the
    /// frame body `$412A`. So the restart frame takes the body **without** the
    /// frame head: the head's mode counters do not run on it, which is the one
    /// `heli_mode_counter` step that separates this from [`Game::tick`] (pinned
    /// by the frame-level restart test in `sabotage-semantic`). A restart is also
    /// not a clean slate, but not in the way it first looks: `init_game` zeroes
    /// the mode counter and the late entry's `INC $42E2` puts it back to `1`, so
    /// every restart leaves `1` and the counter carries nothing. What survives
    /// the clear is the RNG latch `$42E5:$42E4` (and with it the shape of the
    /// next ride), plus the saboteur's walk record, the high score and the sound
    /// latch; `domain_game_restart_tests` censuses all eight restart boundaries it
    /// rides and pins the latch so that two restarted rides come out identical.
    ///
    /// The two inputs are device state, not board data - the same kind of thing
    /// [`GunInput`] carries. `restart` is the `$C000` strobe byte and the two
    /// paddle counter counts the calibration reads; `late` is the X and A the
    /// reload tail leaves at `$40DD` (X=`$FF`, A = the last paddle reading). A
    /// caller reproducing a machine run supplies the measured values, and they do
    /// not change from one restart to the next: `domain_game_restart_tests`
    /// measures the latch mid-frame on every restart of two seeds and reads the
    /// same 46 instructions with `X=$FF`/`A=$34` each time. ★【P134a】A caller that is not
    /// reproducing a machine run — which is what the 去模拟器 end state is about — reaches for
    /// [`Game::restart_after_death`] instead and lets the session derive that pair itself.
    ///
    /// A pass that accepts no steer key returns [`RestartOutcome::StillWaiting`]
    /// and runs nothing after the key loop, because the machine does not: the
    /// loop spins without writing, and there is no frame body that frame.
    fn restart_frame(
        &mut self,
        restart: RestartInput,
        late: LateEntryInput,
        input: GunInput,
    ) -> RestartOutcome;

    /// ★【P134a】The restart a **player** can be given: the same restart frame as
    /// [`Game::restart_frame`], but with the late-entry latch derived from the session's
    /// own state ([`restart_late_entry`]) instead of handed in by a caller who read it off
    /// a live 6502.
    ///
    /// This is the seam the 去模拟器 end state needs, because it is the last place in the
    /// public API where restarting a game required CPU registers: [`Game::tick`] already
    /// takes nothing but [`GunInput`], and the flier art has been domain-owned since
    /// P77r. After this call a session is a program again — attract, play, die, restart,
    /// play — with no emulator behind it. The pair it derives is the measured latch
    /// (`{ x: $FF, a: $34 }` at a resting paddle), and `domain_game_restart_tests`
    /// witnesses that deriving it and handing it produce one and the same session, while
    /// `cross_the_boundary` checks the derivation against the board's own registers on
    /// every death of every band.
    fn restart_after_death(&mut self, restart: RestartInput, input: GunInput) -> RestartOutcome;

    /// ★【P176a】/【P180a】The restart a **hand** gives from beginning to end: the paddle half
    /// arrives as a count and two button states, and **both** `$C000` halves — the byte the key loop
    /// sees and the byte the frame's body reads — come out of this session's own
    /// [`KeyLatch`](crate::input::KeyLatch)
    /// instead of from a byte the caller names.
    ///
    /// ★【P186a】 closed the last gap on this seam: its sibling `restart_from_press` took the frame
    /// body's byte from the caller, so even a *press* door could be handed a `$C000` reading. Nothing
    /// outside this crate called it, so it is deleted rather than deprecated, and the byte now has
    /// exactly one home — [`Game::restart_after_death`], the machine-shaped door whose doc says it
    /// is reproducing a run.
    ///
    /// ★**When** the latch is read is part of this call, not an implementation detail. The key loop's
    /// `LDA $C000` at `$4044` runs **before** `$404B` clears the strobe, so a press that arrived
    /// while the session was parked is seen by the very pass it opens. Reading the latch after the
    /// pass instead would report the spent byte (`0x59`, not `0xD9`) and answer
    /// [`RestartOutcome::StillWaiting`] to a press the board accepts. The pass then spends the press
    /// exactly once, whether or not the code was one it accepts: `$4049/$404B` run before the
    /// `$CE`/`$D9` compares, so a declined key is spent too (see `note_key_loop_reading`).
    ///
    /// Why the body needs its own derivation: the accepted key's strobe is spent by the wait loop
    /// (`$404B`) and again inside the body (`$4173`), so for the rest of that frame the board's
    /// `$C000` answers with the **bare code**, and the latch is the thing that knows that. Naming the
    /// byte is what [`Game::restart_after_death`] still allows — the difference is not cosmetic: a
    /// strobed byte reaching the body asks for a shot (`_ => fire_requested`), while the bare code
    /// the latch hands back asks for nothing, which is why
    /// `lifecycle_tests::the_restart_bodies_on_the_latch_not_on_the_callers_byte` keeps the pair.
    ///
    /// The paddle half stays a reading for the measured reason recorded on [`Game::tick`]: a count
    /// belongs to a `read_paddle` call, not to a frame.
    fn restart_from_press_by_hand(
        &mut self,
        paddle_counts: [u8; 2],
        paddle_count: u8,
        paddle_buttons: [bool; 2],
    ) -> RestartOutcome;
}

impl MachineShape for Game {
    fn opening(high_score: Bcd16, input: OpeningInput) -> Self {
        let mut game = Self::attract(high_score);
        let OpeningInput {
            restart,
            late,
            frame,
        } = input;
        assert_eq!(
            game.restart_frame(restart, late, frame),
            RestartOutcome::Restarted,
            "opening() needs a key the key loop accepts; with a key it declines the
             machine keeps spinning in the key loop, so the caller wants
             Game::attract plus Game::restart_frame instead"
        );
        game
    }

    fn opening_after_keyloop(high_score: Bcd16, restart: RestartInput, frame: GunInput) -> Self {
        let mut game = Self::attract(high_score);
        assert_eq!(
            game.restart_after_death(restart, frame),
            RestartOutcome::Restarted,
            "opening_after_keyloop() needs a key the key loop accepts; with a key it
             declines the machine keeps spinning at $4044, so the caller wants
             Game::attract plus Game::restart_after_death instead"
        );
        game
    }

    fn opening_from_press_by_hand(
        high_score: Bcd16,
        steer_code: u8,
        paddle_counts: [u8; 2],
        paddle_count: u8,
        paddle_buttons: [bool; 2],
    ) -> Self {
        let mut game = Self::attract(high_score);
        game.press_key(steer_code);
        assert_eq!(
            game.restart_from_press_by_hand(paddle_counts, paddle_count, paddle_buttons),
            RestartOutcome::Restarted,
            "opening_from_press_by_hand() needs a code the key loop accepts; with one it declines
             the machine keeps spinning at $4044, so the caller wants Game::attract plus
             Game::press_key and Game::restart_from_press_by_hand"
        );
        game
    }

    fn tick(&mut self, paddle_count: u8, paddle_buttons: [bool; 2]) -> GunInput {
        let input = GunInput {
            keyboard: self.keyboard.reading(),
            paddle_count,
            paddle_buttons,
        };
        self.tick_on(input);
        input
    }

    fn restart_frame(
        &mut self,
        restart: RestartInput,
        late: LateEntryInput,
        input: GunInput,
    ) -> RestartOutcome {
        // 【P193a】the restart frame's page work starts here, **before** the frame
        // body: close-then-anchor at the state the key loop left, so the frame's net
        // count covers the opening picture *and* the body — the unit the board's two
        // page images measure across a restart frame. Both restart doors run this
        // same pair, and `tick_on` inside the same frame finds the window open.
        self.page.close_net_window();
        self.page.anchor_net();
        let outcome = restart_step_with_page(&mut self.snapshot, restart, &mut self.page);
        self.note_key_loop_reading(restart);
        if outcome != RestartOutcome::Restarted {
            return outcome;
        }
        self.finish_restart(late, input)
    }

    fn restart_after_death(&mut self, restart: RestartInput, input: GunInput) -> RestartOutcome {
        // 【P193a】the restart frame's page work starts here, **before** the frame
        // body: close-then-anchor at the state the key loop left, so the frame's net
        // count covers the opening picture *and* the body — the unit the board's two
        // page images measure across a restart frame. Both restart doors run this
        // same pair, and `tick_on` inside the same frame finds the window open.
        self.page.close_net_window();
        self.page.anchor_net();
        let outcome = restart_step_with_page(&mut self.snapshot, restart, &mut self.page);
        self.note_key_loop_reading(restart);
        if outcome != RestartOutcome::Restarted {
            return outcome;
        }
        let late = restart_late_entry(&self.snapshot);
        self.finish_restart(late, input)
    }

    fn restart_from_press_by_hand(
        &mut self,
        paddle_counts: [u8; 2],
        paddle_count: u8,
        paddle_buttons: [bool; 2],
    ) -> RestartOutcome {
        let loop_keyboard = self.keyboard.reading();
        let body_keyboard = self.keyboard.code();
        self.restart_after_death(
            RestartInput {
                keyboard: loop_keyboard,
                paddle_counts,
            },
            GunInput {
                keyboard: body_keyboard,
                paddle_count,
                paddle_buttons,
            },
        )
    }
}
