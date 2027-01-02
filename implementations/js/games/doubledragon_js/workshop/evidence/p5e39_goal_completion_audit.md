# P5e39＝goal 完成审计（§0 四条逐条对表＋九闸门终态）＝**复刻面成立**，★★但**交付面抓到一处实质缺陷**＝真页面在跑的 `dd2-bundle.js` 是提交 **`589654f8`（2026-12-07T21:32:51Z「双截龙 b164 HOLD 复评批」）** 的构建产物（`git archive 589654f8`＋旧布局重跑 `build_bundle.js` ⇒ **与已入库 bundle 逐字节相同**），此后 `589654f8..HEAD` 的 **1487 枚提交里有 97 枚改了 `*/idiom/*.js`** 而 bundle 只被"改名"动过一次 ⇒ 页面自报"地道层例程数＝**918**"而仓内元数据是 **919**，缺的那枚**可点到名**＝`entities.far_trampoline_deda_da47 @ $1da47`（bundle 全文 `0x1da47` 命中 **0 次**）；★同时**撤回上一批自己的一条判定**＝`hotreg` 的 `union_instr 22781242633`（P5e36）**并非不可复现**——真因＝`tools/hotreg.js:11` 在**不带 `--top`** 时把 argv 的**第一枚 bin 整枚丢掉**（`topI=indexOf("--top")=-1 ⇒ 过滤条件 i!==topI+1=0`），补 `--top 20` 复跑 29 枚 ⇒ **逐位等于 P5e36 的读数**

> 口径声明①：以下**全部是本地读数，不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次，也仍没有 `--idiom` 锁步腿＝开项⑩，更没有 bundle 新鲜度腿＝开项⑪）。
> 口径声明②：**生产件字节一字未动**——`idiom/**`／`boards/**`／`game/**`／`gen/**`／`dd2-bundle.js`／`tapes/**`／CI 脚本全部零改动（本批仓内改动＝①本读数件②它的 `.sha256` 侧车③根 `HANDOFF.md` 第二百七十六段纯追加＋固定点带出的台账派生件）。★特别注意＝本批**发现了 bundle 陈旧但没有再生它**，因为换交付件需要用户批准＝新开项⑪。
> 口径声明③：缘起＝goal 系统把目标指回本义（objective＝`dd2 复刻 双截龙`）⇒ 本批按 §0 完成定义**逐条对表**，不引用任何历史散文读数；所有读数都在 tip＝`d721951e`（＝P5e38 推送后的远端 tip）现跑，起跑前 `git status --porcelain`＝**0 行**。

## 1. §0 完成定义四条逐条对表（要求 → 权威证据 → 现跑命令 → 读数 → 判定）

| # | §0 要求（原文口径） | 权威证据件 | 现跑命令（workshop 根） | 本批现跑读数 | 判定 |
|---|---|---|---|---|---|
| **G1** | 运行时**零 ROM 代码**（抹零实验：对照机 PRG 抹 0xFF 仍逐帧同值） | 差分仪日志首行自报＋`buf checks` 恰等帧数 | `node tools/machine_xcheck.js 3600 --compiled --idiom --buf-every 1 --tape tapes/tape_script.json`（＋`tape_pause`／`tape_modes`） | 三条各 `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=3600) rc=0`；三条首行同＝`compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892 idiom: 919 例程` | **绿**（抹掉 59,892 B PRG 代码后仍逐像素同值） |
| **G2①** | 地道层**覆盖 ≥99%**（hotmap/hotreg 并集口径） | `tools/hotreg.js`＋仓内 29 枚 `tapes/sweep/hm_*.bin` | `node tools/hotreg.js tapes/sweep/hm_*.bin --top 20` | `union_instr 22781242633 idiom_coverage 100.00% uncovered_instr 0 runs 0 runs>=1000 0` ⇒ **0 条未证热指令**（≥99% 是下界）；★不带 `--top` 的读数会少算第一枚，见 §3 | **绿**（现值优于钉的门槛） |
| **G2②** | **DEBT 台账清零**（起点 10026 → 0） | `tools/equivalence-debt.txt:2722` 与 `:2785` 两行收口行 | `node tools/final_debt.js --hist-dir tapes/sweep` | `HOLD-WAIVER rows=16 waived=16 REHEAT-REVIVE=0`／`hist bins=29 blocks=12387 uncovered=212 COLD-UNCOVERED(终局判据)=0`；台账收口行现读＝`DEBT REMAINING 0 — TERMINAL CLOSED per ADR-004-A(用户12-08拍板方案A)` | **绿**，★但口径**限定在 ADR-004-A 方案 A**（用户 2026-12-08 拍板）＝16 条 HOLD 是**逐块留账可复活的豁免**（`waived=16`），不是"逐块证毕" |
| **G2③** | **冷块静态证据通道**建成（可达闭包×五带非执行 ⇒ STATIC-DATA 候选入账） | `tools/final_debt.js` 的 `COLD-UNCOVERED` 终局判据＋`equivalence-debt.txt` 内 STATIC-DATA 行 | 同 G2②（`final_debt.js --hist-dir tapes/sweep`） | `blocks=12387 uncovered=212 COLD-UNCOVERED=0`；`python3 tools/ledger_hist_scan.py tapes/sweep` ⇒ `bins=29 rows=1098 hot_rows=0`（1098 行 STATIC-DATA 窗内**无**指令首址热点） | **绿**；★方向性＝hist 只有仓内 29 枚（历史 95-bin 的**子集**）⇒ 覆盖线方向更强、复热扫描方向更弱（漏报可能），照 P5e36 §2 行 2 的口径不替代 95-bin 那次读数 |

