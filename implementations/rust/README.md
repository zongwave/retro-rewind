> 状态（2026-12-09）：workspace 在 `implementations/rust/`（ADR-005 P3 整迁、P7 物理分组）；
> crate 名不变，目录按 **machine / games / frontends / testing** 四维分组。

# Sabotage · Rust 归档核心

Apple II（1981）Sabotage 的 Rust 实现。目标不是再写一份网页 demo，而是给这个游戏和
其它 Apple II 程序留一套**长期可归档、原生离线可跑、可编译到 WASM、可维护**的模拟器核心。

Rust 版现在有两条并行路径：

| | ROM 归档核心 | 零 ROM 语义后端 |
|---|---|---|
| 运行对象 | 用户自备的原始 ROM 镜像 | 构建期生成的 Rust 指令流 + 稀疏数据表 |
| 运行时 ROM | 解释执行原 6502 代码 | 不读取、不执行任何 ROM 字节 |
| 入口 | `sabotage` / `Sabotage::from_rom` | `sabotage-semantic` / `SemanticMachine::new` |
| 角色 | 原样执行的 oracle、归档对照 | 长期可维护、可审计的游戏逻辑复刻 |
| 正确性 | 对 JS 参考解释器逐帧 golden | 对 JS 参考解释器逐帧 masked golden |

### 零 ROM ≠ 领域模型（compatibility / domain 双路径）

`sabotage-semantic` 名字里的 "semantic" 指的是**语义模式层的产物**（构建期从 JS 编译
产物生成的指令流 + 手写语义例程），它**仍然在 Apple II 机器模型上执行**：总线、软开关、
HGR 时序、扬声器周期一个都不能少。所以它是"零 ROM 的兼容执行路径"，不是脱离机器的
游戏领域模型。

同一个游戏因此有两条路径，目录与 crate 命名保持区分：

| 路径 | 回答的问题 | 依赖机器模型 | 现状 |
|---|---|---|---|
| compatibility | 原程序在这台机器上到底怎么跑 | 是 | `sabotage/`（ROM）+ `sabotage-semantic/`（零 ROM 指令流） |
| domain | 这个游戏的状态、实体、规则本身是什么 | 否 | `sabotage-domain/` D1/D2/D3 + D4 十一片（快照协议 + 只读镜像 + 纯函数规则 + flier/炸弹/伞兵/炮弹运动、破坏者行走与弹片更新固定步长更新 + 弹片生成分配器 + 伞兵 landing 分支 + 伞兵投放闸门 + 炸弹投放闸门 + 造机闸门）；双截龙 II `games/double-dragon-ii` |

两条路径目标不同，不能因为 domain 更好移植就丢掉 compatibility 的证据价值——
后者才是"行为与原程序一致"这件事的证人。

★【P275a】产品口径：**默认后端是域引擎**（无 6502、无总线、无周期计数）——
`cargo run -p sabotage-native` 与浏览器 demo 缺省都在 `sabotage-domain` 上玩；
机器后端（ROM 归档／零 ROM 语义）成为显式见证（`--rom`／`--machine`／
`?engine=semantic`）。允许翻默认的依据是既有等式证人：`sabotage-wasm/tests/domain.rs`
逐帧对拍两条后端的 framebuffer（1,400 帧＋一次死亡＋一次重启，0 字节差）。

JS 版回答“这段程序重写成现代代码是什么样”；ROM 归档核心回答“十年后没有浏览器/Node
生态时，怎样仍然把原程序原样跑起来”；零 ROM 语义后端回答“连原镜像都不再需要时，
怎样保留可读、可维护、可跨端复用的游戏逻辑”。三条路径共用同一套帧边界与输入带，
每个快照都必须与 JS 参考实现逐字节一致。

## 目录结构

