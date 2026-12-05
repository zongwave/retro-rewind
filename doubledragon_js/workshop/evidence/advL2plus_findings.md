# b115：过关跳关配方 × 反应式 bot —— Stage 2+ 实战长带 3 条（全部 XCHECK PASS）

日期：2026-12-05 · 仓库零改动、无 git commit · 全部产物在本目录（/tmp/v60/b115）
配方出处：WS/evidence/advance_findings.md §0–§1（帧边界 poke `$34|=01`，过关链 INC $0422 游戏自走）。

## 0. 关键数字（最终）

| 带子 | 帧数 | poke 次数 | $0422 推进轨迹 | idiom_coverage | 执行指令 | machine_xcheck |
|---|---|---|---|---|---|---|
| tape_advL2.json (seed11) | 50000 | 3（f26219/f32742/f43856）| 0→1 三次（f26237/f32760/f43874；中间 f32539/f43645 死亡 init 归 0）| 100.00% | 511,769,773 | **PASS (level: state)**，1563 个 ok 抽样窗 |
| tape_advL3.json (seed23) | 60000 | 12（6 个入口窗×2 burst）| 0→1→2 六段（f15971+f16624 / f23126+f23192 / f36096+f36156 / f42672+f43325 / f50427+f50492 / f56558+f57211）| 99.98% | 625,175,656 | **PASS (level: state)**，1875 窗 |
| tape_advL4.json (seed37) | 60000 | 12（f6334–f11321 burst 链）| **0→1→2→…→12**（f6353→f11340，每次 +17~500 帧，12=弧终点值 $0C 停等前无崩溃；f15685 死亡 init 归 0）| 100.00% | 625,098,435 | **PASS (level: state)**，1875 窗 |

- 三条带合计 ~170k 帧 bot 实战，其中 **$0422≥1 的 Stage 2+ 帧数合计 ~69k**（L2 三段 6.3k+10.9k+6.1k≈23.3k；L3 六段 ≈36.9k；L4 f6353–f15685 连续 9.3k 帧横扫 Stage 2..12 素材）。
- 差分（30 bins 基线）：**新热冷块 4 块 / 10 ins 函数 / 16 新热字节**；hotreg 新带榜首次出现未证热段 119,915 instr（基线 30 bins 并集 uncovered=0，全是真新段）。
- L4 maxX=1006（历史 bot 带全部卡死在 x16≈496 墙；跳关链直接绕过）。

## 1. 工具与做法（仓库只读）

- `bot_play_adv{,2,3}.js`：WS/tools/bot_play.js 的 /tmp 打补丁副本（绝对 WS 路径 + ADV 参数），bot 在**自己机器上真注入** poke ⇒ bot 对 Stage 2+ 状态保持反应式；tape 落 pokes 字段供 xcheck/hotmap 双侧同帧重放。
- `hotmap_adv.js`：WS/tools/hotmap.js 的 poke/reset 感知副本（hotmap.js 原版不应用 pokes——直接用会把跳关效应从热图里丢掉）。注入语义=machine_xcheck：帧 F 的 frame() 完成后写，F+1 生效。
- 复验命令（原文）：`node WS/tools/machine_xcheck.js <FR> --tape <tape> --compiled --idiom`，日志 `xcheck_advL{2,3,4}.log`（含 compiled mode 131073 函数/901 例程头 + 末行 PASS）。
- 交叉验证：hotmap_adv 从带子重放出的指令总数与 bot 自跑 hotmap 完全一致（L2 511769773=、L3 625175656=、L4 625098435=）⇒ 带子重放轨迹与 bot 实跑逐指令一致。
- 配方复现锚点：tape_play1 头 6000f + poke f4000 → `$422 0→1 @f4418`，与 advance_findings 实录帧号一致（tape_v1p1.json + 内联 runner）。

## 2. 崩溃与配方节奏教训（本批新增）

1. **bot 局中 mode 0x0，过关链只在 mode 7 入口窗活**：反应式 bot 的 $420 在实战段恒=0x0（play1 恒=0x07），guard(`$948f`) 在 mode 0 **从不调度**——f5000 定时 poke（smoke2）$34=1 挂 7000 帧无响应，直到死亡 story-init 清掉。定时 poke 必须改**事件门**：`inGame && mode==0x07`。
2. **mode-7 入口窗极短（24–52 帧）但臂延迟也短**：入口窗内 far-dispatch ~2 帧一次，poke 后 **1–2 帧即 arm**（$34=11,$63f=1），到期 ~15f，INC $0422 ~17f——整链塞得进一个窗口（L2 f26219→f26237；L4 连发版最快 poke 后 19 帧）。play1 那种 100–400 帧 arm 延迟是长驻 mode7 下的低频相位，不冲突。
3. **burst 连发才进 Stage 3+**：单 poke 只到 Stage 2；死亡→CONTINUE→mode 0xb init 把 $422 写回 0，是"总关数上不去"的真凶。同窗 burst（gap 17–25f）第二次 poke 落在第一次 INC 之后（$34 尾清 AND#EE 后重新置 1），链自走 `1→2`；L4 里 burst 链式命中每个快进窗口，12 次 poke 打满 $422=12（=TBL-94E4[1] 弧终点值，按 §4.3 预测改走 $35|=$04 停等支——实测不死）。
4. **$0422=2 KIL 教训（b109 直写口径）在本合法链不复现**：链式 INC 直达 12 无 KIL、无 softlock（L4 全程 0 次 RESET；L2 唯一一次 f23503 softlock 发生在 poke #1 之前，与跳关无关）。
5. **bit0 忙时顺延**：poke 条件写 `$34|=1`（若 bit0 已置位则 +300f 顺延，不覆盖游戏自身 $34 演化），比盲写 $01 更接近过关生产者（ORA #$01）语义。
6. 长跑纪律：setsid 后台化时 `A && setsid ... &` 整链会被会话回收杀掉，必须让 setsid 独立成句（本批 3 次踩坑记录）。

