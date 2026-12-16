# HANDOFF — Sabotage (Apple II, 1981) → JS

> **台账分层（P130a 起）**：本文件只保留最近 6 批 + 下面这段现状速览；更早的批次（P130a 分层那天 36 批，此后每滚出一批多一块，当前 84 块）原样归档在
> `implementations/js/games/sabotage_js/HANDOFF-archive.md`（同一套 append-only 规矩，只是搬了地方，没有任何改写）。新批次仍然插在标题行下方、最新在上。要查某一批当初证了什么，先到归档里按 `## P` 头找。
> ★**已知缺口（P173b 盘点，不是本批造成的）**：`P161a`…`P166a` 六批**从来没有** `## P` 台账块——
> 它们的证据只在 `implementations/rust/docs/sabotage-domain-evaluation.md` 的追加段与
> `git log --oneline -- implementations/rust/crates/games/sabotage-*` 的提交正文里（`git show <sha>`）。
> 归档里 P160a 之上直接是 P167a，不是块丢了。要补块得从那些提交正文回抄，别按号猜。

### 现状速览（P173b 重写本段；细节一律以最新批次块与 `implementations/rust/docs/sabotage-domain-evaluation.md` 为准）
- ★★当前主线口径（P169b）：**页面已经在帧内**。`Screen` 有一条 `PageChange` 流（【P167a】），
  整条命 5,281 帧／664,151 笔页面改动**逐笔同序复现**（【P169a】探针），CI 证人跑每 250 帧抽样的 21 帧。
  已修的两处帧内错序都是边界证人看不见的（飞艇逐行擦画交替／枪座底座向下走）。
  ★**帧内的读也已经在帧内，四条读页轴全部接完；★第五条轴不是"读页"而是**发声**（【P174a】）**：一笔读页（或一整遍到达、一串响）带着"本帧已改几笔页面"
  的位置进流——弹壳 `$5F70` 抽样整命 21 帧／813 笔两侧逐笔同位（【P170a】），破片门 `$5460` 同一条命 21 帧／
  67 次活问话同位、且全部答在页面画停之前（【P171a】），★伞兵画腿 `$4C8E` 同一条命 21 帧／8 笔
  同位（【P172a】；总体由全帧探针给出：747 帧画过伞兵／3,128 笔／5,281 帧全部伞位同）。
  ★这条轴与另两条不同：一枚伞兵的一遍画腿交出**四个**逐笔递增的位置（每笔尾 store 前各读一次，
  读时它自己这一遍的头行 store 已计入）——交错本身就是被证的东西，域侧证人把它钉成
  `PARA_CHUTE_MASKS.len()-PARA_PROBE_STORES .. +4`；★炸弹融合遍 `$6A87` 同一条命 f4,900 起每 10
  帧追一帧 ⇒ 39 帧／**37 笔到达**（画遍 19／擦遍 18）同位、且全部在页面画停之前（【P173a】）；
  ★【P174a】把**副作用**放上同一条轴：帧体三条发声支（call A `$4138`／转子 `$6360`／call B `$4280`）折成"串"，
  同一条命 21 帧抽样 ⇒ **51 串／695 笔 `$C030` 读**两侧逐串同格（20/21 帧有声、11 帧三段齐全），其中
  ★**42 串落在本帧页面画停之前**（余 9 串在帧尾，那几帧 `$4280` 之后无人再写页，两侧同格）／★11 帧同时有发声与
  活的破片闸调用、**0 帧**有响落在首次 `$5460` 之后。⇒ 这条轴已经不只描述"画"，也开始描述帧里的副作用。
  ★抓点教训三条：门的时刻在 `$534A JSR $5460`
  而非返回地址 `$534D`（【P171a】）；伞兵的时刻在画腿那四条 `LDA ($76),Y`
  （`$4C98/$4CAE/$4CC4/$4CDA`）而非其后被 `BEQ` 门控的 `jsr $4CE6`（【P91a】：26,016 笔只开两次门）；
  炸弹遍的时刻在 `$6A87 LDA #$04` 而非两个 `jsr` 的返回地址 `$69F7`／`$6A12`（【P173a】）。
  ★**取样尺子要按轴选**（【P173a】自纠）：seed 0 的首枚活炸弹记录在 f4,922、弹段只占这条命最后
  360 帧 ⇒ "每 250 帧抽一帧"在这条轴上数到 **0 笔**，改用 `p169_ride_tracing_frames_from` 开窗密采。
  ★【P175a】**输入这一侧换了方向**：`$C000` 的选通闩从模拟器的总线搬进会话（`KeyLatch`／`Game::press_key`／
  `Game::tick_from_hand`），"哪一帧按下"第一次是**域自己记得**的事——P77y 那条 138 边界带子改由"手按"驱动两侧，
  138 个边界上两侧 `$C000` 读数逐帧等、整字段＋整页等、仍在第 **137** 帧落回 `$4044`，而 **87 个选通帧／17 次开枪请求**
  由**域的**闩数出；★后果一条：死帧上还被按着的那枚键已被 `$4173` 吃掉选通，板子在 `$4044` 空转、域的 `restart_after_death`
  对同一枚字节回 `StillWaiting`，再按一次才两侧一起离开等待（**杀死你的那枚键不能是重开的那枚键**）。
  ★【P176a】重开那一遍**也不需要读数**了：`Game::restart_from_press` 先读会话自己的闩再走 `restart_after_death`——★取样时刻就是被证的东西（`$4044` 的 `LDA $C000` 跑在 `$404B` 清选通之前，先清再读的变异把同一条证人打成 `StillWaiting`），于是手按 `0x59` 与手打 `0xD9` 开出同一条命（快照逐字段等＋整页 8,192 字节等），而这一按只买这一遍：事后闩剩裸码。
  ★【P177a】board-free 长跑**逐事件等于它自己**：`ride` 与 `cold_open` 里最后一处手写 `$C000` 字节被换成按（`press_key`／`tick_from_hand`／`restart_from_press`＋新构造器 `Game::opening_from_press`），而 P87a–P112a 的**每一个桩一位没动**——"桩没动"就是等价转录的证据；变异（每个静默帧都按一次）立刻把死亡帧打成 `[1188,2099,3031,4275,5004]`，说明这把尺子不钝。★顺带把旧字节在重启后第一帧的含义点名成两条律（`Repress::Yes`＝再递一次＝旧激励；`Repress::No`＝花掉就完）：No 是同一条律下的另一种合法玩家，六命变五命、第三条命 2670→**3289**、`mode` 699→459 ⇒ **每命多发的一发弹壳在这条脚本下值六百多帧**。
  ★【P178a】★最宽的那条差分也换了激励：P142a 那条 **734 边界**的整命（生活 720 帧＋死亡＋两次 parked＋reload tail＋重启帧＋新命 10 帧）键盘半不再吃读数——开局 `opening_from_press`、逐帧 `tick_from_hand`、parked 与重启走 `restart_from_press`；两侧 `$C000` 在 **1,465** 个点位上逐字节对（`LATCH_BYTE_CHECKS` 把它钉成一个数）。为此新增 `SemanticMachine::key_latch_byte()`，并把它与 `device_readings` 的分工写进 doc：**键盘是帧粒度的、计数是 `read_paddle` 调用粒度的**（一帧可能对两 port 各读一次【P137a】），所以拿字节不该付一个编造的 count。
  ★【P179a】按这一侧从此**接管了最大的一处消费者**：`ride_with_laws_seeded`（【P147a】起所有旗舰骑法的同一条缝，最宽 5,283 边界）键盘半改成开局 `opening_from_press_seeded`＋逐帧 `tick_from_hand`，两侧 `$C000` 在**帧前帧后各一次**地比，不变量 `latch_checks == 2 * boundaries - 1` 直接钉在驱动里（旗舰＝**10,565** 次）；★36 条手柄证人引用的每个数字一位没动 ⇒ 换激励是转录，而“位 7 之下 0 与裸码等价”也从一条单元断言变成 5,283 个真实边界上的观察。**仍挂着**：`Game::tick` 的 `keyboard` 入口本身、`restart_from_press` 的 `frame:` 仍带键盘半（开局那一帧的帧体内侧字节仍是 caller 递的）。
  ★【P180a】重启帧的**帧体**也读会话自己的闩了：新增手形门 `Game::restart_from_press_by_hand`／`Game::opening_from_press_by_hand`（帧体键盘半＝`KeyLatch::code()` 裸码，依据是选通被 `$404B`＋`$4173` 花掉两次）；零机器证人把三件事钉在一起——手形门≡字节门递 `0`（整帧指纹等）／手形门那一帧 0 发弹／字节门递仍带选通的 `$D9` 会多发 ≥1 发 ⇒ **位 7 是请求不是装饰**、字节门不是空门。★结果：两条最宽的机器对账（734／5,283 边界）里 `keyboard:` 出现 **0** 次。**仍挂着**：`Game::tick` 的 `keyboard` 入口本身没拆（测试里还有 20 处 `keyboard:` 递字节），帧体那一格喂裸码与喂 `0` 观测不可分辨（不声称证到相等）。
  ★【P181a】**那扇板级读数门本身拆了**：`Game::tick(paddle_count, paddle_buttons)` 成为**唯一**帧门，键盘半只能从会话自己的
  `KeyLatch` 出（`Game::press_key`），旧字节门 `Game::tick(GunInput)` 与【P175a】的手形门 `Game::tick_from_hand` 并成一扇门——
  ★调用者再没有地方写出一帧的 `$C000` 读数。语义侧 70 处 harness 调用随之改形：位 7 之上的读数＝在自己会话的闩上**按一次键**
  （新助手 `domain_tick_frame_tests::tick_on_record`），位 7 之下不按（那是花掉选通之后的裸码）。★两侧证人一位没动：
  `sabotage-domain` 436／`sabotage-semantic --lib` 560−38 与拆门前逐项同数 ⇒ 换形是转录。★两个方向的变异都红（永不 press ⇒
  `flight_probe_tests` 3 红『the fire strobe must wake a shell』；裸码也 press ⇒ `domain_device_ride_tests` 2 红，含
  `one_key_press_strobes_exactly_one_frame`）⇒ “位 7 决定是否 press”这条规则被证人钉住。**仍挂着**：`GunInput::keyboard`
  这个**字段**还在（`turret_input_step`／`RestartInput::keyboard`／`restart_from_press(frame:)` 仍读它）、`device_readings`
  那根形状 assert 未拆、harness 仍自带一个板子闩模型（何时 press 由它决定）。
  ★【P182a】**两侧各自答题**：骑法里策略决定一枚键时**两边都按**（`m.key_down` 给板子、`game.press_key` 给域，
  `latch.issue` 只留作 harness 自己的预测与帧钟），帧体键盘半由**域自己的闩**答；新增逐帧断言
  `ran.keyboard == m.key_latch_byte()`（域的闩 vs 板子的 `$C000`，比【P178a】/【P179a】的边界比对细一阶）。
  ★这条轴当场抓出一条真分歧：帧 1149／1778 域答 `0x20`、板子持 `0x59`——重启那一下 harness 只告诉板子
  和**自己的模型**（【P121a】`settle_after_harness_key`），**从没告诉域**，两块闩跨重启早已存成不同状态（帧体
  一直没发现：位 7 之下的字节什么都不要）。修法＝同一枚 `'Y'` 也在域上按＋重启搬到手形门
  `restart_from_press_by_hand`；变异（去掉那一按）⇒『the domain did not restart with the board：StillWaiting vs
  Restarted』。★开局构造器 `domain_opening`／`domain_opening_seeded` 也搬到手形门 ⇒ 会话的闩从第一帧起歇在
  裸 `0x59`，与板子/模型一致；★全套 598 条证人一位没动 ⇒「帧体不吃位 7 之下的字节」从局部结论升级为跨全套的观察。
  **仍挂着**：`restart_after_death`／`opening_after_keyloop`／`tick_on_record` 还有 54 处调用者（paddle_band 29 处最多）、
  测试里 38 处 `keyboard:` 写死十六进制 ⇒ `GunInput::keyboard` 字段本体仍删不掉。
  ★【P183a】**paddle 语料那 29 处清零**：12 处 `opening_after_keyloop`／5 处本文件的 seeded 字节门 helper／
  2 处 `restart_after_death`／14 处 `tick_on_record` 全搬到手形门（`opening_from_press_by_hand`／
  `opening_from_press_seeded`／`press_key`＋`restart_from_press_by_hand`／`tick(count, buttons)`），
  helper 删除 ⇒ 三扇门按文本计数全 crate **55→26**、本文件 **29→0**，`opening_after_keyloop` 在
  `sabotage-semantic` 里 **0 个调用者**（域内 `lifecycle_tests` 仍拿它做对照，不是死码）；★36 条手柄证人
  与其中每个数字一位没动（560/38＋436 同数）。★顺带一条尺子教训：给开局那一帧的 count 扰动 `+1` **全绿**
  （`read_paddle_value` 先 `>>2`），要用 `+$40` 才撞得动。★复核【P182a】那句"38 处"的口径：`keyboard:`
  字段写入全 crate 55→**36**，其中写死十六进制字面量只有 **10** 处（两者都不是 38）——下一条计数以这两个数为准。
  剩下来的还是那三样：`GunInput::keyboard` **字段本体**（`turret_input_step`／`RestartInput::keyboard` 仍读它、
  ride 仍逐帧造一条 `GunInput` 记录告诉两侧同一个 count）、`device_readings` 那根形状 assert、以及帧内时刻。
  **下一步（按值排序）**：① 【【P174a】已关闭一半】声音已成为这条流上的第二类观察者——"响了几笔、
  响在第几格"两侧同格；★仍挂着的是把 score／RNG 与声音合成**一个**"帧内副作用"视图（同一格里
  "改了哪几笔页／响了几次喇叭／加了几分"要能一起说得出）；
  ② 【【P175a】已关闭一半】账上"甲"——`$C000` 的选通闩已是**会话状态**（`KeyLatch`／`Game::press_key`／`Game::tick_from_hand`），"哪一帧按下"第一次由域自己记得；★【P176a】又关一半：`Game::restart_from_press` 让**重开那一遍**也不再需要读数（前端只说按了哪个键、什么时候按）；★【P178a】再关一半：**最宽的**那条整命差分（734 边界）也不再吃读数了，两侧闩逐字节对 1,465 次；★【P179a】把最大的消费者（5,283 边界那条）也搬到按这一侧了，两侧闩对 10,565 次；★【P180a】已把**重启与开局的帧体**从这扇门挪走，两条最宽对账里 `keyboard:` 归零；★【P181a】**这扇门拆了**——`Game::tick(count, buttons)` 是唯一帧门，字节门与 `tick_from_hand` 一并消失，70 处 harness 改走 `press_key`＋`tick_on_record` 而两侧证人同数；★仍挂着的是这个**字段本体**（`GunInput::keyboard` 仍被 `turret_input_step`／`RestartInput::keyboard`／`restart_from_press(frame:)` 读）、`device_readings` 那根"一帧两个计数"的形状 assert、以及 harness 自己那半个板子闩模型；③ 长程／独立运行验收。
  ★裸地址标准：域生产文件 0 裸点；`sabotage-semantic` 生产裸点预算 `semantic_routines=674`（只许降），
  其余五个生产文件＝0，下限 named ≥ 198（`hex_ledger_tests`）。

