"use strict";
/* P5b122 汇总器（只读已入库证据＋本批 run 产物，不再跑机；产 evidence/p5b122_runs.json）
 *   1 每带一行：漏斗六点计数／细判读数与 &7F 值域／写侧笔数与值域／05 装载发生与到下一次细判的距离
 *   2 跨仪器对账（谁的读数与谁的读数咬合）：
 *      X1 本批窄窗 L5／L7 == P5b120 已发表同带同窗计数（两套独立仪器·同一挂钩点·不同记录器）
 *      X2 本批窄窗细判读数笔数 == P5b121 已发表 totals.R_8332_fine
 *      X3 本批窄窗观察格写笔数 == P5b121 已发表 band_writes_total
 *      X4 宽窗 ⊇ 窄窗（L5／写笔数／读数逐项不减）
 *      X5 基线带 identities_fail 必须空；三条突变必须各自跑红预期恒等式（证人有没有牙）
 *      X6 正对照带（--force361）：C5／W7 必须非零，L8／L9 必须非零（＝这台仪器看得见 05 现场）
 *      X7 每条基线带：细判取数的入边值域必须落在静态四站之内（三条分支＋一条顺序落穿）
 *      X8 自洽（v4 口径）：凡"细判读数 > 体首挂钩"的带，差额必须能被 bypass（边侧见体首、挂钩没见）全额吃掉；
 *         真正的孤儿＝true_orph，另列（v3 的 orphans 把旁路算成孤儿，v4 起两者分开）
 *      X9 rti 复原的牙（v4）：基线带里只要出现过"入边经 rti 跨 handler 复原"的细判，
 *         对应的 mut_blindrti 必须把 C10 跑红（＝复原腿真的在承重）
 *   用法: node tools/p122_summarize.js --dir=/tmp/p122run --out=evidence/p5b122_runs.json
 */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=arg("dir","/tmp/p122run"),OUTP=arg("out","");
const EV=path.join(WS,"evidence");
const BANDS=["play1","advL4","bossinj","2p","fuzz_long","play_l12"];
const rd=p=>JSON.parse(fs.readFileSync(p,"utf8"));
const runs={};
for(const f of fs.readdirSync(DIR)) { const m=/^p5b122_(.+)\.json$/.exec(f); if(m) runs[m[1]]=rd(path.join(DIR,f)); }
const key=(k,c)=>({L5:(c.L5_8318_entry||0),N0:(c.N0_8332_lda_0361||0),L7:(c.L7_8339_beq_8395||0),
  L8:(c.L8_8395_jsr_89b3||0),L9:(c.L9_89b3_body_entry||0),A0:(c.A0_8398_after_jsr||0)})[k];
const p120={},p121={},p121runs=rd(path.join(EV,"p5b121_runs.json"));
for(const b of BANDS){
  const f120=path.join(EV,"p5b120_remap_"+b+".json");
  if(fs.existsSync(f120)){ const d=rd(f120); p120[b]={from:d.from,frames:d.frames,L5:d.counts.L5_8318_entry||0,
    L7:d.counts.L7_8339_beq_8395||0,L8:d.counts.L8_8395_jsr_89b3||0,L9:d.counts.L9_89b3_body_entry||0}; }
  const f121=path.join(EV,"p5b121_st61_"+b+".json");
  if(fs.existsSync(f121)){ const d=rd(f121); const band=p121runs.bands.find(x=>x.tag===b)||{};
    p121[b]={from:d.from,frames:d.frames,R8332:(d.totals||{}).R_8332_fine||0,band_writes_total:band.band_writes_total||0}; } }
