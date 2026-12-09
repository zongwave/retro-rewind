"use strict";
/* idiom 域模块（G2 地道层）— ppu：PPU nametable/调色板流更新器。 */
const {makeShell, makeDomain}=require("./shell.js");

// —— PPU 记录流预算写更新器（$C670，b176 对照 ph$1C670-$1C7E4 全 span 通读重写）——
// 职责：把命令流 $04B1..（游标 $05BB，流尾哨兵 $05BC）按"每次调用字节预算"
// 翻译为 PPU 写入。$1B=#$78=每次调用预算 120B（勘正旧注"PPU 状态节拍哨兵"——
// 实为预算额度）；预算耗尽→本条命令整体不执行、游标不推进、弹栈 RTS，
// 下次调用自同条命令重试（$05BB 仅在写梯尾 $C7E1 推进，为唯一提交点）。
// 已证调用方（同 bank7）：$C109 成对 JSR+自旋 $C10C（读到 $05BB 有推进则续跳，
// 直至流排空）；$EB67/$EB92/$EBE4 主帧链（前置读 $2002 清锁存、随后写 $2001）。
// 现场：进出保存/恢复 $19-$1C（压 $19,$1A,$1B,$1C；$C6D4 逆序弹回）。
// 外环 $C683：X==$05BC（流已排空）→ $C6D4 弹栈 RTS。
// 命令头：LDA $2002 清锁存；hi=$04B1,x 写 $2006；opcode=hi&$F0：
//   =$20/=$30 → 再取一字节写 $2006（地址低字节），且 $E9=($E9 AND #$FB) OR
//   属性字节 → 写 $2000（勘正旧注：先清 bit2 再 OR，非纯"属性位 OR 进"）；
//   随后数据字节 <$21 续行，否则经 $C6B7 NOP 落空操作汇入 $C6B9（形态未证）。
// 预算扣减：$1C=数据字节+$0E（命令头 14B=opcode+双地址+属性+长度），
//   $1B-=$1C；BCS（预算不足）→ $C6D4 早退（95-bin 带内实证 9.39M 次，热路径）。
// 写梯派发：INC X 后 JMPI ($0019)，向量=$C808,y 低字节 | $C7E7,y 高字节
//   （勘正旧注高低表序写反；$C7E7 33 项=$C7×31+$C6×2、$C808 61 项降步长 2，
//   y=调用方给定选择子，索引语义未证）。梯目标 $C6E5..$C7BF 每级降 2B，
//   写 30..1 字节到 $2007（勘正旧注起点 $C747，实为 $C6E5）。
// 梯尾 $C7C5（全梯共用）：PHA X 暂存新游标；若旧游标处 opcode==#$3F（终止符）
//   → $2006 连写 $3F,$00,$00,$00（勘正旧注"$00×4"：首写实为 $3F；锁存 toggling
//   下终态地址 $3F00，"复位"动机未证）；PLA→STX $05BB 提交游标；JMP $C683。
// span 界说：$1C7E5/$1C7E6 两字节为 span 尾与 $C7E7 高表间的冷间隙（95-bin 零 fetch）。
const ppu_stream_update = {
  name: "ppu_stream_update",
  entryPhys: 0x1c670,
  spans: [[0x1c670, 0x1c7e5]],
  doc: "PPU 记录流预算写入器：每次调用预算 $78 字节，流 $04B1 命令解码(地址/mask)+30..1 字节写梯展开写 $2007；预算不足整体早退游标不动，$3F 终止符时 $2006 复位 $3F00；游标 $05BB 仅写梯尾提交。",
};

