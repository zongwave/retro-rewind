"use strict";
/* idiom 域模块（G2 地道层）— entities：对象/角色坐标计算例程。
 * 由 tools/idiom_gen.js 生成骨架后人工语义化。规则见 shell.js。
 * 验收：tools/routine_equiv.js stage-2（纯解释器 vs 本机整机快照逐位对拍）。
 * 证据：$EA7B 由 $EA59/$EA92 两处 JSR 调用；$EB19 由 $EA7F JSR 调用（gen 标签扫描）。 */
const {makeShell, makeDomain}=require("./shell.js");

// 通用小工具：V 标志置位时对 A 取补码（2's complement），并清 C。
// 观测语义：BIT zp_flag_dir($1B) 的 bit6 作为"方向/翻转"位决定符号处理。
// （子程通常由 object_delta_from_record 内联 JSR 进入，也可独立派发。）
const negate_a_if_flag_set = {
  name: "negate_a_if_flag_set",
  entryPhys: 0x1eb19,
  spans: [[0x1eb19, 0x1eb23]],
  doc: "BIT $1B：bit6 置(V=1)→EOR #$FF+CLC+ADC #1 二补取负且清 C；V=0 直通不动 C（b191 勘正：清 C 仅在取负路）。",
};

// 对象槽位 X 的坐标差计算（$EA7B）。实测命中（编译版 m.frame() 循环）：
//  tape_script 3600 帧 = 外层入口 1,724 次 / 例程内指令 142,288 条；
//  tape_fuzz_long 2 万帧 = 160,294 次 / 13.26M 条 ≈ 已执行指令的 6.5%
//  ——实机玩法热路径，非死代码。
//  1) 第一次取数（b207 复核）：LDY $0C + lda ($2F),Y 间址变址——Y=$0C 即流内偏移；
//     旧注『（$2F,X）变址间址、Y 不参与』系 b191 期 disph 标签颠倒误判，本条回滚；
//     经 negate_a_if_flag_set（BIT $1B V 决定）符号取反；
//  2) 加 $0077,$0080 槽表偏移成带符号 16 位 $1F:$20（A 为负时高位 +$FF 页修正）；
//  3) 减 4、减视口基准 $00D0:$00D1——BMI/BNE 双闸=高字节非零(含负)即 SEC RTS；
//     高字节为 0（结果∈[0,$FF)，lo 不查）则写 $0203,x←低字节 $1F（非 0，b191
//     勘正旧注"恰为零/写0"两处）并继续深度段；
//  4) 基=$0092,$009B + $00AD,$00B6（Y=$1A）+ $13 + 第二次取数 lda ($2F),Y(Y=$0C+1，
//     带符号页修正)，减 $00D2:$00D3；
//  5) 结果须 ≥0 且 ≥$48，写补值 $FF−A 到 $0200,x 且 CLC；其余全部 SEC RTS。
// 输入: X=对象槽, $0C/$1A=索引, $2F/$30=记录指针；输出: $0200,x/$0203,x, A/Z/C。
const object_delta_from_record = {
  name: "object_delta_from_record",
  entryPhys: 0x1ea7b,
  spans: [[0x1ea7b, 0x1eb19], [0x1eb19, 0x1eb23]],
  doc: "对象槽X视口坐标差：实体记录字节+槽位表±视口基准→$0200,x/$0203,x，C=越界标志。",
};

// 玩家槽位调度器（$81B9，$81B7 LDX #$07 落穿进入；无 JSR 标签）：
//   第一段 X=7→4：槽指针 $0730,x/$0728,x 非零则 JSR $8205/$85A6（玩家逐项更新）。
//   BIT $07FE：bit6 置位（暂停类标志）→ BVS 直达 $8204 RTS 跳过第二段。
//   第二段自 $0738 游标递减 BPL 回环：JSR $8852/$85A6/$85E8；$073B 定时器
//   累加溢出 → X=3→0 反查 $0730 槽，命中则 JSR $820B（冻结置位）。
//   $073b += $0739（$0739 是增量），溢出才反查；段二起点 X=3 系段一 CPX #$03 终止时遗留，
//   故段二实跑槽 3..0，且四个 JSR 目标全为已证例程（$8205=slot_timer_expiry_8205、
//   $85A6=flag_bit_chain、$8852=slot_motion_tick、$85E8=slot_stream_interp）。b210 注：名称
//   『player_slot_scheduler』系早期窄化——只有段一（7..4）是玩家/伙伴组。实测热路径：
//   fuzz_long 2 万帧 ≈79k 次入口段执行。
const player_slot_scheduler = {
  name: "player_slot_scheduler",
  entryPhys: 0x141b9,
  spans: [[0x141b9, 0x14205]],
  doc: "每帧两段槽调度：段一 X=7→4（CPX #$03 终止）——$0730,x 非零→JSR 已证 $8205、$0728,x 非零→"
      + "JSR 已证 $85A6；BIT $07fe bit6 置位→BVS 直达 $8204 RTS 跳过段二；段二带着 X=3 起，游标 "
      + "$0738 递减 BPL 回环跑槽 3..0（JSR 已证 $8852/$85A6/$85E8）；尾 $073b += $0739，溢出才 "
      + "X=3→0 反查 $0730,x，命中者 JSR 已证 $820B。入口=$81B7 LDX #$07 落穿。b210 注：段二槽范围 "
      + "与 $0739 增量旧注漏记；名称只覆盖段一。",
};

// 实体记录收集-排序-派发（$E7B4，$E7AE 落穿进入；上游先 JSR $D83E 隐精灵）：
//   1) 收集环 E7B4：按 $0B 扫描槽表 $003C，存活且非 $10 标志的槽号收入 $04,x
//      表（$0D 计数），$0B<7 继续；排空走 JMP $E867（PLA+远返 tail，出 span）。
//   2) 排序 E7DE-E80C：外层 $0b 从 n 递减、内层 $0c 升扫的交换式排序（bubble/
//      selection 混合形态，非严格插入排序——b177 逐句对拍勘正）；键=16 位
//      $0092:$009B[槽]，左键<右键即交换 $04/$05 表项。
//   3) 派发环 E810：槽→$00BF 取 handler 选择，JSR $FF2D（banking 域 far 桥）
//      目标 bank 实为查表 $EB23[$00BF,y<<1]（旧注笼统"经 $FF2D 切 bank"未记
//      bank 来源表——b177 勘正）；读 $8000[$00BF,y<<1] 向量→$2B:$2C，非零且
//      记录字节 $00C7,y≠$7F($7F=空记录哨兵)时，装记录指针 $29:$2A=($2B:$2C)+
//      5*($00C7,y&$7F)（记录 stride=5）并 JSR $E86C（JMPI $002B 计算跳转执行
//      handler）；$00C7,y bit7→$1B。E863 BCS 回环处理下一实体。
const collect_sort_entities = {
  name: "collect_sort_entities",
  entryPhys: 0x1e7b4,
  spans: [[0x1e7b4, 0x1e867]],
  doc: "存活实体收集→按 $0092/$009B 优先级插入排序→经 $FF2D 远桥读 handler 向量并 JSR $E86C 派发。",
};

// 玩家命令向量派发（双入口：$8832 仅 $8828 BMI 命中进入且先 LDA $01 取
//   命令字；$8834=attrstream 发射族"JMP $8834"借用点，A=调用方给定）：
//   STA $07CE,y 写每玩家命令表；三路——X<4 且槽 $0734,x≠0（槽忙）→$8851 RTS
//   （旧注未记）；X<4 且空闲→STY $07F1 整 Y 页号（其后 BEQ 恒真跳尾，AND
//   #$0F 支不触）；X≥4→$07F1←Y&$0F；回读命令字节后 JMP $07F0——RAM 手写
//   tramp 向量，出 span 派发续跑；守卫去抖（$8831 RTS）在 span 外。
const player_cmd_dispatch = {
  name: "player_cmd_dispatch",
  entryPhys: 0x14832,
  spans: [[0x14832, 0x14852]],
  doc: "命令写 $07CE,y 表；槽忙 RTS/空闲 $07F1←整Y/X≥4 $07F1←Y&$0F，回读后 JMP $07F0 RAM 向量执行 handler。双入口 $8832(LDA $01)/$8834(A=调用方)。b191 补三路+忙支 RTS。",
};

// —— 对象脚本解释器（$877B，b177 对照 ph$1077B-$107F8 全 span 通读重写）——
// 前奏（span 外已证 $871F 域）：经 $0359,x 记录装入脚本流指针 $2F:$30 并置 $1F=0
// 后落穿本入口。
// 扫查环（内环头=入口本身 $877B）：opcode=($2F),Y（b207 复核：非 zp,X 变址）；BMI→$87EB 空脚本尾
//   （$19/$1A/$1C=$FF、$1B=opcode&$7F——AND 作用于 A 仍为 opcode，CLC RTS）。
// 勘正旧注两处：
//   ① opcode 两操作数字节每轮都写入 $03AD/$03AE（旧注完全漏掉此副作用，
//      该两处为跨例程消费的操作数锁存，Preserve Uncertainty：消费方未在本 span 钉死）；
//   ② 条件子程按 $1E 值选择：0→$87F9、1→$8825、2→$8862、其余→$889F
//      （旧注"按 $1E 分派四种"未给出映射）。子程调用后 BCS→$87BC 完成尾、
//      BCC→$87B3 步进（该 BCC 为显式同址分支，与落穿等效）。
// 步进：Y+=4（记录 stride=4）、INC $1F、BNE 回环 ⇒ $1F 兼 256 条扫描上限哨兵；
//   注意成功步进路径不检查 BMI，BMI 仅在环头判定；$1F 跨脚本轮不清零，
//   实为"本对象对象流生命周期总扫描数"。
// 完成尾 $87BC：读尾 3 字节→$19/$1A/$1B；$2F:$30←$8B21[$0422<<1]（下一脚本流
//   基址表，$0422 为流选择子）；$1C←($2F),Y @Y=5*$1A+4（b207 寻址复核）；SEC RTS；
//   对照空尾 CLC）。
const object_script_engine = {
  name: "object_script_engine",
  entryPhys: 0x1077b,
  spans: [[0x1077b, 0x107f9]],
  doc: "对象脚本流解释：opcode 及操作数存 $03AD/$03AE，按 $1E 选 4 条件子程(0→$87F9/1→$8825/2→$8862/其他→$889F)，C=1 完成尾切流 SEC；stride4 扫查 $1F 为 256 上限哨兵。",
};

// 近身命中检测（$B276，$B26D 段落穿入；无 JSR 标签）：
//   两段受 $04 门控的距离比较：
//   bit1 段：Δ=($0E:$0F)-($1D:$1E)，$B344 取绝对值；高字节非零或
//     低字节>=$1F 则跳过，否则置 $05 bit1 并把 $19/$1A 槽号写 $03EE/$03E0；
//   bit2 段：Δ=($23:$24)-($08:$09) 与阈值 $25，再比 ($26:$27)-($0B:$0C)
//     与 $28，通过则置 $05 bit2 并镜像记录槽号。
//   收尾：$05&$07==0 → SEC（无命中）否则 CLC，RTS——C=命中标志。
//   span 内嵌辅助子程 $B344（对 $29:$2A 取二补绝对值，RTS）。
const proximity_hit_detect = {
  name: "proximity_hit_detect",
  entryPhys: 0x0b276,
  spans: [[0x0b276, 0x0b35a]],
  doc: "双段门控距离比较（绝对值子程 $B344），命中置 $05 bit1/bit2 并记槽号，C=命中。",
};

// —— 玩家动画帧三连（$821E/$8245/$8263，phys$14xxx bank；互相 JSR 组合）——
// 释放动画并续帧（$821E）：AND #$FB 清 $0730,x 动画锁仅 bit2（b208 勘：旧注
//   『bit2/bit0』不实，#$FB=~$04 不动 bit0）；载入流指针 $00/$01←$073C/$0744,x；
//   自旋环 LDY #0 → JSR $8245（已证 player_move_gate=许可门+帧计时，非『推进』）
//   C=0 BCC 回 LDY 重试（b208 补：C=0 重试环旧注漏记），C=1 才 JSR $88D0
//   （帧尾处理，出 span）后写回 $00/$01→$073C/$0744,x。
const player_anim_release = {
  name: "player_anim_release",
  entryPhys: 0x1421e,
  spans: [[0x1421e, 0x14245]],
  doc: "清动画锁 bit2(#$FB 单位)→LDY#0+JSR $8245 计时门自旋重试环，C=1 经 $88D0 收尾并写回 $073C/$0744,x。",
};
// 动画门控推进（$8245）：$0730,x bit1（允许移动）？否则 C=0 返回。
//   压 Y，JSR $8263 取流字节；DEC 帧计时 $078C,x 非零→弹 Y 返回（C 保留）；
//   计时到 → 清 $0730,x bit1、弹 Y、RTS（C=1 交由调用方收尾）。
const player_move_gate = {
  name: "player_move_gate",
  entryPhys: 0x14245,
  spans: [[0x14245, 0x14263]],
  doc: "移动许可位门控+帧计时 $078C,x 递减，到点清许可位并置 C。",
};
// 动画流字节分派（$8263）：($00),y 取流字节：<$40 冷/热路径分派（$8270/$8276
//   系内联小段，出 span 由派发续跑）；>=$C0 → JMP $8317（二级向量表 JMPI，
//   出 span）；其余为帧/指令字节。
const player_stream_fetch = {
  name: "player_stream_fetch",
  entryPhys: 0x14263,
  spans: [[0x14263, 0x1426e]],
  doc: "按 ($00),Y 间址变址流字节值域三路分派（<$40/$40..$BF/>=$C0→$8317 向量表；b207 复核：b203『勘为（$00,X）』系 disph 标签颠倒误判，回滚旧注 ($00),y 为是）。",
};

// —— $B35A-$B4D0 判定/装载族（phys$0b 固定 bank，proximity_hit_detect 同乡）——
// $B35A：Δ = $0092,y - $0092,x（16 位）取绝对值→$29:$2A；C = Δ≥4。
const abs_delta_vs_four = {
  name: "abs_delta_vs_four",
  entryPhys: 0x0b35a,
  spans: [[0x0b35a, 0x0b394]],
  doc: "16 位绝对差 $0092:$009B,y−$0092:$009B,x→$29:$2A（Y=$19、X=$1A；负则 EOR+1 取补；b204 补高字节 $009B 实名，旧注仅写 $0092），C=差≥4 阈值判定（高字节非零 ∨ 低字节≥4）。",
};
// $B394：对象状态谓词链：$003C,y 符号 → $03F5,y 符号 → $0043,y 值域
// （$27/$28/$2A/$6A/$6D 特殊值）→ $004A,y&$C0 → $00C7,y → $00BF,y==$1E；
// 任一异常→C=0；全通过→C=1。
const object_state_predicate = {
  name: "object_state_predicate",
  entryPhys: 0x0b394,
  spans: [[0x0b394, 0x0b3d8]],
  doc: "六段状态字段谓词链（$003C/$03F5/$0043/$004A/$00C7/$00BF），C=状态可用。",
};
// $B3D8：槽 $1C 清 $04 低标志（X=0 掩 #$3F/其余 #$CF）；表对 $B4D2[$00BF,x×2]
// →$29:$2A（b195 勘正旧注 '$29:$2A←' 记反，此处装载的是指针非差值）；偏移=$00C7,x
// ×2，LDA ($29),X 定槽读 2 字节→$2B:$2C，对为 0 → JMP $B4D0（SEC 出 span）。
const pair_table_ptr_gate = {
  name: "pair_table_ptr_gate",
  entryPhys: 0x0b3d8,
  spans: [[0x0b3d8, 0x0b40c]],
  doc: "$04 掩码(#$3F/$CF 按槽)+$B4D2[$00BF,x×2] 取指针→$29:$2A，偏移 $00C7,x×2 定槽读对→$2B:$2C，零对尾跳 $B4D0 置 C（出 span）。b195 勘正指针/数据对笔误。",
};
// $B40C：8 字节记录流装载+世界坐标重定心（X=$1C 槽，流=($2B),Y 间址变址——
// b207 复核：旧『（$2B,X)+Y 定槽』口径系 disph 标签颠倒误判，回滚；基址索引 Y=$1B）：
//  ①流[0..3]→$1D/$1F/$20/$22,x（首字节 $7F=空记录跳段不装载），$04 |= 槽0?$40:$10；
//  ②流[4..7]→$08/$0A/$0B/$0D,x（同样 $7F 短路），$04 |= 槽0?$80:$20（玩家/对象在场位）；
//  ③$20:$21,x 与 $0B:$0C,x 各 += 相机 $00AD:$00B6,y（php/plp 保符号、负值页进位 $FF 修正）；
//  ④$00C7,y<0（镜像滚动，勘正旧注"x 正时"应为"y 负时"）→ $1D,x=−($1D,x+$1F,x)、
//    $08,x=−($08,x+$0A,x)，即 X 增量取反；
//  ⑤$1D:$1E,x 与 $08:$09,x 各 += $0077:$0080,y（关卡基准）。CLC RTS，流指针推进在调用方。
const record8_load_recenter = {
  name: "record8_load_recenter",
  entryPhys: 0x0b40c,
  spans: [[0x0b40c, 0x0b4d0]],
  doc: "X=槽、Y=$1B：($2B),Y 间址变址读 8B（b207 寻址复核，『定槽 ($2B),X』口径作废）→$1D/$1F/$20/$22,x 与 $08/$0A/$0B/$0D,x（首/五字节 $7F=该半段空记录短路）；$04 在场位 X==0 玩家 $40/$80、否则对象 $10/$20；重定心=相机基 $00AD:$00B6,Y 加 $20,x/$0B,x 16 位（原值<0 则高字节补 -$100）；$00C7,Y<0 → 镜像：$1D,x←−($1D+$1F)、$08,x←−($08+$0A) 两对就地取反（b192 勘正旧注'翻 X 增量'口径）；再叠玩家基 $0077:$0080,Y；CLC RTS。",
};

// —— $AD00-$AE79 对象调度主环+精灵属性派发族（phys$0a 固定 bank）——
// $AD00：JSR $BF00（出 span）后按 $34 bit3（AND #$08，b198 勘旧注 bit5 之误，
// 例程名 _34_8 的 8 即 #$08）非零 RTS；否则 X=0..3 环：$03C8,x 非零则 DEC，
// DEC 到 0 那一拍才 $03E7,x=#$00（其余拍 $03E7 不动，b198 补精确口径）。
const timer_clear_if_flag34_8 = {
  name: "timer_clear_if_flag34_8",
  entryPhys: 0x0ad00,
  spans: [[0x0ad00, 0x0ad20]],
  doc: "JSR $BF00 后 $34 bit3(#$08) 非零 RTS（b198 勘 bit5），否则 X<4 环：$03C8,x DEC，减到 0 拍清 $03E7,x。",
};
// $AD20：槽间交互扫描双环（勘正旧注：内环从 $1A=$19+1 起=全无序对，非 0..7 全扫；
//  $AD70/$AD78 属命中判定链本体非"命中后续"）：外层 $19=0..3，先 $1B=$19 过谓词
//  $B394、$1C=0 过指针门 $B3D8（任一 C=1 整组跳过）；内环 $1A=$19+1..7：$0034 bit7
//  清零时跳过 $1A==1、类别表 $AD93[$19]==$AD93[$1A] 跳过（同类不交互），再链
//  谓词 $B394→距离差阈 $B35A→$1C=6 指针门 $B3D8→$B14B→在场掩码 $AD9B→门 $B210，
//  全过 JSR $ADC6 交互处理；其后 $0043,$19≥0 跳出内环。全部子程出 span 派发。
const object_scan_driver = {
  name: "object_scan_driver",
  entryPhys: 0x0ad20,
  spans: [[0x0ad20, 0x0ad93]],
  doc: "全部无序槽对 ($19,$1A)（$1A>$19）双层扫描：谓词/距离差阈/指针门/类别互异/交互门链全过→JSR $ADC6；$0034V 与 $0043,$19 控制跳档/提前出内环。",
};
// $AD9B：$19/$1A 两槽若 $03CC,x==$FF（在场），按玩家/对象分别 $04 &= $94/$62。
const slot_presence_mask_apply = {
  name: "slot_presence_mask_apply",
  entryPhys: 0x0ad9b,
  spans: [[0x0ad9b, 0x0adc6]],
  doc: "两段同构：A=#$01 CMP $19 BCC 跳（唯 $19>$01 才做，X=$19）；$03CC,x==#$FF（在场）BEQ 跳——勘："
      + "头注方向反，实 !=$FF（不在场）才掩蔽；命中 $04 &= #$94。$1A 段同构 &= #$62。两处 $19/$1A>$01 门旧注漏记。RTS。"
      + "b227 勘。",
};
// $ADC6：双槽记录预置 $23..$28（$43/$0063/$030F 三连×2）；$05 bit1 → 玩家
// 槽 $0E..$12 JSR $AE21；bit2 → 对象槽同理（JSR 出 span）。
const dual_slot_emit_stage = {
  name: "dual_slot_emit_stage",
  entryPhys: 0x0adc6,
  spans: [[0x0adc6, 0x0ae20]],
  doc: "双槽记录预置：X=$19 与 X=$1a 各三连 $43/$0063,x/$030F,x→$23:$25/$26:$28；$05 bit1 置→"
      + "$0E..$12←$26/$27/$28/$19/$1a（转 $1a 槽三连，$11←$19/$12←$1a）JSR 已证 "
      + "sprite_attr_dispatch_patch($AE21)；$05 bit2 置→$0E..$12←$23/$24/$25/$1a/$19（转 $19 槽三连，"
      + "$11/$12 互换）JSR $AE21；RTS。两臂皆体内 JSR（旧注『JSR 出 span』系指目标 $AE21 在 span 外）——"
      + "b230 补：两臂所转记录三连与 $11/$12 互换细节。全身体逐字节合。b230 全符。",
};
// $AE21：$0E&$7F ×2 索引 $BA32 表→$29:$2A；JSR $AE66 向量派发（出 span）；
// 负向分支 RTS；否则记 $03E7,x=#$60 并按 $43 值域补丁 $43/$4A。
const sprite_attr_dispatch_patch = {
  name: "sprite_attr_dispatch_patch",
  entryPhys: 0x0ae21,
  spans: [[0x0ae21, 0x0ae66]],
  doc: "$0E&$7F ×2 索引 $BA32 表→$29:$2A；LDX $11 JSR 已证 attr_vector_jmpi($AE66) 向量派发；$43,x 负→RTS；"
      + "否则 INC $03E7,x＋$4A,x &=#$FE|=#$40（清 bit0 置 bit6）＋LDA#$60 STA $03C8,x——勘：旧注『记 "
      + "$03E7,x=#$60』地址错置：$03E7,x 系 INC 递增，#$60 写的是 $03C8,x（一字之误）；$14≤$43,x<$17 ∧ "
      + "$03C1,y&$02（y=$12）→ INC $43,x 后 RTS。入口=JSR 恰 2 站 $AE00/$AE1D∈dual_slot_emit_stage"
      + "（b229 补记）。b229 勘。",
};
// $AE66：读 ($29),y ASL 索引 $AE79 向量表 → JMPI 远分派（出 span）。
const attr_vector_jmpi = {
  name: "attr_vector_jmpi",
  entryPhys: 0x0ae66,
  spans: [[0x0ae66, 0x0ae9d]],
  doc: "($29),y*2 索引 $AE79 属性向量表 JMPI 远分派。b85 span 延长 [ae79,ae9d) 吞表体"
      + "（18 项 lo/hi 向量，先例 TBL-9383：表数据在 span 内不另立台账行）。",
};

/* b85 属性流向量 handler 族(bank2 phys$ae9d-$b20c)：$AE66 向量派发(JMPI 表
 * 0xae79 起 18 项，索引=($29),y<<1)的全部落点。槽号约定：$11=己方槽、$12=对方槽、
 * $29:$2A=属性流指针、($29),y=流字节；多数 handler 以 LDA #adv + JMP $B139 尾
 * (stream_advance_tail_b139) 推进指针后回跳 $AE66 续派发。入口证据=表直入
 * (计算派发，热证见 v57 直方图) 或静态 JSR。 */
const hitvec_noop_ae9d = {
  name: "hitvec_noop_ae9d",
  entryPhys: 0x0ae9d,
  spans: [[0x0ae9d, 0x0ae9e]],
  doc: "属性向量表 idx0 空操作 RTS。入口=表直入：attr_vector_jmpi($AE66) 表基 $AE79 项 0=9d ae 字确(热 93/长带)。"
      + "体 1 字节合。b236 全符。",
};
const hp_sub_from_stream_ae9e = {
  name: "hp_sub_from_stream_ae9e",
  entryPhys: 0x0ae9e,
  spans: [[0x0ae9e, 0x0aec0]],
  doc: "$2b=($29)[($bf,$12)+2](LDA#2 CLC ADC $bf,X 字确)；按同族惯写式 $041e,$11=max(0,$041e,$11−$2b)(SEC/SBC，"
      + "BCS 保差、借位腿钳 #0)——勘：旧写 max(0,−$2b) 漏旧值项、字面读恒 0；adv=($29),1(Y=#1 常量)→尾 $B139"
      + "——勘：旧注 [$11+1] 误，该步与 $11 无关。入口=表直入(计算派发)。体逐字节合。b253 勘。"
};
const hp_sub_immediate_aec0 = {
  name: "hp_sub_immediate_aec0",
  entryPhys: 0x0aec0,
  spans: [[0x0aec0, 0x0aeda]],
  doc: "HP 扣减钳位：$2b=($29),1（伤害值）；LDX $11，$041e,X=max(0, $041e,X−$2b)（SEC/SBC，BCS 保差、借位腿 "
      + "LDA#0 钳零）；adv=#$02 JMP 已证 stream_advance_tail_b139。入口=attr_vector_jmpi($AE66) 属性表 idx2 "
      + "字确+热证(predprobe ae66@ae66→aec0 53 次)。体逐字节合。b233 全符。",
};
const state_neg_or_guard_aeda = {
  name: "state_neg_or_guard_aeda",
  entryPhys: 0x0aeda,
  spans: [[0x0aeda, 0x0aeeb]],
  doc: "$4a,$11 负 → $43,$11=($29),#$05、adv=6→尾 JMP 已证 stream_advance_tail_b139；非负 BPL@$AEDE(0b)"
      + " 跨例程入 state_zero_window_aeeb(已证邻例程入口)。入口=表直入(计算派发)。体逐字节合。b241 全符。",
};
const state_zero_window_aeeb = {
  name: "state_zero_window_aeeb",
  entryPhys: 0x0aeeb,
  spans: [[0x0aeeb, 0x0af2b]],
  doc: "$43,$11&$7f∈{4c,44,18,0d} 或 <$3/≥$6(∉[3,6))→$43,$11=($29),#$04、adv=#$06；否则 $2b=($29),1、"
      + "Y=#$02 预置，$03e7,$11<$2b 保持 #2 否则 INY→#$03，($29),Y 写 $43,$11、adv=#$06——勘：旧注选位"
      + "『<$2b?+2:+1』值误(实 2/3，体内无 1，b233 cond_state_pick 同款 pattern)；入口=表直入+已证上游腿 "
      + "BPL@$AEDE(10 0b)取支——勘：旧注『$aeda BPL 落穿』地址错位(全行分支扫至 $AEEB 唯 10@aede，且系取支"
      + "非落穿，落穿径 $AEE0 他腿)。b237 勘。",
};
const state_pos_neg_branch_af2b = {
  name: "state_pos_neg_branch_af2b",
  entryPhys: 0x0af2b,
  spans: [[0x0af2b, 0x0af63]],
  doc: "$4a,$11 负 → $43,$11=($29)[+7]、adv=8；非负走 $43 窗口判定($4c/44/18/0d/<3/≥6 同族)命中 → "
      + "$43=($29)[+6]、adv=8；否则落入已证 cond_state_pick_af63。入口=表直入(计算派发)。体合。b234 全符。",
};
const cond_state_pick_af63 = {
  name: "cond_state_pick_af63",
  entryPhys: 0x0af63,
  spans: [[0x0af63, 0x0af97]],
  doc: "条件换态选：$2b=($29),1 作阈读；Y=#$02，$03e7,x<阈 保持 #2 否则 Y=#$04，STY $2b（偏移绝对值 2/4）——勘："
      + "旧注『+2 否则 +1』值误，体内无 +1；$2c=($29),0；($0063,x^$0063,$12^$2c) 非负侧 INC $2b、负侧(BMI 取支)"
      + "不变——勘：旧注『负则 $2b++』向反；尾 LDX $11、LDY $2b、($29),Y→$43,X、adv=#$08 JMP 已证 "
      + "stream_advance_tail_b139。入口=上游 BCC@$AF52/BCS@$AF56 双分支字确。b233 勘。",
};
const facing_xor_state_af97 = {
  name: "facing_xor_state_af97",
  entryPhys: 0x0af97,
  spans: [[0x0af97, 0x0afb5]],
  doc: "取 ($29)[+0] 先后 ⊕ $0063,$11 ⊕ $0063,$12：负 → $43,$11=($29)[+1]，非负(INY)→ [+2]；adv=#$03→"
      + "尾 JMP 已证 stream_advance_tail_b139。入口=表直入(计算派发)。体逐字节合。b242 全符。",
};
const state_byte_immediate_afb5 = {
  name: "state_byte_immediate_afb5",
  entryPhys: 0x0afb5,
  spans: [[0x0afb5, 0x0afc2]],
  doc: "$43,$11=($29),#$01；adv=#$02→尾 JMP 已证 stream_advance_tail_b139。入口=表直入(计算派发)。"
      + "体逐字节合。b240 全符。",
};
const substream_call_by_table_afc2 = {
  name: "substream_call_by_table_afc2",
  entryPhys: 0x0afc2,
  spans: [[0x0afc2, 0x0b019]],
  doc: "idx=Y=$bf,$11；$12<$02 用表 $aff5 否则 $b007(BCC 判，两 18B 偏移表在 span 尾 $aff5-$b019，先例 "
      + "TBL-9383 不另立行；实测内容 01/03 与 05/07 系)；偏移=表[idx]→TAY；$29:$2A 双 PHA 暂存，"
      + "($29),Y/Y+1 读流字换 $29:$2A，JSR 已证 attr_vector_jmpi($AE66) 子派发，双 PLA 复原；adv=#$09→JMP "
      + "已证 stream_advance_tail_b139。入口=表直入(计算派发，xrefs 空)。体逐字节合。b236 全符。",
};
const stream_relocate_nested_b019 = {
  name: "stream_relocate_nested_b019",
  entryPhys: 0x0b019,
  spans: [[0x0b019, 0x0b072]],
  doc: "同族变体：$12≥2 用表 $b060 否则 $b04e(两 18B 表在 span 尾 $b04e-$b071)；Y=表[$bf,$11]，PHA 存 $29:$2A "
      + "后 $29+=($29),Y——勘：旧注『就地推进』不实，JSR $AE66 后 PLA 恢复旧指针，推进仅 JSR 内生效；adv=#5→尾 "
      + "$B139。入口=表直入(计算派发)。体逐字节合。b253 勘。"
};
const bcd_slot_score_b072 = {
  name: "bcd_slot_score_b072",
  entryPhys: 0x0b072,
  spans: [[0x0b072, 0x0b08a]],
  doc: "$12<$02 时：X=(($12×2+$12)×2)=$12×6 记录槽(ASL/ADC $12/ASL 三步——勘：旧注『×10』值误，×6)；"
      + "A=($29),#$01(零页间址+1 字节流——勘：旧注『($29),X+1』误，X 不参与流读) JSR 已证 "
      + "bcd6_add_packed($BDFB) 记 BCD 分；adv=#$02→已证 stream_advance_tail_b139。入口=表直入"
      + "(predprobe b08a 同带 53 次实证族)。b238 勘。",
};
const nested_dispatch_b08a = {
  name: "nested_dispatch_b08a",
  entryPhys: 0x0b08a,
  spans: [[0x0b08a, 0x0b096]],
  doc: "Y=#$01、A=($29),1 作参 JSR 已证 $C006；随后 LDA#$02(adv=#$02 常量)→JMP 已证 "
      + "stream_advance_tail_b139——勘：旧注『adv=($29)[+1]』搅混，($29),1 系 $C006 入参非 adv。入口="
      + "表直入(predprobe ae66→b08a 53 次)。体合。b235 勘。",
};
const nested_dispatch_offset_b096 = {
  name: "nested_dispatch_offset_b096",
  entryPhys: 0x0b096,
  spans: [[0x0b096, 0x0b0ab]],
  doc: "A=($29)[$bf,$12+2]；JSR 已证 $C006；adv=($29)[+1]→尾。入口=表直入(计算派发)；"
      + "块记账并入前块(b08a 块跨至 $b0a8)，无净新块。 "
      + "体逐字节合、入口静态站复核字确。b253 全符。",
};
const facing_store_pos_b0ab = {
  name: "facing_store_pos_b0ab",
  entryPhys: 0x0b0ab,
  spans: [[0x0b0ab, 0x0b0be]],
  doc: "$030f,$11 = $40（$0f 非负）或 $C0（负）；adv=1→尾 JMP 已证 stream_advance_tail_b139。入口=表直入"
      + "(predprobe b0b3 段 43 次)。体合。b234 全符。",
};
const facing_store_neg_b0be = {
  name: "facing_store_neg_b0be",
  entryPhys: 0x0b0be,
  spans: [[0x0b0be, 0x0b0c9]],
  doc: "极性反转孪生：Y=#$40；$0f 负→BMI@$B0C2 跳邻例程内标签 $b0b3(跨例程出 span，∈已证 facing_store_pos_b0ab)"
      + "；非负→Y=#$C0 后 JMP $b0b3 同路径(双腿同的)。入口=表直入(计算派发)。体逐字节合。b242 全符。",
};
const facing_delta_pair_b0c9 = {
  name: "facing_delta_pair_b0c9",
  entryPhys: 0x0b0c9,
  spans: [[0x0b0c9, 0x0b0ee]],
  doc: "默认 $2b=$40；($0077,$0080),$12 − ($0077,$0080),$11 16 位借位减(SEC/SBC·SBC)。勘(支向不完备)：BCC@$B0DE "
      + "借位则跳过——无借位(≥0)才 $2b=$C0，借位保持 $40；旧注读作借位→$C0 恰反。$2b→$030f,$11；adv=1 "
      + "LDA#$01→JMP $B139 共享尾。入口=表直入(计算派发)。体逐字节合。b249 勘。"
};
const state_if_negative_b0ee = {
  name: "state_if_negative_b0ee",
  entryPhys: 0x0b0ee,
  spans: [[0x0b0ee, 0x0b0ff]],
  doc: "$43,$12 负 → $43,$12=($29)[+1]；adv=2→尾。入口=表直入(计算派发)。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const facing_bump_80_b0ff = {
  name: "facing_bump_80_b0ff",
  entryPhys: 0x0b0ff,
  spans: [[0x0b0ff, 0x0b10f]],
  doc: "$030f,$12 += $80；adv=1→尾。入口=表直入(计算派发)；块记账并入前块，无净新块。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const substream_word_call_b10f = {
  name: "substream_word_call_b10f",
  entryPhys: 0x0b10f,
  spans: [[0x0b10f, 0x0b139]],
  doc: "子流字调用：暂 $29:$2A；偏移=$bf,$12×2+2；读流字对→$29:$2A（切子流），JSR 已证 attr_vector_jmpi($AE66) "
      + "派发，PLA 双恢复暂存对；adv=($29),1→尾接已证 stream_advance_tail_b139（span 止 $B139 让位，旧注『→尾』"
      + "今具名）。入口=表直入(计算派发)。体逐字节合。b231 全符。",
};
const stream_advance_tail_b139 = {
  name: "stream_advance_tail_b139",
  entryPhys: 0x0b139,
  spans: [[0x0b139, 0x0b14b]],
  doc: "公共尾：$29:$2A += A(adv) 后 JMP 已证 attr_vector_jmpi($AE66) 续派发；含 $B147 CLC/RTS、"
      + "$B149 SEC/RTS 双标志桩（$B16C 等被 $B14B 例程分支引用）——桩字节 18 60/38 60 复确。"
      + "入口=JMP $B139 恰 20 处（xrefs 全库实测与旧注计合，predprobe 256 次/带）。b227 全符。",
};
const hit_target_gate_b14b = {
  name: "hit_target_gate_b14b",
  entryPhys: 0x0b14b,
  spans: [[0x0b14b, 0x0b20c]],
  doc: "命中目标门（入口=JSR 静态站 phys$ad6b，已证 object_scan_driver 内，604 次/带，全 PRG 唯一站）。"
      + "$04&=#$F8。X=$1A<4 → $B1C4 玩家侧：$04&$90==#$90 且 $03E0/$03EE 正向映射不合→$04|=#$04；"
      + "$04&$60==$60 且反向映射不合→$04|=#$02；尾 $B206：$04&7==0→$B20E SEC，否则→$B20C CLC。"
      + "X>=4 敌侧：$43,$1A&$7F∈{#$6F,#$66} 跳过；$044A,$1A&$7F==$19→SEC 桩 $B149；查已证表 $AD93 "
      + "双方同型且==2→SEC；BIT $0034 负且非 V、X<2 且 Y<2→SEC；$03E0,$19==$1A∧$03EE,$19==$03C1,"
      + "$1A→$B20E SEC；否则 $B19F 尾按 $04&$A0==#$A0 / $04&$60==$60 互设 bit0/bit1，尾 $04&7==0→"
      + "$B20E SEC，否则→$B20C CLC。b213 勘三错：旧注把 $43/$044A/$AD93 门误归玩家侧（实为敌侧）、"
      + "两处收尾 SEC/CLC 分支方向写反、漏玩家侧 $04|=#$04/#$02 整段。",
};
const bcd6_add_packed_bdfb = {
  name: "bcd6_add_packed_bdfb",
  entryPhys: 0x0bdfb,
  spans: [[0x0bdfb, 0x0be29]],
  doc: "A=压缩 BCD 字节，X=记录槽（TXA TAY 内部导 Y）——勘：旧注『Y=记录槽』主体误：低 4 位 JSR 已证 "
      + "bcd_digit_add_be5e($BE5E) 加至 digit 号 X，高 4 位(LSR×4)Y=X+1 加至 digit X+1，两腿同落压缩字节 "
      + "$0486+(X>>1) 低/高半（BE5E 以 Y>>1 取字节、奇偶选半）——勘：旧注『$0486,2Y/2Y+1』双字节式失准；"
      + "加毕检 $0488,X&$F0≠0（&$F0 门漏记）→$0486,X/$0487,X=#$99、$0488,X=#$09（激活哨兵）——勘：『先置』"
      + "序反，哨兵在两次加之后；$F0==0→RTS。入口=JSR 恰 2 站 $a341∈已证 slot_param_call_a338+$b082∈已证 "
      + "bcd_slot_score_b072(xrefs 字合)。b235 勘。",
};
const bcd_record_latch_be29 = {
  name: "bcd_record_latch_be29",
  entryPhys: 0x0be29,
  spans: [[0x0be29, 0x0be5e]],
  doc: "槽 6 位 BCD 记录($0488 先、$0487、$0486 序，hi 先比)与全局最大($048c/8d/8e)逐字节比较：逐字节小→RTS、"
      + "大→整组回写 $048c/8d/8e 后 RTS、等→续比下一字节——勘：旧注『≥ 则回写』失准，末字节 $0486,Y 相等"
      + "亦 BEQ→RTS 不回写(严格大于才刷新，并列不记)；三字节全等=不刷新。入口=已证 bcd6_add_packed_bdfb 尾"
      + "BEQ@$BE1A 一站+落穿(BE26 后)——勘：旧注『BCC/BEQ/BCS 分支』支别虚多，全行分支扫至 $BE29 唯 f0@be1a。"
      + "b236 勘。",
};
const bcd_digit_add_be5e = {
  name: "bcd_digit_add_be5e",
  entryPhys: 0x0be5e,
  spans: [[0x0be5e, 0x0bec1]],
  doc: "BCD 单 digit 加：A=加数(0-9)→$04、Y=digit 号→$05；Y>>1 取 $0486,Y 入 $06，$05 奇→4×LSR $06 取高半；"
      + "AND#$0F ADC $04，≥$0A 则 SBC#$0A（CMP 后 C=1 路，模 10）；回写偶位保留高半/奇位 4×ASL 归位保留低半；"
      + "$04 和仍≥$0A → A=#$01 LDY $05 INY JSR 自身递归进位；RTS。span 尾 $BEC1 起数据区不入。体逐字节合。"
      + "入口=JSR $BE03/$BE0F（∈已证 bcd6_add_packed_bdfb）＋体内递归 $BEBD，xrefs 恰 3 站字确。b230 全符。",
};

/* b86 bank7 记录寻址辅助对($C8AD/$C997)：camera/recordbuf/cmdstream 已证调用方
 * 共用的 10 字节记录定址族。 */
const record_index_guard_c8ad = {
  name: "record_index_guard_c8ad",
  entryPhys: 0x1c8ad,
  spans: [[0x1c8ad, 0x1c8fb]],
  doc: "压 Y/A/$19/$1A/$29:$2C；JSR 已证 div_preamble_c8fe→div16_by_240（除 $2B:$2C"
      + "/240，A=商低=记录号）；$19=A<<2 弹回 $29:$2C 后 $19+=$002A→Y；$06:$07="
      + "$c933[$0022<<1]（记录基表，数据随 math div16 span 尾）；$13=($06),X；A=$13"
      + " JSR record_ptr_c997；PLA 恢复 $19/$1A 落穿已证 restore_tail_c8fb。入口="
      + "JSR 静态站 $c081/$c1e8/$c2b7/$c453/$c53c（含 camera/recordbuf 已证例程）。",
};
const record_ptr_c997 = {
  name: "record_ptr_c997",
  entryPhys: 0x1c997,
  spans: [[0x1c997, 0x1c9d8]],
  doc: "10 字节记录定址：$29:$2A = $C9D8 + A×10（A<<1 与 ×8 相加再进位，$2b:$2c 暂存"
      + "还原）；调用后 ($29),y 逐字节读记录。入口=JSR $c8f2(record_index_guard_c8ad 内)"
      + "+JSR $cd3c(已证 cmd_script_exec_cd20 内)。span 尾 $c9d8 起为 10B 记录表数据"
      + "（LC9DB 已账，其余随后续批）。",
};

/* b87 bank2 槽动画派发落点三例程($823F/$825C/$8542)：已证 $80AD 跳表
 * (slot_animator_jmpi_80ad) 计算派发落点，predprobe(fuzz_long 2 万帧)
 * 全链前驱实证；被调 $A026/$A370/$9E38/$9FD9/$C006 全已证。 */
const slot_restart_rts_823f = {
  name: "slot_restart_rts_823f",
  entryPhys: 0x0823f,
  spans: [[0x0823f, 0x08240]],
  doc: "已证 slot_restart_tail_81f2 尾 JSR $9DE5 的 RTS 返址落点(热 2604，"
      + "predprobe $9ED8→$823F 实证)。单条 RTS 出栈即返，中段透明。",
};
const slot_timer_preset_825c = {
  name: "slot_timer_preset_825c",
  entryPhys: 0x0825c,
  spans: [[0x0825c, 0x0827a]],
  doc: "状态非负→JSR 已证 $A026(停用重置)；$0316,x←($BF,x==15 ? 8 : 5)；"
      + "状态负 bmi $8271 跳过；$43,x←0 经已证 state_transition_a370；JSR 已证 "
      + "$9E38(定点乘派发)。入口=$80AD 跳表落点(热 194，predprobe $80AD→$825C)；"
      + "$8276 为 $A370 RTS 透明返址(链 $A38F→$8276 实证)。尾 RTS 后 $827A 表出 span。",
};
const slot_offset_level_8542 = {
  name: "slot_offset_level_8542",
  entryPhys: 0x08542,
  spans: [[0x08542, 0x085a0]],
  doc: "状态非负→JSR 已证 $A026 + LDA #$37 JSR 已证 far_jump_bank5_c006(返址 "
      + "$854E 实证)；$55,x 非零→直落态迁 3；否则 $29=TBL-8599[$5C,x](span 尾 7B "
      + "表 08 03 09 09 03 08 03，先例 TBL-9383)，$63,x 负则取二补；JSR 已证 "
      + "slot_to_zp_offset_9fd9；state←3 经 $A370($A38F RTS 返址 $8575 透明中段)；"
      + "末尾 $4A,x bit0 置且 $5C,x>=4 → $4A,x &= #$FE 且 $43,x=0。入口=$80AD "
      + "跳表落点(热 166)。span 尾另吞 TBL-858C(13B 递增表出 span)。",
};

/* b88 bank2 动画向量表 $80CA 补齐批(表 40 项中最后 8 个未证落点)：入口证据=
 * 已证 slot_animator_jmpi_80ad 按 2×($43,x&$7F) 查表 $80CA 后 JMPI 派发（P5b9 勘旧注
 * 「$43,x<<2」：ph$080b9 只有一条 ASL A(0A)，且表项 stride=2B；带内 1613 次「路由选择子→
 * 实际进入的 handler」逐项与 表[idx] 相符、0 例反证），本批 8 项
 * 全部是表体静态向量($8287/+$02 $82DB/+$04 $82F3/+$20 $83EB/+$14 $8418/+$16
 * $8445/+$18 $848D)；$83EA=已证 $9DFD RTS 返址(fuzz_long 259 次)。
 * JSR/尾跳 $A026/$A056/$A34C/$9FBF/$9DE5/$9E38/$9DFD/$C006 全已证。 */
const anim_walk_fwd_8287 = {
  name: "anim_walk_fwd_8287",
  entryPhys: 0x08287,
  spans: [[0x08287, 0x082db]],
  doc: "守卫($43,x 负跳计时段)→JSR 已证 $A026；$0316,x=0；$55,x=6；$c7,x 低 7 位"
      + "!=4 → $5c,x=1。计时段 INC $55,x 过 6 清零并按 TBL-82D9[$5c,x](span 尾 2B"
      + " [03 04]，先例 TBL-9383)写 $c7,x，$5c,x++ 过 1 回卷；尾 24 位累加 "
      + "$ad:$a4,x += #$0180($b6,x 随进位)。入口=$80CA[+6] 向量。",
};
const anim_clamp34_82db = {
  name: "anim_clamp34_82db",
  entryPhys: 0x082db,
  spans: [[0x082db, 0x082f3]],
  doc: "守卫→JSR 已证 $A026；$c7,x 低 7 位 ∉{3,4} → 钳为 3。入口=$80CA[+8] 向量。",
};
const anim_walk_back_82f3 = {
  name: "anim_walk_back_82f3",
  entryPhys: 0x082f3,
  spans: [[0x082f3, 0x08343]],
  doc: "anim_walk_fwd_8287 反向孪生：守卫 $43,x BMI@$82F5 跳计时段；JSR 已证 slot_reset_deactivate_a026；"
      + "$55,x=#$06 预设＋$0316,x=#$00——勘漏记；$c7,x 低 7 位!=4→$5c,x=#$01；同款 TBL-82D9(出 span，系 fwd "
      + "span 尾 2B [03 04]) 计时段：INC $55,x 过 6 清零、$c7,x←表[$5c,x]、$5c,x++ 过 1 回卷；尾 24 位累减 "
      + "$ad:$a4,x −=#$0180 且 $b6,x SBC#$00 随借位——勘：借位腿漏记（fwd 对衬有『$b6,x 随进位』注）。"
      + "入口=$80CA[+$0A] 向量 f3 82@phys$80D4 字确（xrefs 无 JSR/JMP）。b232 勘。",
};
const anim_rts_83ea = {
  name: "anim_rts_83ea",
  entryPhys: 0x083ea,
  spans: [[0x083ea, 0x083eb]],
  doc: "已证 $83AD 族尾 JSR 已证 $9DFD 的 RTS 返址落点(fuzz_long 259 次实证 "
      + "$9DFD→$83EA)。单条 RTS，中段透明。",
};
const anim_init_83eb = {
  name: "anim_init_83eb",
  entryPhys: 0x083eb,
  spans: [[0x083eb, 0x08418]],
  doc: "守卫→JSR 已证 $A026/$A056；$0316,x=5；$0325,x=8；$c7,x=5；$4a,x|=#$80；"
      + "LDA #$1D JSR 已证 far_jump_bank5_c006；尾 JSR 已证 $9DE5/$9E38/$9DFD+RTS。"
      + "入口=$80CA[+$12] 向量。",
};
const anim_init2_8418 = {
  name: "anim_init2_8418",
  entryPhys: 0x08418,
  spans: [[0x08418, 0x08445]],
  doc: "anim_init_83eb 变体：guard BMI@$843B(负直跳尾)；否则 JSR 已证 $A026+$A056 一次性对(旧注漏记——勘)+"
      + "$0316,x=#8+$0325,x=#$0A+$c7,x=#5+$4a,x|=$80+同款 #$1D 远跳(JSR $C006 跳板族)；尾 $9DE5/$9E38/$9DFD+RTS。"
      + "入口=$80CA[+$14] 向量($80DE=18 84 字确)。体逐字节合。b253 勘。"
};
const anim_hop_8445 = {
  name: "anim_hop_8445",
  entryPhys: 0x08445,
  spans: [[0x08445, 0x08484]],
  doc: "守卫→JSR 已证 $A026/$A056；$0325,x=8；$4a,x|=#$80；$0316,x=3；"
      + "$63,x=($030f,x>=#$80 ? $030f,x : 0)；$ad:$a4,x += #$000C；LDA #$1D JSR 已证 "
      + "$C006；A=1 尾 JMP 已证 triple_jsr_9fbf(不返)。入口=$80CA[+$16] 向量。span 尾 "
      + "$8484-$848C 表数据出 span(下一例程 span 头，勿划账)。",
};
const anim_tag_848d = {
  name: "anim_tag_848d",
  entryPhys: 0x0848d,
  spans: [[0x0848d, 0x0853e]],
  doc: "守卫→JSR 已证 $A026/$A056；$0325,x=#$0D；$4a,x|=#$80；$0316,x=#$0A；同款 "
      + "$63,x 门与 $ad:$a4,x += #$000C；#$1D JSR $C006；A=2 JSR 已证 "
      + "triple_jsr_9fbf；再 X=$19：仅当 $044a,x 负且 $c7,x 低 7 位==#$21 且 $55,x==0 "
      + "→ $044a,x&=#$7F 经已证 slot_rec_copy_pair_a34c 得 Y：$004a,y&=#$DF；$044a,y=X；"
      + "$0446,x=0；$29:$2A=0 JSR 已证 slot_to_zp_offset_9fd9；$0043,y=#$78；"
      + "$030f,y=#$40；$29=($0077/$0080)[$0454,x] 对 $77/$80,x 之差；无借位→$030f,"
      + "[$044a,x]=#$C0 且 $29 取二补；$29>>4 写 $0316,[$044a,x]。入口=$80CA[+$18] "
      + "向量；span 头前表 $8484-$848C 归 anim_hop_8445 span 尾注记。",
};

/* b89 bank2 $80CA 动画向量表收口批(最后 5 个未证落点+1 rts stub)：入口证据=
 * 已证 slot_animator_jmpi_80ad 表体静态向量($80CA +$e/+$1c/+$1e/+$20/+$22)；
 * 完成后 $80CA 全表 40 项闭合。JSR 全已证。 */
const anim_rts_836f = {
  name: "anim_rts_836f",
  entryPhys: 0x0836f,
  spans: [[0x0836f, 0x08370]],
  doc: "已证 $8366 例程尾 JSR 已证 $9DFD 的 RTS 返址落点(fuzz_long 411 次实证 "
      + "$9DFD→$836F)。单条 RTS，中段透明。",
};
const anim_init3_8370 = {
  name: "anim_init3_8370",
  entryPhys: 0x08370,
  spans: [[0x08370, 0x08397]],
  doc: "守卫→JSR 已证 $A026/$A056；$0316,x=2；$0325,x=3；$c7,x=5；$4a,x|=#$80；"
      + "LDA #$1D JSR 已证 far_jump_bank5_c006；$55,x=#$0A；落穿已证 $8397 例程"
      + "(中段透明)。入口=$80CA[+$0E] 向量。",
};
const anim_relay2_85a0 = {
  name: "anim_relay2_85a0",
  entryPhys: 0x085a0,
  spans: [[0x085a0, 0x085c2]],
  doc: "守卫→JSR 已证 $A026；$4a,x|=#$02；$0316,x=3；态迁 4(已证 $A370)；JSR 已证 "
      + "$9E38；RTS。span 尾吞 7B 递增表(4a 4b 4c 8f 04 04 04，先例 TBL-9383)。"
      + "入口=$80CA[+$1C] 向量。",
};
const anim_opp_gate_85c2 = {
  name: "anim_opp_gate_85c2",
  entryPhys: 0x085c2,
  spans: [[0x085c2, 0x085f9]],
  doc: "守卫→JSR 已证 $A026；$c7,x=#$7F；$55,x=#$50，DEC 非零即返；零时 Y=$0454,x："
      + "对侧 $0043,y 非负或 $004a,y&#$C0 非零 → $43,x=#$10；否则 $004a,y|=#$02 且 "
      + "$43,x=#$40。入口=$80CA[+$1E] 向量。",
};
const anim_relay5_85f9 = {
  name: "anim_relay5_85f9",
  entryPhys: 0x085f9,
  spans: [[0x085f9, 0x08618]],
  doc: "守卫→JSR 已证 $A026；$0316,x=3；态迁 5(已证 $A370)；$43,x==0 → "
      + "$4a,x&=#$FD；JSR 已证 $9E38；RTS。span 尾吞 7B 表(4c 4b 4a 80 04 04 04)。"
      + "入口=$80CA[+$20] 向量。",
};
const anim_opp_mark_861f = {
  name: "anim_opp_mark_861f",
  entryPhys: 0x0861f,
  spans: [[0x0861f, 0x0866b]],
  doc: "守卫→JSR 已证 $A026；$0316,x=0；$55,x=8；$c7,x=6；Y=$044a,x 负支：对侧 "
      + "$004a,y&#$A0==0 且 Y>=4 → $004a,y|=#$20、$0043,y=#$7F、$0446,x|=#$80、"
      + "$044a,x|=#$80；DEC $55,x 归零 → $43,x=0；JSR 已证 $9DE5；RTS。"
      + "入口=$80CA[+$22] 向量。",
};

/* b90 bank6(PRGEROM unit6 phys$18xxx) warm 收口 + bank2 三个热 RTS 落点。
 * 入口证据：$86FD=已证 $86DF span JSR 站(predprobe 2494 次)；$8715=已证 $867B
 * span 中段 JSR(13 次)；$8739=已证 slot_frame_step_8020 span 内 JSR 站 $18039
 * (两万帧 9116/4816 次) + 已证 $EC26 RTS 返址(透明)；RTS 落点前驱全已证。 */
const slot_flag_c0_86fd = {
  name: "slot_flag_c0_86fd",
  entryPhys: 0x186fd,
  spans: [[0x186fd, 0x18715]],
  doc: "$042e,x = $e0,x & #$C0；RTS。入口=已证 $86DF span 内 JSR 站"
      + "(predprobe $86DF→$86FD 2494 次)。span 尾吞 16B 递增零表 $8705"
      + "(体内 1 误析块计账，先例 TBL-9383)。",
};
const flow_neg16_29_8715 = {
  name: "flow_neg16_29_8715",
  entryPhys: 0x18715,
  spans: [[0x18715, 0x18727]],
  doc: "$29:$2A 二补取负(EOR #$FF+ADC 双字节)。入口=已证 $867B span 内 JSR 站"
      + "($867B→$8715 13 次)。孪生体 $8727 对 $2D:$2E 同操作，本批未证(冷)。",
};
const script_nudge_gate_8739 = {
  name: "script_nudge_gate_8739",
  entryPhys: 0x18739,
  spans: [[0x18739, 0x1878e]],
  doc: "每帧热门(9116 次/2万帧)：$F4==3 且 $065F!=0 且 $004a,x 非负 且 "
      + "$0359,x!=#$0A 才动作；步长 $19=(TBL-8782[$0359,x-#$18]==0 ? 1 : 2)；"
      + "$065F 负 → $77:$80,x -= $19，否则 +=。入口=已证 slot_frame_step_8020 "
      + "span 内 JSR $8739 静态站($18039) + 已证 $EC26 RTS 返址(透明)。span 尾吞 "
      + "TBL-8782(12B，含 2 误析块计账)。",
};
const rts_land_9ee6 = {
  name: "rts_land_9ee6",
  entryPhys: 0x09ee6,
  spans: [[0x09ee6, 0x09ee7]],
  doc: "$9EE3 JSR 已证 coord_offset_add_alt_9f4a 的 RTS 返址落点(已证 rts_tail_9f63 "
      + "返回，predprobe 618 次)。单条 RTS，中段透明；后继 $9EE7 为已证 JMPI 表。",
};
const rts_land_a05f = {
  name: "rts_land_a05f",
  entryPhys: 0x0a05f,
  spans: [[0x0a05f, 0x0a060]],
  doc: "已证 player_slot_gate_read_a056 的 BCS 出口落点(X>=2 直达，predprobe "
      + "$A056→$A05F 64 次)。单条 RTS。",
};
const rts_land_ae20 = {
  name: "rts_land_ae20",
  entryPhys: 0x0ae20,
  spans: [[0x0ae20, 0x0ae21]],
  doc: "$AE1D JSR 已证 sprite_attr_dispatch_patch($AE21 span 尾 RTS $AE65 返址，"
      + "predprobe 17 次)的落穿 RTS。单条 RTS，两段已证 span 间的缝字节。",
};

// —— 第九十一批（2026-12-04）：bank5 warm 尾收口——已证 JMPI 派发器
//   script_dispatch_jmpi_8317(跳表 lo$832C/hi$834A 各 30 项)三个落点。
// $84D9（idx17）：双读流字节压栈 → 已证 ptr_add_y 推进指针 → 存新指针进
// 槽数组 $077C,x/$0784,x → 弹栈把两流字节重装为 $00:$01 → CLC RTS。
const slot_ptr_store_84d9 = {
  name: "slot_ptr_store_84d9",
  entryPhys: 0x144d9,
  spans: [[0x144d9, 0x144f6]],
  doc: "JMPI 桩 idx17(表项 $84D9 静态在 $833D/$835B)：lda($00),y×2 压栈、iny、"
      + "JSR 已证 ptr_add_y($88D0) 推进 $00:$01，存 $00:$01→$077C,x/$0784,x，"
      + "弹两流字节重装 $00:$01，CLC RTS。入口=predprobe 实测 script 带 "
      + "$8317→$84D9 10 次(四带合计 heat 214)。",
};
// $84F6（idx18）：从槽数组 $077C,x/$0784,x 恢复指针 $00:$01，LDY#0 RTS。
const slot_ptr_restore_84f6 = {
  name: "slot_ptr_restore_84f6",
  entryPhys: 0x144f6,
  spans: [[0x144f6, 0x14503]],
  doc: "JMPI 桩 idx18(表项 $84F6)：$00←$077C,x、$01←$0784,x、LDY#0、RTS。"
      + "与 slot_ptr_store_84d9 成对(存/取)。入口=predprobe 实测 $8317→$84F6 "
      + "6 次(四带 heat 184)。span 尾即已证 slot_flag20_reset_8503(idx19) 入口。",
};
// $8375（idx02）：取流字节后 BCC 落进已证 pos_delta_signed_8379 中段 $838F。
const stream_fetch_bcc_8375 = {
  name: "stream_fetch_bcc_8375",
  entryPhys: 0x14375,
  spans: [[0x14375, 0x14379]],
  doc: "JMPI 桩 idx02(表项 $8375)：LDA ($00),y；BCC → $838F(已证 "
      + "pos_delta_signed_8379 span 中段)。四带 heat 0=冷，入口=跳表静态项"
      + "(先例 b85/b88/b89 向量表静态项作入口证据)。",
};

// —— 第九十二批（2026-12-04）：bank4 warm 尾 3 例程 ——
// $85CD：已证 slot_flag_reset_85ab 内 $85C7 BNE 取支落点。
const slot_flag_clear_85cd = {
  name: "slot_flag_clear_85cd",
  entryPhys: 0x105cd,
  spans: [[0x105cd, 0x105d2]],
  doc: "$23!=3 分支：A=0 清槽旗标 $0381,x；尾 RTS 属已证 rts_85d2(透明)。入口="
      + "已证 $85C7 BNE 取支落点(predprobe fzl $85C7→$85CD 1 次)。",
};
// $8601：$1E 四向派发 + 双字累加/扣减族（$1E==0/1/2/其他）。
const mov_accum_dispatch_8601 = {
  name: "mov_accum_dispatch_8601",
  entryPhys: 0x10601,
  spans: [[0x10601, 0x1069f]],
  doc: "移动量派发：lda $1E；=0→$8620 组($92,x+=$03B1、$9B,x+=$03B2，RTS)；"
      + "=1→$8630 列段((($030F,x+$10)&$E0)>>5 入栈，$1F bit0==0: 值!=6 → $77/x/$80,x "
      + "扣 $03B1/$03B2 RTS，==6→JMP $8620；bit0==1: 值!=2 → 同扣，==2→JMP $8620)；"
      + "=2→JMP $8674 列段(同族谓词，命中→JMP $8610/$8620)；其余→$8610 组($77,x/"
      + "$80,x 加 $03B1/$03B2，RTS)。入口=静态 JSR 站 $81EE/$8232/$82BE + predprobe "
      + "fzl $81EE→3 次、$8101→2 次。冷支 $8630/$8674 同批并入(同函数体谓词支)。"
      + "span 尾=已证 slot_record_ptrs($1069F)。",
};
// $8AAB：已证 obj_dist_arbitrate_8a2d span 尾 RTS 落点。
const rts_land_8aab = {
  name: "rts_land_8aab",
  entryPhys: 0x10aab,
  spans: [[0x10aab, 0x10aac]],
  doc: "已证 obj_dist_arbitrate_8a2d span 尾 RTS 落点(其 shell 出口即此 RTS，"
      + "predprobe long $8A2D→$8AAB 139 次)。单条 RTS；无静态 JSR/JMP 调用点。",
};

// —— 第九十三批（2026-12-04）：bank4 cold 同族首簇（cold 面静态取证线开题）——
// $8994：位移幅值下限判定（调用者 bcs/bcc 消费）。
const velmag_lt16_flag_8994 = {
  name: "velmag_lt16_flag_8994",
  entryPhys: 0x10994,
  spans: [[0x10994, 0x109b3]],
  doc: "|位移|<$10 判定：$1E==0→SEC；$03B2<0 → A=二补($03B1)，否则 A=$03B1；"
      + "cmp #$10：bcs→SEC(尾$89B1)，否则 CLC。入口=已证 slot_script_tick_80c7 "
      + "span 内 JSR 站 $8129(bcs 消费)/$8180(bcc 消费)。cold(四带 heat 0)，"
      + "先例 b59：静态站入口 + stage-2 黑盒验收。",
};
// $89B3：按 $0422 场景模式重映射 $0359,x 状态号。
const mode_state_remap_89b3 = {
  name: "mode_state_remap_89b3",
  entryPhys: 0x109b3,
  spans: [[0x109b3, 0x10a2d]],
  doc: "场景模式状态重映射：$0422==9→($0359,x==0d→0c、==0e→03、否则→02)；=7→08；"
      + "=6→($0359,x<1a→0e、<1e→0f、否则→13)；=5→0a；=4→09；否则→0d。各支尾 "
      + "bne $8A24 恒取汇合：JSR 已证 script_fetch_85d3、$0361,x=$23、RTS。入口="
      + "已证 script_tail_jsr89b3_8395 span 内唯一 JSR 站 $8395(cold)。",
};

// —— 第九十四批（2026-12-04）：bank11 mode3 视口窗族补全 ——
// $BF5B：已证 mode3_sched_bf00 doc 预告的"JSR $BF5B 逐发"目标。
const viewport_window_test_bf5b = {
  name: "viewport_window_test_bf5b",
  entryPhys: 0x0bf5b,
  spans: [[0x0bf5b, 0x0bfd3]],
  doc: "两相视口窗距测试：$1B=#8、$29:$2A=($1D:$1E)−($0E:$0F)，C=0 → $1B=$1F 且 "
      + "取二补；($29:$2A)−$1B 出窗(bcs)→RTS。第二相：$1B=#$13、$29:$2A="
      + "($20:$21)−($11:$12)，C=0 → $1B=$22 取二补；再比较，出窗→RTS；两相皆入窗 "
      + "→ JSR 已证 far_jump_bank5_c006(A=#$1A) + $0043,y←#$1B(y=$19) + JSR 已证 "
      + "counter_sub_floor_9fc9(A=#$10) + RTS。入口=已证 mode3_sched_bf00 span 内 "
      + "JSR@$BF4B(cold)。中段 $BF83/$BFB6 为 bcs 落点；前表 $BF57(4B)出 span 挂 "
      + "STATIC-DATA。",
};

// —— $DFAD-$E0FC 流窗口钳位族（phys$1dfxx-$1e0xx，$E000 BRK 为不可达死字节）——
// $DFAD：装 $00D0-$00D3→$2D..$30，JSR $E0C4 建窗；JSR $E059 比较，C=0 →
// 换装 $00D4-$00D7 重试；再 JSR $E059/$DFEB，RTS。
const stream_setup_stage_bounds = {
  name: "stream_setup_stage_bounds",
  entryPhys: 0x1dfad,
  spans: [[0x1dfad, 0x1dfe7]],
  doc: "装 $00D0-$00D3→$2D-$30 + JSR $E0C4 建窗 + $19=0 + JSR $E059 穿行：BCS（越界）换装 $00D4-$00D7 重建窗重测，BCC 直达 $DFEA 带内入口；尾段见 stream_advance_tail。b196 注分支方向与 $19 清零。",
};
// $DFE7：JSR $DFEB + RTS（b214 勘：旧注『JSR $E059』系 $DFE4 前驱指令，属已证 stream_setup_
// stage_bounds，不属本员体内）。全 PRG 无 JSR/JMP/分支静态站，入口=运行时观察（predprobe BCS
// 落点记录，按 Uncertainty 保留）。
const stream_advance_tail = {
  name: "stream_advance_tail",
  entryPhys: 0x1dfe7,
  spans: [[0x1dfe7, 0x1dfeb]],
  doc: "JSR $DFEB + RTS。旧注『JSR $E059 串联』幻影——该调用属前驱 stream_setup_stage_bounds 之 $DFE4"
      + "指令（b214 勘）；无静态入口站，入口=运行时 BCS 落点观察。",
};
// $DFEB：视口界四段双向钳位（记录=[min,max]×2，与 four_way_in_range_test 同布局）：
//  Y 步进走 ($29),y 四个 16 位 LE 对——$00D0:$00D1 < rec[0:1] 则取 rec 下界覆写、
//  rec[2:3] < $00D0:$00D1 则取上界覆写；$00D2:$00D3 对 rec[4:5]/rec[6:7] 同型。
//  $E007 第 2 段入口=带内跳 $DFF9 BCS（b206 勘：旧注记 $DFCB 有误——$DFCB
//  实为 BCC $DFEA，出 span 落 $DFEA RTS，不跳本例程）；$E000 死字节
//  （STA $00D0@$DFFE 第三字节，恒非段首）。
const stream_clamp_to_bounds = {
  name: "stream_clamp_to_bounds",
  entryPhys: 0x1dfeb,
  spans: [[0x1dfeb, 0x1e059]],
  doc: "把记录流 4×16 位 [min,max]×2 双向钳位覆写视口 $00D0:$00D1/$00D2:$00D3（含 $E007 带内入口、$E000 死字节）。",
};
// $E059：候选矩形流穿行测试（勘正旧注：非回跳循环，未命中经 JSR $E059 递归）：
//  要求 rec[0:1]≤$2D:$2E≤rec[2:3] 且 rec[4:5]≤$2F:$30≤rec[6:7]（四向 16 位 SBBC，
//  任一脱箱 $19=1）。全过→CLC RTS 且 $29 停在命中条目；任一脱箱→$29:$2A 累加已读
//  8B 跳到下条目，偷读其首两字节 AND，BMI（$80 哨兵）→SEC RTS 流终，否则递归复查。
const four_way_in_range_test = {
  name: "four_way_in_range_test",
  entryPhys: 0x1e059,
  spans: [[0x1e059, 0x1e0c4]],
  doc: "遍历 [min,max]×2 记录流测 ($2D:$2E,$2F:$30) 双轴是否均在界内：全过 CLC 且 $29 停命中条目，否则跳条目递归，$80 哨兵终结 SEC。",
};
// $E0C4：$0422*2 索引 $E0FD 向量→$29:$2A；JSR $C8FE（出 span）C=1 → SEC；
// 否则按 $05*4+$2E 索引读表项，+ $E16C 偏移二次读，CLC RTS。
const table_window_bounds = {
  name: "table_window_bounds",
  entryPhys: 0x1e0c4,
  spans: [[0x1e0c4, 0x1e0fd]],
  doc: "$0422<<1 取 $E0FD 记录表指针→$29:$2A；$2B←$2F、$2C←$0030 经 $C8FE→div16_by_240 得商 $05；Y=($05<<2)+$2E（本调用点 $2C<256 ⇒ $2E 恒 0）读 ($29),X（X=0）条目字节，$29:$2A←条目+$E16C（ROM 内记录体定基）RTS。",
};

// —— $D9B9-$DB39 OAM 滞后快照+玩家定位编排+相机限位族 ——
// $D9B9 已注册于 camera.scroll_latch_shadow_d9b9（b126b 审计消重：同入口同 span 双域
// 双账，保留带 JSR 站 $EDD0(ev2) 入口证据的 camera 侧）。
// $D9F3：备份 $D0-$D3→$D4-$D7；按 $3C/$3D 符号三路：BMI→$DA1A；否则经
// $DA08 JSR $DA4B/$DA8B 后汇入 $DA1D（两段 span，$DA1A 为独立入口楔在其间）：
// JSR $DE34×2 → $29-$2C 写回 $D0-$D3 → JSR $DFAD（已证）→ $FFF6 bit5 三连。
const player_pos_orchestrate = {
  name: "player_pos_orchestrate",
  entryPhys: 0x1d9f3,
  spans: [[0x1d9f3, 0x1da1a], [0x1da1d, 0x1da47]],
  doc: "玩家定位编排：备份位置，符号三路 JSR 限位对，$DE34 双取，$DFAD 钳位收尾。尾 4B 本批拆出为 far_trampoline_deda_da47。",
};
// $DA47（phys$1DA47）：3B far 调用跳板 JSR $DEDA+RTS。b176 自 orchestrate 尾 span
// 拆出：运行时前驱实测（tape_fuzz_long 3000f）进入 $DEDA 的既有站点=本跳板 597 次
// + 主帧链 $EDAB 596 次；跳板体热图 482 万 fetch 而 orchestrate 体内零 JSR $DA47
// 站点 ⇒ 进入方经 far 目标派发（调用者集合=JSR $DEDA 之 bank7 far 包装群），非本域直调。
const far_trampoline_deda_da47 = {
  name: "far_trampoline_deda_da47",
  entryPhys: 0x1da47,
  spans: [[0x1da47, 0x1da4b]],
  doc: "JSR $DEDA（相机滚动度量）后 RTS 的 far 跳板；b176 运行时前驱实锤，自 player_pos_orchestrate 尾段拆出。",
};
// $DA1A：JSR $DB3A（出 span）后汇入 $DA1D 主流。
const player_pos_substream = {
  name: "player_pos_substream",
  entryPhys: 0x1da1a,
  spans: [[0x1da1a, 0x1da1d]],
  doc: "JSR 已证 cam_entity_screen_delta_db3a($DB3A，出 span，具名补记)后落入 $DA1D 主续段(出 span 派发)。"
      + "体 3 字节合。b237 全符。",
};
// —— 相机基准对偶测族（bank7，phys $1DA4B-$1DB39，逻辑 $DA4B-$DB39）——
// 职责：玩家定位编排 player_pos_orchestrate（$D9F3）按对 JSR $DA4B(X)/$DA8B(Y)，
// 在"$D0:$D1/$D2:$D3 ± 常数"与相机基准（X=$0077,y:$0080,y；Y=$0092,y:$009B,y，
// 高字节另叠 $00B6,y）之间做方向性差测；满足则把偏移结果留在 $29:$2A/$2B:$2C
// （经 $DA87/$DAD4 装载件 copy 回 $D0:$D1/$D2:$D3），不满足 JSR 各自兜底件。
// 结构要点：$DA4B/$DA8B 为"上测+下测"双链——第一测失败才 JSR 兜底并 RTS，
// 通过时 bpl 落穿续第二测（$DA69/$DAB8 既是兜底落点也是独立入口）。
// 本批勘正 3 处早期注释的 bpl/bmi 方向翻转（见各成员 doc 标注）。
// 常数 $40/$C0(X)、$90/$50(Y)=相机基准两档偏移量，几何含义未证（Preserve Uncertainty）。
// 共用尾两处：$DAFB 清零尾在 $DAEA span 内，被 $DB02 的 BMI 共用；
// $DB23 清零尾在 $DB14 span 内，被 $DB2A 的 BMI 共用。
const x_off_plus64_vs_camera = {
  name: "x_off_plus64_vs_camera",
  entryPhys: 0x1da4b,
  spans: [[0x1da4b, 0x1da69]],
  doc: "$29:$2A=$D0:$D1+$40；$0077,y:$0080,y−$29 为负→JSR $DAEA，非负 bpl 落穿 $DA69 续第二测（不 RTS）。",
};
const x_off_minus64_vs_camera = {
  name: "x_off_minus64_vs_camera",
  entryPhys: 0x1da69,
  spans: [[0x1da69, 0x1da87]],
  doc: "$29:$2A=$D0:$D1+$00C0（adc #$C0/adc #$00 高字节仅带进位=16 位加 $C0，旧注「16 位减 $40」不成立，b203 勘；名字沿袭不改）；$29:$2A−$0077,y:$0080,y 为负→JSR $DB02，非负 bpl→$DA87 装载件。",
};
const emit_d0_via_29 = {
  name: "emit_d0_via_29",
  entryPhys: 0x1da87,
  spans: [[0x1da87, 0x1da8b]],
  doc: "JSR $DAD8（已证 copy_d0_to_29）装载 $29:$2A 后 RTS（20 d8 da 60 全字节确）。入口=BPL@$DA81 取支唯一站"
      + "（∈已证 x_off_minus64_vs_camera 正文：$29:$2A 对 $77,$80+Y 16 位比较，≥0 走本员、否则 JSR $DB02 RTS；"
      + "与 b221 emit_d2_via_2b 同型镜像闭合）；无 JSR/JMP 静态站。b222 全符。",
};
const y_off_plus90_vs_camera = {
  name: "y_off_plus90_vs_camera",
  entryPhys: 0x1da8b,
  spans: [[0x1da8b, 0x1dab8]],
  doc: "$2B:$2C=$0092,y+$00AD,y（hi=$009B,y+$00B6,y）相机基；$FC:$FD=$D2:$D3+$90；$FC−$2B 负→JSR $DB14，非负→落穿 $DAB8 续第二测。",
};
const y_off_minus50_vs_camera = {
  name: "y_off_minus50_vs_camera",
  entryPhys: 0x1dab8,
  spans: [[0x1dab8, 0x1dad4]],
  doc: "$FC:$FD=$D2:$D3+$50；$2B:$2C−$FC:$FD 非负→$DAD4 装载件，负→JSR $DB2A（勘正旧注减法操作数顺序与缺 bpl 支）。",
};
const emit_d2_via_2b = {
  name: "emit_d2_via_2b",
  entryPhys: 0x1dad4,
  spans: [[0x1dad4, 0x1dad8]],
  doc: "JSR $DAE1（已证 copy_d2_to_2b）装载 $2B:$2C 后 RTS（20 e1 da 60 全字节确）。入口=BPL@$DACE 取支"
      + "唯一站（∈已证 y_off_minus50_vs_camera 正文：$FC:$FD=$D2:$D3+$50，$2B:$2C≥$FC:$FD 走本员、否则 "
      + "JSR $DB2A RTS；b221 人工对齐补——bank7 $C000 窗勿套 8K 窗 log 换算式）；无 JSR/JMP 静态站，PRG 全库 "
      + "d4 da 词向量唯一命中 phys$1b0a5 系文本数据误报。b221 全符。",
};
const copy_d0_to_29 = {
  name: "copy_d0_to_29",
  entryPhys: 0x1dad8,
  spans: [[0x1dad8, 0x1dae1]],
  doc: "$29:$2A←$D0:$D1 RTS（$1DAD8-$1DAE0 全字节确，RTS@$1DAE0）。入口=JSR 恰 2 站 $DA87（门/体双 span："
      + "x_off_minus64_vs_camera/emit_d0_via_29）/$DB5F（cam_entity_screen_delta_db3a/cam_copy_then_"
      + "accum_db5f）。b220 全符。",
};
const copy_d2_to_2b = {
  name: "copy_d2_to_2b",
  entryPhys: 0x1dae1,
  spans: [[0x1dae1, 0x1dae9]],
  doc: "$2B:$2C←$D2:$D3 RTS（$1DAE1-$1DAE8 四写+RTS@$1DAE9 全字节确；span 末 $1DAE9 即 b215 所记 clamp_camera_x "
      + "entryPhys 错位共享字节）。入口=JSR 恰 2 站 $DAD4（已证 emit_d2_via_2b 正文）/$DB9F（已证 "
      + "cam_target_accumulate_db62 正文）。b220 全符。",
};
// $DAEA：$29:$2A=$0077,y:$0080,y−$40；非负 BPL→$DB01 RTS，负落共用尾 $DAFB 清零。b215 勘：
// 入口实证=JSR $DAEA 恰 1 站 phys$1da65（已证 x_off_plus64_vs_camera 正文）——旧 doc 无入口注；
// 且 entryPhys 写作 $1DAE9，该字节实为邻员 copy_d2_to_2b 的 RTS 收尾（其 span 止 $1DAE8，本员 span
// 边界收留；shell 标签 __idio_daea 自证知情）。机层改挂超出本审计线权限，记终审项。
const clamp_camera_x_minus64 = {
  name: "clamp_camera_x_minus64",
  entryPhys: 0x1dae9,
  spans: [[0x1dae9, 0x1db02]],
  doc: "$29:$2A=$0077,y:$0080,y−$40；结果非负 BPL→$DB01 RTS，负落共用尾 $DAFB 清零 $29:$2A。入口="
      + "JSR@phys$1da65（已证 x_off_plus64_vs_camera）恰 1 站入 $DAEA；$1DAE9 字节=邻员 copy_d2_to_2b "
      + "之 RTS 收尾，entryPhys 取该字节系 span 边界收留（b215 勘，改挂记终审项）。",
};
const clamp_camera_x_minus192 = {
  name: "clamp_camera_x_minus192",
  entryPhys: 0x1db02,
  spans: [[0x1db02, 0x1db14]],
  doc: "$29:$2A=$0077,y:$0080,y−$C0；负 BMI→$DAFB（$DAEA 清零共用尾），非负保留值 $DB13 RTS（勘正旧注方向反）。",
};
const clamp_camera_y_minus90 = {
  name: "clamp_camera_y_minus90",
  entryPhys: 0x1db14,
  spans: [[0x1db14, 0x1db2a]],
  doc: "$2B:$2C−=$90；负落 $DB23 清零尾，非负 $DB29 RTS（$1DB29=RTS 字节确，两路共用该尾）。入口="
      + "JSR 恰 1 站 phys$1dab4（已证 y_off_plus90_vs_camera 正文——与 b215 相机 x 钳位员对称）。b216 全符。",
};
const clamp_camera_y_minus50 = {
  name: "clamp_camera_y_minus50",
  entryPhys: 0x1db2a,
  spans: [[0x1db2a, 0x1db3a]],
  doc: "$2B:$2C−=$50；负 BMI→$DB23（$DB14 清零共用尾），否则 $DB39 RTS（勘正旧注方向反）。",
};

// —— $8852-$88F8 槽运动步进/指针工具组（与已证 $8832 派发同 bank，$88F8 起为
//    objptr_lookup_emit 索引表数据）——
// $8852：门=X==3 走 $88AE 变体、$0730,x bit4(#$10)=0 直接 RTS（b195 补记该
// 在场门，旧注漏）；$07C8,x 递减 ≥0 跳过，翻负清零到点：$03=$07CB,x>>1（兼
// 方向位=LSB）、$02=$07BF,x+$07CB,x；$07C2,x≥0 路 new=$02+$07C2 越 $07CB 则步长
// 取负回绕；<0 路 new=$02−$07C2 下溢(bcs)则步长取负回绕；$07BF,x←new∓$03；置
// $0728,x bit5。
const slot_motion_tick = {
  name: "slot_motion_tick",
  entryPhys: 0x14852,
  spans: [[0x14852, 0x148ae]],
  doc: "门 $0730,x bit4（b195 补）+节拍 $07C8,x 到点后按 $07CB/$07BF/$07C2 三件套双向步进回绕（$07CB LSB=方向），置 $0728 bit5。",
};
// $88AE：X==3 变体：$07C5→$07C8 装载、清 $07BF，$07C2 负则翻正置 bit5。
const slot_alt_path_reset = {
  name: "slot_alt_path_reset",
  entryPhys: 0x148ae,
  spans: [[0x148ae, 0x148d0]],
  doc: "槽装载路径：$07C8,x←$07C5,x；$07BF,x←0(旧注漏记)；$07C2,x 负→取绝对值翻正并 $0728,x|=#$20(bit5)，RTS。",
};
// $88D0：$00:$01 += Y（player_anim_release 已引 JSR $88D0）。
const ptr_add_y = {
  name: "ptr_add_y",
  entryPhys: 0x148d0,
  spans: [[0x148d0, 0x148dd]],
  doc: "16 位指针 $00:$01 += Y 后进位，Y=0 RTS。",
};
// —— $88DD：8 位定点右移乘法原语（b179 逐句对拍重写，最热单例程 10.6 亿 fetch）——
// $02==0 短路 RTS（零乘数最常见，先测省 8 拍）。否则：PHA 保存 X（体内 X 兼
// 8 轮计数器）；A=0 起，每轮：LSR $02——乘数位=1 时 CLC+A+=$03（被乘数），
// 随后 ROR A 把部分积右移入位——8 轮后 STA $02。
// 即 $02 ← ($02 × $03) >> 8（逐位部分积右旋式定点乘，6502 无移位器/乘法的
// 标准范式；旧注"除法/规格化"名不符实，按数据流系乘法——$03=被乘数、
// 部分积只在 A 内右移不进 $02，$02 同时作乘数移位窗）。
// 已证调用方：slot_stream_interp 发射段（插值结果×玩家修正系数）。
const norm_pair_shift8 = {
  name: "norm_pair_shift8",
  entryPhys: 0x148dd,
  spans: [[0x148dd, 0x148f9]],
  doc: "$02←($02×$03)>>8 逐位定点乘（8 轮 LSR/ROR+条件 ADC，$02==0 短路；X 兼轮计数压复原）。b179 勘正乘非除。",
};

// —— $9DBB-$9EE6 对象坐标/标志工具+定点乘派发族 ——
const clear_visible_bits = {
  name: "clear_visible_bits",
  entryPhys: 0x09dbb,
  spans: [[0x09dbb, 0x09dc6]],
  doc: "$4A,x 与 $C7,x 同步清高判定位（#$7F 掩蔽）RTS。",
};
const double_pos16_x = {
  name: "double_pos16_x",
  entryPhys: 0x09dc6,
  spans: [[0x09dc6, 0x09dd2]],
  doc: "($B6,$AD),x += A（8 位加数，高字节 ADC #$00 承进位）RTS；旧注\"自加倍\"不实——反汇编口径 A 为入参，非 $AD,x 回读。",
};
const flag_mirror_clamp = {
  name: "flag_mirror_clamp",
  entryPhys: 0x09dd2,
  spans: [[0x09dd2, 0x09dfd]],
  doc: "Y=$19：$0063,y←($030F,y≥$80?$80:0) 单级阈值量化（旧注\"钳位\"失实：< $80 一律清零，不保值）；$00C7,y←($00C7,y&$7F)|($030F,y<$80?$80:0)（bit7 为 ≥$80 判定的反相镜像）。",
};
const camera_accum_scroll = {
  name: "camera_accum_scroll",
  entryPhys: 0x09dfd,
  spans: [[0x09dfd, 0x09e38]],
  doc: "$00A4 累加 $031D,y（$0325/$00AD 符号修正：$00B6 高字节负支 CLC ADC #$FF 减一，PLP BPL 分流字节确），"
      + "再减 $032D:$0335 增量回写 $031D/$0325，$9E37=RTS 字节确。入口=JSR 恰 20 站（$836C-$9FC2 bank2 "
      + "槽族分布）。b219 全符。",
};
// $9E38：槽运动矢量极坐标→直角分解（勘正旧注：$9EEF=1/4 正弦表非"被乘基表"；
//  派发是 **5 次 LSR**（ph$09eb6-$09eba 五连 4A 字节确），旧注「>>4 非 >>5」两头皆错）：
//  Y=$19 槽；距离 $0316,y==0 即 RTS。角度字节 $030F,y：bit5:0=64 分相位，查 $9EEF
//  (00 07 0d 13 19…) 得 $1A=T[φ]、$1B=T[64−φ]，**bit6=0 才把 $1A/$1B 对调**（$9E5D BNE
//  跳过交换块，方向与更早旧注相反，P5b5 字节+动态双证勘正）。
//  8 轮位移扫描双路 8.8 定点乘：被乘数 $29:$2A=$2D:$2E=$0316,y，$1A 位扫入 $2B:$2C（Y 通道）、
//  $1B 位扫入 $2F:$30（X 通道），尾各 LSR/ROR 一位归位 ⇒ 分量=d×表值>>1。
//  末段 θ 连做 5×LSR 后 AND #$0E ⇒ 索引 = 2×(θ>>6)，**象限=θ 高 2 位**；索引 $9EE7 四臂向量
//  [$9ECB,$9ED2,$9ED9,$9EE0] JMPI 派发（出 span）——四臂=X/Y 两轴加减号组合
//  （xf_pair_* 已证：+/+ / +/− / −/− / −/+），把分解分量按象限写回槽 24 位坐标。
const fixed_point_mul_dispatch = {
  name: "fixed_point_mul_dispatch",
  entryPhys: 0x09e38,
  spans: [[0x09e38, 0x09ecb]],
  doc: "极坐标分解：$0316,y==0 先 RTS(不查表不派发)；否则 $030F,y 角 φ=θ&$3F 查 $9EEF 四分之一正弦表 "
      + "得两系数 T[φ] 与 T[$40−φ]($9E4E SEC/SBC 实为 64−φ)，**θ bit6=0 才对调 $1A/$1B**($9E5D BNE 跳过 "
      + "交换块；旧注「bit6 置位则对调」方向反，P5b5 随动态+字节双证勘正)；各与 $0316,y 做 8 轮移位条件"
      + "累加乘，尾 LSR/ROR ⇒ 分量=d×表值>>1，落 $2B:$2C(Y 通道)/$2F:$30(X 通道)；再按 **5×LSR+"
      + "AND #$0E**（索引=2×(θ>>6)，象限=θ 高 2 位；旧注「(θ>>4)&$0E」错，P5b6 以 ph$09eb6-$09eba "
      + "五连 4A 字节勘正）走 $9EE7 四臂派发，"
      + "四臂只是 X/Y 两轴加减号组合($9ECB=+/+、$9ED2=+/−、$9ED9=−/−、$9EE0=−/+)。动态口径(P5b5 800 帧"
      + "全 slot 采样)：d=0 59 次调用 0 次进臂、d>0 223 次调用 223 次进臂。",
};
// $9ECB/$9ED2/$9ED9/$9EE0：$9F30/$9F4A/$9F64/$9F7E 四组合成对调用尾
// （$9Fxx 变换件的两两组合入口）。b216 四 stub 正文逐字节确：ab=9F30+9F4A、ad=9F30+9F7E、
// cd=9F64+9F7E、cb=9F64+9F4A；向量表 $9EE7-$9EEE 四表项 lo/hi 字节自证（已证 rts_land_9ee6
// 之 $9EE6 RTS 恰在表前收口）。
const xf_pair_ab = {
  name: "xf_pair_ab",
  entryPhys: 0x09ecb,
  spans: [[0x09ecb, 0x09ed2]],
  doc: "JSR $9F30 + JSR $9F4A 组合 RTS（$9ED1=RTS 字节确）。全 PRG 无 JSR/JMP/分支静态入口：向量表 "
      + "$9EE7-$9EEE 四表项【$9ECB/$9ED2/$9ED9/$9EE0】字节确，本员=表项 0，消费机制机层观察项；"
      + "$9ED9/$9EE0 双 JSR $9F64 站与 b213/b215 互证。b216 全符。",
};
const xf_pair_ac = {
  name: "xf_pair_ac",
  entryPhys: 0x09ed2,
  spans: [[0x09ed2, 0x09ed9]],
  doc: "JSR $9F30 + JSR $9F7E 组合 RTS（$9ED8=RTS 字节确）。入口=已证向量表 $9EE7 表项 1（b216）；全 PRG "
      + "$9F30 JSR 站恰 2=$9ECB/$9ED2 双配对员全闭合。字母名与内容交差已注于 b216 家族头注。b217 全符。",
};
const xf_pair_bd = {
  name: "xf_pair_bd",
  entryPhys: 0x09ed9,
  spans: [[0x09ed9, 0x09ee0]],
  doc: "JSR $9F64 + JSR $9F7E 组合 RTS（20 64 9f/20 7e 9f/60 全字节确；$9F7E∈已证 coord_offset_sub_alt_9f7e，"
      + "b221 证）。入口=$9EE7 表项 2 词向量（phys$09ee7 四项 cb 9e/d2 9e/d9 9e/e0 9e 恰对应 xf_pair 四员 "
      + "ab/ac/bd/bc，$9ED9=本员；b216 向量消费观察项候选证据强化，消费机制仍观察）；无 JSR/JMP 静态站。"
      + "b222 全符补入口。",
};
const xf_pair_bc = {
  name: "xf_pair_bc",
  entryPhys: 0x09ee0,
  spans: [[0x09ee0, 0x09ee6]],
  doc: "JSR $9F64＋JSR $9F4A 组合 RTS（20 64 9f/20 4a 9f/60 字节确）。入口=$9EE7 词向量项3（e0 9e@phys$09eed，"
      + "b222 表四项闭合对应 xf 四员），本员自身无静态调用站；二腿 JSR@$9EE3 目标 $9F4A 全库 JSR 恰 2 站（"
      + "$9ECE/$9EE3）与 b220 rts_tail_9f63 注恰 2 站互合；一腿目标 $9F64 亦恰 2 站（$9ED9/$9EE0）互证。b224 全符。",
};

// ---- 第二十一批：槽位帧tick族（bank4 phys$10020-$101a7、$1071f 与
// bank2 phys$08058-$080ca）。bank4 侧 X=$3B 当前槽，bank2 侧扫 $3C/$003C。 ----

// $8020（bank4）：保 X/Y（TXA/PHA/TYA/PHA）；X=$3B；$F4==3 时按 $F5 平移
// $77,x/$80,x 与 $D0:$D1（先压原值）；PHP 后 JSR $806E 再 PLP，Z=0 则做反向
// 平移并复原 $D0:$D1；末尾 PLA 复原 Y/X，RTS。
const slot_scroll_tick_8020 = {
  name: "slot_scroll_tick_8020",
  entryPhys: 0x10020,
  spans: [[0x10020, 0x1006e]],
  doc: "保 X/Y + $F4==3 时 $D1 先压/$D0 后压、$77,x:$80,x 与 $D0:$D1 各 +=$F5（16 位）+ PHP/JSR $806E/PLP + $806E 置 Z 才回退（$77/$80 −=$F5 后弹栈按 $D0 先/$D1 后复原，压弹序 b196 注）+ 复原 Y/X。",
};

// $806E（bank4）：槽状态 tick。X=$3B；$43,x 为正（槽未激活）直接 RTS；激活则
// AND #$7F，≠#$27 时快照 $0359,x→$0392、清 $0371,x bit7、$4A,x bit6 置位则清
// $0369,x；JSR $85AB；再按 $4A,x bit2（AND #$04≠0 早退，b194 勘正旧注 bit4
// 之误）；bit7（BMI）分派：置位走 $8236+$846F+$82ED；未置再分 $3C,x bit2=0 且
// $0369,x<0 → $83B0，否则 $C00C+$80C7+$84CA，末 $80C6 RTS。
const slot_state_tick_806e = {
  name: "slot_state_tick_806e",
  entryPhys: 0x1006e,
  spans: [[0x1006e, 0x100c7]],
  doc: "槽激活门（$43,x bit7）+ 快照 $0359,x→$0392/$0371,x 清 bit7/$4A,x bit6→清 $0369,x + JSR $85AB + $4A,x bit2(#$04) 早退门（b194 勘正 bit4 之误）+ bit7 分派三链后 RTS。",
};

// $80C7（bank4）：槽脚本 tick。$3C,x&3==0 → JSR $8507 后进判定；==1 → JMP
// $81A7（另一入口）；否则 $8203。判定支：JSR $8507/$8560、清 $20、Y=#$02
// JSR $869F、JSR $871F；C=0 走 $813D（再 JSR $869F/$871F 后 RTS），C=1 用
// $19|#\u0080 更新 $0371,x 并按动画号分支 JSR $8601/$88E4/$8994，回写
// $0359,x/$0361,x 后 RTS。
const slot_script_tick_80c7 = {
  name: "slot_script_tick_80c7",
  entryPhys: 0x100c7,
  spans: [[0x100c7, 0x101a7]],
  doc: "$3C,x&3 三态分派 + JSR $8507/$8560/$869F/$871F 取脚本记录 + 动画号分支 + 回写 $0359/$0361。",
};

// $871F（bank4）：脚本记录定位。$0422*2 取脚本表基址 $8B21→$2F:$30；
// Y=$0359,x<<2；从流取 2 字节暂存 $03A9/$03AA 再转作指针；SEC 起在流里
// 逐项比较 16 位与 $29:$2A，不等则 Y+=2 续扫；命中取两项→$03AB/$03AC，
// 置 $2F:$30 与 $1F=0，落穿已证 object_script_engine $877B。
const script_record_resolve_871f = {
  name: "script_record_resolve_871f",
  entryPhys: 0x1071f,
  spans: [[0x1071f, 0x1077b]],
  doc: "$0422*2 取 $8B21 表基→$2F:$30；Y=$0359,x×5（<<2+自加）定记录槽（LDA ($2F),X 全程定槽、X 入口须 0，b194 注）；读 2 字节暂 $03A9/$03AA 转指针后逐项 SEC 比对 16 位与 $29:$2A，≤目标续扫（不等 Y+=2 回跳，已越界 Y+=4 跳读），命中取两项→$03AB/$03AC 置指针 $1F=0 落穿 $877B。",
};

// $8058（bank2）：双槽扫描。Y=0..6 扫 $003C,y：为正或 bit5 置位则跳过，
// 否则压 Y 后 JSR $80AD 跑该槽动画器；再 X=0..1 扫 $3C,x：为负则查 $03CC,x
// ≠#$FF 做偏移同步——$C7,x&$7F≠$7F 且 $43,x&$7F≠$7F 时 $C7,x←$03CE,x（非清零，
// b194 勘正『交换清零』口径）；$03CC,x bit0 置位则反向 $03CE,x←$C7,x 且 $C7,x←#$7F；
// 两径公共尾 $03CC,x+=1；末 JSR $A2A9 后 RTS。
const slot_scan_8058 = {
  name: "slot_scan_8058",
  entryPhys: 0x08058,
  spans: [[0x08058, 0x080ad]],
  doc: "Y<$07 扫 $003C,y（负且 bit5=0 才压 Y JSR $80AD；P5b9 带内实测 787 次扫描环→2361 次槽路由，本链并非每帧都跑，上游放行条件另取证）+ X<$02 玩家双槽偏移同步（$C7,x↔$03CE,x 按 $03CC,x bit0 定向+#$7F 复位，$03CC,x 恒 +1；b194 勘正『交换清理』）+ JSR $A2A9。",
};

// $80AD（bank2）：槽动画器派发。A→$19、TAX；$43,x 为负则 INC $03C1,x；
// A=$43,x 经单条 ASL ⇒ 2×($43,x&$7F) 作索引取 $80CA 向量表。表体实为 **128 项×2B**
// （$80CA..$81A9；P5b9 静态逐项抽出，128/128 全落已证例程，带内实测用到的 idx≤61；旧注
// 「16 项」/b88「40 项」是当年登记口径，不是表长）。
// JMPI $0029 派发。
const slot_animator_jmpi_80ad = {
  name: "slot_animator_jmpi_80ad",
  entryPhys: 0x080ad,
  spans: [[0x080ad, 0x080ca]],
  doc: "A 暂 $19、X=Y；$43,x 为『正』(BPL) 才 INC $03C1,x（b197 勘旧注'为负'方向反）；单条 ASL A ⇒ 索引=2×($43,x&$7F)（ph$080b9=0A 字节确，P5b9 勘『<<2』）取 $80CA 向量对(表体 128 项×2B)→$29:$2A，恢复 X 后 JMPI ($0029)。",
};

// —— 第二十二批（2026-12-02）：bank5 $8205/$820B 倒计时对、$8314/$8317 脚本
// 处理尾、bank4 $A228 恢复尾、bank2 $A310 七槽环尾 ——
// $8205：DEC $074C,x 脚本倒计时；BEQ $8226——出 span 落 player_anim_release
// [0x1421e,0x14245) 的脚本推进段派发（读 $073C/$0744 指针、JSR $8245 移动门
// 循环直至进位）；否则 RTS。
const slot_timer_expiry_8205 = {
  name: "slot_timer_expiry_8205",
  entryPhys: 0x14205,
  spans: [[0x14205, 0x1420b]],
  doc: "DEC $074C,x；零→出 span 进 $8226 脚本推进段（player_anim_release span 内派发，BEQ f0 1c 字节确），"
      + "否则 RTS。入口=JSR 恰 1 站 $81C1（已证 player_slot_scheduler 正文）。b218 全符。",
};
// $820B：DEC $079C,x 备选倒计时；非零跳 $8218；否则 $0728,x|=$80（新命令
// 标记）落穿；$8218：DEC $074C,x；BEQ $821E——出 span 派发已证动画释放三连；
// 否则 RTS。
const slot_timer_flag_820b = {
  name: "slot_timer_flag_820b",
  entryPhys: 0x1420b,
  spans: [[0x1420b, 0x1421e]],
  doc: "DEC $079C,x；BNE $8218；否则 $0728,x|=$80 落穿；DEC $074C,x；零→出 span 派发 $821E，否则 RTS。",
};
// $8314：INY; SEC; RTS——脚本处理者"已消费一字节"共享返回尾。b217 勘：旧注『独立 JSR
// 入口』幻影——全 PRG 无 JSR/JMP/分支静态进入；实际入口=已证 slot_hit_flags_82fe 之
// $8311-13 STA $0728,X 尾落穿（$8302-09 段运行时零痕迹观察保留）。
const ret_iny_sec_8314 = {
  name: "ret_iny_sec_8314",
  entryPhys: 0x14314,
  spans: [[0x14314, 0x14317]],
  doc: "INY; SEC; RTS——脚本处理者共享尾：Y 前进一步、C=1 返回。入口=已证 slot_hit_flags_82fe 之 $8313 "
      + "尾落穿（b217 勘：旧注独立 JSR 入口幻影，全 PRG 无静态 JSR/JMP/分支）。b217 勘。",
};
// $8317：脚本处理者派发向量尾：A&=$3F 取索引，$832C,x→$02、$834A,x→$03 拼
// 向量，X←$0738，INY、CLC，JMPI $0002。$832C/$834A 为向量表数据不属例程，
// 与 slot_animator_jmpi_80ad 同构。
const script_dispatch_jmpi_8317 = {
  name: "script_dispatch_jmpi_8317",
  entryPhys: 0x14317,
  spans: [[0x14317, 0x1432c]],
  doc: "A&=$3F 索引 $832C/$834A 双表向量→$02:$03，X←$0738，INY CLC，JMPI $0002；表为数据。",
};
// $A228（bank4 phys$12228）：PLA/TAY/PLA/TAX/RTS——$A219 四槽循环共享 Y/X 现场恢复尾。
// b212 前驱亲验（phys$12219）：环体=JSR $A5CB（cam_dist_gate_a597 span 内块）+ JSR $A92F
// （gate11_ladder_dispatch_a92f），$A217 BEQ 可跳两 JSR；INC $3B; INX; CMP #$04; BCC $A1E1 回环
// ——旧注成立。入口=$A226 BCC 未取（环尽）落穿；JSR/JMP/分支全 PRG 0 站。前审取 $0A219 误置
// 跨 bank 同 log 地址判『非四槽循环』系审计侧误植（第三现、方向朝内）——原注实对。
const slot_loop_restore_a228 = {
  name: "slot_loop_restore_a228",
  entryPhys: 0x12228,
  spans: [[0x12228, 0x1222d]],
  doc: "PLA TAY PLA TAX RTS——bank4 $A219 四槽循环（phys$12219 亲验：环体 JSR $A5CB+JSR $A92F，"
      + "$A217 BEQ 可跳，INC $3B INX CMP #$04 BCC $A1E1 回环）的 Y/X 现场恢复共享尾。入口=$A226 "
      + "BCC 未取环尽落穿。b212 全符（前审 $0A219 跨 bank 误植之『非环』系误报，原注持）。",
};
// $A310（bank2）：INX; CPX #$07; BCS $A318（出 span RTS 收束）；JMP $A2AB
// （出 span 续环）——$A2AB 七槽扫描环"下一槽"续尾（$A309 BEQ 进入）。
const slot7_loop_tail_a310 = {
  name: "slot7_loop_tail_a310",
  entryPhys: 0x0a310,
  spans: [[0x0a310, 0x0a318]],
  doc: "INX; CPX #$07; BCS→出 span $A318 RTS；JMP $A2AB 出 span 续环——七槽扫描续尾。",
};

// $A22D（bank4）：四槽符号位打包。$0452←0，y=0/$003C,y 符号置 1 → ORA #$01；
// y=1 → ORA #$02 入 $0452；$0453←0，y=2/y=3 同构入 bit0/bit1；末尾 $0453==0
// → BEQ 已证 $A276 SEC RTS，否则落穿已证 $A274 CLC RTS（CC=至少一后对激活）。
// 唯一调用者 $A1D3（scenemode scene_gate_a1c8 尾 JSR；CS 时调用者跳 $A228 跳过四槽扫描）。
// span 止 $12274：$A274/$A276 属已证 cmdstream cc_pair_rts_a274，出界由派发接管。
const slot_sign_pack_a22d = {
  name: "slot_sign_pack_a22d",
  entryPhys: 0x1222d,
  spans: [[0x1222d, 0x12274]],
  doc: "$003C..$003F 符号位打包 $0452/$0453；$0453==0→SEC($A276) 否则 CLC($A274)，落点已证。",
};

// —— 第三十四批（2026-12-02）：bank6 $896A/$8990/$89A1 槽匹配推进族 + bank2 $A318 RTS 落点 ——
// $8990：DEX；($D0,x:$D1,x) 与 ($D4,x:$D5,x) 16 位相等比较。相等→$899D CLC RTS；
// 任一字节不等→$899B/$8995 BNE 直落 $899F SEC RTS（SEC 点不经入口，界内派发接管）。
// 调用者 JSR 恰 2 站 $896A 与 $8986（b215 字节复确认；后者五带零执行）；$189A0=RTS 字节确。b215 全符。
const slot_pair_match_8990 = {
  name: "slot_pair_match_8990",
  entryPhys: 0x18990,
  spans: [[0x18990, 0x189a1]],
  doc: "DEX；$D0:x/$D1:x==$D4:x/$D5:x 相等 CLC 否则 SEC（CC 对 $899D/$899F）——槽坐标对匹配测试。",
};
// $89A1：槽步进推进。STY $33 存 Y；y=1 读 ($2B),y 门字节：X==0 需 bit5（$20），
// X≠0 走 $89B1 需 bit1（$02）；未命中直接 RTS；命中则 LDY $33 恢复 Y，
// ($D0,x:$D1,x)+=1（16 位 ADC）。唯一静态调用者 $896F；RTS $89C4。
const slot_advance_flag_89a1 = {
  name: "slot_advance_flag_89a1",
  entryPhys: 0x189a1,
  spans: [[0x189a1, 0x189c5]],
  doc: "STY $33；X==0 验 ($2B),1 bit5、X≠0 验 bit1；命中则 ($D0,x:$D1,x)+=1；RTS $89C4（正文全字节确）。"
      + "唯一静态调用者 $896F（∈已证 slot_match_advance_896a span）字节确。b217 全符。",
};
// $896A：JSR 已证 $8990 配对匹配；不等(SEC)→BCS $8972 直达 CLC RTS；相等→JSR $89A1
// 推进后同样 CLC RTS。无静态 JSR/JMP 调用点：入口=已证 $8958 span 内 $8965 BCC 跳入。
const slot_match_advance_896a = {
  name: "slot_match_advance_896a",
  entryPhys: 0x1896a,
  spans: [[0x1896a, 0x18974]],
  doc: "JSR $8990 匹配则 JSR $89A1 推进；统一 CLC RTS（正文四指令字节确）。入口=已证 cmp_pair_ind_y_8958 "
      + "span 内 BCC@$8965 唯一站（b217 字节复确，全 PRG 复扫无 JSR/JMP），与 b215 slot_pair_match_8990 "
      + "双站互证。b217 全符。",
};
// $A318（bank2）：单指令 RTS——七槽扫描链汇聚落点。b216：全 PRG 静态进入=BCS@$A313 唯一站
// （已证 slot7_loop_tail_a310 尾，旧注『等』衍——分支复扫仅此一支）；bank5 数据表 phys$1630c/
// phys$16fe2 两处 18 A3 字节对向量候选（机层观察项）；与 pop_rts_dea5 同制式。
const slot7_exit_rts_a318 = {
  name: "slot7_exit_rts_a318",
  entryPhys: 0x0a318,
  spans: [[0x0a318, 0x0a319]],
  doc: "RTS——bank2 七槽扫描链的早退汇聚落点。入口=已证 slot7_loop_tail_a310 尾 BCS@$A313 唯一站，"
      + "全 PRG 无其他静态进入（b216 勘注『等』衍）；$0A318=RTS 字节确。b216 全符。",
};

// —— 第三十五批（2026-12-02）：bank4 $84C9 RTS 落点 + bank5 $82A9 记录镜像写入 ——
// $84C9（bank4）：单指令 RTS——$84CA 场景门（LDA $0422 CMP #$02…）方向的历史汇聚位，
// 无静态 JSR 点；17.7k/2 万帧（transition 落点）。
const rts_lander_84c9 = {
  name: "rts_lander_84c9",
  entryPhys: 0x104c9,
  spans: [[0x104c9, 0x104ca]],
  doc: "RTS——bank4 $84xx 场景门族的汇聚落点。",
};
// $82A9（bank5）：PHA；A+=$07AC,x 掩 $3F 写 $0754,x；$0730,x bit8 置位则 A=#$FF 否则
// A=$0798,x，写 $079C,x；$0794,x 写 $074C,x；PLA；BPL 出界 $82FE（A 正则返），
// 负则落穿出界 $82CC（续段）。无静态 JSR 点（far 对/分支进入），5.7k/2 万帧。
const slot_pos_record_82a9 = {
  name: "slot_pos_record_82a9",
  entryPhys: 0x142a9,
  spans: [[0x142a9, 0x142cb]],
  doc: "A+$07AC,x&$3F→$0754,x；$079C,x←($0730,x bit3 置时 #$FF 否则 $0798,x)（b205 补条件分流，旧注「镜像 $0798→$079C」漏掉 bit3 置位写 #$FF 分支）；$0794→$074C 镜像；PLA 后 BPL/落穿双出界。",
};

// —— 第三十七批（2026-12-02）：$84CA 场景门正文 / $829B 记录尾 / $88F0 脚本旗标派发 ——
// $84CA（bank4，JSR $100B7）：$0422==2 且 $039C 非零才进入槽判定：$92,x≥$70、
// $77,x∈[$B8,$C8)、$3C,x bit1 清零 → 置 $0359,x=1、$0361,x=7、$43,x=$58、
// LDA#$4F JSR $C006（RAM 存根，返 $84FF）RTS。五个出界支只落两个目标：bit1 置→$8500，
// 其余四支（$0422≠2 / $039C=0 / $92,x<$70 / $77,x 越界）→$8506。b210 勘：旧注目标『$8502』
// 在 span 内无任何分支指向，系幻影。入口=全 PRG 扫 JSR $84CA 恰 1 站（phys$100B7）。
// 35 批 $84C9 RTS 落点即其门禁历史汇聚位。
const scene_slot_init_84ca = {
  name: "scene_slot_init_84ca",
  entryPhys: 0x104ca,
  spans: [[0x104ca, 0x10500]],
  doc: "$0422==2&$039C 门；$92,x/$77,x/$3C,x 判定命中则装 $0359/$0361/$43 并 JSR $C006(#$4F)；RTS。",
};
// $829B（bank5）：STA $0754,x；$0728,x |= $20；INY CLC RTS——记录+置位尾。b219 勘：旧注『自
// $8295 取数族分支进入』张冠李戴——静态入口 = BCS@$8272（已证 slot_x_bounds_gate_8270，b216）+
// JMP 恰 2 站 $836A/$8372（已证 stream_fetch_settail_8368/stream_fetch_add754_836d 正文）；
// $8295 系邻员 sta74c_iny_8292/inc_y_clc_rts_8292 span，无进入。16.5k/2 万帧运行时观察保留。
const slot_flag_settail_829b = {
  name: "slot_flag_settail_829b",
  entryPhys: 0x1429b,
  spans: [[0x1429b, 0x142a9]],
  doc: "STA $0754,x；ORA #$20 回写 $0728,x；INY CLC RTS——记录+置位尾（正文全字节确）。入口=BCS@$8272 "
      + "（已证 slot_x_bounds_gate_8270）+ JMP 恰 2 站 $836A/$8372（已证 stream_fetch 双尾员正文）；"
      + "b219 勘：旧注 $8295 取数族分支进入张冠李戴。b219 勘。",
};
// $88F0（bank6）：脚本旗标双链比较器（JMPI 跳表进入，JSR/JMP 全 PRG 0 站）。JSR 已证
// $92D5 取对后 LDY#1 读 ($2B),Y PHA。第一链（X=#$00）按高两位派发：$C0→JSR cmp_pair_8945 /
// $80→cmp_pair_ind_y_8958 / 其余→cmp16_ge_8974；C=0 失败→$8943 PLA 出 span。C=1 或高两位
// ==0 → $891A：PLA+AND #$0C（==0 即命中直落 $893C），否则第二链（X=#$02）：$0C→$8945 /
// $08→$8958 / 其余→$8974，C=0→$8942 RTS（栈已于 $891A 弹）。两链全过→$893C INC $0423 +
// JSR script_cmd_dispatch_8f18 + RTS。b212 勘：旧注『&$C0==0→$8943 PLA RTS 即出』双错——
// BEQ 真目标 $891A（第二链入口，非出口），$8943 实为第一链三支失败汇点。span [188f0,
// 18945)：$8945 起为他例程入口。内部全闭合，界外仅 JSR 出归。
const script_flag_dispatch_88f0 = {
  name: "script_flag_dispatch_88f0",
  entryPhys: 0x188f0,
  spans: [[0x188f0, 0x18945]],
  doc: "($2B),1 旗标双链比较器：第一链 X=#$00 按 $C0 三支 JSR 已证 $8945/$8958/$8974，C=0→$8943 "
      + "PLA 出；C=1 或高两位==0→PLA+AND #$0C（==0 即命中），否则第二链 X=#$02 按 $0C/$08/其余"
      + "同样 JSR，C=0→$8942 RTS；两链全过 INC $0423+JSR $8F18。b212 勘旧注『&$C0==0→$8943 "
      + "即出』——BEQ 真目标 $891A 为第二链，非出口。",
};

// —— 第二十三批（2026-12-02）：bank5 $8195/$8196/$8003 门族、$8298/$82A6
// 脚本返回尾、bank2 $A2AB 槽空判定 ——
// $8195：RTS——空操作返回入口（处理器表直 JSR；$8190 冷段 STA $07F3 落穿
// 入此无害）。
const noop_rts_8195 = {
  name: "noop_rts_8195",
  entryPhys: 0x14195,
  spans: [[0x14195, 0x14196]],
  doc: "RTS@$8195——空操作返回入口(两万帧约 4 万次实测)。——勘：旧注『表直 JSR』机理存疑：全库静态扫 "
      + "JSR $8195(20 95 81) 零站、TBL-$80CA 全幅无 95 81 向量对、JMP ($00AD) 零站；候选机理="
      + "$07F0 RAM 手写向量($8D 40 默认)未证指向，待动态 predprobe 定前驱再具名。已证前驱=spawn_record_"
      + "clear_8179 尾落穿($8192 STA $07F3 续 $8195)。体 1 字节合。b245 勘。",
};
// $8196：$07FE 位门。BIT $07FE 位 7 清→出 span $8204（已证 RTS）；$07FE&$20
// 零→$81B7；$07FE&$40 非零→$81B7；否则 DEC $0722 非零→$81B7，归零则
// $07FF←$0723、JSR $8026（出 span）再汇 $81B7；$81B7 LDX #$07 落穿已证
// player_slot_scheduler 入口 $81B9。
const slot_flag_gate_8196 = {
  name: "slot_flag_gate_8196",
  entryPhys: 0x14196,
  spans: [[0x14196, 0x141b9]],
  doc: "$07FE 位门；清→出 span $8204；$20/$40/$0722 判定汇 $81B7 LDX #7 落穿已证调度器。",
};
// $8003：JMP $8196——bank5 $8000 跳表第二项（项 1 $8000=JMP $8026 同表，b214 字节亲验
// 4C 26 80 / 4C 96 81），JSR 经此进槽位门。$8023 另有 JMP $8196（出 span，$8196 共两跳点）。b214 全符。
const slot_gate_trampoline_8003 = {
  name: "slot_gate_trampoline_8003",
  entryPhys: 0x14003,
  spans: [[0x14003, 0x14006]],
  doc: "JMP $8196——bank5 $8000 跳表项 2（项 1 $8000→$8026 同表，b214 字节亲验），JSR 经此进槽位门"
      + "（两万帧约 4 万次）。b214 逐句对拍全符。",
};
// $8298：INY; SEC; RTS——脚本处理者共享尾（与已证 ret_iny_sec_8314 同构）。
const ret_iny_sec_8298 = {
  name: "ret_iny_sec_8298",
  entryPhys: 0x14298,
  spans: [[0x14298, 0x1429b]],
  doc: "INY; SEC; RTS（c8 38 60 确）——脚本处理者共享尾（进位 1 支，与已证 ret_iny_sec_8314 同构，b217）。入口="
      + "已证前驱 sta74c_iny_8295（STA $074C,x $8295-$8297 无分支必落穿，其旧注互合）；库内无 JSR/JMP/分支站"
      + "（bank5 扫描）。b222 全符补入口。",
};
// $82A6：INY; CLC; RTS——同上构进位 0 支。
const ret_iny_clc_82a6 = {
  name: "ret_iny_clc_82a6",
  entryPhys: 0x142a6,
  spans: [[0x142a6, 0x142a9]],
  doc: "INY; CLC; RTS（c8 18 60 确）——脚本处理者共享尾（进位 0 支，与 ret_iny_sec_8298 同构仅进位向异）。入口="
      + "已证前驱 slot_flag_settail_829b（b219 拍）体 $0754,x←A、$0728,x|=#$20 以 STA 收尾无分支必落穿"
      + "（$82A3-$82A5 字节确）；库内无 JSR/JMP/分支站。b223 全符补入口。",
};
// $A2AB（bank2）：LDA $3C,x; BPL $A310——$A2AB 七槽扫描环环头槽空判定：
// $3C,x 负=有槽续环体（出 span $A2AF），正=空槽跳已证 slot7_loop_tail_a310。
// 与 $A315 JMP $A2AB / $A310 续尾互为闭环。
const slot_empty_gate_a2ab = {
  name: "slot_empty_gate_a2ab",
  entryPhys: 0x0a2ab,
  spans: [[0x0a2ab, 0x0a2af]],
  doc: "LDA $3C,x; BPL→已证 $A310 续尾；负出 span 续环体——七槽环头判定。",
};

// —— 第二十四批（2026-12-02）：bank4 $8500/$85AB 族、bank7 $E7A2 清屏内务 ——
// $8500：$3C,x&=$7F（清最高位）后 RTS；$8506 另有独立 RTS 入口（表直入）
// 一并入 span 尾（b215：$10506=RTS 字节确；全 PRG 无 JSR/JMP 站，『表直入』按运行时观察保留。b215 全符）。
const clear_high_bits_8500 = {
  name: "clear_high_bits_8500",
  entryPhys: 0x10500,
  spans: [[0x10500, 0x10507]],
  doc: "$3C,x&=$7F 清最高位 RTS（含 $8506 独立 RTS 入口同 span）。",
};
// $85AB：LDA $3C,x（ROM 原装 3C 把紧随 AND #$03 NOP 掉——quirk 保留）；
// 非零→出 span $85D2；$4A,x&8==0→出 span $85D2；否则 $4A,x 清 bit3、
// JSR $85D3、$0361,x←$23，==3 再 JSR $8AAC；RTS（$85CC 尾在 span 内）。
const slot_flag_reset_85ab = {
  name: "slot_flag_reset_85ab",
  entryPhys: 0x105ab,
  spans: [[0x105ab, 0x105cd]],
  doc: "$3C,x&$03==0（低两位零，b203 勘旧注「零」）且 $4A,x&8：清 bit3+JSR $85D3+$0361,x←$23（==3 再 JSR $8AAC）RTS；否则出 span $85D2。",
};
// $E7A2：清屏内务三连。读 $BFFF 应答 MMC3 IRQ（PHA 丢弃）；JSR $D83E 清
// OAM 影子；$04A7←#$FC、$0B/$0D=0；一趟收集存活槽（$3C,x 负且 $4A,x&$10
// ==0）索引到 $04,x（计 $0D），空则 JMP $E867（已证 cmd_far_tail）；
// 二趟按 $92:$9B,x 降序冒泡交换 $04/$05；尾段 $00BF,y 二次调整，
// $E865 BCS $E812 外唯一出口=落穿 $E867（出 span）。
// span 止于 $E7B4：$E7B4 起（收集+冒泡+调整全段）由已证
// collect_sort_entities 覆盖，本例程只补其前置内务段。
const screenoff_records_e7a2 = {
  name: "screenoff_records_e7a2",
  entryPhys: 0x1e7a2,
  spans: [[0x1e7a2, 0x1e7b4]],
  doc: "$BFFF 应答+JSR $D83E+$04A7←#$FC+$0B/$0D 清零；$E7B4 起让位已证 collect_sort_entities。",
};

// —— 第二十五批（2026-12-02）：bank6 $804F 槽扫描、bank7 $DBE3 对索引、
// bank5 $83B1/$8270、bank4 $8556 ——
// $804F：七槽激活扫描环。$3B≤x<7 逐槽：$3C,x 负（激活）→JSR $FC83；
// INC $3B 自环至 ≥7 RTS。前驱 $8040 段置 $3B=#4 后落穿进入。
const slot_sweep_804f = {
  name: "slot_sweep_804f",
  entryPhys: 0x1804f,
  spans: [[0x1804f, 0x18061]],
  doc: "x=$3B..6 激活槽($3C,x 负)→JSR $FC83；INC $3B 自环至 ≥7 RTS。",
};
// $DBE3：成对槽索引推进。INX INX（对宽 2）；TXA LSR A（÷2 取对号）TAY RTS。
const x2_pair_advance_dbe3 = {
  name: "x2_pair_advance_dbe3",
  entryPhys: 0x1dbe3,
  spans: [[0x1dbe3, 0x1dbe9]],
  doc: "INX INX(对宽 2)；TXA LSR A TAY RTS——成对条目索引推进尾，C=X bit0。体逐字节合。b237 全符。",
};
// $83B1：bank5 记录写梯公共尾：INY、CLC、RTS（调用方以 C 判继续）。
const inc_y_carry_ok_83b1 = {
  name: "inc_y_carry_ok_83b1",
  entryPhys: 0x143b1,
  spans: [[0x143b1, 0x143b4]],
  doc: "INY CLC RTS（c8 18 60 确）——写梯成功尾（调用方以 C 判继续）。无静态 JSR 站：共享尾以前驱落穿进入，"
      + "含已证 pos_add764_flag8_83a1 体 STA $0728,x（$83AE-$83B0）收尾落穿（b222 互合）。b223 全符补入口。",
};
// $8556：$8507 $0422 派发门的未命中出口：CLC RTS（$10557=RTS 字节确；全 PRG 无 JSR/JMP/分支静态
// 站，『未命中出口』按运行时观察保留。b215 全符）。
const clc_rts_8556 = {
  name: "clc_rts_8556",
  entryPhys: 0x10556,
  spans: [[0x10556, 0x10558]],
  doc: "CLC RTS——$8507 派发门未命中尾。",
};
// $8270：CPX #$04 双分支跳板：≥4→$829B；<4→$82A9（无落穿）。b216 勘：旧注 $82AA 一字之误，
// 字节 90 33 @$8274 目标 $8276+$33=$82A9。入口=BCC 恰 1 站 $826B（已证 player_stream_fetch 正文
// CMP #$C0 后段，全 PRG 唯一静态进入）。
const slot_x_bounds_gate_8270 = {
  name: "slot_x_bounds_gate_8270",
  entryPhys: 0x14270,
  spans: [[0x14270, 0x14276]],
  doc: "CPX #4：CS→$829B、CC→$82A9 双分支跳板（b216 勘：旧注 $82AA 一字之误，字节 90 33 确）。入口="
      + "BCC 恰 1 站 $826B（已证 player_stream_fetch 正文，全 PRG 无其他静态进入）。b216 勘。",
};

// —— 第二十六批（2026-12-02）：bank6 $82F5-$842B/$86DF-$8738 槽定位移动家族
// （整片 L 块逐块收编，块间接力全部走 PC 派发）+ bank4 $85D2/$85D3 ——
const slot_right_probe_82f5 = {
  name: "slot_right_probe_82f5",
  entryPhys: 0x182f5,
  spans: [[0x182f5, 0x1830c]],
  doc: "X=$3B；$29:$2A=$D0:$D1+$10；vs $80,x：小→$831A、等→$8312、大→落穿 $830C。",
};
const slot_pair_fix_830c = {
  name: "slot_pair_fix_830c",
  entryPhys: 0x1830c,
  spans: [[0x1830c, 0x18312]],
  doc: "JSR 已证 pos_right_bias_83a5($83A5) 后 JMP 已证 slot_pair_load_833d($833D)。体 6 字节合。b237 全符。",
};
const slot_left_probe_8312 = {
  name: "slot_left_probe_8312",
  entryPhys: 0x18312,
  spans: [[0x18312, 0x1831a]],
  doc: "LDA $29; CMP $77,x：大→BNE $830C（落已证 slot_right_probe_82f5 span 内：JSR pos_right_bias_83a5 "
      + "+ JMP slot_pair_load_833d）；小→BCC、相等→落穿，两路皆 $831A（已证 slot_left_fix_831a）。"
      + "入口=BEQ@$830A 唯一站（slot_right_probe_82f5 正文；JSR/JMP 0 站）。b213 亲验全符。",
};
const slot_left_fix_831a = {
  name: "slot_left_fix_831a",
  entryPhys: 0x1831a,
  spans: [[0x1831a, 0x1832f]],
  doc: "$29:$2A=$D0:$D1+$EF；$80,x<$2A→$833D、等→$8335、否则落穿 $832F。",
};
const slot_low_pair_fix_832f = {
  name: "slot_low_pair_fix_832f",
  entryPhys: 0x1832f,
  spans: [[0x1832f, 0x18335]],
  doc: "JSR 已证 $83B3 后 JMP $833D。",
};
const slot_low_gate_8335 = {
  name: "slot_low_gate_8335",
  entryPhys: 0x18335,
  spans: [[0x18335, 0x1833d]],
  doc: "LDA $77,x; CMP $29：小/等→$833D（已证 slot_pair_load_833d，BCC 与相等落穿两路）；大→$832F（落已证 "
      + "slot_left_fix_831a span 内：JSR pos_left_bias_83b3 + JMP $833D）。入口=BEQ@$832D 唯一站"
      + "（slot_left_fix_831a 正文；JSR/JMP 0 站）。b213 亲验全符。",
};
const slot_pair_load_833d = {
  name: "slot_pair_load_833d",
  entryPhys: 0x1833d,
  spans: [[0x1833d, 0x18352]],
  doc: "$29:$2A=$92:$9B+$AD:$B6；$4A,x&$C0≠0→$837F（已证 span 内段），否则 $8352。",
};
// —— base_delta 对偶测族（bank12，phys $18352-$183A4；b179 逐句对拍勘正）——
// 同构骨架（承 camera 对偶测族 b175 同一模式）：基址=$D2:$D3+常数 →
//   16 位差测 → 借位支 JSR $8727 取绝对值 → 按符号方向条件调修正件。
//   两员差向相反：$8352 基−目标（低于基→修正），$8374 目标−基（低于基→修正）。
//   常数 $BF/$34/$1F 阈值语义未证（Preserve Uncertainty）。
// 上游链：slot_pair_load_833d 装 $29:$2A 后分流——$4A,x&$C0≠0 直入 $837F
//   （本族第二员体内 Y=#$1F 支），否则经 $8352 第一员。
const base_delta_8352 = {
  name: "base_delta_8352",
  entryPhys: 0x18352,
  spans: [[0x18352, 0x18374]],
  doc: "$2B:$2C=$D2:$D3+$BF；$2D:$2E=$2B:$2C−$29:$2A，借位→JSR $8727 取绝对值后无条件 JSR $83C1；无借位直落 $8374（勘正旧注减法操作数反序）。",
};
const base_delta_gated_8374 = {
  name: "base_delta_gated_8374",
  entryPhys: 0x18374,
  spans: [[0x18374, 0x183a5]],
  doc: "$FC=($0361,x&7==7)?#$1F:#$34；$2D:$2E=$29:$2A−($D2:$D3+$FC)，借位→JSR $8727 后 JSR $83E2，无借位跳修正件 RTS（勘正旧注缺无借位跳过支）。",
};
const pos_right_bias_83a5 = {
  name: "pos_right_bias_83a5",
  entryPhys: 0x183a5,
  spans: [[0x183a5, 0x183b3]],
  doc: "$77,x=$D0+$10、$80,x=$D1+进位 RTS(LDA $D0 CLC ADC#$10 STA $77,x / LDA $D1 ADC#$00 STA $80,x)。入口="
      + "JSR 恰 1 站 $830C∈已证 slot_pair_fix_830c(xrefs 字确，补记)。体逐字节合。b234 全符。",
};
const pos_left_bias_83b3 = {
  name: "pos_left_bias_83b3",
  entryPhys: 0x183b3,
  spans: [[0x183b3, 0x183c1]],
  doc: "$77,x=$D0+#$EF（CLC）、$80,x=$D1+进位（ADC #$00）RTS（a9 ef 18 65 d0 95 77/a5 d1 69 00 95 80 60 "
      + "全字节确）。入口=JSR 恰 1 站 $832F@phys$1832f（∈slot_low_pair_fix_832f 正文；跨 bank 同 log 形式站属主"
      + "各异，b220 类警惕）。b221 全符补入口。",
};
const pos_sub_gated_83c1 = {
  name: "pos_sub_gated_83c1",
  entryPhys: 0x183c1,
  spans: [[0x183c1, 0x183d4]],
  doc: "符号门类：$0369,x 非负→BPL@$83C4 落 $83D4 入已证 pair92_sub_83d4 头——勘：旧注『非负→RTS』不实，"
      + "该腿插邻员体（b224 已自对方侧具名此入口，本侧漏记）；负支 $AD,x−=$2D、$B6,x−borrow $2E "
      + "（SEC/SBC 16 位减）后 $83D3 RTS。入口=JSR 恰 1 站 $8371∈base_delta_8352（b228 补记）。b228 勘。",
};
const pair92_sub_83d4 = {
  name: "pair92_sub_83d4",
  entryPhys: 0x183d4,
  spans: [[0x183d4, 0x183e2]],
  doc: "$92,x/$9B,x −= $2D:$2E RTS（SEC 连减全字节确）。入口=BPL@$83C4 取支唯一站（∈pos_sub_gated_83c1 正文："
      + "LDA $0369,x 号测——正→本员 $92/$9B 减、负支 $AD/$B6 −= $2D:$2E RTS；与 b221 pos_add_dispatch_83e2 "
      + "同 $0369 号门镜像族，bank6 同窗调用）；无 JSR/JMP 静态站。b223 全符补入口。",
};
const pos_add_dispatch_83e2 = {
  name: "pos_add_dispatch_83e2",
  entryPhys: 0x183e2,
  spans: [[0x183e2, 0x18404]],
  doc: "$FC=#$1F 或 $0361,x&7==7→已证 $8417；$0369,x BPL@$83F4 正→已证 $8404（pair92_add_clear_8404 入口，"
      + "b220 互证）；负支 $AD,x/$B6,x += $2D:$2E RTS（全字节确）。入口=JSR 恰 1 站 $83A1@phys$183a1"
      + "(∈base_delta_gated_8374 正文，bank6 同窗调用)；log 同形 $83A1@phys$143a1（bank5 "
      + "pos_add764_flag8_83a1）属主随 bank5 视图（b220 类警惕）。b221 全符补入口。",
};
const pair92_add_clear_8404 = {
  name: "pair92_add_clear_8404",
  entryPhys: 0x18404,
  spans: [[0x18404, 0x18417]],
  doc: "$92,x/$9B,x += $2D:$2E（16 位 ADC 链确）；$030F,x=#$00；RTS@$8416（全字节确）。入口=BPL@$83F4 唯一分支 "
      + "站（∈已证 pos_add_dispatch_83e2 正文）；无 JSR/JMP 站，前驱 $18403=邻员 RTS 收口。b220 全符。",
};
const slot_deactivate_8417 = {
  name: "slot_deactivate_8417",
  entryPhys: 0x18417,
  spans: [[0x18417, 0x18422]],
  doc: "$3C,x=#$00、$041E,x=#$00；JSR countdown_tick_8422($8422)；RTS@$8421。静态零 JSR/JMP 站(xrefs 合)，"
      + "前驱=派发/实测(旧账)；紧邻前员尾 RTS@$8416 阻断落穿。体逐字节合。b248 全符。"
};
const countdown_tick_8422 = {
  name: "countdown_tick_8422",
  entryPhys: 0x18422,
  spans: [[0x18422, 0x1842b]],
  doc: "$0432,x 非零(BEQ 跳尾)则 DEC $0432,x(倒计时)；RTS@$842A。入口=JSR 恰 1 站 $841E(slot_deactivate_8417)。"
      + "体逐字节合。b248 全符。"
};
const delta_negate_8727 = {
  name: "delta_negate_8727",
  entryPhys: 0x18727,
  spans: [[0x18727, 0x18739]],
  doc: "$2D:$2E 二进制取反负 RTS。",
};
const slot_script_index_86df = {
  name: "slot_script_index_86df",
  entryPhys: 0x186df,
  spans: [[0x186df, 0x186fd]],
  doc: "X=$3B；y=$E2,x&$0F 查表 $8705→$042C,x；$63,x 负(bit7)→$86FD 早退不写；否则 ($E0,x&$C0) ASL+条件 OR #$40——机制即 $E0,x 高两位互换(bit7↔bit6)→$042E,x，RTS。",
};
// bank4 $85D2/$85D3：$85AB 族失败落点单字节 RTS + 记录表取数例程。
const rts_85d2 = {
  name: "rts_85d2",
  entryPhys: 0x105d2,
  spans: [[0x105d2, 0x105d3]],
  doc: "单字节 RTS——$8500/$85AB 族失败路径公共落点。",
};
const script_fetch_85d3 = {
  name: "script_fetch_85d3",
  entryPhys: 0x105d3,
  spans: [[0x105d3, 0x10601]],
  doc: "TYA PHA；$2F:$30←$8B21,[$0422·2]；(基+5·$0359,x+2..4)→$29/$2A/$23；PLA TAY RTS。",
};

// —— 第二十七批（2026-12-02）：$8040 前奏、$8276 小门、bank4 $8507 派发块三段 ——
const slot_sweep_preamble_8040 = {
  name: "slot_sweep_preamble_8040",
  entryPhys: 0x18040,
  spans: [[0x18040, 0x1804f]],
  doc: "$3B++；$3B<2 时 BCC 回 $8024（透明出界，编译桩在 slot_frame_step_8020 span 内续跑）；≥2 才 JSR $FC52，$3B=#4 落穿已证 $804F。",
};
const slot_x_gate_pair_8276 = {
  name: "slot_x_gate_pair_8276",
  entryPhys: 0x14276,
  spans: [[0x14276, 0x14293]],
  doc: "b84 延长 span 吞主体 [1427c,14293)：$0794,x=A/$02、$03=$07a4,x、JSR 已证 $88DD、A=$02($0→1)→$0798,x、INY/CLC/RTS(邻 inc_y_clc_rts_8292 不重叠)。原文：CPX #4 双分支：CS→$8295、CC→$827C（与已证 $8270 门同族）。",
};
/* b84 热微段批(entities)：热榜 bank5/bank4/bank2 残段(计算派发落点)。 */
const carry_stub_pair_b20c = {
  name: "carry_stub_pair_b20c",
  entryPhys: 0x0b20c,
  spans: [[0x0b20c, 0x0b210]],
  doc: "CLC/RTS+SEC/RTS 双桩(标志生成)：$B1C1 静态 JMP $B20C 计算跳转落点。入口=静"
      + "态站 phys$b1c1+热(4736)。",
};
const obj_state_gate_b210 = {
  name: "obj_state_gate_b210",
  entryPhys: 0x0b210,
  spans: [[0x0b210, 0x0b276]],
  doc: "$05=0；$04&1==0 → 他窗出口；16 位差值装载组($29=$0e−$08/$2f=$0f−$09 族+TBL 门"
      + "$218 beq 他窗)。入口=JSR 静态站 phys$ad73 log$ad73。",
};
const sec_flag_stub_b4d0 = {
  name: "sec_flag_stub_b4d0",
  entryPhys: 0x0b4d0,
  spans: [[0x0b4d0, 0x0b4d2]],
  doc: "SEC/RTS 单指令桩（38 60 字节确）。入口=JMP $B4D0@$B409（静态 JMP 指令，热 4686，b226 复确）；后随 0xDC "
      + "数据区不涉。b226 全符。",
};
const obj_dist_arbitrate_8a2d = {
  name: "obj_dist_arbitrate_8a2d",
  entryPhys: 0x10a2d,
  spans: [[0x10a2d, 0x10aab]],
  doc: "对象距离仲裁：$0381,x 负→RTS 早退(界内尾 bpl $10aab)；$22=$0359,x；$0381,x&$7f==$19 → "
      + "$77,x<$28?#$18:#$19；==$10 → $80,x!=0?#$10:($77,x<$d8?#$11:#$10)；$0359,x=A；JSR 已证 "
      + "slot_record_ptrs($869F)+script_record_resolve_871f($871F)（勘：旧注『未证』过时，两员早已具名）；"
      + "BCS∧$19==$02 → $22 回写 $0359,x RTS；JSR $85D3；$03a9:$03aa=$29:$2a、$03ad=$23、"
      + "$03ab:$03ac=$29:$2a−$2b:$2c，BPL→回写 RTS；负腿 $0381,x=0、$0361,x=$03ad；RTS。入口=计算派发"
      + "(热 2451×2)＋勘：『静态无 JSR 注记』不实——xrefs 恰 1 站 JSR@$823B∈script_cmd_8236。b231 勘。",
};
const obj_anim_table_scan_8aac = {
  name: "obj_anim_table_scan_8aac",
  entryPhys: 0x10aac,
  spans: [[0x10aac, 0x10b21]],
  doc: "状态表扫描＋距离门：Y=($0422==5)?0:8 扫 TBL-8ACD[Y]（读点 lda $8ACD,Y@$8AB7，===$0359,x 命中，INY×2 环）"
      + "→$0381,x=TBL[Y+2]|$80 RTS；次腿 $8AE9：$0422==$3∧$0359,x==$2∧¬($80,x==3∧$77,x∈[$80,$A0))∧"
      + "$43,x&$7f!=$2b∧$ad,x≥$2b → $43,x=#$2b SEC RTS；余 CLC RTS。span 尾并 TBL-8ACD[20B] 沿先例。入口=主腿 "
      + "JSR 恰 3 站 $834A@phys$1034a∈script_state_switch_8318／$85C9@phys$105c9∈slot_flag_reset_85ab／"
      + "$A495@phys$12495∈slot_service_a470——b225 勘：旧注『静态无 JSR 注记』不实；次腿无静态分支/JSR，"
      + "向量候选 e9 8a@phys$4acc（无属主数据区，热 2451-4900 观察项保留）。b225 勘。",
};
const mode_gate_8507 = {
  name: "mode_gate_8507",
  entryPhys: 0x10507,
  spans: [[0x10507, 0x10533]],
  doc: "$0422==6 且 $0359,x 分段：<4、7..$11、≥$17→已证 $8556；4≤v<7→$8523：=$0379 则 $8556，否则 v−4 查表 $8558(出span) 改写 $0359,x 后 JMP $8544；$12≤v<$17→$8535（b183 补缺枝，旧注整带漏记）。",
};
const mode_gate_alt_8535 = {
  name: "mode_gate_alt_8535",
  entryPhys: 0x10535,
  spans: [[0x10535, 0x10544]],
  doc: "$8507 派发 $0359,x∈[$12,$17) 支(勘：旧注 [7,$12) 系误区间——派发器 $8519/$851B 显式把 [7,$12) 直通 "
      + "$8556 CLC RTS，[4,7) 走 $8523 同构支(查表 $8558·SBC#4)；本支界入=派发器 $851F BCC 全库恰 1 站、JSR "
      + "零站，且 $8507 头要求 $0422==6)。体：CMP $0379 BEQ→$8556 早退(旧注漏记此步)；SEC SBC #$12→TAY，查表 "
      + "$855B,Y 改写 $0359,x，落穿 $8544。体逐字节合。b251 勘。"
};
const slot_state_fix_8544 = {
  name: "slot_state_fix_8544",
  entryPhys: 0x10544,
  spans: [[0x10544, 0x10556]],
  doc: "$4A,x 负跳 #\$23→$43,x；JSR 已证 $85D3；$0361,x←$23；SEC RTS（未命中→已证 $8556）。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};

// —— 第二十八批（2026-12-02）：bank6 $8020 槽帧步进环 + $8061 状态重映射；bank5 $8292 尾 ——
// bank6 $8020：槽帧步进主环（X=0/$3B=0 起步）。每槽：$3C,x 正→JMP 出界 $8040
// （已证 preamble 接管）；负→JSR $FC83 后查 $36,x——负→JSR $8061 再 JMP $803A，
// 否则 JSR 已证 $8081；$803A：JSR $8739 + JSR 已证 $82F5，落穿 $8040 续槽。
const slot_frame_step_8020 = {
  name: "slot_frame_step_8020",
  entryPhys: 0x18020,
  spans: [[0x18020, 0x18040]],
  doc: "槽帧步进环：$3C,x 正出界已证 $8040；负 JSR $FC83，$36,x 负 JSR $8061→JMP $803A，否则 JSR 已证 $8081；$803A JSR $8739+已证 $82F5 落穿 $8040。",
};
// bank6 $8061：槽状态重映射。$43,x&$7F ∈{0,4,$7F} 或 $004A,x 负 → 直接 RTS；
// 否则 Y = ($0369,x 负 ? 4 : 0)，$43,x←Y。
const slot_state_remap_8061 = {
  name: "slot_state_remap_8061",
  entryPhys: 0x18061,
  spans: [[0x18061, 0x18081]],
  doc: "槽状态重映射：豁免态(0/4/$7F)或 $004A,x 负则 RTS；否则按 $0369,x 符号写 $43,x=0/4。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const inc_y_clc_rts_8292 = {
  name: "inc_y_clc_rts_8292",
  entryPhys: 0x14292,
  spans: [[0x14292, 0x14295]],
  doc: "INY CLC RTS 三字节尾（C8 18 60 字节确，紧邻已证 ret_iny_sec_8298=$8298，勿扩）。入口=已证 "
      + "slot_x_gate_pair_8276 体尾 STA $0798,x@$828F 落穿（b226 属主扫描确）。b226 全符。",
};

// —— 第二十九批（2026-12-02）：bank5 $8295 落点尾 + bank6 $92D5 记录对取数 ——
const sta74c_iny_8295 = {
  name: "sta74c_iny_8295",
  entryPhys: 0x14295,
  spans: [[0x14295, 0x14298]],
  doc: "STA $074C,x 主体，INY SEC RTS 尾（落穿已证 ret_iny_sec_8298，b222 互合）。入口=BCS@$8278（b0 1b）取支落点"
      + " 唯一站∈slot_x_gate_pair_8276——b224 勘：slot_x_bounds_gate_8270 门之 BCS@$8272（b0 27）落 $829B="
      + "slot_flag_settail_829b（b219 注，互合），非本员前驱；旧注『$8270/$8276 门 BCS 落点』措辞致歧。b224 勘。",
};
// bank6 $92D5：直线记录对取数。TXA PHA 保 X；$29:$2A←$992D,X（X=2*$0422）双字节记录基址；
// 入口=全 PRG 扫 JSR $92D5 恰 6 站（phys$188C9/$188F0/$18A07/$18A37/$18B12/$18F18，全 bank6）。
// Y=2*$0423 取 ($29),y/$2B、($29),y+1/$2C 字段对；PLA TAX RTS。无内部分支。
const record_pair_fetch_92d5 = {
  name: "record_pair_fetch_92d5",
  entryPhys: 0x192d5,
  spans: [[0x192d5, 0x192f7]],
  doc: "记录对取数：X=2*$0422 → $29:$2A=表 $992D,X:$992E,X；Y=2*$0423 → 取 ($29),Y→$2B、($29),Y+1→$2C；"
      + "PLA 还原 X；RTS。无内部分支。入口=全 PRG 扫 JSR 恰 6 站（phys$188C9/$188F0/$18A07/"
      + "$18A37/$18B12/$18F18，全 bank6）。b211 逐句对拍全符。",
};

// ---- 39 批：bank4 $A278-$A7A6 双人配对记录几何 + $B1F2-$B2BC 翻转/差值工具族 ----
// $A278（JSR $A1D8）：$0452 为 0 直接 RTS；Y=($0452==3)；$0453==2 时 X++；
// JSR $A3FB 写槽 X 记录；$0453==3 再 JSR $A3FB+INX 循环双槽；$0452==3 时
// 起步即 JMP $A2E5 配对服务。返回时 $29:$2A=双槽 X 坐标和、$2D:$2E=差、
// $045E,x 写符号对。
const pair_center_dispatch_a278 = {
  name: "pair_center_dispatch_a278",
  entryPhys: 0x12278,
  spans: [[0x12278, 0x122e5]],
  doc: "$0452/$0453 门控的配对中心调度：JSR $A3FB 逐槽装载，$29:$2A=双槽坐标和、$2D:$2E=差、$045E,x 符号对；$0452==3 直跳 $A2E5（已证邻接入口）。",
};
// $A2E5（$A278 的 $0452==3 支 JMP 入口）：X=($0453==2)——b224 勘，==3 时跳 INX 恒 X=0；两拍 JSR $B272（已证
// 三差值工具）+ 中转 $1B/$1C/$03A9-$03B1，求和/差入 $29-$2E。
const pair_records_average_a2e5 = {
  name: "pair_records_average_a2e5",
  entryPhys: 0x122e5,
  spans: [[0x122e5, 0x1236c]],
  doc: "双槽配对装载：X=#0；$0453==2→X=#1（==3 及其余→X=0，头注同步勘正）；Y=#0/#1 两拍 JSR $B272（已证三差值"
      + "工具），一拍 $1A→$1B、$29→$2F、$2B→$03A9、$2D→$03AB，二拍 $1A→$1C、$29/$2B/$2D→$03AD/$03AF/$03B1；"
      + "和 $2F+$03A9+$03AB→$29:$2A、$03AD+$03AF+$03B1→$2B:$2C（16 位 ADC 链）；差 $29:$2A−$2B:$2C→$2D:$2E，"
      + "差非负→INY（Y=1）、负差 BCC 跳过（Y=0），两路皆落穿 pair_store_slot_a36c——b224 勘：旧注『出口落穿已证 $A36C』"
      + "应具名该员且系『测 $0453/CPX #$03/BEQ』装载体非 RTS。入口=JMP 恰 1 站 $A283@phys$12283（居 "
      + "$0452==3 支）∈pair_center_dispatch_a278 ✓。b224 勘。",
};
// $A36C（上一例程 BCC 落点）：$0453 模式分派，JSR $A41C 门后把 $1B/$29/$2F/
// $03A9/$03AB 写槽记录 $0456/$0458/$045A/$045C/$046C（X 槽），JMP $A416 尾；
// $A395 为 $A41C 返回 Y≠0 的第二槽支；$0453==3 则 BEQ 出至已证 pair_store_both_a3b2。
const pair_store_slot_a36c = {
  name: "pair_store_slot_a36c",
  entryPhys: 0x1236c,
  spans: [[0x1236c, 0x123b2]],
  doc: "配对结果写槽记录(门 JSR 已证 obj_pair_probe_a41c 后 TYA 分派)：Y==0 腿 A/$2F/$03A9/$03AB/$1B→"
      + "$0456/$0458/$045A/$045C/$046C,X；Y≠0 落 $A395 第二槽支 A/$03AD/$03AF/$03B1/$1C→同组——勘：旧注"
      + "『$A395 模式 3 支』归属误(系 Y≠0 门)，头注源表『$29』系流指针误书；且 $0453==3→BEQ→$A3B2(已证 "
      + "pair_store_both_a3b2 直接脱出腿)漏记；共享尾 JMP 已证 $A416。入口=他程 BCC 落点(xrefs 空)。b236 勘。",
};
// $A3B2（外部 JSR $A3BD 等，E 中段入口先例）：$A36C 体的双槽合并版——
// JSR $A41C 门后同时写 X 与 X^1 两槽记录，$A3EB 尾写 $045E 符号对并 JSR $A3FF 补记。
const pair_store_both_a3b2 = {
  name: "pair_store_both_a3b2",
  entryPhys: 0x123b2,
  spans: [[0x123b2, 0x12416]],
  doc: "配对结果双槽合并写入（$A36C 同构双槽版，E 中段入口 JSR $A3BD=xrefs 复核站 log$F591）：JSR $A41C/$A3FF 已证；$A3EB 写 $045E,X←X 自槽标记、$0456,X+1←Y⊕1（旧注「$045E 符号对」不成立——无第二处 $045E 写、无符号操作，Y≠0 取 $03AD/$03AF/$03B1/$1C 组、Y==0 取 $2F/$03A9/$03AB/$1B 组，B202 勘）。",
};
// $A416（$A3AF JMP 落点）：$045E,x=0 后 RTS。入口=JMP@phys$123af——已证 pair_store_slot_a36c
// 正文唯一站（b214 亲验）；$1241B=RTS 字节确。b214 全符。
const slot_zero_rts_a416 = {
  name: "slot_zero_rts_a416",
  entryPhys: 0x12416,
  spans: [[0x12416, 0x1241c]],
  doc: "$045E,x=#$00 清零尾 + RTS（$1241B=RTS 字节确）。入口=已证 pair_store_slot_a36c 之 JMP@$A3AF "
      + "唯一站（b214 亲验）。b214 全符。",
};
// $A41C（JSR $A373/$A3B2 等）：$0390 计数门（==0/1 放行，否则按 $0453/记录
// $004A,y 命中判 $C0 对），INC $038F 满 $30 复位 $0390/$038F；命中支 JMP $A45F 内部尾。
const obj_pair_probe_a41c = {
  name: "obj_pair_probe_a41c",
  entryPhys: 0x1241c,
  spans: [[0x1241c, 0x12463]],
  doc: "配对门探针：$0390 三分支——==0：$A43F 验 $0460,x&#$C0，==0→尾 $A45F(INC $0390 RTS)，非0→INC $0390 "
      + "落计数腿；==1：$0453==$03 径入计数腿，否则 LDY $0456,x 验记录 $004A,y&#$C0==#$C0，非命中→尾 "
      + "$A45F，命中→TYA EOR#$01 TAY（翻转 Y 低位）亦落 $A45F；>1：BNE 径入计数腿——勘：旧注『$0390∈{0,1}"
      + "放行，否则 $004A,y 对 #$C0』两支搅混，实两腿验的对象的与去向各别（==0 腿验 $0460,x==0 即走尾、"
      + "==1 腿验 $004A,y==$C0 命中才走尾）。计数腿 $A449：头 LDY $0456,x 死装载（Y 无消费照录）；INC $038F "
      + "满 #$30→复位 $0390/$038F 清零，未满→$A462 RTS；含内部尾 $A45F。b231 勘。",
};
// $A463：$6A,x 负 → $03A1,x=0 且 JMP $A540（同 span 分类器内）；否则 RTS。
const obj_flag_tramp_a463 = {
  name: "obj_flag_tramp_a463",
  entryPhys: 0x12463,
  spans: [[0x12463, 0x12470]],
  doc: "入口无条件 LDY #$0（负分支亦生效）；$6A,x bit7 置→$03A1,x←0(TYA) 并 JMP $A540（已证分类器内部地址）；否则 Y=0 下 RTS。",
};
// $A470：槽交互大服务——$0460,x=TYA 初始化三影子（$047A/$0389），JSR $A580/
// $85D3/$8AAC（出 span，b201 补溢写），$23→$0363,x；
// 图案段仅 $C1,x≠7∧$45,x&$7F==4 才进：$036B,x←($0422==0?#$80:($79,x==#$A8?#$8A:#$8B))、
// $6C,x=#$82、$0470,x=#6；$C1,x==7 则 $0389,x=#1 直跳图案。$A4EB JSR $A597 门后
// ($D2:$D3+$78)−($94,X+$AF,X / $9D,X+$B8,X) 负则 JSR $B260 翻号，再−$78：≥0 或
// (X==0 且 INC $03A1,x 后≥8)→$A538 bit5 SEC；<$78 且 X≠0→$A540。$A540 冷尾置
// $6A,x|=#$80、$3E,x 清 bit5，bit6 置时按 $0389,x/$0363,x 路由，否则 DEC $0389,x、
// $0420,x=#$13、$45,x=#$2a，或 $45,x&7F≠#$26 写 #$26，CLC-RTS（$0460,x 不涉，
// b201 证伪旧注）。无静态调用点（b201 xrefs 0 命中，旧「JSR $12470 区」取消）。
const slot_service_a470 = {
  name: "slot_service_a470",
  entryPhys: 0x12470,
  spans: [[0x12470, 0x12580]],
  doc: "槽交互大服务：初始化 $0460/$047A/$0389，JSR $A580/$A597 已证邻与 $85D3/$8AC 出 span；图案段仅 $C1,x≠7∧$45,x&$7F==4 时入（b201），$D2:$D3 对距−$78 门控 $3E,x bit5；$A540 冷尾置 $6A,x|=#$80（b201 勘「复位」）、$3E,x 清 bit5，不涉 $0460,x（b201 证伪）。",
};
// $A580（$A47A JSR 入口）：$0448,x 负 → 低 7 位 ×16 或入 $6A,x。
const sprite_merge_a580 = {
  name: "sprite_merge_a580",
  entryPhys: 0x12580,
  spans: [[0x12580, 0x12596]],
  doc: "$0448,x bit7 时取其低 7 位+1(INY 步)再 ×16(ASL×4)并入 $6A,x；BPL 正腿跳 $A596 出 span。"
      + "——勘：旧注『低 7 位 ×16』漏 INY(+1) 一步，实系 (低7位+1)×16。入口=JSR@$A47A 唯站(xrefs 字确)。"
      + "体逐字节合。b242 勘。",
};
// $A597（JSR $A597/$A560 落点，$A596 为前置 RTS 汇）：$Y 存 $19；
// ($D0:$D1)+#$8080 −($79,x/$82,x) → $29:$2A，JSR $B260 已证取负，再减 $19:$00
// 以 C 给距离阈值判定。
const cam_dist_gate_a597 = {
  name: "cam_dist_gate_a597",
  entryPhys: 0x12597,
  spans: [[0x12596, 0x125ee]],
  doc: "相机距门：($D0:$D1)+#$0080−($79,x/$82,x)→$29:$2A（b203 勘旧注「#$8080」——高字节 adc #$00 仅带进位），JSR $B260 已证；再减 $19:$00 出 C（有借位 C=1）；$A596 前置 RTS 汇含于 span。",
};
// $A5EE：槽/配对状态分类器——按 $6C,x/$0456,x/$035B,x/$0361,y/$036B,x/$0043,y/
// $0458/x/$047A,x/JSR $B36A/$B38F/$B54A/$B697/$B6CC/$B506(出 span) 梯级判定，
// 经 $A740-$A772 折算网给 $047E,x 写类别 0..$0A（JSR $A720 中段入口），
// 尾 $A768 复位 $6C,x、$A774 支清 $0466,x/$0460,x。
const slot_classifier_a5ee = {
  name: "slot_classifier_a5ee",
  entryPhys: 0x125ee,
  spans: [[0x125ee, 0x12797]],
  doc: "槽状态分类器：多级门（$6C,x/$0456,x/$0361,y/$047A,x + JSR $B36A/$B38F/$B54A/$B697/$B6CC/$B506/$B6AE 出 span，五十三批收编 $B36A/$B38F/$B506、五十四批收编 $B54A/$B697/$B6CC/$B6AE）；$047E,x←0..4 类号由分支内联直写（$A627←0/$A64A←3/$A695←4/$A6B1←1/$A6B9·$A6E5←2），$A740+ 折算网写的是 $6C,x 状态字节 #$00-#$0A（b193 勘正旧注'经折算网写 $047E,x'目标混记）；$A768 支 $6C,x&$7F==$0A 保留否则写 #$0A；$A774 支 $6C,x≠$01 才清 $0466,x、$6C,x∉{00,01,0A} 才清 $0460,x（b193 补条件）；JSR $A720=比较指令中段借用入口。",
};
// $A797：$0460,x bit7 或 $4C,x/$6C,x 符号联合判后 RTS 汇 $A7A6。
const pair_flag_sink_a797 = {
  name: "pair_flag_sink_a797",
  entryPhys: 0x12797,
  spans: [[0x12797, 0x127a7]],
  doc: "$0460,x bit7 / $4C,x / $6C,x 符号联合门后 RTS（$A7A6 汇）；bpl 正径续 56 批 pair_class_tail_a7a7。",
};
// $B1F2：$046C,x 负 → JSR $B248 已证 setter，否则 JSR $B235；JMP $B206 内部续。
const flip_svc_b1f2 = {
  name: "flip_svc_b1f2",
  entryPhys: 0x131f2,
  spans: [[0x131f2, 0x13203]],
  doc: "双legs服务：$B1F2 腿=无条件 JSR flip_setter_net_b23c 体内腿 $B235+JMP $B206 续；$B1F8 腿=$046C,x bit7 "
      + "分派——负→JSR 同 span 腿 $B248+JMP $B206，非负→$B203 JSR 腿 $B254 落穿 $B206——勘：旧注把两 legs 搅混"
      + "且分派正腿误书 $B235（实 $B254，$B235 唯 $B1F2 无条件腿）；入口字确=分支 BPL@$B1EA(→$B1F2)/"
      + "BCC@$B1B8(→$B1F8)，xrefs 无 JSR/JMP。$B206 续=$0460,x&$C0 判(出 span)。b233 勘。",
};
// $B203：JSR $B254 后入 $B206：$0460,x&$C0==0 且 $45,x 低 7 位!=1 时置 $45,x=1。
const flip_reset_gate_b203 = {
  name: "flip_reset_gate_b203",
  entryPhys: 0x13203,
  spans: [[0x13203, 0x1321a]],
  doc: "JSR $B254（同域已证）后 $0460,x&$C0 门：==0 且 $45,x 低 7 位!=1 则 $45,x=1。",
};
// $B21A：$0311,x 翻 bit7 RTS；$B223：$45,x 低 7 位非 0 则清 0（外部 JSR 双小体）。
const flip_toggle_b21a = {
  name: "flip_toggle_b21a",
  entryPhys: 0x1321a,
  spans: [[0x1321a, 0x13230]],
  doc: "$B21A 翻 $0311,x bit7（EOR #$80 字节确）；$B223 $45,x 低 7 位非 0 则清 0；两独立小体，JSR 外站 "
      + "$B21A=4/$B223=7（$B223 含已证 behave5_stage_dispatch_afef 正文 $B011——与 b217 互证）。b218 全符。",
};
// $B230/$B235/$B23C/$B241/$B248/$B254：$0311,x=#$40/#$C0 与 $65,x bit7 置/清四组合 setter 网
// （b217：入口名单补 $B230/$B235，六员 JSR 站 8/6/8/6/4/2，组合语义见 doc）。
const flip_setter_net_b23c = {
  name: "flip_setter_net_b23c",
  entryPhys: 0x1323c,
  spans: [[0x13230, 0x13260]],
  doc: "$0311,x=#$40/#$C0 与 $65,x bit7 置/清四组合 setter 网：$B230=#$40+清 bit7（尾落穿 $B235）、"
      + "$B23C=#$C0+置 bit7（尾落穿 $B241）、$B248=#$40+置 bit7、$B254=#$C0+清 bit7，全字节确。"
      + "b217 勘：旧注入口名单漏 $B235——六员 JSR 站 8/6/8/6/4/2（$B230/$B235/$B23C/$B241/$B248/"
      + "$B254，其中 $B235/$B241 双站含已证 behave5_stage_dispatch_afef 正文 $B01D/$B019）。b217 勘。",
};
// $B260：$29:$2A 16 位取补。
const neg16_29_b260 = {
  name: "neg16_29_b260",
  entryPhys: 0x13260,
  spans: [[0x13260, 0x13272]],
  doc: "槽 16 位取补（EOR/ADC 进位链）。静态调用点全 xrefs 7 站（b202 补齐，旧注仅列 3 站不完整）：$A519/$A5B5/$AB8C/$AC38/$AD14/$AF13/$B2C7。",
};
// $B272（JSR $A2F5/$A30B/$A3FF 高频热）：三对槽↔记录 16 位差（b195 补高字节
// 实名）：($94,x:$9D,x)−($92,y:$9B,y)→$29:$2A、($AF,x:$B8,x)−($AD,y:$B6,y)、
// ($79,x:$82,x)−($77,y:$80,y)，逐对 JSR $B2BF 已证取绝对值（|$29|→$2B/$2D/$29，
// 符号→$19/$1A）；$19（第一对符号）=0 直接 RTS，否则 $1A|=#$80（后续两对符号
// 经 $1A 滚动 OR 并入）；出口落穿已证 $B2BE RTS。
const pair_diff_triplet_b272 = {
  name: "pair_diff_triplet_b272",
  entryPhys: 0x13272,
  spans: [[0x13272, 0x132be]],
  doc: "三对 16 位差取绝对值：$94/$AF/$79 系槽址 − $92/$AD/$77 系记录址，JSR $B2BF(已证)×3 → $2B/$2D/$29，符号并集入 $1A bit7；出口落穿已证 $B2BE RTS。",
};

// ---- 40 批：高频汇点收割 ----
// $A1D3（已证 scene_gate_a1c8 落穿+其 BEQ $A228 早退）：主槽服务扫描环——
// JSR $A22D 已证邻取 C 早退；JSR $A278 配对中心；X=0..3 环（$3B=2 起）：
// $3E,x 正/$C1,x==#$1E 跳过，JSR $8020(已证)/$A463(已证) 门，$45/x=$12/$5A、
// $4C,x&$43 判定清 $6C/x/$047A/$0460/$0464/x/$0390，JSR $A5CB/$A92F(出 span)；
// 出口落穿已证恢复尾 $A228。
const main_slot_scan_a1d3 = {
  name: "main_slot_scan_a1d3",
  entryPhys: 0x121d3,
  spans: [[0x121d3, 0x12228]],
  doc: "主槽服务扫描环（已证 a1c8 门落穿）：JSR $A22D/$A278/$8020/$A463 已证网 + $A5CB/$A92F 出 span；BCS 早退与出口均落穿已证恢复尾 $A228。",
};
// $84CD（bank5）：正文内部热点（无静态直属入口）。JMPI 分字节跳表（低 $832C/高 $834A，索引
// $00..$1D）表项 16=cb/84 落点=$84CB 冷孪生（自取低字节）——b221 勘，详见 doc。
const stream_ptr_reload_84cd = {
  name: "stream_ptr_reload_84cd",
  entryPhys: 0x144cd,
  spans: [[0x144cb, 0x144d9]],
  doc: "流指针重装（$144CB-$144D8 全字节确：LDA($00),Y｜PHA INY LDA($00),Y STA $01 PLA STA $00 "
      + "LDY#0 RTS）。b221 勘：旧注『JMPI 间接热入口 17.3K 落 $84CD』落点误——$8317 JMPI 跳板分字节跳表"
      + "（低表 $832C/高表 $834A 各 30 字节，索引 $00..$1D，idx0=a5 前项 $8368 已证互证）表项 16 = cb/84 "
      + "→ 落点为冷孪生 $84CB（自取低字节形态）；$84CD 无静态 JSR/JMP 站、PRG 全库无 cd 84 词向量，系正文"
      + "内热点（$84CB 体首指令后达，或携 A 动态间接入——观察项）。静态确证入口：同批已证 timer76c_gate_84a5 "
      + "正文 BNE@$84B3 恰 1 站（流指针续行）+表项 16。17.3K 热观察保留、口径归 $84CB 进入形态。b221 勘。",
};
// $BF00（JSR $AD00 已证调度主环）：$0422==3 才执行——$19/$1A 计数，JSR $B394/
// $B3D8(已证) 门后按表 $BF57,y（数据出 span）设 $0E:$0F=#$02 与 $11:$12=#$40−
// (($0649,x+1)<<3) 视口窗参数，JSR $BF5B(出 span) 逐发。
const mode3_sched_bf00 = {
  name: "mode3_sched_bf00",
  entryPhys: 0x0bf00,
  spans: [[0x0bf00, 0x0bf57]],
  doc: "模式 3 视口窗调度（唯一调用点 JSR $AD00 已证，xrefs 复核唯一）：$19=2×$1A=4 双层环，$B394/$B3D8 已证门 BCS 即整体出环；$0649,x≥2 才组窗：$11:$12=$40−8($0649,x+1)（b205 实化，非表来源）、$0E←表 $BF57[$1A]（数据出 span）、$0F=#$02，JSR $BF5B；非 3 直接 RTS。",
};

// —— 第四十一批（2026-12-03）：bank5 $82CC/$82FE 槽旗标夹取 + 已证 $8317 JMPI
//   跳表（表 $832C/$834A，索引 $00..$1D）落点桩族。五带热：本区两段合计 14.1 万条指令。
// $82CC：已证 $82CA（slot_pos_record_82a9 尾 BPL）未取分支落穿。流字节→$02；
// bit6 置位 → $079C,x ← min($0794,x,$07A0,x)；bit7 置位 → $079C,x ← #$FF（覆写）；
// bit5 置位 → $0730,x |= #$04；落穿 $82FE。
const slot_flag_clamp_82cc = {
  name: "slot_flag_clamp_82cc",
  entryPhys: 0x142cc,
  spans: [[0x142cc, 0x142fe]],
  doc: "流旗标 $02 三向夹取（INY LDA($00),Y STA $02；#$40 位→$079C,x=min($0794,x,$07A0,x)；#$80 位→"
      + "$079C,x=#$FF 覆写；#$20 位→$0730,x|=#$04；全字节复确，位名=零起值位）。入口=已证 $82CA BPL 未取"
      + "落穿（其操作数字节 $142cb 属邻家，不入本 span）；尾落穿 $82FE=CPX #$03（下员入口字节，半开 span "
      + "不含）。b221 全符。",
};
// $82FE：同区第二入口——已证 $82CA BPL 取分支直落 + $82F4 BEQ + $82FB 落穿。
// 槽 0..2 且 $0730,x bit7 清零 → JSR 已证 $88AE（slot_alt_path_reset）；
// 汇合 $830C：$0728,x |= #$30；落穿已证 $8314（ret_iny_sec_8314 INY SEC RTS）。
const slot_hit_flags_82fe = {
  name: "slot_hit_flags_82fe",
  entryPhys: 0x142fe,
  spans: [[0x142fe, 0x14314]],
  doc: "槽<3 且 $0730,x bit7==0 → JSR 已证 $88AE（slot_alt_path_reset）；汇合 $830C $0728,x|=#$30；"
      + "落穿已证 $8314（ret_iny_sec_8314）。三入口字节级亲验（b212 全符）：$82CA BPL 取分支直落、"
      + "$82F4 BEQ、slot_flag_clamp_82cc 尾 $82FB STA 落穿——落穿本无需分支指向，前审按分支扫描误疑。",
};
// $8368（跳表 idx00）：取流字节后直落已证 $829B 置位尾。
const stream_fetch_settail_8368 = {
  name: "stream_fetch_settail_8368",
  entryPhys: 0x14368,
  spans: [[0x14368, 0x1436d]],
  doc: "JMPI 桩 idx00(表 $832C 项 0=68 台账字确)：LDA ($00),y → JMP 已证 slot_flag_settail_829b。体合。"
      + "b237 全符。",
};
// $836D（idx01）：流字节累加进 $0754,x 后同落已证尾。
const stream_fetch_add754_836d = {
  name: "stream_fetch_add754_836d",
  entryPhys: 0x1436d,
  spans: [[0x1436d, 0x14375]],
  doc: "JMPI 桩 idx01（低表 $832C 项1=6d/高表 $834A 项1=83→$836D，b225 表项字节确）：A=($00),y＋$0754,x → "
      + "JMP 已证 slot_flag_settail_829b（b224 具名员）。库内无静态 JSR/JMP 站（桩表分发）。b225 全符。",
};
// $8379（idx03）：有符号 8 位位移叠进 16 位对 $0754,x(高):$075C,x(低)。
// delta≥0：lo=delta+lo，出进位 → INC 高字节（BCS 恒真跳过 DEC）；
// delta<0：lo=delta+lo，无进位 → DEC 高字节。写回 lo，$0728,x|=#$20，INY CLC RTS。
const pos_delta_signed_8379 = {
  name: "pos_delta_signed_8379",
  entryPhys: 0x14379,
  spans: [[0x14379, 0x1439d]],
  doc: "JMPI 桩 idx03(表 $832C 项 3=79 台账字确)：A=($00),Y 有符号位移叠 16 位对 $0754,x:$075C,x——"
      + "正腿 ADC 进位→INC 高，BCS 恒取跳过负极腿(quirk 补记)；负极腿 ADC 无进位→DEC 高；STA $075C,x、"
      + "$0728,x|=#$20、INY CLC RTS。体逐字节合。b237 全符。",
};
// $839D（idx04）：取流字节后按调用者留下的 C 标志短路——C 清 → 直落 $83A1 例程
// 的写入段（$83A6，跳过其取数），C 置 → 落入 $83A1 入口。
const stream_fetch_bcc_gate_839d = {
  name: "stream_fetch_bcc_gate_839d",
  entryPhys: 0x1439d,
  spans: [[0x1439d, 0x143a1]],
  doc: "JMPI 桩 idx04（低表 $832C 项4=9d 字确，项 0..7=68 6d 75 79 9d a1 b4 bb）：LDA ($00),y 后 BCC $83A6"
      + "（C 清则跳过 $83A1 的取数段直落写入段；C 置落入 $83A1 入口）。逐字节合。b231 全符。",
};
// $83A1（idx05）：流字节累加进 $0764,x，置 $0728,x bit3，INY CLC RTS。
const pos_add764_flag8_83a1 = {
  name: "pos_add764_flag8_83a1",
  entryPhys: 0x143a1,
  spans: [[0x143a1, 0x143b1]],
  doc: "JMPI 桩 idx05（分字节跳表低 $832C[5]=a1/高 $834A[5]=83 字节 pair 确，b221 表制互证）：$0764,x += "
      + "($00),y；$0728,x|=#$08（全字节确）；尾 INY CLC RTS（$83B1-$83B3）属已证 inc_y_carry_ok_83b1（出 "
      + "span——STA $0728,x 跨 $83AE-$83B0 本员含）；$83A6=$839D BCC 免取数入口（字节对确）。b222 全符。",
};


// —— 第四十二批（2026-12-03）：bank2 $9F30-$A072 脚本流坐标平移四件套 +
//   槽位流工具群。五带热：本区 tile 合计约 12.4 万条指令。
// $9F30/$9F4A 加版、$9F64/$9F7E 减版：**24 位**坐标三字节 += $2F:$30 或 $2B:$2C（含进/借位链）。
// 入口=已证 xf_pair_ab/ac/bd/bc（$9ECB..$9EE5）体内 JSR（xrefs 各 2 站点）。
const coord_offset_add_9f30 = {
  name: "coord_offset_add_9f30",
  entryPhys: 0x09f30,
  spans: [[0x09f30, 0x09f49]],
  doc: "24 位加：$00A4,Y+=$2F；$0077,Y+=$30+进位；$0080,Y+=进位（ADC #$00 仅带进位）——即 X 通道 "
      + "$80:$77:$A4（LSB 在 $A4）。入口=已证 xf_pair_ab/ac JSR。共用单元警示（P5b6）：$00A4,x 同时是"
      + "已证 anim_walk_fwd_8287/anim_walk_back_82f3 动画累加器的 LSB（ph$082c5 起 `LDA $A4,X/CLC/"
      + "ADC #$80/STA $A4,X` 再进位 $AD,x、$B6,x，字节确）⇒ 帧末 24 位 X 投影含动画通道增量，"
      + "只有本件入口↔RTS 之间的事件级 Δ 才是纯内核位移（v3 事件流因此按变换件前后取值，见 "
      + "workshop/tools/domain_trace.js v3 注）。",
};
const coord_offset_add_alt_9f4a = {
  name: "coord_offset_add_alt_9f4a",
  entryPhys: 0x09f4a,
  spans: [[0x09f4a, 0x09f63]],
  doc: "24 位加：$0089,Y+=$2B；$0092,Y+=$2C+进位；$009B,Y+=进位（ADC #$00 仅带进位）——三条 stride-9 "
      + "字段表。入口=JSR 恰 2 站 phys$09ECE/phys$09EE3=已证 xf_pair_ab/xf_pair_bc。b212 勘：旧注"
      + "抄邻家 coord_offset_add_9f30 的 xf_pair_ab/ac 未核站——ac 站实 JSR $9F7E。",
};
const coord_offset_sub_9f64 = {
  name: "coord_offset_sub_9f64",
  entryPhys: 0x09f64,
  spans: [[0x09f64, 0x09f7d]],
  doc: "24 位减：$00A4,Y-=$2F；$0077,Y-=$30+借位；$0080,Y-=借位（SBC #$00 仅带借位）——三条字段表。"
      + "入口=JSR 恰 2 站 phys$09ED9/phys$09EE0=已证 xf_pair_bd/xf_pair_bc（b215 字节复确认，与 "
      + "b213 alt 二员入口表互证）。b215 全符。",
};
const coord_offset_sub_alt_9f7e = {
  name: "coord_offset_sub_alt_9f7e",
  entryPhys: 0x09f7e,
  spans: [[0x09f7e, 0x09f97]],
  doc: "24 位减：$0089,Y-=$2B；$0092,Y-=$2C+借位；$009B,Y-=借位（SBC #$00 仅带借位）——三条 stride-9 "
      + "字段表。入口=JSR 恰 2 站 phys$09ED5/phys$09EDC=已证 xf_pair_ac/xf_pair_bd。b212 勘：旧注"
      + "抄邻家 coord_offset_sub_9f64 的 xf_pair_bd/bc 未核站——bc 站实 JSR $9F4A。",
};
// $9F98：槽流游标倒计时。DEC $55,x 计时；未归零 BPL@$9FBE 共尾 RTS；归零消费流：$5C,x 游标
// →($29),y；bit7 清→BPL 落 $9FB6 尾（STA $C7,x+计时重置+游标前进）；bit7 置且 #$FE→游标清零
// 重取；其余→$9FB1 剥位写 $43,x。b222 勘：旧注『BPL 落点 $9FBB 非法址从不执行』不实。
const slot_stream_countdown_9f98 = {
  name: "slot_stream_countdown_9f98",
  entryPhys: 0x09f98,
  spans: [[0x09f98, 0x09fb1]],
  doc: "DEC $55,x 未归零→BPL@$9FBE 共尾 RTS——b222 勘：旧注『$9F9A/$9FA5 BPL 落点 $9FBB 系指令中段非法址、"
      + "从不执行』双误：$9F9A BPL 落点实为 $9FBE=RTS（合法且为常态回返路）；$9FA5 系 BNE（非 BPL）落 $9FB1 "
      + "剥位体（AND #$7F→STA $43,x RTS，合法且执行）。否则 A=($29),Y（$5C,x 游标）取流：bit7 清→BPL 落穿 "
      + "$9FB6 尾（STA $C7,x + ($2B),Y→$55,x 计时重置 + INC $5C,x 游标前进 + $9FBE RTS）；A==#$FE→游标清零重取"
      + "后 JMP $9FB6；其余 bit7→$9FB1 剥位写 $43,x RTS（span 止 $9FB1 不含该 5 字节，属实但理据改）。入口=JSR "
      + "恰 4 站 $8CD0/$8F24/$9148/$A387 复确（$A387∈state_transition_a370，b218 证）。b222 勘。",
};
// $9FB1：已证 slot_stream_countdown_9f98 体内 BNE@$9FA5 中段入口（无静态 JSR/JMP；$9F9A/$9F9F 两处 BPL 目标各为 $9FBE/$9FB6——b234 勘：旧注 BPL 支别误书）。
const stream_strip_high_9fb1 = {
  name: "stream_strip_high_9fb1",
  entryPhys: 0x09fb1,
  spans: [[0x09fb1, 0x09fb6]],
  doc: "A &= #$7F → $43,x；RTS。入口=已证 slot_stream_countdown_9f98 体内 BNE@$9FA5——勘：旧注『$9F98 BPL』"
      + "支别误：$9F9A BPL→$9FBE、$9F9F BPL→$9FB6；全行分支扫描指向 $9FB1 唯 $9FA5 BNE。体合。b234 勘。",
};
// $9FB6：流尾——A 写 $C7,x，定时器 ← ($2B),y，游标 $5C,x++。
const stream_tail_timer_9fb6 = {
  name: "stream_tail_timer_9fb6",
  entryPhys: 0x09fb6,
  spans: [[0x09fb6, 0x09fbe]],
  doc: "$C7,x=A；$55,x=($2B),y；INC $5C,x；RTS（体三写一增字节合）。入口——勘：旧注只记 $9F98 内 "
      + "JMP $9FB6@$9FAE 一路，实另有 BPL@$9FA1→$9FB6 ∈ slot_stream_countdown_9f98 第二路"
      + "（b227 新证，旧注入口低计）；RTS@$9FBE 属已证 rts_tail_9fbe，勿扩。b227 勘。",
};
// $9FBF：三连 JSR 全部已证（camera_accum_scroll $9DFD / fixed_point_mul_dispatch
// $9E38 / …$A370），本体即桩。
const triple_jsr_9fbf = {
  name: "triple_jsr_9fbf",
  entryPhys: 0x09fbf,
  spans: [[0x09fbf, 0x09fc9]],
  doc: "JSR 已证 $A370/$9DFD/$9E38 + RTS。",
};
// $9FC9：$041E,y 减 A 下限 0。
const counter_sub_floor_9fc9 = {
  name: "counter_sub_floor_9fc9",
  entryPhys: 0x09fc9,
  spans: [[0x09fc9, 0x09fd9]],
  doc: "$1D=A；$041E,y -= $1D，BCS 清否则置 0（下限夹取）。入口=JSR×7（$93A1..$96C7/$BFCF）。",
};
// $9FD9：槽 x → ZP $0077/$0080 加 $29；bit7 槽尾接 $9FF5。
const slot_to_zp_offset_9fd9 = {
  name: "slot_to_zp_offset_9fd9",
  entryPhys: 0x09fd9,
  spans: [[0x09fd9, 0x09ff5]],
  doc: "$0077:$0080,y = $77,x:$80,x + $29；$29 bit7 → $0080,y -= #$01 后落穿 $9FF5。" +
       "入口=JSR×10。",
};
// $9FF5：已证 $9FD9 BPL 落穿中段入口（无静态调用点）。
const slot_record_copy_9ff5 = {
  name: "slot_record_copy_9ff5",
  entryPhys: 0x09ff5,
  spans: [[0x09ff5, 0x0a026]],
  doc: "$0092/$009B,y ← $92/$9B,x；$00AD:$00B6,y ← $AD:$B6,x + $2A；" +
       "$030F,y ← ($63,x<0 ? #$40 : #$C0)；$0359,y ← $0359,x；RTS。",
};
// $A026：槽位停用重置（全 PRG 最大扇入点：JSR 恰 110 站且全在 bank2，b216 全库扫描勘旧注
// 『约 40』低计）。
const slot_reset_deactivate_a026 = {
  name: "slot_reset_deactivate_a026",
  entryPhys: 0x0a026,
  spans: [[0x0a026, 0x0a03e]],
  doc: "$43,x |= #$80；$55/$5C,x=0；$031D/$0335,x=0；$032D,x=#$FF（槽停用重置，正文全字节确，$A03D=RTS）。"
      + "入口=JSR 恰 110 站全在 bank2（b216 全库扫描，旧注约 40 低计）。b216 勘。",
};
// $A03E：按 $030F,x 象限镜像写 $63,x bit7。
const slot_dir_from_shadow_a03e = {
  name: "slot_dir_from_shadow_a03e",
  entryPhys: 0x0a03e,
  spans: [[0x0a03e, 0x0a04c]],
  doc: "Y=#$00 预置；$030F,x≥$80(BCS)→STY $63,x=#$00；<$80→LDY#$80→$63,x=#$80——勘：旧注『bit7=…(保低 "
      + "7 位)』失准：STY 整字节覆写 $63,x，低 7 位清零无保留逻辑。体逐字节合。b238 勘。",
};
// $A04C：$A03E 后再翻 bit7。
const slot_dir_flip_a04c = {
  name: "slot_dir_flip_a04c",
  entryPhys: 0x0a04c,
  spans: [[0x0a04c, 0x0a056]],
  doc: "JSR 已证 slot_dir_from_shadow_a03e($A03E)；$63,x ^= #$80(LDA/EOR#$80/STA)；RTS@$A055。"
      + "体逐字节合。b245 全符。",
};
// $A056/$A060：玩家槽(0..1)门读/夹取。注意 xrefs 显示 "$A056 调用者 phys$834a"
// 实为已证 JMPI 跳表 $834A 表字节假阳性，真实调用者 JSR×16（xrefs 全库扫共 17 站，$834A 除外）。
const player_slot_gate_read_a056 = {
  name: "player_slot_gate_read_a056",
  entryPhys: 0x0a056,
  spans: [[0x0a056, 0x0a05f]],
  doc: "X<2 时 $0391 = $92,x；否则 RTS。——勘：旧注『入口=JSR×17』误计——PRG 全库扫 20 56 A0 共 17 站，"
      + "含已证 JMPI 表槽 $834A 字节巧合假阳性(槽内容 56 A0=向量 $A056)，真实 JSR=16。"
      + "体逐字节合。b239 勘。",
};
const player_slot_gate_clamp_a060 = {
  name: "player_slot_gate_clamp_a060",
  entryPhys: 0x0a060,
  spans: [[0x0a060, 0x0a073]],
  doc: "X<2 且 $0325,x 负且 <#$F9 → $0325,x=#$F9（下界夹取，BCS@$A06B 跳 $F9 及以上）。"
      + "入口=JSR×4($8369/$83a3/$83e1/$86a8)+$D582(bank6)，xrefs 共 5 站字确。"
      + "体逐字节合(尾 RTS@$A072)。b239 全符。",
};

// $A073：模式 9 场景脚本流加载器。$0422==9 才动作，否则 BNE $A0CB（已证 jmp_a0d7_a0cb stub）。
// LDY $065D 读流表 $A0B7（数据出 span）：bit7=1 行标记→INC $065E，$065E≤(标记&$7F) 上限即
// 出 $A0B6；越限 INC $065D + $065E=0（行游标清零，非回卷表首）；#$7F（正值）终止→清 $065D；
// 数据字节——(v&$70)>>4→Y、v&$0F→$0653,Y、INC $065D。三路皆汇 $A0B6（已证 scenestream_tail_
// a0b6 之 RTS，弹栈与 PC 无关，透明交回机器执行；前驱探针链 $A073→$A0B6→…→$A0CB→$A0D7）。
// $A097/$A0A3 为体内分支中段。入口=已证 $800E JSR（全 PRG 唯一站）。b213 勘：旧注『#$00→终止』
// 错——终止符 #$7F；『越界回卷表首』实为 INC $065D+行游标清零；『ASL $4C+$0653,x 置位』幻影。
const script_stream_loader_a073 = {
  name: "script_stream_loader_a073",
  entryPhys: 0x0a073,
  spans: [[0x0a073, 0x0a0b6]],
  doc: "模式 9 脚本流加载：$0422==9 才动作（否则 BNE 已证 jmp_a0d7_a0cb）；LDY $065D 读表 $A0B7——"
      + "行标记(bit7)→INC $065E，≤(v&$7F) 出，越限 INC $065D+$065E=0；#$7F 终止→清 $065D；数据字节"
      + "(v&$70)>>4→Y、v&$0F→$0653,Y、INC $065D；三路汇已证 $A0B6 RTS 透明交回。入口=JSR $800E 唯一"
      + "站。b213 勘：终止符 #$7F 非 #$00；『回卷表首』实为游标推进+行清零；『ASL $4C 置位』幻影。",
};


// —— 第四十三批（2026-12-03）：bank2 $81CA/$81F2 槽服务双尾块。
// 入口(P5b5 动态 bank 探杆勘，原「4 站」记载作废)：原记「全 PRG 扫 JSR $81CA 恰 4 站
// phys$18229/$1824F/$182C1/$18458」系跨 bank 同名逻辑址误归——4 站位于 bank6 的 $8000 窗，运行时
// 解析到 bank6 dock phys$181ca(=已证 state_write_table_81ca：状态/角表装载，不碰 $0316)，与本例程
// 无关。本例程动态入口=bank2 槽状态派发尾跳：f3225/3261/3284/3371/3900-3957 等帧 $0316,0 写手
// ph$81ce(探杆 PC+1 读数 $81d1) b2、栈顶恒 ret$8067(=ph$08065 JSR $80AD 7 槽动画派发链内尾跳)。
// 本 bank 静态 JMP/分支入口仍为 0。b210 勘：旧注『bank2 调度孪生段
// $81B9/$81C4/$81C7 落穿』系跨 bank 同 log 地址误植——那串 log 属 bank5 phys$141B9 已证
// player_slot_scheduler；本 bank 的 phys$081B0-$081C9 是数据，永不落穿进来。
// $81CA：槽衰减尾——$0316,x >>=1；$43,x 若已负→BMI 直落 $81EB 尾（$4A/$C7 两段全跳过），
// 否则 $43,x|=#$80；
// $4A,x &= #$3C；$C7,x 低 7 位 ≥3 钳为 2；落穿 JSR 已证 $9E38/$9DE5 + RTS。
const slot_decay_tail_81ca = {
  name: "slot_decay_tail_81ca",
  entryPhys: 0x081ca,
  spans: [[0x081ca, 0x081f2]],
  doc: "$0316,x 逻辑右移 1(STA ph$81ce，无条件写回)；$43,x 已负→BMI 直落 $81EB 尾（不清 $4A、不钳 "
      + "$C7）；否则 $43,x|=#$80、$4A,x&=$3c、$C7,x 低 7 位 ≥3 时钳 #$02；尾 JSR 已证 $9E38 + JSR 已证 "
      + "$9DE5 + RTS。入口(P5b5 动态勘，替换旧「JSR 恰 4 站」记载)：那 4 站 phys$18229/$1824F/$182C1/"
      + "$18458 在 bank6 窗内解析到 dock phys$181ca(state_write_table_81ca)，与本例程无调用关系；本例程"
      + "静态 JSR/JMP/分支入口均 0，动态入口=bank2 槽状态派发尾跳(写事读 ph$81d1=STA ph$81ce 之 PC+1，"
      + "b2，X=槽号，栈顶 ret$8067=ph$08065 JSR $80AD 动画派发链)。b210 勘：旧注『已证 $81C7 落穿』系跨 "
      + "bank 同 log 地址幻影（真身属 bank5 调度器）；负路跳过 $4A/$C7 两段旧注未记。"
      + "频率口径(P5b5，tape_play1 f3100-3400+3900-4400)：非逐帧——slot0 口径 800 帧内本尾仅写 18 次且 "
      + "pre 恒 0(未真正折半过非零 d)；行走段 f3227 装载 d=4 后至 f3243 清零前本尾零次执行 ⇒ 禁止把本尾"
      + "引作「行走→滑行=距离逐帧衰减」机制(该说 P5b5 作废：滑行=ph$8812 一次性 LDA #$03 装载后保持匀速)。",
};
// $81F2：槽停用重启尾——$43,x 非负→JSR 已证 $A026，负(BMI)直跳 $8219（b201 方向勘）；$4A,x &= #$3E；
// $0316,x ← 表 $8240（24B 出 span）按 $BF,x 索引；$55,x=#$04；
// $5C,x ← 表 $8254 按 $C7,x 低 7 位（<3）索引；$55,x 过 5 清零并消费 $8258 序列表。
const slot_restart_tail_81f2 = {
  name: "slot_restart_tail_81f2",
  entryPhys: 0x081f2,
  spans: [[0x081f2, 0x0823f]],
  doc: "$4A,x &= #$3E；$0316,x=$8240[$BF,x]；$55,x=4；$5C,x=$8254[$C7,x]；" +
       "INC $55,x ≥5 →清零并消费 $8258 序列写 $C7,x，$5C,x 超 3 才回卷（b201 阈值紧化）。" +
       "无静态 JSR/JMP 调用点（b201 全-PRG 字节扫 0 命中，旧注「$88D0 JSR」证伪——b196 型第二现；$81F1 为 RTS，「后落穿」亦不成立），入口=已证 $80AD 动画器配对向量表 phys$80CA vec1 + bank1 向量表 phys$41EB 区字节对 f2 81 实证动态。尾 RTS $823F 出 span 透明；" +
       "表 $8240-$825B 出 span（前驱实证 $8241/$8244 表址被执行，勿划数据）。",
};


// —— 第四十四批（2026-12-03）：bank2 $8343-$8417 槽初始化/服务尾块族 7 例程。
// 前驱探针实证：$8343/$8366 族入口=已证 $80AD(slot_animator_jmpi_80ad) 派发；
// $837F/$8397 为热内联块（$837F←$833D 址、$8396 链）；$83AD 入口=已证
// stream_fetch_bcc_gate_839d(bank5) 出 span 落穿（transition $83AC→$83AE 实证）。
// 族内 JSR 全已证（$A026/$A056/$A060/$9DE5/$9E38/$9DFD/$C006）。
const slot_init_tail_a_8343 = {
  name: "slot_init_tail_a_8343",
  entryPhys: 0x08343,
  spans: [[0x08343, 0x08366]],
  doc: "槽初始化 A 版：BMI 门(冷)→JSR 已证 $A026+JSR 已证 player_slot_gate_read_a056($A056)；"
      + "$0316,x=#$00/$0325,x=#$09/$C7,x=#$05；$4A,x|=#$80；JSR 已证 far_jump_bank5_c006($C006) "
      + "far #$1D；尾落穿 $8366 服务尾。入口=已证 slot_animator_jmpi_80ad 派发。"
      + "——勘：漏 JSR $A056 一步(b241 兄弟 slot_init_tail_b_83ad 同款第二例)。体逐字节合。b245 勘。",
};
// 注：$8370-$8396 段（$837F 链）前驱来源疑为 bank5 已证区派发（窗口混读），
// 本批 tail_a span 止 $836F 让位该段，待后批 predprobe 定窗再勘。
const slot_service_tail_a_8366 = {
  name: "slot_service_tail_a_8366",
  entryPhys: 0x08366,
  spans: [[0x08366, 0x0836f]],
  doc: "服务尾 A 版：JSR 已证 $9DE5/$A060/$9DFD + RTS@$836F。入口=已证 slot_animator_jmpi_80ad 派发 + "
      + "slot_init_tail_a_8343 尾落穿。体逐字节合。b245 全符。",
};
const slot_timer_clear_8397 = {
  name: "slot_timer_clear_8397",
  entryPhys: 0x08397,
  spans: [[0x08397, 0x083ad]],
  doc: "DEC $55,x 归零→$0316,x=0；JSR 已证 $9DE5/$A060/$9E38/$9DFD；RTS@$83AC(span 内)。——勘：旧注『RTS "
      + "出 span 落穿 $83AD』机理误——RTS 即返回无落穿路径(紧邻 RTS 阻断)，$83AD 自有入口=TBL-$80CA "
      + "idx8(见 slot_init_tail_b_83ad)，旧注『前驱实证 932 次』存为派发器续流观测。注意与 bank5 已证 "
      + "stream_fetch_bcc_gate_839d($1439D) 仅逻辑址同名非孪生($143AD 字节字确异码)。"
      + "体逐字节合。b241 勘。",
};
const slot_init_tail_b_83ad = {
  name: "slot_init_tail_b_83ad",
  entryPhys: 0x083ad,
  spans: [[0x083ad, 0x083de]],
  doc: "槽初始化 B 版：BMI@$83AF 负腿跳 $83DE(出 span 冷尾，b240 注)；正腿 JSR 已证 $A026/$A056"
      + "(旧注漏 $A056 一步)；$0316,x=#$04/$0325,x=#$09/$C7,x=#$05；$4A,x|=#$80；JSR $C006 far #$1D；"
      + "X<2 且 $030F,x==0→$0316,x=0。——勘：入口旧注『$839D(bank5) 出 span 落穿』不成立——紧邻 "
      + "$83AC 尾 RTS 阻断且 $143AD 系异码(非孪生)；静态 JSR/分支扫描零站，补 TBL-$80CA idx8 表对"
      + "(AD 83@phys$80DA 字确)。体逐字节合。b241 勘。",
};
const slot_init_tail_b_cold_83de = {
  name: "slot_init_tail_b_cold_83de",
  entryPhys: 0x083de,
  spans: [[0x083de, 0x083e8]],
  doc: "B 版冷尾：JSR 已证 $9DE5/$A060/fixed_point_mul_dispatch($9E38)+RTS。——勘：旧注『出 span 入 $83E4"
      + "已证孪生覆盖区外』过时——$83E4-$83E7 在 span 内(JSR $9E38+RTS@$83E7)；BMI 落点实 $83AF"
      + "(旧注 $83AD 错位 2)，且漏 BCS@$83D2/BNE@$83D7 两界内跳入。入口=四落点(五带冷)。"
      + "体逐字节合。b240 勘。",
};
const slot_service_tail_c_840e = {
  name: "slot_service_tail_c_840e",
  entryPhys: 0x0840e,
  spans: [[0x0840e, 0x08417]],
  doc: "服务尾 C 版：JSR 已证 $9DE5/$9E38/$9DFD(三连字确)+共享尾 RTS@$8417(即 b248 slot_deactivate_8417 入口本尊，"
      + "该批记录作 $8416 系笔误)。勘：旧注『$8317 跳表目标』不实——全库 $0E,$84 向对零、JSR $840E 零、界内分支"
      + "落点恰 1=BMI@$83ED(前块 $83EB LDA $43,X 起界字确，$83EA RTS 后界)；span 前 $840B JSR $C006 属 bank7 "
      + "$C000 far-jump 跳板族(far_jump_bank5_c006 注记·跳转型)不构成入口径。五带冷仍依旧观测。体逐字节合。b249 勘。"
};


// —— 第四十五批（2026-12-03）：bank5 $8000/$8026-$8195 生成(spawn)派发族 10 例程。
// 前驱探针（phys 窗 $14020-$141B8，fuzz_long 2 万帧，predprobe phys 修复版）实证：
// 外部入口唯一=bank5 $8000 跳表 JMP $8026（1090 次）；$809D 为已调用子程
// $8503/$8565 RTS 透明返址落点；$EC26 RTI 中断返址落窗（透明，无需入口）。
// 表 $8A00,x（phys$14A00 出 span）；JSR $8503（bank5 未证区，透明续跑）。
const spawn_gate_trampoline_8000 = {
  name: "spawn_gate_trampoline_8000",
  entryPhys: 0x14000,
  spans: [[0x14000, 0x14003]],
  doc: "JMP $8026——$8000 跳表首项（与已证 $8003 同表），JSR 经此进生成派发头（两万帧 1090 次）。"
      + "入口 JMP 字节对 4c 26 80 字确。体合。b235 全符。",
};
// $8026 生成派发头：存 X/Y→$07FE 清 bit7→按 $07FF 值六路分发。
const spawn_dispatch_8026 = {
  name: "spawn_dispatch_8026",
  entryPhys: 0x14026,
  spans: [[0x14026, 0x140ac]],
  doc: "生成派发头：TXA PHA TYA PHA；$07FE &=#$7F；X=$07FF：=0→$8063(JSR $8179、JMP $8167)；>0→$80A8(DEX→2X，"
      + "落穿已证 spawn_record_load_80ac 加载出生记录)；−1→$807F；−2→$8071；−3→$8069(|=#$40 写回 $07FE 后"
      + "落穿 $8071)；−4→$8055($0721 PHA、JSR $8179、PLA→$0721、尾 JMP $8167)；−5→$804A(&=#$DF 写回 $07FE、"
      + "尾 b224 勘漏记 JMP $816C)；≤−6→$8063。$8071：$0720→$0721、$4015=#$00、JMP $816C（b224 勘：旧注未记"
      + "诸路 JMP 出口）。$807F 优先级仲裁：头 AND #$BF 写回 $07FE（b224 勘漏记）；$0721=0 或 =$0720→$8095 槽环"
      + "{X=#7；STX $0738；JSR $8503(出span)；LDX $0738 重取（JSR 可改 X）；DEX；CPX #$03 BNE 环}即 X=7..4，"
      + "尾 JMP $8167；否则 TAX→JMP $80A8。入口=JSR 恰 2 站 $81B4@phys$141b4∈slot_flag_gate_8196（旧注✓）＋"
      + "$8473@phys$14473∈objptr7ff_spawnjsr_846e（b224 补）；另有 bank5 跳板 $8000/$8020 JMP $8026"
      + "@phys$14000/$14020（后者居无属主区）。b224 勘。",
};
// $80AC 出生记录加载：表 $8A00,x→ZP $00/$01 记录指针；b0 BMI→$80EB(出span)；
// b1 BPL→$80DC(出span)；b1 高位置位则读 b2→$0722 计数器。
const spawn_record_load_80ac = {
  name: "spawn_record_load_80ac",
  entryPhys: 0x140ac,
  spans: [[0x140ac, 0x140c9]],
  doc: "出生记录加载：$00/$01←表 $8A00,x（2X 索引，表出 span）；($00),0 BMI→$80EB（出span入已证 "
      + "spawn_priority_scan_80c9 门）；$02=b0；($00),1 BPL→$80DC（出span入同员带内）；否则 ($00),2→$0722；"
      + "尾 $80C8 落穿已证 spawn_priority_scan_80c9 头 $80C9——b226 补：旧注未记此落穿。入口=已证 $80A8 "
      + "头尾段(BPL $8037/JMP $8092)落穿。b226 全符。",
};
// $80C9 优先级比较环：$0723←$07FF、$07FE|=#$20 后按记录流逐对 (槽x,优先级) 与
// $0720 当前槽优先级比：$02<$0720,x → $816C 中止；否则 Y+=2 回环。$80EB：
// $07FF≠$0720 → $8167 空转退出；相等才落提交。
const spawn_priority_scan_80c9 = {
  name: "spawn_priority_scan_80c9",
  entryPhys: 0x140c9,
  spans: [[0x140c9, 0x140f6]],
  doc: "优先级比较环：$0723←$07FF、$07FE|=#$20；记录流 ($00),y 逐对读——对首字节取槽号→X（对次字节跳过），$02 与 "
      + "$0720,x 比：$02<$0720,x BCC→JMP $816C、$02==$0720,x CMP 置零 BNE 免取亦落 $816C——b225 勘：旧注"
      + "『否则 Y+=2 回环』未辨相等亦中止，唯严格大于才 Y+=2 续环；对首字节 BMI→spawn_record_skip_810e。"
      + "$80EB 门：$07FF≠$0720→落 spawn_record_commit_80f6 提交、相等→JMP $8167 空转退出——b225 勘：旧注"
      + "两向倒置。入口=前驱 spawn_record_load_80ac 三路：①($00),0 负 BMI@$80BA→$80EB；②($00),1 非负 "
      + "BPL@$80C1→环体 $80DC 跳入；③负路写 $0722 后落穿 $80C9 头。无静态 JSR/JMP 站。b225 勘。",
};
// $80F6 提交：$0720←$07FF、$0739/$073A/$073B=#$FF、$07FE=(|$02)&#$BF。
const spawn_record_commit_80f6 = {
  name: "spawn_record_commit_80f6",
  entryPhys: 0x140f6,
  spans: [[0x140f6, 0x1410e]],
  doc: "出生提交：$0720←A(=$07FF)；$073B/$0739/$073A=#$FF；$07FE=(|$02)&#$BF；落穿 $810E(出 span 属实)。"
      + "入口=比较环 $80F1(bank4 log，D0 03@phys$140F1) BNE 未取。体逐字节合。b243 全符。",
};
// $810E 记录跳步：Y=1；($00),1 负则 Y=3（三条指令头长）。
const spawn_record_skip_810e = {
  name: "spawn_record_skip_810e",
  entryPhys: 0x1410e,
  spans: [[0x1410e, 0x14116]],
  doc: "记录流跳步：Y=1；($00),1 为负则 Y 再 +2（INY×2 落穿 $8116）；BPL 越 span 尾出。入口=比较环 $80DA BMI"
      + "（分支扫描字确）+ 提交体落穿（BMI 实证 548 次）。逐字节合。b232 全符。",
};
// $8116 出生记录初始化环：($00),y BMI→$8167 退出；x≥4 则 $0720,x←$02（$02≠0 跳整段），
// x<3 必补 $07C2,x=#$1E/$07CB,x=#$96；$07A4,x=#$F0、$07AC,x=0、
// $073C,x/$0744,x←流 +1/+2、$075C/$076C/$0774,x=0、$074C,x=1、$0728,x=#$80、
// $0730,x=1；Y+=3 回环本入口（transition $8165→$8116 实证 1462 次）。
const spawn_record_init_8116 = {
  name: "spawn_record_init_8116",
  entryPhys: 0x14116,
  spans: [[0x14116, 0x14167]],
  doc: "出生记录初始化环（$14116-$14166 全字节确）：($00),Y BMI→$8167 出；TAX CPX #$04——b222 勘：旧注"
      + "『x<4 则 $0720,x←$02』方向反，BCC x<4 跳写段，实为 x≥4 写 $0720,x←$02；$02≠0 跳 $8126-$813D 段"
      + "（$07A4←$F0/$07AC←0 均不写，直落流写尾）、$02==0 落入 $8126；x<4 路不涉 $02：x<3 必写 $07C2,x←#$1E/"
      + "$07CB,x←#$96（旧注『$02==0 再补』不实），x≥3 跳；两路汇尾 $07A4,x←#$F0/$07AC,x←0；流 +1/+2→"
      + "$073C/$0744,x；$075C/$076C/$0774,x=0、$074C,x=#1、$0728,x=#$80、$0730,x=#1；尾 INY BNE@$8165 回环"
      + "（Y≠0 续），每条净 Y+=3（转移 $8165→$8116 实证 1462 次保留）。入口=BPL@$8112 取支/落穿 $8114 INY "
      + "INY 双支（前缀正文 LDY #$01 起 Y=#1；$8116 无库内 JSR/JMP/分支站，旧注『跳步体双支』复确）。b222 勘。",
};
// $8167 APU 静默出口头：#$0F→$4015（关全部通道）落穿。
const spawn_audio_halt_8167 = {
  name: "spawn_audio_halt_8167",
  entryPhys: 0x14167,
  spans: [[0x14167, 0x1416c]],
  doc: "$4015=#$0F 关 APU 全通道；落穿 $816C 复原尾。入口=派发体/初始化环 JMP+BMI 共 5 站点（825 次）——b232 "
      + "字确：xrefs JMP 恰 4 站 $8060/$8066/$80A5/$80F3＋分支 BMI@$8118。体合。b232 全符。",
};
// $816C 复原尾：$07FE|=#$80；PLA TAY PLA TAX RTS——弹回派发头存的 Y/X。
const spawn_exit_restore_816c = {
  name: "spawn_exit_restore_816c",
  entryPhys: 0x1416c,
  spans: [[0x1416c, 0x14179]],
  doc: "出口复原：$07FE|=#$80(完成位)；PLA TAY PLA TAX RTS 复原头保存的 X/Y（字节合）。入口="
      + "$8052/$807C/$80E8 JMP 恰 3 站＋前驱具名 spawn_audio_halt_8167($8167，LDA #$0F STA $4015 收尾)"
      + "体尾落穿（predprobe 1090 次）——b227 复确并具名化。b227 全符。",
};
// $8179 记录区清零：$4015=0；X=E0→01 清 $0720-$07FF；RAM 向量 $07F0=#$8D/
// $07F2=#$40/$07F3=#$60；落穿已证 noop_rts_8195（RTS 字节已让位，不重复占）。
const spawn_record_clear_8179 = {
  name: "spawn_record_clear_8179",
  entryPhys: 0x14179,
  spans: [[0x14179, 0x14195]],
  doc: "记录区清零：$4015=#$00；X=#$E0 起 STA $071F,X/DEX/BNE 降序清 $07FF..$0720（X=0 免写，界恰合）；"
      + "RAM 向量 $07F0=#$8D/$07F2=#$40/$07F3=#$60；尾落穿已证 noop_rts_8195。入口=JSR 恰 2 站 "
      + "$8059/$8063（xrefs 实测）。全字节合。b228 全符。",
};


// —— 第四十六批（2026-12-03）：bank6 $842B-$86DE 槽目标派发/分类族 15 例程。
// predprobe(phys 窗 $18420-$186e0, fuzz_long 2 万帧)：外部入口仅三条——
// $8172(1381)/$8183(277)→$842B；$8081 JMPI 落点→$86DF(已证 slot_script_index_86df)。
// 数据表穿插让位：$84C0-$84C5(类型值表，$84A0 LDA $84C0,x 消费)/$851C-$853B(记录型折算表)
// /$8618-$8629(类型掩码表)/$8663-$867A(四元参数表)。勘误：$18588(LDA#0 操作数字节，
// transition $18587→$18589 实证执行)与 $1867E(LDX $59,y 指令首字节)的旧 STATIC-DATA
// 判定系字节误判，本批例程化覆盖不重复记账。
// 注意：本区 JSR $81CA 落 bank6 dock phys$181ca（未证区，透明续跑）——43 批曾把
// bank6 侧 JSR 站点记为 bank2 $081ca 例程入口。P5b5 bank 探杆已复审闭合：归属确属本 dock
// 的 state_write_table_81ca（该 4 站运行时代码全在 bank6），bank2 phys$081ca 的入口另记其 doc。
const slot_target_gate_842b = {
  name: "slot_target_gate_842b",
  entryPhys: 0x1842b,
  spans: [[0x1842b, 0x18435]],
  doc: "槽目标头：($042E,x&$C0)!=0→$8435 类型检查；否则 JMP $84B7 活跃门(1494 次)。入口=JSR 恰 2 站 "
      + "$8172(1381×)/$8183(277×)（b214 字节确）。勘：旧注『已证 $8422 落穿』幻影——countdown_"
      + "tick_8422 正文以 $842A RTS 收口，无落穿。",
};
const slot_type_check_8435 = {
  name: "slot_type_check_8435",
  entryPhys: 0x18435,
  spans: [[0x18435, 0x1845c]],
  doc: "目标类型检查(入口=已证 slot_target_gate_842b 体尾落穿，A=前驱备 $042E,x&$C0——补记)：A!=$C0→$845C "
      + "选择链(BNE 字确，b230 台账)；==$C0 且 $042C,x∈{5,1}(先 5 后 1)或 $43,x&$7F≠0→$844C(停用：$43,x=#$06、"
      + "$030F,x=0、RTS)或 $8456(A=#$08 JSR $81CA、RTS)。体逐字节合。b236 全符。",
};
const slot_selector_a_845c = {
  name: "slot_selector_a_845c",
  entryPhys: 0x1845c,
  spans: [[0x1845c, 0x184b7]],
  doc: "目标选择链：ASL BCC 分两变体。变体1（C=1）：JSR 已证 slot_classify_lo_84c6→CS 采纳 Y=#$11；JSR 已证 "
      + "slot_classify_hi_8587→CS 采纳 Y=#$31；否则 Y=#$33，$0446,x 负且 &$0F==$04→Y=#$42（此腿无查表）"
      + "否则保 $33；变体2（C=0）：$84C6→$11、已证 slot_classify_mid_853c→$2F、已证 slot_classify_any_8564→"
      + "$30，皆墨 Y=#$2D——勘：旧注把两支负腿搅混且把 #$2D 系为查表输出：#$2D 实为 $0446,x 非负默认；查表 "
      + "$84C0,x（出span，x=$0446&$7F）唯变体2负腿——表值非负→Y 保 #$42（负腿先预置），负→#$43 且 x==$02→"
      + "#$45。尾 $84AD LDX $3B→$84AF STY $43,x+$0430,x=#$05+RTS。入口=类型检查 BNE@$18437 落点字确"
      + "（分支扫描唯一，xrefs 无 JSR/JMP）。b230 勘。",
};
// $84B7：活跃门——LDA $042C,X; BEQ $84BF(RTS，span 内)；否则 JSR 已证 slot_engage_85aa 后落同
// RTS。入口=JMP@$8432（已证 slot_target_gate_842b 正文，全 PRG 唯一 JMP 站；两万帧观测 1494 次）。
// b214 全符。
const slot_active_gate_84b7 = {
  name: "slot_active_gate_84b7",
  entryPhys: 0x184b7,
  spans: [[0x184b7, 0x184c0]],
  doc: "活跃门：$042C,x==0→$84BF RTS；否则 JSR 已证 $85AA（slot_engage_85aa）交战判定后同 RTS。入口="
      + "已证 slot_target_gate_842b 之 JMP@$8432 唯一站（1494 次）。b214 逐句对拍全符。",
};
const slot_classify_lo_84c6 = {
  name: "slot_classify_lo_84c6",
  entryPhys: 0x184c6,
  spans: [[0x184c6, 0x1851c]],
  doc: "目标分类(宽松)：$0446,x 负→BMI@$84C9 落 $851A CLC 出——勘：旧注『SEC 出』向反（SEC 唯命中出口 "
      + "$8511）；$19=#$04 升环 4..7——勘：旧注『4..0 环』向反（INC $19 CMP #$07 BCC 回环，=7 落 CLC 出）；"
      + "每轮 LDY $19；JSR 已证 record_owner_gate_85f9 CC→次轮；$0043,y&$7F==$65 ∧ $00BF,y≠#$18 ∧ "
      + "$004A,y&$20==0 三门否则跳过；距离测 JSR 已证 quad_params_load_8648：先 A=#$04 BCS→命中，否则 "
      + "A=#$05 二次 BCC→次轮否则命中；命中写 $044A,x=Y，$0446,x 先写 $00BF,y 旋即被表 $851C,y 覆写"
      + "（双写 quirk——勘：旧注漏记首写）＋SEC RTS。表 $851C-$853B 出 span。入口=JSR 恰 2 站 "
      + "$845F/$847F ∈ slot_selector_a_845c（b227 新证）。b227 勘。",
};
const slot_classify_mid_853c = {
  name: "slot_classify_mid_853c",
  entryPhys: 0x1853c,
  spans: [[0x1853c, 0x18564]],
  doc: "目标分类(敌型16-18)：$0446,x 负→BMI@$853F 落 $8562 CLC 出；$19=0..3 环 JSR 已证 record_owner_gate_85f9+"
      + "已证 record_id_16_18_862a→A=#$01 JSR 已证 quad_params_load_8648，全过→SEC RTS；四轮皆墨→"
      + "$8562 CLC RTS——勘：旧注漏记穷尽 CLC 出（与 $0446 负支共用出口）。入口=JSR 恰 1 站 "
      + "$8486∈slot_selector_a_845c（b229 字确）。b229 勘。",
};
const slot_classify_any_8564 = {
  name: "slot_classify_any_8564",
  entryPhys: 0x18564,
  spans: [[0x18564, 0x18587]],
  doc: "目标分类(敌型$12)：$19=#$00 起 0..3 环：JSR 已证 record_owner_gate_85f9→已证 record_id_12_863b→A=#$00 "
      + "JSR 已证 quad_params_load_8648，任一 CC→次轮，全过→SEC RTS；四轮皆墨→$8585 CLC RTS——勘：旧注漏记"
      + "穷尽 CLC 出（b229 hi/mid 同款）。入口=JSR 恰 1 站 $848D∈slot_selector_a_845c（b230 字确）。b230 勘。",
};
const slot_classify_hi_8587 = {
  name: "slot_classify_hi_8587",
  entryPhys: 0x18587,
  spans: [[0x18587, 0x185aa]],
  doc: "目标分类(敌型16-18,参数2)：$19=#$00 起 0..3 环（INC/CMP#$04/BCC）：JSR 已证 record_owner_gate_85f9→已证 "
      + "record_id_16_18_862a→A=#$02 JSR 已证 quad_params_load_8648，任一 CC→次轮，全过→SEC RTS；四轮皆墨→"
      + "落 $85A8 CLC RTS——勘：旧注漏记穷尽 CLC 出（与命中 SEC 成对出参）。入口=选择链 JSR 恰 1 站 "
      + "$8466∈slot_selector_a_845c（66 次热，b229 字确）。b229 勘。",
};
const slot_engage_85aa = {
  name: "slot_engage_85aa",
  entryPhys: 0x185aa,
  spans: [[0x185aa, 0x185f9]],
  doc: "交战判定：$042C,x∈{1,5}→CLC；$0446,x 负→CLC；$19=2..3 环 JSR $85F9→$004A,y 负跳过→$0043,y&$7F==#$19 跳过→JSR $860A 型掩码==0 跳过→JSR $862A→JSR $8648(3)，全过：$43,x=#$4E/$044A,x=$19+SEC；穷尽 CLC。",
};
const record_owner_gate_85f9 = {
  name: "record_owner_gate_85f9",
  entryPhys: 0x185f9,
  spans: [[0x185f9, 0x1860a]],
  doc: "候选记录门：Y==$3B(本槽)→SEC；($003C,y&$C0)==$80→SEC；否则 CLC。全族热子程(1569 次)。",
};
const record_type_mask_860a = {
  name: "record_type_mask_860a",
  entryPhys: 0x1860a,
  spans: [[0x1860a, 0x18618]],
  doc: "记录类型掩码查表：X=($00BF,y&$1F)；A=表 $8618,x(出span)；恢复 X=$3B；AND#$FF。",
};
const record_id_16_18_862a = {
  name: "record_id_16_18_862a",
  entryPhys: 0x1862a,
  spans: [[0x1862a, 0x1863b]],
  doc: "记录 ID 区间测：($0043,y&$7F)∈[#$16,#$19)→SEC 否则 CLC（and/cmp16 bcc/cmp19 bcs/sec|clc 双 RTS "
      + "全字节确）。入口=JSR 恰 3 站 $854C/$8592/$85D8（已证 slot_classify_mid_853c/slot_classify_hi"
      + "8587/slot_engage_85aa 正文）。b219 全符。",
};
const record_id_12_863b = {
  name: "record_id_12_863b",
  entryPhys: 0x1863b,
  spans: [[0x1863b, 0x18648]],
  doc: "记录 ID==$12 测：A=($0043,Y)&$7F 与 #$12 比，等→SEC 否则 CLC。入口=JSR 恰 1 站 $856F∈已证 "
      + "slot_classify_any_8564(补记)。体逐字节合。b236 全符。",
};
const quad_params_load_8648 = {
  name: "quad_params_load_8648",
  entryPhys: 0x18648,
  spans: [[0x18648, 0x18663]],
  doc: "四元参数装载：Y=4*A(ASL×2 TAY)；$1A/$1B/$1C/$1D←表 $8663/$8664/$8665/$8666+Y 四字节(出span)；"
      + "JSR 已证 pair_dist_gate_867b($867B) 距离测，CS=命中传出。入口=JSR 恰 4 站 $84F1/$84F8∈已证 "
      + "slot_classify_lo_84c6+$8553∈slot_classify_mid_853c+$8576∈已证 slot_classify_any_8564(补记)。"
      + "体逐字节合。b235 全符。",
};
const pair_dist_gate_867b = {
  name: "pair_dist_gate_867b",
  entryPhys: 0x1867b,
  spans: [[0x1867b, 0x186df]],
  doc: "成对距离/方位测（入口=xrefs JSR 恰 1 站 $865F∈quad_params_load_8648 字确）：Y=$19；$b6,x/$ad,x 对 "
      + "$00b6,Y/$00ad,Y EOR 相等门槛（不等→$86DD CLC 出）；$92:$9B−$0092:$009B 差入 $29:$2A，负(C=0)→JSR 已证 "
      + "flow_neg16_29_8715($8715) 取反、BNE→$86DD 出——勘：旧注把 JSR $8715 系于相等门槛后，实触发条件是差负"
      + "（BCS 跳过）；$29<$1B 否则出；($63,x^$1C) 符号决定 Δ$77/$80 减法方向（BMI 负侧 $77,x−$0077,Y、正侧对向），"
      + "Δ$2A==0∧$29<$1A→SEC 命中，否则 $86DD CLC。体逐字节合。b232 勘。",
};


// —— 第四十七批（2026-12-03）：bank4 $81A7-$84C9 场景脚本命令处理族 16 例程。
// predprobe phys 窗 $101a0-$104d0 实证热入口：$80C7→$81A7(2450)、$80BD→$8236(1616)、
// $80C3→$82ED(1616)、$80C0→$846F(1616)（$80B7/$80BD/$80C0/$80C3/$80C7 跳表派发）；
// 其余入口=静态 JSR/跳表槽+分支（冷）。共享子程：script_record_resolve_871f/script_fetch_85d3/
// mode_gate_8507/cam_dist_gate_a597 已证；$869F/$8601/$8A2D/$8AE5/$8AAC/$89B3 未证（出 span 透明）。
// 表 $A138/$A597 系出 span；尾 $84C9 精确接已证 rts_lander_84c9。
const script_cmd_81a7 = {
  name: "script_cmd_81a7",
  entryPhys: 0x101a7,
  spans: [[0x101a7, 0x101ca]],
  doc: "脚本命令 A：$20=0；Y=2 JSR $869F+$871F 范围测，BCC→$81D7(B 变体)；$0371,x←$19|$80/$20←$19|$80（同源 STA，b201）；$19&7F==3→$81CA 写 $0359/$0361 出；否则 JSR $8601→$81D7。入口=$80C7 跳表(2450)。",
};
// —— 第九十八批（2026-12-04）：脚本命令 A 的 ==3 专支（ev3 分支站入口）——
const cmd_state_assign_81ca = {
  name: "cmd_state_assign_81ca",
  entryPhys: 0x101ca,
  spans: [[0x101ca, 0x101d7]],
  doc: "脚本命令状态指派支($19&$7F==3)：$0359,x←$1a、$0361,x←$1c，尾 jmp 已证 " +
       "script_cmd_81d7 体内 RTS 站 $8202(phys 0x10202)。入口=已证 script_cmd_81a7 " +
       "span 内 beq 站 $81C2(cmp #3；81d7 doc 预告的 A 体 $81CA 透明落点转正)。cold。",
};
const script_cmd_81d7 = {
  name: "script_cmd_81d7",
  entryPhys: 0x101d7,
  spans: [[0x101d7, 0x10203]],
  doc: "脚本命令 B(Y=1)：JSR $869F+$871F BCC→RTS；写 $0371,x/$20；==3→A 体 $81CA(中段透明落点)；JSR $8601；$20&7F==2 或 $0371,x&$80 判后 RTS。入口=A 体 BCC/JMP(2445)。",
};
const script_cmd_8203 = {
  name: "script_cmd_8203",
  entryPhys: 0x10203,
  spans: [[0x10203, 0x10236]],
  doc: "脚本命令：$0422==2→RTS；JSR $85D3，$0361,x←$23；$23&7F==8 才过 $869F/$871F(Y=0) 双测→$43,x=#$6C；否则/失败走 $8228 重试支或 JSR $8601。入口=跳表冷槽。",
};
const script_cmd_8236 = {
  name: "script_cmd_8236",
  entryPhys: 0x10236,
  spans: [[0x10236, 0x10279]],
  doc: "脚本命令：JSR $8AE5 CS→退($8235 RTS)；JSR $8A2D；$869F/$871F(Y=0) CS→$825F；$BF,x==8 且 $030F,x&7F==0 再 Y=2 双测，BCC→$825F；$0371,x←$19|$80：$19&7F==0/1→RTS/$82C2 冷槽；否则 $0359/$0361←$1A/$1C。入口=$80BD 跳表(1616)。",
};
const script_state_gate_8279 = {
  name: "script_state_gate_8279",
  entryPhys: 0x10279,
  spans: [[0x10279, 0x102c2]],
  doc: "状态门链（入口=$82DF BCC(90 98→$8279 字确)+跳表冷槽）：$3C,x&3==0→读 $0361,x：BPL 跳过；&7F==1 亦"
      + "跳(BEQ)；否则 $0316,x=0 后 BEQ 恒取→尾——勘：旧注『==0→#$6C』错位，#6C 写在 ==2 腿；且『$0361 "
      + "负&==1→$0316=0』方向反，实 &7F≠1 才写；==2→$43,x=#$6C 后落穿 xor 尾；其余支：$BF,x==$F→仅 xor "
      + "$030F,x 不写态、$0361,x&7F==1→直尾、$4A,x&$40≠0→$43,x=#$1A 再 xor——勘：旧注『命中→#$6C/#$1A』"
      + "搅混 xor 位；xor 尾 $030F,x^=$80 属 #6C/#1A/$BF==$F 三腿，尾 JSR $8601 RTS。b235 勘。",
};
const script_swap_delta_82c2 = {
  name: "script_swap_delta_82c2",
  entryPhys: 0x102c2,
  spans: [[0x102c2, 0x102ed]],
  doc: "位置换算：$0359,x→$24、←$1A；JSR 已证 $85D3；复原 $0359,x←$24；SEC 后 16 位差 $2B:$2C−$29:$2A——"
      + "lo→$2F、高字节 SBC $2A 腿弃 A 不存(仅留借位)——勘：旧注漏高字节借位腿，BCC 判据系 16 位借位非 "
      + "8 位；BCC→$8279(script_state_gate_8279 入口，b235 字确)；$0359/$0361←$1A/$1C；$82EC 单 RTS 入口含于"
      + "本 span(透明)。入口=跳表冷槽。b236 勘。",
};
const script_neg_delta_82ed = {
  name: "script_neg_delta_82ed",
  entryPhys: 0x102ed,
  spans: [[0x102ed, 0x1030a]],
  doc: "负位差测：$0325,x 非负→BPL@$82F0 落 $82EC（前驱体内 RTS）回返；Y=#0 JSR $869F＋JSR $85D3；"
      + "$29−$2B→$2F、$2A−$2C→$30；$30 非负（BPL@$8307）→$830A 员尾接出，负→$8309 RTS。入口=JSR@$80C3"
      + "@phys$100c3 恰 1 站，居 slot_state_tick_806e 正文三连 stub（b222 同 pattern）——b224 勘：旧注"
      + "『$80C3 跳表(1616)』系性质误书，非跳表。b224 勘。",
};
const script_flagset_jsr_830a = {
  name: "script_flagset_jsr_830a",
  entryPhys: 0x1030a,
  spans: [[0x1030a, 0x10318]],
  doc: "$0371,x|=#$80；JSR 已证 $8507；BCC→已证 script_state_switch_8318；否则 RTS。入口=已证 "
      + "script_neg_delta_82ed 体内 BPL@$8307(10 01)分支直入——勘：旧注『$82ED 落穿』误，$82ED 系该属主"
      + "自身入口，$8309 系 RTS 非落穿。体逐字节合。b236 勘。",
};
const script_state_switch_8318 = {
  name: "script_state_switch_8318",
  entryPhys: 0x10318,
  spans: [[0x10318, 0x10395]],
  doc: "状态切换机：$0422==5∧$0359,x==$0A∧$3C,x&1 且 $D1≥2 才细判——勘：$D1<2 腿 BCC@$8330→$839F（与 #6 支共腿）"
      + "非落细判 $8332；细判 $0361,x&7F==5→$8395；$3C,x&2→$8368；$0361,x&7F==3→JSR "
      + "obj_anim_table_scan_8aac($8AAC)+JMP $835C；否则 $8350 值分发(#7→$8399/#6→$839F/#1→$8382——勘：旧注"
      + "『#1→$837E』一字之误，$8382 段 LDA#$27 写 $43,x；余值落穿 $835C)；$835C：$4A,x&$40 置→#$19 否则 #$12 "
      + "STA $43,x，各值段写后 BNE 恒走 $838C（值皆非零）；$8368：$43,x&7F==$6A→#$6B、==$6B→#$65、余→#$6A；"
      + "尾 $29→$AD,x/$2A→$B6,x+RTS。入口=分支 BMI@$10306/BCC@$10315（双分支入口，前批已证 script 族两员体内）"
      + "——勘：旧注『冷槽+BNE』不准，xrefs 无 JSR/JMP。b231 勘。",
};
const script_tail_jsr89b3_8395 = {
  name: "script_tail_jsr89b3_8395",
  entryPhys: 0x10395,
  spans: [[0x10395, 0x10399]],
  doc: "JSR $89B3 + RTS（切换机 BEQ 出口）。",
};
const script_clear_ctr_8399 = {
  name: "script_clear_ctr_8399",
  entryPhys: 0x10399,
  spans: [[0x10399, 0x1039f]],
  doc: "$041E,x=0 + RTS（值 #7 支——旧注动态入口实证，xrefs 静态零站字确冷槽）。体逐字节合(RTS@$839E)。b239 全符。",
};
const script_clear_ctr_gated_839f = {
  name: "script_clear_ctr_gated_839f",
  entryPhys: 0x1039f,
  spans: [[0x1039f, 0x103b0]],
  doc: "$041E,x=#$00；AND#$40 非零支 BNE@$83A8 先跳 $8388(他 span)；零支→$43,x=#$1B 后 BNE(LDA#$1B 后恒取)→"
      + "$838C(他 span 透明尾)——『否则落穿 $83B0』系恒取 BNE 阻断，$83B0(LDY #$00 续流)实经他径，"
      + "旧注措辞以恒取注记为准。入口=值 #$06 支派发(静态零 JSR 站合，xrefs 空)。体逐字节合。b248 全符。"
};
const script_relocate_83b0 = {
  name: "script_relocate_83b0",
  entryPhys: 0x103b0,
  spans: [[0x103b0, 0x10425]],
  doc: "移位：Y=#0 JSR $869F；$0369,x*2→$A138,y 词→脚本指针 $2F/$30；$43,x&$7F==3→Y=#0、==5→Y=#4、余 RTS 退；"
      + "($2F),Y/Y+1→$29/$2A 减 $2B/$2C→$2D/$2E；PHP/Y 序双 PLP 复核——b224 勘：两极性互换（Y=#4 位5：C=0 借位"
      + "退、C=1 续且过 $04B0 门；Y=#0 位3：C=1 无借位退、C=0 续且直跳 $8404 绕 $04B0 门）；$04B0&4==0→JSR $8425 "
      + "C=1 退；$8404：$43,x=#0、INY×2 按 Y 基读 ($2F),{1/2|5/6}→$0359,x/$0361,x——b224 勘：旧注『($2F),5/6』仅"
      + "Y=#4 路，Y=#0 路读 ($2F),1/2；JSR $85D3；$29/$2A→$AD,x/$B6,x RTS。入口=JSR 恰 1 站 $80AB@phys$100ab"
      + "∈slot_state_tick_806e——b224 勘：旧注『冷穿』不实。b224 勘。",
};
const cam_delta_build_8425 = {
  name: "cam_delta_build_8425",
  entryPhys: 0x10425,
  spans: [[0x10425, 0x10460]],
  doc: "相机相对差构建：$3C,x&1 非零(BNE)→出；玩家→$92,X+$AD,X→$03AD、$9B,X+$B6,X(ADC 带进位)→$03AE；"
      + "$D2+$40→$03AF、$D3+ADC#$00→$03B0；$03AD−$03AF→$03B1、$03AE−$03B0→$03B2(高字节差)，"
      + "BCC→跳 $8460 C=0 出。入口=JSR $83FF(xrefs 恰 1 站)。体逐字节合。b245 全符。",
};
const pos_bump2_sec_8460 = {
  name: "pos_bump2_sec_8460",
  entryPhys: 0x10460,
  spans: [[0x10460, 0x1046f]],
  doc: "16 位对 $AD/$B6,x += 2 + SEC RTS。入口=冷 JSR 槽。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const cam_pair_dist_846f = {
  name: "cam_pair_dist_846f",
  entryPhys: 0x1046f,
  spans: [[0x1046f, 0x104c9]],
  doc: "相机配对距测（$1046F-$104C8 全字节确）：$3C,x&$03==0→BEQ 落 $8499 直入 $4A,x bit7 测、跳 $0361 门——"
      + "b222 勘：旧注误书 $8490 一字之误；非零支存 X、AND #$FD 取偶槽 TAX、LDY #$8C JSR $A597 PLA TAX，"
      + "BCC@$8490——b222 勘：旧注『CS→$8490』方向反（字节 90 0d）；进位保留支 $4A,x&$C0==$C0→$0316,x=0；"
      + "$8490 门 $0361,x&$7F==7（BNE 出 $84C9）且 $4A,x#$80 须负；Δ=($92/$9B+$AD/$B6,x)−($D2:$D3)→$2B:$2C，"
      + "BMI 支 $43,x&$7F≠#$26 时写 #$26（BPL 支不写，旧注 BMI/BPL 定 措辞宽）；尾落穿 $84C9 RTS。入口=JSR "
      + "恰 1 站 $80C0@phys$100c0（∈slot_state_tick_806e 正文 JSR $846F/JSR $82ED/RTS 三连）——b222 勘：旧注"
      + "『$80C0 跳表』性质误书（系代码体，非跳表；1616 热观察保留）。b222 勘。",
};


// —— 第四十八批（2026-12-03）：bank6 $8164-$82F4 槽状态/计时/窗口判定 dock 族 17 例程。
// predprobe 双长带实证外部入口（$80A0 派发跳表 phys$80A1-$80BF 槽，fz/lg 2 万帧）：
//   →$8164(1381/645)、$8175(486+1141 含 $84B7 侧 RTS 落点)、$8176(350/406)、$8207(359)、
//   $822d(508)、$8253(659)、$8283(374)、$82f4(411)；冷入口=跳表字节对实证：
//   $8187←$80a9、$8199←$80ab、$8192←$80ad、$8253←$80af/$80b3、$82f4←$80b1、
//   $822d←$8105/$8109、$82cb←$8151（次级表 $8100-$8163，其字节全为数据对，不划）。
//   $81b7 调用者 JSR $816f/$8180/$8283；$81ca 调用者 JSR $8229/$824f/$82c1/$8458
//   （后者=46 批 slot_selector_a_845c 内 JSR——46 批遗留归属勘定：bank6 侧 JSR $81CA
//   落本 dock，非 bank2 $081ca；P5b5 motion_probe --mode bank 运行时复核同结论）。
// 内嵌折算表出 span：$81EC(16B)/$81F5(11B)/$81FE-$8206(掩码表)/$827D/$8280/$82C5/$82C8。
const slot_pre_state1_8164 = {
  name: "slot_pre_state1_8164",
  entryPhys: 0x18164,
  spans: [[0x18164, 0x18172]],
  doc: "bank6 槽预置-态1：LDX $3B 取当前槽；LDY $042C,x 零→BEQ 直落 $8172；否则 A=#$01→$43,x ＋ "
      + "JSR 已证 typepos_table_81b7($81B7)（型/表）。体五段字节全合（b227 复确）。入口=$80A0 跳表第 48 批 "
      + "bank6 大注 1381 沿（predprobe 运行时），静态未证保留口径不变。b227 全符。",
};
const target_gate_stub_8172 = {
  name: "target_gate_stub_8172",
  entryPhys: 0x18172,
  spans: [[0x18172, 0x18176]],
  doc: "JSR 已证 slot_target_gate_842b($842B)+RTS（字节合）。入口——勘：旧注『8164 族落穿』精化为两路："
      + "slot_pre_state1_8164 内 BEQ@$8169 取支＋JSR@$816F(20 b7 81→$81B7) 返址 $8172（b227 字节确）；"
      + "$8175 RTS 本体另为 $80A0/$84B7 侧直接落点（predprobe 运行时证据，静态未证，留观察）。b227 勘。",
};
const slot_pre_state0_8176 = {
  name: "slot_pre_state0_8176",
  entryPhys: 0x18176,
  spans: [[0x18176, 0x18183]],
  doc: "bank6 槽预置-态0：LDY $042C,x 非零→JSR $81B7 落穿 $8183；零→$43,x=#$00+RTS（正文全字节确）。"
      + "入口=$80A0 跳表——JMP ($0029) 跳板字节确（6c 29 00@phys$180a0），表基 $80A4，本员=表项 1"
      + "（pair 76 81@phys$180A6 字节确，表在已证 far_vector_trampoline_8081 span）；350 运行时观察。"
      + "b219 全符。",
};
const target_gate_stub_8183 = {
  name: "target_gate_stub_8183",
  entryPhys: 0x18183,
  spans: [[0x18183, 0x18187]],
  doc: "JSR 已证 $842B+RTS（正文 $84 2b/60 字节确）。入口=8176 族 JSR $81B7 返址落穿（b219 复确）；"
      + "$8186=本 span 内 $842B 返点顺落——旧注『$84BF 侧(253)落点』静态不可复现（$8186 无任何 JSR/"
      + "分支进入，$84BF 系已证 slot_active_gate_84b7 正文 RTS），留观察口径（注修）。b219 全符。",
};
const state4_bit5_gate_8187 = {
  name: "state4_bit5_gate_8187",
  entryPhys: 0x18187,
  spans: [[0x18187, 0x18192]],
  doc: "状态 #$04 写入门：$E2,x&$08 非零→RTS；否则 $43,x=#$04。入口=跳表槽 $80AA(向量 87 81 字确，"
      + "表基 $80A4)＋bit2 兄弟($8192-198 隙内) BEQ@$8196 后向跳入中段 $818D(全 bank 后向分支扫描字确)"
      + "——勘：旧注『槽 $80a9』地址错位 1 字节(奇址不立 lo/hi 向量对)。体逐字节合。b238 勘。",
};
const state4_bit2_gate_8192 = {
  name: "state4_bit2_gate_8192",
  entryPhys: 0x18192,
  spans: [[0x18192, 0x18199]],
  doc: "$E2,x&$04 零→出 span $818d(态 #$04 写+RTS，他 span 透明)；否则 RTS。——勘：旧注『跳表槽 $80ad』"
      + "奇址错位 1 字节，实槽 $80AE(向量 92 81@phys$180AE 字确，b238 同款第四例)。入口=槽 $80AE(冷)。"
      + "体逐字节合(RTS@$8198)。b241 勘。",
};
const state35_classifier_8199 = {
  name: "state35_classifier_8199",
  entryPhys: 0x18199,
  spans: [[0x18199, 0x181b7]],
  doc: "$E2,x&$0C==0→RTS；bit3=0→$030F,x=#$80+$43,x=#$05；否则 $030F,x=0+$43,x=#$03。入口=跳表槽 $80AC "
      + "(向量 99 81 字确，表基 $80A4)——勘：旧注『槽 $80ab』地址错位 1 字节。体逐字节合。b238 勘。",
};
const typepos_table_81b7 = {
  name: "typepos_table_81b7",
  entryPhys: 0x181b7,
  spans: [[0x181b7, 0x181ca]],
  doc: "型→位置/元件装载：Y=$042C,x；$030F,x←表 $81EC,y(出span)；表 $81FE,y(出span)==$FF 跳过，否则→$63,x。调用者 JSR $816f/$8180/$8283。",
};
const state_write_table_81ca = {
  name: "state_write_table_81ca",
  entryPhys: 0x181ca,
  spans: [[0x181ca, 0x181df]],
  doc: "A(=状态)→$43,x；Y←$042C,x；$030F,x←TBL-81F5,Y(出 span 表)；TBL-81FE,Y==$FF(BEQ)跳过否则→$63,x；"
      + "RTS@$81DE。入口=JSR 恰 4 站 $8229/$824F/$82C1/$8458(xrefs 字确，46 批遗留归属本 dock)。"
      + "体逐字节合。b246 全符。",
};
const typepos_mask_81df = {
  name: "typepos_mask_81df",
  entryPhys: 0x181df,
  spans: [[0x181df, 0x181ec]],
  doc: "表 $81FE,y(出span)==$FF 跳过否则→$63,x（无位置写变体；Y=$042C,x）。调用者 JSR $8253 唯站。"
      + "体逐字节合(RTS@$81EB)。b240 全符。",
};
const timer80_state_gate_8207 = {
  name: "timer80_state_gate_8207",
  entryPhys: 0x18207,
  spans: [[0x18207, 0x1822d]],
  doc: "计时消耗+$80 门：$0430,x 零→RTS；DEC；$042E,x&$80==0→RTS；$E2,x&$C0!=$C0→RTS；Y=($E2,x&3)?8:6→"
      + "JSR 已证 $81CA。体 21 字节与 b228 已证 timer40_state_gate_822d 逐位同构（唯差门位 &$80/&$40）字确。"
      + "入口=$80A0 跳表(359 运行时口径，predprobe 双带；$80A1-$80BF 无 07 82 字对，非词表槽，派发折算路)"
      + "——b229 复扫确认静态无词对。b229 全符。",
};
const timer40_state_gate_822d = {
  name: "timer40_state_gate_822d",
  entryPhys: 0x1822d,
  spans: [[0x1822d, 0x18253]],
  doc: "同构 $8207 变体：$0430,x==0 免跳→DEC $0430,x 倒计时；$042E,x&$40（$8207 用 &$80，唯一差位）非零 ∧ "
      + "$E2,x&$C0==$C0 → Y=($E2,x&$03?8:6) TYA JSR 已证 $81CA；否则 RTS。体 21 字节与 $8207 逐位同构字确。"
      + "入口=$80A0 跳表(508 运行时口径)+次级表槽 $8105/$8109 表对 2d 82 字确。b228 全符。",
};
const window_state35_8253 = {
  name: "window_state35_8253",
  entryPhys: 0x18253,
  spans: [[0x18253, 0x1827d]],
  doc: "JSR $81DF；$042E,x&$C0==0→RTS；Y=#$35；$0446,x 负→直写；$0325,x 与表 $827D/$8280,x(出span，X=$0435)"
      + "窗口测命中(==下界或≥上界)→Y=#$39；LDX $3B+STY $43,x；RTS。——勘：旧注『槽 $80af/$80b3』"
      + "奇址错位 1 字节，实槽 $80B0/$80B4(向量 53 82@phys$180B0/$180B4 字确，b238 同款第三例)。"
      + "入口=$80A0 跳表(659)+双槽。体逐字节合。b240 勘。",
};
const typepos_jsr_stub_8283 = {
  name: "typepos_jsr_stub_8283",
  entryPhys: 0x18283,
  spans: [[0x18283, 0x18286]],
  doc: "JSR $81B7 后落穿 $8286（返址即窗判体首）。入口=$80A0 跳表(374)。",
};
const window_state3b_8286 = {
  name: "window_state3b_8286",
  entryPhys: 0x18286,
  spans: [[0x18286, 0x182c5]],
  doc: "$0446,x 负→RTS；$042E,x&$C0==0→RTS；==$C0→$82AD 支；ASL×2 无进位→RTS；Y=#$3B 预置，$55,x 对表 $82C5,X"
      + "(出span，≤ 即命中)测——勘：表查与 LDX $0435 索引非槽 X（$0435 全局索引），命中写前 LDX $3B 复原玩家"
      + "槽再 STY $43,X，旧注『$82C5,x 测→命中写』索引/写位失书；$82AD：$E2,x&3==0→RTS；$55,x≥表 $82C8,X(同系 "
      + "$0435)→LDX $3B+A=#$3A+JSR $81CA。入口=typepos_jsr_stub_8283 落穿/返址 $8286（属主字确）。b233 勘。",
};
const state4f5x_classifier_82cb = {
  name: "state4f5x_classifier_82cb",
  entryPhys: 0x182cb,
  spans: [[0x182cb, 0x182f4]],
  doc: "$E2,x&$0C 零支：Y=#$50，$042E,x&$C0==0→RTS，bit7 定 #$50/#$4F 写 $43,x；非零支：$042E,x&$C0==0→RTS；Y=#$51，$E2,x&$08 零→Y=#$52；写 $43,x。入口=次级表槽 $8151(冷)。",
};
const rts_lander_82f4 = {
  name: "rts_lander_82f4",
  entryPhys: 0x182f4,
  spans: [[0x182f4, 0x182f5]],
  doc: "单 RTS 落点：$80A0 跳表空槽(411)。尾接已证 slot_right_probe_82f5。",
};


// —— 第四十九批（2026-12-03）：bank5 phys$143b4-$144cb 脚本 handler 族 16 例程 ——
// 全区为 $8317 JMPI 派发器（script_dispatch_jmpi_8317：A&=$3F 索引 $832C/$834A 双表向量
// →$02:$03，X←$0738，INY CLC，JMPI）的 handler 体；handler 向量表在 $832C/$834A（出 span，数据）。
// xrefs 静态 JSR/JMP 与 --pairs 字节对均零命中 ⇒ 入口=脚本 handler 向量（热槽 predprobe
// h40/lg 窗(143b4,144cc) 实证：$84A5×3009/$83D6×2445/$8406×698/$83DF×507/$84B8×258；余 11 例程
// =冷槽，同 47 批跳表冷入口证据式）。尾式 iny/clc|rts 对接 JMPI 远返栈对语义（27 批制式）。
const stream_fetch_7a8_83b4 = {
  name: "stream_fetch_7a8_83b4",
  entryPhys: 0x143b4,
  spans: [[0x143b4, 0x143bb]],
  doc: "($00),Y 流字节→$07A8,x（b207 寻址复核）；INY RTS。冷槽（h40 窗无前驱转移）——inc_y_carry_ok_83b1 同族写梯变体。",
};
const stream_fetch_7a4_relay_83bb = {
  name: "stream_fetch_7a4_relay_83bb",
  entryPhys: 0x143bb,
  spans: [[0x143bb, 0x143c6]],
  doc: "流字节→$07A4,x；LDA $0794,x 带标志 JMP $827F。冷槽(xrefs 静态零站)。"
      + "——勘：旧注『冷隙 $827F-$8292 未证』过时：$8283-$8286 已证 typepos_jsr_stub_8283(JSR $81B7)"
      + "落点前后；$827F-$8282 字节 02 01 01 20 系隙。体逐字节合。b239 勘。",
};
const stream_fetch_7a0_83c6 = {
  name: "stream_fetch_7a0_83c6",
  entryPhys: 0x143c6,
  spans: [[0x143c6, 0x143cd]],
  doc: "流字节→$07A0,x；INY RTS。冷槽。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const copy794_74c_flagbit7_83cd = {
  name: "copy794_74c_flagbit7_83cd",
  entryPhys: 0x143cd,
  spans: [[0x143cd, 0x143d6]],
  doc: "$074C,x←$0794,x；SEC BCS 恒走 $83DF 共享 set-bit7 尾（不经 $83D6 入口）——SEC-BCS 恒走族正面例"
      + "（b226 pattern）。冷槽。字节合。b231 全符。",
};
const slot_flag_set10_83d6 = {
  name: "slot_flag_set10_83d6",
  entryPhys: 0x143d6,
  spans: [[0x143d6, 0x143df]],
  doc: "$0728,x |= #$10（置 bit4，LDA/ORA/STA/RTS 字节确）。入口=JMPI 桩 idx10（低表 $832C 项10=d6/高=83，b226 "
      + "新证）；热：派发器直入 2445 次。b226 全符。",
};
const slot_flag_set80_83df = {
  name: "slot_flag_set80_83df",
  entryPhys: 0x143df,
  spans: [[0x143df, 0x143e8]],
  doc: "$0728,x |= #$80（置 bit7，LDA/ORA/STA/RTS 字节确）。入口=JMPI 桩 idx11（低表 $832C 项11=df/高=83，b226 "
      + "新证，旧注『派发直入 507』得证）＋界内跳入：copy794_74c_flagbit7_83cd SEC-BCS@$83D4 恒走、"
      + "slot_flag3_set08_83e8 BCC@$83F0、slot_flag3_clr08_83f2 BCC@$83FA——勘：旧注『恒走跳入』于 "
      + "$83E8/$83F2 两段不实，其 BCC 依入流 C（AND/ORA 不改载位），唯 $83D4 段恒走（571 含内部保留）。b226 勘。",
};
const slot_flag3_set08_83e8 = {
  name: "slot_flag3_set08_83e8",
  entryPhys: 0x143e8,
  spans: [[0x143e8, 0x143f2]],
  doc: "$0730,x |= #$08；ORA 不改 C 而派发器先 CLC ⇒ BCC $83DF 必走（尾置 bit7）。冷槽。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const slot_flag3_clr08_83f2 = {
  name: "slot_flag3_clr08_83f2",
  entryPhys: 0x143f2,
  spans: [[0x143f2, 0x143fc]],
  doc: "$0730,x &= #$F7（清 bit3）；AND 不改 C ⇒ 同样必走 $83DF 尾。冷槽。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const stream_fetch_pair739_83fc = {
  name: "stream_fetch_pair739_83fc",
  entryPhys: 0x143fc,
  spans: [[0x143fc, 0x14406]],
  doc: "流字节单值双写 $0739/$073A 全局对；INY RTS@$14405。冷槽(xrefs 静态零 JSR/JMP 站，"
      + "--pairs 唯一 phys$1ca95 命中判噪声)。体逐字节合。b244 全符。",
};
const objptr_stream_load_8406 = {
  name: "objptr_stream_load_8406",
  entryPhys: 0x14406,
  spans: [[0x14406, 0x1446e]],
  doc: "objptr 装载 handler 三向：X==3→流两字节→$07EE/$07EF 且 $07DA|=#$30 写回、INY CLC RTS；(X&3)==2→INY INY "
      + "CLC RTS 跳两字节；余者流字 ($00),Y→$02/$03（2×INY）、TYA 压栈，X<4→($02),0/1→$07B3,x/$07B6,x 并 "
      + "X←$0738 重取（X≥4 跳此段）；($02),3→$07CF,x*8、($02),2|#$30→$07CE,x*8（PLA-STA 序——b225 勘：旧注"
      + "『($02),2|#$30 与 ($02),3 依 X*8 索引入 $07CF/$07CE』对应序倒置致误读）；$0728,x|=#$40；PLA 复 Y CLC "
      + "RTS。入口=JMPI 桩 idx13（低表项13=06/高=84，b225 新证），无静态 JSR/JMP 站。698 入（676 走 X≥4 径，"
      + "22 界内拷贝径）。b225 勘。",
};
const objptr7ff_spawnjsr_846e = {
  name: "objptr7ff_spawnjsr_846e",
  entryPhys: 0x1446e,
  spans: [[0x1446e, 0x14479]],
  doc: "流字节→$07FF；JSR 已证 spawn_dispatch_8026；INY CLC RTS。冷槽。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const stream_fetch_7ac_8479 = {
  name: "stream_fetch_7ac_8479",
  entryPhys: 0x14479,
  spans: [[0x14479, 0x14480]],
  doc: "流字节→$07AC,x；INY RTS。冷槽(xrefs 静态零站)。体逐字节合。b239 全符。",
};
const apuirqack_setbit6_8480 = {
  name: "apuirqack_setbit6_8480",
  entryPhys: 0x14480,
  spans: [[0x14480, 0x1448e]],
  doc: "LDA #$00 STA $4015（APU 中断应答）；$07FE |= #$40。冷槽。 "
      + "体逐字节合、跳表槽位/BMI 汇点复核字确。b252 全符。",
};
const objptr_wide8_set04_848e = {
  name: "objptr_wide8_set04_848e",
  entryPhys: 0x1448e,
  spans: [[0x1448e, 0x144a5]],
  doc: "X←X*4+1(TXA/ASL/ASL/TAX/INX——旧注『×8』值误)读流字节→$07CE,x；X←$0738 复位；$0728,x|=#$04；"
      + "INY RTS。冷槽(xrefs 静态零站)。体逐字节合。b240 勘。",
};
const timer76c_gate_84a5 = {
  name: "timer76c_gate_84a5",
  entryPhys: 0x144a5,
  spans: [[0x144a5, 0x144b8]],
  doc: "$076C,x==0→流字节装载倒计时；一律 INY 消费操作数后 DEC；倒计时未尽→BNE 已证 $84CB"
      + "(stream_ptr_reload_84cd 冷落点，b221 同批互证)；归零→INY INY 跳随后操作数 RTS（bd 6c 07/d0 05/"
      + "b1 00/9d 6c 07/c8/de 6c 07/d0 16/c8 c8/60 全字节确）。入口=JMPI 分字节跳表（低 $832C/高 $834A）"
      + "表项 14=a5/84 落点（b221 静态确）；无 JSR/JMP 静态站。热：派发器直入 3009 次（2598 续行/411 归零）"
      + "观察保留。b221 全符。",
};
const timer774_gate_84b8 = {
  name: "timer774_gate_84b8",
  entryPhys: 0x144b8,
  spans: [[0x144b8, 0x144cb]],
  doc: "$0774,x 同制式倒计时门：$0774,x==0→装载 ($00),Y→$0774,x；INY；DEC $0774,x；未尽(BNE)→跳入已证 "
      + "$84CB 续行；归零→INY INY 跳操作数 RTS。热：派发器直入 258 次。体逐字节合。b238 全符。",
};

// —— 第五十批（2026-12-03）：bank4 phys$1292f-$12afa 脚本行为派发族 10 例程 ——
// 主槽扫描 main_slot_scan_a1d3 尾 $A21C JMPI→$A92F 行为门（fz20k 窗实证 2106 入）；门头两枚
// 冷值标（#$0F→JMP $A83E；#$11 计时阶梯），常态直落尾派发：($6C,x&$7F)*2 查 $A97E 主行为
// 向量表(11 向量，出 span 数据) JMPI。vec1 进计时派发 $AA18，再以 ($0466,x)*2 查 $AA2F
// 阶段表(5 向量，出 span) 跑计时阶段机 stage0..3+alt。表让位 $A97E-$A993/$AA14-$AA18/
// $AA2F-$AA38（台账不划）。已证共享子程=$B21A/$B223/$B230/$B235/$B241（bank4 flip 族）；
// 未证透明=$A83E/$B716/$B83C/$B23C；出 span 分支 $AB0E/$AB15=下一批 span 落点。
const gate11_ladder_dispatch_a92f = {
  name: "gate11_ladder_dispatch_a92f",
  entryPhys: 0x1292f,
  spans: [[0x1292f, 0x1297e]],
  doc: "行为派发门：$C1,x==#$0F→JMP $A83E(56 批 behav_jmpi_dispatch_a83e)；==#$11 阶梯——$D1==2 直跳清bit4，否则 $4C,x&$C0 非零→尾派发；"
      + "INC $038E 后 <$60→$3E,x 清 bit4、==$60→$45,x=#$5A RTS、$60..$BF→尾派发、≥$C0→$038E 清零后清 bit4；清 bit4 两支均 JMP $A96B 尾派发（b201 补）；"
      + "尾 ($6C,x&$7F)*2 查 $A97E 表(56 批 VA97E 划账) JMPI。fz20k 2106 入全走常态尾派发(vec0 1016/vec1 343/出窗 747)，#$0F/#$11 径冷。",
};
const behave_main_a994 = {
  name: "behave_main_a994",
  entryPhys: 0x12994,
  spans: [[0x12994, 0x12a14]],
  doc: "主行为向量0(fz20k 查表入 1016)：$4C,x 负→RTS；JSR 已证 engage_state_net_b716 BCS→尾 $AA07（b201 转正）；$4C,x 奇→尾；"
      + "$045A,x<4 且 $0458,x<4→JSR 已证 $B223 后入尾；$0458,x≥4→$046C,x 负?#$C0:#$40 写 $0311,x；"
      + "$045A,x≥4 径：$0373,x 负→回 $0458,x 判定，否则 $0458,x≥$30→($046C,x&$7F|$02) 查 $AA14 字节表(出 span)写 $0311,x，"
      + "余 $046C,x bit0?#$80:#$00；随后 $45,x&$7F==1→直奔尾，否则 $45,x=1 入尾；尾 $046C,x 负→JSR 已证 $B241 否则 JSR 已证 $B235，RTS。"
      + "界内跳入 $AA04/$AA07/$AA0A/$AA10（fz 实证 $B82D BCS 侧 287/$B235 回 539/$B241 回 477）。",
};
const behave_timer_dispatch_aa18 = {
  name: "behave_timer_dispatch_aa18",
  entryPhys: 0x12a18,
  spans: [[0x12a18, 0x12a2f]],
  doc: "主行为向量1 计时派发(fz20k 查表入 343)：$4C,x 负 RTS；($0466,x)*2 查 $AA2F 阶段表(出 span 5 向量字 "
      + "39aa/53aa/83aa/bfaa/faaa 字确) JMPI($0029)@phys$12A2C（本员体内指令，与 b228 主表 TBL-1297B 同构先例）"
      + "入计时阶段机。xrefs 静态空。体逐字节合。b231 全符。",
};
const timer_stage0_aa39 = {
  name: "timer_stage0_aa39",
  entryPhys: 0x12a39,
  spans: [[0x12a39, 0x12a53]],
  doc: "计时阶段0：$046C,x bit0→$0311,x=#$00 否则 #$80；——勘：漏记 LDA#$00 后 BEQ@$AA45 恒取 quirk"
      + "(b240 stage3_alt BNE 恒取同款第二例)；$45,x=1；INC $0466,x 落穿阶段1入口 $AA53("
      + "timer_stage1_aa53，中间无 RTS 落穿属实)。阶段表冷槽(fz20k 零入)。体逐字节合。b242 勘。",
};
const timer_stage1_aa53 = {
  name: "timer_stage1_aa53",
  entryPhys: 0x12a53,
  spans: [[0x12a53, 0x12a83]],
  doc: "计时阶段1：$045A,x<$0C→$0373,x 负且 &#$7F≠2 则 JSR 已证 flip_toggle_b21a($B21A)，否则 RTS；"
      + "$045A,x≥$0C 翻转复位链：$046E,x=#$00；$046C,x 负→JSR 已证 flip_setter_net_b23c($B23C)+$046E,x=#$FF"
      + "(BNE 恒取)，否则 JSR 其同 span 腿 $B230；INC $0466,x 落穿阶段2(timer_stage2_aa83 入口 $AA83)——"
      + "勘：旧注『$B23C(未证)』过时，flip_setter_net_b23c 已证(entry $1323C，$B230/$B235/$B241/$B248/"
      + "$B254 同 span 腿)。额外入口=已证 timer_stage4_aafa 体内 JMP $AA53@log$AB04(4c 53 aa 字确，阶段4回跳)。"
      + "阶段表冷槽。b235 勘。",
};
const timer_stage2_aa83 = {
  name: "timer_stage2_aa83",
  entryPhys: 0x12a83,
  spans: [[0x12a83, 0x12a9a]],
  doc: "计时阶段2(fz20k 查表入 142，本族热档)：JSR 已证 timer_pair_gate_b83c($B83C)——勘：旧注『未证』过时，"
      + "b234 已证具名——BCS→RTS；$0466,x==0→RTS；$0373,x 负→JSR 已证 flip_toggle_b21a($B21A)+INC $0466,x "
      + "RTS；非负→跳入已证 timer_flipcheck_aa9a。体逐字节合。b236 勘。",
};
const timer_flipcheck_aa9a = {
  name: "timer_flipcheck_aa9a",
  entryPhys: 0x12a9a,
  spans: [[0x12a9a, 0x12ab5]],
  doc: "翻转一致性检查：$046E,x 与 $046C,x 符号相异→跳入翻转切换($AAB5，出 span，双腿 BPL/BMI 对称)；"
      + "同号→$045A,x≥$20 出 span 分支 $AB0E(下一批 span 透明)否则 RTS。入口=已证 timer_stage2_aa83 体内 "
      + "BPL@$AA91 跳入(25 批 E 标签先例)；fz20k 零入=冷段。体逐字节合。b238 全符。",
};
const timer_flip_toggle_aab5 = {
  name: "timer_flip_toggle_aab5",
  entryPhys: 0x12ab5,
  spans: [[0x12ab5, 0x12abf]],
  doc: "翻转切换：$65,x ^= #$80(LDA/EOR#$80/STA)；INC $0466,x；RTS@$AABE。入口=界内跳入恰一——"
      + "$AAA4 BNE(30 0F，bmi@12aa4 字确)→$AAB5；旧注『$AAA4 BMI/$AAA9 BPL』双径系勘：$AAA9 实为 "
      + "NOP(前导 LDA $046C,X 吞 1 字节)，BPL@$AAA2 跳向前 $AAAD 非跳入，$AA9D BMI 落穿 $AA9F 非跳入。"
      + "冷段。——b247 勘(支向/支别类第二例)。体逐字节合。",
};
const timer_stage3_aabf = {
  name: "timer_stage3_aabf",
  entryPhys: 0x12abf,
  spans: [[0x12abf, 0x12adc]],
  doc: "计时阶段3：$0373,x 负→JSR 已证 $B21A+$046E,x=#$00；$046C,x 负→$046E,x=#$FF；$0466,x=#$02；RTS；"
      + "$0373,x 非负→BPL@$AAC2 界内跳入 stage3_alt_aadc。阶段表冷槽(xrefs 静态零站)。"
      + "体逐字节合。b239 全符。",
};
const stage3_alt_aadc = {
  name: "stage3_alt_aadc",
  entryPhys: 0x12adc,
  spans: [[0x12adc, 0x12afa]],
  doc: "计时阶段3 异径：$0458,x<$20→出 span 分支 $AB15(=$12B15，落 timer_stage4_aafa 尾 RTS，下一批 span 透明)；"
      + "否则 $046C,x bit0→$0311,x=#$80 否则 #$00；INC $0466,x；RTS。入口=$AAC2 BPL 界内跳入(18 0b 字确)"
      + "——勘：LDA#$80 后 BNE@$AAEF 恒取(必跳 $AF6 越过 #$00 腿)，旧注漏记 quirk。体逐字节合。b239 勘。",
};

// —— 第五十一批（2026-12-03）：bank4 phys$12afa-$12f3a 配对行为 handler 族 13 例程 ——
// 主行为表 $A97E vec2=$AB16 头 + 二级子表 $AB4C（12 向量出 span，运行时有效索引 0/6/7→
// $AB5E/$AE78/$AEE9；其余槽字节对=数据噪声）的双人配对（slot X 与 X^1）行为状态机家族：
// $0470,x=子表选择、$0472,x=阶段、$0474/$0476,x=目标坐标对。计时表 vec4=$AAFA 计时阶段4 一并收编。
// 全族 fz20k 零入（冷）：入口证据=$AB4C/$AA2F 表向量（--pairs 命中表位）+ 静态 JMP $AEE9×2、
// JSR $AD93、JMP $AD90（xrefs 按字节扫描）。已证共享子程=$B21A/$B223/$B230/$B235/$B241；
// 未证透明=$B23C/$B260($B432 五十三批收编)与 $A138/$AB4C 表。$AE73/$AE77/$AEE4 等界内跳入跨 span 由派发层承担。
const timer_stage4_aafa = {
  name: "timer_stage4_aafa",
  entryPhys: 0x12afa,
  spans: [[0x12afa, 0x12b16]],
  doc: "计时阶段4(阶段表 vec4)：$0373,x 负→$0466,x=1 后 JMP 已证 timer_stage1_aa53($12A53)；否则 "
      + "$045A,x≥4→RTS，余 $0466,x=0 且 $6C,x=0。$AB0E/$AB15=50 批 stage3 出 span 分支落点(界内)。"
      + "fz20k 零入=冷槽。体逐字节合。b240 全符。",
};
const pair_behav_init_ab16 = {
  name: "pair_behav_init_ab16",
  entryPhys: 0x12b16,
  spans: [[0x12b16, 0x12b3a]],
  doc: "主表 vec2 配对行为初始化(冷槽，vec2=16 ab@phys$12982 字确)：$6C,x 负→BMI 中段跳入子表装载($AB3A 已证 "
      + "pair_stage_loader_ab3a 双入口)；否则 $6C,x|=$80、$0470,x/$0472,x=0、$45,x=#$01；$046C,x 负→JSR 已证 "
      + "flip_setter_net_b23c 体内腿 $B241，尾 BNE@$AB37 依返回 Z——勘：旧注二分『否则 JSR $B235』失准，实三路："
      + "$B241 返回 Z=0→跳 $B432、Z=1→落穿 $AB34 再 JSR 同 span 腿 $B235、非负→径 JSR $B235；JSR 已证 "
      + "pair_relay_b432 落穿子表装载。b233 勘。",
};
const pair_stage_loader_ab3a = {
  name: "pair_stage_loader_ab3a",
  entryPhys: 0x12b3a,
  spans: [[0x12b3a, 0x12b4c]],
  doc: "配对子表装载：($0470,x) ASL 查 $AB4C 子表 stride-2（12 向量出 span，有效 0/6/7→$AB5E/$AE78/$AEE9），"
      + "$29:$2A←表项后 JMPI($0029)——b229 归因细化：b227 入账之『TBL-12B49』即本员体内 JMP($0029)@"
      + "phys$12B49（界内）。入口=已证 $AB16 尾 JSR $B432 落穿＋$AB18 BMI@$AB18 取支中段跳入（两路 "
      + "predprobe 双证）；全库无 JSR/JMP 静态站（xrefs 空）。装载体逐字节合。b229 全符。",
};
const pair_state0_ab5e = {
  name: "pair_state0_ab5e",
  entryPhys: 0x12b5e,
  spans: [[0x12b5e, 0x12c0a]],
  doc: "子表 vec0 状态机(冷，表项 5e ab@phys$12b4c 字确、xrefs 空表直入)：$C1,x∈[6,A)→$0470,x=#7 后 JMP 已证 "
      + "pair_clear_aee9；$0472,x 阶段派发(0→差段/1→阶段1/其余→阶段2)：16 位差 $0474/$0476−$79/$82,x，"
      + "BCS→#$40 写 $0311,x，C=0→JSR 已证 neg16_29_b260($B260)——勘：旧注『未证』过时已具名——+#$C0 写 "
      + "$0311,x(BNE 恒取)；差 hi=0∧lo<8→INC 阶段落穿阶段1 否则 RTS；阶段1：$0311,x=0、$0373,x 负→INC 阶段"
      + "落穿阶段2 否则 RTS；阶段2 伙伴槽 Y=X^1 三关($003E,Y 非负∨$036B,Y 非负∨$0311,Y≠0)任一 或 16 位差 "
      + "$00AF/$00B8,Y−$AF/$B8,x≥$28(BCS)→换位尾($45,x=#4、$AF/$B8,x+=4、$0474/$0476→$79/$82,x、$0478,x|$80→"
      + "$036B,x、$0470,x=#6)；伙伴空闲且 Δ<$28→JSR 已证 $B223 让位本帧 RTS。体逐字节合。b233 勘。",
};
const pair_state1_ac0a = {
  name: "pair_state1_ac0a",
  entryPhys: 0x12c0a,
  spans: [[0x12c0a, 0x12cf2]],
  doc: "子表 vec1 状态机(冷，表项 0a ac@phys$12b4e 字确；66 带 0 观测)：$C1,x∈[6,A)→$0470,x=7 后 "
      + "JMP 已证 pair_clear_aee9；阶段0 同制式差测(16 位 $0474/$0476−$79,x/$82,x→$29:$2A；BCS→#$40 写 "
      + "$0311,x，借位→JSR 已证 neg16_29_b260($B260，旧注未证已刷)+#$C0 写 $0311,x(BNE 恒取)； "
      + "差 hi=0∧lo<$08→INC 落穿阶段1 否则 RTS)；阶段1(Y=$0456,x 伙伴槽)：($0359,Y)==$035B,x ∧ "
      + "$0369,Y 非负→$6C,x=0 RTS，否则 $0311,x=#$80；$0363,x 非负→INC，负→($0373,x 负 ∧ &$7F==2→INC， "
      + "否则 RTS)；阶段≥2(Y=X⊕1)：勘——三关门旧注『$0311,Y==0 放行，与 vec0 相反』方向倒置：实 "
      + "$0311,Y≠0 方入 Δ 测量(==0→径落换位尾；vec0 三关门为『$003E,Y 非负∨$036B,Y 非负∨$0311,Y≠0 "
      + "任一→换位尾』——确相反)；Δ=$AF,x/$B8,x−$00AF,Y/$00B8,Y(减向与 vec0 相反) lo 字节 CMP#$28： "
      + "≥$28→换位尾、<$28→$45,x=#$4B RTS；换位尾变体：$45,x=4、16 位 $AF,x/$B8,x−=$000A、 "
      + "$0474→$79,x∧$0476→$82,x(旧注漏两写，实化)、$0478,x|#$80→$036b,x(写点实化)、 "
      + "($0478,x&$7F)*2 查 $A138 表(出 span)→($29),Y6/7→$035B,x/$0363,x、$0470,x=6。 "
      + "界内跳入 $AC54/$AC69/$AC7E/$AC81/$ACAE。体逐字节合(除勘点)。b262 勘。",
};
const pair_state2_acf2 = {
  name: "pair_state2_acf2",
  entryPhys: 0x12cf2,
  spans: [[0x12cf2, 0x12d90]],
  doc: "子表 vec2/vec3 状态机(表项 f2 ac×2@phys$12b50/$12b52 字确；带观测 3138=L06/b169_bot/b169b "
      + "三带各 1046)：阶段0→JSR 已证 pair_dist_gate_ad93 BCS→RTS(落点=$ACF1 vec1 span 尾 RTS 共站)； "
      + "差 $0474/$0476−$94,x/$9D,x→$29:$2A：BCC 借位→JSR 已证 neg16_29_b260+#$80 写 $0311,x(BNE 恒取)， "
      + "BCS→#$00 写 $0311,x(两写旧注漏，实化)；lo<$08→直入 $0478,x 段；≥$08 段(旧注整段漏，实化)： "
      + "$0373,x 非负→RTS($ACF1 共站)，负→$65,x 负→#$C0/非负→#$40 写 $0311,x 后入 $0478,x 段 "
      + "(lo CMP 不测 hi quirk)；勘：$0478,x 负→JSR 已证 flip_setter_net_b23c($B23C 入口)、非负→JSR "
      + "同员头入 $B230——旧注『负→$B230 否则 $B23C(未证)』方向倒置且『未证』过时($B230/$B23C 同员 "
      + "双入口)；($AD46 JMP/$AD49 落穿汇合 $AD4C) INC 阶段→落穿阶段1 $AD4F；$0472,x==1 直入 $AD4F： "
      + "$0373,x 负 ∧(&#$7F==2∨==1)→$C1,x==4∨$045A,x≥8→$45,x=8；$C1,x==9→#$48；否则 $0363,x 负→#$38 "
      + "非负→#$09(各腿 BNE 恒取)→INC RTS；$0373,x 非负→RTS。阶段≥2→$ACFB JMP→已证 pair_tramp_ad90 "
      + "→pair_deactivate_ae6f。体逐字节合(除勘点)。b262 勘。",
};
const pair_tramp_ad90 = {
  name: "pair_tramp_ad90",
  entryPhys: 0x12d90,
  spans: [[0x12d90, 0x12d93]],
  doc: "三字节跳板：JMP 已证 pair_deactivate_ae6f(4C 6F AE 字确)。入口=pair_state2_acf2 阶段≥2($ACFB 相) "
      + "带内 b244 已见($AD90/$ADDA 双跳板之一)。体 3 字节合。b247 全符。",
};
const pair_dist_gate_ad93 = {
  name: "pair_dist_gate_ad93",
  entryPhys: 0x12d93,
  spans: [[0x12d93, 0x12dcd]],
  doc: "攻击距离门(入口 JSR $ACFE@phys$12CFE 恰 1 站)：$0422==5 且 $035B,x==6 且 $94,x<$41→$0311,x=#$C0，否则"
      + "跳尾 CLC；d=$79,x−$70(SEC SBC)：无借位→$19=d 原值，借位→取反成 |d| 且 $0311,x=#$40(勘：#$40 写条件系"
      + "借位即 $79,x<$70，旧注作『d≥4 时改 #$40』混淆两条件)；d CMP#4：<4→CLC，≥4→SEC。其余组合 CLC。"
      + "体逐字节合。b250 勘。"
};
const pair_state3_adcd = {
  name: "pair_state3_adcd",
  entryPhys: 0x12dcd,
  spans: [[0x12dcd, 0x12e6f]],
  doc: "子表 vec4 状态机(表项 cd ad@phys$12b54 字确；带观测 10113=l12x 4098/b169_bot 3343 在列)： "
      + "阶段0→$046C,x 负→JSR 已证 flip_setter_net_b23c($B23C，旧注未证已刷)否则 JSR 同员头入 $B230， "
      + "INC；阶段1：$0373,x 负→(&#$7F==2→定态支；$0363,x 负→写向支，非负→RTS=出 span $AE77 "
      + "deactivate 尾共站，归属实化)；定态支：$C1,x==8?$8:$7→$45,x、$0472,x=#3(下帧按派发落 "
      + "deactivate)、RTS；写向支：$046C,x bit0?#$80:#$00→$0311,x、INC(落穿阶段2)；$0373,x 非负→ "
      + "$0363,x 非负 RTS 否则 $0458,x<$12→写向支；阶段2(勘：旧注『阶段3』段号误——派发 cmp#$2 beq "
      + "段；Y=$0456,x)：伙伴同位($0359,Y==$035B,x ∧ $0369,Y 非负)→跳入出 span $AE73 共站写 $6C,x=0 "
      + "(归属实化)；$0373,x 负 ∧ &#$7F==2→$45,x=7、INC、$0422==$0B ∧ $035B,x==1→$0311,x=#$C0； "
      + "余 RTS；其他阶段→JMP 已证 pair_deactivate_ae6f。体逐字节合(除勘点)。b262 勘。",
};
const pair_deactivate_ae6f = {
  name: "pair_deactivate_ae6f",
  entryPhys: 0x12e6f,
  spans: [[0x12e6f, 0x12e78]],
  doc: "配对停用尾：$4C,x 负(BMI)→$AE77 RTS 否则 $6C,x=#0 后 RTS。入口=跳板 $AD90/$ADDA "
      + "(JMP 6F AE×2，xrefs 恰 2 站)；无中段跳入(xrefs 证)。体逐字节合。b244 全符。",
};
const pair_state5_ae78 = {
  name: "pair_state5_ae78",
  entryPhys: 0x12e78,
  spans: [[0x12e78, 0x12ee9]],
  doc: "子表 vec5/6 前后夹位（冷）：LDY $0456,X 取伙伴 Y；门——勘：旧注『伙伴($0359,Y)==$035B,x 且 $0369,Y "
      + "非负→走 BCS 侧』组合方向乱：实 BNE@$AE81 不等→径入差段 $AE88；相等再验 $0369,Y：非负→BPL@$AE86 "
      + "直落 $AEC8（跳过 $0369/$045C 双门，该路不可能写 $45=4）；负→落穿差段。差=($AF/$B8,x)−"
      + "($00AD/$00B6,Y)→$29:$2A：BCC(落后)侧 $0369,Y 负 ∧ $045C,x<$1C→$45,x=4 RTS($AEDF 共享尾)；"
      + "$036B,x 正→$6C,x=0 RTS；否则 $0311,x=#$00，$45,x&$7F==3→RTS 否则=3。BCS(超前)侧 $AEBC 双门重验"
      + "（亦可落 $AEDF 写 4——勘：旧注『镜像』未记两侧共享 =4 腿），后 $036B,x 正→$6C=0，否则 $0311,x=#$80、"
      + "$45&$7F==5→RTS 否则=5。入口=真间接跳表 TBL-12B49（phys$12B49=6C 29 00 即 JMP($0029)，表项起 "
      + "phys$12B4C：$AB5E/$AC0A/$ACF2/$ACF2/$ADCD/$AE78/$AE78/$AEE9/$AEFD，次对 b5 c1 观察）——vec5=vec6="
      + "$AE78 新证；全库无 JSR/JMP 静态站；前驱 $AE77 RTS 不落穿；phys$362eb 字节对系 CHR 数据误 hit。b227 勘。",
};
const pair_clear_aee9 = {
  name: "pair_clear_aee9",
  entryPhys: 0x12ee9,
  spans: [[0x12ee9, 0x12efd]],
  doc: "配对清除：JSR 已证 $B223；Y=$0456,x 伙伴槽；($0359,Y)!=$035B,x→BNE→$AEE8 RTS(保持)；$0369,Y 非负→"
      + "BPL→$AEE4——勘：旧注『$0311,x=0(解除攻击位)』失准，落点 $AEE4-8 系已证 pair_state5_ae78 共享尾腿 "
      + "LDA#$00 STA $6C,x RTS（清 $6C,x 非 $0311）；负腿→RTS $AEFC。入口=子表 vec7 字确(表基 phys$12B4C "
      + "+$0E=aee ae，xrefs 无 JSR/JMP 表直入)+$AB6D/$AC19 JMP 恰 2 站字合。fz20k 零入。b235 勘。",
};
const pair_timer_aefd = {
  name: "pair_timer_aefd",
  entryPhys: 0x12efd,
  spans: [[0x12efd, 0x12f3a]],
  doc: "配对计时状态机(子表 vec8，冷)：$0472,x≠0→尾 $AF31；=0：差 $0474/$0476−($79/$82,x)→$29/$2A。BCS(无借位)"
      + "→JSR 已证 $B230；BCC→JSR $B260(未证)+JSR $B23C(未证)，后者归零则 BNE 不跳再 JSR $B230 一拍(旧注漏此径"
      + "——勘)。差 lo=$29<$8→$45,x=8、$0311,x=0、INC $0472,x，否则 RTS。尾 $AF31：$4C,x 负→RTS 否则 $6C,x=0。"
      + "$AFE2 中段语义=五十二批 rts_lander_afe2(不在本 span，主表 vec4 $AF72 跳入)。体逐字节合。b249 勘。"
};

// —— 第五十二批（2026-12-03）：bank4 phys$12f3a-$131f2 主表 vec3-vec10 配对行为 handler 族 16 例程 ——
// 主表 ph$1297E 11 向量 raw：94a9|18aa|16ab|3aaf|5caf|efaf|b5b0|feb0|3cb1|8cb1|8db1 → vec3-$AF3A…vec10-$B18D
// 全归本批；上界止 $B1F2(39 批 flip_svc_b1f2 前)。族制式：入口 LDA $6C,x/BMI 锁存径/ORA #$80/STA $6C,x，
// 低 7 位=行为号(已证 gate11_ladder_dispatch_a92f $A97B JMPI)。全域 xrefs：除 $B126(←$A89A/$B0BD/$B106)
// 外界外无静态指向本区。表让位 $B033-$B03C raw 3db0 42b0 51b0 5eb0 75b0(5 向量，仅 $B026/$B02B 两读)。
// predprobe 口径坑：目标出窗不落计数——"分支无后继计数"=恒取而非未执行($B04F/$B1B8 等恒走据此判定)。
const behave3_partner_hold_af3a = {
  name: "behave3_partner_hold_af3a",
  entryPhys: 0x12f3a,
  spans: [[0x12f3a, 0x12f5c]],
  doc: "主表 vec3 伙伴锁存检查：首入 $C1,x==$11→$45,x=#$44 否则 #$4B($AF48 LDA#44/$AF4A BNE 恒取) RTS；"
      + "锁存径 $AF51 LDY $0456,x 伙伴槽→$004A,y bit7 未置→BEQ 出 span 落已证 pair_timer_aefd span 内 "
      + "$AF35(解锁存，落点覆盖字确)否则 RTS@$AF5B。入口证据=主表 vec3 向量；fz 入 92(首入 5/锁存 87，"
      + "$AF35 取 4)/lg 冷；#$44 侧 $AF48-$AF4A 冷。体逐字节合。b242 全符。",
};
const behave4_pair_measure_af5c = {
  name: "behave4_pair_measure_af5c",
  entryPhys: 0x12f5c,
  spans: [[0x12f5c, 0x12fe2]],
  doc: "主表 vec4 配对测量(两带全冷，入口证据=主表向量)：首入 $45,x=1、$0472,x=0；锁存径 $0472,x≠0→JMP 界内 "
      + "rts_lander_afe2；LDY $0454,x JSR 已证 pair_diff_triplet_b272(三对 16 位绝对差→$2B/$2D/$29，符号→$19/$1A)；"
      + "$2B≥4→$AF99 等待环($0373,x 负→BMI $AF81 回边；非负→$1A&1?#$80:#$00 写 $0311,x)；$29≥6→$1A bit7?"
      + "#$C0:#$40 写 $0311,x 后 BNE $AFB0 恒走；$29<6→$AFBC：$044C,x=$0454,x、$19=$00BF,y、LDY#0 无终止符线性扫 "
      + "$B364(raw 12 14 15 16 17 1A 6 项，不匹配则越界读进 $B36A 指令字节=ROM 行为勿加保护)命中序号→$0448,x、"
      + "$45,x=#$11、INC $0472,x；尾 $AFB0 $1A BPL→JSR 已证 $B235 否则 $B241。$AF90/$AF97/$AFA9 BNE 恒取。",
};
const rts_lander_afe2 = {
  name: "rts_lander_afe2",
  entryPhys: 0x12fe2,
  spans: [[0x12fe2, 0x12fef]],
  doc: "vec4 阶段≠0 落点：$45,x&$7F==0→$6C,x=0；RTS。唯一入口=behave4 $AF72 JMP；两带全冷。"
      + "五十批 pair_timer_aefd doc 称'含 $AFE2 中段'系措辞失准(span 不含 0x12fe2)，正主=本例程(52 批勘误②)。",
};
const behave5_stage_dispatch_afef = {
  name: "behave5_stage_dispatch_afef",
  entryPhys: 0x12fef,
  spans: [[0x12fef, 0x13033]],
  doc: "主表 vec5 阶段派发(本区最热 fz 583/lg 443)：首入 $AFEF LDA $6C,X 负→锁存径，否则 ORA #$80 "
      + "STA $6C,X 消耗标记（b217 勘：旧注整体漏记此正文效应）；$047E,x<3→JSR 已证 $B223+$046C,x "
      + "负?JSR 已证 $B241:已证 $B235；≥3→$AFFE $046C,x 负?JSR 已证 $B248:已证 $B254+$45,x=1；锁存径 "
      + "$B021 ($047E,x)*2 查 $B033 子表 5 向量{$B03D/$B042/$B051/$B05E/$B075}字节确、≥5 读 $B03D 起 "
      + "指令字节并 JMPI(ROM 事实：JS 复刻须逐字节照读，禁加界检查)；带内仅观测类别 1/2/3。子表 JMPI "
      + "520/393→槽1×246/181、槽3×240/193、槽2×34/19，槽0/槽4 经表 0 入。入口=全 PRG 无静态 JSR/JMP/"
      + "分支，bank4 phys$1285b/$12988 EF AF 指针字节对（span 未归属）系主表 vec5 向量候选，运行时 "
      + "JMPI 观察为准。b217 勘。",
};
const sub_clear_b03d = {
  name: "sub_clear_b03d",
  entryPhys: 0x1303d,
  spans: [[0x1303d, 0x13042]],
  doc: "子表槽0/共享解锁存落点：$6C,x=0；RTS。表槽 0 经 JMPI 零命中（vec0=3d b0@phys$13033 字确）；实入=分支 5 站——"
      + "$B04F(41+29)/$B05B(7+6)/$B068(15+11)(恒等式 63/46 ✔)＋勘 2 站 BEQ@$B078/BCS@$B07F（分支扫描实证，"
      + "属主=已证 sub_geom_band_b075，旧注低计）。b232 勘。",
};
const sub_countdown_b042 = {
  name: "sub_countdown_b042",
  entryPhys: 0x13042,
  spans: [[0x13042, 0x13051]],
  doc: "子表槽1 倒计时(fz 246/lg 181，$B033 槽1 向量 42 b0 字确)：DEC $0464,x/LDA 非零→BNE 界内跳入 "
      + "sub_ptype19_b05e 共享尾 $B074 直返；到点 $0464,x=#$FF，LDA#$FF 置 Z=0⇒$B04F BNE $B03D 恒取"
      + "(=解锁存，实测 41/41、29/29 全取，疑点排除)。$B045 观测 1 次 far-RTI 落入(bank7 $8C26 远返存根)；"
      + "全域无静态 JSR $B042（xrefs 复空）。b230 全符。",
};
const sub_pflag_c0_b051 = {
  name: "sub_pflag_c0_b051",
  entryPhys: 0x13051,
  spans: [[0x13051, 0x1305e]],
  doc: "子表槽2 伙伴标志门(fz 34/lg 19)：Y=$0456,x 伙伴槽；$004A,Y&$C0≠$C0→BNE 已证 sub_clear_b03d($B03D)"
      + "(具名补记)；==$C0→RTS。体逐字节合。b237 全符。",
};
const sub_ptype19_b05e = {
  name: "sub_ptype19_b05e",
  entryPhys: 0x1305e,
  spans: [[0x1305e, 0x13075]],
  doc: "子表槽3 伙伴型号门（$B033 表项3=5e b0→$B05E，b222 已确；fz 240/lg 193）：$0456,x→Y，$0043,y&$7F≠$19→"
      + "$B03D 分发出口；$0458,x<$24→BCS 免取→RTS@$B074；≥$24→落穿共享尾 $B071 JSR 已证 $B223→$B074 RTS——"
      + "该尾与 sub_countdown_b042 $B048 BNE 界内跳入共用（b224 逐字节确）。b224 全符。",
};
const sub_geom_band_b075 = {
  name: "sub_geom_band_b075",
  entryPhys: 0x13075,
  spans: [[0x13075, 0x130b5]],
  doc: "子表槽4 几何带判定（全冷；入口证据=$B033 子表槽 4 词向量 75 b0 字节对确，b217 五向量表复核）："
      + "$045E,x==0→BEQ $B03D；$045A,x≥6→BCS $B03D；$0458,x 三档：≥$30→BCS $B08E、<$28→BCC $B095（双腿 "
      + "$046C,x 符号镜像互补 BPL/BMI 对→$0311,x=#$40/#$C0 字节确）、[$28,$30)→BCS 跳入共享尾 $B071 JSR 已证 "
      + "$B223 后 RTS；尾强制 $45,x&$7F==1（BEQ 已 1 跳 $B0B4 RTS，否则写 #1）。b222 全符。",
};
const behave6_typegate_stream_b0b5 = {
  name: "behave6_typegate_stream_b0b5",
  entryPhys: 0x130b5,
  spans: [[0x130b5, 0x130fe]],
  doc: "主表 vec6 型号门流(fz 440/lg 303)：头 $6C,x 非负→ORA#$80 STA $6C,x（置 bit7 自锁——勘：旧注漏记此副作用，"
      + "锁存径 BMI@$B0B7 正赖此笔闭环）再 JSR 已证 behav_typestream_load_b126 载 $45,x，仅 $45,x∈{$53,$54}"
      + " 进伙伴判定 $B0CA(17 条两带零执行)：伙伴 $0043,y&$7F∈{$12,$19,$26} 或 $004A,y bit7 置→$45,x=#$2D，"
      + "否则 $044C,x=$0456,x；$B0E9 BNE 恒取；尾 $B0F1 $046C,x 负→JSR 已证 $B23C 否则已证 $B230。入口="
      + "主表 TBL-1297B vec6（phys$1297B=6C 29 00 即 JMP($0029)，表项起 phys$1297E vec0..vec10 十一次对，"
      + "vec6=b5 b0 字确，b228 新表入账；次段代码自 phys$12994 起）；全库无 JSR/JMP 静态站。b228 勘。",
};
const behave7_loader_flip_b0fe = {
  name: "behave7_loader_flip_b0fe",
  entryPhys: 0x130fe,
  spans: [[0x130fe, 0x13116]],
  doc: "主表 vec7(=fe b0 字确，fz 32/lg 32)：$6C,x 负→BMI 落已证 behav_latch_release_b116；否则头锁存 "
      + "ORA#$80 STA $6C,x(自锁 pattern)+JSR 已证 behav_typestream_load_b126 载 $45,x；$046C,x 负→JSR 已证 "
      + "flip_setter_net_b23c($B23C) RTS，非负→JSR 其同 span 腿 $B230 RTS。体逐字节合。b236 全符。",
};
const behav_latch_release_b116 = {
  name: "behav_latch_release_b116",
  entryPhys: 0x13116,
  spans: [[0x13116, 0x13126]],
  doc: "vec6/vec7 共用解锁存尾（高频 fz 429/lg 304）：$45,x&$7F==0→$6C,x=#0 且 $047A,x=#0；RTS。入口=BMI@$B0B7 "
      + "取支∈behave6_typegate_stream_b0b5 与 BMI@$B100∈behave7_loader_flip_b0fe（b225 分支扫描两站确，旧注"
      + " vec6/vec7 泛称具名）。b225 全符。",
};
const behav_typestream_load_b126 = {
  name: "behav_typestream_load_b126",
  entryPhys: 0x13126,
  spans: [[0x13126, 0x1313c]],
  doc: "按型号取行为字节：$C1,x*2 查 $B942 指针表(出 span)→$29:$2A；LDY $046A,x、($29),Y→$45,x；RTS——勘："
      + "旧注『第二读者 $82C5』不实：PRG 全域扫 abs 操作数 42 b9 仅 2 中，唯一代码读者即 $B126 本身；"
      + "log$82C5 处字节对系向量表数据项(其值=$B942)非读指令。静态调用者=xrefs 恰 3 站 $A89A(界外，带内 "
      + "0 次)/$B0BD(41/29)/$B106(2/2) 字合。体逐字节合。b234 勘。",
};
const behave8_flip_rearm_b13c = {
  name: "behave8_flip_rearm_b13c",
  entryPhys: 0x1313c,
  spans: [[0x1313c, 0x1318c]],
  doc: "主表 vec8 翻转再武装(fz 56/lg 16，vec8=3c b1@phys$1298E 字确)：首入头 ORA#$80 STA $6C,x 自锁——勘："
      + "副作用漏记（BMI 锁存径正赖此笔，b228 behave6 同款 pattern 正面例）；$046C,x 负→JSR 已证 "
      + "flip_setter_net_b23c 体内腿 $B248+JMP $B152，非负→同 span 腿 $B254；$C1,x==$11→$45,x=#$44 否则 #$01"
      + "（带内恒走 #$01，#$44 侧 2 条冷）；锁存径 $B161 $0373,x 负→JSR 已证 flip_toggle_b21a；JSR 已证 "
      + "pair_ready_gate_b36a(SEC⟺$045A,x<8∧$0458,x<$2C∧伙伴 $004A,y&$C0==$80∧$04A5&3==0，带内 50/13 次均从 "
      + "$B38E CLC 返)→BCC $B179；C=1 才走 $B16E 再武装块(6 条冷)：$45,x=#$4B、$6C,x=#$83 行为号切回 vec3；"
      + "$B179 $045A,x≥4 或 $0458,x≥$0A→$6C,x=0 解锁存否则 RTS。$B15A BNE 恒取。b232 勘。",
};
const rts_lander_b18c = {
  name: "rts_lander_b18c",
  entryPhys: 0x1318c,
  spans: [[0x1318c, 0x1318d]],
  doc: "主表 vec9=空 handler(单 RTS lander，无独立块)；全冷；入口证据=主表 vec9 向量。",
};
const behave10_pos_compare_b18d = {
  name: "behave10_pos_compare_b18d",
  entryPhys: 0x1318d,
  spans: [[0x1318d, 0x131f2]],
  doc: "主表 vec10 位置比较(fz 33/lg 46)：首入仅置锁存位；$B195 $0373,x 负→$047A,x=#$FF、$6C,x=0、JMP 已证 "
      + "flip_reset_gate_b203 中段 $B206(冷径 5 条，带内恒非负)；JSR 已证 engage_state_net_b716(带内经 $B82E 返 C=0⇒"
      + "BCS $B1E7 恒不取)；$4C,x&1→RTS(带内 0)；$0458,x<$047C,x→BCC 出 span 跳入已证 flip_svc_b1f2 中段 $B1F8"
      + "(带内 33/46 恒取)⇒其后 $B1BA-$B1F1 23 条两带零执行($045A,x 分档+$046C,x 符号/位0→$0311,x=#$C0/#$40/"
      + "#$80/#$00，尾 $046C,x 负→JSR 已证 $B241，JMP 已证 $B206)。$B1CB/$B1D2/$B1E0 BNE 恒取。",
};

// —— 五十三批：bank4 $B36A-$B537 配对就绪门/槽扫描/行为中继族 + 冷却再装填；
//    bank2 $8560 类型4脚本偏移门。表让位：$B40B-$B431(43B，3×13 行距$0D，
//    FF=空，读 $B3D4)；$B538-$B549(18B 冷却初值，索引 $C1,x，读 $B510)；
//    $85A6-$85AA(5B 50 A0 C0 C0 50，读 $8580)；岛 $8558-$855F(8B，已证
//    mode_gate_8507 在 $852C LDA $8558,Y 读)。blocks.json 旧账 LB40B/L855B
//    两已在三十一/三十二批划账，本批不重复计。
const slot_classify_b2dd = {
  name: "slot_classify_b2dd",
  entryPhys: 0x132dd,
  spans: [[0x132dd, 0x13364]],
  doc: "槽状态分类置位(X=槽号)：$044C,X 负→RTS；t=($6A,x&$70)>>4，t∈{3,5}→RTS，"
      + "否则 $1A=t；$19=4 起扫 $003C,Y 找高位为 0 之空槽(Y≤5，扫满→RTS)；"
      + "($6A,x&$70)≠0 支：dec $1A，$0448,X=($1A|$80)&$7F，$00BF,Y=TBL-$B364[$1A]，"
      + "$003C,Y=#$82；($6A,x&$70)==0 支：$00BF,Y=($C1,X==#$0C?#$1C:#$19)，"
      + "$003C,Y=#$82；共同尾 $044C,X=$1A|$80、$0043,Y=#$7F、$004A,Y|=#$20、RTS。"
      + "入口=已证 cam_dist_gate_a597 span 内 JSR@phys$125cb(唯一静态站点，tape_fuzz 实测 1575×)；"
      + "TBL-$B364 6B 紧随本例程 rts 后(已证 pair_ready_gate_b36a 之前)。",
};

const pair_ready_gate_b36a = {
  name: "pair_ready_gate_b36a",
  entryPhys: 0x1336a,
  spans: [[0x1336a, 0x1338f]],
  doc: "配对就绪门(fz 342/lg 1182)：SEC ⟺ $045A,x<8 ∧ $0458,x<$2C ∧ 伙伴 $004A,y&$C0==$80(y=$0456,x) "
      + "∧ $04A5&3==0，四失点共 $B38D CLC，余径 SEC+$B38C RTS。入口=JSR 恰 2 站——$A650(已证 "
      + "slot_classifier_a5ee 内，292/1118×)、$B169(已证 behave8_flip_rearm_b13c 内，50/63×)+bank7 "
      + "$EC26 远跳落 1×各；四分支带内双侧有记(fz 326/16、323/3、310/13、8/5)。五十二批 behave8 "
      + "doc 『未证门 $B36A』由此闭合。b214 逐字节复确认全符（恰 2 站+$B38E=RTS）。",
};
const pair_slot_scan_b38f = {
  name: "pair_slot_scan_b38f",
  entryPhys: 0x1338f,
  spans: [[0x1338f, 0x1340b]],
  doc: "配对槽扫描(入口=已证 slot_classifier_a5ee 内 JSR $A674 恰 1 站字确，fz 44/lg 34)：$0448,x 负→CLC-RTS；"
      + "$19=#$04 升环查伙伴槽 Y：跳过 $003C,Y 正 ∨ $0043,Y&$7F≠$65 ∨ $0359,Y≠$035B,x；命中定 $1c="
      + "表($C1,x:2→0/3→$0D/4→$1A/其余→CLC-RTS)；V=行表 $B40B[$00BF,Y−$12+$1c]（SBC#12/ADC $1c 字节序确），"
      + "V==$FF→跳过；($6A,x&$70)==((V+1)<<4&$70)→伙伴 $004A,y bit6 采样($B400 D0 00 零长度 BNE 恒落穿 "
      + "quirk 照录)→$0454,x=$19、SEC-RTS；环尽（$19 达 $07）→CLC-RTS。fz 环体 132 转、44 次 CLC 出，"
      + "SEC 命中径 $B3F8-$B408 带内冷(静态径路已核)；$B392 BMI 恒不取(运行时口径)。b230 全符。",
};
const pair_relay_b432 = {
  name: "pair_relay_b432",
  entryPhys: 0x13432,
  spans: [[0x13432, 0x1344c]],
  doc: "配对行为中继(入口=pair_behav_init_ab16 体内条件径 JSR $B432@phys$12B37($12B32 BNE 可跳过)静态扫恰 1 站，尾 RTS 落穿 "
      + "pair_stage_loader_ab3a($12B3A，b229 双证)——51/52 批 'JSR $B432 "
      + "未证'由此闭合；两带带内全冷=静态调用点证据式)：Y=$0456,X 伙伴槽；$0359,Y==$035B,X(BNE 不等→备径)；"
      + "等→$03A9=($00AD),Y、$03AA=($00B6),Y、JMP 尾 pair_relay_tail_b478；否则落穿 pair_relay_alt_b44c。"
      + "体逐字节合。b247 全符。",
};
const pair_relay_alt_b44c = {
  name: "pair_relay_alt_b44c",
  entryPhys: 0x1344c,
  spans: [[0x1344c, 0x13478]],
  doc: "中继备径(入口=界内跳 $B43B BNE@$B44C 字确，静态零 JSR/JMP 站=xrefs 合)：$046E,x←$0359,Y；"
      + "$0422·2→TBL-8B21(bank4 窗向量 3F 8B…字确)→$2F:$30；Y=$046E,x×5(ASL×2+ADC)+INY×2→"
      + "($2F),Y/($2F),Y+1 两字节→$03A9/$03AA(5 字节记录偏移 2/3 字段)；尾落穿 "
      + "pair_relay_tail_b478(b43b 径为 JMP 同尾)。带内冷，同中继链。体逐字节合。b246 全符。",
};
const pair_relay_tail_b478 = {
  name: "pair_relay_tail_b478",
  entryPhys: 0x13478,
  spans: [[0x13478, 0x13506]],
  doc: "中继尾(入口=静态 JMP@$B449 字确 + alt 落穿，带内冷)：$046E,x=0；$2F/$30=16 位减 ($AF,$B8,x)−"
      + "($03A9/$03AA)，BCC 无借位腿跳、借位→INC $046E,x(方向标志)；($0422)*2→表 $BD5C 向量→$2F/$30；"
      + "($035B,x)*2 读 ($2F) 一对→$29/$2A；Y=($046E,x?4:0)，($29),Y+0..3→$0470,x/$0478,x/$0474,x/"
      + "$0476,x(正/反两套 4 字节偏移记录)；$0422==5∧$D1≥3→($0474/$0476,x)−=$00F5(16 位高度修正，"
      + "SBC#$00 高字节借位腿)；$0422==1∧$035B,x==1∧$0423==0(LDA#$23 abs 后 BNE)→$0470,x=#7；"
      + "RTS@$B505。体逐字节合。b242 全符。",
};
const cooldown_reload_b506 = {
  name: "cooldown_reload_b506",
  entryPhys: 0x13506,
  spans: [[0x13506, 0x13538]],
  doc: "冷却再装填(入口新证 JSR@$A6A7∈slot_classifier_a5ee 恰 1 站字确，旧注方向宜正书，fz 82/lg 50)："
      + "$0464,x==$FF→清零 CLC(该行为不冷却)；$19=表 $B538[$C1,x]==0→清零 CLC；$0435==0 直取/==1 减 1/否则 "
      + "减 3（DEC×3 拆两段）；$19 归零或负→清零 CLC，否则 $0464,x=$19 SEC(SEC=冷却生效)。体逐字节合。b231 全符。",
};
const type4_offset_gate_8560 = {
  name: "type4_offset_gate_8560",
  entryPhys: 0x10560,
  spans: [[0x10560, 0x105a6]],
  doc: "类型4脚本偏移门(入口=已证 slot_script_tick_80c7 内 JSR $80DD lg 3195 + JSR@phys$1FD1E（log "
      + "$FD1E，bank7 未证区静态径；b214 勘：旧注作 $BD1E 系 log 地址一字之误）；bank7 $EC26 far-RTI "
      + "落 $8563 2×)：带内 3195/3195 $0361,x≠4→$85A5 RTS，主体 $8567-$85A4 双带全冷(静态径路已核)："
      + "$0359,x∈{1,3,4,7}→Y=0..3 否则 4→表 $85A6{50,A0,C0,C0,50}（b214 字节确）；|表−$77,x|>>1→$19；"
      + "$19=8−$19 钳≥0；JSR 已证 script_fetch_85d3；$AD,x=$29+$19。",
};

// —— 五十四批：bank4 $B54A-$B941 配对测距装载/门类网/定时器门。表让位：
//    $B64D-$B652(6B 01 02 01 02 02 01，读 $B583 索引 $0448,x&$7F)；
//    $B830-$B837(8B 0d×4 02×4，读 $B754/$B856 索引 $04A5&7)；
//    $B8B5-$B941(140B 指针/字节簇：$B8B5 向量组读 $B55E、$B8EB 子表
//    [40 40 40 80 80 40] 读 $B5A8、$B8F1 向量组读 $B63A；$B942 起指针表
//    为 51 批既有提及、55 批 TB942/POOL/TB998/VG 划账)。
const pair_measure_setup_b54a = {
  name: "pair_measure_setup_b54a",
  entryPhys: 0x1354a,
  spans: [[0x1354a, 0x1364d]],
  doc: "配对测距参数装载（入口=已证 slot_classifier_a5ee 内 JSR $A67C，fz 44/lg 34；JSR $A897@phys$12897=56 批 "
      + "pair_measure_behav_a886 已闭合；未证 JMP 中段 $B5A3@phys$9459（无属主直窗，观察项保留））："
      + "$047A,x==$FF→复位段；$C1,x==$0F→Y==0?复位:置标#$02；向量表 $B8B5[$C1,x*2]→$29/$2A；$0448,x 非负→阈径 "
      + "Y=0；($0448,x&$7F)==2→$046A,x=#4∧$047A,x=#1∧JMP 尾 $B636；否则 Y=表 $B64D[$0448,x&$7F]→$B586 中段续"
      + "阈径：($04A5&7) vs ($29),Y——b225 勘：旧注两站『($29),X』寄存器误书，阈径与索引段皆 Y 变址间址——借位→"
      + "置标#$02、否则复位段置标#$1；$29=表 $B8EB[$0448,x&$7F]（非负=0）与 $B998[$C1,x*2]（55 批 TB998 划账）"
      + "16 位和→$2D/$2E；伙伴 Y=$0456,x，面向 $65,x&$80 异或 $63,y&$80 相等→$19=#$10、$0043,y&$7F==$18→#$30、"
      + "$004A,y 负→#$20/零→#$00；$C1,x∈[6,9)→$19>>1；$29:$2A=$2D:$2E＋$19（$047A,x≠1 再 +8）；$046A,x=($29),Y "
      + "索引 ($04A5&7)（同前勘）；JSR class_adjust_sub_b653；尾 $047C,x=(表 $B8F1[$C1,x*2]),$046A,x 索引 RTS。"
      + "fz：44 入全走阈径 42 复位段/2 置标#$02，尾 44 达。b225 勘。",
};
const class_adjust_sub_b653 = {
  name: "class_adjust_sub_b653",
  entryPhys: 0x13653,
  spans: [[0x13653, 0x13697]],
  doc: "行为类别修正子程(入口=已证 pair_measure_setup_b54a 体内 JSR $B653@log$B633——phys$13633=20 53 b6 "
      + "字确、属主 span 覆盖字确 fz 44 + bank7 $EC26 far 落点 $B65B 运行时旧证保留)：按 $C1,x 类条件性清零 "
      + "$046A,x——=$0C：仅 $046A,x==7∧$044C,x 非负→清零；=$02/$0A：$0422==3∧$035B,x≠0∧$046A,x==2→清零；"
      + "=$0F：$046A,x∈{3,4}∧$044C,x 非负→清零；其余类直接 RTS。体全合。b234 全符。",
};
const pair_advance_gate_b697 = {
  name: "pair_advance_gate_b697",
  entryPhys: 0x13697,
  spans: [[0x13697, 0x136ae]],
  doc: "配对推进门(入口=JSR 恰 1 站 $A686，已证 slot_classifier_a5ee 内，fz 279/lg 1095)：SEC ⟺ $4C,x "
      + "非负 ∧ $045A,x<4 ∧ $0458,x<$047C,x(距离<阈值)，其余径 CLC(fz 190/89 双侧有记)。$047C,x "
      + "正主=本批 pair_measure_setup_b54a 尾装载。b215 字节复确认全符（$136AD=RTS 确）。",
};
const pair_dist_gate_b6ae = {
  name: "pair_dist_gate_b6ae",
  entryPhys: 0x136ae,
  spans: [[0x136ae, 0x136cc]],
  doc: "配对到位门：$4C,x BMI→CLC@$B6CA；$045A,x≥4→BCS@$B6B7 落 $B6AC（邻员 pair_advance_gate_b697 体内 CLC RTS"
      + "尾，越出本 span）；LDA $0458,x SEC SBC $047C,x→$29——b224 勘：旧注『16 位减』不实，系单字节减：借位→"
      + "CLC、差≥$04→CLC、无借位且差<$04→SEC@$B6C8（到位=距离<$04）。入口：JSR 站=$A6BF@phys$126bf"
      + "∈slot_classifier_a5ee，目标=$B6AE 本员——b224 勘：旧注站/目标口径倒置。b224 勘。",
};
const pair_conflict_gate_b6cc = {
  name: "pair_conflict_gate_b6cc",
  entryPhys: 0x136cc,
  spans: [[0x136cc, 0x13716]],
  doc: "配对冲突门（入口=已证 slot_classifier_a5ee 内 JSR $A68B/$A6C7 恰 2 站，fz 91/lg 58）：$045E,x==0→SEC-RTS；"
      + "伙伴槽 y=x⊕1 与本槽 $046C bit7 四态路由→查伙伴对象 $004C,y&$C0==$C0 ∨ $0045,y&$7F==$19→SEC-RTS；"
      + "不中→Y=#$00/#$FF 后 CLC-RTS（Y 出参）——b225 勘：定侧系两槽 bit7 相异→#$FF、相同→#$00（(伙伴,本)"
      + "(1,1)/(0,0)→#$00、(1,0)/(0,1)→#$FF），旧注『($046C,x bit7 定侧)』单侧说不实。b225 勘。",
};
const engage_state_net_b716 = {
  name: "engage_state_net_b716",
  entryPhys: 0x13716,
  spans: [[0x13716, 0x13830]],
  doc: "交战状态网(入口=已证 behave_main_a994 首指令 JSR $A999 带块 fz 338/lg 1016 + 已证 "
      + "behave10 内 JSR $B1A6 33/24 + 56 批缝区已闭合调用者 engage_gate_probe_a85f JSR $A85F / pair_measure_behav_a886 $A8A3 + bank7 far 落点 "
      + "$B716/$B730/$B751 各 1×)——52 批 behave10 doc '未证门网 $B716⇒带内经 $B82F 返 C=0' "
      + "由此闭合(界内 CLC 尾 lg 748)：$4C,x 负 ∨ $C1,x∉{2,$0F}→CLC；$0460,x≠0：bit0 置→CLC，"
      + "负→JMP $B7F8，正→$B7D3($0373,x 负→$B7F0（复位 CLC 路，b201 目标勘）；阈 $19=#$2C/$6C,x&$7F==$0A→$047C,x；"
      + "$0458,x≥$19→SEC；否则 $4C,x|=1→$B825)；$0460,x==0：$C1,x==$0F ∨ ($0448,x 负∧==$84)→$19=#2（同汇 $B741，b201 勘）否则 $0448,x "
      + "负且≠$84 或非负→$19=表 $B830[$04A5&7]（无独立 CLC 支，b201 证伪旧注）；$1a=#$30($6C,x&$7F==$0A→$047C,x)；$0458,x<$1a→CLC；"
      + "$19≠2：$045A,x≥4→CLC 否则 $45,x=$19→$B7B1；$19==2：$045A,x 两支均写 $45,x=$19，<4→$B7B1、≥4→JSR 已证 "
      + "$B235→中段 $B79A($046C,x 负→(|&$7F|$02) PHA JSR 已证 $B241 PLA)→$0311,x=表 $B838[该值]；"
      + "$B7B1 共用尾：$046C,x 负→JSR 已证 $B23C JMP $B7BF，非负→JSR 已证 $B230 落穿 $B7BF（b201 方向勘）；$B7BF："
      + "$45,x==2→$0460,x=#$80 否则 #$40→SEC-RTS；$B7F8：$0373,x 负→$B825（复位 CLC）否则 $19=#$20（同样 $6C,x&7F==$0A→$047C,x）；"
      + "$0311,x bit4 置∧$045A,x<4→$B825；$0458,x≥$19→SEC-RTS 否则→$B825($0460,x=0 CLC)（b201 证伪旧注「$4C,x|=1」——属 $B7F0 段且恒 BNE 跳）",
};
const timer_pair_gate_b83c = {
  name: "timer_pair_gate_b83c",
  entryPhys: 0x1383c,
  spans: [[0x1383c, 0x138b5]],
  doc: "配对定时器门(入口=已证 timer_stage2_aa83 首指令 JSR $B83C——phys$12A83=20 3c b8 字确+xrefs 恰 1 站，"
      + "lg 148/fz 0)：$C1,x≠2→JMP $B8B3(CLC-RTS)；$0460,x==0→装载段：$45,x=表 $B830[$04A5&7](前 8 项 "
      + "0d×4/02×4，30 50 d0 b0 出 &7 窗)、$0311,x=($046C,x 负?#$C0:#$40)、$0460,x=($45,x==2?#$80:#$40)、"
      + "$0468,x=0→SEC；$0460,x≠0：bit0 置→CLC 否则 $B885：$0373,x 负→$B894，否则 $0468,x++<$16→SEC"
      + "(≥$16 落穿 $B894)；$B894 收尾：$0460,x 负→$45,x=#1——勘：非负腿漏记：$B899 $4c,x|=#$01 后 BNE→"
      + "$B8A5(ORA#1 保证非零，恒取 quirk)；共享收尾 $0466,x/$0460,x/$6C,x=0→BEQ 恒取→CLC。b234 勘。",
};
const prop_anchor_setup_bec7 = {
  name: "prop_anchor_setup_bec7",
  entryPhys: 0x13ec7,
  spans: [[0x13ec7, 0x13fb5]],
  doc: "prop 挂点装载(入口=bank4 首向量 log$8006=phys$10006 JMP $BEC7(4c c7 be 字确；bank4 头三向量"  
      + "$8000/$8003/$8006)；静态调用点=已证 far_wrap_bank4_8006_x($FC61 内 JSR $8006@$FC6E)唯一——全 PRG"  
      + "JSR $8006 另站 $FC9B∈far_wrap_bank2_8006 指 bank2 跳板非本员，唯一性复核合；bank6 log$9384，"  
      + "宿主未证=bank6 $92F7-$98E3 热榜冷区)：压 YX/$2B/$2C；Y=0 起逐查 $003C 状态表槽 0/1——勘："  
      + "旧注『[$3C,Y]、[$3C,Y+1] 皆负=活跃、首查即负径 $0391/$0392→通用』判向倒置：实单负=该槽活跃"  
      + "候选，两槽皆非负才→通用后备($0391/$0392→$94,X/$035B,X、$9D,X=0)；活跃槽命中类"  
      + "$0361,Y&$7F∈{1,6,7}→跳过：Y==0→续查槽 1、Y==1→通用后备(『续扫』仅 Y==0 成立)；活跃径"  
      + "$0092/$009B/$0359,Y→$94,X/$9D,X/$035B,X。$2B=#$10(x==0)/否则 #$28；三向锚段：$D1==0∧$D0<$40→"  
      + "正向；$0422==0∧$035B,X==0→($D1==2?($D0<$A0→反向:记录表段):反向)——勘：旧注『$D1==2∧$D0<$A0?"  
      + "反向:正向』目的地错：$D1==2∧$D0≥$A0→记录表段、$D1≠2→反向；否则(记录表段)$29:$2A=表"  
      + "$BFB5[$0422*2](读点 $BF48/$BF4D)索引($035B,X*2)16 位→$2D/$2E——勘：旧注『负→正向』错：负→"  
      + "$BF73 段(x≠0→反向、x==0→正向)；非负→16 位 $2D:$2E−$D0/$D1($2F:$30 暂存) ≥→正向、<→反向。"  
      + "$BF73 段=两反向腿共享的 x==0 正向覆写(旧注漏，实化)。正向 $79,X=$D0+$2B∧$82,X=$D1+$1+进位；"  
      + "反向 $79,X=$D0−$2B∧$82,X=$D1(−借位)。尾 txa+2→JSR 已证 script_fetch_85d3→$29/$2A→"  
      + "$AF,X/$B8,X∧$6A,X=1，出栈 YX/$2B/$2C RTS。带观测 39 带 span 和 28080(b147_bot_L02b 1832/"  
      + "l12x 1658 在列)；历史 predprobe fz-lg 注(入口 4×、$BF1b 分叉 x==0 1/x≠0 3)保留原口径。"  
      + "体逐字节合(除勘点)。b262 勘。",
};
const pair_class_tail_a7a7 = {
  name: "pair_class_tail_a7a7",
  entryPhys: 0x127a7,
  spans: [[0x127a7, 0x1283e]],
  doc: "配对关系分类尾(入口=已证 pair_flag_sink_a797 尾 $A7A4 bpl 字确(10 01 目标 $A7A7)；"  
      + "66 带 0 观测=带内冷，同款 pair_relay 中继链先例：静态边+全 SPEC 解码)：测距 $0458,x"  
      + "三档(<$1C 主径/$1C..$3F 伙伴态径/≥$40 码#0)——主径 ldy $0456,x：$0043,Y&$7F==$19→码#2、"  
      + "$004A,Y&$C0==$C0→#2、勘：$045A,x≥4(bcs)→#2、<$4→#3——旧注『==4→#2、>4 落伙伴态径』错"  
      + "(bcs 直入 #2 含 >4，无第三路)；伙伴态径(Y=X⊕1)：$006C,Y&$7F==1∨$045E,x==0→距离细分段；"  
      + "$046C,x/$046C,Y 符号路由——勘：异号→#1、同号→入距离细分段($A7F5)——旧注『→#1/#2』错"  
      + "(#2 仅主径产)；距离细分：$0458,x<$30→勘：$045A,x≥#$10(bcs)→#6、<$10→$047E,x=#0∧码#5"  
      + "(BEQ 恒取)——旧注方向倒置；≥$30→再查 $0043/$004A 伙伴型($19∨$C0→$047E,x=#0+#5，否则#4)。"  
      + "尾 $6C,X=码(#0..#6) RTS(各码腿 BNE 恒取)。体逐字节合(除勘点)。b262 勘。",
};
const behav_jmpi_dispatch_a83e = {
  name: "behav_jmpi_dispatch_a83e",
  entryPhys: 0x1283e,
  spans: [[0x1283e, 0x12851]],
  doc: "行为向量派发(入口=已证 gate11_ladder_dispatch_a92f $A935 尾 JMP $A83E，其 '$A83E 未证透明'注记由此"
      + "闭合；带内冷)：Y=($6C,x&$7F)<<1 查 7 项跳表 $A851→JMPI ($29/$2A)。向量 $A85F/$A868/$A8E0/$A886/"
      + "$A886(重复)/$AFEF(bank4 $B000 窗未证区注记)/$A8FB。 "
      + "体逐字节合、跳表槽位/BMI 汇点复核字确。b252 全符。",
};
const engage_gate_probe_a85f = {
  name: "engage_gate_probe_a85f",
  entryPhys: 0x1285f,
  spans: [[0x1285f, 0x12868]],
  doc: "接战门探针(TB851 vec0；带内冷)：JSR 已证 engage_state_net_b716(批54'未证缝区 JSR $A85F'由此闭合)——"
      + "SEC→直接 RTS；CLC→JSR 已证 flip_toggle_b21a($B223) RTS。 "
      + "体逐字节合、跳表槽位/BMI 汇点复核字确。b252 全符。",
};
const state80_pair_net_a868 = {
  name: "state80_pair_net_a868",
  entryPhys: 0x12868,
  spans: [[0x12868, 0x12886]],
  doc: "bit7 置位+翻转网装载(TB851 表 idx1——勘：旧注 vec1/3/4 误，idx3/4 重复槽为 $A886，vec 序见 "
      + "behav_jmpi_dispatch_a83e 注记·本批字确)：$6C,x 负→BMI@$A883 转 JMP state_clear_a926；否则 |=#$80；"
      + "$046C,x 正(BPL@$A873 取)→JSR $B230，负(落穿)→JSR 已证 flip_setter_net_b23c($B23C)+JMP 共享尾 $A87E"
      + "(勘：旧注两站支向倒置——支向倒置 pattern 第三例)。尾 $45,X=#$0C RTS。体逐字节合。b252 勘。"
};
const pair_measure_behav_a886 = {
  name: "pair_measure_behav_a886",
  entryPhys: 0x12886,
  spans: [[0x12886, 0x128e0]],
  doc: "配对测距行为装载(TB851 表 idx3/4 重复槽——勘：旧注 vec2 误，vec2=$A8E0；带内冷)：$6C,x 负→续段 $A8A7；"
      + "|=#$80；LDY#0，$6C,x&$7F==$3 则跳 INY(勘：Y=($6C,x&$7F!=3)，旧注极性反)；JSR 已证 pair_measure_setup_b54a"
      + "(批54『未证缝区 JSR $A897』由此闭合)+JSR 已证 behav_typestream_load_b126；$45,X==$4A→JSR 已证 "
      + "engage_state_net_b716($A8A3 站点) RTS。续段 $A8A7：$45,X&$7F==0→$6C,x=0 RTS；==$02→$0373,x 负→JSR "
      + "flip_toggle_b21a($B223)+$0460,x=0、$0458,x<$1C→$45,X=#$4A；==$4A→$0373,x 负∨$0458,x>=$28→JSR $B223+"
      + "$0460,x=0；RTS。余段逐字节合。b252 勘。"
};
const state80_pair_net_alt_a8e0 = {
  name: "state80_pair_net_alt_a8e0",
  entryPhys: 0x128e0,
  spans: [[0x128e0, 0x128fb]],
  doc: "bit7 置位+翻转网装载变体(TB851 表 idx2——勘：旧注 vec3 与 a83e vec 序冲突，idx3/4 实为 $A886；带内冷)："
      + "$6C,x 负→BMI@$A8E2 直达 state_clear_a926(勘：非 JMP 二跳，state_clear 入口注记 bmi 汇方确)；|=#$80；"
      + "$046C,x 正→JSR 同网($B254)、负→JSR 已证 flip_setter_net_b23c($B248)；尾 $45,X=#$0B RTS。体逐字节合。b252 勘。"
};
const class_gate_set45_a8fb = {
  name: "class_gate_set45_a8fb",
  entryPhys: 0x128fb,
  spans: [[0x128fb, 0x12926]],
  doc: "bit7 置位+朝向/型号装载(TB851 vec6；带内冷)：$6C,x 负→BMI@$A8FD 直达 state_clear_a926(勘：非 JMP 二跳)；"
      + "|=#$80；$046C,x&1→$0311,X=#$80 否则 #0；$045A,x<#$18→$45,X=#7 否则 #8(尾 LDA#$08 后 BNE 恒取共 STA 点)；"
      + "RTS。余体逐字节合。b252 勘。"
};
const state_clear_a926 = {
  name: "state_clear_a926",
  entryPhys: 0x12926,
  spans: [[0x12926, 0x1292f]],
  doc: "行为态清除尾(入口=state80_pair_net_a868/$A883、state80_pair_net_alt_a8e0/$A8E2、"
      + "class_gate_set45_a8fb/$A8FD 三处 bmi 汇；带内冷)：$4C,x 负→RTS；否则 $6C,x=#0 RTS。 "
      + "体逐字节合、跳表槽位/BMI 汇点复核字确。b252 全符。",
};

// —— 第六十六批（2026-12-03）：bank6 log$92F7-$98E3(phys$192f7-0x198e4)
// 槽流装载/关卡推进/玩家初始化/抓取服务带 21 例程。带内互调闭环；
// 入口三档：①tape_long/tape_fuzz_long(2 万帧) predprobe 窄窗实测 544 转移
// （$948F 4558/4816×、$945F 94+4×、$92F7 4+2×、$955A/$956F/$95AD/$9588/$9658/$9450 各 1×）；
// ②已证结构静态站点（far_dispatch_8825 边界 $8849、far 表 $884D idx4=83 96、
//   带内 JSR 环）；③模式门控冷支（$94A7/$94FE 链、$9683 岛）沿 b62/b63 证据式。
// 勘正：$948F 首守卫 lda$34/and#$10/bne $94A7（原交接漏译——disph 按 da65 边界
// 把 $9493 划入表字节）；TBL-94E4=3B 非 6B（$94E7=inc $0422 是 beq/bne 目标代码）；
// $95AD=ldy #$02 代码非表尾（TBL-959E 止 $95AC）。——
const slot_stream_spawn_92f7 = {
  name: "slot_stream_spawn_92f7",
  entryPhys: 0x192f7,
  spans: [[0x192f7, 0x19400]],
  doc: "槽流装载：$3e,x=#$81/$45,x/$036b,x/$0466,x/$044c,x/$0448,x/$4c,x 清写，$9430[$c1,x]→$0490，$006c,x=0；$1a 位流逐位消费 ($2B),Y 流（b207 寻址复核）：bit3→$0448,x 指针+jsr $9400 门{bcs→$00bf,y=$0448,x、$851c[y]|#$80→$0448,x、$003c,y=#$82/$004a,y=#$20/$0043,y=#$7f、$044c,x=y|$80；否则 jsr $9400 CC→$0448,x=0}，bit2→$45,x=流字节(==#$07→$0311,x=#$80)，bit1→sty $0426+jsr $fc61→$93B4，bit0→9B 坐标流 $035b/$79/$82/$94/$9d/$af/$b8/$006a,x；$0420,x 速度装载($0435=0:/2 进位回加/=2:>1 时 +$80|+$1e|+$06 钳位 $ff)，sty $0426 RTS。入口=JSR@phys$18fb8/$18b1e 实测 4×/2×+$18a46 静态站(未证宿主注记)；中段 $9340/$936A/$936B/$937D/$938A/$93B4/$93FB 带内分支，$9387=jsr $fc61 返回实测。",
};
const zp4042_neg_scan_9400 = {
  name: "zp4042_neg_scan_9400",
  entryPhys: 0x19400,
  spans: [[0x19400, 0x19410]],
  doc: "Y=#$04..#$06 扫 $003C,Y：任一负(BPL 不取)→SEC(CS) RTS@$940F；全非负→CLC RTS@$940E。"
      + "入口=已批 slot_stream_spawn_92f7 span 内 JSR $9400@phys$19335 唯一静态站(前令 PLA=48 字确，"
      + "20 00 94 字确；该带未走 bit3 支=门控，0 观测)。体逐字节合。b248 全符。"
};
const zp3e42_clear_9450 = {
  name: "zp3e42_clear_9450",
  entryPhys: 0x19450,
  spans: [[0x19450, 0x1945f]],
  doc: "A=#$00：$3E/$3F/$40/$41/$42=0(二次 LDA#$00 冗余属实) RTS@$945E。入口=静态 JSR 恰 2 站 "
      + "$19086(cmd_stage_reset_9086，b244 已具名)/$19161(未证宿主注记)；(19086)->(19450) RTS 回 $9089。"
      + "体逐字节合。b246 全符。",
};
const player_offset_tbl_add_945f = {
  name: "player_offset_tbl_add_945f",
  entryPhys: 0x1945f,
  spans: [[0x1945f, 0x19487]],
  doc: "Y=2·$0427：($d0..$d3)+TBL-9487 对→$7d/$86/$b3/$bc，$98/$a1=0 RTS。入口=(188be)->(1945f) 94×/(188a5)->4× "
      + "实测+far 跳表中段入口 (1ec26@)->(19462/19464/1947c)(27 批 JMPI 语义，far RTS 经已证 $8849 边界)。"
      + "b232 补字确：TBL-9487@phys$19487 首四对 80c0/8040/2077/e077 字确；xrefs JSR 恰 2 站 $88BE/$88A5 "
      + "与实测站点合。体逐字节合。b232 全符。",
};
const stage_flag_guard_948f = {
  name: "stage_flag_guard_948f",
  entryPhys: 0x1948f,
  spans: [[0x1948f, 0x194a7]],
  doc: "关卡标志守卫：lda$34/and#$10 bne→$94A7(冷支，4558× 实测恒不取)；and#$05 beq→rts_lander_94fd(4558× 热)；否则 $34|=#$10、$063f=#$01 RTS。入口=已证 far_dispatch_8825 边界 JSR@$8849 唯一静态站(tape_long 4558×/fuzz_long 4816×+(1ec26@)far 边)。勘正：入口与首守卫按 raw 字节重解($9493 bne 系真码，disph 沿 da65 边界误落表区)。",
};
const stage_advance_94a7 = {
  name: "stage_advance_94a7",
  entryPhys: 0x194a7,
  spans: [[0x194a7, 0x194e4], [0x194e7, 0x194fd]],
  doc: "关卡推进处理：$063f 正→$94FD；$f1=0 候 $f1>=3 帧；$34 bit0→$94CE 支($0422 vs TBL-94E4[$0435] 等→$35|=#$04 RTS，不等→inc $0422 共用尾)；bit0 清：bit4 清→$94FD，bit4 置→$0422←TBL-959E[$0422] jmp $94EA；共用尾 $34&=#$ee，$0422<$0F→$94FE，否则 $35|=#$01 落 rts_lander_94fd。中段 $94CE/$94E7(beq/bne 双站)。入口=已证 stage_flag_guard_948f span 内 $9493 BNE 冷支(模式门控五带 0 转移，b63 irq 模式服务同款证据式)；全 PRG 无 JSR/JMP 调用点(xrefs 实测)。",
};
const rts_lander_94fd = {
  name: "rts_lander_94fd",
  entryPhys: 0x194fd,
  spans: [[0x194fd, 0x194fe]],
  doc: "单 RTS 落点：stage_flag_guard_948f beq@$9499(4558× 热，far RTS 链尾)+stage_advance_94a7 beq/bpl+$94FB 落穿 公共尾。",
};
const stage_init_chain_94fe = {
  name: "stage_init_chain_94fe",
  entryPhys: 0x194fe,
  spans: [[0x194fe, 0x1954b]],
  doc: "关卡初始化链：jsr $fc20 #0/$feb8/sei/$fce3/$d875/$d828/$fab0/$8800/$d9f3/$d96d/$c020，$0491/$0492←$048f/$0490，jsr $e214，$00f0/$00ea/$00f1=0，jsr $eeca，jsr $fc20 TBL-954B[$0422]，$063f=0 RTS。入口=stage_advance_94a7 span 内 $94F5 BCC($0422<$0F) 冷链(双级门控五带 0 转移)。本 span 即 b60/b62/b64『未证宿主 $19539/$19507/$1950a/$1950d』注记正主，注记自此销掉；带内 jsr $8800 宿主未证透明注记。",
};
const stage_param_ptr_calc_955a = {
  name: "stage_param_ptr_calc_955a",
  entryPhys: 0x1955a,
  spans: [[0x1955a, 0x1956f]],
  doc: "$29:$2A=#$A453+4·$0422(ASL×2+ADC#$53/ADC#$A4 16 位) RTS@$956E。入口=JSR@phys$18803(init_svc_8800 "
      + "迷你派发器，b246 已具名)恰 1 站，(1ee7e@)->(18800) 带实测。L9560 3 块 4 条(R* 已划)系本体误析"
      + "字节，登记不重复划账。体逐字节合。b246 全符。",
};
const stage_param_snapshot_956f = {
  name: "stage_param_snapshot_956f",
  entryPhys: 0x1956f,
  spans: [[0x1956f, 0x19588]],
  doc: "($29) 双字节→$2b:$2c，Y=3..0 ($2b),Y→$00d0,Y/$00d4,Y 双 4B 拷贝(DEY BPL 回环) RTS@$19587。"
      + "入口=JSR@phys$18806($8800 派发器) 实测 1×(xrefs 恰 1 站)。体逐字节合。b244 全符。",
};
const dead_slot_mark_9588 = {
  name: "dead_slot_mark_9588",
  entryPhys: 0x19588,
  spans: [[0x19588, 0x1959b]],
  doc: "X=1→0 两轮：$3c,X 负(BPL 跳过)→$041e,X=TBL-959B[$0435]；DEX BPL 回环；RTS@$959A。"
      + "入口=player_spawn_init_95ad 带内 JSR $9614(xrefs 恰 1 站，tape_long 实测 (19614)->(19588)、"
      + "RTS 回 $9617)。体逐字节合(bank6 窗 phys$19588)。b246 全符。",
};
const player_spawn_init_95ad = {
  name: "player_spawn_init_95ad",
  entryPhys: 0x195ad,
  spans: [[0x195ad, 0x19658]],
  doc: "玩家大初始化：ldy #$02；$2b:$2c←($29),Y 高低一对（b207 寻址复核）；$34&=#$f7；清 $bf/$43/$44/$36/$37/$044a/$044b/$0446/$0447/$3c/$3d/$f3/$f4/$0369/$036a/$0359/$035a/$0390/$065f；$c0=1、$03cc/$03cd=#$ff、$4a/$4b=#$08；$0432/$0433 非零→$3c/$3d=#$80；jsr $9588；Y=0 ($2B),Y 流装载 $77/$80..$81/$92/$ad..$ae/$b6..$b7/$78/$93/$63..$64；$9b/$9c=0；($3c&$3d) bmi→RTS，否则 jsr $9658。入口=JSR@phys$18809($8800 派发器) 实测 1×((18809)->(195ad))，RTS 回 $1880c；尾 $9652 bmi 跳过 jsr(long 实测 9652->9657)/取(fuzz 实测 9654->9658)双向证据。",
};
const pair_midpoint_merge_9658 = {
  name: "pair_midpoint_merge_9658",
  entryPhys: 0x19658,
  spans: [[0x19658, 0x19683]],
  doc: "玩家对合并中点：X=($3c,X 非负?1:0)(BMI 跳 $9660) 定目标槽；$77+$78→$77,X、$80+$81→$80,X 后 "
      + "16 位 LSR $80,X/ROR $77,X 折半；$92+$93→$92,X、$9b+$9c→$9b,X 后 LSR $9b/ROR $92 折半 "
      + "RTS@$9682(两对折半均为高位先 LSR)。中段 $9660=bmi $965c 目标。入口=player_spawn_init_95ad "
      + "带内 JSR $9654(fuzz_long 实测 (19654)->(19658)，(19682)->(19657) 回)。体逐字节合。b245 全符。",
};
const grab_pair_service_9683 = {
  name: "grab_pair_service_9683",
  entryPhys: 0x19683,
  spans: [[0x19683, 0x1974a]],
  doc: "双人抓取服务：X=2·$0428→TBL-9859 对→$2b:$2c；jsr pair_mode_select_98b6：=2→$36/$37|=#$10，"
      + "(36&37)&8→$9744（$0480 非负→$973D：inc $0423+jsr $8f18；负→RTS）；(36|37)&8→$96F4 单人支"
      + "（$36,x&3==1 ∧ $0480 非负→$36,x&fc|2+$43,x=#$7f，负→RTS；==2→X 翻转 jsr $97eb BCC→$9743 RTS、"
      + "BCS 过→$43,x=#$7f+$36/$37|=#3+($2b),0 负→jsr $974a、非负→$973D——勘：旧注『($2b),9』一字之误，"
      + "实 LDY #$00 间址；<2→$9743 RTS）；else X 扫 0..1{bpl 免跳、jsr $97eb→bcs jsr $9770}→RTS；=1→"
      + "X=$3c 定号，$36,x&8 置→$96B7；jsr $97eb BCC→$96C2 RTS、BCS→$36,x&=#$fc→$96B7 jsr $9770，$9770 "
      + "BCS→inc $0423+jsr $8f18——勘：旧注『CC→$96B7，否则 &=#$fc+inc+jsr』次序搅混，CC 实为 RTS 退出口，"
      + "INC/JSR $8f18 唯 $9770 BCS 腿；=0→RTS。中段 $969E/$96C3/$96E5/$96EA/$96F0/$96F4/$96FE/$9717/"
      + "$9718/$973D/$9743/$9744。入口=已证 far_dispatch_8825 跳表 $884D idx4（表对 83 96@phys$18855 bank6 "
      + "视图，b226 字节复确）静态表站点；五带 0 转移=$0424=4 模式门控（b63 irq 同款）；全 PRG 无 JSR/JMP "
      + "直调（xrefs 实测）。带内 jsr $98b6/$97eb/$9770/$974a（本批闭环）+jsr $8f18（未证透明注记）。b226 勘。",
};
const grab_target_set_974a = {
  name: "grab_target_set_974a",
  entryPhys: 0x1974a,
  spans: [[0x1974a, 0x19759]],
  doc: "$0480=(($2b),9|$80)、$0481=#$03 RTS。入口=带内 jsr $9739(grab_pair_service span)/jsr $97cb(grab_attempt span) 静态站(模式门控 0 观测)。 "
      + "体逐字节合、入口静态站复核字确。b253 全符。",
};
const slot_param_ptr_load_9759 = {
  name: "slot_param_ptr_load_9759",
  entryPhys: 0x19759,
  spans: [[0x19759, 0x19770]],
  doc: "Y=A·2(ASL·TAY——旧注 Y=2A 笔误)→$2b:$2c=TBL-9859,Y 对；$3c,X 非负→CLC RTS；负→JSR box_contains_97eb，"
      + "BCS(过验)→携进直 RTS——勘：旧注『bcs→CC 回』矛盾，CS 回方确；未过落穿 CLC RTS。入口=静态站 "
      + "JSR@phys$18d45 恰 1 站($8ED3-$9085 脚本链，未证宿主注记)；五带 0 转移。体逐字节合。b253 勘。"
};
const grab_attempt_9770 = {
  name: "grab_attempt_9770",
  entryPhys: 0x19770,
  spans: [[0x19770, 0x197eb]],
  doc: "抓取尝试：($2b),0 正→$97DF 弃支($36,x|=#$03、$43,x=#$7f、SEC)；负按 $36,x&3：0→jsr $fc20 #$3e"  
      + "+$0480=(($2b),9|$80)+$0481=#$80+$36,x|=1 CLC；1→$0480 负→CLC，否则 jsr $fc20 #$3e+$0480="  
      + "(($2b),9|$80)+$0481=#$03+$36,x&=#$fc|2+$43,x=#$7f CLC；2→$36,x&$10 清→$97DA($0480 负→CLC)，"  
      + "否则 jsr grab_target_set_974a+$36/$37&=#$ef(零页非索引双槽形制 quirk)落穿 $97DA；"  
      + "3→$97DF 弃支(旧注未明列此腿，实化)；$97DF SEC RTS。中段 $9797/$97C1/$97DA/$97DF。"  
      + "入口=grab_pair_service_9683 带内 jsr $96b7/$96f0 静态站(20 70 97 两站字确、全 PRG 扫恰 2 站；"  
      + "66 带 0 观测)。体逐字节合。b262 全符。",
};
const box_contains_97eb = {
  name: "box_contains_97eb",
  entryPhys: 0x197eb,
  spans: [[0x197eb, 0x19845]],
  doc: "判定盒：($2b),7==$ad,x 且 ($2b),8==$b6,x 双验；$77:$80 对 ($2b),1..4 双向夹逼、$92,x 对 ($2b),5..6 单字节 "
      + "夹逼，各腿失败→$9825 jsr $9849 CC RTS；全过→$9829：$36,x&8 置→$9841 jsr $9851；清→$982F："
      + "($2b),0&3==3→$9841；≠3→$e2,x&表 $9845,Y（Y=该低2位，表字确）≠0→$9841、==0→$9825。中段 "
      + "$9825/$9829/$982F。入口=带内 jsr $96ac/$96e5/$9720∈grab_pair_service_9683＋jsr $9769∈"
      + "slot_param_ptr_load，xrefs 恰 4 站字确。体逐字节合。b231 全符。",
};
const hit_flag_clear_cc_9849 = {
  name: "hit_flag_clear_cc_9849",
  entryPhys: 0x19849,
  spans: [[0x19849, 0x19851]],
  doc: "$36,x &= #$f7 CLC RTS。入口=box_contains_97eb 带内 jsr $9825（xrefs JSR 恰 1 站）——勘：旧注『唯一静态站』"
      + "失准，另有分支 BPL@$988F 入站（分支扫描实证；$988F 区未具名 span，属主待归）。b232 勘。",
};
const hit_flag_set_cs_9851 = {
  name: "hit_flag_set_cs_9851",
  entryPhys: 0x19851,
  spans: [[0x19851, 0x19859]],
  doc: "$36,x |= #$08 SEC RTS。入口=box_contains_97eb 带内 jsr $9841 唯一静态站。 "
      + "体逐字节合、入口静态站复核字确。b253 全符。",
};
const pair_mode_select_98b6 = {
  name: "pair_mode_select_98b6",
  entryPhys: 0x198b6,
  spans: [[0x198b6, 0x198e4]],
  doc: "双人模式选择：($3c&$3d) 负→BMI@$98BC→$98E1 A=#$02；($3c|$3d) 负 ∨ ($0432|$0433)≠0→X=($3c 负?1:0)，"
      + "$0432,x≠0→$98E1 A=#$02，否则 TXA EOR#$01 TAX A=#$01 RTS；否则 A=#$00 RTS。尾 $98E1 lda #$02 段="
      + "BMI@$98BC 与 BNE@$98D8 共腿；$98E4 已证 pad_select_service_98e4 span 起点 exclusive 无重叠。体逐字节"
      + "合（b227 复确）。入口=grab_pair_service_9683 带内 JSR@phys$19692 唯一静态站（xrefs 恰 1）。b227 全符。",
};

// —— 第一百零二批（2026-12-05）：bank14 $D000 固定窗 敌生成/运动模式引擎 ——
// 收获区=play1 真玩法带刷新的 execun（static_reach 六 hist：敌生成扫掠→候选裁剪→
// 模式派发→运动臂 全链路）。$D6D0+ 已证(b62)；$D039/$D0A0/$D0B7 已证勿涉。
// 记录约定：($2B/$2C)=生成记录流游标；($2D/$2E)=12B 运动记录指针，字段 rec[n]=（$2D,X）,n——域族注记（运动臂族 span 实核为 zp,X 变址间址；倒扫本体不经此指针）；
// 锚点 A=($1D,$1E)、B=($1F,$20)、对 T=($21,$22)、U=($23,$24)。

const enemy_spawn_sweep_d140 = {
  name: "enemy_spawn_sweep_d140",
  entryPhys: 0x1d142,
  spans: [[0x1d140, 0x1d1d9]],
  doc: "敌生成槽倒扫：X=7..0；$3C,X bit7 占用→跳；$0432,X=0→跳；$03CC,X++，<$15→跳；" +
       "JSR spawn_pair_gate_d1d9 C=1 → 压 X JSR spawn_origin_prep_d1ff，$09 负→失败跳；" +
       "成功：$0359,Y=A、$0A..$0F 写 $77/$80/$92/$9B/$AD/$B6,X、$3C,X=#$80 占槽、$4A,X=#$08、" +
       "$43,X=#$25、$041E,Y=#$7F、$C7,X=#$7F、$03CE,X=A、$044A/$0446,X=0；再按 Y=$0422 查 " +
       "TBL-D5AD 伴表 $D5BC,Y→+$09→$D5CB,Y 项非零 → $77/$80,X=#$F4/$00 拉回屏幕边。回跳 $D144。" +
       "入口 $D142（$D140 ldx#$01 随 span；无静态 JSR 标签，play1 带执行实证，b97 先例）。execun(play1)。",
};
const spawn_pair_gate_d1d9 = {
  name: "spawn_pair_gate_d1d9",
  entryPhys: 0x1d1d9,
  spans: [[0x1d1d9, 0x1d1ff]],
  doc: "双槽 bit7 生成门：($3C xor $3D) bit7 非双置→CLC；双玩家占用→X=($3C 负?0:1)，" +
       "($43,X and $7F)∈[3,6)→SEC 否则 CLC；弹栈复原 X RTS。入口=同批 $D165 JSR 站。execun(play1)。",
};
const spawn_origin_prep_d1ff = {
  name: "spawn_origin_prep_d1ff",
  entryPhys: 0x1d1ff,
  spans: [[0x1d1ff, 0x1d2a7]],
  doc: "生成候选原点准备：$04..$14 铺 #$FF；$10/$11=$D0/$D1+#$80、$12/$13=$D2/$D3+#$74 " +
       "（视口中心平移）；$1A=TBL-D5AD 计数表 $D5AD,Y($0422) 项、$19=0；$BFFF 压栈 + JSR 已证 " +
       "banking far 桥 $FF2D 换 bank，读指针表 $8B21/$8B22,Y×2→$29/$2A 记录组；组环：Y=$0422+" +
       "$D5BC,Y+$19 查 $D5CB,Y 负→跳组；($29),4 and $7F∈{0,3,8}→前 4 字节→$2B/$2C/$1B/$1C、" +
       "$1F/$20=0、JSR spawn_record_clip_d2a7；$29+=5、$19++/$1A-- 非零续环；PLA 回 bank JSR $FF2D，" +
       "A=$09 asl 出 C RTS。入口=同批 $D16C JSR 站。execun(play1)。",
};
const spawn_record_clip_d2a7 = {
  name: "spawn_record_clip_d2a7",
  entryPhys: 0x1d2a7,
  spans: [[0x1d2a7, 0x1d420]],
  doc: "生成记录流裁剪否决引擎：记录 4 字节头 ($2B),0..3→$1F/$20/$2D/$2E（旧 $1F/$20 压栈），" +
       "($2D)=12B 运动记录，JSR motion_dispatch_d420 跑模式臂；回后 $1B/$1C 累进 $21/$22 与 $23/$24 " +
       "成盒；视口 $D0..$D3 四边相交裁剪（$1D/$1E 下界、$21/$22 上界对 $D2/$D3，出界→尾 $D403），" +
       "交叠中点 ($1D+$25)>>1→$1D/$1E、($21+$23)>>1→$21/$22；|视口中心−midX|=$25/$26 阈 #$60、" +
       "|midY−$12/$13|=$27/$28 阈 #$40，超→拒；JSR dist_sq_pair_d679（$25²+$27²）与 $04/$05 半径²" +
       "比较，超→拒；全过→$09=$19、$0A..$0F←midX/midY/$21/$22/$1B/$1C、$04..$07←$25..$28；" +
       "尾 $D403：弹栈 $1F/$20，($2B),1 bit7→RTS 流终，否则 $2B+=4 jmp 回环。" +
       "入口=同批 $D289 JSR 站 + 尾 $D41D jmp 双站。execun(play1)。",
};
const motion_dispatch_d420 = {
  name: "motion_dispatch_d420",
  entryPhys: 0x1d420,
  spans: [[0x1d420, 0x1d446]],
  doc: "运动模式派发：($2D),0 pattern 负→RTS（模式流终）；flag=($2D),6（负→0，取 bit0）；" +
       "idx=(pattern<<2|flag)<<1 查 TBL-D446 16 词表→$2F/$30，jmpi ($002F) 入运动臂。" +
       "入口=spawn_record_clip_d2a7 带内 $D2C6 JSR + motion_next_d59d 尾 $D5AA jmp 双站。execun(play1)。",
};
const motion_arm_copy_d466 = {
  name: "motion_arm_copy_d466", entryPhys: 0x1d466, spans: [[0x1d466, 0x1d47f]],
  doc: "臂1：T=rec1/2；U=rec7/8；jmp motion_next_d59d。入口=TBL-D446 跳表站。execun(play1)。",
};
const motion_arm_abs_off_d47f = {
  name: "motion_arm_abs_off_d47f", entryPhys: 0x1d47f, spans: [[0x1d47f, 0x1d4ac]],
  doc: "臂2：T=rec1/2；U=A+rec7/8；B=T−rec7/8；jmp $d59d。入口=TBL-D446 跳表站。execun(play1)。",
};
const motion_arm_diff_d4ac = {
  name: "motion_arm_diff_d4ac", entryPhys: 0x1d4ac, spans: [[0x1d4ac, 0x1d4d9]],
  doc: "臂3：T=$21:$22=($2d),1/2；U=$23:$24=($2d),7/8−$1F:$20（16 位借位减）；A=$1D:$1E=($2d),7/8−T（16 位减）；"
      + "JMP $D59D 共享尾。体逐字节合；入口=TBL-D446 跳表项2（项2=ac d4，b224/b226 表闭合复确）。execun(play1)。"
      + "b228 全符。",
};
const motion_arm_set_anchor_d4d9 = {
  name: "motion_arm_set_anchor_d4d9", entryPhys: 0x1d4d9, spans: [[0x1d4d9, 0x1d4e7]],
  doc: "臂4（TBL-D446 向量 d9 d4@phys$1D44C，臂号=distinct 目标首现序，台账 arm3/7/8 一致）：Y=#$07，($2d),7/8→"
      + "$1d:$1e（锚点对）；jmp 共享尾 $d59d。入口=TBL-D446 跳表站。execun(play1)。逐字节合。b233 全符。",
};
const motion_arm_vel_sub_d4e7 = {
  name: "motion_arm_vel_sub_d4e7", entryPhys: 0x1d4e7, spans: [[0x1d4e7, 0x1d515]],
  doc: "臂5：T=$21:$22=B($1F:$20)+rec1/2（($2d),1/2 16 位加）；U=$23:$24=rec7/8；A=$1D:$1E=U−rec1/2（16 位减）；"
      + "JMP $d59d 已证共享尾。入口=TBL-D446 跳表项4——b224 新证：$1D442=6C 2F 00 即 JMP($002F) 真间接跳表，"
      + "表项 phys$1D446 起 66d4/7fd4/acd4/d9d4/e7d4→$D466/$D47F/$D4AC/$D4D9/$D4E7。execun(play1)。b224 全符。",
};
const motion_arm_two_offsets_d515 = {
  name: "motion_arm_two_offsets_d515", entryPhys: 0x1d515, spans: [[0x1d515, 0x1d538]],
  doc: "臂6：U=A+rec1/2；T=B+rec7/8；jmp $d59d。入口=TBL-D446 跳表站。execun(play1)。 "
      + "体逐字节合、入口/派发界入复核字确。b251 全符。",
};
const motion_arm_sub_d538 = {
  name: "motion_arm_sub_d538", entryPhys: 0x1d538, spans: [[0x1d538, 0x1d555]],
  doc: "臂7：T=$21:$22=rec1/2−A（$1D:$1E 16 位减）；U=rec7（$1D54A/$1D54E 同字节双写 $23、$24 留旧值——quirk 照录）；"
      + "jmp $d59d 已证共享尾。入口=TBL-D446 跳表项6（项6=38 d5→$D538，b225/b226 表闭合复确）。execun(play1)。"
      + "b226 全符。",
};
const motion_arm_swap_diff_d555 = {
  name: "motion_arm_swap_diff_d555", entryPhys: 0x1d555, spans: [[0x1d555, 0x1d578]],
  doc: "臂8：U=$23:$24=rec1/2−B($1F:$20 16 位借位减)；T=$21:$22=rec7/8−A($1D:$1E 16 位减)；JMP $D59D 共享尾。"
      + "体逐字节合。入口=TBL-D446 跳表项7（项7=55 d5，b224/b226/b228 表闭合复确）。execun(play1)。b229 全符。",
};
const motion_arm_set_b_rts_d578 = {
  name: "motion_arm_set_b_rts_d578", entryPhys: 0x1d578, spans: [[0x1d578, 0x1d584]],
  doc: "臂9（distinct#9，向量 78 d5 双槽 phys$1D45C/$1D45E）：Y=#$01，($2d),1/2→$1f:$20（B 对）后 RTS——不接 "
      + "共享尾 $d59d，本记录模式串就此终止。入口=TBL-D446 跳表站。execun(play1)。逐字节合。b233 全符。",
};
const motion_arm_set_ba_d584 = {
  name: "motion_arm_set_ba_d584", entryPhys: 0x1d584, spans: [[0x1d584, 0x1d59d]],
  doc: "臂10：Y=1/2 读 ($2D)→B=$1f:$20(rec2/3 零基)；Y=7/8 读 ($2D)→A=$1d:$1e(rec8/9 零基)；"
      + "JMP $D59D(=已证 far_jump_bank7_d59d 型尾)。入口=TBL-D446 跳表站(向量 84 D5 字确)。"
      + "execun(play1)。体逐字节合。b245 全符。",
};
const motion_next_d59d = {
  name: "motion_next_d59d", entryPhys: 0x1d59d, spans: [[0x1d59d, 0x1d5ad]],
  doc: "运动记录步进：$2D/$2E += #$0C（下一条 12B 记录）→ jmp motion_dispatch_d420。" +
       "入口=臂1..8/10 九处尾 jmp 站。execun(play1)。",
};
const dist_sq_pair_d679 = {
  name: "dist_sq_pair_d679",
  entryPhys: 0x1d679,
  spans: [[0x1d679, 0x1d699]],
  doc: "平方距离：$25/$26 = $25²+$27²（两段 JSR square8_to16_d699，中间 $2F/$30←$2D/$2E 中转，" +
       "尾 $2D/$2E+$2F/$30 求和）。入口=spawn_record_clip_d2a7 带内 $D3BD JSR 站。execun(play1)。",
};
const square8_to16_d699 = {
  name: "square8_to16_d699",
  entryPhys: 0x1d699,
  spans: [[0x1d699, 0x1d6d0]],
  doc: "8 位平方器：X=A；旧 $2F/$30 压栈，加数←(A,0)、累加器 $2D/$2E=0；环：X bit0 置位→acc+=加数，" +
       "加数 ASL/ROL 翻倍、X LSR，加数归零出环；复原 $2F/$30 RTS。即 A²→$2D/$2E（勘正 b102 预研" +
       "草稿名 bit_scaled_add：逐位扫描对象是 X 自身，非外部位流）。入口=dist_sq_pair_d679 带内 " +
       "$D67B/$D688 JSR 链式。execun(play1)。",
};

module.exports = makeDomain("entities",

  [enemy_spawn_sweep_d140, spawn_pair_gate_d1d9, spawn_origin_prep_d1ff, spawn_record_clip_d2a7,
   motion_dispatch_d420, motion_arm_copy_d466, motion_arm_abs_off_d47f, motion_arm_diff_d4ac,
   motion_arm_set_anchor_d4d9, motion_arm_vel_sub_d4e7, motion_arm_two_offsets_d515, motion_arm_sub_d538,
   motion_arm_swap_diff_d555, motion_arm_set_b_rts_d578, motion_arm_set_ba_d584, motion_next_d59d,
   dist_sq_pair_d679, square8_to16_d699,
   object_delta_from_record, negate_a_if_flag_set, player_slot_scheduler, collect_sort_entities,
   player_cmd_dispatch, object_script_engine, proximity_hit_detect,
   player_anim_release, player_move_gate, player_stream_fetch,
   abs_delta_vs_four, object_state_predicate, pair_table_ptr_gate, record8_load_recenter,
   timer_clear_if_flag34_8, object_scan_driver, slot_presence_mask_apply,
   dual_slot_emit_stage, sprite_attr_dispatch_patch, attr_vector_jmpi,
   stream_setup_stage_bounds, stream_advance_tail, stream_clamp_to_bounds,
   four_way_in_range_test, table_window_bounds, player_pos_orchestrate, player_pos_substream,
   far_trampoline_deda_da47,
   x_off_plus64_vs_camera, x_off_minus64_vs_camera, emit_d0_via_29,
   y_off_plus90_vs_camera, y_off_minus50_vs_camera, emit_d2_via_2b,
   copy_d0_to_29, copy_d2_to_2b, clamp_camera_x_minus64,
   clamp_camera_x_minus192, clamp_camera_y_minus90, clamp_camera_y_minus50,
   slot_motion_tick, slot_alt_path_reset, ptr_add_y, norm_pair_shift8,
   clear_visible_bits, double_pos16_x, flag_mirror_clamp, camera_accum_scroll,
   fixed_point_mul_dispatch, xf_pair_ab, xf_pair_ac, xf_pair_bd, xf_pair_bc,
   slot_scroll_tick_8020, slot_state_tick_806e, slot_script_tick_80c7,
   script_record_resolve_871f, slot_scan_8058, slot_animator_jmpi_80ad,
   slot_timer_expiry_8205, slot_timer_flag_820b, ret_iny_sec_8314,
   script_dispatch_jmpi_8317, slot_loop_restore_a228, slot7_loop_tail_a310,
   slot_sign_pack_a22d,
   slot_pair_match_8990, slot_advance_flag_89a1, slot_match_advance_896a, slot7_exit_rts_a318,
   rts_lander_84c9, slot_pos_record_82a9,
   scene_slot_init_84ca, slot_flag_settail_829b, script_flag_dispatch_88f0,
   noop_rts_8195, slot_flag_gate_8196, slot_gate_trampoline_8003,
   ret_iny_sec_8298, ret_iny_clc_82a6, slot_empty_gate_a2ab,
   clear_high_bits_8500, slot_flag_reset_85ab, screenoff_records_e7a2,
   slot_sweep_804f, x2_pair_advance_dbe3, inc_y_carry_ok_83b1,
   clc_rts_8556, slot_x_bounds_gate_8270,
   slot_right_probe_82f5, slot_pair_fix_830c, slot_left_probe_8312,
   slot_left_fix_831a, slot_low_pair_fix_832f, slot_low_gate_8335,
   slot_pair_load_833d, base_delta_8352, base_delta_gated_8374,
   pos_right_bias_83a5, pos_left_bias_83b3, pos_sub_gated_83c1,
   pair92_sub_83d4, pos_add_dispatch_83e2, pair92_add_clear_8404,
   slot_deactivate_8417, countdown_tick_8422, delta_negate_8727,
   slot_script_index_86df, rts_85d2, script_fetch_85d3,
   slot_sweep_preamble_8040, slot_x_gate_pair_8276, carry_stub_pair_b20c,
   obj_state_gate_b210, sec_flag_stub_b4d0, obj_dist_arbitrate_8a2d,
   obj_anim_table_scan_8aac, mode_gate_8507,
   mode_gate_alt_8535, slot_state_fix_8544,
   slot_frame_step_8020, slot_state_remap_8061, inc_y_clc_rts_8292,
   sta74c_iny_8295, record_pair_fetch_92d5,
   pair_center_dispatch_a278, pair_records_average_a2e5, pair_store_slot_a36c, pair_store_both_a3b2,
   slot_zero_rts_a416, obj_pair_probe_a41c, obj_flag_tramp_a463, slot_service_a470, sprite_merge_a580,
   cam_dist_gate_a597, slot_classifier_a5ee, pair_flag_sink_a797,
   flip_svc_b1f2, flip_reset_gate_b203, flip_toggle_b21a, flip_setter_net_b23c, neg16_29_b260, pair_diff_triplet_b272,
   main_slot_scan_a1d3, stream_ptr_reload_84cd, mode3_sched_bf00,
   slot_flag_clamp_82cc, slot_hit_flags_82fe, stream_fetch_settail_8368,
   stream_fetch_add754_836d, pos_delta_signed_8379, stream_fetch_bcc_gate_839d,
   pos_add764_flag8_83a1,
   coord_offset_add_9f30, coord_offset_add_alt_9f4a, coord_offset_sub_9f64, coord_offset_sub_alt_9f7e,
   slot_stream_countdown_9f98, stream_strip_high_9fb1, stream_tail_timer_9fb6, triple_jsr_9fbf,
   counter_sub_floor_9fc9, slot_to_zp_offset_9fd9, slot_record_copy_9ff5,
   slot_reset_deactivate_a026, slot_dir_from_shadow_a03e, slot_dir_flip_a04c,
   player_slot_gate_read_a056, player_slot_gate_clamp_a060,
   script_stream_loader_a073,
   slot_decay_tail_81ca, slot_restart_tail_81f2,
   slot_init_tail_a_8343, slot_service_tail_a_8366, slot_timer_clear_8397,
   slot_init_tail_b_83ad, slot_init_tail_b_cold_83de, slot_service_tail_c_840e,
   spawn_gate_trampoline_8000, spawn_dispatch_8026, spawn_record_load_80ac,
   spawn_priority_scan_80c9, spawn_record_commit_80f6, spawn_record_skip_810e,
   spawn_record_init_8116, spawn_audio_halt_8167, spawn_exit_restore_816c,
   spawn_record_clear_8179,
   slot_target_gate_842b, slot_type_check_8435, slot_selector_a_845c,
   slot_active_gate_84b7, slot_classify_lo_84c6, slot_classify_mid_853c,
   slot_classify_any_8564, slot_classify_hi_8587, slot_engage_85aa,
   record_owner_gate_85f9, record_type_mask_860a, record_id_16_18_862a,
   record_id_12_863b, quad_params_load_8648, pair_dist_gate_867b,
   script_cmd_81a7, cmd_state_assign_81ca, script_cmd_81d7, script_cmd_8203, script_cmd_8236,
   script_state_gate_8279, script_swap_delta_82c2, script_neg_delta_82ed,
   script_flagset_jsr_830a, script_state_switch_8318, script_tail_jsr89b3_8395,
   script_clear_ctr_8399, script_clear_ctr_gated_839f, script_relocate_83b0,
   cam_delta_build_8425, pos_bump2_sec_8460, cam_pair_dist_846f,
   slot_pre_state1_8164, target_gate_stub_8172, slot_pre_state0_8176, target_gate_stub_8183,
   state4_bit5_gate_8187, state4_bit2_gate_8192, state35_classifier_8199, typepos_table_81b7,
   state_write_table_81ca, typepos_mask_81df, timer80_state_gate_8207, timer40_state_gate_822d,
   window_state35_8253, typepos_jsr_stub_8283, window_state3b_8286, state4f5x_classifier_82cb,
   rts_lander_82f4,
   stream_fetch_7a8_83b4, stream_fetch_7a4_relay_83bb, stream_fetch_7a0_83c6, copy794_74c_flagbit7_83cd,
   slot_flag_set10_83d6, slot_flag_set80_83df, slot_flag3_set08_83e8, slot_flag3_clr08_83f2,
   stream_fetch_pair739_83fc, objptr_stream_load_8406, objptr7ff_spawnjsr_846e, stream_fetch_7ac_8479,
   apuirqack_setbit6_8480, objptr_wide8_set04_848e, timer76c_gate_84a5, timer774_gate_84b8,
   gate11_ladder_dispatch_a92f, behave_main_a994, behave_timer_dispatch_aa18, timer_stage0_aa39,
   timer_stage1_aa53, timer_stage2_aa83, timer_flipcheck_aa9a, timer_flip_toggle_aab5,
   timer_stage3_aabf, stage3_alt_aadc,
   timer_stage4_aafa, pair_behav_init_ab16, pair_stage_loader_ab3a, pair_state0_ab5e,
   pair_state1_ac0a, pair_state2_acf2, pair_tramp_ad90, pair_dist_gate_ad93,
   pair_state3_adcd, pair_deactivate_ae6f, pair_state5_ae78, pair_clear_aee9, pair_timer_aefd,
   behave3_partner_hold_af3a, behave4_pair_measure_af5c, rts_lander_afe2, behave5_stage_dispatch_afef,
   sub_clear_b03d, sub_countdown_b042, sub_pflag_c0_b051, sub_ptype19_b05e, sub_geom_band_b075,
   behave6_typegate_stream_b0b5, behave7_loader_flip_b0fe, behav_latch_release_b116, behav_typestream_load_b126,
   behave8_flip_rearm_b13c, rts_lander_b18c, behave10_pos_compare_b18d,
   pair_ready_gate_b36a, slot_classify_b2dd, pair_slot_scan_b38f, pair_relay_b432, pair_relay_alt_b44c,
   pair_relay_tail_b478, cooldown_reload_b506, type4_offset_gate_8560,
   pair_measure_setup_b54a, class_adjust_sub_b653, pair_advance_gate_b697, pair_dist_gate_b6ae,
   pair_conflict_gate_b6cc, engage_state_net_b716, timer_pair_gate_b83c, prop_anchor_setup_bec7,
   pair_class_tail_a7a7, behav_jmpi_dispatch_a83e, engage_gate_probe_a85f, state80_pair_net_a868,
   pair_measure_behav_a886, state80_pair_net_alt_a8e0, class_gate_set45_a8fb, state_clear_a926,
   slot_stream_spawn_92f7, zp4042_neg_scan_9400, zp3e42_clear_9450,
   player_offset_tbl_add_945f, stage_flag_guard_948f, stage_advance_94a7,
   rts_lander_94fd, stage_init_chain_94fe, stage_param_ptr_calc_955a,
   stage_param_snapshot_956f, dead_slot_mark_9588, player_spawn_init_95ad,
   pair_midpoint_merge_9658, grab_pair_service_9683, grab_target_set_974a,
   slot_param_ptr_load_9759, grab_attempt_9770, box_contains_97eb,
   hit_flag_clear_cc_9849, hit_flag_set_cs_9851, pair_mode_select_98b6,
   hitvec_noop_ae9d, hp_sub_from_stream_ae9e, hp_sub_immediate_aec0,
   state_neg_or_guard_aeda, state_zero_window_aeeb, state_pos_neg_branch_af2b,
   cond_state_pick_af63, facing_xor_state_af97, state_byte_immediate_afb5,
   substream_call_by_table_afc2, stream_relocate_nested_b019, bcd_slot_score_b072,
   nested_dispatch_b08a, nested_dispatch_offset_b096, facing_store_pos_b0ab,
   facing_store_neg_b0be, facing_delta_pair_b0c9, state_if_negative_b0ee,
   facing_bump_80_b0ff, substream_word_call_b10f, stream_advance_tail_b139,
   hit_target_gate_b14b, bcd6_add_packed_bdfb, bcd_record_latch_be29, bcd_digit_add_be5e,
   record_index_guard_c8ad, record_ptr_c997, slot_restart_rts_823f,
   slot_timer_preset_825c, slot_offset_level_8542,
   anim_walk_fwd_8287, anim_clamp34_82db, anim_walk_back_82f3,
   anim_rts_83ea, anim_init_83eb, anim_init2_8418, anim_hop_8445,
   anim_tag_848d, anim_rts_836f, anim_init3_8370, anim_relay2_85a0,
   anim_opp_gate_85c2, anim_relay5_85f9, anim_opp_mark_861f,
   slot_flag_c0_86fd, flow_neg16_29_8715, script_nudge_gate_8739,
   rts_land_9ee6, rts_land_a05f, rts_land_ae20,
   slot_ptr_store_84d9, slot_ptr_restore_84f6, stream_fetch_bcc_8375,
   slot_flag_clear_85cd, mov_accum_dispatch_8601, rts_land_8aab,
   velmag_lt16_flag_8994, mode_state_remap_89b3, viewport_window_test_bf5b],
  {
    // 注意：函数名不能与元数据 const 同名——具名函数表达式会在自身作用域
    // 遮蔽同名外层绑定（踩坑实录），统一用 idiom_<addr> 命名。
    0x1ea7b: makeShell(()=>D.gen[0x1ea7b], 0x1ea7b, object_delta_from_record.spans, "__idio_ea7b"),
    0x1eb19: makeShell(()=>D.gen[0x1eb19], 0x1eb19, negate_a_if_flag_set.spans, "__idio_eb19"),
    0x141b9: makeShell(()=>D.gen[0x141b9], 0x141b9, player_slot_scheduler.spans, "__idio_81b9"),
    0x1e7b4: makeShell(()=>D.gen[0x1e7b4], 0x1e7b4, collect_sort_entities.spans, "__idio_e7b4"),
    0x14832: makeShell(()=>D.gen[0x14832], 0x14832, player_cmd_dispatch.spans, "__idio_8832"),
    0x1077b: makeShell(()=>D.gen[0x1077b], 0x1077b, object_script_engine.spans, "__idio_877b"),
    0x0b276: makeShell(()=>D.gen[0x0b276], 0x0b276, proximity_hit_detect.spans, "__idio_b276"),
    0x1421e: makeShell(()=>D.gen[0x1421e], 0x1421e, player_anim_release.spans, "__idio_821e"),
    0x14245: makeShell(()=>D.gen[0x14245], 0x14245, player_move_gate.spans, "__idio_8245"),
    0x14263: makeShell(()=>D.gen[0x14263], 0x14263, player_stream_fetch.spans, "__idio_8263"),
    0x0b35a: makeShell(()=>D.gen[0x0b35a], 0x0b35a, abs_delta_vs_four.spans, "__idio_b35a"),
    0x0b394: makeShell(()=>D.gen[0x0b394], 0x0b394, object_state_predicate.spans, "__idio_b394"),
    0x0b3d8: makeShell(()=>D.gen[0x0b3d8], 0x0b3d8, pair_table_ptr_gate.spans, "__idio_b3d8"),
    0x0b40c: makeShell(()=>D.gen[0x0b40c], 0x0b40c, record8_load_recenter.spans, "__idio_b40c"),
    0x0ad00: makeShell(()=>D.gen[0x0ad00], 0x0ad00, timer_clear_if_flag34_8.spans, "__idio_ad00"),
    0x0ad20: makeShell(()=>D.gen[0x0ad20], 0x0ad20, object_scan_driver.spans, "__idio_ad20"),
    0x0ad9b: makeShell(()=>D.gen[0x0ad9b], 0x0ad9b, slot_presence_mask_apply.spans, "__idio_ad9b"),
    0x0adc6: makeShell(()=>D.gen[0x0adc6], 0x0adc6, dual_slot_emit_stage.spans, "__idio_adc6"),
    0x0ae21: makeShell(()=>D.gen[0x0ae21], 0x0ae21, sprite_attr_dispatch_patch.spans, "__idio_ae21"),
    0x0ae66: makeShell(()=>D.gen[0x0ae66], 0x0ae66, attr_vector_jmpi.spans, "__idio_ae66"),
    0x1dfad: makeShell(()=>D.gen[0x1dfad], 0x1dfad, stream_setup_stage_bounds.spans, "__idio_dfad"),
    0x1dfe7: makeShell(()=>D.gen[0x1dfe7], 0x1dfe7, stream_advance_tail.spans, "__idio_dfe7"),
    0x1dfeb: makeShell(()=>D.gen[0x1dfeb], 0x1dfeb, stream_clamp_to_bounds.spans, "__idio_dfeb"),
    0x1e059: makeShell(()=>D.gen[0x1e059], 0x1e059, four_way_in_range_test.spans, "__idio_e059"),
    0x1e0c4: makeShell(()=>D.gen[0x1e0c4], 0x1e0c4, table_window_bounds.spans, "__idio_e0c4"),
    0x1d9f3: makeShell(()=>D.gen[0x1d9f3], 0x1d9f3, player_pos_orchestrate.spans, "__idio_d9f3"),
    0x1da1a: makeShell(()=>D.gen[0x1da1a], 0x1da1a, player_pos_substream.spans, "__idio_da1a"),
    0x1da47: makeShell(()=>D.gen[0x1da47], 0x1da47, far_trampoline_deda_da47.spans, "__idio_da47"),
    0x1da4b: makeShell(()=>D.gen[0x1da4b], 0x1da4b, x_off_plus64_vs_camera.spans, "__idio_da4b"),
    0x1da69: makeShell(()=>D.gen[0x1da69], 0x1da69, x_off_minus64_vs_camera.spans, "__idio_da69"),
    0x1da87: makeShell(()=>D.gen[0x1da87], 0x1da87, emit_d0_via_29.spans, "__idio_da87"),
    0x1da8b: makeShell(()=>D.gen[0x1da8b], 0x1da8b, y_off_plus90_vs_camera.spans, "__idio_da8b"),
    0x1dab8: makeShell(()=>D.gen[0x1dab8], 0x1dab8, y_off_minus50_vs_camera.spans, "__idio_dab8"),
    0x1dad4: makeShell(()=>D.gen[0x1dad4], 0x1dad4, emit_d2_via_2b.spans, "__idio_dad4"),
    0x1dad8: makeShell(()=>D.gen[0x1dad8], 0x1dad8, copy_d0_to_29.spans, "__idio_dad8"),
    0x1dae1: makeShell(()=>D.gen[0x1dae1], 0x1dae1, copy_d2_to_2b.spans, "__idio_dae1"),
    0x1dae9: makeShell(()=>D.gen[0x1dae9], 0x1dae9, clamp_camera_x_minus64.spans, "__idio_daea"),
    0x1db02: makeShell(()=>D.gen[0x1db02], 0x1db02, clamp_camera_x_minus192.spans, "__idio_db02"),
    0x1db14: makeShell(()=>D.gen[0x1db14], 0x1db14, clamp_camera_y_minus90.spans, "__idio_db14"),
    0x1db2a: makeShell(()=>D.gen[0x1db2a], 0x1db2a, clamp_camera_y_minus50.spans, "__idio_db2a"),
    0x14852: makeShell(()=>D.gen[0x14852], 0x14852, slot_motion_tick.spans, "__idio_8852"),
    0x148ae: makeShell(()=>D.gen[0x148ae], 0x148ae, slot_alt_path_reset.spans, "__idio_88ae"),
    0x148d0: makeShell(()=>D.gen[0x148d0], 0x148d0, ptr_add_y.spans, "__idio_88d0"),
    0x148dd: makeShell(()=>D.gen[0x148dd], 0x148dd, norm_pair_shift8.spans, "__idio_88dd"),
    0x09dbb: makeShell(()=>D.gen[0x09dbb], 0x09dbb, clear_visible_bits.spans, "__idio_9dbb"),
    0x09dc6: makeShell(()=>D.gen[0x09dc6], 0x09dc6, double_pos16_x.spans, "__idio_9dc6"),
    0x09dd2: makeShell(()=>D.gen[0x09dd2], 0x09dd2, flag_mirror_clamp.spans, "__idio_9dd2"),
    0x09dfd: makeShell(()=>D.gen[0x09dfd], 0x09dfd, camera_accum_scroll.spans, "__idio_9dfd"),
    0x09e38: makeShell(()=>D.gen[0x09e38], 0x09e38, fixed_point_mul_dispatch.spans, "__idio_9e38"),
    0x09ecb: makeShell(()=>D.gen[0x09ecb], 0x09ecb, xf_pair_ab.spans, "__idio_9ecb"),
    0x09ed2: makeShell(()=>D.gen[0x09ed2], 0x09ed2, xf_pair_ac.spans, "__idio_9ed2"),
    0x09ed9: makeShell(()=>D.gen[0x09ed9], 0x09ed9, xf_pair_bd.spans, "__idio_9ed9"),
    0x09ee0: makeShell(()=>D.gen[0x09ee0], 0x09ee0, xf_pair_bc.spans, "__idio_9ee0"),
    0x10020: makeShell(()=>D.gen[0x10020], 0x10020, slot_scroll_tick_8020.spans, "__idio_8020"),
    0x1006e: makeShell(()=>D.gen[0x1006e], 0x1006e, slot_state_tick_806e.spans, "__idio_806e"),
    0x100c7: makeShell(()=>D.gen[0x100c7], 0x100c7, slot_script_tick_80c7.spans, "__idio_80c7"),
    0x1071f: makeShell(()=>D.gen[0x1071f], 0x1071f, script_record_resolve_871f.spans, "__idio_871f"),
    0x08058: makeShell(()=>D.gen[0x08058], 0x08058, slot_scan_8058.spans, "__idio_8058"),
    0x080ad: makeShell(()=>D.gen[0x080ad], 0x080ad, slot_animator_jmpi_80ad.spans, "__idio_80ad"),
    0x14205: makeShell(()=>D.gen[0x14205], 0x14205, slot_timer_expiry_8205.spans, "__idio_8205"),
    0x1420b: makeShell(()=>D.gen[0x1420b], 0x1420b, slot_timer_flag_820b.spans, "__idio_820b"),
    0x14314: makeShell(()=>D.gen[0x14314], 0x14314, ret_iny_sec_8314.spans, "__idio_8314"),
    0x14317: makeShell(()=>D.gen[0x14317], 0x14317, script_dispatch_jmpi_8317.spans, "__idio_8317"),
    0x12228: makeShell(()=>D.gen[0x12228], 0x12228, slot_loop_restore_a228.spans, "__idio_a228"),
    0x1222d: makeShell(()=>D.gen[0x1222d], 0x1222d, slot_sign_pack_a22d.spans, "__idio_a22d"),
    0x18990: makeShell(()=>D.gen[0x18990], 0x18990, slot_pair_match_8990.spans, "__idio_8990"),
    0x189a1: makeShell(()=>D.gen[0x189a1], 0x189a1, slot_advance_flag_89a1.spans, "__idio_89a1"),
    0x1896a: makeShell(()=>D.gen[0x1896a], 0x1896a, slot_match_advance_896a.spans, "__idio_896a"),
    0x0a318: makeShell(()=>D.gen[0x0a318], 0x0a318, slot7_exit_rts_a318.spans, "__idio_a318"),
    0x104c9: makeShell(()=>D.gen[0x104c9], 0x104c9, rts_lander_84c9.spans, "__idio_84c9"),
    0x142a9: makeShell(()=>D.gen[0x142a9], 0x142a9, slot_pos_record_82a9.spans, "__idio_82a9"),
    0x104ca: makeShell(()=>D.gen[0x104ca], 0x104ca, scene_slot_init_84ca.spans, "__idio_84ca"),
    0x1429b: makeShell(()=>D.gen[0x1429b], 0x1429b, slot_flag_settail_829b.spans, "__idio_829b"),
    0x188f0: makeShell(()=>D.gen[0x188f0], 0x188f0, script_flag_dispatch_88f0.spans, "__idio_88f0"),
    0x0a310: makeShell(()=>D.gen[0x0a310], 0x0a310, slot7_loop_tail_a310.spans, "__idio_a310"),
    0x14195: makeShell(()=>D.gen[0x14195], 0x14195, noop_rts_8195.spans, "__idio_8195"),
    0x14196: makeShell(()=>D.gen[0x14196], 0x14196, slot_flag_gate_8196.spans, "__idio_8196"),
    0x14003: makeShell(()=>D.gen[0x14003], 0x14003, slot_gate_trampoline_8003.spans, "__idio_8003"),
    0x14298: makeShell(()=>D.gen[0x14298], 0x14298, ret_iny_sec_8298.spans, "__idio_8298"),
    0x142a6: makeShell(()=>D.gen[0x142a6], 0x142a6, ret_iny_clc_82a6.spans, "__idio_82a6"),
    0x0a2ab: makeShell(()=>D.gen[0x0a2ab], 0x0a2ab, slot_empty_gate_a2ab.spans, "__idio_a2ab"),
    0x10500: makeShell(()=>D.gen[0x10500], 0x10500, clear_high_bits_8500.spans, "__idio_8500"),
    0x105ab: makeShell(()=>D.gen[0x105ab], 0x105ab, slot_flag_reset_85ab.spans, "__idio_85ab"),
    0x1e7a2: makeShell(()=>D.gen[0x1e7a2], 0x1e7a2, screenoff_records_e7a2.spans, "__idio_e7a2"),
    0x1804f: makeShell(()=>D.gen[0x1804f], 0x1804f, slot_sweep_804f.spans, "__idio_804f"),
    0x1dbe3: makeShell(()=>D.gen[0x1dbe3], 0x1dbe3, x2_pair_advance_dbe3.spans, "__idio_dbe3"),
    0x143b1: makeShell(()=>D.gen[0x143b1], 0x143b1, inc_y_carry_ok_83b1.spans, "__idio_83b1"),
    0x10556: makeShell(()=>D.gen[0x10556], 0x10556, clc_rts_8556.spans, "__idio_8556"),
    0x14270: makeShell(()=>D.gen[0x14270], 0x14270, slot_x_bounds_gate_8270.spans, "__idio_8270"),
    0x182f5: makeShell(()=>D.gen[0x182f5], 0x182f5, slot_right_probe_82f5.spans, "__idio_82f5"),
    0x1830c: makeShell(()=>D.gen[0x1830c], 0x1830c, slot_pair_fix_830c.spans, "__idio_830c"),
    0x18312: makeShell(()=>D.gen[0x18312], 0x18312, slot_left_probe_8312.spans, "__idio_8312"),
    0x1831a: makeShell(()=>D.gen[0x1831a], 0x1831a, slot_left_fix_831a.spans, "__idio_831a"),
    0x1832f: makeShell(()=>D.gen[0x1832f], 0x1832f, slot_low_pair_fix_832f.spans, "__idio_832f"),
    0x18335: makeShell(()=>D.gen[0x18335], 0x18335, slot_low_gate_8335.spans, "__idio_8335"),
    0x1833d: makeShell(()=>D.gen[0x1833d], 0x1833d, slot_pair_load_833d.spans, "__idio_833d"),
    0x18352: makeShell(()=>D.gen[0x18352], 0x18352, base_delta_8352.spans, "__idio_8352"),
    0x18374: makeShell(()=>D.gen[0x18374], 0x18374, base_delta_gated_8374.spans, "__idio_8374"),
    0x183a5: makeShell(()=>D.gen[0x183a5], 0x183a5, pos_right_bias_83a5.spans, "__idio_83a5"),
    0x183b3: makeShell(()=>D.gen[0x183b3], 0x183b3, pos_left_bias_83b3.spans, "__idio_83b3"),
    0x183c1: makeShell(()=>D.gen[0x183c1], 0x183c1, pos_sub_gated_83c1.spans, "__idio_83c1"),
    0x183d4: makeShell(()=>D.gen[0x183d4], 0x183d4, pair92_sub_83d4.spans, "__idio_83d4"),
    0x183e2: makeShell(()=>D.gen[0x183e2], 0x183e2, pos_add_dispatch_83e2.spans, "__idio_83e2"),
    0x18404: makeShell(()=>D.gen[0x18404], 0x18404, pair92_add_clear_8404.spans, "__idio_8404"),
    0x18417: makeShell(()=>D.gen[0x18417], 0x18417, slot_deactivate_8417.spans, "__idio_8417"),
    0x18422: makeShell(()=>D.gen[0x18422], 0x18422, countdown_tick_8422.spans, "__idio_8422"),
    0x18727: makeShell(()=>D.gen[0x18727], 0x18727, delta_negate_8727.spans, "__idio_8727"),
    0x186df: makeShell(()=>D.gen[0x186df], 0x186df, slot_script_index_86df.spans, "__idio_86df"),
    0x105d2: makeShell(()=>D.gen[0x105d2], 0x105d2, rts_85d2.spans, "__idio_85d2"),
    0x105d3: makeShell(()=>D.gen[0x105d3], 0x105d3, script_fetch_85d3.spans, "__idio_85d3"),
    0x18040: makeShell(()=>D.gen[0x18040], 0x18040, slot_sweep_preamble_8040.spans, "__idio_8040"),
    0x14276: makeShell(()=>D.gen[0x14276], 0x14276, slot_x_gate_pair_8276.spans, "__idio_8276"),
    0x0b20c: makeShell(()=>D.gen[0x0b20c], 0x0b20c, carry_stub_pair_b20c.spans, "__idio_0b20c"),
    0x0b210: makeShell(()=>D.gen[0x0b210], 0x0b210, obj_state_gate_b210.spans, "__idio_0b210"),
    0x0b4d0: makeShell(()=>D.gen[0x0b4d0], 0x0b4d0, sec_flag_stub_b4d0.spans, "__idio_0b4d0"),
    0x10a2d: makeShell(()=>D.gen[0x10a2d], 0x10a2d, obj_dist_arbitrate_8a2d.spans, "__idio_10a2d"),
    0x10aac: makeShell(()=>D.gen[0x10aac], 0x10aac, obj_anim_table_scan_8aac.spans, "__idio_10aac"),
    0x10507: makeShell(()=>D.gen[0x10507], 0x10507, mode_gate_8507.spans, "__idio_8507"),
    0x10535: makeShell(()=>D.gen[0x10535], 0x10535, mode_gate_alt_8535.spans, "__idio_8535"),
    0x10544: makeShell(()=>D.gen[0x10544], 0x10544, slot_state_fix_8544.spans, "__idio_8544"),
    0x18020: makeShell(()=>D.gen[0x18020], 0x18020, slot_frame_step_8020.spans, "__idio_8020"),
    0x18061: makeShell(()=>D.gen[0x18061], 0x18061, slot_state_remap_8061.spans, "__idio_8061"),
    0x14292: makeShell(()=>D.gen[0x14292], 0x14292, inc_y_clc_rts_8292.spans, "__idio_8292"),
    0x14295: makeShell(()=>D.gen[0x14295], 0x14295, sta74c_iny_8295.spans, "__idio_8295"),
    0x192d5: makeShell(()=>D.gen[0x192d5], 0x192d5, record_pair_fetch_92d5.spans, "__idio_92d5"),
    0x12278: makeShell(()=>D.gen[0x12278], 0x12278, pair_center_dispatch_a278.spans, "__idio_a278"),
    0x122e5: makeShell(()=>D.gen[0x122e5], 0x122e5, pair_records_average_a2e5.spans, "__idio_a2e5"),
    0x1236c: makeShell(()=>D.gen[0x1236c], 0x1236c, pair_store_slot_a36c.spans, "__idio_a36c"),
    0x123b2: makeShell(()=>D.gen[0x123b2], 0x123b2, pair_store_both_a3b2.spans, "__idio_a3b2"),
    0x12416: makeShell(()=>D.gen[0x12416], 0x12416, slot_zero_rts_a416.spans, "__idio_a416"),
    0x1241c: makeShell(()=>D.gen[0x1241c], 0x1241c, obj_pair_probe_a41c.spans, "__idio_a41c"),
    0x12463: makeShell(()=>D.gen[0x12463], 0x12463, obj_flag_tramp_a463.spans, "__idio_a463"),
    0x12470: makeShell(()=>D.gen[0x12470], 0x12470, slot_service_a470.spans, "__idio_a470"),
    0x12580: makeShell(()=>D.gen[0x12580], 0x12580, sprite_merge_a580.spans, "__idio_a580"),
    0x12597: makeShell(()=>D.gen[0x12597], 0x12597, cam_dist_gate_a597.spans, "__idio_a597"),
    0x125ee: makeShell(()=>D.gen[0x125ee], 0x125ee, slot_classifier_a5ee.spans, "__idio_a5ee"),
    0x12797: makeShell(()=>D.gen[0x12797], 0x12797, pair_flag_sink_a797.spans, "__idio_a797"),
    0x131f2: makeShell(()=>D.gen[0x131f2], 0x131f2, flip_svc_b1f2.spans, "__idio_b1f2"),
    0x13203: makeShell(()=>D.gen[0x13203], 0x13203, flip_reset_gate_b203.spans, "__idio_b203"),
    0x1321a: makeShell(()=>D.gen[0x1321a], 0x1321a, flip_toggle_b21a.spans, "__idio_b21a"),
    0x1323c: makeShell(()=>D.gen[0x1323c], 0x1323c, flip_setter_net_b23c.spans, "__idio_b23c"),
    0x13260: makeShell(()=>D.gen[0x13260], 0x13260, neg16_29_b260.spans, "__idio_b260"),
    0x13272: makeShell(()=>D.gen[0x13272], 0x13272, pair_diff_triplet_b272.spans, "__idio_b272"),
    0x121d3: makeShell(()=>D.gen[0x121d3], 0x121d3, main_slot_scan_a1d3.spans, "__idio_a1d3"),
    0x144cd: makeShell(()=>D.gen[0x144cd], 0x144cd, stream_ptr_reload_84cd.spans, "__idio_84cd"),
    0x143b4: makeShell(()=>D.gen[0x143b4], 0x143b4, stream_fetch_7a8_83b4.spans, "__idio_83b4"),
    0x143bb: makeShell(()=>D.gen[0x143bb], 0x143bb, stream_fetch_7a4_relay_83bb.spans, "__idio_83bb"),
    0x143c6: makeShell(()=>D.gen[0x143c6], 0x143c6, stream_fetch_7a0_83c6.spans, "__idio_83c6"),
    0x143cd: makeShell(()=>D.gen[0x143cd], 0x143cd, copy794_74c_flagbit7_83cd.spans, "__idio_83cd"),
    0x143d6: makeShell(()=>D.gen[0x143d6], 0x143d6, slot_flag_set10_83d6.spans, "__idio_83d6"),
    0x143df: makeShell(()=>D.gen[0x143df], 0x143df, slot_flag_set80_83df.spans, "__idio_83df"),
    0x143e8: makeShell(()=>D.gen[0x143e8], 0x143e8, slot_flag3_set08_83e8.spans, "__idio_83e8"),
    0x143f2: makeShell(()=>D.gen[0x143f2], 0x143f2, slot_flag3_clr08_83f2.spans, "__idio_83f2"),
    0x143fc: makeShell(()=>D.gen[0x143fc], 0x143fc, stream_fetch_pair739_83fc.spans, "__idio_83fc"),
    0x14406: makeShell(()=>D.gen[0x14406], 0x14406, objptr_stream_load_8406.spans, "__idio_8406"),
    0x1446e: makeShell(()=>D.gen[0x1446e], 0x1446e, objptr7ff_spawnjsr_846e.spans, "__idio_846e"),
    0x14479: makeShell(()=>D.gen[0x14479], 0x14479, stream_fetch_7ac_8479.spans, "__idio_8479"),
    0x14480: makeShell(()=>D.gen[0x14480], 0x14480, apuirqack_setbit6_8480.spans, "__idio_8480"),
    0x1448e: makeShell(()=>D.gen[0x1448e], 0x1448e, objptr_wide8_set04_848e.spans, "__idio_848e"),
    0x144a5: makeShell(()=>D.gen[0x144a5], 0x144a5, timer76c_gate_84a5.spans, "__idio_84a5"),
    0x144b8: makeShell(()=>D.gen[0x144b8], 0x144b8, timer774_gate_84b8.spans, "__idio_84b8"),
    0x1292f: makeShell(()=>D.gen[0x1292f], 0x1292f, gate11_ladder_dispatch_a92f.spans, "__idio_292f"),
    0x12994: makeShell(()=>D.gen[0x12994], 0x12994, behave_main_a994.spans, "__idio_2994"),
    0x12a18: makeShell(()=>D.gen[0x12a18], 0x12a18, behave_timer_dispatch_aa18.spans, "__idio_2a18"),
    0x12a39: makeShell(()=>D.gen[0x12a39], 0x12a39, timer_stage0_aa39.spans, "__idio_2a39"),
    0x12a53: makeShell(()=>D.gen[0x12a53], 0x12a53, timer_stage1_aa53.spans, "__idio_2a53"),
    0x12a83: makeShell(()=>D.gen[0x12a83], 0x12a83, timer_stage2_aa83.spans, "__idio_2a83"),
    0x12a9a: makeShell(()=>D.gen[0x12a9a], 0x12a9a, timer_flipcheck_aa9a.spans, "__idio_2a9a"),
    0x12ab5: makeShell(()=>D.gen[0x12ab5], 0x12ab5, timer_flip_toggle_aab5.spans, "__idio_2ab5"),
    0x12abf: makeShell(()=>D.gen[0x12abf], 0x12abf, timer_stage3_aabf.spans, "__idio_2abf"),
    0x12adc: makeShell(()=>D.gen[0x12adc], 0x12adc, stage3_alt_aadc.spans, "__idio_2adc"),
    0x12afa: makeShell(()=>D.gen[0x12afa], 0x12afa, timer_stage4_aafa.spans, "__idio_2afa"),
    0x12b16: makeShell(()=>D.gen[0x12b16], 0x12b16, pair_behav_init_ab16.spans, "__idio_2b16"),
    0x12b3a: makeShell(()=>D.gen[0x12b3a], 0x12b3a, pair_stage_loader_ab3a.spans, "__idio_2b3a"),
    0x12b5e: makeShell(()=>D.gen[0x12b5e], 0x12b5e, pair_state0_ab5e.spans, "__idio_2b5e"),
    0x12c0a: makeShell(()=>D.gen[0x12c0a], 0x12c0a, pair_state1_ac0a.spans, "__idio_2c0a"),
    0x12cf2: makeShell(()=>D.gen[0x12cf2], 0x12cf2, pair_state2_acf2.spans, "__idio_2cf2"),
    0x12d90: makeShell(()=>D.gen[0x12d90], 0x12d90, pair_tramp_ad90.spans, "__idio_2d90"),
    0x12d93: makeShell(()=>D.gen[0x12d93], 0x12d93, pair_dist_gate_ad93.spans, "__idio_2d93"),
    0x12dcd: makeShell(()=>D.gen[0x12dcd], 0x12dcd, pair_state3_adcd.spans, "__idio_2dcd"),
    0x12e6f: makeShell(()=>D.gen[0x12e6f], 0x12e6f, pair_deactivate_ae6f.spans, "__idio_2e6f"),
    0x12e78: makeShell(()=>D.gen[0x12e78], 0x12e78, pair_state5_ae78.spans, "__idio_2e78"),
    0x12ee9: makeShell(()=>D.gen[0x12ee9], 0x12ee9, pair_clear_aee9.spans, "__idio_2ee9"),
    0x12efd: makeShell(()=>D.gen[0x12efd], 0x12efd, pair_timer_aefd.spans, "__idio_2efd"),
    0x12f3a: makeShell(()=>D.gen[0x12f3a], 0x12f3a, behave3_partner_hold_af3a.spans, "__idio_2f3a"),
    0x12f5c: makeShell(()=>D.gen[0x12f5c], 0x12f5c, behave4_pair_measure_af5c.spans, "__idio_2f5c"),
    0x12fe2: makeShell(()=>D.gen[0x12fe2], 0x12fe2, rts_lander_afe2.spans, "__idio_2fe2"),
    0x12fef: makeShell(()=>D.gen[0x12fef], 0x12fef, behave5_stage_dispatch_afef.spans, "__idio_2fef"),
    0x1303d: makeShell(()=>D.gen[0x1303d], 0x1303d, sub_clear_b03d.spans, "__idio_303d"),
    0x13042: makeShell(()=>D.gen[0x13042], 0x13042, sub_countdown_b042.spans, "__idio_3042"),
    0x13051: makeShell(()=>D.gen[0x13051], 0x13051, sub_pflag_c0_b051.spans, "__idio_3051"),
    0x1305e: makeShell(()=>D.gen[0x1305e], 0x1305e, sub_ptype19_b05e.spans, "__idio_305e"),
    0x13075: makeShell(()=>D.gen[0x13075], 0x13075, sub_geom_band_b075.spans, "__idio_3075"),
    0x130b5: makeShell(()=>D.gen[0x130b5], 0x130b5, behave6_typegate_stream_b0b5.spans, "__idio_30b5"),
    0x130fe: makeShell(()=>D.gen[0x130fe], 0x130fe, behave7_loader_flip_b0fe.spans, "__idio_30fe"),
    0x13116: makeShell(()=>D.gen[0x13116], 0x13116, behav_latch_release_b116.spans, "__idio_3116"),
    0x13126: makeShell(()=>D.gen[0x13126], 0x13126, behav_typestream_load_b126.spans, "__idio_3126"),
    0x1313c: makeShell(()=>D.gen[0x1313c], 0x1313c, behave8_flip_rearm_b13c.spans, "__idio_313c"),
    0x1318c: makeShell(()=>D.gen[0x1318c], 0x1318c, rts_lander_b18c.spans, "__idio_318c"),
    0x1318d: makeShell(()=>D.gen[0x1318d], 0x1318d, behave10_pos_compare_b18d.spans, "__idio_318d"),
    0x1336a: makeShell(()=>D.gen[0x1336a], 0x1336a, pair_ready_gate_b36a.spans, "__idio_336a"),
    0x132dd: makeShell(()=>D.gen[0x132dd], 0x132dd, slot_classify_b2dd.spans, "__idio_32dd"),
    0x1338f: makeShell(()=>D.gen[0x1338f], 0x1338f, pair_slot_scan_b38f.spans, "__idio_338f"),
    0x13432: makeShell(()=>D.gen[0x13432], 0x13432, pair_relay_b432.spans, "__idio_3432"),
    0x1344c: makeShell(()=>D.gen[0x1344c], 0x1344c, pair_relay_alt_b44c.spans, "__idio_344c"),
    0x13478: makeShell(()=>D.gen[0x13478], 0x13478, pair_relay_tail_b478.spans, "__idio_3478"),
    0x13506: makeShell(()=>D.gen[0x13506], 0x13506, cooldown_reload_b506.spans, "__idio_3506"),
    0x10560: makeShell(()=>D.gen[0x10560], 0x10560, type4_offset_gate_8560.spans, "__idio_8560"),
    0x1354a: makeShell(()=>D.gen[0x1354a], 0x1354a, pair_measure_setup_b54a.spans, "__idio_354a"),
    0x13653: makeShell(()=>D.gen[0x13653], 0x13653, class_adjust_sub_b653.spans, "__idio_3653"),
    0x13697: makeShell(()=>D.gen[0x13697], 0x13697, pair_advance_gate_b697.spans, "__idio_3697"),
    0x136ae: makeShell(()=>D.gen[0x136ae], 0x136ae, pair_dist_gate_b6ae.spans, "__idio_36ae"),
    0x136cc: makeShell(()=>D.gen[0x136cc], 0x136cc, pair_conflict_gate_b6cc.spans, "__idio_36cc"),
    0x13716: makeShell(()=>D.gen[0x13716], 0x13716, engage_state_net_b716.spans, "__idio_3716"),
    0x1383c: makeShell(()=>D.gen[0x1383c], 0x1383c, timer_pair_gate_b83c.spans, "__idio_383c"),
    0x13ec7: makeShell(()=>D.gen[0x13ec7], 0x13ec7, prop_anchor_setup_bec7.spans, "__idio_3ec7"),
    0x127a7: makeShell(()=>D.gen[0x127a7], 0x127a7, pair_class_tail_a7a7.spans, "__idio_27a7"),
    0x1283e: makeShell(()=>D.gen[0x1283e], 0x1283e, behav_jmpi_dispatch_a83e.spans, "__idio_283e"),
    0x1285f: makeShell(()=>D.gen[0x1285f], 0x1285f, engage_gate_probe_a85f.spans, "__idio_285f"),
    0x12868: makeShell(()=>D.gen[0x12868], 0x12868, state80_pair_net_a868.spans, "__idio_2868"),
    0x12886: makeShell(()=>D.gen[0x12886], 0x12886, pair_measure_behav_a886.spans, "__idio_2886"),
    0x128e0: makeShell(()=>D.gen[0x128e0], 0x128e0, state80_pair_net_alt_a8e0.spans, "__idio_28e0"),
    0x128fb: makeShell(()=>D.gen[0x128fb], 0x128fb, class_gate_set45_a8fb.spans, "__idio_28fb"),
    0x12926: makeShell(()=>D.gen[0x12926], 0x12926, state_clear_a926.spans, "__idio_2926"),
    0x0bf00: makeShell(()=>D.gen[0x0bf00], 0x0bf00, mode3_sched_bf00.spans, "__idio_bf00"),
    0x142cc: makeShell(()=>D.gen[0x142cc], 0x142cc, slot_flag_clamp_82cc.spans, "__idio_82cc"),
    0x142fe: makeShell(()=>D.gen[0x142fe], 0x142fe, slot_hit_flags_82fe.spans, "__idio_82fe"),
    0x14368: makeShell(()=>D.gen[0x14368], 0x14368, stream_fetch_settail_8368.spans, "__idio_8368"),
    0x1436d: makeShell(()=>D.gen[0x1436d], 0x1436d, stream_fetch_add754_836d.spans, "__idio_836d"),
    0x14379: makeShell(()=>D.gen[0x14379], 0x14379, pos_delta_signed_8379.spans, "__idio_8379"),
    0x1439d: makeShell(()=>D.gen[0x1439d], 0x1439d, stream_fetch_bcc_gate_839d.spans, "__idio_839d"),
    0x143a1: makeShell(()=>D.gen[0x143a1], 0x143a1, pos_add764_flag8_83a1.spans, "__idio_83a1"),
    0x09f30: makeShell(()=>D.gen[0x09f30], 0x09f30, coord_offset_add_9f30.spans, "__idio_9f30"),
    0x09f4a: makeShell(()=>D.gen[0x09f4a], 0x09f4a, coord_offset_add_alt_9f4a.spans, "__idio_9f4a"),
    0x09f64: makeShell(()=>D.gen[0x09f64], 0x09f64, coord_offset_sub_9f64.spans, "__idio_9f64"),
    0x09f7e: makeShell(()=>D.gen[0x09f7e], 0x09f7e, coord_offset_sub_alt_9f7e.spans, "__idio_9f7e"),
    0x09f98: makeShell(()=>D.gen[0x09f98], 0x09f98, slot_stream_countdown_9f98.spans, "__idio_9f98"),
    0x09fb1: makeShell(()=>D.gen[0x09fb1], 0x09fb1, stream_strip_high_9fb1.spans, "__idio_9fb1"),
    0x09fb6: makeShell(()=>D.gen[0x09fb6], 0x09fb6, stream_tail_timer_9fb6.spans, "__idio_9fb6"),
    0x09fbf: makeShell(()=>D.gen[0x09fbf], 0x09fbf, triple_jsr_9fbf.spans, "__idio_9fbf"),
    0x09fc9: makeShell(()=>D.gen[0x09fc9], 0x09fc9, counter_sub_floor_9fc9.spans, "__idio_9fc9"),
    0x09fd9: makeShell(()=>D.gen[0x09fd9], 0x09fd9, slot_to_zp_offset_9fd9.spans, "__idio_9fd9"),
    0x09ff5: makeShell(()=>D.gen[0x09ff5], 0x09ff5, slot_record_copy_9ff5.spans, "__idio_9ff5"),
    0x0a026: makeShell(()=>D.gen[0x0a026], 0x0a026, slot_reset_deactivate_a026.spans, "__idio_a026"),
    0x0a03e: makeShell(()=>D.gen[0x0a03e], 0x0a03e, slot_dir_from_shadow_a03e.spans, "__idio_a03e"),
    0x0a04c: makeShell(()=>D.gen[0x0a04c], 0x0a04c, slot_dir_flip_a04c.spans, "__idio_a04c"),
    0x0a056: makeShell(()=>D.gen[0x0a056], 0x0a056, player_slot_gate_read_a056.spans, "__idio_a056"),
    0x0a060: makeShell(()=>D.gen[0x0a060], 0x0a060, player_slot_gate_clamp_a060.spans, "__idio_a060"),
    0x0a073: makeShell(()=>D.gen[0x0a073], 0x0a073, script_stream_loader_a073.spans, "__idio_a073"),
    0x081ca: makeShell(()=>D.gen[0x081ca], 0x081ca, slot_decay_tail_81ca.spans, "__idio_81ca"),
    0x081f2: makeShell(()=>D.gen[0x081f2], 0x081f2, slot_restart_tail_81f2.spans, "__idio_81f2"),
    0x08343: makeShell(()=>D.gen[0x08343], 0x08343, slot_init_tail_a_8343.spans, "__idio_8343"),
    0x08366: makeShell(()=>D.gen[0x08366], 0x08366, slot_service_tail_a_8366.spans, "__idio_8366"),
    0x08397: makeShell(()=>D.gen[0x08397], 0x08397, slot_timer_clear_8397.spans, "__idio_8397"),
    0x083ad: makeShell(()=>D.gen[0x083ad], 0x083ad, slot_init_tail_b_83ad.spans, "__idio_83ad"),
    0x083de: makeShell(()=>D.gen[0x083de], 0x083de, slot_init_tail_b_cold_83de.spans, "__idio_83de"),
    0x0840e: makeShell(()=>D.gen[0x0840e], 0x0840e, slot_service_tail_c_840e.spans, "__idio_840e"),
    0x14000: makeShell(()=>D.gen[0x14000], 0x14000, spawn_gate_trampoline_8000.spans, "__idio_8000"),
    0x14026: makeShell(()=>D.gen[0x14026], 0x14026, spawn_dispatch_8026.spans, "__idio_8026"),
    0x140ac: makeShell(()=>D.gen[0x140ac], 0x140ac, spawn_record_load_80ac.spans, "__idio_80ac"),
    0x140c9: makeShell(()=>D.gen[0x140c9], 0x140c9, spawn_priority_scan_80c9.spans, "__idio_80c9"),
    0x140f6: makeShell(()=>D.gen[0x140f6], 0x140f6, spawn_record_commit_80f6.spans, "__idio_80f6"),
    0x1410e: makeShell(()=>D.gen[0x1410e], 0x1410e, spawn_record_skip_810e.spans, "__idio_810e"),
    0x14116: makeShell(()=>D.gen[0x14116], 0x14116, spawn_record_init_8116.spans, "__idio_8116"),
    0x14167: makeShell(()=>D.gen[0x14167], 0x14167, spawn_audio_halt_8167.spans, "__idio_8167"),
    0x1416c: makeShell(()=>D.gen[0x1416c], 0x1416c, spawn_exit_restore_816c.spans, "__idio_816c"),
    0x14179: makeShell(()=>D.gen[0x14179], 0x14179, spawn_record_clear_8179.spans, "__idio_8179"),
    0x1842b: makeShell(()=>D.gen[0x1842b], 0x1842b, slot_target_gate_842b.spans, "__idio_842b"),
    0x18435: makeShell(()=>D.gen[0x18435], 0x18435, slot_type_check_8435.spans, "__idio_8435"),
    0x1845c: makeShell(()=>D.gen[0x1845c], 0x1845c, slot_selector_a_845c.spans, "__idio_845c"),
    0x184b7: makeShell(()=>D.gen[0x184b7], 0x184b7, slot_active_gate_84b7.spans, "__idio_84b7"),
    0x184c6: makeShell(()=>D.gen[0x184c6], 0x184c6, slot_classify_lo_84c6.spans, "__idio_84c6"),
    0x1853c: makeShell(()=>D.gen[0x1853c], 0x1853c, slot_classify_mid_853c.spans, "__idio_853c"),
    0x18564: makeShell(()=>D.gen[0x18564], 0x18564, slot_classify_any_8564.spans, "__idio_8564"),
    0x18587: makeShell(()=>D.gen[0x18587], 0x18587, slot_classify_hi_8587.spans, "__idio_8587"),
    0x185aa: makeShell(()=>D.gen[0x185aa], 0x185aa, slot_engage_85aa.spans, "__idio_85aa"),
    0x185f9: makeShell(()=>D.gen[0x185f9], 0x185f9, record_owner_gate_85f9.spans, "__idio_85f9"),
    0x1860a: makeShell(()=>D.gen[0x1860a], 0x1860a, record_type_mask_860a.spans, "__idio_860a"),
    0x1862a: makeShell(()=>D.gen[0x1862a], 0x1862a, record_id_16_18_862a.spans, "__idio_862a"),
    0x1863b: makeShell(()=>D.gen[0x1863b], 0x1863b, record_id_12_863b.spans, "__idio_863b"),
    0x18648: makeShell(()=>D.gen[0x18648], 0x18648, quad_params_load_8648.spans, "__idio_8648"),
    0x1867b: makeShell(()=>D.gen[0x1867b], 0x1867b, pair_dist_gate_867b.spans, "__idio_867b"),
    0x101a7: makeShell(()=>D.gen[0x101a7], 0x101a7, script_cmd_81a7.spans, "__idio_81a7"),
    0x101ca: makeShell(()=>D.gen[0x101ca], 0x101ca, cmd_state_assign_81ca.spans, "__idio_101ca"),
    0x101d7: makeShell(()=>D.gen[0x101d7], 0x101d7, script_cmd_81d7.spans, "__idio_81d7"),
    0x10203: makeShell(()=>D.gen[0x10203], 0x10203, script_cmd_8203.spans, "__idio_8203"),
    0x10236: makeShell(()=>D.gen[0x10236], 0x10236, script_cmd_8236.spans, "__idio_8236"),
    0x10279: makeShell(()=>D.gen[0x10279], 0x10279, script_state_gate_8279.spans, "__idio_8279"),
    0x102c2: makeShell(()=>D.gen[0x102c2], 0x102c2, script_swap_delta_82c2.spans, "__idio_82c2"),
    0x102ed: makeShell(()=>D.gen[0x102ed], 0x102ed, script_neg_delta_82ed.spans, "__idio_82ed"),
    0x1030a: makeShell(()=>D.gen[0x1030a], 0x1030a, script_flagset_jsr_830a.spans, "__idio_830a"),
    0x10318: makeShell(()=>D.gen[0x10318], 0x10318, script_state_switch_8318.spans, "__idio_8318"),
    0x10395: makeShell(()=>D.gen[0x10395], 0x10395, script_tail_jsr89b3_8395.spans, "__idio_8395"),
    0x10399: makeShell(()=>D.gen[0x10399], 0x10399, script_clear_ctr_8399.spans, "__idio_8399"),
    0x1039f: makeShell(()=>D.gen[0x1039f], 0x1039f, script_clear_ctr_gated_839f.spans, "__idio_839f"),
    0x103b0: makeShell(()=>D.gen[0x103b0], 0x103b0, script_relocate_83b0.spans, "__idio_83b0"),
    0x10425: makeShell(()=>D.gen[0x10425], 0x10425, cam_delta_build_8425.spans, "__idio_8425"),
    0x10460: makeShell(()=>D.gen[0x10460], 0x10460, pos_bump2_sec_8460.spans, "__idio_8460"),
    0x1046f: makeShell(()=>D.gen[0x1046f], 0x1046f, cam_pair_dist_846f.spans, "__idio_846f"),
    0x18164: makeShell(()=>D.gen[0x18164], 0x18164, slot_pre_state1_8164.spans, "__idio_18164"),
    0x18172: makeShell(()=>D.gen[0x18172], 0x18172, target_gate_stub_8172.spans, "__idio_18172"),
    0x18176: makeShell(()=>D.gen[0x18176], 0x18176, slot_pre_state0_8176.spans, "__idio_18176"),
    0x18183: makeShell(()=>D.gen[0x18183], 0x18183, target_gate_stub_8183.spans, "__idio_18183"),
    0x18187: makeShell(()=>D.gen[0x18187], 0x18187, state4_bit5_gate_8187.spans, "__idio_18187"),
    0x18192: makeShell(()=>D.gen[0x18192], 0x18192, state4_bit2_gate_8192.spans, "__idio_18192"),
    0x18199: makeShell(()=>D.gen[0x18199], 0x18199, state35_classifier_8199.spans, "__idio_18199"),
    0x181b7: makeShell(()=>D.gen[0x181b7], 0x181b7, typepos_table_81b7.spans, "__idio_181b7"),
    0x181ca: makeShell(()=>D.gen[0x181ca], 0x181ca, state_write_table_81ca.spans, "__idio_181ca"),
    0x181df: makeShell(()=>D.gen[0x181df], 0x181df, typepos_mask_81df.spans, "__idio_181df"),
    0x18207: makeShell(()=>D.gen[0x18207], 0x18207, timer80_state_gate_8207.spans, "__idio_18207"),
    0x1822d: makeShell(()=>D.gen[0x1822d], 0x1822d, timer40_state_gate_822d.spans, "__idio_1822d"),
    0x18253: makeShell(()=>D.gen[0x18253], 0x18253, window_state35_8253.spans, "__idio_18253"),
    0x18283: makeShell(()=>D.gen[0x18283], 0x18283, typepos_jsr_stub_8283.spans, "__idio_18283"),
    0x18286: makeShell(()=>D.gen[0x18286], 0x18286, window_state3b_8286.spans, "__idio_18286"),
    0x182cb: makeShell(()=>D.gen[0x182cb], 0x182cb, state4f5x_classifier_82cb.spans, "__idio_182cb"),
    0x182f4: makeShell(()=>D.gen[0x182f4], 0x182f4, rts_lander_82f4.spans, "__idio_182f4"),
    0x192f7: makeShell(()=>D.gen[0x192f7], 0x192f7, slot_stream_spawn_92f7.spans, "__idio_192f7"),
    0x19400: makeShell(()=>D.gen[0x19400], 0x19400, zp4042_neg_scan_9400.spans, "__idio_19400"),
    0x19450: makeShell(()=>D.gen[0x19450], 0x19450, zp3e42_clear_9450.spans, "__idio_19450"),
    0x1945f: makeShell(()=>D.gen[0x1945f], 0x1945f, player_offset_tbl_add_945f.spans, "__idio_1945f"),
    0x1948f: makeShell(()=>D.gen[0x1948f], 0x1948f, stage_flag_guard_948f.spans, "__idio_1948f"),
    0x194a7: makeShell(()=>D.gen[0x194a7], 0x194a7, stage_advance_94a7.spans, "__idio_194a7"),
    0x194fd: makeShell(()=>D.gen[0x194fd], 0x194fd, rts_lander_94fd.spans, "__idio_194fd"),
    0x194fe: makeShell(()=>D.gen[0x194fe], 0x194fe, stage_init_chain_94fe.spans, "__idio_194fe"),
    0x1955a: makeShell(()=>D.gen[0x1955a], 0x1955a, stage_param_ptr_calc_955a.spans, "__idio_1955a"),
    0x1956f: makeShell(()=>D.gen[0x1956f], 0x1956f, stage_param_snapshot_956f.spans, "__idio_1956f"),
    0x19588: makeShell(()=>D.gen[0x19588], 0x19588, dead_slot_mark_9588.spans, "__idio_19588"),
    0x195ad: makeShell(()=>D.gen[0x195ad], 0x195ad, player_spawn_init_95ad.spans, "__idio_195ad"),
    0x19658: makeShell(()=>D.gen[0x19658], 0x19658, pair_midpoint_merge_9658.spans, "__idio_19658"),
    0x19683: makeShell(()=>D.gen[0x19683], 0x19683, grab_pair_service_9683.spans, "__idio_19683"),
    0x1974a: makeShell(()=>D.gen[0x1974a], 0x1974a, grab_target_set_974a.spans, "__idio_1974a"),
    0x19759: makeShell(()=>D.gen[0x19759], 0x19759, slot_param_ptr_load_9759.spans, "__idio_19759"),
    0x19770: makeShell(()=>D.gen[0x19770], 0x19770, grab_attempt_9770.spans, "__idio_19770"),
    0x197eb: makeShell(()=>D.gen[0x197eb], 0x197eb, box_contains_97eb.spans, "__idio_197eb"),
    0x19849: makeShell(()=>D.gen[0x19849], 0x19849, hit_flag_clear_cc_9849.spans, "__idio_19849"),
    0x19851: makeShell(()=>D.gen[0x19851], 0x19851, hit_flag_set_cs_9851.spans, "__idio_19851"),
    0x198b6: makeShell(()=>D.gen[0x198b6], 0x198b6, pair_mode_select_98b6.spans, "__idio_198b6"),
    0x0ae9d: makeShell(()=>D.gen[0x0ae9d], 0x0ae9d, hitvec_noop_ae9d.spans, "__idio_0ae9d"),
    0x0ae9e: makeShell(()=>D.gen[0x0ae9e], 0x0ae9e, hp_sub_from_stream_ae9e.spans, "__idio_0ae9e"),
    0x0aec0: makeShell(()=>D.gen[0x0aec0], 0x0aec0, hp_sub_immediate_aec0.spans, "__idio_0aec0"),
    0x0aeda: makeShell(()=>D.gen[0x0aeda], 0x0aeda, state_neg_or_guard_aeda.spans, "__idio_0aeda"),
    0x0aeeb: makeShell(()=>D.gen[0x0aeeb], 0x0aeeb, state_zero_window_aeeb.spans, "__idio_0aeeb"),
    0x0af2b: makeShell(()=>D.gen[0x0af2b], 0x0af2b, state_pos_neg_branch_af2b.spans, "__idio_0af2b"),
    0x0af63: makeShell(()=>D.gen[0x0af63], 0x0af63, cond_state_pick_af63.spans, "__idio_0af63"),
    0x0af97: makeShell(()=>D.gen[0x0af97], 0x0af97, facing_xor_state_af97.spans, "__idio_0af97"),
    0x0afb5: makeShell(()=>D.gen[0x0afb5], 0x0afb5, state_byte_immediate_afb5.spans, "__idio_0afb5"),
    0x0afc2: makeShell(()=>D.gen[0x0afc2], 0x0afc2, substream_call_by_table_afc2.spans, "__idio_0afc2"),
    0x0b019: makeShell(()=>D.gen[0x0b019], 0x0b019, stream_relocate_nested_b019.spans, "__idio_0b019"),
    0x0b072: makeShell(()=>D.gen[0x0b072], 0x0b072, bcd_slot_score_b072.spans, "__idio_0b072"),
    0x0b08a: makeShell(()=>D.gen[0x0b08a], 0x0b08a, nested_dispatch_b08a.spans, "__idio_0b08a"),
    0x0b096: makeShell(()=>D.gen[0x0b096], 0x0b096, nested_dispatch_offset_b096.spans, "__idio_0b096"),
    0x0b0ab: makeShell(()=>D.gen[0x0b0ab], 0x0b0ab, facing_store_pos_b0ab.spans, "__idio_0b0ab"),
    0x0b0be: makeShell(()=>D.gen[0x0b0be], 0x0b0be, facing_store_neg_b0be.spans, "__idio_0b0be"),
    0x0b0c9: makeShell(()=>D.gen[0x0b0c9], 0x0b0c9, facing_delta_pair_b0c9.spans, "__idio_0b0c9"),
    0x0b0ee: makeShell(()=>D.gen[0x0b0ee], 0x0b0ee, state_if_negative_b0ee.spans, "__idio_0b0ee"),
    0x0b0ff: makeShell(()=>D.gen[0x0b0ff], 0x0b0ff, facing_bump_80_b0ff.spans, "__idio_0b0ff"),
    0x0b10f: makeShell(()=>D.gen[0x0b10f], 0x0b10f, substream_word_call_b10f.spans, "__idio_0b10f"),
    0x0b139: makeShell(()=>D.gen[0x0b139], 0x0b139, stream_advance_tail_b139.spans, "__idio_0b139"),
    0x0b14b: makeShell(()=>D.gen[0x0b14b], 0x0b14b, hit_target_gate_b14b.spans, "__idio_0b14b"),
    0x0bdfb: makeShell(()=>D.gen[0x0bdfb], 0x0bdfb, bcd6_add_packed_bdfb.spans, "__idio_0bdfb"),
    0x0be29: makeShell(()=>D.gen[0x0be29], 0x0be29, bcd_record_latch_be29.spans, "__idio_0be29"),
    0x0be5e: makeShell(()=>D.gen[0x0be5e], 0x0be5e, bcd_digit_add_be5e.spans, "__idio_0be5e"),
    0x1c8ad: makeShell(()=>D.gen[0x1c8ad], 0x1c8ad, record_index_guard_c8ad.spans, "__idio_1c8ad"),
    0x1c997: makeShell(()=>D.gen[0x1c997], 0x1c997, record_ptr_c997.spans, "__idio_1c997"),
    0x0823f: makeShell(()=>D.gen[0x0823f], 0x0823f, slot_restart_rts_823f.spans, "__idio_0823f"),
    0x0825c: makeShell(()=>D.gen[0x0825c], 0x0825c, slot_timer_preset_825c.spans, "__idio_0825c"),
    0x08542: makeShell(()=>D.gen[0x08542], 0x08542, slot_offset_level_8542.spans, "__idio_08542"),
    0x08287: makeShell(()=>D.gen[0x08287], 0x08287, anim_walk_fwd_8287.spans, "__idio_08287"),
    0x082db: makeShell(()=>D.gen[0x082db], 0x082db, anim_clamp34_82db.spans, "__idio_082db"),
    0x082f3: makeShell(()=>D.gen[0x082f3], 0x082f3, anim_walk_back_82f3.spans, "__idio_082f3"),
    0x083ea: makeShell(()=>D.gen[0x083ea], 0x083ea, anim_rts_83ea.spans, "__idio_083ea"),
    0x083eb: makeShell(()=>D.gen[0x083eb], 0x083eb, anim_init_83eb.spans, "__idio_083eb"),
    0x08418: makeShell(()=>D.gen[0x08418], 0x08418, anim_init2_8418.spans, "__idio_08418"),
    0x08445: makeShell(()=>D.gen[0x08445], 0x08445, anim_hop_8445.spans, "__idio_08445"),
    0x0848d: makeShell(()=>D.gen[0x0848d], 0x0848d, anim_tag_848d.spans, "__idio_0848d"),
    0x0836f: makeShell(()=>D.gen[0x0836f], 0x0836f, anim_rts_836f.spans, "__idio_0836f"),
    0x08370: makeShell(()=>D.gen[0x08370], 0x08370, anim_init3_8370.spans, "__idio_08370"),
    0x085a0: makeShell(()=>D.gen[0x085a0], 0x085a0, anim_relay2_85a0.spans, "__idio_085a0"),
    0x085c2: makeShell(()=>D.gen[0x085c2], 0x085c2, anim_opp_gate_85c2.spans, "__idio_085c2"),
    0x085f9: makeShell(()=>D.gen[0x085f9], 0x085f9, anim_relay5_85f9.spans, "__idio_085f9"),
    0x0861f: makeShell(()=>D.gen[0x0861f], 0x0861f, anim_opp_mark_861f.spans, "__idio_0861f"),
    0x186fd: makeShell(()=>D.gen[0x186fd], 0x186fd, slot_flag_c0_86fd.spans, "__idio_186fd"),
    0x18715: makeShell(()=>D.gen[0x18715], 0x18715, flow_neg16_29_8715.spans, "__idio_18715"),
    0x18739: makeShell(()=>D.gen[0x18739], 0x18739, script_nudge_gate_8739.spans, "__idio_18739"),
    0x09ee6: makeShell(()=>D.gen[0x09ee6], 0x09ee6, rts_land_9ee6.spans, "__idio_09ee6"),
    0x0a05f: makeShell(()=>D.gen[0x0a05f], 0x0a05f, rts_land_a05f.spans, "__idio_0a05f"),
    0x0ae20: makeShell(()=>D.gen[0x0ae20], 0x0ae20, rts_land_ae20.spans, "__idio_0ae20"),
    0x144d9: makeShell(()=>D.gen[0x144d9], 0x144d9, slot_ptr_store_84d9.spans, "__idio_144d9"),
    0x144f6: makeShell(()=>D.gen[0x144f6], 0x144f6, slot_ptr_restore_84f6.spans, "__idio_144f6"),
    0x14375: makeShell(()=>D.gen[0x14375], 0x14375, stream_fetch_bcc_8375.spans, "__idio_14375"),
    0x105cd: makeShell(()=>D.gen[0x105cd], 0x105cd, slot_flag_clear_85cd.spans, "__idio_105cd"),
    0x10601: makeShell(()=>D.gen[0x10601], 0x10601, mov_accum_dispatch_8601.spans, "__idio_10601"),
    0x10aab: makeShell(()=>D.gen[0x10aab], 0x10aab, rts_land_8aab.spans, "__idio_10aab"),
    0x10994: makeShell(()=>D.gen[0x10994], 0x10994, velmag_lt16_flag_8994.spans, "__idio_10994"),
    0x109b3: makeShell(()=>D.gen[0x109b3], 0x109b3, mode_state_remap_89b3.spans, "__idio_109b3"),
    0x0bf5b: makeShell(()=>D.gen[0x0bf5b], 0x0bf5b, viewport_window_test_bf5b.spans, "__idio_0bf5b"),
    0x1d142: makeShell(()=>D.gen[0x1d142], 0x1d142, enemy_spawn_sweep_d140.spans, "__idio_1d142"),
    0x1d1d9: makeShell(()=>D.gen[0x1d1d9], 0x1d1d9, spawn_pair_gate_d1d9.spans, "__idio_1d1d9"),
    0x1d1ff: makeShell(()=>D.gen[0x1d1ff], 0x1d1ff, spawn_origin_prep_d1ff.spans, "__idio_1d1ff"),
    0x1d2a7: makeShell(()=>D.gen[0x1d2a7], 0x1d2a7, spawn_record_clip_d2a7.spans, "__idio_1d2a7"),
    0x1d420: makeShell(()=>D.gen[0x1d420], 0x1d420, motion_dispatch_d420.spans, "__idio_1d420"),
    0x1d466: makeShell(()=>D.gen[0x1d466], 0x1d466, motion_arm_copy_d466.spans, "__idio_1d466"),
    0x1d47f: makeShell(()=>D.gen[0x1d47f], 0x1d47f, motion_arm_abs_off_d47f.spans, "__idio_1d47f"),
    0x1d4ac: makeShell(()=>D.gen[0x1d4ac], 0x1d4ac, motion_arm_diff_d4ac.spans, "__idio_1d4ac"),
    0x1d4d9: makeShell(()=>D.gen[0x1d4d9], 0x1d4d9, motion_arm_set_anchor_d4d9.spans, "__idio_1d4d9"),
    0x1d4e7: makeShell(()=>D.gen[0x1d4e7], 0x1d4e7, motion_arm_vel_sub_d4e7.spans, "__idio_1d4e7"),
    0x1d515: makeShell(()=>D.gen[0x1d515], 0x1d515, motion_arm_two_offsets_d515.spans, "__idio_1d515"),
    0x1d538: makeShell(()=>D.gen[0x1d538], 0x1d538, motion_arm_sub_d538.spans, "__idio_1d538"),
    0x1d555: makeShell(()=>D.gen[0x1d555], 0x1d555, motion_arm_swap_diff_d555.spans, "__idio_1d555"),
    0x1d578: makeShell(()=>D.gen[0x1d578], 0x1d578, motion_arm_set_b_rts_d578.spans, "__idio_1d578"),
    0x1d584: makeShell(()=>D.gen[0x1d584], 0x1d584, motion_arm_set_ba_d584.spans, "__idio_1d584"),
    0x1d59d: makeShell(()=>D.gen[0x1d59d], 0x1d59d, motion_next_d59d.spans, "__idio_1d59d"),
    0x1d679: makeShell(()=>D.gen[0x1d679], 0x1d679, dist_sq_pair_d679.spans, "__idio_1d679"),
    0x1d699: makeShell(()=>D.gen[0x1d699], 0x1d699, square8_to16_d699.spans, "__idio_1d699"),
  });
const D=module.exports;
