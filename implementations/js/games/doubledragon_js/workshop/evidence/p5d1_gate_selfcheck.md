# P5d1 闸门自检电池读数（schema dd2-p5d1/v1）

本件全部数字由脚本从 `evidence/p5d1_gate_selfcheck.json`（`tools/gate_selfcheck.js --json` 的直接产物）与 `run_gates.js` 的 stdout 日志转录 ⇒ 手抄件；字节来源以 `p5d1_gate_selfcheck_checksums.txt` 的 `tool:`/`run:` 行钉住。

电池总分：cells=18 基线=3／catch=8／blind-registered=7／BAD=0（带子长度 mx=604f／apu=600f／cd=150f；注入帧：mx/apu=600，cd=100）

## 一、六处假绿与钉住它的格（缺陷→格号的映射是手写判读，格号读数来自 json）

| 缺陷 | 旧行为 | 钉住它的格 |
|---|---|---|
| `D1` | machine_xcheck：`MACHINE XCHECK FAIL` 仍退 rc=0 | X1（回植）／S1（新腿 catch） |
| `D2` | machine_xcheck：帧缓冲 diff 只打印不判红 | P4（回植）／P3（新腿 catch） |
| `D3` | machine_xcheck：像素只比最后一帧（README 却宣称逐帧逐像素＝overclaim） | P2（旧口径登记）／P1（逐帧新腿 catch） |
| `D4` | machine_xcheck：单侧崩溃只打印后 break，`fails` 仍 0 ⇒ 末行照样 PASS | S3（回植）／S2（新腿 catch） |
| `D5` | apu_xcheck：打印 `XCHECK FAIL` 但退 0 | A2（回植）／A1（新腿 catch） |
| `D6` | compile_diff：报完分歧／抛错直接 return ⇒ 恒退 0 | D3（回植）／D1＋D2（新腿 catch） |

## 二、18 格逐格读数（json 转录）

