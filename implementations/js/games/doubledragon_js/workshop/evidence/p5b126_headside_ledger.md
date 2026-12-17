# P5b126 `$8318`/`$8332` 两侧归属：chimera 过身定名＋`fine_no_head` 归中断抢占（取证·零规则）

问（承 P5b122 两个未闭合）：① `head_edge_otherph`（旧称"chimera 过身"）的控制流归属；
② `fine_no_head`（细判退休没配到挂钩）的触发条件。本批只读数，不命名规则，`Game::tick()` 不动。

## 0 结论摘要
1. **`head_other` 全部＝bank12 已证例程的正常执行，不是错位窗幻影，也不需要新例程**：
   六带 `head_other` 的退休 phys 恒 `ph$18318`、X≡0、退休指令恒 `bne ph$1830c`、
   所属例程恒 `slot_left_probe_8312`（idiom 已登 span `[0x18312,0x1831a]`，entities.js:1523）。
   ＝**同一逻辑址 `$8318` 被不同 bank 的不同例程占用**；判据 `H_rout_*` 要求意外例程＝0（六带全绿）。
   逐带笔数（`head_other`）：play1 **0**／advL4 436／bossinj 348／2p 4409／fuzz_long 537／play_l12 300——
   play1 那 0 笔＝该带这段流没走到，不是被过滤掉（同一件里 advL4 同窗口口径给出 436 笔）。
2. **`fine_no_head` 全额＝中断抢占假笔，真旁路＝0**：`cpu.interruptSequence()`
   不调 `edge()`/`onEnd`（core/cpu/mos6502.js:128-153），于是"指令边界上刚挂起的下一条 pc"
   若在派发前被中断（IRQ/NMI 不分，`interruptSequence` 全口径）抢走，退休环（判据＝上一拍 post pc）
   会把它记成一笔**已退休**——细判侧表现为 `fine8` 比挂钩 `fine_hook` 多一笔且没经挂钩。
   六带逐带满足 **`fine8 − fine_hook` ＝ `preempt` ＝ "入栈 pc 的 phys 恰为 `ph$10332` 的中断次数"**
   （I7/N/R 三判据）。逐带值：advL4 1、fuzz_long 1，play1／bossinj／2p／play_l12 均 0；
   分给"真旁路"的格子六带全 0（`R2_true_bypass_*`）。
   **v3 勘正**：先前拿"逻辑址 `$8332`"那一路的中断计数去比，play1 首跑 I7 就红，见 §7(d)。
3. **定点实锤**（`tools/p126b_bypass_trace.js`，fuzz_long f1404，evidence/p5b126b_irq_fuzz1404.json）：
   `$831d` 的边挂起 `pc=$8332`（cmpEdges 14243811）→ `intseq{saved:$8332, vec:$fffe, brk:false}`
   → 假退休（`dHook=0`）→ 那一拍真正执行的是向量落点 `$ff62`（cmpEdges 14243812）
   → 1711 拍后 RTI，挂钩命中、`next=$8335` 才是真退休（`dHook=1`）。
   `cpu.compiled[ph$10332]===我的壳` 在该笔为 true ⇒ 排除"挂钩被人换掉"。
4. **静态入边闭合（独立复算 P5b122 §C10）**：`tools/p126_static_inflow.js` 现算——
   落进 `ph$10332` 的只有 `ph$1031d`/`ph$10324`/`ph$1032a` 三条分支＋`ph$10330` 顺序落穿；
   落进 `ph$10318` 的只有 `ph$10315` 的 `bcc`；`JSR/JMP abs`＝0、`JMP ($6c)` 间接＝0、
   全 ROM 262,144 字节裸扫小端 `$8332`＝0、`$8318` 唯一命中在 `ph$2b12f`（前一字节 `$98`，非 JSR/JMP 操作数位＝数据巧合）。
   ⇒ **$8332 没有第三条入边**，②的答案不在"入边"而在"量具退休判据"。
5. **RTI 复原的入边是一类独立的真入边，本件单列不并账**：假笔之后真正的执行由中断处理程序尾部 `rti` 送回——
   定点件里那声 NMI（`vec:$fffe`）的返回边落在 `ph$1ec26`（`nmi_handler` span 内，`selector_static` 现解码 `rti`），
   故真退休那笔在 `fine8_pred` 里落成 `via_hook_other→$ec26@ph$1ec26`（挂钩命中＝真执行；前驱不在四条静态腿里＝记 `_other`）。
   它与同一声 NMI 造成的那笔假退休**成对**：六带表里 advL4 与 fuzz_long 各 `preempt=1` ＋ `via_hook_other→$ec26@ph$1ec26 = 1`
   ＋ `intAtFine8=1` 三处相等；fuzz6000 控制基线同形。
   ⇒ 静态扫描把 `rti` 列为终结符（`TERM`），**"没有第三条入边"只在静态口径内成立**；RTI 复原属动态栈返回，
   本件既不计进 `head_other`，也不计进"真旁路"，单列一条。
