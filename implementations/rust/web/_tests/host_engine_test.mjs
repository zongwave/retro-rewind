#!/usr/bin/env node
/* ★【P204b】Headless witness for the browser host. It boots the **real** `web/main.js`
 * in Node against a **real** wasm build of `sabotage-wasm`, with just enough DOM for
 * the page to run, and asks the questions a user would notice: which core did I
 * actually get, does the canvas light up, does the title → start → frame protocol work
 * on the emulator-free core, and does a stale `pkg/` fall back instead of showing a
 * black canvas.
 *
 *   cd implementations/rust
 *   cargo build --release --target wasm32-unknown-unknown -p sabotage-wasm
 *   wasm-bindgen target/wasm32-unknown-unknown/release/sabotage_wasm.wasm \
 *     --target web --out-dir /tmp/sabweb_default/pkg
 *   node web/_tests/host_engine_test.mjs /tmp/sabweb_default/pkg
 *
 * ★【P338a】Run it ★twice★, once per crate feature flavour, because 【P337a】 made the answer
 * to `?engine=semantic` depend on the build: rebuild with `--features oracle`, bindgen to a
 * ★different★ out-dir (the release .wasm is overwritten in place), and run again. This file
 * reads `oracle_enabled` off the pkg and branches; passing only one flavour witnesses half
 * the product.
 *
 * ★The pkg is the **`--target web`** build — the same shape GitHub Pages ships — so the
 * witness is not testing a Node-only flavour of the module. Only one thing is shimmed:
 * `main.js` calls `init()` with no arguments, which in a browser means "fetch the .wasm
 * next to me"; Node has no fetchable URL for that, so the staged `pkg/sabotage_wasm.js`
 * is three lines that hand the same init the bytes of the same file (via the build's own
 * `initSync`). Everything else runs as shipped.
 *
 * Why this can stand in for a browser: the host touches the DOM through exactly four
 * `getElementById` calls, one `createElement`, one `getContext`, plus `rAF`,
 * `localStorage`, `location` and two window listeners — all stubbed here, and the host
 * is staged **unmodified** (the import lines below pin that the staged host reads the
 * two files this harness thinks it copies, so staging cannot silently fork it).
 *
 * What this deliberately does NOT claim: audio, pointer input and compositing are not
 * exercised (no AudioContext exists, so `initAudio` returns early — the same path a
 * browser with audio blocked takes), and pixel equality between cores is not this
 * witness's job — that is the Rust witness
 * `crates/frontends/sabotage-wasm/tests/domain.rs`.
 */
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const WEB = resolve(HERE, "..");
const BUILD = resolve(process.argv[2] || "/tmp/sabweb/pkg");
const REAL_JS = "sabotage_wasm_real.js";
const REAL_WASM = "sabotage_wasm_real_bg.wasm";
for (const f of ["sabotage_wasm.js", "sabotage_wasm_bg.wasm"]) {
  if (!existsSync(join(BUILD, f))) {
    console.error(`no --target web build at ${BUILD} — see the two build commands in this header`);
    process.exit(2);
  }
}

/* ------------------------------------------------------------------- staging */

const stage = join(BUILD, "..", "stage");
mkdirSync(join(stage, "pkg"), { recursive: true });
for (const file of ["main.js", "engine.js"]) {
  copyFileSync(join(WEB, file), join(stage, file));
}
copyFileSync(join(BUILD, "sabotage_wasm.js"), join(stage, "pkg", REAL_JS));
copyFileSync(join(BUILD, "sabotage_wasm_bg.wasm"), join(stage, "pkg", REAL_WASM));
writeFileSync(
  join(stage, "pkg", "sabotage_wasm.js"),
  `/* harness shim, not shipped: hand the web build's own initSync the bytes of the\n` +
    `   * same .wasm, because main.js's bare init() would otherwise fetch a URL Node has. */\n` +
    `import { readFileSync } from "node:fs";\n` +
    `import { fileURLToPath } from "node:url";\n` +
    `import { initSync, SabotageWasm, version } from "./${REAL_JS}";\n` +
    `export { SabotageWasm, version };\n` +
    `export default function init() {\n` +
    `  return initSync({ module: readFileSync(fileURLToPath(new URL("./${REAL_WASM}", import.meta.url))) });\n` +
    `}\n`,
);

