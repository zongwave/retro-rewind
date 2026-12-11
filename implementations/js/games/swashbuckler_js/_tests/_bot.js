"use strict";
// _bot.js - bot quality regression: multi-seed long runs must not throw, must keep 3 lives,
// and score must equal kills. Discipline: after the botKey suicide fix this must always hold;
// a regression to wall-hugging / idle-at-pointblank would instantly lose lives here.
const Swash = require("../js/game.js");
const assert = require("assert");

const seeds = [1, 7, 42, 99, 2024, 31415, 271828, 1618, 20251211];
let ran = 0;
for (const seed of seeds) {
  for (const frames of [1500, 6000, 12000]) {
    ran++;
    const script = Swash.botRun(seed, frames);          // reflective bot pre-runs a key script
    const w = Swash.makeWorld(seed);
    let firstLoss = -1;
    for (let f = 0; f < frames; f++) {                  // out-of-range / bad refs would throw here
      Swash.step(w, script[f]);
      if (firstLoss < 0 && w.z.$09C2 < 3) firstLoss = f + 1;
    }
    assert.ok(w.z.$09C2 >= 0, "lives never negative (seed " + seed + ")");
    assert.ok(Swash.score(w) >= 0, "score never negative (seed " + seed + ")");
    assert.ok(w.state === "playing" || w.state === "over", "valid state (seed " + seed + ")");
    const kills = w.hitLog.filter((h) => h.kill).length;
    assert.strictEqual(Swash.score(w), kills, "score == kills (seed " + seed + " F=" + frames + ")");
    assert.strictEqual(w.z.$09C2, 3, "bot must never lose a life (seed " + seed + " F=" + frames + " lost@f=" + firstLoss + ")");
    if (frames < 12000) {
      assert.strictEqual(w.state, "playing", "bot keeps playing (seed " + seed + " F=" + frames + ")");
    }
  }
}
console.log("PASS  bot runs = " + ran + ", all seeds keep 3 lives, score==kills");
