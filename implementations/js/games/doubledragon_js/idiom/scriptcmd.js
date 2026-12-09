"use strict";
/* idiom 域模块（G2 语义模式层）— scriptcmd：bank6 关卡脚本命令派发簇
 * （phys$18ed3-$192d5，log$8ED3-$92D4）。$8825 far 派发器（已证）每帧先 JSR
 * $98E4（已证 pad_select_service）再 JSR $8ED3（本批 stage_gate_service），
 * 随后 lda $34&7 冷则 jsr $948F（已证），热路径经 TBL-884D 8 对 far 指针
 * jmpi 出 span。本簇主体 $8F18 script_cmd_dispatch：JSR $92D5（已证
 * record_pair_fetch）同步记录流指针 $2B:$2C，清 $3E-$42/$CF/$0446/$044A/$36
 * bit3/$37 bit3 工作区，读命令字节 ($2B),Y=0→$0424，ASL 成 X 后按进位分表：
 * 低阶 op 0-$1C 走 TBL-8F6D（29 对），高阶 op $80/$81 走 TBL-8FA5（2 对），
 * 压 $8F/$6B 伪返回地址后 jmpi（$29）入 handler；handler 尾 RTS 落 $8F6C
 * rts 续跑点（far 桥语义由派发层承担）。$92C6 cmd_next（表 $8FA5 idx0）弹栈
 * inc $0423 回跳 $8F18 取下一条命令。入口证据：$8ED3=已证 far_dispatch_8825
 * 静态站点 $8828+tape_long/fuzz_long 实测 4558/4816×（RTS 返点转移）+far 中段
 * (1ec26@) 1×/2×；$8F18=17 处静态 JSR/JMP 站点（含已证 span 内 $8817/$88C5/
 * $893F/$8B43/$96BF/$9740/$990C 与本簇 $92CB）+四带实测 (18817)/(188C5)/
 * (1893F)/(18B43) 各 1×；$8FA9/$9086/$90BC=jmpi 站点 (18f69) 实测各 1×；
 * $9039=(18fab)、$904E=(18fae)+(190a3)、$8FCC=(18fc5)、$8FDF=(18fb1) 实测。
 * 其余 handler 仅经 TBL-8F6D 表对进入（表字节 raw 实测+派发器已证），四带
 * 0 观测=op 码门控（沿 b62/b66 证据式惯例，非死变体；tape_script 对全窗
 * 0 转移）。冷 handler 的 op 码是否出现于已录关卡流之外属未证边界，如实注记。b68 扩窗 log$8800-$8B55（phys$18800-$18b56）：TBL-884D 28 对 far 派发本地端 15 例程入本域+表窗 56B 登记；idx4/$8968 等远端项已由 entities 证明，$8B56 起远端 handler 群 b68 取证归 b69。b69 扩窗 log$8B56-$8ED2(phys$18b56-0x18ed3)：TBL-884D 远端落本地页的 17 例程入本域(68)，四带 0 观测=far op 门控(证据式)；wave_count $8CE4/mode4_gate $8E86 入口系他行 bank far 表对 raw(宿主未证注记)。 */
const {makeShell, makeDomain}=require("./shell.js");

