# P5e43 · 交付页 A/B 从「23/61 纯控制器带」推到 **61/61 全名册（含 pokes＋resets）**＝给页面侧造出那台「换的机制」

## 0. 缘起（承 P5e40/P5e41 留下的天花板）

P5e41 把页面 A/B 推到 23 条带 858,046 帧／腿，但当场登记了一条硬上限：**页面只吃 `doc.frames`→端口 1，
不认 `doc.pokes` 也不认 `doc.resets`** ⇒ 全库 61 枚带子里另外 38 枚（含 pokes 或 resets）根本喂不进去，
「此路覆盖到顶，再扩只能换机制」。本批就是造那台「换的机制」，把覆盖面推到名册全集。

名册实测（`workshop/tapes/*.json` ＋ `workshop/tapes/sweep/*.json`）：

| 项 | 数 |
|---|---|
| 带子 | **61 枚** |
| 名册帧数 | **3,448,300** |
| 纯控制器带 | 23 |
| 只含 pokes | 22 |
| 只含 resets | 2 |
| pokes＋resets 都有 | 14 |
| ⇒ pokes∪resets（＝P5e41 覆盖不到的） | **38** |
| pokes 笔数 / 展开写入次数 | 102 / **152** |
| resets 个数 | **26**（无重复、无一与 poke 同帧、全在帧范围内） |

起跑点＝tip `f130948c`（P5e42）＋ status 0 行；三块克隆全在仓外 `/tmp/p5e43/`。

## 1. 仪器 `evidence/p5e43_drv_poke.js`（＝P5e41 `p5e41_drv_state.js` 的升级版）

沿用不变的两条腿：画面＝逐帧哈希 `m.video()`（256×240 packed RGB，FNV-1a）后取序列 sha256；
状态＝逐字照抄 `tools/machine_xcheck.js` 的 `snapM()` 十六元组（`bus.cycles / cpu.pc,sp,a,x,y,status /
bus.irqFlags / bus.dataBus / ramhash($0000..$07FF 每 7 字节) / ppu.v,line,dot,oddFrame /
apu.frameCycleCounter,apu.frameStep`）⇒ 与对 golden 的锁步闸门同一把尺；输入仍走 `index.html:309`
原生钩子 `window.__drive(frames)`（与 bundle 字节无关 ⇒ 两腿天然同轴）。

本批新增两条机制，**时机逐字照抄 `machine_xcheck.js`**，不是另起炉灶：

| 机制 | 参照件时机 | 页面侧实现 |
|---|---|---|
| `pokes=[{frame:F,writes:[[addr,byte],…]}]` | `machine_xcheck.js:105`＝该帧**步帧+哈希之后**写 `ours.bus.mem[a]=v` | 同一位置写 `m.bus.mem[addr]=byte`，并记 `pokeLedger=[帧,址,写入前,写入后,是否翻转]` |
| `resets=[F,…]` | `machine_xcheck.js:97`＝每次 boot **重取净 ROM**（因为 `enableCompiled` 原地抹共享 ROM 图，复用同一 image 会 `loadROM(0xFF)`） | 帧 F **步帧之前**整页重导航＝新页面＋新 `Machine`＋重跑 `enableCompiled` ⇒ 页面侧唯一干净的冷重启类比件 |

牙齿开关（环境变量，只在负对照腿打开）＝`TEETH_POKE_FLIP=<帧[,..]>`（该帧注入字节 +1）／
`TEETH_SKIP_RESET=<帧[,..]>`（该 reset 帧不重导航）。

`frames2`（2P 轨）＝**只登记笔数不喂**，沿用仓内既有口径（`tools/band_survey_pad2007.js:16`、
`evidence/p5b90_band_map.md:180`：「没有工具声明过它是端口 2 的按键流，擅自喂＝替磁带发明语义」）。
**本批对这条口径本身另有新证据，见第 6 节。**

跑法（两条腿只差 bundle 字节）：

