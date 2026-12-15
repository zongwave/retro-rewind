# P5b99 台账 · 每一笔 $0316 写入的值算式

批次性质：取证批。零规则落地——不命名 R-MOVE-2／R-MOVE-3，候选派发模型措辞不动，`Game::tick()` 不接，
`implementations/rust/**` 零改动，p5b／p83–p98 的 tools／evidence 一字未动，sabotage 零改动零 stage，
`machines/apple2-golden` 零接触。本批工具与件全部用 `p99_*` 前缀。

## 1 本批回答的问题

P5b97 把写归到例程，P5b98 把 caller（返回址键）取到手。剩下一格：**写进去的值是哪条指令定的，值从哪个源算出来**。
口径：一笔写＝（def 指令，源算式）。二者都由通道件在现产流的 `tr` 窗口内现算，不采信采集器的结论字段；
另有一条不经判据也不经通道件代码的独立复算（`evidence/p99_recount.py`，自己读 ROM 字节）。

观测带三条：`tape_fuzz_long` 2600 帧／`tape_advL4` 4200 帧／`tape_play1` 6000 帧。
每带常量＝**该带观察到的值集合**，不是 ROM 可能值域；单盘；换带或换帧预算＝换读数，常量全部要重算。

## 2 五个值算式桶（机器定义）

| 桶 | def 指令 | 值算式 | 独立复算 |
|---|---|---|---|
| `imm` | ROM 里的 `lda #imm` | 值＝`ROM[def+1]`（立即数字节） | recount 自读 ROM |
| `mem:rom` | `lda 绝对,Y`（$b9） | `ea＝ROM 里两字节基址＋Y`；值＝`ROM[pe]` | recount 自读 ROM；`ea` 另与采集器两套算法互校 |
| `shift` | `lsr A`（$4a） | 值＝`A>>1`，且喂给 `lsr` 的 A 必须＝本槽这一格的 `pre` | recount 逐笔 |
| `tx` | `tya`（$98）／`txa`（$8a）／`tay`（$a8） | 值＝对应寄存器，寄存器由 ROM 操作码挑 | recount 按操作码挑，与件内 `srcReg` 对拍 |
| `carryIn` | 入口指令本身（`def.p＝en.p`） | 值＝现产流入口快照 `en` 的对应寄存器 | recount 逐笔 |

三带合计 1512 笔：`imm` 175／`mem:rom` 164／`shift` 1120／`tx` 32／`carryIn` 21。

`meta.ramCells = {}`（三带皆空）：**没有一笔值来自别的 RAM 单元**。距离参数 $0316,x 的值只有这五条来路。

## 3 站级值算式表

| 站址 | 例程 | 写手指令（def） | 值算式桶 | fuzz_long | advL4 | play1 | 写入值直方（play1） |
|---|---|---|---|---|---|---|---|
| `ph$081ce` | slot_decay_tail_81ca | `ph$081cd lsr` | shift | 230 | 166 | 724 | 0←692 1←32 |
| `ph$08204` | slot_restart_tail_81f2 | `ph$08201 lda` | mem:rom | 34 | 61 | 69 | 2←56 4←13 |
| `ph$0826e` | slot_timer_preset_825c | `ph$0826d tya` | tx | 4 | 18 | 10 | 5←10 |
| `ph$0834f` | slot_init_tail_a_8343 | `ph$0834d lda` | imm | 3 | 0 | 0 | — |
| `ph$083b9` | slot_init_tail_b_83ad | `ph$083b7 lda` | imm | 3 | 0 | 1 | 4←1 |
| `ph$083db` | slot_init_tail_b_83ad | `ph$083d9 lda` | imm | 0 | 0 | 1 | 0←1 |
| `ph$08674` | anim6_timer_866b | `ph$08672 lda` | imm | 5 | 2 | 12 | 0←12 |
| `ph$086bb` | anim7_timer_86b2 | `ph$086b9 lda` | imm | 2 | 3 | 3 | 0←3 |
| `ph$086e0` | anim8_timer_86d7 | `ph$086de lda` | imm | 4 | 5 | 3 | 0←3 |
| `ph$08703` | anim7_relay18_86fa | `ph$08701 lda` | imm | 0 | 1 | 3 | 0←3 |
| `ph$08726` | anim8_relay18_871d | `ph$08724 lda` | imm | 0 | 3 | 3 | 0←3 |
| `ph$08749` | anim9_hold_8740 | `ph$08747 lda` | imm | 0 | 4 | 6 | 0←6 |
| `ph$08774` | state26_gate_876b | `ph$08772 lda` | imm | 3 | 5 | 7 | 0←7 |
| `ph$087ce` | pose7scale_a_87bf | `ph$087cc lda` | imm | 0 | 1 | 4 | 2←4 |
| `ph$08812` | pose7scale_b_8803 | `ph$08810 lda` | imm | 1 | 2 | 3 | 3←3 |
| `ph$088ac` | pose7_bfstate_889d | `ph$088aa lda` | imm | 0 | 1 | 0 | — |
| `ph$0890e` | pose7_refresh2_88ff | `ph$0890c lda` | imm | 0 | 1 | 0 | — |
| `ph$089b5` | pose7_timer_c_89a6 | `ph$089b3 lda` | imm | 2 | 0 | 0 | — |
| `ph$08c94` | slot_stream_arm_8c86 | `ph$08c92 lda` | imm | 12 | 15 | 13 | 0←13 |
| `ph$08d52` | state13_flip_8d49 | `ph$08d50 lda` | imm | 0 | 1 | 0 | — |
| `ph$08d9d` | state15_init_8d91 | `ph$08d9b lda` | imm | 10 | 13 | 5 | 0←5 |
| `ph$08e5a` | knockback_state19_8e4c | `ph$08e58 lda` | imm | 0 | 1 | 4 | 3←4 |
| `ph$09250` | state06_watch_9247 | `ph$0924e lda` | imm | 2 | 0 | 1 | 0←1 |
| `ph$09336` | state28_partnerlock_9321 | `ph$09334 lda` | imm | 0 | 1 | 0 | — |
| `ph$1fd7b` | page4_fill_shift | `ph$1fd6e pha` | carryIn | 7 | 7 | 7 | 0←7 |

