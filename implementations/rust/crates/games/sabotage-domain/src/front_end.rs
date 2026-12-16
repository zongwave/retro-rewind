//! 【P204a】The **front end's** half of a domain session: which door the next frame
//! goes through, and what a host may ask about the frame that just ran.
//!
//! Until now this little state machine existed once, inside `sabotage-native`
//! (【P203a】's `DomainEngine`), wrapped around the framebuffer. A second front end
//! (`sabotage-wasm`) needs the *same* answers — am I showing the title or a frame,
//! does the next key open a game or restart this one, has the life ended so the next
//! frame is the key loop's — and 【P162a】's lesson applies verbatim: two copies of a
//! door-picking loop age apart, and the day one of them changes the answer, the two
//! front ends live in different worlds while both stay green. So the machine of
//! picking doors lives here, next to the doors it picks, and each front end keeps
//! only what is genuinely its own: a window, an audio tap, a render target.
//!
//! What this deliberately does **not** own:
//! * rendering — the domain hands out page bytes ([`Session::hires_page`],
//!   [`Session::text_page`]); how they become pixels is the host's business
//!   (`apple2-machine`'s renderers for both front ends today);
//! * cycles, instructions, or a program counter — nothing in here counts a bus
//!   access, which is the whole point of the engine (【P203a】);
//! * the player's laws — the session takes the positions, the fire flag, and the key
//!   a host decided to press. A host that wants the shipped volley cadence calls
//!   [`crate::next_volley_key`] itself; that law is domain property, not front-end
//!   property, and keeping the call in the host is what makes "who decided this
//!   frame" answerable.

use crate::game::Game;
use crate::screen::HIRES_PAGE_SIZE;
use crate::text::TextPage;
use crate::{Bcd16, DomainSnapshot, RestartOutcome};

/// The flat 48K memory image the shared `apple2-machine` renderers read (their
/// "full 48K image" contract). A domain front end fills **two** ranges of it —
/// the HIRES page and the text page — and never draws anything out of the rest.
/// It is one number for both front ends so neither invents its own idea of how
/// large the canvas the renderers expect is.
pub const RAM_IMAGE_SIZE: usize = 0xC000;

/// What a call that was asked to run one game frame actually produced.
///
/// There is no program counter to report under this engine, and hosts that
/// already drive a machine backend ask exactly one question of the answer: "did
/// a frame body run, or is the key loop answering instead?". [`Boundary::Parked`]
/// is the machine's `$4044` in that question, and nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    /// A frame body ran.
    Frame,
    /// The session is at the title or parked after a death: the next steer key is
    /// what answers, not a frame body.
    Parked,
}

/// A domain session seen from the front end's side of the counter.
///
/// The state that a machine front end gets **for free** by owning one machine
/// instance is spelled out as fields here, because a session does not get it for
/// free:
/// * `opened` — the *first* start is a boot (attract → opening frame, [`Game::opening_from_press_at_positions`]),
///   every later start is a **restart of the same session**
///   ([`Game::restart_from_press_at_positions`]). That is the machine restarting the
///   program instead of reloading it: whatever survives a death on the board (the
///   RNG word's own walk, the high score, the sound latch) survives here only
///   because there is one session rather than a replacement;
/// * `playing` — frame bodies run on ticks only between an opening and a death. The
///   death is reported by [`crate::DomainSnapshot::restart_pending`] on the boundary
///   the machine's `$41E8` countdown reaches zero, and after that the session parks
///   (【P175a】: the key that killed you has already spent its strobe, so a host must
///   press **again** to leave the loop);
/// * `pending_key` — a key pressed while parked is answered by the **next** frame
///   call, which is when the machine's key loop would have seen it (【P176a】: the
///   strobe is spent before the frame body reads the code, so the order is the rule).
pub struct Session {
    game: Game,
    playing: bool,
    opened: bool,
    high: u32,
    positions: [f64; 2],
    fire: bool,
    pending_key: Option<u8>,
    frames: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// A session sitting at the title with nothing recorded yet.
    pub fn new() -> Self {
        Self {
            game: Game::attract(Bcd16::from_value(0)),
            playing: false,
            opened: false,
            high: 0,
            positions: [0.0, 0.0],
            fire: false,
            pending_key: None,
            frames: 0,
        }
    }

    /// Show the title for `high` (`None` leaves it at zero). There is nothing to
    /// boot: the attract boundary **is** the title, so this answers the way a host
    /// waiting on `$4044` expects — [`Boundary::Parked`].
    pub fn boot_to_title(&mut self, high: Option<u32>) -> Boundary {
        self.high = high.unwrap_or(0);
        self.game = Game::attract(Bcd16::from_value(self.high as u16));
        self.playing = false;
        self.opened = false;
        self.pending_key = None;
        Boundary::Parked
    }

