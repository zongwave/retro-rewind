# P5d6b · 把"校验和绿"钉成"每一条都被真校"（给 p5d5 钉值源配一份机器可读清单＋三道门）

起因是第二百一十八段自己照登的一条缺陷：**`sha256sum -c` 的 rc=0 并不代表条目被校到了。**
本批不新增任何游戏侧读数，只把这条口径变成闸门。

## 0. 缺陷的实测复现（改前读数，node 无关，纯 coreutils 8.32）

```
$ cd implementations/js/games/doubledragon_js/workshop
$ LC_ALL=C sha256sum -c evidence/p5d5_pack_checksums.txt; echo rc=$?
sha256sum: WARNING: 22 lines are improperly formatted
... 只有 2 行打印 OK ...
rc=0                    # ← 36 行里真校到 2 行，其余 34 行（含 tool:/doc: 两行）根本没进校验，rc 仍是 0
$ LC_ALL=C sha256sum --strict -c evidence/p5d5_pack_checksums.txt; echo rc=$?
rc=1                    # ← 加 --strict 才肯把"没校到"当失败
```

## 1. 本批改了什么、没改什么

改（三处，全在 workshop 白名单内）：

| 件 | 内容 |
|---|---|
| `evidence/p5d5_pack_manifest.sha256` | **新增**，4 条裸格式 `<sha>␣␣<path>`，工作目录＝workshop 根；无注释无空行 |
| `tools/ci_js_battery.sh` | 原 `archive_bare_sha`＋`archive_prefixed_sha` 两道门 ⇒ 换成 `archive_manifest_stale`／`archive_manifest_sha`／`archive_src_strict_red` 三道；头部加口径⑥与 `EXP_MANIFEST`／`EXP_MANIFEST_N=4` |
| `evidence/p5d6b_manifest.md`＋`_checksums.txt` | 本文件与本批 pin |

没改（可复核）：

- `evidence/p5d5_pack_checksums.txt`（钉值源）**逐字节未动**：`cmp` 与 `HEAD` 版本零输出（sha `6551edae…`）
  ⇒ 第二百一十八段照登的那句话对那个文件**永远成立**，本批不靠改写历史来"修掉"它；
- `evidence/p5d6_ci_battery.md`／`p5d6_ci_battery_checksums.txt` 一字未动（sha `c757c049…`）；
- 复刻本体、`implementations/js/**` 非 workshop 部分、`implementations/rust/**`、`.github/**` 零改动零 stage。

## 2. 清单的唯一派生规则（第三方可复算，不是第二套名册）

```bash
grep -E '^[0-9a-f]{64}  |^(tool|doc): ' evidence/p5d5_pack_checksums.txt \
  | sed -E 's/^(tool|doc): //; s/[[:space:]]+#.*$//'      # ⇒ evidence/p5d5_pack_manifest.sha256
```

覆盖的正是那个 653,427 B 的归档 tgz、`p5d5_pack.json`、打包器字节、重放件交底清单：

```
b7b6f636af5bce9b955707d258416a287f30818895b3cff4f3b5b375857a2d05  evidence/p5d5_run_streams.tar.gz
35610f859232ddd95659476b32d25b88dc1d31a1c2f84f44bf8cfc1123557aa3  evidence/p5d5_pack.json
4ce6f6feee3e84b1fe2d0adcf7dda5150f96089dd2574f35d923b718ed818609  tools/p5d5_pack.js
64754fe9ff9cca8ef60b6c8885341f195d3f8ddbee0e8627245541162f0e6c24  evidence/p5d5_reproduced.txt
```

派生件会漂，所以真正的护栏是门 5（下面 T-A）：**清单必须与"当场从源派生"的结果逐字节相同**。

## 3. 三道门各自守什么（＋三例反证，全实测）

| 门 | 判据 | 红的时候意味着 |
|---|---|---|
| `archive_manifest_stale` | `cmp` 清单 ⇔ 现场派生结果 | 源改了没重导出，或清单被手改 |
| `archive_manifest_sha` | `LC_ALL=C sha256sum --strict --quiet -c` rc=0 **且** stdout 零行 **且** stderr 零行 **且**条目数＝4 | 有条目不符／有条目没被校到 |
| `archive_src_strict_red` | **负对照**：源文件在 `--strict` 下必须仍 rc≠0 | 缺陷真被修掉了 ⇒ 本门该删（红了就删它并记账） |

