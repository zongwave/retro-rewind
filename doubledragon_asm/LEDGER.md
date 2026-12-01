# LEDGER — ROM→JS 翻译台账（tools/tr_gen.js 生成 + 运行时命中证据）

验收运行：tapes/tape_script.json，3600 帧，全程与 oracle 逐帧 byte-exact
（machine_xcheck --translated --tape 判据；命中=至少执行过一次，未命中块仅静态转写）。

| bank | 块数 | 静态指令 | 执行块 | 执行指令 | 执行块占比 |
|---|---|---|---|---|---|
| bank0 | 243 | 576 | 0 | 0 | 0.0% |
| bank1 | 370 | 751 | 0 | 0 | 0.0% |
| bank2 | 642 | 1912 | 24 | 12822 | 3.7% |
| bank3 | 191 | 356 | 0 | 0 | 0.0% |
| bank4 | 800 | 2331 | 0 | 0 | 0.0% |
| bank5 | 279 | 885 | 109 | 1613405 | 39.1% |
| bank6 | 830 | 2472 | 0 | 0 | 0.0% |
| bank7 | 619 | 2809 | 209 | 34153267 | 33.8% |
| **合计** | 3974 | 12092 | 342 | 35779494 | — |

执行覆盖以运行时锁步计数为准（machine_xcheck 打印 tr%）：脚本带 97.2%。

## 最热块 Top 40

| 标签 | CPU | 指令数 | 命中次数 |
|---|---|---|---|
| undefined | undefined | undefined | 9572372 |
| undefined | undefined | undefined | 3846076 |
| undefined | undefined | undefined | 481626 |
| undefined | undefined | undefined | 360172 |
| undefined | undefined | undefined | 261907 |
| undefined | undefined | undefined | 86512 |
| undefined | undefined | undefined | 86512 |
| undefined | undefined | undefined | 27616 |
| undefined | undefined | undefined | 15817 |
| undefined | undefined | undefined | 15817 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 13804 |
| undefined | undefined | undefined | 12288 |
| undefined | undefined | undefined | 12033 |
| undefined | undefined | undefined | 10814 |
| undefined | undefined | undefined | 10353 |
| undefined | undefined | undefined | 9550 |
| undefined | undefined | undefined | 9550 |
| undefined | undefined | undefined | 9550 |
| undefined | undefined | undefined | 8504 |
| undefined | undefined | undefined | 7616 |
| undefined | undefined | undefined | 7376 |
| undefined | undefined | undefined | 6904 |
| undefined | undefined | undefined | 6212 |
| undefined | undefined | undefined | 6212 |
| undefined | undefined | undefined | 6212 |
| undefined | undefined | undefined | 6212 |
| undefined | undefined | undefined | 4596 |
