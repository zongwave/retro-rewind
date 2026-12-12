# P5b48 · `$000E` 写手账：变址别名站的宿主归属与「一格多主」

## 0. 本批要回答的问题

P5b47 链5 把六地址钩外写逐笔反解到指令起始 PC 后留下一条开放项：`$000E` 上的
`sta $8,X`／`sta $4,X` 是数据相关变址目标，静态写形态名册（census）按字面形态枚举，
原则上覆盖不到它们；当时只登记了「存在这类别名站」，没有归属。本批回答三问：

1. 这些变址写站的宿主例程是谁，`X` 从哪里来；
2. 「`$0008+$X` 是滑动窗口、`X` 把写踩到 `$000E`」这句猜测是否成立；
3. `$000E` 到底有几个主人，各自写多少。

量具：`tools/w0e_ledger_forensics.js`（新建，不动已发表工具）。冻结快照
`evidence/p5b48_w0e_snapshot.json`（五档发现相），钉值 `evidence/p5b48_pins.json`，
判据 C1–C8，电池 `evidence/p5b48_battery.py`，交付 `evidence/p5b48_<band>_{a,b}.txt`。

## 1. 结论一句话

**「滑动窗口踩脚」被否证。** 三条 `sta $8,X` 站的 `X` 来自宿主例程首条 `ldx $1c`；
`$1c` 在带内只取 `{0,6}`；`X=6` 时 `$8,X/$a,X/$b,X/$d,X` = `$0E/$10/$11/$13`，
正是第二块记录自己的基址。`$000E` 不是被踩，而是**一格多主**。

## 2. 变址别名站的归属（C1 逐站字节＋宿主自检通过）

| 站 | 指令 | 宿主例程 | 入口 | 备注 |
|---|---|---|---|---|
| ph$0b43a | `sta $8,X` | `record8_load_recenter` | ph$0b40c | 首条 `ldx $1c` |
| ph$0b4a0 | `sta $8,X` | `record8_load_recenter` | ph$0b40c | 前两条 `eor #$ff` / `adc #$01`（取负尾） |
| ph$0b4bf | `sta $8,X` | `record8_load_recenter` | ph$0b40c | 前序 `lda $8,X` / `php` / `clc` / `adc $0077,Y`（保进位加算） |
| ph$1d203 | `sta $4,X` | `spawn_origin_prep_d1ff` | — | 只在 adv 带出现（3 笔） |

静态阅读（非本批判据，只作解释）：`record8_load_recenter` 体内成串出现
`lda $8,X`／`adc $a,X`／`adc $0077,Y`／`sta $1d,X`／`sta $1e,X`，把 `$8,X` 起的字段当作
记录块里的 16 位量与 `$0077,Y` 做带进位加算——`X=$1c` 就是它当前处理第几块记录，
不是任意滑窗偏移。

## 3. `$1c` 与 caller 的交叉（C5，五档全绿）

- 入口计数（ph$0b40c）：smoke 0／main 3223／full 9297／adv 4788／bot 11025。
- 带内 `$1c` 值域：四条有样的带全部 `[0,6]`（值域由读数导出，工具不写死常数）。
- 三条 `sta $8,X` 站的 `X` 全部落进该值域，越界 0。
- 返回址（caller）只有两个：`log$ad3a`、`log$ad68`，且 **caller×`$1c` 完美一一对应**：
  main `ad3a→{0:2619}`、`ad68→{6:604}`；full `8693/604`；adv `3484/1304`；bot `8498/2527`。
  多值 caller=0；caller 全部落在 `object_scan_driver` 的 span
  （ph$0ad20..ph$0ad93）内，span 外=0。
- 因此 idiom 里把该例程的「X=槽」改述为「X=`$1c`∈{0,6}」是收紧而不是放宽；
  本批**只登记不改**（idiom 一字未动）。

## 4. `$000E` 的一格多主账（main 带，19701 笔总线写／7 个 PC／5 个宿主）

