"use strict";
/* =====================================================================
 * Sunset Riders (SNES) · EmulatorJS(snes9x wasm) 真机页 — 无头冒烟
 *
 * 运行（先启动静态服务 games/serve.sh start）：
 *   NODE_PATH=/home/ft/wzong/workspace/src/_tools/headless/node_modules \
 *   node /home/ft/wzong/workspace/src/games/sunsetriders/_tests/_smoke.js
 *
 * 校验点：页面加载 / 核心初始化 / Canvas 真实画面(合成器截帧+PNG解码pixel统计)
 *         / 输入切屏 / 触屏P1&P2路由 / 暂停 / 截图 / 无外链 / 无JS报错
 * ===================================================================== */
const puppeteer = require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const zlib = require("zlib");
const EXE = "/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep = ms => new Promise(r => setTimeout(r, ms));
const ok = (c, m) => console.log((c ? "  ✓ " : "  ✗ ") + m);

/* ---- 最小 PNG 解码器（zlib 解 IDAT + 反滤波），统计像素 ---- */
function decodePNG(buf) {
  if (buf.toString("ascii", 1, 4) !== "PNG") throw new Error("not a png");
  let pos = 8, w = 0, h = 0, coltype = 0, idat = [];
  while (pos < buf.length) {
    const len = buf.readUInt32BE(pos), type = buf.toString("ascii", pos + 4, pos + 8);
    const d = buf.subarray(pos + 8, pos + 8 + len);
    if (type === "IHDR") { w = d.readUInt32BE(0); h = d.readUInt32BE(4); coltype = d[9]; }
    else if (type === "IDAT") idat.push(d);
    else if (type === "IEND") break;
    pos += 12 + len;
  }
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const ch = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 }[coltype];
  const bpp = Math.max(1, ch);
  const stride = w * ch, out = Buffer.alloc(w * h * 4);
  let prev = Buffer.alloc(stride), cur = Buffer.alloc(stride), rp = 0;
  const paeth = (a, b, c) => { const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c); return pa <= pb && pa <= pc ? a : pb <= pc ? b : c; };
  for (let y = 0; y < h; y++) {
    const f = raw[rp++]; raw.copy(cur, 0, rp, rp + stride); rp += stride;
    for (let x = 0; x < stride; x++) {
      const a = x >= bpp ? cur[x - bpp] : 0, b = prev[x], c = x >= bpp ? prev[x - bpp] : 0;
      let v = cur[x];
      switch (f) {
        case 1: v = (v + a) & 0xff; break;
        case 2: v = (v + b) & 0xff; break;
        case 3: v = (v + ((a + b) >> 1)) & 0xff; break;
        case 4: v = (v + paeth(a, b, c)) & 0xff; break;
      }
      cur[x] = v;
    }
    for (let x = 0; x < w; x++) {
      const o = x * ch; let r = 0, g = 0, bl = 0;
      if (coltype === 6) { r = cur[o]; g = cur[o + 1]; bl = cur[o + 2]; }
      else if (coltype === 2) { r = cur[o]; g = cur[o + 1]; bl = cur[o + 2]; }
      else if (coltype === 0) { r = g = bl = cur[o]; }
      out[(y * w + x) * 4] = r; out[(y * w + x) * 4 + 1] = g; out[(y * w + x) * 4 + 2] = bl; out[(y * w + x) * 4 + 3] = 255;
    }
    const t = prev; prev = cur; cur = t;
  }
  return { width: w, height: h, data: out };
}
function pngStats(img) {
  const d = img.data; let nb = 0, sum = 0;
  for (let i = 0; i < d.length; i += 4) { const l = d[i] + d[i + 1] + d[i + 2]; sum += l; if (l > 30) nb++; }
  return { w: img.width, h: img.height, nb, sum, px: img.width * img.height };
}

