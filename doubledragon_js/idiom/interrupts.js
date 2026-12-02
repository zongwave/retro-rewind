"use strict";
/* idiom 域模块（G2 地道层）— interrupts：6502 中断向量处理程序。
 * 两处理器共享弹栈收尾 $EC21..$EC26（PLA×3+RTI）；该尾在 NMI span 内，
 * IRQ 经 JMP $EC21 出 span 由派发续跑。 */
const {makeShell, makeDomain}=require("./shell.js");

// NMI 主处理（向量 $FF60 蹦床→$EBEC；RTI 收尾）：
//   $2006←0 双写（PPU 地址复位）；JSR $D96D（PPU/滚动续段）；INC $F1 帧计数；
//   按 $F4 模式查表 $EC28/$EC2E：非零项 → MMC3 命令写 $C000/$C001 +
//   $E000,x 信箱；随后 PLP 风格恢复链：PLA; JSR $FF2D（far 桥弹 bank）、
//   PLA→$EB 写 $8000（还原 $8000 窗口）、JSR $D0A0（OAM 更新，出 span）、
//   PLA×3 复原 X/Y/A → RTI。
const nmi_handler = {
  name: "nmi_handler",
  entryPhys: 0x1ebec,
  spans: [[0x1ebec, 0x1ec27]],
  doc: "NMI：PPU 地址复位+帧计数+按模式切 bank/写信箱，far 桥还原窗口后经 $D0A0 OAM 更新 RTI。",
};

// IRQ/BRK 处理（向量 $EC34 直入）：
//   压 A/X/Y/$BFFF/$EB 现场；$E000/$E001 记返回锚；按 $F4*2 查服务向量表
//   $EC64 → JMPI $00F7 分派（服务程序在他处，尾部汇入 $EC57：PLA; JSR $FF2D
//   弹 bank; PLA→$EB 写 $8000; JMP $EC21 共享弹栈 RTI 尾）。
const irq_brk_handler = {
  name: "irq_brk_handler",
  entryPhys: 0x1ec34,
  spans: [[0x1ec34, 0x1ec64]],
  doc: "IRQ：压现场，$F4 模式查 $EC64 向量 JMPI 分派服务；服务尾经 far 桥还原 bank 共享 RTI。",
};

// —— $EB50-$EBDB 帧处理弹栈族（尾全部 JMP $EC21——该尾在已证 nmi_handler
//    span 内，出 span 由派发进 nmi shell 收尾，不重复登记）——
// $EB50：压 AXY → JSR $FE62/$C670(已证)/$F638 → INC $F1 → $E8 写 $2001 →
// JSR $FD8B/$FC34（bank5 far，已证包装），尾 $EC21。
const alt_frame_handler = {
  name: "alt_frame_handler",
  entryPhys: 0x1eb50,
  spans: [[0x1eb50, 0x1eb6e]],
  doc: "备用帧处理：PPU 流更新+far 调用 $FC34，INC $F1 后共享弹栈尾。",
};
// $EB6E：$F0 负则跳过四连 JSR；置 $F0 bit7、INC $F1、清 $F0，尾 $EC21。
const frame_handler_f0 = {
  name: "frame_handler_f0",
  entryPhys: 0x1eb6e,
  spans: [[0x1eb6e, 0x1eb9b]],
  doc: "$F0 挂起位门控的四段 JSR 帧处理，跑完清 $F0 走共享弹栈尾。",
};
// $EB9B：压 AXY/$EB/$BFFF；读 $2002×2；$F0 负→$EBB9；否则 $F0|=80 后
// JSR $C670 远跳（出 span 进 ppu shell 续）。
const far_state_handler = {
  name: "far_state_handler",
  entryPhys: 0x1eb9b,
  spans: [[0x1eb9b, 0x1ebb9]],
  doc: "压全现场读 $2002，$F0 分派：正向 $C670 PPU 流远跳，负向落 $EBB9。",
};
// $EBB9：$F0 正化后 JSR $C670；按 $F3/$F4 模式三路分派（$EBCE-$EBE3 出 span），尾 $EC21。
const frame_mode_tail = {
  name: "frame_mode_tail",
  entryPhys: 0x1ebb9,
  spans: [[0x1ebb9, 0x1ebdb]],
  doc: "$F0 正化+$C670 后按 $F3/$F4 模式三路分派（出 span），尾共享 $EC21。",
};

