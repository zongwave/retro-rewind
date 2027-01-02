//! 【P369a】★死亡那一帧的画面★与★停板之后再喂时钟★——把【P345】照登的两枚宿主盲区
//! （盲146／盲147）搬到★门口★来量：宿主那边"分不开"的两件事，在 6502 板这一侧到底是
//! 一件还是两件。
//!
//! ★盲146 的宿主形状（旧账，本批不重跑）★：泵内逐帧比较的读数是 `deathFrameDiff = -1`，
//! 于是"核心根本没有死亡画面那件事"与"死亡画面恰好与上一泵逐字节相同"★共用同一个读数★。
//! 本批不修宿主（宿主仍照登盲），而是把同一问句在板上问一遍：
//! ★死亡那一帧的画面与它前一帧的画面差多少★，逐枚词现采。
//!
//! ★现采（`boot_quiet_game` ＋ `seed_bomber_wave`，同一枚轰炸波＝同一条轨迹，六枚词只换分数）★：
//!
//! | 词（seed／分数） | 死帧 | 文字页差异格 | HIRES 差异字节 | 像素差异 |
//! |---|---|---|---|---|
//! | 1234／0500 | 138 | 3 | 39 | ★124★ |
//! | 1234／9999 | 138 | 8 | 39 | ★124★ |
//! | 7／0500 | 138 | 6 | 39 | ★124★ |
//! | 99／3412 | 138 | 8 | 39 | ★124★ |
//! | 20260／0000 | 138 | ★0★ | 39 | ★124★ |
//! | 0／0500 | 138 | 6 | 39 | ★124★ |
//!
//! ★三件事一次读清★：①★"恰好相同"在文字层是真的★——`20260／0000` 那一枚文字页 ★0★ 格可分，
//! 宿主要是把这一层当画面，就必然把"没有死亡画面"与"画面恰好相同"读成同一个数；
//! ②★整屏那一帧永远是新的一帧★——六枚词像素差全 ★124★（HIRES 那 39 字节），所以"那一帧存不存在"
//! 在板上有答案：★存在★；③★两层不是一层★——停在板上时视频门是
//! `VideoState { text: true, mixed: false, hires: true, page: 1 }`＝★满屏 HIRES★，
//! 于是死亡边界那趟印在文字页的分数对★根本不在这次的像素里★（像素差只由 HIRES 出＝
//! 六枚词同分也同差）。这条与【P84a】"最后一帧的残影一直站到按键圈"是同一件事的两面。
//!
//! ★第二条轨迹（长跑 bot 骑乘，law 22／seed 0）★：死帧 ★10,210★、PC 正落在
//! [`crate::KEYLOOP`]、文字页差 ★2★ 格（`(3,11) 176→177`／`(3,12) 160→184`）、HIRES 差 ★46★ 字节
//! ＝★不是★上面那条轰炸波的 39 ⇒ 差异★形状随轨迹而变★，不是"每帧固定 39 字节"那种仪器常数
//! （[`p369a_a_long_life_ride_dies_on_a_frame_the_previous_frame_cannot_either`]）。
//!
//! ★盲147 的宿主形状（旧账）★：停机泵上多喂一帧时钟，12 枚臂行＋对照★全不敏感★。
//! 本批在门口量到的形状更强＝★那是一枚逐字节的不动点★：停在 [`crate::KEYLOOP`] 之后
//! 再喂 7／420／20,000／★200,000★ 条指令，★主 RAM 那 49,152 字节（`$0000`–`$BFFF`）一枚都不动★，HIRES／文字／
//! 主 RAM 三枚哈希、`$C030` 声流量、视频门全部同值，而总线访问数确实前进了
//! ★25／1,495／71,495／771,495★＝★真跑了，只是什么都不写★；一趟按键圈付 ★7★ 个周期，
//! 相位落在 `$4047`（[`p369a_feeding_clock_after_the_park_writes_no_byte_of_main_ram`]）。
//! ★量程照登★：本 crate 的 `peek`／`ram()` 只到 `$BFFF`，`$C000+` 那 16,384 个地址经 `peek` 返回
//! ★常量 0★（`apple2-machine/src/bus.rs`）⇒ 那一段不是"读到没变"而是★读不出★，"零枚"这句话
//! 的作用域只是主 RAM；证人③体内把这条量程钉死，量程一变本枚必红。
//! ⇒ ★宿主那 12 枚臂行不敏感不是宿主的错★：这里没有东西可变。
//!
//! ★但它不是"停机处读不到键"★——同一把尺子按一下键就动★恰好一枚★字节
//! `IS_STEERABLE`（`$60AD`）`1 → 0`，三枚键值 `0x0D`／`0x03`／`0x13` 同形，且不按键那一趟
//! ★零枚★变化（[`p369a_the_park_moves_exactly_one_byte_when_a_key_arrives`]）＝
//! 上面那个 0 不是仪器盲视。
//!
//! ★这一批没有证什么（四条，不得读成"死亡画面与停机已经查完"）★：
//! ①★没证★六枚词代表种子空间——同一条轰炸波上换分数而已（死帧★全是★ 138），本枚要的是
//! ★文字层可分／像素层不可分这一对★，不是覆盖率；②★没证★停机之后★永远★不动——
//! 只喂到 200,000 条指令，且一旦有键进来那枚 `IS_STEERABLE` 就动（第四枚面就是钉这件事），
//! 再往后的路归【P89a】那一族；③★没证★宿主改得动——本批 `.rs` 只新增测试件，
//! 宿主工装 `host_engine_test.mjs` ★0★ 改动，`deathFrameDiff` 那枚 `-1` 仍是【P345】的形状；
//! ④★没上★第二条长跑轨迹的像素账（那需要再骑一遍 10,210 帧取前一帧的画面，本枚只交 RAM 层）。
use crate::domain_ground_band_tests::page_of;
use crate::domain_survival_bot_tests::{
    aim_at_the_lowest_bomb_and_fire_only_when_aimed, bot_ride_frame, start_a_bot_ride, BotLaw,
    NoTap,
};
use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::domain_title_screen_tests::displayed_of;
use crate::{SemanticMachine, KEYLOOP, MAIN};

