# P5e8 牙表：第 **17** 道门 `na_roster`（NA 名册 ⇄ 门数的语义闭合）

- 判据字节：`tools/ci_js_battery.sh` **`f2989a0394fe…`**（旧 `eb2e51d5d285…`；再旧 `54f51051d44e…`／`f5f48eabe93b…` 已在册）。
- 台账记账＝`HANDOFF.md` 第二百三十四段。
- **本件全部 ok／rc／RED 都是本机 node v22.23.2 与整仓副本的读数，不是 CI**：`.github/**` 一字未动 ⇒ JS 电池在
  GitHub Actions 里的运行次数仍是 **0**（issue #2 的 A/B/C 三问未答，本批不预支裁决）。

## ① 缘起（不是自选题）

issue #2 第 4 条审核（`2027-01-01T06:08:28Z`）"必须保留的限制"第 **3** 条＝**保持 oracle 缺失时 NA 显式可见，避免将 NA 计入 PASS**。
旧口径里"NA 不计入门数"只活在注释里：`na()` 既不登记名册，收尾行 `gates=$NG` 也没有任何期望值 ⇒ 三支静默漂移**都无牙**：

1. `na()` 被改成计数 ⇒ NA 混进 PASS（最坏的一支：把"我这台机器没有 oracle"读成"N 道门通过"）；
2. 某枚 ok 门退化成 NA ⇒ 前提悄悄丢了，门数少一枚而没人问；
3. 某枚门整条不执行（摘腿）⇒ 门数同样少一枚，与上一支**同形**，只看 `gates=` 分不开。

## ② 判据（做什么／不做什么）

- `say()`／`na()` 各追加一行**机器可读**记录到 `$OUT/gates.tsv`（`ok\t<门名>`／`na\t<门名>`）；跑批开跑先 `: >"$OUT/gates.tsv"`（见 §⑥a）。
- 五族名册**逐枚**写死在脚本里并各钉枚数：`NA_CORE_GATES`＝12／`NA_ORACLE_SMOKE_GATES`＝13／`NA_ORACLE_FULL_GATES`＝2／
  `NA_D2_GATES`＝6／`NA_D3_GATES`＝7（`repo_clean` 不在任何族里：git 检出算 ok、非 git 算 NA＝唯一允许的族外 NA）。
  名册⇄钉值自校（改名册不改进数＝红），三族名册已用**三份历史日志逐枚验过**：`/tmp/p5e8_fullout_1798782107/run.out`
  41 枚（40 ok＋`repo_clean` NA）⇄ 五族并集 40 枚＋`repo_clean` **集合相等**；`/tmp/p5e7_logs/new_ctrl.log` 26 枚、
  `na_leg.log` 26 枚的差集恰为 full 档独有那 15 枚＋`repo_clean` ⇒ 无漏登、无重复（各族 `枚数⇄去重枚数` 12/13/2/6/7 全等）。
- 期望集按 **tier × git × oracle** 三元组合成，与盘上派生的 `gates.tsv` 比集合，五支红因：允许族 NA 静默缺席／
  NA 名册外多出一枚／ok 名册少一枚（摘腿或退化成 NA）／ok 名册多出一枚／`ok 行数 ≠ 去重枚数`（一发之内同一枚被数两次）；
  另两支门数账：`NG ≠ ok 行枚数`（⇒ NA 被计入门数）、`NG ≠ 期望 ok 名册枚数`。
- **只读 `gates.tsv`，不 grep 人类可读日志**（§⑥b）。门 17 自身不在期望集里——它在检查之后才 `say`，故它自己不可能替自己作证。

## ③ 副本口径（先写机理，否则读数会被误读成"牙"）

- 基副本＝整仓 `cp -a /tmp/p5b168dev /tmp/p5e8_copy/base` 后把 linked-worktree 的 `.git` **指针件挪走**
  （`mv` 成 `/tmp/p5e8_copy/base.gitpointer.moved`，留证据非删除）⇒ 不属任何仓 ⇒ `repo_clean` 走 NA。
  整仓是必须的：workshop 之外取件两处（`boards/dd2/machine.js:21` → `core/cpu/mos6502.js` 相对 symlink；
  `tools/machine_xcheck.js` 的 `require("../../idiom/index.js")`）。
- 基副本自洽证据：`bash tools/p5d8_verify.sh` **九子门 rc=0**（`/tmp/p5e8_logs/base_verify.log`）⇒ 副本自己站在固定点上。
- 六格突变都改**被钉的脚本字节** ⇒ 不随动必然先红在 `ledger_battery`（那不是你被测门的牙）。每格造完突变后跑
  副本内固定点（`fpA`）→ `set_exp`（`EXP_ENTRY_MATCH 1360→1359`／`EXP_ENTRY_MISMATCH 24→25`，因源台账
  `evidence/p5e4b_json_pins.sha256` 第 1 行仍 declaring 突变前的 sha ⇒ 该条目转 MISMATCH）→ `fpB`；
  六格读数**逐字相同**：`fpA CONVERGED at iter=2`／`fpB CONVERGED at iter=1`／
  `LEDGERS 156 ENTRIES 1813 MATCH 1359 MISMATCH 25 MISS_ABS 202 MISS_UNC 227 OUTSIDE 0 AMBIG 176 DECL 108 MANIFEST 1282 CONFLICTS 15`
  ⇒ 六格内 `p5d8_verify` 九子门各 **rc=0**（`/tmp/p5e8_logs/<格>.verify.log`）⇒ 那些 RED 只可能来自门 17。
