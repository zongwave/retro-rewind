## 正对照（无突变，必须全绿；L6full 含 I5 join）

| 窗口件 | identities_fail | join | 裁决 |
|---|---|---|---|
| `L6win` | `—` | — | ✅ 全绿 |
| `L6full` | `—` | 12/12/bad0 | ✅ 全绿 |

## 突变（必须红，命中任一即算捕获）

| 突变 | 灌进去的错 | 必须变红 | 实际 identities_fail | 裁决 |
|---|---|---|---|---|
| `tbl_off1` | 坡道表基准挪一格（$A1EF→$A1EE） | `I1_value_law` | `I1_value_law` | ✅ 捕获（I1_value_law 红） |
| `byte_stale` | 现场字节拿上一笔的缓存比对 | `I2_live_byte` | `I2_live_byte` | ✅ 捕获（I2_live_byte 红） |
| `hdr_ign_d1` | 流头选择无视 $d1 恒认 $A15F（L06 实跑 $A17A） | `I3_hdr_choice` | `I3_hdr_choice` | ✅ 捕获（I3_hdr_choice 红） |
| `outcome_swap` | 游标转移预测 adv/hold 互换 | `I4_cursor_trans` | `I4_cursor_trans` | ✅ 捕获（I4_cursor_trans 红） |
| `frame_from_boot0` | 写行帧号记成 0（跨件 join 必差） | `I5_join_p128` | `I5_join_p128` | ✅ 捕获（I5_join_p128 红） |
