# P5e14 · 地道层外壳**其余形状**的突变覆盖＝12 腿 4 角色（issue #2 审核 §4 余项"idiom 其余形状无牙"）

取证时间：2027-01-01（本机 node v22.23.2／workshop=`/tmp/p5b168dev`，HEAD `01876baf`；
所有读数来自落盘 json／`gates.tsv`，非手记；差分仪 `tools/machine_xcheck.js` sha `eacae86f0c72…` **一字未改**，
地道层 `idiom/shell.js` sha `e69b8dc14e2d8926817240291689bee55c0ff7732cadecfbeb8b75aa792e9c75` **一字未改**，`tools/ci_js_battery.sh` sha `f2989a0394fe…` **一字未改**）。
被审的那一句＝`evidence/p5e10_blind_fill.md:105` 照登的审核 §4 余项："**idiom 其余形状的突变覆盖仍空**"。

本批交账：`tools/p5e2_game_xcheck_neg.js` 四条腿 → **十二条腿**（新增 8 枚地道层形状腿），
expect 三种 → **四种**（新增 `BLIND`、**`HANG`**），另加一台"只插行、不改语句"的形状探针
`tools/p5e14_shell_shape_probe.js`，用来把"负对照没红"分成 **按设计等价** / **这条带子没有读数** / **仪器根本没跑完** 三类。
★本批最大的收获是那两枚 `left` 腿：它们**不是**等价、也**不是**没牙，而是**活锁**——旧字节（没有时限）
对这种突变的形状是"这条腿永远跑不完"，既不红也不绿，会一直占着跑批。§⑥ 逐条。

## ① 为什么“没红”必须分三类（口径，不是修辞）

- `EQUIVALENT`＝按设计**不该**被咬，且探针在**这条带子上有正例**（那段代码真的被走到、那条分支真的换了一条路，机器状态仍逐帧相等）。
- `BLIND`＝这条带子上**没有读数**分得开它与正本；**不宣称**设计等价。哪天真被咬住 ⇒ `NOT_BLIND`＝红＝来改分类。
- `HANG`＝突变让复刻侧**停止推进** ⇒ 差分仪**永远不会**打印 `MACHINE XCHECK FAIL`，只会永远跑不完那 600 帧；
  三种既有读数（rc／PASS 标记／首叉帧）**全都拿不到**，只能靠**时限**读到。旧字节没有时限 ⇒ 这类突变在旧口径下不可登记。
- 两条硬规矩随动写进工具：正本那遍超时 ⇒ `POSITIVE_TIMEOUT`（rc=2，不作数）；`CAUGHT`/`EQUIVALENT`/`BLIND` 腿的负腿超时
  ⇒ `NEGATIVE_TIMEOUT`（rc=2）。**绝不允许**把“卡死”记成 `MISSED`/`BLIND`/`EQUIVALENT`——那正是本工具存在的理由要反对的形状（把仪器挂死读成仪器没牙）。

## ② 三区锚点（为什么一枚 `IDIOM_REGION_SHA` 不够）

`const ph=c.physOf(c.pc);`、`if(c.crashed||…||c.pendingIrq) return;`、`if(busy[0]) return;` 这些行在**单区间**与**多区间**
两个 shell 里**各出现一次** ⇒ 整文件不唯一，必须按区域定界；`spanHas` 是多区间专用的第三个区域（单区间外壳不调用它）。

| 区域 | 头行（唯一） | 尾行 | 行数 | 区域整体 sha（现算自盘上字节） |
|---|---|---|---|---|
| `single` | `const lo=spans[0][0], hi=spans[0][1];` | `shell.__idioShell=1;` | 17 | `1977979b796565d5b868b01385bc18ed4fa777e0ec314f3c1da25b942084a358` |
| `multi` | `const shellMulti=function shell_multi(c){` | `shellMulti.__idioShell=1;` | 16 | `59eda21fded94fb68e4eb6c7258c7b5d3d6fb1741fea24e2767b1f6429834e1f` |
| `spanHas` | `function spanHas(spans,p){` | ``  return false;⏎}`` | 4 | `a722cf49f21395ba0b0b50604f70c3e5011cf68a64d41224ba034c9490896f1d` |

