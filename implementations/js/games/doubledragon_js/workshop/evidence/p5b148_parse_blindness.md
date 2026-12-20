# P5b148 解析失败盲：在册分析器的形状突变电池

来源＝领域线 P5c80 §⑤ 的一条口径：比较型断言对"解析失败"是盲的。比较只在两侧相等时成立，
解析失败常表现为 undefined/NaN/空集，于是"零命中""零违例"这类读数既可能是观测到零，也可能是没读到。
本批把这条口径变成可跑的电池，并对在册四件分析器（p144/p145/p146/p147 的 summarize）出一轮读数。

## 1 三件仪器与分工

| 件 | 角色 | 说明 |
|---|---|---|
| `tools/p148_parse_audit.js` | 登记器 | 只读扫 `tools/**.{js,py}`，按六类形状登记 文件:行:类:摘要 ⇒ `evidence/p5b148_parse_audit.json`。命中＝待复核，本件不判缺陷 |
| `tools/p148_parsebreak.py` | 突变注入器 | 只坏"取到值的那条路径的形状"，尽量让被比较的数值本身不变。run 件五种＋expect 件两种 |
| `tools/p148_battery.sh` | 裁决器 | 把突变件喂给在册分析器，读退出码也读正文；只有这一层出 CAUGHT/MISSED/FRAGILE 等裁决 |
| `tools/p148_revert.py` | 装回去 | 把本批修好的三条判据退回修前形状（改在副本上）。模式出现次数≠1 即报错退出 |

与 `p14x_bat_mut` 那批的分工：那批改**值**（值改错了判据要红），本批改**形状**（形状坏掉后判据还成不成立）。
读数七态：BASE-GREEN/GREEN-OK（语义不变归一后仍可跑）；CAUGHT（判据红）；MISSED（形状坏掉仍全绿＝真盲）；
NO-CONSUMER（判据一行没变＝改到的字段不进任何判据，登记非缺陷）；FRAGILE（语义不变的归一让它红＝断言把发射顺序算进去了）；
REINSTATED（装回去复现修前读数）；SKIP（该带/该件没这个形状，不是放行）。

## 2 六类突变

| kind | 改什么 | 打的是哪条路 |
|---|---|---|
| `base` | run 件逐行 parse+dump（键名排序） | 绿控：形状不动，只重排键序与空白 |
| `upper_hex` | 十六进制字符串值改大写 | `/^[0-9a-f]+$/` 型筛行把整行筛掉 |
| `hex_suffix` | 第一处十六进制串尾粘一个 `~` | `parseInt(x,16)` 静默吃掉前缀＝不报错的半解析 |
| `num_to_str` | 数值字段改成同数字面串的字符串 | `===` 与算术两条路各自的行为 |
| `tail_drop` | 删掉 `t=="tail"` 行 | 判据拿 undefined 参与比较：崩，还是绿 |
| `pin_empty` | expect 侧把某项钉字典换成 `{}` | `if(pin.length)`／`allow.length&&…` 型判据整段跳过 |
| `exp_canon` | expect 整件递归按键名排序 | 语义不变的归一；红了＝键插入顺序被算进断言 |

## 3 读数

全表＝`evidence/p5b148_battery.tsv`（32 格）。汇总：

```
BASE-GREEN=4 GREEN-OK=4 CAUGHT=15 MISSED=0 NO-CONSUMER=5 FRAGILE=0 REINSTATED=3 SKIP=1 BAD=0
```

复算（约 3 分钟，输入全从在库件解出）：`cd workshop && bash tools/p148_battery.sh`（`OUT=` 可换输出目录，默认 `/tmp/p148`）。
本批跑两遍，两遍 result.tsv 逐字节相同。
`SKIP` 那格＝`p144/pin_empty:d0exit`：p144 的 l12 是 main 档带，expect 里没有 `d0exit` 钉（钉在 bl12/badvL4 两个 b 档带），该件在此带上没有这个形状。

## 4 两格归一控先逮到两处 FRAGILE（真缺陷）

裁决发生在写扫描器之后：两处都不是扫描器报出来的，是绿控格报出来的。

**4a p147 C3 pinfail（修前 `p147_summarize.js:60-61`）**

