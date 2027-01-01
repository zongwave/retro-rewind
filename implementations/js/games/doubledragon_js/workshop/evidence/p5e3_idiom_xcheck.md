# P5e3 · 地道层（G2 idiom）接进负对照；并把 `--rendered` 那层的"无牙"改判为"前提缺失"

机器读数件（本批两件，**按闸门命令行**逐字节可复现）：`evidence/p5e3_neg_idiom.json`／`evidence/p5e3_neg_idiomspan.json`（前者由 P5e4a 以闸门参数 `--max-first-fail 0` 重导出＝`8a69619e243b…`；旧入库件把该字段记成工具缺省 300 ⇒ 与闸门产物差第 5 行，见 §⑦b）
台账：`evidence/p5e3_idiom_xcheck.sha256`（4 条裸格式）　仪器：`tools/p5e2_game_xcheck_neg.js`（P5e2 那件，本批扩到四腿）
闸门：`tools/ci_js_battery.sh` 新增 4 道（`game_xcheck_neg_idiom`／`_idiom_verdict`／`game_xcheck_neg_idiomspan`／`_idiomspan_verdict`）
差分仪本体：`tools/machine_xcheck.js`（**一字未改**）　被测层：`../idiom/**`（**一字未改**，突变只发生在沙箱副本上）

## ① 这批补什么

第二百二十七/二十八段自己记着一条射程："有牙的只有 translated／compiled 两条翻译路线，
`--rendered` 与 `--idiom` 两层本批无牙"。本批把其中 **idiom 那层的牙补上**，并给同一层配一枚
**判据相反**的门；顺带把 `--rendered` 那句话**改判**——它不是"无牙"，是**根本起不来**（见⑤）。
issue #2 的关系照登（**写完后又变了，故按现读改**）：写这段时现读是 open／comments=2／
`updated_at=2026-12-31T16:35:54Z`；本批收尾时复查＝open／**comments=3**／
`updated_at=2027-01-01T00:58:42Z`，第 3 条是维护者对 **P5e2** 的审核（判定"P5e2 通过；Issue #2 不关闭"），
其"重要限制"第 3 条点名 `--rendered` 与 `--idiom` 两层尚无等价差分/负对照，并把"扩展 rendered/idiom"
列为下一步。⇒ 本批正是那条清单里 **idiom 那一半**的兑现，`--rendered` 那半本批只改判为
**前提缺失（NA）**（见⑤），没有假装补上。A/B/C 三问在那条评论里仍是"未得到答复"，
本批**不预支**维护者的裁决，也**没有**在 issue 上发言。

## ② 地道层的形状决定了两类突变（这是本批判据为什么会有相反的两种）

读 `../idiom/`（21 件／728 KB／919 条例程登记）得到的形状：

- 域模块（`timing.js` 等 19 件）**只声明元数据**：`name`／`entryPhys`／`spans`／`doc`；
- 实现全在公共外壳 `idiom/shell.js` 的 `makeShell`：每例程装配期生成一个专属特化闭包；
- 外壳循环里**指令语义仍然交回编译派发**——`const fn=c.compiled[ph]; if(fn) fn(c); else c.step();`，
  外壳自己只管三件事：重入位、帧尾/中断边界、**span 归属判定**。

⇒ 于是"改地道层"分两类，判据必须相反：

| 类别 | 改的是什么 | 差分仪**应该** | 本批的门 |
| --- | --- | --- | --- |
| 语义突变 | 外壳**怎么派发**（拿什么键去查编译表） | 咬住（退 1，首叉帧 0） | `game_xcheck_neg_idiom` |
| 等价突变 | 例程 **span 边界**（尾后那一格归谁） | **不**咬（两侧仍逐帧逐像素全等） | `game_xcheck_neg_idiomspan` |

第二类的判据是 `VERDICT EQUIVALENT`（正本绿＋负腿也绿）。它不是"这条牙钝了"，而是把
**"地道层的 span/边界按设计语义透明"** 这句结论钉成一条会响的门：哪天真被咬住
⇒ `NOT_EQUIVALENT` ⇒ rc=1 ⇒ 那句结论过期了。没有这枚反向门，将来"MISSED"只会被读成仪器坏了。

## ③ 配方（区域锚，不是整文件锚）