```
git clone --local /tmp/p5b168dev A/ws && git -C A/ws checkout --detach          # committed bundle
git clone --local A/ws B/ws && (cd B/ws && node …/workshop/tools/build_bundle.js)  # tip 再生 bundle
python3 -m http.server 8181 --bind 127.0.0.1 -d A/ws      # 8181＝A／8182＝B（C 腿另起 8183）
node evidence/p5e43_drv_poke.js <URL> <tape.json> 0 <out.json> 0x1da47
python3 evidence/p5e43_compare.py <OUT_DIR>     # 比 画面/状态 序列 sha、framesHashed、pokeLedger、writes、boot 帧、明文样本
```

矩阵＝`61 带 × 2 腿＝122 job`，`ThreadPoolExecutor(30)`，**WALL=1728s**；
长跑必须在前台会话里跑（`nohup`／`&` 脱离会话的后台会被回收，本批实测被杀一次）。

三块 bundle（sha256 前 16／字节／页面自报 idiom 例程数）：

| 腿 | bundle | 字节 | routines | 用途 |
|---|---|---|---|---|
| A＝committed 交付件 | `075e5257bf1c9ced…` | 27,604,332 | 918 | 现行交付页 |
| B＝tip 再生件 | `767bf9d7e03f671a…` | 27,762,431 | 919 | 开项⑪的候选交付件（**第三次独立复现同值**） |
| C＝B ＋ `boards/dd2/apu.js:22 FRAME_PERIOD_4 29830→29831` | `3b25bc50a5e2e012…` | 27,762,431 | 919 | 跨 boot 的页面代码牙齿（与 P5e41 T2 变异**逐字节同值**＝跨批复现） |

## 2. 读数：**61/61 枚带子双 digest 全同值**（3,448,085 帧／腿）

比对器判据＝`videoSeqSha256`、`stateSeqSha256`、`framesHashed`、`pokeLedger`、`writesApplied==writesExpected`、
boot 帧序列、明文十六元组样本**七项全等**才记 SAME。全表（两侧同值 ⇒ 只印一份 digest）：