## 2. 九道闸门现跑矩阵（tip `d721951e`，日志 `/tmp/p5e39/*.log`）

| # | 闸门 | 读数 | 判定 |
|---|---|---|---|
| 1 | `final_debt.js --hist-dir tapes/sweep` | `HOLD-WAIVER rows=16 waived=16 REHEAT-REVIVE=0`／`hist bins=29 blocks=12387 uncovered=212 COLD-UNCOVERED=0` | 绿 |
| 2 | `ledger_hist_scan.py tapes/sweep` | `bins=29`／`rows=1098 hot_rows=0` | 绿 |
| 3 | `span_audit.js` | `例程=932 跨域互撞=0 同域重叠(门/体先例)=6 入口共点(共享尾)=1 dup-entry(先例)=1`；dup-entry＝`$148dd math.mul8_shift_add vs entities.norm_pair_shift8` | 绿（硬闸＝跨域互撞 0） |
| 4 | `cyc_sentinel.js` | `cyc @2500f = 74451263 SENTINEL OK` | 绿（逐位等） |
| 5 | 零 .nes 再生 ROM `rom_image.js readRom([])` | `bytes 262160 md5 b83eaf48d6047101ad604c830ba44e3a` | 绿（与钉值逐字符同） |
| 6 | `hotreg.js`（29 枚 sweep bin） | 见 §3：`idiom_coverage 100.00% uncovered_instr 0 runs 0 runs>=1000 0` | 绿（读数口径本批勘正） |
| 7 | 三条逐像素锁步腿 `script`/`pause`/`modes`（各 3600f，`--compiled --idiom --buf-every 1`） | 三条 `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=3600) rc=0` | 绿 3/3 |
| 8 | 长跑 state 锁步 `tape_L00`（60000f，含 `resets [26278]`） | `frame 26278: RESET both sides (cold boot)` → `MACHINE XCHECK PASS (level: state, buf checks=0) rc=0`；首行自报 `idiom: 919 例程` | 绿 |
| 9 | `routine_equiv.js 4` | `IDIOM GATE PASS: 3643 例程×状态 黑盒全一致` | 绿 |
| 附 | **`--translated --buf-every 1`**（`tape_script` 3600f）＝第二条运行形态 | `translated instrs executed: 36757436 / 36789070 (99.9%)` → `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=3600) rc=0` | 绿；★**勘正开项③的范围**＝`--translated` **不需要** `translated/js/banks.gen.js`（那个文件只被 `--rendered` 用＝`machine_xcheck.js:58`）⇒ ③只影响"渲染面"，不影响运行面 |

⇒ **G1 与 G2①②③ 都有本批现跑证据**，故"**复刻面**（跑起来的这份东西是不是双截龙 II、地道层是不是真在跑、台账是不是闭合）"**成立**。★但"交付面"（浏览器实际加载的那份字节是不是被验证的这份）见 §4——**这是本批的真知识**。

