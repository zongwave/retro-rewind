"use strict";
/* P5c15 add23 · 观测带地图：add21/add22 留下的"本带没样本"那几项，究竟在哪条回放带上才有证人
 * ────────────────────────────────────────────────────────────────────────────────
 * 前两批各留了一串"本带看不见"的条目，全部建立在**两条**带上（tape_bot10／tape_advL4）：
 *   add21：$2007 读的三条分支里只有 CHR 支有样本（1846 笔），名表支／调色板支 0 笔；
 *   add22：手柄组五条通道/分支本带白给（">1 周期"判据为假的写、APU put 相位的写、锁存高 3 位换值、
 *          移位计数 >=8 的浮高读、OUT0 被按住的短路读），外加端口 2 按键位与按键第 2 位零证人。
 * 再往下走要么换带取证、要么永远停在"本带看不见"。本件不取证、不判定，只做一件事：把 tapes/ 里
 * 每条回放带都在这些量上扫一遍，印一张**条件 ↔ 带**的覆盖表，让下一批能指名道姓地挑带。
 * ★带窗取 3000 帧，这个数是被数据顶出来的不是拍的：add21 量到最后一笔 $2007 读落在第 2390 帧，
 *   add22/本件量到手柄那几条分支最早出现在第 600 帧以内（600 帧窗口已见 C3/C4/C6 有证人），
 *   3000＝两个都盖住再留三成余量；超出带长按实际帧数跑并印出来。代价也写明白：全库 33 条带
 *   ×3000 帧单进程约 15 分钟，再长就要把扫描切成多进程了。**窗口自检**：任何一条已覆盖的条件，
 *   如果它的首次出现帧落在窗口最后 10% 里，说明窗口不够长，这条断言直接红，别拿这张图挑带。
 * ★口径（与 add16..add22 一致，换带不换口径）：只喂 doc.frames→端口 1 与 doc.pokes，不带 doc.resets；
 *   带里另有 frames2 的（tape_2p.json）只登记笔数**不喂**——没有任何工具或注记声明它就是端口 2 的
 *   按键流，擅自喂等于替磁带发明语义。
 * ★边界：量的是参照实现 boards/dd2/{memory,video,apu}.js，不是真机硬件；不判定、不进闸门表、不碰
 *   通道、不写 tapes/、不命名 R-*。计时只走 stderr，stdout 逐字节可复现。
 * 用法：node tools/band_survey_pad2007.js [--frames 2400] [--tape a,b,...]
 *       > evidence/p5c15_add23_bandmap.txt                                              */
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const N=parseInt(arg("--frames","3000"),10);
const TAPES=(()=>{ const s=arg("--tape","");
  if(s) return s.split(",").map((x)=>x.trim()).filter((x)=>x).map((x)=>path.resolve(x));
  const dir=path.join(W,"tapes");
  return fs.readdirSync(dir).filter((f)=>/^tape_.*\.json$/.test(f)||f==="boottape_empty.json")
    .sort().map((f)=>path.join(dir,f)); })();
const hex=(v,n)=>((("0".repeat(n||2))+((v>>>0).toString(16))).slice(-(n||2)));
const $2=(v)=>"$"+hex(v,2), $4=(v)=>"$"+hex(v,4), $8=(v)=>"$"+hex(v,8);
const ck0=(c,mm)=>{if(!c)throw new Error("自检不过："+mm);};
ck0(hex(0x0a,2)==="0a"&&hex(0x1234,4)==="1234","hex() 位宽自检");
const fnv=(h,v)=>{h^=(v>>>0);h=Math.imul(h,16777619)>>>0;return h;};
/* $2007 读回值的三条分支＝video.js readData() 的三条出口，逐字抄源码的判据，不另发明分类 */
const CLS=["CHR","名表","调色板"];
function clsAddr(a){ if(a<=0x3eff) return a<0x2000?"CHR":"名表"; return "调色板"; }
ck0(clsAddr(0x0000)==="CHR"&&clsAddr(0x1fff)==="CHR"&&clsAddr(0x2000)==="名表"
  &&clsAddr(0x3eff)==="名表"&&clsAddr(0x3f00)==="调色板"&&clsAddr(0x3fff)==="调色板",
  "clsAddr() 的边界必须落在 0x1fff/0x2000 与 0x3eff/0x3f00 上");

