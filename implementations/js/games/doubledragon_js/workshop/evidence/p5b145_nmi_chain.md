# P5b145 NMI 重开链与 spin 逃逸（取证批次，零规则）

定位：回答 P5b10/P5b11 遗留的调度管线问题——VBlank 调度链饥饿窗内**谁重开 NMI、spin 如何逃逸、派发闸门上游是什么**。本批不改 Rust、不命名 R-MOVE-2/3、不接 `Game::tick()`；只读取证＋文档。

## ① NMI 向量与四路派发（静态，dd2_source_domain_v1 字节直证）

向量 $FFFA→$FF60。派发器（`node /tmp/dis145.js 0x1FF60 0x1FF71` 口径，log＝ph-0x10000）：

```
$FF60  24 EC   bit $ec
$FF62  10 08   bpl $ff6c
$FF64  50 03   bvc $ff69      ; $FF69: jmp $eb6e
$FF66  4C 9B EB jmp $eb9b
$FF6C  50 03   bvc $ff71
$FF6E  4C 50 EB jmp $eb50
```

按 $EC 位组合的派发全表（bit7→N，bit6→V）：

| $EC | N | V | 路径 |
|---|---|---|---|
| $00 | 0 | 0 | `$FF71` **快出（栈手术逃逸）** |
| $40 | 0 | 1 | `$EB50` 全量 VBlank 链 |
| $80 | 1 | 0 | `$EB6E` 带闸（$F0 bit7 重入闩） |
| $C0 | 1 | 1 | `$EB9B` 存页（$EB/$BFFF＋$F4 经 $EC64 跳表） |

★勘正（本批自纠，教训照登）：起草时把 `bvc` 当"V=1 分支"，把上表 bit6 两列整体读反（与 P5b10 已登记的"BPL 测 N 而非 Z"同族错误）。P5b10 教训是分支助记符方向；bvc＝V 清分支、bpl＝N 清分支，上表按字节＋动态互证重钉。

NMI 实作链（machine.js/mos6502.js）：onEnd 把 prevNeedNmi 转 pendingIrq，`cpu.compiled` 劫持向量 $FFFA；**向量入口格无 onEnd 到达行**——p145 里 nmiIn 恒 0 是口径否定证人（分析器 C0 钉住，一旦可达即红）。

## ② spin（$FCD0）与快出栈手术（$FF71-$FF84）

```
$FCD0  pha; lda $ec; pha; lda #$00; sta $ec
       lda $e9; ora #$80; sta $e9; sta $2000
$FCE1  bne $FCE1            ; 自环 spin：等 NMI 把 $EC 清成 $00
$FCE3  lda $e8; and #$e7; sta $e8; sta $2001; rts   ; 关屏尾（公开入口，见 §④）
$FF71  lda $e9; and #$7f; sta $e9; sta $2000        ; NMI OFF
       lda $2002                                    ; 读 P2 锁存
       pla; pla; pla; pla                           ; 吃 NMI 帧 3 字节＋$FCD2 pha 的旧 $EC
       sta $ec                                      ; 还原 $EC＝spin 前的臂值
       pla                                          ; 取回 $FCD0 pha 的 caller A
       rts                                          ; 回到 JSR $FCD0 的调用者+3
$FF85  …（RESET 入口）
```

即 spin 的完整语义：**JSR $FCD0 关屏、开 NMI、原地自环；首个 NMI 到达时 $EC 已被 $FCD6 清成 $00，派发器落到快出道，用 4×pla＋rts 丢弃整个 NMI 帧并精确返回 JSR 调用点**——每逃逸一次消耗一帧 VBlank，调度链因此饥饿。

动态字节级证实（l12/advL4 正式窗各 7 对，分析器 C1 逐字段钉）：
`fcdIn.ret == stk 解码返回址 == quickRts.pulled+1`，stk 顶字节 == fcdIn.a。返回址分布 `$CD29`×3、`$CDBA`×3、`$E217`×1（调用点 $CD26/$CDB7/$E214）。

★"谁在 spin 中置 bit6"是伪问题（勘正）。快出道要求 V=0（bit6=0），spin 期间 $EC=0 恰是其充要门票；pQuick 钩读 ec=0 与 bvc taken 自洽，不需要任何第三方置位。

## ③ 饥饿窗内 NMI 重开名册（动态主结论）

两带正式窗（`p145_nmi_chain.js`，窗＝P5b144 已证饥饿窗）：l12 [9118,9338)、advL4 [9784,10037)：

