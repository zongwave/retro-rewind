# Sabotage（Apple II, 1981）内存与数据布局

本文记录复刻所依据的已验证事实：地址图、软开关、主循环节律、实体数组和数据表。
所有地址均为 6502 地址；数值为十六进制（除特别注明）。事实来源是游戏自身代码与
`workshop/translated/layout.json` 的 535 个标签，不转载第三方注释清单原文。

## 1. 地址图

| 范围 | 用途 |
|---|---|
| `$0000-$00FF` | 零页。`$74-$8F` 为各例程的临时变量（`]tmp`、`]hires_ptr`、`]draw_*` 等），不跨例程保存 |
| `$0400-$07FF` | 文本页 1。标题/说明文字；每行 40 字节，行地址见 `text_line_addrs` |
| `$1D00-$1FFF` | 启动桩（768 字节）。填屏幕洞、擦除自身、把 `$2000-$5FFF` 搬到 `$4000-$7FFF`、设置监视器向量，然后跳 `$42BC` |
| `$2000-$3FFF` | HIRES 图形页 1（8 KB，280×192 像素） |
| `$4000-$71D3` | 游戏程序（重定位后）。48 段代码共 6,796 字节 / 3,163 条指令 |
| `$71D3-$7FFF` | 程序尾部填充/残留数据 |

启动链：

```
$1D00 FillHoles     填 8 个文本屏幕洞（校验图案）
$1D50 EraseStart    把 $1D00-$1D4F 写成 NOP
$1D5A CopyLoop      $2000-$5FFF -> $4000-$7FFF（40 页）
$1D78               set_to_one=1, set_to_20=$20，设置 BRK/RESET/NMI/IRQ 向量
$1DB2 jmp $42BC     EraseAndStart：清 $1D00-$1FFF，跳 $4000
$4000 ColdInit      清分数
$400E WarmInit      更新最高分、打印标题、等 Y/N、初始化
$40B4 MainLoop      主循环
```

`$42BC EraseAndStart` 会把 `$1D00-$1FFF` 清零后再进 `ColdInit`，所以运行期不再需要启动桩。
复刻版在构建期把 48 段代码编译成 JS 并在首次进入 `$4000` 后把代码字节抹成 `$FF`，
运行时不执行任何镜像指令。

## 2. 软开关与输入

| 符号 | 地址 | 用途 |
|---|---|---|
| `KBD` | `$C000` | 最近按键（bit7=1 表示有键） |
| `KBDSTRB` | `$C010` | 清键盘选通 |
| `SPKR` | `$C030` | 翻转扬声器（声音由 `MakeSounds` 的延时循环产生） |
| `TXTCLR` | `$C050` | 显示图形 |
| `TXTSET` | `$C051` | 显示文本 |
| `MIXCLR` | `$C052` | 全屏图形（非混合） |
| `TXTPAGE1` | `$C054` | 显示页 1 |
| `HIRES` | `$C057` | HIRES 图形 |
| `BUTN0` | `$C061` | 0 号手柄按钮 |
| `PADDL0` | `$C064` | 0 号模拟 paddle（`PADDL0,x` 读 0/1） |
| `PTRIG` | `$C070` | 触发 paddle 放电 |

进入游戏时依次写 `TXTCLR`、`MIXCLR`、`HIRES`、`TXTPAGE1`；游戏结束回标题时写
`TXTSET`、`TXTPAGE1`。

输入约定：

- 炮塔角 `angle` 取值 1..55：1=正右，28=正上，55=正左；输入被限制在 `[4,52]`。
- 键盘 `D` 使 `desired_gun_angle += 6`（上限 52），`F` 使其 `-= 6`（下限 4）；
  其他按键直接开火。
- Paddle 读取把 0..255 压到 0..48，再映射为 `52-angle`（翻转方向）。
- 炮塔每帧最多转动 4 个角度单位（`cur_gun_angle` 追赶 `desired_gun_angle`）。
- 鼠标/触摸在网页端映射到原机 paddle 的 `0.2..0.9`。

