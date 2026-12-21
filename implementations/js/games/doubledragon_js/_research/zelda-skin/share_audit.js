"use strict";
/* zelda-skin P-Z4：1K CHR 槽**共享性审计**（皮肤换 bank 前的准入判定；只读数、零仓库写入）。
 * 输入＝chr_bank_probe.js 的取证 JSON（--probe=，可逗号多件）；输出＝stdout 报告（重定向进 dumps/）。
 * 【口径（P-Z4 踩坑后写死，级别＝〔实测〕）】
 *   · 归属只认「本帧盖章」：装载帧上 P_DELTA($EA7B) 入口 $04A7>>2＝OAM 条目号、$1A＝实体槽号，当场盖章；
 *     ★OAM 条目号每帧被 mirror_sort 轮转（idiom/sprites.js:47）⇒ 跨帧延续盖章必错（自家重踩后修正）。
 *   · 可见＝y<0xF0（idiom/sprites.js:9 隐藏写 $F0）；**另** X≥255 屏外枚次单独记账（不并入使用位）。
 *   · 判定单位＝「运行期 bank|位置」而非 tile 号：tile→bank 随场景重映射，只有位置才说"槽共享"。
 *   · 非装载帧无新章＝该帧沿用影子内容，不参与归属（漏盖≠没用到，但装载帧必然重盖自己写的条目）。
 * 判据：p0 用过的位置若同帧被别的槽（或装载帧上未盖章枚）用 ⇒ 整槽换 bank 误伤 ⇒ 该位置不可换。*/
const fs = require("fs"), path = require("path");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const SK = __dirname;
const files = arg("probe", "").split(",").filter(Boolean);
if (!files.length) throw new Error("用法：node share_audit.js --probe=<probeN.json,...>");
const dictPath = arg("dict", path.join(SK, "skin_tiles.js"));
const { TILES } = require(dictPath);
const painted = new Set(Object.keys(TILES).map(k => parseInt(k, 16)));

