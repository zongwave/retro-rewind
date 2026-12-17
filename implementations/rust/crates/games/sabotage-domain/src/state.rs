//! Snapshot protocol and read-only domain mirror.

use crate::entities::{Bomb, Flier, Para, Shell, Shrapnel};
use crate::score::Bcd16;

pub const GROUND_COLUMNS: usize = 40;
pub const SHELL_SLOTS: usize = 8;

/// `$42F5`: where the shell table starts in RAM.
///
/// The domain does not address RAM, but this base is the address two facts are
/// stated at: the kill scan walks `SHELL_TABLE_BASE + 5*i`
/// ([`crate::BOMB_SCAN_STRIDE`]) where the two shell writers fill
/// `SHELL_TABLE_BASE + 9*i` ([`crate::SHELL_RECORD_STRIDE`]), and the twin a kill
/// zeroes sits at `SHELL_TABLE_BASE + $28` ([`crate::BOMB_SCAN_TWIN_OFFSET`]).
/// Naming it here keeps the arithmetic in [`crate::twin_target`] one expression
/// shorter and lets a witness that mirrors RAM reuse the same number.
pub const SHELL_TABLE_BASE: u16 = 0x42f5;
/// The bits a **one-byte store into a little-endian byte pair** leaves alone: the
/// high half. Named rather than written inline because the machine literally cannot
/// do what a 16-bit assignment does — `STA $42E2` changes the low byte of the
/// `$42E2/$42E3` pair and has no way to disturb `$42E3`.
pub const HIGH_BYTE_BITS: u16 = 0xff00;
/// The other half of [`HIGH_BYTE_BITS`]: the bits a store to the **high** byte of a
/// pair leaves alone.
pub const LOW_BYTE_BITS: u16 = 0x00ff;

/// `STA` into the **low** byte of a zero-page pair: replace the low byte, keep the
/// high byte's bits exactly as they were. The domain keeps such pairs as one `u16`
/// (there is no byte-addressable RAM here), so without this helper every one of
/// these sites would spell the mask out and read like a 16-bit write. Ordinary
/// functions rather than `const` ones: `u16::from` is not const on this toolchain,
/// and neither helper is needed in a const context.
///
/// Sites seen so far: `$40F0` `INC $42E2`/its `STA` equivalents on `heli_mode`,
/// `$5BC1`'s score-delta XOR into the RNG low byte, and `$44EC`'s `ADC #$57` into
/// the RNG low byte.
#[must_use]
pub fn store_low_byte(word: u16, value: u8) -> u16 {
    (word & HIGH_BYTE_BITS) | u16::from(value)
}

/// `STA` into the **high** byte of a zero-page pair: the mirror image of
/// [`store_low_byte`]. Seen at `$44D1`'s LDA/PHA/ROL/PLA/ROL rotate, which rebuilds
/// the RNG high byte while the PLA hands the low byte back untouched.
#[must_use]
pub fn store_high_byte(word: u16, value: u8) -> u16 {
    (word & LOW_BYTE_BITS) | (u16::from(value) << 8)
}

pub const FLIER_SLOTS: usize = 4;
pub const PARA_SLOTS: usize = 8;
pub const BOMB_SLOTS: usize = 2;
pub const SHRAPNEL_SLOTS: usize = 14;

