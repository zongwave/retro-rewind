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

// —— $FCD0-$FDA0 PPU 控制/传输助手群（固定 bank7）——
// $FCD0：A/$EC 压栈，$EC=0，$E9|=$80 写 $2000——随后 $FCE1 "BNE 自身"
//   自旋为永久禁区（不登记、不入任何 span），shell 在 $FCE1 前即让位。
const ppu_park_spin = {
  name: "ppu_park_spin",
  entryPhys: 0x1fcd0,
  spans: [[0x1fcd0, 0x1fce1]],
  doc: "存档 A/$EC，$EC=0 $E9|=$80 写 $2000 后置 $FCE1 自旋（禁区在 span 外让位）。",
};
// $FCED：$E8|=$18 经 $FCE7 写尾（出 span）——屏幕显示使能。
const ppu_mask_set_18 = {
  name: "ppu_mask_set_18",
  entryPhys: 0x1fced,
  spans: [[0x1fced, 0x1fcfa]],
  doc: "$E8|=$18 后 BNE 汇入 $FCE9 写 $2001（出 span 派发）。",
};
const ppu_mask_set_10 = {
  name: "ppu_mask_set_10",
  entryPhys: 0x1fcfa,
  spans: [[0x1fcfa, 0x1fd00]],
  doc: "$E8|=$10 后 JMP $FCE7 写尾（出 span）。",
};
const ppu_mask_clr_f8 = {
  name: "ppu_mask_clr_f8",
  entryPhys: 0x1fd00,
  spans: [[0x1fd00, 0x1fd07]],
  doc: "$E8&=$F7 后 JMP $FCE7 写尾（出 span）。",
};
const ppu_mask_set_08 = {
  name: "ppu_mask_set_08",
  entryPhys: 0x1fd07,
  spans: [[0x1fd07, 0x1fd0d]],
  doc: "$E8|=$08 后 BNE 汇入 $FCE9 写 $2001（出 span）。",
};
// $FD0D：读 $2002 清锁存，$E7/$E6 双写 $2006，$E9 写 $2000。
const ppu_addr_prime = {
  name: "ppu_addr_prime",
  entryPhys: 0x1fd0d,
  spans: [[0x1fd0d, 0x1fd20]],
  doc: "读 $2002 清锁存后 $E7:$E6 置 PPU 地址、$E9 写控制，RTS。",
};
// $FD20：显示关断下把 A 高 5 位定址、$05 字节 × $06 页写 $2007 的批量上传，
// 尾段 $FD59 高地址走 $C0 梯补写。
const ppu_bulk_write = {
  name: "ppu_bulk_write",
  entryPhys: 0x1fd20,
  spans: [[0x1fd20, 0x1fd6e]],
  doc: "关显示批量写 $2007（$05×$06 页），A≥$20 变体尾梯，X=$05 返回。",
};
// $FD6E：页4 指针 ($04),y 填 X 段（Y 每页 256 字节，$05 计数）。
const page4_fill_shift = {
  name: "page4_fill_shift",
  entryPhys: 0x1fd6e,
  spans: [[0x1fd6e, 0x1fd86]],
  doc: "A 值填充 ($04),y 共 X 字节（跨页递减 $05），RTS。",
};
// $FD8B：JSR $FDF0/$FE12 后，$E0:$E2 双槽 2 拍合并（TAY/EOR/AND 交换写回）。
const oam_shadow_merge = {
  name: "oam_shadow_merge",
  entryPhys: 0x1fd8b,
  spans: [[0x1fd8b, 0x1fda1]],
  doc: "预热 JSR 后 $E0,x/$E2,x 双槽合并两轮（BPL 出环落穿 $FDA1 派发）。",
};

