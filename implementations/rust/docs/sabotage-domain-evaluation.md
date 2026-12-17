# Sabotage 独立领域模型（`sabotage-domain`）评估

状态：D1/D2/D3 已实施；D4 进行中——首片（flier 更新 `$628A`）与第二片（炸弹运动 `$69D6`，起爆尾挂起）已落地并对拍通过。日期：2026-12-11。

## 0. 术语口径（P77n-b 收口：回答"为什么叫腿，不叫迹"）

本文和 `sabotage-domain` 的注释里，下面五个词是**受控术语**，不是修辞。收词只有一条判据：
**名字必须能在某个地址上被机器判定真假。**

| 术语 | 指什么 | 怎么判 | 明确不是什么 |
|---|---|---|---|
| 腿 (leg) | 一条**具名条件分支**的一侧 | 分支地址＋它测的字节/标志 | 不是"一段代码"的通称 |
| 段 (segment) | 帧体内按机器次序排的一个实体子步（弹壳段／伞兵段／flier 段／破片段／枪座段） | 帧体里的那个 JSR 站点 | 不是某条分支的一侧 |
| 遍 (pass) | 对整个槽位池的一次完整扫描（擦遍 `$4B7A`／画遍 `$4B97`） | 一次入口到一次返回 | 不是单槽内的一笔 |
| 笔 (stroke) | 页面上一次字节级读-改-写（`LDA (ptr),Y` → EOR/OR → `STA`） | 那一笔回到页面的 `STA` | 不是一遍，也不是一个精灵 |
| 轨迹 (trace) | 某个读数的**时间序列**（残差格轨迹 `1C→0E→07→03→01→00`） | 逐帧采样 | 不是代码结构 |

**腿的语源是控制流。** 6502 的一条条件跳转（例如 `$4C48 BEQ $4C8E`）把伞兵画手劈成
带 `check_fall_hit` 的一侧和不带的一侧，"这一帧走的是哪条腿"是机器能回答、取证要钉的事实，
所以借"分支的腿"这个词。**规矩：写"腿"必须给地址。** 给不出地址的用法（P77b 标题里的
"弹壳腿"其实指帧体内那条更新+绘制子步）属比喻外溢，本批起称**弹壳段**；历史条目按
append-only 保留原词，只在原处加【P77n 术语】标注，不回改正文。

**"leg" 是本项目自定的受控词，不是行业术语。** 英文文献里条件分支的一侧一般叫 branch / arm / prong / path，"leg" 并不标准；这里选它，取的是"承重"与"两条交替落地"这两层意象，代价是读者不能靠常识望文生义，只能按上表用。真要换名，候选是**臂**（对应 arm）或**径**（对应 path），两者同样满足"名字必须落在某个地址上"这条判据；换名的成本是 598 处 `*_leg` 标识符加既有证据文的交叉引用，收益只有称呼，所以仍不改——但接手者不必以为这是外部约定，术语的权威只有上面那张表。

**"迹/轨迹"不能替代"腿"。** 轨迹是**跑出来的读数**（每次 run 不同，可长可短），
腿是 **ROM 里的结构**（每次 build 固定，且只有两侧）——本项目的头号残差恰恰是
"运动轨迹对上了、画腿却没跑"（位置积分正确、页面副作用缺失），是两个必须能分开命名的对象；
一旦都用"迹"，这条分歧就没法陈述。单字"迹"更不可用：它在本文已有两个主人，
"笔迹"指页面上的字节痕迹，"轨迹"指逐帧读数序列。

**【P85a 用词自查】"腿"又被外溢过一次**：会话答复把 `$4B7A`／`$4B97` 这对成对 callable 称作"擦腿/画腿"。
按上表它们是**擦遍/画遍**（判据＝一次入口到一次返回），不是任何分支的一侧；它们**内部**真正的腿是
诸如 `$4C48 BEQ $4C8E` 劈出的带 `check_fall_hit` 一侧与不带的一侧。差别不是文风：
"$4B97 这一**遍**跑没跑"和"跑这一遍时走了**哪条腿**"是两个不同的取证问题，糊成一个就说不清缺的是哪一层
（本项目的头号残差——运动轨迹对上、页面副作用缺失——正是这两问答案不同的形状）。规矩仍是那条：**写"腿"必须给地址**，
而给出来的地址必须是条件跳转，不是 JSR 站点。答复与文档同罪，此后按表用词。

**【P87b 用户追问："腿"凭什么这么叫，"迹/轨迹"不是更合适？】**答复就是上面那两条判据，落到纸面是三条：
① **能不能在地址上判真假**——"这一帧走的是哪条腿"要在某个条件跳转地址上判（如 `$4C48 BEQ $4C8E` 劈出带 `check_fall_hit` 的一侧），"这条轨迹是什么"要在逐帧采样的读数上判；两者都合法，但是**两种问句**。
② **必须分得开**——本项目的头号残差是"位置积分（运动轨迹）逐帧对上，页面副作用却没跑"。若两边都叫"迹"，这条残差就没法陈述，而它恰恰是本项目被卡最久的那件事。所以不是"迹"不精确，是"迹"已经有主人（轨迹＝读数序列；笔迹＝页面上的字节痕迹），不能让它再兼一个 ROM 结构义。
③ **英文 side 同样不自创标准**：`leg` 不是行业词（文献一般 branch / arm / prong / path），它是本项目自定的受控词；真要换，候选是**臂**（arm）或**径**（path），同样满足判据①，成本见下面 P78b 三条计数。
**顺手勘正本表自己那句话**：上文论证"迹不能替代腿"时写作"运动轨迹对上了、**画腿**却没跑"——按本表那是 `$4B97` 的**画遍**（判据＝一次入口到一次返回），它**内部**的腿才是 `$4C48` 劈出的两侧。论证这个词的句子里自己滑了一次，恰好说明这条规矩不是文风问题：**写"腿"必须给一个条件跳转地址；给不出地址的，就不是腿。**

**【P92c 会话答复又滑一次，落笔勘正】**2026-12-14 答"腿的命名依据"时又犯了本表禁的两种用法：
把 `$4B7A`／`$4B97` 这对 callable 叫"擦腿/画腿"，把帧体内的弹壳子步叫"弹壳腿"。按本表它们分别是
**擦遍/画遍**（判据＝一次入口到一次返回）与**弹壳段**（判据＝帧体里那个 JSR 站点），都不是一条条件分支的一侧。
混叠的代价不是文风，而是把两个取证问题压成一个："这一遍跑没跑" ≠ "跑这一遍时走了哪条腿"
（后者才落在 `$4C48 BEQ $4C8E` 带不带 `check_fall_hit` 上）。口径重贴一遍，五层各归各位：
一帧的帧体按机器次序排若干**段**（弹壳段 `$5EE4`／伞兵段／flier 段／破片段／枪座段）→
每段对槽位池跑**遍**（擦遍 `$4B7A`／画遍 `$4B97`）→ 每遍内部才有**腿**（必须是条件跳转地址）→
遍里每次读-改-写页面是一**笔** → 某个读数逐帧采样排成的时间序列才是**轨迹**。
"腿"的命名依据只有一条：**它必须能在一个条件跳转地址上被判定真假**；"轨迹"回答的是另一种问句，
且它在本表已有主人（轨迹＝读数序列，笔迹＝页面字节痕迹），所以不能兼指 ROM 结构。答复与文档同罪。

**【P105a 会话答复第三次外溢，落笔勘正】**2026-12-15 答用户"弹壳腿是什么意思"时，本表禁的两种用法
又被同时用了一遍：把帧体内的弹壳子步叫"弹壳腿"、把 `$4B7A`／`$4B97` 这对 callable 叫"擦腿/画腿"。
按本表应分别写作**弹壳段**（判据＝帧体里那个 JSR 站点）与**擦遍/画遍**（判据＝一次入口到一次返回）；
同一答复里"两者共用同一张 mask，但画腿才跑 `check_fall_hit`"也不合口径——那句话里真正的一条**腿**
是 `$4C48 BEQ $4C8E` 劈出的带 `check_fall_hit` 一侧（这才是条件跳转地址）。
用户建议改叫"轨迹／迹"：按判据①（名字必须能在地址上判真假）两者都不合格——轨迹是逐帧采样的读数
序列（每次 run 不同），单字"迹"在本表更已有两个主人（笔迹＝页面字节痕迹、轨迹＝读数序列）；
本项目的头号残差"位置积分对上而画遍没跑页面副作用"必须靠**段/遍/腿**与**轨迹**分家才陈述得出来。
真要改名，候选仍是**臂**（arm）或**径**（path），成本＝P78b 三条计数之和，与本轮结论一样：不改词，
只把用词钉回本表。

**【P108a 会话答复第四次外溢；并把"凭什么叫腿、轨迹/迹 不是更合适"答成三条判据】**上一条会话答复（给用户解释"弹壳腿"那段）又把本表禁的两种用法同时用了一遍：把帧体内的实体子步叫"腿"（应为**弹壳段**，判据＝帧体里那个 JSR 站点 `$5EE4`），把 `$4B7A`／`$4B97` 这对 callable 叫"擦腿/画腿"（应为**擦遍/画遍**，判据＝一次入口到一次返回）；那段话里唯一够格叫**腿**的，是 `$4C48 BEQ $4C8E` 劈出的带 `check_fall_hit` 一侧与不带的一侧。用户就同一个问题追问到第四次，最可能的解释是我一边立表一嘴边违反——**问题在答复，不在词**。正面答复收敛成三条：
① **判据只有一条：名字必须能在某个地址上被机器判定真假。** 腿的真假落在一个条件跳转地址上（`$4C48` 那一条 BEQ 这一帧到底跳没跳），且它**只有两侧**、**每次 build 完全固定**；轨迹的真假没有地址主人——地址只是采样点，读数序列**可长可短、每次 run 不同**。所以两者不是粗细不同的同一个词，是**两种问句**：前者的答案只有两个，后者的答案是一串数。
② **必须分得开，否则本项目头号残差没法陈述。** 本项目被卡最久的那件事是"位置积分逐帧对上，页面副作用却没跑"——说这句话要用两套不同层的词：跑的是**弹壳段**、扫描的是**画遍**、分支落在**腿**上、落到页面是一**笔**，而逐帧采样排出来的才是**轨迹**。若运动和页面都叫"迹"，这条残差就退化不成句子，也就没法指出缺的是哪一层。
③ **替代词按判据①同样不合格。** 轨迹在本表已有主人（逐帧采样的读数序列）；单字"迹"更兼了两个主人（**笔迹**＝页面上的字节痕迹、**轨迹**＝读数序列），再兼第三个意思（ROM 结构）就三个都不可靠了。另外要说清楚：**`leg` 不是行业术语**，英文文献里条件分支的一侧一般叫 branch / arm / prong / path，"腿"是本项目自定的受控词（取"承重"与"擦旧坐标→画新坐标两步交替落地"两层意象），它的权威只有本表，不是外部约定。真要改名，候选是**臂**（arm）或**径**（path），同样满足判据①，成本＝下面 P78b 三条计数之和（声明 27／词形 633／汉字 336），收益只有称呼 ⇒ 本批仍不改词，只把用词钉回本表。

**代码标识符本批不改名**：机械改名只会淹没真实改动的 diff，且不新增任何机器事实；口径以上表为准。
【P78b 勘正计数】原句写"等 598 处 `*_leg`"，那没有留下测量口径；同一说法后来被我在会话里改口成
"只有 4 个标识符"，那个更错。可复现的口径是这三条（P78b 在两个 crate 上实测）：
含 `leg` 的**声明** 27 处（`grep -rn -E "^\s*(pub )?(fn|struct|enum|const|static|mod|trait|type)\s+[A-Za-z0-9_]*leg" -i` 在
`sabotage-domain/src` 与 `sabotage-semantic/src` 上，多数是证人名，如 `run_merge_leg`／`shrapnel_draw_leg`／`flier_leg_art`）；
`leg`/`legs` 词形在这两个 crate 的源码（含文档注释）里 **633** 次，散布 46 个文件；
文档里汉字"腿" **336** 处（本文 122／`sabotage_js/HANDOFF.md` 214）。
换名的成本仍然是这三条的和，收益仍然只有称呼，所以结论不变——但**计数以这三条为准，598 作废**。

## 1. 问题

当前 Rust 侧有两条执行路径：

| crate | 路径 | 依赖 | 目标 |
|---|---|---|---|
| `sabotage` | ROM 兼容执行 | 原始镜像 + `apple2-machine` | 逐周期复现原程序 |
| `sabotage-semantic` | 零 ROM 兼容执行 | `apple2-machine`（CPU/Bus/HGR/软开关） | 无 ROM 时仍复现机器行为 |

两条路径都保留 Apple II 机器语义：6502 寄存器、总线访问、周期、HIRES 地址、
软开关。`sabotage-semantic` 的 50 个手写例程已经用总线级差分证明与原指令流等价，
但它**不是**独立游戏模型：它仍然按 6502 例程和内存布局组织。

问题：是否值得再建一个不依赖 Apple II / 6502 的 `sabotage-domain`？

## 2. 结论

**值得做；D1/D2/D3 已立项并落地。** `sabotage-semantic` 继续作为兼容基线，
`sabotage-domain` 先提供快照协议与只读镜像，再逐步迁移纯规则与固定步长 tick。
下列触发条件用于判断后续阶段是否继续推进：

1. 需要非 Apple II 前端（原生窗口、Web/WASM 之外的平台）且不愿携带机器模拟；
2. 需要修改游戏规则/平衡性，而兼容路径必须保持原样；
3. 需要可读的实体/状态 API 供测试、回放或工具使用；
4. `sabotage-semantic` 的机器耦合开始阻碍新功能，而不是仅仅“看起来不够现代”。

在此之前，领域知识的真源仍是 JS 语义层 + Rust 语义例程 + 证据文档，三者互相校验。

## 3. 已有可复用资产

- **实体与状态清单**：`update_paras`、`update_fliers`、`update_bombs`、`update_shells`、
  `update_shrapnel`、`check_sabotage` 等例程已经把槽位布局、状态字节、计时器、
  速度/位置积分和碰撞窗口写成 Rust 函数。
- **数值规则**：得分/最高分、波次与难度、投放闸门、地面高度表、HGR 位图掩码。
- **验证夹具**：`routine_equiv_tests.rs`（311 case）、`three_way.sh`（Original↔JS↔Rust）、
  20,000 帧 fuzz 带、九条 evidence 定向带。
- **数据表**：`data.rs` 的稀疏 RAM、`generated.rs` 的指令流可作为行为 oracle。

这些资产使领域模型不必从反汇编重新推导，而可以从“已证明等价的例程”提炼。

## 4. crate 形状（D1/D2 已落地）

```text
crates/games/sabotage-domain/
    src/
        lib.rs
        state.rs        # GameState: score/high_score/wave/ground/gun/entities
        entities.rs     # Para/Flier/Bomb/Shell/Shrapnel 槽位与生命周期
        rules.rs        # 投放、命中、得分、地面破坏、波次推进（D3）
        updates.rs      # 固定步长实体更新纯函数（D4，首片：flier `$628A`）
        spawn.rs        # add_shrapnel（`$510E`）弹片生成分配器：RNG LCG + carry chain + 14 槽扫描（D4）
        clock.rs        # 固定步长 tick，不依赖 CPU 周期（D4，逐片接入 updates）
        input.rs        # 抽象输入（角度/开火/开始）——待首个消费输入的切片
        render.rs       # 可选：抽象绘制指令，不直接写 HGR
    tests/
        golden_vs_semantic.rs  # 同一输入带下与 sabotage-semantic 的状态对齐（D2 起）
```

D4 的对拍夹具在 `sabotage-semantic/src/domain_flier_tests.rs`、
`sabotage-semantic/src/domain_bomb_tests.rs` 与
`sabotage-semantic/src/domain_para_tests.rs`、
`sabotage-semantic/src/domain_shrapnel_tests.rs`（入口级差分，模式同 D3 的
`domain_rules_tests.rs`）；后续每迁移一个子系统，同址新增一个差分夹具文件。

原则：

- **不引入 `apple2-machine` 依赖**；坐标、速度、计时器用显式整数/定点类型。
- **不复制 6502 例程结构**；按游戏概念组织（实体、规则、时钟）。
- **以 `sabotage-semantic` 为 oracle**：每个 tick 抽取规范化状态（分数、槽位、
  位置、状态、计时器、地面高度），与语义后端对拍；差异必须可解释。
- **渲染与音频是端口**，不是领域模型的一部分；HGR 位图只作为兼容后端的输出。

## 5. 分阶段路线

1. **状态快照协议（完成）**：`DomainSnapshot` 覆盖分数、模式、炮塔、地面与
   五类实体槽；`sabotage-semantic` 提供只读导出。
2. **只读镜像模型（完成）**：`GameState::from_snapshot` 提供查询/断言；
   1200 帧逐帧验证字段映射与实体生命周期。
3. **纯函数规则（完成）**：`rules.rs` 迁移无副作用规则（BCD 得分、投放/生成
   闸门、炮塔转动、伞兵/炮弹命中窗口），`domain_rules_tests.rs` 用语义例程
   入口级差分对齐。
4. **固定步长 tick（进行中）**：迁移实体更新与碰撞，逐步替换导入；每个子系统
   单独对拍。已落地：`updates.rs::update_fliers`（`$628A` 运动/退役/计数）、
   `updates.rs::update_bombs`（`$69D6` 运动片：单 tile 7-pixel wrap、vel_idx
   步进、dy 用步进前索引的 Y 锁存事实、`$6CD7` 重计数）、
   `updates.rs::update_paras`（`$4ABE` 运动＋landing 片：old 字段无条件镜像、
   伞兵 +1 / 自由落体与倒计时 +3、`$80`→`$7F` 的 u8 翻转读作开伞；landing
   裁决 `stop_row[ground]` 严格低于运动后 y 才触发，`$4B12` 只清
   status/old_status 不钳 y（stop row 只进 `$7D` 绘制锁存），SafeLanding 抬
   ground、collateral（列 16/21 豁免）fall-through 到 NoCollateral 成双爆＋
   4 分、`increase_score` 先把 delta lo 异步入 RNG lo 再 BCD 加）、
   `spawn.rs::add_shrapnel`（`$510E` 弹片生成：RNG LCG + 活 carry chain、14 槽
   扫描 wrap/预算、`$520D` CPY 进位使 type-4 y 速度取反 +2 的 quirk、old 镜像
   不碰）、`updates.rs::update_shells`（`$5EAC` 运动片：`$60AD` steerable 选
   存储速度或 `$60B8` 炮角表速度（53 项 × 4 字节交错 dy_lo/dy_hi/dx_lo/dx_hi，
   单位圆扇形）、12/8 步预算、x/y 16-bit 回绕积分、x_hi==0 / y_hi>=$BE
   双边界退役、退役保留运动前位置；每步屏幕探测属碰撞片不接 tick）、
   `updates.rs::check_sabotage`（`$58F8` 破坏者片：守卫 `$42E8`、单列检查
   （列 16/21 ≥4、列 15/22 ≥3）+ 两条 15 字节求和（列 22..=36 / 1..=15，各
   跳过边界列 21/0）、占用扫描（伞兵 status|old_status | `$42D5` | `$6429`）
   推迟、arming 帧整周期、扫描停在边界列 → ExplodeGun（`$42E8 ← $FF`）、
   NeedMove 抬邻列 / PrepAnim 挖列 + 四档 y-move 模式（DEC 标志 BEQ 使模式 1
   可达——挖到 0 高列时模式取差值原样）、行走步（倒计时旧值−1 索引 y-move
   表、side1 x_lo 逢 7 进位 / side2 逢 0 借位、MoveDown 每帧两行）；扫描
   wrap 出表外 RAM 属契约外 panic 金丝雀）、
   `updates.rs::update_shrapnel`（`$52EE` 弹片更新运动片：每槽 RNG 步进
   `$39CB`（slot 0 入场 carry=1 → `$39CC`，回环 CPX 使其余槽 carry=0）、
   old 镜像无条件同步、`$38` 回绕 x 积分（负和 +$38 借列 / ≥$38 −$38 进列）、
   列退役（0 / ≥$26，先于重力）、随机熄灭（更新后 RNG lo & $1F == 0）、
   +2 重力与符号保留 `>>3` 行步进（PHP/PLP carry 复原 = floor 除）、
   y ≥ $BE 与「status ≥3 且 y ≥ $96 且 `$42E8`==0」双退役；屏幕探针与
   伞兵/机命中测试（`$5460`/`$5491`/`$5552`）只读精灵缓冲/HIRES/精灵掩码、
   不写记录，属碰撞片不接 tick）、
   `updates.rs::update_para_drop`（`$441C`+`$454D` 伞兵投放闸门片：守卫
   `$5B28|$42D9|$42DA`、车道普查（活伞兵 status|old_status 标记 `$45A1[col]`）、
   逐机投放计划（old_status bit1 方向位、零钳位且 `$27` 封顶的 span、
   `flier_rows[wave] − old_y` 减 `$0E` 行走的行号——14 像素格保证差为偶，
   奇差属契约外 panic 金丝雀、col = old_x 右向 +1 / 左向 +2）、RNG 选槽
   （`rng_lo & $1F` mod 4 起点、4 轮；`$44D1` = LDA/PHA/ROL/PLA/ROL/STA——
   PLA 恢复原 hi，rotate 对退化为单 rotate，carry-in 恒为 hi 自身 bit7，
   选择 carry 不进入）、窗口检查（`$4614`/`$461C` 闭区间）与阻塞扫描（他机
   行差 ≠0 且无借位 → span 平移 2×行差：右向加 / 左向减，覆盖 col → 阻塞；
   同行互不阻塞）、分配尾（`drop_para`：rng_lo += `$57` + 扫描终态 carry、
   XOR ≥ `$42ED` 否决、空槽扫描、ground[col] + 普查 ≥4 否决、伞兵挂机下
   10 像素）；`$42EF` 改名 wave_counter（早期片命名错误修正））
   `updates.rs::update_bomb_drop`（`$6928` 炸弹投放闸门片：守卫 `$42DA`≠0 且
   `$42D9`=0 且 `$42DB`≠0（`$42DB` 由主循环按 (difficulty+1)*4 重载，本闸只
   消费并 DEC）、弹槽扫描（先槽 1 后槽 0，status|old_status==0 为空槽，满表
   即止）、逐机扫描（old_status==0 跳过；x_vel bit7 左向要求 old_x ∈
   [$1C,$20) 且投放点 = old_x−1，右向要求 old_x ∈ [4,8) 且投放点 = old_x+3
   ——`ADC #$03` 入场 carry 为 `CMP #$08` 所置 0，范围内恒不进位；窗口外拒绝
   该机票）、投放点先写 bomb x_hi 再入冲突检查（被拒候选留下残留字节）、
   冲突检查仅当候选 old_y == `$6277`（flier_rows[0]）才运行：同行他机被 BEQ
   跳过永不阻挡，其余他机 old_x ∈ [点−5, 点+8) 半开区间即阻挡，且不查他机
   old_status（退役机 stale 镜像仍阻挡）、阻挡或拒绝即扫下一票；首票通过即
   提交（status ← x_vel、x_lo ← old_x_pixel、y ← old_y + `$0B`、
   velocity_index ← 0、DEC `$42DB`、RTS——每闸至多一弹））
   `updates.rs::update_flier_create`（`$619A` 造机闸门片：守卫
   `$5B28|$42D9` 非零即返（RNG 不动）、RNG lo += `$43`（本闸自有 LCG
   常数，异于其它 LCG）且 carry 进 hi +1、新 lo ≥ `$42EE` 回退（RNG 已
   耗）、空机槽正序槽 0..3 扫描（old_status|status==0，`$78`=槽偏移——
   与炸弹闸先槽 1 不同）、车道哈希（`$75`=wave+1、`$74`=0、入场 carry=0
   由 `CMP $42EE` 落空所置；8 轮 ROR `$75`/ROR `$74` + SEC/SBC 贪心减——
   无借位保留差值且该 carry 旋入下轮，有借位 TYA 还原 A；经验值域
   = `0..=wave`，行表金丝雀对契约输入永不触发）、方向位 = 新 rng_lo & 1
   （0→FlyRight：x_hi←`$FE`、x_vel←`$03`、status 基 2；1→FlyLeft：
   x_hi←`$26`、x_vel←`$FD`、基 4），`$79`=wave 装重试预算一次；车道扫描
   （status==0 死机永不阻挡；活机 d = flier_rows[`$77`] − y 回绕入
   `[0,$0B)`∪[`$F5,$100)` 为同行：TYPE_TABLE[status]（`$6281`+status，
   9 项 `01 01 00 01 01 01 00 01 01`，heli 2/6→0、plane 4/8→1）== 方向位
   → 放行，≠ → NextLane（`$77`+1、> wave → 0、DEC `$79`、=0 GiveUp——
   wave=0 预算回绕 255 次重试，输出不可见、仅周期数可见的 quirk）；全过
   即生成：y ← flier_rows[lane]、status = 基 +（`$42DA`≠0 ? 4 : 0）、
   y_vel/x_pixel←0——old_* 镜像不写、保持 stale 残值）
   + `clock.rs::tick`（P26 重构为机器新序：check_sabotage → update_paras →
   update_shells → update_bombs → 投放闸门（DEC `$42D6`；=0 重载 `$15` +
   update_para_drop + update_bomb_drop，即 `$414B`/`$414E` JSR 对）→
   update_fliers → update_shrapnel → 造机闸门（DEC `$42D7`；=0 重载 `$0A` +
   update_flier_create，位于 `$4263` 组外、每帧执行）；
   闸门在 paras 后（当帧 landing 释放槽可见）、fliers 前（机在 do_updates
   才动）；破坏者仍在最前（`$412F` 先于 `do_updates`），看到的是上一帧的
   ground/伞兵/机计数；`$6429` 直升机计数随破坏者片进快照（占用扫描要读），
   tick 与 `$42D5` 一并从 FlierFrame 回写；`$6CD7` 仍属内部计数不在快照；
   landing 共享状态 `ParaWorld` 取 ground/弹片池/分数/RNG/`$52E5` 游标，快照
   相应新增 `shrapnel_cursor`、`is_steerable`（`$60AD`）、`saboteur`
   （`$5B26-$5B2D` 行走块）、`helicopter_count`（`$6429`）字段；弹片按主循环
   序放在帧末（`do_updates` 内 `$52EE` 最迟），当帧 `update_paras` 经
   `add_shrapnel` 生成的碎片当帧即获首次运动，破坏者 ExplodeGun 当帧写入的
   `$42E8` 当帧门控落地线退役）。炸弹起爆尾 P37/P38 已落地：纯位置腿
   `y >= $AC` 起爆（status 清 + type-3 弹片尾挂 + `$42E8` 炮 timer 武装），
   `$81` 以 per-slot `video_contact` 输入标志进入领域契约（检测留渲染层），
   tick 供 `false` 登记分歧。炮塔转动与输入端口、炮 timer 尾、帧头、重启/
   late-entry 均已落地（`frame_head_step`/`turret_input_step`/`check_button_step`/
   `fire_shell_step`/`gun_turn_step`/`gun_timer_step`/`restart_step`/`late_entry_step`
   全在 tick）；分数路径无需新片（P38：BCD 算术由 `rules::add_score`/
   `subtract_score_clamped` 覆盖，调用者要么已接线要么出域）。
   **整帧集成差分 P40 落地**：`domain_tick_frame_tests.rs` 以受控场景（无开火、
   bomber_mode 不开→三处登记分歧源全暗）做 tick vs run_frame 同 seed 逐帧
   全字段严格对拍（600 帧），并在此过程中修复 `$6429` 转子字 ×4 回写
   （`$628A` 尾 `ASL; ASL` 缩放，flier 夹具早已钉住、tick 回写曾写原始计数）。
   **事件ful 分歧对拍 P41 落地**：`domain_tick_frame_tests.rs` 正式分类测试
   `tick_matches_the_machine_under_aimed_fire_with_registered_divergences`——
   键盘瞄准开火场景（seed 2：aim 步进 desired `$1C` 正上、fire 键按周期）
   900 帧，分歧即 resync 隔离级联；`classify_frame` 按登记族校验同帧因果证人
   （target 退役⇒同帧 shell 退役、burst⇒退役、score⇒退役、heli 降⇒flier 退役、
   rng/cursor 动⇒burst；族外字段或证人缺失即 panic 带明细），seed 2 帧 197/539
   双 flier 命中（para +2 / flier +5 击杀分数 + heli 计数降 + 弹片 burst 级联）
   全部登记族闭合。过程中修 `$42E9` 老角度锁存（`$4157` 门控 `redraw_gun` 尾
   `LDA $42EA; STA $42E9` 每帧回写、turret 旋转步进在 redraw 之后 ⇒ 帧边界
   old=步进前 current 落后一步；tick 在 update_shrapnel 与 check_button#3 之间
   补 `$4157` 锁存点、`GunTimerWorld` 加 `old_gun_angle` 字段、爆炸边锁存落 0）
   与爆炸后零角窗契约（`update_shells` 断言 4..=52 → 0..=52：explode_gun 清零
   后至 warm init 重写前角度 0 且 `is_steerable=1`，机器读 `SHELL_DELTA_TABLE`
   索引 0 全零项 ⇒ steered shell 冻结飞行中；`fire_shell_step` 4..=52 不变——
   入口门 `$42E8==0` 与零角窗互斥）。
   **炸弹族触发对拍 P42 落地**：`domain_tick_frame_tests.rs` 新增
   `tick_matches_the_machine_under_a_bomb_contact_with_registered_divergences`——
   自然波次翻转（`$4113`，~4608 帧）超出游戏寿命（~934 帧），场景以 seed
   poke 打开 bomber_mode（`$42DA`=`$64` + 投放预算）并把左向 flier 停在
   `$694E` 投放窗；炸弹落到行 157-165/列 17-20 的地形点亮块，机器 `$81`
   接触标志在 [$9B,$AC) 带内提前起爆（域侧 video_contact=false 保持下落），
   唯一分歧帧（帧 38）携带炸弹退役 + 炮侧级联（`$FF` 边当帧 explode_gun：
   角度锁存 0、`$64` 重载倒数、type-3/4 弹片尾 + RNG/游标痕迹，机器帧 137
   timer 归零离开 MAIN）。分类框架点亮 bomb_retired 族：`ProbeEvidence` 加
   `gun_timer_armed`/`gun_exploded` 同帧证人，因果闭包扩为
   `gun_exploded ⇒ gun_timer_armed ⇒ bomb_retired`（位置腿与破坏者 breach
   两侧对称，接触族是唯一单边武装路径）。
   **重启边界对拍 P43 落地**：`domain_tick_frame_tests.rs` 新增
   `the_frame_diff_runs_across_the_restart_boundary`——P42 炸弹场景帧 137
   timer 归零，机器离帧入 warm_init 停 keyloop（run_frame 返回 KEYLOOP），
   边界帧唯一 diff = 域独占 `restart_pending`（tick 镜像 prologue 高分拷贝
   + sticky 标志）；无键等待腿（keyloop 自旋不写 vs StillWaiting）与重启腿
   （机器按键 → init_game → reload tail → late-entry 头 → 帧体（无帧头）→
   MAIN）域侧重放为 `restart_step` + `late_entry_step` + `update_game`，
   恢复后 40 帧全字段零 diff 锁步。机器轨迹实测钉住头/体分割：重启帧跳过
   帧头 `$40B4-$40DC`，heli_mode 只由 late-entry 的 INC 加 1（完整 tick 会
   多加 1），clock.rs 据此把帧体提取为 `update_game`（tick = 帧头 + 帧体，
   行为不变），late_entry_step 的机器差分帧级闭合。
   **帧头 bomber 重置/难度推进对拍 P44 落地**：`domain_tick_frame_tests.rs`
   新增 `the_frame_diff_rides_the_bomber_reset_and_the_difficulty_progression`
   与 `the_frame_diff_holds_at_the_bomber_reset_with_difficulty_at_the_limit`
   ——seed poke `$42DB`=0 模拟波次预算耗尽（免 4608 帧自然等待），帧 0 帧头
   跑 `$40C9` 重置（delay←`$64`/wave←0/bomber←0、A=`$00` 留存）+ `$40D6 ldx
   difficulty`/`$40D9 cpx #5` 检查 + `$40DD` fall-through（difficulty←1、
   bomb_drop←A=`$00`、阈值←tables[1]=0x78/0x64）+ `$40F0` 模式计数器
   （heli 1→2），重置帧零分歧；随后 100 帧停顿内 delay 门冻结模式计数器、
   双投放闸全闭（para 闸读 delay≠0、bomb 闸读 bomber=0），frames 1..23 锁步
   （`$42D6` 事件闸帧 0/21 两开皆阻断、帧 21 重载 `$15` 证人；种子 flier
   status=8 计入 `$42D5` 破坏者计数而非直升机字）。上限腿 poke difficulty=5，
   `cpx #5` 跳过 late-entry/阈值/模式计数器（heli 保持 1、阈值保持 table[0]），
   与主腿 heli 1→2 形成跳过证人。帧头四路径至此帧级闭合（delay 门 P40、
   budget-hold P42、reset+fall-through P44、上限跳过 P44）；波次翻转留
   routine 级覆盖 + P45 帧级候选。
   **波次翻转对拍 P45 落地**：`domain_tick_frame_tests.rs` 新增
   `the_frame_diff_catches_the_wave_flip_and_rearms_the_bomber_wave`——seed
   poke `$42E2/E3`=0x02FF（块边界）+ `$42EF`=5（flip 差一步），帧 0 帧头模式
   计数器 wrap 进第三子计（`$40FF` delay←6 + wave←6）→ `$4113` flip 重装：
   wave←1 / delay←`$64` / bomber←`$64` / bomb_drop←(difficulty+1)*4=4
   （difficulty 只读不写，`ldx/inx/txa/asl/asl`），flip 帧零分歧；frames
   1..23 停顿锁步武装波冻结（para/bomb/flier-create 三闸全读停顿≠0，flier/
   bomb 槽全零、预算未花）。场景入场须 bomber=0（seed_bomber_wave 会开
   bomber=0x64，帧头 bomber 门挡住模式计数器/flip）。帧头五路径全数帧级
   闭合（delay 门 P40、budget-hold P42、reset+fall-through P44、上限跳过
   P44、波次翻转 P45）。
   **P46 取证与契约处置落地**：① warm init `$6429` 代码级取证——转子字
   （`$6429` active_heli_count / `$42D5` active_bomber_count）唯一写者 =
   `UpdateFliers`（入口清零 `$628c/$628f` + 扫描 INC `$62b2/$62b7` +
   @HeliSound ×4 回写 `$634f-$6354`；其余仅占用 ORA `$5954/$5957` 与声音
   SBC `$635c` 只读），WarmInit/ColdInit/InitGame 全不碰——stale-word
   穿越 game-over 窗口，仅在重启帧帧体的 UpdateFliers 被重计数覆盖；域
   restart_step 不写这两字（routine "Survivors" 断言 + P43 帧级零 diff
   证人），结论写入 restart.rs 模块文档。② `rules.rs` `shell_hits_para`/
   `shell_hits_bomb` 维持登记分歧、不接线 tick——机器命中检测读渲染后
   HIRES（`$5EAC` 探针），无域契约，几何近似会替代机器探针规则（违反
   oracle 原则）；可观察后果由帧级登记分歧框架钉住，规则保持窗口算术
   参考实现 + routine 级 oracle 对齐（`$6018`/`$5FCF` 差分），处置写入
   规则文档注释。D4 短期计划至此全部落地：帧头五路径帧级闭合、登记
   分歧族全数点亮、剩余取证/契约疑问全解。
   **P47 完整轰炸机周期帧级集成场景落地**：`domain_tick_frame_tests.rs`
   新增 `the_frame_diff_rides_the_full_bomber_cycle_through_contact_and_rearm`
   ——填补「停顿尽→炸弹门开→首投」过渡（P42 直接 poke 闸跳过停顿、P45
   停在停顿前）。P45 flip seed 重装轰炸机波；帧 100 中途双侧 seed：机器
   poke flier 槽 0（左向行 `$30`/列 `$1D`/速度 `$FD`）+ `$42D6`=1，域快照
   同步构造 Flier 记录（P40 锁步钉住记录布局，双侧同源）——该帧帧头
   delay 1→0 恰落事件闸（bomber 门自帧 101 才接管），首投双侧零分歧
   （预算 4→3、弹入槽 1：st←flier 左向速度 `$FD`、y←old_y+`$0B`=`$3B`）。
   帧 101-137 锁步（bomber 门持帧头；事件闸后续开启窗口皆空——造机闸
   右向跟进 flier 刚生成未入窗）；帧 138 首弹落 lit 地形块（`$9B..$AC`
   带，x_hi=18）→ 机器 `$81` 接触起爆 = 唯一分歧帧（classify_frame +
   resync，bomb_retired/burst/gun 级联证人全）。帧 142 跟进 flier 右向窗
   `4..=7` old 镜像命中 → 第二投（预算 3→2、st←`$03` 右向漂移、y=`$1D`；
   槽 1 复用——`$69FC` old_status 拷贝无条件执行，退役帧镜像于首个非
   活动帧刷零）。帧 190 第二弹达炮 floor（`$AC`，y=`$AF`）→ 双侧位置腿
   同爆（零分歧）→ `$FF` → explode_gun → 100 → DEC → 99 重武装（覆盖首
   timer 倒计时 48）。帧 191-279 锁步：死记录随旧速度漂移（机器 `$6304`
   位置更新腿无 status 门，域 update_fliers 步骤 3-6 同构无活动门镜像——
   退役 flier 槽 0 仍逐帧移动），造机闸后续抽取皆避窗（预算持 2）。span
   止于帧 280：重武装 timer 99−(279−190)=10，距帧 289 归零 → WarmInit
   边界留 10 帧裕量（边界归 P43；探针实测帧 289 边界唯一分歧 = 域独占
   `restart_pending`，P43 族）。
   **P48 分歧框架健壮性（八 seed 扫描）落地**：`domain_tick_frame_tests.rs`
   新增 `the_registered_divergence_framework_holds_across_the_eight_seed_sweep`
   ——开火场景（aim 4×`$C4` 偶帧 0-7、`$DA` 帧 ≥24 每 31 帧）× seed 0-7，
   RNG poke `$42E4/E5` = seed 派生固定公式（domain_snapshot 之前，双侧读同一
   RAM）；每 seed 至多 900 帧：分歧帧走 collect_evidence + classify_frame 登记
   族校验 + resync，边界帧（pc≠MAIN）断言唯一分歧 = 域独占 `restart_pending`
   （P43 族），非边界 seed 断言终态锁步。八 seed 实测 29 个非边界分歧帧全部
   登记族闭合（seed 0: 229/539/542 边界 643；seed 1: 74/104/229/383 边界 702；
   seed 2: 73 边界 577；seed 3: 229/353/374/375/383/445/507/570/724；seed 4:
   135/166/445/476/570/576/724；seed 5: 无 边界 514；seed 6: 476 边界 682；
   seed 7: 229/384/663/755），计数器：shell 退役 25 / flier 退役 27 / para
   chute 丢失 1 / para body 击 1 / shrapnel-flier 命中 2。**新登记族
   shrapnel-flier**（`$5552` TestShrpHitFlier，屏幕门控未接线）：flier 退役而
   无同帧 shell 退役（`$6336` 运动退役双侧同构永不分歧；`$688A` shell 路有
   shell 同退）——证人 = 同帧价位 + type2 burst（`shrapnel_flier_witness`：
   flier_retired ∧ ¬shell_retired ∧ burst ∧ score_up）。健全性：flier status
   写者全表仅四处——`$6254` 生成（域已建模）/`$6336` 运动退役（双侧同构）/
   `$68e6` shell 路（shell 同退）/`$560f` shrapnel 路（本族）。seed 0 帧 542
   与 seed 4 各点亮一次。帧 542 的「+11」是误读：`Bcd16` Debug 印原始字节，
   `lo:16` = `$10` = BCD 10，实际增量 +5 = 单次 flier 命中（`$562B`
   `increase_score(5)`）——加分表全表无 +11 路（IncreaseScore 调用者仅 +2×4/
   +5×2）。**机制勘察登记**（代码级解码）：① `CheckFallHit`（`$4CE6`）挂
   para 绘制腿（`coll_check_flag==0`；`$4B97` 注释 "skip collision detection"
   与代码矛盾，以代码为准），同列 y 窗 `[row-4, row+9]`、非自身 ∧ status≠`$FF`
   → `$FF` 标 + type1 burst，可复活已退役记录（status=0∧old_status≠0 者重标）；
   ② `TestShrpHitPara`（`$5491`）须 status≠0∧old_status≠0、x 差 {0,1}、y 窗
   chute `[0,9]∪[0xFC,0xFF]`/freefall `<10` 有符号、bitmap AND；chute 腿 →
   `$FF` 标 + type1，body 腿 → status←0（保留镜像）+ score2 + type0，弹片命中
   后不退役继续飞；③ `UpdateShrapnel`（`$52EE`）14 槽每帧各 RNG+=($CB,$39)，
   屏幕探测 ∧ shrp_status≥3 才门 para 测试、flier 测试其后无条件跑，old_* 在
   碰撞测试之后写回；④ `AddShrapnel`（`$510E`）count = [6,3,11,14,14][type]
   +(rng&3)，槽搜索 prev+1 起 15 步找 status<3，全满大块覆写/小块跳过，
   `$52E5` cursor = 最后使用槽；⑤ `IncreaseScore`（`$5BB8`）副作用 =
   `rng_state ← diff_low XOR rng_lo`（BCD 加之前）——每次加分事件都更新 RNG
   （域 `increase_para_score` 已镜像）；⑥ heli 字 `$6429` 滞后一帧：UpdateFliers
   计于 UpdateShrapnel 之前，弹片击落 flier 当帧 heli 不降、次帧降（seed 0 帧
   542/543 实证）；⑦ 破坏者走到炮基座边缘（x=16/21）→ `$5995`
   `exploding_gun_ctr←$FF` 武装，`$42E8` 写者仅 `$41F9` 尾重武装/`$5995`/
   `$5D51` 重置/`$6A79` 炸弹起爆，唯一 WarmInit 入口 = `$4204` timer 归零。
   `updates.rs` `check_fall_hit` 文档修正为「绘制腿」（旧措辞 "erase draw"
   与代码矛盾；零行为改动）。
   **P49 炸弹族八 seed 扫描落地**：`domain_tick_frame_tests.rs` 新增
   `the_bomb_contact_family_holds_across_the_eight_seed_sweep`——炸弹场景
   （`seed_bomber_wave` 停左向 flier 入投放窗 + 弹预算）× seed 0-7，RNG poke
   同 P48 公式（domain_snapshot 之前，双侧读同一 RAM）；帧 0..120（避开最早
   边界 137，边界归 P43 族不断言）：分歧帧走 collect_evidence +
   classify_frame + resync。八 seed 实测全部分歧仅帧 38——炸弹族形状跨 seed
   保持（`$81` 接触早爆 + bomb 退役 + 炮侧级联武装），bomb_ret=1 /
   gun_explode=1 / 终态锁步逐 seed 成立。边界观察（机理解开，不断言）：
   seed 0/3/4/5/6/7=帧 137（接裂武装 `$63` 后 DEC 99 帧），seed 1/2=帧 213——
   其 RNG 投出第二颗炸弹（status=3），帧 114 y≥`$AC` 位置腿（双侧同建模、无
   分歧）起爆再武装（114+99=213）。**新登记族 flier 生成级联**：八 seed 中
   四个在帧 38 还有 fliers[1] 生成发散（seed 1/2 机器生成/域未生成；seed 3/4
   域生成/机器未生成——双向）。根因 = 炸弹接裂只在机器侧起爆 → 消耗 burst
   RNG → 机器的 flier 生成闸读 post-burst RNG、域读 pre-burst → 生成决策分叉
   （flier 生成建模本身正确，P47；P48 fire 扫描无生成发散——shell 命中的 RNG
   分叉恰未撞上生成闸开启帧）。证人 = 同帧 bomb_retired ∧ rng_moved
   （`flier_spawn_cascade`），注册表 `fliers[i]` ∨ cascade，flier 退役断言放宽
   为 probe_hit ∨ shrapnel_flier ∨ cascade。健全性：flier status 写者全表新增
   第 5 个分叉源（生成闸 RNG 级联）；bomb_retired 只在帧 38 点亮 → 放宽仅限
   接裂帧，P48（bomb_ret=0）与 P42/P43（帧 38 无 flier 发散）不受影响。
   **P50 para 族帧级集成（八 seed 零分歧扫描）落地**：
   `domain_tick_frame_tests.rs` 新增
   `the_para_family_runs_divergence_free_across_the_eight_seed_sweep`——para
   族此前无帧级受控刺激（投放计划/RNG 槽选择/下落/landing 只有 routine 级
   对拍，帧级仅以 P48 fire 扫描的偶然形态出现）。刺激 `seed_para_wave`：
   quiet boot + `$42D6`=1（事件闸下帧开、reload `$15`=21 帧周期）+
   delay/bomber 归零（`$441C` 守卫）+ 停左向 flier（喂投放计划；wave 0 其
   row 落 lane 窗外永不投放）；bomber=0 → `$6928` 炸弹半闸永不开——para-only
   场景。八 seed × 450 帧**全数零分歧 + 终态锁步**：投放闸/lane 统计/窗口与
   阻断检查/RNG 槽选择（低字节 %4 起槽 + 高字节四轮旋转）/下落/SafeLanding
   地面表抬升/造机闸/flier 退役在八条 RNG 流下全数精确复现机器。伞兵来源 =
   造机闸 row-0 生成（wave 0 仅 lane 0），事件闸每 21 帧统计选投放槽；首投
   seed 0 帧 105。见证：para 投放每 seed 2-12、落地 1-7、flier 字移动 4-15
   次、score 全程不动（SafeLanding 分支——投放 `$85` 倒数 6 帧内衰减到 `$7F`
   开伞，伞开早于落地；free-fall collateral 腿 +2/+4 分留 routine 级，其帧级
   表现 = P48 登记族）。para status 写者全表仅三处（drop 分配/`update_paras`
   衰减/landing 清零）——**para 退役 ⇒ landing**，retires≥1 ∧ score_moves==0
   ⇒ SafeLanding 确证发生。span 450 帧止于模式计数器第三子计 wrap 前（boot
   `$0001` 约帧 766 才到 `$40FF` delay/wave 事件）。
   **P51 flier 生成级联受控取证落地**：`domain_tick_frame_tests.rs` 新增
   `the_flier_create_gate_matches_its_rng_word_across_the_eight_seed_sweep`
   ——把 P49 登记族的「生成决策 = f(RNG 字)」钉成一一对应。方法：同 P49
   刺激 × seed 0-7，帧 0..38 逐帧零分歧断言（锁步前提）；帧 38 机器步级
   trace 停在造机闸入口 `$619A`（`run_until` 先查 pred 再 step = 停在 pc
   到达、指令未执行时），snapshot = 闸字 + 生成前 flier RAM，再跑完帧；域
   侧一次 tick。**新机制事实——弹片常数步进**：`update_shrapnel` 在闸前
   无条件跑，每帧恒定消耗 14 槽 × `$39CB` + 1 = `$291B`（与活动槽数无关）；
   域侧炸弹永不起爆（无屏模型）→ 闸是常数之后唯一消费者，域闸字 = 帧始字
   + `$291B`，全帧 RNG 轨迹 = 帧始 + `$291B` + `$43`（断言钉死）。机器闸
   字只能 trace 取：`$81` 接触起爆尾在闸前（tick 第四步）消耗炸弹 burst
   RNG，炮爆炸在闸后（gun timer 尾 `$FF` 边）→ 机器终态 ≠ 闸字 + `$43`。
   回放域自己的 `update_flier_create` 两次（两侧闸字各一次，参数全取闸入口
   snapshot），断言全 flier 数组与各自终态一致（含 old_* 镜像字节——两侧
   spawn 都保留旧值）+ Δ≠0 + 钉死分叉模式。结果：八 seed 全绿——seed 1/2
   机器-only 生成（st=6 右 / st=8 左）、3/4 域-only（st=8 左 / st=6 右）、
   5/6 一致生成（6/6、8/8）、0/7 一致退避——四种决策制度全数在扫描内，
   非真空；Δ = 炸弹 burst 闸前消耗（`$2835`×4 seed / `$C72B`×2 / `$F7B0` /
   `$96A6`）。机理复核（探针实测，P49 级联叙述成立——确证非修正）：造机
   计数器 boot `$1D`=29，闸帧 28 触发（ctr 1→0、reload `$0A`），此后每 10
   帧一闸——帧 38 = 闸帧；P49「20 字段」帧 38 分歧之谜解开 = 分歧字段含
   shrapnel[0..13]（炸弹 burst，机器 active/域零）。
   **P52 free-fall collateral 腿帧级取证落地**：`domain_tick_frame_tests.rs`
   新增 `the_freefall_collateral_leg_holds_across_the_eight_seed_sweep`——
   landing 的 `< 0` 分支（collateral + NoCollateral）P50 只到 routine 级，
   帧级全走 SafeLanding。刺激 `seed_freefall_paras`：quiet boot + RNG poke
   （P49 公式）+ `$42D6`=0xFF（census span 内不跑）+ ground[5]=2（损坏非
   保护列）/ ground[16]=2（保护列）/ ground[3]=0（净列）+ 三条 `$FF` para
   row 4（`$436D` 序 status/old_status/x/y/old_y）。**可达性结论（关键取证
   发现）**：纯投放路径不可达 free-fall 落地——drop 分配的地面守卫
   （`ground + lane_counts >= 4` → 拒绝）使被投 para 的 stop row 恒 ≥
   `$A5`(165)，而所有 (wave, lane) 组合的最长 free-fall 窗口（`PARA_FALL_DIST`
   6..29 帧 × 3 行/帧，census row = wave − lane）顶多到 row 102；SafeLanding
   地面抬升同被守卫封顶（≤4 → `$A0`=160）。唯一可达 free-fall 态 = 直 poke
   `$FF`（free fall without chute——para-para 碰撞 `check_fall_hit`/
   shrapnel-para 探针标记的态，均属登记 pending-evidence 族、未接线；态本身
   机器合法）。八 seed × 150 帧**全数零分歧**——机器精确复现 landing 分支
   （`$79` pre-motion 锁存）、collateral 地面递减、score +2 ×2 带 RNG XOR、
   三条 type-0 burst（`COUNT_TAB[0]`=6 + RNG 抖动 6-10 片，14 槽池饱和）。
   落地分解钉死（八 seed 全同）：f55 损坏列 +4（g5 2→1）+ 保护列 16 仅
   NoCollateral +2（g16 恒 2——保护检查生效）、f58 净列仅 NoCollateral +2
   （g3 恒 0——ground==0 路径）；score_moves=[55,58]、终态 score=08、ground
   终态 1/2/0。
   **P53 saboteur 自然链帧级取证落地**：`domain_tick_frame_tests.rs` 新增
   `the_saboteur_chain_holds_across_the_eight_seed_sweep`——破坏者交互链
   （para 落地 → 地面表抬升 → 检测 → 武装 → 边界爆炸 → timer → 游戏结束
   边界）帧级未测，本片以 quiet 场景（P40 刺激，零 poke）自然走完，八 seed
   × 720 帧**全数零分歧**且链帧完全同构（quiet boot 的生成日程在该 span
   内 seed 无关——探针 0..=7 钉死同帧）。链钉死：boot hill 列 16 高 3（一伞
   即 breach）；f225/f372/f414 早期 SafeLanding 抬远列（31、6/14、32）；
   **f525 列 16 伞兵（status `$7F`、y=165）越过 stop row `$A5`（ground 3）
   → 记录清零 + 列 3→4 = breach**；f526 检测写 side 1 但天空忙（3 para +
   1 flier + heli 字）→ walk 推迟、side 存活（`$5B28` 写先于忙扫描）；f619
   最后一伞落地（列 6，ground 1→2）天空清空；**f620 读静空天空武装 walk，
   左扫描停在列 16 = 炮界 → 当帧爆炸：`$FF` 边被帧尾 gun-timer 消费（angle
   0、type-4 burst 0→14 饱和、timer reload `$64`、DEC → `$63`），walk 块
   保持全零（爆炸路径不播种，只置 wip）**；f621..f718 timer `$63`→`$01`
   （walk 冻结）；f719 timer 归零 → 机器离开帧进 warm init 停 key loop，
   tick 唯一分歧 = 域 only `restart_pending`（P43 边界契约）。机制事实：
   **自然 breach 恒在边界列**——side 1 扫描自 X=17 起首个非零列即 16，故
   自然链只走「检测→推迟→武装→立即爆炸」，多列挖掘行走帧级未自然触发，
   维持 routine 级钉死（P22 族）。
   **P54 多列挖掘行走帧级取证落地**：`domain_tick_frame_tests.rs` 新增
   `the_saboteur_dig_walk_holds_across_the_eight_seed_sweep`——P53 机制事实
   自然 breach 恒在边界列，多列挖掘行走（NeedMove/PrepAnim/MoveDown 帧级
   推进）在自然场景不可达，本片直 poke 构造非边界 breach 推到帧级。刺激：
   quiet boot + RNG poke（P49 公式）+ `$42D6`=0xFF（压 para census）+
   `$42D7`=0xFF（压 flier 生成）+ ground[15]=5 / ground[16]=1（ground[17]
   留 boot=4）。检测路径 ground[16]=1<4、ground[21]=3<4、ground[15]=5≥3 →
   side 1；扫描 16: 1<4 continue、15: 5≥1 stop。八 seed × 125 帧**全数零
   分歧**且行走完全同构（行走确定性、无 RNG；仅爆炸 burst seed 依赖）。链
   钉死：f0 立即武装 side 1、cycle 1 认领列 15（dig 5→4、raise 16: 1→2，
   diff=4 → extra_drop=10、mode 2、walk_y=`$A4`）；f0-f6 水平步（mode 2
   表）；f7-f11 MoveDown（ed 10→0，y +2/帧）；f12 cycle 2 扫描停 15（g15
   4→3、g16 2→3，diff=2 → ed=0、mode 2）；f19 cycle 3 扫描停 15（g15 3→2、
   g16 3→4，diff=0 → mode 0）；f26 扫描停 16（g16=4 ≥ g17=4）→ 爆炸（`$FF`
   边被帧尾 gun-timer 消费、reload `$64`、DEC → `$63`，walker 已到列 16）；
   f26..f124 timer `$63`→`$01`（walk 冻结）；f125 timer 归零 → 机器离开帧
   进 warm init 停 key loop，tick 唯一分歧 = 域 only `restart_pending`（P43
   边界契约）。机制事实：三周期单列（列 15）认领——dig 5→4→3→2、raise 16:
   1→2→3→4，模式序列 2/2/0、MoveDown 在 cycle 1；单列图案最干净（neighbour-
   raise 致扫描回弹，多列图案 bounce 不干净），模式 1/3 与多列扫描维持
   routine 级钉死（P22 族已覆盖）。
   **P55 破坏者全链跨重启边界端到端取证落地**：`domain_tick_frame_tests.rs`
   新增 `the_saboteur_chain_completes_across_the_restart_boundary`——P53 钉死
   自然检测→爆炸链、P54 钉死 dig-walk 周期，但都停在游戏结束边界，saboteur
   的重启后侧未测。本片把 P54 dig-walk span 驮过边界完成全链端到端。刺激同
   P54（quiet boot + RNG poke + `$42D6`/`$42D7`=0xFF + ground[15]=5 /
   ground[16]=1）。八 seed ×（125 帧 + 重启 + 40 帧）**全数零分歧**。链钉死：
   f0..f124 dig-walk 三周期 + 边界爆炸 + timer 倒计时（P54 span）零分歧；f125
   timer 归零 → 机器离开帧进 warm init 停 key loop，tick 唯一分歧 = 域 only
   `restart_pending`（P43 边界契约）；keyless pass 机器自 key loop 空转不写、域
   still-waiting 不写；重启：机器消费 'Y' 键 run init_game + reload tail +
   late-entry header + frame body 回 MAIN，域 replay `restart_step(Restarted)` +
   `late_entry_step` + `update_game` 逐帧一致；**地形复位（新证人）**：saboteur
   挖的列（15: 5→2）与抬的邻列（16: 1→4）重启后回到 boot 高度（0 与 3）——损坏
   被抹掉；锁步恢复：后续 40 帧 field-for-field 一致（下一游戏结束远在 span 外
   ——saboteur 需再走 walk-in cycle）。机制事实：重启后 warm init 全量复位地面表
   ——地形损坏不跨游戏保留，重启后场景 = 新鲜 quiet 游戏（para/flier 闸复位、
   生成恢复），域完全建模。
   **P56 破坏者右扫描镜像行走帧级取证落地**：`domain_tick_frame_tests.rs`
   新增 `the_saboteur_right_scan_walk_holds_across_the_eight_seed_sweep`——
   P53/P54/P55 均 side 1（左扫描），side-2 路径帧级无覆盖：扫描方向（X 自
   20 递增）、水平步借位（x_lo−1，逢 `$80` 借位 x_hi−1 / x_lo=6）与边界
   爆炸列（21 vs 16）均与 side 1 不同。刺激镜像 P54（quiet boot + RNG poke
   + `$42D6`/`$42D7`=0xFF + ground[22]=5 / ground[21]=1，ground[20] 留
   boot=4）。八 seed × 125 帧 + 边界帧**全数零分歧**。链钉死（八 seed 全同）：
   检测走 ground[22]≥3→side 2（ground[16]=3<4、ground[21]=1<4 均 fail），右
   扫描跳过 21（1<4）停于 22（5≥1）；三挖掘周期与 P54 完全同构（diff 4/2/0
   → ed 10/0/0，帧 0/12/19：g22 5→4→3→2、g21 1→2→3→4）；**side-2 专属证人
   （帧 0）**：首个水平步即借位——x_lo 0→`$FF`→x_hi 22→21、x_lo 锁 6（side 1
   首步是安静的 x_lo=1，进位第七步才触发）；f26 重扫描停 21（g21=4 ≥
   g20=4）→ side 2 ∧ col==21 → ExplodeGun（`$FF` 边被帧尾消费：angle 0、
   type-4 burst 0→14 槽位饱和、reload `$64`→`$63`）；f26..f124 timer 倒计时
   （walk 冻结，x_hi=21/x_lo=0 保持）；f125 timer 归零 → warm init 停 key
   loop，tick 唯一分歧 = 域 only `restart_pending`（P43 边界契约）。机制事实：
   side 2 七步水平位移 = 一次借位 + 六次普通减，x_lo 回 0 / x_hi−1（镜像
   side 1 的六次普通加 + 一次进位）；diff 序列 4/2/0 与 side 1 镜像对称，帧
   时序完全相同。
   **P57 para-para 碰撞 `check_fall_hit` `$FF` 标记链建模落地**：`updates.rs`
   `update_paras` 接入 draw leg 扫描（`$4CE6-$4D36`）——P52 曾登记
   pending-evidence（当时结论「纯投放路径不可达，`$FF` 直 poke 唯一」），本片
   把规则完全表征并接线。规则 = 代码窗口（58 观测探针扫描零例外）：每个
   loop-head 活跃 record 的 motion/landing 块之后，其 draw leg 按槽序扫描八
   条 record（`$78` 排除自槽），标记所有满足：有状态字节（`status|old_status
   ≠0`）、与 drawer 同列、行窗口 `(draw_row+9) ≥ cand_y ∧ (cand_y+4) ≥ draw_row`
   （均 mod 256）、且非 `$FF` 的候选；mark = `status=$FF`（old_status 镜像保
   留）+ 一次 **type-1** explode_para burst（`$4D22` `LDA #$01`，不同于落地
   路径的 `$00`——burst 片数实测 {3..7} = COUNT_TAB[1] 区间确证 kind=1，纠正
   勘察时的 type-0 假设），无分数。扫描**不在首中停止**——机器循环标记后继续
   （三伞兵探针实证：drawer 单次扫描同标两候选，被标的 `$FF` free-faller 自
   身 draw 又反标 drawer——三条 record 帧 0 内全 `$FF`）。`draw_row` = `$7D`
   锁存：pre-motion y，落地帧钳 stop_row（`$4B12`）——motion 段只写 record
   `$4370`，`$7D` 保持 pre-motion 值。时序交错：扫描在槽 i 的块与槽 i+1 的
   motion 之间（j<i 候选 post-motion、j>i pre-motion），共享 RNG 链可观测。
   Residual（pending-evidence）：探针按 drawer body 非零像素运行（屏门），
   58 观测扫描证恒开（own-sprite 自门控）——域无屏，未测屏态下若门闭域将
   over-mark，fixture 控场景。正式测试
   `the_check_fall_hit_mark_chain_holds_across_the_eight_seed_sweep`：五族
   （catch-up/below-start/freefall-candidate/chute-drawer/multi-mark-cascade）
   × 八 seed × 60 帧零分歧 + mark 帧见证（防真空）；probe1 原分歧字段
   （rng_state / shrapnel_cursor / paras[0].status / shrapnel[1..5]）全收敛。
   **P58 屏门 residual 取证——自然长带扫描 + 可达性算术：mark 链经纯投放
   路径结构性不可达，residual 维持 pending**（P57 候选①）：探针 = P50 刺激
   `seed_para_wave` 八 seed × 450 帧锁步（diff_fields 全空），实证自然投放
   **零 `$FF` mark**——同列对最小 Δy = 21（seed 1：slot 0/1 于 f126/f147 投
   入 col 10；seed 6：slot 3/4 于 f294/f315 投入 col 25），窗口（Δy ≤ 9）
   从未闭合。机制 = 投放动力学冻结同列 gap：drop 闸每 21 帧一发（`$42D6`
   reload `$15`），自然投放全为 row 0（初始 status `$85` = 6 帧 pre-chute
   countdown、spawn y `$0E`）；同列对相隔 21 帧，第二发投放时第一发已落 33
   行（6 countdown 帧 × 3 + 15 chute 帧 × 1），第二发 6 帧 countdown 至多追
   赶 12 行（2 行/帧差速，`$80`→`$7F` 翻 chute 后 gap 冻结）→ 33−12 = **21 >
   窗口 9**。正式测试
   `the_para_mark_chain_stays_unreachable_across_the_eight_seed_sweep`：八
   seed × 450 帧锁步零分歧 + 零 `$FF` mark + 扫描 armed 见证（同列对确实
   形成，防真空）+ closest gap ≥ 10。屏门 residual **维持 pending**：自然
   动力学永不闭合窗口，自然对局无法区分恒开域扫描与屏门机器扫描——`$FF`
   仍只经 P57 直 poke 可达；屏门问题需屏/位图建模（非自然对局可解）。
   **P59 y-move 模式 1/3 帧级推进 + neighbour-raise 扫描回弹多列挖掘落地**
   （P58 候选①；候选②先经探针裁决放弃——side-2 自然检测确实出现，但由
   `right_sum(22..36)>=4` 触发：seed 6 f424、seed 7 f429，当时 g21=3 非
   g21→4 路径；seed 6 side 2 瞬态 → side 1 @f477（g16→4）→ f654 游戏结束，
   seed 7 side 2 持续但 walk 被忙天空推迟、720 帧无终局——②(a) 非自然机制、
   ②(b) 重启镜像与 P55 重叠）：`domain_tick_frame_tests.rs` 新增
   `the_saboteur_mode_walk_and_scan_rebound_hold_across_the_eight_seed_sweep`
   ——P54 帧级 dig-walk 只覆盖模式 2/0，P22 routine 夹具钉模式 1/3 锁存值
   但无帧级推进；三个地形直 poke（列 13..17）× 八 seed × 20 帧**全数零分歧**。
   M1（1,2,1,0,0）：左和 ≥4 开 side 1，扫描停 15（1≥0）挖 15→0 抬 16→1，
   模式 1（挖列消失 → DEC 后 BEQ 保持模式 1），全零表七帧恒行 `$B8`
   （stop_row[0]+4），末步进位 x_hi 15→16，回弹重扫描停 16 → f7 爆炸
   （`$63` reload）；M3（1,1,2,1,2）：扫描过 16（1<2）停 15（2≥1），模式 3
   悬崖表 `$B1 $AF $AE $AE $AF $B1 $B3` 往返（−2,−2,−1,0,+1,+2,+2 净零回
   种子行），f7 爆炸；RB（3,1,0,0,0）：扫描过 16/15 停 14 挖 14 抬 15
   （模式 1），重扫描过 16（0）回弹停 15（1≥0）挖 15 抬 16（模式 1 再现）
   ——多列挖掘链（帧 0/7 两周期）f14 爆炸。机制事实：挖后抬邻列成为下一次
   扫描的停点（回弹），多列链延续到边界列为止；行走路径无 RNG，八 seed 同帧、
   仅 burst seed 依赖（记录排除 shrapnel 池）；boot 地形 g16=3/g17=4（列
   10..24 = 0,0,0,0,0,0,3,4,4,4,4,3,0,0，seed 无关）是 P54 扫描能过 16 直到
   抬到 4 的背景，quiet boot 自然检测恒暗，poke 图案才点火（见第 5 节）。
   **P60 TestShrpHitPara `$5491` 弹片-伞兵命中规则落地**（P60 候选①）：
   路线裁决——原计划帧级 poke 探针，静态反汇编先行解决了判别问题：`$5491`
   全程只读记录与常量表（`$60AE` para_img 10 行 = 域内 PARA_BODY_MASK；`$76`
   弹片段图由 GetShrapnelBitmap `$5402` 从 `$5658` 指针表 × `$5651` 偏移表
   （offset = 10k+9）预载，color 只影响绘制掩码、不进命中），**bitmap AND
   完全记录决定**；唯一屏依赖是门 `$5460`（TestShrapnelColl，bitmap&$7F AND
   HIRES，决定「跑不跑 `$5491`」而非结果）+ `$5354` status≥3 门。帧级探针
   开不了门（依赖屏内容），受控入口态直跑（P13 先例）成为唯一干净路径 →
   352 跑对拍扫描取代帧级探针，证据更强（精确观测：para status / score /
   `$52E3` 哨兵 / 弹片存活）。机制事实：① 窗口——槽门 status≠0 ∧
   old_status≠0；dx = para.x − shrp.xhi ∈ {0,1}（u8 回绕，−1 绕 `$FF` 被
   排除）；dy = shrp.y − para.old_y，chute 支（old_status bit7=0）
   dy ∈ [0,9]∪[$FC,$FF]、freefall 支（bit7=1）仅 [0,9]（负 dy 绕 ≥$FB 败
   无符号比较）；② 对角扫描——段行 xrow+k 列 dx ↔ para_img 行 yrow+k（dy<0
   仅 chute 窗 [$FC,$FF] → xrow=−dy、yrow=0；否则 xrow=0、yrow=dy），首个
   非零 AND 胜，每 para 行至多访问一次（机器的近似碰撞——每行一字节、x 窗
   只比 shrp_xhi，非精确 2D）；③ 命中分类 = para 行：<4 → chute pop
   （status←$FF、type-1 burst、无分），≥4 → body shot（status←0、score+2
   （IncreaseScore `$5BB8`：RNG 低字节 ^2 + BCD 加 + 屏重绘）、type-0
   burst）；两腿都在绘制位置（old_y/x、yvel=$01 偏置、xvel=0、col_lo=0）
   爆炸，**弹片记录从不被写（命中不退役）**，扫描止于首个命中槽（对照
   check_fall_hit 全标记候选）；④ 命中尾 `$553E-$5551`：re-arm $83/$86 +
   `$5402` 重载 `$76` + CLC/RTS（C=0 = 命中 → 调用方 `$535B` 跳过 flier
   测试）；无命中 RTS C=1 → flier 测试 `$5552` 照跑；⑤ AddShrapnel（`$510E`）
   参数约定：pop 序 yvel/xvel/row/col_lo/col_hi/type，`$52E3` = shrp_save_x
   哨兵（对拍命中证人）。链钉死：`shrapnel_para_rule_matches_test_shrp_hit_para`
   352 跑（12 dy × 4 old_status × 7 bitmap 图案 + dx 门 8 + 槽门 4 + 扫描序 2
   + color 变体 2）规则 == 机器零分歧，逐跑断言命中槽 status（$FF/0）/ 非
   命中槽保持 / score（body=2、chute=0）/ `$52E3` 证人 / 弹片四字段存活；
   `shrapnel_bitmap_load_is_record_determined` `$5402` × 49 跑钉记录→位图
   推导（偏移表 + 指针表 + 逆序拷贝方向）；rules.rs 单元测试 ×3。契约——
   `rules::shrapnel_hits_para` 不接线（P46 先例）：结果记录决定、门屏决定，
   域无屏，probe-hit 腿维持登记帧级分歧；规则为 `$5491` 窗口算术 oracle
   对齐参考实现（bitmap 作 `$76` 参数 = 机器入口契约）。门禁：semantic --lib
   207（205+2）/ domain lib 246（243+3）/ 集成 3 / fmt 净 / clippy domain 0、
   semantic 22 全在未触碰文件 / rustdoc 无新警告 / check_generated OK。

   **P61 TestShrpHitFlier `$5552` 弹片-飞艇命中规则落地**（P61 候选①）：
   路线裁决——P60 登记的疑点「flier 位图 CHR 派生」静态取证即否：`$5552`
   全程只读记录与常量表，flier 位图指针 = `flier_addrs`（`$641F`，按
   old_status 直接索引：2=heli_right/4=heli_left/6=bomber_right/8=bomber_left）
   + `flier_bmp_off`（`$6418`，按 old_x_pixel 0-6 索引，步长 40），四张位图集
   （`$642A`/`$6542`/`$665A`/`$6772`，每集 280 字节 = 7 图 × 4 字节 × 10 行）
   全在常量区——**bitmap AND 完全记录决定**（CHR/屏只进绘制路径）；唯一屏
   依赖仍是门 `$5460` + `$5354` status≥3 + 调用方次序（para 命中跳过 flier
   测试）。沿 P60 受控入口态直跑，385 跑对拍扫描。机制事实：① 槽门
   old_status≠0 ∧ status≠0；② xdiff ∈ [−1,3]、dy ∈ [0,9]∪[$FC,$FF]——单窗口
   （无 chute/freefall 双支）；③ dy<0 → xrow=−dy、yrow=0，否则 xrow=0、
   yrow=dy；④ **×10 步长 bug**——flier 偏移初值 = 10*yrow + xdiff（反汇编自注
   「bug? should be 4?」），每步 +4，yrow≥4 越出 40 字节子图（最大索引 94，
   xlo=6 时越出集尾）——窗口契约 `FLIER_BMP_WINDOW=95` 覆盖；⑤ 双测试列——
   第一测试（frag 列 0）在初始偏移为负时整体跳过、第二测试（frag 列 1）在
   初始偏移 ==3（右缘）时跳过，两分支只依赖循环不变偏移不依赖 Y 寄存器；
   ⑥ 命中 = 飞艇退役（status←0）+ score+5 + type-2 burst（flier x_velocity、
   yvel=0），**弹片不退役**，扫描止于首中飞艇；命中尾 re-arm + `$5402` 重载 +
   CLC/RTS，无命中 C=1；⑦ `$5360` 分支冗余（两分支都落绘制）。链钉死：
   `flier_rule_matches_test_shrp_hit_flier` 385 跑（12 dy × 4 old_status × 7
   图案 + xdiff 门/xlo 子图/槽门/扫描序 + 强制命中族 9——P13 式 `$FF` sprite
   强制钉死第一/第二测试列、右缘跳过、负偏移、越界 93/94、早停 40/44）规则 ==
   机器零分歧；`flier_bitmap_tables_are_constant` 钉常量表 + 四集地址 + sprite
   头字节；rules.rs 单元测试 ×3。契约——`rules::shrapnel_hits_flier` 不接线
   （P46/P60 先例），窗口作调用方解析参数（harness 从机器常量表解析 = 机器
   入口契约）。门禁：semantic --lib 209（207+2）/ domain lib 249（246+3）/
   集成 3 / fmt 净 / clippy domain 0、semantic 22 全在未触碰文件 / rustdoc 无新
   警告 / check_generated OK。

   **P62 TestFlierShot `$688A` 炮弹-飞艇命中规则落地**（P62 候选③）：
   路线裁决——`$688A` 全程只读记录 + 常量表（与 `$5552` 同 `flier_addrs` ×
   `flier_bmp_off`，四集 280 字节全常量）→ bitmap AND 完全记录决定；唯一屏依赖
   = `$5EAC` 探针 `$5F70` + 调用方次序（para/bomb 命中跳过 flier）。入口契约异于
   shell 家族：调用方经 `xc_to_pixel`/`xc_to_byte` 预转换走寄存器——规则取
   `shell_x_pixel` 公式算 column/mask，对拍寄存器从机器表设定 + 全量常量测试钉
   公式==表（两表各 280 字节）。机制事实：① 槽门 old_status≠0 ∧ status≠0；② xdiff
   严格 [0,3]（**无 −1 特例**）、dy 严格 [0,9]（**无负窗口**）；③ offset = dy×4 +
   xdiff——**×4 步长正确**，恒 [0,39] 在 40 字节子图内（`FLIER_SUB_IMAGE=40`、
   **无越界**——overshoot 陷阱钉死）；④ **单 AND**（无对角扫描、无第二测试列）；
   ⑤ 命中 = 飞艇退役 +5 分 + type-2 burst **取飞艇自身 x/y_velocity**（`$52EB`/
   `$52EC` = vel×8，异于 `$5552` 的 yvel=0）+ **声音事件 8（`$6CD5`/`$6CD6`）新
   证人**；shell 由调用方 `@DisableShell` 退役——例程不写 shell 记录；⑥ carry 归一
   → **C=0 ⟺ 命中**；`$52E3` = 命中槽步长偏移（slot×10）第二证人。链钉死：
   `flier_shot_rule_matches_test_flier_shot` 418 跑（384 窗口扫 + 14 子图 + 2
   overshoot 角 + 14 mask + 4 多槽）规则 == 机器零分歧，逐跑断言 carry/状态/
   `$52E3`/分数/声音/burst 模板七字段，意图断言防真空扫；
   `shell_x_tables_match_the_formulas` 256×2 钉 xc 表全量域；rules.rs 单元测试
   ×3。契约——`rules::shell_hits_flier` 不接线（P46/P60/P61 先例），窗口作调用方
   解析参数（harness 从机器常量表解析 = 机器入口契约）。门禁：semantic --lib
   211（209+2）/ domain lib 252（249+3）/ 集成 3 / fmt 净 / clippy domain 0、
   semantic 22 全在未触碰文件 / rustdoc 无新警告 / check_generated OK。

   **P63 `$5EAC` 探针命中链帧级场景落地**（P63 候选③）：路线裁决——motion 切片
   已建模且 tick 已接线（`update_shells` motion-only），三规则已逐条对拍
   （P60/P61/P62）→ 唯一未建模的是探针（屏依赖）→ probe 作**调用方解析闭包**
   （video_contact 登记分歧姿势），HIRES 直 poke 经机器自身 `hires_addr`/
   `xc_to_byte`/`xc_to_pixel` 表点亮单像素（P13 clash trick），全链 `$5EAC` 八槽
   跑到哨兵，域侧同记录 + 探针闭包预测整帧，四板逐字段对拍。机制事实：① 链结构
   （`$5EAC-$5FCE`）：inactive 槽烧延迟环 `$5EB5-$5EC7`；active 槽 @EraseShell
   `$5ECA` XOR 擦 old 像素 → latch（is_steerable `$60AD`：0=存向量 12 步 /
   1=`$60B8` 炮角表 8 步）→ @MoveLoop `$5F3D`（x/y 积分 + 双边界退役 + 屏探
   `$5F5D-$5F72`）→ 命中腿有序 TestParaShot `$5F7A`/TestBombShot `$5F7F`/
   TestFlierShot `$5F8E`（各 bcc 跳过）→ @NoColl `$5F93` dec move_count → 预算尽
   `$5F9B` XOR 画终像素、`$5FA2` 写回 → @DisableShell `$5FBB` 清 active（**不写回
   = 保留运动前位置**）；② 命中尾三元组：para chute（row_diff<4）status←$FF +
   sound 3/0 + 无分，para body status←0 + sound 4/0 + 分+2；bomb status←0
   （**old_status 保留**）+ BombShotFx `$6B1D` type-3 + sound 6/0 + 分+25；flier
   status←0（old_status 保留）+ type-2 取飞艇自身速度 + sound 8/0 + 分+5；③
   单位制：para `x`、bomb `old_x_hi`、flier `old_x_column` 都是 HIRES 字节列
   （xc_to_byte=x/7+1），shell_x_pixel=x_hi 规则内部转列/掩码；dy=$0100/步 =
   y_hi 每步减 1（行）；④ **erase/draw 是 XOR 翻转**——暗字节 XOR mask = 变亮
   （屏证人按 before^mask 断言）；⑤ 探针语义：probe 仅在两边界检查通过后调用，
   probe 命中但三规则全 miss → @NoColl 继续，边界退役先于探针。链钉死：domain
   `shell_collision_tests` ×9（motion 切片还原/无目标穿过/三目标 para 先/para
   列门落 bomb/bomb 窗门落首 flier 槽/chute·body 双支/free-fall 不中 chute 行/
   8 步预算/每亮步重评估）+ semantic `domain_shell_chain_tests` ×10 场景帧级
   对拍（暗探全穿/三目标 para 先/para 列门落 bomb/bomb 窗门落 flier/无目标穿过/
   chute·body 双支/8 步预算/屏证人三字节全钉/flier 首中停/常量表钉死）——域侧
   `update_shells_with_collisions` == 机器 `$5EAC` 整帧零分歧；屏证人：每 active
   槽 XOR 擦 start 像素、仅存活槽画 end 像素、退役槽假设终位保持暗。契约——
   不接线（tick 维持 motion-only `update_shells`），probe/flier 窗口作调用方解析
   参数（harness 从机器常量表解析 = 机器入口契约）。门禁：semantic --lib 221
   （211+10）/ domain lib 261（252+9）/ 集成 3 / fmt 净 / clippy domain 0、
   semantic 22 全基线 / rustdoc 20 全基线 / check_generated OK。

   **P64 `$5460` 弹片门帧级链场景落地**（P64 候选③）：路线裁决——motion 切片
   已建模且 tick 已接线（`update_shrapnel` motion-only），两规则 `$5491`/`$5552`
   已逐条对拍（P60/P61）→ 唯一未建模 = 屏门 + 帧内碰撞链 + 镜像/motion/disable
   次序 → probe 作**调用方解析闭包**（同 P63 姿势），HIRES 直 poke 点亮单像素，
   全链 `$52EE` 十四槽跑到哨兵，域侧 `update_shrapnel_with_collisions` 同记录 +
   probe 闭包预测整帧，无命中场景 strict 全板 + RNG 精确对拍。机制事实：①
   `$52EE` 结构：pass1 old_* 擦除（恒帧率）→ 逐槽 RNG 步（slot0 +$cb/$39 进位）
   → 位图（`$5658`+status×2 × `$5651`+(xpix>>3) 反序回拷）→ `$5460` 门（bcs
   @NoColl）→ `cmp#3` bcc（小碎片跳过规则）→ `$5491` para 腿（命中 → chute
   $FF/type1 或 body 0/+2/type0，C=0 直落 @NoColl 跳过 flier）→ `$5552` flier 腿
   → 三出口汇 @NoColl：`$5362` 画 → `$5373` 镜像 old_*←current（含 status）→
   `beq @Next`（status==0 跳过 motion）→ motion（x 积分 + 双边界 + **1/32 RNG
   自检 @Disable** + 重力 + y 积分 + y≥190 / 大碎片 y≥150 disable）；② `$5460`
   门：X=row（hires_addr 192 项）、**Y=列直索引（无 xc 表！反汇编确认，旧
   HANDOFF 公式 xc_byte 是笔误）**——2×5 块（位图 10 字节 &0x7f）AND 屏行字节，
   奇数位图字节恒 0x80 → mask 0 门只测偶列；③ flier 命中尾：flier status←0
   （**old_status 保留**，`$5562` 双状态门——当帧已退役 flier 对后续弹片跳过）
   +5 分 + type-2 burst 取飞艇自身 x_vel/y_vel=0；**弹片家族命中无声音事件**
   （`$6CD5`/`$6CD6` 哨兵 $AA/$BB 逐场景钉死）；④ **burst 同帧生死**：AddShrapnel
   `$510E` 自 prev_slot+1 扫描空槽（15 迭代回绕、大碎片可覆写），status=
   frag_type[type*16+(rng&0f)]（type2 表索引 6-15 ≥3）、velocity=rng&vel_mask+
   物体速度×8、color=color_sets[rng&3] 或前值；burst 碎片当帧即被主循环处理
   （门→碰撞→镜像→motion→1/32 自检）——**实体被禁用 != 机器状态清零**：@Disable
   只写 status←0，old_*/velocity/位置残值保留（1/32 自检在 x 积分后、重力前，
   yvel/y 保持初值）；type0/1 burst 全 <3 规则免疫；type2 burst 可再测 flier
   窗口（cold 窗清零隔离）。对拍裁决：strict（①②⑥⑧A 无命中）= 全板 + RNG
   精确；!strict（③④⑤⑦⑧B 命中）= para/flier/score/sound/gun timer 精确、RNG
   不对拍（burst 域外消耗）、槽「域预测空且机器非空 → 容忍 burst 落点」——同帧
   死亡残值与存活落点同等容忍；burst 域外容差 != 降低标准，para/flier/score/
   sound 严格断言仍是证人。链钉死：domain `shrapnel_collision_tests` ×9 +
   semantic `domain_shrapnel_chain_tests` ×9 测试 / 8 次全链 `$52EE` 帧级对拍
   （暗门双碎片全武装/开门无目标/para chute 先中/para body +2/para 列门 miss 落
   flier +5/st2 门跳过/flier 首中停 + cold 窗隔离/dy $FD 两段 freefall miss +
   chute 中 $FF/常量表钉死）——域侧 `update_shrapnel_with_collisions` == 机器
   `$52EE` 整帧零分歧。契约——不接线（tick 维持 motion-only `update_shrapnel`），
   probe/flier 窗口作调用方解析参数（flier 窗口同 P62 契约，`FLIER_BMP_WINDOW=95`
   覆盖 ×10 步长越界）。门禁：semantic --lib 230（221+9）/ domain lib 270
   （261+9）/ 集成 3 / fmt 净 / clippy domain 0、semantic 22 全基线 / rustdoc 20
   全基线（新 doc 链接裸写——shrapnel_hits_para/flier 已在 updates.rs 作用域，
   显式目标触发 redundant lint）/ check_generated OK。

   **P65a `$5460` 屏门自然可达性取证落地**（P64 候选①取证批）：建模前先把
   三问答完（权威状态/探针读什么/最小场景可否提取），避免重蹈 Swashbuckler
   图像提取「先建自己的字节假设」的弯路。方法＝语义例程层钩子
   （`capture_pre`/`capture_post`/`note_para`/`note_flier` 挂 `$52EE` 的
   `$534D` 门调用与 `$535B`/`$5360` 规则调用之后，`#[cfg(test)]` + 线程局部
   `ENABLED` **默认关**——`routine_equiv_tests` 的流差分看不到额外总线读，
   等价流逐字节不变）+ 自然带回放（LCG 键/paddle/按钮带 × 2000 帧，KEYLOOP
   Y 注入 + 重启键，`$42D6` poke=1 强制投放变体）+ 阳性对照（P64 链测试几何
   复刻，证明钩子能捕获已知命中）。静态取证：① 权威状态 = HIRES 屏
   `$2000-$3FFF`（`hires_addr` 192 项行表），全部写入方（~10 族：炮塔
   `$464F`/伞兵 `$4BCF`/弹片 `$5420`/HUD `$5A7C`/地面 `$5D8B`/炮弹
   `$5E65` 族/飞艇 `$636A`/炸弹 `$6A90`/爆炸 `$6C35`/文本 `$6D9C`）皆
   XOR(eor) 合并——**屏是绘制/擦除历史的奇偶曲面**；② `$5491`/`$5552` 只读
   记录板 + 精灵表（`$76` 弹片段图、`para_img $60AE` 常量、`flier_addrs
   $641F` × `flier_bmp_off $6418`），**从不读屏**——屏仅经 `$5460` 门进入
   （决定规则跑不跑）；③ P64 九场景 = 单元级最小场景证人，本批另加 18 个
   帧级自然证人；④ 触发时屏幕比特归属三类：地面线（行 190-191，`2a/55`
   图案）/炮箱（行 175-189 × 列 16-20，`7e/7f`）/空域精灵像素。动态裁决
   （**本批核心，推翻单种子初判**）：seed 987654 是零命中线（baseline
   28028 门/371 撞/218 规则[122 有活目标]/0 命中；forcedrops
   28042/767/360[263]/0），但 **8 种子扫描（0..8 × {baseline, forcedrops} ×
   2000 帧 = 32000 帧）命中 17 para + 1 flier = 18 次门介导退役**，全部 8
   种子至少一种模式 ≥1 命中，首次退役 ~frame 1197；机制＝**门开在目标自己
   的已绘精灵像素上**（para 命中开在伞降图案 `1c/3e/7f/41/5d`，flier 命中
   开在 `08/40/60`），奇偶规则随即在窗口内找到目标记录——**屏与记录是同一
   实体的两个视图，`$5460` 门是唯一桥**。阳性对照（para chute 先中 + flier
   列门落空转 flier 中）双捕获 → 零命中是游戏事实而非钩子假阴性。与既有
   裁决的关系：P53-P58 帧级扫描（≤720 帧）不受影响——首次退役 ~frame
   1200 超出其跨度，motion-only 域裁决在其跨度内成立；P58 屏门 residual
   （`$4CE6` para-para mark 链，drawer 自身像素门、自然不可分辨）**是另一
   机制，维持 pending**；P58「结构性不可达」针对 mark 链，与本批 `$5460`
   家族无关。P65b 裁决输入：记录派生门 oracle 被拒——屏是 XOR 奇偶曲面，
   记录派生在两个方向都不健全（XOR 互消/未绘记录 → 漏开门 = 命中方向分歧；
   残值像素 → 假开门 = 行为中性）；P64 probe 闭包契约在单元级仍正确，但自
   然对局等价不足——推荐 P65b = **probe 闭包提升到帧级（屏馈送）**：harness
   在 `$52EE` 入口捕获 HIRES 页（同 ENABLED 测试钩子模式），域以该屏的 probe
   闭包跑 `update_shrapnel_with_collisions`，帧级锁步扩过 frame 1200，RNG/
   burst 容差沿 P64 裁决；域内像素模型保留为终局（自足域）备选。钉死：
   `domain_gate_forensics_tests` ×5（阳性对照 ×2 + 987654 零命中线 ×2 + 8
   种子扫描 17/1 钉死）；钩子默认关（等价流逐字节不变）。门禁：semantic
   --lib **235**（230+5）/ domain lib **270** / 集成 3 / fmt 净 / clippy
   domain 0、semantic 22 全基线（本批文件 0 贡献）/ rustdoc domain 20、
   semantic 0 / check_generated OK。

   **P65b `$52EE` 屏馈送帧级锁步落地**（P65a 推荐候选①）：probe 闭包从「预跑屏
   快照」换成「门当下读到的那十个屏幕字节」，帧级锁步因此扩过 frame 1200（P65a
   的首次退役点）——`$52EE` 一帧之内自己就改屏（pass1 擦 old → 逐槽画 current），
   旧快照裁决不了自己改过的帧。方法＝`update_shrapnel` 首尾挂 `routine_entry`/
   `routine_exit`、`$534D` JSR 两侧挂 `gate_pre`/`gate_post`（`#[cfg(test)]` + 线程
   局部 `ENABLED` 默认关，等价流逐字节不变）；`gate_post` 按活行表 `$4D5E/$4E1E`
   现读十字节（行表 192 项，低 y 碎片越界读到的就是真 RAM，照读不修），于是每次
   启用门调用都是 `$5460` 公式证人：`any(bitmap[k] & $7F & screen[k])` == 机器
   carry（**448,602 次自然门调用零分歧**，公式从此不只钉夹具）。域侧
   `update_shrapnel_with_collisions` 拿同一入口板 + 队列化 probe（第 n 个 probe ==
   第 n 个大碎片的门，**按槽序**配对；几何配对更弱——同帧两槽可同键）。burst 数不
   再假设而从 RNG excess 量出（AddShrapnel 每迭代先 `$42E4:$42E5 += $CF7B` 再选
   槽，选槽失败照样烧 ⇒ excess 直接是碎片数；`$52EE` 别处不碰 RNG）。出域写序按
   证人分五类：(L) landing（入场空槽 + 镜像证人）/(O) overwrite（镜像仍指入场记录
   ⇒ 写在本槽 `$5373` 之后；静态根据 = `$518D` 选槽取第一个 status < 3，小碎片是
   合法覆写对象）/(F) fizzle（同镜像同 x 积分，仅 status 与 y 腿分歧）/**(P) 过格
   前落地**（burst 落在主循环尚未走到的槽 ⇒ 那一槽的 pass 替新身体擦/画/镜像/积分，
   `old_*` 镜像 burst 而非入场记录，门也开在 burst 几何上）/**(Q) 命中尾回填自己
   槽**（门看见入场板而镜像另有身体，`$5460`→`$5373` 之间只有本槽自己的碰撞腿在跑
   ⇒ 命中尾把碎片回填进它自己那一槽；全扫仅 1 例）。(P)(Q) 的证人都是「该槽自己的
   `$5460` 记录 + 用生产 `update_shrapnel` 复现运动步」（对不可达字段穷举
   `y_velocity` 全 256 × 自检两值）。防静默计数器两个：`gate_rewritten`（门跑在
   burst 身体上：几何归 burst、carry 仍是该槽裁决；2 例全在 seed7/baseline）与
   `score_xor_frames`（`IncreaseScore $5BBE` 把增量低字节 XOR 进 `$42E4`，只有真
   得分的帧按 `2×机器 bodies + 5×机器 fliers` 加宽窗，计数取自机器自己的板；0 例）。
   分数钉＝packed-BCD 等式 `add_score(entry, pred_points) == exit 两字节`（首版把
   BCD 当二进制减，把 `$0008 → $0010` 的合法 +2 冤成 burst 得分——判据因此改硬而非
   放宽）。读数：seed 987654 两模式**每一次调用都是 strict 帧**（2002/2003 帧全板 +
   RNG 精确，退役/预测/容差全 0）；8 种子扫描 `calls=32043 strict=32025 gates=448602
   lit=8841 rule_gates=4279 probes=23377 small_gates=47865 burst_frames=18
   burst_slots=32 burst_ovw=46 pre_pass=38 back=1 fizzle=7 frags=129 slack=45
   burst_gates=16 machine=chute8+body7+flier1 predicted=16 burst_mediated=0 silent=2
   gate_rewritten=2 scored=0`。与 P65a 对账钉成方程：15 para + 1 flier 板面事件 + 2
   静默剥伞（chute 腿对已 `$FF` 的 para 再写 `$FF`，板面零痕迹）= 18 burst 帧 = P65a
   的 17 para + 1 flier。地址口径勘正：镜像真实地址 = 文件偏移 + `$3D00`（旧记
   `+$3CFE` 偏 2）。契约不变——不接线（tick 维持 motion-only），屏馈送属判据层。
   钉死：`domain_screenfeed_tests` ×3。门禁：semantic --lib 238（235+3）/ domain lib
   270 / 集成 3 / fmt 净 / clippy domain 0、semantic 22 全基线 / rustdoc domain 20、
   semantic 0 / check_generated OK。
   **P67 `$52EE` 命中尾出域写者域化**（P65b 候选①）：`AddShrapnel $510E` 与
   `IncreaseScore $5BB8` 接进帧模型（`ShrapnelTails` + `update_shrapnel_with_tails`
   = 碰撞腿共享体 `shrapnel_frame` 加 tails 参数），burst 从「容差」变「预测」。三尾
   次序全钉：chute `status←$FF` 无条件 + burst kind1（`old_y/x/col_lo=0/y_bias=1`）+
   不加分；body 写 0 有条件（`$5517 beq` 只跳写）但 `+2` 无条件、**先加分再 burst**；
   flier `status←0`、**先 burst 再 `+5`**、kind2 带自身 `x_velocity`（相反次序经 RNG
   可观测）。分数三路钉＝模型自己加出的 `Bcd16` == `add_score(entry, 排定分)` == 机器
   两字节；`$52E5` 光标 entry 捕获、exit 硬断言（`$52EE` 内只被 AddShrapnel 写）。
   probe 配对升级：大槽集合从**门日志自己的 status≥3** 取（过格前落地让入场空槽变规则
   槽），几何断言钉「域测几何==机器测几何」，弹片窗口按**门时** `$76` 喂。★新事实：
   burst 数量是**排定值** `(rng_lo&$03)+$52D0[type]+(rng_hi&$01)`（外层恒跑满圈，放弃
   扫描 `JMP $525A` 照样烧 RNG）——P65b 反推的 129 是排定步数，真实落子 **117**、放弃
   扫描 **12**，excess 天然分不开这两个数，域内报告分开了（`frag_attempts`/`frags`）。
   容差机器整体退役：excess 反推、(L)(O)(F)(P)(Q) 五类、256×2 运动回放证人、分数 XOR
   窗、`burst_mediated` 臂。读数：阳性对照 `attempts=4 frags=4 gate_rewritten=4
   exit_cursor=0x04`；987654 双线 4005 调用全等零尾；8 种子 `hit_tails=18
   attempts=129 frags=117 ahead=38 self=1 behind=78 gate_rewritten==ahead==38
   machine=chute8+body7+flier1 predicted=16 silent=2`，每一次调用全板+RNG+分数+光标
   逐字节相等；P65a 对账 17=15+2 原样。钉死：`domain_screenfeed_tests` ×3（重写）。
   契约不变——不接线（屏仍由调用方喂，tick 维持 motion-only）。门禁：semantic --lib
   238 / domain lib 270 / 集成 3 / fmt 净 / clippy domain 0、semantic 22 全基线 /
   rustdoc domain 20、semantic 0 / check_generated OK。
   **P68 `$5EAC` 炮弹链命中尾出域写者域化**（P67 候选①/②的炮弹侧）：`ShellTails`
   （弹片池 + RNG + packed-BCD 分数 + **声音对 `$6CD5/$6CD6`** + `$52E5` 光标 + 报告）
   与 `update_shells_with_tails`（碰撞腿共享体 `shell_frame(..., Option<&mut
   ShellTails>, probe)`，collisions 版成薄包装）把四支尾的出域写者接进帧模型。
   ★三尾次序与弹片族 `$52EE` **相反 ⇒ 两族不可共用 tail helper**：para `$6059`
   = sound(3|4) → burst(kind 1|0，取 `para.x`/`old_y`，`y_bias=#$02`) →
   `status←$FF/0`（**无条件**，对比弹片 `$5517 beq` 的条件写）→ 仅 body 之后 `+2`；
   bomb `$6010→$6B1D` = `status←0` → burst kind3 取 **live** `x_lo+$03/x_hi/y`
   （碰撞判据 `$5FCF` 却用 `old_x_hi/old_y`——同帧两套坐标源各自都对）→ sound 6/0 →
   `+$19`；flier `$68E6→$68F8` = `status←0` → burst kind2 取 **`old_*` 镜像** +
   自身速度字节当 bias → sound 8/0 → `+5`；弹片侧 para 尾是 status/score 先于 burst
   （`$550C`/`$5522` 早于 `$553B`）——**同一家族在两链里次序相反**，而 `$5BBE EOR
   $42E4` 把 delta 低字节 XOR 进 `rng_lo`，次序在下一 burst 的碎片几何上立即可见。
   ★ROM 勘正：bomb 分数 `lda #$19` + `sed` ⇒ **BCD 十九点，不是旧备忘录的 +25**
   （测试钉 `0x0099 + $19 = 0x0118`）。★`frag_attempts` **不可**由 RNG excess 反解
   （`$5164` 无 CLC 的活进位链使每步是 `$CF7B` 或 `$CF7C`，excess 只能定界；首版
   固定步长反解的假精度断言已删）。`frags` 是写入次数、`frags_distinct()` 是去重
   槽位数（两次 burst 可砸同槽，机器 pool diff 看不见这种塌缩，故另存
   `frags_slot_bits` 并按去重口径核板）。探针格见证规则：`$5ECA` 擦除格（循环前）
   必须与探针格不相交，探针格只允许等于本弹 `$5F9B` 出射画格（循环后）——否则快照
   是该例程自己的输出而非其输入。声音对：弹片命中尾 `$5491`/`$5552` 从不写它；★P69 勘正——本段原文的
   「炮弹族独有」过头，全 ROM 写者普查共七处（三尾 `$6070`/`$6914`/`$6B22`、`fire_shell` `$5E74` 条件写
   `1/0`、伞兵砸地 `$4B50` 写 `7/0`、伞兵安全降落 `$4B6D` 写 `0/0`、播放器 `$6C5C` 自身），故它是全局状态，
   播放器每帧 `inc $6CD6` ⇒ 域无此字节＝每帧一个字节的缺口（P69 处理）。
   **P68a `$5EAC` 屏门自然可达性取证**（同批，`domain_shell_screenfeed_tests`）：
   8 种子 ×2 档 ×2000 帧合计 `probe_calls=662891 gate_lits=2353 para_ran=2353
   para_hits=258 bomb_ran=2095 bomb_hits=0 flier_ran=2095 flier_hits=118
   bomb_live_probes=0` ⇒ 自然对局 376 枚炮弹靠探针退役，para/flier 高频可达、
   **bomb 可达性为零**（亮门带活炸弹的探针一次都没有，是几何不可达而非样本不足）；
   恒等式 `para_ran ≡ gate_lits`、`bomb_ran ≡ gate_lits − para_hits`、
   `flier_ran ≡ bomb_ran − bomb_hits` 把 para→bomb→flier 首中即停钉成计数方程；
   ★seed 987654 在炮弹链不再是零命中线（弹片线 P65a 它是）：baseline
   `50443 探针/157 亮门 → 13 para + 8 flier`。阳性对照 ×4（para 先中 / para 空→bomb
   / bomb 空→flier / 亮门全空可分辨）。钉死：`domain_shell_tails_tests` ×8（四尾各一
   + 两弹同帧链（事件序、后写覆盖先写、BCD 累加）+ 满池放弃扫描与覆写 + 静默帧
   负对照「RNG/光标/池/分数/声音全不动」+ 同列双伞兵首槽短路）与
   `domain_shell_screenfeed_tests` ×7。契约不变——不接线（`clock.rs::tick` 维持
   motion-only `update_shells`，屏馈送属判据层）。门禁：semantic --lib 253
   （238+8+7）/ domain lib 270 / 集成 3 / fmt 净 / clippy 本批两新文件 0 警告
   （`domain_frame_head_tests` 19、`domain_turret_input_tests` 22 为 12-11 既有基线）
   / rustdoc domain 20、semantic 0 / check_generated OK。

5. **前端接入**：原生/WASM 渲染端口；兼容后端继续作为回归 oracle。

每阶段独立提交、独立门禁；任何阶段都不得修改 `sabotage-semantic` 的行为。

## 5-A. 独立运行验收台账（P103a 立账；证据=P99a–P102a 已入库测试）

验收口径（用户 2026-12 评估原文）：**Rust 领域实现能够脱离 Apple II 模拟器，
自主运行完整游戏，并通过持续、逐帧的机器行为对账。**本节只登记机器可判的
证据与其精确边界，不写意图。

### 已钉的四条腿

1. **结构依赖 = 零**（编译事实）。`sabotage-domain/Cargo.toml` 的
   `[dependencies]` 为空：领域 crate 链接不进去任何机器代码，"机器只活在
   测试里"不是纪律而是编译事实（P99a 记录）。
2. **长程上板对账**（骑乘半，机器真值逐帧）。
   - gate：`the_survival_bot_rides_through_a_restart`——0x8ACE/0x1234 两种子
     跨一个死亡边界，死亡→2 帧 park→转向→闩锁 ($FF,$34)→restart→生命 2 跑满
     800 帧，全程完整契约（策略+双读者+设备闩锁+页面逐字节+全字段+TextAxis）。
   - 账本：`the_survival_bot_rides_three_lives`——0x8ACE 三生命跨两个边界
     （死 2,426/7,729），touched 582,646 页字节。
   - 页写者普查账本（`--ignored`，8 行）：五种子骑到 game over + 两条单重启
     + 一条双重启（61/68 站点开火），**全部 unexplained=0**——HIRES 页的每个
     字节变化都被 68 个静态站点中的具名画手认领。
   - 文本尾轴（P106a）：`$0400-$07FF` 里 `$71A3` 行表覆盖不到的那 64 字节
     （`$0478+$80·band`，每条 128 字节带尾 8 字节）不再是无人看的角落。门测试
     `the_text_page_tail_is_residue_that_never_moves`：机器停在 attract 键循环时的
     尾部读数，与骑满 600 帧活局后的读数逐字节相同（599 个边界零漂移），
     且 63/64 字节确实带着 post-boot 残影（不是暗的，所以"没读"不等于"没状态"）。
     同一条轴挂在骑乘状态的每个断言边界上（`bot_ride_frame`、park 帧、restart 帧）
     与两条 board 骑乘循环里，因此 `the_survival_bot_rides_through_a_restart`、
     `the_board_ride_holds_through_the_whole_game`、
     `the_board_ride_holds_for_five_foreign_power_on_seeds` 与四生命账本
     `the_four_life_ride_replays_with_no_machine`（68,366 个边界、三个重启）
     全都在每次运行时重验这条不变量。域侧那 64 字节按模型选择保持暗
     （`TextPage::off_screen`），复放端从不携带——欠账问的是"这 64 字节是否携带
     每次运行的信息"，实测答案为零，故复放不携带它们不丢信息。
3. **无机器复放**（独立半，输入进、世界出、RAM 从不读）。
   `the_four_life_ride_replays_with_no_machine`：先上板骑四生命并录
   ①每帧 `Game::tick` 消费的设备输入 ②骑乘**自己断言过逐字节相等**的帧边界上
   的机器真值三轴——HIRES 页(8192B)、显示文本(960 格)、声音 4 字节
   (`$6CD5:$6CD6` 对、`$6CD7` mute 门、`$6429` 旋翼词)；然后一个**零步进机器**
   的 `Game`（与骑乘同一条纯域构造路 `domain_opening_seeded`）吃录好的输入复放，
   三轴逐帧同机器。生命重开**不是照抄步号**，是域快照自发升起 `restart_pending`
   后喂实测闩锁完成——没有机器它也知道死了。**P104a 起覆盖全部 5 个可骑种子；
   P105a 起每粒种子骑满四生命、复放满三次重启**（边界数：0x8ACE 12,542 ·
   0x1234 14,485 · 0x0001 11,348 · 0x291B 12,137 · 0xA5A5 17,854，
   合计 68,366；十五次死亡全实测入 floor，第三次重启的复放即 P105a 新增）。
   **P107a 起真值是整字节镜像，不是摘要**：`fnv1a64` 从这条路上删掉，每个真值
   边界携带完整 8,192 页字节与完整 960 格文本（声音本就是 4 字节直比），复放端
   逐字节比较，不匹配时报出第一个偏移地址（`0x2000+offset:recorded->replayed`）
   或第一个格（`row R column C`）。比较被拆成 `assert_page_truth`／
   `assert_text_truth`，见证测试 `the_byte_level_truth_comparison_bites` 翻一个
   字节必须被抓（页侧报 `0x3234:A5->5A`，文本侧报 `row 3 column 7`），未篡改的
   镜像必须通过——"逐字节"因此是可咬人的检查，不是一句措辞。
   覆盖口径由 `unrecorded <= 4` 钉住：除每种子 3 个离开 MAIN 的死亡帧（按设计
   不带真值）外，全部真值边界逐字节比较（12,539 / 14,482 / 11,345 / 12,134 /
   17,851，合计 **68,351**）。代价：账本 134.4s→**150.3s**，最长种子驻留约
   146 MB（17,851×8 KB），机器侧内存不是约束（实测 1 TB 可用）。
4. **完整帧差分的形状**（回答用户 §2 关口 4）。bot 骑乘每帧就是
   `Game::tick(input)` → 8192B 页面逐字节 → 全导出字段 → 960 格文本 →
   设备读数对闩锁——不存在"测试代码分别调用几个已验证函数"的旁路；
   画手覆盖面由普查账本回答（帧忘掉的例程和没跑过的例程在账本里分得开）。

### 定向扰动（P109a 立；关闭"声音门控未做定向扰动"那条欠账）

P69b–P70b 的布线带（`domain_sound_wiring_tests`）只报告自然玩**顺路**走到了哪条
分支，走不到就没人喊。本节的两个门测试反过来：每帧在 `$40B4` 把一个指定的
`[$6CD5, $6CD6]` 放进机器，要求 `$6C5C` 的每条分支与每处分支次序都被**强迫**到
下限以上，并在该帧上让四件东西互相咬合——手写转写（`want_pair`/`want_reads`/
`want_moved`，逐条从分支表 `$6C6A`/`$6C7E`/`$6C88`/`$6C8D` 抄来，不由模型算）、
模型的 `SoundTick`、机器 RAM 的出口对、机器 `$C030` 的读数。

- `every_branch_of_the_sound_player_is_forced_and_agrees_with_the_machine`：
  六个种子 × 1,500 帧 = 8,977 个比较帧、9,000 次 poke、8,854 次命中；十个具名目标
  命中 **236 / 238 / 232 / 224 / 1402 / 239 / 3285 / 398 / 1153 / 1447**，各自下限
  20 / 20 / 20 / 1 / 20 / 5 / 5 / 1 / 20 / 5；`wrong_pair = wrong_reads =
  wrong_moved = 0`，`model_pair_off = model_reads_off = model_want_off =
  model_shape_off = 0`。里面三种形状是自然玩**给不出**的：计数器字节 `$10`
  （`$6C90 AND #$0F` 只对越出 `$0F` 的字节可见，1,153 次）、非 `$FF` 的空闲字节
  `$80`/`$81`（证明 `$6C7E` 测的是 bit7 而不是字面 `$FF`）、以及在一行的最后一步
  上 re-arm（`[$80, $0F]` 门开时出口 `[FF, 00]`，响的却是 row9[`$0F`]，398 次）。
- `gate_never_moves_before_the_first_call`：扰动方法自己的牙齿。`$6CD7`/`$42D5`
  在 `$40B4 → $4138` 之间从不动（bomber-wave 带 3,000 次 poke、纯 tape 带 3,000
  次，`gate_moved = 0`，两处重算站点 `$413E` 与 `do_updates` 都在 call A 之后）；
  call A 之前碰得到这对字节的只有 `$4ABE` 的两条落地分支与 `$5DEA` 的上膛，且每次
  clobber 的**值**必须与本帧真目击到的写手对上（`clobber_unattributed = 0`）。
  两条带各证一半，谁也不是空转：bomber wave 在跑时 `$441C` 拒绝放伞，只有上膛动过
  手（58 次）；纯 tape 带上落地分支才动（para_free 3 / para_safe 8，另有上膛 76）。
- **只 poke 那一对字节，门一律等、不 poke**。`$6CD7` 与 `$42D5` 每帧被 `$69D6`／
  `$628A` 按世界记录重算，域侧同样重算，poke 它们等于只改一侧的过去——call B 的门
  会与世界对不上账，那是量具伪迹不是差分。所以每个目标只声明它需要的**诚实门态**
  （[`GateNeed`]），等不到就不开火：纯 tape 带上六个需要门的目标命中数恰为 0，
  这条前置条件本身因此是被验过的，不是摆设。
- 边界口径照旧：效果号 `$0A..=$7F` 一律不 poke（`$6CA6` 无范围检查，指针表只有十条，
  落点落在 erased-code 镜像里，是重建伪迹不是机器事实——`sound_tone` 同口径），
  `$5EAC` 命中尾与 `$81` 接触路由仍在 `tick` 之外（【P120a 勘正】此句的口径＝本条带用的
  **无页 `clock::tick`** 布线——没有页就没有探针，也就没有探针驱动的命中尾；带页的
  `tick_with_screen` 里 `$5EAC` 整条含命中尾与 `$5C12` 记分都在帧体内跑，P119a 的 11,779 个
  扰动边界零赦免正是那条布线量出来的），帧末不一致只由"本帧 `$5EAC`
  窗口里这对字节动过"或记录退役两条目击赦免，其余 `mm_visible = 0`。

### 明确没证（欠账清单，验收不得越过此行）

- 声音门控的定向扰动已由 P109a 关闭（见上节）；P118a 起**扬声器读数轴已在 bot 骑乘那条
  完整契约里**（`bot_ride_frame` 逐帧比 `bus.spkr` 增量与 `Game::frame_sound()`，复放侧
  `assert_spkr_truth` 逐边界闭，形状钉在 `SPEAKER_SHAPE`）；P119a 起**这套定向扰动本身也走
  那条完整契约**（`the_perturbed_pair_rides_the_full_frame_contract`：三命 12,142 帧、11,779
  个两侧同泊的边界、逐帧整帧差分、零豁免；牙齿
  `the_ride_notices_a_latch_the_model_parked_wrong`）——**本条欠账关闭**。剩下的不是接线而是
  **广度**：这条带只有 0x8ACE 一条轨迹一种策略，且需要活弹的四个分支在骑乘里只命中 6-7 次
  （同批目标在 P109a 的定向带里命中数百到数千次），下限只能钉在 4-5；【P124a 关掉"一条轨迹"
  那一半：命表与种子收进 `Band`，新增 `BAND_291B`，命名测试
  `a_second_trajectory_rides_the_perturbed_pair_too` 在同一套判据（`assert_band_census`）下骑
  11,737 帧／三命，11,374 个泊对边界中 6,015 帧末仍持有、5,356 被写手接管，十个目标的全套
  census 用**等号**钉住，并另有一条 `assert_ne!` 要求它不得与 0x8ACE 的 census 相同。两粒种子
  仍同一种策略；四个门序目标在两条轨迹上同样只命中 6-8 次，所以 4-5 那个下限不是 0x8ACE 的
  伪账，而是一条**还没被任何轨迹解决**的稀有度】【P125a 关掉"一种策略"那一半，并把这笔
  稀有**归因**：`Band` 多 `policy` 字段、`lives` 改切片（spray 每 ~650-1,400 帧一条命，两带各骑
  **8 条命**才与缺省同量级），命名测试 `a_worse_player_rides_the_same_two_worlds` 把两粒种子各
  再骑一遍 `BotPolicy::Spray`（8,014／8,091 帧，census 与 latch 形状各一枚等号）。**方向与
  "多骑一会儿"相反**：spray 在两个世界上都只够到 10 支里的 **3** 支，其余 7 支是硬零，且两个
  世界的零支完全一致。够到的 3 支恰是门控只要求"这一对是闲的"那三支（4,228/4,273、702/709、
  2,111/2,136），丢掉的 7 支恰是要求 `$6CD7 != 0`（活弹）或 `$42D5 != 0`（活飞艇）的那七支
  ——它们在缺省两带上是 7/6/6/7（0x291B 为 7/7/7/8）、347/163、41/21、46/45，在 spray 下全部
  归零。于是挂在"下限只能钉在 4-5"上的那批低频支不是种子运气、也不是门序偶然，而是**进度门**：
  第三种种子与第三种玩法都强迫不了它们，能强迫的接缝仍是 P109a 那条带的 bomber-phase poke
  （同批目标数百到数千次）。判据钉成**对照表**：逐目标 `spray 命中 > 0 ⟺ need ∈ {Quiet,
  BothShut}`（两世界各一次），反向另断言 spray 够到的支缺省两带也都够到。★另一枚读数属于
  锁存器：四带"泊对帧末仍存活"份额 49.7%／52.8%（缺省）对 48.9%／48.8%（spray），跨玩法只差
  40 个千分点（断言 ≤60），所以"约一半泊对活过玩家整整一帧"说的是那对字节的三个写手而不是
  玩家；P119a 那三个只活在散文里的数字（11,779／5,861／5,915）本批落成第一枚等号
  `SHAPE_8ACE_P119A`】【P126a 把这七支**骑开**了，用的不是第四个样本而是换一个杠杆：
  `Band::phase` 在每个边界把飞艇相位字节 `$42DA` 同时递给两边（机器侧 `m.poke`，域侧新接缝
  `Game::park_bomber_phase`——该字节在帧体内只有 `$4118-$411D` 一个写手、`$40C9` 一个清手，
  **没有逐帧 DEC**，所以泊上去仍归游戏自己收回），两条门字节照旧由 `$6A12`／`$62B7` 自己填。
  两条接缝证人都不带机器：泊相位只动 `bomber_mode` 一个字段、页面一字不动
  （`parking_the_bomber_phase_moves_exactly_one_field`）；泊住的那一路第 29 帧有活飞艇、第 50
  帧有下落炸弹、峰值 3／2、第 283 帧被自己的波打死，对照会话到同一帧仍 0／0 且活着
  （`a_parked_phase_lets_the_game_open_both_gates_itself`；对照那一半是结构性的——
  `update_bomb_drop` 见 `bomber_mode == 0` 立刻 return）。带本身：0x8ACE 5,563 帧／8 命、
  4,582 个边界递相位、**3,842 个边界在有飞艇或有炸弹时比了整页**（活飞艇 3,828，峰值 4；
  炸弹 947，峰值 2），十条支路**全开** 96/96/97/93/454/70/2,315/290/514/565；0x291B 同形
  4,427 帧／8 命／2,814 个忙页边界／77/77/77/76/386/61/1,647/207/398/448。门序四支从 6-8 次
  变成 93-97 次，`the-re-arm-sounds-row-9` 347→2,315，`a-re-arm-on-the-last-step` 41→290
  ——**这是本台账第一次有一帧不落地把活飞艇波带过整页轴**。★同时改口一处：P125a 那句"泊对
  帧末存活份额与玩家无关（48.8%-52.8%）"现在分两层——波一开份额掉到 25.0%／26.5%，因为是
  游戏自己的写手接管得勤了一倍，判据落成静默四带 ≥450‰、波两带 ≤300‰ 两条断言
  （`the_bomber_phase_opens_the_branches_no_bot_reaches`）。】；
- 生命内文本中途改写（P83a 立的口径）【P120a 关闭】：先量清这条欠账到底剩多少肉。
  `TextAxis::boundary` 一直是**双边**的——只要会话挂着打印件，就拿域自己的 960 格与机器
  逐格比；唯一退化形状是"会话无页、只能比机器与上一边界相同"（`Game::new` 中途收养才会
  这样），而账本骑乘自己开第一帧，所以那条退化路径**从没在账本里走过**：现在这是读数
  不是推理——`TextAxis` 的 `pageless` 五粒种子全 0，双边边界数钉在 `TEXT_PREDICTED_SHAPE`
  （12,545/14,488/11,351/12,140/17,857＝**68,381**）。域侧法则同批落在
  `lifecycle_tests::the_printout_is_authored_once_and_replaced_once_per_death`：board-free 六命
  6,000 个边界无页 0 个，打印件替换 4 次＝六次死亡里换掉分数对的那 4 次，另 2 次重打的
  字节与页上已有的一模一样（【P84a】"重启打印活分数"的同一条推论在域侧读到）。牙齿
  `the_text_axis_names_the_cell_the_board_moved`：真骑 120 帧后翻一位 `$1415`，文本轴当帧红、
  红在预测那一支、消息点名 `row 3 column 7` 与两侧字节，放回后同一条边界重新静闭。
  **剩下的不是建模缺口**：机器在一个生命里写 `$0400-$07FF` 中间格的写手仍是普查 0 个
  （P83a），没有第三条规则可建；当时还欠的**录像瘦身**【P123a 关闭】——复放记录逐边界携带的
  960 格文本真值已退场：`FrameTruth` 不再向记录接缝交出文本格（骑乘侧仍逐帧比全部 960 格），
  `ReplayFrame` 删掉该字段，复放侧的文本判据改成**由会话自己的 `printout` 声明推导**
  （`assert_text_claim`，依据【P90a】"`printout: Some(pair)` ⇒ 页面恰是 `print_title(pair)`"）；
  命名测试 `the_replay_stream_carries_no_machine_text_truth` 逐字段清点流的载荷（每真值边界
  页面 8,192／声音 4／speaker 8／**文本 0**），牙齿是翻一位点名 `row 3 column 7` 与
  **声明缺失即拒**（后者是"携带记录文本"这条形状永远表达不出来的状态）；

### 判定

"去掉运行时对 Apple II 模拟器的依赖"已从主张变成**有机器对账的已测行为**
（第 1、3 条合取）；剩余缺口全部是覆盖广度与接入面，不是形状缺陷，且这两条接入面
已经收掉：声音轴与其定向扰动自 P118a/P119a 起就在 bot 骑乘那条完整契约里，文本轴的
双边形状自 P120a 起是**计数**而不是推论（`pageless` 全 0、双边 68,381 钉在
`TEXT_PREDICTED_SHAPE`）。今天点名的欠账因此是这三条：**广度**（复放 5 种子 × **2 条策略**四命（P121a 起 `Cadenced` 与 `Spray`
同骑一份逐字节契约并各自钉形状）、扰动带 **2 条轨迹 × 2 种玩法**四带（P124a 起 `the_perturbed_pair_rides_the_full_frame_contract` 与 `a_second_trajectory_rides_the_perturbed_pair_too` 分骑 0x8ACE／0x291B，P125a 起再加 `a_worse_player_rides_the_same_two_worlds` 把这两粒种子各骑一遍 `Spray`，四带各把整套 census 与 latch 形状钉成等号）——策略与种子两维都已开，且那批低频支已**归因**为进度门（spray 两带各只覆盖 3/10，其余 7 支要活弹或活飞艇在场）；【P126a 已把它们逼出来——扰动带另开**相位**这一维（`Band::phase` 每边界把 `$42DA` 递给两边，域侧接缝 `Game::park_bomber_phase`），两条相位带各 8 命把十条支路全开、并在 3,842／2,814 个"有飞艇或有炸弹"的边界上比完整页】，于是这条欠账剩下的**不再是那七支**，而是"波要由玩家打出来、不是由测试递出来"：域自己那条写 `$42DA` 的 `$4118-$411D` 路径至今没被任何骑乘走到。【P127a 勘正：**这半句作废**，它和同批那句"第一次把活飞艇波带过整页轴"都被**本台账自己的读数**证伪——静局带（一条 poke 都没有）自己就挣到波：`$42DA != 0` 的边界 **663／432**（0x8ACE／0x291B），峰值恰好 **`$64`**，也就是 `$4118-$411D` 存进去的那个值，且跑的是同一套逐帧契约（整页、文本、`$C030`、全部导出字段含 `bomber_mode`）；同一批静局带已经在"有飞艇或有炸弹"的状态下比完整页 **502／279** 次。两条形状现以等号钉死（`QUIET_WAVE_8ACE`／`QUIET_WAVE_291B`）。于是相位杠杆的卖相要改：它买到的是**浓度**而非入场券——忙页份额 41‰→690‰、23‰→635‰（4.13%→69.06%、2.38%→63.57%），断言只从已钉常量算。这条欠账本身**不关闭**，但说法要换准：玩家**能碰到**波（静局约 4% 的边界），没有任何一条波是他**推进到收尾**的——相位带每边界重递，波仍永不自然收尾】、【P128a 把这半句量到更硬：两条静局带 **23,879** 个从未被 poke 的边界里 `$42DA` **没有一次下降沿**——它是一次性 latch（上升沿 1 次／自解 0 次／最长游程＝全部门面 663 与 432，且整段在同一条命内，之后两条命再无非零）。于是"收尾"目前不是玩家还没做到的事，而是这条字节在无人干预的世界里根本没有下沿；闭掉它的最便宜一步是一条**只递一次**相位的带（递完撒手，看游戏是否自己收尾、latch 能否重新武装】、【P129a 把"收尾"从疑案变成有一条因果、且带出一条覆盖边界：释放门是 `$40BF/$40C9`——`$42DA != 0` 且这一波的下落预算 `$42DB` 花光；量到静局的 latch 起在第 **7,066**／4,637 帧（第二条命末尾，663 帧正好挂到死点），预算**武装 4、游程内最低 2／1、归零 0 次**，所以复位从未被**允许**过：不是复位路坏，是玩家死得比预算花光快（一波要 4 次下落，这两条命各花掉 2／3 次）。★另一条更值钱：`$42E0` 难度只由 `$40DD` 抬起，而 `$40DD` 只能从 `$40C9` 落进来——四条带（静局两条＋递相位两条，合计 **33,869** 个边界）上难度**恒为 0**，即复位链在本台账骑过的任何一条带上都没跑过，连"每边界重递相位、预算从未武装"的强制带也没跑到；于是 P128a 那句不是采样假象（掉下去的影子在任何地方都不存在），而本文件所有钉死的 census／latch 形状／波份额从此明确标注为**难度 0 的形状**。下一步要闭合的是"让门被允许一次"：一条活得久到花掉 4 次下落的命，或一条把 `$42DB` 压低的带（后者要新域接缝）】、【P131a 把这句归因问到底，并把候选顺序改了：帧头在预算**之前**先读延时 `$42D9`，所以"预算拦的"得先证延时没拦。四条带无条件读满两个门输入——**延时清白**（空延时 98.5%-99.8%），`$42DB` 在这 **33,869** 个边界上**一次都没为 0**，复位合取（延时 0 且预算 0 且相位非 0）从未成立。★武装这个字节的**不是难度**：18 次跨命（2+2+7+7）新命开头都是 **52＝`$34`**，那是重启尾巴把**最后一次 read_paddle 的结果**写进 `$42DB`（`$34` 恰为 `read_paddle_value(0)`，即模拟器手柄线首次采样即"已放电"时的归一化读数），与难度无关；带难度系数的 `(难度+1)*4` 要等下一次波翻转才写回来（P129a 的 `budget_at_latch: 4` 就是它）。所以"让门被允许一次"该先走**直接压低 `$42DB` 的新域接缝**（照 `park_bomber_phase` 的两条证人纪律），"让玩家活得久一点"面对的是 52／4 两段式预算；★另立一条诚实账：**52 是本模拟器输入模型的读数，没有与真机对过**】、【P132a 把这条欠账里"收尾"那半句从疑案变成有机器证人的事件：新接缝 `Game::park_bomb_drop_budget` 把 `$42DB` 递空（只递到难度还是 0 为止），第 122 帧板子**自己**清 `$42DA`、自己抬 `$42E0`→1、同帧把门限加载成 `$440D[1]`/`$4413[1]`，`$40C9`→`$40DD` 整条路逐字节进 `diff_fields`；★但这条欠账**不关闭**——下沿是被递出来的，不是玩家打出来的，而且复位把 wave 归零之后≈4,608 帧内波回不来，这条命里再无飞艇交通；难度 2..5 与表的后四枚 entry 仍无人证】、【P133a 把这句**关掉一半**：杠杆换成 `BudgetLever::EmptyUntilCeiling`（一直递空预算到难度天花板）后，两条板带各 2 命里难度真的一路走到 5，**两张门限表六枚 entry（0..5）全部被机器加载过**（(80,64)…(254,254)，每边界逐字节比过），且**阶梯几何与种子无关**——每级恰好 101 个边界、难度 1..4 各 202 个边界、两粒种子的首现边界 0/122/223/324/425/526 完全相同；★P131a 那条“允许复位⇒难度抬起”的律第一次被行使（10 个门对 10 次上升）；★剩下的不再是“表的后四枚”，而是**天花板上的复位在板上仍未被允许**（板带到顶即撒手；`$40D9` 那 492 次拦截目前只有**纯域** 50,000 帧的读数），另有一条新读数进呆账：**难度 5 的门限 254/254 世界里 Cadenced bot 20,000 帧不死**】）、**接入面少了一条，但多了一条**（P134a）：重启那对 `$40DD` 寄存器不再是调用方递给域的东西——`Game::restart_after_death` 自己导出（`restart_late_entry`），板侧 `cross_the_boundary` 改成拿机器寄存器**核对**推导值，故每一条带的每次跨命都是它的证人；剩下的接入面缺口是**可玩层本身**（`sabotage_domain` 在 `crates/frontends/**` 里 0 次）与一条新形状欠账：**`paddle_prev` 的两次校准读数只在静止手柄下与板子对过**，非静止语料为零，顺序写反这类错在这里不可见】、**录制件能钉住什么，本批量过一次**（P135a）：删掉 standalone replay 里最后那枚抄来的 `$40DD` latch 之后，把两半各插错一次重放同一条带——**页面轴 979 个整页边界一个字节都不动**，两半都只被**末尾**那次 `diff_fields` 拦下（X→`difficulty`＋两张门限表 entry，A→`bomb_drop_counter`），且这条末尾比对是“无机器”这句话唯一真正在钉那对字节的轴；适用域已钉成 `PICTURE_BOUNDARIES_AFTER_RESTART = 40`（重启落在带尾），**换带形重问**与**要不要把逐边界状态录进工件**是这一批留下的两个开放项】、**API 上收寄存器的那两处都关了**（P136a）：开局与重启现在都由域自己导出 latch（`Game::opening_after_keyloop`／`Game::restart_after_death`），纯域台账的出生点（`domain_opening`/`domain_opening_seeded`/`cold_open`）已整体翻到导出路，`LATE_AT_OPENING` 降级成钉子、板侧开局改成核对推导值；同批红出一条时机律——`attract` 快照的 `paddle_prev` 还是 `[0,0]`，故 latch 不可从起始状态读（读出来即 P132a 的空预算开局＝难度 1），并已用 `paddle_counts=[0,$40]` 在**域内**钉住“尾巴取第二次校准读数”，**剩的是机器侧那一半**：所有带板开局仍是静止手柄，`$C064` 计数能否离开 0 尚未量过】——**机器侧那一半 P137a 已关**（八条非静止手柄带，`domain_paddle_band_tests`）：端口号在 `$4225` 走 0→1、port 0 打到 150 计数而 `$40DD` 的 A 仍是 `$34`、port 1 一动 A 跟到 `$04`；`read_paddle_value` 在 25/75/150/225/255 五个非 0 计数上与板子自己的移位/减法/钳位逐字节相等；板子把同一枚字节存进 `$42DB`，域被递上板子自测的两个计数后 `bomb_drop_counter` 与板侧逐带相等。同一批把这笔呆账**换成**两条新的：这条带上画面仍看不见（开局整页在整段手柄行程上一字不动），而每帧 turret-input 那条静止口径与第一个帧体的**第三次**读数仍未被板子审过】——**第三个读数与开局那一帧 P138a 已审**：帧体那第三次打的是 port 1、计数与校准那次相同（这台模拟器无抖动），把"校准那一对＋帧体那一个"递进 `Game::opening_after_keyloop` 之后五带（含 port 0 打满）`diff_fields` 全空且整页逐字节相同（＝`RestartInput::paddle_counts`／`GunInput::paddle_count` 这条输入接缝就是机器自己的接缝）；剩下的换成**多帧那一半**：`$42DF` 在开局帧恒 0、要 port 跨帧变化才武装，抬起之后 `desired_gun_angle`/`current_gun_angle` 的每帧 4 格转速与"两帧差值门"仍未与域逐字段对过】——**多帧那一半 P139a 已对**（`domain_paddle_band_tests::the_gun_chases_a_paddle_that_moves_between_frames`：四带×五帧 20 个边界逐字段＋整页重合）：转向律的**两条臂**首次都有板子证人（不移动时 `$42DE` 每帧翻转、武装 `$42DF` 后粘在 1），`$42DF` 的抬起时机＝"读数与 `paddle_prev` 不同的第一帧"，`current_gun_angle` 每帧 4 格并在目标越过时反向；且这批**画面有牙**（held 与 dropped 末帧整页差 15 个字节位置＝`HELD_VS_DROPPED_PAGE_BYTES`），所以"画面看不见"从此明确是**距离**的性质而非画面轴的性质。剩下的换成 (a) 更长更硬的转向语料——与**死亡／重启／波次推进**交叉（重启重置标志与炮角，转速与 reset 的先后未定序）并再骑一趟**融合层开着**的带；(b) 手柄按钮与键盘这两根仍全为静止的轴】——**差值门的宽度与"惯性那一臂不写字节"P140a 已钉**（`the_dead_band_is_exactly_one_pixel_wide`：五带×八帧 40 个边界逐字段＋整页）：死带＝**±1 像素且两侧对称**（`$17→$16/$18` 全程惯性、`$17→$15/$19` 立刻武装），creep 带 150→152→156 在第 6 帧抬起 ⇒ **惯性那一臂不写 `paddle_prev[1]`**（若写了，那一步只剩 −1，永远抬不起来）；画面轴另补两枚形状钉（两条死带末帧整页相同＝0 字节、两条武装带末帧整页相同＝0 字节 ⇒ **画面只按 `$42E2` 画，从不看 `$42E1`**）。剩下的换成 (a) **收敛落位那一步**（4 格是上界，剩 2/3 时直接落位；以及武装后 `$42DE` 的翻转永不恢复——两点目前只在探针里见过）、(b) 死带宽度只在 `$17` 这一个锚点两侧量过，(c) 上面 (a)(b) 两条旧项不变，其中 (a) 那半句 P141a 已关】——**每帧 4 格是上界、落位走余数 P141a 已钉**（`the_gun_lands_on_the_target_instead_of_stepping_past_it`：两带×十五帧 30 个边界逐字段＋整页）：`$04→$2A` 是八个 +4 加**一个 +2**，中途换目标则**一步 +3 正好落位**；两条 `assert_ne!(current+4, desired)` 说明盲走 4 格会**越过**手柄要的那一格；坐定之后 6–7 帧 `paddle_num` 仍为 1 ⇒"sel 门住翻转"第一次由一支**坐定的炮**在板子上证；末帧两支炮管差十二格 ⇒ 整页差 20 字节（`LANDED_VS_FLIPPED_PAGE_BYTES`）。剩下的换成 (i) 移动语料**跨死亡／跨命**（重启重置 `$42DF` 与两枚炮角，转速与 reset 同帧的先后未定序——转向这条线剩下的主要缺口）、(ii) **负余数**收尾（−1/−2/−3；完整 −4 步 P139a 已见）与 `$04`/`$34` 端点钳位处的落位、(iii)(iv) 上面 (b)(c) 两条旧项，其中 (i) 那半句 P142a 已关】——**移动语料跨死亡／跨命 P142a 已钉**（`the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun`：一条命 720 帧＋park 两趟＋重启帧＋新命 10 帧＝**734 个边界**逐字段＋整页）：死亡那一帧板上是**武装且正在转速**（`sel=1`、`desired=$17`、`current=$23`），`$40DD` 的 `A` 成了 `$2A`＝`read_paddle_value(75)` 而不是 park 带的 `$34`（P137a 的次序律不动，数值口径换掉）；`restart_after_death` 把 `sel`／两枚炮角／`paddle_num` 擦回静止位**并按尾巴重写 `paddle_prev[1]`**（`$17`→`$2A`，牙＝这条 `assert_ne!`），于是"武装之后 `$42DE` 永不解锁"限定为**同一条命之内**——新命第一帧又读 port 0（上一次是第 3 帧）；重启帧的"不打炮"与开局帧同一条理由（帧体读到的正是尾巴刚存的那枚，`$2A ≠ $34` 说明手柄确实动过）；`restart_after_death` 零规则改动。剩下的换成 (i′) **负余数**收尾（−1/−2/−3；新命里走了三次完整 −4 步但末帧仍差 6 格）与 `$04`/`$34` 端点钳位处的落位、(ii′) **第二次死亡**与 game over／波次推进的交叉、(iii′) 这条带的画面轴只比过"与板子相同"、**没量过反事实**（P135a 那个开放项照旧）、(iv′)(v′) 上面 (iii)(iv) 两条旧项不变，其中 (i′) 那半句 P143a 已关】——**落位的余数带符号、两枚端点字节是停点 P143a 已钉**（`the_gun_lands_on_the_remainder_going_down_and_on_both_clamps`：两条三十六帧带＝**72 个边界**逐字段＋整页）：`$34→$31`＝**−3**、`$2D→$2C`＝**−1**、`$30→$2E`＝**−2**（每枚各配 `current−4 ≠ desired` 与 `current+4 ≠ desired` 两条 `assert_ne!`），另有 `$2C→$2F`＝`+3`；`$33→$34`＝**`+1`**、`$06→$04`＝**`−2`** ⇒ `desired`/`current` 的两枚端点字节从此是**停点**（盲走四格会落到 `$37`/`$02` 这两枚手柄表达不出的字节上），且 72 帧里 `current` 从未离开 `[$04,$34]`；末帧两枚钳位炮角整页差 **19** 字节（`CLAMP_VS_CLAMP_PAGE_BYTES`＝形状钉、不是尺子：P141a 十二格差是 20）。剩下的换成 (i″) **端点附近**的死带宽度（±1 的对称性至今只在 `$17` 一个锚点两侧量过，也就是旧 (iii) 那条的具体化；P143a 已给出可行的摆位法——目标与存量差 ≥2、与炮角差 1，先甩远再中途钉回）、(ii″) **第二次死亡**与 game over／波次推进的交叉、(iii″) 画面轴**反事实**（P135a 那个开放项）、(iv″) 键盘与 `$C061`/`$C062` 那根静止的轴】——**每帧那个计数不再从板子上读 P144a 已关**（`read_paddle_count_in_window`：`window / 11` 饱和到 `$FF`，`11` 是 `$4220-$4224` 的指令形状，于是 `2756 / 11 = 250.5` 解释了台账里那句 ≈250；`domain_paddle_band_tests::the_paddle_count_the_frame_loop_needs_no_longer_comes_from_the_board` 把一条二十帧带在**融合层全开、一次都没读 CPU** 的条件下骑完 20 个边界，五列逐字节等于 P141a 量出的列、导出的 150/75 正是 `$4225` 量出的那两枚，两条 `assert_ne!` 说明导出跟的是 `$42DE` 那台多路器而不是被搬的那根 port）：于是 `$4212` 两半都在域里（时序＝这条除法，归一化＝`read_paddle_value`），剩下的换成 (i‴)–(iv‴)＝上面 (i″)–(iv″) 四条原样，另加一条 (v‴)：这条除法的两个前提仍未上板——`PADDLE_SCALE` 是这台模拟器的单稳模型，而天花板是**饱和**、真 6502 的 `INY` 会**回绕**成 0】——**死带在两根钳位上也只有 1 像素 P145a 已关**（`the_dead_band_is_still_one_pixel_wide_at_both_clamps`：六条带×十帧＝**60 个边界**逐字段＋整页，**一次都没拆弹**——锚点这样拿到：重启尾巴跑的时候 port 1 停在哪儿 `paddle_prev[1]` 就是哪儿（park ⇒ `$34`、count 224 ⇒ `$04`），于是端点不必 poke 内存就当得上锚）：`±1` 十帧不武装也不写 `paddle_prev`（两枚 `assert_ne!` 防小位移那一臂偷存），`±2` 在循环真的读 port 1 的第一帧武装 ⇒ 宽度在行程**两端**各夹一次，上面 (i‴) 那条从此关闭。另两条新读数一条关于规则、一条关于画面：**钳位字节只能从里面走上去**（武装到 `$05` 之后往 `$04` 与往 `$06` 都死；`$35`/`$03` 手柄表达不出，所以「端点外侧多宽」是个不可问的问题），以及**武装与落位可以同帧**（`$04→$06` 走 `+2`、`$04→$05` 走 `+1`——此前所有余数落位都发生在炮已经在转的中途）。画面轴留下一条要写进纪律的：炮停在 `$05` 时整页与停在 `$04` **逐字节相同**（`CLAMP_DEAD_VS_PARKED_PAGE_BYTES`），挪到 `$06` 才露 7 个位置（`CLAMP_ARMED_BOTTOM_PAGE_BYTES`）⇒ 画法的量化步长恰好与死带同宽是**巧合**，「整页相同」从此要写清是哪一轴的性质。剩下的换成 (i⁗)–(v⁗)：(i⁗) 顶钳位那一侧的**画面向**（本批两条死带里炮根本没动，「`$33` 的炮与 `$34` 的炮整页差几字节」仍没量）、(ii⁗)–(v⁗)＝上面 (ii‴)–(v‴) 四条原样】——**顶钳位那一侧的画面向 P146a 已关**（`the_page_cannot_tell_the_top_clamp_byte_from_one_unit_below`：四条二十帧带＝**80 个边界**逐字段＋整页，仍一次都没拆弹；对照那条整条按住锚、炮留在 `$04`）：炮停在 `$34` 与停在 `$33` 整页差 **0** 个字节位置，停在 `$32` 露 **8**（`$33` vs `$32` 同为 8 ⇒ 是**每 1 格看不见**，不是那一格特殊），与对照差 **17** ⇒ 画法的角度量化步长在**两端都是 1 格**（底侧 P145a：1 格 0／2 格 7；顶侧：1 格 0／2 格 8），于是「整页相同」只能当形状钉、**任何一格的断言必须由 `diff_fields` 承担**；同批并排读到三种余数（三条带前 15 帧 `cur` 逐字节相同、第 15 帧分别 `+4`/`+3`/`+2`，牙＝精确那条 `cur[14]+4 == des[15]` 而另两条不等）。剩下的换成：上面 (ii⁗)–(v⁗) 四条原样，另加一条 (vi⁗) 画法的步长只在**两端各量了一对**（`$34`/`$33` 与 `$04`/`$05`），中段（例如 `$17`/`$18`）没扫 ⇒「每 1 格都看不见」目前仍是推测】——**仪表从来不是承重的（P147a）**（`a_whole_life_rides_on_derived_counts_alone`：P142a 那条 734 边界整命语料在**融合层全开、零个 `$4225` 停点、port 由域自己的 `paddle_num` 选**的条件下重骑一遍，全程 `diff_fields` 空＋整页逐字节相同，而 P142a 在 `$4225` 上量到的每一对 `(port, count)`——尾巴 `[(0,0),(1,75)]`、重启帧 `(1,75)`、死亡帧 `(1,150)`、新命十对，连原来硬写的开局 `[0,150]`——都由派生对逐字节复现；唯一剩下的那次 CPU 读（`$40DD` 的 `X`/`A`）在断言前一行先由 `read_paddle_value(派生计数)` 预测 ⇒ 它是证人不是输入源）：于是这条轴的 `port 位置 → 总线窗口 → 计数 → 归一化角 → 移动闸门` 五段第一次在**一条完整命**的尺度上全在域内，机器只被要求报状态与画面。剩下的换成：上面 (ii⁗)–(vi⁗) 五条原样（本批一条也没关掉），另加一条 (vii⁗) 这条「去仪表骑法」只骑过**一套 port 计划、一粒种子、一条死法**，且**残差未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）】——**第二次死亡 P148a 已见，(ii⁗) 的这半句关闭**（`a_second_death_and_the_third_life_also_run_on_derived_counts`：`steer_zigzag_port` 的帧号跨过第一次重启继续数 ⇒ 第二条命被同一套计划接着摆，第 **1737** 帧（1,017 帧之后）同样 `sel=1` 武装且正在转地死（`desired=$0A`／`current=$1F`，与第一次的 `$17`/`$23` 是两种死相，两条 `assert_ne!` 挡住"把第一次印两遍"）；两次重启**不可区分**——派生尾巴 `[(0,0),(1,75)]`、锁存 `(FF,2A)`、重启后 `($0,$04,$04,$0,[$34,$2A])` 全部相同，而第三条命的前十列逐字节等于 P142a 为第二条命量到的那十列；**1,754 个边界**＝本台账最宽，四条 park 全部停在 `KEYLOOP` ⇒ **花掉两条命还没有 game over**）：剩下的换成 (ii⁗) 的**另一半**——game over 那一屏与波次推进（结束一局要几条命仍无机器读数；这批 1,754 个边界上 `$42E0` 难度与分数恒 0，正是它没被走到的反面证据）、(iii⁗)–(vi⁗) 三条原样，(vii⁗) 收窄成「仍是一粒种子、一套 port 计划，且残差未减」——**「键盘与 `$C061`/`$C062` 那根静止的轴」P149a 关闭一半**（`firing_the_button_buys_the_gun_four_hundred_and_eighty_more_frames`：P147a 那套派生计数骑法从第 20 帧起每 4 帧按一次两根按钮，**1,201 个边界**每帧 `diff_fields` 全空＋整页 8,192 字节相同；防抖 `$42D8` 在边界上走 `10,11,12,0`——一帧最多三次轮询、每次只烧一格，所以每四次按压有一次整帧被吞掉，被看见的按 find loop 唤醒第一枚空闲记录；第 91 帧玩家自己的弹壳落下一架飞艇（census 3→2、12 枚破片、音效 8、分数 `0→5`＝`ShellTailKind::Flier` 增量），下一帧付掉这一发自己的一分；对照组同一粒种子同一套计划、按钮静止 ⇒ 第 **720** 帧死，按键 ⇒ 第 **1,200** 帧死、现场五枚逐字节相同）：剩下的换成**只剩键盘 `$C000`** 那一半（`device_readings` 形状 assert 未拆）；**其中"按压节奏仍出自测试而非玩家模型"这一半 P150a 关闭**（`a_rule_over_the_guns_own_state_pulls_the_trigger`：把"这一帧按不按"交给一条只读**上一帧边界域快照**（`paddle_sel_flag` 与 active 的 `shells` 枚数）的规则——"弹壳全落场才按"让节奏自己变成每 21 帧一发＝那颗弹壳的飞行时间、同时只活一枚、29 发，却**第 704 帧**就死（比静止对照 720 早 16 帧、现场仍是那五枚字节）；"武装就一直按住"把 1,336 帧全按住仍只出 284 发、间隔只有 `4/5/8` ⇒ P149a 的每 4 帧是 `$42D8` 的天花板，这条活到 1,340 帧且死在**另一个现场**；两条合计 **2,046 个边界**全空＋整页相同）：剩下的换成**这条规则仍住在测试里**（域里没有 `PlayerPolicy`，前端跑不起"玩家"）与规则只读两枚状态、不读页面；**"这些整命语料为什么会死"P151a 关闭**（`the_death_the_rides_keep_landing_on_is_one_saboteur_arrival_plus_ninety_nine_frames`：静止／按住／空膛三条都是 `death == 引爆帧 + 99`（621／1,241／605 ⇒ 720／1,340／704），`$41E8` 在引爆边界恒 `$63`（装 `$64` 后同一帧就被尾巴 DEC），写 `$FF` 的是**走到炮界列的破坏者**（side 1 ⇒ 列 16，当场抓住）而不是撞击——当帧 flier/para/bomb 全 0，而那 14 枚破片前一帧还是 0 枚、是爆炸自己放的，这条同时也排除了 `$6A6D` 炸弹命中腿）：★P152a 已把这条答了一半：**打谁**由模型自己说了（手读上一帧边界的实体记录，`SHELL_DELTA_TABLE` 当单位扇面用，只换手 ⇒ 空膛 704→1,282、按住 1,340→2,033，按住律打下 12 个伞兵），剩下的换成**把这条律搬进域（`PlayerPolicy`）与把它的滞后削掉**——只有 49.8% 的瞄准边界落在要的角度上、最差差 40 格，而这段滞后正是 2,033 与那条线之间那段路的价钱——门槛是**同一条命不中断地活过 ~4,665 帧**（`$40F0` 一步 768 帧 × 六步到 `$4113` 波次翻转，加每步的 `delay ← 6`；延迟帧不计数），不是累计帧数：【P109a】8,000 帧跨死骑法与【P131a】33,869 个边界两次都量到 `$42DA` 从不离开 0，因为一死计数器就跟着重启清掉】、**`spkr_toggles` 的逐笔时序轴**（读数总量已闭〔P118a〕、**逐腿归属与步内周期形状已闭**〔P122a：全帧只有 `$6C5C` 与 `$427A` 两个 strobe 入口、转子环的 11 周期印记与 `make_sounds` 的阶梯跨度互不重叠、A 与 B 的跨度可在同一帧不同〕，剩下的只是**一次调用内部九笔之间**的顺序未闭）、
**录像瘦身**【P123a 关闭：复放流的文本载荷按字段清点归零（`StreamPayload.text == 0`），页面真值 8,192 字节/边界原样未减，文本轴改为由会话自身声明推导并带两条牙齿】——今天还点名的欠账因此只剩前两条，每一条
都在上面登记为可关的欠账，关闭条件是一条命名测试。本台账每批增改须同步 HANDOFF 与 commit 正文，引用测试用函数名，
不用日期不用形容词。

## 6. 风险

| 风险 | 说明 | 缓解 |
|---|---|---|
| 双实现漂移 | 领域模型与兼容后端各自演化 | 以语义后端为 oracle，CI 跑状态对拍 |
| 过度抽象 | 为单游戏设计通用 ECS/运行时 | 只建 `sabotage-domain`，不建通用引擎 |
| 丢失机器证据 | 领域模型“更好玩”但不再等价 | 兼容路径永久保留，golden 不降级 |
| 周期语义 | 领域 tick 与原程序帧/周期不同 | 明确固定步长映射，逐帧对拍而非逐周期 |

## 7. 建议

短期：D1/D2/D3 已完成；D4 全片落地——flier 更新、炸弹运动、伞兵运动 +
landing、弹片生成/更新、炮弹运动、破坏者行走、伞兵/炸弹投放闸门、造机闸门
十一片，加炸弹起爆尾（`$81` per-slot 输入契约）、炮塔转动与输入端口、炮
timer 尾、帧头、重启/late-entry；分数路径无需新片（P38）。P40 落地整帧
集成差分（tick vs run_frame 同 seed 受控场景 600 帧全字段严格相等 +
 `$6429` 转子字 ×4 回写修复）。P41 落地事件ful 分歧对拍（分类框架 + seed 2
 键盘瞄准开火场景 + `$42E9` 老角度锁存修复 + 爆炸后零角窗契约放宽）。
 P42 落地炸弹族触发对拍（bomber_mode seed poke + `$81` 接触起爆 + 炮侧级联
 证人，分类框架点亮 bomb_retired/gun 登记族）。
 P43 落地重启边界对拍（pc≠MAIN 帧级处理 + 头/体分割 `update_game` +
 late_entry_step 帧级机器差分闭合 + 重启后锁步恢复）。
 P44 落地帧头 bomber 重置/难度推进对拍（`$42DB`=0 seed 耗尽预算 → `$40C9`
 重置 + `$40DD` fall-through 难度推进首跑完整机器帧 + difficulty 上限跳过腿；
 帧头四路径帧级闭合）。
 P45 落地波次翻转对拍（模式计数器块边界 + wave=5 seed → `$4113` flip 重装
 首跑完整机器帧；帧头五路径全数帧级闭合）。
 P46 落地 warm init `$6429` 代码级取证（转子字唯一写者 = UpdateFliers，
 stale-word 窗口契约入 restart.rs 文档）+ `shell_hits_para`/`shell_hits_bomb`
 维持登记分歧（契约决策：几何近似会替代机器探针规则，违反 oracle 原则；
 仅文档零行为改动）。D4 短期计划全部落地——帧头五路径帧级闭合、登记
 分歧族全数点亮、剩余取证/契约疑问全解。
 P47 落地完整轰炸机周期帧级集成场景（P45 flip seed + 帧 100 中途双侧
 seed → 停顿尽首投双侧零分歧 → 帧 138 `$81` 接触唯一分歧帧 → 帧 142
 右向窗第二投 → 帧 190 炮 floor 双侧同爆重武装 → span 280 帧锁步；死
 记录漂移 quirk `$6304` 无 status 门双侧镜像证人），深化首片闭合。
 下一步仍以 `sabotage-semantic` 为 oracle。P48 落地分歧框架健壮性（八 seed
 扫描 29 个非边界分歧帧全登记族闭合、shrapnel-flier 族登记——见第 5 节）；
 P49 落地炸弹族八 seed 扫描（帧 38 形状全 seed 保持 + flier 生成级联登记
 ——见第 5 节；其候选① JS 声音渲染经查已在 P2 搬迁批 `dc9ab26` 完成，
 `workshop/web/main.js` 的 `pumpAudio`/`spkrToggles`→PCM，陈旧项）。
 P50 候选：① flier 生成级联受控取证（顺延）；② 多 seed 扫描扩到 para
 场景——P50 落地（八 seed × 450 帧零分歧扫描，para 族帧级集成 + SafeLanding
 分支证人——见第 5 节）。P51 候选（深化方向）：① flier 生成级联受控取证
 ——炸弹场景下控制两侧 RNG 分支（机器 post-burst / 域 pre-burst）命中生成闸
 开启帧，把「生成决策 = f(RNG 字）」钉成一一对应（现状是四 seed 双向自然
分叉 + 登记闭合，缺受控因果证据）——P51 落地：步级 trace 停在闸入口
`$619A` 取两侧闸字，`update_flier_create` 逐字回放，八 seed 全 flier 数组
对拍 + Δ≠0 + 钉死分叉模式（弹片常数步进 `$291B` 为新机制事实——见第 5
节）。P52 候选（深化方向，顺延原 ②③ 编号）：② free-fall collateral 腿
帧级取证——P52 落地：`$FF` 直 poke 三分支 stimulus（纯投放路径经算术证明
不可达——地面守卫封顶 stop row ≥ `$A5`，最长 free-fall 窗口顶多 row 102），
八 seed 零分歧 + 落地分解钉死（损坏列 +4 / 保护列 +2 / 净列 +2——见第 5
节）；
 ③ saboteur/check_sabotage 族多 seed 扫描（para 落地 → 地面表抬升 → 破坏者
交互链，帧级未测）——P53 候选主体；另可挖 para-para 碰撞 `check_fall_hit`
的 `$FF` 标记链（pending-evidence 族，需屏/探针建模，若建模可把 P52 的直
poke 换成碰撞自然路径）。——P53 落地：quiet 场景零 poke 自然链，八 seed
× 720 帧零分歧（f525 列 16 伞兵落地抬升 → f526 检测推迟 → f620 武装即炸
→ f719 游戏结束边界；机制事实：自然 breach 恒在边界列，多列挖掘行走帧级
不可自然触发——见第 5 节）。P54 候选（深化方向）：① 多列挖掘行走帧级
场景——构造非边界 breach（ground[15]≥3 且 ground[16]<4 直 poke 或受控
para 落地序列），钉 NeedMove/PrepAnim/MoveDown 帧级推进 + 挖列/抬邻列
因果；② para-para 碰撞 `check_fall_hit` 的 `$FF` 标记链建模（pending-
evidence 族）；③ 破坏者链触发的游戏结束后续场景（重启后锁步恢复 P43
已测，saboteur 触发的 restart 后场景未测）。——P54 落地：候选①直 poke
构造非边界 breach（ground[15]=5 / ground[16]=1，ground[17] 留 boot=4），
八 seed × 125 帧零分歧，三挖掘周期（dig 5→2 / raise 16: 1→4，模式
2/2/0、MoveDown cycle 1）→ 重扫描边界爆炸 → timer → 游戏结束边界全链
钉死；机制事实：单列图案最干净（neighbour-raise 致扫描回弹，多列图案
bounce 不干净），模式 1/3 与多列扫描维持 routine 级钉死——见第 5 节）。
P55 候选（深化方向，顺延原 ②③ 编号）：② para-para 碰撞 `check_fall_hit`
的 `$FF` 标记链建模（pending-evidence 族，若建模可把 P52 的直 poke 换成
碰撞自然路径）；③ 破坏者链触发的游戏结束后续场景（saboteur 触发的
restart 后场景未测）；另可挖多列挖掘图案（neighbour-raise 扫描回弹）或
模式 1/3 的帧级推进（若直 poke 多列可钉）。——P55 落地：候选③——把 P54
dig-walk span 驮过重启边界，八 seed ×（125 帧 + 重启 + 40 帧）零分歧，dig-walk
→ 边界爆炸 → timer → 游戏结束 → keyless → 重启 → 地形复位 → 锁步恢复全链端到端
钉死；新证人：重启后 warm init 全量复位地面表——saboteur 挖/抬的列回 boot 值，
地形损坏不跨游戏保留——见第 5 节）。P56 候选（深化方向）：① para-para 碰撞
`check_fall_hit` 的 `$FF` 标记链建模（pending-evidence 族，若建模可把 P52 的直
poke 换成碰撞自然路径）；② 多列挖掘图案（neighbour-raise 扫描回弹）或模式 1/3
的帧级推进（若直 poke 多列可钉）；③ side 2（右扫描）帧级 dig-walk（P53/P54/P55
均 side 1）。——P56 落地：候选③——镜像 P54 刺激（ground[22]=5 /
ground[21]=1），八 seed × 125 帧 + 边界帧零分歧，三挖掘周期（帧 0/12/19，
diff 4/2/0 镜像 side 1）→ 边界爆炸（f26，side 2 ∧ col==21）→ timer → 游戏
结束边界（f125 restart_pending）全钉；side-2 专属证人：首个水平步即借位
（x_hi 22→21、x_lo 锁 6），七步 x_lo 回 0 达边界列 21——见第 5 节）。P57
候选（深化方向）：① para-para 碰撞 `check_fall_hit` 的 `$FF` 标记链建模
（pending-evidence 族，若建模可把 P52 的直 poke 换成碰撞自然路径）；② 多列
挖掘图案（neighbour-raise 扫描回弹）或模式 1/3 帧级推进（若直 poke 多列可
钉）；③ side 2 全链镜像扩展（自然 breach 链——para 落地抬 g21 3→4 → 立即
爆炸——或重启边界 P55 镜像，视探针裁决）。
—P57 落地：候选①——`check_fall_hit` draw leg 扫描接入 `update_paras`（槽序
全扫不断、代码窗口 `(draw_row+9) ≥ cand_y ∧ (cand_y+4) ≥ draw_row`、type-1
burst、`$7D` = pre-motion y / 落地钳 stop_row），五族 × 八 seed × 60 帧
零分歧 + 多标记级联证人——见第 5 节）。P58 候选（深化方向）：① 屏门
residual 取证（未测屏态下门若闭域将 over-mark——需屏/位图建模或自然长带
扫描扩展证据）；② 多列挖掘图案（neighbour-raise 扫描回弹）或模式 1/3 帧级
推进（若直 poke 多列可钉）；③ side 2 全链镜像扩展（自然 breach 链——para
落地抬 g21 3→4 → 立即爆炸——或重启边界 P55 镜像，视探针裁决）。
—P58 落地：候选①——屏门 residual 取证 = 自然长带扫描 + 可达性算术：P50 刺
激 `seed_para_wave` 八 seed × 450 帧锁步零分歧、自然 `$FF` 零 mark、同列对最
小 Δy=21——drop 闸 21 帧（`$42D6` reload `$15`）+ row 0 投放（`$85` 6 帧
countdown）追赶上限 12 行 → 同列 gap 冻结 33−12 = 21 > 窗口 9，mark 链经纯
投放路径结构性不可达；residual 维持 pending（`$FF` 仅 P57 直 poke 可达，屏
门问题需屏/位图建模、非自然对局可解）——见第 5 节）。P59 候选（深化方向）：
① 多列挖掘图案（neighbour-raise 扫描回弹）或模式 1/3 帧级推进（若直 poke
多列可钉）；② side 2 全链镜像扩展（自然 breach 链——para 落地抬 g21 3→4 →
立即爆炸——或重启边界 P55 镜像，视探针裁决）。
—P59 落地：候选①——三个地形直 poke × 八 seed × 20 帧零分歧：模式 1 全零表
七帧恒行 `$B8`（M1）、模式 3 悬崖表 `$B1..$B3` 往返净零（M3）、RB 场景
neighbour-raise 回弹双挖链（帧 0/7、模式 1×2）→ 边界列爆炸全钉帧级；候选②
探针裁决放弃——side-2 自然检测由 right_sum 触发（seed 6 f424/seed 7 f429、
当时 g21=3），seed 6 链转 side 1 @f477（g16→4）→ f654 游戏结束，seed 7 side 2
持续但 walk 被忙天空推迟 720 帧无终局——②(a) 非自然机制、②(b) 重启镜像与
P55 重叠（重启机制 side 无关，边际价值低）——见第 5 节）。P60 候选（深化
方向）：① TestShrpHitPara `$5491` 弹片-伞兵命中规则（P57 勘察已登记、未接线：
chute 腿 `$FF`+type1 / body 腿 status←0+score2+type0、命中不退役，窗口进
rules.rs、屏探留域外）；② 多列挖掘扩展——带回弹的 MoveDown/模式 2 组合
（diff≥2 周期，若 bounce 钉得干净）；③ 屏门位图建模（P57/P58 residual，
重工程）。
—P60 落地：候选①——`$5491` 静态取证先行（全程只读记录 + 常量表：para_img
`$60AE` = PARA_BODY_MASK、`$76` 位图由 `$5402` 从 `$5658`/`$5651` 表预载、
color 不进命中 → bitmap AND 完全记录决定；唯一屏依赖 = 门 `$5460` + status≥3
门），帧级探针开不了门 → 受控入口态 352 跑对拍扫描（12 dy × 4 old_status ×
7 位图 + dx/槽门/扫描序/color 变体）规则 == 机器零分歧 + `$5402` 记录→位图
推导 49 跑钉死；机制：对角扫描（段行 xrow+k ↔ para_img 行 yrow+k 首个非零
AND 胜）、para 行 <4 chute pop（$FF/type1/无分）≥4 body shot（0/+2/type0）、
命中不退役、扫描止于首槽（对照 check_fall_hit 全标记）；`rules::shrapnel_hits_para`
不接线（P46 先例：门屏决定、域无屏）——见第 5 节）。P61 候选（深化方向）：
① TestShrpHitFlier `$5552` flier 命中规则（`$5491` 同类兄弟，flier 位图
CHR 派生——勘察是否记录决定）；② 多列挖掘扩展——带回弹的 MoveDown/模式 2
组合（P59 候选②）；③ 屏门位图建模（P57/P58 residual + `$5460` 弹片门自然
可达性，重工程——落地可接线整个 probe-hit 腿）。
—P61 落地：候选①——「CHR 派生」疑点静态取证即否：`$5552` 全程只读记录 +
常量表（flier_addrs `$641F` × flier_bmp_off `$6418`，四集 280 字节全常量 →
bitmap AND 完全记录决定），唯一屏依赖 = 门 `$5460` + status≥3 + 调用方次序
（para 命中跳过 flier）→ 受控入口态 385 跑对拍扫描（12 dy × 4 old_status ×
7 图案 + 门/子图/扫描序 + 强制命中族 9）规则 == 机器零分歧；机制：单窗口
dy ∈ [0,9]∪[$FC,$FF]、xdiff ∈ [−1,3]、**×10 步长 bug**（偏移初值 10*yrow+
xdiff、每步 +4，yrow≥4 越出 40 字节子图至索引 94——`FLIER_BMP_WINDOW=95`
契约覆盖）、双测试列（负偏移跳第一测试、偏移 ==3 右缘跳第二测试，均循环
不变分支）、命中 = 飞艇退役 +5 分 + type-2 burst 弹片不退役、扫描止于首中；
`rules::shrapnel_hits_flier` 不接线（P46/P60 先例：门屏决定、域无屏，窗口作
调用方解析参数）——见第 5 节）。P62 候选（深化方向）：① 多列挖掘扩展——
带回弹的 MoveDown/模式 2 组合（P59 候选②）；② 屏门位图建模（P57/P58
residual + `$5460` 弹片门自然可达性，重工程——落地可接线整个 probe-hit 腿
含 `$5491`/`$5552`）；③ 命中规则族延伸到炮侧——TestFlierShot `$688A`
炮弹-飞艇命中规则（家族最后一条无规则碰撞 routine，P13 例程对拍已有，同
`$5FCF`/`$6018` 先例）。

—P62 落地：候选③——`$688A` 静态取证先行（全程只读记录 + 常量表，与 `$5552` 同
flier_addrs × flier_bmp_off → bitmap AND 完全记录决定；唯一屏依赖 = 探针 `$5F70` +
调用方次序）→ 受控入口态 418 跑对拍扫描（384 窗口 + 14 子图 + 2 overshoot + 14
mask + 4 多槽）规则 == 机器零分歧；机制：xdiff 严格 [0,3] 无 −1 特例、dy 严格
[0,9] 无负窗口、**×4 步长正确**（恒 40 字节子图内，`FLIER_SUB_IMAGE=40` 无越界）、
**单 AND** 无对角无第二列、命中 = 飞艇退役 +5 分 + type-2 burst 取飞艇自身
y_velocity + **声音事件 8 新证人**、C=0 ⟺ 命中、`$52E3` = 命中槽步长偏移；入口
寄存器契约经 xc 表全量域公式==表（256×2）钉死；`rules::shell_hits_flier` 不接线
（P46/P60/P61 先例：门屏决定、域无屏）——见第 5 节）。P63 候选（深化方向）：
① 多列挖掘扩展——带回弹的 MoveDown/模式 2 组合（P59 候选②）；② 屏门位图建模
（P57/P58 residual + `$5460` 弹片门自然可达性，重工程——落地可接线整个 probe-hit
腿含 `$5491`/`$5552`/`$688A`）；③ shell 探针命中链帧级场景——P13 式 HIRES 直 poke
构造探针命中，`$5EAC` 全链次序（`$6018`/`$5FCF`/`$688A` → `@DisableShell`）帧级
对拍。

—P63 落地：候选③——`$5EAC` 全链帧级场景：motion 切片 + 三规则已建模，唯一未建模
= 探针（屏依赖）→ probe 作调用方解析闭包（video_contact 姿势），HIRES 直 poke 经
机器自身 `hires_addr`/`xc_to_byte`/`xc_to_pixel` 表点亮单像素（P13 clash trick），
全链八槽跑到哨兵，域侧 `update_shells_with_collisions` 同记录 + 探针闭包预测整帧，
四板逐字段对拍；机制：inactive 槽烧延迟环 `$5EB5-$5EC7`、active 槽 @EraseShell
`$5ECA` XOR 擦 → latch（`$60AD`：0=存向量 12 步 / 1=`$60B8` 表 8 步）→ @MoveLoop
`$5F3D` 积分+双边界+屏探 `$5F5D-$5F72` → 命中腿有序 `$5F7A`/`$5F7F`/`$5F8E`（各
bcc 跳过）→ 预算尽 `$5F9B` XOR 画终像素、`$5FA2` 写回 → @DisableShell `$5FBB` 清
active（不写回=保留运动前位置）；命中尾三元组（para chute $FF/sound3/无分、body
0/sound4/+2；bomb 0（old_status 保留）/BombShotFx type-3/sound6/+25；flier 0
（old_status 保留）/type-2 取自身速度/sound8/+5）；单位制 HIRES 字节列；**erase/
draw 是 XOR 翻转**（暗字节 XOR mask=变亮）；probe 仅边界检查后调用、全 miss 继续、
边界退役先于探针。链钉死：domain ×9 + semantic ×10 场景帧级零分歧 + 屏证人三字节
全钉（每 active 槽擦 start、仅存活槽画 end、退役槽假设终位保持暗）。契约——不接线
（tick 维持 motion-only），probe/flier 窗口作调用方解析参数——见第 5 节）。P64
候选（深化方向）：① 屏门位图建模（P57/P58 residual + `$5460` 弹片门自然可达性，
重工程——落地可接线整个 probe-hit 腿）；② 多列挖掘扩展——带回弹 MoveDown/模式 2
组合（P59 候选②，仍开放）；③ 弹片门 `$5460` 帧级链场景（P63 范式搬到
`$5491`/`$5552` 弹片家族）。

—P64 落地：候选③——`$52EE` 全链帧级场景：motion 切片 + 两规则已建模，唯一未
建模 = 屏门 + 帧内碰撞链 → probe 作调用方解析闭包（P63 姿势），HIRES 直 poke
点亮单像素，十四槽跑到哨兵，域侧 `update_shrapnel_with_collisions` 同记录 +
probe 闭包预测整帧，无命中场景 strict 全板 + RNG 精确对拍；机制：`$52EE`
pass1 old_* 擦除 → 逐槽 RNG 步 → 位图（`$5658`×`$5651` 反序回拷）→ `$5460` 门
（**Y=列直索引无 xc 表**，旧 HANDOFF 公式 xc_byte 是笔误）→ `cmp#3` 小碎片跳过
→ `$5491`/`$5552` 有序命中腿 → @NoColl 画 → 镜像 → motion → 1/32 RNG 自检 +
y≥190 / 大碎片 y≥150 disable；flier 命中尾 status←0（**old_status 保留**，双状态
门跳过当帧已退役）+5 + type-2 burst 取自身速度，弹片家族命中无声音事件
（$AA/$BB 哨兵逐场景）；**burst 同帧生死**：AddShrapnel 自 prev_slot+1 扫描空槽，
burst 碎片当帧即被主循环处理，@Disable 只写 status←0 留 old_*/velocity 残值——
**实体被禁用 != 机器状态清零**；type0/1 burst 规则免疫，type2 burst 再测 flier
窗口（cold 窗清零隔离）。对拍裁决：命中场景容忍「域预测空槽」的一切机器态
（存活落点与同帧死亡残值同等），para/flier/score/sound 仍严格——域外容差 !=
降低标准。链钉死：domain ×9 + semantic ×9 测试 / 8 次全链对拍 + 常量表（blank
$5666 全零/图集指针/子图偏移 9+10k/s3/s2/s4 子图/flier_addrs/flier_bmp_off 40k）。
契约——不接线（tick 维持 motion-only），probe/flier 窗口作调用方解析参数——见
第 5 节）。P65 候选（深化方向）：① 屏门位图建模（P57/P58 residual + `$5460`
自然可达性，重工程——落地可接线整个 probe-hit 腿）；② 多列挖掘扩展——带回弹
MoveDown/模式 2 组合（P59 候选②，仍开放）；③ 炮弹链屏证人扩展或弹片链多碎片
场景。

—P65a 落地：候选①取证批（建模前三问先答）——语义例程层钩子（门调用
`$534D` 前后 + 规则调用 `$535B`/`$5360` 后记结果，`#[cfg(test)]` + 线程局部
`ENABLED` 默认关，`routine_equiv_tests` 等价流逐字节不变）+ 自然带回放
（LCG 键/paddle/按钮 × 2000 帧，KEYLOOP Y 注入 + 重启键，`$42D6` poke 强制
投放变体）+ 阳性对照（P64 几何复刻双捕获）。静态：权威状态 = HIRES 屏
`$2000-$3FFF`（`hires_addr` 192 项行表），~10 写入方族皆 XOR(eor) 合并 =
绘制/擦除历史的奇偶曲面；`$5491`/`$5552` 只读记录板 + 精灵表（`$76`/
`para_img $60AE`/`flier_addrs $641F`×`flier_bmp_off $6418`），从不读屏——
屏仅经 `$5460` 门进入；P64 九场景 = 单元级证人，本批加 18 个帧级自然证人；
触发比特归属：地面线（行 190-191）/炮箱（行 175-189×列 16-20）/空域精灵。
动态（核心，推翻单种子初判）：seed 987654 零命中线（2×2000 帧，56070 门/
1138 撞/578 规则[385 有活目标]/0 命中），但 8 种子扫描（32000 帧）= **17
para + 1 flier = 18 次门介导退役**，8 种子全数至少一模式命中，首次退役
~frame 1197；机制 = **门开在目标自己的已绘精灵像素上**（伞降图案
`1c/3e/7f/41/5d`、flier `08/40/60`），规则随即在窗口找到记录——屏与记录是
同一实体的两个视图，`$5460` 门是唯一桥。阳性对照双捕获 → 零命中是游戏事实
非钩子假阴性。P53-P58 帧级裁决不受影响（首次退役 ~frame 1200 超出其 ≤720
帧跨度）；P58 屏门 residual（`$4CE6` mark 链，drawer 自身像素门、自然不可
分辨）是另一机制，维持 pending。P65b 裁决输入：记录派生门 oracle 被拒
（XOR 奇偶曲面两向不健全：互消/未绘 → 漏开门 = 命中方向分歧；残值 → 假开
门 = 中性）；P64 probe 闭包单元级仍正确但自然对局等价不足——推荐 P65b =
**probe 闭包提升到帧级（屏馈送）**：harness 于 `$52EE` 入口捕获 HIRES 页
（同 ENABLED 钩子模式），域以该屏 probe 闭包跑带碰撞的弹片更新，帧级锁步
扩过 frame 1200，RNG/burst 容差沿 P64；域内像素模型
保留为终局备选。钉死：`domain_gate_forensics_tests` ×5（阳性对照 ×2 +
987654 零命中线 ×2 + 8 种子扫描 17/1）。门禁：semantic --lib 235（230+5）/
domain 270 / 集成 3 / fmt 净 / clippy domain 0、semantic 22 全基线 / rustdoc
domain 20、semantic 0 / check_generated OK——见第 5 节）。P65b 候选（深化
方向）：① 屏馈送帧级接线（P65a 推荐——把 18 个自然证人变成帧级锁步的
登记/接线对象）；② 域内 HIRES 像素模型（终局自足，重工程）；③ 多列挖掘
扩展或炮弹链屏证人扩展（P59 候选②/原候选③，仍开放）。

—P65b 落地：候选①屏馈送帧级接线——`update_shrapnel_with_collisions` 的 probe 闭包
改由「门跑完那一刻机器真正读到的十字节」喂（harness 于 `$52EE` 首尾与 `$534D` 两侧
挂 `#[cfg(test)]` 钩子，线程局部 `ENABLED` 默认关 ⇒ 等价流逐字节不变），帧级锁步扩
过 frame 1200；每次门调用同时是 `$5460` 公式证人（OR 式 == 机器 carry，448,602 次
零分歧）。★「命中尾 burst/score/RNG 出域」这条 P64 契约在本批下**没有被放宽，而是
被计数覆盖**：burst 数从 RNG excess 反推（AddShrapnel 每迭代先 `+= $CF7B` 再选槽，
失败迭代照烧），RNG 从「命中帧不对拍」改成「每帧都对拍、窗宽由帧自己的机器事件决
定」（`-bound ≤ slack ≤ 14 + frags`，`bound = 2×机器 para body + 5×机器 flier`，
`bound = 0` 时退化为旧一侧窗），分数从「帧差减法」改成 packed-BCD 等式（`$42EB/$42EC`
是 SED 下的 BCD16，减法判据会把 `$08 → $10` 的 +2 读成 8）；新增出域事实
`IncreaseScore $5BB8` 会 `EOR $42E4`（域外写 RNG，只能按帧名加窗，且这类帧另记
`score_xor_frames` 不混进 strict）。板面分歧五类各有证人：(L) landing / (O) overwrite
/ (F) fizzle / ★(P) 过格前落地 / ★(Q) 命中尾回填自己槽，后两类的证人 = 该槽自己的
`$5460` 记录 + 生产 `update_shrapnel` 复现运动步（对 `y_velocity` 全 256 与自检两值
穷举）；另有 `gate_rewritten` 与 `score_xor_frames` 两个防静默计数器，谁也不许把容差
吃成静默。裁决结果：987654 双线每次调用都 strict；8 种子 18 个 burst 帧 = 16 板面事
件（15 para + 1 flier，域全数预测中）+ 2 静默剥伞，`burst_mediated = 0`、公式失配 0、
分数加宽实际用量 0；与 P65a 的 17+1 钉成方程 17 = 15 + 2。地址勘正 `+$3D00`（旧
`+$3CFE` 偏 2）。钉死：`domain_screenfeed_tests` ×3；门禁 semantic --lib 238 / domain
270 / 集成 3 / fmt 净 / clippy domain 0、semantic 22 全基线 / rustdoc domain 20、
semantic 0 / check_generated OK——见第 5 节）。P66 候选（深化方向）：① **AddShrapnel
`$510E` 域化**（数量表/`(rng&$0F)+$52E7` status 表/15 候选选槽/速度/颜色/先烧 RNG 的
次序）——把 burst 从容差变成预测，可消掉 (L)(O)(P)(Q) 四类与 excess 反推；② 屏馈送
扩到炮弹链 `$5EAC`（探针在 MoveLoop 内每步读屏 ⇒ 需例程内钩子）；③ 域内 HIRES 像素
模型（终局自足，重工程）；④ 多列挖掘扩展（P59 候选②，仍开放）。

—P67 落地：候选①AddShrapnel+IncreaseScore 域化——`$52EE` 命中尾的两个出域写者
接进帧模型（`update_shrapnel_with_tails`），屏馈送锁步从此**每一次调用**都是全板 +
RNG + packed-BCD 分数 + `$52E5` 光标的逐字节相等（8 种子 32,043 调用零容差），P65b
的判据全部保留且改硬（公式证人 448,602 次原样、槽序配对从入场板升级为门日志自身、
BCD 分数升级为模型自加三路钉），被删的只有「算不出所以量出来容忍」的部分：excess
反推循环、(L)(O)(F)(P)(Q) 五类裁决、`motion_step_reproduces` 256×2 回放证人、
`score_xor_bound` 窗与 `burst_mediated` 臂、`BURST_RNG_STEP` 常量。★本批最值钱一条
＝129 的**语义拆层**：burst 数量是排定值（外层循环恒跑满 `(rng_lo&$03)+$52D0[type]+
(rng_hi&$01)` 圈，放弃扫描照样烧 RNG），P65b 从 excess 反推出的 129 是排定步数而非
落子数——模型正向算出 129、落子 117、放弃 12，每帧 RNG 逐字节相等就是「放弃迭代照烧」
的逐次证人。`gate_rewritten == frags_ahead` 从 P65b 的扫描级计数升级为每调用对账
（frags_self 落门后、frags_behind 落身后，口径由等式自身钉住）；同帧 burst 身体引发
的退役现由活记录碰撞腿原地预测，`burst_mediated=0` 从容差臂升级为结构性事实。钉死：
`domain_screenfeed_tests` ×3；门禁 semantic --lib 238 / domain 270 / 集成 3 / fmt 净 /
clippy domain 0、semantic 22 全基线 / rustdoc domain 20、semantic 0 / check_generated
OK——见第 5 节）。P68 候选（深化方向）：① 屏馈送扩到炮弹链 `$5EAC`（探针在 MoveLoop
内每步读屏 ⇒ 需例程内钩子；命中尾域化 P67 姿势已备好，取证备忘录另批）；② `$510E`
其余调用方接法（炸弹 `AddBombShrapnel` type-3、炮击 type-3/4——spawn 纯函数已在域内，
差在各链命中尾次序接线）；③ 域内 HIRES 像素模型（终局自足，重工程）；④ 多列挖掘
扩展（P59 候选②，仍开放）。
—P68 落地：候选①的炮弹侧 + 候选②合批——`$5EAC` 四支命中尾的出域写者（AddShrapnel
burst、`IncreaseScore`、声音对 `$6CD5/$6CD6`、`$52E5` 光标）接进帧模型
（`ShellTails`/`update_shells_with_tails`，碰撞腿共享体 `shell_frame`），P63 的帧级
场景从此在尾上也逐字节闭合。★本批最值钱一条＝**同一家族在两条链里次序相反**：弹片侧
para 尾 status/score 先于 burst，炮弹侧 para 尾是 sound→burst→status→score，而
`IncreaseScore $5BBE` 把 delta 低字节 XOR 进 `rng_lo` ⇒ 次序在下一 burst 的碎片几何上
直接可观测，两族不可共用 tail helper（合并会造出一条机器上不存在的次序）。★两条勘正/
自纠：bomb 分数是 `lda #$19` 配 `sed` ⇒ BCD **+19** 而非旧备忘录的 +25；`frag_attempts`
不能由 RNG excess 反解（`$5164` 无 CLC 的活进位链 ⇒ 每步 `$CF7B` 或 `$CF7C`，excess
只够定界），首版按固定步长反解的假精度断言删除。`frags`（写入次数）与
`frags_distinct()`（去重槽位）分账——两次 burst 砸同槽时机器 pool diff 只认后者。
同批 P68a 取证：8 种子 662,891 次探针 / 2,353 亮门 / 376 枚自然退役（para 258 +
flier 118、**bomb 0 且 `bomb_live_probes=0`** ⇒ bomb 尾在自然对局里几何不可达，只能靠
阳性对照与受控夹具钉），seed 987654 在炮弹链不再是零命中线。钉死
`domain_shell_tails_tests` ×8 + `domain_shell_screenfeed_tests` ×7；门禁 semantic --lib
253 / domain 270 / 集成 3 / fmt 净 / clippy 本批文件 0 / rustdoc domain 20、semantic 0
/check_generated OK——见第 5 节）。P69 候选（深化方向）：① `$510E` 其余调用方的命中尾
接法（炸弹 `AddBombShrapnel` type-3、炮击 type-3/4 的帧级次序——spawn 纯函数与 tail
骨架均已在域内，差在逐链核 ROM 接参）；② 域内 HIRES 像素模型（终局自足，重工程）；
③ 多列挖掘扩展（P59 候选②，仍开放）；④ 同帧 `$52EE`-after-`$5EAC` 调度——炮弹尾产的
碎片当帧是否被弹片链看见（`ShellTailReport` doc 挂的 open item）。
—P69 落地（P69a 声音切片）：`$6CD5:$6CD6` 这对**全局**声音状态从「域无此字节」变成域内
一个纯转移 `advance_sound(&mut [effect, step], SoundGate{mute, idle_arm}) -> SoundTick`
（新 `sabotage-domain/src/sound.rs`：`SOUND_STEP_TABLE` 10×16 音圈表 `$6CD8-$6D77` 逐字节核 ROM、
`SOUND_IDLE=$FF`、`SOUND_BOMBER_ROAR=9`、`SoundTick{Frozen{tone},Stepped{effect,step,tone},
Rearmed{step,tone}}` 带 `tone()`/`spkr_reads()`/`frozen()`、`sound_tone`、`advance_sound`），
播放器 `$6C5C-$6CCF` 的三种出态（冻结/步进/重武装）逐条对 ROM。★本批最值钱一条＝**`$C030`
证人公式的周期数是 9 而不是 10**：`$6CB8 A2 09 ldx #$09` 配 `$6CCB CA dex` / `$6CCC D0 EC
bne $6CBA` 是先体后测，X 走 `9..=1` 共九个周期（X=0 那次体不执行）⇒ `reads = 9·(voice≠0)`；
首版按「十个周期」建模，自然带 1000 帧里 670 次步进调用**每一次**都差一个点击
（`spkr_mismatch == stepped`）——是判据把模型的越界算出来，而不是把读数放宽。旁证＝同例程内层
延迟环 `$6CC1 ldy $76` + `DEY`/`BPL $6CC3` 也是先体后测（跑 `$76+1` 圈），这条链上的循环一律
post-test。★四条口径勘正（都是先写进文档、再被 ROM 或机器抓回来的）：① 「两道门 `$6CD7`/`$42D5`
恒 0 ⇒ mute 分支与重武装分支是死码」**不成立**——两者各有一个递增写者：`$6A12 EE D7 6C
inc $6CD7`（`$69D6` 炸弹扫描：`$69D6 A2 00`/`$69D8 stx` 先清零、每枚活弹加一次，唯一读者 `$6C6A`）
与 `$62B7 EE D5 42 inc $42D5`（`$628A`/`$628F stx` 清零，`$62AC lda $4349,X`/`$62AE cmp #$06`/
`$62B0 bcs` ⇒ 只有 status≥6 的飞机计数）；`$42D5` 还有第二个读者 `$5954 0D D5 42 ora $42D5`
（`$594E-$595A` 的 alive OR 扫描 `$436D,X|$436E,X|$42D5|$6429`；旧取证备忘录写的 `$5B2F` 是错的
PC——`$5B25` 是 `rts`）⇒ 两条分支不是死码，测试因此要求分支计数 >0（0 判红不判 OBS），poke
夹具只留作分支行为对照。② 「A 被保存但从不拉回、出口 A=`$00`」**不成立**：`$6CD3 28 plp` 在
6502 上是从**栈**拉状态（本仓库 `crates/machine/mos6502-core/src/cpu.rs:760 Mne::Plp` 就是一次
`pull`），于是入口四条压（`$6C5C php`/`$6C5D pha`/`$6C5E txa`+`$6C5F pha`/`$6C60 tya`+`$6C61 pha`）
对出口四条拉（`$6CCE pla`+`tay`/`$6CD0 pla`+`tax`/`$6CD2 pla`/`$6CD3 plp`）收支平衡，且第三个
`pla` 把 **A 也还原** ⇒ 正确断言比原来更强：A/X/Y/P 四个寄存器全回入口值、`SP` 只被 `RTS` 吃掉
返回地址（封闭事务，这才是「可以把这条转移接进帧模型」的许可证）。③ 「`inc $6CD6` 每帧必烧」
**不成立**：空闲（`$6CD5 ≥ $80`）且 `$42D5 == 0` 时 `$6C86 beq $6CB8` 直接跳进发声段，整个步进段
被跳过、对字节一帧都不动 ⇒ 域缺的是「每帧一次的播放器分支」（`jsr $6C5C` 在 `$4138` 主循环与
`$4280` 键循环每帧必发），不是「每帧一个字节」。④ 「`$6C5C` 语义层没有实现」**不成立**：
`semantic_routines.rs` 早有 `0x6c5c => make_sounds` 且 `routine_equiv_tests` 已用六个定向 case
（含 `spkr`/`spkr_toggles` 逐次相等）钉过 shell≡参考机 ⇒ 该例程**不能**当独立 oracle，本批
受控扫的口径是「语义 shell 的态维度补全」，不是「与机器重新对拍」。★两条自然带的分工也写进
判据：纯 fuzz 带 8 种子 ×1000 帧进不了 bomber 相位（`$42DA` 只在 `$42EF` 数到 6 的过关块
`$4113-$411D` 被写，加长/换种子都打不开 ⇒ 门全程 `mute=0/idle_arm=0`，只核 `mismatch=0`）；
第二条带只在帧边界 poke 那个**相位字节** `$42DA=1`（对与两个门字节一个字都不 poke），于是
`$6CD7`/`$42D5` 由真写者 `$6A12`/`$62B7` 自己填到 2/3，八种合计 `calls=8000 muted=2043
mute_frozen=2035 bomber_open=5418 rearmed=43 mismatch=0 spkr_mismatch=0 voice_mismatch=0`；
`muted > mute_frozen`（2043 vs 2035）正是「门开着但响的是效果 6」那 8 次的账。表外效果
（`$0A..=$7F`，`ASL A` 无范围检查）只钉指针算术不钉指针背后的字节：实测 effect=`$0A` 走
`$6D8C=$FF,$FF → $0001`、effect=`$7F` 走 `$6E76=$20,$42 → $4222`，两处都在擦除码或表尾之外，
是重建工件而非机器事实（可达集只有 `1/3/4/6/7/8/9` 与空闲 `$FF`）。
钉死 `domain_sound_tests` ×6（音圈表+指针表逐字节 / 280 格受控扫 frozen 140·stepped 126·
rearmed 14 每格六项断言 / 两道门的阳性对照 / 表外效果走表 / 纯带 / 相位带）+ `sound` 单测 ×10；
门禁 semantic --lib **259**（253+6）/ domain lib **280**（270+10）/ fmt 净 / clippy 本批两文件 0 /
rustdoc 本批文件 0（20 条全在既有 clock/updates/state/input）/ check_generated OK。
★未证：域仍**不接线**——`clock::tick` 维持 motion-only，声音对由调用方借入门字节，降落尾
`$4B50`(`7/0`)/`$4B6D`(`0/0`) 与开火尾 `$5E74`（条件写 `1/0`）的武装次序属 P69b；「自然对局能否
走到 bomber 相位」本批只给出机器事实（写者存在 + 相位门在 `$42EF==6`），没给出任何种子的自然到达证据。

★**P69a 措辞勘正（P69b 开工前的独立取证，两套真机互证）**：上文与 P69a 段里「每帧一次的播放器分支」
**是观察者效应不是机器事实——`$6C5C` 每帧跑两次**。静态：`jsr/jmp $6C5C` 全 ROM 恰好两处（`$4138`、
`$4280`），`$4263`（`$412D` 的块 A 门）全 ROM 唯一写者是 boot stub 的 `$1D78 inc $4263` ⇒ 启动后恒非 0，
块 A 必进；`$4151 jsr $427A` 无条件 ⇒ `$4280` 那次每帧必到。真机：JS 机器重启进玩 1500 帧
`$4138` 命中 1501 / `$4280` 命中 1501 / `$4263` 读数 `{1: 1500}` ⇒ **2.001 次/帧**；无输入停标题时
8000 万步一次都没到过 `$40B4` ⇒ 「MAIN 帧 ⇒ 在玩法里 ⇒ 两次调用」，不必为块 A 被跳过留 OBS 分支。
语义机 301 帧探针 `enter6c5c=300 callers={0x4138: 300} do_updates=300 check_button=600`：第二次调用**对 PC 钩子
不可见**，机理是 `0x427a => do_updates` 是已注册 idiom，体内 `jsr_push(0x5C,0x6C); run_to(0x4283)` 在外层一次
`m.step()` 内部把整条 `make_sounds` 跑完（`semantic_routines.rs:5432+`）。⇒ **凡按 PC 命中次数建模每帧节律的
判据，都必须先问该 callee 是不是已注册 idiom**（`$628A`/`$52EE`/`$4ABE` 同理）。P69a 的逐调用断言（出口对 +
`$79` + `spkr` 读数逐次相等）不受影响，作废的只是「每帧一次」这句措辞与由它推出的节奏。
★新增的帧内次序事实（锁步的唯一合法节奏）：`$4ABE`(降落尾 `7/0`|`0/0`) → `$423F`(可触发 `$5DEA` 条件写 `1/0`) →
**call A `$4138`** → `$5EAC`(炮弹三尾 `3/4/6/8`) → `$69D6`(重算 `$6CD7`) → 过关门 `$42D6` → `$628A`(重算
`$42D5`/`$6429`) → `$423F`(第二次开火机会，实测 600/301 帧) → **call B `$4280`** → `$52EE`。
⇒ **call A 的两道门比机器晚一帧（读的是上一帧 `$69D6`/`$628A` 的计数），call B 用的是本帧刚算出的**；
`$6CD7` 的真身是「本帧活弹计数」（`$69D6/$69D8` 入口清零 + `$6A12` 每枚活弹 `inc`，退役尾 `$6A61-$6A7C` 晚于
计数 ⇒ 本帧退役的仍被计入），域里 `BombFrame.active_count` 已经是这个数，只是 `clock.rs:278` 把它丢了 ⇒
P70 把 `$6CD7` 与声音对一起接进快照契约。**P69b 的域节奏必须是每帧两次 `advance_sound`、且两次用不同门值。**

**—P69b 落地（接线切片，D4 第五十二片的第二半）**：`ParaWorld.sound` / `FireWorld.sound` 借入对字节，三个真写者的
机器时刻进了帧模型——安全腿 `$4B6B` 写 `0/0` **先于** `$4B73 inc $43E5,X`；自由落体腿写 `7/0`（`$4B50/$4B57`）**夹在
collateral 爆发 `$4B4B` 与自身爆发 `$4B5A` 之间**，列 16/21 与地面 0 只跳 collateral 不跳汇合段 `$4B4E`；开火尾
`$5E69-$5E78` 仅当 `$6CD5 ≥ $80` 或 `== $01` 才武装成 `1/0`，写在三次 RNG 混合后、`$5E7B jsr $5BE6` 之前，
两条提前返回（`$5DEA`/`$5DFD`）不写。⇒ **effect 单字判腿**（`0`＝安全腿／`7`＝砸地腿），同帧双腿后槽覆盖前槽。
域单测 +5（双腿 effect / 静默帧 `5a5a` 负对照 / 双腿同帧后槽胜 / 开火尾七格入口扫 / 提前返回不写不扣分），
domain lib **285**、semantic --lib **259**、集成三条绿。★**仍未接线**：`clock::tick` 借出就地 `[0xff,0x00]`
（故 tick 内开火尾恒走武装分支，无导出字节依赖），帧边界锁步（每帧两次 `advance_sound`）属 P69b-2，
`$6CD5/$6CD6`/`$6CD7` 进快照契约属 P70。

**—P70a 落地（`$6CD7` 进快照契约＝静音门进域）**：`DomainSnapshot::active_bomb_count`（读 `$6CD7`）＋
`clock::tick` 每帧把 `update_bombs(…).active_count` **写回**——P69 段里「`clock.rs:278` 明写把它丢了」那句作废；
`restart.rs` 幸存者名册 +1（`$6CD7` 全 ROM 只有 `$69D8 stx`/`$6A12 inc` 两个写者，warm init 不碰 ⇒ 跨重启存活）；
`updates.rs` 的 `BombFrame::active_count` 文档同步。★命名辨析（两套计数别混）：`active_bomber_count` = `$42D5`
（status ≥ 6 的飞机，播放器重武装门），`active_bomb_count` = `$6CD7`（活弹，播放器静音门）。判据三条：
① domain 单测「门是**发布**不是累加」——陈旧值 `$09` 必须被覆盖：一枚 `y=$ab` 的弹本帧撞 `$AC` 地板退役**仍计 1**
（`$69D6` 数在退役尾 `$6A61` 之前），下一帧无弹 ⇒ `$00`（门会关，latch 在这里红）；② `domain_snapshot_tests`
投影 `poke $6cd7=$03`；③ `domain_tick_frame_tests` 新场景
`published_bomb_gate_locksteps_with_ram_under_the_bomber_phase`——**每帧 adopt 整份快照** ⇒ 单字节锁步，别的字段
串不进读数；只 poke 相位字节 `$42DA`（自然磁带过不了关 ⇒ `$6CD7` 的真写者 `$6A12` 永不被走到），门字节本身一个
字都不 poke。读数 `quiet/seed4321 ran=217 lit=48 mismatch=0`、`aimed/seed2 ran=469 lit=48 mismatch=0`，两档各断言
`ran ≥ 150 ∧ lit > 0 ∧ lit < ran`（既开又关才算证到「每帧重算」）。★该文件原有两条场景**从不生弹**（其文档自陈
"no bomb drops in this span"）⇒ 给 `diff_fields` 加的那一行在这两条带里是 0 对 0、无牙，牙齿全在③，注释里写明。
取证附注（私有副本 `/tmp/p70probe`，未入库）：另一种姿势「拿帧边界快照自己重算 `update_bombs` 再对 RAM」在
987654 纯带 217 帧（门亮 48）／987654 开火 535 帧（门亮 150）／seed2 开火 535 帧（门亮 150）三条带上也与 RAM
全等 ⇒ 计数窗口（机器 `$69D6` 跑在同帧 `update_shells` 之后：`$413B → $413E`，域 tick 同序）本批无可观测差
（P68a 已证炮弹打不到活弹），但判据层应当直接读 `snapshot().active_bomb_count` 而不是重算。门禁：domain lib
**286**（285+1）/ semantic --lib **260**（259+1）/ 集成 3（golden·smoke·tape_digest 各 1）/ fmt 净 /
clippy 本批 7 文件 0 / rustdoc domain 20（基线不动）/ `check_generated.sh` 两 OK。

**—P70b 落地（`$6CD5:$6CD6` 进快照契约＝声音对进域，P70 段留的两件事一次做完）**：
`DomainSnapshot::sound_pair: [u8;2]`（`[effect, step]`；`$80..=$FF` 全算 idle，因 `$6C7E bpl` 测的就是整段负数类）
＋ `domain_export` 读 `$6cd5/$6cd6` ＋ `clock::tick` 在机器的**两个**调用点各跑一次 `advance_sound`——
**call A `$4138`**（`$4263` 组内，check_button#1/开火尾之后、`update_shells` 之前）与 **call B `$4280`**
（`do_updates` 体内，check_button#2/开火尾之后、`$52EE` 之前）。★PC 钩子**看不见**第二次：
`$4280` 坐在 `do_updates` 惯用法内、语义机一个外层 step 就跑完 ⇒ 任何「按 PC 命中次数定每帧节律」的建模都会少一次，
只能照调用点写。★两次调用读的**门不是同一帧的**：`$69D6`/`$628A` 在两点之间重发 `$6CD7`/`$42D5`
⇒ call A 看上一帧普查、call B 看本帧（实测 2002 帧轰炸相位带 66 帧两门值不同）＝机器行为，不是建模选择。
`fire_shell_now` 不再借出就地 idle pair ⇒ `$5E69-$5E78` 的「非 idle 即拒武装」从 tick 内开火也能走到（P69b-1 登记的缺口关闭）。
判据三条：① domain 单测 +4——「idle pair ＋ 一帧前仍开的飞机门」跑一帧必到 `[9,2]`（一次重武装＋一次纯步进；
每帧单调用的模型只会到 `[9,1]`，单调用且读本帧门的模型停在 `[0xff,0]` ⇒ 一条 assert 同时抓两种错）／
两门全开一步 +2（⇒ 16 步一行只持续 **8** 帧而非 16）／活弹在飞两 call 全冻 ⇒ `[5,3]` 原样／
开火尾在 `7/3` 上拒武装 ⇒ `[7,5]`，同一条 press 换到 idle pair 上仍走到 `[1,2]`（武装腿没被写死）；
② `domain_snapshot_tests` 投影 `poke $6cd5=$07/$6cd6=$05`；③ `domain_tick_frame_tests::diff_fields` 纳入
`sound_pair`（★**不走 `cmp_scalar!`**：`[u8;2]` 的 `{:?}` 带 `[`，会被分类器的 `split_once('[')` 读成槽位标记 ⇒ 永远落进
「未知字段」；自己格式化成 `07/05`）。★牙实测两条：摘掉 **call A** ⇒ **15 条**帧测试红，quiet 带第 1 帧即
`domain=09/02 machine=09/03`（⇒ 自然磁带自己就证「每帧两次」，不必信我的合成夹具）；把注册项改 `false` ⇒ 2 条红，
读数 `f197 domain=ff/00 machine=08/01`。注册家族＝`probe_hit || target_retired || bomb_retired`，
理由＝**剩余缺口**：`$5EAC` 命中尾（effect `3/4/6/8`）坐在 `$81` 屏门后、屏门无域契约 ⇒ 机器在这些帧武装一个域里仍 idle
的 voice；**没有事件的帧不许差**（摘注册项即红 ⇒ 这条注册不是空转）。
门禁：domain lib **290**（286+4）／semantic --lib **260**（条数不涨＝新断言长在既有 test 内）／集成 3
（golden·smoke·tape_digest 各 1）／fmt 净／clippy 本批 6 文件 0／rustdoc domain **20**（基线不动）／`check_generated.sh` 两 OK。

**—P72a 落地（域侧 HIRES 页面＝"域内像素模型"那条终局备选的第一步：只落 surface，不接线）**：
新增 `sabotage-domain/src/screen.rs`——`[u8; 0x2000]` 页面 + 行表 + XOR 合并 + 两种接触测试；
`clock::tick` **一字未接**（仍 motion-only shells ＋ `[false; BOMB_SLOTS]`，探针仍是 caller-resolved 闭包）。
三条机器事实：① **行表是表不是公式**——`$4D5E/$4E1E` 各 160 字节，行 0..64 与标准 Apple // 生成式相同、
行 64..160 **全不同**（`hires_line(64)=$2028`＝行 0 那条 40 字节填充缝），160 行×40 字节正好塞满 8 KiB 且互不重叠；
【**P73a 勘正**：本条两处被否证——表长是 **192** 不是 160（`$4D5E+192=$4E1E`、`$4E1E+192=$4EDE` 相邻结构钉死），
且"是表不是公式"过头：闭式 `$2000+(row&7)*$400+((row>>3)&7)*$80+(row>>6)*$28` 复算 **192/192 全中**，
它是教科书生成式把 `$28`/`$1000` 两个权重**对调**的结果（教科书律只对 8/192 行，无权重那版只对 0..63 行）。表照抄 RAM 不变。】
② x 侧**是**公式（7 像素/字节、位 7 永不是像素）⇒ 复用 `rules::x_pixel_to_column/x_pixel_mask`，不复制表；
③ **两种接触测试不许合并**——`$81` 的举旗腿 `$6AA7 cmp $6BCE,X` 拿**存回值**与精灵字节比、**不掩 `$7F`**（位 7 算亮），
再由 `$6AD4 lda $7F / beq` 决定举不举（擦除遍永举不了）；`$5460` 门是 `any(bitmap & $7F & page)`＝**掩掉位 7**。
⇒ `xor_draw` 只回答"精灵底下页面是否本来就亮"、把 `$7F` 留给调用方，`strip_hits` 把 and 掩码做成参数。
证人层 `sabotage-semantic/src/domain_screen_pin_tests.rs`（+10）：320 字节行表逐字节对 RAM（P73a 起 384 字节／192 行） ＋ 两张 x 表扫满 280 项
（rules 侧只扫到 256）＋ **改写五输入看机器跟不跟**（`$4D5E,X`/`$4E1E,X`/`$4EDE,X`/`$4FF6,X`/`$7D`；语义后端把代码段填 `$FF`
⇒ 操作码字节读不出来，改写证人＝比"从 ROM 里读回 opcode"更少假设的同一条事实）＋ 用域自己的 `xor_draw` 点亮一个像素、
只把那一个字节交给机器、跑真的 `$5F5D-$5F72` 比 `$77:$76`/`Y`/`A`/分支（10 行 × 86 个 x ＋ 暗页全表行；P73a 起 192 行）＋
`$6AA0-$6AAA` 单字节合并跑遍 `精灵×页面 ∈ {01,80,81,3c}×{00,01,80,81}`（`80` over `80`＝`cmp` 判接触、`$7F` 门判不接触的唯一分岔）＋
**两条负对照**（naive 8 像素/字节、naive 192 行生成式各被断言"在机器自己的字节上是错的"⇒ 将来"简化"回公式必红）。
门禁：domain lib **297**（290+7）／semantic --lib **270**（260+10）／fmt 净。
★未接线＝未证明：谁画了哪些字节、`$7F` 有没有武装、`$81` 屏门契约（P70b 声音注册家族的降格条件）——都留给 P72b。

**—P72b 落地（页面当成输入：`Screen::as_probe` + `update_shells_with_screen`；顺手把 160 行表的**越界**量出来）**：
domain 侧只加两个入口——`Screen::as_probe()`（把页面交给例程自己的参数序 `(x_hi, y_hi)`：**x 在前**，因为 `$5F68 ldx $7D` 先用 x 解列与鼻位；
而 `probe_pixel` 是 `(row, x)`，因为**地址**由行先决——两条顺序只在这一处相遇，且有单测钉住"单点亮像素"时两者不对称）
与 `updates::update_shells_with_screen(..., &Screen)`（调用方只交**页面**，不再替机器预先解"读哪一字节"）。`clock::tick` 仍一字未接，理由见越界一条。
★证到两条：① **地址律逐次对机器**——`domain_shell_screenfeed_tests` 在 P68a 那套十六带×2000 帧自然磁带的**每一次** `$5F70` 调用上断
`hires_line($7F) + x_pixel_to_column(x) == ($77:$76) + Y` 且 `page[那一字节] & x_pixel_mask(x) == A`，**647,597 次全过**
（钩子从总线读 `$76/$77/$4EDE,x/$4FF6,x`，域从自己的表重算 ⇒ 两侧同解不是同义反复）；
② **夹具级接线**——`domain_shell_chain_tests::diff_chain` 每个用例现在跑**两条入口**（caller-resolved 闭包入口与页面入口）并要求同一批记录出来，
于是该文件全部十条把页面入口钉在真 `$5EAC` 跑法之下，而不是钉在闭包旁边。
★★**本批真正值钱的是那 15,294 次＝160 行表越界**（占 662,891 次探针的 2.3%）：`$5F5E/$5F63` 用**字节**寄存器索引 `$4D5E+row`/`$4E1E+row`，
全路只有 `$5FBB` 的 `y >= $BE` 一道界 ⇒ 自然玩法真会探到行 **160-163**；那里两个索引已走出两张表、把后面的 RAM 字节**当行地址用**——
每行一个固定底（`$2250/$2650/$2A50/$2E50`，四个都在页面内），986 次读到亮字节、**43 次把门开开**
＝自然炮弹被"页面地址律根本产生不出的字节"击落。域**不**建模这 32 字节（`$4DFE`/`$4EBA` 那块 RAM 归别的表），
所以 `update_shells_with_screen` 对 `row >= 160` 直接 panic 而不猜 ⇒ **tick 暂不许换成页面入口，先归因越界块**（P73 候选，且这 43 次是玩法可见的，不是纯取证）。
【**P73a 否证本条的"越界"读法，数值全部保留**：见下一段。】

**—P73a 勘正（行表 192 项 ⇒ P72a/P72b 的"160"与"越界"一并作废；数值一条没动）**：
证到三条：① **表长由相邻结构钉死**——`$4D5E..$4E1D` 紧接 `$4E1E..$4EDD`，再紧接 `$4EDE` 列表；任一张取 160 都会留 32 字节空洞并把低表截断
⇒ `HIRES_ROWS = 192`，`domain_screen_pin_tests` 把 384 字节逐字节对 RAM（原 320 字节口径作废）。
② **表就是闭式，只是不是有名的那个**：`line(row) = $2000 + (row&7)*$400 + ((row>>3)&7)*$80 + (row>>6)*$28` **192/192 复算全中**；
教科书律（`$28` 给 `(row>>3)&7`、`$1000` 给 `row>>6`）只对 **0..7** 这 8 行，本仓库 `naive_line`（去掉第三项权重那版）只对 0..63 ⇒ 负对照从"96 个分歧"变成 **128 个**（行 64..191）。
③ **可达行全在表内**：守卫 `$5FBB` 在 `y_hi >= $BE`(190) 先退休 ⇒ 行 190/191 是死项（RAM 有，机器探不到），`update_shells_with_screen` 对在契约内输入**全覆盖**。
读数改判：地址律检查从 **647,597/662,891** 变成 **662,891/662,891**，越界计数钉死 **0**（新增断言：机器根本产生不出表外行，因为退休在表内两行之前）；
P72b 那组 15,294／986／43／rows{160,161,162,163}／bases{`$2250`,`$2650`,`$2A50`,`$2E50`} 一字未改，但改名 **`DeepRows`（深行）**——
它们是**普通表行**，且新增一条更硬的证人：`base == sabotage_domain::hires_line(row)`（每行的底就是它自己的表项，不是别人 RAM 的碎片）。
价值改动一处：**tick 换页面入口不再欠"越界归因"**；仍欠的是**一帧内页面新鲜度**（画/擦两条腿会在步进之间改页面，入口快照会过期）与 `$7F` 武装／`$81` 屏门契约。
门禁：domain lib **300**（299+1：192 行闭式对表）／semantic --lib **271**（不动，只改判据）／fmt 四文件净／doc domain **20**＝基线不动。
本批**不**证明：谁画了行 160 以下那些字节、深行 43 次开门的玩法后果（只证它是表内行且会开门）、页面新鲜度、`$7F`/`$81`。
门禁：domain lib **299**（297+2：参数序不对称／页面入口＝闭包入口同记录）／semantic --lib **271**（270+1）／fmt 五文件净／doc domain **20**＝基线不动。
未证：越界 RAM 的归属；`$81` 屏门契约（仍是 P70b 声音注册家族的降格条件）；页面在一帧内的**新鲜度**（画/擦腿会改页面，入口快照会过期——量它的是 P71 帧级读数）。

**—P74a 落地（画页面的是谁：炸弹合并腿 `$6A87-$6B1C` 的机器语义；`domain_screen_drawleg_tests` 19 例）**：
P72a/P72b 只证了**读**侧，P73a 把深行钉成真实行之后，"谁有权在下面写字节"就成了欠账；本批还这笔。
证到六条：① **形状**＝一次调用合并 **2 列 × 4 行**（`$6A89 sta $79`＝`#$04`、`$6A9C inc $77`），行地址走**探针同一张** `$4D5E/$4E1E` 表，
而这条腿**没有退休守卫**（`$6A90` 直接拿 `$77` 变址）⇒ 行 160/163/187 可写，`hires_line(160)==$2250`（P73a 第一条深底）当场断言。
② **合并＝域侧 `Screen::xor_draw`**：整页 8 KiB 逐字节相同，暗页两侧都报"无接触"。
③ **接触判据＝存回字节与精灵字节整字节不等**（`page[addr] != 0`，含位 7）：`$80` 单独也算接触，而 `$7F` 门的 `strip_hits` 说同一个字节是暗的
⇒ 与 `$5460`/探针那套 `& $7F` **不可合并**（两条判据同框断言）。
④ **`$7C`＝接触的那个精灵字节**（`$6AC9`/`6ACF` 分别取左右列，共用 `$6AD2`）；**`$7F`＝pass 标志**（擦除遍 `$69DB` 置 0、画遍 `$6A01 inc`），
故 `$81` 只可能由画遍举起——同一个零页在 `$5F2B` 是被当行用的，两遍各跑一次钉死。
⑤ ★**击杀门有三道而非两道**：`$42F5` 窗口 **5 字节步长 × 8 槽**；记录要同时满足 `$42F8 == $77`、`$4EDE[$42F6] == $7B`、
**`$4FF6[$42F6] & $7C != 0`**（`$6AF8/$6AFB`，**本批新发现的第三道**＝精灵字节必须带上该列七个像素位之一）。
其中行判据用的 `$77` **已经 inc 过** ⇒ 比较的是**刚画那一行的下一行**（在 `cpy $77` 处直接读出两个数，另加行为侧证人：六个候选行**只有一个**能击杀）。
右列精灵字节是 `$80` 而 `$4FF6` 永不置位 7 ⇒ **右列接触只能举旗、不能击杀**（该列七个像素位全跑）。
⑥ **击杀在腿内就地跑炸弹自己的尾巴**：`$431D,X` 与 `$6B51,$76` 归零，`$6B1D` 写 `6/0` 音效对并付 `+$19` ⇒ 这对不再只有 `$5EAC` 一个调用者；
之后 `$6B18/$6B1C` 的 `rts` 是**回到循环里**， sprite 剩下三行照画（画完 `$77`＝行+4、`$79`＝0）。
方法账（也是读数）：语义后端把 `$6A87` 当**融合例程** `semantic_routines::draw_bomb` 实现 ⇒ **一次 `step()` 就是整条腿**，
它的 `rts` 弹的是 caller 的帧，所以"从 `$6A87` 进、盯着 `$6AC8`/`$6B1C` 停"永远看不到停点（pc 会掉进 `$0000`）。
整调用用例改成**压一个返回桩**——`mos6502-core::Cpu::pull` 是**先 sp+1 再读** ⇒ `sp=$FD` 时返回地址在 `$01FE/$01FF`，不是 `$01FD/$01FE`；
逐指令用例从**循环头 `$6A90`** 进（那里没有融合臂，走 `generated::dispatch`）。
门禁：semantic lib **293**（274+19）／domain lib **300**（不动）／集成 `golden`·`smoke`·`tape_digest` 各 1／fmt 净／clippy 本批文件 0 新告警。
本批**不**证明：`$42F5` 窗口 5 字节步长归谁（炮弹记录是 9 字节宽，仍是开放归属）、尾巴推的破片体（P70b 的事）、一帧内页面新鲜度、`$81` 屏门作为域契约。

**—P74b 落地（`$81` 的来源：炸弹每槽两遍精灵 `$69E3-$6A11` 进域；`domain_bomb_screen_tests` 11 例）**：
P70b 起 `bomb_detonation_step` 就一直收 `video_contact: [false; BOMB_SLOTS]`，文档写着"接触判据不在域契约里"；P74a 画完了腿，本批画**调用腿的那个人**，把那个输入变成域自己算得出来的东西
（新增 `Screen::bomb_pass`＝`$6A87-$6AC7` 的 2 列 × 4 行合并＋接触报告；`bomb_sprite_passes`＝`$69E3-$6A11` 的每槽两遍，返回每槽的 `$81`）。
**降格的是缺口的形状**：从"域里没有任何契约能算这个输入"缩成"tick 不带页面"——`clock::tick` 仍交 `[false; BOMB_SLOTS]`，注册在案。
证到六条：① **旗是每槽清的**（`$69DF lda #$00`／`$69E1 sta $81` 在 `$6A7E`/`$6A83` 槽循环**内部**），读数点取 **`$6A12`**（画遍之后第一条指令，早于 `$6A15 dec $7F`，更远早于只有 `y >= $9B` 才走得到的 `$6A65 ldy $81`）；
两槽共用一页，**不**共用一旗。② **擦除遍举不了旗**：`old_status != 0` 时在 **old 三元组**上画、且 `$7F` 闩是清的（`$69DB`），同一条腿同样八个字节，问题的答案一样，旗就是不举。
③ **画遍用的是运动前的三元组**：`$6A03`/`$6A08`/`$6A0B` 在 `$6A17-$6A5E` 之前读，所以能引爆一次落下的那颗"亮"永远在记录后面一帧——两个字节把这层意思钉死：点亮**精灵顶行**（只有运动前的画遍会碰）⇒ 举旗且引爆；点亮**再往下四行**（只有运动后的下一帧会画）⇒ 不举旗不引爆。
④ **槽与槽通过页面耦合**：`$6A7E`/`$6A83` 先跑槽 0，槽 1 是在槽 0 刚写过的页面上合并的——暗页、两槽同一三元组 ⇒ 机器读 `[false, true]`；把邻槽置空 ⇒ `[false, false]`。
⑤ **擦干净是真的擦干净**：old 精灵八字节擦完复原、只剩新精灵八字节，整页 8 KiB 与域逐字节相同。⑥ **帧配方写进文档**：两遍（读运动前）→ `update_bombs` → `bomb_detonation_step`（读运动后 `y`）；顺序是机器的，先运动再画＝画错行也测错行。
契约边界：`bomb_pass` 在"精灵最后一行出了 192 行表"和（经 `xor_draw`）"字节出了页面"时 panic，帧序号 ≥ 7 也 panic——因为 **`$6BC7` 恰好在 `$6BCE` 处用完**，帧 7 读到的是把精灵字节当游标；机器两道守卫都没有（`$6A90` 直接拿 `$77` 变址，P74a 的深行就是这么写进去的）。
夹具账（一次调试的代价）：`$6B49` 起那九个字段**每个只有两字节**，按"九个并行数组"想当然地用步长 4 清零，会顺手写掉 `$6B5B/$6B5C`＝**`bomb_dx` 的头两项**，于是炸弹直着掉、域在帧序号上开始不一致——记录块是 `$6B49..=$6B5A`，`boot()` 里写明。
门禁：semantic lib **304**（293+11）／domain lib **300**（不动）／集成 `golden`·`smoke`·`tape_digest` 各 1／fmt 净／clippy 全 crate **31**＝基线、指向本批文件 **0**／`cargo doc -p sabotage-domain` **20**＝基线。
本批**不**证明：一帧内的**页面新鲜度**（P71 帧级喂入在飞的那件事）、腿里的 `$42F5` 击杀扫描（P74a 的事，本批每个用例都先断言那窗口是空的）、引爆推出去的破片体（P70b 的事）、以及"tick 已经带页面"（它不带）。

**—P74c 落地（页面进帧模型：`$69D6-$6A86` 整条炸弹帧一次调用；`domain_bomb_frame_tests` 5 例＋domain 侧 2 例）**：
P74b 把帧配方写在文档里，本批把它变成函数并让帧真的带上页面——`bomb_frame_with_screen`（两遍→运动→引爆尾，跑在 caller 交来的 `Screen` 上，返回 `$6CD7` 与每槽的 `$81`）
＋ `clock` 的两个带页入口 `tick_with_screen`／`update_game_with_screen`。**五年来那条注册分歧第一次有了"另一条路"**：`bomb_detonation_step` 要的 `video_contact` 不再由 caller 编，页在帧内就算出来；无页的 `tick` 仍交 `[false; BOMB_SLOTS]`，分歧从"域里"搬到"那一条入口上"。
证到五条：① ★**三段拆分＝机器的那一帧**：机器把三件事**按槽交错**（`$69DD…$6A83` 把槽 0 的擦、画、运动、引爆跑完才轮到槽 1 的擦），域把每一段各自横扫两个槽。
六种帧形状下整页 8 KiB 逐字节相同，包括两个活槽共用列、以及一个已退休记录欠的那次擦除正好落在邻槽刚画完的字节上。可行性的三条理由写进函数文档并逐条有证人：运动只碰自己那条记录（全 `abs,X`）、页面只被两遍改（两遍仍按槽序）、共享的破片/RNG/游标 `$42E8` 仍是槽优先。
② **帧末的 `$81` 就是最后一个槽的答案**——循环每次迭代开头清旗（`$69DF`/`$69E1`），所以只有末槽画遍举的旗能活到帧末；槽 0 接触而槽 1 空转那一例里机器帧末读 0、引爆照样发生 ⇒ 引爆尾吃的是数组不是那个字节，这正是域"每槽一旗"读法从另一侧的样子。
③ **连跑四帧两页仍逐字节相同**：单次调用测不到这件事——擦除遍必须看得见上一帧画遍留下的东西。
④ ★**页面是状态，不是参数**：同一帧换一个全新的暗页跑，擦除遍会把上一帧的精灵**写到**暗像素上，画遍接着在重叠处报一次机器从没见过的接触 ⇒ 入口收的是 caller 长期持有的 `&mut Screen`，不是临时 buffer。
⑤ ★**算出来的旗在同一帧内被吃掉**：`$9B`-`$AB` 接触带里精灵底下有亮像素 ⇒ 记录退休，且它推的 `$FF` 由**同一帧**的 gun-timer 尾巴读走（炮角归零、破片、`$64` 重装、DEC）⇒ 帧末 `$63`；同一份快照在无页 `tick` 下这些一件都不发生。这两条并排就是那条分歧的形状。
方法账两条：**(a)** 语义后端把 `$69D6` 实现成**整条例程的融合臂**（它自己发 `jsr $6A87`）⇒ 一次 `step()`＝一整帧，页面/记录/`$6CD7`/`$42E8`/破片块/RNG/游标全可以逐字节对拍，不必再逐指令走；`sp=$FD` 压返回桩照旧（`Cpu::pull` 先 sp+1 再读）。
**(b)** 往既有测试模块里插用例时，锚点选在 `fn 名字` 那一行会**把上一个用例的 `#[test]` 抢走**——本批第一版就踩了：新用例跑起来了、老用例静默不跑、`domain lib` 读数仍是 300 而不是 302。现按 `#[test]` 计数校验（36 个）＋总数 302＝300+2 才认。
门禁（私有副本 `/tmp/apple-clone`，基准＝origin/main `705a758`，不含 Linnaeus 的在飞件）：**domain lib 302（300+2）**／**semantic lib 309（304+5）**／集成 `golden`·`smoke`·`tape_digest` 各 1／fmt 净／clippy 全 crate **31**＝基线、指向本批文件 **0**／`cargo doc -p sabotage-domain` **20**＝基线（首稿多出的那条 redundant-link 已改掉）／`check_generated.sh` 两 OK。
本批**不**证明：其他所有画页面的人（`redraw_gun`、炮弹/破片画、伞兵/飞机精灵、分数数字）都还在域外 ⇒ 域推进的那页是"只有炸弹在动"的一页；腿里的 `$42F5` 击杀扫描（每个用例仍先断言那窗口为空）；一帧两遍之间的**页面新鲜度**（仍在 P71／Linnaeus 名下）；以及把 `Screen` 塞进 `DomainSnapshot`（页面归 caller，快照仍然零 HIRES 字段）。

**—P74d-1 落地（击杀扫描进帧模型：域侧入口＋域单测 5 例；机器整帧证人在 P74d-2）**：
P74a 把腿里的 `$42F5` 扫描钉成机器事实，P74c 把帧交给页面，本批把那条扫描接进帧：`updates::bomb_frame_with_screen_and_scan(page, bombs, window, world)`，
页面侧补上它缺的那一半答案 `Screen::bomb_pass_contacts`（逐字节给出 `$7C`/`$7B`/`$77`，`bomb_pass` 是它的折叠）。域侧新类型 `ScanRecord`/`BombScanWindow`（8 槽×5 字节，`$42F5`/`$42F6`/`$42F8`
＋孪生 `$431D`），世界 `BombFrameWorld`（引爆世界＋分数＋音效对）。★**归属仍然不写死**：腿按步长 5 走 `$42F5`，而 `entities::Shell` 记录的跨度是 9 字节 ⇒ 从槽 1 起两张表对同一批字节的说法不可能都对，
`ScanRecord` 的注释把这条写成正面理由，而不是再造一份炮弹记录。

一次"画到一半被击杀"对**同一帧余下部分**的四条后果（逐条有域单测；每条都是任何"单遍"模块看不见的）：
① 这枚弹**照样进 `$6CD7`**——`inc $6CD7`(`$6A12`) 在 `jsr` 之后，而门 `$69FF` 在击杀之前就过了；
② `old_status` 留的是**击杀前**的状态（`$69FF` 在画遍前把 status 抄进镜像）⇒ 下一帧的擦除遍仍欠这枚已退休的弹一次擦除；
③ 运动照跑，方向取**重读**的 `$6A20 lda $6B51`（击杀已把它清零、bit7 清）⇒ **向左落的弹被击杀后，最后一帧向右走**；为此 `update_bombs` 的内部按槽片
   `integrate_bomb(bomb, gate)` 把"门读到的 status"与"运动读到的 status"分开成两个参数，其它调用方仍传自己的 status ⇒ 老行为逐字节不变（302→307 例全绿）；
④ 引爆检查照跑，而击杀**必然举 `$81`** ⇒ 在 `$9B` 及以下被击杀的弹同一帧再引爆一次：第二次 type-3 破片（引爆尾不付分、不写音效）＋ `$42E8 <- $FF`。
与 P74c 的三段拆分不同，本入口**按机器的每槽交错**直接写（槽 0 的遍/运动/引爆跑完才到槽 1），因为击杀把一次破片放进了画遍中间，此后共享的 RNG/分数/音效对/游标
不再处于"相位拆能随意重排"的位置；空窗口时两条入口逐字节相同（域单测钉住），所以接扫描是**加法**，不是对 P74c 的改写。

门禁：**domain lib 307（302+5）**／semantic lib **317**（含 Linnaeus 在飞的 8 例，本批零改动）／集成 `golden`·`smoke`·`tape_digest` 各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0**／
`cargo doc -p sabotage-domain` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：`$42F5` 窗口字节的归属；窗口之外还有谁读/写它们；机器整帧与域整帧的逐字节对拍（P74d-2 的机器证人）；擦除遍的接触只举不了旗也不扫描（`$7F` 清）这件事的机器侧复算；
以及页面其余画手仍在域外。

**—P74e 落地（分数数字画手进域：`do_draw_score` `$5C12-$5C9B` ＝ `Screen::score_pass`；击杀用例改**零豁免**整页对拍）**：
P74e-0 先把 P74d-2 记错的画手改判（那 13 个页面字节不是破片遍写的，是分数数字重绘），本批把判词变成域里的代码。`Screen::score_pass(Bcd16)` 逐条照抄机器：
`Y=#$11`、循环四次、每次 4×(`ROL $5BE0`;`ROL $5BE1`;`ROL A`) 从 16 位对里**高位 nibble 先出**、前导零抑制但个位必画、七行 `glyph[k] XOR page[base_k+Y]`；
**无跨调用状态** ⇒ "擦掉旧数字"就是拿旧值再跑一遍同一入口（XOR 自反），域里没有第二种操作。
★**七个绝对 base（`$3350/$3750/$3B50/$3F50/$23D0/$27D0/$2BD0`）在 192 行表里各自唯一命中 row 180-186**（跨了 8 行一组的重叠边界，所以 base 从 `$3F50` 跳回 `$23D0`）
⇒ 复用已钉几何 `hires_line(180 + k)`，不新增第二份几何；`SCORE_ROW_BASES` 仍留机器字面量做双向钉（域侧一条＋机器 RAM 侧一条用例）。
字形表**按机器的步长存**：`X = digit*8` 而每格只读七字节 ⇒ `SCORE_GLYPHS` 是 **79** 字节（`$5C9D..$5CEB`），不是 `10×7` 紧凑表；机器用例逐字节钉 ROM，
`$5CEC` 那格属擦除代码段故不比字节、改断言"它是擦除段起点"；非十进制 nibble **panic**（机器会拿 `X=15*8` 读到代码里去），panic 本身有用例。
接线只有一处：`bomb_shot_tail` 收 `&mut Screen`，加分走新私有 `increase_score_with_screen` ＝ **RNG XOR → 画旧 → SED 加 → 画新**（`$5BBE/$5BC4/$5BC7-$5BDB/$5BDC` 的原序）；
`increase_score` 拆成 `score_xor_rng` ＋ `score_add_bcd` 两块共用，**没有第二份 BCD 配方**，无页调用方（伞兵 `+2`、飞机/破片尾 `+5`）行为逐字节不变。
★**"13"从抄来的数变成算出来的数**：域单测与机器用例各自从字形表＋抑制规则独立推一遍——十位 `4`→`6` 七行全异＝7 字节，个位 `2`→`1` 只在两字形同为 `$08` 的那一行（零基第 4 行）相同＝6 字节 ⇒ **7+6=13**；
机器侧那份还把**预测地址集合**与 `record_page_debris` 量出来的集合**逐元素相等**比（不是只比个数）。
harness 的豁免口子随之降级：击杀类用例的 `lockstep` 从 `assert_matches_beyond` 换成 `assert_matches` ⇒ **整页 8 KiB 零豁免**逐字节相同；
`DomainSide::assert_matches_beyond` 的文档改成"只给还没建模的画手用，用之前先问是不是真没建模——P74d-2 就是在这一步猜错了"。
门禁：**domain lib 313（307+6）**／semantic lib **328（327+1）**／集成 `golden`·`smoke`·`tape_digest` 各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0**／
`cargo doc -p sabotage-domain` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：`reduce_score`（`$5BE6`，两次调用）与 `init_game`（`$5CEC` 开局画分数）那两条路的页面后果——那些帧还不带页面，所以数字只在被炸弹击杀挪动过的地方是活的（开局/扣分组仍属未建模画手）；

**—P74f 落地（退休那一步的页面跨帧账：击杀与引爆都欠下一帧一次擦除，只欠一次）**：
P74c 的四帧对拍里"待擦除的那一格"是人手工摆的 `retiring` 槽，擦除是**输入**；本批把退休改成**帧内事件**（击杀／引爆），欠账与还账都在帧模型里跑，两边各连跑 3–4 帧再逐字节比——这是页面新鲜度在"实体死亡"这一格上的证据。
两条新用例（都在语义侧，域侧零改动）：`domain_bomb_scan_tests::a_killed_bomb_owes_next_frames_erase_and_pays_it_once` 与
`domain_bomb_frame_tests::a_detonated_bomb_owes_next_frames_erase_and_pays_it_once`（后者走无扫描窗口的 `frame()`，所以不含击杀也不动分数）。
★两边共用的判据形状是三段：**整页零豁免**每一帧 + 下一帧页面动过的地址集合**恰好等于**上一帧画下去的那 8 字节精灵足迹 + 再下一帧**一动不动**。
足迹的地址不是手写的，是从机器读的 `$6B4F/$6B4D/$6B4B`——运动步在积分**之前**把"本帧画在哪"抄进这三个字段，所以"擦的是上一帧画的那张"由**同一步内的先后顺序**决定，而不是由字段名决定；引爆那条还要先给绘制遍一次接触（点亮足迹，见 `the_contact_band_needs_a_page_to_detonate`），
代价是这些格子的合并变成抵消，于是本批只钉"哪一帧动了哪些地址"，字节值交给整页对拍钉。
门禁：**semantic lib 330（328+2）**／domain lib 313（本批零改动）／集成三件各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic` 指到本批两文件的告警 **0**。
本批**不**证明：清账的站点（擦除遍不写 `$6B49`；候选是 `$69F9/$69FC` 那次 `status → old_status` 镜像，帧 2 它读到 0，但本批只在页面上钉"只欠一次"）；引爆足迹重叠后的**字节值**；破片自身的擦除/绘制跨帧；`reduce_score`/`init_game` 的页面后果；伞兵/飞机/炮弹画手的跨帧新鲜度。
`$41E8` 尾在帧内的位置；破片画遍 `$52EE`/`$5420` 本身在别的帧画什么（P74e-0 只证它不在那一帧）；`redraw_gun` 与炮弹/伞兵/飞机画手；`$42F5` 窗口字节归属；页面新鲜度（P71）。

**—P74g 落地（分数画手脱离帧模型单独调用：100 个分数逐个整页零豁免 ＋ 前导零阶梯 ＋ "再画一次就是擦"被量出来）**：
P74e 的画手是在**一个击杀帧**里被验的——一个分数、一次 `+$19`、动了 13 个字节，画手自己的规矩是从那一次里推出来的。本批丢掉帧：暗页、poke `$42EB/$42EC`、`sp=$FD` 且在 `$01FE/$01FF` 摆好返回桩、`pc=$5C12`，直接按游戏的方式调 `do_draw_score`，然后扫输入空间。
一个 `step()` 跑完整条例程是合法的，因为 `$5C12` 是后端 `semantic_routines.rs` 的 routine 级融合臂，而该臂⇄`generated.rs` 指令流的等价由 `routine_equiv_tests`（`entry: 0x5C12`：`zero`/`one`/`ninety-nine`/`max-bcd`/`all-ones`/`random0..2`）钉住——**等价钉在那儿，本模块（`domain_score_draw_tests`，4 例）钉的是域与那条例程在输入空间上的一致**。
★四例分别钉住：**(1)** 十个值 × 十个值＝**100** 个分数，逐个**整页 8 KiB 零豁免**逐字节相同（`cases` 由循环计数并断言为 100，末尾另断言页面非全暗，防"两边都空所以相同"）；
**(2)** 前导零抑制一次只加一列：`($00,$00)`→7、`($01,$00)`→7、`($10,$00)`→14、`($00,$01)`→21、`($00,$10)`→28 字节，且零分那个唯一例外被钉到地址级——亮点集合恰好是 `SCORE_ROW_BASES + $14` 七处、逐行等于 `SCORE_GLYPHS[row]`；
**(3)** "擦掉旧数字＝同一入口再跑一遍"从推导变成**读数**：第二次调用**不清页**，同分再画后整页非零字节恰为 **0**（域侧同理），因为 `$5BE2` 每次入口清零 ⇒ 无跨调用状态 ＋ XOR 自反；
**(4)** 非十进制 nibble（`$42EB=$A5` ⇒ 十位取 index 15，`X=15*8`）先断言这条读**确实**越过表尾 `$5CEC`，机器把 RAM 字节照画（个位照常），域侧选择 **panic**——本例钉的是"那个 panic 有机器依据"。
★口径：`Bcd16::new(lo, hi)` 的 `lo = $42EB` 是**右边两位**、`hi = $42EC` 是左边两位 ⇒ 列映射 `$11←hi>>4`、`$12←hi&$0F`、`$13←lo>>4`、`$14←lo&$0F`。
门禁：**semantic lib 334（330+4）**／domain lib 313（本批零改动）／集成三件各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 指到本批文件 **0**（顺带清掉本模块 6 处 `useless_conversion`）／`cargo doc -p sabotage-domain --no-deps` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：★只钉了画手本身——`reduce_score`（`$5BE6`，每开一火扣 1，两次调它）与 `init_game`（`$5CEC` 开局画分数）仍无带页面的路径；融合臂等价不在此重复；`SCORE_GLYPHS` 在域里是开机快照、机器那张表在 **RAM**（逐字节相同由 P74e 的 `domain_screen_pin_tests` 钉）；伞兵/飞机/炮弹/`redraw_gun` 画手、`$41E8` 尾、`$42F5` 归属、页面新鲜度（P71）照旧在域外。

**—P75a 落地（扣分腿带上页面：`reduce_score` `$5BE6-$5C11` ＝ `reduce_score_with_screen`，`FireWorld::screen` 让开火自己画/擦）**：
P74g 钉的是画手，剩下的问题是"谁调用它并把页面带进来"。本批接上机器的第二条腿——每一发炮弹扣一分的那个 `JSR $5E7B`。
★它不是 `increase_score` 去掉符号：`$5C04 BCS` 借位时 `$5C06-$5C0D` 先把 `$42EB/$42EC` 写成 `$00/$00`，`$5C0E` 才画 ⇒ **钳位在第二遍画之前**，页面上留下的是零分记分板而不是负的中间值；这正是照反汇编抄域实现最容易写反的次序，所以本批把"借位"当成独立的页面判据来量。
域入口 `reduce_score_with_screen(page, score, delta)`＝画旧 → `subtract_score_clamped` → 画新，**不接 RNG**（`$5BE6` 体内没有任何 RNG 写，与 `increase_score` 的 `$5BBE` 成对）。
接线用 `FireWorld::screen: Option<&mut Screen>`：`Some` 走该入口，`None` 走原来那条 `subtract_score_clamped`，两边共用同一份算术（域单测把 4×3 对分数/减数逐个钉成相等）；`clock::tick` 的 `fire_shell_now` 传 `None`，整帧读数一字未动。
★语义侧 6 例（`domain_score_reduce_tests`）按游戏的方式调它（A＝减数低字节、X＝高字节，返回桩摆好）：两条各 100 对的扫描（100 个分数各减 1／一个分数减 100 个减数）整页 8 KiB 零豁免逐字节比且**分数对一起比**；
两种起点——**暗页**（两遍画都留在页面上，对算术最严）与**活页**（先用机器自己的 `$5C12` 把旧数字画上去再减 ⇒ `$5BEC` 真的是擦；种子取自机器而非域，避免自证）；
借位用例的亮点集合**恰好**是 `SCORE_ROW_BASES + $14` 七个地址；减数为 0 时暗页仍是暗的（例程总是画两遍）；接线证人——给 `fire_shell_step` 一面页并先播旧数字，一火后页面恰等于新数字的渲染、连开两火仍是第二帧的数字；两道早退（`$42E8` 门／满膛）都在 `$5E7B` 之前 ⇒ 不画也不扣。
门禁：**domain lib 316（313+3）**／**semantic lib 340（334+6）**／集成三件各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 指到本批文件 **0**／`cargo doc -p sabotage-domain --no-deps` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：`init_game`（`$5CEC`）开局画分数的页面后果；伞兵/飞机/炮弹/破片加分腿仍走无页 `increase_score`；`clock::tick` 整帧仍不带页面；★开火帧的**整页**对拍仍做不到——`$5E5B-$5E67` 枪口闪是未建模画手，故机器侧证据用直接调用而非整帧；`redraw_gun` 与其余画手；`$41E8` 尾；页面新鲜度（P71）。

**—P75b 落地（枪口闪进域：`$5E5B-$5E67` ＝ `muzzle_flash_pass`，开火帧第一次**整页零豁免**对拍，并扫遍 49 个合法枪角）**：
P75a 留的话是"开火帧的整页对拍仍做不到——`$5E5B-$5E67` 枪口闪是未建模画手"。本批补上这一个画手，于是那条判据第一次成立。
机器侧：`$5E45/$5E50` 用 muzzle 的 y_hi 查 `$4D5E/$4E1E` 组出页指针（三次 RNG 混正是骑在这两次读上，所以混与画同属一条腿），`$5E5B LDA $42F6,X`/`$5E5E TAX`/`$5E5F LDY $4EDE,X`/`$5E62 LDA $4FF6,X`/`$5E65 EOR ($76),Y`/`$5E67 STA ($76),Y` ⇒ **单字节 XOR 一个像素**，之后无人再读。
域入口 `muzzle_flash_pass(page, x_hi, y_hi)` ＝ `page.xor_draw(Screen::pixel_addr(y, x), &[x_pixel_mask(x)])`：**复用**记分板遍与炸弹遍的几何，域里没有第二份行表；`fire_shell_step` 在三次混之后、声音尾之前调用它（`screen` 为 `Some` 时）。
★语义侧 `domain_fire_frame(name, seed, page)`（从 `diff_case` 抽出，旧 8 例仍走 `None`）之后：`a_fire_frame_draws_the_muzzle_and_the_scoreboard_and_nothing_else` 两侧都从**暗页**起跑整帧、**整页 8 KiB 零豁免**逐字节相同；
`every_aimed_gun_angle_fire_frame_draws_only_the_muzzle_and_the_digits` 把同一条判据扫遍 `4..=52` **49 个枪角**（行／列／位与 RNG 链逐角不同）全绿——不是为单个角调出来的。
★顺带被量出来的是记分板的 parity 性质：本帧 `$3412 → $3312`，`$5BEC` 擦掉本帧第一遍画的数字、`$5C0E` 画新的 ⇒ 未变的那三列**正好抵消**，页上亮点恰好＝变化那一列的 7 行字形 ＋ 枪口 1 像素＝**8 字节**（等号断言）。
域单测三例把"页面只是页面"钉死：`a_page_changes_no_fire_state_at_all`（5 个枪角上 `Some`/`None` 两路的 records／RNG／分数／声音逐字节全等，页面足迹恰为那一个像素）、`the_muzzle_flash_lights_exactly_one_pixel`（差集恰为单地址、值＝记分板字节 `^` 掩码）、`the_muzzle_flash_is_a_parity_draw`（同位再画回到暗页，接触答案翻转）；另有 `the_muzzle_screen_pointer_is_the_hires_row_table` 把"开火腿的指针＝行表"钉在被依赖处。
P75a 的接线证人 `the_fire_leg_pays_its_scoreboard_through_a_page_it_is_given` **预期被升级**：一火后页面＝新数字 **＋枪口像素**，预期由枪口表＋行表＋掩码律算出（不调 `muzzle_flash_pass`，避免自证），两火之后同位第二闪把第一闪擦掉。
门禁：**domain lib 319（316+3）**／**semantic lib 343（340+3）**／集成三件各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 指到本批文件 **0**／`cargo doc -p sabotage-domain --no-deps` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：★"开火腿是这一帧唯一的画手"只属于这张种子（`$4263=0` 关 `update_shells`、`$42E8=0`、`redraw_gun` 空转），不是整局每帧的性质；伞兵／飞机／破片／`redraw_gun`／`init_game` 画手仍在域外；`clock::tick` 整帧仍不带页面；页面跨帧新鲜度（P71）未做；枪口像素与字形**重叠**的分支（行 `$9C` 对 180-186）在本种子里不存在，故未测。

**—P76a 落地（开火帧跨帧跑起来：12 帧每帧整页零豁免 ＋ "枪口闪没有橡皮擦" ＋ 消抖节奏是域预测出来的）**：
P75b 的整页零豁免只覆盖一帧。P76a 把同一条判据跑成**帧序列**：`seed_machine` 播种一次，之后 12 帧之间什么都不重置——shell 板、RNG 词、分数对、`$42D8` 消抖计数器与页面全部由帧自己往下带，每帧结束都把整页 8 KiB 零豁免比一遍。零生产代码改动（只在测试侧把已有域入口按帧重播成 `FireRun`）。
★**每帧改动的地址集合是预测出来的**：开火帧＝"个位列两个字形逐行不同的那几行"（读 `SCORE_GLYPHS` 现算：`4→3` 差 7 行、`3→2` 差 4 行）＋枪口那一个像素；不开火的帧**改动集合恒为空**（第 2-6 帧、第 8-12 帧）。
★**枪口闪没有橡皮擦**：第 1 帧点亮的掩码位在第 2/3/4/5/6 帧**一直亮着**——机器里没有任何例程去擦它——直到第 7 帧**同一枪角的下一发**再 XOR 一次才灭。这条已经写进 `muzzle_flash_pass` 的入口契约：跨帧持有页面的调用方必须把闪光一起持有，域里**不存在**"清效果"这一步；任何把页面当每帧重建的画法都会把它画丢。
★**节奏是预测不是巧合**：`$42D8` 逐帧读数 `0B 09 07 05 03 01 0C 0A 08 06 04 02` 与域侧 carry 的计数器逐帧相等，开火帧号是域自己数出来的 `[1, 7]`（按住不放＝每 6 帧一发）。
门禁：**semantic lib 346（343+3）**／domain lib 319（本批零改动）／集成三件各 1／fmt 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 指到本批文件 **0**／`cargo doc -p sabotage-domain --no-deps` **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：★12 帧仍只属于这张种子（`$4263=0` 关 `update_shells`、`$42E8=0`、`redraw_gun` 空转；`$42D7` 播种后置 2 之后自行递增），"这 12 帧里没有别的画手"不等于第 13 帧以后也没有；两发之后那一列的字形差值没再单独预测；`clock::tick` 整帧仍不带页面；真帧里第三个 `check_button` 调用（`$4135`）下的消抖节奏属 `domain_button_tests`；页面新鲜度的其它画手（伞兵/飞机/破片/炮弹）照旧未做。

**—P76b 落地（跨帧判据推到 90 帧并量出边界：八发之后满膛 ⇒ 页面整帧静音）**：
P76a 自己写明"只跑到 12 帧，第 13 帧以后会不会冒出未建模画手没测"。P76b 去量这条边界：同一张种子跑到 **90 帧**，每帧结束问一次整页 8 KiB 零豁免。
★判据跑得比预期远——**90 帧每帧都相同**，从头到尾没有一字节是机器动了而域没画的："这帧只有开火腿在画"不是 12 帧的运气。
★**边界由玩法给出**：这张种子关着 `update_shells`，弹道记录永不自行空出 ⇒ 八发（`$42F5` 八个槽）用满之后，每次开火请求都在"找不到空槽"那一支**早退**，而早退在枪口画与 `JSR $5BE6` **之前** ⇒ 不闪、不扣分、不画；量出来是第 46 帧之后 **44 帧改动集合恒为空**。P75a 那句"每一发弹扣 1 而不是每一帧扣 1"因此从单帧读数变成**跨帧的平台**。
★**帧号是推出来的**：开火帧 `[1, 7, 14, 20, 27, 33, 40, 46]`，间隔在 6/7 之间交替（取决于消抖计数器在这一帧的哪一次 `check_button` 调用上归零），测试里没有任何观测来的帧号常量。
★**一条更耐改的全局包含判据**：90 帧里每个被动过的字节要么在记分板四列（行 180-186 × 列 `$11`-`$14`）之内，要么就是枪口那一个像素——不依赖字形差值预测。
★八发之后页面本身也是读数：闪光位为暗（八次 XOR 成偶数，**不是被擦干净**），而第八发的记分板数字仍在页面上（非空断言）——"抵消"与"清空"在页面上长得不一样，钉的是前者。
门禁：**semantic lib 347（346+1）**／domain lib 319（本批零改动）／集成三件各 1／fmt 净／clippy 指到本批文件 **0**／`check_generated.sh` 两 OK。
本批**不**证明：★"九十里无外人"只属于这张种子（关掉弹壳运动、枪座重画、伞兵/飞机生成），真实帧里那些画手一定会来；满膛平台是 `$4263=0` 的产物，正常帧里记录会退役、平台不出现；八发之后的记分板具体数值未逐位预测；真帧三个 `check_button` 调用下节奏不同；`clock::tick` 整帧仍不带页面。

**—P77a 落地（弹壳自己的两遍像素进域：`$5ECA` 擦＋`$5F9B` 画＝同一个 `shell_pixel_pass` ⇒ 页面新鲜度在这条入口里没有立足处）**：
P68 起 `update_shells*` 一族就一直把这两遍写在门外（文档原话："两遍都不在域内"）。P74a/P74e 把炸弹与记分板的画手收进来之后，弹壳是**每帧都在动页面的第一个高频画手**，这笔欠账挡在"页面进帧模型"前面。本批收了：`shell_pixel_pass(page, x_hi, y_hi)` 一条函数同时是 `$5ECA-$5ED0`（`@EraseShell`）与 `$5F9B-$5FA0`——`LDY $4EDE,X` / `LDA $4FF6,X` / `EOR ($76),Y` / `STA ($76),Y`，一条地址律（`pixel_addr`）一次合并（`xor_draw` 的一字节精灵，与 `muzzle_flash_pass` 同族），两遍只差索引来处：擦读**记录**（`$5EB6 LDX $42F6,Y`），画读 `$7D` 与**闩锁**，所以落在终点格。帧的第六个参数从闭包改成 `FrameFeed`：`Resolver`（外来答案，**不画**）／`Page`（页面在例程手里，探针 `probe_pixel` 与两遍写在同一份字节上）。新入口 `update_shells_with_page`。
★**暗页上"擦"＝点亮，而退役不收回**：`$5FBB` 只写记录，那一次画在 `break` 之后 ⇒ 从顶部退役的弹在**出发格留一个亮点**。测试把它当预期页面钉住，不是当例外豁免。
★**整数字节步长为 0 的弹＝页面"静音"但不是没画**：擦与画同格 ⇒ 各 XOR 一次后页面回到起手值。暗页/亮页两组用例都必须跑，才把"抵消"与"没画"分开——这正是 P76b 那条读数在弹壳侧的对应物。
★**P71 页面新鲜度第一次有了结果相反的域内证人**（不再只是统计）：**擦除格恰好就是探针格** ⇒ 暗页上是弹壳自己的擦把 gate 打开。同一条记录喂 `update_shells_with_page` ⇒ 伞兵被剥 chute（`status←$FF`）、弹退役；同一条记录喂 `update_shells_with_screen`（入口快照）⇒ 什么都不发生。入口快照为何不能跨步骤用，从"P72b 文档里的一句警告"变成一条被断言的行为差。
★**量具自纠（本批最贵的一条）**：播种里把 `$5000-$6000` 整段当破片池清零，**顺带清零了 `$4FF6` 起的 `xc_to_pixel`** ⇒ 机器读到掩码 `$00`、两遍谁都不画、于是**双向都绿**（读数 `col[16]=03` `mask[16]=00`、页面改动集合为空、而记录确实在动）。破片池真头是 `$5850`（14×12）；现在清零只从池头开始，并在任何用例跑之前断言 `xc_to_pixel[16] != 0`。**教训入档**：任何"清空一片 RAM"的播种，必须先断言这片 RAM 里没有被查表——否则对拍的两个方向一起失效。
门禁：**domain lib 323（319+4）**／**semantic lib 352（347+5）**／集成 `golden`/`smoke`/`tape_digest` 各 1／fmt `--check` 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 指到本批文件 **0**／`cargo doc -p sabotage-domain --no-deps` warnings **20**＝基线／`bash tools/check_generated.sh` 两 OK。
本批**不**证明：★`update_shells` 仍在真帧门外（`$4263` 关着）⇒"整页由这条入口解释"只在**只放弹壳**的种子里成立，真实帧序里它和开火/炸弹/破片画手同框（＝P77b 要放开的闸门）；命中尾巴（`ShellTails`）仍只配 `Resolver` 不配页面，所以"带页面的弹壳帧"目前**不含击杀**；`$5F9B` 只在预算耗尽且未退役那一支画，边界退役（`x_hi==0`／`y_hi>=$BE`）不画第二遍——已钉，但只覆盖 fixture 触到的路径；`redraw_gun`、`init_game`、伞兵/飞机/破片画手照旧在域外；`clock::tick` 整帧仍不带页面。

**—P77b 落地（弹壳腿【P77n 术语：帧体内的弹壳段】进真帧：`$4263=1` ⇒ 帧模型第一次同时持有页面与命中尾巴）**：
P77a 把两遍画法建进例程，却把例程留在帧门外（`$4263` 关着）。本批放开这道闸门：`clock::frame_body` 只要持有页面，弹壳腿就跑 `update_shells_with_page_and_tails`＝`$5EAC` 的整体——运动、两处边界退役、逐步 `$5F70` 探针、有序 parity 测试、尾巴的记录外写入、`$5ECA`/`$5F9B` 两遍一格画，全部落在帧持有的那份字节上。`shell_frame` 从来就把 tails 与 feed 当两个独立参数，此前两个入口各缺一半只是因为调用方手里没有另一半。
★**`IncreaseScore` 不是纯算术**：`$5BC4` 在 `ADC` 之前画**旧值**、`$5BDC` 之后画**新值** ⇒ 记分 tail 在持页帧里按 tail 自己的时刻重画 scoreboard 数字（`tail_score` 按 feed 分流：`Page` 走 `increase_score_with_screen`，`Resolver` 走 `increase_score`）。同一条 fixture 两条喂法的**状态逐字节相同**（记录/破片池/RNG/分数/音效/游标），页面差别的只有数字。
★**parity 腿自己写目标记录的 `status`（有无尾巴都写），`ShellTails` 只管记录之外**（burst/sound/score/RNG/游标）⇒ “带页面不带尾巴”的帧＝把伞兵打死却不计分、不响、不炸，那是任何真帧都不会到达的状态；域内单测把两侧一起钉住，这也是帧模型必须成对传入的理由。
★**flier 精灵窗口是 RAM 解析的结果**（`flier_addrs $641F` ＋ `flier_bmp_off $6418[old_x_pixel]`，40 字节 ×4 槽），域不能从记录重建 ⇒ 变成 `PageFrame` 的显式输入，并且**故意不提供零值默认**：P77a 那条“静默零输入让对拍双向同时变绿”的教训直接落进 API——空场必须用 `PageFrame::no_fliers` 明说，前提写在名字里。
★**真帧读数（3 枪角 `$20`/`$0C`/`$34` × 40 帧）**：39/40 帧有弹在飞、**40/40 帧页面被改**、5–6 次退役；逐帧整页 8 KiB **零豁免**相同，且整份 `DomainSnapshot` 逐字段 `diff_fields` 为空。这是第一次有**每帧都画**的高频画手在帧模型里跑，且判据不是单帧而是 40 帧连续。
★**对偶读数把旧缺口从“文档声明”变成“被计数的差距”**：同一种子跑不带页面的 `tick` 24 帧，域侧页面恒等第 0 帧，而机器 **24/24 帧都在画**（16 字节被动过）。
门禁：**domain lib 325（323+2）**／**semantic lib 354（352+2）**／集成 `golden`/`smoke`/`tape_digest` 各 1／fmt `--check` 净／clippy `-p sabotage-domain --all-targets` **0** 且 `-p sabotage-semantic --all-targets` 只命中本批未触碰的两个既存文件／`cargo doc -p sabotage-domain --no-deps` warnings **20**＝基线／`bash tools/check_generated.sh` 两 OK。
本批**不**证明：★三张种子仍把伞兵/飞机/炸弹/破片清空、`$42D6`/`$42D7` parked 在 `0xc8`、`$42E8=0`、三个枪角字节相同使 `redraw_gun` 空转 ⇒“整页由开火＋弹壳两条腿解释”只在这三张种子里成立，真帧里的伞兵/飞机/破片/枪座画手何时进场仍未量；★flier 窗口取的是 `no_fliers`（前提＝记录为空），所以真帧里 `$68C2` 的 flier parity **一个字节都没有真正读过**；`tick_with_screen`/`update_game_with_screen` 第三参由 `&mut Screen` 改成 `&mut PageFrame` 是调用点破坏性变更（仓内 3 处已跟改）；`domain_tick_frame_tests` 的 8 种子自然玩法仍走 pageless `tick`，那族 registered divergence **没有**被这条入口闭合；`init_game`（`$5CEC`）、`redraw_gun`（`$4624`）与伞兵/飞机/破片画手照旧在域外。

**—P77c 落地（枪座重画进域并进帧：`redraw_gun $4624-$469C` ⇒ `Screen::gun_swing_pass`＋`$4157`/`$6C0B` 两站点）**：
P77b 之后"整页由域解释"最大的缺口是那张**会自己动**的图：`$41A1` 一认定 paddle 动过，`$41CA` 就转枪，下一帧 `$4157` 必画。本批把这张图建成域内页面入口（`gun_sprite_index`＝`GUN_ROW_OFF[angle]/2`；`gun_swing_pass`＝12 行 × 4 列把 `old^new` 的 band 走一次 `xor_draw`，窗口＝行 `$9D..$A8` × 列 `$11..$14`，与记分板同列），并把 `$469D`／`$46D5`／20 张 48 字节窗**逐字节从机器读回**（可重生成，非抄写）。
★**一趟存储同时是擦和画**：`lda (old),y / eor (new),y / eor (page),y / sta (page),y` ⇒ 页面永远只承载两个姿态的**差**，不存在"枪已擦掉"这个可被帧内任何东西观察的中间态。口径要说准：**融合臂 vs 先擦后画两遍在页面末态上不可分辨**（XOR 交换律，等价性已单独断言）；被逐字节否证的是**把"擦"建模成"把窗口清成 0"**——预亮页面下的 `cleared` 反例与机器不符。
★**angle 0 自己没有图**：`gun_addrs` 第 20 项＝`gun_erase`（`$46FD`，48 个 `$00`）⇒ 进 0 纯擦、出 0 纯画，垂直姿态归 `draw_gun_base`（`$6C31`，域外）。56 个角度双向窗口对机器整页断言。
★**`beq` 少写的字段是 latch**：`old==new` 时不写页面也**不写 `$42E9`**——这条在页面末态上完全不可见，只有 latch 字节能当证人。
★**表的规律不是法则**：`GUN_ROW_OFF[51..=55]=$22,$22,$22,$24,$24` ⇒ 末段只有 2 个角度换窗，`(angle/3)*2` 从 54 起错且对 angle 0 沉默（已作断言）；相邻角度常同窗 ⇒ 整趟写 48 字节的零差。
★**接帧第一次跑就否证了一条既有判据的前提**：`a_fall_through_the_tick_leaves_the_page_exactly_as_it_found_it` 从第 2 帧起页面多 48 字节（56 vs 8）——`DomainSnapshot::default()` 的 `paddle_prev=[0,0]` 让 `$41A1` 把**第一次**读数（`paddle_count=0`→`$34`）判成真移动 ⇒ 枪自己转起来画自己。修法是显式中性 paddle，并把口径写进测试：**"页面上只亮着 X"从 P77c 起必须写明 paddle 前提**。
★**两个站点＋闸门语义**：`$4157` 只在 `$42E8==0` 时放行（先 `gun_swing_pass` 再写 latch），explode 边缘 `$6C0B` 在角度归零后跑一次纯擦；timer 非零的那 `$64` 帧里机器 `BNE` 把整段跳过 ⇒ 既不 XOR 也不写 latch，被击毁的枪座因此在页面上保持擦除状态直到 timer 走完（`GunTimerWorld` 新增 `screen: Option<&mut Screen>`）。
门禁：**domain lib 327（325+2）**／**semantic lib 359（354+5）**／集成 `golden`/`smoke`/`tape_digest` 各 1／fmt `--check` 净／clippy `-p sabotage-domain -p sabotage-semantic --all-targets` 我名下 **0**（22＋19 条命中本批未触碰的 `domain_turret_input_tests`／`domain_frame_head_tests`）／`cargo doc -p sabotage-domain --no-deps` warnings **20**＝基线／`bash tools/check_generated.sh` 两 OK。
本批**不**证明：★`draw_gun_base`（`$6C31`）在域外 ⇒ 纯擦之后那个底座没人补画，"页面枪座像素完整"只在上一帧也亮着枪的种子里成立；★**无自然玩法跨帧证据**——`domain_tick_frame_tests` 的 8 种子仍走 pageless `tick`，那族 registered divergence 未被这条入口闭合；本批整页零豁免的形状是**逐角度单帧**（56×2 双向＋预亮页面＋explode 单帧），不是帧序；★paddle 默认态自转这件事只在单帧钉住，多帧里它与 `$42DF` latch 的交互未量；`init_game`（`$5CEC`）与伞兵/飞机/破片精灵照旧域外。

**—P77e 落地（页面进帧闭合 $81 炸弹族：8 种子 × 120 帧状态族零分叉＋页面漂移构造性归因＋explode 边缘脏页擦除逐字节同表）**：
P74a 给了页面第一个可机器验证的写入者之后，本批回答用户提的转折点——页面是否已开始承担**状态**职责。同一 8 种子从 pageless `tick` 换到 `tick_with_screen`＋`PageFrame`（页面 frame 0 从 RAM 种子一次、之后纯域演化，flier 窗口经 P77d 的 `flier_windows` 每帧从 RAM 解析）。
★**头号证据：状态族闭合**——P49 每种子 frame 38 的那条 registered divergence 在这条入口下**消失**：8 种子 × 120 帧每个帧边界 `diff_fields` 全空。弹在亮地形上触发 `$81` 提前引爆后，`$42E8=$FF` 边沿/枪角 latch/破片/RNG 级联两侧逐字段同步，无一条字段漂移。Screen 自此不只是碰撞探针的数据来源，而是爆炸**为何发生**的因果链一环。
★**漂移归因是构造性的**：差异字节按"域的帧是否写过它"（touched）分为 domain debt（223-877 字节·帧，全部落在 13..48∪57..168 的弹-地带的断言内）与 foreign（6921-9963 字节·帧）；foreign 的三大块（旋翼 5-12、flier 49-56、底座 169-174）各对应一个已指名的域外画手，其中 **169-174 带已反解到 `draw_gun_base $6C31`**＝6 行（表 `$4D5E/$4E1E` 索引 `$AE..$A9`）× 3 列（18/19/20）XOR `[AA,D5,80]`，explode 帧经 `$6C5B` once-flag 放行。首帧整页精确（`first_page_diff==1`、`exact_frames==1`）。
★**唯一红灯判因为"非枪座 bug"**：逐帧回种 oracle 的 `domain_only` 残差 2-5 字节/run，全在 frame 38 枪座窗口。`explode_gun $6C06` 是一步 dispatch ⇒ `run_until` 停在入口做 pre/mid/post/final 四点窗口采样：mid 已见爆炸破片在**同帧更早**（`$52EE`）画进窗口，explode 的擦叠其上 ⇒ 机器净值不变而域无破片画手。断言版钉**等式**：`post == mid ^ GUN_SPRITES[idx(old)] ^ GUN_SPRITES[idx(0)]`，8 种子 × 48 字节全等 ⇒ `$6C0B` 站点在**脏页**上逐字节正确，残差全额归因未建模破片画手。
门禁：**domain lib 327**（不变）／**semantic lib 364 pass＋1 ignored**／`golden`/`smoke`/`tape_digest` 各 1／fmt 净／clippy 我名下 **0**／doc warnings **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：**页面长程字节一致未达成**（foreign 主因＝破片/flier/旋翼/地面四画手在域外）；单帧回种 oracle≠纯域长程一致；debt 的 band 断言只回答"字节归谁"，不回答"域写的值对不对"——后者要等破片画手建模后才整页可对拍；`draw_gun_base` 只指名、未建模。

**—P77h 落地（枪座底座画手进域：`draw_gun_base $6C31` ⇒ `Screen::gun_base_pass`＋`$6C5B` once-flag 成机器可对比字段；头号证据＝debt 账本清空）**：
P77g 把 debt 收成"行 169–174 × 列 18 的 6 格"这一个形状并指名了画手，本批把它接进 explode 边缘，于是页面账本第一次**清零**：8 种子 × 120 帧里域写过的每个页面字节都与机器逐字节相同（`domain_bytes == 0`），foreign 44,070 → **41,445**（−2,625＝该 6 行带的全额），判据也从"落在某带内"升级为 `debt_cells.is_empty()` ＋逐种子精确残差表。
★**门在调用者、体内无条件**：`$6C0E lda $6C5B / bne $6C1B` 是唯一闸门，`draw_gun_base` 内部 6×3 的 XOR 一路走完 ⇒ 域的入口返回"写了 18 字节"是常量，真正的规则在 flag 上；flag 是 RAM，所以**没有页面的调用者也必须翻它**（pageless 的 `tick` 因此一样欠 `$6C5B`）。
★**quirk（本批最有价值的一条）**：restart 直线 pass 在 `$5D5A` 清 flag，却在 `$5DDB` **无门控**画底座 ⇒ 新游戏"已亮但 flag=0"，第一次爆炸因此是**第二次 XOR**，自逆把底座擦掉。"总是画底座"与"按 flag 画"在这一帧之后永久分叉。域侧 `restart.rs` 兑现清 flag，`clock.rs` 用 **armed/spent 双跑**证"再放行就真的再画一遍"（两页差异恰好＝那 18 个偏移，把同帧破片等其它腿对消）。
★**一条自逆性带来的判据改写**：`a_fall_through_the_tick_leaves_the_page_exactly_as_it_found_it` 原要求"家族散场后页面全黑"，但底座画了就没有第二次画来擦它 ⇒ 该场景的正确末态是**底座立着**：残差必须恰好是那 18 字节（掩码 `$AA/$D5/$80` 按存储序）且别处不许有一个字节。原口径不是被放宽，而是它的前提（"域不画底座"）已不再成立。
★**表外取证**：`$6C5B` 位于 `$6C5A rts` 与 `$6C5C php` 之间，是代码段里的空隙字节——反汇编视其为空洞，能当 flag 只因游戏跑在 RAM。窗口/掩码全部从 listing 转录为**钉值**（`LDX #$AE`…`CPX #$A9` 使 X 直接成为行号 169–174；`LDY #$12` 与 `INY/INY/DEY/DEY` 给出列 18/19/20），并钉住结构关系 `GUN_FIRST_ROW + GUN_ROWS == GUN_BASE_FIRST_ROW`（底座紧贴枪管十二行之下）。
门禁：**domain lib 331（327+4）**／**semantic lib 373 pass＋2 ignored**／`golden`/`smoke`/`tape_digest` 各 1／fmt 净／clippy 两 crate 我名下 **0**／doc warnings **20**＝基线。
本批**不**证明：★`$5DDB` 的**初画**仍未建模（`restart_step` 无页面柄）⇒"新游戏页面已亮底座"在域内仍无作者，quirk 前半是 listing 阅读而非域产出；★8 种子族其余成员仍 pageless；★页外 RAM 真写、旋翼/flier/伞兵身体/破坏者/地面/文本页照旧域外；★整页证据为 120 帧，非长程。剩余 foreign 的 **69.5%** 是 flier 精灵（行 49–56，逐种子恒 3,601 字节＝与种子无关的确定性画手），30.5% 是旋翼（5–12）。

**—P77i 落地（flier 精灵画手 `$6368` 两腿接进帧：`Screen::flier_swing_pass`＋按腿独立闸门的 `FlierLegArt`；头号证据＝整页残差归零）**：
P77h 清掉 debt 之后 foreign 是唯一剩下的账（41,445），其中 69.5% 是 flier 精灵。本批把它接进 `frame_body`，于是页面账本第一次**整页归零**：8 种子 × 120 帧 `tick_with_screen`，`debt == 0` 且 `foreign == 0`、`exact_frames == 120`——每一帧的整页 8 KiB 与机器逐字节相同（`print_page_drift_histograms` 现在 8 颗种子全打印 `{}`）。
★**两腿各有独立闸门＝本批最容易答错的一条**：`$63AC lda $79`（旧 status）与 `$63DD lda $7A`（新 status）是两个独立分支，退休帧"只擦旧姿态"是机器常态。`flier_windows` 里那个 `status==0||old_status==0` 的合并门是**parity 测试**的口径，误用为绘制门会让域对退休帧回答"暗"而机器在擦精灵 ⇒ 鬼影。因此拆成 `flier_leg_ptr`（只算指针）＋ `flier_leg_art`（每腿按自己的 status 与自己的 x_pixel 开门），并把 drawer 放在 `update_fliers`**之前**（四个镜像 `$62A4/$62D8/$62EC/$62F9` 全在锁存之后、`jsr $6368` 在 `$6301`、速度积分在 `$6304+` ⇒ 帧内序＝drawer → motion）。
★**画手自身带边界**：精灵＝10 行 × 4 页列＝40 字节，行计数不在任何表里，靠 `$6410 cpy #$26` 判**精灵内偏移**（Y 步长 4）收尾；8 个 store 每个前面都有 `cpy #$26/bcs` ⇒ **列 38/39 对本画手免疫**（与弹壳/破片的受保护列**不同源**，不可合并）；`iny` 是字节寄存器 ⇒ 列 254/255 被挡后滚到 0/1 **环绕写入**，clamp 是错的读法；行号 `ldx $7E lda $4D5E,X` 直索引＋每趟 `inc $7E` ⇒ 越表行走 `line_address_raw`、越页跳过。两腿全 `eor/sta`、无掩码无 `$7f` 清位 ⇒ 合起来自逆，同姿态跑一趟净零（实测 80 次 store、页面复原）。
★**一次标签勘正改变了证据的口径**：行 5–12 从前记作"rotor"，实为**同一个 flier 精灵**画在最高波次行（`FLIER_ROWS[0]=$04`＋10 行＝4–13）。⇒ 本批之后，"仍未建模的画手（文本页/破坏者/真旋翼）"在这 8×120 帧里**没有字节**，它们的缺席**不再可测**——是开放项，不能读成"已证为 0"。同理，归零证的是"从精确起算帧起 120 帧不漂移"，不是冷页收敛、不是长程；反空转 `write_events >= 2_000` 因此保留。
★**图指针是相邻两条字节表** `$641F`(lo)/`$6420`(hi) ⇒ 偶数 status 恰好成对（2→`$642A`、4→`$6542`、6→`$665A`、8→`$6772`）；`flier_bmp_off @ $6418`＝`40*x_pixel`。奇数 status 会跨读——未取证，开放项。记录布局 `$4345`（stride `$0A`）逐条复核为 `+0 old_status/+1 old_y/+2 old_x_column/+3 old_x_pixel/+4 status/+5 y/+6 x_column/+7 x_pixel/+8 x_velocity/+9 y_velocity`。
门禁：**domain lib 336（331+5）**／**semantic lib 382 pass＋2 ignored（373+9）**／`golden`/`smoke`/`tape_digest` 各 1／fmt 净／clippy 两 crate 我名下 **0**／doc warnings **20**＝基线／`check_generated.sh` 两 OK。
本批**不**证明：★奇数 status 指针语义；★文本页/破坏者/真旋翼只是本窗口无字节，仍域外；★`$5DDB` 底座初画与页外 RAM 真写照旧；★`domain_tick_frame_tests` 8 种子族仍 pageless；★整页一致只有 120 帧，长程与多阶段（text page／game over）未验。

**—P77j 落地（新游戏页面的四个写入者一起进域：`init_page_pass`＋`restart_step_with_page`；头号证据＝整页 8 KiB 由域**自造**并与机器逐字节相同）**：
P77i 之后页面账本归零，但"归零"里有一块一直没作者：新游戏那张页面。P77h 只能把 `$5DDB` 读成一句话（"底座已亮而 `$6C5B` 仍为 0"），因为 `restart_step` 手里只有记录与零页。本批读完 `init_game` 的页面尾巴后把它整段接进域，于是那句话变成域的产出。
★**机器新事实（`init_game` 的页面尾巴是四笔，不是一笔）**：`$5D8B-$5D93` 清 `$2000-$3FFF` 全 8 KiB → `$5D95-$5DB4` 地面 → `$5DB6-$5DD9` 炮座箱体 → `$5DDB` **无门控** `draw_gun_base` → `$5DE0` 清分数 → `$5DE6 JMP $5BDC` DrawScore。地面只**两行**（`$5DB1 DEX`/`$5DB2 CPX #$BE`/`$5DB4 BEQ` ⇒ X 只吃 `$BF`、`$BE`＝行 190-191），列 `1..=36`，偶列 `$2A`、奇列 `$55`，且内层 `dey` 在第二次存储**之后**才测零 ⇒ **列 0 永远不写**；两个颜色以 `lda $5649`/`lda $564A` 出现，但它们是代码段里的 `.byte`、全 ROM 无写者，所以不会像 RAM 调色板那样漂移。箱体 **15 行 × 6 列**（行 `$BD`→`$AF`，列 16..=21 写 `$7E`、四个 `$7F`、`$3F`），而且是**纯 `sta` 不是 XOR** ⇒ 这一笔不是自逆的，域里为此把 `store_byte` 与 `xor_draw` 分成两个原语，不让"重画"冒充精灵。
★**重叠才是本批的技术核心**：箱体覆盖行 175-189／列 16-21，记分牌覆盖行 180-186／列 17-20，而 init **最后**才画分数 ⇒ 新页面上那个唯一的 `0` 字形是 `glyph ^ $7F`，不是 `glyph ^ 0`。凡是把 `score_pass` 排在空页上的做法（本仓其它记分测试全是这样）都会预测出另一套字节；本批把两种序的**差异**本身钉成断言。
★**头号证据＝整页由域自造**：`domain_restart_tests` 先把 `$2000-$3FFF` 铺满垃圾，机器按键（`$CE`）跑到 `$40DD`，与域从**垃圾页**起跑的 `restart_step_with_page` 结果**逐字节相等**，且两侧"亮字节普查"同为 **180**＝72 地面＋90 箱体＋18 底座（只画亮带的域会在另外 8,012 个暗字节上红，机器多画任何一笔会在亮字节上红）。第二条用例换一份垃圾种子、从机器 `$40DD` 时刻回读页面再比 ⇒ 同时钉住 **`$405F-$40B1` 的重载尾巴一笔页面都不写**，这正是整段尾巴能收进单个域函数的理由。
★**API 形状**：新增 `Screen::init_ground_pass`／`init_box_pass`／`init_page_pass(score)`（返回机器实际 store 数 8192+72+90+18）与 `restart_step_with_page`；`restart_step` 保留原签名并委派同一个内部体（无页面调用方零改动），两分支"没按键/杂键"必须**不碰页面**（键循环空转不写）。
门禁：**domain lib 340（336+4）**／**semantic lib 384 pass＋2 ignored（382+2）**／`golden`/`smoke`/`tape_digest` 各 1／fmt 净／clippy 两 crate 本批名下 **0**／doc warnings 21 行＝20 warning＋1 汇总＝基线／`check_generated.sh` 两 OK。
本批**不**证明：★重启后的**第一帧**仍走 pageless `tick`（那族 8 种子未搬）；★整页相等是**一次转移、一个键**，不是长程；★`print_title`（warm_init 在键循环前调）仍在域外——它只写 `$400-$7FF`、不碰 HIRES，所以整页对拍不受它影响，但文本页本身依旧无人建模；★行 190-191 之外"每列高度决定的地面外观"仍无画手；★`gun_base_drawn` 与页面的这对组合只在域内单测与语义整页用例里钉过，真帧里第一次爆炸的擦除路径仍属 P77h 的场景族。

**—P77j-a 落地（把"整页零漂移"这个结论推到长度轴与阶段轴上：八种子骑到机器离场＋停泊八帧仍逐字节相同，全程 debt=0；残差只在**阶段**换了的时候回来，且一回来就是同一块六字节）**：
P77i 的"整页残差归零"是 8 种子 × 120 帧的读数，它留了两个没有证人的问题——**长程会不会重新开口**、**没进过的阶段会不会藏着第二类错**。这批（sidecar 跑的长程对账 `domain_page_long_sweep_tests`，4 条默认跑的断言用例）把两根轴都推到底。
★**口径**：每帧把整页 8 KiB 分成两本账——**debt**＝域写过、机器不认（＝已建模画手画错）；**foreign**＝域从没写过（＝缺画手）。`touched` 按整轮累积，所以 debt 是"这一轮里域被否决的字节数"。
★**长度轴（残差不在游戏结束时重现）**：边界帧钉 `[137,213,213,137,137,137,137,137]`，`frames_run=boundary+1`，**每一帧整页逐字节相同**、debt=0、foreign=0；机器离场后再停泊 8 帧（pc 恒 `$4044`）页面仍逐字节相同 ⇒ 键循环不动比较窗里一个字节（这也是"文本页不可观测"的正面半边）。唯一的状态分歧钉在边界帧那一格：`restart_pending` 域已闩、机器晚一步。
★**阶段轴（残差回来的第一现场）**：撤掉弹波让伞兵真下来，八种子各自在第 `[92,92,113,197,71,92,50,92]` 帧破页，**首帧拆分恒为 debt=0／foreign=6**、行带 **18-23**、单个页列（种子 0-4＝列 6，5-7＝列 7），机器侧 `08 3E 5D 1C 14 22`、域侧全 `00`；同帧状态字段为空、`$436D` 里有 `status $84 / y $11` 的活记录——**域对伞兵位置逐字段知情却一笔不画**。六条种子全程骑到 600 帧，**debt_total 恒 0**：没有一笔域写下的字节被机器否决过。
★**第二局**：seed2 生命一 214 帧整页 exact＋停泊 exact → 按 Y（机器边界 pc=`$40B4`）→ `restart_step_with_page`＋`late_entry_step`＋`update_game_with_screen`：**重启帧整页 exact、状态为空**，再骑 500 帧，第一次破页在重启后第 **114** 帧，debt=0／foreign=6，**同一块 18-23 行带**。同一条跑把 `touched` 在重启处清零按"这一局"记账；不清零时那 6 字节会记成 debt=6——账本口径本身也被钉住。
★**深阶段**：两粒种子骑到真离场（822／864 帧），钉帧（770／862）上断言 `$5B27 ≠ 0`（破坏者真在走）：整页差 **53／35 字节、全 foreign**，行带**全落在 169-189**（地面、箱体侧、基座、行走破坏者），而 18-23 那带此时已经干净（反向断言，证明第一类残差没在混进来）。
★**这批对完成度的意义是口径级的**：所有长程残差**一次 debt 都没有**——已建模画手在 8 种子 × 最长 864 帧里没有一笔被机器否决；剩下的全是"缺画手"的**广度**问题，不是"画错了"的**深度**问题。
门禁：**semantic lib 389 pass＋3 ignored（385+4）**，本批 4 条全默认跑、ignored 0 条；`rustfmt` 我名下净；`clippy -p sabotage-semantic --all-targets` 本批名下 0 warning。
本批**不**证明：★**文本页是构造性不可见**，不是"测过没事"：比较窗＝`$2000-$3FFF`，文本页在 `$0400-$07FF`（`SemanticMachine::hash` 的 text 窗）；★页面一律在帧 0 从机器 RAM 播种（唯一例外是重启帧由域自画），"冷页自己收敛"仍未测；★地面带那 169-189 的残差只归到"未建模画手"这一层，**没有逐个点名**（行走破坏者 `$5A6B` 是候选而非结论：它的图样取自 RAM `$5B58-$5B5B`、x 取自 `parwalk_x_lo` 翻倍，与这块单列六字节的指纹不同源）；★`restart_pending` 那一步之差属既有 divergence 族，本批只钉现象；★探索期的 1500 帧读数（ever-diff 329…1407 字节、行带铺到 189）是测量，除两条 exit 外未进断言。

**—P77k 落地（重启后"第一帧起"整页锁步 240 帧：状态账本全程为空，第一处页面漂移被逐字节归因到 `$4BCB` 的无伞伞兵身）**：
P77j 让域**造出**新游戏那张页面，但造完之后它是不是仍然算数，此前没有证人——所有持页对账都从 `Screen::from_page(机器页面)` 起手，等于每帧都把机器的答案抄回域。本批把句柄换掉：`post_restart_sweep` 让域从自己写的页面出发，**永不回读 `$2000-$3FFF`**，两侧各自演化，逐帧比整页 8 KiB；并且把账分成两本——页面漂移与状态字段分歧各记各的，因为"P77i 之后还剩什么"这个问题只有分开才答得了。
★**读数**：帧 0-50 **整页零漂移**（域自造的那张页作为**状态**活了 51 帧，被机器的擦/画一遍遍改写得一模一样），240 帧里**状态字段分歧恒为空**；第一处漂移在帧 51＝**6 个字节、6 个连续行、同一个页列**，此后每帧整块下滑 3 行（伞兵自由落体），到帧 57 变 10 字节。
★**归因不是猜的，是逐字节的**：测试把首次漂移帧的**机器 RAM** 一起钉住——那帧只有一条活动伞兵记录（`$436D` 槽 0：status `$84`、old_status `$85`、列 7、本帧进入时行 14），六个漂移格正好是**行 14+4…14+9、列 7**，且每格 `机器字节 = 域字节 ^ mask`，mask 依次 `$08`（`$4BDB`）、`$3E`（`$4C41`）、`$5D/$1C/$14/$22`（`$4C8E`）＝`$4BCB draw_para_no_chute` 的画身表。于是"下一刀砍谁"有了地址与几何，不再靠形状联想。
★**机器新事实（伞兵精灵＝一列 10 字节，两腿各跑两遍）**：`update_paras` 每条记录先擦旧位置再画新位置（`$4B7A` 用 `old_status`/`old_ypos` 且 `$7E←1`，`$4B97` 用 `status`/`ypos` 且 `$7E←0`），腿由 status 的 **bit7** 选：有伞 `$4BE0` 写 10 字节 `$1C/$3E/$7F/$41/$2A/$3E`＋`$5D/$1C/$14/$22`，无伞 `$4BCB` 只写后 6 字节（开头四个 `INX` 把行基推到 `y+4`）；行号是 `$4D5E`/`$4E1E` 逐行 **+1**（`INX`），列固定为记录的 `x`，所以未建模的伞兵在整页对账里必然长成"单列 6/10 行"这块形状。画遍（`$7E=0`）走 `$4C8E`，每写一格前若目标字节非零就 `jsr $4CE6 check_fall_hit`（伞碰伞：把对方 status 置 `$FF` 并 `explode_para`），擦遍不走这段——同一张 mask 表，两种副作用。顺带钉住一条读数：status 从 `$82` 每帧 `DEC` 到 `$7F` 时 **bit7 自己掉了**，无伞身又变回有伞身（帧 57 起 foreign 从 6 变 10 就是这一刻），玩法语义不属本批。
门禁：**domain lib 340**／**semantic lib 385 pass＋3 ignored（384+1；三条 ignored＝`domain_bomb_page_sweep_tests` 2＋本批探针 1）**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净（顺带把 `domain_gun_timer_tests.rs` 一处 `assert_eq!` 补回 rustfmt 规范形，`fn_call_width` 60 超限）／clippy 两 crate 我名下 0。
本批**不**证明：★帧 51 之后的残差**没有归零**——它是 P77i 那条"接入即塌缩"路线的下一张靶子，本批只负责点名不负责消掉；★`$4BE0` 有伞腿、`$4C8E` 的 `check_fall_hit` 副作用与 `$7E` 那对开关都只被**观测**，域内尚无伞兵画手；★首次漂移帧号/槽位/列是**这一张夹具种子**的读数（垃圾页＋`0xd9` 键＋`quiet_input`），不是"伞兵一定在帧 51 出现"；★文本页（`$0400-$07FF`）仍在这把柄的窗口之外。

**—P77l 落地（伞兵两腿接进帧循环：重启后整页锁步 240 帧的残差 **189 帧→0 帧**，静默局八种子 600 帧、第二局 500 帧整页逐字节相同；深阶段换成第二本账裁决）**：
P77k 把首处漂移逐字节钉给 `$4BCB`，本批照单施工：`Screen::para_sprite_pass`（一列 10 或 6 字节，bit7 选腿、行基 `+4`、越表行走 `is_hires_address` 逐行判定）＋ `update_paras_with_page`（擦 `$4B7A`／画 `$4B97` 两点各跑一遍，都在 `$4C9C` 扫描之前），`clock.rs` 在 `$4132` 按有无页分派。
★**头号证据＝残差塌缩到零**：同一条 `post_restart_sweep(240)`（P77k 的读数＝帧 51 起 189 帧漂移）现在 **0 帧漂移、状态分歧恒空**；静默局八种子从"50-197 帧之间首破、首破恒 debt=0/foreign=6"变成**每一帧整页逐字节相同**；重启后第二局从 114 帧后破页变成 **500 帧整页相同**。四张首破钉值表随之一删——**没有首破可钉**，这是"缺画手的广度"第一次真的被消掉一块，而不是被解释掉一块。
★**机器新事实：落地分支覆写画图闩 `$79`**（此前把"进入循环时的 status"直接当画腿输入是错的）：安全落地在 `$4B78` 存 `$FF` ⇒ 画的是**无伞身**在 stop row，不是它掉落时那 10 行伞；自由落体落地在 `$4B66` 存 `$00` ⇒ 画腿走 `$4BB1 delay`，**不画、也不跑 `check_fall_hit` 扫描**。伞腿与身腿**尾 5 字节相同**，所以这个错读只在**头 5 行＋头字节**上露出来（本批中途残差正是行 180-184 单列的 `1C/3E/7F/41/2A`）。扫描改成画腿真跑才跑；域内 340 条不变绿。
★**按表写但无证的一笔**：碰撞落地自己多画一笔身（`$4B2F-$4B3D`，`$7E=1` 不走 check），行取自 `$4D4A,Y`——`Y` 是**字节索引**，地面高度 1 时回绕到 `$4DE9`＝`$4D5E` 行 hi 表第 139 项（按机器原样复现）。**删掉这笔，深阶段两粒种子逐字节不变** ⇒ 现有激励从未走到那条分支，它属于"读表所得、尚无证人"，不进任何完成度结论。
★**深阶段：debt 翻正是账本性质，同帧账本才是裁决**：离场 822/864 帧不变，钉帧 770/862 整页差 **35/36 字节**（debt 23/24＋foreign 12/12，行带仍全在 169-189、18-23 仍干净）。`touched` 是整轮累积的，域在地面带写过一笔就永远记 debt，而机器随后自己动那块页——所以 P77j-a 的"全程 debt=0"这条口径在域开始画地面带之后**失去裁决力**。新增**同帧账本**：seed7 整轮 **35,584** 笔、seed0 **31,283** 笔域内写，**机器同帧否决 0 笔**（钉成断言）。逐字节证人：某格域最后写在帧 372（`1C`，机器同帧相同），机器自帧 681 起走 `1C 0E 07 03 01 00`、帧 697 起走 `40 60 70 38 1C 11 00`——按位平移的动画，域里没有 ⇒ 残差归"地面带里一位一位动的画手"，候选仍是 `$5A6B draw_walking_para`，**本批不点名**。
门禁：**domain 340**／**semantic 389 pass＋7 ignored**（新增 4 条打印探针）／fmt、clippy 我名下净。
本批**不**证明：★collateral spray 无证；★深阶段残差未点名；★`check_fall_hit` 仍按窗口规则门控（页面自 P77l 起在帧内已可信，把它换成真读 `Screen` 是下一刀）；★地面带/箱体/基座/行走破坏者仍无画手；★文本页仍域外。

**—P77m 落地（`check_fall_hit` 的门从窗口规则换成真读页面：域多了一个页面问题的入口，窗口口径被证明会 over-mark）**：
P77l 留下的那一刀：伞兵碰撞判定 `$4CE6 check_fall_hit` 自 P57 起就住在域里，但它前面那道闸在机器里**不属于记录，属于存储**。`$4C46 LDA $7E`/`$4C48 BEQ $4C8E` 把画手切成两半——头几笔（有伞腿六个伞顶行到 `$4C41`；无伞腿 `$08`/`$3E`）**无条件合**，尾四笔 `$5D/$1C/$14/$22` 每笔前都是 `LDA ($76),Y`/`BEQ`/`JSR $4CE6`：扫描只在"目标字节本来就亮"的那一笔上跑，一帧一条记录最多四次；擦腿走 `$4C4A` 孪生块，同样四笔，**任何路径都没有比较**。
★**域内形状**：`Screen::para_sprite_pass_probed`（同一次合并，多回报四个门）＋ `ParaDrawProbe{reached_page, gates[4], gate_off_page}`＋`any_gate_open()`＋常量 `PARA_PROBE_STORES=4`；`para_sprite_pass` 改成薄封装（擦腿与落地 spray 用它）。`update_paras_with_page` 取画腿的 `any_gate_open()`，四门全暗 ⇒ 扫描**一次都不跑**（不是"跑了但没标"）。pageless `update_paras` 无从发问，保持窗口口径，并被文档明确标注**会 over-mark**。
★**头号证据（不是"接上了"，而是两件可判定的事）**：(1) `a_dark_page_shuts_the_gate_and_the_machine_marks_nobody`——窗口满足＋页面全黑，机器不标，域与机器在记录/ground/score/rng/cursor/sound/14 槽 shrapnel/**整页 8 KiB** 上逐字节相等；同一条夹具走 pageless 入口**确实多写一个 `$FF`**，即本批消掉的就是这条真实分歧。(2) `four_lit_tail_rows_spawn_exactly_one_burst`——"跑一次而不是最多四次"是**等价**而非近似：一趟扫描按槽序把窗口候选全标掉，被标者持 `$FF` 被 `$4D16/$4D1B` 跳过，故四盏灯全开与只开一盏的碎片数、cursor 步数、RNG 链**逐字节相同**。另三条把门的**位置**钉死：亮六个头行不开门（`the_six_head_rows_never_gate`）、擦腿读亮字节却不问（`the_erase_leg_reads_lit_bytes_without_asking`）、`SemanticMachine::step` 那条 fused 路（所有长程 sweep 走的路）同样关门（`the_fused_arm_shuts_the_gate_too`）。取证一律绕开 fused arm（`generated::dispatch`＋`cpu.step`），页面逐字节由测试自己 poke。
★**回归面（诚实口径）**：P77l 那三条长程锁步（重启后 240 帧、静默局八种子 600 帧、第二局 500 帧整页相同）与深阶段同帧账本**全绿不变**——门控改动在自然玩法里没有可观察差别，这与 P58 的读数一致（最近同列间隔 21 行，始终在窗口之上）。**本批的裁决力目前只存在于 poke 出来的页面上**；它的价值是把"页面在帧内可信"这件事第一次接到一条**状态**规则上，而不是又接一个画手。
门禁：**domain lib 343 pass（+3：门的形状三条）**／**semantic lib 399 pass＋9 ignored**（本批 +6 条，全默认跑）／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 0 warning。

**—P77n 落地（行走破坏者画手 `$5A6B` 进域并接进帧：深阶段两条生命的整页残差 **35/36 字节 → 0**，每帧整页 8 KiB 与机器逐字节相同）**：
P77j-a 与 P77l 两次写下"地面带残差的候选是 `$5A6B draw_walking_para`，本批不点名"，这批点名并把它消掉。取证分两层：sidecar 的 `domain_ground_band_tests` 证明**充分性**（一帧地面带的位移只由两次 `$5A6B` 调用复现，中间没有别的例程在动那块页），`domain_walk_draw_tests` 把画例程本身的寻址与图样逐字节读出来，P77n-c 落 `Screen::walking_para_pass`，P77n-d 接进 `check_sabotage`。
★**机器新事实一（动画号与页列是同一个字节的两个职务）**：`$5A6B LDA $5B2A / ASL A / TAX` 用 `$5B2A` 索引 `$5B4A,X`/`$5B4B,X` 指针对，`LDY #$0B` 把 **12 字节**拷进例程自己的零页草稿 `$5B58..$5B63`；同一个 `$5B2A` 又是页列的 1/7 相位。把它锁在 0..=6 的是 `$59FC` 的步进律（side1 `INC`，==7 ⇒ `INC $5B29` 并归 0；side≠1 `DEC`，`BPL` 否则 `DEC $5B29` 置 6）。⇒ 越界不是"另一种画法"，而是**状态机违约**，所以 `walker_draw_pass` 直接 panic：机器的越界答案是"把上一次那张草稿再画一遍"，域不复现。
★**机器新事实二（图样是从机器自己的指针表读出来的，不是抄字节）**：`$5B64..$5BBB`＝7 帧 × 12 字节入库为 `WALK_ART`，每个指针经机器 `$5B4A` 表回读钉住（指针==$5B64+12i）；frame 0 左列==`PARA_BODY_MASKS`、右列全 0，七帧是**同一张表窗平移**（左列 `08 10 20 40 00 00 00`）。★这条直接解释掉 P77l 那个悬案：机器独自把残差格走完 `1C 0E 07 03 01 00` 就是这张表在单字节上平移 ⇒ 那块地面带**本来就是域内该写的**，不是外来写手。
★**机器新事实三（六行两列、裸 XOR、无比较）**：行 r 取 `$4D5E+r`/`$4E1E+r`（**16 位地址加**，不是字节回绕），一行两字节是 `$5B58+2r` 与 `INY` 后的 `$5B58+2r+1`；无 mask 表、不管 bit7、**没有** flier 那种 `cpy #$26` 右边界守卫（第 39 列的右字节写进第 40 字节）、**整段没有任何比较** ⇒ 这个画手不产生接触判定，因此它不需要 P77m 那种探测门。
★**机器新事实四（次序与那条不画的分支）**：帧内是 `$58FE` 探测 → `extra_drop | horizontal_mvmt != 0` 判中段 → 非中段先重摆（`$59B4 PrepAnim` → `$59C1 DEC 地面[X]` → `$59D2 extra_drop=(h-3)*5` → `$59EC SimpleMove walk_y=PARA_STOP_ROW[dug]+4`）→ **擦遍 `$59F9` 在重摆之后** → 动画步进 → **画遍 `$5A67`**。`$5993/$5998 ExplodeGun` 一路 `RTS`，**两个 JSR 都不跑** ⇒ `sabo_cycle_reseat` 返回 bool，false 时域在页上一笔都不许画（这条若写错是**可达的**假绘制，不是风格问题）。
★**头号证据＝残差塌缩**：`the_deep_phase_page_closes_when_the_walker_draws`（原名 `...is_a_ground_band_writer_not_a_domain_write`）——seed 7 整条生命 **822 帧**、seed 0 **864 帧**，**每一帧整页 8 KiB 与机器逐字节相同**；新增 `worst:(frame,debt,foreign)` 跟踪整条生命**最差帧**并断言 `== (0,0,0)`，late tally `(0,0)`，同帧否决仍为 0。同帧写笔数钉值改 36,132／32,551（P77l 是 35,584／31,283），**变大正因为画手开始画了**。这是"缺画手的广度"第二次被真的消掉而不是解释掉。
★**API 形状**：`check_sabotage_with_screen`（8 args）是带页入口，pageless `check_sabotage` 退成薄封装，`frame_body` 按有无页分派；顺带把 `clock.rs` 顶部那份手写"页外画手"清单删掉——枪座/flier/破片/伞兵/底座早在 P77c/P77i/P77h/P77l 就已进帧，手写清单已经漂了，改成指向 `frame_body` 里真正交出页面的 match 分支。
门禁：**domain 350**／**semantic 403 pass＋9 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 0 warning。

**—P77o 落地（把两条"注册分歧家族"用带页的帧重骑一遍：P42/P49 的 `[38]` 与 P41 的"两帧分叉"都归零，且证人换成**双侧**计数）**：
P42（炸弹接触）与 P41（瞄准开火）从 P42/P49 起就被登记为**可解释的分歧**：域给 `bomb_detonation_step` 交 `[false; BOMB_SLOTS]`、给弹壳的 `$5F70` 探针交一个调用方解出的闭包，于是机器起爆/ retire 而域不动，级联再把 `$42E8` 闩、枪座归零、碎片、RNG/cursor、乃至 flier-create 的生成判定一路带偏（`flier_spawn_cascade`）。这批不改一条规则，只把同两条场景换进 [`tick_with_screen`] 重骑，让"缺页面"这个解释接受裁决。
★**读数一（炸弹接触八种子 × 120 帧）**：`the_bomb_contact_family_closes_when_the_page_is_in_the_frame`——**分叉帧集合 `[]`**（pageless 那条钉 `[38]`），**每帧整页 8 KiB 与机器逐字节相同**（`worst_page_diff == 0`）。非空证人按种子钉表：机器侧起爆与枪座归零各 `[1,2,2,1,1,1,1,1]`，且**域侧起爆计数逐种子与机器侧相等** ⇒ 是域**自己**完成了接触起爆，不是被 resync 教出来的。
★**读数二（瞄准开火 seed 2 × 900 帧）**：`the_aimed_fire_family_closes_when_the_page_is_in_the_frame`——**分叉帧数 0**（P41 钉 2），整页零漂移；证人＝开火 27 发、碎片点亮的帧 3 帧、**记分上升 2 次**（"分数往上走"只有击杀买得到，开火本身只扣分）。
★**量具勘正（本批最该记住的一条）**：`ProbeEvidence` 里 `bomb_retired`/`shell_retired`/`flier_retired`/`score_up`/`gun_exploded` 全是**单侧定义**（"域还持有而机器掉了"）。家族闭合时它们**必然**变 0——**不能拿它们当非空证人**，否则一条已经修好的规则会被读成"场景空转"。本批改从**帧初状态**自己数两侧（机器侧与域侧分别数），并把这条写进字段文档。
★**口径不动的部分**：pageless `tick` 仍是公开入口，P41/P42/P49 的钉值与判据**一字不改**（它们钉的是 pageless 行为，那条入口仍然存在并被别的用例覆盖）；本批只在旧条目上加【P77o】勘正，指明那条家族是缺页面而非缺规则。
门禁：**domain 350**／**semantic 405 pass＋9 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0 warning。

**—P77o-b 落地（`$619A` flier-create 门的 RNG 词：机器 trace 到的词就是域读到的词，P49 的 fork 表塌成一致）**：
同一份激励、同一个 trace 点、同一份 `update_flier_create` 参考 replay，只把帧入口换成 `tick_with_screen`；前 38 帧**状态与整页双双逐字节相同**。机器侧 post-burst 门词按种子钉 `GATE_WORDS_WITH_PAGE`，并证**用这个词 replay 出来的 flier 记录就是域自己的记录**（八种子全中）。
★**方向值得单独记一句**：闭合值等于机器那一侧 ⇒ pageless 的帧此前**错在两头**——种子 1/2 漏掉机器真生成的两架轰炸机，种子 3/4 凭空生成机器从未生成的两架。钉表 `FORK_CLOSED_STATUSES` 保留右行 6 与左行 8 两种体制，所以"一致"不是"都不生成"。
★**反空转**：`machine_gate_word != frame_start + SHRAPNEL_FRAME_RNG` 仍成立 ⇒ 机器的爆炸照旧在门之前烧 RNG；一致是域也烧了同一笔。
本批**不**证明：pageless `tick` 的 P49 fork 表照旧有效（那条入口仍在，钉值不动）；也不覆盖 flier 精灵**画手**的词——那仍是 `PageFrame::flier_legs` 这个调用方输入（去模拟器依赖的下一刀）。

本批**不**证明：★其余仍走 pageless 的场景族（P43 重启边界、P44/P45 帧头路径、para 家族、freefall collateral、`check_fall_hit` 标记链、saboteur 链）没有逐条重骑，**闭合与否未知**；★`$5491` shrapnel-para 与 `$5552` flier 那两个读页面的判定仍未接线；★文本页照旧在窗外；★"分叉为 0"是这两条场景的读数，不是"帧模型已无未建模副作用"。

本批**不**证明：★开场那张图仍由 `restart_step_with_page` 画**一次**，不在帧里；★collateral spray 仍无证【P77p：spray 依旧无证，但阻塞腿已勘正为 `$4B25` 平列拒绝，不是闩不存在——见文末 P77p 段】；★8 种子 `domain_tick_frame_tests` 族仍跑 pageless `tick`，未搬到 `tick_with_screen`；★`walk_y` 的 `dug` 侧公式、`$6C06`/`$427A` 两个写手不给新结论；★文本页（`$0400-$07FF`）照旧在比较窗之外。

**—P77p 落地（collateral spray 的激励问题结案：`$4B2F` 仍无证，但阻塞的腿是 `$4B25` 平列拒绝，不是 `$FF` 闩不存在）**：
sidecar 取证 `domain_collateral_spray_tests.rs` 入库（机器侧 only，`$4ABE` 整趟 pass＝一个 step 的粒度限制由 `the_pass_is_one_step_so_the_spray_pc_is_never_observed` 钉住）。三档激励、八种子：quiet 深骑 41 次落地全走 `$4B6B` 且 `ff_landings` 0；**击发档写出过闩**（11 个帧边界带 `$FF`、1 次带闩落地、arming step 入口 `$427A do_updates`）；扫枪档 472 帧边界带闩、14 次带闩落地、`fall_on_pile` 0、spray 0（arming step 另见 `$5EAC`）。表侧配套勘正：最长闩的落体预算 114 行 > 落地行段跨度 55 行，闩足以穿过整段落地行。
★**对域的含义**：spray 的剩余缺口是"该列的堆积高度非零"这一条件从未被自然激励满足，不是"带闩落地的状态造不出来"。域里若要建模这条腿，需要的是**落地列高度**这一判据（`$4B25`），而 `$FF` 闩与 `$550C`  chute 命中已经是可激励的真实状态。
本批**不**证明：spray 腿未进域帧（域侧连平列拒绝也没有）；arming 归因只到 step 入口，`$4D1F` 与 `$550C` 分不开；扫枪档是构造输入而非录像带。

**—P77q 落地（flier 精灵指针律＋可达域：画手去模拟器依赖需要先买下什么）**：
新增 `domain_flier_law_tests.rs`（机器侧 only，4 条 pin 测试＋1 条 ignored 探针）。★**指针律**在三处独立同写法（`update_fliers $629A/$62BB`＋`$62C8/$62DB`、shrapnel twin `$55B4..$55CF`、`test_flier_shot $68C2..$68D8`）：`lo=flier_addrs[$641F+status]; hi=flier_addrs[$6420+status]`（**重叠对，Y=status 不是 2×status**）；`lo+=flier_bmp_off[$6418+slot]; hi+=carry`（CLC/ADC/BCC/INC）。⇒ 此前怀疑的"奇数 status 读出移位垃圾"是 **ROM 自己的行为**，不是 helper bug。
★**表字节（活板读出并钉）**：`$6418=[00,28,50,78,A0,C8,F0]`；`$641F..$6428=[2A,64,2A,64,42,65,5A,66,72,67]`；`$6429` 是直升机计数器且**表尾与它重叠** ⇒ status 9 的高字节就是该计数器（poke 见证人钉）。基址：status 0 与 2 共享 `$642A`（表首四字节重复），4→`$6542`，6→`$665A`，8→`$6772`，奇数 1/3/5/7→`$2A64/$4264/$5A65/$7266`（非美术）。
★**可达域**：8 条深骑（`boot_quiet_game`＋`run_frame`，逐帧读 `domain_snapshot().fliers[..4]` 的 `(status,x_pixel)` 与 `(old_status,old_x_pixel)`）产出**恰好 21 对＝{0,2,4}×0..=6**，每个种子都一样 ⇒ 去模拟器依赖只需买下两块美术的宽度：窗口并集 `$642A..$6691`＝**615 字节**，全部落在美术区，不需要任何 code-range 字节（已钉为断言）。两种宽度并存：40B（`FLIER_SUB_IMAGE`）总在块内、slot 6 正好填满 `$118=280`；95B（`FLIER_BMP_WINDOW`）在 slot≥5 溢出进下一块——可达域内仍在美术区。
★**勘正一条工程卫生**：`lib.rs` 里 `mod domain_ground_band_tests;` 此前漏了 `#[cfg(test)]`，非 test 编译（clippy 缺省档）报 E0432 两条；本批补门。
本批**不**证明：美术字节尚未入库（去模拟器依赖第一刀＝ROM 表两份副本＋美术 615B＋域自持解析器搬进 `sabotage-domain`）；域侧仍不解析指针（`PageFrame` 的 flier 输入仍由调用方给）；status 6/8 与奇数 status 在可达域外但 ROM 可达，未测。
门禁：**domain 350**／**semantic 419 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0 warning。

**—P77r 落地（去模拟器依赖第一刀：flier 美术＋两张指针表进域，三方逐字节闭合）**：
新域模块 `sabotage-domain/src/flier_art.rs`＝ROM 副本三份：`FLIER_BMP_OFF_TABLE`（`$6418..$641E`，7B）＋`FLIER_ADDRS_TABLE`（`$641F..$6428`，10B）＋`FLIER_ART`（`$642A..$6691`，**615B**），并落自持解析器 `flier_sprite_ptr`（重叠对＋slot 偏移＋进位，先例 `WALK_ART`）与 `flier_sprite_window`（块外＝`None`）。`status 9` 明确域外（高字节是 `$6429` 直升机计数器，活状态不是美术）。
★**机器证人（`domain_flier_art_copy_tests`，4 条全绿）**：①三方逐字节相等——boot 活板 `peek` ＝ 域 static ＝ 「boot-seed 稀疏三元组重建、**缺字节⇒0**」，且缺省数钉 `231/615`（稀疏省略规则首次被机器背书）【P77s 勘正：切源电池证明波次激励可达 status 8，携带块已扩为 `$642A..$688A`＝1120 B、缺省零数重钉 468，见下文 P77s 段】；②**表稳定**：8 种子×300 帧逐帧边界读 `$6418..$6428` 全 17B 不动（`$6429` 除外，它是计数器）——"ROM 副本会不会被运行时改写"这条风险闭合；③**等价证人**：`{0,2,4,6,8}×0..=6` 全部 35 个 pose 上域指针＝板 `flier_leg_ptr`，块内窗口与板读字节逐字节相同；可达域 `{0,2,4}` 两宽度全 `Some`（覆盖非空）；④边界拒绝：status 9/slot 7＝`None` 而非野指针。
★**勘正一条本批自错**：首版把 status 6 的覆盖口数错（以为 slot 6 的 40B 在块内）；实算 `$6691-$665A=55` 字节 ⇒ status 6 只有 `(6,0)` 的 40B 窗口在携带块内，95B 全在外。断言按真实地图钉死，覆盖口的边被写进文档，"将来扩块"必须是决定不是事故。
★**含义**：`PageFrame::flier_bitmaps`/`FlierLegArt` 这两路"调用方从 RAM 取字节"的输入，其**可达域部分**现在可以不碰模拟器就重建——域侧第一次持有画手数据本体。
本批**不**证明：帧接线未动（`tick_with_screen` 的 flier 输入仍由 semantic 侧从板解析，域解析器暂只被证人消费，未进帧）；`$6429` 计数器的运行时写不写 `$6428` 只按帧边界观测；status 6/8 域外未测；40B/95B 之外的宽度未定义。
门禁：**domain 350**／**semantic 423 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77s 落地（flier 画手供给切源：帧不再从板取 flier 字节；切源电池把携带块从 615 B 逼到 1120 B）**：
`domain_ground_band_tests::ride()` 与 `domain_page_long_sweep_tests::domain_frame()` 的 `PageFrame` flier 输入（95 B parity 窗＋40 B 双腿美术）改由**域自持** `flier_bitmaps`/`flier_leg_arts`（record 进、字节出，路径上零 `peek`）供给；整套页面电池照旧全绿——**深相位逐帧整页逐字节相同**这条头号证据现在跑在板外供给上。
★**切源买到的第一条机器事实**：首版切源当天电池就红——`seed_bomber_wave` 停的是 **status 8** 直升机（frame 1 顶带 23 cell，rows 49-56）。P77q 的可达域 `{0,2,4}` 是**静默深骑**的边界，不是波次激励的边界 ⇒ 携带块从 `$642A..$6691`（615 B）扩到 `$642A..$688A`（**1120 B＝四块美术**，止于首个代码字节 `$688A`，`data::CODE_RANGES` 的 `$688A..$6923` 之前），三方证人（板＝static＝稀疏重建）在 1120 B 上重钉，缺省零数 468。status 8 的 40 B 腿在 slot 6 正好踩到 `$688A` 边界不越界。
★**第二条机器事实（越读语义）**：status 8 槽 ≥5 的 **95 B 宽读**跨过 `$688A` 进擦除代码区，本机读回 **0xFF 填充**——parity 窗供给必须镜像它（`fill_window`＝美术前缀＋`$FF` 尾），否则 shrapnel `$5552` 测试拿到的字节与板不同；严格 getter `flier_sprite_window` 仍拒绝越读。已知分叉照写：真 ROM 该处是代码字节，本机的 `$FF` 是 JS 编译擦除步的产物；验收口径钉语义机，此分叉与 code-range 语义同族。
★**供给证人**：`the_records_only_supply_matches_the_board_frame_after_frame`——8 种子×900 帧、静默＋播种轰炸机波两种激励，每个帧边界 records-only 供给与板供给**逐字节相同**（窗＋双腿），并数亮帧防空洞。勘正两条本批自错：helper 插入隔断了 doc、域内首版对越读填暗（板填 `$FF`）。
本批**不**证明：其余 pageless 场景族（P43 重启边界、P44/P45 帧头、para 家族、freefall collateral、`check_fall_hit` 标记链、saboteur 链）的供给仍未搬；真 ROM 在 `$688A` 的代码字节未验证；奇数 status 域外；`PageFrame` 仍由测试驱动拼装（域自主整帧在下一层）。
门禁：**domain 350**／**semantic 424 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77t 落地（帧拼装进域：`Game::tick()` 成为域自持帧入口）**：
新域模块 `sabotage-domain/src/game.rs`：`Game<'a>` 借用 `(DomainSnapshot, Screen)`，`tick(input)` 内部完成 flier 窗/双腿解析（P77r/s 的 ROM 副本）＋`PageFrame` 拼装＋`tick_with_screen`——**帧入口路径上没有调用方、没有板**。P77s 把字节搬进了域，这批把"怎么拼"也搬了进去：此前每个调用方各自手工拼窗＋腿＋页，harness 版还踩着活板。
★**切源＋电池**：`ground_band::ride()` 与 `page_long_sweep::domain_frame()` 改经 `Game::new(..).tick(..)`；两套页面电池（深相位逐帧整页逐字节相同、bomb-wave/restart 大头）全绿跑在域自持拼装上。
★**标记证人** `the_domain_game_frame_equals_the_machine_frame_after_frame`：16 条 Game 驱动骑乘（8 种子×{静默,轰炸机波}），每个帧边界整页 8 KiB 与机器逐字节相同、快照 diff 空（离场帧仅 `restart_pending` 一条已知边界）；防空洞计数（页面写事件/亮 flier 帧/帧数下限）全部断言。**板在此路径只剩取证职责（`run_frame`＋`peek`），不再供一个字节**——"模拟器只存在于测试与取证"从口号变成帧入口的实测形状。
★**边界照写**：重启边界（`restart_step_with_page`）与 late-entry poke 仍在调用方——机器上它们跑在帧体外，域入口暂不吞并；`Game` 借用而非持有状态（取证需在帧间对照快照），离"Game 持有一局"还差状态收编与重启吞并两步。
本批**不**证明：pageless 场景族（P43/P44/P45、para 家族、freefall collateral、`check_fall_hit` 标记链、saboteur 链）未接页；重启/晚进路径未经 `Game`。
门禁：**domain 350**／**semantic 425 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77u 落地（重启边界吞并进 `Game`：机器两种帧形状都在域入口后面）**：
新 API `Game::restart_frame(RestartInput, LateEntryInput, input)`：键循环一趟（`restart_step_with_page`）→ `init_game` 及其页面写 → 晚入锁存（`late_entry_step`）→ **不带帧头的帧体**（`update_game_with_screen`）。这不是便捷封装，是机器的形状：`$4044` 等键，`$CE`/`$D9` 走 `init_game`，reload 尾落进 `$40DD`，再贯穿到 `$412A`——帧头的模式计数器在这一帧不跑，与 `Game::tick` 差一个 `heli_mode_counter` 步（semantic 的帧级重启证人钉着这一点）。非转舵键返回 `StillWaiting` 且不跑帧体，机器同样不跑。调用方只供**设备态**（`$C000` 选通字节、两路 paddle 计数、`$40DD` 的 X/A＝实测 `$FF`/`$34`），性质同 `GunInput`，不是板数据。
★**最后一处板拼 `PageFrame` 消失**：`domain_page_long_sweep_tests` 的重启帧改走 `Game::restart_frame`，该文件里 `peek` 供窗/双腿的段落连同四个 import 一起删除——此后这个测试的两条命加中间那次重启全部跑在域入口上，板只在帧边界 `run_frame`＋`peek` 作证人。
★**新标记证人** `domain_game_restart_tests::one_domain_game_rides_a_life_a_restart_and_the_life_after`：seed 0/2 各跑「命1（`Game::tick` 到钉住的 137/213 帧）→ 8 帧键循环停摆（页面一字节不许漂）→ `Y` 键 → `restart_frame` → 命2 整 300 帧」，每个边界整页 8 KiB 与机器逐字节相同、状态 diff 空（离场帧仅 `restart_pending` 一条）；命2 页面写事件 7351／10474 防空洞——重启画出来的开场页是一幅能干活的画，不是碰巧的空白。
本批**不**证明：**第二次重启**——第一次的 `$40DD` 锁存值（X=`$FF`、A=`$34`）是量出来的，第二次按键后没人量过，故本批止于一次重启而不猜同值；两个设备读数仍是 handed-in 常量，域不自行推导；两粒种子都带播种轰炸机波，相位覆盖面继承 `domain_page_long_sweep_tests` 的刺激表；pageless 场景族（P43/P44/P45、para 家族、freefall collateral、`check_fall_hit` 标记链、saboteur 链）仍未接页。
门禁：**domain 350**／**semantic 426 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77v 落地（二次重启取证＋三局长程：重启锁存是量出来的，不是猜的）**：
P77u 把重启吞并进 `Game` 后留了一口没证的账——**第二次按键时 `$40DD` 的锁存值没人量过**。这批先补取证再闭包：语义机的 `cpu` 字段是 pub、`run_until` 可在任意 PC 前停下，于是能在**重启帧中途**停在 `$40DD` 读 X/A，再用 `run_frame` 把这一帧跑完（边界仍是 `$40b4`，与不中断路径同一点）。
★**机器事实（四组测量全同）**：seed 0/2 × 重启 1/2 共四次，从选通后的键循环到 `$40DD` 恒为 **46 条指令**、到达时恒为 **X=`$FF`、A=`$34`（SP=`$FD`）**；`Game::restart_frame` 由此在第二局照旧可用同一形状输入，锁存值改成**每局现场量取**而非硬编码。
★**三局闭包**：新证人 `the_domain_game_rides_two_restarts_and_three_lives`——seed 0/2 各「播种命 137/213 帧 → 重启 → **自然长度第二命 850/1359 帧** → 重启 → 第三命 300 帧」，每粒种子约 **3,200 个帧边界**、整页 8 KiB 逐字节相同、状态 diff 空（离场帧仅 `restart_pending` 一条）；页面写事件 6,868/43,683/6,605（seed 0）与 10,603/57,142/5,535（seed 2）。
★**二次重启买到的不是"更长"而是另一件事**：第一次重启的 `init_game` 清的是开场页，第二次清的是**已被域涂了 850/1359 帧、四万至五万七千次写事件**的页——擦除历史必须整体归零并逐字节落回机器的新屏，这与"重启帧会画一次开场画"是两条不同命题。
★**顺带钉住的第二条机器事实**：重启之后播种的轰炸机波消失，第二命跑到**自然终局**（850/1359 帧，pc=`$4044`），不再是播种的 137/213——`init_game` 真的把波次激励清干净了（否则第二命会在播种帧上结束）。
本批**不**证明：**第三次重启**（四组锁存只覆盖两粒种子两局，按键时按住 paddle 或在键循环另一点按下是否仍旧 46 步未量）；第三命只骑 300 帧、未跑到自己的终局；两个设备读数仍是 handed-in 常量；pageless 场景族未接页；`Game` 仍借用而非持有状态。
门禁：**domain 350**／**semantic 427 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77w 落地（状态收编：`Game` 成为**持有**一局的世界，四局三重启跑在同一个 `Game` 上）**：
`Game` 从 `Game<'a>{&'a mut DomainSnapshot, &'a mut Screen}` 改为 `Game{DomainSnapshot, Screen}`——**构造一次，骑到底**：开机边界取快照＋页面，此后每帧 `tick`、每次重启 `restart_frame` 都**就地重置**自己的世界，帧与帧之间不再交还给调用方；取证窗口是 `snapshot()`/`page()`（借用读）与 `into_parts()`（真要拿走世界时才用）。改动面：`game.rs` 重写＋5 个测试文件调用点（`ground_band::ride` 现在返回 `(SemanticMachine, Game)`；`page_long_sweep` 的 `domain_frame(&m, &mut snap, &mut page)` 变 `domain_frame(&mut game)`；`game_tick`/`game_restart` 的每帧临时 `Game::new(..)` 全部消失）。
★**为什么这不是改名而是搬东西**：此前的形状是"harness 持有世界、每帧借给域拼一次"——域是函数库；现在的形状是"域持有一局，harness 只在边界读"——域是游戏。离"自主运行"剩下的两块在模块文档里写明：① **设备态**（选通字节、paddle 计数、`$40DD` 寄存器）由调用方量取后传入（性质同 `GunInput`）；② **开场态**仍来自已开机的机器——域建模的是游戏，不是 boot 代码。
★**四局三重启证人**（取代 P77v 的三局证人 `the_domain_game_rides_two_restarts_and_three_lives`，改名 `the_domain_game_rides_three_restarts_and_four_lives`）：seed 0/2 各「播种命 137/213 → 重启 → 自然命 850/1359 → 重启 → 命 850/1003 → 重启 → 末命 300 帧」，两种子合计约 **5,000 个帧边界**整页 8 KiB 逐字节相同、状态 diff 空（离场帧仅 `restart_pending` 一条）；页面写事件 seed 0 = 6,868/43,683/30,171/9,703，seed 2 = 10,603/57,142/49,726/9,339。
★**六次锁存全同（机器事实）**：两次种子 × 三次重启共 **6 次**在重启帧中途停在 `$40DD` 读数，全部 **46 条指令 / X=`$FF` / A=`$34`**；测试不再硬编码，而是每次现场量取后喂给 `restart_frame`，再把六次钉成同一组常量。
★**新机器事实（重启不是干净板）**：seed 0 的第二命与第三命**等长**（850/850），seed 2 却**不等**（1359→1003）——`late_entry_step` 里 `$40F0` 递增的 `heli_mode_counter` 跨重启存活，直接改变机器自己的寿命；域跟着这两条曲线逐帧对齐，说明这条携带是真的被建模而不是被抹平。【P77x 勘正：现象对、机制错。`init_game` 先把模式计数器清零，`$40F0` 的 `INC $42E2` 只把它从 `0` 推到 `1`，八次重启边界（2 种子×4 次）读数全是 `1`——这条计数器携带不了任何东西。真正的携带者是 `init_game` **不清**的 RNG 锁存 `$42E5:$42E4`：八次边界八个不同值，把锁存在重启后钉成同一个常数，六条注入骑乘全部改为同一长度（见 P77x 条目）。】
本批**不**证明：**第四次重启**（六次锁存只覆盖两种子三局；按住 paddle／键循环另一点按下未量）；末命只骑 300 帧未到终局；设备读数仍 handed-in；开场态仍取自已开机的机器（域不含 boot）；pageless 场景族未接页。
门禁：**domain 350**／**semantic 427 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77x 落地（长程推到"任意一局"＋重启携带者勘正：携带寿命差异的是 RNG 锁存，不是 `$40F0`）**：
P77w 把局数推到四局后留了两笔账：末命只骑 300 帧、以及一条**机制归因写错了**。这批两笔一起清。
★**五局四重启证人**（取代 `the_domain_game_rides_three_restarts_and_four_lives`，改名 `the_domain_game_rides_four_restarts_and_five_rides`）：seed 0 = **137/850/850/1335/843**、seed 2 = **213/1359/1003/1496/1016**，**每一局都骑到自己的终局**（`pc=$4044`，不再有"+300 帧"的尾巴），两种子合计约 **9,100 个帧边界**整页 8 KiB 逐字节相同、状态 diff 空（离场帧仍只有 `restart_pending` 一条）；页面写事件 seed 0 = 6,868/43,683/30,171/42,112/27,004，seed 2 = 10,603/57,142/49,726/50,793/36,290。**锁存八次全同**（2 种子×4 次重启）：46 步／X=`$FF`／A=`$34`。
★**重启后状态普查（`assert_post_restart`，八次边界全同）**：mode←`1`、wave←`0`、difficulty←`0`、delay←`0`、para/flier 阈值←`80/64`、`drop_event`/`flier_create` 门←`29`、`bomb_drop`←A=`$34`(52)、score←0；**没被清的是 RNG 锁存 `$42E5:$42E4`**，八次边界八个不同值（seed 0 `bf0d/b1cd/5f3e/da20`，seed 2 `7252/d8a3/a3f6/1fbf`），saboteur 行走记录、high score、sound 锁存同样存活。普查同时把"重复的 RNG 读数"写成硬失败——携带者一旦不携带，这条证人会立刻红，而不是悄悄跟着长度变化改常量。
★**注入证人 `the_restarted_ride_is_a_function_of_the_rng_latch_it_starts_with`**：在重启帧之后、下一局第一帧之前把 `$42E5:$42E4` **两侧同时**改成 `$BEEF`（机器侧 poke；域侧 `into_parts()` 改 `rng_state` 再 `Game::new` 重坐——本证人问的是"状态决定行为"，不是"一个会话骑到底"，所以刻意重坐），先断言两侧对 hi:lo 编码的理解一致，再逐帧对整页与全字段。结果：三个连续重启边界 × 两种子共**六局注入骑乘全部结束在第 493 帧**（同一位置未注入时是 850/850/1335/843 与 1359/1003/1496/1016），两种子互相同、重复三次相同。⇒ **重启开出来的那一局是它起始 RNG 锁存的函数**，模型不需要记任何历史；这也把"注入的历史域能不能跟着走"从推测变成逐帧对账过的事实。
★**勘正 P77w**（原条目已就地加【P77x 勘正】）：`$40F0` 递增跨重启存活 ⇒ 否。`init_game` 先清零、`$40F0` 只把 `0` 推到 `1`，八次读数恒为 `1`，携带不了寿命差异；现象（seed 0 两局等长、seed 2 不等）保留，机制换成上面那条被注入实验正面证明的 RNG 携带。
★**新的开放残差（写清楚，不含糊）**：六条注入骑乘长度与终态全同，页面写数却互不相同（17,383/17,264/17,281 与 17,242/17,166/17,206）——存活的非 RNG 项（saboteur 行走记录／high score／sound 锁存）**改像素不改生死**；哪一项负责这份残差未定。另：`init_game` 每次清 score、两边 diff 的状态里没有命数字段，"重启后是第 N 条命还是第 N 局"从观测量不出来，测试文档两种读法都留着。
本批**不**证明：**第五次重启**（八次锁存覆盖两种子四次重启；按住 paddle／键循环另一点按下仍未量）；RNG 是否唯一存活者；设备读数仍 handed-in；开场态仍取自已开机的机器（域不含 boot）；pageless 场景族未接页。
门禁：**domain 350**／**semantic 428 pass＋13 ignored**／`golden`·`smoke`·`tape_digest` 各 1／fmt `--check` 净／clippy 两 crate 我名下 0。

**—P77y 落地（输入从"handed-in 常数"换成"设备读数"＋弹壳池宽度取证：那条"机器只用 5 槽"是帧边界采样造出来的假线索）**：
P77w/P77x 的账上一直挂着"设备读数仍 handed-in"——测试自己写一个 `GunInput` 递给两侧，只证明域把输入读对了，不证明玩家的键在游戏里有用。这批从总线取读数（`SemanticMachine::device_readings()`：`keyboard` = `$C000` 锁存字节，无副作用不耗 cycle；`paddle_buttons` = `$C061/$C062`；`paddle_count` = 0 是**导出**——`$C064` 时序读数在 paddle 停在 `0.0` 时忙等首读即退，离开静止位直接 `debug_assert` 而不是编一个数），并新增 `domain_device_ride_tests` 三条证人。
★**键驱动的整局证人**：8 帧周期脚本（左 2 帧／右 2 帧／空格 1 帧／空 3 帧）只经设备口进入两侧。seed 0 与 seed 2 **都在第 137 帧自然离场**（`pc=$4044`＝键循环，机器自己走出主循环），每个帧边界整页 8 KiB 逐字节相同＋全字段 diff 空；离场帧的 diff **恰好只有 `restart_pending` 一条**——那一帧机器 `JMP warm_init` 前要先过键循环，域不能跳，只能镜像 warm init 的第一个确定性动作并举粘性标志，于是把这一帧的滞后写成**精确等值断言**而不是"末尾豁免"。反空泛普查（两 seed 全同）：strobe 帧 **87**／开火 strobe **17**／分配 **2**／并发 **2**／`current_gun_angle` ∈ `{0,4,6,8,10,12}`／炸炮 **1**；页面扰动字节 seed 0 **5,276**／seed 2 **7,846**（钉死值，非下界）。
★**锁存语义证人**：`$C010` 清 bit7、留低 7 位 ASCII ⇒ 按住左箭头不放的四帧读数 `[$c4,$44,$44,$44]`，desired 角只被抬一次（+6）；松手重按才再 strobe；`key_up()` 不动锁存字节。⇒ **bit7 是"这一次按下"，不是"正按着"**；一次按下＝一帧 strobe。
★★**弹壳池宽度与"满池不花钱"**：`$5DEF-$5DFD` 从 `X=0` 起 `ADC #$09`＋`CPX #$48`，X∈{0,9,…,63} ⇒ **八条记录**，`SHELL_SLOTS = 8` 第一次拿到机器侧正面证据。逐帧开火：步循环依次交出槽 0,1,…,7，第 9～12 次 `took = None`；先把 score 钉成 **9,999**（否则 `$5BE6` 的减到 0 夹紧会让"没扣分"成为空话），实测被拒四次 **RNG 前后相同且分数前后相同**，被纳八次 **RNG 被三次混合推动、分数各 −1** ⇒ `$5DFF RTS` 确实坐在三次混合与 `JSR $5BE6` **之前**。
★★**"5 个槽"这条假线索的注销（本批最值钱的方法论）**：探针在开局窗口量到机器 shell 状态字节长期为 `[1,1,1,1,1,0,0,0]` 且开火 strobe 仍在继续，一度判成"机器只用 5 槽／域声明 8 槽"的不一致——而两侧逐帧 diff 却一直是空的。真相是**帧边界采样看不见同一帧内的"先死后生"**：`update_shells` 在帧体内先退掉一发，随后的 `$5DEA` 就把那条记录当空槽取走，边界上永远只剩 5 个 1。把量具改成**把步循环停在 `$5DEA` 入口、比较例程前后的八个状态字节**之后，池宽与拒绝行为才第一次可观测。⇒ 口径新增一条：**要证某条腿自己的决定，采样点必须在腿内**；帧边界相等只说明"净效果相同"，不说明"腿没被跳过"——这正是本项目头号残差（轨迹对上了、画腿没跑）的同一家族。
本批**不**证明：paddle 轴的 `paddle_count`（非 parked 需前端时序模型，入口直接断言拒绝）；`$C010` 由帧体哪条腿读（只断言每帧恰好一次 `$5DEA` 到访）；**被拒开火是否武装 `$6CD5/$6CD6`**（静态上 `$5E69` 尾在 `$5DFF` 之后 ⇒ 推论"不武装"，**未测**）；paddle 开火按钮腿属 `domain_button_tests`；本批不含重启边界与长程多局（P77x 的地盘）。

**—P77z 落地（开场态改由域自产，不再取自已开机的机器：attract 边界＝default 快照＋high score，冷开场与重启是同一条转移）**：
此前每条骑乘的起点都是 `boot_quiet_game`——先把 CPU 开进主循环、把状态读回来、再用 `Game::new` 递给域，于是**一局的第一个帧边界始终落在模型外面**：一个想脱离 Apple II 开局的前端没有起点。本批补上这个入口并把它钉住。新入口在 `sabotage-domain/src/game.rs`：`Game::attract(high_score)`（attract 边界）与 `Game::opening(high_score, OpeningInput { restart, late, frame })`（自产的第一个帧边界；`lib.rs` 新增导出 `OpeningInput`）。新文件 `sabotage-semantic/src/domain_opening_tests.rs` 三条证人。
★**attract 边界就是域的空态**：`boot_to_title(Some(hs))` 把 CPU 停在键循环 `$4044`，`Game::attract` 与之**全字段 diff 空**；`DomainSnapshot::default()` 与 attract 快照之间**最多只差 `high_score` 一条**（hs=1_234 → `$42E6=$34`／`$42E7=$12`；hs=0 时连这条都不差），两侧 HIRES **亮点 0 个**、整页 8 KiB 相同。⇒ "default 快照＋空白页"不是替 boot 站位置的占位，它**就是** attract 态；boot 真正交出来的只有一个电池备份高分，其余字段没有需要域去记的 boot 残留。
★★**冷开场与重启是同一条机器转移，且页面由域自己写出来**：机器侧一键 `$D9`＋一帧 ⇒ `pc=$40b4`（帧体内部收尾）；域侧 `Game::opening` 从自己的 attract 出发 ⇒ **全字段 diff 空＋整页 8 KiB 残差 0 字节**，而机器该帧点亮 **228** 个字节（地面／炮座／记分线，故比较不空泛）。RNG 锁存两侧同为 **`$291b`**，且**两种 high score 下是同一个字**——域侧从头到尾没被 poke 过，所以这条相等是域**算**出来的而不是交进来的。机理＝离开键循环的那一帧与离开被炸毁的炮的那一帧走同一段代码（`$4044` → `init_game $5CEC` → reload 尾 → 晚入头 `$40DD` → 帧体**无头**），所以 `restart_frame` 的既有证人在开场处原样成立，不需要第二套规则。
★**从域自产的第一边界起跑的 600 帧骑乘**：仍只经设备口（复用 `domain_device_ride_tests::scripted_key` 的 8 帧脚本）⇒ **600 个帧边界整页逐字节同＋全字段 diff 空**；反空泛普查 strobes **375**／fire strobes **75**／分配 **5**／并发上限 **2**／`current_gun_angle` `{4,6,8,10,12}`／gun-timer 帧 **0**／页面扰动 **49,803** 字节（钉死值）。
★**顺手勘正自己**：attract 边界上机器**一个 HIRES 字节都没点**，高分是画在文本页 `$0400-$07FF` 的——`Game::attract` 注释里那句"它被画在页面上"已就地改成"不在 HIRES 上，文本页不在域内"；文本页这条页轴至今完全没建模，仍是开放项。
本批**不**证明：attract／标题画面本身（文本页未建模，HIRES 上只有黑暗可对齐）；**这条自产开局不会自己走到终局**（无注入板 ⇒ 600 帧内 `exploding_gun_counter` 恒 0，终局与重启边界仍属注入板的 `domain_device_ride_tests`／`domain_game_restart_tests`）；`$43BD` 预置地面数组与软开关仍不属域；`OpeningInput.late` 那对寄存器（X=`$FF`／A=`$34`）仍是机器量来的常数——写错整页就对不上（证人会红），但"为什么恰是这两个值"没有推出。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 350**／**semantic 434 pass＋13 ignored**（P77z 新增 3 条）／`golden`·`smoke`·`tape_digest` 各 1。


**—P78a 落地（P77x 的页面残差归因闭合：载体是 `$52E5` 弹片扫描游标，而域早就带着它；★游标不动 RNG 流，它决定"哪条槽装哪片"）**：
P77x 的账上挂着一条写清楚的开放残差——锁存钉成 `$BEEF` 后三条注入骑乘长度与终态全同、页面写数却不同（`17,383/17,264/17,281` 与 `17,242/17,166/17,206`），当时把嫌疑交给"存活的非 RNG 项"。这批把嫌疑逐项消掉。
★**边界上的存活项逐字节点名**：钉住锁存的边界两侧只差 **64（seed 0）／67（seed 2）个 RAM 字节**，全部身份量出＝`$0083` 弹片列 scratch、`$42BB` 复制保护计数器、para 记录残值 `$436F-$4385`、`$45A1+X` 每列伞兵占位缓存（`try_drop_para` 进入即重建）、`$52E1`/`$52E3` 弹片 scratch、**`$52E5` 弹片扫描游标**、弹壳记录 `$5850-$58A4`／`$58B2-$5906`、声音对 `$6CD5:$6CD6`。
★**归因**：任一组整组清零 ⇒ spread 不动（仍 119）；只清 `$52E5` ⇒ spread **归 0**，两种子三条骑乘写数全等 **17,264** 且**页面轨迹逐帧相同**。游标单字节表（seed 0）＝`0→17,264／1→17,206／2→17,183／4→17,281／7→17,242／11→17,166`，**未钉时那三个残差值正好在表里**（各按该条骑乘到达边界时的游标取值），这是归因成立的判据；`$28` 与 `$FF` 同为 17,226 ⇒ 游标经池自身回绕消费而非裸索引。
★★**机理，以及一次自我否证**：先写的证人假设"`update_shrapnel` 每槽推一次 RNG ⇒ 游标决定后续帧花掉多少 RNG 流"，实测**红的**——只游标不同的两条骑乘第 20 帧锁存就相同。改逐帧量具后机器事实是：**锁存在全部 493 帧逐帧相同**（末值 `$c48d`）⇒ **游标不移动 RNG 流**。真机理＝`add_shrapnel $510E` 从**游标+1**起找空槽 ⇒ 游标决定**哪条槽装哪片**：第一簇弹片落在**第 394 帧**，此前两条骑乘逐槽相同，该帧上两条骑乘携同一组碎片的**循环旋转**，偏移恰＝游标值（1/2/4/7/11 全部实测，14 槽）；旋转保持碎片**集合**不变所以像素不变，直到第 395 帧碎片集合本身分裂、第 396 帧页面分裂（末 100 帧里约 30 帧页面不同）。⇒ **残差是按槽序扫描弹片池的那几条腿（`$5460` 屏门／有序 para-flier 命中／退场与 fizzle）吃了这个旋转**，`tally=f(cursor)` 那张表就是末 100 帧的账单。方法论入册：**先写的机理必须能被机器否证，且被否证后要换量具而不是换说法**。
★**存活项清白（比 P77x 更强）**：锁存＋游标同钉后三条骑乘**逐帧整页相同**，尽管 saboteur 行走记录、high score、声音对仍互不相同 ⇒ 这两种子上它们既不移动像素也不移动生死。
★**零域改动**：`$52E5` 早就是 `DomainSnapshot::shrapnel_cursor`——残差不需要新增状态，它从来不是"未建模的携带者"，而是"没被想到要钉的已携带字节"。⇒ 一个重启边界交给下一局的，就 **RNG 锁存＋弹片扫描游标**两个字节（在这两种子、池为空的这类边界上）。
★**量具纪律（排除性实验必须两侧同钉）**：新增 `Extra{None|Cursor|ZeroGroup}` 的 `pokes()`/`mirror_into()`——清零一个存活组要 poke 机器后把该组字段**从机器读回**域快照；只 poke 机器时边界全字段断言立刻红（域仍带 para 残值），可见"排除某组"若不同钉两侧，测的其实是"我把边界污染了"。
本批**不**证明：池在重启时**非空**的边界（光簇从行走别处起步，偏移是否仍＝游标值未量；`$28/$FF` 的回绕同属此族）；哪一条按槽序的腿第一个吃到旋转；单一种子单一片（seed 0 这一局只有第一簇可比）；`$6CD7` 不计入 sound 组（`$69D6` 每帧重算，属导出量）。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 350**／**semantic 438 pass＋13 ignored**（P78a 新增 4 条）／`golden`·`smoke`·`tape_digest` 各 1。

**—P78b 落地（腿内到访普查：页面相同 ≠ 画腿跑过，于是给抽屉两侧各装一个到访记录器）**：
本项目每一处页面证人比的都是**结果**——`Game::tick` 与机器帧留下同一份 8 KiB。这种相等对两类错误是**盲**的：一条本该跑的腿没跑（一次擦除把画腿本会留下的东西重新点亮，下一帧看起来一模一样），以及一条腿跑了两遍。P77y 已立下办法（**要看一条腿自己的决定，就在腿内采样，别在帧边界采**），这批把它用到炸弹抽屉 `$6A87` 上。
★**机器侧看不进自己的抽屉**：`semantic_routines::dispatch` 把整个 `$69D6` 融合成一步（`0x69d6 => update_bombs`），帧内 pc 从调用者的 `jsr` 直接跳到返回地址，**`$6A87` 永远不等于 pc** ⇒ pc 普查在正常骑乘上读到 **0 次到访**，而页面一直在点亮。量具＝`SemanticMachine::defuse_routines(on)`（新字段 `defused`）：关掉融合层，例程改从 RAM 经生成的指令流＋解释器执行，同一批指令、同一批字节，内部每个地址都可到访。给这个开关发执照的证人＝**同一粒种子骑两遍**（一遍融合、一遍去融合），60 帧上**页面字节与全字段两两相同**，且去融合侧照样落在域的页面上 ⇒ 开关是一扇**观察窗**，不是第二台机器。附带机器事实：去融合并不慢（25 帧 ≈ 0.05 s）。
★**域侧同样看不见**：`Screen::bomb_pass` 故意不收 `arm` 参数（哪条腿是**调用者**知道的），所以页面说不出"这是擦还是画"。新增 `BombDrawLog`（固定窗口，容量 `2 * BOMB_SLOTS`；溢出是**不变量**而非增长路径）＋`Game::arm_bomb_draw_log`/`clear_bomb_draw_log`/`bomb_draw_log`，`bomb_sprite_passes` 在两笔之前各记一条到访；记录器默认**完全惰性**（未 arming 时不写任何字节与状态字段——新域内证人逐字节比了 armed／unarmed 两份页）。`Screen` 的 `PartialEq/Eq` 改成手写**只比 page**，记录器不参与相等，免得观测口污染既有全页断言。
★★**到访的四元组与精灵映射（把"读对了地址"变成机器判定）**：一次到访在入口处读 `$7F`（哪条腿）、`$77`（顶行）、`Y`（左列）、`X`；`X` 是游标表 `$6BC7` 的索引，实测**每条到访上表项都恰＝`8*X`**（表就是 8 字节一项），于是精灵指针 `$6BCE + 表项` 与域侧 `bomb_image(frame)` 取的是**同一个八字节窗口**——普查里那一列才是同一件事的两次读法，而不是两个互不相干的读数。
★★**普查（钉成数字，防"悄悄不再看见抽屉"）**：seed 0 那一局 138 个帧头里 **39** 帧到达抽屉，共 **76** 次到访＝**38 擦 ＋ 38 画**；其余 **99** 帧在帧头上所有炸弹记录皆死、两侧都不发任何一笔；**76 次到访的（腿, 行, 列）三元组互不相同**（`poses == total`，所以普查里没有同位重跑）。另两条控制：键循环停机的帧**两侧都 0 到访**（普查数的不是帧外的东西）；帧头全死 ⇒ **擦笔为 0**，除非该帧内有记录复活（那是死帧能合法进抽屉的唯一方式）。
★**两次自我否证（本批最值钱的部分）**：① 死帧控制起初在 `tick()` **之后**读记录，红了——退场的记录本帧仍欠一次擦除（擦由 `old_status != 0` 门控），控制必须读**帧头**的 `status|old_status`；② 先写的"首帧只画不擦 ⇒ `draw > erase`"也红了，实测 **38/38**——一次出生贡献一笔无配对画、一次退场贡献一笔无配对擦，两者相消；换成 `total == erase + draw`、两条腿都 > 0、`poses == total` 这三条**能成立且仍不空泛**的判据。方法论入册：**控制条件要读在被控事件之前，方向性猜测（">"）不如恒等式。**
★**域内新证人**（`updates.rs::bomb_draw_log_tests`）：记录顺序＝每条记录先 `$69E3`/`$69F4` 擦旧位、再 `$69FF`/`$6A0F` 画新位、槽 0 先于槽 1；`old_status == 0` 的记录只画不擦；两条满额记录正好填满窗口不溢出；擦笔到访带的是**旧 x** 选出的精灵，画笔带新 x；arming 与否页字节与返回值全同。
本批**不**证明：普查只覆盖**炸弹**抽屉 `$69D6` 调的那条合并体 `$6A87`——弹片 `$5402`／伞兵／flier／炮座抽屉各有入口和各自的融合主人，仍要各配一把；一笔**内部**除了入口状态说明了什么之外没有新结论（那一层的字节等价属 P74a）；"帧头全死 ⇒ 无到访"是关于**观测到的骑乘**的陈述，不是"没有别的代码路径进 `$6A87`"的静态证明；执照证人只骑了 60 帧、一种子；融合层仍拥有其余例程，去融合只对这 60 帧被验证为同机。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 351**／**semantic 441 pass＋13 ignored**（P78b 新增 semantic 3 条＋domain 1 条）／`golden`·`smoke`·`tape_digest` 各 1。

**—P79a 落地（页面新鲜度落到 `$81`：一条腿读的到底是哪一页——76/76 条合并笔上域自己的页面时刻＝机器在 `jsr $6A87` 捕获的那一页；把帧边界那一页喂给同一个碰撞问题 ⇒ 38 条画腿里 29 条答错）**：
P78b 把证人从"结果"推到"到访"，但它仍留下一格空白：**页面证人比的是输出，而一条腿的碰撞答案是"它读到那一瞬间的页面"的函数**。帧内页面从来不是 settled 的——`$69D6` 把一条记录的擦与画背靠背跑，槽 0 那一对跑在槽 1 之前，`do_updates` 更早还把炮弹／伞兵／飞机／炮座的重画压在同一批字节上。**合并不在乎它读到什么（同一个字节写同一个地址），只有碰撞答案在乎** ⇒ 一个每帧只取一次页面的调用者可以字节全对、答案全错。P71 从外面量过炮弹 `$5F58` 探针的 staleness（`stale_gate_flips`），这批在**炸弹抽屉自己的 `$81`** 上、从腿内量。
★**机侧"腿读了哪一页"**：在 `pc == $6A87` 处（腿尚未合并任何东西）捕获机器 8 KiB，用新域内函数 `page_digest_of`（32-bit FNV-1a）压成一个数，放进到访记录 `BombDrawArrival::page_digest`；域侧在 `bomb_sprite_passes` 里**自己那次 `bomb_pass` 之前**调同一个函数 ⇒ 两条独立次序在各自工作的同一点取摘要，摘要相等就是新鲜度本身。选摘要不选副本：一位数的固定开销，且文档写明它**不是校验和**——只用来指向一页还能逐字节去读的东西。
★**机侧"腿答了什么"（不靠地址表找返回点）**：入口时调用者的 `jsr` 已把返回地址压栈 ⇒ **`SP == 入口SP + 2` 就是腿结束的那一刻**，在那里读 `$81`；嵌套的 `$6AC9`/`$6ACF`/`$512F` 对称进出栈，伪造不了这个深度。另加自查：每次退出必须落在 `$69D6-$6A86`（炸弹例程自己的身体）内，否则就是抓到了别人的 `rts`。
★★**机器事实：`$81` 是本笔的答案，不是计数**——`$69DF` 每槽清一次，`check_bomb_coll` 首次接触 `sta #$01`（**不是 inc**），且 `$6AD4` 先测 `$7F` ⇒ **擦腿根本走不到写 `$81` 的那段**；实测 38/38 条擦腿退出时 `$81` 仍为 0，并已写成断言（哪天不为 0 就说明读数点选错了）。
★★**普查（seed 0 去融合骑乘到自然终局，`domain_bomb_freshness_tests`）**：**76 条合并笔上，域在自己 `bomb_pass` 时刻的页面摘要 76/76 等于机器在 `jsr $6A87` 的捕获**；**38 条画腿里 37 条**读的页面在帧内已经动过；同一个碰撞问题改问**帧边界那一页** ⇒ **38 条里 29 条答错**。那 29 条的机理是量出来的不是叙述的：**全部落在同一帧里同一条记录自己的擦除遍刚清掉的窗口内**（判定＝`row_after ∈ [row_e+1, row_e+4]` 且 `|col − col_e| ≤ 1`）——炸弹每帧下落数行，新的 4 行精灵与自己刚擦掉的位置重叠，于是拿着边界页的调用者把**它自己刚擦掉的精灵**当成一次视频接触，在机器读到暗页、把标志留清的帧上点亮 `$81`。旁证：**38/38 条擦腿合并于亮字节**（擦除遍正该找到自己的记录亮着 ⇒ 腿瞄的是自己那条记录，不是随便一片天空）。
★**域内证人**（`updates.rs::bomb_draw_log_tests::each_arrival_carries_the_page_its_own_pass_read`）：摘要取自合并**之前**——帧内第一条到访＝暗页摘要，三条到访互不相同，且不等于本笔留下的页面摘要。P78b 的机侧到访证人同步升级：`Arrival` 现在带 `page_digest`，所以那批逐帧序列**同时校验页面时刻**。
★**顺手勘正一处会误导帧模型现状的旧文档**：`updates.rs::shrapnel_draw_leg` 原写"P77g 之后域只暴露这条腿＋机器对拍，中间什么都没有"——**错**：带页面的帧每帧调的就是 `update_shrapnel_with_page_and_tails`（`clock.rs` 的 `$52EE` 段），次序＝`$52F2` 擦遍 → 逐槽 `$5402` 重载 → `$5460` 门（读的就是前面各槽已经画上去的那一页）→ para／flier 命中腿与它们的尾 → 本画腿 → 物理；这条腿**早已在领域帧循环内并参与整帧差分**，不在循环里的只是无页面的运动切片（登记过的分歧）。同批做了一次**页作者可达性普查**（口径＝剥掉 `#[cfg(test)]` mod 后的调用图，从 `tick_with_screen`/`update_game_with_screen`/`restart_frame`/`opening` 出发）⇒ `Screen` 的 **17 个页作者全部可达**，"还有画手没进帧循环"这句旧话在 **HIRES 这条轴上已不成立**；真正没建模的是**文本页 `$0400-$07FF`**（连对象都还没有）。
**与本批口径的关系（为什么不表现为残差下降）**：按"每接入一条实体规则就要看原页面差分残差下降"的验收口径，P79a 不新增画手，因此不动残差；它收紧的是**读时刻契约**——把"帧末页面相同"升级为"腿读到的那一页相同"，并在 `$81` 上把"帧边界取一页"这种最自然的接帧方式**证伪**。完整帧循环若只按段次序拼函数、页面只在帧边界同步一次，就会拿到这 29 条错误答案，所以这条契约属于"帧循环集成"这一步本身，不是额外的取证。
本批**不**证明：真阳性很薄——38 条画腿只有 **1** 条真把 `$81` 留下 ⇒ 29 条翻案＝28 假阳＋1 丢失，需要一条炸弹真打中炮弹的骑乘才能加宽；只量了"帧边界页"这**一种**过期喂法（上一帧页、两槽共用一页都没量）；只覆盖炸弹抽屉（弹片 `$5460` 门、para `check_fall_hit` 各需自己的读数点）；没说错误次序对**后续帧**的影响（翻案数只说这一笔这一帧这一粒种子）；`page_digest_of` 不是校验和，32 位碰撞只会让证人变松、不会让它变错。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 352**／**semantic 443 pass＋13 ignored**（P79a 新增 semantic 2 条＋domain 1 条）／`golden`·`smoke`·`tape_digest` 各 1。

**—P80a 落地（页面新鲜度搬到 `$5460` 弹片段门：门读的是别的槽刚画上去的那一页——16 条自然骑乘／7,482 帧里 3,992 条 live 门访问**全部**折出与机器相同的页面时刻；把帧边界那一页喂给同一个门 ⇒ 2,260 条答错，机理逐条归因）**：
P79a 在炸弹抽屉自己的 `$81` 上证伪了"每帧取一次页面"，但那次的读数点要靠 `defuse_routines` 把融合拆开才找得到。**弹片段（`$52EE`）的门不用**：`$5460 TestShrapnelColl` 是**例程边界**——`update_shrapnel` 里 `jsr $534D` 就是它，域在自己的循环里同址调用同一个门 ⇒ 读数点免费。这批把新鲜度量具从"一次性取证"升级成 **`Screen` 上的常驻状态**：新 `gate_probe_fold`（32-bit FNV-1a 链接，可续折，文档写明它**是 pointer 不是校验和**）＋ `GateProbe { armed, calls, opened, fold }`，`shrapnel_gate` 改 `&mut self` 以便每答一次记一次到访。
★★**机器事实：门问得比域勤**——机器每进一次 `$52EE` 对**全部十四槽**都问 `$5460`，答完才跑 `$5354 CMP #$03`；`status < 3` 的答案没人用，**域在同一处短路不问**。实测 `calls == segment_entries × 14` 精确成立（104,972 == 7,498 × 14），live 只有 **3,992 条（3.8%）**；折值只在 live 门上比，两侧调用数并列报出（`domain_calls == live_calls` 逐帧断言），这个不对称是**报出来**的，不是折进同一个数里抹平的。
★★**普查（8 seeds × {quiet, bomber wave} 共 16 条 `Game` 驱动骑乘，`domain_shrapnel_gate_freshness_tests`）**：**3,992 条 live 门访问，域自己折出的页面时刻 3,992/3,992 等于机器在 `jsr $534D` 捕获的那一页**（逐帧比整页字节＋逐帧比 `(calls, fold)`）；**3,986/3,992 条 live 门读的页面在帧内已经动过**——帧内页面从不 settled。同一个门问题改问**帧边界那一页** ⇒ **2,260 条答错（56.6%）**：**304 条漏亮**（机器开了，边界页答关）＋**1,956 条假亮**（机器关着，边界页答开）。
★★**机理是量出来的，不是叙述的**：**`flipped_before_segment == 0`** ⇒ 账单**全部**在 `$52EE` 身体内部，没有一条来自帧内更早的其它段；**1,956 条假亮 100% 归 `OwnErasePass`**（`flipped_by_own_erase_pass == phantom_opens` 逐条骑乘成立）——`$52F2` 帧头擦除遍刚把这条弹片自己的精灵擦掉，于是拿边界页的调用者**把它自己刚擦掉的精灵**当成视频接触；几何旁证：**1,880/1,956** 条的 5×2 判据窗与**它自己**的擦除窗重叠，**1,955/1,956** 与**某个槽**的擦除窗重叠（差的那 1 条是邻近判据自身 5 行×2 字节的上限，登记为开放项，不平滑）；**304 条漏亮 100% 归 `EarlierSlot`**（同帧前面某槽的 `$5362` 画笔或它放下的尾）。
★**harness 自查两条（跑出来的，都留成断言）**：每次门访问 `$85 < 14`（门拿它当弹片表下标，越界＝读数点抓到了别人的调用）；`is_first` 每帧**至多**一条为真，**帧 0 允许多一条**——`boot_quiet_game` 在循环第一次 `begin_frame` 前已跑过一次 `$52EE`，其门访问在帧 0 被 drain，同一笔残留正是 `segment_entries` 比 `frames` 多 16（每粒种子一条）的来源。
★**口径**：候选答案用**生产代码** `Screen::shrapnel_gate` 问三份反事实页（帧边界页／本段 `$52EE` 入口页／本帧第一次进门页），不另写一份判据副本；harness 自证＝对机器 live 页问出的结果必须等于机器自己的 `C`。`status/old_row/old_col` 一律从 `$5896/$58CE/$58C0` **读**，不推断。
**与本批口径的关系（为什么不表现为残差下降）**：P80a 不新增画手，因此不动残差；它收紧的仍是**读时刻契约**，但这次落在**弹片段的门**上，并给出接帧循环的一条硬次序——**门必须在 `$52F2` 擦遍之后、在逐槽画笔之间**，而不是帧边界同步一次页面再逐槽问；按后者拼的帧循环会拿到这 2,260 条错误答案。
本批**不**证明：`flipped_before_segment == 0` 是这 16 条带的**读数**，不是证成的不变量（`before` 类仍会出现，出现即本批断言红）；只量了"帧边界页"这**一种**过期喂法（上一帧页、多槽共用一页都没量）；只数了门**开不开**，没跟到门后 `$5354`／para／flier 命中规则在**后续帧**的传导；`stale_flips_any_status`（2,382）只是 live 账单的背景，不是又一个契约；`GateProbe::fold` 不是校验和，32 位碰撞只会让证人变松、不会让它变错；文本页 `$0400-$07FF` 仍未建模。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 354**／**semantic 445 pass＋13 ignored**（P80a 新增 semantic 2 条＋domain 2 条）／`golden`·`smoke`·`tape_digest` 各 1。

**—P81a 落地（第二条页轴进了域：文本页 `$0400-$07FF` 有了对象，四个打印例程逐字节对拍）**：
P79a 的可达性普查把"还有画手没进帧循环"这句旧话在 HIRES 轴上作废，同时点名真正的空白是**文本页连对象都没有**——attract／标题／记分文本在域里没有作者。这批补那条轴的第一步。
★**新对象 `TextPage`（`sabotage-domain/src/text.rs`）**：1,024 字节页 + 机器三个游标字节的域内同位（`$76/$77` 行指针、`$78` 列、`$7E` 前导零旗标），方法按入口地址命名：`set_text_ptr $718A`／`output_char $719A`／`print_digit $7160`／`print_digit_maybe $7155`／`print_dec16 $7131`／`print_string $7166`。
★★**机器事实一：行表的带内步距是 `$80`，而一行只画 `$28`**——`$71A3/$71A4` 的 24 条逐项等于 `0x0400 + (row%8)*$80 + (row/8)*$28`。⇒ **`TEXT_COLS=40` 是玩法宽度，不是内存布局**：行 0 的第 41 个字符写在 `$0428`＝**行 8 的首字节**（第三条带），机器毫不在意——`output_char` 只是 `($76)+$78` 的 16 位加法；只有行 23 的 41..48 号字节真越出 `$07FF`，那里模型**报告地址**（返回 `Some(addr)`）而不是偷偷丢掉。
★★**机器事实二：`output_char` 自己读列**（`LDY $78` 是它的第一条指令），所以连续打印自动走列；**`$7E` 在零测试之前写入**，于是第一个非零数字"既开门又打印"；最后一位走 `JMP $7160`（不是 `JSR`）⇒ **值为 0 也照印一个 `0`**。
★**五条证人（`domain_text_page_tests`，整窗＝1 KiB + `$76/$77/$78/$7E`）**：行表公式 vs ROM 表（24 行）；`$718A` 96 例游标相同且**整页一字节未动**；`output_char` 120 例（4 行×5 列×6 字符，含越 40 列与越页的行 23，off-page 支路真被走到）；`print_dec16` 100 例 BCD 对（含非十进制半字节 `$0F/$A5/$FF`：`$F` 印成 `?` 是被钉住的行为，不是绕开的分支）；`print_string` 5 例（空串／已带 bit7／整行 40 字符／越到下一带的尾巴）。两侧游标都由**机器的 `$718A` 自己算**，页面同一个非均匀图案起步，谁也不从谁的结果播种。`$7C/$7D` 与 `$7A/$7B` **故意不进比较窗**：域不持这两个对象，比了就是拿机器比机器还长得像证人。
**与本批口径的关系**：这仍是"造对象＋钉例程"的一步，**没有任何一帧玩法画文本**（`Game::tick` 里没有文本写入点），所以不动 HIRES 残差；它把文本轴从"连对象都没有"推到"例程可自主产出、等接入"。
本批**不**证明：`$6D8C print_title` 仍未建模——它在**同一个 dispatch arm 内**直接调用上面这些例程（入口级普查看不见那批访问），其内联字符串要先作为数据入库；`$7A/$7B` 是代码流游标，不进域是模型选择；行 ≥ 24 的 `set_text_ptr` 域拒答原样退回，机器读表后字节的行为未取证；文本页的**作者全集**仍未普查（本批只证这四个例程与机器逐字节相同）。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 360**（+6：`text::tests` 六条）／**semantic 450 pass＋13 ignored**（+5，本模块 0.07 s）／`golden`·`smoke`·`tape_digest` 各 1。

**—P82a 落地（第一条完整的**画面**进了域：`$6D8C print_title` 的脚本作为数据，`Game::attract` 自己产出文本页）**：
P81a 给了文本页对象和四个打印例程，但域里没有一个调用者，attract／标题画面仍"没有作者"。这批补上调用者与它的数据。
★**新数据 `sabotage-domain/src/title.rs`**：`TitleOp{String{row,col,glyphs} / Number(ScoreSlot) / Glyph(u8)}`＋`TITLE_OPS`（27 条，逐条注明机器到达它的地址）＋`TITLE_CLEAR_GLYPH=$A0`；`TextPage::print_title(current, high)` 先跑 `$6D8C-$6DA4` 填充遍（新原语 `TextPage::fill_row`，只写该行自己的 40 字节，不碰 `$78`），再按机器顺序重放；`Game` 新增 `text: Option<TextPage>`／`Game::text()`。24 条 ROM 内联字符串（`JSR $7166` 之后紧跟的字节）从 post-boot RAM 像里取出入库，共 684 字符。
★★**机器事实一：记分数字没有坐标**——两处 `JSR $7131` 前都没有 `JSR $718A`，数字落在标签打完时 `$78` 所在列（`SCORE:`@列 5 宽 6 ⇒ 数字在列 11；`HIGH SCORE:`@列 21 ⇒ 数字在列 32）。证人用 0/7/1234/9999 同时钉住"位置由标签决定、位数由前导零决定"。
★★**机器事实二：`$6FBA` 是裸 `output_char #$2C`**——逗号写在 `KEYBOARD` 留下的游标上，下一条串从列 9 起；行 13 的 `KEYBOARD,  PRESSING …` 是**顺序**的产物，不是某条串的排版。
★**机器事实三：`$A0` 既是填充字节也是空格字形**（`LDA #$A0` 直接 `STA`，不经 `ORA #$80`）⇒ 串里的空格与填充不可区分，重印在空格处幂等；"非 `$A0` 单元"只数得到 543 个非空格字形＋分数位数（一位高分 545／四位 548，已钉）。
★★**机器事实四：1,024 字节里只有 960 属于画面**——24 行 × 40 列之外，每条 128 字节带尾的 8 字节（共 64）**显示硬件从不读**（`apple2-machine` `video.rs:103` `render_text` 只取那 960），且打印例程造不出指向它们的地址（行基址＋列 ≤ 40 只会越到**下一条带的行 0**）。域因此对那 64 字节**不声称作者身份**（`displayed()`／`off_screen()` 两个口），机器留在那儿的是 boot 后 RAM 垃圾（实测非零，已钉"`$6D8C` 一字节未动"）。
★★**机器事实五：`$6D8C` 只有一个调用者**（全反汇编唯一一处 `JSR $6D8C` 在 `$402C`）⇒ 终止与重启都**不重印**：`boot_quiet_game(1234)`＋`seed_bomber_wave` 骑到 `$4044`、停车 8 帧、`Y` 重启、再 300 帧，**446 个帧边界上文本页哈希一步未动**，画面仍是 boot 印的那页，**当前分数位仍是 boot 时刻的 `0`**。⇒ `Game::text()` 无须逐帧维护；`Game::new`（中局快照收编）返回 `None` 是**模型选择**——中局快照重建不了"boot 当时印了什么"。
★**三条证人（`domain_title_screen_tests`）**：960 显示单元＋`$78`/`$7E` 逐格相等（4 个高分）；**关掉融合层**（`defuse_routines(true)`，生成的真指令流执行 `$6D8C`，`LDX/LDY` 操作数是 ROM 那一份）仍逐格相等且 fused==defused ⇒ 证人不是给转录打分；一命＋重启全程文本页不动。
**与本批口径的关系**：这是域第一次**自主产出一整屏**（不是又一条实体规则），但它在**第二条页轴**上，不新增 HIRES 画手，因此**不动 HIRES 残差**；残差账仍挂在下一刀候选②。
本批**不**证明：文本页**作者全集仍未普查**（"净变化为 0"看不见写回相同字节的写手，未做 P79a/P80a 式逐 store 普查）；那 64 个 off-screen 字节不进域；`(Y/N)?` 之后机器怎么读答案（键循环对 `$C000` 的读法、`$6D8C` 尾段）未取证；行 ≥ 24 仍拒答；`$7A/$7B` 仍是机器侧游标。
门禁：fmt `--check` 净／clippy 两 crate 我名下 0 警告／**domain 363**（+3）／**semantic 453 pass＋13 ignored**（+3）／`golden`·`smoke`·`tape_digest` 各 1。

**—P83a 落地（文本页作者普查闭合：store 级量具＋一个净零隐藏写手当场入网）**：
`domain_text_author_tests` 用 `CensusBus` 包住 `Apple2Bus` 记录每一条 store，无辜性（fused/defused 两档逐帧 pc/sp/cycles/RAM 与孪生普通机全等）与活性对照（同 run HIRES store>0）都过。boot 作者＝`$6D9C`（标题脚本填充遍，960=24×40，值仅 `$A0`）＋`$719E`（`output_char`，690 笔 41 值），off-screen 64 字节零 store；10 条 live ride **play 期零 store**；唯一作者事件是 game-over 帧经 `$400E` WARM_INIT 的热重启重印——1650 笔、帧内 1096 字节挪动、页面净零，hash 类证人（P82a 的 446 边界）对它全盲。**勘正 P82a 事实⑥**："终止之后不重印"不成立，终止恰伴随同页重印；"不重印"只在一命之内与 `Y` 重启成立。静态名册（listing 复算）：直接寻址入窗 store 0 条，`(zp),Y` 共 60 站（$76×41，其中 39 站是 HIRES 画手共用指针）。域后果：`Game::text()` 的零逐帧维护拿到 store 级依据；game-over→重印的生命周期转移尚未进域（下一刀候选）。门禁：domain 363／semantic 456（+3）。

**—P84a 落地（game-over 边界 `$400E` 进域：`Game::warm_init`，并勘正 P83a 的一处推断）**：
反汇编 `$400E-$4044` 三段即契约——BCD 比较＋够格才把分数拷进高分（`$400E-$4029`）、`JSR $6D8C` 重印 attract 文本页（`$402C`）、keyloop（`$4044`）。**不清分数、不清实体槽、HIRES 页面一字节不动**（defused 从首站 `$400E` 步进到 keyloop，页面 hash 未动——上一帧残影站过 keyloop，故 `Game::warm_init` 不得碰 `Screen`）。域侧新增 `Game::warm_init()`：幂等 promote 高分＋`print_title(活分数, 新高分)`；`restart_pending` 保持置位（清除者是 `Y` 重启的 reload 尾 `$405F-$40B1`，不在本边界）；中局收编的 `Game::new` 会话经此边界第一次拿到文本页。机器证人 6 条（`domain_game_over_tests` 3＋域单测 3）：0500 分死亡→分数原样存活、高分不动、页面＝`print_title(0500,1234)` **≠boot 页**；9999 分死亡→拷贝先于打印、页上高分位读 9999、域的 `promote_high_score` 与机器 CMP 链一致。**勘正 P83a**："重印结果＝boot 页"成立只因本批 rides 全为 0 分死亡；机器从不"先清分数"。门禁：domain 366（+3）／semantic 459（+3）。

**—P85a 落地（生命周期第一次被一条 ride 走完：文本页进了整帧差分，残影与临终印页原样进第二命）**：
P77t 骑到死亡帧就 `break`；`domain_game_restart_tests` 骑满两命但没有文本页可对；P83a 的"play 期零 store"与 P84a 的重印契约都是在**停着的板**上证的。新证人 `a_rebooted_ride_prints_its_own_score_and_carries_both_pages_into_the_second_life` 是那条**长出来的迁移**：同一个 `Game` 依次 `tick×138 → warm_init → keyloop×8（StillWaiting） → restart_frame → tick×200`，每个帧边界要求 **HIRES 整页 byte-equal ＋ 文本页 960 显示单元 byte-equal ＋ `diff_fields` 全空**，全 ride 唯一例外是死亡帧的 `restart_pending`。三件此前是推断的事现在是钉住的机器事实：① **印的是这一命自己的分数**——ride 带 `0500` 活分数死亡，域产出 `print_title(0500,1234)` 且实测 `≠` boot 页（`0000` 那页）；② **死亡帧的 HIRES 残影站过 keyloop 并原样成为第二命的第一页**——停车 8 帧与 restart 帧的整页 byte-equal 就是这条陈述的全部形式，域里不需要独立的"残影"模型；③ **印页悬在第二命之上**——`init_game` 不重印（P82a 静态：`$6D8C` 唯一调用点在 `$402C`；本批动态复现），第二命的分数格仍显示上一命的临终分数。`$40DD` 闩锁在**第九条**边界复现 `(46, X=$FF, A=$34)`；第二命 200 帧 `5,438` 次页面字节翻转作活性对照。
**与本批口径的关系**：这是"新增规则必须进帧循环并参与整帧差分"第一次用在**生命周期**而不是画手上——被接进整帧差分的对象是边界本身，P83a 的静态 store 普查与 P84a 的边界契约在此接成动态逐帧对账的两端。
本批**不**证明：`warm_init` 仍由调用方显式触发（`Game::tick` 不在 flag 置起后自动驱动该边界，取消它是 P86a）；机器在死亡帧**内部**完成重印，域把它放在帧边界之后，**帧内顺序不声称**；第二次死亡与多命串联；`$CE`/`$D9` 之外的按键（归 restart 线）。
门禁：fmt `--check` 净／clippy 我名下 0／**domain 366**（±0）／**semantic 460 pass＋13 ignored**（+1，本条 0.4 s）／`golden`·`smoke`·`tape_digest` 各 1。

**—P86a 落地（死亡边界进帧内：`Game::tick` 在死掉的那一帧自己跑 `$400E`，调用方不再持有它）**：
`tick` 记 `restart_pending` 的旧值，帧体之后**只在 rising edge** 调 `warm_init`——机器的死亡帧不是停在帧体尾，而是 `DEC` 归零落到 `$400E` 才进 `$4044`，所以停在帧体尾的域比板**慢一帧**，且忘记补调的调用方会静默留着旧文本页。选边沿不选电平，因为 `restart_pending` 在整个 keyloop 保持置位而机器不重印（`$6D8C` 唯一调用点 `$402C` 不在帧体里）；`init_game` 清旗 ⇒ 第二次死亡再印一次、拷贝仍先于打印。`debug_assert!(!restart_pending)` 把"keyloop 没有帧体"写成 API 约束（旗已置位只能 `restart_frame`）。
**证人怎么改的**：机器侧 P85a 那条 ride **删掉**显式 `game.warm_init()`，改为死亡帧直接取 `game.text()` 与 `displayed_of(&m)` 逐格相等且 `≠`boot 页，并在死亡帧之前每帧断言 `text().is_none()`；460 条 semantic 全绿 ⇒ 重印确实发生在死亡帧内部。域侧新增三条（`tick_warm_init_tests`）：`$42DE==1` 一帧即死→印 `print_title(0500,1234)`；`$42DE==0x20` 不死→仍 `None`；`restart_frame` 清旗后印张不动、第二次死亡印 `print_title(1234,1234)`（边沿触发，非一次性闩锁）。变异检验：边沿驱动置 `false` ⇒ ride 与 2/3 域证人当场红。
本批**不**证明：重印相对死亡帧**页面**写入的先后（两条页轴，帧边界对账看不见帧内顺序）；多命串联的机器侧逐帧差分（第二命只骑 200 帧）；电平触发在机器上被否证（keyloop 期间分数不变，两种触发在可观测面上等价——选边沿的根据是"机器在 keyloop 不印"这条 store 级事实）。
门禁：fmt `--check` 净／clippy 我名下 0／**domain 369**（+3）／**semantic 460 pass＋13 ignored**（±0）／`golden`·`smoke`·`tape_digest` 各 1。

**—P87a 落地（屋里没有板子：域自己打完一局，回放证人第一次有牙齿，并量出存档少带了一样东西）**：
`sabotage-domain` 的 `[dependencies]` 为空，"不依赖模拟器"因此一直是**结构事实**而不是可检验的主张——此前每条证人都是"域的输出 == 板的输出"，承重的是板。`lifecycle_tests` 换问法：只给域一个高分（`SAVED_HIGH=3412`）、一个八帧循环的脚本玩家和它自己的规则，骑 6,000 帧（六条命、六次重启、无板、1.3 s），钉住六次死亡帧 `[1050,2109,2670,3479,4572,5301]`、临终分数 `[0,1,0,2,0,0]`、六张临终页面、5,571 个改动页面的帧、24 种声音对、`max_live=[3,4,7,0,14]`、`mode_counter=699`，并要求每帧高分单调、18 个停车帧零画零擦零印、临终印页逐格等于 `print_title(活分数, 高分)` 且 960 格 bit7 全置。
**方法上的收获比读数更重要**：fork 证人（`Game::into_parts` → `Game::new` 续跑）此前只比页面 digest，植入 `Game::new` 里 `heli_mode_counter = 0` 的变异体**没有让它变红**——那个计数器要 ~768 帧才影响画面。判据换成状态（round trip 比整页 8,192 字节与全字段，之后 1,000 帧**逐帧**比 snapshot 指纹）后同一变异体当场红，而同一个测试函数里那条页面 digest 断言照绿。⇒ 本仓立规矩：**只比投影的证人不算证人；新证人以"植入一个错误会不会红"为准入门槛**。
**量出来的洞**：`DomainSnapshot` 不带 40 列文本页，所以 `Game::new` 之后的会话没有印张（这是 `Game::new` 的既有文档承诺），直到死亡帧 `warm_init` 从活分数重建——本 fork 起 46 帧（失配 `[1000,1045]`，重建在 latch 上升帧 1046 的 tick）；而 `stale_prints=2178/6000` 说明一条会话平时挂着的印张在**三分之一的帧**上并非当前分数应印的样子：文本页是**状态**，不是可重算的派生物（机器侧同构事实＝P83a 的"play 期 `$0400-$07FF` 零 store"）。于是"一个 `Game` 就是完整存档"这句话必须收窄——要么文本页进存档，要么"存档"限定为 HIRES＋实体；两者皆可，含糊不可。
**顺带钉住的规则事实**：六条命的无板长程里**没有一颗炸弹**，且不是模型缺规则（`rules::bomb_drop_gate_open` 在），而是下弹波相要 ~4,608 帧不被 `init_game`（每次重启清 `heli_mode_counter`）打断才开——这正是板侧 ride 一律 `seed_bomber_wave` 的原因；开放问题原样记在 `PIN_MAX_LIVE` 的注释里。
本批**不**证明：上述任何一条与 Apple II 相符（板侧 rides 只骑一两百帧，长程机器侧逐帧对账未做）；文本页进存档未做。
门禁：fmt `--check` 净／clippy 我名下 0／**domain 371**（+2）／**semantic 460 pass＋13 ignored**（±0）／`golden`·`smoke`·`tape_digest` 各 1。

**—P88a 落地（文本轴进最长的那几条板侧 ride：P87a 那个洞的板侧前提被逐帧钉住）**：
P87a 量出"文本页是状态而 `DomainSnapshot` 不带它"，但域里 pageless 的中局收编（`Game::new`）要忠实，需要一个板侧前提：play 期板子自己不往 `$0400-$07FF` 写。该前提此前只有 store 普查（P83a）与 P85a 一条短 ride 支持，restart 线（~2,500 边界/seed×2 seed 加三条 injected ride）与 device ride 从没比过文本轴。新量具 `TextAxis` 只有两臂：域有印张 → 与板的 960 显示单元逐格相等；域没有印张 → 板的页面必须等于**上一个边界**的（逐边界 delta：与起点比会漏"动一次又动回来"，也会在正确长 ride 上因 boot 页 ≠ 死亡印页而假红）。接进 `ride_life`／`ride_frames`／`park_and_restart`（含 8 个停车帧与 restart 帧——`init_game` 不重印，两壁挂同一张临终印张）／`ride_injected`／`ride_injected_pinned`（restart 后**重新收编**那段正好落在第二臂）／device ride。全绿 ⇒ 板上 play 期文本页逐帧不动，且死亡帧域自己跑的 `$400E` 重印与板逐格相同（P86a 的边沿触发在 2,500 边界规模上成立）。
**入门检验按 P87b 立的规矩补齐**：两条臂各一条 `#[should_panic]`（域印 `7856` vs 板 `1234`；两边界之间 poke 一笔 `$0400`），另把 `warm_init` 的 `print_title(score, high)` 植入成 `print_title(high, high)` ⇒ 四条 restart ride 红在 `frame 213 (the death frame): the printout left the machine's 40-column page`。
**勘正**：`domain_device_ride_tests` 把 `restart_pending` 的差异描述成"域滞后一帧、只镜像 warm init 的第一个确定性动作"——P86a 后不成立，注释改为"该边界唯一允许差的字段是旗，其余字段、整页与印张都必须相同"。
本批**不**证明：死亡帧**帧内**重印与页面写入的先后（帧边界对账看不见帧内顺序）；`$0400-$07FF` 不被任何行覆盖的 64 字节；**文本页进存档仍未做**——P87a 的洞原样在，本批只证明它在 play 期不咬人。
门禁：fmt `--check` 净／clippy 我名下 0／**domain 371**（±0）／**semantic 462 pass＋13 ignored**（+2，整套 129.8 s）。

**——P89a 落地后追加**：第 4 节第 4 关（完整帧差分）第一次有了全命尺度的板对板：`the_board_free_script_rides_the_board_to_its_first_death` 让 `Game::tick()` 从自己的开局起步，每帧以 `board_free_latch` 预测 `device_readings()`（相等被断言，不是假定），三轴（HIRES 全页 + 40 列文本页 + 全字段）同步 1,046 帧直到板离开 MAIN，再穿 8 帧停车、跨过 `$40DD` 闩锁重启并续跑 60 帧；植入 `warm_init` 重印参数后证人即红，非空洞性已示。仍未越过的：这一命 0 分死亡使本 ride 文本轴分不出重印与陈旧（区分在 0500 分死亡 ride）；6,000 帧轨迹、bomber 阶段、存档带文本页三项照旧开放。它不改变总体比例判断——单条轨迹、单一脚本——但证明帧循环闭环不是设计愿望。

**——P90a 落地后追加**：印张现在是契约状态而不是页面副本：`DomainSnapshot::printout` 用两个字节声明"最后一次是谁印的"，`Game::new` 据此在第 0 帧就重建 40 列页面，P87a 量化的 46 帧无页洞在存档侧闭合（fork 证人的残差从 46 改 0，改口径前它确实红过一次）。判定力实测在 0500 分死亡上：boot 声明与死亡声明印出不同的页，adoption 边界即可分岔；错误的声明在 960 格对比下差 2 格当场红。仍未闭合的：机侧只会说"未观测"，从页面字节反查声明的导出没有做；64 个不可见字节与光标不进契约。对第 3 关（副作用统一进帧级状态）而言，这一步把"打印物是状态、不是派生量"从测量结论变成了类型系统里的事实。

**——P91a 落地后追加**：读时刻这一关从"逐函数对拍"进到"逐读数对折"。伞兵画手 `$4C8E` 的四道门嵌在它自己的逐 store 序列里，既不是程序边界（P80a 的破片门可以站在 `jsr $534D` 两侧），也不是整帧问题：本批把机侧钩子放在 `LDA ($76),Y` 已跑、`EOR/STA` 未跑的那一点，把域侧折叠放进 `Screen::para_sprite_pass_probed` 同一笔 store 之前，两侧折同一个 `para_gate_fold(页地址, 答案, 整页 digest)`，16 条 ride／7,482 帧／26,016 个读数**逐帧折子相等**，并有独立交叉核对——`$4CE6` 自己的入口计数等于开门数（2＝2）。两个副产品比"通过"更有用：① 26,016 个读数**全部**落在帧边界之后已被移动的页面上，改用帧边界喂页会造出 18,828 个幻影开门而一个真开门都不漏，这正是 P77m 担心的过标在自然玩法里的确切形状；② 这 18,828 个全部由同一条 record 自己的 `$4B7A` 擦除腿按 XOR 律逐字节解释（恒等式"边界字节 == 现字节 XOR 那笔写的 mask"；若机制另有其人，1/256 的巧合率不可能 18,828 全中），于是"画手擦掉自己脚下的字节"从机制说明升为计数。诚实的边界：自然玩法里门只开 2 次，开门支仍由 P77m 的 poke 页证人承担；`BeforeSegment`／`OwnHeadRows`／`EarlierRecord` 三类在本批为空，只有单元证人钉住判据。总体比例不动——它把第 3 关（页面碰撞副作用的时序契约）里伞兵这条腿的读时刻划掉，`$5F58`（P71 已测出会读到过期页）仍挂在账上。
**——P110a 落地后追加**：`$5F58` 这笔旧账结清，读时刻契约拿到第四个具名读者。做法与 P91a 同形，但落点更窄也更硬：机侧钩子放在 `$5F58` 弹壳探针的 `and ($76),Y` 已跑、`BEQ $5F8E` 未跑那一点，域侧把折叠放进 `Screen::shell_probe_pixel` 同一笔读取之后，两侧折同一个 `shell_probe_fold(页地址, 答案, 整页 digest)`——域侧的探针从此**必须**在正确的时刻读正确的页，否则折子逐帧散开。2 条 bot ride／800 帧／**47,557 个读数逐帧折子相等**（折子 2,005,419,266），域侧的读数数／开门数／越页数等于机侧计数（47,557／15／0），独立交叉核对走的是另一条地址：只有开门支才够得着的 `JSR $5F7D` 自己的计数等于开门数（**15＝15**）。每条读数还单独钉两件事：`$4FF6,x` 交下来的 mask 恰有一位、且该位与探针吃下的字节相与的真值等于记录的答案——47,557 条全中；没有这一条，折子可以两边一起算错而照样对上。三个副产品：① 47,557 个读数**全部**落在帧边界之后已被移动的页面上（100%，比 P91a 的伞兵段更极端：弹壳段自己的擦/画就在探针上下方）；② 若改用帧边界喂页，折子变 3,363,509,675，且 163 个答案当场翻掉——**15 个真开门丢 8 个，另造 155 个幻影开门**，"漏真＋造幻"同时发生，是 P77m 过标问题的第二个自然形状；③ 这 163 处全部有名字：**段前 15／同一条 record 自己的擦除笔 148／更早槽位的画笔 0／无解释 0**，判据是把两侧记录下来的画笔（`$5ECA` 擦／`$5F9B` 画，含 slot、地址、mask）与 XOR 律摆在一起逐字节解，巧合率 1/256 不可能 163 全中。**一条勘正**：归因恒等式必须比**段入口那一页**（`entry == live XOR mask`），不是帧边界那一页——首版按边界页写，在 seed 0x5566 第 372 帧的 `$394A` 被当场否证（边界 0x7E／入口 0x40／现页 0x00：本段自己先擦过一笔），修完才有上面的 0 无解释。诚实的边界：自然玩法里门只开 15 次，开门支**内部**发生什么仍由 P71／P64 的证人承担，本批只回答"读到的那一页是哪一页"；`EarlierSlotPaint` 一类在自然流量里为空，判据由一个合成窗口钉住（构造两笔先后画笔，验证分类器按序择因）；样本只有 2 条 ride，另有一条 ignored 的四种子打印跑（1,600 帧／95,329 读数／19 开门／317 处翻）作量级参考，不进门禁。总体比例不动——它把第 3 关里最后一笔挂着的具体地址（`$5F58`）划掉，至此**四个具名页面读者**（P79a 的 `$81`、P80a 的破片段、P91a 的伞兵段、P110a 的弹壳探针）都有逐读数证人；第 1 关（画手进帧循环）与第 4 关（完整帧差分）一点没少。本批同时按 §0 判据给自家新写的东西正名：`JSR $5F7D` 的计数从 `note_para_leg` 改 `note_para_test`（它是帧体内一个 JSR 站点，是**段**，不是腿），两笔单像素 XOR 的注释从 legs 改 strokes（**笔**）；已入库的历史措辞不改写——P91a 那段和 `$5EAC` 上方那句 P91a 钩子注释照原样留着，改已发表的措辞等于改证据。
**——P111a 落地后追加**：`ScanRecord` 那笔“这窗口到底是谁的字节”的欠账结清，炸弹段的击杀扫描第一次有了具名主人——它是第 1 关（画手进帧循环）的前置，不是第 1 关本身。
① **清单侧：没有第二个写者。** 能落到 `$42F5..$4344` 的 store 只有 20 处，全部是弹壳业务：`FireShell` 九笔（`$5E02 STA $42F5,X` … `$5E41 STA $42F8,X`）、`UpdateShells` 五笔（`$5FA6/$5FAB/$5FB0/$5FB5/$5FBF`）、`init_game` 的区域清零 `$5CF0 STA $42F4,X`（X 从 `$48` 递减到 1，即 `$42F5..=$433C`）、击杀自己的 `$6B01 STA $431D,X`，另有三处 `$42DC,X` 桨叶 store 够不着这个带。
② **两条步幅同时成立才是要害。** 写手九字节一条 record（`$42F5` status、`$42F6/$42F7` x、`$42F8/$42F9` y、`$42FA/$42FB` dx、`$42FC/$42FD` dy ⇒ 八条 record 到偏移 71），扫描 `$6AE2` 却走五字节（`$6B11 adc #$05`，`$6B14 cpx #$28` 收尾），每槽读 `5i`、`5i+1`、`5i+3`。**只有槽 0 读到一条完整的 record**，槽 1 起全是跨记录的重影（槽 1 把 record0 的 `dx.hi/dx.lo/dy.lo` 当成 status/pixel/row 读），且行走的最大偏移只有 38，故它永远看不见第五条 record 之后。逐槽别名（`scan_slot_aliases`）从此是域侧常量，不再是口头论证。
③ **孪生窗口在表内。** `$431D - $42F5 == $28`，所以击杀清零的八个字节就是 record 表偏移 `40+5i`：**其中七个是别的弹壳的活字节**——槽 0→record4 `y.lo`、槽 1→record5 的 **status**（`$4322`，一次击杀能把一条飞行中的弹壳直接判死）、…、槽 6→record7 `dy.hi`（`$433B`）；唯一落在表外的是槽 7 的 `$4340`（偏移 75 > 71），故它由调用方喂进来。帧体内弹壳段（`JSR $5EE4`）排在炸弹段之前，所以这笔清零是该帧对弹壳表的**最后一笔写**。
④ **机器实测这一笔 store。** 合成帧上（`domain_shell_window_owner_tests::a_kill_costs_a_flying_shells_byte`）扫槽 6 命中：`$433B` 由 `0xff` 归 `0`；对照只差一个 seeded 行号（接触、置 `$81`、但不对表），把同一字节留在 `0xff`。同一帧旁边的三个钩子记 contacts≥1／armed≥1／kills=`[30]`，对照记 contacts≥1／armed≥1／kills 空——计数器先被证明有牙，ride 侧的零才算测量。域侧被喂**从自家 `Shell` 记录导出**的窗口，`frame_with_scan` 报 `[BombKill{bomb_slot:0, scan_slot:6}]`，`zero_shell_twin` 留下与机器同一个字节（另有 4 条步幅／别名律测试在 `sabotage-domain` 侧独立钉住）。
⑤ **ride 侧的真实频率，以及这道缺口为什么一直没报红。** 两条 pinned bot ride（`0x3344`、`0x5566`，cap 6,000）合计 **8,630 帧**：bomber 相 **408** 帧、有活弹的帧 **63**、进入碰撞助手 `$6AC9` **502** 次、`$6AD6 BEQ $6B1C` 落空后真正跑起扫描只有 **6** 次、击杀 **0** 次；同时导出窗口对 RAM 的 24 个读字节、7 个可导孪生字节、72 字节整表**逐帧零失配**。第三条打印种子（`0x7788`）在 3,439 帧就死于 `$4113` 翻转之前，一条炸弹都没见过——所以 `bomb_frames` 必须与 `contacts` 一起钉住，否则“零接触”是没法证伪的。含义写清楚：`clock::frame_body` 至今调 `bomb_frame_with_screen`（空窗口、永不击杀）之所以从没以页面残差或状态残差的形式露出来，是因为自然玩法走到这条分支的概率是 6/8,630，且六次全不命中。
⑥ **本批不证明**：观测到的 0 次击杀不等于命中支已死；496 次落空没有归因到画遍还是擦遍（钩子不分遍）；`$4340` 那个孪生字节由调用方提供，ride 只报它动没动；孪生清零只在合成帧上被机器证实过，自然帧上从未发生；pinned 样本只有两条 ride。按 §0 口径，本批新写的注释里“腿”只出现在能给条件跳转地址的地方（`$6AD6 BEQ $6B1C` 的两侧），其余一律写**段**（弹壳段 `JSR $5EE4`；`$6AC9` 是 `draw_bomb` 在 `$6AAC` 处的 JSR 站点）与**扫描**（`$6AE2`）。
⑦ **下一步（P112a）**：把 `bomb_frame_with_screen_and_scan` 接进 `clock::frame_body`，并按 `zero_shell_twin` 把清零落回域侧记录；验收要求长程扫页与 restart ride 逐字节不变，并报页面残差是否变化。总体比例不动——本批划掉的是“窗口没有具名主人”这条前置，第 1 关与第 4 关一点没少。
**——P112a 落地后追加**：P111a 第⑦条欠的那一步落地了。`clock::frame_body` 带页面那一支不再调空窗口的 `bomb_frame_with_screen`，而是跑机器自己的交织 `bomb_frame_with_screen_and_scan`：`$6AE2` 击杀扫描与 `$6B01` 孪生清零从此在帧模型里跑，炸弹段第 1 关第一次是完整的。
① **接入的形状**：扫描窗口的参数不由测试代码现造，而是在**段入口**从 `snapshot.shells` 现导出（`BombScanWindow::from_shell_records`），外加一个新快照字段 `shell_window_tail`（RAM `$4340`：八个孪生字节里唯一落在 `$42F5..$433C` 表外的那个，偏移 75 > 71）；返回的 `BombScanFrame::killed()` 逐条交 `zero_shell_twin` 落回域侧记录——写-only 的字节从此在模型里有一个家，而不是被丢掉。
② **一次导出为什么是精确而非近似**（这条论证现在写在 `clock.rs` 的注释里，可核对）：扫描读偏移 `0..=38`，击杀写偏移 `40..=75`，两段不相交；八个孪生字节 `40+5i` 互不相同 ⇒ 八笔清零彼此也无关。所以"入口算一次窗口、事后统一清零"与机器"边扫边写"在这条分支上逐字节同果。
③ **接线当场暴露一个真的集成缺口**：交织入口一直没喂 `Screen::record_bomb_draw`（只有相位拆分版 `bomb_sprite_passes` 喂），接线之后 `Game::arm_bomb_draw_log` 的证人会在帧路径上收到空日志。补进擦/画各一笔之后到达证人重新对上，并做了**破坏性验证**：只摘掉绘制侧那一笔 `record_bomb_draw(true, …)`，`domain_leg_arrival_tests` 两条当场在第 1 帧红（`left: [BombDrawArrival { arm: true, row: 59, col: 29, … }] / right: []`），补回即绿——证人确实咬在这一行上，不是摆设。
④ **残差没动，而且这件事被分成了两个可证的陈述**：机—域侧 `sabotage-semantic` 全套 **496 passed／21 ignored** 零变化（两条 bot ride、四生命独立复放、长程扫页、页面新鲜度、到达证人都在内）。生命周期账本这边，折叠读的是 `DomainSnapshot` 的 `Debug`，新字段必然挪动它，故 `PIN_FINAL_STATE` 从 7,851,826,885,677,602,913 重钉为 **7,318,575,651,520,553,909**；同时留一条**剥掉新字段的第二读数**（`frame_fingerprint_p111a`，靠 `strip_snapshot_field` 从 `Debug` 文本里按分隔符精确删一段，字段消失/重复/变成末位都会抛而不是静默折别的串），它**逐字节复现 P111a 的旧值 7,851,826,885,677,602,913**，distinct 读数仍是 **5,982**。旧值复现＝六条命的死亡帧、各自打印的分数页、每一步页面 digest 都没挪；而被删的那个字节只有一个写者（`$6AFF LDA #$00` 配 `$6B01 STA $431D,X`），只会写 0。"读数变长了"与"轨迹动了"就此分家——前者由重钉承认，后者被旧值复现否证。
⑤ **本批不证明**：自然玩法仍从未走到命中支（P111a 的 8,630 帧里扫描 6 次、击杀 0 次），所以这条分支是**按构造被证**（合成帧 + 机器实测 store），不是被玩到；正因如此，第 4 关的残差本批不会因为接线而下降，把它报成"残差下降"是虚假的。`$4340` 是写-only 字节，只有从 RAM 导入快照才可能非零（`restart.rs` 夹具把它种成 `0xa5` 并验 `$5CF0` 的清零带 `$42F4..$433C` 够不着它）。496 次落空仍未归因到画遍还是擦遍。无页面的 `clock::tick` 保持空窗口行为（它本来就没有页面可碰）。
⑥ **下一步**：那 496 次落空归因到遍（画遍/擦遍），以及飞艇段/伞兵段/地面带接入后的残差复核——按"每接入一批就报残差是否下降"的口径，本批报的是**未变**及其理由。
**——P113a 落地后追加**：P111a/P112a 连着两批都写着"496 次落空未归因到遍"，这一批把它归掉了，并且是**两侧各自独立回答同一个问题**的那种归因。
① **机侧的答案是一个字节**：`$6AD4-$6AD6` 在 `sta $7C` 之后 `lda $7F`——这个闩锁就是 `$69D6` 两条遍的分工本身（擦遍进门时它是清零的，`$6A01 inc $7F` 只出现在画遍那一侧），钩子读的就是这一笔，不是从调用点猜的。新计数 `note_contact_phase(bool)` 与原 `note_contact` 并排挂在同一条助手里，两半必须自己加得回来（`contacts_erase + contacts_draw == contacts`）。
② **域侧的答案是另一条来路**：`BombDrawLog` 新增逐遍接触计数 `contacts_erase()`/`contacts_draw()`，由**知道自己在跑哪条遍的调用方**喂——交织入口与相位拆分版各自的擦/画四处；擦遍的分类用的是 `old_status != 0`、画遍用的是 `status != 0`，**不看闩锁**。与到达表不同，这两个计数不受 `BOMB_DRAW_LOG_CAPACITY` 窗口截断，只看满窗口的证人不会把它们一起遮蔽。
③ **两条来路逐帧对上**：两条 pinned ride／**8,630 帧**上 `phase_mismatches = 0`（首处不一致 = 无），总量 **擦遍 496／画遍 6**，与到达总数 502 闭合，且 `contacts_draw == armed_scans == 6`——即"只有画遍的到达够得着 `$6AE2`"这句话现在是被测出来的，不是从 `BEQ` 的措辞读出来的。把擦遍谎报成画遍时被判红的那些帧恰为 **62 帧** ⇒ 带擦遍接触的就是这 62 帧，所以这道证人骑在这 62 帧上；等式本身仍在每一帧上判。
④ **新计数自己先被证明有牙**：把交织入口擦遍那一处改成谎报 `true`，census 当场报 `the two sides disagreed about the pass on 62 frames, starting at frame 4777`（`left: 62 / right: 0`），改回即绿；合成帧那一侧另有 `(erase, draw) == (0, contacts)`——那条帧只有一条活弹、只画一遍，擦遍必须为空，否则新钩子就是在数一条没跑过的遍。
⑤ **零规则改动，且这条零是被账本背书的**：`bomb_pass` 本就是 `bomb_pass_contacts` 的折叠（`!is_empty()`），擦遍改成取逐笔结果不改变任何字节；记账本身不动页面也不动状态——生命周期账本 `PIN_FINAL_STATE`（P112a 刚重钉的 `7,318_575,651,520,553,909`）与 P111a 的孪生/窗口/整表零失配全部原样复现。门禁：domain **382 passed**、semantic **496 passed／21 ignored**、`cargo fmt --check` 干净、`clippy --all-targets` 本批 0 命中。
⑥ **本批不证明**：归因回答的是"这一笔到达属于哪条遍"，不是"这个字节为什么亮"——把 496 笔落到具体哪一位画手头上（页面因）仍未做；自然玩法依旧 0 击杀（6 次扫描全不命中），第 4 关的残差本批不动；机侧的分类读的是闩锁**值**，它与"画遍"的等价来自 `$6A01` 只出现在画遍支这一条静态事实，本批的证人否证的是"别的写手在擦遍期间把闩锁留着"（真发生就会两侧不等）。下一步：496 笔的页面因归因，以及飞艇段/伞兵段/地面带接入后的残差复核。

**——P114a 落地后追加**：声音第一次有了**帧级轴**，而且是让整局 ride 逐帧对上的那种。
① **发现：`$C030` 有第三个读手，而域此前只认两个。** 机侧读 `$C030` 的例程有两处：玩家 `$6C5C` 的发音循环（一次调用 9 笔，`$79 == 0` 时一笔不读），以及 `$628A` 飞艇段尾部 `$634F-$6367` 的**转子延时**——`lda $6429; asl a; asl a; sta $6429`，若结果为零 `$6357 BEQ $6367` 直接离开，否则 `Y = #$23 - 缩放后的字`（`$6359-$635f`），再由 `$6360 BIT $C030` / `NOP` / `DEY` / `BNE $6360` 跑满 Y 笔。`$6429` 早已是域状态——`DomainSnapshot::helicopter_count` 存的就是这个 ×4 的字——所以新纯函数 `sound::rotor_strobes(word)` 直接吃快照，不需要第二份比例；零是唯一走不到减法那里的取值（先分支后 `LDA #$23`），而越过 `$23` 的回绕如实报告不夹紧（四条飞艇记录使可达字为 `0, 4, 8, $0c, $10`，但 `$6429` 只是个 RAM 字节）。
② **落地：帧模型现在报整帧的扬声器预算。** `clock::FrameSound { call_a, call_b, rotor_strobes }`，机内顺序＝`$4138` 调用 A → `$6360` 转子延时（`do_updates` 内）→ `$4280` 调用 B；`frame_body` 返回它，`tick`/`tick_with_screen`/`update_game`/`update_game_with_screen` 一并带回，`Game` 存 `last_sound`、`Game::frame_sound()` 读它（未跑过帧体的会话报 `None`，不写成 0）。它是**报告**类型——读已经更新过的状态、不改任何状态，所以不动账本：生命周期 `PIN_FINAL_STATE` 未重钉，原样复现。
③ **对上了，而且是一条否证**：最强的那条 ride（第 0 关到 game over）上 **5,127 个帧边界逐个判 `m.bus.spkr` 增量 == 帧模型预报，0 失配**。同一道判据顺带否证了"`MAIN` 里还有第四个 `$C030` 读手"——任何未建模的读手都会让某一帧的增量比预报多。证人自己有牙：把 `rotor_strobes` 改成恒 0，第一次红在 `frame 99: the board strobed the speaker 31 times inside MAIN while the frame body predicted 0`，而 31 = `$23-4` 正是"一架飞艇"的字形，即转子帧从第 99 帧起就开始被漏。
④ **量出来的账**（钉成 `SPEAKER_CENSUS`）：4,979 个边界至少响一笔，整局总额 **180,247** 笔——玩家两次调用合计 63,369，转子延时 116,878（在 4,170 个边界上跑，平均一次约 28 笔）。**转子延时是整局更响的那一半**：P114a 之前域只覆盖了扬声器活动的 35.1%，而同一批帧的页面差分早已逐字节相等——"画得对"与"响得对"此前是两件事，这一批把它们放进同一道帧级判据。门禁：domain **383 passed**（新增转子计数单元证人）、semantic **496 passed／21 ignored**、`cargo fmt --check` 干净、`clippy --all-targets` 本批 0 命中。
⑤ **本批不证明**：转子延时只在它真实被跑的那个位置（飞艇段尾）建模，parked／未跑帧体的一侧一律报 `None` 而不是 0；读次数是**音量代理**，本批不比周期长度与波形的时序形状（机器的 `spkr_toggles` 时间戳轴没接进这条判据）；分数、声音、RNG 与页面变化仍未合成一份统一的"帧级副作用账本"；`Game::tick()` 全帧差分与去模拟器长程运行（第 4／5 关）本批不动；**第 4 关的页面残差本批一分未减**——这一批加的是**一条新轴**，不是给旧残差找因。下一步：496 笔擦遍到达的页面因归因，然后把这条扬声器轴并进同一份帧级副作用账本，让"每接一个规则，残差就该少一点"有一个可加的度量。
**——P115a 落地后追加**：接触第一次带上**因果**，而不只是遍归属。`SpriteContact.lit_before` 把
`$6AA7` 那句 `cmp` 在域里拆成两问：`lit_before != 0` 就是接触本身，`lit_before == sprite_byte`
则是“这字节亮着全是我自己上一帧画的”。整局 ride 逐帧四路对账（机器 RAM 对域的 merge）全等，
数字是擦遍 496 = 495 自擦 + 1 混合、画遍 6 = 1 自 + 5 混合。于是 `$7F` 门的作用被量化了：擦遍几乎
只需要它，而会跑 kill scan 的画遍六次里五次问的是共享字节——这就是扫描非逐字节带 `$7C`/`$7B`
掩码不可的理由。开放项收窄成一个可测问题：那一个混合接触留下的 `$20` 归谁，需要每字节最后写手
账本（或按画手分影子页）。


**——P116a 落地后追加**：页面从"能被问的字节数组"变成"能回答谁写过它"的状态。`Screen` 多一本
**每字节最后写手账本**，只在两个真正改字节的原语（`xor_draw` 与那处直接 store）上盖章，
`begin_frame` 每帧把"当前画手"清零，所以忘记自报的画手落在 `untagged` 而不是邻家的名字上，
`untagged_lit()` 于是把"每个亮字节都有具名画手"变成可测断言。两条结论：① **完备性**——两条钉住
ride 的 8,630 个帧边界上 `untagged_lit == 0`；② **P115a 留下的开放项被答，也被改写**——那一个
混合擦遍接触的 `$20` 不是上一帧的邻居，而是**同一帧内**排在炸弹前面的弹壳像素遍画的：帧开时字节
是 `$83`／`bomb-draw`，擦遍合并时是 `$a3`／`shell-pixel`，与 `clock::frame_body` 里 shells 在 bombs
之前的次序吻合。于是"擦遍看见的就是自己的 sprite"这句 P115a 的结论，其唯一反例恰恰是**炸弹擦掉了
一枚活的弹壳像素**——正是 `$6AE2` 扫描随后要问的那类字节。零规则改动：账本不进 `DomainSnapshot`、
不进 `Screen` 的相等，`PIN_FINAL_STATE` 原样复现。没证：账本是归因而非机器状态；腿级名字标不到遍
（`Shrapnel` 两遍同名）；混合擦遍样本只有 1 例；机器侧未对弹壳像素遍单独对账。
**口径新增（用户 2026-12-15 常令）**：域内生产代码不留裸十六进制地址字面量，一律具名为带出处的
常量或语义函数，字节手术掩码同理。测量规则先说死：只数注释与内联 `#[cfg(test)]` 模块之外的代码位点，
只数三位及以上的十六进制字面量。按此现测 `sabotage-domain`＝32 处，其中 26 处已在具名常量（定义 19 +
具名数组元素 7）里，**内联 offender 仅 6 处**（`$5c9d` 字形基址、四处高低字节掩码、`$0043` RNG 步长）；
两位掩码（`0x80`/`0xff` 逐像素那类）不在标准内，理由随闸门写明；取证层（`generated.rs` 7,129、
`data.rs` 97）的十六进制是数据本身，同样不在标准内。P117a 落实这 6 处，并加一个逐文件计数、预算只会
收紧的闸门测试。


**——P117a 落地后追加**：P116a 记下的"不留裸地址"口径，这一批变成机器判据。`sabotage-domain`
新增 `hex_budget_tests`：先在文档里定义"位点"（三位及以上、注释与 `#[cfg(test)]` 模块之外，允许的
唯一条件是语句以 `const`/`static` 开头，`_` 分组不豁免，两位逐像素掩码不在标准内），再要求生产代码的
**裸位点集合为空**，并用 `named >= 32` 的地板禁止用"删掉具名常量"交差。清零 11 处：`$5C9D`→
`SCORE_GLYPH_ROM_BASE`；四处高低字节掩码→`store_low_byte`/`store_high_byte`（"一条 `STA` 只能写字节对
的一个字节"这个惯用法有了名字，而不是多出四个常量）；`$0043`→`FLIER_CREATE_RNG_STEP`；FNV-1a 两个参数
的 5 处使用→`FNV_OFFSET_BASIS`/`FNV_PRIME`。读数 16 文件／32 位点／0 裸；证人自己有牙：真塞一个
`0x1234` 进 `sound.rs` 立刻红并指到行号，规则本身另有五条正反钉子。零规则改动——`PIN_FINAL_STATE` 与
逐帧判据原样复现（domain 385／semantic 496／21 ignored）。口径边界说白：只管域的生产代码，取证层
（`generated.rs` 7,129、`data.rs` 97、测试里的 ROM 见证）的十六进制是数据本身。**勘正 P116a 追加段的
计数**：那条"内联 6 处"出自一条放过 `0x811c_9dc5` 这类分组字面量的 grep，按闸门规则实际是 11 处。

**——P118a 落地后追加**：扬声器轴从"有一条 ride 比过"变成"骑乘契约自带"。域侧一行未改，
用的仍是 P114a 的 `Game::frame_sound()`／`FrameSound::spkr_reads()`；接线在 `sabotage-semantic`：
`bot_ride_frame` 每帧在 `m.run_frame` 前后夹 `bus.spkr` 并断增量等于帧体预报（离开 `MAIN` 的半帧
在此之前返回，不参与），`cross_the_boundary` 另加两条——parked pass 整帧静默、重启帧**整帧**闭合
（键选通到 `$40DD` 的 `init_game`＋reload tail 实测 0 笔，这条实测是把边界放宽到整帧的许可证），
复放侧 `assert_spkr_truth` 逐边界比 `replay.frame_sound()` 与机器读数。于是 §5-A 第 1 条的自然玩法
那一半关闭：五颗种子 68,366 个复放边界里 68,351 个逐字节边界，扬声器读数由**只吃输入字节、机器一次
都没步进**的会话自己给出并逐边界命中，形状钉在 `SPEAKER_SHAPE`（发声边界／总笔数合计 63,984／
**2,298,049**）；另有非空转闸门（复放流发声边界须过半）与咬合证人（少一笔即红，报告同时印出 31 与
30，无帧体一侧写明 `none (no frame body)`）。**残差一分未减**：这是加轴，不是给旧残差找因；
`spkr_reads` 仍是读次数（音量代理），`spkr_toggles` 时序轴与 `$5EAC` 命中尾的读都在帧体外。

**——P119a 落地后追加**：§5-A 第 1 条关闭。P109a 那套定向扰动此前只在"逐帧采纳机器快照 + `tick`"
的形状上跑，那条形状看不见锁存器的演化（模型每帧被重置回机器的值）。现在同一套扰动走的是 bot
骑乘那条完整契约：`the_perturbed_pair_rides_the_full_frame_contract` 三命 12,142 帧、11,779 个两侧
同泊的边界（5,861 个帧末仍持有泊入值、5,915 个被游戏自己的写手接管），每个泊后边界锁存器逐字节
相等且其余各轴照常闭合；十个分支全部在骑乘里命中，下限随批钉死 `RIDE_FLOORS`；牙齿是
`the_ride_notices_a_latch_the_model_parked_wrong`（模型侧泊错一对字节必红）。域侧新增取证接缝
`Game::park_sound_pair`，两条证人钉住它只动一个字段且真通到播放器（泊 `[05,03]` 的首帧花 18 笔
`$C030`，闲值 0 笔），文档写明帧体内无规则可达、从不调用它的会话即无模拟器复放所骑的那条。
★量出来的口径：本批去掉"当帧无活弹壳"护栏重跑，11,779 个扰动边界**零帧末不符**，故本带不写任何
豁免——同一条扰动在采纳快照的形状上量到 30 个需豁免的帧末不符，在自主演化的形状上量到 0 个，
两句都是事实，但只有后者说明演化一致；报数必须带布线形状。残差未减；广度是这条带的真实短板
（一条轨迹一种策略；需活弹的四个分支在骑乘里只命中 6-7 次，下限只能钉在 4-5）；`spkr_toggles`
时序轴、`$5EAC` 命中尾、以及 §5-A 第 2 条（生命内文本中途改写）都在本批之外。


**——P120a 落地后追加**：这条欠账的关闭方式值得单独说一句，因为它差点被写成一条**不存在的规则**。
台账原话是"文本被中途改写仍未被建模成可追踪事件"，读起来像缺一门规则；把它当成待验的假设而不是待写的
代码去量，结果是：机器在一个生命里根本没有写文本页中间格的写手（P83a 的总线普查 0 个），所以"建模一次
中途改写"要么是造一个机器没有的事件，要么是把它反过来做成**域侧的预测＋牙齿**。本批选了后者，并把这条
欠账真正的残留——**退化形状没人计数**——变成读数：`TextAxis` 现在报 `predicted`／`pageless` 两个数，账本
五粒种子 `pageless` 全 0、双边预测 68,381 个边界钉进 `TEXT_PREDICTED_SHAPE`，失败消息从"两页不同"升级为
点名第一个不同的格；牙齿证人往活的 `$1415` 翻一位，轴当帧红且说出格子与两侧字节，放回即静。域侧同时落下
自己的法则（`the_printout_is_authored_once_and_replaced_once_per_death`）：打印件开局一次写成、任何帧体不许
清空它，替换只允许发生在垂死那一帧——6,000 边界 0 个无页、4 次可见替换对应 6 次死亡，差的 2 次是**重打
出相同字节**（开局页已是 `0000/1234`，两次死亡也死于 0 分），这条差异本身被写成非空洞门。顺带两处口径勘正
（同一批里做完，因为它们会误导下一个接手人）：`clock::frame_body` 头注释还挂着 P77b 时代"破片腿、gun 重画、
sprite drawers 读 `None`"的句子，而今天这八条腿全部带页；§5-A 里"`$5EAC` 命中尾仍在 `tick` 之外"只对无页
`clock::tick` 布线成立，带页布线里它整条在帧体内。**下一步真正的短板仍是广度**：复放 5 种子 1 策略、扰动带
1 条轨迹，以及录像瘦身（960 格文本真值可以从记录里退场，让录像只剩输入与页面真值）。
**——P121a 落地后追加**：广度这一维第一次有了第二个读数，而它顺手抓到一个**记账**漏洞。把 `bot_ride_frame` 里写死的 `decide(...)` 换成 `state.policy.decide(...)`（`BotPolicy::Cadenced` 为缺省，`Spray` ＝调参台账第 0 行）之后，第二条策略的第一跑就红在 `frame 1780`：机器交给下游的字节是 `$59`，模型预报的是 `$20`。原因不在新策略——`cross_the_boundary` 每次跨死亡边界都要在 `$4044` 按键循环上按一次重启键 `'Y'`，而设备的规则是"按下写 `key|$80`，读或写 `$C010` 花掉 bit7，之后字节一直是那个裸 ASCII"：设备从此停在 `$59`，`Latch` 却仍记着弹道上最后一发。缺省策略跨完界的**下一帧必然再按一个键**，陈旧值在进 `Game::tick` 之前一帧就被覆盖，于是这条差异在 499 条全绿的账本里躺了很久——**它是被"更差的玩法"找出来的，不是被想出来的。** 修法是把按键的事实交还给模型（`Latch::settle_after_harness_key`）并在跨界那一刻就与设备对账。量到的形状全部钉住：spray 三命 `938/1,776/2,872`（缺省同种子 `2,426/7,729/12,144`）、2,870 个记录边界里 2,867 个逐字节、无模拟器复放自算 2,573 个发声边界与 **93,467** 笔 `$C030`、文本双边预测 2,873、`pageless` 仍为 0（`SPRAY_SHAPE`）。缺省侧一字未动：五粒种子的十五个死亡帧、`SPEAKER_SHAPE` 五对、`TEXT_PREDICTED_SHAPE` 合计 68,381 全部逐字复算。**口径**：设备模型是"设备的记忆"而不是"策略的记忆"——harness 每按一个键都要告诉模型，哪怕策略看不见那个键；否则陈旧值会等到某个 idle 帧才爆，那时红的是策略而不是记账。残差仍一分未减（零规则改动），`Spray` 也只是更差的玩家而非新的规则路径：广度剩下的那一维是**种子与轨迹**，不是策略个数。

**——P122a 落地后追加**：P118a 把扬声器闭成了**每帧一个总数**，本批把它拆成**逐腿＋周期戳的流**，而拆开的收益立刻可数：0x8ACE 骑乘的 2,000 帧里有 **27 帧 call A 与 call B 的读数互不相等**——这些帧正是"把上一帧的门控代交给 call B、把这一帧的交给 call A"这类错误的藏身处，而任何只看总量的判据对它们一律沉默。归属是按**步**做的，不是按地址猜的：`frame_strobes` 复刻 `run_frame` 的停止条件，逐步记下进入的例程入口与本步花掉的笔数，于是 `assert_strobe_stream` 能要求域侧的 `(call A, rotor, call B)` 同时预报这条流的**长度、顺序、归属步、步内周期跨度**。两条机器事实支撑了这套判据：全帧只有 `$6C5C`（call A 的直接 `JSR`）与 `$427A`（`do_updates`——一个被拆弹的步，同时吞掉转子延时的 `$6360` 环和 call B 的 `JSR $6C5C @ $4280`）两个 strobe 入口，而转子环的跨度恒为 **11 周期**（`BIT $C030; NOP; DEY; BNE`），与 `make_sounds` 由声音字节 `NOP` 阶梯决定的九笔跨度永不重叠；同一帧里 A 的跨度与 B 的跨度可以不同（量到 61 对 76），这就是"两次调用持不同代门控"在周期级上的印记。牙齿的形状也被钉住：把转子与 call B 互换，200 帧里 **196 帧必红**并点名跨度（`46 ≠ 11`），剩下 **4 帧**两腿同数、对任何计数判据按构造只能静默——两个数一起写进台账，才说得出"计数以外的信息"占多大比重。普查的六项形状（静默 133、转子 1,514 帧／每帧 19..31 笔、call B 1,292、分裂 27、roster `do_updates` 54,898／`make_sounds` 11,727）由等号而非下限钉死。**本批不证明**：域里没有 CPU 周期模型，跨度是**读板**不是预报；一次调用内部九笔之间的次序不审（一次 burst 当一个整体）；`$5EAC` 命中尾的读仍在帧体外；残差一分未减（零规则改动）。另记一条**布线事故**：本地 `lib.rs` 的 `mod domain_sound_gate_probe_tests;` 丢了 `#[cfg(test)]`（锚点替换吃掉相邻属性行的又一例，P121a 已记过同类），默认 gate 全绿、`cargo clippy --all-targets` 才红在 3 条 E0432——**验收要走 `--all-targets`，不能只走 `cargo test`**；origin/main 上一直是好的，本地已复原。

**——P123a 落地后追加**：这条欠账（P120a 点名的"录像瘦身"）关闭的方式，是给"复放到底还欠机器什么"一次**清点**而不是又一次接线。拆掉的管子只有一条：机器的 960 个文本格原本经 `FrameTruth.text` 交给 `Recorder`、逐边界存成 `ReplayFrame.text`，复放时拿会话的页与**记录的板格**逐格比。今天 `FrameTruth` 不再交出文本格，`ReplayFrame` 删掉该字段，复放侧的文本判据改成**由会话快照自己的 `printout` 声明推导**（`assert_text_claim` ← `TextPage::print_title(pair)`，依据是【P90a】那条契约）。于是复放流的载荷第一次是一个可点的数：每个真值边界 **8,192 页面 + 4 声音 + 8 speaker 计数，文本 0**（`StreamPayload` 逐字段求和，谁把文本搬回来就会动这个数）；spray 那条全长流 2,867 个边界 ⇒ **2,752,320 格文本不再入库**，而它的死亡帧、边界数、`SPEAKER_SHAPE` 的 93,467 笔全部逐字未动。判据没有变弱，因为它换了性质：文本页是**声明的渲染**，承载它的是 `(score, high_score)` 那一对字节，而那一对本来就是每帧参与 diff 的快照字段——所以"页面是否等于自己声明的那张"是可推导判据，牙齿还多了一条（**声明缺失即拒**，"declares no authoring event"；携带记录文本这条形状永远说不出这个状态）。★量出来最值钱的是五条账本流的**换纸次数**：`PRINTOUT_CLAIM_SHAPE` = **1 / 0 / 0 / 2 / 2**。两条种子三场死亡一次都没换新对——零分而亡就无纸可换（【P84a】"重启打印的是活分数"的反面读法）。也就是说，被删掉的那 960 格在这两条流上**恒为同一张图**：机器真正担保过的是那一对字节，从来不是 960 格在变。复放里那次"逐边界比对文本页"在这两条流上没有判据价值，只有搬运成本——**这正是"记录里的真值"与"判据"不是一回事的证据**，也是本批为什么敢把字节删掉。**本批不证明**：残差一分未减（零规则改动）；页面真值仍每边界整 8,192 字节入库——文本能退场是因为它是渲染，页面不是；两条种子零换纸意味着**换纸法则本身在那两条流上没被跑到**（台账记 0，不等于法则被证伪，也不等于它被覆盖）；`$5EAC` 命中尾、广度（种子与轨迹那一维）、以及一次 `make_sounds` 调用内部九笔之间的顺序，三条欠账原样。

**——P124a 落地后追加**：广度这条欠账容易被做浅——再复放一粒种子只是把同一句话多说一遍。本批挑的是**扰动带**，因为它那句"泊对活过 5,861 帧"此前只在一个世界上量过；换了种子还成立，才说明它说的是门与锁存器的规则。做法上没有新规则：把 0x8ACE 专属的 `LIFE_CAPS`/`RIDE_FLOORS` 收进 `Band { seed, lives, floors }`，`perturbed_pair_ride` 按带取种子，判据抽成 `assert_band_census` 给两条轨迹共用（目标下限、census 收支相等、早退场不多于死亡数、**至少一对被游戏自己的写手接管**）。★量到的两条读数比"又多一粒种子"值钱：**其一，稀有支在两条轨迹上同样稀有**——四个门序目标 0x8ACE 是 7/6/6/7、0x291B 是 7/7/7/8，于是 P119a 那句"下限只能钉在 4-5"不是某粒种子的运气账，而是一条还没被任何轨迹解决的稀有度（要动它得加长尾或走定向门控带，不是再加种子）；**其二，混合比例确实是另一个世界**——`a-re-arm-on-the-last-step` 41→21、`row-9-not-idle-row` 347→163、存活份额 49.8%→52.9%，而死亡帧与账本逐粒对齐（11,737 vs 账本 11,739，差的正是跨界两帧的记账口径）。所以第二条轨迹带回来的既有"哪一条读数不依赖种子"，也有"哪一条读数依赖"，两者都进了等号。**本批不证明**：残差一分未减（零规则改动）；两粒种子仍**同一种策略**——扰动带上的策略维没开，开过的是复放契约那一侧；门序稀有支原样；`spkr_toggles` 一次调用内九笔之间的顺序与 `$5EAC` 命中尾两条欠账原样。

**——P125a 落地后追加**：广度这一项最容易做成"把同一句话多说一遍"，P124a 换种子、本批换玩法，两批都刻意让新带**必须不像**旧带（P124a 是一条 `assert_ne!`，本批是一张逐目标的可达集合对照表）。真正的收获不在"又多一条带"，而在一句被推翻的旧口径：P124a 说"稀有支在两条轨迹上同样稀有，所以那是 bot 玩法的性质"，本批把玩法真的换掉之后，那七支不是变多变少，而是**整体消失**——spray 两带各只够到 3/10，缺的七支恰好就是门控要求 `$6CD7 != 0` 或 `$42D5 != 0` 的那七支。也就是说 P119a 那句"下限只能钉在 4-5"从来不是概率问题：那些分支要的是**游戏进行到飞艇波之后**的世界，而一个每千帧死一次的玩家到不了那里。这句话值钱在它改变了下一步该花在哪里——再加种子、再加玩法、再拉长命都动不了这七支，能动它们的是 P109a 那条带已经在骑的 bomber-phase poke（同批目标在那里是数百到数千次）。★顺带一枚属于锁存器而非支路的读数：四个世界的"泊对帧末仍存活"份额是 49.7%／52.8%／48.9%／48.8%，跨两粒种子跨两种玩法只差 40 个千分点，所以 P119a 那个"泊对活过 5,861 帧"的形状量的是**那对字节的三个写手**与玩家的帧预算之间的关系，不是某位玩家的风格；为了让这句话可核对，P119a 只写在正文里的三个数字本批第一次落成等号 `SHAPE_8ACE_P119A`。**本批不证明**：残差一分未减（零规则改动）；那七支仍然没被强迫出来，本批只说出它们卡在哪道门上；spray 两带覆盖率只有 3/10，覆盖更少的带并非更好的带，价值全在差集；`spkr_toggles` 一次调用内九笔之间的顺序与 `$5EAC` 命中尾原样。

**——P126a 落地后追加**：P125a 留下一句不好听但有用的话——那七支不是稀有，是**进度门**，
而任何"再来一粒种子／再换一种玩法"都动不了它。本批按这句话办事：不换样本，换**世界状态**。
做法上只动一个字节 `$42DA`，因为它是那条因果链上唯一的**诚实**入口：它是波进度块
`$4118-$411D` 自己写的字节，递给两边之后，两条真正被审的门字节 `$6CD7`／`$42D5` 仍由游戏
自己的 `inc` 填（每颗下落炸弹一次、每条 `status >= 6` 飞艇记录一次），所以"门开了"这件事
从头到尾不是测试举着的牌子。域侧的接缝 `Game::park_bomber_phase` 照 `park_sound_pair` 的
纪律立了两条证人，第一条专防"顺手多改一个字段"——那条如果松掉，带就能把改动偷进一帧。★结
果分三层：**其一**，十条支路在两个世界上全开（门序四支 6-8 → 93-97，row-9 复响 347 →
2,315），P119a 挂在"下限只能钉在 4-5"上的那笔账从此不是概率账；**其二**，这是本台账第一次
把活飞艇波带进**整页轴**——0x8ACE 有 3,842 个边界是在有飞艇或炸弹在场时逐字节比完 8,192
格，页面、文本、`$C030` 预算、全部导出字段一条没松、零豁免，说明画手（飞艇、炸弹、破片）
在波里跟得上机器，而不是只在静局里跟得上；**其三**，锁存器那句"约一半泊对活过玩家一整帧"
被波打折到 25%，P125a 的"与玩家无关"因此降格为**静局**命题，忙世界的份额量的是世界有多忙。
**本批不证明**：残差一分未减（域里只多了一个 setter）；被递过的那 4,582／3,446 个边界上相位
字节本身不受审（审的是下游）；带每边界重递，波因此永不自然收尾，**域自己的那条波进度写手
路径仍未被任何骑乘走到**——下一步该要的是"玩家自己把波打通"，不是再递一次料；`flier_art`
拒绝拥有的 `status >= 6 且 slot >= 5` 那条宽读也没被这次波动到（没红≠证过）；
`spkr_toggles` 一次调用内九笔之间的顺序与 `$5EAC` 命中尾原样。

**——P127a 落地后追加**：一批勘正，成本比一条新证据低，收益是把两处会让下一批走错方向的口径拆掉。P126a 说过两句话：①"域自己那条写 `$42DA` 的 `$4118-$411D` 路径至今没被任何骑乘走到"；②"这是本台账第一次有一帧不落地把活飞艇波带过整页轴"。两句都错，而且反证就在那一批自己的测试里，只是没人去读：**不带任何 poke** 的两条静局扰动带，缺省玩法自己就挣到波——`$42DA != 0` 的边界 **663**／12,142（0x8ACE）与 **432**／11,737（0x291B），峰值两边都恰好是 **`$64`**，正是 `$4118-$411D` 存的值，全程跑的还是同一套逐帧契约（整页 8,192 字节、文本轴、`$C030` 预算、全部导出字段，`bomber_mode` 的字段 diff 在内）；同一批静局带已经在"有飞艇或有炸弹"的边界上比完整页 **502**／**279** 次。做法上没有新规则：把只在**未递相位**时计数的两个字段（`natural_phase` / `natural_phase_peak`）升成一个形状 `WaveShape`，两条静局带各钉一条等号（`QUIET_WAVE_8ACE` = 663／`$64`／502／72／502／峰值 3 与 1；`QUIET_WAVE_291B` = 432／`$64`／279／74／279／3 与 2），并要求比值的分母也进等号（补 `FRAMES_8ACE = 12,142` 与一条 `ride.frames` 断言：**比值不能除以会浮动的分母**）。★改口后的口径值得单独记：**相位杠杆买的是浓度，不是入场券**——忙页份额从静局的 41‰／23‰ 抬到 690‰／635‰（4.13%→69.06%、2.38%→63.57%，约 16.7×／26.7×），而"至少一个数量级"这条判据只从已钉常量算，不另开骑乘，因此这句话不会与它所引用的数字脱钩；杠杆带真正独有的仍是支路读数（门序四支 6-8 → 93-97）。★另一条白捡的事实：**静局的波不是种子家族的常数**——同一规则同一玩家只换种子，有活飞艇的边界 502→279（近乎减半），炸弹峰值 1→2；所以"玩家偶尔能碰到波"这句话在两粒种子上量级差一倍，任何按平均值写的排期都不成立。**本批不证明**：残差一分未减（零规则改动）；"波由玩家打出来"这条欠账**没有关闭**，只是说法被校准——能碰到 ≠ 能推进到收尾，相位带每边界重递，波依旧永不自然收尾；`flier_art` 的 `status >= 6 且 slot >= 5` 宽读、`spkr_toggles` 一次调用内九笔之间的顺序、`$5EAC` 命中尾三条原样。

**——P128a 落地后追加**：P127a 留下一个形状上的空白——"663 个边界上有相位"对**那是什么形状**完全沉默，而这条欠账里"并能收尾"那半句恰好只看形状：几十条各十几帧的波，和一条从头挂到尾的闸门，是两种世界。做法上仍零规则改动，只把未受 poke 的边界上的相位字节记成游程（上升沿、下降沿、最长连续段），两处口径值得写下来，因为它们都是为了让"没量到"和"量到没有"可区分：**最长游程不等闭合就记账**（只在闭合时更新最长值的写法会把"从未闭合"报成 0，而"从未闭合"正是本批结论——一个意思是"没量到"的 0 迟早被下一批读成"长度是 0"）；**计数按边界而非按带**（递相位的带在 warmup 段同样没碰过这个字节，那段是未受力的），于是旧的两条 `QUIET_WAVE_*` 等号必须补字段重填，而**旧字段逐字未动仍然通过**，这条本身就是"新读数没有污染不递相位的带"的证人。★读数：0x8ACE **663 个边界／1 条游程／0 次自解／最长 663**，0x291B **432／1／0／432**——不是波，是一道闸门；`waves_started` 是整趟骑乘的数，所以两条轨迹的第二、三条命（各 ~5,300／~4,400 帧）里那个字节再没非零过。**这条呆账的说法因此第三次改口，且一次比一次硬**：P126a"路径没被走到"（错）→ P127a"能碰到波，但没人把波打完"→ 本批"**在 23,879 个从未 poke 的边界上没人见过它回到零**，包括那些每帧断言 `$40C9` 清除路仍在跑的骑乘"。判据落成 `a_self_earned_phase_is_a_latch_that_never_releases`：**只读已钉常量**，零骑乘成本，三条等号各配一条"这条动了该改哪句话"的消息。**本批不证明**：`$40C9` 到底在什么条件下才落下沿——只证"这些骑乘里从未发生"，不证"永远不会"；`waves_started == 1` 是两粒种子的读数，不是普查；残差一分未减；`flier_art` 的 `status >= 6 且 slot >= 5` 宽读、`spkr_toggles` 一次调用内九笔之间的顺序、`$5EAC` 命中尾三条原样。

**——P129a 落地后追加**：P128a 停在"这条字节没有下沿"，本批去问**下沿被谁扣着**，答案顺手改了整本台账的读法。释放路在域里早就写着（`$40B4` 延时门 → `$40BF` bomber 门 → `$40C9` 复位 → `$40DD` late entry），条件是 `$42DA != 0` 且这一波的下落预算 `$42DB` 花光；所以本批只量一件事——**那道门有没有被允许过一次**。★读数：静局 0x8ACE 的 latch 起在第 **7,066** 帧，不是第一条命而是**第二条命的末尾**（7,066＋663＝7,729，账本里那条命的累计死点），预算武装 **4**、游程内最低 **2**、归零 **0** 次；0x291B 起在 4,637 帧，4→**1**，同样不见底。于是"没人见过它回零"有了因果形状：**复位不是坏了，是从来没被允许**——一波要 4 次下落才见底，而这两条命各只花掉 2／3 次；玩家死得比预算快。★本批真正的收获是那枚**影子**：`$42E0` 难度只由 `$40DD` 抬起，`$40DD` 只能从 `$40C9` 落进来，所以难度是否抬起就是复位有没有跑过的、机器自己的、已在每帧 diff 里的证据。四条带（两条静局＋两条递相位的强制带，合计 **33,869** 个边界）上难度**恒为 0**。这同时把两件事钉死：① P128a 那句"没人见过 `$42DA` 回零"**不是边界采样的假象**——连预算本该为 0、门应当放行的强制带上也没有复位的影子；② 一条**覆盖边界**：本文件所有钉死的 census／latch 形状／波份额从此只能读作**难度 0 的形状**（难度只在复位时 +1），这条已写进 §5-A 那项欠账的新半句。落法上把五个字节钉进 `WaveShape`（`budget_at_latch`／`budget_min_while_latched`／`budget_zero_while_latched`／`latch_frame`／`difficulty_max`），其中预算下界用 `Option`：**0 是一个真实预算值**，若"从没采过样"也用 0 表达，就会被下一批读成"采到过 0"——而那恰好是本批最想知道有没有发生的事。判据含一条四带求和（"这本台账有没有任何一条带跑到过复位"＝0），断言消息各写明"这条动了要重读哪一批数字"。**本批不证明**：`$40C9` 在人玩得更好时会不会跑（只证预算没见底时不被允许；要允许一次，要么一条活得久到花掉 4 次下落的命，要么一条压低 `$42DB` 的带，后者要新域接缝）；`latch_frame` 是两粒种子各自的读数不是普查；预算下界取最后一条游程的最小值（两带各只有一条游程，故即全程最小）；残差一分未减（零规则改动）；`flier_art` 的 `status >= 6 且 slot >= 5` 宽读、`spkr_toggles` 一次调用内九笔之间的顺序、`$5EAC` 命中尾三条原样。

**——P131a 落地后追加**：P129a 停在"预算没花光 ⇒ 复位没被允许"，本批去查**这句话问完了没有**——帧头在读预算**之前**先读延时 `$42D9`，若延时一直不为零，程序根本走不到预算那一问，归因就只问了一半。做法是零规则改动、零新骑乘：两个门输入在**每条带的每个边界**上无条件采出来（旧写法只在 latch 游程内采预算，强制带因此一直是盲区），再在跨命之后、新命花第一颗弹之前采一次预算；读数收成 `ReleaseGate` 形状，钉在既有三条骑乘测试上（`frames` 复用已钉的帧数常量，换轨迹冒充不了这组数）。★三条读数：① **延时不是锁**——四条带空延时边界占 98.5%（两条静局：11,961/12,142、11,556/11,737）到 99.8%（两条强制：5,550/5,563、4,414/4,427）；② **预算是彻底的锁**——这 **33,869** 个边界上 `$42DB` **从未为 0**，"延时 0 且预算 0 且相位非 0"这个复位合取从未成立，四带 `difficulty_max` 全 0；于是强制带上"递了相位、预算本该是 0、门该放行"那条猜想在读数上被否掉；③ **武装这个字节的是手柄，不是波翻转**——18 次跨命（2+2+7+7，min==max）新命开头读到的都是 **52＝`$34`**，它是重启尾巴把**最后一次 read_paddle 的结果**写进 `$42DB` 留下的（域侧 `late_entry_step` 的 `$40E1`），而 `$34` 恰是域自己的 `read_paddle_value(0)`：模拟器手柄线首次采样即"已放电"⇒ 计数 0 ⇒ 归一化 `$34`；带难度系数的 `(难度+1)*4 = 4` 要等下一次波翻转才写回来。★于是 P129a 那句"整个语料停在难度 0"补上了机制形状：`$42DB` 是**两段式**的——新命开头那段挂在 52 上、与难度**完全无关**，波翻转起波后才换成带难度系数的值，P129a 量到的 4→2 只是更短的后半段。三个字节都在 `DomainSnapshot` 的导出字段里、每边界逐字段比过，所以 52 同时是机器那一侧的读数，不是域的自说自话。判据是一条**零骑乘**的常量级证人（延时清白／预算见底 0 次／合取 0 次／新命武装值 ≠ 4 且 ＝ `$34`，并把这枚字面量与 `read_paddle_value(0)` 就地钉死／峰值不越过两个已知武装者／**律**：允许一次复位 ⇒ 难度必抬起，唯一遮蔽是重启本身把难度清零，故 `restarts_read` 是那条的例外许可）。**本批不证明**：真机是否也交给游戏 52（这是本模拟器输入模型的口径，未与硬件对过；`$C064` 的机器侧模型另立一条）；**没有任何一条带真正打开过这道门**，那条律目前是**未被行使**的，别读成"律已验证"；52 与 18 次跨命是这四条带这两粒种子的读数，不是普查；残差一分未减（零规则改动）；`flier_art` 的 `status >= 6 且 slot >= 5` 宽读、`spkr_toggles` 一次调用内九笔之间的顺序、`$5EAC` 命中尾三条原样。

**——P132a 落地后追加**：P131a 把"复位没跑"归到预算从不见底，并写下一条**没有被任何骑乘行使过的律**（允许一次复位 ⇒ 难度抬起）。本批不劝玩家活得久一点，直接把空预算递进去，于是本台账第一次看到板子自己做那三件事。**接缝**：`Game::park_bomb_drop_budget`（`$42DB`），两条证人都不带板子——只动一个字段＋页面一字不动；★纯域那条（无 bot）更值钱：两条会话都每边界递相位，只有拿到**空预算**的那条在第一帧体内就被取回相位（连半帧武装波都不存在），同一帧留下难度 1 与两个门限＝表 entry 1，而对照那条永不落下沿、难度恒 0，且**结构上不能**（`$40BF` 只在预算为 0 时才落进 `$40C9`）；窗口在 284 拍闭合时**死的是对照那条**——它的波被允许长起来（＝P126a 的 283 那一波），被复位那条还活着，所以"复位"顺手拆掉的是本该杀死玩家的波。**递带**（第 5 条带，相位杠杆＋空预算，**只递到难度还是 0 为止**，之后全部撒手）：10,541 帧／3 条命 3,568／3,531／3,436，poke 一共 **3 次**（每命一次），★**第 122 帧 `$42DA` 读 0 且 `$42E0` 读 1，同一边界**——帧体内 `$40C9` 直接落进 `$40DD`，同帧 `$42ED`/`$42EE` 读 **120／100** ＝ `$440D[1]`/`$4413[1]`，这是这两张 ROM 表**除 entry 0 以外的第一枚机器证人**；这条带每个边界跑的是原样整套逐帧契约，而 `difficulty`/`delay_counter`/`bomber_mode`/`bomb_drop_counter`/两个门限/`wave_counter` 全在 `diff_fields` 里——**`$40C9`→`$40DD` 这条从没骑到过的路是逐字节对上的，不是"看起来合理"**。★代价构成另一半结论：复位把 wave 归零，而 mode counter 每 3×256 帧才推一步、走到 6 要 ≈4,608 帧，长于这里任何一条命，于是**这条命里波再也回不来**（活飞艇 0／下落炸弹 0／自挣相位 0／波起 0，census 只剩四支不需要忙世界的门）；★同一算式独立预测中了 P129a 那条静局 latch 出现在自己那条命开始后第 **4,640** 帧（7,066−2,426）——两条毫不相干的读数落在同一个律上。顺带按"域内不留两份真值"删掉 `restart.rs` 里 `$440D`/`$4413` 的私有副本（值一字未动，domain 388 全绿），并把测试侧新钉的两枚 entry 常量**取自域自己的表**，于是那条等号钉的是"表 vs 板子"。**本批不证明**：难度 2..5 的世界（`difficulty_max` 只到 1，表的后四枚 entry 与 `$40D9` 的"难度 5 跳过自增"仍无机器证人）；"波回不来"是这三条命（各 ≤3,568 帧）的读数而非永不再来，≈4,608 是按域里抄写的 mode-counter 律算的；★P131a 那条律的遮蔽例外（复位落在一条命的最后一帧）仍未被行使；残差一分未减（零规则改动）；`flier_art` 宽读、`spkr_toggles` 九笔顺序、`$5EAC` 命中尾三条原样。

**——P133a 落地后追加**：P132a 买到一次复位就撒手，留下两句没证的：表的后四枚 entry 与 `$40D9`“难度 5 跳过自增”。本批把**同一个**空预算**一直递到难度天花板**，于是一条命里 `$40C9`→`$40DD` 跑了五遍——复位每跑一次就自己把延时重装 `LDA #$64`，≈101 个边界后又被允许一次。**杠杆改成三档** `BudgetLever{Off, EmptyUntilFirstRise, EmptyUntilCeiling}`（只差什么时候撒手，都不碰门字节与规则；到顶后相位与预算一起撒，所以撒手之后的命与静局带一样不受力）。★**板子的读数**（两条新带，Spray，各 2 命，2,447／2,163 帧）：难度 0..5 **每一级第一次出现在边界上的那一帧**，`$440D`/`$4413` 读到的正是表的 entry 0..5——(80,64) (120,100) (160,144) (200,174) (230,214) (254,254)。**这两张 ROM 表的六枚 entry 至此全部被机器加载过**（entry 0 来自 init、entry 1 来自 P132a，**后四枚此前只是抄下来的字节**）；`difficulty` 与两个门限本来就在 `diff_fields` 里，所以是每边界逐字节对上。★**几何与种子无关**：两粒种子上难度 0..5 第一次出现的边界**完全相同**＝0/122/223/324/425/526，每级恰好 101 个边界（`LDA #$64`＋花掉它那一帧；只有第一步多 120＝warmup），难度 1..4 各被骑 **202** 个边界（两条命各 101），只有 level 5 的尾巴区分世界（1,394／1,110＝撒手后玩家自己的命长）；合取门 **10** 次＝两命×五级——**P131a 那条“允许复位⇒难度抬起”的律第一次被行使**，十个门对十个上升，一枚不剩。★`$40D9` 的另一半**不能在板上问**（板带到顶即撒手，顶上从没“允许”过复位），故补一条**纯域**骑乘（无板无 bot 无页面）：武装波与空预算**一直**递 50,000 帧，梯子照旧只爬五次（tick 1/102/203/304/405，模型无 warmup，难度 0 在边界上**一次都读不到**，因为第一帧体就已复位），随后波被取回 **492 次而难度一动不动**——帧体内写那个零的只有 bomber 复位，所以那是 492 次**跑完整**的复位在天花板上被 `$40D9` 拦下；无视它的模型一秒内就会读到难度 6。顺带把 `DIFFICULTY_CEILING` 取自域自己的 `rules::PARA_THRESHOLDS.len() - 1`（表加一枚，天花板跟着走）。**本批不证明**：★天花板上的复位在板上**仍未被允许过**——那 492 次是**模型**的读数，要板上证人得让带子到顶后继续递空预算，而那样就没有干净的“撒手之后”，是一条需要新带形的欠账；★**难度 5 的世界对玩家不致命**（Cadenced 玩法递到顶之后 20,000 帧不死，本批因此改用 Spray 才拿到两条命），即门限 254/254 的世界里 bot 死不了——“难度高＝更凶”在这张表下不成立，但只记下读数、未量原因；三条命以上的梯子与别的种子的 101 步长未普查；残差一分未减（零规则改动）；`flier_art` 宽读、`spkr_toggles` 九笔顺序、`$5EAC` 命中尾三条原样。

**——P133a 口径补充（用户标准：Rust 域内不留裸十六进制；以及"去模拟器"现在有了可数的缺口）**：本批用 `hex_budget_tests` 的**同一条读法**（≥3 位、去注释、去 `#[cfg(test)]`、只认 `const`/`static` 打头的语句）把两个 crate 的**生产代码**重测了一遍：`sabotage-domain` 16 个生产文件 **32 处，全部在具名定义里，裸的 0 处**（闸门 `no_production_file_writes_a_bare_hex_address` 断言 `offenders.is_empty()`，另有 `named >= 32` 的地板防"靠删掉来源达标"）——**这一层这条标准已经满足并被棘轮锁住**。`sabotage-semantic` 的生产代码另有 8,165 处（`generated.rs` 7,129／`semantic_routines.rs` 854 为大头），按 P117a 的教义那是**取证层向机器引用地址的本职**，不靠改名解决；它的正确出路是**从运行期依赖图里消失**，而今天量到的硬事实是：`crates/frontends/sabotage-wasm/src/lib.rs` 与 `sabotage-native/src/main.rs` 各自 `use sabotage_semantic::SemanticMachine`，而 `sabotage_domain` 在 frontends 里出现 **0 次**——也就是说"能玩的那一层"目前仍是模拟器＋取证层，领域模型只被测试骑。**这条比任何单条规则欠账都更接近最终验收**，故记为 P134 之后的头号候选：把一条 domain-only 路径（domain 自己 tick→页面→输入）接进前端，与既有逐帧差分共存。

**——P134a 落地后追加（重启不再要求旁边站着一台 6502）**：本批不动任何规则，动的是**接口形状**，而这条形状恰恰是"脱离模拟器自主运行"的最后一道公开 API 门槛：`Game::tick` 只吃 `GunInput`，flier 美术自 P77r 起在域里，唯独重启一句 `Game::restart_frame(RestartInput, LateEntryInput, input)` 要求调用方**手里有 CPU 寄存器**——harness 把板子停在 `$40DD`，读 `x`/`a`，递给域，五十多批骑乘一直把 `{x:$FF, a:$34}` 当**实测常数**用（【P77z】那句"`OpeningInput.late` 那对寄存器仍是机器量来的常数……为什么恰是这两个值没有推出"就是这笔账）。★现在域自己导出：`restart_late_entry(&DomainSnapshot) -> LateEntryInput`＋`RESTART_LATE_ENTRY_X`＋`Game::restart_after_death(RestartInput, GunInput)`。两半都不是新抄的字节：**X**＝`$FF` 之所以是 `$FF`，因为晚入头第一条是 `INX` 而重启把难度存成 0——这句已从解释变成断言（`RESTART_LATE_ENTRY_X + 1 == snapshot.difficulty`）；**A** 是 `$4094-$40A9` 校准对的**第二次**读数（尾巴先读 paddle 0 再读 paddle 1），而 `restart_inner` 本来就把这对写进 `snapshot.paddle_prev`，也就是【P131a】量到的、18/18 次跨命把下落预算 `$42DB` 武装成 **52** 的那枚字节——**A 与 P131a 那枚 52 是同一个字节的两面**，这是本批最值钱的一句：一个"机器量来的常数"被归因成了域内已有的一条设备模型读数。★**两条证人各管一头**：无板那条（`a_restart_needs_no_cpu_registers`）把两条同种子的机器外会话（`domain_opening_seeded`＋`warm_init`，只靠相位缝走路）各带到第 **284** 拍死（＝【P132a】对照会话的死点，钉住以防换世界），一条自导 latch、一条递实测 latch，重启帧上 `diff_fields` 空**且** 8,192 字节页面逐字节相同，随后 **300 帧**逐帧仍相同；另钉一条否命题（bit7 清的按键盘返回 `StillWaiting` 且快照与页面一字不动）。板侧那条把 `cross_the_boundary` 从"喂"改成"对"：寄存器照读但只作证人，域走 `restart_after_death`，断言 `restart_late_entry(game.snapshot()) == late`——于是**每一条带每一粒种子的每一次死亡**（静局两条、相位两条、递预算一条、梯子两条，加各条 bot 门）都成了这条推导的机器证人，而旧的 `(0xFF, 0x34)` 等号**原样保留**，"值没漂"与"域能自己算"是两条独立断言。**本批不证明**：★只在**静止手柄**下与板子对过——A 按构造恒等于 `paddle_prev[1]`，所以欠账不是"值会算错"而是**"两读顺序写反"这类错只有非静止语料能暴露**，本台账没有这种语料（与 `$C064` 硬件真值那条同源）；★**可玩层仍未接**：`sabotage_domain` 在 `crates/frontends/**` 里出现 **0 次**（两个前端各 `use sabotage_semantic::SemanticMachine`），API 通了而路径没接，且 `crates/frontends/**` 在本任务声明的写权限之外；推导只覆盖重启路（难度进阶那条把 X 当难度用的调用方不走它）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`flier_art` 宽读、`spkr_toggles` 九笔顺序、`$5EAC` 命中尾三条原样。

**——P135a 落地后追加（录制件的牙在哪：画面看不见那对重启寄存器，看得见的只有状态轴）**：P134a 把"重启要求调用方持有 6502"删掉之后，standalone replay 这份**录制件**里最后一枚抄来的机器常数（`LATE_ENTRY_LATCH = {x:$FF, a:$34}`）也该跟着删——但删之前先问了一句更硬的话：**如果域自己的推导错了，这份"无机器"的工件会不会发现，在哪条轴上发现**。答法是量出来的：一条短 spray 带骑一次、按四种方式重放（诚实自导／板上那对原样插回／X 顶成 `$00`／A 顶成 `$00`）。★**读数是：画面这一轴完全失明**——979 个逐边界比过整页 8,192 字节的证人上，两枚插错都没能让页面动过一个字节，两条重放一路绿灯到报告行，最后全靠在**末尾**那次 `diff_fields` 才被拦下；原因可算，因此被钉成常数：重启落在第 939/980 个边界，画面只有 `PICTURE_BOUNDARIES_AFTER_RESTART = 40` 个边界能看见它，而 P132a 量过复位之后交通要 ≈4,608 帧才回得来。★**状态轴把两半都钉住且落点互不相交**：X 顶错报 `difficulty`＋两个门限字段（期望值逐 entry 取自域自己的两张表，难度那格由 `POKED_X + 1` 现算＝把晚入头 `INX` 那条律在测试侧复述一遍），A 顶错只报 `bomb_drop_counter`（对面那格写的是 `read_paddle_value(0)`，也就是 P131a 那枚 52）。于是"无机器重放"这句话的**承重点被指了出来**：不是 979 个画面边界，而是末尾那条字段比对——把它删掉，一对递错的重启寄存器会安静地全绿通过。★顺带改正一处**标签倒置**（拨开两条会话才看得见的那类错）：`replay_the_stream` 原本 `diff_fields(ridden, replay.snapshot())`，而该函数把第一个参数标成 `domain`——Phase B 里**重放才是域**，ridden 只是"被板子逐边界对过"的替身，于是失败消息会把下一个读者指向文件的另一半；顺序已换正。**本批不证明**：★只对**重启落在尾部**的带形成立——"画面看不见难度"不等于"画面永远看不见难度"，重启早、后面长的带形（P133a 梯子那种）是换一条带就能问的下一条证人；两个字节是**一个一个**插的，另外 255×255 对未测；★Phase B 的状态轴**只在末尾问一次**——录制件里根本没有 ridden 的逐边界快照，要逐边界问就得把整份 snapshot 录进带里（录制件要涨一个数量级），这是"工件多重才能钉住多细"的一次具体报价；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`flier_art` 宽读、`spkr_toggles` 九笔顺序、`$5EAC` 命中尾三条原样。

**——P136a 落地后追加（第一局第一帧也不再要求旁边站着一台 6502，并顺带量到这条 latch 不能从哪里读）**：P134a 拆掉的是**重启**那扇门，开局这扇门一直没动，而它其实更吃紧——`Game::opening(high_score, OpeningInput{ late: {x:$FF,a:$34}, .. })` 是**整个纯域台账的出生点**（`domain_opening_tests::domain_opening`/`domain_opening_seeded`，以及经由它们的每一条无板骑乘与 standalone replay 的重放会话），于是每一条机器外的会话在**第一帧**就被人塞了两个不属于它的寄存器。★现在有了 [`Game::opening_after_keyloop(high_score, restart, frame)`]：`attract` → `Game::restart_after_death`，latch 由 `restart_late_entry` 自己算，两个构造子**只差 latch 从哪来**；台账入口随之整体翻转（`domain_opening`、`domain_opening_seeded`、以及 `lifecycle_tests::cold_open` 那条 6,000 帧无板骑乘），`LATE_AT_OPENING` 从**输入**降级成**钉子**（两条路各钉一条"落进 `$42DB` 的仍是板子那枚"），板侧那条开局骑乘里 `$40DD` 的寄存器照读、改成核对 `restart_late_entry(game.snapshot()) == latch`——P77z 欠的那句"为什么恰是这两个值没有推出"到这里才算答完。★**一次红出来的否命题比断言更值钱**：证人初稿写的是"从 `attract` 的快照读 latch 也等于 `PARKED_LATE`"，当场红——那里 `paddle_prev == [0, 0]`，`read_paddle` 一笔都还没跑。这条猜错量到的是**时机**：latch **不能**从构造子的起始状态读，读出来 A=0，而 A=0 正是 P132a 那条"空预算"世界（帧体内立刻允许 bomber 复位 ⇒ 开局落在难度 1）；断言因此改成 `assert_ne!` 并补一条 `paddle_prev == [0, 0]` 的钉，把这件事钉在测试里，防止后来人把它当冗余"简化"掉。★**静止手柄分不开的那一半，在域内分开了**：晚入尾巴先校准 paddle 0 再校准 paddle 1、`A` 留第二次读数，而 parked 手柄下"第一次/第二次/静止残值"三者恒等（P134a 记的正是这笔账），所以证人递 `paddle_counts = [0, $40]`（`read_paddle_value($40)=0x2C ≠ 0x34`）并要求开局的 `$42DB` 等于 `read_paddle_value($40)`——取第一次读数或取残值的写法都能过前两读、死在这第三条。**口径要写清**：这钉的是"**域**读哪一半"，不是"**板子**读哪一半"。**本批不证明**：★台账里每一条带板开局都是 `set_paddle(0,0.0)`/`set_paddle(1,0.0)` 的静止手柄，"尾巴把第二次读数交给 A"在机器侧依旧只有代码形状作证据（与 P134a 同源，且压在更底的那句"`$C064` 首次采样即放电只是本模拟器输入模型口径"下面）；★`Game::opening` 仍在 API 上（证人需要它作对照），域侧公开面由此还剩这一处收 latch，但它现在只是证人不是路；开局**页面**对那对字节的可见性未重测（P135a 只量了重启落在带尾的情形）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`flier_art` 宽读、`spkr_toggles` 九笔顺序、`$5EAC` 命中尾三条原样。

**——P137a 落地后追加（手柄语料第一次真的动起来：`A` 携"第二次读数"落到机器证人，归一化链第一次在非 0 计数上对上板子，而画面这一轴再次证明自己看不见这件事）**：P134a/P136a 那两批共用的呆账，根子不在推导而在**输入语料**——台账里每一条带板开局都是 `set_paddle(0,0.0)`/`set_paddle(1,0.0)`，静止手柄下"第一次读数／第二次读数／静止残值"三者恒等，"尾巴把哪一半交给 A"这句话在机器侧根本问不出来。本批先把输入侧口径量清，结果推翻一句旧注释：这台模拟器的 `$C064` 模型（高电平窗口 `accesses - trigger < port × PADDLE_SCALE`，满行程 2,756 次总线访问）确实能被游戏自己的忙等换成计数，实测 ≈250 计数／单位行程，于是 `device_readings` 那句"非静止手柄要靠前端的时序模型"作废并被改写；那条 assert 保留，理由换成一条**形状**理由——计数属于**一次调用**，而一帧可以跑两次调用打**不同 port**，`GunInput::paddle_count` 每帧只带一个数。八条带的读数分三层，正好对上第 3 节里那句话的三层含义：**顺序与归属**（关掉融合层停在 `$4225`，端口号走 0→1；port 0 硬打到 150 计数、早已穿过死区，`$40DD` 的 A 仍是静止的 `$34`；port 1 一动 A 就跟到 `$04`）⇒"A＝最后一次 paddle 读数"从代码形状升格为机器测量；**归一化**（25/75/150/225/255 五个非 0 计数逐一等于板子自己的移位/减法/钳位所得，含 `$30` 上钳与 `<$24` 的死区，顺带量到"所有骑乘一直站在其中的静止开局"离刀尖还有 ≈14% 行程）⇒ `read_paddle_value` 不再只是"看着像 6502 的实现"；**下游**（板子把同一枚字节存进 `$42DB`；把板子自测的两个计数递进 `Game::opening_after_keyloop`，域的 `bomb_drop_counter` 与板侧快照逐带相等）⇒"手柄位置决定这一波第一颗炸弹的预算"整条链路两端同证。同时**第二次**量到画面轴没有牙：开局那一帧的整页 8,192 字节在整段手柄行程上一字不动（`$42DB` 要到 ≈284 拍之后才花掉自己），与 P135a 同形——所以"页面差分是承重点"这句判断必须**按轴限定**，状态轴与画面轴是两条互不含对方的验收面。另有一处只有手柄动起来才现形的形状事实：`paddle_prev` 是**共享字节**，第一个帧体会再读一次 port 并覆写它，而 `$42DB` 留着校准值——于是 `restart_late_entry` 的正确性里含一个**读取时机**义务（已写进函数文档）。**本批不证明**：计数值属于这台模拟器（`PADDLE_SCALE` ÷ 忙等每圈指令数），不据此声称真 Apple 的定时常数；`$C064` "首次采样即放电"那句硬件口径仍未对（这台总线没有放电态，`$C070` 一触发即重来）；每帧的 turret-input 路（移动检测／`paddle_sel_flag`／`desired_gun_angle`）在 `domain_turret_input_tests` 里仍是静止口径，而第一个帧体那**第三次**计数未读——把这条带往前一步就是下一个问题；手柄按钮 `$C061`/`$C062` 与 latch 的键盘那一半未动；残差一分未减；`spkr_toggles` 一次调用内九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P138a 落地后追加（第一条输入不在静止位的整帧契约：`GunInput` 每帧一个数被证明是机器自己的接缝，而移动的手柄在开局这一帧不打炮）**：P137a 把两笔校准读数钉死后，接口形状上还悬着一个没人数过的问题——`GunInput::paddle_count` 每帧只带**一个**数，而一帧里的 `read_paddle` 显然可以跑不止一次（重启尾巴就打两个 port），若**帧体**还要再读一次，那"每帧一个数"就是表达不出来的，`device_readings` 那条 assert 也永远拆不掉。数出来的答案是：开局那一帧**恰好三次**调用——尾巴两次（port 0 然后 1），**帧体第三次且用的是 port 1**，而且这台模拟器**无抖动**（同一 port 位置第二次的计数与校准那次完全相同）。于是把"校准那一对"走 `RestartInput::paddle_counts`、"帧体那一个"走 `GunInput::paddle_count` 这条输入接缝，**不是权宜的形状设计，而是机器自己的接缝**——五条带（静止、port 1 三分之一／三分之二／接近底、以及作为反证的 port 0 打满）上域自作的开局帧与板子 **`diff_fields` 全空 ＋ 整页 8,192 字节逐字节相同**，这是本台账**第一条输入不在静止位的整帧契约**；证人还带一条牙齿检查：把帧体那个数改成 `+0x40`，`paddle_prev[1]` 必须跟着变，否则重合只是巧合。第二件事对"可玩层"更直接：**移动的手柄在开局这一帧不打炮**——`paddle_sel_flag`（`$42DF`，"手柄至少驱动过一次炮"）在五带上恒 `0`，两枚炮角都停在重启放的 `$04`，因为校准存进 `paddle_prev[1]` 的字节与帧体读到的**是同一个**，移动检测没有可动的差；要武装它得让 port **在帧与帧之间变化**（板侧已量到 0.60→0.0 跨一帧即抬起 `$42DF`、读数进 `$42E1`、炮角开始每帧 4 格地转 `$04→$08→$0C`）。**本批不证明**：抬起之后 `desired_gun_angle`/`current_gun_angle` 的转速与"两帧差值门"**尚未与域逐字段对过**（域侧那条路目前只有静止口径撑着，这是下一个开放项，也是第一条真正的多帧输入语料）；键盘与 `$C061`/`$C062` 按钮仍全为静止，`device_readings` 的 assert 未拆（重启那一帧的两次调用仍无法用 `GunInput` 表达）；只有**开局**这一帧——死亡、跨命、波次推进与移动手柄的交叉未测；计数值仍属于这台模拟器，`$C064` 首次采样即放电仍未对；残差一分未减；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P139a 落地后追加（第一条多帧非静止输入语料：转向律的两条臂都有板子证人，而这一批画面**有**牙）**：P138a 记下"`$42DF` 要 port 跨帧变化才武装"之后，域里 `input.rs` 那套移动检测只剩一件事没被审过——**抬起之后**发生的事。本批把它跑成四带×五帧共 **20 个边界**（held 按住／dropped once 一次归零／walked down 逐帧下行／walked up 让目标越过正在转速的炮），板子逐帧停在 `$4225` 数出每次调用的 port 与计数，域第一条帧走 `Game::opening_after_keyloop`、其后四帧走 `Game::tick` 并逐帧吃**板子那一帧自己量到的**计数，每个边界比两轴：**`diff_fields` 全空 ＋ 整页 8,192 字节逐字节相同**。三条新读数：**其一，`$42DE` 在不移动时每帧翻转**（held 带的调用序列 `(1,150)(0,0)(1,150)(0,0)(1,150)`），因为小位移那条臂以 `EOR #$01` 收尾，游戏是**隔帧换 port** 去读的；一旦某次位移大到武装 `$42DF`，翻转就**停止**并粘在 1——域里"小位移→翻索引／大位移→置标志并固定读 port 1"的两臂律，此前只有静止那一臂有机器证人，现在两臂都有。**其二，`$42DF` 在"读数与 `paddle_prev` 存的那枚字节不同"的第一帧抬起**（三条移动带都是第 2 帧，held 带全程不抬），之后 `desired_gun_angle` 就是那枚读数、`current_gun_angle` 每帧 **4 格**追过去，并在目标越过它时**反向**（walked up：`desired $04→$1D→$0A→$04`，`current $04→$08→$0A→$06`）。**其三，与前两批反号**：P135a 的重启 latch 与 P137a 的手柄校准都是"整页在整段行程上一字不动"，而这一批 held 带与 dropped 带**最后一帧的整页差 15 个字节位置**（炮管按 `$42E2` 画，一帧的转速差就把画面对开），已钉成 `HELD_VS_DROPPED_PAGE_BYTES = 15`。**这句对第 5 节的判断是修正而非重复**："画面轴看不见状态差异"不是画面轴的性质，而是**差异离画面还有多远**的性质——同一批夹具、同一套整页比对，换个输入语料就有牙。**本批不证明**：只有手柄这一根轴（键盘、`$C061`/`$C062` 按钮、latch 的键盘那一半仍全为静止，`device_readings` 的 assert 照旧）；只有**五帧**窗口，移动中的炮遇上死亡／跨命／波次推进（重启会重置标志与炮角，转速与 reset 的先后是 `input.rs` 与 `restart.rs` 唯一的交叉点）未测；本批刻意骑**关掉融合层**那一趟（融合层的语义等价由 P137a 两趟 A 逐带相等撑着），"融合层开着骑多帧带"仍未走过；计数值属于这台模拟器（`PADDLE_SCALE` ÷ 忙等每圈指令数）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P140a 落地后追加（差值门的宽度钉在 ±1 像素，而"不动"那一臂被证明什么都不写；画面轴再次只认 `$42E2`）**：P139a 之后 `input.rs` 那条移动检测律只剩一句没有机器证人——**差多少才算移动**。新证人 `the_dead_band_is_exactly_one_pixel_wide` 从两侧走到边界：以静止校准值 `$17` 为锚，`$17→$16` 与 `$17→$18` 两带**全程惯性**（`$42DF` 为 0、`$42E1` 不动、`$42DE` 继续每帧翻转），`$17→$15` 与 `$17→$19` 两带**立刻武装**（读数进 `$42E1`、`paddle_prev[1]` 被换成读数、`$42E2` 开始转）。★真正给这四条带装上牙的是第五条 **creep** 带：port 先走 −1（惯性，第 4 帧）再走到 −2（第 6 帧），而"−2"是相对**仍然没被写过的 `$17`** 而言的——板子确实抬了 `$42DF`。要是惯性那一臂顺手把 `$16` 存进 `paddle_prev[1]`，那一步就只剩 −1、这条带跑到终点标志还是 0；于是"**小位移不写 `paddle_prev`**"从域里的代码形状升格为机器读数，也顺手回答了一个只有慢慢挪手柄才会撞上的问题：**慢移动不会被无声累积吃掉**。画面轴这次给了三枚钉子：两条 1 像素带末帧整页**逐字节相同**（死带在这一轴上没有像）、两条 2 像素带末帧整页也**逐字节相同**（尽管目标差 12，两支炮管都停在 `$14`——**画面按 `$42E2` 画，从不看 `$42E1`**）、而"动过的带 vs 死带"差 17 个字节位置。P139a 那句"画面这次有牙"因此被限定得更准：**看得见的是 `$42E2`，不是整条输入路**。★**本批不证明**：只有 port 1 这一根轴与开局后八帧（不跨死亡／重启，键盘与 `$C061`/`$C062` 照旧静止）；★±1 的**对称性只在一个锚点上量过**，靠近 `$04`/`$34` 钳位处死带是否同宽未测；"每帧 4 格"仍是**上界**口径——本批在追上目标之前就撒手，"最后一步剩 2 或 3 时直接落位"与"武装之后 `$42DE` 的翻转永不恢复"两点**只在探针里见过、尚未成证人**（下一个开放项）；计数值属于这台模拟器（`PADDLE_SCALE` ÷ 忙等每圈指令数）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P141a 落地后追加（每帧 4 格是上界：追上目标的那一帧只走余数，而落位之后的坐定帧第一次让"sel 门住翻转"站在真实的炮上）**：P140a 留下一句明账——`gun_turn_step` 的 `clamp(-4,4)` 只有单元测试撑过，因为**此前每一条语料都在半路撒手**（P139a 停在 `$10`/`$06`、P140a 停在 `$14`，目标都在十二格外）。新证人 `the_gun_lands_on_the_target_instead_of_stepping_past_it` 用两条**十五帧**带走到落位：`$04 → $2A` 走成八个 `+4` 加**一个 `+2`**；在半路把目标从 `$2A` 翻回 `$17` 则**一步 `+3` 正好落在要的那一格**。落位步长在钉死的 `current` 列里，而每一帧同帧 `diff_fields` 空、整页 8,192 字节相同 ⇒ 域的转向律由板子逐帧对过。★这条批最该记的是**牙的形状**：`assert_ne!(current[12]+4, desired[13])` 与 `assert_ne!(current[7]+4, desired[8])`——若这两帧盲走 4 格就会**越过**手柄要的那一格，画面上会画出另一管炮；没有这两条，"落位"与"仍在每帧 4 格"这两种读法在数据上分不开。★第三条形状事实换了见证方式：落位之后两带各有 6–7 帧 `desired == current`（差值 0＝小位移），而 `paddle_num` 一直是 1、每一帧仍只读 port 1 ——`domain_turret_input_tests` 那条"sel 门住翻转"的律此前只站在单元测试和"P139a 那种仍在转速中"的侧影上，现在站在**一支坐定的炮**上。画面轴这次仍然有牙（两支炮管差十二格 ⇒ 末帧整页差 20 个字节位置＝`LANDED_VS_FLIPPED_PAGE_BYTES`），与 P140a 那两枚 0 字节钉子合读仍是那句话：**画按 `$42E2` 画，目标是多少它看不见**。**本批不证明**：只有 port 1 一根轴与开局后十五帧，**仍不跨死亡／重启**（转速与 reset 同帧的先后未定序，这是转向语料剩下的主要缺口）；落位只量到**正向余数**（`+2`/`+3`）——完整的 −4 步 P139a 已见，**负余数没有证人**；`desired_gun_angle` 在 `$04`/`$34` 两端钳位处的落位未测（读数从未碰到端点）；计数值属于这台模拟器；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P142a 落地后追加（第一次带着活着的手柄死掉：重载尾巴按手柄现在的位置重新校准，重启把炮与 `$42DE` 全擦回静止位；"武装永不解锁"从此只在同一条命之内成立）**：P141a 把落位钉完之后，转向这条线剩下的主要缺口是明写在账上的那一条——**所有语料都活在同一条命里**，而"重启会把 `$42DF`、两枚炮角、`paddle_prev` 重置"这句话在此前每一次死亡里都是**空话**：台账里的每一条带板开局都是 `set_paddle(i, 0.0)`，手柄停死时"重新校准"与"什么都没做"给出同一枚字节，死亡那一瞬间的炮角也只有静止位那一种。新证人 `the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun` 把 port 1 每四帧换一档（`0.60/0.30/0.80/0.10`）一路打到板子落回 key loop（**第 720 帧**，此时 `$42DF=1`、`desired=$17`、`current=$23`——**正在上行、离目标十二格**），两趟 park（key loop 无帧体 ⇒ 域不 tick，只比页面），再按 `Y` 走重载尾巴并数出自己的两次校准，然后重启、再骑新命 10 帧；合计 **734 个边界**，每个边界两轴（`diff_fields` 全字段＋整页 8,192 字节）。★**其一，`$40DD` 的 `A` 跟着手柄走**：这次是 `$2A` ＝ `read_paddle_value(75)`，即尾巴第二次读数本身，而此前每一条 park 带钉的都是静止的 `$34`——【P137a】"先 port 0 后 port 1、A 只带第二次"的**次序律原样成立**，被换掉的只是它的数值口径（`$34` 是手柄不动时的巧合）。★**其二，重启既真的擦也真的重校准**：`restart_after_death` 之后 `sel 1→0`、两枚炮角回到 `$04/$04`、`paddle_num 1→0`、`paddle_prev` 从 `[$34,$17]` 变成 `[$34,$2A]`——**`paddle_prev[1]` 是被尾巴的新读数重写的**，牙就是"`$17` ≠ `$2A`"这条 `assert_ne!`。于是 P139a 那句"武装之后 `$42DE` 永不解锁"必须限定成**同一条命之内**：尾巴把 `$42DE` 送回 0，新命第一帧的帧体**又去读 port 0**（`calls = (0,0)`），而这条命上一次读 port 0 还是第 3 帧。★**其三，重启帧的"不打炮"与开局帧是同一条理由，而且不是因为手柄没动**：帧体自己那一次读数是 `(1,75)`→`$2A`，正是尾巴刚存进 `paddle_prev[1]` 的那一枚（这台总线不抖），差值为零 ⇒ 门咬不下去；另一枚牙是 `read_paddle_value(75) = $2A ≠ $34`，即这枚读数离静止位很远。`RestartInput`＋`GunInput` 这条接缝在一条**非 park 的命**上重走了一遍，`restart_after_death` **一条规则都没改**。★**其四，新命里炮两头都会转**：`$42E2` 被带到 `$1c` 之后倒回 `$10`，含**三次完整 −4 步**（重启之后的带里头一次走负方向），而中途读到 `$34` 也武装了门——因为它与**存着的那枚 `$17`** 差 `$1d`，即【P140a】那条死带律在**重启刚写入的新存量**上同样成立。**这句对第 5 节的判断**：转向与重启这两条线第一次有了**同一个**机器证人，`input.rs`／`restart.rs` 那个唯一交叉点不再是"先后未定序"——尾巴在校准之后才把 `$42DE` 交还给帧体。**本批不证明**：只有 port 1 一根轴（port 0 仍只在尾巴与新命第一帧被读到），键盘与 `$C061`/`$C062` 照旧静止，`device_readings` 的 assert 未拆；**只死了一次**，没有第二次死亡、没有与 game over／波次推进的交叉；新末帧仍差 6 格 ⇒ **负余数落位仍然没有证人**，`$04`/`$34` 端点钳位处的落位也未测；这条带每帧页面都"与板子相同"，但**没有量过反事实**，所以画面轴在这条带上有没有牙仍是 P135a 留下的那个开放项；计数值属于这台模拟器（`PADDLE_SCALE` ÷ 忙等每圈指令数）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P143a 落地后追加（落位的余数是带符号的：三枚负余数各有牙，而 `$34`/`$04` 这两枚端点字节是"停点"不是"没测到"）**：P141a 把正向余数（`+2`/`+3`）钉成证人时，把另一半明写成了账——域里 `gun_turn_step` 的 `clamp(-4, 4)` 是对称的，板子却只被证过正的半边；P142a 在重启之后的新命里走了三次完整 −4 步，却在离目标六格处撒手。新证人 `the_gun_lands_on_the_remainder_going_down_and_on_both_clamps` 把这条律补齐：两条三十六帧带共 **72 个边界**，每边界 `diff_fields` 全字段＋整页 8,192 字节，port 1 按 `read_paddle_value` 反解摆在六处（`0.00→$34`、`0.18→$31`、`0.21→$2f`、`0.225→$2e`、`0.26→$2c`、`1.60→计数 255 溢出→$04`）。★**其一，负余数落位有三枚**：`$34→$31` 是 **`−3`**、`$2D→$2C` 是 **`−1`**、`$30→$2E` 是 **`−2`**（另有 `$2C→$2F` 的 `+3`）；每一枚都同时钉了 `current[f-1] − 4 ≠ desired[f]` 与 `current[f-1] + 4 ≠ desired[f]`，也就是**盲走四格会越过手柄要的那一格**——"落位"与"还在每帧四格、只是带提前结束"这两种读法从此在数据上分得开。★**其二，两枚端点字节是停点**：`$33 → $34` 走的是 **`+1`**（盲走 `+4` 会落在 `$37`，一枚手柄根本表达不出的字节），`$06 → $04` 走的是 **`−2`**（盲走 `−4` 会落在 `$02`），而 72 帧里 `current_gun_angle` **从未离开 `[$04, $34]`**——`desired_gun_angle` 那两端的钳位此前是"从未碰到的算术边界"，现在是被板子逐帧走过的停站。★**其三，一条夹具口径（写给下一个会话）**：死带是相对 `paddle_prev` 的（P140a 的 ±1），所以"只差一格"的移动**天生落不进这个门**——要造一枚 `−1` 落位，必须让目标与**存量**差 ≥2 而与**当前炮角**差＝1，办法是先把目标甩到远端让炮飞起来、下一帧再中途钉回。端点附近的任何语料都得这么摆。★**其四，画面轴的数不是尺子**：两带末帧炮角差满行程四十八格，整页只差 **19** 个字节位置，而 P141a 十二格差测到 **20**；`CLAMP_VS_CLAMP_PAGE_BYTES = 19` 我起初按"差得越远差得越多"猜 46，实测后改钉实测值并明确写成**形状钉**（防"画面忽然看不见炮"），不许拿来量角度。**本批不证明**：只有 port 1 一根轴与开局后三十六帧，**不跨死亡**；★端点附近**没有重测死带**——本批所有目标与存量的差都远在 ±1 之外，±1 的对称性仍然只在 `$17` 一个锚点两侧量过（旧欠账的具体化）；键盘与 `$C061`/`$C062` 照旧静止、`device_readings` 的 assert 未拆；这条带的画面轴同样只比过"与板子相同"、**没量过反事实**（P135a 的开放项照旧）；计数值属于这台模拟器（`PADDLE_SCALE`；计数 255 那一格是忙等 `Y` 溢出的产物）；残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P144a 落地后追加（每帧那个计数不再从板子上读：`$4212` 的时序那一半进了域，融合层第一次可以全程开着骑一条移动带）**：P137a–P143a 每一条带都为了知道自己那一帧该喂几，先拆掉 `read_paddle` 再停在 `$4225` 读 `Y`——那只审了 `$4212` 的归一化那一半，而"计数从哪来"始终留在机器那边，于是每条移动带里机器同时是 oracle 和仪表。P144a 把它换成域里一条纯函数：`read_paddle_count_in_window(window) = min(window / PADDLE_POLL_LOOP_ACCESS, $FF)`，`11` 取自 `$4220-$4224` 自己的指令形状（`LDA abs,X` 4＋`BPL` 2＋`INY` 2＋`BNE` 3），不是标定出来的数，所以台账里"≈250 计数／单位行程"这句第一次有了算式（`2756 / 11 = 250.5`）。新证人把一条二十帧移动带在**融合层全开、一次都没读 CPU** 的条件下骑完：五列逐字节等于 P141a 量出的列，其中导出的 150/75 正是 `$4225` 量出的那两枚，20 个边界 `diff_fields` 全空＋整页逐字节相同。接入面因此往前挪了一格——一个知道手柄在哪的前端不再需要 CPU 来告诉自己帧会看见什么；没证的还是那三条：`PADDLE_SCALE` 与饱和天花板属于这台模拟器（真 6502 的 `INY` 会回绕）、只骑了一种 port 计划的一条命、以及 `crates/frontends/**` 里 `sabotage_domain` 仍 0 次这条真正的去模拟器缺口。

**——P145a 落地后追加（死带在两根钳位上也只有 1 像素：`±1` 不武装也不存字节，`±2` 在读 port 1 的第一帧武装；钳位字节只能从里面走上去）**：P140a 把宽度钉成 ±1 时只放过 `$17` 一个锚点，P143a 把 `$34`/`$04` 量成停点之后，"端点旁边还同宽吗"就成了那条具体的欠账。P145a 把锚点搬到钳位字节本身——**重启尾巴跑的时候 port 1 停在哪儿，`paddle_prev[1]` 就被写成哪儿**（park ⇒ `$34`，count 224 ⇒ `$04`），于是不碰内存就能在端点上放锚；六条带×十帧＝60 个边界逐字段＋整页，而且一次都没拆弹（P144a 的 `read_paddle_count_in_window` 供出每帧计数，融合层全程开着）。结论：`±1` 十帧不武装、不写 `paddle_prev`，`±2` 在循环真的读 port 1 的那一帧武装——宽度在行程两端各夹一次。另两条新读数一条关于规则、一条关于画面：**武装到 `$05` 之后往 `$04` 与往 `$06` 都死**（钳位只能站在上面，永远不是 `desired`；`$35`/`$03` 手柄表达不出，"端点外侧多宽"是不可问的），以及**武装与落位可以同帧**（`$04→$06` 走 `+2`、`$04→$05` 走 `+1`，此前所有余数落位都发生在炮已经在转的中途）。画面轴留下一条更值得记住的：炮真的停在 `$05` 时整页与停在 `$04` 逐字节相同，挪到 `$06` 才露出 7 个字节位置——**画法自己的量化步长恰好和输入死带一样宽是巧合**，所以"整页相同"从此要写清是哪一轴的性质。

**——P146a 落地后追加（画法的角度步长两端都是 1 格：`$34` 的炮与 `$33` 的炮整页逐字节相同，`$32` 才露 8 个位置；于是"看得见"这句话从此必须由 `diff_fields` 承担）**：P145a 在底侧量到"停在 `$05` 的炮与停在 `$04` 的炮整页相同"，顶侧却空着（那两条死带的炮根本没动）。P146a 把炮一路走上顶去：四条二十帧带（锚在计数 48＝`$30`，对 `$34`/`$33`/`$32` 分别差 4/3/2，另有一条按住锚永不武装当对照）＝80 个边界，融合层全程开着。答案是 `$34` vs `$33` 差 **0** 个字节位置、`$34` vs `$32` 差 **8**、`$33` vs `$32` 也是 **8**、与对照差 **17**——不是"`33` 那一格特殊"，而是**每 1 格看不见**，与底侧同宽。同批另有一条干净的并排：三条带前 15 帧的 `current` 逐字节同一条列，第 15 帧分别是 `+4`/`+3`/`+2`（精确落位与两枚余数并排，牙＝精确那条 `cur[14]+4 == des[15]`、另两条不等）。这条纪律值得写进规范：**整页差不是尺子**（1 格 0、2 格 7（底）／8（顶）、全行程 17），任何"某一格看得见"的断言都必须同时钉一枚 0 和一枚非 0，否则形状变了也没人红。

**——P147a 落地后追加（一整条命只喂派生计数：P142a 那条 734 边界的整命语料在融合层全开、零个 `$4225` 停点、零次从 CPU 取数的条件下重骑一遍，它当年量到的每一对 `(port, count)` 都被"没在任何地方量过"的一对逐字节复现——仪表从来不是承重的）**：P144a 让计数可导出之后，只拿它骑过二十帧的短带；台账最宽的那条证人【P142a】仍是满仪表上场——拆掉 `read_paddle` 停在 `$4225` 抄 `Y`、尾巴与锁存再读 `X`/`A`、开局那对计数干脆硬写 `[0, 150]`。于是它证的是**移动闸门与板子一致**，证不了**板子是不是域的输入源**：那条带上机器同时是 oracle 和仪表。新证人 `a_whole_life_rides_on_derived_counts_alone` 把同一套 port 计划重骑一遍：融合层**全程开着**，逐帧谓词只有 `MAIN`/`KEYLOOP`，每帧喂给域的 `paddle_count` 由 `read_paddle_count_in_window((port × PADDLE_SCALE).floor())` 导出，而**读哪根 port 由域自己的 `paddle_num` 决定**——两个模型一旦对 `$42DE` 不一致，那一帧喂的就是错 port 的数，同一帧立刻红。结果 734 个边界全程 `diff_fields` 空＋整页 8,192 字节相同，且 P142a 量到的列**逐对复现**：尾巴 `[(0,0),(1,75)]`、重启帧 `(1,75)`、死亡帧 `(1,150)`、新命十对 `[(0,0),(1,150)×3,(1,25)×3,(1,200)×3]`、以及原本硬写的开局 `[0,150]`（现在由 `count_of(0.0)`/`count_of(0.60)` 算出）。牙三条：`count_of` 对 `0.0/0.10/0.60/0.80` 给出 `[0, 25, 150, 200]`（读数模型没退化成常数）、派生开局对等于 P142a 硬写的那对、`read_paddle_value(派生的尾巴计数)` 仍等于 `$40DD` 的 `A`。**唯一剩下的那次 CPU 读是"先算后看"的预言**：`$40DD` 的 `X`/`A` 被断言之前一行，`A` 已经由域自己的归一化算出来了——它是证人，不是输入源。**这句对第 5 节的判断**：`port 位置 → 总线窗口 → 计数 → 归一化角 → 移动闸门` 这五段第一次在**一条完整命**（含死亡、key loop 驻停、重载尾巴、重启、第二次命）的尺度上全部落在域内，机器在这条命里只被要求**报状态与画面**。这正是"去模拟器"的终局形状，而它现在有了整命尺度的证人；剩下的差别只是"这条命的 port 计划是我摆的"。**本批不证明**：只这一套 port 计划、只这一条死法（多种子、多命、长程仍无 ⇒ 与 (ii⁗)"第二次死亡与 game over／波次推进的交叉"合起来仍是同一条呆账）；`PADDLE_SCALE` 与 `window / 11` 仍是这台模拟器的常数（(v⁗) 原样，且本批把这条依赖从二十帧扩到 734 帧，天花板饱和 vs 真 6502 `INY` 回绕仍未上板）；键盘与 `$C061`/`$C062` 照旧静止、`device_readings` 的形状 assert 未拆（(iv⁗) 原样）；画法的步长仍只在两端各量一对（(vi⁗) 原样）；**残差一分未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P148a 落地后追加（第二次死亡到了：同一套派生计数跨过第一次重启继续摆 port，第二条命在第 1737 帧同样武装且正在转地死掉；两次重启不可区分，而板子两次都回 key loop 等按 Y——花掉两条命还没有 game over）**：P147a 把一条命骑干净之后，剩下的不是"更长"而是**第二次**：本文件每一条证人都只死一次，所以"重启擦炮并按尾巴重校准"从没被机器看见发生过两次，也没有任何语料说过第二次死之后板子是再进 key loop 还是直接 game over（台账 (ii″)/(ii⁗) 那条呆账）。新证人 `a_second_death_and_the_third_life_also_run_on_derived_counts` 把 `steer_zigzag_port` 的**帧号跨过第一次重启继续数**，于是第二条命被玩家本来就在用的那套计划接着摆，`(port, count)` 全部派生。序列＝命1(721)＋park×2＋重启帧＋命2(1,017)＋park×2＋重启帧＋第三条命 10 帧＝**1,754 个边界**（本台账最宽），融合层全开、零个 `$4225` 停点、零次从 CPU 取数，`diff_fields` 除两次死亡帧那条既有口径外全程为空、整页 8,192 字节全程相同。★**其一，第二次死相与第一次不同**：第 1737 帧板上 `sel=1`、`desired=$0A`、`current=$1F`、`paddle_prev=[$34,$0A]`，离目标 21 格，而第一次是 `$17`/`$23` 差 12 格；两条 `assert_ne!`（帧号与五枚字节都不同）挡住"把第一次印两遍"，另有一条 `sel == 1` 挡住"这条命根本没被转"。★**其二，两次重启不可区分**：同一对派生尾巴 `[(0,0),(1,75)]`、同一个 `$40DD` 锁存 `(FF,2A)`（`read_paddle_value(75)` 仍是先算后看）、重启后同一枚五元组 `(0,$04,$04,0,[$34,$2A])`，而 `assert_ne!` 两次都成立——擦与重校准对**第几次死**都真的发生。★**其三，第三条命的前十列逐字节等于 P142a 为第二条命量到的那十列**（`desired`/`current`/`prev1` 三列与那十对 `(port,count)` 全等）⇒ 重启的产物与死过几次无关，只要尾巴的 port 摆位相同。★**其四，四条 park 全部停在 `KEYLOOP`**：花掉两条命之后板子仍然等按 `Y`，**game over 还没挡在路上**；同时 1,754 个边界上 `$42E0` 难度与分数**恒 0**，这批整命语料仍挂着"难度 0 的形状"那块标签。**这句对第 5 节的判断**：(ii⁗) 那条欠账的"第二次死亡"这半句关闭，剩下的是 **game over 与波次推进**——现在连"结束一局要几条命"都还没有机器读数，而难度恒 0 正是它没被走到的反面证据；(vii⁗) 收窄成"仍然只是一粒种子、一套计划"。**本批不证明**：多种子与不同玩法（所有整命结论都还是单点）；game over 那一屏的字段与画面；键盘与 `$C061`/`$C062` 照旧静止、`device_readings` 形状 assert 未拆；画法的步长仍只在两端各量一对；`PADDLE_SCALE` 与 `window / 11` 仍是这台模拟器的常数（这条依赖又扩 1,020 帧）；**残差一分未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P149a 落地后追加（`$C061`/`$C062` 第一次进整帧差分：玩家自己按出的弹壳在第 91 帧落下一架飞艇，而静止时 720 帧死的板子被按到 1,200 帧才死，现场五枚字节一模一样）**：台账里每一条整帧证人都把两根按钮留在静止，所以"键盘与 `$C061`/`$C062` 照旧静止"这条口径从没动过，P126a–P133a 那句"波次要由玩家**打**出来、而不是测试递过去"一步没走；`domain_button_tests` 那六条只在例程级证过防抖律，没有一条板子带骑过它。新证人 `firing_the_button_buys_the_gun_four_hundred_and_eighty_more_frames` 沿用 P147a 的融合层骑法（零个 `$4225` 停点、计数全派生、port 由**域的** `paddle_num` 选），只从第 20 帧起每 4 帧按一次两根按钮（`$42DE` 在武装前每帧翻转 ⇒ 两个索引一起按，不靠相位），一共 **1,201 个边界**：`diff_fields` 全程为空、整页 8,192 字节全程逐字节相同。★**其一，按压节奏就是机器的节奏**：`check_button_step` 一帧最多被叫三次（`$4135`／`$427D`／`$415C`），`$42D8` 活着就每次烧一格 ⇒ 边界值走 `10、11、12、0`：第四次那一帧帧首还剩 3 格，三次轮询全花在递减上，**这根按键根本没被看见**。★**其二，唤醒顺序就是 find loop 的顺序**：被看见的每次按下唤醒第一枚空闲记录，八位向量走 `[1,0,0,0,…]→[1,1,0,0,…]→[1,1,1,0,…]→[1,1,1,1,0,…]`，被吞掉那一帧明明空着四枚记录而向量原样不动。★**其三，弹壳替玩家做事**：第 91 帧飞艇 census 3→2、破片 0→**12**、`$6CD5/$6CD6` 变 `[8,1]`、分数 `0 → 5`，正是 `ShellTailKind::Flier` 自己的增量；下一帧 `5 → 4` 是这一发自己付的分（`$5E7B JSR $5BE6 reduce_score`）——本台账第一次有"分数在整帧差分上动"。★**其四，这条轴有后果**：同一粒种子同一套计划、按钮全程静止的对照组第 **720** 帧落回 `KEYLOOP`（正是 P142a/P148a 钉的那一相 `(1,$17,$23,1,[$34,$17])`，本批把它当对照重测），按键组第 **1,200** 帧才落回，而现场那五枚字节**逐字节相同**——在这批语料里开枪不改变"怎么死"，只改变"多久才死"（**+480 帧**）。**这句对第 5 节的判断**：那条"键盘与 `$C061`/`$C062` 静止"的旧欠账关闭一半——按钮这根轴已经在整帧差分里面，且它造成的 shell 记录、分数、破片、声音对与画面两边同读；剩下的换成**只剩键盘 `$C000`** 那一半（`device_readings` 的形状 assert 仍未拆），外加一条新口径：**按压节奏仍是测试写的**，没有玩家模型，所以"波次由玩家打出"目前只成立到"时机的来源"这一层。**本批不证明**：按压节奏的派生（玩家模型）；多种子与多计划（1,201 边界仍是一粒种子一套计划）；难度恒 0、波次推进与 game over 都没走到；"一发一分"只在分数 > 0 的那一帧钉到；**残差一分未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P150a 落地后追加（扣扳机的不再是帧号，而是一条读域状态的规则：节奏自己从弹壳的飞行时间里长出来，而 P149a 那个"每 4 帧一发"被证明是机器的天花板不是人的选择）**：P149a 把按钮送进整帧差分，可它自己承认"按压节奏是人写的"——账上每一条整帧证人（P142a/P147a/P148a/P149a）里"什么时候按"都是测试用帧号挑的，P126a–P133a 那句"波次要由玩家打出来"就差这一层。新证人 `a_rule_over_the_guns_own_state_pulls_the_trigger` 把这一帧按不按交给一条规则，规则的输入只有**上一帧边界上的域快照**里两枚状态：`paddle_sel_flag != 0`（炮听手柄的话了）与 `shells` 里 active 的枚数（自己还有几发在飞）——**规则里没有帧号**，连"第一次按在第 5 帧"都是量出来的；骑法整体沿用 P147a 的融合层（计数由 `read_paddle_count_in_window` 导出、port 由域的 `paddle_num` 选），两条律卡在节奏空间的两端，合计 **2,046 个边界**每帧 `diff_fields` 全空＋整页 8,192 字节相同＝本台账最宽的一条。★**其一，节奏是弹壳给的**：只在"自己的弹壳全落场"时才按 ⇒ 八枚记录同时**只活一枚**、发射间隔 19..=25 而众数 **21**、整条命 **29 发**、三次上分各 `+5`（flier 尾）；那个 21 没有任何人选过，它就是这条规则要等的那颗弹壳从出膛到退休的帧数。★**其二，省着打反而早死**：这条命**第 704 帧**落回 `KEYLOOP`，比 P149a 当对照重测的静止组 720 **早 16 帧**，现场却仍是 `(1,$17,$23,1,[$34,$17])`——第一架被自己打下的飞艇放出的那 12 枚破片把命提前收走了；于是 P149a 那句"开枪不改变怎么死、只改变多久才死"要收窄成**"取决于你怎么按"**。★**其三，4 帧是 `$42D8` 的天花板**：另一条律"武装之后一直按着"把第 5 帧到第 1,340 帧**全部按住**仍只出 **284 发**，间隔只有 `{4, 5, 8}`、从不快于 4（12 格 ÷ 一帧最多三次轮询 `$4135`/`$427D`/`$415C`），八枚记录最多同时活 6 枚；这条命活到 **1,340** 帧、现场 `(1,$34,$1B,1,[$34,$34])` 与稀疏律**不同**（`assert_ne` 钉住节奏真的在承重），也比 P149a 人造节奏的 1,200 更晚。★**其四，两条都还挂在同一个形状上**：`$42E0` 恒 0，分数峰值 11／9 而两条都以 0 收尾——29 发要花掉 29 分而只有飞艇尾付 5。**这句对第 5 节的判断**：P149a 留下的那半条"按压节奏仍是测试写的"**关闭**——时机现在出自模型的状态，而下游一切仍是板子的；剩下的换成**这条规则住在测试里而不在域里**（没有 `PlayerPolicy`，前端拿不到一个能跑的"玩家"）与**规则只读两枚状态、不读页面**。**本批不证明**：玩家模型进域与前端接线（后者在写权限之外）；多种子与多计划（两条仍是一粒种子一套计划）；难度／波次推进与 game over；规则"看到"的是枚数不是画面；**残差一分未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。

**——P151a 落地后追加（台账钉了五批的那些死亡帧不再是要背的魔数：死＝引爆帧＋99，而引爆它的是走到炮界列的破坏者，不是任何一次撞击）**：P142a 的 720、P148a 的 1,737、P149a 的 1,200、P150a 的 704 与 1,340 全是"死在第几帧"的形状钉，没有一条说过**为什么是这一帧**；P150a 又量到"省着打反而早死 16 帧"，死因就成了必须问的一件事。新证人 `the_death_the_rides_keep_landing_on_is_one_saboteur_arrival_plus_ninety_nine_frames` 把 P150a 的骑法助手提到模块层（`ride_with_trigger_rule`）并加一枚**引爆边界**见证，跑同样那三条律，每帧仍带全字段差分＋整页 8,192 字节。★**其一，死亡＝引爆＋定时器**：静止／按住／空膛三条的引爆帧是 **621 / 1,241 / 605**，而三条都满足 `death == boom + 99` ⇒ 720 / 1,340 / 704；`$41E8` 在引爆那一帧的边界上恒 `$63`——`explode_gun` 装 `$64`，同一帧尾巴立刻 DEC 一次，边界上永远只能看见 `$63`，再 DEC 99 次那一帧离开 `MAIN` 进 `warm_init`。★**其二，那 14 枚破片是爆炸自己的**：引爆**前一帧活破片 0 枚**、当帧 **14 枚**，全落在第 18-19 列（炮自己占的两列，`ShrapnelSpawn { kind: 4, col_hi: $12, col_lo: $2 }`）——所以破片是结果不是原因；同一帧 fliers/paras/bombs 全 0 又把 `$FF` 的另一个写者 `$6A6D`（炸弹命中腿：它得先把一枚**活**炸弹 retire 掉）排除在外，这批语料 `max_bombs` 确实恒 0。★**其三，凶手是走路的那个**：`$5B28` 恒为 1／2，按住那条的破坏者被抓在**列 16**＝side-1 的炮界列（`sabo_cycle_reseat` 的 `$5993` 出口），静止与空膛两条 side 分别 1／2 而 `$5B29` 读 `$00`（该出口在重播种**之前** return，所以 side 2 的界列 21 这次没拿到正面证人）。**这句对第 5 节的判断**：这条轴从"钉住一个帧号"升级成"能解释一个帧号"——死亡时刻现在是 `引爆 + $63` 的算术，而引爆的触发者是**走到炮跟前的破坏者**；于是"波次要由玩家打出来"下面又压着一层更硬的问题：**玩家要怎么做才不让它走到**（伞兵落地之前是唯一能被弹壳打中的窗口），这条不做，波次推进与 game over 都拿不到——按最便宜的估算，一条命得活过 ~5,000 帧 `$42E0` 才可能第一次 +1。**本批不证明**：一枚活炸弹当引爆者的可能（这批永远等不到炸弹）；side-2 界列 21 的正面证人；玩家怎么拦下破坏者（只答了"为什么死"，没答"怎么活"）；**残差一分未减**（零规则改动，`PIN_FINAL_STATE` 未重钉）；`spkr_toggles` 九笔顺序、`$5EAC` 命中尾、`flier_art` 宽读原样。
**——P152a 落地后追加（"打谁"第一次由模型自己说：只把 port 交给一条瞄准律，空膛律 704→1,282、按住律 1,340→2,033，伞兵第一次被打在半空）**：P151a 把死因答成机制之后，"怎么活"就有了形状——破坏者＝落了地的伞兵，而 `update_shells` 是 `y -= dy`、扇面 49 格竖直分量全为正 ⇒ 弹壳只会往上飞，伞兵落到炮口那一行以下就永远够不着。新证人 `a_player_that_aims_at_what_is_falling_doubles_the_guns_life` 把 `ride_with_trigger_rule` 泛型化成 `ride_with_laws(hand, rule)`，**只换手**、扳机律沿用 P150a 那两条：手读上一帧边界上的实体记录（最低的那个已离机伞兵；没伞才退到最低的飞机），把 `SHELL_DELTA_TABLE` 当**单位扇面**用（49 格合速度都长 256/256，assert 钉住）⇒ 点积最大就是夹角最小，全程无三角函数；port 由 `port_for_angle`（`read_paddle_value` 的逆）**49 格逐格往返**给出；列→像素是 `x_pixel_to_column` 的反向。★手一换，命就长：空膛 704→**1,282**、按住 1,340→**2,033**（367 发、间隔仍 ≥4，`$42D8` 的天花板没被摇动），按住律 **12 次"活伞兵变死＋同帧上分"**（落地不上分，一枚分差把两件事分开），第一只在 f151。★两条瞄准律死在**同一个现场** `(1,$04,$04,1,[$34,$04])`，而 P150a 两条不瞄准的现场互不相同 ⇒ 死亡现场是**手**的指纹，不是扳机的；仍死在 `boom + 99`，并补上了 P151a 缺的 side-2 正面证人（`$5B28`=2、破坏者站在**列 21**）。★没证的部分同样清楚：`$42E0` 全程 0（波次推进要一条命 ~5,000 帧，这里最远 2,033）、律仍住在测试里（域里没有 `PlayerPolicy`，前端跑不出"玩家"）、瞄的是实体记录而非页面、一粒种子、以及手**滞后**——只有 49.8% 的瞄准边界落在要的角度上、最差差 40 格（炮每帧走 4 格）。下一条该量的就是这条滞后值多少帧（提前量＝目标行速度×弹壳飞行帧数），因为它正是 2,033 与那条门槛之间的价钱——门槛是**同一条命不中断地活过 ~4,665 帧**（`$40F0` 一步 768 帧 × 六步到 `$4113` 波次翻转，延迟帧不计数），而不是累计帧数：【P109a】3 种子 × 8,000 帧与【P131a】33,869 个边界都没让 `$42DA` 离开过 0，因为死一次计数器就跟着重启清掉。消极躲避也到不了那里：`fire_shell` 每发扣一分，尾分只由 para 2／flier 5／bomb 25 的命中付，所以分数被钉在零附近的玩家一定先被走到炮跟前的破坏者收走——这条轴只能靠**打得更准**过关。

**——P153a 落地后追加（手学会打提前量：只换准星，一条命从 2,033 买到 5,219 帧——玩家这条轴第一次接到静局带早就量到的那条波次武装线上；而死法换人，装 `$42E8` 的是炸弹自己的引爆尾）**：P152a 留下的是个待定价的问题（手滞后 49.8%／最差 40 格，这条滞后值多少帧），本批只换准星：`lead_the_nearest_threat`＝P152a 的目标挑选＋提前量（目标行＋自己的行速度×弹壳飞行帧数，飞行帧数＝炮口→目标曼哈顿距离÷`PIXELS_PER_FLIGHT_FRAME(=8)`、钳 `0..=40` 帧——这枚常数是测试对着 P150a 量到的 21 帧飞行挑的估式，不是机器弹道积分），挑目标的规则一字不动、零规则改动、域一行未动。★按住律 2,033→**5,219**（＋3,186；37 伞兵／82 飞机／916 发，首次上分 f103，间隔仍 ≥4），**f4,637** 带内第一次 `$42DA=$64`、武装帧读到 `$42EF`=1／`$42DB`=4 正是帧首自己那笔写，带内预算 4 花到 **1**、带内第一枚活炸弹 **f4,922**（同屏最多 2 枚），全程零 `park_*`，带宽 **5,220 个边界**（本台账最宽，每帧 `diff_fields` 全空＋整页 8,192 字节逐字节相同）。★口径写清：这**不是全台账第一次**——【P127a】静局带早在边界 663/432 量到 `$42DA!=0`（0x8ACE/0x291B，峰值恰好 `$64`，写手＝帧首自己的 `$4118-$411D`，同一条命内）、【P128a】钉过那是一次性 latch、**没有下降沿**、【P129a】量到静局 latch 起在第 7,066 帧（0x8ACE，第二条命末尾）与第 **4,637** 帧（0x291B），预算武装 4／游程内最低 2／1／归零 0 次、且早就有活炸弹（`bomb_frames 72～74`、`peak_bombs 1`；见 `QUIET_WAVE_8ACE`／`QUIET_WAVE_291B`），【P132a】用同一笔算术（`3×256×6`＝4,608，延迟帧不推计数器）预测中了那条静局 latch；新的是**玩家自己摇手柄这一系（`domain_paddle_band_tests`，P137a–P152a）第一次有命活过那条线**，而【P109a】（3 种子 × 8,000 帧）／【P131a】（四条带 33,869 边界）在玩家语料上量到的两条否定，跨过其中一条、另一条原样留着：【P109a】那条（`$42DA` 从不离开 0）被本批在玩家摇手柄这条轴上跨过；【P131a】那条（`$42DB` 下落预算从不见底）**没有被推翻**——本条带子预算只花到 1、没归零，`$40C9`→`$40DD` 那条复位链在玩家带子上依然没跑过，`$42E0` 难度仍恒 0。它们先前到不了那条线的机理仍是“一死就重启、计数器跟着清”。归因与互证：V1 只跳够不着的目标反而**早死 818 帧**（2,033→1,215），V2 只换准星买到 ＋3,186 帧，V3 与 V2 死帧差 147 帧却在**同一帧** f4,637 武装、且与【P129a】静局带**同一帧** ⇒ 武装帧归帧首自己的计数器（与 P132a 的预测互相印证），手只决定活不活得到那一帧；P152a 的两条带子补了两枚控制 assert（不提前量的带子 `max_bomber_mode==0` 且 `first_bomb==None`）。★真正全新的机器事件是**死法换人**：P151a 当年只见过 `$5995` 那个“走到炮界列的破坏者”，并专门用“引爆帧上 bomb=0”排除了炸弹那条腿；本批第一次在语料里抓到**炸弹自己的引爆尾**（`bomb_detonation_step` 三笔写里的第三笔；本文档早已按反汇编记过 `$41F9` 尾重装／`$5995` 两个写者）装 `$42E8`——两次（f5,072/f5,120），`5,072＋99＝5,171≠5,219` ⇒ 第一次的 99 帧倒数没走完 ⇒ **死＝最后一次引爆＋99**；两次边界上 `$5B28`/`$5B29` 都是 0 而第一次边界上还有一枚活炸弹，现场 `(1,$04,$04,1,[$34,$04])`→`(1,$18,$18,1,[$34,$18])`。★**本批不证明**：`$42E0` 难度仍全程 0（预算只有 4 这一档；且**没有推翻**【P129a】那句“复位从未被允许”——预算只花到 1、没归零，`$40C9`→`$40DD` 这条链在玩家带子上依然没跑过）；这条律**不躲炸弹**（引爆尾对任何引爆的炸弹都写 `$FF`，不证机器别处还有距离／列门，也不证躲炸弹值多少帧——这条命正是被炸弹收走的）；滞后未愈（49.4%＝1952/3950、最差 34 格——提前量改的是瞄哪里，不是炮转得多快）；一粒种子、一套 `RestartInput`；律住在测试里（域里没有 `PlayerPolicy`）；残差一分未减（`PIN_FINAL_STATE` 未重钉）；瞄的是实体记录不是页面。**这条轴下一条**：给瞄准律加**躲炸弹**这一层（`$42DA` 已武装、预算 4 枚、同屏最多 2 枚）并看难度 `$42E0` 能不能被玩家摸到；同一批整命语料换**第二粒种子**（P147a–P153a 全是 seed 0）；把玩家规则从测试搬进域的最小 **`PlayerPolicy`**（读 `DomainSnapshot` 出 `GunInput`）。

**——P154a 落地后追加（玩家自己把下落预算花到 0（f5,132），帧首一帧之后自己把难度 `$42E0` 抬到 1（f5,133）：本台账第一次不靠递看到这道门开，门是玩家自己的手让它开的）**：P153a 的“没证”第一条留着两件事——`$42E0` 恒 0、【P131a】那条“预算见底”原样留着；本批把这两条一起在玩家摇手柄这条轴上跨了过去。新律 `shoot_the_bombs_first` 只改“先打谁”：先瞄最低的那枚活炸弹（行号最大），炮口以下瞄不着退下一枚，没炸弹时**就是** `lead_the_nearest_threat`；提前量算术抽成共用的 `led_angle`，P153a 那条律逐字节不变（V2 重跑 5,219／916 发／伞兵 37／飞机 82／1952-3950／worst 34 一字不差），零规则改动、域一行未动。★V4 死帧 5,219→**5,282**（＋63）、带宽 **5,283 个边界＝本台账最宽**；`$42DB` 在 **f5,132** 读到 **0**，**f5,133** `$42E0` 0→**1**，同一边界 `$42DA`=0、`$42EF`=0，两张门限表按新难度重装成 entry 1＝**120/100**（常量取自域自己的 `rules::PARA_THRESHOLDS[1]`/`FLIER_THRESHOLDS[1]`，等号钉“表 vs 板子”）。★与旧账同批分清：释放门 `$40BF/$40C9`（相位非 0 **且** 这一波预算花光）是【P129a】量的，其静局带游程内最低 2／1、归零 0 次⇒“复位从未被允许”；【P131a】四条带 33,869 边界 `$42DB` 一次都没为 0；【P132a】第一次看到同形状（第 122 帧难度 1、门限 120/100）靠的是**递**进去的空预算（`Game::park_bomb_drop_budget`＋3 次 poke）——本批**零 poke、零 park**，是玩家自己把预算花到 0（口径：跨过这两条旧否定，不是推翻它们的测量）。机理与直觉反着来：`$42DB` 在投放那一笔就扣、不在落地那一笔扣，打炸弹不省预算，这条律买的是**命**，命一长正好把一波 4 枚投满（`bombs_shot_down.len() + bombs_detonated.len() == 4`，难度 0 那一档的 `(难度+1)*4`）⇒“活得久”和“门被允许一次”是同一件事的两端。★两条新读数：其一，**弹壳能在引爆地板之上把一枚活炸弹从台账里抹掉**——V4 的那枚在 f4,966 行 **137** 之后不再是活的，`bomb_detonation_step` 的第一道门在 `y < 155`（`BOMB_CONTACT_FLOOR`）直接返回、那一支不可能读这条记录，同边界分数 **＋19** 而这一帧既不在 `para_kills` 也不在 `flier_kills`；V2 也抓到一枚（f4,936、行 **34**、同帧 ＋18），说明 P153a 那条律其实也打掉过一枚；三枚引爆记录的行 156/170/171 全 ≥155。★这条归因是**排除法**、不是页面接触证据（没证是弹壳的哪一笔写，也没证 `$6B01` 那一支长什么样）；其二，**躲是躲不掉的**——引爆那一支的门只读行地板（`BOMB_CONTACT_FLOOR`／`BOMB_GUN_FLOOR`）与 `$81` 页接触标志，没有列、没有与炮的距离（只覆盖本台账读过的代码），手柄只能在炸弹落到地板之前够着它，V4 仍死在**最后一次引爆（f5,183）＋99**＝5,282，引爆 f5,054/f5,117/f5,183，同屏活炸弹 2 枚→1 枚，现场 `(1,$10,$10,1,[$34,$10])`。★帧首的两把尺子不换手：武装帧仍 **f4,637**、首枚活炸弹仍 **f4,922**、`$42EF` 最高 5、`$42E3:$42E2` 摸到 `$02FF`——P153a 的“武装帧归帧首自己的计数器”在第三条律上复验；滞后不但没治好还更差：最差角差 **34→52**、on_target 1978/4028（49.1%），伞兵 37、飞机 84、916 发、峰值分 23。★**本批不证明**：难度只到 1（2..5 与 `$40D9` 那句“难度 5 跳过自增”仍没有玩家证人，【P133a】到 5 靠递杠杆）；复位把 `$42EF` 归零⇒这条命里波回不来（≈4,608 帧），【P132a】那句**未推翻**；“没有距离门”只覆盖本台账读过的代码；一粒种子、一套 `RestartInput`；律住在测试里（域里没有 `PlayerPolicy`）；残差一分未减（`PIN_FINAL_STATE` 未重钉）；瞄的仍是实体记录不是页面。**这条轴下一条**：难度 1 的世界（门限 entry 1 已加载 ⇒ 伞兵／飞机节奏变快）——同一条律能否把难度推到 2、并在难度 1 下再走一次波；同一批整命语料换**第二粒种子**（P147a–P154a 全是 seed 0）；把玩家规则从测试搬进域的最小 **`PlayerPolicy`**（读 `DomainSnapshot` 出 `GunInput`）。

**——P155a 落地后追加（波次时钟不随开机骰子走：四颗词 `$0000/$291B/$8ACE/$FFFF` 全在 f4,637 武装、一字不动——被骰子搬走的是落弹和它下游的一切，P154a 那句“首枚炸弹 f4,922”是 seed-0 读数）**：P147a–P154a 每一条手柄整命语料都骑在同一颗开机骰上（seed 0），每批的“没证”都挂着同一句“一粒种子”；这批问的不是“更长”而是一次切分：这些读数里哪一半是时钟（帧首的计数器）、哪一半是骰子（第二颗开机词 `$42E4/$42E5`）。代码只动 `domain_paddle_band_tests.rs`、规则零改动：新 `ride_with_laws_seeded`（旧入口原样转调 seed 0，本文件一条常数都没改，P147a–P154a 默认测试＝回归闸）；seed 装在**开场帧所消费的那份状态**上（`opening_after_keyloop_seeded`，P94b 的缝——事后覆写会让机器与域同时崩），seed-0 分支与 `Game::opening_after_keyloop` 逐字相同、并当场 assert `Game::attract(...).snapshot().rng_state == 0`（不假设）；`Ride` 加 `first_bomb_column`；新默认证人 `a_second_power_on_word_moves_the_dice_not_the_wave_clock`（词 `$291B`＝域里已有的 `RNG_STEP`）；新 `#[ignore]` 探针 `p155_probe_seed_axis`（四颗词，21.7 s）。四颗词的读数（探针实测；每条边界 `diff_fields` 全空＋整页 8,192 字节逐字节相同）：

| 词 | 死亡 | 边界 | 波次武装 | 第一枚活炸弹 | 列 | 预算地板 | `$42E0` | 引爆（帧,行） | 地板上方退役（帧,行,付分） | 现场 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `$0000` | 5,282 | 5,283 | **f4,637** | f4,922 | `$0A` | 0 @ f5,132 | 1 @ f5,133（entry1=120/100） | (5,054,156)(5,117,170)(5,183,171) | (4,966,137,19) | `(1,$10,$10,1,[$34,$10])` |
| `$291B` | 5,258 | 5,259 | **f4,637** | **f5,111** | `$09` | 3 | 无 | (5,159,156) | 无 | `(1,$12,$12,1,[$34,$12])` |
| `$8ACE` | 5,027 | 5,028 | **f4,637** | **f4,796** | `$07` | 2 | 无 | (4,928,156) | (4,806,41,18) | `(1,$26,$26,1,[$34,$26])` |
| `$FFFF` | 5,129 | 5,130 | **f4,637** | **f4,796** | `$07` | 1 | 无 | (5,030,155) | (4,843,151,19)(4,975,86,18) | `(1,$10,$10,1,[$34,$10])` |

★**时钟 vs 骰子**：武装帧 f4,637 四颗词一字不动——【P129a】静局量到过这一帧、【P153a】靠“V2 与 V3 死帧差 147 却同帧武装”推出过这一帧：P153a 是**跨死亡帧同帧武装**，本批是**跨种子同帧武装**，两条轴都指向【P132a】那笔算术（`3×256×6`＝4,608＋29 帧零头，只有进帧首的帧推进计数器）⇒ 波次时钟是帧首自己的计数器，开机骰子搬不动它。被骰子搬走的是落弹与它下游的一切：第一枚活炸弹 f4,922/列 `$0A` → f5,111/列 `$09` → f4,796/列 `$07` ⇒【P154a】的“首枚炸弹 f4,922”是 seed-0 读数不是律；死亡＝最后一次引爆＋99 四颗词都成立（【P151a】的规则不随种子变），四条命带宽 5,027–5,282（255 帧）。★**对【P154a】口径的修正（加严归因，不是推翻）**：词 `$291B` 第一枚引爆 f5,159＋枪的计时表 99＝f5,258 就走完，预算地板只到 3、`$42E0` 一动不动 ⇒ 难度那一步不是“先打炸弹”这条律独自买到的——律买命、词买门；【P154a】自己的数字一位未动，seed 0 仍在默认测试里跑。另有一条跨词新读数：地板上方退役（行 < `BOMB_CONTACT_FLOOR`＝155 时活炸弹记录不再活、同帧付 18–19 分）在四颗词里的三颗都出现（行 137/41/151/86）⇒ P154a 的行 137 不是孤例；仍是排除法归因。★**本批不证明**：①4 颗词不是分布，只证了“不止一个值”；②`$42E4` 是否唯一熵源没证；③难度 ≥2 仍无玩家证人（本批两颗词连 1 都没到）；④律仍住在测试里（域里没有 `PlayerPolicy`）；⑤残差一分未减；⑥瞄的仍是实体记录不是页面；⑦波次的第二轮没有任何一颗词活到 ⇒ 武装帧之后的事仍不可比；⑧“引爆那一支没有列门／距离门”仍只覆盖本台账读过的代码。**这条轴下一条**：更多颗词（把 4 颗变成一条分布，看 5,027–5,282 这条带宽稳不稳）；难度 1 的世界（换词后能否推难度 2）；把玩家规则搬进域的最小 `PlayerPolicy`；★另按用户常令清点并语义化 Rust 里的裸十六进制地址（域里不该有直接十六进制地址／魔数，改用有语义的具名常量与函数——用户定的验收标准之一）。

**——P156a 落地后追加（那枚在触地线以上停止存活的炸弹记录到底被谁清掉：f4,966 整帧只有一笔写 `bomb[*].status`，pc $6010 的弹壳命中尾被机器指认——【P154a】/【P155a】的排除法升级成正面证据，顺带第一次量到帧内顺序**）：【P154a】和【P155a】的“没证”挂着同一句——一枚活炸弹记录在触地线以上不再存活、同帧分数上涨、这一帧不在伞兵也不在飞艇的击杀名单里 ⇒ 只能怪弹壳，而那是**排除法**（`bomb_detonation_step` 第一道门在 `y < 155` 直接返回）。这批把 f4,966 这一帧**逐指令**读了一遍：关掉融合层跑完 **18,053 步**（收在 $40B4 帧首 `MAIN`），把每一笔记录字节的写入连 pc 一起打出来——关融合层是**为了归因**（融合层开着时这一笔写在例程入口里，pc 不区分指令），不是另一种帧语义：跑完之后域的 `tick` 对同一 `GunInput` 仍 `diff_fields` 全空、整页 8,192 字节逐字节相同。★**其一，命中尾的 pc**：整帧只有一笔写任何 `bomb[*].status`——**$6010** `STA $6B51,X`（`TestBombShot_Clash`；A=0 来自 $600E 的 `LDA #$00`，X 仍是被测的那枚炸弹槽号；`DISASSEMBLY.md:3588-3592`），写的正是边界上活着的那枚 slot 1（行 137、列 $14、old_y 132）`0x03→0x00`；行 137 高于触地线 `BOMB_CONTACT_FLOOR`＝$9B＝155 十八行 ⇒ detonation 那一遍根本读不到它。★**其二，命中花掉一发弹壳**：同一帧 $5FBF `STA $42F5,Y`（`UpdateShells_DisableShell`，`DISASSEMBLY.md:3537-3540`）把 `shell[4].active` `0x01→0x00`，下一边界弹壳与炸弹**都不在**（census 少一枚）。★**其三（这条最值钱）：帧内顺序的第一份机器证据**——`old_status` 不是命中尾写的，是 $69FC `STA $6B49,X`（`UpdateBombs_SkipErase`，`DISASSEMBLY.md:4449-4453`）在帧尾从 `status` 镜像来的、**排在命中之后** ⇒ **弹壳段跑在炸弹段之前**，于是两个字节同帧一起归零，下一帧的擦除遍读到 `old_status==0` 直接 `SkipErase`、**不留残影**，而本帧它仍按**旧行**被擦一遍（擦除遍跑时 `old_status` 还活着），此后再不画；整帧对这条记录的写就这两笔，几何与速度档一笔没动——正是“整页逐字节相同”required 的形状。★**口径**：这是对 `sabotage-domain/src/updates.rs` 既有那句的**补集**，不是推翻——那条讲的是“命中发生在炸弹自己的绘制里”（`$6B05 sta $6B51,X` 夹在两次读之间）时 `old_status` 仍按击杀前的值镜像；本批这条轨迹里命中来自弹壳段、在炸弹段之前，所以两个字节一起归零。两条讲的是两条不同的轨迹，`updates.rs` 那句话原样留着。★**其四，`defuse_routines` 中途可切是台账第一次**：此前只在开机时切过（P142a 一路的口径），这批在一条命跑到 f4,966 时切、切完仍逐字段零差＋整页逐字节相同。★**其五，同帧涨分有了数额**：**＋$19**（【P147a】钉的 `ShellTailKind::Bomb`，经 `increase_score_with_screen` 走账，BCD 读回 19），本帧 0→19。★**工程口径**：记录归属只留一份来源——`SHELL_RANGE`/`BOMB_RANGE`/`record_field` 住在布局的主人 `domain_export` 里（＋109 行，纯新增），witness 不再抄第二份布局；顺带修掉一处会误指的名字：`SHELL_RANGE` 走到 $4345 而第八枚弹壳记录止于 $433B，$4340 那对扫描槽孪生字节不属于任何弹壳，现在回答 `None`，而不是编出一个 `shell[8].y_lo`。★**本批不证明**：只这一颗词（`$0000`）、这一条律（炸弹优先）、这一枚退役；命中判据自己的几何（$5FCF 读 `old_x_hi`/`old_y`、爆破读 live 几何）仍是【P154a】的证据，本批没重测；$69FC 那一笔的身份来自反汇编而非本批独立证明；**页面差分残差未减**；律仍住在测试里（域里没有 `PlayerPolicy`）；“弹壳段先于炸弹段”只在**这一帧**被读到，没当成立法。**这条轴下一条**：把这条顺序当成立法之前先在别的帧、别的词上复量；难度 1 的世界里同一条律能否推到 2；更多颗词看 5,027–5,282 这条带宽；把玩家规则搬进域的最小 `PlayerPolicy`；★另按用户常令清点并语义化 Rust 里的裸十六进制地址（本批新写的 pc 一律带例程名与 `DISASSEMBLY.md` 行号，就是这条口径的样子）。

**——P157a 落地后追加（走到炮跟前那枚炸弹是谁清的、死亡倒计时是谁装的：f5,054 一帧里 $6A6F／$6A79／$41F9／$41FC 四个 pc 全对上，【P151a】那句“死＝引爆帧＋99”第一次不再是推算）**：【P156a】只回答了“触地线以上那枚是谁清的”，另一种去向——**走到炮跟前**——还挂在“没证”里，而“死＝引爆帧＋99”两批都没有 pc（【P151a】是域模型推的，【P153a】只看到 `$42E8` 被装过两次）。这批把 f5,054（词 `$0000`／seed 0／炸弹优先那条律）逐指令读一遍：关掉融合层跑完 **20,145 步**、收在 $40B4 帧首 `MAIN`（只为归因，跑完域的 `tick` 对同一 `GunInput` 仍 `diff_fields` 全空＋整页 8,192 字节逐字节相同）。★**其一，谁退役了它**：全帧只有一笔写任何 `bomb[*].status`——pc **$6A6F** `STA $6B51,X`（`UpdateBombs_HitGun`，A=0 来自 $6A6D；`DISASSEMBLY.md:4498-4506`），写的是边界上活着的那枚 slot 1（行 **156**、列 $11、old_y 151）；行 156 与【P156a】的行 137 正好分居触地线 `BOMB_CONTACT_FLOOR`＝155 两侧 ⇒ **两种去向各证一次**，“只能怪弹壳”那句排除法从此不再需要。★**其二（本批主读数），死神的三笔写在同一帧，顺序就是【P151a】那句话的顺序**：引爆尾 `LDA #$FF`/`STA $42E8`（**$6A79**，0x00→0xFF）→ 晚入口读到 $FF 边沿、先 `JSR $6C06` `explode_gun`、再 `LDA #$64`/`STA $42E8`（**$41F9**，0xFF→0x64）→ `DEC $42E8`（**$41FC**，0x64→**0x63**）⇒ 边界上那个 99 是这一帧的**第三次写**，不是算术；`gun[0].destroy_timer` 整帧恰好三笔、值与 pc 逐个对上。★**其三，`old_status` 这一帧一笔都没动**：帧尾镜像 $69FC 跑在可达判据**之前** ⇒ 它留着击杀前的状态，正是 `sabotage-domain/src/updates.rs` 那句 old_status keeps the pre-kill status, because the copy happens before the draw 讲的那条路径；【P156a】那一帧它同帧被一起归零——**两批合起来才是那句话的完整意思**，两条轨迹互为补集，不是推翻。记录这一帧还在动（旧行 $6A57 0x97→0x9c、新行 $6A5E 0x9c→0xa1、速度档 $6A51），三笔都写在可达判据之前 ⇒ 是“走到跟前”不是“被打死”；证人把帧内顺序钉死 motion < reach < arm < reload < tick。引爆**不付分**（13→13，与【P156a】的 ＋$19 是两种去向的另一条分野）；投影侧把 `$42E8` 具名成 `gun[0].destroy_timer`，于是“谁退役记录”与“谁装死亡倒计时”落在同一份日志、同一套名字里（按用户常令，日志里不再出现裸地址）。★**本批的代价（自纠，写进台账）**：`d8b382f` 把**缺省（非测试）构建编坏了**——`cargo check -p sabotage-semantic` 报 `error[E0425]: cannot find value GUN_DESTROY_TIMER`（`domain_export.rs:109`）：脚本把新 const 插在 `#[cfg(test)]` 与 `SHELL_RANGE` 的文档之间，属性落错地方 ⇒ 没挂属性的 `GUN_TIMER_RANGE` 引用了只在测试里存在的常量；漏检是因为那批只跑 `cargo test --lib`（只编测试目标）＋ clippy 的**过滤后**摘要，`grep '^warning:'` 把 `error[E0425]` 一起滤掉。`c421a34` 已修（九个投影条目逐个重挂 `#[cfg(test)]`，文档在前、属性在后），并把 **`cargo check -p sabotage-semantic -p sabotage-domain --all-targets`** 加进本线闸门。★**本批不证明**：一颗词、一条律、一枚引爆；可达判据的两个行阈值（$6A61 的 `#$9B`、$81 读零时 $6A6B 的 `#$AC`）仍是【P153a】的证据，本批只从“新行 0xa1 过 `#$9B` 而不到 `#$AC`”**反推**走的是 `$81` 非零那条边，`$81` 不在观察集；`explode_gun` 往页面上写了什么没动；**残差一分未减**；律仍住在测试里；写 `bomb status` 的静态清单（$5D04 装活值、$69BB 投放、$6010 弹壳段、$6A6F 可达、$6B06 绘制遍内的弹壳检查）里本批只证到两笔发生在真实帧，**$6B06 至今没有任何一帧证人**。

**——P158a 落地后追加（引爆的那枚比被打下来的那枚多花一帧才离开页面：f5,055 边界记录 `[(0,0,0),(1,status=0,old_status=3)]`＝“已经死了、但还留在页面上”，整帧恰好两笔 $69FC 与 $41FC）**：【P157a】读到引爆那一帧，这一批量它的**下一帧**（同一枚骑法、同一颗词），把“这枚记录什么时候离开页面”补齐。★**其一，边界上的形状**：`[(0, 0, 0), (1, 0, 3)]`——`status` 已归零、`old_status` 还留着击杀前的活值 0x03，而同一帧**活名单是空的** ⇒ 台账一路用的“活炸弹”census 看不见它，炸弹段擦除判据（$69E3）读的却是 `old_status` 不是 `status`。★**其二，整帧恰好两笔**：$69FC（【P156a】命过名的帧尾镜像，这次在做另一件事：彻底 retire）把 `bomb[1].old_status` `0x03→0x00`，$41FC `DEC $42E8` `0x63→0x62`；没有第二笔、没有行写、没有速度档写，下一边界两枚槽全 0。★**于是那句话有了机器形状**：**被打下来＝1 帧消失，走到炮跟前＝2 帧**——差别不在绘制代码的装饰，只在**杀掉它那一帧里那两笔写的先后**（【P156a】：命中与镜像同帧，两个字节一起归零，下一帧 `SkipErase`；【P157a】：可达判据跑在镜像之前，`old_status` 带着活值过帧，于是多要求一次擦除）。观察（**不写成因果**）：整帧没有任何弹壳记录字节被写过、分数 13→13——枪刚被换成一枚倒计时；“`$42E8 == 0` 才跑开火那一步”是 `clock.rs` 记着的门，本批没重证。★**闸门口径在这一笔上变了**：`c421a34` 修好【P157a】的 cfg 错位（九个投影条目逐个重挂 `#[cfg(test)]`，文档在前、属性在后），并把 `cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 立成本线闸门——缺省构建与测试构建分开看，不再拿过滤后的 warning 摘要当闸门。★**本批不证明**：一颗词、一条律、一枚引爆的下一帧；**擦除遍是否真把页面上的字节清掉了**没证（`draw_bomb` 写 HIRES，不在观察集里），本批证到的是“这条记录只要求了一次擦除、然后闭嘴”＋整页 8,192 字节与域逐字节相同；**残差一分未减**；律仍住在测试里；没有新规则、没有 `Game::tick()` 长程差分。**这条轴下一条**：★A 把 $6B06 抓进一帧真实骑法（三种退役写者只差这一种）；★B 把观察集扩到页面（画／擦落在哪些字节上）；★C `$81` 接触闩进观察集（把可达判据那条边从反推变成正证）。

**——P159a 落地后追加（候选 A 的答案不是"还没抓到"而是机理、候选 C 的答案是否定的：这一趟骑法丢掉的四枚退役逐帧读完，名册 f4,966 $6010 ＋ f5,054／f5,117／f5,183 全是 $6A6F，$6B06 一笔没有；可 f5,054 这一帧炸弹自己的绘制遍确实摸到了页面上的墨）**：写 `bomb[*].status` 的静态清单共五笔（$5D04 装活值、$69BB 投放、$6010 弹壳段的命中尾、$6A6F 走到炮跟前、$6B06 绘制遍内的弹壳检查），前四笔都在真实帧里露过面，只有 $6B06 只在手工夹具里出现过 ⇒ 候选 A 挂了整整两批。这批换了问法：不再挑一帧，而是把 seed 0／词 `$0000`／炸弹优先那条律／dense 扳机这趟骑法（`boundaries 5283`、`presses 5282`、`shots 916`）**丢掉的全部四枚**逐帧读一遍——四枚正是这一波的下落预算 4（【P154a】的证人钉住这份名册：`retired above the floor [(4966, 137, 19)]`、`at or below [(5054, 156), (5117, 170), (5183, 171)]`）——并把观察集第一次越出记录块：加进 `$007F`（画手这一遍的通行门）与 `$0081`（接触闩），在投影里具名为 `page[0].contact_gate` / `page[0].contact_latch`。★**四帧读数**：f4,966＝$6010 `bomb[1].status 0x03→0x00`、整帧把 `$0081` 抬到 1 的**一笔都没有**（18,053 步、分数 0→19）；f5,054＝$6A6F `0x03→0x00`、抬闩的**恰好一笔：$6ADA**（20,145 步、13→13）；f5,117＝$6A6F、抬闩那笔是 **$62FF**（另一个画手的闩写，17,738 步、23→23）；f5,183＝$6A6F、一笔都没有（17,156 步、23→23）；★`$6B01 STA $431D,X` 与 `$6B06 STA $6B51,X` **四帧里一笔都没出现**，每帧跑完域的 `tick` 对同一 `GunInput` 仍 `diff_fields` 全空＋整页 8,192 字节逐字节相同。★**$6ADA 为什么是关键 pc**：它是 `DrawBomb_CheckComm` 的头（$6AD8 `LDA #$01`／$6ADA `STA $81`），走到它要两个条件同时成立——正在画的这枚精灵有字节从页面上读回来与自己不等（**页面上真有墨**）**且**通行门 `$007F` 是装填状态（擦除遍 $69DB 清零、绘制遍 $6A01 才装填）。f5,054 两条都成立 ⇒ **$6B06 不是死代码**：分支到过、闩抬了、扫描也跑了，只是**扫描没交人**，记录最后仍由 $6A6F 退役。**为什么两条路撞不上（候选 A 的机理答案）**：它们**分先后**——弹壳段跑在炸弹段之前（【P156a】量的），而 `test_bomb_shot`（$5FD1-$6006）拿弹壳比的是炸弹的**旧**几何，行窗口宽到 **4 行**（$5FDC `SBC $6B4F,X`／$5FDF `CMP #$04`）、列容差 **2 字节**（$5FF4 `CMP #$02`），两个画手都看得见的重叠在弹壳段就被吃掉，等炸弹被画出来已经没有重叠可捡。★**候选 C 的裁决是否定**：`$0081` 在真实帧里每帧被写两百多笔（f5,054 整帧两枚零页字节合计 **329 笔**：$543C 140／$546B 60／$63AA 40／$5F57 33／$540E 28／$5419 11／$62F2 4／$62FF 4／$69DB 1／$69E1 1／$6A41 1／$6A55 1／$6ADA 1），几乎全是分数与杂数图形拿它当草稿纸，`$007F` 同样被弹壳段（$5F2B 把弹壳自己的行号留在里面、$5F57 逐行退）、$62F2／$63AA、炸弹段共用 ⇒ **"闩起来了"不是证人，pc 才是**；f5,117 就是反面教材（闩抬到 1，抬它的是 $62FF，与炸弹绘制遍无关）。★**顺带钉一个数字**：f5,117 那枚引爆落在**炮已经是一枚倒计时的中途**——$6A79 装 `$FF` 那一笔的旧值是 **0x25**（f5,054 那枚是 0x00），晚入口仍把它重装成 `$64` 再 DEC（$41F9→$41FC），且**不付分**（23→23）；机理留给下一批。★**本批自己的坑**：`Ride` 的 `bombs_shot_down`／`bombs_detonated` 记的是**动手那一帧**而不是"发现那一帧"，第一次按后者去读，四帧全部读早一帧、一笔可归因的写都没抓到——off-by-one 就是这样暴露的（`p159_kill_frames` 的注释写明了）。**这条轴下一条**：★D（新增，最直接）把绘制遍扫描那三条判据的输入进观察集（$77 行、$7A/$7B 保存的 X/Y、$7C 像素掩码、扫描窗 `active` 与孪生字节），回答"**为什么没交人**"；★A 只算**部分推进**（到达条件已证，差的只剩扫描交人）；★B 把观察集扩到页面仍开；**本批不证明**：扫描没交人的原因、页面字节层面（HIRES 不在观察集里）、$69FC 镜像身份（仍只来自反汇编）、可达判据读 `$0081` 那一支（仍是反推）；一颗词、一条律、一枚骑法；**残差一分未减**；没有新规则、没有 `Game::tick()` 长程差分、律仍住在测试里。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标都干净、`cargo test -p sabotage-semantic --lib` **541 passed / 29 ignored**（约 129 s）、`cargo test -p sabotage-domain` **391 passed**（4.95 s）、手柄快检 **二十三条 11.07 s**（新增证人自带两次整程骑法，＋5.4 s，代价写在证人的文档注释里）。代码 `90607a4`（父 `9960328`＝DD2 线那一笔）。

**——P160a 落地后追加（★把 P159a 那句“整帧把闩抬到 1 的恰好一笔”精确化：f5,054 这一帧 `$6ADA` 在帧里执行 6 次＝绘制遍扫描跑的遍数、接触闩这个字节只在第一次被从 0 抬到 1；扫描跑了 6 遍 × 8 槽＝48 次访问，没有一次被记成凶手——每一槽要么空槽当场退、要么死在 `$6AE7 CPY $77` 行对不上 ⇒ 候选 D 收掉）**：P159a 证到 `DrawBomb_CheckComm` 的到达条件（`$6ADA` 跑到、闩抬起、扫描跑了、只是没交人），差的是“扫描到底比了什么、为什么没交人”——这三条判据（这一槽活不活？行对不对？字节列／像素掩码对不对？）的输入从来不在观察集里，逐字节差分永远看不见它们。这批给 `p156_trace_frame_watched` 加一个每步执行前的 `tap`（拿 `machine`／`pc`／`step` 回调，旧调用点传空闭包），把这一遍扫描整个读下来，并按用户常令把判据 pc 与扫描窗布局具名（`SCAN_GATE_ROW_PC`／`SCAN_GATE_COLUMN_PC`／`SCAN_GATE_PIXEL_PC`／`SCAN_KILL_PC`、`DRAW_PASS_LATCH_STORE_PC`／`DRAW_PASS_RETIRE_PC`、`SHELL_SCAN_STRIDE`＝5、`SHELL_SCAN_BASE`／`SHELL_SCAN_TWIN_BASE`、`XC_TO_BYTE_TABLE`／`XC_TO_PIXEL_TABLE`、`SCAN_ROW_ZP`／`SCAN_BYTE_ZP`／`SCAN_MASK_ZP`），证人 `p160_the_draw_pass_scan_runs_every_pass_and_nominates_no_one`、探针 `p160_probe_what_the_draw_pass_scan_compared`。★**读数（f5,054，20,145 步）**：`$6ADA` 执行 **6 次**（首次步号 4,097），扫描本体（`$6AE2`–`$6B0F`）跑 **6 遍 × 8 槽＝48 次访问**；判决＝空槽第一关退 6 次（slot 5 的 `$42F5,X` 读到 0）＋行对不上第二关退 42 次，**没有一次走到列关／像素关**。每一遍脚下那一行在 0x9e／0x9f／0xa0 之间挪，八个槽的扫描行是 0x95／0xf1／0x48／0x01／0xff／0x6c／0xc5／0x50——没有一个相等；离命中最近的 slot 0 过了列关（列表 0x11＝字节 0x11）、某些掩码下像素 0x10 AND 0xbe＝0x10 非零，可先死在行关（0x95 ≠ 0x9e）。扫描不交人 ⇒ `$6B01`／`$6B06` 一笔没跑，记录仍由 `$6A6F`（步 4,768）退役。★**勘正（方法论）**：`$6ADA` 执行 6 次＝遍数，但 `$0081` 只被从 0 抬到 1 一次——P159a 的断言本身没错（`raises` 读的是逐字节 diff，只报“字节动了”），是“写了几次”与“改动了几次”被并成了一句；已把两处注释与 `P160Scan::latch_stores` 文档改成两个数分开立，并把“每摸到一次墨扫描就跑一遍”写进口径。★**对照帧 f4,966**（弹壳先吃掉那一帧）：`$6ADA` 执行 **0 次**、扫描 **0 遍**、闩从没抬起 ⇒ 绘制遍连 `CheckComm` 分支都没进；f5,117／f5,183 同样 0 次 0 遍 ⇒ “绘制遍摸到墨、扫描才跑”这条因果三帧钉牢。★**扫描按 5 字节一槽看同一块内存、记录按 9 字节一条，同一个字节在两个视图里落在不同字段上**——这是机器自己的怪癖，域里 `BombScanWindow::from_shell_records` 已复刻，本批把它的 pc 级证据补上。★**候选 D 收掉**（扫描三条判据的输入已进观察集，答案是每遍每一槽都死在行判据）；★A 仍差“扫描在某个词／某个几何上真交人”才有 `$6B06` 的真实帧证人。**本批不证明**：只 seed 0／这一趟／这两帧，别的词、难度 1、更多颗的世界里扫描会不会真交人没碰；页面字节层面仍没证（扫描读的是零页判据对象与扫描窗，HIRES 本身不在观察集里，候选 B 原样挂着）；slot 0“若行也对会怎样”没验（行关在它前面先退）；**残差一分未减**，没有新规则、没有 `Game::tick()` 长程差分、律仍住在测试里。**闸门**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标都干净、`cargo test -p sabotage-semantic --lib` **542 passed / 30 ignored**、`cargo test -p sabotage-domain` **391 passed**、手柄快检 **二十四条 10.85 s**（新增证人自带两次整程骑法，单独约 10.4 s，代价写在证人的文档注释里）。代码 `9193950`（父 `919d668`＝DD2 线那一笔）。


中期：若出现第 2 节的触发条件，按第 5 节从“状态快照 + 只读镜像”开始，
先证明字段映射，再迁移规则。

长期：`sabotage-domain` 与 `sabotage-semantic` 并存——前者回答“游戏是什么”，
后者回答“原程序在 Apple II 上如何运行”。两者共享证据与夹具，不共享实现。

**——P161a/P161b 落地后追加（★一次横向移动，不是新的机器事实：把"玩家这条律"从测试 harness 搬进域，两处实现变一处；等价性用【P153a】那张四律表逐字复算验收）**：这批的动因是用户对完成度的判断——真正难的部分已经从"还原单条机器指令"转向"系统集成与一致性验证"，而"玩家"此前**只存在于测试里**：`muzzle_at`／`flight_vector`／`column_centre_pixel`／`angle_aimed_at`／`led_angle`／`aim_at_the_nearest_threat`／`lead_the_nearest_threat`／`shoot_the_bombs_first` 连同扇面表 `ANGLES_AIMABLE` 与提前量常量 `PIXELS_PER_FLIGHT_FRAME`/`MAX_LEAD_FRAMES` 全是 `domain_paddle_band_tests.rs` 的私有 `fn`，一个想跑域的前端无从调用。★**P161a＝纯新增** `sabotage-domain/src/player_policy.rs`：`BoundarySight`（一帧边界上手上可读的全部东西——炮口角＋三堆下落物的 column/row/row_change；**没有帧号**，因为能看见帧号的手可以背剧本而不是反应，而本线的骑行就是为了区分这两者）、`SightedObject`、`ScreenPoint`、`FlightVector`（8.8 对，`screen_dy()` 是它在屏幕坐标下的行增量）、`muzzle_at`/`flight_vector`/`column_centre_pixel`/`angle_aimed_at`/`lead_flight_frames`/`crosshair_led_for`/`angle_led_at`/`nearest_threat` 与三条律，常量全部具名（`GUN_ANGLE_MIN`/`GUN_ANGLE_MAX`、`PIXELS_PER_COLUMN`、`COLUMN_AIM_OFFSET`、`LEAD_PIXELS_PER_FLIGHT_FRAME`、`LEAD_MAX_FLIGHT_FRAMES`、`SHELL_VECTOR_BYTES` 与 `DELTA_DY_LO/HI`/`DELTA_DX_LO/HI`——域里那处 `angle*4`／`+2`／`+3` 的裸偏移算术从此有名字）。★**12 条单元证人钉住这条律的形状**：炮口只认 `4..=52`（`0` 正是 `explode_gun` 给报废炮停的那个值），角 4/27/52 的炮口是 `(139,164)`/`(127,156)`/`(112,164)`；扇面 49 档**每一档 dy∈[44,256] 全为正**（⇒屏幕上全向上）且 dx 从 252 **单调降**到 −252；`|v|²∈[65312,65825]`；正上方一律要 **27**（平分处第一个取大者）；正下方永不可达；提前量 8 像素/帧、40 帧封顶、准星夹回 `[0,191]`；最近威胁＝最低伞兵、无伞兵退最低飞机、同排行**取后一条**（`max_by_key` 的读法，故意保留不另推）；炸弹律取"最低的可打到的那颗"、同排行取**前一条**、一颗都打不到时它就是提前量律。★**两条被旧注释掩盖的话被证人改口**：① 旧注释说"每个可达条目都是 256/256 长"，实测是 `|v|²∈[65312,65825]`，即 256 的 **±1 字节内**（255.56～256.56，差 <0.4%）——"最大化点积就是最大化余弦"因此是**近似**诚实而不是严格成立，注释与文档已按实数写；② 旧注释说"已经在炮口线以下的炸弹瞄不到"，实际 `angle_aimed_at` 是**方向判据不是距离判据**：正下方永不可达（扇面全向上），但横向足够远时略低于炮口的行**仍可打**（证人留了正例 `pixel+100, row+6`）。★**P161b＝收口**：harness 那份实现删除，改成同签名适配器（`DomainSight` 只做字段对字段搬运，骑乘仍递 `&HandView`），扇面遍历改走 `aimable_angles()`，V3 那 11 行手写 travel/rise/frames/clamp 的内联准星改调用 `led_angle`——同一个准星从此只有一个出处。★**等价性的量法**：`#[ignore]` 的四律对照探针 `p153_probe_sharper_hand` 重跑，四个数与【P153a】记在文档里的表**逐字相同**——V0 lowest 死亡 **2,033**、V1 reachable-only **1,215**、V2 lead **5,219**（bomber phase **f4,637**、first live bomb **f4,922**）、V3 both **5,072**（**f4,637**、**f4,838**），死亡画面指纹、para/flier 击杀数、arms 序列全在原地；承重断言（帧数、band 宽度、武装帧、活弹普查数）一条没动。**本批不证明**：律的**收益**没被重新度量（本批只要求数字不动，不要求变好）；`Game::tick()` 仍不吃 `BoundarySight`，trigger（哪一帧按下）仍只在测试里，`Command.port` 那个 paddle 端口浮点数仍在 harness；**残差一分未减**，页面层面（候选 B）与 `$6B06` 的真实帧证人（候选 A）原样挂着。**顺带核对用户提的文档维护项**：`screen.rs` 顶部已无 "160-byte pair" 旧注释，现文为 "the **192**-byte pair at `$4D5E`/`$4E1E`"，其余 `160` 只出现在【P73a】那段"160 曾是错的"的勘误史与 `// +160` 行组标记里，`grep '160-byte'` 为空 ⇒ 无需再动。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标都干净、`cargo test -p sabotage-semantic --lib` **542 passed / 30 ignored**（129 s，一条没动）、`cargo test -p sabotage-domain` **403 passed**（原 391 ＋ 新 12，4.53 s）、手柄快检 **二十四条 / 八探针 21.30 s**、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、no-bare-address 闸门对 `player_policy.rs` 读到 **0** 个裸点。**下一条（同一轴线，最直接）**：给域一个 `DomainSnapshot → BoundarySight` 的读数口，再让 `Game::tick()` 吃一个策略，使"玩家"成为前端可跑的东西；trigger 进域是它的配套（否则域能瞄但不能开火）。代码 `5206122`（P161a）／`9664019`（P161b，父＝那一笔的 P161a）。
**——P162a/P162b 落地后追加（★"边界上看到什么"从此由域自己回答：`DomainSnapshot::boundary_sighting()` ＋ 角度↔paddle 计数互逆；P162b 把骑行的三份自投影换成域的那一份，全仓只剩一处投影）**：P161b 之后律住进了域，但** sight 的生产者仍只有测试 harness**——`domain_paddle_band_tests.rs` 在两条骑行里各写了一份"从快照 records 挑出可打目标"的循环，再把结果重新编码成 `DomainSight` 交给律。这是两份会各自老化的代码：任何一侧改动过滤器（比如把负数倒数槽算成目标、或炸弹列换了字段），骑行照样全绿，而前端拿到的却是另一个世界。★**P162a＝域侧**：`DomainSnapshot::boundary_sighting() -> Sighting`（拥有记录的读观，`sight()` 借出去给律、`aim_with(law)` 是前端唯一需要的一call），三条过滤器是台账读数而非权宜——para 只在真离机后算数（`is_active() && (is_chute() || is_freefall())`）、`row_change` 取自每条记录自己的 `old_y` 镜像（于是提前量律永远不必知道下落速度）、炸弹列取 `x_hi`（`$696F` 的 drop gate 直接从投弹飞机的列抄来，故与 `x_pixel_to_column` 同一个列空间）；`input.rs` 把角度↔paddle 的两端补齐成具名函数 `paddle_count_for_angle`／`paddle_window_for_count`（常量 `PADDLE_READING_TOP`/`PADDLE_NORMALIZE_DROP`/`PADDLE_NORMALIZE_CEILING`/`PADDLE_COUNT_SHIFT`/`PADDLE_COUNT_BAND_MID`/`PADDLE_WINDOW_BAND_MID`，`read_paddle_value` 改读同名常量，行为逐条等价、由 542 条骑行兜住）⇒ 前端手里 `角度 → 计数 → 一次性窗口 → 端口位置` 全链闭合，最后一次除法属机器层的 `PADDLE_SCALE`。★**一处读数差被证人钉住而不是被抹平**：角度 0（`explode_gun` 给报废炮停的值）折到地板，域逆元给 226、harness 旧内联给 242，两个计数都读回 `$04`，`the_destroyed_guns_angle_is_answered_with_the_floors_count` 断言"折叠的答案就是地板的计数"。★**P162b＝收口**：`HandView` 不再持有 `gun_angle` ＋三个元组堆，改持有 `Sighting`；两份**逐字节相同**的逐帧重投影换成 `board.boundary_sighting()` 一次调用，开局那份空视图换成 `Sighting::new(GUN_ANGLE_AT_FIRST_BOUNDARY)`（＝`GUN_ANGLE_MIN` 的另一个名字）；桥接结构 `DomainSight`/`sighted()` 删除，sharper-hand 探针的 V1/V3 手写元组堆改用 `SightedObject`；`port_for_angle` 里那六个裸数（`0x34 / +8 / <<2 / +2 / 11 / +5`，正是用户常令要清掉的那类东西）出清，改调域的逆元。★**等价性的量法沿用【P153a】那张表**：`p153_probe_sharper_hand` 重跑，四个数与文档记录**逐字相同**——V0 lowest **2,033**、V1 reachable-only **1,215**、V2 lead **5,219**（bomber phase **f4,637**、first live bomb **f4,922**）、V3 both **5,072**（**f4,637**、**f4,838**），且死亡画面指纹 `(f,(1,$18,$18,1,[$34,$18]))` 一类、para/flier 击杀数（V2 是 37/82、V3 是 38/75）、shots 数、`arms` 序列、`boom_detail` 全在原地 ⇒ 换投影源这件事对 ride 是**零观测差异**，这才是"两处实现本是一处"的证明。★**这条轴的意义**：域从此能自己回答"这一帧边界上有什么"，前端不必再有模拟器才能瞄准——`Game::tick()` 吃策略的前置条件已经齐了。**本批不证明**：`Game::tick()` 仍不吃 `BoundarySight`；**trigger（哪一帧按下）仍只在 harness**，域能瞄不能开火；`Command.port` 那个 paddle 端口浮点数仍在 harness；`Sighting` 拥有 `Vec`（8+4+2 槽上限）所以逐帧构造，这个代价没量过；律的**收益**没被重新度量（本批只要求数字不动）；**残差一分未减**——候选 B（HIRES 页面进观察集）与候选 A（`$6B06` 的真实帧证人）原样挂着。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标干净、`cargo test -p sabotage-domain` **409 passed**（原 408 ＋ 新 1）、`cargo test -p sabotage-semantic --lib` **542 passed / 30 ignored**（130 s，一条没动）、手柄快检 **二十四条 / 八探针 11.05 s**、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、no-bare-address 闸门对 `player_policy.rs` 仍读到 **0** 个裸点。**下一条（同一轴线）**：`Game::tick_with_policy`——域在一帧内替玩家产出 `GunInput`，配套把 trigger 搬进域；另一条同样直接的是用户优先项（P71 页面新鲜度证据 ＋ 炸弹的擦除遍／绘制遍／碰撞真正进帧模型），它衡量的量不同：接进去以后页面差分里的残差要**减少**。**代码** `da2683e`（P162a）／`0c93968`（P162b）。

**——P163a/P163b 落地后追加（★玩家进域：trigger 从此有名字，`Game::tick_with_policy` 成为前端入口；一条**没有模拟器的骑行**逐字复现板子上记下的十个读数——"域＝板子"从蕴含变成观测）**：P150a 那批自己在文档末尾写过"the rule lives in the harness, not in the domain — there is still no `PlayerPolicy` for a frontend to run"，P161a 的模块注释也明写"not the trigger … it has no domain home yet"。这两句话本批一起删掉。★**P163a＝域侧**：`TriggerSight{gun_under_paddle_control, shells_in_flight}`（与 `BoundarySight` 一样**故意没有帧号**——P150a 的要点就是按下来自模型状态而不是测试用来写波的计数器）、两条量过的律 `press_while_steerable`（按住）／`press_when_chamber_clear`（空膛）、`DomainSnapshot::trigger_sight()`（同一个边界上的第二问，census 用 `Shell::is_active`），以及 `policy_input_for`／`Game::policy_input`／`Game::tick_with_policy(aim, trigger) -> GunInput`（读两次边界、两条律回答、用它自己产出的输入跑一帧，并把那输入**交回去**而不是让调用方事后猜）。接线具名三个：`STEERING_PADDLE`（手在端口 1；`$42DE` 在 `$4094-$40A9` 的 reload tail 里 0/1 交替 ⇒ 问角只落在**隔一帧**）、`PADDLE_COUNT_AT_REST`、`KEYBOARD_AT_REST`。★**三条读数被证人钉住，都是给接手者的陷阱**：① `read_paddle_value(0) = $34`——**静置的端口是"手推到扇面顶端"，不是"没有手"**；② 开局缝把 `$42DE` 留在 0 ⇒ 第一帧轮到静置端口 ⇒ 那一帧读回 `$34` 而不是"保持"，无论律问什么（这条是写证人时才发现的，原以为会读回保持）；③ 膛里还有一发自己的弹时两条扳机律分岔——1,340 与 704 的区别**仅此一条**。★**P163b＝观测**：`domain_ride_with_policy` 只构造 `Game`，开局缝之后每一帧都是 `tick_with_policy`，现场没有 `SemanticMachine`、没有端口浮点数、没有 6502 对象；三律 × 按住律的四个读数加空膛律的死亡帧，**十个数与板子记录逐字相同**——`aim_at_nearest_threat`（【P152a】）**2,033**／**1,598**／**791**／**40**；`lead_nearest_threat`（【P153a】 V2）**5,219**／**3,950**／**1,952**／**34**；`shoot_bombs_first`（【P154a】 V4）**5,282**（板子 boundaries 5,283）／**4,028**／**1,978**／**52**；再加空膛律 **1,282**。此前这些数关于域只是**蕴含**：要靠板子旁边再跑一份域、每个边界 assert `diff_fields` 空 ＋ 整页 8,192 字节相等。★**方法论收获（值得单独记）**：`on_target`／`worst_error` 的记分**晚一帧**（f−1 问的角对 f 落定的炮角），frame 0 不计（开局缝吃掉那帧的输入，手还没看见东西）。第一次实现没加这个时差，`on_target` 读成 **943** 而板子是 **791**——也就是说这类偏差**只会安静地改变统计量，不会让任何断言失败**；凡引用这一类数，必须连口径（哪个帧的 ask 对哪个帧的角）一起引。★**这条轴在整体里的位置**：用户列的五个关口中 #1（画手进帧循环）与 #4（完整 `Game::tick()` 差分）都以"玩家模型能进域帧循环"为前提，#5（长程／独立运行）则以"会话不需要模拟器"为前提——本批是 #5 的第一块砖：**5,282 帧的玩家会话，全程没有 6502**。★**本批不证明**：复现的是**终点与统计量**，不是逐帧轨迹——两趟域内骑行之间没有逐帧对过页面／快照（板子那侧的逐帧等价是配对骑行早就 assert 过的事）；律的**收益**没有重新度量（十个数全部是旧读数，本批只要求它们不动）；`trigger` 仍只是一个 bool（长按／短按、键码形状都没进来），且 harness 仍能绕过 `tick_with_policy` 自己造 `GunInput`；`policy_input` 依赖 `STEERING_PADDLE` 这条**接线事实**而非游戏规则，换端口接线就要换常量；**残差一分未减**——候选 A（`$6B06` 的真实帧证人）与候选 B（HIRES 页面进观察集）原样挂着。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo test -p sabotage-domain` **413 passed**（409＋4）、`cargo test -p sabotage-semantic --lib` **543 passed / 31 ignored**（129 s，本批 ＋1 条 ＋1 探针）、手柄快检 **二十五条 / 九探针 11.16 s**、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、no-bare-address ratchet 对 `player_policy.rs` 仍读到 **0**。**下一条两条都在账上**：（甲）让 `trigger` 进 `Game::tick()` 成为**唯一入口**并把"按下哪一帧"做成状态，使 harness 无从绕过；（乙）用户优先项——把炸弹的擦除遍／绘制遍／碰撞真正接入帧模型，并且**用页面残差是否减少当验收量**，而不是再补一条孤立证人。**代码** `b057752`（P163a）／`c36dc67`（P163b，父＝那一笔的 P163a）。

**——P164a 落地后追加（★玩家住在域里、板子照跑：驾驶 6502 的那个 paddle 计数由域自己造，长程逐帧整页相同；并把这条结论从"只有台账读数的 seed 0"推到 1–5——其中两趟是 10k 帧的会话）**：【P163b】的无模拟器骑行证的是"这条命不需要 6502 也能跑出来"，但它反过来的那一半没证：**域造出来的那个计数，模拟器的 paddle one-shot 到底答不答**——此前喂给机器的端口一直由 harness 从角度算（`port_for_angle`），域只负责"想打哪儿"。这批把驾驶权交出去：新骑行 `ride_with_domain_policy_seeded` 每帧的 ask 取 `game.snapshot().boundary_sighting().aim_with(law)`、press 取 `trigger(&game.snapshot().trigger_sight())`、整帧 `GunInput` 由 `Game::policy_input`（＝`tick_with_policy` 内部用的那一个，拆成两步只因为板子要在域消费它之前拿到同一份）给出，而 6502 拿到的端口是 `port_for_count(input.paddle_count)`＝域的 `paddle_window_for_count` ÷ `PADDLE_SCALE` ⇒ **机器是被一个域发明的数字驾驶的**；`port_for_count` 是 `port_for_angle` 的后半段拆出来复用（前半段的输入从此不再是角度而是计数）。★**为什么这句 assert 值得重复 5,220 次**：每个边界仍旧 `diff_fields` 空 ＋ 整页 8,192 字节逐字节相同（死亡帧的差分必须恰为 `restart_pending: domain=true machine=false` 一条）——一个"域想了但总线答不出"的计数（一次性窗口装不下、`LDA $C061,X` 读回别的东西）会在几帧之内把炮角甩离 ask，当场红。★**读数（seed 0）**：四个数逐字复现【P153a】板子读数 **5,219／3,950／1,952／34** ⇒ 策略不只是域内自洽，而是**对机器可执行**。★**种子轴（这条轴上从来没有台账数字，所以判据换成两趟相等）**：seed 1–5 每颗都跑两趟——板子趟（逐帧 assert）与【P163b】式无模拟器趟——**六项读数逐项相等**：死亡帧／`aimed`／`on_target`／`worst_error`／`presses`／`max_score`。探针 `p164_probe_seeded_lives`（`#[ignore]`，约 41 s）打印的表：1＝**5,072**／4,064／1,956／35／5,072／16；2＝**10,361**／8,482／3,947／36／10,361／31；3＝**10,844**／8,543／4,119／37／10,844／35；4＝5,192／4,192／2,119／39／5,192／21；5＝5,192／3,942／1,977／35／5,192／23。★**这条轴的长度从此不再是 seed 0 一条腿**：seed 2／3 是 10k 帧（≈3 分钟）的会话，板子那侧每个边界整页逐字节对过 ⇒ 本线的逐帧差分最长一条从 5,282 帧推到 **10,844 帧**。seed 1／2 的板子读数钉成常量 `SEED_ONE_DEATH_FRAME`／`SEED_ONE_READINGS`／`SEED_TWO_*`（钉的是板子那趟，因为那趟逐帧 assert 过），两趟相等与绝对值钉桩**同时**留：前者防"两趟一起漂"，后者防"域整体动一下而两边都跟着动"。★**自纠（方法论，值得单独记）**：这批接手时循环里挂着一条**恒真断言** `assert_eq!(board.aimed, board.on_target + (board.aimed - board.on_target))`——它在任何数字下都成立，跑绿不证明任何事，而它当时的位置正好是"种子轴"唯一的断言。换成两趟逐项对账 ＋ 钉桩；口径写进注释：**写 assert 先问"什么值会让它失败"**。★**顺带记下两个不是读数的读数**：① `presses == death_frame` 对每颗种子都成立——`press_while_steerable` 除开局缝那帧外每帧都按 ⇒ 这是这条律的算术恒等，引用时别当独立证据；② seed 4 与 seed 5 死亡帧同为 5,192 而统计量不同，说明死亡帧本身不是充分指纹。★**工程副作用**：`domain_ride_with_policy` 拆出 `domain_ride_with_policy_seeded`，旧名字＝`rng_seed = 0` 那一支（【P163b】十个读数一条没动）。★**本批不证明**：**页面残差一分未减**（候选 A＝`$6B06` 的真实帧证人、候选 B＝HIRES 页面进观察集，原样挂着）；两趟域内骑行之间**仍无逐帧对账**——seed 轴证的是终点六项统计，逐帧等价只存在于板子那侧的 `diff_fields` ＋整页 assert；`trigger` 仍只是一个 bool（账上"甲"项：让它成为 `Game::tick()` 唯一入口并把"哪一帧按下"做成状态，harness 至今仍能绕过 `tick_with_policy` 自造 `GunInput`）；钉桩只覆盖 seed 1／2，3–5 未钉；没有新规则、没有新的机器事实。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo test -p sabotage-domain` **413 passed**、`cargo test -p sabotage-semantic --lib` **544 passed / 32 ignored**（129.14 s，本批 ＋1 证人 ＋1 探针）、手柄快检 **二十六条 / 十探针 23.25 s**（证人自带三趟板子骑行，代价写在文档注释里）、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、no-bare-address ratchet 无新增裸点（新代码全十进制）。**这条轴下一条**：还是用户优先项（乙）——炸弹的擦除遍／绘制遍／碰撞接入帧模型，**验收量＝页面残差减少**，而不是再补一条孤立证人。**代码** `c6741c2`（P164a）。

**——P165a 落地后追加（★`sabotage-semantic` 的裸地址从此有闸门：新增 `ram_map` 注册地址＋按文件预算的 ratchet，生产裸点 995→674、`lib.rs` 归零；并记下这条闸门差点是哑的）**：用户常令是"完全消除 rust 代码里的直接十六进制地址，改为有语义抽象的函数/变量"。`sabotage-domain` 自【P117a】起生产码裸点为 0，但 `sabotage-semantic`（模拟层）一直是"谁想起来谁遵守"——没有任何读数能回答"这一层还剩多少裸地址、有没有人在新增"。★**P165a＝把那句话变成读数**：新证人 `hex_ledger_tests`（5 条）——站点定义抄 domain 那条 `hex_budget_tests`（三位以上 `0x…`、注释与 `#[cfg(test)]` 区外、只有 `const`/`static` 引入语句算命名），并**扩展一处**：本 crate 的布局常量写作 `pub(crate) const`，不认这个写法就会把每一个布局名报成违例。★**"生产文件"由构建事实决定，不由文件名决定**：读 `lib.rs` 的模块声明，取**没挂** `#[cfg(test)]` 的那些＋`lib.rs` 自身；`generated.rs` 按规则豁免（每个 opcode 一个 match 臂，那串数字就是 ISA 本身），但豁免是一张**有证人**的清单——文件必须存在、必须真的还是那份转写，否则红，所以它不会靠堆积长大。★**★方法论（值得单独记，凡写扫描类闸门都要照查）**：计数器按花括号深度跳过 `#[cfg(test)]` 区，而本 crate 的证人声明是**无花括号**的 `#[cfg(test)] mod xxx_tests;`——朴素深度机等不到那对括号，于是**第一条这样的声明之后的每一行都被当成测试码**，闸门静默全绿。第一稿就是用它量出 576，真值是 **674**。已把这条写成证人 `the_counter_survives_a_braceless_cfg_test`，并让计数器把"读了多少文件／多少 named 站点"打进 `eprintln`，使哑闸门自己露形。★**数字**：`semantic_routines`（融合层，逐条复刻 ROM 例程的总线访问）裸点 **986 → 674**，办法是把最高频的 **28** 个地址在 `ram_map` 里各写一次并逐个带 doc（消掉 **312** 个站点）：RNG 字对、HIRES 行高/行低表、声音效果/步进、枪座销毁计时与当前炮角、flier/para/ground/shrapnel 的基址与旧坐标镜像、`PARA_EXTRA_DROP`、`BOMB_STATUS`、`XC_TO_PIXEL_TABLE`、栈页、高低字节掩码；`lib.rs` **9 → 0**（它 hash 走的 HIRES/文本主存窗口、抹码尺寸、FNV-1a 的 prime）；`domain_export` 交出 **16** 个自有字面量给注册表 ⇒ 融合层与 RAM 投影共用的那个地址从此只写一遍。生产文件（不含 `generated.rs`）合计 **995 → 674**。★**剩下的口径**：674 挂在**按文件的预算**上（其余五个生产文件预算＝0），新增内联地址即红、文件变干净须同批把预算调低；另有下限 `named_total >= 198` 防"靠删名字达标"，以及 `the_registry_spells_no_address_twice` 防注册表两个名字指同一地址。★**本批不证明**：**674 个站点仍在原地**——预算只是"不能长大"，不是"已清零"；这一层写错一个数字就是**静默的错误模拟**，所以清零逐条做、不塞进一批；注册表只覆盖最常写坏的那 28 个地址，`domain_export` 其余约 47 个自有字面量还没并进来（本批只并两边都走的那 16 个）；闸门只管本 crate 生产文件，`generated.rs` 的 7,129 个站点与证人文件里的地址不算债（那是它们的工作）。★**没有任何语义变化**：纯改名＋闸门，因此**页面残差一分未减**——候选 A（`$6B06` 的真实帧证人）与候选 B（HIRES 页面进帧内观察集）原样挂着，用户优先项（乙）与账上"甲"项（trigger 成为 `Game::tick()` 唯一入口）都没动。**闸门口径**（改的是模拟层，所以整副电池都跑了）：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo test -p sabotage-domain` **413 passed**、`cargo test -p sabotage-semantic --lib` **549 passed / 32 ignored**（129.68 s，本批 ＋5 条闸门；含逐例程等价电池与全部长程骑行 ⇒ **312 处改名一个行为都没动**）、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条。**下一条**：还是用户优先项（乙）——炸弹的擦除遍／绘制遍／碰撞接入帧模型，**验收量＝页面残差减少**；顺带可按家族继续清 `semantic_routines` 的 674 个裸点并同批下调预算。**代码** `d480d24`（P165a；父＝`14fc8b0`，非本线）。

**——P166a 落地后追加（★候选 A 从"四帧抽样"变成"整条命搜索"：绘制遍自己的击杀存储 `$6B06` 在 5,283 帧里一笔没跑，而同一条命里摸到墨的 `$6ADA` 跑了 **9** 次；并钉住一条测量学陷阱——**融合层骑行里根本看不见这些 pc，全零是假阴性**）**：【P159a】把这笔存储的缺席写成抽样并自己标了边界（"没证：没有任何骑行会通过 `$6B06` 退役炸弹——一个词、一条律、这四帧名册"），【P160a】给出机制（弹壳遍先跑、比的是炸弹的**旧**几何、四行窗口＋两字节列容差，两个遍都看得见的重叠被弹壳遍先吃掉），差的从来都是**一次搜索**。★**搜索的做法**：`p166_search_seeded(seed, fuse)` 把【P154a】那条律（`shoot_bombs_first`＋密按）的整条命逐帧跑完，帧内停止集除了帧首/键循环之外**再加上绘制遍那三笔存储** `$6ADA`／`$6B01`／`$6B06`，每命中一次只多执行一条指令再继续，所以既不会漏也不会靠"某个字节动过"去猜；边界上 `diff_fields` 与整页 8,192 字节 assert 一条不减——"换了个世界去找"会得到和一个真的没有一模一样的沉默。★**读数（seed 0 整条命，5,283 帧）**：`$6ADA`（绘制遍在自己画的精灵底下摸到页面墨）**9 次**、`$6B01`（被扫中的弹壳槽用孪生字节付账）**0 次**、`$6B06`（绘制遍自己退役炸弹记录）**0 次**。9 这个数把旧措辞改口了：**一条命里摸墨很多次，f5,054 只是九次之一**，不是稀客；交人／退役两笔仍为零 ⇒【P160a】的"顺序吃掉重叠"第一次有整程证据而不是一帧推断。★**★测量学（本批最该留下的一条）**：最省事的找法是"把这三个 pc 加进骑行的停止集，然后骑很多条命"——它**回来全零**（八条命、**63,843** 个边界、三笔全 0），而这个零会被读成"`$6B06` 从不执行"，是**假阴性**：融合层把整段 ROM 例程换成手写等价实现，例程内部的 pc 从来不是机器的 `pc`；【P159a】/【P160a】看得见 `$6ADA` 只因为 `p156_trace_frame_watched` 对被追踪那一帧调了 `defuse_routines(true)`。证人 `p166_a_fused_ride_never_sits_on_the_draw_pass_stores_it_is_searching_for` 把陷阱钉成两半（同一条命：融合搜索三笔全 0 ／ 同一生命内 f5,054 的逐条追踪数出 `$6ADA` 多次）⇒ **pc-watch 测的是量具，不是板子**；凡引用"某一帧没跑过 X"，先问跑的是融合还是逐条。★**逐条骑行＝同一条命（顺带的融合层整程等价）**：解除融合后重跑，四条种子死亡帧与融合骑行**逐字相等**（0＝5,282；1／2／3＝10,550／5,696／10,508），这才让"三笔计数是关于板子的"成立；探针 `p166_probe_search_unfused_for_the_draw_pass_kill` 的另一半读数：`$6ADA` 次数 **9／29／3／39**（合计 80 次、32,040 个边界），`$6B01`/`$6B06` 四条命**全 0**。★**代价量过，不贵**：同一条命融合约 8 s、逐条约 14 s ⇒ 为看单条指令只付 **1.7 倍**（约 2.6 ms/帧 对 约 1.5 ms/帧）。★**本批不证明**：没说 `$6B06` **永远**不可能跑——搜的是一条律 × 四个种子，别的打法、难度 1、炸弹直接生成在活弹壳头顶都没搜；没说"扫描那三关判据**就是**它不交人的原因"（`verdicts` 只在 f5,054 那一帧量过，本条命没量）；**页面残差一分未减**——擦除遍／绘制遍写下的页面字节仍在**帧内**观察集之外（候选 B 原样挂着），帧循环与"trigger 成为 `Game::tick()` 唯一入口"（账上"甲"）都没动；本批**一条新机器事实都没加**，改的是"怎么问"和"问了几帧"。**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo test -p sabotage-domain` **413 passed**、`cargo test -p sabotage-semantic --lib` **551 passed / 34 ignored**（130.24 s，本批 ＋2 证人 ＋2 探针；新证人自带一次逐条整程骑行 ≈14 s 与一次融合整程骑行 ≈8 s，代价写在文档注释里）、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、`hex_ledger_tests` 预算未动（新代码全在测试模块内）。**下一条**：同一台"逐条"量具现在能看见以前看不见的东西——候选 B（把擦除遍／绘制遍写下的页面字节搬进**帧内**观察集，验收量＝整帧差分残差减少）比候选 A 更值：A 已经是一条搜索过的否定。**代码** `6c71c02`（P166a；本段为其台账）。

**——P167a 落地后追加（★页面从此进**帧内**观察集：五帧里四帧的帧内页面时间线被逐笔同序复现（58／212／168／198 笔全序），第五帧内容完全相等只差先后，而那 18 笔全部属于枪座底座；★顺手抓到一处**边界证人永远看不见**的错序——飞艇摆动原来写成"擦完十行再画十行"，板子是逐行"擦四笔＋画四笔"交替）**：用户对完成度的判断与优先项都是同一句话——每加一条实体规则就要让它进域帧循环并参与整帧差分，**验收量＝页面残差减少**，而不是再补一条孤立证人；P71 的页面新鲜度与"擦除遍／绘制遍／碰撞进帧模型"也压在同一处。此前本线的整页对账只发生在**边界**（【P147a】起每个边界 8,192 字节逐字节相同），也就是说"一帧之内谁先写哪一笔"从来不在观察集里。★**观察集（域侧）**：`Screen` 多一条 `PageChange{addr, before, after, writer}` 流，只在两个写原语 `xor_draw`／`store_byte` 里记，`before == after` 干脆不入流（否则"读了页面又写回同一个字节"会冒充一次改动），`begin_frame()` 清窗口而武装位保留，未武装时两个原语一次额外动作都没有；`Game::arm_page_change_log()`／`page_changes()` 是前端入口。流是**观察者**：`Screen` 的 `PartialEq` 手写、只比页面，所以它不参与任何相等性，接上它不会改变任何既有断言的语义。`page_stream_tests` 五条单元证人钉住顺序、擦画两笔不合并、零变化不入流、窗口只有一帧、未武装即惰性。★**量具（语义侧）**：`p167_align` 把两条流投到 `(addr, after)` 上，报三个数——**同序前缀**（分歧之前两侧逐笔相同的前缀长度）＋多重集差（域缺／域多）；不比 `before` 是因为它由同址上一次改动决定，比第二次会把一处分歧数成两处。机器侧那条流只能**逐条**取：`defuse_routines(true)` 之后逐指令 `step()`、每步 diff 整页 8,192 字节、把改动归因到刚执行那条指令的 `pc`——【P166a】的教训（融合层看不见例程内部 pc，全零是假阴性）在这里是前置条件而不是 footnote。域侧刻意**不手调任何 pass**，就是边界状态上**一次普通 `Game::tick(input)`**，否则"顺序"是测试排的，比较就没有意义；两侧跑完仍 assert 边界整页相同，这一条同时说明残差的性质是**顺序**而不是内容。★**读数（种子 0，机器改动数＝域改动数＝同序前缀）**：f1,000 **58／58／58**、f4,966 **212／212／212**、f5,054 **258／258／240**、f5,117 **168／168／168**、f5,183 **198／198／198**；`域缺 0`／`域多 0` 在五帧、修正前后**全程成立**。⇒ 四帧的帧内页面时间线**逐笔同序全等**，这比"边界整页相同"强一整档。★**★方法论（本批最该留下的一条）**：飞艇摆动那条错序——域原本先擦完 10 行再画完 10 行，板子的 unrolled block 是每行 `$63BA/$63C5/$63D0/$63DB` 擦四笔紧跟 `$63EB/$63F6/$6401/$640C` 画四笔——**页面终页与存储条数都不变**（XOR 可交换），所以边界整页对账、`diff_fields`、死亡画面指纹**没有任何一条能看见它**，五帧读数里它只表现为同序前缀很小。已写成域侧单元证人 `the_flier_passes_interleave_per_row_rather_than_as_two_whole_passes`（每行八笔：四笔擦的四个**连续列**紧跟四笔画落在**同一批地址**上）。⇒ **边界相同不等于帧内时序相同；顺序必须有专门的流证人**，这也是"把页面搬进帧内"这件事本身的价值，不是顺带修了一个 bug 那么小。★**残差已定位**：f5,054 分岔之后剩下的 18 笔，域侧写手名全为 `gun-base`，机器侧 pc 全为 `$6C43`／`$6C4A`／`$6C51`（各 6 次）——帧内顺序缺口只剩**枪座底座擦除遍排在帧里哪一步**。第一条分岔：机器 `$3AE2<-00`（步 18,409，`pc $6C43`）对域 `$26E2<-00`（`gun-base`），同一列、不同行段。★**本批不证明**：只有**种子 0 的五帧**，跨帧顺序、其他种子、其他关卡阶段都没测（探针 `p167_probe_compare_the_two_inframe_page_streams` 是 `#[ignore]`，约 44 s，帧号写在常量里，扩帧前先算代价）；**没证枪座底座应该排在帧内哪一步**（那是下一批的靶子），也没证这 18 笔的顺序缺口不在别的帧以别的写手出现；页面碰撞与声音**还没接进这条流**，流目前也只是观察者、不参与状态；`trigger` 成为 `Game::tick()` 唯一入口（账上"甲"）仍未动。两条新证人把同序前缀按**下限**钉（`>= 240`），修好枪座底座后它应升到 258，届时请把残差断言一并删掉。★**闸门口径**：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo test -p sabotage-domain` **419 passed**、`cargo test -p sabotage-semantic --lib` **553 passed / 35 ignored**（128.97 s，本批 ＋2 证人 ＋1 探针；两条新帧内证人各约 10 s）、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、`hex_ledger_tests` 预算未动（新代码全在测试模块与域侧具名常量内，域生产文件仍 0 裸点）。★**关键自检**：飞艇重排之后五帧的**改动条数**与**边界整页**全部保持原值（58／212／258／168／198 一字未动）⇒ 这是一次纯粹的**顺序**修正；若哪天它改变了条数，那就不是重排而是改了内容，必须单独解释。**下一条（同一轴，最直接）**：枪座底座擦除遍的帧内位置——修完可能五帧全序；随后把这条流从"五帧抽样"推成骑行级证人（每帧约 10 s，代价要先算再花）。**代码** `db932f0`（P167a；本段为其台账）。

**——P168a 落地后追加（★帧内页面顺序残差**清零**：五帧的帧内页面时间线全部逐笔同序复现（58／212／258／168／198 全序）；缺口是枪座底座那六行走反了方向——机器 `$6C33 ldx #$AE` 起、`$6C54 dex`／`$6C56 cpx #$A9`／`$6C58 bcs` 沿六行**向下**走，第一笔 `$3AE2`，域此前从行 `$A9` 向上走、第一笔 `$26E2`）**：【P167a】把页面搬进帧内观察集之后，五帧里四帧已经全序，唯一的 18 笔残差当场归因到 `gun-base`（机器 pc `$6C43`／`$6C4A`／`$6C51` 各 6 次）。★**读 ROM 而不是猜**：`semantic_routines::draw_gun_base` 那份逐指令转写早就把走向写在那儿——每轮两次 `INY` 之后紧跟两次 `DEY`（⇒**三列留在同一行**），换行靠一次 `DEX`，退出判据 `CPX #$A9`＋`BCS`，X 的轨迹是 `$AE→$AD→$AC→$AB→$AA→$A9` ⇒ **从上往下数第六行才是它最后一笔**。域侧原来写 `GUN_BASE_FIRST_ROW..` 向上，是把"六行的集合"当成了"六行的顺序"。★**这类错为什么只能靠帧内流抓**：18 笔是同一批地址、合并是 XOR、地址互不相同 ⇒ **终页逐字节相同**，于是【P147a】起的边界整页对账、存储条数（恒 18）、死亡画面指纹、页面写手普查**没有一条会红**；这是"边界相同不等于帧内时序相同"的**第二次独立命中**（第一次是飞艇摆动的整块擦画 vs 逐行擦画交替，【P167a】）。★**新增具名常量而不是改数**：`GUN_BASE_WALK_START_ROW = $AE`（doc 写全 `$6C33`／`$6C54`／`$6C56`／`$6C58` 出处与"反向走终页相同"这件事），`GUN_BASE_FIRST_ROW` 保留为窗口上沿——两个端点两个名字，免得"FIRST"再被读成遍历起点。★**读数（种子 0，机器改动数＝域改动数＝同序前缀；域缺 0／域多 0 在修正前后全程成立）**：f1,000 **58／58／58**、f4,966 **212／212／212**、f5,054 **258／258／258**（【P167a】为 258／258／240）、f5,117 **168／168／168**、f5,183 **198／198／198** ⇒ **这五帧的顺序残差为 0**，用户要的验收量（"接入之后残差要减少"）第一次减到零。★**两条证人分工写清**：域侧 `the_gun_base_pass_walks_the_pedestal_downward_from_the_row_it_starts_on` 钉**这一遍内部**的 18 个地址与列掩码；语义侧 `the_frame_that_carried_the_inframe_order_residual_now_replays_in_full` 钉**整帧全序**（f5,054）。二者不可互替：把这一遍整体挪到帧里别的位置，域侧证人照样全绿、语义侧立刻红——这正是"位置"与"遍内顺序"是两个独立自由度的意思。【P167a】那条"残差是顺序不是内容"的钉桩按其自述约定删除（连带 `GUN_BASE_ERASE_STORE_PCS` 常量），不留过期断言。★**性质判定**：本批**没有新增机器事实**——`$AE` 起步与 `dex`／`cpx`／`bcs` 的走向在转写里已存在，改的是**域没照着走**。所以这是**复刻缺口**而不是取证缺口，也就再次说明"帧内流"这种量具的价值不在发现新指令，而在发现**我们已经知道却写错了的东西**。★**本批不证明**：仍只有种子 0 的五帧；跨帧顺序、其他种子、其他关卡阶段未测；页面碰撞与声音尚未接入这条流；`trigger` 成为 `Game::tick()` 唯一入口（账上"甲"）未动；**全序 ≠ 完整**：这五帧里恰好没有别的写手在帧中途读页面，所以"帧内中间态被下一次碰撞读走"这件事仍未被任何证人覆盖。★**闸门口径**：`cargo test -p sabotage-domain` **420 passed**（＋1）、`cargo test -p sabotage-semantic --lib` **553 passed／35 ignored**（134.82 s，条数与上一批相同——换名不换条数）、`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、裸地址闸门未动（域侧新常量具名带 doc，语义侧改动全在测试模块）。★**下一条（同一轴，量具优先）**：把"帧内全序"从五帧抽样推成**一次骑行里逐帧可选追踪**——现在每换一帧都要重新骑到那一帧（每帧约 9 s），改成融合层骑到帧首、只对抽中的帧解除融合追踪再重新融合，一次骑行即可覆盖几十帧；代价算清之后再决定是否把"整条命逐帧"提为 `#[ignore]` 长证人。**代码** `dae56ca`（P168a；本段为其台账）。

**——P169a 落地后追加（★★整条命的**帧内**页面时间线被逐帧逐笔复现：探针扫完 seed 0 那条 5,282 帧的命，**5,281 帧全部全序、664,151 笔页面改动、非全序 0 帧**（204.5 s）；CI 里跑的抽样证人每 250 帧追一帧，**21 帧 2,342 笔同样全序**，只花 6.3 s；顺带把这条量具的成本学钉住——逐步骤整页 diff 必须先一次 memcmp 早退，否则 debug 档追 21 帧要 87.7 s）**：【P167a】把页面搬进帧内、【P168a】把唯一的顺序残差清零之后，留下的问题变成**覆盖面**：那五帧是挑出来的。★**新量具** `p169_ride_tracing_frames`：整条命**骑一次**（融合层，约 1.5 ms/帧），只对抽中的帧临时 `defuse_routines(true)` 逐条追那一帧的帧体、逐步骤取页面改动流，追完立刻恢复融合继续骑——不再是【P167a】那种"每问一帧重新骑到那一帧"（每次约 9 s）。逐条整程只贵 1.7 倍是【P166a】量过的，所以代价从"每帧一次骑行"降成"整条骑行＋抽中帧的逐条帧体"。★**★★全量读数（探针 `p169_probe_every_frame_sweep_of_one_life`，`trace_every = 1`）**：死亡帧 **5,282**、追踪 **5,281** 帧（死亡帧不追：那一帧域的 diff 合法非空 `restart_pending`，本线自【P147a】起所有骑行都停在它之前）、页面改动合计 **664,151** 笔、**非全序 0 帧**、用时 **204.5 s**；最忙的一帧 f2,757 有 **444** 笔，也逐笔同序。⇒ 这条命上"每一帧内部谁先写哪一笔"与板子**逐笔一致**，而不只是每个边界整页一致——页面作为**帧内持续演化的状态**（用户在 P74a 之后提的那个转折）第一次有了整条命级的机器证据。★**CI 证人** `sampled_frames_across_a_whole_life_replay_their_page_writes_in_order`：每 250 帧追一帧 ⇒ **21 帧／2,342 笔全序**，6.3 s；`death == 5_282` 钉住"骑的就是【P154a】V4／【P164a】那条命"（否则样本集是另一个世界），`total >= 2_000` 是**防空转下限**而不是钉桩——它只保证这一批真对过两千笔，抽样被改空会先撞上它。为什么证人只跑抽样而全量留 `#[ignore]`：204.5 s 与电池现有的 130 s 不成比例，而"逐帧"这件事的正确性风险不在覆盖更多帧，而在抽中的帧是否均匀——每 250 帧已经覆盖开局、四堆下落物并行、击杀、退休、结算各阶段。★**★量具成本学（凡写逐步骤观察器都要照查，与【P165a】那条哑闸门教训同级）**：第一版每步 `zip().enumerate()` 扫整页 8,192 字节，追 21 帧要 **87.7 s**；改成"先 `now != previous` 一次 memcmp 早退，只有真往页面写过的那几十到几百步才逐字节定位"，同一批读数 **6.5 s**（**13 倍**），读数一字未变。机理：`cargo test` 跑 unoptimized 档，朴素扫描每帧约 18,000 步 × 8,192 字节全是 debug 码，而切片不等式比较走 `memcmp`。⇒ **在测试档做逐步骤观察，先加一次整窗 memcmp 早退，再谈别的优化**；同理凡"每步观察整个大状态"的量具，成本要先量再花（这条探针 204.5 s 就是这么被接受的，而不是碰运气）。★**本批不证明**：**一条命、一个种子、一条律**——其他种子（含 10k 帧那两条）、难度 1、死亡帧本身都没扫；帧内页面既然全序，真正的下一个问题**仍未证**：**谁在帧中途读这页**（碰撞探测读的是哪一时刻的页面，机器侧读页时刻与域侧探测时刻是否同一刻），以及声音等副作用还没接进这条流；`trigger` 成为 `Game::tick()` 唯一入口（账上"甲"）未动。本批**没有任何语义改动**，域码一行没动。★**闸门口径**：`cargo test -p sabotage-semantic --lib` **554 passed／37 ignored**（128.85 s，＋1 证人 ＋2 探针）、`cargo test -p sabotage-domain` **420 passed**（未动）、`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 干净、`cargo fmt -- --check` 净、`cargo clippy --all-targets` 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条（新代码触发的 `manual_is_multiple_of` 与 `unneeded_late_initialization` 两条已就地修掉）、裸地址闸门未动（新代码全在 `#[cfg(test)]` 模块内）。★**下一条（同一轴，问题已经换了）**：帧内**写**既然已经逐笔对齐，该轮到帧内**读**——把碰撞探测读页的时刻在机器侧钉住（`$5460` 那道门与 `check_fall_hit` 的读页步），与域侧探测看到的页面对照；那条通了，"页面是游戏世界里持续演化的状态"才既有写侧证据也有读侧证据。**代码** `3e2f652`（P169a；本段为其台账）。


**——P170a 落地后追加（帧内「读」的时刻进了对账：弹壳 `$5F70` 的 813 笔读页，两侧落在同一对页面改动之间，而且这 813 笔没有一笔读在页面画完之后）**：P169a 那条"下一条"说到做到——写侧逐笔同序之后，该问读侧。这条轴**已有**四条"探测读到的是哪一页"的证人（【P79a】炸弹 `$81`、【P80a】破片 `$5460`、【P91a】伞兵 `$4C8E`、【P110a】弹壳 `$5F70`），它们的口径都是**折叠读数流**：`(地址, 答开, 页面摘要)` 两侧相等 ⇒ 同样的页、同样的问题、同样的次序。这批问的是那条口径**结构上问不到**的一件事：★**摘要说不出"读发生在帧内哪一步"**——本项目的每一笔绘制都是 XOR，可交换，所以两侧完全可以按不同先后重画同一帧而终页逐字节相同、某一笔读落在哪一页上摘要还恰好相等。这正是【P167a】（飞艇擦画交替）与【P168a】（底座行走方向）在**写**侧抓过的那条律，本批把它搬到**读**上，是本线第三次命中同一族盲区。
★**新量具（域侧，全部 opt-in）**：`shell_probe_position_fold(prev, addr, writes_before_read)` 把"这一笔读之前、本帧已经改了几笔页面"折进流；`ShellReadPositions` 是本帧逐笔位置的窗口（容量 `SHELL_READ_LOG_CAPACITY=192`，装不下的**计数**不静默丢），随 `begin_frame()` 清空，只在探测武装时写；`Game` 侧配 `arm/disarm/reset_shell_probe` 与 `shell_read_positions`。★`disarm` 不是装饰：折叠一笔读要整页摘要，武装着骑完整条命就要为那 5,260 帧不比较的读各折一次——本批第一次跑，P169 那条证人从 6.3 s 涨到 **20.5 s**，改成"只在被追的那一帧武装、读完即 disarm"，两条证人**合跑 6.43 s**。★机器侧的位置不用新钩子：P169 的抽帧循环本来就在逐指令跑，`step_pc == and ($76),Y` 那一步取 `($76),Y` 解析出的页地址与当时已记录的改动笔数即可（三枚具名常量，零裸地址）。
★**读数（seed 0／词 `$0000`／炸弹优先那条律／dense 扳机，死亡帧 5,282，每 250 帧追一帧）**：追踪 21 帧｜读页 **813** 笔｜两侧读数逐帧相等（32/32、48/48、39/39、43/43、40/40……）｜每笔读前面的页面改动笔数**两侧相同**、`首异=None` 全程成立｜★**813 笔全部落在"本帧最后一笔页面改动之前"**——这条命里弹壳没有一次是在页面画完之后才读页的，也就是说这条轴上"帧边界喂一页"没有任何一次是安全的。域侧另有一条不依赖机器的单元证人：位置从 0 起算、一笔擦除把它抬到 1、帧边界把窗口与计数一起归零。
★**本批自己的坑（写下来，因为它伪装成了一条发现）**：第一版跑出**20/21 帧"读位异"**，看着像抓到一条大缺口；真相是 `reset_shell_probe` 逐字段清零，新加的 `position_fold` 漏了一处，于是每条骑法的折叠值一路累加——清掉那行之后 21/21 同。★教训补一条：**给 `Copy` 观察器加字段，必须顺着 `arm`／`disarm`／`reset` 三个入口各走一遍**，与【P164a】"写 assert 先问什么值会让它失败"、【P159a】"名册记的是动手那一帧不是发现那一帧"同族——新观察器自己的口径要先自证，再拿它去证别人。
**本批不证明**：★只有弹壳这一条读页轴——炸弹 `$81`／破片 `$5460`／伞兵 `$4C8E` 三条各自已有 fold 证人，但它们的读时刻**还没接进这条帧内位置流**（破片是纯读门、机器侧本就有 `jsr $534D` 边界钩子，是最便宜的一条）；只 seed 0 一颗词一条律；未抽中的 5,260 帧与死亡帧没看；声音等副作用仍未进这条流；账上"甲"（`trigger` 成为 `Game::tick()` 唯一入口）未动；★**残差一分未减**——本批是观察集扩张，没有改任何规则、也没有 `Game::tick()` 长程逐帧差分。**闸门口径**：`cargo test -p sabotage-domain` **421 passed**（＋1）、`cargo test -p sabotage-semantic --lib` **555 passed / 37 ignored**（130 s）、`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标都干净、`cargo fmt -- --check` 净、clippy（先 `touch` 两个 lib.rs）两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、裸地址预算未动（域生产文件仍 0 裸点，语义侧新增只在测试模块内）。**代码** `bc37a04`（P170a；本段为其台账）。

**——P171a 落地后追加（帧内的读接到第二条轴：破片门 `$5460` 的活问话落在同一对页面改动之间）**：**本批证了什么**：【P170a】那条"一笔读页带着它在本帧写流里的位置进对账"的量具，接上了第二条读页轴——`TestShrapnelColl`（`$5460`）。域侧新增 `gate_probe_position_fold(prev,row,col,writes_before_read)`（tag `'A'`，与弹壳位置流的 `'@'`、以及门自己的读数折 `gate_probe_fold` 三者互不可能看起来相等）＋`GateProbe::position_fold`＋每帧窗口 `Screen::gate_read_positions`（窗口类型统一为 `ReadPositions`：弹壳一个、门一个，共用容量 `READ_LOG_CAPACITY=192`，越界**计数**不静默丢，随 `begin_frame()` 清空）＋`Game::arm/disarm/reset_gate_probe`。机器侧不需要新钩子：【P169a】的抽帧循环本来逐指令跑，认 `$534A JSR $5460` 那一步取 `X`（门窗口行）／`Y`（列）与"本帧已改几笔页面"即可——**门只读不写，所以这一个位置就是它那十笔读页共同的位置**。★证人 `sampled_frames_place_their_gate_calls_between_the_same_page_writes`：seed 0 那条 5,282 帧的命每 250 帧追一帧 ⇒ 21 帧／机器 **294 次**门问话／其中"活"（`$5354 CMP #$03` 之上，答完才会被人读）**67 次**；两侧活问话逐帧笔数相同（5/5、11/11、13/13…）、每次问话前面的页面改动笔数相同（`闸首异=None` 全程）、★**67 次全部落在本帧最后一笔页面改动之前**。**新的形状读数**：两侧的问话数**本就不同**且被钉住了机理——机器对**每一槽**都跑门（`$534A` 先问、`$5354` 后丢），而 `crate::updates` 在同一条地板前短路（先判后问），所以只有"活"这一子集可比；每帧机器恰好问满十四槽（`asked == 21×14`），这条本批第一次被逐帧钉住。**★本批自己的坑（它伪装成一条发现）**：抓点先用了 `$534D`——那是那句 `jsr` 的**返回地址**（`$534D BCS $5362`，也正是【P80a】给这道边界起的名字），此时 `TestShrapnelColl` 早已把 `X` 拿去扫自己的表，于是第一版每帧报的行是一个常数、而列与位置两侧完全相同；改到 `$534A` 之后 21/21 全同。★教训：**要取"某条律发生的时刻"，观察点必须落在动手那条指令上，不是它后面第一条**——与【P159a】"名册记的是动手那一帧不是发现那一帧"同族，但这次栽的是**时刻**不是**帧**。**本批不证明**：★`$81` 炸弹与 `$4C8E` 伞兵两条读页轴仍未接进这条位置流；只 seed 0 一颗词一条律；未抽中的 5,260 帧与死亡帧没看；声音等副作用仍未进这条流；账上"甲"未动；★**残差一分未减**——观察集扩张，零规则改动、无 `Game::tick()` 长程逐帧差分，**整体完成度不因此提高**。**闸门口径**：`cargo test -p sabotage-domain` **423 passed**（＋2）、`cargo test -p sabotage-semantic --lib` **556 passed / 37 ignored**（129 s）、`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标干净、`cargo fmt -- --check` 净、clippy（先 `touch` 两个 lib.rs）两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、裸地址预算未动（域生产文件仍 0 裸点，本批新加的机器侧地址全在测试模块内且各有具名常量）；两条读位证人合跑 **6.48 s**。**代码** `224d653`（P171a；本段为其台账）。

**——P172a 落地后追加（帧内的读接到第三条轴：伞兵画腿 `$4C8E` 的读数落在同一对页面改动之间，而且一枚伞兵的一遍画腿交出的是四个时刻）**：**本批证了什么**：【P170a】（弹壳 `$5F70`）【P171a】（破片门 `$5460`）那条"一笔读页带着它在本帧写流里的位置进对账"的量具，接上了最后一条住在画手内部的读页轴——`DrawParaBody_DrawAndCheck`（`$4C8E`）。域侧新增 `para_probe_position_fold(prev,addr,writes_before_read)`（tag `'B'`，与伞兵读数折 `'P'`、弹壳位置折 `'@'`、门位置折 `'A'` 互不可能看起来相等）＋`ParaGateProbe::position_fold`＋第三个每帧窗口 `Screen::para_read_positions`（沿用 `ReadPositions` 与 `READ_LOG_CAPACITY=192`，越界**计数**不静默丢，随 `begin_frame()` 清空）＋`Game::arm/disarm/reset_para_gate_probe`（★原先只有 `arm`/`reset`，`disarm` 本批补齐——【P170a】的成本律：每折一笔读数要花一次整页摘要）。★**这条轴与前两条的本质差别**：`$5460` 门只读不写，一次调用＝一个时刻；伞兵画腿是**读与自己的 store 交错**——每笔尾 store 之前各读一次页，取位置时它自己这一遍的头几行 store 与更早的尾行 store 已经计入 ⇒ **一枚伞兵的一遍画腿交出四个逐笔递增的位置**，交错本身就是被证的东西。

★**域侧两条不依赖机器的证人**：暗页上一次 chute 画腿的四个位置恰好是 `PARA_CHUTE_MASKS.len()-PARA_PROBE_STORES .. +4`（头行 store 数逐笔加一，读在它门控的那笔 store 之前）／帧边界归零／`reset` 把 `fold` 与 `position_fold` 一起清零（★【P170a】那条"给 `Copy` 观察器加字段要顺着 `arm`/`disarm`/`reset` 各走一遍"的牙，这次照方抓药）／三个窗口互不串门（伞兵／门／弹壳各读各的）／`disarm` 之后不折不计／★"页面改动日志未武装时位置恒 0"这条耦合被钉住，免得文档里的限制烂成静默的谎。★变异自检：把取位改成"读完再数"（`+1`）⇒ 该证人立刻红。

★**读数（seed 0／词 `$0000`／炸弹优先那条律／dense 扳机，死亡帧 5,282，每 250 帧追一帧）**：`sampled_frames_place_their_para_readings_between_the_same_page_writes`——21 帧／**8 笔**伞兵读数（f1,750 与 f2,500 各画满一整枚伞兵＝各四笔），两侧笔数与位置全同（`伞首异=None` 全程）、★8 笔全部落在本帧最后一笔页面改动之前。★**机理级的一条**：伞兵读数后面必然紧跟它自己门控的那笔 store，而 XOR 一个非零掩码必然改动字节 ⇒ 这条轴上"读在页面画停之后"结构上不可能（除非那笔 store 落到页外）；前两条轴是"量出来都在画里"，这一条是"跟着自己的 store 一起在里面"。**★样本薄这件事是量出来的不是藏起来的**：seed 0 那条命很少画伞兵，`#[ignore]` 的全帧扫命探针给出总体——5,281 帧里 **747 帧画过伞兵／3,128 笔伞兵读数／伞位同的帧 5,281/5,281**，代价从 204.5 s 涨到 **227.2 s**（多出来的就是每笔读数的整页摘要）。CI 证人另外单钉一条 `para_reads == PARA_PROBE_STORES`，防止整批其实从没看过一次交错。

★**取样点的牙（【P171a】那条律的同族，这次栽在下一格）**：取样必须在画腿那四条 `LDA ($76),Y`（`$4C98/$4CAE/$4CC4/$4CDA`），**不是**其后那句 `jsr $4CE6`（`$4C9C/$4CB2/$4CC8/$4CDE`）——那句 `jsr` 被 `BEQ` 门控，【P91a】量到 26,016 笔读数里只开过两次门，在它上面取样比的是两条不同的流；变异自检把常量换成那四个 `jsr` pc ⇒ 证人立刻红（`伞读 0 笔`）。★同理也不取擦腿那四条 `LDA ($76),Y`（`$4C54/$4C65/$4C76/$4C87`）：机器两腿都读页，但 `$4C4A` 任何路径都不比较答案，域的擦腿入口 `Screen::para_sprite_pass` 不折。顺手把 `$76:$77` 那对零页常量从 `SHELL_PROBE_POINTER_*` 更名 `SCREEN_POINTER_ZP_*`：弹壳的 `and ($76),Y` 与伞兵的 `lda ($76),Y` 走的是同一个指针，两条流应当同名同解。**本批不证明**：★`$81` 炸弹那条读页轴仍未接入（到达即一个 pc，但【P79a】的 harness 只在 `domain_bomb_freshness_tests.rs` 内跑整帧，不在【P169a】的抽帧循环里）；★CI 样本只有 8 笔（总体 3,128 笔只在 `#[ignore]` 探针里对过）；只 seed 0 一颗词一条律；未抽中的 5,260 帧与死亡帧没看；声音等副作用仍未进这条流；账上"甲"未动；★**残差一分未减**——观察集扩张，零规则改动、无 `Game::tick()` 长程逐帧差分，**整体完成度不因此提高**。**闸门口径**：`cargo test -p sabotage-domain` **425 passed**（＋2）、`cargo test -p sabotage-semantic --lib` **557 passed / 37 ignored**（130 s）、`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标干净、`cargo fmt -- --check` 净、clippy（先 `touch` 两个 lib.rs）两 crate 内仍只剩 `domain_standalone_replay_tests.rs:349` 那一条、`hex_ledger` 五条净、裸地址预算未动（域生产文件仍 0 裸点，本批新加的机器侧地址全在测试模块内且各有具名常量）；四条抽帧证人合跑 **6.49 s**。**代码** `1f9c212`（P172a；本段为其台账）。


**——P173a 落地后追加（帧内的「到达」接到第四条读页轴：炸弹融合遍 `$6A87` 的每一遍落在同一对页面改动之间）**：

**本批证了什么**：【P170a】/【P171a】/【P172a】那条每帧位置流接上最后一条读页轴。单位换了：前三条
问"**这一笔**读页读在第几格"，这条问"**这一遍**到达在第几格"——炸弹遍读的就是它马上要 XOR 的那八个
字节，所以整遍的时刻就是它那八笔读页共同的时刻，而它自己那八笔 store 从下一格起才算数。机器侧取样
点 `$6A87`（`LDA #$04`，★不是两个 `jsr $6A87` 的调用点，更不是返回地址 `$69F7`/`$6A12`），同时读
`$7F` 判这一遍是擦还是画。读数（seed 0／词 `$0000`／炸弹优先那条律／dense 扳机，死亡帧 5,282，
**f4,900 起每 10 帧追一帧**）：39 帧｜19 帧跑过弹遍｜**37 笔到达（画遍 19／擦遍 18）**｜两侧笔数、
每笔前面的页面改动笔数、以及"这一遍是擦还是画"逐帧全同｜★**37 笔全部在本帧最后一笔页面改动之前**｜
**18 帧**里同帧两笔到达被页画隔开。★这条轴是四条里唯一"同一帧内两遍互相踩"的：`$69D6` 先把一个记录
的两遍跑完才换下一个槽 ⇒ slot 1 的擦遍读的是 slot 0 刚画完的那一页。

★**域侧那条不依赖机器的证人**（`the_bomb_draw_log_records_where_in_the_frame_each_pass_arrived`）：
`Screen` 多第四条每帧位置流 `bomb_arrival_positions`（`BombArrivalPositions = ReadPositions`，
`READ_LOG_CAPACITY=192`，越界计数不静默丢，随 `begin_frame()` 清空）；★**时刻在容量检查之前取**
＝"在这一遍自己那八笔 store 之前"——先记自己那八笔再记时刻的写法在边界喂页下照样对得上，必须单独钉；
窗口比 `BombDrawLog` **完整**（log 到 `2·BOMB_SLOTS`＝4 就丢并计 overflow，帧的时间轴不丢）；★两个
窗口的"逐帧"方式不同（位置流随 `begin_frame()` 自动清、到达 log 要显式 `clear_bomb_draw_log`）；
新 `disarm_bomb_draw_log`（【P170a】成本律：一笔到达折一次整页摘要）。

★**取样步长本身是一次自纠**：第一版照抄 `TRACE_EVERY=250` ⇒ **到达 0 笔**；真相是 seed 0 首枚活炸弹
记录在 f4,922（【P154a】）、弹段只占这条命最后 360 帧，粗尺子最多跨过它两次。⇒ 新增
`p169_ride_tracing_frames_from`（`trace_from` 开窗；旧签名保留成薄封装，四条既有证人未动）。
★两次变异自检：取样 pc 换成 `$6A12`（画遍返回地址）⇒ 到达 37→19、下限立刻红；板上位置 +1 ⇒
f4,930 报 `弹首异@0: 板上 11 / 域 10`。

**本批不证明**：只 seed 0 一颗词、只弹段那 382 帧里的 39 帧（全命总体只在 `#[ignore]` 探针里）；
"到达全部在画停之前"是这条命量出来的**不是律**（一整遍掩码八字节全零且此后无人再写页时会破）；
【P78b】那条"到达序列＝域弹遍序列"是序列级，本批只把它推进到抽中帧的位置级；声音等副作用仍未进
这条流；账上"甲"未动；★**残差一分未减、零规则改动、无 `Game::tick()` 长程差分**，整体完成度不因
此提高。闸门：`sabotage-domain` **426 passed**（＋1）、`sabotage-semantic --lib` **558 passed /
37 ignored**（130.2 s）、`--all-targets` 两条目标干净、`fmt --check` 净。

**——P174a 落地（帧内位置流迎来**第二类观察者**：发声不写页面一个字节，可它的一串响仍落在帧内某一格）**

前四条读页轴之后，帧内那条"本帧已改几笔页面"的位置流第一次接到**不读也不写页面的副作用**上。
全游戏只有两条指令读 `$C030`：`make_sounds` 步循环里的 `$6CBE LDA $C030`（帧体走两遍——
call A `$4138` 读**上一帧**的门、call B `$4280` 读**本帧**的门）与飞艇遍末尾的转子忙等
`$6360 BIT $C030`（`$23-$6429` 笔）。域侧 `Screen::sound_arrivals` 每帧盖三笔
`SoundArrival{site: SoundSite::{CallA,Rotor,CallB}, position, strobes}`，位置同样取自
`page_changes` 的格数；机器侧在抽帧骑行里只采这两个 pc，把逐笔读折成**串**（同 pc、同格的连续读），
于是可比的是"哪条支"与"第几格"，而不是域里并不存在的循环次数。

量到的（seed 0 那条 5,282 帧的命，每 250 帧追一帧）：21 帧／**20 帧有声／51 串／695 笔**／
**11 帧三段齐全**，逐帧比 串数・归属(pc↔站点)・每串笔数・**每串位置**，窗口溢出 0；
★**42 串落在本帧最后一笔页面改动之前**（下限 40 入册），余 **9 串在帧尾**——那几帧在 `$4280`
之后不再写任何页面字节（弹壳已落／无破片／gun timer 不触发 `redraw_gun`），两侧同格，域不记成差异
⇒ 口径定为"**每串同格**全量证，**画中有声**当下限证"。★跨轴：11 帧同时有发声与活的 `$5460` 闸调用，
**0 帧**有响落在首次闸之后（板上 `$4138`/`$6360`/`$4280` 全在 `$52EE` 之前）。★三次变异自检：
板上位置 +1 ⇒ f250 报 `声首异@0: 板上 1 / 域 0`；采样去掉 `$6360` ⇒ 串数 51→39；★把**域的**转子到达
挪到 call B 之后（两侧仍各三笔、总读数一字不变）⇒ 立刻红——这条最要紧，说明它检的是"域把发声
放在帧里哪一段"，不是两边总数对不对得起来。

**本批不证明**：声音的**值**（音调／事件号在 `sound_pair` 轴上，【P118a】／【P122a】已闭）；
key loop 里那次 `make_sounds`（重启路径未追）；节拍与周期仍是板上读数，域不建模 CPU 时序；
score／RNG 尚未与声音合成**一个**"帧内副作用"视图；只 seed 0 一颗词、只 21/5,282 帧；账上"甲"未动；
★**残差一分未减、零规则改动、无 `Game::tick()` 长程差分** ⇒ **整体完成度不因此提高**（仍 ≈70%）。
闸门：`sabotage-domain` **427 passed**（＋1）、`sabotage-semantic --lib` **559 passed / 38 ignored**
（130.7 s）、`--all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。

**——P175a 落地（`760c15e`：输入这一侧换了方向——`$C000` 的选通闩从模拟器的总线搬进会话）**

P77y 把键盘的**派发**接进整帧差分之后，域拿到的仍是 `device_readings()`——模拟器总线**已经算好的字节**。
那证的是"域读输入读得对"，证不了"域知不知道有人按过键"：账上"哪一帧按下"这件事，一直只有模拟器记得。
本批把这件事实搬进域。

`KeyLatch`（`sabotage-domain::input`）把 `$C000` 的两件事实分开：**code** 七位，谁也擦不掉；
**strobe** 一位，只有程序擦得住（帧体 `$4173`、key loop 的 `$4041` 与 `$404B`）。所以这个类型有 `press`
而没有 `release`——松手与按着在被擦掉选通之后逐字节相同，谁都不能假装分得开它们。它住在 `Game` 而
**不住 `DomainSnapshot`**：快照是程序自己的 RAM、要逐字段与机器对账，闩在总线里、在 48 KiB 之外；
死亡帧把这条分工演了出来（`restart_pending` 在快照里抬起、选通在闩里落下、code 仍留在 `$20`）。
三处清闩按机器落点各就各位：`Game::tick` 跑完帧体清 `$4173`（死亡帧再叠 `$4041`，`clear_strobe` 幂等 ⇒
一次调用覆盖两处），`Game::warm_init` 自校 `$4041`，`note_key_loop_reading` 钉 `$404B`——★被**拒绝**的按键
一样被消费掉，因为 `$4049/$404B` 跑在 `$CE`/`$D9` 那两个比较之前。策略那扇门同时改口：`Game::policy_input`
的键盘半从会话自己的闩出，与自由函数 `policy_input_for` 只差 `keyboard` 一个字段。

**量到的**（`sabotage-semantic` 的 `a_hand_that_presses_into_the_domain_keeps_the_boards_latch`，
seed 0／2 两条 P77y 带子）：harness 只说"按下了 `scripted_key(frame)`"，两侧各自解成自己的 `$C000`，
再逐边界比这两个字节 ⇒ 能错的地方正是那三处清闩。138 个边界上两侧读数**逐帧等**，帧跑在**域的**字节上，
`diff_fields` 全空＋整页 8,192 字节等，87 个选通帧／17 次开枪请求**由域的闩数出**且与板侧同数，
仍在第 **137** 帧落回 `$4044`（一条边都没多买）。★另一半律：死帧上还被按着的那枚键已被 `$4173` 吃掉选通
⇒ 两侧都只剩裸 code，板子 20,000 步出不了 `$4044`，域对同一枚字节回 `StillWaiting`；再按一次，域 `Restarted`、
板子离开环，而 `$404B` 把接受的那枚也花掉（闩剩 `$59`）。⇒ **杀死你的那枚键不能是重开的那枚键。**
三次变异自检：① 帧体不清选通 ⇒ 第 **5** 帧 `域 0xa0 / 板 0x20`（第 1-3 帧红不了，因为带子在那几帧又按了一次
——**连续按键会把"忘清"盖住**，取样教训一条）；② 清闩把 code 一起擦 ⇒ 同帧 `域 0x00 / 板 0x20`；
③ `tick_from_hand` 不读闩 ⇒ 第 0 帧"这一帧没跑在它报出的字节上"。

**本批不证明**：★**帧内哪一刻按的**——闩的分辨率就是一个帧边界，按在 `$416C` 之后、`$4041` 之前那一格两侧都看不见；
重启之后那块板子逐字节的形状（`domain_game_restart_tests` 的地盘）；`GunInput::keyboard` 这扇板级读数门未删、
`device_readings` 那根"一帧两个计数"的形状 assert 未拆；★键盘这根轴的发射天花板（按钮那根的 4/5/8 属 `$42D8`，
不归键盘）；只两粒种子一条带子；★**残差一分未减、零规则改动、无 `Game::tick()` 长程差分**
⇒ **整体完成度不因此提高**（仍 ≈70%）。闸门：`sabotage-domain` **433 passed**（＋6）、
`sabotage-semantic --lib` **560 passed / 38 ignored**（131.6 s）、`--all-targets` 两条目标干净、`fmt --check` 净、
clippy 两 crate 内仍只剩既有一条。


**——P176a 落地（`8a3ff9e`：重开那一遍也不需要读数——`Game::restart_from_press` 从会话自己的 `KeyLatch` 取 `$C000`，而取样时刻本身就是被证的东西）**：**本批证明了什么**

- 公共 API 上最后一扇要求调用方**点名一枚 soft-switch 读数**的门有了对门：`Game::restart_from_press(paddle_counts, input)`
  先取本会话闩的 `reading()`，再走 `restart_after_death`。"重开一局"从此只需要说按了哪个键、什么时候按；
  `paddle_counts` 仍留在调用方，理由与 `tick_from_hand` 同一条度量（一个 count 属于一次 `read_paddle` 调用，
  这一遍对两个 port 各读一次），不是没做完。
- ★**时刻不是实现细节，是证人**：`$4044 LDA $C000` 跑在 `$404B STX $C010` 之前，所以停在 `$4044` 的会话里那一次按下，
  正是开它的这一遍看见的。变异自检（已回滚）＝把顺序反过来（先 `clear_strobe` 再读）⇒ 同一条证人以
  `StillWaiting` 红、闩只剩裸码 `0x59`。红在"门开不了"，而不是"少了一条 assert"。
- 证人 `lifecycle_tests::the_press_and_the_byte_open_the_same_life` 四条读数：① 手按 `0x59` 让闩答 `0xD9`，
  与历次 ride 手打的那枚常量逐字节同；② 两扇门开出同一条命——`snapshot` 逐字段等＋整页 8,192 字节等
  （新开页面正是这一遍写的，取错时刻会显成页面差而不是一句说明）；③ 这一按只买这一遍：事后闩剩"码在、选通没了"，
  与被按过的板子的 `$C000` 同形，而字节那侧的闩没有码可留（闩是会话状态，按【P175a】的分工不进 `DomainSnapshot`）；
  ④ 被拒绝的按同样被花掉（`$4049/$404B` 跑在 `$CE`/`$D9` 两个比较之前）⇒ 按 `0x20` 得 `StillWaiting`、页面一笔不画、
  选通消失，而再按一次仍开出下一条命（"花掉"不等于"卡住"）。
- ★**顺手量到 board-free 长跑里的一处形状**（只量不改，轨迹一位没动）：给 6,000 帧／六条命那条 ride 挂一只真正的闩做
  影子对照，逐帧比"闩会交给帧体的字节"与"ride 手打的字节"⇒ 6,000 帧里只有 **8 帧**不同，全部落在**重启之后的那一帧
  及其后两帧**（f2110/2111、f2671、f4573/4574/4575、f5302/5303）。差别只在选通位：手打的 `latched = STEER_KEY` 在重启后
  第一帧交的是带选通的 `0xD9`，而帧体那条分支是 `_ => fire_requested = true` ⇒ 那是一次**机器不会被要求到的开枪**
  （同一个 key loop 已在 `$404B` 花掉这一按）；其余几帧 `0x59` vs `0x44` 都是无选通＝"无键"，行为相同。
  ⇒ 把 ride 换成按驱动的会真的改轨迹（最多少四发弹壳），要换就得连六条命的桩一起重钉，另起一批。

**本批不证明**：没接进 `ride()`（上一条就是它的代价测量）；没拆 `Game::tick` 的板级读数门（`GunInput::keyboard` 入口仍在）
与 `device_readings` 那根"一帧两个计数"形状 assert ⇒ 账上"甲"仍剩这半句；手柄那半根轴照旧是调用方的读数；
**没有新的机器侧对账，整帧差分残差一分未减** ⇒ **整体完成度不因此提高**（仍 ≈70%）。
闸门：`sabotage-domain` **434 passed**（＋1）、`sabotage-semantic --lib` **560 passed / 38 ignored**（约 130 s，未动）、
`cargo check --all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。


**——P177a 落地（`634abf7`：board-free 长跑改由「按」驱动，而 P87a–P112a 的桩一位没动）**：**本批证明了什么**

- `lifecycle_tests` 里最后一处手写 `$C000` 字节被换成事件：脚本按键＝`Game::press_key`、跑帧＝`Game::tick_from_hand`、
  每一遍 key loop＝`Game::restart_from_press`、开局＝新构造器 `Game::opening_from_press`（手按的七位码 `0x59` 走的是
  与后面五条命同一扇门）。本模块的 board-free 路径不再点名任何 `$C000` 读数；手柄那半根仍是读数（一个 count 属于一次
  `read_paddle` 调用，这一遍对两个 port 各读一次）。
- ★**"激励没换"是被证的**：六条命的死亡帧／分数／六张死亡页面／末页／`write_frames`／`lit_flier_frames`／
  `distinct_sounds`／`max_live`／`mode_counter`／`final_state`／`distinct_states`／P111a 两条／`stale_prints`，
  加重放证人与打印证人，一次通过、零重钉。变异自检（已回滚）＝把"重启后再按一次"扩成"每个静默帧都按"
  ⇒ 死亡帧变 `[1188, 2099, 3031, 4275, 5004]`、六命变五命 ⇒ 桩对"多按一次"敏感，"桩没动"不是钝尺子。
- ★`Repress` 把旧字节真正承担的岔口点名成两条律：**Yes**＝重开那一遍之后再递一次同一枚键（旧激励；帧体
  `_ => fire_requested` 把它变成一发弹壳）；**No**＝那一按花掉就完。新证人 `a_quiet_opening_key_moves_the_whole_run`
  钉住 No 的测量：五命 `[1050, 2109, 3289, 4385, 5541]`、分数 `[0,1,0,0,0]`、**前两条命与钉桩同帧**（岔口之前）、
  第三条命 2670→**3289**（＋619）、`mode` 699→459、`max_live` `[3,4,7,0,14]`→`[2,4,5,0,14]`、`stale` 2178→1466
  ⇒ 这条脚本下"每命多发的一发"值六百多帧——"玩家节奏"能撬动世界的第一枚数量级读数。
- ★**口径勘正（改本线 P176a 的说法）**：那里的"那是一次机器不会被要求到的开枪"说过头了。机器上这个形状可达——
  玩家再按一次 Y 就有新的选通（`$404B` 花掉前一按，不禁再按）；站得住的只到"它不能再算作重开那枚键的残余"。
  本批因此没有删掉那个激励，而是把它命名成 `Repress::Yes` 并保留其全部桩。

**本批不证明**：No 那条轨迹只是**自洽测量**，没有机器侧对账（这条律的机器侧锚仍是【P175a】的死帧证人——板子自己的闩
在接受之后读回 `$59`）；`Repress` 只建模"重启后那一帧"，其它帧的按与不按仍全由脚本决定；没拆 `Game::tick` 的板级读数门
（`GunInput::keyboard` 入口仍在）与 `device_readings` 那根"一帧两个计数"形状 assert ⇒ 账上"甲"仍剩这半句；
**残差一分未减、零规则改动、无 `Game::tick()` 长程差分** ⇒ **整体完成度不因此提高**（仍 ≈70%）。
闸门：`sabotage-domain` **435 passed**（＋1）、`sabotage-semantic --lib` **560 passed / 38 ignored**（130 s，未动）、
`cargo check --all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。

**——P178a 落地（`d39cf5a`：最宽的那条整命差分也换了激励——两侧 `$C000` 在 1,465 个点位上逐字节对）**：**本批证明了什么**

- 【P142a】那条**最宽**的整命差分 `a_whole_life_rides_on_derived_counts_alone`（**734 个边界**＝720 帧生活＋死亡帧＋两次 parked 空转＋reload tail＋重启帧＋新命 10 帧）
  的键盘半不再消费读数：开局 `Game::opening_from_press`、逐帧 `Game::tick_from_hand`、parked 每趟 `Game::restart_from_press`（⇒ `StillWaiting`）、
  重启 `Game::restart_from_press`。**原有断言一位没动**（734 边界 `diff_fields` 全空＋整页 8,192 字节等＋三条计数牙）——换的只是"谁提供键盘"。
- 两侧闩被比对 **1,465** 次，点位＝帧前（session 已存在时）／帧后／parked 每趟／按下载荷／重启帧后／新命每帧前后；
  这个数被 `LATCH_BYTE_CHECKS` 与 `BOUNDARIES_P142A` 并排钉死，所以"每个边界都比"是一个**可失败的数**而不是一句口径。
- 新增 `SemanticMachine::key_latch_byte()`（只读 `bus.key`），并把它与 `device_readings` 的**分工**写进文档：
  键盘＝**帧**粒度、可在任意边界比；paddle count＝`read_paddle` **调用**粒度、一帧可能对两个 port 各读一次（【P137a】）——
  那正是 `device_readings` 那根 `debug_assert` 拒绝糊过去的事。port 动过的 ride 没有"这一帧的 count"可命名，
  键盘证人不该为了拿一个字节去编造一个计数。
- 牙：`tick_from_hand` 喂 0 而不读闩 ⇒ 第 1 帧 `the frame did not run on the latch the domain reported` 红；
  `KeyLatch::clear_strobe` 连 code 一起擦 ⇒ 第 0 帧帧后比对红（域 `0x00`／板 `0x59`）。

**本批不证明**：`Game::tick(GunInput)` 的 `keyboard` 入口仍在、`device_readings` 那根"一帧两个计数"形状 assert 未拆 ⇒ 账上"甲"仍剩这半句；
手柄（paddle）仍是读数驱动；那条 **5,283 边界**的射击整命（`ride_with_laws`）本批没动；
**残差一分未减、零规则改动、无 `Game::tick()` 长程差分** ⇒ **整体完成度不因此提高**（仍 ≈70%，观察集扩张不抬高完成度）。
闸门：`sabotage-domain` **435 passed**（未动）、`sabotage-semantic --lib` **560 passed / 38 ignored**（129.5 s，未动——本批一条证人也没新增，只换了既有证人的激励）、
`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。

**——P179a 落地（`193f1ce`：最宽的那条机器对账也改由「按」驱动——两侧 `$C000` 逐字节对 10,565 次）**：**本批证明了什么**

- 【P147a】起所有旗舰骑法共用的那条驱动缝 `ride_with_laws_seeded`（最宽＝seed-0 弹先打的命：**5,282 帧＋死帧那一格＝5,283 个边界**）
  的键盘半不再吃读数：开局 `opening_from_press_seeded`（`press_key(STEER_CODE)` ＋ `Game::restart_from_press`），
  逐帧 `Game::tick_from_hand(count, [pressed, pressed])`。★seed 轴（【P155a】）与【P156a】那条也走同一条缝，一并换了。
- 两侧闩的比对＝**帧前＋帧后各一次**，且不变量写在**驱动内部**：`assert_eq!(latch_checks, 2 * out.boundaries - 1)`
  （开局那一帧没有 session 可问 ⇒ −1）⇒ 旗舰 **10,565** 次；凡走这条缝的骑法一律自带这条 assert。
- ★**账上一位没改**：36 条手柄证人全绿，死帧／带宽／涨分台阶／命中名册全部原样 ⇒ 这次换激励是**等价转录**，不是重新调参。
  而【P178a】那条“位 7 之下 0 与裸码等价”的单元断言，如今在 **5,283 个真实边界**上被逐帧观察：整条命两侧都答裸码 `0x59`。
- 牙：`KeyLatch::clear_strobe` 连 code 一起擦 ⇒ 第 0 帧帧后比对红（域 `0x00`／板 `0x59`）；变异已回滚，域侧与远端逐字节相同。

**本批不证明**：`Game::tick(GunInput)` 的 `keyboard` 入口仍在、`device_readings` 那根形状 assert 未拆 ⇒ 账上"甲"仍剩这半句；
**开局那一帧的帧体内侧字节仍是 caller 递进来的**（`restart_from_press` 的 `frame:` 参数仍带键盘半，本批喂的是 `quiet_input()` 的 0）；
手柄（paddle）仍是读数驱动，`RestartInput::keyboard` 仍在；
**残差一分未减、零规则改动、无 `Game::tick()` 长程差分** ⇒ **整体完成度不因此提高**（仍 ≈70%）。
闸门：`sabotage-semantic --lib` **560 passed / 38 ignored**（129.8 s，与【P178a】同数——本批只改驱动，一条证人也没新增）、
`sabotage-domain` **435 passed**、`cargo check --all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。

**——P180a 落地（`09cbc77`：重启帧的帧体也读会话自己的闩——手形门 `restart_from_press_by_hand`／`opening_from_press_by_hand`）**：**本批证明了什么**

- 域侧新增两条**手形**入口：`Game::restart_from_press_by_hand(paddle_counts, paddle_count, paddle_buttons)` 与
  `Game::opening_from_press_by_hand(high_score, steer_code, paddle_counts, paddle_count, paddle_buttons)`。
  重启帧的**帧体**不再由调用者命名 `$C000`：那半来自会话自己的闩（`KeyLatch::code()`＝裸码），依据是机器把选通花掉两次
  （等待环 `$404B`／帧体内 `$4173`），所以那一帧余下的时刻板子只答裸码。
- 零机器证人 `lifecycle_tests::the_restart_bodies_on_the_latch_not_on_the_callers_byte` 把三件事钉在一起：
  ★手形门 ≡ "字节门递 `0`"（**整帧指纹等**，这就是骑法换门而引用数字一位不动的原因）；★手形门那一帧 **0 发弹**；
  ★"字节门递仍带选通的 `$D9`"多发出 ≥1 发 ⇒ **位 7 是请求不是装饰**，那扇门没有被掏空成摆设。
- 骑法侧：【P179a】的驱动与【P178a】那条 734 边界整命的开局／parked／重启全部改走手形门 ⇒
  ★两条最宽的机器对账（734／5,283 边界）里 `keyboard:` 出现 **0** 次，而闩比对点位（1,465／10,565）与所有被引用数字一位没动。
- 牙：`body_keyboard` 改回 `reading()`（把选通也递给帧体）⇒ 证人红在"手形门与安静字节的弹数不一致（1 vs 0）"＝【P176a】"这一按只买这一遍"的反面；已回滚。

**本批不证明**：**字节门没拆**——`Game::tick(GunInput)` 的 `keyboard` 入口、`Game::restart_from_press`／`opening_from_press`／
`RestartInput::keyboard` 都还在（测试里仍有 20 处 `keyboard:` 递字节，含本批故意递选通做对照那一处）⇒ 账上"甲"仍剩这半句；
帧体那一格喂"裸码"与喂 `0` 在观测上不可分辨（位 7 之下没有消费者），本批**不声称**证到二者相等；
手柄（paddle）仍是读数；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **436 passed**（＋1＝本批新证人）、`sabotage-semantic --lib` **560 passed / 38 ignored**（129.1 s）、
`cargo check --all-targets` 两条目标干净、`fmt --check` 净、clippy 两 crate 内仍只剩既有一条。


**——P181a 落地（`49bbda6`：帧门只剩一只手——`Game::tick(paddle_count, paddle_buttons)` 成唯一入口，板级字节门与手形门并成一扇）**：**本批证明了什么**

- 域侧**只剩一扇**进帧体的门：`Game::tick(paddle_count, paddle_buttons)`。键盘半一律 `self.keyboard.reading()`（会话自己的
  `KeyLatch`），要影响它只能 `Game::press_key`；旧字节门 `Game::tick(GunInput)` 降为私有 `tick_on`，【P175a】的手形门
  `Game::tick_from_hand` 同名合并消失。★从此**没有任何调用点能命名一帧的 `$C000` 读数**——这是「消除直接字节、改语义
  抽象」这条验收标准在输入侧的落点。
- **拆门未改行为**：`sabotage-domain` **436 passed**，与【P180b】基线逐项同数（含【P180a】那条零机器证人）。
  `player_policy::tick_with_policy` 也换成「策略先算出想要的手柄半，再走同一扇门」，返回的仍是该帧实际跑过的记录。
- **语义侧 70 处 harness 调用换形**（21 个测试文件）：无键盘半的 28 处直接给 `tick(0, [false, false])`；带读数的 35 处走
  新助手 `domain_tick_frame_tests::tick_on_record`——★**位 7 之上**的读数翻成「在自己会话的闩上按一次键」，**位 7 之下**
  不按（那是 `$404B`／`$4173` 花掉选通之后板子答的裸码，帧体不消费）。⇒ `sabotage-semantic --lib`
  **560 passed / 38 ignored**，与基线逐项同数：页面／声音／闩三类对账在「按过的键」这一激励下看到的是同一个世界。
- ★**两个方向的变异自检都红**（跑完即回滚，不入册）：① 助手**永不 press** ⇒ `flight_probe_tests` 3 红
  （『the fire strobe must wake a shell』／弹道不存在／击杀帧对不上）；② 助手**裸码也 press** ⇒ `domain_device_ride_tests` 2 红
  （含 `one_key_press_strobes_exactly_one_frame`）＋`flight_probe_tests` 1 红。⇒ 「位 7 决定是否 press」两侧都有证人钉住，
  不是把同一扇门换个写法而不受检。
- 顺手两处：`Game::tick` 的返回值不再 `#[must_use]`（41 处 harness 只要帧跑起来，记录是给证人看的摘录）；
  `domain_survival_bot_tests` 三处手写 `0xA0` 换成新助手 `board_answer(SHELL_KEY)`（「这枚键被按着时板子在 `$C000` 上答的字节」）。

**本批不证明**：**字段本体还在**——`GunInput::keyboard` 仍被 `turret_input_step`、`RestartInput::keyboard`、
`restart_from_press(frame:)` 读，`SemanticMachine::device_readings` 那根「一帧两个计数」的形状 assert 也未拆；★harness 仍自带
一个板子闩模型（何时 press 由它决定）——本批只证两个闩在现有证人覆盖的帧上同答，**不证** harness 的按键时机本身正确；
「位 7 之下无消费者」仍是【P180a】的局部结论（重启帧体）＋本批「裸码也 press 会红」的反证，**没有逐帧穷举**；
手柄（paddle）半仍是读数（计数属 `read_paddle` 调用粒度，【P137a】）；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **436 passed**、`sabotage-semantic --lib` **560 passed / 38 ignored**（129.9 s）、
`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`fmt --check` 净、
clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条。


**——P182a 落地（`f94c7b9`：骑法两侧各自答题——策略按键时两边都按，域自己的闩与板子的 `$C000` 逐帧对）**：**本批证明了什么**

- ★**旗舰骑法不再喂域任何一个字节**：`bot_ride_frame` 里策略决定一枚键 ⇒ `m.key_down(key)`（板子）＋
  `latch.issue(key)`（harness 自己的预测与帧钟）＋`game.press_key(key)`（**域**）；随后
  `game.tick(reading.paddle_count, reading.paddle_buttons)` 的键盘半只由**域自己的闩**答。同一条处理用在
  三条板子骑法与两条无机器骑法（共 5 处驱动）。
- ★**新增一条更细的比对轴**：`ran.keyboard == m.key_latch_byte()`——**域的闩 vs 板子的 `$C000`，逐帧**
  （【P178a】/【P179a】只在边界比）。既有的 `device_readings == latch.input()` 保留，钉住**模型 vs 板子**；
  从此三方各答各的，手写模型退出激励通路。
- ★★**这条轴当场抓出一条真分歧**（改动中途实测红）：帧 1149／帧 1778 域答 `0x20`、板子持 `0x59`。
  机理＝重启那一下 harness 只按了板子并告诉**自己的模型**（【P121a】`settle_after_harness_key`），
  **从没告诉域** ⇒ 跨过重启两块闩存的已不是同一个状态；帧体几十批没发现，是因为位 7 之下的字节什么都不要
  （【P180a】/【P181a】口径）——**状态早就分手、行为一直没分手**，手形门一接上才逼成行为差异。
- ★修法＝同一枚 `'Y'` 也在域上按（`game.press_key(b'Y')`）＋重启搬到手形门 `restart_from_press_by_hand`。
  变异自检：只去掉那一按 ⇒ `the_survival_bot_rides_through_a_restart` 红在
  『the domain did not restart with the board：`StillWaiting` vs `Restarted`』⇒ 域的闩确为唯一来源。
- ★开局构造器 `domain_opening`／`domain_opening_seeded` 也搬到手形门 ⇒ 会话的闩从第一帧起歇在裸 `0x59`，
  与板子/模型一致。★**全套 598 条证人一位没动**（560 passed／38 ignored）⇒「帧体不吃位 7 之下的字节」
  从【P180a】的局部结论升级为**跨全套的观察**（覆盖每一条页面／声音／文本／离屏对账）。

**本批不证明**：字节门仍留在**别的调用者**手里——`restart_after_death`／`opening_after_keyloop`／`tick_on_record`
合计 54 处（`domain_paddle_band_tests` 占 29），测试里 38 处 `keyboard:` 直接写十六进制 ⇒ `GunInput::keyboard`
字段本体仍删不掉；新轴只覆盖三条板子骑法的**帧边界**，帧内哪一刻花的选通仍未证；无机器骑法里那个模型仍在
（现为脚本＋帧钟），其「何时按」无证人；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **436 passed**、`sabotage-semantic --lib` **560 passed / 38 ignored**（129.5 s）、
`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`fmt --check` 净、
clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条。

**——P183a 落地（`accb199`：paddle 语料那 29 处字节门清零——12 处开局／5 处带子开局／2 处重启／14 处走帧全搬到手形门，`Game::opening_after_keyloop` 在整个 `sabotage-semantic` 落到 0 个调用者）**：**本批证明了什么**

- ★**最厚的那份手柄语料换了开门的写法**（`domain_paddle_band_tests`，36 条证人）：12 处
  `Game::opening_after_keyloop(hi, RestartInput{ keyboard: STEER_KEY, … }, frame)` →
  `Game::opening_from_press_by_hand(hi, STEER_CODE, counts, count, buttons)`；5 处本文件的字节门 helper
  `opening_after_keyloop_seeded` → 【P179a】的手形姊妹 `opening_from_press_seeded`（helper 删除，【P155a】
  那套"种子只准进被消耗的快照"的文档并入幸存那一个）；2 处 `restart_after_death(RestartInput{…})` →
  `press_key(STEER_CODE)`＋`restart_from_press_by_hand`；14 处 `tick_on_record(g, record)` →
  `g.tick(record.paddle_count, record.paddle_buttons)`。⇒ 同一条 grep 尺子数三扇门在全 crate 的文本出现次数
  **55 → 26**，本文件 **29 → 0**；`keyboard:` 字段写入 **55 → 36**。
- ★**帧体吃的那个字节换了来源**：这 33 个开局／重启的帧体键盘半不再是 harness 手写的 `quiet_input()` 那个 `0`，
  而是会话自己的闩在花掉两次选通（`$404B`＋`$4173`）之后答的**裸码 `$59`** ⇒ 本模块与 board-free 骑乘
  （【P177a】/【P180a】）走同一扇门，"位 7 之下无消费者"从"两条最宽对账（734／5,283 边界）"扩到
  **这份语料 36 条证人覆盖的全部开局与重启**。
- ★**语料一位没动**：`sabotage-domain` **436 passed**、`sabotage-semantic --lib` **560 passed / 38 ignored**，
  与【P182b】基线逐项同数，本模块引用的每个数字（1 像素死带／带尾计数／`$2A` 再标定／734 边界…）原样
  ⇒ 转录，不是重新调参。
- ★**牙**（变异自检，跑完即回滚）：开局那一格 `band.third` → `band.third + $40` ⇒ 五个字段离板
  （`desired_gun_angle` 44 vs 4、`current_gun_angle` 8 vs 4、`paddle_prev [52,44]` vs `[52,52]`、
  `paddle_num` 1 vs 0、`paddle_sel_flag` 1 vs 0）；重启去掉那一按 ⇒ `StillWaiting` vs `Restarted`。
- ★**一条负结果进了账**：同一个扰动换成 `+1` **全绿**——`read_paddle_value` 进门先 `>>2`，低两位被丢掉
  ⇒ "这一格承重"要用 `>>2` 之后的差去撞；拿最低位扰动只会得到一条假绿。这条适用于一切 count 敏感性证人。

**本批不证明**：**字段本体还在**——`GunInput::keyboard` 仍被 `turret_input_step` 与 `RestartInput::keyboard` 读；
全 crate 还剩 26 处三扇门的文本出现，其中"字节门 vs 手形门开出同一条命"那两处对照是**故意留着**的
（域内 `lifecycle_tests` 同理 ⇒ `opening_after_keyloop` 在语义侧 0 调用者，但不是死码）；★每条 ride 仍逐帧造一条
`GunInput` **记录**（键盘半＝`quiet_input()` 的 `0`）用来把同一个 count 同时告诉板子与域，那 10 处
`keyboard: 0x…` 与这根记录一起留给下一批；帧内哪一刻花的选通仍未证；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **436 passed**、`sabotage-semantic --lib` **560 passed / 38 ignored**（129.95 s）、
`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`fmt --check` 净、
clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条。

**——P184a 落地（`36445e5`：前端只剩两根电位器和一个按钮——`Game::tick_positions(position, fire)` 把「这一帧读哪个 port」交还给会话自己，六十帧里域侧零 count／零 window／零模拟器常数）**：**本批证明了什么**

- ★**链的正向半第一次落在域里**：`PADDLE_FULL_TRAVEL_WINDOW_ACCESS = 2756.0` 与
  `paddle_count_for_position`／`paddle_counts_for_positions`（`sabotage-domain/src/input.rs`）。此前
  `input.rs` 只有 `paddle_window_for_count` 这半条逆向链——【P144a】起每条骑法都是"从 count 倒推该把
  port 摆到哪儿"，于是**没有模拟器的调用者**要想正着走，只能去 `use apple2_machine::bus::PADDLE_SCALE`，
  把模拟器的尺子请进一个零依赖 crate。现在位置进、count 出：`floor(position × 2756)` 交给
  `read_paddle_count_in_window`（那 11 访问的轮询循环照旧只收整遍）。
- ★**两个问题都由域自己答**（`Game::tick_positions`）：**读哪个 port** ＝ 会话自己的 `$42DE`
  （`DomainSnapshot::paddle_num`，在帧体之前读）——【P137a】量出一帧能对两个 port 各读一次，
  【P139a】量出运动门未上弦时它每帧翻转，所以"前端猜一个 port"会隔一帧喂错一次；**该 port 的 count**
  ＝ 位置过上面那道正向门。`fire` 一次按两个按钮索引（【P149a】那条"两个索引一起按"的口径）。
- ★**两 crate 各存一份的那个数被逐点钉死**（新证人
  `sabotage-semantic/src/domain_host_position_tests.rs::the_domain_and_the_bus_quote_the_same_full_travel_scale`）：
  14 个位置上域的正向门与 `apple2_machine::bus::PADDLE_SCALE` 的算术逐点相等，含饱和与钳位两端
  （`1.01→253`、`1.60→255`、`−0.5→0`）与 `(0.00,0)(0.30,75)(0.60,150)(0.10,25)(0.80,200)(1.00,250)`
  那一组实测对。★这条断言**只能**放在 semantic 侧：`sabotage-domain` 零依赖、零 dev-deps，依赖图上
  没有任何东西能替它把关，测试里也不许出现 `apple2_machine`。
- ★**六十帧只吃位置的骑法**（同文件 `sixty_frames_of_two_moving_trimpots_and_one_button`）：两个 port
  每帧都在动（port0 `0.05/0.45/0.85/0.25`、port1 `0.30/0.60/0.60/0.10`，每 3 帧换档，`fire` 每 4 帧一按），
  域侧全程不出现 count／window／模拟器常量；每帧三道神＝两侧各自报自己的 `$C000` 闩（合计 **119** 次，
  钉成常数）＋逐字段 `diff_fields` 空＋整页 8,192 字节等；`(port, count)` 列手写钉死。
  ★**为什么两个 port 都得动**：本仓库每条骑法过去都把 port 0 停着（`set_paddle(0, 0.0)`），那种摆位下
  "永远读 port 1"的驱动照样喂得出 `0`，选 port 这件事量不出来。牙（两处变异，跑完回滚）：
  `position[num]` 写死成 `position[1]` ⇒ 第 1 帧红 `(0, 75)` vs `(0, 12)`；丢掉按钮 ⇒ 第 7 帧整页红。
- ★一条顺带的实测纠正了"每帧翻转"的想当然：这条计划下 `$42DE` 只在头三帧交替
  （`[(1,75),(0,12),(1,75)]`），此后 **58/60** 帧停在 port 0——交替只是门未上弦时的律（【P139a】）。

**本批不证明**：死亡与其后的重启那半条链仍以 derived count 走（那半条仍归【P147a】），本批的 port 计划
六十帧内不死；重启门的**校准对**确实由位置喂（开局就是经 `restart_from_press_by_hand` 进去的，且 port 0
这次没停着 ⇒ 尾巴那两读不再可交换），但一次**真实死亡**的 tail/body count 不是；2756 不是硬件事实
（它是这台模拟器的 `PADDLE_SCALE` 落在轮询循环指令代价上的产物），两条证人只把它钉给彼此；射击规则本身
仍是 `domain_fire_tests` 的地盘；`sabotage-native` 那三种模式没动（前端接线仍在写权限之外）；
**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **438 passed**、`sabotage-semantic --lib` **562 passed / 38 ignored**（129.3 s）、
`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt` 两 crate 已跑、
clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条；★另在 `/tmp/apple-clone`
（origin/main `728b395` ＋ 本批 5 个文件）复跑全绿，且 `apple2-machine`／`mos6502-core`／`Cargo.lock`
与工作区逐文件同 blob。

**——P185a 落地（`d40f445`：重启帧的 paddle 来自 reload tail 写过的 port，不是死掉那条命站着的那个）**：**"哪一帧读哪个 port"这条问题被证成两条不同的律，而最宽那条位置骑法从此跨得过一次死亡**

- ★新域侧常数 `RELOAD_TAIL_BODY_PADDLE = 1`（`restart.rs`）：普通帧读会话自己 `$42DE` 在帧体之前点名的 port（【P137a】／【P139a】），而重启帧读**尾巴写完两次之后留下的那个**——顺序是【P134a】推导、【P137a】双 port 摆开量得、【P142a】量到重启帧体吃 `(port 1, count 75)`。它与 `player_policy::STEERING_PADDLE` 数值同为 1 而不同律（一个说"两次校准里哪次是最后一次"，一个说"手挂在哪个 port"），两 crate 内无相等断言把它们焊在一起。
- ★它**事后读不回来**：尾巴武装的那个帧体在小幅移动时又把 `$42DE` 翻一次（【P139a】），所以重启之后的会话开在另一个 port 上——这正是这个知识必须是**具名常数**而不是"去会话里读一下"的理由；域侧证人把这条也钉住了（`tick_positions` 在重启后吃 `75` 而非 `212`，与机器侧新命从 port 0 开跑同向）。
- ★两条位置形门 `Game::opening_from_press_at_positions`／`Game::restart_from_press_at_positions`：调用者只交两个旋钮位置与一个按钮，门里没有 count／window／caller 报的 port 序号 ⇒ 【P184a】开的那条"前端只有位置"的路第一次跨过死亡与重启。
- ★新证人 `domain_host_position_tests::a_whole_life_rides_on_positions_alone`：**1,051** 帧的命（死在 f1,050）＋两次 parked＋reload tail＋重启帧＋新命 10 帧，手柄半全程只有位置；三道神（两侧自报 `$C000`／逐字段 `diff_fields`／整页 8,192 B）跑满 **1,064** 个边界，闩互比 **2,125** 次；命内两 port 读法 **1,049 / 2**、新命十帧 `(port,count)` 竖列、命头命尾各六格全部钉成数。
- ★量出来的分歧＝本批的内容：把重启帧体的 count 取自"死人站着的 port"（实测 `num_before = 0`）⇒ 就在**重启那一格**与机器分岔（`desired_gun_angle` 52 vs 4／`current_gun_angle` 8 vs 4／`paddle_prev` `[52,52]` vs `[52,42]`／`paddle_num` 1 vs 0／`paddle_sel_flag` 1 vs 0）；换成 tail 的 port 后逐字段与整页全等。牙：常数改成 `0` ⇒ 语义证人红在开局帧、域侧两条同时红（其中一条被夹具守卫"attract 会话不许停在尾巴终点 port"拦下 ⇒ 守卫在位）。
**本批不证明**：尾巴写入顺序本身仍是【P134a】推导＋【P137a】／【P142a】量得，未从反汇编重推；位置→count 的标尺仍是这台模拟器的 `PADDLE_SCALE`；新命只骑到第 10 帧（第二条命自己的死亡、以及两次命之间挪过旋钮的重启不在窗口内）；按钮半仍只证到"按下去会落到页面上"；`GunInput::keyboard` 字段本体／`device_readings` 形状 assert／harness 自带的那半个闩模型照旧挂着。**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **440 passed**、`sabotage-semantic --lib` **563 passed / 38 ignored**（129.7 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt` 已跑、clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条；★入库基底换过人（origin/main 已被 swashbuckler 线推到 `a83f25c`），先核 `git diff --name-only 783f3dc..origin/main -- implementations/rust` 为空 ⇒ 闸门数与那份树逐字对应，再在其上快照提交并逐文件比 blob 全 SAME。

**——P186a 落地（`36e3c51`：「按」这扇门从此交不出 `$C000` 读数——删掉 `restart_from_press`／`opening_from_press` 两个字节形门）**：**"被玩家按开一命"这条路径上第一次没有任何地方能写出一帧的 `$C000` 读数**

- ★删掉两扇名字叫"按"、签名里却留给 caller 写 byte 的门：`Game::restart_from_press(paddle_counts, GunInput)`／`Game::opening_from_press(...)`。两 crate 之外调用者 0，域内 6＋1 处调用点全搬进手形门，两处刻意点名 byte 的证人搬到机器形门 `restart_after_death` ⇒ 还能点名 byte 的门只剩 `Game::opening`／`opening_after_keyloop`／`restart_after_death` 三扇，全部是"复现一次机器跑"的形状，不再是"前端玩一帧"的形状。
- ★手形门自己交两份 byte：`latch.reading()`（`$4044` 时刻、选通还在）给 key loop，`latch.code()`（`$404B`＋`$4173` 之后）给帧体，且**必须在任何写入之前取**——【P176a】那条取样顺序律从提交正文搬进门上的 doc，成为 API 的一部分。
- ★证人形状修好一处：`the_restart_bodies_on_the_latch_not_on_the_callers_byte` 原先三个会话在 key loop 与帧体**两格**上都不同（结论被稀释）；现在三格共用同一枚闩、只差**体**那一格 ⇒ 这条证人从此比的正是它声称比的那件事。
- 牙：手形门 `body_keyboard` 改回 `reading()` ⇒ 该证人立刻红「…how many shells the restart frame has: 1 vs 0」；已回滚。
- 转录证据：`cold_open` 体那一格由写死的 `0` 换成裸码 `0x59`，【P87a】–【P112a】每一个桩一位没动，两侧证人 **440／563−38 与上一批同数**。
**本批不证明**：`GunInput::keyboard`／`RestartInput::keyboard` 字段本体仍在（`turret_input_step` 与三扇机器形门按机器形状读它）；三扇机器形门仍接受 caller 递读数（取证用，本批不拆）；`device_readings` 形状 assert、harness 自带那半个闩模型照旧；★**本批没有新行为被证到**（删的是无人走的路），新增证人 0 ⇒ **残差一分未减**，完成度不变（仍 ≈70%）。
闸门：`sabotage-domain` **440 passed**、`sabotage-semantic --lib` **563 passed / 38 ignored**（130.6 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt` 已跑、clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs:350`；入库基底 `831106c`（DD2 取证线那一笔）与 `c99ea50` 之间 `implementations/rust` **零差异** ⇒ 闸门数与那份树逐字对应；推完 173 个 sabotage 路径逐文件比 blob 全 SAME。

**——P187a 落地（`8c50a1d`：融合层 72 处裸地址换成 `ram_map` 的名字，`semantic_routines` 674→602）**：**用户常令"地址必须有说出出处的名字"在最后一个没有闸门的层落地一次**

- ★12 个高频状态字节在 `sabotage-semantic` 生产代码里从此各只写一次：`SCORE_LO`/`SCORE_HI`、`BUTTON_FIRE_COUNTER`、`BOMBER_MODE`、`BOMB_DROP_COUNTER`、`PADDLE_NUM`、`PADDLE_SEL_FLAG`、`DESIRED_GUN_ANGLE`、`SABOTAGE_SIDE`、`XC_TO_BYTE_TABLE`、`FLIER_ROWS_TABLE`、`HELI_COUNT`，共消掉 **72** 处内联地址。
- ★名字全部沿用本 crate 证人／registry 已在用的名字，doc 逐条写明作证者（哪个 registry 常量、哪些证人文件）与相关批次；**没有一个地址的 digit 被改动**，不新增语义主张。
- 闸门的牙两条：① `hex_ledger_tests` 在数掉下来时当场红「below budget: lower the number」⇒ 预算与源码不许脱钩（674→602，named 下限 198→**210**，删名字凑预算会被下限拦下）；② 变异 `SCORE_LO = 0x42ed` ⇒ `domain_fire_tests` 整片红（已回滚）⇒ 写错 digit 会被当天发现。
**本批不证明**：**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 0、新增行为 0。★剩下 **602** 处是硬债，集中在例程体内联的**记录块字段**（`$4348`–`$434D`／`$4370`–`$4371`／`$5B26`–`$5B2B`／`$6B4B`–`$6B57`），要先证清基址＋步长＋这一格是谁才敢命名；`domain_export` 的 `usize` 常量与 `ram_map` 的 `u16` 常量仍是两份声明；harness 那半个闩模型与 `device_readings` 形状 assert 照旧。
闸门：`sabotage-domain --lib` **440 passed**、`sabotage-semantic --lib` **563 passed / 38 ignored**（130.9 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt` 已跑、`hex_ledger` 五条证人绿（210 named／bare 除 `semantic_routines=602` 全 0）；入库基底为自己的 P186b `de13ee1`，推完 173 个 sabotage 路径逐文件比 blob 全 SAME。

**——P188a 落地（`e433f86`：终验收的两条长跑进普通闸门——五条种子的无机器回放从此每次闸门都跑）**：**"脱离模拟器自主运行"从一条需要有人记得跑的证人，变成默认必须过的一格**

- ★`the_four_life_ride_replays_with_no_machine`（五种子 × 三条命；机器在场骑完之后**不再步进任何一帧机器**，重放 **68,381** 个帧边界，每边界比整页 8,192 字节＋喇叭轴，文本 960 格由会话自己的打印声明派生）与 `a_second_policy_rides_the_contract_and_replays_with_no_machine`（第二种策略，2,870 边界）去掉 `#[ignore]` ⇒ `sabotage-semantic --lib` 由 **563/38** 变 **565/36**。
- ★代价被量下来写在文件头：单跑 159.8 s／6.4 s；进闸后整闸门 **156.3 s** 与 **159.1 s** 两次实测（wall 171.7 s，峰值 696 MB），因为骑法与其它证人共享线程池，墙钟只多约 30 s。★测量口径自纠：`/usr/bin/time -v` 的 peak RSS 读的是 cargo 自己（237 MB 是假数），`-f %M` 才量到被测子进程（696 MB）。
- 牙：`FLIER_THRESHOLDS[0] = 0x40 → 0x41` 一格 ⇒ 刚进闸的证人 0.04 s 就红；已回滚。
**本批不证明**：★买的是**方向**不是终点——Phase B 的输入流仍来自步进过机器的 Phase A，所以钉住"给定这串决定，世界不再读 RAM"，不证明"域自己会挑这串决定"；oracle 仍是记录真值而非独立规格；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 0。
闸门：`sabotage-semantic --lib` **565 passed / 36 ignored**（最终字节复跑 159.1 s）、`sabotage-domain --lib` **440 passed**、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt --check` 净；入库基底为自己的 P187b `9bdf7b6`。

**——P189a 落地（`a50359e`：真正在玩游戏的那条政策从测试 harness 搬进 `sabotage-domain::player_policy`）**：**领域第一次交得出"有测量记录的玩法"，而不只是三条瞄准律**

- ★搬过去的东西：`FIRE_KEY`/`ANGLE_RAISE_KEY`/`ANGLE_LOWER_KEY`/`VOLLEY_COOLDOWN_FRAMES`/`SWEEP_QUARTER_FRAMES`、`VolleySight`（只读 `$42E8` 爆炸倒数那一位——故意只有一个位，这条 shipped 律向世界要的就这么多，所以它能不带板子玩）、`VolleyMemory`、`DomainSnapshot::volley_sight`、`next_volley_key`（shipped：先减再判＋倒数帧让手＋两刻钟换手的三角扫）与 `next_cadence_only_key`（tuning-ledger row 0：先判再减、不转向、不让手）。
- ★harness 侧只剩换算与帧钟：`decide`／`BotPolicy::Spray` 改为 `history.fire_cooldown` ⇄ `VolleyMemory` 后进出一次，五枚常数变成域侧常量的别名；4 条新单元证人把形状钉成律（交替／倒数帧丢手不丢 cadence／两刻钟换手且三角闭合／喷子从不转向且每三帧一发）。
- 牙：`VOLLEY_COOLDOWN_FRAMES = 2 → 3` ⇒ 终验收长跑 16.4 s 红（`death 9032 < floor 10000`），回滚后绿 ⇒ 律承重、尺子不钝。
**本批不证明**：★帧钟 `issued` 仍是参数（latch 已发帧数），扫相位按【P121a】留在 caller；★无机器回放的输入流仍来自步进过机器的记录，**"域自己决定输入流"未做**；oracle 仍是记录真值而非独立规格；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 4、新增行为 0（骑法钉数与三种形状标记全部原样）。
闸门：`sabotage-domain --lib` **444 passed**（4.84 s）、`sabotage-semantic --lib` **565 passed / 36 ignored**（160.7 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有一条；入库基底为自己的 P188b `707cf8c`，推完 173 个 sabotage 路径逐文件比 blob 全 SAME。

**——P190a 落地（`b357847`：无机器回放的键盘半由域自己的律当场决定，不再重放记录字节）**：**"给定这串决定世界不再读 RAM"往前挪成"域自己发出这串决定，世界仍与板子逐字节相同"**

- ★`replay_the_stream` 的键盘半换成 `decide_and_tick`：会话自己的 `VolleySight` →【P189a】的律 → 按／不按 → 记录下来的**手柄半** `tick`。每帧两条断言：决定层（按／不按一致）与闩字节层（答出的字节一致）。记录下来的应答字节留在流上当对账真值，断言只增不减。
- ★旗舰五种子形状一位未动（死亡帧五组十二个数全同；**68,366** 个帧边界逐笔比整页 8,192 字节＋喇叭轴；**68,381** 个文本边界仍是自身声明派生），键由会话自己数出：**66,821 枚／68,351 个政策帧**。新增一条反"哑火"闸门断言 `decisions × 4 > issued`。
- ★**抓出【P182a】机理的回放侧**：Phase B 走字节门却从不"按"，跨重启后两侧闩分手；新的逐帧闩对账把它逼成红（spray 流 frame 1776 域 `0x20`／骑法 `0x59`）。修法＝`press_key(b'Y')`＋手形门 `restart_from_press_by_hand`，并消掉这条路径上的裸字节 `0xd9`。
- 牙：Phase B 的帧钟 `issued` → 记录索引 ⇒ 旗舰 25.8 s 红在 `replay frame 7760`（转向键相反）；已回滚。
**本批不证明**：★手柄半仍是记录下来的设备读数；★流仍按同一种形状回放，不是域替它挑形状；★oracle 仍是步进过机器的 Phase A 的记录真值；律是被测出来的 shipped 形状而非域自选的策略；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 0。
闸门：`sabotage-semantic --lib` **565 passed / 36 ignored**（最终字节 159.19 s）、`sabotage-domain --lib` **444 passed**（4.77 s）、`cargo check --all-targets` 两条目标干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有一条；入库基底为自己的 P189b `5d96eba`，推完 173 个 sabotage 路径逐文件比 blob 全 SAME。

**——P191a 落地（`7827c80`：无机器回放的手柄半由会话自己的 `$42DE` 与旋钮位置导出，记录输入清零）**：**Phase B 消费的设备字节全部是"域自己答出来的"，记录下来的板子读数只剩对账真值一个身份**

- ★`decide_and_tick` 从 `tick(count, buttons)` 换成 `Game::tick_positions(POTS_AT_REST, false)`：读**会话自己的** `$42DE` 决定这一帧读哪根 port，count 由旋钮位置经 `paddle_count_for_position` 导出；每帧两条新断言把导出的 count／按钮对回板子当时的读数。★重启格换成位置门 `restart_from_press_at_positions`，校准对与帧体那一格都不再有人手写。
- ★端口普查（新增 `PADDLE_PORT_ONE` 这个名字）：五种子 68,351 个政策帧中会话自己答 port 1 共 **34,171** 帧（约一半），闸门加一条"两侧各占 1/4 以上"的反常数断言。
- 牙两条（1.8 s 内咬住，已回滚）：旋钮别开 `[0.05, 0.30]` ⇒ `replay frame 0` 导出 count 12 而板子留 0；`fire = true` ⇒ 按钮 `[true,true]` 而板子 `[false,false]`。
**本批不证明**：★**端口选择在这条流上不可观察**（静止时两根 port 同答一个 count），"选错端口会被抓"的证据在 `domain_host_position_tests`（`PARK = [0.05, 0.30]`），本批不冒充；★旋钮位置是骑法前提（`device_readings` debug-assert `0.0`）而非前端拧动；★每条流仍按同一种形状回放；★oracle 仍是步进过机器的 Phase A；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 0。
闸门：`sabotage-semantic --lib` **565 passed / 36 ignored**（最终字节 150.98 s）、`sabotage-domain --lib` **444 passed**（未改域代码）、`cargo check --all-targets` 两条目标干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有一条；入库基底为 swashbuckler 线 `7a18be0`，推完 173 个 sabotage 路径逐文件比 blob 全 SAME。


---

## P192a（代码 `72318fc`）— 帧内副作用统一视图：加分抽屉 `$5BB8` 与 `Game::frame_effects()`

**这一步在整条线上的位置**：P167a 给了帧的写流，P170a–P173a 把四条读页轴放上同一条帧内位置轴，
P174a 把第一条**副作用**（三条响串）放上来，并写下"score and RNG tomorrow"。P192a 兑现 score 那半步：
`ScoreArrival{addr=$5BB8, delta, 加后分数, position}` 成为第六个帧内窗口，与页面写流共享装载开关
（理由与 `arm_sound_arrivals` 的同款警告一致——位置全零是唯一会撒谎的读数）；`Game::frame_effects()
-> FrameEffects{page_writes, spkr_reads, score_events}` 第一次让"这一格改了哪几笔页、响了几次 `$C030`、
加了几分"从一次调用里同时可读，且三个数全部出自会话自己。

**证了什么**：加分在帧内的**位置**（小数加法之后、重画遍之前；到达记录含擦除遍、不含自己的数字）；
`$5BB8` 的 XOR 先行律不被记录器挪动；擦画两遍未被合并（写笔数>净改字节数）；开局帧的三段响串
call A–转子–call B 在写轴上同序、页面每笔改动都有署名画手；空抽屉是装载着的空。
新证人 4 条 ⇒ domain **444→448**；semantic **565−36 同数**（159.3 s）。

**没证什么（都记在闸门外的账上）**：板子侧每帧页面改动笔数尚无真值可喂——`FrameTruth` 本批未动，
这条到达轴目前只有域侧自报＋边界整页等兜底（下一批的接入点）；加分事件尚未在真实击杀帧与板子
逐笔对账；RNG 仍是边界字段等——帧内十几处 RNG 写者里 `$5BB8` 只是唯一同时付分的那一处，
这半截名字作为点名欠账写进了 `FrameEffects` 的 doc。

**完成度**：残差一分未减 ⇒ 仍 **≈70%**。买的是"副作用可读性"这块系统集成地基（评测文档 P188 阶段
判断里"帧内副作用统一视图"那一条），不是页面残差的收小。

---

## P193a（代码 `f3f559f`）— 帧净改页面接进骑法与无机器回放：`Screen::net_page_changed()` 与板子的两页图像逐帧同数

**这一步在整条线上的位置**：P167a 给了帧的写流，P170a–P173a 把四条读页轴放上同一条帧内位置轴，P174a 把三条响串放上来，P192a 把加分（`$5BB8`）放上来并留下"`FrameEffects` 只有域侧自报"这句话。P193a 兑现的正是那句里最硬的一格：**页面那一格从此有一个板子也能答的数**。板子不留写流，只留帧两侧的两页图像，所以"本帧净改了几字节"是它与域共用的唯一一个页面量；写笔数仍只有域知道。

**证了什么**：`Screen` 的净账窗口（帧初快照＋标记位图，`anchor_net` 幂等、窗在帧结束后保持开着让读方在 tick 之后读、下一扇门 close-then-anchor）；三扇帧门（`tick_on` 与两扇重启门）各下一道门，`begin_frame` 故意不重锚，于是重启帧的窗口覆盖"开局图＋帧体"；★清页是一趟写遍（`$5D8B` 把 8 KiB 全写 `$00`），`Screen::clear` 因此标记整页——少这一笔重启帧板子 89／域 66，差的正是死亡印版留下、无人重画的 23 字节；★旗舰骑法每帧两侧同数（短喷子流 979 个真值边界里 912 个动过页面、合计 42,436 字节，逐帧相等）；★无机器回放把净账记进流（`ReplayFrame.net_bytes`／`StreamPayload.net`／`StreamClaims.net_sum`）并钉住六条流的形状（42,436／138,521／四命族 912,188·1,145,748·843,869·932,319·1,510,662）；★新证人五条把净账自己的四条律钉成律（没写过不算／帧内翻回原值不算／存回帧初值不算／整页清黑**算**）。
★顺带抓出一条真 bug：`RideState.previous_page` 以前只在留在 `MAIN` 的帧上推进，跨死亡、park、重启都不推，于是新命第一帧的"板子的差"其实是四帧累计（942 帧板子 89 对域 1）。三处把游标推到当前边界之后两侧同数——**这条与喇叭轴同一条豁免：离开 `MAIN` 的帧不欠帧体的账，但下一帧的数必须是一帧的数**。

**没证什么（都记在闸门外的账上）**：帧内**顺序**（净账只看两帧之差，看不见谁先谁后，所以它不能替代到达轴）；RNG 帧内到达与 `$5BB8` 加分时刻仍未在真实击杀帧与板子对账（P192a 那两笔欠账原样）；净账是"域记录集 ⊇ 板子差异集"这条可伪证观察的**计数**版，子集关系本身没有逐字节钉；死亡帧自己的页面改动两侧都不认领；**写笔数**仍无板子真值可喂。

**完成度**：残差一分未减 ⇒ 仍 **≈70%**。买到的仍是系统集成地基（帧模型与页面状态之间那条可对账的缝），不是页面残差的收小；★闸门时长如实记录：semantic 从 159.3 s 涨到 182.3 s（逐字节扫描版 217.5 s，位图跳字收回三十五秒）。

---

## P194a（代码 `1b5d784`）— 净账落到地址级：板子的差集必须落在域的写标记集里，漏记的字节当场报 `$地址`

**这一步在整条线上的位置**：【P193a】把"本帧净改了几字节"变成两侧同数，但它在"没证"里留了一句自己的账——**净账只是"域记录集 ⊇ 板子差异集"这条观察的计数版，子集关系本身没有逐字节钉**。P194a 兑现的就是那句。它不给世界添新的一格，而是把已经接上的那条缝改成**不能靠抵消过关**的形式：这属于系统闭合期的工作（把已经成立的观察换成伪不了的形式），不是又一条机器规则。

**证了什么**：域新增两条只读问句 `Screen::net_marked_at(offset)`／`net_marked_bytes()`，并把两问句的分工钉成文档——"存过吗"与"存过**且**值变了"之间那个差是**写了又落回原值**（擦画成对、merge 落在原值上），合法且通常非零，所以两者不可互换，缺口只许朝一个方向存在。律本身在三处落地：骑法每一帧（不只带 `nets_counted` 的那一族）、重启帧（停车页→重启页，正是"清页是一趟写遍"该负责的帧）、以及**无机器回放**（会话自己的标记对记录下来的板子两页图像——没有机器在场的那半程也被地址级约束）。回放侧另钉两条账：`baseline_lost == unrecorded`（唯一的洞＝板子没留图像的死亡帧，洞的大小写死）与 `net_bytes_checked == net_sum_covered`（逐字节数过的差异字节＝总数账在被覆盖边界上的和；顺带证明回放的基准游标与骑法"一帧"的游标看的是同一对图像，即【P193a】那三处游标修正的下游证据）。域侧两条新证人把"标记在"与"过滤器拒它"分开钉；`clear()` 在开窗内标记整页、关窗后一枚不留 ⇒ 门的 close→anchor→body 次序承重。
★**这条为什么不是把总数换个写法**（实测，0x8ACE 一跨命）：3,161 个比页边界上板子看见 **197,584** 字节动过，而域标记 **533,727** 字节——其中 **336,143**（占写量 **63%**）是"写了又落回原值"，**两页图像法根本看不见这 63% 的绘制动作**。同一组数也就是"完成度不该因为尺子变细而抬"的根据：能被逐帧对账的页面观察，天然只覆盖写入行为的一小半。

**牙**：摘掉 `xor_draw` 里那一笔 `note_byte_stored` ⇒ 两条新域证人当场红，且骑法 16 ms 红在 `frame 0: the page byte $3264 differs between the board's two images (0xFF -> 0xBF) while this frame's write window holds no mark on it`——**先于总数断言开火并报出地址**。回滚全绿。没单独量的那条如实记下：回放侧逐字节断言自己那次红（变异先在骑法半程开火，单独量要改造假注入路径），它目前只有"5 条流绿＋那条恒等式"这一层证据。

**没证什么（都记在闸门外的账上）**：★**写笔数仍无板子真值**——"哪些字节动过"钉到地址级之后，一帧内的**顺序**与"第几笔"仍然看不见（机器不留写流，下一步要么换口径要么加探针）；标记集不区分同一字节存两次；死亡帧边界上回放仍只有总数账（板子在那里没有图像可比）；RNG 帧内到达与 `$5BB8` 加分时刻的欠账原样；★另有一条测量教训入档：首版存活地板写成 `>100_000` 把短流（42,346 个逐字节比较）红掉了——**地板要用恒等式，不要用拍的绝对数**。

**完成度**：残差一分未减 ⇒ 仍 **≈70%**。★闸门时长如实记录：semantic 182.3 s → **194.3 s**（逐字节循环落在本来就要扫 8 KiB 的比页里，是本批口径的代价，不是回归）；domain 453→**455**。

**——P195a 落地（`6058e51`：帧内的随机数第一次有了位置，板子总线上的每一笔 RNG 存储与域的到达窗口逐笔对上）**：**"边界随机数相等"降级成这条轴的副产品**

- ★取证通道换了：融合层把 `$52EE` 当一个步，pc 普查读不到例程内部；**存储普查**不受融合影响（每笔 6502 存储都过 `Bus::write`）。`CensusBus` 记下每一笔写 `$42E4/$42E5` 的 pc、字节、以及本帧此前已发生的 HIRES 存储数，读回这一对字节就得到**每一次抽样之后**的 16 位字——机器自己的逐笔轨迹。
- ★静局普查钉死：720 帧／**8 个写点**／**20,385** 笔，其中 `$5324`+`$532C`＝20,160 笔（**每一帧恰好 14 对**，与碎片存活无关），余下 225 笔属 4 个不持页的写点。低字节先落高字节后落也钉进折叠函数。
- ★域侧新轴 `RngWriter`/`RngArrival`/`RNG_ARRIVAL_CAPACITY`/`Screen::rng_arrivals()`（同一把 `page_changes_armed` 开关）＋ gross 计数器 `Screen::frame_store_count()`；骑法 719 帧：14 笔值逐笔相等＋14 个帧内位置逐笔相等（间隔 10＝该槽绘制一遍的 10 笔存储）＋每帧 HIRES 存储总数两侧相等，累计 **274,810**（本台账此前没有的对账维度）。
- ★**货币是选出来的，不是假设的**：`page_changes` 只记净额变化的字节（【P194a】：533,727 笔标记里 336,143 写了又落回原值），用它数会把整段绘制一遍压成同一个数——第一次跑报 `0, 0, …, 0` 而"看着仍递增"。到达位置因此走 gross 存储计数（与板子同货币），`position` 只被要求不许越过它；牙②把 `stores_before` 换回旧货币 ⇒ 骑法 `frame 0 slot 0` 红（板子 140／域 0）。
- ★牙三颗（回滚后复跑绿）：删 `feed.note_rng_step` ⇒ 域证人＋骑法红；换货币 ⇒ 骑法红在 `frame 0 slot 0`；加分 XOR 挪到擦数字之后 ⇒ 域证人红。新增证人 3，闸门 domain **458**／semantic **567 passed·36 ignored·202.1 s**／check 干净／fmt 净／clippy 两 crate 内仍只剩既有那一条；推完 174 个 sabotage 路径逐文件比 blob 全 SAME。
**本批不证明**：4 个不持页写点（72 帧／225 笔）的**帧内顺序**——值仍只在边界闭合；每帧存储总数相等不兑现成逐 cycle 同序；那条无机器证人的夹具一字节都不画，位置不是它证的；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增行为 0（钉子数只增不改）。

**——P196a 落地（`d50e467`：帧内的页面写入第一次逐笔对账——域的存储流与板子总线上的存储流同长、同序、同字节）**：**"这一帧是按什么顺序写的"从域的自述变成两侧同数的事实，而画手标签第一次被 31 个 pc 的分组计数管住**

【P194a】把自己的欠账写得很明白：净账落到地址级之后，"帧内的**顺序**与"第几笔"仍然看不见"。三条旧尺子都碰不到它——页面在边界上逐字节相等（【P147a】起）、每个边界上板子改动的字节集合都落在域的写标记集合里（【P194a】）、每帧的 HIRES 存储**总数**两侧相等（【P195a】）。一帧完全可以按错误的顺序画完，留下同样的字节、同样的笔数，而上面三条全部读绿。

★**这条轴需要什么样的货币，是先要回答的问题**。`Screen::page_changes` 是**净额**记录：一笔合并如果落回原来那个字节就不进流；【P194a】在一条命上量到 533,727 笔标记里有 **336,143** 笔属于这一类。6502 那边没有这种记账——`STA` 落地就是落地。两种货币之间没有单调映射，拿净额账去对齐机器的一笔存储，会得到一个双方都"看起来递增"而实际无关的数（【P195a】已经为这件事栽过一次：位置改用净额时全帧报 `0,0,…,0`）。所以本批加的是**总账存储流**：`Screen::frame_store_stream()` 记录本帧每一笔页存储落在哪个页偏移上、按发生的先后，配套 `Screen::frame_stores_by_writer(PageWriter)` 给出按画手分组的总账笔数。两者与【P193a】的 net 窗口同生（`anchor_net` 重置，因此重启帧的窗口照旧覆盖"开场画面＋帧体"），与 `page_changes` 共用 `arm_page_change_log` 这把开关（★未武装时生产路径只多一个分支，不分配），页面等价性看不见它们。

★**机器这一侧的答案在总线上，不在断点上**。【P195a】的 `CensusBus` 本来就骑在总线写入口上，本批给它加两样：本帧页存储的**偏移流**（`Bus::write` 的到达顺序）与**按 pc 分组的笔数**。★总线**没有写第二份**——把 `Ridden` 开出 `pub(crate)` 读口给新证人用，是【P162b】"两份同源投影会各自老化"那条教训的又一次执行。

★**读数一（逐笔同序）**：静局（词 `$8ACE`）骑到自己的自然死亡，**719 帧**、每一帧两条流等长且**每个存储序号上的页字节相同**，全命 **274,810** 笔。★**读数二（标签两侧同数）**：这条命真正写过页的 pc 有 **31** 个，分给五个画手——碎片 `$544D`/`$5457` **201,320**；伞兵（无伞 `$4BEE`/`$4BFF`/`$4C10`/`$4C21`/`$4C32` ＋身体 `$4C43`-`$4CE3`）23,904；飞艇 `$63BA`-`$640C` 49,520；炮身摆动 `$4665`/`$4673`/`$4681`/`$468F` 48；炮座 `$6C43`/`$6C4A`/`$6C51` 18。五者和恰为 274,810，`Untagged` 每帧为 0。这 31 个 pc 全在【P96a】那 68 位点普查表里；本批做的不是重新发现它们，而是把那张表的归属换成**唯一可比较的形状**（pc → `PageWriter`），并对**键集合**本身负责：表外 pc 按 pc 名当场红。★**读数三（重写从第一帧就是主流）**：第 0 帧那 280 笔只碰到 **10** 个不同页字节——"把这一帧刚写过的字节再写一遍"不是边角情形，而是常态，这也是净额账为什么不能当坐标系的同一件事的另一面。

★**牙（三颗，全部回滚后复跑绿）**：① `xor_draw` 把合并字节倒序发出（**页字节一字不变**）⇒ 存储流证人红在 **frame 620 的第 280 笔**（机器 `5601,5602,5603,5604` 对域 `5604,5603,5602,5601`），而页面逐字节／净账／每帧总数**全绿**——这条事实此前没有任何证人看得见；顺带量到这条命**第一笔多字节合并**就落在 frame 620 第 280 笔。② 炮座那一遍改报成 `BombDraw` ⇒ **只有**画手证人红（`bomb-draw made 0 page stores on the board and 18 in the session`），域单测 462 全绿、存储流证人全绿 ⇒ 两条轴各自持有不同的事实。③ 存储流改成"每个字节每帧只记一笔"⇒ 两条证人红在 frame 0（机器 280 对域 10）⇒ 总账货币承重。

★**本批的自纠**：新模块起初漏挂 `#[cfg(test)]`，`sabotage-semantic` 自己的 `hex_ledger_tests` 立刻把它当生产代码红出来（`domain_store_stream_tests: 4 bare, not in the ledger`）。与【P157a】`d8b382f` 同族：**记录投影必须逐个挂 `#[cfg(test)]`，文档在前、属性在后**。补属性后复绿。

**本批不证明**：★**周期**——这条流是存储先后，不是时序；与非页存储（零页草稿、`$40xx` 记录块）的交错仍未看。★【P195a】那四个不持页的 RNG 写点（72 帧／225 笔）仍未放置。★炸弹／弹壳／枪口／记分／init 五个画手在这条命里**按测量为零**（静局 720 帧就死，波次 4,637 才武装）——零不等于证过，它们归会开枪的骑法；画手标签两侧同数也**不等于**画手算出的字节对（那是页面逐字节轴）。★一颗词、一条律、一条命。★**残差一分未减**：零规则改动、无 `Game::tick()` 长程逐帧差分，**整体完成度不因此提高**（仍 ≈70%）。

**闸门口径**：`sabotage-domain --lib` **462 passed**（458→462，4.9 s）、`sabotage-semantic --lib` **569 passed / 37 ignored**（567→569，205.4 s；★37 里多出来的一条是本批的站点普查探针，不参与常规闸门）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩 `domain_standalone_replay_tests.rs:426` 那一条（**行号未动**）、裸地址棘轮未动（17 生产文件／33 位点／0 裸写）。★改动 5 个文件；入库基底为 swashbuckler 线的 `98a3934`，推完 **175** 个 sabotage 路径逐文件比 blob 全 SAME。**这条轴下一条**：HIRES 存储按写点对账已闭合，剩下的帧内顺序缺口在**读侧与副作用侧**——`$81` 炸弹接触与 `$4C8E` 伞兵那两条读页轴尚未接进写流的同一坐标系（【P171a】点名仍挂着）、★`$5BB8` 加分时刻在**真实击杀帧**上的对账、PARK 旋钮流、以及最终 `Game::tick()` 长程逐帧差分与运行时去模拟器。

**——P197a 落地（`9b7b83b`：三个不持页的 RNG 写点被放进帧轴——画手自己记账，持页的调用方定日期）**：**RNG 这条轴从"两处有位置"变成"除了 burst 之外处处有位置"，而两种通货（总线存储数／随机数抽取数）被分开钉住**

【P195a】把最重的那一对写点（`$5324`/`$532C`＝弹壳步，一帧恰好十四对）放上帧内位置轴之后，在"本批不证明"里留下了四个写点：它们的页不在调用者手里，所以窗口只能计数、不能放置。P197a 收下其中三个，并把"为什么只能计数"这件事本身变成被证的东西。

★**放置的姿势：画手记账，持页者定日期**。`update_para_drop`（`$441C`）与 `update_flier_create`（`$61A3`）都不写页面，因此它们**答不出自己那一笔落在帧的哪一格**——把页递给它们是让例程去猜。本批让这两个例程返回 `RngSteps`（`RngStep{writer, detail, rng_after}`：这一笔把 `$42E4:$42E5` 改成了什么），由持页的帧模型 `clock.rs::note_rng_stores` 调 `Screen::note_rng_steps` 逐项转成到达记录，姿势与【P196a】的 `note_sound_burst` 相同。三个新 `RngWriter`：`FlierDropRotate`（`$44D8`，detail＝轮次 0..3）、`ParaDropGate`（`$4552`，detail＝被接受的 flier 槽）、`FlierCreateStep`（`$61A9`/`$61AE`，detail 0＝低字节、1＝进位才写的高字节）。

★**通货这件事在本批又出现一次，而且先咬了我一口**。`CensusBus` 记的是**总线上的存储**，`Screen` 放的是**一次随机数抽取**——八个写点里七个是 `STA`，只有 `$61AE` 是 `INC $42E5`，而机器忠实于 NMOS 的读-改-写：读、**把旧字节原样写回**、再写新值。于是新证人第一次跑就红在 frame 48："机器在已放置的站点存了三笔，会话只记了两笔到达"，把整帧的 `ALLDRAWS` 打出来是 `$61A9 → $0F`、`$61AE → $E9`、`$61AE → $EA`——三次"存储"、两次抽取。结论写进了两处 doc：`CensusBus::logical_draws()` 把同 pc、同地址、且值恰差一的那对折叠成落地的一笔；放置类证人只说抽取口径，总线普查测试保留总线口径（那才是总线），而【P195a】那句"其余 225 笔"现在读作 **215 次抽取 ＋ 10 次写回**。这与【P195a】"位置不能用净额记录数"是同一条教训的第二次落地：**对齐机器的账之前，先问两边数的是不是同一种东西**。

★**读数（词 `$8ACE` 的静局，骑到自己的自然死亡，719 帧）**：`$44D8` **96** 笔、`$4552` **23** 笔、`$61A9` **50** 笔、`$61AE` **10** 笔——低/高之比 50:10 是机器自己的进位比，不是采样选择。逐笔核对三样：writer 与 pc 对得上、会话记下的词在那一笔之后与机器存入的字节对得上、`stores_before` 与该笔之前的 HIRES 存储数对得上；★更强的一层是**交织**：这些到达与那十四笔弹壳到达在同一帧里谁先谁后，两侧逐笔相同——这是任何"逐站点计数相等"都给不出的。每帧 `RngArrivals::overflow == 0`，最忙一帧 **21** 笔（十四个弹壳步＋四次轮转＋一个门＋一次创造步的两笔），这就是 `RNG_ARRIVAL_CAPACITY` 由 24 抬到 48 的实测依据。四个仍不放置的站点里三个已归位，剩下的 burst 那一对在这条命里落在**最后一帧**（玩家死亡炸开坦克那一帧）的 **36** 笔抽取。

★**牙（四颗域侧证人，全部不依赖机器；跑完回滚）**：① 选中循环一次记满 **8 步＝`RNG_STEPS_CAPACITY`**，两种 writer 交替、轮次号 0..3、每一步只动它该动的那个字节、末步等于例程的终值；② **被否掉的门照样记一笔**——机器把这一笔花掉了，无论降落是否成立，所以"记不记"不能由降落结果决定；③ 创造步 `$00D0`→两笔、`$070C`→一笔（低字节必写、高字节进位才写）；④ 被 spawn 门挡住的创造**一笔不记**。另把上限变成不变量：`Screen::note_rng_steps` 无条件 `assert_eq!(steps.overflow(), 0)`——丢一笔就意味着帧上有一笔机器做了而帧轴没有，这与日志是否武装无关。

**本批不证明**：★`$5169`/`$5171`（burst 的 `+$7B` 步）——`add_shrapnel` 是纯函数，六个调用点里多数手里没页——仍只在帧边界闭合，那 36 笔抽取被显式命名成 gap（1 帧／36 笔），不是被装作不存在；★三个新写点彼此之间、以及与弹壳步之间的**周期**序仍未证，这里的通货是每帧计数与抽取内序；★一颗词、一条命，48 的窗口只有 21 这一条实测读数压着。★**残差一分未减**：本批加的是记录与接缝，不是世界规则；没有 `Game::tick()` 长程逐帧差分，**整体完成度不因此提高**（仍 ≈70%）。

**闸门口径**：`sabotage-domain --lib` **466 passed**（462→466，5.3 s）、`sabotage-semantic --lib` **570 passed / 37 ignored**（569→570，203.1 s／另跑 204.7 s）、`cargo check --all-targets` 两条目标干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs:426`、hex 棘轮仍是 **17 生产文件／33 位点／0 裸写**（新增的四个地址只以常量与文档形式出现）。★入库基底 `fb2fb7e`（DD2 线那一笔——第一次 push 被 non-fast-forward 拒过一次，按规程基于新 tip 重开快照后推上），推完 175 个 sabotage 路径逐文件比 blob 全 SAME。

**——P198a 落地（`3619b0e`：burst 的 `$5169`/`$5171` 放上帧轴，静局 gap 1 帧/36 笔 → 0/0）——**

- ★**姿势换了**：不持页的例程不再需要"被搬到持页者身体里"才进得了帧轴——`add_shrapnel`（纯函数）把整条逐笔存储链经 `ShrapnelSpawnResult::steps` 交给调用者，**谁有页谁定日期**。六个调用点里枪座 explode 边有页（`GunTimerWorld.screen`，P77c 就有的形状），静局死亡那一帧的 36 笔自此全部落账。
- ★**机器的次序就是落账的次序**：explode 边在机器里是 `$6C0B` redraw_gun → `$6C0E` 基座 → `$6C1B` burst `JSR $510E`，两次写页都在 burst 之前——放置断言（`stores_before`）逐笔与总线普查对得上，说明这不是猜的位置。`$5169`/`$5171` 都是 `STA`，不涉及【P197a】的 `INC` 读-改-写折叠。
- ★**两笔存储＝一次抽取的两个时刻**：`$5169` 落地那一刻 RAM 里是高**旧**低**新**——牙把这条钉进无机器夹具（低笔高字节＝上一轮的高、逐笔等于手工 `+$CF7B` 链、链末笔＝结果字），语义侧 `domain_shrapnel_tests` 每个 diff 例同时加钉链末笔＝机器终值。
- ★**读数（词 `$8ACE` 静局 719 帧）**：burst 低 **18**／高 **18**（一次调用、18 碎片——正是计数律的表上限）；最忙一帧 **50** 笔 ⇒ `RNG_ARRIVAL_CAPACITY` 48→64、`RNG_STEPS_CAPACITY` 8→40。gap 从 (1, 36) 改钉 (0, 0)。
- **本批不证明**：★另外五个 `add_shrapnel` 调用点（`updates.rs` 逐处具名注释）——静局买不到它们，本条骑法的 0/0 不等于六站闭合；要一条会打死坦克／打下一枚炸弹的骑法（与 `$5BB8` 真实击杀帧同一条限制，P199a 队首）；周期序仍未看。
- **闸门口径**：`sabotage-domain --lib` **468 passed**（466→468，4.9 s）、`sabotage-semantic --lib` **570 passed / 37 ignored**（200.1 s）、`check --all-targets` 干净、fmt 净、clippy 只剩既有那条、hex 棘轮 17/33/0。
- **完成度**：残差一分未减 ⇒ 仍 **≈70%**。

**——P199a 落地（`fff0d74`：第一条会开枪的骑法，站点普查 8→12 站；未接线的 burst 记成具名 gap）——**

- ★**击杀那一侧的帧体第一次被骑到**：借 `domain_survival_bot_tests` 的政策（`decide`／`BotView`／`BotHistory`／`Latch::new(0x59)`，词 `$8ACE`，adopted 中途开局），volley 律骑到 **5,128 帧**自死／**975 发**／终分 `$0014`；逐帧断言一条没省（RNG 词净等＋帧 HIRES 存储总数等＋弹壳步 14/帧逐笔值与位次等）。
- ★站点普查 8→**12** 并逐站钉数：`$5BC1` 记分 XOR **95**（＝域 `IncreaseScoreXor` stamp 95，1:1）；`$5E3B`/`$5E4D`/`$5E58` 枪口三连混合各 **1,195**（三站等量＝每发跑齐三笔）。
- **本批不证明**：`$5BC1` 与枪口三连只对了计数；未接线的 burst 调用点第一次有了板子数——**106 帧／2,184 笔** `$5169`/`$5171` draw 无到达，记成具名 gap 而非折进已放置总数（已放置只有 gun-explode 链 30 笔）；一颗词、一条命；残差未减 ⇒ 仍 **≈70%**。
- **闸门口径**：`sabotage-domain --lib` **468 同数**、`sabotage-semantic --lib` **571 passed / 37 ignored**（200.75 s，570→571）。

**——P199b 落地（`64e4da8`：枪口三连混合放上帧轴＋记分 XOR 逐笔对账）——**

- ★新 `RngWriter::MuzzleMix`（混合 `$5E38`/`$5E4A`/`$5E55`，存储 `$5E3B`/`$5E4D`/`$5E58`，detail 0/1/2）：`fire_shell` 手里有页，逐笔当笔落账，**三笔全部在闪光字节之前**（闪光是这一遍的第一笔页存储 ⇒ `stores_before = 0` 承重）。
- ★骑法逐帧逐笔：**95** 笔记分 XOR＋**3,585** 笔枪口混合，writer／存入字节／帧内 HIRES 位次三样全等——P199a 的四个新站点由"计数相等"升级成"逐笔放置"。域侧新证人 `a_paged_launch_stamps_the_three_muzzle_mixes`（三连次序＋逐笔 `rng_after` 链＋整帧窗口只有这三笔）。
- ★**量具教训（牙自己被抓）**：把 mix2 挪到闪光之后 ⇒ 域证人红在 `mix 2 was placed after 1 page stores`；但**第一跑它是绿的**——净窗口没开门时 `stores_before` 断言是虚的，补上 `close_net_window()`／`anchor_net()`／`begin_frame()` 帧门才咬实（【P194a】"量具先于断言"同族）。
- **本批不证明**：burst 五站仍未接线（106 帧／2,184 笔原样在账）；周期序仍未看；一颗词一条命；残差未减 ⇒ 仍 **≈70%**。
- **闸门口径**：`sabotage-domain --lib` **469**（468→469）、`sabotage-semantic --lib` **571 passed / 37 ignored**（203.9 s，同数）。

**——P199c 落地（`c5934d5`：剩下五个 burst 调用点全部接上帧轴，骑法 gap (106, 2,184) → (0, 0)）——**

- ★**六种姿势各接一次，`$5169`/`$5171` 在六个调用点上都有日期**：`detonate_bomb_slot`／`bomb_detonation_step` 收 `Option<&mut Screen>`（`clock.rs` 无页那一支仍走具名 gap）；`bomb_shot_tail` 在声音与 `+$19` 记分**之前**落账＝`$6B20` 自己的次序；`spawn_para_shrapnel` 经 `update_paras_inner` 的 `Option` 页落账（与旁边的加分同一姿势，`$4B4B`/`$4B5A` 的机器序保住）；`ShellTails::burst` 与 `ShrapnelTails::burst` 改为**返回** `RngSteps`，由调用点经 `FrameFeed::note_rng_steps`／`ShrapnelFrameFeed::note_rng_steps` 在 `JSR $510E` 那一刻落账。
- ★骑法证人从"计数相等"升级成逐笔配对：全命 **2,214** 笔（`$5169` **1,107** ＋ `$5171` **1,107**）writer＋存入字节＋帧内位次全等，而钉的这个数就是同一条证人站点普查自己数出来的两个数；gap **(0 帧, 0 笔)**，两个计数仍钉着（买不到某一站时它们先动，证人不会静默变绿）。
- ★**容量是量出来的**：最忙一帧 50→**78** 笔（弹壳步＋自己的槽步＋kill 尾 burst 同帧；打下一枚炸弹那一帧要爆两次）⇒ `RNG_ARRIVAL_CAPACITY` 64→**128**，读数写进 `screen.rs` 的 doc 并钉成断言。
- ★**牙按站点逐个跑（八站，帧号＝首现处）**：`detonate_bomb_slot` 红@5029／削伞兵 `$6089` 红@186／打炸弹 `$6B2F` 红@4975／打飞艇 `$690F` 红@1002／破片打身体 `$551F` 红@3373／破片打飞艇 `$5612` 红@2130。★**两站没咬动**：`bomb_shot_tail`（这条骑法从没把炸弹打下来过）与破片削降落伞 `$5527`（没有碎片削掉过降落伞）⇒ 这两处的落账只是例程自己的次序，**尚无板子证人**，已在源码注释点名，补证人挂账。
- **本批不证明**：上述两站无证人；burst 存储与非页存储的周期序；一颗词、一条命；★**残差一分未减**（零规则改动）⇒ 仍 **≈70%**。
- **闸门口径**：`sabotage-domain --lib` **469 同数**、`sabotage-semantic --lib` **571 passed / 37 ignored**（201.7 s；★`the_four_life_ride_replays_with_no_machine` 的净页形状与数一字未动＝落账不动一个页字节）、`check --all-targets` 净、fmt 净、clippy 两 crate 内仅既有 `domain_standalone_replay_tests.rs:426`。

**——P199e 落地（`ca0379b`：绘制那一遍改成按字节跑，击杀的爆片链落回 `$6A90` 字节循环内）——**

- ★**规则**：`$6A90` 的合并循环按字节跑——`$6AA5 sta ($7D),Y` 落一笔，`$6AA7 cmp`／`$6AAA beq` 只问这一笔，`$6AAC jsr $6AC9` 就地扫描，所以一次击杀的整条尾巴（`$6B1D` 爆片 RNG、声音对、`jmp $5BB8` 之后记分那 42 笔页面写）落在同一个字节循环之内、`$6AAF iny` 之前。域此前先合完整张八字节精灵再扫描：把 burst 放在 8 笔页面写之后，而关掉融合层跑同一条 `$69D6` 帧的机器 store census 说只有 1 笔。改动＝新原语 `Screen::bomb_pass_byte`（`bomb_pass_contacts` 变成它的包装；擦除那一遍不动，它在 `$6AD6` 就返回），`bomb_frame_with_screen_and_scan` 的绘制那一遍逐字节驱动。副带语义＝尾巴重画过的页面正是这张精灵后一个字节合并进去时看到的那一页。
- ★**例程级放置证人** `a_killed_bombs_burst_is_dated_before_the_score_it_precedes`：同一 boot 案例跑两侧，逐笔比 `$5169`/`$5171`/`$5BC1` 的 writer／字节／落在第几笔页面写之后，再逐笔比整条页面 store stream（50 笔全等）；并钉住记分 XOR 是这条链的最后一笔且与 burst 共享同一个 `page_before`（＝它 ahead of 自己的 42 笔数字写，【P195a】那条读法第一次出现在真实击杀尾上）。★夹具教训：arm 与开窗是同一扇门——只 `arm_page_change_log` 而 `frame_started=false` 时 `note_byte_stored` 直接返回，每一笔 `stores_before` 全是 0，正是【P162b】那条"全部钉在位置 0"的假读数。
- 牙两颗（跑完已回滚）：删 `bomb_shot_tail` 的 `note_rng_steps` ⇒ 红（机器 29 笔 vs 会话 1 笔）＝【P199c】登记的 B 站无证人洞合上；把尾巴挪出字节循环（终态一字不变，只错序）⇒ 红（8 vs 1）。两颗都咬不住页字节——这条帧的页字节本来就全等，可见性来自【P196a】那条 gross store stream 轴。
- **本批不证明**：★证人仍是**例程级不是骑法级**——开火骑法 5,128 帧没打下过一枚炸弹，`$6B06` 在一条命 5,283 帧（四条被搜的命合计 32,040 个边界）里跑 0 次，长跑不出现这种帧；★E1 `$5527` 破片削降落伞仍无证人；★**残差一分未减** ⇒ 仍 **≈70%**；新增证人 1、新增行为 1。
- **闸门口径**：`sabotage-domain --lib` **469 同数**、`sabotage-semantic --lib` **572 passed / 37 ignored**（196.28 s；旧证人零转红，含五种子无机器长跑与两条 store-stream 对账）。

**——P200a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P200a'` 找：破片削降落伞 `$5527` 的例程级放置证人，【P199c】牙扫最后一个无板子证人的落账点合上）——**

- ★**规则**（域里【P199c】已实现，本批买的是放置证人）：`$5491 TestShrpHitPara` 碰撞支 `$5504` 按 `CPY #$04` 分两支——命中落在 para_img 前四行（伞盖）走**削伞支**：`para_status`←$FF、记录存活、`JMP $5527` **跳过 `$5BB8` 不涨分**；机身行则清记录＋加 2 分再落 `$5527`。`$5527` 用 para 的 old_y/x 装 5 参数调 `$510E add_shrapnel`（type 1），再 `$554D` 给撞击破片重载 `$76` 窗。★与炸弹 `$6A90` 相反，**破片碰撞判定不在画页遍里**——`$5460` 是不写页的探针、`$5491`/`$5552` 读 `$76` 窗与目标图像，所以撞击槽自己的步存储与 burst 存储之间页上一笔不动。
- ★**证人** `a_stripped_chute_burst_is_dated_inside_the_slot_pass_that_stripped_it`（`domain_shrapnel_page_frame_tests.rs`）：P77g 机身行配方夹具把 para 上移五行（dy=0→撞进伞支），机器侧 `Ridden::census_routine` 跑 `$52EE`。三条主张：整窗 RNG 存储只落在步对 `$5324/$532C`（14 槽）＋burst 对 `$5169/$5171`（4 枚×2），`$5BC1` **0 笔**（削伞免费写进写轴）；burst 块与 slot 0 的步共享帧内 HIRES 位次、整块在 slot 1 步之前；会话到达窗口与总线逐笔同格＋gross page store stream 逐笔全等。
- 牙两颗（跑完已回滚）：删 ChutePop 分支的 `note_rng_steps` ⇒ 红（14 vs 22）；把 burst 日期推迟到该槽画腿之后（终态一字不变、只错序）⇒ 红（机器 140 vs 会话 150，差 10＝画腿合并字节数）。
- **本批不证明**：★仍是例程级不是骑法级——开火骑法 5,128 帧没有一枚碎片削过伞；★`$54BA` 的有伞/无伞两支只有有伞一支过了真机器帧；★**残差一分未减**（零规则改动；无 `Game::tick()` 长程逐帧差分），整体完成度不变（仍 ≈70%）。
- **闸门口径**：`sabotage-domain --lib` **469 同数**；`sabotage-semantic --lib` **573 passed / 37 ignored**（202.4 s，旧证人零转红）；`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 净；`cargo fmt` 净。

**——P201a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P201a'` 找：旋钮别开的无机器回放流——端口选择在重放侧第一次可被拒）——**

- ★**这条腿此前是瞎的**（【P191a】自己写在"没证"栏）：每条流都在两根旋钮都摆静止时录制，`tick_positions` 确实读了会话自己的 `$42DE`，但两 port 都答 `0`，所以"逐帧等于板子留下的计数"无法拒绝任何答案。端口选择只在 `domain_host_position_tests`（步进机器的骑法）里可观察，在重放里不可观察。
- ★**规则**：旋钮位置从编译期前提变成骑法状态——`Knobs`（`AtRest`／`Parked([f64;2])`）挂在 `RideState` 上，`bot_ride_frame` 与 `cross_the_boundary` 问 state；`AtRest` 那支逐字是旧路径，45 处调用点与所有钉数一位没动。帧体第一次在**跑之前**问"这一帧读哪个 port"，两侧各答各的（会话的 `$42DE` 对板子的 `$42DE`）；板子那一侧的计数仍来自机器：port 由板子点名，计数由【P137a】量过的"一个位置一枚计数"导出。
- ★**`$40DD` 那对寄存器从两枚钉死的数字改成一条律**：`X = RESTART_LATE_ENTRY_X`，`A = read_paddle_value(paddle_count_for_position(pots[RELOAD_TAIL_BODY_PADDLE]))`——静止时代数化简成历来钉的 `(0xFF, 0x34)`，别开时"reload tail 停在 port 1"（【P134a】推导／【P137a】实测）第一次是板子会拒绝的字节；重启门一并换成位置门 `restart_from_press_at_positions`（静止时化简成手递的 `([0, 0], 0, [false, false])`）。
- ★**证人** `a_parked_knob_stream_replays_and_both_ports_have_been_answered`：seed `0x8ACE`、park `[0.05, 0.30]`（port 0 答 12／port 1 答 75）→ 首死 2426 → 跨一次重启 → 新命 200 帧 ⇒ **2,628** 个边界无机器重放（整页 8,192 字节、声音、`$C030` 读次 80,403、净页 165,114、文本 2,521,920 格由会话自己的打印声明派生），会话派生计数普查 **`{12: 1314, 75: 1313}`**，每一枚逐帧等于骑法记下的板子答案。
- ★**把静止口径的失明写成断言**：`replay_the_stream` 返回派生计数普查并钉住——静止流必须恰好 `{0: 全部}`（前提变了就叫人重写注释），别开的流必须有 **≥2 行**（两 port 份额由既有端口普查强制）。
- 牙两颗（跑完已回滚）：①只在 Phase B 对调两根旋钮 ⇒ parked 流红在 `replay frame 0`（派生 75／板子留 12），**同一变异下五条静止流全绿**（含五种子旗舰 201.8 s）；②`RELOAD_TAIL_BODY_PADDLE` 1→0 ⇒ parked 开局 6 s 红（`$42DB` 仍装 port 1 的 `$2A`，翻转过的名义律说该是 `$34`），静止流上翻不动。
- **本批不证明**：★一条种子、一条命＋200 帧——五种子旗舰仍整条在静止前提下，本批不重录它；★park 的摆位是夹具拧的，不是前端拧出来的；`device_readings` 一帧一个计数的形状 assert 照旧挂着（旧账⑧），重启帧的两次校准读仍走 `RestartInput::paddle_counts`；★对账真值仍是步进过机器的 Phase A 记录，不是独立规格；★**残差一分未减**（零规则改动，域内生产代码一字未动；无 `Game::tick()` 长程逐帧差分），整体完成度不变（仍 ≈70%）。
- **闸门口径**：`sabotage-domain --lib` **469 同数**（5.12 s）；`sabotage-semantic --lib` **574 passed / 37 ignored**（205.3 s，573→574，旧证人零转红）；`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标净；`cargo fmt --check` 净；clippy 两 crate 内只剩既有 `domain_standalone_replay_tests.rs:426`。

**——P202a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P202a'` 找：旗舰五种子流改在 PARK 旋钮下重录，形状一位没动）——**

- ★**规则/改动**：`four_lives_then_replay` 多一枚 `pots` 参数——`POTS_AT_REST` 逐字走旧路径 `start_a_bot_ride`，其余经【P201a】`start_a_bot_ride_parked`；旗舰五种子调用点交 `PARK [0.05, 0.30]`，`PARK` 升到 `domain_standalone_replay_tests.rs` 模块级与【P201a】证人共用。域内生产代码一字未动。
- ★**形状转录**：十五条死亡帧、**68,366** 个逐字节重放边界、`SPEAKER_SHAPE`／`TEXT_PREDICTED_SHAPE`（68,381）／`PRINTOUT_CLAIM_SHAPE`／net-page 五列钉数在别开的旋钮下**一位没动**——常数旋钮不构成"移动"（`$42DF` 不武装，【P201a】机理读数在五枚种子上成立）。唯一动的是派生计数普查：`{0: 全部}` → 每流 `{12: n₀, 75: n₁}`（0x8ACE `{12: 6270, 75: 6269}` … 0xA5A5 `{12: 8927, 75: 8924}`），且旗舰证人断言每流普查的键恰为 `paddle_count_for_position` 现推的两枚计数——端口选择在旗舰全部逐字节边界上第一次可被拒绝。
- 牙两颗（跑完已回滚）：①只在 Phase B 对调旋钮 ⇒ 旗舰 27.8 s 红在 `replay frame 0`（派生 75／板子留 12），静止喷子流绿；②`RELOAD_TAIL_BODY_PADDLE` 1→0 ⇒ 0.03 s 红在 `domain_opening_tests:204`（`$42DB` `$2A` vs `$34`），喷子流绿。
- **本批不证明**：★旋钮**相关**路径（真转旋钮、`$42DF` 武装）仍只有步进机器证人；★静止旗舰五种子不再单独在闸内（静止覆盖留在喷子流与 `{0: 全部}` 断言）；★`device_readings` 形状 assert（旧账⑧）照旧；★**残差一分未减**（零规则改动；无 `Game::tick()` 长程逐帧差分），整体完成度不变（仍 ≈70%）。
- **闸门口径**：`sabotage-domain --lib` **469 同数**（4.72 s）；`sabotage-semantic --lib` **574 同数 / 37 ignored**（202.93 s，旧证人零转红）；`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 净；`cargo fmt --check` 净；clippy 两 crate 内只剩既有 `domain_standalone_replay_tests.rs:443`（行号随本批从 426 挪动）。

**——P203a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P203a'` 找：`sabotage-native --domain`——运行时第一扇去模拟器之门，屏幕背后是 `sabotage_domain::Game` 自己）——**

- ★**规则/改动**：native 玩家加第三个后端 `--domain`（`Game::Domain(Box<DomainEngine>)`）：开局走 `Game::attract`＋`opening_from_press_at_positions`（P184a/P185a 的位置门），逐帧 `tick_positions(positions, fire)`，死亡后**同一会话** `press_key`＋`restart_from_press_at_positions`；渲染把会话自己的 `Screen::page()`（HIRES）与 `TextPage::page()`（text）喂给共用渲染器；节奏用标称 47,700 周/帧。前端页基址用域导出的命名常数，零裸十六进制。domain／semantic 两 crate 一字未动。
- ★**机器证据**：20,000 帧剧本输入 score=5／high=6（high>末分＝重启门至少走过一次且重新记分）；60,000 帧多次死亡重启；高分文件跨进程回环；两次同输入进程输出逐字相同。CI 新证人 `headless_domain_engine_plays_without_a_machine` 钉确定性、score>0、`lit>0`（HIRES 分支）、`title_lit>0`（text 分支）。
- 牙三颗（跑完已回滚）：帧门换死 ⇒ score=0 红；HIRES 不拷页 ⇒ lit=0 红而 score 照常（与玩法断言正交）；text 不拷页 ⇒ title_lit=0 红。
- **本批不证明**：窗口交互路径没有显示服务器可跑（编译级＋headless 同路径）；`--wav` 在域引擎结构性静默；没有域↔机器同输入画面对拍（同输入概念不存在，画面正确性仍由 68,366 个逐字节边界背）；wasm 未动；节奏非实测；残差未减，完成度 ≈70% 不变。
- **闸门口径**：`cargo test -p sabotage-native` 2 passed；check/fmt/clippy 该 crate 自家清零；`cargo build --workspace` 净；domain 469／semantic 574＋37 ignored 零改动。

**——P204a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P204a'` 找：浏览器 API 拿到域后端，并当场买到两条机器级事实）——**

- ★**规则/改动**：拆门这件事从前端搬进域——新面 `sabotage-domain/src/front_end.rs` 把【P203a】写在 `sabotage-native` 里的门序（标题→开命→帧→死→再开命）收成三个前端共用的 `Session`，`DomainEngine` 退成 `{session, ram, fb}` 的薄壳（P203a 四枚钉数 score=5／high=6／lit／title_lit 一位没动＝转录凭证）；`sabotage-wasm` 加第三条后端 `SabotageWasm::domain()`（`framebuffer()` 必须待在非 bindgen 的 impl 块里，`#[wasm_bindgen]` 不能返回 `&[u8]`），并如实写明它答不了什么：`cycles()` 只是名义配速、`step()` 空转、喇叭流结构性为空。两处修法是域**不肯接受**换来的：命内按键必须立刻走 `Game::press_key`（旧 native 存进 `pending_key` ⇒ 那一枚键既丢在这一命里、又会在下次死亡时静默替玩家重开），开门必须走 `attract`+`press_key`+`restart_from_press_at_positions`（`opening_from_press_at_positions` 对按键环拒绝的码是 assert，前端只能拒绝成"继续停在门外"）。
- ★**机器级事实一：一根开火键在板子那一侧＝两根 paddle 按钮。** 两个后端喂同一串输入、逐帧比 215,040 字节画布：板子只按 port 0（`set_fire` 旧行为）而会话一旗答两端口时，**冷旋钮**世界（开门那一帧旋钮还停在开机值＝纯键盘主机）第 **18** 帧分家（3 字节＝一边多画一枚弹壳），最终连 frame **719** 算不算死亡都分道；**暖旋钮**（开门前先停好）同一串单端口输入 1,200 帧／1 死／1 重开 **0** 字节差。⇒ "两个索引一起按"（【P149a】那条 `$42DE` 每帧翻转）不是某条骑法碰巧重推的巧合，而是 `SabotageWasm::set_fire` 的契约；CI 把暖／冷两种开局旋钮都留下，牙扫（semantic 那一臂退回单端口）只让**冷旋钮**那条红——这条主张的适用范围因此是量出来的，不是写出来的。
- ★**机器级事实二：死亡之后屏幕仍留在最后一帧 HIRES。** 板子在 `$4044` 等人时渲染帧与**它自己上一帧**逐字节相同（连量八次停车通过）；死亡那张表只是**写在文本页里**（文本轴每个停车边界照旧在比它）而从不切上屏。于是会话把两个问题分开命名：`is_parked()`＝门外等人，`shows_text()`＝画哪一页 `= !playing && !opened`。此前它等于 `!playing` ⇒ 前端**比板子快一帧**；同一处混用还把 `pc()` 的停车判据绑死在显示模式上（`sabotage-native` 同病），两处一起改吃 `is_parked()`。
- ★**新增证人 7（域 469→474＋wasm 0→3）**：域侧——门外无键绝不骑帧／被拒的键不留在手里／命内按下的开火键 12 帧内成一枚活弹壳／死亡停车的是**同一个**会话且不记得命里的任何键（旧 native 那条 bug 的反回归牙）＋死亡后 HIRES 留在屏上八次停车通过；wasm 侧——标题与一命走浏览器 API 本身（两侧 lit>0）、★**跨引擎逐帧画布差分**穿过一次死亡＋两次停车＋一次重开（每帧 53,760 枚像素一枚不差，另逐帧比分数）、冷旋钮那条专供配对牙。牙扫三发全咬红后回滚：单端口⇒只有冷旋钮红；`shows_text` 退回 `!playing`⇒两条穿死的骑法全红；域渲染跳过页面拷贝⇒三条全红（0.07 s 即红＝画布这把尺子不钝）。
- **本批不证明**：★**残差一分未减** ⇒ 完成度不变（仍 ≈70%），新增实体规则 0；★跨引擎差分只在**旋钮停着**的世界里成立——移动旋钮在板子侧是带电荷的 555／单稳态、在会话侧是一帧一个计数，两边不可比（【P201a】把旋钮停下的理由，此处登记成主张的边界）；★`?engine=domain` 尚未接进 `implementations/rust/web/main.js`（P204b）；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器的最终验收仍未做；oracle 仍是记录真值而非独立规格；一颗词、一种输入脚本。
- **闸门口径**：`sabotage-domain --lib` **469→474**（5.0 s）／`sabotage-wasm` **0→3**（20.9 s）／`sabotage-native` **2 同数**（3.0 s）／`sabotage-semantic --lib` **574 passed / 37 ignored 同数**（203.7 s）／四 crate `cargo check --all-targets` 干净／`cargo check -p sabotage-wasm --target wasm32-unknown-unknown` 干净／`fmt` 净／clippy 我名下四个 crate 零新增（本批自引两条当场清掉：`Backend::Domain` 改 `Box<DomainBackend>`、一笔多余 `as u32`）。★**闸门口径新增一条**：共享工作区里**禁止 `cargo fmt --all`**——它会把别的任务线正在写的文件一起格式掉；一律 `cargo fmt -p <自家 crate>`。

**——P204b 落地（本批自指不写 SHA，用 `git log --oneline --grep='P204b'` 找：浏览器页面拿到第三个核心 `?engine=domain`，并为此把"没有浏览器的证人"建起来）——**

- ★**规则/改动**：新纯模块 `implementations/rust/web/engine.js`（核心选择＋欠用户的诚实说明；无 DOM／无 wasm import），`main.js` 只接线：能力探测 ⇒ 三条构造分支（镜像／域／语义）⇒ 状态行报核心名＋说明 ⇒ `?debug` 钩子多报 `engine`；`index.html` 把 `?engine=domain` 连它答不了什么一起写在页面上。**本批零 Rust 改动**（domain／semantic／native／wasm 四 crate 一行未动）。
- ★**新机理（工具面而非玩法面）：一条浏览器前端的语义可以在 Node 里被机器验证**。把未改动的 `main.js` 与 `--target web`（＝Pages 同一形状）的真实构建放进临时目录，只 shim 一件事——`init()` 无参在浏览器里是"取我旁边的 .wasm"，Node 没这个 URL，于是把同一文件的字节交给构建自己的 `initSync({module})`；其余 rAF 配速／按键环／渲染／HUD／状态行按发布形状跑。四条 arm 1.3 s 全绿：默认＝semantic 且无提示；★域 arm＝标题文本页 14,359 枚亮点上屏→按 `Y` 开一命→骑 323 个名义帧（`cycles % 47700 == 0`）→HIRES 1,499 枚亮点且画面哈希变了→喇叭恒 0 而主机不卡→`R` 回标题仍是同核心；★过期 pkg＝摘掉 `SabotageWasm.domain` 后回落 semantic＋点名缺什么＋仍可玩；拼错取值＝semantic＋可见提示。
- ★**部署面买到的一条硬约束**：`pages.yml` 的 cp 清单逐个列名会把新增的 `web/engine.js` 漏在站点外，而该文件的引用守卫只扫四个游戏页面的 `src|href`、**看不见模块 `import`** ⇒ 漏拷＝线上静默 404（与 12-15 那次 `gen/` 漏拷同形状）。cp 与产物守卫改走 `web/*.js` 通配，守卫段本地整段模拟（缺文件时 `MISSING … exit 1`）；新证人 arm 钉"main.js 每个 import 必须真的进站点"（两种 import 形状都数）。
- 牙 9 颗（跑完全部回滚）：摘能力探测／无视能力的选择器／删"speaker"那句诚实说明／任何取值都当 domain／镜像不再优先／★**标签报 domain 而背后装 semantic**（红在"域时钟必须是 47,700 的整数倍"——这条断言在验标签背后的核）／debug 钩子不报核心／cp 清单退回逐个列名／守卫退回按文件名列。★负验：拿 12-09 旧 wasm 跑 host 证人 ⇒ 立刻红在"这个构建早于【P204a】"，证人不会拿过期 pkg 假装通过。
- **本批不证明**：★**残差一分未减**（零规则改动，完成度仍 ≈70%）；★音频／指针／合成无证人（Node 无 `AudioContext`，走浏览器静音早退路）；★**死亡→停车→再按重开**这条主机协议未在 JS arm 里跨过（由【P204a】那条 Rust 证人背着，主机侧只证到起步与回标题）；★ROM 臂只证决策不证真镜像；★域核心画面对错仍由 68,366 个逐字节边界＋跨引擎差分背着；★`pages.yml` 改动只本地模拟过 shell，Actions 真跑要等下一次 Pages 构建；★两条 JS 证人不在 CI（`rust.yml` 无 node 步骤）；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做。
- **闸门口径**：domain **474 同数**（4.65 s）／wasm **3 同数**（21.03 s）／native **2 同数**（2.99 s）／semantic **574 passed / 37 ignored 同数**（201.83 s）——零 Rust 改动下"四 crate 同数"就是没顺手改 Rust 的凭证；`cargo check -p sabotage-wasm --target wasm32-unknown-unknown` 干净；fmt 净（只 `-p` 自家四 crate）。★**证人构建口径**：前端证人的 wasm 走私有 `CARGO_TARGET_DIR=/tmp/sab-wasm-target`＋`LTO=false`／`CODEGEN_UNITS=16`（40 s，命令写在证人文件头）——行为证人而非代码生成一致性证人；共享 `target/` 不作为证人依赖。

**——P205a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P205a'` 找：飞艇记录的六个活字段在融合层里全部改名，裸址账本 602→569）——**

- ★**规则/改动（零行为改动）**：用户 2026-12-15 那条验收标准——"完全消除 Rust 代码里的直接十六进制地址/变量，改为有语义抽象的函数变量实现"——继续在 `semantic_routines` 这块最大的债上推进。`ram_map` 新增六枚常数：`FLIER_OLD_X_PIXEL = FLIER_BASE+3`、`FLIER_Y = +5`、`FLIER_X_COLUMN = +6`、`FLIER_X_PIXEL = +7`、`FLIER_X_VELOCITY = +8`、`FLIER_Y_VELOCITY = +9`，融合层里 33 处 `lda/sta/adc/inc/dec/sbc/ldy_*_abs_{x,y}` 的内联地址全部换成读名字。六个名字不是发明：`domain_export::flier` 早按 `FLIER_STRIDE = 10` 把这条记录从机器 RAM 投成 `entities::Flier` 的十个字段——**同一个字节此前在两个 crate 里一个有名字一个没有**，本批把缺的那半补齐，从此投影与例程层互相约束。
- ★**这 33 处的分布就是这条记录的消费者清单**：`$6928` 投弹（`x_velocity` 的符号决定落弹道，新炸弹的 x 相位继承自记录）、`$619A` 造记录（逐字段写初值）、`$628A` 更新（把 `y`/`x_column`/`x_pixel` 镜像进 `old_*` 供下一帧擦、7 像素折回、`[$2B,$FD]` 带外退休、`y += y_velocity`）、`$5552` 碎片打飞艇、`$688A` 子弹打飞艇。文档里每枚常数都写了自己的机器出处。
- 牙（跑完已回滚）：`FLIER_X_PIXEL` 的偏移 `FLIER_BASE + 7 → + 6`（＝把 `x_column` 当 `x_pixel` 读）⇒ `domain_flier_tests::flier_update_matches_the_routine`／`flier_update_matches_over_five_frames`／`leftward_lap_retires_like_the_routine` 三条在 0.01 s 内全红，报的就是 `flier records` 这个字段的逐字段差异。⇒ 改名不是"自己和自己一致"的改写：例程层与 RAM 投影各读各的，一处偏移写歪当场被机器侧的对照抓住。
- **本批不证明**：★**残差一分未减**（零规则改动，新增实体规则 0，完成度仍按 ≈70% 记，`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做）；★`semantic_routines` 仍有 **569** 处裸址挂在只降不升的账本上，下一批候选已点名：`$6B4B..$6B5B` 炸弹记录十字段、`$5B26..$5B2C` 并行表、`$52E0..$52EC` 字形表；★老账 ★A（`$6B06` 画遍弹壳检查无真实帧证人）本批未动。
- **闸门口径**：`sabotage-domain --lib` **474 同数**（4.66 s）／`sabotage-semantic --lib` **574 passed / 37 ignored 同数**（201.06 s）／`sabotage-native` **2 同数**（3.02 s）／`sabotage-wasm` **3 同数**（20.94 s）——四 crate 同数就是"只改名、没顺手改玩法"的凭证。★**裸址账本**：`("semantic_routines", 569)`（602→569），其余五份生产文件仍为 **0**，named 地板 **210** 守住；`fmt` 只 `-p` 自家四 crate。

**——P206a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P206a'` 找：整条炸弹记录在融合层里改名，裸址账本 569→523）——**

- ★**规则/改动（零行为改动）**：继续推进用户 2026-12-15 那条验收标准。`ram_map` 新增十一枚常数——九枚记录字段 `BOMB_OLD_STATUS($6B49)`/`BOMB_OLD_X_LO($6B4B)`/`BOMB_OLD_X_HI($6B4D)`/`BOMB_OLD_Y($6B4F)`/（`BOMB_STATUS($6B51)` 已在）/`BOMB_X_LO($6B53)`/`BOMB_X_HI($6B55)`/`BOMB_Y($6B57)`/`BOMB_VELOCITY_INDEX($6B59)`，两枚表 `BOMB_DX_TABLE($6B5B)`/`BOMB_DY_TABLE($6B91)`，一枚计数 `ACTIVE_BOMB_COUNT($6CD7)`——融合层 `update_bombs`/`try_drop_bomb`/`test_bomb_shot` 等处的 **46 处**内联地址改读这些名字，账本 `("semantic_routines", 569) → 523`。
- ★**本批真正消掉的是"同一枚地址被拼两遍"**：`domain_export::bomb`（那条把 RAM 投成 `sabotage_domain::Bomb` 的投影）此前自己写了七枚 `const …: usize = 0x6b49;` 之类的字面量，与例程层各说各话；现在它读 `ram_map`。★顺带把两张**表**从偏移升格成表：`$6B5B`/`$6B91` 是按 `velocity_index` 索引的 `bomb_dx`/`bomb_dy`（域侧早有名字，`domain_bomb_tests` 逐字节钉过，`domain_bomb_frame_tests` 还专门防"九字段连写九格踩进 `$6B5B/$6B5C`"）——融合层里那三处 `adc/sbc $6B5B,Y`、`adc $6B91,Y` 从此读的是水平/垂直速度表。named 地板那本账 210→**212**。
- 牙（跑完已回滚）：`BOMB_OLD_Y = $6B4F → $6B4D`（擦除那一遍去读隔壁的 `old_x_hi`）⇒ `domain_bomb_tests` 一族 **22 条**红在 0.43 s 内（含 `bomb_update_matches_the_routine`／`bomb_active_count_matches_the_routine`／`video_contact_in_the_band_detonates_via_the_draw`）。与【P205a】那颗同族：例程层与 RAM 投影两套读法互为对方的人质，偏移写歪当场被机器侧对照抓住。
- **本批不证明**：★**残差一分未减**（零规则改动、新增实体规则 0，完成度仍 ≈70%）；`semantic_routines` 仍有 **523** 处裸址（只降不升），下一批候选已点名 `$5B26..$5B2C` 并行表、`$52E0..$52EC` 字形表、`$4370/$4371` 与 `$42F5..$42F9` 状态字节；★**老账 ★A 本批无新证据**——`$6B06`（画遍自己的弹壳检查）仍无真实帧证人；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做。
- **闸门口径**：`sabotage-domain --lib` **474 同数**（4.67 s）／`sabotage-semantic --lib` **574 passed / 37 ignored 同数**（206.2 s）／`sabotage-native` **2 同数**（3.01 s）／`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 净／`cargo fmt` 只 `-p` 自家四 crate。四 crate 同数＝"只改名、没顺手改玩法"的凭证。


**——P207a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P207a'` 找：帧的三条副作用流合成一条按总线时刻排序的序列）——**

- ★**改动性质**：零规则改动、新增实体规则 0——本批动的是**顺序层**：一帧的非绘制后果此前是三本并行的账（响／记分付费／骰子取数），现在多了一条把三者按帧内先后合成的序列，并且这条序列能被机器的总线普查逐笔拒绝。
- ★**域侧**：`screen.rs` 新增 `EffectKind{Speaker,Score,Rng}`、`SideEffect{kind,index,detail,position,stores_before}`、`SideEffectStream`（`SIDE_EFFECT_STREAM_CAPACITY = 144`，【P170a】家族第八扇）与 `Screen::side_effects()`/`side_effects_overflow()`；`SoundArrival`/`ScoreArrival` 各多带 `stores_before`；`Game::side_effects()` 转发。★推流点直接长在 `note_sound_arrival`/`note_score_arrival`/`note_rng_draw` 里，**没有新开关**——一笔副作用出现的时刻就是它自己那扇窗口记下它的时刻，因此"流"与"窗口"不可能各自漂移。★口径判断：**哑响（`strobes == 0`）进声音窗口但不进流**——总线上没有留痕的响不配占一个总线位次，所以发声那一路的 `index` 允许跳号。
- ★**机器侧把 `CensusBus`（`domain_rng_arrival_tests.rs`）扩成效应普查**，不复制第二台总线：读 `$C030` 记发声、随机数对存储记取数、`note_pc` 在 `Ridden::step` 里给记分付费记时；`grouped_effects()` 做三件折叠——破片 `$5324`→`$532C` 一对存储算**一次**取数（保第一笔位次）、`INC $61AE` 的读-改-写回折一笔、说话人 run ＝**同 pc 且间隔 ≤ 4,096**。
- ★**三条被实测否定的读法**（写在这里免得后人重走）：`$5BB8` 是 `IncreaseScore` 的**代码入口**（peek `$FFFF`，不是变量）；记分字 `$42EB:$42EC` 的存储普查**不是**付费签名（attract 路径每隔一帧写 `$9999` 再写 `$0000`）；**例程入口**早于例程自己的 `$5BBE` 骰子 XOR，会把付费错排到取数之前 ⇒ 付费记在**一次调用内第二次 `$5C12` 进入**（擦 `$5BC4`／重画 `$5BDC`），正是 `increase_score_with_screen` 盖章处。
- 证人 `a_firing_life_places_the_side_effects_in_bus_order`（新文件 `domain_side_effect_tests.rs`）：seed `0x8ACE` 那条会开枪的命骑到死帧，逐帧对长度／类别次序／`page_before`↔`stores_before`／每响 strobe 数。钉住：**5,128** 帧／**90,704** 笔／最忙一帧 **80** 笔／**318** 帧三类互相穿插／**4,979** 帧有响／**95** 帧有分（**95** 笔付费全在 `$5C12`，与【P199c】的 `$5BC1` 普查同数）；说话人站点 `{$6360: 116,878, $6CBE: 63,369}`——整个 `MAIN` 只有这两条指令碰 `$C030`；同 run 内 strobe 间隔最大 **256**，run 之间最小 **9,236**（阈值 4,096 落在中间）。
- 牙（跑完已回滚）：A `clock.rs` 把转子响挪到 CallB 响之后 ⇒ **0.18 s** 红；B 总线不再给记分记时 ⇒ **0.28 s** 红；C 容量 144→**78**（低于实测最忙帧 80）⇒ **7.27 s** 红。
- **本批不证明**：★**残差一分未减**（零规则改动 ⇒ 完成度仍按 ≈70% 记）；★这条流目前只是**记录**，画的一遍／擦的一遍／碰撞读尚未按真实帧内次序接入同一序列（那才是把 `Screen` 变成持续演化状态的那一步）；★`index` 空洞只证到发声一路；★老账 ★A（`$6B06` 画遍的弹壳检查）无新证据；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做。
- **闸门口径**：`sabotage-domain --lib` **474→477**（4.69 s）／`sabotage-semantic --lib` **574→575 passed / 37 ignored**（195.31 s）／`sabotage-native` **2 同数**／`sabotage-wasm` **3 同数**／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 净；账本 `("semantic_routines", 523)` 未动、named 地板 210 守住；`fmt` 只 `-p` 自家四 crate。★**教训一条**：新证人模块在 `lib.rs` 里漏掉 `#[cfg(test)]`，会被【P165a】裸址闸门当成生产文件读（`bare` 里冒出一行，两条 `hex_ledger_tests` 同红）——`the_gate_reads_this_crate` 就是这条坑的围栏。

**——P208a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P208a'` 找：第二个游戏整局的整页长程差分压到零）——**

- ★**改动性质**：零规则改动、新增实体规则 0，但**关掉了一根从未被测量的轴**。`domain_page_long_sweep_tests.rs` 的模块文档自己点名过一条限制——那些刺激"never play a second game"；重启那根轴对重启后 500 帧断言的一直是「机器还在 `MAIN`」，深相那条骑的是一条**命**（822／864 帧）而不是一**局**。本批把机器骑到**第二次 game over**：三颗种子各骑完第一局到它自己的钥匙环（213／137／137，钉死在既有表上）→ `Y` 走一次 `Game::restart_frame` → 再骑到机器第二次离开 `MAIN`（**1,360／851／753** 帧）→ 八帧停着的钥匙环。
- ★**结论是零**：全程逐帧整页 8,192 字节与机器一字不差、debt/foreign 两本账为 0、状态账 `diff_fields` 为空，唯一容许的是**游戏结束那一帧**那句既有口径（`restart_pending`：域已抬起、机器晚一步），而且本批把它钉成**只允许出现在那一帧**。域在第二局里重画 **57,142／43,683／23,731** 笔页面字节（钉成实测值），全程只吃 `Game::tick`／`Game::restart_frame`，帧内一次 `peek` 都没有。
- 牙（三颗，跑完已回滚，`updates.rs` 与 origin 逐字节 SAME）：**T1** 伞兵落点 `PARA_STOP_ROW[ground]` +5 ⇒ 第二局**帧 268** 红，报落地那一串三件套（`sound_pair ff/00 vs 00/02`、`ground[26] 0x00 vs 0x01`、`paras[0].status 127 vs 0`）；**T2** 走路人 `walk_y = PARA_STOP_ROW[dug]+4 → +5` ⇒ 第二局**帧 1,216 的状态账**红（`walk_y 178 vs 177`）；**T3** 只把**画走路人那一笔**的行 +1 ⇒ 同一帧**页面**漂 11 笔、全记 debt、行 177–185。★1,216 > 864：这两颗牙咬在**其它页证人都到不了的深度**上，说明第二局不是第一局的复述。
- **本批不证明**：★**完成度仍按 ≈70% 记**——消掉的是"没量过的轴"，不是规则缺口：这条轴的残差从头就是零，没有任何**既有**残差被减小（按用户口径，只有让残差真的动的批次才算推进）；★第二局仍是静局＋播种波（会开枪的骑法没进第二局）、只三颗种子、无第三局、未问难度推进；★老账 ★A（`$6B06`）无新证据；★`Game::tick()` 长程逐帧差分**仍以板子为预言机**，运行时彻底去模拟器仍未做。
- **闸门口径**：`sabotage-semantic --lib` **575→576 passed / 37→38 ignored**（203.39 s；新证人 `a_second_game_closes_its_page_like_the_first` ＋ `#[ignore]` 观测探针 `p208_probe_second_game_page_axis`）／`sabotage-domain --lib` **477 同数**（4.71 s）／`sabotage-native` **2**／`sabotage-wasm` **3**／`cargo check --all-targets` 净／`fmt` 只 `-p` 自家四 crate；裸址账本 `("semantic_routines", 523)` 与 named 地板 210 一位未动（新码全在 `*_tests` 文件，不进生产名单）。★同批改两处过期口径：`never play a second game` → 「until 【P208a】」（并保留仍成立的前半句）；`$4B3D` 那族"无证人"补上【P207b】的更正（行读数早有机器证人 `the_collateral_spray_row_uses_the_pre_dig_height`）。

**——P209a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P209a'` 找：开火 bot 的第二个游戏骑到自己的 game over，第二次跨界进闸门）——**

- ★**改动性质**：零规则改动、新增实体规则 0，动的是一条**断言轴**——"死亡边界律在第二次边界是否复现"。此前闸门（`the_survival_bot_rides_through_a_restart`）只跨一道界，之后的游戏骑满 800 帧就收，从不让第二局结束；三条命长骑在 `#[ignore]` 里且出口帧不钉值。
- ★**新证人** `domain_survival_bot_tests::the_firing_bot_rides_the_second_game_to_its_own_game_over`（seed `0x8ACE`，16.6 s）：第一局 2,426 帧出口（P98a 的数复测未动）→ 跨界 → 第二局被同一政策骑到**它自己的** MAIN→`$4044` 出口 **7,729** 帧（第二局 5,300 帧逐帧全契约零漂移）→ **第二次**跨界（两次停放帧页静止＋`$C030` 静默、Y 键、`$40DD` 的 X/A 按律推得并与机器寄存器对表、重启帧整页＋全字段）→ 第三局干净骑 121 帧。全程摸过 555,849 个页面字节；净页轴 7,781 个边界——机器 556,062 字节像差、域 1,438,816 笔记录 store。
- ★**边界律不是"第一遍恰好成立"**：`cross_the_boundary` 从参数进来的闩、按律推的 `$40DD`、重启帧的净窗逐字节印记，在第二个边界逐字重演成立——这把 P134a／P182a／P201a 买下的律从一次性事实升成"每一次边界"的事实（闸门内两次）。
- 牙（三颗，跑完已回滚，`player_policy.rs`／`updates.rs` 与 origin 逐字节 SAME）：**T1** `VOLLEY_COOLDOWN_FRAMES` 2→3 ⇒ 开火节拍移动，第一出口 2,426→3,235，钉值当场红；**T2** 走路人画行 `walk_y +1` ⇒ 逐字节净页轴在帧 2,166 `$23E7`（0x08→0x04 无印记）咬红；**T3** `GAME_TWO_EXIT` 钉值 +1 ⇒ 地板在 7,729 < 7,730 咬住——新轴本身有牙。
- **本批不证明**：★**残差一分未减**（零规则改动 ⇒ 完成度仍按 ≈70% 记）；第三局只骑 121 帧，第三局终局与第三次边界无人声称；`the_survival_bot_rides_three_lives` 照旧 ignored，本批不删不动。
- **闸门口径**：`sabotage-domain --lib` **477** 同数（4.71 s）／`sabotage-semantic --lib` **576→577 passed / 38 ignored**（196.22 s）／native **2**／wasm **3**／`cargo check --all-targets` 干净／`fmt` 干净；hex 账本 `("semantic_routines", 523)` 与命名地板一字未动——新代码全在测试文件里。

**——P210a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P210a'` 找：老账 ★A 第一次有了真实帧证人——炸弹画的那一遍亲手 retire 一条活记录，store 在 `$6B06`）——**

- **证了什么**：`$6B06 STA $6B51,X` 是【P159a】退休 store 名单里唯一从没被任何真实骑法观测到过的一枚（【P160a】进一步证到真实骑法里"每一格都死在行闸 `$6AE7 cpy $77`"）。新证人 `p210_a_real_frame_the_bomb_draw_pass_retires_its_own_record`（`domain_bomb_draw_kill_ride_tests.rs`）拿【P156a】那条骑法（seed `$0000`／bombs-first 手型／密集触发）停在帧 **4,965** 的边界，帧体按 `MAIN→MAIN` 拆雷跑，写序里出现了它：`pc 0x6b01` 弹壳记录 `y.hi` `0xd0→0x00`（扫描那一格读 `$431D`，X=0），随后 `pc 0x6b06` 把 bomb[1] `status` `0x03→0x00`。同帧 `$6010`／`$6A6F`／`$6A79` **零写** ⇒ 不是那三条退休路代劳。其余钉值：分数 BCD `+$19`、`sound_pair == [6,1]`、`exploding_gun_counter` 不动、弹壳 0 存活、`bomb_status_after[1] == (1,0,3)`（死前镜像 ⇒ 下一帧欠一遍擦除），随后两帧接同一合同。这一帧也正是【P156a】那条自然 `$6010` 退休（4,966）的**前一帧**：同一条下落的记录，早一帧死在画它的那一遍手里。
- ★**造的是弹壳，不是帧**：只挪那枚记录的九个字节（整字节＝扫描要比的那一行与那一列），起点用帧自己的运动闩反解（可转向那一支 `SHELL_DELTA_TABLE[angle*4]`，八步）；合并、接触、扫描、双写、骰子、记分全由板子当场产生，标准合同（`diff_fields` 空＋整页 8,192 字节逐字节相同）由 `p156_trace_from` 自己把关。
- ★**两条机器级机理**：① 画到一半的扫描比的是**整字节**（记录偏移 0/1/3＝`active`/`x.hi`/`y.hi`）——本批早先误以为比小数位，那是每次 dry run 静默失败的病根。② `$6A9C inc $77` 在 store **之前**步进 ⇒ 比较行＝合并行 **+1** ⇒ 弹壳点不亮自己那一格：【P160a】的行闸不是运气，是这个 off-by-one。
- ★**一条命的普查**（同一条命，死在 f5,282）：画的一遍到达时**已亮**的合并地址 **10** 处，落在"刚获得字节列"的记录底下者 **0** ⇒ 原设计的形（获得列＋自点）在真实骑法里不存在。探针计数：活边界炸弹读 **187**（全部向右）／获得字节列 **41**／被 `y ≥ $9B` 地板拦掉 **9**／预览可看两帧 f4,964 与 f5,050。★**编号坑记录在案**：探针自己的计数器比 `p156_ride_to_boundary` 的帧号**小一**（f4,964＝骑法编号 4,965）。
- **牙（诚实口径：四颗里只有一颗咬红）**：**T1** 删 `scan_for_kill` 的行闸 ⇒ 硬红（域记分 **56** vs 机器 **25**，破片随即分叉）。**T1b** 行闸换成"行+1"那一支——**没红**（别的格也满足，且本帧可见结果相同）；**T2** `shell_hits_bomb` 的 `dcol >= 2`→`>= 3`——**没红**；**T2b** `dy >= 4`→`>= 8`——**没红**（这一帧弹壳检查根本不发言）。全部已回滚（`rules.rs`／`updates.rs` 与推前快照逐字节 SAME）。⇒ 本批只买到"行闸承重"。
- **本批不证明**：★**残差一分未减**（生产规则零改动 ⇒ 完成度仍按 ≈70% 记）；★这一帧的接触是**摆出来的**——普查显示这条命里"世界自己递给画的一遍的接触"为 0，本批判的是"这条路机制上真会走、走起来就是这一串字节"，不判"机器自己会走到"；★只钉 slot 1 一帧；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做。
- **闸门口径**：`sabotage-semantic --lib` **577→578 passed / 38→39 ignored**（203.51 s；新增 1 条钉死证人＋1 条 `#[ignore]` 普查探针，单跑新证人 5.73 s）／`sabotage-domain --lib` **477 同数**／`sabotage-native` **2**／`sabotage-wasm` **3**／`cargo check -p sabotage-semantic --all-targets` 干净、新文件零 warning／`cargo fmt` 净。裸址账本 `("semantic_routines", 523)` 与命名地板 210 一位未动（新码全在 `*_tests` 里）。★顺手把 `p156_trace_frame_watched` 拆出可复用的 `p156_trace_from`（`pub(crate)`），跨文件借那条骑法不必复制帧体合同。

**——P211a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P211a'` 找：走路人块 `$5B26-$5B2C` 加两枚全局状态在融合层里改名，裸址账本 523→487）——**

- **证了什么**：用户那条标准（生产 Rust 里的 16 位地址必须换成有出处的名字）在**第三个家族**上落地，而且第一次落在**两个 crate 共用**的一块字节上。`ram_map` 新增八枚常数 `PARA_HORIZ_MVMT`/`WALK_IN_PROGRESS`/`PARWALK_X_HI`/`PARWALK_X_LO`/`PARWALK_Y`/`SABO_ANIM_MODE`/`ACTIVE_BOMBER_COUNT`/`GUN_BASE_ONCE_FLAG`，`semantic_routines` 里 36 处内联地址改读它们；`domain_export` 里这八枚的第二份拼写改成 `crate::ram_map::…` ⇒ **命名总数仍是 212、重复拼写 −8**。前一批（【P206a】）买的也是"唯一出处"，但那是投影侧抄一遍；这次是例程层与投影侧**同时**改读同一份定义。
- ★**名字来自投影，不是新词汇**：六枚逐一对上 `SaboteurWalk` 的 `horizontal_mvmt`/`walk_in_progress`/`walk_x_hi`/`walk_x_lo`/`walk_y`/`anim_mode`，两枚全局对上 `DomainSnapshot::active_bomber_count`/`gun_base_drawn`；文档注释逐条列作证者（`domain_ground_band_tests::PARA_HORIZ_MVMT`、`domain_saboteur_tests::WALK_BASE`、`domain_flier_tests::BOMBER_COUNT`、`domain_shell_chain_feed_tests::IDLE_ARM_GATE`、`domain_sound_tests::BOMBER_GATE`、`domain_gun_timer_tests::GUN_BASE_ONCE`、`domain_restart_tests::ONCE_FLAG`）。
- ★**机器事实（改名时不得不读明白的那些）**：`$5B2A` 是 x 的**八分之一列**——两颗进/借位点对 7 比较就是这么来的（`got_set` 进位、`on_right_5a49` 借位后把低位还成 6）；`$5B2B` 由"脚下地面行 +4"导出（【P208a】的 T2 咬的就是这枚 +4）；`$42D5` 由 `update_fliers` 每帧清零后逐条轰炸记录递增，`sabo_comm` 拿它当"屏幕忙，别起走"的门，声音层拿它当 idle 效果的闸；`$6C5B` 只在第一次炮座擦除时抬起，重启与画台座同趟清掉，所以第一次爆炸是**第二次 XOR**（会把台座再擦掉）。
- **牙（一颗，硬）**：`PARWALK_Y = $5B2B → $5B2A`（擦画那一遍读隔壁的 x 低位）⇒ **10 条证人 2.33 s 内同时红**：`the_deep_phase_page_closes_when_the_walker_draws`（整页）、`domain_walk_draw_tests` 三条、八种子那族 `the_saboteur_*_walk_*` 三条、`the_ground_band_writer_is_the_walking_trooper_drawer`、`the_difficulty_ladder_walks_to_its_ceiling_on_the_board`。★比【P205a】/【P206a】那两颗更硬：这次**例程层与投影读同一枚错字节**，状态账因此自洽，先红的是**页面**（人画在错行上）⇒ 改名标准的守门人是逐帧页面差分。跑完已回滚，四份文件 sha1 与推前快照逐字节 SAME。
- **本批不证明**：★**残差一分未动**（零规则改动、新增实体规则 0 ⇒ 完成度仍按 ≈70% 记）；`semantic_routines` 仍剩 **487** 处裸址（只降不升）；★`$5B2D`（与 `$5B26` 成对那枚）**没有**立名字——融合层 0 处站点，只有文档注释写了"成对"这一句；★`Game::tick()` 长程逐帧差分与运行时彻底去模拟器仍未做。
- **闸门口径**：`sabotage-semantic --lib` **578 passed / 39 ignored 同数**（198.24 s；本批不加证人，同数即"没顺手改行为"的凭证）／`sabotage-domain --lib` **477 同数**（4.82 s）／`sabotage-native` **2 同数**（2.98 s）／`sabotage-wasm` **3 同数**（20.96 s）／`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` 两条目标干净／`cargo fmt --check` 四 crate 净。账本 `("semantic_routines", 487)`（文档段落与 `BUDGET` 同批改口径）、named 地板 210 守住（实测 212）。

**——P212a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P212a'` 找：域核心第一次把自己每一帧的喇叭预算交给前端——`Session::frame_spkr_reads()` 加 wasm/native 两条"帧→名义帧边界"的流）——**

- **这一步在整张图里的位置**：这不是取证批，是**运行时能力**批。【P203a】/【P204a】把"屏幕上跑的是域自己"这扇门开起来的时候，欠了两块表面：`cycles()` 是名义配速（仍挂着），以及**喇叭流结构性为空**——`spkr_toggle_count()` 恒 0，`--domain --wav` 写静音文件，浏览器上 `?engine=domain` 那条 arm 甚至把"听不到"钉成了一条断言。本批把后一块关掉：域侧的每帧 `$C030` 预算（`Game::frame_sound`，【P207a】已经逐笔对过真总线）**本批不重复证明**，只是第一次把它送到前端。
- **口径**：`count` 现在是**读数**（那一帧真的花了几笔 `$C030`）；`positions` 是**名义的**（一帧的笔全落在该帧 `frames × 47,700` 的边界上，与 `cycles()` 同一把尺）。这条界线同时写在 wasm 模块头、native 的 `--wav` 警告、`NOTICE.domain` 文案与三处 doc 里——文案批改动一并被 JS 证人钉住（不再允许说 "stays silent"）。
- **机器级测量（报告，不当断言）**：① 1,741 帧的 wasm 骑法里前端累计 **38,053 笔**，逐笔（计数＋戳）等于参照会话的逐帧自报和；② 最忙的一帧 **49** 笔 ⇒ `FrameSound` 那句"九笔"是**一次调用**的代价（`$6CB8` 跑 `X = 9..=1`），不是一帧的上界——第一版当上界写 27，被证人当场打回；③ 两次死亡所在的帧自己 **0 笔**（连同死亡前四帧也是 0）⇒ 域模型里 parked 段只能跟在一具安静的帧体之后，于是"parked 不产笔"今天只是烟测，咬不动"按调用累加"那一类错（这条限制写进证人文件头，免得下一批误以为它有用）。
- **顺手清掉的两处假东西**：wasm 里那台给域后端冒充空总线的共享 `NO_BUS` 静态整块删除；native 旧证人那句"没有任何非零采样字节 ⇒ 静音"从来不可能失败（`synthesize` 在闩低时写 `-AMPLITUDE`＝−32767 而不是 0），换成数过零次数——空流现在给 0，真的会红。
- **完成度口径**：**零生产规则改动、残差一分未动 ⇒ 仍按 ≈70% 记**。这块表面让"脱离模拟器自主运行"少了一个必须回退到机器后端的理由（音频轴），但帧钟仍是名义配速、`step()` 仍是 no-op、逐帧整场差分与长程独立运行那两道硬门槛一位没动。

**——P213a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P213a'` 找：会开枪的骑法名册整个读完，画遍自然击杀的普查裁决为负）——**

- **这一步在整张图里的位置**：【P210a】用九枚 poke 的字节第一次让 `$6B06` 在真实帧里落下，并如实写下"这一帧的接触是摆出来的"。P211a 把"世界自己把接触递给画的一遍"记成队首里仍开着的一半。本批把这一半**读到底**：不是再造一条接触，而是把板上最密的会开枪的骑法（【P207a】那条 5,128 帧、95 笔付费、90,704 笔总线副作用的命）的**退役名册**整个读完——此前只有 P210a 形那条命（4 笔退役）被逐帧归过因。
- **量到的**：出口帧 5,128；炸弹退役 **2 笔，都在弹壳段**（同帧一枚弹壳共退役，【P156a】`$5FBF` 的签名），炮跟/引爆段一笔没有（这条命的律躲得好），画遍形状 **0 帧**。判定不是事后猜 pc：每一帧步进前用一次性会话预跑"世界自己的下一帧"（连选通都照搬），以排除法余数认定"这一帧只可能是 `$6B06`"，全程逐帧整页 8,192 字节对齐——名册因此是板子的，不只是域的。
- **三张名册合起来读**：【P159a】4 笔退役无 `$6B06`；【P210a】5,282 帧里 41 个 gained 边界 0 个 lit 接触（10 个 lit 接触无一在 gained 列上）；本命 5,128 帧 0 帧形状。**对已测刺激而言，画遍的 kill store 从不自己开口**——这条律到目前为止唯一的真实帧证人仍是构造出来的，而且是**因为测量**才必须是构造的。这不是不可达证明：能移动这本账的下一步是**合法发射计划的反解**（选发射帧与瞄准键，让弹壳由世界自己长到那一格），已列队首。
- **牙的口径更新（本批另一笔实在的收获）**：对着骑法闸门（不是对着【P210a】那条对画遍形状敏感的证人）重打【P210a】没咬住的三颗：`shell_hits_bomb` 收紧 `dcol 2→1` ⇒ **6.8 s 咬红**（frame 4,975，页面存储 526 对 508）——真实死亡踩在双列命中盒的第二列，列边界承重；`dcol 2→3`、`dy 4→8`、`dy 4→1` 全绿——弹一帧走 ≈ 数行，`old_y` 之下第 1..7 行的拒绝带在帧采样里被整帧跨过。**"承重的是列边界，不是行带"**：这就是【P210a】三颗牙没咬住的机内原因，此后不要再把行带的绿读成"律没被用到"。
- **证人卫生**：clippy 的 `assertions_on_constants` 抓出【P207a】一条"反空转"断言判的是常数（恒真、永不可能红），改判实测值；另清掉【P210a】证人里两处多余引用/转换。此后 `sabotage-domain` clippy 0 条，`sabotage-semantic` 只剩既有的 loop-counter 一条。
- **完成度口径**：**零生产规则改动、残差一分未动 ⇒ 仍按 ≈70% 记**。本批把两条"没量过的轴"（画遍自然供给、命中盒行带覆盖面）量成了零/边界读数，与【P208a】同理：移动的是"未量"到"量过且为零"，不是页字节。两道硬门槛（`Game::tick()` 长程逐帧差分、运行时去模拟器）一位没动；新的最近杠杆按便宜程度是 `restart_pending` 常设豁免与发射计划反解两条。

**——P214a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P214a'` 找：字段账最后一条常设豁免收口）**

- **这条豁免是什么**：自 P83a 起，每一条逐字段差分证人都在死亡帧上容忍一条 `restart_pending: domain=true machine=false`——因为导出只看 RAM，而"这局打完了、板子在等一笔键"在 RAM 里没有对应的字节。34 处串散在 18 个文件里，是字段账唯一的常设豁免（另一条 `printout` 是导出边界本身，不在此列）。
- **收口的方式不是删断言，是让机器侧有答案**：`machine_restart_pending(pc) = (pc == $4044)`——**程序计数器就是那枚字节**。`SemanticMachine::domain_snapshot` 用它填这个字段，文档写清它是唯一非 RAM 字段；`domain_export::snapshot` 仍只读 RAM。
- **域侧必须同时补一格**：`Game::attract` 也把这面旗抬起来。冷开机的板子停在**同一个** `$4044`（`boot_to_title` 回 `KEYLOOP`），`Session::boot_to_title` 一直回 `Boundary::Parked`——旗子只是把那个答复写进快照。于是"空域状态就是板子开机坐的边界"从"除一处豁免外全等"升成**逐字段全等**。
- **量到的三条事实**：① 两次等待的 `$GUN_DESTROY_TIMER` 字节**相同**（都 0x00）⇒ 旗子的含义不可能是"计时器归零"，只能是"pc 在等待环里"；② 区分两次等待的是**页面**：开机一站 0 个亮点，死亡一站 224 个亮点；③ 一笔键从同一扇门（`restart_step`）出去，两侧在**同一帧**落旗。
- **删掉 34 处之后整套闸门仍绿**（579→580）＝这条等价在全部语料的每个死亡边界与每个非死亡帧上都成立，不是挑一条骑法凑的。牙 T1（把判据退回恒 `false`）在 15 s 内让 `domain_tick_frame` 一族红 7 条＝豁免是**被满足**才删的。
- **口径影响**：字段名落后于语义（两个等待共用一个叫 `restart_pending` 的字段），改名已列队首①；`sabotage-domain` 自己的 478 条对这颗旗**没有任何约束**（摘掉 attract 那颗 `true` 只在 semantic 侧红）——**只有板子管**。
- **完成度口径**：**零新增世界规则、页面残差一分未动 ⇒ 仍按 ≈70% 记**。本批移动的是**字段账**（唯一常设豁免→零）与域的状态模型（attract 现在知道自己坐在等待环上），不是页字节。两道硬门槛（`Game::tick()` 长程逐帧差分、运行时去模拟器）一位没动。

**——P215a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P215a'` 找：破片碎片记录块 12 枚数组按一条布局律入库）**

- **这块地址是什么**：`$5850..$58F7` 是弹壳破片（shrapnel）的记录块——**12 枚并行的 14 字节数组**，一枚字段一页：`x_pixel_x8`/`x_column`/`x_velocity`/`y`/`y_velocity`/`color`/`status` 与它们的 `old_*` 镜像。生产代码里这族地址此前散落 **35 处裸点**（账上记 33），每处都得单独背"这是第几枚字段的第几槽"。
- **入库靠的是一条律，不是一张表**：`字段地址 = SHRAPNEL_BASE + 字段序号 × SHRAPNEL_FIELD_STRIDE`，`stride` 就等于域自己的槽数 `sabotage_domain::SHRAPNEL_SLOTS = 14`。于是 `ram_map.rs` 只多**一枚新字面量**（`SHRAPNEL_BASE = 0x5850`），其余八枚（`y`/`color`/四枚 `old_*` 等）全是派生表达式；既有 4 枚（`x_column`/`x_velocity`/`y_velocity`/`status`）保留字面量当**清单见证**——律与清单必须同时绿。
- **三处清单见证（不是猜的）**：`CPX #$0E` @ `$53FA`（绘制遍的槽循环上限）与 `CPX #$0E` @ `$5189`（退役扫描）钉住槽数＝14；`LDX #$0D` @ `$5D1D`（init_game 的碎片初始化循环）钉住那一步在块内的步长。块本身在 `$5840–$58F7` **没有任何反汇编条目**＝纯数据；`$58F8` 是 `LDA $42E8`（`check_sabotage`，被 `$412F` 的 `JSR $58F8` 调用）＝块的右界与一枚例程入口，本批照留。
- **纠正了两条旧注释里的错**：① 旧注释说字段"twelve bytes apart"——**错**，是 12 枚字段、间距 **14**（牙 T3 把 stride 改成 12 立刻在同一条断言上红，见下）；② 旧注释说 init_game 那 12 笔存储铺满 12 枚数组——也**错**，只铺 **11** 枚：`STA $585E,X`（`x_column`）被写了两次，而活跃的 `x_pixel_x8` 在初始化里**根本不写**。
- **两块语义顺带落到名字上**：`$5896` 那枚 `status` 是**碎块等级**（0＝空槽/已退役，≥3 才是大碎块——只有大碎块跑伞兵/飞艇的接触判据 `$5351`；低于第 150 行的退役规则在 `$53E9`），域字段仍叫 `status`（本批没改名）；`$58A4` 那枚是**绘制颜色**（`$5257` 从 `$52E1` 取来 `STA $58A4,X`，随后被载入 `$8F` 参与 XOR 掩码对）。擦的一半读 5 枚 `old_*` 镜像（`$58B2→$83`、`$58CE→X`、`$58C0→Y`、`$58DC→$86`、`$58EA→$8F`，`jsr $5420`），画的一半读活跃镜像并把活跃镜像回写 old（`$5375-$5390`）；两半各自把自己那一半的 status 递给精灵助手（镜像走 `$52FA`、活跃走 `$5339`）。
- **账动了多少**：`semantic_routines` 裸点 **487→454**（33 处换成派生名＋2 处顺带），`named` 实测 **213**（下限 210 未动）；其余五个生产文件仍为 0。
- **牙**：T1 `SHRAPNEL_FIELD_STRIDE = SLOTS + 1` ⇒ **0.92 s 红 39 条**， witness 直接点名"field 1 (x_column) is not one stride further…"，另有 `domain_tick_frame`/页面/绘制/闸门新鲜度一族行为红；T2 把 `color` 挪到 `base + 5*stride`（与 `status` 同址）⇒ **红 38 条**，witness 给出"field 6 (color) … left 22678 right 22692"。**T3 记为哑牙**：`stride = 12`（旧注释声称的值）咬的是**同一条断言**——同一颗牙换个错值，不算第二颗，别再重试。三笔改动全部 `cmp` 验字节回滚，回滚后 witness 重跑绿。
- **没证什么**：**零新增世界规则、页面残差一分未动**；`$52E*` 那 31 处（破片发射参数块，就在同一间屋子上游）与 `$4370/$4371` 那 13 处仍挂着；`$5896` 的域字段名仍是 `status`；`$58F8` 仍是裸的绘制入口调度键。
- **完成度口径**：**仍按 ≈70% 记**。本批把一块 12×14 的场地从"背地址"变成"一条律 + 三处清单见证"，移动的是**裸址债**和两处**旧注释错误**，不是页字节。两道硬门槛（`Game::tick()` 长程逐帧差分、运行时去模拟器）一位没动。

**——P216a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P216a'` 找：破片生成器的参数块按"一格一角色"入库）**

- **这块地址是什么**：`$52E0..$52EC`——**十三枚相邻的临时格**，`$510E`（`add_shrapnel`，七个调用点）在这里存放它从栈上 `PLA` 出来的六个入参、替调用方存起的 X/Y、以及四枚循环计数。生产代码里这族地址此前散落 **31 处裸点**（30 处格内＋`$52D0` 表 1 处），每处都得单独背"这是第几枚格、装的是哪个参数"。
- **它和【P215a】那块的区别值得说清**：碎片刻记录块是 `field × stride` 的二维阵列，这里**没有 stride**——一格一个角色，角色次序就是入口 `PLA` 的出栈次序。所以本批的"律"只有两条，而且都是可测的：① 十三格**连续无洞**（`BASE + 格序`）；② 整块落在本 crate 自己的 `CODE_RANGES` 留给 `$510E..$526C` 与 `$52EE..$5646` 两段代码之间的**数据带**里——生成器把参数存在两段代码中间的空地上。
- **十六进制少了，靠的是把名字对齐域侧已有的名字**：`sabotage_domain::ShrapnelSpawn` 早就有 `kind`/`row`/`col_lo`/`col_hi`/`x_velocity_bias_raw`/`y_velocity_bias_raw` 六个字段，`ShrapnelSpawnResult::last_slot` 就是 `$52E5`。于是 `ram_map` 里这十三枚格直接以那些字段命名——【P153a】那条"纯函数 vs `$510E` 兼容例程"的差分从此两头读得通。`domain_export` 里第二枚拼写 `$52E5` 也收进同一出处（照 `GUN_BASE_ONCE_FLAG` 的先例）。
- **机器侧量到的角色（每条都有 listing 地址）**：`$52E0` 颜色重掷预算（入口 `#$01`；`($42E5>>1)&3==0` 那四分之一概率改 `#$FF`＝此后 255 片每片重掷）；`$52E1` 本次 spawn 的绘制色（**只写不读回来** ⇒ 不许重掷时旧碎片的颜色留着）；`$52E2` 碎片等级 `0..=4`（`CMP #$03` 与记录块 `SHRAPNEL_STATUS` 的那个 3 是同一道门）；`$52E5` **扫描游标——块里唯一跨调用的那格**（从它续扫、走时写回 ⇒ 连着两声爆炸不会都从 0 号槽抢位）；`$52E6` 本次还剩几片＝`$52D0[kind] + RNG_LO&3`；`$52E7` 色表行偏移＝**同一笔 PLA** 的 `kind<<4`（一枚入参对机器有两重身份）；`$52E8`/`$52E9` 起始列低/高字节（高字节直写 `SHRAPNEL_X_COLUMN`，低字节散进 `x_pixel_x8` 与每满 7 列的进位）；`$52EA` 起始行；`$52EB`/`$52EC` x/y 速度基值（入口 `ASL`×3 之后才存，所以高位置 1 就是"朝上喷"）。
- **证人把"布局"和"落点"分开钉**：`the_spawner_parks_every_parameter_in_its_named_cell` 先逐格比 listing 拼写的地址并检查跨度与数据带，再**真跑一遍生成器**（六个入参各不相同、RNG 选在走 `#$01` 分支的那一侧）断言每格装着它名字声称的那个参数（两枚速度偏置是移位后的值），并钉住"弹片数＝表值＋`RNG_LO&3`""扫描从 handed 的游标往后走""一次 spawn 只发一种颜色且那颜色来自 `$52DC` 色表"。
- **账动了多少**：`semantic_routines` 裸点 **454→423**（31 处），`named` 实测 **214**（下限 210 未动）；其余生产文件仍 0。
- **牙**：T1 `SHRAPNEL_SPAWN_ROW` 指到隔壁 `$52E9` ⇒ **红 135 条／31.3 s**，证人点名"cell 10 (SHRAPNEL_SPAWN_ROW) 不是隔一字节"，行为侧红得可解释（机器 `y=21` 对域 `y=45`，差 **24**＝`0x49-0x21`＝row 读成了 col_lo）；T2 基址挪一字节 ⇒ **红 63 条／203.6 s**，证人报"`SHRAPNEL_SPAWN_COLOR_REROLLS` 在 0x52e1，listing 拼的是 0x52e0"；T3 把 `$52D0` 指到 `$52CB` ⇒ **红 150 条／30.1 s**，但证人红在**字面量钉**那一条 ⇒ 块尾那条"弹片数＝表值＋随机零头"的断言被前面的断言挡住，**本批没被独立咬过，记为半哑**。三笔全部 `cmp` 验字节回滚。
- **顺手纠正上一批的一个数**：【P215a】队首把"最便宜的一族"记成 `$52E*` **31** 处——按 `hex_ledger` 同一把尺重测，这块只有 **30** 处（＋`$52D0` 1 处），**31 处那一族是零页的 `$42F4..$42FD`**。新队首已按重测值改写。
- **没证什么**：**零新增世界规则、页面残差一分未动**；同一间数据岛里剩下的**七枚散布表**（`$52BC/$52C1/$52C6/$52CB` 四张 stride-5 的 mask/half 对、`$52D5` 速度掩码、`$52DC` 颜色表）本批没命名；`$52EE` 仍是裸的例程入口；块里这些格除游标外**没有**域字段——本批对齐了两边的名字，没有把格搬进域。
- **完成度口径**：**仍按 ≈70% 记**。移动的是裸址债（31 处）与两处文档/导出的重复拼写，不是页字节。两道硬门槛（`Game::tick()` 长程逐帧差分、运行时去模拟器）一位没动。

**——P217a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P217a'` 找：生成器数据岛的八张表按内容对账入库）**

- **这块地址是什么**：`$526C..$52DF`——`add_shrapnel` **读而不算**的八张表：碎片等级表 80 行（5 个生成等级 × 16 个随机零头）、六张五元表（y 的 mask/阈值、x 的 mask/阈值、弹片基数、速度掩码）、颜色集 4 行。生产代码里此前散落 **8 处裸点**，加上【P216a】的 31 处，这同一间屋子现在 39 处全部有名。
- **律与例外**：六个表头＝`SHRAPNEL_SPAWN_TABLE_BASE + n * SHRAPNEL_SPAWN_TABLE_STRIDE`，而 `stride` 直接取 `sabotage_domain::COUNT_TAB.len()`——**stride 就是"等级 0..=4"这条契约**。唯一例外是颜色集：它按 `VEL_MASK::len()`（7）落位，因为速度掩码本身是 7 元——**例外的宽度有出处**（等级表的返回值取值 `1..=6`，用它索引，所以要 7 行），不是"律失效"。证人把这条例外单独钉成一条断言，牙 T2 专咬它。
- **表**返回值**不是颜色**（本批最有信息量的一条语义）**：`LDA $526C,Y`（`$517E`）取出的行值直接成为碎片的 `SHRAPNEL_STATUS` **等级**（`STA $5896,X` @ `$51A0`），再被当作索引查 `$52D5` 速度掩码（`$51A3/$51A7`）。于是【P215a】记录的"只有等级 `>= 3` 的碎片才跑伞兵/飞艇命中判据"（`$5351`）第一次接回生成侧：**等级 2 与等级 4 的切片才够到 `>= 3`**，其余等级的生成物永远不会被命中判据跑到。
- **三条独立口径**：新证人 `the_data_island_under_52c_is_the_eight_tables_the_domain_owns` 分别钉 **律**（六枚表头复现 listing 拼写的地址）、**跨度**（八张表恰好铺满 `$526C..=$52DF`，最后一枚颜色行正停在参数块 `$52E0` 前一字节，无洞无重叠）、**内容**（运行时真正装进 RAM 的 116 字节逐字节等于域维护的八条数组）。第三条是前两条给不了的：地址错一格，拼写再一致也会红。
- **半开区间这条口径顺带纠正了上一批**：`CODE_RANGES` 的 `(lo, hi)` 是 `ram[lo..hi]`——`hi` 是**第一个不属于代码的字节**。所以 `(0x510E, 0x526C)` 的右边紧贴着的就是数据：`$526C` 是运行时第一个不被擦成 `$FF` 的字节，代码/数据边界由装载地图说。【P216a】那条"参数块不与代码区间重叠"的断言原来把 `hi == BASE` 也当重叠（保守版会把 `$526C` 判成越界），已改准并复绿。
- **账动了多少**：`semantic_routines` 裸点 **423→415**（8 处）；`named` 实测 **215**（下限 210 未动）。`$52xx` 至此只剩 `$52EE`（`update_shrapnel` 入口，dispatch 的键）与 `$525A`（`add_shrapnel` 内部"放弃扫描"分支的 `JMP` 目标，从 `$519C` 跳入）——两枚都是**代码地址**，按口径留裸。
- **牙**：T1 `stride` 5→6 ⇒ **红 146 条／30.17 s**（证人点名"y_half 在 0x52c2、listing 拼 0x52c1"；行为侧 `COUNT_TABLE` 被推到 `$52E2`＝等级格，爆炸当场变形）；T2 颜色集改按 stride 落位（`$52DC`→`$52DA`，落进速度掩码尾两字节）⇒ **红 133 条／30.28 s**，证人正咬在例外那条断言上；T3 等级表退一格到 `$526B`（代码区，运行时是 `$FF`）⇒ **红 136 条／30.67 s**，证人报"80 字节的表，五元行不再从它结束处开始"。三笔全部 `cmp` 验字节回滚。
- **没证什么**：**零新增世界规则、页面残差一分未动**；表内容没有搬进域（域本就是这些数组的所有者，本批只是把融合层的**地址**与域的**名字**接上）；`$52ED` 这一格（表尾与参数块之间）没人读，本批不解释其用途；`$526C` 那张表为何是 5×16 的排布（而不是 80 个随机值）仍是"表就是表"，没还原成可计算的律。
- **完成度口径**：**仍按 ≈70% 记**。移动的是裸址债（8 处）与一处越界判据的**准确性**，不是页字节。两道硬门槛（`Game::tick()` 长程逐帧差分、运行时去模拟器）一位没动。

**——P218a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P218a'` 找）：弹壳记录块 `$42F4..$42FD` 的融合层命名**
- **这块地址是什么**：八条 stride-9 的弹壳记录加它们前面一枚 `$42F4` 前置字节。生成器一次写满九字节
  （状态／x 高低／y 高低／dx 高低／dy 高低），`update_shells` 每帧按 9 走一遍并把四枚位置格写回；
   lethal 扫描按 5 走这张表的错位读数**不是本批新证**——域里 `SHELL_RECORD_STRIDE`、
  `BOMB_SCAN_STRIDE`、`ScanAlias` 早就把这本账写清了，本批做的是融合层不再自己拼第二套地址。
- **账动了多少**：`semantic_routines` 裸点 **423→384**（31 处）；`named` 实测 **215 一位没涨**——
  十一枚新常量全是 `base + ShellField::offset()` 派生式，一条新十六进制字面量都没引入。
- **单出处**：`ram_map::SHELL_TABLE_BASE` 直接取 `sabotage_domain::SHELL_TABLE_BASE`，字段经
  `ShellField::offset` 派生——布局契约改一格，两个 crate 一起红，没有"融合层悄悄漂走"这条路。
- **牙**：dx.hi 错拿 DxLo 的格 ⇒ 64 红／130.12 s；pre-byte 并进 base ⇒ 5 红／202.65 s；
  y.hi 错拿 YLo 的格 ⇒ 123 红／55.72 s。三枚都先红后验字节回滚。
- **没证什么**：零新增世界规则、页面残差一分未动；`$42F4` 没有读者这件事本批不解释；
  `$431D` 孪生窗口归属仍挂未指认。
- **完成度口径**：**仍按 ≈70% 记**。

**——P219a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P219a'` 找）：记分板草稿带 `$5BE0..$5BE5` 的融合层命名**
- **这块地址是什么**：记分例程自己的代码区间用半开区间夹出来的数据缝：数字抽屉排空分数用的移位对
  （`ROL $5BE0/ROL $5BE1/ROL A`）、首位零抑制闩 `significant`（域 `screen.rs` 早有模型）、
  listing 全文零引用的空档 `$5BE3`、两个入口 `A/X` 停靠的十进制增量对。
- **账动了多少**：`semantic_routines` 裸点 **384→368**（16 处）；`named` 涨到 **216**
  （`SCORE_SHIFT_LO` 一枚字面量＋四枚派生，`$5BE6` 按"代码地址"口径留裸）。
- **证人首跑有产出**：latch 推导链初稿写歪一格（`SHIFT_HI+2`＝落进空档 `$5BE3`），
  新证人的"律"口径当场红（`23523 ≠ 23522`）。写歪不是牙，是证人本来就该干的活被抓到现行。
- **牙**：增量高位并进低位 ⇒ 111 红／55.27 s；闩落空档 ⇒ 2 红／201.25 s（证人＋
  `routine_equiv` 融合层↔指令流等值闸——地址类变异的深度网）；移位高位压闩格 ⇒ 2 红／205.11 s
  （语料分数 <256 使高字节恒零，浅，如实记）。
- **没证什么**：零新增世界规则、页面残差一分未动；`$5BE3` 的存在不解释；增量对符号约定不重证。
- **完成度口径**：**仍按 ≈70% 记**。

**——P220a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P220a'` 找）：伞兵记录行对 `$4370`/`$4371` 的融合层命名**
- **这块地址是什么**：stride-5 伞兵记录的最后两格。`$4370` 是**当前行** `y`——运动那一遍先把它的值镜像进
  `$4371`，随后自己下降；`$4371` 是**页面上此刻还画着的那一行** `old_y`，所以擦的一遍、以及弹壳-vs-伞兵那道
  窗口 `$6018` 读的是它而不是 `$4370`（【P93a】那条更正，域 `rules.rs` 早就写着，只是融合层一直自己拼第二套地址）。
- **账动了多少**：`semantic_routines` 裸点 **368→355**（13 处＝`$4370` 7／`$4371` 6）；`named` 实测 **216 一位没涨**——
  两枚新常量都是 `PARA_BASE + 格序` 派生式，没引入一条新的十六进制字面量。
- **记录由此闭合**：`status..old_y` 恰好等于 `domain_export::PARA_STRIDE`＝5 字节，无多余格。这条闭合是证人的
  一条口径（`PARA_BASE + PARA_STRIDE == PARA_OLD_Y + 1`），不是注释里的说法。
- **证人** `the_para_y_pair_ages_the_previous_row_into_old_y` 两条口径：**律**（两枚常量逐枚等于 listing 字面量、
  落在域 `Para` 的字段序 `status, old_status, x, y, old_y` 上、闭合等式成立）；**机器内容**（真跑一遍运动入口
  `$4ABE`：`old_y` 拿到的是**运动前**那一行、`y` 经具名格落到域预期的那一行、整条记录读回等于域跑
  `update_paras` 的结果，世界其余字节 `assert_untouched` 未动）。
- **牙**：T1 行对并成一格（`PARA_Y = PARA_BASE + 4`）⇒ **109 红／130.10 s**，新证人红在 `live row vs listing`；
  T2 `old_y` 越进下一条记录的 `status`（`+5`）⇒ **130 红／38.05 s**，`para_update_matches_the_routine` 把隔壁记录
  的 status 原样读成 `old_y: 60`——越界的形状被证人当场摆出来；T3 只把 `$6018` 那道窗口的一处改读 `PARA_Y`
  ⇒ **57 红／55.64 s**，其中 `routine_equiv_tests::semantic_routines_match_generated_stream`（融合层↔指令流等值闸）
  ＋ paddle_band 一族帧内时刻证人 22 条。★T3 浅在**律口径抓不到**（两枚常量本身没动），深在它证明"这一处该读
  哪一格"是被 listing 钉住的，不是随手写的。三枚都跑完即回滚，`cmp` 逐字节证相同。
- **自纠**：预算草稿写作 **349** 是 `368−13` 的算术写错；闸门两向都拦（`over budget`／`below budget: lower the
  number`），以实测 **355** 为准，注释与 `BUDGET` 现已同数。
- **没证什么**：零新增世界规则、页面残差一分未动；`$4371` 为何必须与 `$4370` 分家仍只有【P93a】那一条证据，
  本批只命名不重证；`$436D..$436F`（状态两格与列）早有名字，本批不动。
- **完成度口径**：**仍按 ≈70% 记**。闸门：`sabotage-domain --lib` 478 同数／`sabotage-semantic --lib` 585→**586**
  passed／39 ignored（200.29 s）／`cargo check --all-targets` 两条目标干净／`fmt` 净／clippy 两 crate 内仍只剩
  既有那一条／native 3／wasm 4。

**——P221a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P221a'` 找）：★修尺子而不是清债——类型后缀曾把裸址「洗白」**

- **这块是什么**：不是又一族地址命名，而是**裸址预算这把尺自己的盲区**。`hex_ledger_tests::find_sites` 旧口径
  认「`0x` 串之后不是字母数字才算一枚裸点」，于是 `0x43F6u16` 这种**带类型后缀**的写法在扫描器眼里"粘着名字"，
  从不进账。融合层实际有 **4** 枚这样的点：`0x43F6u16`@5417／`0x43F5u16`@5421／`0x42E8u16`@5397／`0x6B49u16`@5335。
- **新口径**：裸址之后跟字母数字才算粘着标识符，但跟**类型后缀**（`INT_SUFFIXES` 十种）不算——戴不戴类型帽都是
  裸点；`const X: u16 = 0x43e5u16` 这类**具名定义**仍记 named（定义处本来就有名字），关掉的是「字面量＋帽」这条
  绕过计数的通道。★两把尺（`sabotage-semantic` 的 `hex_ledger_tests` 与 `sabotage-domain` 的 `hex_budget_tests`）
  改的是同一处 scanner，读数不会各说各话。
- **账动了多少**：**355→359**，`BUDGET` 的 `semantic_routines` 随实测改到 **359**。★这不是回退——那 4 枚一直都在，
  过去的尺子看不见；★**改完尺子第一跑当场红**（`semantic_routines: 359 bare, over budget`），这条红就是它们确实
  存在、且预算闸真在数它们的证据。`sabotage-domain` 生产文件修完仍 **0** 裸点（域侧戴帽字面量都在 `#[cfg(test)]` 内）。
- **证人**：`a_type_suffix_does_not_launder_a_site` 四条口径——4 枚戴帽点逐枚数满／十种后缀逐个试／
  `const ... = 0x43e5u16` 仍算 named（新口径不误伤定义处）／`0xffu16` 与 `0x43e5qq` 都不许过界，且上报字符串不许带帽。
- **牙**：T1 摘掉 `typed_suffix` 那一支 ⇒ **2 条红／0.16 s**（新证人 `a typed suffix laundered a site:
  bare: [(1,"0x43F7"),(1,"0x43F8"),(1,"0x43F9")]` ＋ 预算闸 `below budget`）；T2 把「后缀之后」判据恒真 ⇒
  新证人红在 `anything alphanumeric that is not a type suffix must still end the site`。两颗都跑完即回滚，`cmp` 证相同。
- **★工具教训（已进 HANDOFF 规矩行）**：牙用 `cp -a` 还原会把 mtime 带回旧值 ⇒ cargo 沿用**变异版编出的测试
  二进制**跑闸门；还原后必须先 `touch` 再跑。自己 `fs::read_to_string` 源码的证人不受此坑——两读数不一致时先怀疑
  指纹，别怀疑律。
- **没证什么**：**零生产代码改动**、零新增世界规则、页面残差一分未动 ⇒ **完成度仍按 ≈70% 记**；那 4 枚戴帽点
  本批**只报数不命名**——`$43F5`/`$43F6` 的角色读数来自既有 listing，写者仍未在融合层里指认。
- **闸门**：`sabotage-domain --lib` **478** 同数（4.69 s）／`sabotage-semantic --lib` 586→**587 passed／39 ignored**
  （205.68 s）／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。

**——P222a 落地（本批自指不写 SHA，用 `git log --oneline --grep='P222a'` 找）：ground 表的中段——选边读的是城中心隆起两侧的**肩**，而两个求和窗口各自少加基址那一列**

- **这块地址是什么**：`$43F4..$43FB` 不是一座新岛，而是 **ground 表（`GROUND_BASE = $43E5`，40 列）的中段**。
  listing 全库对这一族的引用共 **11 处＝5 读（`$5908..$5929`）＋6 写（`$5D6C..$5D7D`）**。
  **写者只有一处**＝`init_game`（`$5CEC`）：`$5D6A` `LDA #$04` 后四笔 store 把 ground 列 17..20 垫到 4，
  `$5D78` `LDA #$03` 后两笔把列 16 与列 21 垫到 3——**城中心由此隆起**，列 15／列 22 由同一例程前面的
  清零循环留在 0。
- **读者是选边**：`check_sabotage`（`$58F8`）四级判据——列 16 `>= 4` ⇒ 边 1；列 21 `>= 4` ⇒ 边 2；
  列 15 `>= 3` ⇒ 边 1；列 22 `>= 3` ⇒ 边 2；都不中才比两个半城窗口的和。★**读的全是隆起块两侧的"肩"，
  隆起本身（crest 四列）一位都不读**：把它们灌成 `0xFF` 也选不出任何一边，这条"不读"已被证人钉成口径。
- **★最贵的一条：窗口是 15 列，不是 16 列**。两道求和循环的 `DEX`（`$592C`/`$593B`）都跑在 `BNE` **之前**，
  所以读 `base + 0` 的那一轮从不发生：`ADC $43FA,X` 实际加 `$43FB..$4409`，`ADC $43E5,X` 实际加
  `$43E6..$43F4`。⇒★**ground 列 0（`$43E5` 本身）既不测也不进和——选边这只眼睛完全看不见它**。
  ★这条不是我推出来的，是**证人首跑把我的假设咬红**咬出来的（我原写"窗口含基址"，红在 `left: 0, right: 2`）。
- **账动了多少**：`semantic_routines` 裸点 **359→348**——9 枚计数点＋【P221a】刚暴露的 2 枚戴帽点
  （`0x43F5u16`/`0x43F6u16`）一起走；两个求和循环的 `0x0F` 也换成 `SIDE_PICK_WINDOW_ADDS`。
  `named` 实测 **216 一位没涨**：七枚新名全是派生式（`SIDE_PICK_WINDOW_COLUMNS`＝16 取自两处 `LDX #$0F`、
  `SIDE_PICK_WINDOW_ADDS`＝15、`INNER_LEFT = GROUND_BASE + 16`、`OUTER_LEFT = INNER_LEFT − 1`、
  `CREST_BASE = INNER_LEFT + 1`、`CREST_COLUMNS`＝4、`INNER_RIGHT = CREST_BASE + 4`、`OUTER_RIGHT = INNER_RIGHT + 1`），
  没引入一条新十六进制字面量。
- **证人** `the_side_pick_reads_the_ground_flanks_around_the_crest_it_raises` 三面口径：**律**（六枚名字逐枚
  等于 listing 字面量＋五条窗口算式，含"左窗口的和正好停在外肩"与"右窗口加到 ground 列 36"）；
  **init 内容**（真跑 `$5CEC`，从具名格读回 3／4／0）；**判据表**（真跑 `$58F8`，八种地面：平局不选／
  隆起态差一格不选／crest 灌满不选／两肩到栏选边／两外肩到低栏选边／四枚 1 格短列靠和选边，
  外加两条**基址不进和的判别式**——同一列摆 `3`＋隔壁 `1` 不进和，挪开一格就进）。
- **牙**：三枚全咬红，且都跑在 **0.31 s 的子集**上（外肩内移一格 ⇒ 2 红／0.09 s；内肩落进 crest ⇒
  2 红／0.10 s；crest 少一列 ⇒ 2 红／0.10 s）。★每颗都是**新证人＋
  `routine_equiv_tests::semantic_routines_match_generated_stream` 一起红**：派生名字一旦漂一格，融合层的
  操作数就对不上 ROM 指令流——这条等值闸是命名类变异的深度网。三枚都跑完即 `cp -a` 还原并 `touch`
  （【P221a】那条工具教训），`cmp` 证逐字节相同。
- **没证什么**：零新增世界规则、页面残差一分未动 ⇒ **完成度仍按 ≈70% 记**；"隆起为什么在正中间""为什么
  外肩的栏比内肩低一格"本批**不解释**，只知道机器这么读；crest 四列运行时还有没有别的写者未证
  （listing 里除 `init_game` 无人写它们）；边 1＝左／边 2＝右沿用融合层既有 `sabo_left`/`sabo_right` 口径，
  不重证；**列 0 被整体无视是不是机器自己的疏漏，未证**。
- **闸门**：`sabotage-domain --lib` **478** 同数／`sabotage-semantic --lib` 587→**588 passed／39 ignored**
  （最终字节复跑）／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩
  既有那一条。★过程中清掉两条自找的新警告：`SIDE_PICK_WINDOW_ADDS` 先只在测试里用（lib 目标读成 dead_code）
  ⇒ 改为融合层求和计数器的操作数用它；doc 行以 `+` 开头被 markdown 当列表项 ⇒ 重排。

**——P223a 落地（`git log --oneline --grep='P223a'`：ground 表的"邻列"不是一张新表，抬邻列／挖脚下是同一张表的两列）**：**walker 扫描的写侧第一次有了机器证人，两枚中线列被证成"一柱三职"**

- ★三条运行时写者全部先读 listing 再跑进机器：**落地挖掘**（`$4B22` 空列不挖 → `$4B27`/`$4B2B` 豁免**列 16 与列 21** → `$4B2F DEC $43E5,X`；另一支 `$4B73 INC $43E5,X` 回填，本批只读不跑）；**walker 选列扫描**＝`check_sabotage` 的第二分支 `$5972`（边 1 自列 16 向下、边 2 自列 21 向上）；**汇流后的走 setup** `$59B4` 用 `$59C1 DEC $43E5,X` 挖脚下。
- ★**`$43E6`/`$43E4` ＝ 同一张表偏移一列**（`GROUND_BASE ± 1`），例程用**移基址**代替**移下标**去够候选列**靠城心的那一邻列** ⇒ 抬与挖从不同格。机器实测：边 1 候选 12 ⇒ 只动 `(12: 4→3, 13: 0→1)`；边 2 候选 25 ⇒ `(24: 0→1, 25: 4→3)`。
- ★**两枚中线列一柱三职**：列 16／21（`$43F5`/`$43FA`）＝【P222a】的内肩 ＋ walker 扫描**到达即 `STA $42E8=$FF`** 的墙（不挖不抬直接返回）＋ 落地免挖豁免。列号常量按 `SIDE_PICK_INNER_* − GROUND_BASE` 派生；★**两颗中线不可互换**：`side 2` 面对孤立列 16 **不炸**。
- ★新证人 `the_walker_scan_raises_the_centreward_neighbour_and_digs_the_column_it_lands_on`（四面：律／边 1 走一格／边 2 镜像／中线两正两反；喂地面按**列号**不按地址）。命名四枚、**零新十六进制字面量**（named 仍 **216**），融合层 4 处裸址＋2 处 `CPX` 字面量换派生列号 ⇒ **账本 348→344**。
- **牙**：三枚全咬（子集 **0.32 s**，`cp -a` 还原＋`touch`＋`cmp`）：邻列基址 `+1→+2`／列号 16 写成 `15`／右半中线派生换成左肩——**每颗 2 红**，且都是**新证人＋`routine_equiv_tests::semantic_routines_match_generated_stream` 一起红**。★本批证人是**机器级**的，融合层操作数漂移由等值闸兜 ⇒ **命名类改动两道网都要**，只补一道会留缝。
**本批不证明**：★扫描**越出表尾**（`$440D`/`$44E4` 那一支）本批不建模——域侧 `sabo_scan_left/right` 以 `assert` 判为契约外，本批只钉住"越表那一半不炸"；`$4B73` 回填未进证人（要 `$79` 非负的相位）；`$42E8=$FF` 之后的游戏后果（分数／画面／波次）未碰；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 1、新增行为 0。
闸门：`sabotage-domain --lib` **478**（5.37 s）、`sabotage-semantic --lib` 588→**589 passed／39 ignored**（204.79 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有那一条。

**——P224a 落地（`git log --oneline --grep='P224a'`：`$43BD` 是 ground 的孪生，同一条循环两表都只清 1..36 列）**：**【P222a】"列 0 被整体无视"的下半句闭合——写侧也从不碰列 0**

- ★`$43BD` 全 ROM **只有 1 处引用**（`init_game` 的 `$5D64 STA $43BD,X`），与 `$5D61 STA $43E5,X` 共用 `LDX #$24`／`DEX`／`BNE` 一条循环 ⇒ **一个列号、两张表、相距 40 字节**（＝`GROUND_COLUMNS`）。唯一能算进这段的指令是 `$43E4,X`，而它 `X ≥ 21` ⇒ 地址 ≥ `$4409` ⇒ **这张表被写不被读**（灌满 `#$FF` 后 walker 扫描逐字节不变，走完一遍表也一位未动）。
- ★**同一个 off-by-one**：`STA` 在 `DEX`/`BNE` 之前 ⇒ 循环止于列 1；`#$24`＝36 ⇒ 止于列 36。两表灌 `#$FF` 跑 `$5CEC` 实测：**幸存列都是 `{0, 37, 38, 39}`**。⇒ 选边看不见列 0 不是读错，是**从不初始化**（【P222a】留的"是不是机器自己的疏漏"就此收口：写读一致）。
- ★`init` 清的范围**恰好等于选边能加到的范围**：`GROUND_INIT_LAST_COLUMN` 由 `SIDE_PICK_INNER_RIGHT − GROUND_BASE + SIDE_PICK_WINDOW_ADDS` 派生＝36。命名两枚、**零新十六进制字面量** ⇒ **named 实测仍 216**（派生名里不写地址：裸址 −1 而 named 不涨，这本账的机制就此钉死），账本 **344→343**。
- ★新证人 `the_init_clear_reaches_every_summed_column_and_stops_short_of_both_bases`（律／测量／孪生不被读／"从不初始化"读成什么）。★牙三枚全咬（子集 0.34 s，绝对路径还原＋`cmp`）：孪生距离 `40→39`／顶列写成 `37`／循环第二笔 store 写错表——**每颗 2 红**，且都带等值闸。
- ★**钉住一条口径**：语义机里 `$5CEC`/`$58F8` 这类**挂钩入口**跑的是**融合层**（`semantic_routines.rs:72/82` 的 PC 分派），例程内部分支点（如 `$5972`）**没挂钩**、跑真 ROM 指令流 ⇒ 同为"跑一遍"，证据强度不同；写证人先查分派表。
**本批不证明**：★**记下一条真缺口**——域侧 `ground: [0; GROUND_COLUMNS]`（40 列全 0）对机器只清 1..36：列 0/37..39 靠 RAM 现值（本机实测读 0 是**夹具**，不是 ROM 保证），右半扫描 `INX` 无上界、越过列 39 即走进实测非 0 的 `$440D..`，域侧以 `assert` 判为契约外 ⇒ **要么建模"未初始化列"，要么立一条写明证据的契约豁免**，这条排在后续命名之前；`$43BD` 为何存在不解释；`init` 之后还有谁写 37..39 未查全；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）；新增证人 1、新增行为 0。
闸门：`sabotage-domain --lib` **478**、`sabotage-semantic --lib` 589→**590 passed／39 ignored**（最终字节复跑）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 干净、`cargo fmt --check` 净、clippy 两 crate 内仍只剩既有那一条。

**——P225a 落地（`git log --oneline --grep='P225a'`：`$5972` 那圈扫描停在**高度比较**上，合法初始城市因此让它走出地面表外）**：**上一批的立论前提被实测推翻，本批的全部价值在这里**

- ★**停止律**：`$5989 SEC`／`$598A SBC $43E6,X`／`$598D BCC`（右半镜像 `$59A7`/`$59A8`/`$59AB`）——**借位就一直扫**，所以"候选列严格低于靠城心那一列"就跳过，**与零无关**。"非零即停"这个读法（我上一会话的误读）被 trace 逐条推翻；`ram_map.rs` 里 `$598A SBC` 的旧注释本来就写对了。
- ★**合法初始城市两半各走一头**（fresh machine 实测）：`run_routine($5CEC)` 后 `side 1` ⇒ 肩列 16(3) 被跳过、15..0 全 0、**`X` 回绕 `$FF`** ⇒ 挖 `$44E4`（`FF→FE`）、抬 `$44E5`（`FF→00`），地面表一字未动、`$42E8` 仍 0；`side 2` ⇒ 肩列 21(3) 被跳过 ⇒ 抬列 39（`$440C` `0→1`）、挖 **`$440D`＝`GROUND_BASE + GROUND_COLUMNS`**（`$50→$4F`），`$5B29`＝39。楼梯 `14/15/16/17＝1/2/3/4` 四列全跳过 ⇒ 又走表外；`16＝4` **且** `17＝4` ⇒ 停在自己中线（**相等不是借位**），`$42E8=$FF`、表与 `$44E4` 全未动 ⇒【P223a】那座"墙"是**高度**条件而非列号。
- ★**落地守卫**窗口 `$4B1C..$4B40`：列 16／21 ⇒ **不挖**（控制流在 `$4B4E` 离开窗口）；列 12 ⇒ **挖 3→2**（经 `JSR $4BCB` 离开）。
- ★新证人 `the_reseat_scan_stops_on_height_not_on_air_so_the_fresh_city_lets_it_walk_off_the_table`（四面：律／左半走表外／右半走表外／形状合法且墙是高度）。★**牙四枚全咬**（跑完 `cp -a` 还原＋`touch`＋`cmp` 逐字节），其中**两颗咬的是本批证人自己**：T1 反向坡度 ⇒ 只有**挖高**断言红（`[(13,0),(14,1)]`），停的列不动 ⇒ 原措辞"较高那一列被认领／非零不停扫"在这张表上是**空口**，已按实测改写；T2 第一版墙那一例只 pokes `16=4`（`17` 为空）⇒ **牙不咬**（`4-vs-0` 与 `3-vs-0` 都停），补上真的冠 `17=4` 之后才咬（`left: (0, 0, 254)`）。T3 挖量 `ramp-1→ramp-2` ⇒ `left: 79`；T4 把"表未动"改成期望一次移动 ⇒ `left: []`。★口径：**断言写得出来不等于判据被摸到**，只有变异能揭穿空断言。
- **本批不证明**：**域一位未动**——`sabotage-domain::updates::sabo_scan_left/right` 仍在表沿 `assert`，本批只把那条断言从"不可能状态"降级为**开着的契约债**（P226a 建模：读表外一字节／挖它／抬邻列，顺带命名 `$440D`/`$4413`）；`$440D` 属**难度爬坡表**（读者只有 `$40E4`/`$40EA`，`X`＝难度 1..5，挖的是 entry 0）⇒ 字节级损坏真实而爬坡**看不见**，后果未证；`$4B73` 回填支的 `INC` 在守卫窗口之外，**数值未测**；★**残差一分未减**、无新规则 ⇒ 完成度仍按 **≈70%** 记；裸址账未动（**343**，本批零新字面量）。
- 闸门：`sabotage-domain --lib` **478**（4.88 s）／`sabotage-semantic --lib` **591 passed／39 ignored**（最终字节 **204.15 s**）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 干净／`cargo fmt --all --check` 净／clippy 两 crate 内只剩既有那一条（`domain_standalone_replay_tests.rs:443`）。

**——P226b 口径审计（把"两道硬门槛还没过"这句话作废，完成度口径 ≈70% → ≈80%）**：**本批不加规则、不减残差、不改行为；做的是一件一直欠的事——把我自己复述了两轮的口径逐条拿去问证据**

- **触发**：用户两次问完成度，我两次答"≈70%，两道硬门槛未过：`Game::tick()` 长程逐帧差分、运行时去模拟器"。这句话现在是**错的**，而且错在关键处，所以单独开一批更正，不塞进下一批行为债里。
- ★**门槛一（`Game::tick()` 长程逐帧差分）已经过了**：`domain_survival_bot_tests::the_board_ride_holds_through_the_whole_game` 的形状就是 `for frame in 0..=GAME_OVER_FRAME { game.tick(…); m.run_frame(…); 比整页 8,192 字节 ＋ 每个导出字段 ＋ 文本轴 ＋ 喇叭 }`，**由域的 `Game::tick()` 驱动每一帧**，一直跑到 game over（f5,128）。本批实测复跑：**9.05 s 绿**，打印 `board ride: 5128 boundaries clean through game over, page_bytes_touched=420439`，★**不在 `#[ignore]` 里**（在 591 passed／39 ignored 的那 591 之内）。同族还有 `the_board_ride_holds_for_five_foreign_power_on_seeds`、`the_firing_bot_rides_the_second_game_to_its_own_game_over`、`the_domain_game_rides_four_restarts_and_five_rides`，以及 68,366 个边界的无机器重放。⇒ 先前那句"还没看到一个完全脱离机器模拟器、自主运行并通过长程逐帧对账的 Rust 游戏"**不成立**，作废。
- ★**门槛二（运行时去模拟器）结构上已经过了**：`sabotage-domain/Cargo.toml` 的 `[dependencies]` **是空的**（结构性无模拟器可达）；`front_end::Session` 无 6502、无总线、无周期，两个前端都挂着这条后端（`sabotage-native --engine=domain`、`SabotageWasm::domain`），`sabotage-wasm/tests/domain.rs` 逐帧比两条后端的 framebuffer（1,400 帧＋一次死亡＋一次重启，配对 fire 键之后 **0 字节差**）；`lifecycle_tests::six_board_free_lives_print_the_score_they_died_with` 在**无板子**下骑 **6,000 帧／六条命／六次重启**，死帧 1050/2109/2670/3479/4572/5301、写页帧 5,571、亮飞艇帧 4,088、24 种声音，逐格钉死。⇒ 剩下的**不是**"能不能自主运行"，而是**默认后端仍是模拟器**（`--engine=domain` 是 opt-in；切换它是产品口径，不是证据缺口）。
- ★**就地更正一条旧文**（本批唯一动的代码文件）：`lifecycle_tests.rs` 文件头那句"the long-run verdict against the machine is still open"写于 P87a，P114a 之后已失效而无人改；已改成"本模块自己不证与机器一致（房间里按设计没有板子），机器逐帧对账在 semantic 侧、最长到一局 game over"。
- **修正后的口径**：完成度 **≈80%（区间 78–82%）**。上调的理由只有上面两条存在性被证；没有更高，是因为剩下三条都能点名：
  1. ★**裸址标准（用户定的验收标准之一）没完成**——本批实测尺子读数：`p165a hex ledger: 216 sites inside a named definition, bare = semantic_routines 343`（其余五个生产文件全 0）。
  2. ★**域的"合法性"仍欠**：合法棋盘能让域 `assert`／panic——【P225a】刚证明扫描会走出地面表外（`sabo_scan_left/right` 的表沿 assert），`PARA_STOP_ROW[dug]` 与 `anim_mode` 的表下标同属这一族。一条会 panic 的规则不能当产品内核（排队 **P226a**）。
  3. ★**已证规则之外还有洞**：`$6B06` 仍无真实帧证人；难度 ≥2 无玩家证人；`$4B73` 回填支数值未测；`$4B01..$4BB4` 一族未开族；无机器那条骑法（6,000 帧）**不是**机器验证过的长度，机器逐帧对账最长到一局（5,128 帧）。
- **本批不动的东西**：一条规则也没加、残差一分未减、测试数一字未动（`sabotage-domain --lib` 478／`sabotage-semantic --lib` 591 passed／39 ignored）。

**——P227a 落地（`git log --oneline --grep='P227a'`：走出地面城外的那一笔挖的不是空字节，是 para-drop 斜坡的表头，而开局读的正是这一格）**：**【P225a】留下的"表外"从一句 assert 换成有数可查的机器行为，并且换了名字**

- ★**命名（`ram_map`）**：`$440D` 一身两名——`GROUND_PAST_END`（40 列地面表的**后继字节**）与 `PARA_DROP_RAMP` 的 entry 0；同族补 `FLIER_CREATE_RAMP`（`$4413`）、`DIFFICULTY`（`$42E0`）、`PARA_DROP_THRESHOLD`（`$42ED`）、`FLIER_CREATE_THRESHOLD`（`$42EE`），以及左半回绕后的 `GROUND_WRAPPED_DIG`/`GROUND_WRAPPED_RAISE`（`$44E4`/`$44E5`）。裸地址账 `semantic_routines` **343 → 334**（−9），命名位点 216 → 222，其余五个生产文件仍 0。三枚只有证人读的地址挂了 `#[allow(dead_code)]` 并写明原因：**生产侧还没有人走这条路，因为域仍在表沿 assert**。
- ★**机器真相**（新证人 `a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor`，0.05 s）：右半走出城外时**抬**落在校内的 39 列、**挖**落在 `$440D`（`50→4F`）；walk 以裸 `X = 40` 重播种（`$59BE STX $5B29`），同一帧自己的那一步又把它带回列 39（读数是 `x_lo = 6`／列 39 这一对），落点行来自 `PARA_STOP_ROW[79]`——**越过那张 16 项表 63 字节**，读回 47；`mode = 2`、`extra_drop = 134 = (0x50 − 2) × 5 mod 256`，即从第 50 行起一次比整条地面带还深的 `MoveDown`：**先走出城，再坠过城**。左半回绕 `X = $FF`：地面表**一字未动**，挖／抬落在 `$44E4`/`$44E5`——**程序自己的字节**；列 `$FF`、行 130（同一类垃圾读再外一层：`$4D4A + $FF = $4E48 = $80`）、`mode = 0`、`extra = 0`。两半都不装枪毁计时器（`$42E8` 保持 0），所以这一帧**照旧进画手**。
- ★**被挖那一格是活状态，不是表后的余量**：两条斜坡的 **entry 0 由"开局"那条路径读**（`$40AF LDX #$FF` → `$40DD INX`）。实测从标题开局 ⇒ `$42ED = $50`、`$42EE = $40`，各自等于自己那条斜坡的头字节；停在标题时两者仍是 0（这条装载只挂在开局门上）。⇒ 右半那一次越表会把**下一局**的 para-drop 阈值调低一格：**越表不随这条 walk 一起死，它跨局漏出去**。
- ★**可达性被量下来了**（新证人 `the_whole_game_keeps_every_reseat_scan_inside_the_city`，25.7 s，★进闸门）：旗舰种子 `0x8ACE` 骑三条命跨两次重启共 **12,144 帧**，walker 在板上有 **9,970 帧**、列最远到 29，而 `$440D` 与 `$44E4` **一帧都没动过** ⇒ 扫描跑了几百次，**从没踏出表外**。非空洞闸门两条：`walk_frames > 5000` 与 `game_over > 10000`（少了它们，两条字节断言可以白过——这是 P225a 牙 T1 那次教训的直接应用）。
- **牙两次都咬住**：T1 把右半那一例的 `poke(SABOTAGE_SIDE, 2)` 改成 `1` ⇒ 新证人红在"只有 39 列动过"那条断言；T2 把长跑读的字节挪成 `GROUND_PAST_END - 1`（即列 39）⇒ 红在 `the ramp head moved to 0x00 from its loaded 0x50`。★T2 顺带证了一件没打算证的事：**骑法确实一直在把 39 列挖到 0**，所以"读哪一格"不是随便指的。
- **本批不证明**：★**域一字未动**——`sabo_scan_left`/`sabo_scan_right` 依旧在表沿 `assert`，真走到那一步会 panic 而不是复现上面两半；★"可达"只给了**边界**不给证明（一种子一政策，12,144 帧；机器逐帧对账的长度上限仍是一局 5,128 帧）；斜坡 entry 0 纳进域排在 **P227b**，而左半那两枚是程序字节，域**不该**纳——**这两半不会以同一种方式闭合**；残差一分未减 ⇒ 完成度口径不变（**≈80%**，见上一条 P226b 的审计）；新增证人 2、新增行为 0。
- 闸门：`sabotage-domain --lib` **478 passed**（4.94 s）、`sabotage-semantic --lib` **593 passed／39 ignored**（197.62 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 干净（新增的三条 `never used` 已就地处理）、`cargo fmt --all --check` 净、clippy 两 crate 内仍只剩既有那一条 `domain_standalone_replay_tests.rs:443`。

**——P227b 落地（`git log --oneline --grep='P227b'`：表沿那两条 `assert` 换成具名 decline ＋ 一枚帧事件，四条帧入口的返回类型一起改）**：**「合法棋盘能让域 panic」从一条开着的契约债，换成一条会说话的事件——decline 只做机器那一半里证得到的两笔**

- ★**律的形状换了**：`sabo_scan_left`/`sabo_scan_right` 不再在表沿 `assert`，改回 `enum SaboScan { Claimed{column,diff}, LeftTheCity{raw_column} }`——右半越过 40 列回 `LeftTheCity{raw_column: 40}`，左半回绕回 `LeftTheCity{raw_column: 0xFF}`；`sabo_cycle_reseat` 回 `enum SaboCycle { Reseat, ExplodeGun, LeftCity(CityEdgeEscape) }`。★比较用域自己的 `GROUND_COLUMNS`，`40`/`0xFF` 两枚读数从散在代码里的字面量变成 `raw_column` **字段** ⇒ 本批**零新增裸址**（尺子读数在闸门行）。
- ★**decline 到底做哪几笔**：右半只做**表内那一笔抬**（`ground[GROUND_COLUMNS - 1] += 1`，列 39＝raw 40−1，与【P227a】机器实测同一笔）；**左半一笔不写**（`$44E4`/`$44E5` 是程序镜像字节，域不镜像 ROM）。两半都不挖表外那一格、不重播种 walk、不设 `mode`/`extra_drop`/`walk_y`，并且 `check_sabotage_inner` 在 decline 时**直接返回，跳过两条 draw pass**（不画）。
- ★**为什么是 decline 而不是复现**（把【P227a】「没证什么」里的理由写成契约）：忠实复现要 `walk_y = PARA_STOP_ROW[裸 X]`，索引落在 40 列表**之外**——最多要读 240 字节的 ROM 后继；左半那两枚干脆落在程序镜像里。把这两半抄进域＝把 ROM 搬进领域模型，与本台账口径相反 ⇒ 域**拒绝这一帧并报告**，不复现板子在那一帧画了什么。
- ★**事件没有任何一条路径能吞掉**：`clock.rs` 新增 `pub struct FrameReport { pub sound: FrameSound, pub city_edge: Option<CityEdgeEscape> }`，★**四条公开入口 `tick`/`tick_with_screen`/`update_game`/`update_game_with_screen` 连同私有 `frame_body` 的返回类型一起从 `FrameSound` 换成 `FrameReport`**——返回类型改了，「忘了接事件」那条路在编译期就不存在。`Game` 侧新字段 `last_city_edge` ＋访问器 `Game::city_edge_escape()`（走 `last_sound` 先例）；★**不进 `DomainSnapshot`**：它报告这一帧，不参与状态折叠 ⇒ 已有的整字段/整页差分逐字节不受影响。
- ★**每条骑法从此逐帧拒绝 decline**：`domain_survival_bot_tests.rs::bot_ride_frame` 的逐帧契约里加了 `assert_eq!(game.city_edge_escape(), None, …)` ⇒ 本 crate 全部骑法（含跨死亡与重启的长跑、以及无机器回放记录的那条流）一踏出合法棋盘就当场红；【P227a】那条 **12,144 帧**长跑证人现在每帧都行使这条否决。
- ★**三条新单元证人替掉两条 `#[should_panic]`**：`a_left_scan_without_a_stop_column_declines_and_reports`（表一字未动＋walk 未被重播种＋`side = 1`＋`gun = 0`＋`Some(Left{0xff})`）、`a_right_scan_without_a_stop_column_raises_the_last_column_and_reports`（列 39 抬到 1、其余列仍 0、`Some(Right{40})`）、`a_declined_frame_hands_the_page_to_no_one`（拿 `Screen::new()` 走完这一帧 ⇒ 页面逐字节不变＋walk 未步进）。
- ★牙三枚：T1 在右半 decline 里补一笔机器那样的重播种 `walk.walk_x_hi = raw_column` ⇒ **3 红**（`saboteur_tests` 子集，0.01 s）；T2 去掉右半那一笔抬 ⇒ **1 红**（只咬右半那一条证人）；T3 把 `SaboCycle::LeftCity(escape) => return Some(escape)` 换成 `LeftCity(_escape) => {}`（吞掉事件、继续画）⇒ **3 红**（事件与页面两半一起红）。三枚都 `cp -a` 还原＋`touch` 且 `cmp` 逐字节相同 ⇒ 三条新证人各自咬得住自己那半，没有一条是套话。
- **本批不证明**：★**机器那一帧照旧画**——【P227a】量到列 39／行 50 上画了人，域选择不画 ⇒ 事件报出之后两侧在这一帧**已知分家**；这是把一处未知改成一条命名的分家，**不是**残差归零；★`raw_column` 是坐标不是律（它只说扫描走到了哪一格，不说板子接下来读哪一枚字节）；★decline 保留的那一笔抬与它自报的 `raw_column` 自洽（列 39＝40−1），但**挖**与**重播种**在域侧没有对应物；★同族仍开着的两条 `assert`（`dug < PARA_STOP_ROW.len()` 与落地读 `PARA_STOP_ROW[ground_height]`，与「`$4B73` 回填数值未测」同族）本批不动；★页面残差一分未动 ⇒ 口径仍按 **≈80%**（P226b 审计）记，本批只摘掉「合法棋盘能让表沿 panic」这一半。
- 闸门：`sabotage-domain --lib` **479 passed**（4.99 s＝478−2 条 `#[should_panic]`＋3 条新证人）、`sabotage-semantic --lib` **593 passed／39 ignored 同数**（199.45 s，★逐帧新增的 `city_edge_escape() == None` 在全部骑法上**一次都没触发**）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 干净、`cargo fmt -p sabotage-domain -p sabotage-semantic --check` 净、clippy 两 crate 内仍只剩既有那条 `domain_standalone_replay_tests.rs:443`；★裸址尺子读数不变：`bare = semantic_routines 334`／named **222**、其余五个生产文件 0 ⇒ **本批一克裸址未新增**。

**——P228a 落地（`git log --oneline --grep='P228a'`：伞兵记录循环 `$4AC2..$4BC2` 的骨架具名，零行为改动）**：**★"这一遍"第一次有了名字——擦的一遍／画的一遍／记爆炸那一臂／下一格全部对上 ROM 自己的标签；裸址 **334→304**（−30），named **222→236**

- ★**把【P217a】那条口径落成一条能判的线**：`$52EE`／`$525A` 那种**跳板地址**（数字的全部职责就是跳到这条指令）继续留裸；而**被建模例程内部的阶段标记**——某一遍的入口、某一次调用的返回点——按用户那条验收标准具名，因为名字说的正是这本台账自己的词汇。★这条区分写进了 `hex_ledger_tests` 里 BUDGET 的 doc，免得下一批读成"代码地址一律留裸"。
- ★**14 枚新名进 `ram_map`**（ROM 标签一并写进各自的 doc）：`PARA_ROW_STORE_JOIN`($4B01＝`UpdateParas_Comm`)、`PARA_SPRAY_RETURN`($4B40)、`PARA_COLLATERAL_SCORE_RETURN`($4B47)、`PARA_EXPLOSION_ARM`($4B4E＝`UpdateParas_NoCollateral`)、`PARA_EXPLOSION_RECORD_RETURN`($4B5D)、`PARA_EXPLOSION_SCORE_RETURN`($4B64)、`PARA_ERASE_PASS`($4B7A＝`UpdateParas_EraseOld`)、`PARA_ERASE_BODY_RETURN`($4B8B)、`PARA_ERASE_CHUTE_RETURN`($4B91)、`PARA_DRAW_PASS`($4B97＝`UpdateParas_Cont`)、`PARA_DRAW_BODY_RETURN`($4BA8)、`PARA_DRAW_CHUTE_RETURN`($4BAE)、`PARA_NEXT_RECORD`($4BB4＝`UpdateParas_Next`)、`PARA_ROW_TABLE`($4D4A＝ROM 符号 `para_stop_row`)。★队首那句粗数 29 是错的，尺子实测 **30** 枚——`$4D4A` 有**三个**读者：`$4B0A` 落地判据、`$4B38` 邻列泼溅、`$59F0` saboteur 自己从同一张表取行走行（`+ 4`）。
- ★**四枚"名字↔机器"证人**（新模块 `domain_para_pass_naming_tests`，0.08 s）：① 行表那 16 枚**逐字节读机器**——`$4D4A` 恰好落在被擦成 `$FF` 的代码段 `(0x4ABE, 0x4D4A)` **之外**，所以 `peek` 拿到的是 ROM 真值，被比的那一方是 `sabotage_domain::PARA_STOP_ROW`；② 11 处返回点各自往前第三字节必须是 `JSR`、字节必须是 `20 lo hi`、操作数与反汇编自己写的被叫符号必须都等于 doc 里那枚；③ 五处遍入口的字节与 ROM 标签一起比（`A9 01`/`85 7E`、`A9 00`/`85 7E`、`9D 70 43`＝存进 `PARA_Y`、`A9 07`/`8D D5 6C`＝抬 `SOUND_EFFECT`、`A5 78`＝循环游标）；④ 一条防**证人空转**的守卫：解析器必须真读出 `$4ABE`/`$4B01`/`$4B7A`/`$4BB4`/`$4AC2`/`$4D4A`/`$4D52` 这些行，反汇编一换排版这些证人就红，不会静默变成 no-op。
- ★**"从机器读代码字节"这件事本批给了口径**：语义后端故意把 `data::CODE_RANGES` 里的地址填成 `$FF`（融合层是**重写**不是加载），所以在 `$4B7A` 上 `peek` 什么也不证明；改读**已入库**的反汇编 `sabotage_js/docs/DISASSEMBLY.md`（workshop 对真 ROM 的产物，随仓库走，证人按 `CARGO_MANIFEST_DIR` 相对路径读它），它同时带字节和 ROM 自己的符号名。
- ★牙两枚（跑完 `cp` 还原＋`touch`＋`cmp` 证逐字节相同）：**T1** `PARA_ROW_TABLE` 挪一格 ⇒ para 子集 **5 红**（`the_stop_row_equality_does_not_land`／`the_collateral_spray_row_uses_the_pre_dig_height`／`a_safe_landing_erases_its_chute_and_paints_the_landed_body`／`the_para_gate_reads_the_page_the_domain_handed_it_on_every_natural_ride`＋本批那条行表证人）；**T2** `PARA_ERASE_PASS` 挪一格 ⇒ **11 红**（运动、落地、页面新鲜度、命名四族一起红）⇒ 这十四枚名字不是装饰。
- **本批不证明**：零新增世界规则、页面残差一分未动 ⇒ 完成度仍按 **≈80%** 记；★这些证人只钉住**名字与地址**这一层，不证明融合层跑的就是那条例程（那仍是帧边界 golden 与 `domain_para_landing_tests` 的活）；★同族那两条 `assert`（`dug < PARA_STOP_ROW.len()` 与落地读 `PARA_STOP_ROW[ground_height]`）一位未动，`$4B73` 那笔回填的数值**仍未测**（它的 `INC` 在守卫窗口 `$4B1C..$4B40` 之外）；★新增证人 4、新增行为 0。
- 闸门：`sabotage-semantic --lib` **597 passed／39 ignored**（204.72 s，593→597＝＋4 条命名证人）、`sabotage-domain --lib` **479 passed 同数**（5.32 s）、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt -p sabotage-domain -p sabotage-semantic --check` 净、clippy 两 crate 内仍只剩既有那条（`domain_standalone_replay_tests.rs:443`）；★裸址尺新读数 `semantic_routines` **bare 304**／named **236**，其余五个生产文件 0（顺带修掉一处挡住测试构建的 `Vec::new()` 缺类型标注：`domain_ground_band_tests.rs:1308`）。


**——P229a 落地（`git log --oneline --grep='P229a'`：`restart_pending` → `awaits_key`，而改名把整批帧指纹顶掉之后，被顶掉的数第一次被留成活证人）**：**一条"只改名字"的批次给出了一条比改名本身更值的东西——把"名字与轨迹分家"写成断言**

- 证了什么（**为什么这名字才是真话**）：这条旗标报的是**等待本身**（键环还在等人按键），不是"restart 待发生"——同一条环也服务**开局等待**（`Game::attract` 抬它，P229a 之前就得靠注释解释），旧名把两种场合都讲成 restart。改名 110 处引用跨 21 文件，只在两个 crate 内，越不出前端 API。
- ★**改名不是免费的，这件事被量出来了**：`lifecycle_tests` 的帧指纹折的是 `DomainSnapshot` 的派生 `Debug` 文本，而 `Debug` 把**字段名拼进文本** ⇒ 一次纯改名把这条 6,000 帧六条命骑法的**四个绝对钉数全部顶掉**（两个终值＋两个 distinct 计数所在的那两组）。域侧其余四处引用是 `stringify!` 取的字段名串，跟着走；`domain_opening_tests` 里那两处**字面**期望名是活的守卫——故意留旧拼写 ⇒ 该证人红 ⇒ 名字串真的在被比。
- ★**被顶掉的数不当垃圾扔掉（【P112a】先例的第二次使用）**：新增 `rename_snapshot_field`（把历史字段名逐字节放回 `Debug` 文本，三重守卫：出现一次、旧名不存在、放回确实改变文本）＋ `frame_fingerprint_pre_p229a` ＋ `frame_fingerprint_p111a_pre_p229a`。于是 P228a 的两个终值 **7,318,575,651,520_553_909**（当前读法）与 **7,851,826_885_677_602_913**（P111a 读法）**逐字节复现**，两个 distinct 计数在新旧两种拼写下**同为 5,982** ⇒ "改名只动了拼写、没动这条骑法"从一句话变成四条断言。换装后的新钉：`PIN_FINAL_STATE = 187_431_159_768_285_327`／`PIN_FINAL_STATE_P111A = 12_275_570_029_000_279_931`，旧四枚改名 `*_PRE_P229A` 留在同一张表里。
- ★**两条计数同数是第二条独立迹象**：换名给每个读数换的是**同一个**标签，所以它不能把两个不同的读数并成一个——移动的是两个终值，不动的是"6,000 个帧边界里有 5,982 个互不相同"。
- 顺手把折法收口：`fold_reading` + `SNAPSHOT_READING_SEED` 抽出来，"旧拼写的读数"与"当前读数"折的是**同一套**余下状态（挂载的打印页 + HIRES 摘要），不留两份会各自漂移的副本。
- ★牙两枚（跑完 `cp` 还原＋`touch`＋`cmp` 证逐字节相同）：**T-A** `frame_fingerprint_p111a_pre_p229a` 的历史名写成 `restart_pendinx` ⇒ 红在 1034（P111a 桥）；**T-B** `frame_fingerprint_pre_p229a` 同样改一个字符 ⇒ 红在 1021（当前读法的桥）。⇒ 两座桥都不是恒等式摆设：钉数真的钉在那个**具体的历史拼写**上。
- **本批不证明**：零行为改动——页面残差、声音、实体规则一位未动 ⇒ 完成度仍按 **≈80%** 记；★桥只说**这条无板骑法**的读数可复现，不说机器侧任何事（机器逐帧对账最长一局仍 **5,128** 帧）；★**成本挂账**：只要读数还折派生 `Debug`，**任何**改名都会重演一遍本批的四枚重钉——本批给了付法，没给免付的办法（免付＝把手写读数换掉派生 `Debug`，已进队首）。
- 闸门：`sabotage-domain --lib` **479 同数**（8.33 s）／`sabotage-semantic --lib` **597 passed／39 ignored**（203.50 s，同数）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那条 `domain_standalone_replay_tests.rs:443`。


**——P230a 落地（`git log --oneline --grep='P230a'`：把「合法棋盘会不会让域 panic」从注释里的一句话变成逐帧测量——`$4D4A` 停止行表的天花板实测＝4）**：**一条从未被量过的契约，第一次有了距离、方向和一份"没测到哪"的清单**

- **触发**：【P226b】点名三条缺口里的第②条——"域的合法性仍欠：合法棋盘能让域 `assert`／panic"。表沿那两条 assert（【P227b】已把另两条换成 decline）留下的正是这一族：`PARA_STOP_ROW`（RAM `$4D4A`，16 枚伞兵停止行）有**两个读者**按**地面高度**下标——伞兵落地判据 `$4B0A` 读 `PARA_STOP_ROW[ground[column]]`、walker 重坐 `SimpleMove $59F0` 读 `PARA_STOP_ROW[dug]`——域侧各挂 `assert!(height < 16)`。界只写在 doc 里，没人量过"合法游戏最高能把某一列垒到几"。
- ★**天花板（逐帧读板子 RAM 的 40 列 `$43E5..$440C`，并在同一瞬间比对域自己的表）**：机器逐帧对账最长的一局（`the_board_ride_holds_through_the_whole_game`，5,128 帧）与域自己最长的无板骑法（`six_board_free_lives_print_the_score_they_died_with`，6,000 帧／六条命）**给出同一个三元组：高度 4／帧 0／列 17**——正是 `init_game` 建市的冠。⇒ **城市从未长得比它出生那天更高**：每一笔抬（walker 重坐抬城心邻列、安全落地 `INC $43E5,X`）都由同一列上那一笔挖付掉，这一局里高度只降不升；16 格的表留下 **12 格余量**。
- ★**表尾外那一读不再是谜**（`sabotage_js/docs/DISASSEMBLY.md` 字面，已写进 `PARA_STOP_ROW` 的 doc）：紧跟表的四枚 `$4D5A = $10,$20,$40,$80` ⇒ 高度 16..=19 会把伞兵停在**行 16/32/64/128**（几乎画面顶）；再往后从 `$4D5E` 起是 `hires_addr_hi`（HIRES 行地址高字节表）⇒ 高度 ≥20 会把 `$20,$24,$28,$2C,…` 当停止行读。**知道会读到什么**，是把它接成真实行为的前提。
- ★牙两枚（`cp -a` 还原＋`touch`＋`cmp` 相同）：**T1** 高水位判据写成 `*height > mark.0 + 1` ⇒ 记录退化成 `(3, 0, 16)`、钉红（⇒ 逐列真在读，不是抄一个常数）；**T2** 机器侧读表基址挪一格 ⇒ "两张表是同一张"的比对**在帧 0 就红**（⇒ 钉的是这 40 个地址，不是任意 40 字节）。
- **本批不证明**：★**深那一半没有被自然玩法骑过**——实测最高点**等于**冠 4，所以高度 5..=15（停止行 `$9B` 一路到 `$7D`）在这两条骑法里**一次都没出现**；这两条证人于是只证明"城市被建起来了"，深半张表要么根本不会被自然玩法产生、要么得播种才见得到（**已进队首**）。★**表尾外那一读仍不建模**——域仍对高列 `assert`，本批只把"读到什么"记成数字，接成真实行为是下一批。★零行为改动、页面残差一分未动 ⇒ 完成度仍按 **≈80%** 记。
- 闸门：`sabotage-domain --lib` **479 passed**（9.44 s，同数）／`sabotage-semantic --lib` **597 passed／39 ignored**（206.90 s，同数）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那条 crates/games/sabotage-semantic/src/domain_standalone_replay_tests.rs:443:5。

**——P231a 落地（`git log --oneline --grep='P231a'`：`$42xx` 游戏状态族具名，融合层裸址 **304→277**，另把 18 枚重复拼写折进同一本 registry）**：**帧体赖以运转的那批计数字节在 Rust 里从此各只写一次，而且每一枚的名字都被拿去和 ROM 自己的符号对过质**

- 证了什么（**命名本身，零行为改动**）：`semantic_routines` 里 **27** 处内联 `$42xx` 换成 14 枚 `ram_map` 常量——投放事件计数器 `$42D6`／飞机生成计数器 `$42D7`／直升机模式计数器 `$42E2` 与它自己的翻圈计数 `$42E3`／复制保护计数器 `$42BB`／桨上次读数基址 `$42DC`（按 `$42DE` 变址读）／最高分 BCD 对 `$42E6:$42E7`／炮塔旧角度 `$42E9`／**打开整块更新的那个门** `$4263`，外加 `do_updates` 扇出的四个 `JSR` 返回点 `$427D`/`$4280`/`$4283`/`$4286`（飞艇扫过→按钮轮询→声音播放→破片更新，帧内次序就写在这四个名字里）。
- ★**只有逐行读 listing 才会看见的一条事实**：`$42D6:$42D7` 与 `$42E2:$42E3` 在数据段各被排成**一行 `.byte $00,$00`**，看上去像两个 16 位量；而**代码**把它们当四枚互不相干的 1 字节计数器用——`$42D6` 每帧 `$4141` 减一、归零那一帧重装 `$15` 并调 `try_drop_para`＋`try_drop_bomb`；`$42D7` 每帧 `$415F` 减一、归零那一帧重装 **`$0A`（不是 `$15`）** 并只调 `try_create_flier`；`$42E3` 只在 `$42E2` 翻圈那一帧被 `INC`，数到 `$03` 才推 `WAVE_COUNTER`。⇒ **命名按代码的形状（四名），不按数据行的排版（两行）**；这条排版事实本身被 `the_three_names_we_chose_are_not_the_roms` 钉住（那两行确实是二字节、且 `$42D7`/`$42E3` 在 listing 里没有自己的行）。
- ★**"名字↔机器"证人（新文件 `domain_state_family_naming_tests`，7 条）**：① 八枚 ROM 有符号的地址（`set_to_one`/`cp_check_ctr`/`drop_event_ctr`/`heli_mode_ctr`/`high_score`/`gun_destroy_timer`/`old_gun_angle`/`paddle0_prev`）逐枚要求**该符号就展开在常量所存的那个地址上**，并要求这个符号不跟着别的地址出现 ⇒ 改一个 digit 当场红；② 三枚 ROM **没**符号的（`$42E7`/`$42D7`/`$42E3`）**明写"名字是我们起的"**（判据：批注里的方括号组全是裸址 `[$42D7]` 而非符号），改用它门控的那次调用作证据（`$4169 JSR $619A try_create_flier`、`$40FB CMP #$03`、`$4011 CMP $42E7`）；③ 四枚 `*_RETURN` 必须是"某条 `JSR`（opcode `$20`、三字节）之后那一格"，且那一行的批注要写着被调者名字；④ `set_to_one` 在整个 listing 里**恰好一个写者＋一个读者**（写者＝开机 `FillHoles` 拷贝循环末尾那笔 `INC $4263`）⇒ ROM 那个读起来像赋值语句的名字有了出处，而它**永不被清**；⑤ registry 与机器自己的 BCD 投影（`crate::HIGH_LO`/`HIGH_HI`）必须同址，字面只留在投影那一侧。
- ★**同一批把 18 枚重复拼写折进 registry**：`domain_export` 此前自己又把 `$42D6`/`$42D7`/`$42D8`/`$42DA`/`$42DB`/`$42DC`/`$42DE`/`$42DF`/`$42E0`/`$42E1`/`$42E2`/`$42E6`/`$42E9`/`$42EB`/`$42ED`/`$42EE`/`$5B28`/`$6429` 拼了一遍；现在折成 `= crate::ram_map::<名> as usize`，例程层与投影层不可能再对"这一格是谁"各说各话（逐枚先断言两侧数值相同再折）。★代价被量下来：**named 236→230**——"折到已有名字"删掉一次拼写却不新增拼写。⇒ **命名只会抬高 named，折叠只会压低 named，只有 bare 是棘轮**；`hex_ledger_tests` 的 named 地板因此**故意留在 210** 没跟着读数抬，否则下一次诚实折叠会变成一条假红（口径已写进那条断言上方的注释）。
- 牙五处（跑完 `cp -a` 还原＋`touch`＋`cmp` 逐字节 SAME）：**T1** `CP_CHECK_COUNTER 0x42bb→0x42ba` ⇒ `rom_symbols_sit_where_the_registry_says` 0.08 s 红；**T2** `UPDATES_SOUND_RETURN 0x4283→0x4286` ⇒ 红在「`$4283` 调的是 `$52EE`，不是 `make_sounds`」；**T3** `HELI_MODE_WRAP_COUNT 0x42e3→0x42e4` ⇒ 红在「`$40F5` 该是翻圈那一笔 `INC`」；**T4/T5** 折叠面：`domain_export::HIGH_SCORE` 折错名字（指向 `SCORE_LO`＝`$42EB`）⇒ `snapshot_maps_documented_ram_layout` 红在 `Bcd16 {52,18}` vs `{120,86}`、`domain_state_mirrors_semantic_machine_for_1200_frames` 红在 `0` vs `4321`；`PADDLE_PREV` 折到 `PADDLE_NUM` ⇒ 红在 `[1,1]` vs `[17,34]`。
- ★**T4 的第一版没咬住，那是一条真发现**：把同一个折叠改错之后，**三条名字里带 `high_score` 的证人全绿**——那些夹具里最高分与当前分**同为 0**，读错一格读出的是同一个 0。⇒ **"证人名字里有 high_score"不等于"它分辨得出 `$42E6` 与 `$42EB`"**；换成分辨得出的夹具（`domain_snapshot_tests` 那对 `0x78/0x56` 与 1,200 帧镜像）才咬。口径入台账：**挑牙要看夹具里那两个字节是否取不同值，别按测试名挑**。
- **本批不证明**：★**残差一分未减、新增行为 0** ⇒ 完成度不变（仍 ≈80%，【P226b】口径）；`$42xx` 仍留 **6** 枚裸字面（5 枚 dispatch 分支键＋`c.pc = $4260` 那笔 `JMP` 跳板），按【P228a】立的口径「跳转目的地留裸、被建模例程的阶段标记具名」——★这条口径本批被机器化：`the_fused_layer_actually_uses_these_names` 要求融合层里剩下的每一枚 `$42xx` 必须待在 `=> ` 分支键或 `c.pc =` 那一行上；★**没有推进任何一道硬门槛**（`Game::tick()` 长程逐帧差分、运行时去模拟器）；ROM 无符号那三枚的名字是**我们的读法**不是 ROM 的说法；`domain_export` 其余地址（`$60AD`/`$42F5`/`$4340`/`$58xx` 那组绘制入口…）registry 里还没有名字，仍各自拼字面。
闸门：`sabotage-domain --lib` **479 同数**（7.82 s）／`sabotage-semantic --lib` **597→604 passed／39 ignored**（208.69 s）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标净／`cargo fmt --check` 净／`hex_ledger` 六条证人绿（bare `semantic_routines=277`、named 230、地板 210 守住）；clippy 强制重 lint（`touch` 两个 `lib.rs`）后两 crate 内仍只剩既有那一条。

**——P232a 落地（`git log --oneline --grep='P232a'`：`$41xx` 帧阶段族具名，融合层裸址 **277→260**，这一族在融合层清零）**：**帧体的阶段第一次能从上往下读出来——十六枚地址换成十六个名字，而名字按地址升序就是世界被更新的次序**

- 证了什么（**命名，零行为改动**）：`late_entry`（`$40DD..$4206`）的 **17** 处内联 `$41xx` 换成 16 枚 `ram_map` 常量（`LATE_UPDATE_GAME` 加十五个调用返回点），`$41A1` 一枚管两处（跳过开枪的 `JMP` 落点／`fire_shell` 的返回点）。★队首粗数 **10** 枚被尺子改成 **17 处／16 个地址**——继 P228a 的 29→30、P231a 的 26→27 之后第三次「粗数偏低」，队首的数只能指路不能估工。
- ★**六条证人**（新模块 `domain_frame_stage_naming_tests`，读已入库的 `DISASSEMBLY.md`）：15 个返回点必须紧跟 opcode `$20` 的三字节 `JSR` 且批注写明被调者；5 枚 ROM 标签必须落在自己说的地址上方；另 11 个返回点必须**没有**标签（这才允许 doc 说「名字是我们起的」）；5↔11 的划分钉成一个数；★一条防「空转断言」的下限守卫（解析器须在帧体窗口读到 ≥15 枚 `LateEntry_*`）；融合层逐名点数＝17，并留下一条**新棘轮——融合层内 `$41xx` 裸字面为零**（比 `$42xx` 那族更紧，那族还允许数字留在分支键上）。★次序本身成了一条断言：十六枚必须按地址升序，否则「名字读得出帧内次序」这句话不成立。
- ★**读取器只留一份**：listing 解析从 `domain_state_family_naming_tests` 抬成 `pub(crate)` 并加上标签抽取，两族证人共用（【P229a】「不留两份会各自漂移的副本」）。尺子：bare `semantic_routines` **260**、named **246**、其余生产文件 0。
- 牙五枚：`LATE_SKIP_DRAW +1`⇒命名证人红；`LATE_UPDATE_GAME −3`⇒标签证人红；★**行为牙** `LATE_READ_PADDLE_RETURN +1`⇒`routine_equiv_tests` 的 `late_entry/idle` 在总线 **#37,109** 分道（`$A8` vs `$A9`）⇒常量在融合层里是活的；预算 `260→261`⇒尺子红；划分钉 `11→10`⇒红。★**T5 第一版是空跑**（`cargo fmt` 把那条 `assert_eq!` 拆了三行，sed 锚点没落上）⇒ 牙的锚点必须按 fmt 之后的文本现采。
- **本批不证明**：★残差一分未减、新增行为 0 ⇒ 完成度不变（仍 ≈80%）；**未推进任何硬门槛**；只钉名字↔地址，不证明融合层跑的就是 listing 那条例程；ROM 无标签那 11 枚的名字是我们的读法；`$40xx` 那 9 枚仍裸（含 `main_loop` 与 `late_entry` 两枚阶段入口，是下一族最便宜的起点）。
闸门：`sabotage-domain --lib` **479 同数**、`sabotage-semantic --lib` **604→610 passed／39 ignored**、`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净、`cargo fmt --check` 净、`hex_ledger` 六条绿（bare 260／named 246／地板 210）、clippy 两 crate 内仍只剩既有那一条；★顺手统一了归档块数口径（实测 `grep -c '^## P'`＝138，此前两处各写 19 与 124）。

**——P233a 落地（`git log --oneline --grep='P233a'`：`$40xx` 帧入口族具名，融合层裸址 **260→251**，★继 `$41xx` 之后第二个在融合层清零的族）**：**开机与帧体之间那几次交接第一次有名字——四枚例程入口加一枚标题打印的返回点，而「名字↔listing 标签↔调度臂上的被调者」三方对齐**

- 证了什么（**命名，零行为改动**）：`semantic_routines` 的 9 处内联 `$40xx` 换成 5 枚 `ram_map` 常量——四枚**被建模例程的入口** `COLD_INIT_ENTRY`(`$4000`)／`WARM_INIT_ENTRY`(`$400E`)／`MAIN_LOOP_ENTRY`(`$40B4`)／`LATE_ENTRY`(`$40DD`)，加一枚同段内的**返回点** `WARM_TITLE_RETURN`(`$402F`＝`$402C JSR $6D8C print_title` 的返回)。九处＝四枚调度键＋一笔 pc 判据＋三笔例程尾的 `JMP`（`erase_and_start`→`$4000`；`late_entry` 帧末两笔→`$40B4`；炸炮最后一帧→`$400E`）。
- ★**把「跳转目的地留裸」这条口径收紧了**：`dispatch` 的匹配键也可以是名字（`MAIN_LOOP_ENTRY => main_loop(c, bus),`）——Rust 里 `const` 路径在 `match` 里就是**常量模式**，改名不花行为代价，却让每条调度臂自己说出「这个地址就是那个例程的入口」。⇒ 【P231a】那句不是天花板，只是省力选择；现在可执行的判据是**同一族在融合层清零**（`$41xx`、`$40xx` 双双零裸）。
- ★**六条证人**（新模块 `domain_frame_entry_naming_tests`）：**三方对照**（listing 标签＝常量＝被调者，同一个词）；★**不许发明跳转**（每一笔 `jmp_abs(NAME)` 都要有 listing 里的 `JMP` 对应，且跳进该入口的次数**不得多于 ROM**；`LATE_ENTRY` 记 0，因为 `$40B1 JMP $40DD` 在融合层是直接调用）；ROM 跳入站点逐地址钉死（`$42D2→$4000`／`$4204→$400E`／`$41ED`+`$4201→$40B4`／`$40B1→$40DD`，且每条 `JMP` 的批注要写被进入的例程名）；`$402F` 走【P232a】那把**返回点**尺并额外要求融合层在调用后**立刻**问 `c.pc != WARM_TITLE_RETURN`；五枚互异且升序；★下限守卫＝`$4000..$4206` 窗口必须同时解析出 ≥4 条小写例程标签与 ≥8 条大写符号。
- ★**名字归属由排版作证**：listing 在这四个入口印**小写蛇形**（`cold_init:`/`warm_init:`/`main_loop:`/`late_entry:`，与本 crate 的 Rust 例程同名），而同一批例程内部的分叉点印的是反汇编者自己的大写符号（`WarmInit_NotHigh` `$402C`／`MainLoop_NotDelay` `$40B7`／`LateEntry_UpdateGame` `$412A`／`EraseAndStart_Loop` `$42C8`）⇒ 入口名是**例程表的名字（我们的）**；本批不冒充 ROM 说法，只把「两种排版同时在场」钉成读得出来的条件。
- ★牙五枚（`cp -a` 还原＋`touch`＋`cmp` SAME）：**T1 ★行为牙** `MAIN_LOOP_ENTRY 40b4→40b5` ⇒ `routine_equiv_tests::semantic_routines_match_generated_stream` 红（调度键挪一格 ⇒ `$40B4` 落不进融合例程）⇒ 常量在融合层里是活的；**T2** `COLD_INIT_ENTRY +1` ⇒ 两条证人同时红（无标签／JMP 站点变）；**T3** `WARM_TITLE_RETURN 402f→4032` ⇒ 红在「`$402F` 该是那条 JSR」并印出实际行 `LDA $C051`；**T4** 预算 `251→252` ⇒ 尺子红；**T5** 反发明列 `LATE_ENTRY 0→1` ⇒ 红。★**牙自身的两条口径**：① 还原函数里备份名与源文件名必须对得上——T5 的还原失败使**变异留在树里**，靠收尾那次全绿复跑才抓出来；② 断言消息 `{:?}` 打印 `&[u16]` 是十进制（`[16561]`）⇒ 证人消息里的地址一律自己格式化成 `$XXXX`。
- ★**顺手补两处文档漂移**：`hex_ledger_tests::BUDGET` 的来历流水段此前停在 P231a（P232a 改了数没写句子），本批把 P232a／P233a 各补一句，并把「命名抬 named、折叠压 named、只有 bare 是棘轮 ⇒ named 地板故意留 210」放回它自己的出处旁边；归档块数随本批滚动 `138→139`（搬下去的是 P227b，按 newest 在上放在 P227a **之上**，不是放在 P226b 之前——这条位置口径也写进了归档头部）。
- **本批不证明**：★**残差一分未减、新增行为 0** ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；**未推进任何硬门槛**；只钉名字↔地址↔标签↔被调者，**不证明**融合层跑的例程就是 listing 在该入口画的那段（帧边界 golden 的活）；`LATE_ENTRY` 只当调度键用是**建模口径**而非机器事实（机器侧 `$40B1` 那笔 `JMP` 是否真被走到，本批没读总线）；`$C0xx` 软开关 9 处与 `$45xx`/`$60xx`/`$69xx`/`$71xx` 几族仍裸。
闸门：`sabotage-domain --lib` **479 同数**（7.82 s）／`sabotage-semantic --lib` **610→616 passed／39 ignored**（195.89 s）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／`hex_ledger` 六条绿（bare `semantic_routines=251`、named 总数 251、地板 210 守住）／clippy 强制重 lint 两 crate 内仍只剩既有那条 `domain_standalone_replay_tests.rs:443:5`。

**——P234a 落地（`git log --oneline --grep='P234a'`：`$C0xx` 机器软开关族具名，融合层裸址 **251→242**，★第一个「不是 RAM」的族，I/O 页在融合层清零）**

- 证了什么（**命名，零行为改动**）：`semantic_routines` 的 9 处内联 `$C0xx` 换成 8 枚 `ram_map` 常量——`SPKR_TOGGLE`(`$C030`，两处：`make_sounds` 的读 `$6CBE`＋`update_fliers` 的测 `$6360`)／`KBD_READ`(`$C000`)／`KBDSTRB_CLEAR`(`$C010`)／`TXTSET_READ`(`$C051`)／`TXTPAGE1_READ`(`$C054`)／`PTRIG_READ`(`$C070`)／`PADDLE_TIMER_READ_BASE`(`$C064,X`)／`PADDLE_BUTTON_READ_BASE`(`$C061,X`)。★这一族的命名问题与前面所有 RAM 族不同：地址不是**住处**而是**动作**（`$C030` 每访问一次翻一次喇叭、`$C010` 每写一次吃掉一个键、`$C070` 每读一次重启桨定时器），所以名字要说的是这次访问在干什么。
- ★**名字来源分两档，两档都不许越过 listing**：六枚取 listing 行末方括号里的词（`[SPKR 扬声器翻转]`／`[KBD 键盘数据]`／`[KBDSTRB 清键盘选通]`／`[TXTSET 文本模式]`／`[TXTPAGE1 文本页 1]`／`[PTRIG 触发桨]`），常量名必须含该词、注册表文档必须引该句；★两枚（`$421C LDA $C064,X`／`$4253 LDA $C061,X`）listing **无注** ⇒ 名字只说角色（在 `read_paddle`／`check_button` 里、被 `PADDLE_NUM` 索引、读到 bit7 清零为止），且证人把「该行方括号组数恒为 1」钉成条件——将来 listing 加了注，证人先红，由人决定升级，而不是把手册词洗成 ROM 证据。
- ★**六条证人**（新模块 `domain_io_switch_naming_tests`）：六枚名字↔listing 批注词↔每条 ROM 行的助记符（`LDA`／`BIT`／`STX`）三方一致；两枚无注的保持无注且**必须带 `,X`**、X 必须来自 `$42DE`；★九笔触点逐笔钉成**调用形状**（`abs_read`／`bit_abs`／`stx_abs`／`abs_x_read`）且每形状全文件恰好一次；融合层一枚四位 `$C0xx` 都不许剩；八枚互异且 `$C061 + 3 == $C064`（那两行 `LDA ...,X` 依赖的算术，写反即红）；每枚常量的文档 cite 自己宣称的每个 ROM 站点。
- ★**模型比机器少的那些笔照记不平均**：`$C054` listing 两笔读（`$4032`／`$4068`，第二笔在 `warm_init` 区间 `$400E–$4044` 之外）而融合层只建模第一笔；`$C000` 两笔只建模帧体 `$416C`；`$C010` 三笔（`$4041`／`$404B`／`$4173`）只建模 `$4173`。
- ★牙五枚（`cp -a` 还原＋`touch`＋`cmp` 全 SAME＋收尾全绿复跑）：**T1 行为牙** `SPKR_TOGGLE c030→c031`⇒`routine_equiv_tests::semantic_routines_match_generated_stream` 红；**T2 行为牙** `PTRIG_READ c070→c071`⇒同一条红；**T3** `TXTPAGE1_READ c054→c051`（并成一枚）⇒证人两条红；**T4 反发明牙** 桨计数那一读丢掉 `,X`⇒证人两条红**且等价流也红**（索引是行为不是措辞）；**T5** 预算 `242→243`⇒尺子红 `below budget`。
- **本批不证明**：残差一分未减、新增行为 0 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；**未推进任何硬门槛**；只钉名字↔latch↔listing 批注↔访问形状，★不证明真实帧里这些 I/O 站点被走到（那是总线逐帧对账的活）；★六枚名字引的是 **listing 的说法**而非硬件手册的说法（listing 记 `$C051` 作 `TXTSET`，本批就写 `TXTSET_READ`，与外部手册是否同名没查）；`$45xx`/`$60xx`/`$69xx`/`$71xx` 四族仍裸。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **616→622 passed／39 ignored**／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标净／`cargo fmt --check` 净／clippy 强制重 lint 后自家两 crate 仍只剩既有那条 `domain_standalone_replay_tests.rs:443:5`；尺子 bare `semantic_routines` **251→242**、named **251→259**、其余五个生产文件 0；台账 HANDOFF 保留 6 批（P234a…P229a）、归档 **139→140**（搬下去的是 P228a）。

**——P235a 落地（`git log --oneline --grep='P235a'`：`test_flier_shot` 的暂存五枚＋两枚调用返回点具名，融合层裸址 **242→230**，★第一批名字**由 ROM 自己给出**，命名证人当场抓到 `FPLIER` 拼错而 622 条行为证人一条没红）**

- 证了什么（**命名，零行为改动**）：`semantic_routines` 里 `test_flier_shot`（子弹打飞艇的判定）剩下的 12 处内联裸址换成 7 枚 `ram_map` 常量——五枚暂存 `TEST_FLIER_SHOT_C_PIXEL`(`$6923`)／`C_X_HI`(`$6924`)／`C_Y`(`$6925`)／`C_IDX`(`$6926`，这一遍在测第几枚飞艇记录)／`C_OFF`(`$6927`)，两枚返回点 `TEST_FLIER_SHOT_SHRAPNEL_RETURN`(`$6912`＝`$690F JSR $510E add_shrapnel` 的返回)／`TEST_FLIER_SHOT_SCORE_RETURN`(`$6921`＝`$691E JSR $5BB8 increase_score` 的返回)。
- ★**名字来源第三档，也是最强的一档**：listing 把这五个字节打成**数据行** `.byte $00 ; TestFlierShot_flier_c_pixel`，且每条碰它的代码行都在注释里重复同一符号 ⇒ 常量名不许自己发明。证人因此换一把新尺：**常量拆词后的词集必须等于符号拆词后的词集**（不是包含、不是相似）。★这把尺抓到我拼成 `FPLIER`（多一个 P），而**同期 622 条行为证人一条都没红**——这就是「消除裸十六进制」这条验收标准为什么必须是**命名对质**而不是**行为绿灯**的实证。
- ★**暂存块的位置是证据不是巧合**：例行范围表 `| \`$688A\` | \`$6923\` | flier | \`test_flier_shot\` |` 说例程在 `$6923` 前结束，五枚暂存恰从 `$6923` 连排到 `$6927` ⇒ 证人钉「连续五字节＋起点＝范围末」。入口存 A/X/Y 是为了走过两个会毁 X 的被调者后把寄存器原样交回调用者。
- ★**六条证人**（新模块 `domain_flier_shot_scratch_naming_tests`）：五枚名字↔符号词集相等＋必须是数据行＋每条触点行 `expands(symbol, addr)`；暂存块连续五字节且接在范围末；★**12 处逐笔钉成调用形状**（`sta_abs`/`stx_abs`/`sty_abs`/`lda_abs`/`ldy_abs`/`and_abs`/`jsr_to`）且每形状恰好一次、总笔数必须等于 12；★两枚返回点走【P232a】那把尺（`JSR`／3 字节／opcode `$20`／`addr == call_site+3`／烘进的操作数字节＝listing 操作数字节＝被调者地址／段落头逐字 `── $510E  add_shrapnel  [`）；★防空转守卫（窗口内 `TestFlierShot_` 数据行 ≥5）；注册表文档行必须 cite 每处 ROM 站点并逐字引符号。
- ★**牙六枚**（`cp -a` 还原＋`touch`＋逐文件 `cmp` 全 SAME＋收尾全绿复跑）：`C_IDX 6926→6927` ⇒ 证人三条红＋**等价流红**；`C_PIXEL 6923→6924` ⇒ 三条红；`and_abs→lda_abs`（改访问形状）⇒ 一条红＋**等价流红**；`SHRAPNEL_RETURN 6912→6915` ⇒ 一条红＋**等价流红**；`C_Y 6925→6926`（破连续块）⇒ 三条红；预算 `230→231` ⇒ 尺子红。
- **本批不证明**：残差一分未减、新增行为 0 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；**未推进任何硬门槛**；只钉名字↔符号↔触点形状↔返回点，★不证明这五枚暂存在真实帧里真按这条序被读写（内容与时刻属总线逐帧对账）；两枚返回点 listing **无标签** ⇒ 名字只声称「哪一笔调用返回于此」，不许升级成 ROM 的说法；`$69xx` 仍剩 `$6928`/`$69D6`/`$69DD`/`$69F7` 四枚未具名。
闸门：`sabotage-domain --lib` **479 同数**（8.37 s）／`sabotage-semantic --lib` **622→628 passed／39 ignored**（205.20 s，★＋6 全是本批新证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 强制重 lint 后自家两 crate 仍只剩既有那条 `domain_standalone_replay_tests.rs:443:5`／`hex_ledger` 六条绿（bare `semantic_routines=230`、named 266）。★改动 5 个文件＋2 份文档；★顺手自纠：`hex_ledger` 来历段先按旧行号插错位，按「插入前 `grep -n` 现采锚点」重排为 P231a→…→P235a→收尾句。

**——P236a 落地（`git log --oneline --grep='P236a'`：`$69xx` 一族收口，融合层裸址 **230→225**，★三枚名字来自 listing 的标签／符号、第四枚所在地**无标签**，于是「无标签」本身成了断言＋一条防空转守卫）**

- 证了什么（**命名，零行为改动**）：`semantic_routines` 里 `$69xx` 最后 5 处内联裸址换成 4 枚 `ram_map` 常量——两枚调度键 `TRY_DROP_BOMB_ENTRY`(`$6928`)／`UPDATE_BOMBS_ENTRY`(`$69D6`)、一枚回边 `UPDATE_BOMBS_LOOP`(`$69DD`＝listing 自己的符号 `UpdateBombs_Loop:`)、一枚返回点 `UPDATE_BOMBS_ERASE_RETURN`(`$69F7`＝`$69F4 JSR $6A87 draw_bomb` 在**擦的一遍**里的返回)。
- ★**循环地址为什么值得名字**：机器到 `$69DD` 有两条路——从循环前奏落进来，和 `$6A83 JMP $69DD`（一条炸弹记录处理完把循环交给下一条）。融合层把后一条写成跳回自己 `loop` 的顶，于是那个数字是唯一说得出「跳回的是哪个循环」的东西。★牙 T3（回边目标 `69DD→69DE`）**同时**咬住命名证人与等价流 ⇒ 融合层那一笔 `jmp_abs` 有可观察后果，不是装饰。
- ★**返回点靠落点认亲**：`$69F7` 印的是 `LDX $76`——把 `UpdateBombs_Loop` 存进去的记录下标取回来（`draw_bomb` 会毁 `X`）。证人逐字钉这一笔，于是它不会与同一函数里 `$6A12`（画的一遍）／`$6A77`（破片尾巴）两枚返回点混起来。
- ★**七条证人**（新模块 `domain_bomb_dispatch_naming_tests`）：例行范围表行＋小写标签＋分派臂例程名三方对照（两枚入口）；★**ROM 的 `JSR` 集合恰好是文档 cite 那一处**（`$414E`／`$413E`，且批注含例行名）——一枚只被用一次的入口常量不问「谁叫它」就分不清被调与没人到；回边词集相等＋`$6A83` 逐字 `JMP $69DD`＋★**回边落在例行范围表那一段之内**（`range_of` 现采表行两枚地址，断言 `start <= $69DD < end`；★这条是 clippy 逼出来的——原先写的是「回边 > 入口」这种**两枚自家常量互比**，被 `assertions_on_constants` 点出后换成拿表当尺）；返回点走【P232a】尺＋落点逐字 `LDX $76`＋**断言此处无标签**；★整族不留裸 `0x69xx` 字面量且四个名字合计恰好五处使用；★**防空转守卫**（窗口内 `UpdateBombs_*` 标签 ≥5 且 `$69D6`/`$69DD` 必须带标签）——否则「`$69F7` 无标签」只是关于读数器的事实；注册表文档逐字 cite 自己的 ROM 站点。
- ★**牙七枚**（`cp -a` 还原＋`touch`＋逐文件 `cmp` 全 SAME＋收尾全绿复跑）：`6928→6929` 与 `69d6→69d7`（调度键）各咬住证人＋**等价流**；回边 `69DD→69DE` 同样两条都红；返回点 `69F7→69F9`（跳过 `LDX $76`）证人红＋**等价流红**；★**文档牙**只把回边文档里的 `$6A83 JMP` 换成白话 ⇒ 证人红而等价流不动（「出处跟着名字走」是承重的）；预算 `225→226` ⇒ 尺子红；★**读数器牙**把 `range_of` 的两枚地址读反 ⇒ **只有回边那条证人红**、其余六条与等价流不动（「回边在范围内」真的在消费表行）。
- **本批不证明**：残差一分未减、新增行为 0 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；**未推进任何硬门槛**；只钉名字↔标签↔例行范围表↔调用点↔落点，★不证明真实帧里炸弹被投下或被移动；★`$6Axx` **仍全裸**（同函数另外两处返回点 `$6A12`/`$6A77`、`$6A4E`、`draw_bomb` 入口 `$6A87`、其内部 `$6AC9`/`$6ACF`/`$6AD2`，实测 10 处／7 枚，下一批）；`$69F7` 的名字是我们的，不许读成机器说过的词。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **628→635 passed／39 ignored**（★＋7 全是本批新证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 强制重 lint 后自家两 crate 仍只剩既有那条 `domain_standalone_replay_tests.rs:443:5`／`hex_ledger` 六条绿（bare `semantic_routines=225`、named 270）。★改动 5 个文件＋2 份文档；★顺手把【P235a】模块的 `words()` 抬成 `pub(crate)`，词集尺从此两个模块共用一份实现。
**——P237a 落地（`git log --oneline --grep='P237a'`：`$6Axx` 一族——炸弹这一趟的里面，融合层裸址 **225→216**，★四枚名字来自 listing 自己的符号、两枚返回点**无标签**，★本批第一次出现「行为证人完全看不见」的地址：碰撞入口在融合层是**标签当 tag 用**）**

- 证了什么（**命名，零行为改动**）：`semantic_routines` 里 `$6Axx` 剩下的 9 处内联裸址换成 6 枚 `ram_map` 常量——两枚返回点 `UPDATE_BOMBS_DRAW_RETURN`(`$6A12`＝画的一遍调 `draw_bomb` 的返回，落点 `INC $6CD7` 在飞炸弹计数)／`UPDATE_BOMBS_SHRAPNEL_RETURN`(`$6A77`＝`add_bomb_shrapnel` 的返回，落点 `LDA #$FF`→炮台毁灭计时)、一枚会合点 `UPDATE_BOMBS_NO_OVFL`(`$6A4E`＝listing 符号 `UpdateBombs_NoOvfl:`，左/右越界两支线在此合流)、碰撞三枚 `DRAW_BOMB_CHECK_COLL1`(`$6AC9`)/`DRAW_BOMB_CHECK_COLL2`(`$6ACF`)/`DRAW_BOMB_CHECK_COMM`(`$6AD2`)。
- ★**四枚走词集相等尺**（listing 把符号印在那一行之上），★**两枚返回点走【P232a】尺＋断言此处无标签**，并沿用【P236a】的防空转守卫（窗口 `$6A0F–$6B1C` 内 `UpdateBombs_*`/`DrawBomb_*` 标签 ≥11 条，另逐条点名七条邻居标签必须还在）。
- ★**会合点的三条入边**：`$6A33 BCC`／`$6A47 BCS`／`$6A3A JMP`，listing 三行批注都写着同一个符号；融合层只把无条件那一笔写成 `jmp_abs`（证人钉「恰好这三条」＋「融合层恰好一笔」）。
- ★**碰撞三枚是新的形状**：融合层不跑那两条例程，而是调自己的 `check_bomb_coll` 并把「机器会从哪个入口进」当 **tag** 递进去；`if entry == …` 决定读哪一行图像表（`$6BCE,X` vs `$6BCF,X`），之后合到 `$6AD2` 的共享尾巴（存 `$7C`→`$7F` 为零即走→`[$0081] ← 1`，正是 `update_bombs` 在 `$6A65 LDY $81` 读回来炸掉炸弹与炮台的旗子）。★这枚数字唯一说出「接触来自精灵第几行」，而它不进总线状态。
- ★**牙七枚**（`cp -a` 还原＋`touch`＋逐文件 `cmp` 全 SAME＋收尾 naming 8／dispatch 7／ledger 6 全绿）：`COLL1 6AC9→6ACA` 命名两条红、**等价流不动**；会合点 `6A4E→6A4F` 两条红＋**等价流红**；画的一遍返回点 `6A12→6A15`（跳过计数）一条红＋**等价流红**；破片返回点 `6A77→6A79`（跳过 `LDA #$FF`）一条红＋**等价流红**；文档牙去掉 `$6ACC JMP` 引文 ⇒ 一条红等价不动；预算 `216→217` ⇒ 尺子红；★**tag 分支牙**把 `if entry == COLL1` 比成 `COLL2`（两行图像互换）⇒ 命名一条红、**等价流不动**。**T1/T7 是本批最硬的证据**：同一枚数字行为证人一条不红，只有命名证人在红（【P235a】`FPLIER` 之后的第二个实证）。
- ★**账本抓住的工具事故**：往 `lib.rs` 插 `mod` 行时只插一行，把邻居的 `#[cfg(test)]` 抢走 ⇒ 证人文件掉进 `production_files()`，它 cite 的三枚 ROM 地址被判「裸址不在账上」＋`the_gate_reads_this_crate` 红。口径：**插 `mod` 必须连自己的 `#[cfg(test)]` 一起插**。★本批工作区问题，已入库的 P236a 不带此 bug。
- **本批不证明**：残差一分未减、新增行为 0 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；**未推进任何硬门槛**；tag 牙等价流不红只说明**今天的等价流覆盖不到** `$7C` 那一存，不说明两行互换无害；★**暴露出更大的裸址盲区**：被调者地址在融合层写成 `jsr_push(c, bus, 0x87, 0x6A)` 这种两个单字节，实测 **44 笔／26 枚不同被调者**（含刚命名的 `$6A87`/`$6AC9`/`$6ACF` 与 `$6B2F`），账本四位扫描看不见 ⇒ 下一批先给账本加「两字节被调者」这把尺（只准降），再按族换成 `jsr_to(c, bus, NAME)`；`$6BC7`/`$6BCE`/`$6BCF` 是偏移表格（数据格，留裸）。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **635→643 passed／39 ignored**（★＋8 全是本批新证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 强制重 lint 后自家两 crate 仍只剩既有那条 `domain_standalone_replay_tests.rs:443:5`／`hex_ledger` 六条绿（bare `semantic_routines=216`、named 279）。★改动 6 个 rust 文件＋3 份文档；★顺手把【P236a】模块的五个读数辅助函数抬成 `pub(crate)`，两批证人共用一份 listing／融合层／注册表读数实现。

**——P238a 落地（`git log --oneline --grep='P238a'`：★先加尺、再改名——`JSR $addr` 被写成两个操作数字节这一整类，四位十六进制那把尺**一位都看不见**；新增第二把尺 `SPLIT_BUDGET`（等值，实测 86→**69 笔**），最热的 6 枚／17 笔换成 `jsr_abs`/`jsr_to_abs`，★17 笔换完 `bare` 仍 **216**＝盲区的实测形状）**

- 证了什么（**命名，零行为改动**）：`find_sites` 只报 ≥3 位十六进制，而 `jsr_push(c, bus, 0x0E, 0x51)` 的两个字节各 2 位 ⇒ 融合层 **86 笔**这类调用在【P165a】账本里读作零。新增 `Scan.split`＋`find_split_callees`（按列序返回 `$HILO`；needle 带左括号故 `jsr_to(` 不误读 `jsr_to_abs(`；参数按顶层逗号切；只认 `0x`＋恰好两位）＋`SPLIT_BUDGET`（等值语义：多了报越界、少了报 `below budget`）。★尺子自检钉住**两把尺不互相吞**：`jsr_to(c, bus, 0x2F, 0x6B, 0x6A77)` ⇒ 被调者 `$6B2F` 进 `split`、返回点 `0x6A77` 留 `bare`；`jsr_abs(c, bus, ADD_SHRAPNEL_ENTRY)` ⇒ 两边都空。
- ★**换掉的 6 枚／17 笔**（ROM 侧笔数先从 listing 数出来再动手）：`$510E add_shrapnel` **7**／`$5BB8 increase_score` **6**／`$6928`、`$69D6`、`$6AC9`、`$6ACF` 各 1（后四枚前批已命名，本批新建 `ADD_SHRAPNEL_ENTRY`/`INCREASE_SCORE_ENTRY`）⇒ 证人把「**融合层调用笔数＝ROM 的 `JSR` 笔数**」钉成等式（7／6，两侧各自实测），两枚新常量走【P233a】三方对照，词集尺在此只许多一个角色词 `entry`。
- ★**防回潮那条是全局的**：扫 `ram_map` 全部 **138** 枚四位常量，任何一枚在融合层被写成 `0xLO, 0xHI` 即红（现采零冲突＋`scanned >= 130` 防空转）——`SPLIT_BUDGET` 只会数数，认不出「这枚地址早有名字」。
- ★**牙逼出来的形状改正**：T7 把 `jsr_to_abs` 的 `run_to` 删掉，**行为证人照旧不红** ⇒ 该类副本没有行为证人；于是 `jsr_to_abs` 改为**委托 `jsr_to`**（不留第二份 push-run-compare 副本），而 `jsr_abs` 的字节序由 T4 证明**被等价流咬住**。牙八枚全红在预期处，还原后 naming 5／ledger 8／equiv 1 全绿、逐文件 `cmp` SAME。
- ★**改基线的 4 条前批证人**（不是行为回退）：两枚返回点的 `needle` 与「调用里烘进的操作数字节」两条改用**命名调用＋`const_addr` 解析常量值再比字节**；dispatch 的「四名合计使用笔数」**5→7**；draw 的 tag 计数 **COLL1 2→3／COLL2 1→2**（页边修正路径里那两笔 `jsr_abs` 从前是拆字节，尺子看不见）⇒ tag 故事未动（`check_bomb_coll(..., COLL1)` 仍恰好一条）。
- **本批不证明**：★`run_to` 那一半仍无行为证人（T7/T7c 两度绿）；★**用户点名的四位裸址债一分未还**（`bare`/`named` 都没动），还的是另一本账；余 **69 笔**拆字节调用照旧；`jsr_to` 的 `ret` 实参仍是裸四位；残差一分未减 ⇒ 完成度不变（仍 **≈80%**）；六道硬门槛一点没动。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **643→650 passed／39 ignored**（★＋7 全是本批新证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 8 个文件。


**——P239a 落地（`git log --oneline --grep='P239a'`：★分数一族收口＋一把尺子的第一次双降——`$5BE6 reduce_score`／`$5C12 do_draw_score` 共 **6 笔**拆字节调用换成名字（第二把尺 **69→63**），加上 `$5BDC` 那枚自带 listing 符号 `DrawScore:` 的**跳板**具名 ⇒ 四位尺 **216→215**（★P231a 以来第一次动 floor）；★同一批把【P238a】刚立的「ROM `JSR` 笔数＝融合层调用笔数」**当场打破**：`do_draw_score` ROM 是 **4** 笔、融合层是 **5** 笔，差的那一笔来自机器 `JMP $5BDC` 走进那两指令跳板、融合层把跳板就地展开）**

- 证了什么（**命名，零行为改动**）：三枚分数例程入口至此全部有名——`INCREASE_SCORE_ENTRY`(`$5BB8`，【P238a】)＋`REDUCE_SCORE_ENTRY`(`$5BE6`，1 笔)＋`DO_DRAW_SCORE_ENTRY`(`$5C12`，5 笔)，两枚新常量各走【P233a】三方对照（范围表行＋小写标签＋段落头），词集尺只许多一个角色词 `entry`。★`bare` 这一批动得了，动的**不是这 6 笔**而是 `jmp_abs(c, bus, 0x5BDC)`：`$5BDC` 是 listing 自己印了符号的一格（`DrawScore:`＝`JSR $5C12`＋`RTS`），ROM 唯一入边 `$5DE6 JMP $5BDC ; 跳转 DrawScore`（`fire_shell` 最后一笔）⇒ 名字 `DRAW_SCORE_TRAMPOLINE` 的词集差集恰好 `["trampoline"]`（★不是 `entry`：它是跳板，不是例程入口）。
- ★**等式升级（本批最值钱的一条）**：「融合层调用笔数＝ROM `JSR` 笔数」遇到**别的入边**就不成立。`Callee` 改为带 `rom_calls`／`fused_calls`／`tail_note` 三字段，两数各自实测、不许互推，★不相等**必须**给出 `tail_note`（无解释即红）；新证人 `the_draw_score_trampoline_explains_the_fifth_call` 逐字钉「ROM 的 `JMP $5BDC` 恰好一条、在 `$5DE6`、批注含 `DrawScore`」＋「融合层那一笔 `jmp_abs` 之后紧跟的三行恰好是 `jsr_abs(DO_DRAW_SCORE_ENTRY)`／`do_draw_score(c, bus)`／`do_rts`」⇒ 多出来的每一笔都得指得出机器那条入边，而不是把尺子改成实测值。证人模块 5→**6** 条。
- 尺子读数：split **69→63**；bare **216→215**（`BUDGET` 同降，注释里写明这不是折叠、以及为什么只有这一格降得了）；named 现采 **281**（3 枚新常量各计一处 ⇒ 前批 278）；其余五个生产文件两把尺都仍 0。
- 牙六枚（★全部按内容定位＋`grep -c` 预检；`cp -a` 还原后逐文件 `cmp` **6/6 SAME**；收尾 witness 6／ledger 8／equiv 1 全绿）：T1 `5C12→5C13` ⇒ 证人三条红＋等价流红；T2 跳板 `5BDC→5BDF` ⇒ 证人一条红＋等价流红；T3 展开块里删 `jsr_abs` ⇒ 证人两条红＋等价流红；T4 ★文档牙（`**4** places`→白话）⇒ 只证人红；T5 `SPLIT_BUDGET` 63→64 ⇒ 只第二把尺红；**T6 ★防回潮牙** 把一处已命名调用写回 `jsr_push(c, bus, 0x12, 0x5C)` ⇒ ★**等价流照旧全绿**（★第四次实证「命名类改动行为证人看不见」）、第二把尺红、证人两条红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；只钉名字↔标签↔段落头↔入边↔展开形状，不证明真实帧里分数变过；`do_draw_score` 那九条入边各自走到与否未测；★`jsr_to_abs(..., REDUCE_SCORE_ENTRY, 0x5E82)` 的 `ret` 仍是裸四位（本批又添一枚）；余 **63 笔**拆字节调用照旧。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **650→651 passed／39 ignored**（★＋1＝本批新证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 7 个文件（4 个 rust＋3 份文档；★无新证人模块 ⇒ `lib.rs` 一位未动）。

**——P240a 落地（`git log --oneline --grep='P240a'`：★声音一族三枚入口具名＋`explode_gun` 内部三枚**无标签返回落点**上尺——`$6C06 explode_gun`／`$6C31 draw_gun_base`／`$6C5C make_sounds` 走【P233a】三方对照，`$6C0E`/`$6C16`/`$6C30` 走【P236a】「只声称哪一笔调用返回于此」口径 ⇒ 第二把尺 **63→58**／四位尺 **215→212**）**

- 证了什么（命名，**零行为改动**）：三枚 `sound` 族入口各同时被 listing 的**例行范围表行**＋**段落头**＋**小写标签**三处指认，常量名与注册表 doc 各引这三处的词；★「ROM `JSR` 笔数＝融合层调用笔数」在三枚上都成立（1／2／2 对 1／2／2）⇒ 本批三枚都不需要【P239a】那个带条件的 `tail_note`，等式不必再放宽。
- 证了什么（无标签返回点）：`explode_gun` 自己三笔调用的落点全 **无标签**（窗口 `$6C06..$6C30` 只印 `explode_gun:` 与 `ExplodeGun_SkipBaseErase:`）⇒ 名字只声称「哪一笔调用返回于此」，证人逐枚钉四件事（调用点是三字节 `JSR`／操作数＝段落头命名的被调者／`返回点 == 调用点 + 3`／**落点指令逐字** `AD 5B 6C LDA $6C5B`·`A9 01 LDA #$01`·`60 RTS`）＋一条 `!labels.contains_key(addr)` ＋一条**防空转守卫**（同窗口仍须印出那两枚真标签）。★新形状：`$6C30` 就是 `RTS` 本身 ⇒ 返回点尺第一次落在例程**最后一个字节**上，这个名字同时说「穿过它返回」与「六个压栈破片参数在此用完」。
- 尺子读数：split **63→58**；bare **215→212**（★降的是三枚 `jsr_to` 的 `ret` 实参：`0x6C0E`/`0x6C16`/`0x6C30` 原以四位裸址写在调用点）；named 现采 **287**（★6 枚新常量各计一处 ⇒ 前批 281）；其余五个生产文件两把尺都仍 0。★本批 7 处调用点只有 5 处落第二把尺（另两处被调者本已具名／仍拆字节，只换了返回点）。
- 变异测试六枚（★全部按内容定位＋`grep -c` 预检；`cp -a` 还原后逐文件 `cmp` **6/6 SAME**；收尾 witness 9／ledger 8／equiv 1 全绿）：T1 `$6C06→$6C07` 证人三条红＋等价流红；T2 `$6C31→$6C32` 同形；T3 返回点 `$6C16→$6C18` 证人两条红＋等价流红（★落点字节那条断言真在看字节）；T4 ★只改 doc 措辞（`` `$6C13 JSR $6C31 draw_gun_base` ``→散文）⇒ **只证人红、等价流绿**（doc 是被机器读的）；T5 `SPLIT_BUDGET` 58→59 ⇒ 只尺红；**T6 ★防回潮** 把 `jsr_abs(..., MAKE_SOUNDS_ENTRY)` 写回 `jsr_push(..., 0x5C, 0x6C)` ⇒ ★**等价流照旧全绿**（第五次实证命名类改动行为证人看不见）＋尺红＋证人红。
- **本批不证明**：零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；★六道硬门槛一点没动；`make_sounds` 内部的相位推进与逐事件延时表只是被段落头指认，无新落点；`$6C5B`（那枚 once-flag）与 `$4624 redraw_gun` 仍裸；`jsr_to` 的 `ret` 实参仍余 `0x5525`/`0x553E`/`0x562B`/`0x5632`/`0x608C`/`0x60A9`/`0x5E82`。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **651→654 passed／39 ignored**（★＋3 全是本批三条返回点证人）（★＋3＝本批三条新返回点证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 7 个文件（4 个 rust＋3 份文档；★无新证人模块 ⇒ `lib.rs` 一位未动）。

**——P241a 落地（`git log --oneline --grep='P241a'`：★伞兵一族四枚／十笔——`$4BC3 delay_168`／`$4BCB draw_para_no_chute`／`$4D36 explode_para` 三方对照，`$4BE0` 是同一条例程的**第二个入口**、listing 只给合成标签 `L_4BE0:` ⇒ 词集尺跑不动，改用四条机器事实＋本 crate 自己的旧名字背书 ⇒ 第二把尺 **58→48**）**

- 证了什么（命名，**零行为改动**）：三枚有例行表行＋小写标签＋段落头的入口各走【P233a】三方对照，「融合层调用笔数＝ROM `JSR` 笔数」三枚全等（2／3／3）⇒ `tail_note` 全空。
- ★证了什么（**同一例程的第二入口**，本批最值钱的一条）：`$4BE0` 与 `$4BCB` 是 `draw_para_no_chute` 的两条入口（body 先四次 `INX`、掩码 `EOR #$08`；chute 跳过 `INX`、掩码 `EOR #$1C`），listing 只给它合成标签 `L_4BE0:` ⇒ 词集尺不适用。证人改问：① 两条入口按同一寻址加载**同一张** `hires_addr_hi` 表；② 首掩码不同＝「同一精灵的不同部位」的机器形状；③ ★表把整条例程记作 `$4BCB`–`$4C32` ⇒ `$4BE0` 不起始任何行（不许假装它是例程起点）；④ ROM `JSR` 恰两笔（擦的一遍 `$4B8E`／画的一遍 `$4BAB`）；⑤ 融合层两个返回点早已叫 `PARA_ERASE_CHUTE_RETURN`/`PARA_DRAW_CHUTE_RETURN` ⇒ `CHUTE` 这个词由 crate 自己的旧证据背书。证人开头 `assert_eq!(DRAW_PARA_CHUTE_ENTRY, 0x4BE0)`、结尾把「合成标签＝`L_`＋地址」钉成形状。
- 尺子读数：split **58→48**（10 笔全在此尺）；bare **212 不动**（★本批无「被调者拆字节＋返回点裸四位」的双裸行 ⇒ 只降一本账）；named 现采 **291**（★4 枚新常量各计一处 ⇒ 前批 287）；其余五个生产文件两把尺仍 0。
- ★**牙自己翻车一次**：文档牙第一跑**假绿**——`sed` needle 命中的是文件上方的**块注释**，而 `doc_of` 只读常量正上方的 `///` ⇒ 改错地方。判据：**文档牙必须打在 `doc_of` 读得到的那段**（块注释／模块头／同族另一枚常量的 doc 都不算）。其余五枚（T1/T2 入口移位＝证人 3 红＋等价流红；T3 第二入口移位＝证人 1 红＋等价流红；T5 `SPLIT_BUDGET` 48→49＝只尺红；T6 防回潮写回 `jsr_push(..., 0xC3, 0x4B)`＝★等价流照旧全绿＋尺红＋证人 2 红）全咬住；6/6 还原 `cmp` SAME，收尾 10 证人／8 尺／1 等价全绿。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；`$4C32 draw_para_body` 仍裸（★有表行＋标签＋段落头，且在四位尺上 ⇒ 命名它会真降 bare）；`#$08`/`#$1C` 说了「不同部位」，但画的是哪几行像素仍要页面侧证据。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **654→655 passed／39 ignored**（★＋1＝第二入口那条证人）（★＋1＝第二入口证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 7 个文件（4 个 rust＋3 份文档；★无新证人模块 ⇒ `lib.rs` 一位未动）。


**——P242a 落地（`git log --oneline --grep='P242a'`：★两枚入口、各降一本尺——`$4624 redraw_gun`＝本台账第一条**双裸行**的兑现（返回点已在【P240a】具名，本批补被调者）⇒ split **48→46**；`$4C32 draw_para_body`＝★ROM 唯一入边是 `$4BDD JMP`、全程无 `JSR` ⇒ 结构上不存在返回点 ⇒ bare **212→211**）**

- 证了什么（命名，**零行为改动**）：`$4624` 走【P233a】三方对照，ROM `JSR` 2 笔（`$4159`／``$6C0B`）＝融合层 2 笔 ⇒ `tail_note` 空；★它的返回点上一批已具名，所以这笔调用从前是「被调者拆字节＋返回点已具名」＝只坐在第二把尺上，本批收完那一半。
- ★证了什么（唯一入边是尾跳转）：`$4C32` 标签／表行／段落头齐全（词集尺照跑，`extra == ["entry"]`），但【P238a】的 `JSR` 尺对它无从开口——listing 到达它的行**总共一条**：`$4BDD JMP $4C32 ; 跳转 draw_para_body`（`draw_para_no_chute` 的最后一笔）。证人钉三条：`mentions[$4C32]` **恰一条且操作码 `JMP`**（多出任何一行即红：它改变这个名字被允许声称什么）／融合层恰一笔 `jmp_abs`／★那一笔必须坐在 `body_of(fn draw_para_no_chute)` 的**最后一行**（坐中间就不是尾跳转）。★顺带合上一条旧分裂：融合层早有 `fn draw_para_body`，但跳转与调度键各写 `0x4C32`／`0x4c32`，本批之后两边共用一个名字。
- 改基线的 1 条前批证人（非行为回退）：【P240a】给 `EXPLODE_GUN_REDRAW_RETURN` 记的 `needle` 随调用文本一起搬（`jsr_to(0x24,0x46,NAME)` → `jsr_to_abs(REDRAW_GUN_ENTRY, NAME)`），照【P239a】先例。
- 尺子读数：bare **212→211**／split **48→46**／named 现采 **293**（2 枚新常量各计一处）；其余五个生产文件两把尺仍 0。★两枚各只动一本尺＝【P241a】判据的反面：先看它裸在哪本上，别默认命名同时降两本。
- 变异测试六枚（★全部按内容定位＋`grep -c` 预检；6/6 还原 `cmp` SAME；收尾 11 证人／8 尺／1 等价全绿）：T1 `4624→4625` 证人 3 红＋等价流红；T2 `4C32→4C33` 证人 1 红＋等价流红；T3 ★文档牙只改常量 doc 那一行 ⇒ **只证人红、等价流绿**（★靶先经 `grep -c` 证明落在 `doc_of` 读得到的位置——同文件另一枚常量的 doc 也写着 `JMP $4C32`，`doc_of` 读不到它）；T4 `BUDGET` 211→212 只四位尺红；T5 `SPLIT` 46→47 只第二把尺红；**T6 ★四位尺上的防回潮牙**（`jmp_abs` 写回 `0x4C32`）⇒ ★等价流照旧全绿（第七次实证）＋四位尺红＋证人红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；名字只说「这笔尾跳转进的是哪一个已建模的块」，不证明 `$4C32..$4CE6` 那遍画在哪几行像素上；★下一步最大的一格已量出：**44 枚 pc 调度键里 12 枚早已有常量**（`$4624`/`$4BC3`/`$4BCB`/`$4C32`/`$4D36`/`$510E`/`$5BB8`/`$5BE6`/`$5C12`/`$6C06`/`$6C31`/`$6C5C`）⇒ 换成名字可把 bare **211→199**，不需新增任何常量。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **656 passed／39 ignored（前批 655）**（★＋1＝尾跳转那条证人）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 7 个文件（4 个 rust＋3 份文档；★无新证人模块 ⇒ `lib.rs` 一位未动）。


**——P243a 落地（`git log --oneline --grep='P243a'`：★一枚新常量都不起，四位尺 211→199（−12，该尺开工以来单批最多）；本批真正证的是**尺子的口径决定「谁不存在」**——`named` 只数写在 `const`/`static` 行上的地址，`match` 臂从来不是其中一格，于是 12 枚 pc 调度键在 `bare` 上静静躺了 12 批）**

- 证了什么（命名，**零行为改动**）：12 枚调度键（`$4624`/`$4BC3`/`$4BCB`/`$4C32`/`$4D36`/`$510E`/`$5BB8`/`$5BE6`/`$5C12`/`$6C06`/`$6C31`/`$6C5C`）换成各批早已存在的 `ram_map` 常量，每枚问三件机器写下的事：listing 印在**常量所指地址**上方的标签＝臂上那个 callee 词／例行范围表有一行以该地址起始且例行格同词／臂坐在 `pub fn dispatch` 体内逐字恰一笔且融合层真定义了那条 `fn`。★十二枚三方齐全 ⇒ 不需要【P236a】的弱口径，也不需要【P241a】的合成标签口径。
- ★证了什么（口径）：`named` 现采换名前后**都是 293**、`bare` 掉 12 ⇒ 调度键一直属 `bare`。★「地址住在已建模函数体内」曾被当成「账本会盯着」，而那把尺盯的是 callee：键既不在 `const` 行、又不是调用 ⇒ 一类 12 处没人数过。
- ★改基线的 2 条前批证人＋1 个共享口径（非行为回退）：调度键说的地址与调用同一枚，但**不是机器发出的那笔调用** ⇒ 共享 helper 加 `fused_calls()`（`fused_uses()` 去掉 `NAME => routine(c, bus),` 那些臂），【P238a】的「调用笔数＝ROM `JSR` 笔数」与【P242a】的尾跳转换读它；★先改口径再改名，否则「ROM 7 笔」会被对成「融合层 8 笔」，而抬预算＝把机器事实改写成源码巧合。★代价当场量出：摘掉臂之后，把某支臂的 callee 换成兄弟例程，那两条前批证人照旧全绿 ⇒ 新证人正是补这条缝。
- 尺子读数：bare **211→199**（−12＝单批最多）／split **46 不动**（本批未碰拆字节被调者）／named **仍 293**（调度键不在那本账上）；其余五个生产文件两把尺仍 0。防空转读数写死：仍裸 **32**／总臂 **50**／前批已具名 **6**（逐名列出而非只给总数）。
- 变异测试六枚（全部按内容定位＋`grep -c` 预检；6/6 还原 `cmp` SAME；收尾 5 新证人／66 naming／8 尺／1 等价全绿）：T1 `510E→510F` 本批证人 3 红＋callee 证人红＋等价红；T2 臂写回 `0x510e` ⇒ 证人红＋尺红＋naming 3 红＋★等价绿（第八次实证）；T3 只改常量自己 doc 的地址 ⇒ 只证人 1 红、等价绿；T4 `BUDGET` 199→200 只尺红；T5 防空转计数 32→33 只本批证人红（尺绿等价绿）；T6 ★臂改绑兄弟 callee ⇒ 本批证人红＋等价红＋★前批 callee 证人照旧全绿（旧证人看不见、新证人看得见＝加 `fused_calls()` 换来的缺口）。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；只说「pc 等于这枚入口时进哪条例程」，不证明真实帧里哪一帧以那个 pc 走到过这支臂；★仍余 **32** 枚调度键是四位数字，它们各自有没有 listing 标签／表行还没逐枚问过（下一批先问再决定起不起新常量）。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **661 passed／39 ignored（前批 656）**（★＋5＝新证人模块）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 8 个文件（5 个 rust 源＋1 份新证人＋`lib.rs` 一行 mod＋2 份文档；★本批动了 `lib.rs` ⇒ 新 mod 与自己那条 `#[cfg(test)]` 一起插，【P237a】那条事故口径）。

**——P244a 落地（`git log --oneline --grep='P244a'`：★一条调用换两名——`update_shells` 三笔 `test_*_shot` 把被调者与返回落点同时具名 ⇒ bare **199→193**／split **46→43**；★named **293→299**＝六枚新 `const` 各计一处，是【P243a】那条「named 只数 `const` 行」口径的正证），零行为改动**

- 证了什么（命名，**零行为改动**）：`$6018 test_para_shot`／`$5FCF test_bomb_shot`／`$688A test_flier_shot` 三枚被调者三方齐全（listing 标签＋例行范围表行＋段落头＋`**1** place`）⇒ 走【P233a】；★另三枚 `$5F7D`/`$5F82`/`$5F91` 是这三笔调用自己的**无标签返回落点** ⇒ 只能按【P236a】/【P240a】声称「哪一笔调用返回于此」，落点字节 `90 3C`/`90 37`/`90 28` 逐字钉住，三条共用同一个 `BCC $5FBB`。
- ★证了什么（两把尺各看见一半）：这三笔此前写成 `jsr_to(c, bus, 0x18, 0x60, 0x5F7D)`＝同一枚被调者**三处写法**（臂＝bare／两个操作数字节＝split／四位落点＝bare）。换名 ⇒ 三笔调用 split −3 且 bare −3，三枚臂 bare 再 −3 ⇒ **bare −6／split −3 一次到手**。【P243a】是「一把尺完全看不见」，本批是「两把尺各看得见一半」——只盯一把尺改就会永远漏掉另一半。
- ★证人：`CALLEES` 11→14、`RETURNS` 3→6、`KEYS` 12→15、★`KEYS_STILL_FOUR_DIGITS` 32→29；★一条证人改名成 `each_label_less_return_point_sits_where_the_jsr_leaves_it`（原名只提 `explode_gun`，已落后于事实）；★新增防空转守卫 `the_update_shells_window_still_prints_its_labels`（窗口 `$5F60..=$5FBB` 须仍印 `UpdateShells_NoColl`/`UpdateShells_DisableShell`，否则「落点无标签」会在换 listing 夹具后变成空话）；★needle 比对去空白＋`,)`→`)`（rustfmt 折行留尾逗号），理由写进证人：这些名字全 crate 只用一次 ⇒ 归一化不可能造出假匹配。
- 尺子读数：bare **199→193**／split **46→43**／named 现采 **299**；其余五个生产文件两把尺仍 0；★现采第二把尺 **43 笔／30 枚**（`$5402`×4／`$7155`×3／`$423F`×3／另 6 枚各 2／余 21 枚各 1）。
- 变异测试七枚（T1–T6＋★补做的 T3b；按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 keys 5／callee 12／尺 8／等价 1 全绿）：T1 入口改一格 ⇒ 键证人 3 红＋callee 3 红＋★等价红；T2 callee 写回两字节 ⇒ callee 3 红＋尺红＋★等价绿；T3 文档牙（★靶宽：落在该常量之前的 8 处 doc）2 证人红；T4/T5 两本预算各抬 1 ⇒ 各自只尺红；T6 键写回 `0x6018 =>` ⇒ 键证人 3 红＋尺红＋★等价绿（第九次实证命名类改动行为证人看不见）；★T3b 重打靶（只改该常量自己 doc 那一行）⇒ **只 callee 证人 1 红、keys 绿、等价绿**。★T3b 第一版差点交假绿：脚本把 `t[:at].split('\n')` 的尾随元素当缩进丢掉 ⇒ 文件粘成一行编译不过、三条测试一起 `could not compile`（被 `grep '^test result:'` 吞），回滚后全绿看着像"牙没咬住"其实是"牙没打上"；★已加 preflight 打印命中数与 doc 行数，对不上就 assert 停手——文档牙改不动＝打不上＝必须留痕。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★三枚返回点的身份**只来自反汇编**，只声称「这笔 `JSR` 返回于此」；★不证明真实帧里这三笔探测命中过什么；★账上仍余 29 枚调度键／43 笔拆字节被调者／**18** 笔裸 `ret`（★被调者已具名 7 笔＋两侧都裸 11 笔）。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **662 passed／39 ignored（前批 661）**（★＋1＝新防空转守卫）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条 `domain_standalone_replay_tests.rs:443:5`。★改动 8 个文件；★本批未动 `lib.rs`（没有新模块）。

**——P245a 落地（`git log --oneline --grep='P245a'`：★【P244a】分出的两类债收掉「便宜的那一类」——7 笔「callee 早已具名、只差落点」的裸 `ret` 具名 ⇒ bare **193→186**／★split **43 一分不动**；named **299→306**），零行为改动**

- 证了什么（命名，**零行为改动**）：`$5525`/`$553E`（`test_shrp_hit_para` 的两笔调用）／`$562B`/`$5632`（`test_shrp_hit_flier`）／`$5E82`（`fire_shell` 扣分那笔）／`$608C`/`$60A9`（`test_para_shot`）七枚落点各起一枚 `…_RETURN` 常量，七处 listing **全不印标签** ⇒ 走【P236a】/【P240a】的「只声称哪一笔调用返回于此」口径，落点指令逐字钉住（`A9 00`／`A6 85`／`A9 05`／`A6 85`／`60 RTS`／`A6 82`／`A6 83`）。★`$5E82` 落在 `fire_shell` 自己最后一条 `RTS` 上（`$5E83` 起是数据）⇒ 这一枚的名字额外声称「控制权交回、不继续往下」。
- ★证了什么（两本账的补集形状）：这一族的被调者在前几批就已具名，账上只剩落点 ⇒ **bare 每笔降一格、split 一分不动**（43 笔／30 枚一个没动）。【P244a】是「两把尺各看见一半」，本批是「一把尺看得见全部、另一把尺不管这一类」；★两批合起来才把 `jsr_to` 这一族的账本形状说完整，任何一批单看都像漏了另一半。
- ★证人：`RETURNS` **6→13**（三＋三＋七）；★新增 `the_p245a_windows_still_print_their_labels`（六个 listing 窗口各须仍印两个标签，否则「落点无标签」会在换夹具后变成关于这个读者的空话）；★落点断言的消息改写——跨六条例程后落点字节不再唯一（`$553E`/`$5632` 同为 `LDX $85`），「哪一笔调用返回于此」由 `call_site` 说，不是由字节说。
- 尺子读数：bare **193→186**／split **43 不动**／named 现采 **306**；其余五个生产文件两把尺仍 0。
- 变异测试四枚（按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 callee 13／尺 8／等价 1 全绿）：T1 常量值改一格 ⇒ 返回点证人红＋出处证人红＋★等价红；T2 写回裸字面量 ⇒ 出处证人红＋尺红＋★等价绿（第十次实证命名类改动行为证人看不见）；T3 精准文档牙（只改该常量自己 doc，preflight 打印命中＝1／doc 行＝6）⇒ 只出处证人 1 条红；T4 `BUDGET` 186→187 ⇒ 只尺红。★**T1 的尺子读数是绿的，与本批开工前写下的预期不符**：四位尺只数生产文件里的字面量，`ram_map` 的 `const` 行算 `named` 不算 `bare` ⇒ 「地址算术错了」这一类由返回点证人＋等价流负责，不由尺子负责（口径已写进 HANDOFF 队首判据）。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★七枚落点身份只来自反汇编，不证明真实帧里这些探测命中过什么；★账上仍余 **11** 笔两侧都裸的 `jsr_to`／**43** 笔拆字节被调者／**29** 枚四位调度键。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **663 passed／39 ignored（前批 662）**（★＋1＝新防空转守卫）／`cargo check -p sabotage-domain -p sabotage-semantic --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 **7** 个文件（4 个 rust 源＋2 份台账＋1 份评估文档）；★本批未动 `lib.rs`（没有新模块）。

**——P246a 落地（`git log --oneline --grep='P246a'`：★【P244a】立的「一条调用换两名」在破片一族兑现——4 笔「两侧都裸」的 `jsr_to` 同时具名 ⇒ bare **186→179**／split **43→39**，再加 3 枚白捡调度键；named **306→313**），零行为改动**

- 证了什么（命名，**零行为改动**）：`update_shrapnel` 里四笔 `jsr_to(c, bus, 0xLO, 0xHI, 0xRETT)` 换成 `jsr_to_abs(被调者, 落点)`——`$5310`/`$5370`→同一条 `draw_shrap_frag`（`$5420`，★一遍擦一遍画）、`$5358`→`test_shrp_hit_para`（`$5491`）、`$535D`→`test_shrp_hit_flier`（`$5552`）；落点 `$5313`（`E6 85 INC $85`＝擦除遍在这里推进破片槽）／`$5373`（`A6 85 LDX $85`）／`$535B`（`90 05 BCC $5362`）／`$5360`（★`90 00 BCC $5362`＝**位移 0、原地不跳**，doc 逐字写明）。三枚被调者 listing 三方齐全（标签＋例行范围表行＋段落头）⇒【P233a】；四枚落点无标签 ⇒【P236a】。★顺手白捡三枚裸调度键（`0x5420`/`0x5491`/`0x5552` 正是这三枚被调者）⇒ bare 共降 **7**、split 降 **4**。
- ★证了什么（两本尺第一次在同一笔调用上各降一格，规模化为四笔）：一笔「双裸」调用被两本账**各记一次**（拆字节被调者进第二把尺、裸四位落点进四位尺），一名销两账；【P244a】是三笔的形状、本批把它做成一族。★同一枚地址**三处任职**（被调者／返回落点／pc 键）⇒ 命名一处只销一处的账，改它的**值**会让三处的证人一起红。
- ★证人：`CALLEES` 14→**17**、`RETURNS` 13→**17**、`KEYS` 15→**18**、仍裸键 **29→26**；★新增 `the_p246a_shrapnel_windows_still_print_their_labels`（三个 listing 窗口各须仍印两个 `UpdateShrapnel_*` 标签，否则「落点无标签」变成关于读者的空话）。
- 尺子读数：bare **186→179**／split **43→39**（现采 39 笔／27 枚）／named 现采 **313**；其余五个生产文件两把尺仍 0。
- 变异测试五枚（按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 callee 14／尺 8／等价 1 全绿）：T1 常量值改一格 ⇒ ★callee 证人 2 条＋**调度键证人 2 条**＋等价红、**尺绿**（【P245a】判据①第二次实测）；T2 写回裸操作数 ⇒ 出处证人 2 条＋**两把尺各一条**红、等价绿（第十一次实证命名类改动行为证人看不见）；T3 精准文档牙（preflight 命中＝1／doc 行＝6）⇒ 只出处证人 1 条红；T4 `BUDGET` 179→180 ⇒ 只四位尺红；T5 `SPLIT_BUDGET` 39→40 ⇒ 只第二把尺红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★七枚新名字的身份只来自反汇编，不证明真实帧里破片探测命中过什么；★账上仍余 **7** 笔两侧都裸的 `jsr_to`／**39** 笔拆字节被调者／**26** 枚四位调度键。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **664 passed／39 ignored（前批 663）**（★＋1＝新防空转守卫）／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 **8** 个文件（5 个 rust 源＋2 份台账＋1 份评估文档）；★本批未动 `lib.rs`（没有新模块）。

**——P247a 落地（`git log --oneline --grep='P247a'`：★【P246a】的「同一枚地址三处任职」在 flier／bomb 两族兑现——两枚入口各自**同时**又是裸调度键 ⇒ bare **179→175**／split **39→36**；named **313→317**），零行为改动**

- 证了什么（命名，**零行为改动**）：`erase_draw_flier`(`$6368`，flier 一族每帧每枚飞艇的擦除＋绘制) 与 `bomb_shot_fx`(`$6B1D`，★炸弹自己的死法：破片＋声音 `$06`＋尾跳 `JMP $5BB8 increase_score` 付分，因此它从不跑自己的 `RTS`) 两枚入口具名；两笔调用 `jsr_to(c, bus, 0xLO, 0xHI, 0xRETT)` 换成 `jsr_to_abs(被调者, 落点)`，落点 `$6304`（`A6 7D LDX $7D`＝返回到的第一格就在重载槽下标）／`$6B0C`（`4C 18 6B JMP $6B18`＝被弹壳打中的炸弹走出口，不走下一枚边）；★`test_bomb_shot` 里另一笔 `jsr_push(c, bus, 0x1D, 0x6B)` 一并换成 `jsr_abs(c, bus, BOMB_SHOT_FX_ENTRY)`；★两枚裸调度键（`0x6368 =>`／`0x6b1d =>`）换成同名。两枚入口 listing 三方齐全（标签＋例行范围表行＋段落头）⇒【P233a】；两枚落点无标签 ⇒【P236a】。
- ★证了什么（形状）：① ★**一枚名字可以在第二把尺上降两格**——`bomb_shot_fx` 的 ROM `JSR` 本就是两笔（`$6013`/`$6B09`），融合层调用笔数必须跟着是 2 ⇒ split 一次降 3（flier 1＋bomb 2）而 `tail_note` 仍空；② ★**例程自己的回边不算第二个调用者**——`erase_draw_flier` 尾巴 `$6414 JMP $636A` 进本例程中段，`rom_calls` 只数 `JSR` 行（＝1）⇒【P239a】那条带条件等式被证的另一侧（**没有**多余一笔）；③ ★同一枚地址**三处任职**（被调者／返回落点／pc 键）成批出现两枚。
- ★证人：`CALLEES` 17→**19**、`RETURNS` 17→**19**、`KEYS` 18→**20**、仍裸键 **26→24**；★新增 `the_p247a_flier_and_bomb_windows_still_print_their_labels`（两个 listing 窗口各须仍印两个标签，否则「落点无标签」变成关于读者的空话）；★修一处过期口径（keys 模块头注「All fifteen addresses…」改成随表长，anti-idle 报错文案改随数组长度）。
- 尺子读数：bare **179→175**／split **39→36**（现采 36 笔／25 枚）／named 现采 **317**；其余五个生产文件两把尺仍 0。
- 变异测试五枚（按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 callee 15／尺 8 全绿）：T1 常量值改一格 ⇒ ★callee 证人 2 条＋**调度键证人 2 条**＋等价红、**两把尺全绿**（【P245a】判据①**第三次**实测）；T2 写回裸操作数 ⇒ 出处证人 2 条＋**两把尺各一条**红、等价绿（第十二次实证命名类改动行为证人看不见）；T3 精准文档牙（preflight 命中＝1／doc 行＝6）⇒ 只 doc 证人 1 条红；T4 `BUDGET` 175→176 ⇒ 只四位尺红；T5 `SPLIT_BUDGET` 36→37 ⇒ 只第二把尺红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★四枚新名字的身份只来自反汇编，不证明真实帧里炸弹被弹壳打过；★账上仍余 **5** 笔两侧都裸的 `jsr_to`／**36** 笔拆字节被调者／**24** 枚四位调度键。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **665 passed／39 ignored（前批 664）**（★＋1＝新防空转守卫）／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 **8** 个文件（5 个 rust 源＋2 份台账＋1 份评估文档）；★本批未动 `lib.rs`（没有新模块）。

**——P248a 落地（`git log --oneline --grep='P248a'`：★两枚「例行范围表从未开行」的入口第一次进两把尺——`$5402 GetShrapnelBitmap`（破片精灵图共享搬运工，四笔调用跨三条例行）＋`$5460`（`draw_shrap_frag` 的 gate 第二入口，答案走 carry）＋5 枚无标签落点 ⇒ bare **175→170**／split **36→31**／named **317→324**；★两把尺各降五格而 `CALLEES` 一位不加、调度键一格不动），零行为改动**

- 证了什么（命名，**零行为改动**）：`$5402`（★`GetShrapnelBitmap`：`LDA $86` 取参→`shrapnel_addrs $5658,X` 装 `($80,$81)`→`shrapnel_offsets $5651,X`→拷 **10 字节**进精灵缓冲 `$76..$7F`，正是 `draw_shrap_frag` 在 `$5447 LDA $76,X` 读回的那块）与 `$5460`（★`draw_shrap_frag` 的 **gate 入口**：同一条十字节走查、同一枚 `CPX #$0A` 边界，但只 `AND #$7F`/`AND ($80),Y`/`BNE $548F` **问页**而不写页，★回答走 carry）两枚入口具名；5 枚无标签落点具名（`$5302` 擦除遍／`$5341` 绘制遍／`$534D` ★落点值本身就是答案（`B0 13 BCS $5362` 读 carry）／`$5550`、`$5644` 两条命中尾的 `18 CLC`+`60 RTS`）；5 笔 `jsr_to(c, bus, 0xLO, 0xHI, 0xRETT)` 换成 `jsr_to_abs(入口名, 落点名)`。★两枚入口 listing 都只给合成标签 `L_5402:`/`L_5460:`、都没有例行范围表行、`$5402` 连段落头都没有 ⇒ 【P233a】三方对照与【P240a】通用落点尺**都跑不动**，走【P241a】式 role 证人。
- ★证了什么（形状）：① ★**「表没开行」决定了哪把尺有权说话**——`CALLEES` 硬要求表行以该地址开头、通用 `RETURNS` 额外要求被调者有段落头，两条都不满足 ⇒ 本批降五格却**不给 `CALLEES` 加一位**，也没有为了「进账」伪造表行；② ★**一笔 helper 跨三条例行**＝共享 helper（【P241a】的第二入口形状的反面），融合层调用笔数＝listing `JSR` 行＝**4**；③ ★**同一批出现两枚同形落点**（`$5302`/`$5341` 都是 `A6 85 LDX $85`）⇒ 只能靠调用点分辨；④ ★**差一格的标签**：`$5401` 带真标签 `UpdateShrapnel_Return`、`$5402` 只有合成标签，而 helper **内部**反倒有真标签 `UpdateShrapnel_Loop_5417`。
- ★证人：新增 `HELPER_RETURNS: [ReturnPoint; 5]` 并让出处尺 `chain` 上它（★通用 `RETURNS` 仍 **19**）；★新 4 条证人＝全尺版（五枚各问六件事＋owning 例行段落头仍印）＋`$5402` role 七事实＋`$5460` role 六事实（含 ★carry 契约两端与落点消费者）＋四个 listing 窗口的防空转守卫；semantic `--lib` 665→**669**。★顺带修一处 ram_map 文案错（`STA $86` 在调用点前两格，非前三格）。
- 尺子读数：bare **175→170**／split **36→31**（现采 31 笔／23 枚）／named 现采 **324**；★`KEYS` 20／仍裸 **24** 一格未动。
- 变异测试五枚（按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 callee／尺全绿）：T1 入口常量值改一格 ⇒ ★role 证人 1 条＋等价红、**keys 绿**（★与【P247a】T1 相反＝那枚入口同时是调度键、这枚不是 ⇒ 「几处任职」决定改值时红几条，判据①的对照面第一次实测）＋两把尺全绿；T2 写回裸操作数 ⇒ 出处证人 **3** 条＋**两把尺各一条**红、等价绿（第十三次实证命名类改动行为证人看不见）；T3 精准文档牙（preflight 命中＝1／doc 行＝18）⇒ 只 doc 证人 1 条红；T4 `BUDGET` 170→171 ⇒ 只四位尺红；T5 `SPLIT_BUDGET` 31→32 ⇒ 只第二把尺红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★两枚入口与五枚落点的身份只来自反汇编，★尤其不证明 gate 的 carry 在真实帧里真的关过碰撞尾（那是排除法的账）、不证明 `$5402` 搬来的十字节真被画到过页面上；★账上仍余 **31** 笔拆字节被调者／**24** 枚四位调度键。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **669 passed／39 ignored（前批 665）**／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 **7** 个文件（★只 4 个 rust 源：`ram_map`／`semantic_routines`／`hex_ledger_tests`／`domain_jsr_callee_naming_tests`——★本批**未动** `domain_dispatch_key_naming_tests`，因为两枚入口都不是调度键＋2 份台账＋1 份评估文档）；★未动 `lib.rs`。

**——P249a 落地（`git log --oneline --grep='P249a'`：★一批**四枚入口全部同时是裸调度键**——`$423F check_button`（三笔调用＝帧体一笔＋`late_entry` 两笔）／`$5A6B draw_walking_para`／`$6A87 draw_bomb`／`$6B2F add_bomb_shrapnel`（★`bomb_shot_fx` 的被调者⇒炸弹死法一族闭合）＋行走伞兵两枚无标签落点 ⇒ bare **170→162**／split **31→22**／named **324→330**；★`KEYS` 20→24、仍裸 24→**20**＝该账开账以来首次下推），零行为改动**

- 证了什么（命名，**零行为改动**）：四枚「两处任职」入口具名（★三方齐全 ⇒ 走【P233a】三方对照与**通用** `CALLEES` 尺，与【P248a】那种「表没开行、只能 role 证人」正相反；★四枚都无尾跳入边 ⇒ `tail_note` 全空、ROM `JSR` 笔数 **3／2／2／2** 就是融合层调用笔数）；★两枚落点具名（`$59FC`←`$59F9` 落 `AC 26 5B LDY $5B26`＝**画腿一返回就查水平步数**、`$5A6A`←`$5A67` 落 `60 RTS`＝★`check_sabotage` 自己的收口）；9 笔 `jsr_push/jsr_to` 的字节操作数换成 `jsr_abs`/`jsr_to_abs`，4 枚 `match c.pc` 裸臂换成常量。
- ★证了什么（形状）：① ★**「两处任职」＝降 8＋降 9 只起 6 个名字**（【P247a】三处任职的补集：本批无一枚带落点任职）⇒ 改值同时打红 callee 证人与 keys 证人（T1 实测 5 条红），与【P248a】「两处都不任职 ⇒ keys 绿」成对；② ★**落点可以是所在例程自己的 `RTS`**（`$5A67` 是 `check_sabotage` 最后一格）⇒ 标签 `CheckSabotage_DoDraw` 印在**调用**上方、落点无标签，通用尺那问「落点处无标签」恰好成立，★doc 必须写清标签在哪一格；③ ★**同一枚字节的两种裸写法分开进账**：`run_to` 与 `if c.pc !=` 各算一格 ⇒ 折进 `jsr_to_abs` 一次销两格（★按「一枚落点＝一格」预判会低估收益）；④ ★**两枚落点相隔 5 格同处一列** ⇒ 只能由 `call_site` 分辨。
- ★证人：**未新增证人**（`naming` 仍 **74** 条＝没顺手改行为的凭证）；只把三本账推进——`CALLEES` 19→**23**／`RETURNS` 19→**21**（两枚落点走通用尺，含被调者段落头那一问）／`KEYS` 20→**24**＋`KEYS_STILL_FOUR_DIGITS` **24→20**；★`HELPER_RETURNS` 仍 **5**（新落点的被调者有段落头，不必另立 role 尺）。
- 尺子读数：bare **170→162**／split **31→22**（现采 22 笔／19 枚：`$7155`×3／`$719A`×2／余 17 枚各 1）／named 现采 **330**；★`KEYS` 24／仍裸 20（★其中 **17** 枚同时是拆字节被调者＝下一批最便宜的矿）。
- 变异测试五枚（按内容定位＋预检，还原逐文件 `cmp` 全 SAME；收尾 callee／尺全绿）：T1 入口值改一格 ⇒ ★callee 3 条＋★keys 2 条＋等价红、两把尺**全绿**；T2 写回裸形 ⇒ ★两把尺各一条（bare 164>162、split 23>22）＋三条证人红、等价绿（第十四次实证命名类改动行为证人看不见）；T3 精准文档牙（preflight 命中＝1／doc 行＝8）⇒ 只 doc 证人 1 条红；T4 `BUDGET` 162→163 ⇒ 只四位尺红；T5 `SPLIT_BUDGET` 22→23 ⇒ 只第二把尺红。
- **本批不证明**：★零行为改动、页面残差一分未减 ⇒ 完成度不变（仍 **≈80%**，【P226b】口径）；六道硬门槛一点没动；★四枚入口与两枚落点的身份只来自反汇编，★尤其不证明 `check_button` 的防抖真在真实帧里挡过第二次开枪、不证明行走伞兵的画遍真把像素画到过页面上、不证明 `$5A6A` 那条 `RTS` 真穿过 `draw_walking_para` 回到帧体；★账上仍余 **22** 笔拆字节被调者／**20** 枚四位调度键。
闸门：`sabotage-domain --lib` **479 同数**／`sabotage-semantic --lib` **669 passed／39 ignored（与前批同数＝未增删证人）**／`cargo check --all-targets` 两条目标干净／`cargo fmt --check` 净／clippy 两 crate 内仍只剩既有那一条。★改动 **8** 个文件（★**5** 个 rust 源：`ram_map`／`semantic_routines`／`hex_ledger_tests`／`domain_jsr_callee_naming_tests`／`domain_dispatch_key_naming_tests`＝★两本尺同时推进＋2 份台账＋1 份评估文档）；★未动 `lib.rs`。
