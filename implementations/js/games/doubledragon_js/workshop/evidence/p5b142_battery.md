| 格子 | 期望 | rc | 判定 |
|---|---|---|---|
| BASE（无突变） | green | 0 | PASS |
| drop_gate2（删全部 gate2 行） | red | 1 | PASS |
| c1_plain（首条 gate2 gc1→$02） | red | 1 | PASS |
| ring_skew（同(f,lap) ring gc1+1） | red | 1 | PASS |
| w_ph_unlisted（首个 W3e ph 挪出候选） | red | 1 | PASS |
| 绿控 g_a04a5（gate2 g04a5+1，不消费） | green | 0 | PASS |
| 绿控 g_scan_d0（ring g0643+1，不消费） | green | 0 | PASS |