「值直方」写法＝`写入值←笔数`。`ph$0826e`（`slot_timer_preset_825c`）三带写入值恒 5；
`ph$1fd7b`（`page4_fill_shift`）走 `sta ($4),Y` 间接寻址，`ea` 取采集器指针值（本件不复算指针），值恒 0。
写手名册 24 条（`meta.writersList`），三带各跑到 15／20／19 站；没跑到的站记在 `meta.writersIdle`。

## 4 三带合计

| 带 | imm | mem:rom | shift | tx | carryIn | 写合计 | 内核 | 折半 | ROM 源 | unfed | 跑到的站 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| fuzz_long | 47 | 34 | 230 | 4 | 7 | 322 | 715 | 230 | 34 | 46 | 15 |
| advL4 | 59 | 61 | 166 | 18 | 7 | 311 | 1461 | 166 | 61 | 60 | 20 |
| play1 | 69 | 69 | 724 | 10 | 7 | 879 | 1623 | 724 | 69 | 64 | 19 |
| 三带合计 | 175 | 164 | 1120 | 32 | 21 | 1512 | 3799 | 1120 | 164 | 170 | 24（名册） |

## 5 ROM 表址表

| ROM 表址 | 带 | 笔数 | 读数直方 | 有效址 |
|---|---|---|---|---|
| `ph$08240` | fuzz_long | 11 | 4←11 | ea:$8240 |
| `ph$08242` | fuzz_long | 23 | 2←23 | ea:$8242 |
| `ph$08240` | advL4 | 28 | 4←28 | ea:$8240 |
| `ph$08242` | advL4 | 27 | 2←27 | ea:$8242 |
| `ph$08243` | advL4 | 6 | 2←6 | ea:$8243 |
| `ph$08240` | play1 | 13 | 4←13 | ea:$8240 |
| `ph$08242` | play1 | 56 | 2←56 | ea:$8242 |
ROM 表读全部出自同一个写手站 `ph$08204`（`slot_restart_tail_81f2`）。
表址三条都是 ROM 内的绝对址：$8240 读回 4、$8242/$8243 读回 2（三带一致，读数与仓库 ROM 字节逐笔对拍 164/164）。

## 6 入口边界的三类返回（本批新增的机器定义）

`tools/p99_dist7_val_stream.js` 的入口壳按「pc 有没有走」分三类登记。此前把这类现场统一记成
`noop=1`（"重入空入口"）是误标，真因是 idiom 壳（`idiom/shell.js` 的 `busy`／`blockStop`／`pendingNmi`）
在指令边界返回。三类的机器判据：

| 类 | 判据 | 现场含义 | 计数 fuzz／advL4／play1 |
|---|---|---|---|
| 真重入空入口 `noop=1` | 入口壳被调，pc 未动 | 没有执行任何指令，不构成一次入口 | 0／0／0 |
| 拆分入口 `split=1`＋`a1eSrc="shellReturn"` | 壳只执行了入口指令那一条就返回 | 该 E 行现场就是**入口指令那条**的结果，可直接当 def 现场 | 0／3／1 |
| 普通边界返回 | 壳跑过体内若干条指令后返回 | 入口指令的现场要由环里同例程下一条补写 `a1e/x1e/y1e`；补不到＝`entry:noBackfill`（三带 0 笔） | 其余全部 |

`a1eSrc="shellReturn"` 的作用是把"这条现场来自壳返回"与"环里补写的现场"分开记，不混成一种。
折半腿里落在拆分入口上的笔数 `foldEntrySplit`＝0／1／1（合计 2），即"入口读的就是这一格"这一问
有 2 笔是靠壳返回现场答上的。判据腿把这三类计数钉成常量，跨带合计 `[拆分入口 4，折半入口侧 2，def 侧 0，空入口 0]`。