/// The saboteur walk state block (`$5B26-$5B2D`, minus `$5B28` which lives in
/// [`DomainSnapshot::sabotage_side`]).
///
/// `$58F8` drives this block as a cyclic state machine: it detects a breached
/// ground column, arms the walk once the sky is clear, then steps the walker
/// one column at a time (seven horizontal steps per column, optionally
/// followed by extra rows of drop) until the gun boundary column is reached —
/// at which point the gun explodes instead of the walk continuing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaboteurWalk {
    /// `$5B26` para_horiz_mvmt: horizontal step countdown within the current
    /// column — 7..=1 while stepping, 0 when the column phase ends. The
    /// machine's update loop reads it as the y-move table index (old value
    /// minus one) before decrementing it.
    pub horizontal_mvmt: u8,
    /// `$5B27`: walk-in-progress flag. 1 from the moment
    /// [`check_sabotage`](crate::updates::check_sabotage)
    /// arms the walk until the snapshot is reset; the routine skips ground
    /// detection while it is set.
    pub walk_in_progress: u8,
    /// `$5B29` parwalk_x_hi: the walker's current screen column.
    pub walk_x_hi: u8,
    /// `$5B2A` parwalk_x_lo: pixel offset inside the 2×6 walker sprite —
    /// counts 0..=6 up (side 1, carry at 7) or down (side 2, borrow at 0)
    /// across the seven steps of a column.
    pub walk_x_lo: u8,
    /// `$5B2B` parwalk_y: the walker's row. Seeded from
    /// `PARA_STOP_ROW[ground column] + 4` at each column, then stepped by the
    /// y-move tables (and by whole rows during the extra-drop phase).
    pub walk_y: u8,
    /// `$5B2C`: y-move table selector — 0, 1, 2 or 3, latched by the column
    /// setup from the height difference against the neighbour column.
    pub anim_mode: u8,
    /// `$5B2D` para_extra_drop: extra rows to drop after the horizontal phase
    /// ends — `(diff - 2) * 5` (mod 256) for a cliff of `diff >= 2`, zero for
    /// the flat and gentle-difficulty codes. The machine doubles as the
    /// mode-0 y-move table base minus one; the domain keeps them apart.
    pub extra_drop: u8,
}

/// Ground rows are measured from the bottom of the 192-line screen.
pub const GROUND_BASELINE: i16 = 180;
/// Each ground-height unit raises the landing row by five pixels.
pub const GROUND_STEP: i16 = 5;

/// The pair the 40-column page was last **authored** from.
///
/// The reprint at `$6D8C` is a function of exactly two bytes, and the walk
/// state (`$76`-`$7E`) it leaves is the same for every pair - which is why
/// [`crate::text::TextPage::print_title`] returns `()`: the pair *determines*
/// the page. So the printout needs no page bytes to survive a save: the pair
/// is the lossless form of any page an author made. 【P90a】
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Printout {
    pub score: Bcd16,
    pub high_score: Bcd16,
}

