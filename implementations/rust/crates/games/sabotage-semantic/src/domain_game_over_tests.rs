//! P84a: the **game-over boundary** (`$400E`) against the domain's
//! [`Game::warm_init`].
//!
//! P83a caught the death frame at the store level but could only see one ride,
//! whose score was `0` — it recorded the reprint reproducing the boot page and
//! (in the HANDOFF) attributed that to warm init clearing the score. This
//! module measures the two cases that distinguish the real contract, straight
//! from the disassembly at `$400E-$4044`: the boundary is a BCD compare-and-copy
//! into the high score (`$400E-$4029`), a `JSR $6D8C` reprint (`$402C`), and the
//! key loop (`$4044`) — nothing clears the score, no slot, and no page byte.
//!
//! * **Losing run** (score `0500`, high `1234`): the score bytes survive the
//!   death frame unchanged, the high bytes are untouched, and the reprinted
//!   page is `print_title(0500, 1234)` — *not* the boot page. This is the case
//!   that falsifies the "clears the score" inference.
//! * **Winning run** (score `9999`): the copy lands in `$42E6/$42E7` **before**
//!   the print, so the high-score digits on the reprinted page read `9999` —
//!   and the domain's [`promote_high_score`] agrees with the machine's CMP
//!   chain on exactly that.
//! * **HIRES residue** (defused): from the first step that lands on `$400E` to
//!   the key loop, the HIRES page hash does not move — the last frame's debris
//!   stands through the key loop, which is why [`Game::warm_init`] must not
//!   touch its [`Screen`].
//!
//! What this does **not** prove: that the ride's death is the only path to
//! `$400E` (the gun-timer tail is the one the domain models; warm init also
//! runs at boot); what the key loop does with keys other than `$CE`/`$D9`
//! (owned by `domain_game_restart_tests`); and the soft-switch reads at
//! `$402F-$4041` — out of domain by design.

use crate::domain_export;
use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::domain_title_screen_tests::displayed_of;
use crate::{SemanticMachine, KEYLOOP, MAIN, WARM_INIT};
use sabotage_domain::{
    Bcd16, Game, LateEntryInput, Printout, RestartInput, RestartOutcome, Screen, TextPage,
};

const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const HIGH_LO: u16 = 0x42e6;
const HIGH_HI: u16 = 0x42e7;

/// The high score every ride boots with (`boot_quiet_game` seeds 1234).
const HIGH_1234: Bcd16 = Bcd16::new(0x34, 0x12);

/// Boot, seed the bomber wave, plant a score, ride to the key loop. The score
/// is planted before the ride because nothing in these frames writes it — which
/// is itself part of what the witnesses then read.
fn ride_to_death(seed: u32, score: Bcd16) -> (SemanticMachine, u32) {
    let mut m = boot_quiet_game(seed);
    seed_bomber_wave(&mut m);
    m.poke(SCORE_LO, score.lo);
    m.poke(SCORE_HI, score.hi);
    let mut frames = 0u32;
    loop {
        frames += 1;
        let pc = m.run_frame(400_000);
        if pc == KEYLOOP {
            assert!(frames > 1, "the life should not end before it starts");
            return (m, frames);
        }
        assert_eq!(pc, MAIN, "seed {seed} frame {frames}");
        assert!(frames < 600, "the bomber wave never ended the life");
    }
}

#[test]
fn a_losing_death_prints_the_live_score_and_keeps_the_high() {
    let score = Bcd16::new(0x00, 0x05); // 0500 < 1234
    let (m, _frames) = ride_to_death(1_234, score);
    assert_eq!(
        (m.peek(SCORE_LO), m.peek(SCORE_HI)),
        (score.lo, score.hi),
        "the score bytes survive the death frame — warm init does not clear them"
    );
    assert_eq!(
        (m.peek(HIGH_LO), m.peek(HIGH_HI)),
        (HIGH_1234.lo, HIGH_1234.hi),
        "0500 loses to 1234: the CMP chain copies nothing"
    );
    let mut game = Game::new(domain_export::snapshot(&m.bus), Screen::default());
    game.warm_init();
    let mut expected = TextPage::new();
    expected.print_title(score, HIGH_1234);
    assert_eq!(
        game.text(),
        Some(&expected),
        "the domain reprint prints the live pair"
    );
    assert_eq!(
        game.text().expect("page").displayed().to_vec(),
        displayed_of(&m).to_vec(),
        "cell by cell against the machine: the reprint is a printout of the run, not the boot page"
    );
}

