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
  doc: "8 次移位相加乘法：acc 按 $02 各位累加 $03 并循环右移对齐，结果写 $02；X 现场保存恢复。",
};

// 24 位循环左移 Y 次（$AB12）：
//   循环 { ASL $19; ROL $1A; ROL $1B; DEY; BNE 回环 }; tail JMP $AAFF（出 span）。
//   24 位值 $1B:$1A:$19 经进位循环左移 Y 位。入口两路：$AB10 的
//   LDY #$04 落穿（固定 4 位缩放）与 DEX/BNE 类回跳；tail 属调用方续段。
const rot24_left_by_y = {
  name: "rot24_left_by_y",
  entryPhys: 0xab12,
  spans: [[0xab12, 0xab1b]],
  doc: "$1B:$1A:$19 24 位经 C 循环左移 Y 位；尾 JMP $AAFF 出 span 由派发续跑。",
};

// 16 位除 240 移位长除（$C906，$C904 LDX #$09 落穿进入）：
//   9 轮 { 部分积 $2C 减 $F0（借位看 $04）；不减则回滚保留；
//          $05 滚入借位、$2B/$2C/$04 左移一位；DEX BNE }；
//   收尾 LSR/ROR 归一 → 余数留 $2C、商低字节经 A 返回（$04/$05 为商窗口）。
//   与 $DEFA 版本互为镜像（那一版窗口在 $2D/$2E、操作 $29/$2A/$2C）。
const div16_by_240 = {
  name: "div16_by_240",
  entryPhys: 0x1c906,
  spans: [[0x1c906, 0x1c934]],
  doc: "9 轮移位相减长除 /240：余数留 $2C，商在 $04/$05，A=商低字节。",
};

module.exports = makeDomain("math", [mul8_shift_add, rot24_left_by_y, div16_by_240],
  {
    0x148dd: makeShell(()=>MT.gen[0x148dd], 0x148dd, mul8_shift_add.spans, "__idio_88dd"),
    0xab12: makeShell(()=>MT.gen[0xab12], 0xab12, rot24_left_by_y.spans, "__idio_ab12"),
    0x1c906: makeShell(()=>MT.gen[0x1c906], 0x1c906, div16_by_240.spans, "__idio_c906"),
  });
const MT=module.exports;