const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
/// 那枚"有键进来才动"的门面字节（本 crate 另五件也叫它这个名字）。
const IS_STEERABLE: u16 = 0x60ad;
/// 停在板上时那一趟按键圈付的周期数（现采）。
const KEYLOOP_PASS_CYCLES: u64 = 7;
/// `ram()`／`peek` 的量程＝`$0000`–`$BFFF`（`bus.rs` 只映射这 48 KiB，`$C000+` 读回常量 0）。
const RAM_WINDOW_BYTES: usize = 0xc000;
/// 一帧画面缓冲的字节数（280×192 RGBA），现采。
const FRAMEBUFFER_BYTES: usize = 215_040;

/// 一帧的"画面"三件套：文字页 960 格、HIRES 页 8,192 字节、RGBA 画面缓冲。
struct Ride {
    text: Vec<u8>,
    hires: Vec<u8>,
    pixels: Vec<u8>,
}

fn snapshot_of(m: &mut SemanticMachine) -> Ride {
    Ride {
        text: displayed_of(m).to_vec(),
        hires: page_of(m),
        pixels: m.render().to_vec(),
    }
}

/// 骑到死亡那一帧：返回（机器，死帧，★前一帧★的画面三件套）。
///
/// "前一帧"取的是最后一次 `pc == MAIN` 那一帧的读数——死亡边界（`$400E` 起）在★下一帧★内
/// 跑完并停在 [`crate::KEYLOOP`]，所以循环里最后写进 `before` 的那一帧正是宿主意义上的
/// "上一泵"。
fn ride_to_the_death_frame(seed: u32, score_lo: u8, score_hi: u8) -> (SemanticMachine, u32, Ride) {
    let mut m = boot_quiet_game(seed);
    seed_bomber_wave(&mut m);
    m.poke(SCORE_LO, score_lo);
    m.poke(SCORE_HI, score_hi);
    let mut before = snapshot_of(&mut m);
    let mut frames = 0u32;
    loop {
        frames += 1;
        let pc = m.run_frame(400_000);
        if pc == KEYLOOP {
            assert!(frames > 1, "这局还没开始就死了：{frames}");
            return (m, frames, before);
        }
        assert_eq!(
            pc, MAIN,
            "seed {seed} 第 {frames} 帧落在 {pc:#06x}，不是 {MAIN:#06x}"
        );
        before = snapshot_of(&mut m);
        assert!(frames < 900, "轰炸波一直没把这条命收掉");
    }
}

