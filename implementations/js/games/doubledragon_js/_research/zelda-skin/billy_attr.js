"use strict";
/* zelda-skin P-Z2：OAM 枚 → 实体槽的**写入现场归属**量具（只读，零仓库写入）。
 *
 * 坑（入库 idiom/sprites.js:47 mirror_sort_oam_y $D0B7）：每帧 32 轮×4 对交换把 OAM 页
 *   轮转 128B ⇒ 同一枚角色的 OAM 条目序号逐帧漂移 ⇒ 任何「按 OAM 顺序/序号归属」必错。
 * 本工具的归属口径 C-ATTR（本批实测，attrtrace 模式可复算）：
 *   idiom/entities.js:33 object_delta_from_record（entryPhys $EA7B）是 stage_sprite_records
 *   每枚记录必经的视口换算；实测其**入口处 $1A＝该枚所属实体槽号**（play1 f3991：
 *   前 10 次调用 $1A=$0、随后 6 次 $1A=$2，与 $3C/$77/$92/$43,x 槽表逐值自洽），
 *   且它把 Y/X 坐标直接写进影子 $0200 区的第 ($04A7>>2) 条目 ⇒ 每枚条目当场盖上槽号。
 *   ⇒ 归属＝逐枚盖章（条目号→槽号），不依赖「成组」启发式：一帧可切出 16 个装载段、
 *     且 $1A 会在个别帧跨段出现，成组口径会出现「一组多槽」；逐枚口径下这类现象只计入冲突读数。
 *   （勘正 idiom 头注「输入: X=对象槽」：入口处 X＝影子字节游标 $04A7，槽号在 $1A。）
 * 其余口径（入库）：idiom/sprites.js:25 stage_sprite_records($EA4D，$1C 计数/$04A7 游标)、
 *   idiom/sprites.js:9 hide_all_sprites($D83E，Y 写 $F0)、idiom/ppu.js:120 oam_dma_trigger_fe62。
 *
 * 模式（--mode=）：
 *   order     帧内管线时序打印（DMA/hide/sort/stage/delta 的先后＝定标快照取值点）
 *   attrtrace 逐帧打印每次 $EA7B 调用现场（定标 $1A 语义）
 *   check     口径自检：盖章源核对（入口游标 vs 实改条目）／多槽冲突／未盖章可见枚／几何跨度分位（定标 teeth 阈值）
 *   ablate    因果反证：把槽 ASLOT 的屏号 $80,x 在视口换算那一次调用内挪出视口，看归给该槽的枚集合是否整体消失
 *   seq       逐帧输出该槽枚清单（tile/attr→调色板/翻转/Y,X/CHR 半区/文件偏移）＋预算统计＋4× PNG
 *   tl        时间线（一装载帧一行：枚数/bbox/px,py/$43/$6C/tile 集合/调色板/每枚翻转前景），喂给 phase_report.js
 *   teeth     判据反证：none/M1/M1b/M2/M3/M4/M5/M6/M7 九种错归，见 modeTeeth 注释
 * 例：
 *   node billy_attr.js --mode=attrtrace --tape=../../workshop/tapes/tape_play1.json --lo=3990 --hi=3998
 *   node billy_attr.js --mode=seq --slots=0 --tape=../../workshop/tapes/tape_play_l4.json --lo=7080 --hi=7200 --png=/tmp/s.png
 */
