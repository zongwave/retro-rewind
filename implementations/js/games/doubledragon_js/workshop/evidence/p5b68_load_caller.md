# P5b68 `$43,x` 低 7 装载事件的直接调用者归属

批次定位＝纯取证。零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，Rust 领域 crate 零改动，
golden／采集器／已发表判据工具／idiom 文档一字未动，sabotage 区零改动零 stage。
已发表件只读引用：`evidence/p5b51_static.json`（117 站静态名册）、`evidence/p5b52_*`
（bit7 侧向归属与装载块准入）、`evidence/p5b66_tag43_writers.md`（写手普查 101 站＋派发映射）、
`evidence/p5b67_load_source.md`（低 7 取值的生成形态与同槽边图；本批从它的 §4.5 分叉）、
`evidence/p5b9_motion_dispatch_routing.md`（候选派发模型与 M 集）、
`evidence/p5b10_*`／`evidence/p5b12_*`（定点干预与逻辑 tick 轴）。

## 1. 本批只答一条问题

P5b66 答了「`$43,x` 由谁写、写什么值、什么时候翻 bit7」，P5b67 答了「低 7 的取值由哪条链生成、
装载到生效隔几帧」。留着的问题是**控制流**：一笔装载发生的那一刻，CPU 是从哪条指令走到写手指令的。
P5b67 §4.5 已经把这个问题逼到墙角——`ph$184af` 装载 233 笔，而它的两个候选生产者
（`ph$184a5 ldy #$43`／`ph$184ab ldy #$45`）各执行 0 次，留下一句「窗口外还有第三条路径」。

本批因此只取一条可数的证据：**每笔装载发生当场，机器栈顶第 0 层的返回址**，
按已发表的 `ret$xxxx` 记法给每笔装载挂上直接调用者。于是「谁把控制流送到这个站」
从反汇编推断变成一张可复算的表。

**调用者的定义钉死三件事**（否则与已发表表永远差 1）：

1. 6502 的 JSR 压的是 `JSR 址 + 2`（本核 `core/cpu/mos6502.js` 的 `case "jsr"` 与编译产物
   `game/gen/dd2.prg.gen.js` 的 `jsr` 段同形：fetch 完低字节后 pc 正好停在 JSR 址+2）
   ⇒ **JSR 逻辑址 = 栈上字 ra − 2**。
2. 键的形状是 `ret$<ra>@ph$<造这一帧的那条指令自己的 phys>`。
   ★不要与 `motion_paramlife`／`motion_tick_k` 里的 `@ph$physOf(ra+1)` 混用——
   那个 `@ph$` 印的是 RTS 的续跑址，本批印的是造帧指令自己的地址。
3. 只统计第 0 层（人造帧情形另看第 1 层，且第 1 层同样要过机器级判据）。
   往上数会撞上栈上残留值：P5b10 在 `motion_gate` 上吃过「错位一格读出假 `ret$c206`，
   而 `ph$1c204` 的真实指令是 INY」的亏。第 2 层及更深只登记，不当证人。

**明确不在本批射程**：谁决定走这条路（那是 P5b9／P5b10 的路由与干预）；取值的生成形态（P5b67）；
bit7 侧向归属与位侧形态（P5b52）；装载值的玩法语义。全部读数一律共现，不给因果。

## 2. 五条通道与四条口径

| 通道 | 站位／口径 | 用来定什么 |
|---|---|---|
| ① 写流 | `bus.write` 捕 `$43..$49`；写指令起始 PC 按「已证指令边界＋指令长度＋SPEC 写形态」三件事同时成立回解（同 P5b66／P5b67）；`unres`／`ambig` 必须为 0 | 站点、写前写后值、低 7 变化边 |
| ② ★栈通道（本批新增） | 写事件当场读 `sp+1`/`sp+2` 得第 0 层字 ra，**当场**判它由什么造出来：`jsr*`（ra−2 当前映射页操作码＝$20 且操作数拼出的目标自洽）／`bridge`（ra−2 是 jmp／jmpi 且下一条正好是 rts）／`bankDrift`／`noFrame`／`noRa` | 直接调用者键、帧种类 |
| ③ ★JSR 名册钩（独立于栈的第二条观测） | 把**全部**「已证指令边界上的 JSR」1385 站装进 `cpu.compiled[ph]`，每次执行登记 `{ra, 序号线, X}`；栈通道说是 JSR 帧的，这里必须有执行记录 | 反证假归属（无记录必须给出机器理由） |
| ④ ★影子栈（第三条通道，只登记不当硬闸） | 全部已证边界上的 JSR／RTS／RTI 装钩，JSR 压 ra、RTS 弹、RTI 清空；写事件当场比影子栈顶 vs 机器栈顶 | 帧所有权旁证；四带 RTS 弹栈 116657 次遇到空栈 ⇒ 只做登记 |
| ⑤ ★ambient route | `ph$080b0` 首读／`ph$080c7` 落点（站位同 P5b66 勘正后、P5b67 通道③）；写事件当场登记「同槽最近一次派发读到的 raw7 与落点 handler」 | 第 0 层帧经常属于跳板例程，光有 JSR 址读不出领域含义，必须配「当时正派发哪个 handler」 |

四条口径（都是本轮踩过之后钉的）：

- **返回址恒等**：见 §1 第 1 条。
- **名册查找必须在写事件当场做**：`cpu.physOf` 依赖当时的 bank 映射，留到收尾算会得出假
  「查无此边界」（本轮一度出现 5 笔假阳性）。名册三态 `rosN`／`rosHook`／`rosRun` 现在随写事件进 jsonl。
- **★phys→逻辑反解不能用奇偶快捷式**：MMC3 有四个 8K 槽（`$8000`/`$A000`/`$C000`/`$E000`），
  phys 只带「页＋页内偏移」，已发表的 `p2log(ph) = (b&1 ? $A000 : $8000) + off` 只对前两槽成立。
  DD2 大量顶层代码跑在固定槽里，奇偶式把 `ph$1ed39` 反解成 `$ad39`。
  量具改用 `logNow(ph)`（问 `ours.mmc3.prg` 的当前映射）；证人层只核「页内偏移逐位相同＋
  `ra−2` 落在程序窗口」（`slot_logs()` 给四个候选槽）。
  影响面不是边角：四带 JSR 钩执行里落在后两个槽的次数是 235607／371352／524559／754664
  （带 0 的 JSR 钩执行总数 441420）⇒ 过半 JSR 执行的槽位反解与奇偶式不同。
  修好后带 1 的通道有记录从 842 笔涨到 852 笔、无记录从 98 降到 88。
- **全带 vs 发布窗**：调用者表 `n`/值/槽＝全带有效装载，`win`/`low7`＝发布窗内；
  站级 `n`/`win`/`winLd`/`rmwRead` 四栏仍按原始写事件记（与 P5b66／P5b67 普查可比）。
  RMW 读回写不是一次装载（P5b47 已证一次执行在总线留两笔写、第一笔 `post==pre`），
  单列 `rmwSkip`，不进调用者表与值直方图。
## 3. 读数

四带＝带 0 `tape_play1`（发布窗自 f=3227）／带 1 `tape_long`（f=0 起）／带 2 `tape_advance_p1`
（f=0 起，半独立带：`play1` 加两处 poke，f<4000 段与带 0 同源）／带 3 `tape_bot9`（f=0 起）。
带 1/2/3 的发布窗自 f=0，所以 boot 段在它们那侧算窗内数据（与 P5b67 同口径）。
事件流四带合计 29288 条（写 4891／派发 24397），起始 PC 回解未解 0／歧义 0；单调序号线各带末端 2861／5141／7039／14247。

下面五张表全部由 `evidence/p5b68_tables.py` **只读入库钉档**（`p5b68_pin_band{0..3}.json`）现算，
不读事件级 jsonl（后者不入库）——这样本文每张表都能从仓库里的归档件复算。

## T0 帧种类总账（每格＝带0/带1/带2/带3 的**发布窗内**有效装载笔数；口径＝pin.relWin）
帧种类 | 四带分布 | 合计 | 其中低 7 真变化
| bridge:jsr | 12/90/13/192 | 307 | 307 |
| jsr:other | 12/23/24/44 | 103 | 103 |
| jsr:sameRoutine | 221/357/386/1048 | 2012 | 565 |
| jsr:toTrampoline | 225/560/311/1275 | 2371 | 1401 |
| noFrame | 0/0/1/0 | 1 | 1 |
| noRa | 0/0/3/0 | 3 | 2 |
| **合计** | 470/1030/738/2559 | 4797 | 2379 |

