# P5e40 · 交付 bundle 的 A/B 页面回放对拍＝【陈旧交付件】vs【tip 再生件】，真页面·真带子·逐帧 PPU

## 0. 本批问题（承 P5e39）

P5e39 已归位：committed `dd2-bundle.js`（27,604,332 B / `075e5257bf1c9ced…`）＝提交 `589654f8`（2026-12-07T21:32:51Z）的构建产物；
从 tip（`9b238f0b`）跑仓内自带 `tools/build_bundle.js` 得 27,762,431 B / `767bf9d7e03f671a…`，且页面自报地道层例程数
**918 ≠ 919**，缺的那枚＝`entities.far_trampoline_deda_da47 @ $1da47`。
开项⑪（再生交付 bundle）的成本评估缺一个答案：**换了交付件，玩家看到的东西会不会变？**
本批用真浏览器页面把两条腿逐帧对拍，把这个未知量换成读数。

## 1. 仪器（三件，全在 `evidence/` 下，仓外零改生产件）

| 件 | 机制 | 用途 |
|---|---|---|
| `p5e40_drv.js` | `evaluateOnNewDocument` 里劫持 `requestAnimationFrame` ⇒ 页面自身 `while(acc>=FRAME_MS)` 累加器照跑，但时钟由仪器注入（dt=1000/60.0988）⇒ 逻辑帧号↔画面可复现；键盘事件按帧号派发；检查点取 `canvas.toDataURL()` | 真键盘动线＋PNG 级检查点 |
| `p5e40_drv2.js` | 喂 `index.html` `step()` 里**原生**的逐帧输入钩子 `window.__drive(frames)`（`index.html:309`），直接吃仓内带子 `{frames:[joypad bits]}` ⇒ 输入时间线与 bundle **无关**，两条腿逐帧同轴；逐帧哈希 `m.video()`（PPU 输出 `Uint32Array`，FNV-1a），另每 500 帧采 RAM 探针 | 逐帧像素序列对拍 |
| `p5e40_drv3.js` | = drv2 ＋ 包 `m.cpu.physOf` 统计 `phys==0x1da47` 的次数（同 `bot_play.js:28` 的 hotmap 口径） | "差异地址是否真被走到"的证人 |

跑法（两条腿只差 bundle 字节）：
```
git clone --local /tmp/p5b168dev /tmp/p5e40/clone && (cd clone && git checkout --detach)   # status 0 行
node workshop/tools/build_bundle.js        # 腿 B；腿 A 保持 committed 字节不动
python3 -m http.server 8081 --bind 127.0.0.1          # 服务克隆根
node evidence/p5e40_drv2.js "http://127.0.0.1:8081/implementations/js/games/doubledragon_js/" <tape.json> 20000 out.json
```
带子只用**纯控制器带**（`resets`/`pokes` 皆空＝页面侧不支持注入）：`tapes/tape_play2.json`、`tapes/sweep/tape_b147_bot_s101.json`。

## 2. 读数（三条腿，A＝committed 陈旧件／B＝tip 再生件）

| 腿 | A routines | B routines | 逐帧 PPU 哈希序列（长度） | 序列 sha256 | 判定 |
|---|---|---|---|---|---|
| L1 `tape_play2` 20000f | 918 | 919 | 19,998 项 | `ec3c3e953c6db51d…` **两条腿同值** | **SAME** |
| L2 `sweep/tape_b147_bot_s101` 20000f | 918 | 919 | 19,998 项 | `8b821ad22b8c991f…` **两条腿同值** | **SAME** |
| L3 同带 8000f ＋ physOf 计数 | 918 | 919 | 7,998 项 | `e3e1ca734e8227cd…` **两条腿同值** | **SAME** |
| L0 键盘动线 1800f（drv.js） | 918 | 919 | 10 个检查点 PNG | 10/10 同值（f=30…1800） | **SAME** |

