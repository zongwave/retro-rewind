## T0 总账（四带；每格＝带0/带1/带2/带3，缺带以空位表示）

| 项目 | 带 0（tape_play1 f=6000 from=3227） | 带 1（tape_long f=6000 from=0） | 带 2（tape_advance_p1 f=12000 from=0） | 带 3（tape_bot9 f=12000 from=0） |
|---|---|---|---|---|
| 括号闭合 total                         | 3222 | 6117 | 7851 | 16129 |
| 括号 发布窗内                            | 3103 | 6117 | 7851 | 16129 |
| C6 闭合(pla@08068)                   | 2479 | 4099 | 6296 | 11641 |
| C12 jsr $8081                      | 788 | 2156 | 1610 | 4735 |
| C12 开窗                             | 742 | 2018 | 1555 | 4488 |
| 内核入口 K                             | 3204 | 4214 | 7025 | 17216 |
| K d=0                              | 1885 | 3062 | 4873 | 6460 |
| K d>0                              | 1319 | 1152 | 2152 | 10756 |
| K 窗口内                              | 1623 | 2042 | 3800 | 7698 |
| K 窗口内 d=0                          | 712 | 1080 | 2166 | 1752 |
| K 窗口外                              | 1581 | 2172 | 3225 | 9518 |
| K 窗口外 d=0                          | 1173 | 1982 | 2707 | 4708 |
| T9 尾入口                             | 1641 | 2243 | 3534 | 9704 |
| 写总线事件                              | 2064 | 3064 | 4615 | 10259 |
| 其中 RMW 回写读                         | 6 | 12 | 740 | 47 |
| 有效写                                | 2058 | 3052 | 3875 | 10212 |
| 有效写 发布窗内                           | 2014 | 3052 | 3875 | 10212 |
| 有效写 窗口内                            | 1422 | 2492 | 2754 | 7009 |

## T1 值来源分类 × 参数家族（四带；只统计有效写，RMW 回写读已排除）

| 家族 × 分类 | 带 0 | 带 1 | 带 2 | 带 3 |
|---|---|---|---|---|
| ang|HIT_DEF                        | 685 | 627 | 1114 | 4974 |
| dist|HIT_DEF                       | 879 | 1395 | 2020 | 2679 |
| dist|RMW_HIT                       | 0 | 0 | 3 | 0 |
| i43|HIT_DEF                        | 487 | 1018 | 732 | 2512 |
| i43|HIT_ENTRY                      | 1 | 0 | 1 | 0 |
| i43|RMW_HIT                        | 6 | 12 | 5 | 47 |

### T1b 写后流向（消费去向）× 家族（四带）

| 家族 × 去向 | 带 0 | 带 1 | 带 2 | 带 3 |
|---|---|---|---|---|
| ang|K                              | 545 | 379 | 921 | 4635 |
| ang|O                              | 135 | 243 | 189 | 334 |
| ang|PENDING                        | 5 | 5 | 4 | 5 |
| dist|K                             | 856 | 1324 | 2002 | 2538 |
| dist|O                             | 18 | 66 | 19 | 135 |
| dist|PENDING                       | 5 | 5 | 2 | 6 |
| i43|O                              | 37 | 95 | 76 | 179 |
| i43|PENDING                        | 5 | 3 | 3 | 4 |
| i43|R                              | 452 | 932 | 659 | 2376 |

## T2 装载指令（def 站）× 家族（四带；键＝def 物理址＋指令文本；按四带合计降序取前 24）

