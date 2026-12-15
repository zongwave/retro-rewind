# P5b102 $9B,x 三带读数台账（$009B..$00A1）

## 问题（一批一问）
领域线 D-9 挂账「$9B 在 fuzz_long／advL4 是否曾非零」无读数。本批三带双口径一次答完：
$9B..$A1（$9B,x 槽 0..6）的帧边界可见值与每一笔写入。

## 答案（三带一致）
- **指令级非零写＝0**：三带 3034 笔写（fuzz 655／advL4 1406／play1 973，na=0，pokeHit=0）
  全部 post=0——每一次对 $9B,x 的写入写的都是 0。
- **帧边界可见非零只出现在复位行**：帧末值向量采样（f=-1 复位行 7 单元＝0xFF）之后，
  三带全程帧末恒 0，末态全 0。采样行数＝2／带（f=-1 行＋首个全 0 行）。
- 合并口径：除 CPU 复位初值外，$9B,x 在三带所有可观测时刻恒 0。
- 边界声明：这是对三条带观测带的读数，**不外推**；「Y 坐标高字节在三带内从不进位/从不非零装载」
  是本批证据的准确表述，不写成一般性事实。

## 通道（双口径）
- 写通道：bus.write 封装，窗 $009B..$00A1；归属＝resolveAt 复算 ea＋ip 指令边界核（p101 [W] 口径一字未动）。
- 帧末通道：帧末值向量变化才落采样行（含 pokes 效果；pokes 走 m[a]=v 不经写通道，三带 pokeHit=0）。
- 通道件 G6：pokeHit=0 时写事件可按流序全量重放复现每条采样行与末态（重放腿无洞判据）。

## 站名册（dynIps 13/13/11；静态 31 址带内空转 24）
| ip | 宿主例程 | fuzz/adv/play1 |
|---|---|---|
| ph$09f60 | coord_offset_add_alt_9f4a | 252/689/418 |
| ph$09f94 | coord_offset_sub_alt_9f7e | 234/621/493 |
| ph$19484 | player_offset_tbl_add_945f | 98/63/0 |
| ph$09ffc | slot_record_copy_9ff5 | 52/0/46 |
| ph$1d7fb | zp_clear_dd_dead_d7f7（清零环） | 7/7/7 |
| ph$1062d | mov_accum_dispatch_8601 | 3/14/1 |
| ph$193a1 | slot_stream_spawn_92f7 | 2/2/2 |
| ph$1964a/1964c | player_spawn_init_95ad | 各 1/1/1 |
| ph$1967c/1967e | pair_midpoint_merge_9658 | 1,2/1,2/1,2 |
| ph$13f0e | prop_anchor_setup_bec7 | 1/3/0 |
| ph$1ef77 | attract_park_loop_ef1f | 1/1/1 |
| ph$0946c | state50_handoff_9423 | 0/1/0 |

大头＝`coord_offset_add_alt_9f4a`／`coord_offset_sub_alt_9f7e`——$9E38 运动内核尾部的
Y 轴 24 位加/减写回（`sta $009b,Y` 站 ph$09f60/ph$09f94）。与 R-MOVE-1 线交叉互证：
观测带内 Y 高字节写回恒 0（ADC 链未向高字节进位、减法未借位）。

## 方法勘正（本批增量，跨批引用注意）
1. **写形态表洞**：p101 的 WOPS/PAT 缺 rmw 的 zp,X 形态（0xf6/0xd6/0x16/0x56/0x36/0x76）——
   ph$1967e `lsr $9b,X` 暴露。本批三件已补齐；p101 件未动（其观测窗带内无该形态命中，读数不受影响）。
2. **0x99 `sta abs,Y`（SS.dec 标 md="B"）**：ph$09f60/ph$09f94 的真实写形态，p101 表亦缺
   （其窗内无命中）。补齐后资料项＝31 形态/31 址（仍是资料项，非名册；闭合靠动态两腿，口径同 p5b101）。
3. **runs.sh ②c 循环缺 `< "$BANDS"`**：空循环直冲 PASS、②d 缺件才暴露。已修——循环无输入
   重定向＝静默零迭代，这是脚本类量具的通用坑。

## 验收
- `bash evidence/p102_runs.sh /tmp/p102_acc` 六步 ALL STEPS PASS（流 A/B 逐字节×3 带）。
- 独立复算钉：`PASS 复算 $9B 写 3034 笔（指令级非零写 0）＋全链重放＋perSlot 双口径＋三带答案钉`。
- 电池钉：`格=7 BASE=1 CAUGHT=6 VACUOUS=0 BAD=0`（M1 ip 名册外→G3；M2 ip 未归属→G2；
  M3 cell 越窗→G1；M4 sta post+1→G4；M5 X 形态 X+1→G4；M6 采样行篡改→G5）。

## 零规则
不命名 R-MOVE-2／R-MOVE-3；`Game::tick()` 不接；implementations/rust/** 零改动；
golden／idiom／契约／已发表件一字未动；sabotage 零改动零 stage。
