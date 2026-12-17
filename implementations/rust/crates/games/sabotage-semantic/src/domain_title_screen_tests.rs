//! P82a: the **attract screen**, authored by the domain and checked against the
//! machine byte for byte.
//!
//! [`Game::attract`] used to be an empty world on a dark HIRES page, and both it
//! and `domain_opening_tests` had to confess that the score board — the text page
//! at `$0400-$07FF` — "仍域外". P81a gave the domain the page and its four printing
//! routines; this module closes the loop on the one caller those routines have at
//! this boundary: `$6D8C`, reached by a single `JSR $6D8C` at `$402C` in warm init,
//! whose script the domain now carries as data ([`sabotage_domain::TITLE_OPS`]) and
//! replays through [`TextPage::print_title`].
//!
//! Three witnesses, in order of how much they trust:
//!
//! 1. [`the_domain_authors_the_screen_the_machine_parks_on`] — at the key-loop
//!    boundary the 960 cells the display reads are equal, cell for cell, to what
//!    the domain's own `Game::attract` prints, for four restored high scores
//!    including the two `domain_opening_tests` uses. The two zero-page bytes the
//!    printing leaves behind (`$78`'s column, `$7E`'s leading-zero flag) are part
//!    of the comparison, so the agreement is about the walk, not just the picture.
//! 2. [`the_real_instruction_stream_draws_the_same_screen`] — the same boundary
//!    booted with the fused routine layer **off** (`defuse_routines`), so the
//!    generated instruction stream — the instruction-level translation of the
//!    original program, `LDX`/`LDY` operands and all — executes `$6D8C` while the
//!    PC visits every address the fused arm swallows. The domain is checked against
//!    that run too, which is what keeps this from being a test of a transcription.
//! 3. [`nothing_prints_over_the_title_screen`] — the page is written once. Through
//!    a life, the bomb contact that ends it, the key loop, a restart and 300 more
//!    frames the text-page hash never moves, and it still reads as the title screen
//!    the boot printed. That is why [`Game::text`] can be carried without a per-frame
//!    pass, and also why a session adopted mid-game reports `None`: what the machine
//!    shows there is the boot-time screen, whose score digits are as old as boot.
//!
//! Besides the three witnesses, this module owns [`TextAxis`], the harness piece
//! that grades the 40-column axis at **every** frame boundary of the long board
//! rides (`domain_game_restart_tests`, `domain_device_ride_tests`). Two
//! `#[should_panic]` admission tests at the foot of the file plant the two failures
//! it exists to catch, because a witness nobody has seen fail is a claim about the
//! test framework, not about the game.
//!
//! What this module does **not** prove:
//!
//! - The 64 bytes of `$0400-$07FF` that no row of `$71A3` covers are **not**
//!   authored. The machine carries post-boot RAM garbage there (pinned below, so a
//!   change cannot slip through unnoticed); the display never reads them
//!   (`apple2-machine`'s `render_text`, `crates/machine/apple2-machine/src/video.rs:103`),
//!   and no address the printing routines can form reaches them, so the domain
//!   leaves them dark instead of pretending to know them.
//! - The text page's **author census** is still open. The ride shows no *net*
//!   change; a writer that stored back identical bytes would not show, and the
//!   census of every store into `$0400-$07FF` across a whole tape has not been run
//!   the way P80a did the HIRES gate census.
//! - 【P83a】closed by `domain_text_author_tests` — and it found the writer this
//!   bullet feared. Play really does store nothing, but the game-over frame
//!   warm-reboots through `$400E` and re-runs the two boot printers: 1650
//!   stores, 1096 bytes moved mid-frame, an identical page at the boundary.
//!   The hash witness below stayed silent through a real writer; it stands as
//!   a statement about the page's **bytes**, no longer about its stores.
//! - `$6D8C` is only modelled as far as its own script reaches: what the machine
//!   does with the answer to `DO YOU WANT  STEERABLE SHELLS (Y/N)?` — the key loop's
//!   own reading of `$C000`, and the `$6D8C`-adjacent code the disassembly puts
//!   after the last print — is out of scope here.
//! - Rows at or past 24 still have no meaning ([`TextPage::set_text_ptr`] refuses
//!   them); `$7A/$7B`, the print_string cursor into the caller's own instruction
//!   stream, stay a machine-side detail by model choice (see `text.rs`).

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::diff_fields;
use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    text_line_addr, Bcd16, Game, Printout, Screen, TextPage, DISPLAYED_CELLS, OFF_SCREEN_BYTES,
    TEXT_COLS, TEXT_ROWS, TITLE_CLEAR_GLYPH,
};

