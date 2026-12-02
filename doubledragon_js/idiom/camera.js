"use strict";
/* idiom 域模块（G2 地道层）— camera：视口/相机滚动度量。 */
const {makeShell, makeDomain}=require("./shell.js");

// 相机滚动度量（$DEDA，JSR 调用点见标签扫描；$DEDA 起完整自包含）：
//   1) 基线：$E7←$00D0；$29:$2A = $00D2:$00D3 + $EF（视口右缘偏移预置），
//      $2B:$2C/$2F/$30 清零。
//   2) 第一环 $DEFA（div16_by_240 的镜像实例，窗口 $29:$2A/$2C）：
//      9 轮移位相减 /240 → 余数补偿 $E6=$EF-余数、scroll 页奇偶 $3A=($2F&1)^2。
//   3) 若 $F4==2（双缓冲滚动模式）：$19:$1A/$1B:$1C = 视口坐标减 $00F5/$00F6
//      （相机增量），$0664←$19；再做第二次同构除法 → $0665/$0666；
//      BNE $DFAC 直接收尾。span 尾 $DFAC RTS。
const camera_scroll_metrics = {
  name: "camera_scroll_metrics",
  entryPhys: 0x1deda,
  spans: [[0x1deda, 0x1dfad]],
  doc: "视口坐标→/240 屏幕页度量 $E6/$3A；$F4==2 时二次除法算相机增量度量 $0664-$0666。",
};

// $D96D：滚动提交。$E9&=$FC 后 OR $0663（nametable 选择位）回写；读 $2002
// 清写锁存；$0662→$2005、$0661→$2005（两次细滚动写）；$E9→$2000；若 $F4==2
// （双缓冲滚动模式）再 $2006←#$22、#$80 指向缓冲 B nametable。RTS。
// $D99B 为兄弟变体（OR $0669），双带无执行痕迹，不入本批。
const scroll_commit_d96d = {
  name: "scroll_commit_d96d",
  entryPhys: 0x1d96d,
  spans: [[0x1d96d, 0x1d99b]],
  doc: "$E9&=$FC|$0663→$2000；读 $2002 锁存；$0662/$0661 连写 $2005；$F4==2 时 $2006 指向 $2280。",
};

module.exports = makeDomain("camera", [camera_scroll_metrics, scroll_commit_d96d],
  {
    0x1deda: makeShell(()=>CM.gen[0x1deda], 0x1deda, camera_scroll_metrics.spans, "__idio_deda"),
    0x1d96d: makeShell(()=>CM.gen[0x1d96d], 0x1d96d, scroll_commit_d96d.spans, "__idio_d96d"),
  });
const CM=module.exports;
