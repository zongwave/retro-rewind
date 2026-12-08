"use strict";
/* idiom 域模块（G2 地道层）— timing：帧同步等待与忙延时循环。
 * 2 万帧带测直方图（tape_fuzz_long, m.frame()）给出的最热代码：
 * $EDD9 等待环 3 条指令 ×45M 次 ≈ 全部已执行指令的 66%。
 * $F1=vblank 计数器（NMI 递增）；等待环在指令边界可被中断/帧尾打断，
 * 外壳语义保证与逐指令派发逐位一致。 */
const {makeShell, makeDomain}=require("./shell.js");

// 帧节拍等待 #1（$EFD2，2.62M 次）：LDA $F1 / CMP #$01 / BCC 自环。
// 语义：自旋直到帧计数器 zp_frame_ctr($F1) >= 1；返回时 Z/C 反映最后一次比较。
// 后续清计数器等动作在例程 span 之外（$EFD8 LDA #0 / STA $F1）。
const wait_frame_ge1 = {
  name: "wait_frame_ge1",
  entryPhys: 0x1efd2,
  spans: [[0x1efd2, 0x1efd8]],
  doc: "自旋等待 zp_frame_ctr($F1)>=1（vblank 计数）；Z/C=末次比较。",
};

// 帧节拍等待 #2（$EDD9，45M 次迭代=整机指令流 ~66%）：LDA $F1 / CMP #$02 / BCC 自环。
// 主循环 pacing：等 $F1>=2（两帧半拍点）才继续。
// b153' span 延长 [edd9,ede9)：$EDE1 冷支(CMP $066A/BCC/STA $066A 高水位锁存)入账。
const wait_frame_ge2 = {
  name: "wait_frame_ge2",
  entryPhys: 0x1edd9,
  spans: [[0x1edd9, 0x1ede9]],
  doc: "主循环 pacing：自旋等待 zp_frame_ctr($F1)>=2；含 $EDDF BEQ——" +
       "==2 出 span $EDE9；b153' span 延长含 >2 冷支续段 $EDE1：CMP $066A/BCC $EDE9/" +
       "STA $066A（帧计数高水位锁存，首跑证=b152 已验 attract 带 hist 4/2/2）；span 尾贴已证 $EDE9 右界。",
};

// 忙延时 A（$FE71，360k 次）：NOP / DEX / BNE 自环——烧满 X 轮 × 8 周期
// （DEX 后置检：X=n 恰 n 轮；X=0 环绕 256 轮）。b206 勘：旧注『X+1 轮』不实。
// 入口前驱（$FE70 区）负责装载 X；本例程只表达"烧 X 轮时间"的形状。
const delay_x_nop = {
  name: "delay_x_nop",
  entryPhys: 0x1fe71,
  spans: [[0x1fe71, 0x1fe75]],
  doc: "忙延时：NOP/DEX/BNE 自环，烧满 x 轮（x=0 环绕 256 轮）。",
};

// 忙延时 B（$EC71，235k 次）：DEX / BNE 自环。b196 勘正：循环=X 次（入口 n→
// DEX 后 n-1 次 BNE 体+首 DEX，跑满至 0），旧注"x-1"少算；xrefs 实测 $EC71 无
// 静态 JSR/JMP 调用点，旧注"调用点 $EC6F LDX #$0C"不实（$EC6F 区解码为跨接
// NOP 窗）——入口为动态/落穿路径，来源 Preserve Uncertainty（热点由 trace 实证）。
const delay_x_dex = {
  name: "delay_x_dex",
  entryPhys: 0x1ec71,
  spans: [[0x1ec71, 0x1ec74]],
  doc: "忙延时：DEX/BNE 自环烧满 X 轮（b196 勘 x-1 与 LDX #$0C 调用点两处）；无静态调用点，入口动态来源未证。",
};

// 帧节拍等待 #1 的子程形态（$FB95）：LDA $F1 / CMP #$01 / BCC 自环 / RTS。
// 与 $EFD2 内联形态同语义，可被 JSR/落穿进入；RTS 在 span 内，返回即出例程。
const wait_frame_ge1_ret = {
  name: "wait_frame_ge1_ret",
  entryPhys: 0x1fb95,
  spans: [[0x1fb95, 0x1fb9c]],
  doc: "子程：自旋 zp_frame_ctr($F1)>=1 后 RTS（LDA $F1/CMP #1/BCC 自环/RTS@$FB9B，全在 span 内）。"
      + "入口=前邻 $FB91（LDA #0/STA $F1）落穿；全 PRG 扫 JSR/JMP $FB95 均 0 站。b210 逐句对拍全符。",
};