修前形状：`const pk=JSON.stringify(tail.pinfail||{}), pe=JSON.stringify(E.pinfail||{});` 然后比两个串。
`tail` 侧由产器按到达顺序累积计数，`E` 侧由 `p147_mkexpect.js` 现算，键序由两条不同代码路径产生。
`base` 格只把 run 件按键名重排（值一个没动）即令 C3 红。
修＝新增递归规范化的 `canon()`，C3 两侧各自规范化后再比（现 `:29-31`、`:65-66`）。

**4b p146 `sk()` 浅排序（修前 `p146_summarize.js:37`）**

修前 `sk` 只排顶层键（`Object.fromEntries(Object.entries(o).sort(...))`）。
`exp_canon` 格只把 expect 件按键名重排，即令 `C4 wCmd` 假红：
`{"0":{"f":…,"v":6,"pre":6,"ph":103658}}` 对内层键序敏感（钉件里一项下面挂着一行一条记录）。
修＝`sk` 改递归排序（现 `:39-41`）。

**同形状但非风险（照登，不裁成缺陷）**：`p147_summarize.js:78-79` 的 C5 带口径也是就地串化比较，
但两侧都是本件内 `JSON.stringify({t,f,b})` 的字面量，字段顺序由同一行代码产生、不可分离，`base` 格下不动。

**同形状候选未裁决**：`p144_summarize.js:87-88` 的 C7 `pin=JSON.stringify(E.d0exit)` 与投影 `got` 相比，
属同一类。`p144/exp_canon` 实测 GREEN-OK（那条带的钉没被咬到），只登记不裁决。

## 5 `pin_empty` 逮到一处 BLIND（假阴）

`p147_summarize.js` C4 的 STA 分支修前是：

```
if(s.mn==="STA"){ const allow=(E.staPost&&E.staPost[s.phHex])||[]; if(allow.length&&!allow.includes(l.post)){…fail…} }
```

`allow` 为空 ⇒ 整条 STA 定值判据静默跳过。`staPost` 由 `p147_mkexpect.js` 的生产条件（样本数 `0<n≤5`）生成，
条件一变即可能出空集，届时 C4 全绿但 STA 的写值已无人检查。
把 `evidence/p5b147_expect.json` 的 `staPost` 换成 `{}` 跑原件＝修前 MISSED（全绿）。
修＝空集不放行：`if(!allow.length){…fail…} else if(!allow.includes(l.post)){…}`（现 `:73-75`）。
修后同格 CAUGHT（1 行红）。`p146/wCmd`、`p145/wEc` 两格修前就是 CAUGHT，不是本批补的。

## 6 装回去（REINSTATED）

"修完就绿"不证明修前有问题。`tools/p148_revert.py` 在副本上退回三个修前形状，电池要求复现修前读数：

| 格 | 期望读数 | 实测 |
|---|---|---|
| `p147/base_NEED_RED` | 修前形状遇键序归一即红 | REINSTATED |
| `p147/pin_empty:staPost` | 修前形状遇空钉仍全绿 | REINSTATED |
| `p146/exp_canon_NEED_RED` | 修前形状遇钉件归一即红 | REINSTATED |

三处模式与当前判据正文严格对应；再改这两件正文会让装回去变 BAD＝设计如此，须同步更新 `PAT`。

## 7 NO-CONSUMER 五格（登记，非缺陷）

- `p144` 的 `upper_hex`/`hex_suffix`/`num_to_str`：p144 的 `ph` 是数值字段（`"ph":103658`），注入器只改字符串值，
  该件唯一带字符串 `ph` 的行是 `flood_suppress`，而它的判据只看 `tag`。`num_to_str` 改到的 `pre/post` 只进
  `ms(k)` 直方图的对象键，键天然字符串化 ⇒ `"5"` 与 `5` 同形，读数不变。
- `p146`/`p145` 的 `tail_drop`：两件的 tail 行都不进任何判据。证人：
  `p146_summarize.js:31-32`、`:138-139` 显式 `.filter(({l})=>l.t!=="band"&&l.t!=="tail")`；
  `p145_summarize.js:31-32` 的 `inw` 要求 `l.f` 落窗，tail 行无 `f` ⇒ 被窗判据排除（`:90` 的窗内类型直方同一条 `inw`）。
