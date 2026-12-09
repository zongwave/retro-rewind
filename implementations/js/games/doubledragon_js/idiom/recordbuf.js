"use strict";
/* idiom 域模块（G2 地道层）— recordbuf：$04B1 记录缓冲写手与空间检查
 * （bank7，phys$1e214-$1e2fa）。$05BC=写入游标、$05BB=缓冲末界；两段写手
 * （关卡图块 $048F/$0491 脏标记 + $E2FA 表、图组 $0490/$0492 + $E360 表）
 * 共用的早退尾 $E2E5 独立登记为 record_abort_rts_e2e5；$E2FA/$E360 为向量
 * 表数据不属任何例程。$E214 之前是数据（无指令标签），故为干净入口。 */
const {makeShell, makeDomain}=require("./shell.js");

// $E214：调色板清零——JSR $FCD0/$FEB8/$E798 后读 $2002 锁存，写 $2006=#$3F、
// #$00 复位 VRAM 地址，Y 循环把 #$0F 写 $2007 共 #$20 次，再复位地址 RTS。
const ppu_palette_fill_e214 = {
  name: "ppu_palette_fill_e214",
  entryPhys: 0x1e214,
  spans: [[0x1e214, 0x1e247]],
  doc: "JSR $FCD0/$FEB8/已证 screen_bit2_clear_e798($E798)；LDA $2002 锁存读；$2006←#$3F、#$00 地址复位；"
      + "Y 环 #$0F 写 $2007 共 #$20 次(调色板清零)；尾 LDA#$3F/STA $2006、LDA#$00/STA $2006×3——勘："
      + "旧注『再复位地址』低记，尾实四写(重复 #0 写 ×3 quirk 照录)。体逐字节合。b237 勘。",
};

// $E247：关卡图块记录写手。$048F==$0491（未脏）→ BEQ 直跳 $E296 图组写手（b214 勘：旧注
// 『落穿』实为分支跳转）；否则 A=#$20 JSR 已证 $E2E6 查空间，C=1（不足）→JMP
// record_abort_rts_e2e5 早退；置 $0491=$048F，$E2FA[$048F×2] 对取→$29:$2A，X=$05BC 写头
// #$3F/#$00/#$00/#$10 后拷 ($29) 16 字节，尾 STX $05BC@phys$1E295 再落穿 $E296 续写图组。
// 入口=JSR 恰 4 站（b214 补）：$ADF9/$AE22（hud_attract_stream_player_adc0）、$EDD6
// （main_frame_loop_ed88）、$F5A9（record_pump_8x_f5a9）。
const record_write_stage_e247 = {
  name: "record_write_stage_e247",
  entryPhys: 0x1e247,
  spans: [[0x1e247, 0x1e296]],
  doc: "$048F/$0491 脏检查（相等→BEQ 直跳 $E296，非落穿）+ JSR 已证 $E2E6 空间检查（C=1→ "
      + "record_abort_rts_e2e5）+ $E2FA[$048F×2]→$29:$2A → $04B1 写头(3F 00 00 10)+拷 16 字节，"
      + "STX $05BC 后落穿图组写手 $E296。入口=JSR 恰 4 站 $ADF9/$AE22/$EDD6/$F5A9（b214 字节确）。",
};

// $E296：图组记录写手（同族）：$0490==$0492 干净→跳 $E2E5；LDA #$20+JSR 已证 $E2E6 空间检查
// C=1→JMP record_abort_rts_e2e5 早退；$0492←$0490、$E360[$0490×2] 对取→$29:$2A、$04B1,$05BC 写头
// #$3F/#$10/#$00/#$10+拷 16 字节、尾 STX $05BC。双入口（b213 亲验）：$E24D BEQ（record_write_stage_
// e247 之 $048f==$0491 路）+ 该员 STX $05BC@phys$1E295 尾落穿；JSR/JMP 全 PRG 0 站。
const record_write_tileset_e296 = {
  name: "record_write_tileset_e296",
  entryPhys: 0x1e296,
  spans: [[0x1e296, 0x1e2e5]],
  doc: "$0490/$0492 脏检查 + JSR 已证 $E2E6 空间检查（C=1→record_abort_rts_e2e5）+ $E360[$0490×2]→"
      + "$29:$2A → $04B1 写头(3F 10 00 10)+16 字节，STX $05BC。入口=record_write_stage_e247 之 BEQ@ "
      + "$E24D + $E295 尾落穿（b213 亲验，JSR/JMP 0 站）。b213 全符。",
};