## 3. ★hotreg 读数勘正＝撤回上一批"该读数不可复现"的判定（真因＝仪器吞第一枚参数）

上一批（段 275 前置工作）记录：`tools/hotreg.js tapes/sweep/hm_*.bin` 现跑 `union_instr 22557618824`，而 P5e36 台账件写的是 `22781242633`，逐枚 drop 扫描对不上 ⇒ 判为"该读数不可复现"。★**该判定作废**。

3.1 **机理**＝`tools/hotreg.js:11`：

```js
const topI=args.indexOf("--top"); const TOP=topI>=0?parseInt(args[args.indexOf("--top")+1],10):20;
const files=args.filter((a,i)=>!a.startsWith("--")&&i!==topI+1);   // ★不带 --top 时 topI=-1 ⇒ topI+1=0 ⇒ argv[0] 被当成 --top 的值丢掉
```

3.2 **可加性**＝`hotreg` 先逐元素相加再求和（不做重叠扣除）⇒ `union_instr(集合) = Σ 每枚 bin 的 instr 总量`（`Float64Array` 上整数计数精确，2.3e10 ≪ 2^53）。⇒ 逐枚算出每枚 bin 的总量（`/tmp/p5e39/hot_additive.log`，44 行表）就能**用算术解释任何并集读数**。

3.3 **五腿判决表**（全部现跑，日志 `/tmp/p5e39/hotreg_top_bug.log`）：

| 腿 | 输入 | `union_instr` | 解释 |
|---|---|---|---|
| A | 29 枚 `hm_*`，**不带** `--top`（＝上一批跑法） | `22557618824` | ＝全量 22781242633 − **首枚** `hm_b147_attract.bin` 的 `223623809` ✓ |
| B | 29 枚 `hm_*`，**带 `--top 20`** | **`22781242633`** | ★**逐位等于 P5e36 的读数** ⇒ P5e36 可复现，只是命令栏省略了 `--top` |
| C | 30 枚（＋`tapes/hotmap_bot_l5g.bin`），带 `--top 20` | `23388690004` | 上一批记的"30 枚＝`23165066195`"＝同一枚 attract 被吞（23388690004−223623809）✓ |
| D | 换首枚：把 `hm_b147_menu2p.bin` 提到 argv 最前 | `22646963918` | 跑前预测＝全量 − `menu2p` 的 `134278715` ⇒ **跑前预测逐位兑现**（证明与文件名无关、只与位置有关） |
| E | 41 枚 `tapes/sweep/*.bin`（`hm_*`＋`dm_b170_*`），带 `--top` | `23169995177`，`coverage 99.04% uncovered_instr 222200298 runs 1337 runs>=1000 535` | ★**口径误用**，不是覆盖率回退——见 3.4 |

3.4 **E 腿的勘正**＝`tapes/sweep/dm_b170_*.bin` 不是执行直方图而是 **ROM 数据读周期**直方图（`evidence/b170_datamap_reads.md`：总线口径 `bus.read && constVal===undefined && addr>=$8000`，13×1 MB）⇒ 把它喂给"指令执行覆盖率"仪器没有意义。★交叉验证＝我逐枚求和得 `DM(13)=388,752,544`，与该件首行"合计 **388,752,544** 次 ROM 数据读周期"**逐位相同** ⇒ 求和脚本与归档件互证。另 `tools/ledger_hist_scan.py:15` 本来就只 glob `hm_*.bin`（同一口径判断）。

3.5 **对判定的影响**＝**无**：A/B/C/D 四腿的判定项全部同色＝`idiom_coverage 100.00% / uncovered_instr 0 / runs 0`（少一枚 bin 也不可能把"已覆盖"变成"未覆盖"，方向上只会漏算热度）。★但**风险要登记**＝哪天未证热段恰好只在 argv[0] 那枚里，`runs 0` 的**绿**就建立在 28/29 枚上。⇒ 新开项⑫（改 `hotreg.js:11` 或把闸门命令统一带 `--top`）。本批**未动该工具**（不在白名单）。

## 4. ★★交付 bundle 陈旧全案（本批真知识）

4.1 **committed ≠ 现源再生**（`/tmp/p5e39/delivery.log`，`git clone --local`＋`--detach HEAD` 里跑**仓内自带**的 `tools/build_bundle.js`）：

