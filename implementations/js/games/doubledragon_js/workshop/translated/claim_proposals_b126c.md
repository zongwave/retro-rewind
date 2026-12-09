# b126c 静态批（2026-12-06，5 冷簇裁决；主会话入账批）

**结论：4 簇 STATIC-DATA 入账（7 块/窗字节 67+66+43 包络+31；终局判据 575→567）；1 簇 DROP——b13 $1BBAC 判为 code island（已证例程 boss_meter_8c5b 的未证被调体），不入静态账，移交例程批吸收。热点簇 b6 $DE8F 的"b14/b15 窗镜像副本"假说被逐字节比对否证。**

## 0. 输入与口径
- 簇定义 = `tools/final_debt.js` 冷清单（575 块，/tmp/final_debt_cold.txt）按 bank 分组、相邻头距 ≤16B 聚簇 → 恰 5 簇（复算 `node /tmp/v60/b126c/clusters.js`）。
- 六路终审 = A hist / B 入口(JSR-JMPabs+JMPind+向量) / C 分支 / D 形态 / E 台账+span 碰撞 / F abs 读点；另加 G 跨 bank 镜像专项（本批优先项，b6 假说）。
- 热图 34-bin：/tmp/v60/hm_*.bin 23 个 + /tmp/v60/sweep/hm_*.bin 11 个（与 final_debt.js 同源）。
- 脚本：/tmp/v60/b126c/analyze_b126c.js（v1 宽枚举）与 analyze2_b126c.js（终审口径 v2，下文数字皆出 v2）；产料 md /tmp/v60/b126c/material.md。
- v2 三处机器口径修正：① JMP-ind 指针址 <$8000 属 RAM/I/O 不计 ROM 指针（v1 的 22 条假命中消除，全 PRG 有效 JMPind 站点 118）；② JSR/JMP/分支命中按站点自槽解析——执行中的取指站点钉死其窗类=其 bank，同窗类跨 bank 命中=镜像巧合不计入口（沿 b117/b123 先例）；③ 热跨类命中经验否证——站点热而目标字节全 bin=0 ⇒ 执行时刻槽位非本簇 bank。
- 嵌套头口径：$dece∈$de8f 块体、$3bba∈$3baf 块体、$17cc0∈$17cb2 块体——块账照 static_audit 逐块记，字节不双计；b1 窗取包络 $3BAA-$3BD4（含 3B 同族 gap `32 33 30`）。
- 复位/NMI/IRQ 向量 $FF85/$FF60/$EC34：5 簇均 0 命中。
- **热入口槽映射快照（b122/b119 先例通道）**：/tmp/v60/b126c/probe_b126c.js 在 10 带（play1/script/fuzz/long/fuzz_long/advL2/advL3/advL4/2p/wall4_prefix）复放中钩 physOf，记录目标 log 窗被取指时刻的槽 bank 集合；`PROBE_RESULT` 行见文末。

## 1. b6 phys$0de8f — win$9E8F-$9ED1 — TBL 入账（并吸收嵌套冷头 $dece）
- 块：$de8f 67B/29 条（嵌套冷头 $dece 在内）。
- A：34-bin 窗内逐字节 Σ=0（34/34 全 0）。
- B：JSR/JMPabs 3151 站点 + JMPind 有效 118 + 向量 3 全展开 → HARD 0、同类槽 0、热/冷跨类 0。
- C：分支落窗 23 全同类槽（含本站点线性 artifact $dece→$9ea2）；跨类 0。
- D：uniq=42 ent=5.22b；形态=降序双字节记录族：前 32B 16 对 (hi,lo)，hi 步进 −8 分组递降（2c×2,24×3,1c×3,14×3,0c×3,04×2）——终审项2 ramp/坡道带同科；尾 `cd ce cf c0 c1 c2` 字形带+`00 00` 界。
- E：span 撞 0 / phys 行撞 0 / win-only 疑似 0。
- F：abs 读点 10 全冷（ADC $9E9E×9@b0/b1 等），b14/b15 站点 0。
- G：同偏移 15 bank 全等非零 top b8=3/67；**b14=0/67、b15=0/67**，±0x20 移位最优 6/67——"b14/b15 窗镜像"假说否证，b6 原生数据。
- 字节：`2c 04 2c f7 24 ff 24 07 24 f9 1c 01 1c 09 1c f7 14 ff 14 07 14 f8 0c 00 0c 08 0c f8 04 08 04 02 13 d0 9e bd 9e e3 9e 06 06 7d a0 74 a0 00 8d ec bd 82 85 dd 8b bf ad ae 9b cd ce cf c0 c1 c2 d0 d2 00 00`

