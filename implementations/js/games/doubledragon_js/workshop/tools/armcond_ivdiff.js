"use strict";
/* P5b51 干预对照：基线 jsonl vs 干预带 jsonl。
 * 三条独立读数：
 *  (1) 前缀一致性：第一条 IV 之前的事件流（剔除 IV/IR 自身）必须逐行相同 ⇒ 干预机器本身无副作用；
 *  (2) 逐次命中的现场对照：那次派发所在帧、那个槽，守卫走向与站点 STA 是否出现（按 --guard/--site 指定）；
 *  (3) 全局读数：D/route、守卫两腿、站点 STA 的总数变化方向必须与预测一致。
 * 用法: node tools/armcond_ivdiff.js 基线.jsonl 干预.jsonl --site ph$08681 --guard ph$866d --slot 0 [--label E1] */
const fs=require("fs");
const A=process.argv.slice(2),arg=(n,d)=>{const i=A.indexOf(n);return i>=0?A[i+1]:d;};
const rd=(f)=>fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map(JSON.parse);
const BASE=rd(A[0]), IV=rd(A[1]);
const SITE=arg("--site",null), GUARD=arg("--guard",null), SLOT=Number(arg("--slot","0"));
const strip=(L)=>L.filter(l=>l.t!=="IV"&&l.t!=="IR");
const key=(l)=>JSON.stringify(l);
const ivs=IV.filter(l=>l.t==="IV"), irs=IV.filter(l=>l.t==="IR");
const O=[]; const say=(x)=>O.push(x);
say("## "+(arg("--label",""))+"  干预命中 "+ivs.length+" 次  还原 "+irs.length+
    " 次（守卫腿 "+irs.filter(r=>r.how==="guard-leg").length+"／同槽下一次派发兜底 "+irs.filter(r=>r.how==="backstop").length+"）");
/* (1) 前缀一致性 */
{ const first=ivs.length?ivs[0].s:Infinity;
  const bp=strip(BASE).filter(l=>l.s<first), ip=strip(IV).filter(l=>l.s<first);
  let same=0, firstDiff=-1;
  for(let i=0;i<Math.max(bp.length,ip.length);i++){ if(key(bp[i])===key(ip[i])) same++; else if(firstDiff<0) firstDiff=i; }
  say("(1) 第一条 IV 之前的事件流：基线 "+bp.length+" 条／干预 "+ip.length+" 条，逐行相同 "+same+
      "  ⇒ "+(bp.length===ip.length&&firstDiff<0?"PASS（干预机器无副作用）":"FAIL 首个差异在第 "+firstDiff+" 条"));
}
/* (2) 逐次命中现场 */
const evIn=(L,f,pred)=>L.filter(l=>l.f===f&&pred(l));
say("");
say("| f | 槽 | 干预 | 基线守卫走向 | 干预守卫走向 | 基线站点 STA | 干预站点 STA |");
say("|---|---|---|---|---|---|---|");
let fallToTaken=0,takenToFall=0,staGone=0,staNew=0;
for(const v of ivs.slice(0,24)){
  const gB=evIn(BASE,v.f,b=>b.t==="B"&&b.br===GUARD&&b.slot===SLOT).map(b=>b.side).join("+")||"—";
  const gI=evIn(IV,v.f,b=>b.t==="B"&&b.br===GUARD&&b.slot===SLOT).map(b=>b.side).join("+")||"—";
  const sB=evIn(BASE,v.f,s=>s.t==="S"&&s.site===SITE&&s.slot===SLOT).length;
  const sI=evIn(IV,v.f,s=>s.t==="S"&&s.site===SITE&&s.slot===SLOT).length;
  if(gB==="fall"&&gI==="taken") fallToTaken++;
  if(gB==="taken"&&/fall/.test(gI)) takenToFall++;
  if(sB>0&&sI===0) staGone++;
  if(sB===0&&sI>0) staNew++;
  say("| "+v.f+" | "+v.slot+" | "+(v.orig?"假手术":"force="+v.force)+" | "+gB+" | "+gI+" | "+sB+" | "+sI+" |");
}
/* (3) 全局读数 */
const g=(L,t,f)=>L.filter(l=>l.t===t&&(!f||f(l))).length;
say("");
say("(3) 全局：派发 D "+g(BASE,"D")+"→"+g(IV,"D")+"；守卫 "+GUARD+" taken "+
    g(BASE,"B",b=>b.br===GUARD&&b.side==="taken")+"→"+g(IV,"B",b=>b.br===GUARD&&b.side==="taken")+
    "，fall "+g(BASE,"B",b=>b.br===GUARD&&b.side==="fall")+"→"+g(IV,"B",b=>b.br===GUARD&&b.side==="fall")+
    "；站点 "+SITE+" STA "+g(BASE,"S",s=>s.site===SITE)+"→"+g(IV,"S",s=>s.site===SITE));
say("    命中里 fall→taken "+fallToTaken+" 次／taken→fall "+takenToFall+" 次；站点 STA 消失 "+staGone+
    " 次／新出现 "+staNew+" 次（表只列前 24 次命中）");
console.log(O.join("\n"));
