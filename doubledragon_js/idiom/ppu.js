"use strict";
/* idiom 域模块（G2 地道层）— ppu：PPU nametable/调色板流更新器。 */
const {makeShell, makeDomain}=require("./shell.js");

// PPU 流写更新器（$C670，NMI 侧由主循环调用；无 JSR 标签，入口经标签扫描
// $C5F4 邻近 JMP/落穿族）：
//   现场：压 $19..$1C，$1B=#$78（PPU 状态节拍哨兵），游标 X=$05BB。
//   外环 $C683：X==$05BC（写满）→ $C6D4 弹栈 RTS。
//   命令解码：读 $2002 清锁存；$04B1,x 作 PPU 地址高字节写 $2006；
//   次字节 &$F0：$20 支/-$30 支决定是否再取一行地址低字节，并把属性位
//   OR 进 $E9（PPU mask 影子）写 $2000。
//   数据段：opcode 索引 ($C7E7,y)<<8|($C808,y) 向量 → JMPI $0019 进
//   $C747..$C7BE "写梯"（每级多一档，逐字节 $04B1,x→$2007 展开写入）。
//   写满梯尾 $C7C5：若 $04B1,x==#$3F（记录流终止符）→ 连写 $2006←$00×4
//   复位 PPU 地址并 STX $05BB；JMP $C683 回环续下一条命令。
const ppu_stream_update = {
  name: "ppu_stream_update",
  entryPhys: 0x1c670,
  spans: [[0x1c670, 0x1c7e5]],
  doc: "记录流 $04B1→PPU：命令解码(地址/mask)+向量写梯展开写 $2007，$3F 终止符复位地址回环。",
};

module.exports = makeDomain("ppu", [ppu_stream_update],
  {
    0x1c670: makeShell(()=>P.gen[0x1c670], 0x1c670, ppu_stream_update.spans, "__idio_c670"),
  });
const P=module.exports;
