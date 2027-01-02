//! 【P370a】★开局那一按的时刻★——盲136 剩下的第六维。
//!
//! 【P362】–【P365】在 JS 宿主侧为"分数什么时候涨"记了四本账（节拍／相位／窗口长度／面额），
//! 那四本账的自变量全在★开局之后★。本批问的是★开局之前★那一维：**在标题圈里多等一会儿再按
//! 开始键，会不会写进任何一本账**——旧账本从没量过这一维，而审核口径（issue #1 最新那条）
//! 要的是"机器侧在位证人"，所以本批★一行 JS 都没动★，四枚证人全挂在这套 Rust 工装上
//! （`cargo test --lib` 真跑的那一侧）。
//!
//! ★现采（`SemanticMachine::new()` ＋ `boot_to_title(None)`，未 poke 任何种子）★：
//!
//! | 面 | 读数 |
//! |---|---|
//! | 标题空转 7／120／240／300 帧 | PC 名册只有 [`crate::KEYLOOP`]；主 RAM 49,152 字节 ★0★ 枚变化；文字页 960 格／HIRES 页 8,192 字节／RGBA 画面缓冲 ★三层全 0★ 格差；总线周期照付 ★7 × 帧数★（300 帧＝★2,100★） |
//! | 标题处的三枚词 | `$42E2:$42E3`＝★0★、`$42E4:$42E5`＝★0x0000★、分数词＝★0★、`$42ED`＝★0x00★ |
//! | 按下那一帧 | PC＝[`crate::MAIN`]；RAM ★329★ 字节变化；文字页 ★0★ 格差／HIRES ★228★ 字节差／RGBA ★44,584★ 字节差＝★14,863★ 枚像素；周期 ★221,598★；`$42E2` 0→★1★；RNG 词 0x0000→★0x291B★；分数词仍 ★0★，只有 `$42ED` 0x00→★0x50★（探针把它打成十进制 80，别当成 0x80） |
//! | 按住 1／2／3／300 帧 vs 只按一帧 | 300 帧里 ★0★ 帧可分（逐字节）、末帧画面 ★0★ 字节差；两趟都 ★0★ 次回到 [`crate::WARM_INIT`]、★0★ 次回到 [`crate::KEYLOOP`]；300 帧处 `$42E2:$42E3`＝★300★、RNG＝★0x7AC0★、latch 字节＝★0x59★＝`'Y'` |
//! | 延迟 0／1／2／7／40／90／240 帧 ⇒ 之后 600 帧 | 逐帧逐字节与延迟 0 那趟对账：RAM ★0★、HIRES ★0★、前 60 帧 RGBA ★0★；`$42E2:$42E3` 在按下那一帧＝★1★、第 600 帧＝★601★＝★与延迟无关★ |
//!
//! ★四条律，逐枚证人★：①★标题是一枚逐字节的不动点★——只有总线周期在走，开局钟（`$42E2`）连
//! 一步都没迈；②★按下那一帧只开钟与画场地★——`$42E2` 迈出第一步、HIRES 换了一屏，而分数词
//! 一字未动（那三枚字节里唯一变的是 `$42ED`＝开局把降落伞投放阈值上膛，`ram_map` 里它的名字是
//! `PARA_DROP_THRESHOLD`）；③★按住＝一次★——300 帧窗口里按住与只按一帧逐字节同轨，既不重跑
//! init 也不回到按键圈；④★开局由那一按开启，不由时钟开启★——标题里多等的 0…240 帧
//! ★不写任何一本账★，同一条 601 帧轨迹在七枚延迟下一字不差。
//!
//! ★`$42E2:$42E3` 为什么能当帧号★：`ram_map` 的释义是"每帧 +1，归零才让 `$42E3` 进一位"，
//! 所以这对词在 600 帧窗口内是★每 256 帧进一次位的帧里程表★（第 600 帧读到 601 ＝ 低字节绕过
//! 两次、进位字节到 2），不是巧合；标题处它恒为 ★0★ 正是"`init_game` 还没跑过"的读数。
//!
//! ★没证什么（照登）★：
//! ①★宿主侧一字未动★——本批 JS 工装改动 ★0★ 枚，`host_engine_test.mjs` 与 `web/` 三件全在
//! 闸门红线名册里；于是"标题时刻"这一维在★宿主泵★上仍是照登的盲区，本批只把板侧的那一半补齐。
//! ②★只跑未 poke 的默认种子★——`0x291B`／`0x7AC0` 是★回归钉★不是律；承重的是"两趟逐字节
//! 相同"这一类断言，它们与种子无关（换种子只换轨迹，不换"延迟不写账"这件事）。
//! ③★600 帧＝生命段★——【P366】那条轰炸波的首杀在 ★4,644★ 帧，本窗口 ★0★ 次击杀，
//! 所以本批★不涉及分数账本的任何一面★，"分数词没动"只当一枚对照读数用。
//! ④★latch 门面的形状★——本 crate 的 `key_latch_byte` 只在★新的★ `key_down` 时才重新举 strobe，
//! 所以③里"按住＝一次"是★门面＋板★合起来的读数，不能升格成"游戏对长按一律不敏感"的一般律。
//! ⑤★量程★——`peek`／`ram()` 只到 `$BFFF`，`$C000+` 那 16,384 个地址经 `peek` 返回常量 0；
//! 延迟实验覆盖 ★0…240★ 帧的标题停留，更长没有测（板侧没看到任何 attract 动画，这是
//! ★现采范围内★的结论）。⑥★WASM 产物★未跑（本环境无浏览器／node-wasm 运行时）。
//! ⑦ 本批★没有★新增 Domain 行为覆盖，也★没有★改生产语义码：`sabotage-domain` 七枚文件、
//! WASM 门面、`web/` 三件全部逐字节 ≡ HEAD（＝闸门红线名册）。

