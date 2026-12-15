"use strict";
/* P5b106 $C1 双身份·宽窗双向现产流（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 零改动零阶段）
 *
 * 一条问题：$c1,X 形态（写手 ph$19049/1904b、读者 15+ 站）观测带内 X 恒 ∈{0,1}，恰好落
 *   $BF 数组的槽 2..3。它到底是「$BF 数组换 -2 下标」还是「独立 2 格数组恰好压在槽 2..3 上」？
 *   p101/p104 的窗口 $BF..$C5 看不见 $C6/$C7——若 $c1,X 真是 7 格数组的折算视图，循环扫到
 *   槽 4..6 之外时该出现 X≥5 的访问；若是别家变量，$C6/$C7 应有别的主顾。本件把窗口放宽到
 *   $BF..$CF，读写双向现产，让 $C6..$CF 的每一笔访问（若有）落到名册。
 * 读腿＝bus.read 封装（口径抄 p104 流，一字未动，仅窗口放宽）：取指/助读常量 cv!==undefined 跳过；
 *   归属＝post-PC 回看 1..4 字节＋按本机地址段读序列逐笔对号；角色三名 data/ptr/dummy 同 p104。
 * 写腿＝bus.write 封装（口径抄 p101 流，一字未动，仅窗口放宽）：post-PC 回看复算 ea，WR 含 rmw。
 *   pokes 走 m[a]=v 不经两通道（同 p101/p104 口径）。
 * 用法: node tools/p106_c1_wide_stream.js --selfcheck
 *       node tools/p106_c1_wide_stream.js --tape tape_play1 --frames 6000 --out /tmp/p106/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
const ST_WR=new Set(["sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec",
  "asl","lsr","rol","ror","arr","alr"]);
const ST_ONLY=new Set(["sta","stx","sty","sax","sha"]);
/* 读序列（来源＝core/cpu/mos6502.js ea() 84-104 行＋tools/compile_prg.js eaCode() 43-64 行；口径抄 p104）*/
const readSeq=(d,x,y,m)=>{
  const store=ST_WR.has(d.mn);
  const zp=d.zp!==undefined?d.zp&0xff:0, abs=d.abs!==undefined?d.abs&0xffff:0;
  const ptrR=(p)=>[{a:p&0xffff,role:"ptr"},{a:(p&0xff00)|((p+1)&0xff),role:"ptr"}];
  const D=(a)=>store&&ST_ONLY.has(d.mn)?[]:[{a,role:"data"}];
  switch(d.md){
    case "z": return D(zp);
    case "X": return [{a:zp,role:"dummy"}].concat(D((zp+x)&0xff));
    case "Y": return [{a:zp,role:"dummy"}].concat(D((zp+y)&0xff));
    case "a": return d.mn==="jmpi"? ptrR(abs) : D(abs);
    case "A": case "B": { const base=abs, ea=(base+(d.md==="A"?x:y))&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[]; if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    case "I": { const ep=(zp+x)&0xff, ea=m[ep]|(m[(ep+1)&0xff]<<8);
      return [{a:zp,role:"dummy"},{a:ep,role:"ptr"},{a:(ep+1)&0xff,role:"ptr"}].concat(D(ea)); }
    case "J": { const base=m[zp]|(m[(zp+1)&0xff]<<8), ea=(base+y)&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[{a:zp,role:"ptr"},{a:(zp+1)&0xff,role:"ptr"}];
      if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    default: return []; } };
const MEM_MD=new Set(["z","X","Y","a","A","B","I","J"]);
/* 写形态（抄 p101 流 WR＋eaOf）*/
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
if(SELF){ const RD=[0x04a65,0x081ff,0x0afc4,0x0b01b,0x0d963,0x1e923];
  for(const a of RD){ const d=SS.dec(a);
    if(!d||d.mn!=="ldy") throw new Error("RD 址 ph$"+a.toString(16)+" 实为 "+(d?d.mn:"解不动")); }
  const dummy=new Uint8Array(0x10000); dummy[0xc0]=0x00; dummy[0xc1]=0x12;
  const s1=readSeq(SS.dec(0x1e923),2,0,dummy);
  if(!(s1[0].a===0xbf&&s1[0].role==="dummy"&&s1[1].a===0xc1)) throw new Error("zp,X 序列口径漂移");
  const c1=SS.dec(0x121e5);
  if(!(c1&&c1.mn==="lda"&&c1.md==="X"&&(c1.zp&0xff)===0xc1)) throw new Error("ph$121e5 应＝lda $c1,X，实＝"+(c1?c1.text:"解不动"));
  const w1=SS.dec(0x19049), w2=SS.dec(0x1904b);
  if(!(w1&&w1.mn==="sta"&&w1.md==="X"&&(w1.zp&0xff)===0xc1)) throw new Error("ph$19049 应＝sta $c1,X，实＝"+(w1?w1.text:"解不动"));
  if(!(w2&&w2.mn==="sta"&&w2.md==="X"&&(w2.zp&0xff)===0xc2)) throw new Error("ph$1904b 应＝sta $c2,X，实＝"+(w2?w2.text:"解不动"));
  console.log("PASS 静态自检：RD 排除表 6 址仍 ldy；zp,X 读序列口径不漂移；$c1,X 家族两写站＋一代表读者解码在册（lda/sta $c1,X·sta $c2,X）");
  process.exit(0); }
/* ── 机器（驱动口径抄 p101/p104，一字未动）── */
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
const WLO=0x00bf, WHI=0x00cf, NCELL=WHI-WLO+1;
let frame=0,seq=0,rN=0,rNa=0,wN=0,wNa=0,fetchSkip=0;
const nRole={data:0,dummy:0,ptr:0};
const PROG=new Map();
const EV=[];
{ const orr=bus.read.bind(bus);
  bus.read=function(addr,cv){ const v=orr(addr,cv);
    if(addr>=WLO&&addr<=WHI){
      if(cv!==undefined){ fetchSkip++; return v; }
      const ph=cpu.physOf(cpu.pc);
      let hit=null;
      for(let l=1;l<=4&&!hit;l++){ const ip=ph-l; if(ip<0)continue;
        const d=SS.dec(ip); if(!d||d.len!==l||!MEM_MD.has(d.md))continue;
        const L=readSeq(d,cpu.x,cpu.y,m); if(!L.length)continue;
        const key=frame+"|"+ip+"|"+cpu.pc+"|"+cpu.x+"|"+cpu.y;
        let k=PROG.get(key)||0;
        if(k<L.length&&L[k].a===addr){ /* 续上一轮 */ }
        else { k=0; if(!(L[0].a===addr)) continue; }
        PROG.set(key,k+1);
        hit={ip,txt:d.text,mn:d.mn,md:d.md,role:L[k].role,seqPos:k,seqLen:L.length}; }
      rN++; if(!hit)rNa++; seq++;
      EV.push({t:"r",i:seq,f:frame,cell:hex4(addr),slot:addr-WLO,val:v&0xff,
        role:hit?hit.role:null,ip:hit?hex5(hit.ip):null,mn:hit?hit.mn:null,
        md:hit?hit.md:null,txt:hit?hit.txt:null,k:hit?hit.seqPos:null,kl:hit?hit.seqLen:null,
        pc:hex4(cpu.pc),ph:hex5(ph),a:cpu.a&0xff,x:cpu.x&0xff,y:cpu.y&0xff});
      if(hit)nRole[hit.role]++; }
    return v; }; }
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=WLO&&addr<=WHI){
      const ph=cpu.physOf(cpu.pc);
      let r=null;
      for(let l=1;l<=4&&!r;l++){ const ip=ph-l; if(ip<0)continue;
        const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
        const ea=eaOf(d,cpu.x,cpu.y); if(ea===null||ea===undefined)continue;
        if(ea!==addr)continue;
        r={ip,txt:d.text,mn:d.mn,md:d.md}; }
      wN++; if(!r)wNa++; seq++;
      EV.push({t:"w",i:seq,f:frame,cell:hex4(addr),slot:addr-WLO,pre:m[addr]&0xff,post:value&0xff,
        ip:r?hex5(r.ip):null,mn:r?r.mn:null,md:r?r.md:null,txt:r?r.txt:null,
        pc:hex4(cpu.pc),ph:hex5(ph),a:cpu.a&0xff,x:cpu.x&0xff,y:cpu.y&0xff}); }
    return owr(addr,value); }; }
