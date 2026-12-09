"use strict";
/* idiom 域模块（G2 地道层）— hudstream：HUD/记分板记录流状态机（bank2，
 * phys$0a800-$0ac17）。$0485=步序号，$A85E 每步先 LDA #$60;JSR $C000 同步，
 * 再按 2 字节向量表 $A881（12 项：$A800,$A8BA,$A931,$A9DF,$AA55,$AB1E,
 * $AB63,$AB7A,$AB95,$ABB0,$ABCB,$ABE6）JMPI 派发；处理器将 5 字节记录
 * （图块号, 属性, #$00, #$20）经 X=$05BC 游标写入 $04B1 记录缓冲，尾置
 * $05BC=X 并 INC $0485。条形分段按 $E6 门控：tile #$23（亮段，六段 Y=
 * $00..$A0）与 tile #$2B（暗段，六段同 Y）各一组，Y 即段偏移。
 * 表/数据缝隙 phys$0a881-$0a899（向量表）、$0a8f1-$0a931、$0a996-$0a9a4、
 * $0a9dc-$0a9df、$0aae1-$0aaec、$0ac17 之后 不属任何例程；$0ab12-$0ab1b
 * 属已证 math 域 rot24_left_by_y（本域 nibbles 尾以双 span 绕开）。
 * 跨例程 JSR/JMP（$ABFE/$AC7B/$AC83 已证、$A8A9/$A947/$A9F3/$AA6A/$AB2E
 * 本域带内跳入入口）由派发续跑。 */
const {makeShell, makeDomain}=require("./shell.js");

// $A800：HUD 重建触发。入口先连发三次 JSR $A85E 再进主体；$3A==$05B2 去重；
// 按 $0422*2 取 $AC91 模板指针，X=#$30（$3A bit1 置位，b193 勘正 bit2 之误）
// 或 #$70 把 16 字节模板拷进 $05BD,x（LDA ($29),X 定槽、偏移=Y——b188/b193
// 同族寻址勘正）；X 拷满后=终值（$40/$80），≥$50 时 X←#$60 且 $0485←#$08
// 覆盖 #$02（b193 补记该阈值覆写）；X 与 $05B1 高水位取小保留（X 更小才写），
// 尾再连发三次步进派发，RTS——进出共六次 JSR $A85E。
const hud_build_kick = {
  name: "hud_build_kick",
  entryPhys: 0x0a800,
  spans: [[0x0a800, 0x0a85e]],
  doc: "HUD 重建：首尾各三次 JSR $A85E + $05B2 去重 + $0422 取 $AC91 模板(基 $30/bit1→$70)→$05BD,x + $0485=#$02(拷贝终点≥$50 覆写 #$08) + $05B1 取小。b193 勘 bit1/寻址/覆写/六次。",
};

// $A85E：状态机步进派发。LDA #$60;JSR $C000 同步，CS→RTS；$0485>=$0C 归零；
// Y=$0485*2 取向量表 $A881 项 JMPI $0029 派发 12 个 HUD 步处理器。
const hud_step_dispatch = {
  name: "hud_step_dispatch",
  entryPhys: 0x0a85e,
  spans: [[0x0a85e, 0x0a881]],
  doc: "HUD 步进派发：LDA #$60;JSR $C000（CS 则 RTS）；$0485≥$0C 归零否则 INC（b193 勘正旧注漏 INC）；Y=$0485*2 经 $A881 向量对 $29:$2A JMPI ($0029)。",
};

