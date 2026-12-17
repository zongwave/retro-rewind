"use strict";
/* P5b130 汇总：六带 w 件 ↔ p130_static 名册对账＋§8 读数。零规则。
 * 口径：①动态站点⊆静态名册（ip 逐带核）；②读数逐带钉、不报并集当"在用集合"；
 * ③正对照预检：range test 行的边界敏感性（hi 腿承重数／lo 腿承重数）——决定突变电池哪格有牙。
 * 用法: node tools/p130_summarize.js <run目录> <p130_static.json> */
const fs=require("fs"),path=require("path");
const [RD,ST]=process.argv.slice(2);
const st=JSON.parse(fs.readFileSync(ST,"utf8"));
const staticIps=new Set([...st.writes,...st.reads].map(w=>w.ph));
const BANDS=["play1","advL4","play_l12","L06","bossinj","fuzz_long"];
const out={bands:{},roster_violations:[],precheck:{}};
for(const b of BANDS){const j=JSON.parse(fs.readFileSync(path.join(RD,"p5b130_w_"+b+".json"),"utf8"));
  const v=[];const u=[];
  const exactTxt=t=>!/,X|,Y|\(|哑读|\?\(/.test(t); // 确切形态：ea 静态可定
  for(const s of j.sites){const ip=s.site.split(" ")[0];
    if(exactTxt(s.site)){if(!staticIps.has(ip))v.push({kind:"w",b,site:s.site,n:s.n});}
    else u.push({kind:"w",b,site:s.site,n:s.n});}
  for(const s of j.rsites){const ip=s.site.split(" ")[0];
    if(exactTxt(s.site)){if(!staticIps.has(ip))v.push({kind:"r",b,site:s.site,n:s.n});}
    else u.push({kind:"r",b,site:s.site,n:s.n});}
  out.roster_violations.push(...v);
  out.static_open_classes=(out.static_open_classes||[]).concat(u);
  const rt=j.rt.rows||[];
  const pc={rows:rt.length,boundary_lo_eq:rt.filter(r=>r.d16===("0x"+(+r.lo.slice(1)).toString(16))||parseInt(r.d16,16)===parseInt(r.lo,16)).length,
    boundary_hi_minus1:rt.filter(r=>parseInt(r.d16,16)===parseInt(r.hi,16)-1).length,
    out_above:rt.filter(r=>r.outcome==="out_above_or_eq").length,
    out_below:rt.filter(r=>r.outcome==="out_below").length,in_:rt.filter(r=>r.outcome==="in").length,
    hi_leg_load_bearing:rt.filter(r=>r.outcome==="out_above_or_eq").length};
  out.bands[b]={window:j.window,fail:j.identities_fail.length,
    walkEntries:j.totals.walk_entries||0,earlyRts:j.totals.early_c1_rts||0,e0:j.totals.e0_hits||0,
    rtEntries:j.rt.entries,t1:j.totals.t1_ff_leg||0,pokeTouch:j.totals.poke_touch_watch||0,
    rExt:j.totals.r_ext||0,writes:j.wrows.length?undefined:undefined,wN:j.totals.w_na===undefined?undefined:undefined,
    lastWalkEntryF:j.rt.lastWalkEntryF,lastE0F:j.rt.lastE0F,lastRTF:j.rt.lastRTF,
    w_sites:j.sites.map(s=>({site:s.site,n:s.n,vals:s.vals})).slice(0,24),
    r_sites_d01:j.rsites.filter(s=>/lda \$00d[01]|ldx \$00d[01]|ldy \$00d[01]|ora \$00d0|adc \$00d0|sbc \$00d[01]|cmp \$00d[01]|eor \$00d0/.test(s.site)).length,
    r_sites_0653:j.rsites.filter(s=>/\$065[3-9a]/.test(s.site)).map(s=>({site:s.site,n:s.n,rout:s.rout})),
    rt_outcomes:j.rt.outcomes,precheck:pc,join_bad:(j.join&&j.join.bad.length)||0};
}
fs.writeFileSync(path.join(RD,"p5b130_summary.json"),JSON.stringify(out,null,1));
console.log(JSON.stringify(out.roster_violations.length===0?"ROSTER OK":"ROSTER VIOL: "+JSON.stringify(out.roster_violations),null,0));
for(const b of BANDS){const o=out.bands[b];
  console.log(b,"win="+JSON.stringify(o.window),"fail="+o.fail,"walkE="+o.walkEntries,"e0="+o.e0,"rt="+o.rtEntries,"t1="+o.t1,
    "lastWalk="+o.lastWalkEntryF,"lastRT="+o.lastRTF,"poke="+o.pokeTouch,"rExt="+o.rExt,"join_bad="+o.join_bad);
  console.log("   rt_pre:",JSON.stringify(o.precheck),"outcomes:",JSON.stringify(o.rt_outcomes));}
