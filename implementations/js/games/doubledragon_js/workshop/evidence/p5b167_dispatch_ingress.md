# P5b167 派发器入口缺口逐笔归因（schema dd2-p5b167/v2）

同一份仪器字节跑两档：`fixed`＝每 boot 把表项解链到首轮原件再装钩（幂等恒单层，装完数自己层数≠1 启动即抛）；
`legacy-doublewrap`＝逐字复现 p166／P5b167-v2 的安装口径 `base=cpu.compiled[ph]`（boot≥2 时 base 就是自家上一轮钩件）。

| 带 | 帧 | boots | fixed g26d/g317 | fixed 缺口 | legacy g26d/g317 | legacy 缺口 | boot2 真到站(fixed) | legacy nested.g26d | legacy boot2 装后层数(ph$1426d) |
|---|---|---|---|---|---|---|---|---|---|
| pause | 3600 | 1 | 1188/1188 | 0 | 1188/1188 | 0 | 0 | 0 | 1 |
| over | 20300 | 1 | 14084/14084 | 0 | 14084/14084 | 0 | 0 | 0 | 1 |
| bossinj | 60000 | 2 | 22146/22146 | 0 | 32252/22146 | 10106 | 10106 | 10106 | 2 |

## 结论
- **机器侧**：g26d→g317 在 pause/over/bossinj 三带都是严格 1:1（含 bossinj 跨 boot）：fixed 档 `g26d==g317`、`#u==0`、`#o==0` 逐带绿（G2）。
- **仪器侧**：p166⑤ 与本仪器 v2 的 10106 差额＝自家钩件在第二个 boot 起被套第二层。机理三腿（tools/p167_probe_hookchain.js，不跑带）：
  A 两次 boot 的 `cpu.compiled` 是同一张对象（`enableCompiled` 里 `require(genPath)` 的模块缓存表）；
  B boot2 时 applyIdioms 把 idiom 入口（ph$14263/ph$14317/ph$1ec34）表项重置回 shell，非 idiom 入口（**ph$1426d/ph$1ec26**）表项**身份等于**首轮钩件＝遗留；
  C 按 v2 口径装完后一次派发（`step()` 的编译档派发就是 `fn(this)`）计数 +2 且钩件自嵌套 1 次；v3 口径 +1 且 0；单层对照 1/0。
- **算术闭合**（D1，同字节两档互算）：`legacy 缺口 == legacy #u == legacy nested.g26d == fixed boot2 真到站数`，且 `legacy.g26d == fixed.g26d + boot2 真到站数`。
- **锚定**（D2）：legacy 档 gates{g263,g26d,g317,gnmi}＋d317 与 p5b166 发布值逐带逐格相等＝先证实「legacy 档就是那台仪器的口径」，再拿发布数字算差额（转写≠独立确认）。
- **勘正账**（D3，逐带发布 corrected＝fixed.gates、inflate＝legacy−fixed）：idiom 入口门 inflate 恒 0；非 idiom 门 inflate＝该门 boot≥2 的到站数。
  bossinj 带（boots=2）受影响的是 g26d 与 **gnmi** 两个门 ⇒ p5b166 件里这两个门的 bossinj 数含二次计数，`corrected` 为校正值；其余两带 boots=1，两档读数逐字相同，p166 数字不受影响。
- **措辞勘正**：p166⑤「bossinj 带 g26d−g317=10106 ⇒ 派发器入边不止 ph$1426d 一路」作废——静态单入边（G6：字节形扫描恰 1 条）与动态严格 1:1（G2）同向，那半句本就是差额的推测措辞，动态侧相反。

## 判据
J4 sha 族（producer/static/tape/p5b166）＋带标签＋帧数＋boots⇄resets＋mode 字段（两档各查）；
G1 行级守恒（#a==na==g26d ∧ landHist 行级⇄预聚合 ∧ #p+#o==g317 ∧ #a−#p==#u ∧ byBoot 求和⇄tail ∧ boot 行数⇄boots−1）；
G2 fixed 严格 1:1 逐带；N1 fixed nested 恒空＋a 行无 nest 标记（legacy 档 nested.g26d 逐带钉）；
N2 钩层结构：装前遗留层数 boot1 全 0、boot≥2 非 idiom 门 1／idiom 门 0；装后我的层数 fixed 恒 1、legacy boot≥2 非 idiom 门 2（归类由 idiom 名册现算，不抄字面）；
D1 差额算术闭合；D2 p166 出版物锚定；D3 膨胀量账（idiom 门恒 0，非 idiom 门＝boot≥2 到站数）；
P1 探针腿（同一张表／boot2 不对称重置／一次派发 2 笔+自嵌套 1 vs 1 笔+0，单层对照 1/0，探针内建 idiom 归类⇄名册核对）；
G3/G3b 落点/槽0 直方逐带两档各钉；G6 静态可见入边＝单入边（字节形口径，jmpi／间址目标不在扫描面＝登记局限）。

## 只登记不作判据（声明盲区）
a 行 x/a/pc/sl 字段、p 行 pd 明细、samples 样本行、o 行现场、boot 行、girq 门（IRQ 只作交叠窗口分母，本批不对 IRQ 下结论）。
