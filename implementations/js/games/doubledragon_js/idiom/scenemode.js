"use strict";
/* idiom 域模块（G2 地道层）— scenemode：$0422 场景模式派发门与 X/Y 现场
 * 存取尾（bank6 五门两尾 + bank4 一门）。门禁前导把 X/Y 压栈后按 $0422
 * 模式值派发；恢复尾成对弹回——TXA PHA/TYA PHA ↔ PLA TAY/PLA TAX 配对
 * （scene_gate_a1c8 的 #$0D 支直达已证 slot_loop_restore_a228 即互证）。 */
const {makeShell, makeDomain}=require("./shell.js");

// $BA70：JSR 入口（主帧服务链 phys$1EDAE）。压 X/Y；$0422==3 门禁（$D3/$D2 零、
// $D1<3）后正文：$0399 相位计数、$03A1-$03A4 装载、$0435 选 $19 目标、$0653,x×4
// 槽位环（$BB4B,x 表基址 + $D0:$D1+$80 差值 abs→$2D:$2E，界内 $70 判定清槽）。
// 36 批扩界：[1ba70,1bb46)，出口=$BB3F BCS 落 $BB46 已证恢复尾；$BB41 LDA#0
// 支路界内汇尾；$BB4B 起为表数据（界外）。无 JSR（字节级核验）。
const scene_gate_ba70 = {
  name: "scene_gate_ba70",
  entryPhys: 0x1ba70,
  spans: [[0x1ba70, 0x1bb46]],
  doc: "压 X/Y；场景3门禁后正文：$0399 相位/$19 目标/$0653,x 四槽差值判定；BCS 落已证 $BB46 尾。",
};
// $BB46：PLA TAX PLA TAY RTS——bank6 场景路径共享恢复尾。入口=前邻 $BB41 落穿（$BB41=
// LDA #$00 + STA **$0399**，其本身由 $BA89 JMP 进入），另有 BCS@$BB3F、BEQ@$BB5E、JMP@$BBA1。
// b211 勘：旧注把这一路写成『LDA #0 STA $0653,x』——$0653,x 清零环属隔壁 $BD80（xy_restore_bd8d
// 的落穿前驱），两个恢复尾张冠李戴。
const xy_restore_bb46 = {
  name: "xy_restore_bb46",
  entryPhys: 0x1bb46,
  spans: [[0x1bb46, 0x1bb4b]],
  doc: "PLA TAX PLA TAY RTS——场景 X/Y 现场共享恢复尾。入口=前邻 $BB41（LDA #$00+STA $0399）落穿，另 "
      + "有 BCS@$BB3F、BEQ@$BB5E、JMP@$BBA1。b211 勘：旧注把前驱写作『STA $0653,x』（实写 $0399；"
      + "$0653,x 清零环是 $BD80，属 xy_restore_bd8d 的前驱）。",
};
// $BC14：JSR 入口（phys$1EDB1）。压 X/Y；$0422==2→JMP $BCDA（b116 已证 pause_door_bcda）；
// 其余正文：$039C/$039D 清零、$BC31 环（$D1==1 且 $D0>=$F8 系判定）…
// 36 批扩界：[1bc14,1bcc9)，出口=三支落 $BC0D（冷区派发）、两支+JMP 落已证
// $BCC9 恢复尾。无 JSR（字节级核验）。
const scene_gate_bc14 = {
  name: "scene_gate_bc14",
  entryPhys: 0x1bc14,
  spans: [[0x1bc14, 0x1bcc9]],
  doc: "压 X/Y；$0422 门后正文 $039C/$039D 清零与 $BC31 判定环；出口落已证 $BCC9 尾或冷 $BC0D。",
};
// $BCC9：PLA TAX PLA TAY RTS——bank6 共享恢复尾，多处尾缀共用。JMP 入口恰 4 站
// （$BC0D/$BC2E/$BD18/$BD3E，形如 LDA #$00 + STA $039B + JMP $BCC9，$BC0A STA $039B 亲验）；
// 另有分支入口 BNE@$BC67、BCS@$BC6F、BNE@$BCDF、BEQ@$BCFA、BEQ@$BD20。b211 逐句对拍全符。
const xy_restore_bcc9 = {
  name: "xy_restore_bcc9",
  entryPhys: 0x1bcc9,
  spans: [[0x1bcc9, 0x1bcce]],
  doc: "PLA TAX PLA TAY RTS——bank6 场景收尾式 JMP 目标的共享恢复尾。",
};
// $BD41：压 X/Y；$0422==9→出界 $BD9A；==6→JMP $BE12（冷）；其余正文：
// $00F9 零且 $04A5&7+1 计 Y，$0653,x 五槽轮询放号（Y<9 环绕）；全占则
// $BD80 清零环。36 批扩界：[1bd41,0x1bd8d)，出口=两支落已证 $BD8D 恢复尾。
// 无 JSR（字节级核验）。$BD92 兄弟支=LDA#$12 后 JMP $BD8D，b116 转正 spawn_timer_arm_bd92（span 内 JMP 站派发）。
const scene_gate_bd41 = {
  name: "scene_gate_bd41",
  entryPhys: 0x1bd41,
  spans: [[0x1bd41, 0x1bd8d]],
  doc: "压 X/Y；$0422 门后 $0653,x 五槽轮询放号/清零环；出口落已证 $BD8D 尾（==9 支出界 $BD9A）。",
};
// $BD8D：PLA TAX PLA TAY RTS——$BD80 清零环（LDX #0；STA $0653,x；INX；TXA；CMP #5；BCC 自环）
// 环出口的落穿收束。另有分支入口 BNE@$BD55、BCS@$BD7E、BEQ@$BDAF、BCC@$BDC5 与 JMP×3
// （$BD97/$BE0A/$BE42）。b211 逐句对拍全符。
const xy_restore_bd8d = {
  name: "xy_restore_bd8d",
  entryPhys: 0x1bd8d,
  spans: [[0x1bd8d, 0x1bd92]],
  doc: "PLA TAX PLA TAY RTS——$BD80 清零环后共享恢复尾。",
};
// $BCDA（b116）：scene_gate_bc14 的 mode==2 出界支（$BC23 JMP，span 内 JMP 站
// 覆盖派发直落）。热证=advL3/advL4 带（$1bcda 执行 15.8k instr）。门链：手柄
// 锁存 $0034 & #$20 置→JMP 已证 $BCC9 尾；$0424 ∈ {#$08,#$81}→落穿 $BD1B；
// $04A5>=$40→落穿 $BD1B；$039D==0→落穿 $BD1B；$039D==#$81→JMP $BCC9（已置不
// 重复动作）；否则置备：$039D=#$81、$0480=#$83、$0481|=#$80、$039C=#$FF、
// JSR $FC20(A=#$51 音效队列，已证)、JMP $BCC9。
const pause_door_bcda = {
  name: "pause_door_bcda",
  entryPhys: 0x1bcda,
  spans: [[0x1bcda, 0x1bd41]],
  doc: "mode2 出界门链：$34&#$20→$BCC9 尾；$0424∈{8,81}/$04A5>=$40/$039D==0 三支落穿 $BD1B；$039D==#$81 直达尾；置备臂 $039D=#$81+$0480/$0481/$039C 写+JSR $FC20(#$51)→尾。" +
       "b153' span 延长 [..,1bd41)：含共享尾 $BD3E JMP $BCC9(4C C9 BC，备/解两臂共用的『→尾』正主，落点首跑证=b152 已验 pause 带 hist=55)；span 尾贴已证 $BD41 右界。",
};
// $BD1B（b116）：$BCDA 门链落穿体（双入口：$BCE6/$BCEE/$BCF6 beq 站 + $BCF1
// bcs 站，均在 pause_door_bcda span 内，覆盖派发无缝接力）。$039D==#$82→JMP
// 已证 $BCC9；否则解除臂：$039D=#$82、$0480=#$83、$0481&=#$7F、JSR $FC20
// (A=#$50)、$039C=#$00、JMP $BCC9。与 $BCDA 备/解臂成对（音 #\$51/#$50）。
const pause_latch_bd1b = {
  name: "pause_latch_bd1b",
  entryPhys: 0x1bd1b,
  spans: [[0x1bd1b, 0x1bd3e]],
  doc: "$BCDA 落穿体：$039D==#$82→$BCC9 尾；否则 $039D=#$82、$0480=#$83、$0481&=#$7F、JSR $FC20(#$50)、$039C=0→尾。",
};
// $BD92（b116）：$0490=#$12 + JMP 已证 $BD8D 尾。被引=已证 scene_mode9_service_
// bd9a span 内 JMP $BD92 站（span 内 JMP 站覆盖派发）；热证=advL3/advL4 带。
// 与 span[0x1bd8d,0x1bd92) 共享尾相邻（JMP 站无缝接力）。
const spawn_timer_arm_bd92 = {
  name: "spawn_timer_arm_bd92",
  entryPhys: 0x1bd92,
  spans: [[0x1bd92, 0x1bd9a]],
  doc: "$0490=#$12 后 JMP 已证 $BD8D 尾（mode9 挂位到限的定时重备支）。",
};
// $A1C8（bank4）：压 X/Y； → BEQ $A228（已证
// slot_loop_restore_a228，压弹配对互证）；否则 JSR $A22D 续行（出 span）。
const scene_gate_a1c8 = {
  name: "scene_gate_a1c8",
  entryPhys: 0x121c8,
  spans: [[0x121c8, 0x121d3]],
  doc: "压 X/Y；$0422==$0D→出 span $A228 恢复尾（已证）；否则 JSR $A22D（出 span）。",
};