★`single` 区 sha 与 P5e3 时期**逐字未变**（`1977979b796565d5b868b01385bc18ed4fa777e0ec314f3c1da25b942084a358`）⇒ 两份入库件 `evidence/p5e3_neg_idiom{span}.json` 里 `mutation.anchor` 的文案
  （`shell.js 单区间外壳区域 sha 1977979b796565d5…`）**不必重导**——本批重跑它们确实 `cmp` 逐字节相同，见 §⑦。
旧的三枚 `IDIOM_REGION_*` 常量已删（`grep -c IDIOM_REGION_`＝`0`），改由 `REGIONS` 三区表统一。

## ③ 十二条腿全表（verdict／突变文本／突变后 sha 全部现读自 json）

| route | expect | 区域 | 实测 verdict | 负腿读数 | 突变后 shell/产物 sha |
|---|---|---|---|---|---|
| `translated` | `CAUGHT` | 编译/直译层 | **`CAUGHT`** | rc=1／首叉帧 133 | `822e3b73f1ed7d9f…` |
| `compiled` | `CAUGHT` | 编译/直译层 | **`CAUGHT`** | rc=1／首叉帧 133 | `81c37d1cdba405f6…` |
| `idiom` | `CAUGHT` | single | **`CAUGHT`** | rc=1／首叉帧 0 | `dfce01dd748b6bec…` |
| `idiom-span` | `EQUIVALENT` | single | **`EQUIVALENT`** | rc=0／首叉帧 None | `86235282e4927a0c…` |
| `idiom-multispan-first` | `EQUIVALENT` | spanHas | **`EQUIVALENT`** | rc=0／首叉帧 None | `c034ba4121314ded…` |
| `idiom-multispan-left` | `HANG` | spanHas | **`HANG`** | SIGKILL@180s | `b10506806fd7932f…` |
| `idiom-multispan-right` | `EQUIVALENT` | spanHas | **`EQUIVALENT`** | rc=0／首叉帧 None | `846cc19845ef133f…` |
| `idiom-multispan-nmi` | `BLIND` | multi | **`BLIND`** | rc=0／首叉帧 None | `bd3e4f07512c82bb…` |
| `idiom-multispan-busy` | `BLIND` | multi | **`BLIND`** | rc=0／首叉帧 None | `f870ea4febcfaec3…` |
| `idiom-single-nmi` | `CAUGHT` | single | **`CAUGHT`** | rc=1／首叉帧 3 | `595e19f4145c8586…` |
| `idiom-single-guard` | `EQUIVALENT` | single | **`EQUIVALENT`** | rc=0／首叉帧 None | `61a898d1a38db33b…` |
| `idiom-single-left` | `HANG` | single | **`HANG`** | SIGKILL@180s | `fb4dd32ec05fdde9…` |

工具字节里 `expect:` 共 **12** 枚（现数自 `tools/p5e2_game_xcheck_neg.js`），四种角色各 4/4/2/2 枚（`CAUGHT`/`EQUIVALENT`/`BLIND`/`HANG`）。
逐腿“有无正例”的依据在 §④（正例＝该形状在这条带子上真的被走到，且突变侧与正本走的是不同分支）；
`translated`/`compiled` 两枚是 P5e2 的语义突变腿（改指令效果，不是形状），留在表里是为了让“12 腿”这本账只有一处来源。

## ④ 形状探针读数（仪器侧读数，不是机器事实）

`node tools/p5e14_shell_shape_probe.js --sb DIR --frames 600 --tape tapes/tape_script.json --buf-every 1000`；
自校验① 插行后删行逐字节回正本＝PASS；自校验② 插行前后两遍差分仪日志逐字节相同＝PASS（`selfcheck={"insertOnly": true, "logsIdentical": true}`）。
shell.js `e69b8dc14e2d8926…` → 插 10 行后 `77609398c637a49f…`；插行前后差分仪都 `PASS`（正本 rc=0）。

