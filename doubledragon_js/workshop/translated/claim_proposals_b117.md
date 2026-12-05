# b117 静态批产料（2026-12-05，b117 子任务；不改仓库/不 commit）

**结论预览：48 窗 · 48 块 · 916 账本字节 · 408 条(ins)（全部单块窗 K=1）；与已划账（含 b113 60 窗、b114 55 窗）三重零重叠；33-bin 热图窗内全 0；HARD 硬入口 0；宽命中 42 次全部按机器规则判巧合（odd-target×19 + site-in-b117×3 + bank0-head-vectorband×7 + site-claimed×4 + dup-word-run×3 + rep-byte-artifact×6）；跨 bank 同逻辑址镜像巧合 41 次/15 窗（不计入口）。生成器 /tmp/v60/b117/gen117.js 任一证据不过即 throw；独立复验 /tmp/v60/b117/verify_indep_b117.py 全绿。**

## 0. 输入与口径
- 欠账快照：`workshop/translated/static_audit.json`（cold 1258 + data 324，快照未对账本去重）；claims117.js 以 equivalence-debt.txt 全部 STATIC-DATA 行（phys/win-only/块引用）+ b113/b114 两 md 块清单**字节级** + idiom/*.js proven spans 建去重位图后，候选 442 块。
- 热图：33 bin = /tmp/v60/hm_*.bin 22 个 + /tmp/v60/sweep/hm_*.bin 11 个（Float64Array 131072），窗内逐字节全 0 为硬条件；33-bin 下候选 442/442 全存活（无热淘汰）。
- 入口四通道全展开：JSR/JMP abs 同 8K-bank 解析字节站点 3151（gen 反汇编注释交叉 1707 站点）+ FAR 桥 3 + 复位/NMI/IRQ 向量 3 + JMPITBL 伪跳表 583 runs/3698 落点。**HARD=gen 指令边界 JSR/JMP abs（同 bank）落窗**；其余命中按机器规则判巧合：odd-target(奇落点)/bank0-head-vectorband($0-$200 指针带，已入账 TBL-005A/8A/FC/362/396+00C2 同类)/site-claimed/site-proven/site-in-b117/site-in-audit-data(站点自身为数据区，b110/b114 先例)/rep-byte-artifact(同字节游程≥4 内伪指针字)/dup-word-run(伪表流重复字⇒字形图案)/site-datarun。不能归类者直接弃窗。
- phys→log：ph≥0x1C000→ph−0x10000；否则 bank=ph>>13，偶 bank→0x8000+(ph&0x1FFF)，奇 bank→0xA000+(ph&0x1FFF)。win$ 严格=logOf(phys)，同批 48 窗 win$ 互异（自撞检测器实际淘汰 1 窗，见 §4-H）。
- 勿入区：b107 四簇 d930/1ed/d0b6/17cb2、§终审项旧批 28 行（窗口 [phys,phys+NB) 逐字节断言）、FCE1spin/bank6 乱析区/b2-56xx/D90E/b93f 等照旧；**TBL-7E7A 勿入区已解除**（claims117 头注 A），本批未取该窗。
- 多块簇口径：mine117 对 82 个 ≥2 块簇做过 0-entry 筛选（clean 29 簇/65 块/33 条），其成员全部为 b114 点名拒/死码族/微碎片（§4），故本批**全部取单块窗**（任务优先单块），无多块窗即无尾块盲区。

## 1. 逐窗证据（48 窗，phys 升序；与 ledger_lines.txt 行序一致）

### W1 STATIC-DATA TBL-0280 R3-POINTER phys$00280 win$8280 11B 1块
- 块清单: phys$00280 11B/5条
- ledger 锚点: `grep -En '"phys": ?"\$280"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 3 次全部判巧合：281 JMPITBL@phys$768(b0 n=10) site@768 [odd-target: 落点 $8281 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；281 JMPITBL@phys$772(b0 n=10) site@772 [odd-target: 落点 $8281 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；281 JMPITBL@phys$a58(b0 n=6) site@a58 [odd-target: 落点 $8281 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `5d a6 d5 a6 0f a7 6b a7 4d 90 4d`
- 模式: uniq=8/11 top: 4d×2 a6×2 a7×2；最长同字节游程 `5d`×1
- 归类: R3-POINTER —— `xx a6`/`xx a7` 指针组（高字节 a6/a7 固定、低字节 $21/$23/$25 递增）+ 尾 `4d 90`（bank0 $82xx 头部向量带旁侧，与已入账 TBL-005A/008A 指针流同区同构）

### W2 STATIC-DATA TBL-0320 R2-PERIODIC phys$00320 win$8320 5B 1块
- 块清单: phys$00320 5B/2条
- ledger 锚点: `grep -En '"phys": ?"\$320"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `4d 90 4d 90 4d`
- 模式: uniq=2/5 top: 4d×3 90×2；最长同字节游程 `4d`×1
- 归类: R2-PERIODIC —— `4d 90` 周期对×2 + `4d` 收尾（bank0；5B 记录对最小周期证据）

### W3 STATIC-DATA TBL-0578 R3-POINTER phys$00578 win$8578 9B 1块
- 块清单: phys$00578 9B/3条
- ledger 锚点: `grep -En '"phys": ?"\$578"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `39 bd 21 bd 09 bd af bc 8f`
- 模式: uniq=7/9 top: bd×3 09×1 21×1；最长同字节游程 `39`×1
- 归类: R3-POINTER —— BE 指针等步三元组 $bd39→$bd21→$bd09（步进 −$18，同 bank 落点，值域 $bd00-$bdff 窗类；bank0）

### W4 STATIC-DATA TBL-07CE TBL phys$007ce win$87ce 41B 1块
- 块清单: phys$007ce 41B/21条
- ledger 锚点: `grep -En '"phys": ?"\$7ce"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 2 次全部判巧合：7ce JMPITBL@phys$d7c(b0 n=4) site@d7c [site-in-b117: site@phys$d7c 在本批数据窗内]；7de JMPITBL@phys$1b0(b0 n=14) site@1b0 [bank0-head-vectorband: site@phys$1b0 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]；跨 bank 同逻辑址镜像巧合 6 次（不计入口）
- 字节: `6d 9e 66 9e 9e 9e 9e 9e 66 9e 9e 9e 9e 9e 66 7d 7d 7d 66 9e 9e 9e 97 98 98 98 98 98 98 98 98 aa 9e 6d 5e 5f c1  ce c3 00 00`
- 模式: uniq=13/41 top: 9e×15 98×8 66×4；最长同字节游程 `98`×8
- 归类: TBL —— `9e`×15 + `98`×8 双高频游程 + `9d`×3 掩码带（bank0；uniq=8/41 低熵图形掩码）

### W5 STATIC-DATA TBL-0D23 TBL phys$00d23 win$8d23 43B 1块
- 块清单: phys$00d23 43B/15条
- ledger 锚点: `grep -En '"phys": ?"\$d23"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 2 次全部判巧合：d23 JMPITBL@phys$2c(b0 n=18) site@2c [odd-target: 落点 $8d23 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；d2d JMPITBL@phys$68(b0 n=14) site@68 [odd-target: 落点 $8d2d 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `8d 8d 8d 8d 8d 6e 6f ff ff ff ff ff ff ff ff ff ff ff ff 8c 8d 8d 8d 8d 8d 8d 8d 6e 6f ff ff ff ff ff ff ff ff  ff ff ff ff ff 32`
- 模式: uniq=6/43 top: ff×25 8d×12 6e×2；最长同字节游程 `ff`×13
- 归类: TBL —— `ff`×25 + `8d`×12 双游程 + 00 界（bank0 $8d23；uniq=5/43）

### W6 STATIC-DATA TBL-0D76 TBL phys$00d76 win$8d76 16B 1块
- 块清单: phys$00d76 16B/8条
- ledger 锚点: `grep -En '"phys": ?"\$d76"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：d81 JMPITBL@phys$158(b0 n=3) site@158 [odd-target: 落点 $8d81 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `39 5d 85 a6 86 ce ce 87 a8 85 5d 85 84 84 84 00`
- 模式: uniq=10/16 top: 84×3 85×3 5d×2；最长同字节游程 `84`×3
- 归类: TBL —— `39 5d 85` 字母组 + `ce` + `84`×3 + `00` 闭包（bank0；与 b113 TBL-0D51 头带字母族毗邻互证）

### W7 STATIC-DATA TBL-0D8E TBL phys$00d8e win$8d8e 37B 1块
- 块清单: phys$00d8e 37B/16条
- ledger 锚点: `grep -En '"phys": ?"\$d8e"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：d9f JMPITBL@phys$fa(b0 n=6) site@fa [odd-target: 落点 $8d9f 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 1 次（不计入口）
- 字节: `84 00 66 9e 9e 9e 9e 9e 9e 9e 9e a7 ce ff ce ff ce ff ff 46 46 ff ce 48 45 ff 46 ff 46 20 21 22 23 20 21 21 22`
- 模式: uniq=14/37 top: 9e×8 ff×7 46×4；最长同字节游程 `9e`×8
- 归类: TBL —— `9e`×8 + `ce`/`ff` 掩码 + `46` 字母组 + `20 21 22 23` 递增组（bank0；uniq=9/37）

### W8 STATIC-DATA TBL-1120 TBL phys$01120 win$9120 25B 1块
- 块清单: phys$01120 25B/9条
- ledger 锚点: `grep -En '"phys": ?"\$1120"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：1132 JMPITBL@phys$1ee(b0 n=14) site@1ee [bank0-head-vectorband: site@phys$1ee 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]
- 字节: `7d bb bc be 7d 7d bb bc be 7d 7d 0e 0f cf cf cf cf cf cf cf cf 2b 10 10 10`
- 模式: uniq=9/25 top: cf×8 7d×5 10×3；最长同字节游程 `cf`×8
- 归类: TBL —— `bb bc be` 三元组×2 + `cf`×8 + `0e 0f` 邻对（bank0；三元组重复+游程）

### W9 STATIC-DATA TBL-1253 TBL phys$01253 win$9253 34B 1块
- 块清单: phys$01253 34B/15条
- ledger 锚点: `grep -En '"phys": ?"\$1253"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：125d JMPITBL@phys$100(b0 n=6) site@100 [odd-target: 落点 $925d 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `1e 1e 1f cf cf cf cf cf cf cf cf ff 1a ff ff ff 1a cf 7a 7a 7a cf 10 11 11 11 13 10 11 11 13 00 90 ff`
- 模式: uniq=11/34 top: cf×10 11×5 ff×5；最长同字节游程 `cf`×8
- 归类: TBL —— `cf`×8 + `10 11` 递增对 + `ff` 界（bank0；字母+游程混合）

### W10 STATIC-DATA TBL-1B79 TBL phys$01b79 win$9b79 33B 1块
- 块清单: phys$01b79 33B/14条
- ledger 锚点: `grep -En '"phys": ?"\$1b79"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：1b94 JMPITBL@phys$1bc(b0 n=14) site@1bc [bank0-head-vectorband: site@phys$1bc 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]
- 字节: `6d 6d 6d 6d 6d 6d 6d 6c 00 0e 0f a7 b7 b8 b8 b8 b8 b9 ff ff ba 9e 9e 9e 9e 66 7d 7d 7d 66 7d 7d 7d`
- 模式: uniq=14/33 top: 6d×7 7d×6 9e×4；最长同字节游程 `6d`×7
- 归类: TBL —— `6d`/`7d`/`9e` 三字母掩码游程带（bank0 $9b79；uniq=7/33）

### W11 STATIC-DATA TBL-1C6D TBL phys$01c6d win$9c6d 36B 1块
- 块清单: phys$01c6d 36B/12条
- ledger 锚点: `grep -En '"phys": ?"\$1c6d"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：1c84 JMPITBL@phys$18a(b0 n=22) site@18a [bank0-head-vectorband: site@phys$18a 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]
- 字节: `3e 3f 3e 3e 3e 3e 3e 3f 3e 5e 5f 6c 6d 9e 9e 0e 0f 2d 2e 2e 2e 2e 2e bc be 6d 6d 6d bb bc be 6d 6d 6c 00 0e`
- 模式: uniq=15/36 top: 3e×7 6d×6 2e×5；最长同字节游程 `3e`×5
- 归类: TBL —— `3e`×7 + `6d`×6 + `2e`×5 游程组（bank0 $9c6d；uniq=6/36 低熵）

### W12 STATIC-DATA FILL-1CB2 R1-FILL phys$01cb2 win$9cb2 26B 1块
- 块清单: phys$01cb2 26B/11条
- ledger 锚点: `grep -En '"phys": ?"\$1cb2"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：1cbc JMPITBL@phys$102(b0 n=6) site@102 [bank0-head-vectorband: site@phys$102 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]
- 字节: `2e 2e 2f cf cf cf cf cf cf cf cf 7a 7a 7a ff 1a 1a cf cf cf cf cf 20 21 21 22`
- 模式: uniq=9/26 top: cf×13 7a×3 1a×2；最长同字节游程 `cf`×8
- 归类: R1-FILL —— `cf`×13 主游程 + `6c` 组（bank0 $9cb2；R1 填充游程族）

### W13 STATIC-DATA TBL-1E00 TBL phys$01e00 win$9e00 49B 1块
- 块清单: phys$01e00 49B/20条
- ledger 锚点: `grep -En '"phys": ?"\$1e00"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 2 次全部判巧合：1e0c JMPITBL@phys$a2(b0 n=40) site@a2 [bank0-head-vectorband: site@phys$a2 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]；1e28 JMPITBL@phys$130(b0 n=13) site@130 [bank0-head-vectorband: site@phys$130 属 bank0 头部指针流带($0-$200)，已入账 TBL-005A/8A/FC/362/396+00C2 同类指针流]
- 字节: `9a b4 b5 b5 b6 99 a9 a9 9a cf cb ff ff ff ff ff ff c4 ce ce ce 51 ce ce ce ce ce ce ce ce ce ce ce ce ce ce ce  ce c6 ff ff ff ff ff 06 07 08 b0 cf`
- 模式: uniq=17/49 top: ce×19 ff×11 9a×2；最长同字节游程 `ce`×16
- 归类: TBL —— `ce`×14 + `ff` 游程 + 混合掩码（bank0 $9e00；uniq=9/49）

### W14 STATIC-DATA TBL-270F R2-PERIODIC phys$0270f win$a70f 19B 1块
- 块清单: phys$0270f 19B/10条
- ledger 锚点: `grep -En '"phys": ?"\$270f"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：270f JMPITBL@phys$27dc(b0 n=15) site@27dc [odd-target: 落点 $a70f 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 1 次（不计入口）
- 字节: `06 16 29 2a 13 07 06 16 29 2a 13 07 06 07 06 07 06 16 00`
- 模式: uniq=7/19 top: 06×5 07×4 16×3；最长同字节游程 `06`×1
- 归类: R2-PERIODIC —— 母题 `06 16 29 2a 13 07`×2 字面重复 + `06 07` 交替尾（bank1 $a70f；周期硬证据×2）

### W15 STATIC-DATA FILL-2AA5 R1-FILL phys$02aa5 win$aaa5 5B 1块
- 块清单: phys$02aa5 5B/5条
- ledger 锚点: `grep -En '"phys": ?"\$2aa5"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `aa aa aa aa aa`
- 模式: uniq=1/5 top: aa×5；最长同字节游程 `aa`×5
- 归类: R1-FILL —— `aa`×5 单字节游程（bank1 $aaa5；R1 填充族，与 30A6 aa/55 掩码同字母）

### W16 STATIC-DATA TBL-2B78 REC phys$02b78 win$ab78 5B 1块
- 块清单: phys$02b78 5B/3条
- ledger 锚点: `grep -En '"phys": ?"\$2b78"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `85 84 84 84 00`
- 模式: uniq=3/5 top: 84×3 00×1 85×1；最长同字节游程 `84`×3
- 归类: REC —— `85 84 84 84 00` 头+游程+闭包 5B 记录（bank1 $ab78；紧邻已入账 TBL-2CFF 掩码带同区）

### W17 STATIC-DATA TBL-2CAD TBL phys$02cad win$acad 57B 1块
- 块清单: phys$02cad 57B/26条
- ledger 锚点: `grep -En '"phys": ?"\$2cad"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 4 次全部判巧合：2cad JMPITBL@phys$273e(b0 n=6) site@273e [odd-target: 落点 $acad 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；2cad JMPITBL@phys$2742(b0 n=6) site@2742 [odd-target: 落点 $acad 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；2cad JMPITBL@phys$31a4(b0 n=4) site@31a4 [odd-target: 落点 $acad 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；2cad JMPITBL@phys$31a8(b0 n=4) site@31a8 [odd-target: 落点 $acad 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 1 次（不计入口）
- 字节: `a6 76 88 88 77 a8 85 5d 85 96 98 98 97 49 a1 a1 a1 a1 a2 1c 7b 7b 7b 7b 1c 8e 8f 8f 8f 8f 8f 8f 8f 8f 8f 8e 8e  8f 8f 8f 8f ae ae ae ae ae af 05 05 05 05 05 05 05 05 05 05`
- 模式: uniq=20/57 top: 8f×13 05×10 ae×5；最长同字节游程 `05`×10
- 归类: TBL —— `8f`×13 + `05`×10 双高频 + 掩码带（bank1 $acad；uniq=8/57；紧邻已入账 TBL-2CFF，同族字母互证）

### W18 STATIC-DATA FILL-2F37 R1-FILL phys$02f37 win$af37 7B 1块
- 块清单: phys$02f37 7B/3条
- ledger 锚点: `grep -En '"phys": ?"\$2f37"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `ce ce ce ce c5 00 00`
- 模式: uniq=3/7 top: ce×4 00×2 c5×1；最长同字节游程 `ce`×4
- 归类: R1-FILL —— `ce`×4 + `00`×2 游程 + 邻对头（bank1 $af37；R1 游程族）

### W19 STATIC-DATA TBL-30A6 TBL phys$030a6 win$b0a6 60B 1块
- 块清单: phys$030a6 60B/31条
- ledger 锚点: `grep -En '"phys": ?"\$30a6"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 2 次全部判巧合：30b7 JMPITBL@phys$3c90(b0 n=7) site@3c90 [odd-target: 落点 $b0b7 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；30b7 JMPITBL@phys$3ca8(b0 n=8) site@3ca8 [odd-target: 落点 $b0b7 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 3 次（不计入口）
- 字节: `aa aa 55 55 55 dd ff aa aa aa 5f df 55 dd ff aa aa aa a5 ed a5 fd ff aa aa aa aa fe aa bb ff aa aa aa 5a 5b 95  a9 df aa aa aa 05 09 09 06 09 0a 0a 0a 4b 4c 4b 5d 5d 5d 4b 4c 5d 4c`
- 模式: uniq=22/60 top: aa×19 55×4 5d×4；最长同字节游程 `aa`×4
- 归类: TBL —— `aa`×19 + `55`×4 像素掩码（aa/55 互补位样）+ 00 界（bank1 $b0a6；图形掩码字母族）

### W20 STATIC-DATA TBL-30FF TBL phys$030ff win$b0ff 12B 1块
- 块清单: phys$030ff 12B/4条
- ledger 锚点: `grep -En '"phys": ?"\$30ff"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `6e 6d 4c 4f ce 4f ce 5d 4b 4c 00 a9`
- 模式: uniq=9/12 top: 4c×2 4f×2 ce×2；最长同字节游程 `6e`×1
- 归类: TBL —— `4c 4f 4b` tile 字母 + `ce` 闭包（bank1 $b0ff；tile-id 字母族）

### W21 STATIC-DATA TBL-41A0 TBL phys$041a0 win$81a0 4B 1块
- 块清单: phys$041a0 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$41a0"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `e0 e1 f0 f1`
- 模式: uniq=4/4 top: e0×1 e1×1 f0×1；最长同字节游程 `e0`×1
- 归类: TBL —— tile 邻 id 对 `e0 e1 f0 f1`（bank2 $c1a0；b114 TBL-EC70 tile 邻 id 对族跨 bank 互证）

### W22 STATIC-DATA TBL-5F35 TBL phys$05f35 win$9f35 6B 1块
- 块清单: phys$05f35 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$5f35"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `26 30 31 32 b0 b1`
- 模式: uniq=6/6 top: 26×1 30×1 31×1；最长同字节游程 `26`×1
- 归类: TBL —— `30 31 32` 递增字母 + `b0 b1` 邻对（bank2 $df35；tile-id 字母族）

### W23 STATIC-DATA REC-5FA0 REC phys$05fa0 win$9fa0 5B 1块
- 块清单: phys$05fa0 5B/3条
- ledger 锚点: `grep -En '"phys": ?"\$5fa0"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `11 12 11 22 00`
- 模式: uniq=4/5 top: 11×2 00×1 12×1；最长同字节游程 `11`×1
- 归类: REC —— `11 12 11 22 00` 对称记录 5B（bank2 $dfa0；同区 5F35 字母族毗邻互证）

### W24 STATIC-DATA TBL-61A0 TBL phys$061a0 win$a1a0 35B 1块
- 块清单: phys$061a0 35B/17条
- ledger 锚点: `grep -En '"phys": ?"\$61a0"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 8 次全部判巧合：61a0 JMPITBL@phys$65c4(b1 n=3) site@65c4 [site-claimed: site@phys$65c4 在已划账区(phys)]；61a0 JMPITBL@phys$65c6(b1 n=3) site@65c6 [site-claimed: site@phys$65c6 在已划账区(phys)]；61a0 JMPITBL@phys$65e2(b1 n=3) site@65e2 [site-claimed: site@phys$65e2 在已划账区(phys)]；61a0 JMPITBL@phys$65e6(b1 n=3) site@65e6 [site-claimed: site@phys$65e6 在已划账区(phys)]；61a0 JMPITBL@phys$6c50(b1 n=4) site@6c50 [dup-word-run: 跳表流 n4 仅 3 不同值(重复字⇒字形图案非转移表): a1a0,b1b0,a1a0,a4b0]；61a0 JMPITBL@phys$6c54(b1 n=4) site@6c54 [dup-word-run: 跳表流 n4 仅 3 不同值(重复字⇒字形图案非转移表): a1a0,b1b0,a1a0,a4b0]；61a0 JMPITBL@phys$6ce8(b1 n=3) site@6ce8 [dup-word-run: 跳表流 n3 仅 2 不同值(重复字⇒字形图案非转移表): bfbe,a1a0,bfbe]；61b1 JMPITBL@phys$6c1e(b1 n=4) site@6c1e [odd-target: 落点 $a1b1 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 2 次（不计入口）
- 字节: `49 58 58 58 59 00 00 2f ce ce ce ce ce ce ce ce 2a 3a 29 2f 81 71 26 54 54 54 0f 1e 12 b3 b2 ff 14 15 12`
- 模式: uniq=21/35 top: ce×8 54×3 58×3；最长同字节游程 `ce`×8
- 归类: TBL —— `58`×4 + `ce`×8 + `54`×3 掩码 + tile 字母混合（bank3 $a1a0；uniq=12/35）

### W25 STATIC-DATA TBL-694D TBL phys$0694d win$a94d 16B 1块
- 块清单: phys$0694d 16B/7条
- ledger 锚点: `grep -En '"phys": ?"\$694d"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：694d JMP$a94d@phys$7528 site@7528 [odd-target: 落点 $a94d 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `ce ce ce ce ce ce ce 46 47 48 49 bd 1e 09 00 00`
- 模式: uniq=9/16 top: ce×7 00×2 09×1；最长同字节游程 `ce`×7
- 归类: TBL —— `ce`×7 + `46 47 48 49` 递增字母组 + `1e 09 00` 尾（bank3 $a94d；字母递增+游程）

### W26 STATIC-DATA TBL-6ABB R2-PERIODIC phys$06abb win$aabb 62B 1块
- 块清单: phys$06abb 62B/21条
- ledger 锚点: `grep -En '"phys": ?"\$6abb"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：6abf JMPITBL@phys$66d6(b1 n=3) site@66d6 [odd-target: 落点 $aabf 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]；跨 bank 同逻辑址镜像巧合 4 次（不计入口）
- 字节: `ac ac ac ac ad 0e 0f 0c 0d 0e 0f 0c 0d 0e 0f 0c 0d bc ac ac ac ac ac ac ad 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f  0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0f 0e 0e 56 30 81`
- 模式: uniq=10/62 top: 0e×21 0f×19 ac×10；最长同字节游程 `ac`×6
- 归类: R2-PERIODIC —— `0e 0f` 交替×20 + `ac`×10（bank3 $aabb；交替周期硬证据）

### W27 STATIC-DATA TBL-6DAC R2-PERIODIC phys$06dac win$adac 25B 1块
- 块清单: phys$06dac 25B/9条
- ledger 锚点: `grep -En '"phys": ?"\$6dac"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 2 次全部判巧合：6dac JMPITBL@phys$6abe(b1 n=4) site@6abe [site-in-b117: site@phys$6abe 在本批数据窗内]；6dac JMPITBL@phys$6ad2(b1 n=4) site@6ad2 [site-in-b117: site@phys$6ad2 在本批数据窗内]；跨 bank 同逻辑址镜像巧合 4 次（不计入口）
- 字节: `2c 2d 2e 2f 2c 2d 2e 2f 2c 2d 2e 2f af af af af 2c 2d 2e 2f 00 be bf 00 00`
- 模式: uniq=8/25 top: 2c×4 2d×4 2e×4；最长同字节游程 `af`×4
- 归类: R2-PERIODIC —— `2c 2d 2e 2f` 四元组×4 字面重复（bank3 $adac；周期证据×4）

### W28 STATIC-DATA TBL-6EAE R2-PERIODIC phys$06eae win$aeae 27B 1块
- 块清单: phys$06eae 27B/11条
- ledger 锚点: `grep -En '"phys": ?"\$6eae"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 6 次全部判巧合：6eae JMPITBL@phys$6b08(b1 n=4) site@6b08 [rep-byte-artifact: site 落 `ae`×8 同字节游程 → 游程内伪指针字]；6eae JMPITBL@phys$6b0a(b1 n=4) site@6b0a [rep-byte-artifact: site 落 `ae`×8 同字节游程 → 游程内伪指针字]；6eae JMPITBL@phys$6b0c(b1 n=4) site@6b0c [rep-byte-artifact: site 落 `ae`×8 同字节游程 → 游程内伪指针字]；6eae JMPITBL@phys$6dc8(b1 n=3) site@6dc8 [rep-byte-artifact: site 落 `ae`×6 同字节游程 → 游程内伪指针字]；6eae JMPITBL@phys$6dca(b1 n=3) site@6dca [rep-byte-artifact: site 落 `ae`×6 同字节游程 → 游程内伪指针字]；6eae JMPITBL@phys$6dcc(b1 n=3) site@6dcc [rep-byte-artifact: site 落 `ae`×6 同字节游程 → 游程内伪指针字]；跨 bank 同逻辑址镜像巧合 1 次（不计入口）
- 字节: `3e 3f 3c 3d 18 19 1a 1b 3e 3f 3c 3d 20 21 22 23 3e 3f 3c 3d 3e 3f 3c 3d 60 61 62`
- 模式: uniq=15/27 top: 3c×4 3d×4 3e×4；最长同字节游程 `3e`×1
- 归类: R2-PERIODIC —— `3c-3f` 母题×3 + 递增组（bank3 phys$06eae；tile-id 母题复现；逻辑址与已入账 TBL-2EAE phys$02eae/bank1 同名异 bank，勘正注记）

### W29 STATIC-DATA TBL-C154 R3-POINTER phys$0c154 win$8154 15B 1块
- 块清单: phys$0c154 15B/7条
- ledger 锚点: `grep -En '"phys": ?"\$c154"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `76 a2 73 a1 e9 a0 fd a1 b8 a1 62 9f af 9f 62`
- 模式: uniq=11/15 top: a1×3 62×2 9f×2；最长同字节游程 `76`×1
- 归类: R3-POINTER —— BE 指针降序流 $a276→…→$9faf（8 指针段内严格降序，值域 $9fxx-$a2xx 窗类；bank6 $8154；b113 TBL-C030 升序指针族同构）

### W30 STATIC-DATA TBL-C3C1 R2-PERIODIC phys$0c3c1 win$83c1 11B 1块
- 块清单: phys$0c3c1 11B/6条
- ledger 锚点: `grep -En '"phys": ?"\$c3c1"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 2 次（不计入口）
- 字节: `84 a3 a4 93 94 85 86 03 03 00 00`
- 模式: uniq=9/11 top: 00×2 03×2 84×1；最长同字节游程 `03`×2
- 归类: R2-PERIODIC —— `a3 a4`/`93 94`/`85 86` 对流对 + `00` 界（bank6 $83c1；邻对母题复现）

### W31 STATIC-DATA TBL-D5FA TBL phys$0d5fa win$95fa 8B 1块
- 块清单: phys$0d5fa 8B/4条
- ledger 锚点: `grep -En '"phys": ?"\$d5fa"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0；宽命中 1 次全部判巧合：d5ff JMPITBL@phys$c26e(b3 n=32) site@c26e [odd-target: 落点 $95ff 奇址（JSR/JMP abs 目标须为指令首址）→ 字节位样]
- 字节: `09 96 2d 96 00 06 06 00`
- 模式: uniq=5/8 top: 00×2 06×2 96×2；最长同字节游程 `06`×2
- 归类: TBL —— `00`/`06`/`96` 邻对游程（bank6 $95fa；uniq=4/8 低熵）

### W32 STATIC-DATA TBL-DDA0 TBL phys$0dda0 win$9da0 6B 1块
- 块清单: phys$0dda0 6B/2条
- ledger 锚点: `grep -En '"phys": ?"\$dda0"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `9d a6 9d bc 9d 00`
- 模式: uniq=4/6 top: 9d×3 00×1 a6×1；最长同字节游程 `9d`×1
- 归类: TBL —— `9d`×3 等距分隔 + `00` 界记录组（bank6 $9da0）

### W33 STATIC-DATA TBL-E278 R3-POINTER phys$0e278 win$a278 9B 1块
- 块清单: phys$0e278 9B/4条
- ledger 锚点: `grep -En '"phys": ?"\$e278"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 1 次（不计入口）
- 字节: `8d a2 82 a2 98 a2 05 30 a3`
- 模式: uniq=7/9 top: a2×3 05×1 30×1；最长同字节游程 `8d`×1
- 归类: R3-POINTER —— `xx a2` 指针三元组（高字节固定 a2、低字节流，同 bank 值域；bank7 $a278；与 c154 指针族同构）

### W34 STATIC-DATA TBL-F0DD TBL phys$0f0dd win$b0dd 4B 1块
- 块清单: phys$0f0dd 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$f0dd"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `e0 e1 f0 f1`
- 模式: uniq=4/4 top: e0×1 e1×1 f0×1；最长同字节游程 `e0`×1
- 归类: TBL —— tile 邻 id 对 `e0 e1 f0 f1`——与已选 bank2 TBL-41A0 逐字节同串跨 bank 互证（bank7 $b0dd；b114 TBL-EC70 同族）

### W35 STATIC-DATA TBL-F338 TBL phys$0f338 win$b338 22B 1块
- 块清单: phys$0f338 22B/11条
- ledger 锚点: `grep -En '"phys": ?"\$f338"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 6 次（不计入口）
- 字节: `86 8a 8b 86 96 b6 d3 b6 96 a6 c6 e5 c6 a6 d6 f5 d6 d5 f4 d5 d0 d0`
- 模式: uniq=14/22 top: 86×2 96×2 a6×2；最长同字节游程 `d0`×2
- 归类: TBL —— `86/96/a6/b6/c6/d6` +0x10 ramp 字母流 + `00` 界（bank7 $b338；ramp 族，b113 TBL-16195 同法）

### W36 STATIC-DATA REC-1194D REC phys$1194d win$994d 6B 1块
- 块清单: phys$1194d 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$1194d"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 3 次（不计入口）
- 字节: `01 0a 7f 03 e0 00`
- 模式: uniq=6/6 top: 00×1 01×1 03×1；最长同字节游程 `01`×1
- 归类: REC —— `01 0a 7f 03 e0 00`——b113 $7f 记录带同构六元组（bank8 $994d；$7f 定值字段+00 闭包）

### W37 STATIC-DATA REC-11A98 REC phys$11a98 win$9a98 6B 1块
- 块清单: phys$11a98 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$11a98"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `01 11 7f ff 00 00`
- 模式: uniq=5/6 top: 00×2 01×1 11×1；最长同字节游程 `00`×2
- 归类: REC —— `01 11 7f ff 00 00`——同族六元组（bank8 $9a98；字段位与 1194D 对齐）

### W38 STATIC-DATA REC-11DB4 REC phys$11db4 win$9db4 6B 1块
- 块清单: phys$11db4 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$11db4"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `01 03 7f 03 70 00`
- 模式: uniq=5/6 top: 03×2 00×1 01×1；最长同字节游程 `01`×1
- 归类: REC —— `01 03 7f 03 70 00`——同族六元组（bank8 $9db4；三例同构互证）

### W39 STATIC-DATA REC-14BF3 REC phys$14bf3 win$8bf3 8B 1块
- 块清单: phys$14bf3 8B/4条
- ledger 锚点: `grep -En '"phys": ?"\$14bf3"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `d5 8b 0f 00 de 8b 06 00`
- 模式: uniq=6/8 top: 00×2 8b×2 06×1；最长同字节游程 `d5`×1
- 归类: REC —— `$8bd5`/`$8bd5+09` 平行记录×2（指针+偏移对再现；banka $cbf3；平行记录周期证据）

### W40 STATIC-DATA REC-14D7C REC phys$14d7c win$8d7c 6B 1块
- 块清单: phys$14d7c 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$14d7c"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `71 b0 80 0c b0 80`
- 模式: uniq=4/6 top: 80×2 b0×2 0c×1；最长同字节游程 `71`×1
- 归类: REC —— `b0 80` $80b0 指针 + `0c` token（banka $cd7c；b114 $80XX 指针三元组族）

### W41 STATIC-DATA REC-14DC9 REC phys$14dc9 win$8dc9 9B 1块
- 块清单: phys$14dc9 9B/5条
- ledger 锚点: `grep -En '"phys": ?"\$14dc9"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `06 c9 c4 25 67 c9 64 03 62`
- 模式: uniq=8/9 top: c9×2 03×1 06×1；最长同字节游程 `06`×1
- 归类: REC —— `c9`/`06`/`03` token 流 9B（banka $cdc9；b113 §5-4 token 字母族）

### W42 STATIC-DATA TBL-15183 TBL phys$15183 win$9183 7B 1块
- 块清单: phys$15183 7B/3条
- ledger 锚点: `grep -En '"phys": ?"\$15183"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `41 41 c9 41 4c 4c 41`
- 模式: uniq=3/7 top: 41×4 4c×2 c9×1；最长同字节游程 `41`×2
- 归类: TBL —— `41`×4 + `4c`×2 + `c9` token（banka $d183；token 字母族）

### W43 STATIC-DATA REC-1538B REC phys$1538b win$938b 4B 1块
- 块清单: phys$1538b 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$1538b"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `18 6c 06 c9`
- 模式: uniq=4/4 top: 06×1 18×1 6c×1；最长同字节游程 `18`×1
- 归类: REC —— `18 6c 06 c9`——与已入账 REC-163BC `18 c9 06 c9` 同 token 字母表记录碎片（banka；跨窗字母表互证）

### W44 STATIC-DATA REC-167B6 REC phys$167b6 win$a7b6 19B 1块
- 块清单: phys$167b6 19B/10条
- ledger 锚点: `grep -En '"phys": ?"\$167b6"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `98 80 1e 58 06 5b 5b 5a 58 5a 5b 0c 5d 06 5a 5b 5d 06 60`
- 模式: uniq=10/19 top: 5b×4 06×3 5a×3；最长同字节游程 `5b`×2
- 归类: REC —— `98 80` $8098 指针 + `5a/5b` 字母流（bankb $e7b6；$80XX 指针+字母族）

### W45 STATIC-DATA TBL-16BB4 TBL phys$16bb4 win$abb4 32B 1块
- 块清单: phys$16bb4 32B/16条
- ledger 锚点: `grep -En '"phys": ?"\$16bb4"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `5d d0 a1 ab d3 d8 0c c7 b4 06 4c 58 03 4f 5b c9 4e 5a c9 4c 58 c9 4a 56 c9 06 4c 03 4c 4c 4c 58`
- 模式: uniq=20/32 top: 4c×6 c9×4 58×3；最长同字节游程 `4c`×3
- 归类: TBL —— c9/06/03 token 流 + `4c/58` 字母（bankb $ebb4 32B 本批较大窗；b113 §5-4 token 字母族主证据同构）

### W46 STATIC-DATA REC-16D92 REC phys$16d92 win$ad92 7B 1块
- 块清单: phys$16d92 7B/3条
- ledger 锚点: `grep -En '"phys": ?"\$16d92"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 2 次（不计入口）
- 字节: `69 6c 6b 06 6c 6b 03`
- 模式: uniq=5/7 top: 6b×2 6c×2 03×1；最长同字节游程 `69`×1
- 归类: REC —— `69 6c 6b 06 6c 6b 03` 回环母题（bankb $ed92；6c 6b 对×2 周期证据）

### W47 STATIC-DATA REC-16DB2 REC phys$16db2 win$adb2 16B 1块
- 块清单: phys$16db2 16B/8条
- ledger 锚点: `grep -En '"phys": ?"\$16db2"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）；跨 bank 同逻辑址镜像巧合 4 次（不计入口）
- 字节: `69 6b 09 6c 03 ab 80 06 6b 69 0c 68 6b 18 70 d0`
- 模式: uniq=13/16 top: 6b×3 69×2 03×1；最长同字节游程 `69`×1
- 归类: REC —— `ab 80` $80ab 指针 + c9/06 token 流（bankb phys$16db2；与 16D92 紧邻同区互证；逻辑址与已入账 FILL-1ADB2 phys$1adb2/bankd 同名异 bank，勘正注记）

### W48 STATIC-DATA TBL-1C9DE R2-PERIODIC phys$1c9de win$c9de 5B 1块
- 块清单: phys$1c9de 5B/3条
- ledger 锚点: `grep -En '"phys": ?"\$1c9de"' translated/static_audit.json`
- hist: 33/33 bin 窗内逐字节全 0（=/tmp/v60 hm_* 22 个 + sweep/hm_* 11 个，无一票否决例外）
- 入口: JSR/JMP abs 同 8K-bank 解析 3151 站点 + FAR 桥 3 + 向量 3 + JMPITBL 伪表 583 runs/3698 落点 全展开 → 窗内 HARD 硬入口 0（0 命中）
- 字节: `09 0a 0b 7c 00`
- 模式: uniq=5/5 top: 00×1 09×1 0a×1；最长同字节游程 `09`×1
- 归类: R2-PERIODIC —— `09 0a 0b` 递增三元组 + `7c 00` 闭包（bank14 $c9de；递增组+闭包记录）
## 2. 合计与分布
- bank 分布：b0×13 b1×7 b2×3 b3×5 b6×4 b7×3 b8×3 ba×5 bb×4 be×1（b0-b7=8K 槽 bank0-7 的 hex 标）
- 归类分布：R3-POINTER×4 R2-PERIODIC×7 TBL×22 R1-FILL×3 REC×12
- 巧合命中分布：odd-target×19 + site-in-b117×3 + bank0-head-vectorband×7 + site-claimed×4 + dup-word-run×3 + rep-byte-artifact×6；镜像巧合（跨 bank 同逻辑址，不计入口）：41 次 / 15 窗
- 台账行合计：48 行；账本字节 916B；audit ins 合计 408 条（verify 脚本从 audit 独立复算）

## 3. 零重叠声明（逐字节机器断言，gen117.js）
- 窗字节 ∉ claimBmp（台账全部 STATIC-DATA phys/win-only/块引用 ∪ b113 全部 174 块 ∪ b114 全部 55 块的字节级并集）＝0 命中；
- 窗字节 ∉ idiom proven spans（904 例程/916 spans）＝0 命中；窗字节 ∉ 勿入区/终审 28 行窗口/b107 四簇＝0 命中；
- 48 窗两两互斥（winBmp 构建时 throw 检测）；全部单 8K-bank；win$ 同批互异；
- 跨批 win$ 同名异 bank 两处（信息项，非碰撞）：6eae→win$aeae（既有 TBL-2EAE phys$02eae/bank1）、16db2→win$adb2（既有 FILL-1ADB2 phys$1adb2/bankd），已在两行证据摘要内加勘正注记（b114 TBL-2CFF 先例）。

## 4. 放弃清单及原因（候选 442 块→入选 48；<4B 微岛与未列尾块为默认弃，下表列点名项）

**A. gen 真指令边界硬入口（必须弃）**
- `cdbe` —— gen 边界真站点 `JMP $8dbe`@phys$c282 落窗首；连带 bank6 $8dxx 候选全弃

**B. 真跳表/向量表落点（表体有规律，落窗=硬入口）**
- `1a4d / 1a5d` —— bank0 头部 @17e/@1b8 n22/n14 真向量表，表项含 +$20 规律，落点 $9a4d/$9a6b 恰在窗首
- `c244 / c1a2 / c121` —— bank6 $8000 复位向量区旁 `4c 82`=真 `JMP $824C` 向量表，落 $824c/$81ca
- `cad8` —— site@c230 疑真向量表（表项连续有效指针流，无法判镜像）
- `dabd` —— site@c1b8 长指针流表 n32（真表形态）

**C. 死码族挂起（banke $d6xx-$dcxx，沿 b114 §4 裁决）**
- `1d652/1d662/1d669/1d88e/1d8b2/1d8c4/1d8e0/1dcaf/1dcc4/1dc90/1dc9a/1dcd9/1dea7` —— 死码岛，待专项批次统一裁决（勿入区 BAN-FCE1spin/BAN-D90E 邻侧）

**D. 掩码/ramp 家族挂起（需专项裁决，不单窗放行）**
- `e8ff/ee74/f0ae/ee18/f1b0/f008/e7d3/df9f/f19e` —— bank7 掩码 ramp 带：与在途挂起带同构，避免半族入账
- `6e0 / 20a4` —— 操作码形族挂起

**E. b114 点名拒（沿批维持）**
- `2cf/2e0/2fd/138/352/601/6363/63cc/cd3d/14ae6/1b049/1b074/f32e` —— b114 report 点名拒因仍成立（入口疑点/微碎片/族挂起）

**F. 高熵/码形（无字节模式证据，宁缺毋滥）**
- `15f5e/148f9/d115/17f4c/2a37/16562/17265/19fcc/e1ec/ff87/1bb8/5d1e/17502/4318/506f/4633/4700/4794/dd02/1b090/f627/f5ed/d0a4/1b120` —— uniq/H 计数接近随机或呈操作码分布，不具备数据窗模式证据

**G. 4-7B 无模式散块（模式证据不足）**
- `166ff/174a1/14a01/11c9a/dc8a/d9e8/f888/412e/6400/16726/16d1a/14b2f/2919/4424/55e8/51b9/60f/2090/4c2f/4ad8/f138/70a1/4beb/4d65/4d7f/4ff9/cce7/4812` —— 冷但无游程/周期/指针/字母形态，不足以支撑 STATIC-DATA 归类

**H. 同批逻辑址自撞（弃弱保强）**
- `4dc9` —— win$8dc9 与同批 14dc9(banka) 逻辑址同名；4dc9 仅 7B 弱模式(`21`×5)，弃；14dc9 为 token 族成员，保留

注：F/G 类与未列名弃块合计构成剩余库存主体；A/B 类命中判据在 claims117/entclassify2/gen117 三处独立复算一致。

## 5. 结构性结论
- 33-bin 下候选块无热淘汰（442/442 存活），b113-b116 增量板测未命中任何冷块——冷池结论稳定；
- 冷池进一步枯竭：单块 ≥4B 仅 98 块，本批取 48 后剩余以高熵/码形/家族挂起/微碎片为主（§4 C/D/F/G）；b118+ 若无新板测热化数据，静态批需转向“家族专项裁决”（banke 死码族、bank7 掩码 ramp 带）而非散窗搜刮；
- JMPITBL 伪跳表是本批主要宽命中源（36/42 次），其判巧合规则（游程伪字/重复字/奇落点/数据区站点）与 gen 指令边界交叉零冲突，佐证“gen 边界为唯一硬入口口径”可行。

## 6. 复核指引
```
cd /tmp/v60/b117 && node gen117.js        # 重跑全部断言+重写 ledger_lines.txt（应与在库版逐字节一致）
python3 /tmp/v60/b117/verify_indep_b117.py # 独立实现六路复验（只读仓库）
grep -En '"phys": "\$0320"' doubledragon_js/workshop/translated/static_audit.json   # 任抽锚点
```
- 台账行入账：由主会话独立复核后执行；本目录 ledger_lines.txt 为唯一入账料（48 行，phys 升序）。


## 7. 主会话独立复核定项修订（入账前）
- **TBL-E278 剔出本批，转宽口径挂起队列**：加强版入口oracle（code.ranges 线性解码真边界，
  站点全集 1673）实测本窗 wide 命中 1——bank9 已证 span(scene_gate_a1c8 续体) phys$121d8
  `JSR $a278`，与窗同 8K 窗类（奇 bank→$A000）。该 log 址在 bank9 映射期是真例程落点；
  bank7(phys$0e278) 映射期若走到该调用路径即打靶本窗（9B 指针非可执行体）。33-bin hist
  窗内全 0=未复现，但调用路径在已证 span 上，风险高于同批其余 8 窗 23 次宽命中（均为
  已证 span 之外的冷站/异窗类）。宁缺毋滥，随 b118 板测热化数据再裁。台账行已删。
- 主会话六路复核其余全绿：47 窗全单块；audit 对账 0 mismatch；台账撞车 0；idiom span 撞 0；
  33-bin hist 全 0；硬入口(同 bank)=0；宽口径命中 8 窗 22 次（b114 先例判镜像接受，
  hist=0 佐证）。
