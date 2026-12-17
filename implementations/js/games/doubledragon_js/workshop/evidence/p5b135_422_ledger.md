# P5b135 `$0422` 站点钩正对照 ＋ bus.write「盲区」否证 ＋ advL4 带语义勘正

## 0 量具自查（v1 作废，未入库）
- p135 v1 与 p134 同样用 `w.addr/w.value` 读 poke，而本仓全部 tape 的 `pokes[].writes` 是 `[addr,val]`
  数组对 ⇒ poke 全部静默丢失（实际写进 `ram[0]`，`undefined&0xffff=0`）。
- v1 的 advL4/L06 打印「全带 `$0422` 恒 0、`ph$194e7` disp=0」＝仪器伪象，非机器读数；v1 件未入库，
  v2（schema `dd2-p5b135-inc422-sithook/v2`：poke 双形态归一＋写后校验＋`pokeApplied/pokeBad`＋
  帧末 `changes` 账）为终件。
- 同族 bug 审计面：`grep w.addr tools/*.js` 全仓仅 p134/p135 两件。p134 三复位窗
  （L06 [25900,26600)／play_l12 [48384,49084)／bossinj [34014,34714)）经核**窗内 poke 均 0 笔**
  ⇒ 其「boot 三站＋窗内零写手」结论不受影响；受影响面＝p134 advL4 那次运行与账 §3 盲区句（本批 §3 勘正）。

## 1 带语义勘正：advL4 ＝ 12-poke 跳关带
- `tapes/tape_advL4.json`：pokes 12× `[$34=$01]` @ f6334/6651/6968/8185/8802/9119/9436/10053/10370/
  10687/11004/11321；frames 60000；resets []。
- v2 读数（窗 [2500,13700) passthrough）：`$0422` 递增 12 次 0→12，帧号
  6351/6668/7933/8583/8819/9136/9786/10077/10388/10704/11021/11338，与 poke 一一配对、严格单调；
  poke→INC 延迟 17 帧×8＋{24,350,398,965}（低频 guard 调度相位口径，recipe §0；三笔长延迟未站点级归属，见 §4）。
- 平台读数：f11338 起 `$0422`=12 恒定至带尾 f13650。12＝TBL-94E4[1]=$0C（advance_findings §1.3）；
  「到 $0C 改走 `$35|=$04` 停等支」是 §4.3 静态预测，本带平台＝其相容读数，支选择本身无站点级证据。
- 勘正：p5b134 段②「**advL4** 过关链 INC $0422」的带名系我方转述错——advance_findings §1/§2 的观察带
  ＝ tape_advance_p1（play1＋2 poke，f4000/f5500）。

## 2 站点钩口径正对照（p135 v2，cpu.compiled 块入口层）
- advL4：`ph$194e7`（`stage_advance_94a7` span2 起点）disp=12／chg=12；帧末 changes=12；三组逐帧相等。
  壳入口 `ph$194a7` disp=72／chg=0 ⇒ 壳派发≠INC（60 次入口未达递增块），归属须落块入口。
- advance_p1 配方带（窗 [3900,7500) passthrough）：`ph$194e7` chg=2 @ **f4418/f5618** ＝
  advance_findings §2 golden 帧号逐字复现（帧前置 poke 相位同口径）。
- L06 控制窗（窗内 0 poke）：stage_advance 各站 0；changes 仅 2＝boot 帧 0→255→0。
  255＝machine 复位帧 RAM 填充、不经 bus.write（p134 census 对该笔零行＝相容证人；来源未归属，§4）。
- ⇒ p5b134 段②「站点钩正对照待补」闭合。

## 3 ★否证：bus.write 口径对 `INC $0422` 可见（p135b 正对照重跑）
- `tools/p135b_w422_buswrite_trace.js`（p134 的 poke 勘正 fork；p134 旧件旧文一字不改不删）同窗同模式：
  census 新增站 **`ph$194ea` n=24**＝每帧 2 行（同值写回＋递增进位＝6502 RMW dummy write 双笔）×12 帧；
  `ph$194ea`＝写后 PC 口径（`inc $0422` 起始 `ph$194e7` 三字长；先例＝「$9F41 是写指令执行完之后的 PC」）。
- bus.write 口径的 changes 集合与 sithook 帧末 changes 集合 **12/12 逐帧相等**。
- ⇒ p134 账 §3「idiom 编译壳直写 bus.mem 不经 bus.write ⇒ INC $0422 在本口径不可见」**不成立**：
  当年 census 零命中的真因＝poke 格式 bug 丢配方（v1 运行带内本就零推进），不是口径盲区。
  「壳直写不过 bus.write」降格为「对特定指令降低成立与否需逐站实测」，不得当全链口径盲区引用。

## 4 登记未闭合
- 三笔长延迟（965/398/350 帧）无站点级归属；只有 guard `far_dispatch_8825→$8849` 低频调度相位口径。
- `$0422` 到 $0C 的支切换无站点级证据（静态预测＋平台读数）。
- 复位帧 RAM 填充 255 的写者未归属（只登记「非 bus.write」）。

## 5 件与复跑
- 新量具：`tools/p135_inc422_sithook.js`（v2）；`tools/p135b_w422_buswrite_trace.js`（fork 自 p134，旧件不动）。
- 读数：`evidence/p5b135_422_advL4.json`／`p5b135_422_advL4_buswrite.json`／`p5b135_422_L06win.json`／
  `p5b135_422_advancep1.json`；校验和 `p5b135_checksums.txt`（含两把量具字节）。
- 复跑：`node tools/p135_inc422_sithook.js --tape=tapes/tape_advL4.json --from=2500 --frames=11200 --mode=passthrough --out=…`
  （余三跑同形：L06 25900/700/idle；advance_p1 3900/3600/passthrough；buswrite＝p135b 同 advL4 参数）。
- 零规则：不命名 R-MOVE-2/3、`Game::tick()` 不接；`rust/**`／`specs/gamediff/**`／`tapes/**`／`idiom/**`／
  `machines/**` 零触碰；旧 evidence 零改动（只新增 `p5b135_*`）；sabotage／swashbuckler 零改动零 stage。