- 这两件的"单 boot"主张不靠 tail 行，落在 band 行的 `resetFrames`：`p145_summarize.js:83-87`、
  `p146_summarize.js:120-123`、`:136-137`；四带钉值均为 `[]`（`win [9118,9338]`／`[9784,10037]`）。
  空对空只证明"这一跑没检测到复位"。在库正对照＝`evidence/l9plus_findings.md:12`：
  `tape_play_l12.json` 跑到 100000 帧时 `resets [48584, 82110]`。本批三件的跑只到窗口右端（9338/10037 帧），与那条不矛盾。
- `p147` 的 tail 有消费者（`tail.census`/`tail.w4a5Total` 进 C0/C1/C5）⇒ 同格 CAUGHT。

## 8 登记器的射程：它漏过 §4a，被电池逮到

第一版 A 类只认就地串化比较（`JSON.stringify(a)===JSON.stringify(b)`），E 类只认 `.filter(...).length`，
两处都漏掉 p147 修前的真实形状（先串化到变量再比；`for..of` 接 `filter`）。
两类正则各补一条后（`A2_stringifyViaVar`＋第二遍成对判定 `A_pairCompare`；`E_filterThenCount` 放宽到 `for..of` 形态），
对修前那份 p147 现算：`A_pairCompare` 命中 `:61`（就是 §4a 那个真缺陷）与 `:72`（§4 末的非风险那条），
`A2_stringifyViaVar` 命中 `:60`/`:71`，`E_filterThenCount` 命中 `:29`/`:36`。复算：

```
git show origin/main:implementations/js/games/doubledragon_js/workshop/tools/p147_summarize.js > /tmp/p148_pre/p147_summarize.js
node tools/p148_parse_audit.js /tmp/p148_pre
```

正对照：`evidence/p5b148_fixture/parse_fixture.js` 六类各一个已知正样本；电池格 `scanner/fixture_selftest` 要求夹具上六类各 ≥1 命中，
缺任一类＝扫描器对该类失明，它给的"零命中"就不再是证据。

全库计数（`node tools/p148_parse_audit.js > evidence/p5b148_parse_audit.json` 现算）：327 件 / 2579 处，
`B_defaultOnParse` 1554、`C_lookupDeref` 810、`E_filterThenCount` 119、`A_stringifyCompare` 45、`A2_stringifyViaVar` 37、
`A_pairCompare` 14、`D_parseIntNoRadix` 0。`D` 类 0＝`tools/` 下没有无进制的 `parseInt`，在册现场写的是 `parseInt(l.ph,16)`。
扫描器自身也被自己扫到 3 处（`p148_parse_audit.js:51,52` 的 `|| 0`／`|| {}`、`p148_revert.py:14` 内嵌的修前形状串），照登不裁。
在册近期家族（前缀 `p12[2-9]_`／`p1[34][0-9]_`，59 件）456 处。

★这些是待复核计数：本批只对 p144/p145/p146/p147 四件做过裁决，不外推到其余 2100+ 处。

## 9 改了什么、回归、他线引用面

改动的在库件两个（都在 workshop/tools）：

| 件 | 改动 | sha256 |
|---|---|---|
| `tools/p147_summarize.js` | 新增 `canon()`；C3 用规范化后比较；C4 STA 空钉不放行 | `9c819a78…` → `63d48d17f1f7f8a2cdc6f1dc9da2fd175e76dea404ba7c2ade8874b9ecbcb8f0` |
| `tools/p146_summarize.js` | `sk()` 浅排序 → 递归排序 | `ede5f92b…` → `7d5016a399424eb4f8b0f81331351fe1671a8f439169ae3027959739d30cccdf` |

两份 checksums 的对应行已同步勘正并各加一行注（旧值留档），`sha256sum -c` 两文件全绿。
未动：`evidence/p5b147_w4a5_writers.md`、`p5b147_expect.json`、九带 run 件、`p5b146_expect.json`、
`p5b145_nmi_chain.md`（他家按 sha 引用的是这些件的字节，本批不碰）。

回归（改完两件后各跑一遍）：

- `p147_battery.sh`：`play1` 9/9、`l12` 9/9、`menu` 7/7，`BAD=0`。
- `p145_battery.sh`：`CAUGHT=10`、`GREEN-OK=3`、`MISSED=0`，退出码 0。
- `p146_battery.sh`：`CAUGHT=12`、`GREEN-OK=3`、`MISSED=0`，退出码 0。
- `p148_battery.sh` 两遍逐字节相同。

零规则照旧：不改游戏代码、不命名 R-MOVE-2/3、`Game::tick()` 不接；本批只动取证仪器与证据件。
