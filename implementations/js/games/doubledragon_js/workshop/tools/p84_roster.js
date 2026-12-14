"use strict";
/* P5b84 名册：把事件流里出现过的写手指令起始址逐站映射到交付层 idiom 例程名。
 * 名字唯一出处＝idiom/*.js 的 routines[].spans（与 tools/selector_static.js 同一张覆盖表）；
 * 本工具不猜名字，映射不到就打 UNOWNED 并在结尾计数，未归属>0 时退出码 1。
 * 用法: node tools/p84_roster.js --in /tmp/p84/v2_tape_advL4.jsonl [...] --out evidence/p84_roster.json */
const fs=require("fs"),path=require("path");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
let ins=[];
{ const i=argv.indexOf("--in"); if(i<0) throw new Error("缺 --in <事件流 jsonl>（可多个，--out 之前）");
  ins=[]; for(let j=i+1;j<argv.length&&argv[j].indexOf("--")!==0;j++) ins.push(argv[j]); }
if(ins.length) ins.forEach((f)=>{ if(!fs.existsSync(f)) throw new Error("输入不存在 "+f); });
if(!ins.length) throw new Error("缺 --in <事件流 jsonl>（可多个，--out 之前）");
const stations={};
for(const f of ins){
  for(const line of fs.readFileSync(f,"utf8").split("\n")){ if(!line.trim()) continue;
    const e=JSON.parse(line);
    const role=e.t==="W"?"writer":(e.t==="K"?"caller":null);
    if(!role) continue;
    const raw=e.t==="W"?e.ip:e.jsrSite; if(!raw) continue;
    const ph=parseInt(String(raw).replace("ph$",""),16);
    const r=SS.routineAt(ph); const key=String(raw);
    const rec=stations[key]||(stations[key]={ip:key,role,txt:e.txt||"jsr",base:e.base||"",idx:e.idx||"",
      fam:e.fam||null,routine:r?r.name:null,spans:r?r.spans:null,writes:0,tapes:{}});
    if(role==="writer"){ rec.writes++; const bk=e.tape||path.basename(f);
      rec.tapes[bk]=(rec.tapes[bk]||0)+1; }
    else rec.writes++;
    if(!rec.routine&&r){ rec.routine=r.name; rec.spans=r.spans; } } }
const keys=Object.keys(stations).sort();
const unowned=keys.filter((k)=>!stations[k].routine);
const out={schema:"dd2-ylet-roster/v1",stations:keys.map((k)=>stations[k]),
  counts:{stations:keys.length,owned:keys.length-unowned.length,unowned:unowned.length}};
fs.writeFileSync(arg("--out","/tmp/p84_roster.json"),JSON.stringify(out,null,1)+"\n");
console.log("[名册] 写手站 "+keys.length+" 个／已归属 "+out.counts.owned+"／未归属 "+unowned.length);
for(const k of keys) console.log("   "+k+" "+stations[k].txt+" ["+stations[k].fam+"] = "+stations[k].writes
  +" 笔 → "+(stations[k].routine||"UNOWNED"));
if(unowned.length) process.exit(1);