// ---- 39 批：bank6 $ABxx-$B9xx 场景模式服务族 ----
// $ABB0（far 调用 JSR $FCB9 进入，主帧每拍高频）：按 $BF,x 对象类、$0361,x、
// $0422 场景模式、$039C 旗标组门链；模式 7→$ABD0 支、模式 4→$ABE4 支按 $0359,x/
// $0435/$04A5 定步长 $19=1..2，再按 $0359,x 门控+以 $92,x 对 #$40 比较定方向（<#$40
// 加 $19、≥#$40 减 $19），把 ±$19 加减压入 $77,x（槽 X 坐标低字节）；其余落点
// $AC21 RTS 出口；$BF,x==$1B/$0361,x==4 亦 $AC21/$AC22 出；$039C=0→$AC21，
// 非 0 无匹配模式 JMP $AC4E 出 span。b197 补两模式门控差异：模式 4 仅
// $0359,x∈{0,3} 修正（0 比 $92、3 固定减），模式 7 $0359,x∈{1,3} 固定减、==2 固定
// 加、其余 RTS；$AC22=下一例程入口直落（旧注只记 $AC21 一出口）。
const pace_gate_abb0 = {
  name: "pace_gate_abb0",
  entryPhys: 0x1abb0,
  spans: [[0x1abb0, 0x1ac22]],
  doc: "far 入门链：$BF,x==$1B→RTS、$0361,x==4→落 $AC22、$0422=4/7 双支（门控不同：模式 4 限 $0359,x∈{0,3}，模式 7 限 {1,2,3}，b197 补）定 $19=1..2 后按 $92,x#$40 定向 ±$19 修 $77,x；$039C 门 0→RTS/非 0→JMP $AC4E。",
};
// $B1B0（JSR $EDA8 主帧）：$0422==8/0A →落穿 $B1BE 正文（未证冷体）；否则
// JMP $B25C 下一模式门（已证入口）。
const scene_svc_gate_b1b0 = {
  name: "scene_svc_gate_b1b0",
  entryPhys: 0x1b1b0,
  spans: [[0x1b1b0, 0x1b1be]],
  doc: "$0422==8 或 ==$0a → 落穿 $B1BE 正文（出 span）；否则 JMP 已证 $B25C 下一模式门。入口=已证 "
      + "主帧环 JSR $EDA8（全 PRG 唯一站）。b211 逐句对拍全符。",
};
// $B25C：$0422==9 门→落穿 $B266；否则 JMP $B375。
const scene_svc_gate_b25c = {
  name: "scene_svc_gate_b25c",
  entryPhys: 0x1b25c,
  spans: [[0x1b25c, 0x1b266]],
  doc: "$0422==9 门→落穿 $B266（出 span）；否则 JMP $B375（已证下一门）。",
};
// $B375：$0422==3 门→落穿 $B37F；否则 JMP $B5AF。
const scene_svc_gate_b375 = {
  name: "scene_svc_gate_b375",
  entryPhys: 0x1b375,
  spans: [[0x1b375, 0x1b37f]],
  doc: "$0422==3 → 落穿 $B37F（出 span）；否则 JMP 已证 $B5AF 下一模式门。入口=JMP phys$1B263（全 "
      + "PRG 无 JSR 站）。b211 逐句对拍全符。",
};
// $B5AF：$0422==6 门→落穿 $B5B9；否则 JMP $B7F5。
const scene_svc_gate_b5af = {
  name: "scene_svc_gate_b5af",
  entryPhys: 0x1b5af,
  spans: [[0x1b5af, 0x1b5b9]],
  doc: "$0422==6 门→落穿 $B5B9（出 span）；否则 JMP $B7F5（已证下一门）。入口=JMP @phys$1B37C（已证 "
      + "scene_svc_gate_b375 正文，唯一站）。b213 逐句对拍全符。",
};
// $B7F5：$0422==7 门→落穿 $B7FF；否则 JMP $B8F3。
const scene_svc_gate_b7f5 = {
  name: "scene_svc_gate_b7f5",
  entryPhys: 0x1b7f5,
  spans: [[0x1b7f5, 0x1b7ff]],
  doc: "$0422==7 门→落穿 $B7FF（出 span）；否则 JMP $B8F3（已证下一门）。入口=JMP @phys$1B5B6（b5af "
      + "正文，唯一站）。b213 逐句对拍全符。",
};
// $B8F3：$0422==0E 门→落穿 $B8FD；否则 JMP $B914（已证 RTS 汇集）。
const scene_svc_gate_b8f3 = {
  name: "scene_svc_gate_b8f3",
  entryPhys: 0x1b8f3,
  spans: [[0x1b8f3, 0x1b8fd]],
  doc: "$0422==#$0E 门→落穿 $B8FD（出 span）；否则 JMP $B914（已证 RTS 汇）。入口=JMP @phys$1B7FC（b7f5 "
      + "正文，唯一站）。b213 逐句对拍全符。",
};
// $B914：本模式链末端 RTS 汇集。b218：静态进入=JMP 恰 1 站 $B8FA（已证 scene_svc_gate_b8f3 正文
// $0422≠$0E 取支，4c 14 b9 确）+ $B912 BPL 环尽尾落穿；旧注『各模式门』超记（静态仅单门）。
const scene_svc_rts_b914 = {
  name: "scene_svc_rts_b914",
  entryPhys: 0x1b914,
  spans: [[0x1b914, 0x1b915]],
  doc: "场景模式服务链末端 RTS 汇集。入口=JMP 恰 1 站 $B8FA（已证 scene_svc_gate_b8f3 正文取支）+ $B912 "
      + "环尽落穿（b218 注修：旧注各模式门超记，静态仅单门）；$0B914=RTS 字节确。b218 全符。",
};

