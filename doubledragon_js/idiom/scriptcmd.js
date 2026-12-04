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
 * 0 转移）。冷 handler 的 op 码是否出现于已录关卡流之外属未证边界，如实注记。 */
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
   cmd_flag34_set_92ce],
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
  });
const R=module.exports;
