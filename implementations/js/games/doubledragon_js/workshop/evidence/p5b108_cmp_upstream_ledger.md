# P5b108 台账：$BF..$C5 装载站每次命中的**第 0 层上游**（谁把槽带到这条比较前）

纯取证批次。零规则：不命名 R-MOVE-2／R-MOVE-3，`Game::tick()` 不接；`implementations/rust/**`、`specs/gamediff`、idiom、golden、契约一字未动；sabotage 区零改动零 stage。

## ① 口径

- 观测对象＝p105 名册里 `cls=cmp` 的装载站（三带 26／28／23 站，并集 29），装载钩时刻取 SP＋栈顶三个 16 位字原样入流；**只第 0 层承重**，r2/r3 入流不判（p5b10 假返回址陷阱在册）。
- 第 0 层是 JSR 返回址时，**指令起始＝r1-2**：本机 `mos6502.js` 的 JSR 压的是 `站点+2`（见勘正第 1 条）。
- 物理址＝快照时刻 `cpu.physOf(r1)`；每条事件先核 `p2log(r1p)==r1`（`$E000+` 段核 phys 块 7＋低 13 位一致）——映不回即单列 `mapmis`，不带进归属。
- `$E000-$FFFF` 区运行时字节读不出真码（本批实测 `bus.read($FC43/$FC4B)` 恒 0x1）⇒ 跳板区归属只走静态例程段表（idiom `routines[].spans`，919 例程），不走字节解码。
- 钩只在编译块入口生效（P5b12 派发口径）；pokes 不经通道；观测带＝输入机带前 2600／4200／6000 帧。P5b109 复核实测 `tapes/trace_play1_v3.jsonl`＝6000 行 f0..f5999（sha256 前缀 ab6f12f1）⇒ play1 带与它**同窗**（旧文「f0..f4174／f4720 在窗外」作废，那是 p107 台账口径错误，本批只量不重开 p107 件）；本批仍不读 trace。

## ② 三带总读数

| 带 | 帧 | 站 | 事件 | jsr（第 0 层有调用现场） | 跳板返回 | 栈页残留 | < $8000 残留 | 目标：本站窄段／异例程／段表无归属 | 跳板同名／不同名 |
|---|---|---|---|---|---|---|---|---|---|
| tape_fuzz_long | 2600 | 26 | 11612 | 7030 | 1778 | 825 | 1979 | 6874／156／0 | 651／1127 |
| tape_advL4 | 4200 | 28 | 16085 | 10508 | 2858 | 1244 | 1475 | 10319／189／0 | 936／1922 |
| tape_play1 | 6000 | 23 | 20829 | 12978 | 3032 | 1576 | 3243 | 12957／21／0 | 887／2145 |

读数要点：三带 `mapmis=0`、`badmap=0`、`notjsr=0`——第 0 层凡是代码窗内取值，**逐笔**都现解成 JSR 返回址；`iowin/nomap/undec` 三带皆 0。

## ③ 逐站第 0 层（每站列主要分类与首选调用点）

### tape_fuzz_long

