"use strict";
/* P5b147 分析器（离线只读）。用法: node tools/p147_summarize.js <jsonl> --expect evidence/p5b147_expect.json --band 名
 * 判据：
 *  C0 census writer 归属：每个 writer ph 必落 {站点+3}∪{别名+3}∪{bootfill 观测 ph$1fd7d＝真写 ph$1fd7b sta ($04),Y}；名册外＝FAIL。
 *  C0b 别名行字节对拍（P5b151）：逐行 ROM 字节＝(mn,form) 独立字面表＋窄窗站集从 ROM 重推全等＋正对照 ph$3f9dd；--static 可换件面供电池突变。
 *  C1 RMW/STA 笔数闭合：INC/DEC 站点 census.ph+3.n＝2×到达 且 delta 直方＝{0:a,1:a}／{0:a,ff:a}；STA＝1×到达。
 *  C2 正对照：全局两条——Σw_inc@1edef>0 且 Σw_inc@1f434>0（expect 内任一非零即可，本带按钉）。
 *  C3 站点到达/pinfail 逐带钉（含 0）；STA/DEC/spin 六站在 play1/l12/advL4/boss/fuzz/menu/pause/over 的 0 与非 0 全部由钉锁死。
 *  C4 样例行语义：INC post＝pre+1；DEC post＝pre−1；STA post∈expect 允许值集（1f0d7＝{60}；192c2＝{40}）。
 *  C5 带口径：tape/frames/boots 钉＋总量恒等 Σcensus.n＝bootfill＋Σ(mult×到达)。 */
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
/* P5b151：C0b 用 ROM。副本可在别的目录跑（电池 reg/work 结构），回退到 ../tools/（该结构里是符号链接）。 */
let ROMB; try{ ROMB=require("./paramlife_static.js").prg; }
catch(e){ ROMB=require(path.join(W,"tools","paramlife_static.js")).prg; }
const FILE=process.argv[2];
const getArg=(n)=>{const i=process.argv.indexOf(n); return i>=0?process.argv[i+1]:null;};
const EXPF=getArg("--expect"); const BAND=getArg("--band")||"?";
if(!EXPF) throw new Error("必须 --expect（无钉不跑）");
const EXP=JSON.parse(fs.readFileSync(EXPF,"utf8"));
const E=EXP.bands[BAND]; if(!E) throw new Error("expect 无带 "+BAND);
const STATICF=getArg("--static")||path.join(W,"evidence/p5b147_w4a5_static.json");
const STATIC=JSON.parse(fs.readFileSync(STATICF,"utf8"));
const L=fs.readFileSync(FILE,"utf8").trim().split("\n").map(JSON.parse);
const tail=L.filter(l=>l.t==="tail").pop();
const fails=[];const fail=(m)=>{fails.push(m);console.log("FAIL "+m);};
const ok=(m)=>console.log("PASS "+m);
const ROSTER=new Map(); for(const s of STATIC.sites) ROSTER.set(((s.ph+3)>>>0).toString(16),s);
const ALIAS=new Set(STATIC.aliasCandidates.map(a=>(a.ph+3).toString(16)));
const BOOT=new Set(["1fd7d"]);
const MULT={INC:2,DEC:2,STA:1};
/* P5b151 C0b 别名行字节对拍：P5c81③ 发现生成器 opcode 表把 0xb9＝LDA abs,Y 误记成 STA abs,Y（19 行装载混进候选），
   修正后本腿用独立 opcode 字面表（与生成器 IP 表两处独立字面）逐行验 ROM 字节，并从 ROM 独立重推窄窗站集与件面对。
   正对照 ph$3f9dd（唯一在旧新两表都站得住的 STX 行）缺席即红＝空表不放行。 */
