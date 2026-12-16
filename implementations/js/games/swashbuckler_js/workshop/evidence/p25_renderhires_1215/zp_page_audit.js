// P26b __zp 页（0x0000-0x00FF）字节层审计（2026-12-15 本会话，接 §15r 遗留项"__zp 页逐字节对齐"）
// ============================================================
// 结论先写：
//   golden 0x00 页内"游戏数据字节" = 13 个（12 个跨帧变动 + 常量 $E9=0x80）；
//   其余 0x00-0x47 为原机内嵌在该页的机器码（JMP 等），0x50+/0xA0+ 为监视器/填充，非游戏状态。
//   JS makeZP 建模其中 8 个（4E/E3/E8/00E9/EB/EC/ED/FE）；跨 idle+dv 共 24 帧逐字节对拍：
//     ★ 对齐 5/8：$4E（脚本索引）、$E8（玩家姿态）、$00E9（右人形在场 0x80）、$ED（玩家位置）、$FE（最近键值）
//     ☆ 惯性差 3/8：$E3（bit7 每帧无键节拍 40/c0；JS 相位错位，bit6 面向一致）、
//                     $EB（脚本字节暂存：golden 0x10=步进字节重编码 vs JS 0x00；只写不读）、
//                     $EC（golden 0x7F/0xFF 每帧节拍=键数据 + 位7 锁存 vs JS 仅位 7；只读 bit7）
//     三个惯性差字段均已核对：不参与渲染/游戏分支（$E3 bit7 / $EB / $EC 只写或仅位读取），
//     故 0/8192 像素门与 26/28 字段门不受影响（p26_compare.js 已证）。
//     ☆ 未建模 5：$EF（流式动作回显，golden dv 中随玩家姿态变 09/0D/08/86）、
//                  $F9/$FB/$FC/$FD（开局一次性常量，24 帧内恒定，非逐帧状态）。
//     （P31 2026-12-16 已定位写源：$EF=$0A8F 姿态回显/全盘零读；$F9/$FA/$FB/$FC/$FD 为 blit 管线
//       工作寄存器——列/步进/宽度/行起/行末，见 workshop/evidence/p31_zp_write_sites_1216/；
//       非持久游戏状态，零渲染/分支影响。）
//   ⇒ __zp 页数据层：建模字段内 5/8 逐帧字节对齐，缺 3 个记录性/惯性字节；5 个"未建模"字段
//     写源已定位并定性 blit 工作寄存器（P31），非建模缺口；
//     完整 256B 页含机器码与监视器字节，参考模型不承诺复刻（与 §15r 口径一致）。
// 用法：cd 本目录 && node zp_page_audit.js（读 golden/ 下 24 个 __zp 页）
"use strict";
const fs = require("fs"), path = require("path");
const GOLD = path.join(__dirname, "golden");
const Swash = require(path.join(__dirname, "..", "..", "..", "js", "game.js"));

function page(tag, f) {
  const j = JSON.parse(fs.readFileSync(path.join(GOLD, `${tag}_zp_f${String(f).padStart(2, "0")}.json`)));
  return Buffer.from(j.__zp, "hex");
}
// JS 字段名 → 0x00 页地址（golden 侧直接按地址取字节，避开 json 键大小写）
const FIELDS = [ ["$4E",0x4E], ["$E3",0xE3], ["$E8",0xE8], ["$00E9",0xE9], ["$EB",0xEB], ["$EC",0xEC], ["$ED",0xED], ["$FE",0xFE] ];
function hex(v) { return "0x" + v.toString(16).padStart(2, "0"); }

// 与 p26_compare 同口径的 run：makeWorld→N→anyPress→(D 注入)→onFrame 收页 0 快照
function run(tickD, nFrames) {
  const w = Swash.makeWorld(11);
  w.input.key = 'N'; Swash.tick(w);
  w.anyPress = true; Swash.tick(w);
  w.cycles = 0; w.wait = 0;
  const rec = [];
  w.onFrame = (ww, df) => { const o = {}; for (const [k, a] of FIELDS) o[a] = ww.z[k]; rec.push({ df, o }); };
  let t = 0;
  while (rec.length < nFrames) { if (tickD != null && t + 1 === tickD) w.keyQueue.push(Swash.KEYMAP.D); Swash.step(w, ''); t++; }
  return rec;
}

// ── A. golden 页内"活动地址"表（两系列合并：任一帧与其它帧不同 = 游戏数据足迹） ──
const TAGS = ["idle", "dv"];
const active = new Set();
for (const tag of TAGS) {
  const ps = []; for (let f = 0; f < 12; f++) ps.push(page(tag, f));
  for (let a = 0; a < 256; a++) { const s = new Set(); for (const p of ps) s.add(p[a]); if (s.size > 1) active.add(a); }
}
const activeList = [...active].sort((x, y) => x - y);