- 闸门：`cargo test -p sabotage-domain` **436**；`cargo test -p sabotage-semantic --lib` **560 passed / 38 ignored**（约 130 s，前台跑；`nohup`/`setsid` 起的会被杀）；`cargo fmt -p sabotage-domain -p sabotage-semantic -- --check` 干净。clippy 要**强制重 lint**（先 `touch crates/games/sabotage-{semantic,domain}/src/lib.rs`）并且**按 crate 读**：两个 crate 内合计恰好**一条**（`domain_standalone_replay_tests.rs:349` 的 `frame` used as loop counter，★记录投影必须逐个挂 `#[cfg(test)]` 且**文档在前、属性在后**（【P157a】的 `d8b382f` 把属性落错地方，缺省（非测试）构建编坏，`c421a34` 修回）；P154a 模块注释里以加号开头的续行曾触发两条 `doc_lazy_continuation`，本批已只移换行、不改一个词地消掉）——★P135a 校准：旧台账那"9 类集合"里除这条之外全在 `apple2-machine`/`mos6502-core`（依赖 crate），别当红线；也别用名字过滤的跑法当闸门。★快检：`--lib domain_paddle_band` 现在**三十六条**手柄证人合跑约 **23.3 s**（【P169a】/【P170a】/【P171a】/【P172a】/【P173a】/【P174a】六条抽帧证人各自带一次整程骑法，是这条快检变慢的主因），动到手柄／落位／死带／画面步长／晚入尾巴／`GunInput`（含按钮）／重启先跑它。
- ★闸门口径新增一条（【P157a】那次自纠换来的）：`cargo check -p sabotage-semantic -p sabotage-domain --all-targets` **两条目标都要干净**——缺省构建与测试构建**分开看**；不要只跑 `cargo test --lib`（它只编测试目标），也不要拿 `grep '^warning:'` 过滤后的摘要当闸门（那样 `error[E0425]` 会被滤掉，`d8b382f` 就是这么漏过去的）。
- 最新六层结论（手柄这条轴从“骰子搬不动波次时钟”推到“绘制遍扫描逐槽读完、谁都没被记成凶手”）：P155a **骰子搬不动波次时钟**（第一次在玩家语料系里换第二颗开机骰 `$42E4/$42E5`：四颗词 `$0000/$291B/$8ACE/$FFFF` 全在 **f4,637** 武装 ⇒ 波次时钟是帧首的计数器、【P132a】那笔 4,608＋29 帧零头，骰子搬不动；被骰子搬走的是落弹与下游——第一枚活炸弹 f4,922/列 `$0A` → f5,111/列 `$09` → f4,796/列 `$07` ⇒ P154a 的“首枚炸弹 f4,922”是 seed-0 读数不是律；词 `$291B` 预算地板 3、`$42E0` 一动不动 ⇒ 难度那一步＝律买命＋词买门（P154a 的数字一位未动）；死亡＝最后一次引爆＋99 四颗词都成立，四条命带宽 5,027–5,282），P156a **排除法换成了 pc**（f4,966 关掉融合层逐指令跑完 18,053 步、收在 $40B4：整帧只有一笔写 `bomb[*].status`＝**$6010** 的弹壳命中尾 `TestBombShot_Clash`，写的正是那枚行 137 的 slot 1（`0x03→0x00`，高于触地线 $9B＝155 十八行，detonation 那一遍读不到它）；同一帧 $5FBF 让那枚弹壳自己退役、$69FC 才在帧尾把 `status` 镜像进 `old_status` ⇒ ★弹壳段跑在炸弹段之前，两个字节同帧一起归零、下一帧擦除遍读到 0 直接 `SkipErase` 不留残影——这是 `updates.rs` 那句“`old_status` 留着击杀前的状态”（命中发生在炸弹自己绘制里的那条轨迹）的**补集**，不是推翻；★`defuse_routines` 第一次证到**中途**可切；同帧涨分 **＋$19**＝【P147a】的 `ShellTailKind::Bomb`），P157a **死亡倒计时第一次有 pc**（f5,054 逐指令 20,145 步：全帧只有一笔写 `bomb[*].status`＝**$6A6F** `UpdateBombs_HitGun`（行 156，触地线之下，与 P156a 的行 137 分居两侧＝两种去向各证一次），同帧三笔 **$6A79** 装 0xFF → **$41F9** 重装 0x64 → **$41FC** DEC 成 0x63 ⇒【P151a】那个 99 不再是推算；`old_status` 一笔没动（帧尾镜像跑在可达判据之前）⇒ 与 P156a 合起来才是 `updates.rs` 那句话的完整意思（补集）；引爆不付分 13→13；代价是 `d8b382f` 把缺省构建编坏、`c421a34` 修回），★P158a **引爆的那枚多花一帧才离开页面**（f5,055 边界记录 `[(0,0,0),(1,status=0,old_status=3)]`＝“已经死了但还留在页面上”：活名单空、擦除判据读 `old_status`；整帧恰好两笔（$69FC 0x03→0x00、$41FC 0x63→0x62），无行写、无弹壳写、分数 13→13 ⇒ 被打下来＝1 帧消失、走到炮跟前＝2 帧，差别只在杀掉它那一帧里两笔写的先后），★P159a **四枚退役的名册整个读完，$6B06 一笔没有；而候选 C 被裁决否定**（f4,966 $6010 ＋ f5,054／f5,117／f5,183 全是 $6A6F ⇒ 静态清单五笔里第五笔 $6B06 在真实帧一笔没出现；★可 f5,054 炸弹自己的绘制遍摸到了页面上的墨、`$6ADA` 把接触闩抬到 1【P160a 精确化：`$6ADA` 帧里执行 6 次＝扫描遍数，只有第一次改动字节】、扫描跑了、只是没交人；两条路**分先后**——弹壳段跑在炸弹段之前、`test_bomb_shot` 比的是炸弹旧几何（4 行／2 字节），重叠在弹壳段就被吃掉；★`$0081` 每帧被写两百多笔（f5,054 两枚零页字节合计 329 笔）⇒ "闩起来了"不是证人、pc 才是；★观察集第一次越出记录块：`page[0].contact_gate`／`page[0].contact_latch` 具名；自纠＝`Ride` 那两张名册记的是动手那一帧而非发现那一帧），★P160a **摸到墨那一帧绘制遍扫描逐槽读完——`$6ADA` 执行 6 次＝扫描 6 遍、只有第一次改动字节、48 次访问无一被记成凶手（每槽不是空槽退就是死在行判据），对照帧 f4,966 的 `$6ADA` 执行 0 次**（★把 P159a"恰好一笔"精确化成"改动一次、执行 6 次"；★候选 D 做掉——扫描三条判据的输入进了观察集，答案是每遍每一槽都死在 `$6AE7 CPY $77` 行判据）。★本批零规则改动、残差一分未减、没有 `Game::tick()` 长程差分——前进的只有“谁写的、按什么顺序写”这一层，整体完成度不因此提高。
- 下一条候选（按便宜程度排）：① **难度 1 的世界（门限 entry 1＝120/100 已加载 ⇒ 伞兵／飞机节奏变快）：换词后同一条律能否把难度推到 2、并在难度 1 下再走一次波**——2..5 与 `$40D9` 那句“难度 5 跳过自增”仍没有玩家证人（【P133a】到 5 靠的是递杠杆）；P155a 还量到：词不对时连 1 都到不了，这一步要律与词齐。② **更多颗词**——把 P155a 的“4 颗”变成一条分布，看 5,027–5,282（255 帧）这条带宽稳不稳，顺带问 `$42E4` 是不是唯一熵源。③ 把玩家规则从测试搬进域（最小的 `PlayerPolicy`：读 `DomainSnapshot` 出 `GunInput`），让“玩家”成为前端能跑的东西（前端在写权限之外，接线要口径）。④ 【已由 P155a 关闭】旧条目“同一批整命语料换第二粒种子”——关掉的半句：玩家带子的整命语料不再只有 seed 0（默认证人词 `$291B`＋四词探针 `p155_probe_seed_axis`，四条命带宽 5,027–5,282）；仍挂着的半句：4 颗词不是分布、`$42E4` 是否唯一熵源未证、难度 ≥2 仍无玩家证人——这三条挂到①②去续。⑤ 【已由 P154a 关闭】旧条目“给瞄准律加躲炸弹这一层、看难度 `$42E0` 能不能被玩家摸到”——难度被玩家自己摸到了（f5,133 到 1）；而“躲”做不成：引爆的门只读行地板与 `$81` 页接触标志，没有列、没有与炮的距离（只覆盖本台账读过的代码），于是律改成把炸弹打下来（`shoot_the_bombs_first`），死仍＝最后一次引爆＋99；“滞后没治好”这半句仍挂着（最差角差反而 34→52，每帧 4 格的天花板），挂在①这条路上顺路做。⑥ ★ **按用户常令清点并语义化 Rust 里的裸十六进制地址**——用户定的验收标准之一：域里不该有直接十六进制地址／魔数，改用有语义的具名常量与函数。⑦ 画面步长的逐格扫描（P146a 只量了顶 `$34`/`$33` 与底 `$04`/`$05`，中段 `$17`/`$18` 未量）。⑧ 键盘 `$C000` 那半根轴＋拆掉 `device_readings` 形状 assert。⑨ 把【P135a】四路探针搬到**重启落在带中**的长带上。⑩ **去模拟器的真实缺口**：`sabotage_domain` 在两前端里 **0 次**（各只 `use sabotage_semantic::SemanticMachine`）。⑪ 天花板上的**板上**复位证人＋难度 5 世界为何不致命。⑫ 老欠账三条（`spkr_toggles` 九笔顺序、`$5EAC` 命中那一支、`flier_art` 宽读）——其中 **`$5EAC` 命中那一支【部分关闭】（P156a）**：关掉的半句是“那一笔到底是谁写的”——f4,966 整帧只有一笔写 `bomb[*].status`，pc $6010 `TestBombShot_Clash` 被机器指认，同帧那枚弹壳自己退役（$5FBF），同帧涨分 ＋$19；仍挂着的半句是**命中判据自己的几何**（$5FCF 读 `old_x_hi`/`old_y`、爆破读 live 几何，仍是【P154a】的证据，本批没重测）与 **$69FC 那一笔镜像身份的独立复证**（其身份目前只来自反汇编）；**P157a/P158a 再往前一步**：$6A6F／$6A79／$41F9／$41FC 这四笔已有 pc 级证人（可达那一支与死亡倒计时的三笔都在真实帧里被抓到），仍挂着的是 **$69FC 镜像身份只来自反汇编**、**可达判据的 `$81` 那一支是反推**、**$6B06（绘制遍内的弹壳检查）没有真实帧证人**——★【P159a】把这一串名册整个读完（四枚、四个帧号：f4,966 $6010 ＋ f5,054／f5,117／f5,183 全是 $6A6F），$6B06 一笔都没有，但**到达条件已证**（$6ADA 在真实帧跑到、闩被它抬起），差的只剩“扫描交人”——见下 ★A。★A【部分推进，P159a】 **把 $6B06 抓进一帧真实骑法**——三种退役写者只差这一种；本批不是“还没抓到”：四枚退役全部逐帧读完、$6B06 一笔没有，因为两条路**分先后**（弹壳段先吃掉重叠、`test_bomb_shot` 比炸弹旧几何），到达条件已证；【P160a】进一步：f5,054 那遍扫描逐 tap 读完，扫描确实跑了 6 遍、每槽都死在行判据、没人被记成凶手 ⇒ 差的只剩"扫描在某个词／某个几何上真交人"，凑齐才是一条闭合的清单。★B **把观察集扩到页面**（仍开）——画／擦到底落在哪些字节上（现在只证到“这条记录要求了一次擦除”；P159a 只把 `$007F`／`$0081` 两枚零页字节抬进观察集，HIRES 仍不在里面）。★C【已由 P159a 裁决为否定，收掉】 **`$81` 接触闩进观察集**——做了，答案是**否定**：那枚字节每帧被写两百多笔（f5,054 整帧两枚零页字节合计 329 笔），是公共草稿纸，“闩起来了”不是证人、**pc 才是**（f5,117 那一帧闩也抬到 1，可抬它的是 $62FF）；这条从候选里收掉，别再挂成待办。★D【已由 P160a 完成，收掉】**把绘制遍扫描那三条判据的输入进观察集**——做了：f5,054 逐 tap 读了这一遍扫描，`$0077` 行／`$007B` 字节下标／`$007C` 像素掩码／扫描窗 `active`／孪生字节都进了观察集，答案是**每遍每一槽都死在行判据 `$6AE7 CPY $77`**（脚下 0x9e／0x9f／0xa0 vs 槽行 0x95／0xf1／…），48 次访问无一被记成凶手 ⇒ `$6B06` 的真实帧证人仍缺，缺的只剩"扫描在某个词／某个几何上真交人"（挂回 ★A）。→ 之后才是完整 `Game::tick()` 长程逐帧差分与去模拟器验收。
- 规矩：小批快推（commit 前缀 `Sabotage:`，正文写证了什么／没证什么，推完在 tmux 回远端 SHA）；只在 `implementations/js/games/sabotage_js/**`、`implementations/rust/crates/games/sabotage-*`、`implementations/rust/docs/sabotage-domain-evaluation.md` 里写；共享工作区 `.git` 只读——提交一律走 `/tmp/apple-clone`（fetch → reset --hard origin/main → 逐文件 `cp -a` → 逐个 add → commit → push origin HEAD:main → 逐文件比 blob，全 SAME 才算入库）。★比 blob 时**符号链接要用 link 文本比**：`workshop/core/cpu/mos6502.js` 是软链，
  `git hash-object <path>` 会跟随链接给出**假 DIFF**；正确读法是 `printf '%s' '<链接内文本>' | git hash-object --stdin`
  再与 `git rev-parse origin/main:<path>` 比。★**新增中文文本一律不用「腿／leg」这个字**（历史块里的旧措辞不改），
  改说「这一遍／画的一遍／擦的一遍」。★多帧带十三条夹具口径：`run_until` 在**步进之前**判谓词，逐帧先 `step()` 离开边界；计数跑完这一帧后**别再 `run_frame`**（`rng_state` 恰好差一倍就是指纹）；`$42DE` 每帧翻转 ⇒ **只有偶数帧真的读 port 1**（武装之后每帧都读）；跨死的逐帧循环谓词里**必须带 `KEYLOOP`（`0x4044`）**；★要造"只差一格"的移动，必须让目标与**存量**差 ≥2（死带是相对 `paddle_prev` 的），办法＝先把目标甩远、下一帧中途钉回；★**只要不需要数计数就别拆弹**——每帧 `paddle_count` 由 `read_paddle_count_in_window((port × PADDLE_SCALE).floor())` 导出，融合层可以全程开着；★**要把 `paddle_prev` 钉成某枚字节就别 poke 内存**——重启尾巴跑的时候 port 1 停在哪儿，`paddle_prev[1]` 就是哪儿（park ⇒ `$34`，count 224 ⇒ `$04`，count 48 ⇒ `$30`）；★**port 摆位取计数带正中 `window = 11c+5`**，摆带边会被 f64 舍入抖掉整个计数；★**整页差是形状钉、不是尺子**（1 格＝0、2 格＝7（底）／8（顶）、全行程＝17，互不成比例），要证"看得见"必须同时钉一枚 0 与一枚非 0；★**域的种子只准来自模型，不准来自 CPU**（P147a 口径：port 位置 → `read_paddle_count_in_window` → 计数，port 选哪个问**域的** `paddle_num`；读 `X`/`A` 只能当**先算后看**的预言）。★**要造「第二条命」就别在重启处重置帧号**——`steer_zigzag_port(frame)` 的 `frame` 跨过两次 park 与重启帧继续数，同一套计划才会把第二条命也摆到死（P148a）；死亡帧的 `diff_fields` 只允许那一条既有口径 `restart_pending: domain=true machine=false`。★**按按钮要两个索引一起按**（`$42DE` 未武装时每帧翻转，只按一根会靠相位；`button_fire_counter` 未武装时**不动**——静止的 `sel` 让 check_button 直接返回），而**按压机能不是"按下就开枪"**：一帧最多三次轮询（`$4135`/`$427D`/`$415C`）且每次只烧一格 `$42D8` ⇒ 每 4 帧一按会周期性地把第四次整帧吞掉（P149a 的 `10,11,12,0`）。★**"每 4 帧一发"是机器的天花板，不是节奏的选择**（P150a）：`$42DF` 武装之后把按钮按满，每一帧都按也只出 284 发、间隔只有 `4/5/8`——要造"玩家自己的节奏"就读域状态（`paddle_sel_flag`／`shells` 里 active 的枚数），别读帧号；规则用的状态必须取**上一帧边界**的快照，本帧的 `shells` 已经被这一帧的 `fire_shell` 改过了。★**死亡帧是算出来的，不是钉出来的**（P151a）：`death == 引爆帧 + 99`，`$41E8` 在引爆边界上恒 `$63`（装 `$64` 后同一帧就被 DEC）；要问"为什么这一帧死"，先看引爆边界上的 `sabotage_side`／`$5B29` 与前一帧的破片枚数（0 ⇒ 那 14 枚是爆炸自己的，不是凶手），再看当帧 flier/para/bomb 清点（全 0 ⇒ 不是炸弹命中腿写的 `$FF`）。★远端 SHA 链：P155a 代码 `41fa74a` → P156a 代码 `78fff8d`（父 `98f316f`）→ P156a 文档 `9d6e9d5`（父 `5589f04`＝DD2 线那一笔）→ P157a 代码 `d8b382f`（父 `78fff8d`）→ P157a／P158a 文档 `c00b162` → P159a 代码 `90607a4`（父 `9960328`，其下 DD2 线又推了几笔）→ P160a 代码 `9193950`（父 `919d668`＝DD2 线那一笔）→ P159a 文档 `7f765e0` → P170a `bc37a04` → P170b `16b2979` → P170c `8d96c2d` → P171a 代码 `224d653` → P171b 文档 `f44440f` → P172a 代码 `1f9c212` → P172b 文档 `9a094d8` → P173a 代码 `e1ae24e` → P173b 文档 `3d456cd` → P174a 代码 `c84184c` → P175a 代码 `760c15e` → P175b 文档 `1c33722` → P176a 代码 `8a3ff9e` → P176b 文档 `b958b6e` → P177b 文档 `88313a6` → P178b 文档 `afcbdc6` → P179b 文档 `35da8f0` → P180a 代码 `09cbc77` → P180b 文档 `c34b539` → P181a 代码 `49bbda6` → P181b 文档 `bd3d358` → P182a 代码 `f94c7b9` → P182b 文档 `c339058` → P183a 代码 `accb199`（均已入库；tip 以 `git log --oneline -1 origin/main` 为准）。