const hostSource = readFileSync(join(WEB, "main.js"), "utf8");
assert.ok(
  hostSource.includes('from "./pkg/sabotage_wasm.js"'),
  "main.js must import the core from ./pkg — this harness stages nothing else",
);
assert.ok(
  hostSource.includes('from "./engine.js"'),
  "main.js must get its core choice from engine.js",
);

const pkg = await import(pathToFileURL(join(stage, "pkg", "sabotage_wasm.js")).href);
assert.equal(typeof pkg.SabotageWasm, "function", "this build does not export SabotageWasm");
assert.equal(
  typeof pkg.SabotageWasm.domain,
  "function",
  `the build at ${BUILD} predates 【P204a】 (no domain core) — rebuild it; there is nothing to witness`,
);
/* ★【P338a】Which flavour is this? The crate's `oracle` feature decides whether the module
 * links a 6502 and a bus at all, and `oracle_enabled` is exactly what the shipped host asks
 * — so the witness asks the same question instead of assuming one answer, and the two arms
 * below branch on this value. Hardcoding it would make one of them a tautology. A pkg built
 * before 【P337a】 exports neither the probe nor a machine, so for `main.js` "missing" still
 * means "available"; this harness always builds a fresh pkg, so here it demands the probe. */
assert.equal(
  typeof pkg.SabotageWasm.oracle_enabled,
  "function",
  `the build at ${BUILD} predates 【P337a】 (no oracle_enabled probe) — rebuild it`,
);
/* Reading the probe needs an ★initialized★ module, and nothing initializes until the first
 * host boot — so ask lazily and remember the answer. Both arms that branch on it run after
 * `armDefault` has booted the host. */
let flavourCache = null;
const flavour = () => (flavourCache ??= pkg.SabotageWasm.oracle_enabled());

/* ------------------------------------------------------------------ DOM stubs */

function makeDom(search) {
  const map = new Map();
  const storage = {
    getItem: (k) => (map.has(k) ? map.get(k) : null),
    setItem: (k, v) => map.set(k, String(v)),
  };
  const painted = { data: null, count: 0, hash: 0 };
  const ctx = {
    imageSmoothingEnabled: false,
    putImageData(img) {
      painted.data = img.data;
      painted.count += 1;
      let h = 2166136261;
      for (let i = 0; i < img.data.length; i += 997) {
        h = (h ^ img.data[i]) * 16777619;
      }
      painted.hash = h >>> 0;
    },
    drawImage() {},
  };
  const canvas = {
    width: 0,
    height: 0,
    style: {},
    getContext: () => ctx,
    addEventListener() {},
    getBoundingClientRect: () => ({ left: 0, top: 0, width: 280, height: 192 }),
    setPointerCapture() {},
  };
  const els = {
    screen: canvas,
    status: { textContent: "" },
    hud: { textContent: "" },
    rom: { files: null, addEventListener() {} },
  };
  const win = {
    listeners: {},
    addEventListener(type, fn) {
      (win.listeners[type] ||= []).push(fn);
    },
    fire(type, event) {
      for (const fn of win.listeners[type] || []) fn(event);
    },
  };
  const dom = { search, frames: [], clock: 0, els, painted, storage, win };
  globalThis.document = { getElementById: (id) => els[id] || null, createElement: () => canvas };
  globalThis.window = win;
  globalThis.location = { search };
  globalThis.localStorage = storage;
  globalThis.requestAnimationFrame = (fn) => dom.frames.push(fn);
  globalThis.ImageData = class {
    constructor(data, width, height) {
      this.data = data;
      this.width = width;
      this.height = height;
    }
  };
  return dom;
}

/** Advance wall time in 16.7 ms ticks, running whatever rAF callbacks are queued. Only
 * the current scenario's queue is ever pumped, so earlier boots stay asleep. */
function pump(dom, ticks, ms = 16.7) {
  for (let i = 0; i < ticks; i++) {
    const due = dom.frames.splice(0, dom.frames.length);
    dom.clock += ms;
    for (const fn of due) fn(dom.clock);
  }
}

