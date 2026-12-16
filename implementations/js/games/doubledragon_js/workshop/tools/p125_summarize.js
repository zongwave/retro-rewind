"use strict";
/* P5b125 汇总器：六带零页窗读数表＋$9E38 入口时刻五格值域＋突变判红表。表由脚本现生成，账本不手抄。零规则。
 * 用法: node tools/p125_summarize.js --dir=/tmp/p125/run [--out=runs.json] [--md=表.md] */
const fs=require("fs"),path=require("path");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=arg("dir","/tmp/p125/run");
const bands=["play1","advL4","bossinj","2p","fuzz_long","play_l12"];
const muts=["blindchannel","stalelast","noindirect"];
const EXPECT={blindchannel:["I2_frame_change_unexplained"],stalelast:["I13_decision_reads_attributed","I15_frameend_attr_resolved"],
  noindirect:["I12_no_unresolved_writes"]};
/* P5b120/P5b122 已发表：同带决策点 $8318 计数（窗口见 w 列）——p125 整带跑按 ≥ 对照 */
const PUB8318={play1:{n:12,w:"0..6000"},advL4:{n:16,w:"2500..13700"},bossinj:{n:66,w:"23849..25849"},
  "2p":{n:53,w:"0..6000"},fuzz_long:{n:17,w:"0..6000"},play_l12:{n:11,w:"0..6000"}};
const ZPK=["$0019","$001a","$001b","$001c","$0023"];
const runs={},base={},mut={};
for(const t of bands.concat(muts)){ const f=path.join(DIR,"p5b125_b_"+t+".json"); const fm=path.join(DIR,"p5b125_m_"+t+".json");
  const p=fs.existsSync(f)?f:(fs.existsSync(fm)?fm:null); if(!p){runs[t]={missing:true};continue;}
  const d=JSON.parse(fs.readFileSync(p,"utf8")); runs[t]=d; (bands.includes(t)?base:mut)[t]=d; }
const domStr=(v)=>Object.entries(v).sort((a,b)=>parseInt(a[0],16)-parseInt(b[0],16)).map(([a,b])=>a+":"+b).join(" ");
const rows=bands.map(t=>{ const d=base[t]; if(!d||d.missing)return {band:t,missing:true};
  const dec=(d.hooks.find(h=>h.startsWith("R_8318"))||"").split("hits=")[1]|0;
  return {band:t,from:d.from,frames:d.frames,mode:d.mode,boots:d.boots,tape_sha:d.srcSha.slice(0,8),
    rows:d.rows,na:d.na,sites:d.active_sites,dec8318:dec,dec_unattr:d.decision_reads.unattributed,
    khits:d.k_entry.hits,kdom:d.k_entry.domain,changes:d.frame_changes,
    unexplained:d.unexplained_total,fail:d.identities_fail,
    top:d.sites.slice(0,15).map(s=>({site:s.site,txt:s.txt,rout:s.rout,n:s.n,same:s.same,cells:s.cells.join(",")}))};});
const checks=[];
for(const [k,exp] of Object.entries(EXPECT)){ const m=mut[k];
  checks.push({id:"M_mut_"+k,witness:"突变必须跑红预期恒等式",fail:m&&!m.missing?m.identities_fail:["(缺 run)"],
    expected_red:exp,same:!!m&&!m.missing&&m.identities_fail.length>0&&exp.every(e=>m.identities_fail.includes(e))}); }
for(const t of bands){ const d=base[t]; if(!d||d.missing)continue;
  checks.push({id:"B_base_"+t,witness:"基线带 identities_fail 为空",fail:d.identities_fail,same:d.identities_fail.length===0});
  checks.push({id:"K_probe_"+t,witness:"$9E38 入口探针有读数（挂钩非零，I17 已内建自洽）",got:d.k_entry.hits,same:d.k_entry.hits>0});
  checks.push({id:"N_na_"+t,witness:"未解析写＝0",got:d.na,same:d.na===0});
  checks.push({id:"U_unattr_"+t,witness:"决策点未归因＝0",got:d.decision_reads.unattributed,same:d.decision_reads.unattributed===0});
  const dec=(d.hooks.find(h=>h.startsWith("R_8318"))||"").split("hits=")[1]|0;
  const pub=PUB8318[t];
  if(pub) checks.push({id:"X_pub_"+t,witness:"本件决策点数 ≥ P5b120 已发表同带窄窗数（整带⊇窄窗）",got:dec,pub:pub.n,w:pub.w,same:dec>=pub.n});
  checks.push({id:"Z_boots_"+t,witness:"多 boot 带挂钩幂等（l12 boots≥2 时 I2 未反超即绿；这里只登记 boots）",got:d.boots,same:d.boots>=1}); }
const md=["| 带 | 窗口 | boots | rows | na | 站点 | 决策点8318 | 未归因 | K入口 | 帧末变化 | 未解释 | fail |",
  "|---|---|---|---|---|---|---|---|---|---|---|---|"]
 .concat(rows.map(r=>r.missing?("| "+r.band+" | (缺 run) | | | | | | | | | | |"):
  `| ${r.band} | ${r.from}+${r.frames}${r.mode==="idle"?" idle":""} | ${r.boots} | ${r.rows} | ${r.na} | ${r.sites} | ${r.dec8318} | ${r.dec_unattr} | ${r.khits} | ${r.changes} | ${r.unexplained} | ${r.fail.length?"**"+r.fail.join(",")+"**":"—"} |`));
md.push("","", "## $9E38 入口时刻五格值域（直方图 v:笔数）","",
  "| 格 | "+bands.join(" | ")+" |","|---|"+bands.map(()=>"---").join("|")+"|",
  ...ZPK.map(z=>"| `"+z+"` | "+bands.map(b=>{const r=rows.find(x=>x.band===b);return r&&!r.missing?"`"+domStr(r.kdom[z]||{}).slice(0,400)+"`":"(缺)";}).join(" | ")+" |"));
const OUT={schema:"dd2-p5b125-runs/v1",batch:"P5b125（取证·零规则）",
  question:"$19/$1A/$1B/$1C/$23 零页格写手站与值域；$9E38 内核入口时刻五格读数（领域线两表输入之观测口径）",
  tool:"tools/p125_zp19_writes.js",ledger:"evidence/p5b125_zp19_ledger.md",
  rows,checks,checks_fail:checks.filter(c=>!c.same).map(c=>c.id)};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
if(arg("md"))fs.writeFileSync(arg("md"),md.join("\n")+"\n");
console.log(JSON.stringify({checks:checks.length,checks_fail:OUT.checks_fail},null,1));
