# HANDOFF — doubledragon_asm（按 arcade-js 路线 ROM→JS 复刻双截龙 II）

## 当前状态（2026-12-01）
- **Gate 1 已过**：自研 NMOS 6502 核 `doubledragon_asm/core/cpu/mos6502.js` 通过 Klaus 官方功能测试全集
  （`node doubledragon_asm/_tests/_klaus6502.js` → `PASS cycles=121122952 accesses=84244442`）。
  固件 `_tests/6502_functional_test.bin/.lst`，判据：PC 滞留 $3469。
- 修 bug 记录（勿回退）：acc 移位 `this.a=F(this.a)`；SPEC 0x16/0x1E=asl,X/A、0x17/0x1F=slo、0x56/0x5E=lsr；
  ADC/SBC V=位7（`>>7`），BIT V=位6；十进制 adc V 用修正后结果按同式；zp,x/y store 双写第二写回写原值；
  TXS: SP←X；0x60=rts,m；branch 先 ea('r')；立即数禁二次 read。

## 参考与 oracle
- arcade-js 方法论精读在 /tmp/arcade-js-main（pixel gate：boot 窗口 byte-exact、游戏窗口单帧≤5%+re-converge、输入 tape、never lower the floor）。
- golden = jsnes v3（`doubledragon/jsnes.min.js` 经 vm 沙箱，勿调 reset()；`nes._ppu.buffer` Int32Array 61440、palColors/palTable）。ROM `doubledragon/doubledragon.nes`（mapper24）。
- jsnes 时序：每次 CPU read/write dotTarget+=3；我们自研 PPU 按同契约对齐。
- 反汇编资产：`_tools/dd2-1to1/asm/bank0-7.asm` 全 8 bank。

## 下一步（未开工）
1. `boards/dd2/mmc3.js`：$8000-9FFF cmd、$A000/$B000 PRG、$C000 bank sel+A12、$C001 reload、$C003/$C004/$C005 IRQ、4 屏镜像。
2. `boards/dd2/video.js`：2C02 per-dot（nametable 镜像/attr/CHR latch/8x16 精灵/sprite0+overflow/vblank NMI 延迟 1 扫描线）；OAM DMA 513-514；PAL 表从 jsnes 导出对齐。
3. `boards/dd2/memory.js`+`machine.js`+`io.js`：总线每访问 tick PPU+3dot、joypad strobe、tape、frame-step。RAM 上电 0xFF+每2KB块 +8/+9/+10/+15=F7/EF/DF/BF（仿 jsnes）。
4. `tools/capture_golden.js`（jsnes 录帧 zlib→frames.bin+meta）、`tools/run_machine.js`、`tools/framediff.js`（byte-exact+bbox；EMPTY=INCOMPLETE）。
5. `tapes/boot_idle.json`（idle ~900 帧）→ Gate 2 boot framediff 迭代（预期要按 jsnes 各寻址 read() 次数微调总线访问数，dist 非压缩 jsnes 可比对）。
6. 之后 LEDGER.md 逐 routine 翻译 + idiomatic 层推进到可玩。每步 commit；README 如实写 oracle 非同源限制。

## 环境
- aarch64 node v22；无头浏览器 `_tools/headless`（puppeteer，EXE=/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome）；hub 8090。
- 未提交：`doubledragon_js/PIXEL_STATUS.md` 有一版重写（用户同意保持未提交现状）。
