"use strict";
/* P5c15 add20 · 自然回放里每笔 io 读到底由谁给值（io_source_census；通道一字未动）
 * ────────────────────────────────────────────────────────────────────────────────
 * add19 在合成现场里证明：参照实现的 io 读回值不是 prev 一条规则，而是「总线锁存／设备应答／
 * openBus 锁存」三选一再加手柄口按位混合。留下的问题不是"还有没有第四条来源"，而是
 * **自然回放里这些来源各占多少，以及实现②要跨过 io 栅栏到底得长出哪些机器状态**。
 * 本件就把长带回放里 io 带 [$2000,$4017] 的每一笔读拿出来，逐笔做两件事：
 *   ① 按参照实现的分支给它定来源（分组是源码事实，由结构守卫钉住，不是猜的）；
 *   ② 用**读之前**的机器状态快照，独立复算一次读回值——复算对了就说明"模型知道这些状态就够"，
 *      复算不中就把还差的位记下来（不复算=不算数，只印"设备应答"三个字是搪塞）。
 * 记账口径（与 G19／add14／add18 一致）：写事务在 write() 之后记；prev 取总线上留下的值。
 * ★边界（不许说过头）：本件量的是参照实现 boards/dd2/memory.js＋video.js 的 io 读回路，
 *   不是真机硬件；通道的可验证范围本来就止于参照机。本件不判定、不进闸门表、不碰通道、
 *   不写 tapes/、不命名 R-*。
 * 用法：node tools/io_source_census.js [--tape a,b] [--frames 12000] \
 *       > evidence/p5c15_add20_census.txt   （计时与 rss 走 stderr，stdout 逐字节可复现）*/
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const TAPES=arg("--tape",path.join(W,"tapes/tape_bot10.json")+","+path.join(W,"tapes/tape_advL4.json"))
  .split(",").map((x)=>x.trim()).filter((x)=>x);
const N=parseInt(arg("--frames","12000"),10);
const hex=(v,n)=>((("0".repeat(n||2))+((v>>>0).toString(16))).slice(-(n||2)));
const $2=(v)=>"$"+hex(v,2), $4=(v)=>"$"+hex(v,4);
const ck0=(c,m)=>{if(!c)throw new Error("自检不过："+m);};
ck0(hex(0x4000,4)==="4000"&&hex(0x5a,2)==="5a","hex() 位宽自检");