## P183a（已推 `accb199`）：**★paddle 语料那 29 处字节门清零——12 处开局／5 处带子开局／2 处重启／14 处走帧全搬到手形门，`Game::opening_after_keyloop` 在整个 `sabotage-semantic` 落到 0 个调用者，而 36 条手柄证人引用的数字一位没动**

- 证了什么：**换的是开门的写法，不是律**。`domain_paddle_band_tests`（手柄这条轴最厚的语料，36 条证人）里三扇字节门一起清零：12 处 `Game::opening_after_keyloop(hi, RestartInput{ keyboard: STEER_KEY, … }, frame)` → `Game::opening_from_press_by_hand(hi, STEER_CODE, counts, count, buttons)`；5 处本文件的字节门 helper `opening_after_keyloop_seeded` → 【P179a】的手形姊妹 `opening_from_press_seeded`（helper 随之删除，其【P155a】文档逐段并入幸存那一个）；2 处 `restart_after_death(RestartInput{ keyboard: STEER_KEY, … })` → `press_key(STEER_CODE)`＋`restart_from_press_by_hand`；14 处 `tick_on_record(g, record)` → `g.tick(record.paddle_count, record.paddle_buttons)`。⇒ 按同一条尺子数文本出现次数（`opening_after_keyloop(`／`restart_after_death(`／`tick_on_record(` 三条 grep，全 crate）：**55 → 26**，本文件 **29 → 0**。
- ★**这一批把"帧体吃的是哪个字节"换了来源**：这 33 个开局／重启的帧体键盘半不再是 harness 手写的 `quiet_input()` 那个 `0`，而是会话自己的闩在花掉两次选通（`$404B`＋`$4173`）之后答的**裸码 `$59`** ⇒ 本模块与 board-free 骑乘（【P177a】/【P180a】）现在走同一扇门，"位 7 之下无消费者"这条观察从"两条最宽对账"（734／5,283 边界）扩到**本文件 36 条证人覆盖的全部开局与重启**；`keyboard:` 字段写入（全 crate）从 **55 → 36**。
- ★**语料一位没动**：`sabotage-domain` **436 passed**、`sabotage-semantic --lib` **560 passed / 38 ignored**，与【P182b】基线逐项同数，本模块引用的每个数字（死带 1 像素／带尾计数／`$2A` 再标定／734 边界…）原样 ⇒ 这是一次转录，不是重新调参。
- ★**牙（两条变异，跑完即回滚）**：① `the_opening_frame_holds_with_a_moved_paddle` 域侧开局那一格 `band.third` → `band.third + $40` ⇒ 五个字段离板（`desired_gun_angle` 44 vs 4、`current_gun_angle` 8 vs 4、`paddle_prev [52,44]` vs `[52,52]`、`paddle_num` 1 vs 0、`paddle_sel_flag` 1 vs 0）⇒ 手形门确实把这一帧的 count 吃了进去；② `the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun` 去掉重启那一按 ⇒ `StillWaiting` vs `Restarted`（与【P182a】同一条红、同一扇门）。★另有一条**负结果**值得记账：把 ① 的扰动从 `+$40` 换成 `+1` **全绿**——`read_paddle_value` 进门先 `>>2`，低两位本来就被丢掉 ⇒ 要证"这一格承重"必须用 `>>2` 之后的差去撞，拿最低位扰动会得到一条假绿。
- 没证：**字段本体还在**——`GunInput::keyboard` 仍被 `turret_input_step` 与 `RestartInput::keyboard` 读；全 crate 还剩 26 处三扇门的文本出现（`domain_device_ride_tests` 5＋2／`domain_opening_tests` 3＋2／`domain_survival_bot_tests` 4／`domain_game_restart_tests` 2／`domain_standalone_replay_tests` 1＋1／`domain_spkr_leg_tests` 2／`domain_shell_window_owner_tests` 1／`domain_shell_probe_freshness_tests` 1／`domain_page_writer_census_tests` 1＋`domain_tick_frame_tests` 里 helper 自身那 1 处），其中"字节门 vs 手形门同一条命"那两处对照是**故意留着**的（域内 `lifecycle_tests` 同理，所以 `opening_after_keyloop` 不是死码）。★每条 ride 仍逐帧造一条 `GunInput` **记录**（键盘半＝`quiet_input()` 的 `0`）用来把同一个 count 同时告诉板子与域——那 10 处 `keyboard: 0x…` 与这根记录一起留给下一批；帧内哪一刻花的选通仍未证；**残差一分未减** ⇒ 完成度不变（≈70%）。
- 闸门：`sabotage-domain` **436 passed**；`sabotage-semantic --lib` **560 passed / 38 ignored**（129.95 s）；`cargo check --all-targets` 两条目标干净；`fmt --check` 净；clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条。

