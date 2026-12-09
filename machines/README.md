# machines/ — 硬件规格与平台定义

6502 不属于任何游戏或机器；Apple II / NES 是 CPU+总线+显示+音频+输入的部件组合。
本目录放**规格与文档**（spec/），实现代码在 `implementations/<lang>/machines/`。

- `cpu/mos6502/` —— 指令语义、寻址模式、时序、undocumented opcode 口径
- `systems/apple2/`、`systems/nes/` —— 总线/PPU/APU/Mapper/磁盘控制器规格
- `formats/` —— ROM/PO/DOS 3.3 镜像等格式说明

**现状**：规格知识散在实现注释与 docs/ 中；此处按渐进补录，不急迁。
