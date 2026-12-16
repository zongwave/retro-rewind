# P5b110 台账：两站"无 JSR 现场"的真栈逐字节层图案（chimera 错位窗勘正；谱系统一归 bank7 `main_frame_loop_ed88`）

纯取证批次。零规则：不命名 R-MOVE-2／R-MOVE-3，`Game::tick()` 不接；`implementations/rust/**`、`specs/gamediff`、idiom、golden、契约一字未动；sabotage 区零改动零 stage。

## ① 口径

- 观测对象＝p108 名册里第 0 层不是 JSR 返回址的全部两站：`ph$121e5`（`main_slot_scan_a1d3`，p108 带内分类全 `stkwin` 825／1244／1576）与 `ph$1e923`（`cmd_sprite_delta`，全 `below8k` 1979／1475／3243）。钩装在比较站点 `ph$121e7`／`ph$1e925`；每事件取 SP＋栈页 16 字节窗＋ZP 快照＋十门增量（快照差分，非累计读数）。
- **chimera 勘正（本批核心）**：p108 的 16 位读数公式 `r1=st[1]|st[2]<<8`（`stk[k]=m[$0100+sp+k]`）在这两站读的是**错位半格窗**——门站的 PHA 字节数把窗从真返回址层挪开一字节。p108 站行 `spV/r1V` 与本批从原始栈字节的现算**逐字相等**（G2）恰是错位的镜像而非对齐的证据：等式是错窗读数的自洽。电池 M1（窗内两字节对调）红 G2＝该等式有牙的正对照。p108 §⑤ 的 r2/r3 同为 chimera，但跨层时恰有两处撞上真返回址（`121e5 r2=$FC5D`、`1e923 r3=$ED8E`）——这解释了 p108 里少数"看似合理"的数字为何没暴露错位。
- 真栈层图案的期望常数**全部现场推导自 ROM 字节**：JSR 压 `站点+2` 逻辑址；PHA 序由门站字节（$A1C8 `8a 48 98 48`＝txa/pha/tya/pha；$1FC52/$1E7A2 `ad ff bf 48`＝lda $bfff/pha）定；cmd 保存字节＝环 $1E871 `LDY #imm`＋两处 `INY` ⇒ imm+2＝$02。期望不硬编码结果（电池 M10/M11 证推导在承重）。
- 钩只在编译块入口生效（P5b12 派发口径）；pokes 不经通道；观测带＝2600／4200／6000 帧；`lg(ph)=ph>=$1C000? $E000+低13位 :（奇块 $A000／偶块 $8000)+低13位`。

## ② 两站真栈层图案与谱系（逐事件全带成立：vSp=0／vPat=0）

### `ph$121e5`（sp=$F6 恒定，全带 3645 事件无漂移）

| 层 | 来源（ROM 现算） | 带内读数 |
|---|---|---|
| `st[1]` | 门 $A1C8 `tya pha` 保存的 Y（进门现场） | 两形态 {0x34,0x1F}：play1 882/694，fuzz 529/296，advL4 1106/138 |
| `st[2]` | 门 `txa pha` 保存的 X | 恒 0x01（三带全部事件） |
| `st[3:5]` | 垫片 $FC52 内 `ph$1fc5b jsr $8003` 压 $FC5D | 逐事件命中 |
| `st[5]` | 垫片序 `lda $bfff/pha`（当前 PRG bank 低 8 位） | 恒 0x06（三带全部事件） |
| `st[6:8]` | bank6 `slot_sweep_preamble_8040` 之 `ph$18048 jsr $fc52` 压 $804A | 逐事件命中 |
| `st[8:10]` | bank7 `main_frame_loop_ed88` 之 `$EDC3 jsr $8020` 压 $EDC5 | 逐事件命中 |
| `st[10:]` | 复位初栈 | 0xFF 全事件 |

谱系：门 $A1C8（stub $10003 `jmp $a1c8`）← 垫片 $FC52 ← sweep $8048 ← **bank7 `main_frame_loop_ed88`@$EDC3**。

### `ph$1e923`（sp=$F9 恒定）

| 层 | 来源（ROM 现算） | 带内读数 |
|---|---|---|
| `st[1]` | 处理器 $1E90B 入口 `iny/tya/pha` 保存 Y@入口+1；环 $1E871 `LDY #0;INY` ⇒ 恒 $02 | 全事件 0x02 |
| `st[2:4]` | `collect_sort_entities` 之 `ph$1e85c jsr $e86c` 压 $E85E | 逐事件命中 |
| `st[4]` | `screenoff_records_e7a2` 序 `lda $bfff/pha` | 恒 0x06（三带全部事件） |
| `st[5:7]` | bank7 `main_frame_loop_ed88` 之 `$ED8C jsr $e7a2` 压 $ED8E | 逐事件命中 |
| `st[7:]` | 复位初栈 | 0xFF 全事件 |