// 校准长延时（$FE6D，JSR 调用点 ≥5 处）：外层 Y 圈 × 内层 X 圈忙等，
// 每圈重装 X=#$FE（$FE6D 的 LDA/STX $04 结果被 $FE6F 即刻覆盖，b195 注：X 每圈
// 无条件覆写、出口 X=0）并做 CMP $04（标志结果被 DEY 覆盖，纯烧时间）。
// 内环 $FE71-$FE74 是 delay_x_nop 例程——嵌套地道例程的组合样板。
const delay_calibrated = {
  name: "delay_calibrated",
  entryPhys: 0x1fe6d,
  spans: [[0x1fe6d, 0x1fe7b]],
  doc: "校准延时：外层 y 圈×内层 x 圈忙等（内环=delay_x_nop 嵌套）；每圈内做一次无效 CMP $04。",
};

// $EE23：vblank 计数等待环（2 万帧带测里最热的自旋之一：$EE23/$EE25 各
// 471k 次）：LDA $F1 / BEQ 自环 / RTS——自旋直到 $F1 非零。外壳在每条指令
// 边界采中断/帧尾，语义与逐指令派发逐位一致（护栏耗尽透明 return 不抛）。
const wait_flag_f1_set = {
  name: "wait_flag_f1_set",
  entryPhys: 0x1ee23,
  spans: [[0x1ee23, 0x1ee28]],
  doc: "LDA $F1; BEQ 自环; RTS——自旋等 vblank 计数 $F1 非零（含尾 RTS $EE27）。",
};

// $EDE9：帧节拍记录+让位门（已证 wait_frame_ge2 的 ==2 出口正主）：
// 环写 $04A5→$04A6、$04A5++；($34&2)|($35&1)|($35&4) 非零→各自出 span
// 支（$EE07/$EE17/$EE1D）；否则 JMP 已证 $ED88 续主环。
const frame_tick_gate_ede9 = {
  name: "frame_tick_gate_ede9",
  entryPhys: 0x1ede9,
  spans: [[0x1ede9, 0x1ee05]],
  doc: "$04A6←$04A5、$04A5++；三键位门出 span；否则 JMP 已证 $ED88。",
};

// $ED88：主帧循环本体（游戏心脏，37.8k 圈）：清 $F1；JSR 已证 $E7A2 清屏内务、
// $EEE4；$35 负→$EDD6 快道、$34&8 门控 JSR $FC92；随后 14 段 JSR 服务链
// （$DFAD/$D6D0/$D9F3/$B1B0/$DEDA/$BA70/$BC14/$BD41/$A530/$8825/$FC74/$FC43/
// $8020/$D039）；JSR 已证 $C14E；$D9B9/$FEFD/$E247；落穿已证 $EDD9 帧等待——
// 环经已证 $EDE9 让位门 JMP $ED88 闭合。
const main_frame_loop_ed88 = {
  name: "main_frame_loop_ed88",
  entryPhys: 0x1ed88,
  spans: [[0x1ed88, 0x1edd9]],
  doc: "主帧循环：$F1=0→服务链 14 段 JSR→落穿已证 $EDD9；$EDD6 快道、$FC92 门控。",
};

// —— 第二十九批（2026-12-02）：$EEE4 手柄 Up 位翻转服务（主帧环邻居） ——
// $EEE4：JSR 已证 $FD8B；$E0 的 Up 位(bit4)=0 → BEQ 直达 $EF07 RTS；$063F 非负 → BPL 亦直达
// $EF07 RTS。过双门后 Y=#$FF；$35 就地 EOR #$80：结果非负 → BPL 跳 $EF03 发 Y(=#$FF)；
// 结果为负 → 先 LDA #$FD JSR 已证 $FC20，再 LDY #$39，$EF03 TYA+JSR $FC20 发第二字节；
// $EF07 RTS（span 内）。b210 勘：旧注『$063F BMI→Y=#$FF 否则 Y=0』不实——非负即出，Y=0 支
// 不存在；发射值只有 #$FF（未翻负）与 #$FD+#$39（翻负）两组。
const pad_up_flip_eee4 = {
  name: "pad_up_flip_eee4",
  entryPhys: 0x1eee4,
  spans: [[0x1eee4, 0x1ef08]],
  doc: "JSR 已证 $FD8B；Up($e0 bit4) 未置→直接 RTS；$063f 非负→也直接 RTS。双门过后 $35 就地翻 bit7："
      + "翻后为负→先经 JSR 已证 $FC20 发 #$FD，再发 #$39（Y=#$39）；翻后非负→发 #$FF（Y=#$FF）。"
      + "b210 勘：旧注『$063F BMI→Y=#$FF 否则 Y=0』失实——非负即 RTS，Y 只取 #$FF/#$39，无 0 发射。",
};

