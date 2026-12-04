#!/usr/bin/env node
"use strict";
/* Emit deterministic RAM-injection fixtures that drive rarely-taken code paths
 * in the compiled Sabotage translation.  These are test inputs, not gameplay
 * cheats: the golden oracle replays the same writes, so the differential still
 * proves that both machines execute the same instructions.
 *
 *   node tools/make_coverage_injects.js [--out-dir evidence]
 */
const fs = require("fs");
const path = require("path");

const args = process.argv.slice(2);
function arg(name, def) { const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def; }
const OUT = arg("--out-dir", "evidence");
fs.mkdirSync(OUT, { recursive: true });

const PARA = 0x436d, PARA_STRIDE = 5, PARA_SLOTS = 8;
const FLIER = 0x4345, FLIER_STRIDE = 10, FLIER_SLOTS = 4;
const BOMB = 0x6b49, BOMB_SLOTS = 2; // 9 parallel 2-byte arrays
const SHELL = 0x42f5, SHELL_STRIDE = 9, SHELL_SLOTS = 8;
const GROUND = 0x43e5, GROUND_COLS = 40;
const ACTIVE_BOMBER = 0x42d5, ACTIVE_HELI = 0x6429;
const SABO_IN_PROGRESS = 0x5b27, SABO_SIDE = 0x5b28;
const PARA_HORIZ = 0x5b26, PARA_EXTRA_DROP = 0x5b2d;
const EXPLODING_GUN = 0x42e8, IS_STEERABLE = 0x60ad;

function ev(frame, writes) { return { frame, writes: writes.map(([addr, value]) => ({ addr, value })) }; }
function write(file, frames, events) {
  fs.writeFileSync(path.join(OUT, file), JSON.stringify({ frames, events }));
  console.log(`${file}: ${events.length} event(s)`);
}

// Hard landing on top of an already-landed paratrooper: free-fall status $FF,
// column 10, y=174; ground height 1 -> stop row 175, so +3 rows lands it.
write("inject.hardland.json", 400, [ev(100, [
  [PARA + 0, 0xff], [PARA + 1, 0xff], [PARA + 2, 10], [PARA + 3, 174], [PARA + 4, 174],
  [GROUND + 10, 1],
])]);

// Shell-vs-bomb collisions.  Two independent scenarios:
//  A) TestBombShot ($5FCF): bomb drawn at (20,0,100) on frame 99; a
//     non-steerable shell starts at x=140 on frame 100 and moves +3 pixels in
//     its first sub-step to x=143, where bomb_images[0]=$B8 has pixel bit 3.
//  B) DrawBomb collision ($6AF8): the bomb is stored as
//     (subpixel 0..6, byte column 0..39, y).  On frame 201 it is drawn at
//     subpixel 2, byte column 20, y=101; DrawBomb compares shells against
//     the row y+1 and byte column 20/21.  A stationary shell at x=137 (byte 20,
//     pixel mask $80) at y=104 overlaps bitmap byte $F0 on row 2.
write("inject.bombhit.json", 400, [
  ev(99, [
    [BOMB + 0, 1], [BOMB + 2, 0], [BOMB + 4, 20], [BOMB + 6, 100],
    [BOMB + 8, 1], [BOMB + 10, 0], [BOMB + 12, 20], [BOMB + 14, 100], [BOMB + 16, 0],
  ]),
  ev(100, [
    [IS_STEERABLE, 0],
    [SHELL + 0, 1], [SHELL + 1, 140], [SHELL + 2, 0], [SHELL + 3, 100], [SHELL + 4, 0],
    [SHELL + 5, 3], [SHELL + 6, 0], [SHELL + 7, 0], [SHELL + 8, 0],
  ]),
  ev(199, [
    [BOMB + 0, 1], [BOMB + 2, 6], [BOMB + 4, 19], [BOMB + 6, 100],
    [BOMB + 8, 1], [BOMB + 10, 6], [BOMB + 12, 19], [BOMB + 14, 100], [BOMB + 16, 0],
    [SHELL + 0, 1], [SHELL + 1, 137], [SHELL + 2, 0], [SHELL + 3, 104], [SHELL + 4, 0],
    [SHELL + 5, 0], [SHELL + 6, 0], [SHELL + 7, 0], [SHELL + 8, 0],
  ]),
]);