突变点是 `idiom/shell.js` 里 `makeShell` 的**单区间外壳**（`spans.length===1` 那条分支）。
定位靠一对锚：区域头 `const lo=spans[0][0], hi=spans[0][1];`（全文件唯一）＋区域尾标记
`shell.__idioShell=1;`（取头之后的第一次出现），整段区域的 sha256 一并钉住
（`1977979b796565d5b868b01385bc18ed4fa777e0ec314f3c1da25b942084a358`，区域 613 字节）。

| 腿 | 区域内替换 | 期望 |
| --- | --- | --- |
| `--route idiom` | `const ph=c.physOf(c.pc);` → `const ph=c.physOf((c.pc+1)&0xffff);` | `CAUGHT`，首叉帧钉 **0** |
| `--route idiom-span` | `if(ph<lo||ph>=hi) return;` → `if(ph<lo||ph>hi) return;` | `EQUIVALENT` |

**为什么非要按区域定位（踩过的坑）**：`const ph=c.physOf(c.pc);`、`if(c.blockStop && c.blockStop()) return;`、
`if(fn) fn(c); else c.step();` 这三行在**单区间外壳与多区间外壳里各出现一次**，整文件不唯一。
用"头尾锚＋N 个字符窗口"曾经漏进多区间外壳——那是另一层语义（`spanHas` 线性扫），改它会污染读数。
现在区域整体 sha 一钉，外壳内部任何与突变点无关的漂移都会先以 rc=2 响亮报错，不会静默改错地方。

**沙箱为什么必须下沉一层**：`machine_xcheck.js` 挂地道层写的是
`require("../../idiom/index.js")`（相对 `tools/` 往上两级）。所以沙箱形状是
`$SB/x/tools/machine_xcheck.js` ＋ `$SB/idiom/**`（真副本，随沙箱一起删）⇒ 差分仪从 `$SB/x/tools`
往上两级正好取到**副本**，仓内 `idiom/**` 一个字节都不碰。四条腿一律下沉，形状一致。

## ④ 读数（2027-01-01，本机 linux arm64／node v22.23.2／nproc 160；带子 `tapes/tape_script.json`／600 帧）

正本（沙箱未突变，`--compiled --idiom`）：

```
compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892 idiom: 919 例程
frame 599: ok (29789 cyc)
编译 JS 执行的指令≈6385148 解释器(RAM 存根) 5356  编译块 194943
MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=600)   rc=0／wall 5.95 s
```

地道层真的在承担负载，不是挂着当摆设：同一带同一帧数，`--compiled` 单开打 `编译块 6385148`，
加上 `--idiom` 变成 `编译块 194943`（**−96.95%**）⇒ 九成以上的块入口改由例程外壳的 gen 函数直接执行。

| 腿 | rc | 判据读数 | 墙钟（含正本一次） |
| --- | --- | --- | --- |
| `--route idiom` | 0（工具） | `VERDICT CAUGHT`；负腿 rc=**1**／`MACHINE XCHECK FAIL`／首叉帧 **0**；形状＝`frame 0: crash O=null M=Error: game crashed (KIL) at pc=$ff9d`（oracle 没崩，复刻侧上带第 0 帧即死机） | 7.2 s |
| `--route idiom-span` | 0（工具） | `VERDICT EQUIVALENT`；负腿 rc=**0**／`MACHINE XCHECK PASS`／`buf checks=600`／`firstFailFrame=null` | 12.0 s |
| （旁证）`--route translated` | 0 | `VERDICT CAUGHT`／首叉帧 133 ＝ P5e2 原读数**未漂** | 7.4 s |
| （旁证）`--route compiled` | 0 | `VERDICT CAUGHT`／首叉帧 133 ＝ P5e2 原读数**未漂** | 8.8 s |

两条旧腿的 json 与已入库件**逐字节相同**（`ec975b9c7c174f0b…`／`ea4d5fa152e18175…`）：本批把沙箱下沉、
把 `applyMutation` 分派重写了一遍，但没有往 json 顶层加任何键（`flags`／`expect` 只进 stdout）⇒
那两本已发布台账不必重钉。这是"改仪器不改账"的现场版，不是运气：工具里留了注释钉这条约束。

等价突变那条腿**不是死路**（否则"咬不住"毫无价值）。一次性探针在沙箱副本的 span 判定前插一枚计数，
只数 `ph===hi` 那一格（探针件不入库，机理＝`--require` 预载一个 exit 钩子把计数写盘）：