/* 派生：05 装载发生的区间长度、是否在下一次细判之前就被覆盖 */
function occView(r){
  return (r.occ5||[]).map(o=>{
    const iv=o.interval_end_f===null?null:o.interval_end_f-o.f;
    const nr=o.next_read?o.next_read.df:null;
    return {cell:o.cell,kind:o.kind,f:o.f,pre:o.pre,post:o.post,site:o.site,txt:o.txt,rout:o.rout,
      reads_inside:o.reads_inside,interval_frames:iv,frames_to_next_read:nr,
      overwritten_before_next_read:(iv!==null&&nr!==null)?(o.interval_end_f<o.f+nr):null}; }); }
const rows=[],checks=[];
function row(tag){
  const r=runs[tag]; if(!r) return null;
  const band=tag.replace(/^(n|w)_/,"");
  const occ=occView(r);
  const nat=occ.filter(o=>o.kind!=="planted_write"), plant=occ.filter(o=>o.kind==="planted_write");
  const g=nat.filter(o=>o.reads_inside===0&&o.frames_to_next_read!==null);
  return {tag,band,from:r.from,frames:r.frames,mode:r.mode,boots:r.boots,tape_sha:r.srcSha.slice(0,16),
    L5:key("L5",r.counts),N0:key("N0",r.counts),L7:key("L7",r.counts),L8:key("L8",r.counts),
    L9:key("L9",r.counts),A0:key("A0",r.counts),
    read_total:r.read_total,read_and7f:r.read_and7f_domain,eq5_reads:r.eq5_reads.length,
    reads_out_of_range:r.read_slot_out_of_range,writes:r.write_rows,na:r.na,
    occ5_natural:nat.length,occ5_planted:plant.length,occ5_with_reads:nat.filter(o=>o.reads_inside>0).length,
    occ5_list:nat,
    gap_frames_to_next_read:g.length?{n:g.length,min:Math.min(...g.map(o=>o.frames_to_next_read)),
      max:Math.max(...g.map(o=>o.frames_to_next_read)),
      overwritten_before_next_read:g.filter(o=>o.overwritten_before_next_read===true).length}:null,
    hooks_no_hit:r.hooks_no_hit,hooks_zero_hit:r.hooks_zero_hit,
    identities_fail:r.identities_fail,identities_vacuous:r.identities_vacuous,
    identity_population:r.identity_population,forced_writes:r.forced_writes,forced_restores:r.forced_restores,
    cell_post_domain:r.cell_post_domain,frameend_val_domain:r.frameend_val_domain,
    frame_changes:r.frame_changes,
    orphans:r.orphans||0,irq_seq:r.irq_seq||0,irq_inside_body:r.irq_inside_body||0,
    classify:r.classify,edge:r.edge,pred_via:r.pred_via,identity_demoted:r.demoted,
    rd_pred:r.hists.rd_pred,L5_pred:r.hists.L5_pred,orphans_sample:(r.orphans_sample||[]).slice(0,6)}; }
const base={},mut={},pc={};
for(const tag of Object.keys(runs).sort()){
  const o=row(tag); if(!o) continue;
  if(tag.startsWith("mut_")) mut[tag.replace(/^mut_/,"")]=o;
  else if(tag.startsWith("pc_")) pc[tag]=o;
  else { base[tag]=o; rows.push(o); } }
for(const b of BANDS){ const n=base["n_"+b]; if(!n) continue;
  if(p120[b]) checks.push({id:"X1_"+b,witness:"本批窄窗 L5／L7 == P5b120 已发表同带同窗",
    got:[n.L5,n.L7],pub:[p120[b].L5,p120[b].L7],same:[n.L5,n.L7]===undefined?false:(n.L5===p120[b].L5&&n.L7===p120[b].L7)});
  if(p121[b]){ checks.push({id:"X2_"+b,witness:"本批窄窗细判读数 == P5b121 totals.R_8332_fine",
      got:n.read_total,pub:p121[b].R8332,same:n.read_total===p121[b].R8332});
    checks.push({id:"X3_"+b,witness:"本批窄窗观察格写笔数 == P5b121 band_writes_total",
      got:n.writes,pub:p121[b].band_writes_total,same:n.writes===p121[b].band_writes_total}); }
  const w=base["w_"+b];
  if(w) checks.push({id:"X4_"+b,witness:"宽窗 ⊇ 窄窗（L5／读数／写笔数逐项不减）",
    got:[w.L5,n.L5,w.read_total,n.read_total,w.writes,n.writes],
    same:(w.L5>=n.L5&&w.read_total>=n.read_total&&w.writes>=n.writes)}); }