// —— 41 批：bank2 $800E 舞台模式门（bank2 跳板表第 1 项的正文，含 $8048 关断支）——
// 跳表实证（phys$08000 起）：JMP $800E / JMP $AD00 / JMP $A800 / JMP $ACCF。
// JSR $A073 后四条件串联门：$C1==#$11 / $3E 为负 / $4C&$C0==$C0 / $0420==0，
// 任一门不过 → 落穿已证 $8058（slot_scan_8058）。全过且 $0643<$0F：$E8 |= 1；
// $0643==0 时经跳板 $C006（JMP $FC20 far 往返）连发 #$00、#$52；INC $0643；RTS。
// $0643>=$0F（$802D BCS）→ $8048：$E8 &= ~1；$04A5&$03==3 → 落穿已证 $8058，否则 RTS。
const stage_gate_e8bit_800e = {
  name: "stage_gate_e8bit_800e",
  entryPhys: 0x0800e,
  spans: [[0x0800e, 0x08058]],
  doc: "JSR 已证 $A073 后四条件串联门：$c1==#$11 / $3e 为负 / $4c&$c0==$c0 / $0420==0，任一不过 → "
      + "落穿已证 slot_scan_8058($8058)。全过且 $0643<$0f：$e8|=#$01；$0643==0 时经已证 $C006 "
      + "（$C000 跳表项 → JMP $FC20 远包装）连发 #$00、#$52；INC $0643；RTS。$0643>=$0f → $8048："
      + "$e8&=#$fe，再 $04a5&$03==3 才落穿 $8058，否则 $8057 RTS。入口=phys$08000 跳表第 1 项。"
      + "b211 逐句对拍全符。"
      // P5b10 带内动态(tape play1 f3227-6000，workshop/evidence/p5b10_frame_gate_and_scan_gate.md §2；
      // 仅注释，doc 字段全仓无消费者，已 grep 证实 ⇒ 零运行时影响)：**只适用于 bank2 这份拷贝**。
      // 链进入 787/2773 帧，787 次全部走「判定1 $c1!=$11 → bne $8058」落穿扫描环；$8048/intro/$8057
      // 三条支路带内 **0 次执行** ⇒ 「$04a5&$03==3 是帧级闸门」这一读法在本带无从验证(该支路没跑过)，
      // 真正的进入频次限制在本例程**上游**(bank7 跳板家族，每帧那条是 ph$1fc34，本链那条是 ph$1fc43)。
      // $04a5 在相邻进入之间恰好 +1(784 次 1、2 次回绕) ⇒ 它是逻辑 tick 计数而非视频帧计数，
      // tick ≈ 每 1-3 个视频帧一次(多为 2)：任何「每视频帧一次运动更新」的假设都不成立。
      ,
};


// —— 第四十二批（2026-12-03）：bank2 $A0B6-$A0E8 场景脚本尾块族。
// 重大勘正：tilescan 旧口径把 $A0B7-$A0C4 记为 heat=0"数据"——实为 _S 存根
// 热区不产热 tile 的假象；20000 帧前驱探针（/tmp/predprobe.js，包装 cpu.step
// 记 pc 转移）实证整条链每帧热行：$800E→$A073(已证加载器)→RTS→本族
// $A0B6→$A0C5→$A0CB→$A0D7→$A0E1→$A0E6→$A0CE RTS。且 $A0D7/$A0E1 体与
// bank4 已证 main_slot_scan_a1d3（$A1D3-$A228）逐字节同构（dual-dock 孪生）。
// 尾块入口 $A0B6：RTS 头 + X←$0359 + 记录双字节合成 A，查等值表 $A0C1,x。
const scenestream_tail_a0b6 = {
  name: "scenestream_tail_a0b6",
  entryPhys: 0x0a0b6,
  spans: [[0x0a0b6, 0x0a0c5]],
  doc: "RTS；X=$0359；A=|($12),x 合成字节 ⊕ (hi),y（| 合并）；$A0C1,x 等值表：#$10→落穿 " +
       "$A0D7、#$02→跳 $A0C5、其余→$A0CE RTS。入口=已证 $A073 加载器 RTS 后落穿（20000 " +
       "帧前驱实证 4931 次/带）。",
};
// $A0C5：表分发体——bit7→#$40 分支(五带零执行)；C 分支(零执行)；汇合 JMP $A0D7。
const scenestream_dispatch_a0c5 = {
  name: "scenestream_dispatch_a0c5",
  entryPhys: 0x0a0c5,
  spans: [[0x0a0c5, 0x0a0cb]],
  doc: "BMI #$40 路 + BCC $A14A 路（两路五带零执行）→ 汇合 JMP $A0D7（出 span 透明）。" +
       "入口=等值表 #$02 落点。 "
      + "BMI/LDY/BCC/JMP 三路口逐字节合。b254 全符。",
};
// $A0CB：JMP $A0D7 跳板。b217 勘：旧注『等值表 #$31 落点+已证 $A0C5 JMP』不合——$A0B7-$A0C4
// 系已证 script_stream_loader_a073 配置表（$065D 变址、$A07D 行读）非派发表；唯一静态入口=
// BNE@$A078（该员头部 $A073 $0422≠9 取支，字节 d0 51 确）。bank7 phys$e0aa/$e73a 两处 CB A0
// 指针字节对记向量候选（机层观察项）。
const jmp_a0d7_a0cb = {
  name: "jmp_a0d7_a0cb",
  entryPhys: 0x0a0cb,
  spans: [[0x0a0cb, 0x0a0ce]],
  doc: "JMP $A0D7。入口=BNE@$A078 唯一站——已证 script_stream_loader_a073 头部 $0422≠9 取支（字节 d0 51 "
      + "确；b217 勘：旧注等值表 #$31 落点+$A0C5 JMP 不合）。bank7 phys$e0aa/$e73a CB A0 向量候选记"
      + "机层观察。b217 勘。",
};
// $A0CE：RTS 汇合尾。b217 勘：入口实为静态双站 = BNE@$A0E6（已证 scenestream_modegate_a0d7 内，
// d0 e6 确）+ BCS@$A0EB（已证 scenestream_walk_a0e8 内，b0 e1 确）；旧注『$A0D7 BNE』错位、
// 『#$21 缺省落点』无据（全 PRG 无 CE A0 向量）。
const rts_a0ce = {
  name: "rts_a0ce",
  entryPhys: 0x0a0ce,
  spans: [[0x0a0ce, 0x0a0d7]],
  doc: "RTS（尾 8 字节 #$02/#$90 垫出 span）。入口=BNE@$A0E6（已证 scenestream_modegate_a0d7）+"
      + "BCS@$A0EB（已证 scenestream_walk_a0e8）双站（b217 勘：旧注 $A0D7 BNE 错位、#$21 缺省"
      + "落点无据）。b217 勘。",
};
// $A0D7：入口=前邻 $A0CB 的 JMP（$A0CB 落在数据/尾区）。$0435==0 → JMP $A1F9（五带零执行）；
// $0422!=6 → BNE $A0CE（入口前 3 字节的共享 RTS，热路径）。==6 才出 span 落 $A0E8：JSR 已证
// $A20F，BCS 同样回 $A0CE RTS；进位清才落 $A0ED（$29:$2A=#$a15f 挂流，续 $D1 判定）。
// b210 勘：旧注『BCS $A0ED』目标错（实 BCS $A0CE；$A0ED 是 C=0 落穿路）；『与 bank4 已证
// main_slot_scan_a1d3 逐字节同构』证伪——本 17 字节乃至 6/8/10/12 字节前缀全 PRG 仅此一现。
const scenestream_modegate_a0d7 = {
  name: "scenestream_modegate_a0d7",
  entryPhys: 0x0a0d7,
  spans: [[0x0a0d7, 0x0a0e8]],
  doc: "$0435==0→JMP $A1F9（零执行）；$0422!=6→BNE $A0CE（入口前 3 字节的共享 RTS，热路径）；==6 出 "
      + "span 落 $A0E8 JSR 已证 $A20F，BCS 仍回 $A0CE RTS，C=0 才落 $A0ED 挂流 $29:$2A=#$a15f。"
      + "入口=$A0CB 的 JMP。b210 勘：BCS 目标旧注作 $A0ED 不实；『bank4 孪生 main_slot_scan_a1d3 "
      + "逐字节同构』全 PRG 无孪生=幻影。",
};

