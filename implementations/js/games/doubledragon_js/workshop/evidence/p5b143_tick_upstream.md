# p5b143 —— 逻辑 tick 上游：bank7 主循环骨架＋title 驱动归属关闭＋关卡装载环＋饥饿窗 census 归因

## 0. 问题与口径
p5b110/111/137/138 追到「`$8000` 调度链由 bank7 稀疏驱动、tick≈2 视频帧、title 有环无链」为止；
本批回答：**是谁、从哪条控制流路径发起 `JSR $FC43`（链入口），以及 `JSR $FC34`（wrap）在哪些路径上被到达**。
量具＝`tools/p143_tick_upstream.js`（p142 逐字 fork＋差量）：钩 fwC43@ph$1fc43／fwC34@ph$1fc34，
行内带 **`ret`＝执行到钩子瞬间的栈顶返回址**（JSR 后址）；bus.write 盯 `$04A5`→W4a5、`$F1`→Wf1；
head/tickinc/tloop 站点行；`--hists` 逐帧 1KB 粒度 PC 桶计数（census，桶号＝ph>>10）。
静态＝`tools/p143_static_bank7.js`→`evidence/p5b143_bank7_static.json`（bank7 四段线性反汇编＋站点表；
线性段数据区会产生乱码行，结论须正向核对指令边界——p120b PHANTOM 先例）。
带＝l12[9000,9500)/play1[3227,3827)/advL4[9700,10100)/fuzzL[0,4000)/boss(p5b113)[34214,35200)（resetok1＝f34214 重启后纯 title 段）。
命令单＝`tools/p143_runs.sh`；分析器＝`tools/p143_summarize.js`（离线，含 C0-C6 判据与钉计数，expect 见 §11）。
**口径（P5b3 教训沿用）：本文所有写站 ph＝写指令执行完后的 PC；`STA`/`INC` 的指令起始址在 §7 表中同时给出。**
**站点语义＝控制流到达钩子，≠总线写、≠指令执行完毕**（§8 重入即此口径的直接后果）。

## 1. 全 ROM：`JSR $FC43` 仅三站，与 ret 直方逐带吻合
静态全 ROM 扫描（含 bank 窗口拼接）命中 `JSR $FC43`（20 43 FC）恰三站：
**$EDC0**（主循环，ret=$EDC3）／**$EF8A**（title 一次性，ret=$EF8D）／**$EFC3**（title 圈，ret=$EFC6）。
五带 fwC43 行的 ret 名册（expect `fw43_ret`）：l12/play1/advL4＝{edc3}；boss＝{efc6,ef8d}；
fuzzL＝{edc3,efc6,ef8d}——三站之外零 ret，静态与动态两路闭合。

## 2. 主循环骨架（$ED76 起）：head→ring→spin→tickinc→modesel→回环
```
$ED76  JSR …（svc 体，头部含 STA $F1=#00）
$ED88  head 行＝LDY/lda…；STA $F1=#00 起始 ph$1ed8a（尾 ph$1ed8c）
$ED92  LDA $35
$ED94  BMI $EDD6        ← 跳中段直接进 spin 道（带内 BMI 取支在 p5b142 门侧另有账）
 …     中段各子系统
$EDC0  JSR $FC43        ← ring＝调度链入口（ret $EDC3）
$EDD9  spin：LDA $F1 / CMP #$02 / BCC $EDD9（$F1<2 原地转）
$EDDF  BEQ $EDE9        （==2 走 tick 道；>2 比 $066A）
$EDF0  INC $04A5        ← tickinc 行；尾 ph$1edf2；RMW 双笔总线写
 …     modesel：LDA $34 / AND #$02 …
       JMP 回 $ED76
```
⇒ **tick≈2 视频帧的机理＝`$F1` 由 NMI 每帧 `INC`（§3），主循环 spin 到 `$F1≥2` 才走 `INC $04A5`**；
`$04A5` 每 tick +1（p5b142 §5 之 +1/圈口径的上游）。
恒等：head==tickinc（逐带 70/70、300/300、29/29、1816/1815(差1)、0/0）；
窗首/尾各一条边界豁免（expect `c2_exempt`：head_only 1 例＝窗首有 head 无 tickinc 之逆、tickinc_only 1 例；方向由分析器 C2 核查，M3 有牙）。
W4a5＝tickinc×2（l12 140／play1 600／advL4 58；fuzz 3633＝3630＋boot 1＋装载环 2；boss 1295＝装载 1294＋boot 1）。
chain≡fwC43[ret=edc3]（C1：71/300/30/840/0）；ring＝每链入口 1 行（71/300/30/955/115）。

