# P5d3 RES 引脚硬复位生命周期（schema dd2-p5d3/v1）

四档同一份仪器字节：control（不挂钩）／teardown（一次装钩贯穿跨 RES，收尾 uninstall）／inert（负对照：写 bus.requestReset 死 API）＋quiet（不带事件的对照跑）。

| 带 | RES 事件 | sigs | 段数 | teardown Σ到站(g245/gnmi/n1eddb) | ctrl⇄td fp | quiet⇄inert fp |
|---|---|---|---|---|---|---|
| pause | 2000 | 2 | 2 | 2684/4762/2156193 | ok | ok |
| over | 12000 | 2 | 2 | 19620/28947/10353888 | ok | ok |
| bossinj | 34214 | 2 | 2 | 49822/111264/71838632 | ok | ok |
| play_l4 | 36434,60458 | 3 | 3 | 68451/117928/70618139 | ok | ok |
| play_l6 | 29986,55715,87693 | 4 | 4 | 82596/170024/101750592 | ok | ok |
| play_l8 | 38149,60843,86393 | 4 | 4 | 96092/176108/118294839 | ok | ok |

## 判据
J4 来路 sha 族＋带/帧/mode/事件表/门名册；SRC 同源腿（P5e10 新增：六份运行流**之间**的 producer/installer/static sha 跨带互等＋tapeSha 按带互等——与 J4 的「运行流⇄盘上件」是两条不同关系）；B 复位事实（sig 数＝1+事件、sp=fd∧pc=vec∧i=1、同帧消费、inert 只有开机一枚）；D 逐段逐门 depth 恒 1∧nested 0∧origKind pristine∧control 类全 0；A2 复位后 table/mem/ppu 同一枚（不换实例）；K 审计点钩数（teardown=20／其余=0）＋idiom 零污染＋旗标⇄扫描互咬＝sameTable=false 则全表钩数必须 0（P5e10 给 A2 补的第二证人）；R 拆钩 20 行全写回＋拆完全表 0；T Σ段＝tail 合计；P 逐段指纹 ctrl⇄td 逐字段等 ∧ quiet⇄inert 末态等；E r1⇄r2 逐行；X 跨仪器同帧快照（boots>1 带比 p5d2boot1⇄seg0；boots=1 带比末态 quiet/inert）；PIN 实测钉（P5e10 加第 8 键 fpLastCtrlCyc_<band>＝不挂钩档末态时钟，给 X 补的第二证人）。

## mapper 迁移登记（S 腿，只登记不判据）

| 带 | 事件 | 复位前 prg | 复位后首段末 prg | prgSel |
|---|---|---|---|---|
| pause | 0 | 8,9,14,15 | 12,13,14,15 | 0 |
| over | 0 | 8,9,14,15 | 12,13,14,15 | 0 |
| bossinj | 0 | 4,5,14,15 | 12,13,14,15 | 0 |
| play_l4 | 0 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l4 | 1 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l6 | 0 | 4,5,14,15 | 12,13,14,15 | 0 |
| play_l6 | 1 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l6 | 2 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l8 | 0 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l8 | 1 | 12,13,14,15 | 12,13,14,15 | 0 |
| play_l8 | 2 | 12,13,14,15 | 8,9,14,15 | 0 |

## 跨仪器分叉登记（XDIV，只登记不判据）

| 带 | p5d2 boots | p5d2 复位帧 | 本批 RES 帧 | 末态差字段 |
|---|---|---|---|---|
| pause | 1 |  | 2000 | （整条轨迹同源，无差） |
| over | 1 |  | 12000 | （整条轨迹同源，无差） |
| bossinj | 2 | 34214 | 34214 | ramFbSha,frameBufSha,cyc,pc,x,y,st |
| play_l4 | 3 | 36434,60458 | 36434,60458 | ramFbSha,frameBufSha,cyc,pc,sp,y,st |
| play_l6 | 4 | 29986,55715,87693 | 29986,55715,87693 | ramFbSha,frameBufSha,cyc,pc,sp,x,st,dot,odd |
| play_l8 | 4 | 38149,60843,86393 | 38149,60843,86393 | ramFbSha,frameBufSha,cyc,pc,sp,a,x,y,odd |

## 只登记不作判据（声明盲区）
S 登记：逐事件 mapper prg 复位前⇄后迁移（游戏 init 重刷 mapper 的成像，本批只登记）；RAM 内容跨 RES 的逐字节 diff（本批只证同一块内存对象，不裁内容哪些被游戏 init 改写）；APU 通道跨 RES 状态；oracle（jsnes）对 RES 路未对拍——jsnes 无同粒度「只拉 RES 线」的原语，本批复核=instrumentation 层事实，不裁真机复位行为；inert 只证 bus.requestReset 在本 board 无消费者，不裁真机 RESET 按钮语义。