// —— 第九十六批（2026-12-04）：bank11 场景模式服务体（scene_svc_gate 六门的 mode
// 8a/9/e 三体 + 警报挂条子程）。门族已证但整链被主循环 `lda $20df/bne`(PPU 数据口
// 回读门)挡在带外(五带 heat 0)；本批入口=已证门 span 内 beq 分支站(ev3 边界校验)。
// b97 续：m3/m6/m7 三体 + $B99D 倒计时子链 + 表 BA34。——
// —— 第九十七批（2026-12-04）：bank11 场景模式服务体续（m3/m6/m7 三体 + $B99D 倒计时子链）——
// 三主体入口=已证 scene_svc_gate_b375/b5af/b7f5 span 内 beq 分支站(ev3 边界校验)；
// $B99D 入口=本批 m6 内尾jmp $B5D0(链式)。窗口内全部精灵/坐标表随 span 吞。
// —— 第九十八批（2026-12-04）：pace 门冷支体 + bank11 mode5 挂位服务 + pace 尾调度 ——
// —— 第九十九批（2026-12-04）：bank11 mode9/mode6 服务对(ev2/ev3 混合入口) ——
const scene_mode9_service_bd9a = {
  name: "scene_mode9_service_bd9a",
  entryPhys: 0x1bd9a,
  spans: [[0x1bd9a, 0x1be12]],
  doc: "mode 09 挂位调度：x=4..6 找 $3C,x bit7 清者(无→尾)；$0435 定 $19(#$80 直返/==" +
       "1→#$29/其余→#$0B)；inc $039E<$19→JMP 已证 $BD8D 尾；到限清零扫 x=4..6：bit7 " +
       "置→x++ 续；否则 |=#$82、$BF,x=#$1B、$43,x=#$69、$92/$9B/$B6/$80,x=0、$AD,x=" +
       "#$30、inc $039F(=$5 归零)、$77,x=表 $BE0D,Y；JMP $BD92(共享尾 span 内)。表 " +
       "$BE0D(5B) 随 span 吞。入口=已证 scene_gate_bd41 span 内 beq 站 $BD4A(cmp #9，" +
       "doc 预告出界支转正)。cold。",
};
const scene_mode6_door_be12 = {
  name: "scene_mode6_door_be12",
  entryPhys: 0x1be12,
  spans: [[0x1be12, 0x1be45]],
  doc: "mode 06 门闩位：$D1==0 且 $D0==$FF 时按 $04A5(==0 或 ==$80)置 $0480=#$8B 并清/" +
       "置 $0481 bit7；其余直返。三支尾 JMP 已证 $BD8D 共享尾。入口=已证 scene_gate_" +
       "bd41 span 内 JMP 站 $BD50(cmp #6 支，doc 预告冷支转正)。cold。",
};

const pace_phase_gate_ac22 = {
  name: "pace_phase_gate_ac22",
  entryPhys: 0x1ac22,
  spans: [[0x1ac22, 0x1ac4e]],
  doc: "pace $0361,x==4 相支：Y=($0435+1)<<1；$0359,x 阈值梯 $0A/$07/$03/$01 每档 " +
       "Y++(全过 Y=5)；取 $0653,Y&7F==0→RTS、==2→JMP 已证 pace_gate 加 $19 支 $AC09、" +
       "其余→JMP 减支 $AC11。入口=已证 pace_gate_abb0 span 内 beq 站 $ABBB" +
       "(cmp #4)。cold。",
};
const pace_sched_ac4e = {
  name: "pace_sched_ac4e",
  entryPhys: 0x1ac4e,
  spans: [[0x1ac4e, 0x1ac95]],
  doc: "pace 进度带调度：Y=0 环扫表 $AC95 步长 5(阈值项，CMP $77,x BCS 命中即停)，" +
       "读命中记录 4 字节增量→($6e,x/$77,x)与($89,x/$92,x)两 16 位坐标对累加(ADC 进位" +
       "链)，RTS。入口=已证 pace_gate_abb0 span 内 JMP 站 $ABCD($039C!=0 支)。cold。",
};
const scene_mode5_service_bbf2 = {
  name: "scene_mode5_service_bbf2",
  entryPhys: 0x1bbf2,
  spans: [[0x1bbf2, 0x1bc14]],
  doc: "mode 05 挂位服务：$0422==5 且 $D1>=3 且 $0435 定 $19(#$21/$2F/$29)后 $039B 计数环：" +
       "x=表 $BC10,Y 索引 0..6，$3C,x bit7 清 或($43,x==$7F)→挂位 |=#$82、$BF,x=#$13、" +
       "$43,x=#$73；已挂且!=7F→x++ 续扫(x<$7 环回)；尾 LDA #0 STA $039B；共享尾 $BC0D" +
       "(已证 scene_gate_bc14 span 内冷 bne 站)JMP 已证 $BCC9 恢复尾。表 $BC10(4B) 随 span" +
       "吞。入口=已证 scene_gate_bc14 span 内 bpl 站 $BBEA→$BBF2(ev3)。cold。",
};
const pace_sched_tail_bb4f = {
  name: "pace_sched_tail_bb4f",
  entryPhys: 0x1bb4f,
  spans: [[0x1bb4f, 0x1bba4]],
  doc: "pace 尾调度(JSR 体)：压 Y/X；$19=0($0435 支死字节 bne 恒取)；inc $039A，<$8→" +
       "JMP 已证 $BB46 尾；到限扫 x=4..6：$3C,x bit7 置跳过，否则 |=#$82、$0325,x=" +
       "表 $BBA4,Y(Y=$04A5&3，$19==2 再+4)、$BF,x=#$1D、$43,x=#$71、$039A=0；尾 JMP " +
       "已证 $BB46。表 $BBA4(9B) 独立 STATIC-DATA。入口=已证 bank12 scriptcmd span " +
       "[18bc8,18be6) 内 JSR 站 $8BD3→$BB4F(ev2 边界校验)；共享尾 $BC0D 站亦落本族。cold。",
};

