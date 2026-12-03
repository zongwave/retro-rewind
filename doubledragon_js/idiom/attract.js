"use strict";
/* idiom 域模块（G2 语义模式层）— attract：bank7 $F0xx-$F3xx 演示/标题带
 * （phys$1f027-$1f367，dock E 窗口 $E/$F 页）。含三段同族屏初始化序列、
 * 演示记录比对族、标题动画状态机与一条死变体。
 * 入口证据分三档（写进各 doc）：①运行时转移实测（predprobe 全表 TOP=500）；
 * ②已证/未证宿主静态 JSR 站点（xrefs 全域扫）；③五带全冷且无任何调用点
 * =死变体登记（沿用五十七批 scroll_reset_zero_alt_f64d mirror/死复制惯例）。
 * 本批例程多数五带零执行（演示态未被 tape 触发），等价性由 routine_equiv
 * stage-2 整例程黑盒（4 状态）证明，不依赖带内覆盖。
 * 注：$F006-$F026 与 $F001/$F003 属 [phys$1efd8,0x1f027) 单条未证例程
 * （入口在 $1ee28-$1efd8 execun 带内），不属本模块，留下一批整带收编。 */
const {makeShell, makeDomain}=require("./shell.js");

// $F04E：屏初始化 A。$F050 lda#$80/beq $F092 恒不取（$F092 支死）。
// 入口=未证宿主 JSR $ED73（execun 带 $1ee28-$1f092），运行时实测 1×。
const screen_init_a_f04e = {
  name: "screen_init_a_f04e",
  entryPhys: 0x1f04e,
  spans: [[0x1f04e, 0x1f093]],
  doc: "cli+$FEB8 关显示+$05BB/$05BC=0+$FC20(0)+$0490=0/$048F=$30+$D875/$E214+X=#$2C 经 $F688 记录头+$FCD0 park+$FEB8+A=#8 经 $F69B 画串+$F638 滚动归零+$FD07+$F5BC pump3+A=#$14 $FE7B+$F5DC pump1+RTS；$F050 beq 恒不取($F092 支死)。入口=未证宿主 JSR@$ED73(运行时 1× 实测)。",
};
// $F093：屏初始化 B（A 的同族变体：串索引 A=#2、无 X=#$2C 记录头一段），
// 尾部多做 $FC/$FD=0、$04A5=#$60、$EC=#$80、$F0=0、$FEAC 开显示，再 3×
// {JSR $FB91; JSR $F110} 且 dec $04A5 回环，最后按 $FD/$35 bit6 清位。
// 入口=未证宿主 JSR $EE11（execun 带）；五带全表 0 转移。
const screen_init_b_f093 = {
  name: "screen_init_b_f093",
  entryPhys: 0x1f093,
  spans: [[0x1f093, 0x1f110]],
  doc: "$F04E 同族变体：无 X=#$2C 记录头段、串索引 A=#2；尾段 $FC/$FD=0+$04A5=#$60+$EC=#$80+$F0=0+$FEAC 开显示+3×{JSR $FB91;JSR $F110}(dec $04A5 回环)+按 $FD==#$FF/$35 bit6 清 $35 bit6+$F5DC+RTS。入口=未证宿主 JSR@$EE11(五带 0 转移，静态站点证据式)。",
};
// $F110：演示记录比对。守卫：$80 bit7 置/$35 bit6 未置/$FC==$FF/$E0|$E1==0
// 任一成立 → RTS。否则经 $F14C 取记录流指针，比对 ($29) 低/高字节与 $E0/$E1：
// 失配 → $FC=#$FF；命中 → inc $FC 再读一项与 #$FF 比较，不等则 $FD=A。
const demo_record_match_f110 = {
  name: "demo_record_match_f110",
  entryPhys: 0x1f110,
  spans: [[0x1f110, 0x1f14c]],
  doc: "演示输入记录比对：$80 bit7|$35 bit6|$FC==$FF|$E0|$E1==0 四守卫→RTS；否则 JSR $F14C 取指针，($29,X) 与 $E0/$E1 双字节比对，失配 $FC=#$FF、命中 inc $FC 后读一项 !=#$FF 则 $FD=A。入口=带内 JSR $F0E8/$F0EE/$F0F4(均在 screen_init_b_f093 span 内)。",
};
// $F14C：记录流行指针装载。X=$0422→$F162,X 得次表下标→$F172 双字节指针→
// $29:$2A；Y=$FC*2。RTS。入口=带内 JSR $F126/$F138（$F110 span 内）；
// 带外字节对候选 phys$8835/886a/889a/892f 属未证指针候选，注记不作依据。
const demo_row_ptr_f14c = {
  name: "demo_row_ptr_f14c",
  entryPhys: 0x1f14c,
  spans: [[0x1f14c, 0x1f162]],
  doc: "X=$0422 经 $F162 次表下标→$F172 双字节指针→$29:$2A，Y=$FC*2，RTS。入口=带内 JSR $F126/$F138；带外字节对候选 4 处注记。",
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
  doc: "标题/演示动画驱动：初始化($FEB8/sei/$FC20/$D875/$E214/$EC=#$40/A=#$53)后入状态头 $F1CC——按 $FC 从 $F284/$F290 取 $FF 计数、$F26C/$F278 取串号经 $CD20 装载，$F638/$F02E/$FEAC/$FB7F 后内环 JSR $FB9C($FC==5 插 JSR $B127) dec $FF 回环，再按 $FC 分派(#$0B 等 $E0 bit4 收尾/#$07 JSR $ADC0+$FC=#9/#$06 $FC=#7/#$01 $FF=#$28 内环且 $FF==$14 时 $FC20 #$13 与 #0)其余回 $F1CC。入口=未证宿主 JSR@$EE17；中段入口 $F1CC 带内 JMP×3；五带 0 转移。",
};
// $F29D：屏初始化第三变体（串号经 $F2E7 表按 $0435 取值、A=#$28 经 $FE7B）。
// 全 PRG 无 JSR/JMP 目标、无字节对指针命中、五带 0 转移 = 死变体登记。
const screen_init_c_dead_f29d = {
  name: "screen_init_c_dead_f29d",
  entryPhys: 0x1f29d,
  spans: [[0x1f29d, 0x1f2e5]],
  doc: "$F04E/$F093 同族第三变体(串号经 $F2E7 表按 $0435 取值、A=#$28 经 $FE7B、$35&=#$FB)：全 PRG 无 JSR/JMP 目标+无指针字节对+五带 0 转移=死变体，永不派发。",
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
  doc: "演示流初始化：$35 bit4 早退($F366 RTS)；$0422=$959e[$0422] 推进记录流+$35|=#$10+$FC20(0)+$FD8B+$FEB8+$D875/$E214+$F680+A=#4 $F69B+$0490=#$11/$048F=#$30+A=#$AA $F480+$F638+$F39B+$FCD0+$FD07+$F5BC+$FC20(1)+$EC=#$80+$F0=0+$FEAC；子块 $F345 等 $E0 bit4(inc $04A5+JSR $EE23)；尾 $FEB8+$FC20(#$FC)+$F5DC+$35&=#$EF+RTS。入口=未证宿主 JSR@$ED76(运行时 1× 实测)。",
};