配套同值（三腿皆然）：`aggVideo` L1 `4068114865`／L2 `1016381487`／L3 `4294478031`；`distinct` 逐帧互异画面数
L1 `11495`／L2 `9366`／L3 `4108`（＝真在动，不是定格）；玩家 X 峰值 `maxX` L1 `734`／L2 `1006`／L3 `715`（`$80:$77`，
末帧探针 `$3c bit7=1`＝在局内，L1 f19500＝`x16 701 py 249`）；每 500 帧的 RAM 探针表（`inGame/x16/y/mode420/level422`）
**逐条相等**；L1 末帧 PNG **逐字节同值**（8,359 B，sha256 `fd7c22df72b66815…`）；`compiledInfo.erased=59892` 两侧同值；
JS 报错 0、`引擎停止` 未出现、wild 兜底徽标未出现；L0 的双步进台账也同值（`DS@38:36->38`、`DS@1023:1021->1023`）。

## 3. ★差异地址确实被走到（不是"没跑到所以没差别"）

- 仓内 hotmap 现读：`tapes/sweep/hm_b147_bot_s101.bin` 的 `hist[0x1da47]`＝**115,673** 次（120,000 帧全程）；
  `hm_b147_attract` 也有 14,261 次 ⇒ `$1da47` 那枚 far trampoline 在真 bot 动线里是**热**的。
- 页面腿 L3（只取前 8000 帧）实测 `physHits@0x1da47`：A＝**5,472**，B＝**8,208**。
- ★读数口径＝**"是否走到"的存在性证人，不是合法 A/B 等式**：A 侧该地址没有登记地道层例程 ⇒ 走编译 JS 路径，
  B 侧走手写例程 ⇒ 两套实现在入口处调用 `physOf` 的次数本就不同（差 2,736），所以计数不等恰恰说明
  **两侧真的跑的是不同实现**；而**像素与 RAM 探针仍逐帧全同** ⇒ 这两套实现在这 8000 帧内语义等价
  （与 `routine_equiv` 闸门 3643 对同值的口径同一方向）。

## 4. 结论与不覆盖面（诚实边界）

1. **结论（PASS 照登）**＝在真页面·真带子·三条动线·合计 **55,994 个渲染帧**上，committed 陈旧 bundle 与 tip 再生 bundle
   **画面逐帧同值、RAM 探针同值、末帧 PNG 逐字节同值**，且差异地址 `$1da47` 确实在其中一条腿上被走到 5,472 次。
   ⇒ 对开项⑪而言，"再生 bundle 会不会改变玩家所见"这一风险项**目前无正证据**；再生件的额外收益是把
   交付面断言"地道层 919 枚"变成真（页面自报 918→919）并补上 `far_trampoline_deda_da47` 的实现替换。
2. **不可外推**＝页面侧不认 `pokes`/`resets` ⇒ 61 枚带子里只有**纯控制器带**能喂；本批只跑了 2 条带子×≤20,000 帧；
   `--rendered` 面、`translated/js/banks.gen.js`（开项③）与本对拍无关也不在本批覆盖面。
   "陈旧层永远等价"仍无证据——P5e39 已登记：缺的那枚真不在盘上，等价性只能逐块证。
3. **口径坑（新登记）**＝① `m.cpu.physOf` 计数**不能**当 A/B 等式（见 §3）；② 帧号取 `#f − 1`，页面累加器的浮点尾差
   会让个别回调连跑 2 帧 ⇒ 那两帧（本批＝idx 36、1021）没有独立渲染，两侧同形；③ `window.__drive` 是 `index.html`
   原生钩子，用它喂带子比派发键盘事件**更硬**（事件派发受 `f0+1` 匹配与双步进影响，实测 78 键全命中但需带台账）。
4. **生产件零改动**＝本批 bundle 只在 `/tmp/p5e40/clone` 里再生（`git status` 恰 1 行 ` M`，两次独立跑同为
   `767bf9d7e03f671a…`／打印 27,484,511 字符／磁盘 27,762,431 B）；仓内 `dd2-bundle.js` **一字未动**（committed 仍是
   `075e5257bf1c9ced…`）。换交付件＝开项⑪，等批准。
