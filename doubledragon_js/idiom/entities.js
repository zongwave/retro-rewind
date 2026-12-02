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

module.exports = makeDomain("entities",
  [object_delta_from_record, negate_a_if_flag_set],
  {
    // 注意：函数名不能与元数据 const 同名——具名函数表达式会在自身作用域
    // 遮蔽同名外层绑定（踩坑实录），统一用 idiom_<addr> 命名。
    0x1ea7b: makeShell(()=>D.gen[0x1ea7b], 0x1ea7b, object_delta_from_record.spans, "__idio_ea7b"),
    0x1eb19: makeShell(()=>D.gen[0x1eb19], 0x1eb19, negate_a_if_flag_set.spans, "__idio_eb19"),
  });
const D=module.exports;