| 计数 | 合计 | 分布 | 用来判哪枚腿 |
|---|---|---|---|
| `H`（到站） | 39242 | 单区间 37440（142 枚例程）／多区间 1802（4 枚：`0x1ea7b`=1724 `0x1cdc6`=76 `0x1ff85`=1 `0x1ef1f`=1） | 各腿的共同分母 |
| `REENTER`（重入撞卫兵） | **0** | — | `idiom-multispan-busy` ⇒ **无正例** |
| `GE8`（单次到站走满 8 次） | 20352 | 单区间 18627（73 枚）／多区间 1725（2 枚：`0x1ea7b`=1724 `0x1ff85`=1） | `idiom-single-guard` ⇒ **有正例** |
| `GUARDMAX`（护栏真耗尽 65535） | **0** | — | 正本从不耗尽 ⇒ 护栏那侧的“透明 return”在正本是死支路 |
| `N`（边界上确有挂起 NMI/IRQ） | 374 | **全在单区间**：`0x1fb95`=284 `0x1efd2`=75 `0x1fce1`=15；`N|multi`＝0 | `idiom-single-nmi` 有牙 ⇄ `idiom-multispan-nmi` **无正例** |
| `M`（多区间逃逸） | 1802 | `0x1ea7b`=1724 `0x1cdc6`=76 `0x1ff85`=1 `0x1ef1f`=1 | 每条多区间例程到站都有一次落在所有区间之外 |
| `S`（落在第 ≥1 号区间内） | 1724 | `0x1ea7b|1`=1724 | `idiom-multispan-first` ⇒ **有正例** |
| `FIRSTCELL`（区间首格） | 1961854 | 多区间 3526（`0x1ea7b|0`=1724 `0x1ea7b|1`=1724 `0x1cdc6|0`=76 `0x1ff85|0`=1 `0x1ef1f|0`=1）／单区间 1958328（141 枚） | 两枚 `left` 腿的正例 ⇒ 但结论见 §⑥ |
| `RIGHTCELL`（区间尾后一格） | 1725 | `0x1ea7b`=1724 `0x1ff85`=1 | `idiom-multispan-right` ⇒ **有正例** |
| `PCDUMP`（多区间循环内 pc 直方） | 137282（99 个键） | 尾差分析备用 | 未用作判据 |

名册侧（读盘上 `idiom/index.js` 现算）：`919` 枚例程／**12 枚多区间**（`0x1ea7b` `0x1d9f3` `0x194a7` `0x1d039` `0x1c596` `0x1ec6c` `0x1d99b` `0x1cdc6(3)` `0xab04` `0x1ef1f` `0x1faaa` `0x1ff85`），
本条 600 帧带子上**只有 4 枚多区间到站**（`H|multi` 那 4 枚）⇒ 8 枚多区间例程的形状在此带子上**连一次都没被走到**，
这是 `BLIND` 之外的第二种“覆盖面”缺口，照登不当已覆盖。另：**`913/919` 枚例程满足 `spans[0][0]===entry`**（单区间 901／多区间 12）
⇒ 左界不是可有可无的边界，而是外壳的**承重不变量**（§⑥）。

★读数全量（含 `counts` 逐键）在 `evidence/p5e14_idiom_shapes.json`（sha `d9934cbe1da8ab07…`，476 键）。
`derive:` 口径＝由 `tools/p5e14_shell_shape_probe.js` 在 600 帧 `tapes/tape_script.json`（`--buf-every 1000`）上产出的原始读数，
  经 `/tmp/p5e14/mk_json.py` **派生**（只留可复现字段，不含宿主绝对路径），**不是**第二次仪器跑；
  `counts` 键格式 `<TAG>|<shell>|<physEntry>[|<spanIdx>]`（phys 十进制）；`base.log`＝插行前正本那遍差分仪日志全文；
  `shellPristine`/`shellPatched`＝`idiom/shell.js` 插行前后整文件 sha256；`selfcheck`＝两道闸（`insertOnly` 只插行／`logsIdentical` 插行前后两份日志逐字节相同）。

## ⑤ 探针的两道自校验，以及第一版为什么作废

