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
  doc: "状态 $11 中继：guard($43,x bmi)→JSR 已证 $A026；A=#$11 JSR state_transition_a370（『未证』字样刷新，装流+换态注记维持）RTS。入口=TBL-$80CA idx46 表对 @phys$8126 字确；四带 0 观测=状态码门控（证据式）。体逐字节合。b259 全符。",
};
const state12_relay_8d0e = {
  name: "state12_relay_8d0e", entryPhys: 0x08d0e, spans: [[0x08d0e, 0x08d1b]],
  doc: "状态 $12 中继：同族 guard(BMI 负腿跳 JSR)→已证 $A026；A=#$12 JSR 已证 state_transition_a370"
      + "(旧注『未证 $A370』过时——『未证』过时 pattern 第六例)。入口=TBL idx47(0E 8D@phys$8128 字确)"
      + "+静态 JMP@$8ED5+已证 $80AD 实测 26×。体逐字节合(尾 RTS@$8D1A)。b240 勘。",
};
const state15_init_8d91 = {
  name: "state15_init_8d91", entryPhys: 0x08d91, spans: [[0x08d91, 0x08dbb]],
  doc: "槽状态 $15 初始化：X=$19；$43,x BMI→直落尾（置位/清零段仅非负侧）：$43,x|=#$80、$0316,x/$5C,x/$55,x=#0、"
      + "LDA #$4D JSR $C006(→已证 $FC20)；$bf,x==$0C→$63,x^=#$80（翻转朝向/贴图位）；尾 A=#$15 JSR 已证 "
      + "state_transition_a370——勘：旧注『未证 $A370』过时，应具名。入口=TBL idx51 表对（91 8d，b226 字节确）"
      + "＋已证 $80AD 实测 1758/565×。b226 勘。",
};
const state16_relay_flip_8dc2 = {
  name: "state16_relay_flip_8dc2", entryPhys: 0x08dc2, spans: [[0x08dc2, 0x08de3]],
  doc: "连体：状态 $16 中继（guard→JSR 已证 $A026→A=#$16 JSR 已证 state_transition_a370($A370)，"
      + "idx52=C2 8D@phys$8132 字确）落穿门——$C7,X&$7F==$04 且 $55,X==0 时 $0063,X^=$80；"
      + "RTS@$8DE2。——勘：旧注『JSR 未证 $A370』过时(同 pattern)。入口=TBL idx52 表对 raw。体逐字节合。b244 勘。",
};
const state19_stream_8dee = {
  name: "state19_stream_8dee", entryPhys: 0x08dee, spans: [[0x08dee, 0x08e14]],
  doc: "状态 $19 流驱动帧体：guard→JSR 已证 $A026、$C7,X=#$19、$C006 #$4D（bmi 跳至计时段）；每帧 inc $55,X，达 8→$43,X=#$13 换态；尾 JSR 已证 $9DE5/$9E38/$9DFD RTS。入口=TBL idx53+已证 $80AD 实测 144×（真入口，勘正 da65 锚 $8DF9）。",
};
const state17_relay_8e14 = {
  name: "state17_relay_8e14", entryPhys: 0x08e14, spans: [[0x08e14, 0x08e21]],
  doc: "状态 $17 中继(idx54=14 8E@phys$8138 字确)：同族 guard→JSR 已证 $A026→A=#$17 JSR 已证 "
      + "state_transition_a370($A370) RTS@$8E20。——勘：旧注『JSR 未证 $A370』过时(已证 pattern 第十一例)。"
      + "入口=TBL idx54 表对 raw(证据式)。体逐字节合。b247 勘。",
};
const state18_gate_8e32 = {
  name: "state18_gate_8e32", entryPhys: 0x08e32, spans: [[0x08e32, 0x08e45]],
  doc: "状态 $18 门控帧体：guard→JSR 已证 $A026→A=#$18 JSR 未证 $A370；JSR 已证 $9E38/$9DFD RTS。入口=TBL idx55 表对 raw（真入口，勘正 da65 锚 $8E39）。",
};
const knockback_state19_8e4c = {
  name: "knockback_state19_8e4c", entryPhys: 0x08e4c, spans: [[0x08e4c, 0x08e68]],
  doc: "击倒装载：守卫 $43,x BMI@$8E4E→尾；JSR 已证 slot_reset_deactivate_a026；$0325,X=#$07、$0316,X=#$03、"
      + "$4A,X|=$80；尾 A=#$19 JMP 已证 triple_jsr_9fbf（三连 JSR 尾）。入口=TBL idx56 表对 4c 8e@phys$813A "
      + "字确+已证 $80AD 实测 79/86×。体逐字节合。b232 全符。",
};
const state1a_relay_snd_8e6d = {
  name: "state1a_relay_snd_8e6d", entryPhys: 0x08e6d, spans: [[0x08e6d, 0x08e7f]],
  doc: "状态 $1A 中继带音(idx57=6D 8E@phys$813C 字确)：guard→JSR 已证 $A026→JSR 已证 "
      + "far_jump_bank5_c006($C006) 参 #$1C→A=#$1A JSR 已证 state_transition_a370($A370) RTS@$8E7E。"
      + "——勘：旧注『JSR 未证 $A370』过时(已证 pattern 第九例)。入口=TBL idx57 表对 raw。体逐字节合。b245 勘。",
};
const state18_drain_8e90 = {
  name: "state18_drain_8e90", entryPhys: 0x08e90, spans: [[0x08e90, 0x08ed5]],
  doc: "状态 $18 计时耗散体：guard→JSR 已证 $A026；装载 $C7,X=#$18、$55,X=#8、$0316,X=#4、$4A,X|=$80、$032D,X=0、$0325,X=#5、$C006 #$1E；bmi 跳至计时段：dec $55,X 归零→$032D,X=$80、$43,X=#$13 换态、$0325,X=#1；尾 JSR 已证 $9DE5/$9E38/$9DFD RTS。入口=TBL idx58+已证 $80AD 实测 8×（真入口，勘正 da65 锚 $8E97）。",
};
const jmp_state12_8ed5 = {
  name: "jmp_state12_8ed5", entryPhys: 0x08ed5, spans: [[0x08ed5, 0x08ed8]],
  doc: "单跳中继：JMP $8D0E(状态 $12 体复用槽，state12_relay_8d0e)。入口=TBL idx59=D5 8E@phys$8140 "
      + "字确+$80AE 派发槽实测 26/78×(偶址更正，b238 错位 pattern 第五例：$80AD 系奇址假阳性)。"
      + "体 3 字节合。b244 全符。",
};
const state1b_relay_flip_8ed8 = {
  name: "state1b_relay_flip_8ed8", entryPhys: 0x08ed8, spans: [[0x08ed8, 0x08efe]],
  doc: "连体：状态 $1B 中继(guard BMI 跳过；JSR 已证 $A026→A=#$1B JSR 已证 state_transition_a370($A370))"
      + "落穿门——$C7,X&$7F==$02 且 $55,X==$02 时 $0063,X^=$80；JSR 已证 $9DE5 RTS。入口=TBL idx60 表对 "
      + "d8 8e@phys$8142 字确——勘：『JSR 未证 $A370』过时，state_transition_a370 已证(『未证』过时 pattern "
      + "第四例)。b237 勘。",
};
const stream_pair_select_8f05 = {
  name: "stream_pair_select_8f05", entryPhys: 0x08f05, spans: [[0x08f05, 0x08f2b]],
  doc: "按 $bf,X 选流对：$43,x BMI guard→JSR 已证 $A026；Y=$bf,X<<1，$29:$2A←[$8F27,Y]/[$8F28,Y]、"
      + "$2B:$2C←[$8F35,Y]/[$8F36,Y]（stride-2 表基与原语尾代码字节重叠 trick，实测唯一取用槽 $bf,X=2→Y=4，"
      + "见 VEC-8F2B）；JSR 已证 $9F98/$9DE5 RTS。体逐字节合。入口=TBL idx61 表对 05 8f@phys$8144 字确+"
      + "已证 $80AD 实测 127×；全库无 JSR/JMP 静态站。b229 全符。",
};
const rts_tail_9f49 = {
  name: "rts_tail_9f49", entryPhys: 0x09f49, spans: [[0x09f49, 0x09f4a]],
  doc: "已证 coord_offset_add_9f30 尾 RTS 残账块（$9F49=RTS 字节确；父员正文三字段 += $2F/$30/借位本批首 "
      + "字节确）。入口=已证 $9F30 落穿——父体无分支且 JSR 站恰 2（$9ECB/$9ED2）必落穿，实测 433/1625× "
      + "计数留观察口径。b217 全符。",
};
const rts_tail_9f63 = {
  name: "rts_tail_9f63", entryPhys: 0x09f63, spans: [[0x09f63, 0x09f64]],
  doc: "已证 coord_offset_add_alt_9f4a 尾 RTS 残账块（$9F63=RTS 确；父员正文三字段 $0089/$0092/$009B "
      + "+=$2B/$2C/借位 本批首字节确）。入口=已证 $9F4A 体落穿——父体无分支且 JSR 站恰 2（$9ECE/$9EE3="
      + "xf_pair_ab/bc 第二腿，与 b216 组合表闭合）；实测计数留观察。b220 全符。",
};
const rts_tail_9f7d = {
  name: "rts_tail_9f7d", entryPhys: 0x09f7d, spans: [[0x09f7d, 0x09f7e]],
  doc: "已证 coord 减法例程（$9F64 体）尾 RTS 残账块——b223 字节确：$9F64 体三段 $00A4/$0077/$0080 各减 "
      + "$2F/$30/#$00，STA 收尾无分支必落穿本 RTS。入口=已证前驱落穿实测 718×。b223 全符。",
};
const rts_tail_9f97 = {
  name: "rts_tail_9f97", entryPhys: 0x09f97, spans: [[0x09f97, 0x09f98]],
  doc: "已证 coord_offset_sub_alt_9f7e 尾 RTS 残账块（$9F97=RTS 单指令；前驱正文 $9F7E-$9F96 三段 "
      + "$0089/$0092/$009B 借位连减以 STA 收尾、无分支必落穿——b221 字节确）。入口=已证前驱落穿实测 1587×。"
      + "$9F98=slot_stream_countdown_9f98 入口（本员半开 span [9f97,9f98) 不含）。b221 全符。",
};
const rts_tail_9fbe = {
  name: "rts_tail_9fbe", entryPhys: 0x09fbe, spans: [[0x09fbe, 0x09fbf]],
  doc: "RTS 残账块。入口两条——b224 勘：旧注『$9F98/$9FB6 落穿』措辞不实，实为 ①BPL@$9F9A 取支落点（∈"
      + "slot_stream_countdown_9f98，DEC $55,x 非负之常态回返，b222 勘立）实测 2468×；②已证 "
      + "stream_tail_timer_9fb6 体尾 INC $5C,X@$9FBC 落穿实测 711×。b224 勘。",
};


/* b71 扩窗：bank5 log$A000-$BFFF(phys$0a000-) 状态机服务 helper 群——
 * $A370 换态器（TBL-$A390 64 项 4 字节：流程序基→$29:$2A+计时表→$2B:$2C，
 * 48 静态 JSR 站点含本域 b70 span 12 处+已证 $9FBF，实测 8d91→a370 1588×）；
 * $A2A9 距离清扫三段（init→已证 $A2AB gate→body，$80A9 已证派发前缀 JSR
 * 实测 4673/4931×）；$A289=$A22B(b77 已证 partner_load_a22b)尾 RTS+TBL-$A28A 索引表(读点 lda
 * $a28a,Y@$a237 宿主 b77 已证)。TBL-$A390 state $11-$1B 流程序基址=b70 划账
 * REC-8CD7/8D07/8DBB/8DE3/8E21/8E45/8E68/8E7F/8EFE 岛——b70『记录岛』语义
 * 自此坐实为状态流程序。*/
