"use strict";
/* idiom 域模块（G2 地道层）— entities：对象/角色坐标计算例程。
 * 由 tools/idiom_gen.js 生成骨架后人工语义化。规则见 shell.js。
 * 验收：tools/routine_equiv.js stage-2（纯解释器 vs 本机整机快照逐位对拍）。
 * 证据：$EA7B 由 $EA59/$EA92 两处 JSR 调用；$EB19 由 $EA7F JSR 调用（gen 标签扫描）。 */
const {makeShell, makeDomain}=require("./shell.js");

// 通用小工具：V 标志置位时对 A 取补码（2's complement），并清 C。
// 观测语义：BIT zp_flag_dir($1B) 的 bit6 作为"方向/翻转"位决定符号处理。
// （子程通常由 object_delta_from_record 内联 JSR 进入，也可独立派发。）
const negate_a_if_flag_set = {
  name: "negate_a_if_flag_set",
  entryPhys: 0x1eb19,
  spans: [[0x1eb19, 0x1eb23]],
  doc: "若 zp_flag_dir($1B) bit6 置位则 a=-a；结束清 C。",
};

// 对象槽位 X 的坐标差计算（$EA7B）。实测命中（编译版 m.frame() 循环）：
//  tape_script 3600 帧 = 外层入口 1,724 次 / 例程内指令 142,288 条；
//  tape_fuzz_long 2 万帧 = 160,294 次 / 13.26M 条 ≈ 已执行指令的 6.5%
//  ——实机玩法热路径，非死代码。
//  1) 从实体记录指针 ($2F/$30)+zp_slot_cnt($0C) 取字节，经 negate_a_if_flag_set 符号修正；
//  2) 加 $0077/$0080 槽位表偏移（负值 -1 页修正）得带符号 16 位；
//  3) 减 4、减视口基准 ($00D0/$00D1)，负/零结果走 $0203,x 存储支路；
//  4) 叠 $0092+$00AD/$009B+$00B6 表 + $13 + 记录[y+1]，减 ($00D2/$00D3)；
//  5) 结果 >=$48 时写补值到 $0200,x 且 C=0，否则 C=1。
// 输入: X=对象槽, $0C/$1A=索引, $2F/$30=记录指针；输出: $0200,x/$0203,x, A/Z/C。
const object_delta_from_record = {
  name: "object_delta_from_record",
  entryPhys: 0x1ea7b,
  spans: [[0x1ea7b, 0x1eb19], [0x1eb19, 0x1eb23]],
  doc: "对象槽X视口坐标差：实体记录字节+槽位表±视口基准→$0200,x/$0203,x，C=越界标志。",
};

// 玩家槽位调度器（$81B9，$81B7 LDX #$07 落穿进入；无 JSR 标签）：
//   第一段 X=7→4：槽指针 $0730,x/$0728,x 非零则 JSR $8205/$85A6（玩家逐项更新）。
//   BIT $07FE：bit6 置位（暂停类标志）→ BVS 直达 $8204 RTS 跳过第二段。
//   第二段自 $0738 游标递减 BPL 回环：JSR $8852/$85A6/$85E8；$073B 定时器
//   累加溢出 → X=3→0 反查 $0730 槽，命中则 JSR $820B（冻结置位）。
//   实测热路径：fuzz_long 2 万帧 ≈79k 次入口段执行。
const player_slot_scheduler = {
  name: "player_slot_scheduler",
  entryPhys: 0x141b9,
  spans: [[0x141b9, 0x14205]],
  doc: "每帧玩家调度：槽 7..4 活跃则逐个 JSR 更新；$07FE bit6 置位提前 RTS；尾段游标反查+溢出冻结。",
};

// 实体记录收集-排序-派发（$E7B4，$E7AE 落穿进入；上游先 JSR $D83E 隐精灵）：
//   1) 收集环 E7B4：按 $0B 扫描槽表 $003C，存活且非 $10 标志的槽号收入 $04,x
//      表（$0D 计数），$0B<7 继续；排空走 JMP $E867（PLA+远返 tail，出 span）。
//   2) 插入排序 E7DE：按实体优先级表 $0092/$009B 键对 $04/$05 表两两比较交换。
//   3) 派发环 E810：槽→$00BF 取 handler 选择，JSR $FF2D（banking 域 far 桥）
//      切 bank 读 $8000 向量→$2B/$2C，非零则装记录指针并 JSR $E86C
//      （JMPI $002B 计算跳转执行 handler）；E863 BCS 回环处理下一实体。
const collect_sort_entities = {
  name: "collect_sort_entities",
  entryPhys: 0x1e7b4,
  spans: [[0x1e7b4, 0x1e867]],
  doc: "存活实体收集→按 $0092/$009B 优先级插入排序→经 $FF2D 远桥读 handler 向量并 JSR $E86C 派发。",
};