// $8ED3（bank6）：关卡门前服务。$34 bit7=1 路：$3C AND $3D 负→BMI $8F17（span 尾 RTS
// 早退）；$3C OR $3D 负 或 $0432|$0433 非零→JSR enemy_spawn_sweep_d140 + RTS。bit7=0 路：
// $3C 负→$8F17 早退；$0432 非零→同 JSR。皆不成立→$34|=#$02、$35&=#$BF、TBL-959E[$0422]
// 非零则 $35|=#$40、LDA #$12 + JSR 已证 $FC20。b212 勘：旧注与 doc 漏两笔 BMI $8F17 早退，
// 且两路组合式混写（路 1 AND/OR 双字联检，路 2 只看 $3C 与 $0432）；『JSR 未证 $D140』改实名
// enemy_spawn_sweep_d140。入口=JSR $8828 唯一站；JSR $D140 全 PRG 共 2 站（本员 $8EEB+$8E90）。
const stage_gate_service_8ed3 = {
  name: "stage_gate_service_8ed3", entryPhys: 0x18ed3, spans: [[0x18ed3, 0x18f18]],
  doc: "关卡门前服务：$34 bit7=1 路——$3C AND $3D 负→$8F17 早退；$3C OR $3D 负 或 $0432|$0433 "
      + "非零→JSR enemy_spawn_sweep_d140 后 RTS。bit7=0 路——$3C 负→$8F17 早退；$0432 非零→同 "
      + "JSR。皆不成立→$34|=#$02、$35&=#$BF、TBL-959E[$0422] 非零则 $35|=#$40、JSR $FC20 #$12。"
      + "b212 勘：漏两笔 $8F17 早退＋两路组合式不同＋$D140 应实名 enemy_spawn_sweep_d140。入口="
      + "已证 far_dispatch_8825 站点 $8828+tape_long/fuzz_long 实测 4558/4816×、far 中段 1×/2×。",
};
const script_cmd_dispatch_8f18 = {
  name: "script_cmd_dispatch_8f18", entryPhys: 0x18f18, spans: [[0x18f18, 0x18f6d]],
  doc: "关卡脚本命令派发：JSR 已证 $92D5 同步 $2B:$2C→清 $3E-$42/$CF/$0446/$0447/$044A/$044B/$36 bit3/$37 bit3"
      + "→op=($2B),0→$0424，X=ASL(op) 进位分表：TBL-8F6D 槽 0-$1D(30 对，op1C/1D 与高表 op $80/$81 同槽"
      + "共向量 $92C6/$92CE，首出表 op $1E→向量 $00A2)/TBL-8FA5($80/$81)→$29:$2A，压 $8F/$6B 伪返回"
      + "(RTS 语义+1→$8F6C)→jmpi（出 span）；尾 $8F6C RTS=handler 回程续跑点。入口=17 静态站点"
      + "(JSR16+JMP1@$92CB 字确)+四带实测 1×级；冷 op 出表注记。——勘：旧注『低 op 0-$1C』低 1 槽，"
      + "$1D 向量 $92CE 字确属表内。体逐字节合。b239 勘。",
};
const cmd_pack_spawn_8fa9 = {
  name: "cmd_pack_spawn_8fa9", entryPhys: 0x18fa9, spans: [[0x18fa9, 0x18fcc]],
  doc: "op 低段/92AE 中继 handler：X=0→JSR $9039/$904E/$8FDF；——勘：旧注『零则 $92F7 装载』支向倒置——"
      + "$8FDF 归零 BEQ@$8FB4 直落尾(跳过装载)；非零→Y=#$0D 装载环{JSR 已证 slot_stream_spawn_92f7"
      + "($92F7)；DEC $0425 归零落尾；INX；CPX#$02 BCC 环}(至多 3 次)；尾 JSR $8FCC+JSR 已证 "
      + "mmc3_r6_latch2_gated_fefd($FEFD)+RTS@$8FCB。入口=TBL-8F6D idx0(表对 a9 8f 字确)+jmpi 站点"
      + "(18f69) 实测 1×。体逐字节合。b242 勘。",
};
const cmd_flag_reset_8fcc = {
  name: "cmd_flag_reset_8fcc", entryPhys: 0x18fcc, spans: [[0x18fcc, 0x18fdf]],
  doc: "$C1==$0C(BNE 不等直跳尾) 时预置 $4C/$4D=#$02、$C9/$CA=#$7F，否则直通；RTS@$18FDE。"
      + "——勘：旧注『入口=带内 $8FC5/$8FC8 JSR 实测 2 站』低验——$8FC8 实为 JSR $FEFD(20 FD FE 字确)，"
      + "入口=JSR $8FCC@phys$18FC5 静态恰 1 站(xrefs 合)。体逐字节合。b246 勘。",
};
const cmd_input_wait_8fdf = {
  name: "cmd_input_wait_8fdf", entryPhys: 0x18fdf, spans: [[0x18fdf, 0x1902f]],
  doc: "候键装载：$C1==$0C 且 $3C&$3D/$3C/$3D 与 $0432/$0433 组合判定→LDA#$01 经 $9006 写 $0425；否则 "
      + "LDY#$0C 读记录 ($2B),$0C→$0425，非零再 TXA PHA 存 X、按 $3C bit7 选 X(0/1)、$0432,X 非零则跳过、"
      + "查 TBL-902F[$0425] 回写 $0425，PLA TAX 还原 X 尾 LDA $0425；RTS@$902E。中段入口 $9002/$9006="
      + "同 span 分支落点/JMP。入口=($8FB1) cmd_pack_spawn 站内 JSR 实测 1×。体逐字节合。b242 全符。",
};
const cmd_init_9039 = {
  name: "cmd_init_9039", entryPhys: 0x19039, spans: [[0x19039, 0x1904e]],
  doc: "Y=#$0A：$0498=#$40、$0499=($2B),Y；Y=#$0B 再读 ($2B),Y→$C1,X/$C2,X 双写 RTS（b207 寻址+装载序复核，旧『$0498=4』系 #$40 笔误）。入口=(18fab) JSR 实测 1×。",
};
const cmd_record9_load_904e = {
  name: "cmd_record9_load_904e", entryPhys: 0x1904e, spans: [[0x1904e, 0x19086]],
  doc: "记录流 9 字节顺序装载 ($2B),1..9→$04A8-$04B0 直线 RTS。——勘：旧注入口(18fae)+(190a3) 低计，"
      + "实 4 静态 JSR($8FAE/$90A3/$90C2/$9150 xrefs 字确)。体逐字节合(RTS@$9085)。b241 勘。",
};
const cmd_stage_reset_9086 = {
  name: "cmd_stage_reset_9086", entryPhys: 0x19086, spans: [[0x19086, 0x190bc]],
  doc: "关卡重置：JSR 已证 zp3e42_clear_9450($9450)→$0498=#$40/$0499=#$5A/$0490=#$10/$C5=#$1E→ldy #$0A "
      + "读 ($2B),Y→$0427→JSR cmd_record9_load_904E+已证 mmc3_r6_latch2_gated_fefd($FEFD)→$0429=#0、"
      + "$0427&3==2 则 A=#$83 否则 #$00→$CD RTS@$190BB。入口=TBL-8F6D idx1 表对 86 90@phys$18F6F "
      + "字确(bank6 窗读，勿按 log 直读)+jmpi ($0029)@$18F69 实测 1×。——勘：旧注 $0498=4 应为 #$40；"
      + "『($2B),$0A』措辞实为 ($2B),Y·Y=#$0A；$9450/$904E/$FEFD 具名补记。体逐字节合。b244 勘。",
};
const cmd_rts_90bc = {
  name: "cmd_rts_90bc", entryPhys: 0x190bc, spans: [[0x190bc, 0x190bd]],
  doc: "空命令（TBL-8F6D idx2 与 idx23 双表位）：单字节 RTS。入口=jmpi (18f69) 实测 1×。 "
      + "体逐字节合、入口/表对复核字确。b249 全符。",
};
const cmd_boot_chain_90bd = {
  name: "cmd_boot_chain_90bd", entryPhys: 0x190bd, spans: [[0x190bd, 0x190c9]],
  doc: "TBL-8F6D idx3($18F73 字确)：LDX #$00(旧注漏步——勘)+JSR $9039+$904E(cmd_record9_load_904E)+已证 $FEFD "
      + "后 RTS。入口=TBL 对 raw 实测；四带 0 观测=op 码门控（证据式）。体逐字节合。b250 勘。"
};
const cmd_count_load_90c9 = {
  name: "cmd_count_load_90c9", entryPhys: 0x190c9, spans: [[0x190c9, 0x190d1]],
  doc: "TBL-8F6D idx4：ldy #$01 读 ($2B),1→$0428 RTS。表对 raw 实测；四带 0 观测=op 码门控。 "
      + "体逐字节合、表对/入口复核字确。b250 全符。",
};
const cmd_arena_init_90d1 = {
  name: "cmd_arena_init_90d1", entryPhys: 0x190d1, spans: [[0x190d1, 0x1910a]],
  doc: "TBL-8F6D idx5：$0490=$12/$0499=$5A、JSR $FEFD、$4A/$4B|=4、$80/$81=1、$77/$78=$C9D5、$63/$64=0、$43/$44=$56、$04B0=7 RTS。表对 raw 实测；四带 0 观测=op 码门控。 "
      + "idx5 字确；$0490/$0499/$4A|$4/$80/$77:$78=$C9D5/$63/$43/$04B0 逐写合。b255 全符。",
};
const cmd_hint80_910a = {
  name: "cmd_hint80_910a", entryPhys: 0x1910a, spans: [[0x1910a, 0x1911e]],
  doc: "TBL-8F6D idx6：JSR 已证 $FC20 #$3E、ldy #$01 读 ($2B),1|$80→$0480、$0481=$80 RTS。表对 raw 实测；四带 0 观测。 "
      + "idx6 字确；#$3E·$FC20+($2B),1|$80+$0481=#$80 逐字节合。b255 全符。",
};
const cmd_hint03_911e = {
  name: "cmd_hint03_911e", entryPhys: 0x1911e, spans: [[0x1911e, 0x1912d]],
  doc: "TBL-8F6D idx10：同族 hint：($2B),1|$80→$0480、$0481=$03 RTS。表对 raw 实测；四带 0 观测。 "
      + "idx10 字确；体逐字节合。b255 全符。",
};
const cmd_mode_trip_912d = {
  name: "cmd_mode_trip_912d", entryPhys: 0x1912d, spans: [[0x1912d, 0x1914b]],
  doc: "TBL-8F6D idx8：$36|=80、$37|=80、$0422==2 则 JSR $FC20 #$FB 落穿 #$0A 支，否则直 JSR #$0A RTS（$9145 缺口块自此销账）。表对 raw 实测；四带 0 观测。 "
      + "idx8 字确；$36/$37|=#$80、$0422==2 加奏 #$FB、$9145 共尾逐字节合。b255 全符。",
};
const cmd_full_spawn_914b = {
  name: "cmd_full_spawn_914b", entryPhys: 0x1914b, spans: [[0x1914b, 0x19168]],
  doc: "TBL-8F6D idx9(表对 4B 91@phys$18F7F 字确)：X=#$00 JSR $9039/$904E/$8FDF、$0426=#$0E、$34&=#$DF、"
      + "JSR 已证 zp3e42_clear_9450($9450)+已证 mmc3_r6_latch2_gated_fefd($FEFD) RTS@$9167。"
      + "($9161 中段=zp3e42_clear 入口站落此 span，b246 已对账)。表对 raw 实测；四带 0 观测。"
      + "体逐字节合。b248 全符。"
};
const cmd_flag35_set_9168 = {
  name: "cmd_flag35_set_9168", entryPhys: 0x19168, spans: [[0x19168, 0x1916f]],
  doc: "TBL-8F6D idx11：$35|=1 RTS。表对 raw 实测；四带 0 观测。 "
      + "idx11 字确；$35|=$01 逐字节合。b255 全符。",
};
const cmd_demo_init_916f = {
  name: "cmd_demo_init_916f", entryPhys: 0x1916f, spans: [[0x1916f, 0x19191]],
  doc: "TBL-8F6D idx12 字确(@phys$18F85 表对 6F 91)：$F2/$F5/$F6=0、JSR $CF31=scroll_park_mode4_cf31、JSR $FC20 #$3D、$0490=$09/$0499=$5A、JSR $FEFD、$F3=$81 RTS。表对 raw；四带 0 观测。体逐字节合；旧注「JSR 未证 $CF31/$CF31 未证透明注记」字样刷新为成员现名。b256 全符。",
};
const cmd_f5_reset_9191 = {
  name: "cmd_f5_reset_9191", entryPhys: 0x19191, spans: [[0x19191, 0x19199]],
  doc: "TBL-8F6D idx13 字确(@phys$18F87)：$F5=0、JSR $CF83=scroll_park_clear_cf83(b254 全符) RTS。『未证』字样刷新为成员现名。表对 raw；四带 0 观测。体逐字节合。b256 全符。",
};
const cmd_demo_mode_9199 = {
  name: "cmd_demo_mode_9199", entryPhys: 0x19199, spans: [[0x19199, 0x191a7]],
  doc: "TBL-8F6D idx15 字确(@phys$18F8B)：$F5=0、$34|=#$08、JSR $CFBB=scroll_park_mode2_cfbb(b255 全符) RTS。『未证』字样刷新为成员现名。表对 raw；四带 0 观测。体逐字节合。b256 全符。",
};
const cmd_score_init_91a7 = {
  name: "cmd_score_init_91a7", entryPhys: 0x191a7, spans: [[0x191a7, 0x191bc]],
  doc: "TBL-8F6D idx18 字确(@phys$18F91)：$0643=#$1D、$0665/$0666/$0668/$0669=0、STA $F5@91BA 落穿续入兄弟 cmd_score_service_91bc span。勘 2——①旧注『尾 sta $f6=已证 $E885 命令表读点』无据：$F6 全 PRG zp+绝对形扫查在 $E800-$EFFF 命令环带零访问（唯一绝对形读点=ph$1DF4A SBC $00F6），读点所指待再考；②尾链 $F2=0 后非直 RTS，尚 $0664/$0667=#$80、$F3=#$82 三写（体注见 91bc 员）方 RTS。span 内五写逐字节合。表对 raw；四带 0 观测。b256 勘。",
};
const cmd_score_service_91bc = {
  name: "cmd_score_service_91bc", entryPhys: 0x191bc, spans: [[0x191bc, 0x191d0]],
  doc: "勘 2——①旧注『TBL-8F6D idx7 入口』字误：idx7@phys$18F77 实=$90BC（与 idx2/idx23 同的），表 26 槽无 $91BC；全 PRG JSR/分支/字节对扫 0 命中=无任何静态入口，唯一入口=$91A7 span 尾 $91BA 带内落穿；②体无 JSR——旧注『JSR $FC20 #$3D』系 $91D0 体串写，真体=STA $F6/$04A5/$F2（A=0 链上下文）、LDA #$80→$0664/$0667、LDA #$82→$F3、RTS。落穿变体族中段注记保留；四带 0 观测。b256 勘。",
};
const cmd_msg_init_91d0 = {
  name: "cmd_msg_init_91d0", entryPhys: 0x191d0, spans: [[0x191d0, 0x191e0]],
  doc: "TBL-8F6D idx14 字确(@phys$18F89)：$04A5=0、$0643=$17、JSR $FC20 #$3D RTS。表对 raw；四带 0 观测。体逐字节合。b256 全符。",
};
const cmd_snd08_91e0 = {
  name: "cmd_snd08_91e0", entryPhys: 0x191e0, spans: [[0x191e0, 0x191e6]],
  doc: "TBL-8F6D idx19：JSR 已证 $FC20 #$08 RTS。表对 raw；四带 0 观测。 "
      + "体逐字节合、表对/入口复核字确。b250 全符。",
};
const cmd_flag5f_3_91e6 = {
  name: "cmd_flag5f_3_91e6", entryPhys: 0x191e6, spans: [[0x191e6, 0x191ec]],
  doc: "TBL-8F6D idx16($18F8D 字确)：$065F=#3 RTS。表对 raw；四带 0 观测。体逐字节合。b251 全符。"
};
const cmd_flag5f_1_91ec = {
  name: "cmd_flag5f_1_91ec", entryPhys: 0x191ec, spans: [[0x191ec, 0x191f2]],
  doc: "TBL-8F6D idx17 字确(@phys$18F8F 表对 EC 91)：$065F=1 RTS。表对 raw；四带 0 观测。体逐字节合。b256 全符。",
};
const cmd_boss_init_91f2 = {
  name: "cmd_boss_init_91f2", entryPhys: 0x191f2, spans: [[0x191f2, 0x19241]],
  doc: "TBL-8F6D idx20 字确(@phys$18F95)大装载：JSR $FC20 #$40、$F5/$F6=0、JSR $CF31=scroll_park_mode4_cf31（『未证』字样刷新）、$065F=$82、$C3-$C5=$13、$47-$49=$7F、$40-$42=$82、$4E-$50/$CB-$CD=0、$0490=$09/$0499=$5A、JSR $FEFD、$F2=0、$F3=$83 RTS。表对 raw；四带 0 观测。体逐字节合。b256 全符。",
};
const cmd_ptrs_set_9241 = {
  name: "cmd_ptrs_set_9241", entryPhys: 0x19241, spans: [[0x19241, 0x1924c]],
  doc: "TBL-8F6D idx21 字确(@phys$18F97)：$042A=$20、$042B=$0B RTS。表对 raw；四带 0 观测（ph$523c 字节对为数据区幻影，前置含非法 op $92）。体逐字节合。b256 全符。",
};
const cmd_snd_ind_924c = {
  name: "cmd_snd_ind_924c", entryPhys: 0x1924c, spans: [[0x1924c, 0x19254]],
  doc: "TBL-8F6D idx22($18F99 字确)：ldy #$01 读 ($2B),1→JSR 已证 $FC20 RTS。表对 raw；四带 0 观测。"
      + "体逐字节合。b250 全符。"
};
const cmd_player_reset_9254 = {
  name: "cmd_player_reset_9254", entryPhys: 0x19254, spans: [[0x19254, 0x1927a]],
  doc: "TBL-8F6D idx24 字确(@phys$18F9D)：JSR $927A(=cmd_slot_init_927a)、LDA#0 后 $F9/$0427/$04B0/$04A8-$04AF 清——STA 实为十一写，旧注『九写』误计（勘）；余体逐字节合。表对 raw；四带 0 观测。b256 勘。",
};
const cmd_slot_init_927a = {
  name: "cmd_slot_init_927a", entryPhys: 0x1927a, spans: [[0x1927a, 0x192ae]],
  doc: "X=#$02 槽位初始化：$77,X=#$B0、$80/$AD/$B6/$9B/$43,X=0、$92,X=#$50、$4A,X=#$02、$BF,X=#$1E、$C7,X=#$09、$3C,X=#$A0、$0490=#$13/$0499=#$5A、JSR $FEFD RTS（E 缝 24 条缺口块自此销账）。入口=cmd_player_reset_9254 span 内 JSR（勘：站址=$9254，旧注 @9256 差 2；全 PRG 扫 20 7a 92 仅 1 处=唯一静态点属实）。余逐写合。b257 勘。",
};
const cmd_relaunch_92ae = {
  name: "cmd_relaunch_92ae", entryPhys: 0x192ae, spans: [[0x192ae, 0x192b5]],
  doc: "TBL-8F6D idx25 字确(@phys$18F9F)：$F9=#$00 后 JMP $8FA9（$8F18 壳外再入 $8FA9 壳——跨壳让位沿 b66 stage_advance 先例）。四带 0 观测。体逐字节合。b257 全符。",
};
const cmd_hud_set_92b5 = {
  name: "cmd_hud_set_92b5", entryPhys: 0x192b5, spans: [[0x192b5, 0x192c0]],
  doc: "TBL-8F6D idx26 字确(@phys$18FA1 表对 B5 92；本表实续至 idx28 与 TBL-8FA5 连体)：$063F=#$03、$042A=#$10 RTS。四带 0 观测。体逐字节合。b257 全符。",
};
const cmd_flaga5_40_92c0 = {
  name: "cmd_flaga5_40_92c0", entryPhys: 0x192c0, spans: [[0x192c0, 0x192c6]],
  doc: "TBL-8F6D idx27($18FA3 字确)：$04A5=#$40 RTS。表对 raw；四带 0 观测。体逐字节合。b250 全符。"
};
const cmd_next_92c6 = {
  name: "cmd_next_92c6", entryPhys: 0x192c6, spans: [[0x192c6, 0x192ce]],
  doc: "命令续取（TBL-8FA5 idx0 表对 @phys$18FA5=TBL-8F6D idx28 同处字确）：PLA×2 弃伪返回、inc $0423 步进记录、JMP $8F18 重入派发。四带 0 观测。体逐字节合。b257 全符。",
};
const cmd_flag34_set_92ce = {
  name: "cmd_flag34_set_92ce", entryPhys: 0x192ce, spans: [[0x192ce, 0x192d5]],
  doc: "TBL-8FA5 idx1 字确(@phys$18FA7 表对 CE 92)：LDA $34 ORA #$01 STA $34 RTS。四带 0 观测=op 码门控。体逐字节合。b257 全符。",
};