const rts_tail_a289 = {
  name: "rts_tail_a289", entryPhys: 0x0a289, spans: [[0x0a289, 0x0a28a]],
  doc: "已证 partner_load_a22b(b77)早退尾 RTS(与其 span [A22B,A289) 邻接共享尾先例)。入口=宿主体内 bpl 早退目标 "
      + "$a22e 实测 18+10×/long+fzl(b77 predprobe，实测全走该早退支)、beq 表值==0 门目标 $a23a 双带 "
      + "0 观测=冷。字节 60 合。b241 全符。",
};
const dist_sweep_init_a2a9 = {
  name: "dist_sweep_init_a2a9", entryPhys: 0x0a2a9, spans: [[0x0a2a9, 0x0a2ab]],
  doc: "槽距离清扫起点：X=#$04 落穿已证 $A2AB 空槽门（LDX #$04 字节确）。入口=JSR 恰 1 站 $80A9（已证 "
      + "slot_scan_8058 派发前缀 span 内，与旧注 $8058-$80AD 口径一致）+双带实测 4673/4931×。b220 全符。",
};
const dist_sweep_body_a2af = {
  name: "dist_sweep_body_a2af", entryPhys: 0x0a2af, spans: [[0x0a2af, 0x0a310]],
  doc: "槽距离清扫体(X=4..6)：$4A,X bit5 置→BNE 跳 $A310 INX 尾（AND #$20 确）；$2B:$2C=($92,X+$AD,X),"
      + "($9B,X+$B6,X) 确；两组减法——组1 ($D0,$D1) 对 ($77,X,$80,X)、组2 ($D2,$D3) 对 ($2B,$2C)，各正负双向。"
      + "b221 勘：旧注『任一方向借位/正差成立即 JSR $A319』方向不实——四次减法一律仅无借位（正差）入 $A319"
      + "(距离≥$60→$3C,X=0 停用)，借位/为零路均不入；反向腿组1 经 DEC $2A 调整、组2 仅 BEQ/BCC 门无修正。"
      + "尾 INX 至 7：BCS@$A318 RTS，否则 JMP $A2AB 回环（e8/e0 07/b0 03/4c ab a2 确）。入口=已证 $A2AB "
      + "门放行实测 60/88×(链顶 $80A9 实测 4673×，b220 证)。b221 勘。",
};
const dist60_clear_a319 = {
  name: "dist60_clear_a319", entryPhys: 0x0a319, spans: [[0x0a319, 0x0a329]],
  doc: "距离阈值清除：$29:$2A-#$0060 非负(距离≥$60，BCC 负腿跳)→$3C,X=0 停用槽；RTS。入口=本批 $A2AF 体内 "
      + "4 处静态 JSR($a2d1/$a2e7/$a2f9/$a30d xrefs 字确，四带 0 观测=距离条件门控)。体逐字节合。b241 全符。",
};
const obj_gate_cond_a329 = {
  name: "obj_gate_cond_a329", entryPhys: 0x0a329, spans: [[0x0a329, 0x0a338]],
  doc: "对象门条件调用：$044A,X bit7 清或 &7F≥4 → RTS；否则 JSR 已证 partner_load_a22b(b77，双带实测 28+10× 全走 $a22e 早退支)。入口=bank4 $86C4-$8750 五处静态 JSR(宿主=b74 已证 anim7/8/9 族 handler)+双带实测 $86C4 系 10/8× 直入。",
};
const slot_param_call_a338 = {
  name: "slot_param_call_a338", entryPhys: 0x0a338, spans: [[0x0a338, 0x0a34c]],
  doc: "带参槽调用：Y→$1B、A→$1C；LDA $19 PHA；LDA $1C JSR 已证 bcd6_add_packed_bdfb($BDFB)——旧注『未证"
      + "$BDFB』过时(b238 收编，第七例)；PLA→$19(callee 改槽后以 $1C 还原)；Y=$1C X=$19 RTS。"
      + "入口=bank5 五处静态 JSR($9370/$93B3/$943B/$94BF/$9539 xrefs 字确，宿主未证注记)+实测 9370→a338 1×。"
      + "体逐字节合(RTS@$A34B)。b240 勘。",
};
const slot_rec_copy_pair_a34c = {
  name: "slot_rec_copy_pair_a34c", entryPhys: 0x0a34c, spans: [[0x0a34c, 0x0a359]],
  doc: "槽动画记录双拷贝：lda $0359,x→sta $0359,y；lda $0361,x→sta $0361,y；RTS。"
      + "入口=静态 JSR 恰 12 站(xrefs 字确：$84E8/$8F9F/$904F/$92E2/$93D8/$9458/$94DE/$956A/$95E8/"
      + "$9683/$990E/$A24D，含本域 $a24d 未证宿主)。体逐字节合。b245 全符。",
};
const slot_diff_bump_a359 = {
  name: "slot_diff_bump_a359", entryPhys: 0x0a359, spans: [[0x0a359, 0x0a370]],
  doc: "槽计数差推进：$92,X−$0092,Y==0(BEQ)→$A36F RTS；否则 INC×2(+2，INC 不改 C) BCC 无进位→RTS；"
      + "进位则 DEC×4(−4 补偿回卷)续落 $A36F RTS。入口=bank4/bank5 三站静态 JSR "
      + "($91EB/$9B92/$9D8E，xrefs 恰 3 站，宿主未证注记)。体逐字节合。b244 全符。",
};
const state_transition_a370 = {
  name: "state_transition_a370", entryPhys: 0x0a370, spans: [[0x0a370, 0x0a390]],
  doc: "状态机换态器：A<<2=Y；$29:$2A←TBL@$A390[Y]（状态流程序基址）、$2B:$2C←TBL[Y+2]（计时表）；JSR 已证 "
      + "$9F98/$9DE5；LDX $19 RTS(含尾 $A38F)。入口=52 处静态 JSR（b218 全库扫描勘：旧注 48 低计；旧注"
      + "列举 $8D03/$8D17/$8DB7/$8DCB/$8E1D/$8E3B/$8E7B/$8EE1 八站复扫全确，其『b70 span 内 12 处』口径"
      + "不可复现——$8C00-$8FFF 区间实 14 站）+已证 $9FBF 三连实测 86/80×+$8D91→$A370 实测 1588/501×；"
      + "TBL 11 四字节目字节确（流/计时双向量落 bank2 $827A-$8B1F 区间，state $11-$1B 流程序与 b70 REC "
      + "岛闭环留观察口径）。b218 勘。",
};

const init18_snd_timer_8d24 = {
  name: "init18_snd_timer_8d24", entryPhys: 0x08d24, spans: [[0x08d24, 0x08d49]],
  doc: "TBL-$80CA idx48 handler：LDA $43,x，负→跳共同尾(不调 $A026)。b207 勘正："
      + "旧注『非法前导 4 条 NOP #$B5／SRE（$30),Y／ORA（$20,X）／ROL $a0 随例程保留』全证伪"
      + "——span 起首即 LDA $43,x 无任何前导指令，$8D1B-$8D23 属紧邻 REC 岛数据"
      + "(kil/nop 乱码形)不在本例程 span，SRE/ORA/ROL 在本 span 一个都不存在。"
      + "非负支 JSR 已证 $A026+LDA #$00→$0316,x、#$18→$c7,x、LDA #$4D JSR $C006"
      + "(b70 勘正=bank14 跳板→已证 $FC20)；共同尾 INC $55,x，读回 CMP #$06，"
      + "<6 跳过，≥6 则 LDA #$00→$43,x 卸任；JSR 已证 $9DE5、RTS。入口=TBL idx48 表对 raw"
      + "(状态码门控，沿 b70 惯例)。岛 REC-8D1B(state $12 prog$8d1f/rec$8d1b)紧邻其前。",
};
const state13_flip_8d49 = {
  name: "state13_flip_8d49", entryPhys: 0x08d49, spans: [[0x08d49, 0x08d77]],
  doc: "TBL-$80CA idx49 handler(当年编译覆盖缺口崩点 $8D49 正主)：$43,x 非负支 JSR 已证"
      + " $A026+清 $0316,x+$bf,x==$0C 则 $63,x^=$80；共同尾 LDA #$13 JSR 已证 $A370"
      + "(state $13 流程序=REC-8D77 岛)；$5c,x==$04∧$55,x==0 再翻 $63,x；RTS。"
      + "入口=TBL idx49 表对 raw。",
};
const state14_gate_8d80 = {
  name: "state14_gate_8d80", entryPhys: 0x08d80, spans: [[0x08d80, 0x08d8d]],
  doc: "TBL-$80CA idx50 handler：LDA $43,x，BMI→$8D87(负不调 $A026)——b207 勘：旧注"
      + "『负→跳 ROL $a0』系乱码误注，span 内无 ROL；LDA #$14 JSR 已证 $A370"
      + "(state $14 记录基复用 REC-8D77 岛、流程序=REC-8D8D 4B 岛)；RTS。"
      + "入口=TBL idx50 表对 raw。",
};

const anim7_timer_86b2 = {
  name: "anim7_timer_86b2", entryPhys: 0x086b2, spans: [[0x086b2, 0x086d7]],
  doc: "TBL-$80CA idx20 handler(表对 b2 86@phys$80F2 字确；anim 姿态 $07 计时卸任)：$43,x 非负支 JSR 已证 "
      + "$A026+清 $0316,x+$55,x=0+$c7,x=#$07+JSR 已证 $A329(对象门——本批闭环其 b71 宿主注记)；共同尾 "
      + "inc $55,x 满 #$06 则 $43,x=0、JSR 已证 $9DE5、RTS。入口=已证派发器 $80AD 实测直入 60×/long。"
      + "体合。b234 全符。",
};
const anim8_timer_86d7 = {
  name: "anim8_timer_86d7", entryPhys: 0x086d7, spans: [[0x086d7, 0x086fa]],
  doc: "TBL-$80CA idx21 handler(表对 d7 86@phys$80F4 字确)：同族姿态 #$08 版(不重置 $55,x——与 b233 "
      + "anim7_relay18 对照差异为真)；$43,x 非负支 JSR 已证 $A026+清 $0316,x+$c7,x=#$08+JSR 已证 $A329；"
      + "inc $55,x 满 $06 卸任。入口=$80AD 实测 48×/long+TBL idx21。体合。b234 全符。",
};
const anim7_relay18_86fa = {
  name: "anim7_relay18_86fa", entryPhys: 0x086fa, spans: [[0x086fa, 0x0871d]],
  doc: "TBL-$80CA idx22 handler（表对 fa 86@phys$80F6 字确）：姿态 #$07 到点换态版——守卫 BMI 跳尾；JSR 已证 "
      + "$A026+$0316,x=0+$c7,x=#$07+JSR 已证 $A329；尾 INC $55,x 满 #$06 → $43,x=#$18（换态续接 state $18 族，"
      + "非 anim7_timer 的清零）+JSR 已证 $9DE5；勘：『余同 anim7_timer』失准——本员不清零 $55,x（接力和计数，"
      + "relay 语义所在），anim7_timer 装载腿有 $55,x=0。入口=$80AD 实测 17+1×/long+TBL idx22。b233 勘。",
};
const anim8_relay18_871d = {
  name: "anim8_relay18_871d", entryPhys: 0x0871d, spans: [[0x0871d, 0x08740]],
  doc: "TBL-$80CA idx23 handler（表对 1d 87@phys$80F8 字确）：86fa 同构姿态 #$08 版——守卫 BMI 跳尾、JSR 已证 "
      + "$A026+$0316,x=0+$c7,x=#$08+JSR 已证 $A329、尾 INC $55,x 满 #$06→$43,x=#$18 换态+JSR 已证 $9DE5；不清零 "
      + "$55,x（同 86fa relay 语义）。入口=$80AD 实测 24×/long+TBL idx23。体逐字节合。b233 全符。",
};
const anim9_hold_8740 = {
  name: "anim9_hold_8740", entryPhys: 0x08740, spans: [[0x08740, 0x0876b]],
  doc: "TBL-$80CA idx24（表对 40 87@phys$80FA 字确）handler(anim 姿态 $09 保持倒计时)：$43,x BMI 直落共同尾；"
      + "非负支 JSR 已证 $A026+清 $0316,x+$c7,x=#$09+JSR 已证 obj_gate_cond_a329；$55,x=#$12 后 X<$02 改写 "
      + "#$0A（先写后覆非二选一）；共同尾 dec $55,x 归零→$43,x=0、JSR 已证 $9DE5、RTS。体逐字节合。——勘："
      + "『$A329 四静态站点』数误，xrefs 恰 5 站（$86C4/$86E7/$870A/$872D/$8750）全落已证 span，销账结论不变。"
      + "入口=已证 $80AD 实测 77+1×/long。b229 勘。",
};

/* b75 扩窗：bank4 log$8F51-$90A0(phys$08f51-0x090a1) TBL-$80CA idx62-66 五
 * handler——槽位联携(pair link)族：$8F72/$9004 经 $044A 互指结偶、按 TBL-$908F
 * 改写伙伴状态并挂流程序(原作者把 TBL-$908F 表基藏在 $9004 尾代码 [908f,90a1)
 * 内，实际索引值域 $12-$1C 落 [90a1,90ac)，沿 b70 VEC-8F2B 重叠先例，窗内注记)。
 * $9FD9=已证(entities slot_to_zp_offset_9fd9/slot_record_copy_9ff5，本批两调用点 $8FBC/$908A 落于已证 span)。$C006(#$NN)=bank14
 * 跳板→已证 $FC20。岛 REC-8F68/REC-8FC9 = TBL-$A390 state $1C/$1D/$1E 流程序
 * (TBL-$A390 表值勘定 prog$8f68|8f6b/rec$8f6f、prog$8fc9/rec$8fd0)。 */
const state1c1d_sel_8f51 = {
  name: "state1c1d_sel_8f51", entryPhys: 0x08f51, spans: [[0x08f51, 0x08f68]],
  doc: "TBL-$80CA idx62 handler(idx62=51 8F@phys$8146 字确)：$43,x 非负支 JSR 已证 $A026(BMI 负腿跳)；"
      + "Y=#$1C，$03C1,x bit1 为 0 则改 #$1D(AND#$02 BNE 跳改支)；TYA JSR 已证 $A370(换态 $1C/$1D，"
      + "流程序=岛 REC-8F68)；RTS@$8F67。入口=TBL idx62 表对 raw(状态码门控，沿 b70 惯例)。"
      + "体逐字节合。b242 全符。",
};
const state1e_pairlink_8f72 = {
  name: "state1e_pairlink_8f72", entryPhys: 0x08f72, spans: [[0x08f72, 0x08fc9]],
  doc: "TBL-$80CA idx63(@phys$8148 字确) handler(联携结偶)：$43,x 非负支 JSR 已证 $A026+清 $0316,x；LDA #$1E JSR 已证 $A370(流程序=岛 REC-8FC9 数据区属实)；($c7,x&$7F)==$3F∧$55,x==4 时：LDA #$3A JSR $C006(勘：旧注『bank14 跳板』误——$C006=已证 far_jump_bank5_c006 固定 JMP $FC20，无换带语义)；$044a,x 清符号位→Y、JSR 已证 $A34C、$0043,Y=#$70、$044a,Y=x(互指成对)、$29=#$20/$2A=#$18(指针 $1820)、$0063,x 负→$29=#$E0、JSR 已证 $9FD9、$030f,Y+=#$80；RTS。四带 0 观测。余体逐字节合。b259 勘。",
};
const state41_arm24_8fd6 = {
  name: "state41_arm24_8fd6", entryPhys: 0x08fd6, spans: [[0x08fd6, 0x08feb]],
  doc: "TBL-$80CA idx64(@phys$814A 字确) handler：$43,x 负→跳尾 RTS；非负支 JSR 已证 $A026；Y=$0454,x，$0043,Y=#$24(目标槽置观察态)、$43,x=#$41；RTS。四带 0 观测。体逐字节合。b259 全符。",
};
const state10_watch24_8feb = {
  name: "state10_watch24_8feb", entryPhys: 0x08feb, spans: [[0x08feb, 0x09004]],
  doc: "TBL-$80CA idx65(@phys$814C 字确) handler($41 的观察相)：$43,x 非负支 JSR 已证 $A026(bmi 落于共同段前)；Y=$0454,x，若($0043,Y&$7F)!=$24 则 $43,x=#$10(伙伴脱离 $24 即换态)；RTS。与 state41_arm24 成对读点($0454,x)属实。四带 0 观测。体逐字节合。b259 全符。",
};
const pairrespawn_9004 = {
  name: "pairrespawn_9004", entryPhys: 0x09004, spans: [[0x09004, 0x090a1]],
  doc: "TBL-$80CA idx66 handler(联携倒计时+表驱动换装)：$43,x 负→$902a 共同尾；非负前置门—— "
      + "($044a,x&$7F)→Y 且 $00bf,Y==$17 则 $43,x=#$5C RTS；否则 JSR 已证 $A026+$c7,x=#$10+$55,x=6 "
      + "+LDA #$1F JSR $C006(→已证 $FC20)；共同尾 dec $55,x≠0→$909d(体 JSR 已证 $9DE5/RTS，BNE 非 JMP)； "
      + "到点 $55,x=4、inc $5c,x≥$02 则 $43,x=0 卸任(落穿 $909d 尾)，否则 $0446,x=0、$c7,x=#$11； "
      + "$044a,x 非负→$909d；负支 &=#$7F 回写 $044a,x 压栈→Y、JSR 已证 $A34C、$00bf,Y→Y2 经 $1a 中转+PLA/TAY "
      + "复原→LDA TBL-$908F,Y2→$0043,Y(伙伴换装态)、$044a,Y=x、$004a,Y&=$DF、$29:$2A=#$1810 "
      + "($0063,x 负→lo=#$F0；$00bf,Y≠$17→hi=#$20)、JSR 已证 $9FD9、$030f,Y+=$80、jmp $909d。 "
      + "TBL-$908F 表基与尾代码 [908f,90a1) 字节重叠=原作者 trick(b70 VEC-8F2B 先例)，索引值域 $12-$1C "
      + "实读 [90a1,90ac)，窗注记划账。入口=TBL idx66 表对 raw(@phys$814E 字确)。 "
      + "$90B1(lda #$1F/jsr $A370/rts)与岛 REC-90B7(prog$90b7/rec$90be，TBL-$A390 state $1F)在窗外，b76。 "
      + "带观测 5 带 span 和 7448(l12x 4588/b169_bot 2218 在列)，routine_equiv stage2 覆盖； "
      + "体逐字节合(含 &=#$7F 回写/$1a 中转/PLA/TAY 复原)。b262 全符。",
};