// —— 第三十四批（2026-12-02）：bank6 $A530 帧服务·$0480-$0484 定时锁存 ——
// $A530 入口（主帧服务链 $EDB7，已证 main_frame_loop_ed88 span 内 JSR）：LDA #$02 PHA
// （出口经 PLA 以 A=2 返回）；$A532 入口（兄弟服务 $A6BD JMP，PHM 现场 A）经界内派发。
// $0480 负→BMI 出界 $A55C（五带零执行）；$0482 正→PLA RTS；负则 DEC $0483，非零→PLA RTS；
// 归零→$0481/$0482 清 bit7、$0480|=$80 锁存，PLA RTS。span 止 $1a55c（$A55C 起未证块）。
const frame_flag_latch_a530 = {
  name: "frame_flag_latch_a530",
  entryPhys: 0x1a530,
  spans: [[0x1a530, 0x1a55c]],
  doc: "主帧服务：$0482 bit7 置位时 $0483 倒数，归零锁存 $0480|=$80 并清 $0481/$0482 bit7；A530 入口返 A=2。",
};

// —— 第一百批（2026-12-04）：$A55C HUD attract 动画服务体(frame_flag_latch_a530 预告冷支) ——
const hud_attract_service_a55c = {
  name: "hud_attract_service_a55c",
  entryPhys: 0x1a55c,
  spans: [[0x1a55c, 0x1a6c0]],
  doc: "HUD attract 动画服务：JSR 已证 $C000 音效 #$60(BCS→PLA RTS)；$0483 非零→dec " +
       "RTS；归零：$19=($0480&7F)*5(×2+×4+累加) + 表 $A6C1/$A6C2→基址，读 7 字节记录" +
       "→$29-$2C/$1A/$1B/$1C；按 $0481&7F<<1、$0482&7F<<1 二级指针取帧字→$04B1,X 精灵" +
       "流($05BC 游标，$1A 列数循环+($2F) 尾字)；帧号步进($0482 +1 或 $0481 -1/归零清 " +
       "$0480&7F、$0483=0)；尾 PLA、$1A-1 非零→jmp 已证 frame_flag 现场站 $A532(界内" +
       "回环≤2 次)else RTS。表(含 $A6C0 $60 终止项)独立 STATIC-DATA。入口=已证 frame_" +
       "flag_latch_a530 span 内 bmi 站 $A536(ev3，doc 预告出界支转正)。cold。",
};

// $A6C0（b116b）：单 RTS。双入口——(1) 已证 hud_attract_service_a55c span 内
// beq 站 $A6BB(mode==#$01 直返支，span 覆盖派发无缝接力，rts_lander_82f4 先例)；
// (2) far-RTS 弹栈落点(b115 advL3 实测 567 次)。$60 字节同时是 TBL-1A6C0 勘正后
// 窗($1a6c2 起)的前邻——勘正时已剔出窗，本批以执行实证转正。
const rts_lander_a6c0 = {
  name: "rts_lander_a6c0",
  entryPhys: 0x1a6c0,
  spans: [[0x1a6c0, 0x1a6c1]],
  doc: "单 RTS 落点：attract 服务 beq 直返支 $A6BB + far-RTS 弹栈落点(advL3 567 次)。",
};
// —— 第三十八批（2026-12-02）：$FE7B 两阶段校准延时 ——
// $FE7B（JSR 点 $F08C/$F2D8）：A→$13；主环 $FE7D：$13&$F0 为零则转尾，否则 Y=#$FA
//   连 JSR $FE6D（已证 delay_calibrated）4 次后 $13−#$10 回环 $FE7D。
//   尾 $FE9B（落穿兄弟入口）：$13&$0F 为零则 RTS；否则 $FEA1 Y=#$64 JSR $FE6D，
//   SBC#$01 BNE 回环（A 自身做递减计数）。$FEAB RTS。
const calibrated_wait_fe7b = {
  name: "calibrated_wait_fe7b",
  entryPhys: 0x1fe7b,
  spans: [[0x1fe7b, 0x1feac]],
  doc: "A 存 $13 后按高 4 位每轮 4×JSR 已证 delay_calibrated($FE6D)(Y=#$FA) 后 SBC#$10+JMP 回环 $FE7D；"
      + "再按低 4 位 Y=#$64 起 A 自减 SBC#$01 BNE 回环逐 1 递减 JSR $FE6D；两阶段校准延时；RTS@$FEAB。"
      + "体逐字节合。b243 全符。",
};