- **NMI-ON（$FEAC）窗内 3 笔**，返回址（＝调用点+3）：`$FB31`×2（jsr 在 $FB2E，arm40 泵命令体内、$FB7F hand 之前）、`$EED5`×1（jsr 在 $EED2，紧随 $EED0 的 `lda #$C0; sta $ec`＝armC0）。
- **NMI-OFF（$FEB8）窗内 9 笔**：`$9506`（泵序列内 jsr $FEB8@$9503）、`$FAB3`×1、`$FAC6`×2（命令分发头 $FAB0/$FAC3 成对）、`$CD2C`×3（**逃逸后紧邻**：$CD26 `jsr $FCD0`→$CD29 `jsr $FEB8`→$CD2C 就是下一句，说明 spin 序列自带"逃逸即重关"）、`$FB7A`、`$E21A`。
- **$EC 写手窗内 4 站**（bus.write 口径，ph＝写后 PC）：`$1FCD8:$00`×7（$FCD6 自清）、`$1FF83:{192×2,64×5}`（快出还原＝本臂值）、`$1FB2A:$40`×2（arm40）、`$1EED2:$C0`×1（armC0）。
- 稳态口径：$EC≈$C0→banked 道每帧一 NMI；窗内 spin 7 对全走快出，`fcdOut` 3 笔全是 `$FCE3` 直入假阳性（prev `9507`/`d875`），`fce1` 真落穿＝0。

## ④ 静态名册（文件序扫描，`/tmp/dis145.js --scan`）

- `JSR $FEB8`（NMI-OFF）25 站；`JSR $FEAC`（NMI-ON）9 站；`JSR $FCD0` 15 站（全在 $C000-$FFFF 窗）；`sta $ec` 7 站＝臂位写入（$EED0:#$C0、$EF9B/#$40、$F0DC/#$80、$F1C5/#$40、$F33C/#$80、$FB28/#$40＋$FCD6 自清＋$FF81 还原）。
- `JSR $FCE3`（关屏尾直入）4 站：`log$9507`（bank6 泵命令序列 `sei;jsr $fce3;jsr $d875;…`）、`log$d875`、**`log$ee84`、`log$ef87`（后两站本批新登记，语义未归属，两带窗内未观测）**。
- NMI 家族尾 $EC21＝`pla;tay;pla;tax;pla;rti`；IRQ 向量 $EC34 也 jmp 到此。

## ⑤ 跨带同一（C8 跨带牙）

两带 NMI 链侧 12 类型（fcdIn/quickRts/nmiOn/nmiOff/wEc/pQuick/arm40/armC0/loop0/d6d0/hand/pumpLand）**剥帧号后多重集全等**——两窗落进同一泵脚本节，机器逐笔同构。`fcdOut` 只比 prev 多重集；`wE9`/`pB7c`/frame 不参与（依赖帧距与玩法时序，实测不等）。

## ⑥ 仪器勘正（跨批引用请查本节）

1. **本核栈顶在 `m[0x100+((sp+1)&0xff)]`**（mos6502 push＝先写后减）：pha 到达时 A@m[sp+1]、PCL@m[sp+2]、PCH@m[sp+3]。**p144 的"栈顶返回址 $12fb/$12fa"是 rd16 少 +1 的错位幻影**；p144 文档中依赖该读数的句子按此勘正（ramrun/land 行本就否证蹦床假说，其结论不受影响）。
2. smoke/smoke2 的 `fcdIn.ret` 列是 rd16 修正前的旧字节序口径，**作废**；本批正式带 ret 列已与 stk 解码 7/7 对全。
3. `bus.write` 的 ph＝写后 PC；向量入口无 onEnd 到达行（观测 NMI 到达用 pN7∪pB7c）。
4. p144 `summarize` 的 `sk()` 键序陷阱：JS 整数键先行，对 `{f,ph}` 型对象两侧写法必须一致。

## ⑦ 验收与复算

- 量具 `tools/p145_nmi_chain.js`（26 站点到达址＋挂点字节自检；bus.write census；spin 配对记账）。
- 分析器 `tools/p145_summarize.js`＋`evidence/p5b145_expect.json`：两带各 22 判据全绿；**--expect 必给**，counts 双向对账。
- 电池 `tools/p145_battery.sh`：13 格＝BASE×2 绿、M1..M10 红如单（含 C0 注入、C3 值突变、C8 跨带 wEc）、G1 绿控；全过。
- 复算：`node tools/p145_nmi_chain.js --tape tapes/tape_play_l12.json --win 9118-9338 --frames 9338 --json /tmp/p145_l12.jsonl`（advL4 同式，见 checksums）。

## ⑧ 未闭合（照登）

- boot/title 段 pGuarded($80 臂) 866 笔的成因在窗外，未归属。
- `JSR $FCE3` 直入站 $EE84/$EF87 语义未归属（带内未观测≠不可能）。
- $EB6E 带闸道的 $F0 bit7 重入闩语义未展开。
- spin 调用点 $CD26/$CDB7/$E214 的上游命令语境（谁在什么命令下 spin）未展开——本批只钉到名册。
- boss 窗（p5b113_tape_bossinj_s3）未跑，留下一批可选扩展。