| 项 | committed（已入库） | 从 tip 现再生 |
|---|---|---|
| 路径 | `implementations/js/games/doubledragon_js/dd2-bundle.js` | 同 |
| 字节数 | **27,604,332 B**（脚本打印的 `bundle: 27,384,404 bytes` 是**字符数**，中文注释多字节 ⇒ 两者不等是正常的） | 27,762,431 B（打印 27,484,511 字符） |
| sha256 | `075e5257bf1c9ced22972fe62b3962b023830ec5a906dc5174bc547ea3698f1c` | `767bf9d7e03f671aa5a3bcff053082f64dde55a50f1837970b12eb258c06ab82` |
| 克隆内 `git status` | — | **恰好 1 行 ` M …/dd2-bundle.js`** ⇒ 交付件不是当前源码的构建产物 |
| `far_trampoline_deda_da47` 出现次数 | **0**（`0x1da47` 亦 **0**） | 6 |

4.2 **决定性归位＝`589654f8`**（`/tmp/p5e39/archive_repro.log`）＝`git archive 589654f8 \| tar -x` 到仓外，在**旧布局** `doubledragon_js/workshop` 里跑该提交自带的 `build_bundle.js` ⇒ 产物 `sha256 075e5257…`／`27,604,332 B`＝**与已入库 bundle 逐字节相同**（`build_rc=0`）。配套读数：

- `589654f8 2026-12-07T21:32:51+00:00 双截龙 b164 HOLD 复评批 4窗+1 span延长/5块`
- `589654f8..HEAD` 提交数＝**1487**；其中**改了 `*/idiom/*.js` 的＝97 枚**
- bundle blob＝`57852d8ff458a3382707ead741ae3a87fed8b5b0`；`git log --find-object=<blob>` ⇒ 只有两枚＝`589654f8`（写内容）与 `dc9ab267`（2026-12-09「P2 JS 实现搬迁批（ADR-005 阶段2，纯路径批零逻辑改动）」＝**改名/搬家**，路径 `doubledragon_js/dd2-bundle.js` → `implementations/js/games/doubledragon_js/dd2-bundle.js`）
- 旁证＝`prov2.log` 的 `bundle_build_window: not_before(max intro)=2026-12-07T21:32:51+00:00`（19 枚 DIFF 模块里"最晚引入的内容"恰停在 `589654f8` 那一分钟）

4.3 **逐模块对拍**（`/tmp/p5e39/prov2.log`：按 `build_bundle.js` 自己的文件清单从 bundle 里切出 31 个模块体，`.json` 先 `JSON.parse` 解包、末模块去掉 footer，再与现源逐字符比）＝**SAME=12 / DIFF=19**：

- SAME 的恰好是**非地道层**那批＝`mos6502/video/mmc3/apu/memory/machine`＋`dd2.prg.gen/dd2.codeconst.gen/dd2.romdata.gen/dd2.code.ranges.json`＋`dd2.idiom.index.js`＋`shell.js`（★`index.js`/`shell.js` 同＝陈旧只发生在**域模块**层）
- DIFF 的恰好是 **19 枚 idiom 域模块**，且每枚都自报 `bundle_content_window[旧引入 .. 新引入]` 与 `current_content_introduced=`（现源内容全部在 2026-12-08 之后引入）
- **去注释压空白后的语义对拍**（`/tmp/p5e39/cmp_mods.log`）＝**19/19 全 `SEMANTIC`，`doc-only=0`** ⇒ 差异不是"只改了注释"，是真语义差。字节增量 top＝`entities +39,153`／`statesvc +8,743`／`scriptcmd +4,356`／`ppu +3,937`／`camera +3,146`／`scenemode +2,366`／`hudstream +1,782`／`banking +1,791`／`recordbuf +1,465`／`interrupts +1,275`（余 9 枚 <1,200）

4.4 **例程数 918 vs 919（可点到名）**（三个独立口径同结论）：