    /// One game frame, or the door that answers instead of a frame.
    pub fn run_frame(&mut self) -> Boundary {
        if !self.playing {
            let Some(code) = self.pending_key else {
                return Boundary::Parked;
            };
            self.pending_key = None;
            if self.opened {
                self.game.press_key(code);
                if self
                    .game
                    .restart_from_press_at_positions(self.positions, self.fire)
                    != RestartOutcome::Restarted
                {
                    return Boundary::Parked;
                }
            } else {
                // The boot door is the **restart** door on an attract snapshot.
                // `Game::opening_from_press_at_positions` would be the shorter call, and it
                // is unusable here on purpose: it *asserts* that the code is one the key
                // loop accepts, because a library caller is expected to have looked. A
                // front end is handed whatever the human types, so it needs the form the
                // panic message itself recommends - attract, press, restart - which
                // refuses a stray keystroke by staying parked instead of by crashing. The
                // two forms are the same call for any accepted code: the opening door is
                // `attract` + `press_key` + that restart, with the counts derived from the
                // same two positions.
                self.game = Game::attract(Bcd16::from_value(self.high as u16));
                self.game.press_key(code);
                if self
                    .game
                    .restart_from_press_at_positions(self.positions, self.fire)
                    != RestartOutcome::Restarted
                {
                    return Boundary::Parked;
                }
                self.opened = true;
            }
            self.playing = true;
            self.frames += 1;
            return Boundary::Frame;
        }
        self.game.tick_positions(self.positions, self.fire);
        self.frames += 1;
        if self.game.snapshot().restart_pending {
            self.playing = false;
            return Boundary::Parked;
        }
        Boundary::Frame
    }

    /// The hand pressed a key. While a life is running it lands on the session's
    /// own latch before the next frame body; while parked it is held for the door
    /// call that follows (see [`Session::pending_key`]).
    pub fn key_down(&mut self, code: u8) {
        if self.playing {
            self.game.press_key(code);
        } else {
            self.pending_key = Some(code);
        }
    }

    /// Where the front end holds trimpot `index`. A domain frame door takes a
    /// **position**, never a count: the count is derived inside the session from
    /// the port its own `$42DE` names for this frame (【P184a】).
    pub fn set_paddle(&mut self, index: usize, value: f64) {
        if let Some(slot) = self.positions.get_mut(index) {
            *slot = value;
        }
    }

    /// The fire button. The frame door takes one flag and answers both paddle
    /// ports with it, which is what the machine's own button poll does when a
    /// host holds one button (【P149a】's three polls per frame share the flag).
    pub fn set_fire(&mut self, pressed: bool) {
        self.fire = pressed;
    }

    /// True while **no frame body runs** — the session waits at the door, either for the
    /// first steer key or for another one after a death. This is the boundary a host waits
    /// on, and it is deliberately its own question rather than [`Session::shows_text`]: a
    /// session parked after a death is waiting for a key *and* still drawing its HIRES page.
    pub fn is_parked(&self) -> bool {
        !self.playing
    }

    /// True while the host should draw the text page instead of the HIRES page.
    ///
    /// Only the **title** is a text screen; once a life has opened the display stays on the
    /// HIRES page for good, including every parked pass after a death. Measured 【P204a】 by
    /// driving the emulator backend and this session with identical input through a death:
    /// the board's rendered frame at `$4044` is byte-identical to its own last game frame
    /// for eight parked passes in a row, while this session's death sheet is never switched
    /// on. So the sheet is *authored* — [`Session::text_page`] still carries it, and the
    /// text axis still compares it at every parked boundary — and *not displayed*.
    pub fn shows_text(&self) -> bool {
        !self.playing && !self.opened
    }

    /// The HIRES page bytes the session drew: the flat `$2000..$4000` image, in
    /// page order. Only meaningful once a life is running — before the first
    /// opening frame the page is empty, and hosts should draw [`Session::text_page`].
    pub fn hires_page(&self) -> &[u8; HIRES_PAGE_SIZE] {
        self.game.page().page()
    }

    /// The title/death-sheet text page (`$0400` image bytes), or `None` for a
    /// session that was adopted mid-life and never authored one.
    pub fn text_page(&self) -> Option<&[u8]> {
        self.game.text().map(TextPage::page)
    }

