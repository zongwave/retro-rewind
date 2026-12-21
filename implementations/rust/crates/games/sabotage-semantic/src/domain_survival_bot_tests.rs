//! P92a: a closed-loop survival bot, aimed from state both sides can read.
//!
//! Every ride in this crate so far feeds the player an **open-loop** script —
//! the eight-frame `scripted_key` cycle, which dies at frame 1,046 with 0
//! points and never reaches the bomber phase (the `$4113` flip lands around
//! frame 4,608, and with a death every ~1,050 frames no bomb is ever dropped).
//! The long-run gate needs a life that *lasts*, so this module replaces the
//! script with a policy that reads the world each frame and answers with keys.
//!
//! Two properties make the policy usable as evidence rather than as a cheat:
//!
//! * **Two readers, one view.** The policy is a pure function of [`BotView`],
//!   a slice of [`DomainSnapshot`] — five numbers plus (since 【P258a】) the domain's own
//!   [`DomainSnapshot::boundary_sighting`] projection. The domain reader copies it
//!   from [`Game::snapshot`] (state the domain integrated itself); the machine
//!   reader copies it from [`SemanticMachine::domain_snapshot`] (the same
//!   fields decoded from 6502 RAM by the export path). The board rides assert
//!   the two views are equal **before every tick** — the policy cannot read a
//!   field the two sides disagree on, because it would have to name it first.
//! * **The latch model is measured, not assumed.** The policy names one key
//!   per frame; [`Latch`] turns that into the same strobe model the board-free
//!   rides use (strobe byte on the issue frame, bare code after). The board
//!   ride compares `device_readings()` against that latch every frame, so if
//!   the machine's `$C000` family disagrees with the model the ride stops
//!   there rather than drifting.
//!
//! The policy is a **fan sweep with a standing volley** (unit witnesses
//! below), and its shape is measured, not styled. Three facts drove it, each
//! pinned by a witness in this file:
//!
//! * `is_steerable == 1` during play, so `update_shells` re-latches **every
//!   live shell to the live gun angle each frame** (`$5EE4-$5F1A`): the volley
//!   is one swarm riding the barrel, not eight independent shots;
//! * the angle sets a **sweep**, not a ray (`the_flight_at_the_two_angle_extremes`,
//!   asserted): angle 28 climbs vertically at 8 rows/frame with `x` constant,
//!   angle 4 climbs 1.25 rows/frame while drifting 8 px/frame right, 52 mirrors
//!   it left. One angle number therefore buys a *band* of ground, not a line;
//! * that is why the policy is threat-blind on purpose. A single-target
//!   intercept tracker (angle from an inverted flight law, code since removed)
//!   died at 1,118 frames with score 0, while an open triangle sweep of the
//!   whole fan with a fire cadence rode **5,128 frames** (5,302 before P93a) — see
//!   `the_policy_variant_sweep`, the tuning ledger. The game rewards *area
//!   coverage by a moving wall of shells*, so [`decide`] sweeps the fan and
//!   fires on cadence, and is closed-loop only where the machine forces it:
//!   no key at all during the explode countdown.
//!
//! The frame counter that drives the sweep lives in [`Latch`] (shared by both
//! readers), so the policy stays a pure function of (view, latch) and the two
//! readers still have to agree before every tick.
//!
//! What this module does **not** prove. Not that the policy is *good* — only
//! that it is deterministic, state-driven, and long-lived enough to reach the
//! bomber phase (`the_bot_rides_the_domain_into_the_bomber_phase` pins death at
//! frame 5,128 with `bomber_mode` reaching `$64`). Not that the same ride holds
//! on the board: the board reader, the per-tick [`BotView`] equality, and
//! `device_readings()` against this latch are the next batch, so the two-reader
//! machinery asserted here is the *promise* that ride will be able to make, not
//! its result. And nothing about behaviour past the first death — the ride
//! stops at the restart latch and says so.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::{
    booted_machine, booted_machine_seeded, domain_opening, domain_opening_seeded,
    domain_opening_seeded_at_positions,
};
use crate::domain_tick_frame_tests::diff_fields;
use crate::domain_title_screen_tests::{off_screen_of, OffScreenAxis, TextAxis};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::{GunInput, LateEntryInput, MachineShape};
use sabotage_domain::{
    next_cadence_only_key, next_volley_key, paddle_count_for_position, read_paddle_value,
    restart_late_entry, text_line_addr, Bcd16, DomainSnapshot, Game, RestartOutcome, VolleyMemory,
    VolleySight, OFF_SCREEN_BYTES, RELOAD_TAIL_BODY_PADDLE, RESTART_LATE_ENTRY_X, TEXT_COLS,
};

/// The gun's screen position: the walker boundary sits at ground columns 16/21
/// and the muzzle tables centre on `x = 140`, `y = 166`. The vertical trail
/// leaves the barrel at (127, 148) — 13 px left and 18 rows below this anchor —
/// which is what `the_flight_at_the_two_angle_extremes` pins.
const GUN_X: i32 = 140;
const GUN_Y: i32 = 166;
/// `SHELL_DELTA_TABLE` mid: angle 28 climbs vertically at 8 rows/frame, and the
/// steer keys walk the angle away from it (`KEY_RAISE` toward the left flank,
/// `KEY_LOWER` toward the right; see `the_flight_at_the_two_angle_extremes`).
const UP_ANGLE: i32 = 28;
/// The steer keys with the strobe bit cleared. `0xD` (0x44) ADDs to the angle
/// and `0xF` (0x46) SUBtracts; in the shell tables a **larger** angle shoots to
/// the **left** (angle 28 vertical, 52 is `dx = -252`), so the raise key points
/// the gun leftward and the lower key rightward. Named by what they do to the
/// angle, not by the key cap.
const KEY_RAISE: u8 = sabotage_domain::ANGLE_RAISE_KEY;
const KEY_LOWER: u8 = sabotage_domain::ANGLE_LOWER_KEY;
/// The trigger itself: `$4044` reads space (`$20`) as the fire key, and
/// `fire_shell_step` charges one point for every strobe of it — so the key is
/// named by what it buys, not by the key cap.
pub(crate) const SHELL_KEY: u8 = sabotage_domain::FIRE_KEY;
/// Trigger cooldown in frames. With the decrement-then-test in [`decide`] this
/// makes the volley strobe **every second frame** (fire, steer, fire, steer,
/// …), which the variant sweep measured as the survivor: sparser and denser
/// trigger rates both died earlier (`the_policy_variant_sweep`).
const FIRE_COOLDOWN: u32 = sabotage_domain::VOLLEY_COOLDOWN_FRAMES;
/// Quarter-period of the triangle sweep, in frames. The ledger measured
/// p = 16/20/24/28/32/40 at 2,775/**5,128**/4,509/4,021/3,151/3,348 frames (the
/// p = 16 row was 4,774 and the leader 5,302 before P93a changed the flier-kill
/// moment, which re-rolls the RNG stream the spawn schedule is drawn from) — 20
/// is still the best of the six, and all six outlived every aiming variant and
/// the triggerless control (`the_policy_variant_sweep` holds the table).
const SWEEP_QUARTER: u32 = sabotage_domain::SWEEP_QUARTER_FRAMES;
/// How far one strobe of a steer key walks `$42E1`: [`sabotage_domain::adjust_gun_angle`]
/// ADDs/SUBtracts six (clamped to [`sabotage_domain::GUN_ANGLE_MIN`]..=
/// [`sabotage_domain::GUN_ANGLE_MAX`]), while [`sabotage_domain::gun_turn_step`] moves the
/// **live** angle at most four per frame toward it. Because the keys come in sixes, the barrel
/// cannot be parked on an arbitrary ask — 【P258a】's closed-loop rows therefore call the barrel
/// *aimed* when it sits within half a key step of the ask, which is as close as the keys can
/// hold it. [`the_tolerance_is_half_a_steer_key_step`] checks the constant against the domain's
/// own law, so the harness cannot quietly retune it.
pub(crate) const STEER_KEY_STEP: u8 = 6;

/// Pixels per HIRES byte column: `$4EDE` puts byte column `c` at pixel
/// `7·(c−1)`. It is what bounds the reach of one angle — the vertical volley
/// keeps `x / 7` constant, so a single angle covers one byte column and the fan
/// has to be swept to cover the sky.
const PARA_BYTE_PX: i32 = 7;

/// The one view the survival policy is allowed to read. Every field is a
/// machine-verifiable reading — the same numbers `domain_export` copies out of
/// 6502 RAM and the domain integrates on its own — so the two readers can be
/// required to agree before the policy may act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BotView {
    /// Live paras as `(x, y)`.
    paras: Vec<(u8, u8)>,
    /// Live shells as `(x, y, dy)` in 8.8 pixels, `dy` as a signed 16-bit raw.
    shells: Vec<(u8, u8, i16)>,
    /// `$42E1` — where the keys want the gun.
    desired_gun_angle: u8,
    /// The gun's live angle.
    current_gun_angle: u8,
    /// `$42E8` — nonzero means the explode countdown owns the frame.
    exploding_gun_counter: u8,
    /// 【P258a】`$42EA` plus every record that can be shot at, projected by the domain's own
    /// [`DomainSnapshot::boundary_sighting`]. Until this batch the closed-loop laws were
    /// unreachable
    /// from here: [`decide`] and every variant row above 2 are **open-loop** (angle from a clock),
    /// and the aiming laws need the falling records in the shape they take as arguments.
    /// ★This is not a second projection: both readers call the same domain method on their own
    /// snapshot, so a para, flier or bomb whose record the two sides disagree about fails the
    /// per-frame `assert_eq!` before the policy may act on it.
    sight: sabotage_domain::Sighting,
}

impl BotView {
    /// The domain reader: everything the policy reads, out of the snapshot the
    /// domain integrated itself.
    pub(crate) fn from_snapshot(snapshot: &DomainSnapshot) -> Self {
        Self {
            paras: snapshot
                .paras
                .iter()
                .filter(|para| para.is_active())
                .map(|para| (para.x, para.y))
                .collect(),
            shells: snapshot
                .shells
                .iter()
                .filter(|shell| shell.is_active())
                .map(|shell| {
                    let raw = ((u16::from(shell.dy.hi) << 8) | u16::from(shell.dy.lo)) as i16;
                    (shell.x.hi, shell.y.hi, raw)
                })
                .collect(),
            desired_gun_angle: snapshot.desired_gun_angle,
            current_gun_angle: snapshot.current_gun_angle,
            exploding_gun_counter: snapshot.exploding_gun_counter,
            sight: snapshot.boundary_sighting(),
        }
    }
}

/// The bot's own memory between frames: what it last issued and the trigger
/// cooldown. Not world state — the policy is deterministic given (view, history).
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct BotHistory {
    fire_cooldown: u32,
}

/// The keyboard latch model shared with the board-free rides: one key issued
/// per frame, strobed on the issue frame, bare on every frame after until the
/// next issue. `view` is read **before** `advance` so a decision can never see
/// a latch state it did not itself set.
#[derive(Debug)]
pub(crate) struct Latch {
    command: u8,
    strobe_pending: bool,
    /// Frames issued so far — the sweep clock. Part of the latch (not of the
    /// world) precisely so both readers carry it identically.
    pub(crate) frame: u32,
}

impl Latch {
    pub(crate) fn new(initial: u8) -> Self {
        Self {
            command: initial,
            strobe_pending: false,
            frame: 0,
        }
    }

    pub(crate) fn issue(&mut self, key: u8) {
        self.command = key;
        self.strobe_pending = true;
    }

    /// 【P121a】The harness pressed a key the **policy** never issued: the restart
    /// `'Y'` a death boundary types at the `$4044` key loop. Nothing in the model
    /// knew, so the latch kept predicting the bot's last command while the device
    /// had moved on to the byte it was actually shown.
    ///
    /// The device's own rule (`$C000`/`$C010` on the bus): a press writes `key | $80`,
    /// and reading `$C010` — or writing it — spends bit 7; nothing else changes the
    /// byte. So after a crossing the resting byte is the released `'Y'`, and that is
    /// the byte the next frame has to be played with, not the volley key.
    ///
    /// A policy that presses a key on **every** frame after a restart never notices:
    /// [`decide`] re-issues before the byte is read, so a stale resting value is
    /// overwritten one frame early and the domain is never fed it. That is what made
    /// this a latent gap in the harness rather than a failing test — the first policy
    /// that goes idle across its own restart ([`BotPolicy::Spray`]) walks straight
    /// into it, and this line is what it found.
    pub(crate) fn settle_after_harness_key(&mut self, ascii: u8) {
        self.command = ascii;
        self.strobe_pending = false;
    }

    pub(crate) fn input(&self) -> GunInput {
        let keyboard = if self.strobe_pending {
            0x80 | self.command
        } else {
            self.command
        };
        GunInput {
            keyboard,
            paddle_count: 0,
            paddle_buttons: [false, false],
        }
    }

    pub(crate) fn advance(&mut self) {
        self.strobe_pending = false;
        self.frame += 1;
    }
}

/// One frame of the policy: pull the trigger on cadence, steer the triangle
/// sweep on the frames in between, and keep both hands off any frame the
/// explode countdown owns.
///
/// `frame` is the **latch** frame counter, not the world frame: both readers
/// advance their own latch identically, so the sweep phase is part of the bot's
/// state and the two-reader equality the rides assert still covers it. The
/// countdown branch decrements the cooldown before returning, so the volley
/// resumes on the first frame the gun can be aimed again.
pub(crate) fn decide(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    let sight = VolleySight {
        gun_owned_by_countdown: view.exploding_gun_counter != 0,
    };
    let mut memory = VolleyMemory {
        frames_until_volley: history.fire_cooldown,
    };
    let key = next_volley_key(&mut memory, &sight, frame);
    history.fire_cooldown = memory.frames_until_volley;
    key
}

/// What the device model owes the device on a frame the policy does not press.
///
/// Three readings of one latch, no machine needed: a press answers `$C000` as the
/// key with bit 7 set (`$A0` = space, strobed), the next frame answers it bare, and
/// after the harness presses the restart `'Y'` the resting byte is `'Y'` — **not**
/// the volley key the bot last issued. That last one is what a policy that idles
/// across a restart gets fed, and it is the byte the board actually reads:
/// [`cross_the_boundary`] checks it against the device at every crossing.
#[test]
fn the_latch_rests_on_the_key_the_harness_pressed_last() {
    let mut latch = Latch::new(b'Y');
    latch.issue(SHELL_KEY);
    assert_eq!(
        latch.input().keyboard,
        SHELL_KEY | 0x80,
        "the issue frame must hand over the strobed key"
    );
    latch.advance();
    assert_eq!(
        latch.input().keyboard,
        SHELL_KEY,
        "an idle frame rests on the last key the policy issued"
    );
    // The crossing presses `'Y'` at the key loop; the policy never sees that press.
    latch.settle_after_harness_key(b'Y');
    assert_eq!(
        latch.input().keyboard,
        b'Y',
        "after a crossing the resting byte must follow the device, not the volley"
    );
    // And a policy key issued after the settle wins again, strobed as usual.
    latch.issue(SHELL_KEY);
    assert_eq!(latch.input().keyboard, SHELL_KEY | 0x80);
}

/// 【P121a】A **policy shape** a ride can be played with — the variant sweep's
/// rows promoted from a throwaway loop into the ride itself.
///
/// Before this seam `bot_ride_frame` called the one free [`decide`] directly, so
/// every long ride in the ledger — and every replay number underneath it — was
/// measured with a **single** policy. The other shapes could only be measured by
/// [`bot_ride_variant`], which steps the domain alone and carries none of the
/// ride's checks: no board, no page bytes, no text cells, no speaker reads.
///
/// The seam exists so the byte-level contract can be asked to hold for a world
/// the shipped steering never visits. The second shape below is deliberately the
/// **worse** player (tuning-ledger row 0: 1,318 frames against the shipped
/// 5,128) — a replay contract that only closes for the policy that happened to
/// produce it is not a contract about the world, it is a recording of one run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BotPolicy {
    /// The shipped shape: pull the trigger on [`FIRE_COOLDOWN`], steer the
    /// triangle sweep in between, and keep both hands off any frame the explode
    /// countdown owns.
    #[default]
    Cadenced,
    /// Tuning-ledger row 0 — the cadence only. No steering at all, and no
    /// hands-off rule for the explode countdown: the barrel stays wherever the
    /// game left it and the volley fires into one column forever.
    Spray,
}

impl BotPolicy {
    /// One frame of this shape, on the same clock as [`decide`]: `frame` is the
    /// **latch** frame counter, so a policy that steers keeps its phase inside
    /// the bot's own state and the two-reader equality still covers it.
    pub(crate) fn decide(self, view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
        match self {
            BotPolicy::Cadenced => decide(view, history, frame),
            BotPolicy::Spray => {
                let mut memory = VolleyMemory {
                    frames_until_volley: history.fire_cooldown,
                };
                let key = next_cadence_only_key(&mut memory);
                history.fire_cooldown = memory.frames_until_volley;
                key
            }
        }
    }
}

/// The board-free survival ride: the domain alone, policy in the loop, until
/// the restart latch or the cap. Returns `(death_frame_or_cap, kills, view
/// mismatches)` — mismatches are always zero here because both readers would
/// be the same reader; the board ride is what makes the two-reader claim bite.
struct BotRide {
    death_frame: u32,
    survived: bool,
    /// Paras whose record cleared while one of our shells was in the air. An
    /// **upper bound** on kills: a safe landing clears the same byte, so only
    /// the score leg separates a kill from a para that simply reached the
    /// ground — see `score_peak` for the honest side of that.
    paras_vanished: u32,
    shells_fired: u32,
    max_bomber_mode: u8,
    bombs_seen: bool,
    /// The high-water mark of `$42EB/$42EC` during the ride. The score is a
    /// **budget** in this game: `fire_shell_step` charges one point per shot
    /// (`$5E7B` `reduce_score(1,0)`, clamped at zero) while a body tail pays
    /// two, so a standing volley holds the pair at its clamp and a death-frame
    /// reading of 0 is arithmetic, not a missing kill.
    score_peak: u16,
}

fn bot_ride(frames: u32, cap_alive: u32) -> BotRide {
    let mut game = domain_opening(Bcd16::new(0x34, 0x12));
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut paras_vanished = 0u32;
    let mut shells_fired = 0u32;
    let mut max_bomber_mode = 0u8;
    let mut bombs_seen = false;
    let mut score_peak = 0u16;
    for frame in 0..frames {
        let view = BotView::from_snapshot(game.snapshot());
        max_bomber_mode = max_bomber_mode.max(game.snapshot().bomber_mode);
        bombs_seen |= game.snapshot().bombs.iter().any(|bomb| bomb.status != 0);
        score_peak = score_peak.max(game.snapshot().score.value());
        let live_paras = view.paras.len();
        let live_shells = view.shells.len();
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            latch.issue(key);
            game.press_key(key);
        }
        // ★【P182a】the script presses; the session answers for itself.
        latch.advance();
        game.tick(0, [false, false]);
        let after = BotView::from_snapshot(game.snapshot());
        // A strobe on a fire frame with the pool not full is one shot the bot
        // pulled; a para that vanished **while a shell of ours was in the air**
        // counts as a kill (upper bound — shared kills credit our shell).
        if key == Some(0x20) && view.exploding_gun_counter == 0 && live_shells < 8 {
            shells_fired += 1;
        }
        let vanished = live_paras.saturating_sub(after.paras.len());
        if after.shells.len() < live_shells + usize::from(key == Some(0x20)) {
            // a shell retired this frame (hit or expiry) — credit the vanished
            // paras to the shot only in that case
            paras_vanished += u32::try_from(vanished).unwrap_or(u32::MAX);
        }
        if game.snapshot().awaits_key {
            let end = game.snapshot();
            eprintln!(
                "death@{frame} score={} side={} walk_x={} ground15/16/21/22={:?} is_steerable={} shots_live={} paras={:?}",
                end.score.value(),
                end.sabotage_side,
                end.saboteur.walk_x_hi,
                [end.ground[15], end.ground[16], end.ground[21], end.ground[22]],
                end.is_steerable,
                end.shells.iter().filter(|s| s.is_active()).count(),
                end.paras.iter().filter(|p| p.is_active()).map(|p| (p.x, p.y)).collect::<Vec<_>>(),
            );
            return BotRide {
                death_frame: frame,
                survived: frame >= cap_alive,
                paras_vanished,
                shells_fired,
                max_bomber_mode,
                bombs_seen,
                score_peak,
            };
        }
    }
    BotRide {
        death_frame: frames,
        survived: frames >= cap_alive,
        paras_vanished,
        shells_fired,
        max_bomber_mode,
        bombs_seen,
        score_peak,
    }
}

/// The cadence witness for the shipped policy, and the reason the policy is
/// threat-blind: it answers the same keys whether the sky holds two paras or
/// none. That is a measured claim, not an oversight — the single-target
/// tracker this replaced died at 1,118 frames with score 0 (`the_policy_variant_sweep`
/// is the ledger), so if someone re-introduces target steering this witness has
/// to be re-measured, not just edited.
#[test]
fn the_trigger_owns_the_cadence_and_the_barrel_sweeps_on_the_latch_clock() {
    let busy = BotView {
        paras: vec![(12, 120), (30, 90)],
        shells: Vec::new(),
        desired_gun_angle: UP_ANGLE as u8,
        current_gun_angle: UP_ANGLE as u8,
        exploding_gun_counter: 0,
        sight: sabotage_domain::Sighting::new(UP_ANGLE as u8),
    };
    let mut quiet = busy.clone();
    quiet.paras.clear();
    quiet.sight = sabotage_domain::Sighting::default();
    let mut h_busy = BotHistory::default();
    let mut h_quiet = BotHistory::default();
    let mut keys = Vec::new();
    for frame in 0..SWEEP_QUARTER * 8 {
        let key = decide(&busy, &mut h_busy, frame);
        assert_eq!(
            key,
            decide(&quiet, &mut h_quiet, frame),
            "frame {frame}: the answer must not depend on which paras are alive"
        );
        keys.push(key);
    }
    assert_eq!(keys[0], Some(0x20), "the trigger owns the first frame");
    let fires = keys.iter().filter(|key| **key == Some(0x20)).count();
    assert_eq!(
        fires,
        keys.len() / 2,
        "the volley strobes every second frame, got {fires} of {}",
        keys.len()
    );
    // The frames in between are the triangle sweep: two quarters one way, two
    // the other, so the barrel spends equal time in each half of the fan.
    let lowers = keys.iter().filter(|key| **key == Some(KEY_LOWER)).count();
    let raises = keys.iter().filter(|key| **key == Some(KEY_RAISE)).count();
    assert_eq!(lowers, raises, "the sweep is symmetric over its period");
    assert_eq!(keys[1], Some(KEY_LOWER), "the sweep starts on the clock");
    let flip = usize::try_from(SWEEP_QUARTER * 2 + 1).unwrap();
    assert_eq!(
        keys[flip],
        Some(KEY_RAISE),
        "the sweep turns after two quarters (frame {flip})"
    );
}

/// The explode countdown owns the frame: no key at all, not even the trigger.
/// The cooldown is still consumed, so the volley resumes as soon as the gun is
/// steerable again rather than stalling behind the countdown.
#[test]
fn the_bot_keeps_its_hands_off_the_frame_the_explode_countdown_owns() {
    let exploding = BotView {
        paras: vec![(12, 120)],
        shells: Vec::new(),
        desired_gun_angle: UP_ANGLE as u8,
        current_gun_angle: UP_ANGLE as u8,
        exploding_gun_counter: 0x64,
        sight: sabotage_domain::Sighting::new(UP_ANGLE as u8),
    };
    let mut history = BotHistory::default();
    for frame in 0..4u32 {
        assert_eq!(
            decide(&exploding, &mut history, frame),
            None,
            "frame {frame}: the countdown owns the gun, so the bot issues nothing"
        );
    }
    // Standing volley: an empty sky still gets a shot. (The old tracker aimed
    // at nothing and held fire; the sweep does not know about nothing.)
    let quiet = BotView {
        paras: Vec::new(),
        shells: Vec::new(),
        desired_gun_angle: UP_ANGLE as u8,
        current_gun_angle: UP_ANGLE as u8,
        exploding_gun_counter: 0,
        sight: sabotage_domain::Sighting::default(),
    };
    let mut fresh = BotHistory::default();
    assert_eq!(decide(&quiet, &mut fresh, 4), Some(0x20));
}

