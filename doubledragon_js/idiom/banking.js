"use strict";
/* idiom 域模块（G2 地道层）— banking：跨 bank 调用/返回桥。 */
const {makeShell, makeDomain}=require("./shell.js");

// 跨 bank 返回桥（$FF2D，JSR 调用点 24 处——全 PRG 最多的公共例程）：
//   PHA; TXA; PHA（存 A/X）; 写 MMC3 R6 命令 ($8000←$87/$86);
//   TSX 读栈上返回地址高字节 $0102,x，<<1（偶/奇 bank 对）写 $8001 数据口，
//   把返回地址所在的 16K 窗口映射进 $8000；随后 CMP $BFFF 魔数：
//   相等 → RTS（窗口=调用方期望值，返回路径就绪）；不等 → BNE 跳过 RTS 落穿
//   远跳机器（$FF5B LDX $BFFF…，出 span）。b190 勘正：旧注相等/不等方向反写。
//   前置双写：#$87→$00EB(影子)+$8000 选 R6 高槽，$0102,X(返回址高字节)<<1|1→$8001；
//   #$86 再选次槽写高字节<<1。span 止于 $FF5A 前。
const far_rts_bridge = {
  name: "far_rts_bridge",
  entryPhys: 0x1ff2d,
  spans: [[0x1ff2d, 0x1ff5a]],
  doc: "跨 bank RTS 桥：存 A/X，按栈上返回地址高字节切换 MMC3 R6 bank 对(#$87/#$86)；尾 CMP $BFFF——相等(A 期望窗口已就位)→RTS，不等→BNE 落穿远跳机器。b190 勘正：旧注 CMP 方向反写。",
};

// 远调用公共收尾（$FC2F，被 $FC40/$FC4F/$FC5E… 十余个 $FCxx 包装 JMP 进入）：
//   PLA 弹包装头压入的调用前 $BFFF 快照（b190 勘正：非返回地址高字节——
//   包装头实证 LDA $BFFF:PHA）；JSR $FF2D（A=旧窗口值，与当前窗口相等即
//   RTS 恢复完成）；RTS 返回调用方。
const far_call_epilogue = {
  name: "far_call_epilogue",
  entryPhys: 0x1fc2f,
  spans: [[0x1fc2f, 0x1fc34]],
  doc: "far 调用尾：PLA 弹调用前 $BFFF 快照入 A，JSR $FF2D（窗口已=旧值即 RTS）返回。b190 精确化弹栈对象。",
};

