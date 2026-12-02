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

module.exports = makeDomain("entities",
  [object_delta_from_record, negate_a_if_flag_set, player_slot_scheduler, collect_sort_entities],
  {
    // 注意：函数名不能与元数据 const 同名——具名函数表达式会在自身作用域
    // 遮蔽同名外层绑定（踩坑实录），统一用 idiom_<addr> 命名。
    0x1ea7b: makeShell(()=>D.gen[0x1ea7b], 0x1ea7b, object_delta_from_record.spans, "__idio_ea7b"),
    0x1eb19: makeShell(()=>D.gen[0x1eb19], 0x1eb19, negate_a_if_flag_set.spans, "__idio_eb19"),
    0x141b9: makeShell(()=>D.gen[0x141b9], 0x141b9, player_slot_scheduler.spans, "__idio_81b9"),
    0x1e7b4: makeShell(()=>D.gen[0x1e7b4], 0x1e7b4, collect_sort_entities.spans, "__idio_e7b4"),
  });
const D=module.exports;
