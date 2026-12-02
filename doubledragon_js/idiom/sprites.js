"use strict";
/* idiom 域模块（G2 地道层）— sprites：精灵 OAM 影子缓冲例程。 */
const {makeShell, makeDomain}=require("./shell.js");

// 隐藏全部精灵（$D83E，636k 次循环/2 万帧带）：
//   LDX #$FC; LDA #$F0; 循环 STA $0200,x; CPX #0; BEQ 出口; DEX×4; JMP 回环。
// OAM 影子布局 4 字节/精灵（Y,tile,attr,X）：以步长 4 把 64 个精灵的 Y 字段
// 写 $F0（屏幕外）。JSR 调用点：$D87B/$E7A6/$EE87/$EE93（gen 标签扫描）。
const hide_all_sprites = {
  name: "hide_all_sprites",
  entryPhys: 0x1d83e,
  spans: [[0x1d83e, 0x1d850]],
  doc: "OAM 影子 $0200,x (x=$FC..0 步长4) 全写 $F0：隐藏全部 64 精灵。",
};

module.exports = makeDomain("sprites",
  [hide_all_sprites],
  {
    0x1d83e: makeShell(()=>S.gen[0x1d83e], 0x1d83e, hide_all_sprites.spans, "__idio_d83e"),
  });
const S=module.exports;