// —— $FCD0-$FDA0 PPU 控制/传输助手群（固定 bank7）——
// $FCD0：A/$EC 压栈，$EC=0，$E9|=$80 写 $2000——随后 $FCE1 "BNE 自身"
//   自旋为永久禁区（不登记、不入任何 span），shell 在 $FCE1 前即让位。
const ppu_park_spin = {
  name: "ppu_park_spin",
  entryPhys: 0x1fcd0,
  spans: [[0x1fcd0, 0x1fce1]],
  doc: "存档 A/$EC，$EC=0 $E9|=$80 写 $2000 后置 $FCE1 自旋（自旋尾已证 b92 park_spin_tail_fce1）。",
};
// $FCED：$E8|=$18 经 $FCE7 写尾（出 span）——屏幕显示使能。
const ppu_mask_set_18 = {
  name: "ppu_mask_set_18",
  entryPhys: 0x1fced,
  spans: [[0x1fced, 0x1fcfa]],
  doc: "$FCED：$E8|=$18(LDA/ORA#$18) 后 BNE(恒取)汇入共享尾 $FCE7 STA $e8+STA $2001+RTS(出 span)。入口=JSR 恰 "
      + "2 站 $EEE0/$EFB2(xrefs 字确)。span [FCED,FCFA) 含三兄弟变体：$FCF3 AND#$EF+JMP $FCE7(被 $FD0B BNE "
      + "恒取阻断不可达)、$FCFA ORA#$10 BNE(恒取)、$FD00 AND#$F7+JMP $FCE7($FD04)。b249 补勘正 b248：死变体结论"
      + "仅 $FCF3/$FD00 成立(JSR 全库零字确)；$FCFA 有活调用 JSR $EF96(phys$1EF96)恰 1 站，已单列 ppu_mask_set_10 "
      + "拍讫。$FD07 另员已注。体逐字节合。b248 勘/b249 补勘。"
};
const ppu_mask_set_10 = {
  name: "ppu_mask_set_10",
  entryPhys: 0x1fcfa,
  spans: [[0x1fcfa, 0x1fd00]],
  doc: "$E8|=$10(LDA/ORA#$10) 后 BNE(恒取)汇入共享尾 $FCE7 写 $2001(出 span)——勘：尾实为 BNE D0 E7，旧注 JMP "
      + "措辞不实。入口=JSR 恰 1 站 $EF96(phys$1EF96，与 $FCD0/$FE62 JSR 同区带)；全库分支零落点、JSR 他站零。"
      + "b249 并勘正 b248 补注：死变体结论仅 $FCF3/$FD00 成立(JSR 全库扫描零字确)，$FCFA 有活调用即本员，已从"
      + "死变体清单划出。span [FCFA,FD00) 6 字节恰 LDA/ORA/BNE。体逐字节合。b249 勘。"
};
const ppu_mask_clr_f8 = {
  name: "ppu_mask_clr_f8",
  entryPhys: 0x1fd00,
  spans: [[0x1fd00, 0x1fd07]],
  doc: "$E8&=$F7 后 JMP $FCE7 写尾（出 span）。 "
      + "全库 JSR 扫描零调用点=死变体(b249 复核字确)。体逐字节合。b254 全符。",
};
const ppu_mask_set_08 = {
  name: "ppu_mask_set_08",
  entryPhys: 0x1fd07,
  spans: [[0x1fd07, 0x1fd0d]],
  doc: "$E8|=$08(LDA/ORA#$08) 后 BNE(恒取)汇入 $FCE7 写 $2001(出 span)；$FD0D LDA $2002 因恒取 BNE 不可达，"
      + "span 界恰止 $1FD0D。入口=JSR 5 站 $F084/$F0C3/$F2D0/$F32F/$F41A(xrefs 恰)。体逐字节合。b247 全符。",
};
// $FD0D：读 $2002 清锁存，$E7/$E6 双写 $2006，$E9 写 $2000。
const ppu_addr_prime = {
  name: "ppu_addr_prime",
  entryPhys: 0x1fd0d,
  spans: [[0x1fd0d, 0x1fd20]],
  doc: "勘：写口实为 $2005×2(LDA $2002 清锁存后 $E7→竖、$E6→横 滚动写)，非 PPU 地址口 $2006；$E9→$2000 控制+RTS "
      + "属实。名 addr_prime 系沿袭误称，doc-only 阶段不改名。入口：全库 JSR/分支零落点，$FD0B BNE(恒取)阻断落穿"
      + "——死变体(族规同 pad_stable_dead，mask_set_08 旧注已预告)。体逐字节合。b254 勘。"
};
// $FD20：显示关断下把 A 高 5 位定址、$05 字节 × $06 页写 $2007 的批量上传，
// 尾段 $FD59 高地址走 $C0 梯补写。
const ppu_bulk_write = {
  name: "ppu_bulk_write",
  entryPhys: 0x1fd20,
  spans: [[0x1fd20, 0x1fd6e]],
  doc: "关显示批量写 $2007：$E9&=$FB（and #$fb 字节确），A 高字节锁 $2006（低=0）定顶页；A<$20 页数="
      + "$06、A≥$20 限 4；($05 值×页数)内环写 $2007；$FD59 高地址变体尾梯（顶+2、低=$C0、$40×256）"
      + "$FD6B LDX $05 返回。入口=JSR 恰 3 站 $D857/$D85C/$D861（皆已证 ppu_bulk3_d851 正文）。b216 全符。",
};
// $FD6E：页4 指针 ($04),y 填 X 段（Y 每页 256 字节，$05 计数）。
const page4_fill_shift = {
  name: "page4_fill_shift",
  entryPhys: 0x1fd6e,
  spans: [[0x1fd6e, 0x1fd86]],
  doc: "A 值降序整页填充：X←X−Y（CLC/SBC）；$05←Y（起始页号，兼 ($04) 间址指针高位——指针=$05:$04）；$04=0；"
      + "每段 LDY#0 起 STA ($04),Y/DEY/BNE 写满 256 字节整页，段末 DEC $05（向低页回卷）/INX/BNE——段数="
      + "256−X′（X 回绕止，$05 只随减从不判），出口 $05=页号−段数——勘：旧注『共 X 字节』『$05 计数（页每 "
      + "256 字节）』皆失准：X 先经 −Y 折算系段数补数，每段恒 256 字节整页。入口=JSR 恰 1 站 $ED42∈已证 "
      + "main_init_ed0d（b229 补记）。b229 勘。",
};
// $FD8B：JSR $FDF0、$FE12 后落穿公共环 $FD91（出 span）：X=1→0 两拍，
// $E2,x←旧 $E0,x；$E0,x←~(旧$E0 AND 旧$E2)（EOR/AND/STA 序列实为逐位 NAND，
// b197 勘旧注"E0 AND NOT E2"公式失实——代入旧值验证即知）。
const oam_shadow_merge = {
  name: "oam_shadow_merge",
  entryPhys: 0x1fd8b,
  spans: [[0x1fd8b, 0x1fda1]],
  doc: "JSR $FDF0/$FE12 入公共环（$FD91 起，出 span）两拍合并：$E2,x←旧 $E0,x、$E0,x←$E0,x&~$E2,x；出环 $FDA1=RTS（旧注\"派发\"误，实为返回）。兄弟入口 $FD86 按 $FDF0 之 Z 落 $FD91 跳过 $FE12。"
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
// 滚动清零）；X=#$2B，($0663&2)!=0 时改 #$23（b190 勘正方向：BEQ 跳过
// 改写=位 0 保持 #$2B）→ $2006←X、#0 复位 VRAM 地址。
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
  doc: "PLA TAY RTS——记录流写梯族共享 Y 恢复尾(前置 $C8F5/$C8F8 已弹回 $19/$1A)。体 3 字节合。b238 全符。",
};