```
TOTAL hits=4845  distinct 例程入口=27
top：$1cee0:1024, $14789:591, $14196:578, $1fdf0:578, $1fb91:467, $14245:350, $1420b:208, $1421e:208 …
（同一探针插进 600 帧正本，差分仪仍 rc=0／PASS／buf checks=600 ⇒ 计数本身没改变语义）
```

⇒ 那格在 600 帧里被走到 **4845 次、跨 27 个例程入口**，改它之后 600 帧逐帧逐像素仍与 oracle 全等。
这才叫等价：**被执行到的**等价。

## ⑤ `--rendered` 那层：不是"无牙"，是"路线起不来"（改判，并修 README）

实测（本检出、仓内字节）：

```
$ node tools/machine_xcheck.js 30 --translated --rendered     → node_rc=1
Error: Cannot find module '.../workshop/translated/js/banks.gen.js'
Require stack: - .../workshop/boards/dd2/machine.js
MACHINE XCHECK 行数：0
```

`translated/js/` 这个目录在当前检出里**不存在**（`ls` 直接报没有那个文件或目录），`banks.gen.js`
也不在 `HEAD` 的对象库里。而 `README.md:191` 早就写了它"已瘦身移除，历史在 git tag
`dd2-workshop-final-20261202`"——同一个 README 的 `:213` 却还在教人"再加 `--rendered`"。
**README 自己前后矛盾**，本批把 `:213` 那句改成现值（注明跑不起来＋需先从 tag 恢复产物）。

口径改判：段 228⑦ 说"`--rendered` 与 `--idiom` 两层无牙"，对 `--rendered` 是**低估**——
无牙＝仪器能跑但咬不住；实际是**前提缺失（NA）**。两者在账上不是一回事：前者要补牙，
后者要先有产物。本批**没有**给 `--rendered` 配牙，也**没有**从 tag 恢复产物（那是另一批的账，
且恢复一份被判定瘦身移除的生成件需要先说清它为什么被移除）。

## ⑥ 门数账（改判据）

- smoke：21 → **25** 道（git 检出）／20 → **24**（免鉴权副本，`repo_clean` 报 NA）；新增 4 道＝
  `game_xcheck_neg_idiom`／`game_xcheck_neg_idiom_verdict`／`game_xcheck_neg_idiomspan`／`game_xcheck_neg_idiomspan_verdict`。
- full：36 → **40**（git）／35 → **39**。
- verdict 门除 `VERDICT` 串外还钉 `idiom 例程=919`（差分仪自报）与首叉帧／`failMarker=false firstFailFrame=null`
  两型形状——**先证明外壳挂上了，再谈结论**，否则"没咬住"可能只是 `--idiom` 根本没生效。
- oracle（jsnes）不在盘上时这 4 道与 P5e2 那 10 道同一口径：一律 **NA 且不计入门数**。
- 本批当前字节下实测（作者本机，**非 CI**）：`smoke` **25 门 rc=0**（连跑两轮 `gates=25`，
  wall 61 s／64 s＝本机抖动；`CI BATTERY ok tier=smoke gates=25 wall=…s node=v22.23.2`；
  四道新门逐枚为
  `game_xcheck_neg_idiom`／`_verdict`／`game_xcheck_neg_idiomspan`／`_verdict` 全 `ok`，
  同轮 P5e2 那 8 道仍 `ok` 且首叉帧 133 未漂，`ledger_battery` 的 9 道子门全绿）。
  **这是 git 检出**⇒ `repo_clean` 计数在内＝25；免鉴权副本口径应报 24（本批未另跑副本）。
  本批**未**重跑 `full`（含 40 门的 full 账仍是欠账，见⑨第 5 条）。
- 改完 `tools/ci_js_battery.sh` 字节（现 `f5f48eabe93b…`，旧 `d5b7b646ad74…`）⇒ 钉在旧字节上的
  `smoke 21 门`／`full 35 门（非 git）／wall 3983 s` **降为历史读数**，不得再引为当前字节的证据。

## ⑦ 复现

```
cd implementations/js/games/doubledragon_js/workshop
node tools/machine_xcheck.js 600 --compiled --idiom --buf-every 1 --tape tapes/tape_script.json   # PASS／idiom: 919 例程
node tools/p5e2_game_xcheck_neg.js --route idiom --sb /tmp/sb_idiom --frames 600 \
     --tape tapes/tape_script.json --max-first-fail 0 --json /tmp/p5e3_neg_idiom.json             # VERDICT CAUGHT rc=0
node tools/p5e2_game_xcheck_neg.js --route idiom-span --sb /tmp/sb_span --frames 600 \
     --tape tapes/tape_script.json --json /tmp/p5e3_neg_idiomspan.json                            # VERDICT EQUIVALENT rc=0
bash tools/ci_js_battery.sh smoke                                                                  # 25 门
```

