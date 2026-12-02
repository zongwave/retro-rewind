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

// 精灵记录装载外环（$EA4D，JSR/落穿入口；尾 JMP $E871 出 span）：
//   LDY $0B; LDX $04A7; LDA ($2D),y→$0201,x（OAM Y）;
//   ($2B),y EOR $1B →$0202,x（tile 属性翻转修正）;
//   JSR $EA7B（entities 域 object_delta_from_record，嵌套组合）求视口差：
//     C=0（在视口外）→ 记录指针 $04A7 -= 4 回退重取，减到 0 则 BEQ 出 span；
//     C=1 → $0C += 2、$0B++、$1C--；BNE 回环处理下一条记录。
// span 含 $EA6E 的 BCS 目标与回跳目标 $EA4D；$EA78 起的收尾不在本例程。
const stage_sprite_records = {
  name: "stage_sprite_records",
  entryPhys: 0x1ea4d,
  spans: [[0x1ea4d, 0x1ea78]],
  doc: "精灵记录流→OAM 影子 $0201/$0202,x：属性 EOR $1B，视口差 C=0 则记录指针回退 4 重试，$1C 计数外环。",
};

module.exports = makeDomain("sprites",
  [hide_all_sprites, stage_sprite_records],
  {
    0x1d83e: makeShell(()=>S.gen[0x1d83e], 0x1d83e, hide_all_sprites.spans, "__idio_d83e"),
    0x1ea4d: makeShell(()=>S.gen[0x1ea4d], 0x1ea4d, stage_sprite_records.spans, "__idio_ea4d"),
  });
const S=module.exports;