| 口径 | 交付 bundle 侧 | 现源侧 |
|---|---|---|
| `makeShell(` 文本计数（`rt_counts.js`） | 918 | 919 |
| `0x…: makeShell(…, NAME.spans` 登记点集合（`rt_diff.js`） | 906 | 907 ⇒ 对称差**恰好 1 条**＝`$1da47 far_trampoline_deda_da47`（`entities.js bundle=413 src=414`） |
| 运行时元数据 `require("idiom/index.js")` | —（页面自报 **918**） | **19 域／919 例程／932 span** |
| 全文 grep | `far_trampoline_deda_da47` **0** 次、`0x1da47` **0** 次 | `idiom/entities.js` 内 5 次（doc/定义/注册/`makeShell` 行） |

⇒ ★**"地道层 919 枚"这个交付面断言在真页面上不成立**（页面实际 918，少的是 `entities` 域 `$1da47` 那枚远跳板）。

4.5 **真页面冒烟腿＝★本批第二枚"真哑门"**（`_tests/_bundle_smoke.js`，`/tmp/p5e39/committed_smoke.log`＋`/tmp/p5e39/teeth_demo.log`）。同一份 committed 字节、同一个脚本、起站两次（端口 8081）：

| 传入期望 | 脚本自报 | 最终判定 | `rc` |
|---|---|---|---|
| `0`（＝不比对） | `✓ 地道层例程数=918` | `BUNDLE SMOKE PASS` | **0** |
| **`919`**（＝仓内元数据期望值） | **`✗ 地道层例程数=918（期望 919）`** | **仍 `BUNDLE SMOKE PASS`** | **仍 0** |

⇒ 机理＝`_tests/_bundle_smoke.js:9` `const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);` **只打印不记账**，而末行 `:49` 自己**另算一遍**判据：`const pass=(info.routines>0)&&(f1-f0>60)&&!errs.length&&!wild&&!/引擎停止/.test(deadTxt);` ⇒ **用的条件是 `routines>0`，`wantN` 从未进入退出码** ⇒ ✗ 是装饰品（`_tests/_smoke.js:4/55` 同一家族：末行 `errs.length?"DDJS FAIL":"…PASS"` 同样不看任何 `✗`）。⇒ 结论比"没接线"更糟一层：**就算把这条腿接进 CI 并钉 `919`，今天照样绿**。同腿喂再生 bundle（端口 8080）＝`✓ 地道层例程数=919（期望 919）` PASS。⇒ 新开项⑬＝把 `:49` 改成 `wantN<=0||info.routines===wantN` 并进 CI（与⑪同批）；★本批**未改该脚本**（不在白名单，且它不受任何 pins/电池引用＝改了也不影响现有读数）。

4.6 **交付面零覆盖**（为什么没人发现）＝`grep -c bundle tools/ci_js_battery.sh`＝**0**；`grep -c -- "--idiom" tools/ci_js_battery.sh`＝**0**（＝开项⑩）；`grep -c dd2-bundle tools/proposals/pins.sha256`＝**0**（pins 42 行里没有交付 bundle）；`_bundle_smoke.js` **存在但没接进任何 `.sh`/`.yml`**（全仓 `grep -rl bundle_smoke` ⇒ 只命中 `HANDOFF.md`＋两枚 evidence 件＋`_tests/_smoke.js`/`_tests/_bundle_smoke.js` 自身）；★且 `grep -n "_tests\|bundle_smoke" tools/proposals/pins.sha256`＝**空**、`grep -n _tests tools/ci_js_battery.sh`＝**空** ⇒ 整个 `_tests/` 目录既不受钉也不在名册里。

4.7 **影响面（缓和证据，PASS/FAIL 照登）**＝把 `589654f8` 的 19 枚域模块**塞回现源克隆**（`/tmp/p5e39/wt_shiplayer/repo`，`git status` 恰 **19 行 ` M`**，装载后运行时自报 `918 例程/931 span`）在 tip 仪器下现跑；另把**整棵树**退回 `589654f8` 跑同一批腿（`/tmp/p5e39/wt_b164`，旧布局自带旧仪器）。★**装载生效的证人**＝七条日志首行**全部**自报 `compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892 idiom: **918** 例程`（对照现源同仪器首行的 `919`）⇒ 跑的确实是被换回的那一层，不是现源：


