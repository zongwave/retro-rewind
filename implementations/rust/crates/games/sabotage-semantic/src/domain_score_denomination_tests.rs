//! 【P367a】★面额账★：把「这一帧分数动了多少」升成一条能读的律，并第一次在★机器★上
//! 为 [`sabotage_domain::ShellTailKind::Bomb`] 那档 19 分请出当帧证人。
//!
//! ★这条账为什么一直没人记★：本 crate 的长命骑乘（送墨表 20..=31 行）早就不看扇面、改看
//! 世界记录指枪口了，可每一本的读数只有「死帧／有活炸弹的帧／送墨笔数」——★从来没人数过
//! 分数★。于是【P353a】～【P365c】一直把「19 分买不到」挂在账上，而【P366】用另一条路
//! （6502 板＋RAM 直读的开环→闭环 bot）把它翻了过来。本批只做一件最便宜的事：把同一批
//! 骑乘的★逐帧分数差★入册，问一句「付过 19 没有」。
//!
//! ★现采（域内，seed 0＝`domain_opening_seeded` 的默认开局词）★：
//!
//! | 行 | 律 | 死帧 | 正涨幅名册 | `Bomb` 档（`差值@帧`，当帧清零枚数） |
//! |---|---|---|---|---|
//! | 0 | 出厂律（盲扇面） | 1,318 | `{+1,+2}` | ★0★ |
//! | 12 | 节奏族 | 1,285 | `{+1,+2}` | ★0★ |
//! | 20 | `lead_nearest_threat`（不看炸弹） | 5,092 | `{+1,+2,+4,+5,+19}` | 1（`19@4839`，一枚） |
//! | 21 | `shoot_bombs_first` | 5,491 | `{+1,+2,+4,+5,+18}` | 1（`18@4856`，一枚） |
//! | 22 | 21 ＋只在已瞄准时开火 | ★10,210★ | `{+1,+2,+4,+5,+6,+7,+19}` | ★5★（`19@4833/4913/5085/5123/10062`，各一枚） |
//!
//! ★两条律是同一枚律的两扇门★：行 22 在机器上跑的就是
//! [`aim_at_the_lowest_bomb_and_fire_only_when_aimed`]，与本表第 22 行同一条轨迹——
//! [`bot_ride_frame`] 每帧先 `assert_eq!` 两个读数器，所以「分数名册逐值相同」这件事本身
//! 就是域与板对同一笔账的一致证人（[`p367a_the_board_holds_the_nineteen_leg_with_a_same_frame_bomb_witness`]）。
//!
//! ★「付了一次 `Bomb` 档」怎么判★：面额是★按帧付★的，所以判据只能是当帧差值，不能是炸弹枚数。
//! 实测形状是 `{18, 19, 23, 24}` 四种：`19` 是干净一档，`18 = 19 − 1`（`fire_shell_step`
//! `$5E7B` 每发弹壳收 1 分，与命中同帧结账），`23 = 19 + 5 − 1`、`24 = 19 + 5`（与飞机档同帧
//! 合并）。于是本模块把判据定成★当帧差值 ≥ 18★，并在每一笔这样的帧上★硬断言当帧至少一枚炸弹
//! 记录清零★，同时钉死「23 条骑乘里从没见过 ≥ 37」——【P366】在板上量过两枚炸弹同帧清零只付
//! ★一档★，本批在域内复核过，最大只到 24。⇒ ★面额谱仍是四档★ `{+5, +2, +19, −1}`：raw 差值
//! 在 23 条骑乘上开出十三种形状 `{1,2,3,4,5,6,7,9,10,18,19,23,24}` 也全部拆得进这四档
//! （[`p367a_every_rising_delta_decomposes_into_the_published_legs`]），raw 名册★比 seed 0
//! 那五行宽★（`+3/+9/+10/+23/+24` 只在别的词上出现），照登。
//!
//! ★清零 ≠ 付账★（本批顺手新量到的一条，见
//! [`p367a_a_cleared_bomb_record_is_not_a_paid_leg`]）：一条命里炸弹记录「消失」的次数远多于
//! 付账笔数——seed 0 那五行「清零却没付钱」分别是 `0 / 0 / 121 / 186 / 201` 次（落地消失不结账）。
//! 所以证人只能★单向★用：付了 19 那一档的帧必带清零，反过来不成立。这也是【P366】的板上证人
//! 必须逐笔配分数差、不能只数炸弹消失的原因。
//!
//! ★这条账没有证什么★：①没证 19 分只能由这条律买到——行 20（★不看★炸弹）也付了一次
//! `19@4839`，所以「指枪口」不是必要条件，只是把 1 笔抬到 5 笔的充分条件之一；②没证任何
//! ★宿主可见面★读得到 19 分——本模块全程读 `snapshot().score`（域自己积的）／
//! `domain_snapshot().score`（从 6502 RAM 解出的），HUD 那一本账仍是【P366】照登的盲区；
//! ③没证种子无关——行 22 九枚词里★四枚是零★（[`p367a_the_nineteen_leg_is_not_a_single_lucky_word`]
//! 把逐枚读数钉死），笔数是种子量，跟【P366】在板上量的 `1..4` 摆动同性质。
//! ④★没证「拆式里那个 19 就是那一档的数」★——`decomposable` 是★存在性★检验（只问「观察值 ⊆
//! 可生成值」），把生成式里的 `19` 写成 `20` 时这十三种形状照样拆得开，牙表 TA3 ★一枚都不红★
//! ＝★等价突变★（照登，不当证人）；咬得住的只有★摘掉 `+19` 整项★（TA3b 红在「拆不出」那句）
//! 与 [`p367a_every_rising_delta_decomposes_into_the_published_legs`] 里那条越过非炸弹档上限
//! `5*3 + 2*3 = 21` 的★承重断言★。⇒ 本枚证的是「`+19` 承重」；「那一档当帧恰好付 19」由
//! `pays_bomb_leg` 的 `>= 18` 判据配上逐笔★当帧清零证人★（另两枚面）钉，不靠这条拆式。
use crate::domain_opening_tests::domain_opening_seeded;
use crate::domain_survival_bot_tests::{
    aim_at_the_lowest_bomb_and_fire_only_when_aimed, bot_ride_frame, start_a_bot_ride, BotHistory,
    BotLaw, BotView, Latch, NoTap,
};
use crate::SemanticMachine;
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::Bcd16;
use std::collections::BTreeMap;

