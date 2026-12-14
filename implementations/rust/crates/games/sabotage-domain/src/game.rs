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
//! Scope kept honest: this is the frame body with domain-resolved flier
//! supply - the restart boundary (`restart_step_with_page`) and the
//! late-entry poke paths stay the caller's, because on the machine they run
//! *around* the frame, not inside it.

use crate::clock::{tick_with_screen, PageFrame};
use crate::flier_art::{flier_bitmaps, flier_leg_arts};
use crate::input::GunInput;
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
