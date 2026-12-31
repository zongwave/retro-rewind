# P5e1 既有带 `tape_play_l8` 接入两本长跑（schema 沿用 dd2-p5d2/v1 与 dd2-p5d3/v1）

**一句话**：仓库里早就躺着一条 100000 帧、自带 3 枚 resets 的带 `tapes/tape_play_l8.json`（sha `844a74d0b3713b64…`），
但 P5d2/P5d3 两本长跑只跑 5 带 ⇒ 它在"多重置 boot 生命周期"与"RES 引脚硬复位"两本账上**零覆盖**。
本批把它接进两本长跑（复位点取带子自带的 `resets`，不另造），交读数、交判据真响性、并**逐项证明老带没漂**。

生成器＝`tools/p5e1_gen_evidence.js`（本文件由它生成，每个数字现读，无手抄）。带子：输入数组长度 100000 帧／pokes=7／resets=[38149,60843,86393]／softlockAt=null；
**本批两本都只跑到 96000 帧**（`p5d2_run_all.sh`／`p5d3_run_all.sh` 的 FR 表口径＝第 8 关长带取 96000，与 play_l6 的 92000 同族），带子尾部那 4000 帧本批没吃。

## 1. 跑批（作者本机，非 CI）

| 本 | 跑批目录 | run_all 自报 | run_all 自报的环境行 |
|---|---|---|---|
| p5d2 | `/tmp/p5d2` | `runs: r1=24 r2=12 pass=36` | `env: node=v22.23.2 cwd=/tmp/p5b168dev/implementations/js/games/doubledragon_js/workshop OUT=/tmp/p5d2 JOBS=20` |
| p5d3 | `/tmp/p5d3` | `runs: r1=24 r2=12 pass=36` | `env: node=v22.23.2 cwd=/tmp/p5b168dev/implementations/js/games/doubledragon_js/workshop OUT=/tmp/p5d3 JOBS=20` |

份数账（先把上一段会话里传开的"42 份"这个口头数纠掉）：每本 6 带 ×（4 档 r1 ＋ 2 档 r2 复跑）＝**36 份运行流**（与 run_all 自报 `pass=36` 同尺），两本合计 **72** 份；其中本批新增的新带运行流 **12** 份（每本 4＋2）。全部在盘且非空：p5d2 36/36，p5d3 36/36。
生成器现读 host＝`linux arm64`／node `v22.23.2`（跑批与生成同机同 node）；仪器/汇总/installer 字节 sha 见 §7。
**顺带登记一处口径不一致**：两份老 checksums 台账的抬头写`node v22.23.2（linux x86_64）`，而本机实测是 `linux arm64` ⇒ 老台账抬头的机器口径与当前作者机不同尺（可能出自早先另一台跑批机）。只登记，不据此外推"运行流字节与 host 无关"——那件事只有 §6 的归因读数支持。

## 2. 新带读数（p5d2＝boot 生命周期，boots=4）

| 档/量 | 读数 |
|---|---|
| boots | 4 |
| teardown 八门到站 | g245=96092 / g263=96092 / g26d=46864 / g317=46864 / g503=3236 / g110=2034 / g116=2061 / gnmi=176104 |
| doublewrap 八门到站（二次计数） | g245=192184 / g263=192184 / g26d=93728 / g317=93728 / g503=6472 / g110=4068 / g116=4122 / gnmi=352208 |
| DW/control ⇄ teardown 倍数 | **恰 2×**（逐门） |
| depth 键集（teardown / doublewrap） | {"g245":["1"],"gnmi":["1"],"n1ee25":["1"],"i1ff2d":["1"]} / {"g245":["1","2"],"gnmi":["1","2"],"n1ee25":["1","2"],"i1ff2d":["1","2"]} |
| 不拆钩档残留 | 9 |
| idiom 名册污染 taintGen／repaired 逐 boot | [0,11,11,11]／[0,22,22,22] |
| uninstall 后全表钩数 | 0 |
| 末 boot 指纹 frameBufSha | `1614999635a59647…` |

逐门 depth 恒 1（teardown 档）／doublewrap 档现 1∧2 两层——与 p5b167/p5b168 记的二次计数机理同形；`noTeardownLeftover`>0 是**不拆钩档**该有的样子（不收尾就留钩），不是缺陷。

## 3. 新带读数（p5d3＝RES 引脚硬复位）

