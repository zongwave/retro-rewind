"use strict";
/* P5b111 现产流：手柄锁存字节 `$E0` 的写面＋bit4 生命周期原料（纯取证·零规则落地：
 *   不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
 *   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage）。
 * 一条问题：调度层唯一有干预证据的输入位（P5b12 `$E0` bit4＝快慢道翻转充要输入）的**上游**——
 *   「谁写 $E0、写进去的值由什么决定、bit4 在哪些站上翻」。
 * 通道：
 *   [W] 落点=$00E0 的每笔总线写：指令起始反解（回看 1..4，含间接形态）＋chan 归类
 *       （own＝基址 $e0 本体／alias＝基址非 $e0 落进本格／indirect／poke／unres）＋逐站值模型预测；
 *   [R] $4016/$4017 每笔总线读（serial 位＋口）；
 *   [S] $4016 每笔总线写（strobe 线电平）；
 *   [C] $4016 装载环体入口 ph 执行计数（编译钩，与 [R] 互锁用）。
 * 值模型（SRC）逐站逐字节自检；bit4 翻转在通道件侧现算（流只带 pre/v）。
 * 喂口径＝p85/p84 同款：doc.frames→端口 1＋doc.pokes（形态 [[a,v],…]）。
 * 用法: node tools/p111_e0_stream.js --selfcheck
 *       node tools/p111_e0_stream.js --tape tape_play1 --frames 6000 --out /tmp/p111/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const SELF=MV("--selfcheck");
if(SELF&&MV("--tape")) throw new Error("--selfcheck 与 --tape 互斥");
if(!SELF&&(!MV("--tape")||!MV("--frames")||!MV("--out"))) throw new Error("必须给 --tape --frames --out");
const N=SELF?1:parseInt(arg("--frames"),10);
const TAPE=arg("--tape","tape_play1");
const hex5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const SS=require("./selector_static.js");
const P=SS.P;
/* ── 挂点由 ROM 现场推导（G6）：从 read_pad_bits 段首线性走一遍，逐条对形态 ── */
const decAt=(ph)=>{ try{const d=SS.dec(ph); if(!d||!(d.len>0)) return null; return d;}catch(e){return null;} };
function walkEntry(entry,pairs){ let a=entry;
  for(const want of pairs){ const d=decAt(a);
    if(!d) throw new Error("段走不动 "+hex5(a));
    for(const k of Object.keys(want)) if(d[k]!==want[k]) throw new Error(hex5(a)+" 实为 "+d.text+"，期望含 "+JSON.stringify(want));
    a+=d.len; }
  return a; }
const LOOP=0x1fdfc;
/* 环体十二步（ROM 现算逐条核）：lda $4016 / lsr / rol $e0 / lsr / rol $4 /
 *   lda $4017 / lsr / rol $e1 / lsr / rol $5 / dex / bne 回环
 * 注：第二次 lsr 是对同一个读出值再右移——rol $4 吃的是读值的 bit1，不是下一个 serial 位。 */
let a=LOOP; const ROL={};
{ const d=decAt(a);
  if(!d||d.mn!=="lda"||d.md!=="a"||d.abs!==0x4016) throw new Error("环体入口 "+hex5(LOOP)+" 不是 lda $4016，实为 "+(d&&d.text));
  a+=d.len; }
const BODY=[["lsr"],["rol","z",0x00e0],["lsr"],["rol","z",0x0004],
            ["lda","a",0x4017],["lsr"],["rol","z",0x00e1],["lsr"],["rol","z",0x0005]];
for(const want of BODY){ const d=decAt(a);
  if(!d) throw new Error("环体走不动 "+hex5(a));
  if(d.mn!==want[0]) throw new Error(hex5(a)+" 期望 "+want[0]+"，实为 "+d.text);
  if(want.length>1){ if(d.md!==want[1]) throw new Error(hex5(a)+" 寻址应为 "+want[1]+"，实为 "+d.text);
    const ea=(d.md==="a")?d.abs:d.zp;
    if(ea!==want[2]) throw new Error(hex5(a)+" 操作数应为 $"+want[2].toString(16)+"，实为 "+d.text); }
  if(want[0]==="rol"&&want[2]===0x00e0) ROL.ph=a;
  a+=d.len; }
{ const d=decAt(a); if(!d||d.mn!=="dex") throw new Error("环体缺 dex，实为 "+(d&&d.text)); a+=d.len;
  const b=decAt(a); if(!b||b.mn!=="bne"||b.target!==LOOP) throw new Error("环体回边不是 bne→"+hex5(LOOP)); }