// $CF14：PPU 单字节写+游标推进。$2C→$2006（高）、$2B→$2006（低）、
// $1A→$2007 写一字节；随 $2B:$2C++（16 位带进位）RTS（$1CF30=RTS 字节确）。
// 前驱=已证 attr_col_emit_cee0 之 $1CF12-13 STA $19 尾落穿（b215 字节确，即 $CEF0 段归属）；
// 全 PRG 无静态 JSR/JMP 站。b215 全符。
const ppu_write_bump_cf14 = {
  name: "ppu_write_bump_cf14",
  entryPhys: 0x1cf14,
  spans: [[0x1cf14, 0x1cf31]],
  doc: "$2C/$2B 先后锁存 $2006（高→低）、$1A 写 $2007 一字节；$2B+1、$2C 带进位++，$1CF30 RTS。入口="
      + "已证 attr_col_emit_cee0 之 $1CF13 尾落穿（b215 字节确，无静态 JSR/JMP 站）。b215 全符。",
};

// —— 第三十五批（2026-12-02）：$FF9C 三次 VBlank 等待环 ——
// $FF9C 入口（上游 $FF9A LDX #$02 落穿；无静态 JSR 点）：LDA $2002；BPL $FF9C 自旋等
// VBlank 置位；DEX；BNE $FF9C——共候 2 次（b223 勘计数）；X 耗尽落穿出界 $FFA4（初始化续段）。
const vsync_wait_3_ff9c = {
  name: "vsync_wait_3_ff9c",
  entryPhys: 0x1ff9c,
  spans: [[0x1ff9c, 0x1ffa4]],
  doc: "LDA $2002 BPL 自旋 + DEX BNE：b223 勘——旧注候 3 次高计：上游 $FF9A LDX #$02（a2 02 字节确），两轮后 "
      + "X 归零出环，共候 2 次 VBlank；耗尽落穿 $FFA4（出界派发）。无静态 JSR/JMP 站复确。b223 勘。",
};

// —— 第三十八批（2026-12-02）：$FEAC/$FEB8 显示开关对（保留 A 的 PHA/PLA 形） ——
// $FEAC：PHA; $E9|#$80→$E9; STA $2000; PLA RTS——开显示。JSR 点 9 处
//   （$ADC2/$EED2/$EFA1/$EFB8/$F0E2/$F1FB/$F342/$F42D/$FB2E）。
const ppu_display_on_feac = {
  name: "ppu_display_on_feac",
  entryPhys: 0x1feac,
  spans: [[0x1feac, 0x1feb8]],
  doc: "PHA; $E9|#$80→$E9→$2000; PLA RTS——开启显示（A 原样保留）。JSR 点 9 处(xrefs 恰 9 站)。"
      + "体逐字节合。b243 全符。",
};
// $FEB8：PHA; $E9&#$7F→$E9; STA $2000; PLA RTS——关显示。JSR 点 20+ 处
//   （$9503/$CD29/$E217/$ED0F/$ED28/$ED31/$EE28/$EE7B/$EE9C/$EF2F/$F053/$F079/
//    $F094/$F0B8/$F1A8/$F1CC/$F29D/$F2C1/$F306/$F355 …）。
const ppu_display_off_feb8 = {
  name: "ppu_display_off_feb8",
  entryPhys: 0x1feb8,
  spans: [[0x1feb8, 0x1fec4]],
  doc: "PHA; $E9&#$7F→$E9→$2000; PLA RTS——关闭显示（A 原样保留）。JSR 点 20+ 处(xrefs 实 25 站)。"
      + "体逐字节合。b239 全符。",
};