/// Complete game state exported by the compatibility backend.
///
/// This is a data contract, not an emulator snapshot: it contains no CPU
/// registers, bus cycles, soft switches, or HIRES memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainSnapshot {
    pub score: Bcd16,
    pub high_score: Bcd16,
    /// ★【P214a】This is **not** a domain-only latch any more: the board answers it
    /// too, and its byte is the ★**program counter** — `sabotage_semantic`'s
    /// [`machine_awaits_key`] reads it as `pc == $4044`. What the flag means is
    /// therefore the board's own state, **the key loop at `$4044` is spinning on a
    /// key**, which is what the field is named for. ★【P229a】renamed from
    /// `restart_pending` on the strength of that measurement — the flag never promised
    /// a restart, it reports the wait, and the same loop also serves the boot wait, so
    /// [`Game::attract`] raises it for that reason,
    /// because the booted machine parks at the very same address (witnessed by
    /// `domain_opening_tests::p214a_one_loop_two_waits_answers_on_both_sides`). What
    /// separates the two waits is not this flag but the [`DomainSnapshot::printout`]
    /// claim (which pair the 40-column page shows) and whether a run has been played.
    ///
    /// Raised two ways: the gun-timer tail expiring mid-frame (the machine leaves
    /// `MAIN` for `warm_init` (`$400E`), a frame the tick cannot express, so the tick
    /// raises the flag instead — after copying the score into the high score, warm
    /// init's first deterministic action), and [`Game::attract`]. Sticky until the
    /// caller performs the restart transition (the reload tail `$405F-$40B1` the
    /// steer key runs), which is the same transition out of either wait.
    /// 【P84a】measured: the `$400E` boundary this flag straddles clears no
    /// score, no slot and no page byte — its whole in-domain effect is
    /// [`crate::Game::warm_init`]'s reprint; the board reset is the restart's.
    pub awaits_key: bool,
    /// What the 40-column page last showed, when an authoring event
    /// (boot-attract, or a death's `$400E` reprint) made it. 【P90a】
    /// `Some(pair)` means the page is exactly `print_title` of that pair —
    /// the pair, not the live score, is what a save must carry for the page
    /// to be reproducible. `None` means **unobserved** (a [`crate::Game::new`]
    /// adoption from a machine export, which reads RAM only): not "the board
    /// is blank" — mid-life the board shows the boot-attract printout, which
    /// a rider that knows its boot may claim, because nothing in a life
    /// reprints (P83a's store census).
    pub printout: Option<Printout>,

    pub difficulty: u8,
    pub desired_gun_angle: u8,
    pub current_gun_angle: u8,
    /// `$42E9` — the old gun angle: `redraw_gun`'s tail
    /// (`LDA $42EA; STA $42E9`) latches it every frame the gun-destroy
    /// timer is zero, and the explode edge latches the zeroed angle. At
    /// the frame boundary it therefore trails `current_gun_angle` by
    /// exactly one rotation step while the turret turns.
    pub old_gun_angle: u8,
    pub exploding_gun_counter: u8,
    /// `$60AD`: shell guidance mode — 0 flies a shell at the vector `fire_shell`
    /// stored at launch, nonzero flies it at the live gun angle (the
    /// [`SHELL_DELTA_TABLE`](crate::updates::SHELL_DELTA_TABLE) velocities).
    /// Written only by warm init (`$404E`/`$4059`), so the contract is 0..=1.
    pub is_steerable: u8,

    pub active_bomber_count: u8,
    /// `$6CD7`: the sound mute gate — how many bomb records carry a nonzero
    /// status. `$69D6` recomputes it from scratch every frame (`stx` at `$69D8`,
    /// one `inc` per live bomb at `$6A12`), which is why it survives as a
    /// per-frame published count rather than a counter anyone owns. The player
    /// `$6C5C` reads it at `$6C6A` and mutes every effect but effect `6` while
    /// it is nonzero, so the number is audible, not bookkeeping. Counted before
    /// the motion and detonation legs, so a bomb retiring this frame still
    /// counts — the same window as [`BombFrame`](crate::updates::BombFrame).
    pub active_bomb_count: u8,
    /// `$6CD5:$6CD6`: the sound pair — `[effect, step]`. `$6CD5` is the voice
    /// the player `$6C5C` is sounding (`$80..=$FF` means idle, the `$6C7E BPL`
    /// test treats the whole negative class that way) and `$6CD6` the position
    /// inside its sixteen-step row. Four writers arm it (the two para landing
    /// legs, the shell hit tails, the conditional fire tail) and one advances
    /// it, `make_sounds`, which the tick runs at **both** of the machine's call
    /// sites — see [`crate::clock`].
    pub sound_pair: [u8; 2],
    pub drop_event_counter: u8,
    pub flier_create_counter: u8,
    pub button_fire_counter: u8,
    pub delay_counter: u8,
    pub bomber_mode: u8,
    pub bomb_drop_counter: u8,
    /// `$42DC`/`$42DD`: the last paddle reading per paddle, indexed by
    /// `paddle_num` (the machine's `SBC $42DC,X`).
    pub paddle_prev: [u8; 2],
    /// `$42DE`: the selected paddle number (machine invariant: 0 or 1).
    pub paddle_num: u8,
    /// `$42DF`: the paddle sel flag — the "the paddle has driven the gun at
    /// least once" latch (see [`crate::input`]).
    pub paddle_sel_flag: u8,
    /// `$5B28`: nonzero while a saboteur is on the ground.
    pub sabotage_side: u8,
    /// The `$5B26-$5B2D` saboteur walk state (minus `$5B28`).
    pub saboteur: SaboteurWalk,
    /// `$6429`: the rotor-sound word — active flier records with status
    /// `1..=5` (helicopters), scaled ×4 by the `$628A` tail
    /// (`LDA $6429; ASL; ASL; STA $6429`). Nonzero exactly when a
    /// helicopter is live; `$58F8` defers the saboteur walk on that nonzero
    /// test alone, so the scale is behaviourally invisible there. The tick
    /// reproduces the scaled word (the flier fixture pins the RAM invariant
    /// `helicopter_count * 4`).
    pub helicopter_count: u8,
    pub heli_mode_counter: u16,
    pub rng_state: u16,
    pub para_drop_threshold: u8,
    pub flier_create_threshold: u8,
    pub wave_counter: u8,

    pub ground: [u8; GROUND_COLUMNS],
    pub shells: [Shell; SHELL_SLOTS],
    /// RAM `$4340`: the one byte of the bomb kill scan's twin window
    /// (`$431D + 5*i`) that lies **outside** the shell record table.
    ///
    /// Seven of the eight bytes a kill zeroes with `$6B01 STA $431D,X` are
    /// another shell record's byte ([`crate::updates::twin_target`]); scan slot
    /// 7's is this one — table offset 75, while eight nine-byte records reach
    /// only 71. Nothing but a kill writes it and the `$6AE2` scan never reads
    /// it (its reads top out at offset 38), so it is write-only state: exactly
    /// the kind that disappears from a model unless it is given a home.
    pub shell_window_tail: u8,
    pub fliers: [Flier; FLIER_SLOTS],
    pub paras: [Para; PARA_SLOTS],
    pub bombs: [Bomb; BOMB_SLOTS],
    pub shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    /// `$52E5`: the shrapnel slot-scan cursor — the slot the last
    /// `add_shrapnel` call stopped probing on, and the next call's start.
    pub shrapnel_cursor: u8,
    /// RAM `$6C5B`: `explode_gun`'s **once flag** for the gun pedestal.
    ///
    /// Exactly three instructions touch this byte in the whole game:
    /// `init`/restart stores zero at `$5D5A`, `explode_gun` reads it at `$6C0E`
    /// and stores one at `$6C18` after calling `draw_gun_base` (`$6C31`).
    /// The byte itself sits in **code space** — between the `rts` at `$6C5A`
    /// and the `php` at `$6C5C` — so a disassembly shows it as an unused gap;
    /// it works only because the game runs from RAM.
    ///
    /// The pairing with `$5DDB` is the part worth stating: restart clears this
    /// flag *and* draws the pedestal ungated in the same straight-line pass, so
    /// a fresh game carries a lit pedestal with the flag still zero, and the
    /// first explosion's draw is a second XOR — it erases the pedestal again.
    pub gun_base_drawn: bool,
}

