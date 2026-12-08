"use strict";
/* idiom 域模块（G2 语义模式层）— attract：bank7 $F0xx-$F3xx 演示/标题带
 * （phys$1f027-$1f367，dock E 窗口 $E/$F 页）。含三段同族屏初始化序列、
 * 演示记录比对族、标题动画状态机与一条死变体。
 * 入口证据分三档（写进各 doc）：①运行时转移实测（predprobe 全表 TOP=500）；
 * ②已证/未证宿主静态 JSR 站点（xrefs 全域扫）；③五带全冷且无任何调用点
 * =死变体登记（沿用五十七批 scroll_reset_zero_alt_f64d mirror/死复制惯例）。
 * 本批例程多数五带零执行（演示态未被 tape 触发），等价性由 routine_equiv
 * stage-2 整例程黑盒（4 状态）证明，不依赖带内覆盖。
 * 六十批起收编 $EE28/$EF1F 两条（dock E 窗口整带收口，$EF1F 属本域，
 * $EECA/$EF19/$EF08 分别归 timing/ppu 域）。 */
const {makeShell, makeDomain}=require("./shell.js");

// $F04E：屏初始化 A。$F050 lda#$80/beq $F092 恒不取（$F092 支死）。
// 入口=未证宿主 JSR $ED73（execun 带 $1ee28-$1f092），运行时实测 1×。
const screen_init_a_f04e = {
  name: "screen_init_a_f04e",
  entryPhys: 0x1f04e,
  spans: [[0x1f04e, 0x1f093]],
  doc: "CLI+$FEB8 关显示+$05BB/$05BC=#0+$FC20(0)+$0490=#$00/$048F=#$30+JSR $D875/$E214+X=#$2C 经 $F688 "
      + "记录头+$FCD0 park+$FEB8+A=#$08 经 $F69B 画串+$F638 滚动归零+$FD07+$F5BC pump3+A=#$14 $FE7B+"
      + "$F5DC pump1+RTS@$F092；$F050 BEQ LDA#$80 恒不取($F092 支仅经跳入，死支注记属实)。"
      + "入口=未证宿主 JSR@$ED73(xrefs 恰 1 站，运行时 1× 实测)。体逐字节合。b245 全符。",
};
// $F093：屏初始化 B（A 的同族变体：串索引 A=#2、无 X=#$2C 记录头一段），
// 尾部多做 $FC/$FD=0、$04A5=#$60、$EC=#$80、$F0=0、$FEAC 开显示，再 3×
// {JSR $FB91; JSR $F110} 且 dec $04A5 回环，最后按 $FD/$35 bit6 清位。
// 入口=未证宿主 JSR $EE11（execun 带）；五带全表 0 转移。
const screen_init_b_f093 = {
  name: "screen_init_b_f093",
  entryPhys: 0x1f093,
  spans: [[0x1f093, 0x1f110]],
  doc: "$F04E 同族变体(无 X=#$2C 记录头段、串索引 A=#$02→已证 vram_string_paint_f69b)：CLI→$FEB8→"
      + "$05BB/$05BC=0→$FC20→$0490=0/$048F=#$30→$D875→ppu_palette_fill_e214($E214)→$F680→$FCD0/$FEB8→"
      + "A#$02 $F69B→$F638→$FD07→$F5BC；尾段 $FC/$FD=0；LDA#$60/LDY#$80/BNE 恒取($F0D5 LDA#$30 死腿照录)"
      + "→$04A5=#$60；$EC=#$80；$F0=0；$FEAC 开显示；3×{JSR $FB91;JSR $F110} 展开后 DEC $04A5 BNE 回 "
      + "$F0E5——勘：旧注『3×』系单轮低计，$04A5 由 #$60 减至 0 共 32 轮×3 对=96 对；LDA#$80 BEQ@$F104 "
      + "恒不取 quirk 补记($FD≠#$FF 必过 AND#$BF 清 $35 bit6，==$FF 跳尾)；$FD≠FF 尾径后 JSR $F5DC RTS。"
      + "入口=未证宿主 JSR@$EE11 恰 1 站(xrefs 字确，五带 0 转移)。b238 勘。",
};
// $F110：演示记录比对。守卫：$80 bit7 置/$35 bit6 未置/$FC==$FF/$E0|$E1==0
// 任一成立 → RTS。否则经 $F14C 取记录流指针，比对 ($29) 低/高字节与 $E0/$E1：
// 失配 → $FC=#$FF；命中 → inc $FC 再读一项与 #$FF 比较，不等则 $FD=A。
const demo_record_match_f110 = {
  name: "demo_record_match_f110",
  entryPhys: 0x1f110,
  spans: [[0x1f110, 0x1f14c]],
  doc: "演示输入记录比对：$80 bit7|$35 bit6|$FC==$FF|$E0|$E1==0 四守卫→RTS；否则 JSR $F14C 取指针，($29),Y 与 $E0/$E1 双字节比对（b207 寻址复核），失配 $FC=#$FF、命中 inc $FC 后读一项 !=#$FF 则 $FD=A。入口=带内 JSR $F0E8/$F0EE/$F0F4(均在 screen_init_b_f093 span 内)。",
};
// $F14C：记录流行指针装载。X=$0422→$F162,X 得次表下标→$F172 双字节指针→
// $29:$2A；Y=$FC*2。RTS。入口=带内 JSR $F126/$F138（$F110 span 内）；
// 带外字节对候选 phys$8835/886a/889a/892f 属未证指针候选，注记不作依据。
const demo_row_ptr_f14c = {
  name: "demo_row_ptr_f14c",
  entryPhys: 0x1f14c,
  spans: [[0x1f14c, 0x1f162]],
  doc: "X=$0422 经 $F162 次表下标→$F172 双字节指针→$29:$2A，Y=$FC*2，RTS。入口=带内 JSR $F126/$F138；带外字节对候选 4 处注记。 "
      + "$F162 次表下标→$F172 双字节指针→$29:$2A、Y=$FC·2 逐字节合。b255 全符。",
};
// $F1A8：标题/演示动画驱动。首段 jsr $FEB8/sei/清 $05BB-$05BC/jsr $FC20(0)/
// $D875/$E214/$FC=$FD=0/$EC=#$40/A=#$53 $FC20。状态头 $F1CC（三处 JMP 落点）：
// jsr $FEB8；按 $FC 从 $F284/$F290 取 $FF 计数、$F26C/$F278 取串号→JSR $CD20；
// JSR $F638/$F02E；$0653=0/$F0=0/$FEAC/$FB7F(0)；内环 JSR $FB9C（$FC==5 时
// 插 JSR $B127）dec $FF 回环；按 $FC 分派 #$0B→等 $E0 bit4 收尾、#$07→JSR
// $ADC0+$FC=#9、#$06→$FC=#7、#$01→$FF=#$28 内环 JSR $FB9C 且 $FF==$14 时
// JSR $FC20 #$13/#0，其余 jmp $F1CC。入口=未证宿主 JSR $EE17；中段入口 $F1CC
// =带内三处 JMP；五带全表 0 转移。
const attract_anim_driver_f1a8 = {
  name: "attract_anim_driver_f1a8",
  entryPhys: 0x1f1a8,
  spans: [[0x1f1a8, 0x1f26c]],
  doc: "标题/演示动画驱动：初始化($FEB8/sei/$FC20/$D875/$E214/$FC=$0/$FD=$0 补记/$EC=#$40/A=#$53·$FC20)后入状态头 "
      + "$F1CC——按 $FC 从 $F284/$F290 取 $FF 计数(非零优先)；串号勘：LDA#$80 后 BNE 恒取，恒取 $F26C,Y，$F278 路"
      + "经 $1E6 BEQ 不可达=死支(旧注漏记 quirk)；经 $CD20 装载，$F638/$F02E/$FEAC/$FB7F 后内环 JSR $FB9C($FC==5 "
      + "插 JSR $B127) dec $FF 回环，再按 $FC 分派(#$0B 等 $E0 bit4 收尾 RTS/#$07 JSR $ADC0+$FC=#9/#$06 $FC=#7/"
      + "#$01 $FF=#$28 内环且 $FF==$14 时 $FC20 #0 再 #$13)其余回 $F1CC。入口=未证宿主 JSR@$EE17；中段入口 $F1CC "
      + "带内 JMP×3；五带 0 转移。体逐字节合。b255 勘。"
};
// $F29C：屏初始化第三变体（串号经 $F2E7 表按 $0435 取值、A=#$28 经 $FE7B）。
// b164 span 左扩 1B 收编块 1f29c：前导 `58 20 b8 fe`(CLI+JSR $FEB8) 全 PRG 仅三例
// @1f052(A 变体内)/1f093(B 变体入口)/1f29c(本入口)，与已证 $F093 入口逐字节同构——
// 旧 span 自 $F29D 起漏左界 1 字节。入口勘正注：$F29D 本体 0 静态目标；$F29C 唯一静态
// 指涉=JSR@phys1ee1d=已证死支 attract_dead_ee1d(h67-bin 0 转移；热分派器 LDA $35/AND #$04/
// BNE@1ee00 hist1.7M 恒不取，孪生支 $F093 站 1ee11 hist=57 证带活、本支冷因=bit2 恒 0)。
// 死变体定性不变：真入口不可达(唯一来路=已证死支)，永不派发。
const screen_init_c_dead_f29d = {
  name: "screen_init_c_dead_f29d",
  entryPhys: 0x1f29d,
  spans: [[0x1f29c, 0x1f2e5]],
  doc: "$F04E/$F093 同族第三变体(串号经 $F2E7 表按 $0435 取值、A=#$28 经 $FE7B、$35&=#$FB)：$F29D 本体无 JSR/JMP 目标+无指针字节对+67-bin 0 转移=死变体；$F29C 唯一静态来路=死支 attract_dead_ee1d 之 JSR(h0，恒不取分派支)⇒真入口不可达，永不派发。b164 span 左扩 1B 收编块 1f29c(CLI 前导与 $F093 入口逐字节同构)。",
};
// $F2E9：演示流初始化。$35 bit4 已置则跳 $F366 RTS 早退；否则推进记录流游标
// $0422=$959e[$0422]、$35|=#$10、$FC20(0)、$FD8B、$FEB8、$D875/$E214、
// $F680 记录头、A=#4 $F69B 画串、$0490=#$11/$048F=#$30、A=#$AA 经 $F480、
// $F638、$F39B、$FCD0、$FD07、$F5BC、$FC20(1)、$EC=#$80/$F0=0、$FEAC；
// $F345 子块：$F1=0、inc $04A5、JSR $EE23、等 $E0 bit4；$FEB8、$FC20(#$FC)、
// $F5DC、$35&=#$EF、RTS。入口=未证宿主 JSR $ED76，运行时实测 1×（$ED76→$F2E9）。
const attract_stream_init_f2e9 = {
  name: "attract_stream_init_f2e9",
  entryPhys: 0x1f2e9,
  spans: [[0x1f2e9, 0x1f367]],
  doc: "演示流初始化：$35 AND #$40 为零(BEQ)→跳 $F366 RTS 早退(旧注『bit4 已置则跳』按字节系 bit6/$40 清零则跳，"
      + "以字节为准)；X=$0422 读 TBL-959E,X 推进 $0422；$35|=$10；JSR $FC20(#$00)/$FD8B/$FEB8/$D875/$E214/"
      + "$F680；A=#$04 $F69B；$0490=#$11/$048F=#$30；A=#$AA $F480；$F638/$F39B/$FCD0/$FD07/$F5BC；"
      + "$FC20(#$01)；$EC=#$80/$F0=#$00；$FEAC；子块 $F345：$F1=#$00、INC $04A5、JSR $EE23、等 $E0 AND #$10"
      + "(BEQ 回环)；$FEB8、$FC20(#$FC)、$F5DC、$35&#$EF；RTS@$F366。入口=JSR $F2E9@phys$1EF76"
      + "(未证宿主 boot 带，运行时实测 1×)。体逐段合(首尾+中段抽验)。b248 全符。"
};