// —— 第五十八批（2026-12-03）：dock E 窗口 $F3xx-$F6xx 场景/PPU 服务族（上半）——
// $F3B3：成对 VRAM 写。X=A*2，$F3D8,X/$F3D7,X 高低字节→$2006；A=#$80 恒非零
// →beq 不取，$F3C9 读 $F3DB,Y→$2007；$F3D0 支($F3DD,Y)=死支(常量条件)。
// 入口=带内 $F3A7/$F3AF（同批 dual_flag_flip_f39b）。
const vram_pair_write_f3b3 = {
  name: "vram_pair_write_f3b3",
  entryPhys: 0x1f3b3,
  spans: [[0x1f3b3, 0x1f3d7]],
  doc: "X=2X(TXA·ASL·TAX——勘：旧注 X=A*2 源写误)表 $F3D7:$F3D8 对(高字节先写)→$2006×2；LDA $2002 清锁存步补记；"
      + "$F3DB,Y 值→$2007 主路；$F3D0/$F3DD 支 LDA#$80 后 BEQ 恒不取=死支(注记属实)。入口=JSR $F3A7/$F3AF "
      + "(dual_flag_flip_f39b 带内两站)。体逐字节合。b254 勘。"
};
// $F54E：PHA；X=$0434*2；先 LDA $2002 读状态（b223 补）；高 $F569,X 低 $F568,X 地址对→$2006；PLA→$2007。
const vram_slot_write_f54e = {
  name: "vram_slot_write_f54e",
  entryPhys: 0x1f54e,
  spans: [[0x1f54e, 0x1f568]],
  doc: "A 写 VRAM 槽地址（$F568/$F569 表，X=$0434*2）：PHA、LDA $2002 先读状态——b223 勘：旧注漏此笔效应；"
      + "高 $F569,X→$2006、低 $F568,X→$2006、PLA A→$2007 RTS。入口=带内 JSR 恰 4 站 $F4E3/$F4F6"
      + "(∈scroll_dir_service_f49f bit2/bit3 活路)/$F534/$F545(∈scroll_vsync_emit_f51f) 全可达（b222 互证）。"
      + "b223 勘。",
};
// $F56E：同族，X=$0435*2，表 $F59D；$F58C($F5A3 表)支 $F579 beq 常量不可达。
const vram_slot_write2_f56e = {
  name: "vram_slot_write2_f56e",
  entryPhys: 0x1f56e,
  spans: [[0x1f56e, 0x1f59d]],
  doc: "A 写 VRAM 槽地址（$F59D/$F59E 表，X=$0435*2）：PHA、LDA $2002 先读状态——b223 勘：旧注漏此笔效应；"
      + "高字节 $F59E,X→$2006、低字节 $F59D,X→$2006、PLA A→$2007 RTS。$F58C 支（高 $F5A4/低 $F5A3 表）常量"
      + "不可达：$F577 LDA #$80→$F579 BEQ 恒不取（b222 同族抢跳 pattern，旧注已记 ✓）。入口=带内 JSR 恰 5 站 "
      + "$F4B7/$F4CE/$F507/$F53F/$F54A——b223 精化：$F4B7/$F4CE 居 scroll_dir_service_f49f bit0/bit1 死壳内"
      + "（b222 勘），动态可达仅 $F507/$F53F/$F54A 三站。b223 勘。",
};
// $F5BC：$063F=0；Y=2..0 {PHA Y; $FCD0; $FE62 DMA; $C670; $D6D0; 内环等 $063F 负}。
// $F5DC 入口=LDX #1 同尾(带内)；静态点 6 处：带内 $F41D/$F473(经 $F5DC)+$1F087/$1F08F/$1F0C6/$1F2D3/$1F332 未证宿主注记。
const pump_park3_f5bc = {
  name: "pump_park3_f5bc",
  entryPhys: 0x1f5bc,
  spans: [[0x1f5bc, 0x1f5e0]],
  doc: "$063F=#$00；外环 Y=2..0 三次{TYA PHA；JSR $FCD0/$FE62(OAM DMA)/$C670(流)/$D6D0(隐精灵)；内环 "
      + "LDA $063F BPL 自旋等负(NMI 翻负)；PLA TAY DEY BPL 续}；$F5DC 入口=LDX#$01 后 BNE 恒取落 "
      + "$F5BE($063F=#$01 变体)——勘：静态点旧注『6 处』低计且漏 4 站：实 JSR $F5BC 恰 6 站 $EFB5/"
      + "$F087/$F0C6/$F2D3/$F332/$F41D + JSR $F5DC 恰 5 站 $F08F/$F10C/$F2DB/$F35D/$F473 共 11 站；"
      + "$F41D 系直入非经 $F5DC(旧注路径误)。b237 勘。",
};
// $F027：$E8 掩码六变体共用尾 $F02B(sta $e8; rts)。入口分布：$F02E(JSR
// $F1F1 带内 attract + $FB23 未证宿主)、$F041(JSR $8CE4/$8DCF)、$F048(JSR
// $8CE7/$8D24/$EFDE/$F003，后两处属未证 execun 带；实测 $EFDE/$F003→$F048 各 1×、
// $F04C→$F02B→$F02D 2×)；$F027/$F034/$F03B 无调用者=死变体($F03B 另有未证
// 字节对候选 phys$185fa 注记)。
const e8_mask_helpers_f027 = {
  name: "e8_mask_helpers_f027",
  entryPhys: 0x1f027,
  spans: [[0x1f027, 0x1f04e]],
  doc: "$E8(PPU 掩码影子)六变体：#$E7 清/#$18 置/#$EF 清/#$10 置/#$F7 清/#$08 置，共用尾 $F02B "
      + "sta $e8+RTS；$F030/$F03D/$F04A 置变体用 BNE(ORA 非零恒取)代 JMP(恒取注记属实)。"
      + "中段入口 xrefs 恰：$F02E←$F1F1/$FB23、$F041←$8CE4/$8DCF、$F048←$8CE7/$8D24/$EFDE/$F003；"
      + "$F027/$F034/$F03B 静态零调用者=死变体注记。体逐字节合。b245 全符。",
};

