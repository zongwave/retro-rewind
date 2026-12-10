# double-dragon-ii — 领域模型（ADR-005 P5，进行中）

回答的问题不是"原程序怎么执行"（那是已收口的 JS 语义模式层），而是
"**这个游戏的场景、实体、规则、流程是什么**"——用可读 Rust 表达：
`Game::tick()` = input → player → entities → scripts → collision → camera。

## 纪律
- **无 golden 不落地**：每条规则必须复现 `specs/gamediff/` 定义的 dd2-trace golden
  （v1/v2/v3，由零 ROM 的 JS 复刻运行时生产，可信度经 machine_xcheck 机器级差分传递）。
- **一次一条**：一条规则一批，作用域写进规则文档；证据没闭合的部分（派发时机、参数
  生命周期、状态转换）留在契约里当 TODO，不用抽象把它们提前补齐。
- **无证据不命名**：地址/语义只在 idiom 层 doc 或 bot 实战口径有出处时断言，
  其余留 `TODO(evidence)`。
- 运行时零 ROM；本 crate 不接触任何 ROM 字节。

## 现状（2026-12-10，P5b2/P5b7/P5c1/P5c2/P5c3/P5c4 后）
- ✅ 领域词汇表：Pad/SceneMode/SlotState/WorldPos/Slot/EntityTable（出处见 domain.rs 注）
- ✅ golden 生产端：`workshop/tools/domain_trace.js`（`--contract v1|v2|v3`）+
  `tapes/trace_play1{,_v2,_v3}.jsonl`（同一 6000 帧实战带；v3 为超集，含 24 位坐标第 3
  字节、内核入参与调用粒度事件流 `mev`）
- ✅ golden 消费端：trace_golden.rs 6 测（解析/活性/状态字节证据域 + v3 字段与 mev 严格解析）
- ✅ 机器级 golden 生产端：`workshop/tools/kernel_grid.js` → `tapes/dd2_kernel_grid_v1.jsonl`
  （通道 **dd2-kernel-grid/v1**：参照机＝未 `enableCompiled` 的 `Machine`＋完整 ROM 图，在
  (θ,d)∈[0,255]² **全部 65,536 点**上逐点执行例程 `$9E38`，出口必须 ∈ 五个已知 RTS；另有槽/起始坐标/
  入口标志/零页垃圾四组无关性闸门 + 与实战带 T 事件互校 + 地道层整机快照对拍，共 10 道闸门。
  **与 dd2-trace 并列、分开引用**：本通道只证数值全定义域，不证何时调用）
- ✅ 规则 **R-PAD-1**（input 边沿锁存）：`domain::PadLatch`，差分 2773/2773 帧零误差
  （`tests/model_vs_trace.rs::model_matches_trace_pad_latch`，v2 golden，作用域=局内稳态）
- ✅ 规则 **R-MOVE-1**（运动内核位移）：`motion::displacement`，1822/1822 次实观测 24 位
  写回 Δ 逐位相等（`::model_matches_motion_kernel`，v3 golden；**未**接进 `Game::tick()`，
  接线所需派发时机/参数生命周期属 R-MOVE-2/3）。验证分工：Rust 测试只管「给定 θ,d 的数值律」，
  「哪个写回属于哪次内核调用」的配对关系由 JS 侧 `tools/motion_verify.js` 门禁验证（见契约 v3 节）
- ✅ **R-MOVE-1 升级为全定义域机器级等价**（P5c1）：`tests/machine_grid.rs` 8 测对
  `dd2-kernel-grid/v1` 差分——**65,536/65,536 点**模型 Δ 与机器写回逐位相等；四臂=象限派发、
  24 位进/借位链（两个方向的回绕样本都在 golden 里，缺一个方向即判未测）、`$1A/$1B` 折叠
  （证人只能在 `$9E67` 取：移位乘法把被乘数本身消耗成 0，出口值恒 00/00 不是证人）、
  `d==0` 是唯一不写坐标的输入、两轴第 3 字节确实落在累加器的**相反两端**
  （X 的 `$A4` 在 traced 整数之下 ⇒ sub-pixel 见证 54 例；Y 的 `$9B` 在 traced 整数之上）——
  全部由机器而非反汇编读法钉住。机器网格与实战带 1822 个 T 事件**不经模型**互校也必须相等
  （`machine_grid_agrees_with_the_played_tape`）。仍未接进 `Game::tick()`
