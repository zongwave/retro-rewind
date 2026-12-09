# implementations/ — 实现代码（按语言分区）

语言是实现载体：各语言自带运行时适配、构建工具与前端。
**同一游戏允许多条实现路径并存**（原程序兼容执行 / 零 ROM 重建 / 领域模型 /
native / wasm / web 前端），互不充当对方目录归属。

- `js/`  ← P2/P6 已落：三游戏目录在 `js/games/`；共享 CPU 核在
  `js/machines/cpu/mos6502/`（单一真源 mos6502.js，两游戏符号链接不分叉）
- `rust/` ← P3 迁入、P7 分组：`implementations/rust/` cargo workspace，
  crates 按 machine/games/frontends/testing 物理分组（crate 名不动）

跨语言只共享 `specs/` 契约与夹具；实现不共享（oracle 独立性，见 ADR-005）。
