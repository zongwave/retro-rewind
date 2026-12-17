# p5b131 —— `$0435` 闸门总线取证 ＋ `$A1F9` 家族解码 ＋ 量具登记位置勘正（多 boot 带计数虚增）

批次：P5b131（JS 取证线）。零新增规则：R-MOVE-2/3 不命名、`Game::tick()` 不接、不落 Rust 事实；写域只在本线 workshop 路径，tapes/idiom/machines/rust/specs 一字未改。
本批范围＝p5b129 §8 未闭合项第 3 条（入口 `ph$0a0e8` 的 15 站词面入边逐站归属）＋第 6 条（`ph$0a200` 那条链）＋ `$0435` 闸门总线取证。

**本批最大产物不是新读数，而是量具自身的计数口径**：带内复位会在共享编译表上逐层重包钩子，此前所有多 boot 带的站点计数按复位次数放大（§④B，含正反两证人）。凡引用旧批（p5b128/129/130）多 boot 带的钩子计数，先按 §⑩ 复核。

## ⓪ 件与口径

- 量具：`tools/p131_a1f9_gate.js`（八站点钩＋bus 读写双通道＋17 条恒等式 I1..I17＋9 个突变档）；静态：`tools/p131_static.js`（2 条逐字节断言＋三组普查，`identities_fail=[]`）；汇总：`tools/p131_summarize.js`；电池：`tools/p131_battery.sh`（11 腿）；反面件：`tools/p131_pred.js`（§④C，不作 golden）。
- 静态基线：prg sha256 `f329de1e2653499221dc4d14d0e8b1040fee87bda4daccf6098b316a1a024fe2`（`evidence/p5b131_static.json`，断言 2/2 PASS）。
- 六带窗口与 p5b128/129/130 严格一致：play1 `0/60000`、advL4 `0/60000`、play_l12 `0/100000`、L06 `2600/57400`、bossinj `23849/36151`（`--mode=idle`）、fuzz_long `0/20000`。
- **带内复位是本批自变量**（tape `resets` 现算）：play1/advL4/fuzz_long 0 次；L06 1 次（f26099）；bossinj 1 次（f34214）；play_l12 2 次（f48584/f82110）。
- 观测格＝单格 `$0435`（bus.read/bus.write 双通道）；站点钩 8 处：GATE `ph$0a0d7`／JMPF9 `ph$0a0de`／TAIL `ph$0a0e1`／JSRW `ph$0a0e8`／FAM `ph$0a1f9`／FAMBCS `ph$0a1fe`／FAMJSR `ph$0a200`／A20F `ph$0a20f`。
- tape pokes 直写 ram 不经总线 ⇒ 只同步 LASTVAL、不计写事件（`poke_touch_watch` 逐带读数见 §⑦）。

## ① §8.3 收口：`e8 a0` 15 站全是词面巧合，「间接派发向量表」假设证否

p5b129 §1 把 15 处 `e8 a0` 词面命中记为「间接派发候选，本批未逐站归属」。本批逐站归属如下（`evidence/p5b131_static.json` → `e8a0.sites`）：

| 站点 | 类 | 例程归属 |
|---|---|---|
| ph$0aa95 | A_sta04b1x_tail | bar_emit_t23_y80 |
| ph$0ab0f | A_sta04b1x_tail | bar_nibbles_tail |
| ph$122f2 | B_bne_plus1 | pair_records_average_a2e5 |
| ph$1a61f | A_sta04b1x_tail | hud_attract_service_a55c |
| ph$1aea1 | A_sta04b1x_tail | record_entries_build_ae87 |
| ph$1b311 | A_sta04b1x_tail | scene_mode9_service_b266 |
| ph$1b4bb | A_sta04b1x_tail | scene_mode3_service_b37f |
| ph$1c25d | A_sta04b1x_tail | scroll_record_tail_c213 |
| ph$1c2ed | A_sta04b1x_tail | scroll_record_tail_c213 |
| ph$1c4e6 | A_sta04b1x_tail | cam_scroll_emit_c3f4 |
| ph$1c55d | A_sta04b1x_tail | cam_scroll_emit_c3f4 |
| ph$1d76d | A_sta04b1x_tail | sprite_seq_reload_d741 |
| ph$1d7cb | A_sta04b1x_tail | sprite_seq_reload_d741 |
| ph$1e285 | A_sta04b1x_tail | record_write_stage_e247 |
| ph$1e2d4 | A_sta04b1x_tail | record_write_tileset_e296 |