// —— $FCxx 远调用包装族（10 员，phys $1fc20-$1fcbf，逻辑 $FC20-$FCBF）——
// 契约：R6 切换 $8000 起 16KB 窗（窗高字节即 $BFFF）。包装=进入前换 bank、
// 返回前复原，调用方对 bank 无感知。共同形状四步：
//   ① LDA $BFFF;PHA——当前 bank 影子压栈（该字节兼两职：恢复值 + $FF2D
//     的魔数校验位，影子不符 $FF2D 直接 RTS，防失衡调用换错 bank）；
//   ② LDA #<目标bank>; JSR $FF2D——换入目标 bank；
//   ③ JSR 目标（$8000/$8003/$8006/$8009 跳表槽或 $ABB0，出 span）；
//   ④ 尾派发回原 bank——$FC34 起 9 员共享 JMP $FC2F（far_call_epilogue）；
//     唯 $FC20 把 PLA/JSR $FF2D/RTS 三指令内联在体内，无 JMP。
// 成员间唯一差异=目标 bank 号、JSR 目标、以及 $FC61 额外 TXA/PHA+PLA/TAX
// 保 X 穿越换页。包装体止于 JSR 目标（首个出 span 点）；10 员 doc 本批
// 对照反汇编 ph$1FC20-$1FCBF 逐员核对无误。
const far_wrap_bank5_8000_w7ff = {
  name: "far_wrap_bank5_8000_w7ff",
  entryPhys: 0x1fc20,
  spans: [[0x1fc20, 0x1fc2f]],
  doc: "A→$07FF 后备注(STA $07FF 头字确)；LDA $BFFF/PHA 影子压栈；LDA#$05 JSR $FF2D 切 bank5；JSR $8000 跳表槽。"
      + "体止于 JSR $8000（首出 span 点），落穿 $FC2F epilogue(PLA/JSR $FF2D/RTS) 弹回——勘：旧注『尾派发 "
      + "$FC2F』措辞失准，本员系落穿非经共享 JMP（与头注④『唯 $FC20 无 JMP』口径合一）。b228 勘。",
};
const far_wrap_bank5_8003 = {
  name: "far_wrap_bank5_8003",
  entryPhys: 0x1fc34,
  spans: [[0x1fc34, 0x1fc43]],
  doc: "压 $BFFF 影子，切 bank5 JSR $8003，尾派发 $FC2F。",
};
const far_wrap_bank2_8000 = {
  name: "far_wrap_bank2_8000",
  entryPhys: 0x1fc43,
  spans: [[0x1fc43, 0x1fc52]],
  doc: "压 $BFFF 影子，切 bank2 JSR $8000，尾派发 $FC2F。",
};
const far_wrap_bank4_8003 = {
  name: "far_wrap_bank4_8003",
  entryPhys: 0x1fc52,
  spans: [[0x1fc52, 0x1fc61]],
  doc: "压 $BFFF 影子，切 bank4 JSR $8003，尾派发 $FC2F。",
};
const far_wrap_bank4_8006_x = {
  name: "far_wrap_bank4_8006_x",
  entryPhys: 0x1fc61,
  spans: [[0x1fc61, 0x1fc74]],
  doc: "LDA $BFFF PHA；TXA PHA(X 一并压栈保形)；LDA#$04 JSR $FF2D 切 bank4；PLA TAX；JSR $8006；"
      + "尾 JMP $FC2F 派发。体逐字节合。b243 全符。",
};
const far_wrap_bank2_8003 = {
  name: "far_wrap_bank2_8003",
  entryPhys: 0x1fc74,
  spans: [[0x1fc74, 0x1fc83]],
  doc: "压 $BFFF 影子，切 bank2 JSR $8003，尾派发 $FC2F。",
};
const far_wrap_bank4_8000 = {
  name: "far_wrap_bank4_8000",
  entryPhys: 0x1fc83,
  spans: [[0x1fc83, 0x1fc92]],
  doc: "压 $BFFF 影子，切 bank4 JSR $8000，尾派发 $FC2F。",
};
const far_wrap_bank2_8006 = {
  name: "far_wrap_bank2_8006",
  entryPhys: 0x1fc92,
  spans: [[0x1fc92, 0x1fca1]],
  doc: "压 $BFFF 影子，切 bank2 JSR $8006，尾派发 $FC2F。",
};
const far_wrap_bank6_abb0 = {
  name: "far_wrap_bank6_abb0",
  entryPhys: 0x1fcb0,
  spans: [[0x1fcb0, 0x1fcbf]],
  doc: "压 $BFFF 影子，切 bank6 JSR $ABB0，尾派发 $FC2F。",
};