/// 出厂那局的固定开场：high score `0x34 0x12`（与 [`crate::domain_survival_bot_tests`] 的
/// 长命骑乘同一枚），`domain_opening_seeded` 内部已按一次开局键。
const RIDE_HIGH_SCORE: Bcd16 = Bcd16::new(0x34, 0x12);

/// 一笔 `Bomb` 档支出：`(帧, 当帧差值, 当帧清零的炸弹记录枚数)`。
type BombLeg = (u32, i32, usize);

/// 一帧之前还在场上的炸弹记录（`(x16, y, status)`）——域与机器两份快照同一形状。
type BombRecord = (u16, u8, u8);

/// 一条骑乘的面额账。
struct DenomBook {
    /// 死帧（或撞上 `cap`）。
    end_frame: u32,
    /// 逐帧差值直方图（含罚分 `-1`）。
    hist: BTreeMap<i32, u32>,
    /// `Bomb` 档的落点，按帧递增。
    legs: Vec<BombLeg>,
    /// 「当帧有炸弹记录清零、差值却不足 18」的帧数——落地消失不结账。
    unpaid_clears: usize,
}

/// `ShellTailKind::Bomb` 那一档的判据：★当帧差值 ≥ 18★。19 是干净一档，18/23/24 是同帧
/// 合并（扣弹费 −1、飞机档 +5）；★37 及以上一律不算★——【P366】在板上量过两枚炸弹同帧清零
/// 只付★一档★，域内 23 条骑乘复核过最大只到 24（本模块对 `≥ 37` 硬断言）。
fn pays_bomb_leg(delta: i32) -> bool {
    delta >= 18
}