- ✅ 第二条机器级网格通道 **dd2-predicate-grid/v1**（P5c2）：`workshop/tools/predicate_grid.js`
  → `tapes/dd2_predicate_grid_v1.jsonl` ＋ `tapes/dd2_predicate_live_v1.jsonl`。参照机在
  **δ=(Y−X) mod 2^16 的全部 65,536 个取值**上逐点执行判定例程 `$B35A`，出口必须 ∈ 两个已知 RTS，
  零页写手必须只有 `$29/$2A`；定义域坍缩（结果只依赖 δ）由 G2/G3/G4/G5 用机器 vs 机器证明；
  实战带 12,493 条真调用（地道层编译机＋idiom，四盘）逐条与网格相同 ⇒ 9/9 闸门
- ✅ **机器级数值律（非领域规则，不命名 `R-*`）**：`ring16::{ring_delta16, abs_ring_delta16,
  beyond_threshold, RingPredicate}` ＝ `$B35A` 的 16 位环距与阈判定；`tests/predicate_grid.rs` 7 测——
  65,536/65,536 点模型＝机器写回与返回进位；阈边界**从 golden 反读**＝（最大 C=0 写回 3, 最小 C=1
  写回 4）而不采信本 crate 的常量；「返回站点」与「状态位」两条独立机器观测互证；环对称与 `$8000`
  不动点；12,493 条实战带三重对账（操作数→δ、网格、模型）；`$92:$9B` 与 traced `y16=$89:$92`
  确为不同字节对（`Coord24::to_high16()` / `to_low16()`，实战带上 14,353/14,381 个非零 Y 坐标两者不同）。
  **P5b37 明令：纵深阈 4 是机器级筛选语义，不得改写成游戏规则** ⇒ 这块永远是「机器怎么算」，
  不是「游戏是什么」；何时调用 `$B35A`、谁装载 `$0092/$009B` 属 dd2-trace 与 P5b36/P5b37 漏斗取证，
  两条通道互不背书
- ✅ 第三条机器级网格通道 **dd2-state-predicate-grid/v1**（P5c3）：`workshop/tools/state_predicate_grid.js`
  → `tapes/dd2_state_predicate_grid_v1.jsonl` ＋ `tapes/dd2_state_predicate_live_v1.jsonl`。参照机执行
  六字段状态谓词 `$B394`（P5b37 漏斗里的 B6 **主筛**）。定义域是 2^48 ⇒ **分层证法**：逐字段全 256
  扫描（全量，六张机器表）× 8 组「其余五字段=机器认证通过值」上下文 ＋ 65,536 个随机 48 位点的
  **抽样**合取律 ＋ 短路次序由**落网分支**（进入共用 `SEC/CLC` 尾巴前最后执行的那条指令）给出并与
  反汇编分支站表双向对拍 ⇒ 11/11 闸门；重跑逐字节一致。主证不是执行步数：段3 两条出口指令条数差 2
  ⇒ `$B3BB` 之后所有落网深度 +2，步数是上下文相关的（首版因此红了两道闸门，见证据 §7①②）。
  实战带四盘 101,334 条真调用逐条与六张表相同（去重后 310 个六元组）
- ✅ **机器级状态谓词（非领域规则，不命名 `R-*`）**：`state_pred::{SlotFields, Decision, Decider}`
  ＝ `$B394` 的六段短路（`field_rejects` 单字段谓词／`first_reject` 合取律／`decision` 落网站点）；
  `tests/state_predicate_grid.rs` 8 测——6×256 因子表＝模型；六个**拒绝字面量从 golden 反读**
  （f5 恰 {$1E}、f4 恰 {$7F,$FF}、f3 恰 `A&$C0==$C0`、f2 恰 bit7 清零 ∪ {$A7,$A8,$AA,$EA,$EB,$EC}）
  而不采信本 crate 的常量；65,536 抽样点上合取律与短路次序（首个拒绝字段＝落网站点归属字段）双向相同；
  站点分层与 golden head 的站点表↔crate `Decider::field()` 互校；步数通道与 head 静态模型自洽且
  长路由 +2 有 >1,000 证人；**极性断言**（机器 C=0 是放行，`idiom/entities.js` 头注写反，勘误只登记
  不改文件）；实战带 310/101,334/88,841 三重对账。**六个字节的语义一律未取证**（P5b38 实体身份取证
  仍未做）⇒ 这块永远是「机器怎么筛」，不是「游戏是什么」
