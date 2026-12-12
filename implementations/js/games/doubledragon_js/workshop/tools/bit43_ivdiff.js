"use strict";
/* P5b52 干预对照：基线 jsonl vs 干预 jsonl
 * (1) 第一条 IV 之前的事件流必须逐行相同（证明干预机器本身没有副作用；假手术还要全局读数不变）
 * (2) 逐命中现场：IV 前一次同槽派发 bit7、IV 后同槽第一次 STA $4a,x 是否出现（装载）、距离多少事件
 * (3) 全局读数：装载站 S 总数、D 总数、位侧事件分类
 * 用法: node tools/bit43_ivdiff.js <基线.jsonl> <干预.jsonl> --site ph$0a02a --slot 0 --label e1 */
const fs=require("fs");
const argv=process.argv.slice(2); const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const [A,B]=argv.filter(a=>!a.startsWith("--"));
if(!A||!B) throw new Error("用法: bit43_ivdiff.js <基线> <干预> [--site 址] [--slot n] [--label 名]");
const SITE=arg("--site",null), SLOT=Number(arg("--slot","-1")), LABEL=arg("--label","iv");
const rd=(f)=>fs.readFileSync(f,"utf8").trim().split("\n").map(x=>JSON.parse(x)).sort((a,b)=>a.s-b.s);
const la=rd(A), lb=rd(B);
const key=(l)=>JSON.stringify(Object.fromEntries(Object.entries(l).filter(([k])=>k!=="s")));
const firstIV=lb.findIndex(l=>l.t==="IV");
if(firstIV<0){ console.log("["+LABEL+"] 干预一次没命中＝实验没有牙"); process.exit(1); }
const cut=lb[firstIV].s;
/* 前缀比较要先把 IV 记录本身摘掉：IV 行是干预流独有的（同一条总线写在基线里是一行 B），
 * 不摘就会把「流里多了一行 IV」误算成内容差异——本工具首版就是这么误报 FAIL 的。*/
const pa=la.filter(l=>l.t!=="IV"&&l.s<cut), pb=lb.filter(l=>l.t!=="IV"&&l.s<cut);
let n=Math.min(pa.length,pb.length), same=0; const firstBad=[];
for(let i=0;i<n;i++){ if(key(pa[i])===key(pb[i])) same++; else if(firstBad.length<3) firstBad.push({f:pa[i].f,a:key(pa[i]).slice(0,90),b:key(pb[i]).slice(0,90)}); }
console.log(`## ${LABEL}  干预命中 ${lb.filter(l=>l.t==="IV").length} 次  site=${SITE||"(未给)"} slot=${SLOT}`);
console.log(`(1) 第一条 IV 之前的事件流（不含 IV 行本身）：基线 ${pa.length} 条／干预 ${pb.length} 条，逐行相同 ${same}  ⇒ ${pa.length===pb.length&&same===n?"PASS（干预机器无副作用）":"FAIL"}`);
if(firstBad.length) console.log("    首个不同="+JSON.stringify(firstBad[0]));
/* (2) 逐命中现场（只算被指定槽；未指定站点时按 IV 自己的 site/slot 记账）*/
const ivs=lb.filter(l=>l.t==="IV");
console.log("| f | 槽 | 干预站点 | 干预 | 干预前同槽派发 bit7 | 干预后同槽首次装载 | 相隔事件 | 基线同槽同区间装载 |");
console.log("|---|---|---|---|---|---|---|---|");
for(const v of ivs){
  const dp=la.filter(l=>l.t==="D"&&l.slot===v.slot&&l.s<v.s).pop();
  const nxt=lb.filter(l=>l.t==="S"&&l.slot===v.slot&&l.s>v.s)[0];
  const baseNxt=la.filter(l=>l.t==="S"&&l.slot===v.slot&&l.s>v.s)[0];
  const gap=nxt?(nxt.s-v.s):"-";
  console.log(`| ${v.f} | ${v.slot} | ${v.site} | ${(v.orig?"假手术":(v.force?"force1":"force0"))} | ${dp?dp.bit7:"无"} | ${nxt?nxt.site+"(f"+nxt.f+")":"无"} | ${gap} | ${baseNxt?baseNxt.site+"(f"+baseNxt.f+")":"无"} |`); }
/* (3) 全局读数 */
const stat=(ls)=>{ const c={}; for(const l of ls) c[l.t]=(c[l.t]||0)+1;
  const chg={}; for(const l of ls) if(l.t==="Y") chg[l.chg]=(chg[l.chg]||0)+1;
  const dEnd={}; for(const l of ls) if(l.t==="D"&&l.slot===SLOT) dEnd[l.bit7]=(dEnd[l.bit7]||0)+1;
  return {S:c.S||0,D:c.D||0,Y:c.Y||0,B:c.B||0,chg,b7slotSLOT:dEnd}; };
const sa=stat(la), sb=stat(lb);
console.log(`(3) 全局读数 基线 ${JSON.stringify(sa)}`);
console.log(`    全局读数 干预 ${JSON.stringify(sb)}`);
const isOrig=ivs.every(v=>v.orig);
if(isOrig) console.log(`(4) 假手术 ⇒ 全局读数应完全相同：S ${sa.S===sb.S?"同":"差"+(sb.S-sa.S)}、D ${sa.D===sb.D?"同":"差"+(sb.D-sa.D)}、位侧 ${JSON.stringify(sa.chg)} vs ${JSON.stringify(sb.chg)} ⇒ ${sa.S===sb.S&&sa.D===sb.D&&JSON.stringify(sa.chg)===JSON.stringify(sb.chg)?"PASS":"FAIL"}`);
else console.log(`(4) 装载站总数变化 ${sa.S} → ${sb.S}（差 ${sb.S-sa.S}）；槽 ${SLOT} 的派发 bit7 分布 ${JSON.stringify(sa.b7slotSLOT)} → ${JSON.stringify(sb.b7slotSLOT)}`);
