"use strict";
// _bot.js - bot quality regression: multi-seed long runs must not throw, must keep the
// 3-life base (a bot that earns the score bonus life may hold more, but must never spend its
// base reserve), and score must equal kills. Discipline: a regression to wall-hugging /
// idle-at-pointblank / thrust-into-wind-up would instantly lose a life here.
const Swash = require("../js/game.js");
const assert = require("assert");

const seeds = [1, 7, 42, 99, 2024, 31415, 271828, 1618, 20251211];
let ran = 0;
for (const seed of seeds) {
  for (const frames of [1500, 6000, 12000]) {
    ran++;
    const script = Swash.botRun(seed, frames);          // reflective bot pre-runs a key script
    const w = Swash.makeWorld(seed);
    let minLives = 3, firstLoss = -1;
    let peakLives = 3;
    for (let f = 0; f < frames; f++) {                  // out-of-range / bad refs would throw here
      Swash.step(w, script[f]);
      if (w.z.$09C2 > peakLives) peakLives = w.z.$09C2;
      if (w.z.$09C2 < peakLives) {                     // any life loss, even 4->3 (bonus-life spend)
        if (firstLoss < 0) firstLoss = f + 1;
        console.warn("  ! bot lost a life (seed " + seed + " F=" + (f + 1) + " lives " + peakLives + "->" + w.z.$09C2 + ")");
        peakLives = w.z.$09C2;
      }
      if (w.z.$09C2 < minLives) minLives = w.z.$09C2;
    }
    assert.ok(w.z.$09C2 >= 0, "lives never negative (seed " + seed + ")");
    assert.ok(Swash.score(w) >= 0, "score never negative (seed " + seed + ")");
    assert.ok(w.state === "playing" || w.state === "over", "valid state (seed " + seed + ")");
    const kills = w.hitLog.filter((h) => h.kill).length;
    assert.strictEqual(Swash.score(w), kills, "score == kills (seed " + seed + " F=" + frames + ")");
    assert.ok(minLives >= 3, "bot never spends its 3-life reserve (seed " + seed + " F=" + frames + " lost@f=" + firstLoss + " minLives=" + minLives + ")");
    assert.ok(w.z.$09C2 >= 3, "bot ends with its 3-life reserve (seed " + seed + " F=" + frames + " lives=" + w.z.$09C2 + ")");
    if (frames < 12000) {
      assert.strictEqual(w.state, "playing", "bot keeps playing (seed " + seed + " F=" + frames + ")");
    }
  }
}
console.log("PASS  bot runs = " + ran + ", all seeds keep 3 lives, score==kills");