/* ── 结构守卫：判据全抄源码，源码一改而守卫不红，本件印的就是旧实现的成绩单 ───────────── */
const MEM=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
const VID=fs.readFileSync(path.join(W,"boards/dd2/video.js"),"utf8");
const MCH=fs.readFileSync(path.join(W,"boards/dd2/machine.js"),"utf8");
const APU=fs.readFileSync(path.join(W,"boards/dd2/apu.js"),"utf8");
const GUARDS=[
  ["video.js：readData 的上界判据 a<=0x3eff（CHR＋名表两支在这一侧）",VID,
   /^    if\(a<=0x3eff\)\{$/m],
  ["video.js：a<0x2000 → readBuffer=vramMem[a] 并 latchAccess（CHR 支）",VID,
   /if\(a<0x2000\)\{this\.readBuffer=this\.vramMem\[a\];this\.m\.mmap\.latchAccess\(a\);\}/],
  ["video.js：名表支 → readBuffer=this.load(a)",VID,
   /else this\.readBuffer=this\.load\(a\);/],
  ["video.js：调色板支取值＝(vramMem[0x3f00+p]&0x3f)|(openBus&0xc0)",VID,
   /v=\(this\.vramMem\[0x3f00\+p\]&0x3f\)\|\(this\.openBus&0xc0\);/],
  ["video.js：调色板支也把 readBuffer 换成 load(a&0x2fff)",VID,
   /this\.readBuffer=this\.load\(a&0x2fff\);/],
  ["video.js：readData 末尾 _incV（所以分类必须在调用前取 v）",VID,
   /this\._incV\(\);return v;/],
  ["memory.js：$4016 合成＝设备低 5 位 | dataBus 高 3 位",MEM,
   /case 0x4016: return \(this\._joyRead\(1\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["memory.js：$4017 同形（端口 2）",MEM,
   /case 0x4017: return \(this\._joyRead\(2\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["memory.js：写 $4016 走 _joyWrite",MEM,/case 0x4016: this\._joyWrite\(value\); return;/],
  ["memory.js：\">1 周期\"判据（本件量 gap<=1 那一支）",MEM,/if\(cycle-this\.joypadLastWriteCycle>1\)\{/],
  ["memory.js：OUT0=1 时读回恒为第 0 位（短路读那一支）",MEM,/if\(this\.joypadOutputBit0\) return/],
  ["memory.js：>=8 线浮高读 1（浮高读那一支）",MEM,/let ret=strobe<8\?c\.state\[strobe\]:1;/],
  ["memory.js：OUT0 短路那句 return 在计数推进之前（add22 冻计数那条）",MEM,
   /if\(this\.joypadOutputBit0\) return c\.state\[0\];.*\n.*const strobe=/],
  ["machine.js：Apu 的 cpu 就是 bus（put/get 相位＝本件读的 bus.cycles 奇偶）",MCH,/this\.apu=new Apu\(this\.bus\)/],
  ["machine.js：bus.ppu 与 mach.ppu 是同一台（本件钩 ppu.readData 的口径前提）",MCH,/this\.bus\.ppu=this\.ppu;/],
  ["apu.js：_isPutCycle＝(cpu.cycles&1)===1",APU,/_isPutCycle\(\)\{ return \(this\.cpu\.cycles&1\)===1; \}/]
];
const GFAIL=GUARDS.filter((g)=>!g[2].test(g[1])).map((g)=>g[0]);
/* 已知缺陷登记（只印读数，不进判据）：poke 的形状是 [[addr,val],…]，谁的喂入代码写
 * w.addr/w.value，谁就在静默丢 poke。本件抄的就是这两件的写法，已改对并把账记全。 */
const POKEBUG=["io_ppudata_lifecycle.js","io_pad_state_model.js"].map((f)=>{
  const t=fs.readFileSync(path.join(W,"tools",f),"utf8");
  const hits=(t.match(/w\.addr/g)||[]).length;
  const feeds=(t.match(/const pk=pokes\.get/g)||[]).length;
  return f+" 喂入点 "+feeds+" 处、w.addr 写法 "+hits+" 处"; });

/* ── 逐带扫描 ─────────────────────────────────────────────────────────────────── */
function probe(tapePath){
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
  const tape=doc.frames||[];
  if(!tape.length) throw new Error("带里没有 frames："+tapePath);
  const pokes=new Map(); let dupFrame=0;
  for(const p of (doc.pokes||[])){ if(pokes.has(p.frame)) dupFrame++;
    if(!pokes.has(p.frame)) pokes.set(p.frame,[]); pokes.get(p.frame).push(p.writes||[]); }
  const frames=Math.min(N,tape.length);
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, mem=bus.mem, ppu=m.ppu;
  const B={read:0,rd7:0,rd7rl:0,rd7fn:0,cls:{CHR:0,名表:0,调色板:0},clsMis:0,pendBusy:0,
    first:-1,last:-1,clsVals:{CHR:new Map(),名表:new Map(),调色板:new Map()},
    padR:{1:0,2:0},s8:{1:0,2:0},outHigh:{1:0,2:0},sMax:{1:0,2:0},both8Out:0,firstAt:{},
    wr16:0,gapFalse:0,gapTrue:0,putCnt:0,high3:new Map(),
    btnNz:0,btnXfail:0,btnBits:new Array(8).fill(0),btn:0,io:0,frames:frames,
    pokeWin:0,pokePut:0,pokeOOR:0,pokeBad:0,pokeWinDoc:0,pokeAllDoc:0,pokeDupFrame:0,
    sig7:0,sigPad:0,examples:[]};
  let FRAME=-1, PEND=null;
  const mark=(k)=>{ if(B.firstAt[k]===undefined) B.firstAt[k]=FRAME; };
  const oR=bus.read;
  bus.read=function(a,cv){ B.read++;
    if(a>=0x2000&&a<=0x4017) B.io++;
    if(a===0x2007){ const av=(ppu.v|0)&0x3fff, c=clsAddr(av);
      B.rd7++; B.cls[c]++; B.sig7=fnv(B.sig7,av);
      if(B.first<0) B.first=FRAME; B.last=FRAME;
      B.clsVals[c].set(av,(B.clsVals[c].get(av)||0)+1);
      if(c==="名表") mark("C1"); else if(c==="调色板") mark("C2");
      PEND={frame:FRAME,cls:c,av:av}; }
    return oR.call(this,a,cv); };
  const oRL=bus._regLoad;
  bus._regLoad=function(addr){
    if(addr===0x2007) B.rd7rl++;
    else if(addr===0x4016||addr===0x4017){ const who=(addr===0x4016)?1:2;
      const st=((who===1?this.joy1StrobeState:this.joy2StrobeState)|0);
      B.padR[who]++; B.sigPad=fnv(B.sigPad,(st<<8)|(who<<4)|this.joypadOutputBit0);
      if(st>=8){ B.s8[who]++; mark("C3"); }
      if(st>B.sMax[who]) B.sMax[who]=st;
      if(this.joypadOutputBit0){ B.outHigh[who]++; mark("C4");
        if(st>=8) B.both8Out++; }
      const h=this.dataBus&0xe0; const had=B.high3.size;
      B.high3.set(h,(B.high3.get(h)||0)+1);
      if(B.high3.size>1&&had===1) mark("C7"); }
    return oRL.call(this,addr); };
  const oRD=ppu.readData;
  ppu.readData=function(){ const av=(this.v|0)&0x3fff, c=clsAddr(av);
    B.rd7fn++;
    if(!PEND){ B.pendBusy++; }
    else { if(PEND.cls!==c) B.clsMis++;
      if(B.examples.length<6&&c!=="CHR") B.examples.push("      f="+PEND.frame+" $2007 读址 "+$4(av)
        +" → "+c+" 支（本带这一支的第一批证人，v 取自 readData 调用前）");
      PEND=null; }
    return oRD.call(this); };
  const oJW=bus._joyWrite;
  bus._joyWrite=function(value){ const gap=this.cycles-this.joypadLastWriteCycle;
    B.wr16++; if(gap<=1){ B.gapFalse++; mark("C5"); } else B.gapTrue++;
    if((this.cycles&1)===1){ B.putCnt++; mark("C6"); }
    return oJW.call(this,value); };
  const t0=Date.now();
  for(let f=0;f<frames;f++){ FRAME=f;
    if(f<tape.length){ const bt=tape[f]|0; B.btn=fnv(B.btn,bt);
      let pop=0; for(let b=0;b<8;b++) if(bt&(1<<b)){ pop++; B.btnBits[b]++; }
      if(pop) B.btnNz++;
      bus.setButtons(1,bt);
      let nz=0; const stt=bus.controllers[1].state;
      for(let b=0;b<8;b++) if(stt[b]!==0x40) nz++;
      if(nz!==pop) B.btnXfail++; }
    const pk=pokes.get(f);
    if(pk) for(const ws of pk) for(const w of ws){ B.pokeWin++;
      const a=Array.isArray(w)?w[0]:w.addr, v=Array.isArray(w)?w[1]:w.value;
      if(!Number.isInteger(a)||!Number.isInteger(v)){ B.pokeBad++; continue; }
      if(a<0||a>=mem.length){ B.pokeOOR++; continue; }
      mem[a]=v&0xff; B.pokePut++; }
    m.frame(); }
  B.secs=((Date.now()-t0)/1000).toFixed(1);
  B.tapeLen=tape.length; B.hasF2=(doc.frames2||[]).length;
  B.f2nz=B.hasF2?doc.frames2.reduce((a,x)=>a+(x?1:0),0):0;
  B.softlock=(doc.softlockAt===undefined?null:doc.softlockAt);
  B.pokeDupFrame=dupFrame;
  for(const p of (doc.pokes||[])){ const n=(p.writes||[]).length; B.pokeAllDoc+=n;
    if(p.frame<frames) B.pokeWinDoc+=n; }
  /* 输入流见证＝**本窗内实际喂进去的**逐帧按键字节＋窗内逐笔 pokes（★第一版把窗外 poke 也算了进来，
   * 于是 34 条带里 13 条被误报成"输入不同"——窗外那笔从来没落地过，不能当反证。分组要说"同一条观测带"，
   * 光看观测量相同不够，必须连喂进去的东西也逐帧相同，否则是观测量看不见这个差异）。 */
  B.inpKey=tape.slice(0,frames).join(",")+"|pokes="+(doc.pokes||[]).filter((p)=>p.frame<frames).map((p)=>p.frame+":"
    +(p.writes||[]).map((w)=>(Array.isArray(w)?w[0]:w.addr)+"="
      +(Array.isArray(w)?w[1]:w.value)).join(",")).join(";");
  /* 观测签名＝本件印出来的全部观测量，一格不落（漏一格就可能把两条不同的带并成一条）。 */
  B.sig=[B.frames,B.read,B.io,B.rd7,B.rd7rl,B.rd7fn,B.cls.CHR,B.cls["名表"],B.cls["调色板"],
    B.clsMis,B.pendBusy,B.first,B.last,B.clsVals.CHR.size,B.clsVals["名表"].size,
    B.clsVals["调色板"].size,B.padR[1],B.padR[2],B.s8[1],B.s8[2],B.sMax[1],B.sMax[2],
    B.outHigh[1],B.outHigh[2],B.both8Out,
    Array.from(B.high3.entries()).sort((a,b)=>a[0]-b[0]).map((e)=>e[0]+":"+e[1]).join(","),
    B.wr16,B.gapTrue,B.gapFalse,B.putCnt,B.btnNz,B.btnBits.join(" "),B.btnXfail,
    B.sig7,B.sigPad,B.btn].join("~");
  return {tag:path.basename(tapePath),B:B};
}
const RUNS=TAPES.map((t)=>probe(t));
process.stderr.write("[耗时] "+RUNS.map((r)=>r.tag+" "+r.B.secs+"s").join(" / ")+"\n");

/* ── 目标条件与覆盖表 ──────────────────────────────────────────────────────────── */
/* kind＝这一行的"零"是什么性质：obs＝扫遍了没见到（观测性零，换带可能就有）；
 * tool＝本件按既有口径根本不产这种事件（口径性零，换带也不会有，要先改口径才有得谈）。 */
const CONDS=[
  ["C1 $2007 读落名表支（0x2000<=v<=$3EFF）","add21",
    (B)=>B.cls["名表"], (B)=>B.cls["名表"]+" 笔"],
  ["C2 $2007 读落调色板支（v>=$3F00）","add21",
    (B)=>B.cls["调色板"], (B)=>B.cls["调色板"]+" 笔"],
  ["C3 移位计数 >=8 的读（浮高读 1 那一支）","add22",
    (B)=>B.s8[1]+B.s8[2], (B)=>"端口1 "+B.s8[1]+"／端口2 "+B.s8[2]+" 笔"],
  ["C4 OUT0 在决策点为 1 的读（按住不放短路那一支）","add22",
    (B)=>B.outHigh[1]+B.outHigh[2], (B)=>"端口1 "+B.outHigh[1]+"／端口2 "+B.outHigh[2]+" 笔"],
  ["C5 gap<=1 的 $4016 写（\">1 周期\"判据为假那一支）","add22",
    (B)=>B.gapFalse, (B)=>B.gapFalse+" 笔"],
  ["C6 put 周期（cycles 奇）的 $4016 写（写时不搬引脚那一支）","add22",
    (B)=>B.putCnt, (B)=>B.putCnt+" 笔"],
  ["C7 读手柄时锁存高 3 位取到第二种值","add22",
    (B)=>B.high3.size>1?B.padR[1]+B.padR[2]:0, (B)=>"取值 "+Array.from(B.high3.keys()).map((k)=>$2(k)).join(" ")],
  ["C8 端口 2 的按键格被读到按下值","add22",
    (B)=>0, (B)=>"回放工具一律只喂端口 1（frames2 不喂，见本件口径）","tool"]
];
/* 分母＝这一条结论是在多少笔同类事件上得出的；"零带"要配上分母才不是空口白话 */
const DEN={C1:(B)=>B.rd7,C2:(B)=>B.rd7,C3:(B)=>B.padR[1]+B.padR[2],C4:(B)=>B.padR[1]+B.padR[2],
  C5:(B)=>B.wr16,C6:(B)=>B.wr16,C7:(B)=>B.padR[1]+B.padR[2],C8:(B)=>0};
const DEN_TXT={C1:"笔 $2007 读",C2:"笔 $2007 读",C3:"笔手柄读",C4:"笔手柄读",C5:"笔 $4016 写",
  C6:"笔 $4016 写",C7:"笔手柄读",C8:"笔端口 2 按键读"};
const COVER=CONDS.map((c)=>{ const hits=RUNS.filter((R)=>c[2](R.B)>0);
  const key=c[0].slice(0,2);
  const fa=RUNS.filter((R)=>R.B.firstAt[key]!==undefined).map((R)=>R.B.firstAt[key]);
  return {name:c[0],from:c[1],key:key,detail:c[3],kind:c[4]||"obs",hits:hits.map((R)=>[R.tag,c[2](R.B),c[3](R.B)]),
    first:fa.length?Math.min.apply(null,fa):-1}; });

/* ── 覆盖面记账：按文件名数带会虚报覆盖面 ──────────────────────────────────────
 * 两条带只要输入流逐帧全等，它们本来就是同一条观测带——本库 34 个文件实际互异几条，
 * 必须先算出来印在脸上，否则覆盖表里"有样本 N/34"会被读成 34 条独立证人。 */
const MAP=(function(){ const g=new Map();
  for(const R of RUNS){ if(!g.has(R.B.sig)) g.set(R.B.sig,[]); g.get(R.B.sig).push(R); }
  const G=Array.from(g.values()).sort((a,b)=>(b.length-a.length)||a[0].tag.localeCompare(b[0].tag));
  const dup=G.filter((x)=>x.length>1).map((x)=>({tag:x[0].tag,m:x,
    same:x.every((R)=>R.B.inpKey===x[0].B.inpKey),
    frmSame:x.every((R)=>R.B.frames===x[0].B.frames)}));
  return {n:G.length,total:RUNS.length,dup:dup,
    inpMis:dup.filter((d)=>!d.same),frmMis:dup.filter((d)=>!d.frmSame)}; })();

/* ── 输出 ─────────────────────────────────────────────────────────────────────── */
const out=[]; const A=[]; const bad=[]; const ck=(c,mm)=>{A.push({ok:!!c,msg:mm}); if(!c)bad.push(mm);};
ck(!GFAIL.length,"[全局] 结构守卫 "+(GUARDS.length-GFAIL.length)+"/"+GUARDS.length+" 命中源码"
  +(GFAIL.length?"（实红："+GFAIL.join("；")+"）":"")+"＝源码改了而守卫不红，下面印的全是旧实现的成绩单");
ck(TAPES.length>=4,"[全局] 地图至少要扫 4 条带（实测 "+TAPES.length+" 条）＝条数这么少不配叫地图");
{ const late=COVER.filter((c)=>c.first>=N*0.9).map((c)=>c.name.slice(0,2)+" 第 "+c.first+" 帧");
  ck(!late.length,"[全局] 窗口自检：已覆盖的条件里若有首次出现落在窗口最后 10%（>="+Math.round(N*0.9)
    +" 帧）的，说明窗口太短、这张图上的\"零带\"不可信（实测 "+(late.length?late.join("；"):"无")
    +"）＝加大 --frames 重跑，别拿这张图挑带"); }
ck(RUNS.reduce((a,R)=>a+R.B.rd7,0)>0,"[全局] 全库 $2007 读合计 "+RUNS.reduce((a,R)=>a+R.B.rd7,0)
  +" 笔＝一笔都没有，C1/C2 这两行就没有任何意义，先怀疑仪器");
out.push("# P5c15 add23 · 观测带地图：add21/add22 那串\"本带没样本\"的条目，到哪条带上才有证人");
out.push("# 重跑：node tools/band_survey_pad2007.js --frames "+N+"（不带 --tape＝扫 tapes/ 全部 tape_*.json＋boottape_empty.json）");
out.push("# 量的是参照实现 boards/dd2/{memory,video,apu}.js，不是真机硬件。本件不取证、不判定、不进闸门表。");
out.push("# 带窗 "+N+" 帧＝由数据顶出来的：add21 最后一笔 $2007 读在第 2390 帧、本件看到手柄几条分支最早在第 600 帧以内；");
out.push("# 带长不足按实际帧数跑并印出来。★窗口口径限制：某条分支若要到 "+N+" 帧以后才第一次执行，本图会把它说成零带。");
out.push("# 口径＝与 add16..add22 一致：只喂 doc.frames→端口 1 与 doc.pokes，不带 doc.resets；frames2 只登记不喂。");
out.push("# ★poke 形状＝[[addr,val],…]，本件按位置取并逐笔记账（写入／越界／形状不合），doc 侧另数一份独立见证对账；");
out.push("#   按 w.addr/w.value 读这种数组形状会静默丢掉整笔 poke——add21/add22 那两件至今仍是错的，见文末登记。");
out.push("# ★覆盖面＝"+MAP.total+" 个带文件归并出 "+MAP.n+" 条互异观测带（归并依据＝观测签名相同且输入流逐帧全等，"
  +"见\"带的互异性\"一节）；下面覆盖表的 N/"+MAP.total+" 拿文件数当分母，别把它读成 "+MAP.total+" 条独立证人。");
out.push("");
out.push("[结构守卫] "+(GUARDS.length-GFAIL.length)+"/"+GUARDS.length+" 命中源码");
for(const g of GUARDS) out.push("  "+(GFAIL.indexOf(g[0])<0?"OK  ":"红  ")+g[0]);
out.push("");
out.push("[逐带扫描]（每条一台新鲜机器；$2007 三条分支＝video.js readData 的三条出口，v 在调用前取）");
for(const R of RUNS){ const B=R.B;
  out.push("  "+R.tag+"　跑 "+B.frames+" 帧（带长 "+B.tapeLen+"，softlock "+(B.softlock===null?"—":B.softlock)
    +"，frames2 "+(B.hasF2?B.hasF2+" 帧／其中按下 "+B.f2nz+" 帧":"无")+"）");
  out.push("    总线读 "+B.read+" 次／io 带 [$2000,$4017] 读 "+B.io+" 次　$2007 读 "
    +B.rd7+" 笔（三条独立计数 bus.read "+B.rd7+"＝_regLoad "+B.rd7rl+"＝ppu.readData "+B.rd7fn
    +"）分支 CHR "+B.cls.CHR+"／名表 "+B.cls["名表"]+"／调色板 "+B.cls["调色板"]
    +"　首末帧 "+(B.rd7?B.first+".."+B.last:"—")+"　读址种数 CHR "+B.clsVals.CHR.size
    +"／名表 "+B.clsVals["名表"].size+"／调色板 "+B.clsVals["调色板"].size);
  out.push("    手柄读 端口1 "+B.padR[1]+"／端口2 "+B.padR[2]+"　>=8 的读 "+B.s8[1]+"／"
    +B.s8[2]+"　最远计数 "+B.sMax[1]+"／"+B.sMax[2]+"　OUT0=1 的读 "+B.outHigh[1]+"／"+B.outHigh[2]
    +"　两者同时（计数已冻在 >=8 且 OUT0 按住）"+B.both8Out+" 笔"
    +"　锁存高 3 位取值 "+Array.from(B.high3.entries()).sort((a,b)=>a[0]-b[0]).map((e)=>$2(e[0])+" "+e[1]).join("／")
    +"（"+B.high3.size+" 种）");
  out.push("    $4016 写 "+B.wr16+"（gap>1 "+B.gapTrue+"／gap<=1 "+B.gapFalse+"／put 周期 "+B.putCnt
    +"）　按下帧 "+B.btnNz+"/"+B.frames+"（逐位 "+B.btnBits.join(" ")+"，与机器按键格不符 "
    +B.btnXfail+" 帧）　窗内 poke 写入 "+B.pokePut+"/越界 "+B.pokeOOR+"/形状不合 "+B.pokeBad
    +"（doc 里共 "+B.pokeAllDoc+" 笔写，落在窗内 "+B.pokeWinDoc+" 笔，同帧多条 "+B.pokeDupFrame+" 处）");
  for(const s of B.examples) out.push(s); }
out.push("");
/* 逐带交叉核对：下面那句"全部走三条独立计数相等的通道"必须由断言撑着，不许只印出来给人看。 */
{ const misCh=[],misSum=[],misCls=[],pendBusy=[],misBtn=[],misFrames=[];
  for(const R of RUNS){ const B=R.B;
    if(!(B.rd7===B.rd7rl&&B.rd7===B.rd7fn)) misCh.push(R.tag+" bus.read "+B.rd7+"/_regLoad "+B.rd7rl+"/readData "+B.rd7fn);
    if(B.cls.CHR+B.cls["名表"]+B.cls["调色板"]!==B.rd7) misSum.push(R.tag+" 分支 "+B.cls.CHR+"+"
      +B.cls["名表"]+"+"+B.cls["调色板"]+"≠"+B.rd7);
    if(B.clsMis) misCls.push(R.tag+" 冲突 "+B.clsMis+" 笔");
    if(B.pendBusy) pendBusy.push(R.tag+" readData 没配上 $2007 读 "+B.pendBusy+" 次");
    if(B.btnXfail) misBtn.push(R.tag+" 不符 "+B.btnXfail+" 帧");
    if(B.frames!==Math.min(N,B.tapeLen)) misFrames.push(R.tag+" 跑了 "+B.frames+" 帧≠min("+N+","+B.tapeLen+")"); }
  ck(!misCh.length,"[逐带] 每条带的 $2007 读都要有独立计数通道相等：bus.read ＝ _regLoad ＝ ppu.readData"
    +"（实测失配 "+(misCh.length?misCh.join("；"):"0 条带")+"）＝有第三条路径绕过钩子，那张分支归属表的覆盖面就不是全部");
  ck(!misSum.length,"[逐带] 每条带的三分支笔数求和必须等于它的 $2007 读笔数（实测失配 "
    +(misSum.length?misSum.join("；"):"0 条带")+"）＝分类漏了一条出口");
  ck(!misCls.length,"[逐带] bus.read 现场算的分支必须与 readData 调用前现场算的分支逐笔一致（实测冲突 "
    +(misCls.length?misCls.join("；"):"0 笔")+"）＝分类取的 v 不是 readData 真正用的那个 v");
  ck(!pendBusy.length,"[逐带] 每次 ppu.readData 都要配得上一笔 $2007 总线读（实测没配上 "
    +(pendBusy.length?pendBusy.join("；"):"0 次")+"）＝有人不走 $2007 也在调 readData，本件的分支归属口径不成立");
  ck(!misBtn.length,"[逐带] 按下帧数这笔账每条带都要与机器自己的按键格逐帧相等（实测不符 "
    +(misBtn.length?misBtn.join("；"):"0 条带")+"）＝按键流的分母没记账（add22 第一版就栽在这儿）");
  ck(!misFrames.length,"[逐带] 每条带都要跑满 min(--frames,带长) 帧（实测 "+(misFrames.length?misFrames.join("；"):"无")
    +"）＝有带没跑满，图上那些\"零带\"就只是\"没跑到\"");
  const eqBoth=RUNS.filter((R)=>R.B.both8Out>0&&R.B.both8Out===R.B.s8[1]+R.B.s8[2]
    &&R.B.both8Out===R.B.outHigh[1]+R.B.outHigh[2]);
  out.push("[C3 与 C4 是不是同一条缺口] 全库 "+RUNS.length+" 条带里有 "+eqBoth.length
    +" 条带\"计数 >=8 的读\"与\"OUT0 按住的读\"**逐笔是同一批**（联合计数与两条边际三者相等）"
    +"　⇒ 短路那句 return 把计数冻在 >=8 上，这两条不是两个独立缺口");
  out.push("");}
{ const allW=RUNS.reduce((a,R)=>a+R.B.pokeAllDoc,0), winD=RUNS.reduce((a,R)=>a+R.B.pokeWinDoc,0),
    win=RUNS.reduce((a,R)=>a+R.B.pokeWin,0), put=RUNS.reduce((a,R)=>a+R.B.pokePut,0),
    oor=RUNS.reduce((a,R)=>a+R.B.pokeOOR,0), bad=RUNS.reduce((a,R)=>a+R.B.pokeBad,0);
  out.push("[poke 喂入对账] 全库 "+RUNS.length+" 条带的 doc.pokes 共 "+allW+" 笔写，落在本窗内 "+winD
    +" 笔；本件实际经过喂入点 "+win+" 笔＝写入 "+put+"＋越界 "+oor+"＋形状不合 "+bad
    +"　★形状＝[[addr,val],…]，按位置取才吃得进");
  out.push("[旧件已知缺陷登记] poke 按 w.addr/w.value 取会静默丢（本库全部 poke 都是数组形状）："
    +POKEBUG.join("；")+"　＝只登记不判定，旧件哈希已锁进清单，勘误要另做更正件，不偷偷改旧件");
  out.push(""); }
out.push("[带的互异性＝覆盖面记账] "+MAP.total+" 个带文件按\"本件量到的全部观测量\"归并成 "+MAP.n
  +" 条互异观测带"+(MAP.n<MAP.total?" ⇒ ★本图真正的覆盖面是 "+MAP.n+" 条，不是 "+MAP.total+" 条（同组成员互为冗余证人）"
    :"（每个文件各自一条：本库在这个窗内没有互为冗余的观测带）"));
for(const d of MAP.dup){ const bad=MAP.inpMis.indexOf(d)>=0;
  out.push("      "+d.m.length+" 个文件同签名："+d.m.map((R)=>R.tag).join("＝")
    +"　组内喂入的输入流（窗内逐帧按键＋窗内 poke）"+(bad?"★有差异＝不许归并":"逐帧全等")); }
out.push("      其余 "+(MAP.n-MAP.dup.length)+" 条观测带各由 1 个文件独占（签名互不相同）");
out.push("");
ck(!MAP.inpMis.length,"[覆盖面] 归进同一组的带，窗内实际喂入的输入流（逐帧按键字节＋窗内 poke）必须逐帧全等（实测失配 "
  +(MAP.inpMis.length?MAP.inpMis.map((d)=>d.tag+"组").join("；"):"0 组")
  +"）＝输入不同却观测量全同，说明本件的观测量看不见这个差异，归并起来就是虚报覆盖面");
ck(!MAP.frmMis.length,"[覆盖面] 归进同一组的带实跑帧数必须相同（实测 "
  +(MAP.frmMis.length?MAP.frmMis.map((d)=>d.tag+"组").join("；"):"无失配")
  +"）＝帧数不同却观测量相同，只能说明窗口把它们截到一样长，不能算同一条观测带");
{ const pkMis=[],pkDup=[];
  for(const R of RUNS){ const B=R.B;
    if(!(B.pokeWin===B.pokeWinDoc&&B.pokeWin===B.pokePut+B.pokeOOR+B.pokeBad)) pkMis.push(R.tag
      +" 窗内 doc "+B.pokeWinDoc+"≠经过 "+B.pokeWin+"（写入 "+B.pokePut+"＋越界 "+B.pokeOOR+"＋形状不合 "+B.pokeBad+"）");
    if(B.pokeDupFrame) pkDup.push(R.tag+" "+B.pokeDupFrame+" 处"); }
  ck(!pkMis.length,"[逐带] 每条带窗内的 poke 必须逐笔到账：doc 侧独立数出来的笔数＝经过喂入点的笔数＝写入＋越界＋形状不合"
    +"（实测失配 "+(pkMis.length?pkMis.join("；"):"0 条带")+"）＝ poke 被静默丢掉（旧件按 w.addr/w.value 读 [[addr,val]] 犯的正是这条）");
  ck(!pkDup.length,"[逐带] 同一条带同一帧挂多笔 poke 必须已按列表累积（实测 "+(pkDup.length?pkDup.join("；"):"0 处")
    +"）＝Map 用帧号当键会互相覆盖，后一笔吃掉前一笔"); }
out.push("");
out.push("[条件 ↔ 带 覆盖表]（★本件唯一的用途＝下一批能指名道姓挑带；\"零带\"不等于\"不存在\"，也不等于\"已证\"）");
out.push("  ★每一行都是**事件样本**口径＝必要条件而不是充分条件——add22 已经量过 C6 这一类：事件本身有成千上万笔，"
  +"可把那条通道改成常数却改不出一个读回值。本表只能说\"这条带上这条分支真被执行过，值得拿去做反事实\"。");
for(const c of COVER){
  out.push("  ▸ "+c.name+"　（缺样本登记来自 "+c.from+"）");
  if(c.hits.length){
    c.hits.sort((a,b)=>b[1]-a[1]);
    const den=RUNS.reduce((a,R)=>a+DEN[c.key](R.B),0);
    let t="      有样本 "+c.hits.length+"/"+RUNS.length+" 条带（分母＝全库 "+den+" "+DEN_TXT[c.key]
      +"），最早出现在第 "+c.first+" 帧：";
    t+=c.hits.slice(0,10).map((h)=>h[0]+" "+h[2]).join("　");
    if(c.hits.length>10) t+="　…另 "+(c.hits.length-10)+" 条";
    out.push(t);
  }else{
    const den=RUNS.reduce((a,R)=>a+DEN[c.key](R.B),0);
    let t="      全库 "+RUNS.length+" 条带**零带**有样本＝"+den+" "+DEN_TXT[c.key]+"里 0 笔命中这一支";
    if(c.kind==="tool") t+="　★**口径性零**：本件按既有口径根本不产这种事件，换带也不会有，先改口径再谈取证";
    else t+="　★观测性零：这些带在这个窗口里真没执行过那一条分支";
    out.push(t);
  }
}
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
out.push(bad.length?("本件 FAIL："+bad.length+" 条断言红")
  :"本件 PASS：扫了 "+MAP.total+" 个带文件（归并出 "+MAP.n+" 条互异观测带，组内输入流逐帧全等）共 "+RUNS.reduce((a,R)=>a+R.B.frames,0)+" 帧，$2007 读 "
    +RUNS.reduce((a,R)=>a+R.B.rd7,0)+" 笔全部走三条独立计数相等的通道，分支归属与 readData 的现场判据零冲突；"
    +"八项目标条件逐条给了\"哪几条带有证人／全库零带\"，零带的项目一条也没被省略。");
const TXT=out.join("\n")+"\n";
const BADFMT=TXT.match(/\$\$|undefined|NaN|\[object/g);
if(BADFMT){ process.stdout.write(TXT+"格式自检 FAIL：读数里出现 "+BADFMT.slice(0,6).join(",")+"\n"); process.exit(2); }
process.stdout.write(TXT);
process.exit(bad.length?1:0);