const init_svc_8800 = {
  name: "init_svc_8800", entryPhys: 0x18800, spans: [[0x18800, 0x1881b]],
  doc: "脚本子系统初始化：JSR zp_clear_881b／已证 stage_param_ptr_calc_955a／stage_param_snapshot_956f／"
      + "player_spawn_init_95AD→$0423=#$00、$0361=#$00、$0362=#$00→JSR 已证 script_cmd_dispatch_8f18 "
      + "取首命令→RTS@$1881A。入口=JSR 静态恰 2 站：phys$19513(stage_init_chain_94fe)+phys$1EE7E"
      + "(未证宿主，tape_long 实测 1×，宿主边界如实注记)。体逐字节合。b246 全符。",
};
const zp_clear_881b = {
  name: "zp_clear_881b", entryPhys: 0x1881b, spans: [[0x1881b, 0x18825]],
  doc: "X=6→0 清零 $C7-$CD（7 字节 zp 工作区）RTS。入口=init_svc_8800 窗内 JSR 站点 $8800（随宿主入口证据）。",
};
const box_gate_8885 = {
  name: "box_gate_8885", entryPhys: 0x18885, spans: [[0x18885, 0x18897]],
  doc: "$0425 非零→JSR neg_scan_3e3f_8b47，CLC（$3E/$3F 双负）→JSR slot_rec_load_8b12 否则 RTS；$0425 零→JSR stage_slot_svc_8b25 RTS。入口=TBL-884D idx0 表对 raw+far 实测 972/1525×。",
};
const p1_service_8897 = {
  name: "p1_service_8897", entryPhys: 0x18897, spans: [[0x18897, 0x188c2]],
  doc: "玩家1阶段服务：$0429>=$05→BCS skip_tramp_88c2；$04a5&$0F==0→JSR 已证 $945F、$42=$A0、JSR 已证 $FC20 #$47、RTS；==$0F→$42=0、inc $0429、RTS；其余→JSR 已证 $945F RTS。入口=TBL-884D idx1 表对 raw+far 实测 75/104×。",
};
const skip_tramp_88c2 = {
  name: "skip_tramp_88c2", entryPhys: 0x188c2, spans: [[0x188c2, 0x188c9]],
  doc: "跳过蹦床：inc $0423 后 JSR 已证 $8F18 续取。TBL-884D 默认跳过表位（idx2/16/17/19/22/27 六指此）+p1_service_8897 $0429 溢出支。入口=实测 (1889c)->(188c2) 1×+表对 raw。",
};
const rec_eq4_88c9 = {
  name: "rec_eq4_88c9", entryPhys: 0x188c9, spans: [[0x188c9, 0x188f0]],
  doc: "JSR 已证 $92D5 同步记录指针→Y=1..4 记录 ($2B),Y 与 $D0/$D1/$D2/$D3 逐字节比对，任一不等(BNE)跳尾 "
      + "$88EF RTS；全等→INC $0423+JSR 已证 script_cmd_dispatch_8f18；RTS@$88EF。入口=TBL-884D idx2 "
      + "raw 坐实(C9 88@phys$18851 字确)；四带 0 观测=模式门控(沿 b62/b66 证据式)。体逐字节合。b247 全符。",
};
const cmp_pair_8945 = {
  name: "cmp_pair_8945", entryPhys: 0x18945, spans: [[0x18945, 0x18958]],
  doc: "记录双字节与槽值比较：($2B),Y/($2B),Y+1 对 $d0,X/$d1,X（勘：记录索引寄存器=Y，旧注『($2B),X/($2B),X+1』寄存器口别误）；双等→INY×2(Y+2) SEC，任一不等 CLC。入口=已证 script_flag_dispatch_88f0 span 内 JSR 站点 $8903/$8925（两处 20 45 89 字确，静态，随宿主既有带证据）。余体逐字节合。b257 勘。",
};
const cmp16_ge_8974 = {
  name: "cmp16_ge_8974", entryPhys: 0x18974, spans: [[0x18974, 0x18990]],
  doc: "16 位记录值≥槽值判定：($2B),Y 减 $d0,X；≥0→INY(Y+1) SEC；借位→JSR 已证 $8990 后转 CLC 收尾。勘 2——①『大端』字样误：体=低字节先行（8977 SEC SBC 低位、897F 高位，PHP/PLP 透借位，标准小端 16 位比较）；②旧注『CS→RTS』漏 CLC——$8990 返回 CS/NC 两路皆经 898E CLC 方 RTS（返回标志=NC），NC 路先 JSR sub16_step_89c5。入口=已证 $88F0 span 内站点 $8915/$8937（20 74 89 字确）。余体逐字节合。b257 勘。",
};
const sub16_step_89c5 = {
  name: "sub16_step_89c5", entryPhys: 0x189c5, spans: [[0x189c5, 0x189e9]],
  doc: "槽坐标步进逼近：STY $33 保 Y、LDY #1 窥控制字节 ($2B),1；X==0 查 bit5(AND #$20)、X≠0 查 bit1(AND #$02)（勘：旧注『X==2』过窄，体为 CPX #0/BNE 二路分支，非零值同路）；位命中则 $d0,X 16 位减 1（SBC #1/#0），不中直通 RTS。入口=cmp16_ge_8974 站点 $898B（20 c5 89 字确；与已证 slot_advance_flag_89a1 镜像结构属实，静态）。余体逐字节合。b257 勘。",
};
const attract_flag_89e9 = {
  name: "attract_flag_89e9", entryPhys: 0x189e9, spans: [[0x189e9, 0x189f7]],
  doc: "$07FE AND #$02 bit1 为零→inc $0423+JSR 已证 $8F18；置位→直通 RTS。入口=TBL-884D idx8 表对 @phys$1885D 字确；四带 0 观测=op/模式门控（证据式）。体逐字节合。b257 全符。",
};
const mode34_89f7 = {
  name: "mode34_89f7", entryPhys: 0x189f7, spans: [[0x189f7, 0x18a6e]],
  doc: "$34 bit5 分路：清→$0425==0→JSR stage_slot_svc_8b25 RTS；否则 JSR neg_scan_3e3f_8b47 CS→JSR 已证 $92D5+geom_gate_8a6e，CS→JSR 已证 $FC20 #$3E、($2B),$0D|$80→$0480、$0481=$80、$34|=$20 RTS。bit5 置→$0480 负直通 RTS、$0481 正清 $34 bit5 RTS；否则 JSR $92D5+neg_scan，CS→生成环（($2B),$0B→$C1,X、Y=$0426 JSR 已证 $92F7、dec $0425，neg_scan 非 CS 续环）→$FC20 #$3E、$0480=($2B),$0D|$80、$0481=$03 RTS。入口=TBL-884D idx9 表对 raw 实测；四带 0 观测=模式门控（证据式）。",
};
const geom_gate_8a6e = {
  name: "geom_gate_8a6e", entryPhys: 0x18a6e, spans: [[0x18a6e, 0x18b12]],
  doc: "几何门：$0480 负→$8B10 CLC；否则按 $0426 与记录标志位移步算记录区偏移，($2B) 双字节-$20→$FC:$FD，$D0:$D1 小于其→CLC；右沿 $D0:$D1-1 与之比较 CC→CLC；宽高+$50 合成矩形与 $D2:$D3-1 比较，CC→CLC，全过 SEC。入口=本批 mode34_89f7 span 内 JSR 站点 $8A0A（静态，随宿主表证据）；勘正：E 缝残余块 18a3d/18a53/18a67/18a6d 系 mode34_89f7 分支体，b68 起随该 span 销账。",
};
const slot_rec_load_8b12 = {
  name: "slot_rec_load_8b12", entryPhys: 0x18b12, spans: [[0x18b12, 0x18b25]],
  doc: "JSR 已证 $92D5→ldy #$0B 记录 ($2B),X→$C1,X→ldy $0426 JSR 已证 $92F7 生成→dec $0425 RTS。入口=实测 (1888f)->(18b12) 2×/2×（box_gate span 站点）+静态站点 $8E06（B 窗未证注记）。",
};
const stage_slot_svc_8b25 = {
  name: "stage_slot_svc_8b25", entryPhys: 0x18b25, spans: [[0x18b25, 0x18b47]],
  doc: "$3E 或 $3F 负→直通 RTS；$CF==0→inc $CF 并清 $3E-$42 RTS；否则 inc $0423+JSR 已证 $8F18。入口=实测 (18893)->(18b25) 257/551×（box_gate 站点）+静态 $8A29（本批 mode34）/$8E0A（B 窗未证注记）+far 中段 (1ec26) 落穿观测。",
};
const neg_scan_3e3f_8b47 = {
  name: "neg_scan_3e3f_8b47", entryPhys: 0x18b47, spans: [[0x18b47, 0x18b56]],
  doc: "X=0/1 依次查 $3E/$3F：任一为正→SEC RTS；双负→CLC RTS。入口字节扫 JSR 恰 5 站——$888A（已证 "
      + "box_gate_8885，实测 (1888a)->(18b47) 715/974×）、$8A02/$8A3A/$8A4E（三站皆 mode34_89f7；"
      + "b213 勘：旧注漏 $8A3A）、$8E01（B 窗未证注记）+far 中段 (1ec26) 落点观测。",
};

