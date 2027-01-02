# P5e41 · 全量带子 × 两条腿的【逐帧画面＋逐帧状态】双 digest 矩阵 ＋ 仪器牙齿（合成变异双向负对照）

## 0. 本批要补的两个洞（承 P5e40）

P5e40 给了方向性读数（committed 陈旧 bundle 与 tip 再生 bundle 在真页面里逐帧同值），但它有两个软处：

1. **覆盖面小**＝只有 2 条带子 × ≤20,000 帧（合计 55,994 帧），且"状态"只有每 500 帧一条的 RAM 探针；
2. **缺反向证人**＝仪器报"两侧同值"时，无法区分"确实没差异"与"仪器看不见差异"。

本批一次补两个：覆盖面推到**全部 23 条纯控制器带**，状态口径升级到与锁步闸门**同一把尺**，
再用**合成变异**证明这台仪器真的咬得动——而且是**两条腿各自独立咬**。

## 1. 仪器 `evidence/p5e41_drv_state.js`（= P5e40 `drv3` 的升级件）

- 输入＝`index.html:309` `step()` 里**原生**的逐帧输入钩子 `window.__drive(frames)`，直接吃仓内带子 `{frames:[joypad bits]}`
  ⇒ 输入时间线与 bundle **无关**，两条腿天然同轴；
- 时钟＝`evaluateOnNewDocument` 劫持 `requestAnimationFrame` ＋注入 `dt=1000/60.0988` ⇒ 每个回调 ≈1 逻辑帧；
- **画面腿**＝逐帧哈希 `m.video()`（PPU 输出 `Uint32Array` 256×240 packed RGB，FNV-1a），序列再取 sha256；
- **状态腿**＝逐帧采**十六元组**并哈希，口径**逐字照抄** `tools/machine_xcheck.js` 的 `snapM()`：
  `bus.cycles / cpu.pc,sp,a,x,y,status / bus.irqFlags / bus.dataBus /
  ramhash($0000..$07FF 每 7 字节) / ppu.v,line,dot,oddFrame / apu.frameCycleCounter,apu.frameStep`
  ⇒ 页面 A/B 用的状态向量与"对 golden 的锁步闸门"是同一把尺，不是另起炉灶；
- 另每 5,000 帧留一条**明文**十六元组样本（`samples`）供逐条对读，防"哈希相等但内容不同"的质疑；
- 分块 `page.evaluate`（每次 10,000 帧）＋`protocolTimeout: 0` ⇒ 单腿 12 万帧不会撞 CDP 超时。

跑法（两条腿只差 bundle 字节；克隆在仓外）：

```
git clone --local /tmp/p5b168dev /tmp/p5e41/A && (cd A && git checkout --detach)   # status 0 行 => committed bundle
git clone --local /tmp/p5e41/A /tmp/p5e41/B && (cd B && node workshop/tools/build_bundle.js)   # tip 再生 bundle
python3 -m http.server 8181 --bind 127.0.0.1     # 分别服务 A/B（8181/8182）
node evidence/p5e41_drv_state.js <URL> <tape.json> <frames> <out.json> 0x1da47
```

矩阵由 `runner.py`（`ThreadPoolExecutor(20)`）驱动：**23 条带 × 2 腿 = 46 个任务，WALL=856s，46/46 rc=0**。
比对器＝`evidence/p5e41_compare.py`（汇总落 `evidence/p5e41_matrix_summary.txt`）。

三块 bundle（sha256 前 16 / 字节 / 页面自报 idiom 例程数）：

| 腿 | bundle | 字节 | routines |
|---|---|---|---|
| A＝committed 陈旧交付件 | `075e5257bf1c9ced…` | 27,604,332 | **918** |
| B＝tip 再生件 | `767bf9d7e03f671a…` | 27,762,431 | **919** |

## 2. 读数：23/23 带子 **双 digest 全同值**（858,046 帧／腿）

