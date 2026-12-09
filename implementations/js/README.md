# JS 实现区

- `games/{doubledragon_js,sabotage_js,swashbuckler_js}/` ← P2 迁入（2026-12-09，
  原仓库根三目录整体搬迁；游戏内部结构与证据链未动，目录未改名）。
- `machines/shared/` ← 原 `platform/shared/`（跨游戏共享机器层，当前=单一真源
  mos6502.js；两游戏 workshop 内符号链接已重建指向此处）。

目标细分 runtime/、machines/{cpu,systems}/、tools/ 随后续内容渐进归位，不预先建空壳。
迁移批 diff 只含路径与路径字面量；迁后 dd/sabotage 双侧门禁读数复跑一致。
