# P5b51 装载位 $4A,x bit7：置位/清除站的进入条件取证

纯取证批次。不命名 R-MOVE-2，不接 Game::tick()，Rust 领域 crate 零改动，golden／idiom／契约／通道／trace 采集器一字未动。

## 0. 问题与本批结论

答 P5b22 §11-1/§11-2 挂的账：装载位 $4A,x 的置位/清除站，各自内部「什么条件走到那句 `sta $4a,x`」。

结论（观测带内）：

1. 六个置位站与两个清除站所在的初始化块，**守卫时刻 $43,x 的 bit7** 就是进入条件：头守护全部是 `lda $43,X / bmi <落点>`，bit7=0 走初始化块（含那条 STA），bit7=1 绕过。四带逐调用对拍，「跳腿却执行」与「直落却没执行」两类违例全为 0。
2. 守卫的判定量确实是 $43,x 而不是别的：每条头守护执行时 A==$43,x 的比例为 100%（带 0 共 428 次、带 2 共 767 次，零例外），且走向是 bit7 的纯函数（bit7=0 一律 fall，bit7=1 一律 taken，零反例）。同一段里的其它分支（bcc/bne/bpl/bcs/beq）A 都不等于 $43,x，没有被误当成守卫。
3. **派发时刻的 $43,x bit7 不是进入条件**，只有守卫时刻才是。ph$08782/ph$08681 与 D 时刻 bit7 的「bit7=0 触发」表相符，ph$087b9 两个极性都不成立（违例 32/252），它的守卫 ph$87af 在两条腿的汇合点之后，测的是 `dec $55,X` 的结果。
4. 初始化块跑过之后，同槽下一次派发的 $43,x bit7 变成 1（带 0：置位站 16/16、清除站 26/26；带 2 只有一例例外，见 §6 anim6 的 `sta $43,X #$0` 支路）。这与静态阅读里块首 `jsr $a026`（`lda $43,x / ora #$80 / sta $43,x`）一致，但本批只钉「下次派发 bit7=1」这个读数，不把这个 jsr 的写入归属当已证。

## 1. 量具与口径（含本批四条勘正）

一次调用（invocation）＝同槽相邻两次派发之间的控制流段。工具事实：`jsr $80ad`（ph$08065）压的是 JSR 尾字节址 ph$08067，扫描环 ph$08064 的 `pha` 压的是槽号，handler 由 ph$080c7 的 `jmp ($29)` 跳进去，跑到 `rts` 回到 ph$08068 ⇒ 同槽下一次派发必然在本次调用结束之后。

勘正一（B 层走向，首版 879/879 全判「落点未归类」）：本核 `dec()` 给相对分支填的 target 是**逻辑 16 位址**，`physOf()` 返回**物理址**，两者永不相等；且首版在跑原指令**之前**取 pc，那时 pc 还指着分支自己。正确口径＝跑完指令后在逻辑空间比：taken ⟺ pc===(target&0xffff)，fall ⟺ pc===(lpc+len)&0xffff，两者都不是＝第三种落点（必须为 0）。修后带 0 taken 814／fall 65／other 0，挂点物理址失配 0。

勘正二（S 层归属，首版 38/38 全 FAIL）：这些 STA 直接坐在 handler 体内，中间没有 jsr 帧 ⇒ 硬件栈顶 retAt(0) 本身就是 ph$08067；首版按 retAt(1) 配，配到的是上一帧残值 ph$4e00/ph$4e02。

勘正三（E 层 entered，首版恒 0）：钩子挂在入口+1 上，`c.pc===entry` 永远不成立。改成入口另挂一钩置旗、E 钩读旗后清零，并加启动自检「入口助记符不得是分支/跳转/返回」（否则旗不可信）。修后四带 entered 全为「从入口直落」，跳进中段 0 次。

勘正四（C5 计数方向，首版 397 笔假不符）：`inc $03c1,X`（ph$080b4）坐在 `bmi ph$80b7` 之后、D 挂点 ph$080c7 之前 ⇒ 同槽相邻两次派发的 Δ$03c1,x 等于**后**一次派发的 bit7==0?1:0，不是前一次。修后带 0 相符 2358／不符 0。

另一处措辞勘正（对静态阅读，不是对代码）：名册第五列原写「绕过腿入口」。按所属例程内的小 CFG 判可达性，**11 站里 10 站的落点是两腿汇合点**（初始化块跑完直接落进去），只有 state71_snd_9a7d 的 ph$09a57 是专属绕过腿（落进另一条例程体内）。因此「走到落点」不能证明 STA 被跳过，P 层降格为汇合点访问计数，跳过的直接证人只有守卫自己那一次走向。

