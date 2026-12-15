"use strict";
/* P5b102 $9B 数组读数探针（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 *  sabotage 区零改动零阶段）
 *
 * 一条问题：领域线 D-9 挂账「$9B 在 fuzz_long／advL4 是否曾非零」无读数。本批一次答完三带：
 *   $9B..$A1（$9B,x 槽 0..6＝Y 坐标高字节的数组，idiom 多处引用）——
 *   a) 每槽带内出现过哪些值，非零读数的帧区间；
 *   b) 每笔写入由哪条指令写、写多少、给哪个槽（口径＝p101 [W] 一字未动）；
 *   c) 帧末状态变化采样（含 pokes 效果：pokes 不经 bus.write，帧末采样是互补腿）。
 * 驱动／resolveAt／出件结构抄 p101_bf_stream.js；观察窗换 $009B..$00A1。
 * 自检（不跑机器）：全 ROM 字节枚举 $9B 操作数形态＝资料项（p101 同款教训：非 $9B 基础数
 *   如 `sta $92,x` 折不进本表，闭合靠动态两腿）；命中数钉死，漂移即红。
 * 用法: node tools/p102_9b_stream.js --selfcheck
 *       node tools/p102_9b_stream.js --tape tape_play1 --frames 6000 --out /tmp/p102/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── 资料项：$9B 操作数写形态字节枚举（同 p101 表，操作数换 $9B）───────────── */
const PAT=[[0x85,"z"],[0x95,"X"],[0x84,"z"],[0x94,"X"],[0x86,"z"],[0x96,"X"],
  [0x8d,"a",0],[0x9d,"A",0],[0x99,"aB",0],[0x8c,"a",0],[0x9c,"a",0],[0x8e,"a",0],[0x9e,"a",0],
  [0xe6,"zrmw"],[0xc6,"zrmw"],[0x06,"zrmw"],[0x46,"zrmw"],[0x26,"zrmw"],[0x66,"zrmw"],
  [0xf6,"Xrmw"],[0xd6,"Xrmw"],[0x16,"Xrmw"],[0x56,"Xrmw"],[0x36,"Xrmw"],[0x76,"Xrmw"],
  [0xee,"armw",0],[0xce,"armw",0],[0x0e,"armw",0],[0x4e,"armw",0],[0x2e,"armw",0],[0x6e,"armw",0]];
function scanHits(){ const s=new Set();
  for(const [op,,hi2] of PAT){ const want=hi2===0?[op,0x9b,0x00]:[op,0x9b];
    for(let q=0;q<P.length-want.length;q++){ if(want.every((b,k)=>P[q+k]===b)) s.add(hex5(q)); } }
  return [...s].sort(); }
const CAND_STATIC=scanHits();
if(CAND_STATIC.length!==31) throw new Error("静态字节枚举命中数="+CAND_STATIC.length+" ≠ 31＝ROM 变了（资料项漂移也要看见）");
if(SELF){ console.log("PASS 静态自检：写形态 "+PAT.length+" 种全 ROM 字节枚举＝资料项 "+CAND_STATIC.length+" 址（仅资料项，非写手名册）");
  console.log("  candStatic="+CAND_STATIC.join(",")); process.exit(0); }
/* ── 机器（驱动口径抄 p101，一字未动）────────────────────────────────────── */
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
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
/* ── [W] 写事件通道（resolveAt 口径抄 p101，一字未动）────────────────────── */
const WLO=0x009b, WHI=0x00a1;
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; } return null; };
let frame=0,seq=0,wN=0,wNa=0,pokeHit=0;
const EV=[];
const push=(o)=>{ o.i=++seq; EV.push(o); };
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=WLO&&addr<=WHI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      wN++; if(!r)wNa++;
      push({t:"w",f:frame,cell:hex4(addr),slot:addr-WLO,pre:m[addr]&0xff,post:value&0xff,
        ip:r?hex5(r.ip):null,mn:r?r.mn:null,md:r?r.md:null,txt:r?r.txt:null,
        pc:hex4(cpu.pc),ph:hex5(ph),a:cpu.a&0xff,x:cpu.x&0xff,y:cpu.y&0xff}); }
    return owr(addr,value); }; }
/* 帧末采样：值向量变化才落一行（含 pokes 效果；复位后首行 f=-1）────────────── */
const readVec=()=>Array.from({length:7},(_,q)=>m[WLO+q]&0xff);
let lastVec=null;
const sample=(f)=>{ const v=readVec();
  if(!lastVec||v.some((b,k)=>b!==lastVec[k])) push({t:"s",f,vec:v});
  lastVec=v; };
sample(-1);
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk){ for(const [a,v] of pk){ m[a]=v;
      if(a>=WLO&&a<=WHI) pokeHit++; } }
  ours.frame();
  sample(frame); }
/* ── 汇总＋出件 ── */
const sLines=EV.filter((e)=>e.t==="s");
const sum={t:"sum",budget,framesRun:frame,wWrites:wN,wNa,pokeHit,
  byCell:Array.from({length:7},(_,q)=>EV.filter((e)=>e.t==="w"&&e.slot===q).length),
  finalCells:readVec(),
  perSlot:Array.from({length:7},(_,q)=>{ const seen=new Map();
    let nzFrames=0,first=null,last=null;
    for(const e of sLines){ const v=e.vec[q];
      seen.set(v,(seen.get(v)||0)+1);
      if(v!==0){ nzFrames++; if(first===null)first=e.f; last=e.f; } }
    return {slot:q,valuesSeen:[...seen.keys()].sort((a,b)=>a-b),
      frameEndNonzero:nzFrames,firstNzFrame:first,lastNzFrame:last}; }),
  byIp:EV.reduce((o,e)=>{ if(e.t!=="w")return o; o[e.ip||"na"]=(o[e.ip||"na"]||0)+1; return o; },{})};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-9b-stream/v1",tape:TAPE,srcSha,
  budget,fullFrames:full,wRange:[hex4(WLO),hex4(WHI)],
  wCaliber:"写通道＝bus.write 观察 $009B..$00A1（$9B,x 槽 0..6），写指令起始址＝post-PC 回看 1..4 字节复算 ea；"
    +"pokes 走 m[a]=v 不经写通道（pokeHit 单计）；采样通道＝帧末值向量变化才落行（含 pokes 效果），f=-1＝复位后首采样",
  candStatic:CAND_STATIC}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 写="+wN+"(na="+wNa+") pokes命中窗="+pokeHit
  +" 采样行="+sLines.length+" 末态="+JSON.stringify(sum.finalCells));
for(const s of sum.perSlot) console.log("  slot"+s.slot+" 值集="+JSON.stringify(s.valuesSeen)
  +" 帧末非零帧数="+s.frameEndNonzero+" 区间=["+s.firstNzFrame+","+s.lastNzFrame+"]");