| 量 | 读数 |
|---|---|
| RES 事件帧（取带子自带 resets） | [38149,60843,86393] |
| 复位签名 sigs | 4（＝1＋注入数 ⇒ 消费确证） |
| 段数 | 4 |
| teardown Σ到站（std 八门） | g245=96092 / g263=96092 / g26d=46864 / g317=46864 / g503=3236 / g110=2034 / g116=2061 / gnmi=176108 |
| teardown Σ到站（idiom/native 十二门） | i1ff2d=1026478 / i1ea7b=930636 / i1eb19=930636 / i1077b=629126 / i145a6=355419 / ib394=410571 / n1ee25=19373529 / n1fb41=12039105 / n1eddb=118294839 / n1fe72=1440688 / n148e8=2189952 / n1d842=2626176 |
| 指纹对照 ctrl⇄td／quiet⇄inert | ok／ok |

X 跨仪器腿：p5d2 boots=4、p5d2 复位帧 [38149,60843,86393] ⇄ 本批 RES 帧 [38149,60843,86393] **逐帧同**；首 boot 快照⇄seg0 同帧等（该腿只比首 boot，判据绿）。
**跨仪器末态差字段（XDIV 只登记不判据）**：ramFbSha,frameBufSha,cyc,pc,sp,a,x,y,odd——boots>1 的带上 p5d2 与 p5d3 末段不同源（两本仪器的收尾动作不同），既有各带同形，不是新带特例。

## 4. 新 PIN（实测回填，钉值⇄实测在生成器里逐键 assert 相等）

| 件 | 键 | 值 |
|---|---|---|
| p5d2 | boots | 4 |
| p5d2 | stdArrivalsTeardown | {"g245":96092,"g263":96092,"g26d":46864,"g317":46864,"g503":3236,"g110":2034,"g116":2061,"gnmi":176104} |
| p5d2 | stdArrivalsDW | {"g245":192184,"g263":192184,"g26d":93728,"g317":93728,"g503":6472,"g110":4068,"g116":4122,"gnmi":352208} |
| p5d2 | depthKeysTeardown | {"g245":["1"],"gnmi":["1"],"n1ee25":["1"],"i1ff2d":["1"]} |
| p5d2 | depthKeysDW | {"g245":["1","2"],"gnmi":["1","2"],"n1ee25":["1","2"],"i1ff2d":["1","2"]} |
| p5d2 | noTeardownLeftover | 9 |
| p5d2 | taintGenPerBoot | [0,11,11,11] |
| p5d2 | repairedPerBoot | [0,22,22,22] |
| p5d2 | tableHookedAfterUninstall | 0 |
| p5d2 | fpLastBoot | 1614999635a59647 |
| p5d3 | sigs_play_l8 | 4 |
| p5d3 | segs_play_l8 | 4 |
| p5d3 | arr_teardown_g245_play_l8 | 96092 |
| p5d3 | arr_teardown_gnmi_play_l8 | 176108 |
| p5d3 | prgBeforeEv0_play_l8 | 12,13,14,15 |
| p5d3 | prgAfterEv0_play_l8 | 12,13,14,15 |
| p5d3 | fpLastCtrl_play_l8 | 0fce088edf2e5aec635e9b387b837eee6de847364e74a94cf5ace066124aa43f |

共 10＋7 键。

## 5. 判据真响性（两本突变电池，strict）

| 电池 | 格子总数 | tally |
|---|---|---|
| p5d2_mutate | 93 | BASE=1 CAUGHT=74 REGISTER=8 BLIND=5 GREEN=5 |
| p5d3_mutate | 43 | BASE=1 CAUGHT=32 REGISTER=1 BLIND=5 GREEN=4 |

本批新增 6 格（每本 3 格：两枚 RED 正例＋一枚实测校正格），逐格转录电池 json：

| 电池 | 格子 | 声明 | 实测归属 | 结论 | 首响一句 |
|---|---|---|---|---|---|
| p5d2 | `k_teardown_pre1_l8` | RED/K | K | CAUGHT | Error: K teardown 档装前层数≠0 play_l8 b=1 g245 pre=1 |
| p5d2 | `dw_nested0_l8` | RED/DW | DW | CAUGHT | Error: DW doublewrap 档看不见自嵌套 play_l8 b=1 g245 |
| p5d2 | `pin_boots_play_l8` | REG/B | B | REGISTER | Error: B boots 与预期不符 play_l8 3≠4 |
| p5d3 | `b_sp_l8` | RED/B | B | CAUGHT | Error: B teardown/play_l8 sig1 sp=fe≠fd（复位序三压栈） |
| p5d3 | `a2_sametable_false_l8` | RED/A2 | A2 | CAUGHT | Error: A2 teardown/play_l8 seg0 复位后实例件换了（table/mem/ppu） |
| p5d3 | `pin_arr_td_g245_l8` | RED/PIN | PIN | CAUGHT | Error: PIN arr_teardown_g245_play_l8 钉=96092 实测=96093 |