## 7 折半腿（延续 P5b8 的修正）

`shift` 桶 1120 笔，两问齐：喂 `lsr A` 的 A＝本格 `pre`（1120/1120）；喂它的那条入口指令读的正是这一格（1120/1120）。
`slot_decay_tail_81ca` 的折半在带内多数是 `0→0`：play1 724 笔里写入值为 0 的有 692 笔。
它不是逐帧衰减机制，这个措辞不再回退。

## 8 写入 ≠ 生效

从未喂到任何内核入口的写：fuzz 46/322、advL4 60/311、play1 64/879（合计 170/1512）。
两条腿负责：判据的「件登记⇄python 复算」，以及「在 p98 件里独立复算同数」。

## 9 复用峰值口径（本件口径已写明，与领域线待对账）

本件口径＝**同一条写行喂给内核的总笔数**，取三带 top3：
fuzz `100/32/22`（喂到 276 条写行）／advL4 `107/87/80`（251）／play1 `37/32/29`（815）。
同一条算式在已入库的 p98 通道件上现算得同一组数（两份独立件同值）。
领域线在飞的三个数 play1 `20/32/37`、fuzz `21/32/100` 与本件第三名不一致（本件 29／22，前两名一致）；
差异未解释，本台账不采用那两个数。另外 advL4 `87/80/107` 两边一致。

## 10 本批没证明什么

1. `tx` 桶的值来自 Y，但 **Y 从哪条指令来没追**（站 `ph$0826e`，体内 `ph$0826d tya`）。三带写入值恒 5 的原因未证。
2. `imm` 桶的立即数只观察到 0／2／3／4／5，**各自的玩法语义未证**（是计时器帧数还是距离档位，没有证据）。
3. **装载时机与派发条件未证**：本批只说清"这一笔值怎么算出来"，没说清"哪一帧、由哪条控制流让这条写手跑到"。
4. `$9E38` 内核入口的上游调度未闭合（bank7 `log$EC00–$ECFF` 谁发起逻辑 tick 仍未取证）。
5. 每带常量＝该带观察值集合，不外推；play1 的已发表窗口 `f>=3227`（桶直方 721/69/69/10）只属 play1，
   同一过滤式在 advL4 得 707、在 fuzz_long 得 0（其 kf 全域 369..2577），引"窗内 1620"必须连带号。
6. R-MOVE-1 数值律正确 ≠ Rust 已能复现玩家行走／滑行。数值律、参数来源、派发条件是三条独立证据链。

## 11 验收件与闸门

| 件 | 作用 |
|---|---|
| `tools/p99_dist7_val_stream.js` | 现产流采集器（`--selfcheck`；A/B 两跑逐字节；现产流不入库） |
| `tools/p99_dist7_val_channel.js` | 通道件裁剪器（V1／V2／V3／V4／V4b／V5／V6／V7／V8／V98 硬闸） |
| `evidence/p99_dist7_val_channel_tape_*.jsonl` | 三条 A 档通道件（入库） |
| `evidence/p99_dist7_val_check.py` | 判据 114 腿 FAIL=0；stdout 入 `evidence/p99_check_out.txt` |
| `evidence/p99_battery.py` | 变异电池 62 格：BASE1／CAUGHT57／REGISTER4／VACUOUS0／THROW0／BAD0；stdout 入 `evidence/p99_battery_out.txt` |
| `evidence/p99_recount.py` | 第⑥步独立复算（ROM md5 `b83eaf48d6047101ad604c830ba44e3a`，PRG 262144 字节） |
| `evidence/p99_runs.sh` | 总闸八步，末行 `ALL STEPS PASS` |
| `evidence/p99_bandset.txt` | 跑名册（带 帧预算 跨工具对照件） |

本批在自家量具里改掉的四处问题（都属于"工具说谎"类，先记下来）：

1. 通道件 V7 闸门原读 `noEntry` 变量，而该变量从声明起没有一处递增 ⇒ 闸门空转。
   改读真正记账的 `enMissing`。修完 `C17` 才有牙（清掉一笔 `carryIn` 的入口快照 ⇒ `FAIL V7`）。
2. `J24_dropRow` 用 `R[:2]+R[3:]` 造新表却没赋回 ⇒ 该变异从不生效（电池报 VACUOUS）。改成原地删。
3. `C08`/`C17`/`C18` 三处靶原先靠"第一条某站写行"猜，打不到 def 行（`C08` 改 X 而 play1 的 def 全是绝对,Y；
   `C18` 把 `pe` 加 1 常常撞上同值字节）。改为按通道件自身分类（`kind`⇄`def.q`）定位：
   `C08_eaY` 改 def 行 Y ⇒ `V5`；`C18_pe` 互换两条读数不同的 ROM 表读的 `pe` ⇒ `V6`。
4. 判据 stdout 里带 `件=<路径>`，A／B 两档 stdout 因此必然不同 ⇒ 去掉路径，档位横幅改走 stderr，
   ④ 才是真逐字节比较。