入库两件＝上面两个 `--json` 的产物（本件④那两条墙钟来自顺序跑的一轮，与并行那轮逐字节同）。

### ⑦b 一次自揪（P5e4a，2027-01-01）：文档命令 ≠ 闸门命令行

第二百三十段拿 full 跑批产物 `$OUT/*.json` 与入库件对拍：`p5e2_neg_translated`／`p5e2_neg_compiled`／`p5e3_neg_idiomspan`
**三枚逐字节同**，本件那枚**差一处**——第 5 行 `"maxFirstFail"` 入库件是 **300**（`tools/p5e2_game_xcheck_neg.js:67` 的缺省），
闸门产物是 **0**（`tools/ci_js_battery.sh` 传 `EXP_XCHECK_NEG_IDIOM_MAXFF=0`，而该字段会写进 json 顶层）。
⇒ 原来那句"逐字节可复现"只对**本文档的命令**成立，对**闸门自己的命令行**不成立；`idiom-span` 之所以没差＝它的闸门上界恰好也等于缺省 300。
处置＝以**闸门参数**重产 `evidence/p5e3_neg_idiom.json`（`4055f35c0dc7…` → **`8a69619e243b…`**，其余 26 行一字未动），
并与两枚独立产物对拍＝full 产物 `/tmp/p5e4_fullout_1798768510/p5e3_neg_idiom.json` 与本机重跑件**逐字节同**；本文档 §⑦ 命令补 `--max-first-fail 0`。
仪器字节未动（`b7a8705ab345…`）⇒ P5e2 那两件 json 不受影响，其台账两行也不动。
**登记盲区（本批未修）**：没有任何一道门比对 `$OUT/*.json` ⇔ `evidence/*.json` ⇒ 这个差是**人工对拍**抓到的，不是闸门抓到的。
长效解＝补一道 `game_xcheck_neg_json_pins`（四枚逐字节 `cmp`，oracle 不在盘时 NA），代价＝`tools/ci_js_battery.sh` 换字节 ⇒ 已发表的 full 读数降为历史＋重跑一发 full。

**追记（2027-01-01，P5e4b）：上面这条"本批未修"的盲区登记已关闭。**那道门落地为 `tools/ci_js_battery.sh`
的 `game_xcheck_neg_json_pins`（四枚逐字节 `cmp`＋枚数守卫＋oracle 不在盘时 NA），并由三格反证验过牙：
未改副本 25 门绿；**把本件第 5 行改回历史值 300 且台账行随动重钉**（⇒ 台账链九子门全绿、普查三数一个不动）
仍被这道门咬住（`1/4 枚与入库件不同`／第 90 字节第 5 行）；只改常量 `EXP_NEG_JSON_N=5` 也被枚数守卫咬住。
代价照登且已兑现：`tools/ci_js_battery.sh` 换字节 `f5f48eabe93b…` → `54f51051d44e…` ⇒ 钉在旧字节上的
`full 39 门 rc=0／wall 4007 s` 降为历史读数，门数账改为 smoke 26／25、full 41／40。全文见 `p5e4b_json_pins.md`。

## ⑧ 台账连带账（本批动了谁的字节）

- 新增台账 `evidence/p5e3_idiom_xcheck.sha256`（4 条裸格式：仪器件＋两件 json＋本 md）
  ⇒ 普查 `LEDGERS 153→154`／`ENTRIES 1806→1810`／`MATCH 1355→1359`／`MANIFEST 1278→1282`；
  `MISMATCH 22`／`MISSING_ABS 202`／`MISSING_UNCOMMITTED 227`／`OUTSIDE 0`／`AMBIGUOUS 176`／
  `DECLARE_ONLY 108`／`CONFLICTS 15`／`REPIN 15` **不变**。`tools/p5d8_verify.sh` 的 `EXP_*` 随固定点
  （audit→repin→selfsum→收敛）重钉，普查六件＋`evidence/p5d8b_checksums.txt`＋自校验单一并重派生。
- `evidence/p5e2_game_xcheck.sha256` 第 1 行随仪器件字节改钉（`745e75f207fc…` → `b7a8705ab345…`）；
  该台账第 2/3 行（两件旧 json）**不动**——它们与重跑件仍逐字节同（见④）。
