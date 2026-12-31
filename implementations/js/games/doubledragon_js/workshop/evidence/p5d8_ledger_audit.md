# P5d8a · workshop 校验单台账普查与严格化（issue #2 复审「重要限制」第 2 条的正面交账）

跑批环境：node v22.23.2 / coreutils sha256sum（`--strict`）／作者 worktree `@cbb68aff`。
**本文全部读数＝本地读数，不是 CI。**

## 1 起因与口径

复审（issue #2 第 2 条，2026-12-31T16:35:54Z）说："P5d6b 只为 P5d5 pack 生成这份 4 项派生 manifest；
其余三十多份 checksums 文件没有获得同类严格清单，且其中 run/probe 路径有作者本机依赖。"

实测面比"三十多份"大：按 basename 含 `checksum|sha256` 普查 workshop，共 **150** 份台账。
旧台账**排版有六种**，且注释/散文里故意留着"修前 sha"（按设计不等于现值）⇒ 不能一把梭 `sha256sum -c`。
本批工具 `tools/p5d8_ledger_audit.js` 的口径：只认非注释行上"恰一枚 64hex + 恰一枚路径样 token"的机器条目；
绝对路径一律不看盘（作者本机残留）；现值＝仓内文件当前字节；派生清单只收【仓内相对＋现值相符＋跨台账单值】。

## 2 普查读数（`tools/p5d8_verify.sh` 门 5 钉住的 11 项）

```json
{
 "ledger_files": 150,
 "line_kinds": {
  "comment_lines": 1074,
  "prose_sha_lines": 27,
  "prose_other_lines": 192,
  "declare_only": 108,
  "ambiguous": 176
 },
 "machine_formats": {
  "hex__path": 1322,
  "sha256_kw__hex__path": 54,
  "hex__size__path": 68,
  "hex__path__size": 81,
  "label__hex__path": 17,
  "key__hex__path": 235
 },
 "entries_machine": 1777,
 "entry_verdicts": {
  "match": 1334,
  "mismatch": 14,
  "not_a_path": 0,
  "missing_abs_local_tmp": 202,
  "missing_uncommitted": 227,
  "outside_repo": 0,
  "verdict_sum": 1777
 },
 "manifest_paths": 1277,
 "cross_ledger_conflicts": 9,
 "ledgers_by_class": {
  "A1_canon_verifiable": 61,
  "A2_noncanon_verifiable": 17,
  "B_partial": 48,
  "C_no_machine_entry": 11,
  "D_mismatch": 13
 }
}
```
对账恒等式（工具自检，不齐就地 rc=3 拒出产物）：各档之和 1777 == 机器条目数 1777。

## 3 现钉清单 `evidence/p5d8_current.sha256`

* %d 条裸格式条目（`sha256sum -c` 直接可吃），从 workshop 根跑：`LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_current.sha256`
  ⇒ **rc=0／stdout 0 行／stderr 0 行／条目数 1277**（门 2）。
* 全部 1277 条路径均为 git 已跟踪件（实测未跟踪 0 条）。
* 每条都能在重跑条目账里找到 `match` 出处（门 3）⇒ 它是**派生件**，不是第二名册。
* 确定性：同一份仓，两次重跑六件产物逐字节相同（`OUT` 只换目录亦相同）。

## 4 取不到／不许对账的部分（登记，不洗成绿）

| 档 | 条数 | 含义 |
|---|---:|---|
| `missing_abs_local_tmp` | 202 | 台账写的是绝对路径（`/tmp/p1xx_run/...`），作者本机 run 产物，按设计取不到 |
| `missing_uncommitted` | 227 | 相对路径但仓内无此件（当年 run 产物未入库） |
| `ambiguous`（行） | 176 | 一行里多枚 sha 或路径多义 ⇒ 工具不猜，整行不校验 |
| `declare_only`（行） | 108 | `input:/run:/tool:` 之类只声明路径不带 sha ⇒ 无指纹可校 |
| `prose_sha_lines`（注释行） | 27 | 注释里的"修前 sha/第二跑对账"，按设计不对现值 |
| `outside_repo` | 0 | 修 D1 后应为 0（见 §6） |

⇒ 复审说的"作者本机依赖"**仍然存在**，本批只是把它从"混在假绿里"变成"有名字有条目的账"。

## 5 逐条归因：现值不符（14 条）与跨台账冲突（9 条）

结论先说：**这 14 条不是数据损坏，而是台账在记"过去那一刻的指纹"**——工具文件后来被改，旧台账照旧留着当时的 sha。
由此得出一条口径：**历史台账 ≠ 现值钉**；现钉清单因此只收现值相符者，冲突路径整条排除。

