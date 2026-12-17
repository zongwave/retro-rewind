# P5b130 电池复放（P5b133）
# 复放时刻 2026-12-17T20:04:15Z，树＝2f9db4b（P5b132 代码件）
# driver sha256(12)=d1dafe47c8f0 tools/p130_battery.sh；量具 sha256(12)=005872ab2414 tools/p130_d1_writer.js
# 目的：确认 P5b132 改动后六条老突变仍在咬合（P5b132 段⑤遗留核验）。结果与原电池（13:48:40Z）除时间戳外逐行相等。

# P5b130 电池（2026-12-17T20:04:15Z）
- BASE play1 fail=0 rt_pred_mismatch=0
- BASE advL4 fail=0 rt_pred_mismatch=0
- BASE play_l12 fail=0 rt_pred_mismatch=0
- BASE L06 fail=0 rt_pred_mismatch=0
- BASE bossinj fail=0 rt_pred_mismatch=0
- BASE fuzz_long fail=0 rt_pred_mismatch=0
CAUGHT m_ignore_hi_nogrip got=[] want=[declared-nogrip：六带 out_above=0，hi 腿带内无样本可红——待证否声明]
CAUGHT m_pred_flip got=[I16_pred_zero] want=[I16_pred_zero]
CAUGHT m_reader_top got=[I6_r_site_sum] want=[I6_r_site_sum]
CAUGHT m_skip_e0 got=[I7c_cont_eq_e0] want=[I7c_cont_eq_e0]
CAUGHT m_thr_off1 got=[I16_pred_zero] want=[I16_pred_zero]
CAUGHT m_value_post got=[I3_w_pre_chain] want=[I3_w_pre_chain]
- SUMMARY BASE_RED=0 CAUGHT=6 MISSED=0
