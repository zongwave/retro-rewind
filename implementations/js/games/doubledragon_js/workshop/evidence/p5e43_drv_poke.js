"use strict";
/* P5e43 · 交付页 A/B 逐帧对拍（**含 poke 注入 + 冷重启**，仓外仪器）
 * 继承 P5e41 evidence/p5e41_drv_state.js：画面＝逐帧哈希 m.video() 256×240 packed RGB；
 * 状态＝逐字照抄 workshop/tools/machine_xcheck.js 的 snapM() 十六元组 ⇒ 与锁步闸门同一把尺。
 * 本批新增两条机制，时机**逐字照抄** machine_xcheck.js：
 *   poke (xcheck:105)：tape.pokes=[{frame:F,writes:[[addr,byte],...]}] ⇒ 在帧 F **步帧+哈希之后**
 *                      写 m.bus.mem[addr]=byte（＝ours.bus.mem[a]=v 的同一时机；先记 before 再写）
 *   reset(xcheck:97) ：tape.resets=[F,...] ⇒ 在帧 F **步帧之前**整页重导航＝新页面＋新 Machine＋
 *                      重跑 enableCompiled ⇒ 页面侧唯一干净的冷重启类比件（enableCompiled 原地抹
 *                      共享 ROM 图 ⇒ 复用同一 image 会 loadROM(0xFF)，xcheck 为此每次 boot 重取净 ROM）
 * 2P 轨 frames2：**不喂**（沿用仓内既有口径 band_survey_pad2007.js:16／p5b90_band_map.md:180
 *              "没有工具声明过它是端口 2 的按键流，擅自喂＝替磁带发明语义"）；只登记笔数。
 * 牙齿开关（负对照腿专用，环境变量）：
 *   TEETH_POKE_FLIP=<absF[,..]>  该帧注入的每个字节 +1 ⇒ 证明 poke 路径与两条摘要对注入敏感
 *   TEETH_SKIP_RESET=<absF[,..]> 该 reset 帧**不**重导航 ⇒ 证明 boot 边界真被走到且承重
 * 用法: node p5e43_drv_poke.js <URL> <tape.json> <frames> <out.json> [physHex] */
