# P5d8a＋P5d8b · workshop 校验单台账普查与严格化（issue #2 复审「重要限制」第 2 条的正面交账）

跑批环境：node v22.23.2 / coreutils sha256sum（`--strict`）／作者 worktree `@9d05d317`（P5d8b 的起跑基线＝P5d8a 落库后的远端末笔）。
**本文全部读数＝本地读数，不是 CI。**

## 1 起因与口径

复审（issue #2 第 2 条，2026-12-31T16:35:54Z）说："P5d6b 只为 P5d5 pack 生成这份 4 项派生 manifest；
其余三十多份 checksums 文件没有获得同类严格清单，且其中 run/probe 路径有作者本机依赖。"

实测面比"三十多份"大：按 basename 含 `checksum|sha256` 普查 workshop，共 **151** 份台账。
旧台账**排版有六种**，且注释/散文里故意留着"修前 sha"（按设计不等于现值）⇒ 不能一把梭 `sha256sum -c`。
本批工具 `tools/p5d8_ledger_audit.js` 的口径：只认非注释行上"恰一枚 64hex + 恰一枚路径样 token"的机器条目；
绝对路径一律不看盘（作者本机残留）；现值＝仓内文件当前字节；派生清单只收【仓内相对＋现值相符＋跨台账单值】。

## 2 普查读数（`tools/p5d8_verify.sh` 门 5 钉住的 11 项）

```json
{
 "ledger_files": 151,
 "line_kinds": {
  "comment_lines": 1074,
  "prose_sha_lines": 27,
  "prose_other_lines": 192,
  "declare_only": 108,
  "ambiguous": 176
 },
 "machine_formats": {
  "hex__path": 1331,
  "sha256_kw__hex__path": 54,
  "hex__size__path": 68,
  "hex__path__size": 81,
  "label__hex__path": 17,
  "key__hex__path": 235
 },
 "entries_machine": 1786,
 "entry_verdicts": {
  "match": 1341,
  "mismatch": 16,
  "not_a_path": 0,
  "missing_abs_local_tmp": 202,
  "missing_uncommitted": 227,
  "outside_repo": 0,
  "verdict_sum": 1786
 },
 "manifest_paths": 1277,
 "cross_ledger_conflicts": 9,
 "ledgers_by_class": {
  "A1_canon_verifiable": 62,
  "A2_noncanon_verifiable": 15,
  "B_partial": 48,
  "C_no_machine_entry": 11,
  "D_mismatch": 15
 }
}
```
对账恒等式（工具自检，不齐就地 rc=3 拒出产物）：各档之和 1786 == 机器条目数 1786。

## 3 现钉清单 `evidence/p5d8_current.sha256`

* 1277 条裸格式条目（`sha256sum -c` 直接可吃），从 workshop 根跑：`LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_current.sha256`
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

## 5 逐条归因：现值不符（16 条）与跨台账冲突（9 条）

结论先说：**这 16 条不是数据损坏，而是台账在记"过去那一刻的指纹"**——工具文件后来被改，旧台账照旧留着当时的 sha。
由此得出一条口径：**历史台账 ≠ 现值钉**；现钉清单因此只收现值相符者，冲突路径整条排除。

