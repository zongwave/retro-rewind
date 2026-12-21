"use strict";
/* P5b162 · 零页蹦床的调用方闭合：谁进安装例程、谁进尾跳、RTS 落点链。
 * 坐标系勘正（v2）：v1 把 bank5 的逻辑窗写成 $A000（⇒"$A186/$A84E 无静态入边"）。
 *   idiom/banking.js 契约＝MMC3 R6 切的是 $8000 起 16KB 窗（窗高字节 $BFFF），
 *   窗基址 ph$14000 处实证跳表槽 $8000=`jmp $8026` / $8003=`jmp $8196`；
 *   ⇒ ph$14186 的逻辑址是 $8186、尾跳 ph$1484e 是 $884e。v1 的"静态已证伪"作废（坐标系错）。
 *   按 $8000 窗重搜 ROM：JSR $8179（安装例程头）命中 2 站 ph$14059/ph$14063；
 *   含尾跳的例程头＝attrstream 已登记的 objptr_lookup_emit entryPhys 0x147c3（log $87c3），
 *   无 JSR abs 入边，2 字节 $c387 命中 11 处（跨 bank，未必是表）。
 * 本工具不猜控制流：逐指令钩，现场记录
 *   E1 安装例程入口 ⇐ 上一条已执行指令（ph/log/mn/bytes/target/sp）
 *   E2 安装例程 rts(ph$14195) 弹栈返回址 + 该址-3 处解码（应是 JSR $8179）
 *   E3 尾跳 ph$1484e 执行数、所在块 [ph$14832,ph$14852) 的进入上下文（块内 bne/bmi 落点）
 *   E4 蹦床 $7f3 rts 弹栈返回址 + 该址-3 解码 + 落点 phys 是否＝弹栈值（恒等臂）
 *   E5 每次蹦床执行前最近的补丁站（sty ph$14840 / sta ph$14848），要求恰一
 *   E6 $7f0→$7f3 之间被抢占检测（doneStart 序列不连续）
 *   E7 bus.write 侧对 $4000..$7fff 的站点直方（与 E4 计数互钉：第二台仪器）
 * 仪器自纠（v2 首跑抓到三处，全部影响读数）：
 *   F1 输入通道：这三带的 frames 是**手柄位掩码**（p161 用 bus.setButtons(1,mask)），
 *      v1 抄了别的产器的 tf.w 写法循环⇒一个按键都没喂进去，pause 的蹦床执行数从 11067 变 16519（机器跑成了另一段行为）。
 *   F2 落点弹栈：RTS 弹的是 JSR 压入的 caller+2，PC=值+1、JSR 操作码在 值-2。v1 按"值=返回址、JSR 在 值-3"⇒ 每笔都判成落点违例（landBad=rxe）。
 *   F3 尾部未刷缓冲：out() 只在 >64KB 时落盘，收尾没 fs.writeSync⇒产物 0 字节还打印 PASS。
 * 口径：RXE/补丁站/安装站与 p5b161_ramcode.json 已发布值互钉（L1 回归）。
 * 用法：node p162_callers.js --tape t --band b --frames N --json out.jsonl */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const sha256=b=>require("crypto").createHash("sha256").update(b).digest("hex");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const hex2=b=>b.toString(16).padStart(2,"0"), hex4=b=>b.toString(16).padStart(4,"0");
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const sha=p=>sha256(fs.readFileSync(p));
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };

const INST=[0x14179,0x14196], INST_RTS=0x14195, TAILJMP=0x1484e, TAILBLK=[0x14832,0x14852];
const PATCH=[[0x14840,"sty"],[0x14848,"sta"]];
const LOGBASE_INFO={phBase:0x14000,logBase:0x8000,kind:"MMC3 R6 16KB window at $8000"};
const inA=(a,r)=>a!==null&&a>=r[0]&&a<r[1];
out({t:"meta",band:BAND,producer:"tools/p162_callers.js",producerSha:sha(__filename),
  staticSha:sha(path.join(W,"tools","paramlife_static.js")),tape:TAPE,tapeSha:sha(path.join(W,TAPE)),
  frames:N,resets:RESETS,pokeFrames:pokes.size,window:"$8000+16KB(bank5)",logBase:LOGBASE_INFO});