## 3. 主循环节律

主循环 `$40B4` 没有 vblank 同步，跑得和 6502 一样快。实测 20,000 帧共
954,972,252 周期，平均 **47,749 周期/帧**（1.023 MHz 下约 **21.4 帧/秒**），
随场上实体数量在 41k–51k 周期间波动。

每帧顺序（`MainLoop`）：

1. `delay_ctr != 0`：只递减并跳到更新段（用于清场/切模式）。
2. 轰炸模式且 `bomb_drop_ctr == 0`：切回直升机，`delay_ctr=100`，`flier_height_cap=0`。
3. `heli_mode_ctr` 递增；到 `$300`（768 帧）时：
   - `delay_ctr=6`，`flier_height_cap++`；
   - 高度上限到 6 后回到 1，`delay_ctr=100`，进入轰炸模式；
   - 轰炸模式投完 `(difficulty+1)*4` 颗炸弹后回直升机，`difficulty` 递增（上限 5）。
4. `CheckSabotage` → `UpdateParas` → `CheckButton` → `MakeSounds` → `UpdateShells`
   → `UpdateBombs`。
5. `drop_event_ctr` 每 21 帧触发一次 `TryDropPara` + `TryDropBomb`。
6. `DoUpdates`：`UpdateFliers` → `CheckButton` → `MakeSounds` → `UpdateShrapnel`，
   每 256 帧顺带校验屏幕洞（复制保护）。
7. 炮塔未爆炸时 `RedrawGun`。
8. `flier_create_ctr` 每 10 帧触发一次 `TryCreateFlier`。
9. 读键盘/ paddle；更新炮塔角；若 `exploding_gun_ctr != 0` 则播放 100 帧爆炸后回
   `WarmInit`。

关卡状态：

- 直升机阶段：6 轮 × 768 帧，`flier_height_cap` 从 0 递增，直升机一轮比一轮低。
- 轰炸阶段：投弹数 `(N+1)*4`，`N` 从 0 开始，最大 5。
- `difficulty` 0..5 同时决定空投/造机概率（见 `para_thresholds` / `flier_thresholds`）。

## 4. 全局变量（`$42D5-$42F3`）

| 地址 | 名称 | 含义 |
|---|---|---|
| `$42D5` | `active_bomber_count` | 非零表示场上有轰炸机（声音用） |
| `$42D6` | `drop_event_ctr` | 空投/投弹冷却，初值 30，周期 21 |
| `$42D7` | `flier_create_ctr` | 造机冷却，初值 30，周期 10 |
| `$42D8` | `btn_fire_ctr` | 按钮开火冷却 |
| `$42D9` | `delay_ctr` | 清场/切模式倒计时 |
| `$42DA` | `bomber_mode_flag` | 0=直升机，非零=轰炸 |
| `$42DB` | `bomb_drop_ctr` | 本波剩余投弹数 |
| `$42DC` | `paddle0_prev` | paddle 0 上次角度 |
| `$42DD` | `paddle1_prev` | paddle 1 上次角度 |
| `$42DE` | `paddle_num` | 当前选择的 paddle（0/1） |
| `$42DF` | `paddle_sel_flag` | 是否已锁定 paddle |
| `$42E0` | `difficulty` | 总难度 0..5 |
| `$42E1` | `desired_gun_angle` | 目标炮塔角 `[4,52]` |
| `$42E2` | `heli_mode_ctr` | 16 位模式计数器，`$300`=768 帧 |
| `$42E4` | `rng_state` | 16 位伪随机状态 |
| `$42E6` | `high_score` | 最高分（16 位） |
| `$42E8` | `exploding_gun_ctr` | 0=正常，`$FF`=开始爆炸，其余=倒计时 |
| `$42E9` | `old_gun_angle` | 上一帧炮塔角（擦除用） |
| `$42EA` | `cur_gun_angle` | 当前炮塔角 |
| `$42EB` | `cur_score` | 当前分数（16 位） |
| `$42ED` | `para_drop_thresh` | 空投概率（0..255） |
| `$42EE` | `flier_create_thresh` | 造机概率（0..255） |
| `$42EF` | `flier_height_cap` | 直升机高度档 0..5 |
| `$42F0` | `set_to_one` | 启动桩置 1；为 0 时跳过大部分更新（复制保护） |
| `$42F1-$42F3` | 填充 | 未使用 |

