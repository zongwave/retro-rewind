# P5e17 · `tier=full` 复跑账＝P5e16 之后的树上两档 full（git 检出 **42** 道全绿 ⇄ 免鉴权导出 **41** 道＋`repo_clean` NA；两档名册各 `42`／`42` 行）

**本文全部读数＝作者机本地读数，不是 CI。** 远端 Actions 只跑 `rust.yml`/`pages.yml`；`gates=…` 与 `rc=0` 与它们无关。
本文与 `evidence/p5e17_full_rerun.sha256` 是 P5e17 新增的两枚入库件 ⇒ 普查活数随之随动（见 §7 与本段 HANDOFF 记账）。

## 1 缘起（这条账当时欠在哪）

- 审核 §4 第 1 条只清了半边＝P5e15 那发 full 跑在同一份 ci_js_battery.sh 字节上，但 P5e16 又改了 tools/p5d8_verify.sh 与五件普查派生件，而闸门 ledger_battery（tools/ci_js_battery.sh:217）现读这两类字节并报条目数 ⇒ 「在 P5e16 之后的树上跑 full」当时仍未做。本批补这两发。
- 本段的处置＝**不再拿旧跑批抵账**：在 `babbcb1e` 上另起两发 full（A＝git 检出／B＝免鉴权导出副本），把「闸门第一次读到这批字节」这件事做实。

## 2 起跑口径（可复跑）

```
launcher=bash /tmp/p5e17/run_fulls.sh（串行；每档起跑前 clear_scratch）
cmdline=OUT=/tmp/p5e17/out_{A,B}_<stamp> JOBS=8 bash tools/ci_js_battery.sh full
runs.log 首行=20270101T133047Z RUN_FULLS_START node=v22.23.2 load=27.25
```
- **a_git**＝`git clone /tmp/p5b168dev /tmp/p5e17/a_git` ⇒ git 检出 ⇒ 门 10 repo_clean 有 .git 可查 ⇒ full 档 42 道全数在场（HEAD `babbcb1e9e5ab412e94d06302ca00cc28d959d6b`）
- **b_export**＝`git -C /tmp/p5e17/a_git archive HEAD | tar -x -C /tmp/p5e17/b_export` ⇒ 免鉴权下载副本的形状（无 .git）⇒ repo_clean 只能 NA；na() 不计入电池门数 ⇒ 名册仍 42 行，末行 gates=41
- 两档共用 /tmp/p5d2 与 /tmp/p5d3（仪器里写死的跑批目录，脏则直接红）⇒ 串行跑，且每档起跑前把上一档的这两目录 mv 去 /tmp/p5e17_preserved/
- 快照脏检查＝A 档克隆自干净 worktree ⇒ 起跑 `git status --porcelain` `0` 行；跑完 `git status` 现读 `0` 行（＝门 10 `repo_clean` 的判据，逐字节比的是**与起跑快照的差**）
- 两枚跑批快照里的关键字节现读＝`tools/ci_js_battery.sh` `f2989a0394fe…`（⇄ B 档 `f2989a0394fe…`）／本线新工具 `tools/p5e16_res_oracle_xcheck.js` `cef249203400…`（⇄ B 档 `cef249203400…`）⇒ **两档同一枚字节**，且与 main 入库值相同
- `core/cpu/mos6502.js` 在两档里＝`../../../../../machines/cpu/mos6502/mos6502.js`（符号链接跟着仓库走 ⇒ 缺它就会 `Cannot find module`，属于快照构造缺陷而不是分叉）
- oracle(jsnes) 在盘＝跑批日志第二行照登；`JOBS=8`、node `v22.23.2`（`JOBS` 只影响墙钟，脚本里没有按 `JOBS` 改判据的分支）

## 3 逐门转录＝A 档（git 检出 ⇒ 计入 42 道／名册 42 行）