#[test]
fn the_latch_strobes_once_per_issued_key() {
    let mut latch = Latch::new(0x59);
    latch.issue(0x44);
    assert_eq!(latch.input().keyboard, 0xC4, "the issue frame strobes");
    latch.advance();
    assert_eq!(
        latch.input().keyboard,
        0x44,
        "the next frame is the bare code"
    );
    latch.issue(0x20);
    assert_eq!(latch.input().keyboard, 0xA0, "re-issuing re-strobes");
}

/// The domain-only survival ride, and the reason the policy exists: the
/// open-loop script dies at frame 1,046 with score 0, so it never once reaches
/// the bomber phase — the `$4113` wave flip writes `bomber_mode = $64`, and a
/// ride that dies before it cannot witness a bomb being dropped at all.
///
/// Measured on this seed: death at **5,128** frames (the same number the ledger's
/// `decide()` row produces, so the ride and the ledger agree), 975 shells pulled,
/// 39 para records cleared while one of ours was in the air, and a score
/// high-water mark of **19** — the volley's own shot cost keeps the pair near its
/// clamp. `bomber_mode` reaches `$64` and a bomb is live: this is the first ride
/// in the crate that gets to see the bomber phase at all.
///
/// 【P93a】this pin moved **down** 5,302 → 5,128, and it moved because the model
/// got closer to the board, not further: `$5552` now reads the flier sub-image at
/// the moment the test asks, so a fragment kills a flier the domain used to fly
/// through — and every kill reorders the RNG stream that the spawn schedule and
/// the para drops are drawn from. So the ride length is a **consequence** of the
/// kill rule, not a measure of it: the direction here says nothing, and the axis
/// that does is the board ride
/// ([`the_board_ride_holds_to_the_first_page_only_break`]), which the same fix
/// moved **up** 2,130 → 3,112. Re-pin this number whenever a rule changes the
/// kill schedule; do not steer the rule to keep the number.
///
/// What this does **not** witness: that the same ride holds on the board. That
/// claim needs the machine reader, and it is the next batch (`BotView` equality
/// before every tick, `device_readings()` against this same latch).
#[test]
fn the_bot_rides_the_domain_into_the_bomber_phase() {
    // cap_alive = 4,609: one frame past the `$4113` flip this seed reaches.
    let ride = bot_ride(6_000, 4_609);
    eprintln!(
        "bot ride: death_or_cap={} score_peak={} vanished={} fired={} bomber_mode={:#04x} bombs={}",
        ride.death_frame,
        ride.score_peak,
        ride.paras_vanished,
        ride.shells_fired,
        ride.max_bomber_mode,
        ride.bombs_seen
    );
    assert!(
        ride.survived,
        "the scripted player dies at 1,046; the sweep died at {}",
        ride.death_frame
    );
    assert_eq!(
        ride.death_frame, 5_128,
        "regression pin: the ride and the ledger's decide() row must die on the same frame\
         (P93a moved it 5,302 → 5,128: the flier kill moved with the moment law)"
    );
    assert_eq!(
        ride.max_bomber_mode, 0x64,
        "the ride must cross the `$4113` wave flip, which writes bomber_mode = $64"
    );
    assert!(ride.bombs_seen, "past the flip the bomber must drop");
    assert!(
        ride.paras_vanished > 0 && ride.shells_fired > 0,
        "a survival ride that never cleared a para proves only patience: vanished={} fired={}",
        ride.paras_vanished,
        ride.shells_fired
    );
    // The score is reported, not asserted: `fire_shell_step` charges a point per
    // shot (`$5E7B`, clamped at zero) and the volley fires on every second
    // frame, so a spray ride sits at the clamp: 975 shots leave the score at
    // its floor no matter how many paras clear. That economy is measured, not
    // assumed — `the_vertical_stream_kills_a_para_parked_in_it` pins the +2/−1
    // arithmetic of one hit frame.
    eprintln!("score peak held during the ride: {}", ride.score_peak);
}

/// The tuning ledger: one row per policy shape, printed as (variant, death
/// frame). `#[ignore]`d because it is a measurement, not a gate — retune the
/// policy and re-run this to see the table move. Every row runs the same
/// domain seed, so the rows are comparable to each other and to the ride
/// witness below.
///
/// Rows re-measured after P93a on this seed (death frame, domain-only, cap
/// 6,000). P93a changed when a fragment kills a flier, and a kill burns RNG, so
/// two rows moved and the ordering did not — which is the honest shape of a
/// regression pin that sits on top of a stochastic schedule:
///
/// | row | shape | death | P92a |
/// |---|---|---|---|
/// | 0 | spray only, no steering | 1,318 | 1,318 |
/// | 1 | spray + fixed p=24 sweep | 4,509 | 4,509 |
/// | 2 | the shipped `decide()` | **5,128** | 5,302 |
/// | 3…8 | sweep quarter-period 16/20/24/28/32/40 | 2,775 / **5,128** / 4,509 / 4,021 / 3,151 / 3,348 | 4,774 / 5,302 / 4,509 / 4,021 / 3,151 / 3,348 |
/// | 9 | sweep the fan, **never pull the trigger** | 719 | 719 |
///
/// Row 9 is the control that makes the volley the load-bearing part: sweeping
/// the barrel with no shells dies at 719, *below* the scripted open-loop
/// player's 1,046 — steering alone buys nothing, the moving wall of shells does.
/// A single-target intercept tracker, the shape this file started with, died at
/// **1,118 with score 0**; its steering code was removed with this decision, so
/// that row is historical and no longer reproducible.
#[test]
#[ignore = "tuning sweep; run with --ignored --nocapture while retuning the policy"]
fn the_policy_variant_sweep() {
    for variant in 0..10u8 {
        let death = bot_ride_variant(6_000, variant);
        eprintln!("variant {variant}: death={death}");
    }
}

/// 【P258a】The closed-loop rows call the barrel *aimed* within half [`STEER_KEY_STEP`], so
/// this constant is a machine reading and not a tuning knob: one strobe of `$C4`/`$C6` walks
/// `$42E1` by exactly six, and the live turret can close that gap in one frame — without both
/// halves the fire gate of row 22 would mean something other than what it says.
#[test]
fn the_tolerance_is_half_a_steer_key_step() {
    let middle = (sabotage_domain::GUN_ANGLE_MIN + sabotage_domain::GUN_ANGLE_MAX) / 2;
    assert_eq!(
        sabotage_domain::adjust_gun_angle(middle, sabotage_domain::ANGLE_RAISE_KEY | 0x80),
        Some(middle + STEER_KEY_STEP),
        "one strobe of the raise key must move exactly STEER_KEY_STEP units"
    );
    assert_eq!(
        sabotage_domain::adjust_gun_angle(middle, sabotage_domain::ANGLE_LOWER_KEY | 0x80),
        Some(middle - STEER_KEY_STEP),
        "and the lower key must walk the same distance back"
    );
    let tolerance = STEER_KEY_STEP / 2;
    assert!(middle.abs_diff(middle + tolerance) <= tolerance);
    assert!(middle.abs_diff(middle + tolerance + 1) > tolerance);
    assert_eq!(
        sabotage_domain::gun_turn_step(middle, middle + tolerance),
        middle + tolerance,
        "the live angle must be able to sit on the ask, or the fire gate can never open"
    );
}

/// 【P256a】The variant policies as a function, so a census can ride the **same** policy
/// [`bot_ride_variant`] rides. Until now the switch lived inline in the ride and a second
/// reader had nothing to borrow — that is how a duplicated sweep law gets born: two copies
/// of `match (frame / p) % 4` that agree today and drift tomorrow. The behaviour is what the
/// ride already did; the only textual change is that [`decide`] takes the latch clock as a
/// parameter instead of reading it off the latch.
/// The open-loop fan triangle: two quarter-steps down, two up, full period `4 * p`.
/// Shared by the period family and by the 【P257a】 phase families so a second copy of
/// `match (frame / p) % 4` cannot drift away from the first.
fn sweep_key(frame: u32, p: u32) -> u8 {
    match (frame / p) % 4 {
        0 | 1 => KEY_LOWER,
        _ => KEY_RAISE,
    }
}

thread_local! {
    /// 【P284b】外科式单发平移旋钮：行 29 扣不了扳机的帧号。`u32::MAX` = 不挡
    /// （行 29 退化为行 22 语义）。P284b 探针在每次骑乘前后写它（同线程顺序、骑完复位
    /// MAX）；只有行 29 的 dispatch 臂读它。
    static SURGICAL_BLOCK_FRAME: std::cell::Cell<u32> = const { std::cell::Cell::new(u32::MAX) };
    /// 【P285b】持角旋钮：行 30 钉死的枪角。合法枪角 `4..=52`；`u8::MAX` = 不持
    /// （行 30 退化为行 22 语义）。P285b 探针在每次骑乘前后写它（同线程顺序、骑完复位
    /// MAX）；只有行 30 的 dispatch 臂读它。
    static HOLD_GUN_ANGLE: std::cell::Cell<u8> = const { std::cell::Cell::new(u8::MAX) };
}

/// 【P284b】设置／复位外科式单发挡轮（探针用；同线程，见 [`SURGICAL_BLOCK_FRAME`]）。
pub(crate) fn set_surgical_block_frame(frame: u32) {
    SURGICAL_BLOCK_FRAME.with(|cell| cell.set(frame));
}

/// 【P285b】设置／复位持角（探针用；同线程，见 [`HOLD_GUN_ANGLE`]）。
pub(crate) fn set_hold_gun_angle(angle: u8) {
    HOLD_GUN_ANGLE.with(|cell| cell.set(angle));
}

/// 【P281a】开火闸闭环一族（行 22..=31）共用的身体：同一目标序（[`sabotage_domain::shoot_bombs_first`]）、
/// 同一键盘转向、同一「节奏花完坐住角度」的静止支——六个参数是【P279a】排队①「发射计划搜索」、
/// 【P284a】／【P284b】发射帧对齐搜索、【P285b】持角律、【P285c】paddle 持角律加上的全部自由度：
///
/// * `volley_reset`——扳机打出后重新上弦的冷却。行 22 重上 [`FIRE_COOLDOWN`]；行 23..=25 重上
///   `FIRE_COOLDOWN + 1/2/3`，那是【P257a】的节奏族（行 12..=14）第一次与开火闸组合——开火本身烧
///   RNG（【P278a】的 [`fire_shell_step`] 三笔 `MuzzleMix`），节奏一动，弹壳日程与它之后的世界一起动。
/// * `aim_tolerance`——炮口必须坐在 ask 多近（枪角单位）才许扣扳机。行 22 用 [`STEER_KEY_STEP`] / 2；
///   行 26 收紧到 1，行 27 放宽到一整把键距。
/// * `volley_parity`——【P284a】齐射相位闸：`Some(δ)` 时只允许 `frame % FIRE_COOLDOWN == δ` 的帧扣
///   扳机——冷却与节奏一位不动，发射帧整体平移到另一相位；被挡住的「已坐在 ask 上」帧维持持角
///   （`None`），下一相位帧再放。行 28 用 `Some(1)`；其余行用 `None`（原语义，一位不动）。
///   P257a 的相位族（行 10..=11）只在开环行跑过——带闸律第一次有相位行。
/// * `block_frame`——【P284b】外科式单发挡轮：`Some(f0)` 时只有帧 `f0` 扣不了扳机——冷却与
///   节奏一位不动，那一发至少推迟一帧，其余帧的行为与行 22 完全相同。行 29 的 `f0` 由
///   [`SURGICAL_BLOCK_FRAME`] 给出（探针骑前设置）；行 22..=28 用 `None`。
///   【P283c】的 122 发／5,632 帧 ≈ 46 帧一发——开火受瞄准闸约束，冷却闸很少绑定，理论上
///   平移应停在这一发上；停不停得住由探针的两本账回答。
/// * `fixed_ask`——【P285b】持角律：`Some(A)` 时 ask 钉死在 `A`、不再看炸弹——枪管转向
///   `A`、坐上后按节奏开火。键只动 desired（±6 格、夹 4..=52），current 每帧向 desired
///   收敛 ≤4（[`sabotage_domain::gun_turn_step`]）——★键格约束（【P285b】实测）：desired 的
///   ±6 格点锚在骑乘起始角（seed $0015 实测起始角 4：格点 {4,10,16,22,28,34,40,46,52}），
///   【P285a】普查的座角 24/25/26 都不在格点上；半键距容差 3 下 ask 24 settled 到 22、
///   ask 25/26 settled 到 28——键驱动持角律被键距挡在座角之外。行 22..=29 用 `None`
///   （原语义，一位不动）。
/// * `steer`——【P285c】paddle 持角开关：行 22..=30 用 `true`（键转向一位不动）；行 31 用
///   `false`——律只开火不转向，键 0xC4/0xC6 的 ±6 格点永不踩 desired；持角由 paddle 模拟通道
///   直驱（[`sabotage_domain::machine_shape::turret_input_step`] paddle 段：固定 port 的 reading
///   就是座角，首帧 real move 绝对写入 desired、之后 diff=0 静默持住）——键格约束的解。
///
/// ★与 [`sweep_key`] 同一条共用纪律：转向逻辑只有一份，搜索行不可能与【P258a】/【P259a】钉住的行 22
/// 语义漂移——行 22 的参数恰是那些读数当时的参数，而 [`p259a_the_board_holds_for_the_player_that_aims_at_bombs`]
/// 与闭环送墨表每次闸门都重跑这份身体。
#[allow(clippy::too_many_arguments)]
fn fire_gated_aim_key(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
    volley_reset: u32,
    aim_tolerance: u8,
    volley_parity: Option<u32>,
    block_frame: Option<u32>,
    fixed_ask: Option<u8>,
    steer: bool,
) -> Option<u8> {
    let asked = fixed_ask.or_else(|| view.sight.aim_with(sabotage_domain::shoot_bombs_first));
    history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
    let ready = history.fire_cooldown == 0;
    let aimed = asked.is_some_and(|angle| angle.abs_diff(view.current_gun_angle) <= aim_tolerance);
    let blocked = block_frame.is_some_and(|f| frame == f);
    if ready
        && aimed
        && !blocked
        && volley_parity.is_none_or(|parity| frame % FIRE_COOLDOWN == parity)
    {
        history.fire_cooldown = volley_reset;
        Some(0x20)
    } else {
        match asked {
            Some(angle) if !aimed && steer => Some(if angle > view.current_gun_angle {
                KEY_RAISE
            } else {
                KEY_LOWER
            }),
            // Sitting on the ask with the cadence already spent: hold the angle. A frame
            // with no issue does nothing to the gun — `turret_input_step` answers only
            // the strobed byte, and the resting one is bare.
            Some(_) => None,
            None => {
                if ready && !blocked {
                    history.fire_cooldown = volley_reset;
                    Some(0x20)
                } else {
                    Some(sweep_key(frame, 20))
                }
            }
        }
    }
}

pub(crate) fn variant_key(
    variant: u8,
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
    latch_frame: u32,
) -> Option<u8> {
    match variant {
        0 => {
            // pure spray: fire cadence only, no steering
            if history.fire_cooldown == 0 {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
                None
            }
        }
        1 => {
            // spray + slow periodic sweep of the whole fan (fixed period, not
            // the shipped constant) — the shape the policy grew out of
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            if history.fire_cooldown == 0 {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                Some(match (frame / 24) % 4 {
                    0 => KEY_LOWER,
                    1 => KEY_LOWER,
                    2 => KEY_RAISE,
                    _ => KEY_RAISE,
                })
            }
        }
        2 => {
            // the shipped policy, so this ledger and the ride witness agree
            decide(view, history, latch_frame)
        }
        3..=8 => {
            // sweep pattern family: quarter-period p, fire on cadence, steer
            // the rest; the row picks p = 16/20/24/28/32/40
            let p = [16, 20, 24, 28, 32, 40][usize::from(variant - 3)];
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            if history.fire_cooldown == 0 {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                Some(sweep_key(frame, p))
            }
        }
        10..=11 => {
            // 【P257a】 ★volley-phase family: variant 4's p = 20 fan, but the whole train of
            // volleys sits on the other frames. The cadence measured on the ride is
            // `FIRE_COOLDOWN` frames (shot at 0, 2, 4 ... — the decrement and the zero test
            // share a frame), so the phase gate uses that modulus: δ = 0 is then a **no-op**
            // and row 10 must read exactly like row 4 (the control for this family), while
            // δ = 1 keeps the same rate on the opposite parity.
            let delta = u32::from(variant - 10);
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            if history.fire_cooldown == 0 && frame % FIRE_COOLDOWN == delta {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                Some(sweep_key(frame, 20))
            }
        }
        12..=14 => {
            // 【P257a】 ★volley-rate family: the same fan, but this player pulls the trigger
            // every `FIRE_COOLDOWN + extra` frames (extra = 1/2/3 ⇒ every 3/4/5 frames).
            // Firing *less* often is always legal — the shipped constant is a floor, not a
            // mandate — so this is an axis of the incentive, not a mutation of the machine.
            let extra = u32::from(variant - 12) + 1;
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            if history.fire_cooldown == 0 {
                history.fire_cooldown = FIRE_COOLDOWN + extra;
                Some(0x20)
            } else {
                Some(sweep_key(frame, 20))
            }
        }
        15..=17 => {
            // 【P257a】 ★sweep-phase family: variant 4's cadence, but the fan triangle starts
            // σ frames late (σ = 5/10/15 = a quarter / half / three quarters of the 20-frame
            // quarter-period). Which angle is under the sky when a bomb falls changes; the
            // rate of fire does not. ★The +1 is load-bearing: without it row 15 is σ = 0, i.e.
            // a copy of variant 4 — the side-by-side probe caught that (0 key differences over
            // the whole ride), so this family is indexed from one, not from zero.
            let sigma = (u32::from(variant - 15) + 1) * 5;
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            if history.fire_cooldown == 0 {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                Some(sweep_key(frame + sigma, 20))
            }
        }
        20..=21 => {
            // 【P258a】★the closed-loop family: for the first time in this file the barrel answers
            // **what is falling** instead of a clock. The three sub-axes of 【P257a】 (volley phase
            // / volley rate / sweep phase) all hang off the same open-loop `p = 20` fan and all
            // left the ink at 1; the axis none of them moved is **where the gun points**.
            // Three rows, each one variable from its neighbour, and every law is the domain's own
            // production code (`player_policy`), never harness arithmetic:
            // * **20** = [`sabotage_domain::lead_nearest_threat`] — 【P153a】's crosshair, and
            //   deliberately **bomb-blind**: [`sabotage_domain::nearest_threat`] scans paras then
            //   aircraft and never looks at a bomb. Control row — if closed-loop steering alone
            //   buys the bomb frames, the target order is not what was missing.
            // * **21** = [`sabotage_domain::shoot_bombs_first`] — 【P154a】's target order: the
            //   **lowest reachable bomb** first, and with no bomb reachable it *is* row 20. So 20
            //   vs 21 is one variable, the target list.
            // * **22** = row 21 with a **fire gate**: the trigger is pulled only on a frame the
            //   barrel already sits on the ask, so the volley spends itself on shots that were
            //   actually pointed at something. 21 vs 22 is one variable, the fire gate.
            //
            // ★Why this is a new axis and not a re-run of the paddle hands: a paddle writes
            // `$42E1` absolutely, while these rows can only walk it in sixes
            // ([`STEER_KEY_STEP`]) — which is a keyboard player, and it is what the ledger's
            // surviving 5,128-frame life already uses. The cadence is copied from variant 4
            // verbatim, and with nothing to aim at the law answers `None` and the row **is**
            // variant 4, so any difference from row 4 is the aiming and nothing else.
            //
            // ★【P281a】行 22 的身体搬进了 [`fire_gated_aim_key`]，好让搜索行 23..=27 共用同一份转向
            // 逻辑；行 20/21 保留内联身体（行 21 没有开火闸，`variant < 22` 一支对它恒真）。
            let asked = view.sight.aim_with(if variant == 20 {
                sabotage_domain::lead_nearest_threat
            } else {
                sabotage_domain::shoot_bombs_first
            });
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            let ready = history.fire_cooldown == 0;
            let aimed = asked
                .is_some_and(|angle| angle.abs_diff(view.current_gun_angle) <= STEER_KEY_STEP / 2);
            if ready && (variant < 22 || aimed) {
                history.fire_cooldown = FIRE_COOLDOWN;
                Some(0x20)
            } else {
                match asked {
                    Some(angle) if !aimed => Some(if angle > view.current_gun_angle {
                        KEY_RAISE
                    } else {
                        KEY_LOWER
                    }),
                    // Sitting on the ask with the cadence already spent: hold the angle. A frame
                    // with no issue does nothing to the gun — `turret_input_step` answers only
                    // the strobed byte, and the resting one is bare.
                    Some(_) => None,
                    None => {
                        if ready {
                            history.fire_cooldown = FIRE_COOLDOWN;
                            Some(0x20)
                        } else {
                            Some(sweep_key(frame, 20))
                        }
                    }
                }
            }
        }
        22..=31 => {
            // 【P281a】★发射计划搜索一族（【P279a】排队①「发射帧／瞄准参数化」）：行 22 是基准，
            // 行 23..=25 只动**发射节奏**（【P257a】的节奏族 × 开火闸，此前没组合过），行 26/27 只动
            // **开火闸容差**（半个键距 → 1 ／一整把键距）。每行与邻居只差一个参数——世界钉不住
            // （开火烧 RNG），所以每行都是一条新命，只能骑出来量（候选检测器当 oracle，见
            // `p281a_the_launch_plan_search_over_rates_gates_and_new_words`）。
            // 行 28（【P284a】）只动**齐射相位**：行 22 的参数＋`frame % FIRE_COOLDOWN == 1` 闸——
            // (a''')「发射帧对齐搜索」的第一片（P283e/P283g 的差帧尺：2 帧／8 帧缺口动不动）。
            // 行 29（【P284b】）只动**单发帧**：行 22 的参数＋[`SURGICAL_BLOCK_FRAME`] 指到的那一帧
            // 扣不了扳机——(a''') 的续篇：单发尺度的平移保不保世界结构、缺口动不动。
            // 行 30（【P285b】）只动**ask 本身**：行 22 的参数＋ask 钉死在 [`HOLD_GUN_ANGLE`]——
            // 枪管不再追炸弹。★键格约束（【P285b】实测）：键只走 ±6 格点（锚在起始角 4），
            // 座角 24/25/26 都不在格点上——ask 24 settled 到 22、ask 25/26 settled 到 28；
            // 这条命问：settled 在格点上的枪管放出的壳，会不会在合并帧坐到合并格上。
            let (volley_reset, aim_tolerance, volley_parity, block_frame, fixed_ask, steer) =
                match variant {
                    23 => (
                        FIRE_COOLDOWN + 1,
                        STEER_KEY_STEP / 2,
                        None,
                        None,
                        None,
                        true,
                    ),
                    24 => (
                        FIRE_COOLDOWN + 2,
                        STEER_KEY_STEP / 2,
                        None,
                        None,
                        None,
                        true,
                    ),
                    25 => (
                        FIRE_COOLDOWN + 3,
                        STEER_KEY_STEP / 2,
                        None,
                        None,
                        None,
                        true,
                    ),
                    26 => (FIRE_COOLDOWN, 1, None, None, None, true),
                    27 => (FIRE_COOLDOWN, STEER_KEY_STEP, None, None, None, true),
                    // 行 28：行 22 的参数＋相位闸 δ=1——节奏不变，发射帧平移到另一相位。
                    28 => (FIRE_COOLDOWN, STEER_KEY_STEP / 2, Some(1), None, None, true),
                    // 行 29：行 22 的参数＋单发挡轮——f0 由探针给出（u32::MAX = 不挡）。
                    29 => (
                        FIRE_COOLDOWN,
                        STEER_KEY_STEP / 2,
                        None,
                        Some(SURGICAL_BLOCK_FRAME.with(|cell| cell.get())),
                        None,
                        true,
                    ),
                    // 行 30：行 22 的参数＋持角——ask 钉死在 HOLD_GUN_ANGLE（u8::MAX = 不持，退化行 22）。
                    30 => {
                        let hold = HOLD_GUN_ANGLE.with(|cell| cell.get());
                        (
                            FIRE_COOLDOWN,
                            STEER_KEY_STEP / 2,
                            None,
                            None,
                            if hold == u8::MAX { None } else { Some(hold) },
                            true,
                        )
                    }
                    // 行 31：行 30 的持角＋**paddle 直驱转向**——ask 同样钉在 HOLD_GUN_ANGLE，但
                    // steer=false：键 0xC4/0xC6 永不踩 desired，持角由 paddle 模拟通道绝对写入
                    // （【P285c】键格约束的解）。u8::MAX = 不持，退化为行 22（只开火不转向）。
                    31 => {
                        let hold = HOLD_GUN_ANGLE.with(|cell| cell.get());
                        (
                            FIRE_COOLDOWN,
                            STEER_KEY_STEP / 2,
                            None,
                            None,
                            if hold == u8::MAX { None } else { Some(hold) },
                            false,
                        )
                    }
                    // 行 22：【P258a】/【P259a】钉住的那组参数，一位不动。
                    _ => (FIRE_COOLDOWN, STEER_KEY_STEP / 2, None, None, None, true),
                };
            fire_gated_aim_key(
                view,
                history,
                frame,
                volley_reset,
                aim_tolerance,
                volley_parity,
                block_frame,
                fixed_ask,
                steer,
            )
        }
        _ => {
            // control: sweep the barrel forever without ever pulling the
            // trigger. If this survives, the steering alone is doing the
            // work and the volley is decoration; it does not.
            history.fire_cooldown = history.fire_cooldown.saturating_sub(1);
            Some(sweep_key(frame, SWEEP_QUARTER))
        }
    }
}

