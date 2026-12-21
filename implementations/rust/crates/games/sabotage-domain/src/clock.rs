//! D4: the fixed-step frame clock (in progress).
//!
//! One [`tick`] call advances the domain model by exactly one game frame —
//! the unit of time the compatibility backend uses at its `$40B4` main-loop
//! boundary — without CPU cycles, bus accesses or soft switches.
//!
//! Migration is per subsystem, and each migrated subsystem is diffed against
//! its compatibility routine in `sabotage-semantic` before the tick adopts
//! it. Migrated so far:
//!
//! - `$628A` flier update: motion, retirement, bomber/helicopter counting.
//! - `$69D6` bomb update: motion slice + detonation tail (the check takes
//!   the `$81` video-contact flag as a per-slot input; the tick supplies
//!   `false` — a registered divergence). P74c adds
//!   [`tick_with_screen`] — the same frame carrying a [`Screen`] the caller
//!   owns, which turns that input into the draw pass's own answer and makes the
//!   page part of the state the frame advances.
//! - `$4ABE` paratrooper update: motion + landing (SafeLanding / collateral,
//!   with `explode_para` → `add_shrapnel` `$510E` for the shrapnel bursts).
//! - `$58F8` saboteur walk: detection, arming and the column-cycle state
//!   machine (the `draw_walking_para` JSRs stay out; the scan's out-of-table
//!   wrap is an out-of-contract panic, see `check_sabotage`).
//! - `$52EE` shrapnel update: motion slice (the RNG step chain, the `$38`
//!   x wrap, the sign-preserving y gravity and the retirement boundaries;
//!   the screen probe and the para/flier hit tests stay out — the collision
//!   rules belong to `rules.rs`, the way the shell parity tests did).
//! - `$441C` paratrooper drop gate: the `$42D6` frame event (DEC, reload
//!   `$15`, [`update_para_drop`](crate::updates::update_para_drop)) joined
//!   the tick in the machine's `$412F`-group position, between the bombs and
//!   `do_updates`.
//! - `$6928` bomb-drop gate: the bomb half of the same `$42D6` frame event
//!   ([`update_bomb_drop`](crate::updates::update_bomb_drop)), right behind
//!   the paratrooper half in the machine's `$414B`/`$414E` JSR pair.
//! - `$619A` flier-create gate: the `$42D7` frame event (DEC, reload
//!   `$0A`, [`update_flier_create`](crate::updates::update_flier_create))
//!   joined the tick after `do_updates`, where the machine's `$415F` DEC
//!   lands.
//! - `$41CA` turret rotation step: [`gun_turn_step`](crate::rules::gun_turn_step)
//!   (the signed-delta clamp, diffed in D3) joined the tick after the
//!   flier-create gate.
//! - `$40B4` frame head: the frame-entry state machine
//!   ([`frame_head_step`](crate::updates::frame_head_step)) — the delay /
//!   bomber dispatch, the bomber reset + difficulty increment, the mode
//!   counters and the wave flip — opened the tick, where the machine's
//!   `$40B4` (`MAIN`) frame boundary starts the frame.
//! - `$416C` turret input ports: [`turret_input_step`](crate::input::turret_input_step)
//!   — the keyboard scan (`$C4`/`$C6` aim keys with the `$34`/`$04`
//!   clamps), the paddle normalization (the `$4212` half) and the movement
//!   detection (big-move latch vs SmallMove flip) — with the raw hardware
//!   readings supplied per frame through
//!   [`GunInput`](crate::input::GunInput). It sits between the flier-create
//!   gate and the turret step, exactly where the machine runs it. The fire
//!   branch (`JSR $5DEA` fire_shell) requests a shell — the request runs
//!   [`fire_shell_step`](crate::updates::fire_shell_step).
//! - `$423F` paddle fire button: [`check_button_step`](crate::input::check_button_step)
//!   — the `$42DF`-gated debounce (the `$0C` reload, the `DEX` burn-down) —
//!   joined the tick at all three of the machine's call sites: the `$4135`
//!   group call, the `do_updates` `$427D` call and the `$415C` call. Its
//!   fire request (the `JSR $5DEA` inside) runs
//!   [`fire_shell_step`](crate::updates::fire_shell_step), like the
//!   keyboard fire branch.
//! - `$5DEA` fire_shell: [`fire_shell_step`](crate::updates::fire_shell_step)
//!   — the shell allocation (slot scan, muzzle position, velocity latch,
//!   the three RNG mixes, the clamped score tail) — runs from both fire
//!   sources in the tick: the keyboard fire branch and the paddle button.
//!   The muzzle-flash screen draw and the sound tail stay out.
//! - `$41E8` gun-timer tail: [`gun_timer_step`](crate::updates::gun_timer_step)
//!   — the DEC `$42E8`, the `$FF` explode edge (the gun angle to zero, the
//!   `explode_gun` shrapnel spawn, the `$64` reload) and the warm-init jump
//!   — closed the tick after the turret step. The `redraw_gun` screen draw
//!   and the `$6C5B` once flag stay out; the warm-init jump arrives as the
//!   high-score copy, the `$402C` reprint **claim** (【P268a】
//!   [`DomainSnapshot::printout`](crate::DomainSnapshot::printout)) and the
//!   sticky `awaits_key` flag — the board
//!   reset that consumes it is [`restart_step`](crate::machine_shape::restart_step),
//!   run by the caller (the tick cannot leave the frame).
//!
//! Every domain slice has now landed. The score path needs no slice: the
//! BCD arithmetic is [`add_score`](crate::rules::add_score) /
//! [`subtract_score_clamped`](crate::rules::subtract_score_clamped), diffed
//! against `$5BB8`/`$5BE6` in `sabotage-semantic`, and the callers are either
//! wired (para landing `+2`, fire-shell cost `-1`) or out of the domain (the
//! HIRES collision probes, the `bomb_shot_fx` `+25` tail, the
//! `do_draw_score` screen write). The restart transition is
//! [`restart_step`](crate::machine_shape::restart_step) (key loop + `init_game`
//! board reset + reload tail, diffed as full snapshots, run by the caller);
//! the late-entry header is [`late_entry_step`](crate::restart::late_entry_step)
//! (its frame-level machine diff rides the restart-boundary test in
//! `sabotage-semantic`); the frame body is [`update_game`] — [`tick`] minus
//! the frame head, the entry the restart frame takes.
//!
//! What remains is verification, not a new slice: a full-frame integration
//! diff running [`tick`] against the machine's `run_frame` over the same
//! seeded state. The per-subsystem diffs cover each piece and the snapshot
//! mirror test covers the RAM projection, but no test yet runs the tick
//! against a live frame.
//!
//! `$5EAC` shell update joined the tick as a motion-only slice, and P77b put it
//! on the page: `tick_with_screen` runs the routine whole — the `$5ECA` entry
//! erase, the per-step `$5F70` probe, the para/bomb/flier parity tests
//! (the collision rules live in `rules.rs`), the hit tails with their `$5C12`
//! score-digit passes, and the `$5F9B` exit draw — while the page-less `tick`
//! keeps the motion-only slice and registers the difference.

use crate::input::{check_button_step, turret_input_step, ButtonWorld, GunInput, TurretInputWorld};
use crate::rules::{gun_turn_step, promote_high_score, FLIER_BMP_WINDOW, FLIER_SUB_IMAGE};
use crate::screen::{FlierPose, RngSteps, Screen, SoundSite};
use crate::sound::{advance_sound, rotor_strobes, SoundGate, SoundTick};
use crate::state::{DomainSnapshot, Printout, BOMB_SLOTS, FLIER_SLOTS};
use crate::updates::{
    bomb_detonation_step, bomb_frame_with_screen_and_scan, check_sabotage,
    check_sabotage_with_screen, fire_shell_step, frame_head_step, gun_timer_step, update_bomb_drop,
    update_bombs, update_flier_create, update_fliers, update_para_drop, update_paras,
    update_paras_with_page, update_shells, update_shells_with_page_and_tails, update_shrapnel,
    update_shrapnel_with_page_and_tails, zero_shell_twin, BombDetonationWorld, BombFrameWorld,
    BombScanWindow, BombScreenFrame, FireWorld, FrameHeadWorld, GunTimerOutcome, GunTimerWorld,
    ParaDropWorld, ParaLandingDebt, ParaWorld, ReseatReport, ShellCollisionWorld, ShellTailReport,
    ShellTails, ShrapnelPageWorld, ShrapnelTailReport, ShrapnelTails,
};

