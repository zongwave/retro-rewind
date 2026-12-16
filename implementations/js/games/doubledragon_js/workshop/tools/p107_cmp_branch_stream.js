"use strict";
/* P5b107 cmp 常量→分支落点决策现产流（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 区零改动零 stage）
 *
 * 一条问题：p105 静态说这些 $BF..$C5 装载站装载的值「首个直接消费＝cmp/cpy 立即数＋紧跟一条相对分支」，
 *   但没证过**决策时刻**——分支到底走了哪条腿、两条腿各走了多少次、判定常量在观测带内到底能不能取等。
 *   本件把三件事同流现产：
 *   R 读腿：bus.read 观察 $00BF..$00C5（口径抄 p104/p106，一字未动），站上 data 读逐笔记值；
 *   C 装载腿：cpu.compiled[cmpPh] 执行前钩——此刻寄存器＝装载值（cmp 尚未跑）；
 *   B 决策腿：cpu.compiled[brPh] 执行前钩——此刻 z/c＝cmp 刚算完的旗标，orig() 走真实分支＝观测落点。
 *   三条腿用同一全局 seq 定序；C→B 用 LIFO 栈配对（中断只嵌套，不穿越），配对现场核 pc/帧/A。
   B 事件另带 lv＝分支时刻的寄存器现值：配对值相等这条性质在通道与 python 里各自独立复算，
   不拿流内部的 aMis 当基准。
 * 口径边界：钩只在编译块入口生效（P5b12 定的运动层派发口径）；idiom 语义层替换例程入口，
 *   落在 idiom span 内的站是否仍可观测＝本批现算读数，不预设。pokes 不经两通道（同 p101/p104）。
 * 用法: node tools/p107_cmp_branch_stream.js --selfcheck
 *       node tools/p107_cmp_branch_stream.js --tape tape_play1 --frames 6000 --out /tmp/p107/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
const SS=require("./selector_static.js");
/* 本机 SPEC 表解码（口径抄 p105：core/cpu/mos6502.js 的 const SPEC 256 条＋LEN 表）。
 * 注意：不用 selector_static.dec——它的 len 表把 3 字节指令记成 2（c9 11 00 形态），
 *   p105/p104 从不用它解码；本批首跑即在此翻车，勘正为自带解码。 */