const crypto = require("crypto");
const fs = require("fs");
const puppeteer = require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE = "/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const URLA = process.argv[2], TAPE = process.argv[3];
const REQ = parseInt(process.argv[4] || "0", 10), OUT = process.argv[5];
const PHYS = process.argv[6] ? parseInt(process.argv[6], 16) : 0;
const tape = JSON.parse(fs.readFileSync(TAPE, "utf8"));
const pokes = (tape.pokes || []).slice().sort((a, b) => a.frame - b.frame);
const resets = (tape.resets || []).slice().sort((a, b) => a - b).filter((f) => f > 0);
const N = REQ > 0 ? Math.min(REQ, tape.frames.length) : tape.frames.length;
const skip = new Set((process.env.TEETH_SKIP_RESET || "").split(",").filter(Boolean).map(Number));
const flip = new Set((process.env.TEETH_POKE_FLIP || "").split(",").filter(Boolean).map(Number));
const cuts = [0].concat(resets.filter((f) => f < N)).concat([N]);
const segs = [];
for (let i = 0; i + 1 < cuts.length; i++) if (cuts[i + 1] > cuts[i]) segs.push([cuts[i], cuts[i + 1]]);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// P5e43-pushfix：apply(...) 传 10 万+实参会 RangeError（实测 180k 帧单段带） ⇒ 改逐元素 push，数组内容与顺序不变 ⇒ 摘要不变
const pushAll = (dst, src) => { for (let i = 0; i < src.length; i++) dst.push(src[i]); };
const pokeMap = (lo, hi) => { const m = {}; for (const p of pokes) if (p.frame >= lo && p.frame < hi) m[p.frame] = p.writes; return m; };
const flipMap = (lo, hi) => { const m = {}; for (const p of pokes) if (flip.has(p.frame) && p.frame >= lo && p.frame < hi) m[p.frame] = 1; return m; };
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
  const V = [], S = [], SMP = [], LEDGER = [], BOOTS = [], SEGS = [];
  let steps = 0, dead = false, wild = null, notes = [], hitsEnd = 0, bootsSkipped = [], booted = 0;
  for (let si = 0; si < segs.length; si++) {
    const s0 = segs[si][0], s1 = segs[si][1];
    const pm = pokeMap(s0, s1), fl = flipMap(s0, s1);
    if (si > 0 && skip.has(s0)) {            // 牙齿腿：跳过这次冷重启（其余一切照常）
      notes.push("SKIP-BOOT@" + s0); bootsSkipped.push(s0);
      const patched = await page.evaluate((arg) => {
        if (!window.__spec) return false;
        const c0 = parseInt(document.getElementById("f").textContent, 10) || 0;
        const sp = window.__spec; sp.off = arg.s0 - c0; sp.end = arg.s1; sp.pokes = arg.pm; sp.flips = arg.fl;
        window.__R.done = arg.s0; return true;
      }, { s0: s0, s1: s1, pm: pm, fl: fl });
      if (!patched) { notes.push("NO-SPEC-AT-SKIP@" + s0); break; }
    } else {
      const url = URLA + (URLA.includes("?") ? "&" : "?") + "s=" + si + "&r=" + Date.now();
      await page.goto(url, { waitUntil: "domcontentloaded", timeout: 180000 });
      let ready = false, tries = 0;
      for (; tries < 360; tries++) { await sleep(500); ready = await page.evaluate(() => !!window.__m); if (ready) break; }
      if (!ready) { notes.push("BOOT-FAIL@seg" + si); break; }
      const bt = await page.evaluate((phys) => { const m = window.__m;
        if (phys) { const orig = m.cpu.physOf.bind(m.cpu); window.__hits = 0;
          m.cpu.physOf = (a) => { const ph = orig(a); if (ph === phys) window.__hits++; return ph; }; }
        return { routines: m.idiomInfo ? m.idiomInfo.routines : -1,
          erased: m.compiledInfo ? m.compiledInfo.erased : -1, rafQueued: window.__d.q.length,
          hasPpu: !!m.ppu, hasApu: !!m.apu, hasBus: !!m.bus,
          framesEl: parseInt(document.getElementById("f").textContent, 10) || 0 };
      }, PHYS);
      booted++;
      BOOTS.push({ atFrame: s0, seg: si, fresh: si > 0, routines: bt.routines, erased: bt.erased,
        rafQueued: bt.rafQueued, hasPpu: bt.hasPpu, hasApu: bt.hasApu, hasBus: bt.hasBus, framesEl: bt.framesEl });
      await page.evaluate((spec) => {
        const m = window.__m; window.__spec = spec;
        window.__R = { seen: {}, smp: [], steps: 0, ledger: [], done: spec.s0, notes: [] };
        window.__drive = (f) => (spec.off + f < spec.fr.length ? spec.fr[spec.off + f] | 0 : 0);
        window.__snap = () => { const c = m.cpu, bb = m.bus, p = m.ppu, a = m.apu;
          let ram = 0; for (let i = 0; i < 0x800; i += 7) ram = (ram * 31 + bb.mem[i]) >>> 0;
          return [bb.cycles >>> 0, c.pc, c.sp, c.a, c.x, c.y, c.status, bb.irqFlags, bb.dataBus,
            ram, p.v >>> 0, p.line, p.dot, p.oddFrame, a.frameCycleCounter, a.frameStep]; };
      }, { fr: tape.frames.slice(0, N), off: s0 - bt.framesEl, s0: s0, end: s1, pokes: pm, flips: fl });
    }
    const before = V.length;
    let done = s0;
    while (done < s1) {
      const r = await page.evaluate((from) => {
        const d = window.__d, m = window.__m, R = window.__R, spec = window.__spec;
        const FRAME_MS = 1000 / 60.0988, fEl = document.getElementById("f");
        const out = { v: [], s: [], smp: [], ledger: [], notes: [], steps: 0, hits: window.__hits | 0 };
        let last = from;
        for (let i = 0; i < (spec.end - from) * 2 + 40 && R.done < spec.end;) {
          const cb = d.q.shift();
          if (!cb) { out.notes.push("EMPTY-RAF at " + R.done); break; }
          d.t += FRAME_MS; cb(d.t); R.steps++; out.steps++;
          const f = (parseInt(fEl.textContent, 10) || 0) - 1 + spec.off;
          if (f >= last && f < spec.end && !R.seen[f]) {
            const buf = m.video(), u = (buf instanceof Uint32Array) ? buf : new Uint32Array(buf.buffer);
            let h = 2166136261 >>> 0;
            for (let p = 0; p < u.length; p++) { h ^= u[p]; h = Math.imul(h, 16777619) >>> 0; }
            const st = window.__snap();
            let hs = 2166136261 >>> 0;
            for (let p = 0; p < st.length; p++) { hs ^= st[p] | 0; hs = Math.imul(hs, 16777619) >>> 0; }
            R.seen[f] = 1; out.v.push(h >>> 0); out.s.push(hs >>> 0);
            if (f % 5000 === 0) { R.smp.push([f].concat(st)); out.smp.push([f].concat(st)); }
            const w = spec.pokes[f];                    // xcheck:105 ⇒ 帧 f 步帧之后再注入
            if (w) for (const pair of w) {
              const addr = pair[0]; let val = pair[1]; const flipped = !!spec.flips[f];
              if (flipped) val = (val + 1) & 0xff;
              const before = m.bus.mem[addr]; m.bus.mem[addr] = val;
              out.ledger.push([f, addr, before | 0, m.bus.mem[addr] | 0, flipped ? 1 : 0]);
            }
            R.done = f + 1; last = f + 1;
          }
          if (f >= spec.end - 1) { R.done = spec.end; }
          if (f >= spec.fr.length - 1) break;
        }
        const wb = document.getElementById("wildbox");
        out.dead = /引擎停止/.test(fEl.innerText || "");
        out.wild = wb ? wb.innerText.slice(0, 200) : null;
        out.done = R.done; out.totalSteps = R.steps; out.hits = window.__hits | 0;
        return out;
      }, done);
      pushAll(V, r.v); pushAll(S, r.s); pushAll(SMP, r.smp);
      pushAll(LEDGER, r.ledger);
      steps = r.totalSteps; hitsEnd = r.hits; dead = dead || r.dead; wild = wild || r.wild;
      pushAll(notes, r.notes.slice(0, 5));
      if (r.done <= done) { notes.push("STALL@" + done); break; }
      done = r.done;
    }
    SEGS.push({ seg: si, s0: s0, s1: s1, hashed: V.length - before, stepsEnd: steps, hitsEnd: hitsEnd });
  }
  const sha = (a) => crypto.createHash("sha256").update(a.join(",")).digest("hex");
  const meta = { url: URLA, tape: TAPE, framesRequested: N, framesHashed: V.length,
    tapesKeys: Object.keys(tape).sort(), frames2Len: (tape.frames2 || []).length, frames2Fed: false,
    pokesIn: pokes.length, pokesInWindow: pokes.filter((p) => p.frame < N).length,
    writesExpected: pokes.filter((p) => p.frame < N).reduce((a, p) => a + p.writes.length, 0),
    writesApplied: LEDGER.length, resetsIn: resets.length, segments: segs.length,
    boots: BOOTS, booted: booted, bootsSkipped: bootsSkipped,
    teeth: { flip: Array.from(flip), skipReset: Array.from(skip) },
    segs: SEGS, steps: steps, dead: dead, wild: wild, errs: errs.slice(0, 10), errCount: errs.length,
    notes: notes.slice(0, 20), physTarget: PHYS ? "0x" + PHYS.toString(16) : null, physHits: hitsEnd,
    videoSeqSha256: sha(V), stateSeqSha256: sha(S), samples: SMP, pokeLedger: LEDGER };
  fs.writeFileSync(OUT, JSON.stringify(meta));
  console.log(JSON.stringify({ tape: TAPE.split("/").pop(), segs: segs.length, frames: V.length,
    videoSeqSha256: meta.videoSeqSha256.slice(0, 16), stateSeqSha256: meta.stateSeqSha256.slice(0, 16),
    writes: LEDGER.length + "/" + meta.writesExpected, boots: booted, skipped: bootsSkipped.length,
    routines: BOOTS.map((x) => x.routines).join("/"), errCount: meta.errCount, dead: dead,
    wild: !!wild, notes: meta.notes.slice(0, 3) }));
  await b.close();
})().catch((e) => { console.error("RUNNER", e); process.exit(1); });