module.exports = makeDomain("attract",
  [screen_init_a_f04e, screen_init_b_f093, demo_record_match_f110,
   demo_row_ptr_f14c, attract_anim_driver_f1a8, screen_init_c_dead_f29d,
   attract_stream_init_f2e9],
  {
    0x1f04e: makeShell(()=>AT.gen[0x1f04e], 0x1f04e, screen_init_a_f04e.spans, "__idio_f04e"),
    0x1f093: makeShell(()=>AT.gen[0x1f093], 0x1f093, screen_init_b_f093.spans, "__idio_f093"),
    0x1f110: makeShell(()=>AT.gen[0x1f110], 0x1f110, demo_record_match_f110.spans, "__idio_f110"),
    0x1f14c: makeShell(()=>AT.gen[0x1f14c], 0x1f14c, demo_row_ptr_f14c.spans, "__idio_f14c"),
    0x1f1a8: makeShell(()=>AT.gen[0x1f1a8], 0x1f1a8, attract_anim_driver_f1a8.spans, "__idio_f1a8"),
    0x1f29d: makeShell(()=>AT.gen[0x1f29d], 0x1f29d, screen_init_c_dead_f29d.spans, "__idio_f29d"),
    0x1f2e9: makeShell(()=>AT.gen[0x1f2e9], 0x1f2e9, attract_stream_init_f2e9.spans, "__idio_f2e9"),
  });
const AT=module.exports;