/// 面额谱的可拆性：`d = 5a + 2b + 19c − s`，`a/b/c ∈ 0..=3`、`s ∈ 0..=1`（当帧最多一发扣弹费）。
fn decomposable(delta: i32) -> bool {
    (0..=3).any(|bombs| {
        (0..=3).any(|fliers| {
            (0..=3).any(|bodies| {
                (0..=1).any(|cost| delta == 19 * bombs + 5 * fliers + 2 * bodies - cost)
            })
        })
    })
}

/// 场上炸弹记录（同一形状，两份快照通用：域自己积的 / 从 6502 RAM 解出的）。
fn domain_bombs(snapshot: &sabotage_domain::DomainSnapshot) -> Vec<BombRecord> {
    snapshot
        .bombs
        .iter()
        .filter(|bomb| bomb.status != 0)
        .map(|bomb| {
            (
                (u16::from(bomb.x_hi) << 8) | u16::from(bomb.x_lo),
                bomb.y,
                bomb.status,
            )
        })
        .collect()
}

/// 把一条骑乘的全部正涨幅并入 `seen`，并逐笔要求可拆。
fn note_rising(seen: &mut Vec<i32>, book: &DenomBook, label: &str) {
    for delta in book.hist.keys().copied() {
        if delta > 0 && !seen.contains(&delta) {
            seen.push(delta);
        }
        assert!(
            delta < 0 || decomposable(delta),
            "{label}：涨幅 {delta} 拆不出已发表的四档谱"
        );
    }
}

/// 一条域内命的面额账：逐帧开火、逐帧记差值，并在每一笔 `Bomb` 档上核对当帧清零。
fn domain_denominations(variant: u8, rng_seed: u16, cap: u32) -> DenomBook {
    let mut game = domain_opening_seeded(RIDE_HIGH_SCORE, rng_seed);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut book = DenomBook {
        end_frame: cap,
        hist: BTreeMap::new(),
        legs: Vec::new(),
        unpaid_clears: 0,
    };
    let mut previous = u32::from(game.snapshot().score.value());
    for frame in 0..cap {
        let before = domain_bombs(game.snapshot());
        let snapshot = game.snapshot();
        let view = BotView::from_snapshot(snapshot);
        let key = crate::domain_survival_bot_tests::variant_key(
            variant,
            &view,
            &mut history,
            frame,
            latch.frame,
        );
        if let Some(key) = key {
            latch.issue(key);
            game.press_key(key);
        }
        latch.advance();
        game.tick(0, [false, false]);
        let after = domain_bombs(game.snapshot());
        let cleared = before.iter().filter(|bomb| !after.contains(bomb)).count();
        let now = u32::from(game.snapshot().score.value());
        let delta = now as i32 - previous as i32;
        if delta != 0 {
            *book.hist.entry(delta).or_insert(0) += 1;
        }
        assert!(
            delta < 37,
            "帧 {frame}：当帧付了 {delta} 分——≥ 37 意味着一帧付了两枚 19 档，\
             与【P366】板上量到的「两枚同帧清零只付一档」冲突"
        );
        if pays_bomb_leg(delta) {
            assert!(
                cleared >= 1,
                "帧 {frame}：付了 {delta} 分这一档，当帧却没有一枚炸弹记录清零——证人断了"
            );
            book.legs.push((frame, delta, cleared));
        } else if cleared >= 1 {
            book.unpaid_clears += 1;
        }
        previous = now;
        if game.snapshot().awaits_key {
            book.end_frame = frame;
            return book;
        }
    }
    book
}

/// 场上炸弹记录（★机器解出来的那份★：`domain_snapshot()` 从 6502 RAM 读）。
fn machine_bombs(m: &SemanticMachine) -> Vec<BombRecord> {
    domain_bombs(&m.domain_snapshot())
}