| def 站 | 指令 | 家族 | 预测口径 | 带 0 | 带 1 | 带 2 | 带 3 | 合计 |
|---|---|---|---|---|---|---|---|---|
| $081cd | `lsr #$9d` | dist | alu | 723 | 1106 | 1818 | 1868 | 5515 |
| $181ba | `lda $81ec,Y` | ang | mem/abs,Y(表) | 189 | 221 | 191 | 2409 | 3010 |
| $0a028 | `ora #$80` | i43 | alu | 154 | 262 | 230 | 770 | 1416 |
| $129be | `lda #$40` | ang | imm/常量 | 19 | 0 | 184 | 638 | 841 |
| $081d5 | `ora #$80` | i43 | alu | 78 | 175 | 114 | 404 | 771 |
| $13254 | `lda #$c0` | ang | imm/常量 | 80 | 0 | 87 | 466 | 633 |
| $08201 | `lda $8240,Y` | dist | mem/abs,Y(表) | 69 | 85 | 98 | 366 | 618 |
| $13248 | `lda #$40` | ang | imm/常量 | 66 | 60 | 61 | 346 | 533 |
| $129b7 | `lda #$c0` | ang | imm/常量 | 99 | 136 | 96 | 108 | 439 |
| $129f1 | `lda #$0` | ang | imm/常量 | 22 | 23 | 41 | 233 | 319 |
| $09fb1 | `and #$7f` | i43 | alu | 22 | 102 | 25 | 166 | 315 |
| $1816b | `lda #$1` | i43 | imm/常量 | 13 | 88 | 13 | 182 | 296 |
| $131cd | `lda #$40` | ang | imm/常量 | 1 | 0 | 126 | 127 | 254 |
| $1309c | `lda #$40` | ang | imm/常量 | 85 | 0 | 71 | 66 | 222 |
| $1322b | `lda #$0` | i43 | imm/常量 | 28 | 26 | 42 | 108 | 204 |
| $129ea | `lda #$80` | ang | imm/常量 | 0 | 41 | 41 | 119 | 201 |
| $130a3 | `lda #$c0` | ang | imm/常量 | 0 | 0 | 18 | 182 | 200 |
| $0a01a | `lda $29` | ang | mem/zp | 46 | 56 | 91 | 5 | 198 |
| $0b0b3 | `tya $11a6` | ang | reg | 19 | 43 | 20 | 114 | 196 |
| $08c92 | `lda #$0` | dist | imm/常量 | 13 | 55 | 9 | 110 | 187 |
| $13137 | `lda ($29),Y` | i43 | ptr/(zp),Y | 18 | 31 | 24 | 81 | 154 |
| $129fe | `lda #$1` | i43 | imm/常量 | 16 | 26 | 34 | 59 | 135 |
| $08d97 | `ora #$80` | i43 | alu | 5 | 43 | 7 | 62 | 117 |
| $08d9b | `lda #$0` | dist | imm/常量 | 5 | 43 | 7 | 62 | 117 |

## T3 站点表（带 0 发布窗 winLd>0 全量；n=该站有效写四带合计的带 0 单带值）

