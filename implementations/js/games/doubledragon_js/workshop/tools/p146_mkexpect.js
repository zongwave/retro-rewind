"use strict";
/* P5b146 期望生成器：从两带跑出的 jsonl **现算** expect.json（勿手改；改了下次生成会盖掉）。
 * 用法: node tools/p146_mkexpect.js l12=<jsonl> advL4=<jsonl> --out evidence/p5b146_expect.json
 * 与 p146_summarize.js 的构造式一一对应（字段顺序即 JSON.stringify 顺序，勿单边改）。 */
const fs=require("fs");
const A=process.argv.slice(2);
const OUT=(()=>{const i=A.indexOf("--out");if(i>=0)return A[i+1];throw new Error("必须 --out");})();
const SRC={};for(const a of A) if(a.includes("=")&&!a.startsWith("--")){const[k,v]=a.split("=");SRC[k]=v;}
const SPIN=["s_cd26","s_cdb7","s_e214","s_ed2b","s_ee96","s_ef37","s_ef90","s_f076","s_f0b5",
            "s_f2be","s_f32c","s_f417","s_f48d","s_f5b0","s_f5c5"];
const TAIL=["t_9507","t_d875","t_ee84","t_ef87"];
const hist=(a)=>a.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
const bands={};
for(const [name,file] of Object.entries(SRC)){
  const L=fs.readFileSync(file,"utf8").trim().split("\n").map(JSON.parse);
  const band=L.find(l=>l.t==="band");
  const rows=L.filter(l=>l.t!=="band"&&l.t!=="tail"&&(!("f" in l)||(l.f>=band.win[0]&&l.f<band.win[1])));
  const W=(t)=>rows.filter(l=>l.t===t);
  const seq=rows.filter(l=>SPIN.includes(l.t)||l.t==="fcdIn");
  const gotCnt=hist(seq.filter(l=>SPIN.includes(l.t)).map(l=>l.t));
  bands[name]={
    tape:band.tape, win:band.win, frames:band.frames, resetFrames:band.resetFrames,
    frameRows:W("frame").length,
    typeHist:hist(rows.map(l=>l.t)),
    spinChain:seq.filter(l=>SPIN.includes(l.t)).map(l=>({f:l.f,site:l.t,ret:l.ret,cmd:l.cmd,fc:l.fc,fd:l.fd,ff:l.ff,ec:l.ec})),
    spinSiteCounts:Object.assign({},Object.fromEntries(SPIN.map(t=>[t,0])),gotCnt),
    spinIdentity:SPIN.map(t=>({site:t,ret:(0x10000+parseInt(t.slice(2),16)+3-0x10000)&0xffff}))
                   .map(o=>({site:o.site,ret:(parseInt(o.site.slice(2),16)+3)&0xffff})),
    ld20:W("ld20"),
    waitTail:[].concat(...TAIL.map(t=>W(t).map(l=>({t,...l})))),
    fcdOut:W("fcdOut"),
    cmdCtxHist:hist([].concat(...SPIN.map(t=>W(t)),...TAIL.map(t=>W(t)),W("ld20")).map(l=>l.cmd)),
    wCmd:W("wCmd").map(({f,v,pre,ph})=>({f,v,pre,ph})),
    wCurValHist:hist(W("wCur").map(l=>l.a+":"+l.v)),
    wCurPhHist:hist(W("wCur").map(l=>String(l.ph)))
  };
}
const names=Object.keys(bands);
if(names.length!==2) throw new Error("要两条带");
const out={_note:"P5b146 期望：由 tools/p146_mkexpect.js 从两带跑出件现算生成，勿手改",
  crossWith:names[1]===Object.keys(bands)[0]?names[1]:names[1], bands};
out.crossWith=names.find(n=>n!==names[0]);
fs.writeFileSync(OUT,JSON.stringify(out,null,1)+"\n");
console.log("写出 "+OUT+"  带="+names.join(",")+"  spinChain="+names.map(n=>bands[n].spinChain.length).join("/")
  +"  ld20="+names.map(n=>bands[n].ld20.length).join("/")+"  fcdOut="+names.map(n=>bands[n].fcdOut.length).join("/"));
