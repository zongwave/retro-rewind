"use strict";
/* idiom 域模块（G2 地道层）— input：手柄移位寄存器读取。 */
const {makeShell, makeDomain}=require("./shell.js");

// 手柄位串读取（$FDFC，X=8 位计数由调用方置备）：
//   循环 8 轮 { LDA $4016; LSR a; ROL $E0; LSR a; ROL $04;
//               LDA $4017; LSR a; ROL $E1; LSR a; ROL $05; DEX; BNE } ; RTS。
// $4016/$4017 各读一位串行数据线，同拍把该位同时滚入两套移位寄存器：
// $E0/$E1（当前帧读数）与 $04/$05（上一帧/锁存副本，供 $FE12 边沿合成）。
// 入口：$FDFA 的 LDX #$08 落穿（前置 $4016 写 1/0 锁存脉冲在 $FDF0 段），
// 及 DEX/BNE 回跳；RTS 返回 strobe 调用方。
const read_pad_bits = {
  name: "read_pad_bits",
  entryPhys: 0x1fdfc,
  spans: [[0x1fdfc, 0x1fe12]],
  doc: "从 $4016/$4017 位串读 8 轮，滚入 $E0/$04 与 $E1/$05 双移位寄存器后 RTS。",
};

// $FDF0：手柄锁存脉冲。X=$E5+1 写 $4016（strobe=1）、DEX 写回（strobe=0）、
// X=#8，落穿已证 read_pad_bits（$FDFA 的 LDX #$08 属本 span 尾）。
const pad_strobe_latch_fdf0 = {
  name: "pad_strobe_latch_fdf0",
  entryPhys: 0x1fdf0,
  spans: [[0x1fdf0, 0x1fdfc]],
  doc: "$E5+1→$4016、回写→$4016（锁存脉冲），X=#8 落穿已证位串读。",
};

// $FB3F：等键门。$E0|$E1&$D0 非零→出 span $FB51；为零且 $F1<3→自环回
// $FB3F；$F1≥3→出 span $FB4D。参照机等价自旋，护栏让位。
const wait_pad_fb3f = {
  name: "wait_pad_fb3f",
  entryPhys: 0x1fb3f,
  spans: [[0x1fb3f, 0x1fb4d]],
  doc: "($E0|$E1)&$D0 非零→$FB51；$F1<3 自环；否则出 span $FB4D。",
};

// —— 第二十八批（2026-12-02）：$FDA1 拷贝环尾 RTS + $FE12 手柄状态合并 ——
const rts_fda1 = {
  name: "rts_fda1",
  entryPhys: 0x1fda1,
  spans: [[0x1fda1, 0x1fda2]],
  doc: "单字节 RTS——$FD95 手柄拷贝环尾。b218 环体字节确：$FD93 起 LDA $E0,X/TAY/EOR $E2,X/AND $E0,X/STA "
      + "$E0,X/STY $E2,X/DEX/BPL 回边，对齐 $FD93 译码干净（旧注 da65 乱析系工具史非现况）；$FDA1=环尽 "
      + "尾落穿，无静态 JSR/JMP。勿扩 span。b218 全符。",
};
const pad_merge_fe12 = {
  name: "pad_merge_fe12",
  entryPhys: 0x1fe12,
  spans: [[0x1fe12, 0x1fe1f]],
  doc: "手柄合并：$E0|=$04、$E1|=$05 后 RTS（锁存态并入当前帧态）。",
};

// ---- 40 批 ----
// $98E4（JSR $8825 已证 far_dispatch_8825，全 PRG 唯一站）：Select 键服务。三门 $E2 bit5 +
// $FFF6 为负（b212 勘：旧注『$FFF6>=0』方向反——LDA $FFF6; BPL 即出，bit7=1 才续）+
// $E0&$CF 非零（==0 直跳尾部探测）。梯级在 AND #$CF 后逐 ASL，掩码已清 bit4/bit5：
// bit0→再过 $0422<$0E 门（旧注漏）才 $34|=#$01 RTS；bit1→INC $0423+JSR $8F18 RTS；
// 随后连三 ASL 仅末次 C 被分支——测 bit4，已被掩码恒 0 ⇒ STA $3E=0 支静态不可达；
// 同理 bit5 支 STA $3F=0 不可达；末 ASL 测 bit6：非零→RTS，零→落尾。尾：$E1&$40
// 探测，两种结果都合流 $992C RTS，结果被弃（死探测）。旧注 bit2/bit3/bit4 位号全错。
// $992D 起为数据表出 span。
const pad_select_service_98e4 = {
  name: "pad_select_service_98e4",
  entryPhys: 0x198e4,
  spans: [[0x198e4, 0x1992d]],
  doc: "Select 服务（JSR $8825 唯一站）：$E2 bit5 + $FFF6 为负（bit7=1；b212 勘旧注方向反）+ "
      + "$E0&$CF 非零三门下梯级——bit0→$0422<$0E 门后 $34|=#$01；bit1→INC $0423+JSR $8F18；"
      + "$3E/$3F 清零支因 AND #$CF 清 bit4/bit5 静态不可达（b212 勘旧注位号）；bit6 非零→RTS，"
      + "余落 $E1&$40 死探测合流 $992C RTS。",
};


