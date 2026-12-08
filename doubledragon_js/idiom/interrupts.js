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
  doc: "NMI：$2006 双写 0(滚动锁存复位)+JSR $D96D(scroll_commit 提交)；汇 $EBF7：INC $F1 帧计数+$F4 查 $EC28/$EC2E 双行表(首行 0 取次行)同写 $C000/$C001+$E000,X(X=$EA) 信箱+$F0=0 清忙；$EC14 弹 $BFFF/$EB 影子经 $FF2D far 桥还原 $8000 窗口+JSR $D0A0 OAM 交换；$EC21 弹 AXY RTI。b186 补缺：$D96D 提交与 $F0=0。",
};

// IRQ/BRK 处理（向量 $EC34 直入）：
//   压 A/X/Y 后 A 快照写 $E000/$E001（旧注"记返回锚"未证，实为 A 值信箱）；
//   再压 $EB、$BFFF（b186 勘正顺序，旧注 $BFFF/$EB 倒置）；按 X=2*$F4 查服务
//   向量表 $EC64（表四项静态坐死：0→$EC6C、1/3→$EC7D、2→$ECB7）→ JMPI ($F7)
//   分派（服务在他处，尾汇入 $EC57：PLA; JSR $FF2D 弹 bank; PLA→$EB 写 $8000;
//   JMP $EC21 共享弹栈 RTI 尾）。
const irq_brk_handler = {
  name: "irq_brk_handler",
  entryPhys: 0x1ec34,
  spans: [[0x1ec34, 0x1ec64]],
  doc: "IRQ：压 AXY+A 快照写 $E000/$E001 信箱+压 $EB/$BFFF；X=2*$F4 查 $EC64 向量(0→$EC6C、1/3→$EC7D、2→$ECB7) JMPI 分派；服务尾经 $EC57 far 桥还原 bank 共享 RTI。b186 补表四项全录+压栈顺序。",
};

// —— $EB50-$EBDB 帧处理弹栈族（尾全部 JMP $EC21——该尾在已证 nmi_handler
//    span 内，出 span 由派发进 nmi shell 收尾，不重复登记）——
// $EB50：压 AXY → JSR $FE62/$C670(已证)/$F638 → INC $F1 → $E8 写 $2001 →
// JSR $FD8B/$FC34（bank5 far，已证包装），尾 $EC21。
const alt_frame_handler = {
  name: "alt_frame_handler",
  entryPhys: 0x1eb50,
  spans: [[0x1eb50, 0x1eb6e]],
  doc: "备用帧处理(无 $F0 门控)：压 AXY→JSR $FE62(OAM DMA)/$C670(ppu_stream_update)/$F638(scroll_reset_zero)→INC $F1→$E8 写 $2001 恢复显示掩码→JSR $FD8B(oam_shadow_merge)/$FC34→JMP $EC21 共享弹栈尾。b184b 勘正：旧注只记六段调用中的两段，漏 $FE62/$F638/$FD8B 与掩码恢复。",
};
// $EB6E：入口先压 A/X/Y；$F0 bit7 置则整体跳过；否则置忙位 $F0|=#$80 后连跑
// 七段 JSR：$C670(ppu_stream_update)/$F367/$F49F/$F51F/$F638(scroll_reset_zero)/
// $FD8B(oam_shadow_merge)/$FC34；INC $F1(帧计数)、$F0=0 清忙，尾 JMP $EC21 共享弹栈。
const frame_handler_f0 = {
  name: "frame_handler_f0",
  entryPhys: 0x1eb6e,
  spans: [[0x1eb6e, 0x1eb9b]],
  doc: "$F0 bit7 忙位门控的七段 JSR 帧处理序列(含 $C670 PPU 流更新与 $FD8B OAM 影合)；跑完 INC $F1、清 $F0，JMP $EC21 共享弹栈尾。b184 勘正：旧注\"四段\"计错。",
};
// $EB9B：压 AXY/$EB/$BFFF 影子；$E8 写 $2001 恢复显示掩码；JSR $FE62(OAM
// DMA) 后读 $2002×2；$F0 bit7 置(忙)→直跳 $EC14 bank 弹还原汇(跳过帧主流程)；
// 未置→落穿 $EBB9(frame_mode_tail 入口)。
const far_state_handler = {
  name: "far_state_handler",
  entryPhys: 0x1eb9b,
  spans: [[0x1eb9b, 0x1ebb9]],
  doc: "压 AXY/$EB/$BFFF 全现场+$E8→$2001 恢复掩码+JSR $FE62 OAM DMA+读 $2002×2；$F0 bit7 忙→跳 $EC14 bank 弹还原汇(弹 $EB/$BFFF 影子+JSR $FF2D+$D0A0 OAM 交换)，未忙→落穿 $EBB9 帧模式主流程。b184b 勘正：旧注正负方向反写(bmi 目标=$EC14，非负向落 $EBB9)。",
};
// $EBB9：$F0 |=#$80 置忙位后 JSR $C670；按 $F3 一次性投递到 $F4，再按 $F4 分派（$EBCE-$EBE3 出
// span，落已证 nmi_handler span）；汇 $EBF7 信箱写入→$EC14 bank 弹还原→$EC21 RTI 弹栈尾。
const frame_mode_tail = {
  name: "frame_mode_tail",
  entryPhys: 0x1ebb9,
  spans: [[0x1ebb9, 0x1ebdb]],
  doc: "$F0|=#$80 置忙位(旧注\"正化\"方向反)→JSR $C670；$F3 bit7 置则一次性消费($F4←$F3&$7F、$F3←0)；按 $F4 三路：0→$2006 双写 0 锁存+JSR $D96D(scroll_commit)、1/3→JSR $ECDD、其余→JSR $D99B(scroll_commit_alt2)（出 span 均落已证 nmi_handler span 的汇 $EBF7：INC $F1+按 $F4 查 $EC28/$EC2E 双行表(首行 0 则取次行)写字节到 $C000/$C001/$E000,X 信箱+清 $F0→$EC14 bank 弹还原→$EC21）。",
};

