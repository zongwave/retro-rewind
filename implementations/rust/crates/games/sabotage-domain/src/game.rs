//! P77t: the domain's own frame assembly.
//!
//! Until now every caller built the [`PageFrame`] by hand: fetch the flier
//! windows, fetch the leg art, wrap the page - and the harness did it with a
//! live board under it. P77s moved the *bytes* into the domain
//! ([`flier_bitmaps`]/[`flier_leg_arts`]); this module moves the *assembly*,
//! so a frame is now one call: borrow a snapshot and a page, hand in the
//! input, and the domain resolves the sprite windows from its own ROM copy
//! (P77r) exactly as the board fed them. The page-closure batteries in
//! `sabotage-semantic` ride this entry; `domain_game_tick_tests` is the
//! marker that proves it equals the machine frame after frame.
//!
//! Scope kept honest: since P77u both machine frame shapes are here - the
//! ordinary [`Game::tick`] (head + body) and the restart frame
//! ([`Game::restart_frame`]: key loop + `init_game` + late entry + body without
//! the head). What still stays the caller's is the *device* state - the strobe
//! byte, the paddle counts, the `$40DD` register values - which the machine
//! reads from hardware rather than from the program, and which the caller hands
//! in as measured values exactly like [`GunInput`].

use crate::clock::{tick_with_screen, update_game_with_screen, PageFrame};
use crate::flier_art::{flier_bitmaps, flier_leg_arts};
use crate::input::GunInput;
use crate::restart::{
    late_entry_step, restart_step_with_page, LateEntryInput, RestartInput, RestartOutcome,
};
use crate::screen::Screen;
use crate::state::DomainSnapshot;

/// A borrowing view that owns one thing: how a frame is assembled.
///
/// The state still lives with the caller (the forensics compare it against
/// the machine between frames), so this is deliberately a borrow, not a
/// store; `snapshot`/`page` give it back for inspection at any boundary.
pub struct Game<'a> {
    snapshot: &'a mut DomainSnapshot,
    page: &'a mut Screen,
}

impl<'a> Game<'a> {
    /// Wrap the two pieces of world state one frame acts on.
    pub fn new(snapshot: &'a mut DomainSnapshot, page: &'a mut Screen) -> Self {
        Self { snapshot, page }
    }

    /// One machine frame: the domain resolves the flier windows and leg art
    /// from its own tables and art (records in, bytes out - see
    /// [`crate::flier_art`]), assembles the [`PageFrame`], and runs
    /// [`tick_with_screen`]. No caller, and no board, is in this path.
    pub fn tick(&mut self, input: GunInput) {
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(self.page, &bitmaps, &legs);
        tick_with_screen(self.snapshot, &mut frame, input);
    }

    /// The restart frame: the key-loop pass, the late-entry latch, and the
    /// frame body - one call, with the same domain-resolved flier supply
    /// [`Game::tick`] uses.
    ///
    /// This is the machine's shape, not a convenience. `$4044` spins in the key
    /// loop until a steer key arrives; on `$CE`/`$D9` it runs `init_game` (which
    /// is the only author a fresh game's opening page has), the reload tail
    /// falls into the late-entry header `$40DD`, and *that* falls through to the
    /// frame body `$412A`. So the restart frame takes the body **without** the
    /// frame head: the head's mode counters do not run on it, which is the one
    /// `heli_mode_counter` step that separates this from [`Game::tick`] (pinned
    /// by the frame-level restart test in `sabotage-semantic`).
    ///
    /// The two inputs are device state, not board data - the same kind of thing
    /// [`GunInput`] carries. `restart` is the `$C000` strobe byte and the two
    /// paddle counter counts the calibration reads; `late` is the X and A the
    /// reload tail leaves at `$40DD` (X=`$FF`, A = the last paddle reading). A
    /// caller reproducing a machine run supplies the measured values, and for a
    /// **second** restart the same ones: `domain_game_restart_tests` measures the
    /// latch mid-frame on two restarts of two seeds and reads the same 46
    /// instructions with `X=$FF`/`A=$34` every time.
    ///
    /// A pass that accepts no steer key returns [`RestartOutcome::StillWaiting`]
    /// and runs nothing after the key loop, because the machine does not: the
    /// loop spins without writing, and there is no frame body that frame.
    pub fn restart_frame(
        &mut self,
        restart: RestartInput,
        late: LateEntryInput,
        input: GunInput,
    ) -> RestartOutcome {
        let outcome = restart_step_with_page(self.snapshot, restart, self.page);
        if outcome != RestartOutcome::Restarted {
            return outcome;
        }
        late_entry_step(self.snapshot, late);
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(self.page, &bitmaps, &legs);
        update_game_with_screen(self.snapshot, &mut frame, input);
        outcome
    }

    /// The snapshot for between-frame inspection (the diff witnesses).
    #[must_use]
    pub fn snapshot(&self) -> &DomainSnapshot {
        self.snapshot
    }

    /// The page for between-frame inspection (the byte-equality witnesses).
    #[must_use]
    pub fn page(&self) -> &Screen {
        self.page
    }
}