## P182a（已推 `f94c7b9`）：**★骑法两侧各自答题——策略按键时两边都按，域自己的闩与板子的 `$C000` 逐帧对；这条新轴当场抓出一条跨重启的陈旧闩（帧 1149 域 `0x20`／板 `0x59`）**

- 证了什么：**激励的来源换了**。【P181a】拆掉门之后，旗舰骑法 `bot_ride_frame` 仍把 harness 模型算出的读数喂给域；本批起策略决定一枚键 ⇒ `m.key_down(key)`（板子）＋`latch.issue(key)`（harness 模型）＋`game.press_key(key)`（**域**），然后 `game.tick(reading.paddle_count, reading.paddle_buttons)` 的键盘半**只**由域自己的闩答。同样的处理用在三条板子骑法与两条无机器骑法（共 5 处驱动）。
- ★**新轴（逐帧，不是逐边界）**：`assert_eq!(ran.keyboard, m.key_latch_byte())`——域的闩 vs 板子的 `$C000`。既有的 `device_readings == latch.input()` 保留，它钉的是**模型 vs 板子**；从此三方各答各的，harness 那个手写模型不再是域的激励来源，只是预测与帧钟。
- ★**这条轴当场抓到东西**：改动中途实测红在帧 1149／帧 1778——域答 `0x20`、板子持 `0x59`。机理：重启那一下 harness `m.key_down(b'Y')` 按了板子、并 `settle_after_harness_key(b'Y')` 告诉了**自己的模型**（【P121a】），**却从没告诉域**；跨过重启后两块闩存的已经不是同一个状态。帧体几十批没发现，是因为位 7 之下的字节什么都不要（【P180a】/【P181a】口径）——**状态早就分手，行为一直没分手**，直到手形门接上才逼成差异。
- ★**修法＝同一枚键也在域上按**（`game.press_key(b'Y')`）＋重启搬到手形门 `restart_from_press_by_hand([0,0], 0, [false,false])`（取代手递 `RestartInput{ keyboard: 0xd9 }`）。变异自检：只去掉那一按 ⇒ `the_survival_bot_rides_through_a_restart` 红在『the domain did not restart with the board：`StillWaiting` vs `Restarted`』⇒ 域的闩现在是**唯一来源**，那一按承重。
- ★**开局也搬到手形门**：`domain_opening`／`domain_opening_seeded` 改走 `opening_from_press_by_hand`／`press_key`＋`restart_from_press_by_hand`，于是会话的闩从第一帧起就歇在裸 `0x59`，与板子和模型一致；★**全套 598 条证人一位没动**（560 passed／38 ignored，含每一条页面／声音／文本／离屏对账）⇒「帧体不吃位 7 之下的字节」从【P180a】的局部结论升级为**跨全套的观察**。
- 没证：字节门仍留在**别的调用者**手里——`restart_after_death`／`opening_after_keyloop`／`tick_on_record` 合计 54 处（`domain_paddle_band_tests` 占 29），测试里 38 处 `keyboard:` 直接写十六进制 ⇒ `GunInput::keyboard` 字段本体仍不能删；新轴只覆盖三条板子骑法的**帧边界**，帧内哪一刻花的选通仍未证；无机器骑法里那个模型仍在（现在是脚本＋帧钟），其"何时按"仍无证人；**残差一分未减** ⇒ 完成度不变（≈70%）。
- 闸门：`sabotage-domain` **436 passed**；`sabotage-semantic --lib` **560 passed / 38 ignored**（129.5 s）；`cargo check --all-targets` 两条目标干净；`fmt --check` 净；clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 一条。

