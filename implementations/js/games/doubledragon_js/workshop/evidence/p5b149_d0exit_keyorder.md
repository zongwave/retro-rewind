# P5b149 p144 C7 d0exit 键序裁决：把 P5b148 的未裁决候选裁成 FRAGILE 并修

## 1 问句来源

P5b148 §4 把 p144_summarize.js C7 d0exit 的 `JSON.stringify` 直出比登记为同形状未裁决候选
（与 p147 C3 同形状；修前 :87 A2_stringifyViaVar、:88 A_pairCompare）。当时未裁：主档带
（l12/advL4/play1/boss 皆 class main）不带 d0exit 钉，该判据在主档带整段不跑，注入 exp_canon
也量不到它——183 段⑨(a) 预告需要含 d0exit 钉的带才裁得动。本批用 class b 带裁完：FRAGILE 成立，已修。

方法注记：动一个未裁决候选＝找能真正跑到该判据的带/钉件，不是放宽判据迁就跑不到的带。

## 2 裁决跑法与修前读数

带与件（`evidence/p5b144_runs/`）：`bl12`＝`t144b3_l12.jsonl.gz`（钉 4 笔，win [9000,9500]，
E.cross="l12"）；`badvL4`＝`t144b3_advL4.jsonl.gz`（钉 3 笔，E.cross="advL4"）。
突变＝expect 侧 `exp_canon`（键名递归排序，值一个不动）。

★cross 坑（本批照登）：bl12 的 `--cross` 必须取 `E.cross` 指向的主件（`t144_l12.jsonl`）；
拿 advL4 主件当 bl12 的 cross＝FAIL C8 交叉 ×7 假红。两案皆非本批判据，读 C7 前先对 cross。

修前（共享树原件）两带读数逐字：

```
FAIL C7 d0exit [{"f":9020,"fev":3,"a":3,"e0":1,"e1":0,"fdd":1,"cmd":5},{"f":9087,"fev":3,"a":128,"e0":128,"e1":0,"fdd":1,"cmd":6},{"f":9231,"fev":128,"a":64,…  （bl12，共 4 笔，全文 487 B）
FAIL C7 d0exit [{"f":9753,"fev":128,"a":3,"e0":0,"e1":0,"fdd":1,"cmd":6},{"f":9955,"fev":3,"a":64,"e0":65,"e1":0,"fdd":2,"cmd":7},{"f":10019,"fev":64,"a":128,"e0":128,"e1":0,"fdd":1,"cmd":7}]≠[{"a":3,"cmd":6,"e0":0,"e1":0,"f":9753,"fdd":1,"fev":128},…  （badvL4，共 3 笔）
```

两侧逐字段同值，只差键序：钉件＝mkexpect 写盘顺序，投影＝summarize 里 map 字面量顺序。
⇒ 裁决 FRAGILE：钉件重生成或投影侧键面重排都会假红。

## 3 修复

`tools/p144_summarize.js`：新增 `canon()`（键名递归排序序列化，C7 之前），C7 d0exit 两侧改过 canon；
并补空钉牙：`if(!(E.d0exit&&E.d0exit.length)) fail("C7 d0exit 无钉值集…")`——钉缺省/空集不再静默放行
（p148 给 p147 C4 补的同族牙）。
`sk()` 两处用法是扁平直方（键->计数），键序不进断言取值，本批不动（注释已写明）。

## 4 修后读数（p148 电池 36 格，evidence/p5b149_battery.tsv）

本批新增 4 格：

| 格 | 读数 | 含义 |
|---|---|---|
| p144b base | BASE-GREEN | bl12 带跑语义不变归一仍绿 |
| p144b exp_canon | GREEN-OK | canon 钉件键序不参与断言（修前＝FRAGILE） |
| p144b pin_empty:d0exit | CAUGHT | 空钉 1 行红（P5b148 主档该格 SKIP 保留照登） |
| regress p144/c7_NEED_RED | REINSTATED | `p148_revert.py p144_c7_stringify` 退回直出比＋空钉放行，对 canon 钉件即红，复现 §2 |

汇总 36 格：BASE-GREEN 5 / GREEN-OK 5 / CAUGHT 16 / MISSED 0 / NO-CONSUMER 5 / FRAGILE 0 /
REINSTATED 4 / SKIP 1 / BAD 0；两遍逐字节同（/tmp OUT 目录各跑一遍 diff 空）。

## 5 回归

- `p144_battery.sh`：六带 BASE 全绿，M1..M10 全 CAUGHT（红如单），G1 绿控绿。M8（d0exit-a 值突变）
  在 canon 比较下仍红＝数值牙没被形状修复磨掉。
- `p144_summarize.js` 单跑六带 FAIL 全 0：bl12 `PASS C7 d0exit 逐字段全等 n=4`、badvL4 `n=3`。
- p148 电池原有 32 格裁决逐一不变（对比 183 段汇总）。

## 6 登记表增删（重算 evidence/p5b148_parse_audit.json）

- p144_summarize.js 命中 -2（:87/:88 那条直出对，修掉），其余命中行号 +6（canon 注释与函数在上方）。
- p148_revert.py 新模式串面命同形状 +2（:25/:26；原 :14 被 docstring 顶到 :15）。
- 总命中 2579→2579、filesScanned 327 不变、byClass 各类计数不变。
- 总计数不变是巧合，搬动的是"代码命中→字面串命中"；登记仍只登记不裁决。

## 7 新登记盲形状（本批发现，不裁）

C8 的门槛是 `E.class==="b" && CROSS && E.cross`：class b 带不带 `--cross` 时 C8 整段静默不跑
（PASS/FAIL 都不出）。缺省 `--cross`＝无提示跳过七个交叉判据，与本批空钉牙同形状。
下一批候选：C8 段缺 cross 时出 FAIL 或显式 SKIP 行。

## 8 复算

```
gunzip -c evidence/p5b144_runs/t144b3_l12.jsonl.gz > /tmp/p149/p144_bl12.jsonl
gunzip -c evidence/p5b144_runs/t144_l12.jsonl.gz   > /tmp/p149/p144_l12.jsonl
node tools/p144_summarize.js /tmp/p149/p144_bl12.jsonl --expect evidence/p5b144_expect.json \
  --band bl12 --cross /tmp/p149/p144_l12.jsonl
python3 tools/p148_parsebreak.py exp_canon evidence/p5b144_expect.json /tmp/p149/exp.canon.json
node tools/p144_summarize.js /tmp/p149/p144_bl12.jsonl --expect /tmp/p149/exp.canon.json \
  --band bl12 --cross /tmp/p149/p144_l12.jsonl          # 修后 GREEN-OK；装回去后红
OUT=/tmp/xxx bash tools/p148_battery.sh                 # 36 格
```
