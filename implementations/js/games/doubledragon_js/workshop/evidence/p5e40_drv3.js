"use strict";
/* P5e40 · 交付页 A/B 对拍（仓外仪器）：用真带子喂 window.__drive（index.html step() 的原生逐帧输入钩子）
 * ⇒ 输入时间线与 bundle 无关，两条腿逐帧同轴；逐帧哈希 m.video()（PPU 输出缓冲）+ RAM 探针。
 * 用法: node drv2.js <URL> <tape.json> <frames> <out.json> */
const crypto = require("crypto");
const fs = require("fs");
const puppeteer = require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE = "/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const URLA = process.argv[2], TAPE = process.argv[3];
const FRAMES = parseInt(process.argv[4] || "20000", 10), OUT = process.argv[5];
const tape = JSON.parse(fs.readFileSync(TAPE, "utf8"));
if ((tape.resets || []).length || (tape.pokes || []).length) throw new Error("该带含 resets/pokes，页面侧不支持，换纯控制器带");
const FR = tape.frames.slice(0, FRAMES);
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
  await page.evaluate((tgt) => { const m = window.__m; const orig = m.cpu.physOf.bind(m.cpu);
    window.__hits = 0; window.__acc = 0;
    m.cpu.physOf = (a) => { const ph = orig(a); if (ph === tgt) window.__hits++; return ph; }; }, 0x1da47);
  const boot = await page.evaluate(() => { const m = window.__m;
    return { routines: m.idiomInfo ? m.idiomInfo.routines : -1,
      erased: m.compiledInfo ? m.compiledInfo.erased : -1, rafQueued: window.__d.q.length }; });
  const t0 = Date.now();
  const res = await page.evaluate((spec) => {
    const d = window.__d, FRAME_MS = 1000 / 60.0988, m = window.__m;
    const fEl = document.getElementById("f"), ram = m.bus.mem;
    let fr = null;
    window.__drive = (f) => (f < spec.fr.length ? spec.fr[f] | 0 : 0);
    const vh = new Array(spec.fr.length).fill(0);
    const probes = [];
    let enterF = -1, maxX = -1, distinct = 0, steps = 0;
    const seen = new Set();
    for (let i = 0; i < spec.fr.length * 2 + 80; i++) {
      const cb = d.q.shift();
      if (!cb) break;
      d.t += FRAME_MS; cb(d.t); steps++;
      const f = (parseInt(fEl.textContent, 10) || 0) - 1;   // 本轮渲染的帧号（step 完 frames 已自增）
      if (f >= 0 && f < spec.fr.length && !vh[f]) {
        const buf = m.video(), u = (buf instanceof Uint32Array) ? buf : new Uint32Array(buf.buffer);
        let h = 2166136261 >>> 0;
        for (let p = 0; p < u.length; p += 1) { h ^= u[p]; h = Math.imul(h, 16777619) >>> 0; }
        vh[f] = h >>> 0;
        if (!seen.has(h)) { seen.add(h); distinct++; }
        const inG = (ram[0x3c] & 0x80) !== 0, hi = ram[0x80];
        if (inG && enterF < 0) enterF = f;
        if (hi <= 3) { const x16 = (hi << 8) | ram[0x77]; if (x16 > maxX) maxX = x16; }
        if (f % spec.every === 0) probes.push([f, inG ? 1 : 0, hi <= 3 ? ((hi << 8) | ram[0x77]) : -1,
          ram[0x89], ram[0x420], ram[0x422]]);
      }
      if (f >= spec.fr.length - 1) break;
    }
    window.__drive = null;
    const got = vh.filter((v) => v !== 0).length;
    let agg = 2166136261 >>> 0;
    for (let f = 0; f < spec.fr.length; f++) { agg ^= vh[f]; agg = Math.imul(agg, 16777619) >>> 0; }
    const c = document.getElementById("c");
    return { steps, framesEl: parseInt(fEl.textContent, 10) || 0, framesHashed: got,
      aggVideo: agg >>> 0, distinct, enterF, maxX, probes,
      wild: (document.getElementById("wildbox") || {}).innerText || null,
      dead: /引擎停止/.test(fEl.innerText || ""), png1800: c.toDataURL("image/png"),
      seq: vh.slice(0, spec.fr.length), hits: window.__hits };
  }, { fr: FR, every: 500 });
  const ms = Date.now() - t0;
  const meta = { url: URLA, tape: TAPE, framesRequested: FR.length, boot, ms,
    steps: res.steps, framesEl: res.framesEl, framesHashed: res.framesHashed,
    aggVideo: res.aggVideo, distinctVideoFrames: res.distinct, enterFrame: res.enterF,
    maxX: res.maxX, wild: res.wild, dead: res.dead, errs: errs.slice(0, 10), errCount: errs.length,
    probes: res.probes, physHitsAt_1da47: res.hits, seqSha256: crypto.createHash("sha256").update(res.seq.join(",")).digest("hex"),
    seq: res.seq };
  fs.writeFileSync(OUT, JSON.stringify(meta));
  fs.writeFileSync(OUT.replace(/\.json$/, "_final.png"), Buffer.from(res.png1800.split(",")[1], "base64"));
  console.log(JSON.stringify({ framesHashed: res.framesHashed, aggVideo: res.aggVideo,
    distinct: res.distinct, enterFrame: res.enterF, maxX: res.maxX, errCount: res.errCount,
    physHitsAt_1da47: res.hits,
    routines: boot.routines, ms, dead: res.dead, wild: res.wild }, null, 1));
  await b.close();
})().catch((e) => { console.error("RUNNER", e); process.exit(1); });
