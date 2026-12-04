"use strict";
/* idiom 域模块（G2 语义模式层）— statesvc：bank4 槽位状态机服务簇
 * （log$8000-$9FFF=phys$08000-$09fff）。$80AD 状态派发器（已证 entities，
 * span 止于 $80CA）按 A=$43,X 槽状态值做 Y=A<<1 索引 TBL-$80CA（本批登记，
 * $80CA-$8150 共 67 对向量→$29:$2A，jmpi($29)@log$80c7）进入状态 handler。
 * 本批收 TBL idx45-61 落 bank4 的 13 个 handler（idx45/$8C86…idx61/$8F05）：
 * 每 handler 尾惯用法 lda #$NN; jsr $A370（未证注记：A<<2 读 TBL-$A390 4 字节
 * 项=handler→$29:$2A+记录基→$2B:$2C，jsr 已证 $9F98/$9DE5，ldx $19，rts；
 * 建议 b71 与 TBL-$A390 一并收编）或 lda #$NN; sta $C7,X 直落流尾。$C006=
 * bank14 跳转表项（phys$1c006 4c 20 fc）→已证 $FC20。handler 间夹的字节岛=
 * 状态流记录（已证 $9F98 流引擎按 $29/$2B 消费），本批以 STATIC-DATA 划账
 * （REC-8CD7 含 TBL-$8CEB 12B 偏移表，读点=$8C86 体 lda $8CEB,Y）。
 * $8F05 用 stride-2 表基 $8F27/$8F35（与原语尾代码字节重叠，原作者 trick），
 * 实测仅槽 $bf,X=2→Y=4 取 $8F47/$8F4A（VEC-8F2B 划账）。入口证据分档：
 * predprobe long+fuzz_long 实测 80ad 直入 $8D91 1758+565×、$8C86 1932+×、
 * $8E6D 289×、$8DEE 144×、$8F05 127×、$8E4C 79+86×、$8ED5 26+78×、$8E90 8×、
 * $8D0E 26×（+本批 $8ED5 静态 jmp）；$8CFA/$8DC2/$8E14/$8E32/$8ED8 四带
 * 0 观测=TBL 表对 raw 证据式（沿 b69 惯例，状态码门控非死变体）。$8E32/$8DEE/
 * $8E90 系真入口，勘正 da65 误析锚点（原 $8E39/$8DF9/$8E97 锚为错位解码）；
 * $8E4C 尾 jmp $9FBF（已证 triple_jsr_9fbf）。W3 段 $9F49/$9F63/$9F7D/$9F97/
 * $9FBE 五枚 RTS 尾块为已证 coord/stream 例程（b前 entities 窗）span 刻意止于
 * rts 前留下的单指令残账，入口=已证前驱体落穿/jmp 实测（9f30->9f49 433+1625×、
 * 9f60->9f63、9f64->9f7d 718×、9f7e->9f97 1587×、9f98->9fbe 2468×）。 */
const {makeShell, makeDomain}=require("./shell.js");