// $FF60：NMI 向量真入口（$FFFA:$FFFB=$FF60 实测）。BIT $EC 后真值表
// （b185 勘正，旧注两处方向反写）：N 清→出 span $FF6C；N 置∧V 清
// （bvc $FF69）→JMP $EB6E（已证 frame_handler_f0）；N 置∧V 置→JMP
// $EB9B（已证 far_state_handler）。每帧一次。
const nmi_vector_dispatch_ff60 = {
  name: "nmi_vector_dispatch_ff60",
  entryPhys: 0x1ff60,
  spans: [[0x1ff60, 0x1ff69]],
  doc: "NMI 向量入口：BIT $EC；N 清→出 span $FF6C；N 置∧V 清→JMP 已证 $EB6E；N 置∧V 置→JMP 已证 $EB9B。b185 勘正：旧注 N/V 两处方向反写。",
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
  doc: "$F1==1 门（否→RTS）；压 $19/$1A；置初值 Y=0→$19=Y、$1A=#$FF、X=#$06；$D0B7 起让位已证 mirror_sort_oam_y。",
};
// $C14E：帧服务三段例程（far 被调）。读 $BFFF 应答 MMC3 IRQ，值 PHA 暂存
// （b186 勘正：非丢弃——三段服务后 PLA 弹回 A，RTS 时 A=$BFFF 应答值）；
// JSR $C160（#30 节拍判→$C325）/$C3D0/$C596 三段服务；JSR 已证 $FF2D far
// 返回桥；RTS。
const frame_service_c14e = {
  name: "frame_service_c14e",
  entryPhys: 0x1c14e,
  spans: [[0x1c14e, 0x1c160]],
  doc: "读 $BFFF 应答 MMC3 IRQ 并 PHA 暂存；JSR $C160/$C3D0/$C596 三段服务；PLA 弹回应答值入 A（RTS 返回值）；JSR 已证 $FF2D 桥 RTS。b186 勘正：旧注\"丢弃\"不实，是跨调用暂存。",
};