## P181a（已推 `49bbda6`）：**★帧门只剩一只手——`Game::tick(paddle_count, paddle_buttons)` 成唯一入口，板级字节门 `tick(GunInput)` 与手形门 `tick_from_hand` 一并消失：调用者再没有地方写出一帧的 `$C000` 读数，而两侧证人（436／560−38）一位没动**

- 证了什么：账上"甲"剩下的那半句里的**门**。【P175a】立手形门、【P176a】把它接到重开、【P177a】–【P179a】把它推到最宽的两条骑法、【P180a】把重启与开局的**帧体**也搬过去——可那扇**字节门**一直还开在旁边：`Game::tick(GunInput)` 让人能直接递一个 `$C000` 读数。本批把它并掉：旧 `tick(input)` 改私有 `tick_on(input)`，公开的 `tick` 只剩 paddle 两个参数，键盘半一律 `self.keyboard.reading()`；`tick_from_hand` 同名合并（它本来就只差"键盘半从闩出"这一句）。
- ★**域行为未变**：`cargo test -p sabotage-domain` **436 passed**，与【P180b】基线逐项同数——拆的是入口，不是律。`player_policy::tick_with_policy` 也随之改成"先由策略算出想要的手柄半，再走同一扇门"，返回值仍是那帧实际跑过的 `GunInput` 记录。
- ★**语义侧 70 处 harness 调用换了形**（`sabotage-semantic` 21 个测试文件）：`tick(quiet_input())`→`tick(0, [false, false])`（28 处，本来就没有键盘半）；`tick(record)`→`tick_on_record(game, record)`（35 处，新助手在 `domain_tick_frame_tests`）——**位 7 之上**的读数翻成"在自己会话的闩上按一次键"，**位 7 之下**不按，因为那是花掉选通之后板子答的裸码，帧体不消费（【P180a】的 `the_restart_bodies_on_the_latch_not_on_the_callers_byte` 是"两种激励不同"的证人）。⇒ `sabotage-semantic --lib` **560 passed / 38 ignored**，页面／声音／闩三类对账全部同数：harness 从"递裸码"改成"按过的键"之后看到的仍是同一个世界。
- ★**两个方向的变异自检都红**（跑完即回滚）：① 助手改成**永不 press** ⇒ `flight_probe_tests` 3 红（`a_bare_lit_pixel_on_the_flight_line_does_not_retire_the_shell`：『the fire strobe must wake a shell』；弹道根本不存在）；② 助手改成**裸码也 press** ⇒ `domain_device_ride_tests` 2 红（含 `one_key_press_strobes_exactly_one_frame`）＋`flight_probe_tests` 1 红。⇒ "位 7 决定是否 press"这条规则两侧都有证人钉着，不是把门换个写法。
- ★顺手两处口径：`Game::tick` 的返回值不再 `#[must_use]`——41 处 harness 只想让帧跑起来，那份记录是给证人看的摘录而不是对手的义务；`domain_survival_bot_tests` 三处手写的 `0xA0` 换成 `board_answer(SHELL_KEY)`（新助手，语义＝"这枚键正被按着时板子在 `$C000` 上答的字节"），这是"消除直接十六进制"这条标准下的一步。
- 没证：**字段本体还在**——`GunInput::keyboard` 仍被 `turret_input_step`、`RestartInput::keyboard`、`restart_from_press(frame:)` 读，`SemanticMachine::device_readings` 那根"一帧两个计数"的形状 assert 也还在；★harness 仍自带一个板子闩模型（它决定何时 press），本批只证两个闩在现有证人覆盖的帧上同答，不证 harness 的按键时机本身正确；"裸码在帧体内无消费者"仍是【P180a】的局部结论＋本批"裸码也 press 会红"的反证，没有逐帧穷举；**残差一分未减** ⇒ 完成度不变（仍 ≈70%）。
- 闸门：`sabotage-domain` **436 passed**；`sabotage-semantic --lib` **560 passed / 38 ignored**（129.9 s）；`cargo check --all-targets` 两条目标干净；`fmt --check` 净；clippy 两 crate 内仍只剩既有的 `domain_standalone_replay_tests.rs` 那一条。

