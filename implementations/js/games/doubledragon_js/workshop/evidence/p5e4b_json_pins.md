# P5e4b · 把"入库读数件＝闸门跑出来的字节"钉成常驻判据（新门 `game_xcheck_neg_json_pins`）

机器读数件：本批不产新读数件，**新造的是一枚门**——`tools/ci_js_battery.sh` 里的 `game_xcheck_neg_json_pins`
台账：`evidence/p5e4b_json_pins.sha256`（2 条裸格式：闸门脚本＋本件）　闸门：同上，新增 1 道（smoke 与 full 同跑，oracle 不在盘时报 NA）
三格反证产物（**不入库**，在 `/tmp/p5e4b_t2/` 下）：`smoke_ctrl.log`／`smoke_ta.log`／`smoke_tb.log` 与各自 `$OUT`

## ① 这批补什么：把一次**人工对拍**抓到的分家变成常驻判据

第二百三十段跑 full 时，我拿 `$OUT/*.json`（闸门刚跑出来的产物）与入库的 `evidence/*.json` 逐字节对拍，
抓到 `p5e3_neg_idiom.json` 差一处：第 5 行 `"maxFirstFail"` 入库件是工具缺省 **300**，闸门产物是 **0**
（闸门传 `EXP_XCHECK_NEG_IDIOM_MAXFF=0`，而该字段会写进 json 顶层）。P5e4a 把入库件改成以闸门参数重导的那枚
（`4055f35c0dc7…` → `8a69619e243b…`），并在段 231⑥／`p5e3_idiom_xcheck.md` §⑦b 留下一条盲区登记：
**当时没有任何一道门比对 `$OUT/*.json` ⇔ `evidence/*.json`**，那处分家是人对出来的，闸门当时全绿。

机理值得写清楚，因为它不是"某人忘了改文件"这么轻：**判据常量会渗进产物**（`EXP_*` → 命令行 → json 字段），
于是"改了仪器或改了判据、却没重导读数件"是一条**通得过的路**——台账是自洽的（台账钉的就是入库件的字节），
产物也是自洽的（它就是当前仪器跑出来的），**只有两者之间的关系没人钉**。所以补的门必须是"逐字节 cmp"，
而不是"比几个关键字段"：比字段等于把同一条缝再留一遍。

## ② 判据（`tools/ci_js_battery.sh` 门 7 的 oracle 分支内）

- 名单四枚：`p5e2_neg_translated`／`p5e2_neg_compiled`／`p5e3_neg_idiom`／`p5e3_neg_idiomspan`；
- 逐枚 `cmp -s "$OUT/$j.json" "evidence/$j.json"`：缺产物 ⇒ 红（指向前置 run 门的日志）；任一枚不同 ⇒ 红，
  并把 `cmp` 的"第几字节第几行"原样打出来（不比字段，见①末）；全同 ⇒ `ok (4/4 枚…)`；
- **枚数本身也是判据**（口径⑥的口径）：实比枚数 `jn` ⇄ 钉值 `EXP_NEG_JSON_N=4` 不等即红。
  否则"名单加到五枚而常量忘改"（或反过来）会少比一枚还照报 `ok`——正是这道门自己要防的那类分家；
- oracle（jsnes）不在盘上时这道门与前 12 道一起报 **NA 且不计入门数**（缺前提不许伪绿，也不许**静默缺席**：
  NA 名单里没这一枚就等于把"我这台机器没跑"记成"跑过没红"，那是假账）。

## ③ 三格反证（CTRL／T-A／T-B）——副本口径先写明白

副本必须是**整仓副本**而不是 workshop 目录副本：`boards/dd2/machine.js:21` 经 `core/cpu/mos6502.js`
（相对 symlink → `implementations/js/machines/cpu/mos6502/mos6502.js`）与 `tools/machine_xcheck.js` 的
`require("../../idiom/index.js")` 两处在 workshop 之外取件 ⇒ 只搬 workshop 会 `MODULE_NOT_FOUND`
（第一版反证就三格全红在 `game_xcheck_tr` 上，红因＝副本缺件，不是牙；照登）。副本里删掉 linked-worktree 的
`.git` 指针 ⇒ 副本不属任何仓 ⇒ `repo_clean` 报 NA ⇒ **副本口径 25 门**（比 git 检出少一枚，与免鉴权副本同口径）。
另外副本起跑前先在自己身上跑一遍固定点（audit→repin→selfsum→`EXP_*`→`p5d8_verify` 绿），
否则副本会被 `ledger_battery` 的 `artifacts_stale` 先拦下——那不是被测腿，是台账没跟着副本字节走。