/* b76 扩窗：bank4 log$866B-$86B1/$876B-$886C(phys$0866b-0x086b2、
 * phys$0876b-0x0886d) TBL-$80CA idx18/19/25-28 六 handler——anim 姿态族
 * ($06 计时卸任/$05 自锁)与 $041E,x 门控+姿态 $07 三变体装载($0316/$0325/
 * $9DC6 步长三常数互异，尾共jmp $87F1)。$A22B 三站点($87C6/$880A/$883F)
 * 宿主已于 b77 收编为 partner_load_a22b(TBL-$A28A 宿主，rts_tail_a289 静态站点即其早退)。 */
const anim6_timer_866b = {
  name: "anim6_timer_866b", entryPhys: 0x0866b, spans: [[0x0866b, 0x08693]],
  doc: "TBL-$80CA idx18 handler(anim 姿态 $06 计时卸任)：$43,x BMI@$866D 直落共同尾；非负支 JSR 已证 $A026+清 "
      + "$0316,x/$55,x=#$00+$c7,x=#$06+$4a,x&=$3F；共同尾 INC $55,x 达 ≥$08 则 $43,x=#$00 卸任、JSR 已证 "
      + "$9DE5、RTS。体逐字节合；入口=已证 $80AD 实测直入＋TBL idx18 表对 6b 86@phys$80EE 字确。"
      + "b74 anim7/8/9 同族。b228 全符。",
};
const anim5_latch_8693 = {
  name: "anim5_latch_8693", entryPhys: 0x08693, spans: [[0x08693, 0x086b2]],
  doc: "TBL-$80CA idx19 handler(姿态 $05 自锁，idx19=93 86@phys$80F0 字确)：$43,x 非负支 $43,x|=$80(自锁符号位)"
      + "+$c7,x=#$05+$4a,x|=$80；BMI 负腿跳至共同尾 JSR 已证 $9DE5/$A060($0325,x 下界夹取)/$9E38/$9DFD、"
      + "RTS@$86B1。入口=TBL idx19 表对 raw(long/fuzz_long 0 命中=状态码门控，沿 b73 惯例)。"
      + "体逐字节合。b243 全符。",
};
const state26_gate_876b = {
  name: "state26_gate_876b", entryPhys: 0x0876b, spans: [[0x0876b, 0x087bf]],
  doc: "TBL-$80CA idx25 handler（姿态 $0A 装载＋$041E,x 门控）：$43,x 非负支 JSR 已证 $A026＋清 $0316,x/$03E7,x＋"
      + "$c7,x=#$0A＋$4a,x&=$7F＋LDA #$46 JSR $C006(→已证 $FC20)＋$55,x=#$20（X<2 改 #$14，BCS@$878F X≥2 跳）；"
      + "$041E,x==0 支：$bf,x==$07→$43,x=#$28 RTS，否则 $43,x=#$26＋JSR 已证 $9DE5；否则倒计时 dec $55,x 归零→"
      + "$43,x=#$12＋$4a,x&=$3F＋JSR 已证 $9DE5；RTS。入口=已证 $80AD 实测直入 284×/long＋105×/fuzz_long＋"
      + "TBL idx25 表对。b225 全符（全字节复确）。",
};
const pose7scale_a_87bf = {
  name: "pose7scale_a_87bf", entryPhys: 0x087bf, spans: [[0x087bf, 0x08803]],
  doc: "TBL-$80CA idx26 handler(姿态 $07 装载变体 A)：$43,x 非负支 JSR 已证 $A026+JSR 已证 partner_load_a22b+"
      + "JSR 已证 $A056($0391 快照)+$0316,x=#$02+$c7,x=#$07+$0325,x=#$03+$4a,x|=$C0+LDA #$04 JSR 已证 "
      + "$9DC6($AD:$B6,x 16 位自加倍)+$55,x=4+JSR 已证 $A03E($63,x 朝向同步)+$032D,x=#$C0；BMI@$87C1 直落"
      + "共同尾 dec $55,x 归零→$c7,x=#$0B、JSR 已证 $9DE5/$9E38/$9DFD、RTS。体逐字节合；入口=已证 $80AD "
      + "实测直入＋TBL idx26 表对 bf 87@phys$80FE 字确（b228 复算 idx→偏移公式：$80CA+2·idx）；$8803/$8838 "
      + "变体尾借尾 JMP $87F1 两点字确 @phys$8835/$886A；全库无 JSR/JMP 静态站（xrefs 空）。b228 全符。",
};
const pose7scale_b_8803 = {
  name: "pose7scale_b_8803", entryPhys: 0x08803, spans: [[0x08803, 0x08838]],
  doc: "TBL-$80CA idx27 handler（表对 03 88@phys$8100 字确）：pose7scale_a 变体 B——共架三连 JSR 已证 "
      + "$A026/partner_load_a22b/$A056＋$c7,x=#$07＋$4a,x|=$C0 同 A；差异：$0316,x=#$03（A=#$02）、"
      + "$0325,x=#$05（A=#$03）、double_pos16_x($9DC6) 参 #$06（A=#$04）、$032D,x=#$C0 置于 slot_dir_from_shadow"
      + "_a03e($A03E) 之前（A 序反之）、$55,x=#$04 写于 $A03E 之后——勘：A 系 $A03E 前，换位未记；勘：守卫 "
      + "$43,x BMI@$8805→$8835 直落共享尾腿漏记；尾 JMP pose7scale_a_87bf 共享尾 $87F1。入口=已证 $80AD "
      + "实测直入 80×/long+77+3×/fuzz_long+TBL idx27 表对。b232 勘。",
};
const pose7scale_c_8838 = {
  name: "pose7scale_c_8838", entryPhys: 0x08838, spans: [[0x08838, 0x0886d]],
  doc: "TBL-$80CA idx28 handler(idx28=38 88@phys$8102 字确)：变体 C——guard→JSR 已证 $A026+"
      + "JSR 已证 partner_load_a22b($A22B)+JSR 已证 $A056；$0316,x=#$04/$c7,x=#$07/$0325,x=#$06/"
      + "$4a,x|=$C0/JSR $9DC6 参 #$08/$032d,x=#$C0/JSR 已证 slot_dir_from_shadow_a03e($A03E)/$55,x=#$04；"
      + "尾 JMP $87F1。——勘：旧注漏 $c7,x=#$07、$4a,x|=$C0、$032d,x=#$C0 三写与 $A22B/$A056/$A03E "
      + "三 JSR。入口=TBL idx28 表对 raw(long/fuzz_long 0 命中)。体逐字节合。b244 勘。",
};

/* b77 扩窗：bank4 log$886D-$8A2B(phys$0886d-0x08a2c) TBL-$80CA idx29-36 八
 * handler——pose7 装载族续组(b76 pose7scale A/B/C 之兄弟：D 变体/计时三段/
 * 双快照/$bf,x 换态门/清零式)+state $08 旁观 $39；岛 [88f6,88ff)=TBL-$A390
 * 流程序(指针对 $A3B8:$88F6/$88FC、$A3BC:$88F9/$88FC，沿 REC-8F68 惯例，
 * STATIC-DATA 划账)。同批收编 bank5 $A22B=partner_load_a22b(TBL-$A28A 宿主，
 * b71 rts_tail_a289/b74 $A329/b76 pose7scale 三处未证注记自此销账)。 */
const pose7scale_d_886d = {
  name: "pose7scale_d_886d", entryPhys: 0x0886d, spans: [[0x0886d, 0x0889d]],
  doc: "TBL-$80CA idx29(idx29=6D 88@phys$8104 字确) handler(姿态 $07 装载变体 D)：$43,x 非负支 JSR 已证 $A026+"
      + "JSR 已证 partner_load_a22b+JSR 已证 player_slot_gate_read_a056；$0316,x=#$06/$c7,x=#$07/"
      + "$0325,x=#$08/$4a,x|=$C0；LDA #$0C JSR 已证 $9DC6；JSR 已证 slot_dir_from_shadow_a03e；$55,x=#$04；"
      + "BMI 负腿跳共享尾；共同尾 JMP $87F1(pose7scale_a 尾)。入口=TBL idx29 表对 raw(带冷，沿 b73 惯例)。"
      + "体逐字节合。b248 全符。"
};
const pose7_bfstate_889d = {
  name: "pose7_bfstate_889d", entryPhys: 0x0889d, spans: [[0x0889d, 0x088f6]],
  doc: "TBL-$80CA idx30 handler（表对 9d 88@phys$8106 字确；姿态 $07 装载+$bf,x 换态门）：非负支 JSR 已证 "
      + "$A026/partner_load_a22b/$A056+$0316,x=#$07+$0325,x=#$03+$032D,x=#$C0+$4a,x|=$C0+LDA#$0C JSR 已证 "
      + "$9DC6+JSR 已证 $A03E；$bf,x<$02 支 $c7,x=#$0B+JSR 已证 $A04C/$9DE5；$bf,x≥$02 支 Y=($bf,x==$0C?"
      + "#$07:#$06) JSR 已证 $A370 换态；$55,x==$7F 支再 JSR $A04C/$9DE5；尾 JMP $87FC(pose7scale_a 中段入口，"
      + "b76 已证 span)。体合。b235 全符。",
};
const pose7_refresh2_88ff = {
  name: "pose7_refresh2_88ff", entryPhys: 0x088ff, spans: [[0x088ff, 0x08932]],
  doc: "TBL-$80CA idx31 handler(姿态 $07 装载+双刷新，idx31=ff 88@phys$8108 字确)：非负支 JSR $A026/"
      + "partner_load_a22b/$A056+$0316,x=#$02+$c7,x=#$07+$0325,x=#$09+$4a,x|=$C0+JSR 已证 $9DE5+"
      + "$55,x=#$04+JSR $9DE5(第二次)+$032D,x=#$C0；BMI 负腿直落尾 JMP $87F1(已证 pose7scale_a_87bf"
      + "覆盖内)。入口=已证派发器 $80AD 实测直入 50×/long+27×/fuzz_long+TBL idx31 表对。"
      + "体逐字节合。b240 全符。",
};
const pose7_timer_8932 = {
  name: "pose7_timer_8932", entryPhys: 0x08932, spans: [[0x08932, 0x0896c]],
  doc: "TBL-$80CA idx32 handler(姿态 $07 装载+倒计时)：非负支 JSR $A026/"
      + "partner_load_a22b/$A056+$0316,x=#$10+$c7,x=#$07+$0325,x=#$06+$4a,x|=$C0+JSR "
      + "$A03E+$55,x=#$04；共同尾 dec $55,x 归零→$c7,x=#$0B+JSR $9DE5/已证 $9E38/"
      + "已证 $9DFD、RTS。入口=TBL idx32 表对 raw。",
};
const pose7_timer_b_896c = {
  name: "pose7_timer_b_896c", entryPhys: 0x0896c, spans: [[0x0896c, 0x089a6]],
  doc: "TBL-$80CA idx33 handler(idx33=6C 89@phys$810C 字确)：pose7_timer_8932 变体 B——JSR $A026/a22b/$A056，"
      + "$0316,x=#$02/$c7,x=#$07/$0325,x=#$0B/$4a,x|=$C0/JSR 已证 $A03e/$55,x=#$08；尾 DEC $55,x 归零"
      + "→$c7,x=#$0B+JSR $9DE5/$9E38/$9DFD+RTS@$89A5，余同。入口=已证 $80AD 实测直入 24×/long+TBL idx33 "
      + "表对。体逐字节合。b241 全符。",
};
const pose7_timer_c_89a6 = {
  name: "pose7_timer_c_89a6", entryPhys: 0x089a6, spans: [[0x089a6, 0x089e0]],
  doc: "TBL-$80CA idx34 handler(idx34=A6 89@phys$810E 字确)：变体 C——guard→JSR 已证 $A026+partner_load_a22b"
      + "+$A056；$0316,x=#$05/$c7,x=#$07/$0325,x=#$0A/$4a,x|=$C0/$55,x=#$04 后置 JSR 已证 "
      + "slot_dir_from_shadow_a03e($A03E)——与变体 A(pose7_timer_8932：$A03E 先、$55 装载后)次序相反属实；"
      + "BMI 负腿跳 $89CE 直落 dec $55,x 尾；尾 DEC $55,x BNE 跳→$C7,x=#$0B+JSR 已证 $9DE5/$9E38/$9DFD "
      + "RTS@$89DF。——勘：旧注漏 $c7,x=#$07、$4a,x|=$C0 两写与 $A22B/$A056 两 JSR(pose7scale_c 同款)。"
      + "入口=已证 $80AD 派发实测直入 66×/fuzz_long+TBL idx34 表对。体逐字节合。b246 勘。",
};
const pose7_clear_89e0 = {
  name: "pose7_clear_89e0", entryPhys: 0x089e0, spans: [[0x089e0, 0x08a06]],
  doc: "TBL-$80CA idx35(@phys$8110 字确) handler(姿态 $07 清零式)：非负支 JSR $A026/partner_load_a22b/$A056+$0325,x=#$00+$c7,x=#$07+$4a,x|=#$C0(无 $0316/$55 装载属实)；共同尾 JSR $9DE5/$9E38/$9DFD、RTS。四带 0 观测。体逐字节合。b259 全符。",
};
const state8_watch39_8a06 = {
  name: "state8_watch39_8a06", entryPhys: 0x08a06, spans: [[0x08a06, 0x08a2c]],
  doc: "TBL-$80CA idx36(@phys$8112 字确) handler(换态 $08+旁观姿态 $39)：$43,x 非负支 JSR 已证 $A026+$4a,x|=#$40；共同 LDA #$08 JSR 已证 $A370 换态 $08+$c7,x&$7F==$39∧$55,x==$02 → LDA #$19 JSR $C006(=far_jump_bank5_c006→$FC20 音效)；RTS。四带 0 观测。体逐字节合。b259 全符。",
};
const partner_load_a22b = {
  name: "partner_load_a22b", entryPhys: 0x0a22b, spans: [[0x0a22b, 0x0a289]],
  doc: "伙伴换装装载器(TBL-$A28A 宿主)：$044a,x bit7 清→RTS；&$7F→Y 取伙伴 $00bf,Y 为 "
      + "索引读 TBL-$A28A,Y，==0→RTS；$044a,x 就地清符号→Y(伙伴槽)；$43,x&$7F≠$58 则 JSR 已证 "
      + "$A34C(记录复制对)；$0446,x=0；$004a,Y&=$DF；挂流 $29:#$10+$2a:#$10（=$1010；绝对 "
      + "$0063,x 负→$29=#$F0 即 $10F0）；JSR 已证 $9FD9；$030f,Y+=$80；伙伴 $0043,Y=#$1A，其 "
      + "$00bf,Y≥$12 则改 #$6C；落穿已证 rts_tail_a289。入口=全 PRG 字节扫 20 2b a2 恰 13 站："
      + "$87C6/$880A/$883F/$8874/$88A4/$8906/$8939/$8973/$89AD/$89E7/$96E6/$97D2/$A334（b209 勘："
      + "旧注只列 5 站）——$8939 落在已证 pose7_timer_8932 span 内、$A334 落在已证 "
      + "obj_gate_cond_a329 span 内。双带实测 28+10× 全走 $a22e bpl 早退支（负支深冷）；其余 "
      + "站点静态存在，逐站带内观测未登记=Uncertainty。",
};