## T1 帧种类 × 站点（**全带**有效装载，四带合并；Σ调用者＝该站有效装载）
| 站 | 例程 | 写手指令 | bridge:jsr | jsr:other | jsr:sameRoutine | jsr:toTrampoline | noFrame | noRa | 合计 | 站级原始写事件四带合计 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ph$0a02a | slot_reset_deactivate_a026 | sta  | 0 | 0 | 1416 | 0 | 0 | 0 | 1416 | 1416 |
| ph$081d7 | slot_decay_tail_81ca | sta  | 0 | 0 | 0 | 772 | 0 | 0 | 772 | 772 |
| ph$09fb3 | stream_strip_high_9fb1 | sta  | 0 | 0 | 0 | 315 | 0 | 0 | 315 | 315 |
| ph$1816d | slot_pre_state1_8164 | sta  | 296 | 0 | 0 | 0 | 0 | 0 | 296 | 296 |
| ph$184af | slot_selector_a_845c | sty  | 0 | 0 | 0 | 233 | 0 | 0 | 233 | 233 |
| ph$1322d | flip_toggle_b21a | sta  | 0 | 0 | 204 | 0 | 0 | 0 | 204 | 204 |
| ph$13139 | behav_typestream_load_b126 | sta  | 0 | 0 | 154 | 0 | 0 | 0 | 154 | 154 |
| ph$12a00 | behave_main_a994 | sta  | 0 | 0 | 0 | 135 | 0 | 0 | 135 | 135 |
| ph$08d99 | state15_init_8d91 | sta  | 0 | 0 | 0 | 117 | 0 | 0 | 117 | 117 |
| ph$0af90 | cond_state_pick_af63 | sta  | 0 | 0 | 0 | 108 | 0 | 0 | 108 | 108 |
| ph$0868d | anim6_timer_866b | sta  | 0 | 0 | 0 | 76 | 0 | 0 | 76 | 76 |
| ph$1300e | behave5_stage_dispatch_afef | sta  | 0 | 0 | 0 | 74 | 0 | 0 | 74 | 74 |
| ph$13217 | flip_reset_gate_b203 | sta  | 0 | 0 | 0 | 72 | 0 | 0 | 72 | 72 |
| ph$0ae63 | sprite_attr_dispatch_patch | inc (RMW 形) | 0 | 0 | 70 | 0 | 0 | 0 | 70 | 140 |
| ph$1038a | script_state_switch_8318 | sta  | 0 | 64 | 0 | 0 | 0 | 0 | 64 | 64 |
| ph$1315e | behave8_flip_rearm_b13c | sta  | 0 | 0 | 0 | 56 | 0 | 0 | 56 | 56 |
| ph$08765 | anim9_hold_8740 | sta  | 0 | 0 | 0 | 55 | 0 | 0 | 55 | 55 |
| ph$087b3 | state26_gate_876b | sta  | 0 | 0 | 0 | 52 | 0 | 0 | 52 | 52 |
| ph$0af24 | state_zero_window_aeeb | sta  | 0 | 0 | 0 | 50 | 0 | 0 | 50 | 50 |
| ph$086f4 | anim8_timer_86d7 | sta  | 0 | 0 | 0 | 39 | 0 | 0 | 39 | 39 |
| ph$130b2 | sub_geom_band_b075 | sta  | 0 | 0 | 0 | 35 | 0 | 0 | 35 | 35 |
| ph$086d1 | anim7_timer_86b2 | sta  | 0 | 0 | 0 | 33 | 0 | 0 | 33 | 33 |
| ph$08717 | anim7_relay18_86fa | sta  | 0 | 0 | 0 | 32 | 0 | 0 | 32 | 32 |
| ph$0873a | anim8_relay18_871d | sta  | 0 | 0 | 0 | 31 | 0 | 0 | 31 | 31 |
| ph$0afbb | state_byte_immediate_afb5 | sta  | 0 | 0 | 0 | 31 | 0 | 0 | 31 | 31 |
| ph$10364 | script_state_switch_8318 | sta  | 0 | 29 | 0 | 0 | 0 | 0 | 29 | 29 |
| ph$13795 | engage_state_net_b716 | sta  | 0 | 0 | 28 | 0 | 0 | 0 | 28 | 28 |
| ph$1d7fb | zp_clear_dd_dead_d7f7 | sta  | 0 | 0 | 28 | 0 | 0 | 0 | 28 | 28 |
| ph$192fd | slot_stream_spawn_92f7 | sta  | 0 | 0 | 23 | 0 | 0 | 0 | 23 | 23 |
| ph$1378e | engage_state_net_b716 | sta  | 0 | 0 | 19 | 0 | 0 | 0 | 19 | 19 |
| ph$08589 | slot_offset_level_8542 | sta  | 0 | 0 | 0 | 14 | 0 | 0 | 14 | 14 |
| ph$12a4e | timer_stage0_aa39 | sta  | 0 | 0 | 0 | 13 | 0 | 0 | 13 | 13 |
| ph$19371 | slot_stream_spawn_92f7 | sta  | 0 | 0 | 13 | 0 | 0 | 0 | 13 | 13 |
| ph$13859 | timer_pair_gate_b83c | sta  | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 11 |
| ph$087a7 | state26_gate_876b | sta  | 0 | 0 | 0 | 10 | 0 | 0 | 10 | 10 |
| ph$1037e | script_state_switch_8318 | sta  | 0 | 9 | 0 | 0 | 0 | 0 | 9 | 9 |
| ph$104f8 | scene_slot_init_84ca | sta  | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 9 |
| ph$1ef62 | attract_park_loop_ef1f | sta  | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 8 |
| ph$195c2 | player_spawn_init_95ad | sta  | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 7 |
| ph$195c4 | player_spawn_init_95ad | sta  | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 7 |
| ph$13780 | engage_state_net_b716 | sta  | 0 | 0 | 6 | 0 | 0 | 0 | 6 | 6 |
| ph$1817d | slot_pre_state0_8176 | sta  | 6 | 0 | 0 | 0 | 0 | 0 | 6 | 6 |
| ph$0afae | facing_xor_state_af97 | sta  | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 5 |
| ph$104c7 | cam_pair_dist_846f | sta  | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 5 |
| ph$1935f | slot_stream_spawn_92f7 | sta  | 0 | 0 | 0 | 0 | 1 | 3 | 4 | 4 |
| ph$1ef6d | attract_park_loop_ef1f | sta  | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 4 |
| ph$08a5a | slot_reset_motion_8a51 | sta  | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 3 |
| ph$0934c | state28_partnerlock_9321 | sta  | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 3 |
| ph$09379 | state28_partnerlock_9321 | sta  | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 3 |
| ph$0a27a | partner_load_a22b | sta  | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 3 |
| ph$0a286 | partner_load_a22b | sta  | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 3 |
| ph$138a3 | timer_pair_gate_b83c | sta  | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 3 |
| ph$182aa | window_state3b_8286 | sty  | 3 | 0 | 0 | 0 | 0 | 0 | 3 | 3 |
| ph$182f1 | state4f5x_classifier_82cb | sty  | 3 | 0 | 0 | 0 | 0 | 0 | 3 | 3 |
| ph$185e6 | slot_engage_85aa | sta  | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 3 |
| ph$1d1a1 | enemy_spawn_sweep_d140 | sta  | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 3 |
| ph$09480 | state50_handoff_9423 | sta  | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 2 |
| ph$0af35 | state_pos_neg_branch_af2b | sta  | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 2 |
| ph$12b28 | pair_behav_init_ab16 | sta  | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 2 |
| ph$12f4e | behave3_partner_hold_af3a | sta  | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 2 |
| ph$181ca | state_write_table_81ca | sta  | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 2 |
| ph$094e3 | state51_handoff_94a7 | sta  | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 1 |
| ph$09872 | state5b_countdown_985d | sta  | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 1 |
| ph$1029a | script_state_gate_8279 | sta  | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 1 |

