# P47 kill-run 字节级对拍（2026-12-17）—— 真机完整实战（击杀/死亡/换回合）JS 全等复现

## 结果（p47_cmp6_out.txt，可复跑）
- **字段域**（blit 现场 11 字段）：`1648/1648` 全等，0 差值项。
- **页面域**（$0A8F 入口双页快照 vs golden b1/b2 raw）：`1646/1646`，**b1 坏=0，b2 坏=0（双页各自 8192B 全等）**。
- **tick 域**（$0C16 迭代末态）：`gd[i]↔js[i-1-0]` `1040/1040` 全等（无滞后）。

## 口径（P47 四轮归因后的终态，详见 js/game.js 注记与 HANDOFF §39）
1. **捕获语义**：真机 blit 采样在 $0A8F 第一条指令（`$0B43` 钳位之前）⇒ JS 在 r0A8F 入口拍
   `w.pageSnap={i,p1,p2,fld}`（`w.snapPages=1` 开启）；绘制在钳位后。无滞后。
2. **键喂**（capture_kill3.ts 定版）：每命中 `$0C16` 注一个 tape 键；probe_cadence.ts 实证
   idle 下 $0C16==$0A8F==$4E+1=79K cycles，走格子迭代跨 3~4 blit。
   `$0303` 阻塞期两侧都不消费带子。JS 侧带子耗尽后续喂 `""` 直至追平 gd 迭代数（原机 TAIL 空闲段）。
3. **双页真缓冲**：renderHires 维护 h.p1/h.p2（奇偶调用各画一页），onFrame 内调用驱动 parity。
4. **显示条带**：$19AA 分数（行160..167，c14..18，5 位补零，'0'=斜杠字形）+ $1A48 命数（c34）
   在 blit 间隔对**已有双页** STORE（putStripes/refreshDisplay），非手绘——字形表=ROM $1F00 原字节。

## 素材链
- `gen_tape.js` → `/tmp/p47_tape.json`（botRun(42) 裁 boot/title，240 键）。
- `capture_kill.ts` → `capture_kill2.ts` → **`capture_kill3.ts`（定版）**：golden 采集演进史（键喂口径三轮勘误）。
- golden 产物（/tmp，不入库）：`p47e_kill.json`（1649 blit 字段）+ `p47e_kill.ticks.json`（1041 拍）
  + `p47e_kill.b1_f{0..1648}.bin` / `b2_f*.bin`（1649×2×8192B）。
- 复跑采集（**~13 分钟，别轻易重跑**）：
  `node ../../../../../machines/apple2-golden/build-run.js capture_kill3.ts --frames 240 --out /tmp/p47e_kill --dsk /tmp/swashld/Swashbuckler_crack.dsk --tape /tmp/p47_tape.json`
- 复跑对拍：`node p47_cmp6.js`（FRAMES/GOLD 可覆）；输出快照 `p47_cmp6_out.txt`。
- **复跑口径勘正（P48b）**：本目录 golden 当时靠墙钟收尾（`onI return true` 传播失效，`--tail` 从未生效，
  1041=840s÷0.81s）；capture_kill3 已修（stopReq+park 停止），今日复跑需 `--tail 801` 且可能因 park 提前收尾，
  产物不必等于本 golden——**以 /tmp/p47e_kill* 指纹为准，勿因复跑差异重锤既有结论**。

## 输入指纹（/tmp 产物完好性自检）
```
94f805bb11f16a0f3aae78f89c1642002622ecfd779e66f60c5ff8ec79561239  /tmp/p47e_kill.json
e2265abeb8438ad7ed8fadca523f05d928022ab8e7b9239c4cf3f7001d06bc87  /tmp/p47e_kill.ticks.json
71d6d4290f593c514a9603c3f5ad567a8b58625990a821afefafd8f7c79b946c  /tmp/p47_tape.json
852198e466ab6e8afbcc75c3e0a54362e3b0bf26a00d152926fa14f303719c55  /tmp/swashld/Swashbuckler_crack.dsk
```

## 已知边界（诚实登记）
- blit#0/#1 页面未覆盖：JS 侧无双页历史（原机此刻是 attract 残留页），字段域覆盖。
- blit#1648 未覆盖：带尾比 gd 少一拍（harness 停止条件在 JS 第 1040 迭代，gd 第 1041 迭代无键无字段差）。
- **本 run K5 max=2 / D5 max=1**：r1A78 k≥5 级联支在 golden 未触发，其尾 `jsr $0B43`（$1AB6→$1ABC）为
  **仅反汇编实证**分支；flowsim 6c 断言已按此勘正（$24/$20 → $1E）。
- 本 run 未覆盖的已知改动面：k<5 双开默认边位（gd#122 实证过，见 HANDOFF §39 根因 C）。