// —— 第六十批（2026-12-03）：$EE28/$EF1F 收编（dock E 窗口整带收口） ——
// $EE28：演示屏初始化。jsr $FEB8 关显示；$35 bit6 未置→$0422=0(演示游标条件清)；
// $0423/$36/$37/$0433/$0490/$0486-$048B 清零；$0432=#4；$34&=#$C0；$35&=#$80；
// $34 bit7 置则 $0433=#4；$FC20(0)；$066B=#$FF；$FEB8；jsr $8800(bank4 外部调用
// 透明)；$D86B；$FCE3；$D83E；$C020(已证 boot_scroll_init)；$0491=$048F；$D83E；
// $FCD0；$FE62；$FEB8；$D9F3(已证 entities)；$D96D；$2002 双锁存；$F0/$EA/$F1=0；
// $066C=#$19；jsr $EECA(本批 nmi_handshake)；X=$0422 取 $954B,X→$FC20；$063F=0；RTS。
// 入口=未证胶带状宿主 JSR@$ED85($1ed70-$1ed88)，predprobe long/fz/boot/fz-long 实测 1×。
const attract_screen_init_ee28 = {
  name: "attract_screen_init_ee28",
  entryPhys: 0x1ee28,
  spans: [[0x1ee28, 0x1eeca]],
  doc: "$FEB8 关显示+$35 bit6 条件清 $0422+$0423/$36/$37/$0433/$0490/$0486-$048B 清零+$0432=#4+$34&=#$C0+$35&=#$80+$34 bit7 置则 $0433=#4+$FC20(0)+$066B=#$FF+$8800(透明)+$D86B+$FCE3+$D83E+$C020+$0491=$048F+$D83E+$FCD0+$FE62+$FEB8+$D9F3+$D96D+$2002 双锁存+$F0/$EA/$F1=0+$066C=#$19+$EECA+$954B,X→$FC20+$063F=0+RTS。入口=未证宿主 JSR@$ED85(实测 1×)。",
};
// $EF1F：演示 park 主循环（标题待机+精灵闪烁+开局接管）。
// 头部：$F680 记录头+$0498=#$5C/$0499=#$5E+$FEFD+$FEB8+$0490=#$0E+$FCD0+$D875+
// $E214+A=#$2B $CD20+$F5A9 记录泵；$EF4A lda#$80 bne 恒取⇒$EF4C-$EF53 死支；
// $a000=0+$F662+$3C-$44 清零+$3E=#$80+$45=#$59+$af/$b8/$82/$9d=0+$79=#$80+Y=#$66
// (bne 恒取⇒$EF83 死)+$94=Y+$FCE3+$FC43+$E7A2+$FCD0+$FE62+$FCFA+$EC=#$40+$F0=0+
// $FEAC+$FC20(1)；$EFAB beq 恒不取/$EFAD bne 恒取⇒$EFAF-$EFC0 死(含 JSR $F5BC/jmp $EFEB)。
// 主环 $EFC3：$FC43+$E7A2+$D6D0；$45==$7F→$EFDE {$F048+$042A=#$0A/$042B=#$04}→$EFEB；
// 否则 wait $F1>=1(已证 wait_frame_ge1 $EFD2-$EFD7)+$F1=0 回 $EFC3。
// $EFEB：$FB91 候帧；$042A==0→$F006；dec $042B bne→$F006；$E8^=#$08 精灵闪烁+dec
// $042A bne→$EFE6($042B=#4 重装)，$F001 bne 同的，否则 $F003 jsr $F048。
// $F006：$E0&#$D0==0 回 $EFEB；按下→$063F=1+{$FB91+$D6D0} 候 $063F 转正+$FC20(0)+
// $a000=1(开局标志)+RTS。
// 入口=未证胶带状宿主 JSR@$ED70，五带 1× 各实测；热 $F00A→$EFEB boot 带 19857×、
// $F001/$F003 2857/2826×(fz-long)、$F006 高频。span 挖空 $EFD2-$EFD7 属已证 wait_frame_ge1。
const attract_park_loop_ef1f = {
  name: "attract_park_loop_ef1f",
  entryPhys: 0x1ef1f,
  spans: [[0x1ef1f, 0x1efd2], [0x1efd8, 0x1f027]],
  doc: "演示 park 主循环：屏初始化头($F680/$FEFD/$CD20/$F5A9/$F662/$E7A2…，$EF4C/$EFAF 两段死支)+主环 $EFC3($D6D0，$45==$7F 走 $F048+闪烁计数装载，否则候帧回环)+$EFEB 闪烁($E8^=#$08，$042A/$042B 双计数)+$F006 候 $E0 bit4/bit5 按下→$063F 候 $D6D0 服务+$a000=1 开局+RTS。入口=未证宿主 JSR@$ED70(五带各 1×)；boot 带热 19857×。span 挖空 $EFD2-$EFD7 属已证 wait_frame_ge1。",
};


