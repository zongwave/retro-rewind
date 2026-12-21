# P5b163 尾跳块体的闸门：早返由谁产生、被吃掉多少、$07CE 表的值从哪来

带＝pause(3600f,b1)／over=tape_gameover(20300f,b1)／bossinj=p5b113_tape_bossinj_s3(60000f,b2,reset@34214)。
仪器＝tools/p163_gate.js（逐指令钩＋块内装载站当场取值＋bus.write 写手 census），汇总＝tools/p163_summarize.js（dd2-p5b163/v1）。

块体（ROM 字节自检后逐指令）：$8832 `lda $01`（内部入口支）→ $8834 `sta $07ce,y`（写表，先于一切分支）→ $8837 `cpx #$04`/$8839 `bcs` → $883b `lda $0734,x`/$883e `bne $8851`（★闸门，仅 X<4 支被读）→ 端口装载（X<4：`sty $7f1` 整字节；X≥4：`tya/and #$0f/sta $7f1`）→ $884b `lda $07ce,y` → $884e `jmp $07f0`（蹦床）；$8851 `rts`＝早返出口。

## ① 划分恒等（E1）与闸门规模（E3⇄p162 差额闭合）
- pause：进入 11408 ＝ 早返 341 ＋ 输出 11067（穷尽，违例 0）；蹦床独立计数 11067＝输出＝p162 发布 rxe 11067；早返⇄p162 差额 tailEntSum−rxe＝341（相等）。
- over：进入 109096 ＝ 早返 5833 ＋ 输出 103263（穷尽，违例 0）；蹦床独立计数 103263＝输出＝p162 发布 rxe 103263；早返⇄p162 差额 tailEntSum−rxe＝5833（相等）。
- bossinj：进入 235067 ＝ 早返 9346 ＋ 输出 225721（穷尽，违例 0）；蹦床独立计数 225721＝输出＝p162 发布 rxe 225721；早返⇄p162 差额 tailEntSum−rxe＝9346（相等）。
- ⇒ p162 留下的差额 341/5833/9346（bossinj 见上表）**全部**＝$883e 这条 `bne` 早返；输出侧一笔不差回到蹦床。

## ② 逐笔预测⇄观测（E2）：不是统计相关
- pause：路径/端口/写值三类预测违例全 0；闸门反例（非零却输出、为零却早返、X≥4 却早返）全 0；孤儿/嵌套/抢占/收尾悬挂全 0。预测律＝X≥4 必输出且端口=Y&$0F；X<4 端口=Y 整字节、$0734,x==0 才输出；写值＝STA 当场那个 A（装载站现场取，不跨遍历读 RAM）。
- over：路径/端口/写值三类预测违例全 0；闸门反例（非零却输出、为零却早返、X≥4 却早返）全 0；孤儿/嵌套/抢占/收尾悬挂全 0。预测律＝X≥4 必输出且端口=Y&$0F；X<4 端口=Y 整字节、$0734,x==0 才输出；写值＝STA 当场那个 A（装载站现场取，不跨遍历读 RAM）。
- bossinj：路径/端口/写值三类预测违例全 0；闸门反例（非零却输出、为零却早返、X≥4 却早返）全 0；孤儿/嵌套/抢占/收尾悬挂全 0。预测律＝X≥4 必输出且端口=Y&$0F；X<4 端口=Y 整字节、$0734,x==0 才输出；写值＝STA 当场那个 A（装载站现场取，不跨遍历读 RAM）。
- pause 闸门字节实测（早返侧）：x=00,gate=81×22、x=01,gate=81×61、x=02,gate=01×7、x=02,gate=81×12、x=03,gate=01×7、x=03,gate=81×232；输出侧 x<4 全部 gate=00。
- over 闸门字节实测（早返侧）：x=00,gate=81×44、x=01,gate=81×1142、x=02,gate=01×110、x=02,gate=81×432、x=03,gate=01×243、x=03,gate=81×3862；输出侧 x<4 全部 gate=00。
- bossinj 闸门字节实测（早返侧）：x=01,gate=81×2385、x=02,gate=01×167、x=02,gate=81×754、x=03,gate=01×424、x=03,gate=81×5616；输出侧 x<4 全部 gate=00。
- 诚实口径：$0734,x 是仪器直读 RAM；X≥4 那支机器根本不读它，该支 gate 值只作对照（gatev 里 output/x≥4 行的非零 gate 与此一致）。