use crate::domain_ground_band_tests::page_of;
use crate::domain_title_screen_tests::displayed_of;
use crate::ram_map::{HELI_MODE_COUNTER, PARA_DROP_THRESHOLD, RNG_WORD_LO, SCORE_LO};
use crate::{SemanticMachine, KEYLOOP, MAIN, WARM_INIT};
use std::collections::BTreeSet;

/// 停在按键圈时一整趟按键圈付的总线周期数（现采：300 帧＝2,100）。
const KEYLOOP_PASS_CYCLES: u64 = 7;
/// 按下开始键那一帧付的总线周期数（现采）。
const PRESS_FRAME_CYCLES: u64 = 221_598;
/// 开局把降落伞投放阈值上膛成的值（现采 `0x50`＝十进制 80；标题处是 `0x00`）。
const PARA_ARMED: u8 = 0x50;
/// 未 poke 种子时按下开始键那一帧的 RNG 词（现采＝回归钉）。
const DEFAULT_SEED_AT_START: u16 = 0x291b;
/// 同一趟骑到第 300 帧时的 RNG 词（现采＝回归钉）。
const DEFAULT_SEED_AT_300: u16 = 0x7ac0;
/// 一帧画面缓冲的字节数（280×192 RGBA，现采）。
const PICTURE_BYTES: usize = 215_040;
/// 主 RAM 的量程（`$0000`–`$BFFF`）。
const RAM_BYTES: usize = 0xc000;
/// "按住 vs 只按一帧"那面用的窗口长度（帧）。
const HOLD_WINDOW: u32 = 300;

/// 一帧画面的三层：文字页 960 格、HIRES 页 8,192 字节、RGBA 画面缓冲。
struct Frame {
    text: Vec<u8>,
    hires: Vec<u8>,
    pixels: Vec<u8>,
}

impl Frame {
    fn grab(m: &mut SemanticMachine) -> Frame {
        Frame {
            text: displayed_of(m).to_vec(),
            hires: page_of(m),
            pixels: m.render().to_vec(),
        }
    }