// —— 第六十三批（2026-12-03）：$EBE0/$EBE6/$EC7D/$ECB7/$ECDD IRQ 模式服务组 ——
// $EBE0：NMI 帧尾模式支(1/3 模式)：JSR 已证 $ECDD(mode gate)+JMP $EBF7(nmi_handler
// span 内续跑)。入口=已证 frame_mode_tail span 内 $EBD8/$EBDC beq(A==$01/$03)。五带 0 转移。
const nmi_stub_ebe0 = {
  name: "nmi_stub_ebe0",
  entryPhys: 0x1ebe0,
  spans: [[0x1ebe0, 0x1ebe6]],
  doc: "NMI 帧尾 1/3 模式支：JSR $ECDD 后回 nmi_handler span $EBF7。入口=已证 frame_mode_tail span 内分支(0 转移)。",
};
// $EBE6：NMI 帧尾其余模式支：JSR $D99B(bank5)+JMP $EBF7。入口=同 span $EBDE bne。五带 0 转移。
const nmi_stub_ebe6 = {
  name: "nmi_stub_ebe6",
  entryPhys: 0x1ebe6,
  spans: [[0x1ebe6, 0x1ebec]],
  doc: "NMI 帧尾他模式支：JSR $D99B far 后回 $EBF7。入口=已证 frame_mode_tail span 内 $EBDE(0 转移)。",
};
// $EC7D：IRQ 服务表($EC64)模式 1/3 处理器：$F2==0 首跑支：lda $ec28 查
// sec/sbc $ec28,X 差值经 $EC98 三连 MMC3 写($C000/$C001/$E001)+JSR 已证 $D96D+
// INC $F2+JMP $EC57(irq_brk_handler span 弹栈尾)；$F2!=0 支 $ECA9：sta $E000+
// INC $F2+JSR $F5E0/$FC34(far 桥，已证包装)+JMP $EC57。$EC87-$EC8E 死支($EC85 BNE 恒取自指，LDA #$80 使 Z 恒 0；死支体=$EC2E 双行变体，$EC81-$EC85 为活前缀)。入口=已证 irq_brk_handler jmpi 表项 $EC64+2/+6；$F4∈{1,3}=
// 游玩模式，attract 期五带 0 观测(表项 jmpi 仅 $F4=0→$EC6C 被观测)。
const irq_service_ec7d = {
  name: "irq_service_ec7d",
  entryPhys: 0x1ec7d,
  spans: [[0x1ec7d, 0x1ecb7]],
  doc: "IRQ 模式1/3 服务：$F2==0 首跑 A=$EC28[0]−$EC28[$F4] 差值经 $EC98 写 $C000/$C001/$E001+JSR $D96D+INC $F2；$F2≠0 复跑 A=$F2 写 $E000 信箱+INC $F2+JSR $F5E0/$FC34；均尾汇入 $EC57 弹栈。死支 $EC87-$EC8E=$EC2E 双行变体。入口=jmpi 表项(游玩模式 $F4∈{1,3}，attract 0 观测)。b185 勘正死支定位与 $EC85 恒跳机理。",
};
// $ECB7：IRQ 服务表模式 2 处理器（b185 勘正：旧注把首跑支误记成 $E000 信箱尾，
// 且给复跑尾多记了 INC $F2）：$F2==0 首跑=$ECBB：A=#$18(LDX #$80 后 BNE 恒跳，
// $ECC1 #$1C 为死支)→写 MMC3 $C000/$C001+JSR $F611(B 屏滚动提交,已证)+INC $F2
// +JMP $EC57；$F2≠0 复跑=$ECD1：A=$F2 写 $E000 信箱+JSR $F5E0/$FC34(无 INC)
// +JMP $EC57。入口=jmpi 表项 $EC64+4。五带 0 观测。
const irq_service_ecb7 = {
  name: "irq_service_ecb7",
  entryPhys: 0x1ecb7,
  spans: [[0x1ecb7, 0x1ecdd]],
  doc: "IRQ 模式2 服务：$F2==0 首跑 #$18 写 MMC3 $C000/$C001+JSR $F611+INC $F2；$F2≠0 复跑 A=$F2 写 $E000 信箱+JSR $F5E0/$FC34(无 INC)；均尾汇入 $EC57。入口=jmpi 表项(0 观测)。b185 勘正：首跑支非信箱尾，复跑尾无 INC。",
};
// $ECDD：模式闸：$F4∈{1,3} → $ECEA：$E9=($E9&$FC)|$0663、读 $2002、$2005←$F5、
// $2005←$0661(粗调)、$2000←$E9、RTS；否则 $ECE7 中段→$ED07：cmp #$02 双分支
// 皆 RTS 空操作(A=$F4 透传)。入口=本批 nmi_stub_ebe0 JSR(其入口=已证 span 分支)。五带 0 转移。
const irq_mode_gate_ecdd = {
  name: "irq_mode_gate_ecdd",
  entryPhys: 0x1ecdd,
  spans: [[0x1ecdd, 0x1ed0d]],
  doc: "$F4∈{1,3} 写 $E9 影子+$2005×2+$2000；他模式空 RTS($ED07 双支皆 RTS)。入口=nmi_stub_ebe0 JSR(0 转移)。",
};

