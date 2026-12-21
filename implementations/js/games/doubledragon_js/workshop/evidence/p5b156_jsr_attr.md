# P5b156 · JSR 站到达 / 相邻跳落 / 返回址到达：p155 差值归因

批次＝P5b156（取证，零规则）。工具＝`tools/p156_jsr_attr.js`（v2，含标签勘正）＋`tools/p156_summarize.js`（v2，K4 算术门）。产物＝`evidence/p5b156_jsr_attr.json`（schema `dd2-jsr-attr/v1`）。带＝boss(60000,2boots)/over(20300,1)/pause(3600,1)/play1(60000,1)，boss 带 tape 用 `evidence/p5b113_tape_bossinj_s3.json`。

## 0. 本批回答的问题（承 p155）

p155 登记了两处未解读差值：boss famhead 到达 110 < jsr-post 和 128；over 43 < 47。本批用三个新通道把差值归到具名类别，p155 的观测数一字不改。

## 1. 通道口径（三条，全部 cpu.onEnd／bus 侧，不改编排）

- **jsrSite**：onEnd 到达 ph∈{ph$a341, ph$b082}＝JSR $BDFB 即将执行（上一条指令的 end pc＝站址）。记 winHist（CPU 槽）/sigHist（当刻 mmc3.prg）/prevHist（上一条到达 ph）。
- **famAdj**：到达 ph$bdfb 时上一条到达恰＝JSR 站 ⇒ match，否则入 other（记 prev 名）。
- **post**：到达 physOf(pc)∈{ph$a344, ph$b085}（＝两站 JSR 的返回址）。同样三口径。`aliasW2`＝win≠1 的到达笔数。
- prevHist 语义：onEnd 逐指令末读 pc，"到达 ph$X"＝上一条指令末 pc=X；相邻性判据＝两条相邻到达，不是中断不可入证明。

## 2. 静态字节证据（bank5＝8K#5，logical $A000-$BFFF，md5 影像同前批）

```
$b072: A5 12   LDA $12
$b074: C9 02   CMP #$02
$b076: B0 0D   BCS $b085      ← 旁路边：A≥2 直达返回址，跳过 JSR
$b078: 0A 18 65 12 0A AA A0 01 (ASL/CLC/ADC $12/ASL/TAX/LDY #$01)
$b080: B1 29   LDA ($29),Y    (末 pc=$b082 ⇒ jsrSite prev=ph$b080 ✓)
$b082: 20 FB BD JSR $BDFB     (压 $b084 ✓ p155 栈名册)
$b085: A9 02   LDA #$02       ← 返回址／BCS 汇合点
$b087: 4C 39 B1 JMP $B139

$a33f: A5 1C   LDA $1C        (末 pc=$a341 ⇒ jsrSite prev=ph$a33f ✓)
$a341: 20 FB BD JSR $BDFB     (压 $a343 ✓)
$a344: 68 85 19 PLA/STA $19   ← 返回址（无旁路入边观测）

$be5d: 60      RTS            (族尾出口：拉栈返回 $a344/$b085 ⇒ post prev=ph$be5d)
```

## 3. 四带读数（v2 全门通过，含 K4 逐带 throw）

| 带 | JSR 到达 b082/a341 | match | other | post$b085 (be5d/BCS) | post$a344 | 恒等 |
|---|---|---|---|---|---|---|
| boss | 75/34＝109 | 109 | {ph$1ec26:1} | 94 (75/19) | 34 | 94=75+19 ✓ 34=34 ✓ |
| over | 38/5＝43 | 43 | {} | 42 (38/4) | 5 | 42=38+4 ✓ 5=5 ✓ |
| pause | 3/2＝5 | 5 | {} | 3 (3/0) | 2 | ✓ 旁路 0 |
| play1 | 5/0＝5 | 5 | {} | 5 (5/0) | 0 | ✓ 旁路 0 |

所有到达 sigHist 均为 `4,5,14,15`（prg[1]===5）⇒ $A000 窗装的必是 bank5 ⇒ prev ph$b076/be5d 读到的就是 §2 的 bank5 字节；winHist 全 1，aliasW2 全空——physOf 别名（同 ph 不同窗）被内容级排除，不是仅凭窗号。

## 4. 归因结论

1. **p155 jsr-post 和不是族调用数**：ph$b085 有两条静态入边（§2）——族尾 RTS@be5d 的 JSR 返回，与 `$b076: B0 0D` BCS 旁路直达。差值 boss 128−109＝19、over 47−43＝4 全部落入 BCS 旁路（prev ph$b076 具名，计数恒等逐带闭合）。**族调用数＝ΣjsrSite＝match**。
2. **boss famhead 比 match 多的 1 笔**＝RTI 回边：prev 到达 ph$1ec26＝NMI 处理程序 RTI 指令末 pc（与 p5b126 的 NMI rti 站点同址）。该到达无对应 JSR 站到达 ⇒ 是 NMI 在族头 $bdfb 处抢占后 RTI 重落族头（族体在 JSR 末次到达与该笔之间未有任何指令完成到达可见，具体打断在指令间还是指令中此通道不可判）。族调用仍 109，famhead 是含重入的入口上界。
3. **play1 的 $a341 站零到达**（该带只见 $b082 一路）。
4. 尾跳通道（ph$1bd52/ph$1be34）四带到站 0，同 p155。

## 5. 本批不证明什么

- BCS 的 A≥2 语义（`LDA $12;CMP #$02`）＝静态读法；`$12` 的动态含义未测，旁路条件与游戏状态的对应留待后续。
- 相邻性≠中断不可入（NMI 插进 JSR 站与族头之间会落 other——boss 恰有 1 例 RTI 型，但只此 1 笔，无反复样本）。
- p155 全部观测数不改；本批只加解释通道。
- 引用差值时请连带口径：128/47＝post 到达和（含旁路），109/43＝族调用数。

## 6. v2 标签勘正（照登）

原件 TJ 表把 post 站标为 `jsr_bdfb_post_ph$a341`，监控地址实为 0x00a344（JSR@$a341 的返回址＝$a344）；v2 已改标签并重跑四带（数值与 v1 逐格相等，play1 a344 由缺省 0 改为显式 0）。教训：标签≠地址，引用地址请从监控表取值。

## 7. 突变电池（summarize 门，boss 带件副本）

| 格 | 装什么 | 红在哪门 | 结果 |
|---|---|---|---|
| M1 | famAdj.match +1 | L1 复算 | CAUGHT |
| M2 | b085 prevHist 一笔 be5d→b076 | K4c 算术 | CAUGHT |
| M3 | prev 键 b076→b077 | K4b 白名单 | CAUGHT |
| M4 | sigHist slot1 5→6 | K4a 内容钉 | CAUGHT |
| M5 | jsrSite 一笔 win 1→2 | L3b 窗门 | CAUGHT |
| M6 | b085 winHist 抹一笔 | L2 总和 | CAUGHT |
| G1 | 绿控（不改） | — | PASS |

BASE1／CAUGHT6／GREEN1／BAD0。

## 8. 承前启后

- 对领域线：若引用 famhead/jsr-post 任何计数，请改用"族调用数＝ΣjsrSite（含站分解）＋旁路笔数"两列口径；p155 的 128/47 单列引用会重演"把 post 和读成调用数"。
- `$12` 与旁路条件的领域归属、以及 NMI 抢占点分布，均为后续独立取证项，本批不命名。