| 台账:行 | 现值文件 | 台账记的 sha | 现值 sha | 别册是否钉了现值 | 该文件最后入库 |
|---|---|---|---|---|---|
| `evidence/p5b121_checksums.txt:1` | `tools/p121_st61_writes.js` | `99de186bb8ef…` | `26b986c1aae8…` | 否（无册钉现值） | 706ff98c 2026-12-16 |
| `evidence/p5b128_checksums.txt:22` | `tools/p128_mode_writer.js` | `04ffdbe6baa8…` | `ab52bfc19d94…` | 是（evidence/p5b132_checksums.txt, evidence/p5d8b_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b129_checksums.txt:19` | `tools/p129_scenestream_writer.js` | `e902cb2b75ca…` | `26d6f5d79c97…` | 是（evidence/p5b132_checksums.txt, evidence/p5d8b_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b130_checksums.txt:12` | `tools/p130_d1_writer.js` | `e31cfd7dba9f…` | `005872ab2414…` | 是（evidence/p5b132_checksums.txt, evidence/p5d8b_checksums.txt） | 2f9db4b4 2026-12-17 |
| `evidence/p5b155_checksums.txt:8` | `evidence/p5b155_family_y.md` | `f34e144efe0d…` | `a111218c8ab5…` | 是（evidence/p5b156_checksums.txt, evidence/p5d8b_checksums.txt） | 321d607d 2026-12-21 |
| `evidence/p5b43_checksums.txt:4` | `tools/station_guard.js` | `927ac832da3a…` | `05d130948c3b…` | 是（evidence/p5b46_checksums.txt, evidence/p5d8b_checksums.txt） | f8fa44ce 2026-12-12 |
| `evidence/p5b45_checksums.txt:6` | `tools/idx434_forensics.js` | `868dd76afd6d…` | `f220de654665…` | 是（evidence/p5b46_checksums.txt, evidence/p5d8b_checksums.txt） | f8fa44ce 2026-12-12 |
| `evidence/p5b85_checksums.txt:17` | `evidence/p5b84_checksums.txt` | `63a578323e0c…` | `869d25ebad05…` | 否（无册钉现值） | aa905057 2026-12-14 |
| `evidence/p5b86_checksums.txt:12` | `evidence/p5b84_checksums.txt` | `63a578323e0c…` | `869d25ebad05…` | 否（无册钉现值） | aa905057 2026-12-14 |
| `evidence/p5b87_checksums.txt:12` | `evidence/p5b83_checksums.txt` | `e990005377d0…` | `a2f80327b548…` | 是（evidence/p5d8b_checksums.txt） | fed22a9c 2026-12-14 |
| `evidence/p5b87_checksums.txt:15` | `evidence/p5b83_checksums.txt` | `89bec24a5102…` | `a2f80327b548…` | 是（evidence/p5d8b_checksums.txt） | fed22a9c 2026-12-14 |
| `evidence/p5b88_checksums.txt:15` | `evidence/p5b83_checksums.txt` | `89bec24a5102…` | `a2f80327b548…` | 是（evidence/p5d8b_checksums.txt） | fed22a9c 2026-12-14 |
| `evidence/p5d2_boot_lifecycle_checksums.txt:28` | `tools/gate_installer.js` | `8fae40e71d4b…` | `156410796901…` | 是（evidence/p5d3_res_pin_checksums.txt, evidence/p5d8b_checksums.txt） | 7ce7961e 2026-12-31 |
| `evidence/p5d6_ci_battery_checksums.txt:6` | `tools/ci_js_battery.sh` | `b032415e195f…` | `6ad6dff87fbd…` | 是（evidence/p5d8b_checksums.txt） | a2932900 2026-12-31 |
| `evidence/p5d6b_manifest_checksums.txt:8` | `tools/ci_js_battery.sh` | `a195434f2574…` | `6ad6dff87fbd…` | 是（evidence/p5d8b_checksums.txt） | a2932900 2026-12-31 |
| `evidence/p5d6c_full_rerun_checksums.txt:13` | `tools/ci_js_battery.sh` | `a195434f2574…` | `6ad6dff87fbd…` | 是（evidence/p5d8b_checksums.txt） | a2932900 2026-12-31 |

跨台账冲突（同一路径在册间取值不同 ⇒ 整条排除出现钉清单）：

* `evidence/p5b155_family_y.md`：2 个取值（出现次数 2, 1）
* `evidence/p5b83_checksums.txt`：3 个取值（出现次数 2, 1, 1）
* `tools/ci_js_battery.sh`：3 个取值（出现次数 1, 2, 1）
* `tools/gate_installer.js`：2 个取值（出现次数 2, 1）
* `tools/idx434_forensics.js`：2 个取值（出现次数 1, 2）
* `tools/p128_mode_writer.js`：2 个取值（出现次数 1, 2）
* `tools/p129_scenestream_writer.js`：2 个取值（出现次数 2, 1）
* `tools/p130_d1_writer.js`：2 个取值（出现次数 2, 1）
* `tools/station_guard.js`：2 个取值（出现次数 2, 1）