// 玩家命令向量派发（$8832，$8828 BMI 命中进入；无 JSR 标签）：
//   STA $07CE,y 写每玩家命令表；X<4 且槽 $0734,x==0（槽空闲）时把 $07F1
//   置为页号（Y 或 Y&$0F）；回读命令字节后 JMP $07F0——RAM 手写 tramp 向量，
//   出 span 由派发续跑；守卫路径（同值去抖 $8831 RTS）不在 span 内。
const player_cmd_dispatch = {
  name: "player_cmd_dispatch",
  entryPhys: 0x14832,
  spans: [[0x14832, 0x14852]],
  doc: "命令写 $07CE,y 表并按槽空闲写 $07F1 页号，JMP $07F0 RAM 向量执行 handler。",
};

// 对象脚本解释器（$877B，$8776 装脚本流指针 $2F/$30←$03AB 后落穿）：
//   记录扫查环：($2F),y 取 opcode——BMI → $87EB 空脚本 epilogue（$19/$1A/$1C
//   置 $FF、opcode&$7F→$1B、CLC RTS）；按 $1E 分派四种条件子程
//   （$889F/$87F9/$8825/$8862，跨 span 经派发），任一 C=1 短路本命令。
//   记录 stride=4，$1F 计数回绕续扫；扫完读尾 3 字节→$19/$1A/$1B，
//   经 $0422 级 $8B21 向量表切下一脚本流基址，取 $1C，SEC RTS（=推进完成）。
const object_script_engine = {
  name: "object_script_engine",
  entryPhys: 0x1077b,
  spans: [[0x1077b, 0x107f9]],
  doc: "对象脚本流解释：opcode 分派 4 条件子程，C=1 短路；stride4 扫查+脚本流基址表切换。",
};

// 近身命中检测（$B276，$B26D 段落穿入；无 JSR 标签）：
//   两段受 $04 门控的距离比较：
//   bit1 段：Δ=($0E:$0F)-($1D:$1E)，$B344 取绝对值；高字节非零或
//     低字节>=$1F 则跳过，否则置 $05 bit1 并把 $19/$1A 槽号写 $03EE/$03E0；
//   bit2 段：Δ=($23:$24)-($08:$09) 与阈值 $25，再比 ($26:$27)-($0B:$0C)
//     与 $28，通过则置 $05 bit2 并镜像记录槽号。
//   收尾：$05&$07==0 → SEC（无命中）否则 CLC，RTS——C=命中标志。
//   span 内嵌辅助子程 $B344（对 $29:$2A 取二补绝对值，RTS）。
const proximity_hit_detect = {
  name: "proximity_hit_detect",
  entryPhys: 0x0b276,
  spans: [[0x0b276, 0x0b35a]],
  doc: "双段门控距离比较（绝对值子程 $B344），命中置 $05 bit1/bit2 并记槽号，C=命中。",
};

// —— 玩家动画帧三连（$821E/$8245/$8263，phys$14xxx bank；互相 JSR 组合）——
// 释放动画并续帧（$821E）：清 $0730,x 动画锁 bit2/bit0；载入移动基址
//   $00/$01←$073C/$0744,x；JSR $8245 推进——C=1 则 JSR $88D0（帧尾处理，出
//   span）后写回 $073C/$0744,x。
const player_anim_release = {
  name: "player_anim_release",
  entryPhys: 0x1421e,
  spans: [[0x1421e, 0x14245]],
  doc: "清动画锁位→JSR $8245 推进帧流，C=1 经 $88D0 收尾并写回 $073C/$0744,x。",
};
// 动画门控推进（$8245）：$0730,x bit1（允许移动）？否则 C=0 返回。
//   压 Y，JSR $8263 取流字节；DEC 帧计时 $078C,x 非零→弹 Y 返回（C 保留）；
//   计时到 → 清 $0730,x bit1、弹 Y、RTS（C=1 交由调用方收尾）。
const player_move_gate = {
  name: "player_move_gate",
  entryPhys: 0x14245,
  spans: [[0x14245, 0x14263]],
  doc: "移动许可位门控+帧计时 $078C,x 递减，到点清许可位并置 C。",
};
// 动画流字节分派（$8263）：($00),y 取流字节：<$40 冷/热路径分派（$8270/$8276
//   系内联小段，出 span 由派发续跑）；>=$C0 → JMP $8317（二级向量表 JMPI，
//   出 span）；其余为帧/指令字节。
const player_stream_fetch = {
  name: "player_stream_fetch",
  entryPhys: 0x14263,
  spans: [[0x14263, 0x1426e]],
  doc: "按 ($00),y 流字节值域三路分派（<$40/$40..$BF/>=$C0→$8317 向量表）。",
};

