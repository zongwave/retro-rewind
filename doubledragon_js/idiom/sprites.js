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
  spans: [[0x1d83e, 0x1d851]],
  doc: "OAM 影子 $0200,x (x=$FC..0 步长4) 全写 $F0：隐藏全部 64 精灵；" +
       "span 延尾收编 $D850 RTS（第二十四批）。",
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

// OAM 行序镜像重排（$D0B7，$D0B5 LDX #$06 落穿进入）：
//   1) 扫描 7 个实体槽 $3C,x 取活跃计数 Y 与其 $92,x 优先级极值 $19(max)/
//      $1A(min)；活跃<3 或极差>=$0A 直接跳收尾 RTS。
//   2) 镜像重排：$19=#$20 轮外环，每轮 X 自 0 升、Y 自 $FC 降，成对交换
//      OAM 影子 $0200 的 Y 字段（3 连交换展开），轮末 Y 指针 -= 7；DEC $19 回环。
//   3) 收尾弹栈恢复 $19/$1A 现场后 RTS。
const mirror_sort_oam_y = {
  name: "mirror_sort_oam_y",
  entryPhys: 0x1d0b7,
  spans: [[0x1d0b7, 0x1d139]],
  doc: "活跃槽≥3 且优先级极差<$0A 时对 OAM $0200 Y 字段做 32 轮镜像对半交换重排，恢复现场 RTS。",
};

// $C5E7：OAM 扫描环 32 位回绕尾（E 标签中段入口）：INX INY；Y&$1F≠0 →
// 出 span $C5DB 续环；整圈则 $05B1←Y、$05BC←X 记录后 JMP 已证 $C596。
const oam_scan_wrap_c5e7 = {
  name: "oam_scan_wrap_c5e7",
  entryPhys: 0x1c5e7,
  spans: [[0x1c5e7, 0x1c5f5]],
  doc: "INX INY；Y&$1F≠0→$C5DB（出 span）；否则记 $05B1/$05BC JMP $C596。",
};

module.exports = makeDomain("sprites",
  [hide_all_sprites, stage_sprite_records, mirror_sort_oam_y,
   oam_scan_wrap_c5e7],
  {
    0x1d83e: makeShell(()=>S.gen[0x1d83e], 0x1d83e, hide_all_sprites.spans, "__idio_d83e"),
    0x1ea4d: makeShell(()=>S.gen[0x1ea4d], 0x1ea4d, stage_sprite_records.spans, "__idio_ea4d"),
    0x1d0b7: makeShell(()=>S.gen[0x1d0b7], 0x1d0b7, mirror_sort_oam_y.spans, "__idio_d0b7"),
    0x1c5e7: makeShell(()=>S.gen[0x1c5e7], 0x1c5e7, oam_scan_wrap_c5e7.spans, "__idio_c5e7"),
  });
const S=module.exports;