三例反证（在 workshop 的 `mktemp -d` 全量副本里跑，各 ~13 s）：

- **T-A 源改了没重导出**：往源尾加一行裸格式、清单不动 ⇒
  `RED archive_manifest_stale` rc=1（红得带着派生结果末 20 行）。
- **T-B 钉值与仓内件不符**：往源里加一枚全 0 sha **并同步重导出清单**（⇒ 门 5 该过）⇒
  `GATE archive_manifest_stale ok` 之后 `RED archive_manifest_sha rc=1 条目=5/4 失败行=1 stderr行=1`。
  这条是**关键一例**：它证明门 6 不是跟着门 5 的影子，它自己在算 sha。
- **T-C 负对照**：造一份完全 strict-clean 的源（注释保留＋只留 4 条规范行，`--strict` rc=0）⇒
  门 5、门 6 仍 ok，`RED archive_src_strict_red 源文件现在能过 --strict ⇒ …删掉本门并在 HANDOFF 记账` rc=1。

## 4. 正例读数（改后）

- 作者 worktree（git 检出，`repo_clean` 计入闸门数）：`tier=smoke gates=12 rc=0 wall=12 s`
  ／复跑一次 `gates=12 wall=15 s`。
- workshop 全量副本（非 git 检出 ⇒ `repo_clean` 记 NA 不计门数）：`gates=11 rc=0 wall=13 s`。
- `tools_syntax` 仍 364 件全过；`installer_selftest` 仍 15 断言＋16 格 `{BASE 1,CAUGHT 12,BLIND 3}`；
  `pack_verify` 仍 `archived_ok=66/66 extra=0 lost_registered=168`（本批没碰归档件本身）。

**门数账**：`smoke` 11→12／`full` 23→24（非 git 副本各再少 1 道，因 `repo_clean` 只在 git 检出里计数）。

**本批未重跑 `p5d2`／`p5d3`／`full`**（那要干净 `/tmp/p5d2`＋`/tmp/p5d3`，约 53 min）。
`p5d6_ci_battery.md` 里的 `full` 读数由脚本字节 `b032415e…` 跑出来，现脚本是 `a195434f…`；
两版 `diff -u` 只有 4 处 hunk：口径⑥注释、`EXP_*` 两行、门 3～7 那一段、三行**纯注释**门号（`门 7→8`／`门 8→9`／`门 9→10`）
⇒ `p5d2`／`p5d3` 那两段的**可执行语句一字未动**，故其读数仍是那一段的当前判据；
下一批若重跑 `full`，期望 `gates=24`。

## 5. 附带发现（instrument 常识，照登）

coreutils 8.32 的 `sha256sum --strict` 把**空行**也算 improperly formatted（最小复现：一枚合法 sha 行＋一个空行 ⇒ `WARNING: 1 line`，rc=1）。
⇒ 清单文件必须**无空行**（本清单 4 行，`--strict --quiet` rc=0）；
⇒ 将来真想把 `p5d5_pack_checksums.txt` 洗成 strict-clean 时，光把非 sha 行加 `# ` 前缀不够，**还得删掉那个空行**，否则门 7 会一直绿着掩盖"其实还差一行"。

## 6. pin 更替的记账口径（沿用 P5d3 先例）

`p5d6_ci_battery_checksums.txt` 里 `tool: b032415e… tools/ci_js_battery.sh` 是**首轮实测当时**的字节，
按 `p5d3_res_pin_checksums.txt` 对 `gate_installer.js`（`8fae40e7…` 旧值留在 p5d2 的 pin 里、新值 `15641079…` 落在 p5d3 的 pin 里）的先例：
**旧 pin 不改写**（它是那份历史读数的出处），当前字节落在 `evidence/p5d6b_manifest_checksums.txt`。

## 7. 不证明什么

不跑复刻本体，不出任何游戏侧结论；不证明 CI 已绿（仓内仍无 JS 侧 workflow，§7 第 4 条只差那条 YAML，仍待维护者点头）；
不覆盖 `_tests/` 三件；`archive_manifest_sha` 只保证**这 4 条 pin 指向的字节**没坏，
其余 168 条 lost(ABSENT) 的可获取性账仍只在 `p5d5_pack.js --verify` 与 `p5d5_pack_checksums.txt` 的覆盖账里。