// —— $B35A-$B4D0 判定/装载族（phys$0b 固定 bank，proximity_hit_detect 同乡）——
// $B35A：Δ = $0092,y - $0092,x（16 位）取绝对值→$29:$2A；C = Δ≥4。
const abs_delta_vs_four = {
  name: "abs_delta_vs_four",
  entryPhys: 0x0b35a,
  spans: [[0x0b35a, 0x0b394]],
  doc: "16 位绝对差 $0092,y-$0092,x→$29:$2A，C=差≥4 阈值判定。",
};
// $B394：对象状态谓词链：$003C,y 符号 → $03F5,y 符号 → $0043,y 值域
// （$27/$28/$2A/$6A/$6D 特殊值）→ $004A,y&$C0 → $00C7,y → $00BF,y==$1E；
// 任一异常→C=0；全通过→C=1。
const object_state_predicate = {
  name: "object_state_predicate",
  entryPhys: 0x0b394,
  spans: [[0x0b394, 0x0b3d8]],
  doc: "六段状态字段谓词链（$003C/$03F5/$0043/$004A/$00C7/$00BF），C=状态可用。",
};
// $B3D8：槽 $1C 清 $04 低标志；$29:$2A←表 $B4D2[$00BF,x*2]，读 ($29),y 对
// →$2B:$2C，对为 0 → JMP $B4D0（SEC 出 span）。
const pair_table_ptr_gate = {
  name: "pair_table_ptr_gate",
  entryPhys: 0x0b3d8,
  spans: [[0x0b3d8, 0x0b40c]],
  doc: "经 $B4D2 表取记录流指针→$2B:$2C，零对尾跳 $B4D0 置 C（出 span）。",
};
// $B40C：8 字节记录流→$1D/$1F/$20/$22 与 $08/$0A/$0B/$0D，$04 置四态位
// （按 $1C 槽分玩家/对象）；再叠加相机 $00AD:$00B6 与 $0077:$0080 修正
// 写回 $21/$0C/$1E/$09，$00C7,x 正时取负增量。CLC RTS。
const record8_load_recenter = {
  name: "record8_load_recenter",
  entryPhys: 0x0b40c,
  spans: [[0x0b40c, 0x0b4d0]],
  doc: "8 字节记录装载+$04 分槽置位，叠加相机 $00AD/$0077 双基址重定心，CLC RTS。",
};

module.exports = makeDomain("entities",
  [object_delta_from_record, negate_a_if_flag_set, player_slot_scheduler, collect_sort_entities,
   player_cmd_dispatch, object_script_engine, proximity_hit_detect,
   player_anim_release, player_move_gate, player_stream_fetch,
   abs_delta_vs_four, object_state_predicate, pair_table_ptr_gate, record8_load_recenter],
  {
    // 注意：函数名不能与元数据 const 同名——具名函数表达式会在自身作用域
    // 遮蔽同名外层绑定（踩坑实录），统一用 idiom_<addr> 命名。
    0x1ea7b: makeShell(()=>D.gen[0x1ea7b], 0x1ea7b, object_delta_from_record.spans, "__idio_ea7b"),
    0x1eb19: makeShell(()=>D.gen[0x1eb19], 0x1eb19, negate_a_if_flag_set.spans, "__idio_eb19"),
    0x141b9: makeShell(()=>D.gen[0x141b9], 0x141b9, player_slot_scheduler.spans, "__idio_81b9"),
    0x1e7b4: makeShell(()=>D.gen[0x1e7b4], 0x1e7b4, collect_sort_entities.spans, "__idio_e7b4"),
    0x14832: makeShell(()=>D.gen[0x14832], 0x14832, player_cmd_dispatch.spans, "__idio_8832"),
    0x1077b: makeShell(()=>D.gen[0x1077b], 0x1077b, object_script_engine.spans, "__idio_877b"),
    0x0b276: makeShell(()=>D.gen[0x0b276], 0x0b276, proximity_hit_detect.spans, "__idio_b276"),
    0x1421e: makeShell(()=>D.gen[0x1421e], 0x1421e, player_anim_release.spans, "__idio_821e"),
    0x14245: makeShell(()=>D.gen[0x14245], 0x14245, player_move_gate.spans, "__idio_8245"),
    0x14263: makeShell(()=>D.gen[0x14263], 0x14263, player_stream_fetch.spans, "__idio_8263"),
    0x0b35a: makeShell(()=>D.gen[0x0b35a], 0x0b35a, abs_delta_vs_four.spans, "__idio_b35a"),
    0x0b394: makeShell(()=>D.gen[0x0b394], 0x0b394, object_state_predicate.spans, "__idio_b394"),
    0x0b3d8: makeShell(()=>D.gen[0x0b3d8], 0x0b3d8, pair_table_ptr_gate.spans, "__idio_b3d8"),
    0x0b40c: makeShell(()=>D.gen[0x0b40c], 0x0b40c, record8_load_recenter.spans, "__idio_b40c"),
  });
const D=module.exports;