/* ── 结构守卫：模型公式抄自源码，源码一改模型就成了旧实现的成绩单，所以先锁文本 ───── */
const MEM=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
const VID=fs.readFileSync(path.join(W,"boards/dd2/video.js"),"utf8");
const GUARDS=[
  ["memory.js：APU 写只读口读回＝总线锁存",MEM,/default:\s*return this\.dataBus;/],
  ["memory.js：PPU 写只读口读回＝openBus 锁存",MEM,/case 0x0: case 0x1: case 0x3: case 0x5: case 0x6:/],
  ["memory.js：$4015 的应答不上外部总线",MEM,/else if\(addr===0x4015\)\{/],
  ["memory.js：手柄口＝设备低 5 位 | 总线高 3 位",MEM,/case 0x4016: return \(this\._joyRead\(1\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["memory.js：$4017 同形（读的是 2 号手柄）",MEM,/case 0x4017: return \(this\._joyRead\(2\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["video.js：状态口＝vblank|s0Hit|overflow|openBus 低 5 位",VID,/let v=\(this\.vblankFlag<<7\)\|\(this\.s0Hit<<6\)\|\(this\.overflow<<5\)\|\(this\.openBus&0x1f\);/],
  ["video.js：读状态口把 vblank 清零",VID,/this\.vblankFlag=0;this\._updateNmi\(\);this\.w=true;/],
  ["video.js：读状态口把 openBus 改写成刚返回的值",VID,/this\.openBus=v;this\.openBusFrames=36;/],
  ["memory.js：手柄按住时只出 state[0]",MEM,/if\(this\.joypadOutputBit0\) return c\.state\[0\];/],
  ["memory.js：松开后按移位计数出位，第 8 位以后浮高",MEM,/let ret=strobe<8\?c\.state\[strobe\]:1;/],
  ["memory.js：读前先同步 OUT0 引脚（strobe 在 1→0 边沿清零）",MEM,/_syncJoypadOutput\(\)\{[\s\S]{0,160}?this\.joy1StrobeState=0; this\.joy2StrobeState=0;/],
  ["video.js：渲染行判据＝renderingOn&&(line<240||line===261)",VID,/_isRenderingLine\(\)\{return this\.renderingOn&&\(this\.line<240\|\|this\.line===261\);\}/],
  ["video.js：$2004 的三段 quirk（dot 1-64 浮高／257-320 读次级 OAM）",VID,/if\(d>=1&&d<=64\)return 0xff;\s*\n\s*if\(d>=257&&d<=320\)return this\.secondaryOAM\[this\.secIdx&0x1f\];/],
  ["memory.js：$2004 走 ppu.readOamData（不是 OAM 直读）",MEM,/case 0x4: return ppu\.readOamData\(\);/]];
/* ── 模型：每个都是「读前状态快照 → 预测字节」的纯函数（快照里没有的一概不许用）──── */
const MODELS={
  latch:(s)=>s.dbPre,
  openbus:(s)=>s.obPre,
  status:(s)=>(((s.vblank&1)<<7)|((s.s0Hit&1)<<6)|((s.overflow&1)<<5)|(s.obPre&0x1f))&0xff,
  pad:(s)=>{const g=s.who===1?s.j1:s.j2;let pin=g.pin,strobe=g.strobe;
    const newBit=g.lastWrite&1;
    if(newBit!==pin){if(pin===1&&newBit===0)strobe=0;pin=newBit;}
    const bit=pin?g.state[0]:(strobe<8?g.state[strobe]:1);
    return ((bit&0x1f)|(s.dbPre&0xe0))&0xff;},
  oam:(s)=>{const rendering=s.rendering&&(s.line<240||s.line===261);
    if(!rendering) return s.spriteAtOam;
    const d=s.dot;
    if(d>=1&&d<=64) return 0xff;
    if(d>=257&&d<=320) return s.secAtIdx;
    if(d===0||d>320) return s.sec0;
    return s.spriteAtOam;},
  none:()=>-1};
const MODEL_NAME={latch:"总线锁存 dbPre",openbus:"PPU openBus 锁存",status:"vblank|s0Hit|overflow＋openBus 低 5 位（读前快照复算）",
  pad:"总线高 3 位＋手柄移位寄存器复算",oam:"OAM 读路三段 quirk（渲染期由 dot 决定读回什么）",none:"不预测（需要 PPU 读缓冲／VRAM／APU 通道状态）"};
/* 模型口径自检：合成快照，每模型只许命中它声称的那个来源。add17/add18 两次栽在退化表达式上
 * （查表取到 undefined 就恒不命中，反过来造出假否证），所以这里逐条构造**只有一个模型对**的样本。*/
function modelSelfCheck(){
  const j=(o)=>Object.assign({pin:0,strobe:0,lastWrite:0,state:[0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40]},o);
  /* 这条基础快照故意让四个模型各给出**互不相同**的值（latch $5a／openbus $37／status $17／pad $40），
   * 于是它一条就能同时钉住四条口径：谁取错了来源就立刻错。*/
  const base={dbPre:0x5a,obPre:0x37,vblank:0,s0Hit:0,overflow:0,who:1,j1:j({}),j2:j({}),
    rendering:0,line:100,dot:40,secAtIdx:0x11,sec0:0x12,spriteAtOam:0x13,rdBuf:0x14};
  const bad=[];
  const one=(name,s,model,want)=>{
    const got=MODELS[model](s);
    if(got!==want) bad.push(name+"：模型 "+model+" 应得 "+$2(want)+"，实得 "+(got<0?"-1（取不到值）":$2(got)));
    for(const k of Object.keys(MODELS)){
      if(k===model||k==="none") continue;
      if(MODELS[k](s)===want) bad.push(name+"：模型 "+k+" 也等于 "+$2(want)
        +"＝这条样本没有区分力，不能用来钉 "+model);}
    if(MODELS.none(s)!==-1) bad.push(name+"：none 声称不预测，却不返回 -1");};
  one("快照·四模型分叉",base,"latch",0x5a);
  one("快照·四模型分叉",base,"openbus",0x37);
  one("快照·四模型分叉",base,"status",0x17);
  one("快照·四模型分叉",base,"pad",0x40);
  const s2=Object.assign({},base,{vblank:1,s0Hit:0,overflow:1,obPre:0x1b});
  one("状态口·vblank 与 overflow 置位",s2,"status",((1<<7)|(1<<5)|(0x1b&0x1f))&0xff);
  const s3=Object.assign({},base,{j1:j({state:[0x41,0x40,0x40,0x40,0x40,0x40,0x40,0x40]})});
  one("手柄口·A 键按下",s3,"pad",((0x41&0x1f)|(0x5a&0xe0))&0xff);
  const s4=Object.assign({},base,{j1:j({pin:1})});
  one("手柄口·OUT0 还拉着（只出 state[0]）",s4,"pad",((0x40&0x1f)|(0x5a&0xe0))&0xff);
  const s5=Object.assign({},base,{j1:j({strobe:9})});
  one("手柄口·第 9 位浮高",s5,"pad",((1&0x1f)|(0x5a&0xe0))&0xff);
  const s6=Object.assign({},base,{j1:j({pin:1,lastWrite:0})});
  one("手柄口·1→0 边沿当场 strobe 清零",s6,"pad",((0x40&0x1f)|(0x5a&0xe0))&0xff);
  const s7=Object.assign({},base,{who:2,dbPre:0x1c,j1:j({strobe:3}),
    j2:j({strobe:2,state:[0x40,0x41,0x41,0x40,0x40,0x40,0x40,0x40]})});
  one("手柄口·读的是 2 号手柄且已移出两位",s7,"pad",((0x41&0x1f)|(0x1c&0xe0))&0xff);
  const s8=Object.assign({},base,{rendering:1,line:100,dot:40});
  one("OAM 口·渲染期 dot 1-64 浮高",s8,"oam",0xff);
  const s9=Object.assign({},base,{rendering:1,line:100,dot:300,secAtIdx:0x71});
  one("OAM 口·渲染期 dot 257-320 读次级 OAM",s9,"oam",0x71);
  const s10=Object.assign({},base,{rendering:0,spriteAtOam:0x29});
  one("OAM 口·非渲染期读 OAM 本体",s10,"oam",0x29);
  return bad;}

/* ── 分类：这笔 io 读在参照实现里走哪条分支（分组是源码事实，由上面的守卫钉住）───── */
function classify(addr){
  if(addr>=0x4016) return {group:"PAD",model:"pad",
    why:"设备低 5 位｜总线高 3 位（memory.js case 0x4016/0x4017）"};
  if(addr===0x4015) return {group:"APUSTAT",model:"none",
    why:"应答是 2A03 内部信号，不上外部总线（read 里 addr===0x4015 那一支）"};
  if(addr<0x4000){
    const q=addr&7;
    if(q===0x2) return {group:"PPUSTATUS",model:"status",
      why:"vblank|s0Hit|overflow｜openBus 低 5 位（video.js readStatus）"};
    if(q===0x4) return {group:"OAMDATA",model:"oam",
      why:"渲染期内由 dot 决定读回什么（video.js readOamData 三段）"};
    if(q===0x7) return {group:"PPUDATA",model:"none",
      why:"读缓冲＋图块/名字表读路（本件只记它占多少，不复算）"};
    return {group:"PPUWO",model:"openbus",
      why:"写只读口＝ppu.openBus 锁存（memory.js case 0/1/3/5/6）"};
  }
  return {group:"FLOAT",model:"latch",why:"APU 写只读口 default return this.dataBus"};
}
const GROUP_ORDER=["PPUWO","PPUSTATUS","OAMDATA","PPUDATA","APUSTAT","PAD","FLOAT"];
const GROUP_CN={PPUWO:"PPU 写只读口",PPUSTATUS:"PPU 状态口 $2002",OAMDATA:"PPU OAM 口 $2004",
  PPUDATA:"PPU 数据口 $2007",APUSTAT:"APU 状态口 $4015",PAD:"手柄口 $4016/$4017",FLOAT:"APU 写只读口 $4000-$4014"};

/* ── 读前快照：只取这一刻机器里真的存着的那些位；模型公式一律不许碰快照之外的状态。
 *    每笔 io 读取两份：raw＝刚进 bus.read 时；sync＝PPU catchUp／DMA 抖完、答案算出之前
 *    （挂在 _regLoad 入口，取窗口里最后一次＝答案那一次；DMA 的取数在答案之前）。
 *    两份之差就是「要不要先跑 PPU 时序同步才知道」那一层状态——正是本件要量的东西。*/
function snap(bus,addr){
  const p=bus.ppu;
  const joy=(c,strobe)=>{const a=c?c.state:[0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40];
    return {pin:bus.joypadOutputBit0&1,lastWrite:bus.joypadLastWrite&1,strobe:strobe,
      state:[a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7]]};};
  return {dbPre:bus.dataBus&0xff,obPre:p.openBus&0xff,rdBuf:p.readBuffer&0xff,
    vblank:p.vblankFlag&1,s0Hit:p.s0Hit&1,overflow:p.overflow&1,
    rendering:p.renderingOn?1:0,line:p.line,dot:p.dot,
    secAtIdx:p.secondaryOAM[p.secIdx&0x1f]&0xff,sec0:p.secondaryOAM[0]&0xff,
    spriteAtOam:p.spriteMem[p.oamAddr]&0xff,
    who:(addr&1)?2:1,pin:bus.joypadOutputBit0&1,lastWrite:bus.joypadLastWrite&1,
    j1:joy(bus.controllers[1],bus.joy1StrobeState),j2:joy(bus.controllers[2],bus.joy2StrobeState)};
}
/* 两份快照差在哪：逐字段比，差出来的字段名直接进报告（它比"要长出什么状态"这句话更硬）。*/
const SNAP_LABELS=["dataBus","ppu.openBus","ppu.readBuffer","ppu.vblankFlag","ppu.s0Hit","ppu.overflow",
  "ppu.renderingOn","ppu.line","ppu.dot","ppu.secondaryOAM[secIdx]","ppu.secondaryOAM[0]","ppu.spriteMem[oamAddr]",
  "OUT0 引脚","joypadLastWrite&1","joy1StrobeState","joy2StrobeState",
  "1 号手柄 state[0..7]","2 号手柄 state[0..7]"];
const flat=(s)=>[s.dbPre,s.obPre,s.rdBuf,s.vblank,s.s0Hit,s.overflow,s.rendering,s.line,s.dot,
  s.secAtIdx,s.sec0,s.spriteAtOam,s.pin,s.lastWrite,s.j1.strobe,s.j2.strobe].concat(s.j1.state,s.j2.state);
const AUX=["latch","openbus","rdBuf"];
const AUXP={latch:(s)=>s.dbPre,openbus:(s)=>s.obPre,rdBuf:(s)=>s.rdBuf};
const AUX_CN={latch:"总线锁存",openbus:"openBus 锁存",rdBuf:"PPU 读缓冲"};
function auxSelfCheck(){
  const base={dbPre:0x5a,obPre:0x37,rdBuf:0x14};
  const bad=[];
  for(const k of AUX){ const want=AUXP[k](base);
    if(!(typeof want==="number"&&want>=0&&want<=255)) bad.push("辅助来源 "+k+" 在合成快照上取不到字节");
    for(const m of AUX) if(m!==k&&AUXP[m](base)===want)
      bad.push("辅助来源 "+k+" 与 "+m+" 在合成快照上同值＝这条样本分不开它们，不能用来记区分力");}
  return bad;}
/* 每个来源要机器真的长出哪些状态（报告最后一节由它现拼，不是手抄的清单）*/
const FIELD_DEPS={
  latch:["bus.dataBus（上一条事务留在外部总线上的字节）"],
  openbus:["ppu.openBus（含 openBusFrames 满 36 帧到期清零那条规则）"],
  status:["ppu.vblankFlag","ppu.s0Hit","ppu.overflow","ppu.openBus 低 5 位"],
  pad:["OUT0 引脚 joypadOutputBit0","joypadLastWrite&1","joy1StrobeState／joy2StrobeState",
    "controllers[n].state[0..7]（八位按键状态）","bus.dataBus 高 3 位"],
  oam:["ppu.renderingOn","ppu.line","ppu.dot","ppu.secIdx 与 secondaryOAM[secIdx&0x1f]／[0]",
    "ppu.spriteMem[oamAddr]"],
  none:["（本件不复算：见该组来源列）"]};
/* ── 记账 ─────────────────────────────────────────────────────────── */
const newAgg=()=>({n:0,mRaw:0,mSync:0,degRaw:0,degSync:0,syncMiss:0,rawMissSyncHit:0,
  latchRaw:0,latchSync:0,obSync:0,rdBufSync:0,snapN:0,zero:0,pull:0,oracle:0,
  xorN:0,xorBits:new Array(8).fill(0),samples:[],
  dbDrove:0,dbSame:0,obChanged:0,vblankPre1:0,vblankCleared:0,obRewritten:0,
  padHeld:0,padNotHeld:0,padWho1:0,padWho2:0,padStrobe:new Array(10).fill(0),
  statusVB1:0,statusVB0:0,statusS0:0,statusOvf:0,oamDot:new Array(5).fill(0)});
const OAM_BUCKET=["非渲染期：读 spriteMem[oamAddr]","渲染期 dot 1-64：浮高 $ff",
  "渲染期 dot 257-320：读次级 OAM[secIdx]","渲染期 dot 0 或 >320：读次级 OAM[0]",
  "渲染期 dot 65-256：源码三段都不中，落回 spriteMem[oamAddr]"];
const oamBucket=(s)=>{ if(!(s.rendering&&(s.line<240||s.line===261)))return 0;
  const d=s.dot; if(d>=1&&d<=64)return 1; if(d>=257&&d<=320)return 2; if(d===0||d>320)return 3; return 4;};
/* 退化防线（add17/add18 各栽过一次）：模型只要取不到一个 0..255 的字节就算坏，
 * 计数单列，下面用断言钉成 0——不许出现"恒不命中却被印成否证"。*/
function predict(model,s){
  const v=MODELS[model](s);
  if(typeof v!=="number"||!Number.isInteger(v)||v<0||v>255) return -2;
  return v;}
const pv=(v)=>v===null?"—（该组不复算）":(v===-2?"取不到字节（退化）":$2(v));
function bump(e,cls,raw,syn,actual,post,f,pc,addr){
  const model=cls.model;
  const pr=model==="none"?null:predict(model,raw);
  const ps=model==="none"?null:predict(model,syn);
  e.n++;
  if(model!=="none"){
    if(pr===-2)e.degRaw++; else if(pr===actual)e.mRaw++;
    if(ps===-2)e.degSync++; else if(ps===actual)e.mSync++;
    if(ps!==-2&&ps!==actual){ e.syncMiss++; e.xorN++;
      const x=(ps^actual)&0xff; for(let b=0;b<8;b++) if((x>>b)&1) e.xorBits[b]++; }
    if(pr!==actual&&ps===actual) e.rawMissSyncHit++;
  }
  if(AUXP.latch(raw)===actual)e.latchRaw++;
  if(AUXP.latch(syn)===actual)e.latchSync++;
  if(AUXP.openbus(syn)===actual)e.obSync++;
  if(AUXP.rdBuf(syn)===actual)e.rdBufSync++;
  if(actual===0x00)e.zero++;
  if(actual===0xff)e.pull++;
  e.oracle++;
  if(post.db!==raw.dbPre)e.dbDrove++; else e.dbSame++;
  if(post.ob!==raw.obPre)e.obChanged++;
  if(cls.group==="PPUSTATUS"){
    if(syn.vblank){e.statusVB1++; e.vblankPre1++; if(post.vblank===0)e.vblankCleared++;}
    else e.statusVB0++;
    if(syn.s0Hit)e.statusS0++;
    if(syn.overflow)e.statusOvf++;
    if(post.ob===actual)e.obRewritten++;
  }
  if(cls.group==="PAD"){
    const g=syn.who===1?syn.j1:syn.j2;
    if(syn.pin===1){e.padHeld++;} else {e.padNotHeld++; e.padStrobe[Math.min(g.strobe,9)]++;}
    if(syn.who===1)e.padWho1++; else e.padWho2++;
  }
  if(cls.group==="OAMDATA") e.oamDot[oamBucket(syn)]++;
  if(e.samples.length<3) e.samples.push("      f="+f+" pc="+$4(pc)+" 读 "+$4(addr)+" 实读 "+$2(actual)
    +"  raw "+pv(pr)+"  sync "+pv(ps)+"  总线锁存 "+$2(AUXP.latch(syn))
    +"  openBus "+$2(AUXP.openbus(syn))+"  读缓冲 "+$2(AUXP.rdBuf(syn)));
}
/* ── 回放大账：骨架同 add18（边跑边聚合，常驻不随 io 读次数增长）───────────── */
function census(tapePath){
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
  const tape=doc.frames||[];
  const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
  if(N>tape.length) throw new Error("--frames "+N+" 超过带长 "+tape.length+"（别拿空帧充数）");
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, mem=bus.mem;
  const CNT={read:0,io:0,nested:0,regLoad:0,regLoadEmpty:0,frames:0};
  const ALL=newAgg();
  const grp=new Map(GROUP_ORDER.map((g)=>[g,newAgg()]));
  const byAddr=new Map();
  const snapDiff=new Map();
  let pokeApplied=0,pokeInBand=0,pokeOutOfRange=0;
  const frameSig=new Array(N); let FRAME=-1, fCnt=0, fHash=0;
  let CAP=null, DEPTH=0;
  const oR=bus.read, oRL=bus._regLoad;
  bus._regLoad=function(a){ CNT.regLoad++;
    if(CAP){ CAP.syn=snap(this,a); CAP.n++; }
    return oRL.call(this,a); };
  bus.read=function(a,cv){
    if(a<0x2000||a>0x4017){ const v=oR.call(this,a,cv); CNT.read++; return v; }
    if(DEPTH>0){ CNT.nested++; const v=oR.call(this,a,cv); CNT.read++; return v; }
    DEPTH=1;
    const raw=snap(bus,a), pc=m.cpu.pc;
    CAP={raw:raw,syn:raw,n:0};
    let v; try{ v=oR.call(this,a,cv); } finally{ DEPTH=0; }
    CNT.read++; CNT.io++;
    const post={db:bus.dataBus&0xff,ob:bus.ppu.openBus&0xff,vblank:bus.ppu.vblankFlag&1};
    const cap=CAP; CAP=null;
    if(cap.n===0) CNT.regLoadEmpty++;
    const syn=cap.syn;
    const cls=classify(a);
    let ae=byAddr.get(a);
    if(!ae){ ae={addr:a,group:cls.group,agg:newAgg()}; byAddr.set(a,ae); }
    bump(ALL,cls,raw,syn,v,post,FRAME,pc,a);
    bump(grp.get(cls.group),cls,raw,syn,v,post,FRAME,pc,a);
    bump(ae.agg,cls,raw,syn,v,post,FRAME,pc,a);
    const fa=flat(raw), fb=flat(syn);
    for(let i=0;i<fa.length;i++) if(fa[i]!==fb[i]){
      snapDiff.set(SNAP_LABELS[i],(snapDiff.get(SNAP_LABELS[i])||0)+1);
      ae.agg.snapN++; break; }
    fCnt++; fHash=(Math.imul(fHash,31)+((a<<8)|v))>>>0;
    return v; };
  const t0=Date.now();
  for(let f=0;f<N;f++){ FRAME=f; fCnt=0; fHash=0;
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f);
    if(pk) for(const w of pk){ pokeInBand++;
      if(w.addr<0||w.addr>=mem.length){ pokeOutOfRange++; continue; }
      mem[w.addr]=w.value; pokeApplied++; }   /* poke 不经 bus.write ⇒ 不算总线事务（口径同 add18） */
    m.frame();
    CNT.frames++;
    frameSig[f]=fCnt+":"+fHash.toString(16); }
  let pokeOut=0; for(const fr of pokes.keys()) if(fr>=N) pokeOut++;
  return {tape:tapePath,tag:path.basename(tapePath),secs:((Date.now()-t0)/1000).toFixed(1),
    doc:doc,CNT:CNT,framesRun:CNT.frames,ALL:ALL,grp:grp,
    addrs:Array.from(byAddr.values()).sort((x,y)=>x.addr-y.addr),
    snapDiff:snapDiff,frameSig:frameSig,
    pokeInBand:pokeInBand,pokeApplied:pokeApplied,pokeOutOfRange:pokeOutOfRange,pokeOut:pokeOut,
    pokeTotal:(doc.pokes||[]).length}; }
function pokeSelfCheck(){
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, oR=bus.read;
  const ok=!!bus.mem && typeof bus.mem.length==="number";
  let landed=false, got=null;
  if(ok){ bus.mem[0x0034]=0x5a; got=oR.call(bus,0x0034)&0xff; landed=(got===0x5a); }
  return {ok:ok,landed:landed,got:got,len:ok?bus.mem.length:0}; }
const SC=pokeSelfCheck();
function inputDiffFrame(p,q){
  const a=JSON.parse(fs.readFileSync(p,"utf8")), b=JSON.parse(fs.readFileSync(q,"utf8"));
  const fa=a.frames||[], fb=b.frames||[];
  const pk=(d)=>new Map((d.pokes||[]).map((x)=>[x.frame,JSON.stringify(x.writes)]));
  const pa=pk(a), pb=pk(b);
  for(let f=0;f<N;f++){
    const va=f<fa.length?fa[f]:null, vb=f<fb.length?fb[f]:null;
    if(va!==vb || (pa.get(f)||"")!==(pb.get(f)||"")) return f; }
  return null; }
function sigDiffFrames(x,y){
  const n=Math.min(x.length,y.length); let first=null, cnt=0;
  for(let f=0;f<n;f++) if(x[f]!==y[f]){ if(first===null) first=f; cnt++; }
  return {first:first,cnt:cnt,n:n}; }
const MSC=modelSelfCheck(), ASC=auxSelfCheck();
const GR=GUARDS.map((g)=>[g[0],g[2].test(g[1])]);
const GRFAIL=GR.filter((g)=>!g[1]).map((g)=>g[0]);
const RUNS=TAPES.map((t)=>census(t));
const PAIRS=[];
for(let k=1;k<RUNS.length;k++)
  PAIRS.push({pair:RUNS[0].tag+" vs "+RUNS[k].tag,
    inputDiff:inputDiffFrame(TAPES[0],TAPES[k]),
    sig:sigDiffFrames(RUNS[0].frameSig,RUNS[k].frameSig)});
/* ── 断言 ─────────────────────────────────────────────────────────── */
const A=[]; const bad=[]; const ck=(c,mm)=>{ A.push({ok:!!c,msg:mm}); if(!c) bad.push(mm); };
const pct=(a,b)=>b?((100*a/b).toFixed(1)+"%"):"—";
const MODELLED=(g)=>g!=="none";
const sumModelled=(S,key)=>{ let n=0,h=0,r=0;
  for(const g of GROUP_ORDER){ const cls=classify(GROUP_SAMPLE_ADDR[g]);
    if(cls.model==="none") continue;
    const e=S.grp.get(g); n+=e.n; h+=e[key]; r+=e.mRaw; }
  return {n:n,h:h,r:r}; };
const GROUP_SAMPLE_ADDR={PPUWO:0x2000,PPUSTATUS:0x2002,OAMDATA:0x2004,PPUDATA:0x2007,
  APUSTAT:0x4015,PAD:0x4016,FLOAT:0x4000};
ck(GRFAIL.length===0,"结构守卫 "+GR.length+" 条必须全部命中源码（实红 "+GRFAIL.length+" 条："
  +GRFAIL.join("；")+"）＝模型公式是照源码抄的，源码一改而守卫不红，本件印的就成了旧实现的成绩单");
ck(MSC.length===0,"模型口径自检（合成快照）必须空（实测 "+(MSC.length?MSC.join("；"):"合成快照逐例符合")
  +"）＝取错来源会让某个模型恒不命中或恒命中，而读数照样印得像一句结论（add17/add18 各栽过一次）");
ck(ASC.length===0,"辅助来源口径自检必须空（实测 "+(ASC.length?ASC.join("；"):"合成快照逐例符合")
  +"）＝总线锁存/openBus/读缓冲三者若在合成快照上同值，下面那三列就分不出是谁给的");
ck(SC.ok&&SC.landed,"poke 落点自检：bus.mem 必须存在且 poke 写进去的值能被总线读路读回（实测 bus.mem "
  +(SC.ok?"在，长度 "+SC.len:"缺席")+"，写 $5a 读回 "+(SC.got===null?"—":$2(SC.got))
  +"）＝写进了没人读的那张表 ⇒ 带里那些 poke 全是空的，两盘差异也就只剩手柄差异");
for(const S of RUNS){
  const T="["+S.tag+"] ";
  const addrSum=S.addrs.reduce((n,a)=>n+a.agg.n,0);
  const grpSum=GROUP_ORDER.reduce((n,g)=>n+S.grp.get(g).n,0);
  ck(S.framesRun===N&&S.ALL.n>0,T+"带必须真跑满 "+N+" 帧（实测 "+S.framesRun+" 帧，io 读 "
    +S.ALL.n+" 条）＝跑不满，后面所有账都是残缺样本");
  ck(addrSum===grpSum&&grpSum===S.ALL.n&&S.ALL.n===S.CNT.io,
    T+"四条计数路径要撞上：按址求和 "+addrSum+"＝按组求和 "+grpSum+"＝总分 "+S.ALL.n
    +"＝挂钩自计 io 读 "+S.CNT.io+"＝对不上说明这张表多记或漏记（第一版在 add18 就是靠这条拦住的）");
  ck(S.CNT.nested===0,T+" io 读里嵌套进来的 io 读必须为 0（实测 "+S.CNT.nested
    +"）＝快照窗口一次只装一笔，嵌套会把两笔的现场搅在一起");
  ck(S.CNT.regLoadEmpty===0,T+"每笔 io 读都必须进过一次 _regLoad（一次都没进的笔数＝"
    +S.CNT.regLoadEmpty+"）＝没进就说明这笔走的不是我以为的那条读路，sync 快照等于没取");
  ck(S.ALL.oracle===S.ALL.n&&S.ALL.n>0,T+"正对照 oracle 必须 "+S.ALL.n+"/"+S.ALL.n+"（实测 "
    +S.ALL.oracle+"）＝这条不成立说明『吻合』这个动作本身是坏的");
  ck(S.ALL.zero<S.ALL.n&&S.ALL.pull<S.ALL.n,T+"两条负对照（恒 $00／恒 $ff）不许全对（"
    +S.ALL.zero+"/"+S.ALL.n+"，"+S.ALL.pull+"/"+S.ALL.n+"）＝全对＝这张表在什么都能解释的时候宣布胜利");
  const deg=S.ALL.degRaw+S.ALL.degSync;
  ck(deg===0,T+"模型退化计数必须为 0（raw 侧 "+S.ALL.degRaw+"＋sync 侧 "+S.ALL.degSync
    +"）＝模型取不到一个 0..255 的字节时，它给出的任何『不吻合』都不是反证而是仪器故障");
  ck(S.ALL.dbDrove+S.ALL.dbSame===S.ALL.n,T+"副作用账要闭合：驱动总线 "+S.ALL.dbDrove
    +"＋没驱动 "+S.ALL.dbSame+"＝总分 "+S.ALL.n);
  for(const g of GROUP_ORDER){ const e=S.grp.get(g); if(!e.n) continue; const cls=classify(GROUP_SAMPLE_ADDR[g]);
    ck(e.dbDrove+e.dbSame===e.n,T+g+" 组内副作用账要闭合：驱动总线 "+e.dbDrove+"＋没驱动 "
      +e.dbSame+" 必须＝该组总分 "+e.n);
    if(cls.model!=="none"){
      ck(e.mSync===e.n,T+g+" 组：用答案算出前的机器状态复算，必须 "+e.mSync+"/"+e.n
        +" 全中＝这一组还缺一个我没写进模型的来源（先把缺的位找出来，再谈规则）");
      ck(e.mRaw<=e.n&&e.mSync>=e.mRaw,T+g+" 组：sync 快照的复算成绩不许低于 raw 快照（raw "
        +e.mRaw+"／sync "+e.mSync+"／共 "+e.n+"）＝低于说明 sync 快照取晚了，把答案自己的写入也算进了现场");}
    if(g==="PAD") ck(e.padHeld+e.padNotHeld===e.n&&e.padStrobe.reduce((x,y)=>x+y,0)===e.padNotHeld,
      T+"手柄口项覆盖要闭合：held "+e.padHeld+"＋notHeld "+e.padNotHeld+"＝"+e.n
      +"，移位计数分布合计 "+e.padStrobe.reduce((x,y)=>x+y,0)+"（应＝notHeld "+e.padNotHeld+"）");
    if(g==="PPUSTATUS") ck(e.statusVB1+e.statusVB0===e.n&&e.vblankPre1===e.statusVB1,
      T+"状态口项覆盖要闭合：vblank=1 "+e.statusVB1+"＋vblank=0 "+e.statusVB0+"＝"+e.n
      +"，而 vblank 置位的读记成 "+e.vblankPre1);}
  const fl=S.grp.get("FLOAT");
  if(fl.n) ck(fl.latchSync===fl.n,T+"与 add19 交叉核对：APU 写只读口（本次 "+fl.n
    +" 条）必须条条读回总线锁存（实测 "+fl.latchSync+"/"+fl.n+"）＝对不上说明两批看的不是同一件事");
  const ap=S.grp.get("APUSTAT");
  if(ap.n) ck(ap.dbSame===ap.n,T+"仪器口径核对：$4015 那 "+ap.n
    +" 笔必须条条被记成『没驱动外部总线』（实测驱动 "+ap.dbDrove+" 笔）＝这条红说明我读的根本不是外部总线那个字段");
  ck(S.pokeApplied+S.pokeOutOfRange===S.pokeInBand&&S.pokeOutOfRange===0,
    T+"poke 记账要闭合：带内 "+S.pokeInBand+"＝应用 "+S.pokeApplied+"＋越界 "+S.pokeOutOfRange
    +"，且越界必须为 0");}
ck(RUNS.length>1,"账本必须覆盖不止一盘带（实测 "+RUNS.length+" 盘）＝一盘带的账可以被那盘的运气撑住");
for(const P of PAIRS){
  ck(P.inputDiff!==null&&P.inputDiff<N,"["+P.pair+"] 两盘输入在带内必须真的分岔（首差帧 "
    +P.inputDiff+"，N="+N+"）＝输入逐帧相同 ⇒ 第二盘只是把第一盘又跑了一遍，\"多盘覆盖\"是虚的");
  ck(P.sig.first!==null,"["+P.pair+"] 两盘 io 事件流在带内必须真的不同（不同帧 "
    +P.sig.cnt+"/"+P.sig.n+"）＝输入已分岔而 io 事件流仍逐条相同 ⇒ 本带的第二盘没提供任何独立覆盖");}
const DIR=RUNS.map((S)=>sumModelled(S,"mSync"));
ck(DIR.every((d)=>d.n===d.h)||DIR.every((d)=>d.n!==d.h),
  "各盘对『列出的机器状态够不够复算』必须同向答复（实测 "
  +RUNS.map((S,i)=>S.tag+" "+DIR[i].h+"/"+DIR[i].n).join(" / ")
  +"）＝一盘有一盘没有，得先弄清是哪盘的路径不同，不能急着下结论");
/* ── 读数 ─────────────────────────────────────────────────────────── */
const out=[]; const missing=[];
out.push("# P5c15 add20 · 自然回放里 io 读回值的来源分类账（重跑：node tools/io_source_census.js --tape "
  +TAPES.map((t)=>path.relative(W,t)).join(",")+" --frames "+N+"）");
out.push("# 参照机＝真 ROM 解释执行。量的是 boards/dd2/memory.js＋video.js 的 io 读回路，不是真机硬件"
  +"（通道的可验证范围本来就止于参照机）。");
out.push("# 不判定、不进闸门表、不碰通道、不写 tapes/、不命名 R-*。问题只有一个：实现②要跨过 io 栅栏，到底得长出哪些机器状态。");
out.push("# 两份现场：raw＝刚进 bus.read 时；sync＝PPU catchUp／DMA 抖完、答案算出之前（挂 _regLoad 入口，取窗口里最后一次）。");
out.push("");
out.push("[带长] 本次带长 "+N+" 帧／带最长 "+Math.max.apply(null,RUNS.map((S)=>S.doc.frames.length))
  +" 帧＝"+(100*N/Math.max.apply(null,RUNS.map((S)=>S.doc.frames.length))).toFixed(1)+"%（\"整盘\"只在 N＝带长时才许说）");
out.push("");
out.push("[结构守卫] "+(GR.length-GRFAIL.length)+"/"+GR.length+" 命中源码（模型公式是照这两份源码抄的，源码一改守卫就红）");
for(const g of GR) out.push("  "+(g[1]?"OK  ":"××× ")+g[0]);
out.push("");
out.push("[来源模型口径自检]（合成快照：每个来源只许命中它声称的那个，样本本身还必须有区分力）");
if(!MSC.length&&!ASC.length) out.push("  读前快照模型＋三个辅助来源全部符合（无区分力的样本会被当场报错）");
for(const x of MSC) out.push("  × "+x);
for(const x of ASC) out.push("  × "+x);
out.push("");
out.push("[两盘独立性]（先证第二盘确实是第二盘，再谈多盘覆盖）");
for(const P of PAIRS) out.push("  "+P.pair+"  输入首个差异帧 "+(P.inputDiff===null?"带内无":P.inputDiff)
  +"    io 事件流不同帧数 "+(P.sig.first===null?"带内无":("首帧 "+P.sig.first))+"／共 "+P.sig.cnt+" 帧（分母 "+P.sig.n+"）");
const missingOf=new Map(RUNS.map((S)=>[S.tag,[]]));
const runFrom=new Map(); const runBlock=new Map();
const cov=(S,label,cnt,denom,note)=>{
  out.push("  "+label+"  "+cnt+"/"+denom+(cnt?"":"　★缺样本："+note));
  if(!cnt){ missingOf.get(S.tag).push(label); missing.push(S.tag+" ▸ "+label+"（0/"+denom+"）："+note); } };
for(const S of RUNS){
  runFrom.set(S.tag,out.length);
  out.push("");
  out.push("════ 带 "+S.tag+" ════");
  out.push("[普查规模] 帧 "+S.framesRun+"/"+S.doc.frames.length+"（带内 poke "+S.pokeApplied+"/"+S.pokeInBand
    +" 根，带外 "+S.pokeOut+" 根）  总线读 "+S.CNT.read+" 次，其中 io 带 [$2000,$4017] 读 "+S.ALL.n
    +" 次／唯一址 "+S.addrs.length+" 个  _regLoad 入口 "+S.CNT.regLoad+" 次");
  out.push("");
  out.push("[分组账]（复算＝拿现场独立算一遍读回值；后三列＝三个候选来源各自能解释多少，同口径横向可比）");
  for(const g of GROUP_ORDER){ const e=S.grp.get(g); const cls=classify(GROUP_SAMPLE_ADDR[g]);
    out.push("  "+g+"（"+GROUP_CN[g]+"） n="+e.n+"（占 io 读 "+pct(e.n,S.ALL.n)+"）  来源＝"+MODEL_NAME[cls.model]);
    out.push("      复算命中：raw "+e.mRaw+"/"+e.n+"（"+pct(e.mRaw,e.n)+"）  sync "+e.mSync+"/"+e.n
      +"（"+pct(e.mSync,e.n)+"）"+(cls.model==="none"?"　←该组不复算，看来源列":""));
    out.push("      总线锁存 "+e.latchSync+"/"+e.n+"  openBus 锁存 "+e.obSync+"/"+e.n+"  PPU 读缓冲 "
      +e.rdBufSync+"/"+e.n+"    raw 不中而 sync 中 "+e.rawMissSyncHit+" 条（＝得先跑一次 PPU 时序同步才知道的那批）");
    if(e.syncMiss) out.push("      ★复算不中 "+e.syncMiss+" 条：预测值⊕实读的位分布 bit0..bit7 ＝ "
      +e.xorBits.join(" ")+"（哪个位常年为 1，就说明还缺一个只管那个位的来源）");
    for(const sm of e.samples) out.push(sm);}
  out.push("");
  out.push("[按址账]");
  for(const a of S.addrs){ const e=a.agg;
    out.push("  "+$4(a.addr)+"  n="+String(e.n).padStart(7)+"  "+a.group.padEnd(10)
      +(a.group==="PPUDATA"||a.group==="APUSTAT"
        ?"  sync 复算 —（该组不复算）     "
        :"  sync 复算中 "+String(e.mSync).padStart(7)+"/"+e.n)
      +"  总线锁存 "+String(e.latchSync).padStart(7)+"/"+e.n
      +"  读缓冲 "+String(e.rdBufSync).padStart(7)+"/"+e.n
      +"  读回把总线改写 "+String(e.dbDrove).padStart(5)+"/"+e.n
      +"  现场有差 "+String(e.snapN).padStart(6)+"/"+e.n);}
  out.push("");
  out.push("[raw→sync 现场差]（同一次读的两份快照差在哪些字段；空＝这笔读不需要 PPU 同步之后的状态）");
  const sd=Array.from(S.snapDiff.entries()).sort((x,y)=>y[1]-x[1]||(x[0]<y[0]?-1:x[0]>y[0]?1:0));
  if(!sd.length) out.push("  一条都没有：本带 "+S.ALL.n+" 笔 io 读，raw 与 sync 现场逐字段相同");
  for(const kv of sd) out.push("  "+kv[0]+"  变了 "+kv[1]+"/"+S.ALL.n+" 笔");
  out.push("");
  out.push("[副作用账]（io 读不只是取值：它自己会改机器状态，这一栏就是\"读也要建模\"的凭据）");
  const st=S.grp.get("PPUSTATUS"), pad=S.grp.get("PAD");
  out.push("  io 读把外部总线改写 "+S.ALL.dbDrove+"/"+S.ALL.n+" 笔，没改写 "+S.ALL.dbSame
    +" 笔（$4015 那一组必须整组落在\"没改写\"里）");
  out.push("  读 "+$4(0x2002)+" 把 vblank 清零 "+st.vblankCleared+"/"+st.n+" 笔（读前 vblank=1 的只有 "
    +st.vblankPre1+" 笔＝另 "+(st.n-st.vblankPre1)+" 笔本来就清零，谈不上副作用）");
  out.push("  读 "+$4(0x2002)+" 把 ppu.openBus 改写成刚返回的值 "+st.obRewritten+"/"+st.n+" 笔");
  out.push("  各组把 ppu.openBus 改动的笔数："+GROUP_ORDER.filter((g)=>S.grp.get(g).n)
    .map((g)=>g+" "+S.grp.get(g).obChanged+"/"+S.grp.get(g).n).join("　")
    +"（catchUp 里 openBusFrames 满 36 帧到期清零那条规则也记在这里）");
  out.push("");
  out.push("[项覆盖]（哪些分支/取值本带真走到了；缺样本的地方逐条明写，不许当已证）");
  if(st.n){
    cov(S,"$2002 读前 vblank=1",st.statusVB1,st.n,"bit7 恒 0：状态口读回值高位没被验过");
    cov(S,"$2002 读前 vblank=0",st.statusVB0,st.n,"清零那一支没走到");
    cov(S,"$2002 读前 s0Hit=1",st.statusS0,st.n,"bit6 恒 0：sprite 0 命中那一支没被验过");
    cov(S,"$2002 读前 overflow=1",st.statusOvf,st.n,"bit5 恒 0：sprite 溢出那一支没被验过");
  }
  if(pad.n){
    cov(S,"手柄 OUT0 拉住（held，只出 state[0]）",pad.padHeld,pad.n,"这条支没走到＝按住不放时读回什么，本带没验");
    cov(S,"手柄 OUT0 松开（走移位寄存器）",pad.padNotHeld,pad.n,"移位那条路没走到，手柄口只剩另一支被验过");
    out.push("  手柄移位计数分布（0..7＝八个按键位／8 与 ≥9＝第 8 位以后线浮高那一支）："+pad.padStrobe.join(" "));
    for(let b=0;b<10;b++){
      const lbl=b<8?("手柄移位计数="+b+"（第 "+b+" 个按键位）"):("手柄移位计数"+(">="+b));
      cov(S,lbl,pad.padStrobe[b],pad.n,b<8?("第 "+b+" 个按键位在自然回放里从没被单独读出来过")
        :"移位超过第八位之后线浮高那条规则本带没对上账");}
    cov(S,"手柄读的是 1 号口",pad.padWho1,pad.n,"1 号口本带没读");
    cov(S,"手柄读的是 2 号口",pad.padWho2,pad.n,"2 号口本带没读（两号口共用同一根 OUT0 引脚，缺这条就只能算验了一个口）");
  }
  for(const a of S.addrs) if(a.group==="OAMDATA") for(let b=0;b<OAM_BUCKET.length;b++)
    cov(S,"OAM 口 "+OAM_BUCKET[b],a.agg.oamDot[b],a.agg.n,"这段 dot 区间本带没出现，模型里这条分支没对上过账");
  const zeroG=GROUP_ORDER.filter((g)=>!S.grp.get(g).n);
  if(zeroG.length) cov(S,"整组本带 0 笔读："+zeroG.map((g)=>g+"（"+GROUP_CN[g]+"）").join("　"),
    0,S.ALL.n,"这些读路在自然回放里根本没被走过，它们的来源归属与项覆盖全是空的，不许当作已验证");
  out.push("");
  out.push("[要长出的机器状态]（由该组来源模型现拼，不是手抄清单：sync 复算全中＝这些状态就够）");
  for(const g of GROUP_ORDER){ const e=S.grp.get(g); if(!e.n) continue;
    const cls=classify(GROUP_SAMPLE_ADDR[g]);
    out.push("  "+g+"（"+e.n+" 笔，"+pct(e.n,S.ALL.n)+"）→ "+FIELD_DEPS[cls.model].join("；"));}
  if(S.snapDiff.size) out.push("  另外上面那张现场差表说明：这些状态里有一部分必须在读之前先跑一次 PPU 时序同步（catchUp）才拿得到。");
  out.push("");
  out.push("[判读]（全部由上面几张表现算，没有一个数字是写死的）");
  const sm=sumModelled(S,"mSync");
  out.push("  有来源模型的那些组：sync 现场复算中 "+sm.h+"/"+sm.n+"（"+pct(sm.h,sm.n)
    +"）；raw 现场复算中 "+sm.r+"/"+sm.n+"（"+pct(sm.r,sm.n)+"）");
  out.push("  不复算的组（"+GROUP_ORDER.filter((g)=>classify(GROUP_SAMPLE_ADDR[g]).model==="none"&&S.grp.get(g).n).join(" ")
    +"）合计 "+(S.ALL.n-sm.n)+" 笔，占本盘 io 读 "+pct(S.ALL.n-sm.n,S.ALL.n));
  out.push("  三条候选来源各自单独能解释多少（分母＝本盘全部 io 读 "+S.ALL.n+"）：总线锁存 "+S.ALL.latchSync
    +"（"+pct(S.ALL.latchSync,S.ALL.n)+"）　openBus 锁存 "+S.ALL.obSync+"（"+pct(S.ALL.obSync,S.ALL.n)
    +"）　PPU 读缓冲 "+S.ALL.rdBufSync+"（"+pct(S.ALL.rdBufSync,S.ALL.n)+"）");
  out.push("  ⇒ 本件的问题（跨过 io 栅栏要长出什么）："
    +(sm.n===sm.h?"列出的这些机器状态已经把有来源的各条读路在自然回放里复算干净了 ⇒ 缺的不是新公式，"
      :"还差东西："+(sm.n-sm.h)+" 笔读用列出的状态复算不出来 ⇒ 先按上面那行位分布找出还短哪一个位，")
    +(sm.n===sm.h?"而是把这些状态（含读之前那一次 PPU 同步）真的养起来、并在每次读时按组取用"
      :"再谈把这些状态养起来"));
  const oamN=S.addrs.filter((a)=>a.group==="OAMDATA").reduce((n,a)=>n+a.agg.n,0);
  out.push("  ⇒ 两份现场为什么在本带看不出差（重要边界）：raw→sync 之间 ppu.dot 变了 "
    +(S.snapDiff.get("ppu.dot")||0)+"/"+S.ALL.n+" 笔，但 io 读的答案不依赖 dot；真正按 dot 分段的读路只有 OAM 口，"
    +"它在 "+S.tag+" 上一共读到 "+oamN+" 笔 ⇒ \"读之前必须先跑一次 PPU 时序同步\"这件事在这条自然带上无法验证");
  const p16=S.addrs.find((a)=>a.addr===0x4016), p17=S.addrs.find((a)=>a.addr===0x4017);
  if(p16&&p17) out.push("  ⇒ 两个手柄口的同步并不对称（实测）："+$4(0x4016)+" 现场有差 "+p16.agg.snapN
    +"/"+p16.agg.n+" 笔，"+$4(0x4017)+" 却有差 "+p17.agg.snapN+"/"+p17.agg.n
    +" 笔＝read() 那句同步条件把 "+$4(0x4017)+" 单独列了进去：读 2 号口会先把 PPU 追平，读 1 号口不会");
  const pd=S.grp.get("PPUDATA");
  if(pd.n) out.push("  ⇒ 不复算那组缺的到底是一个位还是一堆状态（实测）："+$4(0x2007)+" 共 "+pd.n
    +" 笔，其中读回值正好＝读前 ppu.readBuffer 的有 "+pd.rdBufSync+"/"+pd.n
    +(pd.rdBufSync===pd.n?"（条条如此）":"")
    +" ⇒ 要把这组也纳入复算，先长出来的状态是 ppu.readBuffer 一个字节；但本件没验这格缓冲什么时候被刷新，"
    +"这句话只在这 "+pd.n+" 笔上成立，不是刷新时机的结论");
  out.push("  ⇒ 与 add18/add19 接得上否：本盘 io 读里只靠总线锁存解释得了 "+pct(S.ALL.latchSync,S.ALL.n)
    +"，add18 那条无条件命题的反例占 "+pct(S.ALL.n-S.ALL.latchRaw,S.ALL.n)
    +"（raw 口径）＝分类账与那批反例是同一批址的两种记法，不是新事实");
  runBlock.set(S.tag,out.slice(runFrom.get(S.tag)).join("\n"));
}
const TXT0=out.join("\n");   /* ← 此刻还没写缺样本清单：两道自检都不许拿清单给自己作证 */
const FMT=[];
for(const pat of ["$$","undefined","NaN","[object"]){ const i=TXT0.indexOf(pat);
  if(i>=0) FMT.push("输出里出现 "+pat+"：…"+TXT0.slice(Math.max(0,i-60),i+30).replace(/\n/g," ⏎ ")+"…");}
if(FMT.length){ A.push({ok:false,msg:"输出格式自检（末道防线）：报告里混进了格式化助手的残迹"});
  for(const x of FMT) bad.push(x);}
/* 末道防线二：★缺样本 的条数必须＝现算的缺样本清单——对不上就说明有一处宣布\"已证\"而底下没样本 */
const starN=(TXT0.match(/★缺样本/g)||[]).length;
ck(starN===missing.length,"★缺样本 标记条数必须＝现算的缺样本清单条数（文本 "+starN+"／清单 "
  +missing.length+"）＝对不上说明报告里有一处把没走到的分支当成了已证（判读与断言自相矛盾的孪生）");
/* 露脸与否要在**那盘自己那一段**里查：拿整份文本查会被另一盘或清单本身蒙过去 */
const notPrinted=[];
for(const S of RUNS){ const blk=runBlock.get(S.tag)||"";
  for(const lb of missingOf.get(S.tag))
    if(!blk.split("\n").some((L)=>L.indexOf("★缺样本")>=0&&L.indexOf(lb)>=0))
      notPrinted.push(S.tag+" ▸ "+lb);}
ck(notPrinted.length===0,"每条缺样本都要在它那一盘的段里带着 ★ 露脸（没露脸 "+notPrinted.length+" 条："
  +notPrinted.slice(0,3).join("；")+"）＝清单与报告各说各话");
ck(missing.length===RUNS.reduce((n,S)=>n+missingOf.get(S.tag).length,0),
  "缺样本清单条数必须＝各盘逐条记账之和（清单 "+missing.length+"／各盘合计 "
  +RUNS.reduce((n,S)=>n+missingOf.get(S.tag).length,0)+"）＝两处口径分家");
out.push("");
out.push("[缺样本清单]（共 "+missing.length+" 条：这些分支/取值本带没走到，关于它们的任何\"已证\"都不成立）");
if(!missing.length) out.push("  （空：本报告没有未覆盖项）");
for(const x of missing) out.push("  · "+x);
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
if(bad.length){ out.push("本件 FAIL："); for(const x of bad) out.push("  · "+x); }
else out.push("本件 PASS：分类、复算、副作用与缺样本清单都由这几张表现算；通道、golden、闸门文本一字未动。");
process.stderr.write("[耗时] "+RUNS.map((S)=>S.tag+" "+S.secs+"s").join(" / ")
  +"  退出时 rss "+(process.memoryUsage().rss/1048576).toFixed(0)+"MB"
  +"（计时与 rss 不进 stdout：stdout 要逐字节可复现）\n");
process.stdout.write(out.join("\n")+"\n");
if(bad.length) process.exitCode=1;