## T2 站点 × 直接调用者（四带合并，按全带有效装载降序；win／low7 为发布窗内）
| 站 | 直接调用者键 | 帧种类 | 目标例程 | n(全带) | win | low7 | 写入值（≤5 种） | 槽分布 | 装载时刻 ambient handler |
|---|---|---|---|---|---|---|---|---|---|
| ph$081d7 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 772 | 769 | 0 | 128×772 | s0:327 s1:20 s2:245 s3:180 | slot_decay_tail_81ca:769 |
| ph$0a02a | `ret$81f8@ph$081f6` | jsr:sameRoutine | slot_reset_deactivate_a026 | 619 | 619 | 0 | 129×619 | s0:231 s2:218 s3:170 | slot_restart_tail_81f2:619 |
| ph$1816d | `ret$8039@ph$18037+bridge@ph$180a0` | bridge:jsr | — | 296 | 295 | 295 | 1×296 | s0:296 | slot_decay_tail_81ca:295 |
| ph$0a02a | `ret$8c8c@ph$08c8a` | jsr:sameRoutine | slot_reset_deactivate_a026 | 187 | 187 | 0 | 173×187 | s0:113 s2:55 s3:19 | slot_stream_arm_8c86:187 |
| ph$184af | `ret$8185@ph$18183` | jsr:toTrampoline | slot_target_gate_842b | 169 | 169 | 169 | 51×105 45×62 47×2 | s0:169 | slot_restart_tail_81f2:169 |
| ph$09fb3 | `ret$8cd2@ph$08cd0` | jsr:toTrampoline | slot_stream_countdown_9f98 | 160 | 160 | 160 | 0×160 | s0:95 s2:48 s3:17 | slot_stream_arm_8c86:160 |
| ph$13139 | `ret$b0bf@ph$130bd` | jsr:sameRoutine | behav_typestream_load_b126 | 140 | 140 | 140 | 45×75 61×38 56×15 67×9 51×2 | s2:90 s3:50 | slot_decay_tail_81ca:127 slot_restart_tail_81f2:13 |
| ph$12a00 | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 135 | 133 | 133 | 1×135 | s2:71 s3:64 | slot_decay_tail_81ca:105 slot_timer_preset_825c:26 |
| ph$09fb3 | `ret$a389@ph$0a387` | jsr:toTrampoline | slot_stream_countdown_9f98 | 124 | 123 | 123 | 0×120 127×4 | s0:110 s2:10 s3:4 | state15_init_8d91:101 state1f_relay_90aa:8 |
| ph$08d99 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 117 | 117 | 0 | 179×117 | s0:115 s3:2 | state15_init_8d91:117 |
| ph$1322d | `ret$b013@ph$13011` | jsr:sameRoutine | flip_toggle_b21a | 116 | 116 | 116 | 0×116 | s2:77 s3:39 | slot_restart_tail_81f2:116 |
| ph$1322d | `ret$b073@ph$13071` | jsr:sameRoutine | flip_toggle_b21a | 86 | 86 | 86 | 0×86 | s2:30 s3:56 | slot_restart_tail_81f2:86 |
| ph$0a02a | `ret$8671@ph$0866f` | jsr:sameRoutine | slot_reset_deactivate_a026 | 81 | 81 | 0 | 146×81 | s0:42 s1:10 s2:22 s3:7 | anim6_timer_866b:81 |
| ph$0868d | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 76 | 76 | 76 | 0×76 | s0:37 s1:10 s2:22 s3:7 | anim6_timer_866b:76 |
| ph$1300e | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 74 | 74 | 34 | 1×74 | s2:39 s3:35 | slot_restart_tail_81f2:40 slot_decay_tail_81ca:34 |
| ph$13217 | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 72 | 72 | 72 | 1×72 | s2:57 s3:15 | slot_decay_tail_81ca:52 slot_timer_preset_825c:20 |
| ph$0af90 | `ret$b12b@ph$0b129` | jsr:toTrampoline | attr_vector_jmpi | 66 | 66 | 66 | 20×37 22×29 | s0:59 s1:7 | slot_restart_tail_81f2:30 slot_decay_tail_81ca:15 |
| ph$0a02a | `ret$8771@ph$0876f` | jsr:sameRoutine | slot_reset_deactivate_a026 | 64 | 64 | 0 | 153×64 | s0:42 s1:10 s2:6 s3:6 | state26_gate_876b:64 |
| ph$1038a | `ret$80c5@ph$100c3` | jsr:other | script_neg_delta_82ed | 64 | 64 | 64 | 25×64 | s0:42 s1:10 s2:6 s3:6 | pose7scale_b_8803:28 pose7scale_a_87bf:26 |
| ph$184af | `ret$8174@ph$18172` | jsr:toTrampoline | slot_target_gate_842b | 64 | 64 | 64 | 45×51 51×10 47×3 | s0:64 | slot_decay_tail_81ca:64 |
| ph$0a02a | `ret$8746@ph$08744` | jsr:sameRoutine | slot_reset_deactivate_a026 | 63 | 63 | 0 | 152×63 | s0:39 s1:2 s2:9 s3:13 | anim9_hold_8740:63 |
| ph$1315e | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 56 | 56 | 22 | 1×56 | s2:45 s3:11 | slot_restart_tail_81f2:34 slot_decay_tail_81ca:22 |
| ph$08765 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 55 | 55 | 55 | 0×55 | s0:39 s1:2 s2:4 s3:10 | anim9_hold_8740:55 |
| ph$087b3 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 52 | 52 | 52 | 18×52 | s0:40 s1:10 s2:1 s3:1 | state26_gate_876b:52 |
| ph$0a02a | `ret$8262@ph$08260` | jsr:sameRoutine | slot_reset_deactivate_a026 | 50 | 50 | 0 | 130×50 | s2:32 s3:18 | slot_timer_preset_825c:50 |
| ph$0ae63 | `ret$ae02@ph$0ae00` | jsr:sameRoutine | sprite_attr_dispatch_patch | 43 | 43 | 43 | 21×23 23×20 | s0:38 s1:5 | slot_restart_tail_81f2:17 slot_stream_arm_8c86:11 |
| ph$0af90 | `ret$afe9@ph$0afe7` | jsr:toTrampoline | attr_vector_jmpi | 42 | 42 | 42 | 20×35 22×7 | s2:27 s3:15 | slot_decay_tail_81ca:16 slot_restart_tail_81f2:12 |
| ph$086f4 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 39 | 39 | 39 | 0×39 | s0:19 s1:4 s2:11 s3:5 | anim8_timer_86d7:39 |
| ph$0a02a | `ret$86dd@ph$086db` | jsr:sameRoutine | slot_reset_deactivate_a026 | 39 | 39 | 0 | 149×39 | s0:19 s1:4 s2:11 s3:5 | anim8_timer_86d7:39 |
| ph$0a02a | `ret$8f0b@ph$08f09` | jsr:sameRoutine | slot_reset_deactivate_a026 | 38 | 38 | 0 | 189×38 | s2:19 s3:19 | stream_pair_select_8f05:38 |
| ph$130b2 | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 35 | 35 | 35 | 1×35 | s2:2 s3:33 | slot_decay_tail_81ca:35 |
| ph$086d1 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 33 | 33 | 33 | 0×33 | s0:11 s1:3 s2:12 s3:7 | anim7_timer_86b2:33 |
| ph$0a02a | `ret$86b8@ph$086b6` | jsr:sameRoutine | slot_reset_deactivate_a026 | 33 | 33 | 0 | 148×33 | s0:11 s1:3 s2:12 s3:7 | anim7_timer_86b2:33 |
| ph$0af24 | `ret$b12b@ph$0b129` | jsr:toTrampoline | attr_vector_jmpi | 33 | 33 | 33 | 26×23 22×10 | s0:24 s1:9 | slot_decay_tail_81ca:14 slot_restart_tail_81f2:13 |
| ph$08717 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 32 | 32 | 32 | 24×32 | s0:20 s1:1 s2:4 s3:7 | anim7_relay18_86fa:32 |
| ph$0a02a | `ret$8700@ph$086fe` | jsr:sameRoutine | slot_reset_deactivate_a026 | 32 | 32 | 0 | 150×32 | s0:20 s1:1 s2:4 s3:7 | anim7_relay18_86fa:32 |
| ph$0873a | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 31 | 31 | 31 | 24×31 | s0:19 s1:1 s2:5 s3:6 | anim8_relay18_871d:31 |
| ph$09fb3 | `ret$8f26@ph$08f24` | jsr:toTrampoline | slot_stream_countdown_9f98 | 31 | 31 | 31 | 0×31 | s2:19 s3:12 | stream_pair_select_8f05:31 |
| ph$0a02a | `ret$8723@ph$08721` | jsr:sameRoutine | slot_reset_deactivate_a026 | 31 | 31 | 0 | 151×31 | s0:19 s1:1 s2:5 s3:6 | anim8_relay18_871d:31 |
| ph$0a02a | `ret$8e52@ph$08e50` | jsr:sameRoutine | slot_reset_deactivate_a026 | 29 | 29 | 0 | 184×29 | s2:22 s3:7 | knockback_state19_8e4c:29 |
| ph$10364 | `ret$80c5@ph$100c3` | jsr:other | script_neg_delta_82ed | 29 | 29 | 29 | 18×29 | s0:2 s2:21 s3:6 | knockback_state19_8e4c:27 slot_init_tail_b_83ad:2 |
| ph$0a02a | `ret$8809@ph$08807` | jsr:sameRoutine | slot_reset_deactivate_a026 | 28 | 28 | 0 | 155×28 | s0:25 s1:3 | pose7scale_b_8803:28 |
| ph$1d7fb | `ret$ed3b@ph$1ed39` | jsr:sameRoutine | zp_clear_dd_dead_d7f7 | 28 | 21 | 21 | 0×28 | s0:4 s1:4 s2:4 s3:4 s4:4 s5:4 s6:4 |  |
| ph$0ae63 | `ret$ae1f@ph$0ae1d` | jsr:sameRoutine | sprite_attr_dispatch_patch | 27 | 27 | 27 | 21×16 23×11 | s2:16 s3:11 | slot_decay_tail_81ca:12 slot_restart_tail_81f2:10 |
| ph$0a02a | `ret$87c5@ph$087c3` | jsr:sameRoutine | slot_reset_deactivate_a026 | 26 | 26 | 0 | 154×26 | s0:16 s1:7 s2:2 s3:1 | pose7scale_a_87bf:26 |
| ph$0afbb | `ret$b12b@ph$0b129` | jsr:toTrampoline | attr_vector_jmpi | 24 | 24 | 24 | 27×23 28×1 | s0:21 s1:3 | slot_decay_tail_81ca:10 slot_restart_tail_81f2:10 |
| ph$0af24 | `ret$afe9@ph$0afe7` | jsr:toTrampoline | attr_vector_jmpi | 17 | 17 | 17 | 22×17 | s0:2 s2:5 s3:10 | slot_restart_tail_81f2:8 slot_decay_tail_81ca:6 |
| ph$13795 | `ret$b1a8@ph$131a6` | jsr:sameRoutine | engage_state_net_b716 | 16 | 16 | 16 | 2×16 | s2:12 s3:4 | slot_restart_tail_81f2:14 slot_decay_tail_81ca:2 |
| ph$0a02a | `ret$8a63@ph$08a61` | jsr:sameRoutine | slot_reset_deactivate_a026 | 15 | 15 | 0 | 166×15 | s2:8 s3:7 | slot_service_main_8a5d:15 |
| ph$1378e | `ret$a99b@ph$12999` | jsr:sameRoutine | engage_state_net_b716 | 15 | 15 | 15 | 2×15 | s2:9 s3:6 | slot_restart_tail_81f2:8 slot_decay_tail_81ca:7 |
| ph$08589 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 14 | 14 | 14 | 0×14 | s2:4 s3:10 | slot_offset_level_8542:14 |
| ph$0a02a | `ret$8548@ph$08546` | jsr:sameRoutine | slot_reset_deactivate_a026 | 14 | 14 | 0 | 141×14 | s2:4 s3:10 | slot_offset_level_8542:14 |
| ph$13139 | `ret$b108@ph$13106` | jsr:sameRoutine | behav_typestream_load_b126 | 14 | 14 | 14 | 56×14 | s2:12 s3:2 | slot_restart_tail_81f2:13 slot_decay_tail_81ca:1 |
| ph$192fd | `ret$8fba@ph$18fb8` | jsr:sameRoutine | slot_stream_spawn_92f7 | 14 | 12 | 9 | 0×14 | s2:7 s3:7 | slot_service_main_8a5d:4 state59_relay_97fb:3 |
| ph$12a4e | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 13 | 13 | 3 | 1×13 | s2:4 s3:9 | slot_restart_tail_81f2:10 slot_decay_tail_81ca:3 |
| ph$13795 | `ret$a99b@ph$12999` | jsr:sameRoutine | engage_state_net_b716 | 12 | 12 | 12 | 2×12 | s2:7 s3:5 | slot_restart_tail_81f2:8 slot_decay_tail_81ca:4 |
| ph$13859 | `ret$aa85@ph$12a83` | jsr:sameRoutine | timer_pair_gate_b83c | 11 | 11 | 11 | 13×8 2×3 | s2:3 s3:8 | slot_restart_tail_81f2:11 |
| ph$087a7 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 10 | 10 | 10 | 38×10 | s2:5 s3:5 | state26_gate_876b:10 |
| ph$19371 | `ret$8fba@ph$18fb8` | jsr:sameRoutine | slot_stream_spawn_92f7 | 10 | 8 | 0 | 0×10 | s2:5 s3:5 | state59_relay_97fb:3 slot_service_main_8a5d:2 |
| ph$0a02a | `ret$90b0@ph$090ae` | jsr:sameRoutine | slot_reset_deactivate_a026 | 9 | 9 | 0 | 195×9 | s2:6 s3:3 | state1f_relay_90aa:9 |
| ph$0a02a | `ret$97d1@ph$097cf` | jsr:sameRoutine | slot_reset_deactivate_a026 | 9 | 9 | 0 | 216×9 | s0:4 s2:3 s3:2 | state58_arm_97cb:9 |
| ph$1037e | `ret$80c5@ph$100c3` | jsr:other | script_neg_delta_82ed | 9 | 9 | 9 | 101×3 106×3 107×3 | s4:6 s5:3 | state72_table_9a9e:3 state70_snd_9a31:3 |
| ph$104f8 | `ret$80b9@ph$100b7` | jsr:sameRoutine | scene_slot_init_84ca | 9 | 9 | 9 | 88×9 | s0:4 s2:3 s3:2 | slot_restart_tail_81f2:3 slot_decay_tail_81ca:3 |
| ph$0a02a | `ret$8d14@ph$08d12` | jsr:sameRoutine | slot_reset_deactivate_a026 | 8 | 8 | 0 | 175×5 187×3 | s0:8 | state12_relay_8d0e:5 jmp_state12_8ed5:3 |
| ph$1ef62 | `ret$ed72@ph$1ed70` | jsr:sameRoutine | attract_park_loop_ef1f | 8 | 6 | 0 | 0×8 | s0:4 s1:4 |  |
| ph$0afbb | `ret$ae37@ph$0ae35` | jsr:toTrampoline | attr_vector_jmpi | 7 | 7 | 7 | 27×5 33×2 | s0:5 s3:2 | slot_decay_tail_81ca:5 slot_restart_tail_81f2:2 |
| ph$195c2 | `ret$880b@ph$18809` | jsr:sameRoutine | player_spawn_init_95ad | 7 | 6 | 2 | 0×7 | s0:7 | state26_gate_876b:1 slot_decay_tail_81ca:1 |
| ph$195c4 | `ret$880b@ph$18809` | jsr:sameRoutine | player_spawn_init_95ad | 7 | 6 | 0 | 0×7 | s1:7 |  |
| ph$0a02a | `ret$8905@ph$08903` | jsr:sameRoutine | slot_reset_deactivate_a026 | 6 | 6 | 0 | 159×6 | s2:4 s3:2 | pose7_refresh2_88ff:6 |
| ph$13780 | `ret$a99b@ph$12999` | jsr:sameRoutine | engage_state_net_b716 | 6 | 6 | 6 | 13×6 | s2:1 s3:5 | slot_restart_tail_81f2:4 slot_decay_tail_81ca:2 |
| ph$1817d | `ret$8039@ph$18037+bridge@ph$180a0` | bridge:jsr | — | 6 | 6 | 6 | 0×6 | s0:6 | slot_restart_tail_81f2:6 |
| ph$0afae | `ret$ae37@ph$0ae35` | jsr:toTrampoline | attr_vector_jmpi | 5 | 5 | 5 | 31×5 | s2:3 s3:2 | anim9_hold_8740:5 |
| ph$104c7 | `ret$80c2@ph$100c0` | jsr:sameRoutine | cam_pair_dist_846f | 5 | 5 | 5 | 38×5 | s2:3 s3:2 | state58_arm_97cb:5 |
| ph$192fd | `ret$8a48@ph$18a46` | jsr:sameRoutine | slot_stream_spawn_92f7 | 5 | 5 | 3 | 0×5 | s2:3 s3:2 | slot_service_main_8a5d:3 slot_decay_tail_81ca:2 |
| ph$0a02a | `ret$9801@ph$097ff` | jsr:sameRoutine | slot_reset_deactivate_a026 | 4 | 3 | 0 | 217×4 | s2:4 | state59_relay_97fb:3 |
| ph$1378e | `ret$b1a8@ph$131a6` | jsr:sameRoutine | engage_state_net_b716 | 4 | 4 | 4 | 2×4 | s2:4 | slot_restart_tail_81f2:2 slot_decay_tail_81ca:2 |
| ph$192fd | `ret$8b20@ph$18b1e` | jsr:sameRoutine | slot_stream_spawn_92f7 | 4 | 4 | 4 | 0×4 | s2:2 s3:2 | slot_service_main_8a5d:4 |
| ph$1ef6d | `ret$ed72@ph$1ed70` | jsr:sameRoutine | attract_park_loop_ef1f | 4 | 3 | 3 | 89×4 | s2:4 |  |
| ph$08a5a | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 3 | 3 | 3 | 0×3 | s0:3 | slot_reset_motion_8a51:3 |
| ph$0934c | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 3 | 3 | 3 | 127×3 | s2:2 s3:1 | anim9_hold_8740:3 |
| ph$09379 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 3 | 3 | 3 | 87×3 | s0:3 | state28_partnerlock_9321:3 |
| ph$0a02a | `ret$9333@ph$09331` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 206×3 | s0:3 | state28_partnerlock_9321:3 |
| ph$0a02a | `ret$9790@ph$0978e` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 215×3 | s0:3 | partner_gate_table_978a:3 |
| ph$0a02a | `ret$9939@ph$09937` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 229×3 | s4:2 s5:1 | state60_65_countdown_9933:3 |
| ph$0a02a | `ret$9a4b@ph$09a49` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 234×3 | s4:2 s5:1 | state70_snd_9a31:3 |
| ph$0a02a | `ret$9a83@ph$09a81` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 235×3 | s4:2 s5:1 | state71_snd_9a7d:3 |
| ph$0a02a | `ret$9ac3@ph$09ac1` | jsr:sameRoutine | slot_reset_deactivate_a026 | 3 | 3 | 0 | 236×3 | s4:2 s5:1 | state72_table_9a9e:3 |
| ph$0a27a | `ret$97d4@ph$097d2` | jsr:sameRoutine | partner_load_a22b | 3 | 3 | 3 | 26×3 | s4:2 s5:1 | clear_visible_bits:3 |
| ph$0a286 | `ret$97d4@ph$097d2` | jsr:sameRoutine | partner_load_a22b | 3 | 3 | 3 | 108×3 | s4:2 s5:1 | clear_visible_bits:3 |
| ph$138a3 | `ret$aa85@ph$12a83` | jsr:sameRoutine | timer_pair_gate_b83c | 3 | 3 | 3 | 1×3 | s3:3 | slot_timer_preset_825c:3 |
| ph$182aa | `ret$8039@ph$18037+bridge@ph$180a0` | bridge:jsr | — | 3 | 3 | 3 | 59×3 | s0:3 | anim6_timer_866b:3 |
| ph$182f1 | `ret$8039@ph$18037+bridge@ph$180a0` | bridge:jsr | — | 3 | 3 | 3 | 80×2 81×1 | s0:3 | partner_gate_table_978a:3 |
| ph$185e6 | `ret$84be@ph$184bc` | jsr:sameRoutine | slot_engage_85aa | 3 | 3 | 3 | 78×3 | s0:3 | slot_restart_tail_81f2:2 slot_decay_tail_81ca:1 |
| ph$1935f | `(noRa)` | noRa | — | 3 | 3 | 2 | 127×3 | s4:2 s5:1 | clear_visible_bits:1 state60_65_countdown_9933:1 |
| ph$19371 | `ret$8b20@ph$18b1e` | jsr:sameRoutine | slot_stream_spawn_92f7 | 3 | 3 | 0 | 0×3 | s2:1 s3:2 | slot_service_main_8a5d:3 |
| ph$1d1a1 | `ret$8eed@ph$18eeb` | jsr:sameRoutine | enemy_spawn_sweep_d140 | 3 | 3 | 3 | 37×3 | s0:3 | state58_arm_97cb:3 |
| ph$09480 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 2 | 2 | 2 | 30×2 | s2:1 s3:1 | clear_visible_bits:2 |
| ph$0a02a | `ret$83b3@ph$083b1` | jsr:sameRoutine | slot_reset_deactivate_a026 | 2 | 2 | 0 | 136×2 | s0:2 | slot_init_tail_b_83ad:2 |
| ph$0a02a | `ret$88a3@ph$088a1` | jsr:sameRoutine | slot_reset_deactivate_a026 | 2 | 2 | 0 | 158×2 | s2:1 s3:1 | pose7_bfstate_889d:2 |
| ph$0a02a | `ret$8972@ph$08970` | jsr:sameRoutine | slot_reset_deactivate_a026 | 2 | 2 | 0 | 161×2 | s3:2 | pose7_timer_b_896c:2 |
| ph$0a02a | `ret$924d@ph$0924b` | jsr:sameRoutine | slot_reset_deactivate_a026 | 2 | 2 | 0 | 203×2 | s2:2 | state06_watch_9247:2 |
| ph$0a02a | `ret$9429@ph$09427` | jsr:sameRoutine | slot_reset_deactivate_a026 | 2 | 2 | 0 | 208×2 | s0:2 | state50_handoff_9423:2 |
| ph$0af35 | `ret$afe9@ph$0afe7` | jsr:toTrampoline | attr_vector_jmpi | 2 | 2 | 2 | 26×2 | s2:1 s3:1 | knockback_state19_8e4c:2 |
| ph$12b28 | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 2 | 2 | 2 | 1×2 | s2:1 s3:1 | slot_decay_tail_81ca:2 |
| ph$12f4e | `ret$a21e@ph$1221c` | jsr:toTrampoline | gate11_ladder_dispatch_a92f | 2 | 2 | 2 | 75×2 | s2:2 | slot_restart_tail_81f2:2 |
| ph$1322d | `ret$aeeb@ph$12ee9` | jsr:sameRoutine | flip_toggle_b21a | 2 | 2 | 2 | 0×2 | s2:1 s3:1 | slot_decay_tail_81ca:2 |
| ph$181ca | `ret$8251@ph$1824f` | jsr:sameRoutine | state_write_table_81ca | 2 | 2 | 2 | 8×2 | s0:2 | state15_init_8d91:2 |
| ph$094e3 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 1 | 1 | 1 | 31×1 | s2:1 | clear_visible_bits:1 |
| ph$09872 | `ret$8067@ph$08065` | jsr:toTrampoline | slot_animator_jmpi_80ad | 1 | 1 | 1 | 0×1 | s3:1 | state5b_countdown_985d:1 |
| ph$0a02a | `ret$883e@ph$0883c` | jsr:sameRoutine | slot_reset_deactivate_a026 | 1 | 1 | 0 | 156×1 | s0:1 | pose7scale_c_8838:1 |
| ph$0a02a | `ret$94ad@ph$094ab` | jsr:sameRoutine | slot_reset_deactivate_a026 | 1 | 1 | 0 | 209×1 | s0:1 | state51_handoff_94a7:1 |
| ph$0a02a | `ret$9863@ph$09861` | jsr:sameRoutine | slot_reset_deactivate_a026 | 1 | 1 | 0 | 219×1 | s3:1 | state5b_countdown_985d:1 |
| ph$1029a | `ret$80bf@ph$100bd` | jsr:other | script_cmd_8236 | 1 | 1 | 1 | 26×1 | s2:1 | pose7_refresh2_88ff:1 |
| ph$1935f | `ret$ba0e@ph$1ba0c` | noFrame | — | 1 | 1 | 1 | 127×1 | s4:1 |  |
（表内 114 行／全表 114 行；装载时刻的 ambient handler 取自该笔装载登记的「同槽最近一次派发」，不是本批新算的因果归属）

