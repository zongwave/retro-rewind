"use strict";
/* idiom 域模块（G2 地道层）— conditions：对象脚本引擎的相对距离条件子程族。
 * 四兄弟共同骨架：算玩家($03AD:$03AE)与目标坐标的相对位移写 $03B1/$03B2，
 * 零距离→C=0；否则按扫描奇偶 $1F bit0（面朝方向）选 $03B2 符号判定命中，
 * 命中→C=1。均由 object_script_engine（$877B，已证）经 JSR 进入。 */
const {makeShell, makeDomain}=require("./shell.js");

// $87F9：Δ = $03AD:$03AE - $2D:$2E → $03B1/$03B2，符号判定。
const cond_delta_sign = {
  name: "cond_delta_sign",
  entryPhys: 0x107f9,
  spans: [[0x107f9, 0x10825]],
  doc: "Δ=玩家-$2D:$2E，零距离 C=0；$03B2 符号按 $1F bit0 方向判定命中 C=1。",
};

// $8825：先加偏移位 $03AF/$03B0 = $03AD + $29:$2A，再 Δ vs $2D:$2E 判符号。
const cond_offset_delta_sign = {
  name: "cond_offset_delta_sign",
  entryPhys: 0x10825,
  spans: [[0x10825, 0x10862]],
  doc: "玩家+$29:$2A 偏移位→再对 $2D:$2E 求差，符号方向命中判定。",
};

// $8862：两次作差 Δ=($03AD - $29:$2A) - $2D:$2E，判符号。
const cond_base_delta_sign = {
  name: "cond_base_delta_sign",
  entryPhys: 0x10862,
  spans: [[0x10862, 0x1089f]],
  doc: "玩家-$29:$2A 基准后再减 $2D:$2E 窗口，符号方向命中判定。",
};

// $889F：先经私有 $88CE（槽 $0361,x&$7F==8 且 $1F==3 时 $03AD←$037A 覆写），
// 再 Δ = $03AD:$03AE - $29:$2A 判符号。$88CE 仅此一处调用，随 span 收编。
const cond_override_delta_sign = {
  name: "cond_override_delta_sign",
  entryPhys: 0x1089f,
  spans: [[0x1089f, 0x108e4]],
  doc: "特殊槽 $03AD 覆写($88CE 私有)后求差 $29:$2A，符号方向命中判定。",
};

// $8958：双字节比较。$D0,x:$D0,x+1 减 ($2B),y:($2B),y+1——低字节先减、
// PHP/PLP 夹住 INX/INY 保借位续算高字节；有借位→出 span $896A（C=0）；
// 无借位→INY（跳过比较字节）SEC 使 C=1 后 RTS。
const cmp_pair_ind_y_8958 = {
  name: "cmp_pair_ind_y_8958",
  entryPhys: 0x18958,
  spans: [[0x18958, 0x1896a]],
  doc: "$D0,x 对 vs ($2B),y 对 16 位相减：借位出 $896A；否则 INY SEC RTS(C=1)。",
};


// —— 第九十二批（2026-12-04）：bank4 $88E4/$898D 命中旗标门（成对）——
// $88E4：$1B==$7F 或 $4A,x bit6 → 跳已证同批 $898D；否则落穿 $88F3。
const hitcond_gate_88e4 = {
  name: "hitcond_gate_88e4",
  entryPhys: 0x108e4,
  spans: [[0x108e4, 0x108f3]],
  doc: "$1B==#$7F 或($4A,x & #$40)→JMP $898D(同批 flag_clear_clc_898d)；否则"
      + "落穿 $88F3(编译桩透明)。入口=静态 JSR 站 $8104/$815B + predprobe fzl "
      + "$8104→$88E4 2 次。",
};
// $898D：清 $0369,x=0，CLC RTS。
const flag_clear_clc_898d = {
  name: "flag_clear_clc_898d",
  entryPhys: 0x1098d,
  spans: [[0x1098d, 0x10994]],
  doc: "A=0 清 $0369,x；CLC；RTS。入口=同批 hitcond_gate_88e4 的 $88EA/$88F1 "
      + "JMP(predprobe fzl $88EA→$898D 2 次)。",
};

// —— 第一百零六批（2026-12-05）：bank8 槽逼近目标到位族（bot6 带 execun 清零）——
// 收获区=bot6 反应式带新执行 phys$108F3-$1098C（~3000 次/条）。入口=同域已证
// hitcond_gate_88e4 门（$1B!=$7F 且 $4A,x bit6 清）落穿（ev2：tape_bot6 执行实证；
// $88F3 无静态 JSR/JMP 站）。$898D 出参=同批已证 flag_clear_clc_898d。
const slot_target_arrive_88f3 = {
  name: "slot_target_arrive_88f3",
  entryPhys: 0x108f3,
  spans: [[0x108f3, 0x1098d]],
  doc: "槽到位判定+吸附：Y=$1B<<1 查目标表 $A118/$A119,Y→$2F/$30；$03A9=$2F−$77,x、" +
       "$03AA=$30−$80,x，$03AA 负→对 ($03A9,$03AA) 双字节取补(绝对值)；$03AA≠0 或 " +
       "$03A9≥#$08→JMP 已证 $898D（未到位/非同排）。到位分叉：$1B bit7 置→$43,x=#$05、" +
       "($B6,$AD),x 16 位 −#$0A、Y=($1B&$7F)<<1 查记录表 $A138/$A139,Y→($29)，" +
       "Y=#$06 拷 ($29),Y→$0359,x、($29),Y+1→$0361,x，跳尾；bit7 清→$43,x=#$03、" +
       "($B6,$AD),x +=#$04。尾 $897C：$77/$80,x←$2F/$30 吸附到目标、$0369,x=$1B|$80、" +
       "SEC RTS（C=1 报到位）。span 尾含 $898B sec 落 RTS；$898D 起已证不吞。" +
       "da65 误析隙 $108F3-$10929(55B 无块起点)注记不记账。入口=hitcond_gate_88e4 " +
       "落穿(ev2 tape_bot6 2999 次)。execun(bot6)。",
};

module.exports = makeDomain("conditions",
  [cond_delta_sign, cond_offset_delta_sign, cond_base_delta_sign, cond_override_delta_sign,
   cmp_pair_ind_y_8958, hitcond_gate_88e4, flag_clear_clc_898d, slot_target_arrive_88f3],
  {
    0x107f9: makeShell(()=>CD.gen[0x107f9], 0x107f9, cond_delta_sign.spans, "__idio_87f9"),
    0x10825: makeShell(()=>CD.gen[0x10825], 0x10825, cond_offset_delta_sign.spans, "__idio_8825"),
    0x10862: makeShell(()=>CD.gen[0x10862], 0x10862, cond_base_delta_sign.spans, "__idio_8862"),
    0x1089f: makeShell(()=>CD.gen[0x1089f], 0x1089f, cond_override_delta_sign.spans, "__idio_889f"),
    0x18958: makeShell(()=>CD.gen[0x18958], 0x18958, cmp_pair_ind_y_8958.spans, "__idio_8958"),
    0x108e4: makeShell(()=>CD.gen[0x108e4], 0x108e4, hitcond_gate_88e4.spans, "__idio_108e4"),
    0x1098d: makeShell(()=>CD.gen[0x1098d], 0x1098d, flag_clear_clc_898d.spans, "__idio_1098d"),
    0x108f3: makeShell(()=>CD.gen[0x108f3], 0x108f3, slot_target_arrive_88f3.spans, "__idio_108f3"),
  });
const CD=module.exports;
