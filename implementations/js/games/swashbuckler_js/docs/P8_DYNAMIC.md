# P8 动态取证：游戏已在本机 apple2js 里真跑起来（2026-12-10）

> 本文件是 P8 的**一手动态证据**记录。与 P6/P7 的"推断规格"不同，这里每条都有可复现的
> 采样脚本与内存/hires dump 支撑。复现配方见 `workshop/tools/a2js_session.spec.ts`。

## 1. 结论先说

1. **母盘在 apple2js 里能装完并进入游戏**：`cpu.reset()` 后自动引导链（DOS autoboot →
   T0/T1/T2 s0 链 → 自研快速装载器 `$B8C0-$BFFF`）把游戏搬到内存，约 **28.5M cycles**
   装载结束，之后 hires 页 `$2000-$3FFF` 持续被绘制 —— 画面就是 Swashbuckler 本尊
   （船舱/蛛网/吊人 + 两名击剑者 + 底部骷髅 + 6 位分数）。参考图
   `workshop/frames_dyn/cap_sheet.png`（20 个稳定帧拼图）。
2. **不需要自写 nibblizer**：apple2js `DiskII.setBinary(..., "do", ...)` 的 nibblization
   就是标准 DOS 3.3，游戏自研装载器的地址域/数据域校验全部通过（`test/nibcheck.spec.ts`
   独立解码器 96 fields / badTracks=0 PASS）。**勘误上一会话的"非标准编码"结论**：
   错因是 (a) `createDisk("do", {...})` 未传 volume（undefined→NaN→地址域成 `AA AA…`）；
   (b) 解码器把地址域按 6-and-2 解 —— 地址域是 **4-and-4**：`D5 AA 96` + 4 对 `(xx,yy)`，
   `val = ((xx<<1)|1) & yy`，域间**无 D5 分隔**；只有数据域是 6-and-2。
3. **卡死不来自锁，来自 apple2js 的 1 秒 drive-off `window.setTimeout`**（jsdom 真定时器）。
   在 `cpu.reset()` **之前** 执行 `window.setTimeout = () => 0` 即可。`NibbleDiskDriver.tick()`
   是空函数，不依赖 wall-clock，所以**不需要**用 `Atomics.wait` 模拟 1MHz。
4. **长时段必须用 `cpu.stepCycles(n)`**；`stepCyclesDebug(N, cb)` 只适合短窗口事件采样
   （用它跑 24M cycles 时 PC 在 1M 后崩成 `$0000`）。

## 2. 装载器（实测，与 P7 静态推断一致）

| 地址 | 作用 | 证据 |
|---|---|---|
| `$B8DC` | 等数据域 `D5 AA AD` → 6-and-2 解到 `$BC00/$BB00` → `($3E),Y` 落地；成功 `RTS@$B8DB`，失败 `SEC;RTS@$B943` | 采样事件 `DATARD/DATAOK dst=$b500,$b400,…` |
| `$B944-$B99F` | 读地址域（4-and-4）→ `$2F`=vol `$2E`=trk `$2D`=sec `$2C`=chk，累加校验 `$27`，`TAY/BNE` 即失败；再等 epilogue `DE AA`；成功 `CLC;RTS@$B99E` | 采样 `ADDROK vol=254 trk=2 sec=N` |
| `$B9A0-$B9FC` | 寻道：`$2A`=目标轨 `$2B=$60`(slot/drive) `$478`=当前轨；`$B9EE` SEC→奇=phase ON / `$B9F1` CLC→偶=OFF；延迟子程序 `$BA00`，表 `$BA11/$BA1D` | 采样 `SEEK->/SEEKdone` |
| `$478` | **半轨单位**（实测 `cur478=4` 时物理磁道=2；每 2 次 SEEKdone 走 1 轨） | `drive.track>>2` 对照 |
| `$BA29+ / $BA96+` | TRANS62 写表 / DETRANS62 读表（代码 `EOR $BA00,Y`） | 静态 |
| 装载图 | dsk 偏移 X → 内存 `X+0x9100`；`$A100-$B5FF = dsk[0x1000,0x2600)` | 逐字节核对 |

采样到 track2 sec1..15 依次落地 `$B500/$B400/$B300…`（页指针 `$3E/$3F` 递减）——
装载是**慢**（每扇区要若干转）而不是死锁。

## 3. 游戏运行时结构（`$0A00-$1FFF` 是本体，不是 `$A100`）

装载器搬完后的**可执行本体在低页 `$0900-$1FFF`**；`$A100-$B5FF` 只是装载期暂存。
以下为 `workshop/tools/disasm_mem.js` 从 `cap_mem.bin`（驱动态内存镜像，未入库）反汇编所得。

### 3.1 主循环 `$0A91`
```
$0A91 JSR $0B43        ; 物理/位置更新（见 3.3）
$0A94 BIT $EC          ; bit7 = 有新键
$0A96 BMI $0AB3
      LDA #$80 / ORA $EC / STA $EC      ; 置"待处理键"旗
      LDA $C054                          ; ★ 浮空总线噪声 = RNG 熵源
      LDA #$80 / ORA $E3 / STA $E3       ; 置 RNG 状态位
      JSR $0F00                          ; 清 hires PAGE2 比赛区（双缓冲）
      JSR $0ACC                          ; 画 5 个 actor
      LDA $C055
      JMP $0ACB -> RTS
$0AB3 (有键) AND #$7F 清两位 -> JSR $0E00(清 PAGE1) -> JSR $0ACC -> LDA $C054 -> RTS
$0ACC JSR $0C0C / $1000 / $1013 / $1026 / $1039 / $104C   ; 帧更新派发器
```
`$C054/$C055` 是 full-graphics / mixed 标志读，取浮空视频总线当随机数——**原版 RNG 的真身**。