// —— 第六十四批（2026-12-03）：$FF69/$FF6C NMI 向量派发他支胶合 ——
// $FF69：N 置位 V 清支→JMP 已证 $EB6E(frame_handler_f0)。入口=已证
// nmi_vector_dispatch_ff60 span $FF64 BVC。
const nmi_glue_ff69 = {
  name: "nmi_glue_ff69",
  entryPhys: 0x1ff69,
  spans: [[0x1ff69, 0x1ff6c]],
  doc: "NMI N=1/V=0 支：JMP 已证 $EB6E。入口=已证 dispatch span $FF64 BVC。",
};
// $FF6C：N 清支（b185 勘正方向）：V 清（bvc $FF71）→中断帧丢弃段($E9 &= #$7F
// 关 NMI→$2000+读 $2002+PLA×4 弃帧+STA $EC+PLA+RTS)；V 置→JMP 已证
// $EB50(alt_frame_handler)。入口=已证 dispatch span $FF62 BPL。
const nmi_glue_ff6c = {
  name: "nmi_glue_ff6c",
  entryPhys: 0x1ff6c,
  spans: [[0x1ff6c, 0x1ff85]],
  doc: "NMI N=0 支：V 清→$FF71 关 NMI+PLA×4 弃帧 RTS；V 置→JMP 已证 $EB50。入口=已证 dispatch span $FF62 BPL。b185 勘正：旧注 V 方向反写(bvc)。",
};
module.exports = makeDomain("interrupts", [nmi_handler, irq_brk_handler,
  alt_frame_handler, frame_handler_f0, far_state_handler, frame_mode_tail,
  nmi_vector_dispatch_ff60, oam_swap_update_d0a0, frame_service_c14e,
  nmi_stub_ebe0, nmi_stub_ebe6, irq_service_ec7d, irq_service_ecb7, irq_mode_gate_ecdd,
  nmi_glue_ff69, nmi_glue_ff6c],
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
    0x1ebe0: makeShell(()=>IT.gen[0x1ebe0], 0x1ebe0, nmi_stub_ebe0.spans, "__idio_ebe0"),
    0x1ebe6: makeShell(()=>IT.gen[0x1ebe6], 0x1ebe6, nmi_stub_ebe6.spans, "__idio_ebe6"),
    0x1ec7d: makeShell(()=>IT.gen[0x1ec7d], 0x1ec7d, irq_service_ec7d.spans, "__idio_ec7d"),
    0x1ecb7: makeShell(()=>IT.gen[0x1ecb7], 0x1ecb7, irq_service_ecb7.spans, "__idio_ecb7"),
    0x1ecdd: makeShell(()=>IT.gen[0x1ecdd], 0x1ecdd, irq_mode_gate_ecdd.spans, "__idio_ecdd"),
    0x1ff69: makeShell(()=>IT.gen[0x1ff69], 0x1ff69, nmi_glue_ff69.spans, "__idio_ff69"),
    0x1ff6c: makeShell(()=>IT.gen[0x1ff6c], 0x1ff6c, nmi_glue_ff6c.spans, "__idio_ff6c"),
  });
const IT=module.exports;