```
== ci_js_battery tier=full node=v22.23.2 jobs=8 out=/tmp/p5e17/out_A_20270101T133047Z runhome=/tmp/p5d2,/tmp/p5d3
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (370 件全过)
GATE installer_selftest       ok
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_manifest_stale   ok  (清单与钉值源派生结果逐字节同)
GATE archive_manifest_sha     ok  (4/4 条真校：rc=0／失败行 0／stderr 0 行)
GATE archive_src_strict_red   ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)
GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1294 条 strict 真校)
GATE game_xcheck_tr           ok
GATE game_xcheck_tr_buf       ok
GATE game_xcheck_cmp          ok
GATE game_xcheck_cmp_buf      ok
GATE game_xcheck_neg_tr       ok
GATE game_xcheck_neg_tr_verdict ok
GATE game_xcheck_neg_cmp      ok
GATE game_xcheck_neg_cmp_verdict ok
GATE game_xcheck_neg_idiom    ok
GATE game_xcheck_neg_idiom_verdict ok
GATE game_xcheck_neg_idiomspan ok
GATE game_xcheck_neg_idiomspan_verdict ok
GATE game_xcheck_neg_json_pins ok  (4/4 枚与入库 evidence/*.json 逐字节同)
GATE p5d2_run_all             ok
GATE p5d2_run_counts          ok
GATE p5d2_summarize           ok
GATE p5d2_summarize_ok        ok
GATE p5d2_mutate              ok
GATE p5d2_mutate_tally        ok
GATE p5d3_xleg_control        复用已有 /tmp/p5d2/r1
GATE p5d3_run_all             ok
GATE p5d3_run_counts          ok
GATE p5d3_summarize           ok
GATE p5d3_summarize_ok        ok
GATE p5d3_mutate              ok
GATE p5d3_mutate_tally        ok
GATE game_xcheck_long_translated ok  (100000 帧 lock-step／像素比 100000 次／带＝tapes/tape_play_l8.json)
GATE game_xcheck_long_compiled ok  (100000 帧 lock-step／像素比 100000 次／带＝tapes/tape_play_l8.json)
GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)
GATE na_roster                ok  (tier=full／git=1／oracle=1 ⇒ ok 名册 41 枚逐枚＝期望集，NG=41；NA 名册 0 枚全在允许族内：（无）)
CI BATTERY ok tier=full gates=42 wall=4009s node=v22.23.2 out=/tmp/p5e17/out_A_20270101T133047Z
RC=0
```
- 清点＝`42` 行 `GATE`，其中 `ok` **42** 枚＋`NA` **0** 枚＋`RED` **0** 枚（`ok`/`NA` 逐枚取自 `$OUT/gates.tsv`，不是从日志里数的）
- ★脚本缺陷照登（**不去改正在运行的脚本**）＝`run_fulls.sh` 里的标签 `TIER_$name_START` 被 bash 解析成未定义变量 `${name_START}` ⇒ `runs.log` 的标签只剩 `TIER_`；档位靠 `out=` 路径 `out_A_*`／`out_B_*` 区分。这不改判据（两档的 `OUT`／日志／`rc` 各自独立落盘），但下次写脚本别再用 `$name_SUFFIX`。

## 4 两档对照（名册 42 ⇄ 42 行／电池计入 42 ⇄ 41 道）

★两枚数都要看＝**名册行数**＝`$OUT/gates.tsv` 的行数（每道门一行，含 NA）；**计入门数**＝电池末行的 `gates=`（`na()` 不计数）。两档名册行数相同，差别只在 `repo_clean` 由 ok 转 NA。
| 档位 | 检出形状 | 名册行数 | 计入门数 | ok | NA | RED | 末行 | rc |
|---|---|---|---|---|---|---|---|---|---|
| A | git 检出 | 42 | 42 | 42 | 0 | 0 | `CI BATTERY ok tier=full gates=42 wall=4009s node=v22.23.2 out=/tmp/p5e17/out_A_20270101T133047Z` | `0` |
| B | 免鉴权导出副本（无 `.git`） | 42 | 41 | 41 | 1 | 0 | `CI BATTERY ok tier=full gates=41 wall=3974s node=v22.23.2 out=/tmp/p5e17/out_B_20270101T133047Z` | `0` |

- 门名册差＝**只有** `repo_clean`（`onlyInA`＝[]／`onlyInB`＝[]）⇒ 其余 42 道在两档里逐枚同名
- 逐门转录差（`difflib` 现算，只列不等的那些行）：
  `-GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)`
  `-GATE na_roster                ok  (tier=full／git=1／oracle=1 ⇒ ok 名册 41 枚逐枚＝期望集，NG=41；NA 名册 0 枚全在允许族内：（无）)`
  `+GATE repo_clean               NA   (非 git 检出＝免鉴权下载副本，无 .git 可查)`
  `+GATE na_roster                ok  (tier=full／git=0／oracle=1 ⇒ ok 名册 40 枚逐枚＝期望集，NG=40；NA 名册 1 枚全在允许族内：repo_clean )`
- NA 名册＝A 档 0 枚 ⇄ B 档 1 枚（`na()` 不计入门数＝`na_roster` 那道门专门盯这件事）

## 5 耗时账

