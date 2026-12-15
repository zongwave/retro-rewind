# P5b105 · $BF..$C5 data 站下游用法（纯取证台账·零规则）

批次问题：**p104 名册里那 46 个 data 站，读走的值后来怎么样了**。
p104 闭合了「谁在读」，本批取反面——每个站装载进寄存器的值，其**首个直接消费/改写点**是什么。

**本批不落地任何规则**：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，
`implementations/rust/**` 零改动，golden／idiom／契约／p104 件一字未动，sabotage 零改动零 stage。
下面所有数字由 `evidence/p105_ledger_gen.py` 从三件 `p105_bf_downstream_*.jsonl` 现算。

## 0 口径与射程

* 站＝p104 流证过的指令边界（机器执行读数）；从**下一条**指令起按本机 SPEC 表线性走查
  （`a`＝绝对 3 字节、`c`＝累加器 1 字节——P5b14 勘正过 dec() 的同一条），预算 10 条。
* 装载值生命周期：`tax/txa/tay/tya` 仅当值在转移源寄存器才续跟（换名不断线）；
  值所在寄存器被别的指令改写＝`opaque_lost`；到消费点前遇到分支/rts/jmp/jsr/预算/未公开操作码 ⇒ 显式 `opaque_*`。
* 射程＝**静态直线前缀上的首个直接消费点**，不是运行期保证。两件套护住误读：
  amb 注记（本例程 span 内相对分支目标落进走查内点）三带 **123 行走查全 0**；
  跨带对账：同一 ip 在出现的每条带里类别与消费点一致（46/46，复算件第⑤腿）。
* 消费点之后值流向哪里（cmp 常量选中的分支做什么、表值被谁用）＝**本批射程外**。

## 1 三带总表

| 带 | data 站 | data 读 | 类别分布（站数） |
|---|---|---|---|
| fuzz | 40 | 20523 | `cmp`=26 `alu_acc`=5 `alu`=1 `index`=7 `opaque_cf`=1 |
| advL4 | 45 | 24404 | `cmp`=28 `alu_acc`=6 `alu`=1 `index`=8 `store`=1 `opaque_cf`=1 |
| play1 | 38 | 35478 | `cmp`=23 `alu_acc`=6 `alu`=1 `index`=7 `opaque_cf`=1 |

读加权（data 读笔数按类别归堆）：
* fuzz：`cmp`=11398 `alu_acc`=1476 `alu`=36 `index`=7610 `opaque_cf`=3
* advL4：`cmp`=16085 `alu_acc`=2191 `alu`=461 `index`=5657 `store`=1 `opaque_cf`=9
* play1：`cmp`=20659 `alu_acc`=2770 `alu`=246 `index`=11800 `opaque_cf`=3

## 2 逐站名册（46 ip 并集；n＝各带读笔数）