// $E2E5：两段写手共用的早退尾——空间不足时 JMP 到这里直接 RTS 回原调用者。
const record_abort_rts_e2e5 = {
  name: "record_abort_rts_e2e5",
  entryPhys: 0x1e2e5,
  spans: [[0x1e2e5, 0x1e2e6]],
  doc: "写手共用早退尾：$1E2E5=RTS 字节确。入口=JMP 恰 2 站 $E256（已证 record_write_stage_e247，b214）"
      + "/$E2A5（已证 record_write_tileset_e296，b213）——两段写手共用字节实；无 JSR 站，回原调用者。b216 全符。",
};

// $E2E6：记录缓冲空间检查。A→$19 为请求字节数；空间=$05BB-$05BC：
// 空间为 0 → C=0 RTS（ROM 怪癖：视作够用）；空间 <$19（借位）→ C=1 RTS；
// 否则 C=0 RTS。每帧被调用约 2.4 万次（本域最热）。
const record_space_check_e2e6 = {
  name: "record_space_check_e2e6",
  entryPhys: 0x1e2e6,
  spans: [[0x1e2e6, 0x1e2fa]],
  doc: "A=请求数存 $19；$05BB-$05BC 为余量：余量=0 → C=0；余量<A → C=1；否则 C=0。",
};

// $C000：bank7 $C000 代码页跳转表首项——JMP $E2E6 尾调用记录缓冲空间检查
// （JSR 返回地址原样穿透）。$C003 起为同表其余跳板（双带冷，不随本批）。
const record_space_trampoline_c000 = {
  name: "record_space_trampoline_c000",
  entryPhys: 0x1c000,
  spans: [[0x1c000, 0x1c003]],
  doc: "JMP $E2E6——$C000 跳转表项，尾调用空间检查（两万帧约 5.6 万次）。",
};


// —— 第五十七批（2026-12-03）：dock C 窗口 $C020 滚动记录初始化主环 ——
// $C020：boot/滚动记录初始化主环（入口=已证宿主 JSR $C020@phys$1ee8a；宿主
// log$EE73-EE93 属 execun 未证 boot 一次性路径，注记项）。$05BB/$05BC 游标清零
// + $0644-$0653 四组×Y 清零；$0480-$0483/$0643/$065D/$065E/$037A 同值装载；
// $BFFF 与 $00D0-$00D3 视口五连压栈，$00D0 &=#$F8 后拷 $29-$2C，JSR 已证 $C8AD
// 取脚本记录 ($29),Y 五项→$049C-$049F+尾项，JSR 已证 $FEC4；双记录零查
// →JSR $CD20+JMP $C11A 还原尾；否则关显示 $2001，$00D8-$00DB 视口推进 +
// JSR 已证 $C14E frame_service 主循环；$C0F2/$C109 两处 JSR 已证 $C670
// ([0x1c670,0x1c7e5))；尾 $C114 LDA #$18 ORA $E8，5×PLA 还原 $00D0-$00D3，
// JSR 已证 $FF2D far 返回。
const boot_scroll_init_c020 = {
  name: "boot_scroll_init_c020",
  entryPhys: 0x1c020,
  spans: [[0x1c020, 0x1c14e]],
  doc: "滚动记录初始化主环：$05BB/$05BC 清零＋$0644-$0653 四组×Y(Y=4..0) 清零；$0480-$0483/$0643/$065D/$065E/$037A "
      + "八地址同值(#$00)装载——b225 勘：旧注『六地址』低计；$BFFF 与 $00D0-$00D3 视口五连压栈（$00D0 压前先 "
      + "&=#$F8），$00D0-$00D3→$29-$2C，JSR 已证 $C8AD，($29),5..8→$049C-$049F 四项，JSR 已证 $FEC4；"
      + "($29),2|($29),3 零查→LDA $13 JSR $CD20＋JMP $C11A 还原尾；否则 $2001=#$00 关显示、$00D0/$00D1+1/"
      + "$00D2/$00D3→$00D8-$00DB、环{压 $29/$2A；JSR 已证 $C14E；$00D0:1 16 位减一再；JSR 已证 $C670@$C0F2；"
      + "PLA×2；$2A/$29 vs $00D1/$00D0 BNE 环}出环→JSR $C670@$C109；LDA $05BB CMP $05BB BNE@$C112 自比较死支"
      + "（b225 新证恒不取，$C109 JSR 仅一次）；尾 $C114 #$18|$E8→$E8；$C11A：$3A^#$FF→$05B2、5×PLA 还原 "
      + "$00D3-$00D0（第 5 PLA→A 即原 $BFFF 作 $FF2D 参，far 记法留观察）、JSR 已证 $FF2D、$00D0-$00D3→"
      + "$00D8-$00DB 复拷 RTS。入口=JSR 恰 2 站 $EE8A@phys$1ee8a∈attract_screen_init_ee28（旧注『宿主未证注记项』"
      + "闭合）＋$951C@phys$1951c∈stage_init_chain_94fe（b225 补，bank6）。b225 勘。",
};