    /// Frames this session has ridden — a pacing clock's only hand, since there are
    /// no cycles to accumulate.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// ★【P212a】How many speaker strobes (**`$C030`** reads) the **last frame body this
    /// session ran** cost — the number a front end needs before it can hand a host a
    /// speaker stream without an emulator under it. Straight off
    /// [`Game::frame_sound`], so it is the same figure the machine-level witness
    /// 【P207a】compared strobe by strobe against the bus: call A (**`$4138`**), the
    /// **`$628A`** rotor delay, call B (**`$4280`**).
    ///
    /// Three distinctions this exists to keep apart, because a front end calls it every
    /// frame and will paste the answer into a counter:
    /// * `None` means **no frame body has run yet** (a session still at the title). That
    ///   is not the same statement as `Some(0)`, which means a body ran with all three
    ///   sources quiet; a host that renders `None` as a zero claims a reading it never
    ///   got;
    /// * the answer belongs to the last **body**, not to the last [`Session::run_frame`]
    ///   call. A parked pass runs no body and leaves this figure where it was, so a host
    ///   that tallied per *call* would publish the same frame's strobes again; the hand
    ///   that tells the two apart is [`Session::frames`], which moves exactly when a body
    ///   ran (the front ends in `sabotage-wasm`/`sabotage-native` tally on that, not on
    ///   the boundary value);
    /// * it is a **count**, not a time. The session models which frames sound and how
    ///   much each costs; it does not model where inside a frame a strobe lands. A front
    ///   end that publishes cycle positions is publishing its own clock, and has to say
    ///   so — 【P204a】's nominal-pacing honesty, applied to the speaker axis.
    ///
    /// [`Game::frame_sound`]: crate::game::Game::frame_sound
    #[must_use]
    pub fn frame_spkr_reads(&self) -> Option<usize> {
        self.game
            .frame_sound()
            .map(|sound| usize::try_from(sound.spkr_reads()).unwrap_or(usize::MAX))
    }

    /// The score on the printout right now.
    pub fn score(&self) -> u32 {
        self.game.snapshot().score.value() as u32
    }

    /// The high score this session carries (it survives a restart, because the
    /// session does).
    pub fn high_score(&self) -> u32 {
        self.game.snapshot().high_score.value() as u32
    }

