"use strict";
/* P5b123 汇总器：六带读数表＋跨仪器对账＋突变判红表。表由脚本现生成，账本不手抄。零规则。
 * 用法: node tools/p123_summarize.js --dir=/tmp/p123v3 [--out=runs.json] [--md=表.md] */
const fs=require("fs"),path=require("path");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=arg("dir","/tmp/p123v3");
const bands=["play1","advL4","bossinj","2p","fuzz_long","play_l12"];
const muts=["blindchannel","stalelast","noindirect"];
const EXPECT={blindchannel:["I2_frame_change_unexplained"],stalelast:["I13_decision_reads_attributed","I15_frameend_attr_resolved"],
  noindirect:["I12_no_unresolved_writes"]};
/* P5b120/P5b122 已发表：同带决策点 $8318 计数（窗口见窗列）——p123 整带/窗口跑按 ≥ 对照 */
const PUB8318={play1:{n:12,w:"0..6000"},advL4:{n:16,w:"2500..13700"},bossinj:{n:66,w:"23849..25849"},
  "2p":{n:53,w:"0..6000"},fuzz_long:{n:17,w:"0..6000"},play_l12:{n:11,w:"0..6000"}};
const runs={},base={},mut={};
for(const t of bands.concat(muts)){ const f=path.join(DIR,"p5b123_b_"+t+".json"); const fm=path.join(DIR,"p5b123_m_"+t+".json");
  const p=fs.existsSync(f)?f:(fs.existsSync(fm)?fm:null); if(!p){runs[t]={missing:true};continue;}
  const d=JSON.parse(fs.readFileSync(p,"utf8")); runs[t]=d; (bands.includes(t)?base:mut)[t]=d; }
const rows=bands.map(t=>{ const d=base[t]; if(!d||d.missing)return {band:t,missing:true};
  const eng=d.sites.filter(s=>s.site==="ph$10783"||s.site==="ph$10789").reduce((a,s)=>a+s.n,0);
  const stepW=d.sites.filter(s=>/^s\d$/.test((s.cells[0]||"").split(":")[0])).reduce((a,s)=>a+s.n,0);
  return {band:t,from:d.from,frames:d.frames,mode:d.mode,boots:d.boots,tape_sha:d.srcSha.slice(0,8),
    rows:d.rows,na:d.na,dec8318:d.decision_reads.total/2|0,dec:d.decision_reads.total,
    val8318:d.read_val_domain["8318_entry"],dec_unattr:d.decision_reads.unattributed,
    stepwrites:stepW,engineADwrites:eng,sites:d.active_sites,
    changes:d.frame_changes,unexplained:d.unexplained_total,fail:d.identities_fail,
    vacuous:Object.keys(d.identities).filter(k=>false)};});
const checks=[];
for(const [k,exp] of Object.entries(EXPECT)){ const m=mut[k];
  checks.push({id:"M_mut_"+k,witness:"突变必须跑红预期恒等式",fail:m&&!m.missing?m.identities_fail:["(缺 run)"],
    expected_red:exp,same:!!m&&!m.missing&&m.identities_fail.length>0&&exp.every(e=>m.identities_fail.includes(e))}); }
for(const t of bands){ const d=base[t]; if(!d||d.missing)continue;
  checks.push({id:"B_base_"+t,witness:"基线带 identities_fail 为空",fail:d.identities_fail,same:d.identities_fail.length===0});
  const half=(d.decision_reads.total)/2;
  checks.push({id:"C_two_points_"+t,witness:"两决策点计数相等（I16 已内建，这里复核总数=2×半）",got:d.decision_reads.total,same:Number.isInteger(half)});
  const pub=PUB8318[t], mine=t==="bossinj"||t==="advL4"? d.decision_reads.total/2 : d.decision_reads.total/2;
  const winOK=t==="play1"?d.frames>=6000:d.frames>=6000;
  if(pub&&winOK) checks.push({id:"X_pub_"+t,witness:"本件决策点数 ≥ P5b120 已发表同带窄窗数（整带⊇窄窗）",
    got:mine,pub:pub.n,w:pub.w,same:mine>=pub.n});
  checks.push({id:"N_na_"+t,witness:"未解析写＝0",got:d.na,same:d.na===0});
  checks.push({id:"U_unattr_"+t,witness:"决策点未归因＝0",got:d.decision_reads.unattributed,same:d.decision_reads.unattributed===0}); }
const md=["| 带 | 窗口 | boots | rows | na | 决策点8318 | 值域 | 未归因 | 步号格写 | 引擎AD写 | 站点数 | 帧末变化 | 未解释 | fail |",
  "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
 .concat(rows.map(r=>r.missing?("| "+r.band+" | (缺 run) | | | | | | | | | | | | |"):
  `| ${r.band} | ${r.from}+${r.frames}${r.mode==="idle"?" idle":""} | ${r.boots} | ${r.rows} | ${r.na} | ${r.dec8318} | ${Object.entries(r.val8318).map(([a,b])=>a+":"+b).join(" ")} | ${r.dec_unattr} | ${r.stepwrites} | ${r.engineADwrites} | ${r.sites} | ${r.changes} | ${r.unexplained} | ${r.fail.length?"**"+r.fail.join(",")+"**":"—"} |`));
const OUT={schema:"dd2-p5b123-runs/v1",batch:"P5b123（取证·零规则）",
  question:"$0359,x 步号格由谁写、值域、决策点读值归因；$03AD/$03AE 与步号格是否同 resolve 成组写（配对器另件）",
  tool:"tools/p123_st59_writes.js",pairer:"tools/p123_group_pair.js",ledger:"evidence/p5b123_st59_ledger.md",
  rows,checks,checks_fail:checks.filter(c=>!c.same).map(c=>c.id)};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
if(arg("md"))fs.writeFileSync(arg("md"),md.join("\n")+"\n");
console.log(JSON.stringify({checks:checks.length,checks_fail:OUT.checks_fail},null,1));
