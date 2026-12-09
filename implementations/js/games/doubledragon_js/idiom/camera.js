"use strict";
/* idiom 域模块（G2 地道层）— camera：视口/相机滚动度量。 */
const {makeShell, makeDomain}=require("./shell.js");

// —— 相机滚动度量（$DEDA，b176 对照 ph$1DEDA-$1DFAC 全 span 通读重写）——
// 运行时实锤调用点仅两处（predprobe/fetch 复核，95-bin 全部抽样带零遗漏）：
//   ① 跳板 phys$1DA47（JSR $DEDA+RTS，本批自 player_pos_orchestrate 尾 span
//      拆出独立例程 far_trampoline_deda_da47；热图 482 万 fetch，经 far 目标派发进入）；
//   ② 主帧链 phys$1EDAB（JSR $DEDA，前一条即已证 JSR $D9F3 玩家定位编排）。
// 1) 基线：$E7←$00D0（勘正旧注"视口右缘偏移预置"措辞——$EF 只是固定偏置常数，
//    几何含义未证）；$29:$2A=$00D2:$00D3+$EF；$2B:$2C/$2F/$30 清零。
// 2) 第一组内联长除（与 math.div16_by_240 同骨架的独立克隆，非共用体——勘正
//    旧注"镜像实例"暗示的复用关系）：9 轮 {$2C:$2A−$00F0 试减，bcs 保留否则
//    回滚；ROL $2F 收商位；ASL/ROL/ROL 左移 $29/$2A/$2C}；收尾 LSR/ROR 归一。
//    $E6=$EF−$2A（余数补偿量）、$3A=(($2F&1)<<1)^$02（勿称"奇偶"，是 bit0 映射到
//    {2,0} 两值）。$30 全程未读写（仅初始化，Preserve Uncertainty）。
// 3) $F4==2：$19:$1A=$00D0:$00D1−$00F5:$00F6 → $0664←$19；
//    $1B:$1C=$00D2:$00D3−$00F6（旧注"$00F5/$00F6"笼统，实为 X 轴减 $F5、
//    Y 轴减 $F6 的混排，动机未证）→ 第二组同构内联长除（$29:$2A=$1B:$1C+$EF）
//    → $0665=$EF−余数、$0666=同式 $3A。$F4≠2 支 BNE $DFAC 直达 RTS。
// 语义层级：视口坐标→屏幕页/列度量；变量名 scroll/metrics 系早期起名，
// 消费方 $E6/$3A/$0664-$0666 的下游语义以各自例程 doc 为准。
const camera_scroll_metrics = {
  name: "camera_scroll_metrics",
  entryPhys: 0x1deda,
  spans: [[0x1deda, 0x1dfad]],
  doc: "视口坐标两组内联 /240 长除：$E6=$EF−余数、$3A=商 bit0 映射；$F4==2 时对 $00F5/$00F6 增量做第二组除法得 $0665/$0666，$0664=增量低字节。仅经跳板 $DA47 与主帧链 $EDAB 两处进入。",
};

// $D96D：滚动提交。$E9&=$FC 后 OR $0663（nametable 选择位）回写；读 $2002
// 清写锁存；$0662→$2005、$0661→$2005（两次细滚动写）；$E9→$2000；若 $F4==2
// （双缓冲滚动模式）再 $2006←#$22、#$80 指向缓冲 B nametable。RTS。
// $D99B 为兄弟变体（OR $0669），双带无执行痕迹，不入本批。
const scroll_commit_d96d = {
  name: "scroll_commit_d96d",
  entryPhys: 0x1d96d,
  spans: [[0x1d96d, 0x1d99b]],
  doc: "$E9&=$FC|$0663→$2000；先读 $2002 锁存复位，再 $0662→$2005（X 滚动相）→$0661→$2005（Y 滚动相）（b196 勘旧注 $0662/$0661 记反）；$F4==2 时 $2006←#$22,#$80 指向 $2280。",
};