    /// 与另一帧的差：（文字格数，HIRES 字节数，RGBA 字节数，差异像素数）。
    fn diff_with(&self, now: &Frame) -> (usize, usize, usize, usize) {
        assert_eq!(now.pixels.len(), PICTURE_BYTES, "画面缓冲的尺寸变了");
        let cells = self
            .text
            .iter()
            .zip(&now.text)
            .filter(|(was, now)| was != now)
            .count();
        let hires = self
            .hires
            .iter()
            .zip(&now.hires)
            .filter(|(was, now)| was != now)
            .count();
        let bytes = self
            .pixels
            .iter()
            .zip(&now.pixels)
            .filter(|(was, now)| was != now)
            .count();
        let mut pixels = 0usize;
        for p in 0..now.pixels.len() / 4 {
            if now.pixels[p * 4..p * 4 + 4] != self.pixels[p * 4..p * 4 + 4] {
                pixels += 1;
            }
        }
        (cells, hires, bytes, pixels)
    }
}

/// 小端词对 `$lo:$lo+1` 的读数。
fn word(m: &SemanticMachine, lo: u16) -> u16 {
    (u16::from(m.peek(lo + 1)) << 8) | u16::from(m.peek(lo))
}

/// 两段字节里不同的枚数。
fn differing(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count()
}

/// 静置的摇杆与按钮（照【P369】那套骑乘工装），免得 paddle 自己写账。
fn quiet_paddles(m: &mut SemanticMachine) {
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, false);
    m.button_down(1, false);
}

/// 停在标题圈上、一帧都不多喂的机器。
fn boot_to_the_title() -> SemanticMachine {
    let mut m = SemanticMachine::new();
    assert_eq!(m.boot_to_title(None), KEYLOOP, "开局没停在按键圈");
    m
}

/// 【P370a·证人①】★标题是一枚逐字节的不动点★：空转多少帧都不写账，只有总线周期在走。
///
/// 后四枚词断言被上面那枚"主 RAM 一字未动"蕴含，留着的理由是它们★点名★了是哪本账没动——
/// 一旦量程断言被人改掉，这四枚还能各自报错（照【P368】的口径显式登记，不藏）。
#[test]
fn p370a_the_title_holds_still_until_the_start_key_arrives() {
    for delay in [7u32, 120, 240, 300] {
        let mut m = boot_to_the_title();
        let base = Frame::grab(&mut m);
        let ram0 = m.ram().to_vec();
        let cycles0 = m.bus.accesses;
        assert_eq!(ram0.len(), RAM_BYTES, "主 RAM 的量程变了");
        let mut pcs = BTreeSet::new();
        let mut warm = 0usize;
        for _ in 0..delay {
            let pc = m.run_frame(400_000);
            pcs.insert(pc);
            warm += usize::from(pc == WARM_INIT);
        }
        assert_eq!(
            pcs,
            [KEYLOOP].into_iter().collect(),
            "标题空转 {delay} 帧跑出了按键圈：{pcs:?}"
        );
        assert_eq!(warm, 0, "标题空转 {delay} 帧里重跑了一遍 init");
        let now = Frame::grab(&mut m);
        assert_eq!(
            base.diff_with(&now),
            (0, 0, 0, 0),
            "标题空转 {delay} 帧之后画面仍在写（文字格／HIRES／RGBA／像素）"
        );
        assert_eq!(
            differing(m.ram(), &ram0),
            0,
            "标题空转 {delay} 帧之后主 RAM 有人写字"
        );
        assert_eq!(word(&m, HELI_MODE_COUNTER), 0, "标题里开局钟已经迈步");
        assert_eq!(word(&m, RNG_WORD_LO), 0, "标题里 RNG 词已经被写过");
        assert_eq!(word(&m, SCORE_LO), 0, "标题里分数词不是 0");
        assert_eq!(m.peek(PARA_DROP_THRESHOLD), 0, "标题里降落伞阈值已上膛");
        assert_eq!(
            m.bus.accesses - cycles0,
            u64::from(delay) * KEYLOOP_PASS_CYCLES,
            "标题空转 {delay} 帧的总账周期不等于 {delay} × {KEYLOOP_PASS_CYCLES}"
        );
    }
}

