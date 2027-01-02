"use strict";
/* P5e41 · 交付页 A/B 逐帧对拍（状态＋画面双 digest，仓外仪器）
 * 状态口径＝逐字照抄 workshop/tools/machine_xcheck.js 的 snapM()（cyc/pc/sp/a/x/y/st/irq/dmc/
 * ramhash($0000..$07FF 每 7 字节)/ppu.v/line/dot/oddFrame/apu.frameCycleCounter/apu.frameStep）
 * ⇒ 页面侧 A/B 用的状态向量与"对 golden 的锁步闸门"同一口径。
 * 画面＝逐帧哈希 m.video() 的 256×240 packed RGB。
 * 输入＝window.__drive(f)（index.html step() 原生钩子）吃仓内纯控制器带 ⇒ 与 bundle 无关。
 * 用法: node p5e41_drv_state.js <URL> <tape.json> <frames> <out.json> [physHex] */
const crypto = require("crypto");
const fs = require("fs");
const puppeteer = require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE = "/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const URLA = process.argv[2], TAPE = process.argv[3];
const FRAMES = parseInt(process.argv[4] || "20000", 10), OUT = process.argv[5];
const PHYS = process.argv[6] ? parseInt(process.argv[6], 16) : 0;
const tape = JSON.parse(fs.readFileSync(TAPE, "utf8"));
if ((tape.resets || []).length || (tape.pokes || []).length) throw new Error("含 resets/pokes ⇒ 页面侧不支持，换纯控制器带");
const N = Math.min(FRAMES, tape.frames.length);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
(async () => {
  const b = await puppeteer.launch({ executablePath: EXE, headless: "new", protocolTimeout: 0,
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
  await page.goto(URLA, { waitUntil: "domcontentloaded", timeout: 120000 });
  let ready = false, tries = 0;
  for (; tries < 300; tries++) { await sleep(500);
    ready = await page.evaluate(() => !!window.__m); if (ready) break; }
  if (!ready) { console.log("BOOT FAIL " + errs.join(" | ")); await b.close(); process.exit(1); }
  const boot = await page.evaluate((phys) => { const m = window.__m;
    if (phys) { const orig = m.cpu.physOf.bind(m.cpu); window.__hits = 0;
      m.cpu.physOf = (a) => { const ph = orig(a); if (ph === phys) window.__hits++; return ph; }; }
    return { routines: m.idiomInfo ? m.idiomInfo.routines : -1,
      erased: m.compiledInfo ? m.compiledInfo.erased : -1, rafQueued: window.__d.q.length,
      hasPpu: !!m.ppu, hasApu: !!m.apu, hasBus: !!m.bus };
  }, PHYS);
  await page.evaluate((spec) => {
    const m = window.__m;
    window.__drive = (f) => (f < spec.fr.length ? spec.fr[f] | 0 : 0);
    window.__R = { v: new Array(spec.fr.length).fill(0), s: new Array(spec.fr.length).fill(0),
      smp: [], steps: 0, notes: [], done: 0, dead: false, wild: null };
    window.__spec = spec;
    // machine_xcheck.js snapM() 同款状态向量
    window.__snap = () => { const c = m.cpu, bb = m.bus, p = m.ppu, a = m.apu;
      let ram = 0; for (let i = 0; i < 0x800; i += 7) ram = (ram * 31 + bb.mem[i]) >>> 0;
      return [bb.cycles >>> 0, c.pc, c.sp, c.a, c.x, c.y, c.status, bb.irqFlags, bb.dataBus,
        ram, p.v >>> 0, p.line, p.dot, p.oddFrame, a.frameCycleCounter, a.frameStep]; };
  }, { fr: tape.frames.slice(0, N) });
  const V = [], S = [], SMP = [];
  let done = 0, steps = 0, dead = false, wild = null, notes = [];
  while (done < N) {
    const r = await page.evaluate((a) => {
      const d = window.__d, m = window.__m, R = window.__R, spec = window.__spec;
      const FRAME_MS = 1000 / 60.0988, fEl = document.getElementById("f");
      const out = { v: [], s: [], smp: [], steps: 0, notes: [] };
      const end = Math.min(a + 10000, spec.fr.length);
      for (let i = 0; i < (end - a) * 2 + 40 && R.done < end;) {
        const cb = d.q.shift();
        if (!cb) { out.notes.push("EMPTY-RAF at " + R.steps); break; }
        d.t += FRAME_MS; cb(d.t); R.steps++; out.steps++;
        const f = (parseInt(fEl.textContent, 10) || 0) - 1;
        if (f >= a && f < end && !R.v[f]) {
          const buf = m.video(), u = (buf instanceof Uint32Array) ? buf : new Uint32Array(buf.buffer);
          let h = 2166136261 >>> 0;
          for (let p = 0; p < u.length; p++) { h ^= u[p]; h = Math.imul(h, 16777619) >>> 0; }
          const st = window.__snap();
          let hs = 2166136261 >>> 0;
          for (let p = 0; p < st.length; p++) { hs ^= st[p] | 0; hs = Math.imul(hs, 16777619) >>> 0; }
          R.v[f] = h >>> 0; R.s[f] = hs >>> 0;
          out.v.push(h >>> 0); out.s.push(hs >>> 0);
          if (f % 5000 === 0) { R.smp.push([f].concat(st)); out.smp.push([f].concat(st)); }
          R.done++;
        }
        if (f >= end - 1) { R.done = end; }
        if (f >= spec.fr.length - 1) break;
      }
      const w = document.getElementById("wildbox");
      out.dead = /引擎停止/.test(fEl.innerText || "");
      out.wild = w ? w.innerText.slice(0, 200) : null;
      out.totalSteps = R.steps; out.done = R.done;
      return out;
    }, done);
    V.push.apply(V, r.v); S.push.apply(S, r.s); SMP.push.apply(SMP, r.smp);
    steps = r.totalSteps; dead = dead || r.dead; wild = wild || r.wild;
    notes.push.apply(notes, r.notes.slice(0, 5));
    if (r.done <= done) { notes.push("STALL@" + done); break; }
    done = r.done;
  }
  const fin = await page.evaluate(() => { window.__drive = null;
    return { framesEl: parseInt(document.getElementById("f").textContent, 10) || 0,
      hits: window.__hits | 0 }; });
  const sha = (arr) => crypto.createHash("sha256").update(arr.join(",")).digest("hex");
  const meta = { url: URLA, tape: TAPE, framesRequested: N, framesHashed: V.length, boot,
    steps, dead, wild, errs: errs.slice(0, 10), errCount: errs.length, notes: notes.slice(0, 20),
    framesEl: fin.framesEl, physTarget: PHYS ? "0x" + PHYS.toString(16) : null, physHits: fin.hits,
    videoSeqSha256: sha(V), stateSeqSha256: sha(S), samples: SMP,
    aggVideo: V.reduce((a, x) => Math.imul(a ^ x, 16777619) >>> 0, 2166136261),
    aggState: S.reduce((a, x) => Math.imul(a ^ x, 16777619) >>> 0, 2166136261) };
  fs.writeFileSync(OUT, JSON.stringify(meta));
  console.log(JSON.stringify({ tape: TAPE.split("/").pop(), frames: V.length,
    videoSeqSha256: meta.videoSeqSha256.slice(0, 16), stateSeqSha256: meta.stateSeqSha256.slice(0, 16),
    routines: boot.routines, physHits: meta.physHits, errCount: meta.errCount, dead, wild: !!wild,
    framesEl: meta.framesEl, notes: meta.notes.slice(0, 3) }));
  await b.close();
})().catch((e) => { console.error("RUNNER", e); process.exit(1); });
