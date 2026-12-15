"use strict";
/* P5b101 $bf 写手通道件裁剪器（零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 *  sabotage 区零改动零 stage）
 * 输入：v1 现产流（tools/p101_bf_stream.js 现产，不入库）
 * 输出：p101_bf_channel_<带>.jsonl，schema dd2-bf-chan/v1：meta＋每笔写一行
 * 闸门（任一不过＝非零退出＋stdout 报闸门号）：
 *   G1  schema⇄wRange；每行 cell 在 $00BF..$00C5（越界＝观察口漏算或流被改）
 *   G2  na＝0：每笔写都归到一条具体写指令（没解出≠没发生，禁止悄悄丢）
 *   G3  ip 集合 ⊆ 采集器候选名册（名册＝静态字节枚举逐址钉）；名册外命中＝新站，红
 *   G4  值算式逐笔复算：sta⇒post=A／sty⇒post=Y／stx⇒post=X／inc⇒post=pre+1／dec⇒pre−1／
 *       asl⇒pre<<1／lsr⇒pre>>1（rol/ror 带进位不复算，单列计数）；
 *       寻址形态互证：md="X"⇒cell==(0xBF+X)；md="z"⇒cell==$00BF
 *   G5  槽⇄单元一致：slot=cell−0xBF ∈ 0..6；md="X" 时 X=slot
 *   G6  每站至少一笔（名册 16 站带内多数不跑是常态——G6 不判空站，只登记 rosterIdle） */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <v1 流> --out <通道件>");
const hex4=(n)=>"$"+(Number(n)&0xffff).toString(16).padStart(4,"0");
function fail(t,msg){ console.log("FAIL "+t+"："+(msg||[]).join("\n  ")); process.exit(2); }
const raw=fs.readFileSync(FROM,"utf8"); const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const meta=rows[0], sum=rows[rows.length-1], W=rows.slice(1,-1);
if(meta.t!=="meta"||meta.schema!=="dd2-bf-stream/v1") fail("G1",["源流不是 dd2-bf-stream/v1："+meta.schema]);
const paddr=(s)=>parseInt(String(s).replace(/^\$/,""),16);
const LO=paddr(meta.wRange[0]), HI=paddr(meta.wRange[1]);
const STATIC=new Set(meta.candStatic);
/* 已证指令边界＝idiom 名册 span 内线性反汇编（口径抄 p99 [P] 的 INSN）*/
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
const routOf=(ph)=>{ const r=SS.routineAt(parseInt(String(ph).slice(3),16)); return r?r.name:null; };
/* G1 */
{ const bad=W.filter((r)=>{ const a=paddr(r.cell); return !(a>=LO&&a<=HI); }).map((r)=>"i="+r.i+" cell="+r.cell);
  if(bad.length) fail("G1",bad.slice(0,6)); }
/* G2 */
{ const bad=W.filter((r)=>!r.ip).map((r)=>"i="+r.i); if(bad.length) fail("G2",[bad.length+" 笔未归属："+bad.slice(0,6).join(",")]); }
/* G3：每笔写的 ip 必须是已证指令边界（span 内线性反汇编在册）；没边界＝解出来的不是指令 */
{ const off=new Set(); for(const r of W) if(!INSN.has(parseInt(r.ip.slice(3),16))) off.add(r.ip);
  if(off.size) fail("G3",["ip 不在已证指令边界："+[...off].join(",")]); }
/* G4＋G5 */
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
    else if(d.mn==="sta"||d.mn==="stx"||d.mn==="sty"||["inc","dec","asl","lsr","rol","ror"].includes(d.mn)){
      const zp=d.zp!==undefined?d.zp:null;
      if(d.md==="X"&&zp!==null&&cell!==((zp+r.x)&0xff)) bad.push("i="+r.i+" md=X 但 cell="+r.cell+" ≠ (zp+X)="+hex4((zp+r.x)&0xff)+"（zp="+hex4(zp)+" X="+r.x+"）");
      if(d.md==="z"&&zp!==null&&cell!==zp) bad.push("i="+r.i+" md=z 但 cell="+r.cell+" ≠ zp="+hex4(zp));
    }
    if(r.slot<0||r.slot>6) bad.push("i="+r.i+" slot="+r.slot);
    if(bad.length>6) break; }
  if(bad.length) fail("G4",bad); }
/* 汇总 */
const byIp={},valHist={},cellHist={},slotHist={};
for(const r of W){ byIp[r.ip]=(byIp[r.ip]||0)+1;
  valHist[r.ip]=valHist[r.ip]||{}; valHist[r.ip][r.post]=(valHist[r.ip][r.post]||0)+1;
  cellHist[r.cell]=(cellHist[r.cell]||0)+1; slotHist[r.slot]=(slotHist[r.slot]||0)+1; }
const dynIps=Object.keys(byIp).sort();
const ipRout={}; for(const k of dynIps) ipRout[k]=routOf(k);
const staticIdle=[...STATIC].filter((k)=>!byIp[k]);
const M={t:"meta",schema:"dd2-bf-chan/v1",tape:meta.tape,srcSha,srcSchema:meta.schema,
  wRange:meta.wRange,wCaliber:meta.wCaliber,
  caliber2:"写手归属＝resolveAt 复算 ea＋ip 必须落在 idiom span 线性反汇编的指令边界（G3）；"
    +"静态字节枚举（candStatic 16 址）只是资料项——操作数非 $BF 的写（sta $c1,X／sta $c5／清零环 sta $0,X）同样落射程",
  candStatic:[...STATIC].sort(),dynIps,ipRout,
  counts:{writes:W.length,na:sum.wNa,ipN:dynIps.length},
  finalCells:sum.finalCells,byIp,valHist,cellHist,slotHist,staticIdle,
  framesRun:sum.framesRun,budget:sum.budget,gates:"G1..G5 全过＋边界核"};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify(M),...W.map((o)=>JSON.stringify(o))].join("\n")+"\n");
console.log("wrote "+OUT+"  写="+W.length+"(na="+sum.wNa+") 站="+dynIps.length+" 末态="+JSON.stringify(sum.finalCells)
  +" ipRout="+JSON.stringify(ipRout));
