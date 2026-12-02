"use strict";
/* idiom 域模块（G2 地道层）— cmdstream：精灵记录命令流解释器族（phys$1e867-
 * $1ea4d）。$04A7=剩余命令数，$29:$2A=命令流指针，处理器经 JMPI 远分派进入
 * （handler 向量表 $E885,x，JMPI 出 span 由派发续跑），handler 尾跳两条
 * 记录发射机 $E9E1/$EA2E 或汇入取指环 $E871。区段数据缝隙 $1e885-$1e894、
 * $1e8b3-$1e8c5、$1e9a7-$1e9e1（含 $E9A7/$E9C4 查表）不属任何例程。 */
const {makeShell, makeDomain}=require("./shell.js");

// $E867：far 命令调用公共回程尾：PLA→JSR $FF2D（far 桥弹 bank）→RTS。
const cmd_far_tail = {
  name: "cmd_far_tail",
  entryPhys: 0x1e867,
  spans: [[0x1e867, 0x1e86c]],
  doc: "命令 far 回程尾：PLA; JSR $FF2D 弹 bank; RTS。",
};

// $E86C：命令流入口：$04A7==0 → RTS（派发续跑）；否则 Y=0 入取指环。
const cmd_stream_start = {
  name: "cmd_stream_start",
  entryPhys: 0x1e86c,
  spans: [[0x1e86c, 0x1e871]],
  doc: "流入口：$04A7 计数为零 RTS，否则 LDY #0 进取指环。",
};

// $E871：取指分发：opcode=($29),y <<1 索引 $E885,x 向量对 → $2B:$2C，
// JMPI 远间接入 handler（出 span）。
const cmd_fetch_dispatch = {
  name: "cmd_fetch_dispatch",
  entryPhys: 0x1e871,
  spans: [[0x1e871, 0x1e885]],
  doc: "取指：op=($29),y*2 经 $E885 向量对得 handler，JMPI 远分派。",
};

// $E894：流 2 字节→$1C/$1D，尾 JMP $E9E1 批发射。
const cmd_stream2_emit_a = {
  name: "cmd_stream2_emit_a",
  entryPhys: 0x1e894,
  spans: [[0x1e894, 0x1e8a1]],
  doc: "流 2 字节→$1C/$1D，JMP $E9E1 记录发射 A。",
};

// $E8A1：流 3 字节→$1C/$2B/$2C，尾 JMP $EA2E。
const cmd_stream3_emit_b = {
  name: "cmd_stream3_emit_b",
  entryPhys: 0x1e8a1,
  spans: [[0x1e8a1, 0x1e8b3]],
  doc: "流 3 字节→$1C/$2B:$2C，JMP $EA2E 记录发射 B。",
};

// $E8C5：JSR $E98E 载行度量；A=$1D*3；流→$2B:$2C；JSR $E980 前进；尾 JMP $EA2E。
const cmd_scaled_pair_emit = {
  name: "cmd_scaled_pair_emit",
  entryPhys: 0x1e8c5,
  spans: [[0x1e8c5, 0x1e8e0]],
  doc: "JSR $E98E 后 A=$1D*3 为偏移，流→$2B:$2C JSR $E980，尾 JMP $EA2E。",
};

// $E8E0：流→$2B:$2C；与 $29:$2A 换载（现场 PHA 保存）JSR $E86C 嵌套消费
// 子流；恢复后尾 JMP $E871 续主环。
const cmd_nested_stream = {
  name: "cmd_nested_stream",
  entryPhys: 0x1e8e0,
  spans: [[0x1e8e0, 0x1e90b]],
  doc: "流指针换载 $29:$2A↔$2B:$2C，JSR $E86C 嵌套消费子流后恢复续环。",
};

// $E90B：精灵增量 handler：$1E=流低字节计数，$1D=表 $E9A7[$00BF,$1A]；
// 表值 $FF → PLA; JSR $E980 回程；否则 A=表 $E9C4[..]，Y=$1D+流高字节索引
// 读 2 字节→$2B:$2C，JSR $E980；$1A 负且两字节非零 → 换载 JSR $E86C 嵌套，
// 尾 JMP $E871。
const cmd_sprite_delta = {
  name: "cmd_sprite_delta",
  entryPhys: 0x1e90b,
  spans: [[0x1e90b, 0x1e980]],
  doc: "双表 $E9A7/$E9C4 索引读流→$2B:$2C JSR $E980；$FF 表项/$1A 负值分派嵌套或回程，尾续 $E871。",
};