const LOGBASE=ph=>0x8000+(ph-0x14000);   /* bank5 → $8000 起 16KB 窗（idiom 契约＋窗基址跳表实证） */
function decAt(ph){ if(ph===null||ph<0||ph+1>=prg.length) return null;
  let i=null; try{ i=dec(ph); }catch(e){ return null; } if(!i) return null;
  return {mn:i.mn,md:i.md||"?",bytes:[...prg.subarray(ph,ph+(i.len||1))].map(hex2).join(" "),len:i.len||1,
    target:(i.mn==="jsr"||i.mn==="jmp")?((prg[ph+1]|(prg[ph+2]<<8))>>>0):null}; }
/* 栈读口径（本机核实测，非文档推断）：rts 执行前 sp=s，弹的是 m[s+1](低)/m[s+2](高)；
 * rts 之后 sp=s+2 ⇒ 直接返回址的低/高字节在 m[sp-1]/m[sp]，上一帧（调用方的调用方）在 m[sp+1]/m[sp+2]。
 * 存的是 JSR 压入的 caller+2 ⇒ 落点 PC=值+1、JSR 操作码在 值-2。v2 首跑按"值=返回址/JSR 在 值-3"判据⇒11067 笔全误判。 */
function st(i){ return m[0x100+((cpu.sp+i)&0xff)]; }
function popTop(off){ const lo=st(off),hi=st(off+1); const stored=(lo|(hi<<8))>>>0; return {stored,ret:(stored+1)&0xffff,jsrPh:cpu.physOf((stored-2)&0xffff)}; }
function keyOf(ph,start){ if(ph===null) return "run-start";
  return ph>=0?("ph$"+ph.toString(16)):("ram$"+hex4(start)); }
function ctxOf(ph,start){ const d=decAt(ph);
  return {k:keyOf(ph,start),log:ph>=0?"$"+LOGBASE(ph).toString(16):null,
    mn:d?d.mn:"?",bytes:d?d.bytes:"",target:d&&d.target!==null?"$"+d.target.toString(16):null}; }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,lastStart=null,prevDoneStart=null;