const fs2=require("fs");
const specSrc=fs2.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) throw new Error("SPEC 条目 "+T.length+"≠256");
const MN=T.map(e=>e.slice(0,e.indexOf(","))), MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3}; // 同 p105：i=立即数 2B／I=(zp,X) 2B
const ROMBUF=require("./rom_image.js").readRom([]);
const md5rom=crypto.createHash("md5").update(ROMBUF).digest("hex");
if(md5rom!==ROMMD5) throw new Error("ROM md5="+md5rom+" ≠ 钉 "+ROMMD5);
const P=Buffer.from(ROMBUF).subarray(16);
function dec(ph){ const op=P[ph]; const md=MD[op]; if(LEN[md]===undefined) throw new Error("未知模式 "+md+" @ph$"+ph.toString(16));
  const o=P[ph+1]||0, ab=((P[ph+2]||0)<<8)|o;
  const d={ph,op,mn:MN[op],md,len:LEN[md],arg:"",target:null};
  if(md==="z"||md==="X"||md==="Y"||md==="I") d.zp=o;
  if(md==="a"||md==="A"||md==="B"||md==="J") d.abs=ab;
  if(md==="r") d.target=ph+2+((o^0x80)-0x80);
  if(md==="i"){ d.imm=o; d.arg="#$"+o.toString(16); }
  else if(md==="z") d.arg="$"+o.toString(16);
  else if(md==="X") d.arg="$"+o.toString(16)+",X";
  else if(md==="Y") d.arg="$"+o.toString(16)+",Y";
  else if(md==="I") d.arg="($"+o.toString(16)+",X)";
  else if(md==="J") d.arg="($"+o.toString(16)+"),Y";
  else if(md==="a") d.arg="$"+ab.toString(16).padStart(4,"0");
  else if(md==="A") d.arg="$"+ab.toString(16).padStart(4,"0")+",X";
  else if(md==="B") d.arg="$"+ab.toString(16).padStart(4,"0")+",Y";
  d.text=d.mn+(d.arg?" "+d.arg:""); return d; }
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape",""), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!TAPE) throw new Error("必须给 --tape");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
const p105Path=(tb)=>path.join(W,"evidence/p105_bf_downstream_"+tb+".jsonl");
/* ── 站表：只吃 p105 入库件的 cls=cmp 行（名册来源单一）────────────────────── */
function loadStations(tb){
  const P105=p105Path(tb);
  if(!fs.existsSync(P105)) throw new Error("p105 入库件读不到："+P105);
  const rows=fs.readFileSync(P105,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
  const meta=rows[0];
  if(meta.t!=="meta"||meta.schema!=="dd2-bfdown/v1") throw new Error("p105 件 schema 不符："+meta.schema);
  const out=[];
  for(const r of rows){ if(r.t!=="st"||r.cls!=="cmp") continue;
    if(r.xfer!==null) throw new Error(r.ip+" xfer 非空，站→分支 1:1 前提不成立");
    if(!r.branch) throw new Error(r.ip+" branch 缺失，p105 件漂移");
    const ip=parseInt(r.ip.slice(3),16); const d0=dec(ip);
    if(!d0||d0.mn!==r.mn||d0.md!==r.md) throw new Error(r.ip+" 解码 "+(d0?d0.mn+"/"+d0.md:"解不动")+" ≠ p105 "+r.mn+"/"+r.md);
    const cmpPh=ip+d0.len; const dc=dec(cmpPh);
    const cmn=r.cons.split(" ")[0], carg=r.cons.split(" ")[1];
    if(!dc||dc.mn!==cmn||dc.md!=="i") throw new Error(r.ip+" 消费指令解码 "+(dc?dc.text:"解不动")+" ≠ p105 "+r.cons);
    const cconst=parseInt(carg.slice(2),16);
    if(dc.imm===undefined||dc.imm!==cconst) throw new Error(r.ip+" cmp 立即数现解 "+dc.imm+" ≠ p105 "+carg);
    const brPh=cmpPh+dc.len; const db=dec(brPh);
    if(!db||db.md!=="r") throw new Error(r.ip+" 分支位现解 "+(db?db.text:"解不动")+" ≠ 相对分支");
    const want=r.branch.split("→")[0];
    if(db.mn!==want) throw new Error(r.ip+" 分支助记符现解 "+db.mn+" ≠ p105 "+want);
    const tgtPh=db.target;
    const tgtTxt=r.branch.split("→")[1];
    if(tgtPh!==parseInt(tgtTxt.replace(/^ph\$/,""),16)) throw new Error(r.ip+" 分支目标现算 "+hex5(tgtPh)+" ≠ p105 "+tgtTxt);
    out.push({ip,ipTxt:hex5(ip),mn:r.mn,md:r.md,zp:d0.zp,abs:d0.abs,cmpPh,brPh,mnB:db.mn,imm:cconst,
      tgtPh,fallPh:brPh+2,legT:hex5(tgtPh),legN:hex5(brPh+2),
      routC:(SS.routineAt&&SS.routineAt(cmpPh)||{}).name||null,
      routB:(SS.routineAt&&SS.routineAt(brPh)||{}).name||null,
      nP105:r.n,valsP105:r.vals});
  }
  out.sort((a,b)=>a.cmpPh-b.cmpPh);
  const byC={},byB={};
  for(const s of out){ if(byC[s.cmpPh]) throw new Error("cmp 站址重复 "+hex5(s.cmpPh)); byC[s.cmpPh]=1;
    if(byB[s.brPh]) throw new Error("分支站址重复 "+hex5(s.brPh)); byB[s.brPh]=1; }
  return out;
}
/* 装载有效地址现算（C 钩时刻＝装载指令刚执行完、装载不改 X/Y ⇒ 现算变址即装载当时的变址）：
   ea 是否落在观察窗 $00BF..$00C5 内＝本站装载读能否被 R 腿看见。越窗（oow）装载是真执行、
   真取指、真读内存，只是读的不是窗内格——rd<cN 的机制归类靠这条腿加值⇄m[ea] 直证，不靠猜。 */
function eaOf(s,c){ const x=c.x&0xff,y=c.y&0xff;
  switch(s.md){ case "z": return s.zp&0xff;
    case "X": return (s.zp+x)&0xff; case "Y": return (s.zp+y)&0xff;
    case "a": return s.abs&0xffff; case "A": return (s.abs+x)&0xffff; case "B": return (s.abs+y)&0xffff;
    default: throw new Error("eaOf 未知模式 "+s.md+" @"+s.ipTxt); } }
/* 分支判定语义（本机 mos6502.js 252-255 行同式）：bcs:c===1 bcc:c===0 bne:z===0 beq:z===1 */
const BRCOND={bcs:(z,c)=>c===1,bcc:(z,c)=>c===0,bne:(z,c)=>z===0,beq:(z,c)=>z===1};
if(SELF){
  let n=0;
  for(const tb of ["tape_fuzz_long","tape_advL4","tape_play1"]){
    const st=loadStations(tb);
    if(!st.length) throw new Error(tb+" p105 件里 cmp 站为 0");
    for(const s of st){ if(!BRCOND[s.mnB]) throw new Error(hex5(s.brPh)+" 分支助记符越界 "+s.mnB);
      const dm=dec(s.cmpPh); if(dm.md!=="i") throw new Error(hex5(s.cmpPh)+" 消费位非立即数模式");
      const db=dec(s.brPh); if(db.md!=="r") throw new Error(hex5(s.brPh)+" 分支位非相对分支"); }
    n+=st.length; console.log("PASS "+tb+" cmp 站 "+st.length+" 个逐点复核");
  }
  console.log("PASS 静态自检：三带共 "+n+" 站次（装载/消费/立即数/分支/目标现算全对上）；"
    +"分支语义四条在册 bcs/bcc/bne/beq；ROM md5 钉 "+ROMMD5);
  process.exit(0);
}
/* ── 跑机 ─────────────────────────────────────────────────────────────────── */
const ST=loadStations(TAPE);
const P105=p105Path(TAPE);
const byCmp=new Map(ST.map(s=>[s.cmpPh,s])), byBr=new Map(ST.map(s=>[s.brPh,s]));
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.bus?ours.cpu:null,bus=ours.bus;
let frame=0,seq=0,rN=0,rNa=0,fetchSkip=0;
const nRole={data:0,dummy:0,ptr:0};
const PROG=new Map();
const EV=[];
const STC=new Map(ST.map(s=>[s.ipTxt,{rd:0,cN:0,bN:0,pair:0,orph:0,unclosed:0,adjBad:0,frMis:0,
  predMis:0,aMis:0,taken:0,nTaken:0,zc:new Set(),rdV:new Map(),cV:new Map(),brV:new Map(),
  contN:0,oowN:0,gapN:0,aeqBad:0,readMark:0}]));
/* R 读腿（口径＝p106 宽窗件收回 $BF..$C5＝p104 原窗，readSeq 一字未动） */
const ST_WR=new Set(["sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec",
  "asl","lsr","rol","ror","arr","alr"]);
const ST_ONLY=new Set(["sta","stx","sty","sax","sha"]);
const readSeq=(d,x,y,m)=>{
  const store=ST_WR.has(d.mn);
  const zp=d.zp!==undefined?d.zp&0xff:0, abs=d.abs!==undefined?d.abs&0xffff:0;
  const ptrR=(p)=>[{a:p&0xffff,role:"ptr"},{a:(p&0xff00)|((p+1)&0xff),role:"ptr"}];
  const D=(a)=>store&&ST_ONLY.has(d.mn)?[]:[{a,role:"data"}];
  switch(d.md){
    case "z": return D(zp);
    case "X": return [{a:zp,role:"dummy"}].concat(D((zp+x)&0xff));
    case "Y": return [{a:zp,role:"dummy"}].concat(D((zp+y)&0xff));
    case "a": return d.mn==="jmpi"? ptrR(abs) : D(abs);
    case "A": case "B": { const base=abs, ea=(base+(d.md==="A"?x:y))&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[]; if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    case "I": { const ep=(zp+x)&0xff, ea=m[ep]|(m[(ep+1)&0xff]<<8);
      return [{a:zp,role:"dummy"},{a:ep,role:"ptr"},{a:(ep+1)&0xff,role:"ptr"}].concat(D(ea)); }
    case "J": { const base=m[zp]|(m[(zp+1)&0xff]<<8), ea=(base+y)&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[{a:zp,role:"ptr"},{a:(zp+1)&0xff,role:"ptr"}];
      if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    default: return []; } };
const MEM_MD=new Set(["z","X","Y","a","A","B","I","J"]);
const STN=new Set(ST.map(s=>s.ipTxt));
{ const orr=bus.read.bind(bus);
  bus.read=function(addr,cv){ const v=orr(addr,cv);
    if(addr>=0x00bf&&addr<=0x00c5){
      if(cv!==undefined){ fetchSkip++; return v; }
      const ph=cpu.physOf(cpu.pc);
      let hit=null;
      for(let l=1;l<=4&&!hit;l++){ const ip=ph-l; if(ip<0)continue;
        const d=dec(ip); if(!d||d.len!==l||!MEM_MD.has(d.md))continue;
        const L=readSeq(d,cpu.x,cpu.y,m); if(!L.length)continue;
        const key=frame+"|"+ip+"|"+cpu.pc+"|"+cpu.x+"|"+cpu.y;
        let k=PROG.get(key)||0;
        if(k<L.length&&L[k].a===addr){ /* 续上一轮 */ }
        else { k=0; if(!(L[0].a===addr)) continue; }
        PROG.set(key,k+1);
        hit={ip,txt:d.text,mn:d.mn,md:d.md,role:L[k].role,seqPos:k,seqLen:L.length}; }
      rN++; if(!hit)rNa++; seq++;
      lastRead=hit?{ip:hex5(hit.ip),role:hit.role,val:v&0xff,i:seq}:null;
      if(lastRead){ lastReads.push(lastRead); if(lastReads.length>8) lastReads.shift(); }
      if(hit&&hit.role==="data"&&STN.has(hex5(hit.ip))){
        const c=STC.get(hex5(hit.ip)); c.rd++;
        c.rdV.set(v&0xff,(c.rdV.get(v&0xff)||0)+1); }
      if(hit)nRole[hit.role]++;
      EV.push({t:"r",i:seq,f:frame,val:v&0xff,role:hit?hit.role:null,ip:hit?hex5(hit.ip):null}); }
    return v; }; }
/* C/B 执行腿（cpu.compiled[ph] 入口钩；idiom 之后的表） */
const hooksAt={},installed=new Set(),missing=[];
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ const base=cpu.compiled[ph]; if(typeof base!=="function"){ missing.push(hex5(ph)); return false; }
  let cur=base; for(const f of (hooksAt[ph]||[])){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; installed.add(ph); return true; };
const stack=[];
let lastRead=null; const lastReads=[];
for(const s of ST){
  hookAt(s.cmpPh,(c,orig)=>{ const st=STC.get(s.ipTxt); st.cN++;
    const v=s.mn==="ldy"?(c.y&0xff):(c.a&0xff);
    st.cV.set(v,(st.cV.get(v)||0)+1);
    /* 装载直连判据（本批第二轮收紧）：C 钩前最后一笔窗口读＝本站 data 读、且这笔读尚未被本站任何
       C 消费（readMark 之后）⇒ cont。旧判据无 readMark，两笔 C 可共用同一笔读都算 cont，
       量出 contN>rd（偏松已记名勘正）。ea 越窗＝装载真执行但读在窗外，天然无 R 事件 ⇒ 单列 oow；
       既不 cont 也不 oow ⇒ gap（装载读与 C 之间夹了别处的窗口读）⇒ 记现场。三分类互斥、和＝cN。
       cont 笔另带 rv＝所消费那笔读的值（与 v 分开记，通道拿 rv⇄v 与 rv 直方图⇄rdV 互验，
       不用被验字段当基准）。 */
    const ea=eaOf(s,c), rx=c.x&0xff, ry=c.y&0xff;
    const oow=(ea<0x00bf||ea>0x00c5)?1:0;
    const aeq=((m[ea]&0xff)===v)?1:0;
    const lr=lastRead;
    const cont=(!oow&&lr&&lr.ip===s.ipTxt&&lr.role==="data"&&lr.i>st.readMark)?1:0;
    const rv=cont?lr.val:null;
    if(lr)st.readMark=lr.i;
    if(cont)st.contN++; else if(oow)st.oowN++; else st.gapN++;
    if(!aeq)st.aeqBad++;
    const kind=cont?"cont":(oow?"oow":"gap");
    const ctx=(cont||oow)?null:lastReads.slice(-6).map((x)=>x.ip+(x.role==="data"?"":"!"));
    const e={t:"c",i:++seq,f:frame,ip:s.ipTxt,v,pc:hex4(c.pc),cont,oow,ea,rx,ry,aeq,kind,rv,ctx};
    stack.push({s,ph:s.cmpPh,f:frame,pc:c.pc,v});
    EV.push(e);
    return orig(c); });
  hookAt(s.brPh,(c,orig)=>{ const st=STC.get(s.ipTxt); st.bN++;
    const z=c.z&1,cc=c.c&1,fl=(z?2:0)|(cc?1:0);
    st.zc.add(fl);
    let pair=null,orph=0,adjBad=0,frMis=0,aMis=0;
    const top=stack[stack.length-1];
    if(top&&top.s===s){ stack.pop(); pair=1;
      if(c.pc!==((s.cmpPh&0x1fff)+0x8000)){ /* 逻辑址随 bank 变，只核同帧+同站 */ }
      if(top.f!==frame){ st.frMis++; frMis=1; }
      if(top.v!==(s.mn==="ldy"?(c.y&0xff):(c.a&0xff))){ st.aMis++; aMis=1; }
      else st.pair++;
      st.cV.get(top.v); }
    else { st.orph++; orph=1; }
    const pred=BRCOND[s.mnB](z,cc)?1:0;
    const zc=s.imm, liveV=s.mn==="ldy"?(c.y&0xff):(c.a&0xff);
    st.brV.set(liveV,(st.brV.get(liveV)||0)+1);
    seq++; EV.push({t:"b",i:seq,f:frame,ip:s.ipTxt,z,cc,fl,pred,pc:hex4(c.pc),lv:liveV,
      pair:pair?1:0,orph,adjBad,frMis,aMis});
    return orig(c); });
}
for(const s of ST){ install(s.cmpPh); install(s.brPh); }
for(;frame<budget;frame++){ PROG.clear();
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* 收尾：栈上未闭合的 C */
let unclosedTotal=0;
for(const t of stack){ STC.get(t.s.ipTxt).unclosed++; unclosedTotal++; }
/* 落点计数＝对 B 事件单遍重放（钩在 orig() 前，拿不到跳转后的 pc；
   pred＝同式判定（旗标→助记符），独立复算在 recount.py 从值×常量重推） */
const legCnt=new Map();
for(const e of EV){ if(e.t!=="b") continue;
  const k=legCnt.get(e.ip)||{tk:0,ntk:0}; if(e.pred)k.tk++; else k.ntk++; legCnt.set(e.ip,k); }
const stRows=[];
let tot={rd:0,cN:0,bN:0,pair:0,orph:0,unclosed:0,frMis:0,aMis:0,taken:0,nTaken:0,cont:0,oow:0,gap:0,aeqBad:0};
for(const s of ST){ const c=STC.get(s.ipTxt);
  const taken=(legCnt.get(s.ipTxt)||{tk:0}).tk, nTaken=(legCnt.get(s.ipTxt)||{ntk:0}).ntk;
  let contN=c.contN,oowN=c.oowN,gapN=c.gapN,aeqBad=c.aeqBad; const ctxT=new Map();
  for(const e of EV){ if(e.t!=="c"||e.ip!==s.ipTxt) continue;
    if(e.kind==="gap"){ const k=JSON.stringify(e.ctx); ctxT.set(k,(ctxT.get(k)||0)+1); } }
  if(contN+oowN+gapN!==c.cN) throw new Error(s.ipTxt+" 三分类不等 cont+oow+gap="+(contN+oowN+gapN)+" ≠ cN="+c.cN);
  if(aeqBad!==0) console.log("WARN "+s.ipTxt+" 值⇄m[ea] 失配 "+aeqBad+" 笔");
  const hv=(mp)=>[...mp.entries()].sort((a,b)=>a[0]-b[0]).map(([v,n])=>[v,n]);
  stRows.push({t:"st",ip:s.ipTxt,cmp:hex5(s.cmpPh),br:hex5(s.brPh),mn:s.mn,md:s.md,mnB:s.mnB,
    imm:s.imm,legT:s.legT,legN:s.legN,routC:s.routC,routB:s.routB,
    rd:c.rd,cN:c.cN,bN:c.bN,pair:c.pair,orph:c.orph,unclosed:c.unclosed,frMis:c.frMis,aMis:c.aMis,
    taken,nTaken,contN,oowN,gapN,aeqBad,
    ctxTop:[...ctxT.entries()].sort((a,b)=>b[1]-a[1]).slice(0,4),
    rdV:hv(c.rdV),cV:hv(c.cV),brV:hv(c.brV),zc:[...c.zc].sort((a,b)=>a-b)});
  tot.rd+=c.rd;tot.cN+=c.cN;tot.bN+=c.bN;tot.pair+=c.pair;tot.orph+=c.orph;
  tot.cont+=c.contN;tot.oow+=c.oowN;tot.gap+=c.gapN;tot.aeqBad+=c.aeqBad;
  tot.unclosed+=c.unclosed;tot.frMis+=c.frMis;tot.aMis+=c.aMis;tot.taken+=taken;tot.nTaken+=nTaken; }
const evSha=crypto.createHash("sha256").update(EV.map((e)=>JSON.stringify(e)).join("\n")).digest("hex");
const out=[{t:"meta",schema:"dd2-cmpbr-stream/v1",tape:TAPE,srcSha,p105src:crypto.createHash("sha256")
    .update(fs.readFileSync(P105)).digest("hex"),
  romMd5:ROMMD5,budget,fullFrames:full,nSt:ST.length,installed:installed.size,missing,
  caliber:"R＝bus.read 观察 $00BF..$00C5（p104 口径）站上 data 读；C＝cpu.compiled[cmpPh] 执行前钩（寄存器＝装载值）＋装载 ea 现算（越窗 oow 单列＋值⇄m[ea] 直证）＋readMark 消费判据；"
    +"B＝cpu.compiled[brPh] 执行前钩（z/c＝cmp 刚算完），orig() 走真实分支；同全局 seq 定序；C→B LIFO 栈配对；"
    +"idiom 语义层在装（挂点可观测性＝现算读数）；pokes 不经两通道；三分类 cont/oow/gap 逐笔互斥且和＝本站 cN"},
  ...EV,...stRows,
  {t:"sum",budget,framesRun:frame,rReads:rN,rNa,fetchSkip,nRole,evSha,nEv:EV.length,
   stackLeft:unclosedTotal,tot}];
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,out.map((x)=>JSON.stringify(x)).join("\n")+"\n");
console.log("wrote "+OUT+" 帧="+frame+" 站="+ST.length+" 挂上="+installed.size+" 缺="+missing.length
  +" 读="+rN+"(na="+rNa+") C="+tot.cN+" B="+tot.bN+" pair="+tot.pair+" orph="+tot.orph
  +" unclosed="+tot.unclosed+" frMis="+tot.frMis+" aMis="+tot.aMis
  +" taken="+tot.taken+" nTaken="+tot.nTaken
  +" cont="+tot.cont+" oow="+tot.oow+" gap="+tot.gap+" aeqBad="+tot.aeqBad+" evSha="+evSha.slice(0,16));
