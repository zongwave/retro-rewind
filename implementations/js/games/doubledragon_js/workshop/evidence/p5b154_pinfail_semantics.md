# P5b154：pinfail 桶语义勘正＋两桶身份（零规则批次，不命名 R-MOVE-2/3，`Game::tick()` 未动）

工具 `tools/p154_pinfail_survey.js` → `evidence/p5b154_pinfail_survey.json`；探针件 `evidence/p5b154_probe_play1_4200.jsonl`（本地实测，非九带金样）。
本批是对我自己 P5b152 措辞的勘正，并登记一条正面读数。

## 1 pinfail 数的是什么（到达通道，不是写桶）
钩码在 `tools/p147_w4a5_sites.js` 的 `cpu.onEnd`：名册站到达 log（＝站点起始 log+3）被命中，但 `cpu.physOf(pc)` 不等于该站名册 bank 的物理址 ⇒ 进 pinfail 分支。

| 项 | 尺度 |
|---|---|
| 键 `pinfail:<log>` | 16 位 pc＝名册站到达 log（不是物理址） |
| 值 `bankHist` 键 | `cpu.physOf(pc)` 的 24 位物理址；`toString(16)` 丢前导零 ⇒ `8ca6` 打印形与 log 长得一样 |
| 计数分支 | 先 `return` ⇒ 不进 `siteArrivals`，不进 `w4a5Total` |

算术核对 A4：九带逐带 `Σcensus(纯 hex ph).n === w4a5Total`（play1 59124＝59124，含 pinfail 806 未计入）⇒ pinfail 不在总量里。
副作用登记：该分支提前 return ⇒ `LAST4A5`/`PREV` 不在该时刻刷新 ⇒ `w_` 行的 `pre`/`preVia` 是「上一次真到达」的快照；$04A5 写全量仍以 census（`bus.write`）为准。
**勘正**：P5b152 文档口径行写的「pinfail＝站点 PC 未定住的写桶」作废；188 段与 1332108 commit message 里的「census 与 pinfail 双通道」一并作废（理由见 §3）。

## 2 两桶身份
向前探 2/3 字节找「结束于观测址」的解码，再用 `translated/blocks.json` 块起点线性对齐定唯一（A3）。

| 观测物理址 | bank | n（九带） | 带 | 定住的退休指令 | 对齐 | 声明区间 |
|---|---|---|---|---|---|---|
| ph$08ca6 | 2 | 6817 | play1 806／l12 2834／advL4 238／boss 981／fuzzL 312／menu 294／pause 69／over 1283（script 0） | `beq ph$8cae` @ ph$08ca4（`f0 08`） | ph$8b77 起 151 步；本身是 translator 块起点 | 内：ph$8c86..ph$8cd8 |
| ph$091d5 | 2 | 30 | 仅 advL4 | `sta $0325,X` @ ph$091d2（`9d 25 03`） | ph$9099 起 157 步；不是块起点 | 外 |

- 消歧是必要的：ph$091d5 上 L=3（`sta $0325,X`）与 L=2（`and $b503,x`）都能落在其上，只有块对齐定得出唯一。
- A7 逐条检查：两条定住的指令都不写 $04A5 ⇒ pinfail n 不是 $04A5 的写笔数。
- 每桶 `first` 只留前 5 笔（`CAP_FIRST=5`）⇒ 帧号是样本不是全量序列，不能据此算间隔。

## 3 结构面：这条钩通道接不到别名写
- 九个名册站到达 log：`8ca6 91c1 91d5 92c5 edf2 f0da f0fa f34c f437`
- 八个别名站「执行后 log」（起始+指令长）：`be21 be24 be29 bea5 beb2 c4b3 5390 f9e0`
- 交集 = ∅（A1；A1b 再核一次改对尺度后的命中数＝0）⇒ pinfail 读数在结构上不可能来自别名站。
- 尺度核对：旧字段 `pinfailHit` 拿别名站起始 log 比 `bankHist` 物理址键（字段与尺度都错）＝0；改对后 `hookFalseArrivalLogHit` ＝别名站 onEnd log ∈ pinfail 键 log 集＝0。两个计数都零 ⇒ P5b152 的九带零命中结论不变，买到的是比较落在同一维度。
- 后果：别名站的「九带零命中」只由 census（`bus.write` 全量）单通道承重，C 链没有第二条腿。p152 工具/件已按此改名并注明。