// $D039：主帧环（已证 $ED88 序列内 $EDC6）每帧 JSR 的帧相位服务。
// INC $0660；此门**只测 $0660 的 bit0**（奇→$D094 RTS；五带热路径 9.4K 走此）。b211 勘：旧注
// 『与 $065F 奇偶相位不合』把操作数记错——$065F 不参与此门（它只在后面的 $065F==0 门与索引里用）。
// 入口=已证主帧环内 JSR $EDC6（全 PRG 扫 20 39 d0 唯一一站）。
// $065F==0 → RTS。($065F&$7F)==1 时先做闸门：($00D3:$00D2) − #$00B0 有借位才继续。
// 服务体：$065E<0 → 置 #$02；CMP #$03 不 BCC → 置 0；Y=($065F&$7F)*3+$065E，
// A ← 表 $D092,y → $048F；INC $065E；$065F 正 → RTS，否则 $065E −= 2。
// 表 $D092.. 与 $D094 的 RTS 字节重叠——span 排除 $D092/$D093 数据字节，
// 只把 $D094 RTS 单独并入第二 span（首个双 span 冷/码混排例程）。
const frame_phase_service_d039 = {
  name: "frame_phase_service_d039",
  entryPhys: 0x1d039,
  spans: [[0x1d039, 0x1d092], [0x1d094, 0x1d095]],
  doc: "帧相位服务：$0660 相位门（热路径 RTS）+ $065F/$00D2 双闸门 → $065E 钳位(0..2)，" +
       "$048F ← 表 $D092,y（y=($065F&$7F)*3+$065E），$065E++/−2；" +
       "表字节 $D092/$D093 出 span，$D094 RTS 单列第二 span。",
};


// —— 第六十批（2026-12-03）：dock E $E 页邻居带收口（$EECA/$EF19） ——
// $EECA：帧握手。$F1=0；$EC=#$C0；JSR $FEAC 开显示；CLI；自旋等 $F1==1
// （NMI 服务置位）；$EA=1；JSR $FCED(已证 ppu_mask_set_18)；RTS。
// 入口=带内 JSR $EEB8（attract_screen_init_ee28 span 内，long/fz/boot 带实测 1×）
// + 带外静态站点 JSR phys$19539(bank6 log$9539)。
const nmi_handshake_eeca = {
  name: "nmi_handshake_eeca",
  entryPhys: 0x1eeca,
  spans: [[0x1eeca, 0x1eee4]],
  doc: "$F1=0+$EC=#$C0+$FEAC 开显示+cli+自旋等 $F1==1(NMI 置位)+$EA=1+JSR $FCED+RTS。入口=带内 JSR@$EEB8(实测 1×)+静态站点 phys$19539(bank6 log$9539)。",
};
// $EF19：X=#$58 递减自环延时+RTS。全 PRG 无 JSR/JMP 调用点+五带全表 0 转移
// =死延时登记（沿用 scroll_reset_zero_alt_f64d 死复制惯例），登记为结构完整
// 并销块 $EF1B(2 指令)账。
const delay_58_ef19 = {
  name: "delay_58_ef19",
  entryPhys: 0x1ef19,
  spans: [[0x1ef19, 0x1ef1f]],
  doc: "X=#$58 DEX/BNE 自环延时+RTS。全 PRG 无调用点+五带 0 转移=死延时，永不派发。",
};