const press = (dom, key) => dom.win.fire("keydown", { key, preventDefault() {} });
const release = (dom, key) => dom.win.fire("keyup", { key, preventDefault() {} });

function litPixels(painted) {
  const d = painted.data;
  if (!d) return 0;
  let lit = 0;
  for (let i = 0; i < d.length; i += 4) if (d[i] | d[i + 1] | d[i + 2]) lit += 1;
  return lit;
}

let boots = 0;
async function boot(search) {
  const dom = makeDom(search);
  // A fresh specifier per boot: the host keeps its state in module scope and Node
  // caches modules by specifier.
  await import(`${pathToFileURL(join(stage, "main.js")).href}?boot=${(boots += 1)}`);
  for (let i = 0; i < 400 && !dom.win.__sabotage; i += 1) {
    await new Promise((r) => setImmediate(r));
  }
  assert.ok(dom.win.__sabotage, `the host never finished booting with ${search}`);
  pump(dom, 1);
  return dom;
}

/* ---------------------------------------------------------------------- arms */

/** The default page: no `?engine=` word. ★【P275a】The default flipped: the shipped
 * page rides the **domain** core, and the status line names it. The notice slot must
 * stay empty — a core the user did not ask about owes them no explanation. Tooth:
 * flip the default branch of engine.js back and this arm goes red on the engine word. */
async function armDefault() {
  const dom = await boot("?debug");
  const s = () => dom.win.__sabotage.stats();
  assert.equal(s().engine, "domain", "the shipped default is the domain core");
  assert.equal(s().waiting, true, "the title waits for a key on every core");
  assert.ok(
    dom.els.status.textContent.includes("domain core (no emulator)"),
    dom.els.status.textContent,
  );
  assert.ok(!dom.els.status.textContent.includes("—"), `unexpected notice: ${dom.els.status.textContent}`);
  assert.ok(litPixels(dom.painted) > 0, "the title page must light up pixels through the host");
  press(dom, "y");
  release(dom, "y");
  pump(dom, 90);
  assert.equal(s().waiting, false, "the domain core must leave the key loop");
  assert.ok(s().cycles > 0, "the domain clock ticks in nominal frames");
  assert.equal(s().cycles % 47700, 0, "a domain clock advances in whole nominal frames");
  console.log("  arm default        : domain · title lit · started");
}

/** ★【P341a】The ride this host produces, as numbers rather than as a log line. Frozen
 * here because CI runs this file on both flavours (`.github/workflows/rust.yml`, the two
 * `Web host witness` steps), so from now on the reading has a resident witness instead of
 * a chat transcript. `strobes` is the tally `main.js` accumulates across 900 pumps, and
 * `frames` is 900 pumps converted to nominal frames — both are deterministic because a
 * pump advances a fixed amount of core. */
const RIDE_READINGS = {
  titleLit: 14359,
  frames: 323,
  hiResLit: 1499,
  strobes: 7058,
  /** `?engine=semantic` asked of each flavour: what 90 pumps ride, in that flavour's own
   * clock. The machine core counts bus cycles, the emulator-free one nominal frames. */
  oracleAskCycles: { oracle: 2402956, plain: 1574100 },
};

/** ★The new arm: `?engine=domain` really rides the emulator-free core through the
 * browser API, and the status line says what that core cannot answer. */