## T3 `ph$184af` 逐带 × 直接调用者（P5b67 §4.5「两个候选生产者各执行 0 次、装载 233 次」的第三路径）
| 带 | 直接调用者键 | 帧种类 | 目标例程 | 第 1 层 | n(全带) | win | 窗内低7变化 | 写入值 | 通道③有无记录 |
|---|---|---|---|---|---|---|---|---|---|
| 带0 | `ret$8185@ph$18183` | jsr:toTrampoline | slot_target_gate_842b | — | 11 | 11 | 11 | 45×6 51×5 | 有 0／无 11 |
| 带1 | `ret$8185@ph$18183` | jsr:toTrampoline | slot_target_gate_842b | — | 44 | 44 | 44 | 51×39 45×5 | 有 0／无 44 |
| 带1 | `ret$8174@ph$18172` | jsr:toTrampoline | slot_target_gate_842b | — | 44 | 44 | 44 | 45×38 51×4 47×2 | 有 0／无 44 |
| 带2 | `ret$8185@ph$18183` | jsr:toTrampoline | slot_target_gate_842b | — | 11 | 11 | 11 | 45×6 51×5 | 有 0／无 11 |
| 带3 | `ret$8185@ph$18183` | jsr:toTrampoline | slot_target_gate_842b | — | 103 | 103 | 103 | 51×56 45×45 47×2 | 有 0／无 103 |
| 带3 | `ret$8174@ph$18172` | jsr:toTrampoline | slot_target_gate_842b | — | 20 | 20 | 20 | 45×13 51×6 47×1 | 有 0／无 20 |

