# P5b165 主窗写事件的来路：谁调用含角色站的例程（上游调用归属）

带＝pause(3600f,b1)／over(20300f,b1)／bossinj(60000f,b2,reset@34214)。仪器＝tools/p165_gate_upstream.js（bus.write 钩 $0734..$0737，当场取栈 off=1/3/5 三帧、stored-2 处解码验 JSR），汇总＝dd2-p5b165/v1。

## ① 每站归属形态（d=1＝首个 jsr 帧落块内；块外入＝栈顶是 jsr 但落别处；无 jsr 帧＝三帧栈顶解码非 jsr）
- pause（386 笔，U3 ⇄p164 逐站相等）：
  - ph$14164（set）：jsr 块内 —；块外入 —；无 jsr 帧 80。
  - ph$14183（initfill）：jsr 块内 ph$14059×4 ph$14063×24；块外入 —；无 jsr 帧 0。
  - ph$1450d（clear）：jsr 块内 ph$1409a×16；块外入 ph$14232→8245×64；无 jsr 帧 0。
  - ph$146d8（lower）：jsr 块内 ph$145ad×112；块外入 —；无 jsr 帧 0。
  - ph$1471d（raise）：jsr 块内 ph$145df×82；块外入 —；无 jsr 帧 0。
  - ph$1fd7d（bootfill）：jsr 块内 ph$1ed42×4；块外入 —；无 jsr 帧 0。
- over（4407 笔，U3 ⇄p164 逐站相等）：
  - ph$14164（set）：jsr 块内 —；块外入 —；无 jsr 帧 986。
  - ph$14183（initfill）：jsr 块内 ph$14059×4 ph$14063×24；块外入 —；无 jsr 帧 0。
  - ph$1450d（clear）：jsr 块内 —；块外入 ph$14232→8245×785；无 jsr 帧 0。
  - ph$146d8（lower）：jsr 块内 ph$145ad×1302；块外入 —；无 jsr 帧 0。
  - ph$1471d（raise）：jsr 块内 ph$145df×1302；块外入 —；无 jsr 帧 0。
  - ph$1fd7d（bootfill）：jsr 块内 ph$1ed42×4；块外入 —；无 jsr 帧 0。
- bossinj（7130 笔，U3 ⇄p164 逐站相等）：
  - ph$14164（set）：jsr 块内 —；块外入 —；无 jsr 帧 1518。
  - ph$14183（initfill）：jsr 块内 ph$14059×8 ph$14063×84；块外入 —；无 jsr 帧 0。
  - ph$1450d（clear）：jsr 块内 ph$1409a×172；块外入 ph$14232→8245×1262；无 jsr 帧 0。
  - ph$146d8（lower）：jsr 块内 ph$145ad×2169；块外入 —；无 jsr 帧 0。
  - ph$1471d（raise）：jsr 块内 ph$145df×1909；块外入 —；无 jsr 帧 0。
  - ph$1fd7d（bootfill）：jsr 块内 ph$1ed42×8；块外入 —；无 jsr 帧 0。

## ② 静态候选 ⇄ 动态证实（U4：被归属站点全部在静态入边表内；表由 ROM 全图 jsr/jmp abs 扫描现算，6 条）
- 已动态证实的入边（三带并集按站点）：clear←jsr ph$1409a(→$8503)；lower←jsr ph$145ad(→$86d0)；raise←jsr ph$145df(→$8712)；initfill←jsr ph$14059/ph$14063(→$8179)；bootfill←jsr ph$1ed42(→$fd6e，固定 bank 坐标)。
- 未证实项如实登记：set 站 ph$14164 三带无一笔 jsr 入边（栈顶是 nop/cpx/ram 帧）＝存在非 JSR 入边（分支/jmp 进块头），块头 ph$14116 上方有 lda/bpl 类分支入口——本批不指认具体入口；clear 站另有 jsr ph$14232(→$8245) 的块外入——落点不在 clear 块内，归属未证，不写成 clear 的第二调用方。

