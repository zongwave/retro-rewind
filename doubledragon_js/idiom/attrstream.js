"use strict";
/* idiom 域模块（G2 地道层）— attrstream：玩家/对象槽记录（$0720..$07CE 页07
 * 记录表）的属性字节流与标志位处理族。族内例程以 X=槽号、A=属性/命令字节为
 * 约定接口，统一经 JSR/JMP $8834（player_cmd_dispatch 已证体的内部发射点）
 * 把 A 发射进槽属性表；区间 phys$14529-$14831 按入口连续分区、互不重叠，
 * $146F4-$146FC 为表数据不属任何例程。跨例程 JSR/JMP 出 span 由派发续跑。 */
const {makeShell, makeDomain}=require("./shell.js");

// $8529：BIT $07FE V=1→跳尾；X 先改写为 X&3（旧注未记），$0730,X&3==0→跳尾；
// 否则 Y=4(X&3) 把 $07CE,y 起 4 字节逐一 JSR $8834 发射，LDX $0738（玩家槽）
// 清 $0728[$0738]；公共尾 $855E 也 LDX $0738 后 STA $0720[$0738]（V=1 路径
// A=$07FE 原值、空槽路径 A=0、正常路径 A=0），SEC 返回。
const attr_flush_four = {
  name: "attr_flush_four",
  entryPhys: 0x14529,
  spans: [[0x14529, 0x14566]],
  doc: "BIT $07FE V=1 或 $0730[X&3]==0 跳过；否则 Y=4(X&3) 发射 $07CE,y 起 4 字节（JSR $8834×4）后 LDX $0738 清 $0728/$0720 于玩家槽 [$0738]（非入参 x，b188 勘正），C=1 返回。跳过路径亦写 $0720[$0738]（V=1 时=A=$07FE）。X 先归约为 X&3。",
};

// $8566：流字节 LDA ($00),X（基址 $00:$01 变址间址，非 ($00),y）→$078C,x，
// flag $0730,x |= #$02，INY，C=0。
const attr_byte_store = {
  name: "attr_byte_store",
  entryPhys: 0x14566,
  spans: [[0x14566, 0x14576]],
  doc: "存 A=(($00)+X)→$078C,x 并置 $0730,x bit1(#$02)，INY C=0 RTS。b188 勘正寻址=($00),X 变址间址（旧注 ($00),y 误）。",
};

// $8576：三连 LDA ($00),X→$07C5/$07C2/$07CB,x，flag |= #$10；每字节后 INY
// （净 +3，但载荷读取与 Y 无关——Y 仅净效应步进）。
const attr_triple_store = {
  name: "attr_triple_store",
  entryPhys: 0x14576,
  spans: [[0x14576, 0x14592]],
  doc: "三个流字节 A=(($00)+X) 分存 $07C5/$07C2/$07CB,x，置 $0730,x bit4(#$10)，INY×3 C=0 RTS。b188 勘正寻址=($00),X 变址间址。",
};

// $8592：$0730,x |= #$10。
const flag_set_bit4 = {
  name: "flag_set_bit4",
  entryPhys: 0x14592,
  spans: [[0x14592, 0x1459C]],
  doc: "槽 flag $0730,x 置 bit4，C=0 RTS。",
};

// $859C：$0730,x &= #$EF。
const flag_clr_bit4 = {
  name: "flag_clr_bit4",
  entryPhys: 0x1459C,
  spans: [[0x1459C, 0x145A6]],
  doc: "槽 flag $0730,x 清 bit4，C=0 RTS。",
};

// $85A6：按 $0728,x 六个位（80/40/20/08/04/10）依次链发对应处理子程
// （$86D0/$8749/$8789/$875A/$86C5/$8712，callee 体全在 span 外；本 span 内
//  JSR 返回后续测下一位——b206 复核链形），末尾清 $0728,x。
const flag_bit_chain = {
  name: "flag_bit_chain",
  entryPhys: 0x145A6,
  spans: [[0x145A6, 0x145E8]],
  doc: "$0728,x 位 80/40/20/08/04/10 链式派发六族处理子程后清 $0728,x。",
};

