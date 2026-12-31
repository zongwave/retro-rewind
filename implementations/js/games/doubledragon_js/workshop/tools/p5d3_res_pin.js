"use strict";
/* P5d3 · RES 引脚级硬复位生命周期取证（issue #2 的 P1-b 缺口正面开工）
 * 背景：p5d2 的 boot()=new Machine ⇒ 等价"进程内冷启动＋require 缓存共享"；真机 RESET 按钮
 *   ＝CPU 的 RES 引脚：实例不换、RAM/MMC3/APU/PPU 状态全部保留、CPU 从 $FFFC 重来、
 *   复位序由**游戏自己的 init 代码**重刷 mapper。本档把这条复位路走满并逐门验收。
 * 三档（同一份仪器字节）：
 *   control    零 instrumentation，只做表/名册审计＋指纹 ⇒ 行为对照组
 *   teardown   installer 装钩一次贯穿全程（跨 RES 事件不重装！RES 不重跑 enableCompiled/
 *              applyIdioms 正是本路的要害）；收尾 uninstall＋复扫
 *   inert      负对照：事件帧写 bus.requestReset()（该 API 在本 board 无人消费＝死 API，
 *              2026-12-31 grep 全仓 0 调用方）⇒ 期望复位**不**发生、指纹与 control 逐字段等
 * 复位消费的确证＝mos6502.js 复位序现场签名：sp==0xFD（清栈后三次压栈）∧pc==$FFFC 向量
 *   ∧i==1。开机复位（构造函数置 resetPending）也算一枚 sig ⇒ sigCount==1+注入数。
 * 门族＝p5d2 wide 同款 20 枚（冻结字节逐门自检）。
 * 用法：node p5d3_res_pin.js --tape t --band b --frames N --res 2000[,…] \
 *          --mode control|teardown|inert --json out.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json",""), MODE=arg("--mode","");
const RES=arg("--res","").split(",").filter(x=>x!=="").map(x=>parseInt(x,10)).sort((a,b)=>a-b);
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
if(["control","teardown","inert"].indexOf(MODE)<0) throw new Error("--mode 不认："+MODE);
for(const f of RES) if(!(f>=0&&f<N)) throw new Error("--res 越界："+f);
if(new Set(RES).size!==RES.length) throw new Error("--res 有重复帧");
const sha256=b=>crypto.createHash("sha256").update(b).digest("hex");
const sha=p=>sha256(fs.readFileSync(p));
const hex2=b=>(b&0xff).toString(16).padStart(2,"0"), hex5=b=>"ph$"+b.toString(16), hex4=b=>b.toString(16).padStart(4,"0");
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const tapeDoc=JSON.parse(fs.readFileSync(path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const TAPEP=path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE);
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };
const flush=()=>{ if(WBUF){fs.writeSync(FD,WBUF);WBUF="";} };
const IDIOM=require(path.join(W,"..","idiom","index.js"));
const GI=require("./gate_installer.js"); const {createInstaller,HOOK:GIHOOK,BASE:GI_BASE}=GI;
const IDIOM_AT={}; for(const mod of IDIOM) for(const rt of (mod.routines||[])) IDIOM_AT[rt.entryPhys]=true;
function chk(ph,bytes){ for(let k=0;k<bytes.length;k++) if(prg[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败 +"+k+"="+prg[ph+k].toString(16)+"≠"+bytes[k].toString(16)); }
const STD=[{n:"g245",ph:0x14245,bytes:[0xbd,0x30,0x07]},{n:"g263",ph:0x14263,bytes:[0xb1,0x00,0xc9]},
  {n:"g26d",ph:0x1426d,bytes:[0x4c,0x17,0x83]},{n:"g317",ph:0x14317,bytes:[0x29,0x3f,0xaa]},
  {n:"g503",ph:0x14503,bytes:[0xa9,0x80,0x9d]},{n:"g110",ph:0x14110,bytes:[0xb1,0x00,0x10]},
  {n:"g116",ph:0x14116,bytes:[0xb1,0x00,0x30]},{n:"gnmi",ph:0x1ec26,bytes:[0x40,0x00,0xb8]}];
for(const g of STD) chk(g.ph,g.bytes);
const GATES=STD.map(g=>({n:g.n,ph:g.ph,kind:"std",idiomEntry:!!IDIOM_AT[g.ph]}));
const EXTRA_IDIOM=[{n:"i1ff2d",ph:0x1ff2d,bytes:[72,138,72]},{n:"i1ea7b",ph:0x1ea7b,bytes:[164,12,177]},
  {n:"i1eb19",ph:0x1eb19,bytes:[36,27,80]},{n:"i1077b",ph:0x1077b,bytes:[177,47,48]},
  {n:"i145a6",ph:0x145a6,bytes:[189,40,7]},{n:"ib394",ph:0xb394,bytes:[164,27,185]}];
const EXTRA_NATIVE=[{n:"n1ee25",ph:0x1ee25,bytes:[240,252,96]},{n:"n1fb41",ph:0x1fb41,bytes:[5,225,41]},
  {n:"n1eddb",ph:0x1eddb,bytes:[201,2,144]},{n:"n1fe72",ph:0x1fe72,bytes:[202,208,252]},
  {n:"n148e8",ph:0x148e8,bytes:[70,2,144]},{n:"n1d842",ph:0x1d842,bytes:[157,0,2]}];
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let bus=null,cpu=null,machine=null,frame=0,seg=-1,sigIdx=-1,einj=0;
let CNT={},NEST={},RAW={},ORIG={},ACT={}; const TOT={};
function resetCounters(){ CNT={}; NEST={}; RAW={}; ORIG={}; ACT={};
  for(const g of GATES){ CNT[g.n]=0; NEST[g.n]=0; RAW[g.n]={}; ORIG[g.n]={}; ACT[g.n]=0; TOT[g.n]=(TOT[g.n]||0); } }
function mkBody(g){ return function body(c,orig){ CNT[g.n]++; TOT[g.n]++; ACT[g.n]++; const d=ACT[g.n];
  RAW[g.n][d]=(RAW[g.n][d]||0)+1; if(d>1) NEST[g.n]++;
  const kind=(orig&&orig[GIHOOK])?"hooked":"pristine"; ORIG[g.n][kind]=(ORIG[g.n][kind]||0)+1;
  try{ return orig(c); } finally{ ACT[g.n]--; } }; }
const installer=createInstaller({gates:GATES,idiom:IDIOM,tag:"p5d3-"+MODE,makeHook:mkBody});
for(const g of EXTRA_IDIOM){ chk(g.ph,g.bytes);
  if(!IDIOM_AT[g.ph]) throw new Error("扩门自称 idiom 入口但名册里没有："+hex5(g.ph)); }
for(const g of EXTRA_NATIVE){ chk(g.ph,g.bytes);
  if(IDIOM_AT[g.ph]) throw new Error("扩门自称非 idiom 但名册里有："+hex5(g.ph)); }
machine=new Machine(require("./rom_image.js").readRom([]));
machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),idiom:IDIOM,erase:true});
bus=machine.bus; cpu=machine.cpu;
for(const g of EXTRA_IDIOM) GATES.push({n:g.n,ph:g.ph,kind:"idiom-extra",idiomEntry:true});
for(const g of EXTRA_NATIVE) GATES.push({n:g.n,ph:g.ph,kind:"native-extra",idiomEntry:false});
const M0=cpu.compiled, MEM0=bus.mem, PPU0=machine.ppu;
/* 复位消费取证：包 cpu.step，抓"进 step 前 resetPending 为真"的那一步的现场签名。
 * 包装是纯旁路（不改语义）；compile_diff 对 step 的包装是同族先例。 */