## P180a（已推 `09cbc77`）：**★重启帧的帧体也读会话自己的闩——新增手形门 `restart_from_press_by_hand`／`opening_from_press_by_hand`，于是两条最宽的机器对账里 `keyboard:` 出现 0 次**

- 证了什么：域侧两条新手形入口（`Game::restart_from_press_by_hand(paddle_counts, paddle_count, paddle_buttons)`／`Game::opening_from_press_by_hand(...)`）：重启帧的**帧体**键盘半由会话自己的闩给出（`KeyLatch::code()`＝裸码）。依据＝机器把那枚键的选通花掉两次（等待环 `$404B`／帧体内 `$4173`），所以那一帧余下的时刻板子的 `$C000` 只答裸码。
- 新证人 `lifecycle_tests::the_restart_bodies_on_the_latch_not_on_the_callers_byte`（零机器，三条开局并排）：★半 1＝手形门与"字节门递 `0`"的**整帧指纹等**（⇒ 骑法把开局搬到手形门时一个引用数字都不用重引）；★半 2＝手形门那一帧 **0 发弹**，而"字节门递仍带选通的 `$D9`"多发出 ≥1 发 ⇒ **位 7 是请求不是装饰**，字节门仍有牙（不是留着装样子的空门）。
- 骑法侧：【P179a】的驱动 `opening_from_press_seeded` 与【P178a】那条 734 边界整命的开局／两次 parked／重启全换手工门 ⇒ 两条最宽对账（734／5,283 边界）里 `keyboard:` **0 次**，闩比对点位（1,465／10,565）一位没动，36 条手柄证人绿、引用数字原样。
- 牙：`body_keyboard` 由 `code()` 改成 `reading()`（把选通也递给帧体）⇒ 新证人立刻红在"手形门与安静字节门的弹数不一致（1 vs 0）"＝【P176a】"这一按只买这一遍"的反面；已回滚。
- 没证：**字节门没拆**——`Game::tick` 的 `keyboard` 入口、`restart_from_press`／`opening_from_press`／`RestartInput::keyboard` 都在，测试里仍有 20 处 `keyboard:` 递字节（含本批故意递选通做对照那一处）⇒ 甲剩这半句；帧体那一格喂裸码与喂 `0` **观测上不可分辨**（位 7 之下无消费者），本批不声称证到相等；手柄仍是读数；**残差未减 ⇒ 完成度不变（≈70%）**。
- 闸门：`sabotage-domain` **436 passed**（＋1＝本批新证人）／`sabotage-semantic --lib` **560 passed / 38 ignored**（129.1 s）／`check --all-targets` 两条目标干净／`fmt --check` 净／clippy 两 crate 内仍只剩既有一条。

