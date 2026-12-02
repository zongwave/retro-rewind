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

module.exports = makeDomain("math", [mul8_shift_add],
  {
    0x148dd: makeShell(()=>MT.gen[0x148dd], 0x148dd, mul8_shift_add.spans, "__idio_88dd"),
  });
const MT=module.exports;