6. **同址异 bank 是一等观察面（phys 严格才看得见）**：逻辑 `$8332` 还被
   `ph$18332`（bank12 `slot_low_pair_fix_832f` 的 `jsr $83b3` 顺序落穿）与
   `ph$08332`（bank4 `anim_walk_back_82f3` 的 `sec`）占用；`$8318` 还被 `ph$1c318`
   （bank14 `scroll_record_tail_c213`）占用。这些退休按 phys 严格计进 `fine_other`/`head_other`，
   绝不并入运动层计数（各带笔数见 §2 表末列）。

## 1 仪器（三件，各自独立）
- `tools/p126_head_side_attrib.js`（v3）：退休侧真值环（每条 ROM 指令一次 `onEnd`，环 512 格）
  ＋挂钩侧幂等壳（`MYWRAP`/`CLEANF`，多 boot 可重入）＋`interruptSequence` 包装（记入栈 pc）。
  退休判据一律用**退休地址**（上一拍 post pc＋其 phys），不用 next-pc。
  内部恒等 I1…I13，任一红＝量具有洞，读数不采信。
  **v3（首跑逼出来的两处量具勘正，见 §7 d/e）**：① 中断侧按 phys 拆计数
  （`intr.intAtFine`＝入栈逻辑址 `$8332`；`intAtFine8`＝phys 恰为 `ph$10332`；`intAtFineOther`＝同逻辑址其它 bank），
  I7 改比 phys 口径，另加 I10（拆分全额）／I11（拆分＝逐笔直方图之和）／I12（head 侧同口径）／
  I13（同一拍内多声中断＝0，否则 `INTPC` 一一配对不成立）；每声命中逻辑 `$8332` 的中断都 dump
  `saved/phys/bank/例程/向量/环尾`。② 中断计数器不再在 `boot()` 里清零（`TOT.*` 跨 boot 累计，
  清零会让多 boot 带的 I7 变成"累计 vs 末段"的错比）。
- `tools/p126b_bypass_trace.js`：把窗口缩到那一帧附近，逐拍记 `(pc, phys, X, cmpEdges, 挂钩累计, intseq)`；
  跑前写死两判据 A（真旁路：挂钩没动）／B（量具假笔：该笔配到一次入栈 pc 恰为该址的中断）。
- `tools/p126_static_inflow.js`：静态流入站四类扫描。**不用** `selector_static.branchOf`——
  那张表只覆盖"含写手指令的例程"，本批复算实锤它会漏掉 `ph$10315 bcc ph$10318` 这条腿。

## 2 六带总表（`tools/p126_summarize.js` 现生成，账本不手抄）
本批 v3 跑批实件：`evidence/p5b126_runs.json`＋`p5b126_table.md`（六带 `p5b126_b_*.json` 逐带在案）。
判据 54 条（9 类×六带）`checks_fail` 为空。

| 带 | 窗口 | boots | head8 | head挂钩 | head抢占 | head未挂 | head_other | other例程 | fine8 | fine挂钩 | fine抢占 | 真旁路 | 四腿 | 腿外前驱 | 中断入栈$8332 逻辑/phys/其它bank | fine_other | fail |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| play1 | 0+60000 | 1 | 249 | 249 | 0 | 0 | 0 | — | 249 | 249 | 0 | 0 | 249 | — | 1/0/1 | 700 {"ph$18332":700} | — |
| advL4 | 0+60000 | 1 | 64 | 64 | 0 | 0 | 436 | slot_left_probe_8312:436 | 65 | 64 | 1 | 0 | 63 | via_hook_other→$ec26@ph$1ec26(1) | 1/1/0 | 4316 {"ph$18332":4011,"ph$08332":305} | — |
| bossinj | 23849+36151 idle | 2 | 66 | 66 | 0 | 0 | 348 | slot_left_probe_8312:348 | 66 | 66 | 0 | 0 | 66 | — | 0/0/0 | 583 {"ph$18332":583} | — |
| 2p | 0+11000 | 1 | 160 | 160 | 0 | 0 | 4409 | slot_left_probe_8312:4409 | 160 | 160 | 0 | 0 | 160 | — | 0/0/0 | 484 {"ph$18332":484} | — |
| fuzz_long | 0+20000 | 1 | 69 | 69 | 0 | 0 | 537 | slot_left_probe_8312:537 | 70 | 69 | 1 | 0 | 68 | via_hook_other→$ec26@ph$1ec26(1) | 1/1/0 | 35 {"ph$18332":35} | — |
| play_l12 | 0+100000 | 3 | 428 | 428 | 0 | 0 | 300 | slot_left_probe_8312:300 | 428 | 428 | 0 | 0 | 428 | — | 6/0/6 | 4551 {"ph$18332":4134,"ph$08332":417} | — |