其中 `tools/gate_installer.js`／`tools/ci_js_battery.sh` 两条与本线已知改件史吻合
（前者 p5d4 修 opaque hook，后者 p5d6b 加三道门、P5d8b 再加门 7b），其余属早期批次改工具没回钉。
**P5d8b 已把这批冲突路径的现值钉补上**——派生件 `evidence/p5d8b_checksums.txt`＋门 7/8/9（见 §10）；补的是**现值**钉，旧台账里那些「过去那一刻的指纹」一份未改。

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

### 7b P5d8b 为门 7/8/9 追加的四例（工装 `/tmp/p5d8b_mut.sh`，日志 `/tmp/p5d8b_mut.log`）

```
N-H  first_red=tally_expectations   want=repin_strict    door_rc=1  HIT（门级红，端到端被 tally_expectations 遮蔽）
     端到端先响：RED  tally_expectations         普查读数与钉住的期望值不符(11 项) ⇒ 要么台账变�
     换入=evidence/gate_installer_selftest.json
N-I  first_red=repin_set_eq         want=repin_set_eq    door_rc=1  HIT（端到端）
     子句证据：冲突账里的路径没被现值钉覆盖|同一路径同时出现在现值钉与现钉清单（双册重复声称）|现值钉了一条不在冲突账里的路径|
N-J  first_red=current_manifest_count want=repin_strict    door_rc=1  HIT（门级红，端到端被 current_manifest_count 遮蔽）
     入库钉条数=10（期望 9）；端到端先响：RED  current_manifest_count     条目数 1278 ≠ 期望 1277（清单条数本身就是判据）
N-K  first_red=tally_expectations   want=repin_derived   door_rc=1  HIT（门级红，端到端被 tally_expectations 遮蔽）
     端到端先响：RED  tally_expectations         普查读数与钉住的期望值不符(11 项) ⇒ 要么台账变�
CTRL rc=0 gates=9 first_red= 门级 d7=0 d8=0 d9=0
```

口径：每例记**两本账**——端到端登记「第一道响的门」，门级单跑该门自己的判据。读数：

| 例 | 篡改 | 端到端第一道响 | 门级（单跑该门） | 判定 |
|---|---|---|---|---|
| N-H | 派生器把一枚现值钉写成别册旧值（错 sha） | `tally_expectations`（门 5） | 门 8 strict rc=1 | HIT（门级） |
| N-I | 名单里一条冲突路径换成一枚已在现钉清单里的路径（条数不变／sha 正确） | **`repin_set_eq`（门 9）** | 门 9 rc=1 | HIT（端到端） |
| N-J | 派生器多钉一条（10 条） | `current_manifest_count`（门 2 条数子句） | 门 8 条数 rc≠9 | HIT（门级） |
| N-K | 真改被钉文件字节＋重导六件产物（不重派生钉） | `tally_expectations`（门 5） | 门 7 派生件≠入库件 | HIT（门级） |
| CTRL | 未改动 | 无（9 门全绿） | 三门门级判据都为 0 | 不误响 |

⇒ 门 7/8 的端到端红被前面的门遮蔽（现值钉自身也被普查语料吃进去，改它必然先动普查读数）；本批只在门级证过它们会红，**不写成端到端覆盖**。

## 8 与既有账的关系

* `tools/ci_js_battery.sh` 在 **P5d8b 改了字节**（现值 `6ad6dff87fbd`＝新增门 7b 调本脚本九道子门）⇒ P5d6c 那条 `full rc=0 gates=25`（旧字节 `a195434f2574…`）从此只是**历史读数**，不再指着当前字节；当前字节的 smoke／full 读数见 §10 与 HANDOFF 第二百二十四段。
* 旧的 150 份台账逐字节未动；第 151 份（`evidence/p5d8b_checksums.txt`）是本批新立的**派生**钉，它也进普查语料 ⇒ 台账数／机器条目／match／mismatch 四项读数随 P5d8a 的变化（1777→1786 条目、1334→1341 match、14→16 mismatch）全是这一件新册＋ ci_js_battery.sh 改字节所致，不是旧数据坏了，全部结论走"另立派生件"的路子——沿用 P5d6b"不靠改写历史消掉缺陷"的口径。
* 本文所有读数都是**本地**读数。远端 CI 跑的仍是 `rust.yml`/`pages.yml`，与这 9 道门无关。

## 9 入库件校验

