"use strict";
/* P5b126 汇总器：六带 $8318/$8332 两侧归属表。表由脚本现生成，账本不手抄。零规则。
 * 用法: node tools/p126_summarize.js --dir=/tmp/p126run [--out=runs.json] [--md=表.md] */
const fs=require("fs"),path=require("path");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=arg("dir","/tmp/p126run");
const bands=["play1","advL4","bossinj","2p","fuzz_long","play_l12"];
const FAM=new Set(["slot_left_probe_8312","slot_right_probe_82f5","slot_pair_fix_830c"]);
const runs={},base={};
for(const t of bands){ const f=path.join(DIR,"p5b126_b_"+t+".json");
  if(!fs.existsSync(f)){runs[t]={missing:true};continue;}
  const d=JSON.parse(fs.readFileSync(f,"utf8")); runs[t]=d; base[t]=d; }
const sum=o=>Object.values(o||{}).reduce((a,b)=>a+b,0);
const rows=bands.map(t=>{ const d=base[t]; if(!d||d.missing)return {band:t,missing:true};
  const bypass=sum(Object.fromEntries(Object.entries(d.hist.fine8_pred||{}).filter(([k])=>k.startsWith("bypass"))));
  const pre=(d.totals.fine8_preempt||0);
  const legs=sum(Object.fromEntries(Object.entries(d.hist.fine8_pred||{}).filter(([k])=>k.includes("_leg_")&&k.startsWith("via"))));
  const predOther=Object.fromEntries(Object.entries(d.hist.fine8_pred||{}).filter(([k])=>k.includes("_other")));
  return {band:t,from:d.from,frames:d.frames,mode:d.mode,boots:d.boots,tape_sha:d.srcSha.slice(0,8),
    head8:d.totals.head8||0,head_hook:d.totals.head_hook||0,head8_no_hook:d.totals.head8_no_hook||0,
    head8_preempt:d.totals.head8_preempt||0,
    head_other:d.totals.head_other||0,other_ph:d.hist.head_other_ph,other_rout:d.hist.head_other_rout,other_x:d.hist.head_other_x,
    fine8:d.totals.fine8||0,fine_hook:d.totals.fine_hook||0,bypass,preempt:pre,legs,pred_other:predOther,
    intAtFine:(d.intr||{}).intAtFine||0,intAtFine8:(d.intr||{}).intAtFine8||0,
    intAtFineOther:(d.intr||{}).intAtFineOther||0,intAtFineBank:d.hist.int_at_fine_bank||{},
    fine_other:d.totals.fine_other||0,fo_ph:d.hist.fine_other_ph,fo_rout:d.hist.fine_other_rout,
    fail:d.identities_fail};});