结构事实（不是两条独立证人）：这七条例程都以 `lda $43,X`＋2 字节头守护开头，E 锚点（入口+1）与头守护同址，所以「E 条数＝头守护条数」是构造使然。把派发与例程绑起来的独立证人是 C3e（见 §3）。

## 2. 静态层 tools/armcond_static.js

已证例程 919 条；CFG 节点 20713 条对齐指令；$4a..$50 写手 99 站（数组归属只看写指令自己的寻址模式）；$43,x 写手 117 站。支配集＝CHK（RPO＋交叠迭代，BigInt 位集），在跨例程 CFG 上算，rts→各调用点返回址过近似补齐；体内含 jmp 尾调用的 95 条例程被门掉不猜返回点（标 TAIL-AMBIG，站点级标记 35 处），因此报出的守护分支是**下界**。

自检行：jsr 目标不在 CFG=752／jmp 目标不在 CFG=238。这两个数是本批第一版踩坑留下的量具：`dec()` 只在相对分支上填 `target`，JSR/JMP 的目标在 `d.abs`；首版拿 `d.target` 建边 ⇒ 跨例程边一条不建 ⇒ 守护分支被系统性误标 dominating-no-skip。

与 P5b22 交叉验证：本层 99 站是 P5b22 名册（366 条，含未对齐口径）的子集，差集 0，且与 P5b22「已证 spans 内＋落在指令起点＝99」逐数相等。

产物：evidence/p5b51_static.md／p5b51_static.json／p5b51_sites.json（动态层默认读最后一件做名册互校，四带互校差异均 0）。

## 3. 动态层 tools/armcond_life.js ＋ tools/armcond_life2.js

四带读数（编译模式，双跑逐字节相同）：

| 带 | tape | 窗口 | D | E | B(taken/fall/other) | S | P | W | 零事件层 | 未反解 W |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | tape_play1 | f≥3227 | 2361 | 407 | 814/65/0 | 38 | 595 | 209 | 无 | 0 |
| 1 | tape_long | 全带 | 4099 | 697 | 1536/124/0 | 72 | 1107 | 398 | 无 | 0 |
| 2 | tape_advance_p1 | 全带 | 6296 | 791 | 1394/268/0 | 63 | 1152 | 1354 | 无 | 0 |
| 3 | tape_bot9 | 全带 | 11641 | 1328 | 2809/217/0 | 127 | 2087 | 1083 | 无 | 0 |

带 0 的 D=2361 与 P5b19 已发表的 route 数相等（独立第二证人）。

判据结果（四带全部 FAIL=[]，全文见 evidence/p5b51_b{0..3}_analysis.txt）：

* C2 归属：STA 的栈顶返回址＝ph$08067 且 X==$19，四带违例 0。
* C3 头守护⇄站点逐调用恒等：11 站四格全在对角。例：带 2 anim6 ph$08681 调用 97 次，fall|执行 13／taken|未执行 84，另两格 0；state58 ph$097e3 调用 216 次，fall|执行 9／taken|未执行 207；knockback ph$08e61 64 次，4/60 对角。
* C3b 完美分隔子：每站只挖出它登记的那一条头守护，没有第二条分支与「是否执行」完全同序。pose7scale_a 的 ph$87f3、state26 的 ph$8798、anim6 的 ph$8689 都被排除（它们同序性不完整）。
* C3d：没有一条 STA 落不进任何调用窗口（四带 0）。
* C3e 路由表反查：D 的 $43,x 低 7 位 ×2 查 ph$080ca 向量表（P5b9/P5b12 已证的单倍 `ASL A`），表入口与实际执行例程吻合 407/407（带 0），四带违例 0。
* C5：Δ$03c1,x == (后一次派发 bit7==0?1:0)，带 0 相符 2358／不符 0。本批把它按硬恒等对待（变异 flipbit7all 就是靠它被抓）。
* C6 总线互校：名册内站 W 与 S 逐站计数相等＋同槽同值配对（例带 0：38 vs 38，失配 0）。名册外写手单列登记，带 0 共 171 笔：ph$81dd（slot_decay_tail_81ca）75、ph$81fd（slot_restart_tail_81f2）69、ph$ae49（sprite_attr_dispatch_patch）19、ph$8585（slot_offset_level_8542）4、ph$1389d 3、ph$137f4 1。
* C1/C7 覆盖：带 0 有 4 站零执行（ph$097e3／ph$09ad0／ph$09a55／ph$09a8d）；带 2 **11 站全部有执行且守卫两腿齐**，OBS 只剩名册外写手；带 1 另加 ph$083c9 零执行。带 1/3 有 C3-noguard@ph$087b9（调用在 ph$87af 之前 `rts` 早退，落进 noguard|未执行 格，不是违例）。