- 分类口径：A 类＝前一指令是 `9d b1 04`（`STA $04B1,X`）的尾字节 `a0` 与随后 `INX` 的 `e8` 跨指令边界成词；B 类＝前一指令是 `d0 01`（`BNE +1`）跳过一条 `INX`。逐站计 A_sta04b1x_tail=14、B_bne_plus1=1。
- 15/15 都落在**已在册例程内部**，且**无一为控制流**、**无一指向 `$A0E8`** ⇒ p5b129 §8.3 的「间接派发向量表」假设证否；`ph$0a0e8` 的入边只此一条：modegate 尾 `ph$0a0e1` 段落穿的 `JSR $A20F` 之后（P5b130 已证全 ROM `JSR/JMP $A0E8` 零站）。
- 牙齿：`--mutate=e8a0_ctx_off1`（上下文取位错一格）→ 静态件 `e8a0_class` 红；`--mutate=e8a0_count` 由 `hits.length!==15` 断言钉。

## ② §8.6 收口：`$A1F9` 家族＝流游标复位尾，与 modegate 尾共享 `$A20F`；六带零执行

逐字节断言 PASS（`assertions[a1f9_family]`）：`ad 5d 06 c9 0a 90 0e 20 a3 a1 90 09 ad 5d 06 8d 54 06 ee 5d 06 60 a5 d0 38 e9 a0 a5 d1 e9 00 90 10 a9 70 38 e5 d0 a9 01 e5 d1 90 05 a9 00 8d 5d 06 60`。解码（与断言同步改必红）：

```
$A1F9: LDA $065d / CMP #$0a / BCC $A20F / JSR $A1A3 / BCC $A20E(RTS) / LDA $065d / STA $0654 / INC $065d / RTS
$A20F: LDA $d0 SEC SBC #$a0 / LDA $d1 SBC #$00 / BCC $A22A / LDA #$70 SEC SBC $d0 / LDA #$01 SBC $d1 / BCC $A22A / LDA #$00 / STA $065d / RTS
```

- 语义：相机 x `($d1:$d0)` 小于 `$A0` 或大于 `$170` ⇒ 把流游标 `$065d` 清 0；否则游标 +1 并写 `$0654`。**这是流游标的复位尾，不是运动派发**。
- `$A20F` 是**共享尾**：入边有两条——modegate 尾 `JSR $A20F`（`ph$0a0e8`）与家族 `BCC $A20F`（`ph$0a1fe`，`$065d<10` 时）。来路分桩实测：六带 `a20f_via_jsr` 与 `a20f_visits` 逐带相等、`via_fam=0`（I6）＝带内所有共享尾访问都出自 modegate 尾那条 JSR，家族那条 BCC 一次没走过。
- §8.6「`ph$0a200` 属另一条链」＝带内**未执行**：家族入口 `ph$0a1f9` 六带 0 次、`JSR $A1A3`（`ph$0a200`）六带 0 次、`JMP $A1F9`（`ph$0a0de`）六带 0 次（I3/I4/I5）。⇒ 这条链在六带里既没有样本也没有反证；引用「家族未执行」必须连带六带零执行三个计数，不得写成 ROM 性质。

## ③ `$0435` 闸门：写手／名册／门值普查（全部限定为带内读数）

- **写手（静态普查）**：字面 `8d 35 04`（`sta abs`）恰 3 站：ph$1ed47（main_init_ed0d）、ph$1ed68（main_init_ed0d）、ph$1f516（scroll_dir_service_f49f）；`9d 35 04`（`sta abs,X`）**0 站** ⇒ 无索引写手。
- **写手（总线通道动态）**：带内写笔数＝静态站求和＋WNA＋unhooked（I7），且 `w_pre_ne_lastval=0`（I9：每笔写的 pre 必等于上一笔的 post，值链不断）、`WNA=0`（I8：每笔都归到站）。fuzz_long 三笔全表（`wrows` 原样转录，六带同表见 `evidence/p5b131_g_*.json`）：