## T4 人造帧（RTS 桥）专表
| 带 | 桥指令 phys | 操作码 | 栈上 ra | ra−2 逻辑址 | 下一条指令 | 第 1 层调用者 | 落点站 | 桥笔数 | 其中低 7 变化 |
|---|---|---|---|---|---|---|---|---|---|
| 带0 | ph$180a0 | $6c | $80a2 | $80a0 | 下一条指令 ph$180a3＝rts（证据文 §4.1 逐字节） | ret$8039@ph$18037（形态 jsr） | ph$1816d | 12 | 12 |
| 带1 | ph$180a0 | $6c | $80a2 | $80a0 | 下一条指令 ph$180a3＝rts（证据文 §4.1 逐字节） | ret$8039@ph$18037（形态 jsr） | ph$1816d ph$182aa | 90 | 90 |
| 带2 | ph$180a0 | $6c | $80a2 | $80a0 | 下一条指令 ph$180a3＝rts（证据文 §4.1 逐字节） | ret$8039@ph$18037（形态 jsr） | ph$1816d | 13 | 13 |
| 带3 | ph$180a0 | $6c | $80a2 | $80a0 | 下一条指令 ph$180a3＝rts（证据文 §4.1 逐字节） | ret$8039@ph$18037（形态 jsr） | ph$1816d ph$1817d ph$182aa ph$182f1 | 192 | 192 |
逐带第 1 层形态（pin.bridge.f1Kind）：带0 {"jsr": 12}／带1 {"jsr": 90}／带2 {"jsr": 13}／带3 {"jsr": 192}

