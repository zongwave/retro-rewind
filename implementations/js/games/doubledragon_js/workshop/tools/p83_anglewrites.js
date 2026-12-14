"use strict";
/* P5b83 角度数组 $030F..$0316 的写事件流采集器（由 P5c13 的 tools/rowhandler.js 派生；
 * 纯取证采集，零规则落地；不命名 R-*、不连 Game::tick()、不改 Rust、不动 golden／idiom）。
 *
 * 派生纪律：**会话机制一字未动**（E/X/CONT/XABAND/INT/D 与站钩子全部原样），
 * 本文件只加三件事：
 *   [W] $030F..$0316 的总线写事件流。口径抄 domain_trace v4 的定案：
 *       post-PC 回看 1..4 字节＋按写指令自己的寻址形态复算 ea ⇒ 指令起始址与助记符；
 *       复算不出＝na 单列计数（P5b47：写事件 PC 与指令起始 PC 必须分开）。
 *       每笔带当前**真实会话**标签（栈顶非伪帧的 k 与 E-seq）与会话深度——
 *       「写发生在哪个 handler 站内」由会话栈直接给，不从帧末反推。
 *   [E] 入口现场追加 ang＝$030F..$0316 的 14 字节实际快照（判据行的入口时刻角度值）。
 *   meta 增 wRange；schema 换名。
 * pokes 走 m[a]=v 不经 bus.write ⇒ 种植写入天然不进 [W]（与 domain_trace 同口径）。
 * 用途：给领域线 L3 的 358 笔「两次被建模写入之间有别的写手」按写手站归属
 * （evidence/p83_attribute.py 独立复算，与 Rust 侧 (649,358,17) 做集合级对账）。
 * 用法: node tools/p83_anglewrites.js --tape tape_advL4 --frames 11200 --json /tmp/p83/aw_advl4.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, P=SS.P;
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>hex(n,4), hex5=(n)=>"ph$"+hex(n,5);
/* $8000+ 只能从未擦除的 ROM 映像 P 读：enableCompiled(…,{erase:true}) 把已证代码段在
 * bus.mem 里填成 0xFF，那是"编译器不读自己代码"的实验设置，不是卡带内容。
 * 且 ROM/RAM 只能按**址区间**分（bank5 时 flat＝逻辑址，"ph!==a"根本判不出 ROM）。*/
let romReads=0, ramReads=0, readDiff=0;
const readByte=(a)=>{ if(a<0x8000){ return m[a]; } romReads++;
  const v=P[cpu.physOf(a)]; if(m[a]!==v) readDiff++; return v; };
const FAM_LO=0xae9d, FAM_HI=0xb139, TBL=0xae79, TBL_N=18, DISP=0x0ae66, JMPI=0x0ae76;
const IN_FAM=(pc)=>pc>=FAM_LO&&pc<FAM_HI;
const KS=[0,5,6,12,13,14,15,16];
/* ── 静态：表项＋每员可达节点集＋唯一续流出口（本工具现扫，不抄 idiom 文档）───── */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const MN=[],MD=[]; SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
const opcMd=(op)=>MD[op]||"m", opcLen=(op)=>LEN[MD[op]]||1, opcMn=(op)=>MN[op]||("???$"+hex(op));
function decode(a){ const op=P[a],md=opcMd(op),len=opcLen(op);
  const o={a,op,mn:opcMn(op),md,len};
  if(md==="r")o.rel=(P[a+1]<<24)>>24;
  else if(md==="c"||md==="i")o.imm=P[a+1];
  else if(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")o.zp=P[a+1];
  else if(md==="a"||md==="A"||md==="B")o.addr=P[a+1]|(P[a+2]<<8);
  return o; }
const BRMN={bpl:1,bmi:1,bvc:1,bvs:1,bcc:1,bcs:1,bne:1,beq:1};
function walk(entry){ const seen=new Set(),order=[],jsr=new Set(),br=new Set();let bad=0;
  const st=[entry];
  while(st.length){ let pc=st.pop();
    while(true){ if(seen.has(pc))break;
      if(!IN_FAM(pc)){bad++;break;}
      seen.add(pc);order.push(pc); const o=decode(pc);
      if(o.mn==="rts")break;
      if(o.mn==="jmp"){ if(o.addr>=FAM_LO&&o.addr<FAM_HI){pc=o.addr;continue;}
        if(o.addr!==0xb139)bad++; break; }
      if(o.mn==="jsr"){ jsr.add(o.addr); break; }
      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff; br.add(t);
        if(IN_FAM(t))st.push(t); else bad++; pc+=o.len; continue; }
      pc+=o.len; } }
  order.sort((x,y)=>x-y);
  return {entry,pcs:order,jsr:[...jsr],branch:[...br],bad}; }