// $DE34：相机跟随误差收敛。$2D:$2E,y=$D4:$D5,y−$29:$2A,y（带 Y 索引，
// PHP 存原始符号、负则就地取反成 |误差|）；|误差|=0 或 <$08 → 不动 $29:$2A
// 直汇 $DEA5 早退尾；否则按 PHP 原始符号两路非对称直补：原始误差<0（目标
// 在前）$29:$2A←$D4:$D5+3（$DE80 恒执行，旧注"$DE7A/$DE7C 判定"不实——
// $DE7A 是 cmp 落点分支标签）；原始误差≥0 $29:$2A←$D4:$D5−3（$DE94 起）——
// b193 对句勘正旧注"+3 直补"笼统只记一路。
// 例程内 PHP/PLP 成对，出 span 仅经 $DEA5 尾或 $DEA2 落穿。
const cam_follow_delta_de34 = {
  name: "cam_follow_delta_de34",
  entryPhys: 0x1de34,
  spans: [[0x1de34, 0x1dea5]],
  doc: "$2D:$2E,y=|误差|（就地取反）；0/<$08 不动直汇 $DEA5 早退尾；否则误差<0→$29:$2A←$D4:$D5+3、≥0→−3 非对称直补（b193 勘正只记 +3 一路）；PHP/PLP 例程内配对。",
};
// $DEA5：PLA+RTS——$DE34 的共享早退尾（弹掉 PHP 压入的标志字节回原调用者；
// 两万帧约 3.8 万次）。
const pop_rts_dea5 = {
  name: "pop_rts_dea5",
  entryPhys: 0x1dea5,
  spans: [[0x1dea5, 0x1dea7]],
  doc: "PLA+RTS——已证 cam_follow_delta_de34 的共享早退尾（弹掉 $DE47 PHP 压入的标志字节后 RTS 回原 "
      + "调用者）。入口全在该 span 内：BEQ@$DE73、BPL@$DE7A、JMP@$DE91（全 PRG 无 JSR 站点）。"
      + "b210 逐句对拍全符（PHP 配对已核）。",
};

// —— 第二十九批（2026-12-02）：bank7 $C160/$C3D0 视口基准差对（$C14E 帧服务 JSR 正主） ——
// bank7 $C160：LDA #$30 JSR $E2E6；CS→JMP $C325 出界；CC/落穿 $C16A：
// $29:$2A=($00D0:$00D1)+4；$29 AND #$F8 SEC SBC $00D8 →$19，$2A SBC $00D9→$1A；
// $1A|$19 非零出界续跑 $C191，零 JMP $C325。
const cam_x_base_gate_c160 = {
  name: "cam_x_base_gate_c160",
  entryPhys: 0x1c160,
  spans: [[0x1c160, 0x1c191]],
  doc: "X 基准差：#$30 JSR $E2E6 CS→JMP $C325；否则 $29:$2A=$00D0:$00D1+4，低字节 AND #$F8（高字节不掩，b198 勘 &$F8F8）SEC −$00D8:$00D9→$19/$1A；零→JMP $C325，非零落穿 $C191 续跑。",
};
// bank7 $C3D0：同族 Y 轴。LDA #$30 JSR $E2E6；CS→JMP 已证 $C595；CC/落穿 $C3DA：
// $00D2 AND #$F8 SEC SBC $00DA→$19；$00D3 SBC $00DB→$1A；非零出界 $C3F4，零 JMP 已证 $C595。
const cam_y_base_gate_c3d0 = {
  name: "cam_y_base_gate_c3d0",
  entryPhys: 0x1c3d0,
  spans: [[0x1c3d0, 0x1c3f4]],
  doc: "Y 基准差：$30 JSR $E2E6 CS→JMP 已证 $C595；否则 $00D2:03&$F8−$00DA:0DB→$19/$1A，零则 JMP 已证 $C595。",
};