// ---- 亮段（tile #$23）门控+发射六组（b179 六门控全数对拍勘正）----
// 族结构：步进派发 $A881 表 12 项=亮段六对+暗段六组；每对=(gate,emit) 相邻，
//   gate 判"本段是否发射"，命中 A=#$23/Y=段偏移落穿 emit，未命中 INC $0485 跳过。
// 门控语义统一骨架（本批勘正 2 类系统性错误）：
//   ① 门位=$3A AND #$02（bit1）——六员旧注全写作"bit2"，误（$02 非 $04）；
//   ② 窗口=[lo,hi) **之内跳过、之外发射**——除 y00 外五员旧注方向反写。
//   阈值等差：lo=$08k、hi=$D0+$08k（k=1..5 对应 Y=#$20..#$A0）；k=0（y00）
//   低界退化无低测，仅 $E6≥$C8 发射。$E6 为度量消费方（与 camera_scroll_metrics
//   $E6=$EF−余数 同址），HUD 侧"血条充能度"式解释未证（Preserve Uncertainty）。
// $A899：门控段 Y=#$00：bit1 或 $E6>=$C8 发射，否则 INC $0485 跳过。
const bar_gate_t23_y00 = {
  name: "bar_gate_t23_y00",
  entryPhys: 0x0a899,
  spans: [[0x0a899, 0x0a8a9]],
  doc: "亮段 Y=#$00 门控：bit1($02) 或 $E6>=$C8 → A=#$23/Y=#$00 落穿发射；否则 INC $0485 跳过（b179 勘正位名）。",
};
// $A8A9：发射记录头后以 #$00 填 32 字节（JSR $AC7B 已证），回写 $05BC。
const bar_emit_t23_y00 = {
  name: "bar_emit_t23_y00",
  entryPhys: 0x0a8a9,
  spans: [[0x0a8a9, 0x0a8ba]],
  doc: "发射 A/Y 记录头后 JSR $AC7B 以 #$00 填 #$20 字节，$05BC=X，INC $0485。",
};
// $A8BA：门控段 Y=#$20（表项 1）：bit2 或 $E6<$08 或 $E6>=$D0 发射。
const bar_gate_t23_y20 = {
  name: "bar_gate_t23_y20",
  entryPhys: 0x0a8ba,
  spans: [[0x0a8ba, 0x0a8cf]],
  doc: "亮段 Y=#$20 门控（表项 1）：bit1 或 $E6 在 [$08,$D0) 窗口之外 → 发射；窗口内 INC $0485 跳过（b179 勘正旧注方向反）。",
};
// $A8CF：JSR 已证 $ABFE 发记录头 → $29:$2A=#$A8F1（$0034 为负改 #$A911）→ JSR 已证 $AC83 拷 32
// 字节 → **STX $05BC** + **INC $0485**（b211 勘：同 $A9F3，这两笔旧注与 doc 全漏）。入口=JMP $AB8E。
const bar_emit_t23_y20 = {
  name: "bar_emit_t23_y20",
  entryPhys: 0x0a8cf,
  spans: [[0x0a8cf, 0x0a8f1]],
  doc: "JSR 已证 $ABFE 发记录头后 $0034 非负→$29:$2A=#$A8F1、bit7=1（负）→#$A911（BPL 跳改写支）；"
      + "JSR 已证 $AC83 拷 32 字节；尾 STX $05BC + INC $0485。b210/b211 型漏记已补：这两笔尾效应"
      + "旧注与旧 doc 均未记。",
};
// $A931：门控段 Y=#$40（表项 2）：bit2 或 $E6<$10 或 $E6>=$D8 发射。
const bar_gate_t23_y40 = {
  name: "bar_gate_t23_y40",
  entryPhys: 0x0a931,
  spans: [[0x0a931, 0x0a947]],
  doc: "亮段 Y=#$40 门控（表项 2）：bit1 或 $E6 出 [$10,$D8) 窗口 → 发射；窗内跳过（b179 勘正位名+方向）。",
};
// $A947：$A996 表发 4 字节 → A=$041E JSR $A9A4 发 8 字节缩放值 → $A99A 表拷
// 10 字节；$0034≥0 → #$FE 填 8 + #$00 填 2 后 JMP 尾 $A98F；<0 → 共尾 $A982：
// A=$041F 二次 JSR $A9A4 缩放发 + #$00 填 2。（b183 勘正：填充分支方向反写、
// 负分支二次缩放支整体漏记、$A99A 10 字节拷贝漏记。）
const bar_emit_t23_y40 = {
  name: "bar_emit_t23_y40",
  entryPhys: 0x0a947,
  spans: [[0x0a947, 0x0a996]],
  doc: "发 $A996 表 4B + $041E 经 $A9A4 缩放 8B + $A99A 表 10B；$0034≥0→#$FE 填 8+#$00 填 2；<0→共尾 $A982 以 $041F 二次缩放+#$00 填 2（b183 勘正方向反+漏支）。",
};
// $A9A4：A→$19 为值，$1A=#$08 为拍数；$19←$19+表[$0435&3]−1（ADC+SBC #1 合成，
// b195 注）；每拍 $19−=表值：够减发标记 #$FD，借位则 $19 清零（钳位）并发 #$FE
// （$1B=发射标记非 24 位高位，b195 勘正）；发 8 字节到 $04B1,x。
const bar_value_emit_scaled = {
  name: "bar_value_emit_scaled",
  entryPhys: 0x0a9a4,
  spans: [[0x0a9a4, 0x0a9dc]],
  doc: "值 $19 预调(+表−1)后逐拍减 $A9DC[$0435&3]，发射标记 #$FD/借位钳零发 #$FE（$1A=拍数 8、$1B=标记，b195 勘 24 位口径），STA $04B1,x 发 8 字节。",
};
// $A9DF：门控段 Y=#$60（表项 3）：bit2 或 $E6 在 [$18,$E0) 之外发射。
const bar_gate_t23_y60 = {
  name: "bar_gate_t23_y60",
  entryPhys: 0x0a9df,
  spans: [[0x0a9df, 0x0a9f3]],
  doc: "亮段 Y=#$60 门控（表项 3）：bit1 或 $E6 出 [$18,$E0) 窗口 → 发射；窗内跳过（b179 勘正位名+方向）。",
};
// $A9F3：JSR 已证 $ABFE 发记录头 → 置 $29:$2A=#$AA15（$0034 为负改 #$AA35）→ JSR 已证 $AC83
// 拷 32 字节 → **STX $05BC** + **INC $0485**（b211 勘：这两笔尾效应旧注与 doc 全漏）。入口=JMP $ABC4。
const bar_emit_t23_y60 = {
  name: "bar_emit_t23_y60",
  entryPhys: 0x0a9f3,
  spans: [[0x0a9f3, 0x0aa15]],
  doc: "JSR 已证 $ABFE 发记录头后 $29:$2A=#$AA15；$0034 bit7=1（负）改 #$AA35（BPL 跳改写支；旧注 ≥0 "
      + "方向反）；JSR 已证 $AC83 拷 32 字节；尾 STX $05BC（收拷贝器终态 X）+ INC $0485（HUD 步"
      + "计数，与已证 hud_step_dispatch/hud_build_kick 同计数器）。b211 勘：$05BC/$0485 两笔旧注漏记。",
};
// $AA55：门控段 Y=#$80（表项 4）：bit2 或 $E6 在 [$20,$E8) 之外发射。
const bar_gate_t23_y80 = {
  name: "bar_gate_t23_y80",
  entryPhys: 0x0aa55,
  spans: [[0x0aa55, 0x0aa6a]],
  doc: "亮段 Y=#$80 门控（表项 4）：bit1 或 $E6 出 [$20,$E8) 窗口 → 发射；窗内跳过（b179 勘正位名+方向）。",
};
// $AA6A：发记录头 + $AC70[$0432] 项 + 两枚 $AAEC 半字节组 + 零填充。
const bar_emit_t23_y80 = {
  name: "bar_emit_t23_y80",
  entryPhys: 0x0aa6a,
  spans: [[0x0aa6a, 0x0aae1]],
  doc: "公共体=发头/填零 2/#$F2 单字节/查 $AC70[$0432]/填零 2/$AAEC(Y=0)/#$00/$AAEC(Y=6)/#$00/#$F2；$0034≥0→拷 $AAE1 表 11 字节，<0→查 $AC70[$0433] 单字节+填零 2+$AAEC(Y=3)+填零 2（b183 勘正：旧注分支方向反）。",
};
// $AAEC：从记录 $0486..$0488,y 取 24 位入 $19:$1A:$1B，计数 $1C=#$07。
const bar_nibbles_load = {
  name: "bar_nibbles_load",
  entryPhys: 0x0aaec,
  spans: [[0x0aaec, 0x0aaff]],
  doc: "记录 $0486..$0488,y → $19:$1A:$1B，$1C=#$07，落穿半字节环。",
};
// $AAFF：半字节环：$1C 递减到 0 则 RTS，否则跳尾段发一枚半字节。
const bar_nibbles_loop = {
  name: "bar_nibbles_loop",
  entryPhys: 0x0aaff,
  spans: [[0x0aaff, 0x0ab04]],
  doc: "$1C--；非 0 → JMP 尾段发字节；归 0 RTS（$AB01 BNE 前跳 $AB04）。",
};
// $AB04：取 $1B 低 4 位查 $AC71 写 $04B1,X，INX；LDY #$04 落穿进已证
// rot24_left_by_y 区（$AB12，对 $19:$1A:$1B 定旋 4 位）——非 JSR（b206 勘：
// 旧注『JSR $AB12』系凭空调用点，$AB10 后为直落）；旋尽出环 JMP $AAFF 回环
// （rot24 区间不属本例程，故用双 span 绕开）。
const bar_nibbles_tail = {
  name: "bar_nibbles_tail",
  entryPhys: 0x0ab04,
  spans: [[0x0ab04, 0x0ab12], [0x0ab1b, 0x0ab1c]],
  doc: "$1B 低 4 位查 $AC71 写 $04B1,X；INX、LDY #$04 落穿 rot24 区定旋 4 位（非 JSR）；尾 JMP $AAFF 回环。",
};
// $AB1E：门控段 Y=#$A0（表项 5：$A88B=1e ab 确）：bit1 或 $E6<$28 发射；≥$28 BCS@$AB3F 跳过（b221 勘）。
const bar_gate_t23_ya0 = {
  name: "bar_gate_t23_ya0",
  entryPhys: 0x0ab1e,
  spans: [[0x0ab1e, 0x0ab2e]],
  doc: "亮段 Y=#$A0 门控（表项 5：$A881 基+$0A=$A88B=1e ab 字节确）。b221 勘 2——①旧注与 doc『bit2』应系 "
      + "bit1（$3A AND #$02；b179 门位名系统勘正六员漏网本员）；②跳过路径整体漏记：$E6≥$28 经 BCS@$AB3F "
      + "直达 INC $0485 跳过（该尾与 $AB2E 发射体发头 JSR $ABFE/$29:$2A=#$AB43/JSR $AC83 拷 32B/STX $05BC "
      + "共体，居 bar_emit_t23_ya0 span 内）；发射=bit1 或 $E6<$28 → A=#$23/Y=#$A0 落穿 $AB2E 发射体。"
      + "又：本员仅下界单测、无高界测（同组 y20-y80 四员 CMP 双测两界模型 $08k≤$E6<$D0+$08k 确，本员 "
      + "k=5 退化单界、与 k=0 y00 低界缺失镜像对称）——b179 头注『k=1..5 双界』对 k=5 不适用。b221 勘。",
};
// $AB2E：JSR 已证 $ABFE 发记录头后置 $29:$2A=#$AB43（本员无 $0034 分岔，异于 y60/y20）→
// JSR 已证 $AC83 拷 32 字节 → STX $05BC + INC $0485 → RTS。入口=JMP $AB2E@phys$ABF6（已证
// bar_gate_t2b_ya0 正文，全 PRG 唯一 JMP 站）。b212 全符。
const bar_emit_t23_ya0 = {
  name: "bar_emit_t23_ya0",
  entryPhys: 0x0ab2e,
  spans: [[0x0ab2e, 0x0ab43]],
  doc: "JSR 已证 $ABFE 发记录头后置 $29:$2A=#$AB43（无 $0034 分岔）；JSR 已证 $AC83 拷 32 字节；"
      + "尾 STX $05BC + INC $0485。入口=JMP $AB2E@phys$ABF6（bar_gate_t2b_ya0 正文，唯一站）。"
      + "b212 逐句对拍全符。",
};