/* 表项双读数：romBuf 原缓冲与 SS.P 各解一次（口径同 grid G0）*/
const ROMBUF=require("./rom_image.js").readRom([]), PRG=ROMBUF.subarray(16);
const UNITS={}, EXITSITE=new Map();
for(const k of KS){ const e=P[TBL+2*k]|(P[TBL+2*k+1]<<8);
  const e2=PRG[TBL+2*k]|(PRG[TBL+2*k+1]<<8);
  if(e!==e2) throw new Error("表项 "+k+" 双读数不符 "+hex5(e)+"≠"+hex5(e2));
  const w=walk(e);
  if(w.bad||w.jsr.length) throw new Error("表项 "+k+" 不是本批口径（bad="+w.bad
    +" jsr="+w.jsr.map((a)=>hex4(a)).join(",")+"）");
  const jmps=w.pcs.filter((p)=>{const d=decode(p); return d.mn==="jmp"&&d.addr===0xb139;});
  const rtsOnly=w.pcs.length===1&&decode(w.pcs[0]).mn==="rts";
  if(!rtsOnly&&jmps.length!==1) throw new Error("表项 "+k+" 的 jmp $B139 站数应为 1，实为 "+jmps.length);
  const ex=rtsOnly?e:jmps[0];
  UNITS[k]={k,entry:e,exit:ex,rtsOnly,nodes:w.pcs};
  if(!EXITSITE.has(ex)) EXITSITE.set(ex,[]);
  EXITSITE.get(ex).push(k); }
/* 出口站可以**两员共用**（k13 的 jmp $B139 在 $B0BB，与 k12 的公共尾同一条）。*/
const SHARED=[...EXITSITE.entries()].filter(([,ks])=>ks.length>1);
/* ── 读集十格（与 grid 的 CV_SLOTS 同序同名；址由 $11/$12 派生，全部落在 $0000–$07FF）── */
const CV_SLOTS=[["v63x",0x0063,11],["v63y",0x0063,12],["v77x",0x0077,12],["v77y",0x0077,11],
  ["v80x",0x0080,12],["v80y",0x0080,11],["v0fx",0x030f,12],["v0fy",0x030f,11],
  ["v43x",0x0043,11],["v43y",0x0043,12]];
{ const probe={x11:0x11,x12:0x22}, addrs=CV_SLOTS.map((s)=>(s[1]+probe[s[2]===11?"x11":"x12"])&0xffff);
  if(new Set(addrs).size!==CV_SLOTS.length) throw new Error("十格有重合");
  if(addrs.some((a)=>a>=0x800)) throw new Error("十格越出 RAM 窗"); }
/* 有效址：$43,x 是**零页变址**（页内回绕，x≥$BD 时回绕到 $00–$42），
 * $0063/$0077/$0080/$030F,x 是**绝对变址**（16 位址，可越到栈页与 $0400+）。
 * 这个区分不是装饰：按 16 位址读 $43,x，x≥$BD 时读到的是另一个字节，
 * 采集器种下去的和 handler 真正读的就不是同一格（grid 侧同一口径）。*/
const zpIndexSlot=(s)=>s[1]===0x0043;
const cvEff=(s,x11,x12)=>{ const i=(s[2]===11?x11:x12)&0xff;
  return zpIndexSlot(s)?((s[1]+i)&0xff):(s[1]+i)&0xffff; };