const fs = require("fs"), path = require("path"), zlib = require("zlib"), crypto = require("crypto");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const has = k => process.argv.some(a => a === "--" + k || a.startsWith("--" + k + "="));
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
const NS = 7, P_STAGE = 0x1ea4d, P_DELTA = 0x1ea7b, P_HIDE = 0x1d83e, P_SORT = 0x1d0b7, P_DMA = 0x1fe62;
const tapePath = path.resolve(__dirname, arg("tape", path.join(RD, "tapes/tape_play1.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], t2 = doc.frames2 || null;
const pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const LO = +arg("lo", "3990"), HI = +arg("hi", "4010"), SLOT = +arg("slot", "0");
const MODE = arg("mode", "attrtrace");
const ROMPATH = arg("rom", "") ? path.resolve(__dirname, arg("rom")) : "";
const DMAOUT = arg("dmaout", "") ? path.resolve(__dirname, arg("dmaout")) : null;
const h12 = (b) => crypto.createHash("sha256").update(b).digest("hex").slice(0, 16);
let CHROFF = 0;

function boot() {
  const S = { ROM: null, m: null, ram: null, cpu: null, rec: false, abMode: arg("abmode", "screen"), abHits: 0, abAll: new Set([0, 1, 2, 3, 4, 5, 6]), runs: [], calls: [], sorts: 0, hides: 0, preHide: null, events: [], preSort: null, atDma: null, atEnd: null, ab: undefined, abSave: 0, abDirty: false, n: 0 };
  S.ROM = ROMIMG.readRom(ROMPATH ? ["--rom", ROMPATH] : []);   // P-Z3：--rom= 可指向派生 ROM（V3 双机器对拍）
  const off = 16 + ((S.ROM[6] & 4) ? 16 : 0);
  CHROFF = off + S.ROM[4] * 16384;
  S.m = new Machine(S.ROM);
  S.m.enableCompiled(require(path.join(RD, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(RD, "game/gen/dd2.codeconst.gen.js"),
    ranges: path.join(RD, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(RD, "..", "idiom", "index.js"))
  });
  S.ram = S.m.bus.mem; S.cpu = S.m.cpu;
  const hook = (ph, fn) => { const orig = S.cpu.compiled[ph]; if (!orig) throw new Error("无编译入口 " + ph.toString(16)); S.cpu.compiled[ph] = (c) => (S.rec ? fn(c, orig) : orig(c)); };
  /* 消隐探针：装载段内把该槽**屏号** $80,x 挪出视口（+4 屏），hide/sort 前复原。
     口径来源＝入库探针 idiom 用法 workshop/tools/shot_knockdown.js:48「把某槽的屏号 $80,x 挪走，
     看画面上少掉哪个影像」；本批实测证 $77,x（像元）单独 +$60 不改写视口判定（见 notes-pZ2 §3.4），
     高字节 $80,x 才承重。 */
  S.abAddr = () => (S.abMode === "pos" ? 0x77 + S.ab : 0x80 + S.ab);
  S.abDelta = () => (S.abMode === "pos" ? 0x60 : 4);
  S.abEnter = () => { if (S.ab === undefined || S.abDirty) return; const a = S.abAddr(); S.abSave = S.ram[a]; S.ram[a] = (S.ram[a] + S.abDelta()) & 0xff; S.abDirty = true; };
  S.abExit = () => { if (!S.abDirty) return; S.ram[S.abAddr()] = S.abSave; S.abDirty = false; };
  hook(P_STAGE, (c, orig) => {
    const cur = S.ram[0x04a7], n = S.ram[0x1c];
    const pd = S.ram[0x2d] | (S.ram[0x2e] << 8), ob = S.ram[0x0b];
    S.abEnter();
    orig(c);
    S.abExit();
    S.runs.push({ cur, n, curA: S.ram[0x04a7], nA: S.ram[0x1c], pd, ob });
  });
  hook(P_DELTA, (c, orig) => {
    const cur = S.ram[0x04a7], n = S.ram[0x1c], oc = c.status & 1, slot = S.ram[0x1a];
    /* abmode=dh：只在视口换算这一次调用内把该槽屏号挪出视口（调用后立刻复原）
       ⇒ 不依赖「装载段内 $80,x 不会被游戏重算」这个假设，且对游戏状态零残留 */
    let abk = -1, abv = 0;
    if (S.abMode === "dh" && S.ab !== undefined && slot === S.ab) { abk = 0x80 + slot; abv = S.ram[abk]; S.ram[abk] = (abv + 4) & 0xff; S.abHits++; }
    else if (S.abMode === "dhc" && S.ab !== undefined && slot !== S.ab && S.abAll.has(slot)) { abk = 0x80 + slot; abv = S.ram[abk]; S.ram[abk] = (abv + 4) & 0xff; S.abHits++; }
    const dbg = { x: c.x, y: c.y, z19: S.ram[0x19], z13: S.ram[0x13], z0c: S.ram[0x0c], z0b: S.ram[0x0b], z1b: S.ram[0x1b] };
    const before = S.ram.slice(0x200, 0x300);
    orig(c);
    if (abk >= 0) S.ram[abk] = abv;
    const after = S.ram.slice(0x200, 0x300);
    const chg = [];
    for (let k = 0; k < 256; k++) if (before[k] !== after[k]) chg.push({ k, b: before[k], a: after[k] });
    S.calls.push({ slot, cur, n, oc, c: c.status & 1, chg, dbg });
  });
  hook(P_HIDE, (c, orig) => { S.hides++; S.preHide = S.ram.slice(0x200, 0x300); S.events.push(["hide", visN(S.preHide), S.calls.length]); S.abExit(); orig(c); S.events.push(["hide+", visN(S.ram.slice(0x200, 0x300)), 0]); });
  hook(P_SORT, (c, orig) => { S.sorts++; S.preSort = S.ram.slice(0x200, 0x300); S.events.push(["sort", visN(S.preSort), S.calls.length]); S.abExit(); orig(c); S.events.push(["sort+", visN(S.ram.slice(0x200, 0x300)), 0]); });
  hook(P_DMA, (c, orig) => { S.atDma = S.ram.slice(0x200, 0x300); S.events.push(["dma", visN(S.atDma), S.calls.length]); orig(c); });
  S.step = (bits1, bits2) => {
    S.runs.length = 0; S.calls.length = 0; S.sorts = 0; S.hides = 0; S.preHide = null; S.abHits = 0;
    S.events.length = 0; S.preSort = null; S.atDma = null;
    S.m.setButtons(1, bits1 | 0); if (bits2 !== undefined) S.m.setButtons(2, bits2 | 0);
    S.m.frame(); S.abExit(); S.atEnd = S.ram.slice(0x200, 0x300);
    if (DMAOUT) { fs.appendFileSync(DMAOUT, `${S.n++} end=${h12(S.atEnd)} dma=${S.atDma ? h12(S.atDma) : "none"}\n`); }  // 标签＝真实帧号（S.n 从 0 计＝f）   // P-Z3：整页 OAM 摘要（全槽，不只 slot0）
  };
  return S;
}
const occ = (S, s) => (S.ram[0x3c + s] & 0x80) !== 0;
const scr = (S, s) => S.ram[0x80 + s], pxX = (S, s) => S.ram[0x77 + s], yPix = (S, s) => S.ram[0x92 + s],
      rt = (S, s) => S.ram[0x43 + s], stc = (S, s) => S.ram[0x6c + s];
function slotLine(S) {
  return [0, 1, 2, 3, 4, 5, 6].map(s => occ(S, s) ? `${s}[scr$${scr(S, s).toString(16)} X$${pxX(S, s).toString(16)} Y$${yPix(S, s).toString(16)} $43$${rt(S, s).toString(16)}]` : `${s}·`).join(" ");
}
const fpSig = S => [0, 1, 2, 3, 4, 5, 6].map(s => `${S.ram[0x3c + s].toString(16)}:${S.ram[0x80 + s].toString(16)}:${S.ram[0x77 + s].toString(16)}:${S.ram[0x92 + s].toString(16)}:${S.ram[0x43 + s].toString(16)}`).join("|");
const snapEntries = snap => {
  const e = [];
  for (let i = 0; i < 64; i++) {
    const Y = snap[4 * i], tile = snap[4 * i + 1], attr = snap[4 * i + 2], X = snap[4 * i + 3];
    if (Y >= 0xF0) continue;
    e.push({ i, Y, tile, attr, X, pal: attr & 3, H: !!(attr & 0x40), V: !!(attr & 0x80), pr: !!(attr & 0x20) });
  }
  return e;
};
const visN = snap => { let n = 0; for (let i = 0; i < 64; i++) if (snap[4 * i] < 0xF0) n++; return n; };
const fieldOf = k => ["Y", "tile", "attr", "X"][k & 3];
/* 一帧的装载事实。
 * 归属口径 C-ATTR（逐枚盖章版，本批实测）：每次 $EA7B object_delta_from_record 调用
 *   入口处「游标 $04A7>>2 ＝本枚的 OAM 条目号」＋「零页 $1A ＝本枚所属实体槽号」
 *   ⇒ 每枚条目当场盖上槽号，与 OAM 顺序/镜排轮转完全无关。
 *   取入口游标而非「实改字节」：同值重写（站立不动时坐标不变）不产生 diff，
 *   但盖章仍成立；两者的一致性由 cMatch/cMiss 现算核对（check 模式报数）。
 * groups（$1C 计数循环切段）只留作诊断：组数 != 屏上槽数（一帧最多 16 组）。 */
function frameFacts(S) {
  const g = []; let cur = null, prevN = 0;
  for (const r of S.runs) {
    const cont = cur && r.n < prevN && r.cur === cur.lastCur - 4;
    if (!cont) { cur = { n0: r.n, pd: r.pd, ob: r.ob, idx: [], lastCur: r.cur }; g.push(cur); }
    cur.idx.push(r.cur >> 2); cur.lastCur = r.cur; cur.pd = r.pd; prevN = r.n;
  }
  for (const gg of g) gg.dup = gg.idx.length !== new Set(gg.idx).size;
  const stamps = new Map(); const conflicts = []; let cMatch = 0, cMiss = 0;
  for (const cl of S.calls) {
    if (cl.slot >= NS) continue;
    const e = cl.cur >> 2;
    if (cl.chg.length) {
      const set = new Set(cl.chg.map(z => z.k >> 2));
      if (set.size === 1 && set.has(e)) cMatch++; else cMiss++;
    }
    if (stamps.has(e) && stamps.get(e) !== cl.slot) conflicts.push({ e, from: stamps.get(e), to: cl.slot });
    stamps.set(e, cl.slot);
  }
  /* 快照取帧末（S.atEnd），不取 preHide：order 模式实测帧内次序＝
     装载帧 [DMA(用上一批内容) -> hide 清空全页 -> stage/delta 写新一批 -> 帧末]
     非装载帧 [DMA -> mirror_sort 轮转条目号 -> 帧末]
     ⇒ 本帧盖章的条目号只在「本帧帧末」与「下一帧 DMA」时有效，hide 之前的影子是上一批内容。*/
  const snap = S.atEnd || S.preHide || S.ram.slice(0x200, 0x300);
  const es = snapEntries(snap);
  return { gs: g, stamps, conflicts, cMatch, cMiss, snap, es,
    unstamped: es.filter(x => !stamps.has(x.i)),
    stampedHidden: [...stamps.keys()].filter(i => !es.some(x => x.i === i)),
    staged: S.runs.length > 0 };
}
/* 该帧归给某槽的枚集合＝stamp 等于该槽的可见枚（逐枚直取，无成组启发式） */
function entriesForSlot(F, S, slot) {
  const ge = F.es.filter(e => F.stamps.get(e.i) === slot);
  return { ge, idx: ge.map(e => e.i), conf: F.conflicts.filter(c => c.from === slot || c.to === slot).length,
    nStamps: [...F.stamps.values()].filter(v => v === slot).length };
}
const LOG = [];
const P = s => { LOG.push(s); if (!has("quiet")) console.log(s); };
const FLUSH = () => { if (has("out")) fs.writeFileSync(arg("out"), LOG.join("\n") + "\n"); };
function replay(cb, opts = {}) {
  let S = boot();
  if (opts.abMode) S.abMode = opts.abMode;
  if (opts.ablateSlot !== undefined) S.ab = opts.ablateSlot;
  for (let f = 0; f <= HI; f++) {
    if (resets.has(f)) { S = boot(); S.n = f; if (opts.abMode) S.abMode = opts.abMode; if (opts.ablateSlot !== undefined) S.ab = opts.ablateSlot; }   // dmaout 帧号续接（重 boot 不归零）
    S.rec = f >= LO;
    S.step(tframes[f], t2 ? (t2[f] | 0) : undefined);
    if (pokes.has(f)) for (const [a, v] of pokes.get(f)) S.ram[a] = v;
    if (f < LO) continue;
    cb(S, f);
  }
  return S;
}
/* ============ attrtrace ============ */
function modeTrace() {
  replay((S, f) => {
    const F = frameFacts(S);
    if (!F.staged && !S.calls.length) return;
    { const byS = new Map(); for (const [e, sl] of F.stamps) byS.set(sl, (byS.get(sl) || 0) + 1);
      P(`\n=== f${f} 装=${F.staged ? 1 : 0} 章按槽[${[...byS.entries()].sort((a, b) => a[0] - b[0]).map(([sl, n]) => sl + ":" + n).join(" ")}] 装载段=${F.gs.length} 帧末可见=${F.es.length} | ${slotLine(S)}`); }
    S.calls.forEach((cl, k) => {
      const rd = v => "$" + v.toString(16);
      const sl = cl.slot < NS ? `槽$1A=${cl.slot}: $3C=${rd(S.ram[0x3c + cl.slot])} $80=${rd(S.ram[0x80 + cl.slot])} $77=${rd(S.ram[0x77 + cl.slot])} $92=${rd(S.ram[0x92 + cl.slot])} $43=${rd(S.ram[0x43 + cl.slot])}` : `$1A=${cl.slot}(越界)`;
      P(`  #${k} 游标$04A7=${cl.cur}(条目${cl.cur >> 2}) $1C=${cl.n} C进=${cl.oc} C出=${cl.c} 影子改=${cl.chg.map(z => `${fieldOf(z.k)}[${z.k}]$${z.b.toString(16)}->$${z.a.toString(16)}`).join(" ") || "-"}`);
      P(`      X=${cl.dbg.x} Y=${cl.dbg.y} $19=${rd(cl.dbg.z19)} $13=${rd(cl.dbg.z13)} $0C=${rd(cl.dbg.z0c)} $0B=${rd(cl.dbg.z0b)} $1B=${rd(cl.dbg.z1b)}  -> ${sl}`);
    });
  });
  FLUSH();
}
/* ============ check：口径自检（盖章源正确性 + 几何标定） ============ */
function modeCheck() {
  const asSlots = arg("slots", "0,1,2,3,4,5,6").split(",").map(Number);
  const st = { frames: 0, calls: 0, slotCalls: 0, oob: new Map(), cMatch: 0, cMiss: 0,
    confFrames: 0, confTotal: 0, confEx: [], unstampedFrames: 0, unstampedTotal: 0, unstampedEx: [],
    hiddenStamps: 0, hiddenFrames: 0, cnt: new Map(), spans: [], maxPerSlot: new Map(), minPerSlot: new Map(),
    halfMix: [], drift: new Map(), lastIdx: new Map(), groupCountHist: new Map() };
  replay((S, f) => {
    const F = frameFacts(S);
    if (!F.staged) return;
    st.frames++; st.calls += S.calls.length;
    for (const cl of S.calls) { if (cl.slot < NS) st.slotCalls++; else st.oob.set(cl.slot, (st.oob.get(cl.slot) || 0) + 1); }
    st.cMatch += F.cMatch; st.cMiss += F.cMiss;
    if (F.conflicts.length) { st.confFrames++; st.confTotal += F.conflicts.length; if (st.confEx.length < 4) st.confEx.push(`f${f} ${F.conflicts.map(c => `条目${c.e} 槽${c.from}->槽${c.to}`).join(" ")}`); }
    if (F.unstamped.length) { st.unstampedFrames++; st.unstampedTotal += F.unstamped.length; if (st.unstampedEx.length < 4) st.unstampedEx.push(`f${f} ${F.unstamped.map(e => `${e.i}(t$${e.tile.toString(16)},Y${e.Y},X${e.X})`).join(" ")}`); }
    if (F.stampedHidden.length) { st.hiddenFrames++; st.hiddenFrames === 1 && (st.hiddenEx = `f${f} ${F.stampedHidden.join(",")}`); st.hiddenStamps += F.stampedHidden.length; }
    const ng = F.gs.length; st.groupCountHist.set(ng, (st.groupCountHist.get(ng) || 0) + 1);
    for (const s of asSlots) {
      const r = entriesForSlot(F, S, s);
      if (!r.ge.length) continue;
      const xr = r.ge.map(e => e.X), yr = r.ge.map(e => e.Y);
      const dxs = r.ge.map(e => ((e.X - pxX(S, s) + 128) & 255) - 128), dys = r.ge.map(e => e.Y - yPix(S, s));
      const sx = Math.max(...xr) + 7 - Math.min(...xr), sy = Math.max(...yr) + 7 - (Math.min(...yr) - 1);
      st.spans.push({ f, s, n: r.ge.length, sx, sy, dxAbs: Math.max(...dxs.map(Math.abs)), dyAbs: Math.max(...dys.map(Math.abs)), dyMin: Math.min(...dys) });
      st.maxPerSlot.set(s, Math.max(st.maxPerSlot.get(s) || 0, r.ge.length));
      st.minPerSlot.set(s, Math.min(st.minPerSlot.get(s) || 99, r.ge.length));
      const key = `${s}|${r.ge.length}`; st.cnt.set(key, (st.cnt.get(key) || 0) + 1);
      const hi = r.ge.filter(e => e.tile >= 0x80).length;
      if (hi && st.halfMix.length < 6) st.halfMix.push(`f${f} 槽${s} >=$80 共 ${hi}/${r.ge.length}`);
      const idx = r.idx.slice().sort((a, b) => a - b).join(",");
      if (st.lastIdx.has(s)) st.drift.set(s, (st.drift.get(s) || 0) + (st.lastIdx.get(s) === idx ? 0 : 1));
      st.lastIdx.set(s, idx);
    }
  });
  const q = (a, p) => { const v = a.slice().sort((x, y) => x - y); return v.length ? v[Math.min(v.length - 1, Math.round(p * (v.length - 1)))] : "-"; };
  P(`# 装载帧=${st.frames} 视口换算调用=${st.calls}  $1A<7 的调用=${st.slotCalls}/${st.calls} 越界=` + (st.oob.size ? [...st.oob.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6).map(([k, v]) => `${k}=${v}`).join(" ") : "无"));
  P(`# 盖章源核对（入口游标条目 vs 该调用实改条目）：一致=${st.cMatch} 不一致=${st.cMiss}${st.cMiss ? " ★需查" : "（入口游标即本枚条目，盖章源成立）"}`);
  P(`# 同帧同枚多槽冲突：帧=${st.confFrames} 次数=${st.confTotal} ${st.confEx.join(" ; ")}`);
  P(`# 可见但未盖章的枚：帧=${st.unstampedFrames} 枚次=${st.unstampedTotal} ${st.unstampedEx.join(" ; ")}`);
  P(`# 盖了章但隐藏帧末不可见（＝本场装载后被 hide 的枚，正常应占多数）：帧=${st.hiddenFrames} 枚次=${st.hiddenStamps} 样本=${st.hiddenEx || "-"}`);
  P(`# 每帧成组段数直方（仅诊断，组数!=槽数）=` + [...st.groupCountHist.entries()].sort((a, b) => a[0] - b[0]).map(([k, v]) => `${k}:${v}`).join(" "));
  for (const s of asSlots) {
    const sp = st.spans.filter(z => z.s === s); if (!sp.length) continue;
    P(`# 槽${s} 每装载帧枚数 min=${st.minPerSlot.get(s)} max=${st.maxPerSlot.get(s)} 众数=${[...st.cnt.entries()].filter(([k]) => k.startsWith(s + "|")).sort((a, b) => b[1] - a[1])[0]?.[0].split("|")[1]}` +
      `；|dX| p50/p95/max=${q(sp.map(z => z.dxAbs), .5)}/${q(sp.map(z => z.dxAbs), .95)}/${Math.max(...sp.map(z => z.dxAbs))}` +
      ` |dY| p50/p95/max=${q(sp.map(z => z.dyAbs), .5)}/${q(sp.map(z => z.dyAbs), .95)}/${Math.max(...sp.map(z => z.dyAbs))}` +
      `；相邻装载帧条目集合改变次数=${st.drift.get(s) || 0}/${st.frames}（＝OAM 页轮转漂移读数）`);
  }
  P(`# bbox p50/p95/max W = ${q(st.spans.map(z => z.sx), .5)}/${q(st.spans.map(z => z.sx), .95)}/${Math.max(...st.spans.map(z => z.sx))}` +
    ` ; H = ${q(st.spans.map(z => z.sy), .5)}/${q(st.spans.map(z => z.sy), .95)}/${Math.max(...st.spans.map(z => z.sy))}`);
  P(`# 归给某槽却出现 >=$80 切换半图块的样本=${st.halfMix.length ? st.halfMix.join(" ; ") : "无"}`);
  FLUSH();
}
/* ============ ablate（因果反证，逐枚 stamp 口径） ============ */
function modeAblate() {
  const AS = +arg("aslot", String(SLOT));
  const MODEAB = arg("abmode", "dh");
  const SLOTS = [0, 1, 2, 3, 4, 5, 6];
  let hits = 0;
  const ms = ge => ge.map(e => `${e.tile.toString(16)},${e.X},${e.Y},${(e.attr & 0xc3).toString(16)}`).sort().join(" ");
  const pass = ab => {
    const R = [];
    replay((S, f) => {
      const F = frameFacts(S); hits += S.abHits;
      if (!F.staged) { R.push(null); return; }
      const per = new Map();
      for (const s of SLOTS) { const ge = F.es.filter(e => F.stamps.get(e.i) === s); if (ge.length) per.set(s, ms(ge)); }
      R.push({ f, sig: fpSig(S), per, conf: F.conflicts.length });
    }, { ablateSlot: ab ? AS : undefined, abMode: MODEAB });
    return R;
  };
  const A = pass(false); const hA = hits; hits = 0;
  const B = pass(true); const hB = hits;
  let both = 0, diverge = 0, gone = 0, same = 0, changed = 0, appeared = 0, neither = 0, otherChanged = 0, confA = 0, confB = 0;
  const samples = [];
  for (let k = 0; k < A.length; k++) {
    const a = A[k], b = B[k]; if (!a || !b) continue;
    confA += a.conf; confB += b.conf;
    if (a.sig !== b.sig) { diverge++; if (samples.length < 3) samples.push(`f${a.f} 槽表指纹 A!=B（突变有跨帧副作用）`); continue; }
    both++;
    for (const s of SLOTS) {
      if (s === AS) continue;
      if ((a.per.get(s) || "") !== (b.per.get(s) || "")) { otherChanged++; if (samples.length < 8) samples.push(`f${a.f} 槽${s} 枚多重集 A!=B（消隐不干净）A=[${a.per.get(s) || ""}] B=[${b.per.get(s) || ""}]`); }
    }
    const ta = a.per.get(AS), tb = b.per.get(AS);
    if (ta === undefined && tb === undefined) { neither++; continue; }
    if (ta !== undefined && tb === undefined) { gone++; continue; }
    if (ta === undefined && tb !== undefined) { appeared++; if (samples.length < 10) samples.push(`f${a.f} ★槽${AS} 突变后反而出现 A=[] B=[${tb}]`); continue; }
    if (ta === tb) { same++; if (samples.length < 12) samples.push(`f${a.f} 槽${AS} 枚集合原样存在（消隐未触及 ${ta.split(" ").length} 枚）`); }
    else { changed++; if (samples.length < 12) samples.push(`f${a.f} 槽${AS} 枚集合改变 A=[${ta}] B=[${tb}]`); }
  }
  P(`# 消隐因果反证：槽 ${AS}，模式=${MODEAB}（dh＝只在 $EA7B 视口换算那一次调用内把屏号 $80,${AS} +4，调用后立刻复原）`);
  P(`# 生效次数 A 遍=${hA} B 遍=${hB} ；两遍都可比（槽表指纹一致）的装载帧=${both} ；★槽表指纹发散帧=${diverge}（＝该突变有跨帧副作用，这些帧不参与闭合率）`);
  P(`# A 遍多槽盖章冲突=${confA} B 遍=${confB}（B 遍冲突是预期：记录被 C=0 退避后同一条目由别的槽重写）；两遍该槽都无枚的帧=${neither}；其它六槽枚多重集改变=${otherChanged}`)
  P(`# 目标槽（逐枚 stamp 集合）：整体消失=${gone} 集合改变=${changed} 原样存在=${same} 突变后反出现=${appeared}`);
  P(`# 因果闭合率（目标槽整体消失 / 可比帧）=${gone}/${Math.max(1, both - neither)}（勘正：both 已剔除发散帧，旧式 both-diverge 是重复扣减）`);
  if (samples.length) P("# 样本: " + samples.slice(0, 12).join(" ; "));
  FLUSH();
}
/* ============ seq ============ */
function modeSeq() {
  const LIST = !has("nolist");   // --nolist：只出预算统计，不逐帧列表（全段跑批用，免得日志爆量）
  const asSlots = arg("slots", String(SLOT)).split(",").map(Number);
  const stat = new Map(); const sheet = []; let frames = 0, miss = new Map();
  replay((S, f) => {
    const F = frameFacts(S);
    if (!F.staged) return;
    frames++;
    if (LIST) { const byS = new Map(); for (const [e, sl] of F.stamps) byS.set(sl, (byS.get(sl) || 0) + 1);
      P(`\nf${f} 装载帧 章按槽=[${[...byS.entries()].sort((a, b) => a[0] - b[0]).map(([sl, n]) => sl + ":" + n).join(" ")}] 装载段=${F.gs.length} 帧末可见=${F.es.length}${F.conflicts.length ? " ★多槽冲突" + F.conflicts.length : ""} | ${slotLine(S)}`); }
    for (const s of asSlots) {
      const r = entriesForSlot(F, S, s);
      if (!stat.has(s)) stat.set(s, new Map());
      if (!stat.has(s + "#off")) stat.set(s + "#off", new Map());
      if (!stat.has(s + "#pf")) stat.set(s + "#pf", []);
      if (!r.ge.length) { miss.set(s, (miss.get(s) || 0) + 1); continue; }
      stat.get(s + "#pf").push(r.ge.length);
      const M = stat.get(s), O = stat.get(s + "#off");
      const xr = r.ge.map(e => e.X), yr = r.ge.map(e => e.Y);
      if (LIST) P(`  -> 槽${s} 枚数=${r.ge.length}（盖章 ${r.nStamps} 枚${r.conf ? " ★本帧该槽涉及多槽冲突 " + r.conf : ""}）bbox X ${Math.min(...xr)}..${Math.max(...xr) + 7} Y ${Math.min(...yr) - 1}..${Math.max(...yr) + 7} 调色板[${[...new Set(r.ge.map(e => e.pal))].join(",")}]`);
      for (const e of r.ge) {
        const c = chrFile(S, e.tile);
        if (LIST) P(`      OAM#${String(e.i).padStart(2)} tile=$${e.tile.toString(16).padStart(2, "0")} attr=$${e.attr.toString(16).padStart(2, "0")} pal${e.pal}${e.H ? " H" : ""}${e.V ? " V" : ""}${e.pr ? " pr" : ""} Y=${String(e.Y).padStart(3)} X=${String(e.X).padStart(3)} dX=${((e.X - pxX(S, s) + 128) & 255) - 128} ${c.half} CHR1K#${c.k} 文件偏移=0x${c.off.toString(16)}`);
        for (const key of [`${c.half}|$${e.tile.toString(16)}`, `pal${e.pal}`, `sig$${e.tile.toString(16)}.${(e.attr & 0xC3).toString(16)}`]) M.set(key, (M.get(key) || 0) + 1);
        O.set(c.off, 1);
      }
      if (has("png")) sheet.push({ f, ge: r.ge, S });
    }
  });
  P(`\n# 装载帧=${frames}（显示刷新率＝装载节拍，其余帧 OAM 是静态 RAM 不刷新）`);
  for (const s of asSlots) {
    if (!stat.has(s)) continue;
    const M = stat.get(s), O = stat.get(s + "#off"), PF = stat.get(s + "#pf");
    if (!PF.length) { P(`\n# 槽${s}: 本窗未观测到该槽的枚`); continue; }
    const H = [...M.keys()].filter(k => k.startsWith("R")), SIG = [...M.keys()].filter(k => k.startsWith("sig"));
    P(`\n# 槽${s} 皮肤预算（本窗装载帧）：不同 tile=${H.length}  不同 (tile,attr 的 H/V/pr 组合)=${SIG.length}  字节级 CHR 图块偏移=${O.size}`);
    for (const half of ["R0", "R1"]) {
      const t = H.filter(k => k.startsWith(half + "|")).map(k => k.split("|")[1]);
      P(`  ${half} 半（tile ${half === "R0" ? "<$80 常驻" : ">=$80 切换"}）=${t.length} 枚: ${t.sort((a, b) => parseInt(a.slice(1), 16) - parseInt(b.slice(1), 16)).join(" ")}`);
    }
    P(`  调色板槽用量=${" "}${[...M.keys()].filter(k => k.startsWith("pal")).sort().map(k => `${k}=${M.get(k)}`).join(" ")}`);
    P(`  单帧枚数 min=${Math.min(...PF)} max=${Math.max(...PF)} 均值=${(PF.reduce((a, b) => a + b, 0) / PF.length).toFixed(2)} ；该槽无枚的装载帧=${miss.get(s) || 0}`);
  }
  if (has("png") && sheet.length) {
    const SC = +arg("scale", "4"), COLS = +arg("cols", "8"), UW = 112, UH = 56;
    const rowsN = Math.ceil(sheet.length / COLS);
    const big = Buffer.alloc(UW * COLS * UH * rowsN * 3, 0x08);
    sheet.forEach((item, n) => {
      const cx = (n % COLS) * UW, cy = (n / COLS | 0) * UH;
      drawEntry(item, big, cx - Math.min(...item.ge.map(e => e.X)), cy - Math.min(...item.ge.map(e => e.Y)), UW * COLS, UH * rowsN, SC);
    });
    const file = arg("png", "/tmp/billy-out/sheet.png");
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, png(UW * COLS, UH * rowsN, big));
    P("# PNG -> " + file + ` (${COLS} 列 x ${rowsN} 行，每格一装载帧 ${SC}x，按该帧 bbox 平移)`);
  }
  FLUSH();
}
function chrFile(S, tile) {
  const A = 0x1000 + tile * 16, k = (A >> 10) & 7;
  return { k, half: tile < 0x80 ? "R0" : "R1", off: CHROFF + S.m.mmc3.chr[k] * 1024 + (A & 0x3FF) };
}
function drawEntry(item, out, ox, oy, W, H, SC) {
  const S = item.S, chrByte = a => S.ROM[CHROFF + S.m.mmc3.chr[(a >> 10) & 7] * 1024 + (a & 0x3FF)];
  for (const o of item.ge.slice().sort((a, b) => (b.attr & 0x20) - (a.attr & 0x20))) {
    const Aa = 0x1000 + o.tile * 16, palBase = 0x10 + (o.pal & 3) * 4;
    for (let r = 0; r < 8; r++) {
      const row = o.V ? 7 - r : r, loB = chrByte(Aa + row), hiB = chrByte(Aa + row + 8);
      for (let b = 0; b < 8; b++) {
        const bit = o.H ? b : 7 - b, ci = ((loB >> bit) & 1) | (((hiB >> bit) & 1) << 1);
        if (!ci) continue;
        const col = S.m.ppu.palColors[palBase + ci] & 0xffffff;
        for (let dy = 0; dy < SC; dy++) for (let dx = 0; dx < SC; dx++) {
          const X = ox + o.X + b, Y = oy + o.Y + r;
          if (X < 0 || Y < 0 || X >= W || Y >= H) continue;
          const q = (Y * W + X) * 3;
          out[q] = col & 255; out[q + 1] = (col >> 8) & 255; out[q + 2] = (col >> 16) & 255;
        }
      }
    }
  }
}

/* ============ tl：紧凑时间线（选窗用，观测级标注不建行为规则） ============ */
function modeTimeline() {
  const asSlots = arg("slots", String(SLOT)).split(",").map(Number);
  const yHist = new Map(); const rows = [];
  replay((S, f) => {
    const F = frameFacts(S);
    if (!F.staged) return;
    for (const s of asSlots) {
      const r = entriesForSlot(F, S, s);
      if (!r.ge.length) continue;
      const yr = r.ge.map(e => e.Y);
      yHist.set(Math.min(...yr), (yHist.get(Math.min(...yr)) || 0) + 1);
      const xr = r.ge.map(e => e.X);
      rows.push({ f, s, n: r.ge.length, y0: Math.min(...yr) - 1, x0: Math.min(...xr), w: Math.max(...xr) + 8 - Math.min(...xr),
        h: Math.max(...yr) + 8 - (Math.min(...yr) - 1), nS: r.nStamps, amb: r.conf,
        px: pxX(S, s), py: yPix(S, s), rt: rt(S, s), st: stc(S, s), bits: (tframes[f] | 0), scr: scr(S, s),
        tiles: r.ge.map(e => e.tile), ent: r.ge.map(e => e.tile.toString(16) + ':' + e.pal + (e.H ? 'H' : '') + (e.V ? 'V' : '') + (e.pr ? 'P' : '')), pals: [...new Set(r.ge.map(e => e.pal))].sort(), hi: r.ge.filter(e => e.tile >= 0x80).length,
        idx: [...r.idx].sort((a, b) => a - b) });
    }
  });
  const base = [...yHist.entries()].sort((a, b) => b[1] - a[1])[0];
  P(`# 装载帧行数=${rows.length}  槽${asSlots} 顶端 Y 众数=${base ? base[0] : "-"}(=${base ? base[1] : 0} 帧)＝站立基线候选（现算）`);
  P("# f 槽 枚 bbox(w x h) 顶Y 左X 屏X$77 屏Y$92 $43 $6C scr bits 章数 多槽冲突 >=$80枚 帧末OAM条目号 t[tile] a[调色板槽集合] e[每枚 tile:pal+H(水平翻)V(垂直翻)P(前景)]");
  for (const r of rows)
    P(`${String(r.f).padStart(5)} ${r.s} ${String(r.n).padStart(2)} ${String(r.w).padStart(3)}x${String(r.h).padStart(2)} Y${String(r.y0).padStart(3)} X${String(r.x0).padStart(3)} px=${String(r.px).padStart(3)} py=${String(r.py).padStart(3)} $43=${r.rt.toString(16).padStart(2, "0")} $6C=${r.st.toString(16).padStart(2, "0")} scr=${r.scr} bits=${r.bits.toString(16).padStart(2, "0")} 章=${r.nS}${r.amb ? "!" : ""} hi=${r.hi} [${r.idx.join(",")}] t[${r.tiles.map(x=>x.toString(16)).join(",")}] a[${r.pals.join(",")}] e[${r.ent.join(" ")}]`);
  FLUSH();
}
/* ============ order：帧内四例程 + DMA 的先后与影子快照对比（口径地基实测） ============ */
function modeOrder() {
  let prevDma = null, prevDmaIdx = null, sameContent = 0, sameIdx = 0, pairs = 0;
  replay((S, f) => {
    const setOf = snap => snapEntries(snap).map(e => e.i).join(",");
    const tilesOf = snap => snapEntries(snap).map(e => e.i + ":" + e.tile.toString(16)).join(" ");
    P(`\n=== f${f} 事件序=[${S.events.map(e => e[0] + "vis" + e[1]).join(" ")}] stage 调用=${S.runs.length} 换算调用=${S.calls.length}`);
    const stamped = [...frameFacts(S).stamps.keys()].sort((a, b) => a - b).join(",");
    P(`  本帧盖章条目 = ${stamped}`);
    P(`  preHide 可见条目 = ${setOf(S.preHide || Buffer.alloc(256).fill(0xf0))}`);
    if (S.preSort) P(`  preSort 可见条目 = ${setOf(S.preSort)}`);
    if (S.atDma) P(`  DMA  时可见条目 = ${setOf(S.atDma)}`);
    P(`  帧末可见条目 = ${setOf(S.atEnd)}`);
    if (S.atDma) P(`  DMA 时 (条目:tile) = ${tilesOf(S.atDma)}`);
    const a = snapEntries(S.atDma || S.atEnd);
    const keyOf = es => es.map(e => `${e.tile.toString(16)},${e.X},${e.Y}`).sort().join(" ");
    const k = keyOf(a);
    if (prevDma !== null) {
      pairs++;
      const eq = prevDma === k;
      const eqIdx = prevDmaIdx === a.map(e => e.i).join(",");
      if (eq) sameContent++; if (eqIdx) sameIdx++;
      P(`  与上一帧 DMA 比较：内容多重集相同=${eq ? "是" : "否"} 条目号集合相同=${eqIdx ? "是" : "否"}` +
        (eq && !eqIdx ? "（＝同一批内容被连续两个装载周期各 DMA 一次，第二次条目号已被 mirror_sort 轮转）" : ""));
    }
    prevDma = k; prevDmaIdx = a.map(e => e.i).join(",");
  });
  P(`\n# 相邻帧 DMA 对照：可比对=${pairs} 内容多重集相同=${sameContent} 条目号集合相同=${sameIdx}`);
  FLUSH();
}
/* ============ teeth：判据反证（每条读数都得有牙） ============
 * 判据 J（三条同时成立才算绿）：
 *   J0 守恒：本帧帧末可见的每一枚都必须有章（未盖章＝归属口径漏了；盖章集==可见集是口径成立的前提）
 *   J1 容纳：归给槽 s 的枚集合的 bbox 必须落在实测 --bw/--bh 之内（阈值由 check 模式的分位数定标）
 *   J2 下限：槽 s 有章时枚数不得低于实测下限 MIN（站立 11～倒地 6 ⇒ MIN 取实测最小值）
 * 变异：
 *   M1 跨槽偷一枚（挑离本槽最远的别槽枚）  M1b 跨槽偷一枚（挑最近的＝最难逮的情形）
 *   M2 漏归首枚（少一枚）                  M3 盖章条目号整体 +1（＝按 OAM 序号归属的漂移错法）
 *   M4 章滞后一个装载帧（角色移动时必错位）  M5 朴素口径：把 OAM 顺序前 N 枚当玩家
 *   M6 全场枚一律归槽 0（＝根本不归属）      M7 抹掉目标槽的章（＝漏归整个角色）
 */
function modeTeeth() {
  const muts = arg("mut", "none,M1,M1b,M2,M3,M4,M5,M6,M7").split(",");
  const SLOTS = arg("slots", String(SLOT)).split(",").map(Number);
  const BW = +arg("bw", "48"), BH = +arg("bh", "48"), MIN = +arg("min", "8"), NAIVE = +arg("naive", "11");
  for (const mut of muts) {
    let n = 0, red = 0, redFrames = new Set(), j0red = 0, ex = [];
    let prevStamps = null;
    replay((S, f) => {
      const F = frameFacts(S);
      if (!F.staged) return;   // 章只在装载帧产生；非装载帧不更新 prevStamps（否则 M4 恒空＝假牙）
      let stamps = new Map(F.stamps);
      if (mut === "M3") { const m = new Map(); for (const [e, s] of stamps) m.set((e + 1) & 63, s); stamps = m; }
      if (mut === "M4") stamps = prevStamps || stamps;   // 首个装载帧无上一帧可滞后
      if (mut === "M6") { for (const e of [...stamps.keys()]) stamps.set(e, 0); }
      if (mut === "M7") { for (const [e, sl] of [...stamps]) if (sl === SLOTS[0]) stamps.delete(e); }
      prevStamps = F.stamps;
      /* J0 守恒跑在**变异后**的章图上：任何「可见但无章」＝有枚没归给任何槽＝归属漏了
         （M3/M4/M7 的删除、错位都由这条承重；只看未变异图会把这三条放成假绿） */
      const orphan = F.es.filter(e => !stamps.has(e.i)).length;
      if (orphan) { j0red++; red++; redFrames.add(f); if (ex.length < 3) ex.push(`f${f} J0 可见但无章的枚=${orphan}`); }
      for (const s of SLOTS) {
        let ge;
        if (mut === "M5") ge = F.es.slice(0, NAIVE);
        else ge = F.es.filter(e => stamps.get(e.i) === s);
        if (!ge.length) continue;
        if (mut === "M1" || mut === "M1b") {
          const oth = F.es.filter(e => { const t = stamps.get(e.i); return t !== undefined && t !== s; })
            .map(e => ({ e, d: Math.abs(((e.X - pxX(S, s) + 128) & 255) - 128) + Math.abs(e.Y - yPix(S, s)) }))
            .sort((a, b) => mut === "M1" ? b.d - a.d : a.d - b.d);
          if (oth.length) ge = ge.concat([oth[0].e]);
        }
        if (mut === "M2") ge = ge.slice(1);
        if (!ge.length) continue;
        n++;
        const fails = [];
        if (ge.length < MIN) fails.push(`J2 枚数=${ge.length}<${MIN}`);
        const xr = ge.map(e => e.X), yr = ge.map(e => e.Y);
        const bw = Math.max(...xr) + 7 - Math.min(...xr), bh = Math.max(...yr) + 7 - (Math.min(...yr) - 1);
        if (bw > BW) fails.push(`J1 bbox 宽=${bw}>${BW}`);
        if (bh > BH) fails.push(`J1 bbox 高=${bh}>${BH}`);
        if (fails.length) { red++; redFrames.add(f); if (ex.length < 3) ex.push(`f${f} 槽${s} ${fails.join(",")}`); }
      }
    });
    P(`  变异 ${mut.padEnd(5)}: 判定=${String(n).padStart(5)} 变红=${String(red).padEnd(5)} 红帧数=${String(redFrames.size).padStart(5)} J0(未盖章)=${j0red}  ${ex.join(" ; ")}`);
  }
  FLUSH();
}
function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ct = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; ct[n] = c >>> 0; }
  const crc = b => { let c = 0xffffffff; for (const x of b) c = ct[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t, "ascii"), d]); const cc = Buffer.alloc(4); cc.writeUInt32BE(crc(td)); return Buffer.concat([len, td, cc]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}
({ order: modeOrder, attrtrace: modeTrace, check: modeCheck, ablate: modeAblate, seq: modeSeq, tl: modeTimeline, teeth: modeTeeth }[MODE] || (() => { throw new Error("未知 --mode " + MODE); }))();