// ---- 暗段（tile #$2B）六枚表项处理器：各自门控后 JMP 对应亮段发射入口 ----
// $AB63（表项 6）：bit2=0 或 $E6>=$C8 → A=#$2B/Y=#$00，JMP $A8A9。
const bar_gate_t2b_y00 = {
  name: "bar_gate_t2b_y00",
  entryPhys: 0x0ab63,
  spans: [[0x0ab63, 0x0ab7a]],
  doc: "暗段 Y=#$00 门控（表项 6，表位 $A88D 63 AB 字节确，总表基 $A881 十二项）：!bit2 或 $E6>=$C8 → "
      + "A=#$2B/Y=#$00 JMP $A8A9；否则 INC $0485 RTS（b219 全字节复确——本门旧注本含 INC，b218 误记"
      + "其同 pattern 漏记，更正之）。无自表外静态入口。b219 全符。",
};
// $AB7A（表项 7）：!bit2 或 $E6<$08 或 $E6>=$D0 → JMP $A8CF。
const bar_gate_t2b_y20 = {
  name: "bar_gate_t2b_y20",
  entryPhys: 0x0ab7a,
  spans: [[0x0ab7a, 0x0ab95]],
  doc: "暗段 Y=#$20 门控（表项 7，表位 phys$a88f-$a896 连续四表项字节确）：!bit2 或 $E6<$08 或 $E6>=$D0 "
      + "→ A=#$2B/Y=#$20 JMP $A8CF；放行则 INC $0485 RTS（b218 勘：旧注漏记尾计数效应，同族 y40/"
      + "y60/y80 及已拍 y00/ya0 门同 pattern，已拍员回补列终审项）。b218 勘。",
};
// $AB95（表项 8）：→ JMP $A947。
const bar_gate_t2b_y40 = {
  name: "bar_gate_t2b_y40",
  entryPhys: 0x0ab95,
  spans: [[0x0ab95, 0x0abb0]],
  doc: "暗段 Y=#$40 门控（表项 8）：!bit2 或 $E6 在 [$10,$D8) 之外 → A=#$2B/Y=#$40 JMP $A947；放行则 "
      + "INC $0485 RTS（b218 勘：旧注漏记尾计数效应）。b218 勘。",
};
// $ABB0（表项 9）：→ JMP $A9F3。
const bar_gate_t2b_y60 = {
  name: "bar_gate_t2b_y60",
  entryPhys: 0x0abb0,
  spans: [[0x0abb0, 0x0abcb]],
  doc: "暗段 Y=#$60 门控（表项 9）：!bit2 或 $E6 在 [$18,$E0) 之外 → A=#$2B/Y=#$60 JMP $A9F3；放行则 "
      + "INC $0485 RTS（b218 勘：旧注漏记尾计数效应）。另有额外入口=JSR $ABB0@phys$1fcb9（已证 "
      + "far_wrap_bank6_abb0 正文，跨 bank 站）。b218 勘。",
};
// $ABCB（表项 10）：→ JMP $AA6A。
const bar_gate_t2b_y80 = {
  name: "bar_gate_t2b_y80",
  entryPhys: 0x0abcb,
  spans: [[0x0abcb, 0x0abe6]],
  doc: "暗段 Y=#$80 门控（表项 10）：!bit2 或 $E6 在 [$20,$E8) 之外 → A=#$2B/Y=#$80 JMP $AA6A；放行则 "
      + "INC $0485 RTS（b218 勘：旧注漏记尾计数效应）。b218 勘。",
};
// $ABE6（表项 11）：→ JMP $AB2E。
const bar_gate_t2b_ya0 = {
  name: "bar_gate_t2b_ya0",
  entryPhys: 0x0abe6,
  spans: [[0x0abe6, 0x0abfe]],
  doc: "暗段 Y=#$A0 门控（表项 11，表位 $A897 E6 AB 字节确；总表基 $A881 十二项=t23 亮六+t2b 暗六）："
      + "!bit2 或 $E6<$28 → A=#$2B/Y=#$A0 JMP $AB2E；放行则 INC $0485 RTS（b219 勘：旧注漏记尾计数 "
      + "效应，与 b218 四门同 pattern——b218 所记『y00 同 pattern』系误，y00 旧注本含 INC，漏记仅此 "
      + "ya0，回补完毕终审项销）。b219 勘。",
};

