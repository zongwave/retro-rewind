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
//! still stay the caller's: the **device** state - the strobe byte, the paddle
//! counts, the `$40DD` register values - which the machine reads from hardware
//! rather than from the program, and which the caller hands in as measured
//! values exactly like [`GunInput`].
//!
//! What used to be the second one is closed. Until P77z a session started from
//! a [`DomainSnapshot`] and a page that **a booted machine supplied**, on the
//! reading that the domain models the game and not the boot code. That reading
//! was wrong about the opening: warm init parks in the same key loop a restart
//! returns to, so the cold open runs `init_game` and the reload tail exactly as
//! [`Game::restart_frame`] does, and `sabotage-semantic`'s
//! `domain_opening_tests` measures the machine at both boundaries and finds the
//! domain's own blank slate equal - every field, and all 8 KiB of the page.
//! [`Game::attract`] and [`Game::opening`] are that state, produced by the
//! domain rather than copied. The only fact boot still contributes is the
//! **high score**, which is not game state at all but the score the machine
//! restores from battery-backed RAM before the attract loop - a saved game, in
//! other words, and a parameter of [`Game::attract`] accordingly.

use crate::clock::{tick_with_screen, update_game_with_screen, PageFrame};
use crate::flier_art::{flier_bitmaps, flier_leg_arts};
use crate::input::GunInput;
use crate::restart::{
    late_entry_step, restart_step_with_page, LateEntryInput, RestartInput, RestartOutcome,
};
use crate::rules::promote_high_score;
use crate::score::Bcd16;
use crate::screen::{BombDrawLog, Screen};
use crate::state::DomainSnapshot;
use crate::text::TextPage;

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
    /// The 40-column text page, when this session has one to show.
    ///
    /// `Some` only for a session opened at the **attract** boundary, because that
    /// is the one place the machine prints the page: `$6D8C` has exactly one
    /// caller, a `JSR` at `$402C` in warm init, and neither the frame body nor the
    /// restart path calls it. A session adopted mid-game by [`Game::new`] therefore
    /// reports `None` — on the machine that page still holds the title screen as
    /// printed at boot, including the score digits as they read *then*, which no
    /// mid-game snapshot can reconstruct. That staleness is a machine fact, pinned
    /// by `sabotage-semantic`'s `domain_title_screen_tests`.
    ///
    /// 【P84a】printing has a **second arrival**: [`Game::warm_init`] reprints
    /// this page at game-over from the score as it stands — and a session
    /// adopted by [`Game::new`], which starts `None`, gets its first page here.
    text: Option<TextPage>,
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

impl Game {
    /// Open a session on a snapshot and a page - in practice the state a booted
    /// machine holds at a frame boundary.
    pub fn new(snapshot: DomainSnapshot, page: Screen) -> Self {
        Self {
            snapshot,
            page,
            text: None,
        }
    }

    /// The machine's **attract** boundary, authored by the domain: an empty
    /// world, a dark page, and the one thing boot hands over.
    ///
    /// `DomainSnapshot::default()` plus a blank [`Screen`] is not a placeholder
    /// standing in for the real boot - measured against the machine parked at
    /// `$4044` it is equal field for field, and the page it draws has no lit
    /// byte, which is what the machine's HIRES page looks like there too
    /// (`domain_opening_tests`, both restored high scores). Everything `cold_init`/`warm_init`
    /// touches before the key loop either lands in a field `init_game` clears
    /// again on the first steer key, or is out of domain (soft switches, the
    /// two `delay_41k` calls, the `$43BD` pre-ground array), so none of it
    /// reaches a frame the domain has to reproduce.
    ///
    /// `high_score` is the score the boot restores from battery-backed RAM
    /// (`$42E6/$42E7`) before the attract loop: the single value the opening
    /// genuinely inherits rather than computes, and the reason it is an
    /// argument instead of a constant. It is not drawn *here* - at this
    /// boundary the machine's HIRES page is dark, and the score board lives on
    /// the text page (`$0400-$07FF`) — which P82a put into the domain: this call
    /// prints `$6D8C`'s screen into [`Game::text`], and
    /// `domain_title_screen_tests` checks all 960 displayed cells against the
    /// machine.
    pub fn attract(high_score: Bcd16) -> Self {
        let snapshot = DomainSnapshot {
            high_score,
            ..DomainSnapshot::default()
        };
        let mut text = TextPage::new();
        text.print_title(snapshot.score, snapshot.high_score);
        Self {
            snapshot,
            page: Screen::default(),
            text: Some(text),
        }
    }

    /// The text page this session shows, if it has one.
    ///
    /// See the field docs: authored at the attract boundary ([`Game::attract`],
    /// [`Game::opening`]), `None` for a session [`Game::new`] adopted from a
    /// mid-game snapshot. Nothing in a frame writes it — the machine's page is the
    /// boot-time title screen for the whole life, which is why carrying it costs no
    /// per-frame work.
    ///
    /// 【P83a】that "nothing writes it" now has a store-level warrant: the bus
    /// census of `sabotage-semantic`'s `domain_text_author_tests` finds no
    /// store into `$0400-$07FF` while a game plays; the only text traffic in a
    /// life cycle is the game-over frame's warm reboot, which re-stores the
    /// byte-identical page — and only byte-identical when the score it prints
    /// is the score boot printed with (【P84a】the reboot prints the **live**
    /// score; `domain_game_over_tests` rides a death at 0500 and at 9999).
    /// The transition has been grown: [`Game::warm_init`].
    pub fn text(&self) -> Option<&TextPage> {
        self.text.as_ref()
    }

