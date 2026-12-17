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

use crate::clock::{tick_with_screen, update_game_with_screen, FrameSound, PageFrame};
use crate::flier_art::{flier_bitmaps, flier_leg_arts};
use crate::input::{paddle_count_for_position, paddle_counts_for_positions, GunInput, KeyLatch};
use crate::restart::restart_late_entry;
use crate::restart::{
    late_entry_step, restart_step_with_page, LateEntryInput, RestartInput, RestartOutcome,
    RELOAD_TAIL_BODY_PADDLE,
};
use crate::rules::promote_high_score;
use crate::score::Bcd16;
use crate::screen::{BombDrawLog, RngArrivals, ScoreArrivals, Screen};
use crate::state::{DomainSnapshot, Printout};
use crate::text::TextPage;
use crate::updates::CityEdgeEscape;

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
    /// printed at boot. 【P90a】that page is **reconstructable** after all, and
    /// from two bytes: the boot printout's authoring pair is `(0, restored high)`
    /// and the restored high is already in the snapshot, so
    /// [`DomainSnapshot::printout`] carries the claim and an adoption that is
    /// handed one gets its page from [`Game::new`] onward. An adoption handed no
    /// claim stays pageless because it has nothing to claim — and the machine
    /// convention pins `None` as **unobserved**, never as "the board is blank"
    /// (`domain_title_screen_tests`, P83a's store census).
    ///
    /// 【P84a】printing has a **second arrival**: [`Game::warm_init`] reprints
    /// this page at game-over from the score as it stands — and a session
    /// adopted by [`Game::new`], which starts `None`, gets its first page here.
    /// 【P86a】that arrival is no longer a caller's job: the death frame's own
    /// [`Game::tick`] runs it, so `None` now means "no life has ended yet in this
    /// session", and the page you get is the score the last life died with.
    text: Option<TextPage>,
    /// The speaker axis of the last frame body this session ran, or `None`
    /// while it has not run one. See [`FrameSound`]; [`Game::frame_sound`]
    /// is the read. Deliberately **not** snapshot state: it reports the frame
    /// rather than carrying any of it, so adding it cannot move a state fold.
    last_sound: Option<FrameSound>,
    /// 【P227b】The reseat scan's edge report for the last frame body this session
    /// ran. Read it with [`Game::city_edge_escape`]. The same reason as
    /// `last_sound` two lines above: it reports the frame rather than carrying
    /// any of it, so it cannot move a state fold — and, unlike the panic it
    /// replaces, it cannot end a ride whose board simply ran off the end of the
    /// ground table.
    last_city_edge: Option<CityEdgeEscape>,
    /// The `$C000` **key latch** — the board's, not the program's — now owned by
    /// the session. 【P175a】
    ///
    /// This is the state the ledger's 「哪一帧按下」 question turns on. Every ride in
    /// this workspace has answered "the hand pressed on frame N" by *replaying the
    /// byte* the emulator's bus had latched by then, so the emulator was the thing
    /// that remembered the press. [`Game::press_key` remembers it here instead, and
    /// [`Game::tick`] resolves it into the frame's reading with
    /// [`Game::tick`]'s clear, so a session can now say which frames its own hand
    /// pressed on with no board anywhere near it.
    ///
    /// See [`KeyLatch`] for why this is not [`DomainSnapshot`] state: the snapshot
    /// is the program's RAM and is diffed field by field against the machine; the
    /// latch lives in the bus, outside the 48 KiB, and dies with the session rather
    /// than with the run.
    keyboard: KeyLatch,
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

/// 【P192a】One frame's side effects read out of the session's own observability
/// windows in a single record. See [`Game::frame_effects`] for what each drawer is
/// measured by and which half of the name is boundary-closed rather than windowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameEffects {
    /// Page stores this frame's drawers recorded ([`Screen::page_changes`]).
    /// A value of zero is a statement, not a shrug: an idle frame's honest count.
    pub page_writes: usize,
    /// The frame's whole `$C030` budget, identical by construction to
    /// [`FrameSound::spkr_reads`].
    pub spkr_reads: usize,
    /// Score stores this frame paid ([`Screen::score_arrivals`]).
    pub score_events: usize,
    /// 【P195a】Random-number steps this frame took ([`Screen::rng_arrivals`]).
    /// A count of **steps**, not of bus stores: the machine answers each shrapnel
    /// step with two stores (`$42E4` then `$42E5`), so a body frame reads fourteen
    /// here and twenty-eight on the board's census.
    pub rng_draws: usize,
    /// 【P193a】Page bytes **net** changed this frame ([`Screen::net_page_changed`])
    /// — bytes stored this frame whose final value differs from the frame start.
    /// This is the drawer a ride can close against the board every frame, because
    /// the board's two page images answer exactly this question and nothing else;
    /// `page_writes` above stays the domain-only stream count.
    pub page_changed_net: usize,
}