const slot_stream_arm_8c86 = {
  name: "slot_stream_arm_8c86", entryPhys: 0x08c86, spans: [[0x08c86, 0x08cd7]],
  doc: "槽流装填：guard→JSR 已证 $A026；$C006(=jmp 表→已证 $FC20) #$4C；$0316,X=0；$29:$2A←$8CE3/$8CE7（REC-8CD7 内双记录指针，按 $03C1,X bit1 选）；$2B:$2C←$8CD7；X≥2 且 $0034 非负→记录基 += TBL-$8CEB[$0422]；尾 JSR 已证 $9F98/$9DE5 RTS。入口=TBL-$80CA idx45+已证 $80AD 派发实测 1932×。",
};
const state11_relay_8cfa = {
  name: "state11_relay_8cfa", entryPhys: 0x08cfa, spans: [[0x08cfa, 0x08d07]],
  doc: "状态 $11 中继：guard→JSR 已证 $A026；A=#$11 JSR 未证 $A370（装流+换态注记）RTS。入口=TBL-$80CA idx46 表对 raw；四带 0 观测=状态码门控（证据式）。",
};
const state12_relay_8d0e = {
  name: "state12_relay_8d0e", entryPhys: 0x08d0e, spans: [[0x08d0e, 0x08d1b]],
  doc: "状态 $12 中继：同族 guard→JSR 已证 $A026→A=#$12 JSR 未证 $A370 RTS。入口=TBL idx47+本批 $8ED5 静态 jmp+已证 $80AD 实测 26×。",
};
const state15_init_8d91 = {
  name: "state15_init_8d91", entryPhys: 0x08d91, spans: [[0x08d91, 0x08dbb]],
  doc: "槽状态 $15 初始化：X=$19；guard→$43,X|=$80、$0316,X/$5C,X/$55,X=0、$C006 #$4D；$bf,X==$0C 时 $63,X^=$80（翻转朝向/贴图位）；尾 A=#$15 JSR 未证 $A370 RTS。入口=TBL idx51+已证 $80AD 实测 1758/565×。",
};
const state16_relay_flip_8dc2 = {
  name: "state16_relay_flip_8dc2", entryPhys: 0x08dc2, spans: [[0x08dc2, 0x08de3]],
  doc: "连体：状态 $16 中继（guard→JSR 已证 $A026→A=#$16 JSR 未证 $A370）落穿门——$C7,X&$7F==$04 且 $55,X==0 时 $0063,X^=$80；RTS。入口=TBL idx52 表对 raw（证据式）。",
};
const state19_stream_8dee = {
  name: "state19_stream_8dee", entryPhys: 0x08dee, spans: [[0x08dee, 0x08e14]],
  doc: "状态 $19 流驱动帧体：guard→JSR 已证 $A026、$C7,X=#$19、$C006 #$4D（bmi 跳至计时段）；每帧 inc $55,X，达 8→$43,X=#$13 换态；尾 JSR 已证 $9DE5/$9E38/$9DFD RTS。入口=TBL idx53+已证 $80AD 实测 144×（真入口，勘正 da65 锚 $8DF9）。",
};
const state17_relay_8e14 = {
  name: "state17_relay_8e14", entryPhys: 0x08e14, spans: [[0x08e14, 0x08e21]],
  doc: "状态 $17 中继：同族 guard→JSR 已证 $A026→A=#$17 JSR 未证 $A370 RTS。入口=TBL idx54 表对 raw（证据式）。",
};
const state18_gate_8e32 = {
  name: "state18_gate_8e32", entryPhys: 0x08e32, spans: [[0x08e32, 0x08e45]],
  doc: "状态 $18 门控帧体：guard→JSR 已证 $A026→A=#$18 JSR 未证 $A370；JSR 已证 $9E38/$9DFD RTS。入口=TBL idx55 表对 raw（真入口，勘正 da65 锚 $8E39）。",
};
const knockback_state19_8e4c = {
  name: "knockback_state19_8e4c", entryPhys: 0x08e4c, spans: [[0x08e4c, 0x08e68]],
  doc: "击倒装载：guard→JSR 已证 $A026；$0325,X=#7、$0316,X=#3、$4A,X|=$80；A=#$19 JMP 已证 $9FBF（三连 JSR 尾）。入口=TBL idx56+已证 $80AD 实测 79/86×。",
};
const state1a_relay_snd_8e6d = {
  name: "state1a_relay_snd_8e6d", entryPhys: 0x08e6d, spans: [[0x08e6d, 0x08e7f]],
  doc: "状态 $1A 中继带音：guard→JSR 已证 $A026→$C006 #$1C→A=#$1A JSR 未证 $A370 RTS。入口=TBL idx57+已证 $80AD 实测 289×。",
};
const state18_drain_8e90 = {
  name: "state18_drain_8e90", entryPhys: 0x08e90, spans: [[0x08e90, 0x08ed5]],
  doc: "状态 $18 计时耗散体：guard→JSR 已证 $A026；装载 $C7,X=#$18、$55,X=#8、$0316,X=#4、$4A,X|=$80、$032D,X=0、$0325,X=#5、$C006 #$1E；bmi 跳至计时段：dec $55,X 归零→$032D,X=$80、$43,X=#$13 换态、$0325,X=#1；尾 JSR 已证 $9DE5/$9E38/$9DFD RTS。入口=TBL idx58+已证 $80AD 实测 8×（真入口，勘正 da65 锚 $8E97）。",
};
const jmp_state12_8ed5 = {
  name: "jmp_state12_8ed5", entryPhys: 0x08ed5, spans: [[0x08ed5, 0x08ed8]],
  doc: "单跳中继：JMP $8D0E（状态 $12 体复用槽）。入口=TBL idx59+已证 $80AD 实测 26/78×。",
};
const state1b_relay_flip_8ed8 = {
  name: "state1b_relay_flip_8ed8", entryPhys: 0x08ed8, spans: [[0x08ed8, 0x08efe]],
  doc: "连体：状态 $1B 中继（guard→JSR 已证 $A026→A=#$1B JSR 未证 $A370）落穿门——$C7,X&$7F==$02 且 $55,X==$02 时 $0063,X^=$80；JSR 已证 $9DE5 RTS。入口=TBL idx60 表对 raw（证据式）。",
};
const stream_pair_select_8f05 = {
  name: "stream_pair_select_8f05", entryPhys: 0x08f05, spans: [[0x08f05, 0x08f2b]],
  doc: "按 $bf,X 选流对：guard→JSR 已证 $A026；Y=$bf,X<<1，$29:$2A←[$8F27,Y]/[$8F28,Y]、$2B:$2C←[$8F35,Y]/[$8F36,Y]（stride-2 表基与原语尾代码字节重叠的原作者 trick；实测唯一取用槽 $bf,X=2→Y=4=$8F47/$8F4A，见 VEC-8F2B）；JSR 已证 $9F98/$9DE5 RTS。入口=TBL idx61+已证 $80AD 实测 127×。",
};
const rts_tail_9f49 = {
  name: "rts_tail_9f49", entryPhys: 0x09f49, spans: [[0x09f49, 0x09f4a]],
  doc: "已证 coord_offset_add_9f30 尾 RTS 残账块。入口=已证 $9F30 落穿实测 433/1625×。",
};
const rts_tail_9f63 = {
  name: "rts_tail_9f63", entryPhys: 0x09f63, spans: [[0x09f63, 0x09f64]],
  doc: "已证 coord_offset_add_alt_9f4a 尾 RTS 残账块。入口=已证 $9F4A 体落穿实测。",
};
const rts_tail_9f7d = {
  name: "rts_tail_9f7d", entryPhys: 0x09f7d, spans: [[0x09f7d, 0x09f7e]],
  doc: "已证 coord 减法例程（$9F64 体）尾 RTS 残账块。入口=已证前驱落穿实测 718×。",
};
const rts_tail_9f97 = {
  name: "rts_tail_9f97", entryPhys: 0x09f97, spans: [[0x09f97, 0x09f98]],
  doc: "已证 coord_offset_sub_alt_9f7e 尾 RTS 残账块。入口=已证前驱落穿实测 1587×。",
};
const rts_tail_9fbe = {
  name: "rts_tail_9fbe", entryPhys: 0x09fbe, spans: [[0x09fbe, 0x09fbf]],
  doc: "已证 stream_tail_timer_9fb6 尾 RTS 残账块。入口=已证 $9F98/$9FB6 落穿实测 2468/711×。",
};