| i | f | boot | pre→post | 站 | 例程 | pc |
|---|---|---|---|---|---|---|
| 1 | 4 | 1 | ff→00 | ph$1fd7b sta ($04),Y | page4_fill_shift | $fd7d |
| 2 | 4 | 1 | 00→01 | ph$1ed47 sta $0435 | main_init_ed0d | $ed4a |
| 3 | 4 | 1 | 01→01 | ph$1ed68 sta $0435 | main_init_ed0d | $ed6b |

  这条值链把门值的来源讲到底了：**页面填充例程先把 `$0435` 清 0，`main_init_ed0d` 随后写 1 并再写一次 1**；此后整带门只读到 `$01`。注意第一笔是**间接写站** `sta ($04),Y`（`ph$1fd7b`）——静态字面名册枚举不到它（dyn 类，见 §⑤）。
- **门值普查**：六带 GATE 现读 `$0435` 的直方图只有一格 `$01`（§⑦表「门值普查」列），`gate_val_zero=0`（I1），门从不落穿 `JMP $A1F9`（`jmp_a1f9=0`，I3）。
  **限定**：这是六带带内读数，不是「`$0435` 永不为 0」——① 静态写手能写 0（上面 f4 那笔间接写就是 0）；② tape pokes 直写 ram 不经总线，可以造出任何值；③ 三带零≠不可能（P5c43 口径）。
- **读者名册（23 站）**：`ad 35 04`(lda) 12 站 ＋ `ac 35 04`(ldy) 5 站 ＋ `ae 35 04`(ldx) 6 站（ldy/ldx 现算，与量具 `STATIC_R` 同集合）。lda 十二站：
  - ph$0a0d7 ｜ scenestream_modegate_a0d7
  - ph$0a9aa ｜ bar_value_emit_scaled
  - ph$13517 ｜ cooldown_reload_b506
  - ph$193b9 ｜ slot_stream_spawn_92f7
  - ph$1abe8 ｜ pace_gate_abb0
  - ph$1baac ｜ scene_gate_ba70
  - ph$1bb5b ｜ pace_sched_tail_bb4f
  - ph$1bbbf ｜ boss_meter_arm_bbac
  - ph$1bc3f ｜ scene_gate_bc14
  - ph$1bda8 ｜ scene_mode9_service_bd9a
  - ph$1f50d ｜ scroll_dir_service_f49f
  - ph$1f56f ｜ vram_slot_write2_f56e
- 名册腿牙齿：`--mutate=rroster_narrow` 拔掉 `ph$194d5`（ldy 站）→ I11 红（带内实跑 advL4 出 `r_offroster>0`）；若名册只列 `ad` 十二站，I11 当场红＝**名册必须含 ldy/ldx**（本批首跑踩过，已入 I11 语义）。

## ④ 量具机理：一处真缺陷＋两条口径＋两个静态坑（本批主产品）

### A idiom 入口有两个口径：外壳调用 vs 入口指令执行

- 机理（`idiom/shell.js:makeShell`＋`boards/dd2/machine.js:applyIdioms`）：`applyIdioms` 把例程入口的物理槽 `cpu.compiled[entry]` 换成**外壳**，外壳在自己的 span 内逐条派发 `c.compiled[ph]`，**入口那条指令走 `mod.gen[entry]`**（外壳首跑惰性取该属性并记忆化）。⇒ 钩 `cpu.compiled[entry]` 计到的是外壳进入次数，钩 `mod.gen[entry]` 才是该指令的执行次数。
- 本批六带同时挂两个口径：`gate_shellcall == gate_lda` **逐带相等**（§⑦表门两列）⇒ 对 `scenestream_modegate_a0d7` 这两个口径在带内数值相同；指令级计数一律改挂 `mod.gen[entry]` 后恒等式 I2 六带全绿。
- **撤销上批口径**：首跑诊断里 play_l12 的 尾/门 比 2.00(b5)/2.67(b8)/3.00(b9) 曾归因于「一次外壳携带多次入口执行」。**不成立**——六带没有这种样本（两口径逐带相等），那三个比率由 §④B 造成。对应的 V 项（外壳一次调用为何携带多次入口执行）从台账撤销。

### B ★登记位置：多 boot 带把钩子逐层重包 ⇒ 站点计数按复位次数虚增

