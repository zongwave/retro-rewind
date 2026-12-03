# rom-rewind 方法论 — 从原始二进制到可验证的现代源码

> 根 [README](../README.md) 的展开版：为什么这样做、怎么验证、边界在哪里。

## 1. 核心方法

项目采用逐层推进的重构路径，每向上一层都保留来自下一层的可验证证据：

```text
原始二进制
    │
    ▼
机器级重建（CPU / Bus / PPU / APU / Mapper；静态反汇编；Runtime Trace；
           Control Flow / XRef / Jump Table）
    │
    ▼
可验证的程序结构（Basic Block → Routine → Semantic Idiom）
    │
    ▼
可读的现代源码（JavaScript，未来 → Rust）
```

核心循环不是"反汇编 → 猜代码 → 能运行"，而是：

```text
证据 → 行为假设 → 现代源码实现 → 差分验证 → 接受/否决 → 继续重构
```

## 2. 验证哲学：可运行 ≠ 正确

一个现代重写程序即使能正常游戏，也不能证明它恢复了原始程序的行为。
因此尽可能采用多层验证：

```text
Static Evidence + Runtime Evidence + Control Flow + State Comparison
+ Routine Equivalence + Frame Differential + Framebuffer Differential
+ Long-run / Fuzz
```

双截龙 II 的典型验收形态——原始 ROM 经 jsnes 运行与重建 JS 并排跑，
逐帧比较 CPU/内存/Mapper/PPU/APU 状态与帧缓冲，目标 0px：

```text
Original ROM ──► jsnes ──────┐
                             ├─► Frame/State Differential ─► 0px
Reconstructed JS ────────────┘
```

工具集中在 [`../doubledragon_js/workshop/`](../doubledragon_js/workshop/README.md)
（自研 NMOS 6502 / NES Bus / 2C02 PPU / APU / MMC3 / DMA / IRQ / Joypad /
机器状态快照，及 xcheck、compile_diff、routine_equiv、fuzz 等闸门）。

## 3. 语义模式层（Semantic Idiom Layer）

在机器码逐指令重建之上，把已通过差分验证的低层机器码模式，
逐步表达为具有稳定语义的现代命名例程：

```text
6502 指令序列 → translated JS → 语义模式 → camera_accum_scroll() /
slot_motion_tick() / fixed_point_mul_dispatch() …
```

重构由此从"机器码怎么执行"走向"程序在做什么"：
translation layer 管**可运行**，idiom layer 管**理解**。

## 4. 三种重构状态（证据梯度）

三个项目构成一条实验梯度——证据条件递减，证明等级随需调整：

| 项目 | 原始软件证据 | Golden Oracle | 目标 |
|---|---|---|---|
| Double Dragon II | 完整 NES ROM | 有（jsnes，逐帧 0px） | 机器级 → 语义级重构 |
| Sabotage | 完整 Apple II 软件 + 全量人工注释反汇编 | 计划建立 | Apple II → JS 重构 |
| Swashbuckler | 残存/损坏磁盘数据 | 无 | 证据驱动的 gameplay reconstruction |

**没有 Golden Binary 并不意味着项目无法进行**，只是必须明确区分：
哪些内容由原始程序可以证明、哪些由多证据共同推断、
哪些属于现代重构者的合理实现。本仓库把这种**证据边界本身**也记录下来
（见各 docs/ 报告的"未证/推断"标注纪律）。

## 5. AI Agent 与 Vibe Coding

本项目同时探索 AI 如何参与复杂遗留软件重构。传统 Vibe Coding：

```text
需求 → AI 写代码 → 运行 → "看起来没问题"
```

对没有测试 Oracle 的遗留软件风险极高。本项目尝试的模式：

```text
Evidence → AI Hypothesis → AI Implementation → Deterministic Verification
→ Accept / Reject → Next Hypothesis
```

AI 负责读反汇编、分析控制流、生成候选实现、识别重复模式、
提出 routine/idiom 假设、写测试、分析差分；但 AI **不负责最终证明**——
最终证明来自可重复执行的程序行为对拍。当 AI 可以快速生成大量候选代码时，
真正稀缺的已经从"写代码"转向"建立可靠的验证体系"。

## 6. 从 JavaScript 到 Rust

JavaScript 是当前的**验证与理解层**——尽可能贴近原始控制流与状态，
保持可差分验证，回答"原来的程序究竟做了什么"。

Rust 是下一层的**领域模型**——把已验证的 JS 语义提升为
状态/实体/规则的高层行为模型，回答"这个游戏究竟是什么"：

```text
RAM address / bit field / timer / handler / jump table
        ↓
struct Player { position, velocity, state, facing } …
Game::tick() = Input + Player + Enemies + Scripts
             + Collision + Camera + Rendering State
```

即：经的验证 JS 语义 → 行为模型 → Rust 领域模型，而非 JS→Rust 直译。

## 7. 原则

1. **Evidence First** — 先建立证据，再提出解释。
2. **Differential Verification** — 新实现与原始行为尽可能自动差分。
3. **No ROM Runtime** — "复刻"定位的项目运行时不得加载/执行原始 ROM 程序代码；任何套壳都不算复刻（构建期抽取美术/数据资产允许）。
4. **Preserve Uncertainty** — 证据不足时不把推测写成事实。
5. **Layered Reconstruction** — 机器指令 → Basic Block → Routine → 语义模式 → 领域模型逐层提升。
6. **AI Is Not the Oracle** — AI 可以提出假设，但不能自己证明自己。

## 8. 现状

```text
Machine Reconstruction       ██████████
Instruction Translation      ██████████
Runtime Differential         ██████████
Semantic Idiom Layer         █████████░
Domain Reconstruction        ░░░░░░░░░░
Rust Reconstruction          ░░░░░░░░░░
```

后续路线：双截龙 II 语义模式层继续推进（残余例程与代码/数据证据闭合、
routine-level equivalence）→ 更高层行为模型与 JS→Rust →
Apple II Sabotage → Swashbuckler 证据驱动重建。