| 带子 | 哈希帧数 | 段数 | boot 次 | 写入 期望/实打 | 画面序列 sha256 | 状态序列 sha256 | 判定 |
|---|---|---|---|---|---|---|---|
| `boottape_empty` | 2998 | 1 | 1 | 0/0 | `5ff46267af298433…` | `1467105430787c79…` | **SAME** |
| `poke_modes` | 3598 | 1 | 1 | 31/31 | `a2fe611afbb979ea…` | `2bfe0562b1c3178c…` | **SAME** |
| `poke_modes2` | 3598 | 1 | 1 | 31/31 | `a2fe611afbb979ea…` | `2bfe0562b1c3178c…` | **SAME** |
| `sweep_tape_L01` | 59997 | 1 | 1 | 1/1 | `b7fc2bc14089302b…` | `80a7f0225ab07e24…` | **SAME** |
| `sweep_tape_L03` | 59997 | 1 | 1 | 1/1 | `51b972d2c263eb2c…` | `ba455e79031e057b…` | **SAME** |
| `sweep_tape_L07` | 59997 | 1 | 1 | 1/1 | `d5969a20568a60d7…` | `27394b8f482ebe6a…` | **SAME** |
| `sweep_tape_b147_attract` | 21998 | 1 | 1 | 0/0 | `f4d175f60de9690b…` | `36bc1e393d595f6b…` | **SAME** |
| `sweep_tape_b147_bot_L02` | 59995 | 2 | 2 | 1/1 | `213887d1dff70a45…` | `4cf9c2bfc959348b…` | **SAME** |
| `sweep_tape_b147_bot_L02b` | 179991 | 4 | 4 | 1/1 | `935753ce160e9b0d…` | `f3bb803159c0368d…` | **SAME** |
| `sweep_tape_b147_bot_L02c` | 179997 | 1 | 1 | 1/1 | `01c5c5d70e6ccc1b…` | `3d30a954c0789cf1…` | **SAME** |
| `sweep_tape_b147_bot_L05` | 59997 | 1 | 1 | 1/1 | `478fcb6d7db2d9a8…` | `37e85edf3b2fb131…` | **SAME** |
| `sweep_tape_b147_bot_s101` | 119997 | 1 | 1 | 0/0 | `4bdc147067dd3f0f…` | `fa08b27d44f1f1cf…` | **SAME** |
| `sweep_tape_b147_bot_s202` | 119992 | 3 | 3 | 0/0 | `807b2315db24a5f1…` | `4852d76ac6272b3a…` | **SAME** |
| `sweep_tape_b147_bot_s303` | 119997 | 1 | 1 | 0/0 | `dbe6713cd1785ada…` | `ea751b07048dbc8a…` | **SAME** |
| `sweep_tape_b147_gameover2` | 51997 | 1 | 1 | 0/0 | `ea91b5dcd9a348ee…` | `738f5d573eecd34a…` | **SAME** |
| `sweep_tape_b147_menu2p` | 12998 | 1 | 1 | 0/0 | `8205ef6267544759…` | `7fa960085e4c43e7…` | **SAME** |
| `sweep_tape_b147_pause` | 25998 | 1 | 1 | 0/0 | `56204535c6f56164…` | `1ad28789e0d7df78…` | **SAME** |
| `sweep_tape_b147_selmap` | 15998 | 1 | 1 | 0/0 | `dd8d80fbc92029aa…` | `64b65c601ccc4cd5…` | **SAME** |
| `sweep_tape_b169_bot_s108` | 59996 | 2 | 2 | 1/1 | `78e73dc9b0154a58…` | `36d0d53e67b7ac7f…` | **SAME** |
| `sweep_tape_b169_bot_s119` | 59995 | 2 | 2 | 1/1 | `d7c5ba6b089ef5b3…` | `2d61ed786264f38b…` | **SAME** |
| `sweep_tape_b169_bot_s120` | 59997 | 1 | 1 | 1/1 | `32843082571b56ee…` | `7dc4cfc670e0c9d8…` | **SAME** |
| `sweep_tape_b169_bot_s31` | 59997 | 1 | 1 | 1/1 | `2e8ec734724890c1…` | `b9edbdf63018682b…` | **SAME** |
| `sweep_tape_b169_bot_s42` | 59995 | 2 | 2 | 1/1 | `8e2c4f296d162afc…` | `9599ada9a0339d18…` | **SAME** |
| `sweep_tape_b169_bot_s53` | 59997 | 1 | 1 | 1/1 | `4e4401ab54afc9ea…` | `1ef71f0b60d67dba…` | **SAME** |
| `sweep_tape_b169_bot_s64` | 59994 | 3 | 3 | 1/1 | `1ca9e13de84e10be…` | `ddbb7137267087fc…` | **SAME** |
| `sweep_tape_b169_bot_s75` | 59997 | 1 | 1 | 1/1 | `500fcc44bb1a4a7d…` | `718cc331061d8e5a…` | **SAME** |
| `sweep_tape_b169_bot_s86` | 59997 | 1 | 1 | 1/1 | `96d20484a45d7498…` | `2e8dd658126a9698…` | **SAME** |
| `sweep_tape_b169_bot_s97` | 59997 | 1 | 1 | 1/1 | `668e1b3ee17e50b5…` | `86d29d01ff10a992…` | **SAME** |
| `tape_2p` | 10998 | 1 | 1 | 0/0 | `eda7cf0985fa87c7…` | `9f48d898d84a664f…` | **SAME** |
| `tape_L00` | 59995 | 2 | 2 | 0/0 | `c4ddca902f6e8434…` | `479b851242b96204…` | **SAME** |
| `tape_L04` | 59996 | 2 | 2 | 1/1 | `09aa9d4192e4c3a0…` | `a8185a2d7931a668…` | **SAME** |
| `tape_L06` | 59995 | 2 | 2 | 1/1 | `b942f5eecfa8b7ea…` | `9e3b65a505777c8d…` | **SAME** |
| `tape_L08` | 59995 | 2 | 2 | 1/1 | `42e20e3a215ccf70…` | `d068dac28588b925…` | **SAME** |
| `tape_advL2` | 49996 | 2 | 2 | 3/3 | `58fc020d925a58f6…` | `956b5eca9596296b…` | **SAME** |
| `tape_advL3` | 59997 | 1 | 1 | 12/12 | `1266e55ca47451cc…` | `0f1393fc3b341d3a…` | **SAME** |
| `tape_advL4` | 59997 | 1 | 1 | 12/12 | `66a1023496ad26fc…` | `ee5bcc25564995cd…` | **SAME** |
| `tape_advance_p1` | 59997 | 1 | 1 | 2/2 | `1d5deb60e455c30e…` | `4e270755f8d17416…` | **SAME** |
| `tape_bot10` | 59997 | 1 | 1 | 0/0 | `c3e1b60ed5f739c9…` | `3d30f32f4c1d3a52…` | **SAME** |
| `tape_bot6` | 89997 | 1 | 1 | 0/0 | `03af7165aff21371…` | `ab905ea5787752e8…` | **SAME** |
| `tape_bot8_smoke` | 14998 | 1 | 1 | 0/0 | `95cc3d4883981699…` | `30a8fcf1ff46589c…` | **SAME** |
| `tape_bot9` | 59997 | 1 | 1 | 0/0 | `cb9088c38152644d…` | `a00456ac02e4a17a…` | **SAME** |
| `tape_bot_l5` | 59997 | 1 | 1 | 1/1 | `da8900e25458cc11…` | `caa4119ee4de896a…` | **SAME** |
| `tape_bot_l5c` | 59997 | 1 | 1 | 1/1 | `b4a1ba401717d9b7…` | `07e44af422109946…` | **SAME** |
| `tape_bot_l5c_short` | 32997 | 1 | 1 | 1/1 | `fa38762c278dec76…` | `310c0c52439a8d05…` | **SAME** |
| `tape_bot_l5g` | 59997 | 1 | 1 | 1/1 | `385950048ef8a2c7…` | `840e5566a45c369a…` | **SAME** |
| `tape_fuzz` | 3598 | 1 | 1 | 0/0 | `eff12227998213fe…` | `97c1ffe7f3dddf07…` | **SAME** |
| `tape_fuzz_long` | 19998 | 1 | 1 | 0/0 | `0c99882c1c225ede…` | `ac6e43087c38e6f6…` | **SAME** |
| `tape_gameover` | 20298 | 1 | 1 | 0/0 | `d6c85ab60610e6c3…` | `774800e43f0f5e92…` | **SAME** |
| `tape_long` | 19998 | 1 | 1 | 0/0 | `1d2332163f7c3d77…` | `b1a78fddf0e34be2…` | **SAME** |
| `tape_menu` | 16998 | 1 | 1 | 0/0 | `dbb3f0a79bb96e0d…` | `6c99501fc668a8b1…` | **SAME** |
| `tape_pause` | 3598 | 1 | 1 | 0/0 | `45276ff3fce32fdf…` | `9cf305e80bfe8a31…` | **SAME** |
| `tape_play1` | 59997 | 1 | 1 | 0/0 | `b39bd5ff7dd13e14…` | `b9c4ca39d1d4e3ba…` | **SAME** |
| `tape_play1_12k` | 11998 | 1 | 1 | 0/0 | `a8faaf2059fc96d7…` | `b9c7653bd8384ec9…` | **SAME** |
| `tape_play2` | 89997 | 1 | 1 | 0/0 | `a4330e2af6b26d47…` | `39a46c605d41ca7b…` | **SAME** |
| `tape_play_l10` | 99997 | 1 | 1 | 9/9 | `30f8c54a5c802ce2…` | `14589d9ac3c67878…` | **SAME** |
| `tape_play_l12` | 99992 | 3 | 3 | 11/11 | `7417eef35ae22708…` | `09316d59705ae794…` | **SAME** |
| `tape_play_l4` | 99992 | 3 | 3 | 3/3 | `e974f7760608f49d…` | `7e8ae7a1593f5521…` | **SAME** |
| `tape_play_l6` | 99992 | 4 | 4 | 5/5 | `4ce57ac402cb12c8…` | `9a50e1c2ce1460b2…` | **SAME** |
| `tape_play_l8` | 99991 | 4 | 4 | 7/7 | `a0b9061a6e684701…` | `e767b57ea6105099…` | **SAME** |
| `tape_poke_lvl2` | 19998 | 1 | 1 | 2/2 | `385152be4fcd5b69…` | `5ad58db66cc86b6e…` | **SAME** |
| `tape_script` | 3598 | 1 | 1 | 0/0 | `a2fe611afbb979ea…` | `eb96b876122443a4…` | **SAME** |