// —— 槽 2/3 流插值发射器（$85E8，b177 对照 ph$145E8-$146B7 全 span 通读重写）——
// 入口守卫：仅槽 2/3 可入（X<2 RTS；X==3 落穿 $85F1 先 DEX 改槽 2——与
// attr_index_store 的槽 3 回退同惯例）；$07B9,x==0（流空闲）RTS。
// $Y=$07B9,x 实为"模式+流游标"双职寄存器（勘正旧注仅称尾拍标志）：
//   $00:$01=$07B6,x:$07B3,x 流基址；模式=Y&$7F，bit7=流挂起/终止位。
//   模式 0=正向累加：$07B0,x += ($00)+（X=0 即游标 0 槽），DEC $07BC,x 倒计时，
//     非 0→$8682 发射尾；归零→游标 +2 续读；
//   模式 2=取小：$07B0,x=min(流值[游标-1],$07B0,x)，$07B9,x|=bit7（挂起）；
//   模式 1=直写：$07B0,x=流值[游标-1]，转公共尾 $8664；
//   bit7 支=带符号累加钳位：正溢出钳 $FF+置挂起清零下拍、负溢出钳 $00。
// 公共尾 $8664：$07B9,x←Y(游标回写)；$07BC,x←流值[游标+1]（倒计时重载——旧注
//   未记）；为 0 则取流值[游标]：0→清 $07B9,x（流完成），非 0→置挂起位。
// $8682 发射段（勘正旧注"回读玩家 $07A8/$0764 修正"过于笼统）：X←$0738（当前
//   玩家槽），若 $0730,x bit2 置位再叠 $07A8,x；$03=$0764,x−1+$07A8,x(条件)，
//   $02=插值结果 $07B0,x → JSR $88DD（出 span）；结果 $02 经 3×LSR（=$02>>3）
//   并入 $07ce[2*$0738] 的低 nibble（AND #$F0|ORA），JMP $8834（player_cmd_dispatch
//   域 RAM 向量发射）。
const slot_stream_interp = {
  name: "slot_stream_interp",
  entryPhys: 0x145E8,
  spans: [[0x145E8, 0x146B8]],
  doc: "槽2/3 流插值：$07B9,x=模式+游标双职(模式0累加/1直写/2取小/bit7挂起)，$07BC,x 倒计时+尾段重载；结果>>3 并入 $07ce 命令低 nibble 后 JMP $8834 发射。b177 全 span 对拍。",
};

// $86B8：X=3 时改用 X-1 槽，A→$07B9,x（尾拍标志写入公共尾）。
const attr_index_store = {
  name: "attr_index_store",
  entryPhys: 0x146B8,
  spans: [[0x146B8, 0x146C5]],
  doc: "槽 3 回退到 2，A→$07B9,x，复原 X RTS（尾拍标志公共写尾）。",
};

// $86C5：读 $07CE,y+1 JSR/JMP $8834 发射。
const attr_pair_tail = {
  name: "attr_pair_tail",
  entryPhys: 0x146C5,
  spans: [[0x146C5, 0x146D0]],
  doc: "取 $07CE,y+1（y=x*4+1）JMP $8834 发射。",
};

// $86D0：清 $0730,x bit7 后三路派发（b187 勘正，旧注 BEQ 落点记错）：
// X&3==2→$8709(attr_emit_80 发 #$80)；X≥4(bcs)→$86E8(attr_hi_emit 发高 4 位)；
// 其余(X<4)→A=#$02 走 $86B8 尾拍。
const attr_hi_or_dispatch = {
  name: "attr_hi_or_dispatch",
  entryPhys: 0x146D0,
  spans: [[0x146D0, 0x146E8]],
  doc: "清 $0730,x bit7 后三路派发：X&3==2→$8709(attr_emit_80)、X≥4→$86E8(发 $07CE,y&$F0)、其余 X<4→A=#$02 经 $86B8 尾拍。b187 勘正：旧注把特槽落点记成 $86B8，实为 $8709；三路口径与 flag_bit7_gate 同构。",
};