async function armDomain() {
  const dom = await boot("?debug&engine=domain");
  const s = () => dom.win.__sabotage.stats();
  const status = dom.els.status.textContent;
  assert.equal(s().engine, "domain", "?engine=domain must pick the domain core");
  assert.ok(status.includes("no 6502") && status.includes("nominal") && status.includes("speaker"), status);
  const titleLit = litPixels(dom.painted);
  const titleHash = dom.painted.hash;
  assert.ok(titleLit > 0, "★the title text page must reach the canvas on the domain core too");
  // ★【P212a】Zero here is a statement about the **title**, not about the core: the title
  // rides no frame body, so there is nothing to count. The old witness read the same zero
  // as proof that the domain core "is structurally empty"; the core has had a stream since
  // 【P212a】, and the arm below is what proves it.
  assert.equal(s().spkr, 0, "a title that rides no frame body owes no strobe count");

  press(dom, "y");
  release(dom, "y");
  pump(dom, 900);
  assert.equal(s().waiting, false, "★the host's start keystroke must open a life on the domain core");
  const cycles = s().cycles;
  assert.ok(cycles > 0);
  assert.equal(cycles % 47700, 0, "a domain clock advances in whole nominal frames");
  const hiResLit = litPixels(dom.painted);
  assert.ok(hiResLit > 0, "★the domain's own HIRES page must reach the canvas");
  assert.notEqual(dom.painted.hash, titleHash, "playing must not still be showing the title picture");
  // ★【P212a】The point of this arm: with no emulator under the canvas the host still hears
  // the core. `spkr` is the count `main.js` accumulates from `spkr_toggle_count()` across
  // its pumps, so a non-zero number here means the whole chain works — session → backend →
  // browser API → host. It also means `pumpAudio` did not stall on a stream whose positions
  // are nominal frame boundaries instead of bus cycles (it drains every pump, so a stream
  // the host could not consume would show up as a number that never stops growing while the
  // audio buffer stayed empty). Tooth: drop the tally in `DomainBackend::ride_frame` and
  // this goes back to zero.
  const strobes = s().spkr;
  assert.ok(
    strobes > 0,
    "★the domain core must hand the host the strobe counts its frames cost (heard " +
      `${strobes} across ${cycles / 47700} ridden frames)`,
  );
  // Runaway check, and the ceiling is the model's own type rather than a pretty number:
  // `FrameSound` adds two `make_sounds` calls (nine reads each, $6CB8 runs X = 9..=1) to one
  // u8 rotor count, so a frame can cost at most 273. Measured reality is far quieter — the
  // Rust witness's busiest frame cost 49 — which is exactly why this catches a host that
  // republished the same frame over and over instead of pretending to know the average.
  assert.ok(
    strobes <= (cycles / 47700) * 273,
    `${strobes} strobes over ${cycles / 47700} ridden frames is past what the model can cost ` +
      "(2 x 9 reads + a u8 rotor count per frame) — the same frame is being counted again",
  );
  assert.match(dom.els.hud.textContent, /score \d+ · high \d+/, dom.els.hud.textContent);
  // ★【P340a】shape only, and knowingly so — this ride never fires, so the number here
  // is 0 either way. The live scoreboard is `armScore`'s job.

  press(dom, "r");
  pump(dom, 2);
  assert.equal(s().engine, "domain", "R rebuilds on the same core; it does not switch cores");
  assert.equal(s().waiting, true, "R goes back to the title");
  assert.ok(litPixels(dom.painted) > 0, "the rebuilt title must draw again");
  // ★【P341a】These four numbers used to exist only in whatever log the last run printed.
  // Pinning them costs nothing (this file already runs in CI, in both `Web host witness`
  // steps) and it means a drift in what the host actually draws/hears through the browser
  // API is now a red build instead of a diff nobody kept. Readings below were taken on
  // three pkgs that answer identically: the local default build, the local `oracle` build,
  // and the one GitHub Pages ships (a CI build, bound by a different rustc).
  assert.equal(titleLit, RIDE_READINGS.titleLit, "how many pixels the title page draws");
  assert.equal(cycles / 47700, RIDE_READINGS.frames, "how many nominal frames 900 pumps ride");
  assert.equal(hiResLit, RIDE_READINGS.hiResLit, "how many pixels the played HIRES page draws");
  assert.equal(strobes, RIDE_READINGS.strobes, "how many speaker strobes the host heard");
  console.log(
    `  arm domain         : domain · title lit ${titleLit} · rode ${cycles / 47700} frames · ` +
      `hires lit ${hiResLit} · heard ${strobes} strobes`,
  );
}