| 格 | 类 | 闸门 | 注入 | 回植缺陷 | 参数 | 期望 rc | 实得 rc | ok | 关键输出（截两行） |
|---|---|---|---|---|---|---|---|---|---|
| `BASE` | 基线 | `mx` | none | — | `--buf --buf-every 1` | 0 ＋文本 `MACHINE XCHECK PASS` | 0 | ✅ | frame buffer diff px: 0 max packed delta: 0<br>MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f + 终检, buf checks=605) |
| `S1` | catch | `mx` | ram | — | `--buf --buf-every 1` | 1 | 1 | ✅ | MACHINE XCHECK FAIL |
| `S2` | catch | `mx` | none | `crashOurs` | `--buf --buf-every 1` | 1 | 1 | ✅ | MACHINE XCHECK FAIL |
| `S3` | blind | `mx` | none | `crashOurs`, `nocrashcount` | `--buf --buf-every 1` | 0 ＋文本 `XCHECK PASS` | 0 | ✅ | frame buffer diff px: 0 max packed delta: 0<br>MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f + 终检, buf checks=601) |
| `P1` | catch | `mx` | ppuTransient | — | `--buf --buf-every 1` | 1 | 1 | ✅ | frame 600: FRAMEBUFFER diff px 8099 (max packed delta 16742785) —— 状态同帧相等 ⇒ 纯像素分叉<br>MACHINE XCHECK FAIL |
| `P2` | blind | `mx` | ppuTransient | — | `--buf` | 0 ＋文本 `MACHINE XCHECK PASS` | 0 | ✅ | frame buffer diff px: 0 max packed delta: 0<br>MACHINE XCHECK PASS (level: state + 终检, buf checks=1) |
| `P3` | catch | `mx` | ppuPersist | — | `--buf` | 1 | 1 | ✅ | frame buffer MISMATCH ⇒ 判红（旧版只打印不判：画面分叉照样 PASS，已修）<br>MACHINE XCHECK FAIL |
| `P4` | blind | `mx` | ppuPersist | `nojudge` | `--buf` | 0 ＋文本 `MACHINE XCHECK PASS` | 0 | ✅ | frame buffer MISMATCH ⇒ 判红（旧版只打印不判：画面分叉照样 PASS，已修）<br>MACHINE XCHECK PASS (level: state + 终检, buf checks=1) |
| `X1` | blind | `mx` | ram | `noexit` | `--buf --buf-every 1` | 0 ＋文本 `MACHINE XCHECK FAIL` | 0 | ✅ | MACHINE XCHECK FAIL |
| `X2` | blind | `mx` | ppuPersist | `nojudge`, `noexit` | `--buf` | 0 ＋文本 `XCHECK PASS` | 0 | ✅ | frame buffer MISMATCH ⇒ 判红（旧版只打印不判：画面分叉照样 PASS，已修）<br>MACHINE XCHECK PASS (level: state + 终检, buf checks=1) |
| `C1` | catch | `mx` | ppuTransient | — | `--compiled --buf --buf-every 1` | 1 | 1 | ✅ | frame 600: FRAMEBUFFER diff px 8099 (max packed delta 16742785) —— 状态同帧相等 ⇒ 纯像素分叉<br>MACHINE XCHECK FAIL |
| `A1` | catch | `apu` | none | `apu_perturb` | `—` | 1 ＋文本 `XCHECK FAIL` | 1 | ✅ | XCHECK FAIL |
| `A2` | blind | `apu` | none | `apu_perturb`, `apu_norc` | `—` | 0 ＋文本 `XCHECK FAIL` | 0 | ✅ | XCHECK FAIL |
| `A0` | 基线 | `apu` | none | — | `—` | 0 ＋文本 `XCHECK PASS` | 0 | ✅ | XCHECK PASS |
| `D1` | catch | `cd` | none | `cd_forcediv` | `—` | 1 ＋文本 `条指令起分歧` | 1 | ✅ | frame 0: 第 -1 条指令起分歧（A 累计 8510 条 / B 累计 8510 条） |
| `D2` | catch | `cd` | none | `cd_forcecrash` | `—` | 1 ＋文本 `抛错` | 1 | ✅ | B frame100 抛错: gate_selfcheck: 强制抛错 |
| `D3` | blind | `cd` | none | `cd_forcediv`, `cd_norc` | `—` | 0 ＋文本 `条指令起分歧` | 0 | ✅ | frame 0: 第 -1 条指令起分歧（A 累计 8510 条 / B 累计 8510 条） |
| `D0` | 基线 | `cd` | none | — | `—` | 0 ＋文本 `无分歧` | 0 | ✅ | frames=150 无分歧（对齐指令数一致） |

两类期望缺一不可：`catch`＝注入真分叉必判红退 1（证明修好了）；`blind`＝把对应缺陷按原文回植必漏放（证明这格不是空断言，并登记旧口径盲区）；`基线`＝无注入必须绿（证明注入器自己没把带子打断）。

## 三、像素腿不是状态腿冗余位的实证（`P1` 格）

单侧 `ppuTransient` 注入（32 枚 nametable 字节＋7 枚调色板，第 601 帧复原）在 pc/sp/a/x/y/st/irq/cycles/ramhash/v/line/odd **全等的同一帧**（第 600 帧）上量到 **8099 px** 分叉（max packed delta 16742785）；同一枚注入在旧口径（`--buf`＝只比末帧）下＝`P2` 格，读出 PASS。机理＝状态侧 ram 哈希只采 `$0000..$07FF` 每 7 字节一枚，不覆盖 VRAM／调色板／OAM／属性表。

## 四、强化口径 13 条闸门（`tools/run_gates.js`，`--buf-every 1`）

