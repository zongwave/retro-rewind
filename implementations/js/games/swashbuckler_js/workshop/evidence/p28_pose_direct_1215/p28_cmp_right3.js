// p28_cmp_right3.js — P28 pose 直查修复的 golden 逐像素对拍（右低位生物 pose=0x20）
// 结论（2026-12-15 实测，三档）：
//   [FIXED]       JS f12-state(pose=0x20,pos 钳位 0x1e) vs golden f0013_p20  -> 0/8192   修复正确
//   [OLD-BUG]     sheet[pose & 0x1F] 反事实（pose 0x20 被拆成 sheet[0]）      -> 104/8192 证明原 bug 真实、修复必需
//   [unclamped]   pos 原始 0x20 未钳位                                        -> 89/8192  钳位($0B43 上界 $1E)是独立的必要组合项
// golden 由 p28_forge_r.ts（FORGE_DRAW=12, RPOSE=0x20, pos=0x20）抓 archive crack.dsk 实时渲染
// （$0B43 物理钳位会在抓帧前把 pos 钳回 $1E，故对拍侧也按 $1E 复现）。
// 用法：cd 本目录 && node p28_cmp_right3.js（读 ../../../../js/game.js 与 ../../../../gen/sprites.gen.js，
//       golden=p28_forge_r_hr/f0013_p20.p1.bin + trace=p28_forge_r_trace.json）
"use strict";
const path = require("path"), fs = require("fs");
const ROOT = path.join(__dirname, "..", "..", "..");   // swashbuckler_js/
const b64 = s => new Uint8Array(Buffer.from(s, "base64"));
const sheet = require(path.join(ROOT, "gen", "sprites.gen.js")).poses.map(q => ({ p:q.p, xoff:q.xoff, wb:q.wb, row0:q.row0, rows:q.rows, on:q.on, bytes:b64(q.b64) }));
const t = JSON.parse(fs.readFileSync(path.join(__dirname, "p28_forge_r_trace.json"), "utf8"));

function renderState(state){
  const w = require(path.join(ROOT, "js", "game.js")).makeWorld(1);
  Object.assign(w.z, {
    $E8: state.E8, $ED: state.ED, $00E9: state.E9, $08DE: state.RDE, $08D0: state.R08,
    $09CD: state.CD, $09D1: state.L9, $08D1: state.L08, $09CE: state.RCE, $09D2: state.R09,
    $08D2: state.R08b, $09CF: state.LCF, $09D3: state.L09b, $08D3: state.L08b,
  });
  return require(path.join(ROOT, "js", "game.js")).renderHires(w);   // 已修代码 = sheet[pose] 直查
}
function cmp(a,b){ let d=0, fi=-1; for(let i=0;i<8192;i++) if(a[i]!==b[i]){ d++; if(fi<0) fi=i; } return {d,fi}; }

const gold = fs.readFileSync(path.join(__dirname, "p28_forge_r_hr", "f0013_p20.p1.bin"));

// 1) FIXED：f12 状态，pos 钳位到 $0B43 上界 $1E（golden 物理钳位同值）
const s12 = Object.assign({}, t[12], { R08b: 0x1e });
const r  = cmp(renderState(s12), gold);
console.log("[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 :", r.d+"/8192 firstIdx="+r.fi);
if (r.d !== 0) { console.error("FAIL: FIXED 档必须 0/8192"); process.exit(1); }

// 2) OLD-BUG 反事实：sheet[pose & 0x1F] => pose 0x20 被误拆成 sheet[0]（玩家 idle 姿）
function renderOldBug(state){
  const hb = require(path.join(ROOT, "gen", "hires_bg.gen.js"));
  const buf = new Uint8Array(Buffer.from(Buffer.from(hb.b64, "base64")));
  const blit = (pose,pos) => {
    pose &= 0x1F;                       // OLD BUG
    const q = sheet[pose]; if(!q||!q.rows) return;
    const c0 = pos - q.xoff;
    for(let rq=0; rq<q.rows; rq++){ const y = q.row0 + rq; if(y<0||y>=192) continue;
      const base = (y&7)*0x400 + ((y>>3)&7)*0x80 + ((y>>6)&7)*0x28;
      for(let b=0; b<q.wb; b++){ const byte = q.bytes[rq*q.wb+b]; if(!byte) continue;
        const c = c0+b; if(c<0||c>=40) continue; buf[base+c] |= byte; }}
  };
  blit(state.E8, state.ED);
  if(state.E9&0x80) blit(state.RDE, state.R08);
  if(state.CD&0x80) blit(state.L9,  state.L08);
  if(state.RCE&0x80) blit(state.R09, state.R08b);
  if(state.LCF&0x80) blit(state.L09b, state.L08b);
  return buf;
}
const ro = cmp(renderOldBug(s12), gold);
console.log("[OLD-BUG &0x1F] JS f12-state vs f0013_p20 :", ro.d+"/8192 firstIdx="+ro.fi, "(expect large => 证明修复必需)");
if (ro.d < 50) { console.error("FAIL: OLD-BUG 档应显著失配（才能证明 bug 真实）"); process.exit(1); }

// 3) raw pos=0x20 未钳位（预期失配：钳位是独立的必要组合项）
const rw = cmp(renderState(t[12]), gold);
console.log("[unclamped pos=0x20] JS f12-state vs f0013_p20 :", rw.d+"/8192", "(0<d<200 预期：钳位缺口的量级)");

console.log("PASS  P28 pose 直查对拍：FIXED=0/8192，OLD-BUG="+ro.d+"/8192 证明修复必需");