// $F638：锁存；$E9&=#$FC→$2000；$2005←0×2。
const scroll_reset_zero_f638 = {
  name: "scroll_reset_zero_f638",
  entryPhys: 0x1f638,
  spans: [[0x1f638, 0x1f64d]],
  doc: "锁存 $2002 读；$E9&=#$FC→$2000；$2005 双 0 滚动归零（ad 02 20/a5 e9/29 fc/85 e9/8d 00 20/a9 00/"
      + "8d 05 20 ×2/60 全字节确）。b221 勘：旧注『带外 4 站点』低计——静态 JSR 恰 9 站：已证 $EB5B"
      + "(∈alt_frame_handler)/$EB89(∈frame_handler_f0) + 带内 $F414(∈scene_init_seq_f3df) + 带外 6 站 "
      + "$F081(∈screen_init_a_f04e)/$F0C0(∈screen_init_b_f093)/$F1EE(∈attract_anim_driver_f1a8)/"
      + "$F2CD(∈screen_init_c_dead_f29d)/$F326(∈attract_stream_init_f2e9)/$FB20(∈attract_text_driver_faaa)。"
      + "b221 勘。",
};
// $F64D：与 $F638 逐字节同形的死复制（全 PRG 字节扫无 JSR/JMP $F64D；五带 0 转移）
// ——历史 mirror 惯例登记（mul8/norm_pair 先例），不可达故永不派发。
const scroll_reset_zero_alt_f64d = {
  name: "scroll_reset_zero_alt_f64d",
  entryPhys: 0x1f64d,
  spans: [[0x1f64d, 0x1f662]],
  doc: "f638 的字节同形死复制：无调用者+五带 0 转移；mirror 登记惯例，永不派发。 "
      + "与 $F638-$F64C 逐字节同形复核合、JSR $F64D 全库零调用复扫合。b254 全符。",
};
// $F662：$E9=#$08→$2000；锁存；$2005 双 0。
const screen_init_boot_f662 = {
  name: "screen_init_boot_f662",
  entryPhys: 0x1f662,
  spans: [[0x1f662, 0x1f675]],
  doc: "LDA $2002(读消锁存)+$E9=#$08→写 $2000+锁存+$2005 双 #$00——boot 屏初始化；RTS@$F674。"
      + "入口=未证宿主 JSR@$EF5B(JSR 62 F6@phys$1EF5B，xrefs 恰 1 站，boot 带实测 1×；旧注『$EF51F 站点 "
      + "$EF5B』措辞归一为 phys$1EF5B)。体逐字节合。b247 全符。",
};
// $F675：清 $00DC-$00E3。
const zp_dc_clear_f675 = {
  name: "zp_dc_clear_f675",
  entryPhys: 0x1f675,
  spans: [[0x1f675, 0x1f680]],
  doc: "X=#$07；A=#$00；STA $00DC,X；DEX BPL 回环——清 $00DC-$00E3 八字节；RTS@$F67F。"
      + "入口=未证宿主 JSR@$ED25(JSR 75 F6@phys$1ED25，恰 1 站)。体逐字节合。b245 全符。",
};
// $F69B：VRAM 字符串画笔。A*2→$F710 指针表→$29:$2A；JSR $E798；Y=0：地址对
// (($29),Y+1/$2006,($29),Y/$2006)；正文逐字节 JSR $F6D5 转换写 $2007；$01 转义
// 跳一字节($F6C4 带内 jmp $F6AC)；$00 终止。入口=带内 $F402/$F314(未证宿主)站点
// + boot $EF53；热 $F6BD 正文环 259/244×。
const vram_string_paint_f69b = {
  name: "vram_string_paint_f69b",
  entryPhys: 0x1f69b,
  spans: [[0x1f69b, 0x1f6d5]],
  doc: "VRAM 字符串画笔：A*2→$F710,X 词表→$29:$2A；JSR 已证 screen_bit2_clear_e798($E798)——勘：头 JSR 已证来源"
      + "漏记；Y=0：每轮地址对写 $2006 前伴 $2002 读（b223 PPU 伴读 pattern 合），地址对 (($29),Y+1/($29),Y) "
      + "写 $2006；正文逐字节 JSR char_tile_convert_f6d5($F6D5) 转 tile 写 $2007；$01 转义 INY+JMP $F6AC（按当前 "
      + "Y 重取地址对）；$00 终止；$F6BD 正文环热。勘：入口 xrefs 恰 6 站 $EF53/$F07E/$F0BD/$F2CA/$F314/$F402"
      + "（旧注『$F402/$F314 未证宿主+$EF53』三站低计）。b231 勘。",
};
// $F6D5：ASCII→CHR：空格→0 '!'→$FA ','→$F7 '.'→$F6 '%'→$4A
//   '0'-'9'→+$BA 'A'-'Z'→+$8F 其余透传。入口=带内 JSR $F6CB。
const char_tile_convert_f6d5 = {
  name: "char_tile_convert_f6d5",
  entryPhys: 0x1f6d5,
  spans: [[0x1f6d5, 0x1f710]],
  doc: "ASCII→tile：$20→#$00 $21→#$FA $2C→#$F7 $2E→#$F6 $25→#$4A；$30≤A<$3A→+$BA；$41≤A<$5B→+$8F；其余透传"
      + "（BCC/BCS 界恰不含 $3A/$5B）。八支逐字节合。入口=带内 JSR 恰 1 站 $F6CB∈已证 vram_string_paint_f69b"
      + "（b229 具名）。b229 全符。",
};

