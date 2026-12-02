"use strict";
/* idiom 域模块（G2 地道层）— banking：跨 bank 调用/返回桥。 */
const {makeShell, makeDomain}=require("./shell.js");

// 跨 bank 返回桥（$FF2D，JSR 调用点 24 处——全 PRG 最多的公共例程）：
//   PHA; TXA; PHA（存 A/X）; 写 MMC3 R6 命令 ($8000←$87/$86);
//   TSX 读栈上返回地址高字节 $0102,x，<<1（偶/奇 bank 对）写 $8001 数据口，
//   把返回地址所在的 16K 窗口映射进 $8000；随后 CMP $BFFF 魔数：
//   不等 → RTS（返回路径就绪）；相等 → 落穿继续远跳机器（$FF5B LDX $BFFF…，
//   出 span）。span 止于 $FF5A 前，远跳后续部分不在本例程内。
const far_rts_bridge = {
  name: "far_rts_bridge",
  entryPhys: 0x1ff2d,
  spans: [[0x1ff2d, 0x1ff5a]],
  doc: "跨 bank RTS 桥：存 A/X，按栈上返回地址高字节切换 MMC3 R6 映射目标 bank 对，$BFFF 魔数不符则 RTS。",
};

// 远调用公共收尾（$FC2F，被 $FC40/$FC4F/$FC5E… 十余个 $FCxx 包装 JMP 进入）：
//   PLA 弹回调用方压入的返回地址高字节；JSR $FF2D（banking 域 far 桥，
//   出 span 经派发按栈上真返回地址恢复原 bank）；RTS 返回调用方。
const far_call_epilogue = {
  name: "far_call_epilogue",
  entryPhys: 0x1fc2f,
  spans: [[0x1fc2f, 0x1fc34]],
  doc: "far 调用尾：PLA 弹辅助字节，JSR $FF2D 恢复原 bank 后 RTS。",
};

module.exports = makeDomain("banking", [far_rts_bridge, far_call_epilogue],
  {
    0x1ff2d: makeShell(()=>BK.gen[0x1ff2d], 0x1ff2d, far_rts_bridge.spans, "__idio_ff2d"),
    0x1fc2f: makeShell(()=>BK.gen[0x1fc2f], 0x1fc2f, far_call_epilogue.spans, "__idio_fc2f"),
  });
const BK=module.exports;