for(;frame<budget;frame++){ PROG.clear();
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
const sum={t:"sum",budget,framesRun:frame,rReads:rN,rNa,fetchSkip,wWrites:wN,wNa,nRole,
  byCell:Array.from({length:NCELL},(_,q)=>EV.filter((e)=>e.slot===q&&e.t==="r").length),
  byCellW:Array.from({length:NCELL},(_,q)=>EV.filter((e)=>e.slot===q&&e.t==="w").length),
  byRoleCell:Array.from({length:NCELL},(_,q)=>({
    data:EV.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="data").length,
    dummy:EV.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="dummy").length,
    ptr:EV.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="ptr").length})),
  finalCells:Array.from({length:NCELL},(_,q)=>m[WLO+q]&0xff)};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-c1wide-stream/v1",tape:TAPE,srcSha,
  budget,fullFrames:full,wRange:[hex4(WLO),hex4(WHI)],
  rCaliber:"bus.read 观察 $00BF..$00CF；cv!==undefined＝取指/助读常量通道跳过；归属＝post-PC 回看 1..4 字节＋读序列对号；角色 data/ptr/dummy 同 p104",
  wCaliber:"bus.write 观察 $00BF..$00CF；post-PC 回看复算 ea（WR 含 rmw asl/lsr/rol/ror）；pokes 不经两通道（同 p101）"}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 读="+rN+"(na="+rNa+") 写="+wN+"(na="+wNa
  +" 读角色="+JSON.stringify(nRole)
  +" $C6..$CF 读="+sum.byCell.slice(7).reduce((a,b)=>a+b,0)+" 写="+sum.byCellW.slice(7).reduce((a,b)=>a+b,0));
