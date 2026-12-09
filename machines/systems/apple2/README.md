# Apple II 平台规格

总线/HGR/软盘(DOS 3.3)/paddle/键盘/音频($C030 toggle)。
实现：JS `implementations/js/games/sabotage_js/workshop/`（apple2js vendor=裁判）
+ Rust `crates/machine/apple2-machine`（选手，CPU 核在 `crates/machine/mos6502-core`）。