| 台账:行 | 现值文件 | 台账记的 sha | 现值 sha | 别册是否钉了现值 | 该文件最后入库 |
|---|---|---|---|---|---|
| `evidence/p5b121_checksums.txt:1` | `tools/p121_st61_writes.js` | `99de186bb8ef…` | `26b986c1aae8…` | 否（无册钉现值） | 706ff98c 2026-12-16 |
| `evidence/p5b128_checksums.txt:22` | `tools/p128_mode_writer.js` | `04ffdbe6baa8…` | `ab52bfc19d94…` | 是（evidence/p5b132_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b129_checksums.txt:19` | `tools/p129_scenestream_writer.js` | `e902cb2b75ca…` | `26d6f5d79c97…` | 是（evidence/p5b132_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b130_checksums.txt:12` | `tools/p130_d1_writer.js` | `e31cfd7dba9f…` | `005872ab2414…` | 是（evidence/p5b132_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b155_checksums.txt:8` | `evidence/p5b155_family_y.md` | `f34e144efe0d…` | `a111218c8ab5…` | 是（evidence/p5b156_checksums.txt） | 321d607d 2026-12-21 |
| `evidence/p5b43_checksums.txt:4` | `tools/station_guard.js` | `927ac832da3a…` | `05d130948c3b…` | 是（evidence/p5b46_checksums.txt） | f8fa44ce 2026-12-12 |
| `evidence/p5b45_checksums.txt:6` | `tools/idx434_forensics.js` | `868dd76afd6d…` | `f220de654665…` | 是（evidence/p5b46_checksums.txt） | f8fa44ce 2026-12-12 |
| `evidence/p5b85_checksums.txt:17` | `evidence/p5b84_checksums.txt` | `63a578323e0c…` | `869d25ebad05…` | 否（无册钉现值） | aa905057 2026-12-14 |
| `evidence/p5b86_checksums.txt:12` | `evidence/p5b84_checksums.txt` | `63a578323e0c…` | `869d25ebad05…` | 否（无册钉现值） | aa905057 2026-12-14 |
| `evidence/p5b87_checksums.txt:12` | `evidence/p5b83_checksums.txt` | `e990005377d0…` | `a2f80327b548…` | 否（无册钉现值） | fed22a9c 2026-12-14 |
| `evidence/p5b87_checksums.txt:15` | `evidence/p5b83_checksums.txt` | `89bec24a5102…` | `a2f80327b548…` | 否（无册钉现值） | fed22a9c 2026-12-14 |
| `evidence/p5b88_checksums.txt:15` | `evidence/p5b83_checksums.txt` | `89bec24a5102…` | `a2f80327b548…` | 否（无册钉现值） | fed22a9c 2026-12-14 |
| `evidence/p5d2_boot_lifecycle_checksums.txt:28` | `tools/gate_installer.js` | `8fae40e71d4b…` | `156410796901…` | 是（evidence/p5d3_res_pin_checksums.txt） | 7ce7961e 2026-12-31 |
| `evidence/p5d6_ci_battery_checksums.txt:6` | `tools/ci_js_battery.sh` | `b032415e195f…` | `a195434f2574…` | 是（evidence/p5d6b_manifest_checksums.txt, evidence/p5d6c_full_rerun_checksums.txt） | be3bc46d 2026-12-31 |

跨台账冲突（同一路径在册间取值不同 ⇒ 整条排除出现钉清单）：

* `evidence/p5b155_family_y.md`：2 个取值（出现次数 1, 1）
* `evidence/p5b83_checksums.txt`：2 个取值（出现次数 2, 1）
* `tools/ci_js_battery.sh`：2 个取值（出现次数 2, 1）
* `tools/gate_installer.js`：2 个取值（出现次数 1, 1）
* `tools/idx434_forensics.js`：2 个取值（出现次数 1, 1）
* `tools/p128_mode_writer.js`：2 个取值（出现次数 1, 1）
* `tools/p129_scenestream_writer.js`：2 个取值（出现次数 1, 1）
* `tools/p130_d1_writer.js`：2 个取值（出现次数 1, 1）
* `tools/station_guard.js`：2 个取值（出现次数 1, 1）

其中 `tools/gate_installer.js`／`tools/ci_js_battery.sh` 两条与本线已知改件史吻合
（前者 p5d4 修 opaque hook，后者 p5d6b 加三道门），其余 7 条属早期批次改工具没回钉——**照登不补钉**，见 §7 盲区 6。

## 6 本批自己咬到的五处缺陷（先咬自己，再谈门禁）

| # | 缺陷 | 怎么被抓到 | 处置 |
|---|---|---|---|
| D1 | 普查对**绝对路径**试盘 ⇒ 作者机 `/tmp/p163_out/...` 残留能 stat 到，产物随本机状态漂移（换目录重跑就红） | 沙箱 CTRL 首跑红 | 绝对路径一律不 stat，直接记 `missing_abs_local_tmp`（该档 151→202） |
| D2 | `outside_repo` 档没进任何计数 ⇒ 各档之和 1726 ≠ 机器条目数 1777（静默丢 51 条账） | 手算对账 | 补档＋**和数自检**：不齐 rc=3 拒出产物 |
| D3 | 门 3 的 node 判定只 `console.error` 不 `process.exit` ⇒ **永远绿** | 反证 N-B rc=0 | 补 `process.exit(bad?1:0)` |
| D4 | 补完 D3 后 `process.exit` 落在 `for` 循环体内 ⇒ **只查清单第一条就退** | 反证 N-B 仍 rc=0＋用 `NODE` 包装器 dump 实收程序 | 写成 `} process.exit(...)`（与闭合花括号同行） |
| D5 | 普查把自家产物 `p5d8_current.sha256` 当台账（basename 含 sha256）⇒ 台账数 150→151、条目账自增 | 门 1 首跑红 | 显式排除 `/^p5d8_/`；排除后与"产物尚未入库那一次"的六件产物逐字节相同 |

D3/D4 与 P5d6b 抓到的 `sha256sum -c` 假绿同构：**rc=0 不等于校到了**。区别只在这次是我自己写的门。
留一条可复跑的痕迹：把 `NODE` 指到一个把 `-e` 实参原样落盘的包装器，是唯一一次把"我看到的面板"和"node 收到的程序"对上的办法。

## 7 反证七例（`/tmp/p5d8_mut.sh`，沙箱副本内做，作者 worktree 全程未脏）

```
victim=evidence/gate_installer_selftest.json
N-A  rc=1  first_red=artifacts_stale            want=artifacts_stale            HIT
invented=tools/equivalence-debt.txt 6a54460299fe8b9ff669400656b86dc1843297454584f30d7c227402bb30ec70
N-B  rc=1  first_red=manifest_no_invention      want=manifest_no_invention      HIT
N-C  rc=1  first_red=artifacts_stale            want=artifacts_stale            HIT
N-D  rc=1  first_red=conflicts_excluded         want=conflicts_excluded         HIT
N-E  rc=1  first_red=legacy_ledgers_not_strict  want=legacy_ledgers_not_strict  HIT
N-F  rc=1  first_red=tally_expectations         want=tally_expectations         HIT
N-G  door-level strict_rc=1（非 0 即 HIT）  首行：evidence/gate_installer_selftest.json: FAILED
evidence/p100_tx_y_channel_tape_advL4.jsonl: FAILED
sha256sum: WARNING: 2 
CTRL rc=0 gates=6 first_red=
```
* N-A 改一枚被台账记过的文件字节 ⇒ **门 1 必先响**（派生账随之变）。这也说明门 2 的红在端到端次序下被门 1 遮蔽，
  所以门 2 的独立价值改成门级验证（N-G：把清单头两条 sha 互换 ⇒ `--strict -c` rc=1，首行 `…gate_installer_selftest.json: FAILED`）。
* N-B 篡改**生成器**让它伪造一条（真实文件＋真实 sha、但任何台账都没记过）并重导产物骗过门 1 ⇒ 门 3 红。
* N-C 手改入库清单删一行 ⇒ 门 1 红。N-D 让生成器放行一枚跨台账冲突路径（用其现值，strict 与出处账都过）⇒ 门 4 红。
* N-E 把一枚负对照台账原地转成裸格式（内容不动）⇒ 门 6 红。N-F 让生成器少报一个上报数字 ⇒ 门 5 红。
* CTRL（沙箱未改动）6 门全绿 rc=0 ⇒ 上面六枚红不是沙箱本身的红。

## 8 与既有账的关系

* 本批**没动** `tools/ci_js_battery.sh`（现值仍 `a195434f2574`），因此上一条发表的 `full rc=0 gates=25`（P5d6c）仍指着同一枚字节；
  把 `p5d8_verify.sh` 接进那条闸门会动它的字节、需要重跑 3100 s full 才能保住 pin ⇒ 留下一批与 A 项（JS workflow 落地）一起办。
* 本批也不改任何一份旧台账（150 份逐字节未动），全部结论走"另立派生件"的路子——沿用 P5d6b"不靠改写历史消掉缺陷"的口径。
* 本文所有读数都是**本地**读数。远端 CI 跑的仍是 `rust.yml`/`pages.yml`，与这 6 道门无关。

## 9 入库件校验

本批自己的校验单 `evidence/p5d8_ledger_audit_checksums.txt` 用**裸格式**（`sha256sum -c` 可吃），
因此它自己也在 `--strict` 下可校——这是对复审那条批评的直接回应：新立的账，先做到能被真校。