/// Advance the domain model by one fixed-step frame.
///
/// `$628A` zeroes and recounts `$42D5`/`$6429` from the flier records, so the
/// tick writes the bomber count back into the snapshot. The helicopter side
/// is the rotor-sound word: the routine's tail scales `$6429` by 4
/// (`LDA $6429; ASL; ASL; STA $6429`), so the tick writes the raw count
/// scaled by 4 — the snapshot projects the RAM byte, and `$58F8` reads it
/// through its nonzero test alone.
///
/// `$69D6` recomputes `$6CD7` (the active-bomb count) the same way; it is not
/// exported by `DomainSnapshot`, so the tick drops the bomb-frame event too.
///
/// The `$4ABE` landing branch writes its shared state back through
/// [`ParaWorld`]: the ground column, the shrapnel slots, the BCD score, the
/// RNG and the spawn cursor all live in the snapshot; the sound events and
/// the draw latch stay dropped like the rotor counters.
///
/// `$5EAC` advances the shells with the snapshot's `is_steerable` and
/// `current_gun_angle`; the machine's per-step screen probe (the para/bomb/
/// flier parity tests) reads HIRES and is not modelled *here*, so the page-less
/// tick's shells only retire at the `x_hi == 0` / `y_hi >= $BE` boundaries —
/// [`tick_with_screen`] runs that leg whole (P77b).
///
/// `$58F8` runs before the flier recount, mirroring the machine's main loop
/// (`$412F` before `do_updates`): the saboteur sees the previous frame's
/// ground, para records and bomber/helicopter counters. The recount below
/// then writes both counters back — `$6429` joined the contract with the
/// saboteur slice, which defers the walk while it is nonzero.
///
/// The `$42D6` drop-event gate sits between the bombs and `do_updates`,
/// exactly where the machine's `$4141` DEC lands: the paratrooper drop reads
/// the flier records before `update_fliers` moves them (the machine's gate
/// also precedes `do_updates`), and the para records after `update_paras`
/// released this frame's landing slots. The counter wraps `$00` → `$FF`
/// without firing, so an idle frame never drops.
///
/// The bomb half (`$6928`) follows the paratrooper half inside the same
/// zero branch — the machine's `$414B`/`$414E` JSR pair — and consumes
/// `$42DA`/`$42D9`/`$42DB`: at most one bomb per fired gate, seeded from
/// the first flier that crosses its drop lane.
///
/// `$52EE` closes the frame: the fragments `update_paras` spawned this frame
/// (via `explode_para` → `add_shrapnel`) get their first motion step here,
/// after the RNG the spawn left behind, and the gun timer the saboteur's
/// ExplodeGun wrote earlier in the frame gates the ground-line retirement.
///
/// The `$4157` redraw latch sits between `do_updates` and the `$415C`
/// check_button: while the gun-destroy timer is zero the machine calls
/// `redraw_gun` (`$4624`), whose tail is `LDA $42EA; STA $42E9` — the
/// old-angle latch. The screen XOR the redraw performs is out of the
/// domain; the latch is pure RAM and the tick mirrors it, so at the frame
/// boundary the old angle trails the current one by exactly the rotation
/// step (which runs after this point). While the timer is nonzero the
/// machine's `BNE` skips the redraw and the latch keeps its value.
///
/// The `$42D7` flier-create gate closes the frame: the machine's `$415F`
/// DEC runs after `do_updates`, so the gate reads the flier records
/// `update_fliers` moved this frame, and its spawn draw spends the RNG
/// the shrapnel walk left behind. Like the `$42D6` gate, the counter
/// wraps `$00` → `$FF` without firing.
///
/// The `$416C`/`$41A1` turret input ports run between the flier-create gate
/// and the turret step, exactly where the machine runs them: the raw
/// hardware readings ([`GunInput`] — the `$C000` byte and the paddle
/// counter count) drive the desired angle and the paddle state, and the
/// fire branch (a strobed key that is neither `$C4` nor `$C6` → `JSR
/// $5DEA`) runs [`fire_shell_step`] here — the routine allocates a shell
/// at the current angle, gated on the gun-destroy timer.
///
/// The `$423F` fire-button debounce runs up to three times per frame — the
/// `$4135` call inside the `$4263` group, the `do_updates` `$427D` call and
/// the `$415C` call after it — and the tick reproduces all three: the
/// selected paddle's button (bit 7 of `$C061`/`$C062`) fires only through
/// the `$42DF` gate and the `$0C`/`DEX` debounce, and a fire request runs
/// [`fire_shell_step`] here.
///
/// The `$41CA` turret rotation step closes the frame: the machine moves the
/// current gun angle at most four units toward the desired angle after the
/// input and before the gun-timer check. The desired angle is the one the
/// input step just left in the snapshot, so the domain step is the
/// signed-delta clamp alone.
///
/// The `$40B4` frame head opens the frame: `MAIN` is the head's entry, so
/// the tick starts with the delay/bomber dispatch, the bomber reset +
/// difficulty increment, the mode counters and the wave flip. The drop and
/// flier gates below then read the delay/bomber/wave/threshold bytes the
/// head just wrote — the same order the machine's frame runs them.
///
/// The `$41E8` gun-timer tail closes the frame: after the turret step the
/// machine DECs `$42E8`, runs `explode_gun` once on the `$FF` edge (the gun
/// angle goes to zero, the shrapnel burst spawns, the timer reloads `$64`)
/// and leaves for `warm_init` (`$400E`) when the DEC hits zero. The tick
/// cannot leave the frame, so the restart arrives as warm init's first
/// deterministic actions — the high-score copy and the `$402C` reprint claim
/// it feeds — plus the sticky `awaits_key` flag.
/// The HIRES page a page-carrying frame owns, plus the page-side state the
/// frame cannot compute for itself (P77b).
///
/// The frame writes the page (bomb sprites, the shell's two one-pixel passes,
/// the score digits) and reads it (the bomb's `$81` contact flags, the shell's
/// per-step `$5F70` probe), so the caller hands it over rather than answering
/// for it — that is what makes the probe *fresh* inside the frame (see
/// [`update_shells_with_page_and_tails`]).
///
/// `flier_bitmaps` is the one input the page itself does not contain, and it
/// feeds **one** of the two tests that read sprite bytes. Both address the art
/// through `flier_addrs` (`$641F`) plus `flier_bmp_off` (`$6418`) indexed by the
/// slot's `old_x_pixel`/`old_status`, but they ask at different moments:
///
/// - the shell's `$68C2-$68D8` runs inside `$5ECA`, which the machine calls
///   **before** `$628A`, so the mirror it reads is the one the frame entered
///   with — a supply resolved at the frame entry is exactly right, and
///   `shell_flier_sub_images` takes its [`FLIER_SUB_IMAGE`]-byte prefix here;
/// - the shrapnel's `$5552` runs inside `$52EE`, which closes the frame **after**
///   `$628A` copied `status`/`x_pixel` into the mirrors, so it must resolve the
///   pointer at its own moment from the live records. The frame does that itself
///   by the flier-window step of the shrapnel feed in updates.rs, which reads
///   [`crate::flier_art`] and is byte-identical to the RAM the board reads);
///   handing it down this field instead would name **last frame's**
///   sub-image, which is the P93a bug this paragraph now documents.
///
/// Pinned against RAM by `sabotage-semantic`'s
/// `flier_windows::the_sub_image_is_the_prefix_the_shell_reads` and
/// `the_records_only_supply_matches_the_board_frame_after_frame`.
///
/// `flier_legs` is the **same two tables read a second way**, and it exists
/// because the parity tests and the sprite drawer ask different questions. The
/// parity tables above are one window per slot, resolved through the `old_*`
/// mirror and dark for any slot the parity tests would not probe. The drawer
/// `$6368` runs **two** legs per slot with two independent gates and two
/// pointers — erase through `old_status`/`old_x_pixel`, draw through
/// `status`/`x_pixel` — so a retiring record still erases at its last pose even
/// though no parity test would read its window. `FlierLegArt` carries both
/// poses' art so the frame can honour each gate on its own terms; see
/// [`Screen::flier_swing_pass`] and
/// `sabotage-semantic`'s `domain_flier_draw_tests`.
///
/// # Why there is no zero-filled default
///
/// A dark window answers "no hit" for a flier the machine kills, and the miss
/// is invisible in the page — the P77a lesson is that a silently zeroed input
/// turns both directions of a differential green at once. A caller whose sky is
/// provably empty states that with [`PageFrame::no_fliers`], which is the same
/// zero table with the precondition in its name.
pub struct PageFrame<'a> {
    /// The persisted `$2000-$3FFF` page.
    pub page: &'a mut Screen,
    /// The four flier sprite windows resolved at the **frame entry**, in the wide
    /// [`FLIER_BMP_WINDOW`] form. Consumed by the shell's `$68C2` parity test
    /// alone (its prefix, via [`shell_flier_sub_images`]), which the machine runs
    /// before `$628A` re-mirrors the pose; the shrapnel's `$5552` resolves its own
    /// windows mid-frame and ignores this field. See the type-level law above.
    pub flier_bitmaps: &'a [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
    /// The per-slot art the `$6368` sprite legs merge, one entry per leg.
    pub flier_legs: &'a [FlierLegArt; FLIER_SLOTS],
}

/// The two art windows one flier slot's sprite legs need, both
/// [`FLIER_SUB_IMAGE`] bytes and both resolved by the caller out of RAM.
///
/// Two entries rather than one because `$6368` builds two pointers: `$76:$77`
/// from `flier_addrs[old_status] + flier_bmp_off[old_x_pixel]` for the erase leg
/// and `$7B:$7C` from the same tables indexed by `status`/`x_pixel` for the draw
/// leg. They differ whenever a flier changed art or sub-image since the last
/// frame, which is most frames.
///
/// A dark array is a real answer only where the matching gate is closed: the
/// frame asks [`Screen::flier_swing_pass`] with each leg behind its own
/// `Option`, so `erase` is read when `old_status != 0` and `draw` when
/// `status != 0`. Handing a dark array to an open gate paints nothing where the
/// machine paints a sprite — the same silent-zero trap
/// [`PageFrame::no_fliers`] documents for the parity tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlierLegArt {
    /// The `$76:$77` window: art under the `old_*` mirror (erase leg).
    pub erase: [u8; FLIER_SUB_IMAGE],
    /// The `$7B:$7C` window: art under the live record (draw leg).
    pub draw: [u8; FLIER_SUB_IMAGE],
}

/// The window table [`PageFrame::no_fliers`] stands on: no slot has a live
/// record, so no window is ever read.
static NO_FLIER_BITMAPS: [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] =
    [[0; FLIER_BMP_WINDOW]; FLIER_SLOTS];

/// The leg-art table [`PageFrame::no_fliers`] stands on; see
/// [`NO_FLIER_BITMAPS`] for why zero is honest only with an empty sky.
static NO_FLIER_LEGS: [FlierLegArt; FLIER_SLOTS] = [FlierLegArt {
    erase: [0; FLIER_SUB_IMAGE],
    draw: [0; FLIER_SUB_IMAGE],
}; FLIER_SLOTS];

