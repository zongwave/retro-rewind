"use strict";
/* P5b127 汇总器：$8507 门漏斗表（多带）。表由脚本现生成，账本不手抄。零规则。
 * 用法: node tools/p127_summarize.js --dir=/tmp/p127run [--out=runs.json] [--md=表.md] [--bands=a,b] */
const fs=require("fs"),path=require("path");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=arg("dir","/tmp/p127run");
const bands=(arg("bands","")).split(",").filter(Boolean).length?arg("bands").split(",")
  :fs.readdirSync(DIR).filter(f=>/^p5b127_b_.*\.json$/.test(f)).map(f=>f.replace(/^p5b127_b_/,"").replace(/\.json$/,""));
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const SI=(d,k)=>((d.hist||{}).span_instr||{})[typeof k==="string"?k:h5(k)]||0;
// ★件里 branch 的键带 "br_" 前缀（br_ph$10513）；不带前缀会静默全零，把"环侧腿"读成 0（首跑被自己绊到，已照登账本 §4）。
const BR=(d,k,leg)=>(((d.branch||{})["br_"+h5(k)]||{})[leg])||0;
const HB=(d,k)=>((d.hist||{})[k]||{});
const sum=o=>Object.values(o||{}).reduce((a,b)=>a+b,0);
const runs={};
for(const t of bands){const f=path.join(DIR,"p5b127_b_"+t+".json");
  runs[t]=fs.existsSync(f)?JSON.parse(fs.readFileSync(f,"utf8")):{missing:true};}
const rows=bands.map(t=>{const d=runs[t];if(d.missing)return{band:t,missing:true};
  const m6=HB(d,"ent_mode")["06"]||0;
  const pred=HB(d,"ent_pred");
  return{band:t,from:d.from,frames:d.frames,mode:d.mode,boots:d.boots,tape_sha:(d.srcSha||"").slice(0,8),
    forcemode:d.forcemode===undefined?null:d.forcemode,forcestate:d.forcestate||null,force379:d.force379||null,mutate:d.mutate||"",
    ent:d.counts.ent,jsr1:d.counts.jsr1,jsr2:d.counts.jsr2,
    ent_mode:d.hist.ent_mode,mode_end:d.hist.mode_at_frame_end,
    ent_v:d.hist.ent_v,m6,
    legB1_taken:BR(d,0x1050c,"taken"),legB1_nt:BR(d,0x1050c,"nt"),
    leg_vlt4:BR(d,0x10513,"taken"),leg_0711:BR(d,0x1051b,"taken"),leg_ge17:BR(d,0x10521,"taken"),
    leg_armA:BR(d,0x10517,"taken"),leg_armB:BR(d,0x1051f,"taken"),
    leg_eq379A:BR(d,0x10526,"taken"),leg_eq379B:BR(d,0x10538,"taken"),
    leg_43write:BR(d,0x10546,"nt"),leg_43skip:BR(d,0x10546,"taken"),
    inst_lda359:SI(d,0x1050e),inst_armA:SI(d,0x10523),inst_armB:SI(d,0x10535),inst_fix:SI(d,0x10544),
    inst_sec:SI(d,0x10554),inst_clc:SI(d,0x10556),inst_rtsC1:SI(d,0x10555),inst_rtsC0:SI(d,0x10557),
    exitC1:d.counts.exitC1,exitC0:d.counts.exitC0,obsC1:d.counts.obsC1,obsC0:d.counts.obsC0,
    pred,armA:d.counts.armA,armB:d.counts.armB,sta359A:d.counts.sta359A,sta359B:d.counts.sta359B,
    sta359A_v:d.hist.sta359A_v,sta359A_post:d.hist.sta359A_post,sta359B_v:d.hist.sta359B_v,sta359B_post:d.hist.sta359B_post,
    sta43:d.counts.sta43,sta361:d.counts.sta361,sta361_post:d.hist.sta361_post,
    otherph:d.counts.gateLogicOtherPh,otherph_rout:d.hist.gate_otherph_rout,
    fake:d.totals.retire_fake||0,intSeq:d.totals.intSeq||0,brPreempt:d.counts.brPreempt,
    enterAddr:d.hist.span_enter_addr,enterOther:d.counts.spanEnterOther,intReturnOther:d.counts.intReturnOther,
    preemptEdge:d.counts.intPreemptEdge,intInSpan:d.counts.intSavedInSpan,jsr85d3:d.counts.jsr85d3,
    enterAt854f:d.counts.spanEnterAt854f,forcedCells:d.forcedCells||[],forcedWrites:d.counts.forcedWrites,
    window:JSON.stringify(d.window||[d.from,d.from+d.frames]),second:d.counts.intSecondBeforeEdge,openEnd:d.counts.intOpenAtEnd,
    nested:d.totals.br_nested||0,caller_boundary:d.totals.caller_ring_boundary||0,
    fail:d.identities_fail};});