// —— 第九十九批（2026-12-04）：bank7 $C3F4 Y 轴步进+影层发射体(cam_y_base_gate_c3d0 预告冷支) ——
const cam_scroll_emit_c3f4 = {
  name: "cam_scroll_emit_c3f4",
  entryPhys: 0x1c3f4,
  spans: [[0x1c3f4, 0x1c595]],
  doc: "Y 步进发射体：$1A bit7 定正负——+8/-8 更新 $00DA:$00DB(写回)+($2B,$2C) 加 " +
       "#$FFEF/$0030→($2F,$30)；汇合 $C449：$29:$2A=$00D8:$00D9，JSR 已证 $C8AD，" +
       "读 ($29),4/#$05 对 $049C 变更检测(变→写 $049C-$049F+JSR 已证 $FEC4)；$27/#$20" +
       "−$00D8>>2、双环 JSR 已证 $C326 逐列取字→$04B1,X 精灵流($05BC 游标，行宽 $24 " +
       "经 JSR 已证 $FF2D far 读)；尾 $28 支再发一行(表 $C835/$C871,Y=$25 出 span 注" +
       "记)后 RTS(=$C595 已证 rts_lander_c325 邻站，尾站内收)。入口=已证 cam_y_base_" +
       "gate_c3d0 span 内 bne/JMP 站 $C3EF/$C3F1(ev3/ev2)。cold。",
};
// —— 第一百批（2026-12-04）：bank15 PPU 提交影子族(ev2 JSR 站，主帧服务) ——
// $D99B 与已证 scroll_commit_d96d 同构(变量集 $0667/$0668/$0669)，独立例程；窗内
// $D9E2 子程无静态调用方=死岛随 span 吸收(全 ROM JSR/JMP 扫描零命中)。
const scroll_commit_alt2_d99b = {
  name: "scroll_commit_alt2_d99b",
  entryPhys: 0x1d99b,
  spans: [[0x1d99b, 0x1d9b9], [0x1d9e2, 0x1d9f3]],
  doc: "PPU 提交影子变体2：$E9&=$FC|$0669；$2002 回读后 $2005←$0667,$0668，$2000←$E9，" +
       "RTS。$D9B9=同窗独立例程 scroll_latch_shadow_d9b9(b126b 勘正：不再吞入)；" +
       "$D9E2($D0-$D3 清零+JSR $D9F3)无静态调用方=死岛，第二段 span 吸收。" +
       "入口=已证 interrupts span 内 JSR 站 $EBE6→$D99B(ev2)。cold。",
};
const scroll_latch_shadow_d9b9 = {
  name: "scroll_latch_shadow_d9b9",
  entryPhys: 0x1d9b9,
  spans: [[0x1d9b9, 0x1d9e2]],
  doc: "影子锁存：$0663←$3A、$0661/$0662←$E6/$E7；$00F4==2 时 $0667/$0668/$0669←" +
       "$0664/$0665/$0666(提交影子级联)，RTS。入口=已证 main_frame_loop_ed88 span 内 " +
       "JSR 站 $EDD0(ev2)。cold。",
};
// —— 第三十三批（2026-12-02）：bank7 $DD8D/$DD0B 视口钳位对（$DA41/$DD01 帧服务 JSR 对） ——
// $DD8D：视口坐标对 ($D0:$D1)/($D2:$D3) 对 RAM 界值四元组钳位。
//   块1 $DD8D：$D0:$D1−$04A8:$04A9，BCS 跳块2；且 $D0:$D1<$D4:$D5 → $D0:$D1←下界。
//   块2 $DDB7：$04AA:$04AB−$D0:$D1，BCS 跳块3；且 $D4:$D5<$D0:$D1 → $D0:$D1←上界。
//   块3 $DDE1：$D2:$D3 对 $04AC:$04AD 同块1（守卫对 $D6:$D7）。
//   块4 $DE0B：$04AE:$04AF−$D2:$D3，BCS→$DE33 RTS；否则算 $D6:$D7−$D2:$D3（仅置
//   标志不判定）后无条件 $D2:$D3←上界。$DE33 RTS；$DE34 起已证 cam_follow_delta_de34。
const cam_view_bounds_clamp_dd8d = {
  name: "cam_view_bounds_clamp_dd8d",
  entryPhys: 0x1dd8d,
  spans: [[0x1dd8d, 0x1de34]],
  doc: "$D0:$D1/$D2:$D3 对 $04A8-$04AF 四界钳位，内层守卫对 $D4:$D5/$D6:$D7；块4 超上界无条件覆写。RTS $DE33。",
};
// $DD0B：$19←$04B0 后按位 LSR 门控的四段交叉钳位（BCS=该位置 1 跳过）：
//   bit0 清且 $D4:$D5<$D0:$D1 → $D0:$D1←$D4:$D5；bit1 清且 $D0:$D1<$D4:$D5 → 同写；
//   bit2 清且 $D6:$D7<$D2:$D3 → $D2:$D3←$D6:$D7；bit3 清且 $D2:$D3<$D6:$D7 → 同写。
//   出口 $DD8C RTS；出口时 $19=$04B0>>4（LSR 四次）。调用点 $DA44/$DD04（$DD8D 之后）。
const cam_pair_cond_clamp_dd0b = {
  name: "cam_pair_cond_clamp_dd0b",
  entryPhys: 0x1dd0b,
  spans: [[0x1dd0b, 0x1dd8d]],
  doc: "$04B0 按位门控 ($D0:$D1,$D2:$D3) 向 ($D4:$D5,$D6:$D7) 取 min/max 钳位四段；RTS $DD8C。",
};