**交底**：`pin_boots_play_l8` 声明的是 B，实测先被别的腿抓住 ⇒ 如实登记成 REGISTER（不是本腿有牙）。该格是用 `--measure` 实测校正过的：初版按"应当归属"声明，实测落 B ⇒ 改声明并在此记账。

## 6. 老带未漂（本批只加带，不许动老读数——三条证人）

**(a) p5d3 老带 20 枚 run 钉裸字节复校**：`20/20` 条 sha256 相等（逐条现算，与 `sha256sum --strict -c` 同判）。

**(b) p5d2 老带 20 枚 run 钉裸字节复校＝0/20 相符、20 条不符**——这 20 条**不是本批造成的**，两条归因：

- 与仓内 `evidence/p5d5_run_streams.tar.gz` 归档件归一 `installerSha` 后逐字节比较 ⇒ **20/20** 份逐字节相同（差异只在被归一的那枚字段）；未归一时差异字段清单：每份均为 `installerSha`（归档 `8fae40e7…` ⇄ 现 `15641079…`，即 `gate_installer.js` 在 **P5d4 `7ce7961e`** 的 opaque 分支修复）。
- 本批改带前的跑批备份 `/tmp/p5d2_pre_p5e1_1798746397` ⇄ 现跑批目录：老带运行流**逐字节相同 30 份／不同 0 份／备份里缺席 0 份**⇒ 本批一个字节都没碰老带运行流。

**由此登记一条既有缺陷（不是本批引入）**：`evidence/p5d2_boot_lifecycle_checksums.txt` 的 20 枚 `run:` 钉自 **P5d4 `7ce7961e`** 起就校不过——运行流的 `tail` 里嵌了 `installerSha`，换安装器字节即换运行流 sha，而台账没随之重跑重钉。p5d6c 当时用"归一 `installerSha`"口径对拍归档件（故报 20/20），掩盖了"对裸钉已失效"这一事实。本批**不修它**（修＝重跑重钉 20 份运行流＋重派生已钉件 ⇒ 越出"只加带"的范围，且会让老证据件改字节），只登记。

**(c) 五带读数逐项对读**（仓内已钉 json ⇄ 本批新汇总 json）：

| 带 | p5d2 PIN 整枚相等 | p5d3 读数（sigs/段数/g245/gnmi/n1eddb）相等 |
|---|---|---|
| pause | ok | ok |
| over | ok | ok |
| bossinj | ok | ok |
| play_l4 | ok | ok |
| play_l6 | ok | ok |

## 7. 本批改动件（sha256，现读盘）

> 口径：本表是**出件那一刻**的盘上字节。本件由生成器重放产生 ⇒ 若后续批次又动过这些工具，这里显示的是**最新**字节而非 P5e1 当时字节；P5e1 时点的读数由仓内历史作证（`git show ed07f1ce:implementations/js/games/doubledragon_js/workshop/evidence/p5e1_play_l8.md` 第 7 节）。

| 件 | sha256 |
|---|---|
| `workshop/tools/p5d2_run_all.sh` | `026d6938bde8c6124c3c67002eb0b581cc3b48e98b399a644995c36bb372c975` |
| `workshop/tools/p5d3_run_all.sh` | `7daec44c483a333efb8eccad7d68e980de6f6493b705e35be63df356a129e39f` |
| `workshop/tools/p5d2_summarize.js` | `138c9e346f8f0cf7d2eb1e43d74691005c91bbee92fc62a2a3a5b8fbe7365383` |
| `workshop/tools/p5d3_summarize.js` | `1628b4830adc29b4ef6e2374e9f644dadcd155b19b9c35629482694cad93e478` |
| `workshop/tools/p5d2_mutate.py` | `f42f192c94fdb98ac277531e1f2c89011c1355b094ca4f4e1becd9340f3958ef` |
| `workshop/tools/p5d3_mutate.py` | `016e09dba890b4e1d4edad2e757b021f37d7d1f4b33f015bf92b30d317a27c7c` |
| `workshop/tools/ci_js_battery.sh` | `d5b7b646ad7473dbaf4c6cd03507713967bc69ef58f7a46f4a598a4d73154f60` |
| `workshop/tools/p5e1_gen_evidence.js` | `ea87d2ba41f6b363a009118435bdc1f59efb5268f26c474a2f2a2d697ba5c81d` |
| `workshop/tools/p5d8_verify.sh` | `4b9dcdd602a2a3dbd521ad55bcd88aadcf42f018dbd6cd45d9e0a93642ad2adb` |
| `workshop/evidence/p5e1_play_l8.md` | 见 `evidence/p5e1_play_l8.sha256`（裸格式自校验单） |