const checks=[];
for(const t of bands){const d=runs[t];if(d.missing)continue;const r=rows.find(x=>x.band===t);
  checks.push({id:"A_base_"+t,witness:"量具内部恒等 I1…I17 全等（漏斗／挂钩／环／caller／假笔／chimera 同尺）",fail:r.fail,same:r.fail.length===0});
  checks.push({id:"F_funnel_"+t,witness:"每笔入口恰有一个断因：exit_c0+exit_c1 == ent（且各自 == 环侧 rts 笔数）",
    got:{exitSum:r.exitC1+r.exitC0,ent:r.ent,ringC1:r.inst_rtsC1,ringC0:r.inst_rtsC0},
    same:r.exitC1+r.exitC0===r.ent&&r.inst_sec===r.inst_rtsC1&&r.inst_clc===r.inst_rtsC0});
  checks.push({id:"K1_c1three_"+t,witness:"C=1 三通道一致：挂钩出口 == 环侧 SEC 退休 == 环侧 RTS 退休 == 两个 bcc 站读到 C=1 之和",
    got:{hook:r.exitC1,sec:r.inst_sec,rts:r.inst_rtsC1,obs:r.obsC1},same:r.exitC1===r.inst_sec&&r.exitC1===r.inst_rtsC1&&r.exitC1===r.obsC1});
  checks.push({id:"M_mode6_"+t,witness:"mode==6 入口笔数 == 环侧 lda $0359,x 真退休笔数（第一判的落穿腿）",
    got:{m6:r.m6,inst:r.inst_lda359,nt:r.legB1_nt},same:r.m6===r.inst_lda359&&r.m6===r.legB1_nt});
  const p=r.pred,pa=(p.armA||0)+(p.armA_eq379||0),pb=(p.armB||0)+(p.armB_eq379||0);
  checks.push({id:"P_pred_vs_funnel_"+t,witness:"★预测器（决策前现算）逐桶 == 环侧分支腿：v<4／[7,$12)／>=$17／臂A／臂B",
    got:{vlt4:[p.v_lt_4||0,r.leg_vlt4],v0711:[p.v_07_11||0,r.leg_0711],vge17:[p.v_ge_17||0,r.leg_ge17],armA:[pa,r.leg_armA],armB:[pb,r.leg_armB]},
    same:(p.v_lt_4||0)===r.leg_vlt4&&(p.v_07_11||0)===r.leg_0711&&(p.v_ge_17||0)===r.leg_ge17&&pa===r.leg_armA&&pb===r.leg_armB});
  // ★口径：hist.ent_v 是**入口现场值域、不分 mode**——advL4 里 04/05 落在臂区间，但那些现场 mode≠6，
  //   拿不分 mode 的值域去比臂腿会假红（首跑就是这么被自己绊到的，已照登账本）。
  //   mode==6 那一支的落点由 pred 分桶（挂钩侧）给，并与环侧两臂腿交叉对账。
  const armsInMode6=pa+pb;
  checks.push({id:"V_domain_"+t,witness:"入口现场 $0359,x 值域逐带登记（不分 mode）；mode==6 那一支分桶完备：v<4＋[7,$12)＋>=$17＋臂A＋臂B == mode6 笔数；落臂区间（[4,7)∪[$12,$17)）笔数 == 环侧两臂腿之和",
    got:{domain_raw:Object.keys(r.ent_v||{}).sort(),m6:r.m6,bucketSum:(p.v_lt_4||0)+(p.v_07_11||0)+(p.v_ge_17||0)+armsInMode6,armsInMode6,arms_ring:r.leg_armA+r.leg_armB},
    same:(p.v_lt_4||0)+(p.v_07_11||0)+(p.v_ge_17||0)+armsInMode6===r.m6&&armsInMode6===r.leg_armA+r.leg_armB});
  checks.push({id:"C_chimera_"+t,witness:"同逻辑址异 phys 每一格都有例程归属（名含 ? 即未具名＝不能当作门体）",
    got:Object.keys(r.otherph_rout||{}).filter(k=>k==="?"||(r.otherph_rout||{})[k]===undefined),unnamed:Object.keys(r.otherph_rout||{}).filter(k=>k==="?").length,
    same:Object.keys(r.otherph_rout||{}).filter(k=>k==="?").length===0});
  checks.push({id:"S_split_"+t,witness:"假退休＋挤边第二声＋带尾未了 == intSeq，且分支 preempt/nested 单列不混入 taken/nt",
    got:{fake:r.fake,second:r.second,openEnd:r.openEnd,intSeq:r.intSeq,preempt:r.brPreempt,nested:r.nested},
    same:r.fake+r.second+r.openEnd===r.intSeq});
  checks.push({id:"X_preempt_"+t,witness:"★环侧落在非入口／非 $854f 的进入笔逐笔 == 中断回返落进 span 的真退休笔；且每声落在 span 内的中断恰有一笔假退休",
    got:{other:r.enterOther,returned:r.intReturnOther,preemptEdge:r.preemptEdge,intInSpan:r.intInSpan},
    same:r.enterOther===r.intReturnOther&&r.preemptEdge===r.intInSpan});
  checks.push({id:"W_window_"+t,witness:"窗口＝[from,from+frames)：强制写格数 == 格数×窗口帧数（未开强制＝0，即预热段与窗外不写不误）",
    got:{cells:r.forcedCells,writes:r.forcedWrites,expect:r.forcedCells.length*r.frames},
    same:r.forcedWrites===r.forcedCells.length*r.frames});
  checks.push({id:"Y_tail_reentry_"+t,witness:"尾里 jsr $85d3 的每一次调用恰好再进入 span 一次（返回址 ph$1054f）",
    got:{jsr:r.jsr85d3,at854f:r.enterAt854f},same:r.jsr85d3===r.enterAt854f});
}
const checks_fail=checks.filter(c=>!c.same).map(c=>c.id);
const out={schema:"dd2-p127-runs/v1",batch:"P5b127",question:"$8507 派发门进位语义：谁被调用／现场值域／哪个出口",
  tool:"tools/p127_mode_gate_carry.js",bands,rows,checks,checks_fail};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(out,null,1));