- 机理三条腿：① `cpu.compiled` 就是 `require(DD2_PRG_GEN)` 的**那张表**，`enableCompiled` 直接把它交给 `cpu.compiled`，同进程第二台 Machine 复用同一对象；② `applyIdioms` 每次 boot 都执行 `mod.gen[entry]=（当时的 M[entry] 或其 __idioOrig）`，而 `M[entry]` 那时**可能已经是上一轮装的钩子**；③ 量具若在 `boot()` 的作用域里建「首次捕获原件」登记，第二次 boot 登记是空的 ⇒ 把旧钩当原件再包一层。**同一条指令一次执行被计 2/3 笔，带内复位 k 次则计 k+1 笔。**
- 指纹（首跑六带，`/tmp/p131run_old1` 留档；复位数取 §⓪）：

| 带 | 带内复位 | 门(lda) | 尾(修复前) | 尾−门 |
|---|---|---|---|---|
| play1 / advL4 / fuzz_long | 0 | 14651 / 23950 / 4931 | 相等 | **0** |
| L06 | 1 | 23831 | 38074 | **+14243** |
| bossinj | 1 | 838 | 953 | **+115** |
| play_l12 | 2 | 38737 | 65293 | **+26556** |

- 差值只出现在**带内复位**的带，且与复次数同向 ⇒ 自变量锁定。门侧不受影响（`applyIdioms` 每次把 `mod.gen[entry]` 复位、外壳只在首跑记忆化 ⇒ 门每趟一笔），被虚增的是编译表侧钩（TAIL 与三个零期望站）。⇒ **旧批里凡在多 boot 带引用编译表钩计数者都要复核**（§⑩）。
- 修法：四张登记（`PRIST`/`GENHOOK`/`SHELLHOOK`/`COHOOK`）提到 **模块作用域**只活一份，重装＝换回同一闭包；再加 I17 嵌套证人（同一钩子闭包被重入＝还有叠层没修干净）。
- 正/反证人（同一条带、只差复位边界）：
  - `L06 2600..14600`（不含 f26099 复位）：门＝尾＝**4224**，fail=[]；
  - `L06 25000..31000`（含 f26099 复位，boots 2/带内 1）：门＝尾＝**1850**，fail=[]；
  - 修复前同一 L06 全窗：尾比门多 14243、I2 红。
- 独立第二证人（探针自己踩同一个坑）：`tools/p131_tmp_probe.py` 前身 `p131_tmp_probe.js` 未登记时在 `L06 26100..26400` 记 **tail 230／前驱命中 115**（每次派发推两次环，环里出现假相邻的 `$A0E1,$A0E1`）；把 TARGET 登记提到模块作用域后同一窗口记 **tail 115／前驱全为 `ph$0a0dc`（BNE）／bad 0**。⇒ 所谓「帧边界重复执行尾」是量具假象，同时给出尾**动态前驱**的正证。
- 牙齿：`--mutate=hook_double_tail`（在 TAIL 上再包一层并重复计数）→ I2 立刻红（用无复位带 fuzz_long，红只可能来自叠层本身）。

### C `cpu.step` 包装在 idiom 覆盖区失明

- `tools/p131_pred.js` 包 `cpu.step` 取前驱：在 play_l12 前 800 帧记 **0 笔**尾执行，同带编译钩记千笔。原因＝编译模式下 `step()` 对 pc>=0x8000 一律直接派发 `compiled[ph]` 后 `return`，idiom 例程内部更是由外壳自己循环派发（`mos6502.js:154-167`＋`shell.js` 循环体）。
- ⇒ 前驱/取指连续性类探针在 idiom 区**不可用**；本件只作反面件入库（文件头已注明），非 golden、不进任何恒等式。

### D 静态边两个坑

- 分支位移必须 `<<24>>24`：用 `<<8>>8` 不符号扩展 ⇒ 所有负位移（回边）全漏。修前扫不出尾的任何入边。
- 词面扫出的第二条入边是**假边**：`ph$0a0be` 处字节 `10 21` 按 `BPL $A0E1` 解释正好命中尾，但该地址落在已证配置表 `$A0B7-$A0C4`（现算 `01 12 41 81 00 11 31 10 21 32 90 02 11 20`）里＝数据。
- 结论（静态＋动态两条腿）：尾 `ph$0a0e1` 的真入边只有闸门 `BNE@$A0DC`；`JMP/JSR $A0E1`、`JMP ($A0E1)`、`JSR $A0DE`（返回址＝$A0E1）四组字面全 PRG **0 站**（`tail_edges=[]`＋现算），动态前驱读数见 §④B 末。