/// 【P259a】★机器跟得上这条新弹道吗——**逐帧对账的最长命从 5,128 帧推到 5,491 帧**。
///
/// 【P258a】那张送墨表的第 21 行是纯域内读数（5,491 帧／送墨 5）；这一条把**同一条律**（同一个
/// [`variant_key`] 行，经 [`RideState::law`] 进门，不复述第二份指向逻辑）挂上 [`bot_ride_frame`]
/// 的全套逐帧契约：两个读数器在律动手之前逐字段等（★含【P258a】新加的 `Sighting` 投影）、设备口
/// 交出的字节必须等于闩的预测、页面 8,192 字节逐字节等、每个导出字段等、文本轴 960 格等、净页面
/// 变化与 `spkr` 逐帧结账。死亡帧必须与纯域内那条**同帧**——那是「域与机器对同一条律给出同一条
/// 命」这句话第一次在一个**新的玩家形状**上成立（旗舰那条 `the_board_ride_holds_through_the_whole_game`
/// 量的是出厂扫瞄律的 5,128）。
#[test]
fn p259a_the_board_holds_for_the_player_that_aims_at_bombs() {
    const SEED: u16 = 0;
    /// 纯域内那条命的死亡帧（【P258a】`p258a_the_aimed_player_outlives_every_open_loop_row` 的邻居读数）
    const DEATH: u32 = 5_491;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    state.law = Some(aim_at_the_lowest_bomb);
    let (death, _) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        DEATH,
        12_000,
        &mut NoTap,
    );
    assert_eq!(
        death, DEATH,
        "★机器必须在纯域内那条命同一帧离开 MAIN；提前＝两边对这条律给出不同的命，推后＝域内那条命算错"
    );
    assert_eq!(
        state.policy,
        BotPolicy::Cadenced,
        "本批没动枚举行：进门的是 law，不是新枚举行（`Spray`/`Cadenced` 的所有钉值必须原样成立）"
    );
    println!(
        "p259a 行 21 机器对账：death {death}｜摸过的页面字节 {}｜spkr 边界 {}／读 {}｜净变化字节 {}",
        state.touched, state.spkr_boundaries, state.spkr_reads, state.net_changed_bytes
    );
}

/// 【P259a】探针：行 22（多一道开火闸，纯域内 **10,210** 帧）挂上同一套逐帧契约能对齐到哪一帧。
///
/// ★先当探针不当证人，因为成本还没量：这条命比旗舰骑乘长一倍。★两种读数都是答案——逐帧干净到
/// 10,210 ⇒ 门槛④的最长对账命翻倍；中途分歧 ⇒ 模型在一台从未走过的轨迹上露出缺口（那正是这条
/// 骑乘存在的理由：【P121a】「只对恰好产生它的那条策略闭合的回放契约不是关于世界的契约」）。
#[test]
#[ignore = "P259a 探针：行 22（10,210 帧）的机器逐帧对账，成本高于一条 CI 证人"]
fn p259a_probe_how_far_the_board_follows_the_gated_aim() {
    const SEED: u16 = 0;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let (death, _) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        10_000,
        14_000,
        &mut NoTap,
    );
    println!(
        "p259a 行 22 机器对账：death {death}｜摸过的页面字节 {}｜spkr 边界 {}／读 {}｜净变化字节 {}",
        state.touched, state.spkr_boundaries, state.spkr_reads, state.net_changed_bytes
    );
}

/// 【P259a】一条玩家律的形状——与 [`BotPolicy::decide`] 同签名，好让 [`RideState::law`]
/// 能在同一格上替换掉枚举行。★第三参数是 **latch** 帧号（同 [`decide`] 的口径）：扫瞄
/// 回退那一支的相位属于 bot 自己的状态，两个读数器才会各带各的、仍然逐帧相等。
pub(crate) type BotLaw = fn(&BotView, &mut BotHistory, u32) -> Option<u8>;

/// 【P259a】送墨表第 **21** 行（`shoot_bombs_first`：先打最低那枚可达炸弹）当作一条律。
/// ★直接调 [`variant_key`]，不在这里复述一遍指向逻辑——复述就是【P256a】抽 `variant_key`
/// 时要避免的那「第二份扫瞄律」。
pub(crate) fn aim_at_the_lowest_bomb(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(21, view, history, frame, frame)
}

/// 【P259a】送墨表第 **22** 行：同一目标、同一扫瞄回退，只多一道开火闸（已坐在 ask 上才扣扳机）。
/// ★这两行是「同一条命的两种玩家」——纯域内读数分别是 5,491 帧与 **10,210** 帧（【P258a】），
/// 而这里要问的是机器跟不跟得上。
pub(crate) fn aim_at_the_lowest_bomb_and_fire_only_when_aimed(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(22, view, history, frame, frame)
}

/// 【P284a】送墨表第 **28** 行：与行 22 同一目标、同一扫瞄回退、同一开火闸与容差，只多一道
/// **齐射相位闸**——`frame % FIRE_COOLDOWN == 1` 的帧才扣扳机。节奏不变（冷却仍是
/// [`FIRE_COOLDOWN`]），发射帧整体平移到另一相位；被挡住的「已坐在 ask 上」帧维持持角。
/// ★这是 (a''')「发射帧对齐搜索」的第一片：P283e/P283g 把破片×合并帧缺口钉成 2／8 帧，
/// 这一行问缺口动不动。若行 22 的自然齐射相位本来就是奇数，本行整条是行 22 的副本
/// （P257a 行 15 σ=0 的教训）——探针以测量面逐字节相同来钉这件事。
pub(crate) fn aim_at_the_lowest_bomb_and_fire_only_when_aimed_odd_parity(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(28, view, history, frame, frame)
}

/// 【P284b】送墨表第 **29** 行：与行 22 同一目标、同一扫瞄回退、同一开火闸与容差，只多一道
/// **外科式单发挡轮**——[`SURGICAL_BLOCK_FRAME`] 指到的那一帧扣不了扳机（探针骑前设置）。
/// 冷却与节奏一位不动：那一发至少推迟一帧，其余发次的日程动不动由瞄准闸与槽 0 占用决定
/// （【P283c】的 122 发／5,632 帧 ≈ 46 帧一发——冷却闸很少绑定，理论上平移停在这一发上）。
/// ★这是 (a''')「发射帧对齐搜索」的续篇：【P284a】判了整命相位平移破坏性（相位闸把合并事件
/// 本身挪走、2／8 帧缺口失去参照物）；这一行问单发尺度的平移保不保世界结构、缺口动不动。
pub(crate) fn aim_at_the_lowest_bomb_and_fire_only_when_aimed_with_surgical_block(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(29, view, history, frame, frame)
}

/// 【P285b】送墨表第 **30** 行：与行 22 同一开火闸与容差、同一扫瞄回退，只把 ask 钉死在
/// [`HOLD_GUN_ANGLE`]——枪管不再追炸弹。键只动 desired（±6 格、夹 4..=52），current 每帧向
/// desired 收敛 ≤4（[`sabotage_domain::gun_turn_step`]）——★键格约束（【P285b】实测）：
/// desired 的 ±6 格点锚在骑乘起始角（seed $0015 实测 4），【P285a】普查的座角 24/25/26 都
/// 不在格点上，半键距容差 3 下 ask 24 settled 到 22、ask 25/26 settled 到 28——键驱动持角律
/// 被键距挡在座角之外。★这是排队①角度维的续篇：【P285a】给了持管几何图（W2 座角
/// [24,25,26]、座帧 f2），这一行把 ask 钉在座角上骑一条命——settled 在格点上的枪管放出的
/// 壳，会不会在合并帧坐到合并格上（时机维的答案）；键格约束本身即本批的结论。
pub(crate) fn hold_gun_angle_and_fire(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(30, view, history, frame, frame)
}

/// 【P285c】送墨表第 **31** 行：与行 30 同一持角 ask（[`HOLD_GUN_ANGLE`]），但**转向不走键**——
/// `steer=false`：律只开火不转向，键 0xC4/0xC6 的 ±6 格点永不踩 desired（否则持角会被键踩回
/// 格点、退回【P285b】的键格约束）。持角由 paddle 模拟通道直驱：探针把两个 port 都挂在
/// `port_for_angle(hold)`（【P162b】同款反推链）、[`Knobs::Parked`] 同挂——
/// [`sabotage_domain::machine_shape::turret_input_step`] 的 paddle 段把固定 port 的 reading（座角）
/// 绝对写入 desired：首帧 real move、之后 diff=0 静默持住。★这是【P285b】键格约束的解：
/// paddle 是模拟通道，desired 直接就是座角 24/25/26。
pub(crate) fn hold_gun_angle_and_fire_via_paddle(
    view: &BotView,
    history: &mut BotHistory,
    frame: u32,
) -> Option<u8> {
    variant_key(31, view, history, frame, frame)
}

pub(crate) fn bot_ride_variant(frames: u32, variant: u8) -> u32 {
    let mut game = domain_opening(Bcd16::new(0x34, 0x12));
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    for frame in 0..frames {
        let view = BotView::from_snapshot(game.snapshot());
        let key = variant_key(variant, &view, &mut history, frame, latch.frame);
        if let Some(key) = key {
            latch.issue(key);
            game.press_key(key);
        }
        // ★【P182a】the script presses; the session answers for itself.
        latch.advance();
        game.tick(0, [false, false]);
        if game.snapshot().awaits_key {
            return frame;
        }
    }
    frames
}

/// Where a page byte sits on the board — `(row, byte column)` read back through
/// this crate's own pinned row table. Only the page-break report calls it, so the
/// scan over all 192 rows is fine; what it buys is the **shape** of a divergence
/// (one sprite? one column? a bank boundary?) instead of raw addresses.
fn page_cell(addr: usize) -> (u16, u16) {
    let offset = u16::try_from(addr - 0x2000).unwrap_or(u16::MAX);
    for (row, hi) in sabotage_domain::HIRES_ROW_HI.iter().enumerate() {
        let line = (u16::from(*hi) << 8) | u16::from(sabotage_domain::HIRES_ROW_LO[row]);
        let base = line - sabotage_domain::HIRES_PAGE_BASE;
        if offset >= base && offset < base + 40 {
            return (u16::try_from(row).unwrap_or(u16::MAX), offset - base);
        }
    }
    (u16::MAX, u16::MAX)
}

/// The report a page break keeps: where each differing byte sits on the board,
/// what the four most recent frame boundaries held at the first three of them on
/// **both** sides (so a missing erase reads differently from a missing draw), and
/// the entity readings that could own the stroke. Bounded on purpose — an 8 KiB
/// page dump once burned a whole terminal, and a report nobody can read is not
/// evidence.
fn page_break_report(
    domain_page: &[u8],
    diff: &[(usize, u8, u8)],
    recent: &std::collections::VecDeque<(Vec<u8>, Vec<u8>)>,
    snapshot: &DomainSnapshot,
) -> String {
    let cells: Vec<String> = diff
        .iter()
        .take(64)
        .map(|(addr, domain_byte, machine_byte)| {
            let (row, column) = page_cell(*addr);
            format!("r{row}c{column}:{domain_byte:02X}/{machine_byte:02X}")
        })
        .collect();
    let tails: Vec<String> = diff
        .iter()
        .take(3)
        .map(|(addr, _, _)| {
            let offset = addr - 0x2000;
            let domain: Vec<u8> = recent.iter().map(|(page, _)| page[offset]).collect();
            let machine: Vec<u8> = recent.iter().map(|(_, page)| page[offset]).collect();
            format!("${addr:04X} d{domain:02X?} m{machine:02X?}")
        })
        .collect();
    let (_, latest_machine) = recent
        .back()
        .expect("the caller pushes this frame before asking for a report");
    let windows: Vec<String> = diff
        .iter()
        .take(2)
        .map(|(addr, domain_byte, machine_byte)| {
            let offset = addr - 0x2000;
            let low = offset.saturating_sub(4);
            let high = (offset + 5).min(domain_page.len());
            format!(
                "${addr:04X} d{domain_byte:02X}/m{machine_byte:02X} wD{:02X?} wM{:02X?}",
                &domain_page[low..high],
                &latest_machine[low..high]
            )
        })
        .collect();
    let paras: Vec<(u8, u8, i8)> = snapshot
        .paras
        .iter()
        .filter(|para| para.is_active())
        .map(|para| (para.x, para.y, para.status as i8))
        .collect();
    let shells: Vec<(u8, u8, i8)> = snapshot
        .shells
        .iter()
        .filter(|shell| shell.is_active())
        .map(|shell| (shell.x.hi, shell.y.hi, shell.dy.hi as i8))
        .collect();
    let fliers: Vec<(u8, u8, u8)> = snapshot
        .fliers
        .iter()
        .filter(|flier| flier.is_active())
        .map(|flier| (flier.x_column, flier.y, flier.status))
        .collect();
    let bombs: Vec<(u16, u8, i8)> = snapshot
        .bombs
        .iter()
        .filter(|bomb| bomb.is_active())
        .map(|bomb| {
            (
                (u16::from(bomb.x_hi) << 8) | u16::from(bomb.x_lo),
                bomb.y,
                bomb.status as i8,
            )
        })
        .collect();
    let shards: Vec<(u8, u8, i8)> = snapshot
        .shrapnel
        .iter()
        .filter(|shard| shard.is_active())
        .map(|shard| (shard.x_column, shard.y, shard.status as i8))
        .collect();
    format!(
        "cells {cells:?}; windows {windows:?}; tails {tails:?}; score {:04X} sound {:?} \
         bomber {:02X} gun {}->{} paras {paras:?} shells {shells:?} fliers {fliers:?} \
         bombs {bombs:?} shards {shards:?}",
        u16::from_be_bytes([snapshot.score.hi, snapshot.score.lo]),
        snapshot.sound_pair,
        snapshot.bomber_mode,
        snapshot.current_gun_angle,
        snapshot.desired_gun_angle,
    )
}

