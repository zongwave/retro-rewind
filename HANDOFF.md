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

## 已完成：翻译层 step-1（`44c370f`）
- `tools/tr_gen.js`：da65 asm 仅供代码/数据边界+入口标签，块内容由**真 ROM 字节自解码**
  （bus 语义构造性保真）→ `translated/blocks.json`（物理 PRG 偏移键控，3974 块/12092 指令；
  bank7 asm 基址是 $C000 不是 $8000）。
- CPU `runBlock` 快速路径：逐指令 fetch 校验 opcode；在 pendingIrq/pendingNmi/帧结束/
  crashed/块尾停下——与解释器同粒度，中断时序不变。machine.enableTranslated；
  xcheck `--translated`；脚本带 **97.2%** 指令走翻译路径仍 byte-exact（fuzz 77.3%）。
- `LEDGER.md`（tools/ledger.js 生成）：3600 帧脚本带命中 342/3974 块（集中在 bank5/7；
  bank0/1/3/4/6 是未到达的关卡代码，零命中=仅静态转写）。README.md 记验收判据与
  oracle 非同源限制（jsnes ISB=SBC 语义、0x6C jmpi 按 abs、reset 7 周期通用序列）。

## 已完成：翻译层 step-2 + 可玩壳（`d5925ef`，前一步 `609b73d`）
- 运行时入口回灌：xcheck `--dump-entries` 采集解释器落入的物理入口（6177 个）→
  tr_gen 重生成 → 块 10121/静态 21901 指令；5 条验收带（idle3000、script/fuzz3600、
  long/fuzz_long20000）翻译执行覆盖均 **99.9%** 且逐帧+帧缓冲 byte-exact。
- `tools/tr_render.js` → `translated/js/banks.gen.js`：10121 个**可读 JS 函数**
  （每指令一行+反汇编注释），语义在 `cpu.tr(op)`（注意：不能叫 x，被 X 寄存器
  实例字段遮蔽——已踩坑）。machine.enableTranslated({rendered}) + xcheck `--rendered`：
  生成的函数直接驱动游戏，5 组对拍全绿；Klaus 复验 PASS。
- `play.html`+`dd2-bundle.js`+`tools/build_bundle.js`：浏览器可玩壳（canvas、键盘、
  60FPS），headless 截图确认标题页渲染；hub 已挂卡片。
- LEDGER.md：长带命中 6604/10121 块；bank0/1/3 零命中（深层关卡未到达）。

## 下一步
1. **更深关卡覆盖**：过关导向输入带（或分段带：从不同游戏进度点起跑）打到
   bank0/1/3；每新带 = dump-entries → tr_gen → tr_render → 全套 xcheck。
2. tr% 从 99.9→~100%：对新带再迭代一轮入口回灌（收敛很快）。
3. 生成函数的进一步人工化（变量命名、routine 分组注释）——纯文档质量，按需。
4. idiomatic 可玩层（全绿后按需）。
5. 每次核改动后的固定回归：Klaus + apu_xcheck 3000 + 5 条 machine_xcheck
   （各 ×3 模式：裸/ --translated / --rendered；全套 ~12 分钟）。

## 环境补充
- 静态服务器跑可玩壳：games 根目录 `python3 -m http.server` → `/doubledragon_asm/play.html`；
  headless 板测脚本范式见 /tmp/playcheck.js（puppeteer+playwright chromium arm64）。
- tr_gen/ledger 跑完不要 cat meta.json（45K token 刷屏教训）。
