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
use sabotage_domain::machine_shape::{LateEntryInput, MachineShape, RestartInput};
use sabotage_domain::{
    promote_high_score, Bcd16, DomainSnapshot, Game, Printout, RestartOutcome, Screen, TextPage,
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

/// 【P269a】★【P268a】那枚修法的**正面证人**：死亡边界那一版页**从状态里预测得出来**。
///
/// 【P268a】修完之后这一枚只在「边界帧 `diff_fields` 没报它」里被**间接**覆盖过；本条把它
/// 单独钉住，四件事每一件都是**机器读数**，不是 listing 静态推理，也不是域的自言自语：
///
/// * ① 一条命挂着 `9999` 的活分数跑满一整条命，机器页读数**逐帧**仍是开机那一版
///   `(0000, 1234)` ⇒ 【P267b】那条「命内不重印」从静态复核升格成逐帧机器读数；
/// * ② 边界帧机器页读数换成一对**两半都换人**的：`9999 > 1234` ⇒ `$4020-$4029` 的择优
///   真动笔（本条把「择优那一笔真的动了 `high`」单独 `assert_ne!` 出来，否则 ② 的 high
///   那一半是空转）；
/// * ③ 域侧这一枚由它**自己的**死亡路径给出，且等于一条**不看页**的预测
///   `Printout { score, high_score: promote_high_score(score, high) }`——取自**边界帧之前**
///   的快照 ⇒ 看不见那 960 格的调用者也预测得出这一页写着什么；
/// * ④ 这一对交回领域自己的 `print_title` 重铺出的 960 格 == 机器页**逐字节**。
///
/// ★三枚牙的落点（读数记在台账 P269a 块里）：抹掉死亡分支的重印声明 ⇒ 咬 ③；把声明挪到
/// 择优**之前** ⇒ 咬 ③ 的 `high_score` 那一半；把声明搬到**每一帧** ⇒ 咬 ①（命内那两条
/// 逐帧读数当场有一条不成立）。
#[test]
fn p269a_the_death_boundary_prints_the_pair_the_state_predicts() {
    let score = Bcd16::new(0x99, 0x99); // 9999 > 1234: the copy MUST fire
    let mut m = boot_quiet_game(1_234);
    seed_bomber_wave(&mut m);
    m.poke(SCORE_LO, score.lo);
    m.poke(SCORE_HI, score.hi);
    let mut game = Game::new(
        m.domain_snapshot(),
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    // 开机那一版：★这一对是**读出来**的（口径 A），不是谁声明的——同一份导出的 `score`
    // 此刻已经是 9999，页上却还写着 0000，两条读数同帧并存。
    let boot_pair = Printout {
        score: Bcd16::ZERO,
        high_score: HIGH_1234,
    };
    assert_eq!(
        m.domain_snapshot().printout,
        Some(boot_pair),
        "开机第一帧的读数就不是 boot 那一版：口径 A 找错页了"
    );

    let mut frames = 0u32;
    loop {
        frames += 1;
        // 预测的输入是**这一帧之前**的快照，所以断言就在停下那一帧的现场做，
        // 不把「边界之前」倒回去重造（那需要一个永远读不到的初值）。
        let before = game.snapshot().clone();
        game.tick(0, [false, false]);
        let pc = m.run_frame(400_000);
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "left the main loop at {pc:#06x}");
            assert_death_boundary_prints_the_predicted_pair(
                &m, &game, &before, boot_pair, score, frames,
            );
            break;
        }
        // ★命内的每一帧：机器页读数与域自己的声明都还钉在开机那一版，而活分数早已挂着
        //   9999——这一对**同时**成立才叫「命内不重印」，只钉页会漏掉「分数其实在动」。
        assert_eq!(
            m.domain_snapshot().printout,
            Some(boot_pair),
            "life-one frame {frames}: 机器页在读数里换人了——一条还在打的命不该重印"
        );
        assert_eq!(
            game.snapshot().printout,
            Some(boot_pair),
            "life-one frame {frames}: 域自己声明的也不是开机那一版"
        );
        assert_eq!(
            m.domain_snapshot().score,
            score,
            "life-one frame {frames}: 活分数没挂着 9999，① 就成了空转"
        );
        assert!(frames < 600, "the bomber wave never ended the life");
    }
}

/// 【P269a】死亡边界那一帧的现场断言（②③④）；① 在骑乘循环里逐帧做。
fn assert_death_boundary_prints_the_predicted_pair(
    m: &SemanticMachine,
    game: &Game,
    before: &DomainSnapshot,
    boot_pair: Printout,
    planted: Bcd16,
    frames: u32,
) {
    let machine = m.domain_snapshot();
    // ② 页换了人，且印的是**活分数**与**择优后的** high
    let printed = machine
        .printout
        .expect("★边界帧机器页读不出来：$402C 那一版没在 RAM 里？");
    assert_eq!(
        printed.score, machine.score,
        "death frame {frames}: 页上印的不是这一局的活分数（页与 `$42EB/$42EC` 分家了）"
    );
    assert_eq!(
        printed.high_score, machine.high_score,
        "death frame {frames}: 页上的 high 不是 RAM 里那个**择优之后**的 high"
    );
    assert_eq!(
        machine.score, planted,
        "death frame {frames}: 这一局死时的活分数不是 9999，本条的激励塌了"
    );
    assert_ne!(
        printed, boot_pair,
        "death frame {frames}: 边界帧的页与开机那一版**一模一样**⇒ ②③④ 全程空转"
    );
    assert_ne!(
        before.high_score, machine.high_score,
        "death frame {frames}: ★9999 > 1234 而 `high` 一动不动：择优那一笔没动笔 \
         ⇒ ② 的 high 那一半是空转"
    );

    // ③ 域侧不需要看见页：死亡路径给出的这一枚 == 一条从**边界帧之前**快照算出的预测
    let predicted = Printout {
        score: before.score,
        high_score: promote_high_score(before.score, before.high_score),
    };
    assert_eq!(
        game.snapshot().printout,
        Some(predicted),
        "death frame {frames}: ★域的死亡路径没给出这条预测（【P268a】修法的正面断言）\
         ：{:?} vs {predicted:?}",
        game.snapshot().printout
    );
    assert_eq!(
        game.snapshot().printout,
        machine.printout,
        "death frame {frames}: 域声明的这一对与机器页现读的那一对不相同"
    );

    // ④ 这一对**只**决定那一页：交回 `print_title` 重铺，960 格逐字节 == 机器页
    let mut expected = TextPage::new();
    expected.print_title(predicted.score, predicted.high_score);
    assert_eq!(
        game.text(),
        Some(&expected),
        "death frame {frames}: 预测出来的那一对重铺不出域自己挂着的那一页"
    );
    assert_eq!(
        game.text().expect("page").displayed().to_vec(),
        displayed_of(m).to_vec(),
        "death frame {frames}: ★边界帧的 960 格与机器页不再逐字节相同"
    );
    // 顺带：这一枚之外，边界帧没有多开任何一处发散（【P268a】之前它就是唯一的那一处）
    assert_eq!(
        diff_fields(game.snapshot(), &machine),
        Vec::<String>::new(),
        "death frame {frames}: 除了这一枚还开出了别的发散"
    );
    println!("P269a death boundary f{frames}: boot pair {boot_pair:?} -> printed {printed:?}");
}