## 3. NMI：三入口、`INC $F1` 三站、一站不增
NMI 家族入口 ph$1eb50／ph$1eb6e／ph$1eb9b（静态均 $48＝PHP 起头）；
`INC $F1`（E6 F1，2 字节）三站：ph$1eb5e→尾 ph$1eb60／ph$1eb92→尾 ph$1eb94／ph$1ebf7→尾 **ph$1ebf9**；
不增道 ph$1ec14（PLA 尾，`noinc`）。Wf1 观测站名册（§7）与之逐项吻合。

## 4. title 驱动归属：p5b138 §5 悬案关闭
静态：$EF8A 一次性 JSR $FC43＋$EFC3 圈每视频帧一圈（不经 head、不经 spin）。
boss 窗（f34214 重启后纯 title，boots 内含该次重启）：
`tloop` 114 帧集 ≡ fwC43[ret=$EFC6] 帧集**全等**；`ef8d` 行＝f34234（一次性）；head/tickinc/chain＝0。
⇒ **「title 有环无链」＝title 圈自己每帧直接 JSR $FC43，主循环 spin/tickinc 道整条不参与**；
fuzzL（boot→title→进局）中 tloop 114 与链段并存，ret 名册三值齐全，与逐帧归属一致。

## 5. 饥饿窗（站点行口径）与 p5b142 值窗对照
l12＝[9118,9338) 共 220 帧；advL4＝[9784,10037) 共 253 帧：窗内调度族 12 站（head/ring/chain/fwC43[edc3]/tickinc/…）
全零、`$04A5` 冻结（W4a5 零笔）、NMI 每帧活（fwC34@ret=$EC7A 帧帧有行）。
与 p5b142 §4 的 `c1==0x11` 值窗（223/256 帧）为同物两口径：**边界差 1~9 帧**（值窗以格值成立为界，
本批以「有调度族站点行」为界），如实记录，不作互相校准。窗内 c1∈{0x11,4} 与 p5b142 装载/回落序列吻合。

## 6. 新发现：关卡装载环 $F430——`$04A5` 的第二推进源
boss 窗内 W4a5 1294 笔全出自 **ph$1f437**（起始 ph$1f434＝`INC $04A5`，EE A5 04），tickinc 行＝0。
装载环体（log $F430 段）：`STA $F1=#00`（起始 ph$1f432）→ `INC $04A5` → `LDA $34` → `AND #$BF` →
`($F47D,X)` 查表 → `JSR $EE23`（VBlank wait）→ 直至 `$E0` bit4。
⇒ **装载期 `$04A5` 每 VBlank +1 而调度族全哑**——「`$04A5`＝逻辑 tick 计数器」须加限定：
装载环也推它，装载期的 `$04A5` 增量不代表 tick（boss 窗 tickinc=0 即直证）。
`$34` 高位为模式位（装载期 AND #$BF 清 bit5；`$04A5` 与 `$34` 的配对语义未取证）。

## 7. 写站名册（ph＝写后 PC；起始址现算自字节）
W4a5（`$04A5`）：
| 尾 ph | 起始 | 指令 | 归属 |
|---|---|---|---|
| ph$1edf2 | ph$1edef | `INC $04A5` | 主循环 tickinc（每 tick 双笔） |
| ph$1f437 | ph$1f434 | `INC $04A5` | 装载环 $F430（§6） |
| ph$1fd7d | — | boot memset | 复位清 0 |

Wf1（`$F1`）：观测 9-10 站全归属，名册外零：
| 尾 ph | 起始 | 指令 | 归属 |
|---|---|---|---|
| ph$1eb60 | ph$1eb5e | `INC $F1` | NMI inc1a |
| ph$1eb94 | ph$1eb92 | `INC $F1` | NMI inc1b（boss/fuzz 见） |
| ph$1ebf9 | ph$1ebf7 | `INC $F1` | NMI inc1c |
| ph$1ed8c | ph$1ed8a | `STA $F1` #00 | 主循环 head |
| ph$1efdc | ph$1efda | `STA $F1` #00 | title 圈 |
| ph$1f434 | ph$1f432 | `STA $F1` #00 | 装载环 |
| ph$1fb3f | ph$1fb3d | `STA $F1` #00 | wait 族（$FB3B-$FB4F，§9） |
| ph$1fb95 | ph$1fb93 | `STA $F1` #00 | wait 族（$FB7F/$FB82，§9） |
| ph$194b0 | ph$194ae | `STA $F1` #00 | bank4 孪生 wait（log $94A7-$94B4） |
| ph$19539 | ph$19536 | `STA $00F1` #00 | bank4 孪生 wait 二站 |
| ph$1eeb3 | ph$1eeb1 | `STA $F1` | spin 消费道（fuzz 见） |
| ph$1eece | ph$1eecc | `STA $F1` | spin 消费道二站（fuzz/boss 见） |
（ph$1eeb3/ph$1eece 起始址按 `STA $F1` 两字节现算；其前字节在线性反汇编里有 `brk`/错位行，边界以操作数字节为准。）