| 带子 | 哈希帧数 | 画面序列 sha256（两侧同值） | 状态序列 sha256（两侧同值） | `physHits@0x1da47` A/B | 判定 |
|---|---|---|---|---|---|
| `boottape_empty.json` | 2998 | `5ff46267af298433…` | `1467105430787c79…` | 0 / 0 | **SAME** |
| `sweep_tape_b147_attract.json` | 21998 | `f4d175f60de9690b…` | `36bc1e393d595f6b…` | 14261 / 21499 | **SAME** |
| `sweep_tape_b147_bot_s101.json` | 119997 | `4bdc147067dd3f0f…` | `fa08b27d44f1f1cf…` | 115673 / 173510 | **SAME** |
| `sweep_tape_b147_bot_s303.json` | 119997 | `dbe6713cd1785ada…` | `ea751b07048dbc8a…` | 115669 / 173506 | **SAME** |
| `sweep_tape_b147_gameover2.json` | 51997 | `ea91b5dcd9a348ee…` | `738f5d573eecd34a…` | 24500 / 36753 | **SAME** |
| `sweep_tape_b147_menu2p.json` | 12998 | `8205ef6267544759…` | `7fa960085e4c43e7…` | 5486 / 8275 | **SAME** |
| `sweep_tape_b147_pause.json` | 25998 | `56204535c6f56164…` | `1ad28789e0d7df78…` | 13281 / 19926 | **SAME** |
| `sweep_tape_b147_selmap.json` | 15998 | `dd8d80fbc92029aa…` | `64b65c601ccc4cd5…` | 7518 / 11277 | **SAME** |
| `tape_2p.json` | 10998 | `eda7cf0985fa87c7…` | `9f48d898d84a664f…` | 7849 / 11838 | **SAME** |
| `tape_bot10.json` | 59997 | `c3e1b60ed5f739c9…` | `3d30f32f4c1d3a52…` | 57423 / 86137 | **SAME** |
| `tape_bot6.json` | 89997 | `03af7165aff21371…` | `ab905ea5787752e8…` | 87426 / 131140 | **SAME** |
| `tape_bot8_smoke.json` | 14998 | `95cc3d4883981699…` | `30a8fcf1ff46589c…` | 11826 / 17740 | **SAME** |
| `tape_bot9.json` | 59997 | `cb9088c38152644d…` | `a00456ac02e4a17a…` | 39862 / 59795 | **SAME** |
| `tape_fuzz.json` | 3598 | `eff12227998213fe…` | `97c1ffe7f3dddf07…` | 1687 / 2547 | **SAME** |
| `tape_fuzz_long.json` | 19998 | `0c99882c1c225ede…` | `ac6e43087c38e6f6…` | 9634 / 14451 | **SAME** |
| `tape_gameover.json` | 20298 | `d6c85ab60610e6c3…` | `774800e43f0f5e92…` | 17184 / 25779 | **SAME** |
| `tape_long.json` | 19998 | `1d2332163f7c3d77…` | `b1a78fddf0e34be2…` | 9098 / 13657 | **SAME** |
| `tape_menu.json` | 16998 | `dbb3f0a79bb96e0d…` | `6c99501fc668a8b1…` | 10433 / 15650 | **SAME** |
| `tape_pause.json` | 3598 | `45276ff3fce32fdf…` | `9cf305e80bfe8a31…` | 1025 / 1538 | **SAME** |
| `tape_play1.json` | 59997 | `b39bd5ff7dd13e14…` | `b9c4ca39d1d4e3ba…` | 28682 / 43034 | **SAME** |
| `tape_play1_12k.json` | 11998 | `a8faaf2059fc96d7…` | `b9c7653bd8384ec9…` | 4987 / 7481 | **SAME** |
| `tape_play2.json` | 89997 | `a4330e2af6b26d47…` | `39a46c605d41ca7b…` | 86731 / 130098 | **SAME** |
| `tape_script.json` | 3598 | `a2fe611afbb979ea…` | `eb96b876122443a4…` | 0 / 0 | **SAME** |

**汇总**＝`TAPE_PAIRS=23`／`FRAMES_PER_LEG=858,046`／`VERDICT=ALL_SAME`；
46 条腿**全部** `errCount=0`／`dead=false`／`wild=false`／`notes=[]`（无 JS 报错、无引擎停止、无 wild 兜底、无 EMPTY-RAF/STALL）；
每腿 179 条明文十六元组样本**逐条同值**；`boot.routines` A 腿全 918、B 腿全 919（★同一批页面里唯一系统性可见的差值，仍是例程登记数，不是画面）；
`compiledInfo.erased=59892` 两侧同值；帧号缺口（`#f−1` 双步进）合计 **8 帧/腿·两侧同形** ⇒ 858,046 是诚实分母。

## 3. ★仪器牙齿＝合成变异**双向**成立（这是本批的关键增量）

