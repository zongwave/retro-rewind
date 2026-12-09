# implementations/ — 实现代码（按语言分区）

语言是实现载体：各语言自带运行时适配、构建工具与前端。
**同一游戏允许多条实现路径并存**（原程序兼容执行 / 零 ROM 重建 / 领域模型 /
native / wasm / web 前端），互不充当对方目录归属。

- `js/`  ← P2 迁入：`doubledragon_js/`、`sabotage_js/`、`swashbuckler_js/` → `js/games/`；
  `platform/shared/core/cpu/mos6502.js` → `js/machines/cpu/`
- `rust/` ← P3 迁入：现 `rust/` cargo workspace（crate 名不动）

跨语言只共享 `specs/` 契约与夹具；实现不共享（oracle 独立性，见 ADR-005）。
