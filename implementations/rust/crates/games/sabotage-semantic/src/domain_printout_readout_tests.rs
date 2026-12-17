//! 【P268a】`printout` 上尺：**口径 A 的读数证人**——那一对分数从文字页的 960 个显示格
//! 现读而得，不靠任何骑手声明。
//!
//! 在【P90a】到【P267a】这段日子里，[`DomainSnapshot::printout`] 是 39 枚字段里唯一一枚
//! **机器从不反驳**的：导出交 `None`，于是 `diff_fields` 那条「机器说 `Some` 才钉住领域」
//! 的单边形状永远轮不到它说话。本文件把它换成有读数的字段，四条证人各自问一件事：
//!
//! 1. 页上印的那一对**解得回来**，而且解回来后由领域 `print_title` 重铺的 960 格与机器
//!    逐字节相同（＝读数不是「猜得像」，是**往返还原样**）；
//! 2. 字段的**宽度**本身就是前导零抑制律（`$7155` 抑制、`$7152` 末位必印）的读数；
//! 3. 一条命打起来，页上那一枚**不跟着活分数走**（开火扣的分不重印）——这正是「页 ≡
//!    印出去的那一对」而不是「页 ≡ 当前分数」；
//! 4. 模板不符时读数**闭嘴**（交 `None`），而不是硬解出一对：这一条是它敢进逐帧差分的
//!    前提，因为测试会直接往文字页 `poke`。
//!
//! 死亡重印那一版**也**在读数之内，但它的逐帧两对面在骑乘语料里已经跑着：那条骑到
//! 自己 game over 的 bot（`domain_survival_bot_tests::the_firing_bot_rides_the_second_game_to_its_own_game_over`）
//! 每一帧边界都调 `diff_fields`，机器侧的 `Some` 从这批起真的会说话。
//!
//! [`DomainSnapshot::printout`]: sabotage_domain::DomainSnapshot::printout

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine;
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::domain_title_screen_tests::displayed_of;
use crate::ram_map::{SCORE_HI, SCORE_LO};
use crate::text_readout::{field_start_column, high_score_label, printout_from_cells, score_label};
use sabotage_domain::{
    Bcd16, Game, Printout, Screen, TextPage, DISPLAYED_CELLS, TEXT_COLS, TITLE_CLEAR_GLYPH,
};

/// 一枚不是转炮键的键：机器把它当开火（转炮键是 `'Y'`，别的键都打一发）。
const FIRE_KEY: u8 = b'X';

/// 一格的显示序下标（行 × [`TEXT_COLS`] 列，与 [`displayed_of`] 同一个序）。
fn cell_at(row: u8, column: usize) -> usize {
    usize::from(row) * usize::from(TEXT_COLS) + column
}

/// 领域自己印一页，然后按显示序取出来——负面证人要在这上面动格子。
fn authored_page(current: Bcd16, high: Bcd16) -> [u8; DISPLAYED_CELLS] {
    let mut page = TextPage::new();
    page.print_title(current, high);
    page.displayed()
}

/// 一个 ROM 字形的显示形态。
const fn shown(glyph: u8) -> u8 {
    glyph | 0x80
}

/// ★口径 A 的正身：boot 印出去的页**解得回来**，且解回来的那一 pair 重铺 960 格后与
/// 机器逐字节相同。六枚恢复分把字段宽度从 1 位扫到 4 位。
#[test]
fn p268a_the_boot_page_decodes_and_round_trips_byte_for_byte() {
    for restored in [0u32, 5, 42, 345, 1_234, 9_999] {
        let m = booted_machine(restored);
        let cells = displayed_of(&m);
        let decoded = printout_from_cells(&cells).unwrap_or_else(|| {
            panic!("恢复分 {restored}：boot 的页是本程序自己印的，解不出就是读数层错了")
        });
        let snapshot = m.domain_snapshot();
        assert_eq!(
            decoded,
            Printout {
                score: snapshot.score,
                high_score: snapshot.high_score,
            },
            "恢复分 {restored}：页上解出的一对应当等于 RAM 里那四枚字节（$42EB/$42EC 与 $42E6/$42E7）"
        );
        // 往返：把解出来的一对交给领域，让它自己重铺一页，再逐字节回环。
        let game = Game::new(
            snapshot,
            Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
        );
        let printed = game.text().expect("页上的读数本身就是一条声明");
        assert_eq!(
            printed.displayed(),
            cells,
            "恢复分 {restored}：解回来的一对重铺 960 格后与机器不同 ⇒ 读数丢了东西"
        );
    }
}

/// ★字段**宽度**是律的读数，不是格式：`$7155` 抑制前导零、`$7152` 让末位必印 ⇒
/// 0 印一格、500 印三格。所以**不能按固定四列读**，只能读到 `$A0` 为止。
#[test]
fn p268a_the_field_width_itself_reads_the_leading_zero_law() {
    for restored in [0u32, 5, 42, 345, 1_234, 9_999] {
        let m = booted_machine(restored);
        let cells = displayed_of(&m);
        let high = high_score_label();
        let start = field_start_column(&high);
        let width = (start..usize::from(TEXT_COLS))
            .take_while(|column| cells[cell_at(high.row, *column)] != TITLE_CLEAR_GLYPH)
            .count();
        let printed = Bcd16::from_value(restored as u16).value();
        assert!(width >= 1, "恢复分 {restored}：字段一格都没有");
        assert_eq!(
            width,
            printed.to_string().len(),
            "恢复分 {restored}（印成 {printed}）：字段宽度应当是抑制前导零之后的位数"
        );
        assert_eq!(
            printout_from_cells(&cells)
                .expect("boot 的页解得出")
                .high_score,
            Bcd16::from_value(restored as u16),
            "恢复分 {restored}：按「读到 $A0 为止」解出来的 high 应当就是这个值"
        );
    }
}

