"use strict";
/* P5b126b 定点探针：$8332「细判退休未经挂钩」（fine_bypass）那一笔的机理。零规则：只读数。
 * 背景：p126 六带里 fine8 比 fine_hook 恰多 1 笔（advL4/fuzz_long），前驱恒 ph$1031d。
 * 本件把窗口缩到那一帧附近，逐拍记 (pc, phys, X, cmpEdges, 挂钩累计数)，
 * 并在细判退休时刻记 (挂钩计数增量, cpu.compiled[$10332] 是否还是我的壳)。
 * 判据（先写死，跑前不许改）：
 *   A 真旁路：退休笔数 > 挂钩笔数，且退休前挂钩计数没动 ⇒ 细判这条指令确实没经 c.compiled[$10332] 被派发。
 *   B 量具重复计数：两笔退休之间挂钩只 +1（或挂钩 +1 而退休 +2）⇒ 是我的退休检测重影，不是机器行为。
 * 用法: node tools/p126b_bypass_trace.js --tape=... --from= --frames= [--logfrom=] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const HEAD=0x8318,FINE=0x8332,HEAD8=0x10318,FINE8=0x10332;
const FINE_IN=new Set([0x1031d,0x10324,0x1032a,0x10330]);
let ram=null,cpu=null,m=null,CUR=0,boots=0;
const LOGFROM=parseInt(arg("logfrom","0"),10);
const LOG=[],CAP=4000;
const log=o=>{ if(CUR>=LOGFROM&&LOG.length<CAP) LOG.push(o); };
let NHEADHOOK=0,NFINEHOOK=0,NEDGE=0;
let INTSEQ=0,INTPC=null,intSeqAtPrev=0;
const TOT={};const T=k=>TOT[k]=(TOT[k]||0)+1;
let lastPc=null,lastPh=-1,lastEdge=0,lastX=0,lastF=-1;
let HOOKSEEN_FINE=false,HOOKSEEN_HEAD=false;
let W_FINE=null,W_HEAD=null;
const MYWRAP=new WeakSet(),CLEANF=new Map();
function wrap(ph,key,cb){ let orig=cpu.compiled[ph];
  if(MYWRAP.has(orig)){ orig=CLEANF.get(ph); }
  if(!orig) throw new Error("未挂钩："+h5(ph));
  const w=(c)=>{ T(key); cb(c); return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  cpu.compiled[ph]=w; return w; }
function decOf(ph){ if(ph<0) return null; return SS.dec(ph)||null; }
function installEdge(){ const prev=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc, ph=cpu.physOf(p), x=cpu.x&0xff;
    NEDGE++;
    if(lastPc!==null){
      const rpc=lastPc,rph=lastPh;
      if(rpc===HEAD&&rph!==HEAD8) T("head_other");
      if(rpc===HEAD&&rph===HEAD8){ T("head8");
        const d=NHEADHOOK-lastHookAt; lastHookAt=NHEADHOOK;
        if(HOOKSEEN_HEAD){T("head8_hooked");HOOKSEEN_HEAD=false;} else {T("head8_no_hook");
          log({e:"head8_nohook",f:CUR,pc:h4(rpc),ph:h5(rph),dHook:d,intact:cpu.compiled[HEAD8]===W_HEAD});} }
      if(rpc===FINE&&rph===FINE8){ T("fine8");
        const dFine=NFINEHOOK-lastHookAtFine; lastHookAtFine=NFINEHOOK;
        log({e:"fine8",f:CUR,boot:boots,prev:{pc:h4(prevPc),ph:prevPh<0?"ram":h5(prevPh),f:prevF},
          dHook:dFine,intact:cpu.compiled[FINE8]===W_FINE,
          dInt:INTSEQ-intSeqAtPrev,intSaved:INTPC?h4(INTPC.pc)+"@f"+INTPC.f:null,
          cls:(HOOKSEEN_FINE?"via":(FINE_IN.has(prevPh)?"bypass_leg":"bypass_other")),
          edges:NEDGE-lastEdgeAt,head8:TOT.head8||0,fine_hook:NFINEHOOK,cmpEdges:cpu.cmpEdges,
          x:h2(x),dHeadHook:NHEADHOOK-lastHeadAtFine}); lastHeadAtFine=NHEADHOOK;
        HOOKSEEN_FINE=false; }
      if(rpc===FINE&&rph!==FINE8) T("fine_other");
      if(CUR>=LOGFROM&&rpc>=0x8300&&rpc<=0x8340)
        log({e:"ins",f:CUR,pc:h4(rpc),ph:rph<0?"ram":h5(rph),x:h2(lastX),nxt:h4(p),
          nh:NHEADHOOK,fh:NFINEHOOK,ce:cpu.cmpEdges});
    }
    intSeqAtPrev=INTSEQ;
    prevPc=p; prevPh=ph; prevF=CUR; lastPc=p; lastPh=ph; lastX=x; lastEdge=NEDGE;
    if(prev) prev(); }; }
let prevPc=null,prevPh=-1,prevF=-1,lastHookAt=0,lastHookAtFine=0,lastEdgeAt=0,lastHeadLog=0,lastFineLog=0,lastHeadAtFine=0;
function installIntSeq(){ const orig=cpu.interruptSequence; if(orig.__p126b) return;
  const w=function(v,isBrk){ INTSEQ++; INTPC={pc:this.pc,f:CUR}; log({e:"intseq",f:CUR,saved:h4(this.pc),vec:h4(v),brk:!!isBrk});
    return orig.call(this,v,isBrk); };
  w.__p126b=1; cpu.interruptSequence=w; }
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++;
  lastPc=null; lastPh=-1; HOOKSEEN_FINE=false; HOOKSEEN_HEAD=false;
  W_HEAD=wrap(HEAD8,"head_hook",()=>{NHEADHOOK++;HOOKSEEN_HEAD=true;});
  W_FINE=wrap(FINE8,"fine_hook",()=>{NFINEHOOK++;HOOKSEEN_FINE=true;log({e:"hook_fine",f:CUR});});
  installIntSeq(); installEdge(); }
const TAPEP=(t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)]) if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t);})(arg("tape","tapes/tape_fuzz_long.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const FROM=parseInt(arg("from","0"),10),FRAMES=parseInt(arg("frames","1410"),10);
boot();
for(let f=0;f<FROM+FRAMES;f++){ if(RESETS.has(f)){ boot(); T("boots"); }
  CUR=f; m.setButtons(1,(f>=FROM&&arg("mode","passthrough")==="idle")?0:(FR[f]|0)); m.frame();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) ram[a]=v; }
const OUT={schema:"dd2-p126b-bypass-trace/v1",tape:path.relative(WS,TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from:FROM,frames:FRAMES,logfrom:LOGFROM,boots,
  totals:{head8:TOT.head8||0,head8_hooked:TOT.head8_hooked||0,head8_no_hook:TOT.head8_no_hook||0,
    head_other:TOT.head_other||0,fine8:TOT.fine8||0,fine_other:TOT.fine_other||0,
    fine_hook:NFINEHOOK,head_hook:NHEADHOOK,edges:NEDGE,intSeq:INTSEQ},
  verdict:{fine8_minus_hook:(TOT.fine8||0)-NFINEHOOK,
    A_real_bypass_if:"dHook=0 且 intact=true 的 fine8 笔存在",
    B_double_count_if:"某笔 fine8 的 dHook>=2 或相邻两笔共享同一次 hook"},
  fine8_events:LOG.filter(l=>l.e==="fine8"),log:LOG};
const txt=JSON.stringify(OUT,null,1);
if(arg("out")) fs.writeFileSync(arg("out"),txt);
console.log(JSON.stringify({tape:OUT.tape,totals:OUT.totals,
  fine8_events:OUT.fine8_events},null,1));