/// The one boundary the title screen is printed for: warm init parked in the key
/// loop, with the input hardware settled so nothing else in the frame can move.
fn booted(high_score: u32, defused: bool) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    m.defuse_routines(defused);
    assert_eq!(
        m.boot_to_title(Some(high_score)),
        KEYLOOP,
        "score {high_score} (defused={defused}): boot should park in the key loop"
    );
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, false);
    m.button_down(1, false);
    m
}

/// The 960 cells the display reads, in display order, as the machine holds them.
pub(crate) fn displayed_of(m: &SemanticMachine) -> [u8; DISPLAYED_CELLS] {
    let mut out = [0u8; DISPLAYED_CELLS];
    for row in 0..TEXT_ROWS {
        let base = text_line_addr(row);
        let start = usize::from(row) * usize::from(TEXT_COLS);
        for column in 0..TEXT_COLS {
            out[start + usize::from(column)] = m.peek(base + u16::from(column));
        }
    }
    out
}

/// The 40-column page, checked at **every** boundary of a ride.
///
/// A ride that adopted its session with [`Game::new`] is pageless on purpose, and
/// the reason that is allowed to be true is a machine fact: while a life plays,
/// nothing stores into `$0400-$07FF` (`domain_text_author_tests`, P83a). That is a
/// two-sided claim, so this checks both sides at every frame boundary rather than
/// at one hand-picked one:
///
/// * the session **has** a printout → it equals the machine's 960 displayed cells
///   byte for byte. This is the axis that goes live on the death frame, whose
///   `$400E` reprint the domain has run inside its own `tick` since P86a. 【P120a】
///   counts this shape: `predicted` is how many boundaries closed as a two-sided
///   prediction, and a failure names the first cell that disagrees rather than
///   dumping 960 bytes;
/// * the session has **none** → the machine's page must equal the *previous*
///   boundary's. A page that moves while the domain is blind is the save-game hole
///   `sabotage-domain`'s `lifecycle_tests` measures (the printout is state the
///   snapshot does not carry), opened on the board's side - and it would mean the
///   pageless adoption is not faithful after all.
///
/// The check is a per-boundary delta, not a comparison against the ride's start, so
/// a reprint in the wrong frame is caught at that frame, not at the end.
///
/// 【P120a】the two shapes are counted, because the ledger's claim about the text
/// axis is now "every boundary of the long rides closed as a **prediction**". A
/// claim of that shape needs a reading of the other shape, not a sentence: a ride
/// that quietly lost its page would keep comparing 960 cells against nothing at all,
/// and only `pageless` moves. The domain-side law sits next to it, in
/// `sabotage-domain`'s `lifecycle_tests::the_printout_is_authored_once_and_replaced_once_per_death`.
#[derive(Default)]
pub(crate) struct TextAxis {
    previous: Option<[u8; DISPLAYED_CELLS]>,
    /// Boundaries closed **two-sided**: the session had a printout and its own 960
    /// cells were compared against the board's.
    pub(crate) predicted: u64,
    /// Boundaries closed **one-sided**: the session was pageless, so only the
    /// board's own delta could be checked. Zero on every ride that opens its own
    /// game; non-zero means a page went missing mid-ride.
    pub(crate) pageless: u64,
}

/// The first displayed cell where a predicted page and the board's page disagree,
/// phrased so a failure points at a **cell** (row/column, with both bytes) instead
/// of printing the whole 960-byte image.
fn first_text_break(predicted: &[u8], shown: &[u8]) -> String {
    let cols = usize::from(TEXT_COLS);
    predicted
        .iter()
        .zip(shown.iter())
        .position(|(left, right)| left != right)
        .map_or_else(
            || "no displayed cell differs".to_string(),
            |index| {
                format!(
                    "row {} column {}: the session holds {:02X}, the board shows {:02X}",
                    index / cols,
                    index % cols,
                    predicted[index],
                    shown[index]
                )
            },
        )
}

