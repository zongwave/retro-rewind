# LEDGER — ROM→JS 翻译台账（tools/tr_gen.js 生成 + 运行时命中证据）

验收运行：tapes/tape_long.json，20000 帧，全程与 oracle 逐帧 byte-exact
（machine_xcheck --translated --tape 判据；命中=至少执行过一次，未命中块仅静态转写）。

| bank | 块数 | 静态指令 | 执行块 | 执行指令 | 执行块占比 |
|---|---|---|---|---|---|
| bank0 | 243 | 1553 | 0 | 0 | 0.0% |
| bank1 | 370 | 1845 | 0 | 0 | 0.0% |
| bank2 | 2356 | 3615 | 1676 | 8588821 | 71.1% |
| bank3 | 191 | 1058 | 0 | 0 | 0.0% |
| bank4 | 1993 | 3443 | 1235 | 6852157 | 62.0% |
| bank5 | 711 | 2226 | 566 | 8815436 | 79.6% |
| bank6 | 1581 | 3677 | 832 | 2357597 | 52.6% |
| bank7 | 2676 | 4484 | 2295 | 176494680 | 85.8% |
| **合计** | 10121 | 21901 | 6604 | 203108691 | — |

执行覆盖以运行时锁步计数为准（machine_xcheck 打印 tr%）：脚本带 97.2%。

## 最热块 Top 40

| 标签 | CPU | 指令数 | 命中次数 |
|---|---|---|---|
| undefined | undefined | undefined | 35446592 |
| undefined | undefined | undefined | 35446592 |
| undefined | undefined | undefined | 35446592 |
| undefined | undefined | undefined | 4396911 |
| undefined | undefined | undefined | 4396911 |
| undefined | undefined | undefined | 4396911 |
| undefined | undefined | undefined | 689656 |
| undefined | undefined | undefined | 590720 |
| undefined | undefined | undefined | 581490 |
| undefined | undefined | undefined | 581490 |
| undefined | undefined | undefined | 581490 |
| undefined | undefined | undefined | 581490 |
| undefined | undefined | undefined | 581490 |
| undefined | undefined | undefined | 466536 |
| undefined | undefined | undefined | 466536 |
| undefined | undefined | undefined | 360172 |
| undefined | undefined | undefined | 360172 |
| undefined | undefined | undefined | 360172 |
| undefined | undefined | undefined | 278608 |
| undefined | undefined | undefined | 278608 |
| undefined | undefined | undefined | 261907 |
| undefined | undefined | undefined | 261907 |
| undefined | undefined | undefined | 261907 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233884 |
| undefined | undefined | undefined | 233253 |
| undefined | undefined | undefined | 233253 |
| undefined | undefined | undefined | 233253 |
