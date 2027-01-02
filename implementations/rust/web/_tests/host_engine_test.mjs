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
 * browser with audio blocked takes). ★【P342a】refines the last caveat rather than
 * removing it★: `armCrossCore` compares the two cores' painted frames byte-for-byte and
 * pins what that found — the ★title page★ is the same bytes on both cores, the ★playing
 * picture★ is not (byte-different from the second painted frame on). Play-segment pixel
 * equivalence between cores stays the job of the Rust witness
 * `crates/frontends/sabotage-wasm/tests/domain.rs`; this host only witnesses that the
 * divergence is visible through the shipped page.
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
  const painted = { data: null, prevData: null, count: 0, hash: 0 };
  const ctx = {
    imageSmoothingEnabled: false,
    putImageData(img) {
      /* ★【P345a】The frame before this one, for free: `main.js:145` allocates a fresh
       * `Uint8ClampedArray` inside a fresh `ImageData` on every paint, so holding the
       * previous reference is enough to compare two consecutive frames byte-for-byte
       * without copying 215,040 bytes a pump. Only `armCrossScreen` reads it. */
      painted.prevData = painted.data;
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
  /* ★【P342a】The stub set is a value now, not just a side effect. `main.js` captures the
   * DOM handles once at module scope (`main.js:15..23`) but re-reads the ★global★
   * `requestAnimationFrame` on every frame (`main.js:221`), so a second boot steals the
   * first boot's next frame. 【P339a】's bug was a fixture reaching the wrong directory;
   * this is its twin — a fixture leaving the wrong globals behind. Saving the set on the
   * dom is what lets `pumpIn` hand a pump back to the host it belongs to. */
  dom.stub = {
    document: { getElementById: (id) => els[id] || null, createElement: () => canvas },
    window: win,
    location: { search },
    localStorage: storage,
    requestAnimationFrame: (fn) => dom.frames.push(fn),
  };
  Object.assign(globalThis, dom.stub);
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

/** Pump ★this★ dom while ★its own★ stub set is the global one, then put back what was
 * there. Only `armCrossCore` needs it: every other arm has one live host, so whichever
 * globals `boot` left behind already belong to it. */
function pumpIn(dom, ticks, ms = 16.7) {
  const saved = {};
  for (const key of Object.keys(dom.stub)) saved[key] = globalThis[key];
  Object.assign(globalThis, dom.stub);
  try {
    pump(dom, ticks, ms);
  } finally {
    Object.assign(globalThis, saved);
  }
}

/** Where two painted frames stop being the same file of pixels; -1 when identical, -2
 * when not even comparable. ★【P342a】This is what a pixel claim has to use here★:
 * `painted.hash` samples 216 bytes out of 215,040 and called 1,034 different frames
 * "equal" (the `arm cross core` row reports the count every run). */
function firstByteDiff(x, y) {
  if (!x || !y || x.length !== y.length) return -2;
  for (let i = 0; i < x.length; i += 1) if (x[i] !== y[i]) return i;
  return -1;
}

const press = (dom, key) => dom.win.fire("keydown", { key, preventDefault() {} });
const release = (dom, key) => dom.win.fire("keyup", { key, preventDefault() {} });

function litPixels(painted) {
  return litOfFrame(painted.data);
}

/** 【P345a】The same count for a bare frame buffer, which is what a retained frame is. */
function litOfFrame(d) {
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
  /* 盲159 邻格【P360a】— this arm answered with bare `assert` calls: the first red threw
   * on the spot and the other faces of the same arm were never walked. Reads stay outside
   * the book and each assert gets its own face, so one red face cannot hand a garbage
   * index to the next one — the weaker shape【P359】left in the host arms. */
  const book = crossLedger("arm default", { unit: "face" });
  const s = () => dom.win.__sabotage.stats();
  book.ask(`default engine word`, () => {
    assert.equal(s().engine, "domain", "the shipped default is the domain core");
  });
  book.ask(`default title waits for a key`, () => {
    assert.equal(s().waiting, true, "the title waits for a key on every core");
  });
  book.ask(`default status names the core`, () => {
    assert.ok(
      dom.els.status.textContent.includes("domain core (no emulator)"),
      dom.els.status.textContent,
    );
  });
  book.ask(`default status owes no notice`, () => {
    assert.ok(!dom.els.status.textContent.includes("—"), `unexpected notice: ${dom.els.status.textContent}`);
  });
  book.ask(`default title lights pixels`, () => {
    assert.ok(litPixels(dom.painted) > 0, "the title page must light up pixels through the host");
  });
  press(dom, "y");
  release(dom, "y");
  pump(dom, 90);
  book.ask(`default leaves the key loop`, () => {
    assert.equal(s().waiting, false, "the domain core must leave the key loop");
  });
  book.ask(`default clock advances`, () => {
    assert.ok(s().cycles > 0, "the domain clock ticks in nominal frames");
  });
  book.ask(`default clock is nominal`, () => {
    assert.equal(s().cycles % 47700, 0, "a domain clock advances in whole nominal frames");
  });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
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
  /* 盲159 邻格【P360a】— this arm answered with bare `assert` calls: the first red threw
   * on the spot and the other faces of the same arm were never walked. Reads stay outside
   * the book and each assert gets its own face, so one red face cannot hand a garbage
   * index to the next one — the weaker shape【P359】left in the host arms. */
  const book = crossLedger("arm domain", { unit: "face" });
  const s = () => dom.win.__sabotage.stats();
  const status = dom.els.status.textContent;
  book.ask(`domain engine word`, () => {
    assert.equal(s().engine, "domain", "?engine=domain must pick the domain core");
  });
  book.ask(`domain status names what it cannot answer`, () => {
    assert.ok(status.includes("no 6502") && status.includes("nominal") && status.includes("speaker"), status);
  });
  const titleLit = litPixels(dom.painted);
  const titleHash = dom.painted.hash;
  book.ask(`domain title lights pixels`, () => {
    assert.ok(titleLit > 0, "★the title text page must reach the canvas on the domain core too");
  });
  // ★【P212a】Zero here is a statement about the **title**, not about the core: the title
  // rides no frame body, so there is nothing to count. The old witness read the same zero
  // as proof that the domain core "is structurally empty"; the core has had a stream since
  // 【P212a】, and the arm below is what proves it.
  book.ask(`domain title owes no strobe`, () => {
    assert.equal(s().spkr, 0, "a title that rides no frame body owes no strobe count");
  });

  press(dom, "y");
  release(dom, "y");
  pump(dom, 900);
  book.ask(`domain keystroke opens a life`, () => {
    assert.equal(s().waiting, false, "★the host's start keystroke must open a life on the domain core");
  });
  const cycles = s().cycles;
  book.ask(`domain clock advances`, () => {
    assert.ok(cycles > 0);
  });
  book.ask(`domain clock is nominal`, () => {
    assert.equal(cycles % 47700, 0, "a domain clock advances in whole nominal frames");
  });
  const hiResLit = litPixels(dom.painted);
  book.ask(`domain HIRES lights pixels`, () => {
    assert.ok(hiResLit > 0, "★the domain's own HIRES page must reach the canvas");
  });
  book.ask(`domain picture changes`, () => {
    assert.notEqual(dom.painted.hash, titleHash, "playing must not still be showing the title picture");
  });
  // ★【P212a】The point of this arm: with no emulator under the canvas the host still hears
  // the core. `spkr` is the count `main.js` accumulates from `spkr_toggle_count()` across
  // its pumps, so a non-zero number here means the whole chain works — session → backend →
  // browser API → host. It also means `pumpAudio` did not stall on a stream whose positions
  // are nominal frame boundaries instead of bus cycles (it drains every pump, so a stream
  // the host could not consume would show up as a number that never stops growing while the
  // audio buffer stayed empty). Tooth: drop the tally in `DomainBackend::ride_frame` and
  // this goes back to zero.
  const strobes = s().spkr;
  book.ask(`domain hears strobes`, () => {
    assert.ok(
      strobes > 0,
      "★the domain core must hand the host the strobe counts its frames cost (heard " +
        `${strobes} across ${cycles / 47700} ridden frames)`,
    );
  });
  // Runaway check, and the ceiling is the model's own type rather than a pretty number:
  // `FrameSound` adds two `make_sounds` calls (nine reads each, $6CB8 runs X = 9..=1) to one
  // u8 rotor count, so a frame can cost at most 273. Measured reality is far quieter — the
  // Rust witness's busiest frame cost 49 — which is exactly why this catches a host that
  // republished the same frame over and over instead of pretending to know the average.
  book.ask(`domain strobes stay bounded`, () => {
    assert.ok(
      strobes <= (cycles / 47700) * 273,
      `${strobes} strobes over ${cycles / 47700} ridden frames is past what the model can cost ` +
        "(2 x 9 reads + a u8 rotor count per frame) — the same frame is being counted again",
    );
  });
  book.ask(`domain HUD shows a scoreboard`, () => {
    assert.match(dom.els.hud.textContent, /score \d+ · high \d+/, dom.els.hud.textContent);
  });
  // ★【P340a】shape only, and knowingly so — this ride never fires, so the number here
  // is 0 either way. The live scoreboard is `armScore`'s job.

  press(dom, "r");
  pump(dom, 2);
  book.ask(`domain R keeps the core`, () => {
    assert.equal(s().engine, "domain", "R rebuilds on the same core; it does not switch cores");
  });
  book.ask(`domain R returns to the title`, () => {
    assert.equal(s().waiting, true, "R goes back to the title");
  });
  book.ask(`domain R redraws the title`, () => {
    assert.ok(litPixels(dom.painted) > 0, "the rebuilt title must draw again");
  });
  // ★【P341a】These four numbers used to exist only in whatever log the last run printed.
  // Pinning them costs nothing (this file already runs in CI, in both `Web host witness`
  // steps) and it means a drift in what the host actually draws/hears through the browser
  // API is now a red build instead of a diff nobody kept. Readings below were taken on
  // three pkgs that answer identically: the local default build, the local `oracle` build,
  // and the one GitHub Pages ships (a CI build, bound by a different rustc).
  book.ask(`domain pinned title pixels`, () => {
    assert.equal(titleLit, RIDE_READINGS.titleLit, "how many pixels the title page draws");
  });
  book.ask(`domain pinned frames`, () => {
    assert.equal(cycles / 47700, RIDE_READINGS.frames, "how many nominal frames 900 pumps ride");
  });
  book.ask(`domain pinned hires pixels`, () => {
    assert.equal(hiResLit, RIDE_READINGS.hiResLit, "how many pixels the played HIRES page draws");
  });
  book.ask(`domain pinned strobes`, () => {
    assert.equal(strobes, RIDE_READINGS.strobes, "how many speaker strobes the host heard");
  });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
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
///
/// ★【P365a】 的作用域自纠★: this is what ★these★ cadences happen to pay, not the whole score
/// table — `ShellTailKind::score_delta()` also carries a `+2` for a parachutist landing, and
/// `SCORE_SCRIPT_E` is the ledger that actually earns one. A legal `+2` dropped into the A~D
/// books below reads red; that is their scope, not the ROM paying one denomination.
const SCORE_KILL_PAYS = 5;
const SCORE_SHOT_COSTS = 1;
/** The ride, measured: which pump the first kill lands on, how many kills and rounds the
 * script produces, the highest score it shows and where, and where it ends. */
const SCORE_SCRIPT = {
  domain: { firstKill: 261, kills: 9, costs: 41, max: 6, maxAt: 792, final: 4 },
  semantic: { firstKill: 286, kills: 9, costs: 45, max: 8, maxAt: 431, final: 0 },
};

/** ★盲136 的第二本账（生命段）【P362a】★ — 从【P340a】起 `armScore` 一生只骑★一种节拍★
 * （`i % 7 < 3`），本臂那本得分账一直就是"这条节拍撞上的那枚东西"＝盲136 那句"换个节拍是
 * 另一本账"此前只是一句照登。本表把节拍换成 `SCORE_CADENCE_B`（六泵里只开一泵火：空档更长、
 * 击杀更稀、峰值更高），仪器与判据一字不改，另立一本账。六枚读数（首杀泵号／击杀／付费／
 * 峰值／峰值泵号／收梢）★逐枚都不等于 A 本★，臂里用 `notEq` 一枚枚钉住；规则货币不变（涨必
 * 恰 +5、落必恰 −1）。两本账并排才是盲136 要的形状：★规则与节拍无关，账与节拍有关★。
 * 下面每一枚数字都是实测，且默认档／oracle 档／线上 pkg 三档各自复现。 */
const SCORE_CADENCE_B = [6, 1];
const SCORE_SCRIPT_B = {
  domain: { firstKill: 242, kills: 4, costs: 20, max: 9, maxAt: 270, final: 0 },
  semantic: { firstKill: 236, kills: 7, costs: 28, max: 11, maxAt: 1099, final: 7 },
};

/** ★盲136 的第三本账（生命段＝★开局相位★）【P363a】★ — 【P362a】 换了节拍，本批换这条表上
 * ★另一枚自由参数★：节拍仍是 `SCORE_CADENCE_B`、窗口仍是 `SCORE_PUMPS`，只在★首扣之前空放
 * `SCORE_PHASE_C` 泵★（`i >= phase` 才让节拍起跑）⇒ 同一枚核、同一把尺子、同一套逐笔规则、
 * 同一枚窗口长度，只有"第一扳机落在第几泵"被挪了一格。实测（`/tmp/p363/mk_probe.py` ⇒
 * `/tmp/p363/probe_oracle.log`，相位 0／1／2 各跑一遍）＝★相位 1 两枚核全净★且六枚读数逐枚
 * 不同于相位 0（A 本）与相位 1 的节拍 B 本 ⇒ 相位配得上第三本账。
 *
 * ★★随本批一起入账的一条硬话（不得读成普适定律）★★：探针里★相位 2★ 出现过 `badPos = 1`＝
 * ★一枚泵里一次涨 `+10`★（两枚同泵击杀被折进同一笔）⇒ "涨必恰 `+5`、落必恰 `−1`" 是★在这张
 * 表钉死的节拍与相位上逐笔成立★的账，★不是恒真命题★。所以下面那枚 `盲136C-single` 面只准
 * 说"第三本账这一枚相位上没有任何一泵付双份"，谁要把这句写成普适规则，就是越口认领。
 * 另注＝`kills` 这枚读数在相位 C 与节拍 B 上★实测相等★（domain 4／semantic 7）＝巧合不是
 * 规律，故此处★不立 `notEq`★（立了就是把巧合当定律），只由两本账各自的表钉住。 */
const SCORE_PHASE_C = 1;
const SCORE_SCRIPT_C = {
  domain: { firstKill: 219, kills: 4, costs: 19, max: 5, maxAt: 219, final: 1 },
  semantic: { firstKill: 217, kills: 7, costs: 29, max: 19, maxAt: 825, final: 6 },
};

/** ★盲136 的下半·第四本账（生命段＝★窗口长度★）【P364a】★ — 【P363a】换了开局相位，本批换
 * 这条表上★第四枚自由参数★：组合仍是 C 本的（`SCORE_CADENCE_B` ＋ `SCORE_PHASE_D`≡相位 1），
 * 只把尺子在★第 1050 泵★掐短。为什么只能往短里换——探针（`/tmp/p364/mk_probe.py` ⇒
 * `/tmp/p364/probe_oracle.log`）实测 semantic 在连续开火的 C 组合下★泵 1415 就死★（窗口账的
 * 命门＝`keyLoops===0`），往长里换到 1620 泵又折出 `badPos=1`＝涨 `+10` ⇒ 长窗口那本账在
 * ★这枚组合★上不存在干净的记法，照登不硬钉。1050 泵是两枚核★都干净★的最短已测检查点：
 * 六枚读数里 firstKill／max／maxAt 与 C 本★结构相等★（同一条骑乘的前缀），`kills` 在
 * semantic 上与 C 本同为 7＝也是结构相等（第七杀在泵 825＜1050）⇒ 这四枚★都不立 notEq★
 * （【P363a】 口径：结构相等与巧合都不许立）；真正把"窗口换了本账"钉住的是★costs 与 final★。
 * 另注＝窗口账与 A／B 两本的 `notEq` 逐枚实测成立（见账内），无一枚靠巧合。 */
const SCORE_PUMPS_D = 1050;
const SCORE_PHASE_D = SCORE_PHASE_C;
const SCORE_SCRIPT_D = {
  domain: { firstKill: 219, kills: 3, costs: 10, max: 5, maxAt: 219, final: 5 },
  semantic: { firstKill: 217, kills: 7, costs: 24, max: 19, maxAt: 825, final: 11 },
};

/** ★盲136 的下半·死亡段也吃相位【P364a】★ — 问＝"死亡段能否也吃相位"，本表是答案：骑的仍是
 * C 本组合，在 C 本自己的峰值泵放下扳机。实测（同一枚探针第二探）＝domain 死在★泵 2344 带 5
 * 分★、semantic 死在★泵 1765 带 19 分★，与 A 死（2637/6、1946/8）和 B 死（3361/9、2289/11）
 * ★四个数逐枚都不同★；bleed=0、晋升恰一次、与开键循环同泵——五条老判据在相位账上一字不差
 * 地重演 ⇒ 死亡段★吃相位★。留下的高分＝C 本峰值（5/19）＝两本账互验，非恒等式。 */
const HIGH_DEATH_D = {
  domain: { deathPump: 2344, high: 5 },
  semantic: { deathPump: 1765, high: 19 },
};

/** ★盲136 的下半·第五本账（生命段＝★面额★）【P365a】★ — A／B／C／D 四本账从【P340a】起把"涨必
 * 恰 `+5`"当规则货币（`SCORE_KILL_PAYS`），别的涨幅一进账本就判红。可域侧的分数表★从来不止一档
 * 面额★：`crates/games/sabotage-domain/src/updates.rs:2305` 的 `ShellTailKind::score_delta()` ＝
 * `ParaChute` `0`／`ParaBody` ★`2`★／`Bomb` `0x19`（BCD ⇒ ★19 分★，不是 25）／`Flier` `5`；伞兵
 * 落地两条腿各带一次 `+2`（同文件 `:1688`／`:1702` `increase_para_score*`，ROM 的 `$4B44`
 * collateral ＋ `$4B61` landing）；每发 `-1`（`:3014` `reduce_score_with_screen(..., 1, 0)`）。
 * 四本账看不见这一档★不是游戏不给★，而是★它们的节拍太密★——稀到伞兵能在同一个生命里落地，`+2`
 * 就从 host 侧挣得到，而这枚 `+2` 放进 A～D 任何一本账里都会当场判红。
 *
 * 实测＝`/tmp/p365/mk_probe4.py` ⇒ `/tmp/p365/probe_scan_oracle.log`（cad ∈ {19,20,22,23,25,27,
 * 29,31,33,35} × phase ∈ {0..5} × 2600 泵，共 120 格）里★唯一★一枚"两枚核全程不进键循环、面额只
 * 出 {+5, +2, -1}、且两枚核各至少一枚 `+2`"的组合＝★相位 0 ＋ 每 27 泵开 1 泵火★；再由
 * `/tmp/p365/mk_probe5.py` ⇒ `/tmp/p365/probe_win_oracle.log` 把同一组合拉到 4200 泵逐点复核：
 * semantic ★泵 3098★ 起进键循环、domain ★泵 4100★ 起进键循环且那泵折出 `-2` ⇒ 窗口不许越过
 * 3098。本批★窗口仍用 `SCORE_PUMPS`★（换的只有节拍与面额，尺子不动 ⇒ 六枚读数可与 A／B／C 逐枚
 * 对拍）。
 *
 * ★★随本批一起入账的一条自纠（也★不得★读成推翻 A～D）★★：A～D 那本 `rule` 的真意是"★在这张表
 * 钉死的节拍／相位／窗口上，逐笔涨幅没有别的值★"，它★没有★说"ROM 只付 +5"——本批就是那句"规则
 * 货币"的作用域被证出来的那一天。照登两条缺口＝★`Bomb` 那档 19 分在扫过的整条带里一次都没出现★
 * （与域侧注释 "the firing ride still never buys it" `updates.rs:995` 同一口径）；`ParaChute`
 * 那档本就是 `0` 分，不该在账上留痕。 */
const SCORE_PARA_PAYS = 2;
const SCORE_CADENCE_E = [27, 1];
const SCORE_PHASE_E = 0;
const SCORE_SCRIPT_E = {
  domain: { first5: 236, first2: 1091, pays5: 3, pays2: 1, costs: 15, max: 7, maxAt: 482, final: 2 },
  semantic: { first5: 1291, first2: 1352, pays5: 1, pays2: 1, costs: 1, max: 7, maxAt: 1352, final: 6 },
};

/* -------------------------------------------------------------------- life opening (盲148) */
/** ★盲148【P347a】★ — 【P346a】 read the opening in `armCrossOrder` only and said so: the other
 * arms fed a fixed `pump(dom, 10)` / `pumpIn(c.dom, 10)` and never counted the pump the key loop
 * stops being answered on, so a host that started a life one pump early or late was witnessed by
 * ★one★ arm's row while the rest of the fixture printed numbers as if nothing had moved. All four
 * of them — `armScore`, `armHighScore`, `armCrossCore`, `armCrossScreen` — open their lives
 * through ★one★ helper against ★one★ table now.
 *
 * Same currency 【P346a】 introduced: how many times that host has run `frame()`. `boot()` feeds
 * one pump to stamp `lastTs` (`main.js:216` returns out of the very first frame for exactly that),
 * so the count starts at `LIFE_BOOT_PUMPS`. The helper pumps ★one at a time★ until the core answers
 * and then tops the opening up to `LIFE_OPEN_PUMPS`, so the scripted cadence after it starts on the
 * pump it always started on: every number pinned past the opening has to come back exactly where
 * the previous batch left it, and if it does not, that is a shift in the product, not in this
 * bookkeeping.
 *
 * ★One table is also one way to fail together★, so the helper asserts the shared table against
 * `CROSS_ORDER`, which is pinned from a different ride on the same two cores. Four arms agreeing
 * with a table is four witnesses only while somebody checks that table.
 *
 * What this still does not claim (照登): ★盲149 (new)★ — the helper opens the ★first★ life of each
 * host only. The handover behind `R`/`y` after a death is met by exactly one reading, the `restart`
 * pump in `armCrossOrder`, and that row is defined as "the pump where `waiting` clears": a host that
 * clears `waiting` on the same pump but hands over ★the wrong sentence★ or a different clock on that
 * pump is witnessed nowhere, because no arm opens a second life through this helper and no arm reads
 * `status` after a death.
 */
const LIFE_BOOT_PUMPS = 1;
const LIFE_OPEN_PUMPS = 10;
/** Measured, not assumed — both cores leave the key loop on the second pump of their own life, and
 * by then their two clocks are ★not★ interchangeable (47,700 nominal cycles vs 872,114 bus ones). */
const LIFE_OPEN = {
  domain: {
    start: 2,
    startCycles: 47700,
    startStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
  },
  semantic: {
    start: 2,
    startCycles: 872114,
    startStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
  },
};

/* ---------------------------------------------------------------- 每核记账（盲153） */
/** ★盲153【P351a】★ — one run of one fang must show ★both★ cores' red faces.
 *
 * The hole was in the witness, not in the product: every cross-core arm walked its cores in source
 * order and let the ★first★ core that went red throw, so one run could only ever show one core.
 * 【P350a】 measured it — the same fang (clamp 120,000→60,000) is red on the domain core
 * (`zeroFrames 5 !== 4`) ★and★ on the semantic core in the opposite direction (`4 !== 5`), but the
 * second face only showed up after the two cores were swapped and the harness re-run. So the
 * per-core half of the fang ledger was an artefact of walk order, and the cross-core fangs of
 * 【P345a】..【P349a】 were never re-walked at all.
 *
 * `crossLedger` asks the same questions and ★books★ the answers instead of throwing through them:
 * every core of the arm is asked, each red is recorded under its own core's name, and only once
 * every core has answered does `flush` let the first red stop the arm — listing every face it
 * collected. It delegates to `assert` rather than re-judging equality, so a claim still means
 * exactly what it meant before 盲153; on a green run `flush` returns silently, so a green arm
 * prints the same bytes it always printed. */
const LEDGERS = [];
/* ★盲158【P358a】★ — the two self-test books that ★really★ fold. The tail reads them too:
 * on a green run every roster arm holds `0/0`, so a pinned string made of zeroes agrees with
 * a counter that never incremented — the columns it pins are the columns it cannot falsify
 * (盲154 in a roster hat). There is no legal way to fold inside a green arm: the first red
 * past the cap still throws, so `flush` never returns and the tail never runs. These two
 * books carry real folded/emitted numbers, so the tail pins those columns on something.
 * They stay out of `LEDGERS` — the wiring witness and the module-wide channel tie count
 * roster arms only, and the self-test rows are subtracted there as `SELFTEST_DETAIL`. */
const FOLD_BOOKS = [];

const FOLD_MARK = "more reds on this core are folded into the tally below";
let LEDGER_DETAIL_EMITTED = 0;
/* ★盲154【P352c】★ — how many detail rows the fold self-test handed out on its own. The channel tie
 * at the end subtracts exactly this, so that check ties a ★non-zero★ number even on a green run — an
 * identity between two zeroes can be weakened without anyone noticing, which is 盲154 again. */
let SELFTEST_DETAIL = 0;

/** ★盲154【P352a】★ — the channel a folded red escapes through. Written as a function that looks
 * `process.stderr` up on every call so the self-test below can hand it a bucket and ★prove★ the
 * rows arrive — a detail channel nobody observes is the same hole wearing a different hat. */
function emitLedgerDetail(arm, index, row) {
  LEDGER_DETAIL_EMITTED += 1;
  const line = `★盲154 folded detail · ${arm} · #${index} · ${row}\n`;
  if (typeof process !== "undefined" && process && process.stderr) {
    process.stderr.write(line);
  } else if (typeof console !== "undefined") {
    console.error(line.trim());
  }
}

/* ★盲157【P357a】★ — a folded red reached the user through ★one★ route: a stderr line, while
 * the arm rows this file prints carried no fold reading at all — that gap is the second half
 * of 盲154 and it is still on the books today. So `flush` says the fold out loud through the
 * ★one★ function below, naming its own arm; the fold self-test pins the exact bytes it
 * produces on a book that folded and its ★silence★ on a book that stayed under the cap.
 * The silence is what keeps the green stdout bytes pinned by【P354a】frozen. */
function foldNotice(arm, folded) {
  if (folded === 0) return "";
  const line = `  arm fold readout   : ${arm} · ${folded} red(s) folded out of the thrown ` +
    `message · full text on the detail channel (盲154)\n`;
  if (typeof process !== "undefined" && process && process.stdout) {
    process.stdout.write(line);
  } else if (typeof console !== "undefined") {
    console.log(line.trimEnd());
  }
  return line;
}

/** ★盲157【P357a】★ — ★one★ builder for ★both★ rosters this file pins: the fold self-test's
 * books, which really do fold, and the tail's roster, which does not on a green run. A shape
 * pinned only on zeroes is 盲154 in a new hat, so both ends read this function and the
 * non-zero half gets exercised at load time. `name:walks/folded/emitted`, sorted. */
const ledgerRoster = (books) => books
  .map((l) => `${l.name()}:${l.walkCount()}/${l.foldedCount()}/${l.emittedCount()}`)
  .sort()
  .join(" ");

function crossLedger(arm, opts = {}) {
  /* ★盲159【P359a】★ — what the key of a book MEANS differs between arms: a cross-core arm books
   * by core, a host-shape arm books by ★face★. The thrown sentence said "per-core claim(s)"
   * whatever the book held, so the two readings were told apart only by a comment. Say the unit. */
  const unit = opts.unit || "core";
  const rows = [];
  const folded = [];
  const tally = new Map();
  let done = false;
  let emittedRows = 0;
  /* ★盲153【P354a】★ — how many whole ★walks★ this ledger ran through `ask`. The wiring witness
   * at the bottom pins the number: a facade nobody calls is decoration, and decoration is exactly
   * how【P351a】shipped `ask` — the claim then held for comparison-level reds only. */
  let walked = 0;
  const CAP = 4;
  const book = (core, claim) => {
    try {
      claim();
    } catch (e) {
      const seen = (tally.get(core) || 0) + 1;
      tally.set(core, seen);
      const row = `${core} :: ${String(e && e.message).replace(/\s+/g, " ").trim()}`;
      if (seen <= CAP) {
        rows.push(row);
      } else {
        /* ★盲154★ — past the cap the message keeps only a marker, so the row itself goes to
         * `folded`: folding may drop a ★line★ from the message, it may not drop a ★red★. */
        folded.push(row);
        if (seen === CAP + 1) {
          rows.push(`${core} :: ${FOLD_MARK}`);
        }
      }
    }
  };
  const ledger = {
    eq: (core, actual, expected, msg) => book(core, () => assert.equal(actual, expected, msg)),
    notEq: (core, actual, expected, msg) => book(core, () => assert.notEqual(actual, expected, msg)),
    ok: (core, value, msg) => book(core, () => assert.ok(value, msg)),
    /** Ask a block of claims about one core. A throw inside it is booked too and the walk moves on
     * to the next core — which is the whole point of the exercise. */
    ask: (core, walk) => {
      walked += 1;
      return book(core, walk);
    },
    /** ★盲156【P356a】★ — which arm this book belongs to; the tail pins the roster by it. */
    name: () => arm,
    /** 盲159【P360a】— the tail's "never flushed" sentence has to say which kind of book it is short of. */
    unitName: () => unit,
    count: () => rows.length,
    walkCount: () => walked,
    /** ★盲154★ — every red this ledger holds, ★including★ the rows `flush` folds out of its message. */
    detail: () => rows.filter((r) => !r.includes(FOLD_MARK)).concat(folded),
    foldedCount: () => folded.length,
    emittedCount: () => emittedRows,
    finished: () => done,
    flush() {
      done = true;
      if (rows.length === 0) return;
      /* ★盲157【P357a】★ — the row the user reads says a fold happened before the
       * stderr line does; folding may thin a message, it may not make a red
       * unmentioned. */
      foldNotice(arm, folded.length);
      /* ★盲155【P355a】★ — the faces this message names are a ★set★, not a trace of the
       * order the cores happened to be walked in, and the sentence a few lines below claims
       * exactly that. 【P354a】's reverse-order probe read the same ★set★ off both runs and a
       * different ★string★ — that leftover was a display artefact, and display artefacts are
       * how one red gets misread as another. So: sort, and the same book says one thing. */
      const cores = [...tally.keys()].sort();
      const shown = rows.slice().sort();
      /* ★盲154★ — the thrown message stays folded so it stays readable; the folded content goes out
       * through stderr here instead of evaporating. That is what makes the cap a ★display★ choice
       * rather than a place a red can hide. */
      folded.forEach((row, i) => {
        emittedRows += 1;
        emitLedgerDetail(arm, CAP + i + 1, row);
      });
      assert.fail(
        `★${rows.length} per-${unit} claim(s) red on ${cores.length} walked ${unit}(s) in ${arm} ` +
          `(${cores.map((k) => `${k} ${tally.get(k)}`).join(" · ")}) — every ${unit} was asked before ` +
          `this line, so no red face depends on the order the ${unit}s happen to be walked in★ (盲153)\n` +
          shown.map((r, i) => `      [${i + 1}] ${r}`).join("\n"),
      );
    },
  };
  if (!opts.scratch) LEDGERS.push(ledger);
  return ledger;
}

/** ★盲153★ — a ledger that swallows reds is worse than one that throws, so the mechanism proves
 * itself at load time: false claims must land in the book, true ones must not, and `flush` must
 * throw when the book is not empty. If this block ever dies, no cross-core reading in this file
 * means anything — which is the message a reader needs first. */
(function selfTestLedger() {
  const probe = crossLedger("ledger self-test", { scratch: true });
  probe.eq("domain", 1, 2, "a false equality must be booked");
  probe.ok("semantic", false, "a false condition must be booked");
  probe.notEq("domain", 2, 2, "a false inequality must be booked");
  probe.eq("domain", 2, 2, "a true equality must NOT be booked");
  probe.ok("semantic", true, "a true condition must NOT be booked");
  assert.equal(
    probe.count(),
    3,
    `★the per-core ledger booked ${probe.count()} claim(s) out of the three false ones it was ` +
      `handed — the two true claims must stay out of the book★`,
  );
  /* ★盲154★ — the cap must fold the ★display★, never the ★content★. Hand one core CAP+2 false
   * claims and demand three things: the message shows only the cap plus a marker, the book still
   * holds every red, and the folded ones are ★readable★ both from `detail()` and from the same
   * stderr channel `flush` uses. If this block ever dies, every "only one core went red" reading in
   * this file is suspect — which is the message a reader needs first. */
  const foldprobe = crossLedger("ledger fold self-test", { scratch: true });
  const OVER = 4 + 2;
  for (let i = 1; i <= OVER; i += 1) {
    foldprobe.eq("domain", i, -i, `folded claim ${i} — booked and must stay readable`);
  }
  assert.equal(
    foldprobe.count(),
    4 + 1,
    `★the folded message must show the 4 display rows plus exactly one marker line — saw ` +
      `${foldprobe.count()} row(s) for ${OVER} reds★ (盲154)`,
  );
  assert.equal(
    foldprobe.detail().length,
    OVER,
    `★a folded ledger still holds all ${OVER} red(s) — the cap folds lines out of the message, not ` +
      `out of the book★ (盲154)`,
  );
  assert.ok(
    foldprobe.detail().some((r) => r.includes("folded claim 6")),
    "★the 5th and later red faces must still be readable by their own text; a folded ledger that " +
      "keeps only a count is exactly 盲154★",
  );
  /* ★盲154【P352b】★ — before `flush` the two counters must ★disagree★ on purpose: `foldedCount`
   * counts what the ★book★ holds, `emittedCount` counts what the ★channel received★. Pinning them
   * apart here is what turns their agreement after `flush` into a cross-check instead of the same
   * number read twice — an accessor that returns the other side's tally dies on this pair. */
  assert.equal(
    foldprobe.emittedCount(),
    0,
    `★nothing may be counted as handed out before flush — the emitted counter already read ` +
      `${foldprobe.emittedCount()} while the channel was still empty★ (盲154)`,
  );
  assert.equal(
    foldprobe.foldedCount(),
    OVER - 4,
    `★the book must hold exactly ${OVER - 4} folded red(s) before flush — saw ` +
      `${foldprobe.foldedCount()}★ (盲154)`,
  );
  /* ★盲157【P357a】★ — the other half of the cap. A book that stays ★at★ the cap folds nothing,
   * and a fold roster containing only a folding book cannot tell an arm that ★hides★ a fold
   * from an arm that ★invents★ one. This book is the zero half, and it flushes through the
   * ★same★ shared channel as the folding one, so its absence from that channel is a claim. */
  const capprobe = crossLedger("ledger cap self-test", { scratch: true });
  for (let cap = 1; cap <= 4; cap += 1) {
    capprobe.eq("semantic", cap, -cap, `within-cap claim ${cap} — shown, never folded`);
  }
  assert.equal(
    capprobe.count(),
    4,
    `★a book sitting exactly on the cap must show all 4 reds and no marker line — saw ` +
      `${capprobe.count()} row(s)★ (盲157)`,
  );
  assert.equal(
    capprobe.foldedCount(),
    0,
    `★nothing may fold below the cap — the cap arm reported ` +
      `${capprobe.foldedCount()} folded red(s)★ (盲157)`,
  );
  const emitted = [];
  const shown = [];
  const realWrite = process.stderr.write;
  const realOut = process.stdout.write;
  let foldThrew = false;
  let capThrew = false;
  try {
    process.stderr.write = (chunk) => {
      emitted.push(String(chunk));
      return true;
    };
    process.stdout.write = (chunk) => {
      shown.push(String(chunk));
      return true;
    };
    try {
      foldprobe.flush();
    } catch (e) {
      foldThrew = true;
    }
    try {
      capprobe.flush();
    } catch (e) {
      capThrew = true;
    }
  } finally {
    process.stderr.write = realWrite;
    process.stdout.write = realOut;
  }
  assert.ok(
    foldThrew,
    "★a folded ledger holding reds must still throw at flush — folding is not forgiveness★ (盲154)",
  );
  assert.equal(
    emitted.length,
    OVER - 4,
    `★stderr must receive exactly the ${OVER - 4} folded red(s) of that arm — saw ${emitted.length}；` +
      `this is the channel that keeps a folded red readable★ (盲154)`,
  );
  assert.ok(
    emitted.some((line) => line.includes("folded claim 6")),
    "★stderr must carry the 6th red's own content, not just a count of it — otherwise the cap is a " +
      "place a red can hide★ (盲154)",
  );
  SELFTEST_DETAIL = foldprobe.emittedCount() + capprobe.emittedCount();
  /* ★盲157【P357a】★ — the module counter is now the ★sum of per-arm counters★, so the tail tie
   * that subtracts it cannot quietly absorb a row another arm booked. */
  assert.equal(
    SELFTEST_DETAIL,
    emitted.length,
    `★the per-arm counters must add up to what the channel actually received — they read ` +
      `${SELFTEST_DETAIL}, the channel received ${emitted.length}★ (盲157)`,
  );
  assert.ok(
    capThrew,
    "★a book holding reds within the cap must still throw at flush — folding is not the " +
      `only way to be red, and a silent cap arm would hide behind the folding one★ (盲157)`,
  );
  /* ★盲157【P357a】★ — the channel is ★shared★ by both books, so the arm named on a row is a
   * claim, not a caption: every row must carry the name of the book that holds it, and the
   * book that folded nothing must appear on neither channel. A total cannot see either half
   * — that is 盲157 in one line. */
  assert.ok(
    emitted.length > 0
      && emitted.every((line) => line.startsWith(`★盲154 folded detail · ${foldprobe.name()} · #`)),
    `★every row on the shared channel must carry the arm whose book holds it — saw "` +
      `${(emitted[0] || "").trim()}" from a book named \`${foldprobe.name()}\`★ (盲157)`,
  );
  assert.equal(
    emitted.concat(shown).filter((line) => line.includes(capprobe.name())).length,
    0,
    `★the arm that folded nothing must appear on neither channel — a row naming it would be ` +
      `a fabricated red★ (盲157)`,
  );
  assert.strictEqual(
    emitted.join(""),
    foldprobe
      .detail()
      .slice(-foldprobe.foldedCount())
      .map((row, i) => `★盲154 folded detail · ${foldprobe.name()} · #` +
        `${OVER - foldprobe.foldedCount() + i + 1} · ${row}\n`)
      .join(""),
    `★the channel must carry the folding book's own rows byte for byte and in order — a row ` +
      `that reaches the user rewritten is a red the user cannot read★ (盲157)`,
  );
  /* ★盲157【P357a】★ — the ★arm row★ half: flushing a book that folded must print the fold
   * readout naming its own arm; flushing the book that folded nothing must print ★nothing★.
   * That silence is what keeps the green bytes of【P354a】frozen while a folding arm stops
   * being invisible. Pinned on the bytes flush itself produced, not on a helper called by
   * hand — a readout only the self-test invokes is the decoration【P354a】named. */
  assert.strictEqual(
    shown.join(""),
    `  arm fold readout   : ${foldprobe.name()} · ${foldprobe.foldedCount()} red(s) folded ` +
      `out of the thrown message · full text on the detail channel (盲154)\n`,
    `★flush must read its own fold out on stdout naming the arm — stdout carried ` +
      `\`${shown.join("")}\` while the book holds ${foldprobe.foldedCount()} folded red(s)★ ` +
      `(盲157)`,
  );
  /* ★盲157【P357a】★ — the ★same★ builder the tail pins, exercised where the numbers are real:
   * one book folded 2, one folded 0, both counters read per arm. Pinning a roster of zeroes
   * is pinning 0 = 0; pinning it here is what makes the tail worth anything. */
  assert.equal(
    ledgerRoster([foldprobe, capprobe]),
    "ledger cap self-test:0/0/0 ledger fold self-test:0/2/2",
    `★the fold book must read arm by arm — saw \`${ledgerRoster([foldprobe, capprobe])}\`★ ` +
      `(盲157)`,
  );
  /* ★盲158【P358a】★ — hand both books to the tail. From here the tail roster contains a book
   * that folded 2 and emitted 2, so its fold columns are pinned on real numbers even when
   * every arm stayed green, and the ★same★ builder the arms feed is exercised on folds. */
  FOLD_BOOKS.push(foldprobe, capprobe);

  /* ★盲154【P352b】★ — the falsifiable home of the per-ledger identity `emittedCount ⇄
   * foldedCount`. The tail check of the same name below is ★0 vs 0★ on a green run, so it cannot be
   * the witness that pair has: on this book, which ★actually★ folded, the two sides must agree on
   * real numbers, and breaking either the counter or the channel now goes red at load time. */
  assert.equal(
    foldprobe.emittedCount(),
    foldprobe.foldedCount(),
    `★per-ledger folded-detail accounting must agree on a book that actually folded — the channel ` +
      `handed ${foldprobe.emittedCount()} row(s) but the book holds ${foldprobe.foldedCount()} folded ` +
      `red(s); the tail check is 0 vs 0 while everything is green, so this is its only witness★ (盲154)`,
  );
  assert.equal(
    LEDGER_DETAIL_EMITTED,
    OVER - 4,
    `★every emitted folded row must be counted and every counted row emitted — emitted ` +
      `${LEDGER_DETAIL_EMITTED}, folded ${OVER - 4}★ (盲154)`,
  );
  /* ★盲155【P355a】★ — "no red face depends on the order the cores happen to be walked in" is a
   * sentence `flush` prints about itself, and until this block existed ★nothing had ever run it★.
   * Book the ★same★ three reds twice — once domain-first, once semantic-first — and demand the two
   * flush messages be the ★same bytes★. Drop either sort above and this dies at load time; weaken
   * the comparison to a length check and the same two drops go green again, which is why the witness
   * is the byte-for-byte comparison, not the existence of this block. */
  const walkOrderMessage = (order) => {
    const p = crossLedger("walk-order self-test", { scratch: true });
    const claims = {
      domain: () => {
        p.eq("domain", 1, 2, "the same false equality, whichever core was asked first");
        p.ok("domain", false, "the same false condition, whichever core was asked first");
      },
      semantic: () => p.notEq("semantic", 2, 2, "the same false inequality, whichever core was asked first"),
    };
    for (const name of order) p.ask(name, claims[name]);
    assert.equal(
      p.walkCount(),
      2,
      `★both cores must be walked through \`ask\` — the self-test counted ${p.walkCount()} walk(s)★ (盲155)`,
    );
    let message = "";
    const held = process.stderr.write;
    try {
      process.stderr.write = () => true;
      p.flush();
    } catch (e) {
      message = String((e && e.message) || "");
    } finally {
      process.stderr.write = held;
    }
    assert.ok(
      /per-core claim\(s\) red on 2 walked core\(s\)/.test(message),
      "★the walk-order self-test must actually reach the roster message flush composes — there was " +
        `nothing to compare (message length ${message.length})★ (盲155)`,
    );
    return message;
  };
  const FORWARD = walkOrderMessage(["domain", "semantic"]);
  const BACKWARD = walkOrderMessage(["semantic", "domain"]);
  assert.strictEqual(FORWARD, BACKWARD,
    "★the same book must say the same bytes whichever core answered first — the roster of red faces " +
      `is a set, and this is the only place that claim is ever run★ (盲155)`,
  );
  /* ★盲156【P356a】★ — the roster the tail pins is worth exactly as much as the counter behind
   * it, so pin the counter: a ledger must answer with the ★name it was opened under★,
   * `walkCount` must count ★`ask` calls★ and nothing else, and a book whose claims all went in
   * straight through `eq` must report ★zero★ walks. That last case is what the old floor could
   * not see — claims without walks still add up. */
  const named = crossLedger("roster self-test", { scratch: true });
  named.eq("domain", 1, 2, "a booked red, booked without a walk");
  assert.equal(
    named.name(),
    "roster self-test",
    `★the roster must know which arm a book belongs to — it answered \`${named.name()}\`★ (盲156)`,
  );
  assert.equal(
    named.walkCount(),
    0,
    `★claims booked straight through \`eq\` must not pass as walks — counted ${named.walkCount()}★ (盲156)`,
  );
  named.ask("semantic", () => {});
  named.ask("domain", () => {});
  assert.equal(
    named.walkCount(),
    2,
    `★two \`ask\` calls must read as two walks — counted ${named.walkCount()}★ (盲156)`,
  );
  let threw = false;
  try {
    probe.flush();
  } catch (e) {
    threw = true;
  }
  assert.ok(threw, "★a ledger holding reds must throw at flush — a silent ledger is a swallowed claim★");
  /* ★盲159【P359a】★ — the unit a book reads in is part of its message, so pin both spellings: the
   * default book still says "per-core" (the walk-order witness above matches that sentence), and a
   * book opened as `unit: "face"` must say "per-face" and NOT "per-core". A sentence that called
   * faces "cores" would make a host-arm reading look like a cross-core one. It sits AFTER the
   * "flush must throw" witness above on purpose: if it sat before, a swallowed flush would go red
   * here for the wrong reason and the load-bearing claim would lose its own witness. */
  const faced = crossLedger("face-unit self-test", { scratch: true, unit: "face" });
  faced.ask("clock tape", () => assert.equal(1, 2, "a face claim must be booked"));
  let faceMessage = "";
  try {
    faced.flush();
  } catch (e) {
    faceMessage = String(e && e.message);
  }
  assert.ok(
    /per-face claim\(s\) red on 1 walked face\(s\)/.test(faceMessage),
    `★a book opened as unit "face" must name its own unit — saw ` +
      `\`${faceMessage.slice(0, 110)}\`★ (盲159)`,
  );
  assert.ok(!faceMessage.includes("per-core"),
    `★a face book must not call its keys cores — saw \`${faceMessage.slice(0, 110)}\`★ (盲159)`,
  );
  assert.equal(
    faced.unitName(),
    "face",
    `★a face book must be able to ★say★ it is a face book — unitName() answered `
      + faced.unitName() + `★ (盲159)`,
  );
  assert.equal(
    named.unitName(),
    "core",
    `★the default unit must still read as core — unitName() answered `
      + named.unitName() + `★ (盲159)`,
  );
  /* ★盲159【P360a】★ — five more arms now book by face, so the ★closing★ half of that sentence
   * matters too: it used to promise "every core was asked" even about a book of faces. */
  assert.ok(
    /every face was asked/.test(faceMessage) && !/every core was asked/.test(faceMessage),
    `★a face book must close with "every face was asked" — saw ` +
      `\`${faceMessage.slice(0, 150)}\`★ (盲159)`,
  );
  assert.ok(
    LEDGERS.every((l) => l.finished() === false) && LEDGERS.length === 0,
    "the self-test ledger must not join the wiring roster",
  );
})();

/** Open one host's first life and ★read★ the pump it opened on. `pumpOne(n)` decides how that host
 * gets pumped (`pump` when it owns the globals, `pumpIn` while another host lives in the same
 * process), `stats()` reads its own core, `status()` reads what the host told the user. */
function openLife(name, pumpOne, stats, status, book) {
  /* ★盲153★ — claims go through the arm's per-core ledger when it hands one over, so a red on
   * this core cannot eat the other core's answer. No ledger ⇒ the old throwing shape stands. */
  const eq = book
    ? (actual, expected, msg) => book.eq(name, actual, expected, msg)
    : (actual, expected, msg) => assert.equal(actual, expected, msg);
  const ok = book ? (value, msg) => book.ok(name, value, msg) : (value, msg) => assert.ok(value, msg);
  eq(
    LIFE_OPEN[name].start,
    CROSS_ORDER[name].start,
    `★the shared opening table and ${name}'s lifecycle table must agree about the pump the key loop ` +
      `ends on — four arms read the opening through this table now, so a table nobody cross-checks ` +
      `is four arms agreeing with each other instead of with the product★`,
  );
  eq(
    LIFE_OPEN[name].startCycles,
    CROSS_ORDER[name].startCycles,
    `★the shared opening table and ${name}'s lifecycle table must agree about the cycles paid by the ` +
      `pump that life opens on★`,
  );
  let pump = LIFE_BOOT_PUMPS;
  while (stats().waiting && pump < LIFE_BOOT_PUMPS + LIFE_OPEN_PUMPS) {
    pumpOne(1);
    pump += 1;
  }
  ok(
    !stats().waiting,
    `★the ${name} core must leave the key loop within ${LIFE_OPEN_PUMPS} pumps of asking it to — it ` +
      `was still answering the key loop on pump ${pump}★`,
  );
  const seen = { start: pump, startCycles: stats().cycles, startStatus: status() };
  eq(
    seen.start,
    LIFE_OPEN[name].start,
    `★which pump the ${name} life opens on (measured ${seen.start})★`,
  );
  eq(
    seen.startCycles,
    LIFE_OPEN[name].startCycles,
    `★cycles the ${name} core had paid by the pump its life opens on (measured ${seen.startCycles})★`,
  );
  eq(
    seen.startStatus,
    LIFE_OPEN[name].startStatus,
    `★the pump that ends the key loop must be the pump that hands the user the play keys (read ` +
      `${JSON.stringify(seen.startStatus)})★`,
  );
  const spare = LIFE_BOOT_PUMPS + LIFE_OPEN_PUMPS - pump;
  if (spare > 0) pumpOne(spare);
  return seen;
}

/* ---------------------------------------------------------------- the ★second★ life (盲149) */
/** ★盲149【P348a】★ — 【P347a】's own 照登 named this hole: `openLife` opens the ★first★ life of
 * each host only, and the handover behind `R`/`y` after a death was met by exactly ★one★ reading —
 * the `restart` row in `armCrossOrder`, which is by definition "the pump `waiting` clears on". A
 * host that clears `waiting` on that same pump but hands the user ★the wrong sentence★, or pays
 * its core a ★different clock★ on it, was witnessed nowhere: `armHighScore` fed that handover
 * `pump(dom, 60)` and then asked a boolean — 【P346a】's "fixed pumps swallow the question"
 * mistake sitting one life later — and no arm read `status` after a death at all.
 *
 * Same shape as the first life, on three arms plus the interleaved one: count the pumps the
 * handover takes, read the sentence the death leaves on the status line, read the sentence that
 * replaces it, and read that core's own clock on both sides of the pump where it happens.
 *
 * The clock claim is a ★delta★, not an absolute, because the absolute belongs to the ride: what
 * this helper asks is "what did the pump that ends the key loop pay its own core". Both lives are
 * served by ★one★ branch of `main.js` (`if (waiting)`), so the temptation was to pin that delta
 * equal to `LIFE_OPEN.startCycles` and let the two tables check each other. ★Measured, that is
 * true on one core and false on the other★, and the false half is the interesting one: the
 * domain core counts ★nominal★ cycles, so one pump costs one fixed slice and the handover pays
 * exactly the 47,700 the opening pays; the machine core counts ★bus★ cycles, and the same
 * `run_frame` pays it what the game-over screen executes — measured less than the title key
 * loop costs, not the same. So the two tables check each other where a clock is nominal (an
 * equality) and ★order★ each other where it is not, and the delta itself is pinned per core.
 * That is also 【P342a】's 盲135 finding ("the two clocks are not interchangeable") showing up
 * one life later than anywhere it had been read before.
 *
 * What this still does not claim (照登): ★盲150 (new)★ — the host's ★own★ clock (`clockCycles`)
 * is not in `__sabotage.stats()`. ★Half of it closes here★ (see the ride-on pump below): skipping
 * the re-sync leaves a debt the next pump has to pay, and that debt is measurable. The half that
 * stays open is a host that re-syncs to a ★wrong value the lag clamp absorbs★ — no reading in this
 * fixture separates it from a correct one, same family as 盲144/盲147. Also照登: the sentence read
 * here is the status ★line★ — whether the parked death screen and the fresh-life screen differ in
 * ★bytes★ stays 盲146's — and the `R` key's own path (`newGame()` re-boots the core instead of
 * handing a life over) is still unwitnessed after a death, because every arm here asks with `y`. */
const LIFE_AGAIN_CAP = 40;
/** Measured, not assumed: the handover costs ★one pump★ on both cores. What that pump pays each
 * core is two different stories — the nominal clock pays the same slice as the first opening
 * (47,700), the bus clock pays what the parked screen executes (222,972, which is ★less★ than the
 * 872,114 the title key loop costs) — so the numbers below are read off the ride, not derived. */
const LIFE_AGAIN = {
  domain: {
    againPumps: 1,
    handoverFrameCycles: 47700,
    rideOnCycles: 47700,
    overStatus: "game over \u2014 press any key / R to play again",
    againStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
  },
  semantic: {
    againPumps: 1,
    handoverFrameCycles: 222972,
    rideOnCycles: 42098,
    overStatus: "game over \u2014 press any key / R to play again",
    againStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
  },
};

/** Ask one host for a ★second★ life and ★read★ the handover. `before` is that core's own clock at
 * the moment the ask was made; `pumpOne`/`stats`/`status` are the same three handles `openLife`
 * takes, so the two lives are read with one instrument. */
/** ★盲150 的上半【P349a】★ — 【P348a】closed the ★lower★ half (skip the re-sync ⇒ the next pump
 * advances that core by nothing) and left the ★upper★ half照登: a host that re-syncs to a wrong
 * value the lag clamp absorbs. `main.js:246` caps the host's own clock at
 * `game.cycles() + MAX_LAG_CYCLES` (120,000 cycles), so an over-ask of a million and an over-ask
 * of 120,001 end up at ★the same target★ — and the reading 【P348a】 pinned is a ★one-pump delta★,
 * one pump being 47,700 (nominal) / 222,972 (bus) cycles, i.e. below that ceiling on both cores,
 * so a delta taken across a single pump cannot separate an absorbed over-ask from a correct sync.
 *
 * What the clamp cannot erase is ★where★ the pumping happens, because the host cannot get core
 * cycles for free: an absorbed over-ask makes the host pay the whole ceiling in ★one★ frame and
 * then ★wait★ — frames whose own clock has not caught up, where the core advances by nothing. So
 * this window reads the ★shape★ of the ride rather than a second delta. Over
 * `CLOCK_LAG_WINDOW` frames after the ride-on pump it counts the frames that paid nothing
 * (`zeroFrames`), the biggest single-frame payment (`maxFrameCycles`), and what the window cost
 * in total (`windowCycles`). The first two are exactly the two cells an absorbed over-ask moves,
 * and they move in ★opposite★ directions from an under-ask, which is what makes this a witness
 * and not a restatement of `rideOnCycles`.
 *
 * Measured, not derived — same rule as `LIFE_AGAIN`: the numbers below were read off the ride.
 * What this still does not claim (照登): the host's `clockCycles` is ★still★ not exported, so this
 * is a consequence witness, not a readout of the host clock; and a wrong value that lands inside
 * the ceiling ★and★ below one frame's payment still moves nothing here — that residual is 盲151. */
const CLOCK_LAG_WINDOW = 8;
/** ★【P349a】★ — `MAX_FRAME_MS` caps one frame at 100 ms = 102,300 cycles, which is ★below★ the
 * 120,000-cycle lag ceiling, so a host in step with its core can never reach that ceiling and
 * 【P349a】 measured exactly that: raising `MAX_LAG_CYCLES` a hundredfold changes nothing
 * (牙 M5). The ceiling only ever matters for a host whose own clock got ahead of its core — the
 * 盲150 family — so the window ★feeds★ the one stimulus that gets the host there: a 5,000 ms
 * frame, which the host must pay as 100 ms and no more. What that frame pays is
 * `spikeFrameCycles`, and it is the first reading in this file that the ceiling itself moves. */
const CLOCK_LAG_SPIKE_AT = 3;
const CLOCK_LAG_SPIKE_MS = 5000;
/** Read off the ride【P349a】: `zeroFrames` counts frames that advanced that core by nothing. */
const CLOCK_LAG = {
  domain: {
    zeroFrames: 4,
    maxFrameCycles: 95400,
    windowCycles: 238500,
    spikeFrameCycles: 95400,
  },
  semantic: {
    zeroFrames: 5,
    maxFrameCycles: 124920,
    windowCycles: 206368,
    spikeFrameCycles: 124920,
  },
};

function openAgain(name, before, pumpOne, stats, status, book) {
  /* ★盲153★ — claims go through the arm's per-core ledger when it hands one over, so a red on
   * this core cannot eat the other core's answer. No ledger ⇒ the old throwing shape stands. */
  const eq = book
    ? (actual, expected, msg) => book.eq(name, actual, expected, msg)
    : (actual, expected, msg) => assert.equal(actual, expected, msg);
  const ok = book ? (value, msg) => book.ok(name, value, msg) : (value, msg) => assert.ok(value, msg);
  const overStatus = status();
  eq(
    overStatus,
    LIFE_AGAIN[name].overStatus,
    `★what the host told the user while the ${name} life lay dead (read ${JSON.stringify(overStatus)})★`,
  );
  if (name === "domain") {
    eq(
      LIFE_AGAIN[name].handoverFrameCycles,
      LIFE_OPEN[name].startCycles,
      `★${name} counts nominal cycles, so the pump that ends the key loop must cost the same ` +
        `slice in both lives (${LIFE_AGAIN[name].handoverFrameCycles} vs ` +
        `${LIFE_OPEN[name].startCycles})★`,
    );
  } else {
    ok(
      LIFE_AGAIN[name].handoverFrameCycles < LIFE_OPEN[name].startCycles,
      `★${name} counts bus cycles, so the handover pays what the parked screen executes — read ` +
        `less than the title key loop (${LIFE_AGAIN[name].handoverFrameCycles} < ` +
        `${LIFE_OPEN[name].startCycles}); if these ever come out equal the clocks stopped being ` +
        `independent and this row must be re-read, not re-pinned★`,
    );
  }
  let pump = 0;
  while (stats().waiting && pump < LIFE_AGAIN_CAP) {
    pumpOne(1);
    pump += 1;
  }
  ok(
    !stats().waiting,
    `★the ${name} host must hand the dead life a fresh one within ${LIFE_AGAIN_CAP} pumps of ` +
      `asking — it was still answering the key loop on pump ${pump}★`,
  );
  const seen = { again: pump, againCycles: stats().cycles, againStatus: status() };
  eq(
    seen.again,
    LIFE_AGAIN[name].againPumps,
    `★how many pumps the ${name} handover costs (measured ${seen.again})★`,
  );
  eq(
    seen.againCycles - before,
    LIFE_AGAIN[name].handoverFrameCycles,
    `★what the pump that ends the ${name} key loop pays that core's clock (measured ` +
      `${seen.againCycles - before} on top of ${before})★`,
  );
  eq(
    seen.againStatus,
    LIFE_AGAIN[name].againStatus,
    `★the pump that hands over a fresh ${name} life must hand over the play keys with it (read ` +
      `${JSON.stringify(seen.againStatus)})★`,
  );
  /* ★盲150 的下半【P348a】★ — that same pump also re-syncs the host's ★own★ clock
   * (`clockCycles = game.cycles()` in the `if (waiting)` branch), and `clockCycles` is not in
   * `__sabotage.stats()`, so ★skipping the re-sync is not something this arm can see head-on★.
   * What it leaves behind is a debt, and a debt is visible: a host in step with its core advances
   * that core on the next pump, while a host that skipped the re-sync still owes the core the
   * frame the handover already ran, so its next pump advances the core by ★nothing★. Ride one
   * pump further and read the answer. Half of 盲150 closes here; "re-synced to a wrong value
   * that stayed inside the host's lag clamp" is 照登'd below as still open. */
  pumpOne(1);
  const rideOnCycles = stats().cycles - seen.againCycles;
  eq(
    rideOnCycles,
    LIFE_AGAIN[name].rideOnCycles,
    `★the pump after the ${name} handover must advance that core (measured ${rideOnCycles}; 0 ` +
      `means the host still owes its core the frame the handover already ran — the re-sync was ` +
      `skipped)★`,
  );
  /* ★盲150 的上半【P349a】★ — the clamp (`main.js:246`) erases the ★size★ of an over-ask but not
   * its ★shape★: the ceiling has to be paid in one frame and bought back afterwards with frames
   * that pay nothing. Read the shape — it is the only face the absorbed half has. */
  const lagStart = stats().cycles;
  let marker = lagStart;
  let zeroFrames = 0;
  let maxFrameCycles = 0;
  let spikeFrameCycles = -1;
  for (let i = 0; i < CLOCK_LAG_WINDOW; i += 1) {
    const ms = i === CLOCK_LAG_SPIKE_AT ? CLOCK_LAG_SPIKE_MS : 16.7;
    pumpOne(1, ms);
    const now = stats().cycles;
    const paid = now - marker;
    if (paid === 0) zeroFrames += 1;
    if (paid > maxFrameCycles) maxFrameCycles = paid;
    if (i === CLOCK_LAG_SPIKE_AT) spikeFrameCycles = paid;
    marker = now;
  }
  const windowCycles = marker - lagStart;
  eq(
    zeroFrames,
    CLOCK_LAG[name].zeroFrames,
    `★how many of the ${CLOCK_LAG_WINDOW} frames after the ${name} handover advance that core by ` +
      `nothing (measured ${zeroFrames}; more = the host over-asked at the handover and the lag ` +
      `clamp absorbed it, fewer = it under-asked)★`,
  );
  eq(
    maxFrameCycles,
    CLOCK_LAG[name].maxFrameCycles,
    `★the biggest single-frame payment that ${name} core makes after its handover (measured ` +
      `${maxFrameCycles}; an absorbed over-ask arrives here as a burst)★`,
  );
  eq(
    spikeFrameCycles,
    CLOCK_LAG[name].spikeFrameCycles,
    `★what a 5,000 ms frame costs that ${name} core after the handover — the host caps it at ` +
      `MAX_FRAME_MS and the lag ceiling caps the ask again (measured ${spikeFrameCycles})★`,
  );
  eq(
    windowCycles,
    CLOCK_LAG[name].windowCycles,
    `★what those ${CLOCK_LAG_WINDOW} frames cost that ${name} core in total (measured ` +
      `${windowCycles})★`,
  );
  return { ...seen, rideOnCycles, zeroFrames, maxFrameCycles, windowCycles, spikeFrameCycles };
}

async function armScore() {
  const book = crossLedger("arm score"); /* ★盲153★ */
  const engines = ["domain"];
  if (flavour()) engines.push("semantic");
  for (const engine of engines) {
    const want = SCORE_SCRIPT[engine];
    const dom = await boot(`?debug&engine=${engine}`);
    const s = () => dom.win.__sabotage.stats();
    book.eq(engine, s().engine, engine, `?engine=${engine} must be answered by that core`);
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(engine, () => {
      press(dom, "y");
      release(dom, "y");
      /* ★盲148【P347a】★ — this arm used to feed `pump(dom, 10)` and never count the pump inside it. */
      const open = openLife(engine, (n) => pump(dom, n), s, () => dom.els.status.textContent, book);
      book.eq(engine, s().score, 0, "a fresh life opens at zero");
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
            book.eq(engine, delta, SCORE_KILL_PAYS, `pump ${i}: a downed flier must pay exactly ${SCORE_KILL_PAYS}, got ${delta}`);
            kills += 1;
            if (firstKill < 0) firstKill = i;
          } else {
            book.eq(engine, -delta, SCORE_SHOT_COSTS, `pump ${i}: a round must cost exactly ${SCORE_SHOT_COSTS}, got ${-delta}`);
            costs += 1;
          }
          if (score > max) {
            max = score;
            maxAt = i;
          }
          last = score;
        }
      }
      book.eq(engine, hudMismatches, 0, `★the HUD must print the core's own score on every pump (${hudMismatches} pumps did not)`);
      book.eq(engine, keyLoops, 0, "this script must stay inside one life, or the numbers below describe something else");
      book.eq(engine, firstKill, want.firstKill, "which pump the first downed flier lands on");
      book.eq(engine, kills, want.kills, "how many fliers the script downed");
      book.eq(engine, costs, want.costs, "how many rounds it paid for");
      book.eq(engine, max, want.max, "the highest score the HUD ever showed");
      book.eq(engine, maxAt, want.maxAt, "and the pump it was reached on");
      book.eq(engine, s().score, want.final, "the score the ride ends on");
      console.log(
        `  arm score (${engine.padEnd(8)}) : +${SCORE_KILL_PAYS} at pump ${firstKill} · ` +
          `opened @${open.start} (${open.startCycles} cyc) · ` +
          `${kills} kills / ${costs} rounds · max ${max} @${maxAt} · HUD agreed all ${SCORE_PUMPS} pumps`,
      );
    });

    /* ★盲136 的上半【P362a】★ — 第二本生命账（见 `SCORE_SCRIPT_B`）：同一枚核、同一把尺子、
     * 同一套逐笔规则，只换节拍。★另开一次 boot★ ⇒ A 本账的 HUD 与高分一点不沾它；★另开一次
     * walk★ ⇒ A 本账即使红了也吃不到 B 本账的回答（盲153 那条从"核之间"挪到"账本之间"）。 */
    const wantB = SCORE_SCRIPT_B[engine];
    const keyB = `${engine} 节拍 B`;
    const domB = await boot(`?debug&engine=${engine}`);
    const sb = () => domB.win.__sabotage.stats();
    book.ask(keyB, () => {
      book.eq(
        keyB,
        sb().engine,
        engine,
        `?engine=${engine} must answer the second cadence with that core too`,
      );
      press(domB, "y");
      release(domB, "y");
      /* 同一枚开局 helper、同一张表＝第二本账不能靠"开局换了一把尺"取得任何便宜（盲148）。 */
      openLife(engine, (n) => pump(domB, n), sb, () => domB.els.status.textContent, book);
      book.eq(keyB, sb().score, 0, "the second ledger opens at zero too");
      let last = 0;
      let kills = 0;
      let costs = 0;
      let max = 0;
      let maxAt = -1;
      let firstKill = -1;
      let hudMismatches = 0;
      let keyLoops = 0;
      for (let i = 0; i < SCORE_PUMPS; i += 1) {
        if (i % SCORE_CADENCE_B[0] < SCORE_CADENCE_B[1]) press(domB, " ");
        else release(domB, " ");
        pump(domB, 1);
        const score = sb().score;
        const hud = /^score (\d+) · high (\d+)$/.exec(domB.els.hud.textContent);
        if (!hud || Number(hud[1]) !== score || Number(hud[2]) !== sb().highScore) hudMismatches += 1;
        if (sb().waiting) keyLoops += 1;
        if (score !== last) {
          const delta = score - last;
          if (delta > 0) {
            book.eq(
              keyB,
              delta,
              SCORE_KILL_PAYS,
              `★盲136B-rule — pump ${i}: on the SECOND cadence a downed flier must still pay exactly ` +
                `${SCORE_KILL_PAYS}, got ${delta}`,
            );
            kills += 1;
            if (firstKill < 0) firstKill = i;
          } else {
            book.eq(
              keyB,
              -delta,
              SCORE_SHOT_COSTS,
              `★盲136B-rule — pump ${i}: on the SECOND cadence a round must still cost exactly ` +
                `${SCORE_SHOT_COSTS}, got ${-delta}`,
            );
            costs += 1;
          }
          if (score > max) {
            max = score;
            maxAt = i;
          }
          last = score;
        }
      }
      book.eq(
        keyB,
        hudMismatches,
        0,
        `★盲136B-hud — the HUD must print its own core's score on every pump of the SECOND cadence ` +
          `too (${hudMismatches} pumps did not)`,
      );
      book.eq(
        keyB,
        keyLoops,
        0,
        `★盲136B-life — the second cadence must stay inside one life as well, or the six numbers ` +
          `below describe something else (read ${keyLoops} key-loop pumps)`,
      );
      book.eq(
        keyB,
        firstKill,
        wantB.firstKill,
        `★盲136B-first — which pump the FIRST downed flier lands on under the SECOND cadence ` +
          `(read ${firstKill}, pinned ${wantB.firstKill})`,
      );
      book.eq(
        keyB, kills, wantB.kills,
        `★盲136B-kills — how many fliers the SECOND cadence downed (read ${kills}, pinned ${wantB.kills})`,
      );
      book.eq(
        keyB, costs, wantB.costs,
        `★盲136B-costs — how many rounds it paid for (read ${costs}, pinned ${wantB.costs})`,
      );
      book.eq(
        keyB, max, wantB.max,
        `★盲136B-max — the highest score the SECOND cadence ever showed (read ${max}, pinned ${wantB.max})`,
      );
      book.eq(
        keyB, maxAt, wantB.maxAt,
        `★盲136B-maxAt — and the pump it reached that peak on (read ${maxAt}, pinned ${wantB.maxAt})`,
      );
      book.eq(
        keyB,
        sb().score,
        wantB.final,
        `★盲136B-final — where the SECOND cadence's ride ends (read ${sb().score}, pinned ${wantB.final})`,
      );
      /* ★"另一本账"是实物不是名字★ — 六枚读数逐枚不等于 A 本。牙表把节拍换回 A 的那一枚
       * (`cadence-A-as-B`) 必须当场撞上这六枚 notEq：那才是"换节拍"这三个字在承重。 */
      book.notEq(
        keyB, firstKill, want.firstKill,
        `★盲136B-vs-A — the second cadence must reach its first kill on a DIFFERENT pump than the ` +
          `first one did (both read ${firstKill} ⇒ the two ledgers collapsed into one)`,
      );
      book.notEq(
        keyB, kills, want.kills,
        `★盲136B-vs-A — and it must down a DIFFERENT number of fliers (both read ${kills})`,
      );
      book.notEq(
        keyB, costs, want.costs,
        `★盲136B-vs-A — and pay for a DIFFERENT number of rounds (both read ${costs})`,
      );
      book.notEq(
        keyB, max, want.max,
        `★盲136B-vs-A — and peak at a DIFFERENT score (both read ${max})`,
      );
      book.notEq(
        keyB, maxAt, want.maxAt,
        `★盲136B-vs-A — peaking on a DIFFERENT pump (both read ${maxAt})`,
      );
      book.notEq(
        keyB, sb().score, want.final,
        `★盲136B-vs-A — and end the ride on a DIFFERENT board (both read ${sb().score})`,
      );
    });

    /* ★盲136 的第三本账【P363a】★ — 第三枚自由参数＝★开局相位★（见 `SCORE_SCRIPT_C`）：★另开
     * 一次 boot★ ⇒ A／B 两本账的 HUD 与高分一律不被它碰；★另开一次 walk★ ⇒ 三本账互不吃对方
     * 的红（盲153 那条从"核之间"经"账本之间"再挪一格）。 */
    const wantC = SCORE_SCRIPT_C[engine];
    const keyC = `${engine} 相位 C`;
    const domC = await boot(`?debug&engine=${engine}`);
    const sc = () => domC.win.__sabotage.stats();
    book.ask(keyC, () => {
      book.eq(
        keyC,
        sc().engine,
        engine,
        `?engine=${engine} must answer the third ledger with that core too`,
      );
      press(domC, "y");
      release(domC, "y");
      /* 同一枚开局 helper＝第三本账不能靠"开局换了一把尺"占任何便宜（盲148）。 */
      openLife(engine, (n) => pump(domC, n), sc, () => domC.els.status.textContent, book);
      book.eq(keyC, sc().score, 0, "the third ledger opens at zero too");
      let last = 0;
      let kills = 0;
      let costs = 0;
      let max = 0;
      let maxAt = -1;
      let firstKill = -1;
      let hudMismatches = 0;
      let keyLoops = 0;
      let doublePay = 0;
      for (let i = 0; i < SCORE_PUMPS; i += 1) {
        if (
          i >= SCORE_PHASE_C
          && (i - SCORE_PHASE_C) % SCORE_CADENCE_B[0] < SCORE_CADENCE_B[1]
        ) press(domC, " ");
        else release(domC, " ");
        pump(domC, 1);
        const score = sc().score;
        const hud = /^score (\d+) · high (\d+)$/.exec(domC.els.hud.textContent);
        if (!hud || Number(hud[1]) !== score || Number(hud[2]) !== sc().highScore) hudMismatches += 1;
        if (sc().waiting) keyLoops += 1;
        if (score !== last) {
          const delta = score - last;
          if (delta > 0) {
            book.eq(
              keyC,
              delta,
              SCORE_KILL_PAYS,
              `★盲136C-rule — pump ${i}: on the ★opening phase★ ledger a downed flier must still pay ` +
                `exactly ${SCORE_KILL_PAYS}, got ${delta} (照登：相位 2 实测能折出 +10 ⇒ 这条只钉本表这枚相位)`,
            );
            if (delta !== SCORE_KILL_PAYS) doublePay += 1;
            kills += 1;
            if (firstKill < 0) firstKill = i;
          } else {
            book.eq(
              keyC,
              -delta,
              SCORE_SHOT_COSTS,
              `★盲136C-rule — pump ${i}: on the ★opening phase★ ledger a round must still cost exactly ` +
                `${SCORE_SHOT_COSTS}, got ${-delta}`,
            );
            costs += 1;
          }
          if (score > max) {
            max = score;
            maxAt = i;
          }
          last = score;
        }
      }
      book.eq(
        keyC,
        hudMismatches,
        0,
        `★盲136C-hud — the HUD must print its own core's score on every pump of the ★opening phase★ ` +
          `ledger too (${hudMismatches} pumps did not)`,
      );
      book.eq(
        keyC,
        keyLoops,
        0,
        `★盲136C-life — the opening phase must stay inside one life as well, or the six numbers below ` +
          `describe something else (read ${keyLoops} key-loop pumps)`,
      );
      book.eq(
        keyC,
        doublePay,
        0,
        `★盲136C-single — no pump of the ★opening phase★ ledger may pay two kills at once (read ` +
          `${doublePay}; 照登：这是★本枚相位★的账，相位 2 实测 = 1)`,
      );
      book.eq(
        keyC,
        firstKill,
        wantC.firstKill,
        `★盲136C-first — which pump the FIRST downed flier lands on after ★one idle pump★ (read ` +
          `${firstKill}, pinned ${wantC.firstKill})`,
      );
      book.eq(
        keyC, kills, wantC.kills,
        `★盲136C-kills — how many fliers the ★opening phase★ ledger downed (read ${kills}, pinned ${wantC.kills})`,
      );
      book.eq(
        keyC, costs, wantC.costs,
        `★盲136C-costs — how many rounds it paid for (read ${costs}, pinned ${wantC.costs})`,
      );
      book.eq(
        keyC, max, wantC.max,
        `★盲136C-max — the highest score the ★opening phase★ ledger ever showed (read ${max}, pinned ${wantC.max})`,
      );
      book.eq(
        keyC, maxAt, wantC.maxAt,
        `★盲136C-maxAt — and the pump it reached that peak on (read ${maxAt}, pinned ${wantC.maxAt})`,
      );
      book.eq(
        keyC,
        sc().score,
        wantC.final,
        `★盲136C-final — where the ★opening phase★ ride ends (read ${sc().score}, pinned ${wantC.final})`,
      );
      /* ★第三本账必须真是第三本★ — 与★节拍 B★ 逐枚不相等的只有五枚（`kills` 实测相等＝巧合，
       * 故不在其列），与★A 本★逐枚不相等的有六枚。牙表把相位退回 0 的那一枚（`phase-0-as-C`）
       * 必须当场撞上这两组 notEq：那才是"换个开局相位"这五个字在承重。 */
      book.notEq(
        keyC, firstKill, wantB.firstKill,
        `★盲136C-vs-B — the opening phase must reach its first kill on a DIFFERENT pump than the ` +
          `second cadence did on its own (both read ${firstKill} ⇒ two ledgers collapsed into one)`,
      );
      book.notEq(
        keyC, costs, wantB.costs,
        `★盲136C-vs-B — and pay for a DIFFERENT number of rounds than cadence B (both read ${costs})`,
      );
      book.notEq(
        keyC, max, wantB.max,
        `★盲136C-vs-B — and peak at a DIFFERENT score than cadence B (both read ${max})`,
      );
      book.notEq(
        keyC, maxAt, wantB.maxAt,
        `★盲136C-vs-B — peaking on a DIFFERENT pump than cadence B (both read ${maxAt})`,
      );
      book.notEq(
        keyC, sc().score, wantB.final,
        `★盲136C-vs-B — and end the ride on a DIFFERENT board than cadence B (both read ${sc().score})`,
      );
      book.notEq(
        keyC, firstKill, want.firstKill,
        `★盲136C-vs-A — the opening phase must reach its first kill on a DIFFERENT pump than the ` +
          `first cadence did (both read ${firstKill})`,
      );
      book.notEq(
        keyC, kills, want.kills,
        `★盲136C-vs-A — and down a DIFFERENT number of fliers than cadence A (both read ${kills})`,
      );
      book.notEq(
        keyC, costs, want.costs,
        `★盲136C-vs-A — and pay for a DIFFERENT number of rounds than cadence A (both read ${costs})`,
      );
      book.notEq(
        keyC, max, want.max,
        `★盲136C-vs-A — and peak at a DIFFERENT score than cadence A (both read ${max})`,
      );
      book.notEq(
        keyC, maxAt, want.maxAt,
        `★盲136C-vs-A — peaking on a DIFFERENT pump than cadence A (both read ${maxAt})`,
      );
      book.notEq(
        keyC,
        sc().score,
        want.final,
        `★盲136C-vs-A — and end the ride on a DIFFERENT board than cadence A (both read ${sc().score})`,
      );
    });

    /* ★盲136 的下半·第四本账【P364a】★ — 第四枚自由参数＝★窗口长度★（见 `SCORE_SCRIPT_D`）：
     * ★另开一次 boot★ ⇒ 前三本账的 HUD 与高分一律不被它碰；★另开一次 walk★ ⇒ 四本账互不吃
     * 对方的红（盲153 那条再挪一格）。 */
    const wantD = SCORE_SCRIPT_D[engine];
    const keyD = `${engine} 窗口 D`;
    const domD = await boot(`?debug&engine=${engine}`);
    const sd = () => domD.win.__sabotage.stats();
    book.ask(keyD, () => {
      book.eq(
        keyD,
        sd().engine,
        engine,
        `?engine=${engine} must answer the fourth ledger with that core too`,
      );
      press(domD, "y");
      release(domD, "y");
      /* 同一枚开局 helper＝第四本账也不能靠开局占便宜（盲148）。 */
      openLife(engine, (n) => pump(domD, n), sd, () => domD.els.status.textContent, book);
      book.eq(keyD, sd().score, 0, "the fourth ledger opens at zero too");
      let last = 0;
      let kills = 0;
      let costs = 0;
      let max = 0;
      let maxAt = -1;
      let firstKill = -1;
      let hudMismatches = 0;
      let keyLoops = 0;
      let doublePayD = 0;
      for (let i = 0; i < SCORE_PUMPS_D; i += 1) {
        if (
          i >= SCORE_PHASE_D
          && (i - SCORE_PHASE_D) % SCORE_CADENCE_B[0] < SCORE_CADENCE_B[1]
        ) press(domD, " ");
        else release(domD, " ");
        pump(domD, 1);
        const score = sd().score;
        const hud = /^score (\d+) · high (\d+)$/.exec(domD.els.hud.textContent);
        if (!hud || Number(hud[1]) !== score || Number(hud[2]) !== sd().highScore) hudMismatches += 1;
        if (sd().waiting) keyLoops += 1;
        if (score !== last) {
          const delta = score - last;
          if (delta > 0) {
            book.eq(
              keyD,
              delta,
              SCORE_KILL_PAYS,
              `★盲136D-rule — pump ${i}: on the ★window★ ledger a downed flier must still pay ` +
                `exactly ${SCORE_KILL_PAYS}, got ${delta}`,
            );
            if (delta !== SCORE_KILL_PAYS) doublePayD += 1;
            kills += 1;
            if (firstKill < 0) firstKill = i;
          } else {
            book.eq(
              keyD,
              -delta,
              SCORE_SHOT_COSTS,
              `★盲136D-rule — pump ${i}: on the ★window★ ledger a round must still cost exactly ` +
                `${SCORE_SHOT_COSTS}, got ${-delta}`,
            );
            costs += 1;
          }
          if (score > max) {
            max = score;
            maxAt = i;
          }
          last = score;
        }
      }
      book.eq(
        keyD,
        hudMismatches,
        0,
        `★盲136D-hud — the HUD must print its own core's score on every pump of the ★window★ ` +
          `ledger too (${hudMismatches} pumps did not)`,
      );
      book.eq(
        keyD,
        keyLoops,
        0,
        `★盲136D-life — the shorter window must stay inside one life as well, or the six numbers ` +
          `below describe something else (read ${keyLoops} key-loop pumps)`,
      );
      book.eq(
        keyD,
        doublePayD,
        0,
        `★盲136D-single — no pump of the ★window★ ledger may pay two kills at once (read ` +
          `${doublePayD}; 照登：这是★本枚窗口★的账，1620 泵起实测能折出 +10)`,
      );
      book.eq(
        keyD,
        firstKill,
        wantD.firstKill,
        `★盲136D-first — which pump the FIRST downed flier lands on inside the ★shortened window★ ` +
          `(read ${firstKill}, pinned ${wantD.firstKill})`,
      );
      book.eq(
        keyD, kills, wantD.kills,
        `★盲136D-kills — how many fliers the ★window★ ledger downed (read ${kills}, pinned ${wantD.kills})`,
      );
      book.eq(
        keyD, costs, wantD.costs,
        `★盲136D-costs — how many rounds it paid for (read ${costs}, pinned ${wantD.costs})`,
      );
      book.eq(
        keyD, max, wantD.max,
        `★盲136D-max — the highest score the ★window★ ledger ever showed (read ${max}, pinned ${wantD.max})`,
      );
      book.eq(
        keyD, maxAt, wantD.maxAt,
        `★盲136D-maxAt — and the pump it reached that peak on (read ${maxAt}, pinned ${wantD.maxAt})`,
      );
      book.eq(
        keyD,
        sd().score,
        wantD.final,
        `★盲136D-final — where the ★window★ ride ends (read ${sd().score}, pinned ${wantD.final})`,
      );
      /* ★第四本账必须真是第四本★ — 与★ C 本★同一条骑乘的前缀，firstKill／max／maxAt／kills
       * （semantic 同为 7＝第七杀在泵 825＜1050）都★结构相等★⇒ 一律不立 notEq；换窗口在账上
       * 留下的真痕只有★costs 与 final★两枚，就把这两枚钉死。牙 `window-C-as-D` 把窗口换回
       * `SCORE_PUMPS` 的那一枚必须当场撞上它们。 */
      book.notEq(
        keyD, costs, wantC.costs,
        `★盲136D-vs-C — the shortened window must read a DIFFERENT number of paid rounds than the ` +
          `full window (both read ${costs} ⇒ the window would not be a free parameter)`,
      );
      book.notEq(
        keyD, sd().score, wantC.final,
        `★盲136D-vs-C — and end the ride on a DIFFERENT board than the full-window ride (both ` +
          `read ${sd().score})`,
      );
      book.notEq(
        keyD, firstKill, wantB.firstKill,
        `★盲136D-vs-B — the window ledger must reach its first kill on a DIFFERENT pump than the ` +
          `full-window cadence B did (both read ${firstKill})`,
      );
      book.notEq(
        keyD, costs, wantB.costs,
        `★盲136D-vs-B — and pay for a DIFFERENT number of rounds than cadence B (both read ${costs})`,
      );
      book.notEq(
        keyD, max, wantB.max,
        `★盲136D-vs-B — and peak at a DIFFERENT score than cadence B (both read ${max})`,
      );
      book.notEq(
        keyD, maxAt, wantB.maxAt,
        `★盲136D-vs-B — peaking on a DIFFERENT pump than cadence B (both read ${maxAt})`,
      );
      book.notEq(
        keyD, sd().score, wantB.final,
        `★盲136D-vs-B — and end the ride on a DIFFERENT board than cadence B (both read ${sd().score})`,
      );
      book.notEq(
        keyD, firstKill, want.firstKill,
        `★盲136D-vs-A — the window ledger must reach its first kill on a DIFFERENT pump than ` +
          `cadence A did (both read ${firstKill})`,
      );
      book.notEq(
        keyD, kills, want.kills,
        `★盲136D-vs-A — and down a DIFFERENT number of fliers than cadence A (both read ${kills})`,
      );
      book.notEq(
        keyD, costs, want.costs,
        `★盲136D-vs-A — and pay for a DIFFERENT number of rounds than cadence A (both read ${costs})`,
      );
      book.notEq(
        keyD, max, want.max,
        `★盲136D-vs-A — and peak at a DIFFERENT score than cadence A (both read ${max})`,
      );
      book.notEq(
        keyD, maxAt, want.maxAt,
        `★盲136D-vs-A — peaking on a DIFFERENT pump than cadence A (both read ${maxAt})`,
      );
      book.notEq(
        keyD,
        sd().score,
        want.final,
        `★盲136D-vs-A — and end the ride on a DIFFERENT board than cadence A (both read ${sd().score})`,
      );
    });
    /* ★盲136 的下半·第五本账【P365a】★ — 第五枚自由参数＝★把节拍放稀到能撞出第二档面额★（见
     * `SCORE_SCRIPT_E`）：★另开一次 boot★ ＋ ★另开一次 walk★ ⇒ 前四本账的 HUD、高分、账本一律不被
     * 它碰（盲153 那条再挪一格），臂行 stdout 一字不增＝三档绿色逐字节不变。 */
    const wantE = SCORE_SCRIPT_E[engine];
    const keyE = `${engine} 面额 E`;
    const domE = await boot(`?debug&engine=${engine}`);
    const se = () => domE.win.__sabotage.stats();
    book.ask(keyE, () => {
      book.eq(
        keyE,
        se().engine,
        engine,
        `?engine=${engine} must answer the fifth ledger with that core too`,
      );
      press(domE, "y");
      release(domE, "y");
      /* 同一枚开局 helper＝第五本账也不能靠开局占便宜（盲148）。 */
      openLife(engine, (n) => pump(domE, n), se, () => domE.els.status.textContent, book);
      book.eq(keyE, se().score, 0, "the fifth ledger opens at zero too");
      let lastE = 0;
      let pays5 = 0;
      let pays2 = 0;
      let costsE = 0;
      let maxE = 0;
      let maxAtE = -1;
      let first5 = -1;
      let first2 = -1;
      let hudMismatchesE = 0;
      let keyLoopsE = 0;
      let foldedE = 0;
      for (let i = 0; i < SCORE_PUMPS; i += 1) {
        if (
          i >= SCORE_PHASE_E
          && (i - SCORE_PHASE_E) % SCORE_CADENCE_E[0] < SCORE_CADENCE_E[1]
        ) press(domE, " ");
        else release(domE, " ");
        pump(domE, 1);
        const score = se().score;
        const hud = /^score (\d+) · high (\d+)$/.exec(domE.els.hud.textContent);
        if (!hud || Number(hud[1]) !== score || Number(hud[2]) !== se().highScore) hudMismatchesE += 1;
        if (se().waiting) keyLoopsE += 1;
        if (score !== lastE) {
          const delta = score - lastE;
          if (delta > 0) {
            const legal = delta === SCORE_KILL_PAYS || delta === SCORE_PARA_PAYS;
            book.eq(
              keyE,
              legal ? delta : 0,
              delta,
              `★盲136E-rule — pump ${i}: the ★denomination★ ledger pays ${SCORE_KILL_PAYS} for a downed `
                + `flier and ${SCORE_PARA_PAYS} for a parachutist landing; a rise of ${delta} is not on `
                + `that table`,
            );
            if (delta === SCORE_KILL_PAYS + SCORE_PARA_PAYS || delta === 2 * SCORE_KILL_PAYS) {
              foldedE += 1;
            }
            if (delta === SCORE_KILL_PAYS) {
              pays5 += 1;
              if (first5 < 0) first5 = i;
            } else if (delta === SCORE_PARA_PAYS) {
              pays2 += 1;
              if (first2 < 0) first2 = i;
            }
          } else {
            book.eq(
              keyE,
              -delta,
              SCORE_SHOT_COSTS,
              `★盲136E-rule — pump ${i}: on the ★denomination★ ledger a round must still cost exactly `
                + `${SCORE_SHOT_COSTS}, got ${-delta}`,
            );
            costsE += 1;
          }
          if (score > maxE) {
            maxE = score;
            maxAtE = i;
          }
          lastE = score;
        }
      }
      book.eq(
        keyE,
        hudMismatchesE,
        0,
        `★盲136E-hud — the HUD must print its own core's score on every pump of the ★denomination★ `
          + `ledger too (${hudMismatchesE} pumps did not)`,
      );
      book.eq(
        keyE,
        keyLoopsE,
        0,
        `★盲136E-life — the sparse cadence has to stay inside one life as well, or the numbers below `
          + `describe something else (read ${keyLoopsE} key-loop pumps)`,
      );
      book.eq(
        keyE,
        foldedE,
        0,
        `★盲136E-single — no pump of the ★denomination★ ledger may fold two transactions into one `
          + `rise (read ${foldedE}; 照登：C 本那枚相位实测能折出 +10，本表这枚节拍上没有)`,
      );
      book.ok(
        keyE,
        pays2 >= 1,
        `★盲136E-second — the second denomination must be ★earned★ on this ledger, not merely declared `
          + `by the table above (read ${pays2} rise(s) of +${SCORE_PARA_PAYS})`,
      );
      book.eq(
        keyE,
        SCORE_KILL_PAYS * pays5 + SCORE_PARA_PAYS * pays2 - SCORE_SHOT_COSTS * costsE,
        se().score,
        `★盲136E-identity — the whole board must be reproducible from the ★two★ denominations plus the `
          + `shot cost alone: ${SCORE_KILL_PAYS}*${pays5} + ${SCORE_PARA_PAYS}*${pays2} - `
          + `${SCORE_SHOT_COSTS}*${costsE} = `
          + `${SCORE_KILL_PAYS * pays5 + SCORE_PARA_PAYS * pays2 - SCORE_SHOT_COSTS * costsE} while the `
          + `core ended this ride on ${se().score}`,
      );
      book.eq(
        keyE,
        first5,
        wantE.first5,
        `★盲136E-first5 — which pump the FIRST +${SCORE_KILL_PAYS} (a downed flier) lands on (read `
          + `${first5}, pinned ${wantE.first5})`,
      );
      book.eq(
        keyE,
        first2,
        wantE.first2,
        `★盲136E-first2 — and which pump the FIRST +${SCORE_PARA_PAYS} (a parachutist reaching the `
          + `ground) lands on (read ${first2}, pinned ${wantE.first2})`,
      );
      book.eq(
        keyE,
        pays5,
        wantE.pays5,
        `★盲136E-pays5 — how many +${SCORE_KILL_PAYS} rises the ★denomination★ ledger counted (read `
          + `${pays5}, pinned ${wantE.pays5})`,
      );
      book.eq(
        keyE,
        pays2,
        wantE.pays2,
        `★盲136E-pays2 — how many +${SCORE_PARA_PAYS} rises it counted (read ${pays2}, pinned `
          + `${wantE.pays2}; 摘掉 `+ `SCORE_CADENCE_E 这枚稀节拍这一枚就归零)`,
      );
      book.eq(
        keyE,
        costsE,
        wantE.costs,
        `★盲136E-costs — how many rounds the ★denomination★ ledger paid for (read ${costsE}, pinned `
          + `${wantE.costs})`,
      );
      book.eq(
        keyE,
        maxE,
        wantE.max,
        `★盲136E-max — the highest score the ★denomination★ ledger ever showed (read ${maxE}, pinned `
          + `${wantE.max})`,
      );
      book.eq(
        keyE,
        maxAtE,
        wantE.maxAt,
        `★盲136E-maxAt — and the pump it reached that peak on (read ${maxAtE}, pinned ${wantE.maxAt})`,
      );
      book.eq(
        keyE,
        se().score,
        wantE.final,
        `★盲136E-final — where the ★denomination★ ride ends (read ${se().score}, pinned ${wantE.final})`,
      );
      /* ★第五本账必须真是第五本★ — 六枚共表读数逐枚与 A／B 两本★实测不等★⇒ 各立 6 枚；与 C 本
       * 差一枚＝semantic 的 `final` 两边都是 6★（巧合不立 notEq，【P363a】 口径）⇒ 5 枚；与 D 本
       * 差一枚＝domain 的 `pays5` 与 D 的 `kills` 同为 3★（同理不立）⇒ 5 枚。 */
      book.notEq(
        keyE,
        first5,
        want.firstKill,
        `★盲136E-vs-A — the denomination ledger must reach its first flier on a DIFFERENT pump than `
          + `cadence A did (both read ${first5})`,
      );
      book.notEq(
        keyE,
        pays5,
        want.kills,
        `★盲136E-vs-A — and down a DIFFERENT number of fliers than cadence A (both read ${pays5})`,
      );
      book.notEq(
        keyE,
        costsE,
        want.costs,
        `★盲136E-vs-A — and pay for a DIFFERENT number of rounds than cadence A (both read ${costsE})`,
      );
      book.notEq(
        keyE,
        maxE,
        want.max,
        `★盲136E-vs-A — and peak at a DIFFERENT score than cadence A (both read ${maxE})`,
      );
      book.notEq(
        keyE,
        maxAtE,
        want.maxAt,
        `★盲136E-vs-A — peaking on a DIFFERENT pump than cadence A (both read ${maxAtE})`,
      );
      book.notEq(
        keyE,
        se().score,
        want.final,
        `★盲136E-vs-A — and end the ride on a DIFFERENT board than cadence A (both read ${se().score})`,
      );
      book.notEq(
        keyE,
        first5,
        wantB.firstKill,
        `★盲136E-vs-B — the denomination ledger must reach its first flier on a DIFFERENT pump than `
          + `cadence B did (both read ${first5})`,
      );
      book.notEq(
        keyE,
        pays5,
        wantB.kills,
        `★盲136E-vs-B — and down a DIFFERENT number of fliers than cadence B (both read ${pays5})`,
      );
      book.notEq(
        keyE,
        costsE,
        wantB.costs,
        `★盲136E-vs-B — and pay for a DIFFERENT number of rounds than cadence B (both read ${costsE})`,
      );
      book.notEq(
        keyE,
        maxE,
        wantB.max,
        `★盲136E-vs-B — and peak at a DIFFERENT score than cadence B (both read ${maxE})`,
      );
      book.notEq(
        keyE,
        maxAtE,
        wantB.maxAt,
        `★盲136E-vs-B — peaking on a DIFFERENT pump than cadence B (both read ${maxAtE})`,
      );
      book.notEq(
        keyE,
        se().score,
        wantB.final,
        `★盲136E-vs-B — and end the ride on a DIFFERENT board than cadence B (both read ${se().score})`,
      );
      book.notEq(
        keyE,
        first5,
        wantC.firstKill,
        `★盲136E-vs-C — the denomination ledger must reach its first flier on a DIFFERENT pump than `
          + `the phase ledger did (both read ${first5})`,
      );
      book.notEq(
        keyE,
        pays5,
        wantC.kills,
        `★盲136E-vs-C — and down a DIFFERENT number of fliers than the phase ledger (both read ${pays5})`,
      );
      book.notEq(
        keyE,
        costsE,
        wantC.costs,
        `★盲136E-vs-C — and pay for a DIFFERENT number of rounds than the phase ledger (both read `
          + `${costsE})`,
      );
      book.notEq(
        keyE,
        maxE,
        wantC.max,
        `★盲136E-vs-C — and peak at a DIFFERENT score than the phase ledger (both read ${maxE})`,
      );
      book.notEq(
        keyE,
        maxAtE,
        wantC.maxAt,
        `★盲136E-vs-C — peaking on a DIFFERENT pump than the phase ledger (both read ${maxAtE})`,
      );
      book.notEq(
        keyE,
        first5,
        wantD.firstKill,
        `★盲136E-vs-D — the denomination ledger must reach its first flier on a DIFFERENT pump than `
          + `the window ledger did (both read ${first5})`,
      );
      book.notEq(
        keyE,
        costsE,
        wantD.costs,
        `★盲136E-vs-D — and pay for a DIFFERENT number of rounds than the window ledger (both read `
          + `${costsE})`,
      );
      book.notEq(
        keyE,
        maxE,
        wantD.max,
        `★盲136E-vs-D — and peak at a DIFFERENT score than the window ledger (both read ${maxE})`,
      );
      book.notEq(
        keyE,
        maxAtE,
        wantD.maxAt,
        `★盲136E-vs-D — peaking on a DIFFERENT pump than the window ledger (both read ${maxAtE})`,
      );
      book.notEq(
        keyE,
        se().score,
        wantD.final,
        `★盲136E-vs-D — and end the ride on a DIFFERENT board than the window ledger (both read `
          + `${se().score})`,
      );
    });
  }
  book.flush(); /* ★盲153★ — every core has answered by here; only now may a red stop the arm. */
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

/** ★盲136 的第二本账（死亡段）【P362a】★ — A 本账里那两枚死法（domain 泵 2637 带 6 分、
 * semantic 泵 1946 带 8 分）是本工装此前★唯一★见过的死法。换 `SCORE_CADENCE_B` 再死一次：
 * 两枚核各自死在★别的泵★上、带着★别的分★（实测 domain 泵 3361 带 9、semantic 泵 2289 带 11），
 * 而"扣下扳机后板面一动不动""晋升恰好一次""晋升与开键循环同泵""high 就是那块板""HUD 同时
 * 报出这两个数"★五条在第二本账上一字不差地重演★。两本账的高分都★不等于 A 本★，"高分是 6/8
 * 这两枚常数"那种假读被两本账一起排除。 */
const HIGH_DEATH_B = {
  domain: { deathPump: 3361, high: 9 },
  semantic: { deathPump: 2289, high: 11 },
};

async function armHighScore() {
  const book = crossLedger("arm high score"); /* ★盲153★ */
  const engines = ["domain"];
  if (flavour()) engines.push("semantic");
  for (const engine of engines) {
    const want = HIGH_DEATH[engine];
    const script = SCORE_SCRIPT[engine];
    const dom = await boot(`?debug&engine=${engine}`);
    const s = () => dom.win.__sabotage.stats();
    book.eq(engine, s().engine, engine, `?engine=${engine} must be answered by that core`);
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(engine, () => {
      press(dom, "y");
      release(dom, "y");
      /* ★盲148【P347a】★ — same helper, same table; the death pump pinned below must not move. */
      const open = openLife(engine, (n) => pump(dom, n), s, () => dom.els.status.textContent, book);
      book.eq(engine, s().score, 0, "a fresh life opens at zero");
      book.eq(engine, s().highScore, 0, "a fresh page has not seen a scored life end yet");
    });
    for (let i = 0; i < script.maxAt; i += 1) {
      if (i % 7 < 3) press(dom, " ");
      else release(dom, " ");
      pump(dom, 1);
      book.eq(engine, s().highScore, 0, `pump ${i}: nobody has died yet, so nothing may be promoted`);
      book.eq(engine, s().waiting, false, `pump ${i}: this ride must still be inside its first life`);
    }
    release(dom, " ");
    const promotions = [];
    let deathPump = -1;
    let cyclesAtDeath = null;
    for (let i = script.maxAt; i < HIGH_DEATH_CAP; i += 1) {
      const before = s().highScore;
      pump(dom, 1);
      const after = s().highScore;
      if (after !== before) promotions.push({ at: i, from: before, to: after });
      // Trigger down, nothing in the air any more: the board the ride peaked at has to sit
      // still until the crash takes it. A core that bled points while idle, or paid out for
      // shots nobody fired, would go red here rather than in the total.
      book.eq(
        engine,
        s().score,
        script.max,
        `pump ${i}: with the trigger down the board must hold the peak it reached (${script.max})`,
      );
      if (s().waiting) {
        deathPump = i;
        cyclesAtDeath = s().cycles;
        break;
      }
    }
    book.ok(
      engine,
      deathPump >= 0,
      `putting the trigger down must end the life within ${HIGH_DEATH_CAP} pumps`,
    );
    book.eq(engine, deathPump, want.deathPump, "which pump the life ends on");
    book.eq(
      engine,
      promotions.length,
      1,
      `★the high score must be promoted exactly once, saw ${JSON.stringify(promotions)}`,
    );
    const promo = promotions[0];
    book.eq(engine, promo.from, 0, "and it is the first promotion this page has ever done");
    book.eq(engine, promo.to, want.high, "what the high score becomes");
    book.eq(
      engine,
      promo.at,
      deathPump,
      "the promotion becomes visible on the same pump the key loop opens on — one pump is as " +
        "fine a slice as the host can see, so this arm does NOT claim crash-before-promote; " +
        "that order is witnessed Rust-side (promote_high_score), and 盲134 says so",
    );
    const board = s().score;
    book.ok(
      engine,
      board > 0,
      `★the death has to carry points or this arm proves nothing — board was ${board}`,
    );
    book.eq(
      engine,
      board,
      script.max,
      `★the board a life dies on is the very peak armScore measured for this core (${script.max})★`,
    );
    book.eq(engine, promo.to, board, "★the high score becomes exactly the points on the board★");
    book.eq(
      engine,
      dom.els.hud.textContent,
      `score ${board} · high ${promo.to}`,
      `at the key loop the HUD must show both: ${dom.els.hud.textContent}`,
    );
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(engine, () => {
      press(dom, "y");
      release(dom, "y");
      /* ★盲149【P348a】★ — that `pump(dom, 60)` was the question fed to 59 spare pumps: a handover
       * that cost two pumps or twenty, or handed over the wrong sentence, answered
       * `waiting === false` either way. Counted and read now, with the same helper the first life
       * opened through. */
      const again = openAgain(
        engine,
        cyclesAtDeath,
        (n, ms) => pump(dom, n, ms),
        s,
        () => dom.els.status.textContent,
        book,
      );
      book.eq(engine, s().score, 0, "a new life opens at zero");
      book.eq(engine, s().highScore, promo.to, "★the promoted high rides across the host's restart★");
      book.eq(
        engine,
        dom.els.hud.textContent,
        `score 0 · high ${promo.to}`,
        `and the HUD keeps saying it: ${dom.els.hud.textContent}`,
      );
      console.log(
        `  arm high score (${engine.padEnd(8)}): board ${board} at death pump ${deathPump} · ` +
          `high ${promo.from}->${promo.to} at pump ${promo.at} · again @${again.again} ` +
          `(+${again.againCycles - cyclesAtDeath} cyc) · new life HUD "${dom.els.hud.textContent}" · ` +
          `lag ${again.zeroFrames}/${CLOCK_LAG_WINDOW}z max${again.maxFrameCycles}cyc spike${again.spikeFrameCycles}cyc win${again.windowCycles}cyc`,
      );
    });

    /* ★盲136 的上半【P362a】★ — 第二本死亡账（见 `HIGH_DEATH_B`）：换节拍再死一次。
     * ★另开 boot★ ⇒ A 本账那枚"唯一一次晋升"不被它碰；★另开 walk★ ⇒ 两本账互不吃对方的红。 */
    const wantB = HIGH_DEATH_B[engine];
    const scriptB = SCORE_SCRIPT_B[engine];
    const keyB = `${engine} 节拍 B`;
    const domB = await boot(`?debug&engine=${engine}`);
    const sb = () => domB.win.__sabotage.stats();
    book.ask(keyB, () => {
      press(domB, "y");
      release(domB, "y");
      openLife(engine, (n) => pump(domB, n), sb, () => domB.els.status.textContent, book);
      book.eq(
        keyB,
        sb().highScore,
        0,
        "★盲136B-promote — the second cadence opens a page that has not seen a scored life end yet",
      );
      for (let i = 0; i < scriptB.maxAt; i += 1) {
        if (i % SCORE_CADENCE_B[0] < SCORE_CADENCE_B[1]) press(domB, " ");
        else release(domB, " ");
        pump(domB, 1);
        book.eq(
          keyB,
          sb().highScore,
          0,
          `★盲136B-promote — pump ${i}: nobody has died yet on the second cadence, so nothing may ` +
            `be promoted`,
        );
        book.eq(
          keyB,
          sb().waiting,
          false,
          `★盲136B-life — pump ${i}: the second cadence's ride to its own peak must still be inside ` +
            `its first life`,
        );
      }
      release(domB, " ");
      const promotions = [];
      let deathPump = -1;
      let board = 0;
      for (let i = scriptB.maxAt; i < HIGH_DEATH_CAP; i += 1) {
        const before = sb().highScore;
        pump(domB, 1);
        const after = sb().highScore;
        if (after !== before) promotions.push({ at: i, from: before, to: after });
        /* 板面要守住★它自己★那本账的峰值——不是 A 本账的峰值。这是两本账之间最容易互相冒充的一处。 */
        book.eq(
          keyB,
          sb().score,
          scriptB.max,
          `★盲136B-hold — pump ${i}: with the trigger down the second cadence must hold the peak IT ` +
            `reached (${scriptB.max}), not the peak the first cadence happened to reach`,
        );
        if (sb().waiting) {
          deathPump = i;
          board = sb().score;
          break;
        }
      }
      book.ok(
        keyB,
        deathPump >= 0,
        `★盲136B-death — putting the trigger down must end the SECOND cadence's life within ` +
          `${HIGH_DEATH_CAP} pumps`,
      );
      book.eq(
        keyB,
        deathPump,
        wantB.deathPump,
        `★盲136B-death — which pump the SECOND cadence's life ends on (read ${deathPump}, pinned ` +
          `${wantB.deathPump})`,
      );
      book.eq(
        keyB,
        promotions.length,
        1,
        `★盲136B-promote — the second cadence must promote exactly once, saw ` +
          `${JSON.stringify(promotions)}`,
      );
      const promo = promotions[0] || { at: -1, from: -1, to: -1 };
      book.eq(keyB, promo.from, 0, "★盲136B-promote — and it is that page's first promotion too");
      book.eq(
        keyB,
        promo.to,
        wantB.high,
        `★盲136B-high — what the high score becomes under the SECOND cadence (read ${promo.to}, ` +
          `pinned ${wantB.high})`,
      );
      book.eq(
        keyB,
        promo.at,
        deathPump,
        `★盲136B-promote — the second cadence's promotion becomes visible on the very pump its key ` +
          `loop opens on (one pump is as fine a slice as the host can see — 盲134 口径)`,
      );
      book.eq(
        keyB,
        board,
        scriptB.max,
        `★盲136B-board — the board the second cadence dies on is its own peak (${scriptB.max})`,
      );
      book.eq(keyB, promo.to, board, "★盲136B-board — and its high score becomes exactly that board");
      book.eq(
        keyB,
        domB.els.hud.textContent,
        `score ${board} · high ${promo.to}`,
        `★盲136B-hud — at the second cadence's key loop the HUD must show both: ` +
          `${domB.els.hud.textContent}`,
      );
      /* ★两本账必须真是两本★ — 死在不同泵、留下不同的分。牙表 `cadence-A-as-B` 换回 A 的节拍，
       * 这两枚 notEq 必须当场红：否则"再死一次"只是把同一枚事故数了两遍。 */
      book.notEq(
        keyB,
        deathPump,
        HIGH_DEATH[engine].deathPump,
        `★盲136B-vs-A — the second cadence must die on a DIFFERENT pump than the first one did ` +
          `(both read ${deathPump} ⇒ one accident counted twice)`,
      );
      book.notEq(
        keyB,
        wantB.high,
        HIGH_DEATH[engine].high,
        `★盲136B-vs-A — and leave a DIFFERENT number behind (both pinned ${HIGH_DEATH[engine].high} ` +
          `would make the high score a constant instead of a reading)`,
      );
    });

    /* ★盲136 的下半·死亡段【P364a】★ — "死亡段能否也吃相位"的答案（见 `HIGH_DEATH_D`）：骑的
     * 仍是 C 本组合，在 C 本自己的峰值泵放下扳机。★另开 boot★ ⇒ 前两本账的"唯一一次晋升"
     * 不被它碰；★另开 walk★ ⇒ 三本死法互不吃对方的红。 */
    const wantDd = HIGH_DEATH_D[engine];
    const scriptC = SCORE_SCRIPT_C[engine];
    const keyDd = `${engine} 相位死 D`;
    const domDd = await boot(`?debug&engine=${engine}`);
    const sd = () => domDd.win.__sabotage.stats();
    book.ask(keyDd, () => {
      press(domDd, "y");
      release(domDd, "y");
      openLife(engine, (n) => pump(domDd, n), sd, () => domDd.els.status.textContent, book);
      book.eq(
        keyDd,
        sd().highScore,
        0,
        "★盲136D死-promote — the phase ride opens a page that has not seen a scored life end yet",
      );
      for (let i = 0; i < scriptC.maxAt; i += 1) {
        if (i >= SCORE_PHASE_D && (i - SCORE_PHASE_D) % SCORE_CADENCE_B[0] < SCORE_CADENCE_B[1]) {
          press(domDd, " ");
        } else {
          release(domDd, " ");
        }
        pump(domDd, 1);
        book.eq(
          keyDd,
          sd().highScore,
          0,
          `★盲136D死-promote — pump ${i}: nobody has died yet on the phase ride, so nothing may ` +
            `be promoted`,
        );
        book.eq(
          keyDd,
          sd().waiting,
          false,
          `★盲136D死-life — pump ${i}: the phase ride to its own peak must still be inside its ` +
            `first life`,
        );
      }
      release(domDd, " ");
      const promotions = [];
      let deathPump = -1;
      let board = 0;
      for (let i = scriptC.maxAt; i < HIGH_DEATH_CAP; i += 1) {
        const before = sd().highScore;
        pump(domDd, 1);
        const after = sd().highScore;
        if (after !== before) promotions.push({ at: i, from: before, to: after });
        /* 板面要守住★C 本账自己★那枚峰值——相位账不是别的账的副本（【P362a】 同一处教训）。 */
        book.eq(
          keyDd,
          sd().score,
          scriptC.max,
          `★盲136D死-hold — pump ${i}: with the trigger down the phase ride must hold the peak IT ` +
            `reached (${scriptC.max}), not the peak another ledger happened to reach`,
        );
        if (sd().waiting) {
          deathPump = i;
          board = sd().score;
          break;
        }
      }
      book.ok(
        keyDd,
        deathPump >= 0,
        `★盲136D死-death — putting the trigger down must end the phase ride within ` +
          `${HIGH_DEATH_CAP} pumps`,
      );
      book.eq(
        keyDd,
        deathPump,
        wantDd.deathPump,
        `★盲136D死-death — which pump the phase ride ends on (read ${deathPump}, pinned ` +
          `${wantDd.deathPump})`,
      );
      book.eq(
        keyDd,
        promotions.length,
        1,
        `★盲136D死-promote — the phase ride must promote exactly once, saw ` +
          `${JSON.stringify(promotions)}`,
      );
      const promoD = promotions[0] || { at: -1, from: -1, to: -1 };
      book.eq(keyDd, promoD.from, 0, "★盲136D死-promote — and it is that page's first promotion too");
      book.eq(
        keyDd,
        promoD.to,
        wantDd.high,
        `★盲136D死-high — what the high score becomes on the phase ride (read ${promoD.to}, ` +
          `pinned ${wantDd.high})`,
      );
      book.eq(
        keyDd,
        promoD.at,
        deathPump,
        `★盲136D死-promote — the phase ride's promotion becomes visible on the very pump its key ` +
          `loop opens on (盲134 口径)`,
      );
      book.eq(
        keyDd,
        board,
        scriptC.max,
        `★盲136D死-board — the phase ride dies on its own peak (${scriptC.max})`,
      );
      book.eq(
        keyDd, promoD.to, board, "★盲136D死-board — and its high score becomes exactly that board");
      book.eq(
        keyDd,
        domDd.els.hud.textContent,
        `score ${board} · high ${promoD.to}`,
        `★盲136D死-hud — at the phase ride's key loop the HUD must show both: ` +
          `${domDd.els.hud.textContent}`,
      );
      /* ★相位死法必须既是第二本死法的对立面、也是第一本的★ —— 四个数逐枚实测不同；牙
       * `phase-0-as-D` 把相位退回 0（塌回 B 死法）必须当场撞上 vs-B 这两枚。 */
      book.notEq(
        keyDd,
        deathPump,
        HIGH_DEATH[engine].deathPump,
        `★盲136D死-vs-A — the phase ride must die on a DIFFERENT pump than cadence A died on ` +
          `(both read ${deathPump} ⇒ one accident counted twice)`,
      );
      book.notEq(
        keyDd,
        wantDd.high,
        HIGH_DEATH[engine].high,
        `★盲136D死-vs-A — and leave a DIFFERENT number behind than cadence A (both pinned ` +
          `${HIGH_DEATH[engine].high})`,
      );
      book.notEq(
        keyDd,
        deathPump,
        HIGH_DEATH_B[engine].deathPump,
        `★盲136D死-vs-B — and a DIFFERENT pump than cadence B died on (both read ${deathPump} ⇒ ` +
          `the opening phase would change nothing about death)`,
      );
      book.notEq(
        keyDd,
        wantDd.high,
        HIGH_DEATH_B[engine].high,
        `★盲136D死-vs-B — and a DIFFERENT number than cadence B left behind (both read ` +
          `${wantDd.high})`,
      );
    });
  }
  book.flush(); /* ★盲153★ — every core has answered by here; only now may a red stop the arm. */
}

/** ★【P342a】Two cores, one host process, one key script, one interleaved pump loop —
 * and the honest answer to what 盲130/盲135 asked for.
 *
 * The queued shape was "both cores must pay the +5 on ★the same pump★ / die on ★the same
 * pump★". Measured, that is a ★false★ proposition, and pinning it would have manufactured
 * a false witness: `main.js` advances each core by what that core's own clock owes, so the
 * same script reaches the first kill on pump 261 of one core and pump 286 of the other, and
 * ends the two lives on pump 2249 and pump 3166. What ★is★ true was unwitnessed until now,
 * and this arm pins that instead:
 *
 *  1. ★The title picture is the same bytes on both cores★ — a full 215,040-byte compare,
 *     cross-checked against `RIDE_READINGS.titleLit`, so the two tables read each other.
 *  2. ★The rules are shared, the frames are not★ — one script drives both cores; every
 *     score transition is checked ★per transaction★ against `SCORE_KILL_PAYS` /
 *     `SCORE_SHOT_COSTS`; the first kill and the peak are checked against `SCORE_SCRIPT`
 *     rather than re-derived here; and each HUD agrees with its own core's `stats()` on
 *     every one of the 2,249 pumps both lives last.
 *  3. ★The playing picture is not equivalent, and this harness's own hash cannot see it★ —
 *     the second painted frame already differs byte-for-byte (lit counts from pump 3),
 *     while the sampled hash called 1,034 of those frames "equal".
 *
 * What the arm does ★not★ claim (照登，别读成已覆盖)：盲137 the play segment's pixel
 * equivalence is still only witnessed in Rust (`sabotage-wasm/tests/domain.rs`); this arm
 * pins the opposite direction — that the shipped page shows a difference. 盲138 the
 * `?debug` surface exposes `engine/waiting/pc/cycles/score/highScore/spkr` and ★nothing
 * about which objects pay★, so 盲130's original shape (two cores whose scoring-object sets
 * diverge while their totals agree) has no host-side witness at all. 盲139 `pumpIn`
 * rebinding globals is a fixture convention: a real page has one host, so nothing in
 * `main.js` is required to survive two of them. And 盲136 again — this cadence is its own
 * ledger: both lives here end with 0 on the board, so ★no high score is promoted in this
 * arm★; promotion belongs to `armHighScore`.
 *
 * Tooth: share one canvas between the two hosts (or paint the title buffer while playing)
 * and judgment 1 or 3 goes red; freeze a HUD and judgment 2 goes red; retarget a core's
 * clock and the death pumps go red.
 */
const CROSS_CAP = 6000;
/** Measured on the local `oracle` build under the arm's own script, and re-read off the
 * pkg GitHub Pages ships (see 【P342b】's hosted reading): `firstKill` / `max` / `maxAt`
 * are ★the same numbers★ `SCORE_SCRIPT` records for the same fire cadence, which is how
 * the two tables check each other. `advances` counts the pumps on which that core's clock
 * actually moved — `main.js` rides a fixed timestep, so most pumps advance nothing. */
const CROSS_CORE = {
  domain: {
    firstKill: 261,
    kills: 9,
    costs: 45,
    max: 6,
    maxAt: 792,
    deathPump: 2249,
    cyclesAtDeath: 38684700,
    boardAtDeath: 0,
    highAtDeath: 0,
    advances: 807,
  },
  semantic: {
    firstKill: 286,
    kills: 16,
    costs: 80,
    max: 8,
    maxAt: 431,
    deathPump: 3166,
    cyclesAtDeath: 55544585,
    boardAtDeath: 0,
    highAtDeath: 0,
    advances: 1157,
  },
};
/** The picture, as bytes rather than as a sampled digest. */
const CROSS_PICTURE = {
  titleLit: 14359,
  titleHash: 3073594317,
  bothAlivePumps: 2249,
  byteEqualFrames: 8,
  firstByteDiffPump: 1,
  firstLitDiffPump: 3,
  hashBlindPumps: 1034,
};

async function armCrossCore() {
  if (!flavour()) {
    console.log(
      "  arm cross core     : skipped — this pkg links no machine core to run beside the domain core",
    );
    return;
  }
  const book = crossLedger("arm cross core"); /* ★盲153★ */
  const a = await boot("?debug&engine=domain");
  const b = await boot("?debug&engine=semantic");
  const cores = [
    { name: "domain", dom: a, want: CROSS_CORE.domain },
    { name: "semantic", dom: b, want: CROSS_CORE.semantic },
  ];
  for (const c of cores) {
    c.stats = () => c.dom.win.__sabotage.stats();
    c.seen = {
      firstKill: -1,
      kills: 0,
      costs: 0,
      max: 0,
      maxAt: -1,
      deathPump: -1,
      cyclesAtDeath: null,
      boardAtDeath: null,
      highAtDeath: null,
      hudMismatches: 0,
      advances: 0,
      lastCycles: 0,
      lastScore: 0,
    };
    book.eq(c.name, c.stats().engine, c.name, `?engine=${c.name} must be answered by that core`);
  }

  /* Judgment 1: the title page the two hosts paint is one and the same picture. */
  assert.equal(
    CROSS_PICTURE.titleLit,
    RIDE_READINGS.titleLit,
    "★the cross-core table and the ride table must agree about the title page★",
  );
  for (const c of cores) {
    book.eq(
      c.name,
      litPixels(c.dom.painted),
      CROSS_PICTURE.titleLit,
      `the ${c.name} title must light the pinned number of pixels`,
    );
    book.eq(
      c.name,
      c.dom.painted.hash,
      CROSS_PICTURE.titleHash,
      `the ${c.name} title picture must hash to the pinned digest`,
    );
  }
  assert.equal(
    firstByteDiff(a.painted.data, b.painted.data),
    -1,
    "★the title picture must be the same bytes on both cores★",
  );
  const titleLit = litPixels(a.painted);

  for (const c of cores) {
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(c.name, () => {
      press(c.dom, "y");
      release(c.dom, "y");
      /* ★盲148【P347a】★ — counted, not assumed: this arm used to assert a boolean after a fixed
       * `pumpIn(c.dom, 10)`, which a host leaving the key loop a pump early or late answered the
       * same way. */
      c.open = openLife(c.name, (n) => pumpIn(c.dom, n), c.stats, () => c.dom.els.status.textContent, book);
      book.eq(c.name, c.seen.lastScore, 0, "a fresh life opens at zero");
    });
  }

  let bothAlive = 0;
  let byteEqualFrames = 0;
  let firstByteDiffPump = -1;
  let firstLitDiffPump = -1;
  let hashBlindPumps = 0;
  for (let i = 0; i < CROSS_CAP; i += 1) {
    const down = i % 7 < 3;
    for (const c of cores) {
      if (c.seen.deathPump < 0) {
        if (down) press(c.dom, " ");
        else release(c.dom, " ");
      }
      pumpIn(c.dom, 1);
    }
    for (const c of cores) {
      const st = c.stats();
      const hud = /^score (\d+) · high (\d+)$/.exec(c.dom.els.hud.textContent);
      if (!hud || Number(hud[1]) !== st.score || Number(hud[2]) !== st.highScore) {
        c.seen.hudMismatches += 1;
      }
      if (st.cycles !== c.seen.lastCycles) c.seen.advances += 1;
      c.seen.lastCycles = st.cycles;
      if (c.seen.deathPump >= 0) continue;
      if (st.score !== c.seen.lastScore) {
        const delta = st.score - c.seen.lastScore;
        if (delta > 0) {
          book.eq(
            c.name,
            delta,
            SCORE_KILL_PAYS,
            `${c.name} pump ${i}: a downed flier must pay exactly ${SCORE_KILL_PAYS}, got ${delta}`,
          );
          c.seen.kills += 1;
          if (c.seen.firstKill < 0) c.seen.firstKill = i;
        } else {
          book.eq(
            c.name,
            -delta,
            SCORE_SHOT_COSTS,
            `${c.name} pump ${i}: a round must cost exactly ${SCORE_SHOT_COSTS}, got ${-delta}`,
          );
          c.seen.costs += 1;
        }
        if (st.score > c.seen.max) {
          c.seen.max = st.score;
          c.seen.maxAt = i;
        }
        c.seen.lastScore = st.score;
      }
      if (st.waiting) {
        c.seen.deathPump = i;
        c.seen.cyclesAtDeath = st.cycles;
        c.seen.boardAtDeath = st.score;
        c.seen.highAtDeath = st.highScore;
      }
    }
    if (cores.every((c) => c.seen.deathPump < 0)) {
      bothAlive += 1;
      const diff = firstByteDiff(a.painted.data, b.painted.data);
      if (diff < 0) byteEqualFrames += 1;
      else if (firstByteDiffPump < 0) firstByteDiffPump = i;
      if (litPixels(a.painted) !== litPixels(b.painted) && firstLitDiffPump < 0) {
        firstLitDiffPump = i;
      }
      if (a.painted.hash === b.painted.hash && diff >= 0) hashBlindPumps += 1;
    }
    if (cores.every((c) => c.seen.deathPump >= 0)) break;
  }
  assert.ok(cores.every((c) => c.seen.deathPump >= 0), "both lives must end inside the cap");

  /* Judgment 2: shared rules, unshared frames. */
  for (const c of cores) {
    const s = c.seen;
    const want = c.want;
    const script = SCORE_SCRIPT[c.name];
    book.eq(c.name, s.hudMismatches, 0, `the ${c.name} HUD must print its own core's numbers on every pump (${s.hudMismatches} pumps did not)`);
    book.eq(c.name, s.firstKill, want.firstKill, `which pump the ${c.name} core pays its first +5 on`);
    book.eq(c.name, s.firstKill, script.firstKill, `★the cross-core run must reproduce armScore's first kill for ${c.name}★`);
    book.eq(c.name, s.kills, want.kills, `how many fliers ${c.name} downed on this script`);
    book.eq(c.name, s.costs, want.costs, `how many rounds ${c.name} paid for on this script`);
    book.eq(c.name, s.max, script.max, `the peak ${c.name} reached must equal armScore's reading`);
    book.eq(c.name, s.maxAt, script.maxAt, `and the pump it reached it on`);
    book.eq(c.name, s.deathPump, want.deathPump, `which pump the ${c.name} life ends on`);
    book.eq(c.name, s.cyclesAtDeath, want.cyclesAtDeath, `how far ${c.name}'s own clock rode to that pump`);
    book.eq(c.name, s.advances, want.advances, `how many pumps actually advanced the ${c.name} core`);
    book.eq(
      c.name,
      s.boardAtDeath,
      want.boardAtDeath,
      `this cadence ends the ${c.name} life with nothing on the board (盲136: another cadence is another ledger)`,
    );
    book.eq(
      c.name,
      s.highAtDeath,
      want.highAtDeath,
      `so nothing is promoted on this script — promotion is armHighScore's witness`,
    );
  }
  assert.notEqual(
    cores[0].seen.deathPump,
    cores[1].seen.deathPump,
    "★'both cores die on the same pump' is a false proposition under this host (盲135): " +
      "the two clocks advance at different rates, so the lives must end on different pumps★",
  );

  /* Judgment 3: the playing picture is not equivalent — in bytes, not in a digest. */
  assert.equal(bothAlive, CROSS_PICTURE.bothAlivePumps, "how long both lives were on screen at once");
  assert.equal(
    firstByteDiffPump,
    CROSS_PICTURE.firstByteDiffPump,
    "★the playing picture must diverge in bytes on the second painted frame★",
  );
  assert.equal(byteEqualFrames, CROSS_PICTURE.byteEqualFrames, "how many playing frames were byte-identical");
  assert.equal(firstLitDiffPump, CROSS_PICTURE.firstLitDiffPump, "and the pump the lit-pixel counts split on");
  assert.equal(
    hashBlindPumps,
    CROSS_PICTURE.hashBlindPumps,
    "★how many byte-different frames `painted.hash` called equal — the reason a pixel claim " +
      "here compares bytes (盲137: play-segment equivalence still belongs to the Rust witness)★",
  );

  /* ★盲149【P348a】★ — the ride stops where 【P342a】 stopped it (both cores parked), so everything
   * past that line used to be outside this arm. Ask each parked core for the life it owes: same
   * helper, same table, one pump at a time. */
  for (const c of cores) {
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(c.name, () => {
      press(c.dom, "y");
      release(c.dom, "y");
      c.again = openAgain(
        c.name,
        c.seen.lastCycles,
        (n, ms) => pumpIn(c.dom, n, ms),
        c.stats,
        () => c.dom.els.status.textContent,
        book,
      );
    });
  }
  book.flush(); /* ★盲153★ — every core has answered by here; only now may a red stop the arm. */

  console.log(
    `  arm cross core     : title bytes identical (${titleLit} px) · play bytes ` +
      `differ from pump ${firstByteDiffPump} (${byteEqualFrames}/${bothAlive} frames equal, ` +
      `hash blind on ${hashBlindPumps}) · +${SCORE_KILL_PAYS} at pump ` +
      `${cores[0].seen.firstKill}/${cores[1].seen.firstKill} · deaths ` +
      `${cores[0].seen.deathPump}/${cores[1].seen.deathPump} · again ` +
      `${cores.map((c) => `@${c.again.again}(+${c.again.againCycles - c.seen.lastCycles}cyc)`).join("/")} · ` +
      `HUD agreed every pump · lag ` +
      `${cores.map((c) => `${c.again.zeroFrames}z/${c.again.maxFrameCycles}max/${c.again.spikeFrameCycles}spk/${c.again.windowCycles}cyc`).join("/")}`,
  );
}

/** ★【P344a】盲135 restated into a proposition that is actually true, and then witnessed.
 *
 * 【P341a】asked "do both cores die on the same pump"; 【P342a】measured that they do not —
 * and cannot — because `main.js` pays each core what that core's own clock owes. So the
 * queued shape for 盲135 was restated: not "the same pump", but ★the same order of
 * lifecycle events in each core, each on its own pump★. Nothing witnessed that until now:
 * `armScore` refuses to die on purpose (`keyLoops === 0`), `armHighScore` rides ★one★ core
 * per process, and `armCrossCore` rides two cores but on a cadence where the board is empty
 * at death, so ★nothing is promoted in it at all★ (盲136's ledger). This arm is the first
 * place that holds two cores, one process, a death, a promotion and a restart at the same
 * time — which is precisely the shape where a host could hand one core's high score to the
 * other and every previous witness would stay green. It can: the harness imports a ★fresh
 * module instance per boot★, so a high score that leaked through module scope is invisible
 * to an arm that only ever runs one core at a time (【P344b】's control tooth).
 *
 * Pinned, per core ★and★ for both cores together:
 *  1. every score transition is exactly +5 / -1 (`SCORE_KILL_PAYS` / `SCORE_SHOT_COSTS`) —
 *     per transaction, not per total;
 *  2. ★nothing is promoted while a life is still running★: on every pump where that core
 *     still answers `waiting === false` — 2,637 pumps for domain, 1,946 for semantic, both
 *     counted by this arm and pinned — its high is re-read and must still be 0. The crash
 *     pump is exempt, and that exemption describes the host's resolution rather than the
 *     core: measured, `promote` lands on ★the same pump★ as `death` on both cores, and a
 *     pump is the finest slice `main.js` exposes (盲134);
 *  3. the six lifecycle events fall in one fixed order, pinned twice over — ★one★ literal
 *     relation table applied to both cores (that is the "same order" half) plus each core's
 *     ★own★ pump numbers (that is the "different times" half);
 *  4. the promoted number is that ride's own peak (`SCORE_SCRIPT[core].max`, so the two
 *     tables check each other) and the HUD prints the dying board next to it ★before★
 *     anything restarts;
 *  5. after `y` the very next pump answers it — the life restarts on `death + 1` on both
 *     cores, opens at 0, and keeps ★its own★ high: domain 6, semantic 8. Never 8/8, never
 *     6/6, which is the leak this shape exists to catch;
 *  6. ★【P346a】the opening is measured, not assumed (盲145)★: both hosts leave the key loop on
 *     pump 2 of their own life, having paid 47,700 nominal cycles (domain) and 872,114 bus
 *     cycles (semantic), and the play-keys sentence is handed over on that same pump. Three
 *     readings of one pump, each pinned per core — where 【P344a】 had the constant `-1`.
 *
 * `death <= promote` is `<=` on purpose: a pump is the finest slice `main.js` exposes
 * (盲134), so this arm claims "never after", never "strictly before" — the order ★inside★ a
 * pump belongs to the Rust witnesses in `sabotage-domain/src/lifecycle_tests.rs` (【P343a】).
 *
 * What it does NOT claim (照登, 别读成已覆盖): 盲136 — the death is whatever this cadence
 * happens to meet, another cadence is another ledger; 盲134 — nothing inside a pump;
 * 盲138 — `?debug` still exposes no scoring objects, so two cores whose object sets diverge
 * while their totals agree stay invisible; 盲139 — `pumpIn` rebinding stays a fixture
 * convention, not a product guarantee; 盲144 — this arm pins the order of the six
 * ★host-visible★ events, so an order inside one pump of the shipped host (HUD write vs
 * `stats()` write vs the key-loop transition) has no host-side witness at all; and the new
 * 盲148 — 【P346a】 reads the opening in ★this★ arm only. `armScore`, `armHighScore`,
 * `armCrossCore` and `armCrossScreen` still open their lives with a fixed `pumpIn(dom, N)` and
 * never count the pump the key loop ends on, so a host that started a life a pump early or late
 * is witnessed by one arm's row, not by the fixture.
 */
/** Which pump of a host's own life the fixture is on, counted in `frame()` calls: the pump
 * `boot()` feeds to stamp `lastTs` (`main.js:216` returns out of the very first frame for
 * exactly that) plus the opening pumps that follow. 盲145 did not change how many pumps the
 * opening gets — it changed whether anything ★reads★ what happens inside them. */
const CROSS_ORDER_BOOT_PUMPS = 1;
const CROSS_ORDER_OPEN_PUMPS = 10;
const CROSS_ORDER_CAP = 6000;
/** The lifecycle events this arm can see from the host, in the order the pinning below
 * walks them. An explicit list rather than `Object.keys(ev)`, because this same order is
 * what the two cores are compared on. */
const CROSS_ORDER_KINDS = ["start", "firstKill", "peak", "death", "promote", "reprint", "restart"];
/** One table, both cores — the "same order" half of 盲135. `<` / `<=` is the host's honest
 * resolution: a pump is the finest slice `main.js` exposes, so "death then promote" and
 * "promote then the HUD reprint" are pinned as `<=`, never as `<`. */
const CROSS_ORDER_RELATIONS = [
  /* 【P346a】: this first row used to compare a constant against a measurement. Both sides are
   * readings now, in one currency (pumps of that host's own life). */
  ["start", "firstKill", "<"],
  ["firstKill", "peak", "<"],
  ["peak", "death", "<"],
  ["death", "promote", "<="],
  ["promote", "reprint", "<="],
  ["reprint", "restart", "<"],
];
/** The "different times" half, measured on the local `oracle` build under this arm's own
 * script (`i % 7 < 3` down until that core's own `SCORE_SCRIPT.maxAt`, then the trigger
 * down until the crash, then one `y`).
 *
 * ★【P346a】The currency of every number in this table is one thing: how many times that host has
 * run `frame()`.★ 【P344a】 counted the scripted ride from 0 and wrote `start: -1`, because a
 * ride index and the opening before it could not share a number — which made `start` the one row
 * in the table that was a numbering rather than a measurement (盲145), and no tooth could move
 * it. Reading the opening instead of assuming it moved every other number here by exactly the
 * pumps 【P344a】 fed but never counted; the assert inside the ride re-checks that offset on
 * every pump, so a real shift in the ride and a bookkeeping shift stay two different failures.
 *
 * `start` / `startCycles` / `startStatus` are three readings of one pump: which pump the key loop
 * stopped being answered on, what that core's own clock had paid by then, and what the host told
 * the user on that pump. `high` / `boardAtDeath` are
 * each core's ★own★ numbers — 6 and 8, and 8/8 or 6/6 is exactly what this row is there to
 * catch. */
const CROSS_ORDER = {
  domain: {
    start: 2,
    startCycles: 47700,
    startStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
    firstKill: 273,
    peak: 804,
    death: 2649,
    promote: 2649,
    reprint: 2649,
    restart: 2650,
    high: 6,
    boardAtDeath: 6,
    peakHolds: 1845,
  },
  semantic: {
    start: 2,
    startCycles: 872114,
    startStatus: "D/F or arrows: aim \u00b7 Space: fire \u00b7 R: reset \u00b7 M: mute",
    firstKill: 298,
    peak: 443,
    death: 1958,
    promote: 1958,
    reprint: 1958,
    restart: 1959,
    high: 8,
    boardAtDeath: 8,
    peakHolds: 1515,
  },
};

async function armCrossOrder() {
  if (!flavour()) {
    console.log(
      "  arm cross order  : skipped — this pkg links no machine core, so there is no second core to share the order with",
    );
    return;
  }
  const book = crossLedger("arm cross order"); /* ★盲153★ */
  const a = await boot("?debug&engine=domain");
  const b = await boot("?debug&engine=semantic");
  const cores = [
    { name: "domain", dom: a, want: CROSS_ORDER.domain },
    { name: "semantic", dom: b, want: CROSS_ORDER.semantic },
  ];
  for (const c of cores) {
    c.stats = () => c.dom.win.__sabotage.stats();
    c.script = SCORE_SCRIPT[c.name];
    c.ev = { start: -1, firstKill: -1, peak: -1, death: -1, promote: -1, reprint: -1, restart: -1 };
    c.overStatus = null;
    c.cyclesAtDeath = null;
    c.restartCycles = null;
    c.restartStatus = null;
    c.seen = { lastScore: 0, hudMismatches: 0, zerosBeforeDeath: 0, peakHolds: 0, pressedY: false };
    /* ★盲153【P354a】★ asked for a whole ★walk★ per core;【P354a】booked one in the other two
     * cross arms and forgot this one, and the tail floor never noticed (盲156). So the opening
     * is walked here — verbatim, the reads themselves are unchanged. */
    book.ask(c.name, () => {
    book.eq(c.name, c.stats().engine, c.name, `?engine=${c.name} must be answered by that core`);
    book.eq(c.name, c.stats().highScore, 0, `a fresh ${c.name} host has not seen a scored life end yet`);
    press(c.dom, "y");
    release(c.dom, "y");
    /* ★盲145★ — the opening is a ★reading★ now. 【P344a】 fed `pumpIn(c.dom, 10)` and then
     * asked a boolean, so the spare pumps swallowed the question: a host that leaves the key
     * loop one pump later (or two pumps earlier) answered `waiting === false` either way, and
     * the arm line still printed `start@-1`. That is what 盲145 recorded — a numbering passed
     * off as a measurement. So: pump ★one at a time★ and count the pump the key loop stops
     * being answered on, plus what that core's own clock says it has paid by then. */
    c.pump = CROSS_ORDER_BOOT_PUMPS;
    while (c.stats().waiting && c.pump < CROSS_ORDER_BOOT_PUMPS + CROSS_ORDER_OPEN_PUMPS) {
      pumpIn(c.dom, 1);
      c.pump += 1;
    }
    book.ok(
      c.name,
      !c.stats().waiting,
      `★the ${c.name} core must leave the key loop within ${CROSS_ORDER_OPEN_PUMPS} pumps of ` +
        `asking it to — it was still answering the key loop on pump ${c.pump}★`,
    );
    c.ev.start = c.pump;
    c.startCycles = c.stats().cycles;
    c.startStatus = c.dom.els.status.textContent;
    book.eq(c.name, c.stats().score, 0, `a fresh ${c.name} life opens at zero`);
    });
    /* Then feed the rest of the same number of pumps 【P344a】 fed, so the scripted cadence
     * below starts on the pump it always started on. 盲145 changed ★what is read★ during the
     * opening, not how many pumps the opening gets — every number pinned after this line has
     * to come back where 【P345a】 left it, and the assert inside the ride says so. */
    const spare = CROSS_ORDER_BOOT_PUMPS + CROSS_ORDER_OPEN_PUMPS - c.pump;
    pumpIn(c.dom, spare);
    c.pump += spare;
  }

  for (let i = 0; i < CROSS_ORDER_CAP; i += 1) {
    for (const c of cores) {
      if (c.ev.death < 0) {
        if (i % 7 < 3 && i < c.script.maxAt) press(c.dom, " ");
        else release(c.dom, " ");
      } else if (c.ev.restart < 0 && !c.seen.pressedY) {
        press(c.dom, "y");
        release(c.dom, "y");
        c.seen.pressedY = true;
      }
      pumpIn(c.dom, 1);
      c.pump += 1;
      book.eq(
        c.name,
        c.pump,
        CROSS_ORDER_BOOT_PUMPS + CROSS_ORDER_OPEN_PUMPS + i + 1,
        `★the ${c.name} host must have run exactly ${CROSS_ORDER_BOOT_PUMPS + CROSS_ORDER_OPEN_PUMPS} ` +
          `pumps before this riding pump — otherwise the pinned pump numbers below describe a ` +
          `different ride★`,
      );
    }
    for (const c of cores) {
      const st = c.stats();
      const hud = /^score (\d+) · high (\d+)$/.exec(c.dom.els.hud.textContent);
      if (!hud || Number(hud[1]) !== st.score || Number(hud[2]) !== st.highScore) {
        c.seen.hudMismatches += 1;
      }
      if (c.ev.death < 0 && st.waiting) {
        /* The death pump is read ★first★, before any promotion claim, and that order is a
         * claim about the harness rather than the product: a pump cannot be split from the
         * host (盲134), so on the pump where the crash first shows, the high may already be
         * the promoted one. What this arm can say — and says on every other pump — is
         * "while the core is still alive, its high has not moved". */
        c.ev.death = c.pump;
        c.boardAtDeath = st.score;
        c.highAtDeath = st.highScore;
        c.cyclesAtDeath = st.cycles;
        /* ★盲149【P348a】★ — read on the pump the death lands on, because after it the host stops
         * touching the status line until somebody asks for a life. */
        c.overStatus = c.dom.els.status.textContent;
        if (st.highScore > 0 && c.ev.promote < 0) c.ev.promote = c.pump;
        if (c.dom.els.hud.textContent === `score ${c.want.boardAtDeath} · high ${c.want.high}`) {
          c.ev.reprint = c.pump;
        }
      } else if (c.ev.death < 0) {
        book.eq(
          c.name,
          st.highScore,
          0,
          `★${c.name} pump ${c.pump}: this core is still alive, so nothing may be promoted★`,
        );
        c.seen.zerosBeforeDeath += 1;
        if (st.score !== c.seen.lastScore) {
          const delta = st.score - c.seen.lastScore;
          if (delta > 0) {
            book.eq(c.name, delta, SCORE_KILL_PAYS, `${c.name} pump ${c.pump}: a downed flier must pay exactly ${SCORE_KILL_PAYS}, got ${delta}`);
            if (c.ev.firstKill < 0) c.ev.firstKill = c.pump;
          } else {
            book.eq(c.name, -delta, SCORE_SHOT_COSTS, `${c.name} pump ${c.pump}: a round must cost exactly ${SCORE_SHOT_COSTS}, got ${-delta}`);
          }
          c.seen.lastScore = st.score;
        }
        if (c.ev.peak < 0 && st.score === c.want.high) c.ev.peak = c.pump;
        if (i >= c.script.maxAt && st.score === c.want.high) c.seen.peakHolds += 1;
      } else if (c.ev.restart < 0) {
        if (st.highScore > 0 && c.ev.promote < 0) c.ev.promote = c.pump;
        if (
          c.ev.reprint < 0 &&
          c.dom.els.hud.textContent === `score ${c.want.boardAtDeath} · high ${c.want.high}`
        ) {
          c.ev.reprint = c.pump;
        }
        if (!st.waiting) {
          c.ev.restart = c.pump;
          /* ★盲149【P348a】★ — `restart` used to be a pump number alone: the sentence handed over
           * on that pump and what that pump paid the core were read nowhere. */
          c.restartCycles = st.cycles;
          c.restartStatus = c.dom.els.status.textContent;
        }
      }
    }
    if (cores.every((c) => c.ev.restart >= 0)) break;
  }

  for (const c of cores) {
    const want = c.want;
    book.eq(
      c.name,
      c.seen.hudMismatches,
      0,
      `the ${c.name} HUD must print its own core's numbers on every pump (${c.seen.hudMismatches} pumps did not)`,
    );
    book.ok(
      c.name,
      c.seen.zerosBeforeDeath > 0,
      `the ${c.name} ride must have pumped at least one life before it ended (${c.seen.zerosBeforeDeath})`,
    );
    book.eq(
      c.name,
      c.seen.peakHolds,
      want.peakHolds,
      `how many pumps the ${c.name} board sat on its peak with the trigger down, while the other core was being pumped in the same process`,
    );
    for (const kind of CROSS_ORDER_KINDS) {
      book.ok(c.name, c.ev[kind] >= 0, `the ${c.name} core must have produced a ${kind} event`);
      book.eq(c.name, c.ev[kind], want[kind], `which pump the ${c.name} core's ${kind} event falls on`);
    }
    /* Three readings of one fact — which pump this host stopped answering the key loop on: the
     * pump number, what that core's own clock had paid by then, and the sentence the host handed
     * the user on that pump. 【P344a】 had none of them: `start` was `-1` by construction. */
    book.ok(
      c.name,
      c.ev.start > 0 && c.ev.start <= CROSS_ORDER_BOOT_PUMPS + CROSS_ORDER_OPEN_PUMPS,
      `★the ${c.name} opening must cost between 1 and ${CROSS_ORDER_OPEN_PUMPS} pumps, measured ` +
        `${c.ev.start}★`,
    );
    book.eq(
      c.name,
      c.startCycles,
      want.startCycles,
      `★bus cycles the ${c.name} core had paid by the pump it left the key loop on★`,
    );
    book.eq(
      c.name,
      c.startStatus,
      want.startStatus,
      `★the pump that leaves the key loop is the pump that hands the user the play keys★`,
    );
    book.eq(
      c.name,
      c.boardAtDeath,
      want.boardAtDeath,
      `the ${c.name} life must end with its own ride's peak on the board (${SCORE_SCRIPT[c.name].max})`,
    );
    book.eq(
      c.name,
      c.boardAtDeath,
      SCORE_SCRIPT[c.name].max,
      `★the board ${c.name} dies on must be armScore's peak for ${c.name}, not a number this table invented★`,
    );
    book.eq(
      c.name,
      c.highAtDeath,
      want.high,
      `★${c.name} must promote its ★own★ peak, and no one else's★`,
    );
    /* ★盲149【P348a】★ — the handover read the same way the first opening is read: two sentences
     * and a clock delta, pinned against the table the three pumped arms use. This arm keeps its
     * own interleaved ride — it is the one place that pins the ★order★ — so it reads rather
     * than re-drives the handover. */
    /* ★盲156【P356a】★ — the handover reading is a ★walk★ too: three claims about the same
     * core, all of them booked, none of them ever counted as asking that core anything. */
    book.ask(c.name, () => {
    book.eq(
      c.name,
      c.overStatus,
      LIFE_AGAIN[c.name].overStatus,
      `★what the interleaved host told the user while the ${c.name} life lay dead (read ` +
        `${JSON.stringify(c.overStatus)})★`,
    );
    book.eq(
      c.name,
      c.restartStatus,
      LIFE_AGAIN[c.name].againStatus,
      `★the interleaved host must hand the ${c.name} user the play keys on the pump it hands ` +
        `over a fresh life (read ${JSON.stringify(c.restartStatus)})★`,
    );
    book.eq(
      c.name,
      c.restartCycles - c.cyclesAtDeath,
      LIFE_AGAIN[c.name].handoverFrameCycles,
      `★what the interleaved ${c.name} handover pump paid that core (measured ` +
        `${c.restartCycles - c.cyclesAtDeath})★`,
    );
    });
    for (const [earlier, later, rel] of CROSS_ORDER_RELATIONS) {
      const x = c.ev[earlier];
      const y = c.ev[later];
      book.ok(
        c.name,
        rel === "<" ? x < y : x <= y,
        `${c.name}: ${earlier} (${x}) must be ${rel} ${later} (${y})`,
      );
    }
  }
  /* The one line that says "same order" rather than "same rules": sort each core's own
   * events by its own pump (ties keep the pinned order, since a pump cannot be split from
   * the host) and require the two ★sequences★ to be word for word the same. */
  const orderOf = (c) =>
    CROSS_ORDER_KINDS.slice()
      .sort((x, y) => c.ev[x] - c.ev[y])
      .join(">");
  assert.equal(
    orderOf(cores[0]),
    orderOf(cores[1]),
    "★the lifecycle order must be the same in both cores — the pumps may not be★",
  );
  assert.notEqual(
    cores[0].ev.death,
    cores[1].ev.death,
    "★the order is shared, the pumps are not (盲135): if these two ever die on one pump, " +
      "the clocks stopped being independent and this row must be re-read, not re-pinned★",
  );
  assert.notEqual(
    cores[0].highAtDeath,
    cores[1].highAtDeath,
    "and the two cores must promote different numbers, or the previous line proves nothing",
  );
  const chain = (c) => CROSS_ORDER_KINDS.map((k) => `${k}@${c.ev[k]}`).join(" ");
  book.flush(); /* ★盲153★ — every core has answered by here; only now may a red stop the arm. */

  console.log(
    `  arm cross order  : order identical, pumps not · ${cores
      .map(
        (c) =>
          `${c.name} ${chain(c)} open=${c.startCycles}cyc again=+${c.restartCycles - c.cyclesAtDeath}cyc`,
      )
      .join(" | ")} · nothing promoted before its own death (${cores
      .map((c) => c.seen.zerosBeforeDeath)
      .join("/")} pumps of high === 0)`,
  );
}

/** A `pkg/` built before 【P204a】 exports no `domain` constructor. Without the
 * capability probe `newGame()` throws and the page is a black canvas; with it the page
 * boots the semantic core and says what is missing. Tooth: replace the probe in
 * `main.js` with an unconditional `SabotageWasm.domain()` and this arm throws.
 * ★【P275a】Both request shapes fall back: the explicit `?engine=domain` ask (the
 * old arm) **and** the default itself — the flip must not turn a stale pkg into a
 * dead page. */
/** ★【P345a】盲141「死亡帧与 key-loop 屏的两核画面对账」正面交账★ — 【P342a】的
 * `armCrossCore` walks frames only while ★both★ lives are on screen (`bothAlivePumps` =
 * 2,249) and stops the moment the second core parks, so the 917 pumps where one core is
 * dead and the other is still riding, and the parked key-loop screen itself, had ★no★
 * pixel witness at all. This arm rides the same two cores on the same cadence as
 * `armCrossCore` — the death pumps are re-read against `CROSS_CORE` so the two tables
 * check each other — keeps pumping past both deaths, and pins the picture in bytes.
 *
 * Measured here on the local `oracle` build, and re-read off the pkg GitHub Pages ships:
 *  1. ★the window exists and its length is a number★ — domain parks on pump 2,249, semantic
 *     on pump 3,166, so 917 pumps run with exactly one core riding;
 *  2. ★a parked core repaints the same bytes★ — 1,038 / 121 parked pumps, and on every one
 *     of them `render()` calls `putImageData` (`main.js:239` → `main.js:145`) with a frame
 *     byte-identical to the previous repaint: 0 byte-changes, 0 lit-count drift. A frozen
 *     canvas in the browser is this shape, and nothing before this arm could say so;
 *  3. ★the crash pump paints no picture of its own★ — on the pump where `waiting` first
 *     reads true the frame is byte-identical to the previous pump's (`deathFrameDiff: -1`)
 *     while the repaint still happens. That is the host's shape, not the rules': `frame()`
 *     breaks out of its step loop at `pc === KEYLOOP` (`main.js:255`) and then renders, so
 *     the last riding frame is what stays on the canvas. 盲146 records what that cannot
 *     distinguish (see below);
 *  4. ★each core freezes its own board★ — the two parked pictures are ★not★ the same file
 *     (first byte that differs: 189,740) and light different counts (1,184 / 1,226), and
 *     neither is the title picture (14,359 lit, `CROSS_PICTURE.titleHash`). So the parked
 *     screen is a frozen ride, not a shared splash — the claim 【P342a】's title reading
 *     cannot make;
 *  5. ★the dead core does not hold the living one★ — across those 917 pumps the riding core
 *     repaints every pump, its picture changes on 279 of them and its lit count on 199, its
 *     HUD matches its own `stats()` on every pump, and on ★zero★ pumps its frame equals the
 *     parked picture next door.
 *
 * What this arm does NOT claim (照登, 别读成已覆盖): ★盲146 (new)★ — a pump cannot be split,
 * so the host cannot tell "the core has no picture of its own for the crash" from "the crash
 * picture happens to be byte-identical to the previous pump"; whether such a frame exists at
 * all is a Rust-side question (`sabotage-domain`, red line here). ★盲137★ — play-segment
 * pixel equivalence between the cores is still witnessed only in
 * `sabotage-wasm/tests/domain.rs`; judgment 4 pins the opposite direction, that the parked
 * boards differ through the shipped page. ★盲139★ — the "one canvas shared by two hosts"
 * shape is not reachable from `main.js` inside this fixture (each boot imports its own
 * module instance), so judgment 5's zero is witnessed by the table, not by a production
 * mutant. ★盲136★ — the window belongs to this cadence; another cadence is another ledger.
 * ★盲144★ — nothing inside a pump, including the order of the parked repaint vs the HUD
 * write. ★盲148【was 盲145】★ — this arm still starts its lives the way `armCrossCore` does: a
 * fixed `pumpIn(dom, 10)` with no reading taken inside it, so how many of those pumps the key
 * loop actually costs is witnessed in `armCrossOrder` (【P346a】) and nowhere here. Every number
 * this arm pins is a count or an offset between two pumps, which is why measuring the opening
 * over there moved none of them.
 */
const CROSS_SCREEN_CAP = 6000;
/** Pumps to keep riding after the second core parks — the tail is what makes "stays frozen"
 * a reading instead of a snapshot. */
const CROSS_SCREEN_TAIL = 120;
/** Measured on the local `oracle` build under `armCrossCore`'s own cadence (`i % 7 < 3`
 * down until that core parks) and re-read off the hosted pkg. `deathPump` must equal
 * `CROSS_CORE[name].deathPump`, which is how the two tables check each other. */
const CROSS_SCREEN = {
  windowPumps: 917,
  parkedCrossByteDiff: 189740,
  /** ★盲147【P361a】★ — 单核骑行的窗口里两枚核各被喂走多少账，按 `domain/semantic` 读回来：
   * 停着的那枚 0，骑着的那枚 16,061,184（和既有 `livePumps` 同批泵＝含 semantic 自己停机
   * 那一泵，那一泵的账同时是它自己的 `deathCharge`）。★这就是阳性对照★：同一把尺子、同一批泵，一边读得出
   * 走动、一边读不出 ⇒ "停机后多喂一帧时钟不可分"是★宿主★的盲区，不是本工装仪器坏了。 */
  liveChargePair: "0/16061184",
  titleLit: 14359,
  domain: {
    deathPump: 2249,
    parkedPumps: 1038,
    parkedRepaints: 1038,
    parkedChanges: 0,
    parkedLitDrift: 0,
    parkedLit: 1184,
    /* ★盲146【P361a】★ 停机那一泵自己付的账（两泵之间 `stats().cycles` 的差）。★盲147【P361a】★
     * 整段停机里这枚核被喂走的账：0＝一帧时钟都没被吸收进核。`liveCharge` ＝ 同一把尺子在
     * 单核骑行的那些泵上替这枚核记下的账（domain 先停机，所以它自己这行按构造是 0，承重的是
     * semantic 那行）。三枚全是★读回来的★，不是推出来的。 */
    deathCharge: 47700,
    parkedCharge: 0,
    liveCharge: 0,
    deathFrameDiff: -1,
    livePumps: 0,
    liveRepaints: 0,
    liveChanges: 0,
    liveLitChanges: 0,
  },
  semantic: {
    deathPump: 3166,
    parkedPumps: 121,
    parkedRepaints: 121,
    parkedChanges: 0,
    parkedLitDrift: 0,
    parkedLit: 1226,
    /* 同上【P361a】——semantic 停机那一泵付的是总线账，比它骑行中的任何一帧都大。 */
    deathCharge: 418560,
    parkedCharge: 0,
    liveCharge: 16061184,
    deathFrameDiff: -1,
    livePumps: 917,
    liveRepaints: 917,
    liveChanges: 279,
    liveLitChanges: 199,
  },
};

async function armCrossScreen() {
  if (!flavour()) {
    console.log(
      "  arm cross screen : skipped — this pkg links no machine core, so there is no second core to park beside",
    );
    return;
  }
  const book = crossLedger("arm cross screen"); /* ★盲153★ */
  const a = await boot("?debug&engine=domain");
  const b = await boot("?debug&engine=semantic");
  const cores = [
    { name: "domain", dom: a, want: CROSS_SCREEN.domain },
    { name: "semantic", dom: b, want: CROSS_SCREEN.semantic },
  ];
  const keep = (dom) => Uint8ClampedArray.from(dom.painted.data);
  for (const c of cores) {
    c.stats = () => c.dom.win.__sabotage.stats();
    c.seen = {
      deathPump: -1,
      deathFrameDiff: null,
      deathRepaint: false,
      parked: null,
      parkedPumps: 0,
      parkedRepaints: 0,
      parkedChanges: 0,
      parkedLitDrift: 0,
      parkedLit: 0,
      livePumps: 0,
      liveRepaints: 0,
      liveChanges: 0,
      liveLitChanges: 0,
      liveEqualsParked: 0,
      hudMismatches: 0,
      lastCount: c.dom.painted.count,
      lastLit: 0,
      /* ★盲146 盲147【P361a】★ — 逐泵读回来的周期账：`lastCycles` 是上一泵读到的 `cycles`。 */
      lastCycles: null,
      deathCharge: null,
      parkedCharge: 0,
      liveCharge: 0,
    };
    book.eq(c.name, c.stats().engine, c.name, `?engine=${c.name} must be answered by that core`);
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(c.name, () => {
      press(c.dom, "y");
      release(c.dom, "y");
      /* ★盲148【P347a】★ — the pump numbers this arm pins are counts and offsets, so reading the
       * opening moves none of them; it only stops the opening from being an assumption. */
      c.open = openLife(c.name, (n) => pumpIn(c.dom, n), c.stats, () => c.dom.els.status.textContent, book);
    });
  }
  const titleFrames = cores.map((c) => keep(c.dom));

  let bothDeadPump = -1;
  let windowPumps = 0;
  let parkedCrossByteDiff = null;
  for (let i = 0; i < CROSS_SCREEN_CAP; i += 1) {
    for (const c of cores) {
      if (c.seen.deathPump < 0) {
        if (i % 7 < 3) press(c.dom, " ");
        else release(c.dom, " ");
      }
      pumpIn(c.dom, 1);
    }
    const anyDead = cores.some((c) => c.seen.deathPump >= 0);
    const bothDead = cores.every((c) => c.seen.deathPump >= 0);
    if (anyDead && !bothDead) windowPumps += 1;
    for (const c of cores) {
      const st = c.seen;
      const other = cores.find((o) => o !== c);
      const s = c.stats();
      /* ★【P361a】★ 一泵一账：本泵这枚核被喂走多少周期。停机分支不跑核（`main.js` 的
       * `if (waiting)` 分支只写宿主自己的 `clockCycles`），所以这个差在停机段恒为 0——
       * 那正是盲147 要钉的实物读数，不是它的旁证。 */
      const charge = st.lastCycles === null ? 0 : s.cycles - st.lastCycles;
      st.lastCycles = s.cycles;
      const repainted = c.dom.painted.count !== st.lastCount;
      /* The stub keeps the previous `putImageData` buffer by reference (`main.js:145`
       * allocates a fresh one per paint), so this is an exact byte compare, not a digest —
       * 【P342a】's reading of what `painted.hash` gets wrong. */
      const frameDiff = firstByteDiff(c.dom.painted.prevData, c.dom.painted.data);
      const lit = litOfFrame(c.dom.painted.data);
      st.lastCount = c.dom.painted.count;
      const hud = /^score (\d+) · high (\d+)$/.exec(c.dom.els.hud.textContent);
      if (st.deathPump >= 0 || (anyDead && !bothDead)) {
        if (!hud || Number(hud[1]) !== s.score || Number(hud[2]) !== s.highScore) {
          st.hudMismatches += 1;
        }
      }
      if (st.deathPump < 0) {
        if (anyDead && !bothDead) {
          st.livePumps += 1;
          st.liveCharge += charge;
          if (repainted) st.liveRepaints += 1;
          if (frameDiff >= 0) st.liveChanges += 1;
          if (lit !== st.lastLit) {
            st.liveLitChanges += 1;
            st.lastLit = lit;
          }
          if (other.seen.parked && firstByteDiff(other.seen.parked, c.dom.painted.data) === -1) {
            st.liveEqualsParked += 1;
          }
        }
        if (s.waiting) {
          st.deathPump = i;
          st.deathFrameDiff = frameDiff;
          st.deathCharge = charge;
          st.deathRepaint = repainted;
          st.parkedLit = lit;
          st.parked = keep(c.dom);
        }
        continue;
      }
      st.parkedPumps += 1;
      st.parkedCharge += charge;
      if (repainted) st.parkedRepaints += 1;
      if (frameDiff >= 0) {
        st.parkedChanges += 1;
        st.parked = keep(c.dom);
      }
      if (lit !== st.parkedLit) st.parkedLitDrift += 1;
    }
    if (parkedCrossByteDiff === null && bothDead) {
      parkedCrossByteDiff = firstByteDiff(cores[0].seen.parked, cores[1].seen.parked);
    }
    if (bothDeadPump < 0 && bothDead) bothDeadPump = i;
    if (bothDeadPump >= 0 && i - bothDeadPump >= CROSS_SCREEN_TAIL) break;
  }
  assert.ok(cores.every((c) => c.seen.deathPump >= 0), "both lives must end inside the cap");

  /* Judgment 1: the window is real, and its length is this number. */
  assert.equal(
    windowPumps,
    CROSS_SCREEN.windowPumps,
    `how many pumps ran with exactly one core riding (got ${windowPumps})`,
  );
  for (const c of cores) {
    const st = c.seen;
    const want = c.want;
    book.eq(
      c.name,
      st.deathPump,
      want.deathPump,
      `which pump the ${c.name} core parks on`,
    );
    book.eq(
      c.name,
      st.deathPump,
      CROSS_CORE[c.name].deathPump,
      `★the screen table must park ${c.name} where CROSS_CORE parks it★`,
    );
    /* Judgment 2: a parked core repaints, and repaints the same bytes. */
    book.eq(c.name, st.parkedPumps, want.parkedPumps, `how many pumps the ${c.name} core sat parked`);
    book.eq(
      c.name,
      st.parkedRepaints,
      want.parkedRepaints,
      `★a parked ${c.name} core must still be repainted on every pump — a canvas that stops ` +
        `repainting is exactly what a browser shows as a frozen frame★`,
    );
    book.eq(
      c.name,
      st.parkedChanges,
      want.parkedChanges,
      `how many times the parked ${c.name} picture changed bytes (it must never)`,
    );
    book.eq(c.name, st.parkedLitDrift, want.parkedLitDrift, `and how far its lit count drifted`);
    book.eq(
      c.name,
      firstByteDiff(st.parked, c.dom.painted.data),
      -1,
      `the last frame the ${c.name} host painted must still be the parked one`,
    );
    /* Judgment 3: the crash pump paints no picture of its own. */
    book.eq(
      c.name,
      st.deathFrameDiff,
      want.deathFrameDiff,
      `★the frame on the pump ${c.name} parks on must be the previous pump's bytes (盲146)★`,
    );
    book.ok(c.name, st.deathRepaint, `the crash pump must still repaint — the host renders after it parks`);
    /* ★盲146 的上半【P361a】★ — 审核点名的两枚盲区里，「那一帧死亡画面到底存不存在」仍然归
     * `sabotage-domain`（红线四件，本批不开）；但「那一泵是不是白跑的」是宿主门口读得到的。
     * 两枚读数并排放，盲146 就从「无从观察」缩成「付了整帧账、画不出新画面」。 */
    book.eq(
      c.name,
      st.deathCharge,
      want.deathCharge,
      `★盲146charge — the pump ${c.name} parks on must still pay its own core clock (read ` +
        `${st.deathCharge}, pinned ${want.deathCharge}) even though the bytes it paints are the ` +
        `previous pump's — a crash pump that runs the core twice, or not at all, reads red here★`,
    );    /* ★盲147 的上半【P361a】★ — 停机段每泵照旧喂一帧时钟，核一格都不走：多喂一帧与不喂在
     * 这个读数上不可分＝继续照登；能钉死的是「整段停机加起来是 0」。 */
    book.eq(
      c.name,
      st.parkedCharge,
      want.parkedCharge,
      `★盲147charge — ${want.parkedPumps} parked pumps of host clock must charge the ${c.name} ` +
        `core nothing at all (read ${st.parkedCharge}) — the parked branch writes the host clock ` +
        `and never runs the core★`,
    );
    /* Judgment 4: the frozen board is its own, not the title and not the other core's. */
    book.eq(c.name, litOfFrame(st.parked), want.parkedLit, `how many pixels the parked ${c.name} board lights`);
    book.notEq(
      c.name,
      litOfFrame(st.parked),
      CROSS_SCREEN.titleLit,
      `a parked ${c.name} core must not be sitting on the title picture`,
    );
    book.notEq(
      c.name,
      firstByteDiff(titleFrames[cores.indexOf(c)], st.parked),
      -1,
      `★and its bytes must not be the title bytes either — the parked screen is a frozen ride★`,
    );
    /* Judgment 5: the dead core does not hold the living one. */
    book.eq(c.name, st.livePumps, want.livePumps, `how many pumps ${c.name} rode while the other core sat parked`);
    book.eq(c.name, st.liveRepaints, want.liveRepaints, `and the riding ${c.name} core must be repainted on every one of them`);
    book.eq(c.name, st.liveChanges, want.liveChanges, `how many of those riding frames were byte-new`);
    book.eq(c.name, st.liveLitChanges, want.liveLitChanges, `and how many moved the lit count`);
    book.eq(c.name, st.liveEqualsParked, 0, `★no riding frame may be the parked picture next door (盲139: the shape itself stays a fixture convention)★`);
    book.eq(c.name, st.hudMismatches, 0, `the ${c.name} HUD must print its own core's numbers on every parked and riding pump it is watched on (${st.hudMismatches} did not)`);
  }
  assert.equal(
    parkedCrossByteDiff,
    CROSS_SCREEN.parkedCrossByteDiff,
    `★the two parked boards are different files of pixels — byte ${parkedCrossByteDiff} is where they split★`,
  );
  /* ★盲147 的阳性对照【P361a】★ — 只看到「停机核读不出走动」可以是仪器坏了；把它和同一批泵
   * 上骑行核的账并排钉住，剩下的解释只有「宿主在停机分支不跑核」。挂在 `riding window` 这枚
   * 键上＝绿色里不进任何名册，红了才会被点名。 */
  book.eq(
    "riding window",
    cores.map((c) => c.seen.liveCharge).join("/"),
    CROSS_SCREEN.liveChargePair,
    `★盲147control — over the pumps where exactly one core sat parked, the same instrument read ` +
      `${cores.map((c) => `${c.name} ${c.seen.liveCharge}`).join(" · ")} cycles of charge; pinned ` +
      `${CROSS_SCREEN.liveChargePair} — a charge gauge blind to the riding core is a ` +
      `broken gauge, and this row is what says it is not★`,
  );
  /* ★盲149【P348a】★ — this is the one arm that already rides ★past★ a death, so it is the
   * one place that can read what the host says while a core sits parked at the key loop and what
   * it says when that parked core is asked for another life. Byte-for-byte what the ★screen★
   * shows on those pumps is still 盲146's, not this arm's. */
  for (const c of cores) {
    const before = c.stats().cycles;
    c.beforeAgain = before;
    /* ★盲153【P354a】★ — a whole ★walk★ is booked here, not one comparison: a core whose
     * scenario throws (an `openLife` that never leaves the key loop, a `boot` that fails) must
     * still leave every ★other★ core asked, and its own red still has to reach the ledger. */
    book.ask(c.name, () => {
      press(c.dom, "y");
      release(c.dom, "y");
      c.again = openAgain(
        c.name,
        before,
        (n, ms) => pumpIn(c.dom, n, ms),
        c.stats,
        () => c.dom.els.status.textContent,
        book,
      );
      book.ok(
        c.name,
        c.again.againCycles > before,
        `the ${c.name} handover must advance that core's own clock (measured ${c.again.againCycles})`,
      );
    });
  }

  book.flush(); /* ★盲153★ — every core has answered by here; only now may a red stop the arm. */

  console.log(
    `  arm cross screen : one-dead-one-alive window ${CROSS_SCREEN.windowPumps} pumps · parked pictures ` +
      `byte-frozen (${cores[0].seen.parkedRepaints}/${cores[1].seen.parkedRepaints} repaints, ` +
      `${cores[0].seen.parkedChanges + cores[1].seen.parkedChanges} changes) · crash pump repaints the ` +
      `previous frame · parked boards differ at byte ${parkedCrossByteDiff} (${cores[0].seen.parkedLit}/` +
      `${cores[1].seen.parkedLit} px, title ${CROSS_SCREEN.titleLit}) · riding core changed on ` +
      `${cores[1].seen.liveChanges}/${cores[1].seen.livePumps} pumps, HUD agreed every pump · again ` +
      `${cores.map((c) => `@${c.again.again}(+${c.again.againCycles - c.beforeAgain}cyc)`).join("/")} · ` +
      `lag ${cores.map((c) => `${c.again.zeroFrames}z/${c.again.maxFrameCycles}max/${c.again.spikeFrameCycles}spk/${c.again.windowCycles}cyc`).join("/")}`,
  );
}

/* ★【P350a】盲151 与盲152 —— 宿主自己那本时钟账上剩下的两枚洞，实测不是"没仪器看"，而是
 * ★那两枚写入根本到不了任何一次读取★。所以本臂不去假装读数，而是钉住"让它到不了"的那个★形状★。
 *
 * 宿主把"该付到哪儿"记在自己的 `clockCycles` 里，而它★唯一★被读的地方是追帧循环
 * （`main.js:249`）和那两行给它定界的语句（`:245` 累加、`:246` 比较）。它的★写入★里有三枚
 * 永远走不到那三行之前：
 *   · 停机帧每帧的对表（`:228`）—— 下一帧要么再对一次表，要么开局，而开局也自带对表
 *     （`:235`），两分支都在任何读取之前；
 *   · 死亡那一泵的对表（`:258`）—— 它夹在 `waiting = true` 与 `break` 中间，下一帧必然走
 *     停机分支，那分支的第一件事就是上面那枚对表；
 *   · 首帧的对表（`:220`）—— boot 落在键循环上 ⇒ `waiting` 为真 ⇒ 下一帧同样先被 `:228` 覆盖。
 * 这就是【P349a】牙 G2／G3（死亡那泵、停机帧各多要 4,000,000）★两档皆 0 枚臂红★的机理：
 * 那两个值改成都看不见，不是本工装瞎，是★那里没有东西可读★。能钉、也钉住了的是"看不见"的
 * 依据：`clockCycles` 的★每一次提及★及其读／写性质、`waiting` 转假全文件★恰好一枚★、死亡
 * 分支先转 parked 再对表且分支内不含读取、停机分支在 return 之前必已对表、开局那枚对表在
 * 起始泵★之后★。这五条每一条都是牙的目标（牙 Q3..Q6）：任一被改掉，那枚写入立刻变成可观察，
 * 或者上面那段论证当场作废。
 *
 * 照登一枚没钉到的：★首帧对表 `:220`★ 本臂没有为它单独立判据 —— 它的"死"是条件推论（boot 落在
 * 键循环上才成立，而 `armDefault` 只钉了 boot 的板面，没钉 `waiting` 的来源），故臂行只报 2 枚。
 *
 * `MAX_LAG_CYCLES` 从另一头吃同样的论证。夹钳看得见的欠账最多是★一帧自己的要价★
 * `MAX_FRAME_MS` × `CPU_HZ` = 102,300 周波 —— 因为追帧循环每帧把欠账抽到 ≤0，而单帧要价被
 * `MAX_FRAME_MS` 削到 102,300 —— 102,300 < 120,000 ⇒ ★与自家核心同步的宿主永远碰不到那条夹钳★。
 * 这正好解释了【P349a】实测的 G6（夹钳放宽一百倍 ⇒ 0 枚红）：那不是仪器不够细，是一条
 * ★可推导的等价类★——凡 > 102,300 的取值行为全同。低于它夹钳就真的咬：牙 Q1（120,000→60,000）
 * 让两枚证人同时反应＝本臂（那条线现在够得着了）＋【P349a】的滞后窗（尖峰那帧付得少了）。
 * 照登（不当已覆盖）：本臂钉的是★宿主程序文本★，不是运行读数；它证明"这两个值无从观察"这件事
 * 本身承重，不证明那两个值写得对 —— 后者要看得见，只能改生产件把值送进 `stats()`／HUD，
 * 那已越出"工装只准多读数"这条线。 */
const HOST_CLOCK = {
  CPU_HZ: 1023000,
  MAX_FRAME_MS: 100,
  MAX_LAG_CYCLES: 120000,
  /* source order: 37 declare / 204 boot / 220 first frame / 228 parked frame / 235 handover
   * / 245 accrue / 246 clamp test / 247 clamp write / 249 catch-up test / 258 death pump */
  tape: "DSSSSATCWS",
  stores: 7,
  reads: 3,
};

/** Every mention of the host's own clock, classified in ★source order★. Anything the table
 * above does not describe comes back as `?` and goes red — that is the tooth 盲151 needs: a
 * host that ever makes the parked or dying value observable adds a mention here. */
function hostClockTape(src) {
  const found = [];
  const re = /clockCycles/g;
  for (let m = re.exec(src); m; m = re.exec(src)) {
    const tail = src.slice(m.index, m.index + 60);
    const around = src.slice(Math.max(0, m.index - 24), m.index + 12);
    let kind = "?";
    if (/^clockCycles = 0;/.test(tail)) kind = "D";
    else if (/^clockCycles \+= /.test(tail)) kind = "A";
    else if (/^clockCycles > game\.cycles\(\) \+ MAX_LAG_CYCLES/.test(tail)) kind = "T";
    else if (/^clockCycles = game\.cycles\(\) \+ MAX_LAG_CYCLES;/.test(tail)) kind = "C";
    else if (/^clockCycles = game\.cycles\(\);/.test(tail)) kind = "S";
    else if (/game\.cycles\(\) < clockCycles/.test(around)) kind = "W";
    found.push({ index: m.index, kind });
  }
  return found;
}

function armHostClock() {
  /* ★盲159【P359a】★ — this arm answered with bare `assert` calls, so one run could only ever
   * show ★one★ face: the first red threw and the other seven claims about the same shipped clock
   * never ran. 盲153 was about cores inside an arm; this is the same hole one level up, claims
   * inside an arm, and the tail roster could not see it because this arm never had a book. Every
   * claim now goes through a book keyed by ★face★; lookups that feed later claims stay inside ONE
   * walk so a lost locator cannot fabricate faces; the numbers the arm row prints are stashed
   * outside so a red face cannot change what a green run reads. `flush` still throws — that is
   * what keeps this a witness instead of a logger, and the tail wiring witness owns the claim. */
  const book = crossLedger("arm host clock", { unit: "face" });
  let consts = { MAX_LAG_CYCLES: 0 };
  let inKl = [];
  let inWb = [];
  let debtCap = 0;
  let slack = 0;

  const scan = hostClockTape(hostSource);
  const tape = scan.map((o) => o.kind).join("");
  book.ask("clock shapes", () => {
    assert.ok(
      !tape.includes("?"),
      `★a mention of the host clock this witness cannot classify (tape ${tape}) — the shape of the ` +
        `clock bookkeeping changed; describe it in HOST_CLOCK instead of letting it pass★`,
    );
  });
  book.ask("clock tape", () => {
    assert.equal(
      tape,
      HOST_CLOCK.tape,
      `★every mention of \`clockCycles\` in the shipped host, in source order, marked D declare / ` +
        `S sync-store / A accrue / T clamp test / C clamp write / W catch-up test (measured ${tape})★`,
    );
  });
  const reads = scan.filter((o) => "ATW".includes(o.kind));
  const stores = scan.filter((o) => "SAC".includes(o.kind));
  book.ask("clock reads", () => {
    assert.equal(reads.map((o) => o.kind).join(""), "ATW",
      "★the host clock is read in exactly three places, all of them on the playing path★");
  });
  book.ask("clock stores", () => {
    assert.equal(stores.length, HOST_CLOCK.stores,
      `★how many statements write the host clock (measured ${stores.length})★`);
  });

  /* the three stores 盲151 is about, and the shape that keeps each of them from a read */
  book.ask("death branch", () => {
    const kl = hostSource.indexOf("if (pc === KEYLOOP) {");
    assert.ok(kl >= 0, "the death branch must still be locatable in the shipped host");
    const klBreak = hostSource.indexOf("break;", kl);
    assert.ok(klBreak > kl, "★the death branch must still leave the catch-up loop with a break★");
    inKl = scan.filter((o) => o.index > kl && o.index < klBreak);
    assert.deepEqual(inKl.map((o) => o.kind), ["S"],
      `★the death branch owes exactly one host-clock mention and it must be a store, never a read ` +
        `(measured ${inKl.map((o) => o.kind).join("") || "none"})★`);
    const deathFlip = hostSource.lastIndexOf("waiting = true;", inKl[0].index);
    assert.ok(deathFlip > kl,
      "★the death branch must mark the page parked BEFORE it re-syncs its clock — that flag is what " +
        "sends the next frame through the parked branch instead of into the catch-up loop★");
  });

  book.ask("parked branch", () => {
    const wb = hostSource.indexOf("if (waiting) {");
    assert.ok(wb >= 0, "the parked branch must still be locatable in the shipped host");
    const wbEnd = hostSource.indexOf("pumpAudio();", wb);
    assert.ok(wbEnd > wb, "★the parked branch must still hand the frame to audio before returning★");
    inWb = scan.filter((o) => o.index > wb && o.index < wbEnd);
    assert.deepEqual(inWb.map((o) => o.kind), ["S", "S"],
      `★the parked branch owes exactly two host-clock stores — one per parked frame and one at the ` +
        `handover — and no read (measured ${inWb.map((o) => o.kind).join("") || "none"})★`);
    const flip = hostSource.indexOf("waiting = false;", wb);
    assert.ok(flip > wb && flip < wbEnd, "the handover must still be the way out of parked");
    assert.ok(inWb[1].index > flip,
      "★the handover must re-sync the clock AFTER its start pump, not before — otherwise the first " +
        "playing frame inherits a clock that predates the pump it already ran★");
  });
  book.ask("parked exits", () => {
    assert.equal(hostSource.split("waiting = false;").length - 1, 1,
      "★exactly one statement may leave parked — two would open a path from a parked-frame clock " +
        "to the catch-up loop, and 盲151 would stop being a dead store★");
    assert.equal(hostSource.split("waiting = true;").length - 1, 2,
      "★parked may be set true in exactly two places — the \`let\` at the top of the file and the " +
        "death pump — a third would be another parked-clock store this arm has not argued about★");
  });

  /* 盲152: the clamp cannot be reached by a host in step with its core */
  book.ask("clamp reach", () => {
    consts = {};
    for (const key of ["CPU_HZ", "MAX_FRAME_MS", "MAX_LAG_CYCLES"]) {
      const m = new RegExp(`^const ${key} = (\\d+);$`, "m").exec(hostSource);
      assert.ok(m, `the host must still state ${key} as a plain constant`);
      consts[key] = Number(m[1]);
      assert.equal(consts[key], HOST_CLOCK[key],
        `★${key} is what the debt ceiling below is derived from (measured ${consts[key]})★`);
    }
    debtCap = (consts.MAX_FRAME_MS * consts.CPU_HZ) / 1000;
    assert.ok(debtCap < consts.MAX_LAG_CYCLES,
      `★one frame can ask for at most ${debtCap} cycles, so a clamp at ${consts.MAX_LAG_CYCLES} is ` +
        `out of reach; lower it and the ceiling becomes observable — 牙 Q1★`);
    slack = consts.MAX_LAG_CYCLES - debtCap;
  });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
  console.log(
    `  arm host clock     : tape ${tape} · ${stores.length} stores / ${reads.length} reads · ` +
      `one-frame ask ${debtCap}cyc < clamp ${consts.MAX_LAG_CYCLES}cyc (slack ${slack}) · ` +
      `${inWb.length - 1 + inKl.length} parked stores pinned out of reach of a read`,
  );
}

/* ★盲144【P353a】★ — every arm above samples the host at pump granularity, so an order *inside* one
 * pump is invisible to all of them: move `saveHighScore(...)` below the `game over` sentence, or move
 * the HUD line above `drawImage`, and every reading taken on the NEXT pump is byte-identical, because
 * the pump had not returned yet. 盲144 has been照登 since【P347a】 for exactly that reason. This arm
 * closes it the way `armHostClock` closed 盲151/盲152: classify the shipped `frame()` body by ★what it
 * writes, in textual order★, splice `render()` in at its call sites, and pin the string. The green path
 * prints a 45-letter tape, so the claim is falsifiable without breaking the host first — the rule
 * 【P352b】 wrote down (a criterion that only has content when red needs non-zero numbers on green).
 *
 * What the tape claims, letter group by letter group (each one is a mutant in the tooth table):
 *  - `WLCcS` in the death branch: the parked flag goes up BEFORE the high score is persisted, the core
 *    is re-synced and the `game over` sentence is written — and those four writes all precede that
 *    pump's own paint (`pBIMDhf` follows them), so the board printed beside "game over" is the board
 *    that died, painted after the number was banked;
 *  - `BIMDh` in `render()`: framebuffer read → offscreen page → smoothing off → canvas → only then the
 *    score line. The HUD can never describe a state newer than the picture next to it;
 *  - `p` directly before both `B`s: the speaker drain runs before the paint on both exits, so no sound
 *    gets scheduled from cycles the frame is about to paint past;
 *  - `CcqKUKwCcRS` in the parked branch: the core key edges are pushed and pumped BEFORE the host
 *    leaves parked, and the play-keys sentence only after them;
 *  - `f` three times = every exit path re-arms the next frame; `B` twice = exactly one paint per exit;
 *  - zero `?` = the classifier still describes every write-shaped mention inside `frame()`, so a host
 *    that starts touching storage, the speaker counter or a new core call must be described here first.
 *
 * What it does NOT claim (照登, 别读成已覆盖): this is a ★shape★ witness over the shipped text — it
 * proves those statements sit in this order in the file, not that a browser repaints in that order;
 * where a right-hand side is evaluated before its assignment (`hudEl.textContent = ...score...`) the
 * whole statement is deliberately ONE letter, so no letter pair in this tape rests on read precedence;
 * 盲134 (a pump is the finest slice the fixture has) stays open; and the clock bookkeeping inside
 * `pumpAudio()`/`resetAudioClock()` stays collapsed to one letter here — that shape is `HOST_CLOCK`'s
 * job (盲151/盲152), not this arm's.
 */
const HOST_ORDER = {
  /* T lastTs store / C a clock-bookkeeping statement (detailed shape pinned by HOST_CLOCK) /
   * c `game.cycles()` — a read of the core clock / f requestAnimationFrame(frame) /
   * q startRequested = false / K a core key edge (key_down, key_up) / U run_frame(400000) /
   * w waiting = false / W waiting = true / R resetAudioClock() / p pumpAudio() /
   * S a statusEl write / L `saveHighScore(game.high_score())` as ONE letter (the read runs first, so
   * no claim here depends on precedence) / P set_paddle + set_fire / and render() contributes
   * B framebuffer_ptr, I putImageData, M imageSmoothingEnabled, D drawImage, h the whole HUD statement
   * (both score reads live inside it). */
  renderTape: "BIMDh",
  frameTape: "TCcfTCcqKUKwCcRSpBIMDhfCCcCccCPPUWLCcSpBIMDhf",
  parkedTape: "CcqKUKwCcRS",
  deathTape: "WLCcS",
  paintAfterDeath: "pBIMDhf",
  frames: 3,
  paints: 2,
  statusWrites: 2,
};

/** Longest-first so a composite statement wins over its own parts; the trailing catch-alls are what
 * turn an undescribed new write into a `?` instead of a silent miss. */
const HOST_WRITE_PATTERNS = [
  ["saveHighScore(game.high_score())", "L"],
  ["hudEl.textContent = `score ${game.current_score()} · high ${game.high_score()}`;", "h"],
  ["game.key_down(0x59)", "K"],
  ["game.key_up()", "K"],
  ["game.run_frame(400000)", "U"],
  ["game.set_paddle(", "P"],
  ["game.set_fire(", "P"],
  ["game.framebuffer_ptr()", "B"],
  ["game.cycles()", "c"],
  ["lastTs = ts;", "T"],
  ["clockCycles", "C"],
  ["startRequested = false;", "q"],
  ["waiting = true;", "W"],
  ["waiting = false;", "w"],
  ["resetAudioClock();", "R"],
  ["pumpAudio();", "p"],
  ["render();", "V"],
  ["requestAnimationFrame(frame);", "f"],
  ["statusEl.textContent =", "S"],
  ["putImageData", "I"],
  ["drawImage", "D"],
  ["imageSmoothingEnabled", "M"],
  ["game.", "?"],
  ["El.textContent", "?"],
  ["waiting =", "?"],
  ["lastTs =", "?"],
  ["requestAnimationFrame", "?"],
  ["localStorage", "?"],
  ["spkrTotal", "?"],
];

function hostSpanOf(text, header) {
  const i = text.indexOf(header);
  assert.ok(i >= 0, `★the shipped host must still contain \`${header}\` — this witness reads the file ` +
    `as shipped, so a rename has to be reflected here, not worked around★`);
  const j = text.indexOf("\n}\n", i);
  assert.ok(j > i, `★\`${header}\` must still end at a column-zero brace★`);
  return [i, j + 3];
}

function hostWriteScan(text, patterns) {
  const esc = (t) => t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(patterns.map((p) => esc(p[0])).join("|"), "g");
  const found = [];
  for (let m = re.exec(text); m; m = re.exec(text)) {
    const hit = patterns.find((p) => p[0] === m[0]);
    assert.ok(hit, `★scan matched something the pattern list cannot name: ${m[0]}★`);
    found.push({ index: m.index, kind: hit[1] });
  }
  return found;
}

/** Every write-shaped mention inside `frame()`, in source order, with `render()` spliced in. */
function hostOrderScan(src) {
  const [ra, rb] = hostSpanOf(src, "function render() {");
  const renderScan = hostWriteScan(src.slice(ra, rb), HOST_WRITE_PATTERNS);
  assert.ok(!renderScan.some((o) => o.kind === "V"),
    "★`render()` must not call itself — the splice below is one level deep on purpose★");
  const renderTape = renderScan.map((o) => o.kind).join("");
  const [fa, fb] = hostSpanOf(src, "async function frame(ts) {");
  const body = src.slice(fa, fb);
  const scan = hostWriteScan(body, HOST_WRITE_PATTERNS);
  const tape = scan.map((o) => (o.kind === "V" ? renderTape : o.kind)).join("");
  const at = (needle) => {
    const i = body.indexOf(needle);
    assert.ok(i >= 0, `★\`${needle}\` must still be inside \`frame()\`★`);
    return i;
  };
  const slice = (from, to) =>
    scan
      .filter((o) => o.index >= from && o.index < to)
      .map((o) => (o.kind === "V" ? renderTape : o.kind))
      .join("");
  const parkedFrom = at("if (waiting) {");
  const parkedTape = slice(parkedFrom, at("pumpAudio();"));
  const kl = at("if (pc === KEYLOOP) {");
  const klBreak = at("break;");
  assert.ok(klBreak > kl, "★the death branch must still leave the catch-up loop with a break★");
  const deathTape = slice(kl, klBreak);
  const klBreakEnd = klBreak + "break;".length;
  const contrib = (o) => (o.kind === "V" ? renderTape : o.kind);
  const lettersFrom = (from) => scan.filter((o) => o.index >= from).map(contrib).join("");
  const afterDeath = lettersFrom(klBreakEnd);
  return {
    frameTape: tape,
    renderTape,
    parkedTape,
    deathTape,
    afterDeath,
    frames: (tape.match(/f/g) || []).length,
    paints: (tape.match(/B/g) || []).length,
    statusWrites: (tape.match(/S/g) || []).length,
    unknowns: (tape.match(/\?/g) || []).length,
  };
}

function armHostOrder() {
  /* ★盲159【P359a】★ — nine claims about one shipped `frame()` body, and until now the first red
   * threw the other eight away. Keyed by ★face★, so one run reads every face that is red instead
   * of the one source order happened to put first; `flush` keeps throwing, so the fold readout
   * and the detail channel stay the only way past the cap. */
  const book = crossLedger("arm host order", { unit: "face" });

  const seen = hostOrderScan(hostSource);
  book.ask("unknown shapes", () => {
    assert.equal(seen.unknowns, 0,
      `★${seen.unknowns} write-shaped mention(s) inside \`frame()\` this witness cannot name — the shape ` +
        `of what the host writes changed; describe it in HOST_ORDER instead of letting it pass (盲144)★`);
  });
  book.ask("render tape", () => {
    assert.equal(seen.renderTape, HOST_ORDER.renderTape,
      `★what one paint does, in order: framebuffer read, page blit, smoothing off, canvas blit, THEN the ` +
        `score line — HUD text that predates the picture would describe a board nobody saw (measured ` +
        `${seen.renderTape})★ (盲144)`);
  });
  book.ask("death tape", () => {
    assert.equal(seen.deathTape, HOST_ORDER.deathTape,
      `★inside the dying pump: parked flag, then bank the high score, then re-sync, then write the ` +
        `\`game over\` sentence (measured ${seen.deathTape})★ (盲144)`);
  });
  book.ask("paint after death", () => {
    assert.equal(seen.afterDeath, HOST_ORDER.paintAfterDeath,
      `★everything the dying pump writes happens before it drains the speaker, paints and re-arms — the ` +
        `\`game over\` board is painted, never skipped (measured ${seen.afterDeath})★ (盲144)`);
  });
  book.ask("parked tape", () => {
    assert.equal(seen.parkedTape, HOST_ORDER.parkedTape,
      `★inside the parked pump: sync, then push the key edge and pump the core, and only then leave ` +
        `parked, re-sync and write the play-keys sentence (measured ${seen.parkedTape})★ (盲144)`);
  });
  book.ask("frame tape", () => {
    assert.equal(seen.frameTape, HOST_ORDER.frameTape,
      `★every write-shaped statement of the shipped \`frame()\`, in source order, with \`render()\` spliced ` +
        `in at its call sites (measured ${seen.frameTape})★ (盲144)`);
  });
  book.ask("re-arm paths", () => {
    assert.equal(seen.frames, HOST_ORDER.frames,
      `★exactly one \`requestAnimationFrame\` per exit path — a frame that forgets to re-arm stops the ` +
        `page (measured ${seen.frames})★ (盲144)`);
  });
  book.ask("paint paths", () => {
    assert.equal(seen.paints, HOST_ORDER.paints,
      `★exactly one paint per exit path, so neither parked nor playing pumps can paint twice or not at ` +
        `all (measured ${seen.paints})★ (盲144)`);
  });
  book.ask("status writes", () => {
    assert.equal(seen.statusWrites, HOST_ORDER.statusWrites,
      `★the dying pump writes the play-keys sentence and the \`game over\` sentence and nothing else ` +
        `(measured ${seen.statusWrites})★ (盲144)`);
  });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
  console.log(
    `  arm host order     : tape ${seen.frameTape} · render ${seen.renderTape} · death ` +
      `${seen.deathTape} -> ${seen.afterDeath} · parked ${seen.parkedTape} · ${seen.frames} re-arm / ` +
      `${seen.paints} paint / ${seen.statusWrites} status write · 0 undescribed (盲144)`,
  );
}

async function armStalePkg() {
  const real = pkg.SabotageWasm.domain;
  /* 盲159 邻格【P360a】— this arm answered with bare `assert` calls: the first red threw
   * on the spot and the other faces of the same arm were never walked. Reads stay outside
   * the book and each assert gets its own face, so one red face cannot hand a garbage
   * index to the next one — the weaker shape【P359】left in the host arms. */
  const book = crossLedger("arm stale pkg", { unit: "face" });
  delete pkg.SabotageWasm.domain;
  try {
    if (flavour()) {

      const dom = await boot("?debug&engine=domain");
      const s = () => dom.win.__sabotage.stats();
      book.ask(`stale ask falls back`, () => {
        assert.equal(s().engine, "semantic", "★a stale pkg must fall back, not crash");
      });
      book.ask(`stale ask names the missing constructor`, () => {
        assert.ok(dom.els.status.textContent.includes("SabotageWasm.domain"), dom.els.status.textContent);
      });
      book.ask(`stale ask draws a title`, () => {
        assert.ok(litPixels(dom.painted) > 0, "the fallback must still draw a title");
      });
      press(dom, "y");
      release(dom, "y");
      pump(dom, 90);
      book.ask(`stale ask stays playable`, () => {
        assert.equal(s().waiting, false, "the fallback must still be playable");
      });
      // ★【P275a】The default with no `?engine=` word falls back the same way, and
      // says so: the notice names the missing constructor and the core it substituted.
      const def = await boot("?debug");
      const ds = () => def.win.__sabotage.stats();
      book.ask(`stale default falls back`, () => {
        assert.equal(ds().engine, "semantic", "★the default must fall back on a stale pkg, not crash");
      });
      book.ask(`stale default names the missing constructor`, () => {
        assert.ok(
          def.els.status.textContent.includes("SabotageWasm.domain"),
          def.els.status.textContent,
        );
      });
      book.ask(`stale default draws a title`, () => {
        assert.ok(litPixels(def.painted) > 0, "the default fallback must still draw a title");
      });
      press(def, "y");
      release(def, "y");
      pump(def, 90);
      book.ask(`stale default stays playable`, () => {
        assert.equal(ds().waiting, false, "the default fallback must still be playable");
      });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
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
        const tag = search === "?debug" ? "default" : "ask";
        book.ask(`stale ${tag} refuses visibly`, () => {
          assert.ok(status.includes("no core available"), `must refuse visibly, not crash: ${status}`);
        });
        book.ask(`stale ${tag} names the missing feature`, () => {
          assert.ok(status.includes("oracle"), `the refusal must name the missing feature: ${status}`);
        });
        book.ask(`stale ${tag} rides no core`, () => {
          assert.equal(dom.win.__sabotage.stats().cycles, 0, "nothing may ride a core that does not exist");
        });
        book.ask(`stale ${tag} draws no pixels`, () => {
          assert.equal(litPixels(dom.painted), 0, "a refusal draws no pixels");
        });
      }
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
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
  /* 盲159 邻格【P360a】— this arm answered with bare `assert` calls: the first red threw
   * on the spot and the other faces of the same arm were never walked. Reads stay outside
   * the book and each assert gets its own face, so one red face cannot hand a garbage
   * index to the next one — the weaker shape【P359】left in the host arms. */
  const book = crossLedger("arm typo", { unit: "face" });
  book.ask(`typo uses the default core`, () => {
    assert.equal(dom.win.__sabotage.stats().engine, "domain");
  });
  book.ask(`typo shows a visible notice`, () => {
    assert.ok(dom.els.status.textContent.includes("unknown ?engine="), dom.els.status.textContent);
  });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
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
  /* 盲159 邻格【P360a】— this arm answered with bare `assert` calls: the first red threw
   * on the spot and the other faces of the same arm were never walked. Reads stay outside
   * the book and each assert gets its own face, so one red face cannot hand a garbage
   * index to the next one — the weaker shape【P359】left in the host arms. */
  const book = crossLedger("arm oracle ask", { unit: "face" });
  const status = dom.els.status.textContent;
  book.ask(`oracle ask title waits`, () => {
    assert.ok(s().waiting, "the title waits for a key whichever answer this pkg gives");
  });
  book.ask(`oracle ask title lights pixels`, () => {
    assert.ok(litPixels(dom.painted) > 0, "the title must reach the canvas either way");
  });
  press(dom, "y");
  release(dom, "y");
  pump(dom, 90);
  book.ask(`oracle ask stays playable`, () => {
    assert.equal(s().waiting, false, "whatever the page answered, it must be playable");
  });
  book.ask(`oracle ask clock moves`, () => {
    assert.ok(s().cycles > 0, "riding a life must advance the core clock");
  });
  if (flavour()) {
    book.ask(`oracle ask answers with the machine`, () => {
      assert.equal(
        s().engine,
        "semantic",
        "★a pkg that links a machine must answer a machine ask with the machine",
      );
    });
    book.ask(`oracle ask owes no notice`, () => {
      assert.ok(!status.includes("—"), `an answered request owes the user no notice: ${status}`);
    });
    book.ask(`oracle ask machine cycles pinned`, () => {
      assert.equal(
        s().cycles,
        RIDE_READINGS.oracleAskCycles.oracle,
        "bus cycles 90 pumps ride through the machine core",
      );
    });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
    console.log(
      `  arm oracle ask     : semantic · rode ${s().cycles} bus cycles · no notice (pkg has oracle)`,
    );
  } else {
    book.ask(`oracle ask degrades visibly`, () => {
      assert.equal(
        s().engine,
        "domain",
        "★a pkg built without `oracle` must degrade visibly, never silently, never crash",
      );
    });
    book.ask(`oracle ask names the missing feature`, () => {
      assert.ok(status.includes("oracle"), `the notice must name the missing feature: ${status}`);
    });
    book.ask(`oracle ask names what it rides`, () => {
      assert.ok(
        status.includes("domain core"),
        `the notice must say what it rides instead: ${status}`,
      );
    });
    book.ask(`oracle ask nominal cycles pinned`, () => {
      assert.equal(
        s().cycles,
        RIDE_READINGS.oracleAskCycles.plain,
        "nominal cycles 90 pumps ride after visibly degrading",
      );
    });
  book.flush(); /* ★盲159★ — every face has answered by here; only now may a red stop the arm. */
    console.log(
      `  arm oracle ask     : asked semantic -> domain + visible oracle notice · rode ` +
        `${s().cycles} nominal cycles (pkg lacks oracle)`,
    );
  }
}

/* ★盲144【P353a】★ — the roster itself gets pinned: an arm that silently drops out of this list is an
 * arm nobody ran, and every other witness in this file would still print its PASS row. */
const ARM_ROSTER = [armDefault, armDomain, armOracleAsk, armScore, armHighScore, armCrossCore,
  armCrossOrder, armCrossScreen, armHostClock, armHostOrder, armStalePkg, armTypo];
assert.equal(
  ARM_ROSTER.length,
  12,
  `★twelve arms must run on every flavour —【P353a】added \`armHostOrder\` as the tenth; dropping one`
    + ` here would skip a witness while the run still prints PASS★ (盲144)`,
);
for (const arm of ARM_ROSTER) {
  await arm();
}
/* ★盲153★ — the wiring witness. A deferred claim nobody reads is a swallowed claim, which would
 * turn this whole file from a witness into a forger, so every ledger that got created has to report
 * having flushed. Drop one `book.flush()` line above and this is what goes red. */
assert.equal(
  LEDGERS.filter((l) => !l.finished()).length,
  0,
  `★${LEDGERS.filter((l) => !l.finished()).length} ledger(s) never flushed — ` +
    `${LEDGERS.filter((l) => !l.finished() && l.unitName() === "core").length} per-core, ` +
    `${LEDGERS.filter((l) => !l.finished() && l.unitName() === "face").length} per-face — their reds` +
    ` would have been collected and thrown away★ (盲153 盲159)`,
);
/* ★盲154★ — folded-detail accounting for the ★roster★ (the self-test's scratch ledger deliberately
 * stays out of it, so counting that one here would be a false red). Every folded red has to have been
 * handed to the detail channel. ★On a green run both sides are 0★, so this line only fires when a
 * roster arm actually folds — the place where the identity is falsifiable is the fold self-test, which
 * holds real numbers (盲154【P352b】). */
assert.equal(
  LEDGERS.reduce((n, l) => n + l.emittedCount(), 0),
  LEDGERS.reduce((n, l) => n + l.foldedCount(), 0),
  `★盲154 folded-detail accounting: the roster holds ` +
    `${LEDGERS.reduce((n, l) => n + l.foldedCount(), 0)} folded red(s) but handed ` +
    `${LEDGERS.reduce((n, l) => n + l.emittedCount(), 0)} to the detail channel — a folded red nobody` +
    ` can read is a swallowed red★ (盲154)`,
);
/* ★盲154【P352c】★ — the module-wide emission counter must equal what the fold self-test handed out
 * ★plus★ every folded row the roster still holds. Unlike the pair above this ties ★non-zero★ numbers
 * on a green run (the self-test's own folded rows), so dropping or doubling either side goes red on the
 * spot instead of hiding inside 0 = 0. A row that reaches the channel without being booked is a
 * fabricated red; a booked red that never reaches it is a swallowed one. */
assert.equal(
  LEDGER_DETAIL_EMITTED,
  SELFTEST_DETAIL + LEDGERS.reduce((n, l) => n + l.foldedCount(), 0),
  `★盲154 detail-channel tie: ${LEDGER_DETAIL_EMITTED} row(s) reached the channel, of which ` +
    `${SELFTEST_DETAIL} belonged to the fold self-test, while the roster holds ` +
    `${LEDGERS.reduce((n, l) => n + l.foldedCount(), 0)} folded red(s) — either a row arrived that ` +
    `nobody booked, or a booked red is unreadable★ (盲154)`,
);
/* ★盲153【P354a】★ — the ★walk★ wiring witness. `ask` shipped in【P351a】with zero call sites, so
 * "every core was asked before this line" only ever held for comparison-level reds: a core whose
 * scenario threw (an `openLife` that never leaves the key loop) stopped the arm before the ★other★
 * core was asked at all, and the tail could then only say "a ledger never flushed" — it could not
 * name the second red face.
 * ★盲156【P356a】★ — what【P354a】pinned was a ★floor on the total★, and a floor is satisfied by
 * every distribution of it. The live book reads 2/4/4/0/4: `arm cross order` — the one arm that
 * exists to pin the ★order★ — reached `flush` without ever walking a core through `ask`, and the
 * total still cleared 14. The sentence above even miscounted its own recipe (it named two cross
 * arms and got eleven). So pin the ★roster★: one `name:walks` entry per ledger, byte for byte,
 * and the exact ledger count. A walk moved from one arm to another keeps any sum and breaks this. */
/* ★盲158【P358a】★ — the two fold columns above were ★0 for every book on that list★, which
 * is 盲154 again: zeroes agree with a counter nobody incremented. A folding ★arm★ is not
 * reachable on a green run — `flush` throws, so the tail never prints — therefore the tail
 * reads the ★same★ books the fold self-test pins. Two consequences, both stated rather than
 * hidden: (a) an arm that really folds is only readable in a ★red★ run, where the fold
 * readout row and the detail channel carry it (牙表 TA16 walks that path); (b) a witness
 * that just returned a constant could still fake this pair, so the load-time pin of the
 * ★same★ builder stays, and the two pins must not mask each other (牙表 TA13／TA14／TA17). */
/* ★盲157【P357a】★ — two more columns, and they are the columns 盲154 left open: a roster
 * arm that folds hands its folded rows to the detail channel and reads them out on
 * stdout, and until now only the ★sums★ of those counters were tied anywhere. Same
 * string, built by the ★same★ function the self-test pins on books that really fold. */
const roster = () => ledgerRoster(LEDGERS.concat(FOLD_BOOKS));
/* ★盲158【P358a】★ — a roster of zeroes pins 0 = 0, so the two fold columns it carried were
 * unforgeable only at load time. This ties the ★same★ counters per book at the tail, where
 * the arms have already run: the fold/emitted pair is 0/0 for every arm (correct, nothing
 * folded) and 2/2 for the book that did, so the pinned string is non-zero and a counter that
 * stops counting in the arm phase — the phase the load-time self-test cannot see — goes red
 * here instead of agreeing with itself. */
const foldTally = () => LEDGERS.concat(FOLD_BOOKS)
  .filter((b) => b.foldedCount() + b.emittedCount() > 0)
  .map((b) => `${b.name()}:${b.foldedCount()}/${b.emittedCount()}`)
  .sort()
  .join(" ");

assert.equal(
  roster(),
  flavour()
    ? "arm cross core:4/0/0 arm cross order:4/0/0 arm cross screen:4/0/0 arm default:8/0/0 arm domain:19/0/0 arm high score:8/0/0 arm host clock:8/0/0 arm host order:9/0/0 arm oracle ask:7/0/0 arm score:10/0/0 arm stale pkg:8/0/0 arm typo:2/0/0 ledger cap self-test:0/0/0 ledger fold self-test:0/2/2"
    : "arm default:8/0/0 arm domain:19/0/0 arm high score:4/0/0 arm host clock:8/0/0 arm host order:9/0/0 arm oracle ask:8/0/0 arm score:5/0/0 arm stale pkg:8/0/0 arm typo:2/0/0 ledger cap self-test:0/0/0 ledger fold self-test:0/2/2",
  `★the walk/fold book must read arm by arm, not as a sum — saw \`${roster()}\`★ ` +
    `(盲156 盲157)`,
);
assert.equal(
  foldTally(),
  "ledger fold self-test:2/2",
  `★每本书的 folded 与 emitted 必须逐本相等、且绿色里至少有一本是非零★ — saw \`${foldTally()}\` over ${LEDGERS.length + FOLD_BOOKS.length} book(s) after every arm ran★ (盲158)`,
  );

console.log("web host core choice: PASS");
