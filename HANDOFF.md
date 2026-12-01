# HANDOFF — doubledragon_asm（arcade-js 路线：ROM→JS 逐指令复刻双截龙 II + jsnes 逐帧对拍）

## 任务与用户偏好
- 工作区 `/home/ft/wzong/workspace/src/games`，任务目录 `doubledragon_asm/`。goal(active)：
  "完成 双截龙 的 js 复刻，验证无差错"。用户中文交流；诚实验收（PARTIAL≠PASS）；
  每步 git commit（中文 message）；到自然断点更新本文件（≤8K token）。
- 方法论（arcade-js 路线）：自研 NES 全机与 golden oracle（jsnes v3，非压缩
  `src/_tools/headless/node_modules/jsnes/dist/jsnes.js`，用 tools 里的 `loadJsnes()` 加载，
  UMD 直接 require 会得到空对象）逐帧/逐像素锁步对拍；之后做逐 routine 翻译层（LEDGER）。
  旧 `doubledragon_js` 已被否定，勿参考。
- ROM `games/doubledragon/doubledragon.nes`：mapper4(MMC3)、PRG 8×16K、CHR 32×4K、
  初始镜像 VERTICAL（header bit0=1）。反汇编资产 `src/_tools/dd2-1to1/asm/bank0-7.asm`。

## 已完成并 commit（全部 PASS）
- `7dcf35f` Gate1：自研 NMOS 6502 `core/cpu/mos6502.js` 过 Klaus 全集
  （`node _tests/_klaus6502.js` → accesses=96241367 基准；jsnes 并行总线模型下）。
- `7fc29ec`/`b7e7a19` PPU(`boards/dd2/video.js` per-dot)+MMC3(`mmc3.js` bank 拷贝语义)+
  APU(`boards/dd2/apu.js` 帧计数器/IRQ 三段置位延迟清/length 时序/DMC 全特征)；
  `tools/apu_xcheck.js 3000`、`tools/apu_fuzz.js` PASS。
- `e031ada` **整机组装+锁步对拍**：`boards/dd2/memory.js`（总线+RDY/DMA 引擎：halt/dummy/
  对齐/get-偶周期读/$2004 写/寄存器冲突/aborted-DMC 消失；joypad OUT0 锁相；中断两代采样
  needNmi/runIrq+prev 代、每周期 `_endCycle` 采样→RTI 清 I 立即生效自然成立；irqFlags
  1=mapper/2=frame/4=DMC）+ `boards/dd2/machine.js`（组装+iNES+frame() 把指令与尾随中断
  序列捆绑同一调用，对齐 oracle emulate()）。关键语义修正：
  ① B 影子位——jsnes `setStatus` 无调用方，PLP/RTI 走 `setStatusFromStack` **忽略位4/5**，
  cpu 加 `setFlagsFromStack`；push 侧 `(st&0xcf)|(isBrk?0x30:0x20)`；
  ② 帧边界在 _startVBlank(241.1) 而非 line0；③ reset 前置 2 dummy fetch。
  `tools/machine_xcheck.js`：逐帧 cycles 增量/pc/sp/regs/status/irq/ramhash/ppu v/line/odd
  + `--buf` 帧缓冲逐像素。**boot→title 3000 帧 byte-exact（diff px 0）**。
- `009a138` 输入带对拍：`--tape` 帧首置键（oracle buttonDown/Up，我方 bus.setButtons，
  位序 bit0=A,1=B,2=Sel,3=Start,4=Up,5=Down,6=Left,7=Right）；`tools/make_tapes.js` 生成
  `tapes/tape_script.json`（1300 起按 Start 进菜单开局→右移拳脚跳）与 `tape_fuzz.json`
  （mulberry32 种子 0xC0FFEE）各 3600 帧，两带 3600 帧 **byte-exact PASS**；带/无带 RAM
  分歧在 frame 1301（Start 被接受）→输入路径覆盖到开局后可玩状态。
- 决策：原计划的 capture_golden/tapes-frames.bin/run_machine/framediff 离线金样链路被
  **在线锁步 xcheck 取代**（oracle 已 vendored 在仓库内，可复现），不再单独建。

## 判读基准
- oracle 每帧 cycles 抖动 29772-29790（指令边界），PPU vblank 事件双方同周期；
  xcheck 只比每帧 cycles 增量。双端指令 trace 工具 `/tmp/tracecmp2.js`（一条 emulate 记录
  可能含中断序列，分组差异是伪影）。
- 环境：aarch64 node v22；`rm` 禁用。

## 下一步（未开工）
1. **LEDGER.md + 逐 routine 翻译层**（arcade-js 核心交付）：从 `bank0-7.asm` 逐例转写为
   带地址注释的 JS（每例一个函数、寄存器/内存语义 1:1），以"翻译件插回机器后与 oracle
   继续 byte-exact"为例例验收；ledger 记录 地址↔函数↔状态↔验收。
2. idiomatic 可玩层（在 1 全部绿灯后按需）；README 记录 oracle 非同源限制
   （如 jsnes ISB 实为 SBC 语义、Klaus 基准 access 数随总线模型变化）。
3. 保持：任何机器核改动后必须复跑 Klaus + apu_xcheck 3000 + machine_xcheck 3000 --buf
   + 两 tape 3600 --buf（全套 ~2 分钟）。

## 未提交
- `doubledragon_js/PIXEL_STATUS.md` 有一版重写（用户同意保持不提交）。
