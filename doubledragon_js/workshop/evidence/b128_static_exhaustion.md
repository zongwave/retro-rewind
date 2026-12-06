# b128 静态批产料（2026-12-06，b128 子任务；不改仓库/不 commit——STATIC-DATA 窗提案）
快照 sha = `d6bc5e111cdf203ae566938222d8d8fdcf3b07af`（git log -1）。漂移注：b127 产料于 0bcaa31，当前快照为其后续 d6bc5e1——增量含 b127 划账(42 窗入台账)与触屏静音钮等零等价性影响改动；b127 已入账窗体现在 equivalence-debt.txt，本次路B位图自动盖住。产料=提案不划账：六路复核后由主会话入账。
**结论预览：0 窗 · 0 块 · 0 条 · 0B 提案（四路证据全过）；SUSPECT 141 窗/277 块（缺路单列不提案）；勿入区(BAN) 29 窗；DROP 3 窗；MICRO(<4B) 162 窗维持微岛口径；裂窗避让丢块 12 块留冷清单。**
## 0bis. 本批要点：0 提案（结论先行）
**本批 PROPOSE=0 窗/0 块。非产料管线故障，而是输入已耗尽**：`/tmp/final_debt_cold.txt` 498 块精确等于 b127 输入 552 − b127 划账 54（集合级验证：两者并集=552、交集=0；0bcaa31..d6bc5e1 间台账唯一变更即 b127 划账本身）。b127 批已把 552 块全量分诊（54 入账，其余落 SUSPECT 279 块/MICRO/BAN 37/DROP 7/避让丢块 12）；两批之间四路证据面无一松动——路C 站点集未变、路A 只增 bin（只增热度更严）、路B 仅新增 b127 窗自身行（窗体不在冷清单）、路D 窗体字节未变。同判据重跑，残余 335 候选窗全部维持原判。
- **replay 自证**：`replay/gen_replay.js` 以 b127 原输入（`cold_552_replay.txt`=498∪54 重建）+ 0bcaa31 台账快照（git show 只读导出）跑同一条已修正管线，复现 **42 窗/54 块/156 条/362B**，与 b127 实档逐项一致——证 0 提案源于输入耗尽而非代码回归。
- 分区对账（块级）：PROPOSE 0 + SUSPECT 277 + BAN 37 + MICRO 165 + DROP 7 + 避让丢块 12 = 498 精确。
- 强行凑窗即违反“四路全齐才 PROPOSE”纪律。解冻抓手：SUSPECT 单因缺路窗（win-only 别名撞/code island 嫌疑/形态不可归类，见 §3 统计）需邻账缩界勘正或 predprobe 运行时前驱链取证后另批处理，纯静态通道本批无事可做。
## 0. 输入与口径
- 冷块输入=`/tmp/final_debt_cold.txt`（final_debt.js 于快照 d6bc5e1 复算=498 块，纯 hex 行无 $ 前缀；b126e 勘正后口径=b127 划账后余额 552−54=498）。
- 块体=blocks.json LEN 走步（blockcheck 已证零漂移）；聚类=同 8K-bank、邻接头距 gap≤24B（b113 口径）→ 326 簇。
- **裂窗避让（b128 定点迭代口径保留）**：簇包络先按"台账 STATIC-DATA 行(剔窗行除外)+ win-only $C/$E 固定窗机械导 phys + idiom span"涂坏字节，再沿坏字节裂段，保留含完整冷块的段（b123 SHRINK 口径）；丢完整块 12 个（ph$4e8e ph$5328 ph$6052 ph$6a04 ph$768e ph$7690 ph$eff6 ph$f0d2 ph$1556b ph$1ba57 ph$1d640 ph$1f29c）留冷清单不入账。win-only 同类别疑似撞（异 bank 别名歧义不抵扣）→ 整窗 SUSPECT 不裂（35 窗）。
- 路A hist=**38-bin 并集**：/tmp/v60 27 个 + /tmp/v60/sweep 11 个 hm_*.bin；**b128 新增：读到尺寸≠1048576B（Russell 带重写中）逐 bin sleep 30s 重试、不跳过（上限 40 次后报错）**；**逐 bin 断言文件尺寸=1048576B（=131072×8，Float64 口径；Uint32 静默半读=历史事故，b114 勘正）**，逐窗窗体（含块间 gap）逐字节 Σ=0。
- 路B 台账/idiom span：窗体逐字节对坏字节位图（=路B 全枚举=主 phys+尾块+gap 全址，等价"按主 phys+尾块全枚举"）零撞。
- 路C **站点所在 bank 解析 phys**（b103/b110 勘正口径：跨 bank 同逻辑址=系统性假阳，一律记"宽命中·落点=站点自 bank 副本"不计入口）：JSR($20)/JMP($4C)/BIT($2C)/JMPind($6C) abs 目标≥$8000 字节平面扫（PRG 严格截 131072B——越界字节=幻影 bank 已剔除）；real=gen 真指令边界（blocks.json LEN 走步集）/artifact 分标；另加 far 桥 `A9 v 48 A9 v 48` 双落点、JMPI 跳表跑(table 口径：同 8K bank、偶对齐、连续≥3 对、同窗类)、复位/NMI/IRQ 向量。**硬入口(同 8K-bank 落窗)=0 是提案硬闸**；BIT 为读侧证据逐条注明落点冷热。
- 路D survey 窗体判读：uniq/熵/填充游程/周期相位/LE 指针对占比/ASCII 比/母题重复 + 线性反汇编连读度（code island 启发，b126c §5 先例）；gen survey 交叉附录=survey_appendix_b128.txt。归类 TBL/FILL/R2-PERIODIC/REC(母题)/STR；R3-POINTER/R5-LOWENT 归 TBL 族，R1-FILL→FILL。
- 先验闸（维持不推翻）：b113 §4 点名拒、b110 b2 $56xx-$59xx 操作码族、b113 勿入区=bank6 $8739/$8759 后乱析区（phys≥$c739）、b126 分诊岛（ac17）、b123 DROP 先例（18f84）、b113 §5-5 死码（1dc90→死码通道）、$FCE1 永久否决区（本批冷清单内无落点）。
- 脚本（主会话独立重跑）：`lib_b128.js`(公共库)/`cluster_b128.js`(聚类)/`gen_b128.js`(四路证据+判定，本 md 全部数字之源)/`md_b128.js`(本文档)；原始四路输出=`raw_evidence_b128.txt`，判定明细=`verdicts_b128.json`。
## 1. claim 行（体例抄 equivalence-debt.txt；入账即按此抄录）
```
(本批无 claim 行——判定纪律下零窗四路全过；理由见 §0bis 与 §5 replay 验证)
```
合计 0 窗/0 块/0 条/0B。TAG 取窗首块 phys 逻辑址全址（b114 口径：win 逻辑址跨 bank 有碰撞）。
## 2. 逐窗四路明细（原始输出摘录；全文 raw_evidence_b128.txt）
## 3. SUSPECT 区（缺路单列，不提案）
| 窗 phys | log | bank | B | 块 | 缺路 |
|---|---|---|---|---|---|
| ph$45 | $8045 | 0 | 6B | 1 | C 同bank硬入口:1 |
| ph$138 | $8138 | 0 | 4B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$1ed | $81ed | 0 | 22B | 2 | D 形态不可归类(uniq=18 ent=4.06 非典型数据族) |
| ph$2cf | $82cf | 0 | 2B | 1 | 先验否决维持：b113 §4 维持：高熵混指 + b0 指针区禁扩（b105 勘正） |
| ph$352 | $8352 | 0 | 6B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$380 | $8380 | 0 | 20B | 3 | C 同bank硬入口:4; D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$539 | $8539 | 0 | 48B | 4 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA T8558      TBL      win$8558 8B 4条  07 06 07; C 同bank硬入口:13; D 代码连读形态(walk=22条含控制流,code island 嫌疑) |
| ph$56e | $856e | 0 | 6B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA T8558      TBL      win$8558 8B 4条  07 06 07 |
| ph$581 | $8581 | 0 | 15B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA T8558      TBL      win$8558 8B 4条  07 06 07; C 同bank硬入口:14 |
| ph$5aa | $85aa | 0 | 9B | 5 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA T85A6      TBL      win$85a6 5B 3条  50 A0 C0; D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$601 | $8601 | 0 | 19B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$c98 | $8c98 | 0 | 5B | 1 | C 同bank硬入口:19 |
| ph$e9e | $8e9e | 0 | 3B | 2 | 先验否决维持：b113 §4 微岛点名拒维持 |
| ph$1056 | $9056 | 0 | 22B | 2 | C 同bank硬入口:1 |
| ph$1d9d | $9d9d | 0 | 7B | 3 | 先验否决维持：b113 §4 微岛点名拒维持 |
| ph$2900 | $a900 | 1 | 29B | 2 | C 同bank硬入口:6 |
| ph$2998 | $a998 | 1 | 18B | 3 | C 同bank硬入口:3 |
| ph$2a37 | $aa37 | 1 | 19B | 1 | C 同bank硬入口:1; D 形态不可归类(uniq=15 ent=3.83 非典型数据族) |
| ph$31d4 | $b1d4 | 1 | 5B | 2 | 先验否决维持：b113 §4 微岛点名拒维持 |
| ph$3834 | $b834 | 1 | 9B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB830      TBL      win$b830 8B 3条   0d×4 02 |
| ph$39b9 | $b9b9 | 1 | 15B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB998      TBL      win$b998 36B 18W   向量组指针;#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$3b00 | $bb00 | 1 | 10B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:2 |
| ph$3c33 | $bc33 | 1 | 42B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; D 形态不可归类(uniq=16 ent=3.41 非典型数据族) |
| ph$41c1 | $81c1 | 2 | 14B | 1 | C 同bank硬入口:3; D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$4318 | $8318 | 2 | 23B | 1 | C 同bank硬入口:1; D 形态不可归类(uniq=19 ent=4.14 非典型数据族) |
| ph$449c | $849c | 2 | 7B | 2 | C 同bank硬入口:1 |
| ph$4512 | $8512 | 2 | 18B | 2 | C 同bank硬入口:2 |
| ph$4633 | $8633 | 2 | 11B | 1 | C 同bank硬入口:5 |
| ph$4700 | $8700 | 2 | 19B | 1 | C 同bank硬入口:5 |
| ph$4794 | $8794 | 2 | 9B | 1 | C 同bank硬入口:1; D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$4808 | $8808 | 2 | 23B | 2 | C 同bank硬入口:2 |
| ph$499e | $899e | 2 | 13B | 1 | C 同bank硬入口:2 |
| ph$4ad8 | $8ad8 | 2 | 7B | 1 | C 同bank硬入口:1 |
| ph$4c89 | $8c89 | 2 | 41B | 3 | C 同bank硬入口:8; D 代码连读形态(walk=20条含控制流,code island 嫌疑); D 形态不可归类(uniq=24 ent=4.35 非典型数据族) |
| ph$4d65 | $8d65 | 2 | 34B | 2 | C 同bank硬入口:5; D 形态不可归类(uniq=20 ent=4.1 非典型数据族) |
| ph$4e1f | $8e1f | 2 | 5B | 1 | C 同bank硬入口:1 |
| ph$4ff9 | $8ff9 | 2 | 15B | 4 | C 同bank硬入口:1; D 代码连读形态(walk=5条含控制流,code island 嫌疑) |
| ph$56a2 | $96a2 | 2 | 8B | 3 | 先验否决维持：b110 剔除维持：b2 $56xx-$59xx 操作码族 |
| ph$57d4 | $97d4 | 2 | 13B | 3 | D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$5884 | $9884 | 2 | 11B | 4 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TBL-986B     PAR      win$986b 75B 0W    抓取参; C 同bank硬入口:1; D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$59f4 | $99f4 | 2 | 15B | 1 | D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$5d1e | $9d1e | 2 | 8B | 1 | D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$6363 | $a363 | 3 | 13B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥（邻窗沿旧账） |
| ph$63cc | $a3cc | 3 | 28B | 2 | 先验否决维持：b113 §4 维持：混熵+邻窗旧账 |
| ph$6597 | $a597 | 3 | 7B | 1 | D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$6985 | $a985 | 3 | 11B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VA97E      TBL      win$a97e 22B 12W   主行为向量 |
| ph$70a1 | $b0a1 | 3 | 7B | 1 | C 同bank硬入口:4 |
| ph$7636 | $b636 | 3 | 8B | 4 | D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$7baf | $bbaf | 3 | 13B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:6 |
| ph$7c54 | $bc54 | 3 | 23B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$7d60 | $bd60 | 3 | 4B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$7e25 | $be25 | 3 | 20B | 2 | C 同bank硬入口:2; D 代码连读形态(walk=10条含控制流,code island 嫌疑) |
| ph$7e88 | $be88 | 3 | 23B | 3 | D 代码连读形态(walk=11条含控制流,code island 嫌疑) |
| ph$7ea8 | $bea8 | 3 | 18B | 3 | D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$a996 | $a996 | 5 | 14B | 2 | C 同bank硬入口:1 |
| ph$b8fe | $b8fe | 5 | 37B | 3 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB8B5      TBL      win$b8b5 140B     指针/字节簇; C 同bank硬入口:22; D 代码连读形态(walk=22条含控制流,code island 嫌疑) |
| ph$b93f | $b93f | 5 | 31B | 8 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB8B5      TBL      win$b8b5 140B     指针/字节簇;#   STATIC-DATA TB942      TBL      win$b942 36B 18W   指针→PO; C 同bank硬入口:8; D 代码连读形态(walk=16条含控制流,code island 嫌疑) |
| ph$b9b1 | $b9b1 | 5 | 12B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB998      TBL      win$b998 36B 18W   向量组指针;#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:3; D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$b9c1 | $b9c1 | 5 | 24B | 4 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB998      TBL      win$b998 36B 18W   向量组指针;#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:3; D 代码连读形态(walk=13条含控制流,code island 嫌疑) |
| ph$bc53 | $bc53 | 5 | 16B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:1 |
| ph$bd28 | $bd28 | 5 | 7B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:5 |
| ph$c000 | $8000 | 6 | 23B | 3 | C 同bank硬入口:20; D 代码连读形态(walk=13条含控制流,code island 嫌疑) |
| ph$c587 | $8587 | 6 | 5B | 1 | C 同bank硬入口:1 |
| ph$cd3d | $8d3d | 6 | 9B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$e1ec | $a1ec | 7 | 12B | 1 | D 代码连读形态(walk=5条含控制流,code island 嫌疑) |
| ph$e55d | $a55d | 7 | 31B | 2 | C 同bank硬入口:2; D 代码连读形态(walk=10条含控制流,code island 嫌疑); D 形态不可归类(uniq=16 ent=3.45 非典型数据族) |
| ph$e8ff | $a8ff | 7 | 54B | 1 | C 同bank硬入口:2; D 形态不可归类(uniq=34 ent=4.92 非典型数据族) |
| ph$ecff | $acff | 7 | 2B | 2 | 先验否决维持：b113 §4 微岛点名拒维持 |
| ph$ee34 | $ae34 | 7 | 9B | 1 | C 同bank硬入口:1; D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$eee7 | $aee7 | 7 | 12B | 1 | C 同bank硬入口:2 |
| ph$efae | $afae | 7 | 5B | 1 | C 同bank硬入口:1 |
| ph$f138 | $b138 | 7 | 7B | 1 | C 同bank硬入口:1 |
| ph$f32e | $b32e | 7 | 4B | 1 | 先验否决维持：b113 §4 维持：JMPI 表落点 $F34E=窗尾+1 贴边 |
| ph$f627 | $b627 | 7 | 20B | 1 | C 同bank硬入口:2 |
| ph$f888 | $b888 | 7 | 4B | 1 | C 同bank硬入口:1 |
| ph$f97d | $b97d | 7 | 18B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA POOL966    TBL      win$b966 50B       型流字节池; D 代码连读形态(walk=12条含控制流,code island 嫌疑) |
| ph$f9ba | $b9ba | 7 | 10B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB998      TBL      win$b998 36B 18W   向量组指针;#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$fb5b | $bb5b | 7 | 21B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:1; D 代码连读形态(walk=9条含控制流,code island 嫌疑); D 形态不可归类(uniq=19 ent=4.17 非典型数据族) |
| ph$fbba | $bbba | 7 | 6B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:3 |
| ph$fc35 | $bc35 | 7 | 28B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; C 同bank硬入口:4; D 代码连读形态(walk=11条含控制流,code island 嫌疑); D 形态不可归类(uniq=14 ent=3.48 非典型数据族) |
| ph$fdad | $bdad | 7 | 12B | 1 | C 同bank硬入口:4 |
| ph$fdf3 | $bdf3 | 7 | 11B | 1 | C 同bank硬入口:1 |
| ph$fe04 | $be04 | 7 | 13B | 1 | C 同bank硬入口:3 |
| ph$fe76 | $be76 | 7 | 10B | 2 | C 同bank硬入口:1 |
| ph$ff87 | $bf87 | 7 | 9B | 1 | D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$10ed0 | $8ed0 | 8 | 15B | 2 | C 同bank硬入口:1 |
| ph$10f53 | $8f53 | 8 | 40B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TBL-8F6D     TBL      win$8f6d 58B 0W    命令低; D 代码连读形态(walk=16条含控制流,code island 嫌疑) |
| ph$11271 | $9271 | 8 | 14B | 2 | C 同bank硬入口:2; D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$112a5 | $92a5 | 8 | 14B | 2 | C 同bank硬入口:1 |
| ph$1144a | $944a | 8 | 25B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TBL-9430     TBL      win$9430 32B 0W    槽类型;#   STATIC-DATA TBL-9487     TBL      win$9487  8B 0W    玩家偏; D 代码连读形态(walk=8条含控制流,code island 嫌疑) |
| ph$11464 | $9464 | 8 | 24B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TBL-9430     TBL      win$9430 32B 0W    槽类型;#   STATIC-DATA TBL-9487     TBL      win$9487  8B 0W    玩家偏; D 代码连读形态(walk=8条含控制流,code island 嫌疑) |
| ph$11484 | $9484 | 8 | 6B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TBL-9430     TBL      win$9430 32B 0W    槽类型;#   STATIC-DATA TBL-9487     TBL      win$9487  8B 0W    玩家偏; D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$114c2 | $94c2 | 8 | 8B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=5条含控制流,code island 嫌疑) |
| ph$11579 | $9579 | 8 | 13B | 2 | D 代码连读形态(walk=10条含控制流,code island 嫌疑) |
| ph$1165c | $965c | 8 | 19B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=5条含控制流,code island 嫌疑) |
| ph$11678 | $9678 | 8 | 17B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$116a7 | $96a7 | 8 | 22B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=9条含控制流,code island 嫌疑); D 形态不可归类(uniq=13 ent=3.46 非典型数据族) |
| ph$116cf | $96cf | 8 | 20B | 3 | C 同bank硬入口:1; D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$116e6 | $96e6 | 8 | 13B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$11f71 | $9f71 | 8 | 24B | 2 | C 同bank硬入口:2 |
| ph$12086 | $a086 | 9 | 12B | 2 | D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$1297f | $a97f | 9 | 14B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VA97E      TBL      win$a97e 22B 12W   主行为向量; D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$1364d | $b64d | 9 | 5B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB64D      TBL      win$b64d 6B 3条   01 02 0; C 同bank硬入口:1 |
| ph$13830 | $b830 | 9 | 7B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA TB830      TBL      win$b830 8B 3条   0d×4 02 |
| ph$1396f | $b96f | 9 | 4B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA POOL966    TBL      win$b966 50B       型流字节池; C 同bank硬入口:1 |
| ph$148f9 | $88f9 | 10 | 16B | 1 | D 形态不可归类(uniq=16 ent=4 非典型数据族) |
| ph$14a01 | $8a01 | 10 | 5B | 1 | C 同bank硬入口:2 |
| ph$14aaa | $8aaa | 10 | 12B | 2 | D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$14ac6 | $8ac6 | 10 | 4B | 1 | C 同bank硬入口:2 |
| ph$14ae6 | $8ae6 | 10 | 9B | 2 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$15c0b | $9c0b | 10 | 9B | 1 | C 同bank硬入口:1 |
| ph$15cb6 | $9cb6 | 10 | 12B | 2 | D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$17265 | $b265 | 11 | 25B | 1 | D 代码连读形态(walk=11条含控制流,code island 嫌疑); D 形态不可归类(uniq=17 ent=3.83 非典型数据族) |
| ph$17502 | $b502 | 11 | 8B | 1 | D 代码连读形态(walk=4条含控制流,code island 嫌疑) |
| ph$17b0a | $bb0a | 11 | 29B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$17c9a | $bc9a | 11 | 22B | 1 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引 |
| ph$17e06 | $be06 | 11 | 7B | 1 | C 同bank硬入口:1 |
| ph$18000 | $8000 | 12 | 17B | 3 | C 同bank硬入口:8; D 代码连读形态(walk=9条含控制流,code island 嫌疑); D 形态不可归类(uniq=14 ent=3.69 非典型数据族) |
| ph$19eef | $9eef | 12 | 13B | 2 | D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$19efd | $9efd | 12 | 13B | 2 | D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$1a0be | $a0be | 13 | 46B | 4 | C 同bank硬入口:1; D 代码连读形态(walk=23条含控制流,code island 嫌疑) |
| ph$1a0f0 | $a0f0 | 13 | 29B | 3 | D 代码连读形态(walk=16条含控制流,code island 嫌疑) |
| ph$1a158 | $a158 | 13 | 11B | 2 | D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$1a228 | $a228 | 13 | 14B | 2 | C 同bank硬入口:1; D 代码连读形态(walk=9条含控制流,code island 嫌疑) |
| ph$1a241 | $a241 | 13 | 12B | 2 | D 代码连读形态(walk=8条含控制流,code island 嫌疑) |
| ph$1a272 | $a272 | 13 | 23B | 2 | D 代码连读形态(walk=11条含控制流,code island 嫌疑) |
| ph$1a2aa | $a2aa | 13 | 8B | 2 | C 同bank硬入口:2 |
| ph$1a4f2 | $a4f2 | 13 | 8B | 1 | D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$1a4fc | $a4fc | 13 | 8B | 1 | D 代码连读形态(walk=7条含控制流,code island 嫌疑) |
| ph$1aec4 | $aec4 | 13 | 27B | 2 | C 同bank硬入口:1; D 形态不可归类(uniq=15 ent=3.5 非典型数据族) |
| ph$1afee | $afee | 13 | 18B | 3 | C 同bank硬入口:2 |
| ph$1b049 | $b049 | 13 | 13B | 3 | 先验否决维持：b113 §4 维持：≤7B/混熵 宁缺勿滥 |
| ph$1b074 | $b074 | 13 | 35B | 2 | 先验否决维持：b113 §4 维持：$D0-$FE 字码带高熵存疑 |
| ph$1b11f | $b11f | 13 | 87B | 8 | C 同bank硬入口:2; D 代码连读形态(walk=38条含控制流,code island 嫌疑); D 形态不可归类(uniq=41 ent=4.9 非典型数据族) |
| ph$1b19d | $b19d | 13 | 13B | 2 | C 同bank硬入口:8; D 代码连读形态(walk=5条含控制流,code island 嫌疑) |
| ph$1bcce | $bcce | 13 | 8B | 2 | B win-only 同类别疑似撞(别名不抵扣):#   STATIC-DATA VG9BC      TBL      win$b9bc 970B      向量组解引; D 代码连读形态(walk=6条含控制流,code island 嫌疑) |
| ph$1cafe | $cafe | 14 | 14B | 1 | D 形态不可归类(uniq=14 ent=3.81 非典型数据族) |
| ph$1d652 | $d652 | 14 | 28B | 3 | C 同bank硬入口:1; D 代码连读形态(walk=16条含控制流,code island 嫌疑); D 形态不可归类(uniq=20 ent=4.09 非典型数据族) |
| ph$1d88e | $d88e | 14 | 153B | 11 | C 同bank硬入口:6; D 代码连读形态(walk=78条含控制流,code island 嫌疑) |
| ph$1d929 | $d929 | 14 | 68B | 4 | C 同bank硬入口:2; D 代码连读形态(walk=36条含控制流,code island 嫌疑); D 形态不可归类(uniq=32 ent=4.67 非典型数据族) |
| ph$1dea7 | $dea7 | 14 | 51B | 2 | C 同bank硬入口:2; D 代码连读形态(walk=24条含控制流,code island 嫌疑) |
### SUSPECT 缺路统计
- C 同bank硬入口>0: 80 窗
- 先验否决维持: 16 窗
- D 形态不可归类: 19 窗
- D code island 嫌疑: 64 窗
- B win-only 别名疑似撞: 35 窗
**四路证据齐否统计**：提案 0 窗四路全齐(A全0×0 B零撞×0 C硬入口0×0 D数据形×0)；SUSPECT 141 窗全部至少缺一路（上表逐窗注明）；另有 C 路宽命中/BIT 读点在提案窗内均逐条注明落点。
## 4. 不提案区
### 4.1 BAN（勿入区维持，29 窗/37 块）：全部为 bank6 phys≥$c739（$8739/$8759 后乱析区，b113 去重基准维持）。清单：ph$c951/1B ph$cad8/9B ph$cbaf/6B ph$cc15/3B ph$cc63/7B ph$ccb8/3B ph$ccfa/7B ph$cd7d/18B ph$cdbe/14B ph$ce17/23B ph$cec7/1B ph$cf6c/1B ph$cf99/3B ph$d008/2B ph$d076/2B ph$d09e/6B ph$d0b0/8B ph$d0d8/6B ph$d0e6/11B ph$d115/13B ph$d1bf/4B ph$d20a/1B ph$d663/1B ph$d7e4/1B ph$d8b5/1B ph$d9e8/4B ph$dabd/18B ph$dc8a/5B ph$dd02/11B
### 4.2 DROP（3 窗）
- ph$ac17 b5 89B：b126 分诊岛排除：b5 $ac17=b124/125 已译活码待 G2 晋升，非 DATA 候选
- ph$18f84 b12 26B：b123 DROP 先例：phys$18f84=已账 TBL-8F6D 划块点
- ph$1dc90 b14 78B：b113 §5-5 死码登记：16 位减法/移位链指令形态确凿 → 死码/死岛通道（b100 $D9E2 先例），不入数据岛账
### 4.3 MICRO（<4B，162 窗/259B）：b113/b114 微岛口径维持不提案——终审项1"区域整体 hist"通道统一处置（与已入账旧窗 1B 行不同，本批新划不设 1B 微窗）。
### 4.4 裂窗避让丢块（12 块，块体跨坏字节无法完整入净窗）：ph$4e8e ph$5328 ph$6052 ph$6a04 ph$768e ph$7690 ph$eff6 ph$f0d2 ph$1556b ph$1ba57 ph$1d640 ph$1f29c——留冷清单，后续批按缩界/邻账勘正处理。
## 5. 复核指引（主会话六路独立复核）
- 一键重跑产料：`cd /tmp/v60/b128_material && node cluster_b128.js && node gen_b128.js && node md_b128.js`（全程只读 workshop，零仓库写入）。
- 路A 独立复验示例（numpy 口径）：`python3 -c "import numpy as np,glob;hs=[np.frombuffer(open(f,'rb').read(),dtype='<f8') for f in sorted(glob.glob('/tmp/v60/hm_*.bin')+glob.glob('/tmp/v60/sweep/hm_*.bin'))];print(len(hs), max(h.max() for h in hs))"`（本批 PROPOSE=0 无 claim 窗体可切片，示例仅证 38-bin 全量可读且与产料同 glob；有提案批的逐 claim 切片口径照抄 b127 §5）。
- 路C 独立复验：`node workshop/tools/xrefs.js <逐窗逻辑址>`（输出为全平面逻辑址，须按站点自 bank 解析 phys 再判——b113 §6 口径）；real 集=blocks.json LEN 走步。
- 路B 独立第三方复验：`python3 /tmp/v60/b128_material/check_laneB_b128.py`（不复用产料代码，span 正则含大写 hex）；另等价 grep equivalence-debt.txt phys$ 行 + final_debt.js 同一位图口径。
- 台账联动预期：本批提案 0 窗，final_debt.js 判据 498 → 498（零入账预期：判据不动，残余分诊与 b127 §3/§4 一一对应）。
