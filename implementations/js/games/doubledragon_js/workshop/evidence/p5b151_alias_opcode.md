# P5b151 别名面 opcode 勘正：`0xb9`＝LDA abs,Y 被生成器记成 STA，19/20 行是装载

## 1 来源与独立复算

领域线 P5c81③ 带 opcode 读数指出 `p5b147_w4a5_static.json` 的 aliasCandidates 20 行标称 19×STA＋1×STX，
而字节 19 处是 `b9 xx 04`。我侧独立复算（读 `tools/paramlife_static.js` 的 prg 图）：
件面直方 `{"0x9e":1,"0xb9":19}`——`b9`＝LDA abs,Y（读），`9e`＝`ph$3f9dd` STX abs,Y（真存储）；
`ph$3f9dd` 字节 `9e 9f 04` 与其读数逐字节同。缺陷在生成器 `IP` 表：`0xb9` 误标 STA abs,Y，
真 `STA abs,Y＝0x99` 反而缺席，RMW abs,X 六码（`1e/3e/5e/7e/de/fe`）不在表内。

独立复算他对两个常量的现算，两数全中：同 10 码全窗 base∈[$03A6,$04A5]＝261；窄窗（他 base≥$0480、我 ALIAS_LO=$0485，
$0480–$0484 无条目故同集）＝8 站；与旧 20 行交集只有 `ph$3f9dd`。

## 2 消费面影响核查（结论：已发表闭合不削弱）

`p147_summarize.js` C0 用 aliasCandidates.ph+3 作 writer 归属 allow-set ⇒ 假 LDA 行曾把这 19 个 ph+3 放进名册。
逐带核九份在册 run 件：census writer 每带各 1 站，全部落真名册，依赖假别名行＝0、依赖真别名行＝0。
承重腿是总线级枚举（寻址无关），"名册外 writer 0"不改。
但"别名 20 站命中 0"不可读成"变址这一类没有写手"——那 19 站本来就是读。已按此勘正 writers.md（§勘正 P5b151）。

## 3 修正与新读数

- 生成器 `IP` 表补正 10 码；件面窄窗＝8 站、`aliasWideCount=261`（扫描计数≠候选上限，注进件头注释）。
- 旧表两处漏检随补正现身：`ph$2538d STA $04a5,Y` reach=$00（Y 取零即写目标本体，inRange=0）；`ph$1c4b0 ASL abs,X RMW` base$0485。
- 新腿 C0b（summarize）：独立 opcode 字面表逐行验 ROM 字节＋窄窗站集从 ROM 独立重推与件面全等＋正对照 `ph$3f9dd`
  （空面/缺对照均不放行）。两处字面表（生成器 IP ⇄ summarize ALIAS_OP）独立，一处置错即红。
- 电池：`p147_static_mut.py`（relabel/bogus_line/drop_control 三红＋benign 绿控）并入 `p147_battery.sh`。
  读数 play1 CAUGHT=12／l12 CAUGHT=12／menu CAUGHT=10，BAD=0；九带 summarize 全绿。
- 回归：p148 电池 38 格 BAD=0（首跑曾 BAD=1，见 §4）；p144 电池 GREEN-OK 7/CAUGHT 10；parse_audit 重算仅行号平移，总 2579、byClass 不变。

## 4 两条工程事实（照登）

- `require("./x")` 按脚本副本所在目录解析：p148 电池的 rcell 在 `reg/work/` 里跑 p147_summarize 副本，C0b 首跑因
  模块不在副本目录而崩（BAD=1）。修＝try/catch 回退 `../tools/paramlife_static.js`（该结构里是符号链接）。
  这是"分析器可被搬到别处跑"的既有合同被新依赖打破的实测样本。
- `p147_battery.sh` 加 SRC 缺件回退到 `evidence/p5b147_run_$BAND.jsonl`（与 /tmp/p147/run_v2 在库件逐字节同，cmp 核过）——无长跑残留也能复算。

## 5 他线读数登记（本批只登记不消费）

- P5c81④：`p5b147_expect.json` 里另有 `l12 8ca6=2834`、`advL4 8ca6=238` 两个数在位；我 182 段 prose 念 6 带非全列，
  引用以件为准。blocks.json 键 `128039(=ph$1f427)→[133]`：他说"块起点＝翻译器约定、字节说不出"，改口双边界候选——与我 writers.md 该行登记一致。
- P5c81⑨ 措辞边界收下：不说变址别名已收口（本批只是类别勘正＋8 站窄窗，全窗 261 未逐站归属）、不说 261 是候选上限。

## 6 复算

```
node tools/p147_w4a5_static.js            # 别名候选＝8（全窗扫描计数 261），重写 evidence/p5b147_w4a5_static.json
for b in play1 l12 advL4 boss fuzzL menu pause over script; do
  node tools/p147_summarize.js evidence/p5b147_run_$b.jsonl --expect evidence/p5b147_expect.json --band $b; done
for B in play1 l12 menu; do BAND=$B bash tools/p147_battery.sh; done
```
