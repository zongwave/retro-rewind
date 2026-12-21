"use strict";
/* zelda-skin P-Z4：三门验收 V1/V2/V3＋牙电池（承重＝逐帧数值门；PNG 无本批不参与）。
 * role=collect  整带重放（默认 f0..15193，tape_play_l4），逐帧登记：
 *   oam＝OAM 影子 $0200..$02FF 的 sha16（帧末，全 64 枚 256B——机器行为摘要，与 CHR 无关）
 *   chr＝帧末 mmc3.chr[8]；装载帧（本帧有 P_DELTA 盖章）另存 e＝可见枚 [i,y,tile,attr,x]＋st 章表
 *   --rom=<path|orig>（orig＝rom_image 重建图）；--root 引擎快照。
 * role=compare  两份 collect 件对拍四门：
 *   G-BEHAV 逐帧 oam 摘要全等（＝皮肤/扩展零行为牵连；任何 PRG 泄漏必红）
 *   P0GEO    装载帧 slot0 枚清单（排序多重集）全等（＝几何/时序/枚数分毫不差）
 *   COVER    p0 每枚在派生件解引用 == 字典位图（涂面真落进被读的 bank；逐枚覆盖计数>0）
 *   NP0CONT  他槽每枚 content(orig 页@na) == content(派生 页@nb)（＝敌人/背景零误伤的字节级证词）
 *   G-BYTE   两 ROM 在原长度区间 diff == 登记表（默认 6 站；--allow= 增列）＋追加区规则
 * role=battery  产突变件＋逐个 compare，断言"该红的红、不该红的绿"（牙）。
 * 级别＝〔实测〕；坑照登 notes-pZ4.md。*/
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const ROOT = arg("root", "") ? path.resolve(arg("root")) : null;
const G = ROOT ? path.join(ROOT, "implementations/js/games/doubledragon_js") : path.join(__dirname, "..", "..");
const WD = __dirname, CHR0 = 0x20010, CHRB = 0x40010;