/// The shell's `$68C2-$68D8` parity window is the **prefix** of the wide
/// `$5552` window: both routines form the same pointer and the sub-image walk
/// stops after [`FLIER_SUB_IMAGE`] bytes. That equality is machine-pinned in
/// `sabotage-semantic`'s `flier_windows` tests, so one resolved table feeds both
/// legs of the frame instead of two tables that can disagree.
fn shell_flier_sub_images(
    windows: &[[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
) -> [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS] {
    std::array::from_fn(|slot| {
        let mut sub = [0u8; FLIER_SUB_IMAGE];
        sub.copy_from_slice(&windows[slot][..FLIER_SUB_IMAGE]);
        sub
    })
}

impl<'a> PageFrame<'a> {
    /// The frame inputs for a caller that resolved the sprite windows from RAM.
    pub fn new(
        page: &'a mut Screen,
        flier_bitmaps: &'a [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
        flier_legs: &'a [FlierLegArt; FLIER_SLOTS],
    ) -> Self {
        Self {
            page,
            flier_bitmaps,
            flier_legs,
        }
    }

    /// The frame inputs when the caller knows the sky holds no flier (an empty
    /// `FLIER_SLOTS` record set, or a frame in which no flier can be probed).
    /// Calling this with a live flier is a modelling bug, not a shortcut: the
    /// shell's flier parity test would read a dark window and let a flier the
    /// machine shoots down keep flying. (The shrapnel's `$5552` no longer reads
    /// this table at all — see [`PageFrame::flier_bitmaps`] — so the dark fill
    /// can only bite the shell leg and the `$6368` legs here.)
    pub fn no_fliers(page: &'a mut Screen) -> Self {
        Self {
            page,
            flier_bitmaps: &NO_FLIER_BITMAPS,
            flier_legs: &NO_FLIER_LEGS,
        }
    }
}

/// One frame body's worth of speaker strobes: every `$C030` read the machine
/// makes between the frame head and the gun-timer tail, in the order the frame
/// meets them.
///
/// The frame has **three** strobe sources and the domain previously accounted
/// for two of them. `$4138` and `$4280` each `JSR $6C5C`, and one call
/// contributes [`SoundTick::spkr_reads`] - nine reads, or none while the voice
/// byte is zero. The third is the `$628A` flier pass's own tail
/// ([`rotor_strobes`]), which sounds on the rotor word rather than on the effect
/// pair and so reports a plain count. In machine order the frame is
/// call A (`$4138`) - rotor delay (`$6360`, inside `do_updates`) - call B
/// (`$4280`).
///
/// This is a **reporting** type: it reads state the frame already updated and
/// changes none of it, so it cannot move a state fold. [`Game::frame_sound`]
/// hands the last one back, which lets a ride compare the emulator's own
/// `$C030` counter against the frame total at the same boundary where it already
/// compares the snapshot and the page.
///
/// [`Game::frame_sound`]: crate::game::Game::frame_sound
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameSound {
    /// `$4138`: `make_sounds` call A, behind the **previous** frame's gates.
    pub call_a: SoundTick,
    /// `$4280`: `make_sounds` call B, inside `do_updates` after the flier pass.
    pub call_b: SoundTick,
    /// `$6360`: the rotor delay's strobes, from `$6429` after this frame's
    /// `ASL`/`ASL` write-back.
    pub rotor_strobes: u8,
}

impl FrameSound {
    /// The frame's total `$C030` reads - how far the speaker counter moves across
    /// one frame body.
    #[must_use]
    pub const fn spkr_reads(self) -> u64 {
        self.call_a.spkr_reads() + self.call_b.spkr_reads() + self.rotor_strobes as u64
    }
}

/// What one frame body hands its caller: the speaker axis, plus the reseat
/// cycle's decline report of 【P227b】/【P289a】 and the para pass's decline
/// report of 【P289b】.
///
/// Every part **reports** the frame and carries none of it, which is why any of
/// them can sit on a `Game` without moving a state fold — see `FrameSound`'s
/// own note. `reseat` is `None` for every frame whose `$5981`/`$599F` scan
/// found its column inside the 40-column board and whose dug height stayed
/// inside the 16-entry stop-row table, and `para_landing_debt` is `None` for
/// every frame whose eight `$4B04` landing reads stayed inside the ground and
/// stop-row tables — each is every frame of every corpus this workspace has
/// measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameReport {
    /// The frame's `$C030` budget.
    pub sound: FrameSound,
    /// The reseat cycle declined the frame — the scan left the city
    /// (【P227b】) or the dug height left the stop-row table (【P289a】);
    /// see [`ReseatReport`].
    pub reseat: Option<ReseatReport>,
    /// 【P289b】The `$4ABE` para pass declined the frame — a `$4B04` landing
    /// read ran off the 40-column ground table or the 16-entry stop-row table;
    /// see [`ParaLandingDebt`].
    pub para_landing_debt: Option<ParaLandingDebt>,
}

pub fn tick(snapshot: &mut DomainSnapshot, input: GunInput) -> FrameReport {
    frame_head(snapshot);
    frame_body(snapshot, None, input)
}

/// [`tick`], with the HiRES page the bomb sprite passes mutate.
///
/// One entry is the page-less frame, the other is the same frame plus a page the
/// caller owns; nothing else differs, and the two run the same code. The page is
/// a **persisted** part of the game state, not scratch: the bomb's erase pass
/// XOR-s the sprite it drew last frame, so a page that does not carry that sprite
/// forward makes the erase pass *light* pixels instead of removing them, and the
/// draw pass then reports a contact the machine never saw. `sabotage-semantic`'s
/// `domain_bomb_frame_tests` pins that trap, and with it the reason the page
/// cannot be a temporary.
///
/// Inside the frame, the bomb slice runs as
/// [`bomb_frame_with_screen`]: erase,
/// draw, motion, detonation, and the `$81` contact flag that
/// [`bomb_detonation_step`] asks for is computed from this page rather than
/// supplied as `[false; BOMB_SLOTS]`. A bomb that touches lit pixels in the
/// `$9B`-`$AB` contact band detonates here and not in the page-less [`tick`] —
/// the divergence the latter registers on its own entry.
///
/// Since P77b the page is not the bomb's slice alone: the shell leg of the same
/// frame runs as [`update_shells_with_page_and_tails`], so `$5ECA`/`$5F9B` paint
/// through it, `$5F70` reads it, and a scoring hit tail redraws the score digits
/// through it. Since P77l/P77i/P77c/P77h/P77n the same frame also paints the
/// para and flier sprites, the gun swing and its base, and the walking saboteur
/// ([`check_sabotage_with_screen`]), so a page held across a
/// [`tick_with_screen`] is now the whole playfield: the two deep-phase lives in
/// `domain_page_long_sweep_tests` stay byte-identical to the machine for every
/// frame of them.
///
/// What still keeps its own copy of the truth is therefore not a missing drawer
/// inside the frame: the opening picture is painted once by
/// `restart_step_with_page` rather than by the frame, and collateral spray still
/// has no witness. Rather than keep a hand-maintained list here, read the
/// `page_frame` matches inside [`frame_body`] — every arm that hands the page to
/// a routine is inside for that frame. See the `screen` module docs for the
/// split.
pub fn tick_with_screen(
    snapshot: &mut DomainSnapshot,
    frame: &mut PageFrame<'_>,
    input: GunInput,
) -> FrameReport {
    frame_head(snapshot);
    frame_body(snapshot, Some(frame), input)
}

/// `$40B4`: the frame head, shared by [`tick`] and [`tick_with_screen`].
fn frame_head(snapshot: &mut DomainSnapshot) {
    // `$40B4`: the frame-head state machine opens every machine frame —
    // the delay/bomber dispatch, the bomber reset + difficulty increment
    // (`$40DD`), the mode counters (`$40F0`) and the wave flip (`$4113`)
    // all run before the `$412F` group's check_sabotage. The gates below
    // read the delay/bomber/wave/threshold bytes the head just wrote,
    // exactly like the machine.
    frame_head_step(&mut FrameHeadWorld {
        delay_counter: &mut snapshot.delay_counter,
        bomber_mode: &mut snapshot.bomber_mode,
        bomb_drop_counter: &mut snapshot.bomb_drop_counter,
        difficulty: &mut snapshot.difficulty,
        heli_mode_counter: &mut snapshot.heli_mode_counter,
        para_drop_threshold: &mut snapshot.para_drop_threshold,
        flier_create_threshold: &mut snapshot.flier_create_threshold,
        wave_counter: &mut snapshot.wave_counter,
    });
}

/// `$412A`-$4204: the frame body — every machine routine between the frame
/// head and the gun-timer tail's loop-back. [`tick`] is the frame head plus
/// this body; the restart frame enters here *without* the head: the machine
/// tails from the reload tail into the late-entry header
/// ([`late_entry_step`](crate::restart::late_entry_step)) and falls through
/// to the body, so the head's mode counters do not run on that frame. The
/// frame-level restart test in `sabotage-semantic` pins that entry against
/// the machine (the head-vs-body split is the single `heli_mode_counter`
/// increment the two paths differ by).
pub fn update_game(snapshot: &mut DomainSnapshot, input: GunInput) -> FrameReport {
    frame_body(snapshot, None, input)
}

/// [`update_game`] with the HiRES page: the frame body, page-carrying. The
/// restart frame described above enters here too — the page is not part of the
/// head, so a caller running `late_entry_step` plus a body does not need a
/// separate entry.
pub fn update_game_with_screen(
    snapshot: &mut DomainSnapshot,
    frame: &mut PageFrame<'_>,
    input: GunInput,
) -> FrameReport {
    frame_body(snapshot, Some(frame), input)
}

/// The body proper. `page_frame` is `Some` for a caller that owns the HiRES page and
/// `None` for the page-less entries, which is the whole difference between them.
///
/// **Which legs that hands over, read off the body rather than from history** (P120a
/// 勘正: until now this paragraph still said the `$52EE` shrapnel leg, the gun redraw
/// and the sprite drawers "read `None` and stay where they were", a P77b-era sentence
/// that had simply stopped being true — and a reader who believed it would wonder why
/// the rides compare 8 KiB per frame at all):
///
/// * `check_sabotage` carries the walker's `$59F9`/`$5A67` pair — the ground band's
///   writer, which is why it runs first, exactly as the machine's `$412F` group does;
/// * `update_paras` runs the `$4BEE`/`$4C43` sprite legs;
/// * the shell fire lays the `$5DDB` muzzle pixel, and the `$5EAC` whole runs as
///   [`update_shells_with_page_and_tails`]: `$5ECA`/`$5F9B` both pixel passes, the
///   per-step probe, the ordered parity tests, and the hit tails that drag the burst,
///   the sound pair and the `$5C12` score digits;
/// * the bomb slice erases with `$7F` clear and draws, and **computes its `$81`
///   contacts from that page** — so `None` does not mean "no bomb", it means no
///   contact can be reported;
/// * the flier's two legs merge through [`Screen::flier_swing_pass`] (`$6368-$6417`),
///   the `$52EE` shrapnel merge and its tails through
///   [`update_shrapnel_with_page_and_tails`] (`$5420-$545F`), and the turret's redraw
///   through [`Screen::gun_swing_pass`] (`$4665`-`$468F`);
/// * the gun-timer tail's explosion block takes the page too, because blowing the gun
///   up redraws its base and spawns the fragments.
///
/// Every one of them stamps a [`PageWriter`](crate::PageWriter) before it merges, so a
/// byte in a page the domain authored can be traced to the leg that wrote it
/// (P116a). What `None` still costs a caller is exactly that: no probe, no contacts,
/// no drawing — never a different rule.
/// 【P174a】Place one of the frame's three speaker bursts on the page-write axis
/// ([`Screen::note_sound_arrival`]).
///
/// ★No page means no burst recorded, and that is the honest answer rather than a zero:
/// the position is a count of this frame's page changes, so a motion-only tick has no axis
/// to stand on. The motion-only tick's divergence is registered where it already is (the
/// absent [`PageFrame`]); inventing a position for a frame with no page would be the first
/// number on this axis that was not measured.
fn note_sound_burst(page_frame: &mut Option<&mut PageFrame<'_>>, site: SoundSite, strobes: u8) {
    if let Some(pf) = page_frame.as_mut() {
        pf.page.note_sound_arrival(site, strobes);
    }
}

/// 【P197a】Hand one routine's own RNG stores to the frame's axis. Same posture as
/// [`note_sound_burst`]: with the page outside the frame there is no axis to date a
/// draw on, and leaving them unplaced is the honest answer rather than a position of
/// zero - the boundary field [`DomainSnapshot::rng_state`] still carries their value.
fn note_rng_stores(page_frame: &mut Option<&mut PageFrame<'_>>, steps: RngSteps) {
    if let Some(pf) = page_frame.as_mut() {
        pf.page.note_rng_steps(steps);
    }
}

/// The [`SoundSite`] half of a `make_sounds` entry: the routine's own loop is
/// `LDX #$09`/`DEX`/`BNE`, so the read count is nine or nothing, and the window stores it
/// as a byte.
fn call_strobes(call: SoundTick) -> u8 {
    u8::try_from(call.spkr_reads()).expect("one make_sounds entry spends zero or nine reads")
}
fn frame_body(
    snapshot: &mut DomainSnapshot,
    mut page_frame: Option<&mut PageFrame<'_>>,
    input: GunInput,
) -> FrameReport {
    // 【P116a】A frame opens with **no declared painter**: the ledger inside `Screen`
    // stamps every byte a leg merges, and a leg that forgets to declare itself lands
    // on `PageWriter::Untagged` rather than inheriting the previous leg's name.
    // Changes no page byte, so nothing here moves.
    if let Some(pf) = page_frame.as_mut() {
        pf.page.begin_frame();
    }
    // `$58F8` runs first in the machine's main-loop group (`$412F`, before
    // `update_paras` and the `do_updates` flier recount), so it sees the
    // ground, para records and the two flier counters exactly as the previous
    // frame left them. The tick keeps that order: the saboteur reads the
    // snapshot's counters, and the recount below refreshes them afterwards.
    //
    // Since P77n this first routine is also a **drawer**: `check_sabotage`
    // carries the walker's `draw_walking_para` pair (`$59F9` erase, `$5A67`
    // draw), which is the ground band's writer, so it comes first with the page
    // as with everything else — the band it paints is the same page the para and
    // shrapnel sprites below it merge into a few microseconds later.
    let reseat = match page_frame.as_mut() {
        Some(pf) => check_sabotage_with_screen(
            &mut snapshot.sabotage_side,
            &mut snapshot.saboteur,
            &mut snapshot.ground,
            &snapshot.paras,
            snapshot.active_bomber_count,
            snapshot.helicopter_count,
            &mut snapshot.exploding_gun_counter,
            pf.page,
        ),
        None => check_sabotage(
            &mut snapshot.sabotage_side,
            &mut snapshot.saboteur,
            &mut snapshot.ground,
            &snapshot.paras,
            snapshot.active_bomber_count,
            snapshot.helicopter_count,
            &mut snapshot.exploding_gun_counter,
        ),
    };
    // `$4132` runs before the shells and bombs, exactly like the machine's
    // `$412F` group; the paratroopers see the previous frame's ground.
    //
    // The sound pair is domain state (`DomainSnapshot::sound_pair`), so the
    // landing legs write straight into it at the machine's moment — `$4B50`/
    // `$4B57` (`7/0` free fall) or `$4B6D`/`$4B70` (`0/0` safe landing), both
    // ahead of call A below.
    let para_landing_debt = match page_frame.as_mut() {
        Some(pf) => update_paras_with_page(
            &mut snapshot.paras,
            &mut ParaWorld {
                ground: &mut snapshot.ground,
                shrapnel: &mut snapshot.shrapnel,
                score: &mut snapshot.score,
                rng: &mut snapshot.rng_state,
                shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                sound: &mut snapshot.sound_pair,
            },
            pf.page,
        ),
        None => update_paras(
            &mut snapshot.paras,
            &mut ParaWorld {
                ground: &mut snapshot.ground,
                shrapnel: &mut snapshot.shrapnel,
                score: &mut snapshot.score,
                rng: &mut snapshot.rng_state,
                shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                sound: &mut snapshot.sound_pair,
            },
        ),
    };
    // `$4135`: check_button #1 — the `$4263` group's call, right after
    // `update_paras` (the machine's `make_sounds`/`update_shells` follow;
    // make_sounds touches no modelled byte). A fire request runs the
    // `$4258` JSR: allocate a shell at the current angle.
    let fire = check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut snapshot.paddle_sel_flag,
            button_fire_counter: &mut snapshot.button_fire_counter,
        },
        snapshot.paddle_num,
        input.paddle_buttons,
    );
    if fire {
        fire_shell_now(snapshot, page_frame.as_mut().map(|pf| &mut *pf.page));
    }
    // `$4138`: `make_sounds` **call A**. Its gates are the *previous* frame's:
    // `$6CD7` was last written by the last frame's `$69D6` (below, at `$413E`)
    // and `$42D5` by the last frame's `$628A` (further below, inside
    // `do_updates`) — the same bytes the machine's `$6C6A`/`$6C83` reads see at
    // this moment. That one-frame lag is machine behaviour, not a modelling
    // choice, and it is why the tick cannot run a single player call per frame.
    let gate_a = SoundGate {
        mute: snapshot.active_bomb_count,
        idle_arm: snapshot.active_bomber_count,
    };
    let call_a = advance_sound(&mut snapshot.sound_pair, gate_a);
    // 【P174a】the burst this entry will spend, placed on the frame's write axis before the
    // shell segment runs — which is the machine's own order: `$4138` precedes `$413B`.
    note_sound_burst(&mut page_frame, SoundSite::CallA, call_strobes(call_a));
    // `$413B`: the shell frame. Without a page the tick keeps its motion-only
    // slice — no probe, no pixel passes — which is the divergence `tick`
    // registers on its own entry. With one it runs the routine's whole `$5EAC`
    // body: the entry erase (`$5ECA`), the per-step `$5F70` probe on the page
    // the erase has already modified, the ordered para/bomb/flier parity tests,
    // the hit tails (bursts, sound pair, score with its two `$5C12` digit
    // passes, RNG, cursor) and the exit draw (`$5F9B`) on the byte the record
    // is about to store. This is the leg's first drawer-and-collision role: on a
    // dark page the erase *lights* the entry pixel, and a shell retired by a hit
    // leaves it lit, because `$5FBB` writes the record only.
    match page_frame.as_mut() {
        Some(pf) => {
            let flier_bitmaps = shell_flier_sub_images(pf.flier_bitmaps);
            let page = &mut *pf.page;
            let mut world = ShellCollisionWorld {
                paras: &mut snapshot.paras,
                bombs: &mut snapshot.bombs,
                fliers: &mut snapshot.fliers,
                flier_bitmaps: &flier_bitmaps,
            };
            let mut tails = ShellTails {
                shrapnel: &mut snapshot.shrapnel,
                rng: &mut snapshot.rng_state,
                score: &mut snapshot.score,
                sound: &mut snapshot.sound_pair,
                shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                report: ShellTailReport::default(),
            };
            update_shells_with_page_and_tails(
                &mut snapshot.shells,
                snapshot.is_steerable,
                snapshot.current_gun_angle,
                &mut world,
                &mut tails,
                page,
            );
        }
        None => update_shells(
            &mut snapshot.shells,
            snapshot.is_steerable,
            snapshot.current_gun_angle,
        ),
    }
    // `$69D6` republishes the sound mute gate `$6CD7` from scratch every frame
    // (live records at frame start, so one retiring this frame still counts).
    // It is an exported byte — the player `$6C5C` gates on it — so the tick
    // writes it back instead of dropping it.
    // `$6A61-$6A7C`: the bomb detonation tail — a record whose post-motion y
    // reached the gun floor (`$AC`) retires, spawns its type-3 shrapnel
    // burst and arms the gun-destroy timer (`$42E8` ← `$FF`), which the
    // frame's gun-timer tail consumes as its explode edge (the machine's
    // `$52EE`/`$41E8` run after `$69D6` in the same frame). With a page the
    // tail's `$81` input is the draw pass's own answer, computed in the same
    // call; without one the frame reports no contact and registers that on
    // its own entry (see [`tick`] versus [`tick_with_screen`]).
    let bomb_frame = match page_frame.as_mut() {
        // 【P112a】The frame runs the machine's own interleaving, including the
        // `$6AE2` kill scan, with the window the shells just left behind: the
        // table is `$42F5 + 9*i` and the scan walks it at `$42F5 + 5*i` (P111a),
        // so the argument is a *view* of `snapshot.shells`, derived here rather
        // than kept as a second copy. Deriving it once at the segment entry is
        // exact, not an approximation: the scan reads offsets `0..=38` while a
        // kill writes offsets `40..=75` (`$431D + 5*i`), so no kill can change a
        // byte a later slot's scan is about to read, and the eight twin bytes are
        // distinct — the twin writes below are order-independent.
        Some(pf) => {
            let mut window =
                BombScanWindow::from_shell_records(&snapshot.shells, snapshot.shell_window_tail);
            let mut world = BombFrameWorld {
                shrapnel: &mut snapshot.shrapnel,
                rng: &mut snapshot.rng_state,
                shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                exploding_gun_counter: &mut snapshot.exploding_gun_counter,
                score: &mut snapshot.score,
                sound: &mut snapshot.sound_pair,
            };
            let frame = bomb_frame_with_screen_and_scan(
                pf.page,
                &mut snapshot.bombs,
                &mut window,
                &mut world,
            );
            for kill in frame.killed() {
                zero_shell_twin(
                    &mut snapshot.shells,
                    &mut snapshot.shell_window_tail,
                    kill.scan_slot,
                );
            }
            BombScreenFrame {
                active_count: frame.active_count,
                video_contact: frame.video_contact,
            }
        }
        None => {
            let frame = update_bombs(&mut snapshot.bombs);
            bomb_detonation_step(
                &mut snapshot.bombs,
                &mut BombDetonationWorld {
                    shrapnel: &mut snapshot.shrapnel,
                    rng: &mut snapshot.rng_state,
                    shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                    exploding_gun_counter: &mut snapshot.exploding_gun_counter,
                },
                [false; BOMB_SLOTS],
                // 【P199c】The motion-only tick has no page and therefore no axis to
                // date a burst on; the chain stays the named gap rather than taking
                // a position of zero.
                None,
            );
            BombScreenFrame {
                active_count: frame.active_count,
                video_contact: [false; BOMB_SLOTS],
            }
        }
    };
    snapshot.active_bomb_count = bomb_frame.active_count;
    // `$4141`: the drop-event gate. DEC `$42D6`; at zero the machine reloads
    // `$15` and calls the drop routines — the paratrooper half (`$441C`)
    // first, then the bomb half (`$6928`), exactly like the `$414B`/`$414E`
    // JSR pair. The gate reads the flier records before `update_fliers`
    // moves them and the para records after `update_paras` released this
    // frame's landing slots, mirroring the machine's `$412F`-group
    // ordering.
    snapshot.drop_event_counter = snapshot.drop_event_counter.wrapping_sub(1);
    if snapshot.drop_event_counter == 0 {
        snapshot.drop_event_counter = 0x15;
        let rng_steps = update_para_drop(
            &snapshot.fliers,
            snapshot.sabotage_side,
            snapshot.delay_counter,
            snapshot.bomber_mode,
            &mut ParaDropWorld {
                paras: &mut snapshot.paras,
                rng: &mut snapshot.rng_state,
                ground: &snapshot.ground,
                wave_counter: snapshot.wave_counter,
                para_drop_threshold: snapshot.para_drop_threshold,
            },
        );
        // 【P197a】The routine drew no page, but the machine stored the RNG word
        // from inside it; only the frame knows when.
        note_rng_stores(&mut page_frame, rng_steps);
        update_bomb_drop(
            &snapshot.fliers,
            snapshot.bomber_mode,
            snapshot.delay_counter,
            &mut snapshot.bombs,
            &mut snapshot.bomb_drop_counter,
        );
    }
    // `$6368` runs **inside** `update_fliers`, per slot, between the prologue's
    // latches/mirrors and the velocity integration at `$6304`. The prologue
    // copies current into `old_*` itself (`$62A4`/`$62D8`/`$62EC`/`$62F9`) after
    // latching the erase pose from the old fields, and only the drawer's `rts`
    // is followed by motion — so the page side has to run before
    // [`update_fliers`], whose own mirror is that prologue and whose motion is
    // `$6304+`. Slots ascend exactly as the routine's `X` does (0, 10, 20, 30),
    // and each slot's two legs land before the next slot's.
    if let Some(pf) = page_frame.as_mut() {
        for (slot, flier) in snapshot.fliers.iter().enumerate() {
            let legs = pf.flier_legs[slot];
            // The routine's two gates, independently: `$63AC lda $79 / beq` and
            // `$63DD lda $7A / beq`.
            let erase = (flier.old_status != 0).then_some(FlierPose {
                row: flier.old_y,
                column: flier.old_x_column,
                art: &legs.erase,
            });
            let draw = (flier.status != 0).then_some(FlierPose {
                row: flier.y,
                column: flier.x_column,
                art: &legs.draw,
            });
            let _ = pf.page.flier_swing_pass(erase, draw);
        }
    }
    let frame = update_fliers(&mut snapshot.fliers);
    snapshot.active_bomber_count = frame.bomber_count;
    // `$628A` closes with `LDA $6429; ASL; ASL; STA $6429` — the RAM byte is
    // the rotor-sound word (helicopter count × 4), not the raw count. The
    // snapshot projects RAM, so the write-back carries the scale; the flier
    // fixture pins the invariant `helicopter_count * 4`.
    snapshot.helicopter_count = frame.helicopter_count.wrapping_mul(4);
    // The rotor delay below the flier loop reads the byte this just wrote,
    // so the frame's rotor strobes come from the scaled word (P114a).
    let rotor = rotor_strobes(snapshot.helicopter_count);
    // 【P174a】the rotor busy-wait's burst, counted by the word the flier pass just wrote
    // and placed where the flier pass left the page — the machine runs `$6360` at the tail
    // of `$628A`'s loop, after all four slots have drawn.
    note_sound_burst(&mut page_frame, SoundSite::Rotor, rotor);
    // `$427D`: check_button #2 — inside `do_updates`, right after
    // `update_fliers` (the machine's `make_sounds`/`update_shrapnel`
    // follow). A fire request runs the `$4258` JSR.
    let fire = check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut snapshot.paddle_sel_flag,
            button_fire_counter: &mut snapshot.button_fire_counter,
        },
        snapshot.paddle_num,
        input.paddle_buttons,
    );
    if fire {
        fire_shell_now(snapshot, page_frame.as_mut().map(|pf| &mut *pf.page));
    }
    // `$4280`: `make_sounds` **call B**, hidden inside `do_updates` and visible
    // in the machine only as a second `$6C5C` entry (the semantic machine runs
    // it inside one outer step, so a PC probe counts one call per frame and
    // reads two). Its gates are this frame's: `$6CD7` above came from this
    // frame's `$69D6` and `$42D5` from this frame's `$628A`.
    let gate_b = SoundGate {
        mute: snapshot.active_bomb_count,
        idle_arm: snapshot.active_bomber_count,
    };
    let call_b = advance_sound(&mut snapshot.sound_pair, gate_b);
    // 【P174a】and call B's, behind the flier pass — `$4280` sits after the `$628A`/`$6360`
    // pair inside `do_updates`, so on this axis it cannot land before [`SoundSite::Rotor`].
    note_sound_burst(&mut page_frame, SoundSite::CallB, call_strobes(call_b));
    // `$52EE` runs last in the machine's frame (inside `do_updates`, after
    // the `$412F` group), so it sees the fragments `update_paras` spawned
    // this frame — and the RNG they left behind — exactly like the machine.
    // With a page in the frame (P77g) the routine runs **whole**: the `$52F2`
    // erase pass over the `old_*` mirrors, then per slot the `$5402` reload,
    // the `$5460` gate against the page the earlier slots have already drawn
    // on, the para/flier parity legs and their tails (burst, score with its
    // `$5C12` digit passes), the `$5362` draw and the physics. Without one it
    // stays the P46 motion-only slice, which sees neither the page nor the
    // collisions — that difference is a registered divergence, not a bug.
    match page_frame.as_mut() {
        Some(pf) => {
            let page = &mut *pf.page;
            let mut world = ShrapnelPageWorld {
                paras: &mut snapshot.paras,
                fliers: &mut snapshot.fliers,
            };
            let mut tails = ShrapnelTails {
                score: &mut snapshot.score,
                shrapnel_cursor: &mut snapshot.shrapnel_cursor,
                report: ShrapnelTailReport::default(),
            };
            update_shrapnel_with_page_and_tails(
                &mut snapshot.shrapnel,
                &mut snapshot.rng_state,
                snapshot.exploding_gun_counter,
                &mut world,
                &mut tails,
                page,
            );
        }
        None => update_shrapnel(
            &mut snapshot.shrapnel,
            &mut snapshot.rng_state,
            snapshot.exploding_gun_counter,
        ),
    }

    // `$4157-$415C`: the gun redraw — while the gun-destroy timer is zero the
    // machine calls `redraw_gun` (`$4624`), whose tail is `LDA $42EA; STA $42E9`:
    // the old angle latches the current angle as it stands. With a page in the
    // frame (P77c) the redraw's other half runs too — [`Screen::gun_swing_pass`]
    // is the routine's single `eor/sta` per byte, so the twelve rows under the
    // scoreboard follow the turret instead of keeping whatever the first frame
    // painted. At the frame boundary the old angle therefore trails the current
    // one by exactly the `$41CA` rotation step below (which runs after this
    // point); while the timer is nonzero the machine's `BNE` skips the redraw
    // entirely — no XOR *and* no latch — which is what keeps a destroyed gun
    // erased on the page for the whole `$64`-frame timer.
    if snapshot.exploding_gun_counter == 0 {
        if let Some(pf) = page_frame.as_mut() {
            pf.page
                .gun_swing_pass(snapshot.old_gun_angle, snapshot.current_gun_angle);
        }
        snapshot.old_gun_angle = snapshot.current_gun_angle;
    }

    // `$415C`: check_button #3 — after `do_updates` returns, right before
    // the `$415F` flier-create gate. A fire request runs the `$4258` JSR.
    let fire = check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut snapshot.paddle_sel_flag,
            button_fire_counter: &mut snapshot.button_fire_counter,
        },
        snapshot.paddle_num,
        input.paddle_buttons,
    );
    if fire {
        fire_shell_now(snapshot, page_frame.as_mut().map(|pf| &mut *pf.page));
    }
    // `$415F`: the flier-create gate — outside the `$4263` group, so it
    // runs every frame. DEC `$42D7`; at zero the machine reloads `$0A` and
    // calls try_create_flier (`$619A`), which reads the flier records
    // `update_fliers` moved above and spawns into the first free slot.
    snapshot.flier_create_counter = snapshot.flier_create_counter.wrapping_sub(1);
    if snapshot.flier_create_counter == 0 {
        snapshot.flier_create_counter = 0x0A;
        let rng_steps = update_flier_create(
            &mut snapshot.fliers,
            &mut snapshot.rng_state,
            snapshot.sabotage_side,
            snapshot.delay_counter,
            snapshot.bomber_mode,
            snapshot.wave_counter,
            snapshot.flier_create_threshold,
        );
        // 【P197a】The routine drew no page, but the machine stored the RNG word
        // from inside it; only the frame knows when.
        note_rng_stores(&mut page_frame, rng_steps);
    }

    // `$416C-$41BA`: the turret input ports — the keyboard scan and the
    // paddle movement detection — run between the flier-create gate and the
    // turret rotation step, exactly where the machine runs them. The raw
    // readings arrive through `input`; the fire branch (a strobed key that
    // is neither `$C4` nor `$C6` → `JSR $5DEA` fire_shell, itself gated on
    // `$42E8 == 0`) runs [`fire_shell_step`] here.
    let fire_requested = turret_input_step(
        &mut TurretInputWorld {
            desired_gun_angle: &mut snapshot.desired_gun_angle,
            paddle_prev: &mut snapshot.paddle_prev,
            paddle_num: &mut snapshot.paddle_num,
            paddle_sel_flag: &mut snapshot.paddle_sel_flag,
        },
        input,
    );
    if fire_requested {
        // `$419E`: the JSR the fire key performs.
        fire_shell_now(snapshot, page_frame.as_mut().map(|pf| &mut *pf.page));
    }

    // `$41CA`: the turret rotation step — move the current gun angle at most
    // four units toward the desired angle (`$42E1`). The machine runs this
    // after the keyboard/paddle input (which updates `$42E1`) and before the
    // gun-timer check; the desired angle is the one the input step above
    // left in the snapshot, so the domain step is the same signed-delta
    // clamp the machine performs.
    snapshot.current_gun_angle =
        gun_turn_step(snapshot.current_gun_angle, snapshot.desired_gun_angle);

    // `$41E8-$4204`: the gun-timer tail — the frame's last bytes. A zero
    // timer jumps straight back to `MAIN`; the `$FF` edge explodes the gun
    // (angle zero, shrapnel spawn, timer reload `$64`); the DEC then ends
    // the frame — a zero result leaves the machine for `warm_init` ($400E).
    // The tick cannot leave the frame, so the restart arrives as warm init's
    // first deterministic actions (the high-score copy, then the `$402C`
    // reprint of the attract page) plus the sticky `awaits_key` flag.
    match gun_timer_step(&mut GunTimerWorld {
        exploding_gun_counter: &mut snapshot.exploding_gun_counter,
        current_gun_angle: &mut snapshot.current_gun_angle,
        old_gun_angle: &mut snapshot.old_gun_angle,
        screen: page_frame.as_mut().map(|pf| &mut *pf.page),
        shrapnel: &mut snapshot.shrapnel,
        shrapnel_cursor: &mut snapshot.shrapnel_cursor,
        rng: &mut snapshot.rng_state,
        gun_base_drawn: &mut snapshot.gun_base_drawn,
    }) {
        GunTimerOutcome::Continued => {}
        GunTimerOutcome::Restart => {
            snapshot.high_score = promote_high_score(snapshot.score, snapshot.high_score);
            // `$4020-$4029` 的择优刚做完，紧接着一枚 `$402C JSR $6D8C` 把吸引页**重印**
            // 一遍——印的是**活分数**，不是开机那一版（【P84a】）。这一页不在快照里
            // （只有 [`Game`](crate::Game) 持页），所以这一帧把重印**声明**出来：
            // 这一帧之后机器页上写着的就是这一对，【P268a】的口径 A 从 RAM 读得出它。
            // 页本身由 [`Game::warm_init`](crate::Game::warm_init) 在同一帧补画。
            snapshot.printout = Some(Printout {
                score: snapshot.score,
                high_score: snapshot.high_score,
            });
            snapshot.awaits_key = true;
        }
    }

    FrameReport {
        sound: FrameSound {
            call_a,
            call_b,
            rotor_strobes: rotor,
        },
        reseat,
        para_landing_debt,
    }
}