// —— 第一百六十三批（2026-12-07）：$FCxx far 包装族第 10 员 + bank2 $8000 跳表槽 #4 ——
// 用户浏览器实测第二关通关后到达 $FCA1 族（通关结算带），b162 后判据冷单实证：
// 本 15B 窗 [1fca1,1fcb0) 恰卡在已证 far_wrap_bank2_8006($1FC92) 与
// far_wrap_bank6_abb0($1FCB0) 之间，字节与两者逐字段同构（再生 ROM 取证）：
//   AD FF BF LDA $BFFF / 48 PHA / A9 02 LDA #$02 / 20 2D FF JSR $FF2D /
//   20 09 80 JSR $8009 / 4C 2F FC JMP $FC2F。
// 唯一静态调用者 JSR $FCA1@phys$18c50 属已证 hook_probe_8c50（scriptcmd 脚本命令，
// 经表派发）——冷因=该脚本命令此前所有带从未派发，非死码（通关结算触发，活体）。
// 兄弟成员全热（$1FC23 h=5.3万/$1FC34 h=750万/$1FC92 h=315万/$1FCB0 h=875万），
// 等价性由 routine_equiv stage2 黑盒随状态对拍覆盖（同族先例 b126d/b130，无手写 impl）。
const far_wrap_bank2_8009 = {
  name: "far_wrap_bank2_8009",
  entryPhys: 0x1fca1,
  spans: [[0x1fca1, 0x1fcb0]],
  doc: "压 $BFFF 影子，切 bank2 JSR $8009（跳表槽 #4→$ACCF），尾派发 $FC2F。调用者=已证 hook_probe_8c50 脚本命令派发；第二关通关带活体（用户实测+6-bin 冷单 b163 转正）。",
};
// bank2 $8000 跳表第 4 槽（前三槽 0x08000/0x08003/0x08006 已证）。目标 $ACCF：
// LDA #$60→JSR $C000→BCS 尾；LDA $0643 计数 6 位左移入 $29:$2A、ADC #$20、
// JSR $ABFE、LDA #$00/LDY #$20→JSR $AC7B、STX $05BC、DEC $0643、RTS。
// $ACCF 字节带已在 TBL-AC95 静态数据窗账内（b121 注"accf 已证只读"）——
// 本槽证明其兼有代码入口角色（数据窗与冷代码入口重叠，hist 两侧均 0 不冲突），
// Preserve Uncertainty：不改写 b121 历史行，双角色注记于此。
// JSR $8009 静态站共 2：本包装 $1FCA9、phys$12b1b(b12 视角) hist=0。
const bank2_tramp_accf_8009 = {
  name: "bank2_tramp_accf_8009",
  entryPhys: 0x08009,
  spans: [[0x08009, 0x0800c]],
  doc: "bank2 跳板 #4：JMP $ACCF（$0643 计数 6 位移位→$ABFE/$AC7B→STX $05BC/DEC 返回）。JSR 站 2 处 hist=0；入口=已证 far_wrap_bank2_8009 之尾跳。",
};

// $EC6C：MMC3 提交序列。STA $E000（命令锁存）→ $EC71 DEX/BNE×$0C 短延时
// （已证 timing/delay_x_dex，绕开其 span 逐指令派发）→ JSR $F5E0 →
// JSR $FC34（已证 far_wrap_bank5_8003，b208 勘：旧注『bank2』名号笔误）→
// JMP $EC57（出 span 已证尾：PLA 吞返回址 + JSR $FF2D + PLA 取命令字节→$EB
// + STA $8000 选行提交 + JMP $EC21——第二 PLA→$EB 序 b208 实化）。
const mmc3_commit_ec6c = {
  name: "mmc3_commit_ec6c",
  entryPhys: 0x1ec6c,
  spans: [[0x1ec6c, 0x1ec71], [0x1ec74, 0x1ec7d]],
  doc: "STA $E000 锁存 + $EC71 DEX/BNE×$0C 延时(已证让位) + JSR $F5E0/$FC34(bank5) + JMP $EC57 已证选行提交尾。",
};