impl TextAxis {
    /// A fresh axis: the first boundary it sees only records the board's page.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// One frame boundary. `tag` names the ride and the frame.
    pub(crate) fn boundary(&mut self, game: &Game, m: &SemanticMachine, tag: &str) {
        let shown = displayed_of(m);
        match game.text() {
            Some(printed) => {
                let predicted = printed.displayed();
                assert_eq!(
                    predicted,
                    shown,
                    "{tag}: the printout left the machine's 40-column page - {}",
                    first_text_break(&predicted, &shown)
                );
                self.predicted += 1;
            }
            None => {
                if let Some(previous) = self.previous {
                    assert_eq!(
                        shown, previous,
                        "{tag}: the machine moved its text page while the domain was pageless"
                    );
                }
                self.pageless += 1;
            }
        }
        self.previous = Some(shown);
    }
}

/// The 64 bytes no row covers, band by band.
pub(crate) fn off_screen_of(m: &SemanticMachine) -> [u8; OFF_SCREEN_BYTES] {
    let mut out = [0u8; OFF_SCREEN_BYTES];
    for (band, group) in out.chunks_mut(8).enumerate() {
        for (tail, cell) in group.iter_mut().enumerate() {
            *cell = m.peek(0x0478 + band as u16 * 0x80 + tail as u16);
        }
    }
    out
}

/// The page's 64 uncovered bytes, watched across a ride (P106a).
///
/// [`TextPage::off_screen`] states the split: the domain holds these dark, the
/// machine holds post-boot RAM residue there, and the display never reads them.
/// That split can only be *ignored* by a replay if nothing ever moves them —
/// otherwise a page-axis claim covers 960 of the page's 1,024 bytes and the rest
/// is unwatched drift. This axis is that watch: the first boundary anchors the
/// tail, and every later boundary must hand back the same 64 bytes, through the
/// steer frame, live play, the death frame, the parked passes, the restart frame
/// and the next life.
#[derive(Default)]
pub(crate) struct OffScreenAxis {
    anchor: Option<[u8; OFF_SCREEN_BYTES]>,
    /// Boundaries watched after the anchor, i.e. boundaries that had to match.
    pub(crate) checked: u64,
}

impl OffScreenAxis {
    /// A fresh axis: the first boundary it sees only anchors the tail.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// One frame boundary. `tag` names the ride and the frame.
    pub(crate) fn boundary(&mut self, m: &SemanticMachine, tag: &str) {
        let tail = off_screen_of(m);
        if let Some(anchor) = self.anchor {
            let moved: Vec<String> = anchor
                .iter()
                .zip(tail.iter())
                .enumerate()
                .filter(|(_, (before, now))| before != now)
                .map(|(index, (before, now))| format!("{index}:{before:#04X}->{now:#04X}"))
                .collect();
            assert!(
                moved.is_empty(),
                "{tag}: the 64 off-screen bytes moved: {moved:?}"
            );
            self.checked += 1;
        } else {
            self.anchor = Some(tail);
        }
    }
}

/// The screen the domain prints for the score pair the machine carries, with the
/// `Option` resolved once so the pins read as comparisons rather than checks.
fn attract_screen(m: &SemanticMachine) -> TextPage {
    let attract = Game::attract(m.domain_snapshot().high_score);
    attract
        .text()
        .expect("Game::attract authors the text page")
        .clone()
}

/// Where a comparison of two 960-cell screens first disagrees, as `(row, column,
/// domain, machine)` — enough to point at one glyph without dumping the page.
fn cell_diffs(domain: &[u8], machine: &[u8]) -> Vec<(u8, u8, u8, u8)> {
    domain
        .iter()
        .zip(machine.iter())
        .enumerate()
        .filter(|(_, (mine, theirs))| mine != theirs)
        .map(|(index, (mine, theirs))| {
            (
                (index / usize::from(TEXT_COLS)) as u8,
                (index % usize::from(TEXT_COLS)) as u8,
                *mine,
                *theirs,
            )
        })
        .collect()
}