- `tools/ci_js_battery.sh` 字节变（`d5b7b646ad74…` → `f5f48eabe93b…`）⇒ 它同时是跨台账冲突路径的
  现值钉件（`evidence/p5d8b_checksums.txt` 第 3 行）⇒ 由固定点重派生，不手改。
- **一字未动**：`tools/machine_xcheck.js`（被两本台账钉住）／`../idiom/**`／`boards/**`／
  `translated/blocks.json`／`game/gen/dd2.prg.gen.js`／`tapes/**`／`_tests/**`。
  突变只发生在 `$SB` 下的副本，跑完连沙箱一起删。

## ⑨ 射程与不证明（照登，不得读成已覆盖）

1. **`--rendered` 仍无牙**（现在是"前提缺失"，见⑤）；多区间外壳（`spanHas` 那条分支）**也没有牙**
   ——本批两枚突变都在单区间外壳里，多区间外壳坏了我不知道。
2. **一枚突变≠覆盖度**：本批仍是"这台差分仪对地道层能咬"的存在性证明，不是地道层的突变电池；
   919 条例程里本批只碰了外壳这一处（外壳是 919 条共用的，但**每个例程各自的 span**没逐条验）。
3. **等价突变只钉了右界**（`ph>=hi`→`ph>hi`）；左界 `ph<lo`、重入位 `busy[0]`、护栏 65536、
   帧尾/中断那四条"外壳形状"没有对应的等价或语义突变门。
4. **smoke 只 600 帧**＝标题／开场段；地道层在玩法段（`tape_play_l8` 100000 帧）上没有负对照，
   full 档那两条长跑腿跑的是 `--translated`／`--compiled`，**不带 `--idiom`**。
5. **full 未重跑**：本批只跑了 smoke。含 4 道新门的 `full`（40 门／非 git 39 门）读数仍是欠账。
6. **CI 里仍不跑**：`.github/workflows/**` 本批一字未动 ⇒ JS 电池在 Actions 里的运行次数**仍为 0**；
   oracle 供进 runner 的问题（issue #2 的 B 问）没解决，届时这 14 道差分门在 CI 里全 NA。
7. `firstFailFrame=0` 是**钉住的读数**：带子/机器/翻译表任何改动都可能让它红＝设计意图，
   但红时先怀疑配方（配方漂移的工具自己退 2，两者可分）。
8. 本批**零新带、零玩法结论**；`LEDGER.md` 的逐帧 byte-exact 结论不因本批升格。
9. `BLIND 5+5` 那两格旧账未清（照登）。

## ⑩ 自纠账（写工具过程中踩的，照登）

- 原型阶段先给 `--route` 表加了 `flags`／`expect` 两个字段并**顺手写进 json** ⇒ 那两件已入库的
  P5e2 json 立刻不能逐字节复现（台账立刻会红）。撤回：这两个量只进 stdout，json 顶层键集不变，
  并在代码里留一条注释钉住这条约束。**派生件的键集也是台账的一部分**，不只是值。
- 第一版把区域锚写成"头＋1200 字符窗口"，窗口漏进多区间外壳 ⇒ 锚点计数变成 2 或替换错位。
  改成"头＋头之后第一次出现的尾标记"，并把区域整体 sha 钉死（③）。
- 等价腿第一次只有"没被咬"这一个事实，差点就这么入库——那正是死路也能做出的读数。
  补了 `ph===hi` 计数探针（4845 次／27 个入口）才让它成为**证人**（④）。教训：**负面读数必须配
  "这段代码被执行到"的正读数**，否则等价变异与死代码不可分。
- 墙钟别读反：`idiom-span` 12.0 s 比 `idiom` 7.2 s 贵，**不是**因为等价突变更贵，而是它的负腿
  **跑满了 600 帧**（判据就是"两侧仍全等"），而 `idiom` 的负腿在**第 0 帧**就崩了退出。
  同理两条 CAUGHT 腿（7.4／8.8 s）都比"两次正本"便宜。首叉越早的腿越省墙钟＝**这枚牙咬得越早起作用**，
  ④那张表的墙钟列要连着一列"负腿实际跑了多少帧"一起读。
- 并行跑（四条腿同时）与顺序跑的墙钟不是一回事（并行整批 25 s 全完，顺序 35.4 s）⇒ ④用**顺序**那轮，
  并行的数字不能当单腿成本引用。