## ③ 判据
- J4：producer/static/tape sha＋帧/boots/带标签对账。
- U1：逐事件从键里 f1 帧独立复算归属——jsr 站字节⇄ROM 图像逐字节、助记符⇄解码、landing 按坐标系公式重算；d=1 ⇒ 复算必落块内，d=-/3/5 ⇒ f1 必不落块内。f2/f3 的归属只有仪器读过（键里只存站点址），登记为仪器独享。
- U2：prev→val 从键逐事件重过角色律全过 ∧ lawBad 空。
- U3：每站事件和⇄p164 nMain、X 直方逐格相等、Σ⇄writesMain（跨仪器闭合）。
- U4：被归属的每个 jsr 站必须出现在静态入边表——仪器发明静态不可达的调用站即红。

## ④ 射程与不裁决
- 归属答的是"写发生在谁的调用帧里"，不裁决调用方例程的领域语义；不给例程命名。
- d=-/3/5 中经 f2/f3 成立的归属未经复算（键不存其字节现场）；set 站的非 JSR 入边入口未指认；块外入 ph$14232 的语义未证。
- 三带 d=3/5 零样本（f2f3 列全 0）⇒ U1 经 f2/f3 成立的归属今天没有正例，该腿有牙但未被样本走过，如实登记。
- clear 站的 jsr ph$1409a 入边读数逐带不等（pause 16／over 0／bossinj 172）——over 带内该路径零到达是带读数，不是"over 不存在这条调用边"。
- U4 对 jsonl 单点突变不可击红（任何字节为真的入块 jsr 必在静态表内，U1 会先红）——它的牙面向 summarize 侧公式/扫描器改动与仪器归属的交叉对账，电池不覆盖，如实登记。
- 观测带=三带；未跑的带没有读数。不发规则，R-MOVE-2/3 不命名，`Game::tick()` 一字不接。

## ⑤ 判据电池
- 电池件＝evidence/p165_mutate.json（sha 4b1eaa74c197…）：BASE 绿 + CAUGHT 15 + GREEN 4 + MISS 0 + WRONGGATE 0 + BAD 0。
  - R1 RED→CAUGHT（want J4／got J4）：meta.tapeSha 换假 sha
  - R2 RED→CAUGHT（want J4／got J4）：meta.producerSha 换假 sha（仪器换件即红）
  - R3 RED→CAUGHT（want J4／got J4）：tail.frames +1（⇄meta.frames 失配）
  - R4 RED→CAUGHT（want J4／got J4）：tail.boots +1（≠resets+1）
  - R5 RED→CAUGHT（want J4／got J4）：tail.band 改名（≠meta.band）
  - R6 RED→CAUGHT（want U1／got U1）：set 站无 jsr 帧事件谎称 d=1（f1 复算不落块内）
  - R7 RED→CAUGHT（want U1／got U1）：lower 站块内 jsr 谎称 d=-（f1 复算明明落块内）
  - R8 RED→CAUGHT（want U1／got U1）：f1 字节 20 d0 86→20 d0 87（≠ROM 图像）
  - R9 RED→CAUGHT（want U1／got U1）：f1 目标 86d0→86df（landing 复算出块）
  - R10 RED→CAUGHT（want U2／got U2）：raise 站 prev 改成与 val 同值（位升律违例）
  - R11 RED→CAUGHT（want U2／got U2）：lawBadN=1
  - R12 RED→CAUGHT（want U2／got U2）：lawBad 添一条（非空即红）
  - R13 RED→CAUGHT（want U3／got U3）：lower 站某事件 n−1（站和⇄p164 nMain 破）
  - R14 RED→CAUGHT（want U3／got U3）：initfill X=15 挪成 16（X 直方⇄p164 破）
  - R15 RED→CAUGHT（want U3／got U3）：bootfill X=fa 挪成 fb（X 直方缺格）
  - G1 GREEN→GREEN（want -／got U3）：正对照：只改 ctx 帧号（不承重）
  - G2 GREEN→GREEN（want -／got U3）：正对照：meta+tail 带标签一起改名（一致性判据不误伤）
  - B1 GREEN→GREEN（want -／got U3）：已声明盲区：追加行不该被判据逮住
  - B2 GREEN→GREEN（want -／got U3）：已声明盲区：tail.evs 是仪器自报计数，summarize 不核 Σn==evs