/// 【P370a·证人②】★按下那一帧只开钟与画场地★：HIRES 换了一屏、开局钟迈出第一步，
/// 而分数词一字未动。
#[test]
fn p370a_the_frame_you_press_start_only_moves_the_clock_not_the_ledger() {
    let mut m = boot_to_the_title();
    let base = Frame::grab(&mut m);
    let ram0 = m.ram().to_vec();
    let cycles0 = m.bus.accesses;
    assert_eq!(word(&m, SCORE_LO), 0, "按下之前分数就不是 0");
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, MAIN, "按下开始键那一帧没落在帧体入口：{pc:#06x}");
    assert_eq!(word(&m, HELI_MODE_COUNTER), 1, "开局钟没有迈出第一步");
    assert_eq!(
        word(&m, RNG_WORD_LO),
        DEFAULT_SEED_AT_START,
        "未 poke 种子的默认词变了（回归钉）"
    );
    assert_eq!(word(&m, SCORE_LO), 0, "按下那一帧分数已经在动");
    assert_eq!(
        m.peek(PARA_DROP_THRESHOLD),
        PARA_ARMED,
        "开局没把降落伞阈值上膛到 {PARA_ARMED:#04x}"
    );
    assert_eq!(
        m.bus.accesses - cycles0,
        PRESS_FRAME_CYCLES,
        "按下那一帧付的周期数变了"
    );
    let (cells, hires, bytes, pixels) = base.diff_with(&Frame::grab(&mut m));
    assert_eq!(cells, 0, "文字层在按下那一帧就动了：{cells} 格");
    assert_eq!(hires, 228, "按下那一帧的 HIRES 差变了");
    assert_eq!(bytes, 44_584, "按下那一帧的 RGBA 字节差变了");
    assert_eq!(pixels, 14_863, "按下那一帧的差异像素数变了");
    assert_eq!(
        differing(m.ram(), &ram0),
        329,
        "按下那一帧改写的 RAM 字节数变了"
    );
}

/// 【P370a·证人③】★按住＝一次★：按住 1／2／3／300 帧与只按一帧在 300 帧窗口里逐字节同轨。
#[test]
fn p370a_a_held_start_key_is_still_one_press() {
    let mut tap: Option<(Vec<Vec<u8>>, Vec<u8>)> = None;
    for hold in [1u32, 2, 3, HOLD_WINDOW] {
        let mut m = boot_to_the_title();
        m.key_down(b'Y');
        let mut ride: Vec<Vec<u8>> = Vec::with_capacity(HOLD_WINDOW as usize);
        let mut warm = 0usize;
        let mut parked = 0usize;
        for f in 0..HOLD_WINDOW {
            if f == hold {
                m.key_up();
            }
            let pc = m.run_frame(400_000);
            warm += usize::from(pc == WARM_INIT);
            parked += usize::from(pc == KEYLOOP);
            ride.push(m.ram().to_vec());
        }
        assert_eq!(warm, 0, "按住 {hold} 帧这一趟重跑了 init：{warm} 帧");
        assert_eq!(parked, 0, "按住 {hold} 帧这一趟回到了按键圈：{parked} 帧");
        assert_eq!(
            word(&m, HELI_MODE_COUNTER),
            HOLD_WINDOW as u16,
            "第 {HOLD_WINDOW} 帧的开局钟不是 {HOLD_WINDOW}"
        );
        assert_eq!(
            word(&m, RNG_WORD_LO),
            DEFAULT_SEED_AT_300,
            "第 {HOLD_WINDOW} 帧的默认种子词变了（回归钉）"
        );
        assert_eq!(
            word(&m, SCORE_LO),
            0,
            "{HOLD_WINDOW} 帧里分数词动了（本窗口应 0 次击杀）"
        );
        assert_eq!(m.key_latch_byte(), b'Y', "latch 字节不再是那个按键");
        let pixels = m.render().to_vec();
        if let Some((base, base_pixels)) = tap.as_ref() {
            let apart = ride
                .iter()
                .zip(base.iter())
                .filter(|(was, now)| differing(was, now) > 0)
                .count();
            assert_eq!(
                apart, 0,
                "按住 {hold} 帧与只按一帧在 {HOLD_WINDOW} 帧里还能分开：{apart} 帧可分"
            );
            assert_eq!(
                differing(&pixels, base_pixels),
                0,
                "按住 {hold} 帧的末帧画面与只按一帧不同"
            );
        }
        if tap.is_none() {
            tap = Some((ride, pixels));
        }
    }
}