/* ── 挂钩与事件流 ───────────────────────────────────────────────────────────── */
const logs=[],miss=[],selfCheck=new Set(); let seq=0, frame=0;
const hist=[];
const oe=cpu.onEnd;
cpu.onEnd=()=>{ hist.push(cpu.pc); if(hist.length>6) hist.shift(); if(oe) oe(); };
const transTo=(entry)=>{ const at=hist.length?hist[hist.length-1]:null;
  const from=hist.length>=2?hist[hist.length-2]:null;
  const BR={0x10:"bpl",0x30:"bmi",0x50:"bvc",0x70:"bvs",0x90:"bcc",0xb0:"bcs",0xd0:"bne",0xf0:"beq"};
  const ok=(a)=>{ if(a===null||a<0x8000||a>=0x10000) return "out";
    const ph=cpu.physOf(a), op=P[ph];
    if(op===0x20&&(P[ph+1]|(P[ph+2]<<8))===(entry&0xffff)) return "jsr";
    if(op===0x4c&&(P[ph+1]|(P[ph+2]<<8))===(entry&0xffff)) return "jmp";
    if(op===0x6c) return "ind";
    if(op in BR){ const rel=(P[ph+1]<<24)>>24;      /* 只有 <<24>>24 才是符号扩展 */
      return a+2+rel===entry?BR[op]+"->entry":"branch-other"; }
    if(op===0x40) return "rti";
    const d=decode(ph);
    return (d&&cpu.physOf(a)+d.len===cpu.physOf(entry))?"fallthrough":"notrans"; };
  const d=from===null?null:decode(cpu.physOf(from));
  return {atHist:at===null?null:hex5(cpu.physOf(at)),from:from===null?null:hex5(cpu.physOf(from)),
    fromLog:from===null?null:hex4(from),fromOk:from===null?null:ok(from),
    fromText:from===null?null:(d?d.text:"?")}; };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,vector:hex(vector,4),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:hex4(cpu.pc),
    irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0,open:openStack.length},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t));
  logs.push(rec); return rec; };
const zpAll=()=>({x11:m[0x11],x12:m[0x12],f0f:m[0x0f],p29:m[0x29],p2a:m[0x2a],
  p2b:m[0x2b],p2c:m[0x2c]});
/* ── 会话栈：入口 [E] ⇒ 出口 [X]（嵌套派发会让会话嵌套，故用栈不用单变量）──────── */
const openStack=[];
let dispCount=0, dispNested=0;
const RAMN=0x800;
function openSession(k,c){ const u=UNITS[k];
  const sc=zpAll(), ptr=(sc.p29|(sc.p2a<<8))>>>0;
  const tr=transTo(u.entry);
  if(tr.atHist!==hex5(u.entry)) selfCheck.add("entry_atHist!="+String(tr.atHist)+" k="+k);
  const rec=Object.assign({s:seq++,t:"E",f:frame,k,entry:hex4(u.entry),phys:hex5(cpu.physOf(u.entry)),
    a:c.a,x:c.x,y:c.y,sp:c.sp,st:c.status,pg:[...ours.mmc3.prg],
    from:tr.from,fromLog:tr.fromLog,fromOk:tr.fromOk,fromText:tr.fromText,
    haddr:ptr,head:readByte(ptr),saddr:ptr,
    s0:readByte(ptr),s1:readByte((ptr+1)&0xffff),s2:readByte((ptr+2)&0xffff),
    cv:CV_SLOTS.map((sl)=>m[cvEff(sl,sc.x11,sc.x12)]),
    cvAddr:CV_SLOTS.map((sl)=>hex4(cvEff(sl,sc.x11,sc.x12))),
    ang:[...m.subarray(0x030f,0x0317)],
    stkLo:m[0x0100+((c.sp+1)&0xff)],stkHi:m[0x0100+((c.sp+2)&0xff)],
    nest:realDepth(),depth:realDepth()+1},sc);
  push(Object.assign({},rec,{t:"E"}),"E");
  /* 快照只留在栈帧上，不进事件流：E/X 行是给读者看的现场，不该挂 2 KB 的内存副本 */
  openStack.push({rec,pseudo:0,snap:Uint8Array.from(m.subarray(0,RAMN))});
  return rec; }