function loadRom(spec) {
  if (!spec || spec === "orig") return require(path.join(G, "workshop/tools/rom_image.js")).readRom([]);
  return fs.readFileSync(path.resolve(spec));
}
/* ---------- collect ---------- */
if (arg("role") === "collect") {
  const { Machine } = require(path.join(G, "workshop/boards/dd2/machine.js"));
  const tapePath = path.resolve(arg("tape", path.join(G, "workshop/tapes/tape_play_l4.json")));
  const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
  const tframes = doc.frames || [], t2 = doc.frames2 || null;
  const pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
  const resets = new Set(doc.resets || []);
  const ROM = loadRom(arg("rom"));
  // P-Z4 牙（07:25 事故，notes-pZ4 §7）：相对 --rom 结合启动 cwd 读到过旧副本。现强制：盘上绝对路径入 meta＋--expectsha= 不等即 throw。
  const ROMABS = (!arg("rom") || arg("rom")==="orig") ? "<rom_image rebuild>" : path.resolve(arg("rom"));
  // ★机理定性（摧翻本批§7“旧文件”猜想）：enableCompiled({erase:true}) 经 machine.js:33 subarray 视图就地把传入的 ROM Buffer 代码段抹 $ff；
  //   此前 romSha 在 collect 末尾算＝抹除后指纹（924bb3ed/47001c7e 皆如此，不是旧文件）。现：文件指纹在读入时刻算。
  const ROMSHA = sha(ROM);
  if (arg("expectsha") && ROMSHA.slice(0,16) !== arg("expectsha")) throw new Error("romSha 不符 盘上=" + ROMABS + " 实读=" + ROMSHA.slice(0,16) + " 期望=" + arg("expectsha"));
  const HI = +arg("hi", "15193"), P_DELTA = 0x1ea7b;
  // 伴生补丁（P-Z4 两轮实测定性，notes-pZ4 §坑）：编译引擎里 .nes 的 PRG 补丁字节分两类——
  //   ① 码内立即数（LDA #imm）：**到不了 CPU**。gen JS 把操作数编成字面量，
  //      mos6502.fetchConst(v)→readConst(pc,v)→bus.read(a,v) 直接 return v（mos6502.js:75-76），
  //      bus.codeConst 只在 constVal===undefined 的数据读路径生效（memory.js:74-79）。
  //      ⇒ 唯一生效层＝替换编译指令入口 M[phys]（phys＝LDA 操作数物理址−1＝函数键）。
  //      已实测：只盖 codeConst 镜像 ⇒ chr[4] 仍 64（负读数，登记）。
  //   ② 数据表字节（codeConst=−1 位）：bank 切换拷 RAM ⇒ .nes 文件补丁天然生效（chr[6] 66→130 实测）。
  // 故伴生＝对 ① 的编译入口覆写；见证两重：codeConst（码字节＝old）＋函数源含操作数字面量。
  // 宁红不猜：见证不中＝throw；已盖函数带 __pzImmPatch 标记（gen 模块是 require 缓存的共享表，
  // 第二次 boot 时 M[键] 已是上一轮的盖后件——12-05 教训同款，必须幂等）。不开 --companion=1＝牙 der_nc（T5）。
  const PJ = JSON.parse(fs.readFileSync(path.resolve(arg("patch", path.join(WD, "out/pz4_ext_patch.json"))), "utf8"));
  // 本批改显式 opt-in：--companion=1 才盖编译入口。前因＝"传了 --rom 就开"把伴生也
  // 打到了控制件 ctrl（PRG 未打补丁）上 ⇒ ctrl 实测落进 128/129 页、假"皮肤落地"（本批发现）。
  const NOCOMP = arg("companion") !== "1";
  let boots = 0, companionBoots = 0;
  function boot() {
    const m = new Machine(ROM);
    m.enableCompiled(path.join(G, "gen/dd2.prg.gen.js"), {
      codeConst: path.join(G, "gen/dd2.codeconst.gen.js"),
      ranges: path.join(G, "gen/dd2.code.ranges.json"),
      erase: true, idiom: require(path.join(G, "idiom", "index.js")) });
    boots++;
    if (!NOCOMP) {
      const cc = m.bus.codeConst; if (!cc) throw new Error("无 codeConst 见证源");
      const M = m.cpu.compiled;
      for (const st of PJ.prgStations) {
        const phys = st.off - 16;                       // 操作数物理址（off＝文件偏移，头 16B）
        if (cc[phys] < 0 || cc[phys] === st.old) {      // 码字节（见证）或数据位（-1，实测表位即 -1）
          if (cc[phys] === st.old) cc[phys] = st.neu;   // 镜像同步：数据读走 RAM 已新；码读被盖回——本行只为见证一致性
        } else throw new Error("伴生见证失配 phys$" + phys.toString(16) + " cc=" + cc[phys] + " old=" + st.old);
        if (st.imm) {                                   // 码内立即数 ⇒ 编译入口覆写
          const key = phys - 1, f = M[key];
          if (!f) throw new Error("无编译入口 " + key);
          if (f.__pzImmPatch === st.neu) continue;      // 二次 boot：require 缓存里已是盖后件
          if (f.__pzImmPatch) throw new Error("入口已含他值补丁 " + key);
          const src = Function.prototype.toString.call(f);
          const opx = "$" + st.old.toString(16), neu = "$" + st.neu.toString(16);
          const reOp = new RegExp("fetchConst\\(0x" + opx.slice(1) + "\\)", "gi");
          if (!new RegExp("fetchConst\\(0x" + (st.op || 0xa9).toString(16) + "\\)","i").test(src))
            throw new Error("入口非 " + (st.op || 0xa9).toString(16) + " #imm 形态 " + key);
          if ((src.match(reOp) || []).length !== 1) throw new Error("入口操作数字面量非唯一 " + key);
          const patched = eval("(" + src.replace(reOp, "fetchConst(0x" + st.neu.toString(16) + ")") + ")");
          patched.__pzImmPatch = st.neu;
          M[key] = patched;
        }
      }
      companionBoots++;
    }
    const stamps = new Map();
    const hook = (ph, fn) => { const o = m.cpu.compiled[ph]; if (!o) throw new Error("无编译入口"); m.cpu.compiled[ph] = (c) => fn(c, o); };
    hook(P_DELTA, (c, orig) => { const idx = m.bus.mem[0x04a7] >> 2, slot = m.bus.mem[0x1a]; const r = orig(c); stamps.set(idx, slot); return r; });
    return [m, stamps];
  }
  let [m, stamps] = boot();
  const FR = {};
  for (let f = 0; f <= HI; f++) {
    if (resets.has(f)) [m, stamps] = boot();
    stamps.clear();
    m.setButtons(1, tframes[f] | 0); if (t2) m.setButtons(2, t2[f] | 0);
    m.frame();
    if (pokes.has(f)) for (const [a, v] of pokes.get(f)) m.bus.mem[a] = v;
    const rec = { oam: sha(m.bus.mem.subarray(0x200, 0x300)).slice(0, 16), chr: [...m.mmc3.chr],
      // ★线主硬前置 (a)：CPU 不读 CHR ⇒ OAM/tile 读数对 bank 解析回归是盲的。
      // 直接取 PPU 实际看到的字节：槽 4/5＝PPU $1000/$1400（精灵常驻半 R0）、槽 6/7＝$1800/$1C00（R1）。
      p45: sha(m.ppu.vramMem.subarray(0x1000, 0x1800)).slice(0, 16),
      p67: sha(m.ppu.vramMem.subarray(0x1800, 0x2000)).slice(0, 16) };
    if (stamps.size) {
      rec.st = [...stamps]; rec.e = [];
      for (let i = 0; i < 64; i++) { const y = m.bus.mem[0x200 + i * 4]; if (y >= 0xf0) continue;
        rec.e.push([i, y, m.bus.mem[0x200 + i * 4 + 1], m.bus.mem[0x200 + i * 4 + 2], m.bus.mem[0x200 + i * 4 + 3]]); }
    }
    FR[f] = rec;
    if (f % 3000 === 0) process.stderr.write("f" + f + " ");
  }
  const out = { meta: { rom: arg("rom") || "orig", romAbs: ROMABS, romSha: ROMSHA.slice(0, 16), romShaPostErase: sha(ROM).slice(0, 16), len: ROM.length,
      companion: NOCOMP ? "off" : "fn x" + companionBoots + "/" + boots + " boots",
      tape: path.basename(tapePath), hi: HI, root: ROOT || "<repo>" }, frames: FR };
  fs.writeFileSync(path.resolve(arg("out")), JSON.stringify(out));
  console.log("COLLECT DONE " + out.meta.romSha + " frames=" + Object.keys(FR).length);
  process.exit(0);
}
/* ---------- compare ---------- */
function compare(fa, fb, romA, romB, allow) {
  const A = JSON.parse(fs.readFileSync(fa, "utf8")), B = JSON.parse(fs.readFileSync(fb, "utf8"));
  const { TILES: D0 } = require(path.join(WD, "skin_tiles.js"));
  const { TILES: D1 } = require(path.join(WD, "skin_tiles_r1.js"));
  const enc = art => { const p0 = Buffer.alloc(8), p1 = Buffer.alloc(8);
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) { const v = +art[y][x], bit = 7 - x;
      if (v & 1) p0[y] |= 1 << bit; if (v & 2) p1[y] |= 1 << bit; }
    return Buffer.concat([p0, p1]); };
  const ART = new Map();
  // P0FALLBACK 口径：字典位＝皮肤 art（COVER）；slot0 非字典位（菜单/介绍/$4E 姿态/字形等）
  // ＝"回退必须逐字节＝原"。"原"的机器可检锚＝装配契约的拷贝关系：派生页 128+k 的
  // 非 art 位 := 原页 src+k 同位（chr_ext_asm 按此装配；rec16/shaPerAppendedPage 另钉整页）。
  // 比较不读 romA，读 romB 自身两处（派生页 vs 原页）＝自包含，防"两边各记 ff ff"式空转。
  const PJc = JSON.parse(fs.readFileSync(path.resolve(arg("patch", path.join(WD, "out/pz4_ext_patch.json"))), "utf8"));
  const PAGEOFS = n => (n >= 128 ? 0x40010 + (n - 128) * 1024 : CHR0 + n * 1024);
  for (const [k, o] of Object.entries(D0)) ART.set(parseInt(k, 16), enc(o.art));
  for (const [k, o] of Object.entries(D1)) ART.set(parseInt(k, 16), enc(o.art));
  // ★G-PPU45 / G-PPU67（线主硬前置 (a)）：帧末 PPU 可见字节 vs 独立期望。期望不读 romB。
  // 第二版勘正（本批实测）：mmc3.js 语义＝slot i 覆盖 PPU i*$400；chr[4]/chr[5] 是两个独立 1K
  //   寄存器（cmd2/3 可分设），boot 复位值＝全 0（八槽都指 page0）⇒ 首版"窗口＝(b4,b4+1) 偶对、
  //   boot 期望 page0/page1"两设都错，ctrl 全帧假红 15194 条即此。现逐槽独立取页。
  //   bank<128 ⇒ 期望＝romA 同号页（原页字节）；追加页 ⇒ romA[src] ⊕ 该页登记 art（$前缀键剥$）；
  //   未知追加页才回退 romB 自指（若发生＝登记缺口，红在别处）。
  const nB = (romB.length - 16 - romB[4] * 16384) / 1024;
  const pageB = (rom, n, i) => Buffer.from(rom.subarray(PAGEOFS(i % n), PAGEOFS(i % n) + 1024));
  const nA = (romA.length - 16 - romA[4] * 16384) / 1024;
  const pageExp = (bank) => {
    if (bank < 128) return pageB(romA, nA, bank);
    const o = PJc.pages[bank];
    if (!o || o.src === undefined) return pageB(romB, nB, bank);
    const buf = Buffer.from(pageB(romA, nA, o.src));
    for (const th of o.artTiles) { const t = parseInt(String(th).replace(/\$/g, ""), 16);
      const a = ART.get(t); if (!a) throw new Error("字典无此 art tile=" + th);
      a.copy(buf, (t & 0x3f) * 16); }
    return buf; };
  const winSha = (b1, b2) => sha(Buffer.concat([pageExp(b1), pageExp(b2)])).slice(0, 16); // collect 记的是 sha16；首版忘 slice ⇒ 全帧假红（本批牙第N条）
  const expFailOf = (k, land) => { const w = arg(k); return (w === "gt0" && !land) || (w === "eq0" && !!land); };

  const res = { gates: {}, notes: [] };
  const fa0 = Object.keys(A.frames).map(Number).sort((x, y) => x - y);
  let p45n = 0, p45bad = 0, p45at = [], p67n = 0, p67bad = 0, p67at = [], land45 = 0, land67 = 0;
  for (const f of fa0) { const b = B.frames[f]; if (!b || b.p45 === undefined) continue;
    const e45 = winSha(b.chr[4], b.chr[5]);
    p45n++; if (b.chr[4] >= 128 || b.chr[5] >= 128) land45++;
    if (b.p45 !== e45) { p45bad++; if (p45at.length < 6) p45at.push("f" + f + ":b4=" + b.chr[4] + ",b5=" + b.chr[5]); }
    const e67 = winSha(b.chr[6], b.chr[7]);
    p67n++; if (b.chr[6] >= 128 || b.chr[7] >= 128) land67++;
    if (b.p67 !== e67) { p67bad++; if (p67at.length < 6) p67at.push("f" + f + ":b6=" + b.chr[6]); } }
  res.gates.G_PPU45 = { checked: p45n, bad: p45bad, at: p45at, landedOnNew: land45, expFail: expFailOf("expectland45", land45) };
  res.gates.G_PPU67 = { checked: p67n, bad: p67bad, at: p67at, landedOnNew: land67, expFail: expFailOf("expectland67", land67) };
  // ★线主硬前置 (b) 的门：原 128KB CHR 在派生件里逐字节原位保留（0x20010..0x40010）
  res.gates.G_ORIGPAGE = { origChrSame: romA.subarray(CHR0, CHRB).equals(romB.subarray(CHR0, CHRB)) };
  // G-BEHAV
  let behavBad = 0, behavFirst = null;
  for (const f of fa0) { const a = A.frames[f], b = B.frames[f];
    if (!b || a.oam !== b.oam) { behavBad++; if (!behavFirst) behavFirst = f; } }
  res.gates.G_BEHAV = { bad: behavBad, frames: fa0.length, first: behavFirst };
  // 装载帧三门
  let geoBad = 0, geoFirst = null, unst = 0, cov = new Map(), covBad = 0, covBadAt = [], fbN = 0, fbBad = 0, fbBadAt = [], np0 = 0, np0Bad = 0, np0BadAt = [];
  for (const f of fa0) {
    const a = A.frames[f]; if (!a.st || !a.st.length) continue;
    const b = B.frames[f]; if (!b || !b.st) { geoBad++; if (!geoFirst) geoFirst = f; continue; }
    const stA = new Map(a.st), stB = new Map(b.st);
    if (sha(Buffer.from(JSON.stringify([...stA].sort()))) !== sha(Buffer.from(JSON.stringify([...stB].sort())))) { geoBad++; if (!geoFirst) geoFirst = f + ":st"; continue; }
    const la = a.e.map(en => stA.get(en[0]) + "|" + en.slice(1).join(",")).sort().join(";");
    const lb = b.e.map(en => stB.get(en[0]) + "|" + en.slice(1).join(",")).sort().join(";");
    if (la !== lb) { geoBad++; if (!geoFirst) geoFirst = f; continue; }
    for (const [i, y, t, attr, x] of a.e) {
      if (x >= 255) continue;
      const s = stA.get(i);
      const na = a.chr[4 + (t >> 6)], nb = b.chr[4 + (t >> 6)], pos = t & 0x3f;
      if (s === undefined) { unst++; continue; }
      if (s === 0) {
        cov.set(t, (cov.get(t) || 0) + 1);
        const got = romB.subarray(PAGEOFS(nb) + pos * 16, PAGEOFS(nb) + pos * 16 + 16);
        const want = ART.get(t);
        if (arg("noskin") === "1") {
          // 控制件（PRG 未打补丁）：皮肤不得落地——字典位仍＝原字节，且 bank 不进追加页。
          fbN++;
          if (nb >= 128 || !got.equals(pageExp(nb).subarray(pos * 16, pos * 16 + 16))) {
            covBad++; if (covBadAt.length < 6) covBadAt.push("f" + f + " $" + t.toString(16) + " bank" + nb + "@" + pos + " noskin:落地/内容不符"); }
          continue;
        }
        if (!want) {
          // 非字典位：回退参考＝romA 的 src 页同位（拷贝契约；期望读 romA 不读 romB，
          //   抹新页非字典位照样红——旧版拿 romB 自己比＝"两边各记同一份字节"式空转）。
          fbN++;
          const o = PJc.pages[nb];
          const ref = nb >= 128 ? ((o && o.src !== undefined) ? pageB(romA, nA, o.src) : null) : pageB(romA, nA, nb);
          if (!ref || !got.equals(ref.subarray(pos * 16, pos * 16 + 16))) { fbBad++; if (fbBadAt.length < 6) fbBadAt.push("f" + f + " $" + t.toString(16) + " bank" + nb + "@" + pos + " 未回退"); }
          continue;
        }
        if (!got.equals(want)) { covBad++; if (covBadAt.length < 6) covBadAt.push("f" + f + " $" + t.toString(16) + " bank" + nb + "@" + pos); }
      } else {
        np0++;
        const ga = romA.subarray(CHR0 + na * 1024 + pos * 16, CHR0 + na * 1024 + pos * 16 + 16);
        const gb = romB.subarray((nb >= 128 ? 0x40010 + (nb - 128) * 1024 : CHR0 + nb * 1024) + pos * 16,
          (nb >= 128 ? 0x40010 + (nb - 128) * 1024 : CHR0 + nb * 1024) + pos * 16 + 16);
        if (!ga.equals(gb)) { np0Bad++; if (np0BadAt.length < 6) np0BadAt.push("f" + f + " slot" + s + " $" + t.toString(16) + " " + na + "@" + pos + " vs " + nb + "@" + pos); }
      }
    }
  }
  res.gates.P0GEO = { bad: geoBad, first: geoFirst };
  res.gates.COVER = { bad: covBad, at: covBadAt.slice(0, 6), tilesCovered: cov.size, unstOnLoad: unst };
  res.gates.P0FALLBACK = { checked: fbN, bad: fbBad, at: fbBadAt };
  res.gates.NP0CONT = { checked: np0, bad: np0Bad, at: np0BadAt };
  // G-BYTE
  const diffs = []; const lim = Math.min(romA.length, 0x40010);
  for (let o = 0; o < lim; o++) if (romA[o] !== romB[o]) diffs.push(o);
  const want = [5, ...PJc.prgStations.map(x => x.off), ...(allow || [])].sort((x, y) => x - y);
  const unexpected = diffs.filter(o => !want.includes(o));
  res.gates.G_BYTE = { diffs: diffs.length, unexpected: unexpected.map(o => "0x" + o.toString(16)),
    padNonZero: romB.length > 0x40010 + 4 * 1024 ? romB.subarray(0x40010 + 4 * 1024, Math.min(romB.length, 0x60010)).some(v => v !== 0) : null };
  return res;
}
const RED = r => r.gates.G_BEHAV.bad || r.gates.P0GEO.bad || r.gates.G_PPU45.bad || r.gates.G_PPU67.bad || !r.gates.G_ORIGPAGE.origChrSame || r.gates.COVER.bad || r.gates.COVER.unstOnLoad ||
  r.gates.P0FALLBACK.bad || r.gates.NP0CONT.bad || r.gates.G_PPU45.expFail || r.gates.G_PPU67.expFail || r.gates.G_BYTE.unexpected.length || r.gates.G_BYTE.padNonZero;