### 3.2 输入映射（`$0C16`，实测按键生效）
```
$0C16 BIT $C000 / BPL 退出        ; 键盘
$0C1B LDA $C000 -> $FE ; STA $C010(清选通) ; STA $09CB
  $D3 'S'  按 $E3 bit6 在 $01/$08 间切换($E8=难度/姿态) + JSR $0A8F
  $C1 'A'  位 $E3 bit6 → $E8=6/9/1 或 D/9/8 序列，且 DEC $ED   ; 上移一层
  $C4 'D'  … INC $ED                                          ; 下移一层
  $C9 'I' → $0CE0   $CA 'J' → $0CF2   $CB 'K' → $0D04
  $CC 'L' → $0D16   $CD 'M' → $0D45
  未匹配 → JSR $0A8F（吃掉按键）；退出前 INC $4E（帧计数器）
```
实测（`test/driven.spec.ts`，键值必须带高位 `| $80`）：`A` ⇒ `$ED 16→15→14`，
`D` ⇒ `$ED 14→15→16`，`$ED` 被 `$0B43` 夹在 `[4..$1C]`/`[$07..$1E]` 之内。

### 3.3 实体表与帧更新
5 个 actor，字段分两张表（实测活动区间）：`$08D0/$08D1/$08D2/$08D3/$08D4` 与
`$08DE`（行/层坐标、姿态号），`$09CD-$09D4`（bit7 = 显示/存活旗），`$09DA/$09DB` 计时。
`$1000/$1013/$1026/$1039/$104C` 五个同构例程 = 每个 actor 一帧：
`LDA $08Dx → STA $F9`（绘制起点）、`LDA $09Dx`（姿态/精灵号）、`BIT $09CD..` 判 bit7
决定 A=0 或 `$10`（**水平镜像/翻转偏移**）、`JSR $0A55`（精灵位块）。

### 3.4 绘制器 `$0A55` / `$0A30`（自修改代码）
```
$0A55 STA $EB ; TAY ; LDA $1700,Y -> STA $0A72 / (+$04) -> STA $0A33 ; INY ; LDA $1700,Y
      -> STA $0A73 / STA $0A34          ; 源指针来自 $1700 指针表
      LDY #$03 ; LDA $7C10,Y ; STA $00FA,Y ; DEY ; BPL   ; 4 字节描述块 -> $FA-$FD
$0A30 LDX $F9
      LDA $7C80,X  (源地址 = 自修改 $0A33/$0A34)
      ORA ($dest),X ; STA ($dest),X     ; 目的地址 lo 由 $0900 表写入 $0A36/$0A39
      INC $0A33 (+$0A34) ; INX ; DEC $08C3 ; BNE
      INY ; CPY $FD ; BNE               ; $FD=行数 $08C3=每行字节数
```
=> **叠加（OR）式绘制**，精灵表指针在 `$1700`（16 项：`$6000,$6184,$6348,$655B,
$67CF,$6953,$6AD7,$6C5B,$6DEE,$6F72,$7246,$73CA,$763E,$77BE,$7982,$7C10`，
每项 388-724 字节的整幅条带），第二组 16 项 = 同一列表 `+$2000`（指向语言卡 RAM）。

### 3.5 双缓冲
`$0E00` 清 PAGE1（`$2000-$3FFF`）比赛区，`$0F00` 清 PAGE2（`$4000-$5FFF`）同形状区域，
`STA $2028,X / $20A8,X / $2128,X … X=$27..0` 即每帧 8×2 页块清零。有键走 PAGE1、
无键走 PAGE2，配合 PAGE1/PAGE2 切换消 flicker。

## 4. 本批采集到的工件（大文件不入库，仅入库派生 PNG）

- `workshop/frames_dyn/cap_sheet.png`：驱动态 20 个稳定帧（4×5 拼图）——**这是美术与
  动画分镜的一手参照**，取代 P4/P5 靠 dsk 猜图的 `gallery_dsk_straight`（那批基本错位）。
- `workshop/frames_dyn/frame_fighting.png`：单帧全画面（含蛛网/吊人/两剑客/骷髅/分数）。
- `workshop/frames_dyn/actors_strip_6000.png`：`$6000-$7C10` 条带按 40 字节行还原（精灵源数据）。

## 5. 还没做（下一棒任务书）

1. **变量表定稿**：本批只钉了 `$ED`(层/高度)、`$E8`(姿态/难度)、`$E3/$EC`(RNG/键旗)、
   `$08D0-$08D4/$08DE`、`$09CD-$09D4`、`$09DA/$09DB`、`$F9/$FA-$FD/$08C3`。
   下一步用 `mmu.write` 写监视 + 长带差分，钉**分数、生命、波次、命中判定**的字节。
2. **命中/死亡流程**：目前所有稳定帧都是"对峙/起手/突刺"动画，未见分数跳变（一直
   `000000`）⇒ 本批的按键节拍没打出有效命中。需要按 `$0CE0/$0CF2/$0D04/$0D16/$0D45`
   （I/J/K/L/M 五个动作入口）逐条反汇编，再用"贴近+连续突刺"脚本喂键拿击杀样本。
3. **动画帧序**：5 个 actor 的姿态号→`$1700` 条带项的映射未钉；需要"单帧步进 + 姿态号
   记录"批量导出，才能给 JS 版逐帧对齐。
4. `game.js` 现在仍是 P6 推断规格，**等 1/2/3 定稿后替换**；`_smoke.js` hash 门
   `1fcead84` 在改 `js/game.js` 时会变，需同步。