/// Pin 1: at the key loop the screen the machine shows is the screen the domain
/// prints — every displayed cell, plus the two zero-page bytes the walk leaves.
#[test]
fn the_domain_authors_the_screen_the_machine_parks_on() {
    // 0 and 1234 are the pair `domain_opening_tests` rides; 7 and 9999 are there to
    // walk the leading-zero rules into the score field itself: `7` prints one digit,
    // `9999` four, and the digits have no column of their own — they land wherever
    // the label's last character left `$78`.
    let mut counts = Vec::new();
    for score in [0u32, 7, 1_234, 9_999] {
        let m = booted(score, false);
        let screen = attract_screen(&m);
        let machine = displayed_of(&m);
        let diffs = cell_diffs(&screen.displayed(), &machine);
        assert_eq!(
            diffs,
            Vec::new(),
            "score {score}: cells the domain drew differently (row, column, domain, machine): {diffs:?}",
        );

        // Not vacuous. The count is of cells that are *not* `$A0`, which is a
        // weaker measure than "characters printed" for a reason worth naming: the
        // fill byte `$A0` **is** the glyph for a space, so a string's own spaces
        // write the byte that is already there and leave no trace. Only the
        // non-space glyphs of the 24 strings show up, plus the score digits — which
        // is also why reprinting a label over a filled row is idempotent wherever
        // that label has a space.
        let glyphs = machine
            .iter()
            .filter(|&&cell| cell != TITLE_CLEAR_GLYPH)
            .count();
        counts.push((score, glyphs));
        assert!(
            glyphs > 500,
            "score {score}: {glyphs} displayed cells are not the fill byte, so the comparison above is not being satisfied by a blank screen"
        );

        // The walk, not just the picture: `$78` is the column the last print left,
        // `$7E` the leading-zero flag the last `JSR $7131` latched.
        assert_eq!(
            (screen.column(), screen.suppress()),
            (m.peek(0x78), m.peek(0x7e)),
            "score {score}: the domain's cursor should read like the machine's $78/$7E",
        );

        // The 64 off-screen bytes: the domain knows it did not author them, and the
        // machine's copy is exactly what the post-boot image handed over — so the
        // title screen really wrote none of them.
        assert!(screen.off_screen().iter().all(|&byte| byte == 0));
        let cold = SemanticMachine::new();
        assert_eq!(
            off_screen_of(&m).to_vec(),
            off_screen_of(&cold).to_vec(),
            "score {score}: $6D8C should have left the 64 bytes no row covers alone",
        );
        assert!(
            off_screen_of(&m).iter().any(|&byte| byte != 0),
            "the residue is real, so the check above is not comparing two blank runs"
        );

        // And the score board reads the way the label places it — the digits have
        // no coordinate of their own, so this string *is* the placement rule.
        let row = |n: u8| -> String {
            let base = text_line_addr(n);
            (0..TEXT_COLS)
                .map(|c| char::from(m.peek(base + u16::from(c)) & 0x7f))
                .collect()
        };
        let digits = match score {
            0 => "0".to_string(),
            7 => "7".to_string(),
            other => format!("{other:04}"),
        };
        assert!(
            row(3).starts_with(&format!("     SCORE:0         HIGH SCORE:{digits}")),
            "score {score}: the score line reads {:?}",
            row(3)
        );
    }

    // The digits are placed by the label and sized by the value: a high score of 7
    // occupies no more of the row than a high score of 0, and a four-digit one
    // occupies exactly three cells more. Counted off the same page, so a change in
    // how `print_dec16` suppresses leading zeroes has to fail here.
    let seen: Vec<(u32, usize)> = counts.clone();
    let cells = |score: u32| {
        counts
            .iter()
            .find(|(one, _)| *one == score)
            .map(|(_, n)| *n)
    };
    assert_eq!(
        cells(0),
        cells(7),
        "a one-digit and a zero high score print the same number of glyphs: {seen:?}"
    );
    assert_eq!(
        cells(1_234),
        cells(0).map(|n| n + 3),
        "a four-digit high score prints three more glyphs than a single digit: {seen:?}"
    );
}

/// Pin 2: with the fused routine layer off, the generated instruction stream prints
/// the same screen, and it is the screen the domain prints.
///
/// This is the witness that keeps pin 1 from grading a transcription. `defuse_routines`
/// makes every step go through the instruction-level stream, so the `LDX`/`LDY`
/// operands that place each label — the same operands `routine_equiv_tests` compares
/// bus access for bus access — are the ones that produced this page.
#[test]
fn the_real_instruction_stream_draws_the_same_screen() {
    for score in [0u32, 1_234] {
        let streamed = booted(score, true);
        let fused = booted(score, false);
        let screen = attract_screen(&streamed);

        let diffs = cell_diffs(&screen.displayed(), &displayed_of(&streamed));
        assert_eq!(
            diffs,
            Vec::new(),
            "score {score}: the stream-drawn screen left the domain's (row, column, domain, machine): {diffs:?}",
        );
        assert_eq!(
            displayed_of(&streamed).to_vec(),
            displayed_of(&fused).to_vec(),
            "score {score}: the fused layer is a speed-up, not a different screen",
        );
        assert_eq!(
            streamed.peek(0x78),
            fused.peek(0x78),
            "score {score}: and it should leave the same cursor too",
        );
    }
}

