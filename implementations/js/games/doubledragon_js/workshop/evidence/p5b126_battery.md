| 突变 | 灌进去的错 | 带 | 必须变红 | 实际 checks_fail | 裁决 |
|---|---|---|---|---|---|
| `nointwrap` | 不包 interruptSequence（抢占笔没人名分） | `fuzz_long` | `R2_true_bypass_fuzz_long` | `B_base_fuzz_long R2_true_bypass_fuzz_long` | ✅ 捕获 |
| `hookalways` | 细判挂钩假装总是命中 | `fuzz_long` | `N_no_head_fuzz_long` | `B_base_fuzz_long N_no_head_fuzz_long R_preempt_pair_fuzz_long` | ✅ 捕获 |
| `pairall` | 配对口径改成『全部中断次数』 | `fuzz_long` | `B_base_fuzz_long` | `B_base_fuzz_long` | ✅ 捕获 |
| `routrename` | head_other 例程名换成假名 | `fuzz_long` | `H_rout_fuzz_long` | `H_rout_fuzz_long` | ✅ 捕获 |
| `intlogical` | 中断计数退回只看逻辑址 $8332（v3 之前的口径） | `play1` | `B_base_play1` | `B_base_play1 R_preempt_pair_play1` | ✅ 捕获 |