// —— 第五十八批（2026-12-03）：E 窗口 $F480/$F5A9/$F680 记录缓冲泵族 ——
// $F480：$05B1=0；A 填 $05BD-$05FC 64B；{JSR $FCD0 停泊+$C670 流+$C596} 循环
// 直到 $05BB==$05BC（记录缓冲抽干）。入口=带内 $F411(同批 scene_init) +
// 未证宿主 $F323 站点。
const recordbuf_drain_f480 = {
  name: "recordbuf_drain_f480",
  entryPhys: 0x1f480,
  spans: [[0x1f480, 0x1f49f]],
  doc: "$05B1=0 + A 填 $05BD,X×$40(X 降序 63→0)；{FCD0+C670+C596} 等 $05BB==$05BC 抽干(BNE@$F48D 回边)。"
      + "入口=带内 $F411+未证宿主 $F323(xrefs 恰 2 站)。体逐字节合(尾 RTS@$F49E)。b239 全符。",
};
// $F5A9：JSR 已证 $E247（经 $E296/$E2E5 返 $F5AC，$E2E5 落点边已实测）；
// 8×{PHA X; JSR $FCD0; JSR $C670; PLA TAX; DEX} 泵。入口=未证宿主 JSR@$EF45
// (boot 带实测 1×)。
const record_pump_8x_f5a9 = {
  name: "record_pump_8x_f5a9",
  entryPhys: 0x1f5a9,
  spans: [[0x1f5a9, 0x1f5bc]],
  doc: "JSR $E247 图块写手 + 8×{TXA PHA;JSR $FCD0 停泊;JSR $C670 流;PLA TAX;DEX;BPL}泵+RTS@$F5BB。"
      + "入口=未证宿主 JSR@$EF45 唯站(boot 1×)；$F5AC=已证 $E2E5 返点。体逐字节合。b241 全符。",
};
// $F680：$049C-$049F 四字节头预置 #$30-#$33；A=#$80 恒非零→$F686 X=#$24 变体
// 死支；JSR 已证 $FEC4 提交。入口=未证宿主 JSR@$EF1F(boot 1×) + 带内 $F3F6 +
// dispatcher 站点 $F0B2/$F2BB/$F30F 未证注记。
const record_hdr_preset_f680 = {
  name: "record_hdr_preset_f680",
  entryPhys: 0x1f680,
  spans: [[0x1f680, 0x1f69b]],
  doc: "X=#$30；LDA#$80 BNE@$F684 恒取→$F686 X=#$24 变体死支(恒真注记属实)；$049C-$049F=#$30/31/32/33 "
      + "(INX×3 递增写)；JSR $FEC4 提交。入口=boot $EF1F 1×+带内 $F3F6+dispatcher $F0B2/$F2BB/$F30F"
      + "(xrefs 恰 5 站)。体逐字节合。b243 全符。",
};