## ⑤ 读通道：六类归位法与分区闭合

对 `$0435` 上每笔总线读（含写指令的哑读），按解析强度归入六类之一：

| 通道 | 定义 | 解析方式 |
|---|---|---|
| `data` | 名册直接读（静态 12 站 `AD` lda） | `rresolve` 唯一命中，且站在名册内（I11 断言名册外 direct＝0） |
| `idx` | 变址读反解唯一命中 | `rresolve(ip)` 长度与候选地址唯一；或候选唯一；或被上一条指令标记 `LASTPH` 唯一认领（`r_bymark`，I14 要求 `r_bymark>0` 防该层空转） |
| `dummy` | 写指令执行前的真 6502 哑读（p130/p104 口径） | `wdummy`：写寻址 aX/aY/izY 时按页跨规则给两候选（未跨界地址＋真写地址） |
| `phantom` | 变址读页跨幻读 | 页跨时 `rresolve` 返回两候选，真读在跨界后地址；命中前者则记 `phantom` |
| `dyn` | 间接 `(zp),Y`/`(zp),X` | 零页指针现取 `ram`，地址随指针动态变化（§③ 间接写站 `ph$1fd7b` 的镜像侧） |
| `amb` | 相邻对齐簇歧义读 | ≥2 条候选指令各自可解释该笔读且 LASTPH 无法认领 ⇒ 该簇只留「首次目击」一笔未归位（I14 闭环） |

- 页跨教训（本批 v3 实跑）：哑读地址若只报 `r.ea` 不给未跨界候选，`sta $04b1,X` 类哑读全部落进二级候选 ⇒ fuzz_long `r_amb` 虚增 4060 笔。两候选并存是 amb 簇收敛（I14）的前提。
- **I16 读分区闭合**：`data+phantom+dummy+dyn+idx+ext+RNA+r_amb == rseq`（读总笔数）⇒ 六通道＋EXT 白名单＋未归位＋歧义构成**划分**，无丢桶、无双计。
- **哑读层无齿（DECLARED-NOGRIP，登记在案）**：`--mutate=rdummy_off` 关掉哑读反解后 fuzz_long `dummy 1896→0、idx 2154→4050`（哑读被单候选层吸收），**无任何恒等式转红** ⇒ dummy/idx 的**拆分口径**当前没有证人，只有**总和**有证人（I16）。引用 1896/2154 这组分账时必须带此限定。
- **严格反解层同样无齿（本批电池实测勘正，推翻 §⑤ 初稿与上批转述）**：`--mutate=rstrict_off` 关掉 `rresolve` 严格反解（只剩唯一候选＋byMark）后 fuzz_long `data 7436→0、idx 2154→9590`（byMark 全额吸收），**I14/I16 全部仍自洽**。⇒ 严格层与哑读层同族：只决定角色标签，不决定读者归属；「严格反解优先、冲突才进簇」的次序**没有**恒等式证人。
- I14 的真牙齿另有其腿：`--mutate=amb_forget`（簇首见之外每笔歧义重复计 `r_amb`）→ I14 红（`r_amb ≠ Σ簇首见`）⇒ 被钉住的是**簇自闭合算术**，不是归位次序。
- 角色拆分口径的引用纪律：`data/idx/dummy/phantom` 的分账数字（如 1896/2154/7436）只能作**同一工具版本的读数**引用，不得跨工具版本对比，也不得当作独立验证过的归属——三个拆分层（严格/哑读/byMark）中两个已证无齿，剩下一个（byMark）无独立证人。

## ⑥ 恒等式表（I1–I17，本文件无 I13）