/* b78 扩窗：bank4 log$8A51-$8C74(phys$08a51-0x08c74) TBL-$80CA idx37-44
 * (raw 表项 $8124-$8134=k45-52，k=idx+8 沿 b69 口径)——服务态机族(idx38 主服务
 * 态机含 $8AF4/$8B0F/$8B26 三个换态子体与共享尾 $9DE5)+idx41/$8BDF(装态 $49 族，
 * b78 勘正：初稿误将该体并入 $8B89 span)；idx45/$8C86=slot_stream_arm_8c86 已证
 * b70，初稿误新增重复例程 slot_stream_select_8c91(无静态站点、predprobe 0 前驱)
 * 已删除；岛 [8cd7,8cf9)=REC-8CD7 已划 b70。$8A2C-$8A50/$8B84-$8B88/$8BC2-$8BDE
 * 系正文间填充数据随窗注记；岛 REC-8C75=[8c75,8c85)(TBL-$A390 a338 对
 * $8c7e/$8c75 双读)本批划账；$90B1/$90C1/REC-90B7 入口证据未闭合，移交 b79。 */

const slot_reset_motion_8a51 = {
  name: "slot_reset_motion_8a51", entryPhys: 0x08a51, spans: [[0x08a51, 0x08a5d]],
  doc: "TBL-$80CA idx37 handler(槽运动清零，idx37=51 8A@phys$8114 字确)：X=$19；$03CC,x=#$C0、$43,x=#$00；"
      + "RTS@$8A5C。入口=TBL idx37 表对 raw(带冷，沿 b73 惯例；槽 phys$8114)。体逐字节合。b247 全符。",
};
const slot_service_main_8a5d = {
  name: "slot_service_main_8a5d", entryPhys: 0x08a5d, spans: [[0x08a5d, 0x08b31]],
  doc: "TBL-$80CA idx38（表对 5d 8a，b226 字节确）handler（主服务态机）：$43,x 非负支 JSR 已证 $A026＋$03e7,x=#$00＋"
      + "$bf,x==$11→$063f=#$03；X≥$02→BCS@$8A76 直落门控 $8AA1 跳初始化段——勘：旧注『仅 X<$02』未记此直跳；"
      + "X<$02：$041e,x=#$00；$0432,Y+1（Y=$03e0,x）唯 ($0361,x&$7F)!=$06 ∧ $03e0,x<$02 才走——勘：旧注"
      + "『==$06∨<$02→+1』联结词与极性皆反；dec $0432,x 负→$0432,x←$00（ZP 指针值）——勘：非 #$00；"
      + "$bf,x==$07→JMP $8AF4（换态 $09 子体 LDA #$09 JSR 已证 $A370＋$43,x&$7F==$7F→$3c,x&=$7F＋$c7,x=#$7F＋RTS）；"
      + "$bf,x==$0C→JMP $8B0F（LDA #$0A JSR $A370 后 JMP $8AF9 落穿 $09 子体中段）；$bf,x==$11→JMP $8B26"
      + "（LDA #$3E JSR $A370＋JMP $8AF9——勘：系换态 $3E 子体，旧注『岛=流记录数据静态不可达』不实，源出错位解码）；"
      + "否则 inc $55,x；$5c,x≥$0A→$3c,x&=$7F 后 X<$02→$8AF0 JSR 已证 $9DE5、X≥$02→径自 RTS——勘：旧注"
      + "『X≥$02→$9DE5』方向反；$5c,x<$0A 偶支 $55,x≥$05→$c7,x=#$0A＋$55,x=#$00＋inc $5c,x＋JSR $9DE5，"
      + "奇支 $55,x≥$03→$c7,x=#$7F＋$55,x=#$00＋inc $5c,x＋JSR $9DE5；RTS。入口=TBL idx38 表对 raw。b226 勘。",
};
const slot_anim_watch_8b31 = {
  name: "slot_anim_watch_8b31", entryPhys: 0x08b31, spans: [[0x08b31, 0x08b84]],
  doc: "TBL-$80CA idx39(@phys$8118 字确) handler：$43,x 负→直入共同段；非负段 JSR 已证 $A026、X≥$02→$bf,x=#$00、$c7,x=#$30、$4a,x=($4a,x&$7f)|$40、JSR $C006(A=#$43 音效)；共同段 LDA #$0B JSR 已证 $A370 换态；尾段 $43,x==#$7F→$c7,x=#$7F、$3c,x=#$00、$041e,x=#$00、读 $bf,x 弃值、X<$02→dec $0432,x 变负→$0432,x=#$00；RTS。勘：旧注体串写——『$c7&$7F==$03→$55=#$1E、==$1A→#$18、递减归零 JSR $9DE5/$9DFD』在本体 $8B31-$8B77 无一对应(系同族他员模式误挂)。入口=表对 raw+四带 0 观测。b259 勘。",
};
const slot_snd_statec_8b89 = {
  name: "slot_snd_statec_8b89", entryPhys: 0x08b89, spans: [[0x08b89, 0x08bc2]],
  doc: "TBL-$80CA idx40 handler(音效 $4A/$62 触发+换态 $0C)：$43,x 非负支 JSR $A026+"
      + "$4a,x|=$02；$c7,x&$7F==$02∧$55,x==0 → JSR 已证 $C006(#$4A→已证 $FC20 音效)+"
      + "$0499=#$62+JSR 已证 $C009；$c7,x&$7F==$17 → JSR $C006(#$21)；LDA #$0C JSR 已证 "
      + "$A370 换态 $0C；RTS@$8BC1。[8bc2,8bdf) 为递增序列填充数据(表/记录值域，$8BDF 支"
      + "前)。入口=TBL idx40 表对 raw。b78 勘正：原 span 误吞 idx41/k49 入口 $8BDF，现缩至 "
      + "$8BC2 rts，$8BDF 起本体=slot_state49_8bdf。",
};
const slot_state49_8bdf = {
  name: "slot_state49_8bdf", entryPhys: 0x08bdf, spans: [[0x08bdf, 0x08bfe]],
  doc: "TBL-$80CA idx41(k49) handler(装态 $49 族装载)：$43,x 非负支 ora #$80 置位 $43,x +"
      + "$4a,x&=$FD(双 lda $4a,x 系原作者怪癖)+$55,x=#$20；$43,x 负支直落倒计时；dec "
      + "$55,x 非零 RTS，归零 → $3c,x|=$40；RTS。表实读：idx41 项 $812C=$8BDF(本批勘正，"
      + "b78 初稿误将该体并入 $8B89 span)；tape_long 3600f predprobe 0 前驱=带冷态，"
      + "入口=TBL 表对 raw(沿 b73 惯例)。",
};
const slot_snd_statee_8bfe = {
  name: "slot_snd_statee_8bfe", entryPhys: 0x08bfe, spans: [[0x08bfe, 0x08c49]],
  doc: "TBL-$80CA idx42(@phys$811E 字确) handler(音效 $4B+换态 $0D)：$43,x 非负支 JSR $A026+$3c,x&=#$BF+JSR $C006(A=#$4B)；共同 LDA #$0D JSR 已证 $A370(勘：旧注『#$0E』误，字节 a9 0d)；勘 2——旧注漏尾段两支：$c7,x&$7F==$02∧$55,x==0→$0499=#$50+JSR $C009(兄弟 stub 非成员)；($43,x&$7F)==0→$4a,x=#$00；RTS。四带 0 观测。余体逐字节合。b259 勘。",
};
const slot_stateb_clear_8c49 = {
  name: "slot_stateb_clear_8c49", entryPhys: 0x08c49, spans: [[0x08c49, 0x08c63]],
  doc: "TBL-$80CA idx43(@phys$8120 字确) handler(换态 $0B+清零)：$43,x 非负支 JSR $A026+$0325,x=#$FE+$4a,x|=#$C0+$c7,x=#$0B；共同尾 JSR 已证 $9DFD；RTS。四带 0 观测。体逐字节合。b259 全符。",
};
const slot_snd_statee2_8c63 = {
  name: "slot_snd_statee2_8c63", entryPhys: 0x08c63, spans: [[0x08c63, 0x08c75]],
  doc: "TBL-$80CA idx44(@phys$8122 字确) handler(音效 $38+换态 $0E)：$43,x 非负支 JSR 已证 $A026+JSR far_jump_bank5_c006(#$38)；LDA #$0E JSR 已证 $A370；RTS。与 8bfe 变体差：常数 0E vs 0D、音效 38 vs 4B、无尾两支。四带 0 观测。体逐字节合。b260 全符。",
};

/* b79 扩窗：bank4 log$90AA-$9385(phys$090aa-0x09385) TBL-$80CA idx67-78
 * (raw 表项 k75-k86，k=idx+8)——状态机族后半段。全 PRG 无 JSR/JMP 静态站点；
 * predprobe(20000f)：$80AD→$9247 84×/$9321 4×(fuzz_long)，余窗 0 前驱=冷态，
 * 冷点入口=TBL 表对 raw(沿 b73 惯例)。表 k128+ 项经 $80AD 不可达(Y<256)。 */