## 8. NMI-RTI 重入：fuzzL 两例（f537/f1831），站点语义必须按「到达」读
机理：NMI 落在 `JSR $FC43` **压栈之后、体执行之前**；NMI 自身经 `$EC77` wrap 到达 `JSR $FC34`
（fwC34 行 ret=$EC7A）；RTI 回原 PC 后 `JSR $FC43` 体才执行 → **fwC43 该 lap 计 2、ring 仍 1**。
⇒ fwC43 计数口径＝控制流到达（钩被触发），不能读成「链被执行两次」；
p5b137 时代的 chain/ring 恒等在带内不受此影响（其余四带 nmi_reentry=0）。
豁免规则已入 expect（`nmi_reentry` 逐带钉 0/0/0/2/0），M8（破坏重入对）有牙。

## 9. 饥饿窗 PC census：大头在 bank7 脚本解释器段（归因，非因果）
`--hists` 桶计数（1KB＝ph>>10）：饥饿窗内 **l12 53%／advL4 61% 指令落在桶 $7e＝bank7 log $F800-$FBFF**。
热点站点（静态核对边界后）：
- **$FB03**：脚本泵头——`$0422` 命令→$FBD6 向量表、`$FC` 片内偏移、`$FF` 预算 200；
- **$FB7F/$FB82**：`$063F` 握手＋泵 `JSR $D6D0`＋wait≥1（尾 ph$1fb95 即 §7 wait 站）；
- **$FB3B-$FB4F**：wait≥3 道，判定 `($E0|$E1)&$D0`（尾 ph$1fb3f）；
- **$FB64/$FB6F**：重入跳 $FAC3。
bank4 有孪生 wait 族 log $94A7-$94B4（观测 ph$194b0/ph$19539）。
Wf1 的饥饿窗行恰＝wait 族写站——饥饿窗里 CPU 在「脚本步→wait N 帧」循环里转。
**射程**：census 是 1KB 桶粒度＋采样帧（l12 9048-9056/9116-9140；advL4 9766-9778/9800-9824）上的桶占比；
「谁调 $FB03 链」与「谁在饥饿期使调度哑」的因果链未取证（$063F 写手侧未追、$D6D0 语义未归属）——归因非因果。

## 10. NEG 账
五带 NEG（钩卫生/名册外/配对残差）全零；已知类＝§8 重入 2 例（fuzzL）与 §5 窗边界豁免，均已入 expect。

## 11. 期望与电池
expect＝`evidence/p5b143_expect.json`（五带 counts/c2_exempt/starve_win/fw43_ret/nmi_reentry/写站名册）。
跑件复核：`node tools/p143_summarize.js /tmp/p143/run/t143_<band>.jsonl --expect evidence/p5b143_expect.json --band <band>`（五带 rc=0）。
电池＝`tools/p143_battery.sh`＋`tools/p143_bat_mut.js`：**BASE×5 GREEN-OK、M1-M8 CAUGHT、G1 GREEN-OK、BAD=0**；
详见 `evidence/p5b143_battery.md`。教训沿用：expect 是否生效看「钉计数」行是否打印（getArg 空格形曾致静默假 PASS，已修双形）。

## 12. 还没验证什么（下一批候选）
① 饥饿的触发因果：谁调 $FB03 链、谁决定进 wait 循环、`$063F`/`$D6D0` 侧未取证；
② `$E0` bit4 的输入来源（装载环出口条件）仍未追到 NMI 手柄位以上；
③ census 为 1KB 桶粒度，未做站点级 PC 直方；
④ boss svc@帧34535 单行语义未归属；spin 消费道 ph$1eeb3/ph$1eece 的写入值与调用上下文未采；
⑤ 装载环 `($F47D,X)` 表与 `$34` 位域的配对语义未读表；
⑥ 欠账照挂：X95 三数、p96 内核行 rp（ra/ra1/key＋meta.counts）。