```text
implementations/rust/
  Cargo.toml                   # workspace，members 按下面四个分组列出
  crates/
    machine/                   # 硬件维度：不含任何游戏知识
      mos6502-core/            # NMOS 6502 CPU（Klaus 验证核），总线无关、平台中立
        src/cpu.rs             #   全指令 + 总线周期时序
        src/opcodes.rs         #   256 opcode 表
      apple2-machine/          # Apple II 机器层（CPU+总线+视频+音频），不含 Sabotage 知识
        src/bus.rs             #   48K RAM、软开关、键盘/paddle/按钮/扬声器
        src/video.rs           #   HGR 280x192 + 文本 40x24 → RGBA
        src/audio.rs           #   1-bit 扬声器 → PCM 合成
        src/machine.rs         #   CPU+Bus 组合、ROM 装载、快照/FNV
        src/rom.rs             #   通用 ROM 分段装载助手
    games/                     # 领域维度：同一个游戏的不同实现路径并存
      sabotage/                # ROM 兼容执行适配层：ROM 布局、入口、BCD 分数、输入
      sabotage-semantic/       # 零 ROM 语义后端（见下「零 ROM ≠ 领域模型」）
        src/generated.rs         #   3,163 条指令 → Rust match（生成物）
        src/semantic_routines.rs #   例程级语义实现（输入/计分族，逐总线访问对齐 JS idiom 层）
        src/data.rs              #   5,633 个非代码 RAM 字节 + 入口状态（生成物）
        src/cpu_ext.rs           #   与 JS 编译 CPU 对齐的取指/读写/边界助手
        src/lib.rs               #   SemanticMachine：RAM/软开关/输入/快照/渲染
      sabotage-domain/         # 机器无关领域模型（D1-D3 + D4 十一片：快照 + 只读镜像 + 纯规则 + 固定步长 tick）
        src/state.rs           #   DomainSnapshot / GameState / 地面与实体查询
        src/entities.rs        #   Shell/Flier/Para/Bomb/Shrapnel 原始字段
        src/score.rs           #   BCD 分数与 8.8 定点
        src/rules.rs           #   无副作用规则（D3）
        src/updates.rs         #   固定步长实体更新纯函数（D4：flier `$628A`、炸弹运动 `$69D6`、伞兵运动＋landing `$4ABE`、炮弹运动 `$5EAC`、破坏者行走 `$58F8`、弹片更新 `$52EE`、伞兵投放闸门 `$441C`+`$454D`、炸弹投放闸门 `$6928`、造机闸门 `$619A`）
        src/spawn.rs           #   add_shrapnel 弹片生成分配器（D4：`$510E`）
        src/clock.rs           #   固定步长 tick 骨架（D4）
      double-dragon-ii/        # 双截龙 II 领域模型骨架（ADR-005 P5，对拍契约见 specs/gamediff）
    frontends/                 # 前端维度：窗口/浏览器壳，不是硬件模拟
      apple2-native/           # 可复用 native 壳（minifb 窗口、键位映射）
      sabotage-native/         # 原生离线播放器（默认域后端·无模拟器；机器是显式见证：--machine／--rom）
      sabotage-wasm/           # wasm-bindgen 绑定，三种后端共用一套 API
    testing/
      rr-testkit/              # 共享对拍夹具：tape/inject 解析、快照 diff、golden 循环
  web/                         # Rust/WASM 浏览器 demo（默认域后端·零 ROM 零模拟器，可直接玩）
  tools/emit_golden.js         # JS 参考解释器 → 逐帧 golden JSON（--mask-code/--compiled/--idiom）
  tools/compare_goldens.js     # 两份 golden JSON 逐帧差分
  tools/three_way.sh           # Original ↔ JS(compiled+idiom) ↔ Rust 三方差分
  tools/emit_semantic_rust.js  # JS 编译产物 → Rust 指令流/数据表
  ../../../.github/workflows/rust.yml   # fmt / clippy / test / wasm 构建 CI
```

### 模块命名约定

文件名描述**职责**，不描述产出方式：

- `generated.rs` / `data.rs`：构建期生成，文件头标注生成器，不手改。
- `semantic_routines.rs`：例程级语义实现——整段例程一个 Rust 函数，逐总线访问、
  标志位与周期对齐原程序；与 `generated.rs` 的指令级流相对。
- `cpu_ext.rs`：与 JS 编译 CPU 对齐的取指/读写/边界助手。
- `lib.rs`：对外机器接口与调度。

避免 `handwritten`、`misc`、`utils` 这类按作者或模糊范围命名的文件。

`apple2-machine`/`mos6502-core` 和 `apple2-native` 不依赖 Sabotage；新增其它 Apple II 游戏时，只需再写一个
类似 `sabotage/` 的薄适配层（ROM 布局 + 入口地址 + 游戏特有状态），核心与窗口壳直接复用。
零 ROM 语义后端的生成器也可复用：换一份 JS 编译产物即可生成新的 Rust 指令流。

## 构建与运行

需要 Rust 1.88+（`as_chunks`）。原生窗口在 Linux 上使用 X11（minifb）。

```bash
cd implementations/rust
cargo build --release

# 默认：域后端（sabotage-domain 自己玩，无 6502／总线／周期计数），不需要任何镜像
cargo run --release -p sabotage-native -- --scale 3

# 可选：显式点名机器见证——零 ROM 语义机器（--machine，旧名 --semantic 同义）
cargo run --release -p sabotage-native -- --machine --scale 3

# 可选：ROM 归档后端（同为机器见证），执行用户自备的 14,080 字节镜像
cargo run --release -p sabotage-native -- --rom /path/to/Sabotage --scale 3

# 无窗口回放并导出扬声器 PCM（不需要显示器/声卡）
cargo run --release -p sabotage-native -- \
    --headless --frames 1200 --wav /tmp/sabotage.wav
```

ROM 是用户自备的 14,080 字节合并镜像（`file[0x000..0x300] → $1D00`，
`file[0x300..] → $2000`）。仓库**不包含、不再分发**任何原始游戏镜像；`implementations/rust/.gitignore`
已屏蔽常见 Apple II 介质后缀。

操作：