// $86E8：Y=4x 重算后发射 $07CE,y 高 4 位（attr_hi_or_dispatch 的 BCS 落点）。
const attr_hi_emit = {
  name: "attr_hi_emit",
  entryPhys: 0x146E8,
  spans: [[0x146E8, 0x146F4]],
  doc: "TXA/ASL/ASL 重算 Y=4x 后 A=$07CE,y&$F0，JMP $8834 尾发射。b187 补 Y=4x 步。",
};

// $86FD：JSR $8736（pair_two 出 span）后发射 #$81。
const attr_pair_81 = {
  name: "attr_pair_81",
  entryPhys: 0x146FD,
  spans: [[0x146FD, 0x14709]],
  doc: "JSR $8736 双字节发射后重算 Y=4x、A=#$81，JMP $8834 尾发射。",
};

// $8709：发射 #$80。
const attr_emit_80 = {
  name: "attr_emit_80",
  entryPhys: 0x14709,
  spans: [[0x14709, 0x14712]],
  doc: "TXA/ASL/ASL 重算 Y=4x 后 A=#$80，JMP $8834 尾发射（attr_hi_or_dispatch BEQ 落点）。b184b 补 Y=4x 步。",
};

// $8712：$0730,x bit7 已置→RTS；否则置 bit7 后三路派发：X&3==2→$86FD(特槽,
// attr_pair_81)；X<4→$872E(attr_pair_jsr)；X≥4→JSR $8736+JMP $876B。
const flag_bit7_gate = {
  name: "flag_bit7_gate",
  entryPhys: 0x14712,
  spans: [[0x14712, 0x1472E]],
  doc: "$0730,x bit7 已置→RTS；未置则置位后三路派发：X&3==2→$86FD、X<4→$872E、X≥4→JSR $8736 双字节发射+JMP $876B 量化发射。b184b 勘正：旧注漏记 X<4 中支。",
};

// $872E：JSR $8736 后 A=#$01 走 $86B8 尾写。
const attr_pair_jsr = {
  name: "attr_pair_jsr",
  entryPhys: 0x1472E,
  spans: [[0x1472E, 0x14736]],
  doc: "JSR $8736 后 A=#$01 JMP $86B8（尾拍标志）。",
};

// $8736：发射 $07CE,y+2（JSR）与 $07CE,y+3（tail JMP $8834）。
const attr_pair_two = {
  name: "attr_pair_two",
  entryPhys: 0x14736,
  spans: [[0x14736, 0x14749]],
  doc: "y=4x+2 起发射 $07CE,y / $07CE,y+1 两字节：首字节 JSR $8834，尾字节 JMP $8834 尾跳转。",
};

// $8749：发射 $07CE,y（JSR）与 $07CE,y+1（tail JMP $8834）。
const attr_pair_one = {
  name: "attr_pair_one",
  entryPhys: 0x14749,
  spans: [[0x14749, 0x1475A]],
  doc: "发射 $07CE,y/$07CE,y+1 两字节（y=x*4 起）。",
};

// $875A：非特槽且 $0730,x bit7 置位时落入 $876B（出 span）；否则按符号返回。
const attr_or30_cond = {
  name: "attr_or30_cond",
  entryPhys: 0x1475A,
  spans: [[0x1475A, 0x1476B]],
  doc: "放行三门=（X&3)≠2 且 X≥4 且 $0730,x bit7=1→落 $876B 量化发射；任一不满足→RTS（b183 前置批未记方向，本批定死：bit7 置位才发射）。",
};