const boss_meter_arm_bbac = {
  name: "boss_meter_arm_bbac",
  entryPhys: 0x1bbac,
  spans: [[0x1bbac, 0x1bbf2]],
  doc: "boss 计量挂位分派(JSR 体，boss_meter_8c5b 未证 JSR $BBAC 被调体，b126c §5 移交)：" +
       "压 Y/X 现场；门 $0422==$05 且 $d1>=$03(否则 $1bc08 清 $039b 走尾)；$0435==0→" +
       "LDA #$80 后 bne 恒取直落挂位臂(跳计数阈)、!=0→Y=($0435==1?$2F:$29)；STY $19；" +
       "INC $039b，<$19→尾；到限 X=表 $BC10($04a5&3 索引，表在已证 bbf2 span)→自 X 扫 " +
       "$3c,x(x<7)：bit7 清→落已证 scene_mode5_service_bbf2 $1bbf2 挂位臂($3c|=#$82/" +
       "$bf,x=#$13/$43,x=#$73 后 $1bc08)；bit7 置且 $43,x==$7f→同臂覆写；否则 x++ 续扫。" +
       "尾 $1bc08 $039b=0 + 共享尾 $1bc0d JMP 已证 $BCC9。入口=boss_meter_8c5b span " +
       "[18c5b,18ce4) 内 JSR $BBAC 站(ev2 边界校验)；岛冷块 6($1bbac/$1bbb7/$1bbbd/" +
       "$1bbca/$1bbd2/$1bbe8)随 span 转正；前 8B 表 $BBA4(pace_sched_tail 读)不含。cold。",
};
const scene_mode3_service_b37f = {
  name: "scene_mode3_service_b37f",
  entryPhys: 0x1b37f,
  spans: [[0x1b37f, 0x1b5af]],
  doc: "mode 03 四槽服务：x=3..0 扫 $0653,x——bit7 未置→JSR $B3A1 相位机($B3BE 相>=$6" +
       "重装/$B3D6 倒退支相=0 直接到期，经 $B3B5 统一下 $0653,x|=80)；dec $064e,x 下溢→" +
       "JSR $C000 音效 #$1A(BCS 弃、回滚 inc)→JSR $B3E7 到期相分派(前进 $B403 相+1 读表" +
       " $B512 重装倒计时/倒退 $B421 相-1 读表 $B518，$B44D/$B491 出双条：相位奇偶选指针" +
       "对 $B4CB/$B4CF→$B586 精灵发射器，模式字节表 $B4CB-$B511)；$B521 闪段(表 $B54E 16" +
       "行→$B586)。尾 RTS。入口=已证 scene_svc_gate_b375 span 内 beq 站 $B37F(cmp #3)。cold。",
};
const scene_mode6_service_b5b9 = {
  name: "scene_mode6_service_b5b9",
  entryPhys: 0x1b5b9,
  spans: [[0x1b5b9, 0x1b7f5]],
  doc: "mode 06 双槽服务：x=1..0，$0653,x==0 跳过；bit7 未置→JSR $B5D3 装挂($0649,x=4/" +
       "$064e,x=0/$0644,x=$0653,x-1/置 bit7)；dec $064e,x 下溢→JSR $B5EC 相服务(已证 " +
       "JSR $C000 音效(表 $B7D9/$B7DE 选择，$B7D9 首项 $FF=静音哨兵跳过)、BCS 弃；否则" +
       "JSR $B669 按结构表 $B6ED/$B6EE-$B779 双发 $B586 精灵/或 $B62F 剧本写流($B6BF 记录" +
       "表→($29),Y 步进 4（b207 寻址复核），terminator→$05b1=$40 收流)，相--，倒计时=表 $B7E3/$B7E7 负→" +
       "清挂)。尾 jmp 已证 $B99D(本批 scene_svc_countdown_b99d，链式)。表 $B6BF-$B7EB 随 " +
       "span 吞。入口=已证 scene_svc_gate_b5af span 内 beq 站 $B5B9(cmp #6)。cold。",
};
const scene_mode7_service_b7ff = {
  name: "scene_mode7_service_b7ff",
  entryPhys: 0x1b7ff,
  spans: [[0x1b7ff, 0x1b8f3]],
  doc: "mode 07 三槽服务：x=2..0——bit7 未置→JSR $B815 装挂(置 bit7、$0644,x=表 $B899/" +
       "($B8F0,x)、$064e,x=$0649,x=0)；dec $064e,x 下溢→JSR $B82C 相服务(已证 JSR $C000" +
       " 音效 #$0B、BCS 弃；相位游标 $29=$0649,x，$0644,x==1→+2 上限 8 归零、否则-2 负→6；" +
       "倒计时=表 $B89A,Y 负→0；$B86B 出条：指针=$B89B/$B89C,Y、行表 $B89E/$B89F,(Y+$29)" +
       "$B89E,Y→$B586 精灵发射，精灵帧表 $B8C0-$B8F0)。入口=已证 scene_svc_gate_b7f5 " +
       "span 内 beq 站 $B7FF(cmp #7)。cold。",
};
const scene_svc_countdown_b99d = {
  name: "scene_svc_countdown_b99d",
  entryPhys: 0x1b99d,
  spans: [[0x1b99d, 0x1ba34]],
  doc: "五槽视口倒计时服务(共享尾)：x=4..0，$0658,x==0→表 $BA3E 初始化；JSR $B9C7 视口" +
       "判定(双 16 位带 $BA43/$BA4D 与 $00D0:$00D1 比较，落带外→C)；带内→JSR $C000 音效 " +
       "#$80(BCS 弃)+JSR $B9EB 双发精灵(指针表 $BA34(下批 STATIC-DATA)+帧表 $BA55 按 " +
       "$0658,x 索引→$B586，第二发 x+0x20/$1b+2)；dec $0658,x 耗尽→重装 #$03。入口=本批 " +
       "scene_mode6_service_b5b9 尾 jmp 站 $B5D0(链式闭合)。cold。",
};

const scene_mode8a_service_b1be = {
  name: "scene_mode8a_service_b1be",
  entryPhys: 0x1b1be,
  spans: [[0x1b1be, 0x1b25c]],
  doc: "mode 08/0a 服务体：$064a<$1A 且 $064b==0→JSR $B1DF 装填($0649=2/$064a=0/" +
       "$064b=FF/$064e=表$b259,Y 对)，否则 dec $064e 下溢→JSR $B203 出条(#$2A+$064A" +
       " 两字节→$04B1,X HUD 流)；$B240 段 inc $064a/重装 $0649=2/$064e=$064f(负→1)；" +
       "尾 $037A=$064A<<3、RTS。入口=已证 scene_svc_gate_b1b0 span 内 beq 站 $B1B5" +
       "(cmp #8)/$B1B9(cmp #A)。cold(五带 heat 0)，b93 先例+黑盒验收。",
};
const scene_mode9_service_b266 = {
  name: "scene_mode9_service_b266",
  entryPhys: 0x1b266,
  spans: [[0x1b266, 0x1b375]],
  doc: "mode 09 五槽警报服务：x=4..0 扫 $0653,x——bit7 未置→JSR $B27C(装挂：$064e=0、" +
       "置 bit7)；dec $064e,x 下溢→JSR $B28A(已证 JSR $C000 音效 #$23、位旋相移 " +
       "$0649,x(±1 环 0..3)、JSR $B2C0 按表 $B323/$B32D 坐标 JSR $B2F7 出条、$064e,x=2)" +
       "；$B2BA 静默支清 $064e,x。表 $B323/$B32D 随 span 吞。入口=已证 " +
       "scene_svc_gate_b25c 内 beq 站 $B261(cmp #9)。cold。",
};
const scene_modee_service_b8fd = {
  name: "scene_modee_service_b8fd",
  entryPhys: 0x1b8fd,
  spans: [[0x1b8fd, 0x1b914]],
  doc: "mode 0E 五槽服务：x=4..0，$0653,x==0 跳过；bit7 置→JSR 本批 " +
       "scene_alarm_arms_bars_b915；否则 dec $064e,x 下溢→JSR $B92B(同批 span 内)。" +
       "入口=已证 scene_svc_gate_b8f3 内 beq 站 $B8F8(cmp #E)。cold。",
};
const scene_alarm_arms_bars_b915 = {
  name: "scene_alarm_arms_bars_b915",
  entryPhys: 0x1b915,
  spans: [[0x1b915, 0x1b99d]],
  doc: "警报挂载/条带出图子程：$B915 置挂($0653,x|=80、$0649,x=5、$064e,x=0)；$B92B " +
       "出条(JSR 已证 $C000 门 #$06、BCS 弃；相→表 $B982/$B983 坐标对→$04B1,X；" +
       "phase 表 $B992/$B998；尾 $B966 复挂/清挂)；表岛 $B982-$B99C 随 span 吞。" +
       "入口=本批 scene_modee_service_b8fd 内 JSR 站 $B906/$B90E(链式闭合)。cold。",
};

