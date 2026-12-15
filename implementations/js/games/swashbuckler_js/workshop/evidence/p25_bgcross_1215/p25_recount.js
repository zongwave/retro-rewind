// P25 判定：D-move 帧 310/8192 失配 —— 非线性重数（2026-12-15）
// 结论先写：hires 布局非线性下重清实体列后"跨 run 背景差异 = 0"（不是 310）。
// 310 全在实体带（y64-127）玩家 c17-23 + 右敌 c32-37，且 dv_f0 该带全 0（实机清页后、精灵 OR 前的首帧真实态）。
// 用法：cd 本目录 && node p25_recount.js   （读取同目录 hr.hires_f1.bin / dv.hires_f0.bin；也吃 /tmp 同名覆盖）
"use strict";
const fs = require("fs"), path = require("path");
const DIR = __dirname;
function load(n){ const p = fs.existsSync(path.join(DIR,n)) ? path.join(DIR,n) : "/tmp/"+n; return Uint8Array.from(fs.readFileSync(p)); }
const hi = load("hr.hires_f1.bin");   // idle run f1
const dv = load("dv.hires_f0.bin");   // D run f0
// 标准 HGR 页1 布局：off=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col, col∈0..39（7680 有效 + 512 空洞）
function off2yc(off){ for(let y=0;y<192;y++){ const base=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28; const col=off-base; if(col>=0&&col<40) return {y,col}; } return null; }
let raw=0,real=0,hole=0; const holes=[];
for(let o=0;o<8192;o++){ if(hi[o]!==dv[o]){ raw++; const m=off2yc(o); if(m) real++; else hole++; } }
for(let o=0;o<8192;o++) if(!off2yc(o)) holes.push(o);
console.log("[1] RAW diff="+raw+"  real(px)="+real+"  hole="+hole+"  (holes total="+holes.length+", hole non-zero any file="+holes.filter(h=>hi[h]||dv[h]).length+")");
// 非线性重清"实体列"（左人形 9-15 / 玩家 17-23 / 右敌 32-37）后数背景差异
function clearec(buf){ const b=Uint8Array.from(buf); for(let o=0;o<8192;o++){ const m=off2yc(o); if(m&&((m.col>=9&&m.col<=15)||(m.col>=17&&m.col<=23)||(m.col>=32&&m.col<=37))) b[o]=0; } return b; }
const bi=clearec(hi), bd=clearec(dv);
let bg=0; for(let o=0;o<8192;o++) if(bi[o]!==bd[o]) bg++;
console.log("[2] 非线性重清实体列后 背景差异 = "+bg+"/8192   (旧 bg_chk.js 线性掩列实际没清任何字节，310=原始全量差)");
// 310 差异的列 / y-行组分布 + 方向
const byCol={}, byG={}; let dirH=0,dirD=0;
for(let o=0;o<8192;o++){ if(hi[o]===dv[o]) continue; const m=off2yc(o); if(!m) continue;
  byCol[m.col]=(byCol[m.col]||0)+1; byG[(m.y>>3)]=(byG[(m.y>>3)]||0)+1;
  if(hi[o]&&!dv[o]) dirH++; else if(!hi[o]&&dv[o]) dirD++; }
console.log("[3] diff by col: "+Object.entries(byCol).sort((a,b)=>+a[0]-+b[0]).map(([c,n])=>'c'+c+'='+n).join(' ')+"   sum="+Object.values(byCol).reduce((a,b)=>a+b,0));
console.log("[4] diff by y/8-group(仅 g8-15, 即 y64-127 实体带): "+Object.entries(byG).sort((a,b)=>+a[0]-+b[0]).map(([g,n])=>'g'+g+'='+n).join(' '));
console.log("[5] 方向: idle 侧有值/ D 侧 0x00 = "+dirH+"   反向 = "+dirD+"   (310 全是 idle 有、D 无)");
let e={}; for(let o=0;o<8192;o++){ const m=off2yc(o); if(m&&m.y>=64&&m.y<128&&hi[o]) e.y64_127=(e.y64_127||0)+1; }
for(const [nm,b] of [['idle',hi],['D',dv]]){ let n=0; for(let o=0;o<8192;o++){const m=off2yc(o); if(m&&m.y>=64&&m.y<128&&b[o]) n++;} console.log("[6] "+nm+" 实体带(y64-127)非零="+n); }
console.log("[7] 左人形列区 c9-15 在实体带的差异="+ (()=>{let n=0;for(let o=0;o<8192;o++){const m=off2yc(o);if(m&&m.col>=9&&m.col<=15&&m.y>=64&&m.y<128&&hi[o]!==dv[o])n++;}return n;})()+"   (两 run 都不在该带画左人形 → 不参与 310)");