| 编号 | 断言 | 钉住的事实 | 牙齿（变异腿） |
|---|---|---|---|
| I1 | `gate_val_zero==0` | 闸门现读 `$0435` 值普查无 0（六带门值只 `$01`，§③） | `force_0435_zero` |
| I2 | `tail == gate_lda − jmp_a1f9`，容差 `[0, boots_in_window]` | 尾 `ph$0a0e1` 唯一入边＝闸门 `BNE@$A0DC` 落穿；容差只覆盖带内复位边界 | `hook_double_tail`（§④B 主证人） |
| I3 | `jmp_a1f9==0` | `JMP $A1F9` 字面站零执行 | — |
| I4 | `fam_entries==0` | `$A1F9` 家族入口零执行 | — |
| I5 | `fam_jsr_a1a3==0` | 家族内 `JSR $A1A3` 零执行 | — |
| I6 | `visits==via_jsr+via_fam ∧ via_other==0 ∧ via_fam==0` | 共享尾 `$A20F` 全部经 modegate 尾 `JSR ph$0a0e8` 到达，家族 BCC 支零到达 | `a20f_via_double` |
| I7 | `Σ站 + WNA + w_unhooked == WRN` | `$0435` 写笔数按站求和完备（`w_unhooked` 为变异假计数） | `w0435_unhook_first` |
| I8 | `WNA==0` | 每笔 `$0435` 写都能反解到写指令 | — |
| I9 | 每笔写 `pre==lastval` | 值链连续（tape pokes 只同步 LASTVAL，见观测边界） | — |
| I10 | `RNA==0` | 读归位无 NA | — |
| I11 | `r_offroster==0` | direct 读站 ⊆ 静态名册 12 站 | `rroster_narrow`（拔 `$0a9aa` lda 站→红；初稿选 `$194d5` 无效＝该站 LDY 且名册重复收录，两处缺陷本批修） |
| I12 | `w_amb==0` | 写侧无歧义（写指令可唯一反解） | — |
| I14 | `r_amb == Σ簇首见 == 簇数 ∧ r_bymark>0` | 歧义簇自闭合：每簇恰一笔未归位；`r_bymark>0` 防 byMark 层空转 | `amb_forget`（`rstrict_off` 不红＝勘正见 §⑤） |
| I15 | 每簇成员均在各例程在册 | 歧义只发生在已知指令之间，不引入生面孔 | — |
| I16 | `Σ六通道+ext+RNA+r_amb == rseq` | 读通道构成划分（§⑤） | `rdummy_off` 不红＝**哑读拆分无齿**在册 |
| I17 | `hook_nested==0` | 钩子闭包无重入（§④B 登记位置缺陷的常驻证人） | `hook_double_tail` |

- I13 号在本文件未使用（无对应断言），非遗漏。
- 全带 `identities_fail==[]` 的引用须连带 schema/srcSha/窗口，见 §⑦ 表。

### ⑥.1 电池首轮自查修正（4 处，均为量具/电池缺陷，不动 golden 语义）

| # | 缺陷 | 性质 | 修法 |
|---|---|---|---|
| 1 | `m_w_unhook` MISSED：突变 `w0435_unhook_first` 拔一笔又 `T("w_unhooked")` 自补，I7 恒等式自带补偿项 ⇒ 永不自红 | 突变自我掩护 | 突变不再补偿（真拔一笔），I7 缺 1 必红 |
| 2 | `m_rroster_narrow` VACUOUS：拔 `$194d5` 是 **LDY** 站（r_offroster 只查 `0xad`），且该地址在 STATIC_R 的 ldy 组**重复收录** ⇒ narrow 实际什么都没拔掉 | 选站错＋集合重复 | 换拔 `$0a9aa`（lda，advL4 带 11965 笔闸门外最大读者）；narrow 下 I11 红 |
| 3 | `m_aperture_shell` VACUOUS：ctl 写 `tail−gate>0` 错位——突变只动口径记数，不动 tail/gate | ctl 与突变语义脱节 | 降级为口径 A 证人：want=NOGRIP＋正对照 `aperture.GATE=compiled>0`（拔掉 gen 口径后计数转入 compiled 口径＝计数随口径搬移） |
| 4 | `m_rstrict_off` VACUOUS：ctl 预期 `r_amb>40` 不成立（byMark 吸收全部歧义），且上轮「rstrict→I14 红」之说在现工具下不复现 | 转述未经本批复算 | 降级 NOGRIP（§⑤ 勘正条）；I14 的牙改由新腿 `amb_forget` 承重 |

- 四处都在**突变/电池侧**，`MUT=none` 基线路径零改动 ⇒ 六带基线读数理应逐字节不变；本批仍整批重跑六带以保「工具字节→读数」强可追溯（重跑对账见 §⑦ 附注）。
- 教训入册：**上批转述的"有齿"结论必须在本批复算后才可进 §⑤/§⑥ 表**——本次「rstrict_off→I14 红」即为一例未经复算的转述。



## ⑦ 六带读数（终套＝突变勘正后重跑，`/tmp/p131run2`）

