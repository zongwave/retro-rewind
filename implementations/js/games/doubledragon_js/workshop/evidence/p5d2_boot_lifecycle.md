# P5d2 多重置 boot 生命周期与单一安装路径（schema dd2-p5d2/v1）

四档同一份仪器字节：`control`（不装钩）／`teardown`（新路径：装钩→跑→验→**拆钩**）／
`no-teardown`（旧口径：钩留着跨 boot＋事后修）／`doublewrap`（负对照：装完再故意套一层）。

| 带 | boots | std 八门到站（teardown） | doublewrap | 起表残留 boot≥2 | mod.gen 污染 boot≥2 | repair 次数 | 拆钩后全表钩数 |
|---|---|---|---|---|---|---|---|
| pause | 1 | 2663/2663/1188/1188/80/52/54/5695 | 5326/5326/2376/2376/160/104/108/11390 | 0 | 0 | 0 | 0 |
| over | 1 | 26495/26495/14084/14084/785/668/681/37395 | 52990/52990/28168/28168/1570/1336/1362/74790 | 0 | 0 | 0 | 0 |
| bossinj | 2 | 49822/49822/22146/22146/1434/906/928/111263 | 99644/99644/44292/44292/2868/1812/1856/222526 | 9 | 0/11 | 0/22 | 0 |
| play_l4 | 3 | 68451/68451/31501/31501/2211/1470/1505/117925 | 136902/136902/63002/63002/4422/2940/3010/235850 | 9 | 0/11/11 | 0/22/22 | 0 |
| play_l6 | 4 | 82596/82596/39432/39432/2565/1770/1807/170019 | 165192/165192/78864/78864/5130/3540/3614/340038 | 9 | 0/11/11/11 | 0/22/22/22 | 0 |

## 判据
J4 来路 sha 族＋带/帧/mode/门族＋boots⇄resets＋boot·bootend 行数⇄boots＋门名册⇄冻结名册；
S1 名册腿（在册性三方核＋审计面穷尽 checked⇄全名册条数）；A 同表腿（boot≥2 同一张 cpu.compiled）；
B boot 数腿（1/1/2/3/4 带各自 boots⇄预期）；D depth 腿（装后 1 层∧跑完复验 1 层∧到站层数恒 1∧nested 0∧origKind 全 pristine）；
K 遗留腿（teardown 装前恒 0；no-teardown boot≥2 非 idiom 门 1／idiom 门 0，且遗留钩归属＝自家）；
R 全表残留腿（整张编译表扫钩：teardown 每 boot 拆钩后 0 枚／下一 boot 起手 0 枚；no-teardown boot≥2 起手只剩**非 idiom 门那 9 枚**自家钩——idiom 门那 11 枚的钩没消失，是从表上转嫁给 shell.__idioOrig／mod.gen，由 G 腿接手；起表全表钩数还须⇄逐门装前层数逐枚对上）；
G idiom 生命周期腿（teardown 污染 0 枚且 repair 0 次；no-teardown boot≥2 污染＝11 枚 idiom 门×2 处且修完归零；doublewrap 同样污染但**不修**⇒ 2 层污染件原样留到 boot 末）；
T 守恒腿（Σboot＝tail 合计∧ΣrawDepth＝到站∧no-teardown⇄teardown 等∧doublewrap＝2×）；
P 扰动腿（四档逐 boot 行为指纹⇄control 逐字段等）；E 复算腿（r1⇄r2 逐行等）；
X 交叉对读（std 八门⇄p5b168 发布 fixed.gates，三带逐门等）；PIN（10 键×5 实测钉）；
DW（doublewrap 负对照：装后 2 层∧到站见 2 层∧nested>0∧hooked 桶非空∧boot≥2 装前就看见上一 boot 留的 2 层＝审计有牙的证人）。

## 只登记不作判据（声明盲区）
idiom shell 函数对象跨 boot **是同一枚**（module 缓存）⇒ 其内部 memo 状态是否跨 boot 泄漏不在本批判据内（P1-a 只审 mod.gen / __idioOrig 两处引用）；
doublewrap 档的到站是**人造**双层，不作为任何游戏结论；toStable 之外的 PPU 逐 dot 态不入指纹（P 腿取帧末整幅缓冲 sha＋寄存器＋cycles）；
扩门到站数为 0 的格（各带覆盖不同）只贡献结构证据；E 复算腿只跑 control／teardown 两档（另两档本就与它们同字节同代码路径）。