/** ★【P340a】A score the witness can actually read. Every arm above rode a life that
 * never pulled the trigger, so the HUD only ever printed `score 0` and the `score \d+`
 * match in `armDomain` could not tell a live scoreboard from a painted constant — the
 * gap 【P336a】..【P339a】 each carried as 「得分样本恒 0」. This arm fires on a fixed
 * cadence and asks for the two rules the ROM implements — ★a downed flier pays five,
 * a round costs one★ (`increase_score`/`$5BB8` and `reduce_score`/`$5BE6`) — plus the
 * HUD repeating the core's own number on ★every★ pump, not merely matching a shape.
 *
 * When the pkg links both cores they ride ★the same script★: the ★rules★ come out equal
 * (+5 up, −1 down) while the ★frames★ differ (first kill at pump 261 nominal frames vs
 * 286 bus cycles) — the first score-bearing cross-core reading this host has produced.
 * Every number below is a reading of this deterministic run, not an estimate: `main.js`
 * advances a fixed amount of core per pump, so the same script must reproduce them on
 * any pkg — including the one GitHub Pages ships (that is the `arm score (domain)` row
 * of 【P340b】's hosted reading, which came out byte-for-byte equal to the local build).
 *
 * Tooth: freeze the HUD to a constant in `main.js` and the per-pump agreement goes red;
 * stop forwarding the fire key and the first kill never happens.
 */
const SCORE_PUMPS = 1400;
/// What one downed flier adds, and what one round costs. Pinned as a rule, checked on
/// ★every★ transition — not just as a total a compensating pair of errors could fake.
const SCORE_KILL_PAYS = 5;
const SCORE_SHOT_COSTS = 1;
/** The ride, measured: which pump the first kill lands on, how many kills and rounds the
 * script produces, the highest score it shows and where, and where it ends. */
const SCORE_SCRIPT = {
  domain: { firstKill: 261, kills: 9, costs: 41, max: 6, maxAt: 792, final: 4 },
  semantic: { firstKill: 286, kills: 9, costs: 45, max: 8, maxAt: 431, final: 0 },
};

async function armScore() {
  const engines = ["domain"];
  if (flavour()) engines.push("semantic");
  for (const engine of engines) {
    const want = SCORE_SCRIPT[engine];
    const dom = await boot(`?debug&engine=${engine}`);
    const s = () => dom.win.__sabotage.stats();
    assert.equal(s().engine, engine, `?engine=${engine} must be answered by that core`);
    press(dom, "y");
    release(dom, "y");
    pump(dom, 10);
    assert.equal(s().score, 0, "a fresh life opens at zero");
    let last = 0;
    let kills = 0;
    let costs = 0;
    let max = 0;
    let maxAt = -1;
    let firstKill = -1;
    let hudMismatches = 0;
    let keyLoops = 0;
    for (let i = 0; i < SCORE_PUMPS; i += 1) {
      if (i % 7 < 3) press(dom, " ");
      else release(dom, " ");
      pump(dom, 1);
      const score = s().score;
      const hud = /^score (\d+) · high (\d+)$/.exec(dom.els.hud.textContent);
      if (!hud || Number(hud[1]) !== score || Number(hud[2]) !== s().highScore) hudMismatches += 1;
      if (s().waiting) keyLoops += 1;
      if (score !== last) {
        const delta = score - last;
        if (delta > 0) {
          assert.equal(delta, SCORE_KILL_PAYS, `pump ${i}: a downed flier must pay exactly ${SCORE_KILL_PAYS}, got ${delta}`);
          kills += 1;
          if (firstKill < 0) firstKill = i;
        } else {
          assert.equal(-delta, SCORE_SHOT_COSTS, `pump ${i}: a round must cost exactly ${SCORE_SHOT_COSTS}, got ${-delta}`);
          costs += 1;
        }
        if (score > max) {
          max = score;
          maxAt = i;
        }
        last = score;
      }
    }
    assert.equal(hudMismatches, 0, `★the HUD must print the core's own score on every pump (${hudMismatches} pumps did not)`);
    assert.equal(keyLoops, 0, "this script must stay inside one life, or the numbers below describe something else");
    assert.equal(firstKill, want.firstKill, "which pump the first downed flier lands on");
    assert.equal(kills, want.kills, "how many fliers the script downed");
    assert.equal(costs, want.costs, "how many rounds it paid for");
    assert.equal(max, want.max, "the highest score the HUD ever showed");
    assert.equal(maxAt, want.maxAt, "and the pump it was reached on");
    assert.equal(s().score, want.final, "the score the ride ends on");
    console.log(
      `  arm score (${engine.padEnd(8)}) : +${SCORE_KILL_PAYS} at pump ${firstKill} · ` +
        `${kills} kills / ${costs} rounds · max ${max} @${maxAt} · HUD agreed all ${SCORE_PUMPS} pumps`,
    );
  }
}