#[test]
#[allow(clippy::type_complexity)]
fn p367a_the_aiming_life_pays_the_nineteen_leg_and_the_blind_one_does_not() {
    // (行, 死帧, 正涨幅名册, Bomb 档落点)——四行现采，逐值不许动。
    let table: [(u8, u32, Vec<i32>, Vec<BombLeg>); 5] = [
        (0, 1_318, vec![1, 2], vec![]),
        (12, 1_285, vec![1, 2], vec![]),
        (20, 5_092, vec![1, 2, 4, 5, 19], vec![(4_839, 19, 1)]),
        (21, 5_491, vec![1, 2, 4, 5, 18], vec![(4_856, 18, 1)]),
        (
            22,
            10_210,
            vec![1, 2, 4, 5, 6, 7, 19],
            vec![
                (4_833, 19, 1),
                (4_913, 19, 1),
                (5_085, 19, 1),
                (5_123, 19, 1),
                (10_062, 19, 1),
            ],
        ),
    ];
    for (variant, death, rising_names, bomb_legs) in table {
        let book = domain_denominations(variant, 0, 20_000);
        assert_eq!(
            book.end_frame, death,
            "第 {variant} 行：这条命死了在 {}，不是钉住的 {death}",
            book.end_frame
        );
        let rising: Vec<i32> = book
            .hist
            .keys()
            .filter(|delta| **delta > 0)
            .copied()
            .collect();
        assert_eq!(
            rising, rising_names,
            "第 {variant} 行：正涨幅名册动了 —— 现采 {rising:?}"
        );
        assert_eq!(
            book.legs, bomb_legs,
            "第 {variant} 行：`Bomb` 档的落点动了 —— 现采 {:?}",
            book.legs
        );
    }
}

#[test]
fn p367a_every_rising_delta_decomposes_into_the_published_legs() {
    // ★23 条骑乘★（seed 0 的五行 ＋ 行 21 九枚词 ＋ 行 22 九枚词）的全部正涨幅，
    // 逐笔都要能被 `{+5,+2,+19} 减去当帧扣弹费` 拆干净。
    const SEEDS: [u16; 9] = [
        0x0000, 0x0015, 0x1234, 0x0f0f, 0xa5a5, 0x5a5a, 0x291b, 0x8ace, 0xffff,
    ];
    let mut seen: Vec<i32> = Vec::new();
    let mut rides = 0usize;
    for variant in [0u8, 12, 20, 21, 22] {
        let book = domain_denominations(variant, 0, 20_000);
        rides += 1;
        note_rising(&mut seen, &book, &format!("第 {variant} 行 seed 0x0000"));
    }
    for variant in [21u8, 22] {
        for seed in SEEDS {
            let book = domain_denominations(variant, seed, 20_000);
            rides += 1;
            note_rising(
                &mut seen,
                &book,
                &format!("第 {variant} 行 seed {seed:#06x}"),
            );
        }
    }
    assert_eq!(
        rides, 23,
        "本枚的覆盖面是写死的：5 枚 seed 0 ＋ 18 枚种子骑乘"
    );
    seen.sort_unstable();
    assert_eq!(
        seen,
        vec![1, 2, 3, 4, 5, 6, 7, 9, 10, 18, 19, 23, 24],
        "raw 差值名册动了：这十三种形状都是同帧合并的产物，谱本身仍是四档"
    );
    // ★承重断言★：不取 `+19` 整项时，同帧合并能开出的最大值是 `5*3 + 2*3 = 21`
    // （当帧至多三架飞机＋三具尸首，扣弹费只会把数改小）。名册里有★两枚★越过这条上限
    // ⇒ `+19` 在这份名册上★承重★，摘掉它 `23/24` 必拆不出；否则上面那条可拆性律
    // 无论把 19 写成什么数都成立，就只是句空话。
    assert!(
        seen.iter().any(|delta| *delta > 21),
        "名册里没有越过非炸弹档上限 21 的涨幅 ⇒ `+19` 没承重，拆性律退化成分支覆盖"
    );
}

#[test]
fn p367a_a_cleared_bomb_record_is_not_a_paid_leg() {
    // ★清零 ≠ 付账★：炸弹记录消失的次数（落地消失不结账）远多于付账笔数，逐行现采。
    const SEED_ZERO_UNPAID: [(u8, u32, usize); 5] = [
        (0, 1_318, 0),
        (12, 1_285, 0),
        (20, 5_092, 121),
        (21, 5_491, 186),
        (22, 10_210, 201),
    ];
    for (variant, death, unpaid) in SEED_ZERO_UNPAID {
        let book = domain_denominations(variant, 0, 20_000);
        assert_eq!(book.end_frame, death, "第 {variant} 行的死帧动了");
        assert_eq!(
            book.unpaid_clears, unpaid,
            "第 {variant} 行「清零却没付钱」的次数动了 —— 现采 {}",
            book.unpaid_clears
        );
        assert!(
            book.legs.len() <= unpaid,
            "第 {variant} 行：付账 {} 笔却只消失 {unpaid} 次，账对不上",
            book.legs.len()
        );
    }
}