// —— 第三十五批（2026-12-02）：$C325 RTS 落点 + $DC3E X→Y 归一小尾 ——
// $C325：单指令 RTS——29 批 cam_x_base_gate_c160 两路 JMP 出口落点（16.8k/2 万帧）。
const rts_lander_c325 = {
  name: "rts_lander_c325",
  entryPhys: 0x1c325,
  spans: [[0x1c325, 0x1c326]],
  doc: "RTS——cam_x_base_gate_c160 的 CS/零两路 JMP 汇聚落点。",
};
// $DC3E：TXA LSR TAY RTS。$DC34 CPX#3 判定族收尾，三入口（b234 勘：旧注双入口低计，漏 BCC@$DC3A）：
// 把 X(0/1) 右移成 0 送 Y。无静态 JSR 点。lg 带 4559 访问。
const x_half_to_y_dc3e = {
  name: "x_half_to_y_dc3e",
  entryPhys: 0x1dc3e,
  spans: [[0x1dc3e, 0x1dc42]],
  doc: "TXA LSR A TAY RTS——$DC34 CPX#3 判定族的收尾小尾，Y=X>>1——勘：头注『双入口』低计，实三入口："
      + "BNE@$DC36(d0 06)/BCC@$DC3A(90 02)/$DC3C LDX#$01(a2 01) 落穿，逐字节字确。无静态 JSR 点。b234 勘。",
};