impl Default for DomainSnapshot {
    fn default() -> Self {
        Self {
            score: Bcd16::ZERO,
            high_score: Bcd16::ZERO,
            awaits_key: false,
            printout: None,
            difficulty: 0,
            desired_gun_angle: 0,
            current_gun_angle: 0,
            old_gun_angle: 0,
            exploding_gun_counter: 0,
            is_steerable: 0,
            active_bomber_count: 0,
            active_bomb_count: 0,
            // RAM reads `$FF/$00` at boot, at the title and through the first
            // frames of a game — the domain's own idle convention.
            sound_pair: [0xff, 0x00],
            drop_event_counter: 0,
            flier_create_counter: 0,
            button_fire_counter: 0,
            delay_counter: 0,
            bomber_mode: 0,
            bomb_drop_counter: 0,
            paddle_prev: [0; 2],
            paddle_num: 0,
            paddle_sel_flag: 0,
            sabotage_side: 0,
            saboteur: SaboteurWalk::default(),
            helicopter_count: 0,
            heli_mode_counter: 0,
            rng_state: 0,
            para_drop_threshold: 0,
            flier_create_threshold: 0,
            wave_counter: 0,
            ground: [0; GROUND_COLUMNS],
            shells: [Shell::default(); SHELL_SLOTS],
            shell_window_tail: 0,
            fliers: [Flier::default(); FLIER_SLOTS],
            paras: [Para::default(); PARA_SLOTS],
            bombs: [Bomb::default(); BOMB_SLOTS],
            shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
            shrapnel_cursor: 0,
            gun_base_drawn: false,
        }
    }
}

impl DomainSnapshot {
    pub fn score_value(&self) -> u16 {
        self.score.value()
    }

    pub fn high_score_value(&self) -> u16 {
        self.high_score.value()
    }

    pub fn is_bomber_mode(&self) -> bool {
        self.bomber_mode != 0
    }

    pub fn gun_exploding(&self) -> bool {
        self.exploding_gun_counter != 0
    }

    pub fn sabotage_active(&self) -> bool {
        self.sabotage_side != 0
    }
}

/// Read-only view over a [`DomainSnapshot`].
///
/// The mirror performs no emulation and owns no hidden state. Later stages add
/// pure rules and a fixed-step tick on top of the same snapshot fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameState {
    snapshot: DomainSnapshot,
}

