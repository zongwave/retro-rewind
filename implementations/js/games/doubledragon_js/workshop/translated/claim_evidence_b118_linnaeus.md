# b118 家族专项裁决产料（2026-12-05，b118 子任务；不改仓库/不 commit）

**结论预览：6 窗 · 6 块 · 138B · 66 条（全部单块窗 K=1，无需多块窗合并）；家族 A（banke 死码族）裁决=假冷纠误，13 项整族弃并建议 audit 分类改判；家族 B（bank7 掩码 ramp 带）11 项中 6 项划账、5 项点名挂起（各列缺项）；TBL-E278 无新证据维持挂起；任务指定项 REC-1F110 裁决失败（PROVEN span 冲突，证据见 §4，不入台账）。硬入口 0（加强版 oracle 1673 站）；宽命中 4 次全部判巧合（odd-target×4，且异 bank）；33-bin 热图窗内逐字节全 0；与台账/idiom spans/b107 四簇/终审 28 行/TBL-E278 窗零碰撞。生成器 gen118.js 任一证据不过即 throw；独立复验 verify_indep_b118.py 十二路全绿。**

## 0. 输入与口径
- 欠账快照 `workshop/translated/static_audit.json`（cold 1258 + data 324）；去重位图 = equivalence-debt.txt 全部 STATIC-DATA 行（phys/win-only/块引用三通道）∪ b113/b114/b117 三份 claim_proposals md 块清单字节 ∪ idiom proven spans（877 spans/904 例程）∪ 勿入区/BAN/b107 四簇/终审 28+1 行 ∪ TBL-E278 窗 [phys$0e278,$0e281)。
- 热图 33 bin = /tmp/v60/hm_*.bin 22 + /tmp/v60/sweep/hm_*.bin 11（Float64Array 131072，索引=phys）。
- 入口 oracle = **加强版**：/tmp/v60/b116/sites_real.txt（code.ranges 线性解码真边界 1673 站，`phys tgt KIND` 十进制）。HARD=站点 phys bank==窗 phys bank 且 tgt 落窗（bank14/15 的 $C000-$FFFF 槽固定，解析唯一）；异 bank 同窗类命中按 b117 机器规则判巧合（odd-target / bank0-head / site-claimed / site-proven-span），但 **proven-span 站点 + 偶数落点** 按 b117 §7 TBL-E278 先例判高风险→该项挂起。
- phys→log：ph≥0x1C000→ph−0x10000；否则 bank=ph>>13，偶→0x8000+(ph&1FFF)，奇→0xA000+(ph&1FFF)。

## 1. 家族 A：banke 死码族（b117 §4-C 13 项）——裁决：**整族弃，定性假冷纠误**
成员（audit cold，phys/bytes/ins）：1d652/16/9、1d662/5/3、1d669/5/3、1d88e/12/6、1d8b2/17/9、1d8c4/28/15、1d8e0/15/8、1dc90/5/2、1dc9a/5/3、1dcaf/15/8、1dcc4/15/8、1dcd9/5/2、1dea7/35/16（bank 换算 0x1d6xx→$d6xx bank14、0x1dea7→$dea7 bank15；$C000/$E000 槽 bank14/15 固定，逻辑址唯一）。

**“静态不可达 + 33-bin 从未执行 + 族形态一致互相引用成孤岛”三前提逐条复核：**
1. 33-bin 全 0：**成立**（13 块逐字节，verify [H1]）——但这只证“未被 tape 触发”，不证“不可达”。
2. 静态不可达：**不成立**。加强版 oracle 给出**真边界硬入口** `phys$1c003（bank14，code.ranges [0x1c000,0x1c009) 内）4c 52 d6 = JMP $d652`，直落 1d652 块首（verify [H2]）；另有带内活码站点 `phys$1d8af JSR $d640`（gap 活码→A1 系邻块入口，落 code range [0x1d88e,0x1d929)）与 `phys$1dcdb JSR $de34`（站点本体在 code range [0x1dc79,0x1e0fd) 内、**且落在 1dcd9 块身内部**——该块块界本身即误析，verify [H3]）。族外真边界站点确实落入族内 → R-DEADCODE 前提被单点否证。
3. 孤岛互引成封闭体：**不成立**，且与 2 相悖（存在族外入口）。
4. 族形态=数据模式：**不成立**。code.ranges 覆盖 A2 全体⊂[0x1d88e,0x1d929)、A3/A4/A5 全体⊂[0x1dc79,0x1e0fd)（verify [H4]）；字节级解码为教科书 6502：A1=`a5 29 49 ff 18 69 01 85 29`(16 位取负)+`a2 08 a9 00 06 19 2a c5 1a 90 02 e5 1a 26 19 ca d0 f4`(移位除法循环)；A2=16 位定点加减+`JSR $d640`；A6=`b9 77 00 18 65 29 85 29` 表基累加链。无游程/周期/指针组/字母表任何数据形态。