/// 两帧画面的差：`（文字格数, HIRES 字节数, RGBA 字节数, 差异像素数, 首枚差异像素号）`。
fn compare_frames(before: &Ride, now: &Ride) -> (usize, usize, usize, usize, usize) {
    assert_eq!(now.pixels.len(), FRAMEBUFFER_BYTES, "画面缓冲的尺寸变了");
    let cells = before
        .text
        .iter()
        .zip(&now.text)
        .filter(|(was, now)| was != now)
        .count();
    let hires = before
        .hires
        .iter()
        .zip(&now.hires)
        .filter(|(was, now)| was != now)
        .count();
    let bytes = before
        .pixels
        .iter()
        .zip(&now.pixels)
        .filter(|(was, now)| was != now)
        .count();
    let mut pixels = 0usize;
    let mut first = usize::MAX;
    for p in 0..now.pixels.len() / 4 {
        let q = p * 4;
        if now.pixels[q..q + 4] != before.pixels[q..q + 4] {
            pixels += 1;
            if first == usize::MAX {
                first = p;
            }
        }
    }
    (cells, hires, bytes, pixels, first)
}

/// 【P369a·证人①／盲146】★死亡那一帧是前一帧 claim 不了的一帧★，而★文字层确实会"恰好相同"★。
#[test]
fn p369a_the_death_frame_is_a_frame_the_previous_frame_cannot_claim() {
    // 六枚词同一条轰炸波（同死帧 138），只换分数；最后一枚是"文字层恰好相同"那一枚。
    const WORDS: [(u32, u8, u8); 6] = [
        (1_234, 0x00, 0x05),
        (1_234, 0x99, 0x99),
        (7, 0x00, 0x05),
        (99, 0x12, 0x34),
        (20_260, 0x00, 0x00),
        (0, 0x00, 0x05),
    ];
    // 现采（文字格, HIRES 字节, RGBA 字节, 像素, 首枚差异像素号）。
    const SHAPE: [(usize, usize, usize, usize, usize); 6] = [
        (3, 39, 370, 124, 1_478),
        (8, 39, 370, 124, 1_478),
        (6, 39, 370, 124, 1_478),
        (8, 39, 370, 124, 1_478),
        (0, 39, 370, 124, 1_478),
        (6, 39, 370, 124, 1_478),
    ];
    let mut seen = Vec::new();
    let mut deaths = Vec::new();
    let mut blank_text = Vec::new();
    for (seed, lo, hi) in WORDS {
        let (mut m, death, before) = ride_to_the_death_frame(seed, lo, hi);
        let shape = compare_frames(&before, &snapshot_of(&mut m));
        seen.push(shape);
        deaths.push(death);
        // ★可分的那几格全在文字页第 3 行★（分数那一行）＝这一帧的变化有坐标。
        let now = displayed_of(&m);
        let rows: Vec<usize> = (0..now.len())
            .filter(|i| now[*i] != before.text[*i])
            .map(|i| i / 40)
            .collect();
        assert!(
            rows.iter().all(|row| *row == 3),
            "seed {seed} 死帧 {death}：文字层可分格跑到了别的行 {rows:?}"
        );
        blank_text.push(rows.is_empty());
    }
    assert_eq!(seen, SHAPE, "死亡帧与前一帧的画面差动了 —— 现采 {seen:?}");
    assert_eq!(
        deaths, [138u32; 6],
        "六枚词的死帧不再同一条轨迹 —— 现采 {deaths:?}"
    );
    // ①"恰好相同"必须★真的存在一枚★，否则本枚只是"总能分开"的装饰；
    // ②它只存在于文字层：同一枚词像素仍差 124。
    assert_eq!(
        blank_text.iter().filter(|blank| **blank).count(),
        1,
        "文字层“恰好相同”那一枚变了 —— 现采 {blank_text:?}"
    );
    let blank_word = blank_text
        .iter()
        .position(|blank| *blank)
        .expect("上面已数过");
    assert_eq!(
        seen[blank_word].3, 124,
        "文字层相同那一枚在像素层也相同了 ⇒ 本枚的两个读数面塌成一枚"
    );
    // ③停在板上的那一帧是★满屏 HIRES★＝印在文字页的分数对不在像素里。
    let (m, _, _) = ride_to_the_death_frame(1_234, 0x00, 0x05);
    let parked = m.snapshot();
    assert!(
        parked.video.hires && !parked.video.mixed,
        "板上的视频门不再是满屏 HIRES：{:?}",
        parked.video
    );
    assert_eq!(
        parked.pc, KEYLOOP,
        "死亡之后没停在按键圈：{:04X}",
        parked.pc
    );
}

