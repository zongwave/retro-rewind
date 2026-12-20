# p5b143 电池 —— 分析器判据的牙齿登记

方法：对 `/tmp/p143/run/t143_<band>.jsonl` 的临时副本做单点突变（`tools/p143_bat_mut.js`），
再用 `tools/p143_summarize.js --expect evidence/p5b143_expect.json --band <band>` 复跑。
口径：**NotNeeded≠放行**——期望红的格必须出现名单内**全部** FAIL 行；出现名单外 FAIL 记 BAD；
绿控必须 rc=0。脚本＝`tools/p143_battery.sh`。

## 结果（重跑实录，BAD=0）
| 格 | 突变 | 带 | 期望红 | 结果 |
|---|---|---|---|---|
| BASE×5 | 无 | 五带 | 绿 | GREEN-OK |
| M1-dropchain | 删 chain 行 | l12 | C1 chain~fwC43＋钉计数 chain（2） | CAUGHT |
| M2-injectfw43 | 伪造 fwC43 行 | l12 | C1 chain~fwC43＋钉计数 fwC43（2） | CAUGHT |
| M3-drophead | 删一条 head 行 | l12 | C2 多出 lap＋C2 head＋钉计数 head（3） | CAUGHT |
| M4-head-starve | head 行搬进饥饿窗 | l12 | C3 饥饿窗＋钉计数 head（2） | CAUGHT |
| M5-bogus-w4a5 | W4a5 改名册外站 | l12 | 名册外写站＋钉计数 W4a5（2） | CAUGHT |
| M6-head-title | head 行搬进 title 窗 | boss | C2 head＋C4 title＋钉计数 head（3） | CAUGHT |
| M7-dropping | 删 ring 行 | fuzzL | 钉计数 ring（1） | CAUGHT |
| M8-break-reentry | 抹掉 NMI-RTI 重入对 | fuzzL | C1 NMI-RTI 重入＋C1 chain~fwC43（2） | CAUGHT |
| G1-green-unconsumed | 删无判据消费的 Wf1 行 | play1 | 绿 | GREEN-OK |

## 说明
- **M3/M6 三条红不是放宽**：删/搬一条 head 行同时打穿「lap 配对方向（C2）」与「head 总数（钉计数）」两道独立判据，
  C2 内部又多出/缺失两形各报一行——首跑时第 3 条 FAIL 是真信号，按口径补进名单而非放宽计数核对。
- **M8 的语义**：重入豁免（expect `nmi_reentry`）只豁免成对的 fwC43 双到达；把成对拆散必须红，
  证明豁免表不是万能缓冲。
- **G1 绿控**：Wf1 中未被名册/判据消费的删行不得引发红——防分析器对无关字节敏感刷存在感。
- expect 加载自检：跑 analyze 必须打印「钉计数」行；曾因 getArg 只认 `--band=X` 而静默丢 expect 出假 PASS，已修双形并入本口径。
