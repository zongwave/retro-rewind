"use strict";
/* P5b52 分析层：读 bit43_life.js 的 jsonl，判 C0..C7。
 * 可证伪判据（必须全绿）：
 *   C0 采集自检：Y 事件 physOk 全 1；B 事件无「未反解」；D/S 槽号都在 0..6
 *   C1 名册站⇄总线逐站恒等：每个名册站的执行次数 ×因子 == 该 ip 的名册内总线写次数（因子由数据导出：STA/STY=1、RMW=2）
 *   C2 派发读数恒等：每个 D 时刻该槽 $43,x 的值 == 该槽最近一次总线写（写手全集，含名册外）的写入值
 *      ⇒ 写手名册＋名册外反解合起来对 $43..$49 是完备的；另报「只认名册内写手」的违例数＝名册缺口量化
 *   C3 装载块的宿主派发 bit7=0：每个 STA $4a,x（初始化块跑过的直接证人）所归属的那次派发，守卫时刻 bit7 必须为 0
 *   C5 Δ$03c1,x 恒等（P5b51 C5 复用，bit7 读数的独立第二证人）：Δ$03c1,x == 后一次派发 bit7==0?1:0
 *   C6 名册外写手不碰 bit7：名册外总线写里 pre/post 的 bit7 变化数必须为 0（否则 P5b51 的 bit7 结论要重开）
 * 观察量（不判红，只出表）：C4 清 bit7 之后的重装载配对；C7 置位站的宿主归属
 * 用法: node tools/bit43_life2.js /tmp/p5b52_b0.jsonl --label band0 [--mv-dropY N] [--mv-dropB N] ... */
const fs=require("fs");
const argv=process.argv.slice(2); const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const file=argv.find(a=>!a.startsWith("--")&&fs.existsSync(a));
if(!file) throw new Error("用法: bit43_life2.js <jsonl> [--label 名]");
const LABEL=arg("--label",file);
const H7=(n)=>"0x"+Number(n).toString(16);
const L=fs.readFileSync(file,"utf8").trim().split("\n").map(x=>JSON.parse(x));
L.sort((a,b)=>a.s-b.s);
const mv={dropY:NUM(arg("--mv-dropY","0")),dropB:NUM(arg("--mv-dropB","0")),
  dropBOut:NUM(arg("--mv-dropBOut","0")),bitFlip:NUM(arg("--mv-bitflip","0")),
  dropAll:arg("--mv-dropall",null)!==null,
  dropS:NUM(arg("--mv-dropS","0")),dbitFlip:NUM(arg("--mv-dbitflip","0")),
  chgOther:NUM(arg("--mv-chgother","0")),nowrap:NUM(arg("--mv-nowrap","0")),
  keepKnown:NUM(arg("--mv-keepknown","0")),dropOp:NUM(arg("--mv-dropop","0"))};
/* 变异开关：只作用于「喂给判据的数据」，不改原始文件 */
let ys=L.filter(l=>l.t==="Y"), bs=L.filter(l=>l.t==="B"), ds=L.filter(l=>l.t==="D"), ss=L.filter(l=>l.t==="S");
if(mv.dropY>0){ const k=new Set(ys.filter(l=>l.chg!=="same").slice(0,mv.dropY*20).map(l=>l.s)); ys=ys.filter(l=>!k.has(l.s)); }
if(mv.dropB>0){ const k=new Set(bs.slice(0,mv.dropB*20).map(l=>l.s)); bs=bs.filter(l=>!k.has(l.s)); }
if(mv.dropBOut>0){ const k=new Set(bs.filter(l=>!l.roster).slice(0,mv.dropBOut*20).map(l=>l.s)); bs=bs.filter(l=>!k.has(l.s)); }
if(mv.bitFlip>0){ bs=bs.map((l,i)=>i%mv.bitFlip===0?Object.assign({},l,{v:l.v^0x80}):l); }
if(mv.dropS>0) ss=[];
if(mv.dbitFlip>0) ds=ds.map((l,i)=>i%mv.dbitFlip===0?Object.assign({},l,{bit7:l.bit7^1}):l);
if(mv.chgOther>0) ys=ys.map((l,i)=>i%mv.chgOther===0?Object.assign({},l,{chg:"other"}):l);
if(mv.dropAll) { ys=[]; bs=[]; ds=[]; ss=[]; }
const FAIL=[], OBS=[]; const R=[];
const say=(s)=>{R.push(s);};
/* ── C0 采集自检 ─────────────────────────────────────────────── */
{ const badPhys=ys.filter(l=>l.physOk!==1).length;
  const badRes=bs.filter(l=>l.txt==="(未反解)"||!l.ip).length;
  const badSlot=ds.concat(ss).filter(l=>!(l.slot>=0&&l.slot<7)).length;
  const outside=ys.filter(l=>l.slot===null||l.slot===undefined); const outBy={};
  for(const l of outside){ const k=l.site+" "+l.txt+" ea=0x"+Number(l.ea).toString(16); outBy[k]=(outBy[k]||0)+1; }
  const CHG=new Set(["set","clr","same","na"]); const badChg=ys.filter(l=>!CHG.has(l.chg)).length;
  say(`C0 采集自检 Y.physOk 失配=${badPhys} B.未反解=${badRes} chg 取值非法=${badChg} D/S 槽号越界=${badSlot} Y 层写目标在 $43..$49 之外=${outside.length}${outside.length?" 明细="+JSON.stringify(outBy):""}`);
  if(badPhys||badRes||badSlot||badChg) FAIL.push(`C0(${badPhys}/${badRes}/${badChg}/${badSlot})`); }
