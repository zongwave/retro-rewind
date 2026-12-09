"use strict";
// G2 地道层域模块注册表。每个模块自述 domain/routines/functions/gen。
// 只有过 tools/routine_equiv.js stage-2 闸门的例程才允许登记。
module.exports = [
  require("./entities.js"),
  require("./timing.js"),
  require("./sprites.js"),
  require("./math.js"),
  require("./tables.js"),
  require("./banking.js"),
  require("./input.js"),
  require("./ppu.js"),
  require("./camera.js"),
  require("./conditions.js"),
  require("./interrupts.js"),
  require("./attrstream.js"),
  require("./cmdstream.js"),
  require("./hudstream.js"),
  require("./recordbuf.js"),
  require("./scenemode.js"),
  require("./attract.js"),
  require("./scriptcmd.js"),
  require("./statesvc.js"),
];