// $8081：far 向量跳板（JMPI 族首个收编——语义勘明：手工 PHA 压返回对
// #$80/#$A2（先 $80 后 $A2，栈顶=$A2），JMPI ($0029 纯间接跳，far 目标 RTS
// 弹栈 +1 落 $80A3 指令边界，无指令中点落点）。JSR $86DF 取槽游标；
// $43,x 非负或 #$7F → 出 span 路（b208 勘：旧注『已证 $85D2 路』不实——
// BPL/BEQ 实落 span 尾 $80A3 RTS 本体，与 rts_85d2 无关，该注系 bank4 语境
// 误植）；否则 $43,x&$7F 加倍查表 $80A4,y → $29:$2A，压 #$80/#$A2，
// JMPI 出 span；far RTS→$80A3 RTS。
const far_vector_trampoline_8081 = {
  name: "far_vector_trampoline_8081",
  entryPhys: 0x18081,
  spans: [[0x18081, 0x180a4]],
  doc: "JSR $86DF；$43,x 非负|#$7F→span 尾 $80A3 RTS；否则 ($43,x&$7F)×2 查 $80A4,y→$29:$2A、压 #$80/#$A2、JMPI ($0029 出 span；far RTS 弹回 $80A3 RTS。",
};
// $8825：far 向量派发主环件（JSR $8825）：JSR $98E4/$8ED3；$34&7 非零→$8849；
// $0424·2 查表 $884D → $29:$2A，压 #$4888，JMPI；far RTS 弹回 $8849（边界）
// → JSR $948F → RTS。
const far_dispatch_8825 = {
  name: "far_dispatch_8825",
  entryPhys: 0x18825,
  spans: [[0x18825, 0x1884d]],
  doc: "JSR $98E4/$8ED3；$0424 查表压 #\$4888 JMPI；far RTS→$8849 JSR $948F RTS。",
};

// —— 第三十八批（2026-12-02）：$FEC4/$FEFD MMC3 R6 影子批量提交对 ——
// $FEC4（JSR 点 $C09D/$C210/$C47B/$CDA3）：四段同形提交——$00EB←#$82/#$83/#$84/#$85
//   记命令号并写 $8000 命令口，再把影子值 $049C/$049D/$049E/$049F 写 $8001 数据口。
//   RTS $FEFC；$FEFD 起为下例程。
const mmc3_r6_latch4_fec4 = {
  name: "mmc3_r6_latch4_fec4",
  entryPhys: 0x1fec4,
  spans: [[0x1fec4, 0x1fefD]],
  doc: "$049C-$049F 四个影子值依次经命令号 #$82-#$85 提交到 MMC3 R6 命令口 $8000/数据口 $8001；RTS $FEFC。",
};
// $FEFD（全 PRG 字节扫 JSR 恰 13 站 + JMP phys$1C009 即 log $C009）：条件门——$E9 位7=1
//   且 $00EC==$C0 且 $0498!=$40。三条件全满足才落到 $FF0F：$80 A9/$80 8D 两条 2 字节
//   NOP 后，$FF13 的 $EB 00 在 NMOS 2A03 上是 **SBC #$00 而非占位伪指令**——C=0（即
//   $0498<$40，CMP 留下的进位）时 A 先减 1。任一不满足 → 三处分支跳 NOP 对内部入口
//   $FF10（LDA #$80 → $8000）。两路汇于 $FF15：$0498→$8001；$FF1E A=#$81 → $00EB 与 $8000，
//   $0499→$8001。RTS $FF2C，
//   $FF2D 起为已证 far_rts_bridge。五带实测三条件门恒不满足（$FF0F/$FF11/$FF13 零执行）。
const mmc3_r6_latch2_gated_fefd = {
  name: "mmc3_r6_latch2_gated_fefd",
  entryPhys: 0x1fefd,
  spans: [[0x1fefd, 0x1ff2d]],
  doc: "$E9 位7 / $00EC==$c0 / $0498!=$40 三条件门选路：全满足→$FF0F 路（NOP 对内 $FF13 系 SBC #$00，"
      + "C=0 时 A 先减 1）以 A 写 $8000；任一不满足→分支跳 $FF10（LDA #$80→$8000）。两路均续 "
      + "$0498→$8001，再 #$81→$00EB+$8000、$0499→$8001；RTS $FF2C。入口=全 PRG 扫 JSR 恰 13 站 "
      + "+JMP $C009。五带实测三条件门恒不满足（$FF0F/$FF11/$FF13 零执行），故满足路为静态推断。"
      + "b210 勘：旧注站点数 14→13；『$00EB←#$80→$8000』不实（#$80 是 $FF10 的立即数，$00EB 收的 "
      + "是 #$81）；『$EB 00 伪指令』不实（NMOS 上是带借位减法，可改 A）；旧注漏满足路的 $8001←$0498。",
};


// ---- 40 批 ----
// $C00C：far 调用跳板 JMP $FCB0（JSR $100b1 bank4 脚本站点击）。

