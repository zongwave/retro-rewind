#!/usr/bin/env node
/* ★【P204b】Witness for the browser host's core choice — the one decision in the page
 * that can go wrong silently: a user asks for the emulator-free domain core and gets
 * some other core while the page keeps looking healthy.
 *
 *   node implementations/rust/web/_tests/engine_test.mjs
 *
 * This imports the **real** `web/engine.js`; there is no copy and no stub, because
 * engine.js is pure on purpose (no DOM, no wasm). The heavier witness — driving the
 * real host and the real wasm module headlessly — is `_tests/host_engine_test.mjs`.
 *
 * ★【P275a】The default flipped: with no `?engine=` word (and no ROM) the page rides
 * the **domain** core, a machine is asked for by name (`?engine=semantic`, alias
 * `?engine=machine`), and a stale pkg falls the default back — visibly. The tests
 * below pin all three sentences.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { DOMAIN, NOTICE, pickEngine, ROM, requestedEngine, SEMANTIC } from "../engine.js";

function testRequestedEngine() {
  assert.equal(requestedEngine("?engine=domain"), "domain");
  assert.equal(requestedEngine("?engine=Domain"), "domain", "the URL word is case-insensitive");
  assert.equal(requestedEngine("?debug&engine=domain"), "domain", "any position in the query");
  assert.equal(requestedEngine("?engine=domain&debug=1"), "domain");
  assert.equal(requestedEngine("#engine=domain"), "domain", "a bare hash counts too");
  assert.equal(requestedEngine(""), null);
  assert.equal(requestedEngine("?debug"), null, "no engine word is not a request");
  assert.equal(requestedEngine("?engine="), null, "a half-typed word is not a request");
  assert.equal(requestedEngine("?engines=domain"), null, "the key must be exact");
}

function testDefaultIsDomain() {
  // ★【P275a】The product default: no word, no ROM, the domain core rides. The
  // emulator became the thing you ask for. Tooth: flip the default branch of
  // engine.js back to semantic and this is the test that goes red.
  const pick = pickEngine({ search: "?debug", hasDomain: true });
  assert.equal(pick.engine, DOMAIN, "the shipped default must be the domain core");
  assert.equal(pick.notice, null, "the default core owes the user no apology");
  assert.equal(pickEngine({ hasDomain: true }).engine, DOMAIN);
  // The machine is opt-in **by name**: both words answer with the semantic core,
  // and a machine ask never depends on the domain capability.
  assert.equal(pickEngine({ search: "?engine=semantic", hasDomain: true }).engine, SEMANTIC);
  assert.equal(
    pickEngine({ search: "?engine=machine", hasDomain: true }).engine,
    SEMANTIC,
    "?engine=machine is an alias of ?engine=semantic",
  );
  assert.equal(pickEngine({ search: "?engine=semantic" }).engine, SEMANTIC);
}

function testDefaultOnAStalePkg() {
  // ★【P275a】The default itself falls back on a stale pkg — and says so. Tooth:
  // drop the `hasDomain` guard from the default branch in engine.js and this is
  // the test that goes red.
  const pick = pickEngine({});
  assert.equal(pick.engine, SEMANTIC, "a missing constructor must never be picked");
  assert.ok(pick.notice.includes("SabotageWasm.domain"), "the notice must name what is missing");
  assert.ok(pick.notice.includes("semantic"), "the notice must say what the user got instead");
  assert.equal(pick.notice, NOTICE.defaultUnsupported);
}

function testDomainAskedAndAvailable() {
  const pick = pickEngine({ search: "?engine=domain", hasDomain: true });
  assert.equal(pick.engine, DOMAIN);
  // The note is the point, not decoration: it names the three things this core cannot
  // answer. Dropping any of them makes the page claim a reading it does not have.
  for (const claim of ["no 6502", "no bus", "no cycle", "nominal", "speaker"]) {
    assert.ok(pick.notice.includes(claim), `domain notice must say "${claim}": ${pick.notice}`);
  }
  // ★【P212a】The other half of the wording: the core now *does* report a speaker stream
  // (each ridden frame's strobe count, stamped at that frame's nominal boundary). A notice
  // that still promises silence would be the page claiming a reading it does not have, in
  // the direction that misleads a user with muted audio. Tooth: put "stays silent" back in
  // `NOTICE.domain` and this is the assertion that goes red.
  assert.ok(
    !/silent/i.test(pick.notice),
    `the domain core reports strobe counts now; the notice must not promise silence: ${pick.notice}`,
  );
  assert.ok(pick.notice.includes("positions"), `the notice must say what is nominal: ${pick.notice}`);
  assert.equal(pick.notice, NOTICE.domain);
}

function testDomainAskedOnAStalePkg() {
  // A pkg/ built before 【P204a】 exports no `domain` constructor. Picking it anyway
  // would throw inside newGame() and leave a black canvas, so the page must fall back
  // AND say so. Tooth: drop the `hasDomain` guard in engine.js and this is the test
  // that goes red.
  const pick = pickEngine({ search: "?engine=domain", hasDomain: false });
  assert.equal(pick.engine, SEMANTIC, "a missing constructor must never be picked");
  assert.ok(pick.notice.includes("SabotageWasm.domain"), "the notice must name what is missing");
  assert.ok(pick.notice.includes("semantic"), "the notice must say what the user got instead");
  assert.equal(pick.notice, NOTICE.domainUnsupported);
}

function testUnknownValue() {
  // ★【P275a】A typo falls back to the **default** core — visibly, not silently.
  const pick = pickEngine({ search: "?engine=domian", hasDomain: true });
  assert.equal(pick.engine, DOMAIN);
  assert.equal(pick.notice, NOTICE.engineUnknown, "a typo must be visible, not silently default");
  assert.ok(pick.notice.includes("unknown ?engine="), "the notice must name the typo");
  const stale = pickEngine({ search: "?engine=domian", hasDomain: false });
  assert.equal(stale.engine, SEMANTIC);
  assert.equal(
    stale.notice,
    NOTICE.defaultUnsupported,
    "a stale pkg falls back the same way, with its own notice",
  );
}

function testRomWins() {
  // A dropped-in image is only executable by the archival core: the domain core has no
  // use for a ROM, and a semantic core would ignore the user's bytes.
  const asked = pickEngine({ search: "?engine=domain", hasDomain: true, hasRom: true });
  assert.equal(asked.engine, ROM);
  assert.equal(asked.notice, NOTICE.romOverridesEngine);
  const machine = pickEngine({ search: "?engine=machine", hasDomain: true, hasRom: true });
  assert.equal(machine.engine, ROM);
  assert.equal(
    machine.notice,
    NOTICE.romOverridesEngine,
    "the machine alias must be overridden visibly too",
  );
  const plain = pickEngine({ search: "?debug", hasRom: true });
  assert.equal(plain.engine, ROM);
  assert.equal(plain.notice, null);
}

/** ★Deploy coverage: every module `main.js` imports must actually reach the GitHub
 * Pages artifact. The deploy step used to copy an explicit file list (`cp web/index.html
 * web/main.js`), so a **new** module would be left outside the site — and the workflow's
 * reference guard only scans the four game pages' `src`/`href`, never a module `import`,
 * so the miss would be a silent 404 in production. The web build's `pkg/` is generated by
 * `wasm-bindgen` into the artifact and is therefore not checked here.
 * Tooth: put the cp line back to explicit names and this goes red.
 */