const EXPECT={blindchannel:["W2_frame_change_unexplained"],stalelast:["W3_online_attribution_stale","W5_online_offline_same_event"],
  lagocc:["W4_offline_interval_value"],blindhead:["C14_hook_shortfall_eq_bypass"],
  fakepred:["C10_fine_inedge_legit"],
  blindheadedge:["C11_fine_preceded_by_body_head","C14_hook_shortfall_eq_bypass","C19_fine_edge_eq_hook"],
  blindrti:["C10_fine_inedge_legit"]};
/* 静态现算（不抄常数）：细判 $8332 的合法入边＝体内三条分支的落点＋$8330 顺序落穿；
 *   全 ROM 262144 字节不存在 16 位小端值 $8332 ⇒ 没有 JSR/JMP/间接表项能指名它（本批现算，见 ledger §7）。*/
const LEGIT_IN=["ph$1031d","ph$10324","ph$1032a","ph$10330"];
for(const [k,exp] of Object.entries(EXPECT)){ const m=mut[k];
  checks.push({id:"X5_mut_"+k,witness:"突变必须跑红预期恒等式（否则该恒等式是空转）",
    fail:m?m.identities_fail:["(缺 run)"],expected_red:exp,
    same:!!m&&m.identities_fail.length>0&&exp.every(e=>m.identities_fail.indexOf(e)>=0)}); }
for(const tag of Object.keys(base)){
  checks.push({id:"X5_base_"+tag,witness:"基线带 identities_fail 必须为空",fail:base[tag].identities_fail,same:base[tag].identities_fail.length===0});
  const r=base[tag],dom=Object.keys(r.rd_pred||{});
  checks.push({id:"X7_"+tag,witness:"细判取数入边值域 ⊆ 静态四站（三条分支＋顺序落穿）",
    got:dom,expected:LEGIT_IN,pop:r.read_total,
    same:dom.every(k=>LEGIT_IN.indexOf(k)>=0)});
  const cls=r.classify||{bypass:0,hookonly:0,true_orph:0};
  checks.push({id:"X8_"+tag,witness:"自洽（v4）：N0−L5 的差额必须全额被 bypass 吃掉（旁路≠孤儿；true_orph 另列）",
    got:{N0:r.N0,L5:r.L5,gap:r.N0-r.L5,bypass:cls.bypass,hookonly:cls.hookonly,true_orph:cls.true_orph},
    same:(r.N0-r.L5)<=cls.bypass&&cls.hookonly===0}); }
/* X9：rti 复原腿的牙——基线带里 rti 复原样本数与 mut_blindrti 的必红互为对照 */
const rtiTot=Object.values(base).reduce((a,r)=>a+Object.entries(r.pred_via||{})
  .filter(([k])=>k.indexOf("rti")>=0).reduce((b,[,v])=>b+v,0),0);
{ const m=mut["blindrti"]; const mb=m?runs["mut_blindrti"]:null;
  checks.push({id:"X9_mut_blindrti",witness:"基线带合计 rti 复原笔数 > 0 ⇒ mut_blindrti 必须把 C10 跑红（rti 复原腿在承重）",
    got:{rti_reads_baseline:rtiTot,blindrti_fail:m?m.identities_fail:["(缺 run)"]},
    same:rtiTot>0&&!!m&&m.identities_fail.indexOf("C10_fine_inedge_legit")>=0}); }