function report(name, r) {
  const g = r.gates;
  console.log(`[${RED(r) ? "RED " : "PASS"}] ${name}  BEHAV bad=${g.G_BEHAV.bad}/${g.G_BEHAV.frames}` +
    (g.G_BEHAV.first != null ? "@f" + g.G_BEHAV.first : "") +
    ` | GEO bad=${g.P0GEO.bad}` + (g.P0GEO.first != null ? "@f" + g.P0GEO.first : "") +
    ` | COVER bad=${g.COVER.bad} tiles=${g.COVER.tilesCovered} unst=${g.COVER.unstOnLoad}` +
    ` | FB checked=${g.P0FALLBACK.checked} bad=${g.P0FALLBACK.bad}` +
    ` | NP0 checked=${g.NP0CONT.checked} bad=${g.NP0CONT.bad}` +
    ` | BYTE diffs=${g.G_BYTE.diffs} unexpected=${g.G_BYTE.unexpected.join(",") || "-"} padNZ=${g.G_BYTE.padNonZero}` +
    ` | PPU45 checked=${g.G_PPU45.checked} bad=${g.G_PPU45.bad} new@=${g.G_PPU45.landedOnNew}${g.G_PPU45.expFail ? "!EXP" : ""}` +
    ` | PPU67 bad=${g.G_PPU67.bad} new@=${g.G_PPU67.landedOnNew} | ORIGCHR=${g.G_ORIGPAGE.origChrSame ? "SAME" : "DIFF"}`);
  if (g.G_PPU45.at.length) console.log("   PPU45@ " + g.G_PPU45.at.join(" "));
  if (g.G_PPU67.at.length) console.log("   PPU67@ " + g.G_PPU67.at.join(" "));
  if (g.COVER.at.length) console.log("   COVER@ " + g.COVER.at.join(" "));
  if (g.P0FALLBACK.at.length) console.log("   FB@ " + g.P0FALLBACK.at.join(" "));
  if (g.NP0CONT.at.length) console.log("   NP0@ " + g.NP0CONT.at.join(" "));
}
if (arg("role") === "compare") {
  const r = compare(arg("a"), arg("b"), loadRom(arg("romA")), loadRom(arg("romB")),
    arg("allow", "") ? arg("allow").split(",").map(x => parseInt(x, 16)) : []);
  report(arg("name", arg("b")), r);
  process.exit(RED(r) ? 1 : 0);
}
if (arg("role") === "battery") {
  // 突变构造（产物只进 /tmp，不落库；sha 打印登记）
  const DER = fs.readFileSync(path.join(WD, "out/dd2_link_ext.nes"));
  const mk = (name, fn) => { const b = Buffer.from(DER); fn(b); fs.writeFileSync(name, b); console.log("MUT " + name + " sha=" + sha(b).slice(0, 16)); };
  mk("/tmp/pz4mut1.nes", b => { b[0x19ab9] = 0x8e; });                       // T1 过手 boss 表
  mk("/tmp/pz4mut2.nes", b => { b.fill(0, 0x40010 + 0 * 16, 0x40010 + 16); });// T2 抹 page128 的 $00 art
  mk("/tmp/pz4mut3.nes", b => { b[0x40010 + 72 * 1024] ^= 0xff; });          // T3 填充区改一字节
  // 带子突变（T4）：f7640..7690 按右→左（P-Z3 同款）
  const t = JSON.parse(fs.readFileSync(path.join(G, "workshop/tapes/tape_play_l4.json"), "utf8"));
  for (let f = 7640; f <= 7690; f++) t.frames[f] = 64;
  fs.writeFileSync("/tmp/pz4mut_tape.json", JSON.stringify(t));
  console.log("突变件就绪（mut1/2/3＋tape）。期望（第二版门，含 G_PPU*/G_ORIGPAGE）：T1 boss表字节⇒NP0红＋BYTE红(0x19ab9 不在登记表)；T2 抹 page128@$00 art⇒COVER红 且 G_PPU45 必红(独立期望)，BEHAV/GEO/ORIGPAGE 绿；T3 填充区 1B⇒BYTE.pad 红、重放门全绿；T4 带子右移⇒BEHAV红(⇒GEO 多半红)");
}
