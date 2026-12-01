# doubledragon_asm — 双截龙 II（NES）arcade-js 路线复刻

ROM → JS 逐指令转写 + 自研全机模拟器，以 jsnes v3 为 golden oracle 做逐指令/
逐帧/逐像素锁步对拍。目标：可玩、且每个已执行例程都有"与 oracle 无差错"的机器证据。

## 结构
- `core/cpu/mos6502.js` — NMOS 6502（jsnes 并行总线时序模型，Klaus 功能测试 PASS）。
  含 translated-block 快速路径（见 LEDGER）。
- `boards/dd2/` — memory(总线+DMA+joypad+中断两代采样)/video(2C02 per-dot)/
  mmc3/apu/machine 组装。
- `tools/machine_xcheck.js` — 与 oracle 逐帧锁步对拍（状态 + `--buf` 帧缓冲逐像素，
  `--tape` 输入带，`--translated` 启用翻译层）。
- `tools/tr_gen.js` — 从 da65 反汇编取"代码/数据边界+入口标签"，用真 ROM 字节自解码
  生成 `translated/blocks.json`（按物理 PRG 偏移键控的预解码指令块）。
- `tools/ledger.js` → `LEDGER.md` — 翻译台账 + 运行时命中证据。
- `translated/dyn_entries.json` — 运行时发现的块入口（`machine_xcheck --dump-entries`
  采集，回灌 `tr_gen.js` 再生成），把翻译执行覆盖从 ~85% 推到 99.9%。
- `tools/tr_render.js` → `translated/js/banks.gen.js` — 把翻译块渲染成**可读 JS 函数**
  （每条指令一行，带反汇编注释；语义在 `cpu.tr(op)`）。xcheck `--rendered` 让游戏
  直接由这些生成的函数驱动，仍与 oracle byte-exact。
- `play.html` + `dd2-bundle.js` — 浏览器可玩壳（`node tools/build_bundle.js` 重打包；
  在游戏根目录起静态服务器后打开 `/doubledragon_asm/play.html`）。
- `tapes/` — 输入带（脚本带 + 种子 fuzz 带）；`tools/make_tapes.js` 可再生成。

## 验收判据（全绿才算数）
```
node _tests/_klaus6502.js                              # accesses=96241367
node tools/apu_xcheck.js 3000                          # APU 镜像对拍
node tools/machine_xcheck.js 3000 --buf                # 空闲 boot→title
node tools/machine_xcheck.js 3600 --buf --tape tapes/tape_script.json
node tools/machine_xcheck.js 3600 --buf --tape tapes/tape_fuzz.json
node tools/machine_xcheck.js 20000 --buf --tape tapes/tape_long.json
node tools/machine_xcheck.js 20000 --buf --tape tapes/tape_fuzz_long.json
# 以上各加 --translated 再跑一遍：翻译块执行覆盖 99.9% 且仍 byte-exact
# 再加 --rendered：由 generated JS 函数(translated/js/banks.gen.js)驱动，仍 byte-exact
# 改核后重新采入口：跑长带加 --dump-entries，再 node tools/tr_gen.js 重生成
```

## 已知限制（如实记录）
- oracle 与真机并非同源：jsnes 若干语义与 NMOS 真机不同（例：ISB 实为 SBC 语义、
  0x6C JMP (ind) 按 abs 处理——见 SPEC 表 jmpi 项、reset 走通用 7 周期序列）。
  本项目以"与 oracle 无差错"为验收线；与真机的差异在 README 层面承认而非掩盖。
- LEDGER 未命中块（深层关卡/未到达分支）只有静态转写证据，无执行证据。
- 帧缓冲对拍为 RGB 数值逐字节相等；音频不做采样级对拍（APU 走寄存器/状态镜像）。