```
A: start=2027-01-01T13:30:47Z done=2027-01-01T14:37:36Z wall=4009s files=4537
B: start=2027-01-01T14:37:36Z done=2027-01-01T15:43:50Z wall=3974s files=3197
```
- 两档**串行**（共用 `/tmp/p5d2`、`/tmp/p5d3` 那对写死的跑批目录）⇒ B 的墙钟包含 A；单档墙钟看上面的 `wall=`。

## 6 证人件（sha256 现读；跑批产物在宿主 `/tmp`，非入库件）

| 件 | sha256 |
|---|---|
| `out_A_20270101T133047Z.log` | `fce2083d02e1dcdff2ec25cf1c6c1430ad165033ab5b66a3d280e32cc7564d50` |
| `out_A_20270101T133047Z/gates.tsv` | `ee9ef741dbec694a0844d034d1ad176620c21742742220a0be92b29aa7e7122c` |
| `out_B_20270101T133047Z.log` | `75c85b6415738fbfc514531b4fa0f8afe256174c74139688296b5e3502309d5c` |
| `out_B_20270101T133047Z/gates.tsv` | `74c01254640cec62189ee16d93b0959775b3c3a944c7e4f4cedee62a486b2776` |
| `runs.log` | `4cda074206b811246fc182307d0dd1b7ad81b132b0c4217ee6cd2b73737261ae` |
| `out_smoke_20270101T143315Z.log`（smoke／新字节） | `adf0e68247acd8622976938f9df71c5c10b2370d946a47cbb7f47ae0cfa53aec` |
- 复跑一条命令（cwd 任意，需干净 `/tmp/p5d2`、`/tmp/p5d3`）＝`OUT=/tmp/x JOBS=8 bash tools/ci_js_battery.sh full`

## 7 新字节单独复验＝在最新 HEAD 上补跑 smoke 档

- 为什么补这一档＝两发 full 读的是 `babbcb1e`；那之后本线又落地 `3ce7e696`＝P5e17a 取证补跑线、`fa18ee02`＝P5e17b 生成器自纠线、`6197bb8f`＝段 239 纯追加 ⇒ 与其等一整档 full，先用最便宜的档位让**闸门自己**把新字节读一遍。
- 读数＝HEAD `6197bb8f`（provenance＝现读自耐久证人 /tmp/p5e17c/runs.log 的 SMOKE_START 行 ⇒ 不随 c_head 之后的 checkout 漂移；★生成器自纠＝旧版在此现读 git -C c_head rev-parse HEAD＝把「环境」读成「判据」，与 P5e17b 那枚 selfCatch 同类（换了枚仓库而已））⇒ `CI BATTERY ok tier=smoke gates=27 wall=65s node=v22.23.2 out=/tmp/p5e17c/out_smoke_20270101T143315Z`／`rc=0`／`GATE` 行数 `27`
- 脏检查＝闸门自己的那道门：`GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)`（★不再现读 `git status`＝当时的洁净由跑批件自证）
- 承重那道门＝`GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1294 条 strict 真校)`＝普查清单进闸门的唯一入口 ⇒ 新字节里的 `p5e16_res_oracle_xcheck.{json,md,sha256}` 与三件派生件是**被 strict 真校读进去的**，不是被跳过的
- 名册那道门＝`GATE na_roster                ok  (tier=smoke／git=1／oracle=1 ⇒ ok 名册 26 枚逐枚＝期望集，NG=26；NA 名册 0 枚全在允许族内：（无）)`
```
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (370 件全过)
GATE installer_selftest       ok
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_manifest_stale   ok  (清单与钉值源派生结果逐字节同)
GATE archive_manifest_sha     ok  (4/4 条真校：rc=0／失败行 0／stderr 0 行)
GATE archive_src_strict_red   ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)
GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1294 条 strict 真校)
GATE game_xcheck_tr           ok
GATE game_xcheck_tr_buf       ok
GATE game_xcheck_cmp          ok
GATE game_xcheck_cmp_buf      ok
GATE game_xcheck_neg_tr       ok
GATE game_xcheck_neg_tr_verdict ok
GATE game_xcheck_neg_cmp      ok
GATE game_xcheck_neg_cmp_verdict ok
GATE game_xcheck_neg_idiom    ok
GATE game_xcheck_neg_idiom_verdict ok
GATE game_xcheck_neg_idiomspan ok
GATE game_xcheck_neg_idiomspan_verdict ok
GATE game_xcheck_neg_json_pins ok  (4/4 枚与入库 evidence/*.json 逐字节同)
GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)
GATE na_roster                ok  (tier=smoke／git=1／oracle=1 ⇒ ok 名册 26 枚逐枚＝期望集，NG=26；NA 名册 0 枚全在允许族内：（无）)
```
- ★口径＝**只补了 smoke（27 道／有效 26）**⇒ `full` 在新字节上**仍是欠账**（排队项，见本段 HANDOFF 与 §8）。
- 本档与 A 档的 p5d3 腿同时在跑（本机 160 核／load 14 上下）⇒ 两发 full 的 wall 计时含并发噪声，照登；★并发安全性现读自闸门字节＝$D2=/tmp/p5d2 与 $D3=/tmp/p5d3 只在 p5d2/p5d3/full 档块里被引用（tools/ci_js_battery.sh:331-365）⇒ smoke 档不碰这两处