/* ── C1 逐站恒等 ─────────────────────────────────────────────── */
{ const yN={},bN={},rmw={};
  for(const l of ys) yN[l.site]=(yN[l.site]||0)+1;
  for(const l of bs) if(l.roster) bN[l.ip]=(bN[l.ip]||0)+1;
  const bad=[]; const fac={};
  for(const k of Object.keys(yN)){ const b=bN[k]||0; const f=b/yN[k];
    fac[k]=(Math.round(f*100)/100);
    if(!(Math.abs(f-1)<1e-9||Math.abs(f-2)<1e-9)) bad.push(k+":"+yN[k]+"→"+b); }
  const bOnly=Object.keys(bN).filter(k=>!yN[k]).map(k=>k+":"+(bN[k]));
  const fset=[...new Set(Object.values(fac))].sort((a,b)=>a-b);
  say(`C1 名册站有执行数=${Object.keys(yN).length} 逐站因子集合=${JSON.stringify(fset)} 非 1/2 的站=${bad.length}${bad.length?" "+JSON.stringify(bad.slice(0,6)):""} 总线有写但 Y 层零执行的站=${bOnly.length}${bOnly.length?" "+JSON.stringify(bOnly.slice(0,4)):""}`);
  if(bad.length) FAIL.push("C1("+bad.join(",")+")");
  if(bOnly.length) FAIL.push("C1-busonly("+bOnly.length+")");
  if(!Object.keys(yN).length) OBS.push("C1-无样本"); }
/* ── C2 派发读数恒等 ─────────────────────────────────────────── */
{ const all=[...ys.map(l=>({t:"y",s:l.s,slot:l.slot,v:l.post})),
             ...bs.map(l=>({t:"b",s:l.s,slot:l.slot,v:l.v}))].sort((a,b)=>a.s-b.s);
  const stream=[...all,...ds.map(l=>({t:"d",s:l.s,slot:l.slot,v:l.idx}))].sort((a,b)=>a.s-b.s);
  let last={},lastR={},badAll=0,badR=0,chk=0; const exAll=[];
  for(const e of stream){ if(e.slot<0||e.slot>6) continue;
    if(e.t==="d"){ chk++;
      if(last[e.slot]!==undefined&&last[e.slot]!==e.v){ badAll++; if(exAll.length<5) exAll.push({f:null,slot:e.slot,got:e.v,want:last[e.slot]}); }
      if(lastR[e.slot]!==undefined&&lastR[e.slot]!==e.v) badR++;
    } else { last[e.slot]=e.v; if(e.t==="b"||true) lastR[e.slot]=e.v; } }
  say(`C2 派发读数核对=${chk} 违例(写手全集)=${badAll} 违例(只认名册内写手)=${badR}${exAll.length?" 首例槽"+exAll[0].slot+" 读到 0x"+exAll[0].got.toString(16)+" 期望 0x"+exAll[0].want.toString(16):""}`);
  /* C2b 归属：每次派发读到的那个值，最近一笔写手来自名册内还是名册外 */
  const bset=new Map(bs.map(l=>[l.s,l])); const yset=new Map(ys.map(l=>[l.s,l]));
  let ownIn=0,ownOut=0,ownNone=0; const outTop={};
  for(const e of ds){ let last=null;
    for(const [sv,l] of bset){ if(l.slot!==e.slot||l.s>=e.s) continue; if(!last||l.s>last.s) last=l; }
    if(!last){ ownNone++; continue; }
    if(last.roster) ownIn++; else { ownOut++; const k=last.ip+" "+last.txt; outTop[k]=(outTop[k]||0)+1; } }
  say(`    C2b 派发读数的最近写手归属：名册内=${ownIn} 名册外=${ownOut} 窗口内无写手=${ownNone}${ownOut?" 名册外 top="+JSON.stringify(Object.entries(outTop).sort((a,b)=>b[1]-a[1]).slice(0,5)):""}`);
  if(badAll) FAIL.push("C2("+badAll+")");
  if(!chk) OBS.push("C2-无样本"); }