// Sabotage animation: clear all active entities, stack four paras at column 10
// (left-side sum >= 4), then keep the gun from dying so the walk animation can
// run from column 10 to the foundation at column 16.
const saboWrites = [];
for (let i = 0; i < PARA_SLOTS; i++) for (let k = 0; k < PARA_STRIDE; k++) saboWrites.push([PARA + i * PARA_STRIDE + k, 0]);
for (let i = 0; i < FLIER_SLOTS; i++) for (let k = 0; k < FLIER_STRIDE; k++) saboWrites.push([FLIER + i * FLIER_STRIDE + k, 0]);
for (let i = 0; i < BOMB_SLOTS; i++) for (let k = 0; k < 9; k++) saboWrites.push([BOMB + k * 2 + i, 0]);
for (let i = 0; i < GROUND_COLS; i++) saboWrites.push([GROUND + i, 0]);
saboWrites.push([GROUND + 10, 1], [GROUND + 11, 1], [GROUND + 12, 1], [GROUND + 13, 1]);
saboWrites.push([ACTIVE_BOMBER, 0], [ACTIVE_HELI, 0]);
saboWrites.push([SABO_IN_PROGRESS, 0], [SABO_SIDE, 0], [PARA_HORIZ, 0], [PARA_EXTRA_DROP, 0]);
const saboEvents = [ev(100, saboWrites)];
for (let f = 101; f <= 3000; f++) saboEvents.push(ev(f, [[EXPLODING_GUN, 0]]));
write("inject.sabotage.json", 3000, saboEvents);

// Copy-protection failure: corrupt the first text-screen hole; the next
// 256-frame check calls SelfDestruct.  Run with a small --max-steps.
write("inject.selfdestruct.json", 400, [ev(10, [[0x0478, 0]])]);

// Shrapnel-above-flier branch ($559A @FlierBelow): the flier must be active
// (old_status and status non-zero) and the shrapnel's y must be above the
// flier's old y.  A PC-triggered write is required because the normal per-frame
// entity update would overwrite a frame-scheduled poke before the test runs.
write("inject.flier.json", 400, [{
  pc: 0x5552,
  writes: [
    [FLIER + 0, 2], [FLIER + 1, 100], [FLIER + 2, 20], [FLIER + 3, 0], [FLIER + 4, 2],
    [0x5850, 0], [0x585e, 20], [0x587a, 98], [0x5896, 3],
  ].map(([addr, value]) => ({ addr, value })),
}]);

// Sabotage height-difference branches: a four-high stack at column 15 next to
// a one-high stack at 16 and a three-high stack at 17.  The first animation
// sees diff 3 (extra drop -> @MoveDown $5A59), the next sees diff 1 with a
// non-unit source height (-> $59CD lateral param 3 -> @Set3 $5A11), then the
// para reaches the foundation and the gun explodes.
{
  const writes = [];
  for (let i = 0; i < PARA_SLOTS; i++) for (let k = 0; k < PARA_STRIDE; k++) writes.push([PARA + i * PARA_STRIDE + k, 0]);
  for (let i = 0; i < FLIER_SLOTS; i++) for (let k = 0; k < FLIER_STRIDE; k++) writes.push([FLIER + i * FLIER_STRIDE + k, 0]);
  for (let i = 0; i < BOMB_SLOTS; i++) for (let k = 0; k < 9; k++) writes.push([BOMB + k * 2 + i, 0]);
  for (let i = 0; i < GROUND_COLS; i++) writes.push([GROUND + i, 0]);
  writes.push([GROUND + 15, 4], [GROUND + 16, 1], [GROUND + 17, 3]);
  writes.push([ACTIVE_BOMBER, 0], [ACTIVE_HELI, 0]);
  writes.push([SABO_IN_PROGRESS, 0], [SABO_SIDE, 0], [PARA_HORIZ, 0], [PARA_EXTRA_DROP, 0]);
  const events = [ev(100, writes)];
  for (let f = 101; f <= 3000; f++) events.push(ev(f, [[EXPLODING_GUN, 0]]));
  write("inject.sabotage_jumpdown.json", 3000, events);
}
