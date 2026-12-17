# P5b134 `$0422` 复位窗取证 ＋ class3 增补

## 1 问与答
问（p5b132 段③登记）：复位后 `$0422` 为何恒 0。
答（总线写口径直证）：复位窗内写 `$0422` 的只有 boot 三站，此后再无任何写手 ⇒ 复位后值＝boot init 写 0，原样保持到窗外。

boot 三站（PC 列＝写后 PC，SS.dec 回推起始址）：
- `page4_fill_shift` `sta ($4),Y` @ph$1fd7b：RAM 清零填充，ff→00，每 boot 开头一趟（＝p5b131 §③ 已册的动态间接站）。
- `main_init_ed0d` `sta $0422` @ph$1ed63：0→0 同值（＝advance_findings §0「`$1ED66–$1ED68` 同段 `$0422=0,$34=0,$35=0,$0434=0`」那条 init 链；该文档写指令起始址，本件 PC 列差其长度）。
- `attract_screen_init_ee28` `sta $0422` @ph$1ee33：0→0 同值。

四窗 census（工具 `tools/p134_w422_reset_trace.js`，idle＝p125 口径）：
| 窗 | 复位 | boots | 结果 |
|---|---|---|---|
| L06 [25900,26600) | f26099 | 2 | 站集＝三站；boot② 各写一笔（1fd7d×1＋1ed66×1＋1ee36×1）|
| play_l12 [48384,49084) | f48584 | 2 | 同上，站集相同 |
| bossinj [34014,34714) | f34214 | 2 | 同上，站集相同 |
| advL4 [2500,13700) 无复位 passthrough | — | 1 | 站集仍＝三站 ⇒ 见 §3 盲区 |

⇒ p5b132 段③「尾桶 `$0422==00` 恒 0」的机制侧收口：不是复位后有人清 0，是 boot init 写 0＋窗内无写手。mode 生命周期（谁把机器停在 attract/attract 何时离场）不在本批问题内。

## 2 class3 增补（答领域线 162①）
- `ph$080c7`（领域线唯一普通格 rd）＝**orig**：`tools/p134_compiletable_class3.js`→`evidence/p5b134_compiletable_class3.json`；基线＝p5b133 class2 全部基线 tag 对账 diff=0。领域线十格现 10/10 orig，"自家一条腿"补成两腿（同一台量具同一次运行⇒两腿非独立仪器，口径自明）。

## 3 口径与射程
- 写事件＝`m.bus.write` 调用（含同值写）；PC 列＝写后 PC（先例："$9F41 是写指令执行完之后的 PC"）。
- ★盲区：idiom 编译壳直写 `bus.mem` 不经 `bus.write` ⇒ advL4 过关链 `INC $0422`（advance_findings §1 链尾）在本口径不可见（该带窗内确有关卡推进，census 零命中＝口径盲区实证，不是反证）。INC 归属仍以 advance_findings §1 站点钩动态证据为准；本批未配站点钩正对照，登记为待补。
- idle＝窗内按键 0＋poke 现写（p125 口径）；passthrough＝FR 直喂。前缀回放至 from 后起采。
- p133 审计只扫 evidence/*.json 的 .jsonl 盲区（领域线 162②）认账：其 30 通道件（.jsonl）不在我审计面内，第二证人一说撤回，等 .jsonl 腿补上再谈。