/// The same policy on the board, from the same high score. Every frame the ride
/// survives is a frame on which four axes agree:
///
/// * **Two readers, one view.** `BotView` is built twice per frame — once from
///   `Game::snapshot()` (state the domain integrated itself) and once from
///   `SemanticMachine::domain_snapshot()` (the same fields decoded out of 6502 RAM
///   by the export path) — and the two are compared **before** [`decide`] runs.
///   The policy cannot lean on a field the sides disagree about: every name in `BotView` is
///   compared, and since 【P258a】 that includes the [`sabotage_domain::Sighting`] projection, so the five
///   numbers it started with plus the paras/fliers/bombs a closed-loop law reads all have to
///   agree before the law may answer.
/// * **The board hands over the byte the latch predicts.** `device_readings()` is
///   checked against `Latch::input` every frame, so the strobe model is measured
///   and not assumed: the issued byte sits on the port with bit 7 set, `$C010`
///   clears it on the read, and it stays bare until the next issue.
/// * **The page and every exported field agree**, frame after frame, plus the
///   960-cell text axis ([`TextAxis`]).
///
/// The ride now runs to the **end of the game**: frame [`GAME_OVER_FRAME`], where
/// the board leaves MAIN through the game-over path. Until that frame no axis
/// diverges even once — no page byte, no exported field, no text cell. P93b got
/// here by closing the ride's last residue: at frame 3112 a flier retires off the
/// right edge at `x_column = 255` and the kill burst spawns its fragments at the
/// flier's own column, so the `$5420` merge ran on a column byte of 255. The
/// machine's merge steps that byte (`iny`) and recomputes `line + column` from
/// the **wrapped** value, landing the right byte at column 0 of the leg's own
/// line; the domain had been adding 16-bit and stepping into other rows — the
/// 17 column-0 bytes of the old break. [`Screen::shrapnel_pass`] now follows the
/// byte law (witnessed at routine level by
/// `a_leg_at_column_255_wraps_into_its_own_line`), and with it the break frame
/// closed to zero bytes and the ride kept going all the way to game over, at the
/// same frame the domain-only ride
/// ([`the_bot_rides_the_domain_into_the_bomber_phase`]) has always pinned for the
/// same policy's death.
///
/// Two claims sit at the end of the loop, both measured: the last clean boundary
/// (frame [`GAME_OVER_FRAME`] − 1) is recorded in [`LAST_BOUNDARY_*`] pins, and
/// the board's exit lands on the pinned game-over path [`GAME_OVER_PC`] — a frame
/// the ride deliberately does **not** compare, because past game over the board
/// repaints the attract screen and the domain stops integrating.
#[test]
fn the_board_ride_holds_through_the_whole_game() {
    const SAVED_HIGH: u32 = 3_412;
    /// The frame the board leaves MAIN — game over, measured, not assumed: every
    /// frame strictly below it asserts both axes clean, and it is the same frame
    /// the domain-only ride's own pin reports for this policy's death (5,128).
    const GAME_OVER_FRAME: u32 = 5_128;
    /// Where the board lands on that frame: the game-over path out of MAIN.
    const GAME_OVER_PC: u16 = 0x4044;
    /// The last clean boundary, measured on the board: the score there, and a
    /// board that has run **quiet** — no shells, no fragments still flying when
    /// the last life ends. Those zeros are the shape of the ending, pinned so a
    /// future drift in who dies when shows up here instead of silently moving
    /// the game-over frame.
    /// 【P114a】The ride's **speaker shape**, measured on the board and pinned: of
    /// the 5,127 boundaries below game over, 4,979 strobed `$C030` at all, and the
    /// frame body's own budget came to 180,247 reads - 63,369 from the two `$6C5C`
    /// calls and 116,878 from the `$6360` rotor delay, which ran on 4,170 of them
    /// (about 28 strobes per live-helicopter frame, i.e. one or two fliers down).
    /// The rotor delay is the **louder** half of the whole game, which is the
    /// finding: until this batch the domain accounted for less than 36% of the
    /// speaker's activity while still drawing the page exactly.
    ///
    /// Per-frame equality (`bus.spkr` delta == `Game::frame_sound()` total) is the
    /// real witness and is asserted inside the loop; these numbers only catch the
    /// ride's shape moving - a life ending earlier, a helicopter living longer.
    const SPEAKER_CENSUS: (u64, u64, u64, u64, u64) = (4_979, 180_247, 63_369, 4_170, 116_878);
    /// 【P230a】The measured ceiling: `(height, frame, column)` of the tallest ground
    /// column this ride ever held, read off the board on every one of its frames.
    /// ★Measured 【P230a】: **4, on frame 0, in column 17** — the crown `init_game` paints,
    /// and as tall as the ground ever got across all 5,128 frames. The city never grew
    /// taller than the day it was built: each raise (the walker's reseat neighbour, the safe
    /// landing's `INC $43E5,X`) is paid for by the dig that lands on the same column, so on
    /// this game height only ever goes **down**. The 16-entry stop-row table kept **12
    /// entries of headroom** over the longest game the two sides have ever agreed on.
    const PIN_MAX_GROUND_AT: (u8, u32, usize) = (4, 0, 17);
    /// The crown `init_game` paints (P225a measured shoulder 3 / crown 4), used only so the
    /// pin above cannot degrade into a reading of a table nobody climbed.
    const PIN_GROUND_BASELINE_CROWN: u8 = 4;
    const LAST_BOUNDARY_SCORE: u16 = 20;
    const LAST_BOUNDARY_SHELLS: usize = 0;
    const LAST_BOUNDARY_SHARDS: usize = 0;
    let mut m = booted_machine(SAVED_HIGH);
    let attract = m.domain_snapshot();
    let mut text = TextAxis::new();
    let mut off_screen = OffScreenAxis::new();
    // `$D9` = 'Y' with the strobe bit: the key that opens the game.
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the steer key should open a game"
    );
    m.key_up();
    let mut game = domain_opening(attract.high_score);
    text.boundary(&game, &m, "the opening frame");
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut previous_page = page_of(&m);
    let mut recent: std::collections::VecDeque<(Vec<u8>, Vec<u8>)> =
        std::collections::VecDeque::new();
    let mut touched = 0usize;
    let mut game_over_pc = MAIN;
    // 【P114a】the speaker axis. `bus.spkr` counts every `$C030` read the board
    // performs, so a frame body that models all of them has to close the delta at
    // every boundary. The frame has three strobe sources - `$4138` call A, the
    // `$6360` rotor delay inside the `$628A` flier pass, `$4280` call B - and the
    // domain accounted for two of them before this batch. The counters below are a
    // census of who sounded; the shape pins sit after the loop.
    let mut spkr_boundaries = 0u64;
    let mut spkr_reads = 0u64;
    let mut rotor_boundaries = 0u64;
    let mut rotor_reads = 0u64;
    let mut player_reads = 0u64;
    // 【P230a】the **ground ceiling** axis. Both readers of the 16-entry stop-row table
    // `$4D4A` index it with a **ground height** — the para landing check at `$4B0A`
    // (`PARA_STOP_ROW[ground[column]]`) and the walker's `SimpleMove` at `$59F0`
    // (`PARA_STOP_ROW[dug]`) — and the domain holds that height to `0..=15` behind two
    // `assert`s. Until this batch the bound lived in a doc comment and nothing measured it,
    // so "a legal board can panic the domain" was neither true nor false, it was unasked.
    // The ride asks: the high-water mark of all 40 ground columns (`$43E5..$440C`) over the
    // longest game the board and the domain have ever agreed on, read off the **board** every
    // frame, with the domain's own table compared at the same instant — so the mark is one
    // object both sides ride, not two readings that merely agree at the end.
    let mut max_ground = 0u8;
    let mut max_ground_frame = 0u32;
    let mut max_ground_column = 0usize;
    for frame in 0..=GAME_OVER_FRAME {
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = decide(&domain_view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        let input = latch.input();
        assert_eq!(
            reading, input,
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        // ★【P182a】the line above pins the **model** to the **board**; the domain no longer
        // borrows either of them — it answers from its own latch, and that answer is what
        // gets compared, per frame rather than per boundary (【P178a】/【P179a】 compared at
        // boundaries). A frame the two latches answer differently has nowhere to hide.
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered {:#04x} where the board's $C000 \
             held {:#04x} — one side spent or set its strobe at a moment the other does not",
            ran.keyboard, reading.keyboard
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        let pc = m.run_frame(400_000);
        m.key_up();
        if frame == GAME_OVER_FRAME {
            game_over_pc = pc;
            break;
        }
        assert_eq!(
            pc,
            MAIN,
            "frame {frame}: the board left MAIN {} frames before the pinned game over",
            GAME_OVER_FRAME - frame
        );
        // The same boundary on a third axis: what the board's speaker counter moved
        // while `MAIN` ran, against what the frame body says it moved. The game-over
        // frame is excluded by the `break` above - past `MAIN` the board runs warm
        // init, which the domain does not fold into a frame body.
        let spkr_delta = m.bus.spkr - spkr_before;
        let sound = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis");
        let predicted = sound.spkr_reads();
        assert_eq!(
            spkr_delta,
            predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` \
             while the frame body predicted {predicted} \
             (call_a {:?} = {}, call_b {:?} = {}, rotor = {})",
            sound.call_a,
            sound.call_a.spkr_reads(),
            sound.call_b,
            sound.call_b.spkr_reads(),
            sound.rotor_strobes,
        );
        spkr_boundaries += u64::from(spkr_delta > 0);
        spkr_reads += spkr_delta;
        rotor_boundaries += u64::from(sound.rotor_strobes > 0);
        rotor_reads += u64::from(sound.rotor_strobes);
        player_reads += sound.call_a.spkr_reads() + sound.call_b.spkr_reads();
        let page = page_of(&m);
        touched += page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != previous_page[*index])
            .count();
        text.boundary(&game, &m, &format!("frame {frame}"));
        off_screen.boundary(&m, &format!("frame {frame}"));
        let domain_page = game.page().page();
        recent.push_back((domain_page.to_vec(), page.clone()));
        while recent.len() > 4 {
            recent.pop_front();
        }
        let diff: Vec<(usize, u8, u8)> = domain_page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != page[*index])
            .map(|(index, byte)| (0x2000 + index, *byte, page[index]))
            .collect();
        previous_page = page;
        // The ceiling is read from the board's RAM, not from the domain's model of it.
        let ram = m.ram();
        let ground_base = usize::from(crate::ram_map::GROUND_BASE);
        let board_ground = &ram[ground_base..ground_base + sabotage_domain::GROUND_COLUMNS];
        assert_eq!(
            board_ground,
            &game.snapshot().ground[..],
            "frame {frame}: the ground table the two $4D4A indexes read is not the same table"
        );
        for (column, height) in board_ground.iter().enumerate() {
            if *height > max_ground {
                max_ground = *height;
                max_ground_frame = frame;
                max_ground_column = column;
            }
        }
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "frame {frame}: the fields broke {} frames early: {diffs:?}",
            GAME_OVER_FRAME - frame
        );
        assert!(
            diff.is_empty(),
            "frame {frame}: the page broke {} frames early by {} bytes: {}",
            GAME_OVER_FRAME - frame,
            diff.len(),
            page_break_report(domain_page, &diff, &recent, game.snapshot()),
        );
        if frame == GAME_OVER_FRAME - 1 {
            let snap = m.domain_snapshot();
            assert_eq!(
                u16::from_be_bytes([snap.score.hi, snap.score.lo]),
                LAST_BOUNDARY_SCORE,
                "the score on the last clean boundary moved: {snap:?}"
            );
            assert_eq!(
                snap.shells.iter().filter(|shell| shell.is_active()).count(),
                LAST_BOUNDARY_SHELLS,
                "the shell count on the last clean boundary moved"
            );
            assert_eq!(
                snap.shrapnel
                    .iter()
                    .filter(|shard| shard.is_active())
                    .count(),
                LAST_BOUNDARY_SHARDS,
                "the fragment count on the last clean boundary moved"
            );
        }
    }
    assert_eq!(
        game_over_pc, GAME_OVER_PC,
        "the ride ended on {game_over_pc:#06x}, not the pinned game-over path"
    );
    // 【P230a】the ceiling verdict. Those two `assert`s in the domain are a claim about the
    // machine's table, so they are measured against the machine: across every frame of the
    // longest machine-verified game, no ground column came near the end of the 16 entries.
    // The pin carries **where** the mark was set, so a ride that grows the city taller names
    // the frame and column instead of drifting quietly.
    assert_eq!(
        (max_ground, max_ground_frame, max_ground_column),
        PIN_MAX_GROUND_AT,
        "the ride's ground ceiling moved: column {} reached height {} at frame {} (this batch          measured {} at frame {} column {}) — the city grew taller than measured, which is the          direction that eventually walks the $4D4A index off its table",
        max_ground_column,
        max_ground,
        max_ground_frame,
        PIN_MAX_GROUND_AT.0,
        PIN_MAX_GROUND_AT.1,
        PIN_MAX_GROUND_AT.2
    );
    assert!(
        max_ground < sabotage_domain::PARA_STOP_ROW.len() as u8,
        "the ride reached ground height {max_ground} at frame {max_ground_frame}: the two          $4D4A indexes cannot represent it, so the domain's assert is a live risk, not a formality"
    );
    // What this reading does **not** buy, stated where it was measured: the mark *equals*
    // the crown, so natural play on this game never built a column deeper than 4 — the
    // table's deep half (heights 5..=15, stop rows `$9B` down to `$7D`) went **unexercised**
    // here. So the assert below only proves the city was built at all: a ride whose tallest
    // column sat below the crown never ran `init_game`'s build, and its ceiling would be a
    // reading of zeroes. Seeding a deep column to witness the deep half is next batch's
    // item, and the honest hole is that the deep half of this table has no natural-play
    // witness at all — natural play may simply never produce it.
    assert!(
        max_ground >= PIN_GROUND_BASELINE_CROWN,
        "the tallest column this ride ever held was {max_ground}, below the crown `init_game`          paints ({PIN_GROUND_BASELINE_CROWN}) — the ride never exercised the deep half of the          stop-row table, so the ceiling reading above means nothing"
    );
    // Measured, not assumed: who sounded across the ride. `spkr_reads` equalling
    // the predicted total is already pinned per frame above, so these two only
    // fail when the ride's *shape* moves - a life ending earlier, a helicopter
    // living longer, the bomber phase arriving on another frame.
    assert!(
        rotor_boundaries > 0,
        "a ride whose rotor delay never ran leaves the third `$C030` reader unwitnessed"
    );
    assert_eq!(
        spkr_reads,
        player_reads + rotor_reads,
        "the two `$6C5C` calls plus the rotor delay stopped being the whole `$C030` budget"
    );
    assert_eq!(
        (
            spkr_boundaries,
            spkr_reads,
            player_reads,
            rotor_boundaries,
            rotor_reads
        ),
        SPEAKER_CENSUS,
        "the ride's speaker shape moved: boundaries/reads/player/rotor boundaries/rotor reads \
         read ({spkr_boundaries}, {spkr_reads}, {player_reads}, {rotor_boundaries}, \
         {rotor_reads}), pinned {SPEAKER_CENSUS:?}"
    );
    eprintln!(
        "speaker census: boundaries={spkr_boundaries} reads={spkr_reads} player={player_reads} \
         rotor_boundaries={rotor_boundaries} rotor_reads={rotor_reads}"
    );
    eprintln!(
        "board ride: {} boundaries clean through game over, page_bytes_touched={touched}",
        GAME_OVER_FRAME
    );
    assert!(
        touched > 30_000,
        "a ride that never moved the page proves nothing: {touched}"
    );
}

/// Three witnesses about what a shell's hit oracle **is**, and what the fan
/// actually buys. They began as print-only probes; each is now asserted,
/// because a probe that cannot fail proves nothing (the rule this project kept
/// tripping over).
#[cfg(test)]
mod flight_probe_tests {
    use super::{GUN_X, GUN_Y, PARA_BYTE_PX, SHELL_KEY, UP_ANGLE};
    use crate::domain_opening_tests::domain_opening;
    use crate::domain_tick_frame_tests::{board_answer, tick_on_record};
    use sabotage_domain::machine_shape::{GunInput, MachineShape};
    use sabotage_domain::{Bcd16, Game, Screen};

    /// A **bare** lit pixel is not a target. Planting a lit byte directly in the
    /// vertical flight line, with no sprite behind it, does not retire the
    /// shell: it flies straight through, byte still lit, and lives on. So the
    /// shell's hit oracle is the object lists (`TestParaShot` at `$5F7A`,
    /// `TestBombShot` at `$5F7F`), not the page pixels — which is why "the page
    /// is drawn right" and "the shot hits" stay two separate gates in this
    /// rebuild, and why the page-collision work cannot be closed by drawing.
    #[test]
    fn a_bare_lit_pixel_on_the_flight_line_does_not_retire_the_shell() {
        let game = domain_opening(Bcd16::ZERO);
        let (mut snapshot, page) = game.into_parts();
        snapshot.desired_gun_angle = UP_ANGLE as u8;
        snapshot.current_gun_angle = UP_ANGLE as u8;
        let mut game = Game::new(snapshot, page);
        let fire = GunInput {
            keyboard: board_answer(SHELL_KEY),
            paddle_count: 0,
            paddle_buttons: [false, false],
        };
        tick_on_record(&mut game, fire);
        let shell = *game
            .snapshot()
            .shells
            .iter()
            .find(|s| s.is_active())
            .expect("the fire strobe must wake a shell");
        eprintln!(
            "shell wakes at x={} y={} dy.hi={} dx.hi={}",
            shell.x.hi, shell.y.hi, shell.dy.hi, shell.dx.hi
        );
        // Light the byte the shell is about to fly into (straight up, 3 px ahead).
        let target_y = shell.y.hi - 3;
        let mut bytes = *game.page().page();
        let addr = Screen::pixel_addr(target_y, u16::from(shell.x.hi));
        let index = usize::from(addr - 0x2000);
        bytes[index] ^= 0xFF;
        assert_eq!(bytes[index] & 0x02, 0x02, "the planted byte is lit");
        let page = Screen::from_page(&bytes).unwrap();
        let (snapshot, _old) = game.into_parts();
        let mut game = Game::new(snapshot, page);
        for frame in 0..6u32 {
            game.tick(0, [false, false]);
            let live = game
                .snapshot()
                .shells
                .iter()
                .filter(|s| s.is_active())
                .count();
            let lit = game.page().page()[index];
            let shell = game
                .snapshot()
                .shells
                .iter()
                .find(|s| s.is_active())
                .copied()
                .unwrap_or_else(|| {
                    panic!(
                        "frame {frame}: the shell retired on a bare lit byte {lit:#04x} — \
                         the hit oracle is not the object lists after all"
                    )
                });
            assert_eq!(
                lit & 0x02,
                0x02,
                "frame {frame}: the lit byte must survive the shell passing over it"
            );
            assert_eq!(live, 1, "frame {frame}: exactly our shell, undisturbed");
            assert_eq!(shell.x.hi, 127, "the vertical line does not move");
        }
    }

    /// Park the same para in front of the stream: it clears, the score moves, and
    /// a control run with the trigger never pulled shows it was the shell and not
    /// the ground. Both pokes are the same record in the same byte column, 19
    /// (`$4EDE` puts column 19 at pixels 126..132, exactly the vertical flight
    /// line), and the window is 14 frames.
    ///
    /// | poke | with the stream | control (no fire strobe) |
    /// |---|---|---|
    /// | `status = $01` (chute, 1 row/frame) | cleared frame **3**, row 128, score **1** | still falling at frame 14, row 138, score 0 |
    /// | `status = $FF` (free fall, 3 rows/frame) | cleared frame **3**, row 136, score **1** | lands frame **12**, row 163, score **4** |
    ///
    /// The score is the sharper half of the witness. The hit frame moves `$42EB`
    /// 0 → **1**, not +2, because both legs run on it: the body tail `ParaBody`
    /// pays **+2** (`$606E` → `$60A6`) and `fire_shell_step` charges the shot
    /// **−1** (`$5E7B` `reduce_score(1,0)`, clamped at zero). The control's 4 is
    /// the *other* leg talking — a free-fall landing pays +2 twice (collateral at
    /// `$4B3D`, then the fall-through at `$4B4E`), a safe landing under an open
    /// chute pays nothing. So kill and landing are different frames, different
    /// rows and different deltas: the ride's "records cleared" counter cannot be
    /// read as a kill count without the score beside it.
    fn stream_run(fire: bool, status: u8) -> (Option<u32>, u16, u8) {
        let game = domain_opening(Bcd16::ZERO);
        let (mut snapshot, page) = game.into_parts();
        snapshot.desired_gun_angle = UP_ANGLE as u8;
        snapshot.current_gun_angle = UP_ANGLE as u8;
        snapshot.paras[3].status = status;
        snapshot.paras[3].old_status = status;
        snapshot.paras[3].x = 19;
        snapshot.paras[3].y = 124;
        snapshot.paras[3].old_y = 120;
        let mut game = Game::new(snapshot, page);
        for frame in 0..14u32 {
            let keyboard = if fire && frame % 3 == 0 {
                board_answer(SHELL_KEY)
            } else {
                UP_ANGLE as u8
            };
            tick_on_record(
                &mut game,
                GunInput {
                    keyboard,
                    paddle_count: 0,
                    paddle_buttons: [false, false],
                },
            );
            let snap = game.snapshot();
            if snap.paras[3].status == 0 {
                return (Some(frame), snap.score.value(), snap.paras[3].y);
            }
        }
        (
            None,
            game.snapshot().score.value(),
            game.snapshot().paras[3].y,
        )
    }

    #[test]
    fn the_vertical_stream_kills_a_para_parked_in_it() {
        // Under an open chute: the ground is nowhere near, so only a shell can
        // clear the record inside the window.
        let (shot, shot_score, shot_row) = stream_run(true, 0x01);
        let (control, control_score, control_row) = stream_run(false, 0x01);
        assert_eq!(
            control, None,
            "no shells and the record still lives at frame 14 (row {control_row}) — \
             otherwise the control proves nothing"
        );
        assert_eq!(
            control_score, 0,
            "a safe landing under a chute pays nothing"
        );
        assert_eq!(
            shot,
            Some(3),
            "the stream reaches the chute's row on the third shot frame \
             (row {shot_row}, score {shot_score})"
        );
        assert_eq!(
            shot_score, 1,
            "the hit frame runs both legs: +2 for the body tail, −1 for the shot ($5E7B)"
        );

        // In free fall the landing is inside the window, and it is a *different*
        // event: five frames later, thirty-five rows lower, and a different delta.
        let (fall_shot, fall_score, fall_row) = stream_run(true, 0xff);
        let (fall_control, fall_score_ctl, fall_ctl_row) = stream_run(false, 0xff);
        assert_eq!(
            fall_shot,
            Some(3),
            "free fall too dies in the stream (row {fall_row})"
        );
        assert_eq!(fall_score, 1, "same two legs, same net +1");
        assert_eq!(
            fall_control,
            Some(12),
            "unsprayed it lands on frame 12 (row {fall_ctl_row}), not frame 3"
        );
        assert_eq!(
            fall_score_ctl, 4,
            "a free-fall landing pays +2 twice (collateral then fall-through)"
        );
        eprintln!(
            "stream: chute killed f{shot:?} score {shot_score} | free-fall killed f{fall_shot:?} score {fall_score} \
             | landings: chute survived to f14, free fall f{fall_control:?} score {fall_score_ctl}"
        );
    }

    /// The flight law as a witness rather than a printout, because the whole
    /// policy shape rests on it. Measured trails over 12 ticks (`y` is the HIRES
    /// row, so smaller is higher):
    ///
    /// * angle 28 climbs **straight up** — `x` constant at 127, `y` −8 rows per
    ///   frame, −88 over the trail;
    /// * angle 4 flies **right** at 8 px/frame (87 px over 11 steps) while
    ///   climbing only 15 rows;
    /// * angle 52 **mirrors** it left: equal |Δx|, equal Δy, and every pair of
    ///   samples is symmetric about x = 125.
    ///
    /// So the angle number buys a *band* of the sky, not a line: one angle is
    /// one byte column wide at most (`x / 7` is constant down the vertical
    /// line), which is what makes a fan sweep worth more than an aim.
    #[test]
    fn the_flight_at_the_two_angle_extremes() {
        let mut trails = Vec::new();
        for angle in [4u8, UP_ANGLE as u8, 52] {
            let game = domain_opening(Bcd16::ZERO);
            let (mut snapshot, page) = game.into_parts();
            snapshot.desired_gun_angle = angle;
            snapshot.current_gun_angle = angle;
            let mut game = Game::new(snapshot, page);
            let fire = GunInput {
                keyboard: board_answer(SHELL_KEY),
                paddle_count: 0,
                paddle_buttons: [false, false],
            };
            tick_on_record(&mut game, fire);
            let mut trail = Vec::new();
            for _ in 0..12 {
                tick_on_record(
                    &mut game,
                    GunInput {
                        keyboard: angle,
                        paddle_count: 0,
                        paddle_buttons: [false, false],
                    },
                );
                let shell = game
                    .snapshot()
                    .shells
                    .iter()
                    .find(|s| s.is_active())
                    .copied()
                    .unwrap_or_else(|| panic!("angle {angle}: the shell died mid-trail"));
                trail.push((i32::from(shell.x.hi), i32::from(shell.y.hi)));
            }
            assert_eq!(trail.len(), 12, "angle {angle}: full trail");
            eprintln!("angle {angle}: trail(x,y) {trail:?}");
            trails.push(trail);
        }
        let (right, vertical, left) = (&trails[0], &trails[1], &trails[2]);
        // Vertical: one byte column, straight up, 8 rows per frame.
        let columns: Vec<i32> = vertical.iter().map(|(x, _)| x / PARA_BYTE_PX).collect();
        assert!(
            columns.windows(2).all(|pair| pair[0] == pair[1]),
            "the vertical volley never leaves its byte column: {columns:?}"
        );
        assert_eq!(vertical[0], (GUN_X - 13, GUN_Y - 18), "the muzzle wake");
        let climb: Vec<i32> = vertical.windows(2).map(|p| p[1].1 - p[0].1).collect();
        assert!(
            climb.iter().all(|d| *d == -8),
            "angle 28 climbs exactly 8 rows/frame: {climb:?}"
        );
        // The flanks: mirrored, mostly sideways.
        let run = |trail: &[(i32, i32)]| (trail[11].0 - trail[0].0, trail[11].1 - trail[0].1);
        let (dx_r, dy_r) = run(right);
        let (dx_l, dy_l) = run(left);
        assert_eq!(dx_r, 87, "angle 4 runs right");
        assert_eq!(dx_l, -87, "angle 52 mirrors it left");
        assert_eq!(dy_r, dy_l, "and climbs the same amount");
        assert_eq!(dy_r, -15, "the flank flight is mostly sideways: 15 rows");
        for step in 0..12 {
            // The Δx table is integer, so the two flanks round opposite ways on
            // some rows: the mirror holds to within one pixel, not exactly.
            assert!(
                (right[step].0 + left[step].0 - 250).abs() <= 1,
                "step {step}: the flanks mirror about x = 125 to within a pixel, \
                 got {} + {} = {}",
                right[step].0,
                left[step].0,
                right[step].0 + left[step].0
            );
        }
    }
}

/// The high score the whole-game ride pins with, reused here so that the **only**
/// input a P94b case varies is the power-on RNG word.
pub(crate) const RIDE_HIGH_SCORE: u32 = 3_412;

/// Where a ride ends when the player loses: the game-over path out of MAIN, the
/// same exit [`the_board_ride_holds_through_the_whole_game`] pins for the boot word.
const RIDE_GAME_OVER_PC: u16 = 0x4044;

/// One board ride from a chosen power-on RNG word, run until the board leaves
/// MAIN, with **every** boundary the boot-word ride checks.
///
/// This is the boot-word ride's contract applied to a different start: the two
/// readers agree before the policy acts, the device ports hand over the byte the
/// latch predicts, the 960-cell text axis agrees, every exported field agrees,
/// and the page agrees byte for byte — on every frame up to the exit. A break
/// fails inside this function with [`page_break_report`]'s attribution, so no
/// caller can quietly sample a shorter prefix than it claimed.
///
/// The word is poked at the key loop, which is where the machine has it: the
/// opening frame only steps it (`+ $291B`, `the_opening_frame_steps_the_rng_word_by_a_fixed_amount`),
/// so the word is the one start value a real power-on varies and the game has to
/// survive. Returns `(frames run, the pc the exit landed on, page bytes touched)`.
fn board_ride_from_seed(seed: u16, cap: u32) -> (u32, u16, usize) {
    let mut m = booted_machine_seeded(RIDE_HIGH_SCORE, seed);
    let attract = m.domain_snapshot();
    let mut text = TextAxis::new();
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "seed {seed:#06x}: the steer key should open a game"
    );
    m.key_up();
    let mut game = domain_opening_seeded(attract.high_score, seed);
    assert_eq!(
        game.snapshot().rng_state,
        m.domain_snapshot().rng_state,
        "seed {seed:#06x}: the opening frame stepped the word differently on the two sides"
    );
    text.boundary(&game, &m, &format!("seed {seed:#06x}: the opening frame"));
    let mut off_screen = OffScreenAxis::new();
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut previous_page = page_of(&m);
    let mut recent: std::collections::VecDeque<(Vec<u8>, Vec<u8>)> =
        std::collections::VecDeque::new();
    let mut touched = 0usize;
    for frame in 0..cap {
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "seed {seed:#06x} frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = decide(&domain_view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        let input = latch.input();
        assert_eq!(
            reading, input,
            "seed {seed:#06x} frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        // ★【P182a】the domain answers this frame from its own latch; the byte it answers
        // with is checked against the board's `$C000` on **this** frame, so a latch that
        // spends or sets its strobe one frame off cannot ride past the boundary check.
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "seed {seed:#06x} frame {frame}: the session's own latch answered {:#04x} where the \
             board's $C000 held {:#04x} — one side spent or set its strobe at a moment the \
             other does not",
            ran.keyboard, reading.keyboard
        );
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            return (frame, pc, touched);
        }
        let page = page_of(&m);
        touched += page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != previous_page[*index])
            .count();
        text.boundary(&game, &m, &format!("seed {seed:#06x} frame {frame}"));
        off_screen.boundary(&m, &format!("seed {seed:#06x} frame {frame}"));
        let domain_page = game.page().page();
        recent.push_back((domain_page.to_vec(), page.clone()));
        while recent.len() > 4 {
            recent.pop_front();
        }
        let diff: Vec<(usize, u8, u8)> = domain_page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != page[*index])
            .map(|(index, byte)| (0x2000 + index, *byte, page[index]))
            .collect();
        previous_page = page;
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "seed {seed:#06x} frame {frame}: the fields broke {cap} frames short: {diffs:?}",
        );
        assert!(
            diff.is_empty(),
            "seed {seed:#06x} frame {frame}: the page broke {cap} frames short by {} bytes: {}",
            diff.len(),
            page_break_report(domain_page, &diff, &recent, game.snapshot()),
        );
    }
    panic!("seed {seed:#06x}: the board never left MAIN within {cap} frames");
}

/// Five foreign power-on words, each ridden to **its own** game over.
///
/// What this buys over the boot-word ride is not more frames: it is evidence that
/// the whole-game agreement comes from the model rather than from one lucky
/// trajectory. Each case re-runs the boot-word ride's four axes from a different
/// `$42E4/$42E5`, and the games are visibly different games — the exits land 2,426
/// / 3,772 / 5,068 / 5,446 / 6,706 frames after the opening, against the boot word's 5,128
/// ([`the_board_ride_holds_through_the_whole_game`]), which is also what keeps
/// this test honest: if the word did not reach the draws, all four numbers would
/// be the same number and the last assertion below would fail.
///
/// The `$291B` case is the fourth for a reason: it is the word that **broke**.
/// Under P94b it rode clean for 4,370 frames and then broke the page by 11 bytes
/// in column 34, rows 179-189, and that residue is what led to P95a's reading of
/// `$4B2F`/`$4B38` (the collateral body comes off the height the record *found*,
/// not the dug height — see `the_collateral_spray_row_uses_the_pre_dig_height`).
/// It now rides to its own game over, so it stays in the gate as a regression
/// witness for that reading.
///
/// The `$A5A5` case is the fifth for the same reason: under P95c it rode 3,478
/// frames and then broke the **field** axis on a shrapnel spawn (`rng_state` and
/// four fragments' motion plus one slot's `old_*` mirrors at once). P95d read it
/// as `$5491` reusing zero page `$87`: `$5498` parks the fragment's column there,
/// `$54B5` overwrites it with the dx of the first para that passes the `CMP #$02`
/// column gate, and nothing reloads it, so every later record in the same call is
/// measured against a stale 0/1 (`shrapnel_hits_para` and its `$A5A5` pin test).
/// It now rides to its own game over at frame 6,706 -- the longest ride here, and
/// 573,357 page bytes touched -- so it witnesses both the stale-register reading
/// and the fact that a *spawn* disagreement, not an integration one, was all it was.
///
/// The word itself is not re-pinned here —
/// `the_opening_frame_steps_the_rng_word_by_a_fixed_amount` owns that, together
/// with the fact that the opening **boundary** is word-independent (identical
/// fields, page and text cells for every word). What is pinned here is the whole
/// game that follows.
#[test]
fn the_board_ride_holds_for_five_foreign_power_on_seeds() {
    /// `(word, the frame the board leaves MAIN)`, both measured.
    const CASES: [(u16, u32); 5] = [
        (0x0001, 5_446),
        (0x1234, 3_772),
        (0x291b, 5_068),
        (0x8ACE, 2_426),
        (0xA5A5, 6_706),
    ];
    /// The boot word's own length, owned by the ride above; used only to state
    /// that these seeds are not that run repeated.
    const BOOT_WORD_GAME_OVER: u32 = 5_128;
    let mut exits = Vec::new();
    for (seed, measured_exit) in CASES {
        let (frames, pc, touched) = board_ride_from_seed(seed, 8_000);
        assert_eq!(
            pc, RIDE_GAME_OVER_PC,
            "seed {seed:#06x}: the ride ended somewhere other than the game-over path"
        );
        assert_eq!(
            frames, measured_exit,
            "seed {seed:#06x}: this seed's game length moved"
        );
        assert!(
            touched > 100_000,
            "seed {seed:#06x}: a ride that never moved the page proves nothing: {touched}"
        );
        exits.push(frames);
    }
    assert!(
        exits.windows(2).all(|pair| pair[0] != pair[1]) && !exits.contains(&BOOT_WORD_GAME_OVER),
        "the RNG word did not reach the game: every seed rode the same length {exits:?}"
    );
}

/// The wide end of the same sweep, kept out of the gate because it is a ledger,
/// not a witness: it prints each word's exit frame and byte count instead of
/// pinning them. Run with `-- --nocapture`.
#[test]
#[ignore = "ledger sweep: prints per-word exits; run with -- --nocapture"]
fn the_power_on_word_sweep_reports_its_own_lengths() {
    for seed in [0x0000u16, 0x00FF, 0x1234, 0x5A5A, 0x8ACE, 0xFFFF] {
        let (frames, pc, touched) = board_ride_from_seed(seed, 8_000);
        println!("word {seed:#06x}: exit frame {frames} at {pc:#06x}, bytes touched {touched}");
    }
}

/// The residue hunt: the same whole-game ride over a wider spread of power-on
/// words, reported instead of asserted.
///
/// The gate ([`the_board_ride_holds_for_five_foreign_power_on_seeds`]) is a
/// witness: the first word that breaks must stop the run. That is the wrong
/// shape for a **hunt**, where one bad word would hide every word behind it, so
/// each word is ridden inside [`std::panic::catch_unwind`] and its first
/// failure message is printed. `word … rode to` is agreement all the way to that
/// word's own game over; `word … BREAK` is the next thing to look at, and its
/// text already carries the attribution (`page_break_report` names the column,
/// the rows and the four-byte window; `diff_fields` names the fields).
///
/// The default panic hook is silenced for the duration: forty rides' worth of
/// backtrace noise would bury the one line per word that matters. Run it alone
/// with `-- --ignored --nocapture`, since the hook is process-wide.
#[test]
#[ignore = "residue hunt: prints one line per power-on word; run with --ignored --nocapture"]
fn the_power_on_word_sweep_finds_the_next_break() {
    /// Spread on purpose: bit-walks, nibble patterns and the odd words that the
    /// four gate cases do not cover. `$0001/$1234/$291b/$8ace` belong to the gate.
    const WORDS: [u16; 24] = [
        0x0002, 0x00ff, 0x0100, 0x0777, 0x1111, 0x1357, 0x2468, 0x3333, 0x4242, 0x5555, 0x5a5a,
        0x6ace, 0x7777, 0x7fff, 0x8000, 0x9abc, 0xa5a5, 0xbeef, 0xc0de, 0xd00d, 0xe4e4, 0xf0f0,
        0xface, 0xfffe,
    ];
    let noisy = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut broke = Vec::new();
    for seed in WORDS {
        let outcome = std::panic::catch_unwind(|| board_ride_from_seed(seed, 8_000));
        match outcome {
            Ok((frames, pc, touched)) => println!(
                "word {seed:#06x}: rode to {frames} at {pc:#06x}, {touched} page bytes touched"
            ),
            Err(payload) => {
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
                    .unwrap_or_else(|| "<no panic payload>".to_string());
                let head: String = text.lines().take(4).collect::<Vec<_>>().join(" | ");
                println!("word {seed:#06x}: BREAK — {head}");
                broke.push(seed);
            }
        }
    }
    std::panic::set_hook(noisy);
    println!(
        "sweep: {} of {} words broke: {broke:?}",
        broke.len(),
        WORDS.len()
    );
}

/// P97a: the gate ride's contract across a **death**.
///
/// [`board_ride_from_seed`] proves one life end to end and stops at the key
/// loop; `domain_game_restart_tests` proves the restart frame with a quiet
/// script and pinned boundaries. What neither proves is that **this** shape —
/// closed-loop policy, two readers agreeing before every decision, the device
/// ports answering the latch, the 960-cell text axis, byte-for-byte page and
/// field comparisons — survives the boundary: the board parks, takes the steer
/// key, and paints a fresh opening picture through `init_game`, and then the
/// same bot keeps playing life two exactly like life one. The registers at
/// `$40DD` are re-measured here, not imported from the restart file.
fn cross_a_restart(seed: u16, min_death: u32) -> (u32, usize) {
    /// Frames of life two ridden after the restart frame. Enough to be a ride,
    /// short enough to keep the gate cheap; the two family seeds' life one
    /// measured 2,426 (0x8ACE) and 3,772 (0x1234).
    const LIFE2_FRAMES: u32 = 800;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    let (death_frame, mut frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        seed,
        min_death,
        12_000,
        &mut NoTap,
    );
    frame = cross_the_boundary(
        &mut m, &mut game, &mut latch, &mut state, frame, seed, &mut NoTap,
    );

    // Life two, same policy, same checks, every frame.
    let mut second_exit: Option<(u32, u16)> = None;
    for _ in 0..LIFE2_FRAMES {
        if let Some(pc) = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        ) {
            second_exit = Some((frame, pc));
            break;
        }
        frame += 1;
    }
    assert!(
        second_exit.is_none(),
        "seed {seed:#06x}: life two died after {} frames at {second_exit:?}",
        frame - death_frame - 3
    );
    // The snapshot of a restarted session is the fresh one, not the death state:
    // the score rode back to zero and the world opened again.
    let fresh = game.snapshot();
    assert!(!fresh.awaits_key, "a restarted session still waits");
    assert!(
        state.touched > 50_000,
        "seed {seed:#06x}: the ride touched only {} page bytes across the boundary",
        state.touched
    );
    // 【P194a】the census gets an **in-gate** reader: every crossing this helper performs
    // inside the normal `cargo test` run reports what the two page axes say about it — the
    // board's byte count and the session's mark count are not the same quantity, and the
    // difference is the writing a two-image diff cannot see.
    println!(
        "seed {seed:#06x}: net-page axis over {} byte-compared boundaries — {} bytes the board's \
         images differ by, {} bytes marked as stored ({} written and landed back where the frame \
         started, legal and invisible to a two-image diff)",
        state.net_boundaries,
        state.net_changed_bytes,
        state.net_marked_bytes,
        state.net_marked_bytes - state.net_changed_bytes,
    );
    (death_frame, state.touched)
}

/// The machine's own words at one asserted boundary, as the ride saw them: the HIRES
/// page and the four sound bytes — `$6CD5:$6CD6` (pair), `$6CD7` (mute gate), `$6429`
/// (rotor word). Only frames the ride itself cross-checked byte-for-byte get a truth;
/// pinning a replay to a frame it never asserted would over-claim.
///
/// 【P123a】The 960 displayed text cells used to be handed over here for the recorder
/// to carry. They are gone from this seam, not because the ride stopped comparing
/// them — [`TextAxis::boundary`] still puts all 960 of the domain's cells against all
/// 960 of the board's on every asserted frame — but because the printout is a
/// **claim** the session owns ([`sabotage_domain::Printout`]), so a downstream session
/// derives them instead of receiving them.
#[derive(Clone, Copy)]
pub(crate) struct FrameTruth<'a> {
    pub(crate) page: &'a [u8],
    /// `[effect, step, mute gate, rotor word]` — the sound *state* the machine
    /// holds at the boundary.
    pub(crate) sound: [u8; 4],
    /// 【P118a】How many times the board strobed `$C030` between the two frame
    /// boundaries this frame body sits on — the sound *read* axis, which is a
    /// different quantity from the four state bytes above. Present exactly where a
    /// frame body ran: an ordinary `MAIN` frame, or a **whole** restart frame,
    /// whose non-frame-body half [`cross_the_boundary`] measures silent, so the
    /// count is that frame's end-to-end total rather than a slice of it.
    pub(crate) spkr_reads: u64,
    /// 【P193a】Page bytes the **board's** page net changed across this frame
    /// (byte-by-byte between the two page images on either side of the frame). The
    /// board leaves no write stream, so this is exactly — and only — what it can
    /// answer for the page axis; the domain's `net_page_changed` is compared against
    /// it every frame while [`RideState::nets_counted`] is on.
    pub(crate) net_changed: usize,
}

/// The machine's sound-bearing snapshot fields, in the replay's byte order.
pub(crate) fn sound_of(snapshot: &DomainSnapshot) -> [u8; 4] {
    [
        snapshot.sound_pair[0],
        snapshot.sound_pair[1],
        snapshot.active_bomb_count,
        snapshot.helicopter_count,
    ]
}

/// Recording seam for standalone replay ([`crate::domain_standalone_replay_tests`]).
/// A ride taps out exactly what a machine-free replay needs: the input byte each
/// `Game::tick` consumed, and the machine's page/sound truth at the boundaries where
/// the ride itself asserted byte equality. Text is not part of it (【P123a】): the
/// replay derives the printout from the session's own claim.
pub(crate) trait RideTap {
    /// One ordinary bot frame finished. The truth is present when the ride
    /// asserted equality this frame, absent on a frame that left MAIN (the
    /// machine only ran part of the frame body).
    fn bot_frame(&mut self, input: GunInput, truth: Option<FrameTruth<'_>>);
    /// One restart frame finished, page and fields byte-equal on both sides.
    fn restart_frame(&mut self, truth: FrameTruth<'_>);
}

/// The tap every gate ride passes: records nothing.
pub(crate) struct NoTap;

impl RideTap for NoTap {
    fn bot_frame(&mut self, _input: GunInput, _truth: Option<FrameTruth<'_>>) {}
    fn restart_frame(&mut self, _truth: FrameTruth<'_>) {}
}

/// The ride contract's fixed preamble, shared by every ride that crosses a
/// death boundary: the same boot and opening as the gate ride, the same latch,
/// the same history window and the same ride state.
pub(crate) fn start_a_bot_ride(seed: u16) -> (SemanticMachine, Game, Latch, BotHistory, RideState) {
    let mut m = booted_machine_seeded(RIDE_HIGH_SCORE, seed);
    let attract = m.domain_snapshot();
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "seed {seed:#06x}: the steer key should open a game"
    );
    m.key_up();
    let game = domain_opening_seeded(attract.high_score, seed);
    let mut state = RideState::new(&m);
    // 【P193a】the flagship family rides byte-identical pages by contract, so the
    // net-page axis closes here every frame; the standalone replay records it.
    state.nets_counted = true;
    (m, game, Latch::new(0x59), BotHistory::default(), state)
}

/// ★【P201a】[`start_a_bot_ride`] with both trimpots **parked apart**.
///
/// Two doors change, and both are the point:
///
/// * the board's **opening frame** is stepped with the knobs where the front end holds them, so
///   the domain's opening has to come through the same position door
///   ([`domain_opening_seeded_at_positions`]) instead of the byte door that hands in two resting
///   calibration reads;
/// * [`RideState::knobs`] carries the pair into [`bot_ride_frame`] and [`cross_the_boundary`],
///   where every count is then derived from a **port** instead of being the byte a resting port
///   answers — and the frame's port is asserted per frame against the board's own `$42DE`.
///
/// Same seed, same policy, same per-frame contract. The only difference is which number each port
/// answers, which is what turns "which port does this frame read" from a label into an answer the
/// board can refuse.
pub(crate) fn start_a_bot_ride_parked(
    seed: u16,
    park: [f64; 2],
) -> (SemanticMachine, Game, Latch, BotHistory, RideState) {
    let mut m = booted_machine_seeded(RIDE_HIGH_SCORE, seed);
    m.set_paddle(0, park[0]);
    m.set_paddle(1, park[1]);
    let attract = m.domain_snapshot();
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "seed {seed:#06x}: the steer key should open a game"
    );
    m.key_up();
    let game = domain_opening_seeded_at_positions(attract.high_score, seed, park);
    let mut state = RideState::new(&m);
    state.nets_counted = true;
    state.knobs = Knobs::Parked(park);
    (m, game, Latch::new(0x59), BotHistory::default(), state)
}

/// Ride bot frames until the board leaves MAIN, every frame under the full
/// checks of [`bot_ride_frame`]. Returns `(death_frame, next_frame)`. `floor`
/// is the youngest death that may carry a claim; `cap` is a hang guard, not a
/// play rule.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bot_life_to_death(
    m: &mut SemanticMachine,
    game: &mut Game,
    latch: &mut Latch,
    history: &mut BotHistory,
    state: &mut RideState,
    mut frame: u32,
    seed: u16,
    floor: u32,
    cap: u32,
    tap: &mut dyn RideTap,
) -> (u32, u32) {
    loop {
        match bot_ride_frame(m, game, latch, history, state, frame, tap) {
            None => {
                frame += 1;
                assert!(
                    frame < cap,
                    "seed {seed:#06x}: the bot never died within {cap} frames"
                );
            }
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "seed {seed:#06x} frame {frame}: left MAIN to {pc:#06X}, not the key loop"
                );
                assert!(
                    frame >= floor,
                    "seed {seed:#06x}: a death at frame {frame} is below the floor {floor}"
                );
                return (frame, frame + 1);
            }
        }
    }
}

/// Death to parked key loop to steer key to restart frame, with the gate's
/// assertions: the parked passes hold the page and the printout still; the
/// registers at `$40DD` are read from the machine — ★【P134a】 as a **witness**, not as
/// an input: the domain derives that pair from its own state
/// ([`restart_late_entry`]) and the two are compared, on every death of every band;
/// the restarted session lands on the machine's fresh page with
/// the fields open. Returns the frame after the restart frame.
///
/// 【P121a】`latch` is a parameter because this boundary presses a key of its own
/// (`b'Y'` at the key loop), and a device model that is not told about a press stops
/// being a model of the device: see [`Latch::settle_after_harness_key`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn cross_the_boundary(
    m: &mut SemanticMachine,
    game: &mut Game,
    latch: &mut Latch,
    state: &mut RideState,
    mut frame: u32,
    seed: u16,
    tap: &mut dyn RideTap,
) -> u32 {
    const PARKED: u32 = 2;
    const LATE_ENTRY: u16 = 0x40DD;

    // Parked passes: the key loop writes nothing — the page stands and the
    // death frame's printout hangs on both sides.
    for park in 1..=PARKED {
        let parked_spkr_before = m.bus.spkr;
        assert_eq!(
            m.run_frame(400_000),
            KEYLOOP,
            "seed {seed:#06x}: park {park} left the key loop"
        );
        // 【P118a】The other side of the `Option` boundary this batch draws: a
        // parked pass has **no frame body**, so the claim to check is that the
        // board is silent there — which is what licenses a replay to expect no
        // speaker prediction on such a frame at all.
        assert_eq!(
            m.bus.spkr - parked_spkr_before,
            0,
            "seed {seed:#06x}: park {park} strobed the speaker from the key loop, \
             which has no frame body to answer for it"
        );
        assert_eq!(
            game.page().page(),
            page_of(m).as_slice(),
            "seed {seed:#06x}: the parked page drifted before the restart (park {park})"
        );
        state
            .text
            .boundary(game, m, &format!("seed {seed:#06x}: park {park}"));
        state
            .off_screen
            .boundary(m, &format!("seed {seed:#06x}: park {park}"));
        // The parked page was just asserted to stand, so this advances the net cursor by
        // a difference of zero — it is here so the cursor counts **boundaries**, not
        // "the last frame the ride happened to compare".
        state.previous_page = page_of(m);
        frame += 1;
    }

    // The steer key, then the restart frame. The registers at `$40DD` are read
    // from the machine and handed to the domain, not assumed.
    //
    // ★【P182a】the same press goes to the **session** as well. Before this line the harness
    // pressed the board and told its **own** latch model about it（【P121a】's
    // `settle_after_harness_key`）but never the domain, so after a crossing the board rested
    // on `'Y'` while the session still rested on whatever the bot last pulled — the frame
    // body never noticed because a byte below the strobe asks for nothing, but the two
    // latches were no longer the same state, and the hand door below would have had the
    // session decline a key it was never shown.
    m.key_down(b'Y');
    game.press_key(b'Y');
    // 【P193a】the parked passes above are asserted to leave the page standing, so
    // this image is the restart frame's own frame-start page on the board's side.
    let parked_page = page_of(m);
    let spkr_before = m.bus.spkr;
    m.run_until(|pc| pc == LATE_ENTRY, 200_000)
        .unwrap_or_else(|_| {
            panic!("seed {seed:#06x}: the restart path never reached the late-entry header")
        });
    let late = LateEntryInput {
        x: m.cpu.x,
        a: m.cpu.a,
    };
    // 【P118a】Everything before the late-entry header — the `$4044` key loop,
    // `init_game`, the reload tail — is **not** a frame body, so the domain
    // predicts no speaker reads for any of it. That only licenses charging the
    // whole restart frame to one frame-body prediction if that half is silent, so
    // it is measured rather than assumed (both seeds this ride crosses read zero).
    let tail_reads = m.bus.spkr - spkr_before;
    assert_eq!(
        tail_reads,
        0,
        "seed {seed:#06x}: the restart path strobed the speaker {tail_reads} times before          the frame body, so this boundary is not the frame body's alone"
    );
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(
        pc, MAIN,
        "seed {seed:#06x}: the steer key did not enter the restart path"
    );
    // 【P121a】Hand the byte the harness just pressed back to the device model, and
    // check it against the device **here**, not one frame later when the next policy
    // frame happens to press something. Before this line the model still held the
    // bot's last volley key while the board held the released `'Y'`.
    latch.settle_after_harness_key(b'Y');
    // ★【P201a】`key_latch_byte` rather than `device_readings`. What this boundary claims is a
    // `$C000` claim — the message below says so — and 【P178a】 moved the keyboard half out of
    // `device_readings` exactly so that a keyboard witness never has to name a frame's paddle
    // count. At a restart frame that is not pedantry but a necessity: the reload tail reads
    // **both** ports here, so a ride whose knobs sit apart has no single "the frame's count" to
    // put in that comparison. The count truth for this boundary is carried by the `$40DD` pair
    // below and by the page and fields after it.
    assert_eq!(
        m.key_latch_byte(),
        latch.input().keyboard,
        "seed {seed:#06x}: after the restart key the device handed over {:02X} while the \
         latch model predicted {:02X} — the model is resting on a key the board no longer \
         holds, so the first frame the policy leaves idle would feed the domain a byte the \
         board never read",
        m.key_latch_byte(),
        latch.input().keyboard,
    );
    // ★【P201a】the pair the board sits at `$40DD` with, stated as the **law** rather than as two
    // digits: `X` is the `INX`'s own preimage, and `A` is the reading of the port the reload tail
    // **ends on** at wherever that port's knob happens to sit. At rest the formula reduces to the
    // `(0xFF, 0x34)` every band in this ledger has always pinned — a resting port answers `0`,
    // and the normalizer turns `0` into `$34` — so this is the same claim with the resting case
    // as one of its rows. Away from rest the two ports answer different counts, which is what
    // turns "the tail ends on port 1" (【P134a】 derived it, 【P137a】 measured it) from an
    // unfalsifiable sentence into a byte the board refuses to write otherwise.
    let pots = state.knobs.positions();
    let tail_count = paddle_count_for_position(pots[usize::from(RELOAD_TAIL_BODY_PADDLE)]);
    assert_eq!(
        (late.x, late.a),
        (RESTART_LATE_ENTRY_X, read_paddle_value(tail_count)),
        "seed {seed:#06x}: the `$40DD` latch moved at this boundary — the reload tail's own port \
         ({RELOAD_TAIL_BODY_PADDLE}) answers count {tail_count} at the parked position, which \
         normalizes to {:#04X}",
        read_paddle_value(tail_count),
    );
    // ★【P134a】The domain restarts itself here: the pair it enters `$40DD` with is
    // **derived from the session's own state**, and the board's registers — read above,
    // and never fed in — are what it is checked against. Before this line every band in
    // this ledger handed the machine's registers to the domain, so the latch was a copied
    // constant; from here every death of every band is a board witness that the
    // derivation is the machine's own value.
    // ★【P182a】the hand door: the session reads its **own** latch for the key loop (which
    // now holds the `'Y'` pressed above, strobed — the byte the byte door used to hand in by
    // hand) and its bare code for the restart frame's body.
    // ★【P201a】the position door instead of the byte door: for a resting ride `pots` is
    // `[0.0, 0.0]`, and [`Game::restart_from_press_at_positions`] reduces exactly to the
    // `([0, 0], 0, [false, false])` every band used to hand in by hand (both calibration reads
    // and the body's count are a resting port's `0`), so every pinned shape reproduces. Away
    // from rest it is the door that knows 【P185a】's two laws — the pair is **both** knobs, in
    // the tail's order, and the body's count comes from the port the tail ends on.
    let outcome = game.restart_from_press_at_positions(pots, false);
    assert_eq!(
        outcome,
        RestartOutcome::Restarted,
        "seed {seed:#06x}: the domain did not restart with the board"
    );
    assert_eq!(
        restart_late_entry(game.snapshot()),
        late,
        "seed {seed:#06x}: the domain derived {:?} for `$40DD` while the board sat there with          {late:?} — the derivation is what runs on every death of every band now, so this is          the witness that keeps it honest",
        restart_late_entry(game.snapshot())
    );
    let spkr_delta = m.bus.spkr - spkr_before;
    let predicted = game
        .frame_sound()
        .expect("a passing restart_frame ran the frame body without the frame head")
        .spkr_reads();
    assert_eq!(
        spkr_delta, predicted,
        "seed {seed:#06x} frame {frame}: the restart frame strobed the speaker \
         {spkr_delta} times while the domain predicted {predicted}",
    );
    state.spkr_boundaries += u64::from(spkr_delta > 0);
    state.spkr_reads += spkr_delta;
    frame += 1;
    assert_eq!(
        game.page().page(),
        page_of(m).as_slice(),
        "seed {seed:#06x}: the restart frame left the machine's page"
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "seed {seed:#06x}: the restart frame opened the state: {diffs:?}"
    );
    state
        .text
        .boundary(game, m, &format!("seed {seed:#06x}: the restart frame"));
    state
        .off_screen
        .boundary(m, &format!("seed {seed:#06x}: the restart frame"));
    let truth_page = page_of(m);
    // 【P194a】the restart frame under the same per-byte law as an ordinary one: its
    // window covers **paint plus body** (【P193a】's door ordering), so every byte the
    // board's two images show differing here — the wipe, the opening picture, the body's
    // first stores — has to carry a mark. This is the frame whose mark set the `clear()`
    // pass is responsible for.
    let mut restart_net = 0usize;
    for (offset, (before, now)) in parked_page.iter().zip(truth_page.iter()).enumerate() {
        if before == now {
            continue;
        }
        restart_net += 1;
        assert!(
            game.page().net_marked_at(offset),
            "seed {seed:#06x}: the restart frame's page byte ${addr:04X} differs between the \
             parked image and the restarted one ({before:#04X} -> {now:#04X}) while the restart \
             window holds no mark on it — the wipe or the opening picture wrote without \
             recording itself",
            addr = usize::from(sabotage_domain::HIRES_PAGE_BASE) + offset,
        );
    }
    if state.nets_counted {
        let predicted_net = game.page().net_page_changed();
        assert_eq!(
            predicted_net, restart_net,
            "seed {seed:#06x}: the restart frame's page net changed {restart_net} bytes on \
             the board while the session's frame window counts {predicted_net} — the reload \
             tail writes no page, so both sides open their window at the frame body",
        );
    }
    state.net_boundaries += u64::from(restart_net > 0);
    state.net_changed_bytes += restart_net as u64;
    if state.nets_counted {
        state.net_marked_bytes += game.page().net_marked_bytes() as u64;
    }
    tap.restart_frame(FrameTruth {
        page: &truth_page,
        sound: sound_of(&m.domain_snapshot()),
        spkr_reads: spkr_delta,
        net_changed: restart_net,
    });
    // The new life's first frame is compared against the restarted image, not against
    // whatever the ride last saw inside `MAIN`.
    state.previous_page = truth_page;
    frame
}

/// The gate: the bot's death-to-life-two crossing, on a seed family.
///
/// P98a: two seeds under the same policy — 0x8ACE dies at frame 2,426 and
/// 0x1234 at 3,772 — so the crossing is a property of the restart path and
/// the ride contract, not of one trajectory. The `$40DD` latch and the
/// two-frame park are asserted identical on both.
#[test]
fn the_survival_bot_rides_through_a_restart() {
    for (seed, min_death) in [(0x8ACEu16, 2_000u32), (0x1234, 3_000)] {
        let (death_frame, touched) = cross_a_restart(seed, min_death);
        println!(
            "seed {seed:#06x}: died at frame {death_frame}, crossed the restart, touched {touched} page bytes"
        );
    }
}
/// P99a: **three lives on one session, across two death boundaries.**
///
/// The gate crosses one boundary; the final acceptance talks about a session
/// that keeps riding. This ledger ride plays 0x8ACE through life one to game
/// over, crosses, rides life two under the same policy to a *second* game over,
/// crosses again, and rides life three — every frame under the full contract
/// (policy, two readers, device latch, byte-for-byte page, every field, text
/// axis). The second crossing also says the `$40DD` latch and the two-frame
/// park are not a once-only property of the first restart.
#[test]
#[ignore = "long ride: 0x8ACE rides three lives across two restart boundaries"]
fn the_survival_bot_rides_three_lives() {
    const SEED: u16 = 0x8ACE;
    const LIFE3_FRAMES: u32 = 400;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    let (death1, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        2_000,
        12_000,
        &mut NoTap,
    );
    let frame = cross_the_boundary(
        &mut m, &mut game, &mut latch, &mut state, frame, SEED, &mut NoTap,
    );
    let (death2, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        SEED,
        4_000,
        40_000,
        &mut NoTap,
    );
    let mut frame = cross_the_boundary(
        &mut m, &mut game, &mut latch, &mut state, frame, SEED, &mut NoTap,
    );
    let mut third_exit: Option<(u32, u16)> = None;
    for _ in 0..LIFE3_FRAMES {
        if let Some(pc) = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        ) {
            third_exit = Some((frame, pc));
            break;
        }
        frame += 1;
    }
    assert!(
        third_exit.is_none(),
        "seed {SEED:#06x}: life three died after {} frames at {third_exit:?}",
        frame - death2 - 3
    );
    assert!(
        !game.snapshot().awaits_key,
        "the thrice-opened session still waits"
    );
    assert!(
        state.touched > 300_000,
        "three lives touched only {} page bytes — the ride would certify too little to mean",
        state.touched
    );
    println!(
        "seed {SEED:#06x}: death one at frame {death1}, death two at {death2} (life two rode {} frames), life three rode {} frames, touched {} page bytes",
        death2 - death1 - 3,
        frame - death2 - 3,
        state.touched
    );
    // 【P194a】the census gets a reader, and the census says the pair of axes is not one
    // axis: the session marked far more bytes than the board's images can see moving.
    println!(
        "seed {SEED:#06x}: net-page axis over {} boundaries — {} bytes the board's images \
         differ by, {} bytes marked as stored ({} of them written and landed back where the \
         frame started, invisible to a two-image diff and asserted legal per byte)",
        state.net_boundaries,
        state.net_changed_bytes,
        state.net_marked_bytes,
        state.net_marked_bytes - state.net_changed_bytes,
    );
}

/// P209a: the **second game** under the firing bot, ridden to **its own** game over.
///
/// The gate crossed one boundary ([`the_survival_bot_rides_through_a_restart`]) and then
/// rode the game after it for 800 frames without ever letting it *end*; the three-life
/// ledger ride crosses twice but is a measurement, not a gate, and leaves both exit
/// frames unpinned. What is new on the gate here: game two, played by the same policy
/// with the same latch and the same full per-frame contract, ends on **its own pinned
/// frame** through the same key-loop exit, and the **second** crossing — the parked
/// passes, the steer key, the `$40DD` law, the restart frame, the field and page
/// equalities — holds again, so the game three that follows rides clean.
///
/// Both exit frames are pinned to measured values, and those pins are the tooth:
/// [`FIRE_COOLDOWN`] `2→3` moves the volley cadence, which moves every death of this
/// seed, which moves the pinned exits — a trajectory drift across the first boundary
/// cannot pass this test quietly.
#[test]
fn the_firing_bot_rides_the_second_game_to_its_own_game_over() {
    const SEED: u16 = 0x8ACE;
    /// Game one's exit, the frame P98a recorded for this seed and re-measured here;
    /// game two's exit is measured at this harness and pinned by this test.
    const GAME_ONE_EXIT: u32 = 2_426;
    const GAME_TWO_EXIT: u32 = 7_729;
    /// Frames of game three ridden after the second crossing: enough that the
    /// twice-restarted session is proven to ride, the contract being per-frame in
    /// [`bot_ride_frame`].
    const GAME_THREE_FRAMES: u32 = 120;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    let (exit_one, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        GAME_ONE_EXIT,
        12_000,
        &mut NoTap,
    );
    assert_eq!(
        exit_one, GAME_ONE_EXIT,
        "game one left MAIN at frame {exit_one}, not the pinned {GAME_ONE_EXIT}"
    );
    let frame = cross_the_boundary(
        &mut m, &mut game, &mut latch, &mut state, frame, SEED, &mut NoTap,
    );
    // ★【P270a】难度这一枚字节**不随重开结转**：重开帧两侧都读 0。棋盘侧那个 0 是它自己的
    // `$42E0`（逐帧 [`diff_fields`] 早就把它放在尺上），域侧那个 0 是域里「难度 ← X + 1」那条
    // late entry 在 X = `$FF` 上的结果。★这不是「这条律从不写难度」——同一套逐帧契约下，
    // 送墨表第 21／22 行那条会打中炸弹的律在 5,343／5,091 帧把它推到了 1
    // （[`p270a_the_player_who_shoots_bombs_down_moves_the_difficulty_byte`]）；这里的 0 说的是
    // 重开把这条读数**清回** 0，而扇形扫瞄这条出厂律整条命都没等到一次炸弹机重置。
    assert_eq!(
        game.snapshot().difficulty,
        0,
        "game two opened on difficulty {}, not the 0 the restart leaves — the byte would be \
         carrying across the death boundary, which no ride in this crate has ever measured",
        game.snapshot().difficulty
    );
    assert_eq!(
        m.domain_snapshot().difficulty,
        0,
        "the board's own `$42E0` read {} on the restart frame while the session read 0",
        m.domain_snapshot().difficulty
    );
    let (exit_two, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        SEED,
        GAME_TWO_EXIT,
        40_000,
        &mut NoTap,
    );
    assert_eq!(
        exit_two, GAME_TWO_EXIT,
        "game two left MAIN at frame {exit_two}, not the pinned {GAME_TWO_EXIT} — the second \
         game's trajectory moved"
    );
    // ★【P270a】第二局整局骑到自己的 game over，两侧读到的难度仍然是 0——出厂律到死也没等到
    // 一次炸弹机重置（步进只发生在 `$40D9`/`$40DD` 那一遍）。
    assert_eq!(
        (game.snapshot().difficulty, m.domain_snapshot().difficulty),
        (0, 0),
        "game two ended with difficulty {:?} — this policy moved the ramp, which would move \
         every trajectory pin in this witness",
        (game.snapshot().difficulty, m.domain_snapshot().difficulty)
    );
    let mut frame = cross_the_boundary(
        &mut m, &mut game, &mut latch, &mut state, frame, SEED, &mut NoTap,
    );
    let mut third_exit: Option<(u32, u16)> = None;
    for _ in 0..GAME_THREE_FRAMES {
        if let Some(pc) = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        ) {
            third_exit = Some((frame, pc));
            break;
        }
        frame += 1;
    }
    assert!(
        third_exit.is_none(),
        "game three left MAIN at {third_exit:?} after {} frames — the second crossing put the \
         session somewhere this policy does not expect",
        frame - exit_two - 3,
    );
    assert!(
        !game.snapshot().awaits_key,
        "the twice-restarted session still waits"
    );
    assert!(
        state.touched > 100_000,
        "two whole games touched only {} page bytes — the ride would certify too little to mean",
        state.touched
    );
    println!(
        "seed {SEED:#06x}: game one rode {exit_one} frames, game two rode {} frames to its own \
         game over, game three rode {} frames past the second crossing; touched {} page bytes, \
         net axis over {} boundaries — {net_changed} bytes the board's images differ by, \
         {net_marked} marked as stored",
        exit_two - exit_one - 3,
        frame - exit_two - 3,
        state.touched,
        state.net_boundaries,
        net_changed = state.net_changed_bytes,
        net_marked = state.net_marked_bytes,
    );
}