- 突变一律 python 锚字替换且断言 `count==1`（全角/半角锚字肉眼不可分，见 §⑥c），改完 `bash -n` 复验。

## ④ 九格读数（`^GATE ` 行枚数＝ok 行＋NA 行；`gates=` 只数 ok）

| 格 | 口径 | rc | `gates=` | NA 枚 | 首条判定 |
|---|---|---|---|---|---|
| `na_ctrl` | **git 检出**／oracle 在盘 | 0 | **27** | **0** | `CI BATTERY ok tier=smoke gates=27 wall=63s`；`na_roster ok (tier=smoke／git=1／oracle=1 ⇒ ok 名册 26 枚逐枚＝期望集，NG=26；NA 名册 0 枚)` |
| `na_copy_ctrl` | 非 git 副本／oracle 在盘 | 0 | **26** | **1** | `gates=26 wall=61s`；`na_roster ok (git=0／oracle=1 ⇒ ok 名册 25 枚…；NA 名册 1 枚全在允许族内：repo_clean)` |
| `na_nooracle` | 非 git 副本／**只给 env** `ORACLE` 指向不存在的 jsnes（仓内字节零改动） | 0 | **13** | **14** | `gates=13 wall=13s`；14 枚 NA **逐枚**打印（13 枚 oracle 族＋`repo_clean`）⇒ 审核 §4 第 3 条正面交账：**NA 既不计入门数，也不静默缺席** |
| `na_counted` | 副本＋`na()` 里加 `NG=$((NG+1))` | 1 | — | — | `RED na_roster 门数 NG=26 ≠ gates.tsv 的 ok 行枚数 25 ⇒ 有 NA 被计入门数＝把【前提缺失】读成 PASS；门数 NG=26 ≠ 期望 ok 名册枚数 25` |
| `na_spoof` | 副本＋`na()` 写 `ok\t` | 1 | — | — | `RED na_roster 允许族的 NA 静默缺席（repo_clean）…；ok 名册多出一枚（repo_clean）…；门数 NG=25 ≠ gates.tsv 的 ok 行枚数 26 …` |
| `na_demote` | 副本＋`say game_xcheck_neg_json_pins` → `na …` | 1 | — | — | `RED na_roster NA 名册外多出一枚（game_xcheck_neg_json_pins）…；ok 名册少一枚（game_xcheck_neg_json_pins）…；NG=24 ≠ 期望 25` |
| `na_dropgate` | 副本＋注释掉 `allgrep game_xcheck_tr_buf` | 1 | — | — | `RED na_roster ok 名册少一枚（game_xcheck_tr_buf）⇒ 该门整条没执行（摘腿），或它退化成了 NA；NG=24 ≠ 期望 25` |
| `na_extrafamily` | 副本＋门 17 之前插 `na p5e9_na_extra` | 1 | — | — | `RED na_roster NA 名册外多出一枚（p5e9_na_extra）⇒ 新的【前提缺失】必须显式进名册并在 HANDOFF 记账` |
| `na_rostercount` | 副本＋`EXP_NA_CORE_N 12→11`（名册不动） | 1 | — | — | `RED na_roster CORE 名册枚数 12 ≠ 钉值 11` |

- **红因落点对表**：`na_counted`→门数账支／`na_spoof`→缺席＋多出一枚两支同时咬／`na_demote`→族外 NA＋少一枚两支同时咬／
  `na_dropgate`→只咬"少一枚"／`na_extrafamily`→只咬"族外多一枚"／`na_rostercount`→名册自校支。
  六支红因各不重复 ⇒ 不是"一条万能红"顶替六格。
- 副证（不算门 17 的牙，算台账链的牙）：突变不改台账随动 ⇒ 六格之一实测先红在 `ledger_battery`→`artifacts_stale`
  （段 233③ 与本批 `na_*` 首轮各抓到过一发真实读数，故 `chain` 不是装饰）。

## ⑤ 门数账（易主）

`smoke` **27**（git）／**26**（非 git）；`full` **42**／**41**。oracle 不在盘：`smoke` **14**（NA 13）／**13**（NA 14）；
`full` **27**（NA 15）／**26**（NA 16）。⇒ 钉在 `eb2e51d5d285…` 上的 `full 40 门 rc=0／wall 3959 s`（段 233 那发远端导出件）
**自此降为历史读数**，不得再引为当前字节的证据；当前字节的 full 复跑账见 HANDOFF 第二百三十四段。

