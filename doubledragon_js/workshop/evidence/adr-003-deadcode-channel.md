# ADR-003：DEADCODE 豁免通道（不可达死代码的 G2 判据销账口径）

日期：2026-12-07（b143 代码岛复评后主会话裁定）。背景：ph$1d88e-$1d96c（b14 $C/$D）
经 71 站入口 triage + 全带取证判死码（b143 产料 + 主会话独立复核）。但 G2 判据
（final_debt.js = 块起点 ∉ idiom span ∪ STATIC-DATA phys$ 窗 且块体 hist=0）无死码
销账通道：b127 DROP 3 例中 ac17/18f84 靠后续邻窗吸收掉数，**1dc90（b113 死码通道）
至今仍在冷单**——死码定性从来没有入账机制。把死码伪装成 STATIC-DATA 违反
Preserve Uncertainty（那些字节是可解码的程序体，不是数据）；例程化（idiom span）
要求可执行语义与对拍证人，而不可达代码既无调用者也无执行足迹，无从对拍。

## 决定
新增第四类覆盖：**DEADCODE-DROP** 台账行，格式
`#   DEADCODE-DROP <TAG> DEAD phys$<lo> win$<win> <N>B <k>块 [证据…]`，
final_debt.js 将其 phys 窗并入覆盖位图（与 STATIC-DATA 同位图、独立集合，
报告分列，不混淆"数据已证"与"死码豁免"两种语义）。

## 准入判据（四条全满足，缺一即拒）
1. **动态零足迹**：窗体全字节 40-bin hist 和 = 0（全带集，含 gap 字节）。
2. **静态零入口**：块锚定解码全 ROM 12387 块，JSR abs/JMP abs 目标 ∌ 该窗任一
   合法 phys 映射相位（含 $8/$9 与 $C/$D 双窗相位）；复位/NMI/IRQ 向量 ∌ 窗。
3. **入口站 triage 闭合**：宽口径线性解码在该窗报出的每一站逐一归因
   （操作数 straddle / 死岛内字节 / 他 bank 冷巧合），存活候选 = 0。
4. **语义邻居佐证**：窗位于已证例程/已账数据带之间，定性有解释
   （如"活例程的死变体兄弟"），非孤立无凭判断。

计算跳转（JMP (abs) / RAM 向量）无法静态排除，由判据 1 的动态观测兜底——
这与 STATIC-DATA 通道承担的残余风险同级，不新增风险面。

## 影响
- b143 岛 ph$1d88e-$1d96c（15 块，含 1B 尾块 1d96c；左邻 PROVEN
  oam_hide_partial_d828，右邻 PROVEN scroll_commit_d96d，语义=camera 差分阈值
  $04 死变体）具备入账资格 → b144。
- 1dc90（b113 遗留）与后续 DROP 项转入本通道，逐窗补齐四判据后入账；
  未补齐前维持冷单挂账，不得引用本 ADR 预销。
- G2② 口径修正为：判据 → 0，或残余项全部具备 DEADCODE/留账 ADR 注记；
  DEADCODE 窗在审计报告中单列，不计入"已证语义覆盖"。

## 已知残余风险
后续新带若使 DEADCODE 窗 hist>0（即其实可达），该行自动失效——final_debt.js
的 hist 判定优先于覆盖位图之外？否：现实现覆盖即免检 hist。故本 ADR 要求
**每次带集扩张后对 DEADCODE 窗重跑 hist 核验**（ledger_hist_scan.js 扩展项），
违者撤账回冲。