const state1f_relay_90aa = {
  name: "state1f_relay_90aa", entryPhys: 0x090aa, spans: [[0x090aa, 0x090b7]],
  doc: "TBL-$80CA idx67(k75，idx67=AA 90@phys$8150 字确) handler(换态 $1F 中继)：$43,x 非负支 JSR 已证 "
      + "$A026；LDA #$1F JSR 已证 state_transition_a370($A370)；RTS@$90B6。岛 [90b7,90c1)=TBL-A390 "
      + "state $1F prog(b75 记『岛在窗外=b76』自此销账)。——勘：旧注『JSR 未证 $A370』过时(已证 pattern "
      + "第十例)。入口=TBL 表对 raw。体逐字节合。b246 勘。",
};
const state4c_crawl_90c1 = {
  name: "state4c_crawl_90c1", entryPhys: 0x090c1, spans: [[0x090c1, 0x09115]],
  doc: "TBL-$80CA idx68(k76) handler(爬行位移，idx68=C1 90@phys$8152 字确)：$43,x 非负支 JSR 已证 "
      + "$A026+$4a,x|=$02；$55,x==0 → Y=$5c,x 读 TBL-9122 lo(高字节 #$00)，$0063,x 负支取补，16 位"
      + "加到 $77,x:$80,x；换态 #$20 JSR 已证 state_transition_a370($A370)+JSR 已证 $9E38；$43,x==0 → "
      + "$4a,x&=$FD；RTS@$9114。——勘：旧注『JSR 未证 $A370』过时(已证 pattern 第八例)。体逐字节合。b244 勘。",
};
const stream_dual_load_9129 = {
  name: "stream_dual_load_9129", entryPhys: 0x09129, spans: [[0x09129, 0x0914f]],
  doc: "TBL-$80CA idx69(k77) handler(双流装载)：$43,x 非负支 JSR 已证 $A026；Y=$bf,x"
      + "<<1 → $29:$2A=TBL-914F[Y]、$2B:$2C=TBL-9159[Y]；JSR 已证 $9F98+$9DE5；RTS。"
      + "入口=TBL 表对 raw。",
};
const state21_relay_9170 = {
  name: "state21_relay_9170", entryPhys: 0x09170, spans: [[0x09170, 0x0917d]],
  doc: "TBL-$80CA idx70(k78)(@phys$8154 字确) handler(换态 $21 中继)：guard→JSR 已证 $A026；A=#$21 JSR state_transition_a370（『未证』字样刷新）；RTS。四带 0 观测。体逐字节合。b260 全符。",
};
const state22_shift14_9182 = {
  name: "state22_shift14_9182", entryPhys: 0x09182, spans: [[0x09182, 0x091bf]],
  doc: "TBL-$80CA idx71(k79)(@phys$8156 字确) handler(换态 $22+位移 $14)：guard→JSR 已证 $A026；A=#$22 JSR 已证 $A370(字样刷新)；$c7,x&$7F==$10∧$55,x==$08 → $0063,x 负支 $77,x:$80,x−=#$14(16 位 SBC #14/#0，负支尾 JMP $91BE 汇流)，非负支 +=#$14；RTS。四带 0 观测。体逐字节合。b260 全符。",
};
const state23_callpair_91c4 = {
  name: "state23_callpair_91c4", entryPhys: 0x091c4, spans: [[0x091c4, 0x091ef]],
  doc: "TBL-$80CA idx72(k80) handler(装载+伙伴呼叫，idx72=C4 91@phys$815A 字确)：guard(BMI 负腿直落 A=#$23)"
      + "→JSR 已证 $A026+$0316,x=#$05+$0325,x=#$09+$4a,x|=$80+JSR $C006(#$37)；A=#$23 JSR 已证 "
      + "triple_jsr_9fbf($9FBF)；X=$19、Y=$0454,X、JSR 已证 $A359；RTS@$91EE。入口=TBL 表对 raw。"
      + "体逐字节合。b243 全符。",
};
const state24_tailjmp_91fa = {
  name: "state24_tailjmp_91fa", entryPhys: 0x091fa, spans: [[0x091fa, 0x09214]],
  doc: "TBL-$80CA idx73(k81，idx73=FA 91@phys$815C 字确) handler(装载+尾跳)：guard(BMI 跳共享尾)→JSR 已证 "
      + "$A026+$0316,x=#$05+$0325,x=#$05(同值 STA×2)+$4a,x|=$80；A=#$24 JMP 已证 triple_jsr_9fbf 型尾 "
      + "$9FBF(尾跳式)。入口=TBL 表对 raw。体逐字节合。b247 全符。",
};
const state25_init_921f = {
  name: "state25_init_921f", entryPhys: 0x0921f, spans: [[0x0921f, 0x09240]],
  doc: "TBL-$80CA idx74(k82)(@phys$815C 字确) handler(装态 $25 初始化)：guard→JSR 已证 $A026+$0316,x=#$08；A=#$25 JSR 已证 $A370(字样刷新)+JSR 已证 $9E38；X=LDX $19 重取(勘：旧注漏此 reload，$5c 读写用 X=$19 非派发 X)；$5c,x≥$06 方钳 #$04(勘 2：旧注『>$04』误——CMP #$06/BCC，值 $05 不钳)；RTS。四带 0 观测。余体逐字节合。b260 勘。",
};
const state06_watch_9247 = {
  name: "state06_watch_9247", entryPhys: 0x09247, spans: [[0x09247, 0x0925b]],
  doc: "TBL-$80CA idx75(k83) handler($0316 清零+$c7=#$06，idx75=47 92@phys$8160 字确)：guard(BMI 负腿跳)→"
      + "JSR 已证 $A026+$0316,x=#$00+$c7,x=#$06；尾 JSR 已证 $9DE5；RTS@$925A。入口=$80AD 实测直入 "
      + "$9247 84×(fuzz_long 20000f)。体逐字节合。b243 全符。",
};
const state26_walk16_925b = {
  name: "state26_walk16_925b", entryPhys: 0x0925b, spans: [[0x0925b, 0x0929d]],
  doc: "TBL-$80CA idx76(k84)(@phys$8160 字确) handler(16 位行走)：guard→JSR 已证 $A026；$55,x!=0 直落换态；$55,x==0 → Y=$5c,x<<1 读 TBL-92B0 16 位对→$29/$2A，$0063,x 负支取二进制补(低 EOR #$FF+ADC #1、高 EOR #$FF+ADC #0)再 +=；A=#$26 JSR 已证 $A370(字样刷新)；RTS。四带 0 观测。体逐字节合。b260 全符。",
};
const partner_reset_92c4 = {
  name: "partner_reset_92c4", entryPhys: 0x092c4, spans: [[0x092c4, 0x09318]],
  doc: "TBL-$80CA idx77(k85)(@phys$8162 字确) handler(连体伙伴复位)：guard→JSR 已证 $A026；$55,x==$04∧$c7,x&$7F==$11 → Y=$044a,x&$7F、JSR 已证 $A34C 取伙伴槽、伙伴 $004a,Y&=#$DF、$044a,Y=#$02、伙伴 $0043,Y=#$68、$29=#$10 且 $2A=#$10(勘：旧注『$29:$2A=#$0010』误——字节 a9 10 85 29 85 2a，$2A 亦 #$10，指针=$1010)；$0063,x 负→$29=#$F0；JSR 已证 $9FD9、伙伴 $030f,Y+=#$80；A=#$27 JSR 已证 $A370(字样刷新)；RTS。四带 0 观测。余体逐字节合。b260 勘。",
};
const state28_partnerlock_9321 = {
  name: "state28_partnerlock_9321", entryPhys: 0x09321, spans: [[0x09321, 0x09385]],
  doc: "TBL-$80CA idx78 handler(连体锁定+$7f 冻结，表对 21 93@phys$8166 字确补记)：$43,x 负支直落倒计时；"
      + "Y=$044a,x&$7F，伙伴 $0043,Y 非负→RTS 早退；guard→JSR 已证 $A026+$0316,x=0+$044a,x|=$80；"
      + "$0446,x=伙伴 $00bf,Y；伙伴 $0043,Y=$00c7,Y=#$7F、$004a,Y|=$02；$c7,x=#$23、$55,x=#$04、伙伴 "
      + "$03e7,Y=$03c8,Y=0；A=TBL-9383[X](2 项自读表[9383,9385)=00 06，沿 VEC-8F2B 先例) TAX；A=#$02 "
      + "JSR 已证 $A338；DEC $55,x 归零→$43,x=#$57+$c7,x=#$24；尾 JSR 已证 $9DE5；RTS。入口=$80AD 实测 "
      + "直入 4×(fuzz_long 20000f)。体逐字节合。b238 全符。",
};
/* b80 扩窗：bank4 log$9385-$980C(phys$09385-0x0980c) TBL-$80CA idx79-89
 * (k87-k97) 状态机族收尾段。表基址勘定：pairs 基=buffer 索引 0x80CA(=phys
 * 0x80BA)，读点 LDA $80CA,Y/Y=2k，四锚点(k29/k45/k75/k86)暴力搜+predprobe
 * 实测互证。岛边界=handler 尾惯用法 LDA #NN/JSR $A370(已证) 经 TBL-A390
 * (4B/态：prog=$A390+4s、rec=$A392+4s)反查。k98+ 见 b81。 */
const state4f_timer_9385 = {
  name: "state4f_timer_9385", entryPhys: 0x09385, spans: [[0x09385, 0x09423]],
  doc: "TBL-$80CA idx79(k87=state $4f) handler(伙伴计数倒计时)：guard→JSR 已证 $A026；Y=$044a,"
      + "x&$7F、A=#$05 JSR 已证 $9FC9(夹取)；$c7,x=#$25、$55,x=#5、JSR 已证 $C006(#$19"
      + ")、$03e7,Y++、A=TBL-9383[X] tax、A=#1 JSR 已证 $A338；尾 DEC $55,x：归零→"
      + "$03e7,Y≥3 则 $43,x=0+伙伴 $0043,Y=#$1B+位清+位置+=T?/16 位+=8，否则 $43,x="
      + "#$57+$c7,x=#$24；尾 JSR 已证 $9DE5；RTS。入口=TBL 表对 raw。",
};
const state50_handoff_9423 = {
  name: "state50_handoff_9423", entryPhys: 0x09423, spans: [[0x09423, 0x094a0]],
  doc: "TBL-$80CA idx80(k88=state $50) handler(连体交接 $1E)：guard $43,x 负→跳 $943e；过路 JSR 已证 "
      + "$A026、Y=$044a,x&$7F 配 A=#$0c JSR 已证 $9FC9、Y=TBL-$9383,x（换目标槽但 X 不换）配 "
      + "A=#$05 JSR 已证 $A338；$943e A=#$28 JSR 已证 $A370（门前后共过一路）；门 $5c,x==3∧"
      + "$55,x==3（任一失败直落 $949c）→ $044a,x 就地 &=$7f 清符号→TAY、JSR 已证 $A34C（记录"
      + "复制对）、六对坐标交接：$77/$80/$92/$9b,x→$0077/$0080/$0092/$009b,Y 与 $ad,x+#$28→"
      + "$00ad,Y、$b6,x+进位→$00b6,Y（CLC/ADC 一对=16 位加 #$0028）；再 $0043,Y=#$1e、"
      + "$004a,Y&=$dd、朝向 $030f,Y：zp $63,x 负→#$40、非负→#$c0；$949c JSR 已证 $9DE5；RTS。"
      + "岛 [94a0,94a7)=REC-94A0（TBL-A390 state $28 prog$94a0/rec$94a4）。入口=TBL 表对 raw。"
      + "b209 勘：旧注『读 $03e7,Y』『JSR $9FD9』系幻影（span 内无此二者）；漏记六对坐标复制、"
      + "$044a,x 就地清符号，且 $A370 实在三路门之前。",
};
const state51_handoff_94a7 = {
  name: "state51_handoff_94a7", entryPhys: 0x094a7, spans: [[0x094a7, 0x09513]],
  doc: "TBL-$80CA idx81(k89=state $51) handler(交接 $1F+$29:$2A 装载)：guard $43,x 负→跳 $94c2；过路 "
      + "JSR 已证 $A026、Y=$044a,x&$7F 配 A=#$0e JSR 已证 $9FC9、X=TBL-$9383,x（TAX 换槽：其后 "
      + "$c7/$55/$63 门与写回全用换后 X）配 A=#$03 JSR 已证 $A338；$94c2 A=#$29 JSR 已证 $A370"
      + "（先于门）；门 $c7,x&$7F==$2c∧$55,x==4（任一失败直落 $950f）→ $044a,x 就地 &=$7f 清符号"
      + "→TAY、JSR 已证 $A34C（记录复制对）、伙伴 $0043,Y=#$1f、$004a,Y&=$fd、JSR 已证 $C006"
      + "（A=#$1a）、挂流 $29=#$20 且 $2a=#$10（=$1020；zp $63,x 负→$29=#$e0 即 $10e0）、JSR 已证 "
      + "$9FD9、$030f,Y+=$80；$950f JSR 已证 $9DE5；RTS。岛 [9513,9518)=REC-9513（state $29 "
      + "prog$9513/rec$9516）。入口=TBL 表对 raw。b209 勘：旧注漏 $A34C 与 $044a,x 清符号、$A370 "
      + "次序误置于门后；本员 $63,x 系 zp 变址（零页镜像同址），与同族 $9518 的绝对 $0063,x 异。",
};
const state52_release_9518 = {
  name: "state52_release_9518", entryPhys: 0x09518, spans: [[0x09518, 0x0959c]],
  doc: "TBL-$80CA idx82(k90=state $52) handler(释放+$43 清零)：guard $43,x 负→跳 $953c；过路 JSR 已证 "
      + "$A026、Y=$044a,x&$7F 配 A=#$06 JSR 已证 $9FC9、$03e7,Y 自增 1（LDA+ADC#1+STA 读改写）、"
      + "X=TBL-$9383,x（TAX 换槽：其后门与写回全用换后 X）配 A=#$02 JSR 已证 $A338；$953c A=#$2a "
      + "JSR 已证 $A370；三路门 $c7,x&$7F==$2e ∧ $55,x==4 ∧ $03e7,Y≥3（任一失败直跳 $959b RTS，"
      + "不清 $43）→ JSR 已证 $C006（A=#$19）、$044a,x 就地 &=$7f 清符号→TAY、JSR 已证 $A34C、"
      + "$004a,Y&=$df、$0043,Y=#$1b、挂流 $29=#$20 且 $2a=#$00（绝对 $0063,x 负→$29=#$e0）、"
      + "JSR 已证 $9FD9、$030f,Y+=$80、末 $43,x=0；RTS。岛 [959c,95a1)=REC-959C（state $2a "
      + "prog$959c/rec$959f）。入口=TBL 表对 raw。b209 勘：旧注『$29=$00/$e0』失实——$29=#$20、"
      + "$2a=#$00，负路只把 $29 改成 #$e0；『以清槽收束』不实：$43,x=0 仅在三路门全过的路上执行。",
};
const state53_flag_setter_95a1 = {
  name: "state53_flag_setter_95a1", entryPhys: 0x095a1, spans: [[0x095a1, 0x09610]],
  doc: "TBL-$80CA idx83(k91=state $53) handler(伙伴 $7F 冻结+交接 $1E)：guard→$A026 族制式；首"
      + "段读 $0043,Y 非负则早退 RTS；$044a,x|=$80、$004A,Y|=$02、$0043,Y=#$7F、A=#8 "
      + "JSR $9FC9；门 $5c,x≥3∧$55,x==4 → $0043,Y=#$1E、&=$FD、$29:$2A=$2020/$d820；"
      + "JSR $A370；尾 $9DE5；RTS。岛 [9610,9617)=REC-9610(state $2b prog$9610/rec"
      + "$9614)。入口=TBL 表对 raw。",
};
const state54_reset_9617 = {
  name: "state54_reset_9617", entryPhys: 0x09617, spans: [[0x09617, 0x09659]],
  doc: "TBL-$80CA idx84(k92=state $54) handler(早退式复位)：guard→$A026；$03e7,Y=0、$55,x=#$10"
      + "、$0043,Y=#$7F、$004A,Y=#$62、$4a,x=#2、$c7,x=#3；尾 DEC $55,x/BPL，归零→"
      + "$43,x=#$55；RTS。无岛(不换态)。入口=TBL 表对 raw。",
};
const state55_release_9659 = {
  name: "state55_release_9659", entryPhys: 0x09659, spans: [[0x09659, 0x096ce]],
  doc: "TBL-$80CA idx85(k93=state $55) handler(分档释放)：guard→$A026 族制式；读 TBL-96D9[Y]"
      + "(Y=$5c,x，6 字节表 [96d9,96df) STATIC-DATA)分档 0/2/其他；门 $55,x==4 → 伙伴"
      + " $004A,Y=#$40、$00C7,Y=#$07、$0043,Y=#$1C、JSR $C006(#$1a)、$29:$2A=$1020/"
      + "$e010、$030f,Y+=$80；else 支 A=#4 JSR $9FC9；尾 JSR $9DE5；RTS。岛 [96ce,"
      + "96d9)=REC-96CE(state $2c prog$96ce/rec$96d4)。入口=TBL 表对 raw。",
};
const screen_edge_clamp_96df = {
  name: "screen_edge_clamp_96df", entryPhys: 0x096df, spans: [[0x096df, 0x0978a]],
  doc: "TBL-$80CA idx86(k94=state $56) handler(16 位倒计时+纵坐标分档)：$43,x 负支跳尾；guard→"
      + "JSR 已证 $A026+$a22b(已证 partner_load)+装载组($c3=#$3f/$40=#$a2/$7b=#$d5/$84"
      + "=#1/$96,$9f=$92,$9b,x/$4e=#$20)；$b6,x=#1、$ad,x=#$f0、$4a,x&=$3f。X=$19 段：$"
      + "b6,x==0∧$ad,x<$12 → $d2:$d3 16 位−1(钳 0)；否则 $ad:$b6,x−=$2 再−=$10，下穿 "
      + "0→$43,x=#$7F。$c7,x=#$7f/$cb=#$7f；$ad:$b6,x∈[$158,$c000)→$cb=#8、$c7,x=#$30"
      + "、$b1/$ba=$ad:$b6,x；尾 JSR $9DE5；RTS。无岛(不换态)。入口=TBL 表对 raw。",
};
const partner_gate_table_978a = {
  name: "partner_gate_table_978a", entryPhys: 0x0978a, spans: [[0x0978a, 0x097b9]],
  doc: "TBL-$80CA idx87（k95=state $57）handler（TBL-97B9 门→$5f 放行）：$43,x BMI→直落尾 JSR $9DE5；否则 JSR "
      + "$A026、$c7,x=#$24；头 LDA #$10@$9795 系死装载次笔即覆（b225 勘：旧注漏记）；Y=$044a,x&$7F→$1b，"
      + "Y=$00bf,Y 读 TBL-97B9[18B]，值负→跳过；非负∧$041e,Y≥$20 → $43,x=#$5f；尾 JSR $9DE5；RTS。入口=TBL "
      + "表对 raw；predprobe 实测入口 $978a 20×/fuzz。b225 勘。",
};
const state58_arm_97cb = {
  name: "state58_arm_97cb", entryPhys: 0x097cb, spans: [[0x097cb, 0x097fb]],
  doc: "TBL-$80CA idx88(k96=state $58) handler(装态 $58 一次性)：guard→JSR $A026+$a22b；$0325,x"
      + "=0、$032d,x=#$60、$4a,x|=$c0、$c7,x=#7、$55,x=#5；尾 JSR 已证 $9DFD(camera_"
      + "accum_scroll)+X=$19、DEC $55,x/BPL，归零→$c7,x=#$7f；RTS。$55=x 侧记录见 TBL-"
      + "A390 state $55(prog$99e2)。入口=TBL 表对 raw。注：entities.js grab_attempt_"
      + "9770 log$97cb 系 phys$19770 别名空间，与本 phys$097cb 无冲突。",
};
const state59_relay_97fb = {
  name: "state59_relay_97fb", entryPhys: 0x097fb, spans: [[0x097fb, 0x0980c]],
  doc: "TBL-$80CA idx89(k97=state $59) handler($bf 装载+$2d 中继)：guard→JSR $A026+$bf,x=#$1e；A="
      + "#$2d JSR 已证 $A370；RTS。岛 [980c,9818)=REC-980C(state $2d prog$980c/rec"
      + "$9818)留 b81 与 k98($9823) 同窗认领。入口=TBL 表对 raw；predprobe 实测入口 "
      + "$97fb 115×/fuzz。",
};
/* b81 扩窗：bank4 log$980C-$9A31(phys$0980c-0x09a31) TBL-$80CA idx90-105
 * (k98-k113=state $5A-$6F) 状态机族第三段。勘正：槽↔状态码 state=k+8。
 * k104-109(state $60-$65) 六槽共享 $9933 一 handler(TBL 实读权威)。岛边界
 * 沿 TBL-A390 prog/rec 反查。REC-980C(b80 遗留)随本批销账。 */