/// P106a: the 64 bytes of `$0400-$07FF` that no row of `$71A3` covers are
/// **boot residue, not world state** — measured, not assumed.
///
/// The standalone replay ([`crate::domain_standalone_replay_tests`]) hashes the
/// 960 cells the display reads, and this tail was the one part of the text page
/// no axis watched. The claim the ledger needs is not "the domain authors them"
/// (it cannot — [`sabotage_domain::TextPage::off_screen`] stays dark by model
/// choice, since no address the printing routines can form reaches them) but
/// "**nothing ever moves them**": only then does replaying without them lose no
/// per-run information. So the tail is sampled at every boundary — the steer
/// frame, live play here; the death frame, the parked passes and the restart
/// frame through [`cross_the_boundary`], which the four-life ledger rides three
/// times.
#[test]
fn the_text_page_tail_is_residue_that_never_moves() {
    const SEED: u16 = 0x8ACE;
    const RIDE_FRAMES: u32 = 600;
    // The tail while the board is still parked in the attract key loop, before
    // any of this ride's own keys were strobed.
    let title_tail = off_screen_of(&booted_machine_seeded(RIDE_HIGH_SCORE, SEED));
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    let mut rode = 0;
    for frame in 0..RIDE_FRAMES {
        if bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        )
        .is_some()
        {
            break;
        }
        rode += 1;
    }
    assert_eq!(
        rode, RIDE_FRAMES,
        "the ride died at frame {rode}, too short to watch the tail through a life"
    );
    // The first boundary only anchors, so `checked` is one behind the frames rode.
    assert_eq!(
        state.off_screen.checked,
        u64::from(RIDE_FRAMES) - 1,
        "the tail axis watched {} boundaries over {RIDE_FRAMES} frames",
        state.off_screen.checked
    );
    assert_eq!(
        off_screen_of(&m),
        title_tail,
        "the 64 bytes no row covers moved between the attract key loop and frame {RIDE_FRAMES}"
    );
    println!(
        "off-screen tail: {}/{} bytes carry post-boot residue; {} boundaries watched across {RIDE_FRAMES} live frames, zero drift",
        title_tail.iter().filter(|&&byte| byte != 0).count(),
        OFF_SCREEN_BYTES,
        state.off_screen.checked,
    );
}

