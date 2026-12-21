"use strict";
/* P5b159 · $AE79 跳表落点例程的动态画像（承 p158：表布局已判定；本批问「每一项被派发时实际执行了什么、写了哪些单元」）。
 * 通道（零改写；cpu.onEnd 逐指令末＋bus.write）：
 *  D 派发：到达 ph$0ae76（STA $2C 末）→ tgt=(ram[$2C]<<8)|ram[$2B]；与 p158 同口径 ⇒ 逐落点笔数可跨批互钉。
 *  I 例程区间：落点＝派发后第一条到达（physOf(tgt)）；JSR(0x20) 深度＋1、RTS(0x60) 深度－1，深度归零处那条 RTS
 *    的末＝本例程返回＝区间收口（只认第一条 RTS 会把子程序返回当成本例程返回）；落点首条即 RTS＝当场收口；
 *    区间内再次到达派发点＝dispatch-inside（外层当场收口，理由具名）；超 CAP 条＝cap；复位/带末＝boot/run-end。
 *    每区间记录：指令数、执行到的 phys 集合、首 10 条相对偏移签名、区间内 bus.write 命中观测单元的 (写手 ph,单元) 与 (单元,值)。
 *  S 静态对照：只从 ROM 图读落点首字节/首助记符，以及「不跟随分支的线性扫描到第一个 RTS」的指令数与该窗口内分支条数
 *    （分支条数就是这条静态对照的弱点标注）；本批不做 CFG、不主张可达集。
 * 交付门：首行 meta 记本工具自身 sha256＋带子 sha256 ⇒ 汇总端可比对「读数出自哪一份字节」（J4 最终字节门）。
 * 用法：node p159_targets.js [--tape t --band b --frames N --json out.jsonl] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n);
  return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const hex2=b=>b.toString(16).padStart(2,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
const DISP=0x0ae76, TABLE=0x0ae79, NENT=20, CAP=400, SETCAP=6000;
const EXP_HOST="b9 79 ae 85 2b b9 7a ae 85 2c 6c 2b 00";
if(bytes(0x0ae6c,13)!==EXP_HOST) throw new Error("S1 宿主钉失配 got="+bytes(0x0ae6c,13));
const TARGETS=[]; for(let A=0;A<NENT;A++) TARGETS.push(((prg[TABLE+2*A+1]<<8)|prg[TABLE+2*A])>>>0);
const ZPWATCH={0x12:"$12",0x43:"$43",0x19:"$19",0x1a:"$1A",0x1b:"$1B",0x29:"$29",0x2a:"$2A"};
/* 静态：落点首字节＋不跟随分支的线性扫描 */
const STATIC={};
for(const t of TARGETS){ if(STATIC[t]) continue;
  let pc=t,n=0,br=0,rts=null;
  while(pc<0x0c000&&n<0x100){ const i=ST.dec(pc);
    if(i.mn==="rts"){rts=n;break;}
    if(i.mn==="rti"||i.mn==="brk"||i.mn==="???"||i.mn==="kil") break;
    if(i.md==="r") br++;
    n++; pc+=i.len; }
  STATIC[t]={firstByte:"$"+hex2(prg[t]),firstMn:ST.dec(t).mn,linearToRts:rts,scanIns:n,branches:br};
}
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
let FD=null,WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n";
  if(FD!==null){ if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; } };
