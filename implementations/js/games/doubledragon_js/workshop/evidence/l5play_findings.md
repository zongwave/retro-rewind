# b129「落地即实战」跳关带批 —— Stage 4/6/8 到达+实战 3 条（全部 XCHECK PASS）

日期：2026-12-06 · 全部产物在 /tmp/v60/l5play（工具/日志/热图）+ WS/tapes/tape_play_l{4,6,8}.json + 本文。
配方出处：WS/evidence/advance_findings.md（poke `$34|=01`→guard arm→到期→INC $0422 自走）+ advL2plus_findings.md 六条勘正。
快照纪律：开工 `git log -1` = **5e1ca7df**（12-06 12:46）。录制/复放期间同事把 HEAD 推到 434edd2，
但 `git diff --name-only 5e1ca7df..HEAD -- doubledragon_js/` = index.html + 2 个 evidence md + equivalence-debt.txt，
**machine/idiom/gen/boards 零改动** ⇒ 录制与复放代码语义同一（compiled 头 131073 函数/911 例程与 idiom 现态一致）。

## 0. 关键数字（最终交付带）

| 带子 | 帧数 | poke | $0422 轨迹（poke→INC 帧） | LANDING | 该关存活帧 | 落地后实战帧 | maxX | deaths/resets |
|---|---|---|---|---|---|---|---|---|
| tape_play_l4.json (seed53) | 100000 | 3（f5958/5978/6630）| 0→1(f5977)→2(f6630)→**3(f7014)** | f7014 | **19313**（至 f27040 死亡）| 92986 | 1006 | 10 / [36434,60458] |
| tape_play_l6.json (seed3) | 100000 | 5（f6054/6074/6126/7391/8041）| 0→1(f6073)→2(f6126)→3(f7391)→4(f8041)→**5(f8059)** | f8059 | **14854**（至 f23566 死亡；差 146f 未满 15k，见 §4）| 91941 | 1006 | 13 / [29986,55715,87693] |
| tape_play_l8.json (seed61) | 100000 | 7（f5980/6000/6652/7917/8567/8587/9295）| 0→1(f5999)→2(f6652)→3(f7917)→4(f8567)→5(f8585)→6(f9295)→**7(f9353)** | f9353 | **3858**（至 f13211 死亡；Stage8 生存墙见 §4）| 90647 | 1008 | 16 / [38149,60843,86393] |

machine_xcheck（全长 100000f，`--compiled --idiom`，golden 侧同 poke/同 reset 注入）：

```
$ node WS/tools/machine_xcheck.js 100000 --tape WS/tapes/tape_play_l{4,6,8}.json --compiled --idiom
compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59874 idiom: 911 例程
frame 99999: ok (29788 cyc)
MACHINE XCHECK PASS (level: state)   ×3（各 3125 个 ok 抽样窗，含 poke/INC/LANDING/reset 窗）
```

交叉验证：hotmap_adv 带子复放指令数 = bot 自跑指令数逐带相等
（l4 1,035,555,416 =；l6 1,026,310,918 =；l8 1,035,516,645 =）⇒ 复放轨迹与实跑逐指令一致。

## 1. 配方勘正（本批新增，相对 advL2plus 六条）

1. **链起点必须放在 stage-1 推墙段（f≥5800 起门），不能在剧情首窗（~f3.4k）**：首窗即 poke → bot 被空投进
   Stage 2 战斗，~2-6k 帧内死亡归零，链在死亡循环里空转（48 poke/100k 帧全部卡 0→1→2→死）。
   墙区（x16≈496 敌潮循环）mode7 窗每 ~300-600f 复发，链 2-3k 帧打满 target，落地时 bot 几乎没进过战斗。
2. **poke 门扩到 stage_init 弹跳模式 {0x7,0xf,0x13,0x38,0x1b}**：guard far-dispatch 在这些模式同样调度
   （INC 实测落在 0xf/0x13/0xb）。b115 的「mode==0x07」门是 mode-0 战斗态的必要条件，不是全部门。
   扩门后窗口密度从 ~7k 帧/窗提到 ~300-600f/窗，五跳链 f6054→f8059（2.0k 帧）。
3. **「6 号位墙」与 0xb 门**：target=7 时链必在 6 落地进 stage_init（INC#6 落 mode0xb），init 序列后无再入窗 →
   bot 在 Stage 7 战死前等不到第 7 窗（8 个 seed 全部止步 6，轨迹逐字节同构）。把 0xb 也加入门（死亡 CONTINUE 段有
   `inGame` 旗标挡住，不会误发）→ f9295 poke#7 在 0xb 内命中，INC#7@f9353 落地。0xb 是「init 大类」模式，
   stage-init 与 continue-init 共用，靠 inGame 区分。
4. **一 poke 一 INC 门（incLanded）**：下一个 poke 必须等上一个 poke 的 $422 实际变化（死亡归零则立即作废重排），
   彻底消除「双 INC 超调」。target 精确命中，三带无一过冲。
5. **中间值（3/5/7）落地无异常**：无 KIL、无因跳关链导致的 softlock（b109 直写 $0422=2 KIL 不复现，含奇数值）。
   三带的 softlock reset 全部发生在落地→战死→Stage-1 墙段，与纯 bot 带同型（tape.resets 落盘、xcheck 双侧同帧冷重启）。
6. **落地封链**（LANDING 后永不再 poke）实测可行：$422 归零后不带再跳，bot 以正常死亡/续关节奏跑到带尾。

## 2. 逐带到达证据

