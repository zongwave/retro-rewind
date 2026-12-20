"use strict";
/* zelda-skin P-Z3：把 seq 读数件里某一帧的枚集合**用 CHR 位图实际拼出来**（ASCII，人眼读版）。
 * 用途＝画皮肤前先看原版每一枚在画面上是哪一块（部件角色），以及交付后逐枚自检。
 * 只读：读 ROM 字节（workshop/tools/rom_image.js）＋解析本目录 dumps/；零仓库写入。
 * 用法：
 *   node skin_sheet.js --dump=dumps/l4_W2_8500-8700_slot0_seq.txt --at=8501 [--tiles=00,01,..] [--chars=".123"]
 * 说明：attr bit5=H 水平翻转、bit6=V 垂直翻转（NES OAM attr：bit5 H、bit6 V；本仓库 attr 直接进 OAM）；
 *      调色板槽＝attr bit6-7（这里只报槽号，不查具体 RGB，ASCII 画的是 2bpp 像素值 0..3，0＝透明）。*/
const fs = require("fs"), path = require("path");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROM = require(path.join(RD, "tools/rom_image.js")).readRom([]);
const CHR0 = 0x20010;                       // CHR 区起点（dd2-sprites.md §0）；★但 tile→文件偏移**不是** CHR0+t*16
/* ★勘正（P-Z3）：精灵 CHR 走 MMC3 1K 页寄存器，tile 号→文件偏移**随页映射而变**，
 *   不能用固定基址。真值＝重放里按寄存器算出的偏移，billy_attr.js --mode=seq 已逐枚写出
 *   `CHR1K#k 文件偏移=0x…`⇒本工具从 seq 读数件建表（chrMap），表里没有的 tile 直接报错，不猜。
 *   自检：本目录全部 slot0 seq 读数件里 120 枚 tile 的偏移**逐枚一致**（0 枚出现两个偏移）。*/