汇总＝`TAPE_PAIRS=61 FRAMES_PER_LEG=3,448,085 VERDICT=ALL_SAME`；机读版见
`evidence/p5e43_ab_summary.txt`，原始逐 job 日志与 122 份 JSON 摘要见 `evidence/p5e43_raw_readouts.txt`。

配套账：

- 122 条腿 **errCount 全 0**、无「引擎停止」、无 wild 徽标、`notes` 全空；
- **87 次 boot**（＝87 段）里 A 腿每次自报 `routines=918 / erased=59892`，B 腿每次 `routines=919 / erased=59892`
  ⇒ 唯一系统性差值仍只是**例程登记数**，既不是画面也不是状态（与 P5e41 同形）；
- 名册 102 笔 pokes 展开 152 次写入，A/B 两腿各 `writesApplied=152/152`，`pokeLedger` 逐条同值；
- 名册 26 个 resets ⇒ 16 枚带子被切成 2~4 段，每段边界都真做了一次冷重启（`fresh=true`）；
- 明文十六元组样本 A 侧 698 条与 B 侧逐条同值（防「哈希相等但内容不同」的质疑）。

**分母账**＝名册 3,448,300 − 实际哈希 3,448,085＝**215 帧**，实测分解：单段带每条让 2 或 3 帧（帧号 `#f−1` 口径），
此后每多一段（＝每次冷重启）再让 2 帧；分布 `(段数,让帧数)->带数＝(1,2)=18 (1,3)=27 (2,4)=3 (2,5)=6 (3,6)=1 (3,8)=3 (4,8)=1 (4,9)=2`，
段数合计 87＝boot 合计，逐字对得上。A/B 两腿逐带同形 ⇒ 不影响等式。

