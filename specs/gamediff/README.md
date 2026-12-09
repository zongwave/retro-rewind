# gamediff — 领域状态轨迹契约（P5 判据通道）

机器快照（specs/snapshot）证明"两名选手逐帧逐字节一致"；
本目录定义**游戏领域级**轨迹：从已验证的零 ROM 复刻运行时按输入带逐帧
采样的语义状态 JSONL，作为 Rust 领域模型（语言维度的下一层）的对拍 golden。

## dd2-trace/v1（双截龙 II）

文件：JSON Lines，每行一帧，字段全 hex 小端字节串或整数。

| 字段 | 内容 | 地址口径 | 证据出处 |
|---|---|---|---|
| f | 帧号 | — | — |
| mode | 场景模式派发门 | $0422 | idiom/scenemode 全族门禁变量 |
| occ | 槽占用 bit7×7 | $3C,0..6 | bot_play 实战 6 万帧带验证口径 |
| xlo/xhi | 槽 x16 低/高字节 | $77,x / $80,x（x16=u16LE，高字节≤3 实证） | 同上 |
| ylo/yhi | 槽 y16 低/高字节 | $89,x / $92,x | 同上 |
| st | 槽状态字节 | $6C,x（类值 00-0A） | slot_classifier 族 doc |

槽语义：0=玩家，1..6=敌人/实体，步进 1。boot 前 RAM 未初始化=ff 填充帧，
消费方按 occ bit7 过滤。

生产端：`implementations/js/games/doubledragon_js/workshop/tools/domain_trace.js`
（compiled+idiom、PRG 抹除=G1 零 ROM 运行时）。
消费端：`implementations/rust/crates/games/double-dragon-ii/tests/`。

**边界**：本轨迹是复刻运行时的领域投影，不是原始硬件的独立观测；
其可信度由 G1/G2 的机器级差分（machine_xcheck 0px/state）背书传递。

## dd2-trace/v2（= v1 超集；新增运动三件套+手柄寄存器采样）

文件：`.../doubledragon_js/workshop/tapes/trace_play1_v2.jsonl`
（生产命令 `domain_trace.js --contract v2`；v1 golden 原样保留，不覆写）。

新增字段（v1 字段与地址口径不变）：

| 字段 | 内容 | 地址口径 | 证据出处 |
|---|---|---|---|
| $420 | 场景/舞台字节 | $0420 | bot_play 实战观测（Stage1=0x0b） |
| mflg | 槽运动门 bit4=步进允许 | $0730,x×7 | idiom/entities `slot_motion_tick` doc |
| sflg | 槽标志 bit5=步进置位 | $0728,x×7 | 同上 |
| beat/step/sacc/smag | 运动三件套（节拍/步长含方向 LSB/两幅值） | $07C8/$07CB/$07BF/$07C2,x×7 | 同上 |
| pad | 手柄 $E0..$E3（当前/边沿…/历史） | $E0..$E3 | idiom/input `read_pad_bits`、`rts_fda1`(b218 环体)、`pad_merge_fe12` |
| pad2 | 锁存副本 | $04/$05 | idiom/input `read_pad_bits`（注：$04 zp 与他族共用，仅管线瞬间语义可信） |
| inp | 本帧喂入带位（A=bit0…Right=bit7） | — | 输入带 |

### 位序映射（硬件移位寄存器口径）

`$E0` = **位反转**(带位序)：`read_pad_bits` 从 $4016 串行 8×ROL 滚入（MSB 先行），
带序 A=bit0…Right=bit7 ⇒ 硬件字节位序是带序的镜像（实证样本：Right(带 0x80)→
$E0=0x01；B(带 0x02)→$E0=0x40）。领域模型一律用带序 `Pad`，映射处显式反转。

### 规则 R-PAD-1（input 边沿锁存；本契约下第一条落地规则）

作用域=**局内稳态**（进入舞台后的正常游玩帧）。证据链：
① 管线组执行探杆（compiled 壳包裹计数）：局内 `pad 读入→合并→拷贝环` 整组
**每 2 帧执行一次**，非管线帧 $E0/$E2 保持；
② 管线帧 f 末（对 1P，位反转到带序后）：
`edges = pad(f) & !history`、`history = pad(f)`（边沿事件恰记一次，持续按住不重复触发）。

