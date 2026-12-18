# P5b141 — boot-clean 正修：p137 家族跨 boot 中毒实测定量修复；钩档行为保持证人＋TICK_AXIS 三行窗干净复现

## 0 批次定位
- P5b140 §1 登记 p137 家族跨 boot 中毒（compiled 表 `M=require(genPath)` module-cache 跨 Machine 共享＋自家 wrapper 无 `__idioShell` ⇒ boot2 `applyIdioms` 把 wrapper 当"原件"收进 mod.gen＝machine.js:133-140 的 12-05 同型事故），当时只给了 `--nohook` 绕行档。
- 本件＝正修 fork `tools/p141_bootclean_writer.js`（p140 一字未动）：
  - **leg1**：boot() 在 new Machine 之前 `require(genPath)` 取回同一缓存表，把 MYW 认识的自家 wrapper 逐格剥回 CLEANF 原件（发 `bootclean` 事件记 n）⇒ boot2 的 applyIdioms 见表如"本工具没来过"，从真原件正常装载。
  - **leg2**：hook() 见非自家壳的 orig 无条件刷新 CLEANF（boot2 applyIdioms 装入新一批 idiom fn，旧 CLEANF＝boot1 代际，不刷新则 REHOOK 剥回陈旧引用）。
- 零规则：R-MOVE-2/3 不命名、`Game::tick()` 不接；rust/specs/tapes/idiom/machines 零触碰；旧 evidence/量具零改动。

## 1 行为保持证人（决定性）
同一带、同一窗，钩档（p141）vs 无钩档（p140 --nohook）：
| 带 | Wc1 多重集 | frame 列 $c1 |
|---|---|---|
| advL2 50000f | 13/13 逐笔相等 | 50000/50000 零失配 |
| boss 60000f | 17/17 逐笔相等 | 60000/60000 零失配 |
| l12 100000f（boots=3） | 33/33 逐笔相等 | 100000/100000 零失配 |
⇒ 钩本身对机器行为零侵入；钩档读数与无钩重放同权威。
- 旧钩档（p137 家族）在 advL2 f29385（boot2+5881f）起 ph$8370 自环冻结（P5b140 §1 在案）；p141 同带全窗通过：boots=2、bootclean n=138@f23504、全窗 NEG 见 §3。

## 2 TICK_AXIS_RING_WITHOUT_CHAIN 三行窗干净复现（P5b140 §6 警告解除）
| 窗口 | ring | chain | scan | enter | K | 来源 |
|---|---|---|---|---|---|---|
| advL2 [23504,26000) | 115 | 0 | 805 | 115 | 0 | p141 钩档全窗 |
| L06 [26099,27000) | 115 | 0 | 805 | 115 | 0 | p141 钩档 [25900,27400) |
| l12 [48584,50000) | 115 | 0 | 805 | 115 | 0 | p141 钩档全窗（bootclean×2：n=138@f48584/f82110） |
- 对照健康窗：advL2 boot1 尾 [22000,23504) ring=chain=752（1:1）、scan=7×ring、chain×7==scan==5264 精确等式；l12 boot1 尾 [47000,48584) ring=792/scan=5544（scan=7×ring）/chain=796（含跨窗边界，1:1 在本窗不必成立） ⇒ 环-链节拍正常；「ring-without-chain」＝boot→title 段专属形态（同窗 scan 仍 7×ring ⇒ 7× 只在扫描侧成立，与领域线 P5c77 ① 同口径）。
- L06 两侧窗 [25900,26099)／[27000,27400)：ring=chain=scan=0（ring 于 reset 重启后才跑）⇒ 115/0/805 非选窗运气。boss boot2 标题窗 [34214,34700) 亦 115/0/805 同形（第四证人）。
- 旧 p137 中毒冻结点在 advL2 boot2+5881f＝三行窗之后 ⇒ 领域线引用值未被中毒机器污染；P5b140 ③ 的"可能坐在坏机器上"警告**解除**，无需重跑；日后带钩复核直接用 p141。
- advL2 钩档 H59=13／H47=13 同窗共存（动态入口口径）；fuzz 59→47 跳板 1:1:1 见 P5b140 通报 ④（静态集合口径与动态入口口径分开口径）。

## 3 NEG 说明（advL2 15／boss 15／l12 48 条＝非新现象）
- 7×boot 条 ph$1fd7d＝每 boot memset 扫过 $0316.. 区（p5b137 §3 七笔同款；advL2/boss 2 boot＝14，l12 3 boot＝21）。
- advL2 1 条 f12853 ph$1048d＝`A9 00 9D 16 03`（LDA #$00; STA $0316,x，x=2，$07→$00）：paramlife_static.js siteByPh 在册表**外**的 $0316 置零站（原 18 站表＝运动 handler 窗口口径，此站在其外）⇒ 登记为在册表覆盖缺口；不动 R-PARAM-1 的站数口径（19 站表引用以 P5b104 为准）。boss 15 条同构（7×2＋1 条同站）。
- l12 另 27 条 pred_mismatch 全在 ph$9959 `LSR $0316,x`（SELF_OP）：每条的同(帧,槽)都存在 post==pred 的配对 ok 笔（27/27 全配对）＝RMW 双笔口径下首笔同值回写被判失配（机制与领域线 P5c77 ① "$E0 流 RMW 多数/总线写口径含同值写" 同族）；配对第二笔 27 条＝l12 带非零 LSR 真折半计数，余 928 笔 W 事件＝0→0 折半与首回写混合（"逐帧衰减"旧修正口径不变）。

## 4 命令（输出 /tmp，非入库件）
```bash
node tools/p141_bootclean_writer.js --resetok 1 --tape tapes/tape_advL2.json --frames 50000 --win 0-50000 --json /tmp/c141_advL2.jsonl
node tools/p141_bootclean_writer.js --resetok 1 --tape evidence/p5b113_tape_bossinj_s3.json --frames 60000 --win 0-60000 --json /tmp/c141_boss.jsonl
node tools/p141_bootclean_writer.js --resetok 1 --tape tapes/tape_L06.json --frames 27400 --win 25900-27400 --json /tmp/c141_L06.jsonl
node tools/p141_bootclean_writer.js --resetok 1 --tape tapes/tape_play_l12.json --frames 100000 --win 0-100000 --json /tmp/c141_l12.jsonl
```

## 5 遗留
- p137/p138/p139 旧件不改（家风）；用户切 p141 或 --nohook。`__idioShell` 正标（idiom 侧打标记＋machine.js 取 `__idioOrig`）在 idiom/machines 写域＝上游待办，本批只在我量具侧断腿。
- p96 ra/ra1/key＋meta.counts、play1 X95 欠账照挂低优先。