### 六带读数（`p131_a1f9_gate.js`，窗与 p5b128/129/130 同）

| 带 | 窗 | boots | 门(lda) | 门(外壳) | 尾 | JMP$A1F9 | 家族 | JSR$A1A3 | A20F/jsr | 门值普查 | 写 | 读 | 尾窗口 | 红 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| play1 | 0..60000 | 1/0 | 14651 | 14651 | 14651 | 0 | 0 | 0 | 0/0 | $01:14651 | 3 | 23562/5660/0/0 | $a0e1:14651 | 0 |
| advL4 | 0..60000 | 1/0 | 23950 | 23950 | 23950 | 0 | 0 | 0 | 3/3 | $01:23950 | 3 | 38051/9517/0/0 | $a0e1:23950 | 0 |
| play_l12 | 0..100000 | 3/2 | 38737 | 38737 | 38737 | 0 | 0 | 0 | 3/3 | $01:38737 | 9 | 62122/15121/0/0 | $a0e1:38737 | 0 |
| L06 | 2600..60000 | 2/1 | 23831 | 23831 | 23831 | 0 | 0 | 0 | 726/726 | $01:23831 | 3 | 37781/9277/0/0 | $a0e1:23831 | 0 |
| bossinj | 23849..60000 | 2/1 | 838 | 838 | 838 | 0 | 0 | 0 | 0/0 | $01:838 | 3 | 9757/334/0/0 | $a0e1:838 | 0 |
| fuzz_long | 0..20000 | 1/0 | 4931 | 4931 | 4931 | 0 | 0 | 0 | 0/0 | $01:4931 | 3 | 7436/1896/0/0 | $a0e1:4931 | 0 |

（读列＝data/dummy 哑读/phantom 页跨幻读/dyn 间接；单列 dyn 者不入静态字面名册，见账本口径。）

**§⑦ 附注（工具字节勘正与基线同一性）**：§⑥.1 四处修正全部位于突变/电池侧（`MUT=none` 路径零改动）。勘正后重跑六带（`/tmp/p131run2`）与勘正前基线（`/tmp/p131run`）逐带比较：`totals/identities_fail/hist2` 乃至整个 JSON 域全等（六带 6/6 full=True）⇒「改工具字节必重跑六带」纪律执行，且基线读数零扰动有据。本批入库 golden ＝ run2。
六带全部 `identities_fail==[]`；`gate_lda==gate_shellcall==tail_hits` 逐带相等（I2 容差实际取 0）；门值普查六带只 `$01`。A20F 来路 jsr 计数逐带相等（fam/other 恒 0）。

## ⑧ 电池（终套，12 腿全 CAUGHT）

~~~
# P5b131 电池（2026-12-17T17:49:34Z）
- BASE play1 fail=0
- BASE advL4 fail=0
- BASE play_l12 fail=0
- BASE L06 fail=0
- BASE bossinj fail=0
- BASE fuzz_long fail=0
CAUGHT m_a20f_double got=[I6_a20f_via] want=[I6_a20f_via]
CAUGHT m_amb_forget got=[I14_amb_selfclosed,I16_read_closure] want=[I14_amb_selfclosed]
CAUGHT m_aperture_shell got=[] want=[declared-nogrip：门钩装在 gen 口径（入口指令）而非 compiled 外壳：拔掉 gen 口径记数后全部转入 GATE=compiled 口径＝计数随口径搬移（口径 A 证人），恒等式不红是设计]
CAUGHT m_e8a0_ctx got=[e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class,e8a0_class] want=[e8a0_class]
CAUGHT m_fam_off1 got=[a1f9_family] want=[a1f9_family]
CAUGHT m_force_zero got=[I1_gate_nozero,I3_jmp_zero,I4_fam_zero] want=[I1_gate_nozero,I3_jmp_zero,I4_fam_zero] +ctl[t.totals.fam_entries>0]
CAUGHT m_gate_blind got=[I1_gate_nozero] want=[I1_gate_nozero]
CAUGHT m_hook_double_tail got=[I2_tail_eq] want=[I2_tail_eq] +ctl[t.totals.tail_hits-t.totals.gate_lda>0]
CAUGHT m_rdummy_off got=[] want=[declared-nogrip：拔哑读层后 1896 笔全部转由相邻对齐候选解释（idx 2154→4050），恒等式无一路可红——哑读层只决定角色标签，不决定读者归属；见账本 §读通道口径]
CAUGHT m_rroster_narrow got=[I11_r_roster] want=[I11_r_roster] +ctl[t.totals.r_offroster>0]
CAUGHT m_rstrict_off got=[] want=[declared-nogrip：关严格反解后 data 7436→0、idx 2154→9590（byMark 全额吸收），I14/I16 仍自洽＝严格层同样只决定角色标签不决定归属（与 rdummy_off 同族；本批勘正上批 rstrict→I14 红之说）]
CAUGHT m_w_unhook got=[I7_w_sum] want=[I7_w_sum]
- SUMMARY BASE_RED=0 CAUGHT=12 MISSED=0 VACUOUS=0 BAD=0
~~~

