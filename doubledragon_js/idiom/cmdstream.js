"use strict";
/* idiom 域模块（G2 地道层）— cmdstream：精灵记录命令流解释器族（phys$1e867-
 * $1ea4d）。$04A7=剩余命令数，$29:$2A=命令流指针，处理器经 JMPI 远分派进入
 * （handler 向量表 $E885,x，JMPI 出 span 由派发续跑），handler 尾跳两条
 * 记录发射机 $E9E1/$EA2E 或汇入取指环 $E871。向量表 $E885 共 7 对
 * （$E893/$E894/$E8A1/$E8B3/$E8C5/$E8E0/$E90B）。数据缝隙=$1e885-$1e894（向量表本体）
 * 与 $1e9a7-$1e9e1（$E9A7/$E9C4 双查找表）。$1e8b3-$1e8c5 不是数据：为 op3 handler
 * 代码（向量表 $E885+$06=$E8B3 静态可证），语义=JSR $E98E 载行度量后 Y=旧游标+$1D
 * 定位读 1 字节→$1D，JSR $E980 前进，JMP $E9E1 批发射；全语料 heat-map fetch 恒 0
 * （记录带内从未执行），故不设例程壳，仅静态记录。
 * 六十一批起另含 bank7 $CD20-$CED6 CHR 流脚本解释器族（PPU 口取由+$CEE0 发列，
 * 与 attrstream 行/列发射机互为调用）。 */
const {makeShell, makeDomain}=require("./shell.js");

// $E867：far 命令调用公共回程尾：PLA→JSR $FF2D（far 桥弹 bank）→RTS。入口=JMP $E867@phys$
// 1E7D3（已证 collect_sort_entities 正文，全 PRG 唯一 JMP 站、JSR 0 站）。b213 全符。
const cmd_far_tail = {
  name: "cmd_far_tail",
  entryPhys: 0x1e867,
  spans: [[0x1e867, 0x1e86c]],
  doc: "命令 far 回程尾：PLA; JSR $FF2D 弹 bank; RTS。入口=JMP @phys$1E7D3（已证 collect_sort_entities "
      + "正文，唯一站）。b213 逐句对拍全符。",
};

// $E86C：命令流入口：$04A7==0 → RTS（派发续跑）；否则 Y=0 入取指环。
const cmd_stream_start = {
  name: "cmd_stream_start",
  entryPhys: 0x1e86c,
  spans: [[0x1e86c, 0x1e871]],
  doc: "流入口：$04A7 计数为零 RTS，否则 LDY #0 进取指环。",
};

// $E871：LDY #0 后取指 opcode=($29),X 间址 <<1 索引 $E885,x 向量对 → $2B:$2C，
// INY 后 JMPI 远间接入 handler（出 span）——handler 入口 Y=1 副作用（b191 注）。
const cmd_fetch_dispatch = {
  name: "cmd_fetch_dispatch",
  entryPhys: 0x1e871,
  spans: [[0x1e871, 0x1e885]],
  doc: "取指：LDY #0，op=($29),X 间址 *2 经 $E885 向量对得 handler，INY 后 JMPI 远分派（handler 见 Y=1）。b191 注寻址与 Y 副作用。",
};

// $E894：流 2 字节→$1C/$1D，尾 JMP $E9E1 批发射。
const cmd_stream2_emit_a = {
  name: "cmd_stream2_emit_a",
  entryPhys: 0x1e894,
  spans: [[0x1e894, 0x1e8a1]],
  doc: "流 2 字节→$1C/$1D（($29),Y 两取各 INY），尾 JMP $E9E1 记录发射 A（全字节确）。入口：库内无 JSR/JMP/"
      + "分支站；词向量候选 94 e8@phys$1e887 居无属主数据区（疑命令流地址对内联）——观察项。b223 全符。",
};

// $E8A1：流 3 字节→$1C/$2B/$2C，尾 JMP $EA2E。
const cmd_stream3_emit_b = {
  name: "cmd_stream3_emit_b",
  entryPhys: 0x1e8a1,
  spans: [[0x1e8a1, 0x1e8b3]],
  doc: "流 3 字节→$1C/$2B:$2C，JMP $EA2E 记录发射 B。",
};