## P179a（已推 `193f1ce`）：**★最宽的那条机器对账（5,283 边界＝死帧 f5,282＋那一格）也改由「按」驱动——两侧 `$C000` 逐字节对 **10,565** 次，而 36 条手柄证人引用的每个数字一位没动**

- 证了什么：共享驱动 `ride_with_laws_seeded`（【P147a】起所有旗舰骑法走的那条缝：seed-0 弹先打的命 5,283 边界，另有【P155a】seed 轴与【P156a】等变体）的键盘半不再吃读数——开局新助手 `opening_from_press_seeded`（`press_key(STEER_CODE)`＋`Game::restart_from_press`），逐帧 `Game::tick_from_hand(count, [pressed, pressed])`。
- ★比对＝**帧前＋帧后各一次**，不变量钉在驱动里：`assert_eq!(latch_checks, 2 * out.boundaries - 1)`（开局那一帧没有 session 可问 ⇒ −1）⇒ 旗舰那条 **10,565** 次；★assert 写在驱动内，凡走这条缝的骑法一律自带它，不再是一批一份。
- ★**账上一位没改**＝这条换法是**转录**不是重新调参：死帧 5,282／带宽 5,283／涨分台阶／命中名册全部原样绿。顺带把【P178a】那条“位 7 之下 0 与裸码等价”的单元断言搬到 5,283 个真实边界上跑：整条命两侧都答裸码 `0x59`，**两侧同答**本身成了被观察的事实。
- 牙：`KeyLatch::clear_strobe` 连 code 一起擦 ⇒ 旗舰骑法第 0 帧帧后比对红（域 `0x00`／板 `0x59`，`domain_paddle_band_tests.rs:4531`）；已回滚，域侧与 origin 逐字节相同。
- 没证：`Game::tick` 的 `keyboard` 入口与 `device_readings` 形状 assert 仍在（甲剩这半句）；**开局那一帧的帧体内侧字节仍是 caller 递的** `quiet_input()` 的 0（`restart_from_press` 的 `frame:` 参数仍带键盘半）；手柄仍是读数；`RestartInput::keyboard` 仍在。**残差未减 ⇒ 完成度不变（≈70%）**。
- 闸门：`sabotage-semantic --lib` **560 passed / 38 ignored**（129.8 s，与【P178a】同数：只改驱动，一条证人也没新增）／`sabotage-domain` **435 passed**／`check --all-targets` 两条目标干净／`fmt --check` 净／clippy 两 crate 内仍只剩既有一条。

