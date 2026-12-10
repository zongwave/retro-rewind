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

## 现状（2026-12-09，P5b2/P5b7 后）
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
- ⬜ R-MOVE-2 参数生命周期与派发：参数**来源**已闭合（P5b8：19 站写入全部落已证 handler，UNPROVEN=0；
  P5b9：d **既不是路由条件也不是调用条件**——1620 次内核调用里 709 次入口 d 本身就是 0；另有 735 次
  路由时刻 d=0，其中仅 54 次在 handler 尾部被装载成 d>0，其余 681 次带 0 进内核空跑）；派发侧有**候选模型**
  「内核调用 ⟺ 该帧该槽被路由到 M=[0,1,2,8,26,27,56] 号 handler」（P5b9 执行流配对 1620=1620、
  误报/漏报 0，741 次 M 外路由零调用），但帧级放行条件未取证 ⇒ **不命名、不落地**，见
  `workshop/evidence/p5b9_motion_dispatch_routing.md` → R-MOVE-3 状态转换
- ⬜ player/entities/scripts/collision/camera 各相位规则：逐批落地，`model_vs_trace.rs` 每批变绿一项
