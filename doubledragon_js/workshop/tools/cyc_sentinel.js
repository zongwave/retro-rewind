"use strict";
/* cyc 哨兵：编译层+地道层装载后空跑 2500 帧的总周期数，必须是 74451263。
 * 历史：旧 bench 工具（已随瘦身移除）口径为 74451260，差 3 cyc 系帧边界口径，
 * 本工具为现行唯一载体（2026-12-03 固化）。周期漂移=语义偏差的最廉价格栅；
 * 权威对拍仍以 machine_xcheck 逐帧 cycles 相等为准。用法: node tools/cyc_sentinel.js */
const path=require("path");
const {Machine}=require(path.join(__dirname,"..","boards","dd2","machine.js"));
const romBuf=require("./rom_image.js").readRom([]);
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(__dirname,"..","game","gen","dd2.prg.gen.js")),
  {codeConst:require(path.join(__dirname,"..","game","gen","dd2.codeconst.gen.js")),
   ranges:require(path.join(__dirname,"..","game","gen","dd2.code.ranges.json")),
   erase:true, idiom:require(path.join(__dirname,"..","..","idiom","index.js"))});
for(let i=0;i<2500;i++) m.frame();
const got=m.bus.cycles;
console.log("cyc @2500f =",got,got===74451263?"SENTINEL OK":"SENTINEL DRIFT (期望 74451263)");
process.exit(got===74451263?0:1);
