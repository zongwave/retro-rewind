"use strict";
/* idiom 域模块（G2 地道层）— scenemode：$0422 场景模式派发门与 X/Y 现场
 * 存取尾（bank6 五门两尾 + bank4 一门）。门禁前导把 X/Y 压栈后按 $0422
 * 模式值派发；恢复尾成对弹回——TXA PHA/TYA PHA ↔ PLA TAY/PLA TAX 配对
 * （scene_gate_a1c8 的 #$0D 支直达已证 slot_loop_restore_a228 即互证）。 */
const {makeShell, makeDomain}=require("./shell.js");

// $BA70：JSR 入口（已知调用点 phys$1EDAE——中断域已证段内）。压 X/Y；
// $0422==3 且 $D3/$D2 为 0、$D1<3 → 直落 $BA89；其余分支同致 $BA89——
// 本例程恒出 span 于 $BA89 续行（冷段派发）。
const scene_gate_ba70 = {
  name: "scene_gate_ba70",
  entryPhys: 0x1ba70,
  spans: [[0x1ba70, 0x1ba89]],
  doc: "压 X/Y；$0422==3 且 $D3/$D2 零 $D1<3 判定（各支均汇 $BA89 出 span 派发）。",
};
// $BB46：PLA TAX PLA TAY RTS——bank6 场景路径共享恢复尾（$BA89 JMP $BB41
// LDA #0 STA $0653,x 一路后的收束）。
const xy_restore_bb46 = {
  name: "xy_restore_bb46",
  entryPhys: 0x1bb46,
  spans: [[0x1bb46, 0x1bb4b]],
  doc: "PLA TAX PLA TAY RTS——场景 X/Y 现场共享恢复尾。",
};
// $BC14：JSR 入口（phys$1EDB1）。压 X/Y；$0422==6→$BC33；==2→JMP $BCDA；
// 其余→$BC26（全出 span）。
const scene_gate_bc14 = {
  name: "scene_gate_bc14",
  entryPhys: 0x1bc14,
  spans: [[0x1bc14, 0x1bc26]],
  doc: "压 X/Y；$0422==6→出 span $BC33；==2→JMP $BCDA；其余落 $BC26。",
};
// $BCC9：PLA TAX PLA TAY RTS——bank6 共享恢复尾，多处尾缀共用
// （$BC0D/$BD3E 等 "LDA #0 STA $039B; JMP $BCC9" 收尾式）。
const xy_restore_bcc9 = {
  name: "xy_restore_bcc9",
  entryPhys: 0x1bcc9,
  spans: [[0x1bcc9, 0x1bcce]],
  doc: "PLA TAX PLA TAY RTS——bank6 场景收尾式 JMP 目标的共享恢复尾。",
};
// $BD41：压 X/Y；$0422==9→出 span $BD9A；==6→JMP $BE12；其余→出 span $BD53。
const scene_gate_bd41 = {
  name: "scene_gate_bd41",
  entryPhys: 0x1bd41,
  spans: [[0x1bd41, 0x1bd53]],
  doc: "压 X/Y；$0422==9→出 span；==6→JMP $BE12；其余→出 span $BD53。",
};
// $BD8D：PLA TAX PLA TAY RTS——$BD80 清零环（$0653,x×5）之后的恢复尾。
const xy_restore_bd8d = {
  name: "xy_restore_bd8d",
  entryPhys: 0x1bd8d,
  spans: [[0x1bd8d, 0x1bd92]],
  doc: "PLA TAX PLA TAY RTS——$BD80 清零环后共享恢复尾。",
};
// $A1C8（bank4）：压 X/Y； → BEQ $A228（已证
// slot_loop_restore_a228，压弹配对互证）；否则 JSR $A22D 续行（出 span）。
const scene_gate_a1c8 = {
  name: "scene_gate_a1c8",
  entryPhys: 0x121c8,
  spans: [[0x121c8, 0x121d3]],
  doc: "压 X/Y；$0422==$0D→出 span $A228 恢复尾（已证）；否则 JSR $A22D（出 span）。",
};

module.exports = makeDomain("scenemode",
  [scene_gate_ba70, xy_restore_bb46, scene_gate_bc14, xy_restore_bcc9,
   scene_gate_bd41, xy_restore_bd8d, scene_gate_a1c8],
  {
    0x1ba70: makeShell(()=>SM.gen[0x1ba70], 0x1ba70, scene_gate_ba70.spans, "__idio_ba70"),
    0x1bb46: makeShell(()=>SM.gen[0x1bb46], 0x1bb46, xy_restore_bb46.spans, "__idio_bb46"),
    0x1bc14: makeShell(()=>SM.gen[0x1bc14], 0x1bc14, scene_gate_bc14.spans, "__idio_bc14"),
    0x1bcc9: makeShell(()=>SM.gen[0x1bcc9], 0x1bcc9, xy_restore_bcc9.spans, "__idio_bcc9"),
    0x1bd41: makeShell(()=>SM.gen[0x1bd41], 0x1bd41, scene_gate_bd41.spans, "__idio_bd41"),
    0x1bd8d: makeShell(()=>SM.gen[0x1bd8d], 0x1bd8d, xy_restore_bd8d.spans, "__idio_bd8d"),
    0x121c8: makeShell(()=>SM.gen[0x121c8], 0x121c8, scene_gate_a1c8.spans, "__idio_a1c8"),
  });
const SM=module.exports;