/// `$4258`/`$419E`: the JSR the fire requests perform — allocate a shell
/// at the current gun angle. The allocation result is internal (the
/// machine's callers ignore it too): the check_button reload happens
/// whatever it decides, and the keyboard branch has nothing after it.
fn fire_shell_now(snapshot: &mut DomainSnapshot, screen: Option<&mut Screen>) {
    // The tail reads the frame's real pair: `$5E69 lda $6CD5` / `$5E6C bmi` /
    // `$5E6E cmp #$01` arms `1/0` only while the pair is idle or already
    // sounding effect 1, so a shot fired over a landing's `7/0` leaves the pair
    // alone (P69b-1 documented this; the tick could not honour it while it
    // lent a local idle pair).
    fire_shell_step(&mut FireWorld {
        shells: &mut snapshot.shells,
        gun_angle: snapshot.current_gun_angle,
        exploding_gun_counter: snapshot.exploding_gun_counter,
        rng: &mut snapshot.rng_state,
        score: &mut snapshot.score,
        // P77b: a page-carrying frame hands its page to the fire leg, so the
        // muzzle flash and `$5E7B`'s `JSR $5BE6` scoreboard redraws run in the
        // frame; the page-less tick still passes `None` (see `FireWorld::screen`).
        screen,
        sound: &mut snapshot.sound_pair,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{Bomb, Flier, Para, Shell, Shrapnel};
    use crate::score::{Bcd16, Fixed8x8};
    use crate::state::{BOMB_SLOTS, FLIER_SLOTS, PARA_SLOTS, SHELL_SLOTS};
    use crate::updates::FLIER_ROWS;

    #[test]
    fn tick_on_an_empty_snapshot_steps_the_shrapnel_rng_the_gates_the_frame_head_and_the_input_ports(
    ) {
        let mut snapshot = DomainSnapshot::default();
        let before = snapshot.clone();
        tick(&mut snapshot, GunInput::default());
        // The empty frame still steps the shrapnel RNG fourteen times: the
        // machine's `$52EE` loop runs the step for every slot, status or
        // not (0x0000 + 0x39CC + 13 × 0x39CB = 0x291B). Every other record
        // stays put.
        assert_eq!(snapshot.rng_state, 0x291B);
        // The `$42D6` gate counts down: the default `$00` wraps to `$FF`,
        // so the gate never fires on an empty frame and the RNG is untouched
        // by it.
        assert_eq!(snapshot.drop_event_counter, 0xff);
        // The `$42D7` flier-create gate wraps the same way — neither gate
        // fires on an empty frame, and neither steps the RNG.
        assert_eq!(snapshot.flier_create_counter, 0xff);
        // The frame head (`$40B4`) opened the frame: delay = 0 and
        // bomber = 0 fall through to the mode counters, so `$42E2`
        // increments once (`$42E3` untouched).
        assert_eq!(snapshot.heli_mode_counter, 1);
        // The input ports (`$416C`/`$41A1`) ran: no key (bit 7 of `$C000`
        // clear), the paddle count 0 normalizes to `$34`
        // (`read_paddle_value(0)`) and the diff `$34 - $00` is a big move —
        // the reading latches into `$42DC`, drives the desired angle and
        // sets the sel flag.
        assert_eq!(snapshot.desired_gun_angle, 0x34);
        assert_eq!(snapshot.paddle_prev, [0x34, 0]);
        assert_eq!(snapshot.paddle_sel_flag, 1);
        assert_eq!(snapshot.paddle_num, 0);
        // The turret step (`$41CA`) followed the input: the diff `$34 -
        // $00` clamps to +4.
        assert_eq!(snapshot.current_gun_angle, 4);
        let mut rest = snapshot.clone();
        rest.rng_state = before.rng_state;
        rest.drop_event_counter = before.drop_event_counter;
        rest.flier_create_counter = before.flier_create_counter;
        rest.heli_mode_counter = before.heli_mode_counter;
        rest.desired_gun_angle = before.desired_gun_angle;
        rest.current_gun_angle = before.current_gun_angle;
        rest.paddle_prev = before.paddle_prev;
        rest.paddle_sel_flag = before.paddle_sel_flag;
        assert_eq!(rest, before);
        assert_eq!(snapshot.active_bomber_count, 0);
    }

    #[test]
    fn tick_drops_a_para_when_the_drop_counter_hits_zero() {
        let mut snapshot = DomainSnapshot::default();
        // One rightward flier on row 0 (`$04`), column 10: the gate's plan
        // is row 0, col 11 — inside the row-0 window `$05..=$22` — and the
        // RNG XOR clears any threshold.
        snapshot.fliers[0] = Flier {
            old_status: 2,
            old_y: 0x04,
            old_x_column: 10,
            status: 2,
            y: 0x04,
            x_column: 10,
            ..Flier::default()
        };
        snapshot.para_drop_threshold = 0xff;
        snapshot.drop_event_counter = 1;
        tick(&mut snapshot, GunInput::default());
        // The gate fired: the counter reloaded to `$15` and the para landed
        // ten pixels under its flier with the row-0 fall distance.
        assert_eq!(snapshot.drop_event_counter, 0x15);
        assert_eq!(snapshot.paras[0].x, 11);
        assert_eq!(snapshot.paras[0].status, 0x85);
        assert_eq!(snapshot.paras[0].y, 0x0e);
        assert_eq!(snapshot.paras[0].old_status, 0);
        assert_eq!(snapshot.paras[1], Para::default());
    }

    #[test]
    fn tick_drops_a_bomb_when_the_drop_counter_hits_zero() {
        let mut snapshot = DomainSnapshot::default();
        // One rightward bomber below the top row, column 5: the gate's drop
        // point is column 8, and a lower-row candidate skips the lane check
        // entirely. Bomber mode is live, the delay cleared and `$42DB` at 4.
        snapshot.fliers[0] = Flier {
            old_status: 6,
            old_y: 0x12,
            old_x_column: 5,
            old_x_pixel: 0x20,
            status: 6,
            x_velocity: 3,
            ..Flier::default()
        };
        snapshot.bomber_mode = 1;
        snapshot.bomb_drop_counter = 4;
        snapshot.drop_event_counter = 1;
        tick(&mut snapshot, GunInput::default());
        // The gate fired: `$42D6` reloaded to `$15`, the bomb seeded from
        // the flier into the first free record (slot 1) and `$42DB` stepped
        // down to 3.
        assert_eq!(snapshot.drop_event_counter, 0x15);
        assert_eq!(snapshot.bomb_drop_counter, 3);
        assert_eq!(
            snapshot.bombs[1],
            Bomb {
                status: 3,
                x_lo: 0x20,
                x_hi: 8,
                y: 0x1D,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(snapshot.bombs[0], Bomb::default());
    }

    #[test]
    fn tick_does_not_drop_while_the_drop_counter_is_above_zero() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.fliers[0] = Flier {
            old_status: 2,
            old_y: 0x04,
            old_x_column: 10,
            status: 2,
            y: 0x04,
            x_column: 10,
            ..Flier::default()
        };
        snapshot.para_drop_threshold = 0xff;
        snapshot.drop_event_counter = 5;
        tick(&mut snapshot, GunInput::default());
        // DEC only: `$05` → `$04`, no reload, no drop.
        assert_eq!(snapshot.drop_event_counter, 4);
        assert_eq!(snapshot.paras[0], Para::default());
    }

    #[test]
    fn tick_creates_a_flier_when_the_create_counter_hits_zero() {
        let mut snapshot = DomainSnapshot {
            flier_create_counter: 1,
            flier_create_threshold: 0xff,
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        // The `$42D7` gate fired: the counter reloaded to `$0A` and the
        // spawn draw — the shrapnel-stepped RNG low byte `$5E`, even →
        // rightward — seeded slot 0 on row 0.
        assert_eq!(snapshot.flier_create_counter, 0x0a);
        assert_eq!(
            snapshot.fliers[0],
            Flier {
                y: FLIER_ROWS[0],
                x_column: 0xFE,
                x_velocity: 3,
                status: 2,
                ..Flier::default()
            }
        );
    }

    #[test]
    fn tick_does_not_create_while_the_create_counter_is_above_zero() {
        let mut snapshot = DomainSnapshot {
            flier_create_counter: 2,
            flier_create_threshold: 0xff,
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        // DEC only: `$02` → `$01`, no reload, no spawn.
        assert_eq!(snapshot.flier_create_counter, 1);
        assert_eq!(snapshot.fliers, [Flier::default(); FLIER_SLOTS]);
    }

    #[test]
    fn tick_turns_the_gun_toward_the_desired_angle() {
        let mut snapshot = DomainSnapshot {
            current_gun_angle: 0,
            desired_gun_angle: 10,
            // Neutral paddle state: the count-0 reading `$34` matches
            // `$42DC`, so the input step's SmallMove sees the sel flag set
            // and leaves the desired angle untouched — this test pins the
            // turret step, not the input ports.
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        // Delta 10 clamps to +4: the gun moves four units toward the target.
        assert_eq!(snapshot.current_gun_angle, 4);
    }

    #[test]
    fn tick_turns_the_gun_toward_a_lower_desired_angle() {
        let mut snapshot = DomainSnapshot {
            current_gun_angle: 10,
            desired_gun_angle: 0,
            // Neutral paddle state, as above.
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        // Delta −10 clamps to −4: the gun moves four units down.
        assert_eq!(snapshot.current_gun_angle, 6);
    }

    #[test]
    fn tick_aims_the_gun_with_the_left_key() {
        let mut snapshot = DomainSnapshot {
            desired_gun_angle: 0x20,
            // Neutral paddle state keeps the input ports' paddle half quiet
            // (diff 0, sel flag set): the move comes from the keyboard only.
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        tick(
            &mut snapshot,
            GunInput {
                keyboard: 0xc4,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        // `$C4`: desired +6 ($20 → $26); the turret follows by +4.
        assert_eq!(snapshot.desired_gun_angle, 0x26);
        assert_eq!(snapshot.current_gun_angle, 4);
    }

    #[test]
    fn tick_fires_a_shell_when_a_fire_key_presses() {
        let mut snapshot = DomainSnapshot {
            // fire_shell reads the current angle — the default 0 is
            // outside the 4..=52 contract; seed a mid-range angle.
            current_gun_angle: 0x20,
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        tick(
            &mut snapshot,
            GunInput {
                keyboard: 0xc1,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        // A key that is neither aim key runs fire_shell (`$419E`): the
        // first free record wakes with the angle-$20 muzzle state.
        assert_eq!(
            snapshot.shells[0],
            Shell {
                active: 1,
                x: Fixed8x8::new(0x7d, 0),
                y: Fixed8x8::new(0x9c, 0),
                dx: Fixed8x8::new(0xff, 0xc5),
                dy: Fixed8x8::new(0x00, 0xf9),
            }
        );
        assert!(snapshot.shells[1..].iter().all(|shell| !shell.is_active()));
    }

    #[test]
    fn tick_does_not_fire_while_the_gun_timer_gates_the_routine() {
        let mut snapshot = DomainSnapshot {
            current_gun_angle: 0x20,
            exploding_gun_counter: 1,
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        tick(
            &mut snapshot,
            GunInput {
                keyboard: 0xc1,
                ..GunInput::default()
            },
        );
        // `$5DEA-$5DED`: the nonzero timer returns before the slot scan —
        // no record wakes. The frame tail then DECs the timer to zero, so
        // the restart flag rides along (the tail slice lands below).
        assert!(snapshot.shells.iter().all(|shell| !shell.is_active()));
        assert!(snapshot.awaits_key);
        assert_eq!(snapshot.exploding_gun_counter, 0);
    }

    /// 【P268a】死亡那一帧把 `$402C` 的重印**声明**出来——不靠 `Game`、不靠页。
    ///
    /// 这台 `tick` 不持页，所以页本身它画不出来；它要负责的是**页上写着哪一对**这一枚
    /// 读数（[`DomainSnapshot::printout`]）：`sabotage-semantic` 的口径 A 能从机器 RAM
    /// 现读出这一对，逐帧比给域看，所以这一枚必须在**同一帧**由域自己声明，否则边界帧
    /// 就成了机器反驳域的第一处（正是本批抓到的那处）。两半都要：不死的那一帧不许动它
    /// ——一条还在打的命不重印，页上还是上一次印的那一对。
    #[test]
    fn the_death_frame_claims_the_reprint_of_the_live_score() {
        // `0042 > 0005`: `$4020-$4029` copies first, then `$402C` prints the **live**
        // pair — so the claim after the death frame is `(0042, 0042)`, and neither
        // half of it is the pair the adopted page came in with.
        let mut snapshot = DomainSnapshot {
            score: Bcd16::new(0x42, 0x00),
            high_score: Bcd16::new(0x05, 0x00),
            printout: Some(Printout {
                score: Bcd16::ZERO,
                high_score: Bcd16::new(0x05, 0x00),
            }),
            current_gun_angle: 0x20,
            exploding_gun_counter: 1,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert!(snapshot.awaits_key, "the tail's DEC ended the life");
        assert_eq!(
            snapshot.printout,
            Some(Printout {
                score: Bcd16::new(0x42, 0x00),
                high_score: Bcd16::new(0x42, 0x00),
            }),
            "★死亡那一帧声明的还是收养时那一版：`$402C` 印的是**活分数**，且择优在它之前"
        );

        // The other half: a frame that keeps playing claims nothing. Same snapshot
        // shape, but the tail DECs from a reloaded timer — `Continued`, no reprint.
        let mut living = DomainSnapshot {
            exploding_gun_counter: 0x0a,
            // ★`..snapshot` 会把上一半刚抬起的等待闩一起抄过来——这条要的是**还在打**的
            // 那一帧，闩必须自己放下，否则测的是「已死的会话」而不是「没死的帧」。
            awaits_key: false,
            ..snapshot
        };
        living.printout = Some(Printout {
            score: Bcd16::new(0x42, 0x00),
            high_score: Bcd16::new(0x42, 0x00),
        });
        let carried = living.printout;
        tick(&mut living, GunInput::default());
        assert!(
            !living.awaits_key,
            "this frame was supposed to keep the life alive"
        );
        assert_eq!(
            living.printout, carried,
            "★一条还在打的命重印了页：机器整条命只在死亡与开机两处印这一页"
        );
    }

    #[test]
    fn the_gun_timer_tail_decays_and_the_ff_edge_explodes() {
        // `$FF`: the tail explodes the gun — the angle goes to zero, the
        // burst spawns, the timer reloads `$64` and the DEC lands on `$63`:
        // the frame continues, no restart.
        let mut snapshot = DomainSnapshot {
            current_gun_angle: 0x20,
            desired_gun_angle: 0x20,
            exploding_gun_counter: 0xff,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.current_gun_angle, 0);
        assert_eq!(snapshot.exploding_gun_counter, 0x63);
        assert!(snapshot
            .shrapnel
            .iter()
            .any(|fragment| fragment.status != 0));
        assert!(!snapshot.awaits_key);
        assert_eq!(snapshot.high_score, Bcd16::ZERO);
    }

    /// 【P291】The post-explode zero window is a single frame: the `$FF` edge
    /// zeroes the angle and reloads the timer together, and the gate-free
    /// tracking step (`$41CA`) lifts the zero back to 4 — `gun_turn_step(0,
    /// desired)` clamps the delta to +4 — on the very next frame. The P53
    /// seed sweep is what pins this against the real ROM (every countdown
    /// frame diffs `current_gun_angle`); this witness pins the domain's half.
    #[test]
    fn the_zero_window_after_an_explosion_is_a_single_frame() {
        let mut snapshot = DomainSnapshot {
            current_gun_angle: 0x20,
            desired_gun_angle: 0x20,
            exploding_gun_counter: 0xff,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.current_gun_angle, 0, "the edge zeroes the angle");
        assert_eq!(snapshot.exploding_gun_counter, 0x63);
        tick(&mut snapshot, GunInput::default());
        assert_eq!(
            snapshot.current_gun_angle, 4,
            "the gate-free tracking step lifted the zero back — the window closed"
        );
        assert_eq!(snapshot.exploding_gun_counter, 0x62);
        assert_eq!(
            snapshot.old_gun_angle, 0,
            "the skipped redraw leaves the latch on the explode edge's zero"
        );
    }

    #[test]
    fn a_bomb_reaching_the_gun_floor_detonates_and_arms_the_gun_timer() {
        let mut snapshot = DomainSnapshot {
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        // One bomb one row above the `$AC` floor: the motion slice lands it
        // on the floor and the detonation tail fires.
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 4,
            x_hi: 25,
            y: 0xab,
            ..Bomb::default()
        };
        tick(&mut snapshot, GunInput::default());
        // The tail retires the bomb and arms the timer; the frame's
        // gun-timer tail then consumes the `$FF` edge — the angle goes to
        // zero, the bursts spawn, the timer reloads `$64` and DECs to `$63`:
        // bomb detonation, gun explosion and the shrapnel motion step all
        // land inside one tick.
        assert_eq!(snapshot.bombs[0].status, 0);
        assert_eq!(snapshot.bombs[0].y, 0xac);
        assert_eq!(snapshot.current_gun_angle, 0);
        assert_eq!(snapshot.exploding_gun_counter, 0x63);
        assert!(snapshot
            .shrapnel
            .iter()
            .any(|fragment| fragment.status != 0));
    }

    #[test]
    fn a_bomb_in_the_contact_band_stays_active_in_the_tick() {
        // The tick has no screen model, so the `$81` contact flag is
        // `false`: a bomb that lands in the `[$9B, $AC)` contact band stays
        // active (the registered divergence — the positional leg still
        // fires at `$AC`).
        let mut snapshot = DomainSnapshot {
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 4,
            x_hi: 25,
            y: 0x9f,
            ..Bomb::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.bombs[0].status, 1);
        assert_eq!(snapshot.bombs[0].y, 0xa0);
        assert_eq!(snapshot.exploding_gun_counter, 0);
        assert!(snapshot
            .shrapnel
            .iter()
            .all(|fragment| fragment.status == 0));
    }

    #[test]
    fn the_timer_expiry_promotes_the_score_and_raises_the_restart_flag() {
        // `$01`: the DEC hits zero — the machine would leave for warm
        // init. The tick copies the score into the high score (warm init's
        // first deterministic action) and raises the sticky flag. No explode
        // edge, so the angle and the empty board stay.
        let mut snapshot = DomainSnapshot {
            score: Bcd16::new(0x34, 0x12),
            high_score: Bcd16::ZERO,
            current_gun_angle: 0x20,
            desired_gun_angle: 0x20,
            exploding_gun_counter: 1,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert!(snapshot.awaits_key);
        assert_eq!(snapshot.high_score, Bcd16::new(0x34, 0x12));
        assert_eq!(snapshot.exploding_gun_counter, 0);
        assert_eq!(snapshot.current_gun_angle, 0x20);
        assert!(snapshot
            .shrapnel
            .iter()
            .all(|fragment| !fragment.is_active()));
    }

    #[test]
    fn the_restart_copy_spares_a_beaten_high_score() {
        let mut snapshot = DomainSnapshot {
            score: Bcd16::new(0x11, 0x00),
            high_score: Bcd16::new(0x00, 0x34),
            exploding_gun_counter: 1,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert!(snapshot.awaits_key);
        assert_eq!(snapshot.high_score, Bcd16::new(0x00, 0x34));
    }

    #[test]
    fn tick_flips_the_wave_when_the_mode_counters_wrap() {
        let mut snapshot = DomainSnapshot {
            // `$42E2` = `$FF`, `$42E3` = 2: the frame head wraps both mode
            // counters, loads delay ← 6 and advances the wave counter from
            // 5 to 6 — the flip re-arms the bomber wave.
            heli_mode_counter: 0x02ff,
            wave_counter: 5,
            difficulty: 3,
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.heli_mode_counter, 0);
        assert_eq!(snapshot.delay_counter, 0x64);
        assert_eq!(snapshot.wave_counter, 1);
        assert_eq!(snapshot.bomber_mode, 0x64);
        assert_eq!(snapshot.bomb_drop_counter, 16);
        assert_eq!(snapshot.difficulty, 3);
    }

    #[test]
    fn tick_advances_fliers_and_refreshes_the_bomber_count() {
        let mut snapshot = DomainSnapshot {
            // Stale on purpose: the flier recount overwrites it.
            active_bomber_count: 7,
            ..DomainSnapshot::default()
        };
        snapshot.fliers[0] = Flier {
            status: 8,
            x_column: 10,
            x_pixel: 6,
            x_velocity: 1,
            y_velocity: 2,
            ..Flier::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.active_bomber_count, 1);
        assert_eq!(snapshot.fliers[0].x_column, 11);
        assert_eq!(snapshot.fliers[0].x_pixel, 0);
        assert_eq!(snapshot.fliers[0].y, 2);
        assert_eq!(snapshot.fliers[FLIER_SLOTS - 1], Flier::default());
    }

    #[test]
    fn tick_with_screen_matches_the_page_less_tick_while_nothing_is_lit() {
        // The page entry is the same frame: with a dark page and one falling
        // bomb, every snapshot field the page-less tick writes comes out equal,
        // and the only difference is that the page now carries the sprite.
        let make = || {
            let mut bombs = [Bomb::default(); BOMB_SLOTS];
            bombs[0] = Bomb {
                status: 1,
                x_lo: 3,
                x_hi: 10,
                y: 100,
                ..Bomb::default()
            };
            DomainSnapshot {
                bombs,
                ..DomainSnapshot::default()
            }
        };
        let mut pageless = make();
        let mut carried = make();
        let mut page = Screen::new();
        tick(&mut pageless, GunInput::default());
        tick_with_screen(
            &mut carried,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        assert_eq!(pageless, carried, "the page changed a non-screen field");
        assert!(
            page.page().iter().any(|byte| *byte != 0),
            "the page entry did not draw the bomb"
        );
    }

    /// The frame the gun swing lives in: a dark page, an empty field and a turret
    /// that has turned. Nothing else in such a frame writes the page — the same
    /// snapshot with the turret standing paints **zero** bytes — so whatever lights
    /// up here is the redraw and nothing else.
    ///
    /// The paddle state is seeded neutral (`$42DC/$42DD` already hold the reading
    /// the default `paddle_count` of `0` normalizes to, and the sel flag is set)
    /// for the same reason `tick_aims_the_gun_with_the_left_key` seeds it: with the
    /// all-zero default the `$41A1` move detection sees the very first reading as
    /// a real move, drives the desired angle to `$34` and the `$41CA` step turns
    /// the turret +4 — which would make these frames test the paddle path instead
    /// of the redraw.
    fn swinging_gun_snapshot(old: u8, current: u8) -> DomainSnapshot {
        DomainSnapshot {
            desired_gun_angle: current,
            current_gun_angle: current,
            old_gun_angle: old,
            paddle_prev: [0x34, 0x34],
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        }
    }

    /// The gun's twelve rows × four columns, as page offsets.
    fn gun_window() -> Vec<usize> {
        let mut window = Vec::new();
        for row in 0..crate::GUN_ROWS {
            let line = crate::hires_line(crate::GUN_FIRST_ROW + row as u8);
            for column in 0..4u16 {
                window.push(
                    usize::from(line + u16::from(crate::GUN_FIRST_COLUMN) + column)
                        - usize::from(crate::HIRES_PAGE_BASE),
                );
            }
        }
        window
    }

    #[test]
    fn a_turned_turret_paints_the_gun_and_a_standing_one_paints_nothing() {
        let mut snap = swinging_gun_snapshot(0x04, 0x20);
        let mut page = Screen::new();
        tick_with_screen(
            &mut snap,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );

        // The reference is the routine, called once with the pair the frame must
        // have handed it: the old latch against the angle the `$41CA` step left.
        let mut expected = Screen::new();
        assert!(expected.gun_swing_pass(0x04, 0x20));
        assert_eq!(
            page.page(),
            expected.page(),
            "the frame's redraw is not the routine's single store"
        );

        let window = gun_window();
        let outside = (0..crate::HIRES_PAGE_SIZE)
            .filter(|index| !window.contains(index))
            .filter(|index| page.page()[*index] != 0)
            .count();
        assert_eq!(
            outside, 0,
            "a frame whose only writer is the gun lit bytes outside its window"
        );
        assert!(
            window.iter().any(|index| page.page()[*index] != 0),
            "the swing painted nothing inside its own window"
        );
        assert_eq!(
            snap.old_gun_angle, 0x20,
            "the redraw's tail latched the angle it drew"
        );

        // The control is the machine's own `beq`: the same frame with a turret that
        // has not turned leaves the page exactly as dark as it found it.
        let mut standing = swinging_gun_snapshot(0x20, 0x20);
        let mut dark = Screen::new();
        tick_with_screen(
            &mut standing,
            &mut PageFrame::no_fliers(&mut dark),
            GunInput::default(),
        );
        assert!(
            dark.page().iter().all(|&byte| byte == 0),
            "a standing turret still found something to draw"
        );
    }

    #[test]
    fn a_destroyed_gun_is_erased_by_the_explode_edge_and_then_left_alone() {
        // The explode edge is the one redraw the frame runs while the `$4157` gate
        // is closed. Angle zero's window is `gun_erase`, so on a dark page the
        // erase *lights* the barrel's bytes — the parity surface again, and the
        // reason the erase cannot be modeled as a clear.
        let mut snap = swinging_gun_snapshot(0x2c, 0x2c);
        snap.exploding_gun_counter = 0xff;
        let mut page = Screen::new();
        tick_with_screen(
            &mut snap,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        let mut expected = Screen::new();
        assert!(expected.gun_swing_pass(0x2c, 0));
        // The same explode edge paints the pedestal too. `$6C0E` finds `$6C5B`
        // still zero on a fresh game, so `draw_gun_base` runs right after the
        // barrel redraw and before the burst spawn.
        expected.gun_base_pass();
        assert_eq!(
            page.page(),
            expected.page(),
            "the explode edge did not run the routine over the angle it was standing at"
        );
        assert_eq!(snap.current_gun_angle, 0, "explode_gun zeroes the angle");
        assert_eq!(snap.old_gun_angle, 0, "and its redraw latches zero");
        assert!(snap.gun_base_drawn, "$6C18 stores one into $6C5B");

        // The frames that follow hold the timer, and the machine's `BNE` at `$4157`
        // skips the redraw outright: no XOR and **no latch write**, so the gun the
        // input step is turning stays unpainted until the timer runs out.
        let mut after = swinging_gun_snapshot(0, 0x10);
        after.exploding_gun_counter = 0x30;
        after.desired_gun_angle = 0x10;
        let mut held = Screen::new();
        tick_with_screen(
            &mut after,
            &mut PageFrame::no_fliers(&mut held),
            GunInput::default(),
        );
        assert!(
            held.page().iter().all(|&byte| byte == 0),
            "a frame inside the gun-destroy timer repainted the barrel"
        );
        assert_eq!(
            after.old_gun_angle, 0,
            "the skipped redraw leaves the latch alone"
        );
        assert_eq!(after.current_gun_angle, 0x10, "the turret still turns");
    }

    #[test]
    fn the_second_explosion_leaves_the_pedestal_alone() {
        // `$6C0E lda $6C5B` / `bne $6C1B`: once the flag is set, the pedestal XOR
        // does not run again. Modelled as "draw on every destroyed-gun edge" it
        // would run a **second** XOR and erase what the first one painted, so
        // this case is the difference between a gate and a habit.
        let mut second = swinging_gun_snapshot(0x2c, 0x2c);
        second.exploding_gun_counter = 0xff;
        second.gun_base_drawn = true;
        let mut page = Screen::new();
        tick_with_screen(
            &mut second,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        let mut expected = Screen::new();
        assert!(expected.gun_swing_pass(0x2c, 0));
        assert_eq!(
            page.page(),
            expected.page(),
            "an explosion after the first one repainted the pedestal"
        );
    }

    /// The pedestal's six rows × three columns, as page addresses.
    fn pedestal_window() -> Vec<u16> {
        let mut window = Vec::new();
        for row in 0..crate::GUN_BASE_ROWS {
            let line = crate::hires_line(crate::GUN_BASE_FIRST_ROW + row as u8);
            for column in 0..3u16 {
                window.push(line + u16::from(crate::GUN_BASE_FIRST_COLUMN) + column);
            }
        }
        window
    }

    #[test]
    fn a_restart_arms_the_pedestal_and_the_next_explosion_draws_it_a_second_time() {
        // The machine quirk worth pinning: restart clears `$6C5B` at `$5D5A` yet
        // still paints the pedestal ungated at `$5DDB`, so a fresh game shows the
        // pedestal with the flag zero and the **first** destroyed-gun edge draws
        // it a second time. Being a pure XOR, that second draw erases it; the
        // self-inverse half is pinned in `screen.rs`, this case pins that the
        // domain frame really re-runs the pass once the flag is re-armed.
        let mut snap = swinging_gun_snapshot(0x2c, 0x2c);
        snap.exploding_gun_counter = 0xff;
        let mut page = Screen::new();
        tick_with_screen(
            &mut snap,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        assert!(snap.gun_base_drawn, "the first explosion spent the flag");
        let window = pedestal_window();
        assert!(
            window.iter().all(|&addr| page.byte_at(addr) != 0),
            "the first explosion did not paint the pedestal"
        );

        // Re-arm the flag as `$5D5A` does, then run the same frame twice from the
        // same state — once armed, once still spent — and ask only where the two
        // pages disagree. The burst this edge throws lands in these same rows, so
        // a diff against the previous frame would prove nothing; the armed/spent
        // pair cancels every other leg of the frame out.
        snap.exploding_gun_counter = 0xff;
        let mut armed = snap.clone();
        armed.gun_base_drawn = false;
        let mut spent = snap.clone();
        spent.gun_base_drawn = true;
        let mut page_armed = page.clone();
        tick_with_screen(
            &mut armed,
            &mut PageFrame::no_fliers(&mut page_armed),
            GunInput::default(),
        );
        let mut page_spent = page.clone();
        tick_with_screen(
            &mut spent,
            &mut PageFrame::no_fliers(&mut page_spent),
            GunInput::default(),
        );

        let want: Vec<usize> = window
            .iter()
            .map(|&addr| usize::from(addr) - usize::from(crate::HIRES_PAGE_BASE))
            .collect();
        let differs: Vec<usize> = (0..crate::HIRES_PAGE_SIZE)
            .filter(|&i| page_armed.page()[i] != page_spent.page()[i])
            .collect();
        assert_eq!(
            differs, want,
            "re-arming $6C5B did not re-run exactly the pedestal pass"
        );
        assert!(armed.gun_base_drawn, "the second draw re-spends the flag");
        assert!(
            spent.gun_base_drawn,
            "the gated edge must not touch the flag"
        );
    }

    #[test]
    fn update_game_with_screen_draws_without_running_the_frame_head() {
        // The body-only entry is what the restart frame uses: the page moves and
        // the mode counters do not, exactly as `tick` versus `update_game` differ.
        let mut snapshot = DomainSnapshot::default();
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 3,
            x_hi: 10,
            y: 100,
            ..Bomb::default()
        };
        let head_before = snapshot.heli_mode_counter;
        let mut page = Screen::new();
        update_game_with_screen(
            &mut snapshot,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        assert_eq!(
            snapshot.heli_mode_counter, head_before,
            "the body ran the frame head"
        );
        assert!(page.page().iter().any(|byte| *byte != 0));
    }

    #[test]
    fn tick_advances_bombs_and_drops_the_active_count() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 6,
            x_hi: 10,
            y: 100,
            ..Bomb::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.bombs[0].x_lo, 2);
        assert_eq!(snapshot.bombs[0].x_hi, 11);
        assert_eq!(snapshot.bombs[0].velocity_index, 1);
        assert_eq!(snapshot.bombs[0].y, 101);
        assert_eq!(snapshot.bombs[BOMB_SLOTS - 1], Bomb::default());
    }

    #[test]
    fn tick_advances_paras_with_the_countdown_flip() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.paras[0] = Para {
            status: 0x80,
            x: 10,
            y: 100,
            ..Para::default()
        };
        tick(&mut snapshot, GunInput::default());
        // The `$80` countdown decays to `$7F`, an open chute from now on.
        assert_eq!(snapshot.paras[0].status, 0x7f);
        assert_eq!(snapshot.paras[0].y, 103);
        assert_eq!(snapshot.paras[0].old_y, 100);
        assert_eq!(snapshot.paras[0].old_status, 0x80);
        assert_eq!(snapshot.paras[PARA_SLOTS - 1], Para::default());
    }

    #[test]
    fn tick_advances_shells_at_the_stored_vector() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.shells[0] = Shell {
            active: 1,
            x: Fixed8x8::new(0x10, 0x00),
            y: Fixed8x8::new(0x30, 0x00),
            dx: Fixed8x8::new(0x00, 0x02),
            dy: Fixed8x8::new(0x00, 0x01),
        };
        tick(&mut snapshot, GunInput::default());
        // The stored-vector path runs the 12-step budget: +24 on x, -12 on y.
        assert_eq!(snapshot.shells[0].active, 1);
        assert_eq!(snapshot.shells[0].x, Fixed8x8::new(0x10, 0x18));
        assert_eq!(snapshot.shells[0].y, Fixed8x8::new(0x2f, 0xf4));
        assert_eq!(snapshot.shells[SHELL_SLOTS - 1], Shell::default());
    }

    #[test]
    fn tick_arms_and_walks_the_saboteur_on_a_ground_breach() {
        let mut snapshot = DomainSnapshot::default();
        // A three-high column at 15 (below the single-check threshold of 4
        // for column 16, above the 3-high check for column 15) breaches the
        // left side; the scan stops at 15 (column 16 is flat), so the walk
        // arms and the same frame digs, raises column 16 and steps once.
        snapshot.ground[15] = 5;
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.sabotage_side, 1);
        assert_eq!(snapshot.saboteur.walk_in_progress, 1);
        assert_eq!(snapshot.saboteur.walk_x_hi, 15);
        assert_eq!(snapshot.saboteur.walk_x_lo, 1);
        assert_eq!(snapshot.saboteur.horizontal_mvmt, 6);
        // diff 5 → extra_drop 15, mode 2; walk_y = stop_row[4] + 4 - 1
        // (YMOVE_2 index 6 is $FF).
        assert_eq!(snapshot.saboteur.anim_mode, 2);
        assert_eq!(snapshot.saboteur.extra_drop, 15);
        assert_eq!(snapshot.saboteur.walk_y, 0xa3);
        assert_eq!(snapshot.ground[15], 4);
        assert_eq!(snapshot.ground[16], 1);
        assert_eq!(snapshot.exploding_gun_counter, 0);
    }

    #[test]
    fn tick_defers_the_saboteur_while_a_para_is_live() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.ground[16] = 4;
        snapshot.paras[2].status = 3;
        tick(&mut snapshot, GunInput::default());
        // The breach writes the side but the live para defers the walk.
        assert_eq!(snapshot.sabotage_side, 1);
        assert_eq!(snapshot.saboteur.walk_in_progress, 0);
        assert_eq!(snapshot.ground[16], 4);
    }

    #[test]
    fn tick_refreshes_the_helicopter_count_from_the_flier_records() {
        let mut snapshot = DomainSnapshot {
            helicopter_count: 9,
            ..DomainSnapshot::default()
        };
        snapshot.fliers[0] = Flier {
            status: 3,
            ..Flier::default()
        };
        snapshot.fliers[1] = Flier {
            status: 8,
            ..Flier::default()
        };
        tick(&mut snapshot, GunInput::default());
        // The `$628A` tail scales the word by 4: 1 helicopter record → 4.
        assert_eq!(snapshot.helicopter_count, 4);
        assert_eq!(snapshot.active_bomber_count, 1);
    }

    /// `$6CD7` is a published byte, not a counter the caller owns: every tick
    /// overwrites it with this frame's live-record count. Two machine facts ride
    /// on that — a bomb that detonates part-way through the frame is still
    /// counted (`$69D6` counts at frame start, the detonation tail at
    /// `$6A61` runs later), and a frame with no live bombs clears the gate
    /// rather than leaving the old value to keep muting the player `$6C5C`.
    #[test]
    fn tick_publishes_the_live_bomb_count_as_the_mute_gate() {
        let mut snapshot = DomainSnapshot {
            // A stale gate: an accumulator would read 10 here, not 1.
            active_bomb_count: 9,
            ..DomainSnapshot::default()
        };
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 4,
            x_hi: 25,
            // One `BOMB_DY[0]` step under the `$AC` detonation floor, so this
            // very frame retires the record.
            y: 0xab,
            ..Bomb::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.bombs[0].status, 0, "fixture must detonate");
        assert_eq!(snapshot.active_bomb_count, 1);
        tick(&mut snapshot, GunInput::default());
        assert_eq!(
            snapshot.active_bomb_count, 0,
            "no live bomb ⇒ the gate opens"
        );
    }

    #[test]
    fn tick_flies_steered_shells_at_the_gun_angle() {
        let mut snapshot = DomainSnapshot {
            is_steerable: 1,
            current_gun_angle: 28,
            ..DomainSnapshot::default()
        };
        snapshot.shells[0] = Shell {
            active: 1,
            x: Fixed8x8::new(0x10, 0x00),
            y: Fixed8x8::new(0x30, 0x00),
            // A stored rightward vector must be ignored while steerable.
            dx: Fixed8x8::new(0x01, 0x00),
            ..Shell::default()
        };
        tick(&mut snapshot, GunInput::default());
        // Angle 28 is straight up (dy=256): the 8-step budget takes y to
        // 0x2800 and leaves x alone.
        assert_eq!(snapshot.shells[0].active, 1);
        assert_eq!(snapshot.shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(snapshot.shells[0].y, Fixed8x8::new(0x28, 0x00));
    }

    #[test]
    fn tick_advances_the_shrapnel_fragments() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.shrapnel[0] = Shrapnel {
            x_pixel_x8: 0x10,
            x_column: 0x10,
            x_velocity: 0x05,
            y: 0x40,
            y_velocity: 0x00,
            status: 1,
            color: 0x07,
            ..Shrapnel::default()
        };
        tick(&mut snapshot, GunInput::default());
        let slot = &snapshot.shrapnel[0];
        assert_eq!(slot.status, 1);
        assert_eq!(slot.x_pixel_x8, 0x15);
        assert_eq!(slot.x_column, 0x10);
        assert_eq!(slot.y_velocity, 0x02);
        assert_eq!(slot.y, 0x40);
        assert_eq!(slot.old_x_pixel_x8, 0x10);
        // The frame steps the RNG fourteen times: 0x0000 + 0x39CC +
        // 13 × 0x39CB = 0x291B (the saboteur/para/shell slices consume none).
        assert_eq!(snapshot.rng_state, 0x291B);
    }

    #[test]
    fn tick_gates_the_shrapnel_ground_line_on_the_gun_timer() {
        let make = || Shrapnel {
            x_pixel_x8: 0x10,
            x_column: 0x10,
            x_velocity: 0x01,
            y: 0x94,
            y_velocity: 0x10,
            status: 3,
            color: 0x07,
            ..Shrapnel::default()
        };
        // yvel $12 shifts 2 rows: y $94 → $96, the ground line. With the gun
        // intact the heavy fragment dies there.
        let mut snapshot = DomainSnapshot::default();
        snapshot.shrapnel[0] = make();
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.shrapnel[0].y, 0x96);
        assert_eq!(snapshot.shrapnel[0].status, 0);
        // With the gun exploding the same row survives (and the guard also
        // freezes the saboteur walk for the frame).
        let mut snapshot = DomainSnapshot {
            exploding_gun_counter: 1,
            ..DomainSnapshot::default()
        };
        snapshot.shrapnel[0] = make();
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.shrapnel[0].y, 0x96);
        assert_eq!(snapshot.shrapnel[0].status, 3);
    }

    #[test]
    fn tick_runs_the_fire_button_debounce_three_times_and_allocates_on_the_first_press() {
        let mut snapshot = DomainSnapshot {
            // fire_shell reads the current angle — the default 0 is
            // outside the 4..=52 contract; seed a mid-range angle.
            current_gun_angle: 0x20,
            paddle_sel_flag: 1,
            ..DomainSnapshot::default()
        };
        // The counter starts at zero, paddle 0 is selected and the input
        // presses paddle 0's button.
        let input = GunInput {
            paddle_buttons: [true, false],
            ..GunInput::default()
        };
        tick(&mut snapshot, input);
        // Call #1 (`$4135`) fires: the `$0C` reload and the shell
        // allocation. Call #2 (`$427D`) and #3 (`$415C`) then burn the
        // debounce: $0C → $0B → $0A.
        assert_eq!(snapshot.button_fire_counter, 0x0a);
        assert_eq!(snapshot.shells[0].active, 1);
        assert!(snapshot.shells[1..].iter().all(|shell| !shell.is_active()));
    }

    #[test]
    fn tick_leaves_the_debounce_counter_alone_while_the_sel_flag_is_clear() {
        let mut snapshot = DomainSnapshot {
            button_fire_counter: 5,
            // The paddle reads its own previous value, so the late-frame
            // turret input sees a zero diff (SmallMove) and never latches —
            // the sel flag stays clear through the whole frame.
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        };
        let input = GunInput {
            paddle_buttons: [true, false],
            ..GunInput::default()
        };
        tick(&mut snapshot, input);
        // All three calls are inert (`$42DF` clear): no DEC, no fire.
        assert_eq!(snapshot.button_fire_counter, 5);
        assert_eq!(snapshot.paddle_sel_flag, 0);
    }

    /// The machine calls the player `$6C5C` **twice** per frame — `$4138` in
    /// the `$4263` group and `$4280` inside `do_updates` (invisible to a PC
    /// probe: the semantic machine runs it inside one outer step) — and the two
    /// calls read **different** gate bytes, because `$69D6`/`$628A` republish
    /// `$6CD7`/`$42D5` between them. An idle pair plus a stale-but-open bomber
    /// gate takes exactly those two calls to reach `[9, 2]`: call A re-arms the
    /// bomber roar at step 0 and leaves step 1, call B — whose gate the recount
    /// has already closed — steps it to 2. A single call per frame would end at
    /// `[9, 1]`, and a single call reading *this* frame's gate would leave the
    /// pair idle at `[0xff, 0]`, so one assert catches both failure modes.
    #[test]
    fn tick_runs_the_player_twice_with_the_gates_of_the_two_call_sites() {
        let mut snapshot = DomainSnapshot {
            // Stale on purpose: call A reads it, the `$628A` recount closes it.
            active_bomber_count: 1,
            ..DomainSnapshot::default()
        };
        assert_eq!(snapshot.sound_pair, [0xff, 0x00], "the idle pair");
        tick(&mut snapshot, GunInput::default());
        assert_eq!(
            snapshot.active_bomber_count, 0,
            "fixture must recount the gate closed"
        );
        assert_eq!(
            snapshot.sound_pair,
            [9, 2],
            "one re-arm plus one plain step: two player calls, two gate readings"
        );
    }

    /// Two open calls advance `$6CD6` twice, so a sixteen-step row lasts eight
    /// frames rather than the sixteen a one-call-per-frame model would give.
    #[test]
    fn two_open_calls_advance_the_pair_by_two_steps() {
        let mut snapshot = DomainSnapshot {
            sound_pair: [5, 3],
            ..DomainSnapshot::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.sound_pair, [5, 5], "both calls stepped");
    }

    /// The mute gate closes both calls, so a live bomb parks the pair for the
    /// whole frame — the byte holds still while the bomb is on its way down.
    #[test]
    fn a_live_bomb_freezes_the_pair_through_both_calls() {
        let mut snapshot = DomainSnapshot {
            // The previous frame published one live record, as this one does.
            active_bomb_count: 1,
            ..DomainSnapshot::default()
        };
        snapshot.sound_pair = [5, 3];
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 6,
            x_hi: 10,
            // Well above the `$AC` detonation floor, so the record stays live.
            y: 40,
            ..Bomb::default()
        };
        tick(&mut snapshot, GunInput::default());
        assert_eq!(snapshot.active_bomb_count, 1, "fixture must keep it live");
        assert_eq!(snapshot.sound_pair, [5, 3], "the mute gate ran both calls");
    }

    /// `$5E69-$5E72`: the fire tail arms `1/0` only while the pair is idle or
    /// already sounding effect 1. The tick used to lend `fire_shell_step` a
    /// fresh idle pair, which made the decline unreachable; now the tail reads
    /// the frame's real pair, so a shot fired over a landing's `7/0` allocates
    /// the shell, spends the three RNG mixes and the score, and leaves the pair
    /// to the two player calls alone.
    #[test]
    fn the_fire_tail_declines_while_another_effect_is_sounding() {
        let fire = GunInput {
            keyboard: 0,
            paddle_count: 0,
            paddle_buttons: [true, false],
        };
        let mut snapshot = DomainSnapshot {
            paddle_sel_flag: 1,
            // The paddle reading a count of 0 returns, so the sel flag survives
            // to the `$423F` call.
            paddle_prev: [0x34, 0],
            paddle_num: 0,
            button_fire_counter: 0,
            // fire_shell_step's contract: the gun must be inside its travel.
            current_gun_angle: 28,
            ..DomainSnapshot::default()
        };
        snapshot.sound_pair = [7, 3];
        tick(&mut snapshot, fire);
        assert_eq!(
            snapshot.button_fire_counter, 0x0a,
            "the press reloaded $0C at $423F #1 and the two later calls burned it to $0A; \
             had the press been missed the counter would still read 0"
        );
        assert_eq!(
            snapshot.sound_pair,
            [7, 5],
            "no arm to 1/0 — only the two calls moved the step"
        );

        // Control: the same press on an idle pair arms ahead of call A, which
        // the two calls then step to 1/2.
        let mut idle = DomainSnapshot {
            paddle_sel_flag: 1,
            paddle_prev: [0x34, 0],
            paddle_num: 0,
            button_fire_counter: 0,
            // fire_shell_step's contract: the gun must be inside its travel.
            current_gun_angle: 28,
            ..DomainSnapshot::default()
        };
        idle.sound_pair = [0xff, 0x00];
        tick(&mut idle, fire);
        assert_eq!(idle.sound_pair, [1, 2], "the arm branch is still live");
    }
}
