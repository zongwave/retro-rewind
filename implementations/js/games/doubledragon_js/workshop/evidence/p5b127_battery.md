| 突变 | 灌进去的错 | 件 | 必须变红 | 实际 identities_fail | 裁决 |
|---|---|---|---|---|---|
| `pred_no379` | 预测器漏掉「v==$0379 早退」这一判 | `p5b127_m_pred_no379.json` | `I3_pred_seq` | `I3_pred_seq I11_arms` | ✅ 捕获（I3_pred_seq 红） |
| `tbl_off1` | 查表下标错一格（$8558/$855B 偏移） | `p5b127_m_tbl_off1.json` | `I8_write_values` | `I8_write_values` | ✅ 捕获（I8_write_values 红） |
| `exit_swap` | 两出口计数互换（SEC/CLC 串用） | `p5b127_m_exit_swap.json` | `I4_exit_vs_obs` | `I4_exit_vs_obs I10_sta361` | ✅ 捕获（I4_exit_vs_obs 红） |
| `caller_fixed` | caller 归属写死成第一站（忽略栈/退休前驱） | `p5b127_m_caller_fixed.json` | `I5_caller_attr` | `I3_pred_seq I5_caller_attr` | ✅ 捕获（I5_caller_attr 红） |
| `no_preempt_split` | 抢占假退休混进真退休（p5b126 同型洞）→ 假笔流消失而中断计数照走 | `p5b127_m_no_preempt_split.json` | `I15_fake_pairing` | `I12_cross_channel I21_preempt_edge_pairs_save I15_fake_pairing I16_funnel_entry` | ✅ 捕获（I15_fake_pairing 红） |
| `pred_ge17_as_c1` | 把 v>=$17 预测成 C=1 | `p5b127_m_pred_ge17_as_c1.json` | `I3_pred_seq` | `I3_pred_seq` | ✅ 捕获（I3_pred_seq 红） |
| `span_logical` | span 判定退回逻辑址（对 chimera 失明） | `p5b127_m_span_logical.json` | `I18_jsr_reentry I19_enter_other_accounted I6_branch_legs` | `I6_branch_legs I18_jsr_reentry I19_enter_other_accounted` | ✅ 捕获（I18_jsr_reentry 红） |
