# P5b64 静态层：$446..$44f 读形态名册（对齐行走＋bank 归属）

口径：区间 $446..$44f，槽域 X∈[0,6]；已证例程 919 个 / 932 段 / 对齐指令 20761 条；RMW 也算读（先读后写）。

| 站 | log | bank | 指令 | 类 | RMW | 目标 | 例程 |
|---|---|---|---|---|---|---|---|
| ph$08075 | log$8075 | 4 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$0808c | log$808c | 4 | `lda $03ce,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$08091 | log$8091 | 4 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$080a1 | log$80a1 | 4 | `inc $03cc,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_scan_8058 |
| ph$080b4 | log$80b4 | 4 | `inc $03c1,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_animator_jmpi_80ad |
| ph$084ce | log$84ce | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_tag_848d |
| ph$084df | log$84df | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_tag_848d |
| ph$08520 | log$8520 | 4 | `ldy $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_tag_848d |
| ph$08537 | log$8537 | 4 | `ldy $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_tag_848d |
| ph$08633 | log$8633 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_opp_mark_861f |
| ph$0864f | log$864f | 4 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | anim_opp_mark_861f |
| ph$08657 | log$8657 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | anim_opp_mark_861f |
| ph$08795 | log$8795 | 4 | `lda $041e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state26_gate_876b |
| ph$08a7d | log$8a7d | 4 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08a86 | log$8a86 | 4 | `lda $03e0,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08a97 | log$8a97 | 4 | `dec $0432,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_main_8a5d |
| ph$08b6d | log$8b6d | 4 | `dec $0432,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_anim_watch_8b31 |
| ph$08b78 | log$8b78 | 4 | `and ($32),Y` | ALIAS |  | 运行期 | slot_anim_watch_8b31 |
| ph$08c3d | log$8c3d | 4 | `ora ($2),Y` | ALIAS |  | 运行期 | slot_snd_statee_8bfe |
| ph$08c9f | log$8c9f | 4 | `lda $03c1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_arm_8c86 |
| ph$08f5a | log$8f5a | 4 | `lda $03c1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state1c1d_sel_8f51 |
| ph$08f96 | log$8f96 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state1e_pairlink_8f72 |
| ph$09008 | log$9008 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | pairrespawn_9004 |
| ph$09043 | log$9043 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | pairrespawn_9004 |
| ph$092d9 | log$92d9 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | partner_reset_92c4 |
| ph$09325 | log$9325 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state28_partnerlock_9321 |
| ph$09339 | log$9339 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state28_partnerlock_9321 |
| ph$09399 | log$9399 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state4f_timer_9385 |
| ph$093ba | log$93ba | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state4f_timer_9385 |
| ph$093d0 | log$93d0 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state4f_timer_9385 |
| ph$0942a | log$942a | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state50_handoff_9423 |
| ph$0944f | log$944f | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state50_handoff_9423 |
| ph$094ae | log$94ae | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state51_handoff_94a7 |
| ph$094d5 | log$94d5 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state51_handoff_94a7 |
| ph$0951f | log$951f | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state52_release_9518 |
| ph$09554 | log$9554 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state52_release_9518 |
| ph$09561 | log$9561 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state52_release_9518 |
| ph$095a5 | log$95a5 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state53_flag_setter_95a1 |
| ph$095b4 | log$95b4 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state53_flag_setter_95a1 |
| ph$095df | log$95df | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state53_flag_setter_95a1 |
| ph$0961b | log$961b | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state54_reset_9617 |
| ph$09627 | log$9627 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state54_reset_9617 |
| ph$0967a | log$967a | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state55_release_9659 |
| ph$096bf | log$96bf | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state55_release_9659 |
| ph$09797 | log$9797 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | partner_gate_table_978a |
| ph$098d8 | log$98d8 | 4 | `inc $03c1,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state5e_relay_98c0 |
| ph$09905 | log$9905 | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state5f_partner_98f3 |
| ph$09ab0 | log$9ab0 | 4 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state72_table_9a9e |
| ph$09ad5 | log$9ad5 | 4 | `and ($21,X)` | ALIAS |  | 运行期 | state72_table_9a9e |
| ph$09b8a | log$9b8a | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state76_relay_9b6b |
| ph$09c64 | log$9c64 | 4 | `ora ($18,X)` | ALIAS |  | 运行期 | state79_pos_9c20 |
| ph$09c66 | log$9c66 | 4 | `ora ($a0,X)` | ALIAS |  | 运行期 | state79_pos_9c20 |
| ph$09c6b | log$9c6b | 4 | `ora ($2,X)` | ALIAS |  | 运行期 | state79_pos_9c20 |
| ph$09ce4 | log$9ce4 | 4 | `ora ($2,X)` | ALIAS |  | 运行期 | state7a_relay_9c7f |
| ph$09d5b | log$9d5b | 4 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | state7e_pursuit_9d46 |
| ph$09f9f | log$9f9f | 4 | `lda ($29),Y` | ALIAS |  | 运行期 | slot_stream_countdown_9f98 |
| ph$09fac | log$9fac | 4 | `lda ($29),Y` | ALIAS |  | 运行期 | slot_stream_countdown_9f98 |
| ph$09fb8 | log$9fb8 | 4 | `lda ($2b),Y` | ALIAS |  | 运行期 | stream_tail_timer_9fb6 |
| ph$0a01f | log$a01f | 5 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_record_copy_9ff5 |
| ph$0a0b7 | log$a0b7 | 5 | `ora ($12,X)` | ALIAS |  | 运行期 | scenestream_tail_a0b6 |
| ph$0a0b9 | log$a0b9 | 5 | `eor ($81,X)` | ALIAS |  | 运行期 | scenestream_tail_a0b6 |
| ph$0a0bc | log$a0bc | 5 | `ora ($31),Y` | ALIAS |  | 运行期 | scenestream_tail_a0b6 |
| ph$0a0c3 | log$a0c3 | 5 | `ora ($20),Y` | ALIAS |  | 运行期 | scenestream_tail_a0b6 |
| ph$0a104 | log$a104 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | scenestream_walk_a0e8 |
| ph$0a22b | log$a22b | 5 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | partner_load_a22b |
| ph$0a23c | log$a23c | 5 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | partner_load_a22b |
| ph$0a329 | log$a329 | 5 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | obj_gate_cond_a329 |
| ph$0a34c | log$a34c | 5 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_rec_copy_pair_a34c |
| ph$0a352 | log$a352 | 5 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_rec_copy_pair_a34c |
| ph$0a82e | log$a82e | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | hud_build_kick |
| ph$0ac85 | log$ac85 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | copy32_record_to_table |
| ph$0ad0c | log$ad0c | 5 | `lda $03c8,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_clear_if_flag34_8 |
| ph$0ad11 | log$ad11 | 5 | `dec $03c8,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_clear_if_flag34_8 |
| ph$0ada3 | log$ada3 | 5 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_presence_mask_apply |
| ph$0adb8 | log$adb8 | 5 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_presence_mask_apply |
| ph$0ae40 | log$ae40 | 5 | `inc $03e7,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | sprite_attr_dispatch_patch |
| ph$0ae68 | log$ae68 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | attr_vector_jmpi |
| ph$0ae9c | log$ae9c | 5 | `lda ($60),Y` | ALIAS |  | 运行期 | attr_vector_jmpi |
| ph$0aea6 | log$aea6 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | hp_sub_from_stream_ae9e |
| ph$0aeac | log$aeac | 5 | `lda $041e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hp_sub_from_stream_ae9e |
| ph$0aebb | log$aebb | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | hp_sub_from_stream_ae9e |
| ph$0aec4 | log$aec4 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | hp_sub_immediate_aec0 |
| ph$0aec8 | log$aec8 | 5 | `lda $041e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hp_sub_immediate_aec0 |
| ph$0aee2 | log$aee2 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_neg_or_guard_aeda |
| ph$0af09 | log$af09 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_zero_window_aeeb |
| ph$0af14 | log$af14 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_zero_window_aeeb |
| ph$0af1a | log$af1a | 5 | `lda $03e7,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state_zero_window_aeeb |
| ph$0af22 | log$af22 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_zero_window_aeeb |
| ph$0af33 | log$af33 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_pos_neg_branch_af2b |
| ph$0af5a | log$af5a | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_pos_neg_branch_af2b |
| ph$0af65 | log$af65 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | cond_state_pick_af63 |
| ph$0af6b | log$af6b | 5 | `lda $03e7,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cond_state_pick_af63 |
| ph$0af78 | log$af78 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | cond_state_pick_af63 |
| ph$0af8e | log$af8e | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | cond_state_pick_af63 |
| ph$0af99 | log$af99 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | facing_xor_state_af97 |
| ph$0afaa | log$afaa | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | facing_xor_state_af97 |
| ph$0afb7 | log$afb7 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_byte_immediate_afb5 |
| ph$0afdc | log$afdc | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0afe0 | log$afe0 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0aff5 | log$aff5 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0aff7 | log$aff7 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0aff9 | log$aff9 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0b003 | log$b003 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0b005 | log$b005 | 5 | `ora ($3,X)` | ALIAS |  | 运行期 | substream_call_by_table_afc2 |
| ph$0b033 | log$b033 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b04e | log$b04e | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b050 | log$b050 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b052 | log$b052 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b054 | log$b054 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b056 | log$b056 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b058 | log$b058 | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b05a | log$b05a | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b05c | log$b05c | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b05e | log$b05e | 5 | `ora ($1,X)` | ALIAS |  | 运行期 | stream_relocate_nested_b019 |
| ph$0b080 | log$b080 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | bcd_slot_score_b072 |
| ph$0b08c | log$b08c | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | nested_dispatch_b08a |
| ph$0b09f | log$b09f | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | nested_dispatch_offset_b096 |
| ph$0b0a6 | log$b0a6 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | nested_dispatch_offset_b096 |
| ph$0b0f6 | log$b0f6 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | state_if_negative_b0ee |
| ph$0b11e | log$b11e | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | substream_word_call_b10f |
| ph$0b122 | log$b122 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | substream_word_call_b10f |
| ph$0b134 | log$b134 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | substream_word_call_b10f |
| ph$0b165 | log$b165 | 5 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | hit_target_gate_b14b |
| ph$0b19a | log$b19a | 5 | `cmp $03c1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hit_target_gate_b14b |
| ph$0b1da | log$b1da | 5 | `cmp $03c1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hit_target_gate_b14b |
| ph$0b1fb | log$b1fb | 5 | `cmp $03c1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | hit_target_gate_b14b |
| ph$0b3fc | log$b3fc | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_table_ptr_gate |
| ph$0b401 | log$b401 | 5 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_table_ptr_gate |
| ph$0b410 | log$b410 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b419 | log$b419 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b41e | log$b41e | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b423 | log$b423 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b434 | log$b434 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b43d | log$b43d | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b442 | log$b442 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$0b447 | log$b447 | 5 | `lda ($2b),Y` | ALIAS |  | 运行期 | record8_load_recenter |
| ph$1007a | log$1007a | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_tick_806e |
| ph$10080 | log$10080 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_tick_806e |
| ph$100a6 | log$100a6 | 8 | `lda $0369,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_tick_806e |
| ph$10109 | log$10109 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10115 | log$10115 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10120 | log$10120 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10160 | log$10160 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$1016c | log$1016c | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$10185 | log$10185 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_script_tick_80c7 |
| ph$101f9 | log$101f9 | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_cmd_81d7 |
| ph$10289 | log$10289 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_state_gate_8279 |
| ph$102a4 | log$102a4 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_state_gate_8279 |
| ph$102c2 | log$102c2 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_swap_delta_82c2 |
| ph$1030a | log$1030a | 8 | `lda $0371,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_flagset_jsr_830a |
| ph$1031f | log$1031f | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_state_switch_8318 |
| ph$10332 | log$10332 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_state_switch_8318 |
| ph$10341 | log$10341 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_state_switch_8318 |
| ph$103b5 | log$103b5 | 8 | `lda $0369,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_relocate_83b0 |
| ph$103d4 | log$103d4 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_relocate_83b0 |
| ph$103d9 | log$103d9 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_relocate_83b0 |
| ph$10409 | log$10409 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_relocate_83b0 |
| ph$1040f | log$1040f | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_relocate_83b0 |
| ph$10490 | log$10490 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cam_pair_dist_846f |
| ph$1050e | log$1050e | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_gate_8507 |
| ph$10560 | log$10560 | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | type4_offset_gate_8560 |
| ph$10569 | log$10569 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | type4_offset_gate_8560 |
| ph$105e4 | log$105e4 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_fetch_85d3 |
| ph$105ea | log$105ea | 8 | `adc $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_fetch_85d3 |
| ph$105f0 | log$105f0 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_fetch_85d3 |
| ph$105f5 | log$105f5 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_fetch_85d3 |
| ph$105fa | log$105fa | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_fetch_85d3 |
| ph$1072e | log$1072e | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_record_resolve_871f |
| ph$10734 | log$10734 | 8 | `adc $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_record_resolve_871f |
| ph$10738 | log$10738 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$1073e | log$1073e | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$10750 | log$10750 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$10757 | log$10757 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$10762 | log$10762 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$10768 | log$10768 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | script_record_resolve_871f |
| ph$1077b | log$1077b | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$10781 | log$10781 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$10787 | log$10787 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$107bd | log$107bd | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$107c2 | log$107c2 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$107c7 | log$107c7 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$107e5 | log$107e5 | 8 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_script_engine |
| ph$108ce | log$108ce | 8 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cond_override_delta_sign |
| ph$1095d | log$1095d | 8 | `lda ($29),Y` | ALIAS |  | 运行期 | slot_target_arrive_88f3 |
| ph$10963 | log$10963 | 8 | `lda ($29),Y` | ALIAS |  | 运行期 | slot_target_arrive_88f3 |
| ph$109df | log$109df | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a06 | log$10a06 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | mode_state_remap_89b3 |
| ph$10a2d | log$10a2d | 8 | `lda $0381,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10a32 | log$10a32 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10a37 | log$10a37 | 8 | `lda $0381,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_dist_arbitrate_8a2d |
| ph$10aba | log$10aba | 8 | `cmp $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_anim_table_scan_8aac |
| ph$10ad7 | log$10ad7 | 8 | `ora ($2,X)` | ALIAS |  | 运行期 | obj_anim_table_scan_8aac |
| ph$10af2 | log$10af2 | 8 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | obj_anim_table_scan_8aac |
| ph$1252e | log$1252e | 9 | `inc $03a1,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12531 | log$12531 | 9 | `lda $03a1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12550 | log$12550 | 9 | `lda $0389,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12555 | log$12555 | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12564 | log$12564 | 9 | `dec $0389,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_service_a470 |
| ph$12580 | log$12580 | 9 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | sprite_merge_a580 |
| ph$12600 | log$12600 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_classifier_a5ee |
| ph$1261c | log$1261c | 9 | `lda $036b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_classifier_a5ee |
| ph$1272b | log$1272b | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_classifier_a5ee |
| ph$128b6 | log$128b6 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_measure_behav_a886 |
| ph$128cb | log$128cb | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_measure_behav_a886 |
| ph$129c5 | log$129c5 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | behave_main_a994 |
| ph$12a5a | log$12a5a | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_stage1_aa53 |
| ph$12a8e | log$12a8e | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_stage2_aa83 |
| ph$12abf | log$12abf | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_stage3_aabf |
| ph$12afa | log$12afa | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_stage4_aafa |
| ph$12bad | log$12bad | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state0_ab5e |
| ph$12c5a | log$12c5a | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12c6e | log$12c6e | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12c73 | log$12c73 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state1_ac0a |
| ph$12ce1 | log$12ce1 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_state1_ac0a |
| ph$12ce7 | log$12ce7 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_state1_ac0a |
| ph$12d29 | log$12d29 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state2_acf2 |
| ph$12d4f | log$12d4f | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state2_acf2 |
| ph$12d71 | log$12d71 | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state2_acf2 |
| ph$12d9a | log$12d9a | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_dist_gate_ad93 |
| ph$12dee | log$12dee | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12df9 | log$12df9 | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12e14 | log$12e14 | 9 | `lda $0363,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12e3c | log$12e3c | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12e48 | log$12e48 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12e62 | log$12e62 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state3_adcd |
| ph$12e7e | log$12e7e | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state5_ae78 |
| ph$12ea5 | log$12ea5 | 9 | `lda $036b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state5_ae78 |
| ph$12ec8 | log$12ec8 | 9 | `lda $036b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_state5_ae78 |
| ph$12ef2 | log$12ef2 | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_clear_aee9 |
| ph$12f99 | log$12f99 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | behave4_pair_measure_af5c |
| ph$13137 | log$13137 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | behav_typestream_load_b126 |
| ph$13161 | log$13161 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | behave8_flip_rearm_b13c |
| ph$13195 | log$13195 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | behave10_pos_compare_b18d |
| ph$132dd | log$132dd | 9 | `lda $044c,X` | INDEX_SLOT |  | $044c $044d $044e $044f | slot_classify_b2dd |
| ph$1338f | log$1338f | 9 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | pair_slot_scan_b38f |
| ph$133ab | log$133ab | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_slot_scan_b38f |
| ph$13438 | log$13438 | 9 | `cmp $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_relay_b432 |
| ph$1346d | log$1346d | 9 | `lda ($2f),Y` | ALIAS |  | 运行期 | pair_relay_alt_b44c |
| ph$13473 | log$13473 | 9 | `lda ($2f),Y` | ALIAS |  | 运行期 | pair_relay_alt_b44c |
| ph$134a0 | log$134a0 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_relay_tail_b478 |
| ph$134a5 | log$134a5 | 9 | `lda ($2f),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134aa | log$134aa | 9 | `lda ($2f),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134b7 | log$134b7 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134bd | log$134bd | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134c3 | log$134c3 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134c9 | log$134c9 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_relay_tail_b478 |
| ph$134f4 | log$134f4 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_relay_tail_b478 |
| ph$1356a | log$1356a | 9 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | pair_measure_setup_b54a |
| ph$1358c | log$1358c | 9 | `cmp ($29),Y` | ALIAS |  | 运行期 | pair_measure_setup_b54a |
| ph$135a0 | log$135a0 | 9 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | pair_measure_setup_b54a |
| ph$1362e | log$1362e | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_measure_setup_b54a |
| ph$13647 | log$13647 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | pair_measure_setup_b54a |
| ph$13678 | log$13678 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | class_adjust_sub_b653 |
| ph$1368c | log$1368c | 9 | `lda $044c,X` | INDEX_SLOT |  | $044c $044d $044e $044f | class_adjust_sub_b653 |
| ph$13745 | log$13745 | 9 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | engage_state_net_b716 |
| ph$137d3 | log$137d3 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | engage_state_net_b716 |
| ph$137f8 | log$137f8 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | engage_state_net_b716 |
| ph$13885 | log$13885 | 9 | `lda $0373,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer_pair_gate_b83c |
| ph$13f30 | log$13f30 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | prop_anchor_setup_bec7 |
| ph$13f52 | log$13f52 | 9 | `lda $035b,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | prop_anchor_setup_bec7 |
| ph$13f57 | log$13f57 | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | prop_anchor_setup_bec7 |
| ph$13f5c | log$13f5c | 9 | `lda ($29),Y` | ALIAS |  | 运行期 | prop_anchor_setup_bec7 |
| ph$140b8 | log$140b8 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_load_80ac |
| ph$140bf | log$140bf | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_load_80ac |
| ph$140c4 | log$140c4 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_load_80ac |
| ph$140d8 | log$140d8 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_priority_scan_80c9 |
| ph$14110 | log$14110 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_skip_810e |
| ph$14116 | log$14116 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_init_8116 |
| ph$1413f | log$1413f | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_init_8116 |
| ph$14145 | log$14145 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | spawn_record_init_8116 |
| ph$14263 | log$14263 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | player_stream_fetch |
| ph$142cd | log$142cd | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_flag_clamp_82cc |
| ph$14368 | log$14368 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_settail_8368 |
| ph$1436d | log$1436d | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_add754_836d |
| ph$14375 | log$14375 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_bcc_8375 |
| ph$14379 | log$14379 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | pos_delta_signed_8379 |
| ph$1439d | log$1439d | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_bcc_gate_839d |
| ph$143a1 | log$143a1 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | pos_add764_flag8_83a1 |
| ph$143b4 | log$143b4 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_7a8_83b4 |
| ph$143bb | log$143bb | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_7a4_relay_83bb |
| ph$143c6 | log$143c6 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_7a0_83c6 |
| ph$143fc | log$143fc | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_pair739_83fc |
| ph$14415 | log$14415 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$1441b | log$1441b | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$1442b | log$1442b | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$14430 | log$14430 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$1443d | log$1443d | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$14443 | log$14443 | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$1444d | log$1444d | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$14453 | log$14453 | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_stream_load_8406 |
| ph$1446e | log$1446e | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr7ff_spawnjsr_846e |
| ph$14479 | log$14479 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_fetch_7ac_8479 |
| ph$14493 | log$14493 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | objptr_wide8_set04_848e |
| ph$144aa | log$144aa | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | timer76c_gate_84a5 |
| ph$144bd | log$144bd | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | timer774_gate_84b8 |
| ph$144cb | log$144cb | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_ptr_reload_84cd |
| ph$144cf | log$144cf | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | stream_ptr_reload_84cd |
| ph$144d9 | log$144d9 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_ptr_store_84d9 |
| ph$144dd | log$144dd | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_ptr_store_84d9 |
| ph$14566 | log$14566 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | attr_byte_store |
| ph$14576 | log$14576 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | attr_triple_store |
| ph$1457c | log$1457c | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | attr_triple_store |
| ph$14582 | log$14582 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | attr_triple_store |
| ph$1460e | log$1460e | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$14621 | log$14621 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$14635 | log$14635 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$14641 | log$14641 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$14669 | log$14669 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$14671 | log$14671 | 10 | `lda ($0),Y` | ALIAS |  | 运行期 | slot_stream_interp |
| ph$147b2 | log$147b2 | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_emit |
| ph$147b8 | log$147b8 | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_emit |
| ph$147be | log$147be | 10 | `lda ($2),Y` | ALIAS |  | 运行期 | objptr_emit |
| ph$18076 | log$18076 | 12 | `lda $0369,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_state_remap_8061 |
| ph$18166 | log$18166 | 12 | `ldy $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_pre_state1_8164 |
| ph$18176 | log$18176 | 12 | `ldy $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_pre_state0_8176 |
| ph$181b7 | log$181b7 | 12 | `ldy $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | typepos_table_81b7 |
| ph$181cc | log$181cc | 12 | `ldy $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state_write_table_81ca |
| ph$181df | log$181df | 12 | `ldy $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | typepos_mask_81df |
| ph$18207 | log$18207 | 12 | `lda $0430,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer80_state_gate_8207 |
| ph$1820c | log$1820c | 12 | `dec $0430,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer80_state_gate_8207 |
| ph$1820f | log$1820f | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer80_state_gate_8207 |
| ph$1822d | log$1822d | 12 | `lda $0430,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer40_state_gate_822d |
| ph$18232 | log$18232 | 12 | `dec $0430,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer40_state_gate_822d |
| ph$18235 | log$18235 | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | timer40_state_gate_822d |
| ph$18256 | log$18256 | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | window_state35_8253 |
| ph$1825f | log$1825f | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | window_state35_8253 |
| ph$18286 | log$18286 | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | window_state3b_8286 |
| ph$1828b | log$1828b | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | window_state3b_8286 |
| ph$182d3 | log$182d3 | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state4f5x_classifier_82cb |
| ph$182e0 | log$182e0 | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | state4f5x_classifier_82cb |
| ph$18376 | log$18376 | 12 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | base_delta_gated_8374 |
| ph$183c1 | log$183c1 | 12 | `lda $0369,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pos_sub_gated_83c1 |
| ph$183e8 | log$183e8 | 12 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pos_add_dispatch_83e2 |
| ph$183f1 | log$183f1 | 12 | `lda $0369,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pos_add_dispatch_83e2 |
| ph$18422 | log$18422 | 12 | `lda $0432,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | countdown_tick_8422 |
| ph$18427 | log$18427 | 12 | `dec $0432,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | countdown_tick_8422 |
| ph$1842b | log$1842b | 12 | `lda $042e,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_target_gate_842b |
| ph$18439 | log$18439 | 12 | `lda $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_type_check_8435 |
| ph$1846f | log$1846f | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_selector_a_845c |
| ph$18496 | log$18496 | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_selector_a_845c |
| ph$184b7 | log$184b7 | 12 | `lda $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_active_gate_84b7 |
| ph$184c6 | log$184c6 | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_classify_lo_84c6 |
| ph$1853c | log$1853c | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_classify_mid_853c |
| ph$185aa | log$185aa | 12 | `lda $042c,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_engage_85aa |
| ph$185b5 | log$185b5 | 12 | `lda $0446,X` | INDEX_SLOT |  | $0446 $0447 $0448 $0449 $044a $044b $044c | slot_engage_85aa |
| ph$1870d | log$1870d | 12 | `ora ($2,X)` | ALIAS |  | 运行期 | slot_flag_c0_86fd |
| ph$1874b | log$1874b | 12 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | script_nudge_gate_8739 |
| ph$18783 | log$18783 | 12 | `ora ($1,X)` | ALIAS |  | 运行期 | script_nudge_gate_8739 |
| ph$188ce | log$188ce | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | rec_eq4_88c9 |
| ph$188d5 | log$188d5 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | rec_eq4_88c9 |
| ph$188dc | log$188dc | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | rec_eq4_88c9 |
| ph$188e3 | log$188e3 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | rec_eq4_88c9 |
| ph$188f5 | log$188f5 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | script_flag_dispatch_88f0 |
| ph$18945 | log$18945 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmp_pair_8945 |
| ph$1894d | log$1894d | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmp_pair_8945 |
| ph$1895b | log$1895b | 12 | `sbc ($2b),Y` | ALIAS |  | 运行期 | cmp_pair_ind_y_8958 |
| ph$18963 | log$18963 | 12 | `sbc ($2b),Y` | ALIAS |  | 运行期 | cmp_pair_ind_y_8958 |
| ph$18974 | log$18974 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmp16_ge_8974 |
| ph$1897d | log$1897d | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmp16_ge_8974 |
| ph$189a5 | log$189a5 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_advance_flag_89a1 |
| ph$189c9 | log$189c9 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | sub16_step_89c5 |
| ph$18a16 | log$18a16 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | mode34_89f7 |
| ph$18a3f | log$18a3f | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | mode34_89f7 |
| ph$18a5a | log$18a5a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | mode34_89f7 |
| ph$18a7d | log$18a7d | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18a90 | log$18a90 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18a98 | log$18a98 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18aaa | log$18aaa | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18ab2 | log$18ab2 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18ad1 | log$18ad1 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18ad6 | log$18ad6 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18adb | log$18adb | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18ae3 | log$18ae3 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | geom_gate_8a6e |
| ph$18b17 | log$18b17 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_rec_load_8b12 |
| ph$18c64 | log$18c64 | 12 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | boss_meter_8c5b |
| ph$18ddb | log$18ddb | 12 | `lda $0432,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | port_bump_8dd3 |
| ph$18f43 | log$18f43 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | script_cmd_dispatch_8f18 |
| ph$19004 | log$19004 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_input_wait_8fdf |
| ph$1901b | log$1901b | 12 | `lda $0432,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | cmd_input_wait_8fdf |
| ph$19040 | log$19040 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_init_9039 |
| ph$19047 | log$19047 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_init_9039 |
| ph$19050 | log$19050 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$19056 | log$19056 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$1905c | log$1905c | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$19062 | log$19062 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$19068 | log$19068 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$1906e | log$1906e | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$19074 | log$19074 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$1907a | log$1907a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$19080 | log$19080 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_record9_load_904e |
| ph$1909e | log$1909e | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_stage_reset_9086 |
| ph$190cb | log$190cb | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_count_load_90c9 |
| ph$19111 | log$19111 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_hint80_910a |
| ph$19120 | log$19120 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_hint03_911e |
| ph$1924e | log$1924e | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | cmd_snd_ind_924c |
| ph$192eb | log$192eb | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | record_pair_fetch_92d5 |
| ph$192f0 | log$192f0 | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | record_pair_fetch_92d5 |
| ph$19321 | log$19321 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$1932a | log$1932a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$19342 | log$19342 | 12 | `lda $0448,X` | INDEX_SLOT |  | $0448 $0449 $044a $044b $044c $044d $044e | slot_stream_spawn_92f7 |
| ph$1936f | log$1936f | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$1938a | log$1938a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$19390 | log$19390 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$19395 | log$19395 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$1939a | log$1939a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$1939f | log$1939f | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$193a4 | log$193a4 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$193a9 | log$193a9 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$193ae | log$193ae | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$193b4 | log$193b4 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | slot_stream_spawn_92f7 |
| ph$193be | log$193be | 12 | `lsr $0420,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193c3 | log$193c3 | 12 | `lda $0420,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193c7 | log$193c7 | 12 | `lsr $0420,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193cc | log$193cc | 12 | `adc $0420,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193d5 | log$193d5 | 12 | `asl $0420,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193df | log$193df | 12 | `lda $0420,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$193f1 | log$193f1 | 12 | `adc $0420,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | slot_stream_spawn_92f7 |
| ph$19571 | log$19571 | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | stage_param_snapshot_956f |
| ph$19576 | log$19576 | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | stage_param_snapshot_956f |
| ph$1957c | log$1957c | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | stage_param_snapshot_956f |
| ph$195af | log$195af | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$195b4 | log$195b4 | 12 | `lda ($29),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19619 | log$19619 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$1961e | log$1961e | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19625 | log$19625 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$1962a | log$1962a | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19631 | log$19631 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19638 | log$19638 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$1963d | log$1963d | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19642 | log$19642 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | player_spawn_init_95ad |
| ph$19733 | log$19733 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | grab_pair_service_9683 |
| ph$1974c | log$1974c | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | grab_target_set_974a |
| ph$19772 | log$19772 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | grab_attempt_9770 |
| ph$19783 | log$19783 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | grab_attempt_9770 |
| ph$197a7 | log$197a7 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | grab_attempt_9770 |
| ph$197ed | log$197ed | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$197f4 | log$197f4 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$197ff | log$197ff | 12 | `sbc ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$19804 | log$19804 | 12 | `sbc ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$19809 | log$19809 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$1980f | log$1980f | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$19819 | log$19819 | 12 | `sbc ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$1981e | log$1981e | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$19831 | log$19831 | 12 | `lda ($2b),Y` | ALIAS |  | 运行期 | box_contains_97eb |
| ph$198d5 | log$198d5 | 12 | `lda $0432,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pair_mode_select_98b6 |
| ph$1a5b3 | log$1a5b3 | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5b8 | log$1a5b8 | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5bd | log$1a5bd | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5c2 | log$1a5c2 | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5c7 | log$1a5c7 | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5cc | log$1a5cc | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5d1 | log$1a5d1 | 13 | `lda ($1d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5dc | log$1a5dc | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5e1 | log$1a5e1 | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5ec | log$1a5ec | 13 | `lda ($2d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5f1 | log$1a5f1 | 13 | `lda ($2d),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a5ff | log$1a5ff | 13 | `lda ($2b),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a609 | log$1a609 | 13 | `lda ($2b),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1a622 | log$1a622 | 13 | `lda ($2f),Y` | ALIAS |  | 运行期 | hud_attract_service_a55c |
| ph$1abb6 | log$1abb6 | 13 | `lda $0361,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pace_gate_abb0 |
| ph$1abd4 | log$1abd4 | 13 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pace_gate_abb0 |
| ph$1abfa | log$1abfa | 13 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pace_gate_abb0 |
| ph$1ac2a | log$1ac2a | 13 | `lda $0359,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | pace_phase_gate_ac22 |
| ph$1ae5f | log$1ae5f | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | record_stream_parse_ae5d |
| ph$1ae64 | log$1ae64 | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | record_stream_parse_ae5d |
| ph$1ae6b | log$1ae6b | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | record_stream_parse_ae5d |
| ph$1ae70 | log$1ae70 | 13 | `lda ($29),Y` | ALIAS |  | 运行期 | record_stream_parse_ae5d |
| ph$1aea4 | log$1aea4 | 13 | `lda ($2d),Y` | ALIAS |  | 运行期 | record_entries_build_ae87 |
| ph$1b314 | log$1b314 | 13 | `lda ($1b),Y` | ALIAS |  | 运行期 | scene_mode9_service_b266 |
| ph$1b33c | log$1b33c | 13 | `ora ($42),Y` | ALIAS |  | 运行期 | scene_mode9_service_b266 |
| ph$1b35c | log$1b35c | 13 | `ora ($42),Y` | ALIAS |  | 运行期 | scene_mode9_service_b266 |
| ph$1b4be | log$1b4be | 13 | `lda ($1b),Y` | ALIAS |  | 运行期 | scene_mode3_service_b37f |
| ph$1b4cd | log$1b4cd | 13 | `sbc ($b4,X)` | ALIAS |  | 运行期 | scene_mode3_service_b37f |
| ph$1b56b | log$1b56b | 13 | `cmp ($c0,X)` | ALIAS |  | 运行期 | scene_mode3_service_b37f |
| ph$1b57c | log$1b57c | 13 | `lda ($c2),Y` | ALIAS |  | 运行期 | scene_mode3_service_b37f |
| ph$1b5a2 | log$1b5a2 | 13 | `lda ($1b),Y` | ALIAS |  | 运行期 | scene_mode3_service_b37f |
| ph$1b71b | log$1b71b | 13 | `lda ($b7,X)` | ALIAS |  | 运行期 | scene_mode6_service_b5b9 |
| ph$1b761 | log$1b761 | 13 | `lda ($b7,X)` | ALIAS |  | 运行期 | scene_mode6_service_b5b9 |
| ph$1b899 | log$1b899 | 13 | `ora ($0,X)` | ALIAS |  | 运行期 | scene_mode7_service_b7ff |
| ph$1b8b3 | log$1b8b3 | 13 | `ora ($0,X)` | ALIAS |  | 运行期 | scene_mode7_service_b7ff |
| ph$1bad8 | log$1bad8 | 13 | `inc $03a1,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_ba70 |
| ph$1badb | log$1badb | 13 | `lda $03a1,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | scene_gate_ba70 |
| ph$1c086 | log$1c086 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c08c | log$1c08c | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c092 | log$1c092 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c098 | log$1c098 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c0a2 | log$1c0a2 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c0a5 | log$1c0a5 | 14 | `ora ($29),Y` | ALIAS |  | 运行期 | boot_scroll_init_c020 |
| ph$1c1ed | log$1c1ed | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_advance_record_c191 |
| ph$1c1f4 | log$1c1f4 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_advance_record_c191 |
| ph$1c1ff | log$1c1ff | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_advance_record_c191 |
| ph$1c205 | log$1c205 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_advance_record_c191 |
| ph$1c20b | log$1c20b | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_advance_record_c191 |
| ph$1c260 | log$1c260 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c267 | log$1c267 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c26c | log$1c26c | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c280 | log$1c280 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c285 | log$1c285 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c28e | log$1c28e | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c2f0 | log$1c2f0 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c2f5 | log$1c2f5 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c30a | log$1c30a | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c30f | log$1c30f | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c318 | log$1c318 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | scroll_record_tail_c213 |
| ph$1c32a | log$1c32a | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | attr_shadow_merge_c326 |
| ph$1c32f | log$1c32f | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | attr_shadow_merge_c326 |
| ph$1c372 | log$1c372 | 14 | `and ($8),Y` | ALIAS |  | 运行期 | attr_shadow_merge_c326 |
| ph$1c458 | log$1c458 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c45f | log$1c45f | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c46a | log$1c46a | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c470 | log$1c470 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c476 | log$1c476 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c4e9 | log$1c4e9 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c4f0 | log$1c4f0 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c4f5 | log$1c4f5 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c4fb | log$1c4fb | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c500 | log$1c500 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c513 | log$1c513 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c560 | log$1c560 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c565 | log$1c565 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c56b | log$1c56b | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c570 | log$1c570 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c585 | log$1c585 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | cam_scroll_emit_c3f4 |
| ph$1c8ee | log$1c8ee | 14 | `lda ($6),Y` | ALIAS |  | 运行期 | record_index_guard_c8ad |
| ph$1c933 | log$1c933 | 14 | `eor ($c9),Y` | ALIAS |  | 运行期 | div16_by_240 |
| ph$1c955 | log$1c955 | 14 | `ora ($1,X)` | ALIAS |  | 运行期 | div16_by_240 |
| ph$1c959 | log$1c959 | 14 | `ora ($1,X)` | ALIAS |  | 运行期 | div16_by_240 |
| ph$1c96d | log$1c96d | 14 | `ora ($0),Y` | ALIAS |  | 运行期 | div16_by_240 |
| ph$1c983 | log$1c983 | 14 | `and ($1f,X)` | ALIAS |  | 运行期 | div16_by_240 |
| ph$1cd41 | log$1cd41 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd6b | log$1cd6b | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd72 | log$1cd72 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd78 | log$1cd78 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd7e | log$1cd7e | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd84 | log$1cd84 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd8b | log$1cd8b | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1cd8f | log$1cd8f | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_script_exec_cd20 |
| ph$1ced9 | log$1ced9 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream_read_direct_ced7 |
| ph$1d14c | log$1d14c | 14 | `lda $0432,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d151 | log$1d151 | 14 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d15b | log$1d15b | 14 | `inc $03cc,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d15e | log$1d15e | 14 | `lda $03cc,X` | WIDE_X |  | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d172 | log$1d172 | 14 | `dec $03cc,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d179 | log$1d179 | 14 | `inc $03cc,X` | WIDE_X | 是 | $0446 $0447 $0448 $0449 $044a $044b $044c $044d $044e $044f | enemy_spawn_sweep_d140 |
| ph$1d25b | log$1d25b | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | spawn_origin_prep_d1ff |
| ph$1d270 | log$1d270 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | spawn_origin_prep_d1ff |
| ph$1d275 | log$1d275 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | spawn_origin_prep_d1ff |
| ph$1d27a | log$1d27a | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | spawn_origin_prep_d1ff |
| ph$1d27f | log$1d27f | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | spawn_origin_prep_d1ff |
| ph$1d2b1 | log$1d2b1 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | spawn_record_clip_d2a7 |
| ph$1d2b7 | log$1d2b7 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | spawn_record_clip_d2a7 |
| ph$1d2bd | log$1d2bd | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | spawn_record_clip_d2a7 |
| ph$1d2c2 | log$1d2c2 | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | spawn_record_clip_d2a7 |
| ph$1d40b | log$1d40b | 14 | `lda ($2b),Y` | ALIAS |  | 运行期 | spawn_record_clip_d2a7 |
| ph$1d422 | log$1d422 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_dispatch_d420 |
| ph$1d42a | log$1d42a | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_dispatch_d420 |
| ph$1d468 | log$1d468 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_copy_d466 |
| ph$1d46d | log$1d46d | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_copy_d466 |
| ph$1d473 | log$1d473 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_copy_d466 |
| ph$1d478 | log$1d478 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_copy_d466 |
| ph$1d481 | log$1d481 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d486 | log$1d486 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d48d | log$1d48d | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d494 | log$1d494 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d49e | log$1d49e | 14 | `sbc ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d4a5 | log$1d4a5 | 14 | `sbc ($2d),Y` | ALIAS |  | 运行期 | motion_arm_abs_off_d47f |
| ph$1d4ae | log$1d4ae | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4b3 | log$1d4b3 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4b9 | log$1d4b9 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4c1 | log$1d4c1 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4c8 | log$1d4c8 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4d0 | log$1d4d0 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_diff_d4ac |
| ph$1d4db | log$1d4db | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_anchor_d4d9 |
| ph$1d4e0 | log$1d4e0 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_anchor_d4d9 |
| ph$1d4e9 | log$1d4e9 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d4f1 | log$1d4f1 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d4f9 | log$1d4f9 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d4fe | log$1d4fe | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d507 | log$1d507 | 14 | `sbc ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d50e | log$1d50e | 14 | `sbc ($2d),Y` | ALIAS |  | 运行期 | motion_arm_vel_sub_d4e7 |
| ph$1d517 | log$1d517 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_two_offsets_d515 |
| ph$1d51f | log$1d51f | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_two_offsets_d515 |
| ph$1d527 | log$1d527 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_two_offsets_d515 |
| ph$1d52f | log$1d52f | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_two_offsets_d515 |
| ph$1d53a | log$1d53a | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_sub_d538 |
| ph$1d542 | log$1d542 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_sub_d538 |
| ph$1d54a | log$1d54a | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_sub_d538 |
| ph$1d54e | log$1d54e | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_sub_d538 |
| ph$1d557 | log$1d557 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_swap_diff_d555 |
| ph$1d55f | log$1d55f | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_swap_diff_d555 |
| ph$1d567 | log$1d567 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_swap_diff_d555 |
| ph$1d56f | log$1d56f | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_swap_diff_d555 |
| ph$1d57a | log$1d57a | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_b_rts_d578 |
| ph$1d57f | log$1d57f | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_b_rts_d578 |
| ph$1d586 | log$1d586 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_ba_d584 |
| ph$1d58b | log$1d58b | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_ba_d584 |
| ph$1d591 | log$1d591 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_ba_d584 |
| ph$1d596 | log$1d596 | 14 | `lda ($2d),Y` | ALIAS |  | 运行期 | motion_arm_set_ba_d584 |
| ph$1d77a | log$1d77a | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | sprite_seq_reload_d741 |
| ph$1d7d8 | log$1d7d8 | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | sprite_seq_reload_d741 |
| ph$1dff1 | log$1dff1 | 14 | `sbc ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1dff7 | log$1dff7 | 14 | `sbc ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1dffc | log$1dffc | 14 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e002 | log$1e002 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e009 | log$1e009 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e00f | log$1e00f | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e017 | log$1e017 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e01d | log$1e01d | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e027 | log$1e027 | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e02d | log$1e02d | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e032 | log$1e032 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e038 | log$1e038 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e03f | log$1e03f | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e045 | log$1e045 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e04d | log$1e04d | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e053 | log$1e053 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | stream_clamp_to_bounds |
| ph$1e062 | log$1e062 | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e067 | log$1e067 | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e071 | log$1e071 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e076 | log$1e076 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e084 | log$1e084 | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e089 | log$1e089 | 15 | `sbc ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e093 | log$1e093 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e098 | log$1e098 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e0b5 | log$1e0b5 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e0b8 | log$1e0b8 | 15 | `and ($29),Y` | ALIAS |  | 运行期 | four_way_in_range_test |
| ph$1e0e7 | log$1e0e7 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | table_window_bounds |
| ph$1e288 | log$1e288 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | record_write_stage_e247 |
| ph$1e2d7 | log$1e2d7 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | record_write_tileset_e296 |
| ph$1e84f | log$1e84f | 15 | `lda ($2b),Y` | ALIAS |  | 运行期 | collect_sort_entities |
| ph$1e854 | log$1e854 | 15 | `lda ($2b),Y` | ALIAS |  | 运行期 | collect_sort_entities |
| ph$1e873 | log$1e873 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_fetch_dispatch |
| ph$1e894 | log$1e894 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream2_emit_a |
| ph$1e899 | log$1e899 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream2_emit_a |
| ph$1e8a1 | log$1e8a1 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream3_emit_b |
| ph$1e8a6 | log$1e8a6 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream3_emit_b |
| ph$1e8ab | log$1e8ab | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_stream3_emit_b |
| ph$1e8ce | log$1e8ce | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_scaled_pair_emit |
| ph$1e8d3 | log$1e8d3 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_scaled_pair_emit |
| ph$1e8e0 | log$1e8e0 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_nested_stream |
| ph$1e8e5 | log$1e8e5 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_nested_stream |
| ph$1e90b | log$1e90b | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_sprite_delta |
| ph$1e944 | log$1e944 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_sprite_delta |
| ph$1e949 | log$1e949 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_sprite_delta |
| ph$1e952 | log$1e952 | 15 | `lda $044a,X` | INDEX_SLOT |  | $044a $044b $044c $044d $044e $044f | cmd_sprite_delta |
| ph$1e98e | log$1e98e | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_load_row_metric |
| ph$1e993 | log$1e993 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_load_row_metric |
| ph$1e9e1 | log$1e9e1 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_a |
| ph$1e9e6 | log$1e9e6 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_a |
| ph$1e9eb | log$1e9eb | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_a |
| ph$1e9f0 | log$1e9f0 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_a |
| ph$1ea05 | log$1ea05 | 15 | `lda ($2d),Y` | ALIAS |  | 运行期 | cmd_emit_records_a |
| ph$1ea2e | log$1ea2e | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_b |
| ph$1ea33 | log$1ea33 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_b |
| ph$1ea38 | log$1ea38 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_b |
| ph$1ea3d | log$1ea3d | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | cmd_emit_records_b |
| ph$1ea52 | log$1ea52 | 15 | `lda ($2d),Y` | ALIAS |  | 运行期 | stage_sprite_records |
| ph$1ea57 | log$1ea57 | 15 | `lda ($2b),Y` | ALIAS |  | 运行期 | stage_sprite_records |
| ph$1ea7d | log$1ea7d | 15 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_delta_from_record |
| ph$1eae0 | log$1eae0 | 15 | `lda ($2f),Y` | ALIAS |  | 运行期 | object_delta_from_record |
| ph$1f129 | log$1f129 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | demo_record_match_f110 |
| ph$1f130 | log$1f130 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | demo_record_match_f110 |
| ph$1f13b | log$1f13b | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | demo_record_match_f110 |
| ph$1f13e | log$1f13e | 15 | `and ($29),Y` | ALIAS |  | 运行期 | demo_record_match_f110 |
| ph$1f6b0 | log$1f6b0 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | vram_string_paint_f69b |
| ph$1f6b6 | log$1f6b6 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | vram_string_paint_f69b |
| ph$1f6bd | log$1f6bd | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | vram_string_paint_f69b |
| ph$1fb18 | log$1fb18 | 15 | `lda ($29),Y` | ALIAS |  | 运行期 | attract_text_driver_faaa |

分类计数 {"WIDE_X":159,"INDEX_SLOT":54,"ALIAS":455}；走段异常中断 0 次；守卫形态 `lda $0446,X` 站 8 条。