- 带0 tape_play1 published：JSR 通道 jsr 帧 458／有独立记录 442／无记录 16（其中可挂钩却无记录 0；shell 档 16）；名册 JSR 边界 1385 站（可挂钩 1309／入口 shell 跳过 76），本带执行过的 JSR 站 536 个共执行 441420 次；影子栈 eq 412／ne 30／nil 28（RTS 弹空 12368 次 ⇒ 只登记）
- 带1 tape_long published：JSR 通道 jsr 帧 940／有独立记录 852／无记录 88（其中可挂钩却无记录 0；shell 档 88）；名册 JSR 边界 1385 站（可挂钩 1309／入口 shell 跳过 76），本带执行过的 JSR 站 567 个共执行 627624 次；影子栈 eq 832／ne 141／nil 57（RTS 弹空 16028 次 ⇒ 只登记）
- 带2 tape_advance_p1 published：JSR 通道 jsr 帧 721／有独立记录 701／无记录 20（其中可挂钩却无记录 0；shell 档 20）；名册 JSR 边界 1385 站（可挂钩 1309／入口 shell 跳过 76），本带执行过的 JSR 站 650 个共执行 938735 次；影子栈 eq 657／ne 45／nil 36（RTS 弹空 24264 次 ⇒ 只登记）
- 带3 tape_bot9 published：JSR 通道 jsr 帧 2367／有独立记录 2242／无记录 125（其中可挂钩却无记录 0；shell 档 125）；名册 JSR 边界 1385 站（可挂钩 1309／入口 shell 跳过 76），本带执行过的 JSR 站 603 个共执行 1534982 次；影子栈 eq 2138／ne 163／nil 258（RTS 弹空 63997 次 ⇒ 只登记）

## 4. ★发现

### 4.1 人造帧（RTS 桥）：6502 没有间接 JSR，远转 handler 只能手工压返回址

带内有效装载 4797 笔里 **307 笔（6.4%）的第 0 层帧不是 JSR 造的**。逐字节读 page 12 的 `$8081` 派发段：

```
$8081  jsr  $86df
$8084  lda  $43,X
$8086  bpl  $80a3        bit7=0 ⇒ 直接 rts，本槽不派发
$8088  and  #$7f
$808a  cmp  #$7f
$808c  beq  $80a3        低 7＝127 ⇒ 也不派发
$808e  asl  A            ×2：双字节表项偏移
$808f  tay
$8090  lda  $80a4,Y      $8093  sta  $29
$8095  lda  $80a5,Y      $8098  sta  $2a
$809a  lda  #$80         $809c  pha          ┐ 手工压返回址
$809d  lda  #$a2         $809f  pha          ┘ 栈上 ra＝$80a2
$80a0  jmpi ($0029)      跳进表里的 handler
$80a3  rts               handler 的 RTS 正好落回这里
```

6502 的 JSR 只有绝对寻址一种形式，要「跳进一张表里的子程序、并让它 RTS 回到我自己后面」
就只能先把返回址手工压栈、再 `jmp (abs)`。代价是这条边在栈上**长得和 JSR 帧一模一样**：
`ra−2`＝`$80a0`，可那里的指令是 `6c 29 00`（jmpi）而不是 `$20`（jsr）。

读数：四带 12／90／13／192＝307 笔，低 7 全部真变化（307/307）；落点站带 0 只有 `ph$1816d`
（`slot_pre_state1_8164`＝表项 0），带 1 加 `ph$182aa`，带 3 再加 `ph$1817d`、`ph$182f1`；
第 1 层恒为 `ret$8039@ph$18037`（那条指令是 `jsr $8081`）。证人 B★ 对每一笔独立核三件事：
`ROM[ra−2] ∈ {4C,6C}`、下一条指令正好是 `rts`、以及**全 16 页在该逻辑址都不是 `0x20`**
——最后一件事才是「它不是 JSR，只是长得像」的证据。

交领域线的一句话：动画 handler 的进入有**两类机器形状**（真 JSR 帧／人造帧跳板）。
任何按「栈顶返回址−2 处是不是 JSR 操作码」数派发的工具，都会把这 307 笔算成归属失败；
反过来，按返回址去重建「谁调用了 handler」的模型，会把跳板本身当成调用者。

### 4.2 `ph$184af` 的第三路径：不是神秘入口，是第二条观测通道在那两站失明

P5b67 §4.5 的读数（装载 233 笔、两个候选生产者各执行 0 次）现在补全如下。

- **233 笔的第 0 层只有两个键**：`ret$8185@ph$18183`（169 笔）与 `ret$8174@ph$18172`（64 笔），
  两条都是 `jsr $842b`（`slot_target_gate_842b`），帧种类 `jsr:toTrampoline`；
  逐带 11／88／11／123 与 P5b67 发表的 233 笔一致。
- **为什么通道③收不到**：这两条 JSR 正好落在 idiom 例程的**入口指令**上，shell 对入口 pc 走
  `gen(c)` 不查 `cpu.compiled[entry]`（P5b67 §4.3 同一机理），所以名册里它们 `hookable=false`。
  ⇒ 所谓「窗口外的第三条路径」从来不是入口神秘，而是**第二条观测通道在这两站失明**（见 §4.3）。
- **为什么两个候选生产者执行 0 次、装载却发生**：`$842b` 例程内部从 `$845c` 往后有 9 条边
  直接落到写手指令 `$84af`，绕开 `ph$184a5`／`ph$184ab`。站内静态可达表（线性反汇编 `ph$1842b`–`ph$184b6`）：