## 3. ★跨仪器／跨批复现＝23/23（本批新仪器对纯控制器带零扰动）

拿本批新仪器（含 poke/reset 机制＋pushfix）与 P5e41 上一代仪器（`evidence/p5e41_matrix_summary.txt`）
对同带读数：**P5e41 的 23 枚全部落在本批 61 枚内，其中【帧数＋画面 digest＋状态 digest】三项全同值 23/23**。

样例：`sweep/tape_b147_bot_s101` 119,997f 画面 `4bdc147067dd3f0f…` 状态 `fa08b27d44f1f1cf…`；
`sweep/tape_b147_bot_s303` 119,997f 画面 `dbe6713cd1785ada…` 状态 `ea751b07048dbc8a…` 逐字节同值。
⇒ 「加了 poke/reset 通道之后画面与状态没被动过」不是本批自说自话，是跨两代仪器互证。

## 4. 本批唯一一次改仪器＝`push.apply` 栈溢出，以及修复的**摘要中性**实证

- 症状＝3 枚超长带在 A/B **同一处同错**（`rc=1`；不是漏判，是两侧同点失败）：
  `sweep/tape_b147_bot_L02c`(180,000f)、`bot_s101`(120,000f)、`bot_s303`(120,000f)，
  `RUNNER RangeError: Maximum call stack size exceeded at p5e43_drv_poke.js:133`；
