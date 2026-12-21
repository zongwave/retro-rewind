"use strict";
/* P5b163 · bank5 尾跳块体（log $8832..$8851）的闸门与来源：早返判据、被吃掉多少、$07CE 表的值从哪来。
 * 块体逐指令解码（本工具按 ROM 现算校验，不采信任何文档）：
 *   $8832 a5 01     LDA $01        ← 内部入口(两条相对分支命中)才走这条；外部 17 站全跳 $8834
 *   $8834 99 ce 07  STA $07CE,Y    ← 把调用方传入的 A 写进 $07CE 表
 *   $8837 e0 04     CPX #$04
 *   $8839 b0 0a     BCS $8845      ← X>=4 ⇒ 走"端口=Y&$0F"支
 *   $883b bd 34 07  LDA $0734,X    ← ★闸门字节
 *   $883e d0 11     BNE $8851      ← ★非零 ⇒ 直接 RTS，不写 APU
 *   $8840 8c f1 07  STY $07F1      ← 端口＝Y 整字节（X<4 支）
 *   $8843 f0 06     BEQ $884b
 *   $8845 98        TYA
 *   $8846 29 0f     AND #$0F
 *   $8848 8d f1 07  STA $07F1      ← 端口＝Y&$0F（X>=4 支）
 *   $884b b9 ce 07  LDA $07CE,Y    ← 回读刚写进去的字节
 *   $884e 4c f0 07  JMP $07F0      ← 蹦床：sta $4000+port; rts（jmp 取代 RTS ⇒ 调用方直接从蹦床返回）
 *   $8851 60        RTS            ← 早返出口
 * 于是"进入＝早返 或 输出"是一条**可穷尽**的划分；p162 发布过 ΣtailEnt−rxe＝341/5833/9346，
 * 本批要回答的是那批差额是否**全部**＝这条 BNE 早返，以及早返是否**只**由它产生。
 * 一台仪器四层现场（逐指令钩 cpu.onEnd；onEnd 时 cpu.pc 已是下一条 ⇒ donePh＝刚执行完的那条）：
 *   A1 进入现场：入口 log、A/X/Y、闸门字节 m[$0734+X]、上一条已执行指令（外部站归属）
 *   A2 出口归属：donePh===$8851 ⇒ 早返；donePh===$884e ⇒ 输出（并读 $7f1 端口与回读值）
 *   A3 预测⇄观测：按 (X, 闸门字节) 预测路径/端口/写值，与 A2 逐笔对撞（不是统计相关）
 *   A4 $07CE..$07DE 的写手站直方（bus.write 通道，含块体自己 ph$14834 与块外生产者）
 * 用法：node p163_gate.js --tape t --band b --frames N --json out.jsonl */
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
const flush=()=>{ if(WBUF.length){fs.writeSync(FD,WBUF);WBUF="";} };   /* p162 F3：收尾必刷，否则 0 字节产物还报 PASS */

const LB=0x8000, PB=0x14000;                  /* bank5＝$8000 起 16KB 窗（p162 坐标系勘正） */
const LOG=ph=>LB+(ph-PB), PH=log=>PB+(log-LB);
const BLK=[PH(0x8832),PH(0x8852)];
const I={in:PH(0x8832),sta:PH(0x8834),cpx:PH(0x8837),bcs:PH(0x8839),lda:PH(0x883b),bne:PH(0x883e),
         sty:PH(0x8840),beq:PH(0x8843),tya:PH(0x8845),and:PH(0x8846),sta2:PH(0x8848),
         lda2:PH(0x884b),jmp:PH(0x884e),rts:PH(0x8851)};
const inA=(a,r)=>a!==null&&a>=r[0]&&a<r[1];
/* 块体字节自检：ROM 字节与上面这份解码不一致 ⇒ 立刻抛错，不出数（p162 起的新家规） */
const EXPECT=[[I.in,"a5 01"],[I.sta,"99 ce 07"],[I.cpx,"e0 04"],[I.bcs,"b0 0a"],[I.lda,"bd 34 07"],
  [I.bne,"d0 11"],[I.sty,"8c f1 07"],[I.beq,"f0 06"],[I.tya,"98"],[I.and,"29 0f"],[I.sta2,"8d f1 07"],
  [I.lda2,"b9 ce 07"],[I.jmp,"4c f0 07"],[I.rts,"60"]];
for(const [ph,bytes] of EXPECT){ const got=[...prg.subarray(ph,ph+bytes.split(" ").length)].map(hex2).join(" ");
  if(got!==bytes) throw new Error("块体字节漂移 ph$"+ph.toString(16)+" 期望 "+bytes+" 实得 "+got); }