第一版探针把多区间外壳的逃逸行 `if(!(ph>=0 && spanHas(spans,ph))) return;` **整行换成**“计数 + return”，
看着等价，实际把“区间外那一格”从“外壳交回外层派发”改成了“外壳自己派发那一格”——**而这正是本批要研究的形状之一**。
症状＝两版探针的 `H|multi` 差 20 倍（1802 ⇄ 87），而**两遍差分仪都 PASS**（机器状态没变，变的是**谁来派发**）
⇒ “探针自己也 PASS”根本抓不到这种事。于是立两道闸：①只许**整行插入**（行尾带 `/*P5E14P*/`，删掉带标记的行必须逐字节回到正本）；
②插行前后各跑一遍差分仪，两份日志必须**逐字节相同**。废弃沙箱 `/tmp/p5e14probe{,2,3,4}`（probe3 是污染版，其 `H|multi`/`FIRSTCELL` 不可引）。

## ⑥ 两枚 `left` 腿＝`HANG`：本工具旧字节**必然**漏掉的那一类

| 腿 | 突变 | 冻结点（诊断件实测） | 突变后 shell sha |
|---|---|---|---|
| `idiom-single-left` | 单区间左界 ph<lo -> ph<=lo（例程首格排除＝外壳不再让 gen 平铺快路接管首格） | pc 冻结 `$FF9C`（phys `0x1ff9c`，单区间） | `fb4dd32ec05fdde9…` |
| `idiom-multispan-left` | 区间左界 p>=s[0] -> p>s[0]（区间首格被排除＝外壳少接管一格） | pc 冻结 `$FF85`（phys `0x1ff85`＝`soft_reset_ff85`，多区间） | `b10506806fd7932f…` |

机制（读盘上字节，一字未改）：`applyIdioms` 把外壳装进 `cpu.compiled[entry]`（`boards/dd2/machine.js:140`），
而派发层是 `fn(this); return;`（`core/cpu/mos6502.js:165`）——外壳**不推进 pc 也不加周期**地返回，下一枚 `step()` 又调到**同一枚外壳**。
放松左界恰好把**入口那一格**本身排除出“例程内部”⇒ 外壳一被调用就零进度返回 ⇒ pc/cycles 冻结＝活锁。
（`idiom/shell.js:21`／`:24` 那两条契约注释说的是“重入让位／护栏耗尽都透明 return 绝不 throw”，
它们的前提正是“entry 那一格永远由外壳自己推进”；`913/919` 枚例程 `spans[0][0]===entry` ⇒ 这条前提一旦松开是**整机**冻结，不是边角。）

诊断件（纯诊断，不作证据读数；方法＝往**突变副本**的 shell.js 再插一行打印 pc，`timeout 20` 跑 5 帧）：

```
单区间  rc=124（5 帧都没跑完）  打印 5,835,541 行，distinct 只有 1 种：`SHELLRET lo=0x1ff9c pc=0xff9c`
多区间  rc=124（同上）          打印 5,931,007 行，distinct 只有 1 种：`MULTIRET lo=0x1ff85 pc=0xff85`
```
同一 pc 重复数百万次 ⇒ 不是“慢”，是**不推进**。对照：同一沙箱不插行的正本 600 帧 ≈ 7 s（§⑦ 的标定推算，非另一次计时）。

★**自揪（必须照登）**：这两枚腿在上一段草稿里被记成“仍在跑（突变侧极慢）”，拟钉 `EQUIVALENT`／“待实测”。
本段实测＝**它们永远跑不完**。若无 §① 的时限，本工具的旧字节对它们的输出是“没有输出”，
于是有两个都很难看的结局：跑批挂死，或者被手快的人记成“没咬住＝等价/盲区”。
**没有时限的差分仪负对照，对活锁类突变是零读数**——这一条比那 8 枚腿本身值钱，已写进工具文件头。

## ⑦ 复现口径与耗时（现跑现比）

- 四枚老腿（最终字节重跑 `regress3/`）⇄ 入库件逐字节：`p5e2_neg_translated` SAME／`p5e2_neg_compiled` SAME／`p5e3_neg_idiom` SAME／`p5e3_neg_idiomspan` SAME
  ⇒ 改 expect／加角色／加时限**不进 json**（`timedOut` 只在真超时时才出现），已发布读数件不必重钉。