| 按键 | 功能 |
|---|---|
| `D` / `←` | 炮口左转 |
| `F` / `→` | 炮口右转 |
| `Space` | 开火 |
| `R` | 重新开始 |
| `M` | 静音/取消静音（WASM demo） |
| `Esc` | 退出 |

标题页/游戏结束页按任意键开始。主循环按 Apple II 1.023 MHz 时钟推进，而不是锁 60 Hz：
原机 `$40B4` 主循环约 47.7k 周期/帧（≈21.4 fps），因此原生版的游戏速度与原设计一致。
最高分写入 `$XDG_DATA_HOME/retro-rewind/sabotage.high-score`（默认
`~/.local/share/retro-rewind/sabotage.high-score`），可用 `SABOTAGE_HIGH_SCORE` 覆盖。
恢复只向原版 `$42E6/$42E7` 注入 BCD 值，不改计分逻辑；两条后端共用同一份最高分文件。

当前 native 端已实现视频、键盘/paddle 输入、原机时钟节拍、最高分持久化和
`--wav` 扬声器 PCM 导出；WASM demo 已接入实时音频（见下文）。native 实时音频
设备层（cpal/ALSA）尚未接入，但 `--headless --wav` 可在无声卡机器上完整留存音频。

## 零 ROM 语义后端

`crates/games/sabotage-semantic` 由 `tools/emit_semantic_rust.js` 从已入库的 JS 编译产物生成：

- `../../js/games/sabotage_js/workshop/gen/sabotage.prg.gen.js`：3,163 条指令的地址/字节/助记符；
- `../../js/games/sabotage_js/workshop/gen/sabotage.data.gen.js`：5,633 个非代码 RAM 字节与入口状态；
- `../../js/games/sabotage_js/workshop/gen/sabotage.code.ranges.json`：48 段代码区。

生成器把每条指令展开成一个 Rust `match` 分支，opcode/操作数字面量直接写进代码，
取指、操作数读取、页跨界/写模式 dummy read、RMW 回写、JSR/RTS 栈周期、分支
taken/cross 周期都与 JS 编译模式逐周期一致。代码区在初始化时填 `$FF`（对应 JS 的
`eraseCode()`），RAM 哈希会跳过这 48 段；运行时只执行生成的 Rust 分支，遇到
运行时写入 RAM 的存根才回退到解释器，和 JS 机器的 `step()` 分发形状相同。

重新生成：

```bash
# 在 implementations/rust 下执行；产物落 crates/games/sabotage-semantic/src/
node tools/emit_semantic_rust.js
```

生成物已入库，日常构建不需要 Node，也不需要 ROM。

生成一致性门禁：`tools/check_generated.sh` 会把生成器输出写到临时目录，与入库的
`generated.rs`/`data.rs` 逐字节比较，不一致即非零退出。CI 在 `cargo fmt` 之前
执行这一步，并把 `workshop/gen/**` 与 `disasm6502.js` 纳入 `rust.yml` 的路径
过滤，避免 JS 编译产物更新后 Rust 生成物悄悄过期。

