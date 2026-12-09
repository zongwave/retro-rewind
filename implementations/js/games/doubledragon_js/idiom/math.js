"use strict";
/* idiom 域模块（G2 地道层）— math：定宽乘法/移位子程。 */
const {makeShell, makeDomain}=require("./shell.js");

// 8 位移位-相加乘法（$88DD，JSR 调用点 ≥3 处）：
//   LDA $02; BNE 继续; RTS（乘数=0 早退）; TXA; PHA（保 X）; LDA #$00; LDX #$08;
//   循环 8 次 { LSR $02; BCC 跳过; CLC; ADC $03; 回环标 ROR A; DEX; BNE };
//   STA $02; PLA; TAX; RTS。
// 观测语义：$02（乘数）逐位右移，置位轮把 $03（被乘数）累加进 A 并经循环
// 右移对齐——8×8 乘法主循环，低字节结果写回 $02。X 经栈保存恢复。
const mul8_shift_add = {
  name: "mul8_shift_add",
  entryPhys: 0x148dd,
  spans: [[0x148dd, 0x148f8]],
  doc: "8 次移位相加乘法：$02=0 早退 RTS；acc 按 $02 各位累加 $03 并 ROR 循环右移对齐，低字节写回 $02（高字节弃，结果>255 截断）；X 栈保存恢复。b194 注早退门已验+截断口径。",
};

// 24 位循环左移 Y 次（$AB12）：
//   循环 { ASL $19; ROL $1A; ROL $1B; DEY; BNE 回环 }; tail JMP $AAFF（出 span）。
//   24 位值 $1B:$1A:$19 经进位循环左移 Y 位。入口两路：$AB10 的
//   LDY #$04 落穿（固定 4 位缩放）与 DEX/BNE 类回跳；tail 属调用方续段。
const rot24_left_by_y = {
  name: "rot24_left_by_y",
  entryPhys: 0xab12,
  spans: [[0xab12, 0xab1b]],
  doc: "$1B:$1A:$19 24 位经 C 循环左移 Y 位（Y=0 入口按 256 次环绕，DEY/BNE）；尾 JMP $AAFF 出 span 由派发续跑（非 RTS，b192 注）。",
};

// 16 位除 240 移位长除（$C906，$C904 LDX #$09 落穿进入）：
//   9 轮 { 部分积 $2C 减 $F0（借位看 $04）；不减则回滚保留；
//          $05 滚入借位、$2B/$2C/$04 左移一位；DEX BNE }；
//   收尾 LSR/ROR 归一 → 余数留 $2C、商低字节经 A 返回（$04/$05 为商窗口）。
//   与 $DEFA 版本互为镜像（那一版窗口在 $2D/$2E、操作 $29/$2A/$2C）。
const div16_by_240 = {
  name: "div16_by_240",
  entryPhys: 0x1c906,
  spans: [[0x1c906, 0x1c997]],
  doc: "9 轮移位相减长除 /240（入口须 X=#9，$C904 落穿）：被除数 $04:$2C（$2B 同左移"
      + "但不入运算，b192 注）；试减暂存 $06/$07；商位滚入 $05；收尾 LSR/ROR 后余数"
      + "同时留 $2C 与 $04，A=商低=$05。镜像版 $DEFA 实证：窗口 $2D/$2E、操作"
      + " $29:$2A:$2C、商 $2F（b192 反汇编对句证实旧注）。b86 span 延长"
      + " [c934,c997) 吞 $c933 记录基指针表（先例 TBL-9383；LC934/LC986"
      + " STATIC-DATA 窗沿例注记不重复划账，同 b75 REC 重叠窗先例）。",
};

// $C8FE：div16_by_240 的另一入口前奏（$C8FB 恢复尾的前驱族）：LDA #0 清 $04/$05
// 双字节（b200 实证窗口实名=$04/$05，旧注笼统）、X=#9，落穿已证 $C906 长除本体。
const div_preamble_c8fe = {
  name: "div_preamble_c8fe",
  entryPhys: 0x1c8fe,
  spans: [[0x1c8fe, 0x1c906]],
  doc: "$04=$05=0、X=#9 后落穿已证 div16_by_240——除法前奏。",
};


// —— 第一百三十批（2026-12-12）：$D652 8 位除法（恢复式，$19:A 16 位移位寄存器）——
// $C000 跳表项 $C003 的目标；见 recordbuf.far_trampoline_c003。38-bin 冷(动态槽未选过)。
const div8_x_by_y_d652 = {
  name: "div8_x_by_y_d652",
  entryPhys: 0x1d652,
  spans: [[0x1d652, 0x1d679]],
  doc: "X÷Y：压栈保 $19/$1A→$19=X、$1A=Y；8 次 $19:A 移位寄存器恢复除法(asl 播种首轮，"
     + "每轮 rol A/CMP $1A/bcc 跳/SBC $1A/rol $19 进商位)；尾 TAX=余数、LDY $19=商、"
     + "2×PLA 复原、TYA→A=商。入口=唯一静态跳 JMP $D652@ph$1c003(冷跳表槽，0 转移)。Y=0 未定义。",
};

// —— 第一百五十一批（2026-12-07）：$D640 零页指针 16 位取负（补码）——
// b149 orphan 分诊"例程化候选"转正。10 条指令直线体，右邻热(div8 邻域 hist 1623)。
const negate16_29_d640 = {
  name: "negate16_29_d640",
  entryPhys: 0x1d640,
  spans: [[0x1d640, 0x1d652]],
  doc: "$2A:$29 16 位二补数取负：LDA $29/EOR#$FF/CLC/ADC#$01/STA $29；"
     + "LDA $2A/EOR#$FF/ADC#$00/STA $2A；RTS（低字节 CLC 清旧进位、高字节带进位补 1）。"
     + "唯一静态入口=JSR $D640@ph$1d8af——该站在已账 DEADCODE 窗 ISLAND-1D88E 内、"
     + "40-bin hist 0 ⇒ 例程从未执行(冷)。span 尾贴已证 div8_x_by_y_d652 "
     + "[1d652,1d679)(half-open 零撞)；span 内嵌 da65 错位别名块 ph$1d64a(ROL 假起点)随 span 吸收。",
};

module.exports = makeDomain("math", [mul8_shift_add, rot24_left_by_y, div16_by_240,
  div_preamble_c8fe, div8_x_by_y_d652, negate16_29_d640],
  {
    0x148dd: makeShell(()=>MT.gen[0x148dd], 0x148dd, mul8_shift_add.spans, "__idio_88dd"),
    0xab12: makeShell(()=>MT.gen[0xab12], 0xab12, rot24_left_by_y.spans, "__idio_ab12"),
    0x1c906: makeShell(()=>MT.gen[0x1c906], 0x1c906, div16_by_240.spans, "__idio_c906"),
    0x1c8fe: makeShell(()=>MT.gen[0x1c8fe], 0x1c8fe, div_preamble_c8fe.spans, "__idio_c8fe"),
    0x1d652: makeShell(()=>MT.gen[0x1d652], 0x1d652, div8_x_by_y_d652.spans, "__idio_d652"),
    0x1d640: makeShell(()=>MT.gen[0x1d640], 0x1d640, negate16_29_d640.spans, "__idio_d640"),
  });
const MT=module.exports;