const state5a_relay_9823 = {
  name: "state5a_relay_9823", entryPhys: 0x09823, spans: [[0x09823, 0x09848]],
  doc: "TBL-$80CA idx90(k98=state $5a，idx90=23 98@phys$8180 字确) handler($3c 置位+$2e 中继)：guard→JSR 已证 "
      + "$A026+$3c,x|=$01；A=#$2E JSR 已证 state_transition_a370($A370)；X=$19：$43,x&$7F==0(BNE 跳尾)→"
      + "$3c,x=($3c,x|$10)&$FE；RTS@$9847。岛 [980c,9818)=REC-980C、[9848,985d)=REC-9848(b80 遗留销账)。"
      + "入口=TBL 表对 raw。体逐字节合。b248 全符。"
};
const state5b_countdown_985d = {
  name: "state5b_countdown_985d", entryPhys: 0x0985d, spans: [[0x0985d, 0x09878]],
  doc: "TBL-$80CA idx91(k99=state $5b) handler($c7=#$1a 倒计时)：guard→JSR 已证 $A026"
      + "(一次性)→$c7,x=#$1a、$55,x=#5；DEC $55,x 归零→$43,x=0；尾 JSR 已证 $9DE5；RTS"
      + "。无岛(不换态)。入口=TBL 表对 raw。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const state5c_relay_9878 = {
  name: "state5c_relay_9878", entryPhys: 0x09878, spans: [[0x09878, 0x09896]],
  doc: "TBL-$80CA idx92(k100=state $5c，idx92=78 98@phys$8184 字确) handler($2f 中继+$903a 尾跳)：guard→JSR 已证 "
      + "$A026；A=#$2F JSR 已证 state_transition_a370($A370)；X=$19：$c7,x&$7F==$13∧$55,x==0 → JMP 已证 "
      + "$903A(pairrespawn 域)；否则 RTS@$9895。无岛($2f prog$90b7 在他窗已账)。入口=TBL 表对 raw。"
      + "体逐字节合。b248 全符。"
};
const state5d_arm_9896 = {
  name: "state5d_arm_9896", entryPhys: 0x09896, spans: [[0x09896, 0x098b7]],
  doc: "TBL-$80CA idx93(k101=state $5d)(@phys$8184 字确) handler(一次性装 $3b 尾跳)：guard→JSR 已证 $A026+$032d,x=#$80+$0325,x=#$05+$4a,x|=#$80+$0316,x=#$07；A=#$3b JMP 已证 $9FBF(尾跳不构成落穿入口)。岛 [98b7,98c0)=REC-98B7(state $3b prog$98b7/rec$98bc，字节 24 25 26 27 fe 01 01 01 01 数据形属实)。四带 0 观测。体逐字节合。b260 全符。",
};
const state5e_relay_98c0 = {
  name: "state5e_relay_98c0", entryPhys: 0x098c0, spans: [[0x098c0, 0x098dc]],
  doc: "TBL-$80CA idx94(k102=state $5e)(@phys$8186 字确) handler($3c 中继+$03c1 计数)：guard→JSR 已证 $A026；A=#$3c JSR 已证 $A370；$c7,x&$7F==$02∧$55,x==0 → INC $03c1,x；RTS。岛 [98dc,98f3)=REC-98DC(state $3c prog$98dc/rec$98e8)。四带 0 观测。体逐字节合。b260 全符。",
};
const state5f_partner_98f3 = {
  name: "state5f_partner_98f3", entryPhys: 0x098f3, spans: [[0x098f3, 0x0992e]],
  doc: "TBL-$80CA idx95(k103=state $5f，F3 98@$818A 字确) handler($3d 中继+伙伴释放)：guard BMI→JSR 已证 $A026；"
      + "A=#$3d JSR 已证 $A370；$43,x==$1b(BNE 跳尾)→$044a,x&=$7F→TAY、JSR 已证 $A34C、伙伴 $004a,Y&=$DF、"
      + "$0043,Y=0。勘(双处)：$030f,x=#$40(旧注#$80 误)；且 $0063,x 负→BMI 跳尾保持 #$40、非负→#$C0(旧注"
      + "『负→#$c0』极性恰反)。RTS。岛 [992e,9933)=REC-992E。入口=TBL 表对 raw。体逐字节合。b250 勘。"
};
const state60_65_countdown_9933 = {
  name: "state60_65_countdown_9933", entryPhys: 0x09933, spans: [[0x09933, 0x09970]],
  doc: "TBL-$80CA idx96-101 六槽共享(六槽表对全 33 99 字确补记)handler(通用倒计时+$9963 转状态)：guard→"
      + "JSR 已证 $A026(一次性)→$4a,x&=$3F、$55,x=#$20、$c7,x=0；DEC $55,x 归零→Y=$bf,x−$12(SEC/SBC)"
      + "读 TBL-9963[Y](13B=00 00 6f 00+00×9，藏 span 尾 [9963,9970) 沿 TBL-9383 先例)，非零→$43,x=表值；"
      + "LSR $0316,x；尾 JSR 已证 $9DE5/$9E38；RTS。体逐字节合。b238 全符。",
};
const state66_relay_9970 = {
  name: "state66_relay_9970", entryPhys: 0x09970, spans: [[0x09970, 0x09996]],
  doc: "TBL-$80CA idx102 handler(k110=state $66)($30 中继+$3c 清，idx102=70 99@phys$8196 字确)：guard→JSR 已证 "
      + "$A026；A=#$30 JSR 已证 $A370；$43,x&$7F==$7f→$3c,x=0；$c7,x&$7F==$05→JSR 已证 "
      + "far_jump_bank5_c006(#$24)；RTS。岛 [9996,99ad)=REC-9996(state $30 prog$9996/rec$99ad，TBL-"
      + "99AC 值 00 02 02 02 02 02 02 11 22 33 44 55 66 77 88 99 aa bb 10 11 02 02 尾 11 02)。"
      + "入口=TBL 表对 raw。体逐字节合。b240 全符。",
};
const state67_relay_99c3 = {
  name: "state67_relay_99c3", entryPhys: 0x099c3, spans: [[0x099c3, 0x099e2]],
  doc: "TBL-$80CA idx103(k111=state $67)(@phys$8198 字确) handler($31 中继+$7e 强制)：guard→JSR 已证 $A026+$4a,x=#$00；A=#$31 JSR 已证 $A370；X=LDX $19：$43,x&$7F==$65→$43,x=#$7e；RTS。岛 [99e2,99e7)=REC-99E2(state $31 prog$99e2/rec$99e7)。四带 0 观测。体逐字节合。b260 全符。",
};
const state68_init_99eb = {
  name: "state68_init_99eb", entryPhys: 0x099eb, spans: [[0x099eb, 0x09a02]],
  doc: "TBL-$80CA idx104(k112=state $68)(@phys$819A 字确) handler(一次性初始化)：guard→JSR 已证 $A026+$0316,x=#$10+JSR 已证 $9DD2+$c7,x=#$01；尾 JSR 已证 $9E38；RTS@9a01。无岛(不换态)属实。四带 0 观测。体逐字节合。b260 全符。",
};
const state69_arm_9a02 = {
  name: "state69_arm_9a02", entryPhys: 0x09a02, spans: [[0x09a02, 0x09a25]],
  doc: "TBL-$80CA idx105(k113=state $69，表对 02 9a@phys$819C 字确) handler(装态 $32)：$43,x BMI 直落装态段；"
      + "非负支 JSR 已证 $A026+$0325,x=#$0C+$032D,x=#$80+$4A,x=#$00+$044A,x=#$02；两路汇 A=#$32 JSR 已证 "
      + "state_transition_a370；尾 JSR 已证 $9DFD；RTS。岛 [9A25,9A31)=REC-9A25(state $32 prog$9a25/rec$9a2b，"
      + "字节 00 01 02 03 04 04 10 03 01 03 7F 7F 数据形照录)。体逐字节合。b230 全符。",
};
/* b82 扩窗：bank4 log$9A31-$9D9C(phys$09a31-0x09d9c) TBL-$80CA idx106-121
 * (k114-k129) 状态机族末段。k129-132 四槽共享 $9d9b 空操作(RTS)；
 * k133=$9d9c/k134=$9db5/k135=$9dbb(=已证 clear_visible_bits)留 b83。 */
