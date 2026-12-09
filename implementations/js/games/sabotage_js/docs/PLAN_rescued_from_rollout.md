<!-- rescued from rollout 2026-12-03 UTC; session 01a23b52 died: goal-injection tool_call_id=null -> 400; plan text intact -->

先说明当前侦察结论，再给出分阶段计划。

**已确认的事实**
- 证据在 `/tmp/sabotage_zip/`：`Sabotage`（14,080 B）+ `Sabotage.dis65`（SourceGen 全量注释工程，CRC32=848128508），另有 `/tmp/sabotage_main.html` 注释清单。
- 镜像布局已从 hexdump 对上：文件 offset 0 → `$1D00`（768 B boot 桩），offset `0x300` → `$2000`（13,312 B 程序）；boot 桩把 `$2000-$5FFF` 搬到 `$4000-$7FFF` 后跳 `$4000`，把 `$2000-$3FFF` 让给 hi-res page1 显示。
- 硬件面极窄：仅 11 个 `$C0xx` 软开关（KBD/KBDSTRB/SPKR/BUTN0/PADDL0/PTRIG + 5 个显示开关），零 ROM/DOS/磁盘调用，XOR 绘制，行地址表 `$4D5E/$4E1E`。
- 现有可复用资产：`doubledragon_js/workshop/core/cpu/mos6502.js`（Klaus 通过）、`compile_prg.js`、`machine_xcheck.js`、`rom_image.js` 的架构范式。

**开发计划（B0–B8，每阶段独立可验收、可 push）**

- **B0 侦察定稿**：解析 `Sabotage.dis65`/HTML 清单，产出 `sabotage_js/docs/LAYOUT.md`（地址分区、207 标签、44 个 JSR 目标、11 软开关、实体数组、数据表区间）。把二进制映射与清单逐字节核对（`$4000↔0x300` 7839/7839 已验）。
- **B1 Golden 基线**：拉 apple2js（MIT，仅放 `workshop/vendor/`，gitignore），写 `workshop/tools/a2_boot.js`：RAM 预载 `$1D00` 桩 + `$2000` 程序，PC=`$1D00`，跑到 `$4000` 主循环；录基线轨迹（CPU regs、RAM、文本页、hi-res 页、SPKR 翻转计数、PADDL 读数）。产出 `evidence/baseline_trace.json` + 校验和。
- **B2 自研 Apple II+ 总线**：复用 6502 核，新写 `boards/sabotage/{memory,video,io,machine}.js`：48K RAM、文本洞区、hi-res page1、11 软开关、键盘带、PADDL 定时模型、SPKR 事件。与 apple2js 逐帧对拍至 0 diff（先比 CPU/RAM/屏幕字节，再比 SPKR/paddle）。
- **B3 编译层**：`compile_prg` 同构工具，把 ≈3,408 条指令编成 JS 函数 + 代码区间抹零表；`machine_xcheck --compiled` 抹零对拍全绿（证明运行时零 ROM）。
- **B4 长带与覆盖**：键盘带 + 脚本带 + 种子 fuzz，覆盖 直升机→轰炸→伞兵→破坏→自毁重开 全状态机，2 万帧级对拍；入口回灌把覆盖推到 ≥99%。
- **B5 语义模式层**：按清单命名域建 ≈10 域 70–90 例程（input/mainloop/gun/para/flier/bomb/shrapnel/score/sound/title；boot 桩不入层、CP 域整体删除入档），每例程一条 PROVEN 对拍证据入 LEDGER。
- **B6 数据抽取**：精灵（7 位移变体）、行地址表、音型表、文本串构建期从 14KB 镜像抽成 JS 表；交付页零镜像零 ROM；cyc 哨兵固化。
- **B7 可玩页**：artifact 伪彩色查表渲染，输出 `sabotage_js/index.html`；golden 侧始终比原始字节，不比解码色。
- **B8 卫生与交付**：无 `.dsk`/二进制镜像、无 McFadden 清单原文转载、MIT 依赖仅在 workshop；README/HANDOFF 更新；`ls-remote` 校验后 push。

**关键风险/决策点**
- CPU 访问序列：DD2 核的 dummy read 是按 jsnes 的，若 dummy 落到 `$C0xx` 会误触发软开关；B1/B2 要先确认 apple2js 的访问序列，必要时给 Apple II 做“干净”访问变体。
- PADDL/SPKR 时序：需与 apple2js 的周期模型对齐，否则摇杆角度/音效计数漂移；B2 单独做时序对拍。
- 镜像来源：优先 RAM 预载（无需原盘）；若日后拿到 Asimov 母盘再补真 boot 路径。

**立即下一步**：重试 apple2js 克隆（刚才网络超时），同时开始 B0 的清单解析。要我现在就按这个计划开工吗？