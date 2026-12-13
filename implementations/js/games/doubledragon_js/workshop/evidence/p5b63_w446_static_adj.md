# P5b63 静态层：$446..$44f 写形态名册（对齐行走＋bank 归属）

口径：区间 $446..$44f，槽域 X∈[0,6]；已证例程 919 个 / 932 段 / 对齐指令 20761 条。

| 站 | log | bank(8K 槽) | 指令 | 类 | 目标 | 例程 |
|---|---|---|---|---|---|---|
| ph$0809a | log$809a | 4 | `sta $03ce,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$080a1 | log$80a1 | 4 | `inc $03cc,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$080b4 | log$80b4 | 4 | `inc $03c1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_animator_jmpi_80ad |
| ph$084e4 | log$84e4 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | anim_tag_848d |
| ph$084f9 | log$84f9 | 4 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | anim_tag_848d |
| ph$08654 | log$8654 | 4 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | anim_opp_mark_861f |
| ph$0865c | log$865c | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | anim_opp_mark_861f |
| ph$08777 | log$8777 | 4 | `sta $03e7,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state26_gate_876b |
| ph$08a55 | log$8a55 | 4 | `sta $03cc,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_reset_motion_8a51 |
| ph$08a66 | log$8a66 | 4 | `sta $03e7,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08a7a | log$8a7a | 4 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08a97 | log$8a97 | 4 | `dec $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08a9e | log$8a9e | 4 | `sta $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08b64 | log$8b64 | 4 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_anim_watch_8b31 |
| ph$08b6d | log$8b6d | 4 | `dec $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_anim_watch_8b31 |
| ph$08b74 | log$8b74 | 4 | `sta $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_anim_watch_8b31 |
| ph$08f9b | log$8f9b | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state1e_pairlink_8f72 |
| ph$0903c | log$903c | 4 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | pairrespawn_9004 |
| ph$0904a | log$904a | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | pairrespawn_9004 |
| ph$092de | log$92de | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | partner_reset_92c4 |
| ph$0933e | log$933e | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state28_partnerlock_9321 |
| ph$09347 | log$9347 | 4 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | state28_partnerlock_9321 |
| ph$093d5 | log$93d5 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state4f_timer_9385 |
| ph$09454 | log$9454 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state50_handoff_9423 |
| ph$094da | log$94da | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state51_handoff_94a7 |
| ph$09566 | log$9566 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state52_release_9518 |
| ph$095b9 | log$95b9 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state53_flag_setter_95a1 |
| ph$095e4 | log$95e4 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state53_flag_setter_95a1 |
| ph$0962c | log$962c | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state54_reset_9617 |
| ph$0967f | log$967f | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state55_release_9659 |
| ph$098d8 | log$98d8 | 4 | `inc $03c1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state5e_relay_98c0 |
| ph$0990a | log$990a | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state5f_partner_98f3 |
| ph$09a19 | log$9a19 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state69_arm_9a02 |
| ph$09be5 | log$9be5 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state77_init_9b9b |
| ph$09c09 | log$9c09 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state78_arm_9bf2 |
| ph$09c36 | log$9c36 | 4 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | state79_pos_9c20 |
| ph$0a241 | log$a241 | 5 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | partner_load_a22b |
| ph$0a252 | log$a252 | 5 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | partner_load_a22b |
| ph$0ad11 | log$ad11 | 5 | `dec $03c8,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_clear_if_flag34_8 |
| ph$0ad18 | log$ad18 | 5 | `sta $03e7,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_clear_if_flag34_8 |
| ph$0ae40 | log$ae40 | 5 | `inc $03e7,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | sprite_attr_dispatch_patch |
| ph$0ae4d | log$ae4d | 5 | `sta $03c8,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | sprite_attr_dispatch_patch |
| ph$0aeb6 | log$aeb6 | 5 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hp_sub_from_stream_ae9e |
| ph$0aed2 | log$aed2 | 5 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hp_sub_immediate_aec0 |
| ph$0b26f | log$b26f | 5 | `sta $03ee,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_state_gate_b210 |
| ph$0b273 | log$b273 | 5 | `sta $03e0,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_state_gate_b210 |
| ph$0b2d1 | log$b2d1 | 5 | `sta $03ee,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | proximity_hit_detect |
| ph$0b2d5 | log$b2d5 | 5 | `sta $03e0,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | proximity_hit_detect |
| ph$0b333 | log$b333 | 5 | `sta $03ee,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | proximity_hit_detect |
| ph$0b337 | log$b337 | 5 | `sta $03e0,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | proximity_hit_detect |
| ph$10085 | log$10085 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_tick_806e |
| ph$10090 | log$10090 | 8 | `sta $0369,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_tick_806e |
| ph$100f2 | log$100f2 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$1011a | log$1011a | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10132 | log$10132 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10137 | log$10137 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$1014b | log$1014b | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10171 | log$10171 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$1019e | log$1019e | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$101a3 | log$101a3 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$101b9 | log$101b9 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_81a7 |
| ph$101cc | log$101cc | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cmd_state_assign_81ca |
| ph$101d1 | log$101d1 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cmd_state_assign_81ca |
| ph$101e5 | log$101e5 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_81d7 |
| ph$1020f | log$1020f | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_8203 |
| ph$10263 | log$10263 | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_8236 |
| ph$10270 | log$10270 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_8236 |
| ph$10275 | log$10275 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_8236 |
| ph$102c9 | log$102c9 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_swap_delta_82c2 |
| ph$102d1 | log$102d1 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_swap_delta_82c2 |
| ph$102e3 | log$102e3 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_swap_delta_82c2 |
| ph$102e8 | log$102e8 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_swap_delta_82c2 |
| ph$1030f | log$1030f | 8 | `sta $0371,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_flagset_jsr_830a |
| ph$1039b | log$1039b | 8 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_clear_ctr_8399 |
| ph$103a1 | log$103a1 | 8 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_clear_ctr_gated_839f |
| ph$1040b | log$1040b | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_relocate_83b0 |
| ph$10411 | log$10411 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_relocate_83b0 |
| ph$10416 | log$10416 | 8 | `sta $0369,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_relocate_83b0 |
| ph$104ee | log$104ee | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_slot_init_84ca |
| ph$104f3 | log$104f3 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_slot_init_84ca |
| ph$1052f | log$1052f | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_gate_8507 |
| ph$10541 | log$10541 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_gate_alt_8535 |
| ph$10551 | log$10551 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_fix_8544 |
| ph$105c2 | log$105c2 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_flag_reset_85ab |
| ph$105cf | log$105cf | 8 | `sta $0381,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_flag_clear_85cd |
| ph$1095f | log$1095f | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_target_arrive_88f3 |
| ph$10965 | log$10965 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_target_arrive_88f3 |
| ph$10988 | log$10988 | 8 | `sta $0369,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_target_arrive_88f3 |
| ph$1098f | log$1098f | 8 | `sta $0369,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | flag_clear_clc_898d |
| ph$109cc | log$109cc | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$109d3 | log$109d3 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$109da | log$109da | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$109ec | log$109ec | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$109f3 | log$109f3 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$109fa | log$109fa | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a01 | log$10a01 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a13 | log$10a13 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a1a | log$10a1a | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a21 | log$10a21 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a29 | log$10a29 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a62 | log$10a62 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10a9c | log$10a9c | 8 | `sta $0381,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10aa2 | log$10aa2 | 8 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10aa8 | log$10aa8 | 8 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10ac9 | log$10ac9 | 8 | `sta $0381,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_anim_table_scan_8aac |
| ph$1246a | log$1246a | 9 | `sta $03a1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_flag_tramp_a463 |
| ph$12477 | log$12477 | 9 | `sta $0389,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12488 | log$12488 | 9 | `sta $0363,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$1249c | log$1249c | 9 | `sta $0383,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$124a7 | log$124a7 | 9 | `sta $0389,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$124c9 | log$124c9 | 9 | `sta $036b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$1252e | log$1252e | 9 | `inc $03a1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12564 | log$12564 | 9 | `dec $0389,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12569 | log$12569 | 9 | `sta $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12c01 | log$12c01 | 9 | `sta $036b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state0_ab5e |
| ph$12cce | log$12cce | 9 | `sta $036b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12ce3 | log$12ce3 | 9 | `sta $035b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12ce9 | log$12ce9 | 9 | `sta $0363,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12fbf | log$12fbf | 9 | `sta $044c,X` | INDEX_SLOT | $044c $044d $044e $044f | behave4_pair_measure_af5c |
| ph$12fd7 | log$12fd7 | 9 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | behave4_pair_measure_af5c |
| ph$130ee | log$130ee | 9 | `sta $044c,X` | INDEX_SLOT | $044c $044d $044e $044f | behave6_typegate_stream_b0b5 |
| ph$13321 | log$13321 | 9 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | slot_classify_b2dd |
| ph$13353 | log$13353 | 9 | `sta $044c,X` | INDEX_SLOT | $044c $044d $044e $044f | slot_classify_b2dd |
| ph$13eef | log$13eef | 9 | `sta $035b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | prop_anchor_setup_bec7 |
| ph$13f13 | log$13f13 | 9 | `sta $035b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | prop_anchor_setup_bec7 |
| ph$1820c | log$1820c | 12 | `dec $0430,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer80_state_gate_8207 |
| ph$18232 | log$18232 | 12 | `dec $0430,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer40_state_gate_822d |
| ph$1841b | log$1841b | 12 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_deactivate_8417 |
| ph$18427 | log$18427 | 12 | `dec $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | countdown_tick_8422 |
| ph$184b3 | log$184b3 | 12 | `sta $0430,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_selector_a_845c |
| ph$18500 | log$18500 | 12 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | slot_classify_lo_84c6 |
| ph$18506 | log$18506 | 12 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_classify_lo_84c6 |
| ph$1850d | log$1850d | 12 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_classify_lo_84c6 |
| ph$185ea | log$185ea | 12 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | slot_engage_85aa |
| ph$186e9 | log$186e9 | 12 | `sta $042c,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_index_86df |
| ph$186f9 | log$186f9 | 12 | `sta $042e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_index_86df |
| ph$18701 | log$18701 | 12 | `sta $042e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_flag_c0_86fd |
| ph$18de7 | log$18de7 | 12 | `sta $0432,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | port_bump_8dd3 |
| ph$18f29 | log$18f29 | 12 | `sta $0446` | EXACT | $0446 | script_cmd_dispatch_8f18 |
| ph$18f2c | log$18f2c | 12 | `sta $0447` | EXACT | $0447 | script_cmd_dispatch_8f18 |
| ph$18f2f | log$18f2f | 12 | `sta $044a` | EXACT | $044a | script_cmd_dispatch_8f18 |
| ph$18f32 | log$18f32 | 12 | `sta $044b` | EXACT | $044b | script_cmd_dispatch_8f18 |
| ph$19301 | log$19301 | 12 | `sta $036b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$19307 | log$19307 | 12 | `sta $044c,X` | INDEX_SLOT | $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$1930a | log$1930a | 12 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | slot_stream_spawn_92f7 |
| ph$1932e | log$1932e | 12 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | slot_stream_spawn_92f7 |
| ph$1933a | log$1933a | 12 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | slot_stream_spawn_92f7 |
| ph$1934e | log$1934e | 12 | `sta $0448,X` | INDEX_SLOT | $0448 $0449 $044a $044b $044c $044d $044e | slot_stream_spawn_92f7 |
| ph$19365 | log$19365 | 12 | `sta $044c,X` | INDEX_SLOT | $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$1938c | log$1938c | 12 | `sta $035b,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193b6 | log$193b6 | 12 | `sta $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193be | log$193be | 12 | `lsr $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193c7 | log$193c7 | 12 | `lsr $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193cf | log$193cf | 12 | `sta $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193d5 | log$193d5 | 12 | `asl $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193f8 | log$193f8 | 12 | `sta $0420,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$19594 | log$19594 | 12 | `sta $041e,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | dead_slot_mark_9588 |
| ph$195ca | log$195ca | 12 | `sta $044a` | EXACT | $044a | player_spawn_init_95ad |
| ph$195cd | log$195cd | 12 | `sta $044b` | EXACT | $044b | player_spawn_init_95ad |
| ph$195d0 | log$195d0 | 12 | `sta $0446` | EXACT | $0446 | player_spawn_init_95ad |
| ph$195d3 | log$195d3 | 12 | `sta $0447` | EXACT | $0447 | player_spawn_init_95ad |
| ph$1b656 | log$1b656 | 13 | `sta ($29),Y` | ALIAS | 运行期 | scene_mode6_service_b5b9 |
| ph$1b6f1 | log$1b6f1 | 13 | `sta ($b7,X)` | ALIAS | 运行期 | scene_mode6_service_b5b9 |
| ph$1b745 | log$1b745 | 13 | `sta ($b7),Y` | ALIAS | 运行期 | scene_mode6_service_b5b9 |
| ph$1b753 | log$1b753 | 13 | `sta ($b7),Y` | ALIAS | 运行期 | scene_mode6_service_b5b9 |
| ph$1b76f | log$1b76f | 13 | `sta ($b7,X)` | ALIAS | 运行期 | scene_mode6_service_b5b9 |
| ph$1bad8 | log$1bad8 | 13 | `inc $03a1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_ba70 |
| ph$1bae7 | log$1bae7 | 13 | `sta $03a1,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_ba70 |
| ph$1bcad | log$1bcad | 13 | `sta $0359,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_bc14 |
| ph$1bcb4 | log$1bcb4 | 13 | `sta $0361,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_bc14 |
| ph$1d15b | log$1d15b | 14 | `inc $03cc,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d172 | log$1d172 | 14 | `dec $03cc,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d179 | log$1d179 | 14 | `inc $03cc,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d1ac | log$1d1ac | 14 | `sta $03ce,X` | WIDE_X | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d1b1 | log$1d1b1 | 14 | `sta $044a,X` | INDEX_SLOT | $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d1b4 | log$1d1b4 | 14 | `sta $0446,X` | INDEX_SLOT | $0446 $0447 $0448 $0449 $044a $044b $044c | enemy_spawn_sweep_d140 |
| ph$1d80f | log$1d80f | 14 | `sta ($29,X)` | ALIAS | 运行期 | ram_clear_0300_dead_d803 |
| ph$1fd7b | log$1fd7b | 15 | `sta ($4),Y` | ALIAS | 运行期 | page4_fill_shift |

分类计数 {"WIDE_X":121,"INDEX_SLOT":42,"EXACT":8,"ALIAS":7}；走段异常中断 0 次。

非对齐字节扫描命中 364 处，其中不在任何已证例程内 44 处（只作宽窄反证，不作指令起始）。

旧 CAND 反解（selector_static.resolveWrite）对 abs/absX 存储站解析失败 50 站（本层不复用它）。