| 腿 | 输入 | 读数 |
|---|---|---|
| `SL_script_px` | 现源＋陈旧 19 域模块，`tape_script` 3600f `--buf-every 1` | `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=3600) rc=0` |
| `SL_fuzz_px` | 同上，`tape_fuzz` 3600f | 同色 `buf checks=3600 rc=0` |
| `SL_L00_st` | 同上，`tape_L00` 60000f（含 `reset@26278`） | `MACHINE XCHECK PASS (level: state, buf checks=0) rc=0`；`frame 26278: RESET both sides (cold boot)` 在位；末帧 `frame 59999: ok`，`编译 JS 执行的指令≈337,265,032`／`编译块 31,126,574` |
| `SL_play_l8_st` | 同上，`tape_play_l8` 100000f（3 reset＋7 注 pokes） | `MACHINE XCHECK PASS (level: state, buf checks=0) rc=0`（全名册最长的一枚＝100,000 帧，`编译 JS 执行的指令≈577,281,338`；首行同自报 `918 例程`） |
| `OLD_script_px` | **整树** `589654f8`（旧布局旧仪器） | `MACHINE XCHECK PASS (level: state)` rc=0；★旧 `machine_xcheck.js` **不认 `--buf-every`** ⇒ 打印是 `level: state`，别误报成逐像素 |
| `OLD_fuzz_px` | 同上 | 同色 rc=0 |
| `OLD_L00_st` | 同上，`tape_L00` 60000f | `MACHINE XCHECK PASS (level: state)` **rc=0** |

⇒ **迄今没有发现"玩家会玩到错游戏"的正证据**（陈旧层在这几条带上与 golden 逐帧/逐像素同值）；但**"页面所跑字节 ≠ 已验证字节"是事实**，且缺的那枚例程真在盘上不存在（§4.4），所以"陈旧层永远等价"不能外推。

4.8 **再生配方**（若开项⑪获批，照此跑）＝`git clone --local <repo> <tmp> && git checkout --detach HEAD` ⇒ `cd <tmp>/implementations/js/games/doubledragon_js/workshop && node tools/build_bundle.js` ⇒ 期望克隆 `git status` 变**恰好 1 行 ` M …/dd2-bundle.js`**，新 sha256＝`767bf9d7e03f671aa5a3bcff053082f64dde55a50f1837970b12eb258c06ab82`（27,762,431 B／打印 27,484,511 字符）；★坑＝脚本打印的 `bundle: N bytes` 是**字符数**，与 `stat -c%s` 不等是正常的（差值＝中文注释的多字节开销，本批两例分别差 219,928 与 219,928）。

4.9 **交付面其它读数**（同一次现读，供后续比对）＝`index.html` **24,050 B**；`gen/` 四件与 `workshop/game/gen/` **同 sha16**（`541c864b56c9d542`／`022fa7dd07ed1005`／`b416288ae358c0ec`／`c5b7623dea8a5e3b`）⇒ 陈旧**只在 idiom 域模块层**，数据/生成层是新鲜的；bundle 内 `bundle_modules=31`、`global.DD2` footer 在字符偏移 `27383586`（footer 后 818 字符）。

## 5. 边界（本批**没有**做的事）

1. **没有再生 bundle、没有换交付件**＝属换生产件，待开项⑪。
2. **没有把 bundle 冒烟／新鲜度检查接进 CI**（动 `.github/**` 或 `tools/ci_js_battery.sh`＝动冻结件口径）＝开项⑥⑩⑪。
3. **没有跑 `--rendered` 面**（那条才真需要 `translated/js/banks.gen.js`＝开项③）；本批只证 `--translated` 面可跑（§2 附行）。
4. **没有改 `tools/hotreg.js`、没有改 `_tests/_bundle_smoke.js`**（都不在白名单）＝开项⑫⑬。
5. **没有在 issue #2 发言**（开项⑤未批，只读）。
6. E 腿（`dm_*` 喂 hotreg）是**我主动跑的口径实验**，其"99.04%"不作为覆盖率读数引用。

## 6. 收尾账