/// 【P370a·证人④】★开局由那一按开启，不由时钟开启★：标题里多等的帧不写任何一本账。
#[test]
fn p370a_the_press_not_the_clock_opens_the_game() {
    const WINDOW: u32 = 600;
    const PICTURE_WINDOW: u32 = 60;
    let mut base_ram: Vec<Vec<u8>> = Vec::new();
    let mut base_hires: Vec<Vec<u8>> = Vec::new();
    let mut base_picture: Vec<Vec<u8>> = Vec::new();
    for delay in [0u32, 1, 2, 7, 40, 90, 240] {
        let mut m = boot_to_the_title();
        for _ in 0..delay {
            m.run_frame(400_000);
        }
        assert_eq!(
            word(&m, HELI_MODE_COUNTER),
            0,
            "标题里空转 {delay} 帧已经把开局钟写动了"
        );
        m.key_down(b'Y');
        let start_pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(
            start_pc, MAIN,
            "延迟 {delay} 帧之后那一按没开成局：{start_pc:#06x}"
        );
        assert_eq!(
            word(&m, HELI_MODE_COUNTER),
            1,
            "延迟 {delay} 帧之后开局钟的第一步不是 1"
        );
        quiet_paddles(&mut m);
        let (mut ram_total, mut hires_total, mut picture_total) = (0usize, 0usize, 0usize);
        for f in 0..WINDOW {
            m.run_frame(400_000);
            let ram = m.ram().to_vec();
            let hires = page_of(&m);
            assert_eq!(
                u32::from(word(&m, HELI_MODE_COUNTER)),
                f + 2,
                "延迟 {delay} 帧那一趟第 {f} 帧的帧里程表不在律上"
            );
            if delay == 0 {
                base_ram.push(ram);
                base_hires.push(hires);
                if f < PICTURE_WINDOW {
                    base_picture.push(m.render().to_vec());
                }
            } else {
                ram_total += differing(&ram, &base_ram[f as usize]);
                hires_total += differing(&hires, &base_hires[f as usize]);
                if f < PICTURE_WINDOW {
                    picture_total += differing(m.render(), &base_picture[f as usize]);
                }
            }
        }
        assert_eq!(
            u32::from(word(&m, HELI_MODE_COUNTER)),
            WINDOW + 1,
            "延迟 {delay} 帧那一趟第 {WINDOW} 帧的帧里程表不是 {}",
            WINDOW + 1
        );
        if delay > 0 {
            assert_eq!(ram_total, 0, "延迟 {delay} 帧把 600 帧的 RAM 账平移了");
            assert_eq!(hires_total, 0, "延迟 {delay} 帧把 600 帧的 HIRES 账平移了");
            assert_eq!(
                picture_total, 0,
                "延迟 {delay} 帧把前 {PICTURE_WINDOW} 帧的画面平移了"
            );
        }
    }
}