先记录一条**假牙齿**（负-负对照，别再用）：把 C 克隆的 `idiom/ppu.js` 退成 `589654f8` 版（398 行 vs tip 466 行）并重建 bundle，
在 `tape_play2` 8000f 上与 B 的**画面序列、状态序列、physHits 全部同值**（`d3ddb217378d42cd`／`8c65fc8a9eef1e97`／7,167）
⇒ 与 P5e39 的 `SL_*` 腿同向＝**陈旧层的内容差异不等于可见差异**，"拿陈旧文件当变异"不能证明仪器有牙。

于是改用**合成变异**（只在 `/tmp/p5e41/C` 克隆里改 1 token，重建 bundle 后跑 `tape_play2` 8000f，与 B 腿参照对拍）：

| 牙齿 | 变异（1 token，全在仓外克隆） | bundle | 画面序列 | 状态序列 | 读法 |
|---|---|---|---|---|---|
| B 参照 | — | `767bf9d7e03f671a…` | `d3ddb217378d42cd` | `8c65fc8a9eef1e97` | 基准 |
| C0 假牙 | `idiom/ppu.js` → `589654f8` 版 | `3db97e2324759a67…` | `d3ddb217…` 绿 | `8c65fc8a…` 绿 | 内容差异不必然可见 ⇒ 不可当牙 |
| **T1 画面牙** | `gen[$1D97C]`（`scroll_commit_d96d` span 内 `STA $2005`）写值 `c.a` → `(c.a+1)&0xff`（横向滚动相位 +1） | `97e5a7d050e0fe55…` | **`c252c6c49617b9a3` 红** | `8c65fc8a9eef1e97` **绿** | 只动 PPU 寄存器写值、不动 CPU ⇒ 画面腿单独报警 |
| **T2 状态牙** | `boards/dd2/apu.js:22` `FRAME_PERIOD_4 = 29830` → `29831`（4-step 帧分频周期 +1 周） | `3b25bc50a5e2e012…` | `d3ddb217378d42cd` **绿** | **`af57ab2268b67b15` 红** | APU 不触像素 ⇒ 状态腿单独报警 |

⇒ **两条腿正交且各自有牙**：T1 证明"像素级差异必然进画面序列"，T2 证明"看不见的时序差异必然进状态序列"。
⇒ 于是 §2 的"双绿"**不是同义反复**，而是一次有效的否定：23 条带 85.8 万帧里，陈旧 bundle 与再生 bundle 既没有可见差异，也没有状态差异。

## 4. `physHits@0x1da47` 的形态（沿用 P5e40 口径坑）

21 条有计数的带子里 B/A 稳定在 **1.500–1.510**（`bot_s101` 115,673 → 173,510；`tape_play2` 86,731 → 130,098），
另 `boottape_empty`／`tape_script` 两侧皆 0（不动机）。⇒ 再次确认：**再生腿多约 1.5 倍**来自手写例程入口自身也调 `physOf`，
该计数**仍不可当 A/B 等式**，只作"该地址两侧跑的是不同实现"的存在性证人。

## 5. 边界（不可外推）

- 页面侧不认 `pokes`/`resets` ⇒ 61 枚带子只有 **23 枚纯控制器带**可喂（本批已**全取**，此路覆盖面到此为止）；
- `--rendered` 面与 `translated/js/banks.gen.js`（开项③）不在覆盖内；
- 本批证的是**页面 A/B 互等**，不是**对 golden 等价**——对 golden 的锁步仍由 `machine_xcheck.js` 与九闸门承担；
- 帧哈希是 FNV-1a 32 位（序列再 sha256）⇒ 理论上单帧碰撞可能，但 85.8 万帧序列＋179 条明文十六元组全等，
  且 §3 牙齿表明真差异必然落到序列里 ⇒ 残余风险可忽略；
- 变异腿只在 `/tmp/p5e41/C`，跑完即 `git checkout --` 还原；仓内 `dd2-bundle.js`／`gen/**`／`idiom/**` **一字未动**。

## 6. 对开项⑪的增量结论

- "再生 bundle 会改变玩家所见"**仍无正证据**，且这次证据强度从 2 条带 5.6 万帧升到 **23 条带 85.8 万帧**，
  状态口径升到锁步闸门同款十六元组；
- 仪器**被证明有牙**（画面腿＋状态腿各一只）⇒ "没测到差别"是有效否定而非瞎测；
- ⇒ 开项⑪两个选项的代价不变：**(A) 授权再生** ⇒ 交付面"919 枚"断言变真、且零可见改动；
  **(B) 暂不再生** ⇒ 把"页面字节 ≠ 已验证字节"记为已知限制（本批把该限制的风险量化到 85.8 万帧零差异）。