let rxe=0,sty=0,sta=0,installs=0,tailJmp=0,pendPatch=null,patchArmed=false;
const TRAMPW={},TRAMPV={},INST_ENT={},INST_RET={},INST_UP={},TAIL_ENT={},TAIL_IN={},LAND={},UP={},PRE={},PRED={},PREEMPT=[],PORT={},BUSW={},BUSV={};
let landBad=0,landBadSample=[],instLandBad=0,busTramp=0,busFromRts=0;
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  lastPh=null; lastStart=null; prevDoneStart=null; pendPatch=null; patchArmed=true;
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){ if(addr>=0x4000&&addr<0x8000){ const ph=cpu.physOf(cpu.pc);
      const k=keyOf(ph,cpu.pc&0xffff)+"@"+hex4(addr);
      BUSW[k]=(BUSW[k]||0)+1; const vk=k+"="+hex2(value&0xff);
      BUSV[vk]=(BUSV[vk]||0)+1;
      const pcw=cpu.pc&0xffff; if(ph<0&&pcw>=0x7f0&&pcw<=0x7f3){ busTramp++;
        if(pcw===0x7f3){ busFromRts++; const ak=hex4(addr); TRAMPW[ak]=(TRAMPW[ak]||0)+1;
          const avk=ak+"="+hex2(value&0xff); TRAMPV[avk]=(TRAMPV[avk]||0)+1; } } }
    return ow(addr,value); };
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc), curStart=cpu.pc&0xffff;
    const donePh=lastPh, doneStart=lastStart;
    /* E1 安装例程入口 */
    if(inA(ph,INST)&&!inA(donePh,INST)){ const c=ctxOf(donePh,doneStart);
      const e=INST_ENT[c.k]||(INST_ENT[c.k]={n:0,ctx:[]}); e.n++;
      if(e.ctx.length<3) e.ctx.push({f:frame,boots,log:c.log,mn:c.mn,bytes:c.bytes,target:c.target,sp:hex2(cpu.sp)}); }
    /* E2 安装例程 rts */
    if(donePh===INST_RTS){ const p=popTop(-1), jp=decAt(p.jsrPh);
      const k="$"+hex4(p.ret); const e=INST_RET[k]||(INST_RET[k]={n:0,jsr:keyOf(p.jsrPh,(p.stored-2)&0xffff),
        jsrLog:"$"+hex4((p.stored-2)&0xffff),jsrMn:jp?jp.mn:"?",jsrBytes:jp?jp.bytes:"?",
        jsrTarget:jp&&jp.target!==null?"$"+jp.target.toString(16):null,landLog:"$"+hex4(curStart),
        landPhys:keyOf(ph,curStart)});
      e.n++; if(curStart!==p.ret||ph<0) instLandBad++;
      const u=popTop(1), up=decAt(u.jsrPh); const uk="$"+hex4(u.ret);
      const ue=INST_UP[uk]||(INST_UP[uk]={n:0,jsr:keyOf(u.jsrPh,(u.stored-2)&0xffff),jsrLog:"$"+hex4((u.stored-2)&0xffff),
        jsrMn:up?up.mn:"?",jsrBytes:up?up.bytes:"?",jsrTarget:up&&up.target!==null?"$"+up.target.toString(16):null});
      ue.n++; }
    /* E3 尾跳与所在块 */
    if(donePh===TAILJMP) tailJmp++;
    if(inA(ph,TAILBLK)&&!inA(donePh,TAILBLK)){ const c=ctxOf(donePh,doneStart);
      const e=TAIL_ENT[c.k]||(TAIL_ENT[c.k]={n:0,ctx:[]}); e.n++;
      if(e.ctx.length<3) e.ctx.push({f:frame,boots,log:c.log,mn:c.mn,bytes:c.bytes,target:c.target}); }
    if(inA(ph,TAILBLK)&&inA(donePh,TAILBLK)) TAIL_IN[keyOf(donePh,doneStart)+"->"+hex4(curStart)]=(TAIL_IN[keyOf(donePh,doneStart)+"->"+hex4(curStart)]||0)+1;
    if(donePh===0x14188) installs++;
    /* 补丁站 */
    if(donePh===0x14840){ sty++; pendPatch=pendPatch===null?"sty":"both:sty"; }
    if(donePh===0x14848){ sta++; pendPatch=pendPatch===null?"sta":"both:sta"; }
    /* E4 蹦床执行 + 落点 */
    if(ph<0&&curStart===0x7f0){ rxe++; PORT["$7f1="+hex2(m[0x7f1])]=(PORT["$7f1="+hex2(m[0x7f1])]||0)+1;
      PRE[pendPatch===null?"none":pendPatch]=(PRE[pendPatch===null?"none":pendPatch]||0)+1; pendPatch=null;
      const pk2=donePh===null?"run-start":(donePh>=0?"ph$"+donePh.toString(16):"ram$"+hex4(doneStart));
      PRED[pk2]=(PRED[pk2]||0)+1; }
    if(doneStart===0x7f3&&donePh!==null&&donePh<0){
      const p=popTop(-1), jp=decAt(p.jsrPh); const k="$"+hex4(p.ret); let e=LAND[k];
      if(!e){ e=LAND[k]={n:0,jsr:keyOf(p.jsrPh,(p.stored-2)&0xffff),jsrLog:"$"+hex4((p.stored-2)&0xffff),
        jsrMn:jp?jp.mn:"?",jsrBytes:jp?jp.bytes:"?",jsrTarget:jp&&jp.target!==null?"$"+jp.target.toString(16):null,
        phys:keyOf(ph,curStart)}; }
      e.n++;
      if(curStart!==p.ret||ph<0){ landBad++; if(landBadSample.length<20) landBadSample.push({f:frame,boots,ret:k,
        pc:hex4(curStart),phys:keyOf(ph,curStart),prevDone:keyOf(donePh,doneStart)}); }
      const u=popTop(1), up=decAt(u.jsrPh); const uk="$"+hex4(u.ret); let ue=UP[uk];
      if(!ue){ ue=UP[uk]={n:0,jsr:keyOf(u.jsrPh,(u.stored-2)&0xffff),jsrLog:"$"+hex4((u.stored-2)&0xffff),
        jsrMn:up?up.mn:"?",jsrBytes:up?up.bytes:"?",jsrTarget:up&&up.target!==null?"$"+up.target.toString(16):null,
        inFarWrap:(u.jsrPh>=0x1fc20&&u.jsrPh<0x1fcc0)?"yes":"no"}; }
      ue.n++; }
    if(prevDoneStart!==null&&lastStart===0x7f3&&prevDoneStart!==0x7f0&&PREEMPT.length<20)
      PREEMPT.push({f:frame,boots,prev:hex4(prevDoneStart)});
    prevDoneStart=lastStart; lastStart=curStart; lastPh=ph;
    if(oe)oe(); };
}
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; out({t:"boot",f:frame,b:boots+1}); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
}
out({t:"tail",band:BAND,frames:N,boots,rxe,tailJmp,sty,sta,installs,
  instEnt:Object.entries(INST_ENT).map(([k,e])=>({caller:k,n:e.n,ctx:e.ctx})),
  instRet:Object.entries(INST_RET).map(([k,e])=>({ret:k,n:e.n,jsr:e.jsr,jsrLog:e.jsrLog,jsrMn:e.jsrMn,jsrBytes:e.jsrBytes,jsrTarget:e.jsrTarget,landLog:e.landLog,landPhys:e.landPhys})),
  tailEnt:Object.entries(TAIL_ENT).map(([k,e])=>({prev:k,n:e.n,ctx:e.ctx})),
  tailIn:Object.entries(TAIL_IN).sort((a,b)=>b[1]-a[1]).slice(0,40),
  trampW:Object.entries(TRAMPW).sort(),trampV:Object.entries(TRAMPV).sort(),
  instUp:Object.entries(INST_UP).map(([k,e])=>({ret:k,n:e.n,jsr:e.jsr,jsrLog:e.jsrLog,jsrMn:e.jsrMn,jsrBytes:e.jsrBytes,jsrTarget:e.jsrTarget})).sort((a,b)=>b.n-a.n),
  pred:Object.entries(PRED).sort((a,b)=>b[1]-a[1]),busFromRts,
  up:Object.entries(UP).map(([k,e])=>({ret:k,n:e.n,jsr:e.jsr,jsrLog:e.jsrLog,jsrMn:e.jsrMn,jsrBytes:e.jsrBytes,jsrTarget:e.jsrTarget,inFarWrap:e.inFarWrap})).sort((a,b)=>b.n-a.n),
  land:Object.entries(LAND).map(([k,e])=>({ret:k,n:e.n,jsr:e.jsr,jsrLog:e.jsrLog,jsrMn:e.jsrMn,jsrBytes:e.jsrBytes,jsrTarget:e.jsrTarget,phys:e.phys})).sort((a,b)=>b.n-a.n),
  landBad,landBadSample,instLandBad,pre:PRE,preempt:PREEMPT,port:Object.entries(PORT).sort((a,b)=>b[1]-a[1]).slice(0,24),
  portKeys:Object.keys(PORT).length,busTramp,
  busw:Object.entries(BUSW).sort((a,b)=>b[1]-a[1]).slice(0,40)});
if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
const sum=a=>Object.values(a).reduce((x,e)=>x+e.n,0);
console.log("PASS band="+BAND+" rxe="+rxe+" tailJmp="+tailJmp+" sty+sta="+(sty+sta)+
  " instEnt="+sum(INST_ENT)+" instRet="+sum(INST_RET)+" land="+sum(LAND)+" landBad="+landBad+
  " instLandBad="+instLandBad+" busTramp="+busTramp+" boots="+boots);