const realDepth=()=>openStack.filter((t)=>!t.pseudo).length;
/* 表项 0 的 rts 若把控制流弹回**窗口内**（$00B0→$B001／$B0B3→$B0B4 两类，见 grid 的
 * RETS_IN），机器接下来跑的是**别员的体内**：那不是本批八员任何一站的延续。
 * 压一个伪帧把随后那次出口站命中吃掉，记成 XCONT，不去认领一个真会话——否则
 * "会话按 k 分栈"会在这一格上错认归属（网格里这两类返回址本来就不进判据层）。*/
function pushContinuation(xtgt){ const fr={pseudo:1,snap:Uint8Array.from(m.subarray(0,RAMN)),
  rec:{t:"CONT",s:seq++,f:frame,xtgt:hex4(xtgt),openLeft:realDepth()}};
  openStack.push(fr); push(Object.assign({},fr.rec,{t:"CONT"}),"CONT"); }
function closeSession(c,xtgt,site){ const top=openStack.pop(); if(!top) return null;
  const r=top.rec;
  r.es=r.s; r.s=seq++;                       /* X 行自己的 seq；配对键是 es＝E 行的 seq */
  r.x_adv=c.a; r.x_st=c.status; r.x_sp=c.sp; r.xtgt=xtgt;
  r.x_p29=m[0x29]; r.x_p2a=m[0x2a]; r.x_p2b=m[0x2b]; r.x_p2c=m[0x2c];
  const face=[];
  for(let i=0;i<RAMN;i++) if(m[i]!==top.snap[i]) face.push([i,top.snap[i],m[i]]);
  r.face=face; r.openLeft=openStack.length;
  if(site!==undefined) r.xsite=hex5(site);   /* P5b83：入档前补站点（原版在 push 之后才挂，jsonl 里看不见） */
  if(xtgt>=FAM_LO&&xtgt<FAM_HI){ r.xtgtInFam=1; pushContinuation(xtgt); }
  push(Object.assign({},r,{t:"X",exit:hex4(UNITS[r.k].exit)}),"X");
  return r; }
/* [D] 再派发头：只用来分顶层跳与 jsr $AE66 嵌套跳，不复算任何东西 */
hook(DISP,(c,orig)=>{ if(inWin(frame)){ dispCount++;
    const tr=transTo(DISP);
    if(tr.fromOk==="jsr") dispNested++;
    push({s:seq++,t:"D",f:frame,nest:openStack.length,from:tr.from,fromOk:tr.fromOk},"D"); }
  orig(c); });
for(const k of KS){ const u=UNITS[k];
  if(k===0){ hook(u.entry,(c,orig)=>{ const on=inWin(frame);
      if(on) abandonPseudo();
      const rec=on?openSession(k,c):null;
      orig(c);                       /* 表项 0 的入口就是它唯一的 rts：步后即刻是出口 */
      if(rec) closeSession(c,cpu.pc); });
    continue; }
  hook(u.entry,(c,orig)=>{ if(inWin(frame)){ abandonPseudo(); openSession(k,c); } orig(c); }); }
for(const [site,ks] of EXITSITE){ if(ks.length===1&&ks[0]===0) continue;
  hook(site,(c,orig)=>{ const on=inWin(frame);
    orig(c);                                  /* 出口观测取步后：xtgt＝离开后的 pc */
    if(!on) return;
    const top=openStack[openStack.length-1];
    if(!top){ push({s:seq++,t:"XORPHAN",f:frame,site:hex5(site),owners:ks.join("/")},"XORPHAN");
      return; }
    if(top.pseudo){ openStack.pop();
      push({s:seq++,t:"XCONT",f:frame,site:hex5(site),xtgt:hex4(cpu.pc),
        owners:ks.join("/")},"XCONT"); return; }
    const r=closeSession(c,cpu.pc,site);
    r.owners=ks.join("/");
    if(!ks.includes(r.k)) selfCheck.add("exit_owner_not_in_site:"+hex5(site)+":k"+r.k); }); }
