// p30_cmp_pages.js — D-move 过渡帧"双缓冲页模型"①真机双页 ②JS↔golden 1:1 ③旧单页反证（2026-12-16）
// 根因（P30）：$0A8F 每帧把 5 个 actor 的 blit 交替画进 PAGE1/PAGE2（probe_blit：偶帧→PAGE1 #$20、
//   奇帧→PAGE2 #$40），golden 只抓可见页 PAGE1 ⇒ 画 PAGE2 的帧对 PAGE1 不可见，PAGE1 保留上一可见
//   内容（idle、idle、mov、mov、stable… 两个连续边界重复同一内容）。
//   旧单页 renderHires 把过渡姿态(pose09)画进"可见页"，产出 = 真机 PAGE2 背面内容 788eebe7… —— 离任一
//   golden 最小 37 字节 = P30 洞。修复：renderHires 在 world 上维护双缓冲（w.hires.par/p1，见 js/game.js）。
// 断言：
//   [1 DUAL-PAGE]   真机 PAGE2 f2 == 788eebe7…（过渡 pose09 画进不可见背页）；PAGE1 f2 == golden f2
//                   （可见页在过渡帧保持 idle）——两个 pin 均来自 dump_1700.ts 落盘 .bin 的 sha256。
//   [2 FIXED-1:1]   修复后 JS dfN ↔ golden fN（N=1..11）逐帧 0/8192（含 f2/f4 stale 重复帧，全量 1:1）——主证。
//   [3 OLD-BUG]     旧单页模型（每帧重置 hires 直接画）df2 输出 == PAGE2 f2（788eebe7…），离任一 golden
//                   最小 37 字节，且 df4 已提前出现 stable(a85f6d67)（lag-1 症状）——复现 P30 洞并证明修复必需。
// 注意：dump_1700.ts 的 JSON p1sha/p2sha 是 FNV-1a 不可信（dce29388 实为 788eebe7…），一切以落盘 .bin 的 sha256 为准。
// 用法：cd 本目录 && node p30_cmp_pages.js（读 ../../../js/game.js 与 ../../../workshop/evidence/p25_renderhires_1215/golden/）
"use strict";
const path = require("path"), fs = require("fs"), crypto = require("crypto");
const ROOT = path.join(__dirname, "..", "..", "..");            // swashbuckler_js/
const game = require(path.join(ROOT, "js", "game.js"));
const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const GOLD = path.join(ROOT, "workshop", "evidence", "p25_renderhires_1215", "golden");
const diff = (a,b) => { let n=0; for(let i=0;i<8192;i++) if(a[i]!==b[i]) n++; return n; };

// ---- 真机双页 pin（dump_1700.ts --frames 14 --out /tmp/p30_1700 落盘 .bin 的 sha256；PAGE1=$2000 PAGE2=$4000）----
const PIN = {
  P1F2: "e6f653603cf3dd0c8d076322186bb17f3a2c53430fb6bf58a663f9e88e68e983", // real PAGE1 f2 == golden f2 (idle, 过渡帧画背页 → 可见页未变)
  P2F2: "788eebe7a15b7a86925b3ffdced8c30925d7dce16a59e7722cf398246f736607", // real PAGE2 f2 == 过渡 pose09 背面内容（旧 JS 画进可见页的那个值！）
  P1F3: "b42f7ba108386ee9e25a504219d2c1a069bba48b0588fedbf517dc3f18853d34", // real PAGE1 f3 == golden f3 (mov 首显)
};

// ---- D-move 轨迹：tickD=2 在第 2 tick 注入 D 键，逐 $0A8F 帧抓 renderHires ----
function runD(nFrames, legacy){
  const w = game.makeWorld(11); w.input.key = "N"; game.tick(w);
  w.anyPress = true; game.tick(w); w.cycles = 0; w.wait = 0;
  const rec = [];
  w.onFrame = (ww, df) => {
    if (legacy) ww.hires = { par: 0, p1: null };   // 旧单页模型：每帧重画、无 stale 页缓冲
    rec.push({ df, hr: game.renderHires(ww) });
  };
  let t = 0;
  while (rec.length < nFrames) { if (t + 1 === 2) w.keyQueue.push(game.KEYMAP.D); game.step(w, ""); t++; }
  return rec;
}

let FAIL = 0;
const ok = (b, m) => { console.log((b ? "  OK  " : "  FAIL ") + m); if (!b) FAIL++; };