/// ★【P201a】Where a ride's two trimpots sit, and therefore which door the frame's paddle
/// count comes through.
///
/// Every ride in this ledger — and therefore every stream the machine-free replay reads — held
/// both pots at rest. That is not a style choice: [`SemanticMachine::device_readings`] may name
/// **one** count per frame only because a resting port answers `0` on whichever port the frame
/// reads (a moved port's count belongs to a `read_paddle` **call**, and the restart tail makes two
/// of them against two ports — 【P137a】). The price of that premise is invisible but total: with
/// both counts equal to `0`, nothing downstream can tell a correct port choice from a wrong one,
/// so [`crate::domain_standalone_replay_tests`] could claim "the session answered its own `$42DE`"
/// while the recorded truth was unable to refuse any answer. `domain_host_position_tests`
/// measures the port choice on the **board**; this enum is what lets the same question be asked
/// of a recorded stream.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum Knobs {
    /// Both pots at rest — what every ride in the repo did before 【P201a】, and what
    /// [`SemanticMachine::device_readings`] reads out of the device.
    #[default]
    AtRest,
    /// Both pots parked apart, so the two ports answer **different** counts and the frame's port
    /// is a load-bearing answer rather than a label.
    Parked([f64; 2]),
}

impl Knobs {
    /// The two positions this ride's front end holds. At rest that is `[0.0, 0.0]`, which is why
    /// [`Game::restart_from_press_at_positions`] reduces to the byte-shaped door the resting rides
    /// always used (`[0, 0]` calibration pair, body count `0`).
    pub(crate) fn positions(self) -> [f64; 2] {
        match self {
            Self::AtRest => [0.0, 0.0],
            Self::Parked(position) => position,
        }
    }
}

/// The per-frame furniture a bot ride carries across frames: the text axis, the
/// previous boundary's page, the four-frame context window that [`page_break_report`]
/// reads when a page breaks, and the touched-byte counter.
pub(crate) struct RideState {
    pub(crate) text: TextAxis,
    pub(crate) off_screen: OffScreenAxis,
    pub(crate) previous_page: Vec<u8>,
    recent: std::collections::VecDeque<(Vec<u8>, Vec<u8>)>,
    pub(crate) touched: usize,
    /// 【P118a】Boundaries where the board strobed `$C030` at all, and the total
    /// number of reads, both closed against the frame body's own budget every
    /// frame inside [`bot_ride_frame`]. A census, not a witness: the per-frame
    /// equality is the witness, these numbers tell a reader how loud the ride was.
    pub(crate) spkr_boundaries: u64,
    pub(crate) spkr_reads: u64,
    /// 【P121a】Which policy this ride plays with. [`bot_ride_frame`] asks the
    /// **state** instead of the free [`decide`], so a ride can carry a second
    /// shape through the identical per-frame contract. Every existing ride leaves
    /// it on [`BotPolicy::Cadenced`], which is why all pinned shapes reproduce.
    pub(crate) policy: BotPolicy,
    /// ★【P259a】A **named-by-the-harness** player law that outranks [`Self::policy`] when set.
    ///
    /// [`BotPolicy`] is an enum, and the shapes it names are the shapes the replay family also
    /// plays — adding an arm there would force the standalone replay to re-derive a law it has
    /// no witness for yet. This field is the cheaper door for the question 「这条律挂上逐帧对账
    /// 的骑乘还成不成立」: the ride body asks the state, and a ride that leaves it on `None`
    /// (every ride written before this batch) plays the identical policy through the identical
    /// per-frame contract. ★What it buys is a trajectory the ledger has never reconciled — see
    /// `p259a_the_board_holds_for_the_player_that_aims_at_bombs`.
    pub(crate) law: Option<BotLaw>,
    /// 【P193a】Whether this ride compares the board's per-frame **net page change**
    /// against the session's own [`sabotage_domain::Screen::net_page_changed`].
    /// On for rides whose pages ride byte-identical (opened by
    /// [`start_a_bot_ride`]); a band that parks a perturbed session off the board
    /// every frame answers a different question and leaves this off.
    pub(crate) nets_counted: bool,
    /// 【P193a】Census: byte-compared boundaries with a non-zero net change, and the
    /// summed net bytes across the ride. A census, not a witness — the per-frame
    /// equality is the witness; these numbers say how much page moved through it.
    pub(crate) net_boundaries: u64,
    pub(crate) net_changed_bytes: u64,
    /// 【P194a】Census: summed **marks** — page bytes the session's own write window
    /// says it stored into — over the same boundaries the net census above covers.
    /// Always ≥ [`Self::net_changed_bytes`], and routinely larger: an erase/redraw pair
    /// or a merge landing on the value already there marks bytes the board's two page
    /// images cannot see. The direction with teeth is the other one — board-differing
    /// without a mark — and [`bot_ride_frame`] refuses it per byte, so this number only
    /// tells a reader how much writing went into the page the board never noticed.
    pub(crate) net_marked_bytes: u64,
    /// ★【P201a】Where this ride's trimpots sit. [`bot_ride_frame`] and [`cross_the_boundary`]
    /// ask the **state**, so a ride can carry parked knobs through the identical per-frame
    /// contract; every existing ride leaves it on [`Knobs::AtRest`], which is why all pinned
    /// shapes reproduce byte for byte.
    pub(crate) knobs: Knobs,
    /// ★【P285e】The pcs this ride's frame stepper also stops on inside the frame body, on top
    /// of the frame heads ([`MAIN`]/[`KEYLOOP`]). Empty — every ride written before this batch —
    /// leaves [`bot_ride_frame`] stepping exactly as before; non-empty, the same instructions run
    /// in the same order, but the machine additionally stops on every watched pc and each stop is
    /// recorded in [`Self::watch_hits`] with the X register at the stop. ★The door only pays off
    /// on a **defused** machine (【P166a】: a pc-watch on a fused ride is not a witness — the
    /// fused layer never lets the machine's pc sit on the pcs inside the routines it replaces);
    /// the per-frame contract below keeps running on every frame of such a ride, so a defused
    /// pc-trace ride is held to the same world pins as every fused ride.
    pub(crate) watch_pcs: Vec<u16>,
    /// 【P285e】Census of the in-frame stops made by [`Self::watch_pcs`]:
    /// `(frame, pc, X at the stop)`, in execution order. A census, not a witness — the frames it
    /// names are read against the ledger's own nominated frames.
    pub(crate) watch_hits: Vec<(u32, u16, u8)>,
}

impl RideState {
    pub(crate) fn new(m: &SemanticMachine) -> Self {
        Self {
            text: TextAxis::new(),
            off_screen: OffScreenAxis::new(),
            previous_page: page_of(m),
            recent: std::collections::VecDeque::new(),
            touched: 0,
            spkr_boundaries: 0,
            spkr_reads: 0,
            policy: BotPolicy::default(),
            law: None,
            nets_counted: false,
            net_boundaries: 0,
            net_changed_bytes: 0,
            net_marked_bytes: 0,
            knobs: Knobs::default(),
            watch_pcs: Vec::new(),
            watch_hits: Vec::new(),
        }
    }
}

/// 【P285e】Frame-body stepper for rides that carry a watched-pc set. The same instructions run,
/// in the same order, as [`SemanticMachine::run_frame`], and the frame body ends at the same
/// boundary pc — except that the machine additionally stops on every `pc` in `watch` inside the
/// frame body. Each stop is recorded (`frame`, `pc`, X at the stop) and followed by exactly one
/// instruction, so the same pc cannot stop the ride twice in a row. `run_frame`'s "at least one
/// instruction" contract is honoured by stepping once before the first stop check.
fn ride_frame_body_watched(
    m: &mut SemanticMachine,
    watch: &[u16],
    hits: &mut Vec<(u32, u16, u8)>,
    frame: u32,
) -> u16 {
    m.step();
    let mut stops = 0u64;
    loop {
        let stopped = m.cpu.pc;
        if stopped == MAIN || stopped == KEYLOOP {
            return stopped;
        }
        if watch.contains(&stopped) {
            hits.push((frame, stopped, m.cpu.x));
            stops += 1;
            assert!(
                stops < 100_000,
                "frame {frame}: the frame body stopped on a watched pc {stops} times — a frame \
                 body is an order of magnitude shorter than this cap"
            );
            m.step();
            continue;
        }
        assert!(
            m.run_until(
                |pc| pc == MAIN || pc == KEYLOOP || watch.contains(&pc),
                400_000
            )
            .is_ok(),
            "frame {frame}: the watched frame body outlived its step budget"
        );
    }
}