- 本批仓内改动＝①`workshop/evidence/p5e39_goal_completion_audit.md`＋`.sha256` 侧车②根 `HANDOFF.md` 第二百七十六段（纯追加）③固定点带出的台账派生件（`evidence/p5d8_ledger_census.jsonl`／`p5d8_ledger_entries.jsonl`／`p5d8_current.sha256`／`p5d8_tally.json`／`p5d8_ledger_audit_checksums.txt`／`tools/p5d8_verify.sh` 的 `EXP_*`）。★纪律照登＝**先写 `.sha256` 侧车再跑固定点**（否则 `changed=0 of 4` 白跑一遍）。
- 固定点＝`EXP 175/1890/1441/1350 → 176/1891/1442/1351（`changed=4 of 4`＋`CONVERGED_BOTH at iter=1`；第二遍＝`EXP_*` 一字未动＋`CONVERGED_BOTH at iter=1`）`；`OUT=… bash tools/p5d8_verify.sh` ⇒ `ok gates=9 rc=0`；`sha256sum -c --strict --quiet tools/proposals/pins.sha256`（workshop 根）**rc=0／42 行**；四枚冻结件现算同值＝电池 `f2989a0394feb82f`／负对照仪 `82a4c659c2ddcbd4`／差分仪 `eacae86f0c727079`／`workshop/README.md` **398 行**；`git diff --cached --name-only` 白名单外 **0**。
- 原始件全在仓外＝`/tmp/p5e39/`（`fast_gates.log`／`G7_*`／`G8_L00_st.log`／`G9_script_tr.log`／`delivery.log`＋`delivery.sh`／`archive_repro.log`＋`.sh`／`prov2.log`／`cmp_mods.log`／`rt_diff.log`／`committed_smoke.log`／`hot_additive.log`／`hotreg_top_bug.log`／`shiplayer*/`／`oldtree*/`／`repro/`／`wt_b164/`／`wt_shiplayer/`／`ws/`／`ws_committed/`）。

## 7. issues／Actions 现读（常令：每批查一次）

`curl -s --http1.1 "https://api.github.com/search/issues?q=repo:zongwave/retro-rewind+is:issue+2"`（★匿名 core 桶 `403`，`gh`/token 不可用）⇒ issue **#2 `state=open`／`comments=5`／`updated_at=2027-01-02T01:32:48Z`**＝**零新增审核意见**；`#1 open／comments=7`。⇒ 本线**仍未在 issue 上发言**（开项⑤未批 ⇒ 只读不发）。

## 8. 待裁开项账（十三条，未批不动）

①八枚腿选甲／乙；②新增带子或 poke `$EBE6`（动因已多次取消）；③恢复 `translated/js/banks.gen.js`（★本批勘正范围＝**只影响 `--rendered`**，`--translated` 实测可跑＝§2 附行）；④`mos6502.js:142` 的 `this.sp=0;` 删不删；⑤可否代发 issue；⑥动冻结电池接新闸门；⑦88 份不受钉正文；⑧`multispan-busy.expect`→`EQUIVALENT`；⑨差分仪 `frames=0` 末闸；⑩CI 名册加 `--idiom` 锁步腿（现读仍 0）；**⑪（本批新开）再生交付 `dd2-bundle.js` 并把 bundle 冒烟＋新鲜度（sha 对拍/`build_bundle` 后 `git status` 必须干净）接进 CI**；**⑫（本批新开）修 `tools/hotreg.js:11` 的"缺 `--top` 即吞 argv[0]"，或把 G2① 闸门命令统一成带 `--top`**；**⑬（本批新开）修 `_tests/_bundle_smoke.js:49` 让期望例程数真正进入退出码（现为 `info.routines>0`，`wantN` 不参与判定＝实测传 `919` 打陈旧 bundle 仍 `PASS rc=0`），并与⑪同批接进 CI**。

## 9. 结论（两问留给用户）

- **复刻面**＝§0 四条逐条有据＋九闸门全绿 ⇒ **成立**。
- **交付面**＝真页面在跑 `589654f8` 的构建产物，例程 918≠919，CI 对 bundle 零覆盖 ⇒ **不成立为"已验证的交付件"**。⇒ 故**不判 goal 完成**，请用户裁两问：
  - **(A)** 是否授权**再生** 27 MB `dd2-bundle.js`（开项⑪；属换交付件，再生后新 sha256 已知＝`767bf9d7…`，并需一并决定 bundle 冒烟是否进 CI）；
  - **(B)** 若暂不再生，是否接受 §4.7 那批 `SL_*`／`OLD_*` 腿（陈旧层在 3600f 逐像素×2＋60000f state＋100000f state 上与 golden 同值）作为**过渡依据**，并把"页面字节≠已验证字节"记为已知限制。