/** ★【P341a】The bridge 盲131 said was missing. `armScore` never loses a life — it pins
 * `keyLoops === 0` on purpose, so that its numbers describe one life — and as a
 * consequence `high_score` stayed 0 for all 1,400 pumps: the HUD column was only ever
 * checked to equal `stats().highScore`, which is a tautology while both are 0. Nothing on
 * the host side proved the thing the ROM does at `$5C4x`-style crash time and what the
 * Rust side already witnesses (`promote_high_score`): ★that a life ending with points on
 * the board raises the high score, that the HUD says so, and that the raised number rides
 * across the host's own restart★.
 *
 * The shape: ride `armScore`'s own fire script up to the pump where that ride peaks, then
 * put the trigger down. Rounds already in the air keep landing, so the board climbs to the
 * ride's own maximum and sits there — then the player stops shooting and something eventually
 * shoots back. The death is worth pinning ★because★ it carries the ride's max, so the
 * promotion is checked against `SCORE_SCRIPT[engine].max` rather than against itself.
 *
 * Measured, and identical on the local default build, the local `oracle` build and the pkg
 * GitHub Pages ships: domain dies on pump 2637 and the machine core on pump 1946; on that
 * same pump `high_score` goes 0→6 / 0→8, and on both cores the number it lands on is the
 * peak `SCORE_SCRIPT` recorded for that ride.
 *
 * Tooth: promote on the crash frame only when the board is 0 (or never) and the single
 * promotion is missing; drop the HUD's `high` field and the death-time HUD line goes red;
 * re-zero `high` on restart and the last assertion goes red.
 */
const HIGH_DEATH_CAP = 6000;
/** Measured on three pkgs that agree byte-for-byte about this ride — the local default
 * build, the local `oracle` build, and the one GitHub Pages ships: the domain core dies on
 * pump 2637 with 6 on the board, the machine core on pump 1946 with 8. `high` is the value
 * the crash leaves behind, which is ★the same number★ `SCORE_SCRIPT` says that ride peaked
 * at — the two tables check each other. */
const HIGH_DEATH = {
  domain: { deathPump: 2637, high: 6 },
  semantic: { deathPump: 1946, high: 8 },
};