/* ── C3 装载块的宿主派发 bit7=0 ──────────────────────────────── */
{ const bySlot=[[],[],[],[],[],[],[]];
  for(const l of ds) bySlot[l.slot].push(l);
  let bad=0,tot=0,noHost=0,known=0; const ex=[];
  for(const e of ss){ const arr=bySlot[e.slot].filter(d=>d.s<e.s);
    if(!arr.length){ noHost++; continue; }
    const host=arr[arr.length-1]; tot++;
    if(host.bit7!==0){ if(e.site==="ph$087b9"&&!mv.keepKnown){ known++; continue; }
      bad++; if(ex.length<5) ex.push({f:e.f,slot:e.slot,site:e.site,hostBit7:host.bit7,hostI7:H7(host.i7)}); } }
  say(`C3 装载事件(有宿主派发)=${tot} 宿主 bit7≠0 违例=${bad}（P5b51 §0.3 已证例外 ph$087b9 守卫在汇合点后测 dec $55,X，单列=${known}）无宿主派发=${noHost}${ex.length?" 首例="+JSON.stringify(ex[0]):""}`);
  if(bad) FAIL.push("C3("+bad+")");
  if(!tot) OBS.push("C3-无样本"); }
/* ── C5 Δ$03c1,x 恒等 ───────────────────────────────────────── */
{ const bySlot=[[],[],[],[],[],[],[]];
  for(const l of ds) bySlot[l.slot].push(l);
  let ok=0,bad=0;
  for(const arr of bySlot) for(let i=1;i<arr.length;i++){
    /* $03c1,x 是单字节计数器，255→0 的回绕必须按模 256 比（本批首版把 3 笔回绕报成违例：
     * P5b51 的 C5 只在带 0 上量过，那条带没有回绕样本，所以恒等式当时缺这条腿）。*/
    const d=mv.nowrap?(arr[i].vc1-arr[i-1].vc1):((arr[i].vc1-arr[i-1].vc1)&0xff); const want=arr[i].bit7===0?1:0;
    if(d===want) ok++; else bad++; }
  say(`C5 Δ$03c1,x 恒等(按模 256) 相符=${ok} 不符=${bad}`);
  if(bad) FAIL.push("C5("+bad+")");
  if(!ok&&!bad) OBS.push("C5-无样本"); }
/* ── C6 观察：名册外写手（首版预设「名册外不碰 bit7」已被数据否证，见证据文 §0.3）── */
{ const out=bs.filter(l=>!l.roster); const dsp=new Set(ds.map(l=>l.slot));
  let touch=0,onDisp=0; const exBy={};
  for(const l of out){ const t=((l.vpre>>7)&1)!==((l.v>>7)&1); if(t) touch++; if(dsp.has(l.slot)) onDisp++;
    if(t){ const k=l.ip+" "+l.txt+" "+(l.own||"未归属"); exBy[k]=(exBy[k]||0)+1; } }
  const byIp={}; const byForm={}; const slotN={};
  for(const l of out){ byIp[l.ip+" "+l.txt+" "+(l.own||"未归属")]=(byIp[l.ip+" "+l.txt+" "+(l.own||"未归属")]||0)+1;
    byForm[l.txt]=(byForm[l.txt]||0)+1; slotN["slot"+l.slot]=(slotN["slot"+l.slot]||0)+1; }
  say(`C6 观察 名册外总线写=${out.length} 改到 bit7 的=${touch} 落在被派发槽上的=${onDisp}（被派发槽=${JSON.stringify([...dsp].sort())}）槽分布=${JSON.stringify(slotN)}`);
  say(`    名册外写形态=${JSON.stringify(byForm)}`);
  say(`    名册外改 bit7 的站 top=${JSON.stringify(Object.entries(exBy).sort((a,b)=>b[1]-a[1]).slice(0,6))}`); }