function audit(file) {
  const J = JSON.parse(fs.readFileSync(file, "utf8"));
  const F = J.frames, fk = Object.keys(F).map(Number).sort((a, b) => a - b);
  const blockedOth = new Map(), blockedUn = new Map(), p0use = new Map();
  let loadFrames = 0, unstOnLoad = 0, ambFrames = 0, hiddenX = 0; const ambPos = new Map();
  for (const f of fk) {
    const r = F[f]; const st = new Map(r.st); if (!st.size) continue; loadFrames++;
    for (const [i, y, t, attr, x] of r.e) {
      if (x >= 255) { if (st.get(i) === 0) hiddenX++; continue; }        // X≥255：屏外枚次单独记账
      const b = r.chr[4 + (t >> 6)], pos = t & 0x3f, k = b + "|" + pos, s = st.get(i);
      if (s === 0) { let o = p0use.get(k); if (!o) { o = { n: 0, s: [] }; p0use.set(k, o); } o.n++; if (o.s.length < 2) o.s.push("f" + f); }
      else if (s === undefined) { let o = blockedUn.get(k); if (!o) { o = { n: 0, s: [] }; blockedUn.set(k, o); } o.n++; if (o.s.length < 3) o.s.push("f" + f + " e" + i + " x" + x); }
      else { let o = blockedOth.get(k); if (!o) { o = { n: 0, s: [] }; blockedOth.set(k, o); } o.n++; if (o.s.length < 3) o.s.push("f" + f + " slot" + s + " x" + x); }
    }
    const s0 = new Set(), so = new Set();
    for (const [i, y, t, attr, x] of r.e) { if (x >= 255) continue; const k = r.chr[4 + (t >> 6)] + "|" + (t & 0x3f);
      const s = st.get(i); if (s === 0) s0.add(k); else if (s !== undefined) so.add(k + "@" + s); }
    let hit = false;
    for (const k of s0) if ([...so].some(v => v.startsWith(k + "@"))) { hit = true;
      const kk = k + "/" + [...so].find(v => v.startsWith(k + "@")).split("@")[1];
      ambPos.set(kk, (ambPos.get(kk) || 0) + 1); }
    if (hit) ambFrames++;
  }
  return { J, F, fk, blockedOth, blockedUn, p0use, ambPos, loadFrames, unstOnLoad, ambFrames, hiddenX };
}
function bankOf(t) { return (t >= 0x80 && t < 0xc0) ? 66 : (t >= 0xc0 ? 67 : (t < 0x40 ? 64 : 65)); }
function verdict(a, ts, label) {
  const free = [], bo = [], bu = [];
  for (const t of ts) { const k = bankOf(t) + "|" + (t & 0x3f);
    if (a.blockedOth.has(k)) bo.push("$" + t.toString(16) + "(" + a.blockedOth.get(k).n + "," + a.blockedOth.get(k).s[0] + ")");
    else if (a.blockedUn.has(k)) bu.push("$" + t.toString(16) + "(" + a.blockedUn.get(k).n + "," + a.blockedUn.get(k).s[0] + ")");
    else free.push("$" + t.toString(16)); }
  console.log(label + ": 枚=" + ts.length + " 可涂=" + free.length + " 他槽阻断=" + bo.length + " 未盖章阻断=" + bu.length);
  if (free.length) console.log("  可涂:", free.join(" "));
  if (bo.length) console.log("  他槽阻断:", bo.join(" "));
  if (bu.length) console.log("  未盖章阻断:", bu.join(" "));
}
for (const file of files) {
  const a = audit(file);
  console.log("=== " + path.basename(file) + " tape=" + a.J.meta.tape + " frames=" + a.fk.length + " romMd5=" + a.J.meta.romMd5);
  console.log("装载帧=" + a.loadFrames + " 装载帧上未盖章可见枚次=" + a.unstOnLoad +
    " 同帧同位 p0∩非p0 帧数=" + a.ambFrames + " p0 的 X>=255 屏外枚次=" + a.hiddenX);
  for (const b of [64, 65, 66, 67, 78, 79]) {
    let o = 0, u = 0, p = 0;
    for (const k of a.blockedOth.keys()) if (+k.split("|")[0] === b) o++;
    for (const k of a.blockedUn.keys()) if (+k.split("|")[0] === b) u++;
    for (const k of a.p0use.keys()) if (+k.split("|")[0] === b) p++;
    console.log("bank" + b + ": p0位=" + p + " 他槽位=" + o + " 未盖章位=" + u);
  }
  verdict(a, [...painted].sort((x, y) => x - y), "字典枚(" + path.basename(dictPath) + ")");
  const ct = [...fs.readFileSync(path.join(SK, "dumps/v1_seq_clear_extra_15153-15193.txt"), "utf8")
    .matchAll(/tile=\$([0-9a-f]{2})/g)].map(m => parseInt(m[1], 16));
  verdict(a, [...new Set(ct)].sort((x, y) => x - y), "CLEAR9枚");
  const bhist = new Map();
  for (const f of a.fk) { const r = a.F[f]; const st = new Map(r.st); if (!st.size) continue;
    for (const [i, y, t, attr, x] of r.e) { if (x >= 255 || st.get(i) !== 0) continue; const b = r.chr[4 + (t >> 6)]; bhist.set(b, (bhist.get(b) || 0) + 1); } }
  console.log("p0 枚次按运行期 bank:", [...bhist].sort((x, y) => x[0] - y[0]).map(([b, n]) => b + ":" + n).join(" "));
  console.log("同帧同位 p0∩他槽 位置×槽 组合=" + a.ambPos.size + "（全在范围外位＝不含 CLEAR9/字典位；前 12）：");
  console.log("   " + [...a.ambPos].sort((x, y) => y[1] - x[1]).slice(0, 12).map(([k, n]) => k + "x" + n).join(" "));
  // CLEAR9/字典位是否与任何 amb 组合相交（必须 0）
  const clr = ["af","be","bf","ce","cf","dd","de","df","ee"].map(k => bankOf(parseInt(k, 16)) + "|" + (parseInt(k, 16) & 0x3f));
  const tileOfPos = (b, pos) => b === 64 ? pos : b === 65 ? pos + 0x40 : b === 66 ? pos + 0x80 : b === 67 ? pos + 0xc0 : -1;
  const ambEnemy = [], ambP2 = [];
  for (const v of a.ambPos.keys()) { const [bk, sl] = v.split("/"); const [b, pos] = bk.split("|").map(Number);
    const t = tileOfPos(b, pos); if (t < 0) continue;                 // 78/79 等＝范围外页，本就不换
    if (clr.includes(bk) || painted.has(t)) (sl === "1" ? ambP2 : ambEnemy).push(v); }
  console.log("amb∩(CLEAR9/字典位)：敌人槽(slot≥2)=" + ambEnemy.length + (ambEnemy.length ? " ★" + ambEnemy.join(",") : " ＝零污染") +
    "  P2槽(slot1)=" + ambP2.length + (ambP2.length ? "（＝O-4 已知 P2 同图块集⇒R0 换 bank 连带给 P2 换装，外推登记）" : ""));
  // 外推登记：p0 在"计划外 bank"（64-67 之外＝其它配置对的页）上的用量 ⇒ 那些场景换 bank 与否要逐配置决定
  const extra = [...bhist.keys()].filter(b => b < 64 || b > 67);
  console.log(extra.length ? "★外推登记：p0 还用了页 " + extra.sort((x, y) => x - y).join(",") + "（＝别的配置对；本批不动其常量）"
    : "p0 只用 64-67（无别的配置对读数）");
  // bankW：MMC3 写站点聚合
  console.log("-- MMC3 写站点（dec|phys|val|cmd → n,帧范围）前 24：");
  const bw = (a.J.bankW || []).slice().sort((x, y) => y.n - x.n).slice(0, 24);
  for (const o of bw) console.log("   " + o.k + " n=" + o.n + " f" + o.f[0] + "..f" + o.f[1]);
  // ramW：$0498-$049b 生产者聚合＝skin patch 站点的动态证人
  console.log("-- $0498-9B 生产者（ram|phys|pc → n,值,帧范围）：");
  for (const o of (a.J.ramW || [])) console.log("   " + o.k + " n=" + o.n + " f" + o.f[0] + "..f" + o.f[1] +
    " vals=" + o.vals.map(([v, n]) => v + "x" + n).join(","));
}