本批自己的校验单 `evidence/p5d8_ledger_audit_checksums.txt` 用**裸格式**（`sha256sum -c` 可吃），
因此它自己也在 `--strict` 下可校——这是对复审那条批评的直接回应：新立的账，先做到能被真校。
**P5d8c 后这份自校验单是 12 件**：P5d8b 从 10 件扩到 11 件（新增 `tools/p5d8b_repin.js` 与 `evidence/p5d8b_checksums.txt`），P5d8c 再加一枚 `evidence/p5d8b_full_rerun.md`（full 重跑账）。清单里每一件都在 `--strict` 下真校：`LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_ledger_audit_checksums.txt` ⇒ rc=0／stdout 0 行／stderr 0 行。

## 10 P5d8b 补记：冲突路径的**现值钉**＋接进 ci_js_battery

起因＝本批 §7 盲区 6 自己记下的一句话：**9 条冲突路径整条排除在册外 ⇒ 它们连一份裸格式现值钉都没有**，其中两枚是承重仪器（`tools/gate_installer.js`／`tools/ci_js_battery.sh`）。做法三件：

1. 新派生器 `tools/p5d8b_repin.js`：名单只从 `p5d8_tally.json` 的 `cross_ledger_conflicts` 取（不是手挑），sha 现读盘，只写裸格式；取不到／越界 ⇒ rc=3 拒出半份清单 ⇒ 产出 `evidence/p5d8b_checksums.txt`（9 条）。
2. `tools/p5d8_verify.sh` 六门→**九门**：门 7 `repin_derived`（入库钉＝重跑派生件，逐字节）／门 8 `repin_strict`（strict rc=0＋stdout/stderr 零行＋条数＝9）／门 9 `repin_set_eq`（钉名单与冲突账**集合相等**，且与 `p5d8_current.sha256` 互斥 ⇒ 同一路径不许双册声称）。
3. `tools/ci_js_battery.sh` 新增门 7b `ledger_battery`：smoke／p5d2／p5d3／full 四档都先跑这九道子门，产物只落 `$OUT/p5d8` 不写仓 ⇒ 门 10 的「仓仍干净」判据不受影响。代价照登：它动了 `ci_js_battery.sh` 的字节 ⇒ 旧 pin 作废，当前字节必须重跑 full（读数见 HANDOFF 第二百二十四段）。

### 10b 现值钉的内容（派生件；两次独立派生逐字节相同）

```
a111218c8ab5ec913b7fb67581b342e06f6cdb830a2aee998a7c69f033a46255  evidence/p5b155_family_y.md
a2f80327b5486e261598a4005155c8db79de0e05f235a643e925c1904e4c75b0  evidence/p5b83_checksums.txt
6ad6dff87fbd0c24b4b22f912ae6dba97ee09c55048fd87295b55173cac452f4  tools/ci_js_battery.sh
1564107969017f430c94a931dab9448b8b635854b4e742ea03de5e7751b703d1  tools/gate_installer.js
f220de65466500699bacae1986cc6fb61b3679d4741854dc7f54ccc965e3cadf  tools/idx434_forensics.js
ab52bfc19d9432846b525cd44cff40e1e55a6a2c0018033b32c94571ac0ecb23  tools/p128_mode_writer.js
26d6f5d79c97320889b005665617bb29ef8ab6eb25b7402b6af8d888de5c9567  tools/p129_scenestream_writer.js
005872ab24148ca651a0eee923bdd6ea9db19947f188dc78df49966833132fc6  tools/p130_d1_writer.js
05d130948c3b1ef3012d82aef7a2a1e52ba668604112baf231d3c7b68a10cfb8  tools/station_guard.js
```

### 10c P5d8b 的盲区（照登）

* 门 7/8/9 里只有门 9 端到端响过（N-I）；门 7/8 的端到端被门 1／门 2／门 5 遮蔽，只在门级证过红（§7b）。
* 现值钉派生自冲突账：哪天某条冲突被抹平（旧册被改写或取值归一），门 9 的集合相等会先响 ⇒ 届时要么把它并进 `p5d8_current.sha256`，要么显式摘门记账，不许悄悄留一条不再冲突的钉。
* 现值钉只钉「现在这份字节」，不证明这份字节是对的——承重仪器的正确性仍归 `gate_installer_selftest` 的真对象断言与 p5d2／p5d3 跑批对拍，本批一条也没替它们说话。
