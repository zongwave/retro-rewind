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
 * 0 转移）。冷 handler 的 op 码是否出现于已录关卡流之外属未证边界，如实注记。b68 扩窗 log$8800-$8B55（phys$18800-$18b56）：TBL-884D 28 对 far 派发本地端 15 例程入本域+表窗 56B 登记；idx4/$8968 等远端项已由 entities 证明，$8B56 起远端 handler 群归 b69 */
const {makeShell, makeDomain}=require("./shell.js");

const stage_gate_service_8ed3 = {
  name: "stage_gate_service_8ed3", entryPhys: 0x18ed3, spans: [[0x18ed3, 0x18f18]],
  doc: "关卡门前服务：$34 bit7 分两路查 $3C/$3D 手柄掩码与 $0432/$0433 端口——任一按下→JSR 未证 $D140 RTS；未按下→$34|=2、$35&=~$40 后按 $0422 索引已证 TBL-959E 非零则 $35|=40、JSR 已证 $FC20 #12。入口=已证 far_dispatch_8825 站点 $8828+tape_long/fuzz_long 实测 4558/4816×、far 中段 1×/2×。",
};
const script_cmd_dispatch_8f18 = {
  name: "script_cmd_dispatch_8f18", entryPhys: 0x18f18, spans: [[0x18f18, 0x18f6d]],
  doc: "关卡脚本命令派发：JSR 已证 $92D5 同步 $2B:$2C→清 $3E-$42/$CF/$0446/$0447/$044A/$044B/$36 bit3/$37 bit3→op=($2B),0→$0424，X=ASL(op) 进位分表：TBL-8F6D(低 op 0-$1C)/TBL-8FA5($80/$81)→$29:$2A，压 $8F/$6B 伪返回→jmpi（出 span）；尾 $8F6C RTS=handler 回程续跑点。入口=17 静态站点+四带实测 1×级；冷 op 出表注记。",
};
const cmd_pack_spawn_8fa9 = {
  name: "cmd_pack_spawn_8fa9", entryPhys: 0x18fa9, spans: [[0x18fa9, 0x18fcc]],
  doc: "op 低段/92AE 中继 handler：X=0→JSR $9039/$904E/$8FDF；零则 $92F7 装载(已证,Y=$0D)+dec $0425+X 递增≤2 循环；尾 JSR $8FCC+已证 $FEFD RTS。入口=TBL-8F6D idx0+jmpi 站点 (18f69) 实测 1×。",
};
const cmd_flag_reset_8fcc = {
  name: "cmd_flag_reset_8fcc", entryPhys: 0x18fcc, spans: [[0x18fcc, 0x18fdf]],
  doc: "$C1==$0C 时预置 $4C/$4D=2、$C9/$CA=$7F，否则直通 RTS。入口=带内 $8FC5/$8FC8 JSR 实测(18fc5) 1×。",
};
const cmd_input_wait_8fdf = {
  name: "cmd_input_wait_8fdf", entryPhys: 0x18fdf, spans: [[0x18fdf, 0x1902f]],
  doc: "候键装载：$C1==$0C 且 $3C&$3D/$3C/$3D 与 $0432/$0433 组合判定→lda 1 经 $9006 写 $0425；否则 ldy #$0C 读记录 ($2B),$0C→$0425，非零再按 $3C bit7 选 X、查 TBL-902F[$0425] 回写 $0425，PLA 还原 X。中段入口 $9002/$9006=同 span 落穿/JMP。入口=(18fb1) 实测 1×。",
};
const cmd_init_9039 = {
  name: "cmd_init_9039", entryPhys: 0x19039, spans: [[0x19039, 0x1904e]],
  doc: "$0498=4、$0499=($2B,X)，ldy #$0B 读 ($2B),X→$C1,X/$C2,X 双写 RTS。入口=(18fab) JSR 实测 1×。",
};
const cmd_record9_load_904e = {
  name: "cmd_record9_load_904e", entryPhys: 0x1904e, spans: [[0x1904e, 0x19086]],
  doc: "记录流 9 字节顺序装载 ($2B),1..9→$04A8-$04B0 直线 RTS。入口=(18fae)+(190a3) JSR 实测。",
};
const cmd_stage_reset_9086 = {
  name: "cmd_stage_reset_9086", entryPhys: 0x19086, spans: [[0x19086, 0x190bc]],
  doc: "关卡重置：JSR 已证 $9450($3E/$42 清)→$0498=4/$0499=$5A/$0490=$10/$C5=$1E→ldy #$0A 读 ($2B),$0A→$0427→JSR $904E+已证 $FEFD→$0429=0、$0427&3==2 则 A=#$83 否则 $00→$CD RTS。入口=TBL-8F6D idx1+jmpi (18f69) 实测 1×。",
};
const cmd_rts_90bc = {
  name: "cmd_rts_90bc", entryPhys: 0x190bc, spans: [[0x190bc, 0x190bd]],
  doc: "空命令（TBL-8F6D idx2 与 idx23 双表位）：单字节 RTS。入口=jmpi (18f69) 实测 1×。",
};
const cmd_boot_chain_90bd = {
  name: "cmd_boot_chain_90bd", entryPhys: 0x190bd, spans: [[0x190bd, 0x190c9]],
  doc: "TBL-8F6D idx3：JSR $9039+$904E+已证 $FEFD 后 RTS。入口=TBL 对 raw 实测；四带 0 观测=op 码门控（证据式）。",
};
const cmd_count_load_90c9 = {
  name: "cmd_count_load_90c9", entryPhys: 0x190c9, spans: [[0x190c9, 0x190d1]],
  doc: "TBL-8F6D idx4：ldy #$01 读 ($2B),1→$0428 RTS。表对 raw 实测；四带 0 观测=op 码门控。",
};
const cmd_arena_init_90d1 = {
  name: "cmd_arena_init_90d1", entryPhys: 0x190d1, spans: [[0x190d1, 0x1910a]],
  doc: "TBL-8F6D idx5：$0490=$12/$0499=$5A、JSR $FEFD、$4A/$4B|=4、$80/$81=1、$77/$78=$C9D5、$63/$64=0、$43/$44=$56、$04B0=7 RTS。表对 raw 实测；四带 0 观测=op 码门控。",
};
const cmd_hint80_910a = {
  name: "cmd_hint80_910a", entryPhys: 0x1910a, spans: [[0x1910a, 0x1911e]],
  doc: "TBL-8F6D idx6：JSR 已证 $FC20 #$3E、ldy #$01 读 ($2B),1|$80→$0480、$0481=$80 RTS。表对 raw 实测；四带 0 观测。",
};
const cmd_hint03_911e = {
  name: "cmd_hint03_911e", entryPhys: 0x1911e, spans: [[0x1911e, 0x1912d]],
  doc: "TBL-8F6D idx10：同族 hint：($2B),1|$80→$0480、$0481=$03 RTS。表对 raw 实测；四带 0 观测。",
};
const cmd_mode_trip_912d = {
  name: "cmd_mode_trip_912d", entryPhys: 0x1912d, spans: [[0x1912d, 0x1914b]],
  doc: "TBL-8F6D idx8：$36|=80、$37|=80、$0422==2 则 JSR $FC20 #$FB 落穿 #$0A 支，否则直 JSR #$0A RTS（$9145 缺口块自此销账）。表对 raw 实测；四带 0 观测。",
};
const cmd_full_spawn_914b = {
  name: "cmd_full_spawn_914b", entryPhys: 0x1914b, spans: [[0x1914b, 0x19168]],
  doc: "TBL-8F6D idx9：X=0 JSR $9039/$904E/$8FDF、$0426=$0E、$34&=~$20、JSR 已证 $9450+已证 $FEFD RTS（$9161 中段=已注记站点落此 span）。表对 raw 实测；四带 0 观测。",
};
const cmd_flag35_set_9168 = {
  name: "cmd_flag35_set_9168", entryPhys: 0x19168, spans: [[0x19168, 0x1916f]],
  doc: "TBL-8F6D idx11：$35|=1 RTS。表对 raw 实测；四带 0 观测。",
};
const cmd_demo_init_916f = {
  name: "cmd_demo_init_916f", entryPhys: 0x1916f, spans: [[0x1916f, 0x19191]],
  doc: "TBL-8F6D idx12：$F2/$F5/$F6=0、JSR 未证 $CF31、JSR $FC20 #$3D、$0490=$09/$0499=$5A、JSR $FEFD、$F3=$81 RTS。$CF31 未证透明注记。表对 raw；四带 0 观测。",
};
const cmd_f5_reset_9191 = {
  name: "cmd_f5_reset_9191", entryPhys: 0x19191, spans: [[0x19191, 0x19199]],
  doc: "TBL-8F6D idx13：$F5=0、JSR 未证 $CF83 RTS（未证透明注记）。表对 raw；四带 0 观测。",
};
const cmd_demo_mode_9199 = {
  name: "cmd_demo_mode_9199", entryPhys: 0x19199, spans: [[0x19199, 0x191a7]],
  doc: "TBL-8F6D idx15：$F5=0、$34|=8、JSR 未证 $CFBB RTS（未证透明注记）。表对 raw；四带 0 观测。",
};
const cmd_score_init_91a7 = {
  name: "cmd_score_init_91a7", entryPhys: 0x191a7, spans: [[0x191a7, 0x191bc]],
  doc: "TBL-8F6D idx18：$0643=$1D、$0665/$0666/$0668/$0669=0、$F5=0、尾 sta $f6=已证 $E885 命令表读点、$04A5=0、$F2=0 RTS。表对 raw；四带 0 观测。",
};
const cmd_score_service_91bc = {
  name: "cmd_score_service_91bc", entryPhys: 0x191bc, spans: [[0x191bc, 0x191d0]],
  doc: "TBL-8F6D idx7 入口（亦属 $91A7 落穿变体族中段）：$F6=0、$04A5=0、JSR $FC20 #$3D RTS（自 $91BA 落穿变体族中段注记）。表对 raw；四带 0 观测。",
};
const cmd_msg_init_91d0 = {
  name: "cmd_msg_init_91d0", entryPhys: 0x191d0, spans: [[0x191d0, 0x191e0]],
  doc: "TBL-8F6D idx14：$04A5=0、$0643=$17、JSR $FC20 #$3D RTS。表对 raw；四带 0 观测。",
};
const cmd_snd08_91e0 = {
  name: "cmd_snd08_91e0", entryPhys: 0x191e0, spans: [[0x191e0, 0x191e6]],
  doc: "TBL-8F6D idx19：JSR 已证 $FC20 #$08 RTS。表对 raw；四带 0 观测。",
};
const cmd_flag5f_3_91e6 = {
  name: "cmd_flag5f_3_91e6", entryPhys: 0x191e6, spans: [[0x191e6, 0x191ec]],
  doc: "$065F=3 RTS。表对 raw；四带 0 观测。",
};
const cmd_flag5f_1_91ec = {
  name: "cmd_flag5f_1_91ec", entryPhys: 0x191ec, spans: [[0x191ec, 0x191f2]],
  doc: "$065F=1 RTS。表对 raw；四带 0 观测。",
};
const cmd_boss_init_91f2 = {
  name: "cmd_boss_init_91f2", entryPhys: 0x191f2, spans: [[0x191f2, 0x19241]],
  doc: "TBL-8F6D idx20 大装载：JSR $FC20 #$40、$F5/$F6=0、JSR 未证 $CF31、$065F=$82、$C3-$C5=$13、$47-$49=$7F、$40-$42=$82、$4E-$50/$CB-$CD=0、$0490=$09/$0499=$5A、JSR $FEFD、$F2=0、$F3=$83 RTS。表对 raw；四带 0 观测。",
};
const cmd_ptrs_set_9241 = {
  name: "cmd_ptrs_set_9241", entryPhys: 0x19241, spans: [[0x19241, 0x1924c]],
  doc: "$042A=$20、$042B=$0B RTS。表对 raw；四带 0 观测。",
};
const cmd_snd_ind_924c = {
  name: "cmd_snd_ind_924c", entryPhys: 0x1924c, spans: [[0x1924c, 0x19254]],
  doc: "ldy #$01 读 ($2B),1→JSR 已证 $FC20 RTS。表对 raw；四带 0 观测。",
};
const cmd_player_reset_9254 = {
  name: "cmd_player_reset_9254", entryPhys: 0x19254, spans: [[0x19254, 0x1927a]],
  doc: "JSR $927A→$F9=0、$0427/$04B0/$04A8-$04AF=0 九写 RTS。表对 raw；四带 0 观测。",
};
const cmd_slot_init_927a = {
  name: "cmd_slot_init_927a", entryPhys: 0x1927a, spans: [[0x1927a, 0x192ae]],
  doc: "X=2 槽位初始化：$77,X=$B0、$80/$AD/$B6/$9B/$43,X=0、$92,X=$50、$4A,X=2、$BF,X=$1E、$C7,X=$09、$3C,X=$A0、$0490=$13/$0499=$5A、JSR $FEFD RTS（E 缝 24 条缺口块自此销账）。入口=带内已入 span $9254 JSR@9256 唯一静态点。",
};
const cmd_relaunch_92ae = {
  name: "cmd_relaunch_92ae", entryPhys: 0x192ae, spans: [[0x192ae, 0x192b5]],
  doc: "TBL-8F6D idx25：$F9=0 后 JMP $8FA9（$8F18 壳外再入 $8FA9 壳——跨壳让位沿 b66 stage_advance 先例）。表对 raw；四带 0 观测。",
};
const cmd_hud_set_92b5 = {
  name: "cmd_hud_set_92b5", entryPhys: 0x192b5, spans: [[0x192b5, 0x192c0]],
  doc: "$063F=3、$042A=$10 RTS。表对 raw；四带 0 观测。",
};
const cmd_flaga5_40_92c0 = {
  name: "cmd_flaga5_40_92c0", entryPhys: 0x192c0, spans: [[0x192c0, 0x192c6]],
  doc: "$04A5=$40 RTS。表对 raw；四带 0 观测。",
};
const cmd_next_92c6 = {
  name: "cmd_next_92c6", entryPhys: 0x192c6, spans: [[0x192c6, 0x192ce]],
  doc: "命令续取（TBL-8F6D idx28+TBL-8FA5 idx0 raw 实测）：PLA×2 弃伪返回、inc $0423 步进记录、JMP $8F18 重入派发。表 raw+派发语义；四带 0 观测。",
};
const cmd_flag34_set_92ce = {
  name: "cmd_flag34_set_92ce", entryPhys: 0x192ce, spans: [[0x192ce, 0x192d5]],
  doc: "TBL-8FA5 idx1 raw 实测：$34|=1 RTS。四带 0 观测=op 码门控。",
};