// $FE62：OAM DMA 触发——#$00→$2003（OAM 源页 0）、#$02→$4014（启动 DMA，
// 512 周期）、RTS。两万帧约 7.9 万次（每帧一次的主通道）。
const oam_dma_trigger_fe62 = {
  name: "oam_dma_trigger_fe62",
  entryPhys: 0x1fe62,
  spans: [[0x1fe62, 0x1fe6d]],
  doc: "#$00→$2003，#$02→$4014 触发 OAM DMA 后 RTS。",
};

// $F5E0：PPU 模式翻转+滚动复位（被已证 mmc3_commit_ec6c JSR；亦他处调用）。
// $E9=($E9&$FC)|$0663^$02 写回并送 $2000（读 $2002 清锁存、$2005←#0/#$D0
// 滚动清零）；X=#$2B（($0663&2)==0 时 #$23）→ $2006←X、#0 复位 VRAM 地址。
// RTS。兄弟变体 $F611（无 EOR/VRAM 尾）双带冷，不随批。
const ppu_mode_toggle_f5e0 = {
  name: "ppu_mode_toggle_f5e0",
  entryPhys: 0x1f5e0,
  spans: [[0x1f5e0, 0x1f611]],
  doc: "$E9&=$FC|$0663^$02→$2000；$2005←#0/#$D0；$2006←#$2B 或 #$23/#$00。RTS。",
};
// $C8FB：PLA TAY RTS——记录流写梯族的 Y 恢复尾（前置 $C8F5/$C8F8 已把
// $19/$1A 弹回，此处弹 Y；两万帧约 3.8 万次）。
const restore_tail_c8fb = {
  name: "restore_tail_c8fb",
  entryPhys: 0x1c8fb,
  spans: [[0x1c8fb, 0x1c8fe]],
  doc: "PLA TAY RTS——写梯族共享 Y 恢复尾。",
};

// $CF14：PPU 单字节写+游标推进。$2C→$2006（高）、$2B→$2006（低）、
// $1A→$2007 写一字节；随 $2B:$2C++（16 位带进位）RTS。
// 前驱 $CEF0 段（属性流缓冲 $05BD 写+弹栈）落穿进入。
const ppu_write_bump_cf14 = {
  name: "ppu_write_bump_cf14",
  entryPhys: 0x1cf14,
  spans: [[0x1cf14, 0x1cf31]],
  doc: "$2C/$2B 锁存 $2006、$1A 写 $2007；$2B:$2C++ RTS。",
};

// —— 第三十五批（2026-12-02）：$FF9C 三次 VBlank 等待环 ——
// $FF9C 入口（上游 $FF9A LDX #$02 落穿；无静态 JSR 点）：LDA $2002；BPL $FF9C 自旋等
// VBlank 置位；DEX；BNE $FF9C——共候 3 次；X 耗尽落穿出界 $FFA4（初始化续段）。
const vsync_wait_3_ff9c = {
  name: "vsync_wait_3_ff9c",
  entryPhys: 0x1ff9c,
  spans: [[0x1ff9c, 0x1ffa4]],
  doc: "LDA $2002 BPL 自旋 + DEX BNE：候 3 次 VBlank；耗尽落穿 $FFA4（出界派发）。",
};

// —— 第三十八批（2026-12-02）：$FEAC/$FEB8 显示开关对（保留 A 的 PHA/PLA 形） ——
// $FEAC：PHA; $E9|#$80→$E9; STA $2000; PLA RTS——开显示。JSR 点 9 处
//   （$ADC2/$EED2/$EFA1/$EFB8/$F0E2/$F1FB/$F342/$F42D/$FB2E）。
const ppu_display_on_feac = {
  name: "ppu_display_on_feac",
  entryPhys: 0x1feac,
  spans: [[0x1feac, 0x1feb8]],
  doc: "PHA; $E9|#$80→$E9→$2000; PLA RTS——开启显示（A 原样保留）。JSR 点 9 处。",
};
// $FEB8：PHA; $E9&#$7F→$E9; STA $2000; PLA RTS——关显示。JSR 点 20+ 处
//   （$9503/$CD29/$E217/$ED0F/$ED28/$ED31/$EE28/$EE7B/$EE9C/$EF2F/$F053/$F079/
//    $F094/$F0B8/$F1A8/$F1CC/$F29D/$F2C1/$F306/$F355 …）。
const ppu_display_off_feb8 = {
  name: "ppu_display_off_feb8",
  entryPhys: 0x1feb8,
  spans: [[0x1feb8, 0x1fec4]],
  doc: "PHA; $E9&#$7F→$E9→$2000; PLA RTS——关闭显示（A 原样保留）。JSR 点 20+ 处。",
};

