"use strict";
/* P5b146 电池突变器：node p146_bat_mut.js <kind> <jsonl 副本路径>（就地改值或整行删，不追加注释）。
 * 窗由环境变量 P146_WIN 给（缺省 l12 窗）。 */
const fs=require("fs");
const [kind,F]=process.argv.slice(2);
const L=fs.readFileSync(F,"utf8").trim().split("\n").map(JSON.parse);
let [w0,w1]=[9118,9338];
if(process.env.P146_WIN){const [a,b]=process.env.P146_WIN.split("-").map(Number);w0=a;w1=b;}
const inw=(l)=>("f" in l)&&l.f>=w0&&l.f<w1;
const idxs=(t)=>L.map((l,i)=>l.t===t&&inw(l)?i:-1).filter(i=>i>=0);
const need=(a,kind)=>{ if(!a.length) throw new Error("突变 "+kind+"：窗内无该类型行，拒绝退化成交给 splice(undefined)（会删首行）"); return a; };
const mid=(a)=>a[Math.floor(a.length/2)];
const w=()=>fs.writeFileSync(F,L.map(l=>JSON.stringify(l)).join("\n")+"\n");
switch(kind){
 case "none": break;
 case "drop-spin-site": {const i=mid(need(idxs("s_cd26"),kind));L.splice(i,1);} break;      // 制造"名册外来源的 spin 入口"
 case "spin-f16": {const i=mid(idxs("fcdIn"));L[i].ret=0x1234;} break;            // spin 入口址不在 15 站+1 值域
 case "site-cmd": {const i=mid(need(idxs("s_e214"),kind));L[i].cmd=(L[i].cmd+1)&0xff;} break;
 case "ld-ret-bogus": {const i=mid(idxs("ld20"));L[i].ret=0x1234;} break;
 case "ld-prev-bogus": {const i=mid(idxs("ld20"));L[i].prev="9a9a";} break;
 case "fcdout-prev-bogus": {const i=mid(idxs("fcdOut"));L[i].prev="beef";} break;
 case "fcdout-fall": {const i=mid(idxs("fcdOut"));L[i].via="fall";L[i].prev="fce1";} break;
 case "inject-nmiin": L.unshift({t:"nmiIn",f:w0+10,ec:0,e9:0,f1:0,f0:0}); break;
 case "wcur-val": {const i=mid(idxs("wCur"));L[i].v=(L[i].v+1)&0xff;} break;
 case "wcmd-val": {const i=mid(idxs("wCmd"));L[i].v=(L[i].v+1)&0xff;} break;
 case "tail-count": {const i=mid(need(idxs("t_d875"),kind));L.splice(i,1);} break;          // 破坏 ∑t_* == direct 恒等
 case "green-unconsumed": {const i=mid(idxs("fcdIn"));L[i].e9=(L[i].e9+1)&0xff;
   const j=idxs("frame")[Math.floor(idxs("frame").length/2)];L[j].f1=(L[j].f1+1)&0xff;} break;
 default: throw new Error("unknown kind "+kind);
}
w();
