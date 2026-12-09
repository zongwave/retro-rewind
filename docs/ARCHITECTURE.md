# 仓库架构：语言 / 机器 / 游戏 三维正交

本仓库沿三个互不隶属的维度组织：

| 维度 | 问题 | 归属目录（目标态） |
|---|---|---|
| **实现语言** | 用什么载体写代码 | `implementations/js/`、`implementations/rust/` |
| **硬件平台** | 在什么机器上跑（CPU/总线/PPU/APU/磁盘格式） | `machines/` |
| **游戏本体** | 领域对象与其原始证据 | `games/<title>/`（evidence/assets/docs） |

三者不得互相充当目录归属：6502 不属于某个游戏，游戏逻辑不属于某种语言，
语言运行时不掺硬件规格。

**跨维度只允许共享"契约"，不允许共享"实现"**（oracle 独立性铁律）：
裁判（jsnes / apple2js vendor）与选手（我们的 JS 机 / Rust 机）之间只共享
`specs/` 定义的格式与夹具（tape、golden、snapshot、evidence），实现绝不共用——
否则相关性 bug 会让 golden 假绿。

## 目标结构

```text
retro-rewind/
├── games/                    # 领域资料与原始证据（按游戏垂直孤岛）
│   └── <title>/{evidence,assets,docs,README.md}
├── machines/                 # 硬件规格与平台定义（spec/文档，非代码）
│   ├── cpu/mos6502/          ├── systems/{apple2,nes}/
│   └── formats/              # 磁盘/ROM/镜像格式说明
├── implementations/          # 实际代码，按语言分区
│   ├── js/{runtime,machines,games,tools}
│   └── rust/                 # cargo workspace（machine/games/frontends/testing crates）
├── specs/                    # 跨语言共享的数据契约（唯一允许跨维度的共享物）
│   ├── tape/  golden/  snapshot/  evidence/
├── docs/                     # 仓库级方法论、架构决策（METHOD/ARCHITECTURE/adr）
└── tools/  logs/  archive/  serve.sh  HANDOFF.md  README.md
```

一个游戏允许多条实现路径并存：原程序兼容执行、零 ROM 重建（语义模式层）、
独立领域模型（Rust）、不同前端（native/wasm/web）——它们分居不同维度目录，
靠同一套 specs 契约互认。

## 迁移路线（五阶段，逐段独立提交+独立验证）

| 阶段 | 内容 | 迁移后验证门禁 |
|---|---|---|
| **P1 边界** | 只建目录边界与契约文档，**零代码移动** | 所有门链读数不变（本提交即 P1） |
| **P2 JS 搬迁 ✅(12-09)** | `*_js/` → `implementations/js/games/`；`platform/shared` → `implementations/js/machines/` | dd 门链（node --check/index 实载/span_audit/cyc=74451263）+ klaus6502 + machine_xcheck + a2_xcheck 逐项复跑读数一致；Pages CI 构建过 |
| **P3 Rust 搬迁 ✅(12-09)** | `rust/` → `implementations/rust/`，crate 名与内部结构不动 | cargo fmt/clippy/test + wasm 构建全绿 |
| **P4 硬件拆分 ✅(12-09)** | apple2-core 抽 `mos6502-core`，独立 `apple2-machine` | Sabotage ROM 后端与零 ROM 后端 golden 逐位不变 |
| **P5 领域模型 🔄(batch1 12-09)** | 从已验 JS 语义提取场景/流程/角色/状态/规则 → Rust 游戏模型 | 与 JS 语义层行为对拍 |

P1–P4 之后按同一纪律追加的三个小批（各自独立提交，判据见 HANDOFF）：
**P3b** Pages 产物路径修复（线上 WASM demo 曾因 `../_site` 穿越写到仓库外而静默 404）；
**P6** JS 机器层归位 `machines/shared/` → `machines/cpu/mos6502/`；
**P7** Rust crates 物理分组为 machine/games/frontends/testing。

## 验证纪律的一条硬教训：产物断言要跨步

