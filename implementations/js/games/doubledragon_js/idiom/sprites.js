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
//     C=0（在视口外）→ 记录指针 $04A7 -= 4（减到 0 则 BEQ 出 span），随后
//     仍落公共尾；C=1 直落公共尾：$0C+=2、$0B++、$1C--，BNE 回环——两路共用
//     游标推进尾（b191 勘正旧注"C=0 回退重取"暗示的原地重试语义）。
// span 含 $EA6E 的 BCS 目标与回跳目标 $EA4D；$EA78 起的收尾不在本例程。
const stage_sprite_records = {
  name: "stage_sprite_records",
  entryPhys: 0x1ea4d,
  spans: [[0x1ea4d, 0x1ea78]],
  doc: "精灵记录流→OAM 影子 $0201/$0202,x：属性 EOR $1B，视口差 C=0 则记录指针回退 4 重试，$1C 计数外环。",
};

// —— OAM 页循环换位重排（$D0B7，前奏 $D0A2 门 $F1==1、压 $19/$1A、
//    $19=0/$1A=$FF、$D0B5 LDX #$06 落穿进入；b177 反汇编+运行时序列实锤）——
// 1) 扫描槽 x=0..6：$3C,x 负=占用；$4A,x bit5 置位者剔除（旧注未记此过滤，
//    语义未证）；幸存槽计 Y 并对 $92,x 维护 $19=max/$1A=min。
//    Y<3、或 $19−$1A 为负、或极差≥$0A → $D132 收尾。
// 2) 换位主环：$19=#$20（32 轮）。每轮恰 4 对交换后轮尾——(X,Y)=(4r,252+13r)
//    起，交换 $0200+X 与 $0200+Y（mod 256）4 次（X、Y 同升），随后 TYA−7 续轮。
//    运行时实锤：b1:tail=1.00（tape_play1 全带 27309 次通过调用逐次皆 4 对/轮，
//    序列 b1..b4,tail,bne ×32）⇒ 勘正旧注"3 连交换展开/轮末 Y−7"式描述的
//    "每轮 32 对"暗示——静态线性拼接的续块并未按每轮 64 对执行。
// 3) 合成净位移（mod 256）：单轮 +186B，32 轮全跑 = +128B = OAM 页(64 槽记录)
//    轮转 2 槽，4 次调用一周期。旧名 mirror_sort 与"对半交换"均名不符实，
//    意图（把某槽实体移到视觉前景/优先级轮换？）未证（Preserve Uncertainty）。
// 4) 收尾 $D132：弹栈恢复 $19/$1A 后 RTS。
// 入口 fetch 24.6M（95-bin），通过调用约 270 万次×32 轮×4 对=最热重排体。
const mirror_sort_oam_y = {
  name: "mirror_sort_oam_y",
  entryPhys: 0x1d0b7,
  spans: [[0x1d0b7, 0x1d139]],
  doc: "活跃槽≥3(剔 $4A,x bit5)且 $92 极差<$0A 时：32 轮×4 对交换把 $0200 页循环轮转 128B(=2 槽记录)，恢复现场 RTS。b177 实锤 4 对/轮。",
};

// $C5E7：OAM 扫描环 32 位回绕尾（E 标签中段入口）：INX INY；Y&$1F≠0 →
// 出 span $C5DB 续环；整圈则 $05B1←Y、$05BC←X 记录后 JMP 已证 $C596。
const oam_scan_wrap_c5e7 = {
  name: "oam_scan_wrap_c5e7",
  entryPhys: 0x1c5e7,
  spans: [[0x1c5e7, 0x1c5f5]],
  doc: "INX INY；Y&$1F≠0→$C5DB（出 span）；否则记 $05B1/$05BC JMP $C596。",
};