/// One frame of the bot ride — the body [`board_ride_from_seed`] runs every
/// frame, with the same checks: two readers before the policy acts, the device
/// ports against the latch, the byte-for-byte page, every exported field, the
/// text axis. The one difference: leaving MAIN is **reported** as `Some(pc)`
/// instead of ending the ride, so a caller can keep playing past a death.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bot_ride_frame(
    m: &mut SemanticMachine,
    game: &mut Game,
    latch: &mut Latch,
    history: &mut BotHistory,
    state: &mut RideState,
    frame: u32,
    tap: &mut dyn RideTap,
) -> Option<u16> {
    let domain_view = BotView::from_snapshot(game.snapshot());
    let machine_view = BotView::from_snapshot(&m.domain_snapshot());
    assert_eq!(
        domain_view, machine_view,
        "frame {frame}: the two readers disagree about what the policy is allowed to see"
    );
    // 【P259a】one law, whichever door named it.
    let key = match state.law {
        Some(law) => law(&domain_view, history, latch.frame),
        None => state.policy.decide(&domain_view, history, latch.frame),
    };
    if let Some(key) = key {
        m.key_down(key);
        latch.issue(key);
        game.press_key(key);
    }
    let reading = match state.knobs {
        // Every ride this ledger had before 【P201a】: both pots at rest, so the device itself
        // can name this frame's count.
        Knobs::AtRest => m.device_readings(),
        // ★【P201a】Apart from rest that function may not be asked at all — its `debug_assert`
        // is exactly this case. The count still comes **out of the board**: the port is the one
        // the board's own `$42DE` names for this frame's `read_paddle` call, and 【P137a】
        // measured that this emulator leaves one count per port position in the busy-wait
        // (`domain_host_position_tests` pins [`paddle_count_for_position`] against the bus's own
        // scale). The harness names which port the board is about to read; it does not get to
        // name the answer.
        Knobs::Parked(position) => GunInput {
            keyboard: m.key_latch_byte(),
            paddle_count: paddle_count_for_position(
                position[usize::from(m.domain_snapshot().paddle_num)],
            ),
            paddle_buttons: [m.bus.button[0], m.bus.button[1]],
        },
    };
    match state.knobs {
        Knobs::AtRest => assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        ),
        // The latch models `$C000`, not the paddle window — that split is 【P178a】's, and away
        // from rest it becomes load-bearing: `Latch::input` has no count to offer, so the
        // keyboard/button halves are compared here and the count is settled against the session
        // below instead.
        Knobs::Parked(_) => assert_eq!(
            (reading.keyboard, reading.paddle_buttons),
            (latch.input().keyboard, latch.input().paddle_buttons),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        ),
    }
    // ★【P201a】One more question, asked **before** the frame runs: which port is this frame
    // going to read? Each side answers for itself, and at rest the answer is free (`0` either
    // way) — which is exactly why nobody asked it until the knobs came apart.
    let board_num = m.domain_snapshot().paddle_num;
    let session_num = game.snapshot().paddle_num;
    assert_eq!(
        session_num, board_num,
        "frame {frame}: the session is about to read port {session_num} while the board's \
         `$42DE` names port {board_num} — whoever is wrong here is wrong about this frame's count",
    );
    let ran = match state.knobs {
        Knobs::AtRest => game.tick(reading.paddle_count, reading.paddle_buttons),
        // Away from rest the session is **asked**: `tick_positions` reads the session's own
        // `$42DE` for the port and turns that port's position into the count, so no count,
        // window or port index crosses from the harness into the session.
        Knobs::Parked(position) => game.tick_positions(position, false),
    };
    assert_eq!(
        ran.paddle_count, reading.paddle_count,
        "frame {frame}: the session derived count {} for the port its own `$42DE` named \
         ({session_num}), where the board's port {board_num} answered {}",
        ran.paddle_count, reading.paddle_count,
    );
    assert_eq!(
        ran.keyboard, reading.keyboard,
        "frame {frame}: the session's own latch answered {:#04x} where the board's $C000 held \
         {:#04x} — one side spent or set its strobe at a moment the other does not",
        ran.keyboard, reading.keyboard
    );
    let input = ran;
    // ★【P289a】The reseat cycle's decline report (【P227b】's city-edge escape
    // or the stop-row debt) joins the per-frame contract at the same boundary as
    // the speaker axis below, so **every** ride in this crate — the seed
    // families, the rides that cross a death and a restart, and the stream the
    // machine-free replay records — refuses a declined frame instead of quietly
    // riding through one. The domain stopped panicking when its `$5981`/`$599F`
    // scan walks off the 40-column board (P225a showed that state is reachable on
    // a board `init_game` paints) and when a dug column's height leaves the
    // 16-entry stop-row table (P230a measured the bytes that follow it); it
    // declines the frame and reports it. A report here means this diff has just
    // stepped outside the model, and the board keeps its own company from that
    // frame on — P227a measured which of its own bytes that read digs, and that
    // the next game then loads the byte back.
    assert_eq!(
        game.reseat_report(),
        None,
        "frame {frame}: the reseat cycle declined the frame — the scan left the city \
         or the dug height left the stop-row table; from here the page this diff \
         compares is not a page the model is painting"
    );
    assert_eq!(
        game.para_landing_debt(),
        None,
        "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables; \
         from here the para records are not records the model resolved"
    );
    latch.advance();
    let spkr_before = m.bus.spkr;
    let pc = if state.watch_pcs.is_empty() {
        m.run_frame(400_000)
    } else {
        ride_frame_body_watched(m, &state.watch_pcs, &mut state.watch_hits, frame)
    };
    m.key_up();
    if pc != MAIN {
        // A frame that leaves `MAIN` answers to no frame-body claim — the speaker axis
        // excludes it above, and so does the net axis (【P193a】). It still moves the
        // board's page, and 【P193a】's number is a **one-frame** difference, so the
        // cursor has to follow the boundary here: leaving it on the last in-`MAIN` image
        // would hand the next frame a difference spanning the death, the parked passes
        // and the restart as well.
        state.previous_page = page_of(m);
        tap.bot_frame(input, None);
        return Some(pc);
    }
    // 【P118a】The speaker axis, now **inside** the ride contract. P114a closed
    // this equality on one ride (`the_board_ride_holds_through_the_whole_game`);
    // everything riding through this body — the seed families, the rides that
    // cross a death and a restart, and the stream the machine-free replay
    // records — was riding without it. The frame body has three strobe sources
    // (`$4138` call A, the `$6360` rotor delay inside the `$628A` flier pass,
    // `$4280` call B); `Game::frame_sound` is the domain's own budget for all
    // three, so a frame that left `MAIN` is excluded above, before this line.
    let spkr_delta = m.bus.spkr - spkr_before;
    let predicted = game
        .frame_sound()
        .expect("Game::tick ran a frame body, so the frame has a speaker axis")
        .spkr_reads();
    assert_eq!(
        spkr_delta,
        predicted,
        "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` \
         while the frame body predicted {predicted} ({:?})",
        game.frame_sound(),
    );
    state.spkr_boundaries += u64::from(spkr_delta > 0);
    state.spkr_reads += spkr_delta;
    let page = page_of(m);
    state.touched += state
        .previous_page
        .iter()
        .zip(page.iter())
        .filter(|(before, now)| *before != *now)
        .count();
    state.text.boundary(game, m, &format!("frame {frame}"));
    state.off_screen.boundary(m, &format!("frame {frame}"));
    let domain_page = game.page().page();
    state.recent.push_back((domain_page.to_vec(), page.clone()));
    while state.recent.len() > 4 {
        state.recent.pop_front();
    }
    let diff: Vec<(usize, u8, u8)> = domain_page
        .iter()
        .enumerate()
        .filter(|(index, byte)| **byte != page[*index])
        .map(|(index, byte)| (0x2000 + index, *byte, page[index]))
        .collect();
    // ★【P193a】the net-page axis, per frame: the board answers "how many bytes did
    // the page **end** different" — byte-by-byte between its two images, the only
    // page quantity it can answer with no write stream — and the session answers the
    // same question from its own frame window (`Screen::net_page_changed`: stored at
    // least once this frame, final value different). Two independent measures of one
    // number; a missed store primitive or a window opened at the wrong instant moves
    // one side only. The recorded stream carries the **board's** number.
    // ★【P194a】the **per-byte** form of that claim, and it runs on every ride whose
    // pages byte-check (the assertion above this line proves they do), not only on the
    // rides carrying the aggregate below. The board can only ever say "this byte differs
    // between my two images"; whenever it says so, the session has to be able to answer
    // "a store landed here this frame". Count equality is one number per frame, so a
    // missed mark can hide behind a spurious one inside the same frame; this cannot, and
    // it names the address. Cost: one bit test per differing byte, a few dozen a frame.
    let mut net_changed = 0usize;
    for (offset, (before, now)) in state.previous_page.iter().zip(page.iter()).enumerate() {
        if before == now {
            continue;
        }
        net_changed += 1;
        assert!(
            game.page().net_marked_at(offset),
            "frame {frame}: the page byte ${addr:04X} differs between the board's two \
             images ({before:#04X} -> {now:#04X}) while this frame's write window holds no \
             mark on it — a store primitive that did not record itself, or a window anchored \
             past it",
            addr = usize::from(sabotage_domain::HIRES_PAGE_BASE) + offset,
        );
    }
    if state.nets_counted {
        let predicted_net = game.page().net_page_changed();
        assert_eq!(
            predicted_net, net_changed,
            "frame {frame}: the board's page net changed {net_changed} bytes while the \
             session's own frame window counts {predicted_net} — one frame, two page images \
             and a write window should say one number",
        );
    }
    state.net_boundaries += u64::from(net_changed > 0);
    state.net_changed_bytes += net_changed as u64;
    if state.nets_counted {
        state.net_marked_bytes += game.page().net_marked_bytes() as u64;
    }
    tap.bot_frame(
        input,
        Some(FrameTruth {
            page: &page,
            sound: sound_of(&m.domain_snapshot()),
            spkr_reads: spkr_delta,
            net_changed,
        }),
    );
    state.previous_page = page;
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "frame {frame}: the fields broke: {diffs:?}"
    );
    assert!(
        diff.is_empty(),
        "frame {frame}: the page broke by {} bytes: {}",
        diff.len(),
        page_break_report(domain_page, &diff, &state.recent, game.snapshot()),
    );
    None
}

/// 【P120a】The text axis has teeth, and they bite on a **cell**.
///
/// The ledger now claims every one of its text boundaries closed as a two-sided
/// prediction (`four_lives_then_replay` asserts `pageless == 0`), and a claim of that
/// shape is worth exactly what its failure looks like. So this witness puts the one
/// machine event the axis is meant to catch onto a live ride — the board changing a
/// displayed text cell that the domain's model says nobody touches while a life plays
/// (`domain_text_author_tests` censuses those stores at zero, P83a) — and asks two
/// things of [`TextAxis::boundary`]:
///
/// * it must **reject** the boundary, on the frame it happened rather than at the
///   end of the ride, because the axis is a per-boundary comparison;
/// * it must say **which cell**, since "the pages differ" over a 960-byte image is
///   not information a reader can act on.
///
/// Then it puts the byte back and asks the axis to close the same boundary quietly,
/// which is the half that keeps a permanently-red axis from passing as a witness.
///
/// What this does **not** prove: that the machine ever does this. It does the other
/// direction — the model says it will notice if it does.
#[test]
fn the_text_axis_names_the_cell_the_board_moved() {
    const SEED: u16 = 0x8ACE;
    const RIDE_FRAMES: u32 = 120;
    /// A cell the title printout authors, so the session holds a specific byte there
    /// and a one-bit change cannot land on the predicted value by accident.
    const ROW: u8 = 3;
    const COLUMN: u8 = 7;

    /// Run `probe`, returning its panic message. The panic hook is parked so the
    /// expected failure does not spray a backtrace through the test log.
    fn panic_message(probe: impl FnOnce() + std::panic::UnwindSafe) -> Option<String> {
        std::panic::catch_unwind(probe)
            .err()
            .and_then(|payload| payload.downcast_ref::<String>().cloned())
    }

    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    for frame in 0..RIDE_FRAMES {
        if bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        )
        .is_some()
        {
            panic!("the ride died at frame {frame}, too short to poke a live text cell");
        }
    }
    assert_eq!(
        state.text.pageless, 0,
        "the ride closed {} boundaries with no printout, so this witness would be \
         testing the one-sided shape",
        state.text.pageless
    );
    let predicted = game
        .text()
        .expect("a ride that opened its own game always has a printout")
        .displayed();
    let cell = usize::from(ROW) * usize::from(TEXT_COLS) + usize::from(COLUMN);
    assert_ne!(
        predicted[cell], 0,
        "row {ROW} column {COLUMN} is dark in the printout, so a poke there proves nothing"
    );

    let addr = text_line_addr(ROW) + u16::from(COLUMN);
    let before = m.peek(addr);
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    m.poke(addr, before ^ 0x20);
    let tampered = panic_message(std::panic::AssertUnwindSafe(|| {
        state
            .text
            .boundary(&game, &m, "seed 0x8ACE: witness ride, tampered cell")
    }));
    m.poke(addr, before);
    let restored = panic_message(std::panic::AssertUnwindSafe(|| {
        state
            .text
            .boundary(&game, &m, "seed 0x8ACE: witness ride, byte restored")
    }));
    std::panic::set_hook(previous_hook);

    let message = tampered.expect("a poked text cell closed the boundary unnoticed");
    assert!(
        message.contains("the printout left"),
        "the failure did not come from the prediction half of the axis: {message}"
    );
    assert!(
        message.contains(&format!("row {ROW} column {COLUMN}")),
        "the failure did not name the cell: {message}"
    );
    assert!(
        message.contains(&format!("{:02X}", predicted[cell])),
        "the failure did not show what the session predicted: {message}"
    );
    assert!(
        restored.is_none(),
        "the axis stayed red after the byte went back, so it was not watching the poke: \
         {}",
        restored.expect("a panic payload that is not a String")
    );
    println!(
        "text teeth: one bit at {} (row {ROW} column {COLUMN}) rejected on the frame it \
         happened, naming the cell; the same boundary closed clean once the byte went back",
        addr
    );
}

/// ★【P227a】A whole three-life game never lets a reseat scan **leave the city**.
///
/// 【P225a】proved the off-city exit is reachable from a legal board state, and
/// [`crate::domain_ground_band_tests::a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor`]
/// measured what the machine does there. Neither said how often play gets there. This rides the
/// flagship seed across two restart boundaries under the full ride contract and reads the two
/// bytes an escape has to write — [`crate::ram_map::GROUND_PAST_END`] on the right,
/// [`crate::ram_map::GROUND_WRAPPED_DIG`] on the left — at every frame boundary, plus the
/// walker's own column.
///
/// The answer, measured: **neither byte moves in 12,144 frames of three lives**, while the
/// walker is on the board for **9,970** of them and its column reaches 29 — so the scan ran
/// many hundreds of times and never once stepped off the table. That is what makes the domain's
/// past-the-edge model a **corner** rather than a hole in the ride, and it is the number the
/// queued model (P227b) has to keep true while it changes the shape of that corner.
///
/// ★What this does **not** prove: it is one seed and one policy, not a proof of impossibility —
/// the precondition 【P225a】 found is a city whose columns between the edge and the centre are
/// every one lower than its centre-ward neighbour, and nothing here says no legal game reaches
/// that. It bounds the claim; it does not close it.
#[test]
fn the_whole_game_keeps_every_reseat_scan_inside_the_city() {
    use crate::ram_map::{GROUND_PAST_END, GROUND_WRAPPED_DIG, PARWALK_X_HI};
    const SEED: u16 = 0x8ACE;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    let ramp_head = m.peek(GROUND_PAST_END);
    let wrapped_dig = m.peek(GROUND_WRAPPED_DIG);
    let mut min_ramp_head = ramp_head;
    let mut min_wrapped_dig = wrapped_dig;
    let mut widest_walk_column = 0u8;
    let mut walk_frames = 0u32;
    let mut ride = |m: &mut SemanticMachine,
                    game: &mut Game,
                    latch: &mut Latch,
                    history: &mut BotHistory,
                    state: &mut RideState,
                    from: u32|
     -> u32 {
        let mut frame = from;
        loop {
            if bot_ride_frame(m, game, latch, history, state, frame, &mut NoTap).is_some() {
                return frame;
            }
            min_ramp_head = min_ramp_head.min(m.peek(GROUND_PAST_END));
            min_wrapped_dig = min_wrapped_dig.min(m.peek(GROUND_WRAPPED_DIG));
            let column = m.peek(PARWALK_X_HI);
            widest_walk_column = widest_walk_column.max(column);
            if column != 0 {
                walk_frames += 1;
            }
            frame += 1;
        }
    };
    let death_one = ride(&mut m, &mut game, &mut latch, &mut history, &mut state, 0);
    let after = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        death_one + 1,
        SEED,
        &mut NoTap,
    );
    let death_two = ride(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        after,
    );
    let after = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        death_two + 1,
        SEED,
        &mut NoTap,
    );
    let game_over = ride(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        after,
    );
    assert!(
        min_ramp_head == ramp_head,
        "★a reseat scan left the city's right edge: the ramp head moved to {min_ramp_head:#04x} \
         from its loaded {ramp_head:#04x}, which would also hand the next game a lower \
         para-drop threshold"
    );
    assert!(
        min_wrapped_dig == wrapped_dig,
        "★a reseat scan left the city's left edge: the program byte past column 0 was dug to \
         {min_wrapped_dig:#04x} from {wrapped_dig:#04x}"
    );
    assert!(
        (widest_walk_column as usize) < sabotage_domain::GROUND_COLUMNS,
        "the walk sat on column {widest_walk_column}, past the 40-column table"
    );
    // ★Non-vacuity: a ride that never started a walk would pass both byte asserts for free.
    assert!(
        walk_frames > 5_000,
        "the ride only put the walker on the board for {walk_frames} of {} frames — too few \
         reseats for the two asserts above to have measured anything",
        game_over + 1
    );
    assert!(
        game_over > 10_000,
        "the ride ended after {game_over} frames, which is not a whole game"
    );
}

/// 【P270a】难度台阶的一次观测：`(帧号, 旧值, 新值)` 加上台阶那一帧读到的三枚后果。
///
/// ★三枚后果不是装饰：域侧「难度自增」那一遍（`updates.rs` 的 `$40DD` late entry）在
/// **同一帧头**里把 `$42ED`/`$42EE` 两枚阈值按新难度重载，而 `$42DB` 那枚投弹预算属于
/// 波次翻转（`$4113`），口径不同——把它一起记下来，才看得出它跟不跟这一遍同帧。
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct DifficultyStep {
    frame: u32,
    from: u8,
    to: u8,
    para_drop_threshold: u8,
    flier_create_threshold: u8,
    bomb_drop_counter: u8,
}

/// 【P271a】一次**炸弹机重置**（`$40C9`）的观测。
///
/// ★为什么这枚观测能从公开字节里导出来，而不是靠测试自己记账：
/// [`DomainSnapshot::bomber_mode`]（`$42DA`）在帧体内只有一个写者——波次推进 `$4118-$411D` 在
/// 波次走到 6 时把它置 `100`——外加**一处**清除 `$40C9`，再加 warm init 的置零（这三条就是
/// [`Game::park_bomber_phase`] 的在册口径），没有任何规则按帧递减它。所以**帧边界**上「非零 → 0」
/// 那一次翻转只能是 `$40C9` 那一遍；`bomb_drop_counter` 再读一次 0，把 `$40BF` 那道门也一起验掉。
///
/// 这一步是门槛③**换问法**的地方：难度 `$42E0` 唯一的写者正是这一遍的后半 `$40D9/$40DD`，而一次
/// 重置只进一级 ⇒「难度真到过 2 吗」等价于「**有没有一条玩家律活得过两次重置**」。前者是个读数，
/// 后者是一个能被骑乘拒绝的问题。
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct BomberReset {
    /// 第一帧**开头**读到 0 的那一帧。★口径同 [`DifficultyStep::frame`]：翻转落在那一帧的
    /// **前一帧**帧头里，帧号标的是「第一次看得见它的那次读数」。
    frame: u32,
    /// 上一帧边界读到的难度
    difficulty_before: u8,
    /// 这一遍跑完后的难度：步进过 ⇒ 前一值 +1；难度 5 那一遍 `$40D9` 跳过自增 ⇒ 两值相等
    difficulty_after: u8,
    /// 重置那一帧读到的投弹预算 `$42DB`。★必须是 0：`$40BF` 那道门在预算非零时**跳过**重置与
    /// 步进，读到非零就说明这次翻转不是 `$40C9`，尺子读错了东西
    bomb_drop_counter: u8,
    /// 同一遍帧头后半段（`$40F0` 模式计数 / `$4113` 波次翻转）跑完后的波次 `$42EF`。
    /// ★现采（【P271a】十条轨迹上那几枚重置）**全部读到 0**：重置自己把波次写 0，而那一遍后面
    /// 的 `$40F0` 每三帧才 `INC` 一次，同一遍赶不上涨。把它记下来是为了**别**把 0 当成
    /// 「波次没被清」的反证——它恰恰是重置跑过的样子
    wave_after: u8,
}

/// 【P271a】一次「非零 → 0」但**预算非零**的翻转：那不是 `$40C9`——`$40BF` 那道门要求预算为
/// 0 才会走到重置——而是三处写者里的另一条：**warm init 的置零**。现采里它只可能出现在跨重开
/// 那一帧（上一局死时 `$42DA` 还挂着 `100`）。★单独记一笔而不是塞进 [`BomberReset`]，是为了
/// 让「重置了几次」这句话只数真重置，同时**不静默吞掉**任何一次翻转。
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct StrayClear {
    frame: u32,
    /// 翻转前读到的 `$42DA`（现采：`0x64`）
    bomber_mode_before: u8,
    /// 翻转这一帧读到的 `$42DB`——非零是它被判成杂翻的理由
    bomb_drop_counter: u8,
}

/// 【P271a】一条 ride 的**相位尺**：难度台阶（[`DifficultyStep`]）＋炸弹机重置（[`BomberReset`]）。
/// 两枚读数同属「每帧**开头**读公开字节」，共用同一份上一帧边界的记忆，所以放在一把尺上。
///
/// [`ride_to_death`] 收这一把尺而不是只收 `Vec<DifficultyStep>`，是为了让逐帧契约**只有一条**
/// 骑乘循环：给读数加一维不必再抄一份循环——那正是【P256a】抽 `variant_key` 时要避免的形状。
#[derive(Debug)]
struct RampLog {
    steps: Vec<DifficultyStep>,
    resets: Vec<BomberReset>,
    /// 见 [`StrayClear`]：翻到了 0 但预算非零的那些次，一条都不漏
    strays: Vec<StrayClear>,
    /// 上一帧边界读到的 `$42DA`——「非零 → 0」里「非零」那一半
    previous_bomber_mode: u8,
    /// 上一帧边界读到的 `$42E0`，重置那一帧的 `difficulty_before` 就是它
    previous_difficulty: u8,
}

impl RampLog {
    /// 用一局**开局**的快照起尺：那时 `$42DA`/`$42E0` 都是 warm init 的零，尺子从「炸弹机从未
    /// 武装」开始数，因此第一枚重置必然是真重置而不是「尺子接上时已经晚」。
    fn at_opening(session: &DomainSnapshot) -> Self {
        Self {
            steps: Vec::new(),
            resets: Vec::new(),
            strays: Vec::new(),
            previous_bomber_mode: session.bomber_mode,
            previous_difficulty: session.difficulty,
        }
    }

    /// 棋盘骑乘的逐帧读数：先要两个读数器对 `$42DA` 也各读各的一致，再记账。返回当前难度。
    /// ★[`bot_ride_frame`] 末尾的逐帧字段尺本来就比全部导出字段——这里这一条断言不是补尺子，
    /// 是让**本函数自己的读数**不依赖调用顺序：谁把尺接歪了当场报，而不是记下一枚假重置。
    fn observe_board(&mut self, m: &SemanticMachine, game: &Game, frame: u32) -> u8 {
        let board = m.domain_snapshot();
        let session = game.snapshot();
        assert_eq!(
            session.bomber_mode, board.bomber_mode,
            "frame {frame}: 炸弹机相位这一枚字段两个读数器不一致——域侧 {:#04x}，棋盘侧 {:#04x}",
            session.bomber_mode, board.bomber_mode
        );
        let difficulty = note_difficulty(m, game, frame, &mut self.steps);
        self.note_phase(session, frame, difficulty);
        difficulty
    }

    /// 纯域内骑乘的逐帧读数：没有棋盘侧可比，其余同一套。★便宜一个数量级，所以普查走这条腿；
    /// 「纯域内那条命与棋盘同帧」在【P259a】的行 21 上钉过，赢了才搬上棋盘。
    fn observe_session(&mut self, session: &DomainSnapshot, frame: u32) -> u8 {
        let difficulty = record_difficulty(session, frame, &mut self.steps);
        self.note_phase(session, frame, difficulty);
        difficulty
    }

    /// 「非零 → 0」的推导＋把这一帧的两枚公开字节存成下一帧的「上一帧」。
    fn note_phase(&mut self, session: &DomainSnapshot, frame: u32, difficulty: u8) {
        if self.previous_bomber_mode != 0 && session.bomber_mode == 0 {
            if session.bomb_drop_counter == 0 {
                self.resets.push(BomberReset {
                    frame,
                    difficulty_before: self.previous_difficulty,
                    difficulty_after: difficulty,
                    bomb_drop_counter: session.bomb_drop_counter,
                    wave_after: session.wave_counter,
                });
            } else {
                self.strays.push(StrayClear {
                    frame,
                    bomber_mode_before: self.previous_bomber_mode,
                    bomb_drop_counter: session.bomb_drop_counter,
                });
            }
        }
        self.previous_bomber_mode = session.bomber_mode;
        self.previous_difficulty = difficulty;
    }
}

/// 【P270a】在每帧**开头**读一次难度：两个读数器各读各的，谁不一致就当场报，
/// 一致则把变化记成 [`DifficultyStep`] 并返回当前值。
///
/// ★逐帧两侧相等本身不是这里新增的主张——[`bot_ride_frame`] 末尾的 [`diff_fields`]
/// 已经把难度连同两枚阈值、投弹预算一起放在尺上。这里只补一个可达性读数：
/// **这条玩家轨迹上真的出现过那个值吗**。
fn note_difficulty(
    m: &SemanticMachine,
    game: &Game,
    frame: u32,
    steps: &mut Vec<DifficultyStep>,
) -> u8 {
    let board = m.domain_snapshot();
    let session = game.snapshot();
    assert_eq!(
        session.difficulty, board.difficulty,
        "frame {frame}: 难度这一枚字段两个读数器不一致——域侧 {}，棋盘侧 {}",
        session.difficulty, board.difficulty
    );
    record_difficulty(session, frame, steps)
}

/// [`note_difficulty`] 的「只记账」那一半：给定一侧快照，把难度的变化记成一枚
/// [`DifficultyStep`] 并返回当前值。★拆出来是为了纯域内普查（[`domain_life_ramp`]）能走
/// **同一套**台阶口径，而不是另抄一份「上次读到几」的逻辑——两份 base 推导迟早漂移。
fn record_difficulty(session: &DomainSnapshot, frame: u32, steps: &mut Vec<DifficultyStep>) -> u8 {
    let base = steps.last().map_or(0, |step| step.to);
    if session.difficulty != base {
        steps.push(DifficultyStep {
            frame,
            from: base,
            to: session.difficulty,
            para_drop_threshold: session.para_drop_threshold,
            flier_create_threshold: session.flier_create_threshold,
            bomb_drop_counter: session.bomb_drop_counter,
        });
    }
    session.difficulty
}

/// [`bot_life_to_death`] 加上 [`RampLog`] 的取样版：同一套 [`bot_ride_frame`] 逐帧契约，
/// 只在每帧开头多读一次相位尺（难度台阶＋炸弹机重置）。返回 `(死亡帧, 死亡帧 + 1)`。
///
/// 收 [`start_a_bot_ride`] 原样返回的五件套，不拆成五个参数——拆了就要为参数个数向
/// clippy 讨 `allow`，而那条常令不许。
fn ride_to_death(
    ride: &mut (SemanticMachine, Game, Latch, BotHistory, RideState),
    mut frame: u32,
    seed: u16,
    cap: u32,
    log: &mut RampLog,
) -> (u32, u32) {
    let (m, game, latch, history, state) = ride;
    loop {
        log.observe_board(m, game, frame);
        match bot_ride_frame(m, game, latch, history, state, frame, &mut NoTap) {
            None => {
                frame += 1;
                assert!(
                    frame < cap,
                    "seed {seed:#06x}: the bot never died within {cap} frames"
                );
            }
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "seed {seed:#06x} frame {frame}: left MAIN to {pc:#06X}, not the key loop"
                );
                return (frame, frame + 1);
            }
        }
    }
}