| 站 | 所在例程 | cN | 主要分类 | 首选上游 |
|---|---|---|---|---|
| `ph$08011` | `stage_gate_e8bit_800e` | 655 | wrap:far_wrap_bank2_8000×655 | `-`×0 |
| `ph$08265` | `slot_timer_preset_825c` | 4 | jsr×4 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×4 |
| `ph$0879a` | `state26_gate_876b` | 3 | jsr×3 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×3 |
| `ph$08a69` | `slot_service_main_8a5d` | 3 | jsr×3 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×3 |
| `ph$08aa1` | `slot_service_main_8a5d` | 123 | jsr×123 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×123 |
| `ph$08da9` | `state15_init_8d91` | 10 | jsr×10 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×10 |
| `ph$0b3cd` | `object_state_predicate` | 1812 | jsr×1812 | `ph$0ad2b→$b394@object_state_predicate<-object_scan_driver`×1106 |
| `ph$10248` | `script_cmd_8236` | 203 | jsr×203 | `ph$100bd→$8236@script_cmd_8236<-slot_state_tick_806e`×203 |
| `ph$106a3` | `slot_record_ptrs` | 2540 | jsr×2540 | `ph$101ad→$869f@slot_record_ptrs<-script_cmd_81a7`×751 |
| `ph$121e5` | `main_slot_scan_a1d3` | 825 | stkwin×825 | `-`×0 |
| `ph$1249f` | `slot_service_a470` | 3 | jsr×3 | `ph$121ee→$a463@obj_flag_tramp_a463<-main_slot_scan_a1d3`×3 |
| `ph$125d5` | `cam_dist_gate_a597` | 616 | jsr×616 | `ph$12219→$a5cb@cam_dist_gate_a597<-main_slot_scan_a1d3`×616 |
| `ph$1292f` | `gate11_ladder_dispatch_a92f` | 616 | jsr×616 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×616 |
| `ph$12f42` | `behave3_partner_hold_af3a` | 1 | jsr×1 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×1 |
| `ph$13152` | `behave8_flip_rearm_b13c` | 9 | jsr×9 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×9 |
| `ph$132e8` | `slot_classify_b2dd` | 616 | jsr×616 | `ph$125cb→$b2dd@slot_classify_b2dd<-cam_dist_gate_a597`×616 |
| `ph$13551` | `pair_measure_setup_b54a` | 11 | jsr×11 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×11 |
| `ph$135f8` | `pair_measure_setup_b54a` | 11 | jsr×11 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×11 |
| `ph$13653` | `class_adjust_sub_b653` | 11 | jsr×11 | `ph$13633→$b653@class_adjust_sub_b653<-pair_measure_setup_b54a`×11 |
| `ph$1371a` | `engage_state_net_b716` | 344 | jsr×344 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×344 |
| `ph$1373b` | `engage_state_net_b716` | 57 | jsr×57 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×57 |
| `ph$1383c` | `timer_pair_gate_b83c` | 35 | jsr×35 | `ph$12a83→$b83c@timer_pair_gate_b83c<-timer_stage2_aa83`×35 |
| `ph$18fcc` | `cmd_flag_reset_8fcc` | 1 | jsr×1 | `ph$18fc5→$8fcc@cmd_flag_reset_8fcc<-cmd_pack_spawn_8fa9`×1 |
| `ph$18fdf` | `cmd_input_wait_8fdf` | 1 | jsr×1 | `ph$18fb1→$8fdf@cmd_input_wait_8fdf<-cmd_pack_spawn_8fa9`×1 |
| `ph$1abb0` | `pace_gate_abb0` | 1123 | wrap:far_wrap_bank6_abb0×1123 | `-`×0 |
| `ph$1e923` | `cmd_sprite_delta` | 1979 | below8k×1979 | `-`×0 |

### tape_advL4

| 站 | 所在例程 | cN | 主要分类 | 首选上游 |
|---|---|---|---|---|
| `ph$08011` | `stage_gate_e8bit_800e` | 950 | wrap:far_wrap_bank2_8000×950 | `-`×0 |
| `ph$08265` | `slot_timer_preset_825c` | 18 | jsr×18 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×18 |
| `ph$0879a` | `state26_gate_876b` | 3 | jsr×3 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×3 |
| `ph$088c5` | `pose7_bfstate_889d` | 1 | jsr×1 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×1 |
| `ph$088d5` | `pose7_bfstate_889d` | 18 | jsr×18 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×18 |
| `ph$08a69` | `slot_service_main_8a5d` | 3 | jsr×3 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×3 |
| `ph$08aa1` | `slot_service_main_8a5d` | 123 | jsr×123 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×123 |
| `ph$08d55` | `state13_flip_8d49` | 1 | jsr×1 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×1 |
| `ph$08da9` | `state15_init_8d91` | 13 | jsr×13 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×13 |
| `ph$0b3cd` | `object_state_predicate` | 2519 | jsr×2519 | `ph$0ad2b→$b394@object_state_predicate<-object_scan_driver`×1712 |
| `ph$10248` | `script_cmd_8236` | 100 | jsr×100 | `ph$100bd→$8236@script_cmd_8236<-slot_state_tick_806e`×100 |
| `ph$106a3` | `slot_record_ptrs` | 3977 | jsr×3977 | `ph$101ad→$869f@slot_record_ptrs<-script_cmd_81a7`×1123 |
| `ph$121e5` | `main_slot_scan_a1d3` | 1244 | stkwin×1244 | `-`×0 |
| `ph$1249f` | `slot_service_a470` | 5 | jsr×5 | `ph$121ee→$a463@obj_flag_tramp_a463<-main_slot_scan_a1d3`×5 |
| `ph$125d5` | `cam_dist_gate_a597` | 924 | jsr×924 | `ph$12219→$a5cb@cam_dist_gate_a597<-main_slot_scan_a1d3`×924 |
| `ph$1292f` | `gate11_ladder_dispatch_a92f` | 924 | jsr×924 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×924 |
| `ph$13152` | `behave8_flip_rearm_b13c` | 4 | jsr×4 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×4 |
| `ph$132e8` | `slot_classify_b2dd` | 924 | jsr×924 | `ph$125cb→$b2dd@slot_classify_b2dd<-cam_dist_gate_a597`×924 |
| `ph$13551` | `pair_measure_setup_b54a` | 16 | jsr×16 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×16 |
| `ph$135f8` | `pair_measure_setup_b54a` | 16 | jsr×16 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×16 |
| `ph$13653` | `class_adjust_sub_b653` | 16 | jsr×16 | `ph$13633→$b653@class_adjust_sub_b653<-pair_measure_setup_b54a`×16 |
| `ph$1371a` | `engage_state_net_b716` | 626 | jsr×626 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×534 |
| `ph$1373b` | `engage_state_net_b716` | 204 | jsr×204 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×128 |
| `ph$1383c` | `timer_pair_gate_b83c` | 69 | jsr×69 | `ph$12a83→$b83c@timer_pair_gate_b83c<-timer_stage2_aa83`×69 |
| `ph$18fcc` | `cmd_flag_reset_8fcc` | 2 | jsr×2 | `ph$18fc5→$8fcc@cmd_flag_reset_8fcc<-cmd_pack_spawn_8fa9`×2 |
| `ph$18fdf` | `cmd_input_wait_8fdf` | 2 | jsr×2 | `ph$18fb1→$8fdf@cmd_input_wait_8fdf<-cmd_pack_spawn_8fa9`×2 |
| `ph$1abb0` | `pace_gate_abb0` | 1908 | wrap:far_wrap_bank6_abb0×1908 | `-`×0 |
| `ph$1e923` | `cmd_sprite_delta` | 1475 | below8k×1475 | `-`×0 |

