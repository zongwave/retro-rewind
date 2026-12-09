"use strict";
/* idiom 域模块（G2 地道层）— tables：实体记录/表批量搬运。 */
const {makeShell, makeDomain}=require("./shell.js");

// 记录块搬运 32 字节（$AC83，JSR 调用点 3 处）：
//   LDY #0; 循环 { LDA ($29),X; STA $04B1,x; INX; INY; CPY #$20; BCC 回环 }; RTS。
//   b192 勘正寻址：LDA ($29),X 变址间址（B1）——X 索引 zp 指针槽而非数据偏移，
//   32 字节循环内 X 始终 <256 ⇒ 指针槽恒=[$29] 不滚，实际读 ($29)+0..31；
//   INX 仅喂目的地址 $04B1,x。源=($29) 指向的记录，目的=$04B1 表顺写。
const copy32_record_to_table = {
  name: "copy32_record_to_table",
  entryPhys: 0xac83,
  spans: [[0xac83, 0xac91]],
  doc: "把 ($29),X（定槽=$29）起 32 字节拷到 $04B1,x。b192 勘正：X 索引 zp 指针槽非数据偏移，数据偏移=Y。",
};

// 字节填充 $04B1,x 流（$AC7B，JSR 调用点 9 处）：
//   循环 { STA $04B1,x; INX; DEY; BNE 回环 }; RTS——把 A 连续写入 $04B1 起
//   Y 字节（X 递增；Y 入口为 0 时按 256 字节环绕）。调用点九处经全 PRG
//   字节扫复核恰中：$A8B0/$A975/$A97C/$A98C/$AA71/$AA88/$AACB/$AAD7/$ACF6
//   （OAM/记录表准备段；b206 xrefs 闭合）。
const fill_y_bytes_to_d4b1 = {
  name: "fill_y_bytes_to_d4b1",
  entryPhys: 0xac7b,
  spans: [[0xac7b, 0xac83]],
  doc: "A 连写 $04B1,x 共 Y 字节（X 递增，Y=0 环绕 256）；A 全程留存，出口 X+=Y、Y=0。",
};

// —— 槽位记录指针组计算（$869F，JSR 调用点 11 处——公共子程；
//    b178 对照 ph$1069F-$10715 全 span 通读，勘正 3 处）——
// 1) 状态分桶：$BF,x 依阈值 <$05→页0 / <$09→页3 / <$12→页0 / 否则页6，
//    页号+$19 基页→y，取修正表 $8716,y。勘正：取负的符号位来源=$C7,x
//    （PHP 在查表前压入 $C7,x 的 N；表值 bpl 跳过则 EOR+1 二补）——
//    旧注"负数取二补"笼统，负条件系记录字节而非表值自身。
// 2) $29:$2A = $0077,x:$0080,x + 修正（PLP 恢复 $C7,x 符号做高字节 ADC #$FF
//    页校正）；结果为负→$29:$2A 清零。
// 3) 勘正：门条件=$3C,x bit1（旧注误作 bit2）清零 且 $4A,x&$C0==$80：
//    命中变体支 $2B:$2C = $6918（全局 16 位基址）+ $00B6,x——旧注"$AD,x+2
//    （带进位）"有误，低字节直取 $6918 非 $AD,x+2；未命中直取 $2B:$2C=
//    $00AD,x:$00B6,x。
// 4) $2D:$2E←$0092,x:$009B,x。RTS。
// 解码注记：$86F4 一线性起点会整段错位（BPL/LDA $6918/…幻影指令），
// 本例程体请以 $869F 对齐反汇编为准。
const slot_record_ptrs = {
  name: "slot_record_ptrs",
  entryPhys: 0x1069f,
  spans: [[0x1069f, 0x10716]],
  doc: "槽X→记录指针组：$29:$2A=$0077,x:$0080,x+$8716 修正(符号源 $C7,x)负则清零；$2B:$2C 直取 $00AD/$00B6,x 或($3C,x bit1=0 且 $4A,x&$C0=$80)变体 $6918+$00B6,x；$2D:$2E=$0092/$009B,x。b178 勘正 bit1/变体基址/符号源。",
};

module.exports = makeDomain("tables", [copy32_record_to_table, fill_y_bytes_to_d4b1, slot_record_ptrs],
  {
    0xac83: makeShell(()=>TB.gen[0xac83], 0xac83, copy32_record_to_table.spans, "__idio_ac83"),
    0xac7b: makeShell(()=>TB.gen[0xac7b], 0xac7b, fill_y_bytes_to_d4b1.spans, "__idio_ac7b"),
    0x1069f: makeShell(()=>TB.gen[0x1069f], 0x1069f, slot_record_ptrs.spans, "__idio_869f"),
  });
const TB=module.exports;