- 六枚快腿两轮（`legs4/` ⇄ `legs5/`，同一份工具字节）逐字节：`idiom-multispan-first` SAME／`idiom-multispan-right` SAME／`idiom-multispan-nmi` SAME／`idiom-multispan-busy` SAME／`idiom-single-nmi` SAME／`idiom-single-guard` SAME
- 两枚 `HANG` 腿两轮（`--timeout 180`）逐字节：`idiom-multispan-left` SAME／`idiom-single-left` SAME
- 第一轮（10:09Z）与第二轮（10:26Z）的六枚快腿 json **只差 `verdict` 一行**——那两遍之间工具字节变过
  （未钉 phase 的标签从 `EQUIVALENT/NOT_EQUIVALENT` 改成 `BLIND/NOT_BLIND`）。⇒ 字节级可复现的口径只到
  **“同一份工具字节内”**（legs3⇄legs4⇄legs5）；跨字节改动只保证 `positive/negative` 那些**观测量**不变，不保证标签不变。
- 耗时（单遍 600 帧，`--buf-every 1`）：正本 ≈7 s（标定＝32 帧 1.5 s／64 帧 1.8 s ⇒ 固定开销 ≈1.2 s＋≈9.4 ms/帧）；
  六枚快腿 6 路并发一轮 ≈35 s；`idiom-single-nmi` 被咬在帧 3；两枚 `HANG` 腿各 187 s（正腿 ≈7 s＋负腿撞满 180 s 时限）。
- `rerun:`（只重导读数，不重跑长跑）：`python3 -m json.tool /tmp/p5e14/legs5/<腿名>.json`；
  证据件里的读数表由 `/tmp/p5e14/mk_md.py` 从 json 现读生成（手抄数字是本线明令禁止的形状）。
- `run:`（要重出读数）：`node tools/p5e2_game_xcheck_neg.js --route <腿名> --sb <沙箱> --frames 600 --tape tapes/tape_script.json [--timeout 180]`；
  探针：`node tools/p5e14_shell_shape_probe.js --sb <沙箱> --frames 600 --buf-every 1000`。

## ⑧ 未进闸门（明写，不得读成已进）

- 本批**没碰** `tools/ci_js_battery.sh`（sha 仍 `f2989a0394fe…`）⇒ 那 8 枚新腿**只在**本机有读数，
  闸门里跑的仍是原来 4 条负对照腿；门 17 的 glob `p5e*_neg_*.json` 与 `EXP_NEG_JSON_N=4` 一字未动
  （新证据件故意取名 `p5e14_idiom_shapes.json`，不含 `_neg_`，否则门 17 立刻红而门本身不许动）。
- 门数账不变：`smoke 27 门/26 ok`、`full 42 门/41 ok＋1 NA`。
- 排队（下一批）：①把 8 枚腿接进电池——`HANG` 那两枚必须带 `--timeout 60` 之类的短时限，否则每场 full 白等 2×180 s；
  ②新增 expect 角色的**门名册随动**（`_verdict` 那几道 grep 门要跟着加，且门数账要重记）；
  ③`--rendered` 前提仍缺（`translated/js/banks.gen.js` 不在盘，须从 tag `dd2-workshop-final-20261202` 恢复）；
  ④jsnes oracle 如何供进 runner／`.github/workflows` 落位／`tools/machine_xcheck.js:13` 的 oracle 路径可否参数化——A/B/C 三问仍未获答复。

## ⑨ 盲区照登（不得读成已覆盖）

- `EQUIVALENT` 的正例只证明“这段形状在这条带子上被走到且分叉不可见”，不证明设计等价是普遍事实；换带子可能翻案（那正是 `NOT_EQUIVALENT` 该红的时候）。
- `BLIND` 两枚（`multispan-nmi`/`multispan-busy`）＝带子覆盖不到，不是等价；`REENTER`＝0 与 `N|multi`＝0 是**读数 0**，不是“该支路不可能”。
- 8 枚多区间例程（12−4）在这条带子上一次都没到站 ⇒ 多区间外壳的形状覆盖面仍是一小片。
- 探针是**仪器侧**读数（外壳内部计数），不与 jsnes oracle 对拍；oracle 对 RES 路仍未对拍（P5e10 那条照登未变）。
- **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次；本批改 `workshop/**` 会触发 Rust core 构建，但它不读本线字节。
- issues 读数见 commit message 与 HANDOFF 段 236（常令 `/tmp/issues_probe.sh` 落盘；未经用户同意不在 issue 上发言）。