- 机理＝`V.push.apply(V, r.v)` 一次传 ≥12 万实参越过 JS 实参上限；分段带每段 ≤6 万帧所以没炸；
- 修法＝`V/S/SMP/LEDGER/notes` 的 `push.apply` 改 `pushAll` 逐元素 push ⇒ **数组内容与顺序不变** ⇒ 序列 sha256 不变；
- **摘要中性实证**（同带同腿两遍比 digest，含 6 万帧的 `tape_L04`）：

| 腿/带 | 修复前 | 修复后 | 判定 |
|---|---|---|---|
| A `poke_modes` | `a2fe611afbb979ea`／`2bfe0562b1c3178c` | 同值 | EQ |
| B `poke_modes` | `a2fe611afbb979ea`／`2bfe0562b1c3178c` | 同值 | EQ |
| A `poke_modes2` | `a2fe611afbb979ea`／`2bfe0562b1c3178c` | 同值 | EQ |
| B `poke_modes2` | `a2fe611afbb979ea`／`2bfe0562b1c3178c` | 同值 | EQ |
| A `tape_L04`(59,996f) | `09aa9d4192e4c3a0`／`a8185a2d7931a668` | 同值 | EQ |
| B `tape_L04`(59,996f) | `09aa9d4192e4c3a0`／`a8185a2d7931a668` | 同值 | EQ |

- 补跑 3 枚超长带＝6/6 `rc=0` 且 A/B 同值：`bot_L02c` 179,997f `01c5c5d70e6ccc1b`／`3d30a954c0789cf1`；
  `bot_s101` 119,997f `4bdc147067dd3f0f`／`fa08b27d44f1f1cf`；`bot_s303` 119,997f `dbe6713cd1785ada`／`ea751b07048dbc8a`
  （后两枚与 P5e41 同值＝顺手把最长两枚带子也纳入了跨批复现）。

## 5. 牙齿账＝六只（P5e41 只有两只，本批把 poke／reset／画面／跨 boot 四个方向都装上）

| # | 牙齿 | 基线 | 变异腿 | 结果 |
|---|---|---|---|---|
| T1 | poke→**状态**腿（`poke_modes` 全长 flip@150） | 状态 `2bfe0562b1c3178c` | 状态 `8acab3f51fe23933` | **红**；1198f 局部另测 flip@150 `45f390dbb00b323a`、flip@700 `ad17e010713ab660` 各自独立红 |
| T2 | poke **帧边界双分**（`poke_modes` flip@150） | 截 148f 画面 `d1d95933e2edd743`／状态 `1125b65804b407b6` 同值；截 151f `b061e474f5786a41`／`e14771d3daa6fbba` 同值 | 截 152f 画面 `5782d91fe4601b94` 仍同值，状态 base `216796afafa8db8c` vs flip `314056c1e36bdddb` | **状态恰在 152 帧分叉** ⇒ 注入时机被帧级钉死＝帧 150 步帧+哈希之后、帧 151/152 采样之前＝`machine_xcheck.js:105` 同一时机；台账同时证明注入值真被改（`$1058` 写 9 vs 10、`$1614` 写 64 vs 65，`before` 均 0） |
| T3 | **reset 牙**（`tape_L04` 跳过硬重启 @29166） | 画面 `09aa9d4192e4c3a0`／状态 `a8185a2d7931a668` | 画面 `15d56d7aba185713`／状态 `8db2f168c3809644` | **双红**，`notes=SKIP-BOOT@29166` ⇒ boot 边界真被走到且承重 |
| T4 | reset **帧边界双分**（`tape_L04`） | 截 29,166f（重启帧在窗外）base 与 skip 画面 `3292a1a47c0e25bb`／状态 `26ad7399a8bb74ac` **双双同值** | 截 29,168f（重启帧入窗）base 画面 `e5449615e8c158ef`／状态 `6dded803510928e2` vs skip 画面 `9cbc6d064dd6777a`／状态 `54a57bd6c2aec7ba` | **该分叉处才红**（`bootsSkipped=[29166]`）⇒ reset 通道不是装饰 |
| T5 | **画面牙**（两枚，全在 6 万帧全长上） | `tape_L04` 画面 `09aa9d4192e4c3a0`；`tape_advL3` 画面 `1266e55ca47451cc` | flip@2599 写 `[[1058,4]]` → `393f5be38fe523ba`；flip@15953 写 `[[52,1]]` → `89bbb311a630f787` | **画面红＋状态红** ⇒ 以后做画面负对照**不必每次重造 bundle**，用带内 poke 注入即可（比 P5e41 的合成变异便宜得多） |
| T6 | **跨 boot 的页面代码牙齿**（C 腿 `apu.js:22` 一 token 变异，跑含 29166 冷重启的 `tape_L04` 全长） | 画面 `09aa9d4192e4c3a0` | 状态 `e2d1fd08d0495e4b` | 画面绿／**状态红**；12 条明文样本 @0 同值、@5000 起差异下标 15（`apu.frameCycleCounter`）、@10000 起再加 16（`apu.frameStep`），红区一路延续到 @30000…@55000 **全在 29166 重启之后** ⇒ 重导航后的新页面里 `__snap()` 仍在真采样 |

