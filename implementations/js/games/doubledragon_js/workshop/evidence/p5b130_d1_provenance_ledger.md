# p5b130 —— $00d0/$00d1 写手归属 ＋ scenestream 末次调用 ＋ range test（$A1A3）预测律 ＋ $0653..$065a 名册

批次：P5b130（JS 取证线）。零新增规则：R-MOVE-2/3 不命名、`Game::tick()` 不接、不落 Rust 事实。
本批范围＝p5b129 账本 §8 的四项：§8.1 `$00d0/$00d1` 写手归属；§8.2 scenestream 末次调用帧；§8.4 range test `$A1A3` 预测律＋$FF 支可达性；§8.5 `$0653..$065a` 名册对账。

## ⓪ 件与口径

- 量具：`tools/p130_d1_writer.js`（bus.write/bus.read 双通道＋站点钩＋二级归因：pc 后沿唯一内存站才认，amb=0/0）；静态：`tools/p130_static.js`（5/5 逐字节断言 PASS）；对账：`tools/p130_summarize.js`（名册 **ROSTER OK**，roster_violations=[]）。
- 静态基线：prg sha256 `f329de1e2653499221dc4d14d0e8b1040fee87bda4daccf6098b316a1a024fe2`。
- 六带：play1 0/60000、advL4 0/60000、play_l12 0/100000、L06 2600/57400、bossinj 23849/36151（`--mode=idle`）、fuzz_long 0/20000；join 输入＝`evidence/p5b129_s_*.json`。
- 基线：六带 fail=0（恒等式 I1..I16 全过）、rt_pred_mismatch=0、join_bad=0。L06 join：theirsCalls 726 == oursE0 726、bad=[]。
- 观测格：`$00d0/$00d1`＋`$0653..$065a`。pokes 六带从未触及观测格（pokeTouch=0，逐带核实）。

## ① 静态取证（调用普查）

- `JSR $A1A3` 恰两站：`ph$0a12b`（walk 尾）／`ph$0a200`；`JSR $A20F` 恰一站：`ph$0a0e8`；`JSR $A0E8`／`JMP $A0E8` 全 PRG 均 **0 站** ⇒ `$A0E8` 唯一入边＝modegate 尾（`ph$0a0e1` `LDA $0422; CMP #6; BNE`，mode==6 落穿 `JSR $A20F`→walk）。
- `$A1F9` 家族入口＝`ph$0a0de` 的 `JMP $A1F9`（静态恰 1 站，JSR 0 站）：该 JMP **六带零执行** ⇒ 家族整体带内未执行。
- `$A1A3` range test 逐字节断言（33 B）：A=`$19&0F` 槽号 ×4 索引 `ph$0a1c7` 起 4B 表项（lo=P[+0]|P[+1]<<8，hi=P[+2]|P[+3]<<8）；两次 SEC/SBC 16 位比较；**CLC ⇔ lo ≤ ($d1:$d0) < hi**。表项 10 组（n=0:368..528、n=1/2:336..528、n=3:0..192 … n=8:0..8），相邻 lo/hi 无交叠标记（overlap='-'）。
- 字面巧合普查：`e8 a0` 字节对全 PRG 15 处（前字节 04×14／01×1），均非控制流（与 JSR/JMP $A0E8=0 一致）；`$A1EF` 起 10 字节登记＝[04 05 06 0a 0b 0c 0d 0e 0f 10]（只登记未解释）。

## ② §8.2 scenestream 末次调用帧

| 带 | walk 入口=E0 | 末次帧 | RT 入口 | 末次 RT 帧 |
|---|---|---|---|---|
| L06 | 726 | f5050（此后整带静默） | 45 | f3968 |
| advL4 | 3 | f9784 | 1 | f9781 |
| play_l12 | 3 | f9115 | 1 | f9112 |
| play1 / bossinj / fuzz_long | 0 | — | 0 | — |

- 恒等链（I7a/b/c＋I8，逐带）：`tail_pass_mode6 == walk_entries == early_c0_cont == e0_hits`（L06 全 726；tail_hits=38074 为 modegate 触达）。早退（c1 RTS 支）六带 **0**。
- L06 末次入口 f5050 后 modegate 仍在落穿计数但 mode≠6——「末次调用」是派发条件消失，不是 modegate 停转。

## ③ §8.1 `$00d0/$00d1` 写手归属

- 主写手族（在用带逐帧写）：
  - `player_pos_orchestrate` `ph$1da29 sta $d0`/`ph$1da2d sta $d1`：play1 14352／advL4 23816／play_l12 38158／L06 23488／fuzz 4817（六带俱在）。
  - `cam_view_bounds_clamp_dd8d` `ph$1ddd8/1ddde`：play1 7742／advL4 2571／play_l12 10795／L06 5262／fuzz 412。
  - `stream_clamp_to_bounds` `ph$1e019/1e01f`：advL4 10865／play_l12 9616／L06 9528；play1、fuzz **0**（＝scenestream 活跃带才写，与 §②一致）。
  - `boot_scroll_init_c020` `ph$1c0e7/1c0ef`：256×boot 数（play1 512／advL4 1792／play_l12 2048／L06 512／fuzz 256）。
  - `stage_param_snapshot_956f` `ph$1957e sta $00d0,Y` 在用（play1 4／advL4 28；静态不可判定类 zp,Y）。