// —— 第三十八批（2026-12-02）：bank7 $DB3A/$DBE9 实体↔视口度量族（$DAxx 已证兄弟的正面） ——
// $DB3A（JSR 点 $DA1A＝entities:player_pos_substream）：$FC:$FD = ($77:$80)−($78:$81)
//   双字节差；BPL 跳过则 JSR $DBA3 取补。$FD==0 且 $FC<$7E → JSR $DBB5 + JSR $DA4B
//   后 JMP $DB62；否则兄弟入口 $DB5F：JSR $DAD8（已证 copy_d0_to_29）后落穿 $DB62。
const cam_entity_screen_delta_db3a = {
  name: "cam_entity_screen_delta_db3a",
  entryPhys: 0x1db3a,
  spans: [[0x1db3a, 0x1db5f]],
  doc: "$FC:$FD=($77:$80)−($78:$81)（小端 16 位减，SEC 首减/续减承借位，字节序 $77−$78→$FC、$80−$81−borrow→"
      + "$FD）；BMI→JSR 已证 $DBA3 取补（BPL 跳过）；$FD==0 ∧ $FC<$7E→JSR cam_delta_slot_scan_dbb5+JSR "
      + "$DA4B 后 JMP cam_target_accumulate_db62；否则（$FD≠0 ∨ $FC≥$7E）BNE/BCS 落兄弟入口 $DB5F：JSR 已证 "
      + "copy_d0_to_29($DAD8) 后落穿 $DB62。入口=JSR 点 $DA1A∈entities:player_pos_substream（头注复确）。"
      + "体逐字节合。b230 全符。",
};
// $DB62（$DB5C JMP 进入，另有 $DB8E/$DB9F 兄弟入口）：双对象坐标和
//   $FC:$FD = ($92+$AD, $9B+$B6)，$FE:$FF = ($93+$AE, $9C+$B7)，
//   $FC:$FD −= $FE:$FF；负则 JSR $DBA3；$FD==0 且 $FC<$3E → JSR $DBE9 + JSR $DA8B → RTS $DB9E；
//   $DB9F 兄弟入口 = JSR $DAE1（已证 copy_d2_to_2b）+ RTS $DBA2。
const cam_target_accumulate_db62 = {
  name: "cam_target_accumulate_db62",
  entryPhys: 0x1db62,
  spans: [[0x1db62, 0x1dba3]],
  doc: "双对象坐标和之差→$FC:$FD：$FC=$92+$AD、$FD=$9B+$B6（逐字节 8 位非级联加），$FE:$FF=$93+$AE/$9C+$B7；"
      + "$FC:$FD=$FE:$FF−$FC:$FD（16 位减）；负（BMI@$DB89 取）→JSR $DBA3；$FD==0 ∧ $FC<$3E → JSR $DBE9＋"
      + "JSR $DA8B→RTS@$DB9E；$DB9F 兄弟段=JSR $DAE1（已证 copy_d2_to_2b）＋RTS@$DBA2。入口=JMP $DB62@$DB5C "
      + "恰 1 站∈cam_entity_screen_delta_db3a；$DB8E/$DB9F 系体内分支落点（BPL/BNE/BCS），无外部静态站"
      + "（b226 复确，头注『兄弟入口』据此细化）。b226 全符。",
};
// $DBA3：$FC:$FD 双字节二进制补码取负（EOR#$FF; CLC; ADC#1 / ADC#0）。
//   JSR 点 $DB49/$DB8B（均在上述两例程内）。
const negate16_fc_fd_dba3 = {
  name: "negate16_fc_fd_dba3",
  entryPhys: 0x1dba3,
  spans: [[0x1dba3, 0x1dbb5]],
  doc: "$FC:$FD 16 位二进制取补（EOR#$FF+CLC/ADC#$01，高字节 ADC#$00）；JSR 恰 2 站 $DB49/$DB8B 字确。"
      + "RTS $DBB4。体逐字节合。b235 全符。",
};
// $DBB5（JSR 点 $DB56）：$FC=$77−$D0、$FD=~$FC、$FE=$78−$D0、$FF=~$FE（四候选字节）；
//   X=#3 起做 LDA $FC,x / CMP#$40 / BCC 命中，未中 DEX+BPL 回环；命中 → LDY#$00 RTS $DBD8。
//   兄弟入口 $DBD9：CPX#$02 BCC 尾，否则 DEX DEX CMP $FC,x / BCS 则 INX INX，
//   汇已证 entities:x2_pair_advance_dbe3（$DBE3 $DBE5 TXA LSR TAY RTS，Y=X>>1）——
//   故 span 止 $DBE3 让位。
const cam_delta_slot_scan_dbb5 = {
  name: "cam_delta_slot_scan_dbb5",
  entryPhys: 0x1dbb5,
  spans: [[0x1dbb5, 0x1dbe3]],
  doc: "四候选字节 $FC=$77−$D0/$FD=~$FC/$FE=$78−$D0/$FF=~$FE（EOR#$FF 反值置奇字节，与 cam_slot_limit_clamp_dbe9 "
      + "b228 勘同构互证）；X=#$03 起 LDA $FC,x CMP#$40 BCC→命中 $DBD9，未中 DEX/BPL 下探，穷尽→LDY#$00 RTS；"
      + "兄弟入口 $DBD9：CPX#$02 BCC 尾，否则 DEX DEX CMP $FC,x/BCS 尾，汇已证 entities:x2_pair_advance_dbe3"
      + "（span 止 $DBE3 让位）。体逐字节合。b230 全符。",
};
// $DBE9（JSR 点 $DB98）：$FC=~((($92+$AD)−$D2))、$FE=~((($93+$AE)−$D2))；
//   X=#2 起在 $FC,x 上做 #$60/#$50 阈值与 $FA,x 比较的槽折算网
//   （$DC07/$DC16/$DC23/$DC25/$DC34 五个分支入口，$DC13/$DC31 回环 $DC07/$DC25）；
//   出口全部落穿已证 x_half_to_y_dc3e（$DC3E TXA LSR TAY RTS）。
const cam_slot_limit_clamp_dbe9 = {
  name: "cam_slot_limit_clamp_dbe9",
  entryPhys: 0x1dbe9,
  spans: [[0x1dbe9, 0x1dc3e]],
  doc: "两组 ($92+$AD)/($93+$AE) 各 SEC 减 $D2：原差→$FC/$FE、EOR#$FF 反值→$FD/$FF——勘：头注『$FC=~(...)/"
      + "$FE=~(...)』把反值错置偶字节（实奇字节 $FD/$FF 持反值）；X=#$02 起 $FC,x 做 #$60/$#$50 阈值与 $FA,x"
      + " 折算网（五分支入口 $DC07/$DC16/$DC23/$DC25/$DC34、$DC13/$DC31 回环），出口含 $DC20/$DC3C 腿全落 "
      + "已证 x_half_to_y_dc3e（JMP 或落穿）。入口=JSR 恰 1 站 $DB98∈cam_target_accumulate_db62。b228 勘。",
};


