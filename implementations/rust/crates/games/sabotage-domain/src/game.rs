//! P77t: the domain's own frame assembly; P77w: a session that owns its world.
//!
//! Until P77t every caller built the [`PageFrame`] by hand: fetch the flier
//! windows, fetch the leg art, wrap the page - and the harness did it with a
//! live board under it. P77s moved the *bytes* into the domain
//! ([`flier_bitmaps`]/[`flier_leg_arts`]), P77t moved the *assembly*, and P77w
//! moved the **state**: a [`Game`] is built once from a snapshot and a page and
//! keeps them, so "one game session" is one value - taken at a boot boundary,
//! ridden frame after frame, reset *in place* by [`Game::restart_frame`], never
//! handed back to a caller between frames. The page-closure batteries in
//! `sabotage-semantic` ride this entry; `domain_game_tick_tests` and
//! `domain_game_restart_tests` are the markers that prove it equals the machine
//! frame after frame, restart after restart.
//!
//! Scope kept honest: both machine frame shapes are here - the ordinary
//! [`Game::tick`] (head + body) and the restart frame ([`Game::restart_frame`]:
//! key loop + `init_game` + late entry + body without the head). Two things
//! still stay the caller's. One is the **device** state - the strobe byte, the
//! paddle counts, the `$40DD` register values - which the machine reads from
//! hardware rather than from the program, and which the caller hands in as
//! measured values exactly like [`GunInput`]. The other is the **opening**
//! state: a session starts from a [`DomainSnapshot`] and page that a booted
//! machine supplies, because the domain models the game, not the boot code.
//! That is the remaining distance to a standalone executable.

use crate::clock::{tick_with_screen, update_game_with_screen, PageFrame};
use crate::flier_art::{flier_bitmaps, flier_leg_arts};
use crate::input::GunInput;
use crate::restart::{
    late_entry_step, restart_step_with_page, LateEntryInput, RestartInput, RestartOutcome,
};
use crate::screen::Screen;
use crate::state::DomainSnapshot;

/// One game session: the world a frame acts on, **owned**.
///
/// The state lives here rather than with the caller because that is the end
/// state this crate is building toward - a game that runs itself. Forensics
/// keep their between-frame windows without taking the state back:
/// [`Game::snapshot`] and [`Game::page`] are borrowed reads, and
/// [`Game::into_parts`] is there for a caller that genuinely has to hold the
/// world itself.
pub struct Game {
    snapshot: DomainSnapshot,
    page: Screen,
}

impl Game {
    /// Open a session on a snapshot and a page - in practice the state a booted
    /// machine holds at a frame boundary.
    pub fn new(snapshot: DomainSnapshot, page: Screen) -> Self {
        Self { snapshot, page }
    }

    /// One machine frame: the domain resolves the flier windows and leg art
    /// from its own tables and art (records in, bytes out - see
    /// [`crate::flier_art`]), assembles the [`PageFrame`], and runs
    /// [`tick_with_screen`]. No caller, and no board, is in this path.
    pub fn tick(&mut self, input: GunInput) {
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(&mut self.page, &bitmaps, &legs);
        tick_with_screen(&mut self.snapshot, &mut frame, input);
    }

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
    /// same 46 instructions with `X=$FF`/`A=$34` each time.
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
        let outcome = restart_step_with_page(&mut self.snapshot, restart, &mut self.page);
        if outcome != RestartOutcome::Restarted {
            return outcome;
        }
        late_entry_step(&mut self.snapshot, late);
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(&mut self.page, &bitmaps, &legs);
        update_game_with_screen(&mut self.snapshot, &mut frame, input);
        outcome
    }

    /// The snapshot for between-frame inspection (the diff witnesses).
    #[must_use]
    pub fn snapshot(&self) -> &DomainSnapshot {
        &self.snapshot
    }

    /// The page for between-frame inspection (the byte-equality witnesses).
    #[must_use]
    pub fn page(&self) -> &Screen {
        &self.page
    }

    /// Take the world back. A witness that only reads between frames should use
    /// [`Game::snapshot`]/[`Game::page`] instead; this ends the session.
    #[must_use]
    pub fn into_parts(self) -> (DomainSnapshot, Screen) {
        (self.snapshot, self.page)
    }
}