- bossinj（idle）另套：`slot_scroll_tick_8020` `ph$10044/1004a`＋`ph$10064/10067`（各 2022）；`scroll_park_run_cf3c` `ph$1cf5b/1cf60`＋`ph$1cf7b/1cf7f`（各 601）。
- 静态不可判定类（具名登记，不并集）：
  - `ph$1d9f5 lda $d0,X / ?(zX)`（`player_pos_orchestrate` zp,X 拷贝环）＝**$00d0 头号读者**：play1 43614（读数全 `00`）；advL4 72006。
  - `cmp_pair_ind_y_8958`（`ph$18958/18961`）／`slot_pair_match_8990`（`ph$18991/18997`）：advL4 12860/12131、L06 7704/7300（?(zX) 与 strict 双键并列）。
  - `page4_fill_shift` `ph$1fd7b sta ($04),Y` 间址写：8/带；`zp_clear_dd_dead_d7f7` `ph$1d7fb sta $00,X`：2/带。
- 结论（本批射程）：观测带的 `$00d0/$00d1` 写入全部归属到具名写手＋上列不可判定类；「谁写」闭合，「写值语义」不在本批。

## ④ §8.4 range test `$A1A3` 预测律

- 47/47 预测＝实际（L06 45＋advL4 1＋play_l12 1，调用站均 `ph$0a12b`）；出口全 `"in"` ⇒ walk 呼叫从不经 SEC 出口：`walk_call_sec=0`（I13），其下游 `$FF` 支 T1 腿 `ph$0a156` **t1_ff_leg=0**（I12）——两读数是「$FF 支带内不可达」的直接证人，互为独立腿。
- LASTVAL 交叉 47/47（I11：RT 时刻 `$d1:$d0` == 写手通道 LASTVAL）。
- hi 腿（out_above_or_eq）**带内零样本**＝DECLARED-NOGRIP：`ignore_hi` 突变 fail 为空、无牙，如实登记为待证否声明。打破条件：出现 ($d1:$d0) 越出被检表项区间的带（walk 槽实测停 n=2 项 [336,528) 内）。

## ⑤ §8.5 `$0653..$065a` 名册

- ROSTER OK：动态确切形态站⊆静态名册，违例 0；zp,X／间址／哑读入「静态不可判定类」另行登记（summary.static_open_classes）。
- 同步写：`ph$0a13e sta $0653,Y`（`scenestream_walk_a0e8`，落格 `$0654`，n=45，vals 06..0a）与 `ph$1b5e8 sta $0653,X`（`scene_mode6_service_b5b9`，落格 `$0654`，n=45，vals=前者|0x80）**45/45 逐笔同步**、same=0；同 routine 另有 `ph$1b62b` 写 0（n=23）。
- boot：`ph$1c033 sta $0653,Y`（`boot_scroll_init_c020`）清 0×10；loader：`ph$0a0b0 sta $0653,Y` advL4=30。
- attract gate `ph$1b127` 六带**零读零写**（名册在册、带内无样本）⇒ 电池读者靶改 `ph$1b5bb`（`scene_mode6_service_b5b9`，L06 1452）。
- 读者分布样例：`scene_svc_countdown_b99d` `ph$1b99f lda $0658,X` L06 2178；`scene_mode9_service_b266` `ph$1b268` advL4 765／play_l12 15。`sta` 的读相登记 role=dummy。
- r_ext：`//e monitor pc=$fd7d` 开机自检扫读 `$0653..$065a`，8 笔/boot（play_l12 3 boots＝24），白名单登记、不归任何 routine（I6 计入）。

## ⑥ 电池（`tools/p130_battery.sh`，产物 `p5b130_battery.md`）

BASE：六带全绿（fail=0、rt_pred_mismatch=0）。

| 突变 | 靶 | 期望 | 实得 | 判定 |
|---|---|---|---|---|
| `thr_off1` | L06 | I16 | I16_pred_zero | CAUGHT |
| `predict_flip` | L06 | I16 | I16_pred_zero | CAUGHT |
| `skip_first_e0` | L06 | I7c | I7c_cont_eq_e0 | CAUGHT |
| `reader_skip_top` | L06（`ph$1b5bb`） | I6 | I6_r_site_sum | CAUGHT |
| `value_from_post_only` | fuzz_long | I3 | I3_w_pre_chain | CAUGHT |
| `ignore_hi` | L06 | DECLARED-NOGRIP | 空 | CAUGHT（按声明） |

SUMMARY BASE_RED=0 **CAUGHT=6 MISSED=0**。

## ⑦ 量具机理（新登记）

- 编译快进块内 `cpu.x` 滞后于块内各内存站：zp,X 站键＝strict 与 `?(zX)` 双键并列；二级归因只在 pc 后沿唯一内存站时采信（amb w/r＝0/0）。跨线读者引用 `?(zX)` 行时注意这不是站点不确定，是 X 值不确定。

## ⑧ 跨线与欠账

- 答领域线 P5c70③：活件标签 **p12＝play_l12**（play1 带零 poke；play_l12 恰 11 笔 `$34=$01`、advL4 12、bossinj 5；且这些 pokes 从未触及本批观测格）。
- 再报上游（本线 idiom 只读不改）：`idiom/scenemode.js:436/446` `$A1EE`→`$A1EF`（`ph$0a14c` 字节 `b9 ef a1` 铁证）。
- 本批未涉 `$0316`；`ph$1b127` attract gate 无样本；hi 腿需 ④ 所述带才打破。
- 欠账不变：p96 play1 重录（ra/ra1/key＋meta.counts）；play1 X95 第三数 35＝领域线自读、本线不背书。