/* 会话未闭合（跑完带子还有没弹出的）＝口径漏证的证人，收尾时清点 */
/* 伪帧只表示"上一站的 rts 把控制流弹回了窗口内"，它没有自己的出口站：
 * 别员的体跑到哪儿都可能结束这段续跑。所以下一个真入口开始时把它丢掉，
 * 记一条 XABAND——这条同时是"嵌套派发落在本批八员上"的独立证人。*/
function abandonPseudo(){ let n=0;
  while(openStack.length&&openStack[openStack.length-1].pseudo){ openStack.pop(); n++; }
  if(n) push({s:seq++,t:"XABAND",f:frame,n,openLeft:realDepth()},"XABAND");
  return n; }
const unclosed=()=>openStack.map((t)=>({pseudo:t.pseudo,k:t.rec.k,f:t.rec.f,s:t.rec.s,
  entryAt:t.rec.entry,nest:t.rec.nest}));
/* ── [W] 角度数组写事件流（P5b83 新增；ea 复算与 na 口径抄 domain_trace v4）──── */
const WR=new Set(["sta","stx","sty","inc","dec"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue;
    return {ip,txt:d.text}; } return null; };
let wN=0,wUnres=0,wInSess=0;
{ const bus=ours.bus, owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=0x030f&&addr<=0x0316&&inWin(frame)){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      const top=[...openStack].reverse().find((t)=>!t.pseudo);
      wN++; if(!r)wUnres++; if(top)wInSess++;
      push({s:seq++,t:"W",f:frame,addr:hex4(addr),slot:addr-0x030f,
        pre:m[addr],post:value,pclog:hex4(cpu.pc),ph:hex5(ph),
        ip:r?hex5(r.ip):null,txt:r?r.txt:null,
        sess:top?{k:top.rec.k,es:top.rec.s}:null,depth:openStack.length},"W"); }
    return owr(addr,value); }; }
/* ── 主循环 ─────────────────────────────────────────────────────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
/* 站内落中断 ⇒ 标 int（该站仍入库，但 grid 侧不计入判据：站中间的 RAM 差集会掺进
 * 中断服务程序的写入，"这一站写了什么"不再是本批八员自己的写入面）*/
const intSeqs=logs.filter((l)=>l.t==="INT").map((l)=>l.s);
const seqE=new Map(); for(const l of logs) if(l.t==="E") seqE.set(l.s,l);
for(const l of logs) if(l.t==="X"){ const e=seqE.get(l.es);
  if(!e) throw new Error("X 站找不到配对 E 站：es="+l.es+" k="+l.k);
  if(e.k!==l.k) throw new Error("E/X 表项号不符 es="+l.es);
  l.int=intSeqs.filter((s)=>s>=e.s&&s<=l.s).length; }
/* 第一行是 meta：跨通道配对（与第十通道的 hop 序列）按**采集器自己写的带名**对齐，
 * 不能靠 grid 侧猜命令行参数的顺序——带名与帧窗都是采集事实，必须入库。*/
const meta={t:"meta",schema:"dd2-anglewrites-live-src/v1",tape:TAPE,frames:N,win:[S0,S1],
  entries:KS.map((k)=>({k,entry:hex4(UNITS[k].entry),exit:hex4(UNITS[k].exit),
    rtsOnly:!!UNITS[k].rtsOnly})),
  cvSlots:CV_SLOTS.map((c)=>c[0]),units:KS.length,wRange:["030f","0316"]};
fs.writeFileSync(arg("--json","/tmp/rowhandler.jsonl"),
  [JSON.stringify(meta)].concat(logs.sort((a,b)=>a.s-b.s)
    .map((l)=>JSON.stringify(Object.assign({},l)))).join("\n")+"\n");
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
const XS=logs.filter((l)=>l.t==="X"), ES=logs.filter((l)=>l.t==="E");
L("# P5b83 角度数组写事件流实战带采集  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1
  +"  挂钩缺失="+miss.length);
