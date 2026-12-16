// p29_cmp_facehug.js — 左低位生物贴脸（facehug）golden 逐像素对拍 e2e（2026-12-16）
// 接 §16u 预飞 + p29 README 就绪配方第 2 步：写 comparator → renderHires(f8..f10 元组) vs golden/fNNNN 逐字节 0/8192。
// 帧模型（同 P25/P28 纪律，§16u 已预飞）：poke 帧 f10 → 可见帧 dump 于 fr=11（页交换/帧号 lag 1）。
//   配对：trace f9  ↔  golden f0010（= idle golden e6f65360，左低位未 blit）
//         trace f10 ↔  golden f0011（左低位 LCF=0x80, pose 0x21, pos $0E=ED-2 贴脸  blit）
// 断言：
//   [1 FIXED]        renderHires(f10) == f0011.p1   → 0/8192（主证：左低位渲染路径逐像素命中）
//   [2 IDLE-PAIR]    renderHires(f9)  == f0010.p1   → 0/8192（副证：dump 通道忠实，全屏背景零漂移）
//   [3 DELTA-XMATCH] JS f10-f9 差集 ≡ golden f0011-f0010 差集（左低位 blit 恰好是唯一增量）
//   [4 OLD-BUG&0x1F] pose 0x21 被 &0x1F 拆成 sheet[0x01] → 必显著失配（证明 sheet[pose] 直查修复必需）
//   [5] 诚实口径：facehug 位 $0E < 左低位上界 $21（$0BFF-$0C08）⇒ [未钳位 pos] 在此位是 VACUOUS 空变异，不设伪证档
// 用法：cd 本目录 && node p29_cmp_facehug.js（读 ../../../js/game.js、trace_p28_forge.json、golden/
//       require 兜底会从 game.js 自动加载 ../../../gen/hires_bg.gen.js 作 HIRES_BG）
"use strict";
const path = require("path"), fs = require("fs");
const ROOT = path.join(__dirname, "..", "..", "..");          // swashbuckler_js/
const game = require(path.join(ROOT, "js", "game.js"));
const b64 = s => new Uint8Array(Buffer.from(s, "base64"));
const sheet = require(path.join(ROOT, "gen", "sprites.gen.js")).poses.map(q => ({ p:q.p, xoff:q.xoff, wb:q.wb, row0:q.row0, rows:q.rows, on:q.on, bytes:b64(q.b64) }));
const trace = JSON.parse(fs.readFileSync(path.join(__dirname, "trace_p28_forge.json"), "utf8"));
const G = n => fs.readFileSync(path.join(__dirname, "golden", n));
const crypto = require("crypto");
const sha = b => crypto.createHash("sha256").update(b).digest("hex").slice(0,16);

// 状态元组映射（与 p28_cmp_right3.renderState 同口径）→ renderHires
function renderState(t){
  const w = game.makeWorld(1);
  Object.assign(w.z, {
    $E8: t.E8, $ED: t.ED, $00E9: t.E9, $08DE: t.RDE, $08D0: t.R08,
    $09CD: t.CD, $09D1: t.L9, $08D1: t.L08, $09CE: t.RCE, $09D2: t.R09,
    $08D2: t.R08b, $09CF: t.LCF, $09D3: t.L09b, $08D3: t.L08b,
  });
  return game.renderHires(w);
}
// 反证档：pose 被 &0x1F 拆（OLD-BUG），其余与 renderHires 同口径
function renderMasked(t){
  const w = game.makeWorld(1);
  Object.assign(w.z, {
    $E8: t.E8, $ED: t.ED, $00E9: t.E9, $08DE: t.RDE, $08D0: t.R08,
    $09CD: t.CD, $09D1: t.L9, $08D1: t.L08, $09CE: t.RCE, $09D2: t.R09,
    $08D2: t.R08b, $09CF: t.LCF, $09D3: t.L09b, $08D3: t.L08b,
  });
  // 就地改 blit 的 pose 查找为 sheet[pose & 0x1F]（P28 修复前的旧口径）
  const buf = require(path.join(ROOT, "gen", "hires_bg.gen.js"));
  const hb = new Uint8Array(Buffer.from(buf.b64, "base64"));
  const blit = (pose,pos) => {
    pose &= 0x1F;
    const q = sheet[pose]; if(!q||!q.rows) return;
    const c0 = pos - q.xoff;
    for(let r=0;r<q.rows;r++){ const y=q.row0+r; if(y<0||y>=192) continue;
      const base=(y&7)*0x400+((y>>3)&7)*0x80+((y>>6)&7)*0x28;
      for(let b=0;b<q.wb;b++){ const byte=q.bytes[r*q.wb+b]; if(!byte) continue;
        const c=c0+b; if(c<0||c>=40) continue; hb[base+c]|=byte; }}
  };
  blit(w.z.$E8, w.z.$ED);
  if(w.z.$00E9&0x80) blit(w.z.$08DE, w.z.$08D0);
  if(w.z.$09CD&0x80) blit(w.z.$09D1, w.z.$08D1);
  if(w.z.$09CE&0x80) blit(w.z.$09D2, w.z.$08D2);
  if(w.z.$09CF&0x80) blit(w.z.$09D3, w.z.$08D3);
  return hb;
}
const diff = (a,b) => { let n=0,fi=-1; for(let i=0;i<8192;i++) if(a[i]!==b[i]){ n++; if(fi<0) fi=i; } return {n,fi}; };
// 差集落点（哪 256B 页/行组/列域），用于 [3] 与 §16u 定性（c14-19 × y112-123）对拍
function diffSet(a,b){ const s=[]; for(let i=0;i<8192;i++) if(a[i]!==b[i]) s.push(i); return s; }
// hiresOff(y,c)=(y&7)*0x400 + ((y>>3)&7)*0x80 + (y>>6)*0x28 + c（js/game.js:1048）。
// 页面线性文件偏移 i 只有经过该逆映射才是屏幕坐标；直接的位分解（i&39/(i>>6)&7/(i>>11)&7/(i>>14)）
// 因 0x400/0x80/0x28 非纯 2 次幂步长，得到的不是 (c,y)（历史欠标注，见 P32 README 注记）。
// 这里用全枚举反查表，得到字节级精确的屏幕 (y,c) 集合。
const INV = (() => { const m = new Array(8192).fill(null); for (let y=0;y<192;y++) for (let c=0;c<40;c++) m[(y&7)*0x400 + ((y>>3)&7)*0x80 + (y>>6)*0x28 + c] = [y,c]; return m; })();
function screenSet(ss){ const ys=new Set(), cs=new Set(); for (const i of ss) { const v = INV[i]; if (v) { ys.add(v[0]); cs.add(v[1]); } } return { ys:[...ys].sort((a,b)=>a-b), cs:[...cs].sort((a,b)=>a-b) }; }
function flatCols(ss){ const cs=new Set(); for(const i of ss) cs.add(i&39); return [...cs].sort((a,b)=>a-b); } // 仅作偏移分解展示，非屏幕列

