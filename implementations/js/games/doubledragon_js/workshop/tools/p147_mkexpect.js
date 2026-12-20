"use strict";
/* P5b147 expect 生成器：从 run_v2 的九带 jsonl 现算生成 evidence/p5b147_expect.json（唯一事实源＝件本身）。
 * 用法：node tools/p147_mkexpect.js <band>=<jsonl> ... */
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const STATIC=JSON.parse(fs.readFileSync(path.join(W,"evidence/p5b147_w4a5_static.json"),"utf8"));
const out={schema:"dd2-w4a5-expect/v1",staticSha:null,bands:{}};
for(const a of process.argv.slice(2)){ const [tag,file]=a.split("=");
  const L=fs.readFileSync(file,"utf8").trim().split("\n").map(JSON.parse);
  const tail=L.filter(l=>l.t==="tail").pop(); if(!tail) throw new Error(tag+" 无 tail");
  const sites={}; for(const k in tail.siteArrivals) sites[k.replace("site:","")]=tail.siteArrivals[k];
  const STA=STATIC.sites.filter(s=>s.mn==="STA"); const staPost={};
  for(const s of STA){ const c=tail.census.find(x=>x.ph===(s.ph+3).toString(16));
    if(c&&c.n>0&&c.n<=5&&c.first.length===c.n) staPost[s.phHex]=[...new Set(c.first.map(x=>x.v))].sort((a,b)=>a-b); }
  out.bands[tag]={tape:tail.tape,frames:tail.frames,boots:tail.boots,
    w4a5Total:tail.w4a5Total,
    siteArrivals:sites,
    census:tail.census.filter(c=>/^[0-9a-f]+$/.test(c.ph)).map(c=>({ph:c.ph,n:c.n,deltas:c.deltas})),
    staPost:staPost,
    pinfail:tail.pinfail}; }
fs.writeFileSync(path.join(W,"evidence/p5b147_expect.json"),JSON.stringify(out,null,1));
console.log("写出 evidence/p5b147_expect.json 带数="+Object.keys(out.bands).length);