const pad_hint_gate_8b56 = {
  name: "pad_hint_gate_8b56", entryPhys: 0x18b56, spans: [[0x18b56, 0x18bbc]],
  doc: "手柄提示门：X 按 $3C,X 符号选玩家；$d3/$d2 双 0 且 $0480 非负方入，否则直通 RTS。$4a,X bit2 测试（勘：AND #$04=bit2，与清支 #$FB 所清同位，旧注『bit4』误）——置位→清 $4a/$4b bit2（8B8C 起为非变址，只动玩家 0 槽）、$0359/$035a=#$02、JSR 已证 $FC20 #$3E、$0480=#$85/$0481=#$80 RTS；清零→$0481 负则清 $43/$44+JSR #$3E+$0480=#$85（勘 2：旧注漏 $0480 一写）+$0481=#$03 RTS，正则 hint #$FB+inc $0423+JSR 已证 $8F18。入口=TBL-884D idx5 表对 @phys$18857 字确；四带 0 观测=far op 门控。余体逐字节合。b257 勘。",
};
const far_skip_8bbc = {
  name: "far_skip_8bbc", entryPhys: 0x18bbc, spans: [[0x18bbc, 0x18bc8]],
  doc: "$0480 非负→inc $0423+JSR 已证 $8F18 续取；负→直通 RTS。入口=TBL-884D idx6/idx10 双表位字确(@phys$18855/$18861)；四带 0 观测=门控。体逐字节合。b258 全符。",
};
const timer_tick1_8bc8 = {
  name: "timer_tick1_8bc8", entryPhys: 0x18bc8, spans: [[0x18bc8, 0x18be6]],
  doc: "$f5+1(溢出钳 $FF)→JSR $BB4F=pace_sched_tail_bb4f+$CF3C=scroll_park_run_cf3c（『未证』字样刷新为成员现名）→$f5==$FF 则 hint 续取。入口=TBL-884D idx12 字确(@phys$18865)；四带 0 观测。体逐字节合。b258 全符。",
};
const timer_tick4_8be6 = {
  name: "timer_tick4_8be6", entryPhys: 0x18be6, spans: [[0x18be6, 0x18c0a]],
  doc: "$f5+4(钳 $FF)→JSR $CF8C=scroll_park_test_cf8c（b254 勘员有名，字样刷新）→$f5==$FF 则 hint #$FB、$f3=#$80、inc $0423 续取。入口=TBL-884D idx13 字确(@phys$18867)；四带 0 观测。体逐字节合。b258 全符。",
};
const swing_svc_8c0a = {
  name: "swing_svc_8c0a", entryPhys: 0x18c0a, spans: [[0x18c0a, 0x18c40]],
  doc: "摆动服务：$04A5 bit0 选 $f5 加/减；$f6 门控计数——$f6==0 且 $04A5≥$20 方 inc（补旧注漏列的 $f6==0 一支，$04A5<$20 跳过属实）；$f6<$10→JSR 未证 $B51F（全库唯一站点=本 span 8C2B，非成员维持未证）；$f6≥$68→hint #$FB 续取($8C34 共享尾)。入口=TBL-884D idx14 字确(@phys$18869)；四带 0 观测。体逐字节合。b258 全符。",
};
const snd_step_8c40 = {
  name: "snd_step_8c40", entryPhys: 0x18c40, spans: [[0x18c40, 0x18c50]],
  doc: "JSR $CFC4=scroll_park_wide_cfc4（『未证』字样刷新为成员现名）后 INC×4 即 $f5+=4；归零→BEQ $8C34 共享尾 hint 续取。入口=TBL-884D idx15 字确(@phys$1886B)；四带 0 观测。体逐字节合。b258 全符。",
};
const hook_probe_8c50 = {
  name: "hook_probe_8c50", entryPhys: 0x18c50, spans: [[0x18c50, 0x18c5b]],
  doc: "JSR 未证 $FCA1；$0643==$13→跳 $8C34 hint 续取。入口=TBL-884D idx18 raw；四带 0 观测。",
};
const boss_meter_8c5b = {
  name: "boss_meter_8c5b", entryPhys: 0x18c5b, spans: [[0x18c5b, 0x18ce4]],
  doc: "boss 计量机：JSR 未证 $CF3C；双手柄负且 $0359/$035a==$1D→$8CBD 快路；$065f 三态(0/$82/$02)方向机驱动 $f5 在 $61/$E0 间往返，到位→清 $065f/$04A5+hint #$FB；未到位→JSR 未证 $BBAC。入口=TBL-884D idx20 raw；四带 0 观测。",
};
const wave_count_svc_8ce4 = {
  name: "wave_count_svc_8ce4", entryPhys: 0x18ce4, spans: [[0x18ce4, 0x18d0f]],
  doc: "波次计数：JSR 已证 $F041+$F048、dec $042A 非零 RTS；勘：$E8 AND #$08=bit3 清零→dec $042B、<$05→JMP skip_tramp_88c2 续取，否则 $E8^=#$08 且 $042A=$042B（旧注『bit7』误，掩码 #$08=bit3）。双入口：$8CE4=far 表对 raw(phys$295a3/log$95a3 字确，宿主表未证注记维持)；$8CEA=TBL-884D idx21 字确。四带 0 观测。余体逐字节合。b258 勘。",
};
const scroll16_step_8d0f = {
  name: "scroll16_step_8d0f", entryPhys: 0x18d0f, spans: [[0x18d0f, 0x18d3d]],
  doc: "$d0:$d1+=6；和高字节==$01→$d0=0+JSR 已证 $F048+JMP skip_tramp_88c2；否则 X=1→0 把 $77,X/$80,X 对 +=6。入口=TBL-884D idx23 字确(@phys$1887B)；四带 0 观测。体逐字节合。b258 全符。",
};
const grab_seq_8d3d = {
  name: "grab_seq_8d3d", entryPhys: 0x18d3d, spans: [[0x18d3d, 0x18dd3]],
  doc: "$f9 四态抓取序列：0→X=1..0 查已证 $9759(a=#$08)，BCS 命中→f9++、JSR port_bump_8dd3@8D50、hint #$38、$063f=#$03、$3e=0；1→$063f 负→f9++、$042A=#$20；2→dec $042A 归零→f9++、X=2 槽装载($bf=#$11/$43=#$2C/$4a/$b6/$9b/$80=0/$77=#$80/$92=#$70/$ad=#$20/$3c=#$81/$0490=#$0F/$0499=#$60)+已证 $FEFD；3→$43,X==#$7F→f9++、$042A=#$20；其余 dec $042A 归零→$34|=#$01+JSR 已证 $F041。入口=TBL-884D idx24 字确(@phys$1887D)；四带 0 观测。逐态逐写合。b258 全符。",
};
const port_bump_8dd3 = {
  name: "port_bump_8dd3", entryPhys: 0x18dd3, spans: [[0x18dd3, 0x18deb]],
  doc: "$34 bit7(BPL 退)且 bit6(AND #$40)置时 $0432,X+=2(≥$0B 钳 $0A)。入口=grab_seq_8d3d span 内 JSR@8D50(→$8DD3 全库扫唯一静态点，随宿主表证据)。体逐字节合。b258 全符。",
};
const coord_bump_loop_8deb = {
  name: "coord_bump_loop_8deb", entryPhys: 0x18deb, spans: [[0x18deb, 0x18dfc]],
  doc: "X→0 循环 $77,X/$80,X 16 位 +=6(scroll16_step_8d0f 尾 8D2C 同形属实)。入口=boss_advance_8e11 span 内 JSR@8E36(20 eb 8d 字确，静态)。体逐字节合。b258 全符。",
};
const slot_rec_gate_8dfc = {
  name: "slot_rec_gate_8dfc", entryPhys: 0x18dfc, spans: [[0x18dfc, 0x18e11]],
  doc: "box_gate_8885 同构复用：$0425 非零→JSR neg_scan_3e3f_8b47 CLC→JSR slot_rec_load_8b12；零→JSR stage_slot_svc_8b25+JSR boss_advance_8e11。入口=TBL-884D idx25 raw；四带 0 观测。",
};
const boss_advance_8e11 = {
  name: "boss_advance_8e11", entryPhys: 0x18e11, spans: [[0x18e11, 0x18e60]],
  doc: "$f9 三态 boss 推进：0→$0420<$7F 则 $063f=$03、f9++；1→$063f 负→f9++；2→JSR coord_bump_loop_8deb+$d0:$d1+=6，到 $02→$d0=0、hint #$0C/$11 双发、$063f=$02、f9++。入口=已证 $98D4 静态 JSR(entities 窗内)+本批 slot_rec_gate_8dfc 站点 $8E0D+未证 $A934 注记；四带 0 观测。",
};
const hold_timer_8e60 = {
  name: "hold_timer_8e60", entryPhys: 0x18e60, spans: [[0x18e60, 0x18e86]],
  doc: "$063f 正→RTS；$048F!=$32 时 dec $042A 非零 RTS、归零→$063f=#$02、$048F=$0491=#$32+RTS；$048F==$32→inc $0423+JSR 已证 $8F18 续取。入口=TBL-884D idx26 字确(@phys$18881)；四带 0 观测。体逐字节合。b259 全符。",
};
const mode4_gate_8e86 = {
  name: "mode4_gate_8e86", entryPhys: 0x18e86, spans: [[0x18e86, 0x18ed3]],
  doc: "stage_gate_service_8ed3 姊妹形：$34 bit7 置路按 $3C|$3D/$0432|$0433 组合→$0423=0+$34|=$04 或 $34|=$02+TBL-959E 查表 $35 bit6+hint #$12；未置路 $3C 负直通、$0432 非零同置。入口=far 表对 raw(phys$1c51f/$1c591，宿主表未证注记)；四带 0 观测。",
};