// —— 第六十三批（2026-12-03）：$EE07-$EE22 attract 分派胶合四支 ——
// $EE07：RAM $07FE bit1 非零→JMP 已证 $ED88(main_frame_loop)；零→BEQ@$EE0C 分至 $EE11(b238 补正：系分支非落穿)。
// 入口=他 bank 分派表字节对静态@phys$19908/phys$172ea(未证宿主注记)。五带 0 转移。
const attract_gate_ee07 = {
  name: "attract_gate_ee07",
  entryPhys: 0x1ee07,
  spans: [[0x1ee07, 0x1ee11]],
  doc: "$07FE bit1 非零→JMP 已证主循环(main_frame_loop $ED88)；零→BEQ@$EE0C 分至 $EE11(b238 补正：系分支非落穿)。入口=他 bank 分派表字节对"
      + "静态@phys$19908/phys$172ea——勘：旧头注『$09908』错位；PRG 全扫字节对 07 ee 唯此 2 站(未证宿主，"
      + "0 转移)。体合(29 02 BEQ/JMP 4c 88 ed 字确)。b235 勘。",
};
// $EE11：JSR 已证 screen_init_b($F093)+JMP $ED76(本批 main_init span 续跑)。
const attract_screenb_ee11 = {
  name: "attract_screenb_ee11",
  entryPhys: 0x1ee11,
  spans: [[0x1ee11, 0x1ee17]],
  doc: "$EE11：JSR 已证 $F093(screen_init_b)+JMP $ED76 续 attract_stream_init 链。勘：入口=BEQ@$1EE0C 恰 1 站"
      + "($07FE AND #$02==0 径；$1EE07 LDA/$1EE0C 界字确)，旧注『$EE0C 落穿/表项推定(0 转移)』不实——$1EE0C 系"
      + "向前 BEQ 恰落 $1EE11，全库 JSR/分支/向对扫描仅此一处。体逐字节合。b250 勘。"
};
// $EE17：JSR 已证 attract_anim_driver($F1A8)+JMP 已证 $FF85。
const attract_anim_ee17 = {
  name: "attract_anim_ee17",
  entryPhys: 0x1ee17,
  spans: [[0x1ee17, 0x1ee1d]],
  doc: "JSR 已证 $F1A8+JMP 已证 $FF85。入口=表字节对静态@phys$0b127(未证宿主，0 转移)。 "
      + "JSR $F1A8+JMP $FF85 逐字节合。b255 全符。",
};
// $EE1D：JSR $F29C(落已证死变体 screen_init_c_dead_f29d 之真入口——b164 勘误：
// $F29C=CLI 前导+变体体，非「前置数据噪声区」)+JMP $ED76。
// 全 PRG 无 JSR/JMP 静态调用点、表字节对亦无——死支登记(沿 screen_init_c_dead
// 惯例，block 起点 1ed1d 存在故减账)。
const attract_dead_ee1d = {
  name: "attract_dead_ee1d",
  entryPhys: 0x1ee1d,
  spans: [[0x1ee1d, 0x1ee23]],
  doc: "死支：JSR $F29C(→死变体 screen_init_c_dead_f29d 真入口，b164 勘误)+JMP $ED76。全 PRG 无静态调用点+五带 0 转移。",
};