## P178a（已推 `d39cf5a`）：**★最宽的那条整命差分（734 个边界）的键盘半也换了激励——域不再被喂 `$C000` 读数，而是两侧各自报出自己那颗闩，逐字节比 **1,465** 次（这个数被 `LATCH_BYTE_CHECKS` 钉成一个数，不是一句「每个边界都比」）**

- 证了什么：`domain_paddle_band_tests::a_whole_life_rides_on_derived_counts_alone`（【P142a】那条 734 边界 = 720 帧生活 + 死亡帧 + 两次 parked 空转 + reload tail + 重启帧 + 新命 10 帧）从「喂读数」改成「手按」：开局 `Game::opening_from_press`、逐帧 `Game::tick_from_hand`、parked 每趟 `Game::restart_from_press` ⇒ `StillWaiting`、重启 `Game::restart_from_press`（读的是手在 `$4044` 之前武装的那颗闩，`$404B` 花掉它）。★**原有断言一位没动**（734 边界 `diff_fields` 全空 + 整页 8,192 B 等 + 三条计数牙），换的只是激励口径。
- ★比对点位＝帧前（session 已存在时）／帧后／parked 每趟／按下载荷／重启帧后／新命每帧前后 ⇒ **1,465**，紧跟 `BOUNDARIES_P142A` 那条同数 assert，所以「每个边界都比」是一个可失败的数。
- ★新增 `SemanticMachine::key_latch_byte()`（只读 `bus.key`），doc 写明它为何**不进** `device_readings`：键盘＝**帧**粒度、任意边界可比；paddle count＝`read_paddle` **调用**粒度、一帧可能对两个 port 各读一次（【P137a】）——那正是那根 `debug_assert` 拒绝糊过去的事，port 动过的 ride 没有「这一帧的 count」可命名，键盘证人不该为了拿一个字节去编一个计数。
- 牙（变异自检）：`tick_from_hand` 改喂 0 不读闩 ⇒ 第 1 帧 `the frame did not run on the latch the domain reported` 红；`KeyLatch::clear_strobe` 连 code 一起擦 ⇒ 第 0 帧帧后比对红（域 `0x00`／板 `0x59`）。
- 没证：`Game::tick(GunInput)` 的 `keyboard` 入口仍在、`device_readings` 那根形状 assert 未拆 ⇒ 账上「甲」仍剩这半句；手柄（paddle）仍是读数驱动；★那条 5,283 边界的射击整命（`ride_with_laws`）本批没动。
- 闸门：`sabotage-domain` **435 passed**（未动）／`sabotage-semantic --lib` **560 passed / 38 ignored**（129.5 s，未动——本批只改既有测试的激励，一条证人也没新增）／`cargo check --all-targets` 两条目标干净／`fmt --check` 净／clippy 两 crate 内仍只剩既有一条。**残差一分未减、零规则改动** ⇒ **整体完成度不因此提高**（仍 ≈70%）。