// —— 第五十七批（2026-12-03）：dock C 窗口 $C000 页记录族三连 + $C006 跳板 ——
// $C191：相机前进记录装载对（入口=已证 cam_x_base_gate_c160 span 尾 $C18C BCC
// 正径，2 万帧 64 次）。$1A 负或 CC 走正向：$29:$2A/$2F:$30←$00D8:$00D9 快照、
// $00D8:$00D9+=8、$1A←$00D8、$2A/$30+=1；BMI 负向：同快照、$00D8:$00D9−=8。
// 两路汇 $C1D9：$2B:$2C←$00DA:$00DB−$11(=$EF+$00 借位形)，JSR 已证 $C8AD，
// 记录 ($29),X 第 #$04 项→$048F、第 #$05 项与 $049C 比较，相等 $C213 出 span，
// 否则写 $049C-$049F 四字节并 JSR 已证 $FEC4（span 止 $C213，由同批
// scroll_record_tail_c213 接应，链式带内证据）。
const cam_advance_record_c191 = {
  name: "cam_advance_record_c191",
  entryPhys: 0x1c191,
  spans: [[0x1c191, 0x1c213]],
  doc: "相机前进记录装载对：入口=cam_x_base_gate_c160 尾 BNE@$C18C（d0 03，C 承 SBC $00D9——勘：头注『$C18C BCC』"
      + "支型误书 BCC 实 BNE）。$C191 BCC $C1BE：C=0→负向径（$29:$2A/$2F:$30←$00D8:$00D9 快照、$1A←$00D8、"
      + "$00D8:$00D9−=8）——勘：头注『CC 走正向』向反，CC 实走 −8 负向；正向径须 C=1 ∧ $1A(BIT/BMI)非负："
      + "快照+=$00D8:$00D9+=8、$1A←$00D8、$2A/$30←快照+1 后 JMP $C1D9。汇 $C1D9：$2B:$2C←$00DA:$00DB−$11"
      + "(ADC#$EF 借位形)、JSR 已证 $C8AD；($29),4→$048F、($29),5 与 $049C 脏比较：相等→$C213 出span（由 "
      + "scroll_record_tail_c213 接应），不等→写 $049C-$049F 四字节+JSR 已证 $FEC4。全身体逐字节合。b230 勘。",
};
// $C213：$C191 的记录尾续段（入口=$C1F9 beq $C213 与 $C210 JSR $FEC4 落穿，
// 两入口均在 C191 span 带内）。$2B:$2C←$00DA:$00DB，JSR 已证 $C394 行几何；
// $1A LSR×3；$05 bit0 选表偏置（Y=$04 或 $04+$1E）入 $C234：$C871/$C835,Y 加
// 基址成 $2B:$2C，四字节头 lo/hi/#$04/$27 写 $04B1,X，JSR 已证 $FF2D；内环
// $C273 JSR 已证 $C326 attr 合并 + ($2B),X 逐字节拷贝（dec $27 回边）；
// $C2A0 $28 非零续 $C2A5 二段（$29:$2A←$2F:$30、$2B:$2C←$00DA:$00DB、JSR $C8AD、
// $05 bit0 选 #$3B/#$1D 表项重发 4 字节头，$C2FD 环 JSR $C326 拷贝 dec $28）；
// $28 零经 JMP 已证 $C325 RTS。尾 $C322 stx $05BC 写回游标落穿 rts_lander_c325。
// 热 $C27E（$C326 返点）6111 次/2 万帧。
const scroll_record_tail_c213 = {
  name: "scroll_record_tail_c213",
  entryPhys: 0x1c213,
  spans: [[0x1c213, 0x1c325]],
  doc: "$C191 记录尾续段（入口双字节确：$C1F9 F0 18 BEQ→$C213〔CMP $049C 未取〕与 $C210 JSR $FEC4 落穿，"
      + "两站均在已证 cam_advance_record_c191 span 内）。$2B:$2C←$00DA:$00DB，JSR $C394 行几何；"
      + "$1A LSR×3（$C220-25 字节确）；$05 bit0 选表偏置（Y=$04 或 $04+$1E）入 $C234：$C871/$C835,Y "
      + "加基址成 $2B:$2C，四字节头 hi/lo/#$04/$27 写 $04B1,X（b216 勘：旧注 lo/hi 序反，$C246 先落 "
      + "$2C=高），JSR $FF2D；内环 $C273 JSR $C326 attr 合并 + ($2B),X 逐字节拷贝（dec $27 回边）；"
      + "$C2A0 $28 非零续 $C2A5 二段（$29:$2A←$2F:$30、$2B:$2C←$00DA:$00DB、JSR $C8AD、$05 bit0 选 "
      + "#$3B/#$1D 表项〔$C2BA/$C2C2 字节确〕重发 4 字节头，$C2FD 环 JSR $C326 拷贝 dec $28）；"
      + "$28 零经 JMP $C325 RTS。尾 $C322 STX $05BC 写回游标落穿 rts_lander_c325（字节确）。span 内 "
      + "JSR 集计 $C394×1/$C8AD×1/$FF2D×1/$C326×2 与本注全合。热 $C27E（$C326 返点）6111 次/2 万帧。b216 勘。",
};