const ALIAS_OP={"STA abs,Y":0x99,"STA abs,X":0x9d,"STX abs,Y":0x9e,"STY abs,X":0x9c,
  "ASL abs,X RMW":0x1e,"ROL abs,X RMW":0x3e,"LSR abs,X RMW":0x5e,"ROR abs,X RMW":0x7e,
  "DEC abs,X RMW":0xde,"INC abs,X RMW":0xfe};
{ let bad=0;
  if(!(STATIC.aliasCandidates||[]).length) {bad++;fail("C0b 别名面为空（空面不放行）");}
  else for(const a of STATIC.aliasCandidates){
    const want=ALIAS_OP[a.mn+" "+a.form];
    if(want===undefined){bad++;fail("C0b "+a.phHex+" 类别 "+a.mn+" "+a.form+" 不在对拍表");continue;}
    if(ROMB[a.ph]!==want){bad++;fail("C0b "+a.phHex+" 字节 $"+ROMB[a.ph].toString(16)+" ≠ "+a.mn+" "+a.form+"（$"+want.toString(16)+"）");}
    const base=ROMB[a.ph+1]|(ROMB[a.ph+2]<<8);
    if("$"+base.toString(16).padStart(4,"0")!==a.base){bad++;fail("C0b "+a.phHex+" base "+a.base+" ≠ 件外重读 $"+base.toString(16));}
  }
  const TGT=0x04a5,LO=TGT-0x20; const scan=new Set();
  for(const k of Object.values(ALIAS_OP)) for(let i=0;i<ROMB.length-2;i++) if(ROMB[i]===k){
    const bb=ROMB[i+1]|(ROMB[i+2]<<8); if(bb>=LO&&bb<=TGT) scan.add(i.toString(16)); }
  const art=new Set(STATIC.aliasCandidates.map(a=>(a.ph>>>0).toString(16)));
  const miss=[...scan].filter(x=>!art.has(x)), extra=[...art].filter(x=>!scan.has(x));
  if(miss.length||extra.length){bad++;fail("C0b 窄窗站集与 ROM 重推不符 缺="+miss.join(",")+" 多="+extra.join(",")+"（ROM 侧 "+scan.size+" 站）");}
  if(!art.has("3f9dd")){bad++;fail("C0b 正对照 ph$3f9dd 不在别名面");}
  if(!bad) ok("C0b 别名字节对拍 n="+art.size+" 与 ROM 重推站集全等 正对照 3f9dd 在位");
}
/* P5b148：递归规范化序列化（对象按键名排序）。给 C3 用——两处对象由不同代码路径产生，
   键序不是我要断言的东西；用 JSON.stringify 直出比＝把发射顺序也钉进去了。 */
const canon=(v)=>Array.isArray(v)?("["+v.map(canon).join(",")+"]")
  :(v&&typeof v==="object")?("{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+canon(v[k])).join(",")+"}")
  :JSON.stringify(v);
/* C0 */
{ let bad=[];
  for(const c of tail.census.filter(c=>/^[0-9a-f]+$/.test(c.ph))){ const obs=c.ph;
    const s=/^[0-9a-f]+$/.test(obs)?ROSTER.get(obs):null;
    if(!s && !ALIAS.has(obs) && !BOOT.has(obs)) bad.push(`$${obs} n=${c.n} back=${JSON.stringify(c.back)}`); }
  bad.length?fail(`C0 名册外 writer ${bad.length}：${bad.slice(0,4).join(" | ")}`):ok(`C0 census writer ${tail.census.length} 个全部归属（名册∪别名∪bootfill）`); }
