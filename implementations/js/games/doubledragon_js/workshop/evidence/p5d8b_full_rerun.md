# P5d8b＋P5d8c · `tier=full` 在新字节 `6ad6dff87fbd…` 下的重跑账（门 7b 首次进 full＋一处入库后自揪的占位符缺陷）

**本文全部读数＝作者机本地读数，不是 CI。** 远端 Actions 只跑 `rust.yml`/`pages.yml`，`26 门` 与 `rc=0` 与它们无关。
本文只在 `evidence/p5d8_ledger_audit_checksums.txt` 里被钉一条（`p5d8_*` 前缀不进普查语料 ⇒ 加这一条**不**动 151/1786/1341/16 那四项活读数，
也**不**动 `tools/p5d8_verify.sh` 与 `tools/ci_js_battery.sh` 的字节 ⇒ 下面这条 full 读数与提交后 main 里的字节**同指一枚**，没有再欠一发。

## 1 起跑口径（可复跑）

```
launch_at=2026-12-31T18:08:41Z JOBS=16 ci_sha=6ad6dff87fbd0c24 head=a2932900 status_lines=0
== ci_js_battery tier=full node=v22.23.2 jobs=16 out=/tmp/p5d8b_full2 runhome=/tmp/p5d2,/tmp/p5d3
```
- 起跑工作区＝`git status --porcelain` **0 行**（本批第一发死在这条上，见 §2）；HEAD＝`a2932900`（＝本批 tools 件 rebase 到 `origin/main=951dc972` 之上后 fast-forward 推上去的那笔）。
- 跑批目录口径＝脚本里的 `clean_or_absent`（`/tmp/p5d2`／`/tmp/p5d3` 必须**不存在或为空**，否则直接红，绝不静默复用别次的运行流）：旧 `/tmp/p5d2` 已改名 `/tmp/p5d2_pre_p5d8b2_*`，`/tmp/p5d3` 本就不存在 ⇒ 走的是"目录不存在"分支。
- `JOBS=16`（P5d6c 那两发是 `JOBS=8`）⇒ 只影响墙钟，不影响判据：门序、期望值、`EXP_*` 与并发数无关（脚本里没有按 JOBS 改判据的分支）。
- 复跑一条命令：`OUT=/tmp/x JOBS=16 bash tools/ci_js_battery.sh full`（cwd 任意；需干净 `/tmp/p5d2`、`/tmp/p5d3`）。

## 2 中止账：本批第一发 full 主动 kill，不落 rc

17:59:53Z 起跑的第一发跑到第 12 门（`ledger_battery ok`）时，我在同一 worktree 上改 `README.md` ⇒ 门 10 `repo_clean` 的判据（比的是**与起跑快照的差**）注定要在半个多小时后红一次（同字节 full 实测墙钟 2157 s）。⇒ `kill -TERM -<pgid>` 中止，产物留 `/tmp/p5d8b_full_aborted_*`，**不回头洗 rc**，也不把它的 12 门当读数引用。教训登记：**改件与跑批不得重叠**——要么先提交再跑，要么在独立 worktree 跑（P5d6c §4 已记过一次，这次是我自己第三次踩）。

## 3 逐门转录（`tier=full`，git 检出 ⇒ 26 门）

```
launch_at=2026-12-31T18:08:41Z JOBS=16 ci_sha=6ad6dff87fbd0c24 head=a2932900 status_lines=0
== ci_js_battery tier=full node=v22.23.2 jobs=16 out=/tmp/p5d8b_full2 runhome=/tmp/p5d2,/tmp/p5d3
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (366 件全过)
GATE installer_selftest       ok
   assertions=15 cells=16 tally={"BASE": 1, "CAUGHT": 12, "BLIND": 3} installerSha=1564107969017f43
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_manifest_stale   ok  (清单与钉值源派生结果逐字节同)
GATE archive_manifest_sha     ok  (4/4 条真校：rc=0／失败行 0／stderr 0 行)
GATE archive_src_strict_red   ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)
GATE ledger_battery           ok  (9 道子门全绿；现钉清单 1277 条 strict 真校)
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
GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)
CI BATTERY ok tier=full gates=26 wall=2157s node=v22.23.2 out=/tmp/p5d8b_full2
FULL_RC=0
```
⇒ 末行 `CI BATTERY ok tier=full gates=26 wall=2157s`，`FULL_RC=0`；逐门清点＝26 行 `GATE`＝`ok` **25** 枚＋`NA` **0** 枚＋无状态字 **1** 枚＝门数 26。两处口径写实：①`GATE p5d3_xleg_control 复用已有 /tmp/p5d2/r1` 没有状态字，但脚本走的是 `say` ⇒ 仍然 `NG+1`，**计入** `gates`；②非 git 副本那条 `GATE repo_clean NA` 走的是裸 `echo` 不走 `say` ⇒ **不计入** `gates`——这就是同一份脚本在 git 检出 13 门、非 git 副本 12 门的全部差。