const state70_snd_9a31 = {
  name: "state70_snd_9a31", entryPhys: 0x09a31, spans: [[0x09a31, 0x09a5c]],
  doc: "TBL-$80CA idx106(k114=state $70) handler(snd+装态 $33，idx106=31 9A@phys$819E 字确)：guard(BMI 负腿直落"
      + "$9A57)→Y=$bf,x−$12 读 TBL-9A65[Y] JSR 已证 $C006、读 TBL-9A71[Y]，非零→$43,x=表值 RTS；零支 "
      + "JSR 已证 $A026+$0325,x=#3+$4a,x|=$80；A=#$33 JMP 已证 triple_jsr_9fbf($9FBF)。span 尾并 "
      + "[9a5c,9a7d)=REC-9A5C(state $33 prog$9a5c/rec$9a61)+TBL-9A61[4B]+TBL-9A65[13B](读点 lda $9A65,Y"
      + "@$9a3b)+TBL-9A71[12B](读点 lda $9A71,Y@$9a41) 沿 TBL-9383 先例。入口=TBL 表对 raw。"
      + "体逐字节合。b241 全符。",
};
const state71_snd_9a7d = {
  name: "state71_snd_9a7d", entryPhys: 0x09a7d, spans: [[0x09a7d, 0x09a9e]],
  doc: "TBL-$80CA idx107(k115=state $71) handler(snd+强装 $33，idx107=7D 9A@phys$81A4 字确)：guard→"
      + "JSR 已证 $A026+$0325,x=#3+$4a,x|=$80+Y=$bf,x−$12 读 TBL-9A65[Y] JSR 已证 "
      + "far_jump_bank5_c006($C006)；尾 JMP $9A57(共享 $33 尾=A#$33+JMP 已证 $9FBF，b243 先例同法)。"
      + "——勘：旧注『JMP 已证 $9FBF』实经由共享尾 $9A57 二段跳，补精确。入口=TBL 表对 raw。体逐字节合。b244 勘。",
};
const state72_table_9a9e = {
  name: "state72_table_9a9e", entryPhys: 0x09a9e, spans: [[0x09a9e, 0x09ae1]],
  doc: "TBL-$80CA idx108(k116=state $72) handler(TBL-9AE1 转状态+snd，idx108=9E 9A@phys$81A2 字确)："
      + "guard(BMI 负腿直落共享尾)→Y=$bf,x−$12 读 TBL-9AE1[Y](读点 lda $9AE1,Y@$9aa8)非零→$43,x=表值 RTS；"
      + "$0371,x 非负(BPL)跳过 snd 读——负支读 TBL-9AD5[Y](读点 lda $9AD5,Y@$9abb) JSR $C006；JSR 已证 "
      + "$A026+$0316,x=#1+$0325,x=#1+$4a,x=#$80；JMP 已证 state70_snd_9a31 span 内 $9A57(共享 $33 尾)。"
      + "——勘：旧注『TBL-9AD5[12B]/TBL-9AE1[7B]』容量互换——span 尾 [9ad5,9ae1)=9AD5 实 12B、9AE1 续 "
      + "[9ae1,9ae8)=7B(沿先例)。入口=TBL 表对 raw。体逐字节合。b243 勘。",
};
const state73_snd_9aed = {
  name: "state73_snd_9aed", entryPhys: 0x09aed, spans: [[0x09aed, 0x09b12]],
  doc: "TBL-$80CA idx109(k117=state $73，idx109=ED 9A@phys$81A6 字确) handler(装载+snd$20)：guard→JSR 已证 "
      + "$A026+$032d,x=#$00+$0325,x=#$00(同值双 STA)+$0316,x=#$0A+$4a,x|=$80+JSR 已证 far_jump_bank5_"
      + "c006($C006) 参 #$20+JSR 已证 slot_dir_flip_a04c($A04C)；JMP 已证 $9A57(共享 $33 尾)。"
      + "入口=TBL 表对 raw。体逐字节合。b248 全符。"
};
const state74_snd_9b12 = {
  name: "state74_snd_9b12", entryPhys: 0x09b12, spans: [[0x09b12, 0x09b2f]],
  doc: "TBL-$80CA idx110(k118=state $74，idx110=12 9B@phys$81AC 字确) handler(装载族)：guard→JSR 已证 "
      + "$A026+$0316,x=#$05+$0325,x=#$07+$4a,x|=$80+JSR 已证 slot_dir_flip_a04c($A04C)；JMP 已证 "
      + "$9A57(共享 $33 尾=b244 state71 同法)。入口=TBL 表对 raw(静态零 JSR 站合)。体逐字节合。b246 全符。",
};
const state75_relay_9b2f = {
  name: "state75_relay_9b2f", entryPhys: 0x09b2f, spans: [[0x09b2f, 0x09b62]],
  doc: "TBL-$80CA idx111(k119=state $75，2F 9B@$81A8 字确) handler($34 中继+$6c 重定向)：guard BMI→$bf,x=="
      + "$16→$43,x=#$6c RTS 早退；JSR 已证 $A026+JSR $C006(#$22·far-jump 跳板族)；A=#$34 JSR 已证 $A370；"
      + "$43,x&$7F==$7f→$3c,x=0；RTS@$9B57。勘：span 内 $9B58-$9B62 为递增数据段(12..1A)旧未注；span 尾并 "
      + "[9b62,9b6b)=REC-9B62(state $34 prog$9b62/rec$9b62)。入口=TBL 表对 raw。体逐字节合。b250 勘。"
};
const state76_relay_9b6b = {
  name: "state76_relay_9b6b", entryPhys: 0x09b6b, spans: [[0x09b6b, 0x09b96]],
  doc: "TBL-$80CA idx112(k120=state $76)(@phys$81AC 字确) handler($35 中继+$A359)：guard→JSR 已证 $A026+$0316,x=#$0c+$4a,x|=#$80+JSR 已证 $A04C；A=#$35 JSR 已证 $A370；JSR 已证 $9E38；X=LDX $19、Y=$044a,X→Y=$0454,Y、JSR 已证 $A359；RTS。岛 [9b96,9b99)=REC-9B96(state $35 prog$9b96/rec$9b99)。四带 0 观测。体逐字节合。b261 全符。",
};
const state77_init_9b9b = {
  name: "state77_init_9b9b", entryPhys: 0x09b9b, spans: [[0x09b9b, 0x09bed]],
  doc: "TBL-$80CA idx113(k121=state $77)(@phys$81AE 字确) handler(一次性位置初始化尾跳 $36)：guard→$43,x|=#$80+七清($031d/x=$0335/x=$032d/x=$55/$5c/$92/$9b=0)+$030f,x=#$c0+$0316,x=#$10+($80,$77),x=($023C−$00f5)(16 位 SEC SBC)+$ad,x=#$f0+$b6,x=#1+$0063,x=#$80+JSR 已证 $C006(#$3c)+$044a,x=#2；A=#$36 JMP 已证 $9FBF(勘：尾跳站=$9BEA，旧注误挂 REC 岛首 $9BEB)；本员 guard 后无 JSR $A026(族内唯一，属实)。岛 [9bed,9bf2)=REC-9BED(state $36 prog$9bed/rec$9bf0)。四带 0 观测。余体逐字节合。b261 勘。",
};
const state78_arm_9bf2 = {
  name: "state78_arm_9bf2", entryPhys: 0x09bf2, spans: [[0x09bf2, 0x09c1b]],
  doc: "TBL-$80CA idx114(k122=state $78)(@phys$81B0 字确) handler(装态 $37)：guard→JSR 已证 $A026+$4a,x=#$00+$032d,x=#$a0+$0325,x=#$00+$044a,x=#2+$4a,x|=#$80(先清后置属实)；A=#$37 JSR 已证 $A370；尾 JSR 已证 $9DFD；RTS。岛 [9c1b,9c20)=REC-9C1B(state $37 prog$9c1b/rec$9c1e)。四带 0 观测。体逐字节合。b261 全符。",
};
const state79_pos_9c20 = {
  name: "state79_pos_9c20", entryPhys: 0x09c20, spans: [[0x09c20, 0x09c7f]],
  doc: "TBL-$80CA idx115(k123=state $79)(@phys$81B2 字确) handler(snd$4e+TBL-9C59 位置+装态 $38)：guard→JSR 已证 $A026+JSR 已证 $C006(#$4e)+$92,x=#$70+$9b,x=#$00+$044a,x=#2；Y=X<<1 读 TBL-9C59[Y]/[Y+1]→$ad/$b6,x(Y0 对=A3 B5 与代码字节重叠 quirk 属实)；$77,x=TBL-9C63[X]−$00f5(SEC)/$80,x=#4−借位；A=#$38 JSR 已证 $A370；$c7,x&=#$7f；RTS。span 尾并 [9c59,9c7f)=TBL-9C59[10B](读点@$9c3c/$9c41)+TBL-9C63[10B](读点@$9c46)+REC-9C6A(state $38 prog$9c6a/rec$9c75) 沿先例。四带 0 观测。体逐字节合。b261 全符。",
};
const state7a_relay_9c7f = {
  name: "state7a_relay_9c7f", entryPhys: 0x09c7f, spans: [[0x09c7f, 0x09cec]],
  doc: "TBL-$80CA idx116(k124=state $7a)(@phys$81B4 字确) handler(装态 $39+朝向取负)：guard→JSR 已证 $A026+$0325,x=#$10+$032d,x=#$80+$0063,x=#$00；$030f,x≥$80(BCC 退)→$0063,x=#$80+JSR 已证 $C006(#$2e)+$4a,x|=#$80；共同 LDA #$39 JSR 已证 $A370(注：$39 换态在 prog$9ce3 记录后由派发执行)；$031d,x−=$032d,x、$0325,x−=$0335,x；BPL→$0316,x=差值；负支 PHA、$030f,x=#$40 且 $0063,x 非负覆写 #$C0(两支分向补注)、PLA、$0316,x=(A^$ff)+1；尾 JSR 已证 $9E38；RTS。span 尾并 [9ce3,9ce8)=REC-9CE3。四带 0 观测。体逐字节合。b261 全符。",
};
const state7b_relay_9cec = {
  name: "state7b_relay_9cec", entryPhys: 0x09cec, spans: [[0x09cec, 0x09d0d]],
  doc: "TBL-$80CA idx117(k125=state $7b)(@phys$81B6 字确) handler(snd$23+$3a 中继)：guard→JSR 已证 $A026+JSR 已证 $C006(#$23)；A=#$3a JSR 已证 $A370；$43,x&$7F==0→$4a,x=#$00；RTS。岛 [9d08,9d0d)=REC-9D08(state $3a prog$9d08/rec$9d0b)。四带 0 观测。体逐字节合。b261 全符。",
};
const state7c_countdown_9d0d = {
  name: "state7c_countdown_9d0d", entryPhys: 0x09d0d, spans: [[0x09d0d, 0x09d2b]],
  doc: "TBL-$80CA idx118(k126=state $7c) handler($c7=#8 倒计时→$7e)：guard→JSR 已证 "
      + "$A026(一次性)→$c7,x=#8、$55,x=#4、$4a,x&=$7f；DEC $55,x 归零→$43,x=#$7e；RTS"
      + "。无岛(不换态)。入口=TBL 表对 raw。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const state7d_init_9d2b = {
  name: "state7d_init_9d2b", entryPhys: 0x09d2b, spans: [[0x09d2b, 0x09d46]],
  doc: "TBL-$80CA idx119(k127=state $7d) handler(一次性初始化)：guard→JSR 已证 $A026+"
      + "$0316,x=#$10+$c7,x=#4+$4a,x=#$80+JSR 已证 $A04C；尾 JSR 已证 $9E38；RTS。无岛。"
      + "入口=TBL 表对 raw。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const state7e_pursuit_9d46 = {
  name: "state7e_pursuit_9d46", entryPhys: 0x09d46, spans: [[0x09d46, 0x09d96]],
  doc: "TBL-$80CA idx120(k128=state $7e)(@phys$81BC 字确) handler(伙伴距离追踪 ±4+尾跳 $3f)：guard→JSR 已证 $A026(一次性)→$032d,x=#$00+$0325,x=#$fa+$4a,x=#$80；Y=$044a,X→Y=$0454,Y：16 位 $0077,Y:$0080,Y−$77,x:$80,x(首位 SBC 无 SEC——C 沿 guard BMI 未变 C 恒 1，正常态字节等效 SEC，quirk 注记)；BEQ 同高跳过；正支 +=$04(16 位带进)、负支 −=$04；JSR 已证 $A359；A=#$3f JMP 已证 $9FBF@9d93。岛 [9d96,9d9b)=REC-9D96(state $3f prog$9d96/rec$9d99)。四带 0 观测。体逐字节合。b261 全符。",
};
const state79_7c_noop_9d9b = {
  name: "state79_7c_noop_9d9b", entryPhys: 0x09d9b, spans: [[0x09d9b, 0x09d9c]],
  doc: "TBL-$80CA idx121-124(k129-132=state $79-$7c 四槽共享，TBL 实读权威，idx121@phys$81C0 字确) handler=空操作 RTS@9d9b(挂起态占位)。四带 0 观测。b261 全符。",
};
/* b83 收尾：TBL-$80CA 派发域收口批。派发口径(八十一批勘正+本批复核)：
 * 表槽 k=state−8 ⇒ k133=state $85、k134=state $86(state&$7f 后仍走 k133/134
 * 表对，$80AD asl 丢 bit7 所致)；k128-132($9d46/$9d9b×4)已随 b82；k135($9dbb)
 * =entities clear_visible_bits。此后 log$9385-$9dbc 全窗闭环。 */
const state78_79_init_9d9c = {
  name: "state78_79_init_9d9c", entryPhys: 0x09d9c, spans: [[0x09d9c, 0x09db5]],
  doc: "TBL-$80CA idx125(k133=state $85，&$7f 别名态)(@phys$81C8 字确) handler(一次性初始化)：guard→JSR 已证 $A026+$0316,x=#$09+$4a,x|=#$80；尾 JSR 已证 $9E38+$9DFD；RTS@9db4(旧注 fallthrough 界 $9db4/$9db5 之间属实，$9db5 起他员 LDA#0)。span 头并 [9d96,9d9c) 已随 b82 REC-9D96 窗。四带 0 观测。体逐字节合。b261 全符。",
};
const state7a_7e_clear_9db5 = {
  name: "state7a_7e_clear_9db5", entryPhys: 0x09db5, spans: [[0x09db5, 0x09dbb]],
  doc: "TBL-$80CA idx126(k134=state $86，&$7f 别名态) handler($3c/$4a 清零)：$3c,x=0、$4a,x=0"
      + "(无 guard 直落)；界于 k135=$9dbb(=已证 entities clear_visible_bits)之前。入口"
      + "=TBL 表对 raw。 "
      + "体逐字节合、表对/入口复核字确。b250 全符。",
};
/* b84 热微段批②(statesvc)：bank5 log$84FB-$8528 残段(计算派发落点)。 */
const slot_flag20_reset_8503 = {
  name: "slot_flag20_reset_8503", entryPhys: 0x14503, spans: [[0x14503, 0x14529]],
  doc: "$0728,x=#$80 直写——勘：旧注写作 $80 或置号之误，体字节 LDA#$80/STA 系赋值；$0730,x=#$00；X≥$04 "
      + "BCS@$850F 跳入他窗 attr_flush_four（界外）；$0730|$0731|$0732|$0733 四字节 OR==0 → $07FE &=#$FD"
      + "（清 bit1 写回）——勘：旧注『→他窗支』不实，此腿系体内清位，两腿汇 SEC/RTS@$8527（置载位出参未记）；"
      + "≠0 → 直落 SEC/RTS。span 头并 [144FB,14503) 静态尾 LDA $0784,x→$01/LDY#$00/RTS 字确（da65 残块"
      + "沿 span 吞并先例）。入口——勘：旧注『静态无 JSR』不实：JSR 恰 1 站 $809A∈spawn_dispatch_8026"
      + "（热 7170 含计算派发动态直入）。b228 勘。",
};