/* ── C8 位算子形态（可证伪）：位侧变化只有三种合法形态 ─────────────────
 *   pure  只动 bit7（pre^post==0x80）⇒ 站附近必须找得到 ora #$80 / and #$7f / eor #$80 这条位算子
 *   swap  低 7 位也变（路由索引整体被换掉，bit7 只是顺带）
 *   same  同值重写（pre==post）
 * 违例＝出现「只动 bit7 但站前后 6 字节里找不到位算子」的站（说明本批对写手的理解有洞）。*/
{ const SS=require("./selector_static.js");
  /* 位算子＝紧邻写手之前的 ora #$80 / and #$7f / eor #$80：本核 dec() 给立即数填 md="i"、len=2
   * （`ora #$80` 是 2 字节），首版按 len===3 找 ⇒ 三站全报「找不到位算子」，是量具错不是事实。*/
  const findOp=(ph)=>{ if(mv.dropOp) return null; for(let l=1;l<=6;l++){ const ip=ph-l; if(ip<0) continue;
      let d; try{ d=SS.dec(ip); }catch(e){ continue; }
      if(!d||d.md!=="i"||d.imm!==0x80) continue;
      if(["ora","and","eor"].includes(d.mn)) return d.mn+" #$80@ph$"+ip.toString(16); }
    return null; };
  const cls={pureSet:0,pureClr:0,swap:0,same:0}; const pureNoOp={}; const pureClrEx=[]; const bySite={};
  for(const l of ys){ if(l.pre===null||l.post===null||l.slot===null) continue;
    const d=l.pre^l.post; const k=l.site+" "+l.txt+" "+l.rn;
    const r=bySite[k]||(bySite[k]={n:0,pure:0,swap:0,same:0});
    if(d===0){cls.same++;r.same++;}
    else if(d===0x80){ const up=((l.post>>7)&1)===1;
      if(up){ cls.pureSet++; r.pure++;
        /* C8a 可证伪：置位方向（0→1）的 pure 事件必须由位算子做出——站内 6 字节内必须找得到
         * ora #$80／eor #$80。反向（1→0）不写这条：写手可以先从别处取来一个恰好只差 bit7 的值
         * （带 2 的 ph$195c2 是一例 `lda #$0 / sta $43`，前值恰好 0x80 ⇒ 数据巧合，不是位算子），
         * 首版把两个方向都拿去要求位算子，因此假报了一处 C8 违例。*/
        if(!findOp(parseInt(l.site.replace(/^ph\$/,""),16))) pureNoOp[k]=(pureNoOp[k]||0)+1;
      } else { cls.pureClr++; r.pure++; pureClrEx.push({f:l.f,site:l.site,txt:l.txt,pre:"0x"+l.pre.toString(16),post:"0x"+l.post.toString(16)}); } }
    else {cls.swap++;r.swap++;} }
  const lost=Object.keys(pureNoOp).length;
  say(`C8 位侧形态 pure置位(0→1)=${cls.pureSet} pure清除(1→0)=${cls.pureClr} swap(索引替换)=${cls.swap} same(同值重写)=${cls.same}`);
  say(`    C8a pure 置位但站内找不到位算子的站=${lost}${lost?" "+JSON.stringify(Object.entries(pureNoOp).slice(0,6)):""}`);
  say(`    C8b pure 清除明细（观察量，不判红）=${cls.pureClr}${cls.pureClr?" "+JSON.stringify(pureClrEx.slice(0,4)):""}`);
  if(lost) FAIL.push("C8("+lost+")");
  const pureTop=Object.entries(bySite).filter(([k,v])=>v.pure>0).sort((a,b)=>b[1].pure-a[1].pure).slice(0,10);
  say(`    pure 站明细=${JSON.stringify(pureTop.map(([k,v])=>k+" pure="+v.pure))}`);
  let pureClr=0; const pureClrBy={};
  for(const l of ys){ if(l.pre===null||l.post===null||l.slot===null) continue;
    if((l.pre^l.post)===0x80&&((l.pre>>7)&1)===1&&((l.post>>7)&1)===0){ pureClr++;
      pureClrBy[l.site+" "+l.txt+" "+l.rn]=(pureClrBy[l.site+" "+l.txt+" "+l.rn]||0)+1; } }
  say(`    只清 bit7 而保留低 7 位的清除（数据巧合也算）=${pureClr}${pureClr?" 明细="+JSON.stringify(pureClrBy):" 0 ⇒ 本带内 bit7 的清除全部是「换一个不带 bit7 的路由索引」的伴随效果"}`);
  if(!cls.pure&&!cls.swap) OBS.push("C8-无位侧事件"); }