| PC | 指令 | 宿主 | exec | 因子 | 总线事件 | 首帧 |
|---|---|---|---|---|---|---|
| ph$1e85f | `inc $e` | collect_sort_entities | 8017 | 2 | 16034 | 20 |
| ph$1e810 | `sta $e` | collect_sort_entities | 2223 | 1 | 2223 | 20 |
| ph$1c374 | `sta $e` | attr_shadow_merge_c326 | 768 | 1 | 768 | 1769 |
| ph$0adee | `sta $e` | dual_slot_emit_stage | 29 | 1 | 29 | 1968 |
| ph$0ae0b | `sta $e` | dual_slot_emit_stage | 14 | 1 | 14 | 1956 |
| ph$0b43a | `sta $8,X` | record8_load_recenter（名册外） | 533 | 1 | 29（X=6 时） | 1796 |
| ph$0b4bf | `sta $8,X` | record8_load_recenter（名册外） | 3223 | 1 | 604（X=6 时） | 1788 |

五档总账：smoke 345／main 19701／full 154701／adv 33960／bot 34282。
名册外别名站：smoke 0 条／main 2 条／full 2 条／adv 4 条（另含 ph$0b4a0、ph$1d203）／bot 3 条。
家族账（C4，全部有宿主名，未证 spans 写手=0）main 带
`{attr_shadow_merge_c326:768, collect_sort_entities:18257, dual_slot_emit_stage:43, record8_load_recenter(名册外):633}`。

## 5. `dual_slot_emit_stage` 装载→使用窗口（C6，五档全绿）

`ph$0adee`/`ph$0ae0b` 写 `$0E` 后到 `ph$0ae23` 读取之间：
main 装载 43／使用 43／值恒等 43／违例 0／窗口内跨家族写 0／装载嵌套 0；
full 43、adv 20、bot 114 同样零违例（adv/bot 未出现窗口内跨家族写，属新带的阴性结果）。
静态直线段：两臂各 11 条指令 + 1 条 `jsr $ae21`，途中无分支（直线段违例 0）。
边界声明：NMI 每帧 ≤1 次 ⇒ 「带内 0 反证」不等于「结构性不可能」，该窗口仍可被 NMI 抢占。

## 6. 跨批对拍（C7，唯一不吃自身读数的证人）

读本批不写的已发表档 `evidence/p5b47_main_a.txt`：
钩外写 P5b47=3667 vs 本批=3667；逐族 `名册外 ph$0b43a:29／ph$0b4bf:604／旧已证对齐名册:3034`
逐字相等；名册站 ph$1e85f 执行数 8017 一致。adv／bot／full 同构对拍见各档 `C7` 行。

## 7. 判据与交付

判据 C1 名册与字节自检／C2 预测⇄总线两通道恒等／C3 全写手账闭合／C4 家族账宿主／
C5 `$1c` 值域+caller 交叉／C6 窗口完整／C7 跨批对拍／C8 钉值对拍。

交付五档×两跑共 10 次，全部 rc=0，每档两跑 stdout 逐字节相同：
smoke `PASS=6 FAIL=0 OBS=2`（C5/C6 样本为 0 → 按 ④ 降 OBS）；
main／full／adv／bot 各 `PASS=8 FAIL=0 OBS=0`。

## 8. 电池：12 条变异与咬合半径

首跑 BAD=3（`evidence/p5b48_battery_out_run1.txt`），据此修三处后复跑
`evidence/p5b48_battery_out.txt`＝**12 条 CAUGHT 7／THROW 1／REGISTER 2／VACUOUS 2／BAD 0**
（预期集合的修改理由全在 §9，改完即冻结，不再回改）。

- CAUGHT：BA01 dropexec→{C2,C7}／BA02 zerofactor→{C2}／BA03 badeabase(adv)→{C2,C3,C7}／
  BA04 noresid→{C2,C3,C7}／BA05 dropsnap→{C3}／BA06 sabwindow→{C6}／BA07 sabc1c→{C5}
