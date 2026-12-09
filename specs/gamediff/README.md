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