## 7b 第三档 full＝新字节上的整档读数

- 起跑＝2027-01-01T16:13:09Z FULL_C2_START head=70c130910d00826727b173e6ba37e2149609aec8 dirty=0 out=/tmp/p5e17c/out_C3full_20270101T161309Z load=11.86
- 读数＝HEAD `70c130910d00826727b173e6ba37e2149609aec8`（provenance＝现读自 /tmp/p5e17c/runs.log 的 FULL_C2_START 行（耐久证人；不读活仓库））⇒ `CI BATTERY ok tier=full gates=42 wall=4030s node=v22.23.2 out=/tmp/p5e17c/out_C3full_20270101T161309Z`／`rc=0`／名册 42 行＝ok **42**＋NA **0**＋RED **0**／计入 **42** 道
- 承重门＝`GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1296 条 strict 真校)`；名册门＝`GATE na_roster                ok  (tier=full／git=1／oracle=1 ⇒ ok 名册 41 枚逐枚＝期望集，NG=41；NA 名册 0 枚全在允许族内：（无）)`
- 路线＝local_object_fetch（run_full_c3_local.sh）；GitHub 直连克隆 64.25 MiB 拖 13 分钟仅落 16 MiB＝停滞 ⇒ 改本地对象 fetch（同一 sha，9 秒落盘）；两条出处证人都落 runs.log＝FULL_C2_REMOTE_MAIN（ls-remote 现读 GitHub main == TARGET）与 FULL_C2_SRC_REF（本地 refs/remotes/origin/main == TARGET）；对象由 sha 命名＝内容寻址等价；起跑前再校验 HEAD == TARGET、dirty=0、电池脚本在盘

- 证人 sha＝`logSha` `672613126ce9…`／`gates.tsv` `ee9ef741dbec…`
- A/B 两档读的是 babbcb1e ⇒ 本档补上「full 在含 P5e16/17a/17b/17c 全部新字节的树上」这枚欠账；★首跑 rc=127 的仪器缺陷（origin 指向本地 worktree 的旧 main）由 run_full_c2.sh 修掉；c2 又从 GitHub 克隆停滞，改由 run_full_c3_local.sh 跑成 ⇒ 本档＝两度修仪器后的首跑

## 8 诚实口径与盲区（不得读成"全绿了所以没事"）

- 本批两发跑批都是**本机本地读数**，不是 CI：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次。
- 跑批快照＝克隆自 `babbcb1e`（P5e16b 复核线）。A 档起跑前 `git status --porcelain` 0 行、B 档由 `git archive HEAD` 导出 ⇒ 两档字节同源。
- 两发跑批**进行中**本线又落地两枚提交改了入库件＝`3ce7e696`（P5e17a＝§⑦ 四枚截断读数跑满）与 `fa18ee02`（P5e17b＝生成器 provenance 自纠），各改 `evidence/p5e16_res_oracle_xcheck.{json,md,sha256}`＋三件普查派生件 ⇒ 这两发读的是 `babbcb1e` 的字节，**不含**这两枚的新字节。
- 新字节单独复验＝两枚＝(a) 普查固定点 `CONVERGED at iter=1`（十项一字未动）＋`p5d8_verify.sh` 九子门 rc=0＋三份清单 `--strict --quiet -c` rc=0/零行（两枚各一遍）；(b) `smokeOnNewHead`＝在最新 HEAD 上重跑 smoke 档 ⇒ 闸门自身的 `ledger_battery` 现钉清单 strict 真校通过（★只补 smoke 不是整档 full ⇒ full 在新字节上的读数仍是欠账）
- 两档唯一门数差＝repo_clean（git 检出 ok ⇄ 导出副本 NA 且不计入门数）⇒ 42 ⇄ 41；A 档其余 41 道与 B 档逐枚同名同状态。
- 跑批产物落在宿主 /tmp（非入库件）⇒ 本件只钉其 sha256 与逐门转录；产物随宿主临时目录一起消失，复跑一条命令可再得。
- ★`full` 档在新字节上的读数＝见 §7b（**本件已含**）；本文件 §3/§4 那两发读的是 `babbcb1e`，两者不得互相抵账。
- ★第三档 full 的首次尝试已失败且原因已定位＝`run_full_c.sh` 的 `git -C c_head fetch origin main` 里 `origin` 指向本地 worktree（其 `main` 指针停在 `6899b652`＝那会儿 `workshop/tools/ci_js_battery.sh` 还不存在）⇒ 检出错树、`bash: tools/ci_js_battery.sh: 没有那个文件或目录`、`rc=127`＝**仪器缺陷不是红门**；修法与重跑由下一段交账。
- 跑批墙钟受并发影响（本机 160 核／同机还有别的跑批与两个 codex 会话）⇒ `wall=` 只作耗时登记，不作判据。
- 本批**未**新增门、**未**改 `tools/ci_js_battery.sh` ⇒ 门数账 `smoke 27/26`／`full 42/41` 一字未动。
## 9 生成器自纠（本轮抓到并修掉的派生缺陷）