// $EF08：$E8 精灵位开关双变体（死）：$EF08 ORA#$01 / $EF0F AND#$FE 共用尾
// $EF13 STA $E8+STA $2001+RTS（直写 $2001，与 e8_mask_helpers_f027 只写影子
// 相异）。全 PRG 无 JSR/JMP 调用点+五带全表 0 转移=死变体登记；销块 $EF13(3 指令)账。
const e8_spr_bit_pair_ef08 = {
  name: "e8_spr_bit_pair_ef08",
  entryPhys: 0x1ef08,
  spans: [[0x1ef08, 0x1ef19]],
  doc: "$EF08 ORA#$01/$EF0F AND#$FE 双变体共用尾 $EF13 STA $E8+STA $2001+RTS。全 PRG 无调用点+五带 0 转移=死变体，永不派发。",
};


// —— 第六十二批（2026-12-03）：$D7F7/$D803/$D851/$D865/$D875 清屏/序列组 ——
// $D7F7：ZP 清零环 X=0..$DC sta $00,X。全 PRG 无调用点+五带 0 转移=死变体登记。
const zp_clear_dd_dead_d7f7 = {
  name: "zp_clear_dd_dead_d7f7",
  entryPhys: 0x1d7f7,
  spans: [[0x1d7f7, 0x1d803]],
  doc: "X=0..#$DC 清 $00-$DC+RTS。全 PRG 无调用点+五带 0 转移=死变体，永不派发。",
};
// $D803：RAM 清屏环 $0300→终止址自指：$29:$2A 自增清零，终止比较对象 $d826/$d827
// 即兄弟例程首指令 opcode 字节 86 04 ⇒ 上界 $0485——地址常数与代码字节复用(同例
// $FCE1 族手法)。全 PRG 无调用点+五带 0 转移=死变体登记。
const ram_clear_0300_dead_d803 = {
  name: "ram_clear_0300_dead_d803",
  entryPhys: 0x1d803,
  spans: [[0x1d803, 0x1d826]],
  doc: "$29:$2A=#$0300 起 sta ($29)自增清零，终止比较 $d826/$d827=兄弟首指令字节 86 04⇒上界 $0485；地址/代码复用注记。无调用点+五带 0 转移=死变体。",
};
// $D851：三段 PPU 批量写：A=#$20/#$24/#$28 X=Y=0 各 jsr $FD20(已证 ppu_bulk_write)。
// 入口=带内 jsr $D878(screen_clear_seq_d875 span 内，实测 2-5×)。
const ppu_bulk3_d851 = {
  name: "ppu_bulk3_d851",
  entryPhys: 0x1d851,
  spans: [[0x1d851, 0x1d865]],
  doc: "A=#$20/#$24/#$28(X=Y=0)三段 jsr $FD20 批量写。入口=带内 jsr@$D878(实测 2-5×)。",
};
// $D865：$E8 bit1 置位变体(死)：ora#$02 后 bne 恒取⇒$D86B-$D86D 清位支死；
// sta $e8+sta $2001+RTS。全 PRG 无调用点+五带 0 转移=死变体登记。
const e8_2bit_set_dead_d865 = {
  name: "e8_2bit_set_dead_d865",
  entryPhys: 0x1d865,
  spans: [[0x1d865, 0x1d875]],
  doc: "$E8|=#$02 后 bne 恒取($D86B 清位支死)+sta $e8+sta $2001+RTS。无调用点+五带 0 转移=死变体。",
};
// $D875：清屏装载序列：jsr $FCE3(已证)+$D851(本批)+$D83E(已证 hide_all_sprites)+
// $FE62(已证 OAM DMA)+RTS。入口=已证宿主 JSR@$ED2E/$EF3A/$F06B/$F0AC/$F1B7/$F268/
// $F309/$F3F0(五带 1× 各实测)+未证宿主 @$1950a(bank6)/@$FB7B 注记。
const screen_clear_seq_d875 = {
  name: "screen_clear_seq_d875",
  entryPhys: 0x1d875,
  spans: [[0x1d875, 0x1d881]],
  doc: "$FCE3+$D851 三段批量写+$D83E 隐藏全部精灵+$FE62 OAM DMA+RTS。入口=已证宿主 JSR@$ED2E/$EF3A/$F06B/$F0AC/$F1B7/$F268/$F309/$F3F0(实测)+未证 @$1950a/@$FB7B。",
};

