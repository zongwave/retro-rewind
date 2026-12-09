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