for(const tag of Object.keys(pc)){ const r=pc[tag];
  const c5=(runs[tag].identities||{}).C5_val_eq_controlflow||null;
  checks.push({id:"X6_"+tag,witness:"正对照：C5（值侧==控制流侧）非零＋L8/L9 非零＋区间内有读数",
    got:{C5:c5,L8:r.L8,L9:r.L9,occ5_planted:r.occ5_planted,
      occ5_with_reads_planted:(runs[tag].occ5||[]).filter(o=>o.kind==="planted_write"&&o.reads_inside>0).length},
    same:!!c5&&c5.every(x=>x>0)&&r.L8>0&&r.L9>0}); }
const OUT={schema:"dd2-p5b122-runs/v1",batch:"P5b122（取证·零规则）",
  question:"宽窗自然带内是否出现过细判现场 &$7F==5；每一次把 &$7F 变成 5 的写入到下一次同槽细判隔多久；细判取数还有哪些入边（长带 C2 断的归属）",
  tool:"tools/p122_eq5_window.js",window_convention:"frames＝从 from 起连续 N 帧；带尾＝tape.frames 长度；bossinj 用 --mode=idle",
  ledger:"evidence/p5b122_eq5_window_ledger.md",
  bands_total_frames:Object.fromEntries(BANDS.map(b=>[b,base["n_"+b]?runs["n_"+b].tape_frames_total:null])),
  published:{p5b120:p120,p5b121:p121},rows,mutations:mut,probes:pc,checks,
  checks_fail:checks.filter(c=>c.same===false).map(c=>c.id)};
/* markdown 表：账本里的表由本脚本现生成，不手抄（--md=文件） */
function mdTable(list){
  const H=["带","窗口(起+帧)","boots","L5 体首","边侧体首退休","细判读数","both/bypass/hookonly/orph","rti 复原入边","细判 &$7F 值域","入边值域","中断落在体首→细判之间","观察格写笔数","na","05 装载(自然)","其中区间内有细判","下一次同槽细判隔帧","L8 JSR","L9 体入口","fail"];
  const L=[ "| "+H.join(" | ")+" |", "|"+H.map(()=>"---").join("|")+"|" ];
  for(const r of list){
    const dom=Object.entries(r.read_and7f||{}).map(([k,v])=>k+":"+v).join(" ")||"—";
    const gp=r.gap_frames_to_next_read;
    const g=gp?(gp.n+" 笔·min "+gp.min+"／max "+gp.max+"·其中在下一次细判前就被覆盖 "+gp.overwritten_before_next_read):"—";
    const pd=Object.entries(r.rd_pred||{}).map(([k,v])=>k.slice(3)+":"+v).join(" ")||"—";
    const cls=r.classify||{}; const cl=[cls.both,cls.bypass,cls.hookonly,cls.true_orph].join("/");
    const rti=Object.entries(r.pred_via||{}).filter(([k])=>k.indexOf("rti")>=0).map(([k,v])=>k+":"+v).join(" ")||"—";
    L.push("| "+[r.tag,r.from+"+"+r.frames,r.boots,r.L5,(r.edge||{}).head_edge,r.read_total,cl,rti,dom,pd,r.irq_inside_body,r.writes,r.na,r.occ5_natural,r.occ5_with_reads,g,r.L8,r.L9,(r.identities_fail.length?r.identities_fail.join(","):"—")].join(" | ")+" |"); }
  return L.join("\n"); }
const MD=arg("md","");
if(MD){ const wide=rows.filter(r=>/^w_/.test(r.tag)),narrow=rows.filter(r=>/^n_/.test(r.tag));
  fs.writeFileSync(MD,"### 宽窗（拉到带尾）\n\n"+mdTable(wide)+"\n\n### 窄窗（照抄 P5b120 窗口，用于跨仪器对账）\n\n"+mdTable(narrow)+"\n"); }
const txt=JSON.stringify(OUT,null,1);
if(OUTP) fs.writeFileSync(OUTP,txt);
console.log(txt);
