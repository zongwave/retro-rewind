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
use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::domain_title_screen_tests::displayed_of;
use crate::{SemanticMachine, KEYLOOP, MAIN, WARM_INIT};
use sabotage_domain::{Bcd16, Game, Screen, TextPage};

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