// $ABFE：记录头发射机——X=$05BC，写 A、Y、#$00、#$20 四字节并 X+=4，RTS。
const record_emit_header = {
  name: "record_emit_header",
  entryPhys: 0x0abfe,
  spans: [[0x0abfe, 0x0ac17]],
  doc: "X=$05BC 起写 A/Y/#$00/#$20 四字节到 $04B1,x，X+=4 返回（全族公共头）。",
};

// —— 第一百零一批（2026-12-04）：bank11 HUD attract 记录流播放器 ——
// 三体入口=已证 span 内 JSR $ADC0 站(ev2×3：phys $1951d/$1ee8b/$1f253)；子件同批链式。
const hud_attract_stream_player_adc0 = {
  name: "hud_attract_stream_player_adc0",
  entryPhys: 0x1adc0,
  spans: [[0x1adc0, 0x1ae4c]],
  doc: "HUD attract 记录回放主体：$ADC0 初始化(JSR 已证 ppu_display_on_feac #$40、清 " +
       "$05BB/$05BC、游标 $1A=0)；$ADD1 环：x=$1A 读指针表 $B11F/$B120,x→$0649/$064A→" +
       "$29/$2A，JSR record_stream_parse_ae5d 回放一组记录；两轮发字(X=2..0 取 $AEC4,X/" +
       "$AEC7,X→$048F 调色，压 $1A/X 后 JSR 已证 record_write_stage_e247，返回弹回续环)；" +
       "首轮尾 $19=#$96、二轮尾 $19=#$0A，轮间 JSR frame_ring_wait_ae4c 帧同步；$1A+=2 " +
       "至 >=8 RTS。选择表 $AEC4-$AEC9 6B 随 span 吞。入口=三处已证 span 内 JSR 站 " +
       "(phys $1951d entities/$1ee8b 本域/$1f253 attract，ev2 边界校验)。cold。",
};
const frame_ring_wait_ae4c = {
  name: "frame_ring_wait_ae4c",
  entryPhys: 0x1ae4c,
  spans: [[0x1ae4c, 0x1ae5d]],
  doc: "帧环等待：$00F1=0，自旋至 $00F1>=4；dec $19 非零续等(N 次×4 tick 节流)。入口=" +
       "同批 $AE08/$AE12/$AE31/$AE45 JSR 链式。cold。",
};
const record_stream_parse_ae5d = {
  name: "record_stream_parse_ae5d",
  entryPhys: 0x1ae5d,
  spans: [[0x1ae5d, 0x1ae87]],
  doc: "记录流回放：($29)+Y 读 4 字节头(->$2B/$2C，hi=0→$AE86 RTS 流终；下条基准->$2D/" +
       "$2E；$1C=Y 存)；lda #$30 JSR 已证 record_space_check_e2e6 BCS 则原地续等空间；" +
       "JSR record_entries_build_ae87 建条目，Y=$1C jmp $AE5F 回放下一条。$AE86 RTS " +
       "span 内吞。入口=同批 $ADE9 JSR 站。cold。",
};
const record_entries_build_ae87 = {
  name: "record_entries_build_ae87",
  entryPhys: 0x1ae87,
  spans: [[0x1ae87, 0x1aec4]],
  doc: "记录条目写入：x=$05BC；$04B1,x 连写 4 项 $2C/$2B/0/#$10；从 ($2D) 拷 ≤16 字节" +
       "至 $FF 停，不足 16 补 0；x 回写 $05BC。入口=同批 $AE7E JSR 站。cold。",
};

