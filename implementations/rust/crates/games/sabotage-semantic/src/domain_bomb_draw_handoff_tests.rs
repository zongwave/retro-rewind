//! 【P371】绘制遍内的弹壳检查到底会不会"交人"——issue #1 §4 验收项⑥的搜索批。
//!
//! 【P160a】把 seed 0／词 `$0000`／摸到墨的那一帧（f5,054）读透了：`$6ADA` 执行 6 次＝扫描跑 6 遍，
//! 6 遍 × 8 槽＝48 次访问，**没有一次**过完四关，活槽全死在 `$6AE7`/`$6AEA` 那道行判据上，
//! 于是 `$6AFF`（记凶手）→ `$6B01`（归零孪生字节）→ `$6B06`（`STA $6B51,X`，绘制遍中途退役炸弹）
//! 整条"交人"支在那一帧一枚都没跑。它自己留的那句"没证什么"就是本模块要还的债：
//! ★其它词下扫描会不会真交人★。
//!
//! 本模块的立场＝★只用合法发射计划★：骑法、扳机律、瞄准律全部沿用【P156a】那一条
//! （[`p156_bombs_first_hand`]＋dense 扳机＋[`steer_zigzag_port`] 的转向），差别只在★换一个 RNG 词★。
//! 不 poke、不写 RAM、不把 `$0077` 掰成想要的行——那样得到的 `$6B06` 只证明我会 poke。
//!
//! 探针 [`p371_probe_the_draw_pass_handoff_sweep`] 拿逐 pc 的闸门计数（`run_until` 的谓词就是免费的
//! 每步 tap）在若干词上扫几千帧，报每词的"最远走到哪一关"直方图；证人只在探针给出真交人的那一枚
//! 词／那一帧之后才写。
//!
//! ★四道闸门与"交人"支的 pc（口径同【P160a】，那里的是私有的，本模块按同一条 ROM 重述一遍）★
//! ＝`$6AE2` 每次访问的头 → `$6AE5 BEQ` 活不活 → `$6AE7`/`$6AEA CPY $77` 行对不对 →
//! `$6AEE`/`$6AF4` 字节列对不对 → `$6AF8`/`$6AFB AND $7C` 像素掩码对不对 →
//! `$6AFF LDA #$00` → `$6B01 STA $431D,X` → `$6B04 LDX $76` → `$6B06 STA $6B51,X`。

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine_seeded;
use crate::domain_paddle_band_tests::{
    p156_bombs_first_hand, p156_dense_trigger, p156_ride_to_boundary, steer_zigzag_port, HandView,
    LATE_ENTRY, STEER_KEY,
};
use crate::domain_tick_frame_tests::diff_fields;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::DomainSnapshot;
use std::cell::Cell;

/// `$6AE2 LDY $42F5,X` —— 一次槽访问的头（扫描按五字节一槽走）。
const SCAN_VISIT_PC: u16 = 0x6AE2;
/// `$6AE7` —— 过了"活不活"那一关才会走到这里（`$6AE5 BEQ` 没跳）。
const SCAN_PASSED_LIVE_PC: u16 = 0x6AE7;
/// `$6AEE` —— 行对上了（`$6AEC BNE` 没跳），正在查字节列。
const SCAN_PASSED_ROW_PC: u16 = 0x6AEE;
/// `$6AF8` —— 字节列也对上了（`$6AF6 BNE` 没跳），正要做像素掩码 AND。
const SCAN_PASSED_COLUMN_PC: u16 = 0x6AF8;
/// `$6AFF LDA #$00` —— ★四关全过：扫描把这个槽记成了凶手★。
const SCAN_KILL_PC: u16 = 0x6AFF;
/// `$6B06 STA $6B51,X` —— 交人支的退役那一笔（验收项⑥要的就是它自然发生）。
const DRAW_PASS_RETIRE_STORE_PC: u16 = 0x6B06;
/// `$6ADA STA $81` —— 绘制遍摸到墨时抬接触闩；每摸一次墨扫描跑一遍。
const DRAW_PASS_LATCH_STORE_PC: u16 = 0x6ADA;