| 落到 `$84af` 的边 | 站 | 该边的 Y 生产者 | Y | 四带是否出现 |
|---|---|---|---|---|
| `bcs` | `$8464` | `ldy #$11` @ `$8462` | 17 | 否 |
| `bcs` | `$846b` | `ldy #$31` @ `$8469` | 49 | 否 |
| `bpl`／`bne` | `$8472`／`$8478` | `ldy #$33` @ `$846d` | **51** | **是** |
| `jmp` | `$847c` | `ldy #$42` @ `$847a` | 66 | 否 |
| `bcs` | `$8484` | `ldy #$11` @ `$8482` | 17 | 否 |
| `bcs` | `$848b` | `ldy #$2f` @ `$8489` | **47** | **是** |
| `bcs` | `$8492` | `ldy #$30` @ `$8490` | 48 | 否 |
| `bpl` | `$8499` | `ldy #$2d` @ `$8494` | **45** | **是** |
| 顺序落穿 `$84ad` | — | `ldy #$43` @ `$84a5`／`ldy #$45` @ `$84ab`／`ldy #$42` @ `$849b` | 67／69／66 | 否 |

  观测值直方图正好是 {45, 47, 51}，与其中三个 `ldy` 立即数一一对应；
  另外六个立即数（17／48／49／66／67／69）四带一次都没出现——最后两个就是 P5b67 那两个候选。
  **本批不指认具体走了哪条边**（没采分支轨迹），只登记「观测值 → 站内唯一 Y 生产者」这层对应：
  三个观测值在站内各自只对应一个 `ldy`，且从该 `ldy` 到 `$84af` 之间没有任何改写 Y 的指令。
- **静态可达表是穷尽的吗**：做了两项全库扫描——16 个物理页里 8 种相对分支的操作数落点，
  以及双字节序列 `af 84` 在全库的出现（唯一一处是 `ph$1847d`，即 `$847c jmp $84af` 的操作数）。
  落点为 `$84af` 的边只有站内那 9 条，落点为 `$84ad` 的只有站内 2 条。
  边界照写：`jmp ($29)` 这类间接跳转静态扫不出来；但本批 233 笔的栈顶帧全部是 `jsr $842b`，
  没有出现第四种进入方式。

### 4.3 249 笔「JSR 帧但通道③无记录」：机器理由全部是同一种（入口 shell）

四带 jsr 帧 4486 笔里，通道③有独立执行记录 4237 笔，无记录 249 笔。**无记录的四种可能理由，
只有一种非零**：

| 理由 | 笔数 |
|---|---|
| 该 JSR 是 idiom 例程入口指令，shell 不查 `cpu.compiled[entry]` | 249 |
| 写事件当场那条 JSR 还没执行过（`raSeen=false` 且可挂钩） | 0 |
| 该 phys 不是已证 JSR 边界（字节恰为 `$20` 的残留值） | 0 |
| 可挂钩却无记录（`noneHookable`，真反证） | 0 |

按站分布：`ph$184af@ph$18183` 169、`ph$184af@ph$18172` 64、`ph$13859@ph$12a83` 11、
`ph$138a3@ph$12a83` 3、`ph$1322d@ph$12ee9` 2。名册里 JSR 边界共 1385 站，
其中 76 站因入口 shell 装不上钩（`jsrSkipShell`），这 249 笔全部落在这 76 站内。
⇒ **口径**：编译模式下「入口钩有没有记录」不等于「这条指令有没有执行」，这条 P5b67 的结论
在调用者归属上同样成立；装不上钩的站要在名册里显式标 `hookable=false`，不能拿它们当反证。

### 4.4 四笔栈顶解释不了的装载：全部在 `ph$1935f`，栈上是残留值

| 带 | 帧 | 槽 | 第 0 层 ra | sp | 机器理由 |
|---|---|---|---|---|---|
| 2 | 4809 | 4 | `$ba0e` | 242 | `ra−2`＝`$ba0c` 落在 `ph$1ba0c`，那里不是已证指令边界，字节是 `$02` 不是 `$20` |
| 2 | 7497 | 4 | `$480f` | 248 | ra < `$8000`（零页／栈区残留） |
| 2 | 7497 | 5 | `$481a` | 248 | 同上 |
| 2 | 8901 | 4 | `$4825` | 248 | 同上 |

四笔的影子栈档全是 `ne`（栈顶分别 `$8fba`／`$8a48`／`$8a48`／`$8a48`，同样是残留值）。
本批**只登记不解释进入方式**：站点归属本身仍是确定的（`ph$1935f`＝`slot_stream_spawn_92f7`，
P5b66 已发表站点；P5b56 也登记过该站六例被派发索引 `$7f`）。
交叉参考（不裁决）：该站指令流里就有 `a9 7f 99 43 00`（`lda #$7f; sta $43,x`），
而 §4.1 的派发段里 `cmp #$7f / beq $80a3` 明确让低 7＝127 的槽跳过派发；
「为什么恰好在这几帧写 127」不在本批射程，留给 R-MOVE-3 那一层的取证。

### 4.5 残余档很小：`jsr:other` 只有 103 笔

四带帧种类总账（T0）里，`jsr:sameRoutine`＋`jsr:toTrampoline` 合计 4383 笔、人造帧 307 笔、
`jsr:other` 103 笔（2.1%）、解释不了 4 笔。也就是说：**第 0 层返回址对 99.9% 的装载都给出了
可归类的机器形状**，残余档不是「一大片归属不了」。`jsr:other` 逐站有样本登记（证人 B★ 要求
归不了档的必须为 0，这里的 `other` 是「JSR 帧但目标例程与写手例程的关系落在四种关系之外」，
不是「无法解码」）。

### 4.6 两处 handler 分派器不是同一处物理指令（文档口径警告）

P5b9 勘正 ASL 缩放因子时用的站位是 `$80B9`，本批人造帧的桥在 `$80a0`——两处**形状相同、字节不同**：

| | page 6 | page 12 |
|---|---|---|
| 分派入口 | `$80ad`（`sta $19; tax`） | `$8081`（`jsr $86df`） |
| 读 `$43,x` | `$80b0`／`$80b7` | `$8084` |
| ASL | `$80b9` | `$808e` |
| 表基址 | `$80ca` | `$80a4` |
| 落点／跳板 | `$80c7` 一带 | `$80a0 jmpi ($0029)`＋`$80a3 rts` |

page 12 的 `$80b9` 落在**向量表数据**上（`81 75`＝`sta ($75,X)`）。⇒ 以后凡是写「`$80B9` 的 ASL」
都必须带物理页或窗口，否则两处会被并成一处；本批只登记差异，**不裁决**两者的关系
（是不是同一份源码的两份拷贝、谁在什么 bank 下被使用，都不在本批射程）。

## 5. 交领域线的口径（以及不能交的东西）

可交：

1. **T2／T3 是直接调用者表**，是「参数生命周期」的控制流侧素材：R-MOVE-2 谈「距离／角度／路由索引
   由谁装进来」时可以直接引 `n(全带)` 与 `win`／`low7` 两栏——但必须同时带 §4.1 的口径
   （带内 6.4% 的装载是人造帧，第 0 层返回址不是 JSR）与 §4.3 的口径（76 个 shell 站装不上钩）。
2. **两条可以单独用的机器事实**：(a) 远转跳板手工压返回址 ⇒ 栈上「像 JSR」不等于 JSR；
   (b) 入口 shell 让编译入口钩失明 ⇒ 「钩上没记录」不等于「没执行」。
   这两条各自都能否证一类用栈或钩子重建控制流的实现，与 DD2 的具体玩法无关。
3. **一个写手站不等于一个调用者**：`ph$184af` 一例说明同一笔 `sty $43,x` 可由例程内部 9 条边到达、
   由两个外部 JSR 进入。领域模型里若要表达「谁写了路由索引」，粒度必须停在**站**这一层，
   不能升格成「某个 handler 独占这个写手」。
4. **`ph$1935f` 写 `$7f` 与派发段 `cmp #$7f / beq` 互相看得见**（§4.1／§4.4）：
   低 7＝127 在派发段上有明确的「跳过派发」分支，这是目前关于 `$7f` 唯一有字节支撑的说法；
   它仍然不是「127 的玩法语义」。

不可交：