| 站点 | 指令 | 例程 | 家族 | n | win | winLd | 分类 | 消费 | 最近 def（top2） |
|---|---|---|---|---|---|---|---|---|---|
| ph$081ce | `sta,A` | slot_decay_tail_81ca | dist | 724 | 721 | 721 | HIT_DEF:724 | K:724 | ph$081cd lsr #$9d:723 ph$1ec25 pla $0040:1 |
| ph$181bd | `sta,A` | typepos_table_81b7 | ang | 189 | 188 | 188 | HIT_DEF:189 | K:134 O:54 PENDING:1 | ph$181ba lda $81ec,Y:189 |
| ph$0a02a | `sta,X` | slot_reset_deactivate_a026 | i43 | 154 | 153 | 153 | HIT_DEF:154 | R:141 O:13 | ph$0a028 ora #$80:154 |
| ph$129b9 | `sta,A` | behave_main_a994 | ang | 99 | 98 | 98 | HIT_DEF:99 | K:99 | ph$129b7 lda #$c0:99 |
| ph$1309e | `sta,A` | sub_geom_band_b075 | ang | 85 | 85 | 85 | HIT_DEF:85 | K:85 | ph$1309c lda #$40:85 |
| ph$13256 | `sta,A` | flip_setter_net_b23c | ang | 80 | 80 | 80 | HIT_DEF:80 | K:80 | ph$13254 lda #$c0:80 |
| ph$081d7 | `sta,X` | slot_decay_tail_81ca | i43 | 78 | 75 | 75 | HIT_DEF:78 | R:69 O:9 | ph$081d5 ora #$80:78 |
| ph$08204 | `sta,A` | slot_restart_tail_81f2 | dist | 69 | 69 | 69 | HIT_DEF:69 | K:69 | ph$08201 lda $8240,Y:69 |
| ph$1324a | `sta,A` | flip_setter_net_b23c | ang | 66 | 66 | 66 | HIT_DEF:66 | K:65 O:1 | ph$13248 lda #$40:66 |
| ph$0a01c | `sta,B` | slot_record_copy_9ff5 | ang | 46 | 46 | 46 | HIT_DEF:46 | O:42 K:4 | ph$0a01a lda $29:46 |
| ph$1322d | `sta,X` | flip_toggle_b21a | i43 | 28 | 28 | 28 | HIT_DEF:28 | R:28 | ph$1322b lda #$0:28 |
| ph$129f3 | `sta,A` | behave_main_a994 | ang | 22 | 22 | 22 | HIT_DEF:22 | K:22 | ph$129f1 lda #$0:22 |
| ph$09fb3 | `sta,X` | stream_strip_high_9fb1 | i43 | 22 | 21 | 21 | HIT_DEF:22 | R:21 O:1 | ph$09fb1 and #$7f:22 |
| ph$0b0b6 | `sta,A` | facing_store_pos_b0ab | ang | 19 | 19 | 19 | HIT_DEF:19 | O:12 K:7 | ph$0b0b3 tya $11a6:19 |
| ph$129c0 | `sta,A` | behave_main_a994 | ang | 19 | 19 | 19 | HIT_DEF:19 | K:19 | ph$129be lda #$40:19 |
| ph$13139 | `sta,X` | behav_typestream_load_b126 | i43 | 18 | 18 | 18 | HIT_DEF:18 | R:18 | ph$13137 lda ($29),Y:18 |
| ph$13217 | `sta,X` | flip_reset_gate_b203 | i43 | 17 | 17 | 17 | HIT_DEF:17 | R:17 | ph$13215 lda #$1:17 |
| ph$12a00 | `sta,X` | behave_main_a994 | i43 | 16 | 14 | 14 | HIT_DEF:16 | R:16 | ph$129fe lda #$1:16 |
| ph$08c94 | `sta,A` | slot_stream_arm_8c86 | dist | 13 | 13 | 13 | HIT_DEF:13 | O:7 K:6 | ph$08c92 lda #$0:13 |
| ph$1323e | `sta,A` | flip_setter_net_b23c | ang | 13 | 13 | 13 | HIT_DEF:13 | O:12 K:1 | ph$1323c lda #$c0:13 |
| ph$1816d | `sta,X` | slot_pre_state1_8164 | i43 | 13 | 12 | 12 | HIT_DEF:13 | R:13 | ph$1816b lda #$1:13 |
| ph$08674 | `sta,A` | anim6_timer_866b | dist | 12 | 12 | 12 | HIT_DEF:12 | K:8 O:3 PENDING:1 | ph$08672 lda #$0:12 |
| ph$13232 | `sta,A` | flip_setter_net_b23c | ang | 12 | 12 | 12 | HIT_DEF:12 | O:7 K:5 | ph$13230 lda #$40:12 |
| ph$1300e | `sta,X` | behave5_stage_dispatch_afef | i43 | 12 | 12 | 12 | HIT_DEF:12 | R:12 | ph$1300c lda #$1:12 |
| ph$184af | `sty,X` | slot_selector_a_845c | i43 | 11 | 11 | 11 | HIT_DEF:11 | R:11 | ph$18494 ldy #$2d:6 ph$1846d ldy #$33:5 |
| ph$0868d | `sta,X` | anim6_timer_866b | i43 | 11 | 11 | 11 | HIT_DEF:11 | R:10 PENDING:1 | ph$0868b lda #$0:11 |
| ph$0826e | `sta,A` | slot_timer_preset_825c | dist | 10 | 10 | 10 | HIT_DEF:10 | K:10 | ph$0826d tya $169d:10 |
| ph$0af90 | `sta,X` | cond_state_pick_af63 | i43 | 9 | 9 | 9 | HIT_DEF:9 | O:5 R:4 | ph$0af8e lda ($29),Y:9 |
| ph$13795 | `sta,X` | engage_state_net_b716 | i43 | 7 | 7 | 7 | HIT_DEF:7 | R:7 | ph$13793 lda $19:7 |
| ph$137ac | `sta,A` | engage_state_net_b716 | ang | 7 | 7 | 7 | HIT_DEF:7 | K:7 | ph$137a9 lda $b838,Y:7 |
| ph$0af24 | `sta,X` | state_zero_window_aeeb | i43 | 7 | 7 | 7 | HIT_DEF:7 | R:6 O:1 | ph$0af22 lda ($29),Y:7 |
| ph$1038a | `sta,X` | script_state_switch_8318 | i43 | 7 | 7 | 7 | HIT_DEF:7 | R:7 | ph$10388 lda #$19:7 |
| ph$08774 | `sta,A` | state26_gate_876b | dist | 7 | 7 | 7 | HIT_DEF:7 | K:7 | ph$08772 lda #$0:7 |
| ph$087b3 | `sta,X` | state26_gate_876b | i43 | 7 | 7 | 7 | HIT_DEF:7 | R:7 | ph$087b1 lda #$12:7 |
| ph$131dd | `sta,A` | behave10_pos_compare_b18d | ang | 6 | 6 | 6 | HIT_DEF:6 | K:6 | ph$131db lda #$80:6 |
| ph$0ae63 | `inc,X` | sprite_attr_dispatch_patch | i43 | 6 | 6 | 6 | RMW_HIT:6 | R:6 |  |
| ph$08749 | `sta,A` | anim9_hold_8740 | dist | 6 | 6 | 6 | HIT_DEF:6 | K:5 O:1 | ph$08747 lda #$0:6 |
| ph$08765 | `sta,X` | anim9_hold_8740 | i43 | 6 | 6 | 6 | HIT_DEF:6 | R:6 | ph$08763 lda #$0:6 |
| ph$08d99 | `sta,X` | state15_init_8d91 | i43 | 5 | 5 | 5 | HIT_DEF:5 | R:5 | ph$08d97 ora #$80:5 |
| ph$08d9d | `sta,A` | state15_init_8d91 | dist | 5 | 5 | 5 | HIT_DEF:5 | K:5 | ph$08d9b lda #$0:5 |
| ph$10364 | `sta,X` | script_state_switch_8318 | i43 | 5 | 5 | 5 | HIT_DEF:5 | R:5 | ph$10362 lda #$12:5 |
| ph$08589 | `sta,X` | slot_offset_level_8542 | i43 | 4 | 4 | 4 | HIT_DEF:4 | R:4 | ph$08587 lda #$0:4 |
| ph$12a4e | `sta,X` | timer_stage0_aa39 | i43 | 4 | 4 | 4 | HIT_DEF:4 | R:4 | ph$12a4c lda #$1:4 |
| ph$13859 | `sta,X` | timer_pair_gate_b83c | i43 | 4 | 4 | 4 | HIT_DEF:4 | R:4 | ph$13856 lda $b830,Y:4 |
| ph$087ce | `sta,A` | pose7scale_a_87bf | dist | 4 | 4 | 4 | HIT_DEF:4 | K:4 | ph$087cc lda #$2:4 |
| ph$08e5a | `sta,A` | knockback_state19_8e4c | dist | 4 | 4 | 4 | HIT_DEF:4 | K:4 | ph$08e58 lda #$3:4 |
| ph$12a49 | `sta,A` | timer_stage0_aa39 | ang | 3 | 3 | 3 | HIT_DEF:3 | K:3 | ph$12a47 lda #$80:3 |
| ph$13862 | `sta,A` | timer_pair_gate_b83c | ang | 3 | 3 | 3 | HIT_DEF:3 | O:3 | ph$13860 lda #$c0:3 |
| ph$086e0 | `sta,A` | anim8_timer_86d7 | dist | 3 | 3 | 3 | HIT_DEF:3 | K:2 O:1 | ph$086de lda #$0:3 |
| ph$086f4 | `sta,X` | anim8_timer_86d7 | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$086f2 lda #$0:3 |
| ph$08726 | `sta,A` | anim8_relay18_871d | dist | 3 | 3 | 3 | HIT_DEF:3 | K:3 | ph$08724 lda #$0:3 |
| ph$0873a | `sta,X` | anim8_relay18_871d | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$08738 lda #$18:3 |
| ph$1315e | `sta,X` | behave8_flip_rearm_b13c | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$1315c lda #$1:3 |
| ph$08703 | `sta,A` | anim7_relay18_86fa | dist | 3 | 3 | 3 | HIT_DEF:3 | K:2 O:1 | ph$08701 lda #$0:3 |
| ph$08717 | `sta,X` | anim7_relay18_86fa | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$08715 lda #$18:3 |
| ph$086bb | `sta,A` | anim7_timer_86b2 | dist | 3 | 3 | 3 | HIT_DEF:3 | K:2 O:1 | ph$086b9 lda #$0:3 |
| ph$086d1 | `sta,X` | anim7_timer_86b2 | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$086cf lda #$0:3 |
| ph$0afbb | `sta,X` | state_byte_immediate_afb5 | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$0afb7 lda ($29),Y:3 |
| ph$08812 | `sta,A` | pose7scale_b_8803 | dist | 3 | 3 | 3 | HIT_DEF:3 | K:3 | ph$08810 lda #$3:3 |
| ph$130b2 | `sta,X` | sub_geom_band_b075 | i43 | 3 | 3 | 3 | HIT_DEF:3 | R:3 | ph$130b0 lda #$1:3 |
| ph$129de | `sta,A` | behave_main_a994 | ang | 3 | 2 | 2 | HIT_DEF:3 | K:3 | ph$129db lda $aa14,Y:3 |
| ph$1378e | `sta,X` | engage_state_net_b716 | i43 | 2 | 2 | 2 | HIT_DEF:2 | R:2 | ph$1378c lda $19:2 |
| ph$131e4 | `sta,A` | behave10_pos_compare_b18d | ang | 2 | 2 | 2 | HIT_DEF:2 | K:2 | ph$131e2 lda #$0:2 |
| ph$13780 | `sta,X` | engage_state_net_b716 | i43 | 1 | 1 | 1 | HIT_DEF:1 | R:1 | ph$1377e lda $19:1 |
| ph$181ca | `sta,X` | state_write_table_81ca | i43 | 1 | 1 | 1 | HIT_ENTRY:1 | R:1 | ph$1824e tya $ca20:1 |
| ph$181d2 | `sta,A` | state_write_table_81ca | ang | 1 | 1 | 1 | HIT_DEF:1 | O:1 | ph$181cf lda $81f5,Y:1 |
| ph$083b9 | `sta,A` | slot_init_tail_b_83ad | dist | 1 | 1 | 1 | HIT_DEF:1 | O:1 | ph$083b7 lda #$4:1 |
| ph$083db | `sta,A` | slot_init_tail_b_83ad | dist | 1 | 1 | 1 | HIT_DEF:1 | K:1 | ph$083d9 lda #$0:1 |
| ph$12f4e | `sta,X` | behave3_partner_hold_af3a | i43 | 1 | 1 | 1 | HIT_DEF:1 | R:1 | ph$12f4c lda #$4b:1 |
| ph$09250 | `sta,A` | state06_watch_9247 | dist | 1 | 1 | 1 | HIT_DEF:1 | O:1 | ph$0924e lda #$0:1 |
| ph$12a42 | `sta,A` | timer_stage0_aa39 | ang | 1 | 1 | 1 | HIT_DEF:1 | K:1 | ph$12a40 lda #$0:1 |
| ph$131cf | `sta,A` | behave10_pos_compare_b18d | ang | 1 | 1 | 1 | HIT_DEF:1 | K:1 | ph$131cd lda #$40:1 |
| ph$13869 | `sta,A` | timer_pair_gate_b83c | ang | 1 | 1 | 1 | HIT_DEF:1 | K:1 | ph$13867 lda #$40:1 |
| ph$138a3 | `sta,X` | timer_pair_gate_b83c | i43 | 1 | 1 | 1 | HIT_DEF:1 | R:1 | ph$138a1 lda #$1:1 |

