"use strict";
/* idiom 域模块（G2 地道层）— tables：实体记录/表批量搬运。 */
const {makeShell, makeDomain}=require("./shell.js");

// 记录块搬运 32 字节（$AC83，JSR 调用点 3 处）：
//   LDY #$00; 循环 { LDA ($29),y; STA $04B1,x; INX; INY; CPY #$20; BCC 回环 }; RTS。
// 源=实体记录指针 ($29) 偏移 y，目的=$04B1 表 + x 递增。
const copy32_record_to_table = {
  name: "copy32_record_to_table",
  entryPhys: 0xac83,
  spans: [[0xac83, 0xac91]],
  doc: "把 ($29),y 起的 32 字节拷到 $04B1,x（x/y 同步递增）后 RTS。",
};

module.exports = makeDomain("tables", [copy32_record_to_table],
  {
    0xac83: makeShell(()=>TB.gen[0xac83], 0xac83, copy32_record_to_table.spans, "__idio_ac83"),
  });
const TB=module.exports;