// —— 第六十三批（2026-12-03）：$E798 屏幕 bit2 关断 ——
// $E798：$E9 影子 &= #$FB 后写 $2000(关 sprite/bg bit2)并回存。入口=已证宿主 JSR@
// $E21A(ppu_palette_fill_e214 span 内)+JSR $F6A7(vram_string_paint_f69b span 内)，
// 静态站点证据；五带 0 转移(调色板/串画路径 attract 未触达)。
const screen_bit2_clear_e798 = {
  name: "screen_bit2_clear_e798",
  entryPhys: 0x1e798,
  spans: [[0x1e798, 0x1e7a2]],
  doc: "$E9&=#$FB→$2000→$E9 回存。入口=已证宿主 JSR@$E21A/$F6A7 双静态站点(0 转移)。",
};

// —— 第六十四批（2026-12-03）：$FCE3 $E8 bit5/bit3 关断 ——
// $FCE3：$E8 &= #$E7 后落穿 $FCE7 已证族写尾(sta $e8/sta $2001/rts)。$FCF7/$FD04
// (已证 $FCF3/$FD00 变体) JMP 入中段 $FCE7。入口=JSR×4：$19507(bank6 log$9507 未证
// 宿主注记)+已证 $D875(b62 screen_clear_seq)+已证 $EE84(attract_screen_init)+
// 已证 $EF87(attract_park_loop)；tape_script 窗口实测 (1d875@)→×4、(1ef87@)→×1。
const e8_bit20_clear_fce3 = {
  name: "e8_bit20_clear_fce3",
  entryPhys: 0x1fce3,
  spans: [[0x1fce3, 0x1fced]],
  doc: "$E8 &= #$E7 落穿 $FCE7 写 $2001 尾。入口=已证 $D875/$EE84/$EF87 JSR+$19507 未证宿主注记；实测 4×/1×。",
};

// —— 第九十二批（2026-12-04）：$D881 RTS 落点 + $FCE1 park 自旋尾 ——
const rts_land_d881 = {
  name: "rts_land_d881",
  entryPhys: 0x1d881,
  spans: [[0x1d881, 0x1d882]],
  doc: "已证 screen_clear_seq_d875 尾 JSR $FE62(已证 oam_dma_trigger_fe62) 的 "
      + "RTS 返址落点(predprobe long $FE62→$D881 5 次)。单条 RTS。",
};
const park_spin_tail_fce1 = {
  name: "park_spin_tail_fce1",
  entryPhys: 0x1fce1,
  spans: [[0x1fce1, 0x1fce3]],
  doc: "已证 ppu_park_spin($FCD0 写 $2000|=$80) 尾自旋 BNE 自身：等 $E9 bit7 中断"
      + "(NMI)响应后由中断路径改写栈上返址、RTI 落已证 e8_bit20_clear_fce3。"
      + "predprobe long：$FCD0→$FCE1 83 次、自环 689656 次/3000 帧、$FCE1→$FCE3 "
      + "(pred $1D875/$1EF87/$1EE84) 7 次。本批销 ppu_park_spin doc 的"
      + "\"禁区在 span 外让位\"注记。",
};