// —— 第六十四批（2026-12-03）：南带 $FAAA-$FFD9 attract 串驱动+复位/选角胶合 ——
// $FAAA：attract 标题/演示串驱动。头：$35|=#$02+JSR 已证 $FEB8+SEI+$FC=0；$FAB8 由
// $FBC6,X(X=$0422) 取对数(0→RTS)→$FD。主环 $FAC3：JSR $FEB8；$35 bit2=0→$FAF4(标题支：
// $34 bit4 置位则清位后收尾，否则 $FBD6,X(X=$0422<<1) 串指针→$29:$2A；独立 $FF=#$C8
// （非『($29)+$FF』，b207 勘）；LDY $FC 后 LDA ($29),Y 取字符
// →JSR 本批 $FC04→JSR 已证 $CD20/$F638/$F02E+$EC=#$40+$F0=0+JSR $FEAC/$FC20×#$0E/
// $FB7F×0→候键环 $FB3F(已证 wait_pad_fb3f，span 挖空)+$FE=键快照→JSR $FB7F(1)→
// $FE&$10→收尾，否则 $FC++ 回 $FAC3)；bit2≠0 支：$0422≠0→收尾，否则 $FF=$FBB1,Y、
// A=$FBA7,Y→$FAED：cmp #$FF 尽→收尾，否则 $FB1D 串画段(Y=$FC)；$FB69 支 $FC++/dec $FD
// 零→收尾。中段入口 $FAED/$FAF4/$FB1D/$FB69/$FB72/$FB7F(带内 JSR/JMP/落穿)；$FB7F 子程：
// $063F=A→{JSR 本批 $FB91+JSR 已证 $D6D0+$063F bpl 回环}→JSR $FB91+RTS。尾 $FB72：
// JSR 已证 $FC20(0)+$FEB8+SEI+JSR 已证 $D875+RTS。表读点=$FABB/$FADD-$FAEA/$FB08-$FB0B
// (本批 TBL-FBA7)。入口=已证宿主 JSR@phys$1ed7c(main_init_ed0d span 唯一静态调用点)。
const attract_text_driver_faaa = {
  name: "attract_text_driver_faaa",
  entryPhys: 0x1faaa,
  spans: [[0x1faaa, 0x1fb3f], [0x1fb4d, 0x1fb91]],
  doc: "attract 串驱动：$FBC6 对数+$FBB1/$FBA7/$FBC0/$FBBA 串号与指针表+$CD20 装载+候键循环；span 挖空已证 wait_pad_fb3f[$FB3F,$FB4D)。入口=已证 main_init span JSR@$ED7C，tape_long 实测 1×。",
};
// $FB91：$F1=0 清零后落穿已证 wait_frame_ge1_ret($FB95)。入口=已证 attract_park_loop
// span JSR@$EFEB/$F011+已证 screen_init_b_f093 span JSR@$F0E5/$F0EB/$F0F1+带内 JSR@$FB82/$FB8D。
const pad_idle_wait_fb91 = {
  name: "pad_idle_wait_fb91",
  entryPhys: 0x1fb91,
  spans: [[0x1fb91, 0x1fb95]],
  doc: "$F1=0 清零后落穿已证 wait_frame_ge1_ret。入口=已证 park_loop/screen_init_b span JSR 站点+本批驱动带内 JSR。",
};
// $FB9C：$F1=0 清零后自环候 $F1>=3(候 3 帧)RTS。入口=已证 attract_anim_driver_f1a8 span
// JSR@$F203/$F239(带内 63 批文档已录"内环 JSR $FB9C")。
const pad_idle_wait3_fb9c = {
  name: "pad_idle_wait3_fb9c",
  entryPhys: 0x1fb9c,
  spans: [[0x1fb9c, 0x1fba7]],
  doc: "$F1=0 清零后候 $F1>=3 RTS。入口=已证 attract_anim_driver span JSR@$F203/$F239。",
};
// $FC04：难度字符选择器：A=='F'(#$46) 时按 $0432/$0433 零非零选 #$48('H')/#$47('G')/#$46；
// 他字符原样透传。入口=带内 JSR@$FB1A(本批驱动 span)。尾 $FC1A-$FC1F 零填充无块起点。
const string_char_sel_fc04 = {
  name: "string_char_sel_fc04",
  entryPhys: 0x1fc04,
  spans: [[0x1fc04, 0x1fc1a]],
  doc: "'F'→按 $0432/$0433 选 'H'/'G'/'F'，他字符透传 RTS。入口=本批驱动 span 内 JSR@$FB1A。",
};
// $FF85：软复位：SEI+$2000/$E9=#$08+$A000=#$01(MMC3)+CLD+$E8/$2001=#$06+候 3 帧×2
// (span 挖空已证 vsync_wait_3_ff9c[$FF9C,$FFA4))；X=0 清 $E7/$E6/$E5/$4016+$E4=#$FF+
// $4017=#$40+$4015=#$0F+$2006←$10 十六轮双写+TXS($FF)+$EC=#$80+$ED=#$C0+$00F0=0→
// $FFD9 JMP 已证 $ED0D(main_init)。入口=RESET 向量 $FFFC→$FF85(硬件，boot 实测经
// $FFD9→$ED0D 1×)+已证 attract_anim_ee17 span JMP@$EE1A+$FFF7 站 JMP(向量填充区)。
const soft_reset_ff85 = {
  name: "soft_reset_ff85",
  entryPhys: 0x1ff85,
  spans: [[0x1ff85, 0x1ff9c], [0x1ffa4, 0x1ffda]],
  doc: "RESET 向量正主：关显示/MMC3 $A000=1/候 3 帧/清 $E7/$E6/$E5/$4016/$2006×32/TXS/$EC-$ED-$00F0 装载→JMP 已证 main_init。span 挖空已证 vsync_wait_3_ff9c。",
};