module.exports = makeDomain("hudstream",
  [hud_build_kick, hud_step_dispatch,
   bar_gate_t23_y00, bar_emit_t23_y00, bar_gate_t23_y20, bar_emit_t23_y20,
   bar_gate_t23_y40, bar_emit_t23_y40, bar_value_emit_scaled,
   bar_gate_t23_y60, bar_emit_t23_y60, bar_gate_t23_y80, bar_emit_t23_y80,
   bar_nibbles_load, bar_nibbles_loop, bar_nibbles_tail,
   bar_gate_t23_ya0, bar_emit_t23_ya0,
   bar_gate_t2b_y00, bar_gate_t2b_y20, bar_gate_t2b_y40, bar_gate_t2b_y60,
   bar_gate_t2b_y80, bar_gate_t2b_ya0, record_emit_header, hud_attract_stream_player_adc0, frame_ring_wait_ae4c, record_stream_parse_ae5d, record_entries_build_ae87],
  {
    0x0a800: makeShell(()=>H.gen[0x0a800], 0x0a800, hud_build_kick.spans, "__idio_a800"),
    0x0a85e: makeShell(()=>H.gen[0x0a85e], 0x0a85e, hud_step_dispatch.spans, "__idio_a85e"),
    0x0a899: makeShell(()=>H.gen[0x0a899], 0x0a899, bar_gate_t23_y00.spans, "__idio_a899"),
    0x0a8a9: makeShell(()=>H.gen[0x0a8a9], 0x0a8a9, bar_emit_t23_y00.spans, "__idio_a8a9"),
    0x0a8ba: makeShell(()=>H.gen[0x0a8ba], 0x0a8ba, bar_gate_t23_y20.spans, "__idio_a8ba"),
    0x0a8cf: makeShell(()=>H.gen[0x0a8cf], 0x0a8cf, bar_emit_t23_y20.spans, "__idio_a8cf"),
    0x0a931: makeShell(()=>H.gen[0x0a931], 0x0a931, bar_gate_t23_y40.spans, "__idio_a931"),
    0x0a947: makeShell(()=>H.gen[0x0a947], 0x0a947, bar_emit_t23_y40.spans, "__idio_a947"),
    0x0a9a4: makeShell(()=>H.gen[0x0a9a4], 0x0a9a4, bar_value_emit_scaled.spans, "__idio_a9a4"),
    0x0a9df: makeShell(()=>H.gen[0x0a9df], 0x0a9df, bar_gate_t23_y60.spans, "__idio_a9df"),
    0x0a9f3: makeShell(()=>H.gen[0x0a9f3], 0x0a9f3, bar_emit_t23_y60.spans, "__idio_a9f3"),
    0x0aa55: makeShell(()=>H.gen[0x0aa55], 0x0aa55, bar_gate_t23_y80.spans, "__idio_aa55"),
    0x0aa6a: makeShell(()=>H.gen[0x0aa6a], 0x0aa6a, bar_emit_t23_y80.spans, "__idio_aa6a"),
    0x0aaec: makeShell(()=>H.gen[0x0aaec], 0x0aaec, bar_nibbles_load.spans, "__idio_aaec"),
    0x0aaff: makeShell(()=>H.gen[0x0aaff], 0x0aaff, bar_nibbles_loop.spans, "__idio_aaff"),
    0x0ab04: makeShell(()=>H.gen[0x0ab04], 0x0ab04, bar_nibbles_tail.spans, "__idio_ab04"),
    0x0ab1e: makeShell(()=>H.gen[0x0ab1e], 0x0ab1e, bar_gate_t23_ya0.spans, "__idio_ab1e"),
    0x0ab2e: makeShell(()=>H.gen[0x0ab2e], 0x0ab2e, bar_emit_t23_ya0.spans, "__idio_ab2e"),
    0x0ab63: makeShell(()=>H.gen[0x0ab63], 0x0ab63, bar_gate_t2b_y00.spans, "__idio_ab63"),
    0x0ab7a: makeShell(()=>H.gen[0x0ab7a], 0x0ab7a, bar_gate_t2b_y20.spans, "__idio_ab7a"),
    0x0ab95: makeShell(()=>H.gen[0x0ab95], 0x0ab95, bar_gate_t2b_y40.spans, "__idio_ab95"),
    0x0abb0: makeShell(()=>H.gen[0x0abb0], 0x0abb0, bar_gate_t2b_y60.spans, "__idio_abb0"),
    0x0abcb: makeShell(()=>H.gen[0x0abcb], 0x0abcb, bar_gate_t2b_y80.spans, "__idio_abcb"),
    0x0abe6: makeShell(()=>H.gen[0x0abe6], 0x0abe6, bar_gate_t2b_ya0.spans, "__idio_abe6"),
    0x0abfe: makeShell(()=>H.gen[0x0abfe], 0x0abfe, record_emit_header.spans, "__idio_abfe"),
    0x1adc0: makeShell(()=>H.gen[0x1adc0], 0x1adc0, hud_attract_stream_player_adc0.spans, "__idio_1adc0"),
    0x1ae4c: makeShell(()=>H.gen[0x1ae4c], 0x1ae4c, frame_ring_wait_ae4c.spans, "__idio_1ae4c"),
    0x1ae5d: makeShell(()=>H.gen[0x1ae5d], 0x1ae5d, record_stream_parse_ae5d.spans, "__idio_1ae5d"),
    0x1ae87: makeShell(()=>H.gen[0x1ae87], 0x1ae87, record_entries_build_ae87.spans, "__idio_1ae87"),
  });
const H=module.exports;