async function armHighScore() {
  const engines = ["domain"];
  if (flavour()) engines.push("semantic");
  for (const engine of engines) {
    const want = HIGH_DEATH[engine];
    const script = SCORE_SCRIPT[engine];
    const dom = await boot(`?debug&engine=${engine}`);
    const s = () => dom.win.__sabotage.stats();
    assert.equal(s().engine, engine, `?engine=${engine} must be answered by that core`);
    press(dom, "y");
    release(dom, "y");
    pump(dom, 10);
    assert.equal(s().score, 0, "a fresh life opens at zero");
    assert.equal(s().highScore, 0, "a fresh page has not seen a scored life end yet");
    for (let i = 0; i < script.maxAt; i += 1) {
      if (i % 7 < 3) press(dom, " ");
      else release(dom, " ");
      pump(dom, 1);
      assert.equal(s().highScore, 0, `pump ${i}: nobody has died yet, so nothing may be promoted`);
      assert.equal(s().waiting, false, `pump ${i}: this ride must still be inside its first life`);
    }
    release(dom, " ");
    const promotions = [];
    let deathPump = -1;
    for (let i = script.maxAt; i < HIGH_DEATH_CAP; i += 1) {
      const before = s().highScore;
      pump(dom, 1);
      const after = s().highScore;
      if (after !== before) promotions.push({ at: i, from: before, to: after });
      // Trigger down, nothing in the air any more: the board the ride peaked at has to sit
      // still until the crash takes it. A core that bled points while idle, or paid out for
      // shots nobody fired, would go red here rather than in the total.
      assert.equal(
        s().score,
        script.max,
        `pump ${i}: with the trigger down the board must hold the peak it reached (${script.max})`,
      );
      if (s().waiting) {
        deathPump = i;
        break;
      }
    }
    assert.ok(
      deathPump >= 0,
      `putting the trigger down must end the life within ${HIGH_DEATH_CAP} pumps`,
    );
    assert.equal(deathPump, want.deathPump, "which pump the life ends on");
    assert.equal(
      promotions.length,
      1,
      `★the high score must be promoted exactly once, saw ${JSON.stringify(promotions)}`,
    );
    const promo = promotions[0];
    assert.equal(promo.from, 0, "and it is the first promotion this page has ever done");
    assert.equal(promo.to, want.high, "what the high score becomes");
    assert.equal(
      promo.at,
      deathPump,
      "the promotion becomes visible on the same pump the key loop opens on — one pump is as " +
        "fine a slice as the host can see, so this arm does NOT claim crash-before-promote; " +
        "that order is witnessed Rust-side (promote_high_score), and 盲134 says so",
    );
    const board = s().score;
    assert.ok(
      board > 0,
      `★the death has to carry points or this arm proves nothing — board was ${board}`,
    );
    assert.equal(
      board,
      script.max,
      `★the board a life dies on is the very peak armScore measured for this core (${script.max})★`,
    );
    assert.equal(promo.to, board, "★the high score becomes exactly the points on the board★");
    assert.equal(
      dom.els.hud.textContent,
      `score ${board} · high ${promo.to}`,
      `at the key loop the HUD must show both: ${dom.els.hud.textContent}`,
    );
    press(dom, "y");
    release(dom, "y");
    pump(dom, 60);
    assert.equal(s().waiting, false, "the key loop must take a fresh life from the host");
    assert.equal(s().score, 0, "a new life opens at zero");
    assert.equal(s().highScore, promo.to, "★the promoted high rides across the host's restart★");
    assert.equal(
      dom.els.hud.textContent,
      `score 0 · high ${promo.to}`,
      `and the HUD keeps saying it: ${dom.els.hud.textContent}`,
    );
    console.log(
      `  arm high score (${engine.padEnd(8)}): board ${board} at death pump ${deathPump} · ` +
        `high ${promo.from}->${promo.to} at pump ${promo.at} · new life HUD "${dom.els.hud.textContent}"`,
    );
  }
}

/** A `pkg/` built before 【P204a】 exports no `domain` constructor. Without the
 * capability probe `newGame()` throws and the page is a black canvas; with it the page
 * boots the semantic core and says what is missing. Tooth: replace the probe in
 * `main.js` with an unconditional `SabotageWasm.domain()` and this arm throws.
 * ★【P275a】Both request shapes fall back: the explicit `?engine=domain` ask (the
 * old arm) **and** the default itself — the flip must not turn a stale pkg into a
 * dead page. */
async function armStalePkg() {
  const real = pkg.SabotageWasm.domain;
  delete pkg.SabotageWasm.domain;
  try {
    if (flavour()) {

      const dom = await boot("?debug&engine=domain");
      const s = () => dom.win.__sabotage.stats();
      assert.equal(s().engine, "semantic", "★a stale pkg must fall back, not crash");
      assert.ok(dom.els.status.textContent.includes("SabotageWasm.domain"), dom.els.status.textContent);
      assert.ok(litPixels(dom.painted) > 0, "the fallback must still draw a title");
      press(dom, "y");
      release(dom, "y");
      pump(dom, 90);
      assert.equal(s().waiting, false, "the fallback must still be playable");
      // ★【P275a】The default with no `?engine=` word falls back the same way, and
      // says so: the notice names the missing constructor and the core it substituted.
      const def = await boot("?debug");
      const ds = () => def.win.__sabotage.stats();
      assert.equal(ds().engine, "semantic", "★the default must fall back on a stale pkg, not crash");
      assert.ok(
        def.els.status.textContent.includes("SabotageWasm.domain"),
        def.els.status.textContent,
      );
      assert.ok(litPixels(def.painted) > 0, "the default fallback must still draw a title");
      press(def, "y");
      release(def, "y");
      pump(def, 90);
      assert.equal(ds().waiting, false, "the default fallback must still be playable");
      console.log(
        "  arm stale pkg      : asked+default fell back to semantic, notices shown, playable",
      );
    } else {
      // ★【P338a】This flavour has no machine to fall back TO. `SabotageWasm.semantic` is
      // exported but its constructor refuses, and a pkg that also lacks `domain` — which is
      // what deleting the export simulates — holds ★no★ core at all. Before 【P338a】 that
      // exception escaped the boot IIFE: the page was a black canvas and this harness died
      // on an uncaught error right here. The refusal must be readable and the page must stay
      // up, because "no core" is a fact the user can act on (rebuild with the feature).
      for (const search of ["?debug&engine=domain", "?debug"]) {
        const dom = await boot(search);
        const status = dom.els.status.textContent;
        assert.ok(status.includes("no core available"), `must refuse visibly, not crash: ${status}`);
        assert.ok(status.includes("oracle"), `the refusal must name the missing feature: ${status}`);
        assert.equal(dom.win.__sabotage.stats().cycles, 0, "nothing may ride a core that does not exist");
        assert.equal(litPixels(dom.painted), 0, "a refusal draws no pixels");
      }
      console.log("  arm stale pkg      : no domain + no oracle -> visible refusal, page stays up");
    }
  } finally {
    pkg.SabotageWasm.domain = real;
  }
}