out({t:"meta",band:BAND,producer:"tools/p163_gate.js",producerSha:sha(__filename),
  staticSha:sha(path.join(W,"tools","paramlife_static.js")),tape:TAPE,tapeSha:sha(path.join(W,TAPE)),
  frames:N,resets:RESETS,pokeFrames:pokes.size,window:"$8000+16KB(bank5)",
  block:{log:"$8832..$8851",phys:"ph$14832..ph$14851",
    gateLog:"$0734,X",tableLog:"$07CE,Y",portLog:"$07F1",
    producerStationSemantics:"bus.write 时刻 cpu.pc 已是下一条 ⇒ station＝写指令的下一条(写后PC)；写指令起始＝station 往前一条，由汇总器按 ROM 宽度换算",
    bytecheck:EXPECT.map(([ph,b])=>({ph:"ph$"+ph.toString(16),log:"$"+hex4(LOG(ph)).slice(1),bytes:b}))}});

const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,lastStart=null;
let entries=0,early=0,output=0,nested=0,pendingInterrupted=0,orphans=0;
let predPortBad=0,predByteBad=0,gateNonZeroButOutput=0,gateZeroButEarly=0;
let pathMismatch=0,xGe4Early=0,storedUnknown=0,trampExec=0;
let staInWindow=0,staOutOfWindow=0;   /* 每笔进入必执行一次 ph$14834 STA $07CE,Y；y>$10 ⇒ 落点越出 $07DE，bus 钩看不见 */
const ENTRY={},PATH={},PORT={},XA={},YA={},GATEV={},XPATH={},PRODUCER={},OUTVAL={};
const NESTED=[],INTR=[];
let pending=null;
function ctxOf(ph,start){ if(ph===null) return "run-start";
  return ph>=0?("ph$"+ph.toString(16)):("ram$"+hex4(start)); }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  lastPh=null; lastStart=null; pending=null;
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){    /* A4：$07CE..$07DE 的写手（含块体自己与块外生产者） */
    if(addr>=0x07ce&&addr<=0x07de){ const ph=cpu.physOf(cpu.pc);
      const k=ctxOf(ph,cpu.pc&0xffff); const e=PRODUCER[k]||(PRODUCER[k]={n:0,cells:{},vals:{},ctx:[]});
      e.n++; const ck=hex4(addr); e.cells[ck]=(e.cells[ck]||0)+1;
      const vk=ck+"="+hex2(value&0xff); e.vals[vk]=(e.vals[vk]||0)+1;
      if(e.ctx.length<3) e.ctx.push({f:frame,boots,pc:hex4(cpu.pc&0xffff),
        log:ph>=0?"$"+LOG(ph).toString(16):null}); }
    return ow(addr,value); };
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc), curStart=cpu.pc&0xffff, donePh=lastPh, doneStart=lastStart;
    /* A1 进入现场：ph 在块内、刚执行完的那条在块外 ⇒ ph 这条尚未执行，寄存器＝进入前现场 */
    if(inA(ph,BLK)&&!inA(donePh,BLK)){
      entries++;
      if(pending){ nested++; if(NESTED.length<20) NESTED.push({f:frame,boots,entryLog:"$"+LOG(ph).toString(16),
        prevEntry:f_entry(pending)}); }
      const g=m[0x0734+cpu.x];   /* ★仪器直接读 RAM：X>=4 那支机器根本不读 $0734,X，这个值只作对照 */
      const rec={f:frame,boots,entryLog:"$"+LOG(ph).toString(16),a:cpu.a,x:cpu.x,y:cpu.y,gate:g,
        prev:ctxOf(donePh,doneStart),prevLog:donePh!==null&&donePh>=0?"$"+LOG(donePh).toString(16):null,
        sp:hex2(cpu.sp),stored:null,loaded:null,enterSkip:true};
      const ek=(rec.prevLog||rec.prev); const e=ENTRY[ek]||(ENTRY[ek]={n:0,entryLog:{},ctx:[]});
      e.n++; e.entryLog[rec.entryLog]=(e.entryLog[rec.entryLog]||0)+1;
      if(e.ctx.length<3) e.ctx.push({f:frame,boots,a:hex2(cpu.a),x:hex2(cpu.x),y:hex2(cpu.y),gate:hex2(g)});
      XA[hex2(cpu.x)]=(XA[hex2(cpu.x)]||0)+1; YA[hex2(cpu.y)]=(YA[hex2(cpu.y)]||0)+1;
      /* 块体里 STA $07CE,Y 在任何分支之前 ⇒ 每笔进入恰一次；按 Y 预判写入是否落在钩住的窗口内 */
      if(0x07ce+cpu.y<=0x07de) staInWindow++; else staOutOfWindow++;
      pending=rec;
    }
    /* 块内没有任何调用 ⇒ pending 期间完成了块外指令＝被别的东西切进来（NMI 进出走这里），
     * 记下来；进入那一拍刚完成的是调用方指令，靠 enterSkip 免掉，否则每笔进入都会被算成切进。 */
    if(pending&&!pending.enterSkip&&donePh!==null&&!inA(donePh,BLK)){
      pendingInterrupted++; if(INTR.length<20) INTR.push({f:frame,boots,at:ctxOf(donePh,doneStart),
        entryLog:pending.entryLog,entryFrame:pending.f}); }
    /* 块内两条装载站：当场取值，供 A3 逐笔预测用（不跨遍历读 RAM） */
    if(pending&&donePh===I.in){ pending.loaded=cpu.a; }
    if(pending&&donePh===I.sta){ pending.stored=cpu.a;   /* STA $07CE,Y 写的就是 A */ }
    /* 蹦床执行：第二台仪器，独立于块体归属 */
    if(ph!==null&&ph<0&&curStart===0x7f0) trampExec++;
    /* A2 出口归属 + A3 预测⇄观测逐笔对撞 */
    const close=(kind)=>{ if(!pending){ orphans++; return; }
      const p=pending, want=predPath(p);
      if(kind==="early") early++; else output++;
      PATH[p.entryLog+"/"+kind]=(PATH[p.entryLog+"/"+kind]||0)+1;
      if(want!==kind) pathMismatch++;
      if(p.x<4&&p.gate!==0&&kind==="output") gateNonZeroButOutput++;
      if(p.x<4&&p.gate===0&&kind==="early") gateZeroButEarly++;
      if(p.x>=4&&kind==="early") xGe4Early++;
      GATEV[kind+"/x="+hex2(p.x)+",gate="+hex2(p.gate)]=(GATEV[kind+"/x="+hex2(p.x)+",gate="+hex2(p.gate)]||0)+1;
      if(kind==="output"){ const port=m[0x07f1], val=cpu.a;
        if(port!==predPort(p)) predPortBad++;
        if(val!==p.stored) predByteBad++;
        if(p.stored===null) storedUnknown++;
        PORT["$7f1="+hex2(port)]=(PORT["$7f1="+hex2(port)]||0)+1;
        XPATH["x="+hex2(p.x)]=(XPATH["x="+hex2(p.x)]||0)+1;
        OUTVAL[hex2(val)]=(OUTVAL[hex2(val)]||0)+1; }
      pending=null; };
    if(donePh===I.rts) close("early");
    if(donePh===I.jmp) close("output");
    if(pending) pending.enterSkip=false;
    lastStart=curStart; lastPh=ph;
    if(oe)oe(); };
}
function f_entry(p){ return p.entryLog+"@f"+p.f; }
function predPath(p){ if(p.x>=4) return "output"; return p.gate===0?"output":"early"; }
function predPort(p){ return p.x>=4?(p.y&0x0f):(p.y&0xff); }   /* X<4 支端口＝Y 整字节；X>=4 支＝Y&$0F */
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; out({t:"boot",f:frame,b:boots+1}); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
}
out({t:"tail",band:BAND,frames:N,boots,entries,early,output,
  unresolved:nested,pendingInterrupted,orphans,pendingAtEnd:pending?1:0,
  trampExec,pathMismatch,predPortBad,predByteBad,gateNonZeroButOutput,gateZeroButEarly,xGe4Early,storedUnknown,staInWindow,staOutOfWindow,
  entry:Object.entries(ENTRY).map(([k,e])=>({prev:k,n:e.n,entryLog:e.entryLog,ctx:e.ctx})),
  path:Object.entries(PATH).sort().map(([k,v])=>[k,v]),
  port:Object.entries(PORT).sort().map(([k,v])=>[k,v]),
  xpath:Object.entries(XPATH).sort().map(([k,v])=>[k,v]),
  xa:Object.entries(XA).sort().map(([k,v])=>[k,v]),
  ya:Object.entries(YA).sort().map(([k,v])=>[k,v]),
  gatev:Object.entries(GATEV).sort().map(([k,v])=>[k,v]),
  outval:Object.entries(OUTVAL).sort().map(([k,v])=>[k,v]),
  producer:Object.entries(PRODUCER).map(([k,e])=>({station:k,n:e.n,cells:e.cells,vals:e.vals,ctx:e.ctx})),
  nestedSamples:NESTED,interruptedSamples:INTR});
flush();
const fs2=require("fs"); const sz=fs2.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS band="+BAND+" entries="+entries+" early="+early+" output="+output+
  " unresolved="+nested+" interrupted="+pendingInterrupted+" orphans="+orphans+
  " predBad="+pathMismatch+"/"+predPortBad+"/"+predByteBad+" tramp="+trampExec+" producers="+Object.keys(PRODUCER).length+
  " bytes="+sz);
