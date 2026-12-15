"use strict";
/* P5b102 $9B 读数通道件（纯取证·零规则）：读 p102 v1 流，闸门 G1..G6 后出件。
 *   G1  schema⇄wRange；每行 cell∈$009B..$00A1；slot=cell−0x9B∈0..6
 *   G2  na＝0：每笔写都归到具体写指令
 *   G3  ip ⊆ idiom span 线性反汇编指令边界（口径抄 p101 G3，一字未动）
 *   G4  值算式逐笔复算＋ip 处 ROM 解码⇄行字段＋ea 复算⇄cell（口径抄 p101 G4）
 *   G5  sum 自洽：wWrites=ΣbyCell=行数；finalCells=末条 s 行 vec；perSlot 重放⇄sum.perSlot
 *   G6  采样链重放：从 f=-1 行起按流序回放 w（post 落 slot），每条 s 行处帧末重放值⇄采样值；
 *       pokeHit≠0 ⇒ 本闸门不可用（红）——三带实测 pokeHit=0，pokes 不落窗，重放无洞
 * 用法: node tools/p102_9b_channel.js --from <v1流> --out <通道件> */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <v1流> --out <通道件>");
const hex4=(n)=>"$"+(Number(n)&0xffff).toString(16).padStart(4,"0");
function fail(t,msg){ console.log("FAIL "+t+"："+(msg||[]).join("\n  ")); process.exit(2); }
const raw=fs.readFileSync(FROM,"utf8"); const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const meta=rows[0], sum=rows[rows.length-1];
const EV=rows.slice(1,-1), W=EV.filter((e)=>e.t==="w"), S=EV.filter((e)=>e.t==="s");
if(meta.t!=="meta"||meta.schema!=="dd2-9b-stream/v1") fail("G1",["源流不是 dd2-9b-stream/v1："+meta.schema]);
const paddr=(s)=>parseInt(String(s).replace(/^\$/,""),16);
const LO=paddr(meta.wRange[0]), HI=paddr(meta.wRange[1]);
const STATIC=new Set(meta.candStatic);
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
const routOf=(ph)=>{ const r=SS.routineAt(parseInt(String(ph).slice(3),16)); return r?r.name:null; };
/* i 连续（事件序即重放序）*/
{ let k=0; for(const e of EV){ if(e.i!==++k) fail("G5",["事件序断裂：行 "+k+" i="+e.i]); } }
/* G1 */
{ const bad=W.filter((r)=>{ const a=paddr(r.cell); return !(a>=LO&&a<=HI); }).map((r)=>"i="+r.i+" cell="+r.cell);
  if(bad.length) fail("G1",bad.slice(0,6)); }
/* G2 */
{ const bad=W.filter((r)=>!r.ip).map((r)=>"i="+r.i); if(bad.length) fail("G2",[bad.length+" 笔未归属："+bad.slice(0,6).join(",")]); }
/* G3 */
{ const off=new Set(); for(const r of W) if(!INSN.has(parseInt(r.ip.slice(3),16))) off.add(r.ip);
  if(off.size) fail("G3",["ip 不在已证指令边界："+[...off].join(",")]); }
/* G4 */
{ const bad=[]; for(const r of W){
    let rule=null;
    if(r.mn==="sta") rule=(r.post===r.a)?"regA":null;
    else if(r.mn==="sty") rule=(r.post===r.y)?"regY":null;
    else if(r.mn==="stx") rule=(r.post===r.x)?"regX":null;
    else if(r.mn==="inc") rule=(r.post===((r.pre+1)&0xff))?"pre+1":null;
    else if(r.mn==="dec") rule=(r.post===((r.pre+255)&0xff))?"pre-1":null;
    else if(r.mn==="asl") rule=(r.post===((r.pre<<1)&0xff))?"pre<<1":null;
    else if(r.mn==="lsr") rule=(r.post===(r.pre>>1))?"pre>>1":null;
    else rule="skip:"+(r.mn||"?");
    if(rule===null) bad.push("i="+r.i+" 值算式不成立 mn="+r.mn+" pre="+r.pre+" post="+r.post+" a/x/y="+r.a+"/"+r.x+"/"+r.y);
    const cell=paddr(r.cell);
    const ipN=parseInt(r.ip.slice(3),16), d=SS.dec(ipN);
    if(!d||d.mn!==r.mn||d.md!==r.md||d.text!==r.txt)
      bad.push("i="+r.i+" ip 处 ROM 解码与行不符："+(d?d.mn+" "+d.md+" "+d.text:"解不动")+" vs 行 "+r.mn+"/"+r.md+"/"+r.txt);
    else if(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"].includes(d.mn)){
      const zp=d.zp!==undefined?d.zp:null;
      if(d.md==="X"&&zp!==null&&cell!==((zp+r.x)&0xff)) bad.push("i="+r.i+" md=X 但 cell="+r.cell+" ≠ (zp+X)="+hex4((zp+r.x)&0xff));
      if(d.md==="z"&&zp!==null&&cell!==zp) bad.push("i="+r.i+" md=z 但 cell="+r.cell+" ≠ zp="+hex4(zp));
      if(d.md==="B"&&d.abs!==undefined&&cell!==((d.abs+r.y)&0xffff)) bad.push("i="+r.i+" md=Y 但 cell="+r.cell+" ≠ (abs+Y)="+hex4((d.abs+r.y)&0xffff));
    }
    if(r.slot<0||r.slot>6) bad.push("i="+r.i+" slot="+r.slot);
    if(bad.length>6) break; }
  if(bad.length) fail("G4",bad); }
