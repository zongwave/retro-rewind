"use strict";
/* P5b143 电池突变器：node p143_bat_mut.js <kind> <jsonl 副本路径>（就地改）。 */
const fs=require("fs");
const [kind,F]=process.argv.slice(2);
const L=fs.readFileSync(F,"utf8").trim().split("\n").map(JSON.parse);
const idxs=(t)=>L.map((l,i)=>l.t===t?i:-1).filter(i=>i>=0);
const w=()=>fs.writeFileSync(F,L.map(l=>JSON.stringify(l)).join("\n")+"\n");
const mid=(a)=>a[Math.floor(a.length/2)];
const find=(t,f,pred)=>{for(const l of L)if(l.t===t&&l.f===f&&(!pred||pred(l)))return l;throw new Error("notfound "+t+"@"+f);};
switch(kind){
 case "none": break;
 case "dropchain": L.splice(mid(idxs("chain")),1); break;
 case "injectfw43": {const r=L[idxs("fwC43")[5]];L.unshift({...r});} break;
 case "drophead": L.splice(mid(idxs("head")),1); break;
 case "head-in-starve": {const h=L[idxs("head")[3]];L.unshift({t:"head",f:9200,lap:h.lap});} break;
 case "bogus-w4a5": {const h=L[idxs("head")[0]];L.unshift({t:"W4a5",f:9200,lap:h.lap,pre:0,post:1,ph:0x99999,x:0,y:0,a:0,boot:1});} break;
 case "head-in-title": L.unshift({t:"head",f:34500,lap:14237}); break;
 case "dropring": L.splice(mid(idxs("ring")),1); break;
 case "break-reentry": {const f43=L.filter(l=>l.t==="fwC43");
   for(let i=1;i<f43.length;i++)if(f43[i].ret===0xedc3&&f43[i-1].ret===0xedc3&&f43[i-1].f===f43[i].f){f43[i].lap+=1;break;}
 } break;
 case "green-unconsumed": {const l=L.find(l=>l.t==="frame");l.s34=0x5a;} break;
 default: throw new Error("unknown kind "+kind);
}
w();