// $E8C5：JSR $E98E（返回 A=旧游标）→ ASL/ADC $1D 得 A=旧游标+3×$1D；TAY 定位读流
// 2 字节→$2B:$2C；JSR $E980 前进；LDY #0；尾 JMP $EA2E。
const cmd_scaled_pair_emit = {
  name: "cmd_scaled_pair_emit",
  entryPhys: 0x1e8c5,
  spans: [[0x1e8c5, 0x1e8e0]],
  doc: "JSR $E98E 返回 A=PLA 弹回旧游标，A+=3×$1D 为流内偏移，TAY 后于该处读 2 字节→$2B:$2C；JSR $E980 后 LDY #0，JMP $EA2E。",
};

// $E8E0：($29),Y 流 2 字节→$2B:$2C（子流指针）；$1E=Y、JSR $E980（已证
// cmd_advance_stream）推进主游标（b208 补：旧注漏记此推进）；$29:$2A 现场
// PHA 保存后换载 ←$2B:$2C，JSR $E86C 嵌套消费子流；PLA×2 恢复（先 $2A 后
// $29），LDY #0，尾 JMP $E871 续主环。
const cmd_nested_stream = {
  name: "cmd_nested_stream",
  entryPhys: 0x1e8e0,
  spans: [[0x1e8e0, 0x1e90b]],
  doc: "流 2 字节→$2B:$2C、$1E=Y+JSR $E980 推进，换载 $29:$2A←$2B:$2C（栈保现场）JSR $E86C 嵌套消费子流，恢复+LDY#0 尾 JMP $E871 续环。",
};

// $E90B：精灵增量 handler：$1E=流字节 0 计数；$1D←表值
// A=$E9A7[$00BF[$044A[$1A]&$7F]]（三级表）；仅当 $00BF≥2 以同索引换查 $E9C4 复算
// A（<2 保持 $E9A7 值）；A=$FF → 弹回旧游标 JSR $E980 回程；否则 $1D=A<<1，
// PLA 复原旧游标后 Y=旧游标+$1D 读 2 字节→$2B:$2C，JSR $E980（$1E 前进）；
// $044A[$1A] bit7=1 且两字节非零 → 换载 JSR $E86C 嵌套，LDY #0；尾 JMP $E871。
const cmd_sprite_delta = {
  name: "cmd_sprite_delta",
  entryPhys: 0x1e90b,
  spans: [[0x1e90b, 0x1e980]],
  doc: "三级表 $044A/$00BF/$E9A7（$00BF≥2 换 $E9C4）取 2×表值为流内偏移读 2 字节→$2B:$2C，JSR $E980；表值 $FF 回程、$044A[$1A] 负值且指针非零嵌套消费，尾续 $E871。",
};

// $E980：$29:$2A += $1E（16 位）。
const cmd_advance_stream = {
  name: "cmd_advance_stream",
  entryPhys: 0x1e980,
  spans: [[0x1e980, 0x1e98e]],
  doc: "流指针 $29:$2A += $1E（8 位计数，进位传入高字节 ADC #$00）RTS。",
};

// $E98E：($29),Y 流 2 字节→$1C/$1E（INY 步进）；X=$1A、Y=$00BF,X、
// $1D=$E9A7,Y（双级表）；TYA/PHA…PLA 保的是 **A=旧 Y**——b208 勘：旧注
// 『保 Caller Y/流游标』证伪，Y 本身被 LDY $00BF,X 覆写为表值，调用方 Y
// 不存活（返回时 A=入口 Y、Y=表行号、$1C/$1E=流字段）。
const cmd_load_row_metric = {
  name: "cmd_load_row_metric",
  entryPhys: 0x1e98e,
  spans: [[0x1e98e, 0x1e9a7]],
  doc: "流→$1C/$1E；$1D=$E9A7[$00BF[$1A]]（$1A 经 X 绝对变址，无 $044A 级）；TYA/PHA…PLA 仅保 A=旧 Y，Y 被表查覆写不存活（b208 勘『保流游标』证伪）。",
};

