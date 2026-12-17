# P5b131 电池（2026-12-17T17:49:34Z）
- BASE play1 fail=0
- BASE advL4 fail=0
- BASE play_l12 fail=0
- BASE L06 fail=0
- BASE bossinj fail=0
- BASE fuzz_long fail=0
CAUGHT m_a20f_double got=[I6_a20f_via] want=[I6_a20f_via]
CAUGHT m_amb_forget got=[I14_amb_selfclosed,I16_read_closure] want=[I14_amb_selfclosed]
CAUGHT m_aperture_shell got=[] want=[declared-nogrip：门钩装在 gen 口径（入口指令）而非 compiled 外壳：拔掉 gen 口径记数后全部转入 GATE=compiled 口径＝计数随口径搬移（口径 A 证人），恒等式不红是设计]
CAUGHT m_e8a0_ctx got=[e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class] want=[e8a0_class]
CAUGHT m_fam_off1 got=[a1f9_family] want=[a1f9_family]
CAUGHT m_force_zero got=[I1_gate_nozero,I3_jmp_zero,I4_fam_zero] want=[I1_gate_nozero,I3_jmp_zero,I4_fam_zero] +ctl[t.totals.fam_entries>0]
CAUGHT m_gate_blind got=[I1_gate_nozero] want=[I1_gate_nozero]
CAUGHT m_hook_double_tail got=[I2_tail_eq] want=[I2_tail_eq] +ctl[t.totals.tail_hits-t.totals.gate_lda>0]
CAUGHT m_rdummy_off got=[] want=[declared-nogrip：拔哑读层后 1896 笔全部转由相邻对齐候选解释（idx 2154→4050），恒等式无一路可红——哑读层只决定角色标签，不决定读者归属；见账本 §读通道口径]
CAUGHT m_rroster_narrow got=[I11_r_roster] want=[I11_r_roster] +ctl[t.totals.r_offroster>0]
CAUGHT m_rstrict_off got=[] want=[declared-nogrip：关严格反解后 data 7436→0、idx 2154→9590（byMark 全额吸收），I14/I16 仍自洽＝严格层同样只决定角色标签不决定归属（与 rdummy_off 同族；本批勘正上批 rstrict→I14 红之说）]
CAUGHT m_w_unhook got=[I7_w_sum] want=[I7_w_sum]
- SUMMARY BASE_RED=0 CAUGHT=12 MISSED=0 VACUOUS=0 BAD=0