## ③ $07CE..$07DE 写手账（E4）
- pause：块体 STA 站（写后 PC ph$14837／起始 ph$14834）写 10493 笔＝落窗进入数 10493（另有 915 笔进入因 Y>$10 写到 $07DE 之外，钩窗不可见——staInWindow+staOutOfWindow＝entries 已判）；boot 站 ph$1fd7d（起始 ph$1fd7b = 91 04 = sta ($4),y 间接存储，静态漏斗不可达的现成证人）覆盖 17 格；块外生产者 ph$14183(sta@ph$14180)×119、ph$14428(sta@ph$14425)×4、ph$1445e(sta@ph$1445b)×11、ph$14462(sta@ph$1445f)×17、ph$14782(sta@ph$1477f)×26。
- over：块体 STA 站（写后 PC ph$14837／起始 ph$14834）写 97240 笔＝落窗进入数 97240（另有 11856 笔进入因 Y>$10 写到 $07DE 之外，钩窗不可见——staInWindow+staOutOfWindow＝entries 已判）；boot 站 ph$1fd7d（起始 ph$1fd7b = 91 04 = sta ($4),y 间接存储，静态漏斗不可达的现成证人）覆盖 17 格；块外生产者 ph$14183(sta@ph$14180)×119、ph$14428(sta@ph$14425)×4、ph$1445e(sta@ph$1445b)×34、ph$14462(sta@ph$1445f)×36、ph$14782(sta@ph$1477f)×24。
- bossinj：块体 STA 站（写后 PC ph$14837／起始 ph$14834）写 216227 笔＝落窗进入数 216227（另有 18840 笔进入因 Y>$10 写到 $07DE 之外，钩窗不可见——staInWindow+staOutOfWindow＝entries 已判）；boot 站 ph$1fd7d（起始 ph$1fd7b = 91 04 = sta ($4),y 间接存储，静态漏斗不可达的现成证人）覆盖 17 格；块外生产者 ph$14183(sta@ph$14180)×391、ph$14428(sta@ph$14425)×17、ph$1445e(sta@ph$1445b)×60、ph$14462(sta@ph$1445f)×103、ph$14782(sta@ph$1477f)×215。
- 站点口径：producer 键＝bus.write 时刻的 cpu.pc＝**写后 PC**；写指令起始由汇总器按 ROM 宽度回推且必须是存储类助记符（E4 判据），两类地址分开记，不混。
- 静态漏斗（形状非闭合）：直接落窗 1 站、abs,X/Y 基址重叠窗 109 站；间接存储与别名不在漏斗内（ph$1fd7b 就是证人）⇒ 动态多出静态没有＝预期内，不判。

## ④ 语义读数（提请 idiom 线裁定，本批不命名）
- idiom 名 player_cmd_dispatch（entities.js entryPhys 0x14832）的字节行为＝**写 $07CE 表 ＋ 条件写 APU 端口**：每笔进入先 `sta $07ce,y`，闸门只决定要不要写 $4000+port。块体自己也在改零页表（$07CE,Y），不是纯派发。
- pause：早返侧闸门字节实测集合 {$01,$81}（全部 x<4 支）；输出侧 x≥4 的 gate 对照值 111 个（对照用，该支从不读 $0734,x，明细在 json gatev）。
- over：早返侧闸门字节实测集合 {$01,$81}（全部 x<4 支）；输出侧 x≥4 的 gate 对照值 128 个（对照用，该支从不读 $0734,x，明细在 json gatev）。
- bossinj：早返侧闸门字节实测集合 {$01,$81}（全部 x<4 支）；输出侧 x≥4 的 gate 对照值 256 个（对照用，该支从不读 $0734,x，明细在 json gatev）。