## 5. 实体数组

### 5.1 炮弹 Shell：8 槽 × 9 字节，`$42F5`

`$42F4` 的 `shell_base` 是独立的初始化变量；8 个槽从 `$42F5` 开始，每槽 9 字节。

| 槽内偏移 | 名称 | 含义 |
|---|---|---|
| +0 | `shell_active_flag` | 0/1 |
| +1/+2 | `shell_x_hi` / `shell_x_lo` | X 位置 8.8 定点 |
| +3/+4 | `shell_y_hi` / `shell_y_lo` | Y 位置 8.8 定点 |
| +5/+6 | `shell_dx_hi` / `shell_dx_lo` | X 速度 |
| +7/+8 | `shell_dy_hi` / `shell_dy_lo` | Y 速度 |

槽地址：`$42F5 + 9*i`，`i=0..7`。`FireShell` 找空槽；`UpdateShells` 负责移动、
擦除、碰撞和可转向炮弹的转向。

### 5.2 飞行器 Flier：4 槽 × 10 字节，`$4345`

`$4344` 的 `flier_base` 是独立的初始化变量；4 个槽从 `$4345` 开始，每槽 10 字节。

| 槽内偏移 | 名称 | 含义 |
|---|---|---|
| +0 | `flier_old_status` | 上一帧状态 |
| +1 | `flier_old_y` | 上一帧 Y |
| +2/+3 | `flier_old_x_hi/lo` | 上一帧 X（列 / 列内像素） |
| +4 | `flier_status` | 0=停用，2=直升机右，4=直升机左，6=轰炸机右，8=轰炸机左 |
| +5 | `flier_y` | 当前 Y |
| +6/+7 | `flier_x_hi/lo` | 当前 X（列 / 列内像素） |
| +8 | `flier_x_vel` | X 速度 |
| +9 | `flier_y_vel` | Y 速度（恒 0） |

槽地址：`$4345 + 10*i`，`i=0..3`。

### 5.3 伞兵 Para：8 槽 × 5 字节，`$4369`

| 偏移 | 名称 | 含义 |
|---|---|---|
| +0 | `para_status` | 0=停用，`$FF`=无伞自由落体，>0=开伞下落，<0=开伞前倒计时 |
| +1 | `para_old_status` | 上一帧状态 |
| +2 | `para_xpos` | X 列 0..39 |
| +3 | `para_ypos` | 当前 Y 0..191 |
| +4 | `para_old_ypos` | 上一帧 Y |

槽地址：`$436D + 5*i`，`i=0..7`。落地后的伞兵不在此数组，而是累加到
`ground_height` 表。

### 5.4 地面高度 Ground：40 列，`$43E5`

`ground_height[0..39]`，只有 1..36 列使用。值表示该列堆积高度；伞兵落到
`180 - 5*ground_height[col]` 行。炮塔基座占 16..21 列，其中 18/19 列是炮管基座；
初始值 16=3、17..20=4、21=3，其余 0。

### 5.5 碎片 Shrapnel：14 槽 × 12 个并行数组，`$5850-$58F8`