独立领域模型 `crates/games/sabotage-domain`：D1 快照协议、D2 只读镜像与 D3
纯函数规则已落地，D4 固定步长 tick 已启动——首片 `updates.rs::update_fliers`
（`$628A` flier 运动/退役/计数）、第二片 `updates.rs::update_bombs`（`$69D6`
炸弹运动：单 tile 7-wrap、vel_idx 步进、dy 用步进前索引）、第三片
`updates.rs::update_paras`（`$4ABE` 伞兵运动：old 字段无条件镜像、伞兵 +1 /
自由落体与倒计时 +3、`$80`→`$7F` 的 u8 翻转读作开伞）由 `clock.rs::tick`
接入，第四片 `spawn.rs::add_shrapnel`（`$510E` 弹片生成：RNG LCG + 活 carry
chain、14 槽扫描 wrap/预算、`$520D` CPY 进位使 type-4 y 速度取反 +2 的 quirk、
old 镜像不碰）供 landing/起爆尾调用，第五片 `updates.rs::update_shells`
（`$5EAC` 炮弹运动：`$60AD` steerable 选存储速度或 `$60B8` 炮角表速度、
12/8 步预算、x/y 16-bit 回绕积分、x_hi==0 / y_hi>=$BE 双边界退役且退役保留
运动前位置，每步屏幕探测属碰撞片不接 tick），破坏者片
`updates.rs::check_sabotage`（`$58F8` 破坏者行走：单列检查 + 两条跳边界列的
15 字节求和、伞兵/机占用扫描推迟、arming 帧整周期、扫描停在边界列 →
ExplodeGun、抬邻列/挖列/四档 y-move 模式（DEC 标志 BEQ 使模式 1 可达）、
倒计时旧值−1 索引 y-move 表 + side1 逢 7 进位/side2 逢 0 借位 + MoveDown
每帧两行；扫描 wrap 出表外 RAM 属契约外 panic 金丝雀）由 `clock.rs::tick`
按主循环序（`$412F` 先于 `do_updates`）接入，`$6429` 直升机计数随本片进快照；
弹片更新片 `updates.rs::update_shrapnel`（`$52EE` 弹片运动：14 槽无条件
先步进 RNG LCG——slot 0 带 pass 1 出口 `CPX #$0E` 的入场进位
（`SHRAPNEL_RNG_STEP`=`$39CB`+1）、其余 13 槽裸步进，熄灭测试消费更新后
lo；old 镜像无条件同步、status==0 跳过运动；x 积分 `$38` 子列 wrap
（bit7 置位→+$38 列−1、≥$38→−$38 列+1、恰 0x00 不借位）、x_column==0 /
≥$26 先于重力退役、(rng_lo&$1F)==0 随机熄灭在列退役后重力前；yvel+=2 +
y+=sign_fill_shift3（floor 除，$FE→$FF 即 −1）、y≥$BE 无条件退役 /
仅当炮 timer `$42E8`==0 时 status≥3 && y≥$96 落地退役；退役仅清 status，
位置/速度/颜色/镜像保持；每步屏幕探测与伞兵/机命中测试只读 HIRES/精灵
掩码、从不写记录，属碰撞片域外；tick 放帧末与 `do_updates` 一致——当帧
`update_paras` 生成的碎片当帧获首次运动（RNG 链续接）、ExplodeGun 当帧写
的 `$42E8` 当帧门控落地线；空快照也步进 RNG 14 次（0x0000→0x291B））由
`clock.rs::tick` 接在 `update_shells` 后；伞兵投放闸门片
`updates.rs::update_para_drop`（`$441C`+`$454D`：守卫 `$5B28|$42D9|$42DA`、
车道普查、逐机投放计划——bit1 方向位、零钳位 `$27` 封顶 span、
`flier_rows[wave]−old_y` 行走 `$0E` 行号（奇差 panic 金丝雀）、
col = old_x+1/+2；RNG 选槽 `rng_lo&$1F` mod 4 起点，`$44D1`
LDA/PHA/ROL/PLA/ROL/STA——PLA 恢复原 hi，rotate 对退化为单 rotate（carry-in
= hi 自身 bit7，选择 carry 不进入）；窗口 `$4614`/`$461C` 闭区间 + 2×行差
平移 span 阻塞扫描（同行互不阻塞）；分配尾 rng_lo+=$57+扫描终态 carry、
XOR≥`$42ED` 否决、空槽、ground+普查≥4 否决、挂机下 10 像素；`$42EF` 改名
wave_counter）由 `clock.rs::tick` P26 重构新序
（check_sabotage→update_paras→update_shells→update_bombs→闸门 DEC `$42D6`/
零重载 `$15`+update_para_drop+update_bomb_drop→update_fliers→update_shrapnel→造机闸门 DEC `$42D7`/零重载 `$0A`+update_flier_create）接入；
炸弹投放闸门片 `updates.rs::update_bomb_drop`（`$6928`：守卫 `$42DA`≠0 ∧
`$42D9`=0 ∧ `$42DB`≠0——`$42DB` 由主循环按 (difficulty+1)*4 重载，本闸只消费
并 DEC；弹槽扫描先槽 1 后槽 0，status|old_status==0 为空槽；逐机扫描：
x_vel bit7 左向要求 old_x∈[$1C,$20) 且投放点=old_x−1、右向要求 old_x∈[4,8)
且投放点=old_x+3（`ADC #$03` 入场 carry 为 `CMP #$08` 所置 0，范围内恒不
进位），窗口外拒绝；投放点先写 bomb x_hi 再入冲突检查（被拒候选留残留
字节），冲突检查仅当候选 old_y==`$6277`（flier_rows[0]）才运行：同行他机被
BEQ 跳过永不阻挡、非同行他机 old_x∈[点−5, 点+8) 半开区间即阻挡，且不查
他机 old_status（退役机 stale 镜像仍阻挡），阻挡或拒绝即扫下一票，首票通过
即提交（status←x_vel、x_lo←old_x_pixel、y←old_y+`$0B`、velocity_index←0、
DEC `$42DB`、RTS——每闸至多一弹）；
造机闸门片 `updates.rs::update_flier_create`（`$619A`：守卫 `$5B28|$42D9`
非零即返；RNG lo+=`$43`（本闸自有 LCG 常数）carry 进 hi、新 lo≥`$42EE`
回退（RNG 已耗）；空机槽正序槽 0..3 扫描（与炸弹闸先槽 1 不同）；车道哈希
8 轮 ROR `$75`=wave+1/`$74`=0 + SEC/SBC 贪心减（入场 carry=0 由 `CMP
$42EE` 落空所置、无借位 carry 旋入下轮、有借位 TYA 还原；值域 `0..=wave`）；
方向位=新 rng_lo&1（0→FlyRight x_hi←`$FE`/x_vel←`$03`/基 2、1→FlyLeft
x_hi←`$26`/x_vel←`$FD`/基 4）；车道扫描：status==0 死机永不阻挡、活机
d=flier_rows[`$77`]−y 回绕入 `[0,$0B)`∪[`$F5,$100)` 同行时
TYPE_TABLE[status]（`$6281`+status、heli→0/plane→1）==方向位放行、≠换
NextLane（`$77`+1、>wave→0、DEC `$79`、=0 GiveUp——wave=0 预算回绕 255
次重试）；全过即生成：y←flier_rows[lane]、status=基+（`$42DA`≠0?4:0）、
y_vel/x_pixel←0、old_* 镜像不写保持 stale）；
`sabotage-semantic/src/domain_flier_create_tests.rs` / `sabotage-semantic/src/domain_flier_tests.rs` / `domain_bomb_tests.rs` /
`domain_bomb_drop_tests.rs` /
`domain_para_tests.rs` / `domain_para_drop_tests.rs` /
`domain_para_landing_tests.rs` /
`domain_shell_tests.rs` / `domain_shrapnel_tests.rs` /
`domain_shrapnel_update_tests.rs` / `domain_saboteur_tests.rs`
对例程做逐帧入口级差分（含 `$6429` 直升机计数的 ×4 声音延时编码、54 项炸弹
速度表、53 项炮弹速度表与四张 y-move 表的 RAM 对拍、伞兵 `$80`→`$7F` 翻转
连跑、弹片 8 表 RAM 对拍、弹片更新 14 槽 RNG 步进链与投放四表 RAM 对拍/选择 rotate 链对拍），
不改变兼容后端行为；炸弹起爆尾（`$81` 渲染耦合位 + 弹片尾挂）仍须先决定
`$81` 契约，伞兵 landing（`stop_row[ground]` + `explode_para` 尾）已由
`add_shrapnel` 解锁。`SemanticMachine::domain_snapshot()`
只读导出分数、模式、炮塔、地面与五类实体槽；`rules.rs` 提供 BCD 计分、投放闸门、
炮塔转动、伞兵/炮弹命中窗口等无副作用规则，全部由 `sabotage-semantic` 的对应例程
做入口级差分。其余实体子系统按「每子系统一片、片内差分」继续迁移，仍以
`sabotage-semantic` 为 oracle。评估与路线见
[`docs/sabotage-domain-evaluation.md`](docs/sabotage-domain-evaluation.md)。

## 正确性验证

Rust 核不靠“看起来像”验收。ROM 后端用 `sabotage/tests/golden.rs`，零 ROM 后端用
`sabotage-semantic/tests/golden.rs`，都在 `$40B4` 帧边界抓取
PC/A/X/Y/SP/状态/周期计数/RAM 哈希/HGR 哈希/文本页哈希/视频软开关/扬声器计数，
与 JS 参考解释器逐帧比较。零 ROM 后端的 golden 用 `--mask-code` 生成：JS 侧仍然
执行原始镜像，但 RAM 哈希跳过代码区，因此可以与“代码区已抹成 `$FF`”的语义后端
直接对拍。

**别把两种 golden 拿反**：masked golden 连 `$1D00` 的 boot 镜像一起跳过，ROM 归档核心
会把这两块真实字节算进 RAM 哈希，因此拿 masked golden 跑 ROM 后端必然从第 1 帧起
`DIFF: ram`；ROM 后端要用**未 masked** 的 golden（如 `golden_tape20000.rom.json`），
零 ROM 后端才用 masked 的（`golden_tape20000.masked.json`）。两套都要同时传
`SABOTAGE_TAPE`——golden 是带输入带跑出来的，缺带会让游戏停在标题页，帧数对不上。


```bash
cd implementations/rust

# 1) 用 JS 参考解释器生成 masked golden
SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
    --frames 200 --mask-code --out /tmp/golden200.masked.json

# 2) 零 ROM 后端回放并逐帧对拍
SABOTAGE_GOLDEN=/tmp/golden200.masked.json \
    cargo test -p sabotage-semantic --test golden -- --nocapture
```

fuzz 输入带与定向注入带用同样方式，额外传 `SABOTAGE_TAPE` / `SABOTAGE_INJECT`：

```bash
SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
    --frames 20000 --mask-code \
    --tape ../../js/games/sabotage_js/evidence/tape.fuzz20000.json \
    --out /tmp/golden_tape20000.masked.json

SABOTAGE_GOLDEN=/tmp/golden_tape20000.masked.json \
SABOTAGE_TAPE=../../js/games/sabotage_js/evidence/tape.fuzz20000.json \
    cargo test -p sabotage-semantic --test golden -- --nocapture
```

三方差分把三条实现放在同一条输入带上：

```bash
cd implementations/rust
SABOTAGE_BIN=/path/to/Sabotage ./tools/three_way.sh 2000
```

它依次跑 Original（JS 解释器 + 原镜像）、JS（编译产物 + 手写 idiom 层）、
Rust（零 ROM 语义后端），先比 Original↔JS，再比 Rust↔JS，任一帧不一致即非零退出。

例程级语义层（`sabotage-semantic/src/semantic_routines.rs`）从边界清晰的小例程族开始，
逐条替换生成的指令级分支，但保持总线访问序列、标志位与周期计数完全一致：
`$4207` 延时、`$4212` paddle 读取、`$423F` 按钮检查、`$5BB8`/`$5BE6` 加减分、
`$5C12` 分数绘制、`$4624` 枪械精灵重绘，以及完整 Text 域
`$718A` 文本指针、`$719A` 输出字符、`$7131` 十进制打印、`$7166` 字符串打印、
`$6D8C` 标题页（清屏 + 标题/分数/最高分/说明页），以及初始化与更新分发
`$4000` 冷启动清零、`$400E` 热启动高分提升/标题重绘/文本模式/按键延时准备、
`$42BC` 启动桩清四页后跳冷启动、`$6C31` 枪座重绘、`$5CEC` 开局初始化、
`$427A` 每帧更新分发（子例程经
`run_to()` 回落到指令级实现），以及主循环 `$40B4` 与逐帧更新 `$40DD`
（难度/波次记账、更新扇出、键盘与 paddle 瞄准、开炮与枪械爆炸计时；
未手写的子例程同样经 `jsr_to()`/`run_to()` 回落到指令级实现），
以及实体交互起点 `$5DEA` 开炮（分配弹槽、按枪角查表播种位置/速度、
异或枪口像素、触发开炮音效并扣分），以及弹体更新 `$5EAC`（八个弹槽的
擦除/16 位位移积分/逐像素碰撞探测/重绘/越界禁用，非活跃槽逐指令烧原延迟循环，
碰撞命中时经 `jsr_to()` 回落到 para/bomb/flier 命中测试），以及三个命中测试本体
`$5FCF` 炸弹、`$6018` 伞兵、`$688A` 直升机（列扫描、窗口判定、位图掩码命中后
清状态、压六个 `add_shrapnel` 参数、置爆炸音效并加分），以及枪械爆炸
`$6C06`（清零枪角、重绘枪械、首次爆炸擦除枪座、压入六参数生成碎片），
以及音效推进 `$6C5C`（事件号/计数推进、查表取脉宽、九次扬声器翻转与可调延时），
以及伞兵投放决策 `$441C`（按地面列统计存活伞兵、快照各直升机预计落点与横向跨度、
从 RNG 选定的槽位起轮转四个 flier 槽、命中首个不冲突跨度后经 `jsr_to()` 调用
`drop_para`），以及伞兵投放闸门 `$454D`（RNG 步进与阈值早退、以步长 5 扫描八个
记录槽，命中空槽后把 `pc` 留在 `$4571` 交指令级流继续播种），以及伞兵爆炸
`$4D36`（把伞兵 x/y 位置与三个零字节压栈后转交 `$510E` 的 AddShrapnel），
以及轰炸机投弹决策 `$6928`（三个早退闸门、三槽空位扫描、
十个字节步长的 flier 扫描、按方向与横向位置选择投放窗口、同槽/同列冲突检查，
命中后从 flier 槽播种炸弹记录的列/x/y 并递减投弹计数），以及敌机生成
`$619A`（RNG 步进与生成阈值、四槽空位扫描、16 位/8 位除法选出航线、
按行距与机型扫描同排邻居、空航线播种直升机/轰炸机记录、冲突时换航线并重试），
以及伞兵逐帧更新 `$4ABE`（八条记录步长 5 的 old_y/old_status 老化、伞兵 +1 /
轰炸机 +3 下落与倒计时衰减、按列地面高度查停止行、安全着陆抬高地面 /
轰炸机落地连带削低地面并爆炸加分、旧帧擦除与新帧重绘，绘制助手经 `run_to()`
回落），以及其内层延时 `$4BC3`（18 次 dex/inx/dex/bne 循环），以及无伞降落
绘制 `$4BCB`（X 推进到身体行、经列地址表投影、异或 `$08` 身体像素后尾跳
`$4C32`），以及伞体/伞盖绘制 `$4C32`（首像素写回、按 `$7E` 选择四行普通异或
或逐像素先调 `check_fall_hit` 再异或的四象限循环），以及伞兵碰撞判定
`$4CE6`（保存 A/X、以步长 5 扫描八条记录槽，跳过空槽与列不匹配者，
用枪口列 +9 与记录 y 窗口做上下界比较，命中后把记录状态置 `$FF`、
压入爆炸参数并调用 `explode_para`，未命中则继续扫描到 `$28` 后恢复寄存器返回），以及碎片生成
`$510E`（八次 `PLA` 取回返回地址与六个生成参数、按类型查表得到数量/速度/颜色、
每颗粒步进 RNG 并扫描 14 个槽位（预算 `$0F`、X 在 `$0E` 回绕、类型 <3 时放弃、
>=3 时强占槽位）、按 RNG 半字节查表决定 x/y 速度取负、7 像素瓦片取余与偏置叠加、
颜色复用与写回），以及碎片逐帧更新 `$52EE`（两遍扫描 14 个槽位：第一遍按旧镜像
帧异或擦除并推进槽号，第二遍步进 RNG、绘制新帧、以 `$5460` 探针做碰撞测试、
命中后经 `$5491`/`$5552` 判定并禁用，随后把新帧镜像复制回旧槽，再做横向
`$38` 回绕积分与 `yvel>>3` 符号保留重力、落地/越界/枪毁计时禁用），以及碎片绘制
`$5420`（按 Y 位选偶/奇颜色掩码、按颜色集偏移查表、逐行解析 HIRES 地址后对
10 个位图字节做掩码异或写回，行指针每轮前进一次），以及炸弹
逐帧更新 `$69D6`（两槽旧帧擦除/状态快照/新帧绘制、横向 7 像素瓦片回绕的
16 位 x 积分、纵向 y 积分与 `$9B`/`$AC` 落地判定、命中枪械时清状态、
跑碎片尾并置 `$42E8` 枪毁计时），以及炸弹位图绘制 `$6A87`（四条扫描线、
每行两字节异或写回并与原图比较，失配进入五条炮弹记录扫描，命中像素则清弹
并尾调 `$6B1D` 的 bomb_shot_fx），以及炸弹爆炸效果 `$6B1D`（JSR `$6B2F`
生成碎片，返回后置爆炸音效并尾调计分），以及炸弹碎片生成 `$6B2F`
（压入类型 3、炸弹 x hi/lo+3、y 与两个零字节后转交 `$510E` 的 AddShrapnel），
以及敌机逐帧更新 `$628A`（四槽状态镜像、
直升机/轰炸机计数、按机型与像素偏移重建新旧精灵指针、旧帧擦除/新帧绘制、
横向 7 像素瓦片回绕、越界退役、纵向速度积分，以及按直升机计数生成旋翼音），
以及敌机旧/新帧绘制 `$6368`（各取四字节位图到 `$85-$8C`、解析 HIRES 行地址、
按旧/新状态分别异或写回，列号达到 `$26` 后跳过剩余字节并推进到下一行），
以及地面破坏判定与潜行者行走 `$58F8`（枪毁计时早退、四组地面高度闸门、
两段 16 字节破坏累加、存活伞兵/敌机门、左右两侧逐列扫描与炸枪、
按高度码选择行走帧表、逐像素推进与两次 `draw_walking_para` 回落绘制），
以及碎片×伞兵命中测试 `$5491`（取碎片 y/xhi 后以步长 5 扫描八条伞兵记录，
状态/旧状态/横向距离三道早退闸门，按旧状态符号位区分伞盖与躯体两条纵向窗口，
窗口内以 `$60AE,Y` 伞兵图像掩码 AND 碎片位图判定重叠；低于第 4 行打掉伞盖、
否则清槽并 +2 分，压六参调用 `add_shrapnel` 后重装 `$83/$86` 尾调 `$5402`），
以及碎片×敌机命中测试 `$5552`（以步长 10 扫描四个 flier 槽，类型/状态与
横向 `<4`/`==$FF`、纵向 `<$0A`/`>=$FC` 双闸门，按 `$6418/$641F/$6420`
位图表投影出两列窗口并与碎片位图 AND；命中后清状态、压六参调用
`$562B`、加 5 分、重装 `$83/$86` 并尾调 `$5444`），以及潜行者行走帧绘制
`$5A6B`（按 `$5B2A` 帧号查 `$5B4A` 指针表，把 12 字节帧复制到 `$5B58`
暂存区，再按 `$5B2B` 行号与 `$5B29` 列偏移从 `$4D5E`/`$4E1E` 取 HIRES
行地址，逐行 XOR 两字节写回）。
命中入口时 `step()` 直接调用 Rust 函数，未命中的地址仍走
`generated.rs` / 解释器，因此可以按族逐步扩大覆盖面而不改变帧边界契约。

### 例程级差分测试（P10）

`semantic_routines` 的每个例程都与 `generated.rs` 的指令级实现做入口级差分：
从同一份受控机器状态（寄存器/标志/SP/PC、零页与目标 RAM、paddle/button/键盘、
视频软开关、栈上哨兵返回地址）分别执行两条实现，逐项比较：

- A/X/Y/SP/PC 与状态标志（忽略 B 位）、crashed；
- 周期计数；
- 完整 48K RAM；
- key/key_latched/trigger/spkr/spkr_toggles/paddle/button/video；
- **逐条总线访问序列**（地址 + 读值/写值）。

测试位于 `sabotage-semantic/src/routine_equiv_tests.rs`，覆盖 50 个例程、311 个 case
（含定向边界与随机状态），不依赖 ROM、Node 或 golden 文件，CI 每次运行真实分支。
一旦某个例程的分支/总线访问与原指令流不一致，会在首个分歧点报出上下文。
JS 例程目录另列 `$4266`/`$4270` 的复制保护自毁路径；复刻版不触发该路径，
因此未纳入语义层，也不计入这 50 个例程。

当前验证结果（2026-12）：

- ROM 后端：启动/标题 200 帧、`tape.fuzz20000` **完整 20,000 帧**、九条 evidence 定向注入带
  全部 **0 mismatch**。
- 零 ROM 后端：启动/标题 200 帧、`tape.fuzz20000` **完整 20,000 帧**、九条 evidence
  定向注入带全部 **0 mismatch**（immortal20k/60k 按 JS golden 实际产出的 850 帧对拍）。
- `run_frame()` 与 JS 参考的 `runFrame()` 同为“先执行至少一条指令再判边界”，
  因此在 `KEYLOOP` 上调用时会消费待处理的按键；零 ROM 冒烟测试覆盖了
  启动→标题渲染→按键进入 `$40B4`→连续 200 帧的完整路径。
- `cargo test --workspace`：CPU 累加器/内存 RMW 回归、BCD 往返、标题页渲染冒烟、
  语义后端数据表/BCD 测试均通过。`tests/tape_digest.rs` 在 Rust 里重放与 JS 相同
  的 LCG 输入带（seed 987654）前 2,000 帧，并把快照摘要
  `0x41BE3EC1` 与 JS golden 算出的摘要对齐；CI 不需要 ROM、Node 或 golden 文件。
- 语义层手写例程族（输入 + 计分 + 枪械重绘）：`three_way.sh 2000` 与
  `--compiled --idiom` 全长 **20,000 帧**对拍均 **0 mismatch**（290,844,712 步）。
- `cargo fmt --check`、`cargo clippy --workspace --all-targets`、wasm32 release 构建通过。

## WASM

`sabotage-wasm` 暴露两种后端共用的 API：逐指令/逐帧推进、RAM 与 RGBA 帧缓冲指针、
paddle/开火/键盘、BCD 分数和扬声器 toggle 流。宿主不需要把 48K RAM 或帧缓冲序列化
成 JSON。

```js
// 零 ROM 语义后端（默认）
const game = SabotageWasm.semantic();

// 或 ROM 归档后端
const game = new SabotageWasm(romBytes);

game.boot_to_title(savedHighScore);
const ram = new Uint8Array(wasm.memory.buffer, game.ram_ptr(), game.ram_len());
const fb  = new Uint8Array(wasm.memory.buffer, game.framebuffer_ptr(), 280 * 192 * 4);
game.set_paddle(0, 0.5);
game.set_fire(true);
game.run_frame(400000);
```

指针在可能增长 WASM 内存的调用（`new` / `semantic` / `boot_to_title`）之后需要重新创建视图。

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p sabotage-wasm
wasm-bindgen target/wasm32-unknown-unknown/release/sabotage_wasm.wasm \
    --target web --out-dir web/pkg
python3 -m http.server 8765 --directory web
# 打开 http://127.0.0.1:8765/：默认直接进入零 ROM 语义后端
```

### 浏览器 demo

`web/` 打开即玩：默认使用内置零 ROM 语义后端，不需要选择文件。页面也保留
“选择自备 ROM”入口，选中 14,080 字节镜像后切换到 ROM 归档后端；ROM 只在本地浏览器
内读取，不上传、不入库。两条后端共用 canvas 渲染、键盘/鼠标/触摸输入和最高分
`localStorage`；页面实时显示当前分数与最高分，点击画面即可开始并开火。

音频同样来自核心：`$C030` 的每次翻转都带周期戳记录在总线里，`main.js` 按同一
1.023 MHz 时钟把这些翻转合成为 48 kHz PCM，并用 `AudioContext` 提前 50 ms 调度，
因此音高/节奏跟着原机周期走，而不是跟着浏览器帧率走。首次按键或点击时初始化音频，
`M` 键静音。

`web/pkg/` 是生成物，已在 `.gitignore` 中排除。

线上 demo：<https://zongwave.github.io/retro-rewind/rust/web/>。Pages workflow
（`.github/workflows/pages.yml`）在每次推送到 `main` 时构建 wasm32 release，
用 `wasm-bindgen` 生成 `pkg/` 后与其他静态页面一起发布；仓库里不保存 wasm 产物。

## 后续

- native 音频输出（cpal/ALSA），复用 `apple2_machine::audio` 的周期戳 toggle 流。
- 扩展零 ROM 后端的输入带覆盖（更多关卡/分支、长局与高分路径）。
- 以 `apple2-machine` + `apple2-native` 为基座接入其它 Apple II 游戏，只新增适配层；
  语义后端生成器可直接复用其 JS 编译产物。

## 版权卫生

原始游戏镜像、商标与美术权利归各自权利人。本目录只包含模拟器、适配层与生成后的
语义代码，不包含、不再分发 ROM；测试所需的镜像由使用者自行提供。