module.exports = makeDomain("statesvc",
  [slot_stream_arm_8c86, state11_relay_8cfa, state12_relay_8d0e,
   state15_init_8d91, state16_relay_flip_8dc2, state19_stream_8dee,
   state17_relay_8e14, state18_gate_8e32, knockback_state19_8e4c,
   state1a_relay_snd_8e6d, state18_drain_8e90, jmp_state12_8ed5,
   state1b_relay_flip_8ed8, stream_pair_select_8f05,
   rts_tail_9f49, rts_tail_9f63, rts_tail_9f7d, rts_tail_9f97, rts_tail_9fbe,
   rts_tail_a289, dist_sweep_init_a2a9, dist_sweep_body_a2af,
   dist60_clear_a319, obj_gate_cond_a329, slot_param_call_a338,
   slot_rec_copy_pair_a34c, slot_diff_bump_a359, state_transition_a370,
   init18_snd_timer_8d24, state13_flip_8d49, state14_gate_8d80,
   anim7_timer_86b2, anim8_timer_86d7, anim7_relay18_86fa,
   anim8_relay18_871d, anim9_hold_8740,
   state1c1d_sel_8f51, state1e_pairlink_8f72, state41_arm24_8fd6,
   state10_watch24_8feb, pairrespawn_9004,
   anim6_timer_866b, anim5_latch_8693, state26_gate_876b,
   pose7scale_a_87bf, pose7scale_b_8803, pose7scale_c_8838,
   pose7scale_d_886d, pose7_bfstate_889d, pose7_refresh2_88ff,
   pose7_timer_8932, pose7_timer_b_896c, pose7_timer_c_89a6,
   pose7_clear_89e0, state8_watch39_8a06, partner_load_a22b,
   slot_reset_motion_8a51, slot_service_main_8a5d, slot_anim_watch_8b31,
   slot_snd_statec_8b89, slot_snd_statee_8bfe, slot_stateb_clear_8c49,
   slot_snd_statee2_8c63, slot_state49_8bdf,
   state1f_relay_90aa, state4c_crawl_90c1, stream_dual_load_9129,
   state21_relay_9170, state22_shift14_9182, state23_callpair_91c4,
   state24_tailjmp_91fa, state25_init_921f, state06_watch_9247,
   state26_walk16_925b, partner_reset_92c4, state28_partnerlock_9321,
   state4f_timer_9385, state50_handoff_9423, state51_handoff_94a7,
   state52_release_9518, state53_flag_setter_95a1, state54_reset_9617,
   state55_release_9659, screen_edge_clamp_96df, partner_gate_table_978a,
   state58_arm_97cb, state59_relay_97fb,
   state5a_relay_9823, state5b_countdown_985d, state5c_relay_9878,
   state5d_arm_9896, state5e_relay_98c0, state5f_partner_98f3,
   state60_65_countdown_9933, state66_relay_9970, state67_relay_99c3,
   state68_init_99eb, state69_arm_9a02,
   state70_snd_9a31, state71_snd_9a7d, state72_table_9a9e,
   state73_snd_9aed, state74_snd_9b12, state75_relay_9b2f,
   state76_relay_9b6b, state77_init_9b9b, state78_arm_9bf2,
   state79_pos_9c20, state7a_relay_9c7f, state7b_relay_9cec,
   state7c_countdown_9d0d, state7d_init_9d2b, state7e_pursuit_9d46,
   state79_7c_noop_9d9b,
   state78_79_init_9d9c, state7a_7e_clear_9db5,
   slot_flag20_reset_8503],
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
    0x0a289: makeShell(()=>R.gen[0x0a289], 0x0a289, rts_tail_a289.spans, "__idio_0a289"),
    0x0a2a9: makeShell(()=>R.gen[0x0a2a9], 0x0a2a9, dist_sweep_init_a2a9.spans, "__idio_0a2a9"),
    0x0a2af: makeShell(()=>R.gen[0x0a2af], 0x0a2af, dist_sweep_body_a2af.spans, "__idio_0a2af"),
    0x0a319: makeShell(()=>R.gen[0x0a319], 0x0a319, dist60_clear_a319.spans, "__idio_0a319"),
    0x0a329: makeShell(()=>R.gen[0x0a329], 0x0a329, obj_gate_cond_a329.spans, "__idio_0a329"),
    0x0a338: makeShell(()=>R.gen[0x0a338], 0x0a338, slot_param_call_a338.spans, "__idio_0a338"),
    0x0a34c: makeShell(()=>R.gen[0x0a34c], 0x0a34c, slot_rec_copy_pair_a34c.spans, "__idio_0a34c"),
    0x0a359: makeShell(()=>R.gen[0x0a359], 0x0a359, slot_diff_bump_a359.spans, "__idio_0a359"),
    0x0a370: makeShell(()=>R.gen[0x0a370], 0x0a370, state_transition_a370.spans, "__idio_0a370"),
    0x08d24: makeShell(()=>R.gen[0x08d24], 0x08d24, init18_snd_timer_8d24.spans, "__idio_08d24"),
    0x08d49: makeShell(()=>R.gen[0x08d49], 0x08d49, state13_flip_8d49.spans, "__idio_08d49"),
    0x08d80: makeShell(()=>R.gen[0x08d80], 0x08d80, state14_gate_8d80.spans, "__idio_08d80"),
    0x086b2: makeShell(()=>R.gen[0x086b2], 0x086b2, anim7_timer_86b2.spans, "__idio_086b2"),
    0x086d7: makeShell(()=>R.gen[0x086d7], 0x086d7, anim8_timer_86d7.spans, "__idio_086d7"),
    0x086fa: makeShell(()=>R.gen[0x086fa], 0x086fa, anim7_relay18_86fa.spans, "__idio_086fa"),
    0x0871d: makeShell(()=>R.gen[0x0871d], 0x0871d, anim8_relay18_871d.spans, "__idio_0871d"),
    0x08740: makeShell(()=>R.gen[0x08740], 0x08740, anim9_hold_8740.spans, "__idio_08740"),
    0x08f51: makeShell(()=>R.gen[0x08f51], 0x08f51, state1c1d_sel_8f51.spans, "__idio_08f51"),
    0x08f72: makeShell(()=>R.gen[0x08f72], 0x08f72, state1e_pairlink_8f72.spans, "__idio_08f72"),
    0x08fd6: makeShell(()=>R.gen[0x08fd6], 0x08fd6, state41_arm24_8fd6.spans, "__idio_08fd6"),
    0x08feb: makeShell(()=>R.gen[0x08feb], 0x08feb, state10_watch24_8feb.spans, "__idio_08feb"),
    0x09004: makeShell(()=>R.gen[0x09004], 0x09004, pairrespawn_9004.spans, "__idio_09004"),
    0x0866b: makeShell(()=>R.gen[0x0866b], 0x0866b, anim6_timer_866b.spans, "__idio_0866b"),
    0x08693: makeShell(()=>R.gen[0x08693], 0x08693, anim5_latch_8693.spans, "__idio_08693"),
    0x0876b: makeShell(()=>R.gen[0x0876b], 0x0876b, state26_gate_876b.spans, "__idio_0876b"),
    0x087bf: makeShell(()=>R.gen[0x087bf], 0x087bf, pose7scale_a_87bf.spans, "__idio_087bf"),
    0x08803: makeShell(()=>R.gen[0x08803], 0x08803, pose7scale_b_8803.spans, "__idio_08803"),
    0x08838: makeShell(()=>R.gen[0x08838], 0x08838, pose7scale_c_8838.spans, "__idio_08838"),
    0x0886d: makeShell(()=>R.gen[0x0886d], 0x0886d, pose7scale_d_886d.spans, "__idio_0886d"),
    0x0889d: makeShell(()=>R.gen[0x0889d], 0x0889d, pose7_bfstate_889d.spans, "__idio_0889d"),
    0x088ff: makeShell(()=>R.gen[0x088ff], 0x088ff, pose7_refresh2_88ff.spans, "__idio_088ff"),
    0x08932: makeShell(()=>R.gen[0x08932], 0x08932, pose7_timer_8932.spans, "__idio_08932"),
    0x0896c: makeShell(()=>R.gen[0x0896c], 0x0896c, pose7_timer_b_896c.spans, "__idio_0896c"),
    0x089a6: makeShell(()=>R.gen[0x089a6], 0x089a6, pose7_timer_c_89a6.spans, "__idio_089a6"),
    0x089e0: makeShell(()=>R.gen[0x089e0], 0x089e0, pose7_clear_89e0.spans, "__idio_089e0"),
    0x08a06: makeShell(()=>R.gen[0x08a06], 0x08a06, state8_watch39_8a06.spans, "__idio_08a06"),
    0x08a51: makeShell(()=>R.gen[0x08a51], 0x08a51, slot_reset_motion_8a51.spans, "__idio_08a51"),
    0x08a5d: makeShell(()=>R.gen[0x08a5d], 0x08a5d, slot_service_main_8a5d.spans, "__idio_08a5d"),
    0x08b31: makeShell(()=>R.gen[0x08b31], 0x08b31, slot_anim_watch_8b31.spans, "__idio_08b31"),
    0x08b89: makeShell(()=>R.gen[0x08b89], 0x08b89, slot_snd_statec_8b89.spans, "__idio_08b89"),
    0x08bfe: makeShell(()=>R.gen[0x08bfe], 0x08bfe, slot_snd_statee_8bfe.spans, "__idio_08bfe"),
    0x08c49: makeShell(()=>R.gen[0x08c49], 0x08c49, slot_stateb_clear_8c49.spans, "__idio_08c49"),
    0x08c63: makeShell(()=>R.gen[0x08c63], 0x08c63, slot_snd_statee2_8c63.spans, "__idio_08c63"),
    0x08bdf: makeShell(()=>R.gen[0x08bdf], 0x08bdf, slot_state49_8bdf.spans, "__idio_08bdf"),
    0x090aa: makeShell(()=>R.gen[0x090aa], 0x090aa, state1f_relay_90aa.spans, "__idio_090aa"),
    0x090c1: makeShell(()=>R.gen[0x090c1], 0x090c1, state4c_crawl_90c1.spans, "__idio_090c1"),
    0x09129: makeShell(()=>R.gen[0x09129], 0x09129, stream_dual_load_9129.spans, "__idio_09129"),
    0x09170: makeShell(()=>R.gen[0x09170], 0x09170, state21_relay_9170.spans, "__idio_09170"),
    0x09182: makeShell(()=>R.gen[0x09182], 0x09182, state22_shift14_9182.spans, "__idio_09182"),
    0x091c4: makeShell(()=>R.gen[0x091c4], 0x091c4, state23_callpair_91c4.spans, "__idio_091c4"),
    0x091fa: makeShell(()=>R.gen[0x091fa], 0x091fa, state24_tailjmp_91fa.spans, "__idio_091fa"),
    0x0921f: makeShell(()=>R.gen[0x0921f], 0x0921f, state25_init_921f.spans, "__idio_0921f"),
    0x09247: makeShell(()=>R.gen[0x09247], 0x09247, state06_watch_9247.spans, "__idio_09247"),
    0x0925b: makeShell(()=>R.gen[0x0925b], 0x0925b, state26_walk16_925b.spans, "__idio_0925b"),
    0x092c4: makeShell(()=>R.gen[0x092c4], 0x092c4, partner_reset_92c4.spans, "__idio_092c4"),
    0x09321: makeShell(()=>R.gen[0x09321], 0x09321, state28_partnerlock_9321.spans, "__idio_09321"),
    0x09385: makeShell(()=>R.gen[0x09385], 0x09385, state4f_timer_9385.spans, "__idio_09385"),
    0x09423: makeShell(()=>R.gen[0x09423], 0x09423, state50_handoff_9423.spans, "__idio_09423"),
    0x094a7: makeShell(()=>R.gen[0x094a7], 0x094a7, state51_handoff_94a7.spans, "__idio_094a7"),
    0x09518: makeShell(()=>R.gen[0x09518], 0x09518, state52_release_9518.spans, "__idio_09518"),
    0x095a1: makeShell(()=>R.gen[0x095a1], 0x095a1, state53_flag_setter_95a1.spans, "__idio_095a1"),
    0x09617: makeShell(()=>R.gen[0x09617], 0x09617, state54_reset_9617.spans, "__idio_09617"),
    0x09659: makeShell(()=>R.gen[0x09659], 0x09659, state55_release_9659.spans, "__idio_09659"),
    0x096df: makeShell(()=>R.gen[0x096df], 0x096df, screen_edge_clamp_96df.spans, "__idio_096df"),
    0x0978a: makeShell(()=>R.gen[0x0978a], 0x0978a, partner_gate_table_978a.spans, "__idio_0978a"),
    0x097cb: makeShell(()=>R.gen[0x097cb], 0x097cb, state58_arm_97cb.spans, "__idio_097cb"),
    0x097fb: makeShell(()=>R.gen[0x097fb], 0x097fb, state59_relay_97fb.spans, "__idio_097fb"),
    0x009823: makeShell(()=>R.gen[0x009823], 0x009823, state5a_relay_9823.spans, "__idio_009823"),
    0x00985d: makeShell(()=>R.gen[0x00985d], 0x00985d, state5b_countdown_985d.spans, "__idio_00985d"),
    0x009878: makeShell(()=>R.gen[0x009878], 0x009878, state5c_relay_9878.spans, "__idio_009878"),
    0x009896: makeShell(()=>R.gen[0x009896], 0x009896, state5d_arm_9896.spans, "__idio_009896"),
    0x0098c0: makeShell(()=>R.gen[0x0098c0], 0x0098c0, state5e_relay_98c0.spans, "__idio_0098c0"),
    0x0098f3: makeShell(()=>R.gen[0x0098f3], 0x0098f3, state5f_partner_98f3.spans, "__idio_0098f3"),
    0x009933: makeShell(()=>R.gen[0x009933], 0x009933, state60_65_countdown_9933.spans, "__idio_009933"),
    0x009970: makeShell(()=>R.gen[0x009970], 0x009970, state66_relay_9970.spans, "__idio_009970"),
    0x0099c3: makeShell(()=>R.gen[0x0099c3], 0x0099c3, state67_relay_99c3.spans, "__idio_0099c3"),
    0x0099eb: makeShell(()=>R.gen[0x0099eb], 0x0099eb, state68_init_99eb.spans, "__idio_0099eb"),
    0x009a02: makeShell(()=>R.gen[0x009a02], 0x009a02, state69_arm_9a02.spans, "__idio_009a02"),
    0x009a31: makeShell(()=>R.gen[0x009a31], 0x009a31, state70_snd_9a31.spans, "__idio_009a31"),
    0x009a7d: makeShell(()=>R.gen[0x009a7d], 0x009a7d, state71_snd_9a7d.spans, "__idio_009a7d"),
    0x009a9e: makeShell(()=>R.gen[0x009a9e], 0x009a9e, state72_table_9a9e.spans, "__idio_009a9e"),
    0x009aed: makeShell(()=>R.gen[0x009aed], 0x009aed, state73_snd_9aed.spans, "__idio_009aed"),
    0x009b12: makeShell(()=>R.gen[0x009b12], 0x009b12, state74_snd_9b12.spans, "__idio_009b12"),
    0x009b2f: makeShell(()=>R.gen[0x009b2f], 0x009b2f, state75_relay_9b2f.spans, "__idio_009b2f"),
    0x009b6b: makeShell(()=>R.gen[0x009b6b], 0x009b6b, state76_relay_9b6b.spans, "__idio_009b6b"),
    0x009b9b: makeShell(()=>R.gen[0x009b9b], 0x009b9b, state77_init_9b9b.spans, "__idio_009b9b"),
    0x009bf2: makeShell(()=>R.gen[0x009bf2], 0x009bf2, state78_arm_9bf2.spans, "__idio_009bf2"),
    0x009c20: makeShell(()=>R.gen[0x009c20], 0x009c20, state79_pos_9c20.spans, "__idio_009c20"),
    0x009c7f: makeShell(()=>R.gen[0x009c7f], 0x009c7f, state7a_relay_9c7f.spans, "__idio_009c7f"),
    0x009cec: makeShell(()=>R.gen[0x009cec], 0x009cec, state7b_relay_9cec.spans, "__idio_009cec"),
    0x009d0d: makeShell(()=>R.gen[0x009d0d], 0x009d0d, state7c_countdown_9d0d.spans, "__idio_009d0d"),
    0x009d2b: makeShell(()=>R.gen[0x009d2b], 0x009d2b, state7d_init_9d2b.spans, "__idio_009d2b"),
    0x009d46: makeShell(()=>R.gen[0x009d46], 0x009d46, state7e_pursuit_9d46.spans, "__idio_009d46"),
    0x009d9b: makeShell(()=>R.gen[0x009d9b], 0x009d9b, state79_7c_noop_9d9b.spans, "__idio_009d9b"),
    0x009d9c: makeShell(()=>R.gen[0x009d9c], 0x009d9c, state78_79_init_9d9c.spans, "__idio_009d9c"),
    0x009db5: makeShell(()=>R.gen[0x009db5], 0x009db5, state7a_7e_clear_9db5.spans, "__idio_009db5"),
    0x14503: makeShell(()=>R.gen[0x14503], 0x14503, slot_flag20_reset_8503.spans, "__idio_14503"),
    0x0a22b: makeShell(()=>R.gen[0x0a22b], 0x0a22b, partner_load_a22b.spans, "__idio_0a22b"),
  });
const R=module.exports;