/// 【P369a·证人②／盲146】★第二条轨迹★：长跑 bot 骑乘死在 ★10,210★ 帧，
/// 那一帧的画面同样是前一帧 claim 不了的——且差异★形状不是★轰炸波那组常数。
#[test]
fn p369a_a_long_life_ride_dies_on_a_frame_the_previous_frame_cannot_either() {
    const DEATH: u32 = 10_210;
    const TEXT_CELLS: [(usize, u8, u8); 2] = [((3 * 40 + 11), 176, 177), ((3 * 40 + 12), 160, 184)];
    let mut ride = start_a_bot_ride(0);
    ride.4.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed as BotLaw);
    let (m, game, latch, history, state) = &mut ride;
    let mut before = snapshot_of(m);
    let mut death = 0u32;
    for frame in 0..12_000u32 {
        before = snapshot_of(m);
        if bot_ride_frame(m, game, latch, history, state, frame, &mut NoTap).is_some() {
            death = frame;
            break;
        }
    }
    assert_eq!(death, DEATH, "长跑骑乘死了在 {death}，不是钉住的 {DEATH}");
    let now_text = displayed_of(m);
    let cells: Vec<(usize, u8, u8)> = (0..now_text.len())
        .filter(|i| now_text[*i] != before.text[*i])
        .map(|i| (i, before.text[i], now_text[i]))
        .collect();
    assert_eq!(
        cells, TEXT_CELLS,
        "长跑那一帧的文字层可分格动了 —— 现采 {cells:?}"
    );
    let hires = before
        .hires
        .iter()
        .zip(page_of(m))
        .filter(|(was, now)| *was != now)
        .count();
    assert_eq!(hires, 46, "长跑那一帧的 HIRES 差动了 —— 现采 {hires}");
    assert_ne!(
        hires, 39,
        "长跑轨迹与轰炸波轨迹差出同一个 HIRES 常数 ⇒ 那不是轨迹，是仪器"
    );
    assert_eq!(m.snapshot().pc, KEYLOOP, "长跑死完没停在按键圈");
}

/// 把机器停在按键圈里（喂过一趟按键圈＝寄存器尾巴已洗成稳态）。
fn park_a_board(seed: u32) -> SemanticMachine {
    let (mut m, death, _) = ride_to_the_death_frame(seed, 0x00, 0x05);
    assert_eq!(death, 138, "seed {seed} 没在 138 帧死掉");
    let pc = m.run_frame(400_000);
    assert_eq!(pc, KEYLOOP, "停板后第一趟按键圈离开了按键圈");
    m
}

fn regs_of(s: &crate::Snapshot) -> (u16, u8, u8, u8, u8, u8) {
    (s.pc, s.a, s.x, s.y, s.sp, s.s)
}