const SIGS=[];
{ const real=cpu.step;
  cpu.step=function(){ const w=this.resetPending; const r=real.apply(this,arguments);
    if(w){ sigIdx++; SIGS.push({s:sigIdx,f:frame,cyc:bus.cycles});
      resetCounters(); seg=sigIdx;
      out({t:"sig",s:sigIdx,f:frame,cyc:bus.cycles,pc:hex5(this.pc&0xffff),sp:hex2(this.sp),i:this.i,
        vec:hex5((bus.mem[0xfffc]|(bus.mem[0xfffd]<<8))&0xffff),
        kind:sigIdx===0?"power-on":"res"}); }
    return r; }; }
resetCounters();
{ const row={t:"runstart",mode:MODE,band:BAND,f:0,table:installer.auditTable(M0),idiom:installer.auditIdiom()};
  if(MODE==="teardown"){ const ins=installer.install(machine); row.install={rows:ins.rows,table:ins.table}; }
  out(row); }
function fingerprint(){
  const vb=machine.video(), vbBuf=Buffer.from(vb.buffer,vb.byteOffset,vb.byteLength);
  const h=crypto.createHash("sha256"); h.update(Buffer.from(bus.mem.buffer,0,0x800)); h.update(vbBuf);
  return {ramFbSha:h.digest("hex"),frameBufSha:sha256(vbBuf),cyc:bus.cycles,pc:hex5(cpu.pc&0xffff),
    sp:hex2(cpu.sp),a:hex2(cpu.a),x:hex2(cpu.x),y:hex2(cpu.y),st:hex2(cpu.status),
    v:hex4(machine.ppu.v),line:machine.ppu.line,dot:machine.ppu.dot,odd:machine.ppu.oddFrame};
}
function segEnd(){
  const row={t:"segend",s:seg,f:frame,
    sameTable:cpu.compiled===M0,sameMem:bus.mem===MEM0,samePpu:machine.ppu===PPU0,
    counters:Object.fromEntries(GATES.map(g=>[g.n,{arrivals:CNT[g.n],nested:NEST[g.n],
      rawDepth:RAW[g.n],origKind:ORIG[g.n]}])),
    prg:bus.mmc3.prg.join(","),prgSel:bus.mmc3.prgSel,
    table:installer.auditTable(cpu.compiled),idiom:installer.auditIdiom()};
  if(MODE!=="control") row.verifyInstalled=installer.verifyInstalled(machine);
  row.fp=fingerprint();
  out(row);
}
let ri=0;
for(frame=0;frame<N;frame++){
  if(RES[ri]===frame){ const ev=ri++; segEnd();
    out({t:"resinj",e:ev,f:frame,cyc:bus.cycles,api:MODE==="inert"?"bus.requestReset":"cpu.resetPending"});
    if(MODE==="inert") bus.requestReset(); else cpu.resetPending=true; }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) bus.mem[a]=v;
  machine.frame();
}
segEnd();
{ const row={t:"end",mode:MODE,sigCount:SIGS.length};
  if(MODE!=="control"){ row.verifyInstalled=installer.verifyInstalled(machine);
    row.tableAfterRun=installer.auditTable(cpu.compiled); row.idiomAfterRun=installer.auditIdiom(); }
  if(MODE==="teardown"){ row.uninstall=installer.uninstall(machine);
    row.tableAfterUninstall=installer.auditTable(cpu.compiled); row.idiomAfterUninstall=installer.auditIdiom(); }
  out(row); }
flush();
out({t:"tail",mode:MODE,band:BAND,gates:"wide",tape:TAPE,tapeSha:sha(TAPEP),frames:N,
  resEvents:RES,sigCount:SIGS.length,segments:seg+1,
  gateNames:GATES.map(g=>({n:g.n,ph:hex5(g.ph),kind:g.kind,idiomEntry:g.idiomEntry})),
  totalArrivals:Object.fromEntries(GATES.map(g=>[g.n,TOT[g.n]||0])),
  producer:"tools/p5d3_res_pin.js",producerSha:sha(__filename),
  installerSha:sha(path.join(W,"tools/gate_installer.js")),
  staticSha:sha(path.join(W,"tools/paramlife_static.js"))});
flush(); fs.closeSync(FD);
console.log("PASS mode="+MODE+" band="+BAND+" segs="+(seg+1)+" sigs="+SIGS.length+" gates="+GATES.length);