/* 锁存脉冲段 $FDF0：ldx $e5 / stx $4016（拉高）/ dex / stx $4016（落下）/ ldx #$8 落穿环体
 * 勘正：写 $4016 的是 stx（X＝$m E5 值与其 −1），不是 sta。 */
const STROBE=[];
{ let q=0x1fdf0;
  while(q<LOOP){ const d=decAt(q); if(!d) throw new Error("锁存段走不动 "+hex5(q));
    if(d.md==="a"&&d.abs===0x4016){
      if(d.mn!=="sta"&&d.mn!=="stx") throw new Error("锁存段 $4016 写形态反常 "+d.text);
      STROBE.push(q); }
    q+=d.len; }
  if(STROBE.length!==2) throw new Error("锁存段 $4016 写指令数="+STROBE.length+"，期望 2"); }
/* 合并站 $FE12：lda $4 / ora $e0 / sta $e0（值＝$04|$E0；序与旧记相反，按 ROM 现算） */
const MERGE=walkEntry(0x1fe12,[{mn:"lda",md:"z",zp:0x0004},{mn:"ora",md:"z",zp:0x00e0},{mn:"sta",md:"z",zp:0x00e0}])-2;
/* 消抖拷贝环 $FD93：lda $e0,X / tay / eor $e2,X / and $e0,X / sta $e0,X（站尾） */
const RING=walkEntry(0x1fd93,[{mn:"lda",md:"X",zp:0x00e0},{mn:"tay"},{mn:"eor"},{mn:"and",md:"X",zp:0x00e0},{mn:"sta",md:"X",zp:0x00e0}])-2;
/* 消抖死支 $FDDE 族：and $e0,X / sta $e0,X */
const DEAD=(()=>{ let q=0x1fdd4;
  while(q<0x1fe00){ const d=decAt(q); if(!d) throw new Error("死支段走不动 "+hex5(q));
    if(d.mn==="sta"&&d.md==="X"&&d.zp===0x00e0) return q;
    q+=d.len; }
  throw new Error("死支段无 sta $e0,X"); })();
/* 别名站 ph$1F675：清 $00DC..$00E3 八字节——X=4 那圈落进 $E0（chan=alias）
 * 形态由 ROM 现场推导：ldx #$7 / lda #$0 / sta $00DC,X / dex / bpl 回环 */
const CLEAR=(()=>{ let q=0x1f675; const hd=[];
  for(const want of [{mn:"ldx",md:"i"},{mn:"lda",md:"i"}]){ const d=decAt(q);
    if(!d||d.mn!==want.mn||d.md!==want.md) throw new Error("清块环头部反常 "+hex5(q)+" 实为 "+(d&&d.text));
    hd.push(d); q+=d.len; }
  const w=decAt(q);
  if(!w||w.mn!=="sta"||w.md!=="A"||w.abs!==0x00dc) throw new Error("清块环写手反常 "+hex5(q)+" 实为 "+(w&&w.text));
  let q2=q+w.len;
  for(const want of [{mn:"dex"},{mn:"bpl"}]){ const d=decAt(q2);
    if(!d||d.mn!==want.mn) throw new Error("清块环尾部反常 "+hex5(q2)+" 实为 "+(d&&d.text)); q2+=d.len; }
  return {ph:q,x0:hd[0].imm,val:hd[1].imm}; })();