## 2. b10 phys$15f5e — win$9F5E-$9F9F — TBL 入账
- 块：$15f5e 66B/29 条。
- A：34/34 全 0。
- B：宽命中 9 = 同类槽 8 + 热跨类 1，全部排除：
  - 同类槽 8：JSR$9F98@{$8cd0,$8f24,$9148}、JSR$9F7E@{$9ed5,$9edc}、JSR$9F64@{$9ed9,$9ee0}（皆 b4 已证 span，站点自槽=b4）+ JSR$9F98@$a387(b5，见下)。gen 侧 L9F64/L9F7E/L9F98(phys$09F64…)=b4 已译活码（`B9 A4 00`/`B9 89 00`/`D6 55`）与 b10 字节（`06 a6 80…`）完全不同。
  - 热跨类 1：JSR$9F98@$a387(b5 statesvc span，热)——b4 侧目标热计数 phys$9F64=811170/$9F7E=671276/$9F98=392948，b10 侧 $15F64/$15F7E/$15F98=0/0/0 ⇒ 执行时刻 $8000 槽恒非 b10。
- C：分支落窗 21 全同类槽；跨类 0。
- D：uniq=32 ent=4.71b；短母题编码流 `9f d1 c8 9f 06`×2、`03 51 53 06`×2（脚本/命令编码族形，落终审项2 结构化带 4.6-5.5）。
- E：0 撞 / 0 撞 / 0 疑似。
- F：abs 读点 9 全冷。G：无镜像源。
- 字节：`56 03 5b 5d 66 67 06 a6 80 66 03 6d 6e 6d 6b 67 66 d2 d8 09 c7 c8 d1 c8 9f d1 c8 9f 06 4c 03 51 53 06 5b 98 80 58 03 51 53 06 56 58 ce 02 7a 9f d1 c8 9f 06 4f 03 c9 8f 80 06 4f 4e 18 c9 06 4c 03 c9`

## 3. b1 phys$03baa — win$BBAA-$BBD4（包络 43B）— R2-PERIODIC 入账
- 块：$3baa 2B + $3baf 38B（$3bba 2B 嵌套其内）+ 3B gap `32 33 30`（hot=false 全 bin，同 ASCII 族）。
- A：34/34 全 0（含 gap）。
- B：同类槽 0、热跨类 0；冷跨类 1：JSR$BBAC@$18cb9(b12 scriptcmd boss_meter_8c5b span，冷)——按 b1 解释落 gap 数据字节 $3bac（非指令首址），真实归属=b13（§5）⇒ 对 b1 非入口。JMPind 唯一有效命中 JMPind@$1a9c 指针(b7 槽)=$bbba：指针址冷+站点冷+b7 槽与 b1 无证据关联 → 字节位样。
- C：同类 6（本 bank artifact）；跨类 0。
- D：uniq=6 ent=2.55b；`30 31 32 33`"0123"×6 + `8d 8e`×9——与已账 LBD54-1 STR ASCII 数字带同字母同形、b117 TBL-0D76/0D8E 字母族同科。
- E：span 0 / phys 0 / win-only 疑似 1{VG9BC@win$b9bc}——该行真身实证 b9（划块 0x139bc，L93F2/L9471 winany 别名注先例）→ 类别名歧义非实撞，行内注避让。
- F：abs 读点 4 全冷。G：无镜像。
- 字节：`30 31 32 33 ×6` + `8d 8e 8d 8e 8d 8e 8d 8e 8d 8e 8d 8e 8d 8e 8d 8e 8d 8e 8d`