const checks=[];
for(const t of bands){ const d=base[t]; if(!d||d.missing)continue; const r=rows.find(x=>x.band===t);
  checks.push({id:"B_base_"+t,witness:"identities_fail 为空",fail:d.identities_fail,same:d.identities_fail.length===0});
  const rogue=Object.fromEntries(Object.entries(r.other_rout).filter(([k,v])=>v>0&&!FAM.has(k)));
  checks.push({id:"H_rout_"+t,witness:"head_other 退休指令全部落 bank12 槽定位家族（意外例程＝0）",got:rogue,same:Object.keys(rogue).length===0});
  checks.push({id:"N_no_head_"+t,witness:"fine8−fine_hook == preempt+bypass（未挂钩笔数全额归属）",got:{gap:r.fine8-r.fine_hook,preempt:r.preempt,bypass:r.bypass},same:r.fine8-r.fine_hook===r.preempt+r.bypass});
  checks.push({id:"R_preempt_pair_"+t,witness:"preempt 笔数 == 入栈 pc 的 phys 恰为 ph$10332 的中断次数（v3 同尺比较；逻辑址口径不承重）",got:{preempt:r.preempt,intAtFine8:r.intAtFine8,logical:r.intAtFine},same:r.preempt===r.intAtFine8});
  const bankSum=Object.values(r.intAtFineBank).reduce((a,b)=>a+b,0);
  checks.push({id:"R4_int_split_"+t,witness:"逻辑 $8332 中断全额拆分＝phys(ph$10332)＋其它 bank，且等于逐笔直方图之和（漏计或串尺即红）",got:{logical:r.intAtFine,phys:r.intAtFine8,other:r.intAtFineOther,hist:bankSum},same:r.intAtFine===r.intAtFine8+r.intAtFineOther&&bankSum===r.intAtFine});
  checks.push({id:"R2_true_bypass_"+t,witness:"★真旁路＝0：fine8 里除去挂钩命中与抢占假笔，没有第三类入边",got:r.bypass,same:r.bypass===0});
  checks.push({id:"R3_head_preempt_"+t,witness:"head8 == 挂钩+preempt+no_hook 且 no_hook＝0",got:{head8:r.head8,hook:r.head_hook,preempt:r.head8_preempt,no_hook:r.head8_no_hook},
    same:r.head8===r.head_hook+r.head8_preempt+r.head8_no_hook&&r.head8_no_hook===0});
  checks.push({id:"K_hooked_"+t,witness:"head8 全数经挂钩（head8_no_hook＝0；出现即壳旁路体首，须追）",got:r.head8_no_hook,same:r.head8_no_hook===0});
  const preKeys=sum(Object.fromEntries(Object.entries(d.hist.fine8_pred||{}).filter(([k])=>k.startsWith("preempt"))));
  checks.push({id:"P_legs_"+t,witness:"fine8 前驱＝via腿+bypass+preempt+腿外前驱 全额（无未分类）",got:{fine8:r.fine8,legs:r.legs,bypass:r.bypass,preempt:preKeys,pred_other:sum(r.pred_other)},
    same:r.fine8===r.legs+r.bypass+preKeys+sum(r.pred_other)&&preKeys===r.preempt}); }
const md=["| 带 | 窗口 | boots | head8 | head挂钩 | head抢占 | head未挂 | head_other | other例程 | fine8 | fine挂钩 | fine抢占 | 真旁路 | 四腿 | 腿外前驱 | 中断入栈$8332 逻辑/phys/其它bank | fine_other | fail |",
 "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
 .concat(rows.map(r=>r.missing?("| "+r.band+" | (缺 run) | | | | | | | | | | | | | | | | | |"):
  `| ${r.band} | ${r.from}+${r.frames}${r.mode==="idle"?" idle":""} | ${r.boots} | ${r.head8} | ${r.head_hook} | ${r.head8_preempt} | ${r.head8_no_hook} | ${r.head_other} | ${Object.entries(r.other_rout).map(([a,b])=>a+":"+b).join(" ")||"—"} | ${r.fine8} | ${r.fine_hook} | ${r.preempt} | ${r.bypass} | ${r.legs} | ${Object.entries(r.pred_other).map(([a,b])=>a+"("+b+")").join(" ")||"—"} | ${r.intAtFine}/${r.intAtFine8}/${r.intAtFineOther} | ${r.fine_other}${Object.keys(r.fo_ph).length?" "+JSON.stringify(r.fo_ph):""} | ${r.fail.length?"**"+r.fail.join(",")+"**":"—"} |`));
const OUT={schema:"dd2-p5b126-runs/v1",batch:"P5b126（取证·零规则）",
  question:"head_edge_otherph（chimera 过身）与 fine_no_head 的控制流归属；v2：fine_no_head 全额归中断抢占假笔，真旁路＝0",
  tool:"tools/p126_head_side_attrib.js",ledger:"evidence/p5b126_headside_ledger.md",
  rows,checks,checks_fail:checks.filter(c=>!c.same).map(c=>c.id)};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
if(arg("md"))fs.writeFileSync(arg("md"),md.join("\n")+"\n");
console.log(JSON.stringify({checks:checks.length,checks_fail:OUT.checks_fail},null,1));
