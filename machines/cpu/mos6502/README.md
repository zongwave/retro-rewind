# MOS 6502 规格

单一真源实现：

- JS：`implementations/js/machines/cpu/mos6502/mos6502.js`
  （Klaus 6502 仿真全过，96,241,367 accesses；两个游戏的 workshop 各以符号链接指它，不分叉副本）
- Rust：`implementations/rust/crates/machine/mos6502-core/`（P4 从 apple2-core 抽出，总线无关）

规格要点（opcode 表、undoc 口径、BSC 分支时序）从实现注释提炼至此。

## 变体边界（勿把 6502 当成一颗通用 CPU）

NES 用的是 Ricoh **2A03**，不是 Apple II 的 NMOS 6502：2A03 砍掉了十进制模式
（SED/SED 后 ADC/SBC 仍按二进制算），中断与 BRK 的向量/时序细节也不同。因此
"一个通用 6502 模拟器同时覆盖两种机器"这个前提不成立——本仓当前两套实现都按
NMOS 口径写，**差异点尚未逐条对照**（PENDING）。若取证命中 SED/BCD 或复位/中断
时序路径，必须先按目标机口径复核，再扩覆盖面。

CPU 变体机制（比如给 CPU 核加一个 variant 开关）**按需再抽**：等到第二个真实差异
证人出现才动，不提前为抽象而泛化。
