"use strict";
/* idiom 域模块（G2 地道层）— entities：对象/角色坐标计算例程。
 * 由 tools/idiom_gen.js 生成骨架后人工语义化。规则：
 *  - 指令语义零重写：逐条派发给已过 stage-1 闸门的单指令编译函数(c.compiled)，
 *    本层只表达"例程形状"（边界守卫/循环/命名/注释/文档）。首版曾把逐指令
 *    体顺序串联，结果把分支两侧(含 RTS 之后的死代码)全部执行——血泪教训：
 *    执行序列由控制流决定，不由物理邻接决定；
 *  - 每条指令边界必须 edge() 检查并按返回及时收尾（周期/中断时序契约）；
 *  - 覆盖只替换入口派发，表内单指令函数原样保留。
 * 验收：tools/routine_equiv.js stage-2（纯解释器 vs 本机整机快照逐位对拍）。
 * 证据：$EA7B 由 $EA59/$EA92 两处 JSR 调用；$EB19 由 $EA7F JSR 调用（gen 标签扫描）。 */

// 例程外壳（重入安全）：从入口的下一条指令起逐条经 c.step() 真实派发，
// 直到控制流离开 span 或中断/帧尾挂起。要点：
//  - 入口单指令体不在此执行（本函数即其替代，立即语义与原函数一致）；
//  - 嵌套 JSR 回同一例程：active 标记生效期间派发到 gen 原件（平铺在
//    当前循环继续跑，避免 JS 栈递归）；嵌套调用其他地道例程由其自身
//    外壳处理（不同标记）；
//  - 每条指令边界的中断/帧尾检查由 c.step() 自身语义承担（含中断序列
//    在同一 step 内执行的 oracle 约定），周期/总线时序不变。
function runRoutine(c, genFn, spans, entry, flag){
  if(c[flag]) return;                       // 自身重入：让位给 gen 原件
  const inSpan=(p)=>p>=0 && spans.some(([a,b])=>p>=a && p<b);
  c[flag]=true;
  try{
    for(let guard=0; guard<65536; guard++){
      if(c.crashed||c.pendingNmi||c.pendingIrq) return;   // 中断接管：交回机器 step()
      if(c.blockStop && c.blockStop()) return;            // 帧尾：与单指令边界同语义挂起
      const ph=c.physOf(c.pc);
      if(!inSpan(ph)) return;                             // RTS/分支离开例程
      if(ph===entry){ genFn(c); continue; }               // 循环回边：平铺执行入口体
      c.step();                                           // 真实派发（覆盖层/嵌套例程均生效）
    }
    throw new Error("idiom: 例程执行超限 phys$"+entry.toString(16));
  } finally { c[flag]=false; }
}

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

const D = {
  domain: "entities",
  routines: [object_delta_from_record, negate_a_if_flag_set],
  functions: {
    // 注意：函数名不能与元数据 const 同名——具名函数表达式会在自身作用域
    // 遮蔽同名外层绑定（踩坑实录），统一用 idiom_<addr> 命名。
    0x1ea7b: function idiom_ea7b_object_delta_from_record(c){
      runRoutine(c, D.gen[0x1ea7b], object_delta_from_record.spans, 0x1ea7b, "__idio_ea7b");
    },
    0x1eb19: function idiom_eb19_negate_a_if_flag_set(c){
      runRoutine(c, D.gen[0x1eb19], negate_a_if_flag_set.spans, 0x1eb19, "__idio_eb19");
    },
  },
  gen: {},   // applyIdioms 安装时注入原编译函数（重入回退用）
};
module.exports = D;