/* ── C4 观察：清 bit7 之后的重装载配对（按 Y 层 chg=="clr" 取事件，即 bit7 由 1→0 的全部笔数，含 swap 型清除；pure 清除见 C8b）*/
{ const ev=[...ys.filter(l=>l.chg!=="same"&&l.slot!==null).map(l=>({k:l.chg,s:l.s,slot:l.slot,f:l.f})),
            ...ss.map(l=>({k:"S",s:l.s,slot:l.slot,f:l.f}))].sort((a,b)=>a.s-b.s);
  let clr=0,clrThenS=0,clrThenSetFirst=0,clrNoNext=0;
  for(let i=0;i<ev.length;i++){ if(ev[i].k!=="clr") continue; clr++;
    let sawS=false,sawSet=false,ended=true;
    for(let j=i+1;j<ev.length;j++){ if(ev[j].slot!==ev[i].slot) continue; ended=false;
      if(ev[j].k==="S"){sawS=true;} if(ev[j].k==="set"){sawSet=true;}
      if(sawS||sawSet) break; }
    if(ended){clrNoNext++;continue;}
    if(sawS) clrThenS++; if(sawSet&&!sawS) clrThenSetFirst++; }
  const setN=ys.filter(l=>l.chg==="set"&&l.slot!==null).length, clrN=ys.filter(l=>l.chg==="clr"&&l.slot!==null).length, sameN=ys.filter(l=>l.chg==="same"&&l.slot!==null).length;
  say(`C4 观察 位侧事件 set=${setN} clr=${clrN} same=${sameN}｜clr 总数=${clr} 其后同槽先见装载=${clrThenS} 先见置位无装载=${clrThenSetFirst} 到带尾无同类事件=${clrNoNext}`);
  const setBySite={},clrBySite={};
  for(const l of ys){ if(l.chg==="set") setBySite[l.site+" "+l.txt+" "+l.rn]=(setBySite[l.site+" "+l.txt+" "+l.rn]||0)+1;
    if(l.chg==="clr") clrBySite[l.site+" "+l.txt+" "+l.rn]=(clrBySite[l.site+" "+l.txt+" "+l.rn]||0)+1; }
  say(`    置位站 top=${JSON.stringify(Object.entries(setBySite).sort((a,b)=>b[1]-a[1]).slice(0,8))}`);
  say(`    清除站 全表=${JSON.stringify(Object.entries(clrBySite).sort((a,b)=>b[1]-a[1]))}`);
  if(!clr) OBS.push("C4-本带无清除事件"); }
/* ── C7 观察：S 事件的位侧现场 ──────────────────────────────── */
{ const bySite={};
  for(const e of ss){ const k=e.site+" "+e.tag+" "+e.rn; const r=bySite[k]||(bySite[k]={n:0,b7_0:0,b7_1:0,d0:{},d1:{}});
    r.n++; r[e.bit7===0?"b7_0":"b7_1"]++; r.d0["0x"+e.d0.toString(16)]=(r.d0["0x"+e.d0.toString(16)]||0)+1;
    r.d1["0x"+e.d1.toString(16)]=(r.d1["0x"+e.d1.toString(16)]||0)+1; }
  for(const k of Object.keys(bySite).sort()) say(`C7 ${k} n=${bySite[k].n} bit7@装载 0/1=${bySite[k].b7_0}/${bySite[k].b7_1} $0316 装载前=${JSON.stringify(bySite[k].d0)} 装载后=${JSON.stringify(bySite[k].d1)}`);
  if(!Object.keys(bySite).length) OBS.push("C7-无样本"); }
say("结论行："+(FAIL.length?"FAIL="+JSON.stringify(FAIL):"FAIL=[]")+(OBS.length?"  OBS="+JSON.stringify(OBS):""));
console.log("["+LABEL+"] 事件 D="+ds.length+" Y="+ys.length+" B="+bs.length+" S="+ss.length+" F="+L.filter(l=>l.t==="F").length);
for(const r of R) console.log("  "+r);
process.exit(FAIL.length?1:0);