## 8. 改判据账（改了判据必须留名）

- `tools/ci_js_battery.sh` 的 `EXP_RUNS_LINE`：`r1=24 r2=12 pass=36` → `r1=24 r2=12 pass=36`（5 带→6 带）。这一条是**放宽跑批计数期望**，不改任何判定强度。
- 门名集合：新增 [game_xcheck_tr,game_xcheck_tr_buf,game_xcheck_cmp,game_xcheck_cmp_buf,game_xcheck_neg_tr,game_xcheck_neg_tr_verdict,game_xcheck_neg_cmp,game_xcheck_neg_cmp_verdict]／移除 []（射程注意：门名也可由变量拼出（`say "$g"`／`na "game_xcheck_long_$leg"` 一类；计数含 `run`/`allgrep` 自身定义 ⇒ 基线 4），本批 4→9；拼出来的那部分门名证人取不到名字，其名册账见 `evidence/p5e2_game_xcheck.md` ⑥）。
- 两本突变电池 tally 期望：`ci_js_battery.sh` 对 mutate 只核"有 `^TALLY ` 行"（不核具体数）⇒ 格子数 90→93／40→43 **不需要**改 EXP_*；改的是电池文件本身。
- **未改**：仪器字节（`p5d2_boot_lifecycle.js`／`p5d3_res_pin.js`／`gate_installer.js`）、**门名册已改（不在未改之列：上一条是证人射程内的读数，完整名册账见 `evidence/p5e2_game_xcheck.md` ⑥）**、`idiom/`、`_tests/`、`.github/**`。

**p5d8 台账连带账**（改工具字节＋新增台账必然牵动 p5d8 普查，这里逐项留名）：
- `tools/p5d8_verify.sh` 的 EXP_* 重钉 4 项：`EXP_LEDGERS` 152→153／`EXP_ENTRIES` 1802→1806／`EXP_ENTRY_MATCH` 1351→1355／`EXP_MANIFEST` 1274→1278。
  牵动原因两条，都可复算：① 相比 HEAD 时点：台账 152→153、机器条目 1802→1806（逐台账在 `evidence/p5d8_ledger_census.jsonl`，差集可复算，本件不手抄台名）；
  ② `cross_ledger_conflicts` 15→15：本批**没有**新增冲突路径 ⇒ 换字节的工具由现值钉 `evidence/p5d8b_checksums.txt` 与本台账重派生覆盖（老账里的历史钉随之消失）；
     `manifest_paths` 1274→1278（净 +4；逐项出处在 `evidence/p5d8_ledger_entries.jsonl` 的 verdict 字段，可复算，此处不手抄分项）；
     `entry_verdicts.mismatch` 22→22：**未新增历史钉**＝老台账已随本批重派生。
- 随之重派生的入库件：六件普查产物（`p5d8_ledger_census.jsonl`／`p5d8_ledger_entries.jsonl`／`p5d8_current.sha256`／`p5d8_tally.json`／`p5d8_ambiguous.txt`／`p5d8_declare_only.txt`）＋`evidence/p5d8b_checksums.txt`（现值钉 15→15 条）＋12 件自校验单 `evidence/p5d8_ledger_audit_checksums.txt`。
- **口径决定**：12 件自校验单是**枚举式**（p5d8 自家仪器名单），本批**不扩名单** ⇒ `p5e1_play_l8.md`／`.sha256` 不在其中，改由本批 `evidence/p5e1_play_l8.sha256` 自校；两册不重复声称同一路径。

## 9. 新带运行流 sha（作者本机绝对路径，**不入库**）

72 份运行流（本批 36＋36）跑在作者本机 `/tmp/p5d2`／`/tmp/p5d3`，仓内只有 sha 没有字节 ⇒ 第三方 clone 拿不到（这是 p5d8 普查记在案的"未入库 run 产物"一族，本批 +12 枚新带运行流）。
可获取路径：既有 5 带的归档件在 `evidence/p5d5_run_streams.tar.gz`；**新带未入档**（p5d5 的条目来源是既有 checksums 的 `run:` 行，本批不为新带立 `run:` 行——见 §10 盲区 3）。