## T4 对照列与边界样本

| 项目 | 带 0 | 带 1 | 带 2 | 带 3 |
|---|---|---|---|---|
| dcand（最近 def 属宿主例程候选集）             | {"0": 25, "1": 2027, "null": 6} | {"0": 25, "1": 3015, "null": 12} | {"0": 24, "1": 3843, "null": 8} | {"0": 26, "1": 10139, "null": 47} |
| 入口例程钩（ok/shell/no）                 | 0/169/0 | 0/169/0 | 0/169/0 | 0/169/0 |
| def 执行数（三寄存器合计）                    | 25766994 | 23503956 | 51997859 | 51811241 |
| def 自检违例 defBad（硬零）                | 0 | 0 | 0 | 0 |
| def 不可算（I/O 窗口读等）                  | 100633 | 93761 | 185171 | 182646 |
| ANOM 总数                            | 0 | 0 | 0 | 0 |
| NMI/IRQ 进入次数                       | 0/8663 | 0/10082 | 0/19027 | 0/21352 |

### T4b HIT_ENTRY 弱证据样本（逐带，最多 6 笔）

- 带 0 f=3314 i43 站 ph$181ca slot=0 pre=179→post=8 pv=8 def=timer40_state_gate_822d
- 带 2 f=3314 i43 站 ph$181ca slot=0 pre=179→post=8 pv=8 def=timer40_state_gate_822d

### T4c RMW 站（内存读改写当作值来源的站；四带）

| 站点 | 家族 | 分类 | 带 0 | 带 1 | 带 2 | 带 3 |
|---|---|---|---|---|---|---|
| ph$0ae63 | i43 | RMW_HIT | 6 | 12 | 5 | 47 |
| ph$09959 | dist | RMW_HIT | 0 | 0 | 3 | 0 |

### T4d 距离折半站（slot_decay_tail_81ca）逐带：写入值 vs pre 的折半关系

- 带 0：{'post==pre>>1': 724, '非零 pre': 60, '零→零': 664, '总': 724}
- 带 1：{'post==pre>>1': 1107, '非零 pre': 51, '零→零': 1056, '总': 1107}
- 带 2：{'post==pre>>1': 1818, '非零 pre': 94, '零→零': 1724, '总': 1818}
- 带 3：{'post==pre>>1': 1868, '非零 pre': 231, '零→零': 1637, '总': 1868}