/// 【P369a·证人③／盲147】★停板之后多喂时钟＝主 RAM 逐字节的不动点★（量程只到 `$BFFF`，
/// `$C000+` 经 `peek` 读回常量 0＝★读不出★而不是"读到没变"，体内把这条量程钉死）。
#[test]
fn p369a_feeding_clock_after_the_park_writes_no_byte_of_main_ram() {
    let mut m = park_a_board(1_234);
    let base = m.snapshot();
    let ram = m.ram().to_vec();
    assert_eq!(
        ram.len(),
        RAM_WINDOW_BYTES,
        "RAM 窗口不再是 `$0000`–`$BFFF` 的 {RAM_WINDOW_BYTES} 字节 —— 下面那句“零枚”的作用域要重算"
    );
    // ★仪器口径（照登盲区）★：`peek` 对 `$C000+` 返回一枚★常量 0★，那里不是"读到没变"而是
    // ★读不出★ ⇒ 本枚的"零枚"只管主 RAM。下面把量程钉死：哪天总线改得能读 `$C000+`，
    // 本枚会红，逼着回来重算这句话的覆盖面。
    assert_eq!(
        (0xc000u16..=0xffffu16)
            .map(|a| m.peek(a))
            .collect::<Vec<u8>>(),
        vec![0u8; 1 << 14],
        "`peek` 不再对 `$C000+` 返回常量 0 —— 仪器量程变了，上面那句“零枚”的覆盖面要重算"
    );
    // 现采：喂进去的指令数 → 总线访问数。真跑了，才谈得上"什么都不写"。
    for (fed, cycles) in [
        (7u64, 25u64),
        (420, 1_495),
        (20_000, 71_495),
        (200_000, 771_495),
    ] {
        let _ = m.run_until(|_| false, fed);
        let now = m.snapshot();
        let changed: Vec<u16> = (0..ram.len())
            .filter(|i| m.ram()[*i] != ram[*i])
            .map(|i| i as u16)
            .take(8)
            .collect();
        assert!(
            changed.is_empty(),
            "喂了 {fed} 条指令之后 RAM 动了 {changed:?}（前 8 枚）"
        );
        assert_eq!(
            now.cycles - base.cycles,
            cycles,
            "喂 {fed} 条指令付的周期数变了"
        );
        assert!(
            now.cycles > base.cycles,
            "喂 {fed} 条指令却没走一个周期＝仪器没跑"
        );
        assert_eq!(now.hires, base.hires, "喂 {fed} 条指令后 HIRES 哈希动了");
        assert_eq!(now.text, base.text, "喂 {fed} 条指令后文字哈希动了");
        assert_eq!(now.ram, base.ram, "喂 {fed} 条指令后主 RAM 哈希动了");
        assert_eq!(now.spkr, base.spkr, "喂 {fed} 条指令后 $C030 声流量动了");
        assert_eq!(now.video, base.video, "喂 {fed} 条指令后视频门动了");
        assert_eq!(
            now.pc, 0x4047,
            "喂 {fed} 条指令后停在 {:#06x}，不是 0x4047",
            now.pc
        );
    }
    // 相位账：整趟按键圈之后寄存器才是稳态；喂"半趟"只改寄存器不改 RAM。
    let one = m.snapshot();
    let _ = m.run_frame(400_000);
    let two = m.snapshot();
    let _ = m.run_frame(400_000);
    let three = m.snapshot();
    assert_eq!(
        three.cycles - two.cycles,
        KEYLOOP_PASS_CYCLES,
        "一趟按键圈不再是 {KEYLOOP_PASS_CYCLES} 个周期"
    );
    assert_ne!(
        regs_of(&one),
        regs_of(&two),
        "半趟之后紧接一整趟，寄存器不该已经稳态"
    );
    assert_eq!(
        regs_of(&two),
        regs_of(&three),
        "两趟完整的按键圈之间寄存器应当逐枚相同"
    );
}

/// 【P369a·证人④／盲147 的对照】★上面那个"零枚"不是仪器盲视★：
/// 同一把尺子按下一枚键就动★恰好一枚★字节（`IS_STEERABLE` 由 1 落 0），
/// 不按键那一趟★零枚★。
#[test]
fn p369a_the_park_moves_exactly_one_byte_when_a_key_arrives() {
    for key in [0x0du8, 0x03, 0x13] {
        let mut m = park_a_board(1_234);
        let before = m.ram().to_vec();
        m.key_down(key);
        let pc = m.run_frame(400_000);
        let changed: Vec<(u16, u8, u8)> = (0..before.len())
            .filter(|i| m.ram()[*i] != before[*i])
            .map(|i| (i as u16, before[i], m.ram()[i]))
            .collect();
        assert_eq!(
            changed,
            vec![(IS_STEERABLE, 1u8, 0u8)],
            "键 {key:#X} 之后动的字节不再是 `IS_STEERABLE` 一枚 —— 现采 {changed:?}"
        );
        assert_eq!(pc, KEYLOOP, "键 {key:#X} 之后没能停在按键圈：{pc:#06x}");
        assert_eq!(m.key_latch_byte(), key, "键 {key:#X} 没落进锁存");
    }
    // 同一把尺子的★负对照★：不按任何键，同一趟按键圈零枚变化。
    let mut m = park_a_board(1_234);
    let before = m.ram().to_vec();
    let pc = m.run_frame(400_000);
    let changed: Vec<u16> = (0..before.len())
        .filter(|i| m.ram()[*i] != before[*i])
        .map(|i| i as u16)
        .take(8)
        .collect();
    assert!(
        changed.is_empty(),
        "不按键那一趟动了 {changed:?}（前 8 枚）"
    );
    assert_eq!(pc, KEYLOOP);
}