L("# 本批八员入口＝"+KS.map((k)=>"k"+k+":$"+hex4(UNITS[k].entry)).join(" ")
  +"  出口站＝"+[...EXITSITE.keys()].map((a)=>hex5(a)+"["+EXITSITE.get(a).join("/")+"]").join(" ")
  +"（共用出口站 "+JSON.stringify(SHARED.map(([a,ks])=>hex5(a)+"←k"+ks.join("/k")))+"）");
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
L("  [E] 入口＝"+cnt("E")+"  [X] 闭合站＝"+cnt("X")+"  未闭合会话＝"+unclosed().length
  +"  [XORPHAN] 无会话的出口命中＝"+cnt("XORPHAN")
  +"  [XCONT] 弹回窗口内后续跑撞到出口站＝"+cnt("XCONT")
  +"  [CONT] rts 弹回窗口内＝"+cnt("CONT")
  +"  [D] 再派发头＝"+dispCount+"（其中 jsr 型嵌套 "+dispNested+"）  [INT]＝"+cnt("INT"));
if(unclosed().length) L("  ⚠ 未闭合清单＝"+JSON.stringify(unclosed().slice(0,8)));
L("  站内落中断的站（不计入判据）＝"+XS.filter((l)=>l.int>0).length+"/"+XS.length
  +"  站内中断次数分布＝"+JSON.stringify(XS.reduce((o,l)=>(o[l.int]=(o[l.int]||0)+1,o),{})));
{ const wide=XS.filter((l)=>l.s-l.es>40);
  L("  ⚠ 站内 seq 跨度 >40 的站＝"+wide.length+"（这些站中间控制流被别的东西拿走过；"
    +"其中站内落中断 "+wide.filter((l)=>l.int>0).length+" 条 ⇒ 中断数应覆盖全部，"
    +"否则说明还有别的离开窗口的路径）");
  if(wide.length) L("    样例＝"+JSON.stringify(wide.slice(0,3).map((l)=>({k:l.k,f:l.f,
    span:l.s-l.es,int:l.int,face:l.face.length})))); }
L("  入口现场 status：D=1（不判定带）＝"+ES.filter((l)=>l.st&8).length
  +"  bit5=0（会被参照机规范化）＝"+ES.filter((l)=>!(l.st&0x20)).length);
L("  onEnd 每步一次自检失配＝"+(selfCheck.size?JSON.stringify([...selfCheck]):"0（全部相符）"));
L("");
L("## [Q1] 逐员计数与出口读数");
for(const k of KS){ const xs=XS.filter((l)=>l.k===k), es=ES.filter((l)=>l.k===k);
  const adv={}, xt={}, fc={}, st={};
  for(const l of xs){ adv[hex(l.x_adv)]=(adv[hex(l.x_adv)]||0)+1;
    xt[hex4(l.xtgt)]=(xt[hex4(l.xtgt)]||0)+1;
    fc[l.face.length]=(fc[l.face.length]||0)+1;
    st[hex(l.x_st)]=(st[hex(l.x_st)]||0)+1; }
  L("  k"+String(k).padEnd(2)+" 入口 $"+hex4(UNITS[k].entry)
    +(UNITS[k].rtsOnly?"（rts 终止者）":"（出口 $"+hex4(UNITS[k].exit)+"）")
    +"  [E]="+String(es.length).padStart(6)+"  [X]="+String(xs.length).padStart(6)
    +"  adv="+JSON.stringify(adv)
    +"  xtgt="+JSON.stringify(xt)
    +"  写面址数分布="+JSON.stringify(fc));
  if(k===0) L("      k0 弹回窗口内的返回址＝"+xs.filter((l)=>l.xtgtInFam).length
    +"  出口 status 分布＝"+JSON.stringify(st)); }