### tape_play1

| 站 | 所在例程 | cN | 主要分类 | 首选上游 |
|---|---|---|---|---|
| `ph$08011` | `stage_gate_e8bit_800e` | 903 | wrap:far_wrap_bank2_8000×903 | `-`×0 |
| `ph$08265` | `slot_timer_preset_825c` | 10 | jsr×10 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×10 |
| `ph$08da9` | `state15_init_8d91` | 5 | jsr×5 | `ph$08065→$80ad@slot_animator_jmpi_80ad<-slot_scan_8058`×5 |
| `ph$0b3cd` | `object_state_predicate` | 2961 | jsr×2961 | `ph$0ad2b→$b394@object_state_predicate<-object_scan_driver`×2061 |
| `ph$10248` | `script_cmd_8236` | 174 | jsr×174 | `ph$100bd→$8236@script_cmd_8236<-slot_state_tick_806e`×174 |
| `ph$106a3` | `slot_record_ptrs` | 4535 | jsr×4535 | `ph$101ad→$869f@slot_record_ptrs<-script_cmd_81a7`×1488 |
| `ph$121e5` | `main_slot_scan_a1d3` | 1576 | stkwin×1576 | `-`×0 |
| `ph$1249f` | `slot_service_a470` | 2 | jsr×2 | `ph$121ee→$a463@obj_flag_tramp_a463<-main_slot_scan_a1d3`×2 |
| `ph$125d5` | `cam_dist_gate_a597` | 1471 | jsr×1471 | `ph$12219→$a5cb@cam_dist_gate_a597<-main_slot_scan_a1d3`×1471 |
| `ph$1292f` | `gate11_ladder_dispatch_a92f` | 1471 | jsr×1471 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×1471 |
| `ph$12f42` | `behave3_partner_hold_af3a` | 1 | jsr×1 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×1 |
| `ph$13152` | `behave8_flip_rearm_b13c` | 3 | jsr×3 | `ph$1221c→$a92f@gate11_ladder_dispatch_a92f<-main_slot_scan_a1d3`×3 |
| `ph$132e8` | `slot_classify_b2dd` | 1471 | jsr×1471 | `ph$125cb→$b2dd@slot_classify_b2dd<-cam_dist_gate_a597`×1471 |
| `ph$13551` | `pair_measure_setup_b54a` | 24 | jsr×24 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×24 |
| `ph$135f8` | `pair_measure_setup_b54a` | 27 | jsr×27 | `ph$1267c→$b54a@pair_measure_setup_b54a<-slot_classifier_a5ee`×27 |
| `ph$13653` | `class_adjust_sub_b653` | 27 | jsr×27 | `ph$13633→$b653@class_adjust_sub_b653<-pair_measure_setup_b54a`×27 |
| `ph$1371a` | `engage_state_net_b716` | 418 | jsr×418 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×259 |
| `ph$1373b` | `engage_state_net_b716` | 284 | jsr×284 | `ph$12999→$b716@engage_state_net_b716<-behave_main_a994`×144 |
| `ph$1383c` | `timer_pair_gate_b83c` | 92 | jsr×92 | `ph$12a83→$b83c@timer_pair_gate_b83c<-timer_stage2_aa83`×92 |
| `ph$18fcc` | `cmd_flag_reset_8fcc` | 1 | jsr×1 | `ph$18fc5→$8fcc@cmd_flag_reset_8fcc<-cmd_pack_spawn_8fa9`×1 |
| `ph$18fdf` | `cmd_input_wait_8fdf` | 1 | jsr×1 | `ph$18fb1→$8fdf@cmd_input_wait_8fdf<-cmd_pack_spawn_8fa9`×1 |
| `ph$1abb0` | `pace_gate_abb0` | 2129 | wrap:far_wrap_bank6_abb0×2129 | `-`×0 |
| `ph$1e923` | `cmd_sprite_delta` | 3243 | below8k×3243 | `-`×0 |