| 地址 | 数组 | 含义 |
|---|---|---|
| `$5850` | `shrp_xlo_x8` | X 列内像素 ×8 |
| `$585E` | `shrp_xhi` | X 列 0..39 |
| `$586C` | `shrp_xvel` | X 速度（有符号） |
| `$587A` | `shrp_y` | Y 0..191 |
| `$5888` | `shrp_yvel` | Y 速度（有符号） |
| `$5896` | `shrp_status` | 生命周期/状态 |
| `$58A4` | `shrp_color` | 颜色 |
| `$58B2` | `shrp_old_xlo_x8` | 上一帧 X 列内像素 ×8 |
| `$58C0` | `shrp_old_xhi` | 上一帧 X 列 |
| `$58CE` | `shrp_old_y` | 上一帧 Y |
| `$58DC` | `shrp_old_status` | 上一帧状态 |
| `$58EA` | `shrp_old_color` | 上一帧颜色 |

每个数组 14 字节，槽 `i` 取各数组的 `+i`。`AddShrapnel` 用严格轮转分配槽位；
爆炸类型 0=伞兵、1=落地/打伞的伞兵、2=直升机/轰炸机、3=炸弹、4=炮塔（向上炸）。

### 5.6 炸弹 Bomb：2 槽 × 9 字节，`$6B49`

| 偏移 | 名称 | 含义 |
|---|---|---|
| +0 | `bomb_old_status` | 上一帧状态 |
| +1 | `bomb_old_x_lo` | 上一帧 X mod 7 |
| +2 | `bomb_old_x_hi` | 上一帧 X div 7 |
| +3 | `bomb_old_y` | 上一帧 Y |
| +4 | `bomb_status` | 0=停用，<0=向左，>0=向右 |
| +5 | `bomb_x_lo` | 当前 X mod 7 |
| +6 | `bomb_x_hi` | 当前 X div 7 |
| +7 | `bomb_y` | 当前 Y |
| +8 | `bomb_vel_idx` | 速度表索引 |

槽地址：`$6B49 + 9*i`，`i=0..1`。

## 6. 数据表

| 地址 | 名称 | 规模/说明 |
|---|---|---|
| `$440D` | `para_thresholds` | 6 字节，按难度 0..5 的空投概率（/256） |
| `$4413` | `flier_thresholds` | 6 字节，按难度 0..5 的造机概率（/256） |
| `$46D5` | `gun_addrs` | 20 个 16 位地址：19 张炮塔位图 + 1 张空白擦除图 |
| `$472D-$4ABD` | `gun_img_00..18` | 19 × 48 字节（6 列 × 8 行） |
| `$4D5E` | `hires_addr_hi` | 192 字节，每行 HIRES 地址高字节 |
| `$4E1E` | `hires_addr_lo` | 192 字节，每行 HIRES 地址低字节 |
| `$4EDE` | `xc_to_byte` | 280 字节，X 像素 → 屏幕字节列 |
| `$4FF6` | `xc_to_pixel` | 280 字节，X 像素 → 位掩码 `2^(x mod 7)` |
| `$5658` | `shrapnel_addrs` | 7 个 16 位地址（空白 + 6 种碎片） |
| `$5B4A` | `para_addrs` | 7 个 16 位地址（`trooper_0..6`，行走动画） |
| `$5B64-$5BB7` | `trooper_0..6` | 7 × 12 字节伞兵位图 |
| `$6277` | `flier_rows` | 6 字节，按难度限制飞行器最低行 |
| `$641F` | `flier_addrs` | 5 个 16 位地址（未用 + 直升机右/左 + 轰炸机右/左） |
| `$642A-$6889` | 飞行器位图 | 每种 7 张 4×10 位图（40 字节/张），共 4 组 |
| `$6B5B` | `bomb_dx` | 54 字节，炸弹 X 速度分量（`$6B5B..$6B90`；旧记 16 字节系误，DISASSEMBLY 的连续 `.byte` 块与启动后 RAM 镜像一致收在 `$6B90`） |
| `$6B91` | `bomb_dy` | 54 字节，炸弹 Y 速度分量（`$6B91..$6BC6`，紧接 `bomb_offsets` 之前） |
| `$6BC7` | `bomb_offsets` | 7 字节，炸弹绘制行偏移 |
| `$6BCE` | `bomb_images` | 8 字节，炸弹位图 |
| `$6CD8-$6D77` | `sound0..9` | 10 个声音模式，每个 16 字节延时表 |
| `$6D78` | `sound_addrs` | 10 个 16 位地址 |
| `$71A3` | `text_line_addrs` | 24 个 16 位地址（文本页 1 的行首） |