// —— 第五十八批（2026-12-03）：E 窗口 $F49F/$F51F/$F611 滚动方向服务三连 ——
// $F49F：$35 bit5 门；$E0 逐位测——bit2/bit3→JSR $F54E($0434 ±)，bit4→JSR $F56E($0435 增)，
// bit0/bit1 发射块系死壳（LDY #$80+BNE 恒跳抢跳，b222 勘）；汇 $F519 LDA #$49 JSR $FC20；
// 本员尾=$F51E RTS（$F54D 属 vsync 员）。入口=已证 JSR@$EB83(帧服务，scr 带热 2165×)。
const scroll_dir_service_f49f = {
  name: "scroll_dir_service_f49f",
  entryPhys: 0x1f49f,
  spans: [[0x1f49f, 0x1f51f]],
  doc: "$35 bit5 门（BEQ→$F51E RTS）；$E0 LSR 逐位测——b222 勘：旧注『逐位→$F56E/$F54E 发射+计数 ±』不实："
      + "bit0/bit1 发射块（$F4AE/$F4C7）系静态死壳，前置 LDY #$80+BNE 恒跳抢跳、仅余 Y=#$80 预置副作用（影响"
      + "后续发射 Y 参）；真发射=bit2/bit3→JSR $F54E（$0434 ±1、界查 CPX #2/BEQ，bit3 $0434==0 提前 $F51E "
      + "RTS 不出记录）+ bit4(#$20)→JSR $F56E（$0435 增、≥#3 清零回绕）；汇 $F519 LDA #$49 JSR $FC20 各路皆至"
      + "（提前 RTS 路除外）；本员尾=$F51E RTS（旧注『$F51E/$F54D 双尾』之 $F54D 属 scroll_vsync_emit_f51f，"
      + "勘）。入口=JSR 恰 1 站 $EB83（已证帧服务，2165× 观察保留）。b222 勘。",
};
// $F51F：$35 bit5 门；$04A5 bit4 置→$FF/#$80 对、清→$00 对，经 $F54E+$F56E 成对发射（$FC 支死壳，b222 勘）。
const scroll_vsync_emit_f51f = {
  name: "scroll_vsync_emit_f51f",
  entryPhys: 0x1f51f,
  spans: [[0x1f51f, 0x1f54e]],
  doc: "$35 bit5 门（BEQ→$F54D RTS）；$04A5 bit4 置→A=#$FF/Y=#$80 对 JSR $F54E+JSR $F56E；清→$F543 A=#$00 "
      + "对（全字节确）。b222 勘：旧注『bit4 选 $FF/#$80 或 $00』涉歧——每支前置 LDA #$FC 分支（$F532/$F53D）均"
      + "静态死壳（$F530/$F53B BNE 恒跳抢跳），$FF/$80 与 $FC 之间无选择性，bit4 置必发 $FF/#$80；尾 RTS $F54D。"
      + "入口=JSR 恰 1 站 $EB86（scr 带 2165× 保留）。b222 勘。",
};
// $F611：scroll_commit_d96d 同族变体（$2006 落点 #$2A80；$0662 而非 $0661）。
// 入口=未证宿主 JSR@$ECC9(静态唯一站点；五带冷——五十三批"静态调用点+界内跳
// 证据式"先例)。
const scroll_commit_alt_f611 = {
  name: "scroll_commit_alt_f611",
  entryPhys: 0x1f611,
  spans: [[0x1f611, 0x1f638]],
  doc: "$E9&=$FC|$0663；$0662+#$F0 写 $2005；$2006=#$2A80——d96d 的 B 屏同族提交。入口=未证宿主 JSR@$ECC9(冷，静态站点)。",
};


// —— 第九十二批（2026-12-04）：$DB5F 分支落点 ——
const cam_copy_then_accum_db5f = {
  name: "cam_copy_then_accum_db5f",
  entryPhys: 0x1db5f,
  spans: [[0x1db5f, 0x1db62]],
  doc: "JSR $DAD8(已证 copy_d0_to_29) 后落穿已证 cam_target_accumulate_db62。"
      + "入口=已证 cam_entity_screen_delta_db3a span 内 BNE@$DB4E/BCS@$DB54 落点"
      + "(四带 heat 1654；shell 内部转移塌缩先例 b58)。",
};