// ---------- [1] 真机双页 pin ----------
const G = n => fs.readFileSync(path.join(GOLD, n));
const g1 = G("dv_hires_f02.bin"), g3 = G("dv_hires_f03.bin");
console.log("\n[1 DUAL-PAGE] 真机双页 sha256 pin（dump_1700 落盘 .bin）");
console.log("  real PAGE1 f2 = " + PIN.P1F2);
console.log("  real PAGE2 f2 = " + PIN.P2F2 + "  ← 过渡 pose09 画进不可见背页");
console.log("  real PAGE1 f3 = " + PIN.P1F3);
ok(PIN.P1F2 === sha(g1), "PAGE1 f2 pin == golden f2（可见页过渡帧保持 idle e6f65360…）");
ok(PIN.P1F3 === sha(g3), "PAGE1 f3 pin == golden f3（mov 首显 b42f7ba1…）");
ok(/^788eebe7/.test(PIN.P2F2), "PAGE2 f2 以 788eebe7 开头（=pose09 背面内容，区别于任一 golden）");

// ---------- [2] 修复后 JS dfN ↔ golden fN 1:1 全量（N=1..11）----------
const rec = runD(11, false);
console.log("\n[2 FIXED-1:1] JS dfN ↔ golden fN（N=1..11）逐帧 0/8192");
let p2ok = true, p3ok = true;
for (let n = 1; n <= 11; n++) {
  const f = "dv_hires_f" + String(n).padStart(2, "0") + ".bin";
  const gf = G(f);
  const d = diff(rec[n - 1].hr, gf);
  const same = d === 0 && sha(rec[n - 1].hr) === sha(gf);
  if (!same) p2ok = false;
  const tag = (n === 2 || n === 4) ? " ← stale 重复帧" : "";
  console.log(`  df${String(n).padStart(2,'0')} <-> f${String(n).padStart(2,'0')}: diff=${d}/8192 ${same ? "PASS" : "FAIL"}${tag}`);
}
ok(p2ok, "JS dfN ↔ golden fN 全量 1:1 → 0/8192（含 f2/f4 去重「伪影」帧，P26 lag-1 口径收口）");
// 交叉：PAGE2 f2 pin == 本修复在 df2 实际画出的"背页"内容（renderHires 不返回，但可由 [3] legacy 复现）

// ---------- [3] 旧单页反证：复现 P30 洞 ----------
const leg = runD(5, true);
const h2 = sha(leg[1].hr), h4 = sha(leg[3].hr);
let best = 1e9;
for (let f = 1; f < 12; f++) { const ds = diff(leg[1].hr, G("dv_hires_f" + String(f).padStart(2, "0") + ".bin")); if (ds < best) best = ds; }
console.log("\n[3 OLD-BUG] 旧单页模型（每帧重画）vs 真机/ golden");
ok(h2 === PIN.P2F2, "legacy df2 输出 == 真机 PAGE2 f2（788eebe7…，字节级命中背面内容）");
console.log("  legacy df2 sha   = " + h2 + " (PAGE2 pin: " + PIN.P2F2 + ")");
console.log("  legacy df2 离任一 golden 最小 diff = " + best + "/8192（P30 洞：37）");
ok(best === 37, "legacy df2 相对任一 golden 最小 37 字节（复现 P30 洞量级）");
console.log("  legacy df4 sha   = " + h4.slice(0,16) + "…（=stable a85f6d67，比 golden 提前一帧出现 → lag-1 症状）");
ok(/^a85f6d67/.test(h4), "legacy df4 已印刷 stable 内容（旧模型一帧超前，正是 P26 需 lag-1 口径的原因）");
// staleness 反向确认：fixed df2 必须复读上一帧（PAGE1 保持 idle），不可含 pose09 像素
const sto2 = sha(rec[1].hr);
ok(sto2 === PIN.P1F2, "fixed df2 返回 stale PAGE1（== golden f2 == 真机 PAGE1 f2），干净复读");

console.log(FAIL === 0 ?
  "\nPASS  P30 双缓冲页模型：真机双页 pin 命中 + JS↔golden 1:1 全量 0/8192 + 旧单页 37 字节洞复现（修复必需）" :
  "\nFAIL  " + FAIL + " 条断言未过");
process.exit(FAIL === 0 ? 0 : 1);