// —— 第九十五批（2026-12-04）：scenestream 冷区簇 $A0E8-$A22A（mode6 步进剧本流）——
// 数据语义：流字节≥0=命令（低 4 位+1→$0653,高 4 位=槽号；bit4→坡道表 $A1EF,Y→$0379，P5b162 勘正：原写 $A1EE 偏一格）；
// #$7F=序列结束；<0=重复计数（$065e 累计）。$065d=步进指针，$0654=快照，$d0/$d1=16 位 X 坐标。
const scenestream_walk_a0e8 = {
  name: "scenestream_walk_a0e8",
  entryPhys: 0x0a0e8,
  spans: [[0x0a0e8, 0x0a15f]],
  doc: "mode6 步进剧本流游标：JSR 本批 stepseq_clamp_a20f，BCS→已证 rts_a0ce；" +
       "装流头 ($29,$2a)=$A15F（$d1!=0）或 $A17A；Y=$065d 逐字节读：负值→$065e 重复计数，" +
       "越限→RTS；#$7F→$065d=0+RTS；否则 sta $19→JSR 本批 stream_quad_range_test_a1a3，" +
       "BCS→$065d++、$0379=#$FF、RTS；否则 $0653,($19>>4)=($19&0f)+1，($19&$10)→" +
       "$0379=$A1EF,($19&0f)（坡道表；P5b162 勘正＝phys$0a14c 字节 b9 ef a1 是 LDA $A1EF,Y，全 ROM 里作 operand 的 $A1EE 零出现），$065d++、RTS。入口=已证 scenestream_modegate_a0d7 " +
       "span 尾（$A0E6 BNE 不取即落穿，同族先例 scenestream_tail_a0b6 落穿入口）。" +
       "cold(五带 heat 0)，沿 b93 静态入口+stage-2 黑盒验收先例。",
};
const stream_quad_range_test_a1a3 = {
  name: "stream_quad_range_test_a1a3",
  entryPhys: 0x0a1a3,
  spans: [[0x0a1a3, 0x0a1c7]],
  doc: "四元阈值比较：Y=($19&0f)*4；($d1,$d0) 与 $A1C7,Y..$A1CA,Y 双 16 位阈值比较，" +
       "落区间→CLC 否则 SEC。入口=本批 scenestream_walk_a0e8 内 JSR 站 $A12B + " +
       "stepseq_advance_a1f9 内 JSR 站 $A200（同批链式闭合）。cold。",
};
const stepseq_advance_a1f9 = {
  name: "stepseq_advance_a1f9",
  entryPhys: 0x0a1f9,
  spans: [[0x0a1f9, 0x0a20f]],
  doc: "步进推进：$065d>=$0A→RTS；JSR 本批 stream_quad_range_test_a1a3，BCS→RTS；" +
       "$0654=$065d；$065d++；RTS。入口=已证 scenestream_modegate_a0d7 span 内 " +
       "JMP 站 $A0DE（$0435==0 支）。cold，b93 先例。",
};
const stepseq_clamp_a20f = {
  name: "stepseq_clamp_a20f",
  entryPhys: 0x0a20f,
  spans: [[0x0a20f, 0x0a22b]],
  doc: "坐标窗判定：($d1,$d0)<$00A0→CLC RTS；>$0170→CLC RTS；窗内→$065d=0（复位于窗内）。" +
       "入口=本批 scenestream_walk_a0e8 首条 JSR（链式）；span 尾让位已证 partner_load_a22b。cold。",
};


// —— 第五十八批（2026-12-03）：E 窗口 $F367/$F39B/$F3DF 模式位服务+场景初始化 ——
// $F367：$35 bit4 门；置位路径 $E0>>3 位判定链决定 $35 bit6 清/置→JSR $F39B
// 成对发射 + LDA #$49 JSR $FC20；bit4 清 RTS 直返。入口=已证 JSR@$EB80
// （帧服务，scr 带热 2165×）；$F392 子段=带内 jmp 汇聚。
const mode_flag_service_f367 = {
  name: "mode_flag_service_f367",
  entryPhys: 0x1f367,
  spans: [[0x1f367, 0x1f39b]],
  doc: "$35 bit4 门（AND#$10 清→RTS 直返）；$E0 三连 LSR 取 bit3 入 C：C=1→bit6 已清(BEQ@$F378)→RTS（幂等门——"
      + "勘：旧注漏记，唯实际翻转才成对发射），否则 &=#$BF 清 bit6→JMP $F392；C=0→第四次 LSR 验 $E0 bit4——"
      + "勘：旧注『$E0 bit3 定 bit6 清/置』低计，bit3 清路实转 bit4 腿：bit4 清→RTS；bit4 置→bit6 已置则 RTS"
      + "（幂等），否则 |=#$40 置 bit6 落穿；$F392 带内汇聚=JSR 已证 dual_flag_flip_f39b＋LDA #$49 JSR $FC20"
      + "＋RTS。入口=已证 JSR@$EB80 ∈ frame_handler_f0（scr 带热 2165×，xrefs 恰 1 站）。b227 勘。",
};
// $F39B：X=Y=0；$35 bit6→Y=1；JSR $F3B3(Y)/JSR $F3B3(Y^1) 双写两态。
// 入口=带内 $F392(经 $F367) + 未证宿主 $F329 静态站点。
const dual_flag_flip_f39b = {
  name: "dual_flag_flip_f39b",
  entryPhys: 0x1f39b,
  spans: [[0x1f39b, 0x1f3b3]],
  doc: "按 $35 bit6 双态各 JSR $F3B3 一次成对 VRAM 写。入口=带内 $F392+未证宿主 $F329。 "
      + "bit6 只换两击次序、双 JSR $F3B3 恒执行注记合。b254 全符。",
};
// $F3DF：场景初始化主链（详见 idiom/scenemode.js 头注）：$35|=#$20 → $FC20/$FD8B/
// $FEB8/$D875/$E214 调色板清零/$F680 头预置/$F69B(#1 字符串)/#$11→$0490 #$30→
// $048F/#$AA→$F480 抽干/$F638/$FCD0/$FD07/$F5BC/$FC20(#1)/$EC=$80/$F0=0/$FEAC/$F1=0 → 等待环{inc $04A5;
// $34&=#$BF|$F47D,X; JSR $EE23; 等 $E0 bit4}(scr 热 $F44C 4330×) → $0422 关卡字
// $94E4,Y 比较更新 → $FEB8/$FC20(#$FC)/$F5DC；$35 &=#$DF RTS。入口=未证宿主
// JSR@$ED79(scr 带实测 1×；boot 600f 无转移——模式切换时触发)。
const scene_init_seq_f3df = {
  name: "scene_init_seq_f3df",
  entryPhys: 0x1f3df,
  spans: [[0x1f3df, 0x1f47d]],
  doc: "场景初始化主链（$1F3DF-$1F47C 全字节确）：$35|=#$20→$FC20(#$00)/$FD8B/$FEB8/$D875/$E214 调色板清零族/"
      + "$F680 头预置/#1 画笔（$F3FB LDA #$80 BNE 恒跳强制 Y=#1，$F3FF LDY #$00 死壳）/#$11→$0490/#$30→"
      + "$048F/A=#$AA $F480 抽干/$F638/$FCD0/$FD07/$F5BC/$FC20(#1)/$EC=#$80——b223 勘：旧注漏 $F0=#$00→JSR "
      + "$FEAC→$F1=#$00 三连（环前一次+环内每轮 $F1=#$00 复归）；等待环{inc $04A5；$34&=#$BF、再并 ($34&$3F"
      + "|$F47D[$0434])；JSR $EE23；候 $E0 bit4}（$F44C 4330× 保留）；环后 $F452 LDA #$80 BEQ 恒不取恒穿过"
      + "（死壳，$F456 恒执行）；$0422 关卡字 $94E4,Y 比较（BEQ/BCC 跳，$0422<$94E4,Y 时更新）→$FEB8/#$FC→"
      + "$FC20/$F5DC；$35 &=#$DF RTS。入口=JSR 恰 1 站 $ED79（宿主未证；scr 带实测 1× 保留）。b223 勘。",
};