// $876B：A=(($0764,x>>3)&$0F)|$30 暂存；**副作用** $07CE,y &= $F0（低 4 位
// 清零写回 RAM）；A=暂存值|$07CE,y 后 JMP $8834 发射（高 4 位来自 $07CE,y，
// bit5/bit4 恒置，低 4 位=量化值）。b187 勘正方向+写回副作用。
const attr_or30_emit = {
  name: "attr_or30_emit",
  entryPhys: 0x1476B,
  spans: [[0x1476B, 0x14789]],
  doc: "A=(($0764,x>>3)&$0F)|$30 暂存；$07CE,y &= $F0 写回 RAM（清低 4 位副作用）；A=暂存|$07CE,y 后 JMP $8834 发射。b187 勘正：发射字节高 4 位来自 $07CE,y、低 4 位来自量化值（旧注方向反），且漏记写回副作用。",
};

// $8789：指针发射三分支：(X&3)!=3→落 $87C3(objptr_lookup_emit 入口)；X==3→
// $02:$03=$07EE:$07EF 表基，Y=$0754,x*4 读 ($02),X 三字节（低→$07B5、次→$07B8
// 缓存），第三字节回 $8797 尾发射；X&3==3 且 X!=3（即 X==7）→直读 $0754,x 仅
// 走尾。尾 $8797=PHA，Y=4x+2，PLA，JMP $8834 发射 $07CE,y+2。
const objptr_emit = {
  name: "objptr_emit",
  entryPhys: 0x14789,
  spans: [[0x14789, 0x147C3]],
  doc: "三分支：(X&3)!=3→落 $87C3；X==3→$07EE:$07EF 表基+$0754,x*4 读 3 字节（$07B5/$07B8 缓存前两）；X==7→尾步直发；尾 $8797 以 Y=4x+2 发 $07CE,y+2。b188 勘正：旧注 #$02 尾拍支不存在（系 $86D0 幻影），且漏 (X&3) 门与 X==7 变体。",
};

// $87C3：X≥4→$02=纯 $075C,x 页=$0754,x；X<4→按 $07BF,x 符号 $02=$075C,x±（负
// 走 SBC 页借位）；页 &= $3F 索引双表：$00:$01=$8939,Y 高字节表、$00=$88F8,Y
// （16 位 LE 项，$88F9,Y 为高）。$02==0 跳归一化；否则 $03=$00−$88F9,Y →JSR
// $88DD（定点乘 $02=($02*$03)>>8），再 $00:$01 −= $02。发射：Y=4x+2，JSR $8834
// 发 $00，INY 后 $07CC,y+3 bit7 置→RTS；否则 CMP $07CE,y+3——结果仅作调用方
// 标志（两路皆 RTS），比对供链主判定同/异。
const objptr_lookup_emit = {
  name: "objptr_lookup_emit",
  entryPhys: 0x147C3,
  spans: [[0x147C3, 0x14832]],
  doc: "X≥4 纯偏移/X<4 按 $07BF,x 符号 ±$075C,x；页&$3F 查 $88F8/$8939 双表→$00:$01；$02≠0 时 JSR $88DD 归一化并扣回；Y=4x+2 发射 $00，尾比对 $07CC,y+3 bit7 门+$07CE,y+3（仅设标志两路皆 RTS）。b188 补 X≥4 支与比对语义。",
};

// —— 第二十八批（2026-12-02）：bank7 $CE63 属性行填充环 + $C595 单 RTS ——
// bank7 $CE63：按 $1C 初值 X 递减调 JSR $CEE0 逐列填充；一轮完 DEC $1B，非零
// 回 $CE63 再填一行；行尽 JSR $CE9D 后 JMP $CDC6（出界派发）。
const attr_fill_row_loop_ce63 = {
  name: "attr_fill_row_loop_ce63",
  entryPhys: 0x1ce63,
  spans: [[0x1ce63, 0x1ce75]],
  doc: "属性表行填充双环：X=$1C 递减 JSR $CEE0；DEC $1B 回环续行；行尽 JSR $CE9D→JMP $CDC6 出界。",
};
const rts_c595 = {
  name: "rts_c595",
  entryPhys: 0x1c595,
  spans: [[0x1c595, 0x1c596]],
  doc: "单字节 RTS——$C596 扫描头族的空支落点。",
};

