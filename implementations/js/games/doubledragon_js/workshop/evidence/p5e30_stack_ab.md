# P5e30＝叠加档**乙档**的端到端 smoke 实测＋甲/乙/单档三份字段审计对账

缘起＝`tools/proposals/p5e29_stack/` 交付时**只实测了甲档**（`A smoke`，HANDOFF 段 266 ④）：
乙档补丁 `08_gate_on_B.patch` 只做到"`-p0 --fuzz=0` 整落＋`bash -n` 过＋落地后指纹 `a24beb4af27723ba`"，
`land_stack.sh … B smoke` **从未跑过**，而两档的审计入库件字节只有乙是"按 `p5e26_field_audit.md` §7 预览应是
`CAUGHT=5,BLIND=1`"＝**推断**。本件把那两处推断换成实测。全部本地，非 CI（`.github/**` 一字未动）。

## 1. V1＝`land_stack.sh <root> B smoke` 绿跑（★工装＝仓内字节，未做任何 cp/plant）

| 项 | 实测 |
|---|---|
| 根 | `git archive 2e9ec7ba` 导出副本（非 git ⇒ `repo_clean` NA）；电池基线 `f2989a0394feb82f` |
| 工装字节 | `land_stack.sh 7e75bd49fd5068d1`／`08_gate_on_B.patch 94a55477ded69211`（均＝仓内字节） |
| 第一案台阶 | 乙 `a0c9056ec0182d7d`（由仓内 `p5e25_8legs/land.sh <root> B none` 落出） |
| 叠加落地后 | 电池 `a24beb4af27723ba`（与 `08` 头注释逐字节同）／仪器 `p5e2_game_xcheck_neg.js 0e6a65e894a1c6e0` |
| 固定点 | `CONVERGED_BOTH at iter=1` |
| 电池 | `rc=0`／`CI BATTERY ok tier=smoke gates=29 wall=66s node=v22.23.2`（`06:20:44Z`→`06:21:54Z`） |
| 名册 | `gates.tsv` 30 行＝29 ok＋1 na（na 只有 `repo_clean`）；`na_roster ok（tier=smoke／git=0／oracle=1 ⇒ ok 名册 28 枚逐枚＝期望集）` |
| 第三道门 | `p5e26_field_audit_evidence ok（审计产物 ⇄ 入库件逐字节同／钉值枚数 12）` |
| 收尾 | `STACK_DONE ok mode=B tier=smoke battery=stacked_a24beb4af27723ba field_audit_n=12 battery_rc=0` |

★**新增口径**＝叠加档甲/乙两发的 `gates.tsv` **逐字节同值** `df41fad483a0c53a`（甲＝段 266 S3，乙＝本发）
⇒ 与八枚腿 full 两档同值 `0cb440d5f6dc336a` 同一现象＝**两档差异只在落地字节与读数件，不在门名册**。
★本发 `gates=29`／`wall=66s`，与甲档那发 `gates=29`／`wall=63s` 同门数（差 3 s＝机器上同时有一发 full 在跑）。
★八枚腿的 16 道门在这发的名册里出现 **0** 次 ⇒ 再证"八枚腿全部 full-only"（段 265 ⑤(b)）。

## 2. V2＝负对照 S1c（补齐乙档那一侧的"落地前提"牙，与甲档 S1 对称）

新鲜导出树先 `land.sh <root> B none`（电池 ⇒ `a0c9056ec0182d7d`），再跑 `land_stack.sh <root> B none`：
`rc=1`＋`BASELINE_MISMATCH tools/ci_js_battery.sh got=a0c9056ec0182d7d want=f2989a0394feb82f`，
电池字节**前后同**、`*.rej`＝0 枚 ⇒ 拒绝且零副作用。
驱动器与日志＝`/tmp/p5e278/{run_b.sh,run_b.log,V1.rc,V2.rc,logF_V1,logF_V2a,logF_V2b}`。

## 3. 三份字段审计名册对账（同一支 `tools/p5e26_neg_field_audit.js`，`red` 全 0）

