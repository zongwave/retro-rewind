# P5b150 缺参报红：class-b 带缺 `--cross` 时 C8 不再静默跳过

## 1 来源

P5b149 §7 登记的盲形状：C8 门槛原为 `E.class==="b" && CROSS && E.cross`——class-b 带不带
`--cross` 时七个交叉判据整段不跑且 PASS/FAIL 都不出＝缺参无提示。与本电池家族的空钉牙同形状，本批落地。

## 2 修复

`tools/p144_summarize.js`：门槛拆两支——`class==="b" && E.cross && !CROSS` 报
`FAIL C8 交叉牙未执行：带 <名> 声明 E.cross=<主件> 但缺 --cross（缺参不放行＝P5b150 补的牙）`；
其余走原支。main 带 `E.cross` 未声明，不进本支，行为不变。badvL4 同红（读数 FAIL 1 行）。
边界登记（不扩）：class-b 未声明 `E.cross`、或 main 带多传 `--cross`，均不报——在册无此类消费者，不过度外推。

## 3 电池两格（p148 电池 36→38 格，evidence/p5b150_battery.tsv）

| 格 | 读数 | 含义 |
|---|---|---|
| p144b nocross | CAUGHT | bl12 不传 --cross＝1 行红且红在 nocross 那行（红而不对行记 BAD） |
| regress p144/nocross | REINSTATED | `p148_revert.py p144_c8_silentskip` 退回静默支后同跑全绿＝复现修前形状 |

注：装回去副本只回退门槛代码，P5b150 注释文本仍在——复现的是行为形状，不是字节形状。

38 格汇总：BASE-GREEN 5 / GREEN-OK 5 / CAUGHT 17 / MISSED 0 / NO-CONSUMER 5 / FRAGILE 0 /
REINSTATED 5 / SKIP 1 / BAD 0；两遍逐字节同。

## 4 回归

- `p144_battery.sh`：GREEN-OK 7（六带 BASE＋G1）、CAUGHT 10（M1..M10 红如单）。b 带格本就带 `--cross`，不受门槛改动影响。
- 修后 `p144_summarize.js` 单跑六带 FAIL 全 0（b 带均带 cross）。
- 在册调用方核对：`grep p144_summarize tools/` 仅 p144_battery 与 p148_battery，两件的 b 带调用都传 cross。

## 5 登记表重算

`p5b148_parse_audit.json` 重算：命中仅行号平移（p144 :107→:110；p148_revert.py :15/:25/:26→:16/:30/:31），
无新增类、无新增内容命中；总 2579、filesScanned 327、byClass 各类不变。

## 6 复算

```
gunzip -c evidence/p5b144_runs/t144b3_l12.jsonl.gz > /tmp/p150/bl12.jsonl
node tools/p144_summarize.js /tmp/p150/bl12.jsonl --expect evidence/p5b144_expect.json --band bl12
# 修后：FAIL C8 交叉牙未执行…（rc≠0）；补 --cross 主件后全绿
OUT=/tmp/xxx bash tools/p148_battery.sh    # 38 格
```