// $E980：$29:$2A += $1E（16 位）。
const cmd_advance_stream = {
  name: "cmd_advance_stream",
  entryPhys: 0x1e980,
  spans: [[0x1e980, 0x1e98e]],
  doc: "流指针 $29:$2A += $1E 16 位加法 RTS。",
};

// $E98E：流 2 字节→$1C/$1E；$1D=表 $E9A7[$00BF,x=$1A]。
const cmd_load_row_metric = {
  name: "cmd_load_row_metric",
  entryPhys: 0x1e98e,
  spans: [[0x1e98e, 0x1e9a7]],
  doc: "流→$1C/$1E；$1D=$E9A7 表[$00BF,$1A]，RTS。",
};

// $E9E1：记录发射 A：流 4 字节→$2D..$30，$1E=Y，JSR $E980；$0B/$0C=0，
// 循环 $1C 次：流字节→$0201,x、$1D xor $1B→$0202,x、JSR $EA7B（已证）
// C=1 则 $04A7-=4；游标推进、DEC $1C BNE；尾 JMP $E871。
const cmd_emit_records_a = {
  name: "cmd_emit_records_a",
  entryPhys: 0x1e9e1,
  spans: [[0x1e9e1, 0x1ea2e]],
  doc: "流 4 字节头+循环 $1C 写 $0201/$0202 记录，JSR $EA7B 命中扣 $04A7，尾续 $E871。",
};

// $EA2E：记录发射 B：流 4 字节→$2D..$30，$1E=Y，JSR $E980，$0B/$0C=0 后
// 落穿 $EA4D（stage_sprite_records 已证，出 span 进其 shell）。
const cmd_emit_records_b = {
  name: "cmd_emit_records_b",
  entryPhys: 0x1ea2e,
  spans: [[0x1ea2e, 0x1ea4d]],
  doc: "流 4 字节头 JSR $E980 清 $0B/$0C，落穿 $EA4D 已证整形器。",
};

// $E893：cmd_fetch_dispatch 的 $E885/$E886 向量表中一项指向此处——空命令
// 早退尾（1 字节 RTS；两万帧约 11.2 万次）。$E885-$E892 为表数据在 span 外。
const cmd_null_rts_e893 = {
  name: "cmd_null_rts_e893",
  entryPhys: 0x1e893,
  spans: [[0x1e893, 0x1e894]],
  doc: "cmd_fetch_dispatch 向量表的空命令项早退尾：直接 RTS（两万帧约 11.2 万次）。",
};
// $EA78：JMP $E871——$EA6E 族（$0B/$0C 进位 + DEC $1C 倒计时环）归零后
// 落穿续接取令派发器的共享尾。
const cmd_fetch_trampoline_ea78 = {
  name: "cmd_fetch_trampoline_ea78",
  entryPhys: 0x1ea78,
  spans: [[0x1ea78, 0x1ea7b]],
  doc: "JMP $E871 续接取令派发器（$1C 倒计时环归零后落穿入口）。",
};

// —— 第二十八批（2026-12-02）：bank4 $B2BE/$B2BF NTSC 门 + $A274 CC 对 ——
const rts_b2be = {
  name: "rts_b2be",
  entryPhys: 0x132be,
  spans: [[0x132be, 0x132bf]],
  doc: "单字节 RTS——$B2BF 门族空支落点。",
};
// bank4 $B2BF：NTSC/制式门。$19←0；$2A≥0 → 出界 $B2D0（续跑置 $19=1 再判零）；
// $2A<0 → JSR $B260 重查：零→出界 $B2DC RTS，非零→出界 $B2D8（$29←$FF）。
const ntsc_gate_b2bf = {
  name: "ntsc_gate_b2bf",
  entryPhys: 0x132bf,
  spans: [[0x132bf, 0x132d0]],
  doc: "制式门：$19←0；$2A≥0 出界 $B2D0；负 JSR $B260 后零→$B2DC、非零→$B2D8（出口均透明出界由编译桩续跑）。",
};
// bank4 $A274/$A276：CLC RTS / SEC RTS 成对落点（上游 $A272 BEQ 直达 $A276，
// 不经本入口——span 覆盖两字节对仅为划界）。
const cc_pair_rts_a274 = {
  name: "cc_pair_rts_a274",
  entryPhys: 0x12274,
  spans: [[0x12274, 0x12278]],
  doc: "CLC RTS；span 另含 $A276 SEC RTS（$A272 BEQ 直落点，不经本入口）。",
};

