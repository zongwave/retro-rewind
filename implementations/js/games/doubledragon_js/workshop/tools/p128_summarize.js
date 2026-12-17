"use strict";
/* P5b128 汇总：把六带 p5b128_w_*.json 汇成账本表（表不手抄，全部在件上现算）。零规则。
 * 用法: node tools/p128_summarize.js <目录>   （markdown 打到 stdout） */
const fs=require("fs"),path=require("path");
const D=process.argv[2]||"/tmp/p128run";
const BANDS=["play1","advL4","play_l12","L06","bossinj","fuzz_long"];
const rd=(b)=>{const p=path.join(D,"p5b128_w_"+b+".json");return fs.existsSync(p)?JSON.parse(fs.readFileSync(p,"utf8")):null;};
const hh=(o)=>Object.entries(o||{}).sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0])).map(([k,v])=>k+":"+v).join(" ");
let allFail=0,totalEnt=0;
console.log("## 每带主读数\n");
console.log("| 带 | 窗口 | boots(窗内) | pokeSync | 门入口 | 写笔数($0422/$0379) | NA | 站点数 | episodes($0422/$0379) | 恒等式 |");
console.log("|---|---|---|---|---|---|---|---|---|---|");
for(const b of BANDS){ const d=rd(b); if(!d){console.log("| "+b+" | (缺件) | | | | | | | | |"); continue;}
  const rows422=d.rows.filter(r=>r.cell==="$0422").length, rows379=d.rows.filter(r=>r.cell==="$0379").length;
  const tot=d.totals||{};
  const fails=(d.identities_fail||[]).map(f=>f.id); allFail+=fails.length; totalEnt+=tot.gate_ent||0;
  console.log("| `"+b+"` | "+JSON.stringify(d.window)+" | "+(d.bootsInWindow||[]).length+"/"+d.boots+" | "+d.pokeSync+" | "+(tot.gate_ent||0)+" | "+rows422+"/"+rows379+" | "+d.na+" | "+d.sites.length+" | "+d.episodes.length+"/"+d.episodes0379.length+" | "+(fails.length?("**红:** "+fails.join(",")):"全绿")+" |"); }
console.log("\n※ 写笔数按 rows 前 400 行样本计（ROWS_N 才是全量），全量与分格数：\n");
console.log("| 带 | ROWS_N(全写笔) | cell_post $0422 | cell_post $0379 | frame_end $0422 | frame_end $0379 | 门入口 mode 值域 |");
console.log("|---|---|---|---|---|---|---|");
for(const b of BANDS){ const d=rd(b); if(!d)continue;
  const sumH=(o)=>Object.values(o||{}).reduce((a,v)=>a+v,0);
  const rowsN=(d.rowsFullN!==undefined)?d.rowsFullN:(sumH(d.hist["cell_post_$0422"])+sumH(d.hist["cell_post_$0379"]));
  console.log("| `"+b+"` | "+rowsN+" | "+hh(d.hist["cell_post_$0422"])+" | "+hh(d.hist["cell_post_$0379"])+" | "+hh(d.hist["frame_end_$0422"])+" | "+hh(d.hist["frame_end_$0379"])+" | "+hh(d.hist["gate_ent_mode"])+" |"); }
console.log("\n## 站点表（逐带钉，不并集）\n");
for(const b of BANDS){ const d=rd(b); if(!d)continue;
  console.log("### "+b+"\n");
  if(!d.sites.length){console.log("（窗内无写）\n");continue;}
  console.log("| 站点 | 指令 | 例程 | 笔数 | same | rmw | post 值分布 |");
  console.log("|---|---|---|---|---|---|---|");
  for(const s of d.sites) console.log("| `"+s.ip+"` | `"+s.txt+"` | "+(s.rout||"(未在册)")+" | "+s.n+" | "+s.same+" | "+s.rmw+" | "+hh(s.vals)+" |");
  console.log(""); }
console.log("## episodes（$0422 值==6 段；init 来源标注）\n");
for(const b of BANDS){ const d=rd(b); if(!d)continue;
  console.log("### "+b+"  boots@"+JSON.stringify(d.bootsInWindow)+"\n");
  if(!d.episodes.length){console.log("（无段）\n");continue;}
  console.log("| e | 起 | 止 | init | closed_by | 首笔 |");
  console.log("|---|---|---|---|---|---|");
  for(const e of d.episodes) console.log("| "+e.e+" | f"+e.from+" | "+(e.to===null?"带尾未收":"f"+e.to)+" | "+e.init+" | "+(e.closed_by||"-")+" | "+(e.init==="write"?("`"+(e.init_pre)+"→"+e.init_post+"` @"+(e.init_txt||e.init_ip)):"-")+" |");
  console.log(""); }
console.log("合计：恒等式红点 = "+allFail+"，门入口合计 = "+totalEnt);