const init_svc_8800 = {
  name: "init_svc_8800", entryPhys: 0x18800, spans: [[0x18800, 0x1881b]],
  doc: "脚本子系统初始化：JSR zp_clear_881b／已证 $955A／$956F／$95AD→$0423=0、$0361=0、$0362=0→JSR 已证 $8F18 取首命令→RTS。入口=已证 stage_init_chain_94fe 静态站点 phys$19513+未证宿主 phys$1ee7e（tape_long 实测 1×，宿主边界如实注记）。",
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
  doc: "JSR 已证 $92D5 同步记录指针→记录 4 字节 ($2B),1..4 与 $d0-$d3 逐字节比对，任一不等跳尾 $88EF RTS；全等→inc $0423+JSR 已证 $8F18。入口=TBL-884D idx2 raw 坐实；四带 0 观测=模式门控（沿 b62/b66 证据式）。",
};
const cmp_pair_8945 = {
  name: "cmp_pair_8945", entryPhys: 0x18945, spans: [[0x18945, 0x18958]],
  doc: "记录双字节与槽值比较：($2B),X/($2B),X+1 对 $d0,X/$d1,X；双等→Y+2 SEC，不等 CLC。入口=已证 script_flag_dispatch_88f0 span 内 JSR 站点 $8903/$8925（静态，随宿主既有带证据）。",
};
const cmp16_ge_8974 = {
  name: "cmp16_ge_8974", entryPhys: 0x18974, spans: [[0x18974, 0x18990]],
  doc: "16 位记录值≥槽值判定：($2B):Y 大端减 $d0,X；≥0→Y+1 SEC；否则 JSR 已证 $8990，CS→RTS，NC→JSR sub16_step_89c5 后 CLC。入口=已证 $88F0 span 内 JSR 站点 $8915/$8937（静态，随宿主证据）。",
};
const sub16_step_89c5 = {
  name: "sub16_step_89c5", entryPhys: 0x189c5, spans: [[0x189c5, 0x189e9]],
  doc: "槽坐标步进逼近：保 Y 后窥控制字节 ($2B),1；X==0 查 bit5、X==2 查 bit1，命中则 $d0,X 16 位减 1，否则不动 RTS。入口=本批 cmp16_ge_8974 站点 $898B（与已证 $89A1 例程镜像结构，静态）。",
};
const attract_flag_89e9 = {
  name: "attract_flag_89e9", entryPhys: 0x189e9, spans: [[0x189e9, 0x189f7]],
  doc: "$07FE bit1 为零→inc $0423+JSR 已证 $8F18；置位→直通 RTS。入口=TBL-884D idx8 表对 raw 实测；四带 0 观测=op/模式门控（证据式）。",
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
  doc: "X=0/1 依次查 $3E/$3F：任一为正→SEC；双负→CLC。入口=实测 (1888a)->(18b47) 715/974×+静态 $8A02/$8A4E（本批 mode34）/$8E01（B 窗未证注记）+far 中段 (1ec26) 落点观测。",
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
   neg_scan_3e3f_8b47],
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
  });
const R=module.exports;