/// 一次扫描访问里，逐 pc 累加的闸门读数。用 `Cell` 是因为 `run_until` 的谓词签名是 `Fn`，
/// 拿不到 `&mut`——内部可变性就是给这一步留的。
#[derive(Default)]
struct GateTally {
    latch: Cell<u64>,
    visits: Cell<u64>,
    passed_live: Cell<u64>,
    passed_row: Cell<u64>,
    passed_column: Cell<u64>,
    /// ★四关全过★的访问枚数（非零＝扫描交人了）
    kill: Cell<u64>,
    retire: Cell<u64>,
}

impl GateTally {
    fn bump(&self, pc: u16) {
        match pc {
            DRAW_PASS_LATCH_STORE_PC => self.latch.set(self.latch.get() + 1),
            SCAN_VISIT_PC => self.visits.set(self.visits.get() + 1),
            SCAN_PASSED_LIVE_PC => self.passed_live.set(self.passed_live.get() + 1),
            SCAN_PASSED_ROW_PC => self.passed_row.set(self.passed_row.get() + 1),
            SCAN_PASSED_COLUMN_PC => self.passed_column.set(self.passed_column.get() + 1),
            SCAN_KILL_PC => self.kill.set(self.kill.get() + 1),
            DRAW_PASS_RETIRE_STORE_PC => self.retire.set(self.retire.get() + 1),
            _ => {}
        }
    }
    fn zero(&self) {
        self.latch.set(0);
        self.visits.set(0);
        self.passed_live.set(0);
        self.passed_row.set(0);
        self.passed_column.set(0);
        self.kill.set(0);
        self.retire.set(0);
    }
}

/// 一枚词扫到结束（或扫到交人那一帧）的报告。
struct SweepReport {
    rng_seed: u16,
    /// 实际骑到的帧数（`KEYLOOP`＝中途死掉，不是骑满）
    frames: u32,
    died: bool,
    /// 交人那一帧的帧号；`None`＝这趟一趟都没交人
    handoff_frame: Option<u32>,
    latch: u64,
    visits: u64,
    passed_live: u64,
    passed_row: u64,
    passed_column: u64,
    kill: u64,
    retire: u64,
    /// The machine as the ride left it. The witnesses need it because "the sweep rode the same
    /// board as the legal launch plan" is a claim about RAM and the page, not about counters —
    /// [`diff_fields`] and [`page_of`] run against it.
    machine: SemanticMachine,
}