HIRES 行地址公式（复刻版 `web/main.js` 与 `tools/check_hires_map.js` 使用）：

```
base(y) = $2000 + (y & 7) * $400 + ((y >> 3) & 7) * $80 + (y >> 6) * $28
```

该公式与游戏自带 `$4D5E/$4E1E` 表逐项吻合（已捕获的 160/192 条全部一致）。

## 7. 声音

`MakeSounds` 每帧最多播放一个 16 步模式：每个模式项是“两次扬声器点击之间的延时”，
0 表示静音。`sound_event_num` 为当前模式（0..9，`$FF` 表示无事件），
`sound_event_ctr` 为 0..15 的步进。炸弹下落时强制使用模式 5（警报优先）；
轰炸机在场时若无其他事件则用模式 9；否则播放模式 0 作为背景。

复刻版目前只统计 `SPKR` 翻转事件，不合成音频；数据表和时序已保留，便于后续接
WebAudio。

## 8. 复制保护与作弊地址

- 启动桩在文本页 8 个屏幕洞写入图案；`DoUpdates` 每 256 帧用
  `$428B` 的算法重算并比对，不符则 `SelfDestruct`（清空内存并死循环）。
- `$1D00-$1D4F` 在启动后写成 NOP；`$1D00-$1FFF` 在 `EraseAndStart` 中清零。
- 已知测试/作弊地址（原机内存补丁）：
  - `$40FC = 01`：加快直升机难度推进；
  - `$58F8 = 60`：关闭 sabotage；
  - `$6A78 = 00`：忽略炸弹命中。

复刻版保留 `set_to_one` 语义：为 0 时跳过 `CheckSabotage`/`UpdateParas` 等更新，
与原机一致。

## 9. 复刻代码映射

| 原机 | 复刻 |
|---|---|
| `$4000-$71A3` 指令 | `workshop/gen/sabotage.prg.gen.js`（3,163 条指令 → JS 函数） |
| 全量注释反汇编 | `docs/DISASSEMBLY.md`（启动桩 + 程序区全部字节，逐条中文注释） |
| 冷启动非代码 RAM | `workshop/gen/sabotage.data.gen.js`（5,633 字节） |
| 48 段代码范围 | `workshop/gen/sabotage.code.ranges.json` |
| 总线/软开关 | `workshop/boards/sabotage/machine.js` |
| 主循环/渲染 | `workshop/web/main.js` |
| 语义例程层 | `idiom/`（50 个例程 / 13 个域，96 个可调用目标全覆盖；全部手写语义实现） |
| 扬声器音效 | `machine.js` 记录 `$C030` 翻转周期；`web/main.js` 生成 48 kHz PCM |

## 10. 验证

```bash
# HIRES 行地址回归
node workshop/tools/check_hires_map.js

# 单帧/拼图离线渲染
node workshop/tools/render_frames.js --frames 1163 --scale 2 --out /tmp/g.png

# 20k 帧编译模式差分（0 mismatch 为通过）
node workshop/tools/a2_xcheck.js --frames 20000 \
  --golden evidence/golden.fuzz20000.trace.json --compiled \
  --tape evidence/tape.fuzz20000.json

# 覆盖率
node workshop/tools/coverage.js --tape evidence/tape.fuzz20000.json

# 重新生成全量注释反汇编
SABOTAGE_BIN=/path/to/Sabotage node workshop/tools/gen_disassembly.js
```

当前基线：20,000 帧 **0 mismatch**；fuzz20k 单带覆盖 **6,048/6,796 字节（88.99%）**，
九条定向注入带并集 **6,796/6,796 字节（100%）**。全部 JSR/JMP 目标由命名例程 span
覆盖，闸门为 `node workshop/tools/check_idiom_coverage.js`。