| 格 | 改了什么 | 期望 | 实测 |
| --- | --- | --- | --- |
| **CTRL** | 未改（整仓副本，pristine） | 25 门 rc=0 | `CI BATTERY ok tier=smoke **gates=25** wall=**64s**`，`game_xcheck_neg_json_pins ok (4/4 枚…)`，`repo_clean NA`，RED 0 行 |
| **T-A** | `evidence/p5e3_neg_idiom.json` 第 5 行 `0`→`300`（**正是段 230 那处分家的历史字节**：sha 回到 `4055f35c0dc7…`），且**台账第 2 行随动重钉**＋固定点重派生 ⇒ 台账链完全自洽 | 只有新门该咬 | **RED `game_xcheck_neg_json_pins`**：`1/4 枚与入库件不同`；诊断行 `…不同：第 90 字节（第 5 行）`；此前 `ledger_battery ok（9 道子门全绿；现钉清单 1280 条 strict 真校）`，普查读数 `ENTRIES 1810／MATCH 1357／MISMATCH 24／MANIFEST 1280` **与未改副本逐字相同** |
| **T-B** | 只把 `EXP_NEG_JSON_N` 改 **5**，名单仍四枚 | 只有枚数守卫该咬 | **RED `game_xcheck_neg_json_pins`**：`实比 4 枚 ≠ 钉值 EXP_NEG_JSON_N=5 ⇒ 名单与常量分家` |

T-A 那一行是本批真正想要的读数：**台账链对这次分家一个字节都没红**（MATCH／MISMATCH／MANIFEST 三数不动，
九子门全绿），也就是说 P5e4b 之前那套闸门对它是瞎的——同一条分家当时在真仓里也是这么过去的。
日志 sha（`/tmp/p5e4b_t2/`，不入库，供事后追认）：CTRL `c5a6be8e49a1…`／T-A `0c2ea8c9a536…`／T-B `a3cb6dba5822…`。

## ④ 本机的正向读数（git 检出）

- `OUT=/tmp/p5e4b_smoke2 bash tools/ci_js_battery.sh smoke` ⇒ **`CI BATTERY ok tier=smoke gates=26 wall=63s node=v22.23.2`**，
  `grep -c '^RED '`＝0，`game_xcheck_neg_json_pins ok (4/4 枚与入库 evidence/*.json 逐字节同)`，`repo_clean ok (与起跑同：5 行既有状态，跑批零新增)`。
  上面那跑落在**新增台账之前**（当时还没有 `evidence/p5e4b_json_pins.sha256`，普查也未随它重派生）；
  台账＋README＋`p5e3_idiom_xcheck.md` §⑦b 追记全部落地后再跑一发 `OUT=/tmp/p5e4b_smoke3`
  ⇒ **`gates=26 rc=0 wall=62s`**、`^RED `＝0 行、`repo_clean ok (与起跑同：13 行既有状态，跑批零新增)`
  ⇒ 加台账与改 README 都不动门数，也不动 `4/4` 那枚 ok。
- `bash tools/p5d8_verify.sh` ⇒ 九子门 rc=0（加台账前后各跑一次，见⑤）。
- **门数账**：`smoke` **26**（git 检出）／**25**（非 git 副本）；`full` **41**／**40**。⇒ 钉在 `f5f48eabe93b…`
  上的那发 **full 39 门 rc=0／wall 4007 s**（段 230，远端导出件口径）**自此降为历史读数**，不得再引为当前字节的证据；
  当前字节（`54f51051d44e…`）下的 full 读数见本批 HANDOFF 段的收尾账（远端导出件重跑）。
- 开发中途存在过一个未入库的中间字节（`3b0637515ce8…`＝只加 cmp 未加枚数守卫与 NA 名单），
  它只见过一次 `ledger_battery` 红（预期的台账级联），从未跑绿也从未提交 ⇒ 不进门数账。