读表三条：① "真旁路"列六带全 0；② "中断入栈"一列写成 `逻辑/phys/其它bank`（v3 拆分，play1 1/0/1、
play_l12 6/0/6＝那七笔都不该产生 `ph$10332` 假退休，见 §7 d）；③ `腿外前驱` 只在 advL4/fuzz_long 各 1 笔
＝`via_hook_other→$ec26@ph$1ec26`（NMI 尾 `rti` 复原的那笔真退休，见 §0.5）。

## 3 判据（全部现算，红＝不闭合）
| 判据 | 证人 |
|---|---|
| `B_base_*` | 量具内部恒等 I1…I13 全等（I7 preempt↔中断配对同尺、I8 体首侧分裂、I9 挂钩↔真退休、I10/I11 中断拆分、I12 head 侧、I13 同拍单声） |
| `H_rout_*` | `head_other` 退休指令全部落 bank12 槽定位家族，意外例程＝0 |
| `N_no_head_*` | `fine8 − fine_hook == preempt + 真旁路`（未挂钩笔数全额归属） |
| `R_preempt_pair_*` | `preempt == 入栈 pc 的 phys 恰为 ph$10332 的中断次数`（假笔逐笔配对，不是数量级相符；v3 起与 preempt 同尺） |
| `R4_int_split_*` | 逻辑址 `$8332` 的中断全额＝`phys(ph$10332)`＋其它 bank，且等于逐笔直方图之和（漏计或串尺即红；v3 新牙） |
| `R2_true_bypass_*` | ★真旁路＝0：`fine8` 除去挂钩命中与抢占假笔后没有第三类入边 |
| `R3_head_preempt_*` | `head8 == 挂钩+preempt+no_hook` 且 `no_hook＝0` |
| `K_hooked_*` | `head8` 全数经挂钩（出现未挂＝壳旁路体首，须追） |
| `P_legs_*` | `fine8` 前驱＝via腿+真旁路+preempt+腿外前驱 全额，且 preempt 两口径（分类计数/前驱直方）相等 |

## 4 静态流入站（`evidence/p5b126_static_inflow.json`，prg sha f329de1e…，262,144 B）
| 类别 | 站点 | 说明 |
|---|---|---|
| 分支→`ph$10332` | `ph$1031d bne`／`ph$10324 bne`／`ph$1032a beq` | 均在 `script_state_switch_8318` span 内，无 span 内回边 |
| 顺序落穿→`ph$10332` | `ph$10330 bcc ph$1039f`（不落穿时） | 第四条合法入边＝P5b122 的 `$8330` 腿 |
| 分支→`ph$10318` | `ph$10315 bcc ph$10318` | 上游＝`script_flagset_jsr_830a` 的重试腿 |
| `JSR/JMP abs`→两址 | 无（0 站） | 16 位操作数匹配逻辑址 `$8318/$8332` 的站＝0 |
| `JMP (ind)` | 0 站 | — |
| 裸扫小端 `$8332` | 0 处 | 与 P5b122 §C10 一致 |
| 裸扫小端 `$8318` | `ph$2b12f`（physBank 21＝**奇 bank**，件里 `log:"$b12f"`＝该 bank 的逻辑窗是 `$A000-$BFFF`；前一字节 `$98`＝`tya`，`prevIsJsrOrJmp=false`） | 该窗内根本没有可寻址的逻辑 `$8318`，又不是 JSR/JMP 操作数位 ⇒ 纯字节巧合，不可当入边 |
| 异 bank 同址（不计入运动层） | `ph$18318`(bank12)/`ph$18332`(bank12)/`ph$08332`(bank4)/`ph$1c318`(bank14) | 见 §0.6；退休只进 `head_other`/`fine_other` |