- 首轮为 11 CAUGHT＋1 MISSED（`m_rdummy_off` 的 want 未迁移到新 `NOGRIP:` 文本格式＝电池自身缺陷），修一行文本后整套重跑得终套：`BASE_RED=0 CAUGHT=12 MISSED=0 VACUOUS=0 BAD=0`。
- 牙齿清单：I1（gate_blind/force_zero）、I2（hook_double_tail）、I6（a20f_double）、I7（w_unhook，勘正后有牙）、I11（rroster_narrow，勘正后换站有牙）、I14＋I16（amb_forget 新腿）、名册静态两腿（fam_off1/e8a0_ctx）。
- 无齿登记两条（都是角色拆分层面）：`rdummy_off`（哑读拆分）、`rstrict_off`（严格反解拆分）；口径 A 证人 `aperture_shell`（计数随 gen/compiled 口径搬移，正对照 `aperture.GATE=compiled>0`）。

## ⑨ 射程与未闭合（本批证词的边界）

**已钉（带读数口径）**
- 闸门→尾链条：`gate_lda==tail_hits` 六带逐带相等（I2 容差取 0 即可）；尾唯一入边＝`BNE@$A0DC`（静态字面 0 边＋动态前驱全 `ph$0a0dc` 两条腿）。
- `$A1F9` 家族六带零执行（I3/I4/I5）；`$A20F` 全经 `JSR ph$0a0e8`（I6）。
- `$0435`：写站求和闭合（I7/I8）、值链闭合（I9）、读者 ⊆ 名册（I11）；门值六带只 `$01`。
- 口径勘正 A/B/C/D（§④）：其中 B 是**会虚增跨复位计数的真缺陷**，六带读数修复后才是可用基线；旧批引用编译表钩计数的多 boot 带（`p128/p129/p130` 三件同形）待下批复核。

**未闭合**
- `0x0435` 的门值语义：只证「带内读数只 $01」；写侧 4 站（3 静态＋1 间接）的**装载条件**未取证（何时置 1/清 0 的状态转换条件＝别的批次）。
- 家族零执行是**六带内**零执行，不是「ROM 不可达」；`dis_span` 静态可能仍在。
- `$A20F` 的 JSRW 侧（`ph$0a0e8`）上游 modegate 语义未展开（本批只钉来路归属）。
- 角色拆分（§⑤）：三个拆分层两个已证无齿、byMark 层无独立证人 ⇒ 分账数字只作同版本工具读数。
- EXT 白名单只 `0xfd7d` 一项；若其它 monitor 读出现会落 `r_na` 报错而非静默（有牙）。

## ⑩ 跨线与欠账

- **领域线（Bacon）**：本批 §④B（编译表跨 Machine 共享＋boot 内登记＝计数随复位次数放大）与 §④C（idiom 区 `cpu.step` 失明）直接适用于他所有「钩 idiom 入口计指令」的量具，已另函。勘正 A（双口径 shell/gen 相等）撤销我上批「一次外壳携带多次入口执行」说法。
- **欠账（挂我侧，低优先）**：p96 内核行 `ra/ra1/key`＋`meta.counts` 重录；play1 X95（23/27 我方 straddle 已复现、35＝他自读不背书）。
- **旧批待复核**：`tools/p130_d1_writer.js:206`、`tools/p129_scenestream_writer.js:49`、`tools/p128_mode_writer.js:144` 的 boot 内登记形状 ⇒ 其多 boot 带计数（若引用过）下批复查。
- 零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 不接、不落 Rust 事实；本批全部为取证与量具勘正。