| # | 条目 | 用时 | 判定 | `buf checks` | 终检帧缓冲 |
|---|---|---|---|---|---|
| 1 | `klaus6502` | 10s | rc=0 判据齐 | — | 无像素腿 |
| 2 | `apu 3000` | 6s | rc=0 判据齐 | — | 无像素腿 |
| 3 | `idle boot->title 3000` | 27s | rc=0 判据齐 | 3001 | 0 px（delta 0） |
| 4 | `script 3600` | 33s | rc=0 判据齐 | 3601 | 0 px（delta 0） |
| 5 | `fuzz 3600` | 36s | rc=0 判据齐 | 3601 | 0 px（delta 0） |
| 6 | `compile_diff 600` | 15s | rc=0 判据齐 | — | 无像素腿 |
| 7 | `compiled 3000` | 23s | rc=0 判据齐 | 3001 | 摘要行未截 px（驱动仍核过终检＝0） |
| 8 | `compiled script 3600` | 28s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |
| 9 | `compiled fuzz 3600` | 35s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |
| 10 | `long 20000` | 198s | rc=0 判据齐 | 20001 | 0 px（delta 0） |
| 11 | `fuzz_long 20000` | 191s | rc=0 判据齐 | 20001 | 0 px（delta 0） |
| 12 | `compiled long 20000` | 178s | rc=0 判据齐 | 20001 | 摘要行未截 px（驱动仍核过终检＝0） |
| 13 | `compiled fuzz_long 20000` | 169s | rc=0 判据齐 | 20001 | 摘要行未截 px（驱动仍核过终检＝0） |

汇总行（日志原文）：`GATES: 13/13 OK  (口径: 逐帧像素 every 1f + 终检)`

逐条核两件事：rc＝0 **且** stdout 有该条 PASS 行；带像素腿的条目再核 `buf checks`＝帧数＋1（少一枚＝逐帧腿没跑满＝红）与 stdout 的终检 `frame buffer diff px: 0`（这条判据由驱动在整段 stdout 上核；本表只转录驱动打印的末两行摘要 ⇒ 编译层条目的 px 读数没落进摘要，标成「摘要行未截」而非 0）。

## 五、`--translated` 翻译层口径（短带，`--skip-long`）

| # | 条目 | 用时 | 判定 | `buf checks` | 终检帧缓冲 |
|---|---|---|---|---|---|
| 1 | `klaus6502` | 10s | rc=0 判据齐 | — | 无像素腿 |
| 2 | `apu 3000` | 6s | rc=0 判据齐 | — | 无像素腿 |
| 3 | `idle boot->title 3000` | 26s | rc=0 判据齐 | 3001 | 摘要行未截 px（驱动仍核过终检＝0） |
| 4 | `script 3600` | 32s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |
| 5 | `fuzz 3600` | 37s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |
| 6 | `compile_diff 600` | 15s | rc=0 判据齐 | — | 无像素腿 |
| 7 | `compiled 3000` | 23s | rc=0 判据齐 | 3001 | 摘要行未截 px（驱动仍核过终检＝0） |
| 8 | `compiled script 3600` | 27s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |
| 9 | `compiled fuzz 3600` | 38s | rc=0 判据齐 | 3601 | 摘要行未截 px（驱动仍核过终检＝0） |

汇总行（日志原文）：`GATES: 9/9 OK  (口径: 逐帧像素 every 1f + 终检 + translated 层 [skip-long])`

⇒ 翻译层口径本批只覆盖这 9 条短带；四条 20,000 帧长带的 `--translated` 口径未跑（登记在 HANDOFF ⑦）。

## 六、判读与盲区（手写）

- **合起来一句话**：这批之前那套「闸门全绿」里只有 klaus 一枚的 rc 有意义，其余的绿是 stdout 上的一行字（`X1`／`A2`／`D3` 三格分别把这三种假绿留了影像：报了 FAIL 仍退 0）。
- 电池只证「闸门在分叉面前会响」，不证复刻对真机的正确性；oracle 仍是 jsnes。
- 逐帧像素腿比的是每帧渲染完成后的整幅缓冲，不是逐 scanline／逐 dot ⇒ 同帧内自清的中间态分叉看不见。
- `A1`／`D1`／`D2`／`D3` 四格是判据侧扰动（改末态／强制走分支／强制抛错），不是信号级注入。
- `--buf-every` 只在「状态已同帧相等」的帧上比像素；状态先分叉的帧由状态腿报，同一帧不双报。
- json 逐格记 `frames` 但**不记每格注入帧**（cd 三格是 100，其余 600）⇒ 该值由 `toolSha` 钉住的工具源码可推，不另立字段。
- 注入器与缺陷回植只写进生成的变体 `tools/.selfcheck_mut_<pid>_*.js`（跑完 unlink），生产闸门一字不动。