**裁决**：本族是 **可达冷代码（假冷）**——audit“cold（代码冷）”没错，但 b117 mining 把 cold 当 STATIC-DATA 候选的通道在此失效：有真入口、在 code.ranges 内、字节是代码。13 项**全部弃**，不得进 STATIC-DATA 划账；建议主会话将其挂到“例程批分支轨迹转正”队列（b99 门预告冷支先例），并从后续 mining 数据池剔除。邻侧勿入区（BAN-FCE1spin/BAN-真码JSR-D90E/b107）维持。平行料互证：同期 Linnaeus 料（claim_proposals_b118.md）以 jmpi 动态派发不建模解释同族误报（窗区块级热图 570 执行/36 冷，$D420 motion_dispatch `jmpi ($29/$2F)`+TBL-D446 热派发面，b102 已证）——与本节硬入口/code.ranges 证据链独立且同结论（整族 0 划账，挂起理由改判"动态跳表区勿动"）。**因整族弃 → 无需多块窗合并，本批无 `块 0x…` 注记窗。**

## 2. 家族 B：bank7 掩码 ramp 带（b117 §4-D 11 项）——裁决：**6 划 5 挂**
同族已入账互证基线：b117 **TBL-F338**（phys$0f338，同带成员，`86/96/a6/b6/c6/d6` +0x10 ramp，已入台账）、b113 TBL-164F0（+4 ramp+token）/TBL-16195（ramp 同法）、b110 FILL-1ADB2。b117 弃因“避免半族入账”已失效——F338 已在账，族早被部分入账；本次改为**逐窗证据划线**：硬入口 0 + 宽命中可按机器规则归类 + 形态证据 → 划；出现 **proven-span 站点偶数落点**（E278 型打靶风险）或形态不可判 → 挂起。

### 划账 6 窗（phys 升序，与 ledger_lines.txt 行序一致）
#### W1 STATIC-DATA TBL-6E0 R2-PERIODIC phys$006e0 win$86e0 37B 1块
- 块清单: phys$006e0 37B/19条；锚点 `grep -En '"phys": ?"\$6e0"' translated/static_audit.json`
- 字节: `21 22`×16 严格交替 + `23 14 14 05 00` 闭包；hist 33/33 全 0；入口 0 命中（含 bank0 全带）
- 归类: R2-PERIODIC —— 恒定周期-2×16+闭包；b117 TBL-0320 `4d 90`×2 同款判据。**§4-D “操作码形”挂起就此解除**：`21 22` 若为指令流不可能 33 字节恒定交替且带闭包尾。
#### W2 STATIC-DATA TBL-E7D3 TBL phys$0e7d3 win$a7d3 19B 1块
- 字节: `f8 2b 00 2b f8 23 00 23 08 23 f8 1b 00 1b 08 1b f8 13 00`——`2b→23→1b→13` 字面 −$08 等步降序 + `f8` 锚字符；hist 全 0；入口 0 命中
#### W3 STATIC-DATA TBL-EE18 TBL phys$0ee18 win$ae18 16B 1块
- 字节: `fe 24 06 24 fb 1c 03 1c 03 1c fb 14 03 14 08 12`——`24→1c→14→08` −$08 降序三元组带；hist 全 0；宽命中 2：site@phys$ae00/phys$ae1d(均 bank5，异 bank 镜像) JSR→$ae21，均 [odd-target+site-in-proven-span] 判巧合（奇落点非合法指令首址读法，b117 odd-target 规则）
#### W4 STATIC-DATA TBL-EE74 TBL phys$0ee74 win$ae74 25B 1块
- 字节: ramp `f8 24|f4 1c|fc 1c|04 1c|fc 14 04 14|02 04` + 尾 `91 ae 8d ae 95 ae 00`= BE 指针 `$ae91/$ae8d/$ae95`（**落本窗类 $ae00-$aeff 带**＝ramp 带自指，数据属性硬证据）；hist 全 0；宽命中 1：site@phys$1ae7e(b13) JSR→$ae87 [odd-target+claimed+proven]
#### W5 STATIC-DATA TBL-F0AE TBL phys$0f0ae win$b0ae 26B 1块
- 字节: `f1 ff` + `24 07 24|1c 07 1c|14 06 14|0c 05 0c|04 04 04`（−$08 等步三元组）+ `ff→fe→fd→fc` −$01 降序脊 + `7b b0`→$b07b 窗类内指针 + `0b/70` 尾；hist 全 0；宽命中 1：site@phys$b0c6(b5) JMP→$b0b3 [odd-target+claimed+proven]。注：主会话 review_b118 [5] 路（原始字节扫，非加强版 oracle）另报 phys$1af4d JSR→$b0be——该址不在 code.ranges 亦不在 proven span，非真边界站点，按 b117 §5 口径不计入口
#### W6 STATIC-DATA TBL-F19E TBL phys$0f19e win$b19e 15B 1块
- 字节: `b1 b6 b1 00 ce cf ce 01 01 41 fe 1c f8 14 00`——`ce cf ce` 邻三元组 + ramp 尾 `fe 1c f8 14`（字母与 W2-W5 完全同表）；hist 全 0；入口 0 命中