L("");
L("## [Q2] 归属证据：入口现场的行首字节 head 与该表项号是否相符（＝P5c12 那一跳的派发理由）");
{ let eq=0,ne=0; const neEx=[]; const perK={};
  for(const l of ES){ perK[l.k]=perK[l.k]||{eq:0,ne:0,heads:{}};
    if(l.head===l.k){ eq++; perK[l.k].eq++; } else { ne++; perK[l.k].ne++;
      perK[l.k].heads[l.head]=(perK[l.k].heads[l.head]||0)+1;
      if(neEx.length<8) neEx.push({k:l.k,head:l.head,f:l.f,fromOk:l.fromOk}); } }
  L("  head==k ＝"+eq+"   head!=k ＝"+ne);
  for(const [k,v] of Object.entries(perK)) if(v.ne)
    L("    k"+k+": 相符 "+v.eq+"／不符 "+v.ne+"  不符时 head="+JSON.stringify(v.heads));
  if(neEx.length) L("    不符样例＝"+JSON.stringify(neEx));
  L("  口径：head 是在**入口处**从 ($29),0 现读的（不是从 P5c12 的记录里抄的），"+
    "所以「这条站属于表项 k」有两条独立读数：挂钩址（我们挂在哪）与 head（行首字节说给谁）。"); }
L("");
L("## [Q3] 入口转移来源（谁把控制流送进 handler）");
{ const d={}; for(const l of ES){ const key=String(l.fromOk)+" @ "+String(l.from);
    d[key]=(d[key]||0)+1; }
  L("  分布（前 12 项）＝"+JSON.stringify(Object.entries(d).sort((a,b)=>b[1]-a[1]).slice(0,12)));
  const notInd=ES.filter((l)=>l.fromOk!=="ind");
  L("  非 jmpi 间接进入的入口＝"+notInd.length+"（表项 handler 只应由 $AE76 的 jmpi ($2B) 到达；"
    +"若有别的来源，本批「一站＝一个表项体」的口径要另立条件）");
  if(notInd.length) L("    样例＝"+JSON.stringify(notInd.slice(0,5)));
  const pgd={}; for(const l of ES){ const key=l.pg.join(","); pgd[key]=(pgd[key]||0)+1; }
  L("  pg 分布＝"+JSON.stringify(pgd)+"  非恒等映射（flat≠逻辑址）的站＝"
    +ES.filter((l)=>l.phys!=="ph$"+hex(l.entry,5)).length
    +"（phys 与 entry 都是五位宽度，第一版拿 ph$ 加四位串比，恒不等＝判据空转）"); }
L("");
L("## [Q4] 现场种植可行性分流（grid 侧 live 的 skip 口径在这里就有证人）");
{ const cls=(l)=>{ const a=l.saddr;
    if(a<0x0800) return "ram"; if(a>=0x8000) return "rom"; return "mid"; };
  const d={}; for(const l of ES){ const c=cls(l); d[c]=(d[c]||0)+1; }
  L("  流指针 ($29) 落区分布＝"+JSON.stringify(d)
    +"（ram＝三格可种植；rom＝两路都读真卡带，不种植；mid＝$0800–$7FFF 两侧都读不到⇒不计入判据）");
  const wrap=ES.filter((l)=>l.x11>=0xbd||l.x12>=0xbd).length;
  L("  $43,x 零页回绕的站（x≥$BD，十格的有效址≠16 位址）＝"+wrap
    +"（采集器按**有效址**读字节，网格按同一口径种植，两侧不会各算一套）");
  const stackHit=ES.filter((l)=>l.x11>=0x89||l.x12>=0x89).length;
  L("  绝对变址够到栈页的站（x≥$89）＝"+stackHit
    +"（这些站的索引格与栈顶两格重合：采集器两处都记了实际字节，重合处取值相同才有证人）");
  let conflict=0, conflictEx=[];
  for(const l of ES){ const seen=new Map();
    const put=(a,v,who)=>{ if(a>=0x10000) return;
      if(seen.has(a)&&seen.get(a)!==v){ conflict++;
        if(conflictEx.length<4) conflictEx.push({k:l.k,f:l.f,addr:hex4(a),a:seen.get(a),b:v,who}); }
      seen.set(a,v); };
    put(0x11,l.x11,"$11"); put(0x12,l.x12,"$12"); put(0x0f,l.f0f,"$0F");
    put(0x29,l.p29,"$29"); put(0x2a,l.p2a,"$2A"); put(0x2b,l.p2b,"$2B"); put(0x2c,l.p2c,"$2C");
    l.cvAddr.forEach((a,i)=>put(parseInt(a,16),l.cv[i],"cv"+i));
    put(0x0100+((l.sp+1)&0xff),l.stkLo,"stkLo"); put(0x0100+((l.sp+2)&0xff),l.stkHi,"stkHi"); }
  L("  同一址上的声明冲突＝"+conflict+"（种植顺序不能替现场做主 ⇒ 冲突的站 grid 侧不计入判据）"
    +(conflictEx.length?"  样例＝"+JSON.stringify(conflictEx):"")); }