    /// The machine's **warm-init boundary** (`$400E`): everything it does
    /// between the frame that raises [`DomainSnapshot::restart_pending`] and
    /// the key loop at `$4044`.
    ///
    /// The disassembly is short enough to quote as the contract. `$400E-$4029`
    /// compares score against high score as a BCD pair and copies on
    /// score >= high; `$402C` is `JSR $6D8C` — a **reprint** of the attract
    /// page through [`TextPage::print_title`]; `$4044` then spins on the key
    /// input. That is all. In particular this boundary does **not** clear the
    /// score — the digits read the *live* score, so the reprint is a printout
    /// of the score the finished run died with; it does not clear any entity
    /// slot; and it writes nothing to the HIRES page, so the last frame's
    /// residue stands through the key loop. All three are measured by
    /// `sabotage-semantic`'s `domain_game_over_tests`.
    ///
    /// The high-score copy already ran in the tick that raised the flag, so
    /// running [`promote_high_score`] again here is idempotent — and what
    /// makes a session adopted mid-game by [`Game::new`] able to cross this
    /// boundary at all: the reprint is how such a session first gets a text
    /// page. The flag stays set: the machine still wants a key here, and the
    /// writer that clears it is the restart path inside [`Game::restart_frame`]
    /// (`$405F-$40B1`) — the board reset lives there, not at `$400E`.
    pub fn warm_init(&mut self) {
        self.snapshot.high_score =
            promote_high_score(self.snapshot.score, self.snapshot.high_score);
        let mut text = TextPage::new();
        text.print_title(self.snapshot.score, self.snapshot.high_score);
        self.text = Some(text);
    }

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
    pub fn opening(high_score: Bcd16, input: OpeningInput) -> Self {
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

    /// Ask the page to record the bomb drawer's merge passes
    /// ([`Screen::bomb_draw_log`]) for the frames that follow. Recording writes
    /// no page byte and no state field, so a session stays byte-identical with
    /// the machine whether or not this was called.
    pub fn arm_bomb_draw_log(&mut self) {
        self.page.arm_bomb_draw_log();
    }

    /// Start a fresh recording window, so [`Game::bomb_draw_log`] reads one
    /// frame's passes rather than the ride's.
    pub fn clear_bomb_draw_log(&mut self) {
        self.page.clear_bomb_draw_log();
    }

    /// What the current window recorded. See [`BombDrawLog`].
    #[must_use]
    pub fn bomb_draw_log(&self) -> BombDrawLog {
        self.page.bomb_draw_log()
    }

    /// Take the world back. A witness that only reads between frames should use
    /// [`Game::snapshot`]/[`Game::page`] instead; this ends the session.
    #[must_use]
    pub fn into_parts(self) -> (DomainSnapshot, Screen) {
        (self.snapshot, self.page)
    }
}

#[cfg(test)]
mod warm_init_tests {
    use super::*;

    /// The machine's contract, mirrored: live score printed, loser promotes
    /// nothing, the HIRES residue stands, the flag waits for a key.
    #[test]
    fn warm_init_reprints_from_the_live_score_and_keeps_the_page() {
        let snapshot = DomainSnapshot {
            score: Bcd16::new(0x00, 0x05),
            high_score: Bcd16::new(0x34, 0x12),
            restart_pending: true,
            ..DomainSnapshot::default()
        };
        let mut game = Game::new(snapshot, Screen::default());
        assert!(game.text().is_none(), "a mid-game adoption starts pageless");
        game.warm_init();
        let mut expected = TextPage::new();
        expected.print_title(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12));
        assert_eq!(
            game.text(),
            Some(&expected),
            "the page is a print_title of the live pair"
        );
        assert_eq!(
            game.snapshot().high_score,
            Bcd16::new(0x34, 0x12),
            "0500 loses to 1234"
        );
        assert!(
            game.snapshot().restart_pending,
            "the key loop still wants a steer key; only the restart clears the flag"
        );
        assert_eq!(
            game.page().page(),
            &[0u8; crate::screen::HIRES_PAGE_SIZE],
            "nothing was drawn"
        );
    }

    #[test]
    fn a_winning_score_is_promoted_before_the_reprint() {
        let snapshot = DomainSnapshot {
            score: Bcd16::new(0x99, 0x99),
            high_score: Bcd16::new(0x34, 0x12),
            ..DomainSnapshot::default()
        };
        let mut game = Game::new(snapshot, Screen::default());
        game.warm_init();
        assert_eq!(game.snapshot().high_score, Bcd16::new(0x99, 0x99));
        let mut expected = TextPage::new();
        expected.print_title(Bcd16::new(0x99, 0x99), Bcd16::new(0x99, 0x99));
        assert_eq!(
            game.text(),
            Some(&expected),
            "the printed high-score digits are the promoted ones — the copy precedes the print"
        );
    }

    #[test]
    fn warm_init_survives_a_lit_page_and_leaves_it_lit() {
        let mut page = Screen::default();
        page.gun_base_pass(); // any real pass: a page with lit bytes
        let before = page.page_digest();
        let mut game = Game::new(DomainSnapshot::default(), page);
        game.warm_init();
        assert_eq!(
            game.page().page_digest(),
            before,
            "the warm-init boundary draws and erases nothing"
        );
        assert!(
            game.text().is_some(),
            "even a spent session leaves the key loop showing a title"
        );
    }
}