- THROW：BA08 badroster（名册不过滤 aligned）启动即抛
- REGISTER：BA09 nowrite（摘总线观察者）摘后红只剩 {C7}；BA10 nocross（摘跨批）摘后全绿
- VACUOUS：BA11 postx（预测命中改在执行后计，本带 `$0E` 写手无一条在指令内改 X/Y）；
  BA12 badeabase 打在 main 带上判据集合与基线相同

BA12 是 BA03 的咬合半径证人：`--mv-badeabase` 把变址基址算成 `($08+X)`，对 zp=0x08 的
`$8,X` 站是同一个地址（无牙），真正挨打的是 adv 带独有的 ph$1d203 `sta $4,X`。

## 9. 量具自纠（本批新增六条）

1. `--mv-dropexec` 只在文件头声明、体内没接线 ⇒ BA01 首跑假绿。电池的 BAD 就是这个作用。
2. `--mv-sabc1c` 同样声明了没接线 ⇒ BA07 首跑假绿。
3. C2 的空带标记写成 `c2n===0`：站点钩全灭（exec 恒 0）但有总线事件时降成 OBS 不判红，
   把真违例吞掉；改成 `busEvTotal===0`（本带根本没有 `$0E` 总线事件才算空带）。
4. BA03 预期过窄（只写 {C2}）：badeabase 同时打断预测、post-PC 反解与跨批逐族分类。
5. 首版 `resolveWriter` 漏了 ea 校验会造出假名册外站（P5b47 遗留教训，本批沿用带 ea 校验的版本）。
6. C2 空带口径一改，BA09（摘总线观察者）的红集合从 {C2,C7} 缩到 {C7}：不是丢牙，是口径纠正的
   直接后果——观察者摘掉后本带根本没有 `$0E` 总线事件，C2 无证据可判，只剩 C7 的账目对拍还红。
7. 改完这三处后五档基线 stdout 与改前存档逐字节相同（§12）⇒ 「接线补牙」对基线世界 inert，
   这条本身是交付证据，不只是口头保证。

## 10. 本批不证明

- 不证记录长度恰为 6：`$1c` 只给出 0/6 两个取样点，块大小是静态阅读的事。
- 不证 `$1c` 的玩法语义（谁在何时把它写成 0/6 属另一条链）。
- 不证 `$000E` 在别的带／盘／窗口没有别的写手；只说这五条带内账目闭合。
- 不证装载→使用窗口不可被 NMI 抢占（受每帧 ≤1 次 NMI 的上界限制）。
- 不给任何站做派发／时机结论；`$E0 bit4` 来源仍未取证。

## 11. 勘正候选与开放项（登记，不改文件）

- 勘正候选：P5b31 [S4c]「`$0E` 写手＝dual_slot 两臂」是 census 缺 opcode（0xE6＝`inc $e`）
  造成的窄口径，main 带只覆盖 43/19701＝0.22%。
- 开放项：`$1c` 由谁写成 0/6 的生命周期；`inc $e`（ph$1e85f）的计数复位者是谁；
  [S4c] 口径勘正是否落到 idiom；adv 带 ph$1d203 `sta $4,X` 的 `$FF` 清块族语义；
  `record8_load_recenter` 的 16 位重定心算式与 `$0077,Y` 的领域对应。

## 12. 改后基线复检（工具接线之后重跑五档，与 §7 存档逐字节比较）

| 档 | 改后重跑 rc | 与 §7 存档逐字节 | 该档 C8 |
|---|---|---|---|
| smoke（band 0） | 0 | 相同 | 差异=0 |
| main（band 1） | 0 | 相同 | 差异=0 |
| full（band 2） | 0 | 相同 | 差异=0 |
| adv（band 3） | 0 | 相同 | 差异=0 |
| bot（band 4） | 0 | 相同 | 差异=0 |

改前后唯一的体内差别是两处变异开关接线与 C2 的空带口径（`c2n===0` → `busEvTotal===0`），
三者都只在变异路径或"无样本"分支上生效；五档基线 stdout 逐字节相同是这件事的证人。