## 5 通用口径（写给整条取证线，可证伪）
```
退休环笔数(onEnd 的"上一拍 post pc")  −  挂钩笔数(cpu.compiled[ph] 被调用)
  =  抢占假笔(入栈 pc 恰为该址的中断次数，IRQ/NMI 不分)      ← interruptSequence 不发 edge
   +  壳内直调(该址是 idiom 入口：壳循环 if(ph===entry) gen(c) 绕过表)
```
两项都可测。**`$8332` 不是 idiom 入口** ⇒ 第二项必须为 0，六带实测＝0（差值全额由第一项吃掉，`R_preempt_pair_*` 逐带相等）；
`$8318` 是 idiom 入口（`script_state_switch_8318`），但六带 `no_hook`＝0 ⇒ 壳内没有重入体首。
⇒ 引用任何"退休数 vs 挂钩数"之差，先按这两个可测项分账，剩下的才允许怀疑"第三条入边"。
分账完再看**前驱直方**：被抢占那一址的真退休，前驱是处理程序尾 `rti`（`via_hook_other→$ec26@ph$1ec26`），与假笔一一成对；
把这对当成"两条入边"会把一次中断数成两次执行。
（领域线 P5c52 的 `obsK/entK/execK` 三值差与本批同源：那边 `$9E38` 既是 idiom 入口又在抢占窗口内，两项都非零。）

## 6 口径与射程
- 六带窗口与 P5b123/P5b125 对齐（`tools/p126_run_all.sh` 唯一来源）；表由 `p126_summarize.js` 生成，账本不手抄。
- 挂钩语义＝"这条指令被编译派发执行"；编译模式派发粒度＝一条指令（`game/gen/dd2.prg.gen.js` 每条目单指令＋一次 `c.edge()`）。
- 退休环语义＝"上一拍 post pc"，**不等于**指令执行（§5 第一行）；本批所有"未经挂钩"的笔都已按该项分账。
- phys 严格：`head_other`/`fine_other` 按 phys 计，异 bank 同址不并集；X≡0 是读数不是假设。
- pokes 不经本通道（tape 写内存直接改 `ram`）；多 boot 带（l12 boots=3／bossinj boots=2）挂钩与中断包装均幂等。
- 中断计数 v3 起**跨 boot 累计**（与 `TOT.*` 同尺）。引用 `intr.intSeq`／`intAtFine*` 时注意：v2 旧件那两个数是"末段 boot"口径，两种口径不可混引。
- "全量"只用于无 cap 通道（领域线口径，本批三件量具无采样截断：环只影响 dump 深度，计数不截断）。

## 7 勘正（五处，随本批入库）
- **(a) `p122c` 细判侧死腿**：其腿条件 `p===FINE && prevPh===0x10332` 要求"下一条＝细判 且 退休指令＝细判"，
  自相矛盾 ⇒ `fine_edge` 恒 0（fuzz6000 现算 0 vs p122 的 18 笔）。`p122c` 的 `fine_pred`/`fine_predclass` **不可引用**；
  退休判据一律用退休地址。本件 v2 的判据即按此写。
- **(b) P5b122 §1c(d) 机理措辞作废**：原文"多出的那笔是细判指令经 span 内部（shell 直调）落体退休，
  没经过 `cpu.compiled[ph$10332]`" ⇒ 改：**中断抢占假笔**（§0.2/§5）。
  `shell 直调`作为机理仍成立，但只对 **idiom 入口格**成立（`idiom/shell.js:38` 的 `if(ph===entry) gen(c)`），
  管不到 `$8332` 这种体内地址；把它当通用解释会掩盖真因。C13/C19 两条恒等式本身不必改（它们只是命名并吸收这笔）。
- **(c) P5b125 的 cap 字段错名**：`p5b125_zp19_ledger.md` §0.2/§5 原写"KROWS 全量 2400 行/cap=2000"。
  现算：顶层 `cap:2000`＝逐格 zp 写样本上限（源码 `CAP`，跑批传 `--cap=2000`，工具缺省 200）；
  内核入口 KROWS 的截断是 `RCAP=400`（tools/p125_zp19_writes.js:46，同一常量管 `R_ROWS` 与 `KROWS`，
  件里露出的字段名是 `decision_reads.cap=400`）。⇒ 改为"**被采** 2400 行（六带各 400），
  占六带内核入口 144,445 笔的 1.7%，`x==[$19]` 恒等只主张被采行内"。checksums 已重生成。
