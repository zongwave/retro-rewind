"use strict";
/* P5e40 · 交付页帧步进驱动器（仓外仪器，不改仓内任何文件）
 * 做法：document 起站前劫持 requestAnimationFrame ⇒ 页面自己那套
 *       while(acc>=FRAME_MS) 累加器照跑，但时钟由我们注入（dt≈FRAME_MS ⇒ 每回调≈1 逻辑帧）
 *       ⇒ "逻辑帧号 → 画面像素"可复现。浮点尾差偶尔让一回调走 2 帧（MAX_CATCHUP 允许），
 *       因此本仪器把"实际帧号 + 每次按键实际帧号 + 双步进台账"一起返回，
 *       两条腿只有在这些时间线台账也逐字节相同的前提下，像素对拍才算同轴。
 * 用法: node drv.js <URL> <frames> <out.json> */
const crypto = require("crypto");
const fs = require("fs");
const puppeteer = require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE = "/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const URLA = process.argv[2];
const FRAMES = parseInt(process.argv[3] || "1800", 10);
const OUT = process.argv[4];
const CHECKS = [30, 60, 120, 240, 300, 600, 900, 1200, 1500, FRAMES];
const KEYS = [];
const tap = (f, code) => { KEYS.push([f, "down", code]); KEYS.push([f + 5, "up", code]); };
KEYS.push([60, "down", "Enter"]); KEYS.push([66, "up", "Enter"]);
KEYS.push([240, "down", "KeyD"]); KEYS.push([1560, "up", "KeyD"]);
for (let t = 300; t <= 1400; t += 45) tap(t, "KeyZ");
for (let t = 330; t <= 1400; t += 90) tap(t, "KeyX");
KEYS.sort((a, b) => a[0] - b[0] || (a[1] === "up" ? -1 : 1));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
(async () => {
  const b = await puppeteer.launch({ executablePath: EXE, headless: "new",
    args: ["--no-sandbox", "--disable-setuid-sandbox", "--disable-gpu"],
    defaultViewport: { width: 900, height: 660 } });
  const page = await b.newPage();
  const errs = [];
  page.on("pageerror", (e) => errs.push("pageerror: " + e.message.slice(0, 200)));
  page.on("console", (m) => { if (m.type() === "error" && !/Failed to load resource/.test(m.text()))
    errs.push("console: " + m.text().slice(0, 200)); });
  page.on("response", (r) => { const u = r.url();
    if (r.status() >= 400 && !/favicon/.test(u)) errs.push("HTTP " + r.status() + " " + u.slice(-70)); });
  await page.evaluateOnNewDocument(() => {
    window.__d = { q: [], t: 0, seq: 0 };
    window.requestAnimationFrame = (cb) => { window.__d.q.push(cb); return ++window.__d.seq; };
    window.cancelAnimationFrame = () => {};
  });
  await page.goto(URLA, { waitUntil: "domcontentloaded", timeout: 60000 });
  let ready = false, tries = 0;
  for (; tries < 240; tries++) { await sleep(500);
    ready = await page.evaluate(() => !!window.__m); if (ready) break; }
  if (!ready) { console.log("BOOT FAIL", errs.join("\n")); await b.close(); process.exit(1); }
  const boot = await page.evaluate(() => {
    const m = window.__m;
    return { routines: m.idiomInfo ? m.idiomInfo.routines : -1,
      erased: m.compiledInfo ? m.compiledInfo.erased : -1,
      rafQueued: window.__d.q.length, rafCalls: window.__d.seq };
  });
  const res = await page.evaluate((spec) => {
    const d = window.__d, FRAME_MS = 1000 / 60.0988;
    const c = document.getElementById("c"), fEl = document.getElementById("f");
    const out = { checks: {}, steps: 0, notes: [], fired: [] };
    let ki = 0, ci = 0;
    for (let i = 0; i < spec.frames * 2 + 80; i++) {
      const cb = d.q.shift();
      if (!cb) { out.notes.push("EMPTY-RAF i=" + i + " steps=" + out.steps); break; }
      const f0 = parseInt(fEl.textContent, 10) || 0;
      while (ki < spec.keys.length && spec.keys[ki][0] <= f0 + 1) {
        const k = spec.keys[ki++];
        window.dispatchEvent(new KeyboardEvent(k[1] === "down" ? "keydown" : "keyup", { code: k[2] }));
        out.fired.push([f1safe(), k[1], k[2]]);
      }
      d.t += FRAME_MS;
      cb(d.t);
      out.steps++;
      const f1 = parseInt(fEl.textContent, 10) || 0;
      if (f1 !== f0 && f1 !== f0 + 1) out.notes.push("DS@" + i + ":" + f0 + "->" + f1);
      while (ci < spec.checks.length && f1 >= spec.checks[ci]) {
        out.checks[spec.checks[ci]] = c.toDataURL("image/png");
        out.checks["_at_" + spec.checks[ci]] = f1;
        ci++;
      }
      if (f1 >= spec.frames) break;
    }
    function f1safe() { return parseInt(fEl.textContent, 10) || 0; }
    out.framesFinal = parseInt(fEl.textContent, 10) || 0;
    const w = document.getElementById("wildbox");
    out.wild = w ? w.innerText.slice(0, 300) : null;
    out.dead = /引擎停止/.test(fEl.innerText || "");
    return out;
  }, { frames: FRAMES, checks: CHECKS, keys: KEYS });
  const hashes = {}, at = {};
  for (const k of Object.keys(res.checks)) {
    if (k.startsWith("_at_")) { at[k.replace("_at_", "")] = res.checks[k]; continue; }
    const b64 = res.checks[k].split(",")[1];
    hashes[k] = crypto.createHash("sha256").update(Buffer.from(b64, "base64")).digest("hex");
  }
  const meta = { url: URLA, framesRequested: FRAMES, steps: res.steps, framesFinal: res.framesFinal,
    boot, fired: res.fired, notes: res.notes, noteCount: res.notes.length,
    wild: res.wild, dead: res.dead, errs: errs.slice(0, 10), errCount: errs.length,
    checkAt: at, hashes };
  fs.writeFileSync(OUT, JSON.stringify(meta, null, 1));
  console.log(JSON.stringify({ framesFinal: meta.framesFinal, steps: meta.steps,
    noteCount: meta.noteCount, notes: meta.notes.slice(0, 12), errCount: meta.errCount,
    routines: boot.routines, erased: boot.erased, fired: res.fired.length,
    checkAt: at, wild: res.wild, dead: res.dead }, null, 1));
  await b.close();
})().catch((e) => { console.error("RUNNER", e); process.exit(1); });