impl Game {
    /// Open a session on a snapshot and a page - in practice the state a booted
    /// machine holds at a frame boundary.
    ///
    /// 【P90a】when the snapshot carries a [`DomainSnapshot::printout`] claim the
    /// session **starts with that page**, rebuilt through
    /// [`TextPage::print_title`] — the claim, not the live score, authors it, and
    /// no page bytes cross the boundary. A claim-free snapshot stays pageless.
    /// The claim is the caller's statement (see the field docs for who may make
    /// it); this constructor honours it and never invents one.
    pub fn new(snapshot: DomainSnapshot, page: Screen) -> Self {
        let printout = snapshot.printout;
        let text = printout.map(|pair| {
            let mut text = TextPage::new();
            text.print_title(pair.score, pair.high_score);
            text
        });
        Self {
            snapshot,
            page,
            text,
            last_sound: None,
            last_city_edge: None,
            keyboard: KeyLatch::at_rest(),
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
        // ★【P214a】The boot boundary raises the wait flag, because the board does:
        // `SemanticMachine::boot_to_title` parks at `$4044`, the same loop a death
        // parks at, and the door out of both is `restart_step`. `Session::boot_to_title`
        // has always answered `Boundary::Parked` here — this flag is that answer
        // written into the snapshot, so the machine's own reading (`pc == $4044`) and
        // the domain's agree on the boot boundary instead of needing an exemption.
        let snapshot = DomainSnapshot {
            high_score,
            restart_pending: true,
            printout: Some(Printout {
                score: Bcd16::ZERO,
                high_score,
            }),
            ..DomainSnapshot::default()
        };
        let mut text = TextPage::new();
        text.print_title(snapshot.score, snapshot.high_score);
        Self {
            snapshot,
            page: Screen::default(),
            text: Some(text),
            last_sound: None,
            last_city_edge: None,
            keyboard: KeyLatch::at_rest(),
        }
    }

    /// The text page this session shows, if it has one.
    ///
    /// See the field docs: authored at the attract boundary ([`Game::attract`],
    /// [`Game::opening`]), `None` for a session [`Game::new`] adopted from a
    /// mid-game snapshot. **One** frame writes it: the frame that dies, whose
    /// [`Game::tick`] runs the warm-init boundary itself (【P86a】). Every other
    /// frame of a life leaves the page alone — on the machine it still holds the
    /// title screen as printed at boot, score digits and all, which is why
    /// carrying it costs no per-frame work (`domain_text_author_tests` censuses
    /// those stores at the bus: zero across a whole life, `domain_game_over_tests`
    /// rides the one frame that is not zero).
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
    ///
    /// 【P86a】a caller no longer has to know this boundary exists: [`Game::tick`]
    /// runs it on the frame whose gun-timer `DEC` ends the life, which is where
    /// the machine runs it. Calling it by hand stays legal and idempotent, for
    /// forensics that stop a board at `$400E` — which is what the machine
    /// witnesses in `sabotage-semantic`'s `domain_game_over_tests` do.
    pub fn warm_init(&mut self) {
        self.snapshot.high_score =
            promote_high_score(self.snapshot.score, self.snapshot.high_score);
        let mut text = TextPage::new();
        text.print_title(self.snapshot.score, self.snapshot.high_score);
        self.snapshot.printout = Some(Printout {
            score: self.snapshot.score,
            high_score: self.snapshot.high_score,
        });
        self.text = Some(text);
        // `$4041 STX $C010`, the `STX $C010` warm init runs on its way into the key
        // loop: anything still strobed when the life ended is swallowed before the
        // loop ever reads it. [`Game::tick`] has already run this clear for a
        // session that died inside a frame body; the call stays for the forensics
        // that stop a board at `$400E` and call this boundary directly.
        self.keyboard.clear_strobe();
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
    pub fn opening_after_keyloop(
        high_score: Bcd16,
        restart: RestartInput,
        frame: GunInput,
    ) -> Self {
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

    /// ★【P177a】/【P180a】The opening a **hand** can be given: the same first frame as
    /// [`Game::opening_after_keyloop`], built by pressing the steer **code** and holding two knobs,
    /// so the opening names **no** `$C000` byte at all — the press, the two calibration counts, and
    /// the frame's paddle half are the whole input.
    ///
    /// The point is not the sugar — it is that the opening runs through the same door as every
    /// later life: the press goes into the session's own [`KeyLatch`] and
    /// [`Game::restart_from_press_by_hand`] reads it back at `$4044`'s moment, so a front end is
    /// built out of one kind of event only (a press between frames, plus what the hand holds on the
    /// two knobs). The board-free ride in `lifecycle_tests` is the witness that
    /// attract-play-die-restart needs nothing else: its six lives all open on presses, the first one
    /// included.
    ///
    /// `steer_code` is a seven-bit code — `$D9`/`$CE`'s other half, `0x59` or `0x4E`. Handing a
    /// strobed byte is the hardware's direction, not the hand's ([`KeyLatch::press`] masks it for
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
    pub fn opening_from_press_by_hand(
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

    /// ★【P185a】[`Game::opening_from_press_by_hand`] with the whole paddle half arriving as the
    /// two **knob positions** a host holds: no count anywhere, and no port named by the caller.
    ///
    /// This is [`Game::tick_positions`]'s shape for the one frame that has no frame head — and the
    /// one place where the two doors ask **different** questions about which knob the frame reads.
    /// A normal frame reads the port its session is standing on ([`Game::tick_positions`], `$42DE`
    /// read before the body); this frame reads the port the **reload tail** ends on
    /// ([`RELOAD_TAIL_BODY_PADDLE`]), because the tail writes `$42DE` twice more before the body
    /// runs (【P134a】 derived the order, 【P137a】 measured it, 【P142a】 read the pair that reaches
    /// the body). So the body's count comes from `position[RELOAD_TAIL_BODY_PADDLE]` while the two
    /// calibration readings come from **both** positions in port order, exactly as the tail's two
    /// `read_paddle` calls visit them.
    ///
    /// `fire` presses both button indices, for the 【P149a】 reason recorded on
    /// [`Game::tick_positions`].
    ///
    /// # Panics
    ///
    /// Exactly as [`Game::opening_from_press_by_hand`] does, when `steer_code` is not a code the
    /// loop accepts.
    pub fn opening_from_press_at_positions(
        high_score: Bcd16,
        steer_code: u8,
        position: [f64; 2],
        fire: bool,
    ) -> Self {
        Self::opening_from_press_by_hand(
            high_score,
            steer_code,
            paddle_counts_for_positions(position),
            paddle_count_for_position(position[usize::from(RELOAD_TAIL_BODY_PADDLE)]),
            [fire, fire],
        )
    }

    /// One machine frame: the domain resolves the flier windows and leg art
    /// from its own tables and art (records in, bytes out - see
    /// [`crate::flier_art`]), assembles the [`PageFrame`], and runs
    /// [`tick_with_screen`]. No caller, and no board, is in this path.
    ///
    /// 【P86a】the frame that **dies** runs the warm-init boundary
    /// ([`Game::warm_init`]) before it returns, because the machine's does: the
    /// gun-timer tail's `DEC` reaching zero leaves the frame body and falls into
    /// `$400E`, and only then into the key loop at `$4044` — so at that frame
    /// boundary the high score has already been copied and the text page already
    /// reprinted. A [`Game`] that stopped at the frame body would be a frame
    /// behind the board, and every caller would have to know to close the gap.
    /// The trigger is the **rising edge** of
    /// [`DomainSnapshot::restart_pending`], so one death means exactly one
    /// reprint: the key loop that follows prints nothing (P82a — `$6D8C` has one
    /// caller and it is not in a frame), and a second life's death prints again
    /// from its own score.
    ///
    /// A frame body runs only where the board runs one. A session whose latch is
    /// already raised is parked at `$4044`, where the machine has **no frame
    /// body**: the next call there is [`Game::restart_frame`], and the
    /// `debug_assert` says so instead of drawing a frame the board never drew.
    fn tick_on(&mut self, input: GunInput) {
        debug_assert!(
            !self.snapshot.restart_pending,
            "the key loop has no frame body: answer a parked session with Game::restart_frame"
        );
        let was_pending = self.snapshot.restart_pending;
        // 【P193a】close-then-anchor: one net window per frame, opened before the
        // body runs and left open for the reader (see [`Screen::close_net_window`]).
        self.page.close_net_window();
        self.page.anchor_net();
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(&mut self.page, &bitmaps, &legs);
        let report = tick_with_screen(&mut self.snapshot, &mut frame, input);
        self.last_sound = Some(report.sound);
        self.last_city_edge = report.city_edge;
        // `$4173`: the frame body clears the key strobe it just read, and warm
        // init's own `STX $C010` at `$4041` clears it again on a frame that dies —
        // idempotent, so one call covers both. A session driven from the board
        // never has a strobe here to clear (its latch was never armed), which is
        // what keeps this a no-op for every ride whose hand has not pressed.
        self.keyboard.clear_strobe();
        if !was_pending && self.snapshot.restart_pending {
            self.warm_init();
        }
    }

    /// The session's `$C000` latch. 【P175a】See [`KeyLatch`].
    #[must_use]
    pub const fn keyboard(&self) -> KeyLatch {
        self.keyboard
    }

    /// The byte the next frame body's `LDA $C000` reads: the latch's reading, which
    /// is also the read the `sabotage-semantic` rides compare the emulator's bus
    /// against.
    #[must_use]
    pub const fn keyboard_reading(&self) -> u8 {
        self.keyboard.reading()
    }

    /// A hand presses `ascii` between two frames. 【P175a】
    ///
    /// Between frames is the only resolution the board offers, and this call keeps
    /// to it: the press belongs to the **next** frame body that looks, and to
    /// exactly one of them ([`KeyLatch`]). Calling it twice before a frame runs is
    /// the same event as calling it once, unless the code differs — the latch holds
    /// a code and a strobe, not a queue.
    ///
    /// A press arriving while the session is parked at the key loop is **not**
    /// routed here: the key loop reads its own `$C000` and hands that byte to
    /// [`Game::restart_frame`]/[`Game::restart_after_death`] as
    /// [`RestartInput::keyboard`]. The latch is still the right model of what the
    /// loop does with it — `$404B` clears whatever the loop saw, which is why the
    /// key that was merely *held* through the death frame can never be the key that
    /// opens the next life, and both `restart_*` calls clear the latch when their
    /// reading carried the strobe.
    pub fn press_key(&mut self, ascii: u8) {
        self.keyboard.press(ascii);
    }

    /// One machine frame, driven by a **hand**: the caller supplies the paddle half —
    /// a count and the two button states — and the keyboard half comes out of this
    /// session's own [`KeyLatch`]. ★【P181a】this is the **only** door into a frame body,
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
    pub fn tick(&mut self, paddle_count: u8, paddle_buttons: [bool; 2]) -> GunInput {
        let input = GunInput {
            keyboard: self.keyboard.reading(),
            paddle_count,
            paddle_buttons,
        };
        self.tick_on(input);
        input
    }

    /// ★【P184a】One frame driven by the two **trimpot positions** a host holds and one button —
    /// the input a front end actually has, with no count, no window, and no emulator to read a
    /// scale constant from.
    ///
    /// [`Game::tick`] takes the count the poll loop leaves in `Y`, which is a fact about a
    /// `read_paddle` **call**: a harness riding a live 6502 has it, a mouse does not. This answers
    /// the two questions the domain owns and then walks through that same door —
    ///
    /// * **which port this frame reads** is the session's own `$42DE`
    ///   ([`DomainSnapshot::paddle_num`]) read *before* the frame runs, the law 【P137a】/【P139a】
    ///   measured and every ride in `domain_paddle_band_tests` now applies by hand;
    /// * **what count that port's position produces** comes from
    ///   [`paddle_count_for_position`](crate::paddle_count_for_position).
    ///
    /// `fire` presses **both** buttons on purpose: while the movement gate is unarmed `$42DE`
    /// alternates every frame, so pressing only the index this frame happens to read would make
    /// the shot depend on that phase (the ledger's "press both button indices" rule, from
    /// 【P149a】). A host with two real buttons can pass them apart by calling [`Game::tick`]
    /// directly; this is the one-knob shape.
    ///
    /// Like [`Game::tick`] this runs a frame body only where the board runs one, and returns the
    /// record of the frame that ran.
    pub fn tick_positions(&mut self, position: [f64; 2], fire: bool) -> GunInput {
        let num = usize::from(self.snapshot.paddle_num);
        let count = paddle_count_for_position(position[num]);
        self.tick(count, [fire, fire])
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
    /// same 46 instructions with `X=$FF`/`A=$34` each time. ★【P134a】A caller that is not
    /// reproducing a machine run — which is what the 去模拟器 end state is about — reaches for
    /// [`Game::restart_after_death`] instead and lets the session derive that pair itself.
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
    pub fn restart_after_death(
        &mut self,
        restart: RestartInput,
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
        let late = restart_late_entry(&self.snapshot);
        self.finish_restart(late, input)
    }

    /// ★【P176a】/【P180a】The restart a **hand** gives from beginning to end: the paddle half
    /// arrives as a count and two button states, and **both** `$C000` halves — the byte the key loop
    /// sees and the byte the frame's body reads — come out of this session's own [`KeyLatch`]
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
    pub fn restart_from_press_by_hand(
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

    /// ★【P185a】The restart frame a **hand on two knobs** can be given: the calibration pair comes
    /// from both positions and the frame body's count comes from the knob the reload tail ends on,
    /// so nothing on this door is a count, a window, or a port index the caller looked up on a board.
    ///
    /// Which knob the body reads is the content of this call, and it is **not** the rule
    /// [`Game::tick_positions`] uses for an ordinary frame:
    ///
    /// * an ordinary frame reads the port its own `$42DE` names before the body runs — the session
    ///   is mid-life and that byte is the game's own alternation (【P137a】/【P139a】);
    /// * the restart frame reads the port the **reload tail** leaves behind
    ///   ([`RELOAD_TAIL_BODY_PADDLE`]), because the tail's own two calibration writes to `$42DE`
    ///   land last (【P134a】 derived it, 【P137a】 measured it, 【P142a】 recorded the body's pair as
    ///   `(port 1, count 75)` with the knobs parked apart).
    ///
    /// ★【P185a】 asked the first version of this door the ordinary question — `position[num]` with
    /// `num` read off the session that had just died — and the board answered differently on the
    /// restart boundary itself (see `sabotage-semantic`'s `a_whole_life_rides_on_positions_alone`,
    /// which dies a life that had read port 0 on all but two of its frames, so the two questions
    /// cannot be confused there). A dead session's `paddle_num` is a fact about the life that ended;
    /// the reload tail is what the restart frame reads its paddle from.
    ///
    /// `fire` presses both button indices, for the 【P149a】 reason on [`Game::tick_positions`].
    pub fn restart_from_press_at_positions(
        &mut self,
        position: [f64; 2],
        fire: bool,
    ) -> RestartOutcome {
        self.restart_from_press_by_hand(
            paddle_counts_for_positions(position),
            paddle_count_for_position(position[usize::from(RELOAD_TAIL_BODY_PADDLE)]),
            [fire, fire],
        )
    }

    /// `$404B`: a key the wait loop saw has its strobe cleared whether or not the
    /// code was one it accepted — `$4049/$404B` run before the `$CE`/`$D9`
    /// compares, so a wrong key is spent, not left over for the next frame. A
    /// reading without the strobe is the loop spinning on nothing, which clears
    /// nothing.
    fn note_key_loop_reading(&mut self, restart: RestartInput) {
        if restart.keyboard & crate::input::KEY_STROBE_BIT != 0 {
            self.keyboard.clear_strobe();
        }
    }

    /// The half of a restart that runs once the key loop has accepted a steer key: the
    /// late-entry header, then the frame body — with no frame head, which is the machine's
    /// shape (see [`Game::restart_frame`]).
    fn finish_restart(&mut self, late: LateEntryInput, input: GunInput) -> RestartOutcome {
        // `$404B`: the key loop clears the strobe the moment it sees one, before it
        // compares the code, and the restart frame's body clears it again at
        // `$4173`. Either way the accepted key is spent — it does not also fire or
        // steer the frame it opened.
        self.keyboard.clear_strobe();
        late_entry_step(&mut self.snapshot, late);
        let bitmaps = flier_bitmaps(&self.snapshot.fliers);
        let legs = flier_leg_arts(&self.snapshot.fliers);
        let mut frame = PageFrame::new(&mut self.page, &bitmaps, &legs);
        let report = update_game_with_screen(&mut self.snapshot, &mut frame, input);
        self.last_sound = Some(report.sound);
        self.last_city_edge = report.city_edge;
        RestartOutcome::Restarted
    }

    /// 【P192a】What **one frame's side effects** look like read out of the session's
    /// own observability windows, in one view: how many page stores the frame's
    /// drawers recorded, how many `$C030` reads the three bursts spent, how many
    /// score stores landed — with the two event streams reachable from the same call.
    ///
    /// Until now the frame's consequences sat on axes a reader had to visit one at a
    /// time ([`Game::frame_sound`], [`Screen::page_changes`], the boundary field
    /// equality that alone spoke for scoring). This is the type the
    /// [`SoundArrivals`] doc names ("the frame's non-graphical consequences — sound
    /// today, score and RNG tomorrow — have to sit on the same axis"): one call, one
    /// record, every drawer either measured by a window here or closed at the
    /// boundary by a field equality that has its own name in the record.
    ///
    /// Like the windows it reads it is **reporting**: it changes no byte and folds no
    /// state, and every number comes out of the session itself. Positions inside the
    /// streams are meaningful only with the recorders armed
    /// ([`Screen::arm_page_change_log`] — the switch the score drawer shares, and
    /// [`Screen::arm_sound_arrivals`] for the bursts). The **RNG half of the name is
    /// boundary-closed, not windowed**: the frame has a dozen RNG writers, and only
    /// the `$5BB8` one pays a score, so this view carries the score drawer and lets
    /// the per-frame field equality answer for the rest of the RNG — a debt, named,
    /// not a silent gap.
    /// 【P192a】The unified per-frame side-effect view for the last frame body this
    /// session ran. `page_writes` reads the session's own write stream, `spkr_reads`
    /// the frame's own burst accounting, `score_events` the `$5BB8` arrivals —
    /// nothing here reads a board, and a frame body that never ran reports `None`
    /// through [`Game::frame_sound`] rather than an invented zero.
    #[must_use]
    pub fn frame_effects(&self) -> FrameEffects {
        let page = &self.page;
        FrameEffects {
            page_writes: page.page_changes().len(),
            spkr_reads: self
                .last_sound
                .expect("no frame body has run yet in this session")
                .spkr_reads() as usize,
            score_events: page.score_arrivals().arrivals().len(),
            rng_draws: page.rng_arrivals().arrivals().len(),
            page_changed_net: page.net_page_changed(),
        }
    }

    /// 【P207】This frame's side effects in **one** order across all three kinds,
    /// straight off the session's page recorder ([`Screen::side_effects`]) — the
    /// interleaving of [`Game::sound_arrivals`], [`Game::score_arrivals`] and
    /// [`Game::rng_arrivals`] that no single window can state. Cleared by every tick,
    /// so one arm of the kind's own switch plus one [`Game::tick`] describes one frame.
    #[must_use]
    pub fn side_effects(&self) -> &[crate::screen::SideEffect] {
        self.page.side_effects()
    }

    /// 【P207】Effects past [`crate::screen::SIDE_EFFECT_STREAM_CAPACITY`] this frame.
    #[must_use]
    pub fn side_effects_overflow(&self) -> u32 {
        self.page.side_effects_overflow()
    }

    /// This frame's `$5BB8` score stores, straight off the session's page recorder
    /// (【P192a】[`Screen::score_arrivals`], an owned `Copy` window — call
    /// [`ScoreArrivals::arrivals`] on it for the ordered stream).
    #[must_use]
    pub fn score_arrivals(&self) -> ScoreArrivals {
        self.page.score_arrivals()
    }

    /// 【P195a】The frame's random-number steps, straight off the session's page
    /// recorder (【P195a】[`Screen::rng_arrivals`], an owned `Copy` window — call
    /// [`RngArrivals::arrivals`] on it for the ordered stream).
    #[must_use]
    pub fn rng_arrivals(&self) -> RngArrivals {
        self.page.rng_arrivals()
    }

    /// The speaker axis of the last frame body this session ran.
    ///
    /// The frame's whole `$C030` budget - call A, the `$628A` rotor delay, call
    /// B - so [`FrameSound::spkr_reads`] is exactly how far an emulator's speaker
    /// counter moves between the two frame boundaries this call sits on. `None`
    /// means no frame body has run yet in this session; both [`Game::tick`] and a
    /// passing [`Game::restart_frame`] replace it, which is the same
    /// frame-body-only boundary [`Game::page`] reports.
    #[must_use]
    pub const fn frame_sound(&self) -> Option<FrameSound> {
        self.last_sound
    }

    /// 【P227b】Did the last frame body's reseat scan walk off the end of the
    /// 40-column ground table?
    ///
    /// `None` is the ordinary answer, and it is the answer every ride in
    /// `sabotage-semantic` asserts frame by frame (`bot_ride_frame`). `Some`
    /// means `check_sabotage_with_screen` declined that frame: it drew nothing
    /// and did not re-seed the walker, while the machine — which reads bytes
    /// outside the board at that point, and P227a measured it digging the
    /// difficulty ramp's entry 0, a byte the next game loads back — kept going.
    /// From that frame on the two sides are apart, and this model reports the
    /// fact instead of either crashing on it or inventing the missing bytes. The
    /// two halves will not close the same way, which is why the side is part of
    /// the value.
    #[must_use]
    pub const fn city_edge_escape(&self) -> Option<CityEdgeEscape> {
        self.last_city_edge
    }

    /// Park the sound latch `$6CD5:$6CD6` to a pair the forensics band also parked
    /// in the machine, so a **perturbed** machine and the model can ride the same
    /// per-frame contract.
    ///
    /// This is state the machine really has, not a licence to invent: the latch is
    /// [`DomainSnapshot::sound_pair`], with a single reader (`$6C5C`) and exactly
    /// three writers inside a frame body — the two `$4ABE` landing legs and the
    /// `$5DEA` fire arm. A band that stores a pair into RAM at a frame boundary has
    /// to store the same pair here at the same boundary, or the two sides are not
    /// describing one frame. **No rule reaches the latch through this** — a frame
    /// body touches it only through the three writers above — so a session that
    /// never calls it is exactly the session the standalone replay rides, and this
    /// cannot smuggle a change into a ride that claims not to be perturbed.
    ///
    /// Its reason to exist is a specific 欠账: the directed-perturbation band used
    /// to adopt the machine's whole snapshot each frame and then call
    /// [`tick`], which cannot show the latch's *evolution* agrees. Parking at the
    /// boundary and letting both sides run alone is the shape that does
    /// (`domain_sound_gate_probe_tests`).
    pub fn park_sound_pair(&mut self, pair: [u8; 2]) {
        self.snapshot.sound_pair = pair;
    }

    /// Park the bomber-phase byte `$42DA` to whatever a forensics band also poked in the
    /// machine, so a **wave-forced** board and the model still describe one frame.
    ///
    /// [`DomainSnapshot::bomber_mode`] *is* that byte. Inside a frame it has exactly one
    /// writer — the wave-progress dispatch at `$4118-$411D`, which sets it to `100` when the
    /// wave counter reaches `6` — one clear at `$40C9` (the bomber reset, taken once the
    /// wave's drop budget `$42DB` is spent) and warm init's zero. Nothing decrements it per
    /// frame, so a band that stores a value at the boundary leaves the game free to take the
    /// byte back on its own terms, exactly like [`Game::park_sound_pair`] leaves the latch.
    ///
    /// Why a band needs it at all: bombs exist only while this byte is nonzero
    /// (`update_bomb_drop` returns at once when it is zero), and no ride driven by keyboard
    /// or paddles ever completes a wave — 【P109a】's scan: 3 seeds x 8,000 frames never moved
    /// `$42DA`, `$42D5` or `$6CD7` off zero, and 【P125a】 confirmed it from the other side
    /// (a worse player, 8 lives, reaches none of the branches that need a busy world).
    /// Forcing the phase byte is the one honest lever left: the game then fills **both gates
    /// through its own writers** (`inc $6CD7` once per falling bomb at `$6A12`, `inc $42D5`
    /// once per `status >= 6` flier record at `$62B7`), so the gates open because a bomb
    /// fell, not because a test held them open.
    ///
    /// **No rule reaches the phase through this.** Every pinned shape in the ledger, the
    /// standalone replay included, runs a session that never calls it.
    pub fn park_bomber_phase(&mut self, mode: u8) {
        self.snapshot.bomber_mode = mode;
    }

    /// Park the bomber wave's **drop budget** `$42DB` to whatever a forensics band also poked
    /// in the machine — in other words, hand the wave a drop quota of its own choosing.
    ///
    /// [`DomainSnapshot::bomb_drop_counter`] *is* that byte, and the ledger has now read it on
    /// every boundary of four bands (【P129a】【P131a】): it is the byte the bomber gate at `$40BF`
    /// asks about before it will fall through to the bomber reset at `$40C9`, and the byte
    /// [`crate::update_bomb_drop`] refuses to drop a bomb once it reaches zero. Its writers are
    /// all named in the frame head: the wave flip at `$4113` arms `(difficulty + 1) * 4`, the
    /// late entry stores the reset's `A` or — on the restart path — the last paddle reading
    /// (【P131a】 measured that store winning every life crossing with `$34`), the reset path
    /// zeroes it, and one `DEC` follows each bomb that falls. Nothing else touches it, so a band
    /// that stores a value at the boundary still leaves the game free to spend it, and the byte
    /// stays inside the per-frame diff on both sides.
    ///
    /// Why a band needs it: with the budget armed, `$40C9` is unreachable — 【P131a】 counted
    /// **zero** boundaries with an empty budget across 33,869 ridden boundaries on four bands,
    /// which is why no ride has ever watched the bomber reset run, watched the game clear its own
    /// `$42DA`, or read a difficulty above 0. This seam is the shortest honest way to ask what
    /// those three look like.
    ///
    /// **No rule reaches the budget through this.** Every pinned shape in the ledger, the
    /// standalone replay included, runs a session that never calls it.
    pub fn park_bomb_drop_budget(&mut self, budget: u8) {
        self.snapshot.bomb_drop_counter = budget;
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
    /// 【P192a】The playfield page, mutable: how a caller arms the observability
    /// windows the 【P192a】 effects view reads ([`Screen::arm_page_change_log`],
    /// [`Screen::arm_sound_arrivals`]) without taking the page away from the session.
    pub fn page_mut(&mut self) -> &mut Screen {
        &mut self.page
    }

    /// 【P167a】Ask the page to record **this frame's** page-change stream
    /// ([`Screen::page_changes`]). Writes no byte, folds no state: the ride stays
    /// byte-identical. Cleared every frame by [`Screen::begin_frame`], so tick once and read.
    pub fn arm_page_change_log(&mut self) {
        self.page.arm_page_change_log();
    }

    /// This frame's page-change stream, oldest first — the domain's own answer to "in what
    /// order did the page get painted", which a boundary snapshot cannot express.
    #[must_use]
    pub fn page_changes(&self) -> &[crate::PageChange] {
        self.page.page_changes()
    }

    /// Ask the page to fold the shell probe's `$5F70` readings
    /// ([`Screen::shell_probe`]) for the frames that follow. Folding writes no page
    /// byte and no state field, so a session stays byte-identical with the machine
    /// whether or not this was called; it only costs a page digest per reading.
    pub fn arm_shell_probe(&mut self) {
        self.page.arm_shell_probe();
    }

    /// Stop folding the shell probe's readings; see [`Screen::disarm_shell_probe`].
    pub fn disarm_shell_probe(&mut self) {
        self.page.disarm_shell_probe();
    }

    /// Zero the shell probe's stream while leaving it armed, so a witness can read one
    /// frame's fold at a time. Unlike [`Screen::page_changes`], the probe stream is not
    /// cleared by [`Screen::begin_frame`] — a ride that asks once per ride wants the
    /// running total, a ride that asks per frame resets here.
    pub fn reset_shell_probe(&mut self) {
        self.page.reset_shell_probe();
    }

    /// This frame's `$5F70` reading positions, as the page saw them
    /// ([`Screen::shell_read_positions`]).
    #[must_use]
    pub fn shell_read_positions(&self) -> crate::ShellReadPositions {
        self.page.shell_read_positions()
    }

    /// Ask the page to fold the `$5460` shrapnel gate's calls ([`Screen::gate_probe`])
    /// for the frames that follow. Folding writes no page byte and no state field, so
    /// the session stays byte-identical with the machine either way; it costs one page
    /// digest per gate call.
    pub fn arm_gate_probe(&mut self) {
        self.page.arm_gate_probe();
    }

    /// Stop folding the gate's calls; see [`Screen::disarm_gate_probe`]. 【P170a】's cost
    /// lesson: a ride that traces a few frames disarms between them.
    pub fn disarm_gate_probe(&mut self) {
        self.page.disarm_gate_probe();
    }

    /// Zero the gate's stream while leaving it armed, so a witness can read one frame's
    /// fold at a time. Not cleared by [`Screen::begin_frame`] — unlike
    /// [`Game::gate_read_positions`], which is.
    pub fn reset_gate_probe(&mut self) {
        self.page.reset_gate_probe();
    }

    /// This frame's `$5460` gate positions, as the page saw them
    /// ([`Screen::gate_read_positions`]).
    #[must_use]
    pub fn gate_read_positions(&self) -> crate::GateReadPositions {
        self.page.gate_read_positions()
    }

    /// Ask the page to fold the `$4C8E` para gates' readings
    /// ([`Screen::para_gate_probe`]) for the frames that follow. Folding writes no page
    /// byte and no state field, so the session stays byte-identical with the machine
    /// either way; it costs one page digest per reading, four per para pass. 【P172a】
    pub fn arm_para_gate_probe(&mut self) {
        self.page.arm_para_gate_probe();
    }

    /// Stop folding the para gates' readings; see [`Screen::disarm_para_gate_probe`].
    pub fn disarm_para_gate_probe(&mut self) {
        self.page.disarm_para_gate_probe();
    }

    /// Zero the para gate's stream while leaving it armed, so a witness can read one
    /// frame's fold at a time. Not cleared by [`Screen::begin_frame`] — unlike
    /// [`Game::para_read_positions`], which is.
    pub fn reset_para_gate_probe(&mut self) {
        self.page.reset_para_gate_probe();
    }

    /// This frame's `$4C8E` para reading positions, as the page saw them
    /// ([`Screen::para_read_positions`]).
    #[must_use]
    pub fn para_read_positions(&self) -> crate::ParaReadPositions {
        self.page.para_read_positions()
    }

    /// Ask the page to record the bomb drawer's merge passes
    /// ([`Screen::bomb_draw_log`]) for the frames that follow. Recording writes
    /// no page byte and no state field, so a session stays byte-identical with
    /// the machine whether or not this was called.
    pub fn arm_bomb_draw_log(&mut self) {
        self.page.arm_bomb_draw_log();
    }

    /// Stop recording the drawer's passes; see [`Screen::disarm_bomb_draw_log`]. 【P173a】
    pub fn disarm_bomb_draw_log(&mut self) {
        self.page.disarm_bomb_draw_log();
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

    /// This frame's bomb merge arrivals, as places in the page's own write stream
    /// ([`Screen::bomb_arrival_positions`]). 【P173a】
    #[must_use]
    pub fn bomb_arrival_positions(&self) -> crate::BombArrivalPositions {
        self.page.bomb_arrival_positions()
    }

    /// Start recording **this frame's** speaker bursts ([`Game::sound_arrivals`]).
    ///
    /// ★Arm it together with [`Game::arm_page_change_log`]: a burst's position counts this
    /// frame's page changes, so without that window every burst sits at zero. 【P174a】
    pub fn arm_sound_arrivals(&mut self) {
        self.page.arm_sound_arrivals();
    }

    /// Stop recording the bursts; see [`Screen::disarm_sound_arrivals`].
    pub fn disarm_sound_arrivals(&mut self) {
        self.page.disarm_sound_arrivals();
    }

    /// This frame's speaker bursts and where each landed in the frame's page-write stream
    /// ([`crate::screen::SoundArrivals`]) — cleared by [`Screen::begin_frame`] inside every
    /// tick, so one arm plus one [`Game::tick`] describes one frame. 【P174a】
    #[must_use]
    pub fn sound_arrivals(&self) -> crate::screen::SoundArrivals {
        self.page.sound_arrivals()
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

    /// 【P90a】the save game carries the printout as a **claim**, and the
    /// adoption honours it: the page comes back from the pair alone — no page
    /// bytes crossed the boundary. The pair deliberately disagrees with the
    /// snapshot's own `score` field: the printout is not derived from the live
    /// pair, it is what was last printed.
    #[test]
    fn an_adopted_session_rebuilds_the_page_from_the_claimed_pair() {
        let claimed = Bcd16::new(0x00, 0x05);
        let snapshot = DomainSnapshot {
            score: Bcd16::new(0x12, 0x34),
            high_score: Bcd16::new(0x34, 0x12),
            restart_pending: true,
            printout: Some(Printout {
                score: claimed,
                high_score: Bcd16::new(0x34, 0x12),
            }),
            ..DomainSnapshot::default()
        };
        let game = Game::new(snapshot, Screen::default());
        let mut expected = TextPage::new();
        expected.print_title(claimed, Bcd16::new(0x34, 0x12));
        assert_eq!(
            game.text(),
            Some(&expected),
            "the claim, not the live score, authors the page an adoption shows"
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

#[cfg(test)]
mod tick_warm_init_tests {
    use super::*;

    /// A snapshot whose **very next frame** ends the life: `$42DE == 1` is the
    /// value whose `DEC` reaches zero, the edge the machine leaves the frame on
    /// (`$41E8-$4204`). `paddle_prev` is the resting paddle reading so the
    /// input step does not move the turret out from under the test.
    fn dying_snapshot(score: Bcd16, high: Bcd16) -> DomainSnapshot {
        DomainSnapshot {
            score,
            high_score: high,
            exploding_gun_counter: 1,
            current_gun_angle: 0x20,
            desired_gun_angle: 0x20,
            paddle_prev: [0x34, 0x34],
            ..DomainSnapshot::default()
        }
    }

    /// The whole point of P86a: nobody told the session it was game over.
    #[test]
    fn the_frame_that_dies_prints_the_score_it_died_with() {
        let mut game = Game::new(
            dying_snapshot(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12)),
            Screen::default(),
        );
        assert!(game.text().is_none(), "a live session has no printout");
        game.tick(0, [false, false]);
        assert!(
            game.snapshot().restart_pending,
            "this setup was supposed to end the life"
        );
        let mut expected = TextPage::new();
        expected.print_title(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12));
        assert_eq!(
            game.text(),
            Some(&expected),
            "the death frame ran the warm-init boundary itself, from the live score"
        );
    }

    /// The other half of the edge: a frame that does not die must not print,
    /// or the page would flicker on a page the machine leaves untouched.
    #[test]
    fn a_frame_that_does_not_die_prints_nothing() {
        let mut snapshot = dying_snapshot(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12));
        snapshot.exploding_gun_counter = 0x20; // 0x20 DEC's to 0x1F: the frame stands
        let mut game = Game::new(snapshot, Screen::default());
        game.tick(0, [false, false]);
        assert!(
            !game.snapshot().restart_pending,
            "this setup was supposed to keep the life"
        );
        assert!(
            game.text().is_none(),
            "a frame that did not die printed a page the machine never printed"
        );
    }

    /// The reprint is **edge-triggered**, not a one-shot latch: `init_game`
    /// clears `restart_pending` with everything else it clears, so the next
    /// life's death prints again — from its own score, after its own copy.
    #[test]
    fn a_second_death_prints_again_from_the_new_live_score() {
        let mut game = Game::new(
            dying_snapshot(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12)),
            Screen::default(),
        );
        game.tick(0, [false, false]);
        let mut after_the_first_death = TextPage::new();
        after_the_first_death.print_title(Bcd16::new(0x00, 0x05), Bcd16::new(0x34, 0x12));

        // The steer key: the only writer of the latch, and it prints nothing.
        assert_eq!(
            game.restart_frame(
                RestartInput {
                    keyboard: 0xd9, // the `Y` strobe
                    paddle_counts: [0, 0],
                },
                LateEntryInput { x: 0xff, a: 0x34 },
                GunInput::default(),
            ),
            RestartOutcome::Restarted
        );
        assert!(!game.snapshot().restart_pending, "init_game owns the latch");
        assert_eq!(
            game.text(),
            Some(&after_the_first_death),
            "the key loop and the restart frame print nothing: the old printout stands"
        );

        // Life two, dying with a score that now beats the high score.
        game.snapshot.score = Bcd16::new(0x12, 0x34);
        game.snapshot.exploding_gun_counter = 1;
        game.tick(0, [false, false]);
        let mut expected = TextPage::new();
        expected.print_title(Bcd16::new(0x12, 0x34), Bcd16::new(0x12, 0x34));
        assert_eq!(
            game.text(),
            Some(&expected),
            "1234 ties and beats 1234: the copy precedes the second print too"
        );
    }
}

#[cfg(test)]
mod park_sound_pair_tests {
    use super::*;

    /// A session that has not parked anything: the latch sits at the machine's
    /// power-on idle marker, and the frame body's player has both gates open (no
    /// live bomb, no live bomber), which is the branch that re-arms from idle.
    fn a_quiet_session() -> Game {
        Game::new(DomainSnapshot::default(), Screen::default())
    }

    /// Parking moves **one** field. Everything else about the session — every
    /// other snapshot field and every page byte — has to survive the call
    /// untouched, or "the same frame, one byte different" is not what the band
    /// would be measuring.
    #[test]
    fn parking_moves_the_latch_and_nothing_else() {
        let mut control = a_quiet_session();
        let mut parked = a_quiet_session();
        let before_snapshot = control.snapshot().clone();
        let before_digest = control.page().page_digest();
        parked.park_sound_pair([5, 3]);
        let after = parked.snapshot();
        assert_eq!(
            after.sound_pair,
            [5, 3],
            "the latch did not take the parked pair"
        );
        assert_eq!(before_snapshot.sound_pair, [0xff, 0x00], "the idle pair");
        let mut expected = before_snapshot;
        expected.sound_pair = [5, 3];
        assert_eq!(
            after, &expected,
            "parking moved a field beyond the sound latch"
        );
        assert_eq!(
            parked.page().page_digest(),
            before_digest,
            "parking drew or erased a page byte"
        );
        control.tick(0, [false, false]);
        parked.tick(0, [false, false]);
    }

    /// The seam reaches the **player**, not just the field: two sessions that
    /// differ only in what they parked must spend the next frame's `$C030` budget
    /// differently — the effect number in the latch is what `$6CA6` looks up. If
    /// this ever reports the same budget, the band's pokes are being ignored by
    /// the model and every "the perturbed pair agrees" claim upstream is hollow.
    #[test]
    fn a_parked_pair_changes_the_next_frames_player() {
        let mut control = a_quiet_session();
        let mut parked = a_quiet_session();
        parked.park_sound_pair([5, 3]);
        control.tick(0, [false, false]);
        parked.tick(0, [false, false]);
        assert_ne!(
            control.snapshot().sound_pair,
            parked.snapshot().sound_pair,
            "one frame of the player left a parked live effect and the idle marker \
             at the same pair: {} — the latch is not being read",
            control.snapshot().sound_pair.len(),
        );
        let control_reads = control
            .frame_sound()
            .expect("a frame body ran")
            .spkr_reads();
        let parked_reads = parked.frame_sound().expect("a frame body ran").spkr_reads();
        assert_ne!(
            control_reads, parked_reads,
            "the frame budget ignored the parked effect: both sides read {control_reads}"
        );
        println!(
            "parked [05,03] spent {parked_reads} speaker reads on its first frame, \
             the idle pair spent {control_reads}"
        );
    }
}