module.exports = makeDomain("camera", [camera_scroll_metrics, scroll_commit_d96d,
  cam_follow_delta_de34, pop_rts_dea5, cam_x_base_gate_c160, cam_y_base_gate_c3d0,
  cam_scroll_emit_c3f4,
  scroll_commit_alt2_d99b, scroll_latch_shadow_d9b9,
  cam_view_bounds_clamp_dd8d, cam_pair_cond_clamp_dd0b,
  rts_lander_c325, x_half_to_y_dc3e,
  cam_entity_screen_delta_db3a, cam_target_accumulate_db62,
  negate16_fc_fd_dba3, cam_delta_slot_scan_dbb5, cam_slot_limit_clamp_dbe9,
  cam_advance_record_c191, scroll_record_tail_c213,
  scroll_dir_service_f49f, scroll_vsync_emit_f51f, scroll_commit_alt_f611,
  cam_copy_then_accum_db5f],
  {
    0x1deda: makeShell(()=>CM.gen[0x1deda], 0x1deda, camera_scroll_metrics.spans, "__idio_deda"),
    0x1d96d: makeShell(()=>CM.gen[0x1d96d], 0x1d96d, scroll_commit_d96d.spans, "__idio_d96d"),
    0x1de34: makeShell(()=>CM.gen[0x1de34], 0x1de34, cam_follow_delta_de34.spans, "__idio_de34"),
    0x1dea5: makeShell(()=>CM.gen[0x1dea5], 0x1dea5, pop_rts_dea5.spans, "__idio_dea5"),
    0x1c160: makeShell(()=>CM.gen[0x1c160], 0x1c160, cam_x_base_gate_c160.spans, "__idio_c160"),
    0x1c3d0: makeShell(()=>CM.gen[0x1c3d0], 0x1c3d0, cam_y_base_gate_c3d0.spans, "__idio_c3d0"),
    0x1c3f4: makeShell(()=>CM.gen[0x1c3f4], 0x1c3f4, cam_scroll_emit_c3f4.spans, "__idio_c3f4"),
    0x1d99b: makeShell(()=>CM.gen[0x1d99b], 0x1d99b, scroll_commit_alt2_d99b.spans, "__idio_d99b"),
    0x1d9b9: makeShell(()=>CM.gen[0x1d9b9], 0x1d9b9, scroll_latch_shadow_d9b9.spans, "__idio_d9b9"),
    0x1dd8d: makeShell(()=>CM.gen[0x1dd8d], 0x1dd8d, cam_view_bounds_clamp_dd8d.spans, "__idio_dd8d"),
    0x1dd0b: makeShell(()=>CM.gen[0x1dd0b], 0x1dd0b, cam_pair_cond_clamp_dd0b.spans, "__idio_dd0b"),
    0x1c325: makeShell(()=>CM.gen[0x1c325], 0x1c325, rts_lander_c325.spans, "__idio_c325"),
    0x1dc3e: makeShell(()=>CM.gen[0x1dc3e], 0x1dc3e, x_half_to_y_dc3e.spans, "__idio_dc3e"),
    0x1db3a: makeShell(()=>CM.gen[0x1db3a], 0x1db3a, cam_entity_screen_delta_db3a.spans, "__idio_db3a"),
    0x1db62: makeShell(()=>CM.gen[0x1db62], 0x1db62, cam_target_accumulate_db62.spans, "__idio_db62"),
    0x1dba3: makeShell(()=>CM.gen[0x1dba3], 0x1dba3, negate16_fc_fd_dba3.spans, "__idio_dba3"),
    0x1dbb5: makeShell(()=>CM.gen[0x1dbb5], 0x1dbb5, cam_delta_slot_scan_dbb5.spans, "__idio_dbb5"),
    0x1dbe9: makeShell(()=>CM.gen[0x1dbe9], 0x1dbe9, cam_slot_limit_clamp_dbe9.spans, "__idio_dbe9"),
    0x1c191: makeShell(()=>CM.gen[0x1c191], 0x1c191, cam_advance_record_c191.spans, "__idio_c191"),
    0x1c213: makeShell(()=>CM.gen[0x1c213], 0x1c213, scroll_record_tail_c213.spans, "__idio_c213"),
    0x1f49f: makeShell(()=>CM.gen[0x1f49f], 0x1f49f, scroll_dir_service_f49f.spans, "__idio_f49f"),
    0x1f51f: makeShell(()=>CM.gen[0x1f51f], 0x1f51f, scroll_vsync_emit_f51f.spans, "__idio_f51f"),
    0x1f611: makeShell(()=>CM.gen[0x1f611], 0x1f611, scroll_commit_alt_f611.spans, "__idio_f611"),
    0x1db5f: makeShell(()=>CM.gen[0x1db5f], 0x1db5f, cam_copy_then_accum_db5f.spans, "__idio_db5f"),
  });
const CM=module.exports;