const SRC={};
SRC[ROL.ph]={kind:"rolPad",port:1};
SRC[MERGE]={kind:"oraMerge",zp:0x0004};
SRC[RING]={kind:"debRing",rb:0x00e2};
SRC[DEAD]={kind:"debRing",rb:0x00dc};
if(!MV("--mv-noself")) console.log("站名册现推导：ROL="+hex5(ROL.ph)+" MERGE="+hex5(MERGE)+" RING="+hex5(RING)+" DEAD="+hex5(DEAD));
if(SELF){ console.log("PASS 自检：环体十二步＋锁存段双写(stx)＋合并三拍(lda $4/ora $e0)＋消抖五拍全部现推导成立；锁存 "+STROBE.map(hex5).join("+")+"；名册 4 站"); process.exit(0); }
/* ── 机器（p85 同款装配）────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const E0=0x00e0;
let frame=0, ic=0;
const oeBase=cpu.onEnd; cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
const logs=[]; let seq=0;
const ev={W:0,R:0,S:0,C:0};
/* ── [W] 反解：写时刻回看 1..4 找写指令起始（含间接形态；p85 口径）─────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const IND=new Set(["J","K"]);
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=decAt(ip);
    if(!d||d.len<=0||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff], ptr=lo|(hi<<8);
      ea=d.md==="J"?((ptr+y)&0xffff):((ptr+x)&0xffff); }
    if(ea!==addr) return null;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const idx=(d.md==="X"||d.md==="Z"||d.md==="A")?"X":(d.md==="Y"||d.md==="B")?"Y":(IND.has(d.md)?"IND":"");
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,idx,ind:IND.has(d.md)}; };
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
let lastPadBit1=null, lastPadBit2=null, unres=0, sUnres=0, predN=0, predBad=0, pokeN=0, pendW=null;
const unknown=[], roster={}, flipRoster={};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const ow=bus.write.bind(bus), or_=bus.read.bind(bus);
bus.read=function(addr){ const v=or_(addr);
  if(addr===0x4016||addr===0x4017){ if(addr===0x4016) lastPadBit1=v&1; else lastPadBit2=v&1;
    logs.push({s:seq++,t:"R",f:frame,ic,port:addr===0x4016?1:2,bit:v&1,rv:v}); ev.R++; }
  return v; };
bus.write=function(addr,value){
  if(addr===0x4016){ const ph2=cpu.physOf(cpu.pc), rs=resolveAt(ph2,0x4016,cpu.x,cpu.y);
    logs.push({s:seq++,t:"S",f:frame,ic,v:value&1,rv:value,pc:hex5(ph2),
      ip:rs?hex5(rs.ip):null,txt:rs?rs.txt:"(未反解)",x:cpu.x}); ev.S++;
    if(!rs) sUnres++;
    return ow(addr,value); }
  if(addr!==E0) return ow(addr,value);
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null, inR=ip!==null&&SRC[ip]!==undefined;
  const chan=!r?"unres":(r.ind?"indirect":(r.base===E0?"own":"alias"));
  if(!r) unres++;
  const ipS=ip===null?null:hex5(ip);
  const model=ip!==null&&SRC[ip]!==undefined?SRC[ip].kind:null;
  /* 6502 RMW 真实总线上是"读→原值回写→写新值"两笔写：同一 (ic,ip) 的第二笔才是生效值。
   * 判据只认观测到的重复，不预设助记符。 */
  const dup=pendW!==null&&pendW.ic===ic&&pendW.ip===ipS&&pendW.f===frame;
  if(dup){ pendW.phase="dummy"; }
  logs.push({s:seq++,t:"W",f:frame,ic,pre:m[E0],v:value,chan,model,pc:hex5(ph),
    ip:ipS,txt:r?r.txt:"(未反解)",idx:r?r.idx:"",phase:"final",
    x:cpu.x,y:cpu.y,a:cpu.a,s4:m[0x0004],
    srx:m[(0x00e2+cpu.x)&0xff],sdc:m[(0x00dc+cpu.x)&0xff],pad:lastPadBit1,
    flip4:((m[E0]^value)&0x10)?1:0});
  ev.W++;
  const rec=logs[logs.length-1]; pendW=rec;
  bump(roster,(ipS===null?"(未反解)":ipS)+" "+(r?r.txt:"?")+" @"+(ip!==null?((SS.routineAt(ip)||{}).name||"?"):"?")+" ["+chan+"]");
  if(((m[E0]^value)&0x10)) bump(flipRoster,(ipS===null?"(未反解)":ipS)+" ["+chan+"]");
  return ow(addr,value); };
