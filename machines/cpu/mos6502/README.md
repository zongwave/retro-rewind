# MOS 6502 规格

单一真源实现：JS `implementations/js/machines/shared/core/cpu/mos6502.js`（Klaus 6502 仿真全过，
96,241,367 accesses）；Rust `apple2-core` cpu.rs（P4 拆出 mos6502-core）。
规格要点（opcode 表、undoc 口径、BSC 分支时序）从实现注释提炼至此。