## ④ 记名勘正

1. **JSR 压栈值＝站点+2**（本机 push 语义）。首跑按 `r1p-3` 解码，三带 `jsr=0`、`notjsr` 一堆——那是量具偏移错，不是「没有调用现场」。改 `r1p-2` 后三带 7030／10508／12978 笔**全部**现解成 jsr，0 反证。电池 CTL-off 格把偏移退回 -3，jsr 归 0，正对照成立。
2. `$E000-$FFFF` 的运行时字节不可读（实测恒 0x1），因此跳板返回址**不能**用字节解码定性，只能用段表；`wrap:` 类即由此而来。
3. p107 通道 `clsTot` 误用 `bump()`（每次只加 1）⇒ 它报的是「站数」不是「笔数」。本批复用同一函数时发现；p107 已入库件不受影响（该字段只是汇总展示），本批通道改为按值累加。
4. 深栈 r2/r3 不判：p5b10 已记录过深栈拼出假返回址（`ph$1c204` 真实指令是 INY 而非 JSR）。
5. 跳板同名⇄不同名只是**读数**，不是等式闸：ph$08011 在 fuzz 带 651 同名／4 不同名——同名要求「r1 对应的那次跳板入口正好是最近一次」，中途再进别的跳板就会不同名。
6. 正对照沿用 p5b10 已发表结论：ph$08011 第 0 层三带恒 `ret$fc4e`（`far_wrap_bank2_8000`），通道 G5 拿它当闸；电池 M11 改一笔即红。
7. **目标块回绕（P5b109 勘正，即本批自查）**：通道与复算共用的目标 phys 旧式 `bank=(r1p>>14)&3` 在 phys≥$10000（8KB 块号≥8）时高位被 `&3` 截掉，目标块算低 8 块⇒站行 `ph$1xxxx` 家族的 JSR 目标全部查错块。修正式＝`((r1p>>>14)<<14)+(tgt-0x8000)`（16KB 窗口基址，与 `p2log` 奇偶配对、与 idiom 段表 594 例成对登记逐条相容）。勘正后三带目标归类＝窄 6874/10319/12957、异 156/189/21、**无归属 0/0/0**；p108 初版报的 5074/7807/10001「段表无归属」全部作废。两套实现当初同红＝SPEC 被照抄，不是独立证人——电池 CTL-bank 现改为**注入旧回绕式**，必须逐字复现旧表（2961/0/16/10001），勘正本身有了正对照。

## ⑤ 还没证的

- JSR **目标**三带**全部**落进已证例程段（勘正后无归属＝0/0/0）；剩下的开放项是目标例程的**语义归属**是否已进领域账——名册件 st 行 `callers` 字段逐笔带 `→$目标@例程名`，语义账归领域线消费侧核。
- `stkwin`／`below8k` 两类第 0 层（825＋1979／1244＋1475／1576＋3243）到底是本地 PHA 残留还是别的，本批不细分。
- 「快照 bank＝调用时刻 bank」这条前提只在同窗内成立（`mapmis=0` 只说明映得回）；跨 bank 调用无法用本批手段证否。
- 本批只到**装载站**的第 0 层；调用点再往上（谁调用那个 JSR 站点所在例程）未追。