## 3. 逐带证据

- **L2** run_advL2.log：`f26219 ADVPOKE #1 $34=0x1` → trace `f26220 $63f=0x1 $34=0x11 mode0x7 / f26234 $63f=0x81 / f26237 $422 -> 1`；后两次同型（f32742→f32760、f43856→f43874）。tape.resets=[23504]，xcheck 双侧同帧冷重启（日志两处 compiled mode 头）。deaths 12、entries 12。
- **L3**：每窗口双 poke（如 15953+15978）→ `$422→1 @f15971`、`→2 @f16624`（第二 INC 在 mode 0xf，靠 bit0 挂到位 + 下一次 guard 调度，arm 延迟 ~650f——负值 $63f 与 bit0 跨模式存活，链不需 mode7 常驻）。六段轨迹见 §0 表。
- **L4**：12 poke（f6334,6651,6968,8185,8802,9119,9436,10053,10370,10687,11004,11321）→ 连续 `0→1(f6353)→2(f6670)→3(f7935)→4(f8585)→5(f8821)→6(f9139)→7(f9789)→8(f10077)→9(f10388)→10(f10706)→11(f11023)→12(f11340)`，途经 mode 0x7/0xf/0x13/0xb/0x17/0x38/0x1b（快速 stage_init 弹跳）。
- guard 窗实测实录（guard_watch.js，pk3440.log）：f3440 poke→f3442 arm→f3457 $63f=81→**f3460 $422 0→1**，GUARD-run g#465–468 逐帧可见；同工具在 mode 0x0 全程 GUARD-run=0（教训 1 的直接证据）。

## 4. 热图与覆盖

`node hotmap_adv.js <FR> <tape> <out>`：
- hm_advL2.bin：frames 50000 instr 511769773 **idiom_coverage 100.00%** routines 901
- hm_advL3.bin：frames 60000 instr 625175656 **idiom_coverage 99.98%**（uncovered 119,566，见 §5）
- hm_advL4.bin：frames 60000 instr 625098435 **idiom_coverage 100.00%**

## 5. 差分：新热冷块（基线 30 bins：/tmp/v60/hm_*.bin 19 含 advance + /tmp/v60/sweep/hm_*.bin 11）

解析口径=cold_diff.js（逐字节照抄 hma_probe.js：cold 块内任一字节基线全冷且新带热 ⇒ 命中）。

| 块 phys | bytes | ins | 新热字节 | 命中带 |
|---|---|---|---|---|
| $1a6c0 | 1 | 1 | 1 | L3 |
| $1bcda | 7 | 3 | 7（L3）+2（L4 额外）| L3,L4 |
| $1bd1b | 7 | 3 | 7 | L4（L3 同址部分）|
| $1bd92 | 8 | 3 | 6 | L4 |
| **合计** | **23** | **10** | **16** | union=4 块/10 ins |

逐带：L2 = 0 块（纯 Stage 2 前段，基线 sweep 已覆盖）；L3 = 3 块/7 ins；L4 = 3 块/9 ins。

## 6. hotreg 口径 top 榜对照

- 基线 30 bins 并集：`union_instr 12,219,242,379 idiom_coverage 100.00% uncovered_instr 0 runs 0` ——基线无未证热段。
- 新带单跑 --top 30：
  - L2：uncovered 0（全在已证 span 内）。
  - L3：**uncovered_instr 119,566 / runs 43 / runs≥1000 18**，top: `phys$1bcda`(log$bcda,bank6) 15,817 instr；$1bcdd/$1bcdf 各 7,919；$1bce1..$1bcf1 一族各 7,703；$1bd1b/$1bd1e/$1bd20 各 5,848；$1bcf3..$1bcfa 各 1,855；$1a6c0 567；$1bd22..$1bd34 各 34（详见 hotreg_L3_top30.txt）。
  - L4：uncovered 349 instr / runs 29，top `phys$1bd92` 146 instr。
- 基线30+新带并集 --top 30（=增量口径）：uncovered 119,915 / runs 46，榜面与 L3 榜一致 + L4 的 $1bd92/$1bd94/$1bd97 尾巴。未证热段集中在 **bank6 log$bcda–$bd34 一族**（Stage 3+ 敌参/关卡表服务）——idiom 选区的下一批硬目标。
- 新热地址上的新执行指令 top（newhot_top.js，基线为零的地址）：合计 1,505,233 instr / 1814 addr / 1574 run，头部 = stage_advance 自旋 `phys$194b0/$194b2/$194b4` 各 182,427、bank5 `log$81a2/$81a5` 各 20,826、`log$a624-$a629` 19,152、$1bcda 15,823、bank7 `log$dd17-$dd21` 7.7–15.5k 族（见 newhot_top_union.txt）。

## 7. 产物清单

tapes：tape_advL2/3/4.json（{frames,pokes,resets}）· 热图：hm_advL2/3/4.bin（另有 bot 自跑 hm_advL*_bot.bin 做交叉验证）· 日志：run_advL{2,3,4}.log、xcheck_advL{2,3,4}.log、hm_advL{2,3,4}.log、smoke*.log、gwatch*.log、pk3440.log · 工具副本：bot_play_adv{,2,3}.js、hotmap_adv.js、guard_watch.js、cold_diff.js、newhot_top.js、hotreg_*.txt、cold_union.txt、base30.txt