module.exports = makeDomain("ppu", [ppu_stream_update, ppu_park_spin,
  ppu_mask_set_18, ppu_mask_set_10, ppu_mask_clr_f8, ppu_mask_set_08,
  ppu_addr_prime, ppu_bulk_write, page4_fill_shift, oam_shadow_merge,
  oam_dma_trigger_fe62, ppu_mode_toggle_f5e0,
  restore_tail_c8fb, ppu_write_bump_cf14, vsync_wait_3_ff9c,
  ppu_display_on_feac, ppu_display_off_feb8],
  {
    0x1c670: makeShell(()=>P.gen[0x1c670], 0x1c670, ppu_stream_update.spans, "__idio_c670"),
    0x1fcd0: makeShell(()=>P.gen[0x1fcd0], 0x1fcd0, ppu_park_spin.spans, "__idio_fcd0"),
    0x1fced: makeShell(()=>P.gen[0x1fced], 0x1fced, ppu_mask_set_18.spans, "__idio_fced"),
    0x1fcfa: makeShell(()=>P.gen[0x1fcfa], 0x1fcfa, ppu_mask_set_10.spans, "__idio_fcfa"),
    0x1fd00: makeShell(()=>P.gen[0x1fd00], 0x1fd00, ppu_mask_clr_f8.spans, "__idio_fd00"),
    0x1fd07: makeShell(()=>P.gen[0x1fd07], 0x1fd07, ppu_mask_set_08.spans, "__idio_fd07"),
    0x1fd0d: makeShell(()=>P.gen[0x1fd0d], 0x1fd0d, ppu_addr_prime.spans, "__idio_fd0d"),
    0x1fd20: makeShell(()=>P.gen[0x1fd20], 0x1fd20, ppu_bulk_write.spans, "__idio_fd20"),
    0x1fd6e: makeShell(()=>P.gen[0x1fd6e], 0x1fd6e, page4_fill_shift.spans, "__idio_fd6e"),
    0x1fd8b: makeShell(()=>P.gen[0x1fd8b], 0x1fd8b, oam_shadow_merge.spans, "__idio_fd8b"),
    0x1fe62: makeShell(()=>P.gen[0x1fe62], 0x1fe62, oam_dma_trigger_fe62.spans, "__idio_fe62"),
    0x1f5e0: makeShell(()=>P.gen[0x1f5e0], 0x1f5e0, ppu_mode_toggle_f5e0.spans, "__idio_f5e0"),
    0x1c8fb: makeShell(()=>P.gen[0x1c8fb], 0x1c8fb, restore_tail_c8fb.spans, "__idio_c8fb"),
    0x1cf14: makeShell(()=>P.gen[0x1cf14], 0x1cf14, ppu_write_bump_cf14.spans, "__idio_cf14"),
    0x1ff9c: makeShell(()=>P.gen[0x1ff9c], 0x1ff9c, vsync_wait_3_ff9c.spans, "__idio_ff9c"),
    0x1feac: makeShell(()=>P.gen[0x1feac], 0x1feac, ppu_display_on_feac.spans, "__idio_feac"),
    0x1feb8: makeShell(()=>P.gen[0x1feb8], 0x1feb8, ppu_display_off_feb8.spans, "__idio_feb8"),
  });
const P=module.exports;
