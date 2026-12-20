"use strict";
/* P5b144 电池突变器：node p144_bat_mut.js <kind> <jsonl 副本路径>（就地改；整行删或就地改值，勿插同型新行伪装）。 */
const fs=require("fs");
const [kind,F]=process.argv.slice(2);
const L=fs.readFileSync(F,"utf8").trim().split("\n").map(JSON.parse);
const idxs=(t)=>L.map((l,i)=>l.t===t?i:-1).filter(i=>i>=0);
const w=()=>fs.writeFileSync(F,L.map(l=>JSON.stringify(l)).join("\n")+"\n");
const mid=(a)=>a[Math.floor(a.length/2)];
switch(kind){
 case "none": break;
 case "head-in-starve": {const h=L[idxs("head")[0]];L.unshift({t:"head",f:9200,lap:h.lap});} break;
 case "drop-d6d0-starve": {const i=idxs("d6d0").find(i=>L[i].f>=9118&&L[i].f<9338);if(i<0)throw new Error("饥饿窗无 d6d0");L.splice(i,1);} break;
 case "bogus-w063f": L.unshift({t:"W063f",f:9200,lap:0,pre:0,post:128,ph:0x99999,x:0,y:0,a:0,boot:1}); break;
 case "w0422-ph": {const i=idxs("W0422")[0];L[i].ph=0x99999;} break;
 case "wf1-ph": {const i=idxs("Wf1").find(i=>L[i].ph===0x1eb60);if(i<0)throw new Error("无 1eb60");L[i].ph=0x1ebf8;} break;
 case "f1-zero": {const i=idxs("frame").find(i=>L[i].f>=9118&&L[i].f<9338&&L[i].f1!==0);if(i<0)throw new Error("窗内无 f1≠0");L[i].f1=0;} break;
 case "drop-land": {const i=idxs("land")[0];L.splice(i,1);} break;
 case "d0exit-a": {const i=idxs("d0exit")[1];if(!i&&i!==0)throw new Error("d0exit 不足 2 行");L[i].a=0x55;} break;
 case "inject-ramrun": L.unshift({t:"ramrun",f:9200,pc:"1234",prev:"9513",sp:0xfb}); break;
 case "cross-wait1": {const i=idxs("wait1")[0];L[i].f+=1;} break;
 case "green-unconsumed": {const l=L.find(l=>l.t==="WE0"||l.t==="frame");if(l.t==="WE0")l.x=0x5a;else l.e8=(l.e8+1)&0xff;} break;
 default: throw new Error("unknown kind "+kind);
}
w();
