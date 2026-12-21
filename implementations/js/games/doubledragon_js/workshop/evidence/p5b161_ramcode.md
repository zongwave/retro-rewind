# P5b161 零页蹦床 $07f0/$07f3：谁装、谁补、去向何处

带＝pause(3600f,boots1) / bossinj=p5b113_tape_bossinj_s3(60000f,boots2,reset@34214) / over=tape_gameover(20300f,boots1)。
仪器＝tools/p161_ramcode.js（编译档+bus.write 钩+逐指令窗口哨兵），汇总＝tools/p161_summarize.js（dd2-p5b161/v1）。

## ① 蹦床本体与执行
- `$07f0: 8d <port> 40`（sta $4000+port＝MMC3/扩展口写）＋`$07f3: 60`（rts）。
- 执行笔数（RXE）：pause 11067／bossinj 225721／over 103263；$7f0 与 $7f3 逐带相等（rts 紧随 sta）。
- 唯一入口＝`jmp $07f0`（ph$1484e）尾跳式，ENTRIES 的 callers 每带只有该一站且笔数＝执行数。
- 恒等三方（L2）：ENTRIES[$7f0]＝CTRL(按目标)＝RXE[$7f0] 三带全等；CTRL 目标集合＝{$7f0} 单点；区内在体 jsr 恒空。

## ② 安装方＝ROM 例程 ph$14186..$14195
`ldx #$e0` → 16 条 `sta $071f,x`（ph$14180，清零页 $07f0..$07ff）→ `lda #$8d/sta $07f0`(ph$14188) → `lda #$40/sta $07f2`(ph$1418d) → `lda #$60/sta $07f3`(ph$14192) → rts。
- 整组执行＝先清后装：装载 ph$14188/1418d/14192 与清零 ph$14180 逐带笔数相等（7/23/7）；清零环 16 格同数。
- 逐 boot：bossinj boot1=16 次、boot2=7 次（复位重建＋带内反复重装）；每 boot 至少装一次由 L4 boot 键集合断言。
- 两仪器互钉（L4）：解码侧三站笔数＝bus 侧值直方 `$7f0=8d/$7f2=40/$7f3=60` 笔数，三带全等。
- 终态三带 regionFinal 均 `8d .. 40 60`；每 boot 首见窗口∈{全 ff, 全 00}（复位极性不裁决）。

## ③ 补丁方＝每次执行前改写端口号 $7f1
- ph$14840 `sty $07f1`（8c f1 07）＋ ph$14848 `sta $07f1`（8d f1 07）。
- 恒等（L3）：两站之和＝执行数，三带全等（pause 10109+958=11067；bossinj 206537+19184=225721；over 91367+11896=103263）。
- 即：蹦床体 $7f0/$7f2/$7f3 固定，端口号逐次由调用侧写入 ⇒ 一次 sta 写 $4000+Y/$4000+A 语义的口。

## ④ boot 清零的解码侧盲区＝窗口哨兵独有通道
- f4 处 16 格 ff→00 的写手指向 ph$1fd7b `sta ($04),y`（md=J 间址）；bus 侧记 ph$1fd7d 各笔（pause 16 笔＝16 格，bossinj 32＝2×16）。
- 本工具解码口径有意排除 I/J（同 p160）⇒ 解码侧看不见它；bus 钩在 boot() 前装好仍抓到 ⇒ 窗口哨兵+bus 是唯一通道。印证 P5c82⑨「ph$1fd7b 是间接存储证人」。只登记不判。

## ⑤ 无 JS 直写
三带所有窗口变化均可归到 bus.write 站点（busSites 全量发布，无 topN 截断）⇒ 无编译档/idiom 直写 mem 进该区。

## ⑥ 区间口径复现钉（L5）
perTargetRam 的 ramArrivals ⇄ p5b160_access.json 已发布值逐格相等（pause 10 落点/boss 12/over 12）。
★口径警示：p160 的 ramArrivals 是 **CAP=400 截断后**的观察值，不是绝对笔数（bossinj 区内未截断=352，截断口径=77=各落点之和）。
fork 该区间机件必须连 `cur.n++`＋`if(cur.n>=CAP) closeCur("cap")` 一起搬——本工具首版丢这两句，L5 当场报红（$b08a 66 vs 16）后修复。

## ⑦ 仪器自纠（三条引用 bug + 一条 fork 缺陷）
- R1：ST.dec 对 md="a/A/B" 不发 abs 字段 ⇒ 操作数必须从 prg 字节现读（装载站 16→27）。凡 fork 此 idiom 的读者都中招，含任何复用同类解码假设的下游。
- R2：p160 的 opc 在 ph<0 时取 m[prevPc]＝上一条的 opcode；全局段改用 m[curStart]（opcHere）。区间机件保持原口径逐字保留，两套口径分开。
- R3：busSites/busVals 首版 top20 截断遮掉低计数站点，曾致「无通道写入蹦床字节」误判；v2 起全量发布。
- R4：fork 丢 CAP 截断（见 ⑥），被自家 L5 钉逮住。

## ⑧ 登记不承重
- `$7fe/$7ff`＝jmp 操作数拼装载体：ph$1402f/ph$14171 `sta $07fe`、ph$1fc20 `sta $07ff`（值呈栈字节样）；ph$14032 `ldx $07ff`。
- 窗口明细 WCH 只存前 400 条（三带全部溢出），计数以 byAddr/busVals 为准；`$7f0` 窗口变化＝2×装载（00↔8d 成对翻转）。
- pokeRegion 三带＝0（无植入写落该区）。

## ⑨ 突变电池（pause 带，10 格全 PASS）
装回缺陷验红：kill-rxe/ctrl-drift/entry-callers-lost→L2；patch-sum-short→L3；bus-install-drift/boot-key-empty→L4；ram-pin-drift/cap-truncation-lost→L5。
登记面确认无牙：wch-inflate-noop 必须不红（窗口计数不参与判据）。正对照 green-nonload（只动 WCH 帧号）必须绿。