// —— 第六十二批（2026-12-03）：bank7 $D6D0-$D880 精灵流服务/清屏带 ——
// $D6D0：精灵流时钟服务。$063F 负→RTS；jsr $E2E6(A=#$38 请求，未证带透明)BCS→RTS；
// $063F bit0 置→$D714 递减支：$0640 负→#$30；($0640&$0F)==0→jsr $D741 重载；
// $0640−8(SEC/SBC) BCS→RTS，下溢→$0640=#$FF+$063F|=#$80(流尽)RTS。
// 递增支：$0640 负→0；($0640&$0F)==0→jsr $D741；$0640+8 CLC/ADC；CMP #$4F BCC→RTS，
// 越界→$0640=#$FF|$063F|=#$80。入口=已证宿主 JSR@$EDA2(main_frame_loop，热 859-4558×/带)、
// @$EFC9/@$F014(attract_park_loop)、@$F5CE(pump_park3_f5bc)、@$EC26(nmi_handler)
// +未证宿主 @$FB85(实测 34-153×)；中段 $D714=带内 bne(实测 35-84×)。
const sprite_stream_service_d6d0 = {
  name: "sprite_stream_service_d6d0",
  entryPhys: 0x1d6d0,
  spans: [[0x1d6d0, 0x1d741]],
  doc: "精灵流时钟：$063F 负/请求 BCS→RTS；bit0 选向 ±8 推进 $0640，每 #$10 对齐 jsr $D741 重载序列，越界($4F/下溢)置 $0640=#$FF+$063F|=#$80 流尽。入口=已证宿主 @$EDA2(热数千×)/@$EFC9/@$F014/@$F5CE/@$EC26+未证 @$FB85(实测)。",
};
// $D741：精灵序列重载。$0491=$048F；X=$048F*2 取 $E2FA,X 指针对→$29:$2A(序列正文)；
// 头 4 字节 $04B1,X={#$3F,0,0,#$10}；16 项环：$0640==0→A=#$0F 直写；否则 A=($29),Y
// 与 $0640 比较，A<$0640 直写，否则 A=(A&#$0F)|($0640-#$10 借位口径)写 $04B1,X；
// X+=1/Y+=1 至 16；$05BC=X。$063F bit2 置→RTS；否则第二组：$0492=$0490、X=$0490*2
// 取 $E360,X→$29:$2A，头 {#$3F,#$10,0,#$10}，16 项环同构，stx $05bc；RTS。
// 入口=带内 jsr $D6F4/$D725(sprite_stream_service，实测 20-60×)。
const sprite_seq_reload_d741 = {
  name: "sprite_seq_reload_d741",
  entryPhys: 0x1d741,
  spans: [[0x1d741, 0x1d7f7]],
  doc: "双组 16 项精灵序列→$04B1 记录区：表 $E2FA/$E360 按 $048F/$0490 索引取正文指针，头 4 字节+逐项与 $0640 门限改写($0640==0 走 #$0F 直写支)，$05BC 尾指针推进；$063F bit2 只载首组。入口=带内 jsr×2(实测 20-60×)。",
};
// $D826-$D83D：OAM 部分隐藏（hide_all_sprites 的计数版）。$D826 stx $04 为 R4 清屏环
// 终止常数复用字节(见 ram_clear_0300_d803 注记，PC 不执行)；$D828 入口：X=$04A7==0→RTS；
// A=#$F0；$D82F X==4→RTS；$0200,X=A；X−4 回环——自 X=$04A7−1 向下按步长 4 写 $F0 至 X=5。
// 入口=未证宿主 JSR@phys$1950d(bank6 log$950d，五带 0 转移，静态站点证据式)。
const oam_hide_partial_d828 = {
  name: "oam_hide_partial_d828",
  entryPhys: 0x1d828,
  spans: [[0x1d826, 0x1d83e]],
  doc: "OAM 部分隐藏：X=$04A7，X==4 或 0→RTS，$0200,X=#$F0 步长 4 下扫；$D826 stx $04 属 R4 清屏常数复用(PC 不执行)。入口=未证宿主 JSR@phys$1950d(五带 0 转移，静态站点证据式)。",
};

const record_emit_c596 = {
  name: "record_emit_c596",
  entryPhys: 0x1c596,
  spans: [[0x1c596, 0x1c5e7], [0x1c5f7, 0x1c5f8]],
  doc: "记录发射器($05B1 游标→$04B1 记录区 5 字节项流)：$05B1 bmi→RTS；"
      + "LDA #$30 JSR 未证 $E2E6(b62 $1e2xx 族透明注记) BCS→RTS；$29:$2A=#$C023"
      + "(游标≥$40 则改写 hi=#$2B)；$29+=游标&$3F 带进位入 $2A；发射 $04B1,X←"
      + "{lo,hi,#$00,#$20,$05BD,Y 游标字节}，X 递增经已证 oam_scan_wrap_c5e7 span"
      + "(其当年\u201c出 span\u201d的环首 $C5E1 即本 span，勘正其 doc 目标应作 $C5E1——"
      + "bne $1c5ec-13)；Y 扫满 &$1F 回绕后 sty $05B1/stx $05BC，jmp $C596 自回环"
      + "(在已证 span 内)。入口=已证 frame_service_c14e span 内 JSR@phys$1c158 + "
      + "已证 recordbuf_drain_f480 span 内 JSR@phys$1f493——tape_fuzz 实测 1115×/3×，"
      + "已证 stub jmp 70×；long 带 0 命中)。",
};

module.exports = makeDomain("sprites",
  [hide_all_sprites, stage_sprite_records, mirror_sort_oam_y,
   oam_scan_wrap_c5e7,
   sprite_stream_service_d6d0, sprite_seq_reload_d741, oam_hide_partial_d828,
   record_emit_c596],
  {
    0x1d83e: makeShell(()=>S.gen[0x1d83e], 0x1d83e, hide_all_sprites.spans, "__idio_d83e"),
    0x1ea4d: makeShell(()=>S.gen[0x1ea4d], 0x1ea4d, stage_sprite_records.spans, "__idio_ea4d"),
    0x1d0b7: makeShell(()=>S.gen[0x1d0b7], 0x1d0b7, mirror_sort_oam_y.spans, "__idio_d0b7"),
    0x1c5e7: makeShell(()=>S.gen[0x1c5e7], 0x1c5e7, oam_scan_wrap_c5e7.spans, "__idio_c5e7"),
    0x1c596: makeShell(()=>S.gen[0x1c596], 0x1c596, record_emit_c596.spans, "__idio_c596"),
    0x1d6d0: makeShell(()=>S.gen[0x1d6d0], 0x1d6d0, sprite_stream_service_d6d0.spans, "__idio_d6d0"),
    0x1d741: makeShell(()=>S.gen[0x1d741], 0x1d741, sprite_seq_reload_d741.spans, "__idio_d741"),
    0x1d828: makeShell(()=>S.gen[0x1d828], 0x1d828, oam_hide_partial_d828.spans, "__idio_d828"),
  });
const S=module.exports;
