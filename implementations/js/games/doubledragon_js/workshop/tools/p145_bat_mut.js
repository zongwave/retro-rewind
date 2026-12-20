"use strict";
/* P5b145 电池突变器：node p145_bat_mut.js <kind> <jsonl 副本路径>（就地改；整行删或就地改值）。 */
const fs=require("fs");
const [kind,F]=process.argv.slice(2);
const L=fs.readFileSync(F,"utf8").trim().split("\n").map(JSON.parse);
const E=JSON.parse(fs.readFileSync(__dirname+"/../evidence/p5b145_expect.json","utf8"));
let w0=9118,w1=9338; // 突变只施于 l12 窗（advL4 用 setWin 前置 kind 或 cross cell 换文件序）
if(process.env.P145_WIN){const [a,b]=process.env.P145_WIN.split("-").map(Number);w0=a;w1=b;}
const inw=(l)=>("f" in l)&&l.f>=w0&&l.f<w1;
const idxs=(t)=>L.map((l,i)=>l.t===t&&inw(l)?i:-1).filter(i=>i>=0);
const mid=(a)=>a[Math.floor(a.length/2)];
const w=()=>fs.writeFileSync(F,L.map(l=>JSON.stringify(l)).join("\n")+"\n");
switch(kind){
 case "none": break;
 case "pulled-off": {const i=mid(idxs("quickRts"));L[i].pulled=(L[i].pulled+1)&0xffff;} break;
 case "drop-fcdin": {const i=mid(idxs("fcdIn"));L.splice(i,1);} break;
 case "wec-val": {const i=mid(idxs("wEc"));L[i].v=(L[i].v+1)&0xff;} break;
 case "pq-ec": {const i=mid(idxs("pQuick"));L[i].ec=64;} break;
 case "drop-nmion": {const i=mid(idxs("nmiOn"));L.splice(i,1);} break;
 case "fcdout-bogus": {const i=mid(idxs("fcdOut"));L[i].prev="9999";} break;
 case "fcdout-fce1": {const i=mid(idxs("fcdOut"));L[i].prev="fce1";} break;
 case "inject-nmiin": L.unshift({t:"nmiIn",f:w0+10,ec:0,e9:0,f1:0,f0:0}); break;
 case "pb7c-prev": {const i=idxs("pB7c")[0];L[i].prev="ff65";} break;
 case "green-unconsumed": {const i=idxs("isExit")[0];L[i].ec=(L[i].ec+1)&0xff;
   const j=idxs("wE9")[0];L[j].pre=(L[j].pre+1)&0xff;} break;
 default: throw new Error("unknown kind "+kind);
}
w();