// —— 第一百三十批（2026-12-12）：$B127 attract 记录发射服务（b13，$fc==5 冷支）——
const attract_record_gate_b127 = {
  name: "attract_record_gate_b127",
  entryPhys: 0x1b127,
  spans: [[0x1b127, 0x1b165]],
  doc: "$0653 哨兵周期服务：==$FF→结束路(A=#$14 JSR 已证 $FC20 far-wrap + $0653=$FF + RTS)；"
     + "负值跳 init，否则 $0649=0/$064E=#$30/$0653=#$80；DEC $064E BPL→RTS(帧倒计时)；"
     + "归零→JSR record_emit_6b_b165 + INC $0649 + CPY #$05 BCS→结束路(发射器 Y∈{0,2} 下死支注记) "
     + "+ $064E=#$02。入口=已证 attract_anim_driver_f1a8 span $1f20a $fc==5 冷支 JSR $B127@ph$1f20c(38-bin 0 转移)。",
};

module.exports = makeDomain("attract",
  [screen_init_a_f04e, screen_init_b_f093, demo_record_match_f110,
   demo_row_ptr_f14c, attract_anim_driver_f1a8, screen_init_c_dead_f29d,
   attract_stream_init_f2e9, attract_screen_init_ee28, attract_park_loop_ef1f,
   attract_gate_ee07, attract_screenb_ee11, attract_anim_ee17, attract_dead_ee1d,
   attract_text_driver_faaa, pad_idle_wait_fb91, pad_idle_wait3_fb9c,
   string_char_sel_fc04, soft_reset_ff85, attract_record_gate_b127],
  {
    0x1f04e: makeShell(()=>AT.gen[0x1f04e], 0x1f04e, screen_init_a_f04e.spans, "__idio_f04e"),
    0x1f093: makeShell(()=>AT.gen[0x1f093], 0x1f093, screen_init_b_f093.spans, "__idio_f093"),
    0x1f110: makeShell(()=>AT.gen[0x1f110], 0x1f110, demo_record_match_f110.spans, "__idio_f110"),
    0x1f14c: makeShell(()=>AT.gen[0x1f14c], 0x1f14c, demo_row_ptr_f14c.spans, "__idio_f14c"),
    0x1f1a8: makeShell(()=>AT.gen[0x1f1a8], 0x1f1a8, attract_anim_driver_f1a8.spans, "__idio_f1a8"),
    0x1f29d: makeShell(()=>AT.gen[0x1f29d], 0x1f29d, screen_init_c_dead_f29d.spans, "__idio_f29d"),
    0x1f2e9: makeShell(()=>AT.gen[0x1f2e9], 0x1f2e9, attract_stream_init_f2e9.spans, "__idio_f2e9"),
    0x1ee28: makeShell(()=>AT.gen[0x1ee28], 0x1ee28, attract_screen_init_ee28.spans, "__idio_ee28"),
    0x1ef1f: makeShell(()=>AT.gen[0x1ef1f], 0x1ef1f, attract_park_loop_ef1f.spans, "__idio_ef1f"),
    0x1ee07: makeShell(()=>AT.gen[0x1ee07], 0x1ee07, attract_gate_ee07.spans, "__idio_ee07"),
    0x1ee11: makeShell(()=>AT.gen[0x1ee11], 0x1ee11, attract_screenb_ee11.spans, "__idio_ee11"),
    0x1ee17: makeShell(()=>AT.gen[0x1ee17], 0x1ee17, attract_anim_ee17.spans, "__idio_ee17"),
    0x1ee1d: makeShell(()=>AT.gen[0x1ee1d], 0x1ee1d, attract_dead_ee1d.spans, "__idio_ee1d"),
    0x1faaa: makeShell(()=>AT.gen[0x1faaa], 0x1faaa, attract_text_driver_faaa.spans, "__idio_faaa"),
    0x1fb91: makeShell(()=>AT.gen[0x1fb91], 0x1fb91, pad_idle_wait_fb91.spans, "__idio_fb91"),
    0x1fb9c: makeShell(()=>AT.gen[0x1fb9c], 0x1fb9c, pad_idle_wait3_fb9c.spans, "__idio_fb9c"),
    0x1fc04: makeShell(()=>AT.gen[0x1fc04], 0x1fc04, string_char_sel_fc04.spans, "__idio_fc04"),
    0x1ff85: makeShell(()=>AT.gen[0x1ff85], 0x1ff85, soft_reset_ff85.spans, "__idio_ff85"),
    0x1b127: makeShell(()=>AT.gen[0x1b127], 0x1b127, attract_record_gate_b127.spans, "__idio_b127"),
  });
const AT=module.exports;
