## 正对照（无突变，必须全绿）

| 窗口件 | identities_fail | 裁决 |
|---|---|---|
| `L4win` | `—` | ✅ 全绿 |
| `P1win` | `—` | ✅ 全绿 |
| `L6win` | `—` | ✅ 全绿 |
| `L6long` | `—` | ✅ 全绿 |

## 突变（必须红，命中任一即算捕获）

| 突变 | 灌进去的错 | 必须变红 | 实际 identities_fail | 裁决 |
|---|---|---|---|---|
| `no_rmw_first` | 丢掉 RMW 的第一条总线写（原值写回） | `I8_rmw_pair` | `I8_rmw_pair` | ✅ 捕获（I8_rmw_pair 红） |
| `skip_absx` | 把变址/间址索引族的写当作没看见（写本身照发生） | `I4_pre_chain I3_gate_cross` | `I4_pre_chain` | ✅ 捕获（I4_pre_chain 红） |
| `value_from_post_only` | 写前值取成写后值 | `I4_pre_chain` | `I4_pre_chain` | ✅ 捕获（I4_pre_chain 红） |
| `entry_cross_off` | 门入口读侧对照关掉（只数入口） | `I3_gate_cross` | `I3_gate_cross` | ✅ 捕获（I3_gate_cross 红） |
| `episodes_ignore_boot` | reset 不收段、boot 不种段 | `I9_episode_not_spanning_reset` | `I9_episode_not_spanning_reset` | ✅ 捕获（I9_episode_not_spanning_reset 红） |