if(TAPE&&BAND&&N&&JOUT){
  if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
  const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
  const tape=tapeDoc.frames;
  const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
  const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
  FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
  const sha256=b=>require("crypto").createHash("sha256").update(b).digest("hex");
  out({t:"meta",band:BAND,producer:"tools/p159_targets.js",producerSha:sha256(fs.readFileSync(__filename)),
    tape:TAPE,tapeSha:sha256(fs.readFileSync(path.join(W,TAPE))),frames:N,resets:RESETS,
    disp:DISP,table:TABLE,nent:NENT,cap:CAP,setcap:SETCAP});
  const disp={n:0,perTarget:{}}, after={ok:0,nmi:0,other:{},opened:0,closed:0,closedAtBoot:0};
  const PT={}; const nmiVec=((prg[0x1fffb]<<8)|prg[0x1fffa])>>>0;
  let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,pendTgt=null,pendNmi=false,NMI=[],cur=null,prevPc=null;
  const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
  const stats=tk=>PT[tk]||(PT[tk]={events:0,reason:{},insTotal:0,n1:0,set:{},sig:{},writes:{},cells:{},wn:0,maxIns:0,minIns:1e9,frames:[],setOverflow:false,ram:{},ramTotal:0});
  function closeCur(reason){ if(!cur) return; const s=stats(cur.tk);
    s.events++; s.reason[reason]=(s.reason[reason]||0)+1; s.insTotal+=cur.n;
    s.maxIns=Math.max(s.maxIns,cur.n); s.minIns=Math.min(s.minIns,cur.n);
    if(cur.n===1) s.n1++;
    for(const p of cur.set) if(!s.set[p]) { if(Object.keys(s.set).length<SETCAP) s.set[p]=1; else s.setOverflow=true; }
    const sg=cur.rel.slice(0,10).join(","); s.sig[sg]=(s.sig[sg]||0)+1;
    for(const k in cur.w) s.writes[k]=(s.writes[k]||0)+cur.w[k];
    for(const c in cur.cells) s.cells[c]=(s.cells[c]||0)+cur.cells[c];
    s.wn+=cur.wn; if(s.frames.length<4) s.frames.push(cur.f0);
    s.maxDepth=Math.max(s.maxDepth||0,cur.maxDepth);
    if(cur.depth!==0&&(reason==="rts"||reason==="rti")) s.unbalanced=(s.unbalanced||0)+1;
    for(const k in cur.ram) s.ram[k]=(s.ram[k]||0)+cur.ram[k];
    s.ramTotal+=Object.values(cur.ram).reduce((a,x)=>a+x,0);
    if(reason==="boot") after.closedAtBoot++;
    after.closed++; cur=null; }
  function boot(){
    machine=new Machine(require("./rom_image.js").readRom([]));
    machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
      codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
      ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
      idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
    m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++; lastPh=null; pendTgt=null; pendNmi=false;
    closeCur("boot");
    NMI=[0,1,2].map(d=>cpu.physOf(nmiVec+d)).filter(a=>a>=0);
    const ow=bus.write.bind(bus);
    bus.write=function(addr,value){ if(cur&&(ZPWATCH[addr]||(addr>=0x0400&&addr<0x0500))){
        const cell=ZPWATCH[addr]||("$"+addr.toString(16));
        const k="ph$"+cpu.physOf(cpu.pc).toString(16)+"@"+cell;
        cur.w[k]=(cur.w[k]||0)+1; cur.wn++; const ck=cell+"="+hex2(value&0xff); cur.cells[ck]=(cur.cells[ck]||0)+1; }
      return ow(addr,value); };
    const oe=cpu.onEnd;
    cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
      /* onEnd 时 cpu.pc 已是下一条指令首址 ⇒ 本条首址＝上一次 onEnd 的 pc；physOf<0 的到达＝零页常驻代码
         （本机实测 $07f0/$07f3），opcode 只能从 RAM 视图取，否则 JSR/RTS 深度会漏计。 */
      const opc = ph>=0 ? prg[ph] : (prevPc===null?undefined:m[prevPc&0xffff]);
      prevPc=cpu.pc;
      if(ph===DISP){ disp.n++; const lo=m[0x2b], hi=m[0x2c], tgt=((hi<<8)|lo)>>>0, tk="$"+tgt.toString(16);
        disp.perTarget[tk]=(disp.perTarget[tk]||0)+1;
        if(cur) closeCur("dispatch-inside");
        pendTgt=tgt; pendNmi=false; }
      else if(lastPh===DISP&&pendTgt!==null){
        if(NMI.some(a=>ph===a)){ if(!pendNmi){ after.nmi++; pendNmi=true; } }
        else if(ph===cpu.physOf(pendTgt)){ after.ok++; after.opened++;
          cur={tk:"$"+pendTgt.toString(16),tphys:ph,f0:frame,n:1,set:ph>=0?[ph]:[],rel:[ph>=0?0:null],w:{},cells:{},wn:0,
               depth:0,maxDepth:0,ram:{}};
          if(ph<0) cur.ram["$"+(prevPc&0xffff).toString(16)]=1;
          if(opc===0x60) closeCur("rts");
          else if(opc===0x40) closeCur("rti");
          else if(opc===0x20) cur.depth=1; }
        else { const k="ph$"+ph.toString(16); after.other[k]=(after.other[k]||0)+1; pendTgt=null; } }
      else if(cur){ cur.n++;
        if(ph>=0){ cur.set.push(ph); cur.rel.push(ph-cur.tphys); }
        else { const rk="$"+(prevPc&0xffff).toString(16); cur.ram[rk]=(cur.ram[rk]||0)+1; }
        if(opc===0x20){ cur.depth++; if(cur.depth>cur.maxDepth) cur.maxDepth=cur.depth; }
        else if(opc===0x60){ if(cur.depth===0) closeCur("rts"); else cur.depth--; }
        else if(opc===0x40&&cur.depth===0) closeCur("rti");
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
  const perT={};
  for(const [tk,s] of Object.entries(PT)){ const t=parseInt(tk.slice(1),16);
    perT[tk]={events:s.events,reason:s.reason,unbalanced:s.unbalanced||0,maxDepth:s.maxDepth||0,insTotal:s.insTotal,
      meanIns:+(s.insTotal/Math.max(1,s.events)).toFixed(2),maxIns:s.maxIns,minIns:s.minIns===1e9?null:s.minIns,n1:s.n1,
      setSize:Object.keys(s.set).length,setOverflow:s.setOverflow,
      setMin:"$"+Math.min(...Object.keys(s.set).map(x=>parseInt(x,16))).toString(16),
      setMax:"$"+Math.max(...Object.keys(s.set).map(x=>parseInt(x,16))).toString(16),
      sigKinds:Object.keys(s.sig).length,sigTop:Object.entries(s.sig).sort((a,b)=>b[1]-a[1]).slice(0,2),
      writeTotal:s.wn,writes:Object.entries(s.writes).sort((a,b)=>b[1]-a[1]).slice(0,6),
      cells:Object.entries(s.cells).sort((a,b)=>b[1]-a[1]).slice(0,8),
      ramArrivals:s.ramTotal,ramTop:Object.entries(s.ram).sort((x,y)=>y[1]-x[1]).slice(0,4),
      static:STATIC[t]||null};
  }
  const tail={t:"tail",band:BAND,frames:N,boots,nmiVec:"$"+nmiVec.toString(16),disp,after,perTarget:perT,
    note:"静态只给落点首字节与不跟随分支的线性扫描（branches＝该对照的弱点标注）；执行集合只发布不判"};
  out(tail); if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
  console.log("PASS S1; band="+BAND+" 派发="+disp.n+" ok="+after.ok+" nmi="+after.nmi+" 落点项="+Object.keys(perT).length
    +" opened="+after.opened+" closed="+after.closed+" closedAtBoot="+after.closedAtBoot
    +" other="+JSON.stringify(after.other));
}else{ console.log("STATIC ONLY PASS");
  console.log(JSON.stringify(TARGETS.map((t,A)=>({A,Y:"$"+hex2(2*A),t:"$"+t.toString(16),s:STATIC[t]})),null,1)); }