let MAP = null;
function chrMap() {
  if (MAP) return MAP;
  const dir = path.join(__dirname, "dumps");
  const files = fs.readdirSync(dir).filter(f => /_slot0_seq\.txt$/.test(f) || /^v1_seq_/.test(f));
  MAP = new Map();
  for (const f of files) {
    for (const l of fs.readFileSync(path.join(dir, f), "utf8").split("\n")) {
      const m = l.match(/tile=\$([0-9a-f]{2}) .*? (R\d) CHR1K#(\d+) 文件偏移=0x([0-9a-f]+)/);
      if (!m) continue;
      const t = parseInt(m[1], 16), off = parseInt(m[4], 16), k = +m[3];
      if (MAP.has(t) && MAP.get(t).off !== off) throw new Error(`tile $${t.toString(16)} 在不同读数件里偏移不同：0x${MAP.get(t).off.toString(16)} vs 0x${off.toString(16)}（页映射不唯一⇒停手）`);
      MAP.set(t, { off, k, half: m[2] });
    }
  }
  return MAP;
}
function tileOff(t) { const m = chrMap().get(t); if (!m) throw new Error(`tile $${t.toString(16)} 没有运行期偏移读数（任何 seq 窗都没出现过⇒本工具不猜它的位图）`); return m.off; }
function tileBytes(t) { const o = tileOff(t); return ROM.slice(o, o + 16); }
function tileRows(t) {                       // → 8 行 × 8 列像素值 0..3
  const b = tileBytes(t), out = [];
  for (let y = 0; y < 8; y++) {
    const r = [];
    for (let x = 0; x < 8; x++) { const bit = 7 - x; r.push(((b[y] >> bit) & 1) | (((b[y + 8] >> bit) & 1) << 1)); }
    out.push(r);
  }
  return out;
}
/* 解析 seq 读数件里一个装载帧块 */
function frameBlock(dumpPath, at) {
  const lines = fs.readFileSync(dumpPath, "utf8").split("\n");
  const start = lines.findIndex(l => l.startsWith(`f${at} `));
  if (start < 0) throw new Error(`读数件里没有 f${at}`);
  const ents = [];
  for (let i = start; i < lines.length; i++) {
    const m = lines[i].match(/OAM#\d+ tile=\$([0-9a-f]{2}) attr=\$([0-9a-f]{2}) (pal\d)(.*) Y=\s*(-?\d+) X=\s*(-?\d+)/);
    if (m) ents.push({ tile: parseInt(m[1], 16), attr: parseInt(m[2], 16), pal: +m[3][3], H: / H/.test(m[4]), V: / V/.test(m[4]), y: +m[5], x: +m[6], line: lines[i].trim() });
    else if (ents.length && lines[i].trim() === "") break;
  }
  return ents;
}
const CH = arg("chars", ".123");
function tilesMain() {                          // 单枚/多枚位图直查
  for (const ts of arg("tiles").split(/\s+/)) {
    const t = parseInt(ts, 16), rows = tileRows(t);
    console.log(`tile \$${ts}  CHR 文件偏移=0x${tileOff(t).toString(16)}（运行期读数）`);
    for (const r of rows) console.log("   " + r.map(v => CH[v]).join(""));
  }
}
function frameMain() {
  const dump = arg("dump"), at = arg("at");
  const ents = frameBlock(dump, at);
  if (!ents.length) throw new Error("该帧没有枚行（核对 --dump/--at）");
  ents.forEach((e, i) => { e.seq = i; });
  const X0 = Math.min(...ents.map(e => e.x)), Y0 = Math.min(...ents.map(e => e.y));
  const X1 = Math.max(...ents.map(e => e.x)) + 8, Y1 = Math.max(...ents.map(e => e.y)) + 8;
  const W = X1 - X0, H = Y1 - Y0;
  const grid = Array.from({ length: H }, () => Array(W).fill(null)); let conflicts = 0;
  console.log(`# f${at} 枚=${ents.length} bbox ${W}x${H}（OAM 绝对 Y=${Y0}..${Y1} X=${X0}..${X1}）`);
  for (const e of ents.slice().reverse()) {     // NES：OAM 序号小者优先 ⇒ 逆序绘制，低序号最后落笔（P-Z3 修正：旧版顺序反了）
    let rows = tileRows(e.tile);
    if (e.V) rows = rows.slice().reverse();
    if (e.H) rows = rows.map(r => r.slice().reverse());
    const gy = e.y - Y0, gx = e.x - X0;
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
      const v = rows[y][x]; if (!v) continue;
      const py = gy + y, px = gx + x;
      if (py < 0 || py >= H || px < 0 || px >= W) continue;
      if (grid[py][px] && grid[py][px].v !== v) conflicts++;
      grid[py][px] = { v, pal: e.pal, tile: e.tile };
    }
  }
  for (let y = 0; y < H; y++) console.log(String(y).padStart(3) + " " + grid[y].map(c => c ? CH[c.v] : " ").join(""));
  console.log(`# 不透明重叠且像素值不同的格子=${conflicts}（0 ⇒ 优先级顺序不改变本图）`);
  console.log("# 逐枚（画面内格位 col/row＝相对 bbox 左上）");
  for (const e of ents) {
    const rows = tileRows(e.tile); const filled = rows.flat().filter(v => v).length;
    console.log(`  tile=\$${e.tile.toString(16).padStart(2, "0")} pal${e.pal}${e.H ? " H" : ""}${e.V ? " V" : ""} 行高=${e.y - Y0} 列=${e.x - X0} 实心像素=${filled}/64 非空行=${rows.map((r, i) => r.some(v => v) ? i : "").join("")}`);
  }
}

/* ================= mode=orient（P-Z3 新增）：朝向到底由谁承载？=================
 * 问题：左右朝向＝「同一批 tile ＋ attr bit7 水平翻转」，还是「两族不同 tile 索引各自画一份」？
 * 判据（全部由本工具产出，不手算）：
 *   A 集合层〔tl 日志，整条带〕：把装载帧按 (相位键 $43, bbox) 分组，分 noH 支（无一枚带 H）与
 *     allH 支（枚枚带 H）；两支都有样本的组里，比较 tile **多重集**是否相同。
 *     ⇒ 若"两族索引"成立，同一姿态的两支必然用不同索引 ⇒ 多重集不同；若同一批 tile ⇒ 多重集相同。
 *   B 画面层〔seq 读数件，有逐枚 X/Y〕：同一姿态的 noH 帧与 allH 帧各取一帧，把两帧用 CHR 位图
 *     拼成整幅 2bpp 合成图，检查 合成(A) 与 水平镜像 合成(B) 是否逐像素相等；并检查同名的枚
 *     在两支里的**列位是否左右互换**（互换＋逐枚 H 才会得到整体镜像；只逐枚翻不换位＝各格自翻）。
 *   C 牙：C1 负对照＝把 A 的两支配到**不同相位键**上（错配），看判据是否还"通过"；
 *        C2 突变＝对每个相同组，从 allH 支抹掉一枚（模拟"另一族多一枚/少一枚"），看 A 是否变红；
 *        C3 突变＝B 的某枚换成别的 tile 的位图，看镜像检查是否变红。
 * 只读：ROM 字节＋本目录 dumps/＋--tl 指定的日志（该日志由 billy_attr.js --mode=tl 现场生成，不入库）。*/
function orientTl(tlPath, slot) {
  const P = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)x(\d+).*?\$43=([0-9a-f]+)\s.*?e\[([^\]]*)\]/;
  const rows = [];
  for (const l of fs.readFileSync(tlPath, "utf8").split("\n")) {
    const m = l.match(P); if (!m || +m[2] !== slot) continue;
    const ents = (m[7] || "").split(/\s+/).filter(x => x).map(s => s.match(/^([0-9a-f]+):(\d)([HVP]*)$/)).filter(Boolean)
      .map(e => ({ t: e[1], pal: +e[2], f: e[3] }));
    if (!ents.length) continue;
    const nH = ents.filter(e => /H/.test(e.f)).length;
    rows.push({ f: +m[1], key: m[6] + "|" + m[4] + "x" + m[5], br: nH === 0 ? "noH" : (nH === ents.length ? "allH" : "partH"), ms: ents.map(e => e.t).sort().join(",") });
  }
  return rows;
}
function orientGroups(rows) {
  const g = new Map();
  for (const r of rows) { if (r.br === "partH") continue; if (!g.has(r.key)) g.set(r.key, { noH: new Set(), allH: new Set() }); g.get(r.key)[r.br].add(r.ms); }
  return g;
}
/* seq 读数件 → 帧数组（含逐枚绝对 Y/X） */
function seqFrames(dumpPath) {
  const out = []; let cur = null;
  for (const l of fs.readFileSync(dumpPath, "utf8").split("\n")) {
    /* ★勘正（P-Z3）：帧头原要求「0[scr$… $43$…]」必须存在——段尾过关帧里槽0 显示为 `0·`
     *   （该装载帧没有槽0 入口上下文行）⇒ 帧头不匹配⇒上一帧把下一帧的枚**吞进自己**（声明 6、解析 12）。
     *   现按 `^f<帧号> 装载帧` 认帧头，$43 只在有括号时取。*/
    let m = l.match(/^f(\d+) 装载帧/);
    if (m) { const g = l.match(/\b0\[scr\$[0-9a-f]+ X\$[0-9a-f]+ Y\$[0-9a-f]+ \$43\$([0-9a-f]+)\]/); cur = { f: +m[1], rt: g ? g[1] : "", ents: [], nDeclared: null }; out.push(cur); continue; }
    m = l.match(/^  -> 槽0 枚数=(\d+).*?bbox X (-?\d+)\.\.(-?\d+) Y (-?\d+)\.\.(-?\d+)/);
    if (m && cur) { cur.nDeclared = +m[1]; cur.bw = +m[3] - +m[2]; cur.bh = +m[5] - +m[4]; continue; }
    m = l.match(/OAM#\d+ tile=\$([0-9a-f]{2}) attr=\$([0-9a-f]{2}) (pal\d)(.*) Y=\s*(-?\d+) X=\s*(-?\d+)/);
    if (m && cur) cur.ents.push({ tile: parseInt(m[1], 16), attr: parseInt(m[2], 16), pal: +m[3][3], H: / H/.test(m[4]), V: / V/.test(m[4]), y: +m[5], x: +m[6] });
  }
  return out.filter(f => f.ents.length && f.bw);
}
function composite(ents) {                       // → {W,H,grid[y][x]=像素值|null, conflicts}
  const X0 = Math.min(...ents.map(e => e.x)), Y0 = Math.min(...ents.map(e => e.y));
  const W = Math.max(...ents.map(e => e.x)) + 8 - X0, H = Math.max(...ents.map(e => e.y)) + 8 - Y0;
  const grid = Array.from({ length: H }, () => Array(W).fill(null)); let conflicts = 0;
  const byOam = ents.slice().sort((a, b) => a.seq - b.seq);
  for (const e of byOam.slice().reverse()) {     // NES：OAM 序号小者优先 ⇒ 逆序绘制，低序号最后落笔
    let rows = tileRows(e.tile);
    if (e.V) rows = rows.slice().reverse();
    if (e.H) rows = rows.map(r => r.slice().reverse());
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
      const v = rows[y][x]; if (!v) continue;
      const py = e.y - Y0 + y, px = e.x - X0 + x;
      if (grid[py][px] !== null && grid[py][px] !== v) conflicts++;
      grid[py][px] = v;
    }
  }
  return { W, H, grid, conflicts };
}
function mirrorGrid(c) { return { W: c.W, H: c.H, grid: c.grid.map(r => r.slice().reverse()), conflicts: c.conflicts }; }
function gridEq(a, b) { if (a.W !== b.W || a.H !== b.H) return false; for (let y = 0; y < a.H; y++) for (let x = 0; x < a.W; x++) if ((a.grid[y][x] || 0) !== (b.grid[y][x] || 0)) return false; return true; }
function orientMain() {
  const slot = +arg("slot", 0), tl = arg("tl");
  console.log(`# orient：slot=${slot} tl=${tl}`);
  const rows = orientTl(tl, slot), g = orientGroups(rows);
  const bc = {}; for (const r of rows) bc[r.br] = (bc[r.br] || 0) + 1;
  console.log(`# A 集合层：装载帧=${rows.length} 分支帧数=${JSON.stringify(bc)} 相位键组=${g.size}`);
  const both = [...g].filter(([, o]) => o.noH.size && o.allH.size);
  const ident = both.filter(([, o]) => [...o.noH].some(x => o.allH.has(x)));
  const diff = both.filter(([, o]) => ![...o.noH].some(x => o.allH.has(x))).map(([k]) => k);
  console.log(`#   两支都有样本的组=${both.length}  其中 tile 多重集相同=${ident.length}  不同=${diff.length}${diff.length ? " ⇒ " + diff.join(" ") : ""}`);
  console.log(`#   判定：同一姿态两支**共用同一批 tile**＝${ident.length === both.length && both.length > 0 ? "成立" : "不成立"}（${ident.length}/${both.length}）`);
  /* C1 负对照：两支配到不同键上 */
  const keys = [...g.keys()].sort(); let ctrl = 0, ctrlBoth = 0;
  for (let i = 0; i < keys.length; i++) {
    const a = g.get(keys[i]), b = g.get(keys[(i + 1) % keys.length]);
    if (a.noH.size && b.allH.size) { ctrlBoth++; if ([...a.noH].some(x => b.allH.has(x))) ctrl++; }
  }
  console.log(`# C1 负对照（noH 支配到**下一个**键的 allH 支）：可配组=${ctrlBoth} 其中仍"相同"=${ctrl} ⇒ 判据非恒真（相同数应远小于 ${both.length}）`);
  /* C2 突变：每组从 allH 支抹掉一枚 */
  let mut = 0, caught = 0;
  for (const [k, o] of both) {
    const a = [...o.noH][0].split(","), b = [...o.allH][0].split(","); b.splice(0, 1);
    mut++; if (a.sort().join(",") !== b.sort().join(",")) caught++;
  }
  console.log(`# C2 突变（allH 支抹掉一枚 tile）：组=${mut} 判据变红=${caught}`);
  /* B 画面层 */
  const dumps = (arg("seq") || "").split(",").filter(x => x);
  let pairs = 0, mirrorOK = 0, swapT = 0, swapV = 0, conflictsTotal = 0; const seen = new Set(); const red = [];
  for (const dp of dumps) {
    const frames = seqFrames(dp), by = new Map();
    for (const f of frames) {
      f.ms = f.ents.map(e => e.tile.toString(16).padStart(2, "0")).sort().join(",");
      f.br = f.ents.every(e => e.H) ? "allH" : (f.ents.every(e => !e.H) ? "noH" : "partH");
      const k = f.rt + "|" + f.bw + "x" + f.bh; (by.get(k) || by.set(k, []).get(k)).push(f);
    }
    for (const [k, v] of by) {
      const a = v.find(x => x.br === "noH"), b = v.find(x => x.br === "allH");
      if (!a || !b || a.ms !== b.ms || seen.has(k + a.ms)) continue; seen.add(k + a.ms);
      pairs++;
      for (const f of [a, b]) for (let i = 0; i < f.ents.length; i++) f.ents[i].seq = i;
      const ca = composite(a.ents), cbm = mirrorGrid(composite(b.ents));
      conflictsTotal += ca.conflicts + cbm.conflicts;
      if (gridEq(ca, cbm)) mirrorOK++; else red.push(`${k}(f${a.f} vs f${b.f})`);
      for (const ea of a.ents) { const eb = b.ents.find(z => z.tile === ea.tile); if (!eb) continue; const ra = ea.x - Math.min(...a.ents.map(z => z.x)), rb = eb.x - Math.min(...b.ents.map(z => z.x)); if (ra + rb === ca.W - 8) swapT++; else swapV++; }
    }
  }
  console.log(`# B 画面层〔seq 件=${dumps.length}〕：同姿态反支样本对=${pairs} 合成图互为水平镜像=${mirrorOK} 不镜像=${red.length}${red.length ? " ⇒ " + red.join(" ") : ""}`);
  console.log(`#   同名枚列位互换（relX_A+relX_B==bboxW-8）：成立=${swapT} 不成立=${swapV}；两幅合成图内的不透明重叠异值像素=${conflictsTotal}（0 ⇒ 优先级顺序不影响本判据）`);
  console.log(`#   注：不镜像的对≠"两族 tile"，也可能是 bbox 对称性不足（bbox 取的是可见枚包络，枚位不总是居中对齐）`);
  /* C3 突变：合成层换一枚位图 */
  let c3 = 0, c3red = 0;
  for (const dp of dumps) {
    const frames = seqFrames(dp), by = new Map();
    for (const f of frames) {
      f.ms = f.ents.map(e => e.tile.toString(16).padStart(2, "0")).sort().join(",");
      f.br = f.ents.every(e => e.H) ? "allH" : (f.ents.every(e => !e.H) ? "noH" : "partH");
      const k = f.rt + "|" + f.bw + "x" + f.bh; (by.get(k) || by.set(k, []).get(k)).push(f);
    }
    for (const [, v] of by) {
      const a = v.find(x => x.br === "noH"), b = v.find(x => x.br === "allH");
      if (!a || !b || a.ms !== b.ms) continue; c3++;
      for (const f of [a, b]) for (let i = 0; i < f.ents.length; i++) f.ents[i].seq = i;
      const b2 = b.ents.map((e, i) => i === 0 ? { ...e, tile: (e.tile + 1) & 0x7f } : e);
      if (!gridEq(composite(a.ents), mirrorGrid(composite(b2)))) c3red++;
    }
  }
  console.log(`# C3 突变（B 层把一枚换成相邻 tile 位图）：对=${c3} 判据变红=${c3red}`);
  const show = +arg("show", 0);
  if (show) {
    let n = 0;
    for (const dp of dumps) {
      const frames = seqFrames(dp), by = new Map();
      for (const f of frames) {
        f.ms = f.ents.map(e => e.tile.toString(16).padStart(2, "0")).sort().join(",");
        f.br = f.ents.every(e => e.H) ? "allH" : (f.ents.every(e => !e.H) ? "noH" : "partH");
        const k = f.rt + "|" + f.bw + "x" + f.bh; (by.get(k) || by.set(k, []).get(k)).push(f);
      }
      for (const [k, v] of by) {
        const a = v.find(x => x.br === "noH"), b = v.find(x => x.br === "allH");
        if (!a || !b || a.ms !== b.ms) continue;
        for (const f of [a, b]) for (let i = 0; i < f.ents.length; i++) f.ents[i].seq = i;
        const ca = composite(a.ents), cb = composite(b.ents);
        console.log(`\n# 对照 ${k}：左=noH 帧 f${a.f}，右=allH 帧 f${b.f}（右图已按 attr bit7 逐枚翻＋游戏换位后重画）`);
        for (let y = 0; y < Math.max(ca.H, cb.H); y++) {
          const ra = (ca.grid[y] || []).map(c => c ? CH[c] : " ").join("").padEnd(ca.W, " ");
          const rb = (cb.grid[y] || []).map(c => c ? CH[c] : " ").join("").padEnd(cb.W, " ");
          console.log(String(y).padStart(3) + " " + ra + "   | " + rb);
        }
        if (++n >= show) process.exit(0);
      }
    }
  }
}
/* mode=draft：把给定 tile 清单的 CHR 位图 4 枚一组并排打印（画皮肤前看原版轮廓用） */
function draftMain() {
  const list = (arg("tiles", "") || "").split(/[\s,]+/).filter(x => x).map(x => x.replace(/^\$/, ""));
  for (let i = 0; i < list.length; i += 4) {
    const grp = list.slice(i, i + 4);
    console.log(grp.map(t => ("$" + t + "@0x" + tileOff(parseInt(t, 16)).toString(16).slice(-3) + " ").padEnd(12, " ")).join(" | "));
    for (let y = 0; y < 8; y++) console.log(grp.map(t => tileRows(parseInt(t, 16))[y].map(v => CH[v]).join("")).join("  |  "));
    console.log("");
  }
}
/* ★勘正（P-Z3）：seqFrames/frameBlock 的 Y/X 捕获原写 `Y=(-?\d+)`，**接不住量具按 3 字符右对齐打出的
 *   `Y= 99`**（Y 或 X < 100 的枚被静默丢弃）⇒ walk 窗每帧少 4 枚头/身枚、hit 窗只剩 1 枚。
 *   现改 `Y=\s*(-?\d+)`，并新增 checkSeq()：解析出的枚数必须等于读数件自报的「枚数=N」，
 *   不等就报错——把"静默截断"变成"当场变红"。*/
function checkSeq(dumpPath) {
  const bad = [];
  for (const f of seqFrames(dumpPath)) if (f.nDeclared !== null && f.nDeclared !== f.ents.length) bad.push(`f${f.f}: 解析 ${f.ents.length} ≠ 件内声明 ${f.nDeclared}`);
  return bad;
}
module.exports = { ROM, CHR0, tileOff, tileBytes, tileRows, seqFrames, composite, frameBlock, chrMap, checkSeq };
if (require.main === module) {                  // 被 require 时只导出工具函数，不跑模式
  if (arg("mode") === "orient") orientMain();
  else if (arg("mode") === "draft") draftMain();
  else if (arg("tiles")) tilesMain();
  else frameMain();
}
