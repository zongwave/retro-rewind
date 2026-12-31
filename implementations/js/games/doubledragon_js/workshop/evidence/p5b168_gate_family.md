# P5b168 p166 门族跨 boot 同族勘正（schema dd2-p5b168/v1）

同一份仪器字节跑两档：`fixed`＝每 boot 把表项解链到首轮原件再装钩（幂等恒单层，装完数自己层数≠1 启动即抛）；
`legacy-doublewrap`＝逐字复现 p166 的安装口径 `base=cpu.compiled[ph]`（boot≥2 时 base 就是自家上一轮钩件）。

| 带 | 帧 | boots | fixed gates（g245/g263/g26d/g317/g503/g110/g116/gnmi） | legacy gates（同序） | 膨胀量（同序） |
|---|---|---|---|---|---|
| pause | 3600 | 1 | 2663/2663/1188/1188/80/52/54/5695 | 2663/2663/1188/1188/80/52/54/5695 | 0/0/0/0/0/0/0/0 |
| over | 20300 | 1 | 26495/26495/14084/14084/785/668/681/37395 | 26495/26495/14084/14084/785/668/681/37395 | 0/0/0/0/0/0/0/0 |
| bossinj | 60000 | 2 | 49822/49822/22146/22146/1434/906/928/111263 | 49822/49822/32252/22146/1434/1349/928/160116 | 0/0/10106/0/0/443/0/48853 |

## 勘正账（p166 发布数字里含二次计数的门）
| 带 | 门 | 入口 | p166 发布值 | 校正值 | 膨胀量 |
|---|---|---|---|---|---|
| bossinj | g26d | ph$1426d | 32252 | 22146 | 10106 |
| bossinj | g110 | ph$14110 | 1349 | 906 | 443 |
| bossinj | gnmi | ph$1ec26 | 160116 | 111263 | 48853 |

- 逐门结论：膨胀只可能出现在**非 idiom 入口门 × boot≥2**（`installDepth` 证人：boot≥2 时只有非 idiom 门表项还是首轮钩件）。
- p5b167 已结的两个门（g26d/gnmi）本批**独立复现同一校正值**（X 腿＝两件出版物互洽，属转写，不冒充第二台仪器）。
- **不受影响的发布面**：p166 的 V1..V7 判据输入（evs／perSite(n·fr·par·xs)／events 键账／depCnt／depMiss／d317）两档**逐字等**（I 腿），
  因 p166 的依赖判据只看 DEPTH 的 truthy 值，双层包装不改真假 ⇒ **p166 的 V 判据零触动**，本批只动发布数字里的门计数。
- pause/over 两带 boots=1 ⇒ 两档 gates 逐字等（I 腿），p166 这两带的数字**不受影响**。

## 判据
J4 sha 族（producer/static/tape/p5b166/p5b167）＋带标签＋帧数＋boots⇄resets＋mode 字段（两档各查）＋depmiss 站点白名单＋产物内门名册⇄本件名册；
S1 静态腿：8 门 idiom 成员资格与例程名＝冻结字面名册⇄运行时 idiom 名册⇄仪器 meta 读数，三方逐门核；
L1/L2 复算腿：legacy 档 evs/perSite/events 键账/depCnt/depMiss/d317 与八个门 gates ⇄ p5b166 发布件逐字段等；
C 守恒腿（两档各跑）：逐门 ΣgatesByBoot＝tail.gates ∧ 行数⇄boots ∧ ΣrawDepth＝到站数；
F 结构腿：fixed 档 installChain 恒 1、nested 恒空、rawDepth 只有一层、origKind 全 pristine；装前遗留层数 boot1 全 0、boot≥2 非 idiom 门 1／idiom 门 0；
D 算术腿：boot1 增量两档逐字等；idiom 门两档逐字等且膨胀恒 0（legacy origKind 也全 pristine）；非 idiom 门 膨胀＝legacy−fixed＝fixed 的 boot≥2 到站数＝legacy nested＝legacy rawDepth 第二层＝legacy origKind.hooked，且 pristine＝fixed 到站数；
X 交叉对读：共有门 g263/g26d/g317/gnmi 的 fixed/legacy ⇄ p5b167 已发布 corrected/legacy.gates 逐门等；
I 零触动腿＋PIN 表（16 键×3 带，--dump-pin 实测回填）。

## 只登记不作判据（声明盲区）
depmiss 现场快照（frs/sp/pc/g）只登记不判据；events ctx 的 g 快照＝门计数本身，两档本就不同 ⇒ 不入 I 腿签名；
par 直方只作两档自洽，不对玩法下结论；rawDepth 的 >2 层形态本批未出现（未出现≠不可能）；
S1 只证「这一门在不在 idiom 名册里」，不证 idiom shell 语义的正确性。