## ⑥ 本批自己踩的三处仪器坑（照登，别学）

- **(a) `$OUT` 复用 ⇒ 门 17 假红**。第一版没清空 `gates.tsv`，同一目录复跑让上一发的门行累积：实测
  `/tmp/p5e8_out/ctrl/gates.tsv` **37 行 ⇄ 去重 26 枚** ⇒ `RED na_roster … 同一枚门被数了两次`。
  那发红是**仪器错**不是被测对象的错（`$OUT` 复用是文档写明的常见用法）⇒ 修在 `mkdir -p "$OUT"` 后加
  `: >"$OUT/gates.tsv"`；重复计数检测**保留**，它管的是**一发之内**。
- **(b) 判据不许 grep 人类可读日志**。旧读数里"smoke 26 枚＝13 ok＋13 NA"是 grep `ok` 字样数出来的，实测那是
  `na_leg.log`＝**12 ok＋14 NA**（`gates=12` 与 12 自洽）；同一错法把 full 的 40 枚 ok 数成 39。根因＝`say` 的正文
  不一定含 `ok` 字样（如 `say p5d3_xleg_control "复用已有 …"`）。更正已追记在 `evidence/p5e4b_json_pins.md` §⑧。
- **(c) 取样脚本的锚字撞了产物目录名**：驱动里 `grep -m1 'na_roster'` 在 `na_rostercount` 那格命中了表头行
  （`out=/tmp/p5e8_out/na_rostercount` 里含子串 `na_roster`），故 TALLY 表那格的 `roster|` 行是表头而不是 RED 行。
  该格 RED 原文取自 `^RED ` 行本身（见 §④），判定不受影响；但**用门名当锚字时别把目录名也算进去**。
- **(d) 第一版把"ok 名册多出一枚"这一支的证人错记成 `na_extrafamily` 的镜像支**——`na_extrafamily` 造的是**族外 NA**，
  真正让 ok 名册多出一枚的是 `na_spoof`；且"新加一枚 ok 门而提名册"那一格从未单独造过。已就地更正（§⑦），
  代价＝本件字节再变⇒ `evidence/p5e8_na_teeth.sha256` 重钉＋台账链重派生（这正说明"归属写错"在台账里是**看得见**的）。

## ⑦ 不证明清单（不得读成"NA 语义已闭合"）

- 本门钉的是**名册成员资格／枚数／`NG` 与 ok 行的关系**；它**不证明** NA 的理由文本正确，也不证明某枚 NA 的前提
  真的不在盘上（`na_nooracle` 的 NA 理由由 `ORACLE` 这一个 env 决定）。
- 期望集里"某门该 ok"仍来自**脚本作者写的名册**：**改名册让某门进期望集**这件事本身没人审 ⇒ 仍须 HANDOFF 记账（口径④）。
  "ok 名册多出一枚"这一支确有牙，但作证的是 `na_spoof` 那格（它让 `repo_clean` 以 ok 身份混进名册）——
  **本轮没有单独造"新加一枚 ok 门且不改名册"那一格**，两者红因同形，但别把两格读成一格（本条是第一版写错的归属，见 §⑥d）。
- **改名与"摘一枚＋加一枚"同形**：把一枚 ok 门改名并同时改掉名册里的名字 ⇒ 门 17 无从分辨（期望集跟着改名就绿）。
  本门防的是"数量／成员资格／NA↔ok 语义"漂移，不防**重命名**。
- `full` 档独有产物与入库件的字节关系仍是人工对拍；glob 只认 `p5e*_neg_*.json` 一条命名法；十格 BLIND 未填；
  idiom 其余形状无牙；长跑腿不带 `--idiom`；`--rendered` 前提缺失；`LEDGER.md` 不升格。
- **本批不是 CI**：JS 电池在 Actions 里仍 0 次。

## ⑧ 日志（不入库，留 sha 供复对）

`/tmp/p5e8_logs/`：`ctrl_1798788749.log 682dd3c65224`／`na_copy_ctrl.log d7dc3982a18f`／`na_nooracle.log db48bc36beea`／
`na_counted.log b839934ce0fb`／`na_spoof.log d1b3da97434b`／`na_demote.log a8507efa9144`／`na_dropgate.log f7724f1bf87b`／
`na_extrafamily.log 2beabe5c8f95`／`na_rostercount.log 058fafdc0e5c`／`TALLY.txt dd7ab1c21357`；
副本内固定点与九子门日志＝`<格>.fpA.log`／`<格>.setexp.log`／`<格>.fpB.log`／`<格>.verify.log`。
驱动与参数化工具：`/tmp/p5e8/teeth.sh`／`/tmp/p5e8/fp_at.sh`／`/tmp/p5e8/set_exp_at.sh`；
基副本 `/tmp/p5e8_copy/base`（其 `.git` 指针件＝`/tmp/p5e8_copy/base.gitpointer.moved`）。
