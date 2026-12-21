"use strict";
/* P5b161 · 零页常驻代码（physOf<0，实测 $07f0/$07f3）：谁装它、谁调它、它写哪。全局视角＋每指令窗口哨兵。
 * 修订记录（首跑 pause 自查出三处引用 bug，全部在 v2 修掉）：
 *   R1 ST.dec 对 md="a/A/B" 不发 abs 字段 ⇒ 解码侧漏计 `sty $07f1` 一类；改从 prg 字节现读操作数。
 *   R2 p160 的 opc 在 ph<0 时取 m[prevPc]＝上一条已执行指令的 opcode（不是即将执行那条）；全局跟踪改用 m[curStart]。
 *      $AE79 区间机件保持 p160 原口径逐字 fork（ramArrivals 总数可比），全局口径与区间口径分开。
 *   R3 busSites/busVals 不再截断（首跑 top20 截断遮掉了低计数站点）。
 * 哨兵 W＝每指令末比对 $07f0..$07ff 16 字节，变化记 前值/后值/上一条执行完的指令(donePh)/sp/boot；
 *   写发生在两条指令之间 ⇒ 变化观测到的那条 onEnd 的 donePh 就是写手（poke 直写 m[] 的帧单独标注）。
 * 用法：node p161_ramcode.js --tape t --band b --frames N --json out.jsonl */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const hex2=b=>b.toString(16).padStart(2,"0"), hex4=b=>b.toString(16).padStart(4,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
const DISP=0x0ae76, TABLE=0x0ae79, NENT=20, CAP=400, TOPN=20;
const EXP_HOST="b9 79 ae 85 2b b9 7a ae 85 2c 6c 2b 00";
if(bytes(0x0ae6c,13)!==EXP_HOST) throw new Error("S1 宿主钉失配 got="+bytes(0x0ae6c,13));
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const wrLit=specSrc.match(/const WR=new Set\(\[([\s\S]*?)\]\)/);
if(!wrLit) throw new Error("WR 集合未找到");
const WR=new Set(wrLit[1].split(/[,\n]/).map(s=>s.trim().replace(/^["']|["']$/g,"")).filter(Boolean));
const WR_SHA=require("crypto").createHash("sha256").update(wrLit[1]).digest("hex").slice(0,12);
const RMW_OPC=new Set([0x06,0x0e,0x16,0x1e,0x26,0x2e,0x36,0x3e,0x46,0x4e,0x56,0x5e,0x66,0x6e,0x76,0x7e,0xf6,0xfe,0xc6,0xce,0xd6,0xde,0xe6,0xee,
  0x07,0x17,0x0f,0x1f, 0x47,0x57,0x4f,0x5f, 0x27,0x37,0x2f,0x3f, 0x67,0x77,0x6f,0x7f, 0xc7,0xd7,0xcf,0xdf, 0xe7,0xf7,0xef,0xff]);
const UN_SAFE=new Set(["ldx","lax"]);
const RG0=0x07f0,RG1=0x07ff,WSIZE=16; const inReg=a=>a>=RG0&&a<=RG1;
const NO_MEM=new Set(["jmp","jsr","jmpi"]);
const accCache=new Map();
function accOf(ph){ const hit=accCache.get(ph); if(hit!==undefined) return hit;
  let rec=null;
  if(ph>=0&&ph+1<prg.length){ const i=dec(ph); const md=i.md;
    if(!(md==="r"||md==="m"||md==="i"||md==="c")&&i.mn!=="kil"){
      const ctrl=!NO_MEM.has(i.mn)?false:(md==="a"||md==="q");
      if(!(NO_MEM.has(i.mn)&&!ctrl)){
      const absFromBytes=(md==="a"||md==="A"||md==="B"||md==="q")?(prg[ph+1]|(prg[ph+2]<<8)):undefined;
      const base=(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")?i.zp:(absFromBytes!==undefined?absFromBytes:i.abs);
      const mode=ctrl?0:({z:1,X:2,Y:3,a:4,A:5,B:6,I:7,J:8})[md];
      const flags=(UN_SAFE.has(i.mn)&&(md==="X"||md==="A"||md==="I")?1:0)|(md==="I"||md==="J"?2:0);
      const w=WR.has(i.mn)&&!(md==="I"||md==="J")?mode:0;
      const target=(!ctrl&&["jsr","jmp","jmpi"].includes(i.mn)&&mode)?base:(ctrl?base:undefined);
      rec={op:i.op,mn:i.mn,md,bytes:bytes(ph,i.len),rmode:mode,rbase:base,wmode:w,wbase:base,flags,target};
      } } }
  accCache.set(ph,rec); return rec; }
function eaOf(mode,base,sx,sy){ switch(mode){
    case 1: return base; case 2: return (base+sx)&0xff; case 3: return (base+sy)&0xff;
    case 4: return base; case 5: return (base+sx)&0xffff; case 6: return (base+sy)&0xffff;
    default: return null; } }
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const sha256=b=>require("crypto").createHash("sha256").update(b).digest("hex");
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };
out({t:"meta",band:BAND,producer:"tools/p161_ramcode.js",producerSha:sha256(fs.readFileSync(__filename)),
  staticSha:sha256(fs.readFileSync(path.join(W,"tools","paramlife_static.js"))),wrSha:WR_SHA,
  tape:TAPE,tapeSha:sha256(fs.readFileSync(path.join(W,TAPE))),frames:N,resets:RESETS,
  disp:DISP,table:TABLE,region:[RG0,RG1],cap:CAP});
/* 全局累计（跨 boot 保留） */
const RXE={},RXOP={},RXF={},RXB={};
const ENTRIES={},CTRL={},JSRT={};
const LOADS={},BUSW={},BUSV={},BUSF={};
const WCH=[]; let wchOverflow=0, wchByAddr={};
let pokeRegion=[],pokeFrames=new Set(),regionInits=[];
const disp={n:0},after={ok:0,nmi:0,other:0,opened:0}; const PT={};
const nmiVec=((prg[0x1fffb]<<8)|prg[0x1fffa])>>>0;
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,pendTgt=null,pendNmi=false,NMI=[],cur=null,prevPc=null;
let sx=0,sy=0,lastStart=null,win=new Array(WSIZE).fill(-1);
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const stats=tk=>PT[tk]||(PT[tk]={events:0,reason:{},ram:{},ramTotal:0});
function closeCur(reason){ if(!cur) return; const s=stats(cur.tk);
  s.events++; s.reason[reason]=(s.reason[reason]||0)+1;
  for(const k in cur.ram){ s.ram[k]=(s.ram[k]||0)+cur.ram[k]; s.ramTotal+=cur.ram[k]; }
  cur=null; }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++; lastPh=null; pendTgt=null; pendNmi=false; lastStart=null;
  sx=cpu.x; sy=cpu.y; closeCur("boot");
  win=[...m.subarray(RG0,RG0+WSIZE)];
  NMI=[0,1,2].map(d=>cpu.physOf(nmiVec+d)).filter(a=>a>=0);
  regionInits.push([boots,win.map(hex2).join(" ")]);
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){ if(inReg(addr)){ const ph=cpu.physOf(cpu.pc);
      const cell="$"+addr.toString(16);
      const k=(ph>=0?"ph$"+ph.toString(16):"ram$"+hex4(cpu.pc&0xffff))+"@"+cell;
      BUSW[k]=(BUSW[k]||0)+1; BUSV[cell+"="+hex2(value&0xff)]=(BUSV[cell+"="+hex2(value&0xff)]||0)+1;
      if(BUSF[addr]===undefined) BUSF[addr]=frame; }
    return ow(addr,value); };
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
    const donePh=lastPh, doneSX=sx, doneSY=sy;
    sx=cpu.x; sy=cpu.y;
    const curStart=cpu.pc&0xffff;
    const opcHere = ph>=0 ? prg[ph] : m[curStart];      /* 即将执行那条的 opcode（修 R2） */
    /* p160 原口径的 opc（区间机件专用，逐字保留） */
    const opc = ph>=0 ? prg[ph] : (prevPc===null?undefined:m[prevPc&0xffff]);
    /* 哨兵 W：窗口 16 字节逐指令比对 */
    for(let k=0;k<WSIZE;k++){ const nb=m[RG0+k];
      if(nb!==win[k]){ const addr=RG0+k; wchByAddr["$"+addr.toString(16)]=(wchByAddr["$"+addr.toString(16)]||0)+1;
        if(WCH.length<400) WCH.push({f:frame,addr:"$"+addr.toString(16),from:hex2(win[k]),to:hex2(nb),
          at:donePh===null?"run-start":(donePh>=0?"ph$"+donePh.toString(16):"ram$"+hex4(prevPc&0xffff)),
          sp:hex2(cpu.sp),boots,pokeNote:pokeFrames.has(frame)?"poke-frame":""});
        else wchOverflow++;
        win[k]=nb; } }
    /* 全局 E/C */
    if(ph<0&&inReg(curStart)){ RXE[curStart]=(RXE[curStart]||0)+1; RXOP[curStart]=hex2(opcHere);
      if(RXF[curStart]===undefined){ RXF[curStart]=frame; RXB[curStart]=[...m.subarray(curStart,curStart+16)].map(hex2).join(" "); }
      if(!(lastStart!==null&&inReg(lastStart))){ const e=ENTRIES[curStart]||(ENTRIES[curStart]={n:0,callers:{}});
        e.n++; const ck=donePh===null?"run-start":(donePh>=0?"ph$"+donePh.toString(16):"ram$"+hex4(prevPc&0xffff));
        e.callers[ck]=(e.callers[ck]||0)+1; } }
    /* 全局 B/L（R1：操作数从字节现读） */
    if(donePh!==null&&donePh>=0){ const ri=accOf(donePh);
      if(ri&&["jsr","jmp","jmpi"].includes(ri.mn)&&typeof ri.target==="number"&&inReg(ri.target)){
        const k="ph$"+donePh.toString(16)+"->$07"+((ri.target&0xff)>=0x10?"":""); CTRL[ri.target]=(CTRL[ri.target]||0)+1; }
      if(ri&&ri.wmode&&!(ri.flags&1)){ const ea=eaOf(ri.wmode,ri.wbase,doneSX,doneSY);
        if(ea!==null&&inReg(ea)){ const k="ph$"+donePh.toString(16)+"@$"+ea.toString(16);
          const L=LOADS[k]||(LOADS[k]={n:0,bytes:ri.bytes,mn:ri.mn,md:ri.md,vals:{},f0:frame,f1:frame,boots:{}});
          L.n++; const vk="$"+ea.toString(16)+"="+hex2(m[ea]); L.vals[vk]=(L.vals[vk]||0)+1;
          L.f1=frame; L.boots[boots]=(L.boots[boots]||0)+1; } } }
    /* RAM 内 JSR 的去向（修 R2 后用 opcHere） */
    if(ph<0&&inReg(curStart)&&opcHere===0x20){ const tg=(m[(curStart+1)&0xffff]|(m[(curStart+2)&0xffff]<<8))>>>0;
      const J=JSRT[curStart]||(JSRT[curStart]={}); J["$"+tg.toString(16)]=(J["$"+tg.toString(16)]||0)+1; }
    lastStart=curStart; prevPc=cpu.pc;
    /* ↓ $AE79 区间机件（p160 同口径逐字 fork，只保留 ram 计数） */
    if(donePh!==null&&cur&&donePh>=0){ if(donePh===NMI[0]) cur.nmiIn++; }
    if(ph===DISP){ disp.n++; const lo=m[0x2b], hi=m[0x2c], tgt=((hi<<8)|lo)>>>0;
      if(cur) closeCur("dispatch-inside");
      pendTgt=tgt; pendNmi=false; }
    else if(lastPh===DISP&&pendTgt!==null){
      if(NMI.some(a=>ph===a)){ if(!pendNmi){ after.nmi++; pendNmi=true; } }
      else if(ph===cpu.physOf(pendTgt)){ after.ok++; after.opened++;
        cur={tk:"$"+pendTgt.toString(16),ram:{},depth:0,nmiIn:0,n:1};
        if(ph<0) cur.ram["$"+(prevPc&0xffff).toString(16)]=1;
        if(opc===0x60) closeCur("rts");
        else if(opc===0x40) closeCur("rti");
        else if(opc===0x20) cur.depth=1; }
      else { after.other++; pendTgt=null; } }
    else if(cur){ cur.n++;
      if(!(ph>=0)){ const rk="$"+(prevPc&0xffff).toString(16); cur.ram[rk]=(cur.ram[rk]||0)+1; }
      if(opc===0x20){ cur.depth++; }
      else if(opc===0x60){ if(cur.depth===0){ closeCur("rts"); lastPh=ph; lastStart=curStart; if(oe)oe(); return; } else cur.depth--; }
      else if(opc===0x40&&cur.depth===0){ closeCur("rti"); lastPh=ph; lastStart=curStart; if(oe)oe(); return; }
      if(cur&&cur.n>=CAP) closeCur("cap"); }
    lastPh=ph;
    if(oe)oe(); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ out({t:"boot",f,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk){ if(inReg(a)){ pokeRegion.push({f,a:"$"+a.toString(16),v:hex2(v)}); pokeFrames.add(f); } m[a]=v; }
  machine.frame(); }
closeCur("run-end");
const top=(o,n)=>Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,n||Object.keys(o).length);
const jsrResolved={};
for(const [a,js] of Object.entries(JSRT)){ const per={};
  for(const [t,c] of Object.entries(js)){ per[t]={n:c}; }
  jsrResolved["$"+parseInt(a).toString(16)]=per; }
out({t:"tail",band:BAND,frames:N,boots,
  ramExec:Object.entries(RXE).map(([a,n])=>({addr:"$"+parseInt(a).toString(16),n,opcode:RXOP[a],firstFrame:RXF[a],bytesAtFirstExec:RXB[a]})),
  entries:Object.fromEntries(Object.entries(ENTRIES).map(([a,e])=>["$"+parseInt(a).toString(16),{n:e.n,callers:top(e.callers)}])),
  ctrlByTarget:Object.fromEntries(Object.entries(CTRL).map(([a,n])=>["$"+parseInt(a).toString(16),n])),
  jsrTargets:jsrResolved,
  loadDetail:Object.entries(LOADS).map(([k,L])=>({site:k,n:L.n,bytes:L.bytes,mn:L.mn,md:L.md,f0:L.f0,f1:L.f1,boots:L.boots,vals:top(L.vals)})),
  busSites:BUSW,busVals:BUSV,busFirstFrame:Object.fromEntries(Object.entries(BUSF).map(([a,f])=>["$"+(+a).toString(16),f])),
  windowChanges:WCH,windowChangesOverflow:wchOverflow,windowChangesByAddr:wchByAddr,
  pokeRegion,regionInits,regionFinal:[...m.subarray(RG0,RG0+WSIZE)].map(hex2).join(" "),
  disp,after,perTargetRam:Object.fromEntries(Object.entries(PT).map(([tk,s])=>[tk,{ramArrivals:s.ramTotal,events:s.events}]))});
if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
const sumRam=Object.values(PT).reduce((a,s)=>a+s.ramTotal,0);
console.log("PASS S1; band="+BAND+" 派发="+disp.n+" ok="+after.ok+" 区间内RAM笔="+sumRam
  +" 全局RAM执行="+Object.values(RXE).reduce((a,x)=>a+x,0)+" 装载站="+Object.keys(LOADS).length
  +" bus笔="+Object.values(BUSW).reduce((a,x)=>a+x,0)+" 窗口变化="+Object.values(wchByAddr).reduce((a,x)=>a+x,0)+(wchOverflow?"(溢出"+wchOverflow+")":""));
