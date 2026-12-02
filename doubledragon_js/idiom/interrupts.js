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

module.exports = makeDomain("interrupts", [nmi_handler, irq_brk_handler],
  {
    0x1ebec: makeShell(()=>IT.gen[0x1ebec], 0x1ebec, nmi_handler.spans, "__idio_ebec"),
    0x1ec34: makeShell(()=>IT.gen[0x1ec34], 0x1ec34, irq_brk_handler.spans, "__idio_ec34"),
  });
const IT=module.exports;