## 4 门数账与旧 pin 作废

| 脚本字节 | smoke（git／非 git） | full（git／非 git） | 已发表的 full 读数 |
|---|---|---|---|
| `b032415e195f…`（P5d6） | 11／10 | 24／23 | 23 门 rc=0（非 git 副本） |
| `a195434f2574…`（P5d6b/c） | 12／11 | 25／24 | **25 门 rc=0／wall 3102 s**（P5d6c 第二发） |
| `6ad6dff87fbd…`（P5d8b 加门 7b） | **13／12** | **26／25** | **26 门 rc=0／wall 2157 s（本文 §3）** |
- 旧那枚 `full rc=0 gates=25` 从此**只是历史读数**——README／HANDOFF／issue 里再引"full 通过"必须写成"当前字节 `6ad6dff87fbd…` 的 26 门 rc=0（本地）"。
- 非 git 口径 `12` 门本轮**在远端字节副本上实测过**（见 §6），不再是推算。

## 4b 关键子读数（与已发表值对表，全部现读 `$OUT`）

```
installer_selftest : assertions=15 cells=16 TALLY {"BASE":1,"CAUGHT":12,"BLIND":3}
p5d2 runs        : runs: r1=20 r2=10 pass=30
p5d2 summarize   : SUMMARIZE ok bands=pause,over,bossinj,play_l4,play_l6
p5d2 mutate      : TALLY {"BASE": 1, "CAUGHT": 72, "REGISTER": 7, "BLIND": 5, "GREEN": 5}
p5d3 runs        : runs: r1=20 r2=10 pass=30
p5d3 summarize   : SUMMARIZE ok bands=pause,over,bossinj,play_l4,play_l6
p5d3 mutate      : TALLY {"BASE": 1, "CAUGHT": 29, "REGISTER": 1, "BLIND": 5, "GREEN": 4}
门 7b 子门收尾    : == p5d8_verify ok gates=9 elapsed=1s out=/tmp/p5d8b_full2/p5d8 ==
```
⇒ 两本电池的 tally 与 p5d6／p5d6c 已发表值**逐格相同**（`{BASE 1, CAUGHT 72, REGISTER 7, BLIND 5, GREEN 5}`／`{BASE 1, CAUGHT 29, REGISTER 1, BLIND 5, GREEN 4}`）⇒ 门 7b 插进 smoke/full **没有扰动**两条长跑腿的判据与读数（长跑腿的输入字节本轮一枚没动）。

## 5 长跑产物 ⇄ `p5d5` 归档件对拍（`tools/p5d6c_duipai.sh`）

```
p5d3 未归一逐字节相同: 20/20 ; 差异:无
p5d2 归一 installerSha 后相同: 20/20 ; 差异:无
p5d2 未归一差异形状（期望每份恰 2 行且全命中 installerSha）: 异常:无
archived_streams=20+20 rerun=20+20
DUIPAI rc=0 archive=b7b6f636af5bce9b…
DUIPAI_RC=0（作者机 18:44Z，R2=/tmp/p5d2 R3=/tmp/p5d3）
```
⇒ 门 7b 接进来的九道子门只钉仪器自己的账；两本长跑（p5d2 五带 × 四档／p5d3 五带 × 四带）与 p5d5 归档件的字节关系仍成立：p5d3 未归一 20/20，p5d2 归一 `installerSha` 20/20，且未归一时每份差异恰 2 行、两行都命中该字段。