- 抓到方式＝生成器首跑（B 档收工后）通读入库 md 时自查抓到，不是外部反馈

- **smokeProvenanceDrift**｜症状＝§7 把 smoke 的 HEAD 印成 6899b652（＝smoke 跑完之后 C 档 waiter 把同一枚检出 checkout 去的旧提交），而 smoke 实际跑在 6197bb8f
  - 机理＝生成器把 provenance 现读自活仓库（git -C /tmp/p5e17c/c_head rev-parse HEAD）；c_head 是复用检出，会被后续 waiter 挪走 ⇒ 入库件无法在新环境下重现当时的出处
  - 修法＝HEAD 改读耐久证人 /tmp/p5e17c/runs.log 的 SMOKE_START 行；脏检查改读闸门自己的 repo_clean 门行，不再现读 git status

- **gateCountSemanticsAmbiguous**｜症状＝§4 表里 B 档「门数 42」与末行 gates=41 并存，§2 又写 41 道 ⇒ 同一档位两种数，读者无法判断哪个是判据
  - 机理＝gateLines 数的是名册行数（每道门一行，含 NA），gates= 是电池扣掉 NA 后的计入门数；两枚都对，列名没区分
  - 修法＝表格拆成「名册行数」与「计入门数（末行 gates=）」两列；§2 的 b_export 口径改成『名册仍 42 行，计入门数 41』

- ★第三档 full 的首次尝试 rc=127＝仪器缺陷不是红门＝run_full_c.sh 用 git -C c_head fetch origin main，而 c_head 的 origin 是本地 worktree /tmp/p5b168dev，其 main 指针停在 6899b652（那会儿 workshop/tools/ci_js_battery.sh 还不存在）⇒ 检出错树后 bash: tools/ci_js_battery.sh 没有那个文件或目录；修法＝C 档改为直接 checkout 已知 sha（push 后的 HEAD）重跑 ⇒ full 在新字节上的读数仍未清账
- ★本轮另抓到两处缺陷，一处仪器一处生成器，都不是红门也都不改判据。（一）仪器第二处＝run_full_c2.sh 把出处换成 GitHub 全新克隆以后，64.25 MiB 的克隆拖 13 分钟只落 16 MiB＝停滞 ⇒ 第三档仍不落盘；修法＝run_full_c3_local.sh 改走本地对象 fetch（同一枚 sha，9 秒落盘，对象由 sha 命名＝内容寻址等价），并把出处拆成两条耐久证人一起落 runs.log＝FULL_C2_REMOTE_MAIN（git ls-remote 现读 GitHub main == TARGET）与 FULL_C2_SRC_REF（本地 refs/remotes/origin/main == TARGET），起跑前再校验 HEAD == TARGET、dirty=0、电池脚本在盘 ⇒ 口径升级＝仪器本身也要留耐久证人，出处不能只靠我记得克隆了哪枚。（二）生成器半程取数＝待用补丁首版只看 out_C3full_*/.log 在盘就取数 ⇒ 会把在跑未收工的那档读成半截读数（现读到 GATE 25 行、rc=null、finalLine=null）；修法＝加 .rc 存在性闸门，未收工一律视作未落盘（宁缺毋滥），md 的 §7b 与 §8 随该档是否收工自动切换。

- 本键只记录自纠与缺陷口径；两档 full 的逐门转录、gates.tsv 计数、证人 sha 一字未动（重跑生成器可自证）