登记一条**假牙/口径**＝T1 所在窗口里画面腿不红（`poke_modes` 三式画面同值 `a2fe611afbb979ea`）：
这些 RAM 写入在该窗口没反映到像素，属口径而非缺陷；画面侧要红就换带（T5 两枚即为证据）。
另记一条仪器口径＝跳 boot 的牙齿腿哈希 59,997 帧 vs 基腿 59,996 帧（基腿在重启边界上多让 1 帧），A/B 两侧同形。

## 6. ★真发现＝`frames2`（2P 轨）的语义**早被 git 注记声明过** ⇒ survey 的前提被推翻

survey/带图的「不喂」口径建立在**一个事实前提**上：

> `tools/band_survey_pad2007.js:16`／`evidence/p5b90_band_map.md:180`：「带里另有 `frames2` 的只登记笔数**不喂**——
> **没有任何工具或注记声明它就是端口 2 的按键流**，擅自喂＝替磁带发明语义。」

但 `git log --follow` 显示这两枚带子的入库 commit **`973d16f1`（2026-12-05「G2 b111b 三带入库」）原文写着**：

> `tape_2p`(11000f,**2P 分支+frames2 P2 轨**)

而且仓内确有工具**把 `frames2` 当端口 2 喂**：`_research/zelda-skin/pz5_scene.js:28,32`、`pz5_ntdiff.js:13`、`pz5_sel.js:12`、`skin_pal.js:30`、`probe_oam_writers.js:47`、`billy_attr.js:99` 全是
`if (doc.frames2) m.setButtons(2, doc.frames2[f] | 0)`；`workshop/tools/io_prev_disambiguate.js:88` 也直接调 `setButtons(2, 0x01)`。
⇒ **前提被 git 证据推翻**：`frames2` 不是「没人声明过的字段」，而是「注记里写明是 P2 轨、但没有任何仪器接它」。

统计旁证（两枚带各自独立，不像端口 1 的复制）：

| 带子 | 帧数 | P1 非零帧 | P2 非零帧 | P2 上升沿(按键次) | P2 首帧 | P2 末帧 | 与 P1 重叠帧 | 非零且与 P1 同值 |
|---|---|---|---|---|---|---|---|---|
| `tapes/tape_2p.json` | 11,000 | 2,000 | 1,752 | 72 | 3,100 | 9,419 | 988 | 484 |
| `tapes/sweep/tape_b147_menu2p.json` | 13,000 | 3,448 | 2,998 | 84 | 3,300 | 11,483 | 1,799 | 4 |