## 4 正面读数：bank2 代码在退休
名册九站按到达 log 分三态（`rosterSites` 表）：真到达 5 站；零真到达 4 站（ph$18ca3／ph$191be／ph$191d2／ph$1f349），其中只有 ph$18ca3、ph$191d2 两站在 pinfail 里有读数。

⇒ 在 advL4 等 8 带里，log `$8ca6` 上被观测到的退休全部来自 bank2 的 `beq`（6817 次），log `$91d5` 上全部来自 bank2 的 `sta $0325,X`（30 次）。这是 bank2 的 `$8000` 窗在这些时刻被映射且其中指令被执行的直证，对 P5b152 登记的 bank2 五站是一条间接腿（执行的不是候选写指令本身）。

## 5 冻结金样 census 里混着的 pinfail 行
九个金样 `run` 件的 `tail.census` 含 `ph="pinfail:<log>"` 行（advL4 两行，共 9 行），`bank`/`log` 字段被填成 `0`/`"0"`、无 `back` 字段＝旧版工具出口。

- A8：每行 `n` 与同带 `tail.pinfail` 同名计数相等 ⇒ 是同一计数器的重复出口，不是第二本账。
- 现版工具不再产生该行：4200 帧探针件 census 只剩 `1fd7d 1f437 1edf2` 三条纯 hex 行、pinfail 计数 28（sha 见 JSON `probe`）。
- `p147_summarize` 的 C0/C5 用 `/^[0-9a-f]+$/` 把它挡在判据外 ⇒ 判据无恙；但 C0 的成功文案打印未过滤的 `census.length`（play1 打印 6，实际 writer 5）。
- 金样不重生（P5b153 同规矩）。改 `p147_summarize` 文案会动 `p5b147_checksums.txt` 的钉值，他家 specs 正按该 sha 引用 ⇒ 另批同步后再改，本批不动。

## 一条通过不买到什么
- 不说 pinfail n 是 $04A5 的写笔数（A7 只证定住的指令不写 $04A5）。
- 不说 bank2 常驻 `$8000` 窗：只证这些时刻被映射且有指令退休。
- 不说别名候选五站的指令有执行证据：被定住的是 `beq` 与 `sta $0325,X`，都不是候选写。
- 不说 ph$091d5 那条在翻译器声明的代码里：区间外，只有线性对齐这一条。
- 不说首 5 笔帧号的间隔是节拍：样本，非全量。
- 不说 `$8ca6`/`$91d5` 这两个 log 是死地址：bank6 侧零到达 ≠ 该 log 不执行。

## 回归
- 九带 `p147_summarize`：逐带全绿；`sha256sum -c evidence/p5b147_checksums.txt` 全过（p147 工具与九带金样本批一字未动）。
- `p152` 重生：件面 diff 只有 `pinfailLogsAcrossBands`→`pinfailArrivalLogsAcrossBands`（值加 `$` 前缀）与八站 `perBand.*.pinfailHit`→`hookFalseArrivalLogHit` 两处；八站归属表逐格不变；`sha256sum -c evidence/p5b152_checksums.txt` 全过。
- `p148_parse_audit`：总 2582 → 2594，+12 全出自新工具 `p154_pinfail_survey.js`（`B_defaultOnParse` 1555→1558／`C_lookupDeref` 812→818／`E_filterThenCount` 119→122）；`p152_alias_attr.js` 改名前后同为 3 格。基线对照＝同尺跑一遍「去掉 p154＋还原 p152」的工具目录（329 件／2582）。P5b151 记的 2579 是 P5b152/153 之前的形状，此后以本批 2594 为准。
- `p148_battery`：`MISSED=0`、`FRAGILE=0`、`BAD=0`（`NO-CONSUMER=5`／`REINSTATED=5`／`SKIP=1` 是本批读数，未与上一批比）。
- `p154` 工具判据 A1/A1b/A2/A3/A4/A6/A8/A9 现跑通过，A5 随探针件生效，A7 在身份循环内逐条 throw。