## 4. b11 phys$17cb2 — win$BCB2-$BCD0 — REC 入账（b107 存疑旗经终审项2 解除）
- 块：$17cb2 31B/14 条（$17cc0 17B/7 条嵌套其内，字节不双计）。
- A：34/34 全 0。
- B：宽命中 4 全为 b13 自槽：JMP$BCC9@{$1bc0d,$1bc2e,$1bd18,$1bd3e}→phys$1BCC9=已证热例程 scenemode xy_restore_bcc9；本 bank 自引用 0、跨类 0。JMPind 0；向量 0。
- C：分支落窗 14 全同类槽；跨类 0。
- D：uniq=16 ent=3.68b；记录流 `01 c5 ff 01 c1 ff c5 ff 01 ce`——终审项2 结案文档定性"记录三人流 ce <k↑> <lo> <hi>"族成员，同文明示结构段窗划账并入静态批（d930/d0b6 已循此经 b123 入账），本簇为该授权顺延。
- E：0/0/疑似 1{VG9BC 别名注同 §3}。台账专项：equivalence-debt.txt:2464 b107"高熵簇…17cb2 存疑不划"旗——挂起依据（疑压缩）已被 final_review_item2_entropy4.md 三重证据数值定性推翻，解禁入账。
- F：abs 读点 6 全冷。G：无镜像（b14=0/31、b15=0/31）。
- 字节：`8a c4 78 48 c1 01 01 c1 ff 01 ce 14 b6 bc c1 01 c5 ff 01 c1 ff c5 ff 01 ce 19 c0 bc cd a6 8a`

## 5. b13 phys$1bbac — win$BBAC-$BBDD — **DROP（code island，不入静态账）**
- 六路中 B/C 不通过：冷跨类 JSR$BBAC@$18cb9 即真实入口——宿主=已证例程 scriptcmd boss_meter_8c5b（span [18c5b,18ce4)，doc 明载"未到位→JSR 未证 $BBAC"）；按 b13 解释目标=$1BBAC 指令首址（`98 TYA` 压栈现场序），callee 内 `LDA $BBA4,y`（紧邻前 8B 表，被已证 pace_sched_tail_bb4f 读取）与尾 `JMP $BCC9`→已证热例程 xy_restore_bcc9 全部 b13 自洽。
- C 落窗 9 条含本体内部分支（$1bbc2→$BBCA、$1bbce/$1bbc8→$BBD2 皆指令首址）；D 形态=教科书代码（TYA/PHA/TXA/PHA 现场保存 + $0422 派发 + $039A 计数环）；本体恰夹在已证 span [1bb4f,1bba4) 与 [1bbf2,1bc14) 之间。
- hist=0 仅因 boss 计量未到位路径未跑（四带 0 观测），与"静态数据无执行"判据本质不同。
- 处置：移交例程批按 b126b 岛吸收先例扩 span $1BBAC-$1BBF2（含 $1bbe8 冷成员与两处 gap 指令字节）；其 5(+1) 块保留在冷清单直至转正。

## 6. 台账
- 判据复算：入账前 `tools/final_debt.js` = 575（本轮现算复核）；入账后 = 567（覆盖 8 冷块=7 入账块+嵌套冷头 $dece 随 $de8f span 吸收）。
- 逐块行 7 行（见 equivalence-debt.txt 一百二十六 c 批区块）；DEBT REMAINING 尾行数不动（b68 政策：活码不抵 STATIC-DATA 口径）。