/// 【P270a】玩家证人：难度这一枚字节是**玩家自己的战果**推上去的，不是谁喂进去的。
///
/// ★现采形状（seed 0，送墨表第 21 行——先打最低那枚可达炸弹）：整条命 5,491 帧，两侧
/// 逐帧对账（[`bot_ride_frame`]：两个读数器 / 设备口 / 8192 字节页面 / 39 枚导出字段 /
/// 文本 960 格 / 净页面与 spkr 结账），难度**只动一次**：
/// `0 → 1`，落在 **5,343** 帧，之后到死没有第二次。
///
/// ★台阶那一帧读到的三枚后果一并钉住，它们把「步进」和它的**前提**接在一起：
/// * `$42ED` 伞兵阈值 = [`sabotage_domain::rules::PARA_THRESHOLDS`] 的第 1 项、
///   `$42EE` 飞艇阈值 = [`sabotage_domain::rules::FLIER_THRESHOLDS`] 的第 1 项——★不是
///   抄来的数，是从表按新难度取的，所以这条证人同时是「重载读的是**新**难度」的证人；
/// * `$42DB` 投弹预算 = **0**。这正是域里那条门：预算非零就跳过重置（也就跳过步进），
///   所以步进第一次落地的那一刻，预算必然是空的。★它属于波次翻转（`$4113`）那一遍，
///   不由这一遍重载——把它记下来就是为了说清这一点，而不是把它当成同一帧的礼物。
///
/// 这条证人**没有**证明的：难度能到 2。四条玩家轨迹（出厂律两条＋送墨表 21／22 行，见
/// [`p270a_probe_where_the_difficulty_steps`]）里难度都只进一级，而且**重开不结转**——
/// 重开帧两侧都读回 0（已钉在
/// [`the_firing_bot_rides_the_second_game_to_its_own_game_over`]）。要 ≥2 得先有一条活得
/// 过两次炸弹机重置的玩家律，那是策略工的活。
#[test]
fn p270a_the_player_who_shoots_bombs_down_moves_the_difficulty_byte() {
    const SEED: u16 = 0;
    /// 这条命与 [`p259a_the_board_holds_for_the_player_that_aims_at_bombs`] 同一条轨迹；
    /// 难度台阶落在death 前 148 帧。
    const DEATH: u32 = 5_491;
    const STEP_FRAME: u32 = 5_343;
    let mut ride = start_a_bot_ride(SEED);
    ride.4.law = Some(aim_at_the_lowest_bomb);
    let mut log = RampLog::at_opening(ride.1.snapshot());
    let (death, _) = ride_to_death(&mut ride, 0, SEED, 12_000, &mut log);
    assert_eq!(
        death, DEATH,
        "the aimed ride died at {death}, not the pinned {DEATH} — the trajectory this batch's \
         difficulty pin was measured on moved"
    );
    assert_eq!(
        log.steps,
        [DifficultyStep {
            frame: STEP_FRAME,
            from: 0,
            to: 1,
            para_drop_threshold: sabotage_domain::rules::PARA_THRESHOLDS[1],
            flier_create_threshold: sabotage_domain::rules::FLIER_THRESHOLDS[1],
            bomb_drop_counter: 0,
        }],
        "★难度台阶不是「5,343 帧一枚 0→1 且两枚阈值按新难度重载、预算为空」那个形状：{:?}",
        log.steps
    );
    println!(
        "p270a 玩家证人：death {death}｜难度台阶 {:?}｜炸弹机重置 {:?}",
        log.steps, log.resets
    );
}

/// 【P270a】探针：难度这条读数（`$42E0`）在玩家骑乘上**自然**走到几、在哪一帧步进。
///
/// 为什么先当探针不当证人：门槛③要的证人形状是「难度真的到过那个值，且那一段是玩家
/// 在位、逐帧两侧对账的」。而现采的难度证人全是**喂桩单帧**——`domain_frame_head_tests`
/// 直接摆 `Board{difficulty:2/3/5}` 再 `poke` 一字节对拍一帧。单帧对拍证明「给定难度时
/// 规则对」，证不了「这条玩家轨迹上会出现那个难度」。
///
/// ★现采读数（本批跑出来的四条轨迹，全部逐帧两侧对账）：
/// * 出厂律（扇形扫瞄＋定节拍）seed `0x8ACE`：death 2,426，难度**全程 0**；
/// * 同一条命跨一次重开、第二局骑到自己的 game over（death 7,729）：重开帧读到 **0**，
///   整个第二局仍然**全程 0**；
/// * 送墨表第 21 行（seed 0）：death 5,491，台阶 `0 → 1`，落在 **5,343**；
/// * 送墨表第 22 行（seed 0）：第一局 death 10,210，台阶 `0 → 1` 落在 **5,091**；跨一次
///   重开后读到 **0**，第二局（death 15,405）里再进一次 `0 → 1`（**15,389**）。
///
/// ★两条结论，都不是「难度到 2」：
/// 1. **重开不结转难度**——`RESTART_LATE_ENTRY_X` 那条「难度 ← X + 1」在重开时 X 是
///    `$FF`，两边一起回到 0；此前台账里「每跨一次重开难度 +1」的猜测被这条轨迹否掉；
/// 2. 四条轨迹上难度都只进**一级**——步进只发生在炸弹机重置那一遍，而玩家命里那一次
///    重置来得很晚（5,091／5,343 帧），下一次到死都没等到。
///
/// 所以门槛③里「难度 ≥2 的玩家证人」按现采口径是**走不到的**，要它就得先有一条能活过
/// 两次炸弹机重置的玩家律（那是策略工的活，不是规则缺口）。本批把「自然步进 0→1」与
/// 「重开清零」这两条先钉成证人。
#[test]
#[ignore = "P270a 探针：四条骑乘的难度轨迹，成本高于一条 CI 证人"]
fn p270a_probe_where_the_difficulty_steps() {
    const SEED: u16 = 0x8ACE;

    // ① 出厂律：一条命到死，全程逐帧记难度台阶。
    let mut ride = start_a_bot_ride(SEED);
    let mut log = RampLog::at_opening(ride.1.snapshot());
    let (death_one, frame) = ride_to_death(&mut ride, 0, SEED, 12_000, &mut log);
    println!(
        "p270a 出厂律：death {death_one}｜难度台阶 {:?}｜重置 {:?}｜杂翻 {:?}",
        log.steps, log.resets, log.strays
    );

    // ② 跨一次重开：重开帧之后难度是几（这条轨迹第一次真走到那里）。
    let before = ride.1.snapshot().difficulty;
    let frame = cross_the_boundary(
        &mut ride.0,
        &mut ride.1,
        &mut ride.2,
        &mut ride.4,
        frame,
        SEED,
        &mut NoTap,
    );
    let after_restart = log.observe_board(&ride.0, &ride.1, frame);
    println!("p270a 重开：{before} -> {after_restart}（重开后首帧 {frame}）");

    // 第二局骑到自己的 game over，看难度还能不能再进一级。
    let second_start = log.steps.len();
    let second_resets = log.resets.len();
    let (death_two, _) = ride_to_death(&mut ride, frame, SEED, 40_000, &mut log);
    let second_steps: Vec<DifficultyStep> = log.steps[second_start..].to_vec();
    let second_resets: Vec<BomberReset> = log.resets[second_resets..].to_vec();
    println!(
        "p270a 第二局：death {death_two}｜这一局内的台阶 {second_steps:?}｜这一局内的重置 \
         {second_resets:?}｜重开后立刻读到 {after_restart}"
    );
    println!("p270a 出厂律整条 ride 的杂翻 {:?}", log.strays);

    // ③ 送墨表第 21 行（那条 5,491 帧的命）。
    let mut aimed_ride = start_a_bot_ride(0);
    aimed_ride.4.law = Some(aim_at_the_lowest_bomb);
    let mut aimed = RampLog::at_opening(aimed_ride.1.snapshot());
    let (death_aimed, _) = ride_to_death(&mut aimed_ride, 0, 0, 12_000, &mut aimed);
    println!(
        "p270a 行 21：death {death_aimed}｜难度台阶 {:?}｜重置 {:?}",
        aimed.steps, aimed.resets
    );

    // ④ 送墨表第 22 行（那条 10,210 帧的命）：一条命里进几级，跨一次重开后又读到几。
    let mut gated = start_a_bot_ride(0);
    gated.4.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let mut gated_steps = RampLog::at_opening(gated.1.snapshot());
    let (death_gated, frame) = ride_to_death(&mut gated, 0, 0, 14_000, &mut gated_steps);
    println!(
        "p270a 行 22 第一局：death {death_gated}｜难度台阶 {:?}｜重置 {:?}",
        gated_steps.steps, gated_steps.resets
    );
    let frame = cross_the_boundary(
        &mut gated.0,
        &mut gated.1,
        &mut gated.2,
        &mut gated.4,
        frame,
        0,
        &mut NoTap,
    );
    let opened = gated_steps.observe_board(&gated.0, &gated.1, frame);
    let mark = gated_steps.steps.len();
    let mark_resets = gated_steps.resets.len();
    let (death_second, _) = ride_to_death(&mut gated, frame, 0, 40_000, &mut gated_steps);
    let more: Vec<DifficultyStep> = gated_steps.steps[mark..].to_vec();
    let more_resets: Vec<BomberReset> = gated_steps.resets[mark_resets..].to_vec();
    println!(
        "p270a 行 22 第二局：重开后首帧 {frame} 读到 {opened}｜death {death_second}｜局内台阶 \
         {more:?}｜局内重置 {more_resets:?}"
    );
    println!(
        "p270a 行 22 整条 ride 的重置 {:?}｜杂翻 {:?}",
        gated_steps.resets, gated_steps.strays
    );
}

/// 【P271a】纯域内的一条命 ＋ 相位尺：与 [`bot_ride_variant`] **同一套**按帧形状（同一个开局门
/// [`domain_opening_seeded`]、同一个闩、同样 `tick(0, [false, false])`、同样以 `awaits_key` 判死），
/// 只在每帧**开头**多读一次 [`RampLog`]。
///
/// ★为什么普查走这条便宜的腿而不动不动上棋盘：纯域内那条命的死亡帧与棋盘骑乘**同帧**——
/// 【P259a】在行 21 上把这一点钉成过证人（`death == 5_491` 两侧同帧）。所以「哪条律能活到
/// 第二次重置」这种**要试很多条轨迹**的问题先在域内问，赢的那条再搬上 [`bot_ride_frame`] 的
/// 全套逐帧契约。返回 `None` 表示到 `cap` 还没死（cap 是防挂护栏，不是玩法规则）。
fn domain_life_ramp(variant: u8, rng_seed: u16, cap: u32) -> (Option<u32>, RampLog) {
    let mut game = domain_opening_seeded(Bcd16::new(0x34, 0x12), rng_seed);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut log = RampLog::at_opening(game.snapshot());
    for frame in 0..cap {
        log.observe_session(game.snapshot(), frame);
        let view = BotView::from_snapshot(game.snapshot());
        let key = variant_key(variant, &view, &mut history, frame, latch.frame);
        if let Some(key) = key {
            latch.issue(key);
            game.press_key(key);
        }
        // ★【P182a】同 bot_ride_variant：脚本只按键，会话自己回答自己。
        latch.advance();
        game.tick(0, [false, false]);
        if game.snapshot().awaits_key {
            return (Some(frame), log);
        }
    }
    (None, log)
}

/// 【P271a】★门槛③换问法之后的普查：难度 `$42E0` 唯一的写者是炸弹机重置（`$40C9` 那一遍的
/// 后半 `$40D9/$40DD`），一次重置只进一级，重开又把它清回 0——于是「难度到过 2 吗」被换成一条
/// **能问也能答**的话：「有没有一条玩家律活得过**两次**重置」。
///
/// ★先当探针不当证人：这一批要的是**读数**——第二次重置落在哪一帧、现采最好的那条律死在哪一帧，
/// 两个数差多少。证人得等一条真跨过两枚重置的轨迹出现（那是策略工的活，不是规则缺口）。
#[test]
#[ignore = "P271a 探针：纯域内多条轨迹的相位尺普查（找门槛③那条玩家律），比一条 CI 证人贵"]
fn p271a_probe_which_player_lives_past_the_second_bomber_reset() {
    const CAP: u32 = 30_000;
    for variant in [21u8, 22] {
        for seed in [0u16, 1, 2, 3, 0x8ACE] {
            let (death, log) = domain_life_ramp(variant, seed, CAP);
            println!(
                "p271a 行 {variant} seed {seed:#06x}：death {death:?}｜重置 {:?}｜难度台阶 \
                 {:?}｜杂翻 {:?}",
                log.resets, log.steps, log.strays
            );
        }
    }
}

/// 【P271a】★门槛③的那条玩家证人：**难度这一枚字节被玩家自己推到 2**。
///
/// ★现采形状（纯域内 [`domain_life_ramp`]，行 21 = [`aim_at_the_lowest_bomb`]，seed `0x0002`）：
/// 整条命 **11,074** 帧，路上过**两次**炸弹机重置（`$40C9`）——5,301 与 **10,929**——难度
/// `0 → 1 → 2`，第二次步进之后只活了 145 帧。这是【P270a】那句「现采四条轨迹到死都没等到第二次
/// 重置」的反例：不是走不到，是那四条轨迹没走到。
///
/// ★两枚台阶各自的三枚后果一并钉住，形状与【P270a】那条同源：
/// * 两枚阈值 = [`sabotage_domain::rules::PARA_THRESHOLDS`]/[`sabotage_domain::rules::FLIER_THRESHOLDS`]
///   按**新**难度取的第 1、第 2 项（★表下标现取，不是抄来的数）；
/// * 投弹预算 `$42DB` 在两枚台阶上都读到 0 ⇒ 步进的前提（`$40BF` 那道门）成立；
/// * 两次重置的 `bomb_drop_counter` 也都是 0——这把「非零 → 0」钉死在 `$40C9`，而不是 warm init。
///
/// ★口径写清楚：这条证人在**纯域内**那条腿上钉（[`domain_life_ramp`] 与 [`bot_ride_variant`]
/// 同一套按帧形状，死亡帧与棋盘同帧这一点【P259a】在行 21 上钉过）。棋盘逐帧跟不跟得上这条
/// 11,074 帧的轨迹，是 [`p271a_probe_the_board_follows_the_player_who_reaches_difficulty_two`]
/// 那条证人现在也在 CI 里跑（[`p271a_the_board_follows_the_player_who_reaches_difficulty_two`]，
/// 实测 24.32 s）：两条腿各跑各的，比的是**三本账整段相等**。★两边同帧同读数这件事成立，但它是
/// **另一条证人证的**，不是这条域内证人自己给的。
#[test]
fn p271a_the_player_who_survives_two_bomber_resets_reaches_difficulty_two() {
    const SEED: u16 = 2;
    const DEATH: u32 = 11_074;
    const FIRST_STEP: u32 = 5_301;
    const SECOND_STEP: u32 = 10_929;
    let (death, log) = domain_life_ramp(21, SEED, 14_000);
    assert_eq!(
        death,
        Some(DEATH),
        "★行 21 seed {SEED:#06x} 那条命不是钉住的 {DEATH} 帧，而是 {death:?}——门槛③的证人形状随轨迹漂了"
    );
    assert_eq!(
        log.resets,
        [
            BomberReset {
                frame: FIRST_STEP,
                difficulty_before: 0,
                difficulty_after: 1,
                bomb_drop_counter: 0,
                wave_after: 0,
            },
            BomberReset {
                frame: SECOND_STEP,
                difficulty_before: 1,
                difficulty_after: 2,
                bomb_drop_counter: 0,
                wave_after: 0,
            },
        ],
        "★重置尺不是「{FIRST_STEP} 与 {SECOND_STEP} 各一枚、预算都为空、难度跟着 +1」那个形状：{:?}",
        log.resets
    );
    assert_eq!(
        log.strays,
        [],
        "★一条命里混进了非 `$40C9` 的相位清除（warm init 那一类），重置计数就不该由这把尺来报：{:?}",
        log.strays
    );
    assert_eq!(
        log.steps,
        [
            DifficultyStep {
                frame: FIRST_STEP,
                from: 0,
                to: 1,
                para_drop_threshold: sabotage_domain::rules::PARA_THRESHOLDS[1],
                flier_create_threshold: sabotage_domain::rules::FLIER_THRESHOLDS[1],
                bomb_drop_counter: 0,
            },
            DifficultyStep {
                frame: SECOND_STEP,
                from: 1,
                to: 2,
                para_drop_threshold: sabotage_domain::rules::PARA_THRESHOLDS[2],
                flier_create_threshold: sabotage_domain::rules::FLIER_THRESHOLDS[2],
                bomb_drop_counter: 0,
            },
        ],
        "★难度台阶不是「0→1 在 {FIRST_STEP}、1→2 在 {SECOND_STEP}，两枚阈值各按新难度重载」那个形状：{:?}",
        log.steps
    );
    println!(
        "p271a 域内证人：行 21 seed {SEED:#06x} death {DEATH}｜重置 {:?}｜台阶 {:?}",
        log.resets, log.steps
    );
}

/// 【P271a】★棋盘跟得上这条 11,074 帧的轨迹——而且跟得上的是**整串相位读数**，不只是死亡帧。
///
/// ★为什么这一条升成 CI 而【P259a】那条 10,210 帧还停在 `#[ignore]`：那条列探针的理由是
/// **成本还没量**，本批量出来了——整条 24.32 s（域内那条腿 1.15 s，全套逐帧契约那 11,074 帧
/// 才是大头），整条闸门实测从 202.57 s 走到 **205.46 s**（并行线程吃掉了大半）。拿这道门换一个「机器逐帧跟到难度 2」的常驻
/// 证人，本批判它划算；★要降级只需把 `#[ignore]` 加回来，读数都印在自己的 stdout 里。
///
/// ★它比【P259a】多要一件事：那条只比死亡帧同帧，这里比 [`RampLog`] 的**三本账整段相等**——
/// 难度台阶、炸弹机重置、杂翻。谁在某一帧头里少跑了一遍 `$40C9`，两本账当场分叉。
#[test]
fn p271a_the_board_follows_the_player_who_reaches_difficulty_two() {
    the_board_rides_a_row_21_life(2, 11_074);
}

/// 【P272a】[`p271a_the_board_follows_the_player_who_reaches_difficulty_two`] 的**身子**：
/// 抽出来是为了让第二个 seed 也走同一套逐帧契约，而不用抄第二条骑乘循环（【P256a】口径）。
///
/// 两条腿各自跑：域内 [`domain_life_ramp`] 给**预言**，棋盘 [`ride_to_death`] 给结果，比的是
/// [`RampLog`] 的三本账整段相等（难度台阶／炸弹机重置／杂翻）＋死亡帧同帧。★棋盘那条腿每帧都过
/// `bot_ride_frame` 的全套（两个读数器／设备口／8,192 字节页面／全部导出字段／文本 960 格／
/// 净页面与 spkr 结账），耗时按帧数线性走；`death_pin + 3_000` 只是防挂护栏，不是玩法规则。
fn the_board_rides_a_row_21_life(seed: u16, death_pin: u32) {
    let cap = death_pin + 3_000;
    let (domain_death, domain_log) = domain_life_ramp(21, seed, cap);
    let mut ride = start_a_bot_ride(seed);
    ride.4.law = Some(aim_at_the_lowest_bomb);
    let mut log = RampLog::at_opening(ride.1.snapshot());
    let (death, _) = ride_to_death(&mut ride, 0, seed, cap, &mut log);
    assert_eq!(
        death, death_pin,
        "★棋盘对行 21 seed {seed:#06x} 给出的命不是 {death_pin} 帧而是 {death} 帧（域内 {domain_death:?}）"
    );
    assert_eq!(
        (
            log.steps.as_slice(),
            log.resets.as_slice(),
            log.strays.as_slice()
        ),
        (
            domain_log.steps.as_slice(),
            domain_log.resets.as_slice(),
            domain_log.strays.as_slice()
        ),
        "★棋盘与域内对同一条律给出了不同的相位读数——棋盘 {:?}/{:?}/{:?}，域内 {:?}/{:?}/{:?}",
        log.steps,
        log.resets,
        log.strays,
        domain_log.steps,
        domain_log.resets,
        domain_log.strays
    );
    println!(
        "棋盘跟上 seed {seed:#06x}：death {death}｜重置 {:?}｜摸过的页面字节 {}｜spkr 边界 {}／读 {}｜净变化字节 {}",
        log.resets, ride.4.touched, ride.4.spkr_boundaries, ride.4.spkr_reads, ride.4.net_changed_bytes
    );
}

/// 【P272a】★台账里**最长的一条机器逐帧对账单条命**：行 21 × seed `0x000F` ⇒ **16,971** 帧
/// （比【P271a】那条 11,074 帧长 53%），路上两枚重置、难度到 2。
///
/// ★现采读数（本批普查 **36** 条轨迹，`p272a_probe_how_deep_the_ramp_goes_on_a_keyboard_player`）：
/// 难度这条斜坡在键盘玩家律上**最深就到 2**——没有一条在 cap 40,000 帧内走到第三枚 `$40C9`；
/// 走到 2 的三条是行 21 seed 2（11,074）／行 21 seed 15（**16,971**）／行 22 seed 9（11,119）；
/// 而 18 条拿到第一枚重置的轨迹里有 **15** 条没跨过第二枚（★口径＝`resets.len() < 2`），死亡帧聚在
/// 10.2k–11.3k 这一簇（跨过的那三条里两条也死在同一簇：11,074／11,119）⇒
/// ★「难度 2 本身在杀人」这个形状第一次有了普查支撑。
///
/// ★留在 `#[ignore]`：棋盘这条腿按帧数线性贵（11,074 帧实测 24.32 s ⇒ 这条 ~37 s），本批把它
/// 当**长程对账资产**跑一次并留下现采耗时，不占 CI。
#[test]
#[ignore = "P272a：16,971 帧的棋盘逐帧对账（台账最长的一条命），成本约 CI 那条的 1.5 倍"]
fn p272a_the_board_reconciles_the_longest_life_on_the_ramp() {
    the_board_rides_a_row_21_life(15, 16_971);
}

/// 【P272a】★难度斜坡在这类键盘玩家律上**能走多深**——普查第三次（及以后）重置存不存在。
///
/// 【P271a】只跑了两个 seed 族各五条轨迹，最好的一条走到难度 2（第二次步进之后只活了 145 帧就死）。
/// 于是斜坡这条轴留下一个没量的问题：`$40D9` 那顶「难度 5 跳过自增」的封顶在玩家轨迹上从未触及，
/// 但**难度 3、4** 呢？一次重置一级、重开清零 ⇒「难度到 3」＝同一条命活过**三枚** `$40C9`。
///
/// ★为什么这一批还是普查而不是证人：证人需要一条**钉得住**的轨迹，而这里先要回答的是「网格上
/// 有没有这种轨迹」。网格与口径都照【P271a】——同一把尺 [`RampLog`]、同一条便宜的纯域内腿
/// [`domain_life_ramp`]，只是把 seed 铺开、cap 抬到 40,000 帧（★cap 是防挂护栏：`death == None`
/// 这一行本身就是读数，意思是「这条律在这台机器上活过了 40,000 帧」）。
#[test]
#[ignore = "P272a 探针：36 条轨迹的斜坡普查（cap 40,000 帧），比一条 CI 证人贵一个数量级"]
fn p272a_probe_how_deep_the_ramp_goes_on_a_keyboard_player() {
    const CAP: u32 = 40_000;
    let mut best: Vec<(usize, u8, u16, Option<u32>, usize)> = Vec::new();
    for variant in [21u8, 22] {
        for seed in 0u16..17 {
            let (death, log) = domain_life_ramp(variant, seed, CAP);
            let depth = log.resets.len();
            best.push((
                depth,
                variant,
                seed,
                death,
                log.resets.last().map_or(0, |reset| reset.frame) as usize,
            ));
            println!(
                "p272a 行 {variant} seed {seed:>2}：death {death:?}｜重置 {depth} 枚 \
                 {:?}｜难度台阶 {:?}｜杂翻 {:?}",
                log.resets, log.steps, log.strays
            );
        }
    }
    best.sort_by(|a, b| b.cmp(a));
    println!("p272a 按重置枚数排序（枚数／行／seed／death／最后一枚重置帧）：{best:?}");
}