- ✅ 第四条机器级网格通道 **dd2-gate-grid/v1**（P5c4）：`workshop/tools/gate_grid.js`
  → `tapes/dd2_gate_grid_v1.jsonl` ＋ `tapes/dd2_gate_live_v1.jsonl`。参照机执行距离闸门 `$B210`
  （三段两路带符号比较，P5b34 静态读出）。单路定义域 `(A16,B16,阈值⁺,阈值⁻)=2^32` ⇒ **分层证法**：
  δ 全量（65,536 @阈值 255）＋ 8 组基底塌缩重跑 ＋ 近带 511×256 **全交叉**（唯一可能命中的带）＋
  远带阈值无关性由「落网站点不读阈值」这一机器观测给出 ＋ 合成层 1,024 形态与写回 192 例穷举 ⇒
  15/15 闸门，4,890,208 点；重跑逐字节一致。★ 段0 第一路**正负两侧阈值同为 `$1C`**（`$0A`/`$10`
  两条 `sta $1B` 是该路内死写）由 G4 改扫两个死写源各 130,816 点直接证
- ✅ **机器级距离闸门（非领域规则，不命名 `R-*`）**：`gate::{Code, Leg, LEGS, magnitude, verdict,
  evaluate}` ＝ `$B210` 的短路判定式（`mag(δ) 高字节==0 且低字节 < 符号选出的阈值`）；
  `tests/gate_grid.rs` 8 测——6×65,536 全 δ 域复算＋码数普查（命中 6×509／高位 6×65,025／阈值带 6×2）、
  6×511×256 近带全交叉复算＋边界与两表互校、六路表（A/B/阈值单元/五个站点）**与 golden head 双向对拍**、
  1,024 形态用记录自带的注入后零页现场复算 `$05` 与进位（三方一致：模型／机器／合成预测）、
  192 例写回方向（段0/1 写 `[$19]←$1A`，段2 反向）、实战带 1,265 次真调用（去重 1,071 输入）复算
  ⟺ 调用方读到的进位，且取补支路条数＝`[AB]` 事件数。**不答何时调用**；操作数归属**不在本通道视野**，
  但已由 **P5b36** 闭合（比较时刻 24 格最后写者全是 `record8`：A 侧＝本内环迭代刚装载的行 `[$1B]==$1A`、
  B 侧＝1–5 迭代前的缓存行 `[$1B]==$19`），且与本通道逐格互校一致（A 侧单元全在 X=6 侧、B 侧全在 X=0 侧；
  九个阈值单元 8 格落在 record8 装载面、第 9 格 `$1C` 是扫描环常数）；**仍未证的是这两行记录各是什么实体**
  （P5b38）⇒ 三段不能命名「玩家 vs 某敌」，`Game::tick()` 不接线；见 `workshop/evidence/p5c4_gate_grid.md`
  §8.1（本批跨批勘误）
- ⬜ R-MOVE-2 参数生命周期与派发：参数**来源**已闭合（P5b8：19 站写入全部落已证 handler，UNPROVEN=0；
  P5b9：d **既不是路由条件也不是调用条件**——1620 次内核调用里 709 次入口 d 本身就是 0；另有 735 次
  路由时刻 d=0，其中仅 54 次在 handler 尾部被装载成 d>0，其余 681 次带 0 进内核空跑）；派发侧有**候选模型**
  「内核调用 ⟺ 该帧该槽被路由到 M=[0,1,2,8,26,27,56] 号 handler」（P5b9 执行流配对 1620=1620、
  误报/漏报 0，741 次 M 外路由零调用），但帧级放行条件未取证 ⇒ **不命名、不落地**，见
  `workshop/evidence/p5b9_motion_dispatch_routing.md` → R-MOVE-3 状态转换
- ⬜ player/entities/scripts/collision/camera 各相位规则：逐批落地，`model_vs_trace.rs` 每批变绿一项