const t9 = trace.find(x=>x.f===9), t10 = trace.find(x=>x.f===10);
const g0 = G("f0010.p1.bin"), g1 = G("f0011.p1.bin");
console.log("golden 钉值: f0010.p1 sha256="+sha(g0)+"  f0011.p1 sha256="+sha(g1));
let FAIL = 0;
const ok = (b,m)=>{ console.log((b?"  OK  ":"  FAIL")+m); if(!b) FAIL++; };

// [1] FIXED 主证
const js10 = renderState(t10);
const d1 = diff(js10, g1);
console.log("[1 FIXED] renderHires(f10 LCF=0x80 pose=0x21 pos=$0E) vs golden f0011.p1 : "+d1.n+"/8192 firstIdx="+d1.fi);
ok(d1.n===0, "FIXED 必须 0/8192");

// [2] idle 配对副证
const js9 = renderState(t9);
const d2 = diff(js9, g0);
console.log("[2 IDLE ] renderHires(f9 LCF=0x00) vs golden f0010.p1(=idle) : "+d2.n+"/8192 firstIdx="+d2.fi);
ok(d2.n===0, "IDLE 配对必须 0/8192（dump 通道忠实 + 背景零漂移）");

// [3] 增量交叉核对：JS f10-f9 差集 ≡ golden f0011-f0010 差集
const jsSet = diffSet(js10, js9), gSet = diffSet(g1, g0);
const jsOnly = jsSet.filter(i=>!gSet.includes(i)), gOnly = gSet.filter(i=>!jsSet.includes(i));
console.log("[3 DELTA] JS 差集="+jsSet.length+"  golden 差集="+gSet.length+"  JS-only="+jsOnly.length+"  golden-only="+gOnly.length);
ok(jsOnly.length===0 && gOnly.length===0, "JS 增量与 golden 增量像素集合完全一致");
const scr = screenSet(jsSet);
if (jsSet.length) {
  console.log("         文件偏移分解(非坐标): 偏移低6位域="+JSON.stringify(flatCols(jsSet))+"  偏移min/max=0x"+Math.min(...jsSet).toString(16)+"/0x"+Math.max(...jsSet).toString(16));
  console.log("         ★屏幕坐标(经 hiresOff 逆映射, page=1): 列 = ["+scr.cs.join(",")+"] 行 = ["+scr.ys.join(",")+"]");
}
ok(scr.cs.join(",")==="14,15,16,17,18,19" && scr.ys.join(",")===[112,113,114,115,116,117,118,119,120,121,122,123].join(","),
   "   差集像素屏幕坐标 == c14-19 × y112-123（与 §16u/README 口径一致，非文件偏移）");
console.log("         golden f0011 相对 idle 增删/改写 = 增 "+(gSet.filter(i=>g0[i]===0).length)+" / 删 "+(gSet.filter(i=>g1[i]===0).length)+" / 改写 "+(gSet.filter(i=>g0[i]!==0&&g1[i]!==0).length)+"（对照 §16u：34/0/11）");

// [4] OLD-BUG 反证档
const rb = diff(renderMasked(t10), g1);
console.log("[4 OLD-BUG &0x1F] pose 0x21→sheet[0x01] vs golden f0011.p1 : "+rb.n+"/8192 firstIdx="+rb.fi);
ok(rb.n > 50, "OLD-BUG 档应明显失配（>50）以证明 sheet[pose] 直查修复必需");

console.log(FAIL===0 ? "\nPASS  P29 左低位贴脸 golden e2e：FIXED 0/8192 + IDLE 配对 0/8192 + 增量全等 + OLD-BUG 反证成立" :
              "\nFAIL  "+FAIL+" 条断言未过");
process.exit(FAIL===0?0:1);