| 名册 | 枚数 | `checks_total` | `verdict` 分布 | 入库件 sha16 |
|---|---|---|---|---|
| 单档 gate（未叠加·现仓内字节） | 4 | 66 | `CAUGHT=3, EQUIVALENT=1` | `5fa3be3b40ff51e0` |
| 叠加甲（八枚腿甲＋三道门） | 12 | 186 | `CAUGHT=4, BLIND=2, EQUIVALENT=4, HANG=2` | `28fa56c5ddf9d851` |
| **叠加乙**（八枚腿乙＋三道门） | 12 | 186 | **`CAUGHT=5, BLIND=1, EQUIVALENT=4, HANG=2`** | **`13fca7c3adc064df`** |

★乙档那行**兑现了 §7 的预览**（`CAUGHT=5,BLIND=1`），但它是**重导后的实测字节**而非预览。
唯一 route 级差异＝`idiom-multispan-nmi`：甲 `BLIND`（`frames=600`，`firstFailFrame=null`）／
乙 `CAUGHT`（`frames=11000`，`firstFailFrame=3043`）；其余 11 条 route 两档判定逐条同。
⇒ **甲/乙之争的实质收益现在有了一份实测**＝乙把这一枚盲区变成有牙（`BLIND 2→1`／`CAUGHT 4→5`）。

## 4. 为什么只有这一枚不同（读代码＋逐枚 sha 立证，不是猜）

八枚读数件 `files/`（乙）⇄ `files_A/`（甲）**逐枚比＝7 枚逐字节同，唯一 DIFF＝
`p5e14_neg_idiom_multispan_nmi.json`**（甲 `87e7ccf4f0937be4`／乙 `5074408b275f669a`）。
机制在乙独有的两枚补丁里：`03_battery_ms_nmi_tape2p.patch` 把这条腿从 600 帧的 `tape_script` 换成
`tapes/tape_2p.json`（`--frames 11000`／`--timeout 300`／`--max-first-fail 3100`）并把判据行从
`VERDICT BLIND` 改成 `VERDICT CAUGHT`＋`firstFailFrame=3043`；`04_instrument_expect_caught.patch`
把仪器 `:110` 的 `expect` 由 `BLIND` 改 `CAUGHT`。⇒ 甲/乙不是"两种口味"，是**同一枚突变的有无牙**。

★**口径（别过度解读第 3 节的 3043）**＝审计门读的是**入库读数件**，而 smoke 档**不跑八枚腿**（第 1 节末行）
⇒ 本发没有重新执行那枚腿，`firstFailFrame=3043` 是从乙档读数件里读出来的**既有实录**（段 259 那次）。
要在**叠加字节**上真跑那枚腿只能跑 `full`，而**叠加 full 至今未跑**（`60/61` 仍是推演）。

## 5. 顺手补上的一个空白＝**新增证据正文默认不受台账钉**（普查规则的边角，现读代码立证）

`tools/p5d8_ledger_audit.js:29`＋`:39`＝台账普查只收 **basename 含 `checksum|sha256`** 的文件
（另排除 `p5d8_` 前缀自指）。⇒ 光加一份 `evidence/xxx.md`，`LEDGERS`/`ENTRIES`/`MANIFEST` **一个都不动**，
九子门与冻结电池也**照绿**＝新证据正文落在台账之外。本批第 3 节那份表要真被钉住，
必须同批加一枚侧车 `evidence/p5e30_stack_ab.sha256`（与 `p5e10_blind_fill.sha256` 同惯例），
加上之后固定点才报 `LEDGERS 166→167`／`ENTRIES 1881→1882`／`MATCH 1432→1433`／`MANIFEST 1341→1342`。

★现读普查规模（同一支 `p5d8_ledger_audit.js` 的口径，`OUT=/tmp` 现算）＝
`evidence/*.md` 共 **242** 份，其中 **154** 份被某个台账钉着、**88** 份不在任何台账里
（近几枚例子：`p5d8b_full_rerun.md`、`weapon_findings_{2,3}.md`、`p5c{1,2,3,7,17}_*.md`）；
**p5e 系列未受钉＝0**（本系列一直配侧车）。⇒ **开项**：那 88 份要么补侧车，要么显式声明"正文不入台账钉"，
不能留着让"九子门绿"被误读成"所有证据正文都被钉"。本批不动它们（改判据面太大，另批处理）。