module.exports = makeDomain("ppu", [ppu_stream_update, ppu_park_spin,
  ppu_mask_set_18, ppu_mask_set_10, ppu_mask_clr_f8, ppu_mask_set_08,
  ppu_addr_prime, ppu_bulk_write, page4_fill_shift, oam_shadow_merge,
  oam_dma_trigger_fe62, ppu_mode_toggle_f5e0,
  restore_tail_c8fb, ppu_write_bump_cf14, vsync_wait_3_ff9c,
  ppu_display_on_feac, ppu_display_off_feb8,
  vram_pair_write_f3b3, vram_slot_write_f54e, vram_slot_write2_f56e, pump_park3_f5bc,
  scroll_reset_zero_f638, scroll_reset_zero_alt_f64d, screen_init_boot_f662, zp_dc_clear_f675,


  vram_string_paint_f69b, char_tile_convert_f6d5, e8_mask_helpers_f027,
  e8_spr_bit_pair_ef08,
  zp_clear_dd_dead_d7f7, ram_clear_0300_dead_d803, ppu_bulk3_d851,
  e8_2bit_set_dead_d865, screen_clear_seq_d875, screen_bit2_clear_e798, e8_bit20_clear_fce3,
  rts_land_d881, park_spin_tail_fce1],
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
    0x1f3b3: makeShell(()=>P.gen[0x1f3b3], 0x1f3b3, vram_pair_write_f3b3.spans, "__idio_f3b3"),
    0x1f54e: makeShell(()=>P.gen[0x1f54e], 0x1f54e, vram_slot_write_f54e.spans, "__idio_f54e"),
    0x1f56e: makeShell(()=>P.gen[0x1f56e], 0x1f56e, vram_slot_write2_f56e.spans, "__idio_f56e"),
    0x1f5bc: makeShell(()=>P.gen[0x1f5bc], 0x1f5bc, pump_park3_f5bc.spans, "__idio_f5bc"),
    0x1f638: makeShell(()=>P.gen[0x1f638], 0x1f638, scroll_reset_zero_f638.spans, "__idio_f638"),
    0x1f64d: makeShell(()=>P.gen[0x1f64d], 0x1f64d, scroll_reset_zero_alt_f64d.spans, "__idio_f64d"),
    0x1f662: makeShell(()=>P.gen[0x1f662], 0x1f662, screen_init_boot_f662.spans, "__idio_f662"),
    0x1f675: makeShell(()=>P.gen[0x1f675], 0x1f675, zp_dc_clear_f675.spans, "__idio_f675"),
    0x1f69b: makeShell(()=>P.gen[0x1f69b], 0x1f69b, vram_string_paint_f69b.spans, "__idio_f69b"),
    0x1f6d5: makeShell(()=>P.gen[0x1f6d5], 0x1f6d5, char_tile_convert_f6d5.spans, "__idio_f6d5"),
    0x1f027: makeShell(()=>P.gen[0x1f027], 0x1f027, e8_mask_helpers_f027.spans, "__idio_f027"),
    0x1ef08: makeShell(()=>P.gen[0x1ef08], 0x1ef08, e8_spr_bit_pair_ef08.spans, "__idio_ef08"),
    0x1d7f7: makeShell(()=>P.gen[0x1d7f7], 0x1d7f7, zp_clear_dd_dead_d7f7.spans, "__idio_d7f7"),
    0x1d803: makeShell(()=>P.gen[0x1d803], 0x1d803, ram_clear_0300_dead_d803.spans, "__idio_d803"),
    0x1d851: makeShell(()=>P.gen[0x1d851], 0x1d851, ppu_bulk3_d851.spans, "__idio_d851"),
    0x1d865: makeShell(()=>P.gen[0x1d865], 0x1d865, e8_2bit_set_dead_d865.spans, "__idio_d865"),
    0x1d875: makeShell(()=>P.gen[0x1d875], 0x1d875, screen_clear_seq_d875.spans, "__idio_d875"),
    0x1e798: makeShell(()=>P.gen[0x1e798], 0x1e798, screen_bit2_clear_e798.spans, "__idio_e798"),
    0x1fce3: makeShell(()=>P.gen[0x1fce3], 0x1fce3, e8_bit20_clear_fce3.spans, "__idio_fce3"),
    0x1d881: makeShell(()=>P.gen[0x1d881], 0x1d881, rts_land_d881.spans, "__idio_d881"),
    0x1fce1: makeShell(()=>P.gen[0x1fce1], 0x1fce1, park_spin_tail_fce1.spans, "__idio_fce1"),
  });
const P=module.exports;