### 放弃清单（点名 5 项 + 缺什么证据）
- `e8ff`(54B)：proven-span 真站点 **偶数落点** `phys$12883(b9,∈proven span) JMP→$a926`（另 $a900 落点已被 bank1 窗 claimed、$a92f odd）；且窗体混 `a9 1f a9 26 a9 05` 操作码形段形态不纯。**缺**：bank 映射序列证据（证明 12883 调用时刻 $A000 槽非 bank7）或板测热化。
- `f008`(14B)：`phys$13006(b9,proven) JMP→$b00c` 偶数落点直落窗内。缺同上。
- `f1b0`(13B)：`phys$1eda8(b15,proven attract 带) JSR→$b1b0=窗首` 偶数落点——与 TBL-E278 剔出案**完全同构**，随其入宽口径挂起队列。缺同上。
- `df9f`(46B)：宽命中 16 次为全库最密（bank4 活码镜像带），14 次 odd 可归类，但 `phys$9fae(b4,proven) JMP→$9fb6` 偶数落点入窗。缺同上；建议终审随 $9Fxx bank4/6 对带一并裁。
- `20a4`(30B)：`c9`×30 单一字节流——R1-FILL/R4-JAM/操作码流三态**不可判别**（无闭包/无字母表/无指针尾，形态证据缺失），另有 `phys$a094/$a0a0(b5,proven) JMP→$a0b6` 偶数落点×2。缺：正向形态证据 + 映射序列证据（双缺）。
- （§4-E 既有 b114 点名拒与本族无关，沿批维持。）

## 3. 合计与分布
6 窗/6 块/138B/66 条；bank 分布 b0×1 b7×5；归类 TBL×5 R2-PERIODIC×1；巧合命中 4 次全 odd-target（其中异 bank 镜像：b5×3 b13×1）；跨批 win$ 无新同名异 bank 项。

## 4. REC-1F110（任务指定项）——裁决：**不可裁，不入台账**
`phys$1f110`（win$f110，bank15）三重硬冲突：
1. **PROVEN span 本体**：`idiom/attract.js demo_record_match_f110` spans=[[0x1f110,0x1f14c]]（五十九批 PROVEN，equivalence-debt L1127）——窗体即已证例进程序；
2. **热**：33-bin 中 advL2/advL3/advL4/play1/L04/L06/L08 共 7 bin 于 phys$1f110 有执行计数（峰值 2880）——违反“窗内全 0”硬约束；
3. **真入口**：sites_real →$f110 真站点×3（phys$1f0e8/$1f0ee/$1f0f4，均在 screen_init_b_f093 proven span 内）；且 static_audit 该址**无** cold/data 条目（审计早已将其排除在冷池外，无 3B/1块 料可划）。
相关但不构成划账的信息项：blocks.json 键 0x1f110 存字节 `[a9,f0]` 与 ROM 实字节 `a9 80` 不符（blocks.json 索引字节漂移，勘误项转终审）。verify [I] 路将“REC-1F110 不在台账”作为断言锁死。

## 5. TBL-E278 复核（b117 §7 宽口径挂起）——**维持挂起，未动**
sites_real 全集 →$a278 真站点 = {phys$121d8}（bank9，∈scene_gate_a1c8 续体 span [0x121d3,0x12228)），与 b117 剔出时口径逐字节一致；**bank13（phys$1a000-$1afff）→$a278 站点 0 个**，无新映射角度。缺项不变：bank7/bank9 映射序列证据。verify [J] 路锁定。

## 6. 零重叠声明（gen118.js 逐字节机器断言 + verify_indep_b118.py 十二路独立复算）
6 窗字节 ∉ claimBmp（台账三通道 ∪ b113/b114/b117 md 字节 ∪ BAN ∪ b107 ∪ E278 窗）＝0；∉ idiom proven spans＝0；∉ 终审 28+1 行窗口＝0；6 窗两两互斥、单 8K-bank、win$ 互异且=公式值；33-bin 窗内全 0；硬入口 0；宽命中 4/4 归类 odd-target。

## 7. 复核指引
```
cd /tmp/v60/b118 && node gen118.js          # 重跑全断言+重写 ledger_lines.txt（应与在库版逐字节一致）
python3 /tmp/v60/b118/verify_indep_b118.py   # 十二路独立复验（[0][A][B][B2][C][D][E][F][G][H][I][J]）
grep -En '"phys": "\$ee74"' doubledragon_js/workshop/translated/static_audit.json   # 任抽锚点
```