## ⑤ 台账连带账（本批动了谁的字节）

- 新增台账 `evidence/p5e4b_json_pins.sha256`（2 条裸格式）⇒ 普查随固定点（audit→repin→selfsum→收敛）重派生：
  `LEDGERS `154→**155**``／`ENTRIES `1810→**1812**``／`MATCH `1357→**1359**``／`MANIFEST `1280→**1281**``；
  `MISMATCH `24``／`MISSING_ABS 202`／`MISSING_UNCOMMITTED 227`／`OUTSIDE 0`／`AMBIGUOUS 176`／`DECLARE_ONLY 108`／
  `CONFLICTS `15``／`REPIN `15``。普查六件＋`evidence/p5d8b_checksums.txt`＋自校验单 **12 件**一并重派生，
  两遍固定点（第一遍＝加台账后，第二遍＝写入本件读数并重钉本台账第 2 行后）各 **CONVERGED at iter=1**，两遍的普查读数九项逐字相同 ⇒ 本件写自己不扰动普查。
- `tools/p5d8_verify.sh` 的 `EXP_*` 由固定点按现读重钉：`EXP_LEDGERS 154→155`／`EXP_ENTRIES 1810→1812`／`EXP_ENTRY_MATCH 1357→1359`／`EXP_MANIFEST 1280→1281` **四项重钉**，其余八项（MISMATCH 24／MISSING_ABS 202／MISSING_UNCOMMITTED 227／OUTSIDE 0／AMBIGUOUS 176／DECLARE_ONLY 108／CONFLICTS 15／REPIN 15）**一字未动**；它自身的字节随之为 `57b0a48cd590…`（旧 `66fddd201a4a…`），重钉后 `bash tools/p5d8_verify.sh`＝**九子门 rc=0**。
- `tools/ci_js_battery.sh` 字节 `f5f48eabe93b…` → **`54f51051d44e…`**（新增 1 道门＋NA 名单补该门＋抬头门数账）；
  它是跨台账冲突路径的现值钉件（`evidence/p5d8b_checksums.txt`）⇒ 由固定点重派生，不手改。
- `evidence/p5e3_idiom_xcheck.md` 只追加一段 §⑦b 追记（关闭"本批未修"那条盲区登记）⇒ 该台账第 4 行随合法改动重钉；
  `evidence/p5e3_neg_idiom.json`／`p5e2_*` 四枚 json **一字未动**（本批正向读数就是与它们逐字节 cmp 通过的）。
- **一字未动**：`tools/machine_xcheck.js`／`tools/p5e2_game_xcheck_neg.js`（`b7a8705ab345…`）／`../idiom/**`／
  `boards/**`／`core/**`／`tapes/**`／`_tests/**`／`LEDGER.md`（不升格为机器台账，口径照旧）／`.github/**`／`implementations/rust/**`。

## ⑥ 射程与不证明（照登，不得读成已覆盖）

1. **`$OUT` 缺产物那一支没有牙**（②第一条的 `red` 分支）：本轮三格都没有构造"前置 run 门没产出 json"的局面，
   构造它要么摘掉前置 run 门（那是摘腿）要么改仪器；登记为**未测**，不当作已覆盖。
2. **NA 那一支没有牙**：本机 oracle 恒在盘，"oracle 不在盘 ⇒ 这 13 道 NA 且不计数"只由代码路径与抬头口径保证，
   本轮没有真造一台无 oracle 的机器去跑（B 问未答 ⇒ 缺 oracle 的 runner 才是常态，届时首验这条）。
3. 这道门只钉**四枚负对照 json** 的字节相等，**不证明** json 里那些字段语义正确（那是 P5e2/P5e3 各自的 verdict 腿）；
   也不覆盖 full 档独有的产物（两枚长跑 log、p5d2/p5d3 汇总件、突变电池 json）⇒ 那些产物与入库件的字节关系仍是人工对拍。
4. 名单与常量两处仍要**同时**改（枚数守卫只保证分家时红，不保证红在哪一侧）；新增第五枚负对照 json 时若两处都忘改，
   这道门会绿着漏掉它——登记为残余盲区。