// $E9E1：记录发射 A：流 4 字节→$2D..$30，$1E=Y，JSR $E980；$0B/$0C=0，
// 循环 $1C 次：流字节→$0201,x、$1D xor $1B→$0202,x、JSR $EA7B（已证）
// C=1 则 $04A7-=4；游标推进、DEC $1C BNE；尾 JMP $E871。
const cmd_emit_records_a = {
  name: "cmd_emit_records_a",
  entryPhys: 0x1e9e1,
  spans: [[0x1e9e1, 0x1ea2e]],
  doc: "流 4 字节头（($29),Y 递增间址读→$2D..$30，b207 寻址复核）+循环 $1C 写 $0201/$0202 记录（$0202,X=$1D⊕$1B 校验）；JSR $EA7B C 清才扣 $04A7 共 #$04（归零即出环，C 置跳过扣减，b204 实化「命中扣」旧注）；尾续 $E871。",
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
// $EA78：JMP 已证 $E871（cmd_fetch_dispatch）——取令环共享退出口。双入口（b212 亲验）：
// ① $EA74 DEC $1C 归零→BNE $EA4D 不取→落穿（旧注成立）；② $EA6C BEQ $EA78（$04A7-4 归零）。
// JMP $E871 全 PRG 共 5 站（$E908/$E976/$E97D/$EA2B/本 $EA78）。
const cmd_fetch_trampoline_ea78 = {
  name: "cmd_fetch_trampoline_ea78",
  entryPhys: 0x1ea78,
  spans: [[0x1ea78, 0x1ea7b]],
  doc: "JMP 已证 $E871（cmd_fetch_dispatch）续取令环。双入口：$1C 倒计时归零 BNE 不取落穿（旧注"
      + "成立）+ $EA6C BEQ（$04A7=#$04）。b212 全符，补 BEQ 二入口与 JMP $E871 全站表。",
};

// —— 第二十八批（2026-12-02）：bank4 $B2BE/$B2BF NTSC 门 + $A274 CC 对 ——
const rts_b2be = {
  name: "rts_b2be",
  entryPhys: 0x132be,
  spans: [[0x132be, 0x132bf]],
  doc: "单字节 RTS——$B2BF 门族空支落点（$132BE=RTS 字节确）。入口=BEQ@$B2B6 唯一站——JSR $B2BF 门体返回后 "
      + "$19 判零取支（f0 06 确，∈已证 pair_diff_triplet_b272 正文）。b219 全符。",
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
  doc: "CLC RTS；span 另含 $A276 SEC RTS。入口=已证 slot_sign_pack_a22d 正文 $A272 BEQ 未取落穿（BEQ "
      + "取支直落 $A276 不经本入口，字节 f0 02 确）；全 PRG 分支/JSR/JMP 复扫仅此一进——$A276 另有 "
      + "bank3 phys$0c154 处 76 A2 字节对向量候选（机层观察项）。b216 全符。",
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


// —— 第六十一批（2026-12-03）：bank7 $CD20-$CED6 CHR 流脚本解释器族 ——
// $CD20：脚本执行入口。A→$19；读 $BFFF PHA 存档；jsr $FCD0 park、$FEB8 关显示；
// $E9&#$FB→$2000、$2001=0；A=$19 jsr $C997(未证外部透明)；Y=9 取 ($29),Y 首命令（b207 寻址复核）
// cmp #$06：≥6 → X=A 与 $0498/$0499 交换(PHA 原值、X 与 X+2 写入、jsr $FEFD、PLA 还原)
// →jmp $CD69；<6 → jsr $FF2D(far 桥早退)。$CD69：($29),Y 步进取 +4..+8 → $048F/$049C-$049F（b207 寻址复核）。
// (+0,+1) 装入流指针 $29:$2A；$2C=#$20、$2B=0、$19=0；jsr $CDC6 派发至尽；jsr $FEC4；
// PLA；jsr $FF2D；jsr $FEFD；$0640=#$FF；$063F=#$80；$FCD0 park；$E8|=#$18；$05B1=#$80；RTS。
// 入口=已证宿主 JSR@$C0AB(boot_scroll_init span，五带 0 观测静态站点)、JSR@$EF42(park_loop 实测
// 每带 1×)、JSR@$F1EB(attract_anim_driver)+未证宿主 JSR@$FB1D(实测 2/9×)。
const cmd_script_exec_cd20 = {
  name: "cmd_script_exec_cd20",
  entryPhys: 0x1cd20,
  spans: [[0x1cd20, 0x1cdc6]],
  doc: "CHR 流脚本执行入口：$19=A+存 $BFFF+park/关显示+MMC3 视口预置+jsr $C997(透明)；头命令≥6 走 $0498/$0499 精灵槽交换支，<6 far 桥早退；$CD69 头字段→$048F/$049C-$049F、指针装 $29:$2A 后 jsr $CDC6 派发，尾 $FEC4/$FF2D/$FEFD+$0640=#$FF/$063F=#$80/park/$E8|=#$18/$05B1=#$80+RTS。入口=已证宿主 JSR@$C0AB/@$EF42(每带 1×)/@$F1EB+未证 @$FB1D(实测)。",
};
// $CDC6：派发环。jsr $CEAF 取由→$1A；0 则再取一次(填充跳过)仍 0→RTS(流尽)；
// ($1A&$F0)==$20 → $2C=$1A、jsr $CEAF→$2B、jsr $CE9D、jmp 环；否则 X=5、
// ($1A&$C0) lsr A×5→X=2/4，$CE28,X 指针对→$2D:$2E、jmpi 间接(span 内 $CE30/$CE41/
// $CE55/$CE75)。handler：$CE30 X=$1A ×{jsr $CEAF;jsr $CEE0}递减→$CE9D→jmp 环；
// $CE41 X=$1A&#$3F 先 jsr $CEAF 预读，×{取,发列}递减→$CE9D→jmp 环；
// $CE55 $1C=$1A&#$3F、jsr $CEAF→$1B、jsr $CEAF 后落穿已证 attr_fill_row_loop_ce63；
// $CE75 $1C=$1A&#$3F、$1B=jsr $CEAF、$1D=$19/$19=$1D(自存档冗余对)、行环 ×{jsr $CEAF;
// jsr $CEE0}×$1C、dec $1B bne 重装 $19 再环→$CE9D→jmp 环；通用子流 $CDEA：保 $29/$2A、
// $1A 双字节为新 $29:$2A、保 $19 清零、递归 jsr $CDC6、还原三样、jsr $CE9D、jmp 环。
// 入口=带内 jsr $CDA0(cmd_script_exec)+处理尾 JMP $CDC6×4+递归；中段入口 $CDD5/$CE12/
// $CDEA/$CE30/$CE41/$CE55/$CE75(jmpi/落穿)。五带实测：$CDCB→$CE12 74-340×、
// $CE25→$CE30/$CE41/$CE55/$CE75 = 37-175/32-131/4-33/1×。span 三段：$CE28-$CE2F 为指针表
// (STATIC-DATA TC28)，$CE63-$CE74 属已证 attr_fill_row_loop_ce63。
const cmd_script_dispatch_cdc6 = {
  name: "cmd_script_dispatch_cdc6",
  entryPhys: 0x1cdc6,
  spans: [[0x1cdc6, 0x1ce28], [0x1ce30, 0x1ce63], [0x1ce75, 0x1ce9d]],
  doc: "派发环：$CEAF 取由($1A)，双取皆零 RTS；$20 系→地址高位 $2C/$2B；否则 ($1A&$C0)>>5 经 TC28 jmpi 四 handler(发射 $CEE0 列×计数/落穿已证 $CE63 行环/$CE75 双环自存档/$CDEA 递归子流)，各尾 jsr $CE9D+jmp 环。五带 jmpi 四路全实测。",
};
// $CE9D：流指针推进：$29+=$19(进位→$2A)、$19=0、RTS。入口=带内 jsr×6(各处理尾)+
// 已证 attr_fill_row_loop_ce63 span 内站点。
const cmd_ptr_advance_ce9d = {
  name: "cmd_ptr_advance_ce9d",
  entryPhys: 0x1ce9d,
  spans: [[0x1ce9d, 0x1ceaf]],
  doc: "$29+=$19(进位入 $2A)、$19=0、RTS。入口=带内 jsr×6+已证 $CE63 行环站点。",
};
// $CEAF：流取由。$2A≥$80 → $CED7 CPU 窗口直读(出 span，五带 0 观测)；否则
// $2D:$2E=$29:$2A+$19、$2E/$2D 写 $2006、lda $2007 双读(PPU 读缓冲语义)→$1A、
// inc $19、RTS(中段 $CEB5 恒达)。CHR 经 PPU 口读取=本流核心手法。
// 入口=带内 jsr×8；热 $CDC6→$CEAF 76-360×/带、$CE46→$CEAF 309-1124×/带。
const cmd_ppu_fetch_ceaf = {
  name: "cmd_ppu_fetch_ceaf",
  entryPhys: 0x1ceaf,
  spans: [[0x1ceaf, 0x1ced7]],
  doc: "取由：$2A≥$80 走 $CED7 CPU 直读(出 span，五带 0 观测)；否则 $2D:$2E=$29:$2A+$19 经 $2006 写址、$2007 双读→$1A、inc $19、RTS。CHR 流经 PPU 口读取。入口=带内 jsr×8，热实测数百×/带。",
};

// —— 第一百批（2026-12-04）：取由 CPU 直读支(ev3 分支站转正) ——
const cmd_stream_read_direct_ced7 = {
  name: "cmd_stream_read_direct_ced7",
  entryPhys: 0x1ced7,
  spans: [[0x1ced7, 0x1cee0]],
  doc: "取由 CPU 直读支：A=($29),Y @Y=$19（b207 寻址复核）、$1a=A、inc $19、RTS(不接 $2007 PPU 口，" +
       "流源在 CPU 地址空间)。入口=已证 cmd_ppu_fetch_ceaf doc 预告支路 beq 站 " +
       "$CEB3(bcs，cmp #80)。cold(五带零观测)。",
};
module.exports = makeDomain("cmdstream",
  [cmd_far_tail, cmd_stream_start, cmd_fetch_dispatch, cmd_stream2_emit_a,
   cmd_stream3_emit_b, cmd_scaled_pair_emit, cmd_nested_stream, cmd_sprite_delta,
   cmd_advance_stream, cmd_load_row_metric, cmd_emit_records_a, cmd_emit_records_b,
   cmd_null_rts_e893, cmd_fetch_trampoline_ea78,
   rts_b2be, ntsc_gate_b2bf, cc_pair_rts_a274, ntsc_gate_tail_b2d0,
   cmd_script_exec_cd20, cmd_script_dispatch_cdc6, cmd_ptr_advance_ce9d, cmd_ppu_fetch_ceaf, cmd_stream_read_direct_ced7],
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
    0x1cd20: makeShell(()=>CS.gen[0x1cd20], 0x1cd20, cmd_script_exec_cd20.spans, "__idio_cd20"),
    0x1cdc6: makeShell(()=>CS.gen[0x1cdc6], 0x1cdc6, cmd_script_dispatch_cdc6.spans, "__idio_cdc6"),
    0x1ce9d: makeShell(()=>CS.gen[0x1ce9d], 0x1ce9d, cmd_ptr_advance_ce9d.spans, "__idio_ce9d"),
    0x1ceaf: makeShell(()=>CS.gen[0x1ceaf], 0x1ceaf, cmd_ppu_fetch_ceaf.spans, "__idio_ceaf"),
    0x1ced7: makeShell(()=>CS.gen[0x1ced7], 0x1ced7, cmd_stream_read_direct_ced7.spans, "__idio_ced7"),
  });
const CS=module.exports;
