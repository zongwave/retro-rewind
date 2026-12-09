"use strict";
// Domains are added incrementally; every registered routine must keep the
// 20k-frame compiled differential at zero mismatches.
module.exports = [
  require("./mainloop.js"),
  require("./init.js"),
  require("./input.js"),
  require("./gun.js"),
  require("./para.js"),
  require("./flier.js"),
  require("./shells.js"),
  require("./bomb.js"),
  require("./shrapnel.js"),
  require("./sabotage.js"),
  require("./score.js"),
  require("./sound.js"),
  require("./text.js"),
];
