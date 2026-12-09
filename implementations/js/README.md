# JS 实现区

- `games/{doubledragon_js,sabotage_js,swashbuckler_js}/` ← P2 迁入（2026-12-09，
  原仓库根三目录整体搬迁；游戏内部结构与证据链未动，目录未改名）。
- `machines/cpu/mos6502/` ← 原 `platform/shared/core/cpu/`（跨游戏共享的单一真源
  mos6502.js；两游戏 workshop 内符号链接指向此处）。6502 是 CPU 架构维度，
  不隶属 Apple II 也不隶属任何游戏，故按 cpu/<arch>/ 归位而非 systems/。

目标细分 runtime/、machines/{cpu,systems}/、tools/ 随后续内容渐进归位，不预先建空壳。
迁移批 diff 只含路径与路径字面量；迁后 dd/sabotage 双侧门禁读数复跑一致。
