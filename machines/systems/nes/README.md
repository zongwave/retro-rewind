# NES 平台规格

2C02 PPU / 2A03 APU+DMA+IRQ / MMC3 Mapper / joypad / 运行时真调色板 $3F00。
实现：JS `doubledragon_js/workshop/core/`（jsnes=裁判，自研机=选手，
machine_xcheck 抹 0xFF PRG 零 ROM 对拍）。