/// 用【P156a】那条合法骑法扫一枚词，逐帧数四道闸门的通过枚数。
///
/// `fused`＝★融合层开不开★。开着的读数天生全零（pc 从不访问 `$6ADA`/`$6AE2`/`$6B06`），
/// 所以它只配当【P371a-c】那条负控；关着才看得见 pc 走过每一枚地址。世界两者相同——
/// 那句话在 `SemanticMachine::defused` 的文档里（"Same RAM, same page, same instructions"），
/// 而【P371a-c】把它当成★待证的断言★跑，不当成前提。
/// `stop_at_handoff`＝见到第一次交人就收摊（搜索口径），`false`＝骑到死或骑满（对照口径）。
fn p371_sweep_seed(
    rng_seed: u16,
    max_frames: u32,
    fused: bool,
    stop_at_handoff: bool,
) -> SweepReport {
    let tally = GateTally::default();
    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());
    // ★融合层是一道盲测闸★：`defused` 关着时融合臂把整段例程吞掉，pc **从不访问**
    // `$6ADA`/`$6AE2`/`$6B06`——上一版整趟读数全零就是这个缘故（不是世界没有交人，是 tap 看不见）。
    // 开 `defused` 之后 pc 会走过被吞掉的每一枚地址；按 `SemanticMachine` 自己的口径这层只是
    // 加速件，"Same RAM, same page, same instructions" ⇒ 世界不变，只是慢。与【P160a】同口径。
    // `fused=true` 那一支什么都不拆，专门留给负控。
    assert!(
        !m.defuse_routines(!fused),
        "the sweep expects the fused layer to be on before it is (or is not) taken apart"
    );

    let mut frame = 0u32;
    let totals = GateTally::default();
    let mut handoff_frame = None;
    let mut died = false;
    let mut sight = sabotage_domain::Sighting::new(sabotage_domain::GUN_ANGLE_MIN);
    let mut under_paddle_control = false;

    loop {
        // —— 与【P156a】`p156_ride_to_boundary` 同一条时序：先扳机、再手、再跑一整帧 ——
        let pressed = under_paddle_control;
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        // ★口径＝`p156_ride_to_boundary` 的那本账：`hand_view.frame` 与当前帧号**同值**
        // （开局是 0，跑完第 f 帧之后写成 `f + 1` 再把 `frame` 自加）⇒ 喂给瞄准律的帧号是 `frame`
        // 本身。上一版多写了一枚 +1，整条发射计划平移到另一趟世界上，读数全废。
        let command = p156_bombs_first_hand(&HandView { frame, sight });
        tally.zero();
        m.set_paddle(0, 0.0);
        m.set_paddle(1, command.port);
        m.step();
        // `run_until` 先拿"这一步要跑的 pc"问谓词再走步 ⇒ 谓词就是免费的每步 tap，
        // 帧尾（`MAIN`/`KEYLOOP`）就是它的停机条件——与 `ride_life_frame_fused` 同一条腿。
        let end_pc = match m.run_until(
            |pc| {
                tally.bump(pc);
                pc == MAIN || pc == KEYLOOP
            },
            400_000,
        ) {
            Ok(_) => m.cpu.pc,
            Err(_) => panic!("word {rng_seed} blew its step budget at frame {frame}"),
        };
        totals.latch.set(totals.latch.get() + tally.latch.get());
        totals.visits.set(totals.visits.get() + tally.visits.get());
        totals
            .passed_live
            .set(totals.passed_live.get() + tally.passed_live.get());
        totals
            .passed_row
            .set(totals.passed_row.get() + tally.passed_row.get());
        totals
            .passed_column
            .set(totals.passed_column.get() + tally.passed_column.get());
        totals.kill.set(totals.kill.get() + tally.kill.get());
        totals.retire.set(totals.retire.get() + tally.retire.get());
        if tally.kill.get() > 0 && handoff_frame.is_none() {
            handoff_frame = Some(frame);
            if stop_at_handoff {
                break;
            }
        }
        if end_pc == KEYLOOP {
            died = true;
            break;
        }
        assert_eq!(
            end_pc, MAIN,
            "word {rng_seed} ended frame {frame} at {end_pc:#06x}, neither MAIN nor KEYLOOP"
        );
        frame += 1;
        if frame >= max_frames {
            break;
        }
        let board: DomainSnapshot = m.domain_snapshot();
        under_paddle_control = board.paddle_sel_flag != 0;
        sight = board.boundary_sighting();
    }

    SweepReport {
        rng_seed,
        frames: frame,
        died,
        handoff_frame,
        latch: totals.latch.get(),
        visits: totals.visits.get(),
        passed_live: totals.passed_live.get(),
        passed_row: totals.passed_row.get(),
        passed_column: totals.passed_column.get(),
        kill: totals.kill.get(),
        retire: totals.retire.get(),
        machine: m,
    }
}

fn report_line(r: &SweepReport) -> String {
    format!(
        "词 {seed:>5}｜帧 {frames:>5}{died}｜抬闩 {latch:>4}｜访问 {visits:>6}｜过活关 {live:>4}\
         ｜过行关 {row:>3}｜过列关 {col:>3}｜★交人 {kill:>2}★｜$6B06 {retire:>2}｜交人帧={handoff:?}",
        seed = r.rng_seed,
        frames = r.frames,
        died = if r.died { "†死" } else { "  " },
        latch = r.latch,
        visits = r.visits,
        live = r.passed_live,
        row = r.passed_row,
        col = r.passed_column,
        kill = r.kill,
        retire = r.retire,
        handoff = r.handoff_frame,
    )
}

