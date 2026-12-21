"use strict";
/* P5b160 · $AE79 跳表落点例程在区间内对零页/$04 页单元的**读**与**写**归属（承 p159：写 census 已有，本批补读）。
 * 为什么不能用 bus.read：编译档把常量读编成 readConst（不经过 bus.read），bus 口径的读会漏 ⇒
 *   本批改用「解码出的操作数访问 × 动态执行证据」：只有 onEnd 证实这条指令在区间内执行过，才计入它的操作数访问。
 *   代价是读到的**值**取自指令末的 bus.mem（纯读安全；RMW/间址不记值），收益是不依赖编译档外壳。
 * 口径（与 p159 逐格互钉）：
 *  D 派发：到达 ph$0ae76（STA $2C 末）→ tgt=(ram[$2C]<<8)|ram[$2B]；落点＝派发后第一条到达。
 *  I 区间：JSR(0x20) 深度＋1、RTS(0x60) 深度－1，归零那条 RTS 的末＝收口；dispatch-inside/cap/boot/run-end 同 p159。
 *  A 归属：一条指令的操作数访问＝ISA 级（nop 带操作数在本核里也读总线，见 core/cpu/mos6502.js:312，照记并标 kind）；
 *    变址有效地址用**指令开始时**的 X/Y（onEnd 时 X/Y 可能已被本条改掉：LDX abs,X 一类标 unsafe 并排除）。
 *    间址 (zp,X)/(zp),Y 记两个指针字节 kind=IND，不记值；(zp),Y 的跨页补偿读不记。
 *    深度>0（子程序体内）的访问单列 rdSub/wrSub ⇒ "区间内"不等于"该例程自身写的"。
 * 交付门：首行 meta 记本工具自身 sha256＋带子 sha256（J4 最终字节门）；WR 集合从 core 源码现读，不抄副本。
 * 用法：node p160_access.js --tape t --band b --frames N --json out.jsonl */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n);
  return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const hex2=b=>b.toString(16).padStart(2,"0"), hex4=b=>b.toString(16).padStart(4,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
const DISP=0x0ae76, TABLE=0x0ae79, NENT=20, CAP=400, TOPN=20;
const EXP_HOST="b9 79 ae 85 2b b9 7a ae 85 2c 6c 2b 00";
if(bytes(0x0ae6c,13)!==EXP_HOST) throw new Error("S1 宿主钉失配 got="+bytes(0x0ae6c,13));
const TARGETS=[]; for(let A=0;A<NENT;A++) TARGETS.push(((prg[TABLE+2*A+1]<<8)|prg[TABLE+2*A])>>>0);
/* 写助记符集合：从核源码现读（口径与执行核一致），并记它的 sha 片段进 meta */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const wrLit=specSrc.match(/const WR=new Set\(\[([\s\S]*?)\]\)/);
if(!wrLit) throw new Error("WR 集合未找到");
const WR=new Set(wrLit[1].split(/[,\n]/).map(s=>s.trim().replace(/^["']|["']$/g,"")).filter(Boolean));
const WR_SHA=require("crypto").createHash("sha256").update(wrLit[1]).digest("hex").slice(0,12);
const ZPWATCH={0x12:"$12",0x43:"$43",0x19:"$19",0x1a:"$1A",0x1b:"$1B",0x29:"$29",0x2a:"$2A"};
const HEAD={0x12:"$12",0x19:"$19",0x1a:"$1A",0x1b:"$1B",0x29:"$29",0x2a:"$2A",0x43:"$43"};
const NO_MEM=new Set(["jmp","jsr","jmpi"]);
/* RMW 类：本核 rmw() 先写回原值再写新值＝一条指令两笔 bus.write（core/cpu/mos6502.js:107）*/
const RMW_OPC=new Set([0x06,0x0e,0x16,0x1e,0x26,0x2e,0x36,0x3e,0x46,0x4e,0x56,0x5e,0x66,0x6e,0x76,0x7e,0xf6,0xfe,0xc6,0xce,0xd6,0xde,0xe6,0xee,
  0x07,0x17,0x0f,0x1f,  /* slo  z/X/a/A  */
  0x47,0x57,0x4f,0x5f,  /* sre  z/X/a/B  */
  0x27,0x37,0x2f,0x3f,  /* rla  z/X/a/B  */
  0x67,0x77,0x6f,0x7f,  /* rra  z/X/a/B  */
  0xc7,0xd7,0xcf,0xdf,  /* dcp  z/X/a/B  */
  0xe7,0xf7,0xef,0xff]);/* isb  z/X/a/B  */
const UN_SAFE=new Set(["ldx","lax"]);
/* 单元标签与 p159 的写 census 同名（$2A/$1A/$1B 大写），否则跨批 key 对不上 */
const cellOf=(ea)=> ZPWATCH[ea] || (ea<0x100 ? "$"+hex2(ea) : (ea>=0x0400&&ea<0x0500 ? "$"+ea.toString(16) : null));
/* 静态：一个 phys 单元格的操作数访问模型 [rmode,rbase,wmode,wbase,flags]
 *  mode: 0 无 | 1 z | 2 zp,X | 3 zp,Y | 4 abs | 5 abs,X | 6 abs,Y | 7 (zp,X) | 8 (zp),Y
 *  flags bit0 unsafe（目的寄存器就是变址寄存器）| bit1 间接 | bit2 固定地址（可跨口径对账） */
const accCache=new Map();
function accOf(ph){ const hit=accCache.get(ph); if(hit!==undefined) return hit;
  let rec=null;
  if(ph>=0&&ph+1<prg.length){ const i=dec(ph); const md=i.md;
    if(!(md==="r"||md==="m"||md==="i"||md==="c")&&!(md==="a"&&NO_MEM.has(i.mn))&&i.mn!=="kil"){
      const base=(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")?i.zp:i.abs;
      const mode=({z:1,X:2,Y:3,a:4,A:5,B:6,I:7,J:8})[md];
      const flags=(UN_SAFE.has(i.mn)&&(md==="X"||md==="A"||md==="I")?1:0)|(md==="I"||md==="J"?2:0)
        |(md==="z"||md==="a"?4:0);
      const w=WR.has(i.mn)&&!(md==="I"||md==="J")?mode:0;
      rec={op:i.op,mn:i.mn,md,rmode:mode,rbase:base,wmode:w,wbase:base,flags};
    } }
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
out({t:"meta",band:BAND,producer:"tools/p160_access.js",producerSha:sha256(fs.readFileSync(__filename)),
  staticSha:sha256(fs.readFileSync(path.join(W,"tools","paramlife_static.js"))),wrSha:WR_SHA,
  tape:TAPE,tapeSha:sha256(fs.readFileSync(path.join(W,TAPE))),frames:N,resets:RESETS,
  disp:DISP,table:TABLE,nent:NENT,cap:CAP,topn:TOPN});
const disp={n:0,perTarget:{}}, after={ok:0,nmi:0,other:{},opened:0,closed:0};
const PT={}; const nmiVec=((prg[0x1fffb]<<8)|prg[0x1fffa])>>>0;
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,pendTgt=null,pendNmi=false,NMI=[],cur=null,prevPc=null;
let sx=0,sy=0;
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const stats=tk=>PT[tk]||(PT[tk]={events:0,reason:{},insTotal:0,maxIns:0,minIns:1e9,wn:0,rn:0,w:{},cells:{},rd:{},rc:{},rv:{},
  wd:{},wc:{},rdSub:0,wrSub:0,unsafe:0,unsafeSites:{},indR:0,indW:0,nmiIn:0,busW:0,fixedMismatch:{},fixedChecked:0,fixedMatch:0,
  headR:{},headW:{},hostR:0,hostW:0,ram:{},ramTotal:0,setTotal:0});
function bumpHead(o,cell){ o[cell]=(o[cell]||0)+1; }
function closeCur(reason){ if(!cur) return; const s=stats(cur.tk);
  s.events++; s.reason[reason]=(s.reason[reason]||0)+1; s.insTotal+=cur.n;
  s.maxIns=Math.max(s.maxIns,cur.n); s.minIns=Math.min(s.minIns,cur.n);
  s.wn+=cur.wn; s.rn+=cur.rn; s.rdSub+=cur.rdSub; s.wrSub+=cur.wrSub; s.unsafe+=cur.unsafe;
  s.indR+=cur.indR; s.indW+=cur.indW; s.nmiIn+=cur.nmiIn; s.busW+=cur.busW; s.fixedChecked+=cur.fixedChecked;
  for(const k in cur.rd) s.rd[k]=(s.rd[k]||0)+cur.rd[k];
  for(const k in cur.rc) s.rc[k]=(s.rc[k]||0)+cur.rc[k];
  for(const k in cur.rv) s.rv[k]=(s.rv[k]||0)+cur.rv[k];
  for(const k in cur.wd) s.wd[k]=(s.wd[k]||0)+cur.wd[k];
  for(const k in cur.wc) s.wc[k]=(s.wc[k]||0)+cur.wc[k];
  for(const k in cur.unsafeSites) s.unsafeSites[k]=(s.unsafeSites[k]||0)+cur.unsafeSites[k];
  for(const k in cur.busWant){ const got=cur.w[k]||0;
    if(got===cur.busWant[k]) s.fixedMatch++;
    else { const mk=k+" want="+cur.busWant[k]+" bus="+got; s.fixedMismatch[mk]=(s.fixedMismatch[mk]||0)+1; } }
  for(const c in cur.headR) bumpHead(s.headR,c); for(const c in cur.headW) bumpHead(s.headW,c);
  for(const c in cur.cells) s.cells[c]=(s.cells[c]||0)+cur.cells[c];
  for(const k in cur.w) s.w[k]=(s.w[k]||0)+cur.w[k];
  for(const k in cur.ram) s.ram[k]=(s.ram[k]||0)+cur.ram[k];
  s.ramTotal+=Object.values(cur.ram).reduce((a,x)=>a+x,0);
  s.setTotal+=cur.set.length; s.hostR+=cur.hostR; s.hostW+=cur.hostW;
  after.closed++; cur=null; }
function noteAccess(ph,rec,ea,kind){ /* kind: r/w；ea 已由调用方算好 */
  const cell=cellOf(ea); if(cell===null) return;
  if(kind==="r"){ cur.rn++; cur.rc[cell]=(cur.rc[cell]||0)+1;
    const k="ph$"+ph.toString(16)+"@"+cell+(rec.flags&2?"*":""); cur.rd[k]=(cur.rd[k]||0)+1;
    if(HEAD[ea]) bumpHead(cur.headR,cell); if(cur.onHost) cur.hostR++;
    if(!(rec.flags&2)&&!(rec.wmode)) cur.rv[cell+"="+hex2(m[ea])]=(cur.rv[cell+"="+hex2(m[ea])]||0)+1;
    if(rec.flags&2) cur.indR++; if(cur.depth>0) cur.rdSub++; }
  else { const k="ph$"+ph.toString(16)+"@"+cell+(rec.flags&2?"*":"");
    cur.wd[k]=(cur.wd[k]||0)+1; cur.wc[cell]=(cur.wc[cell]||0)+1;
    if(HEAD[ea]) bumpHead(cur.headW,cell); if(cur.onHost) cur.hostW++;
    if(cur.depth>0) cur.wrSub++; } }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++; lastPh=null; pendTgt=null; pendNmi=false;
  sx=cpu.x; sy=cpu.y; closeCur("boot");
  NMI=[0,1,2].map(d=>cpu.physOf(nmiVec+d)).filter(a=>a>=0);
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){ if(cur&&(ZPWATCH[addr]||(addr>=0x0400&&addr<0x0500))){
      const cell=ZPWATCH[addr]||("$"+addr.toString(16));   /* 标签逐字符沿用 p159：$04 页不补零 */
      const k="ph$"+cpu.physOf(cpu.pc).toString(16)+"@"+cell;
      cur.w[k]=(cur.w[k]||0)+1; cur.wn++; cur.busW++;
      const ck=cell+"="+hex2(value&0xff); cur.cells[ck]=(cur.cells[ck]||0)+1; }
    return ow(addr,value); };
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
    const donePh=lastPh, doneSX=sx, doneSY=sy;            /* 刚执行完那条指令的起始现场 */
    sx=cpu.x; sy=cpu.y;                                    /* 下一条指令的起始现场 */
    const opc = ph>=0 ? prg[ph] : (prevPc===null?undefined:m[prevPc&0xffff]);
    prevPc=cpu.pc;
    if(donePh!==null&&cur&&donePh>=0){
      const rec=accOf(donePh);
      if(rec){ if(rec.flags&1){ cur.unsafe++; const k="ph$"+donePh.toString(16)+"@"+rec.mn;
            cur.unsafeSites[k]=(cur.unsafeSites[k]||0)+1; }
        else { if(rec.wmode){ const ea=eaOf(rec.wmode,rec.wbase,doneSX,doneSY); if(ea!==null) noteAccess(donePh,rec,ea,"w"); }
          if(rec.rmode===7){ const b=(rec.rbase+doneSX)&0xff; noteAccess(donePh,rec,b,"r"); noteAccess(donePh,rec,(b+1)&0xff,"r"); }
          else if(rec.rmode===8){ noteAccess(donePh,rec,rec.rbase,"r"); noteAccess(donePh,rec,(rec.rbase+1)&0xff,"r"); }
          else if(rec.rmode){ const ea=eaOf(rec.rmode,rec.rbase,doneSX,doneSY); if(ea!==null) noteAccess(donePh,rec,ea,"r"); }
          if((rec.flags&4)&&rec.wmode){ const ea=eaOf(rec.wmode,rec.wbase,doneSX,doneSY);
            const cell=cellOf(ea);
            /* bus.write 的站点标签是**写入事件 PC**＝写指令执行完之后的 PC（p159 同口径），
               onEnd 时 cpu.pc 已经是下一条 ⇒ 对齐比较要用 ph，不是写指令自身的 ph */
            if(cell!==null&&(ZPWATCH[ea]||(ea>=0x0400&&ea<0x0500))){ const key="ph$"+ph.toString(16)+"@"+cell;
              cur.busWant[key]=(cur.busWant[key]||0)+(RMW_OPC.has(rec.op)?2:1); cur.fixedChecked++; } }
        } }
      if(donePh===NMI[0]) cur.nmiIn++;
      cur.onHost=(donePh>=0xae60&&donePh<=0xae76)?1:0; }
    if(ph===DISP){ disp.n++; const lo=m[0x2b], hi=m[0x2c], tgt=((hi<<8)|lo)>>>0, tk="$"+tgt.toString(16);
      disp.perTarget[tk]=(disp.perTarget[tk]||0)+1;
      if(cur) closeCur("dispatch-inside");
      pendTgt=tgt; pendNmi=false; }
    else if(lastPh===DISP&&pendTgt!==null){
      if(NMI.some(a=>ph===a)){ if(!pendNmi){ after.nmi++; pendNmi=true; } }
      else if(ph===cpu.physOf(pendTgt)){ after.ok++; after.opened++;
        cur={tk:"$"+pendTgt.toString(16),tphys:ph,f0:frame,n:1,set:[],w:{},cells:{},wn:0,busW:0,busWant:{},rn:0,
             rd:{},rc:{},rv:{},wd:{},wc:{},rdSub:0,wrSub:0,unsafe:0,unsafeSites:{},indR:0,indW:0,nmiIn:0,
             fixedChecked:0,fixedMismatch:{},headR:{},headW:{},ram:{},depth:0,onHost:0,hostR:0,hostW:0};
        if(ph<0) cur.ram["$"+(prevPc&0xffff).toString(16)]=1;
        if(opc===0x60) closeCur("rts");
        else if(opc===0x40) closeCur("rti");
        else if(opc===0x20) cur.depth=1; }
      else { const k="ph$"+ph.toString(16); after.other[k]=(after.other[k]||0)+1; pendTgt=null; } }
    else if(cur){ cur.n++;
      if(ph>=0) cur.set.push(ph); else { const rk="$"+(prevPc&0xffff).toString(16); cur.ram[rk]=(cur.ram[rk]||0)+1; }
      if(opc===0x20){ cur.depth++; }
      else if(opc===0x60){ if(cur.depth===0){ closeCur("rts"); lastPh=ph; if(oe)oe(); return; } else cur.depth--; }
      else if(opc===0x40&&cur.depth===0){ closeCur("rti"); lastPh=ph; if(oe)oe(); return; }
      if(cur&&cur.n>=CAP) closeCur("cap"); }
    lastPh=ph;
    if(oe)oe(); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ out({t:"boot",f,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame(); }
closeCur("run-end");
const top=(o,n)=>Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,n||TOPN);
const perT={};
for(const [tk,s] of Object.entries(PT)){
  perT[tk]={events:s.events,reason:s.reason,insTotal:s.insTotal,maxIns:s.maxIns,minIns:s.minIns===1e9?null:s.minIns,
    insPerRead:s.rn?+(s.insTotal/s.rn).toFixed(1):null,
    readTotal:s.rn,readSub:s.rdSub,readSites:top(s.rd),readCells:Object.entries(s.rc).sort((a,b)=>b[1]-a[1]).slice(0,12),
    readVals:top(s.rv,10),indRead:s.indR,headRead:top(s.headR,8),
    writeDecodeTotal:Object.values(s.wd).reduce((a,x)=>a+x,0),writeSub:s.wrSub,writeDecodeSites:top(s.wd),
    writeCells:Object.entries(s.wc).sort((a,b)=>b[1]-a[1]).slice(0,12),headWrite:top(s.headW,8),
    writeBusTotal:s.busW,writeBusSites:top(s.w,6),
    fixedChecked:s.fixedChecked,fixedMatch:s.fixedMatch,fixedMismatch:Object.entries(s.fixedMismatch).sort((a,b)=>b[1]-a[1]).slice(0,6),
    unsafe:s.unsafe,unsafeSites:top(s.unsafeSites,6),
    hostRead:s.hostR,hostWrite:s.hostW,nmiInside:s.nmiIn,ramArrivals:s.ramTotal,cellInstrs:s.setTotal};
}
out({t:"tail",band:BAND,frames:N,boots,nmiVec:"$"+nmiVec.toString(16),disp,after,perTarget:perT,
  note:"读＝解码出的操作数访问×该指令在区间内执行过的动态证据（不依赖编译档外壳）；变址 EA 用指令起始 X/Y；"
     +"unsafe＝目的寄存器就是变址寄存器（LDX abs,X 一类）已排除；readSub/writeSub＝发生在深度>0 子程序体内的部分；"
     +"readVals 取指令末 bus.mem，只发纯读非间址站点；nmiInside＝区间内到达 NMI 首单元那条指令的笔数（抢占污染上界）"});
if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
console.log("PASS S1; band="+BAND+" 派发="+disp.n+" ok="+after.ok+" nmi="+after.nmi+" 落点项="+Object.keys(perT).length
  +" 读笔="+Object.values(PT).reduce((a,s)=>a+s.rn,0)+" 写解码="+Object.values(PT).reduce((a,s)=>a+Object.values(s.wd).reduce((x,y)=>x+y,0),0)
  +" unsafe="+Object.values(PT).reduce((a,s)=>a+s.unsafe,0));