poke 帧号 = bot 与 xcheck 同口径（帧 F 的 frame() 完成后写 `$34|=01`）。完整轨迹见 §0 表；
日志 /tmp/v60/l5play/run_play_l{4,6,8}.log（`ADVPOKE`/`$422 ->`/`LANDING`/`SOFTLOCK` 全事件），
xcheck 日志 xcheck_play_l{4,6,8}.log。l8 的 INC#6 观测到 `$63f=0x80`（剧情即时到期路 $1CDB4），其余 INC 均走
`0x81` 奇路到期——两种到期路在同一链上混跑无碍，两侧对拍一致。

## 3. 新热量化（vs 38-bin 基线 = /tmp/v60/hm_*.bin 27 + sweep/ 11；Float64 1MB 口径）

复放热图 hm_play_l{4,6,8}.bin（hotmap_adv.js，poke/reset 感知）。逐带新热（基线全冷∧新带热）：

| 带 | 新热 phys 地址 | 新热指令 | 指令骨架段 | ≥32B 段 |
|---|---|---|---|---|
| l4 | 463 | 391,653 | 41 | 8 |
| l6 | 161 | 7,366 | 12 | 1 |
| l8 | 22 | 595 | 3 | 0 |
| **并集** | **638** | **399,614** | **56** | **9** |

≥32B 连续段清单（l5p_seg.js，指令址骨架口径；字节连续性口径直方图天然碎裂，勿用）：

```
phys$1bac5-$1bb30 bank6 log$bac5-$bb30 span108B heat279707  ← 主新热（l4）
phys$1ba8c-$1bab5 bank6 log$ba8c-$bab5 span42B  heat16778   （l4）
phys$975a-$9789   bank2 log$975a-$9789 span48B  heat4674    （l4）
phys$9718-$9754   bank2 log$9718-$9754 span61B  heat4627    （l4）
phys$18b5e-$18bc7 bank6 log$8b5e-$8bc7 span106B heat1277    （l4）
phys$1c2a5-$1c322 bank7 log$c2a5-$c322 span126B heat928     （l6）
phys$9c7f-$9cc4   bank2 log$9c7f-$9cc4 span70B  heat418     （l4）
phys$9cdc-$9d01   bank2 log$9cdc-$9d01 span38B  heat289     （l4）
phys$8b40-$8b70   bank2 log$8b40-$8b70 span49B  heat286     （l4）
```

热段榜（未截断 top）另有 `phys$1bb34-$1bb3f` 12B heat52400、`phys$1ba83/$1bab9` 各 5B heat6288、
`phys$9130-$914e` 31B heat2732（l6）、`phys$1d051-$1d05c` 12B heat2172（l6）——与主段同属一族。
**bank6 log$ba83–$bb3f 是本批最大新热族**（Stage 4-5 关卡表/敌参服务，与 b115 的 $bcda–$bd34 族相邻但不同段）。

- hotreg 口径（地道层已证 span 扣除）：新 3 带并集 `idiom_coverage 100.00% uncovered_instr 3`
  （唯一未证 phys$1bd3e，1B/3 instr）——新热几乎全部落在已证 idiom span 内（idiom 已到 911 例程，b115 时 901），
  **本批不产生 idiom 债务**。
- cold_diff（b115 口径，translated/static_audit 冷块）命中 **0 块**：新热点不在冷块清单内（在已分类热区的
  「基线未执行」部分）——静态产料与实战新热两口径正交，b127/b128 的 498 冷块不受本批影响。

## 4. 未达成项与归因（如实）

- **「该关实战 ≥15000 帧」**：l4 达标（19313）；l6 最佳 14854（差 146f，6 seed 扫批最优；15000 需 bot 在 Stage 6
  多活半分钟）；l8 天花板 ~3.6-3.9k（6 seed 全扫，3257-3858，Stage 8 敌潮强度对无防守动作的 reactive bot 是硬墙）。
  归因=bot 技能（无血量感知/不撤退），非配方或复刻缺陷；三带落地后实战帧均 ≥90k（含死亡-CONTINUE 循环），
  「跳关落地停等不死」在 3/5/7 全部成立。
- 死亡清 $0422 后不再 poke 是任务停法约束 ⇒ 单带单落地，目标关存活无法靠再 poke 延长。

## 5. 下批建议

1. Stage 9/11/12（target 8/a/b）同配方（门含 0xb），预计 bank6/bank7 更高阶关卡表新热；$0422=12 停等支可录
   「停等支专带」（advL4 已证不死）。
2. bot 加血量撤退动作（$37 血量读）后重录 l6/l8，目标 framesAtTarget≥15000。
3. 新热族 bank6 log$ba83–$bb3f / bank2 log$91xx-$9dxx / bank7 log$c2a5 建议进 proven_closure/segmap 例行核对，
   确认 911 例程已全覆盖（本批 hotreg uncovered=3 为唯一尾巴 phys$1bd3e）。
4. 三条带的落地段（f7-9.4k）是 Stage4/6/8 **首进**画面，tilescan/PPU 断言批可直接截取复用。

## 6. 产物与命令

- 带子：WS/tapes/tape_play_l{4,6,8}.json（{frames,pokes:[[52,1]],resets}）
- 热图：/tmp/v60/l5play/hm_play_l{4,6,8}.bin（复放，与 bot 自跑 hm_*_bot.bin 指令数相等）
- 日志：run_play_l*.log、xcheck_play_l*.log、hm_play_l*.log、扫批 run_s{6,8}_*.log、榜 seg_*.txt、hotreg_new3.txt
- 工具（/tmp，仓库零改动）：bot_play_l5p.js（bot_play_adv3 的 target-封链+incLanded+宽模式门改本）、
  hotmap_adv.js（b115 副本）、l5p_seg.js（指令骨架新热段）、l5p_diff.js（字节口径新热统计）
- 复验：`node WS/tools/machine_xcheck.js 100000 --tape WS/tapes/tape_play_l4.json --compiled --idiom`（l6/l8 同型）
