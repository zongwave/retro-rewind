#!/usr/bin/env node
"use strict";
/* Regression test for the browser-only high-score persistence layer.
 *
 *   node workshop/tools/test_web_highscore.js
 *
 * Requires workshop/web/bundle.js to be current (run build_web.js first).
 * The test stubs just enough DOM to boot the real bundle in Node.
 */
const assert = require("assert");
const H = require("../web/highscore.js");
const { SabotageMachine } = require("../boards/sabotage/machine.js");
const DATA = require("../gen/sabotage.data.gen.js");
const PROG = require("../gen/sabotage.prg.gen.js");
const IDIOMS = require("../../idiom");

function fakeStorage(initial = []) {
  const map = new Map(initial);
  return {
    map,
    getItem(k) { return map.has(k) ? map.get(k) : null; },
    setItem(k, v) { map.set(k, String(v)); },
  };
}

function testBcd() {
  const m = { ram: new Uint8Array(0xc000) };
  for (const n of [0, 1, 9, 10, 12, 99, 100, 999, 1000, 1234, 9999]) {
    H.write(m, n);
    assert.strictEqual(H.read(m), n, "BCD round-trip " + n);
  }
}

function testStorage() {
  const store = fakeStorage();
  const m = { ram: new Uint8Array(0xc000) };
  H.write(m, 1234);
  assert.strictEqual(H.save(m, store), true);
  assert.strictEqual(store.map.get(H.KEY), "1234");

  const restored = { ram: new Uint8Array(0xc000) };
  assert.strictEqual(H.restore(restored, store), 1234);
  assert.strictEqual(H.read(restored), 1234);

  H.write(restored, 5);
  assert.strictEqual(H.save(restored, store), false);
  assert.strictEqual(store.map.get(H.KEY), "1234");
}

function textPage(m) {
  const rows = [];
  for (let row = 0; row < 24; row++) {
    const base = 0x400 + (row & 7) * 0x80 + (row >> 3) * 0x28;
    let line = "";
    for (let col = 0; col < 40; col++) {
      const ch = m.ram[base + col] & 0x7f;
      line += ch >= 0x20 && ch < 0x7f ? String.fromCharCode(ch) : " ";
    }
    rows.push(line);
  }
  return rows.join("\n");
}

function testTitleText() {
  const store = fakeStorage([[H.KEY, "1234"]]);
  const m = new SabotageMachine();
  m.loadData(DATA);
  m.enableCompiled(PROG);
  m.applyIdioms(IDIOMS);
  m.runTo(0x400e);
  assert.strictEqual(H.restore(m, store), 1234);
  m.runTo(0x4044);
  const text = textPage(m);
  assert(text.includes("HIGH SCORE:"), "title page missing HIGH SCORE:");
  assert(text.includes("1234"), "title page missing restored score 1234");
}

function testBundleBoot() {
  const store = fakeStorage([[H.KEY, "1234"]]);
  const ctx = {
    fillStyle: "", font: "", textBaseline: "",
    fillRect() {}, fillText() {},
    createImageData(w, h) { return { data: new Uint8ClampedArray(w * h * 4) }; },
    putImageData() {},
  };
  const canvas = {
    width: 0, height: 0, style: {},
    getContext() { return ctx; },
    addEventListener() {},
    getBoundingClientRect() { return { left: 0, top: 0, width: 280, height: 192 }; },
  };
  const status = { textContent: "" };
  const listeners = {};
  global.window = { addEventListener(type, fn) { listeners[type] = fn; } };
  global.document = {
    readyState: "complete",
    body: { style: {} },
    getElementById(id) { return id === "screen" ? canvas : status; },
    querySelector() { return null; },
    addEventListener() {},
  };
  global.location = { search: "?debug" };
  global.localStorage = store;
  global.requestAnimationFrame = () => {};

  require("../web/bundle.js");
  assert.strictEqual(global.window.__sabotage.stats().highScore, 1234);
  assert.strictEqual(status.textContent, "Press any key / click to start");

  listeners.keydown({ key: "r", preventDefault() {} });
  assert.strictEqual(global.window.__sabotage.stats().highScore, 1234);
}

testBcd();
testStorage();
testTitleText();
testBundleBoot();
console.log("web high-score persistence: PASS");