/* C1＋C3到达＋C5 */
{ const A=(ph)=>tail.siteArrivals["site:"+ph]||0;
  const EA=(ph)=>(E.siteArrivals[String(ph)]||0);
  let sum=0; for(const c of tail.census.filter(c=>/^[0-9a-f]+$/.test(c.ph))) sum+=c.n;
  if(sum!==tail.w4a5Total) fail(`C5 Σcensus.n=${sum} ≠ w4a5Total=${tail.w4a5Total}`);
  const boot=(tail.census.find(c=>c.ph==="1fd7d")||{n:0}).n;
  let acc=boot,errs=0;
  for(const s of STATIC.sites){ const obs=(s.ph+3).toString(16);
    const c=tail.census.find(x=>x.ph===obs)||{n:0,deltas:{}};
    const a=A(s.ph);
    if(a!==EA(s.ph)){fail(`C3 ${s.phHex} 到达 ${a} ≠钉 ${EA(s.ph)}`);continue;}
    const want=(MULT[s.mn]||1)*a;
    if(c.n!==want){errs++;fail(`C1 ${s.phHex}(${s.mn}) census=${c.n} ≠ ${MULT[s.mn]}×到达${a}=${want}`);}
    if(s.mn==="INC"&&a){const d=c.deltas;if(!((d[0]||0)===a&&(d[1]||0)===a)){errs++;fail(`C1 ${s.phHex} INC delta≠{0:${a},1:${a}} 实=${JSON.stringify(d)}`);}}
    if(s.mn==="DEC"&&a){const d=c.deltas;if(!((d[0]||0)===a&&(d[255]||0)===a)){errs++;fail(`C1 ${s.phHex} DEC delta≠{0:${a},ff:${a}} 实=${JSON.stringify(d)}`);}}
    acc+=c.n; }
  if(acc!==tail.w4a5Total) fail(`C5 恒等式 bootfill+Σ站点=${acc} ≠ total=${tail.w4a5Total}`);
  if(!errs&&acc===tail.w4a5Total) ok(`C1+C3+C5 RMW 闭合＋到达按钉＋总量恒等（Σ=${tail.w4a5Total}）`); }
/* C2 */
{ const A=(ph)=>tail.siteArrivals["site:"+ph]||0;
  const EA=(ph)=>(E.siteArrivals[String(ph)]||0);
  const inc1=A(0x1f434),inc2=A(0x1edef);
  let bad=0;
  if(inc1!==EA(0x1f434)){bad++;fail(`C2 装载环到达 ${inc1} ≠钉 ${EA(0x1f434)}`);}
  if(inc2!==EA(0x1edef)){bad++;fail(`C2 tickinc 到达 ${inc2} ≠钉 ${EA(0x1edef)}`);}
  !bad&&ok(`C2 正对照按钉（1f434=${inc1} 1edef=${inc2}）`); }
/* C3 pinfail */
{ const pk=canon(tail.pinfail||{}), pe=canon(E.pinfail||{});   // P5b148：递归按键序规范化——原用 JSON.stringify 直出，键插入顺序被算进断言
  pk===pe?ok("C3 pinfail 直方与钉全等（键序不参与断言）"):fail(`C3 pinfail 不等 ${pk} vs ${pe}`); }
/* C4 */
{ let n=0,bad=0;
  for(const l of L){ if(!l.t||!l.t.startsWith("w_")) continue; n++;
    const ph=parseInt(l.ph,16); const s=STATIC.sites.find(x=>x.ph===ph); if(!s){bad++;fail("C4 样例行站点不在名册 "+l.ph);continue;}
    if(s.mn==="INC"&&((l.pre+1)&0xff)!==l.post){bad++;fail(`C4 ${l.ph} INC pre=${l.pre} post=${l.post}`);}
    if(s.mn==="DEC"&&((l.pre-1)&0xff)!==l.post){bad++;fail(`C4 ${l.ph} DEC pre=${l.pre} post=${l.post}`);}
    if(s.mn==="STA"){ const allow=(E.staPost&&E.staPost[s.phHex])||[];
      if(!allow.length){bad++;fail(`C4 ${l.ph} STA 无钉值集（空钉不放行＝P5b148 补的牙）`);}
      else if(!allow.includes(l.post)){bad++;fail(`C4 ${l.ph} STA post=$${(l.post||0).toString(16)} ∉钉 $${allow.map(x=>x.toString(16)).join(",")}`);} } }
  !bad&&ok(`C4 样例行语义全过（${n} 行）`); }
/* C5 带口径 */
{ const a=JSON.stringify({t:tail.tape,f:tail.frames,b:tail.boots}),b=JSON.stringify({t:E.tape,f:E.frames,b:E.boots});
  a===b?ok("C5 带口径与钉全等"):fail(`C5 带口径 ${a} ≠ ${b}`); }
console.log(fails.length?`结果 FAIL=${fails.length}`:"结果 全绿");
process.exit(fails.length?1:0);