// —— 第二十九批（2026-12-02）：bank7 $CEE0 列发射（$CE63 双环 JSR 正主） ——
// bank7 $CEE0：$2C&3≠3 或 $2B<$C0 → 直接出界落已证 $CF14（PPU 写）；否则列发射：
// PHA 存 $19 与 Y（b189 勘正：非 A），$19=$2B−$C0（$2C≠#$23 时再 +$40），
// $05bd+$19 ← $1A，复原 Y/$19 后 RTS。
const attr_col_emit_cee0 = {
  name: "attr_col_emit_cee0",
  entryPhys: 0x1cee0,
  spans: [[0x1cee0, 0x1cf14]],
  doc: "列发射：$2C&3==3 且 $2B>=$C0 时写 $05bd[$2B−$C0(+#$40 若 $2C≠#$23)]=$1A；两早退支出界落已证 $CF14；PHA/PLA 保 $19/Y（非 A，b189 勘正）。",
};

// —— 第三十八批（2026-12-02）：bank7 $C326/$C394 属性影子合并与行几何 ——
// $C326（JSR 点 $C27B/$C305/$C50E/$C580）：TYA PHA 存 Y；Y=#2 取 ($29)+2/+3 → $08:$09
//   源指针。$0D = ($05&1)?0:#$40；$0A = ($06&$F8) + ($07>>2)；$0D ← $0A+$0D。
//   掩码表项 Y = (($06&2)|(($07&2)>>1)) → $0B=$C390,y，$0C=~$0B；
//   两路合并：$0E ← $0B AND ($08),y(y=$0A)；$05BD,y(y=$0D) ← ($0C AND $05BD,y) OR $0E。
//   最后 ($0D&$E0) 与 $05B1 比较，BCS 跳过，否则写 $05B1（记录较左列界）。
//   尾 $C38D PLA TAY RTS；$C390-$C393 为 4 项掩码表（span 外）。
const attr_shadow_merge_c326 = {
  name: "attr_shadow_merge_c326",
  entryPhys: 0x1c326,
  spans: [[0x1c326, 0x1c390]],
  doc: "按 $05 bit0(0→基准 #$40，1→0) 与 $0A=$06&$F8+$07>>2 折算列偏移 $0D；属性源指针：LDY #$02 + ($29),Y 递增两读（记录字节 2/3）→$08:$09——旧注「($29)+2/+3」口径本是正的；b205『同地址两读歧体』勘正系 disph 标签颠倒误判，b207 回滚；掩码表 $C390[($06&$02)|($07&$02)>>1] 取 掩码/~掩码，源字节 AND 掩码 并入影子行单点 $05BD+$0D（旧注「两处」不存在，本体仅一次 STA，b205 勘）；再以 $0D&$E0 取 min 更新列界 $05B1。",
};
// $C394（JSR 点 $C21D）：TXA PHA 存 X；$04 连右移三次；A<$1E 保持原值，否则
//   A−=$1E 且基准 $23←#$30；$24←(#$1D−A)<<1；A+1 与 #$18 比：≥ 保持 $27=#$18/$28=#$00，
//   否则 $27←A、$28←#$18−$27。尾 $C3CD PLA TAX RTS。
const tile_row_geometry_c394 = {
  name: "tile_row_geometry_c394",
  entryPhys: 0x1c394,
  spans: [[0x1c394, 0x1c3d0]],
  doc: "由 $04>>3 算行几何 $23/$24（页基址/偏移）与距 #$18 的余量对 $27/$28；PLA TAX RTS。",
};