impl GameState {
    pub fn from_snapshot(snapshot: DomainSnapshot) -> Self {
        Self { snapshot }
    }

    pub fn snapshot(&self) -> &DomainSnapshot {
        &self.snapshot
    }

    pub fn into_snapshot(self) -> DomainSnapshot {
        self.snapshot
    }

    pub fn score(&self) -> u16 {
        self.snapshot.score_value()
    }

    pub fn high_score(&self) -> u16 {
        self.snapshot.high_score_value()
    }

    pub fn difficulty(&self) -> u8 {
        self.snapshot.difficulty
    }

    pub fn gun_angle(&self) -> u8 {
        self.snapshot.current_gun_angle
    }

    pub fn desired_gun_angle(&self) -> u8 {
        self.snapshot.desired_gun_angle
    }

    pub fn gun_exploding(&self) -> bool {
        self.snapshot.gun_exploding()
    }

    pub fn is_bomber_mode(&self) -> bool {
        self.snapshot.is_bomber_mode()
    }

    pub fn ground_height(&self, column: usize) -> Option<u8> {
        self.snapshot.ground.get(column).copied()
    }

    /// Landing row for a ground column, clamped to the visible screen.
    pub fn landing_row(&self, column: usize) -> Option<u8> {
        let height = i16::from(self.ground_height(column)?);
        Some((GROUND_BASELINE - GROUND_STEP * height).clamp(0, 191) as u8)
    }

    pub fn shells(&self) -> &[Shell; SHELL_SLOTS] {
        &self.snapshot.shells
    }

    pub fn fliers(&self) -> &[Flier; FLIER_SLOTS] {
        &self.snapshot.fliers
    }

    pub fn paras(&self) -> &[Para; PARA_SLOTS] {
        &self.snapshot.paras
    }

    pub fn bombs(&self) -> &[Bomb; BOMB_SLOTS] {
        &self.snapshot.bombs
    }

    pub fn shrapnel(&self) -> &[Shrapnel; SHRAPNEL_SLOTS] {
        &self.snapshot.shrapnel
    }

    pub fn active_shells(&self) -> impl Iterator<Item = &Shell> {
        self.snapshot.shells.iter().filter(|s| s.is_active())
    }

    pub fn active_fliers(&self) -> impl Iterator<Item = &Flier> {
        self.snapshot.fliers.iter().filter(|f| f.is_active())
    }

    pub fn active_paras(&self) -> impl Iterator<Item = &Para> {
        self.snapshot.paras.iter().filter(|p| p.is_active())
    }

    pub fn active_bombs(&self) -> impl Iterator<Item = &Bomb> {
        self.snapshot.bombs.iter().filter(|b| b.is_active())
    }

    pub fn active_shrapnel(&self) -> impl Iterator<Item = &Shrapnel> {
        self.snapshot.shrapnel.iter().filter(|s| s.is_active())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_row_uses_ground_height() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.ground[5] = 4;
        let state = GameState::from_snapshot(snapshot);
        assert_eq!(state.ground_height(5), Some(4));
        assert_eq!(state.landing_row(5), Some(160));
        assert_eq!(state.ground_height(40), None);
        assert_eq!(state.landing_row(40), None);
    }

    #[test]
    fn landing_row_clamps_to_screen() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.ground[1] = 40;
        let state = GameState::from_snapshot(snapshot);
        assert_eq!(state.landing_row(1), Some(0));
    }

    #[test]
    fn entity_activity_helpers() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.shells[0].active = 1;
        snapshot.fliers[1].status = 6;
        snapshot.paras[2].status = 0xff;
        snapshot.bombs[0].status = 1;
        snapshot.shrapnel[3].status = 2;
        let state = GameState::from_snapshot(snapshot);
        assert_eq!(state.active_shells().count(), 1);
        assert_eq!(state.active_fliers().count(), 1);
        assert_eq!(state.active_paras().count(), 1);
        assert_eq!(state.active_bombs().count(), 1);
        assert_eq!(state.active_shrapnel().count(), 1);
        assert!(state.fliers()[1].is_bomber());
        assert!(state.paras()[2].is_freefall());
    }
}
