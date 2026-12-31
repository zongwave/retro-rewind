# P5d6 · `tools/ci_js_battery.sh` 的首轮实测（issue #2 复审 §7 第 4 条的可执行内核）

**这批不加 `.github/workflows/**`**（越本线写权限，待维护者点头）。这里登记的是"那条 YAML 现在只差三行"的凭据。

## 0. 测试环境（刻意挑最苛刻的口径）

- 被测副本＝**远端 `main` 的免鉴权下载件**：`curl -L https://github.com/zongwave/retro-rewind/archive/refs/heads/main.tar.gz`
  （经 gh-proxy，`35,252,062 B`；基线 commit `cbeec4af`）。该副本与作者 worktree 的全树
  `diff -rq --exclude=.git` **零输出** ⇒ 跑的就是远端字节。
- 该副本**不含作者本机状态**：所有仪器只从仓内 `tapes/`＋`evidence/` 取数，产物全落 `$OUT`。
- `node v22.23.2`；`JOBS=8`（160 核机器上刻意压到 8，避免把"本地绿"读成"只有大机器才绿"）。
- 唯一一处与远端 main 的差别＝被测件本身 `tools/ci_js_battery.sh`（新增文件，远端 main 尚无）。

## 1. 命令

```bash
cd implementations/js/games/doubledragon_js/workshop
bash tools/ci_js_battery.sh            # smoke（缺省）：不跑 long-run
OUT=/tmp/p5d6_full JOBS=8 bash tools/ci_js_battery.sh full   # 本轮实测的那一条
```

## 2. 逐门转录（`tier=full`，rc=0，`gates=23`，`wall=3203s`）

```
== ci_js_battery tier=full node=v22.23.2 jobs=8 out=/tmp/p5d6_full runhome=/tmp/p5d2,/tmp/p5d3
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (364 件全过)
GATE installer_selftest       ok
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_bare_sha         ok  (2 条裸格式钉值)
GATE archive_prefixed_sha     ok  (仪器与交底件字节；注：整文件 sha256sum -c 校不到这两行)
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
GATE repo_clean               NA   (非 git 检出＝免鉴权下载副本，无 .git 可查)
CI BATTERY ok tier=full gates=23 wall=3203s node=v22.23.2 out=/tmp/p5d6_full
```

逐门的实读数值（不是"ok"就算）：

| 门 | 实读 |
|---|---|
| `installer_selftest_tally` | `assertions=15 cells=16 tally={"BASE":1,"CAUGHT":12,"BLIND":3}`，且 `installerSha=1564107969017f43`＝仓内 `tools/gate_installer.js` 现场 sha（＝"测的确实是随仓发的这份字节"） |
| `pack_verify_counts` | `UNPACK VERIFY ok archived_ok=66/66 lost_registered=168 extra=0 tgz_sha=b7b6f636af5bce9b` |
| `p5d2_run_counts`／`p5d3_run_counts` | 两批各 `runs: r1=20 r2=10 pass=30` |
| `p5d2_summarize_ok`／`p5d3_summarize_ok` | `SUMMARIZE ok bands=pause,over,bossinj,play_l4,play_l6` |
| `p5d2_mutate_tally` | `TALLY {"BASE":1,"CAUGHT":72,"REGISTER":7,"BLIND":5,"GREEN":5}`（`BAD`/`WRONGGATE` 缺项＝0；91 格） |
| `p5d3_mutate_tally` | `TALLY {"BASE":1,"CAUGHT":29,"REGISTER":1,"BLIND":5,"GREEN":4}`（40 格） |

**两件电池的 tally 与各自批次发表过的读数逐格相同**（p5d2 见 `evidence/p5d2_mutate.json`，p5d3 见
`evidence/p5d3_mutate.json`）——这次是在**另一台机器的语义**（干净下载副本＋重跑的运行流）上重算出来的。

## 3. 顺带得到的两条可复现性事实（用本轮跑出的运行流去对拍 p5d5 归档件）

- **p5d3：20/20 份逐字节相同**（`cmp` 全过）⇒ 只靠仓内容（`tapes/`＋`game/gen/`＋仪器字节）＋ node v22.23.2，
  第三方能把 long-run 运行流**重建到字节级同一**，不是"大概能重建"。
- **p5d2：20/20 份把 `installerSha` 归一后逐字节相同**，且差异**只有**这一枚字段：归档件
  `installerSha=8fae40e7…`（opaque 修复前）⇄ 本轮 `15641079…`（修复后）。这正是 `evidence/p5d5_pack_checksums.txt`
  的 `rerun-caveat:` 行声明的那件事，本轮把它从"声明"变成"实测对拍"。

## 4. 用时口径（给将来那条 YAML 选触发档用）

| 档 | 内容 | 实测 wall（JOBS=8） |
|---|---|---|
| `smoke` | 版本口径＋364 件 `node --check`＋真对象 15 断言与 16 格电池＋归档件四路校验 | 14 s（本下载副本，`gates=10`＋`repo_clean=NA`）／13 s 与 15 s（作者 git 检出，`gates=11` 含 `repo_clean` 真门） |
| `full` | smoke＋p5d2 全 5 带（30 份）＋p5d3 全 5 带（30 份）＋两件突变电池 | 3203 s ≈ 53 min |

⇒ 建议：push 触发跑 `smoke`，夜间/每周触发跑 `full`（GitHub 4 核 runner 的 CPU 墙钟还会再涨，本地这 53 min 是 8 并发下的数，不是 4 核 runner 的承诺值）。

## 5. 本文件不证明（声明盲区）

- 不证明复刻本体正确：脚本门里面**没有一条**跑复刻本体的行为；`tools_syntax` 只保证语法，`installer_selftest` 用的是合成机（一张普通对象表），不碰真 ROM。
- 不证明 CI 已绿：本批次落笔时 `full` 档只在本地跑过，仓 CI 里没有这条 workflow；`repo_clean` 门在下载副本上是 `NA`（无 `.git`），在 git 检出里才是真门。
- 不覆盖 `_tests/`（复刻本体的浏览器冒烟三件）：它们 `require` 作者本机绝对路径的 puppeteer、绝对路径的 chromium 二进制、并要 `127.0.0.1:8080` 起页 ⇒ 在干净 runner 上必然起不来。要把它们纳入闸门得先参数化那三处（那是 `implementations/js/**` 里 workshop 之外的文件，越本线写权限，另批待点头）。
- `p5d2`／`p5d3` 档要求 `/tmp/p5d2`、`/tmp/p5d3` 干净（`*_mutate.py` 的 `SRC1`/`SRC2` 写死这两个路径）；本轮实测前把作者既有的这两个目录改名让位，跑毕复原。
- `full` 档只跑一次 ⇒ 不声称跨 node 版本、跨机器（含 arm/x86 浮点与 `Date` 无关性）恒定；本线一切读数本来就钉 node v22.23.2。