CI 步骤内部的 `test -f` 如果和写出时用的是同一个相对路径，就只是自证自欺：
`_site` 被写到 `implementations/_site` 时，步骤内自检照样绿，Pages 上却是 404。
现在的判据放在**下一步**（组装步断言 `_site/rust/web/pkg/*.wasm` 真在 artifact 里），
且路径一律用仓库根锚定，不用 `..` 穿越。



## 前端 ≠ 硬件：游戏运行时接口层

机器模拟（`machines/` + `implementations/*/machines/`）回答的是"**原程序在这台机器上
怎么跑**"；把画面、声音、输入接到今天的设备上，是另一件事。两者可以同时存在，
但不得互相依赖：

```text
游戏领域模型            ← 场景 / 实体 / 规则（与机器无关）
    |
游戏运行时接口          ← Input / Clock / Renderer / Audio / Storage
    |
平台适配                ← minifb 窗口 / Canvas+WebAudio / headless 回放
    |
Native · Browser/WASM · Headless
```

- **Input**：键盘 / 手柄 / 触屏 → 游戏语义事件（不是 6502 寄存器位）。
- **Clock**：可控游戏时钟。原机节拍由机器周期决定（Apple II ≈1.023 MHz、
  NES ≈1.79 MHz），页面侧固定 60 Hz 累加会把速度绑到浏览器帧率上。
- **Renderer**：领域状态或帧缓冲 → 设备像素。HGR/2C02 的取模与调色板属机器层知识，
  上屏缩放/letterbox 属前端。
- **Audio**：扬声器翻转事件（周期戳 / APU 帧）→ 目标设备 PCM；合成与调度在前端。
- **Storage**：最高分/设置/存档。写入必须回到原程序口径（如 Sabotage 只向
  `$42E6/$42E7` 注入 BCD 值），不改计分逻辑。

Rust 侧的 crate 分组就是按这条线落的：`machine/`（硬件）· `games/`（领域）·
`frontends/`（运行时接口实现与壳）· `testing/`（对拍夹具），依赖只能单向：

```text
            mos6502-core              （CPU 架构，平台中立）
            /          \
   apple2-machine    nes-machine      （机器平台，尚未建的 NES 侧等双截龙开 Rust 线）
         |                |
   sabotage …      double-dragon-ii   （游戏：兼容执行路径 / 领域模型）
            \          /
            frontends（native / wasm）
```

## 两条实现路径：compatibility 与 domain

| | compatibility | domain |
|---|---|---|
| 回答 | 原程序在这台机器上如何执行 | 这个游戏的实体/规则/流程是什么 |
| 依赖机器模型 | 是（总线/周期/软开关/PPU 全要） | 否 |
| 正确性来源 | 与原程序逐帧差分 | 与 compatibility 层的**行为轨迹**差分（`specs/gamediff/`） |
| 归属 | `games/<title>` 的 ROM 与零 ROM 路径 | `games/<title>` 的领域模型 crate |

零 ROM 只是"运行时不读原镜像"，它**仍然是兼容执行**——别把 crate 里的
`-semantic` 读成"领域模型"。domain 层未拿到可复现 golden 之前不落规则（无 golden 不落地）。

## CPU 变体边界

2A03（NES）≠ NMOS 6502（Apple II）：十进制模式在 2A03 上是 no-op，中断与 BRK
细节也不同。当前 JS/Rust 都按 NMOS 口径写，差异点未逐条对照（PENDING，见
`machines/cpu/mos6502/README.md`）。变体机制**按需再抽**：等第二个真实差异证人出现再动，
不提前为抽象而泛化。

## 迁移纪律

1. **目录迁移与语义改动绝不同批**——搬迁批的 diff 必须只含路径与路径字面量。
2. **证据链完整性优先于目录整齐**——evidence/ 内部结构按现状渐进归类，
   历史台账/commit/doc 里的旧路径引用不改写（历史不可变），新引用用新路径。
3. 每阶段独立提交，前后各留一次完整门禁读数作为迁移证据。
4. 活跃线避让：搬迁提交落在目标线两次批次之间的空窗，且该线自己的 CI/门禁
   必须在搬迁后立即复跑。