    /// The session's own reading of the frame boundary, for a host that wants to
    /// drive the shipped laws instead of scripting input.
    pub fn snapshot(&self) -> &DomainSnapshot {
        self.game.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player_policy::FIRE_KEY;

    /// The code the game's own key loop accepts to start a life. Named because a
    /// front end must never spell a machine byte twice (【P133a】's standard, applied
    /// to a test fixture).
    const STEER: u8 = 0xd9;
    /// Trimpots parked apart, so a frame door has two different answers to choose
    /// between (【P201a】's `PARK`).
    const PARK: [f64; 2] = [0.05, 0.30];

    fn a_cabinet() -> Session {
        let mut desk = Session::new();
        desk.boot_to_title(Some(6));
        desk.set_paddle(0, PARK[0]);
        desk.set_paddle(1, PARK[1]);
        desk
    }

    fn open_a_life(desk: &mut Session) {
        desk.key_down(STEER);
        assert_eq!(
            desk.run_frame(),
            Boundary::Frame,
            "the steer key should open a life"
        );
    }

    /// A parked session answers the key loop and **nothing else**: without a key,
    /// `run_frame` neither opens a game nor invents a frame.
    #[test]
    fn a_session_without_a_key_never_runs_a_frame() {
        let mut desk = a_cabinet();
        for _ in 0..8 {
            assert_eq!(desk.run_frame(), Boundary::Parked);
        }
        assert_eq!(desk.frames(), 0, "a parked session rode frames anyway");
        assert!(desk.shows_text(), "the title should be what is drawn");
        assert_eq!(desk.high_score(), 6, "boot did not carry the high score");
    }

    /// ★【P212a】The speaker question a front end asks has **three** answers, and the
    /// session must be able to tell them apart: no body has run (`None`), a body ran and
    /// was quiet (`Some(0)`), a body ran and sounded (`Some(n)`). At the title only the
    /// first is available — eight parked passes must not invent a count — and the frame
    /// that opens a life must produce one, because that frame body really ran.
    #[test]
    fn the_speaker_count_distinguishes_no_body_from_a_quiet_body() {
        let mut desk = a_cabinet();
        for _ in 0..8 {
            assert_eq!(desk.run_frame(), Boundary::Parked);
            assert_eq!(
                desk.frame_spkr_reads(),
                None,
                "a parked pass ran no frame body, so it owes the speaker no number"
            );
        }
        open_a_life(&mut desk);
        assert!(
            desk.frame_spkr_reads().is_some(),
            "the frame that opened a life ran a body and must report a count"
        );
        assert_eq!(
            desk.run_frame(),
            Boundary::Frame,
            "the life should still be running one frame later"
        );
        assert!(
            desk.frame_spkr_reads().is_some(),
            "a ridden frame always owes a count, quiet or not"
        );
    }

    /// A key the key loop does not accept is refused, and the session stays parked
    /// holding **no** stale answer: if a refused key were kept, the next `run_frame`
    /// would try the door again with it forever.
    #[test]
    fn a_refused_key_leaves_the_session_waiting_for_a_real_one() {
        let mut desk = a_cabinet();
        desk.key_down(b' ');
        assert_eq!(
            desk.run_frame(),
            Boundary::Parked,
            "the space bar should not open a game"
        );
        assert!(
            desk.shows_text(),
            "a refused key must not start drawing a game"
        );
        assert_eq!(desk.frames(), 0, "a refused key rode a frame");
        desk.key_down(STEER);
        assert_eq!(
            desk.run_frame(),
            Boundary::Frame,
            "the steer key should still work"
        );
    }

    /// The hand is heard **by the frame that is about to run**, not by a later one:
    /// a key pressed mid-life goes straight onto the session's own latch, and the
    /// shipped fire key shows up in the world as a shell within the machine's own
    /// polling window (【P149a】: at most three polls a frame, so a strobe cannot
    /// take more than a few frames to answer).
    #[test]
    fn a_key_pressed_during_a_life_is_answered_by_the_next_frames_body() {
        let mut desk = a_cabinet();
        open_a_life(&mut desk);
        for _ in 0..40 {
            desk.run_frame();
        }
        assert_eq!(
            desk.snapshot()
                .shells
                .iter()
                .filter(|s| s.is_active())
                .count(),
            0,
            "this fixture should start with nothing in the air before the hand presses"
        );
        desk.key_down(FIRE_KEY);
        let mut shells = 0;
        for _ in 0..12 {
            desk.run_frame();
            shells = desk
                .snapshot()
                .shells
                .iter()
                .filter(|s| s.is_active())
                .count();
            if shells > 0 {
                break;
            }
        }
        assert!(
            shells > 0,
            "a fire strobe pressed mid-life never became a shell within 12 frames"
        );
    }

    /// The two halves of "a death parks the session": the **same** session restarts
    /// (high score and frame counter survive, because the machine restarts the
    /// program rather than reloading it), and nothing the hand pressed **during**
    /// the life restarts it afterwards. That second half is the front end's own
    /// trap: a key held back for a later door call is a key the key loop would
    /// never have seen, and 【P175a】's "the key that killed you cannot be the key
    /// that restarts you" generalises to "no key from the life can".
    #[test]
    fn a_death_parks_the_same_session_and_remembers_no_key_from_the_life() {
        let mut desk = a_cabinet();
        open_a_life(&mut desk);
        desk.key_down(STEER);
        for _ in 0..40_000 {
            if desk.run_frame() == Boundary::Parked {
                break;
            }
        }
        assert!(
            !desk.shows_text(),
            "a death should leave the hires screen up, not switch the sheet on"
        );
        assert!(
            desk.text_page().is_some(),
            "the session stopped authoring the death sheet it is measured against"
        );
        let frames_at_death = desk.frames();
        let high_at_death = desk.high_score();
        assert!(
            frames_at_death > 100,
            "the life was too short to mean anything: {frames_at_death}"
        );
        for _ in 0..40 {
            assert_eq!(
                desk.run_frame(),
                Boundary::Parked,
                "a key pressed during the life restarted the game without a new press"
            );
        }
        assert_eq!(
            desk.frames(),
            frames_at_death,
            "a parked session rode frames"
        );

        desk.key_down(STEER);
        assert_eq!(
            desk.run_frame(),
            Boundary::Frame,
            "a fresh steer key should restart the same session"
        );
        assert_eq!(
            desk.high_score(),
            high_at_death,
            "the restart replaced the session instead of continuing it"
        );
        assert_eq!(desk.frames(), frames_at_death + 1);
    }

    /// The display half of a death, which is not the boundary half: while the session waits
    /// at the door its screen keeps the last HIRES frame. 【P204a】 measured the emulator
    /// doing exactly this — its rendered frame is byte-identical to its own last game frame
    /// across eight parked passes — so the front end that switched to the text sheet here
    /// was a frame ahead of the board. The tooth: a session that switches the sheet on while
    /// parked, or whose parked passes move the page, goes red on both halves.
    #[test]
    fn a_death_leaves_the_last_hires_frame_on_the_screen() {
        let mut desk = a_cabinet();
        open_a_life(&mut desk);
        let mut died = false;
        for _ in 0..40_000 {
            if desk.run_frame() == Boundary::Parked {
                died = true;
                break;
            }
        }
        assert!(died, "the fixture life never ended");
        assert!(desk.is_parked(), "a death should park the session");
        let screen = *desk.hires_page();
        for park in 1..=8 {
            assert_eq!(
                desk.run_frame(),
                Boundary::Parked,
                "park {park} rode a frame"
            );
            assert!(
                !desk.shows_text(),
                "park {park} switched the death sheet onto a screen the board leaves in hires"
            );
            assert_eq!(
                desk.hires_page(),
                &screen,
                "park {park} moved the page the screen shows"
            );
        }
        assert!(
            desk.text_page().is_some(),
            "the sheet stays authored even while nothing displays it"
        );
    }
}