/** A typo must not silently become a different core: ★【P275a】it falls back to the
 * **default** (now the domain core), visibly. */
async function armTypo() {
  const dom = await boot("?debug&engine=domian");
  assert.equal(dom.win.__sabotage.stats().engine, "domain");
  assert.ok(dom.els.status.textContent.includes("unknown ?engine="), dom.els.status.textContent);
  console.log("  arm typo           : domain + visible notice");
}

/** ★【P338a】`?engine=semantic` is the one request whose honest answer depends on the ★build★:
 * with the crate's `oracle` feature it is the zero-ROM machine core; without it the module
 * links no 6502 and no bus, so the host must say out loud that it rides the domain core
 * instead. This arm is what 【P337a】 left as 盲118 — the `hasOracle` probe in `main.js` ran
 * in production with no automated witness at all. Tooth: pin `hasOracle` to `true` in
 * `main.js` and the default-flavour run goes red on the notice; let `engine.js` answer the
 * machine ask with the domain core and the oracle-flavour run goes red on the engine word. */
async function armOracleAsk() {
  const dom = await boot("?debug&engine=semantic");
  const s = () => dom.win.__sabotage.stats();
  const status = dom.els.status.textContent;
  assert.ok(s().waiting, "the title waits for a key whichever answer this pkg gives");
  assert.ok(litPixels(dom.painted) > 0, "the title must reach the canvas either way");
  press(dom, "y");
  release(dom, "y");
  pump(dom, 90);
  assert.equal(s().waiting, false, "whatever the page answered, it must be playable");
  assert.ok(s().cycles > 0, "riding a life must advance the core clock");
  if (flavour()) {
    assert.equal(
      s().engine,
      "semantic",
      "★a pkg that links a machine must answer a machine ask with the machine",
    );
    assert.ok(!status.includes("—"), `an answered request owes the user no notice: ${status}`);
    assert.equal(
      s().cycles,
      RIDE_READINGS.oracleAskCycles.oracle,
      "bus cycles 90 pumps ride through the machine core",
    );
    console.log(
      `  arm oracle ask     : semantic · rode ${s().cycles} bus cycles · no notice (pkg has oracle)`,
    );
  } else {
    assert.equal(
      s().engine,
      "domain",
      "★a pkg built without `oracle` must degrade visibly, never silently, never crash",
    );
    assert.ok(status.includes("oracle"), `the notice must name the missing feature: ${status}`);
    assert.ok(
      status.includes("domain core"),
      `the notice must say what it rides instead: ${status}`,
    );
    assert.equal(
      s().cycles,
      RIDE_READINGS.oracleAskCycles.plain,
      "nominal cycles 90 pumps ride after visibly degrading",
    );
    console.log(
      `  arm oracle ask     : asked semantic -> domain + visible oracle notice · rode ` +
        `${s().cycles} nominal cycles (pkg lacks oracle)`,
    );
  }
}

for (const arm of [armDefault, armDomain, armOracleAsk, armScore, armHighScore, armStalePkg, armTypo]) {
  await arm();
}
console.log("web host core choice: PASS");
