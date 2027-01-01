# P5e21 · 第四档 `tier=full`＝整档跑在**当前 main 的 workshop 字节**（`c295f02d`）上＝42 道全绿／`gates.tsv` 与 P5e17c-A、P5e17d-C3 逐字节同

**本文全部读数＝作者机本地读数，不是 CI。** `.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 **0** 次；`gates=42`／`rc=0` 与 Pages／Rust workflow 无关（Rust core 也不读本线字节）。

## 1 缘起（这条账欠在哪）

- 第四档 tier=full 整档跑批＋同树 smoke 档的逐门账＝issue #2 第 4 条审核（P5e7，2027-01-01T06:08:28Z）§4 第 1 条「改了电池/普查字节就在新字节上重跑 full 并重新归档」在**当前 main 的 workshop 字节**上的清账。
- P5e17d 第三档 full 读的是 70c130910d00826727b173e6ba37e2149609aec8；其后本线又落了 P5e17d 自己的 7 枚入库件（普查钉值＋证据件）⇒ 『full 在最新字节上』重新变欠账。第四档跑在 c295f02d（含那 7 枚），且 c295f02d..HEAD 的 workshop 差集为空 ⇒ 本档就是『当前入库字节』上的整档读数。

## 2 起跑口径与出处（四条耐久证人，全部现读自 `/tmp/p5e244/runs.log`）

```
2027-01-01T19:03:29Z SMOKE_START sha=c295f02d901226f439be9d856e3e15700808a15e
2027-01-01T19:03:39Z SMOKE_CHECKOUT head=c295f02d901226f439be9d856e3e15700808a15e dirty=0
2027-01-01T19:04:42Z SMOKE_DONE rc=0 tail=[CI BATTERY ok tier=smoke gates=27 wall=63s node=v22.23.2 out=/tmp/p5e244/out_smoke_head]
2027-01-01T19:04:42Z FULL_C2_CANDIDATE run=c4 target=c295f02d901226f439be9d856e3e15700808a15e src=/tmp/p5b168dev route=local_object_fetch
2027-01-01T19:04:46Z FULL_C2_REMOTE_MAIN remote=c295f02d901226f439be9d856e3e15700808a15e target=c295f02d901226f439be9d856e3e15700808a15e
2027-01-01T19:04:46Z FULL_C2_SRC_REF src=c295f02d901226f439be9d856e3e15700808a15e
2027-01-01T19:04:56Z FULL_C2_START head=c295f02d901226f439be9d856e3e15700808a15e dirty=0 out=/tmp/p5e244/out_C4full_20270101T190456Z load=6.83
2027-01-01T20:11:21Z FULL_C2_DONE rc=0 tail=[CI BATTERY ok tier=full gates=42 wall=3985s node=v22.23.2 out=/tmp/p5e244/out_C4full_20270101T190456Z]
```
- 出处口径＝`git ls-remote` 现读 GitHub `main` == 本地 `refs/remotes/origin/main` == 检出 `HEAD` == `TARGET`（三枚互证），起跑 `git status --porcelain` **0** 行；取数路线＝本地对象 fetch（对象由 sha 命名＝内容寻址等价，避开上轮 GitHub 克隆停滞的坑）。
- ★复用检出 `c_head` 的**实时** HEAD 不当出处（第三次踩同一类坑，见 §9）；它的实时值只在 json 的 `selfCatch.checkoutNow` 里作旁注。
- 这档读的字节树 ⇄ 当前 `main`（生成时 `f2214933`）＝`git diff --name-only c295f02d..HEAD -- implementations/js/games/doubledragon_js/workshop` **0** 个文件 ⇒ **workshop 字节一字未动**，本档可直接当『最新入库字节』的整档读数。
- 与上一档（P5e17d-C3，`70c130910d00826727b173e6ba37e2149609aec8`）之间 workshop 改动**只有**这些＝P5e17d 自己的普查钉值与证据件：`README.md` `p5d8_current.sha256` `p5d8_ledger_audit_checksums.txt` `p5d8_ledger_entries.jsonl` `p5e17_full_rerun.json` `p5e17_full_rerun.md` `p5e17_full_rerun.sha256`。
- 电池脚本字节＝`tools/ci_js_battery.sh` `f2989a0394fe…`（与入库值同）⇒ 门数账 `smoke 27/26`／`full 42/41` 一字未动。

## 3 逐门转录（full 名册 42 行／计入 42 道）

```
== ci_js_battery tier=full node=v22.23.2 jobs=8 out=/tmp/p5e244/out_C4full_20270101T190456Z runhome=/tmp/p5d2,/tmp/p5d3
oracle jsnes: 在盘 (/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js)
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
GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1296 条 strict 真校)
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
CI BATTERY ok tier=full gates=42 wall=3985s node=v22.23.2 out=/tmp/p5e244/out_C4full_20270101T190456Z
RC=0
```
- 清点＝`GATE` **42** 行；`ok` **42** ＋ `NA` **0** ＋ `RED` **0**（逐枚取自 `$OUT/gates.tsv`，不是从日志里数的）；跑批目录内 `53` 个文件。
- 同树还另跑了一发 smoke 档＝`CI BATTERY ok tier=smoke gates=27 wall=63s node=v22.23.2 out=/tmp/p5e244/out_smoke_head`／`rc=0`（出处＝`SMOKE_START`＋`SMOKE_CHECKOUT` 两行）。

## 4 承重门逐条（照登，不概括）

```
GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1296 条 strict 真校)
GATE na_roster                ok  (tier=full／git=1／oracle=1 ⇒ ok 名册 41 枚逐枚＝期望集，NG=41；NA 名册 0 枚全在允许族内：（无）)
GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)
GATE game_xcheck_neg_json_pins ok  (4/4 枚与入库 evidence/*.json 逐字节同)
GATE game_xcheck_long_translated ok  (100000 帧 lock-step／像素比 100000 次／带＝tapes/tape_play_l8.json)
GATE game_xcheck_long_compiled ok  (100000 帧 lock-step／像素比 100000 次／带＝tapes/tape_play_l8.json)
GATE current_manifest_strict    ok  (rc=0／stdout 0 行／stderr 0 行／条目数 1296)
```
- ★`ledger_battery` 现钉清单 **1296** 条 strict 真校＝闸门读到的正是当前入库的普查钉值；`repo_clean` 与起跑同＝跑批零污染；两枚 10 万帧长跑腿 `lock-step` 到站。

## 5 跨档对照（同一枚 `gates.tsv`＝确定性证据）

| 对手档 | 入库钉的 `gates.tsv` | 与本档逐字节同 | 现读真 diff（status+name） |
|---|---|---|---|
| p5e17c_A_git | `ee9ef741dbec…` | **是** | 0 行 |
| p5e17d_C3 | `ee9ef741dbec…` | **是** | 0 行 |

- 本档 full `gates.tsv`＝`ee9ef741dbec694a0844d034d1ad176620c21742742220a0be92b29aa7e7122c`；本档 smoke `gates.tsv`＝`0049ab5b7951740abf1a8aa4d9c19be36a5cf59ad2e52535399b0d3baee56dc7`，与 P5e17c 那发 smoke（`6197bb8f`）逐字节同＝**是**（`同值`）。
- ★这只证明同一枚字节树在同一台机器上可复现，**不**证明在 GitHub runner 上可复现（oracle 供给方式仍未定）。
- full 名册与免鉴权导出档（P5e17c-B）的差仍是 `repo_clean` 与盯着它的 `na_roster` 两行 ⇒ `42` ⇄ `41` 的旧口径不变。

## 6 耗时账

```
smoke: 2027-01-01T19:03:39Z -> 2027-01-01T19:04:42Z  CI BATTERY ok tier=smoke gates=27 wall=63s node=v22.23.2 out=/tmp/p5e244/out_smoke_head
full : 2027-01-01T19:04:56Z -> 2027-01-01T20:11:21Z  wall=3985s launch_load=6.83
```
- 同机对手档现读自入库钉值（不是我记得的数）＝P5e17c-A 4009s ⇄ P5e17d-C3 4030s ⇄ 本档 3985s ⇒ 同量级；`wall=` 只作耗时登记不作判据（本机 160 核，跑批中途旁边另有一发整档 full）。

## 7 复跑命令

```
git fetch origin main && git checkout --detach c295f02d901226f439be9d856e3e15700808a15e && OUT=/tmp/p5e21/out_full_$(date -u +%Y%m%dT%H%M%SZ) JOBS=8 bash tools/ci_js_battery.sh full
```
- 前置＝jsnes oracle 在盘（跑批日志第二行照登其路径）＋`/tmp/p5d2`、`/tmp/p5d3` 干净（仪器里写死的跑批目录，脏则直接红）。

## 8 诚实口径与盲区（不得读成『全绿了所以没事』）

- 本档＝作者机本地读数，不是 CI；两档跑批产物在宿主 /tmp，入库件只钉 sha256 与逐门转录。
- full 的墙钟受同机并发影响（本机 160 核；起跑 load 6.83，跑批中途旁边另有一发整档 full 与两个会话）⇒ wall= 只作耗时登记不作判据。
- 名册与 sha 的逐字节相同只证明『同一枚字节树在同一台机器上可复现』，不证明 runner 上可复现＝oracle 供给方式仍未定（issue #2 的 B／C）。
- 八枚 p5e14 idiom 腿提案未进闸门（须改冻结件 tools/ci_js_battery.sh）⇒ 本档的 42 道里不含它们；覆盖面缺口现值＝1 枚（scroll_commit_alt2_d99b，冷在其调用方 $EBE6 NMI stub，tapes/** 冻结）。
- 十格 BLIND 未填满；--rendered 前提仍缺（translated/js/banks.gen.js 不在当前源码树）；不据此升级 LEDGER.md 的全量 byte-exact 主张。
- 门 17（负对照 json 逐字节对拍）在满负载下的 12/12 零假红复验记录在根 HANDOFF.md 第二百五十五段④，本档不重述其读数。,
- 重跑生成器唯一会变的字段＝target.treeVsMain.mainShaAtGeneration（记的是生成那一刻的 main）与 §2 引用它的那一行；跑批读数／sha／名册一律不变＝那才是判据。

## 9 取数自纠（沿账）

- 抓到方式＝本档取数前的收工闸门自查（段 244 记错、段 245 自纠，本枚把它写进入库件以免再踩）
- **collectGateOnLogRcNotRc**｜症状＝轮询器盯 $OUT.log.rc 等收工 ⇒ 永远等不到，读数被当成欠账｜机理＝跑批脚本落的是 $OUT.rc（rc 文件跟着 OUT 目录走，不是跟着 .log 走）；段 244 的收工条件写错文件名｜修法＝收工闸门＝os.path.exists($OUT.rc)；本生成器对缺 .rc 直接 assert 失败（宁缺毋滥），绝不用在跑的半截读数出件
- **reuseCheckoutAsProvenance**｜症状＝复用检出 c_head 的实时 HEAD 会被后续 waiter 挪走 ⇒ 入库件里的出处随环境漂｜机理＝同 P5e17b smokeProvenanceDrift／P5e17c 的同类缺陷（第三次）｜修法＝本枚出处四证全部现读自 runs.log 落盘行；c_head 实时值只在下面 checkoutNow 里作旁注，不进判据
- json 与本件由同一份生成器一次产出（`generator.sha256` 钉生成器字节）⇒ 重跑生成器可自证。