#[test]
fn p367a_the_nineteen_leg_is_not_a_single_lucky_word() {
    // 行 21（开火不看闸）与行 22（开火受瞄闸）各自的逐词读数：★笔数是种子量★。
    const SEEDS: [u16; 9] = [
        0x0000, 0x0015, 0x1234, 0x0f0f, 0xa5a5, 0x5a5a, 0x291b, 0x8ace, 0xffff,
    ];
    let row21: Vec<u32> = SEEDS
        .iter()
        .map(|seed| domain_denominations(21, *seed, 20_000).legs.len() as u32)
        .collect();
    assert_eq!(
        row21,
        vec![1, 4, 4, 14, 3, 0, 2, 2, 3],
        "行 21 的逐词笔数动了 —— 现采 {row21:?}"
    );
    assert!(
        row21.iter().filter(|count| **count > 0).count() >= 8,
        "九枚词里至少八枚要买得到 19 分，否则【P366】的「不是幸运种子」在这条律上不成立：{row21:?}"
    );
    let row22: Vec<u32> = SEEDS
        .iter()
        .map(|seed| domain_denominations(22, *seed, 20_000).legs.len() as u32)
        .collect();
    assert_eq!(
        row22,
        vec![5, 6, 4, 1, 0, 0, 0, 2, 0],
        "行 22 的逐词笔数动了 —— 现采 {row22:?}（受闸一族有四枚词是零，这本身是账）"
    );
    assert!(
        row22.iter().filter(|count| **count > 0).count() >= 4,
        "受闸一族九枚词里至少要四枚买得到，否则「瞄着炸弹打才付 19」在这条律上也成了幸运词：{row22:?}"
    );
}

#[test]
fn p367a_the_board_holds_the_nineteen_leg_with_a_same_frame_bomb_witness() {
    // ★本批最硬的一块★：同一把律挂上逐帧对账的板骑乘（`bot_ride_frame` 每帧先要求两个
    // 读数器逐字段相等），分数与炸弹记录一律只读机器那一份。
    const DEATH: u32 = 10_210;
    const LEGS: [u32; 5] = [4_833, 4_913, 5_085, 5_123, 10_062];
    // 每笔当帧★恰好一枚★机器炸弹记录从非零 status 落到 0：`(x16, y, status)`。
    const CLEARED: [BombRecord; 5] = [
        (0x1405, 124, 253),
        (0x1303, 108, 253),
        (0x1306, 110, 253),
        (0x1303, 108, 253),
        (0x0D01, 41, 3),
    ];
    let mut ride = start_a_bot_ride(0);
    ride.4.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed as BotLaw);
    let (m, game, latch, history, state) = &mut ride;
    let mut hist: BTreeMap<i32, u32> = BTreeMap::new();
    let mut legs: Vec<u32> = Vec::new();
    let mut cleared: Vec<BombRecord> = Vec::new();
    let mut previous = u32::from(m.domain_snapshot().score.value());
    let mut death = 0u32;
    for frame in 0..12_000u32 {
        let before = machine_bombs(m);
        if bot_ride_frame(m, game, latch, history, state, frame, &mut NoTap).is_some() {
            death = frame;
            break;
        }
        let now = u32::from(m.domain_snapshot().score.value());
        let delta = now as i32 - previous as i32;
        if delta != 0 {
            *hist.entry(delta).or_insert(0) += 1;
        }
        if pays_bomb_leg(delta) {
            let after = machine_bombs(m);
            let gone: Vec<BombRecord> = before
                .into_iter()
                .filter(|bomb| !after.contains(bomb))
                .collect();
            assert_eq!(
                gone.len(),
                1,
                "帧 {frame}：付了 {delta} 分这一档，当帧却清零了 {} 枚炸弹记录（这五笔要恰好一枚）",
                gone.len()
            );
            legs.push(frame);
            cleared.extend(gone);
        }
        previous = now;
    }
    assert_eq!(death, DEATH, "板骑乘死了在 {death}，不是钉住的 {DEATH}");
    assert_eq!(legs, LEGS, "板上的 `Bomb` 档落点帧动了 —— 现采 {legs:?}");
    assert_eq!(
        cleared, CLEARED,
        "当帧清零的炸弹记录动了 —— 现采 {cleared:?}"
    );
    // ★同一枚分数账，两个读数器★：机器那份的直方图要逐值等于域自己积的那份。
    let domain_book = domain_denominations(22, 0, 20_000);
    assert_eq!(
        hist, domain_book.hist,
        "机器与域对同一局的分差不再逐值相同：机器多出/少掉 {hist:?} vs {:?}",
        domain_book.hist
    );
    assert_eq!(
        legs,
        domain_book
            .legs
            .iter()
            .map(|leg| leg.0)
            .collect::<Vec<u32>>(),
        "板上的落点帧与域上的落点帧不再逐笔相同"
    );
}