/// Pin 3: one author, one pass. The text page is printed at boot and then never
/// touched — through a life, the bomb contact that ends it, the key loop, a restart
/// and 300 further frames.
///
/// 【P83a】"never touched" is true of the page's **bytes**; the death frame is a
/// warm reboot whose printers re-store those same bytes (net zero) — the
/// store-level form of this witness is
/// `domain_text_author_tests::play_writes_nothing_and_only_the_death_reboot_prints`.
#[test]
fn nothing_prints_over_the_title_screen() {
    let mut m = boot_quiet_game(1_234);
    let screen = attract_screen(&m);
    let printed = m.hash(0x0400, 0x0800);
    assert_eq!(
        cell_diffs(&screen.displayed(), &displayed_of(&m)),
        Vec::new(),
        "a game under way should still be showing the screen boot printed"
    );

    seed_bomber_wave(&mut m);
    let mut frames = 0u32;
    let mut boundary = None;
    for frame in 0..600u32 {
        let pc = m.run_frame(400_000);
        frames += 1;
        assert_eq!(
            m.hash(0x0400, 0x0800),
            printed,
            "frame {frame}: something wrote the text page (pc {pc:#06x})"
        );
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "frame {frame}: expected the key loop, not {pc:#06x}"
            );
            boundary = Some(frame);
            break;
        }
    }
    let boundary = boundary.expect("the bomber wave never ended the life");
    assert!(boundary > 0, "the life should not end before it starts");

    // The key loop, the restart, and the next life: still the same 1 KiB.
    for park in 1..=8u32 {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "park {park}");
        assert_eq!(
            m.hash(0x0400, 0x0800),
            printed,
            "park {park} moved the text page"
        );
        frames += 1;
    }
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, 0x40b4, "the key should have entered the restart path");
    assert_eq!(
        m.hash(0x0400, 0x0800),
        printed,
        "the restart frame moved the text page"
    );
    for frame in 0..300u32 {
        m.run_frame(400_000);
        frames += 1;
        assert_eq!(
            m.hash(0x0400, 0x0800),
            printed,
            "life two frame {frame} moved it"
        );
    }

    // So the screen on show in life two is still the boot-time one, warts and all:
    // the current-score digit is the one that read `0` when boot printed the page,
    // whatever the game has scored since.
    let watched = boundary + 1;
    assert_eq!(
        frames, 446,
        "boundaries watched: {watched} frames of life one, 8 parked, the restart, then 300 more",
    );
    assert_eq!(
        cell_diffs(&screen.displayed(), &displayed_of(&m)),
        Vec::new(),
        "after a restart the machine still shows the title screen as boot printed it"
    );
    let high = m.domain_snapshot().high_score;
    assert_eq!(
        high,
        Bcd16::new(0x34, 0x12),
        "and the high score it printed is the one boot restored"
    );
}

/// Admission test for the **printout** arm of [`TextAxis`]: a session whose page
/// disagrees with the board by a score digit has to be caught at the boundary it is
/// checked at - not somewhere down the ride, and not never at all.
#[test]
#[should_panic(expected = "left the machine's 40-column page")]
fn the_axis_reds_when_the_printout_disagrees_with_the_board() {
    let m = booted(1_234, false);
    // The board shows a 1234 high score; the domain prints a 7856 one.
    let game = Game::attract(Bcd16::new(0x56, 0x78));
    TextAxis::new().boundary(&game, &m, "admission: the printout arm");
}