/* G5 sum 自洽 */
{ const bad=[];
  if(sum.wWrites!==W.length) bad.push("sum.wWrites="+sum.wWrites+" ≠ w 行数="+W.length);
  const sc=sum.byCell.reduce((a,b)=>a+b,0); if(sc!==W.length) bad.push("ΣbyCell="+sc+" ≠ "+W.length);
  const lastS=S[S.length-1];
  if(!lastS) bad.push("无采样行");
  else if(JSON.stringify(sum.finalCells)!==JSON.stringify(lastS.vec)) bad.push("finalCells≠末条采样 vec");
  const perSlot=S.reduce((acc,e)=>{ e.vec.forEach((v,q)=>{ const a=acc[q]; a.seen.add(v); if(v!==0){ a.nz++; if(a.first===null)a.first=e.f; a.last=e.f; } }); return acc; },
    Array.from({length:7},()=>({seen:new Set(),nz:0,first:null,last:null})));
  perSlot.forEach((a,q)=>{ const ref=sum.perSlot[q];
    const seen=[...a.seen].sort((x,y)=>x-y);
    if(JSON.stringify(seen)!==JSON.stringify(ref.valuesSeen)) bad.push("slot"+q+" 值集重放≠sum："+JSON.stringify(seen)+" vs "+JSON.stringify(ref.valuesSeen));
    if(a.nz!==ref.frameEndNonzero||a.first!==ref.firstNzFrame||a.last!==ref.lastNzFrame)
      bad.push("slot"+q+" 非零读数重放≠sum"); });
  if(bad.length) fail("G5",bad); }
/* G6 采样链重放 */
{ if(sum.pokeHit!==0) fail("G6",["pokeHit="+sum.pokeHit+"≠0：pokes 落窗，重放腿有洞，本闸门拒绝出件"]);
  if(S.length<1||S[0].f!==-1) fail("G6",["首条采样行不是 f=-1 复位行"]);
  const vec=S[0].vec.slice(); let wi=0, bad=[];
  for(let si=1;si<S.length;si++){ const target=S[si];
    while(wi<W.length && W[wi].f<=target.f){ const w=W[wi++]; vec[w.slot]=w.post; }
    if(JSON.stringify(vec)!==JSON.stringify(target.vec) && bad.length<4)
      bad.push("采样 f="+target.f+" 重放=["+vec+"] ≠ 采样=["+target.vec+"]"); }
  while(wi<W.length){ const w=W[wi++]; vec[w.slot]=w.post; }   // 尾段写：不跨采样线，末端比 finalCells
  if(JSON.stringify(vec)!==JSON.stringify(sum.finalCells) && bad.length<4)
    bad.push("全量重放末态=["+vec+"] ≠ finalCells=["+sum.finalCells+"]");
  if(bad.length) fail("G6",bad); }
/* 汇总出件 */
const byIp={},valHist={},cellHist={},slotHist={},nzW=[];
for(const r of W){ byIp[r.ip]=(byIp[r.ip]||0)+1;
  valHist[r.ip]=valHist[r.ip]||{}; valHist[r.ip][r.post]=(valHist[r.ip][r.post]||0)+1;
  cellHist[r.cell]=(cellHist[r.cell]||0)+1; slotHist[r.slot]=(slotHist[r.slot]||0)+1;
  if(r.post!==0) nzW.push({i:r.i,f:r.f,slot:r.slot,ip:r.ip,post:r.post,txt:r.txt}); }
const dynIps=Object.keys(byIp).sort();
const ipRout={}; for(const k of dynIps) ipRout[k]=routOf(k);
const staticIdle=[...STATIC].filter((k)=>!byIp[k]);
const M={t:"meta",schema:"dd2-9b-chan/v1",tape:meta.tape,srcSha,srcSchema:meta.schema,
  wRange:meta.wRange,wCaliber:meta.wCaliber,
  caliber2:"写手归属＝resolveAt 复算 ea＋ip 必须落在 idiom span 线性反汇编的指令边界（G3）；"
    +"静态字节枚举（candStatic 20 址）只是资料项；帧末双口径：w post≠0＝指令级曾非零，s 行 vec≠0＝帧边界可见非零",
  candStatic:[...STATIC].sort(),dynIps,ipRout,
  counts:{writes:W.length,na:sum.wNa,ipN:dynIps.length,samples:S.length,pokeHit:sum.pokeHit},
  perSlot:sum.perSlot,nonzeroWrites:nzW,
  finalCells:sum.finalCells,byIp,valHist,cellHist,slotHist,staticIdle,
  framesRun:sum.framesRun,budget:sum.budget,gates:"G1..G6 全过＋采样链重放"};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify(M),...EV.map((o)=>JSON.stringify(o))].join("\n")+"\n");
console.log("wrote "+OUT+"  写="+W.length+"(na="+sum.wNa+") 站="+dynIps.length+" 采样="+S.length
  +" 指令级非零写="+nzW.length+" 末态="+JSON.stringify(sum.finalCells)
  +" 帧末非零读数="+JSON.stringify(sum.perSlot.map((s)=>s.frameEndNonzero)));