/// 行 21（开火不看闸）与行 22（开火受瞄闸）★同一枚种子★上的差账：瞄闸买到的不是
/// "同一本账记得更多"，而是★另一本账★——seed 0 上多恰好 4 笔（1 → 5），可九枚词种子上
/// 差值★有正有负★（`0x0f0f` 反而少 13 笔，死帧也从 16,009 掉到 5,425）。
/// 【P367】那五枚面钉的是"每笔各自的值"（等号账），本枚补"两行之间的笔数差"（不等号账）。
#[test]
fn p368a_the_aim_gate_is_a_different_ledger_not_a_bigger_one() {
    // seed 0：多恰好 4 笔。★这里不放 `assert_ne!`★——枚数差已经蕴含两本账不同，
    // 再加一枚恒真的不等号是装饰（【P367】TA3 那枚等价突变就是这么露馅的）。
    let plain = domain_denominations(21, 0, 20_000);
    let aimed = domain_denominations(22, 0, 20_000);
    assert_eq!(
        plain.legs.len() + 4,
        aimed.legs.len(),
        "seed 0 的差账动了 —— 现采 行 21 {} 笔／行 22 {} 笔",
        plain.legs.len(),
        aimed.legs.len()
    );
    // ★差账名册★＝(种子, 行 22 笔数 − 行 21 笔数)，逐枚现采；正负都照登，
    // 因为"瞄闸一律买得更多"★不成立★：`0x0f0f` 那枚是 −13。
    const DIFFS: [(u16, i32); 9] = [
        (0x0000, 4),
        (0x0015, 2),
        (0x1234, 0),
        (0x0f0f, -13),
        (0xa5a5, -3),
        (0x5a5a, 0),
        (0x291b, -2),
        (0x8ace, 0),
        (0xffff, -3),
    ];
    let mut same_books: Vec<u16> = Vec::new();
    for (seed, diff) in DIFFS {
        let plain = domain_denominations(21, seed, 20_000).legs;
        let aimed = domain_denominations(22, seed, 20_000).legs;
        assert_eq!(
            aimed.len() as i32 - plain.len() as i32,
            diff,
            "seed {seed:#06x} 的差账动了 —— 现采 行 21 {} 笔／行 22 {} 笔",
            plain.len(),
            aimed.len()
        );
        if plain == aimed {
            // ★两行同账的唯一可能＝两边一笔都没付★；只要有一笔试图付款，两行就落在不同帧上。
            assert!(
                plain.is_empty() && aimed.is_empty(),
                "seed {seed:#06x}：两行记出了★逐笔全同★的账（{} 笔）—— 瞄闸没换账，证人塌了",
                plain.len()
            );
            same_books.push(seed);
        }
    }
    // ★同账名册★＝九枚词里只有 `0x5a5a` 那枚两行都没付过 ⇒ 其余八枚都是两本不同的账。
    assert_eq!(
        same_books,
        vec![0x5a5a],
        "同账种子名册动了 —— 现采 {same_books:?}"
    );
}