// —— 第一百三十批（2026-12-12）：code island 收编 b13 发射器 + $C003 跳表项 ——
// $C003：bank14 $C000 跳表剩余项（同胞全证：$C000=record_space_trampoline_c000 热/
//   $C006=far_jump_bank5_c006/$C00C=far_thunk_c00c）。目标 $D652=math.div8_x_by_y_d652。
//   38-bin hist=0——动态 far-call 选择器从未选过本槽。
const far_trampoline_c003 = {
  name: "far_trampoline_c003",
  entryPhys: 0x1c003,
  spans: [[0x1c003, 0x1c006]],
  doc: "JMP $D652——$C000 跳表项(同胞全证，本项冷，动态槽入口 0 转移)。",
};
// $B165：6 字节记录发射器（attract 记录门内 JSR 站）。
const record_emit_6b_b165 = {
  name: "record_emit_6b_b165",
  entryPhys: 0x1b165,
  spans: [[0x1b165, 0x1b1a5]],
  doc: "Y=0/2($0649 经 $6A ROR A 位选)；{A=#$20 JSR 已证 $E2E6 空间查→bcs 原地重等}；"
     + "→$04B1,X 写 6B 记录 #$21,#$71,#$04,#$02,($b1a5..$b1a6),Y，stx $05BC，RTS。"
     + "入口=attract_record_gate_b127 span 内 JSR $B165@ph$1b147(冷支 0 转移)。",
};

module.exports = makeDomain("recordbuf",
  [ppu_palette_fill_e214, record_write_stage_e247, record_write_tileset_e296,
   record_abort_rts_e2e5, record_space_check_e2e6,
   record_space_trampoline_c000, boot_scroll_init_c020,
   recordbuf_drain_f480, record_pump_8x_f5a9, record_hdr_preset_f680,
   far_trampoline_c003, record_emit_6b_b165],
  {
    0x1e214: makeShell(()=>R.gen[0x1e214], 0x1e214, ppu_palette_fill_e214.spans, "__idio_e214"),
    0x1e247: makeShell(()=>R.gen[0x1e247], 0x1e247, record_write_stage_e247.spans, "__idio_e247"),
    0x1e296: makeShell(()=>R.gen[0x1e296], 0x1e296, record_write_tileset_e296.spans, "__idio_e296"),
    0x1e2e5: makeShell(()=>R.gen[0x1e2e5], 0x1e2e5, record_abort_rts_e2e5.spans, "__idio_e2e5"),
    0x1e2e6: makeShell(()=>R.gen[0x1e2e6], 0x1e2e6, record_space_check_e2e6.spans, "__idio_e2e6"),
    0x1c000: makeShell(()=>R.gen[0x1c000], 0x1c000, record_space_trampoline_c000.spans, "__idio_c000"),
    0x1c020: makeShell(()=>R.gen[0x1c020], 0x1c020, boot_scroll_init_c020.spans, "__idio_c020"),
    0x1f480: makeShell(()=>R.gen[0x1f480], 0x1f480, recordbuf_drain_f480.spans, "__idio_f480"),
    0x1f5a9: makeShell(()=>R.gen[0x1f5a9], 0x1f5a9, record_pump_8x_f5a9.spans, "__idio_f5a9"),
    0x1f680: makeShell(()=>R.gen[0x1f680], 0x1f680, record_hdr_preset_f680.spans, "__idio_f680"),
    0x1c003: makeShell(()=>R.gen[0x1c003], 0x1c003, far_trampoline_c003.spans, "__idio_c003"),
    0x1b165: makeShell(()=>R.gen[0x1b165], 0x1b165, record_emit_6b_b165.spans, "__idio_b165"),
  });
const R=module.exports;