判定量身份与写入侧读数（A==$43,x 比例；bit7 与走向；STA 的 $4a,x bit7 pre→post；同槽下次派发 bit7）：

| 站 | 方向 | 守卫 | 带 0 n（STA） | $4a,x bit7 pre→post | 下次派发 bit7[0/1] |
|---|---|---|---|---|---|
| ph$087de pose7scale_a | set | ph$87c1 bmi | 4 | 0→1 全 4 | 0/4 |
| ph$08822 pose7scale_b | set | ph$8805 bmi | 3 | 0→1 全 3 | 0/3 |
| ph$08e61 knockback | set | ph$8e4e bmi | 4 | 0→1 全 4 | 0/4 |
| ph$083c9 slot_init_tail_b | set | ph$83af bmi | 1 | 0→1 全 1 | 0/1 |
| ph$08782 state26_gate | clear(and #$7f) | ph$876d bmi | 7 | 1→0 全 7 | 0/7 |
| ph$087b9 state26_gate | and #$3f | ph$87af bne | 7 | 0→0 全 7（bit7 本来就是 0，实清 bit6） | 0/7（该路径 ph$087b3 写 #$12） |
| ph$08681 anim6_timer | and #$3f | ph$866d bmi | 12（值改变 5） | 7 次 0→0、5 次 1→0 | 0/12 |
| ph$097e3 state58_arm | set | ph$97cd bmi | 带 2：9 | 0→1 全 9 | 0/9 |
| ph$09ad0 state72_table | set | ph$9aa0 bmi | 带 2：3 | 0→1 全 3 | 0/3 |
| ph$09a55/09a8d state70/71_snd | hold | ph$9a33/9a7f bmi | 带 2：各 3 | 1→1，pre==post（写入幂等） | 0/3 |

anim6 是唯一出现「初始化块跑过但下次派发 bit7=0」的站（带 2 一例）：其体内 ph$0868d `lda #$0 / sta $43,X` 在 $55,X≥8 时把选择子整体清零。这条写手属于 117 个 $43,x 写手名册，本批不做归属。

## 4. 定点干预 tools/armcond_ivdiff.js

干预点在派发站 ph$080c7，只改被干预槽的 $43,x bit7，且限定「路由到目标 handler 的那次派发」（`--iv-i7`；首版不带这个过滤，20 次命中全落到别的 handler 上，兜底还原 20 次＝还原点一次没走到，实验没牙）。还原点＝守卫两条腿（修好后 兜底还原=0）。最多打 20 次，且只在分析窗口内动手，使基线与干预带在第一次命中之前逐行相同。

| 实验 | 干预 | 命中 | 第一条 IV 之前 | 首个命中的现场 | 全局 |
|---|---|---|---|---|---|
| E0 | 假手术（写回原值）i7=18 slot0 | 20（守卫腿还原 20） | 395 条逐行相同 | 守卫 fall→fall，STA 1→1 | taken 81→81，fall 12→12，STA 12→12 |
| E1 | bit7 置 1（i7=18 anim6, slot0） | 20 | 395 条逐行相同 | f3355 fall→taken，STA 1→0 | fall 12→7，STA 12→7 |
| E2 | bit7 清 0（i7=18 anim6, slot0） | 20 | 406 条逐行相同 | f3357 taken→fall，STA 0→1 | taken 81→49，fall 12→28，STA 12→28 |
| E1b | bit7 置 1（i7=56 knockback, slot2） | 9 | 2175 条逐行相同 | f3940 fall→taken，STA 1→0 | fall 4→0，STA 4→0 |

归因边界：从第一次命中起，槽自身状态已经分叉（初始化块写 $0316/$c7/$55/$4a,x），后续命中点比较的不再是同一个现场。表里后续行的「基线 —」就是分叉的直接读数。因此**单变量对照只认第一个命中点**，其余是同方向的重复观察，不是独立复现。

## 5. 变异电池 evidence/p5b51_battery.py

19 条，跑前写死预期：BASE 1／CAUGHT 14／VACUOUS 2／THROW 2／BAD 0（evidence/p5b51_battery_out.txt）。

两条预期在跑完后修正，理由留档：

* routesel 首版挑「第一条 i7>0 的派发」，那次调用的窗口里没有 E（路由到不含目标例程的 handler）⇒ 改了什么没有证人，实测 FAIL=[]，是构造性空变异。重做＝只挑窗口里有 E 的那次派发，选择子换成同带真实出现过的值，之后 C3e 变红。
* flipbit7all 首版预期 VACUOUS（以为 bit7 只有描述性证人）。实测 FAIL=["C5"]＝预期错了：`inc $03c1,X` 坐在 `bmi ph$80b7` 之后，Δ$03c1,x 恒等本身就是 $43,x bit7 的第二个机器证人，不只是 C4 那张打印表。

两条登记为无牙的 VACUOUS：dropP（P 层已按可达性降格，不构成跳过证据）、onlyF（各判据对空集都是真，空带要靠采集侧的零事件自检，那在 life 层）。

## 6. 可重复性

四带各两跑：stdout、jsonl、pin 全部逐字节相同（cmp 通过）。pin 表在 evidence/p5b51_pin_b{0..3}_r{1,2}.json（事件层计数、逐分支两腿计数、逐站 STA 次数与值改变次数、entered 分成、挂点失配、未反解 W、干预参数）。

复现命令（脚本随本批入库＝`evidence/p5b51_runs.sh`、`evidence/p5b51_iv.sh`；NODE 用 `/home/ft/.nvm/versions/node/v22.23.2/bin/node`）：

```bash
cd implementations/js/games/doubledragon_js/workshop
bash evidence/p5b51_runs.sh A   # 带 0 两跑＋E0/E1/E2（无 --iv-i7 版本，留作对照）
bash evidence/p5b51_runs.sh B   # 带 1 两跑；C=带 2；D=带 3
bash evidence/p5b51_iv.sh       # E0 假手术／E1 force1(i7=18 slot0)／E2 force0／E1b(i7=56 slot2)
node tools/armcond_life2.js /tmp/p5b51_bN_rX.jsonl --label bandN   # 分析层，结论行 FAIL=[]
node tools/armcond_ivdiff.js /tmp/p5b51_b0_r1.jsonl /tmp/p5b51_e1.jsonl \
     --site 'ph$08681' --guard 'ph$866d' --slot 0 --label e1        # 干预对照（site 要单引号，防 shell 展开 $）
python3 evidence/p5b51_battery.py /tmp/p5b51_b0_r1.jsonl            # 变异电池 19 条
```

干预必须带 `--iv-i7`：不带时 20 次命中全落在别的 handler，只能靠兜底还原，等于没有牙。

## 7. 本批不证明

* 不证明 $43,x bit7 之外字段的语义；不证明 117 个 $43,x 写手里谁在什么条件下清 bit7（anim6 的 ph$0868d 只是登记，未归属到玩法）。
* 不证明 ph$0a026 这个 jsr 就是置 bit7 的那只手（静态阅读＋「下次派发 bit7=1」的伴随读数，本批没有单独钩它）。
* 不证明带外行为：四带都是同一条 play/advance/bot 观测带族；带 0 只有槽 0/2/3 被派发，其余四槽零派发。
* 不证明清除站对 $4a,x 其它位的写入语义（ph$087b9 在观测带内从没改过 bit7）。
* 不命名 R-MOVE-2，不给「派发时机」下结论（那是 P5b10/P5b12 的调度层），不接 Game::tick()。

## 8. 开放项

1. ph$1930d `sta $4c,X` 与 ph$1935a `sta $004a,Y` 的别名/新槽分配归属（P5b22 已挂）。
2. 117 个 $43,x 写手的 bit7 清零侧归属（anim6 ph$0868d、state26 ph$087b3/ph$087a2/ph$087a7 已见形态，未成表）。
3. $03c1,x 的语义（本批只钉它与 bit7 的恒等）。
4. 静态守护支路里的 DEGRADED／TAIL-AMBIG 站点（35 处标记）的动态归属。
5. 带 0 anim6 的 12 次 STA 中 7 次 pre==post：值不变但仍写入，是「装载同一值」还是「重复装载」需与 $4a,x 位定义一起查。

## 9. 交领域线（Bacon）的口径

* 滑行 `d=3` 是 pose7scale_b 初始化块的一次性装载（ph$08810 `lda #$3 / sta $0316,X`），此后由 $43,x bit7 保证该块不再重跑；这与 P5b8/P5b28 的 $0316 参数生命周期不矛盾。
* 「handler 一次性初始化块」在领域侧是一个状态转换的副作用（首次进入该状态时装载 d/$c7/$55/$0325 等），不是每帧行为。各块的装载值：pose7scale_a d=2、pose7scale_b d=3、knockback d=3、slot_init_tail_b d=4、state72_table d=1。
* 「首次进入状态时装载参数」的条件在领域侧应写成状态转换的守卫，而不是帧计数器。