golden 复算读数（`--contract v2` 带）：相位=奇数帧，自 f=3227 起至 f=5999
**2773/2773 帧 0 误差**；误差全部落在非稳态段（f1300-1424 标题按键/
f2700-2711 确认转场/f3211-3226 入场转场，管线路径不同，规则不适用）。
消费端测试：`crates/games/double-dragon-ii/tests/model_vs_trace.rs`。

管线组内微序（环与读的先后）属机器层细节，本契约只承诺上述可复算递推；
不预设、不外推到标题/转场/菜单态。

## dd2-trace/v3（= v2 超集；运动内核 24 位坐标 + 调用粒度事件流）

文件：`.../doubledragon_js/workshop/tapes/trace_play1_v3.jsonl`
（生产命令 `domain_trace.js --contract v3`；v1/v2 golden 原样保留、逐字节全等已复验）。

新增字段：

| 字段 | 内容 | 地址口径 | 证据出处 |
|---|---|---|---|
| xfrac | X 坐标第 3 字节（LSB） | $00A4,x×7 | 反汇编 $9F30/$9F64 三字节进/借位链 ⇒ `X=$80:$77:$A4` |
| y3 | Y 坐标第 3 字节（MSB） | $09B,x×7 | 同上 $9F4A/$9F7E ⇒ `Y=$9B:$92:$89`（v2 缺此字节） |
| ang | 极坐标角 θ | $030F,x×7 | idiom/entities `fixed_point_mul_dispatch`（φ=θ&$3F 查 $9EEF；bit6=0 才对调两系数；5×LSR+AND #$0E ⇒ 象限=θ 高 2 位） |
| dist | 极坐标距离 d | $0316,x×7 | 同上（d==0 ⇒ $9E38 立即 RTS，不查表不派发） |
| mev | 本帧运动内核事件流 | — | 见下事件编码 |

### mev 事件编码（调用粒度，非帧末差分）

- `K槽:θθdd` —— 运动内核 `$9E38` **入口**时刻的 θ/d 快照（槽号取 `$19`）。
- `T槽:轴向:θθdd:Δ` —— 四个坐标变换件（`X+=$9F30`/`X-=$9F64`/`Y+=$9F4A`/`Y-=$9F7E`）的
  **入口↔RTS 实观测 24 位 Δ**（十进制，含符号；X 轴取 X 通道、Y 轴取 Y 通道）。
  仅当栈顶 8 词内含四臂体 JSR 返回址（`$9ECD/9ED0/9ED4/9ED7/9EDB/9EDE/9EE2/9EE5`）才计入，
  其它调用者不混入本流。帧内多事件以 `;` 连，无事件=空串。

### 口径与局限（必须连同 golden 一起读）

1. **T 事件按 RTS 所在帧归桶**，与帧末采样同口径。按入口帧归桶会在「vblank 恰落在变换件
   入口与 RTS 之间」时把事件写进已序列化的行而静默丢失（P5b6 实测 16 例）；采集器现对该
   情形直接抛错，通道不可能静默漏事件。
2. **帧末 24 位 X 投影被动画通道污染**：`$00A4,x` 同时是已证 `anim_walk_fwd_8287` 尾累加器
   （`LDA $A4,X/ADC #$80/STA $A4,X` 进位 `$AD,x→$B6,x`，字节确）的 LSB。⇒ 内核递推**只能**
   用 mev 事件级 Δ 验收，帧末差分不可作口径（`motion_verify.js --mode state` 为该反例留档）。
3. 事件流只承诺「若本帧执行内核/变换件，位移等于多少」；**不承诺派发时机**（谁在何帧对哪个
   槽调用）与参数生命周期——那是 R-MOVE-2/3 的范围。
4. 验收：`node tools/motion_verify.js tapes/trace_play1_v3.jsonl --from 3227`（退出码即门禁；
   读数与证据链见 `workshop/evidence/p5b6_rmove1_kernel_events.md`）。