// $FF60：NMI 向量真入口（$FFFA:$FFFB=$FF60 实测）。BIT $EC：N 置位（NMI
// 屏蔽影子）→出 span $FF6C；V 置位→JMP $EB6E（已证 frame_handler_f0）；
// 否则 JMP $EB9B（已证 far_state_handler）。每帧一次。
const nmi_vector_dispatch_ff60 = {
  name: "nmi_vector_dispatch_ff60",
  entryPhys: 0x1ff60,
  spans: [[0x1ff60, 0x1ff69]],
  doc: "NMI 向量入口：BIT $EC；N→出 span $FF6C；V→JMP 已证 $EB6E；否则 JMP 已证 $EB9B。",
};

// $D0A0：OAM 双缓冲交换更新（nmi_handler 文档所述 "$D0A0 OAM 更新" 正主）。
// $F1==1→$D0A7 否则 RTS。压 $19/$1A；扫描 7 槽（$3C,x 负且 $4A,x&$20==0）
// 计数 Y 并以 $92,x 追踪 $19=min/$1A=max；Y≥3 且 $19−$1A∈(0,#$0A) 时从
// $D0EA 起 $19 轮 $0200,x↔$0200,y 逐 3 字节成对交换（4 级展开、步距 7）；
// 尾 PLA 复原 $1A/$19 RTS。
// span 止于 $D0B7：扫描+交换+尾复原即已证 mirror_sort_oam_y 例程本体，
// 本例程只补其前置门与压栈段（第二十四批冲突消解，让位已证 span）。
const oam_swap_update_d0a0 = {
  name: "oam_swap_update_d0a0",
  entryPhys: 0x1d0a0,
  spans: [[0x1d0a0, 0x1d0b7]],
  doc: "$F1==1 门（否→RTS）；压 $19/$1A，Y=0/$1A=$FF/$X=$06 置初值；$D0B7 起让位已证 mirror_sort_oam_y。",
};
// $C14E：帧服务三段例程（far 被调）。读 $BFFF 应答 MMC3 IRQ（PHA 丢弃）；
// JSR $C160（#30 节拍判→$C325）/$C3D0/$C596 三段服务；PLA 复原累加器；
// JSR 已证 $FF2D far 返回桥；RTS。
const frame_service_c14e = {
  name: "frame_service_c14e",
  entryPhys: 0x1c14e,
  spans: [[0x1c14e, 0x1c160]],
  doc: "$BFFF 应答丢弃；JSR $C160/$C3D0/$C596 三段；PLA；JSR 已证 $FF2D 桥 RTS。",
};
module.exports = makeDomain("interrupts", [nmi_handler, irq_brk_handler,
  alt_frame_handler, frame_handler_f0, far_state_handler, frame_mode_tail,
  nmi_vector_dispatch_ff60, oam_swap_update_d0a0, frame_service_c14e],
  {
    0x1ebec: makeShell(()=>IT.gen[0x1ebec], 0x1ebec, nmi_handler.spans, "__idio_ebec"),
    0x1ec34: makeShell(()=>IT.gen[0x1ec34], 0x1ec34, irq_brk_handler.spans, "__idio_ec34"),
    0x1eb50: makeShell(()=>IT.gen[0x1eb50], 0x1eb50, alt_frame_handler.spans, "__idio_eb50"),
    0x1eb6e: makeShell(()=>IT.gen[0x1eb6e], 0x1eb6e, frame_handler_f0.spans, "__idio_eb6e"),
    0x1eb9b: makeShell(()=>IT.gen[0x1eb9b], 0x1eb9b, far_state_handler.spans, "__idio_eb9b"),
    0x1ebb9: makeShell(()=>IT.gen[0x1ebb9], 0x1ebb9, frame_mode_tail.spans, "__idio_ebb9"),
    0x1ff60: makeShell(()=>IT.gen[0x1ff60], 0x1ff60, nmi_vector_dispatch_ff60.spans, "__idio_ff60"),
    0x1d0a0: makeShell(()=>IT.gen[0x1d0a0], 0x1d0a0, oam_swap_update_d0a0.spans, "__idio_d0a0"),
    0x1c14e: makeShell(()=>IT.gen[0x1c14e], 0x1c14e, frame_service_c14e.spans, "__idio_c14e"),
  });
const IT=module.exports;