5. 本批**不是 CI**：JS 电池在 GitHub Actions 里运行次数仍是 **0**（`.github/**` 一字未动，A 问未答）；
   ③④ 全部是本机/副本读数。issue #2 本批只读未发言，A/B/C 三问仍未获答复，不预支维护者裁决。

## ⑦ P5e7 追记：§⑥ 的第 1／2／4 条已关闭（逐条指到实测）

- **第 1 条（缺产物支无牙）→ 已实测有牙**：仓外 `NODE` 包装器抹掉 `route=idiom-span` 那条腿的 `--json`（仓内字节零改动）
  ⇒ `RED game_xcheck_neg_json_pins 缺产物 …/p5e3_neg_idiomspan.json`，rc=1，其前各门与 `ledger_battery ok (1281)` 全绿。
  注：**本件 §② 那条 `red` 在 P5e7 之后是不可达支**（名册枚数判据先咬），它的牙由那发旧字节读数作证——见 `p5e7_teeth.md` §④⑥。
- **第 2 条（NA 支无牙）→ 已实测有牙**：只给 env `ORACLE` 指向不存在的 jsnes ⇒ rc=0／`gates=12`，13 枚 oracle 族门**逐枚**打印 `NA` 且**含本门**
  ⇒ "缺前提"既没被记成绿，也没被静默省略。它仍不证明 runner 侧的 oracle 供给方式（issue #2 的 B 问未答）。
- **第 4 条（两处同改那一族里"新增读数件没人比"这一支）→ 已关闭**：本门现在把**两侧名册**（`$OUT` 与 `evidence`）按同一条
  glob `p5e*_neg_*.json` 从盘上派生，要求枚数＝`EXP_NEG_JSON_N` 且每枚都在名单里 ⇒ 产物侧／入库侧各多造一枚 `p5e9_neg_extra.json`
  都当场红，且入库侧那枚**不被任何台账钉**（`ledger_battery ok`）⇒ 唯一证人就是本门。判据字节 `54f51051d44e…` → `eb2e51d5d285…`。
- **第 3 条（不证明字段语义正确／不覆盖 full 独有产物）与第 5 条（不是 CI）仍然开着**，本批未动。
  全部构造、红因、副本口径与"不证明"清单见 `evidence/p5e7_teeth.md`。

## ⑧ P5e8 追记：闸门字节再变 ⇒ 本件两行重钉 ＋ §⑦ 第 2 条那处枚数口径自纠

- 本批（P5e8＝NA 名册 ⇄ 门数的语义闭合，新增第 **17** 道门 `na_roster`）又改了 `tools/ci_js_battery.sh`
  ⇒ 本件第 1 行重钉为盘上现读值 `f2989a0394fe…`（旧 `eb2e51d5d285…`；再旧 `54f51051d44e…`／`f5f48eabe93b…` 均已在册）；
  本件自身追加本节 ⇒ 第 2 行随之重钉。**口径不变**：本件钉的是"闸门命令行 ⇄ 入库四枚负对照 json"这件事的判据字节，
  与本批新增的门没有交集（那 13 枚 oracle 族门的字节关系一条没动，四枚 `p5e{2,3}_neg_*.json` 一字未改）。
- **§⑦ 第 2 条那处枚数口径写错了，在此更正**：原文"rc=0／`gates=12`，26 枚 `GATE`＝**13 ok＋13 NA**"——实测那发日志
  （`/tmp/p5e7_logs/na_leg.log`）是 **12 枚 ok ＋ 14 枚 NA**（14＝13 枚 oracle 族＋非 git 副本的 `repo_clean`），
  `gates=12` 与 12 枚 ok 自洽，与"13 ok"不自洽。错因＝那枚数法是**grep 人类可读日志**数 `ok` 字样，而
  `say p5d3_xleg_control "复用已有 …"` 那类 `say` 行的正文里没有 `ok` 字样——同一条错法也会把 full 的 40 枚 ok 数成 39。
  P5e8 的门 17 因此**不 grep 日志**，改比 `say`/`na` 自己落的机器可读名册 `$OUT/gates.tsv`；这类口径错从此当场红。