/// 【P371·探针】在若干 RNG 词上扫"绘制遍的弹壳检查会不会真交人"。
///
/// 判据不是绿，是读数：报每词最远走到哪一关。词表与帧上限走环境变量（`P371_SEEDS`＝逗号分隔，
/// `P371_FRAMES`＝上限），缺省 0..=7／6,000 帧——CI 不跑（`#[ignore]`），本批靠它的输出写证人。
#[test]
#[ignore = "★P371 搜索探针★：逐 pc 计数骑满若干词，单词秒级到十几秒；证人写好后本探针留作复现路子"]
fn p371_probe_the_draw_pass_handoff_sweep() {
    let seeds: Vec<u16> = std::env::var("P371_SEEDS").map_or_else(
        |_| (0u16..8).collect(),
        |raw| {
            raw.split(',')
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().parse::<u16>().expect("P371_SEEDS wants numbers"))
                .collect()
        },
    );
    let max_frames: u32 = std::env::var("P371_FRAMES").map_or(6_000, |raw| {
        raw.trim().parse::<u32>().expect("bad P371_FRAMES")
    });
    // `P371_FUSED=1`＝★不拆融合层★（负控口径，读数天生全零）；
    // `P371_NOSTOP=1`＝见到交人也不收摊，骑到死或骑满（对照整条命的口径）。
    let fused_layer = std::env::var("P371_FUSED").is_ok();
    let stop_at_handoff = std::env::var("P371_NOSTOP").is_err();

    println!(
        "# 合法发射计划下的绘制遍交人扫描（词表 {seeds:?}，帧上限 {max_frames}，融合层={fused_layer}，见交人就收摊={stop_at_handoff}）"
    );
    let mut found = 0usize;
    for seed in &seeds {
        let report = p371_sweep_seed(*seed, max_frames, fused_layer, stop_at_handoff);
        let line = report_line(&report);
        println!("{line}");
        if report.kill > 0 {
            found += 1;
        }
        assert!(
            report.retire <= report.kill,
            "word {seed}: $6B06 ran {} times but the kill branch ran {} — the retire store is \
             downstream of $6AFF and cannot outrun it",
            report.retire,
            report.kill
        );
    }
    println!("# 交人的词枚数={found}／{n}", n = seeds.len());
}

/// 【P371a】词 `$02FB`＝763——1,600 词普查里唯一自然交人的两枚词之一。
const P371A_SEED: u16 = 763;
/// 那枚交人发生的帧号（`run_until` 在帧尾停机 ⇒ 交人在★跑完的第 5,585 帧里★）。
const P371A_HANDOFF_FRAME: u32 = 5_585;
/// [`p156_ride_to_boundary`] 在 `frame == stop_frame` 处★还没跑那一帧★就返回 ⇒
/// 要接住"跑完第 5,585 帧"的那个边界，得要求 `stop_frame = 5_586`。
const P371A_BOUNDARY: u32 = 5_586;