L("");
L("## [Q5] 写入面（观测侧）与 adv 的对照");
{ const perK={};
  for(const l of XS){ const p=perK[l.k]=perK[l.k]||{n:0,adv:{},faces:{},zeroWrite:0};
    p.n++; p.adv[hex(l.x_adv)]=(p.adv[hex(l.x_adv)]||0)+1;
    for(const [a,pre,post] of l.face){ const kk=hex4(a);
      p.faces[kk]=(p.faces[kk]||0)+1; if(pre===post) p.zeroWrite++; } }
  for(const [k,p] of Object.entries(perK))
    L("  k"+k.padEnd(2)+" n="+String(p.n).padStart(6)
      +"  写面址分布="+JSON.stringify(p.faces)+"  写入值==旧值的观测写点＝"+p.zeroWrite);
  L("  口径：写面＝$0000–$07FF 进入前快照与离开后的**实际差集**；「写入值恰好等于旧值」"
    +"不会出现在差集里，只能靠声明的存写列表看见——所以 grid 侧比的是「预测存写 (址,值)」"
    +"与「差集＋已知旧值」两个口径对齐，不是拿写面直接当存写列表。"); }
L("");
L("## [Q6] 站内嵌套与跨通道可配对性（供 grid 与第十通道对拍）");
{ const nest={}; for(const l of ES) nest[l.nest]=(nest[l.nest]||0)+1;
  L("  入口时的真实嵌套深度分布＝"+JSON.stringify(nest)
    +"（>0 ＝ jsr $AE66 型嵌套派发落在这八员上：外层是含 jsr 的别员，本站仍是独立一站）");
  const perFrame={}; let multi=0;
  for(const l of ES){ perFrame[l.f]=(perFrame[l.f]||0)+1; }
  for(const v of Object.values(perFrame)) if(v>1) multi++;
  L("  单站/多站帧：出现过的帧数＝"+Object.keys(perFrame).length
    +"  一帧内多站的帧数＝"+multi+"  单帧最多站数＝"+Math.max(0,...Object.values(perFrame)));
  L("  seq 计数器与 P5c12 采集器**各自独立**，跨通道只能按 (tape,frame) 内的次序配对。"); }
L("");
L("## [Q7] [W] 角度数组写事件流（P5b83 新增通道）");
L("  [W] 总数＝"+wN+"  na（ea 复算不出）＝"+wUnres+"  站内（会话栈非空）＝"+wInSess
  +"  站外＝"+(wN-wInSess));
{ const byIp={},bySlot={},naEx=[];
  for(const l of logs.filter((x)=>x.t==="W")){
    const key=l.ip||("na@"+l.ph); byIp[key]=(byIp[key]||0)+1;
    bySlot[l.slot]=(bySlot[l.slot]||0)+1;
    if(!l.ip&&naEx.length<6)naEx.push(l); }
  const ent=(o)=>Object.entries(o).sort((a,b)=>b[1]-a[1]);
  L("  写手站分布（前 16）＝"+JSON.stringify(ent(byIp).slice(0,16)));
  L("  槽位分布＝"+JSON.stringify(ent(bySlot)));
  if(naEx.length)L("    na 样例＝"+JSON.stringify(naEx));
  const sess={}; for(const l of logs.filter((x)=>x.t==="W"))
    { const k=l.sess?("k"+l.sess.k):"out"; sess[k]=(sess[k]||0)+1; }
  L("  按会话表项分布＝"+JSON.stringify(ent(sess))); }
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