（两路独立的旁证＝「P2 非零且与 P1 同值」的帧数在 `tape_2p` 只有 484/1,752，在 `menu2p` 只有 4/2,998，且首末帧与 presses 完全不同形 ⇒ 若 `frames2` 只是端口 1 的复制，这两个数应该接近满值。）

而**全链路没有任何一件喂过它**：`tools/machine_xcheck.js:98` 只 `ours.bus.setButtons(1,bits)`；
交付页 `index.html:311` 也只 `m.bus.setButtons(1, drv|0)`；本批仪器同样不喂（只登记 `frames2Len=24,000` 笔）。
⇒ **2P 输入面（2 枚带子 24,000 帧）在 golden 锁步、页面 A/B、survey 三条链上全部零覆盖** ⇒ 新开**开项⑭**。
注意口径变化：喂它**已不属于「替磁带发明语义」**（注记已声明），但改喂要动仪器与闸门 ⇒ 仍需点头。

## 7. 三条 golden 锁步闸门健康复查（A 克隆＝committed bundle）

`node tools/machine_xcheck.js NNNN --tape … --compiled --idiom --buf`：

| 带子 | 帧数 | rc | 读数 |
|---|---|---|---|
| `poke_modes` | 3,600 | 0 | `frame buffer diff px: 0 max packed delta: 0`／`MACHINE XCHECK PASS (level: state + 终检, buf checks=1)` |
| `tape_L04` | 40,000 | 0 | 同上 PASS（两次 boot 各打印 `131073 JS 函数 / 抹除 PRG 59892 / idiom 919 例程`） |
| `tape_advL3` | 60,000 | 0 | 同上 PASS |

⇒ 本批换了仪器、没动闸门；「页面 A/B 互等」与「对 golden 锁步」两条结论同时成立。

## 8. 边界与不覆盖面

- 仓内生产件**一字未动**：`dd2-bundle.js` 仍 `075e5257bf1c9ced…`；`boards/**`、`idiom/**`、`gen/**`、
  `tapes/**`、golden/契约件、`_tests/**`、`tools/hotreg.js`、`tools/machine_xcheck.js`、`.github/**` 全未改；
  变异与再生只发生在 `/tmp/p5e43/{B,C}` 的克隆里；
- 本批证的是**页面 A/B 互等**（committed 交付件 vs tip 再生件），不是「再生件对 golden 等价」——
  后者的证据仍是九门与 `machine_xcheck` 锁步（本批只做了健康复查，未重新钉任何期望值）；
- `frames2` 面**仍未覆盖**（口径未变，只是这条口径的前提被本批证据推翻 ⇒ 交人裁，见开项⑭）；
- `--rendered` 面与 `banks.gen.js`（开项③）不在本批覆盖面内；
- 未接 CI、未在 issue 发言（开项⑤未批 ⇒ 只读不发）。

## 9. 结论

1. 「此路覆盖到顶」被解除＝页面 A/B 的覆盖面从 23/61 推到 **61/61**，帧量 858,046 → **3,448,085／腿**，
   且新增通道（poke 注入／冷重启）都有**帧级边界证据**与**独立牙齿**；
2. 开项⑪的证据强度再升一档＝「committed 交付件 ≠ tip 再生件」在全名册（含 pokes/resets）上**画面+状态双口径零差异**，
   B 腿 bundle 第三次独立复现同值 ⇒ 再生不改变玩家所见，只改 919 例程登记；
3. 仪器本身被证明**有牙且咬在正确的字段与时机上**（T1–T6），跨代仪器对 23 枚带互证同值 ⇒ 本批「双绿」是有效否定；
4. 新开开项⑭＝2P 轨的语义早已声明，缺的只是仪器接线；
5. 四问 (A)(B)(C)(D) 仍待裁（详见 HANDOFF 段 280 ⑪）。