## ⑤ 只登记不判
- pause：X 直方 00:3446 01:3383 02:1218 03:2403 04:163 05:273 06:46 07:476；输出写值直方 Top5 $b0×1042、$30×1038、$00×494、$f2×463、$f5×397；嵌套/抢占样本 0/0 条。
- over：X 直方 00:32823 01:32596 02:10306 03:21475 04:103 05:3417 06:898 07:7478；输出写值直方 Top5 $30×8002、$f0×7999、$f2×5681、$f1×4512、$31×4384；嵌套/抢占样本 0/0 条。
- bossinj：X 直方 00:74524 01:71511 02:23034 03:46814 04:1333 05:6225 06:1792 07:9834；输出写值直方 Top5 $30×17724、$b0×17088、$f0×11387、$b4×8711、$f2×8256；嵌套/抢占样本 0/0 条。
- 不判 $07CE 表值的声效/命令语义；不裁决闸门 $0734,x 的写入方（那是下一批：$0734 的写手 census）；不说 Y>$10 的越窗写入无害或有害。

## ⑥ 射程（这些不成立）
- 三带之外不外推：X≥4 支在本三带的 Y 是否总 >$10 未知，只说本批带内越窗笔数。
- 不裁决 player_cmd_dispatch 命名对错（idiom 线）；不发 R-MOVE 类规则；`Game::tick()` 一字不接。
- 静态漏斗不是写手全集，动态 census 也不是 ROM 事实（未跑的带没有读数）。

## ⑦ 判据电池（正/反对照）
- 电池件＝evidence/p163_mutate.json（sha b90e408ee3a6…）：BASE 绿 + CAUGHT 19 + GREEN 5 + MISS 0 + WRONGGATE 0 + BAD 0。
- 口径：突变＝就地改值不是追加行；红必须红在声明的那条判据。
  - R1 RED→CAUGHT（want J4／got J4）：meta.tapeSha 换假 sha
  - R2 RED→CAUGHT（want J4／got J4）：块体字节自检：bne 偏移 d0 11→d0 12
  - R3 RED→CAUGHT（want J4／got J4）：tail.frames +1（帧数⇄meta 失配）
  - R4 RED→CAUGHT（want E1／got E1）：entries +1（划分恒等破）
  - R5 RED→CAUGHT（want E1／got E1）：path 直方少一笔（Σpath<entries）
  - R6 RED→CAUGHT（want E2／got E2）：逐笔路径预测违例改 1
  - R7 RED→CAUGHT（want E2／got E2）：闸门为零却早返改 1（预测律反例）
  - R8 RED→CAUGHT（want E2／got E2）：孤儿出口改 1（出口无进入）
  - R9 RED→CAUGHT（want E2／got E2）：收尾悬挂改 1（进入未闭合）
  - R10 RED→CAUGHT（want E2／got E2）：X≥4 却早返改 1（支路律反例）
  - R11 RED→CAUGHT（want E3／got E3）：蹦床独立计数 −1（output==trampExec 破）
  - R12 RED→CAUGHT（want E3／got E3）：337 笔 early↔output 互换：E1 全绿，E3 回归钉必须独自逮住
  - R13 RED→CAUGHT（want E4／got E4）：块体 STA 站笔数 −1（⇄staInWindow 失配）
  - R14 RED→CAUGHT（want E4／got E4）：staInWindow −1（in+out==entries 破）
  - R15 RED→CAUGHT（want E4／got E4）：块体 cell 挪出 $07CE..$07DE 窗外
  - R16 RED→CAUGHT（want E4／got E4）：boot 站 17 格减成 16 格
  - R17 RED→CAUGHT（want E4／got E4）：写手站名换成回推不到 ROM 起始的 ram$07e0
  - R18 RED→CAUGHT（want E5／got E5）：端口直方少一笔（Σport<output）
  - R19 RED→CAUGHT（want E5／got E5）：写值直方少一笔（Σoutval<output）
  - G1 GREEN→GREEN（want -／got E1）：正对照：只改 ctx 帧号
  - G2 GREEN→GREEN（want -／got E1）：正对照：只改 producer.vals 值直方（只登记）
  - G3 GREEN→GREEN（want -／got E1）：正对照：只改 ya 直方（判定用的是 staInWindow 计数器）
  - B1 GREEN→GREEN（want -／got E1）：已声明盲区：追加行不该被判据逮住
