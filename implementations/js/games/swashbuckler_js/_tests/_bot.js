"use strict";
// _bot.js - bot quality regression: multi-seed long runs must NEVER lose a life (not even the
// +1 score bonus life), and score must equal kills. Discipline: THRUST_R($0A) into a wind-up
// enemy ($11) at d<6 is a mandatory death ($1281 d<6+THRUST), so any thrust-at-close-range
// regression instantly shows up as a peak drop here (incl. the 4->3 bonus-life spend).
const Swash = require("../js/game.js");
const assert = require("assert");

const seeds = [1, 7, 42, 99, 2024, 31415, 271828, 1618, 20251211];
let ran = 0;
for (const seed of seeds) {
  for (const frames of [1500, 6000, 12000]) {
    ran++;
    const script = Swash.botRun(seed, frames);          // reflective bot pre-runs a key script
    const w = Swash.makeWorld(seed);
    let peakLives = 3, firstLoss = -1;
    for (let f = 0; f < frames; f++) {                  // out-of-range / bad refs would throw here
      Swash.step(w, script[f]);
      if (w.z.$09C2 > peakLives) peakLives = w.z.$09C2;
      if (w.z.$09C2 < peakLives) {                     // ANY life loss, incl. 4->3 (bonus-life spend)
        if (firstLoss < 0) firstLoss = f + 1;
        console.warn("  ! bot lost a life (seed " + seed + " F=" + (f + 1) + " lives " + peakLives + "->" + w.z.$09C2 + ")");
        peakLives = w.z.$09C2;
      }
    }
    assert.ok(w.z.$09C2 >= 0, "lives never negative (seed " + seed + ")");
    assert.ok(Swash.score(w) >= 0, "score never negative (seed " + seed + ")");
    assert.ok(w.state === "playing" || w.state === "over", "valid state (seed " + seed + ")");
    const kills = w.hitLog.filter((h) => h.kill).length;
    assert.strictEqual(Swash.score(w), kills, "score == kills (seed " + seed + " F=" + frames + ")");
    assert.strictEqual(firstLoss, -1, "bot must never lose a life, incl. 4->3 bonus spend (seed " + seed + " F=" + frames + " lost@f=" + firstLoss + ")");
    if (frames < 12000) {
      assert.strictEqual(w.state, "playing", "bot keeps playing (seed " + seed + " F=" + frames + ")");
    }
  }
}
console.log("PASS  bot runs = " + ran + ", zero life loss (incl. bonus), score==kills");