5. **本契约不含派发路由观测量**：`$43,x`（handler 选择子）、`$003C,x`（槽扫描门）、`$80CA`
   向量表选择都不在 v1/v2/v3 字段里 ⇒ 「这一帧该槽会不会调用内核」目前只能由带内探针流
   （`workshop/tools/motion_probe.js --mode route` + `motion_route2.js`）验证，**不能**用 golden
   逐帧配对验证。派发路由的候选模型与读数见 `workshop/evidence/p5b9_motion_dispatch_routing.md`。
6. **帧归属对长链不可靠**：运行时在 `ppu.frameEnded` 处交还 CPU，一条派发链可被切进两个帧号
   （P5b9 实测：有路由的帧 910 > 有扫描环的帧 787，按帧桶配对产生 28 例假失配）。凡跨 vblank 的
   长链断言一律按**执行流顺序**配对，不按帧桶。

### 规则 R-MOVE-1（运动内核极坐标→直角分解；本契约下第二条落地规则）

作用域=**内核位移规则本身**，不含派发时机：给定槽的角度 θ 与距离 d，一次运动步对
24 位坐标的贡献恰为

```
φ = θ & $3F
(y系数, x系数) = (T[φ], T[64−φ])  当 θ&$40 != 0
               = (T[64−φ], T[φ])  当 θ&$40 == 0        // bit6==0 才对调
q = θ >> 6                                            // 5×LSR + AND #$0E ⇒ 象限=θ 高 2 位
ΔX = SX[q] · (x系数 · d >> 1)   SX = [+1, +1, −1, −1]
ΔY = SY[q] · (y系数 · d >> 1)   SY = [+1, −1, −1, +1]
d == 0 ⇒ 内核直接返回：不查表、不派发、不写坐标
```

其中 `T` = 四分之一正弦表 65 项（provenance：程序镜像 `$9EEF..$9F2F`；JS 侧
`tools/motion_verify.js` 每次验收重读镜像比对，两份常量不可能静默漂移）。
Δ 单位=**24 位坐标单位**（`X=$80:$77:$A4`、`Y=$9B:$92:$89`，LSB 在 `$A4`/`$89`），
不是帧末 trace 的整数像素。

落地：`crates/games/double-dragon-ii/src/motion.rs`（`displacement`/`coefficients`/
`SINE_TABLE`/`QUADRANT_*_SIGN`）。**未**接进 `Game::tick()`：何时对哪个槽调用内核、
谁装载/清零 d、状态如何转换，都还没有 golden（分别属 R-MOVE-2/R-MOVE-3），先接线等于凭空发明派发。

差分读数（`tests/model_vs_trace.rs::model_matches_motion_kernel`，全 6000 帧不限窗口）：
**1822 次实观测写回 Δ 全部与模型逐位相等（幅值+符号）**，核入口 1623 次（其中 d==0 早返 712
次），写回次数 = 2×(1623−712) 严格成立。测试同时钉住这三个见证计数，golden 一变形状即失败。

**验证分工（两条通道，别当成一条）**：
- **JS 侧**（`tools/motion_verify.js` + P5b6 证据）验证**调用配对关系**：每个 T 变换件事件归属哪次
  K 内核入口（同槽、θ/d 相符、同槽新 K 到达即收口），且 `K(d>0)` 恰好配到 2 个 T ⇒「这一对写回
  来自同一次内核调用、用的是这组入参」。
- **Rust 侧**（`model_matches_motion_kernel`）只验证**给定参数时的数值律**：θ/d 取自事件本身作为
  已给定输入，模型 Δ 与观测 Δ 逐位相等。它**不独立复核** K↔T 的配对，槽号/参数一旦串位由 JS 侧
  门禁捕获而非本测试捕获。
⇒ 「内核数值律已被证实」= 两条通道各自通过后再合读；单独引用 Rust 测试不代表配对已验证。

明确**不在**本规则内（否则就是越界命名）：帧末坐标差分口径（被 `$00A4,x` 动画通道污染）、
派发时机与节拍、`$0316` 装载/清零、状态转换、以及证据文档列出的 104 处非内核坐标写手。