- **(d) 本量具 v2 的 `INT_AT_FINE` 串尺（首跑自己跑红才暴露）**：它按"入栈的**逻辑** pc==$8332"计数，
  而假退休笔按 **phys**==`ph$10332` 判（phys 不合那笔退休落进 `fine_other`）。play1 首跑
  `identities_fail=[I7]`：`preempt=0` 对 `intAtFine=1`——那带里逻辑 `$8332` 的退休有 700 笔属别的 bank，
  其中一声中断的入栈 pc 落在别的 bank 上 ⇒ 记进逻辑计数却不产生 `ph$10332` 假退休。
  修法与后果见 §1/§3（`intAtFine8` 同尺比＋I10/I11/I12/I13＋逐笔 dump）；
  直接证人（`dumps[].why=="int_at_fine"`）：play1 f26019 `saved=$8332` 而 `sph=ph$18332`（bank12
  `slot_low_pair_fix_832f` 的 `jmp $833d`，`vec:$fffe`）。play_l12 更有 **6** 笔，逐笔直方图全落 `ph$18332`。
  突变 `intlogical`（把计数退回只看逻辑址）专门钉这条有牙。
  **首跑读数不引用**，但入库留底作"洞确曾存在"的证人：`evidence/p5b126_firstpass_play1.json`
  ＋`p5b126_firstpass_runs.json`（`checks_fail=[B_base_play1, R_preempt_pair_play1]`）。
- **(e) 同类洞一处：中断计数器在 `boot()` 里清零**，而 `TOT.*` 跨 boot 累计 ⇒ 多 boot 带
  （`play_l12` boots=3／`bossinj` boots=2）里 I7 是"累计笔数 vs 末段中断数"的错比；
  这两带恰好两边都为零，所以首跑是绿的——**绿色不等于该恒等式被检验过**。
  现算对照：play_l12 首跑 `intSeq=33132／intAtFine=0`（＝末段 boot 的数），v3 全带 `intSeq=187110／intAtFine=6`
  （六笔全在 `ph$18332`）——同一个量具、同一条带，只因清零口径不同差 5.6 倍。

## 8 未闭合（挂账）
1. 中断的入栈 pc 为何会落在运动管线边界上（帧相位/`$E0` 手柄 NMI 家族的产生侧）——本批只登记笔数、配对与返回边（`ph$1ec26`），不解释来源。定点那声是 **NMI**（`vec:$fffe`）。
2. `head_other` 只在带内 bank12 命中；bank2/bank14 同址在本批窗口内 0 笔，换带是否出现未取证。
3. `bit5`（`$003C,x`）仍缺正反样本（承 P5b10/P5b110），本批未触碰。

## 9 复算（六条命令，不依赖本批叙述；第 1/2 条是主读数）
```
cd implementations/js/games/doubledragon_js/workshop
bash tools/p126_run_all.sh /tmp/p126runX 6            # 六带，读 p5b126_b_*.json
node tools/p126_summarize.js --dir=/tmp/p126runX --out=/tmp/p126runX/runs.json --md=/tmp/p126runX/table.md
bash tools/p126_mut_all.sh /tmp/p126mutX 6          # 五条突变＋控制基线
bash tools/p126_battery.sh /tmp/p126mutX /tmp/p126mutX/battery.md   # 五格全部"✅ 捕获"
node tools/p126b_bypass_trace.js --tape=tapes/tape_fuzz_long.json --from=0 --frames=1410 --logfrom=1403
node tools/p126_static_inflow.js --out=/tmp/p126runX/static.json
```
第 2 条（summarize）的 `checks_fail` 必须为空（54 条判据）；第 4 条（battery）五格必须全部"✅ 捕获"，
控制基线 `base_fuzz6000.json` 的 `identities_fail` 必须为空；第 5 条（p126b）的 `fine8_events` 必须恰有一笔
`cls` 以 `bypass` 开头且 `dInt=1`、`intSaved=$8332@f1404`，其后紧跟一笔 `cls=via`、`dHook=1`；
第 6 条（static inflow，字段名一律按件里实际路径，别照散文猜）：
`verdict.jsr_or_jmp_abs_into=0`、`verdict.word16_on_jsr_or_jmp_operand=0`、
`byBank.fall["ph$10"]` 只含 `ph$10330`、`byBank.branch["ph$10"]` 只含
`ph$10315`(head)／`ph$1031d`／`ph$10324`／`ph$1032a`(fine)、`prgSha` 前缀 `f329de1e`、`prgBytes=262144`。