## 6 远端字节取证（`origin/main`＝`a2932900`）

通路＝`git fetch -q origin main` ＋ `git archive origin/main | tar -x`（**无 `.git`**，导出件 `/tmp/p5d8c_remote_1798740800`）：

- 四件字节同仓内：`tools/ci_js_battery.sh` `6ad6dff87fbd…`／`tools/p5d8_verify.sh` `2f866f2d7864…`／`tools/p5d8b_repin.js` `6092a05a3851…`／`evidence/p5d8_current.sha256` `ceb71812c139…`；
- `LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_current.sha256` ⇒ **rc=0／stdout 0 行／stderr 0 行／条目数 1277**；
- `LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_ledger_audit_checksums.txt` ⇒ **rc=0**（导出件里这份是 **11 件**＝`a2932900` 的状态；本批末笔把它扩到 **12 件**（加钉本文），那一版只在作者机上 strict 校过，**随末笔才进远端**）；
- `bash tools/p5d8_verify.sh` ⇒ **9 门全绿 rc=0**；
- `OUT=/tmp/p5d8c_remote_smoke bash tools/ci_js_battery.sh smoke` ⇒ **`gates=12 rc=0 wall=14s`**，`repo_clean` 走 `NA`（非 git 口径首次有实测）。

## 7 入库后自揪的一处缺陷 D6（登记，不改写历史）

P5d8b 的 `evidence/p5d8_ledger_audit.md` 有 **4 处 `%d` 占位符没展开就入库**（`a2932900`）：生成器 `w("* %d 条裸格式条目…")` 漏了 `% len(mf)`，后处理器里 `s += (…)` 那段整块没套 `%` 参数。人读起来是"数字缺失"，属于**证据件自身的质量缺陷**，虽然没让任何一道门误绿（门不读 md 正文）。
- 处置＝**整件重生成**（打补丁的 P5d8a 生成器＋P5d8b 后处理器），不是手改那四个数字：四个占位符的值全部由 `p5d8_tally.json`／`p5d8_current.sha256`／`p5d8b_checksums.txt` 现读，P5d8a 的旧值由 `git show 1082d809:…p5d8_tally.json` 现读；重生成顺带刷新 §5 的 git 归因列（见下条）。先前写过的定点填回脚本 `/tmp/p5d8c_md_fill.py`（对"已填过"直接 assert 响 ⇒ 不可二次改写）只做了 dry-run 对照，**没有用它覆盖入库件**；
- 复发防线：生成器与后处理器的补丁副本（`/tmp/p5d8c_gen_md.py`／`/tmp/p5d8c_md_post.py`）在**写盘前**自检 `"%d" not in text and "%s" not in text`，漏填就不许落盘；
- 顺带登记一条可复现性边界：md §5 的"该文件最后入库"列取自 `git log -1 -- <path>` ⇒ **md 不是跨提交字节可复现的**（本轮重生成后 `tools/ci_js_battery.sh` 那三行从 `be3bc46d` 变成 `a2932900`，是更正确的归因）。`p5d8_verify` 门 1 的"入库件＝重跑件"只覆盖六件**机器**产物，从来不含 md——本轮把这点写实了。

## 8 本批不证明什么（盲区照登）

* 不跑复刻本体 ⇒ 不出任何游戏侧结论；`_tests/` 三件仍不覆盖。
* 不是 CI：`.github/workflows/` 一字未动，JS 闸门在 Actions 里跑过 0 次；引"CI 绿"只能指 Rust core／Pages。
* 现值钉只钉「现在这份字节」，不证明这份字节正确；承重仪器的正确性仍归 `gate_installer_selftest` 真对象断言＋p5d2/p5d3 跑批对拍。
* 门 7/8 的端到端仍被上游门遮蔽（只门级证过红），门 9 端到端响过一次——见 `p5d8_ledger_audit.md` §7b。
* 本轮 md 的钉只一条（本文）；`p5d8_ledger_audit_checksums.txt` 从 11 件变 12 件，**这 12 件之外的证据件仍无严格清单**（复审那条批评的边界仍在，只是边界挪了）。