| ip | 装载 | 类别 | 消费点 | 换名续跟 | rout | n(fuzz/advL4/play1) |
|---|---|---|---|---|---|---|
| `ph$08011` | `lda $c1` | `cmp` | `cmp #$11` | - | stage_gate_e8bit_800e | 655/950/903 |
| `ph$081ff` | `ldy $bf,X` | `index` | `lda $8240,Y` | - | slot_restart_tail_81f2 | 34/61/69 |
| `ph$08265` | `lda $bf,X` | `cmp` | `cmp #$f` | - | slot_timer_preset_825c | 4/18/10 |
| `ph$0879a` | `lda $bf,X` | `cmp` | `cmp #$7` | - | state26_gate_876b | 3/3/- |
| `ph$088c5` | `lda $bf,X` | `cmp` | `cmp #$2` | - | pose7_bfstate_889d | -/1/- |
| `ph$088d5` | `lda $bf,X` | `cmp` | `cmp #$2` | - | pose7_bfstate_889d | -/18/- |
| `ph$08a69` | `lda $bf,X` | `cmp` | `cmp #$11` | - | slot_service_main_8a5d | 3/3/- |
| `ph$08aa1` | `lda $bf,X` | `cmp` | `cmp #$7` | - | slot_service_main_8a5d | 123/123/- |
| `ph$08d55` | `lda $bf,X` | `cmp` | `cmp #$c` | - | state13_flip_8d49 | -/1/- |
| `ph$08da9` | `lda $bf,X` | `cmp` | `cmp #$c` | - | state15_init_8d91 | 10/13/5 |
| `ph$08f0c` | `lda $bf,X` | `alu_acc` | `asl` | - | stream_pair_select_8f05 | -/27/68 |
| `ph$09344` | `lda $00bf,Y` | `store` | `sta $0446,X` | - | state28_partnerlock_9321 | -/1/- |
| `ph$0979f` | `lda $00bf,Y` | `index` | `lda $97b9,Y` | /tay | partner_gate_table_978a | -/2/- |
| `ph$0afc4` | `ldy $bf,X` | `opaque_cf` | `bcc` | - | substream_call_by_table_afc2 | 3/9/3 |
| `ph$0b117` | `lda $bf,X` | `alu_acc` | `asl` | - | substream_word_call_b10f | 6/13/18 |
| `ph$0b3cd` | `lda $00bf,Y` | `cmp` | `cmp #$1e` | - | object_state_predicate | 1598/2519/2791 |
| `ph$0b3e8` | `lda $00bf,X` | `alu_acc` | `asl` | - | pair_table_ptr_gate | 1442/2110/2612 |
| `ph$10248` | `lda $bf,X` | `cmp` | `cmp #$8` | - | script_cmd_8236 | 203/100/174 |
| `ph$106a3` | `lda $bf,X` | `cmp` | `cmp #$5` | - | slot_record_ptrs | 2540/3977/4535 |
| `ph$121e5` | `lda $c1,X` | `cmp` | `cmp #$1e` | - | main_slot_scan_a1d3 | 825/1244/1576 |
| `ph$1249f` | `lda $c1,X` | `cmp` | `cmp #$7` | - | slot_service_a470 | 3/5/2 |
| `ph$125d5` | `lda $c1,X` | `cmp` | `cmp #$f` | - | cam_dist_gate_a597 | 616/924/1471 |
| `ph$1292f` | `lda $c1,X` | `cmp` | `cmp #$f` | - | gate11_ladder_dispatch_a92f | 616/924/1471 |
| `ph$12f42` | `lda $c1,X` | `cmp` | `cmp #$11` | - | behave3_partner_hold_af3a | 1/-/1 |
| `ph$13126` | `lda $c1,X` | `alu_acc` | `asl` | - | behav_typestream_load_b126 | 6/9/18 |
| `ph$13152` | `lda $c1,X` | `cmp` | `cmp #$11` | - | behave8_flip_rearm_b13c | 9/4/3 |
| `ph$132e8` | `lda $c1,X` | `cmp` | `cmp #$c` | - | slot_classify_b2dd | 616/924/1471 |
| `ph$1350d` | `lda $c1,X` | `index` | `lda $b538,Y` | /tay | cooldown_reload_b506 | 9/11/18 |
| `ph$13551` | `lda $c1,X` | `cmp` | `cmp #$f` | - | pair_measure_setup_b54a | 11/16/24 |
| `ph$135ad` | `lda $c1,X` | `alu_acc` | `asl` | - | pair_measure_setup_b54a | 11/16/27 |
| `ph$135f8` | `lda $c1,X` | `cmp` | `cmp #$6` | - | pair_measure_setup_b54a | 11/16/27 |
| `ph$13636` | `lda $c1,X` | `alu_acc` | `asl` | - | pair_measure_setup_b54a | 11/16/27 |
| `ph$13653` | `lda $c1,X` | `cmp` | `cmp #$c` | - | class_adjust_sub_b653 | 11/16/27 |
| `ph$1371a` | `lda $c1,X` | `cmp` | `cmp #$2` | - | engage_state_net_b716 | 344/626/418 |
| `ph$1373b` | `lda $c1,X` | `cmp` | `cmp #$f` | - | engage_state_net_b716 | 57/204/284 |
| `ph$1383c` | `lda $c1,X` | `cmp` | `cmp #$2` | - | timer_pair_gate_b83c | 35/69/92 |
| `ph$1860a` | `lda $00bf,Y` | `alu` | `and #$1f` | - | record_type_mask_860a | 36/461/246 |
| `ph$18fcc` | `lda $c1` | `cmp` | `cmp #$c` | - | cmd_flag_reset_8fcc | 1/2/1 |
| `ph$18fdf` | `lda $c1` | `cmp` | `cmp #$c` | - | cmd_input_wait_8fdf | 1/2/1 |
| `ph$19311` | `lda $c1,X` | `index` | `lda $9430,Y` | /tay | slot_stream_spawn_92f7 | 3/5/2 |
| `ph$1abb0` | `lda $bf,X` | `cmp` | `cmp #$1b` | - | pace_gate_abb0 | 1123/1908/2129 |
| `ph$1e818` | `lda $00bf,Y` | `index` | `lda $eb23,Y` | /tax/txa/tay | collect_sort_entities | 3150/2254/4279 |
| `ph$1e91a` | `lda $00bf,Y` | `index` | `lda $e9a7,Y` | /tay | cmd_sprite_delta | 1979/1475/3243 |
| `ph$1e923` | `ldy $bf,X` | `cmp` | `cpy #$2` | - | cmd_sprite_delta | 1979/1475/3243 |
| `ph$1e931` | `lda $00bf,Y` | `index` | `lda $e9c4,Y` | /tay | cmd_sprite_delta | 957/754/2541 |
| `ph$1e99d` | `ldy $00bf,X` | `index` | `lda $e9a7,Y` | - | cmd_load_row_metric | 1478/1095/1648 |