/// Admission test for the **pageless** arm, which is the half that keeps the
/// save-game hole honest: `sabotage-domain`'s `lifecycle_tests` (P87a) measured that
/// the printout is **state** the snapshot does not carry, so a mid-game adoption is
/// only faithful while the board's text page sits still. One store into `$0400`
/// between two boundaries has to be caught at the second one.
///
/// 【P90a】写这条时页面是「读不出」才需要声明；★【P268a】之后导出自己读得出那一对，
/// 所以这条证人钉的是**故意不声明**的那个会话：单边臂没有被取消，只是不再是默认。
#[test]
#[should_panic(expected = "moved its text page while the domain was pageless")]
fn the_axis_reds_when_the_board_prints_while_the_domain_is_pageless() {
    let mut m = booted(1_234, false);
    // ★【P268a】从这批起 `pageless` **是骑手的决定，不再是「读不出」的后果**：导出现在自己
    // 从文字页读出那一对，所以要保住这条单边臂的证人，必须把那一枚**擦掉**再收养——
    // 这正是存档那个形状（手里没有页面知识，于是故意不声称）。
    let mut blind = m.domain_snapshot();
    blind.printout = None;
    let game = sabotage_domain::Game::new(
        blind,
        sabotage_domain::Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    let mut axis = TextAxis::new();
    axis.boundary(&game, &m, "admission: the first boundary only records");
    m.poke(0x0400, b'@' | 0x80);
    axis.boundary(
        &game,
        &m,
        "admission: the board printed while the domain had nothing to compare",
    );
}

/// 【P90a】the other half of the save-game hole P87a measured: a session adopted
/// from a board snapshot used to start **pageless** for want of the pair, and the
/// `None` arm of [`TextAxis`] could only promise that the board's page sat still —
/// never what it *showed*. With [`Printout`] in the contract a rider that knows
/// its boot can state the page: this board parked at `$4044` after a boot that
/// restored 1234 shows the attract printout `(0000, 1234)` — and nothing in a life
/// will reprint it (P83a's store census), so the claim holds from the first frame.
///
/// ★【P268a】那一对现在由导出**读**出来（口径 A，只问那 960 格），不再是骑手从外面
/// 手里捳进去的声明：名字保留（领域那边看着仍是一条声明），但声明的来源换成了机器。
#[test]
fn an_adopted_session_prints_from_the_claim_alone() {
    let m = booted(1_234, false);
    let board_pair = Printout {
        score: Bcd16::ZERO,
        high_score: Bcd16::new(0x34, 0x12),
    };
    let snapshot = m.domain_snapshot();
    // ★【P268a】改口：【P90a】这里钉的是 `None`，理由写着「导出只读 RAM，而 40 列
    // 页面不在它映射的 RAM 状态里」——后半句错了，那 960 个显示格本身就是 RAM。
    // 导出现在**自己**从页上读出 boot 那一版，骑手不再需要声明任何它知道的东西。
    assert_eq!(
        snapshot.printout,
        Some(board_pair),
        "★P268a 口径 A：导出应当从文字页现读出 boot 那一版 (0000, 1234)，不靠谁声明"
    );
    let stated = snapshot.clone();
    let game = Game::new(
        snapshot,
        Screen::from_page(&crate::domain_ground_band_tests::page_of(&m))
            .expect("a page-sized buffer"),
    );
    let printed = game.text().expect("the claim authors a page");
    assert_eq!(
        printed.displayed(),
        displayed_of(&m),
        "the page rebuilt from two bytes left the board's 960 displayed cells"
    );
    // The state axis honours the same convention: an unobserved machine field
    // contradicts no one, a stated one pins the domain's claim.
    let claimed = game.snapshot().clone();
    assert!(diff_fields(&claimed, &stated).is_empty(), "claim vs stated");
    let mut lying = claimed.clone();
    lying.printout = None;
    assert!(
        diff_fields(&lying, &stated)
            .iter()
            .any(|d| d.starts_with("printout:")),
        "a stated printout was not compared"
    );
}

/// 【P90a】the claim is checked against the board, not waved through: one swapped
/// nibble in the pair rebuilds a *different* page and the cell comparison must be
/// the thing that reds.
#[test]
#[should_panic(expected = "the claim was wrong and the board's page still disagrees")]
fn a_wrong_claim_prints_a_page_the_board_does_not_show() {
    let m = booted(1_234, false);
    let mut snapshot = m.domain_snapshot();
    snapshot.printout = Some(Printout {
        score: Bcd16::ZERO,
        high_score: Bcd16::new(0x43, 0x12),
    });
    let game = Game::new(
        snapshot,
        Screen::from_page(&crate::domain_ground_band_tests::page_of(&m))
            .expect("a page-sized buffer"),
    );
    assert_eq!(
        game.text().expect("the claim authors a page").displayed(),
        displayed_of(&m),
        "the claim was wrong and the board's page still disagrees"
    );
}