// —— 第六十四批（2026-12-03）：$FDA2/$FDB8/$FDD4 手柄稳定采样/快照死变体三族 ——
// 三族均：全 PRG 无 JSR/JMP 静态调用点(xrefs 字节扫 实测 0 站)+表字节对无+五带
// 0 转移——沿 screen_init_c_dead 惯例登记(有 block 起点故减账)。
// $FDA2：双采样候稳环(JSR 已证 $FDF0 ×2，$E0/$E1 双字节比对，稳后出 span 落
// $FD91 已证 oam_shadow_merge 拷贝环)。
const pad_stable_dead_fda2 = {
  name: "pad_stable_dead_fda2",
  entryPhys: 0x1fda2,
  spans: [[0x1fda2, 0x1fdb8]],
  doc: "死变体：$FDF0 双采样候 $E0/$E1 稳→出 span $FD91。全 PRG 无调用点+五带 0 转移。 "
      + "体逐字节合、入口静态站复核字确。b253 全符。",
};
// $FDB8：同族带合并变体(每采样后 JSR 已证 $FE12)。
const pad_stable2_dead_fdb8 = {
  name: "pad_stable2_dead_fdb8",
  entryPhys: 0x1fdb8,
  spans: [[0x1fdb8, 0x1fdd4]],
  doc: "死变体：$FDF0+$FE12 双采样候稳→出 span $FD91。全 PRG 无调用点+五带 0 转移。 "
      + "双采样环($FDF0+$FE12)逐字节合、JSR/JMP 全库零调用复扫合。b254 全符。",
};
// $FDD4：快照+边沿历史变体：JSR $FDF0 后 $04/$05→$E2/$E3，X=3..0 环
// $E0,X/$DC,X 双字节交换(b207 实化：TAY→EOR $DC,X→AND $E0,X→STA $E0,X→STY $DC,X，
// 即新 $DC,X=旧 $E0,X、新 $E0,X=旧 $E0,X & ~旧 $DC,X，AND 混合非纯对调)后 RTS。
const pad_snapshot_dead_fdd4 = {
  name: "pad_snapshot_dead_fdd4",
  entryPhys: 0x1fdd4,
  spans: [[0x1fdd4, 0x1fdf0]],
  doc: "死变体：$FDF0 采样+$04/$05→$E2/$E3 快照+$E0/DC 双缓冲交换环 RTS。全 PRG 无调用点+五带 0 转移。",
};

// —— 第六十五批（2026-12-03）：$FE3D 双字节 ROR 移位死变体 ——
// $FE3D：压 X/Y → X=#$17/Y=#$02：$00,X&$02 与 $01,X&$02 eor 定进位(clc/sec) →
// ror $00,X;inx 双字节右移环(dey bne) → PLA 还原 Y/X → lda $17 → RTS。
// 全 PRG 无 JSR/JMP 静态调用点(xrefs 实测 0 站)+五带 0 转移=死变体登记。
// 块 1fe55 已随 R3-POINTER LFE55(win$fe55)划账，本例程 0 新块；
// 尾界 $1FE62=已证 oam_dma_trigger_fe62 span 起点（exclusive 无重叠）。
const pad_ror_pair_dead_fe3d = {
  name: "pad_ror_pair_dead_fe3d",
  entryPhys: 0x1fe3d,
  spans: [[0x1fe3d, 0x1fe62]],
  doc: "死变体：X=#$17 双字节 eor 进位+ror 右移环+lda $17 RTS。全 PRG 无调用点+五带 0 转移；块 1fe55 R3 已划。",
};

module.exports = makeDomain("input", [read_pad_bits, pad_strobe_latch_fdf0,
  wait_pad_fb3f, rts_fda1, pad_merge_fe12, pad_select_service_98e4,
  pad_stable_dead_fda2, pad_stable2_dead_fdb8, pad_snapshot_dead_fdd4,
  pad_ror_pair_dead_fe3d],
  {
    0x1fdfc: makeShell(()=>IN.gen[0x1fdfc], 0x1fdfc, read_pad_bits.spans, "__idio_fdfc"),
    0x1fdf0: makeShell(()=>IN.gen[0x1fdf0], 0x1fdf0, pad_strobe_latch_fdf0.spans, "__idio_fdf0"),
    0x1fb3f: makeShell(()=>IN.gen[0x1fb3f], 0x1fb3f, wait_pad_fb3f.spans, "__idio_fb3f"),
    0x1fda1: makeShell(()=>IN.gen[0x1fda1], 0x1fda1, rts_fda1.spans, "__idio_fda1"),
    0x1fe12: makeShell(()=>IN.gen[0x1fe12], 0x1fe12, pad_merge_fe12.spans, "__idio_fe12"),
    0x198e4: makeShell(()=>IN.gen[0x198e4], 0x198e4, pad_select_service_98e4.spans, "__idio_98e4"),
    0x1fda2: makeShell(()=>IN.gen[0x1fda2], 0x1fda2, pad_stable_dead_fda2.spans, "__idio_fda2"),
    0x1fdb8: makeShell(()=>IN.gen[0x1fdb8], 0x1fdb8, pad_stable2_dead_fdb8.spans, "__idio_fdb8"),
    0x1fdd4: makeShell(()=>IN.gen[0x1fdd4], 0x1fdd4, pad_snapshot_dead_fdd4.spans, "__idio_fdd4"),
    0x1fe3d: makeShell(()=>IN.gen[0x1fe3d], 0x1fe3d, pad_ror_pair_dead_fe3d.spans, "__idio_fe3d"),
  });
const IN=module.exports;