// —— 第六十五批（2026-12-03）：$FE1F 递减扫描死变体 ——
// $FE1F：A=#$15/X=#$14/Y=#$16 装载 → stx $04 + dec $18（负则补写 $09）→
// tax(X=Y=#$16) 递减扫描环 {lda $04,X；非零则 dec；dex；cpx $04；bne} → RTS。
// 全 PRG 无 JSR/JMP 静态调用点(xrefs 实测 0 站)+$FE1E 属已证 pad_merge_fe12
// span 尾 RTS 静态不可达+五带 0 转移(predprobe 窄窗 1fe1f-1fe61 双带 0 命中)
// =死变体登记（沿 pad_stable_dead_fda2 惯例，有 block 起点 1fe30/1fe31/1fe37 减账）。
const delay_dec_scan_dead_fe1f = {
  name: "delay_dec_scan_dead_fe1f",
  entryPhys: 0x1fe1f,
  spans: [[0x1fe1f, 0x1fe3d]],
  doc: "死变体：#$15/#$14/#$16 装载+$04,X 递减扫描环 RTS。全 PRG 无调用点+五带 0 转移。",
};

module.exports = makeDomain("timing",
  [wait_frame_ge1, wait_frame_ge2, delay_x_nop, delay_x_dex, wait_frame_ge1_ret, delay_calibrated,
   wait_flag_f1_set, frame_tick_gate_ede9, main_frame_loop_ed88, pad_up_flip_eee4, frame_flag_latch_a530, hud_attract_service_a55c, rts_lander_a6c0, calibrated_wait_fe7b,
   frame_phase_service_d039, nmi_handshake_eeca, delay_58_ef19, delay_dec_scan_dead_fe1f],
  {
    0x1efd2: makeShell(()=>T.gen[0x1efd2], 0x1efd2, wait_frame_ge1.spans, "__idio_efd2"),
    0x1edd9: makeShell(()=>T.gen[0x1edd9], 0x1edd9, wait_frame_ge2.spans, "__idio_edd9"),
    0x1fe71: makeShell(()=>T.gen[0x1fe71], 0x1fe71, delay_x_nop.spans, "__idio_fe71"),
    0x1ec71: makeShell(()=>T.gen[0x1ec71], 0x1ec71, delay_x_dex.spans, "__idio_ec71"),
    0x1fb95: makeShell(()=>T.gen[0x1fb95], 0x1fb95, wait_frame_ge1_ret.spans, "__idio_fb95"),
    0x1fe6d: makeShell(()=>T.gen[0x1fe6d], 0x1fe6d, delay_calibrated.spans, "__idio_fe6d"),
    0x1ee23: makeShell(()=>T.gen[0x1ee23], 0x1ee23, wait_flag_f1_set.spans, "__idio_ee23"),
    0x1ede9: makeShell(()=>T.gen[0x1ede9], 0x1ede9, frame_tick_gate_ede9.spans, "__idio_ede9"),
    0x1ed88: makeShell(()=>T.gen[0x1ed88], 0x1ed88, main_frame_loop_ed88.spans, "__idio_ed88"),
    0x1eee4: makeShell(()=>T.gen[0x1eee4], 0x1eee4, pad_up_flip_eee4.spans, "__idio_eee4"),
    0x1a530: makeShell(()=>T.gen[0x1a530], 0x1a530, frame_flag_latch_a530.spans, "__idio_a530"),
    0x1a55c: makeShell(()=>T.gen[0x1a55c], 0x1a55c, hud_attract_service_a55c.spans, "__idio_a55c"),
    0x1a6c0: makeShell(()=>T.gen[0x1a6c0], 0x1a6c0, rts_lander_a6c0.spans, "__idio_a6c0"),
    0x1fe7b: makeShell(()=>T.gen[0x1fe7b], 0x1fe7b, calibrated_wait_fe7b.spans, "__idio_fe7b"),
    0x1d039: makeShell(()=>T.gen[0x1d039], 0x1d039, frame_phase_service_d039.spans, "__idio_d039"),
    0x1eeca: makeShell(()=>T.gen[0x1eeca], 0x1eeca, nmi_handshake_eeca.spans, "__idio_eeca"),
    0x1ef19: makeShell(()=>T.gen[0x1ef19], 0x1ef19, delay_58_ef19.spans, "__idio_ef19"),
    0x1fe1f: makeShell(()=>T.gen[0x1fe1f], 0x1fe1f, delay_dec_scan_dead_fe1f.spans, "__idio_fe1f"),
  });
const T=module.exports;