/// ★页上那一枚**不是**当前分数。开火一发扣一分（`$6D8C` 的说明页自己写着
/// "FIRING A SHELL COSTS ONE POINT"），而一条命里没有任何东西重印这页（P83a 的落笔普查）
/// ⇒ 活分数动了、页上那一对不动。这条证人不成立的话，「页 ≡ 印出去的那一对」就是句空话。
#[test]
fn p268a_a_playing_life_moves_the_score_but_not_the_page() {
    let mut m = boot_quiet_game(1_234);
    let boot_pair = m
        .domain_snapshot()
        .printout
        .expect("boot 印过一页，导出就该读得到");
    let cells_at_boot = displayed_of(&m);
    // 活分数从 0 起时开火不扣分（150 帧探针：弹壳确实飞了，活分一直 0000），
    // 所以先给这条命一点本钱。★这一笔 poke 正是本条证人要问的东西：页上印的是
    // (0000, 1234)，活分写成 50 之后两边就分了家，此后每开一火它往下走、页不动。
    m.poke(SCORE_LO, 0x50);
    m.poke(SCORE_HI, 0x00);
    let score_at_start = m.domain_snapshot().score;
    let mut score_moved = false;
    for frame in 0..150u32 {
        // 机器的开火是**键**不是按钮（说明页写着 ANY OTHER KEY WILL FIRE A SHELL，
        // 骑乘语料也是用 `next_volley_key` 发键打的）。间隔取 8 帧，避开连射冷却。
        if frame % 8 == 0 {
            m.key_down(FIRE_KEY);
        } else {
            m.key_up();
        }
        m.run_frame(400_000);
        let snapshot = m.domain_snapshot();
        assert_eq!(
            snapshot.printout,
            Some(boot_pair),
            "第 {frame} 帧：页上解出的一对跟着动了 ⇒ 要么有人重印了这页，要么读数是照着活分数编的"
        );
        assert_eq!(
            displayed_of(&m),
            cells_at_boot,
            "第 {frame} 帧：文字页在命里被改过"
        );
        if snapshot.score != score_at_start {
            score_moved = true;
        }
    }
    assert!(
        score_moved,
        "150 帧里活分数一步没动 ⇒ 这条证人没能问出「页 ≠ 活分数」，得换激励"
    );
    let last = m.domain_snapshot();
    assert_ne!(
        last.score, boot_pair.score,
        "收尾活分又回到了印出去的那一对，这条证人就变成了巧合"
    );
}

/// ★模板不符 ⇒ 闭嘴交 `None`。五种形状都是「这一页不是 `$6D8C` 作的」，而不是
/// 「读出一对错的」——读数层敢进逐帧差分，靠的就是这五种情形它不猜。
#[test]
fn p268a_the_template_says_no_rather_than_guessing() {
    let good = authored_page(Bcd16::ZERO, Bcd16::from_value(1_234));
    assert_eq!(
        printout_from_cells(&good),
        Some(Printout {
            score: Bcd16::ZERO,
            high_score: Bcd16::from_value(1_234),
        }),
        "先要正面成立：领域自己印的一页解得回来，负面才有意义"
    );

    let blank = [TITLE_CLEAR_GLYPH; DISPLAYED_CELLS];
    assert_eq!(
        printout_from_cells(&blank),
        None,
        "整页空白没有标签，不该解出一对"
    );

    let mut label_gone = good;
    label_gone[cell_at(score_label().row, usize::from(score_label().column))] = shown(b' ');
    assert_eq!(
        printout_from_cells(&label_gone),
        None,
        "「SCORE:」的第一个字被抹掉 ⇒ 这一页不是 `$6D8C` 印的形状"
    );

    let mut letter_in_field = good;
    letter_in_field[cell_at(score_label().row, field_start_column(&score_label()))] = shown(b'A');
    assert_eq!(
        printout_from_cells(&letter_in_field),
        None,
        "字段里夹一个字母字形 ⇒ 不是数字字段"
    );

    let mut padded_zero = good;
    let start = field_start_column(&score_label());
    for (offset, digit) in b"0012".iter().enumerate() {
        padded_zero[cell_at(score_label().row, start + offset)] = shown(*digit);
    }
    assert_eq!(
        printout_from_cells(&padded_zero),
        None,
        "「0012」这种带前导零的字段 `$6D8C` 印不出来 ⇒ 应当拒绝，而不是解成 12"
    );

    let mut five_digits = good;
    for (offset, digit) in b"12345".iter().enumerate() {
        five_digits[cell_at(
            high_score_label().row,
            field_start_column(&high_score_label()) + offset,
        )] = shown(*digit);
    }
    assert_eq!(
        printout_from_cells(&five_digits),
        None,
        "五位数字超出 `$7131` 的四位 BCD ⇒ 拒绝"
    );
}