module.exports = makeDomain("statesvc",
  [slot_stream_arm_8c86, state11_relay_8cfa, state12_relay_8d0e,
   state15_init_8d91, state16_relay_flip_8dc2, state19_stream_8dee,
   state17_relay_8e14, state18_gate_8e32, knockback_state19_8e4c,
   state1a_relay_snd_8e6d, state18_drain_8e90, jmp_state12_8ed5,
   state1b_relay_flip_8ed8, stream_pair_select_8f05,
   rts_tail_9f49, rts_tail_9f63, rts_tail_9f7d, rts_tail_9f97, rts_tail_9fbe],
  {
    0x08c86: makeShell(()=>R.gen[0x08c86], 0x08c86, slot_stream_arm_8c86.spans, "__idio_08c86"),
    0x08cfa: makeShell(()=>R.gen[0x08cfa], 0x08cfa, state11_relay_8cfa.spans, "__idio_08cfa"),
    0x08d0e: makeShell(()=>R.gen[0x08d0e], 0x08d0e, state12_relay_8d0e.spans, "__idio_08d0e"),
    0x08d91: makeShell(()=>R.gen[0x08d91], 0x08d91, state15_init_8d91.spans, "__idio_08d91"),
    0x08dc2: makeShell(()=>R.gen[0x08dc2], 0x08dc2, state16_relay_flip_8dc2.spans, "__idio_08dc2"),
    0x08dee: makeShell(()=>R.gen[0x08dee], 0x08dee, state19_stream_8dee.spans, "__idio_08dee"),
    0x08e14: makeShell(()=>R.gen[0x08e14], 0x08e14, state17_relay_8e14.spans, "__idio_08e14"),
    0x08e32: makeShell(()=>R.gen[0x08e32], 0x08e32, state18_gate_8e32.spans, "__idio_08e32"),
    0x08e4c: makeShell(()=>R.gen[0x08e4c], 0x08e4c, knockback_state19_8e4c.spans, "__idio_08e4c"),
    0x08e6d: makeShell(()=>R.gen[0x08e6d], 0x08e6d, state1a_relay_snd_8e6d.spans, "__idio_08e6d"),
    0x08e90: makeShell(()=>R.gen[0x08e90], 0x08e90, state18_drain_8e90.spans, "__idio_08e90"),
    0x08ed5: makeShell(()=>R.gen[0x08ed5], 0x08ed5, jmp_state12_8ed5.spans, "__idio_08ed5"),
    0x08ed8: makeShell(()=>R.gen[0x08ed8], 0x08ed8, state1b_relay_flip_8ed8.spans, "__idio_08ed8"),
    0x08f05: makeShell(()=>R.gen[0x08f05], 0x08f05, stream_pair_select_8f05.spans, "__idio_08f05"),
    0x09f49: makeShell(()=>R.gen[0x09f49], 0x09f49, rts_tail_9f49.spans, "__idio_09f49"),
    0x09f63: makeShell(()=>R.gen[0x09f63], 0x09f63, rts_tail_9f63.spans, "__idio_09f63"),
    0x09f7d: makeShell(()=>R.gen[0x09f7d], 0x09f7d, rts_tail_9f7d.spans, "__idio_09f7d"),
    0x09f97: makeShell(()=>R.gen[0x09f97], 0x09f97, rts_tail_9f97.spans, "__idio_09f97"),
    0x09fbe: makeShell(()=>R.gen[0x09fbe], 0x09fbe, rts_tail_9fbe.spans, "__idio_09fbe"),
  });
const R=module.exports;