module.exports = makeDomain("attrstream",
  [attr_flush_four, attr_byte_store, attr_triple_store, flag_set_bit4, flag_clr_bit4,
   flag_bit_chain, slot_stream_interp, attr_index_store, attr_pair_tail,
   attr_hi_or_dispatch, attr_hi_emit, attr_pair_81, attr_emit_80, flag_bit7_gate,
   attr_pair_jsr, attr_pair_two, attr_pair_one, attr_or30_cond, attr_or30_emit,
   objptr_emit, objptr_lookup_emit,
   attr_fill_row_loop_ce63, rts_c595, attr_col_emit_cee0,
   attr_shadow_merge_c326, tile_row_geometry_c394],
  {
    0x14529: makeShell(()=>AS.gen[0x14529], 0x14529, attr_flush_four.spans, "__idio_8529"),
    0x14566: makeShell(()=>AS.gen[0x14566], 0x14566, attr_byte_store.spans, "__idio_8566"),
    0x14576: makeShell(()=>AS.gen[0x14576], 0x14576, attr_triple_store.spans, "__idio_8576"),
    0x14592: makeShell(()=>AS.gen[0x14592], 0x14592, flag_set_bit4.spans, "__idio_8592"),
    0x1459C: makeShell(()=>AS.gen[0x1459C], 0x1459C, flag_clr_bit4.spans, "__idio_859c"),
    0x145A6: makeShell(()=>AS.gen[0x145A6], 0x145A6, flag_bit_chain.spans, "__idio_85a6"),
    0x145E8: makeShell(()=>AS.gen[0x145E8], 0x145E8, slot_stream_interp.spans, "__idio_85e8"),
    0x146B8: makeShell(()=>AS.gen[0x146B8], 0x146B8, attr_index_store.spans, "__idio_86b8"),
    0x146C5: makeShell(()=>AS.gen[0x146C5], 0x146C5, attr_pair_tail.spans, "__idio_86c5"),
    0x146D0: makeShell(()=>AS.gen[0x146D0], 0x146D0, attr_hi_or_dispatch.spans, "__idio_86d0"),
    0x146E8: makeShell(()=>AS.gen[0x146E8], 0x146E8, attr_hi_emit.spans, "__idio_86e8"),
    0x146FD: makeShell(()=>AS.gen[0x146FD], 0x146FD, attr_pair_81.spans, "__idio_86fd"),
    0x14709: makeShell(()=>AS.gen[0x14709], 0x14709, attr_emit_80.spans, "__idio_8709"),
    0x14712: makeShell(()=>AS.gen[0x14712], 0x14712, flag_bit7_gate.spans, "__idio_8712"),
    0x1472E: makeShell(()=>AS.gen[0x1472E], 0x1472E, attr_pair_jsr.spans, "__idio_872e"),
    0x14736: makeShell(()=>AS.gen[0x14736], 0x14736, attr_pair_two.spans, "__idio_8736"),
    0x14749: makeShell(()=>AS.gen[0x14749], 0x14749, attr_pair_one.spans, "__idio_8749"),
    0x1475A: makeShell(()=>AS.gen[0x1475A], 0x1475A, attr_or30_cond.spans, "__idio_875a"),
    0x1476B: makeShell(()=>AS.gen[0x1476B], 0x1476B, attr_or30_emit.spans, "__idio_876b"),
    0x14789: makeShell(()=>AS.gen[0x14789], 0x14789, objptr_emit.spans, "__idio_8789"),
    0x147C3: makeShell(()=>AS.gen[0x147C3], 0x147C3, objptr_lookup_emit.spans, "__idio_87c3"),
    0x1ce63: makeShell(()=>AS.gen[0x1ce63], 0x1ce63, attr_fill_row_loop_ce63.spans, "__idio_ce63"),
    0x1c595: makeShell(()=>AS.gen[0x1c595], 0x1c595, rts_c595.spans, "__idio_c595"),
    0x1cee0: makeShell(()=>AS.gen[0x1cee0], 0x1cee0, attr_col_emit_cee0.spans, "__idio_cee0"),
    0x1c326: makeShell(()=>AS.gen[0x1c326], 0x1c326, attr_shadow_merge_c326.spans, "__idio_c326"),
    0x1c394: makeShell(()=>AS.gen[0x1c394], 0x1c394, tile_row_geometry_c394.spans, "__idio_c394"),
  });
const AS=module.exports;