| 本 | 档/跑 | 文件 | 字节 | sha256 |
|---|---|---|---|---|
| p5d2 | r1/control | `play_l8` | 9382 | `313d3244475864440411c324e50e0a536927eaa984a938843760985f4025f1b6` |
| p5d2 | r1/teardown | `play_l8` | 48556 | `80ceb9a6ce74f82e1cf4556bedb0215802b1d05b477e22c851751827e12c370b` |
| p5d2 | r1/no-teardown | `play_l8` | 52723 | `26a93992dce26a9de0446385a974e188f6fc4cc74ab1f572520925a3ca864b18` |
| p5d2 | r1/doublewrap | `play_l8` | 67124 | `340cba7e481fc9185d375930fd6b1a27b11f9656b01cd0f17cb1ce458db38367` |
| p5d2 | r2/control | `play_l8` | 9382 | `313d3244475864440411c324e50e0a536927eaa984a938843760985f4025f1b6` |
| p5d2 | r2/teardown | `play_l8` | 48556 | `80ceb9a6ce74f82e1cf4556bedb0215802b1d05b477e22c851751827e12c370b` |
| p5d3 | r1/control | `play_l8` | 10168 | `cd3b509b0947c32c5f7671039d56f5a45297895d64795c2fee4a9d0394b3aeb0` |
| p5d3 | r1/teardown | `play_l8` | 31112 | `c2c174c7df42a5eff09cd53b645b0590f4e640975a1f3c0d4b2078a3aed5eb98` |
| p5d3 | r1/inert | `play_l8` | 18709 | `e7271c54bca36e12e627b660f3dbff2b9294f5854053762d9666399c79c87e32` |
| p5d3 | r1/quiet | `play_l8` | 4219 | `2305af13bf5e1107c1b358c28cc20bc8f0cb0d0df6fdd084cb7e5047ea153bd8` |
| p5d3 | r2/control | `play_l8` | 10168 | `cd3b509b0947c32c5f7671039d56f5a45297895d64795c2fee4a9d0394b3aeb0` |
| p5d3 | r2/teardown | `play_l8` | 31112 | `c2c174c7df42a5eff09cd53b645b0590f4e640975a1f3c0d4b2078a3aed5eb98` |

## 10. 盲区（本批不证明）

1. **只到 instrumentation 级**：boots/sig/depth/指纹是"仪器看得见的事实"，不是玩法结论；不跑复刻本体、不对 jsnes oracle 对拍（RES 路无同粒度原语，口径同 p5d3）。
2. **不是 CI**：`.github/workflows/` 一字未动 ⇒ JS 闸门在 Actions 里运行次数仍 0；本文所有读数是**本地**。
3. **新带运行流不入档不入钉**：p5d5 归档器只认既有 checksums 的 `run:` 行，本批没为新带立 `run:` 行 ⇒ 72 份运行流里新带那 12 份只有本件 §9 的 sha 表可对照（作者本机在盘）。
4. **老证据件仍是 5 带口径**：`evidence/p5d2_boot_lifecycle.{json,md}`／`evidence/p5d3_res_pin.{json,md}` 与其两份 checksums **一字未动**——本批读数只在新件里，引"5 带"的地方仍指老件；两者并存不是矛盾，但**不得**把老件的 5 带 tally 当 6 带引。
5. **X 腿对新带没有独立的 p5b168 对照**：跨仪器对照件只有 pause/over/bossinj 三带做过 p5b168 同帧快照，play_l8 只有 p5d2⇄p5d3 互读。
6. **一条带的结论不外推**：`play_l8` 是第 4 条 boots>1 的带；跨 reset 形态（长带＋多次 RES＋boss 注入叠加）仍无样本。

## 11. 重放

```bash
cd implementations/js/games/doubledragon_js/workshop
OUT=/tmp/p5e1_out JOBS=20 bash tools/ci_js_battery.sh p5d2   # 门 8：跑批＋汇总＋突变电池
OUT=/tmp/p5e1_out JOBS=20 bash tools/ci_js_battery.sh p5d3   # 门 9：同上（X 腿要 p5d2 control 件）
# 或者一发两本：OUT=... JOBS=16 bash tools/ci_js_battery.sh full   # 26 门（git 检出）／25 门（非 git）
node tools/p5e1_gen_evidence.js                              # 重生成两件（写 mktemp，不写仓）
LC_ALL=C sha256sum --strict --quiet -c evidence/p5e1_play_l8.sha256   # 裸格式 strict：rc=0／stderr 零行
```

> 注：清单里的路径是 **workshop 根相对**（同 `evidence/p5d8_current.sha256` 的口径），故 `sha256sum -c` 必须在 workshop 根跑；`ci_js_battery.sh` 的 p5d2/p5d3 档要求跑批目录为 `/tmp/p5d2`／`/tmp/p5d3`（两件 `*_mutate.py` 的 SRC1/SRC2 写死），且跑批期间**不要动工作区**（门 10 `repo_clean`）。