/// 【P90a】the save game of a **scoring** death: 0500 is the score the boot page
/// cannot show, so equality here is the distinction P89a's 0-score ride could not
/// draw — reprint-fresh versus page-stale, decided at the *adoption* boundary,
/// before any tick and with no page bytes in the snapshot. The claim is the death
/// pair `(0500, 1234)`; the pair the boot would claim `(0000, 1234)` prints a
/// different page (this very file pins that above).
#[test]
fn a_adopted_finished_board_prints_from_the_death_claim() {
    let score = Bcd16::new(0x00, 0x05); // 0500 < 1234: the copy must not fire
    let (m, _frames) = ride_to_death(1_234, score);
    let mut snapshot = m.domain_snapshot();
    snapshot.printout = Some(Printout {
        score,
        high_score: HIGH_1234,
    });
    let game = Game::new(
        snapshot,
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    let printed = game.text().expect("the claim authors a page");
    assert_eq!(
        printed.displayed().to_vec(),
        displayed_of(&m).to_vec(),
        "the death claim did not rebuild the page the finished board shows"
    );
    let boot_claim = Printout {
        score: Bcd16::ZERO,
        high_score: HIGH_1234,
    };
    let mut boot_page = TextPage::new();
    boot_page.print_title(boot_claim.score, boot_claim.high_score);
    assert_ne!(
        boot_page.displayed(),
        printed.displayed(),
        "a 0500 page identical to the boot page would not pin which pair was claimed"
    );
}

#[test]
fn a_winning_death_is_copied_into_the_high_before_the_reprint() {
    let score = Bcd16::new(0x99, 0x99); // 9999 > 1234
    let (m, _frames) = ride_to_death(1_234, score);
    assert_eq!(
        (m.peek(HIGH_LO), m.peek(HIGH_HI)),
        (0x99, 0x99),
        "warm init copied the score into the high score"
    );
    // Hand the domain the high the session entered death WITH, so the domain
    // has to do the copy itself: if promote_high_score disagreed with the
    // machine's CMP chain, or if print_title ran before the copy, this misses.
    let mut snap = domain_export::snapshot(&m.bus);
    snap.high_score = HIGH_1234;
    let mut game = Game::new(snap, Screen::default());
    game.warm_init();
    assert_eq!(
        game.snapshot().high_score,
        score,
        "the domain's BCD promote agrees with the machine's CMP chain"
    );
    let mut expected = TextPage::new();
    expected.print_title(score, score);
    assert_eq!(
        game.text(),
        Some(&expected),
        "the printed high-score digits are the promoted ones"
    );
    assert_eq!(
        game.text().expect("page").displayed().to_vec(),
        displayed_of(&m).to_vec(),
        "cell by cell against the machine"
    );
}

#[test]
fn warm_init_writes_no_byte_of_the_hires_page() {
    let mut m = boot_quiet_game(1_234);
    seed_bomber_wave(&mut m);
    m.defuse_routines(true);
    let mut steps = 0u64;
    while m.cpu.pc != WARM_INIT {
        m.step();
        steps += 1;
        assert!(steps < 40_000_000, "the death frame never reaches $400E");
    }
    let page = m.hash(0x2000, 0x4000);
    let mut tail = 0u64;
    while m.cpu.pc != KEYLOOP {
        m.step();
        tail += 1;
        assert!(tail < 200_000, "warm init never reaches the key loop");
    }
    assert_eq!(
        m.hash(0x2000, 0x4000),
        page,
        "from $400E to the key loop the HIRES page did not move: the last frame's residue stands"
    );
}

/// Frames the key loop is spun before the steer key arrives — the same count
/// `domain_game_restart_tests` parks at.
const PARKED_FRAMES: u32 = 8;
/// How deep the second life is ridden after the restart frame.
const LIFE_TWO_FRAMES: u32 = 200;
const RNG_LO: u16 = 0x42E4;
const RNG_HI: u16 = 0x42E5;
/// `$40DD` / `$40b4` / the strobe byte for `$D9`, as measured across the eight
/// boundaries of `domain_game_restart_tests`; that module owns the witness, this
/// one only reuses the recipe.
const LATE_ENTRY: u16 = 0x40DD;
const RESTART_ENTRY: u16 = 0x40b4;
const STEER_KEY: u8 = 0xd9;

/// P85a: one ride that crosses **every** lifecycle boundary in machine order,
/// with the text page in the per-frame差分 for the first time.
///
/// P77t rode life one and broke at the death frame; `domain_game_restart_tests`
/// rode life one, the park, the restart and life two, but it drives a session
/// that never had to explain its text page. P83a proved at the store level that
/// nothing writes `$0400-$07FF` while a game plays, and P84a proved what the
/// death frame's reprint prints — both from a stopped board. This witness is the
/// grown transition: the same `Game` value rides through
///
/// `tick × n → key loop × 8 → restart_frame → tick × n`,
///
/// and at **every** frame boundary both pages must be byte-equal to the board's
/// and every field must agree, with exactly one exception on exactly one frame
/// (the death frame's `awaits_key`, which the machine cannot show because
/// it is a domain latch). Three things that were inference before are pinned
/// here:
///
/// * the printout is **the finished run's own score** — the ride carries a live
///   `0500`, so the reprint must not and does not equal the boot page (which
///   printed `0000`), and the domain authors it without being told;
/// * the death frame's HIRES residue **stands through the key loop** and is the
///   second life's opening page — byte-equal across the park and the restart
///   frame is the whole claim, no separate residue model;
/// * the printout **hangs over the second life**: `init_game` does not reprint,
///   so the score board of a live game shows the score the last run died with;
/// * 【P268a】the pair the export reads off the board at adoption is the pair the
///   boot printed (`0000`/`1234` here, though the ride has since poked a live
///   `0500` into the score), and the domain authors that page from the claim alone.
///
/// 【P86a】the ride calls **no** [`Game::warm_init`]: the reprint is asserted to
/// be there on the death frame's own `tick`, because on the board `$400E` runs
/// *inside* that frame, and asserted **not to have moved** on every frame before
/// it — since 【P268a】those frames are not pageless at all: the export reads the
/// board's advertised pair out of RAM and the session mounts that page at adoption.
/// What this
/// still does **not** prove: the order of the reprint against the death frame's
/// **page** writes (two different axes; the byte-equality only speaks at frame
/// boundaries); what the key loop does with any key other than `$CE`/`$D9`
/// (`domain_game_restart_tests`); and any second death — the second life is
/// ridden 200 frames, not to a boundary (the edge-triggered reprint across a
/// restart is owned by `sabotage-domain`'s `tick_warm_init_tests`).
#[test]
fn a_rebooted_ride_prints_its_own_score_and_carries_both_pages_into_the_second_life() {
    let score = Bcd16::new(0x00, 0x05); // 0500 < 1234: the copy must not fire
    let mut m = boot_quiet_game(1_234);
    m.poke(
        RNG_LO,
        1_234_u32.wrapping_mul(0x21).wrapping_add(0x13) as u8,
    );
    m.poke(
        RNG_HI,
        1_234_u32.wrapping_mul(0x5f).wrapping_add(0x7b) as u8,
    );
    seed_bomber_wave(&mut m);
    m.poke(SCORE_LO, score.lo);
    m.poke(SCORE_HI, score.hi);
    let mut game = Game::new(
        m.domain_snapshot(),
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    // 【P268a】口径 A 之后，中途收养**不再从空白页开始**：导出从 RAM 的 `$0400-$07FF`
    // 现读出「这一页此刻写着哪一对」，[`Game::new`] 就照这份声明把页挂上。★比原来那句
    // 「收养时会话没有页」更强：挂出来的 960 格与机器页**逐字节相同**。
    let adopted = game
        .text()
        .expect("the printout the export read off the board authors a page")
        .displayed();
    assert_eq!(
        adopted,
        displayed_of(&m),
        "★中途收养的会话现在**带着**页上那一版：照声明挂出来的页与机器页不再逐字节相同"
    );

    // Life one, up to the frame that raises the restart latch. The page check
    // runs on that frame too: the death frame paints, and what it paints is the
    // picture the key loop will stand in front of.
    let mut death_frame = 0u32;
    loop {
        death_frame += 1;
        game.tick(0, [false, false]);
        let pc = m.run_frame(400_000);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "life one frame {death_frame}: the page left the machine's"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "left the main loop at {pc:#06x}");
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {death_frame}: the death frame opened more than the restart latch"
            );
            break;
        }
        assert!(
            diffs.is_empty(),
            "life one frame {death_frame}: the state disagreed: {diffs:?}"
        );
        assert_eq!(
            game.text().expect("the adopted page stands").displayed(),
            displayed_of(&m),
            "life one frame {death_frame}: a frame that did not die reprinted the page"
        );
        assert!(death_frame < 600, "the bomber wave never ended the life");
    }

    // The printout is here without anyone asking: the machine ran $400E inside
    // the death frame, and so did the domain's tick for that frame.
    let printed = game
        .text()
        .expect("the death frame ran the warm-init boundary itself")
        .displayed();
    assert_eq!(
        printed,
        displayed_of(&m),
        "the reprint after frame {death_frame} left the machine's text page"
    );
    let mut boot = TextPage::new();
    boot.print_title(Bcd16::ZERO, HIGH_1234);
    assert_ne!(
        printed,
        boot.displayed(),
        "a 0500 printout identical to the boot page would not pin which score was printed"
    );

    // The key loop: the machine spins, the printout stands, and so does the
    // death frame's residue.
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "park {park} left the loop");
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "park {park}: the death frame's residue did not stand still"
        );
        assert_eq!(
            game.text().expect("the printout exists").displayed(),
            displayed_of(&m),
            "park {park}: the printout moved with no print routine running"
        );
        assert_eq!(
            game.restart_frame(
                RestartInput {
                    keyboard: 0,
                    paddle_counts: [0, 0],
                },
                LateEntryInput { x: 0, a: 0 },
                quiet_input(),
            ),
            RestartOutcome::StillWaiting,
            "park {park}: the domain ran a frame body the key loop never entered"
        );
    }

    // The steer key, measured on the board and answered in the domain.
    m.key_down(b'Y');
    let steps = m
        .run_until(|pc| pc == LATE_ENTRY, 200_000)
        .expect("the restart path never reached the late-entry header");
    let latch = (steps, m.cpu.x, m.cpu.a);
    let latch_steps = latch.0;
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, RESTART_ENTRY, "the key did not enter the restart path");
    assert_eq!(
        game.restart_frame(
            RestartInput {
                keyboard: STEER_KEY,
                paddle_counts: [0, 0],
            },
            LateEntryInput {
                x: latch.1,
                a: latch.2,
            },
            quiet_input(),
        ),
        RestartOutcome::Restarted,
        "the restart arrived {latch_steps} instructions after the key loop"
    );
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "the restart frame left the machine's page"
    );
    assert_eq!(
        game.text().expect("the printout survives").displayed(),
        displayed_of(&m),
        "the restart frame moved the text page: `init_game` prints, and the model does not"
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "the restart frame opened the state: {diffs:?}"
    );

    // Life two rides on the residue and under the old printout.
    let mut second_life_writes = 0usize;
    for frame in 1..=LIFE_TWO_FRAMES {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
        second_life_writes += before
            .iter()
            .zip(game.page().page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "life two frame {frame}: the machine left the loop"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "life two frame {frame}: the page drifted"
        );
        assert_eq!(
            game.text().expect("the printout survives").displayed(),
            displayed_of(&m),
            "life two frame {frame}: the text page moved during play"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "life two frame {frame}: the state disagreed: {diffs:?}"
        );
    }
    assert!(
        second_life_writes > 0,
        "the second life painted nothing, so the page checks proved nothing"
    );
}