- 「谁决定要走这条路」＝因果，本批零证据。T2 的 ambient handler 列只是装载时刻的共现登记。
- 本批**零 Rust 改动**、零 golden 改动。R-MOVE-1 数值律正确，**不等于** Rust 已能复现行走与滑行；
  调用者表正确同样不等于——它回答的是「值从哪条指令进来」，不回答「什么时候允许运动」。
- 装载值的玩法语义、bit7 侧向归属、低 7＝127 的含义，全都不在本批。
- 不要把本批的调用者表与 P5b9 的候选派发模型混成一件事：后者说「什么条件下会走到运动内核」，
  本批说「走到写手之后，控制流从哪条指令来」。R-MOVE-2 仍未命名，`Game::tick()` 不连。

## 6. 量具／证人层自身的勘正（本轮十三条）

1. **★phys→逻辑反解不能用奇偶快捷式**（§2）：MMC3 四个 8K 槽，奇偶式只对 `$8000`/`$A000` 两槽成立，
   DD2 大量顶层代码在固定槽里。首版把 `ph$1ed39` 反解成 `$ad39`，直接污染 JSR 通道对账。
   量具改问当前映射（`logNow`），证人只核「页内偏移逐位相同＋`ra−2`∈程序窗口」。
   影响面：带 0 的 JSR 钩执行 441420 次里，落在后两个槽的有 235607 次。
2. **★名册查找必须在写事件当场做**：留到收尾算会得出假「查无此边界」（一度 5 笔假阳性）。
   名册三态现在随写事件进 jsonl（`rosN`／`rosHook`／`rosRun`），也进钉档的调用者行（`candN`／`hookable`）。
3. RMW 读回写不进调用者表与值直方图（单列 `rmwSkip`）：否则 `inc $43,X` 那类站会把空写那一笔
   也算成一次取值。站级 `n`／`win`／`winLd`／`rmwRead` 仍按原始写事件记，保持与 P5b66／P5b67 可比。
4. **调用者表口径写进表头**：`n`／值／槽＝全带有效装载，`win`／`low7`＝发布窗内；
   证人 G 因此按全带比 `n`/值/槽、按窗内比 `low7`，两头都不能拿错口径比。
5. C★ 跨批恒等的第 4 栏（低 7 变化边数）与 P5b67 的 `edges` 同口径＝**不分发布窗**；
   首版按窗过滤会让 186 站次里几站假红。
6. 证人每条报错串必须以判据标签开头（电池靠串首机械归因）：补齐了 B★／D★／E★／F 的直报串前缀，
   否则变异电池会把「红了」记成「红在未知判据」。
7. 影子栈会漂（四带 RTS 弹栈 116657 次遇到空栈）⇒ 只登记不当证人；
   X 一致性（`xBad` 133／333／186／731）同样不作判据，只作为读 JSR 记录时的提醒。
8. `logCands` 仍只枚举 `$8000–$BFFF` ⇒ 人造帧「全 16 页在该逻辑址都不是 JSR」这条断言只在该枚举域内成立，
   `$C000+` 的目标 `labelsOfLog` 给不出标签，属已知限制。
9. **★表具首版从事件流取站点助记符 ⇒ KeyError**：写事件 W 行没有 `mn` 字段，`mn`/`rmwForm` 只在钉档
   `siteRows` 里。已改成站点元信息一律从钉档取。
10. **★表具必须只读入库钉档**（P5b67 勘正第 14 条同一课）：首版读 `b*.jsonl`，而事件级 jsonl 不入库
    ⇒ 发表表无法从仓库里的归档件复算。现在 T0–T4 全由钉档现算，并与事件流现算的读数逐格对过：
    T0 逐格相同；T1／T2 的合计从「发布窗内」改为「全带有效装载」（与钉档 `n` 同口径），
    差值就是带 0 发布窗外的那 24 笔（全带有效装载 4821 − 窗内 4797）。
11. **★Python 优先级坑**：`"|---|---|---|%s---|" % "---|" * n` 里 `%` 与 `*` 同优先级、左结合，
    先做格式化再把**整条分隔符**重复 n 遍 ⇒ 表头分隔符列数翻倍（Markdown 里表现为整表错位）。
    已改成显式括号拼接。
12. 表具的站级「原始写事件」栏首版只取带 0 那一份（`META.setdefault` 只留第一份），
    已改成四带求和（列名同时改成「四带合计」）。
13. 电池的空变异探测改成比较解析后的内容（钉档以 `indent=1` 写出，`json.dump` 重排必然改字节，
    否则 M20 会被误判成 BAD）；归因用 `ast.literal_eval` 解 `FAIL=` 行后按串首标签匹配，不做子串搜索。

## 7. 全量验收与复现

```bash
cd implementations/js/games/doubledragon_js/workshop
bash evidence/p5b68_runs.sh <runDir>            # 四带×两跑逐字节相同（日志剥「  GEN→」行）＋跑完自动叫证人
python3 evidence/p5b68_witness.py <runDir>      # 判据 A／B★／C★／D★／E★／F／G／H／I，末行 FAIL=[]
python3 evidence/p5b68_battery.py <runDir>      # 21 条变异电池
python3 evidence/p5b68_tables.py <runDir>       # T0–T4（只读钉档，不读 jsonl）
node tools/tag43_loadcaller.js --band 0 --json X.json --jsonl X.jsonl   # 单带直跑，约 47/90/120/120 s
```

本轮官方验收：`p5b68_runs.sh` 12 项逐字节 SAME ＋ 证人 `FAIL=[]` ＋ 进程 `EXIT=0`；
电池 **BASE=1 CAUGHT=20 RED=0 REGISTER=1 VACUOUS=1 BAD=0**。
REGISTER 那一条是 M09：站级 `siteRows.win` 本层不独立复算，只经 C★ 拿 P5b67 已发表值传递约束，
所以「改它」不该让本批证人红——把它留成 REGISTER 而不是 CAUGHT，是为了让这个边界以后改动时可见。

归档件：`p5b68_gate_full.txt`（证人全文）、`p5b68_battery_out.txt`、`p5b68_pin_band{0..3}.json`、
`p5b68_checksums.txt`。事件级 jsonl（四带合计约 6.2 MB）不入库，靠钉档＋sha256 钉住；
钉档的 `siteRows`（含 `callers`）／`callerRows`／`relWin`／`relLow7`／`bridge`／`chan`／`shadow`
／`staticRoster`／`ex` 足以复算本文全部表与 §4 的多数读数。

## 8. 本批不证明什么

- 不证明任何一条调用边的**因果**：谁让控制流走到这里，属路由与干预（P5b9／P5b10／P5b12）。
- 不证明 §4.4 那四笔栈顶残留的进入方式；也不证明「残留值只在这四笔出现」之外的任何分布结论。
- 不证明静态可达表的完备性覆盖间接跳转（`jmp ($29)`／向量表），只证明全库静态扫描下
  没有第三条边落进 `$84af`／`$84ad`，且本批 233 笔的动态帧与 `jsr $842b` 一致。
- 不证明 `jsr:other` 那 103 笔、以及 19 站（只被 P5b66 名册覆盖）的玩法语义。
- 不证明 `$003C,x` bit5（P5b10 遗留：自然样本没有正反对照），也不证明 `$E0 bit4` 是怎么从手柄状态产生的。
- 不证明四带之外的行为：四带是四张特定录像带，带 2 还是半独立带（f<4000 与带 0 同源）。
- 不证明影子栈（弹栈 116657 次撞空），不证明 76 个 shell 站之外「所有装钩的 JSR 都执行过」。
- 不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，不给 Rust 增加任何新断言。

## 9. 并行线与远端事实核对

远端事实只认 `git fetch`＋`git log -1 origin/main`；本地 `git status` 里大量
`implementations/rust/**`、`.../sabotage_js/**`、`specs/gamediff/**` 是陈旧 HEAD 噪声，一律不 stage；
`workshop/core/cpu/mos6502.js` 与 `workshop/game/gen` 是 typechange，也不 stage。
本批开工与提交前各核对一次：

- `origin/main` ＝ `4406625`（领域线 P5c26 HANDOFF 第五十二段）；其下 `0d45e42` ＝ P5c26 代码件。
- DD2 取证线最新 ＝ `791715f`（P5b67），领域线最新代码件 ＝ `0d45e42`（P5c26 路由索引身份归属）。
- Sabotage 线最新 ＝ `f51eaa7`（P76b 跨帧判据推到 90 帧），本批零接触、零 stage。