## 3 消费形态读数

* `cmp` 站 29 个，全部对**立即数**比较；常量集合 {#$2,#$5,#$6,#$7,#$8,#$c,#$f,#$11,#$1b,#$1e}。
  常量落在该站**带内观测值域**里的站：`5/29` 个（值域只按带钉，不外推；没落进＝带内该比较从未相等，不代表带外行为）。
* `alu_acc` 站 6 个：值在装载后立即被 `asl` 改写（翻倍）——首消费即改写，改写后的流向在射程外。
* `index` 站 8 个：值经 `tay`/直接当索引用去查 ROM 表；被查表地址：$8240,Y, $9430,Y, $97b9,Y, $b538,Y, $e9a7,Y, $e9c4,Y, $eb23,Y。
* `store` 站 1 个（出现带：advL4）：`ph$09344` sta $0446,X ⇒ 值的生命周期从 zp 数组转到另一张表，后者属谁未取证。
* `alu` 站 1 个：`ph$1860a` and #$1f（掩码 #1f；掩码后值被谁消费＝射程外）。
* `opaque_cf` 站 1 个：`ph$0afc4`(substream_call_by_ta) ⇒ 值活着跨过条件分支，静态直线前缀看不到消费点；不猜。

## 4 验证链

* `tools/p105_bf_downstream.js` 三带件＝本台账唯一数字来源；A/B 两跑逐字节（runs.sh ②）。
* `evidence/p105_recount.py`：python 独立实现（自带 6502 表＋逐条与 SPEC 模式对账＋自带走查器）
  逐站复算 cls·cons·operand·branch 零失配＋站多重集⇄p104 名册＋跨带一致＋答案钉三带全中。
  （首跑抓到复算表四处模式错 `0xb6/0x96/0x94/0xbe`——表对账腿当场拦住，已按 SPEC 修正。）
* `evidence/p105_battery.py`：格=10 BASE=1 CAUGHT=9 VACUOUS=0 BAD=0
  （G1×3／G2×3／P×2／G0×1 全落在指定闸；ROM md5 钉 `b83eaf48d6047101ad604c830ba44e3a`。）
* 答案钉：逐带分类计数＋逐站 sha（含 vals）写死在工具里；漂移＝红。

## 5 本批不证明

* 不证消费点之后的下游语义（分支选的路、表值的用途、`asl` 翻倍后配对的加法）。
* 不证走查前缀在运行期一定被完整执行（amb 全 0 是注记不是证明；跳入点若存在也只覆盖 span 内相对分支这一族）。
* 不给任何领域命名；值域读数沿用 p104 的按带钉，本批未新增写入读数。
* 站数按带而异（40/45/38）＝带覆盖差；并集 46 不代表全集。