/// 【P371a】★本批的扫腿就是那条合法发射计划★——同一个世界，不是第二条腿。
///
/// 验收项⑥要的"自然"有两个漏洞可以假成：poke 出来的世界、以及一条只在我的工装里成立的腿。
/// 本枚堵第二个：词 763 骑到交人那一帧为止，两条腿各跑一遍——
///
/// * [`p156_ride_to_boundary`]＝【P156a】那条，**融合层开着**，每帧还额外拿 parked domain
///   逐字段对账＋逐字节比页面；
/// * [`p371_sweep_seed`]＝本模块那条，**融合层拆掉**，每帧多一枚只读 pc 的 tap。
///
/// 两条腿的差别只剩"谁在旁边看"。所以在同一个边界上：
/// [`diff_fields`]（域↔机、parked 域↔我的机）都空，8,192 字节页面逐字节相等，`pc` 也同值。
/// 这条一旦成立，本模块所有读数（含交人那一枚）就都是【P156a】那条世界的读数——
/// 而那个世界的合法性是【P154a】/【P156a】已经付过账的。
#[test]
fn p371a_the_swept_leg_is_the_same_legal_launch_plan_at_the_handoff_boundary() {
    let mine = p371_sweep_seed(P371A_SEED, 6_000, false, true);
    assert_eq!(
        mine.handoff_frame,
        Some(P371A_HANDOFF_FRAME),
        "the funnel census says word {P371A_SEED} hands off inside frame {P371A_HANDOFF_FRAME}; \
         the ride left the handoff at {:?} — the world moved, this witness is stale",
        mine.handoff_frame,
    );
    assert_eq!(mine.frames, P371A_HANDOFF_FRAME);
    assert!(!mine.died, "the sweep died before the handoff frame");

    let (ride, parked, _command, _pressed, _input, frame) = p156_ride_to_boundary(
        P371A_SEED,
        P371A_BOUNDARY,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(frame, P371A_BOUNDARY);

    let ride_board = ride.domain_snapshot();
    let my_board = mine.machine.domain_snapshot();
    assert_eq!(
        diff_fields(&ride_board, &my_board),
        Vec::<String>::new(),
        "the swept leg and the P156a launch plan are riding different boards at the handoff frame"
    );
    assert_eq!(
        diff_fields(parked.snapshot(), &my_board),
        Vec::<String>::new(),
        "the swept leg disagrees with the parked domain board the P156a ride keeps"
    );
    assert_eq!(
        page_of(&ride).as_slice(),
        page_of(&mine.machine).as_slice(),
        "the swept leg's page is not the launch plan's page"
    );
    assert_eq!(
        (ride.cpu.pc, mine.machine.cpu.pc),
        (MAIN, MAIN),
        "both legs should be standing at the frame boundary"
    );
}

/// 【P371b】★漏斗普查本身★——四道闸门＋交人支在"合法发射计划 × RNG 词"上的三枚钉。
///
/// 【P160a】只读过词 0 摸墨的那一帧：6 遍扫描／48 次访问／过活关 60 之下行关一枚没过，
/// 于是 `$6AFF`→`$6B01`→`$6B06` 整条交人支那一帧零执行。它欠的那句话＝★别的词会不会交★。
/// 本枚把答案钉成三行（口径：融合层拆掉、帧上限 6,000、见交人即收摊）：
///
/// | 词 | 帧 | 抬闩 | 访问 | 过活关 | 过行关 | 过列关 | 交人 | `$6B06` |
/// |---|---|---|---|---|---|---|---|---|
/// | 0 | 5,282†死 | 9 | 72 | 60 | 0 | 0 | 0 | 0 |
/// | 919 | 5,142 | 11 | 81 | 55 | 2 | 1 | ★1★ | ★1★ |
/// | 763 | 5,585 | 12 | 89 | 72 | 2 | 1 | ★1★ | ★1★ |
///
/// 词 0 那一行同时复述【P160a】：9 次抬闩 × 8 槽（[`sabotage_domain::SHELL_SLOTS`]）＝ 72 次访问，
/// 每一遍扫描都走满八槽，且交人支两枚计数都是 0——那一帧的"没跑"是全命的"没跑"。
/// 另两行是★还债★：`$6B06 STA $6B51,X` 在合法发射计划下自然执行，本批不 poke 一个字节。
#[test]
fn p371b_the_draw_pass_scan_hands_off_a_real_record_under_a_legal_launch_plan() {
    /// `(帧, 死没死, 抬闩, 访问, 过活关, 过行关, 过列关, 交人, $6B06, 交人帧)`
    type Funnel = (u32, bool, u64, u64, u64, u64, u64, u64, u64, Option<u32>);
    let read = |r: &SweepReport| -> Funnel {
        (
            r.frames,
            r.died,
            r.latch,
            r.visits,
            r.passed_live,
            r.passed_row,
            r.passed_column,
            r.kill,
            r.retire,
            r.handoff_frame,
        )
    };

    let dead_end = p371_sweep_seed(0, 6_000, false, true);
    assert_eq!(
        read(&dead_end),
        (5_282, true, 9, 72, 60, 0, 0, 0, 0, None),
        "P160a's word 0 moved: frames={} died={} latch={} visits={} live={} row={} col={} kill={} retire={}",
            dead_end.frames, dead_end.died, dead_end.latch, dead_end.visits, dead_end.passed_live,
            dead_end.passed_row, dead_end.passed_column, dead_end.kill, dead_end.retire,
    );
    assert_eq!(
        dead_end.visits,
        u64::try_from(9 * sabotage_domain::SHELL_SLOTS).expect("SHELL_SLOTS fits"),
        "word 0 should walk all eight slots on every one of its nine scan passes",
    );

    let first_handoff = p371_sweep_seed(919, 6_000, false, true);
    assert_eq!(
        read(&first_handoff),
        (5_142, false, 11, 81, 55, 2, 1, 1, 1, Some(5_142)),
        "word 919 moved: frames={} died={} latch={} visits={} live={} row={} col={} kill={} retire={}",
            first_handoff.frames, first_handoff.died, first_handoff.latch, first_handoff.visits,
            first_handoff.passed_live, first_handoff.passed_row, first_handoff.passed_column,
            first_handoff.kill, first_handoff.retire,
    );

    let second_handoff = p371_sweep_seed(P371A_SEED, 6_000, false, true);
    assert_eq!(
        read(&second_handoff),
        (5_585, false, 12, 89, 72, 2, 1, 1, 1, Some(P371A_HANDOFF_FRAME)),
        "word {P371A_SEED} moved: frames={} died={} latch={} visits={} live={} row={} col={} kill={} retire={}",
            second_handoff.frames, second_handoff.died, second_handoff.latch, second_handoff.visits,
            second_handoff.passed_live, second_handoff.passed_row, second_handoff.passed_column,
            second_handoff.kill, second_handoff.retire,
    );

    // 交人支在 `$6AFF` 下游 ⇒ 退役笔数不可能越过记凶手那一笔。三行都成立。
    for report in [&dead_end, &first_handoff, &second_handoff] {
        assert!(
            report.retire <= report.kill,
            "word {}: $6B06 ran {} times but $6AFF ran {} — the retire store sits downstream",
            report.rng_seed,
            report.retire,
            report.kill,
        );
    }
}

/// 【P371c】★负控：融合层开着的骑法看不见"交人"，但世界一个字节都没变★。
///
/// 本批 1,600 词普查的第一版读数全零——那不是世界不发生，是★仪器瞎★：`defused` 关着时
/// 融合臂（[`SemanticMachine::step`] 的第一条臂）把整段例程一次吞掉，pc 从不访问
/// `$6ADA`/`$6AE2`/`$6B06`，逐 pc 的 tap 自然一枚都数不到。这句话必须能被咬，否则
/// "拆层之后才有的读数"和"编出来的读数"分不开。本枚用同一条腿同一枚词骑两遍：
///
/// * `fused=true`（融合层照开）＝七枚计数**全 0**，帧 5,717†死；
/// * `fused=false`（拆层）＝同一趟世界，帧 5,717†死，抬闩 14／访问 105／过活关 82／
///   过行关 2／过列关 1／★交人 1★／`$6B06` **1**，第一次交人在第 5,585 帧。
///
/// 判据＝**世界同，读数不同**：帧数、死没死、逐字段 `diff_fields`、8,192 字节页面、`pc`
/// 五项全同；计数七枚全零 vs 全在。于是 `SemanticMachine::defused` 文档里那句
/// "Same RAM, same page, same instructions — the layer is a speed-up, not a semantics"
/// 在本仓第一次有了证人；同时普查口径的读法也被钉住：**融合层开着的"零"不作证据**。
#[test]
fn p371c_the_fused_layer_blinds_the_scan_tap_without_moving_the_world() {
    let blind = p371_sweep_seed(P371A_SEED, 6_000, true, false);
    let sighted = p371_sweep_seed(P371A_SEED, 6_000, false, false);

    // —— 世界同：同一条命，同一个死法，同一块 RAM ——
    assert_eq!(
        (blind.frames, blind.died),
        (sighted.frames, sighted.died),
        "the fused layer changed the ride itself, not just what the tap could see"
    );
    assert_eq!(blind.frames, 5_717);
    assert!(
        blind.died,
        "word {P371A_SEED} is expected to die inside the 6,000-frame cap"
    );
    assert_eq!(
        diff_fields(
            &blind.machine.domain_snapshot(),
            &sighted.machine.domain_snapshot()
        ),
        Vec::<String>::new(),
        "the fused layer moved the board: the tap difference would be meaningless"
    );
    assert_eq!(
        page_of(&blind.machine).as_slice(),
        page_of(&sighted.machine).as_slice(),
        "the fused layer moved the page"
    );
    assert_eq!(blind.machine.cpu.pc, sighted.machine.cpu.pc);

    // —— 读数不同：开着融合层＝七枚全零 ——
    assert_eq!(
        (
            blind.latch,
            blind.visits,
            blind.passed_live,
            blind.passed_row,
            blind.passed_column,
            blind.kill,
            blind.retire,
        ),
        (0, 0, 0, 0, 0, 0, 0),
        "with the fused layer on, pc should never reach $6ADA/$6AE2/$6AE7/$6AEE/$6AF8/\
         $6AFF/$6B06 — a non-zero here means the fused arm stopped swallowing this routine and \
         this negative control no longer proves blindness",
    );
    assert_eq!(blind.handoff_frame, None);

    // —— 同一趟世界，拆层之后交人就在 ——
    assert_eq!(
        (
            sighted.latch,
            sighted.visits,
            sighted.passed_live,
            sighted.passed_row,
            sighted.passed_column,
            sighted.kill,
            sighted.retire,
        ),
        (14, 105, 82, 2, 1, 1, 1),
        "the same ride with the layer apart should count the handoff it really ran",
    );
    assert_eq!(sighted.handoff_frame, Some(P371A_HANDOFF_FRAME));
}