// —— 第六十三批（2026-12-03）：$ED0D 主初始化 ——
// $ED0D：RESET 向量(log$FFD9 复位桩 JMP $ED0D，唯一静态入口)后的主初始化序列：
// SEI/CLD+关显示 JSR $FEB8+MMC3 模式 #$06(JSR $FF2D far 桥)+清 $066A/$F3/$F4+
// $066B=#$FF+JSR 已证 $F675(zp_dc_clear)/$FEB8/$FCD0(park)/$D875(62 批 screen_clear_seq)/
// $FEB8/$D86B(62 批 e8_2bit_set 的活变体 $D86B-$D86E，本例程内 JSR)/X=#$34 JSR $D7F9
// (死变体 $D7F7 span 内中段入口——注记：$D7F9=zp_clear_dd_dead 变体族中段，非死支)/
// $FD6E 三参装载+$0435=1/$0434/$0422 清、双字节 $0100→$17 拷贝环、JSR $FC20、
// 已证 JSR @$ED70/$ED73/$ED76/$ED79/$ED85/$ED7C(attract_park_loop/screen_init_a/
// attract_stream_init/scene_init_seq/$FAAA/attract_screen_init 链)+$ED8C JSR 已证
// $E7A2+$ED8F JSR $EEE4(未证注记)——注：$ED8F/$ED92 已在已证 main_frame_loop 带内
// 边界，span 止于 $ED88(已证 main_frame_loop_ed88 起点，让位)。尾落穿已证主循环。
// 入口实测：boot 带(tape_script/boottape_empty)各 1×；五带 attract_park_loop
// JSR@$ED70 各 1× 链证。
const main_init_ed0d = {
  name: "main_init_ed0d",
  entryPhys: 0x1ed0d,
  spans: [[0x1ed0d, 0x1ed88]],
  doc: "RESET 主初始化：关显示+MMC3 模式+清旗标+清屏/清 RAM+attract 链五 JSR，尾落穿已证 main_frame_loop。入口=复位桩 JMP(boot 带实测 1×)。",
};