谱系：处理器 $1E90B（环 $1E871 装载 Y）← $E86C ← $E7A2 ← **bank7 `main_frame_loop_ed88`@$ED8C**。

⇒ 两站"无 JSR 现场"是 p108 观测口径（错窗）问题，**不是谱系缺口**；两条谱系都终止于 P5b11 调度家族 `main_frame_loop_ed88`。morph 计数（层图案形态数）：`121e5` 三带皆 2（仅 Y 保存值两态），`1e923` 三带皆 1。

## ③ 门咬合·尾账·交错律

- a1d3 链四门 `stub=gate=sweep=shim` 三带恒等（788／540／835）。
- **每站全 10 计数 Σ+tail＝gateTot 三带全中**（recount 口径，比通道件只查链上子集更严）。尾账实例：play1 尾 `121e5` rec200/jsr108 600/ring1800/delta600；fuzz 尾 `121e5` 四门各 123（带内最后一次站命中在 f2105，此后 495 帧调度链照跑但不再抵达该站）；advL4 尾 0。
- 交错律（站命中⇄新环）：`x=0⇒gate≥1`；`gate=0⇒前击 x=0`；`x=1∧gate=1⇒前击 x=1`；`gate>1⇒x=0`。advL4 f3984 一笔 `g.gate=209` 落 `x=0`（新环多跳），合法；play1 全带 `gSum(gate)=788=gateTot`（尾 0）。
- cmd 链每事件恰 `delta=1`（play1 3243/3243）：站命中⇄环内每转一圈。

## ④ 证据结构与牙齿

- **JS 通道**（`tools/p109_noncall_channel.js`）G1..G6：G1⇄p108 名册互锁（budget/pokeN/cN）；G2 chimera 正对照（spV/r1V 逐字⇄p108）；G3 层图案/sp **硬断言**（首版只报不断，本批补牙）；G4 门咬合＋交错律＋Σ+tail；G5 序号封闭；G6 ROM 字节推导自检。三带 PASS，件三次复跑逐字同。
- **python 独立复算**（`evidence/p109_recount.py`）：ROM 现场推导＋chimera 现算＋全 10 计数咬合＋交叉⇄通道件；三带答案钉（cN／evSha／morph／bank 值域／Y,X 值域／r2V,r3V 哈希／gateTot／尾账）逐字命中。
- **变异电池**（`evidence/p109_battery.py`）：**BASE1 CAUGHT12 REGISTER2 VACUOUS0 BAD0**。G2×1、G3×4、G1×2、G4×2、G5×1、G6×2；REG1/REG2 卸闸归因（r1V 牙专属 G2、交错律牙专属 G4）。
- 流件确定性：play1 6000 帧独立重跑与首跑**逐字节同**（evSha 8fa1ec809b5746f8 两跑一致）。
- 验收：`bash evidence/p109_runs.sh` 五步全过；`evidence/p109_checksums.txt` 自对账。

## ⑤ 三带读数

| 带 | 事件 ev | evSha | cN `121e5` | cN `1e923` | gateTot（四门／rec／jsr108／ring／delta／nestA／nestD） |
|---|---|---|---|---|---|
| tape_play1 | 4819 | 8fa1ec809b5746f8 | 1576 | 3243 | 788×4／1503／4245／15276／3243／1168／0 |
| tape_fuzz_long | 2804 | e9262de4c3da4de7 | 825 | 1979 | 540×4／1231／3041／10415／1979／769／0 |
| tape_advL4 | 2719 | 3a15a50d2882e0c6 | 1244 | 1475 | 835×4／950／2138／7229／1475／456／19 |

## ⑥ 未证·边界（不带的结论）

- 门 $A1C8 里 `$3E,X` 索引格的语义、Ysave/Xsave 的玩法含义、bank 字节除 `lda $bfff` 单径外的来源——均不归属本批。
- 本批**不构成任何派发门主张**；`main_frame_loop_ed88` 如何决定进入这两条支路属 P5b11 调度线，未闭合。
- 两站谱系闭合**不外推**为"全名册站第 0 层都已闭合"——p108 其余站的 JSR 归属沿用 p108 证据。
- p108 台账正文一字未改（历史读数保留）；其 `stkwin/below8k` 两类语义以本批为准读作 chimera。R-MOVE-2／R-MOVE-3 不命名；`Game::tick()` 不接。