module.exports = makeDomain("scriptcmd",
  [stage_gate_service_8ed3, script_cmd_dispatch_8f18, cmd_pack_spawn_8fa9,
   cmd_flag_reset_8fcc, cmd_input_wait_8fdf, cmd_init_9039, cmd_record9_load_904e,
   cmd_stage_reset_9086, cmd_rts_90bc, cmd_boot_chain_90bd, cmd_count_load_90c9,
   cmd_arena_init_90d1, cmd_hint80_910a, cmd_hint03_911e, cmd_mode_trip_912d,
   cmd_full_spawn_914b, cmd_flag35_set_9168, cmd_demo_init_916f, cmd_f5_reset_9191,
   cmd_demo_mode_9199, cmd_score_init_91a7, cmd_score_service_91bc, cmd_msg_init_91d0,
   cmd_snd08_91e0, cmd_flag5f_3_91e6, cmd_flag5f_1_91ec, cmd_boss_init_91f2,
   cmd_ptrs_set_9241, cmd_snd_ind_924c, cmd_player_reset_9254, cmd_slot_init_927a,
   cmd_relaunch_92ae, cmd_hud_set_92b5, cmd_flaga5_40_92c0, cmd_next_92c6,
   cmd_flag34_set_92ce,
   init_svc_8800, zp_clear_881b, box_gate_8885, p1_service_8897, skip_tramp_88c2,
   rec_eq4_88c9, cmp_pair_8945, cmp16_ge_8974, sub16_step_89c5, attract_flag_89e9,
   mode34_89f7, geom_gate_8a6e, slot_rec_load_8b12, stage_slot_svc_8b25,
   neg_scan_3e3f_8b47,
   pad_hint_gate_8b56, far_skip_8bbc, timer_tick1_8bc8, timer_tick4_8be6,
   swing_svc_8c0a, snd_step_8c40, hook_probe_8c50, boss_meter_8c5b,
   wave_count_svc_8ce4, scroll16_step_8d0f, grab_seq_8d3d, port_bump_8dd3,
   coord_bump_loop_8deb, slot_rec_gate_8dfc, boss_advance_8e11, hold_timer_8e60,
   mode4_gate_8e86],
  {
    0x18ed3: makeShell(()=>R.gen[0x18ed3], 0x18ed3, stage_gate_service_8ed3.spans, "__idio_8ed3"),
    0x18f18: makeShell(()=>R.gen[0x18f18], 0x18f18, script_cmd_dispatch_8f18.spans, "__idio_8f18"),
    0x18fa9: makeShell(()=>R.gen[0x18fa9], 0x18fa9, cmd_pack_spawn_8fa9.spans, "__idio_8fa9"),
    0x18fcc: makeShell(()=>R.gen[0x18fcc], 0x18fcc, cmd_flag_reset_8fcc.spans, "__idio_8fcc"),
    0x18fdf: makeShell(()=>R.gen[0x18fdf], 0x18fdf, cmd_input_wait_8fdf.spans, "__idio_8fdf"),
    0x19039: makeShell(()=>R.gen[0x19039], 0x19039, cmd_init_9039.spans, "__idio_9039"),
    0x1904e: makeShell(()=>R.gen[0x1904e], 0x1904e, cmd_record9_load_904e.spans, "__idio_904e"),
    0x19086: makeShell(()=>R.gen[0x19086], 0x19086, cmd_stage_reset_9086.spans, "__idio_9086"),
    0x190bc: makeShell(()=>R.gen[0x190bc], 0x190bc, cmd_rts_90bc.spans, "__idio_90bc"),
    0x190bd: makeShell(()=>R.gen[0x190bd], 0x190bd, cmd_boot_chain_90bd.spans, "__idio_90bd"),
    0x190c9: makeShell(()=>R.gen[0x190c9], 0x190c9, cmd_count_load_90c9.spans, "__idio_90c9"),
    0x190d1: makeShell(()=>R.gen[0x190d1], 0x190d1, cmd_arena_init_90d1.spans, "__idio_90d1"),
    0x1910a: makeShell(()=>R.gen[0x1910a], 0x1910a, cmd_hint80_910a.spans, "__idio_910a"),
    0x1911e: makeShell(()=>R.gen[0x1911e], 0x1911e, cmd_hint03_911e.spans, "__idio_911e"),
    0x1912d: makeShell(()=>R.gen[0x1912d], 0x1912d, cmd_mode_trip_912d.spans, "__idio_912d"),
    0x1914b: makeShell(()=>R.gen[0x1914b], 0x1914b, cmd_full_spawn_914b.spans, "__idio_914b"),
    0x19168: makeShell(()=>R.gen[0x19168], 0x19168, cmd_flag35_set_9168.spans, "__idio_9168"),
    0x1916f: makeShell(()=>R.gen[0x1916f], 0x1916f, cmd_demo_init_916f.spans, "__idio_916f"),
    0x19191: makeShell(()=>R.gen[0x19191], 0x19191, cmd_f5_reset_9191.spans, "__idio_9191"),
    0x19199: makeShell(()=>R.gen[0x19199], 0x19199, cmd_demo_mode_9199.spans, "__idio_9199"),
    0x191a7: makeShell(()=>R.gen[0x191a7], 0x191a7, cmd_score_init_91a7.spans, "__idio_91a7"),
    0x191bc: makeShell(()=>R.gen[0x191bc], 0x191bc, cmd_score_service_91bc.spans, "__idio_91bc"),
    0x191d0: makeShell(()=>R.gen[0x191d0], 0x191d0, cmd_msg_init_91d0.spans, "__idio_91d0"),
    0x191e0: makeShell(()=>R.gen[0x191e0], 0x191e0, cmd_snd08_91e0.spans, "__idio_91e0"),
    0x191e6: makeShell(()=>R.gen[0x191e6], 0x191e6, cmd_flag5f_3_91e6.spans, "__idio_91e6"),
    0x191ec: makeShell(()=>R.gen[0x191ec], 0x191ec, cmd_flag5f_1_91ec.spans, "__idio_91ec"),
    0x191f2: makeShell(()=>R.gen[0x191f2], 0x191f2, cmd_boss_init_91f2.spans, "__idio_91f2"),
    0x19241: makeShell(()=>R.gen[0x19241], 0x19241, cmd_ptrs_set_9241.spans, "__idio_9241"),
    0x1924c: makeShell(()=>R.gen[0x1924c], 0x1924c, cmd_snd_ind_924c.spans, "__idio_924c"),
    0x19254: makeShell(()=>R.gen[0x19254], 0x19254, cmd_player_reset_9254.spans, "__idio_9254"),
    0x1927a: makeShell(()=>R.gen[0x1927a], 0x1927a, cmd_slot_init_927a.spans, "__idio_927a"),
    0x192ae: makeShell(()=>R.gen[0x192ae], 0x192ae, cmd_relaunch_92ae.spans, "__idio_92ae"),
    0x192b5: makeShell(()=>R.gen[0x192b5], 0x192b5, cmd_hud_set_92b5.spans, "__idio_92b5"),
    0x192c0: makeShell(()=>R.gen[0x192c0], 0x192c0, cmd_flaga5_40_92c0.spans, "__idio_92c0"),
    0x192c6: makeShell(()=>R.gen[0x192c6], 0x192c6, cmd_next_92c6.spans, "__idio_92c6"),
    0x192ce: makeShell(()=>R.gen[0x192ce], 0x192ce, cmd_flag34_set_92ce.spans, "__idio_92ce"),
    0x18800: makeShell(()=>R.gen[0x18800], 0x18800, init_svc_8800.spans, "__idio_8800"),
    0x1881b: makeShell(()=>R.gen[0x1881b], 0x1881b, zp_clear_881b.spans, "__idio_881b"),
    0x18885: makeShell(()=>R.gen[0x18885], 0x18885, box_gate_8885.spans, "__idio_8885"),
    0x18897: makeShell(()=>R.gen[0x18897], 0x18897, p1_service_8897.spans, "__idio_8897"),
    0x188c2: makeShell(()=>R.gen[0x188c2], 0x188c2, skip_tramp_88c2.spans, "__idio_88c2"),
    0x188c9: makeShell(()=>R.gen[0x188c9], 0x188c9, rec_eq4_88c9.spans, "__idio_88c9"),
    0x18945: makeShell(()=>R.gen[0x18945], 0x18945, cmp_pair_8945.spans, "__idio_8945"),
    0x18974: makeShell(()=>R.gen[0x18974], 0x18974, cmp16_ge_8974.spans, "__idio_8974"),
    0x189c5: makeShell(()=>R.gen[0x189c5], 0x189c5, sub16_step_89c5.spans, "__idio_89c5"),
    0x189e9: makeShell(()=>R.gen[0x189e9], 0x189e9, attract_flag_89e9.spans, "__idio_89e9"),
    0x189f7: makeShell(()=>R.gen[0x189f7], 0x189f7, mode34_89f7.spans, "__idio_89f7"),
    0x18a6e: makeShell(()=>R.gen[0x18a6e], 0x18a6e, geom_gate_8a6e.spans, "__idio_8a6e"),
    0x18b12: makeShell(()=>R.gen[0x18b12], 0x18b12, slot_rec_load_8b12.spans, "__idio_8b12"),
    0x18b25: makeShell(()=>R.gen[0x18b25], 0x18b25, stage_slot_svc_8b25.spans, "__idio_8b25"),
    0x18b47: makeShell(()=>R.gen[0x18b47], 0x18b47, neg_scan_3e3f_8b47.spans, "__idio_8b47"),
    0x18b56: makeShell(()=>R.gen[0x18b56], 0x18b56, pad_hint_gate_8b56.spans, "__idio_18b56"),
    0x18bbc: makeShell(()=>R.gen[0x18bbc], 0x18bbc, far_skip_8bbc.spans, "__idio_18bbc"),
    0x18bc8: makeShell(()=>R.gen[0x18bc8], 0x18bc8, timer_tick1_8bc8.spans, "__idio_18bc8"),
    0x18be6: makeShell(()=>R.gen[0x18be6], 0x18be6, timer_tick4_8be6.spans, "__idio_18be6"),
    0x18c0a: makeShell(()=>R.gen[0x18c0a], 0x18c0a, swing_svc_8c0a.spans, "__idio_18c0a"),
    0x18c40: makeShell(()=>R.gen[0x18c40], 0x18c40, snd_step_8c40.spans, "__idio_18c40"),
    0x18c50: makeShell(()=>R.gen[0x18c50], 0x18c50, hook_probe_8c50.spans, "__idio_18c50"),
    0x18c5b: makeShell(()=>R.gen[0x18c5b], 0x18c5b, boss_meter_8c5b.spans, "__idio_18c5b"),
    0x18ce4: makeShell(()=>R.gen[0x18ce4], 0x18ce4, wave_count_svc_8ce4.spans, "__idio_18ce4"),
    0x18d0f: makeShell(()=>R.gen[0x18d0f], 0x18d0f, scroll16_step_8d0f.spans, "__idio_18d0f"),
    0x18d3d: makeShell(()=>R.gen[0x18d3d], 0x18d3d, grab_seq_8d3d.spans, "__idio_18d3d"),
    0x18dd3: makeShell(()=>R.gen[0x18dd3], 0x18dd3, port_bump_8dd3.spans, "__idio_18dd3"),
    0x18deb: makeShell(()=>R.gen[0x18deb], 0x18deb, coord_bump_loop_8deb.spans, "__idio_18deb"),
    0x18dfc: makeShell(()=>R.gen[0x18dfc], 0x18dfc, slot_rec_gate_8dfc.spans, "__idio_18dfc"),
    0x18e11: makeShell(()=>R.gen[0x18e11], 0x18e11, boss_advance_8e11.spans, "__idio_18e11"),
    0x18e60: makeShell(()=>R.gen[0x18e60], 0x18e60, hold_timer_8e60.spans, "__idio_18e60"),
    0x18e86: makeShell(()=>R.gen[0x18e86], 0x18e86, mode4_gate_8e86.spans, "__idio_18e86"),
  });
const R=module.exports;