// $C006：bank7 $C000 跳表第 2 项——JMP $FC20 尾调已证 far_wrap_bank5_8000_w7ff
// （bank4 脚本站点 JSR $C006@log$80b1→phys$100b1 热 5646×/2 万帧；其余 xrefs
// 命中为跨窗口假位/别名）。$C009 兄弟项 JMP $FEFD 属未证带，不随本批。
const far_jump_bank5_c006 = {
  name: "far_jump_bank5_c006",
  entryPhys: 0x1c006,
  spans: [[0x1c006, 0x1c009]],
  doc: "JMP $FC20——$C000 跳表项，尾调 bank5 远包装 far_wrap_bank5_8000_w7ff。",
};
const far_thunk_c00c = {
  name: "far_thunk_c00c",
  entryPhys: 0x1c00c,
  spans: [[0x1c00c, 0x1c00f]],
  doc: "far 调用跳板：JMP $FCB0。入口=JSR $C00C 恰 1 站 phys$100b1（已证 slot_state_tick_806e bank4 脚"
      + "本站点击，15.7K 热；b215 字节确）。$C000 far 表共 5 项（$C000→$E2E6/$C003→$D652/$C006→"
      + "$FC20/$C009→$FEFD/$C00C→$FCB0，全字节亲验）；$FCB0 唯此表项进入。b215 全符。",
};


// —— 41 批：bank2 / bank4 的 $8000 三跳板（far 包装与脚本 JSR 的固定落点）——
// 两 bank 的 $8000/$8003/$8006 各是一条绝对 JMP（同逻辑址、不同 bank 各一体）。
// JSR 静态调用点由 ROM 字节扫（tools/xrefs.js）权威计数。
const bank2_tramp_stage_8000 = {
  name: "bank2_tramp_stage_8000",
  entryPhys: 0x08000,
  spans: [[0x08000, 0x08003]],
  doc: "bank2 跳板 #1：JMP $800E（舞台模式门）——4c 0e 80 字节确。b220 勘：旧注『JSR 调用点 7 处』系跨 bank "
      + "同形式误归属——JSR $8000 式全库 7 站按 far 包装正名分隶：$FC2C∈far_wrap_bank5_8000_w7ff→bank5 "
      + "跳板（phys$14000 JMP $8026）、$FC8C∈far_wrap_bank4_8000→bank4 跳板 #1、本员静态明确站仅 "
      + "$FC4C（∈far_wrap_bank2_8000）；$BAA8/$A67C/$A39A/$A448 四站属主随运行时 bank 视图。9.6K 热观察保留。"
      + "b220 勘。",
};
const bank2_tramp_sched_8003 = {
  name: "bank2_tramp_sched_8003",
  entryPhys: 0x08003,
  spans: [[0x08003, 0x08006]],
  doc: "bank2 跳板 #2：JMP $AD00（已证 timer_clear_if_flag34_8 对象调度主环）——4c 00 ad 确。b220 勘：旧注『JSR "
      + "调用点 3 处』误归属——三站按 far 包装分隶：$FC3D∈far_wrap_bank5_8003→bank5 $8003（phys$14003 "
      + "JMP $8196）、$FC5B∈far_wrap_bank4_8003→bank4 跳板 #2（scenegate，本批 b220 闭合）、本员唯 "
      + "$FC7D（∈已证 far_wrap_bank2_8003——旧注『末者出自』半知未彻）。9.4K 热观察保留。b220 勘。",
};
const bank2_tramp_a800_8006 = {
  name: "bank2_tramp_a800_8006",
  entryPhys: 0x08006,
  spans: [[0x08006, 0x08009]],
  doc: "bank2 跳板 #3：JMP $A800（三连 JSR $A85E + $3A/$05B2 变更门）——4c 00 a8 确。b220 勘：旧注『JSR 调用点 "
      + "2 处』半数误归属——$FC6E∈far_wrap_bank4_8006_x 实指 bank4 $8006（phys$10006 JMP $BEC7），本员 "
      + "明确站仅 $FC9B（∈已证 far_wrap_bank2_8006）。9.4K 热观察保留。b220 勘。",
};
const bank4_tramp_scrolltick_8000 = {
  name: "bank4_tramp_scrolltick_8000",
  entryPhys: 0x10000,
  spans: [[0x10000, 0x10003]],
  doc: "bank4 跳板 #1：JMP $8020（已证 slot_scroll_tick_8020）——字节 4c 20 80 确。JSR $8000 式共 7 站："
      + "log $BAA8/$A67C/$A39A/$A448/$FC2C/$FC4C/$FC8C（跨 bank，bank4 视图归属以运行时为准）；"
      + "14.1K 热（全 PRG 第 3 热单点）观察保留。b219 全符。",
};
const bank4_tramp_scenegate_8003 = {
  name: "bank4_tramp_scenegate_8003",
  entryPhys: 0x10003,
  spans: [[0x10003, 0x10006]],
  doc: "bank4 跳板 #2：JMP $A1C8（已证 scenemode scene_gate_a1c8）——4c c8 a1 确。入口=JSR $8003 式 far 形式 "
      + "静态明确站 $FC5B（∈已证 far_wrap_bank4_8003 正文，b220 与 bank2 #2 勘对分隶闭合）。9.4K 热观察保留。"
      + "b220 全符。",
};
const bank4_tramp_bec7_8006 = {
  name: "bank4_tramp_bec7_8006",
  entryPhys: 0x10006,
  spans: [[0x10006, 0x10009]],
  doc: "bank4 跳板：JMP $BEC7(=prop_anchor_setup_bec7 巨员，冷路径五带 6 次观测)。入口(bank7 固定窗)="
      + "JSR 恰 2 站 $FC6E/$FC9B(xrefs 字确)。体 3 字节合。b247 全符。",
};


