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

## 迁移纪律

1. **目录迁移与语义改动绝不同批**——搬迁批的 diff 必须只含路径与路径字面量。
2. **证据链完整性优先于目录整齐**——evidence/ 内部结构按现状渐进归类，
   历史台账/commit/doc 里的旧路径引用不改写（历史不可变），新引用用新路径。
3. 每阶段独立提交，前后各留一次完整门禁读数作为迁移证据。
4. 活跃线避让：搬迁提交落在目标线两次批次之间的空窗，且该线自己的 CI/门禁
   必须在搬迁后立即复跑。