// —— 第二十九批（2026-12-02）：$B2D0 制式门续段（上批三向出口闭合） ——
// bank4 $B2D0：$19←1，再查 $2A：零→$B2D8 置 $29=$FF 后 RTS；非零 RTS。
// 上游：已证 $B2BF 门 BPL 入、$B2CC/$B2CE 出口落 $B2D8/$B2DC（界内续跑）。
const ntsc_gate_tail_b2d0 = {
  name: "ntsc_gate_tail_b2d0",
  entryPhys: 0x132d0,
  spans: [[0x132d0, 0x132dd]],
  doc: "制式门续段：$19←1；$2A 零→$B2D8 $29←$FF；非零 RTS（$B2BF 门 $B2D0/$B2D8/$B2DC 出口全闭合）。",
};

module.exports = makeDomain("cmdstream",
  [cmd_far_tail, cmd_stream_start, cmd_fetch_dispatch, cmd_stream2_emit_a,
   cmd_stream3_emit_b, cmd_scaled_pair_emit, cmd_nested_stream, cmd_sprite_delta,
   cmd_advance_stream, cmd_load_row_metric, cmd_emit_records_a, cmd_emit_records_b,
   cmd_null_rts_e893, cmd_fetch_trampoline_ea78,
   rts_b2be, ntsc_gate_b2bf, cc_pair_rts_a274, ntsc_gate_tail_b2d0],
  {
    0x1e867: makeShell(()=>CS.gen[0x1e867], 0x1e867, cmd_far_tail.spans, "__idio_e867"),
    0x1e86c: makeShell(()=>CS.gen[0x1e86c], 0x1e86c, cmd_stream_start.spans, "__idio_e86c"),
    0x1e871: makeShell(()=>CS.gen[0x1e871], 0x1e871, cmd_fetch_dispatch.spans, "__idio_e871"),
    0x1e894: makeShell(()=>CS.gen[0x1e894], 0x1e894, cmd_stream2_emit_a.spans, "__idio_e894"),
    0x1e8a1: makeShell(()=>CS.gen[0x1e8a1], 0x1e8a1, cmd_stream3_emit_b.spans, "__idio_e8a1"),
    0x1e8c5: makeShell(()=>CS.gen[0x1e8c5], 0x1e8c5, cmd_scaled_pair_emit.spans, "__idio_e8c5"),
    0x1e8e0: makeShell(()=>CS.gen[0x1e8e0], 0x1e8e0, cmd_nested_stream.spans, "__idio_e8e0"),
    0x1e90b: makeShell(()=>CS.gen[0x1e90b], 0x1e90b, cmd_sprite_delta.spans, "__idio_e90b"),
    0x1e980: makeShell(()=>CS.gen[0x1e980], 0x1e980, cmd_advance_stream.spans, "__idio_e980"),
    0x1e98e: makeShell(()=>CS.gen[0x1e98e], 0x1e98e, cmd_load_row_metric.spans, "__idio_e98e"),
    0x1e9e1: makeShell(()=>CS.gen[0x1e9e1], 0x1e9e1, cmd_emit_records_a.spans, "__idio_e9e1"),
    0x1ea2e: makeShell(()=>CS.gen[0x1ea2e], 0x1ea2e, cmd_emit_records_b.spans, "__idio_ea2e"),
    0x1e893: makeShell(()=>CS.gen[0x1e893], 0x1e893, cmd_null_rts_e893.spans, "__idio_e893"),
    0x1ea78: makeShell(()=>CS.gen[0x1ea78], 0x1ea78, cmd_fetch_trampoline_ea78.spans, "__idio_ea78"),
    0x132be: makeShell(()=>CS.gen[0x132be], 0x132be, rts_b2be.spans, "__idio_b2be"),
    0x132bf: makeShell(()=>CS.gen[0x132bf], 0x132bf, ntsc_gate_b2bf.spans, "__idio_b2bf"),
    0x12274: makeShell(()=>CS.gen[0x12274], 0x12274, cc_pair_rts_a274.spans, "__idio_a274"),
    0x132d0: makeShell(()=>CS.gen[0x132d0], 0x132d0, ntsc_gate_tail_b2d0.spans, "__idio_b2d0"),
  });
const CS=module.exports;