// —— 第六十四批（2026-12-03）：$FF5A 远桥守卫失败尾 ——
// $FF5A：NOP/LDX $BFFF/NOP #$EA 后落穿已证 nmi_vector_dispatch_ff60。入口=已证
// far_rts_bridge span $FF57 CMP $BFFF BNE(桥守卫失败支)。五带 0 转移(守卫失败
// 即桥表错配，正常流程不触发)——勘正：前次取证 grep 误配，实测窄窗 0 命中。
const far_guard_tail_ff5a = {
  name: "far_guard_tail_ff5a",
  entryPhys: 0x1ff5a,
  spans: [[0x1ff5a, 0x1ff60]],
  doc: "far_rts_bridge 守卫失败尾：重取 $BFFF 后落穿已证 NMI 向量派发。入口=已证 span $FF57 BNE；五带 0 转移。",
};
module.exports = makeDomain("banking", [far_rts_bridge, far_call_epilogue,
  far_wrap_bank5_8000_w7ff, far_wrap_bank5_8003, far_wrap_bank2_8000,
  far_wrap_bank4_8003, far_wrap_bank4_8006_x, far_wrap_bank2_8003,
  far_wrap_bank4_8000, far_wrap_bank2_8006, far_wrap_bank6_abb0,
  mmc3_commit_ec6c, far_vector_trampoline_8081, far_dispatch_8825,
  mmc3_r6_latch4_fec4, mmc3_r6_latch2_gated_fefd, far_thunk_c00c, far_jump_bank5_c006,
  bank2_tramp_stage_8000, bank2_tramp_sched_8003, bank2_tramp_a800_8006,
  bank4_tramp_scrolltick_8000, bank4_tramp_scenegate_8003, bank4_tramp_bec7_8006,
  far_guard_tail_ff5a, far_wrap_bank2_8009, bank2_tramp_accf_8009],
  {
    0x1ff2d: makeShell(()=>BK.gen[0x1ff2d], 0x1ff2d, far_rts_bridge.spans, "__idio_ff2d"),
    0x1fc2f: makeShell(()=>BK.gen[0x1fc2f], 0x1fc2f, far_call_epilogue.spans, "__idio_fc2f"),
    0x1fc20: makeShell(()=>BK.gen[0x1fc20], 0x1fc20, far_wrap_bank5_8000_w7ff.spans, "__idio_fc20"),
    0x1fc34: makeShell(()=>BK.gen[0x1fc34], 0x1fc34, far_wrap_bank5_8003.spans, "__idio_fc34"),
    0x1fc43: makeShell(()=>BK.gen[0x1fc43], 0x1fc43, far_wrap_bank2_8000.spans, "__idio_fc43"),
    0x1fc52: makeShell(()=>BK.gen[0x1fc52], 0x1fc52, far_wrap_bank4_8003.spans, "__idio_fc52"),
    0x1fc61: makeShell(()=>BK.gen[0x1fc61], 0x1fc61, far_wrap_bank4_8006_x.spans, "__idio_fc61"),
    0x1fc74: makeShell(()=>BK.gen[0x1fc74], 0x1fc74, far_wrap_bank2_8003.spans, "__idio_fc74"),
    0x1fc83: makeShell(()=>BK.gen[0x1fc83], 0x1fc83, far_wrap_bank4_8000.spans, "__idio_fc83"),
    0x1fc92: makeShell(()=>BK.gen[0x1fc92], 0x1fc92, far_wrap_bank2_8006.spans, "__idio_fc92"),
    0x1fcb0: makeShell(()=>BK.gen[0x1fcb0], 0x1fcb0, far_wrap_bank6_abb0.spans, "__idio_fcb0"),
    0x1ec6c: makeShell(()=>BK.gen[0x1ec6c], 0x1ec6c, mmc3_commit_ec6c.spans, "__idio_ec6c"),
    0x18081: makeShell(()=>BK.gen[0x18081], 0x18081, far_vector_trampoline_8081.spans, "__idio_8081"),
    0x18825: makeShell(()=>BK.gen[0x18825], 0x18825, far_dispatch_8825.spans, "__idio_8825"),
    0x1fec4: makeShell(()=>BK.gen[0x1fec4], 0x1fec4, mmc3_r6_latch4_fec4.spans, "__idio_fec4"),
    0x1fefd: makeShell(()=>BK.gen[0x1fefd], 0x1fefd, mmc3_r6_latch2_gated_fefd.spans, "__idio_fefd"),
    0x1c00c: makeShell(()=>BK.gen[0x1c00c], 0x1c00c, far_thunk_c00c.spans, "__idio_c00c"),
    0x1c006: makeShell(()=>BK.gen[0x1c006], 0x1c006, far_jump_bank5_c006.spans, "__idio_c006"),
    0x08000: makeShell(()=>BK.gen[0x08000], 0x08000, bank2_tramp_stage_8000.spans, "__idio_b2_8000"),
    0x08003: makeShell(()=>BK.gen[0x08003], 0x08003, bank2_tramp_sched_8003.spans, "__idio_b2_8003"),
    0x08006: makeShell(()=>BK.gen[0x08006], 0x08006, bank2_tramp_a800_8006.spans, "__idio_b2_8006"),
    0x10000: makeShell(()=>BK.gen[0x10000], 0x10000, bank4_tramp_scrolltick_8000.spans, "__idio_b4_8000"),
    0x10003: makeShell(()=>BK.gen[0x10003], 0x10003, bank4_tramp_scenegate_8003.spans, "__idio_b4_8003"),
    0x10006: makeShell(()=>BK.gen[0x10006], 0x10006, bank4_tramp_bec7_8006.spans, "__idio_b4_8006"),
    0x1ff5a: makeShell(()=>BK.gen[0x1ff5a], 0x1ff5a, far_guard_tail_ff5a.spans, "__idio_ff5a"),
    0x1fca1: makeShell(()=>BK.gen[0x1fca1], 0x1fca1, far_wrap_bank2_8009.spans, "__idio_fca1"),
    0x08009: makeShell(()=>BK.gen[0x08009], 0x08009, bank2_tramp_accf_8009.spans, "__idio_b2_8009"),
  });
const BK=module.exports;