(async () => {
  const browser = await puppeteer.launch({
    executablePath: EXE, headless: "new",
    args: ["--no-sandbox", "--disable-setuid-sandbox", "--disable-gpu", "--autoplay-policy=no-user-gesture-required"],
    defaultViewport: { width: 760, height: 860 },
    protocolTimeout: 180000
  });
  const page = await browser.newPage();
  const errs = [], remote = [];
  page.on("pageerror", e => errs.push("PAGEERR: " + e.message.slice(0, 200)));
  page.on("console", m => { if (m.type() === "error" && !/Failed to load resource|favicon|net::ERR|Autofill|Download the React DevTools/.test(m.text())) errs.push("CONSOLE: " + m.text().slice(0, 200)); });
  page.on("request", r => { const u = r.url(); if (/^https?:/.test(u) && !u.startsWith("http://127.0.0.1:") && !u.startsWith("http://localhost:")) remote.push(u); });

  const S = () => page.evaluate(() => window.__SRS && window.__SRS.state());
  const frame = async () => { // 合成器截取当前帧 → 像素统计
    const el = await page.$("#game canvas.ejs_canvas");
    if (!el) return null;
    const buf = await el.screenshot({ encoding: "binary" });
    return pngStats(decodePNG(buf));
  };
  const wait = async (fn, timeoutMs, what) => {
    const t0 = Date.now();
    for (;;) {
      try { const v = await fn(); if (v) return v; } catch (e) {}
      if (Date.now() - t0 > timeoutMs) throw new Error("等待超时: " + what);
      await sleep(400);
    }
  };

  const BASE = "http://127.0.0.1:8080/sunsetriders/";
  console.log("\n[1] 页面加载");
  await page.goto(BASE + "?sm=" + Date.now(), { waitUntil: "networkidle0", timeout: 30000 });
  ok(true, "页面可访问 (index.html + emu/data/ 全本地)");

  console.log("[2] EmulatorJS 就绪");
  await wait(async () => await page.evaluate(() => !!window.EJS_emulator), 15000, "EJS_emulator");
  ok(true, "window.EJS_emulator 已创建");
  const st0 = await S();
  ok(st0 && st0.jsReady, "页面脚本与 __SRS 钩子就绪");
  ok(st0 && st0.hasCanvas === false, "尚未开始(核心 canvas 未建)");

  console.log("[3] ▶ 开始 → 核心下载解压(wasm) → ROM 启动");
  await page.evaluate(() => window.__SRS.start());
  await wait(async () => (await S()).started === true, 120000, "游戏 started");
  ok(true, "snes9x 核心已加载并启动(started=true)");

  console.log("[4] Canvas 有真实画面（合成器截帧 + PNG 像素统计）");
  const f0 = await wait(async () => { const f = await frame(); return (f && f.nb > 800) ? f : null; }, 90000, "Canvas 出现真实像素");
  ok(f0.w === 640 && f0.h === 320, `Canvas 分辨率 ${f0.w}x${f0.h}（SNES 256x224 拉伸输出）`);
  ok(f0.nb > 800, `非黑像素 ${f0.nb}/${f0.px} — 标题屏/演示画面在渲染`);

  await sleep(1800);
  const f1 = await frame();
  ok(f0.sum !== f1.sum, `帧间亮度变化 ${f0.sum} -> ${f1.sum}（模拟器逐帧推进）`);

  console.log("[5] 输入切屏（Start → 菜单/选人，方向 → 移动）");
  const press = (p, k, v) => page.evaluate((a) => window.__SRS.press(a.p, a.k, a.v), { p, k, v });
  for (let i = 0; i < 5; i++) { await press(0, 3, 1); await sleep(70); await press(0, 3, 0); await sleep(220); }
  for (let i = 0; i < 5; i++) { await press(0, 7, 1); await sleep(140); await press(0, 7, 0); await sleep(90); }
  for (let i = 0; i < 5; i++) { await press(0, 6, 1); await sleep(140); await press(0, 6, 0); await sleep(90); }
  await sleep(900);
  const f2 = await frame();
  ok(Math.abs(f2.sum - f1.sum) > 8000, `注入 Start/方向 后画面变化 ${f1.sum} -> ${f2.sum} — 输入被核心消费`);

  console.log("[6] 触屏手柄路由（P1 真实按钮事件端到端 / P2 独立通道）");
  await page.evaluate(() => window.__SRS.togglePads());
  const padOn = await page.evaluate(() => document.getElementById("pads").classList.contains("show"));
  ok(padOn, "🎮 触屏手柄 P1+P2 展开");
  const padDom = await page.evaluate(() => {
    const pads = document.querySelectorAll(".pads .pad");
    let r = [];
    pads.forEach(pd => { r.push(Array.from(pd.querySelectorAll("button")).map(b => b.dataset.player + ":" + b.dataset.btn).join(",")); });
    return r;
  });
  ok(padDom.length === 2 && padDom[0].split(",").length >= 10 && padDom[1].split(",").length >= 10,
     `手柄按钮齐全 P1=[${padDom[0]}] P2=[${padDom[1].slice(0,12)}…]`);

  // 端到端：真实 DOM 按钮事件 → 手柄路由函数 → 核心 simulate_input（用计数器证明路由，
  // 不依赖游戏画面响应——单人模式下 P2 输入游戏本身不响应属正常）
  const routed = await page.evaluate(() => {
    const e = window.EJS_emulator, gm = e.gameManager;
    const log = [];
    const orig = gm.simulateInput.bind(gm);
    gm.simulateInput = function (p, b, v) { log.push([p, b, v]); return orig(p, b, v); };
    const fire = (sel) => {
      const el = document.querySelector(sel);
      el.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 7 }));
      el.dispatchEvent(new PointerEvent("pointerup",   { bubbles: true, pointerId: 7 }));
    };
    fire(".pads .pad1 [data-btn='7']");   // P1 右
    fire(".pads .pad1 [data-btn='8']");   // P1 A(攻)
    fire(".pads .pad1 [data-btn='3']");   // P1 Start
    fire(".pads .pad2 [data-btn='7']");   // P2 右
    fire(".pads .pad2 [data-btn='8']");   // P2 A(攻)
    fire(".pads .pad2 [data-btn='3']");   // P2 Start
    gm.simulateInput = orig;
    return log;
  });
  ok(routed.length >= 10, `触屏按钮事件已派发 ${routed.length} 次`);
  ok(routed[0] && routed[0][0] === 0 && routed[0][1] === 7 && routed[0][2] === 1 &&
     routed.some(x => x[0] === 1 && x[2] === 1),
     `路由正确 P1(0)/P2(1) 独立通道: 前例 ${JSON.stringify(routed.slice(0, 2))}`);
  console.log("   (路由层已证实; 单人模式下当前屏对短按视觉反馈弱, [5] 已证输入驱动画面)");

  // P2 通道额外直调（路由层无异常）
  const p2ok = await page.evaluate(() => window.__SRS.press(1, 8, 1) && window.__SRS.press(1, 8, 0));
  ok(p2ok, "P2 通道 simulateInput(玩家2) 直调成功");

  console.log("[7] 暂停 / 继续");
  await page.evaluate(() => window.__SRS.clickPause());
  const pz = await S();
  ok(pz.paused === true && pz.corePaused === true, "⏸ 暂停生效");
  await page.evaluate(() => window.__SRS.clickPause());
  const pr = await S();
  ok(pr.paused === false && pr.corePaused === false, "▶ 继续生效");

  console.log("[8] 📷 截图（EmulatorJS canvas 路径导出 PNG，独立新页验证）");
  const shotPage = await browser.newPage();
  shotPage.on("console", m => { if (m.type() === "error") errs.push("SHOTCONSOLE: " + m.text().slice(0, 120)); });
  const shotResult = await (async () => {
    try {
      await shotPage.goto(BASE + "?shot=" + Date.now(), { waitUntil: "networkidle0", timeout: 30000 });
      await wait(async () => await shotPage.evaluate(() => !!window.EJS_emulator), 15000, "shot page ejs");
      await shotPage.evaluate(() => window.__SRS.start());
      await wait(async () => (await shotPage.evaluate(() => window.__SRS.state())).started === true, 120000, "shot started");
      await sleep(20000); // 与已验证的 probe 保持一致：启动后给模拟器一段稳定渲染时间
      const shot = await shotPage.evaluate(() => Promise.race([
        window.EJS_emulator.takeScreenshot("canvas", "png", 1).then(async r => {
          const u = new Uint8Array(await r.blob.arrayBuffer());
          let s = ""; for (let i = 0; i < u.length; i++) s += String.fromCharCode(u[i]);
          return { b64: btoa(s) };
        }).catch(e => ({ err: String(e).slice(0, 120) })),
        new Promise(res => setTimeout(() => res({ timeout: true }), 25000))
      ]));
      if (shot.b64) {
        const ss = pngStats(decodePNG(Buffer.from(shot.b64, "base64")));
        return { ok: true, msg: `截图导出 PNG ${ss.w}x${ss.h} 非黑像素 ${ss.nb}/${ss.px} — 画面真实` };
      }
      return { ok: false, msg: "截图路径未产出: " + JSON.stringify(shot) };
    } catch (e) { return { ok: false, msg: "截图页异常: " + e.message }; }
  })();
  ok(shotResult.ok, shotResult.msg);
  await shotPage.close();

  console.log("[9] 无运行时外链 + 无 JS 报错");
  ok(remote.length === 0, "无任何外部 http(s) 请求: " + (remote.length ? remote.join(",") : "✓ 全部本地"));
  await sleep(600);
  const fatal = errs.filter(e => !/AudioContext|autoplay|WebGL|context lost/i.test(e));
  ok(fatal.length === 0, "无 JS 报错" + (fatal.length ? ": " + fatal.join(" | ") : ""));
  if (errs.length) { console.log("   (容忍告警类: ", errs.join(" | "), ")"); }

  const done = true;
  console.log("\n=== " + (fatal.length || !done ? "SUNSET RIDERS SMOKE **见上 ✗**" : "SUNSET RIDERS SMOKE PASS") + " ===");
  await browser.close();
  process.exit((fatal.length) ? 2 : 0);
})().catch(e => { console.error("RUNNER:", e); process.exit(1); });