// —— b126b（2026-12-06）：bank14 $C000 窗 scroll-park 家族（da65 DATA 误标岛；
// 用户实机 Stage1 末屏 wild 刷屏源）。$0644:$0645 = 滚动停留(park)坐标/模式对；
// $d0/$d1/$d8/$d9（$cfc4 变体另加 $d2/$d3/$da/$db）为借道现场：先把 park 对存进
// d8/d9、装 $f5→d0 与模式→d1，jsr 已证 $c14e（滚动服务），回来后回写 park 对并
// pla 复原。调用者=岛1 已证 cmd_* 派发（$19177/$19195/$191a3/$191ed）与
// $18bcf-$18c5b 热例程系（其执行期 $C000 窗=b15，故 b14 侧长期冷）。
const scroll_park_mode4_cf31 = {
  name: "scroll_park_mode4_cf31",
  entryPhys: 0x1cf31,
  spans: [[0x1cf31, 0x1cf3c]],
  doc: "park 装载：$0644=#0、$0645=#4，RTS。",
};
const scroll_park_run_cf3c = {
  name: "scroll_park_run_cf3c",
  entryPhys: 0x1cf3c,
  spans: [[0x1cf3c, 0x1cf83]],
  doc: "push d0/d1/d8/d9；$0644/$0645→d8/d9、$f5→d0、#4→d1；jsr 已证 $c14e；d8/d9→$0644/$0645；pla×4 复原；RTS。 "
      + "PHA×4/装载/JSR frame_service_c14e/回写/PLA×4 逐字节合。b254 全符。",
};
const scroll_park_clear_cf83 = {
  name: "scroll_park_clear_cf83",
  entryPhys: 0x1cf83,
  spans: [[0x1cf83, 0x1cf8c]],
  doc: "park 清零：$0644=#0、$0645=#0，RTS。 "
      + "体逐字节合。b254 全符。",
};
const scroll_park_test_cf8c = {
  name: "scroll_park_test_cf8c",
  entryPhys: 0x1cf8c,
  spans: [[0x1cf8c, 0x1cfbb]],
  doc: "$0645≠0 经 BNE@$CF8F 落 $CF82 直接 RTS；否则装现场后 JMP 共享尾 $CF63(run_cf3c 界内 JSR $C14E 前奏)。"
      + "勘两处：装现场与 run 非同形——本员 $00d1=#$00 而 run 为 #$04(变体核心差异旧注漏记)；括注『界内落穿』系 "
      + "JMP $CF63 直达非落穿。体逐字节合。b254 勘。"
};
const scroll_park_mode2_cfbb = {
  name: "scroll_park_mode2_cfbb",
  entryPhys: 0x1cfbb,
  spans: [[0x1cfbb, 0x1cfc4]],
  doc: "park 装载：$0644=#2、$0645=#2，RTS。 "
      + "#2/#2 装载逐字节合。b255 全符。",
};
const scroll_park_wide_cfc4 = {
  name: "scroll_park_wide_cfc4",
  entryPhys: 0x1cfc4,
  spans: [[0x1cfc4, 0x1d039]],
  doc: "push d0/d1/d8/d9/d2/d3/da/db；d2/d3/da/db=#0；$0644/$0645→d8/d9、$f5→d0、#2→d1；" +
       "jsr 已证 $c14e；d8/d9→$0644/$0645；pla×8 复原；RTS。 "
      + "PHA×8/清零四对/装载/JSR frame_service_c14e/回写/PLA×8 逐字节合。b255 全符。",
};
module.exports = makeDomain("scenemode",
  [scene_gate_ba70, xy_restore_bb46, scene_gate_bc14, xy_restore_bcc9,
   scene_gate_bd41, xy_restore_bd8d, scene_gate_a1c8,
   pace_gate_abb0, scene_svc_gate_b1b0, scene_svc_gate_b25c, scene_svc_gate_b375,
   scene_svc_gate_b5af, scene_svc_gate_b7f5, scene_svc_gate_b8f3, scene_svc_rts_b914, stage_gate_e8bit_800e,
   scenestream_tail_a0b6, scenestream_dispatch_a0c5, jmp_a0d7_a0cb, rts_a0ce, scenestream_modegate_a0d7,
   scenestream_walk_a0e8, stream_quad_range_test_a1a3, stepseq_advance_a1f9, stepseq_clamp_a20f,
   scene_mode8a_service_b1be, scene_mode9_service_b266, scene_modee_service_b8fd, scene_alarm_arms_bars_b915,
   scene_mode3_service_b37f, scene_mode6_service_b5b9, scene_mode7_service_b7ff, scene_svc_countdown_b99d,
   pace_phase_gate_ac22, pace_sched_ac4e, scene_mode5_service_bbf2, pace_sched_tail_bb4f, boss_meter_arm_bbac,
   scene_mode9_service_bd9a, scene_mode6_door_be12,
   pause_door_bcda, pause_latch_bd1b, spawn_timer_arm_bd92,
   mode_flag_service_f367, dual_flag_flip_f39b, scene_init_seq_f3df, main_init_ed0d,
   scroll_park_mode4_cf31, scroll_park_run_cf3c, scroll_park_clear_cf83,
   scroll_park_test_cf8c, scroll_park_mode2_cfbb, scroll_park_wide_cfc4],
  {
    0x1ba70: makeShell(()=>SM.gen[0x1ba70], 0x1ba70, scene_gate_ba70.spans, "__idio_ba70"),
    0x1bb46: makeShell(()=>SM.gen[0x1bb46], 0x1bb46, xy_restore_bb46.spans, "__idio_bb46"),
    0x1bc14: makeShell(()=>SM.gen[0x1bc14], 0x1bc14, scene_gate_bc14.spans, "__idio_bc14"),
    0x1bcc9: makeShell(()=>SM.gen[0x1bcc9], 0x1bcc9, xy_restore_bcc9.spans, "__idio_bcc9"),
    0x1bd41: makeShell(()=>SM.gen[0x1bd41], 0x1bd41, scene_gate_bd41.spans, "__idio_bd41"),
    0x1bd8d: makeShell(()=>SM.gen[0x1bd8d], 0x1bd8d, xy_restore_bd8d.spans, "__idio_bd8d"),
    0x121c8: makeShell(()=>SM.gen[0x121c8], 0x121c8, scene_gate_a1c8.spans, "__idio_a1c8"),
    0x1abb0: makeShell(()=>SM.gen[0x1abb0], 0x1abb0, pace_gate_abb0.spans, "__idio_abb0"),
    0x1b1b0: makeShell(()=>SM.gen[0x1b1b0], 0x1b1b0, scene_svc_gate_b1b0.spans, "__idio_b1b0"),
    0x1b25c: makeShell(()=>SM.gen[0x1b25c], 0x1b25c, scene_svc_gate_b25c.spans, "__idio_b25c"),
    0x1b375: makeShell(()=>SM.gen[0x1b375], 0x1b375, scene_svc_gate_b375.spans, "__idio_b375"),
    0x1b5af: makeShell(()=>SM.gen[0x1b5af], 0x1b5af, scene_svc_gate_b5af.spans, "__idio_b5af"),
    0x1b7f5: makeShell(()=>SM.gen[0x1b7f5], 0x1b7f5, scene_svc_gate_b7f5.spans, "__idio_b7f5"),
    0x1b8f3: makeShell(()=>SM.gen[0x1b8f3], 0x1b8f3, scene_svc_gate_b8f3.spans, "__idio_b8f3"),
    0x1b914: makeShell(()=>SM.gen[0x1b914], 0x1b914, scene_svc_rts_b914.spans, "__idio_b914"),
    0x0800e: makeShell(()=>SM.gen[0x0800e], 0x0800e, stage_gate_e8bit_800e.spans, "__idio_800e"),
    0x0a0b6: makeShell(()=>SM.gen[0x0a0b6], 0x0a0b6, scenestream_tail_a0b6.spans, "__idio_a0b6"),
    0x0a0c5: makeShell(()=>SM.gen[0x0a0c5], 0x0a0c5, scenestream_dispatch_a0c5.spans, "__idio_a0c5"),
    0x0a0cb: makeShell(()=>SM.gen[0x0a0cb], 0x0a0cb, jmp_a0d7_a0cb.spans, "__idio_a0cb"),
    0x0a0ce: makeShell(()=>SM.gen[0x0a0ce], 0x0a0ce, rts_a0ce.spans, "__idio_a0ce"),
    0x0a0d7: makeShell(()=>SM.gen[0x0a0d7], 0x0a0d7, scenestream_modegate_a0d7.spans, "__idio_a0d7"),
    0x0a0e8: makeShell(()=>SM.gen[0x0a0e8], 0x0a0e8, scenestream_walk_a0e8.spans, "__idio_a0e8"),
    0x0a1a3: makeShell(()=>SM.gen[0x0a1a3], 0x0a1a3, stream_quad_range_test_a1a3.spans, "__idio_a1a3"),
    0x0a1f9: makeShell(()=>SM.gen[0x0a1f9], 0x0a1f9, stepseq_advance_a1f9.spans, "__idio_a1f9"),
    0x0a20f: makeShell(()=>SM.gen[0x0a20f], 0x0a20f, stepseq_clamp_a20f.spans, "__idio_a20f"),
    0x1b1be: makeShell(()=>SM.gen[0x1b1be], 0x1b1be, scene_mode8a_service_b1be.spans, "__idio_1b1be"),
    0x1b266: makeShell(()=>SM.gen[0x1b266], 0x1b266, scene_mode9_service_b266.spans, "__idio_1b266"),
    0x1b8fd: makeShell(()=>SM.gen[0x1b8fd], 0x1b8fd, scene_modee_service_b8fd.spans, "__idio_1b8fd"),
    0x1b915: makeShell(()=>SM.gen[0x1b915], 0x1b915, scene_alarm_arms_bars_b915.spans, "__idio_1b915"),
    0x1b37f: makeShell(()=>SM.gen[0x1b37f], 0x1b37f, scene_mode3_service_b37f.spans, "__idio_1b37f"),
    0x1b5b9: makeShell(()=>SM.gen[0x1b5b9], 0x1b5b9, scene_mode6_service_b5b9.spans, "__idio_1b5b9"),
    0x1b7ff: makeShell(()=>SM.gen[0x1b7ff], 0x1b7ff, scene_mode7_service_b7ff.spans, "__idio_1b7ff"),
    0x1b99d: makeShell(()=>SM.gen[0x1b99d], 0x1b99d, scene_svc_countdown_b99d.spans, "__idio_1b99d"),
    0x1ac22: makeShell(()=>SM.gen[0x1ac22], 0x1ac22, pace_phase_gate_ac22.spans, "__idio_1ac22"),
    0x1ac4e: makeShell(()=>SM.gen[0x1ac4e], 0x1ac4e, pace_sched_ac4e.spans, "__idio_1ac4e"),
    0x1bbac: makeShell(()=>SM.gen[0x1bbac], 0x1bbac, boss_meter_arm_bbac.spans, "__idio_1bbac"),
    0x1bbf2: makeShell(()=>SM.gen[0x1bbf2], 0x1bbf2, scene_mode5_service_bbf2.spans, "__idio_1bbf2"),
    0x1bb4f: makeShell(()=>SM.gen[0x1bb4f], 0x1bb4f, pace_sched_tail_bb4f.spans, "__idio_1bb4f"),
    0x1bd9a: makeShell(()=>SM.gen[0x1bd9a], 0x1bd9a, scene_mode9_service_bd9a.spans, "__idio_1bd9a"),
    0x1bcda: makeShell(()=>SM.gen[0x1bcda], 0x1bcda, pause_door_bcda.spans, "__idio_1bcda"),
    0x1bd1b: makeShell(()=>SM.gen[0x1bd1b], 0x1bd1b, pause_latch_bd1b.spans, "__idio_1bd1b"),
    0x1bd92: makeShell(()=>SM.gen[0x1bd92], 0x1bd92, spawn_timer_arm_bd92.spans, "__idio_1bd92"),
    0x1be12: makeShell(()=>SM.gen[0x1be12], 0x1be12, scene_mode6_door_be12.spans, "__idio_1be12"),
    0x1f367: makeShell(()=>SM.gen[0x1f367], 0x1f367, mode_flag_service_f367.spans, "__idio_f367"),
    0x1f39b: makeShell(()=>SM.gen[0x1f39b], 0x1f39b, dual_flag_flip_f39b.spans, "__idio_f39b"),
    0x1f3df: makeShell(()=>SM.gen[0x1f3df], 0x1f3df, scene_init_seq_f3df.spans, "__idio_f3df"),
    0x1ed0d: makeShell(()=>SM.gen[0x1ed0d], 0x1ed0d, main_init_ed0d.spans, "__idio_ed0d"),
    0x1cf31: makeShell(()=>SM.gen[0x1cf31], 0x1cf31, scroll_park_mode4_cf31.spans, "__idio_1cf31"),
    0x1cf3c: makeShell(()=>SM.gen[0x1cf3c], 0x1cf3c, scroll_park_run_cf3c.spans, "__idio_1cf3c"),
    0x1cf83: makeShell(()=>SM.gen[0x1cf83], 0x1cf83, scroll_park_clear_cf83.spans, "__idio_1cf83"),
    0x1cf8c: makeShell(()=>SM.gen[0x1cf8c], 0x1cf8c, scroll_park_test_cf8c.spans, "__idio_1cf8c"),
    0x1cfbb: makeShell(()=>SM.gen[0x1cfbb], 0x1cfbb, scroll_park_mode2_cfbb.spans, "__idio_1cfbb"),
    0x1cfc4: makeShell(()=>SM.gen[0x1cfc4], 0x1cfc4, scroll_park_wide_cfc4.spans, "__idio_1cfc4"),
  });
const SM=module.exports;
