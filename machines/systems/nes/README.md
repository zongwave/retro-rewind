# NES 平台规格

2C02 PPU / 2A03 APU+DMA+IRQ / MMC3 Mapper / joypad / 运行时真调色板 $3F00。
实现：JS `implementations/js/games/doubledragon_js/workshop/core/`（jsnes=裁判，
自研机=选手，machine_xcheck 抹 0xFF PRG 零 ROM 对拍）。Rust 侧 NES 机器层尚未开工
（等双截龙开 Rust 线时按 apple2-machine 的 trait 形状镜像建 `nes-machine`）。

CPU 口径：2A03 与 NMOS 6502 的变体差异（十进制模式、中断/BRK 细节）见
`../../cpu/mos6502/README.md`「变体边界」一节，当前记为 PENDING。