if(arg("md")){const L=[];L.push("| 带 | 窗口 | 入口 | JSR 站 | mode 现场 | mode6 笔 | $0359,x 值域（入口现场，不分 mode） | mode6 落点分桶（断因） | C=1 出口 | 假退休/中断 | chimera | fail |");
  L.push("|---|---|---|---|---|---|---|---|---|---|---|---|");
  for(const r of rows){if(r.missing){L.push("| "+r.band+" | (缺件) | | | | | | | | | | |");continue;}
    L.push("| `"+r.band+"` | "+r.from+"+"+r.frames+(r.mode==="idle"?" idle":"")+(r.forcemode!==null&&r.forcemode?" poke$0422="+r.forcemode:"")+(r.mutate?" mut="+r.mutate:"")
      +" | "+r.ent+" | "+r.jsr1+"/"+r.jsr2+" | "+JSON.stringify(r.ent_mode)+" | "+r.m6+" | "+JSON.stringify(r.ent_v)
      +" | v<4:"+r.leg_vlt4+" [7,$12):"+r.leg_0711+" >=$17:"+r.leg_ge17+" 臂A:"+r.leg_armA+" 臂B:"+r.leg_armB+"（环侧腿）"
      +" | "+r.exitC1+" (bcc 读到 C=1:"+r.obsC1+") | "+r.fake+"/"+r.intSeq+" | "+r.otherph+" | "+(r.fail.length?r.fail.map(f=>f.id).join(","):"—")+" |");}
  L.push("");L.push("判据 "+checks.length+" 条，`checks_fail`＝"+(checks_fail.length?checks_fail.join(", "):"空")+"。");
  fs.writeFileSync(arg("md"),L.join("\n")+"\n");}
console.log(JSON.stringify({bands,checks_fail},null,1));
