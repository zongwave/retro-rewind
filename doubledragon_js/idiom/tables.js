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

// 字节填充 $04B1,x 流（$AC7B，JSR 调用点 9 处）：
//   循环 { STA $04B1,x; INX; DEY; BNE 回环 }; RTS——把 A 连续写入 $04B1 起
//   Y 字节（X 递增；Y 入口为 0 时按 256 字节环绕）。调用点集中在
//   $A8B0/$A975/$A97C/$A98C/$AA71/$AA88/$AACB/$AAD7/$ACF6（OAM/记录表准备段）。
const fill_y_bytes_to_d4b1 = {
  name: "fill_y_bytes_to_d4b1",
  entryPhys: 0xac7b,
  spans: [[0xac7b, 0xac83]],
  doc: "A 连写 $04B1,x 共 Y 字节（X 递增，Y=0 环绕 256），x/Y 现场留存。",
};

// 槽位记录指针组计算（$869F，JSR 调用点 11 处——公共子程）：
//   1) 状态分桶：$BF,x 依阈值 <$05→页0 / <$09→页3 / <$12→页0 / 否则页6，
//      页号加 $19 基页后取符号表 $8716,y（负数取二补）作为 X 位移修正；
//   2) 槽基表 $0077/$0080 + 修正（PHP/PLP 保符号做 16 位带页校正）→ $29/$2A；
//      若结果为负 → $29/$2A 清零；
//   3) $2B/$2C←$AD/$B6 槽表：默认直取；当 $3C,x bit2 清零且 $4A,x&$C0==$80
//      时 $2B/$2C←$AD,x+2（带进位）——"下一记录"视差变体；
//   4) $2D/$2E←$92/$9B 槽表。RTS。
const slot_record_ptrs = {
  name: "slot_record_ptrs",
  entryPhys: 0x1069f,
  spans: [[0x1069f, 0x10716]],
  doc: "槽X→记录指针组 $29/$2A（状态分桶+符号修正表）与 $2B/$2C（+2 视差变体）、$2D/$2E。",
};

module.exports = makeDomain("tables", [copy32_record_to_table, fill_y_bytes_to_d4b1, slot_record_ptrs],
  {
    0xac83: makeShell(()=>TB.gen[0xac83], 0xac83, copy32_record_to_table.spans, "__idio_ac83"),
    0xac7b: makeShell(()=>TB.gen[0xac7b], 0xac7b, fill_y_bytes_to_d4b1.spans, "__idio_ac7b"),
    0x1069f: makeShell(()=>TB.gen[0x1069f], 0x1069f, slot_record_ptrs.spans, "__idio_869f"),
  });
const TB=module.exports;
