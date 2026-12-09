# implementations/js/machines/cpu/mos6502 — 跨游戏共享的 6502 CPU 核

这里放**多个游戏、多个语言实现都需要的同一份真源**。当前只有 6502 CPU 核：

```text
implementations/js/machines/cpu/mos6502/mos6502.js
```

`implementations/js/games/doubledragon_js/workshop/core/cpu/mos6502.js` 与
`implementations/js/games/sabotage_js/workshop/core/cpu/mos6502.js` 都是指向它的符号链接，
因此两边的 `require` 路径、工具里按路径读取源码的正则解析（SPEC 表、反汇编器）
全部保持原样，不需要改任何调用点。

## 纪律

- 改这个文件 = 同时改两个游戏。提交前必须两边门禁都绿：
  - Double Dragon：`node implementations/js/games/doubledragon_js/workshop/_tests/_klaus6502.js` +
    `node implementations/js/games/doubledragon_js/workshop/tools/machine_xcheck.js 30`
  - Sabotage：`SABOTAGE_BIN=... node implementations/js/games/sabotage_js/workshop/tools/a2_xcheck.js --frames 60`
  - 另加仓库级：`cargo test --workspace`（Rust 侧 mos6502-core 与 JS 侧无关，但同一纪律）
- 不要在这里放游戏知识（入口地址、内存布局、图形格式）。机器层保持通用；
  游戏适配在各自的 `workshop/boards/<game>/`。
- 共享的是**实现**（同一颗 6502），不是对拍证据。JS 与 Rust 之间只共享
  `specs/tape/TAPE.md` 定义的带/注入/golden 格式，两边模拟器核心仍各自独立。
- 等第三个 Apple II 游戏（swashbuckler）真正开工时，再把 vendor、HGR 渲染、
  键盘/paddle 带格式一并提升为 `platform/apple2/` kit；现在不提前抽只有单用户的抽象。