function testDeployCoversHostImports() {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..");
  const mainSrc = readFileSync(join(root, "implementations/rust/web/main.js"), "utf8");
  const workflow = readFileSync(join(root, ".github/workflows/pages.yml"), "utf8");
  // Both import shapes count: `import x from "./a.js"` and a bare `import "./a.js"`.
  const imports = [
    ...[...mainSrc.matchAll(/from "\.[/]([^"]+)"/g)].map((m) => m[1]),
    ...[...mainSrc.matchAll(/import "\.[/]([^"]+)"/g)].map((m) => m[1]),
  ].filter((f) => !f.startsWith("pkg/"));
  assert.ok(imports.includes("engine.js"), "main.js must import its chooser from ./engine.js");
  const cpLine = workflow.match(/^\s*cp web\/.*/m);
  assert.ok(cpLine, "pages.yml must still copy the web host");
  for (const file of imports) {
    const shipped = cpLine[0].includes(`web/${file}`) || cpLine[0].includes("web/*.js");
    assert.ok(shipped, `pages.yml does not ship web/${file} — the deployed page 404s on it`);
  }
  // The artifact guard must iterate the same glob, not a hand-kept list: a per-file
  // guard is a second place to forget, and it fails by staying green.
  assert.ok(
    /for f in implementations[/]rust[/]web[/][*][.]js/.test(workflow),
    "the artifact guard must iterate implementations/rust/web/*.js, not a hand-kept file list",
  );
}

for (const t of [
  testRequestedEngine,
  testDefaultIsDomain,
  testDefaultOnAStalePkg,
  testDomainAskedAndAvailable,
  testDomainAskedOnAStalePkg,
  testUnknownValue,
  testRomWins,
  testDeployCoversHostImports,
]) {
  t();
}
console.log(
  `engine choice + deploy coverage: PASS (${NOTICE.domainUnsupported ? "notices pinned" : "no notices"})`,
);
