"use strict";
/* P5b59 探针（只读，不进判据）：把臂归属账里三件需要人眼复核的事打印出来。
 * ① 站点助记符普查：写 $43/$45/$3c/$6c 的 219 个已证站点里 sta/sty/inc 各多少，非 sta 的是谁。
 * ② 四个 sty 站按 Y 重算的臂候选 vs 各带观测到的 post。
 * ③ 带 2 的 ph$1037e 逐笔明细＋该段字节反汇编＝C42 规则的字节证人。
 * 用法：node evidence/p5b59_probe_arm.js <带0> <带1> <带2> <带3> [带号2 用作 C42 明细] */
const fs=require("fs");
const SS=require("../tools/selector_static.js");
const hex2=(n)=>n.toString(16).padStart(2,"0");
const RErw=/^I([0-6]):(ph\$[0-9a-f]{5}|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/;
const files=process.argv.slice(2);
if(files.length<4) throw new Error("用法: p5b59_probe_arm.js <带0> <带1> <带2> <带3>");
for(const f of files) if(!fs.existsSync(f)) throw new Error("输入不存在: "+f);
const readTape=(f)=>{ const rw=[]; for(const l of fs.readFileSync(f,"utf8").trim().split("\n")){ const r=JSON.parse(l);
  for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RErw.exec(t); if(!m) throw new Error("rw 解析失败: "+t);
    rw.push({f:r.f,slot:+m[1],w:m[2],pre:parseInt(m[3],16),post:parseInt(m[4],16),ord:+m[5]}); } } return rw; };
const tapes=files.map(f=>({f,rw:readTape(f)}));
console.log("① 站点助记符普查（SS.allSites）");
const A=[...SS.allSites]; const by={};
for(const s of A){ const d=SS.dec(s.ip); by[d.mn]=(by[d.mn]||0)+1; }
console.log(`   站点总数 ${A.length}；助记符分布 ${JSON.stringify(by)}`);
console.log(`   地址基数分布 ${Object.entries(A.reduce((a,s)=>{a["0x"+s.base.toString(16)]=(a["0x"+s.base.toString(16)]||0)+1;return a;},{})).sort((x,y)=>y[1]-x[1]).map(([k,v])=>k+"="+v).join(" ")}`);
const nonSta=A.filter(s=>SS.dec(s.ip).mn!=="sta").map(s=>SS.dec(s.ip));
for(const d of nonSta){ const r=SS.routineAt(d.ph); console.log(`   非 sta：ph$${d.ph.toString(16).padStart(5,"0")} ${d.text}  ${r?r.name:"未归属"}`); }
console.log("");
console.log("② sty 站按 Y 重算的臂候选 vs 各带观测 post（Y-alts 来自写指令之前的 ldy #imm 并集）");
const STY=["ph$184af","ph$1827a","ph$182aa","ph$182f1"];
for(const w of STY){ const ph=parseInt(w.slice(3),16); const r=SS.routineAt(ph);
  const fy=SS.feederOf(ph,"Y"), fa=SS.feederOf(ph,"A");
  const obs=tapes.map(t=>{ const m=new Map(); for(const e of t.rw) if(e.w===w) m.set(e.post,(m.get(e.post)||0)+1);
    return [...m.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>hex2(k)+"×"+v).join(" "); });
  console.log(`   ${w} ${r?r.name:"未归属"}`);
  console.log(`      Y-alts [${(fy.alts||[]).map(hex2).sort().join(",")}]  kind=${fy.kind}`);
  console.log(`      A-alts [${(fa.alts||[]).map(hex2).sort().join(",")}]  kind=${fa.kind}   ← P5b58 用的是这一列，对 sty 站不可用`);
  obs.forEach((o,i)=>console.log(`      带${i} 观测 post ${o||"（本带 0 笔）"}`)); }
console.log("");
console.log("③ ph$10368..ph$1037e 字节反汇编（C42 规则的字节证人）");
for(let pc=0x10368;pc<=0x1037e;){ const d=SS.dec(pc); console.log(`   ph$${pc.toString(16)}  ${d.bytes}  ${d.text}`); pc+=d.len; }
const armRule=(pre)=>{ const v=pre&0x7f; return v===0x6a?0x6b:v===0x6b?0x65:0x6a; };
console.log("   规则读法：v=pre&$7f；v===$6a→$6b；v===$6b→$65；否则→$6a");
for(const t of tapes){ const ev=t.rw.filter(e=>e.w==="ph$1037e");
  console.log(`   ${t.f} 的 ph$1037e 写入 ${ev.length} 笔`);
  for(const e of ev) console.log(`      f${e.f} s${e.slot} ord${e.ord}  pre ${hex2(e.pre)} → post ${hex2(e.post)}   规则→ ${hex2(armRule(e.pre))} ${armRule(e.pre)===e.post?"HIT":"MISS"}`); }