/* [C] 环体入口执行计数（与 [R] 口 1 互锁：lda $4016 每圈一次）*/
{ const orig=cpu.compiled[LOOP];
  if(!orig) throw new Error("环体入口没有编译壳 "+hex5(LOOP));
  cpu.compiled[LOOP]=(c)=>{ logs.push({s:seq++,t:"C",f:frame,ic}); ev.C++; orig(c); }; }
/* ── 主循环（喂口径＝p85 同款）──────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){
    if(a===E0){ logs.push({s:seq++,t:"W",f,ic,pre:m[E0],v,chan:"poke",model:null,pc:"poke",ip:"poke",txt:"poke",idx:"",phase:"final",flip4:((m[E0]^v)&0x10)?1:0});
      ev.W++; pokeN++; bump(roster,"poke [poke]"); }
    m[a]=v; }
  ours.frame(); }
/* ── 落盘（事件行 sha 钉确定性）：值模型只判 final 笔；每指令计数另算 ── */
const SRCB={}; for(const k of Object.keys(SRC)) SRCB[hex5(parseInt(k,10))]=SRC[k];
const rosterI={};
for(let i=0;i<logs.length;i++){ const e=logs[i];
  if(e.t!=="W"||e.chan==="poke") continue;
  const nx=logs[i+1];
  if(nx&&nx.t==="W"&&nx.ic===e.ic&&nx.ip===e.ip&&nx.f===e.f) e.phase="dummy";
  if(e.phase==="final") bump(rosterI,(e.ip===null?"(未反解)":e.ip)+" "+e.txt+" @"+(e.ip!==null?((SS.routineAt(parseInt(e.ip.slice(3),16))||{}).name||"?"):"?")+" ["+e.chan+"]");
  const S=e.ip!==null?SRCB[e.ip]:null; if(!S||e.phase!=="final") continue;
  let pred=null;
  if(S.kind==="rolPad") pred=(e.pad===null)?null:(((e.pre<<1)|e.pad)&0xff);
  else if(S.kind==="oraMerge") pred=e.pre|e.s4;
  else if(S.kind==="debRing") pred=e.pre&(e.pre^(S.rb===0x00e2?e.srx:e.sdc));
  predN++; e.pred=pred; if(pred!==null&&pred!==e.v) predBad++; }
const h=crypto.createHash("sha256");
for(const e of logs) if(e.t!=="meta") h.update(JSON.stringify(e)+"\n");
const meta={t:"meta",schema:"dd2-e0-stream/v1",tape:TAPE,frames:N,e0:hex5(0x00e0),
  clear:{alias:hex5(CLEAR.ph),x0:CLEAR.x0,val:CLEAR.val},
  sites:{rol:hex5(ROL.ph),merge:hex5(MERGE),ring:hex5(RING),dead:hex5(DEAD),loop:hex5(LOOP),strobe:STROBE.map(hex5).join("+")},
  romMd5:crypto.createHash("md5").update(require("./rom_image.js").readRom([])).digest("hex")};
const sum={t:"sum",ev:logs.length,W:ev.W,R:ev.R,S:ev.S,C:ev.C,pokeN,unres,sUnres,predN,predBad,
  unknownN:unknown.length,evSha:h.digest("hex").slice(0,16),
  roster,rosterI,flipRoster,unknown:unknown.slice(0,20)};
const OUT=arg("--out","/tmp/p111_e0.jsonl");
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify(meta)].concat(logs.map((e)=>JSON.stringify(e))).concat([JSON.stringify(sum)]).join("\n")+"\n");
console.log("PASS "+TAPE+" W="+ev.W+" R="+ev.R+" S="+ev.S+" C="+ev.C+" evSha="+sum.evSha
  +" unknown="+unknown.length+" predBad="+predBad+" unres="+unres);
console.log("  ── 按写事件（含 RMW 回写笔）──");
for(const [k,v] of Object.entries(roster).sort((a,b)=>b[1]-a[1])) console.log("  "+String(v).padStart(6)+"  "+k);
console.log("  ── 按生效指令（final 笔）──");
for(const [k,v] of Object.entries(rosterI).sort((a,b)=>b[1]-a[1])) console.log("  "+String(v).padStart(6)+"  "+k);