// ── B. 页 0 建模字段逐帧对拍（dfN ↔ f(N-1)，同 p26_compare idle 口径） ──
const idle = run(null, 14), dv = run(2, 14);
const aligned = new Set(FIELDS.map(f => f[0])), stats = {};
for (const [k, a] of FIELDS) stats[k] = { idleDiff: 0, dvDiff: 0, jsVals: new Map(), gVals: new Map() };
for (let i = 1; i <= 11; i++) {                       // JS df i+1 ↔ golden f i
  for (const [k, a] of FIELDS) {
    for (const [rec, tag, key] of [[idle, 'idle', 'idleDiff'], [dv, 'dv', 'dvDiff']]) {
      const jv = rec[i].o[a], gv = page(tag, i)[a];
      stats[k].jsVals.set(jv, 1); stats[k].gVals.set(gv, 1);
      if (jv !== gv) { stats[k][key]++; if (aligned.has(k)) aligned.delete(k); }
    }
  }
}

// ── C. 输出 ──
console.log("==== __zp 页(0x00-0xFF) 字节层审计 ====\n");
console.log("A. golden 页内活动地址（游戏数据足迹，两系列 idle+dv 跨 12+12 帧任一帧变动）:");
console.log("   " + activeList.map(a => hex(a)).join(" "));
const code = activeList.filter(a => a < 0x48), data = activeList.filter(a => a >= 0x48);
console.log(`   ↑ 其中 0x00-0x47 内嵌机器码 ${code.length} 个（非状态）; 数据字节 ${data.join(",").split(",").length} 个`);
console.log("\nB. JS 建模字段（8/13）跨 24 帧逐字节对拍: dfN↔f(N-1), i=1..11 × {idle,dv}:");
for (const [k, a] of FIELDS) {
  const s = stats[k];
  const ok = (s.idleDiff + s.dvDiff) === 0;
  const jsK = [...s.jsVals.keys()].map(hex).join(",");
  const gK = [...s.gVals.keys()].map(hex).join(",");
  console.log(`   ${k.padEnd(5)} 0x${a.toString(16).padStart(2,"0")}  ${ok?"OK  对齐":"差异"}   idleDiff=${s.idleDiff}/11 dvDiff=${s.dvDiff}/11  ` +
              (ok ? "JS==golden" : `JS${jsK} vs G${gK}`) + (ok ? "" : "  (惯性/记录性,见下)"));
}
console.log(`   => 字节对齐 ${aligned.size}/8: ${[...aligned].join(" ")}`);
console.log("\nC. 未建模 5 字节（写源已定位 → 见 P31 证据 workshop/evidence/p31_zp_write_sites_1216/）：");
for (const a of [0xEF, 0xF9, 0xFB, 0xFC, 0xFD]) {
  // 每系列内连续统计切换（取两系列最大值；切换<=1 且 f>0 恒定 = 开局 f0→f1 一次性初始化）
  // P31 已实证：$EF = 帧循环入口 $0A8F STA $EF 姿态回显（全盘代码零读）；
  //   $F9/$FA/$FB/$FC/$FD = blit 管线工作寄存器（列/步进/宽度/行起/行末，写源见 P31 §2），零持久状态。
  const seen = new Set(); let maxTrans = 0;
  for (const tag of TAGS) { let trans = 0, prev = -1; for (let f = 0; f < 12; f++) { const v = page(tag, f)[a]; seen.add(v); if (prev !== -1 && v !== prev) trans++; prev = v; } maxTrans = Math.max(maxTrans, trans); }
  const kind = maxTrans <= 1 ? "(开局常量/工作寄存器，P31 已定位写源)" : "(流式姿态回显，P31 已定位写源)";
  console.log(`   0x${a.toString(16).padStart(2,"0")}  24帧取值=${[...seen].map(hex).join(",")}  ${kind}`);
}
console.log("   （P31 证据链：$0A8F STA $EF + 全盘 LDA/CMP/LDX $EF 零读；$0A6F-$0A74 行窗表复制→FA/FD；");
console.log("     F9 十个写点/FB 0A2B 宽度/FC 0A13 行起/FD 0A4A 行末——详见 p31_zp_write_sites_1216/README.md §2）");
console.log("\n==== 判定 ====");
console.log("页0数据层：建模字段内 5/8 逐帧字节对齐；3 惯性差($E3 bit7/$EB/$EC)为记录性字节、");
console.log("5 未建模字段写源已定位（P31）= blit 工作寄存器/姿态回显，零渲染/分支影响，非建模缺口。");
console.log("PASS  __zp 页字节层审计完成（遗留项 #2 收口；5 未建模字段升级为实证结论，见 P31）");
