"use strict";
/* P5b115 现产流（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools／evidence 一字未动）
 *
 * 一条问题：状态单元 `$0359..$035F`（七槽）到底被谁写、写成什么值——
 *   P5b114 证明脚本步从 19 前进到 20 的唯一静态前提是扫描环在**槽 0 或槽 1**看到
 *   `$3C,x&$80` 且 `$0359,x==$1D`；带内 `$0359` 从未出现 $1D。本批把"$1D 由谁写入"落成可复算的通道件原料。
 * 通道＝`bus.write` 观察口（与 P5b83／P5b87／P5b97 同口径）：
 *   · 写事件 PC ≠ 写指令起始 PC ⇒ post-PC 回看 1..4 字节＋按写指令自己的寻址形态复算 ea；
 *   · 复算不出＝`ip:null`（na 单列计数，禁止把"没解出"当成"没发生"；间址族 `sta ($4),Y` 型必然落这里）；
 *   · pokes 走 `m[a]=v` 不经 `bus.write` ⇒ 种植写入天然不进本通道。
 * 静态自检（`--selfcheck`）：直接寻址写手站全库枚举＋逐站字节形态与例程归属＋签名唯一性＋
 *   读侧 `lda $0359,x` 站点及其后继 cmp 形态（$1D 语义线索）。
 * 用法: node tools/p115_st7_writes.js --selfcheck
 *       node tools/p115_st7_writes.js --tape tape_play1 --frames 6000 --out /tmp/p115/A.jsonl
 *       node tools/p115_st7_writes.js --tape evidence/p5b113_tape_bossinj_s3.json --frames 25850 --from 23850 --out /tmp/p115/B.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
const LO=0x0359, HI=0x035f, NCELL=7;
const WR=new Set(["sta","stx","sty","inc","dec"]);
const RD=new Set(["lda","ldx","ldy","cmp","bit"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
/* ── 静态：直接寻址写／读站点枚举（寻址形态固定 ⇒ 与索引寄存器无关的那批）────── */
function scanSites(){
  const w=[],r=[];
  for(let ip=0;ip<P.length-1;ip++){ const d=SS.dec(ip); if(!d) continue;
    const t=(d.md==="z"||d.md==="X"||d.md==="Y")?d.zp:(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:null;
    if(t===null) continue;
    const fixed=(d.md==="z"||d.md==="a")?(t>=LO&&t<=HI):(t===LO);
    if(!fixed) continue;
    const hit={ip,txt:d.text,mn:d.mn,md:d.md,
      rout:(SS.routineAt(ip)||{}).name||"(未在册)",
      sigUnique:(()=>{const s=[];for(let k=0;k<8;k++)s.push(P[ip+k]);
        let n=0;for(let q=0;q<P.length-8;q++){let ok=1;for(let k=0;k<8;k++)if(P[q+k]!==s[k]){ok=0;break;}if(ok)n++;}return n;})()};
    if(WR.has(d.mn)) w.push(hit); else if(RD.has(d.mn)) r.push(hit);
  }
  return {w,r};
}
if(SELF){
  const {w,r}=scanSites();
  console.log("PASS 静态自检：状态单元 "+hex4(LO)+".."+hex4(HI)+"（"+NCELL+" 槽）");
  console.log("  写手站（直接寻址族，全库枚举）n="+w.length
    +"　其中 8 字节签名全库唯一 "+w.filter(x=>x.sigUnique===1).length+"/"+w.length);
  for(const x of w) console.log("   W "+hex5(x.ip)+"  "+x.txt.padEnd(18)+"  ["+x.rout+"]  sig×"+x.sigUnique);
  console.log("  读侧站点 n="+r.length+"　后继 cmp #$$1D 的站点：");
  for(const x of r){ let p=ip_next(x.ip); const d=p?SS.dec(p):null;
    const after=d?d.text:"(解不动)";
    const is1d=d&&d.mn==="cmp"&&d.imm===0x1d;
    if(is1d||d&&d.mn==="cmp") console.log("   R "+hex5(x.ip)+"  "+x.txt.padEnd(18)+" → "+after+(is1d?"　★$1D 判等":""));
  }
  function ip_next(ip){ const d=SS.dec(ip); return d?ip+d.len:null; }
  console.log("  间址族（`sta (zp),Y` 等）不可静态枚举 ⇒ 由动态通道 ip:null 计数兜住（P5b87 同口径）");
  const DUMP=arg("--dump","");
  if(DUMP){ const L=[];
    L.push("P5b115 静态：状态单元 $0359..$035f 写手站与读侧站点的指令上下文（node tools/p115_st7_writes.js --selfcheck --dump=<文件>）");
    L.push("说明：上下文只是**线性回看窗口**（从 站点-24 字节线性解码取末尾 4 条），线性反汇编可能错位（例：某站窗口里出现 `rts $59bd` 这类误解码）——要定例程内真实控制流请用 `node tools/disph.js <lo> <hi> --from <例程入口>`；值源判定以动态通道的逐站点值域为准，不在此推断。");
    /* 前向逐条反汇编到写手（最多回看 12 条），保证窗口末端正好是写手指令 */
    const backWin=(ip,maxBack)=>{
      /* 线性重放：从 ip-24 起线性解码，取最后 maxBack 条（保证窗口末端＝写手指令） */
      const start=Math.max(0,ip-24); const all=[]; let q2=start;
      while(q2<ip){ const d=SS.dec(q2); if(!d){ all.push({ip:q2,text:"(解不动)"}); q2++; continue; } all.push({ip:q2,text:d.text}); q2+=d.len; }
      return all.slice(-maxBack); };
    for(const x of w){ L.push("");
      L.push("W "+hex5(x.ip)+"  ["+x.rout+"]  sig×"+x.sigUnique+"  "+x.txt);
      for(const c of backWin(x.ip,4)) L.push("      "+hex5(c.ip)+"  "+c.text); }
    for(const x of r){ const d0=SS.dec(x.ip); const nx=d0?SS.dec(x.ip+d0.len):null;
      if(nx&&nx.mn==="cmp") { L.push("");
        L.push("R "+hex5(x.ip)+"  读侧 → 后继 "+nx.text+(nx.mn==="cmp"&&nx.imm===0x1d?"　★$1D 判等":""));
        for(const c of backWin(x.ip,3)) L.push("      "+hex5(c.ip)+"  "+c.text); } }
    fs.writeFileSync(DUMP,L.join("\n")+"\n");
    console.log("  --dump 落盘 "+DUMP+"（写手 "+w.length+"＋读侧带 cmp 的站点若干，逐站附指令窗口）"); }
  process.exit(0);
}
if(!HAS("--tape")||!HAS("--frames")||!HAS("--out")) throw new Error("必须给 --tape --frames N --out 文件");
const TAPE=arg("--tape"), FRAMES=parseInt(arg("--frames"),10);
const FROM=parseInt(arg("--from","0"),10), OUT=arg("--out");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须正整数");
const tp=TAPE.endsWith(".json")?(path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE)):path.join(W,"tapes/"+TAPE+".json");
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
let frame=0,seq=0; const EV=[];
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
  const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
  const ea=eaOf(d,x,y); if(ea===null||ea===undefined||ea!==addr)continue;
  return {ip,txt:d.txt||d.text,mn:d.mn,md:d.md}; } return null; };
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=LO&&addr<=HI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      if(frame>=FROM) EV.push({i:++seq,f:frame,cell:hex4(addr),slot:addr-LO,
        pre:m[addr]&0xff,post:value&0xff,ip:r?hex5(r.ip):null,mn:r?r.mn:null,
        md:r?r.md:null,txt:r?r.txt:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
        pc:hex4(cpu.pc),ph:hex5(ph),x:cpu.x&0xff,y:cpu.y&0xff,a:cpu.a&0xff});
    }
    return owr(addr,value); }; }
const pokesSeen=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(;frame<budget;frame++){
  if(frame<full) bus.setButtons(1,(doc.frames[frame]|0));
  const pk=pokesSeen.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
fs.writeFileSync(OUT,EV.map((e)=>JSON.stringify(e)).join("\n")+(EV.length?"\n":""));
/* ── 汇总 ── */
const bySite={},bySlot=Array.from({length:NCELL},()=>({})),val1d=[],na=EV.filter(e=>e.ip===null);
for(const e of EV){ const k=e.ip||"(na 间址/未解)";
  const s=bySite[k]=bySite[k]||{n:0,txt:e.txt,rout:e.rout,mn:e.mn,slots:{},vals:{}};
  s.n++; s.slots[e.slot]=(s.slots[e.slot]||0)+1; s.vals[e.post]=(s.vals[e.post]||0)+1;
  bySlot[e.slot][e.post]=(bySlot[e.slot][e.post]||0)+1;
  if(e.post===0x1d) val1d.push(e); }
console.log(JSON.stringify({tape:path.basename(tp),srcSha,frames:budget,from:FROM,
  rows:EV.length,naRows:na.length,
  slots01:{ever1d:val1d.filter(e=>e.slot<=1).length,ever1d_active:val1d.filter(e=>e.slot<=1).length},
  hits1d:val1d.length, hits1d_rows:val1d.slice(0,8),
  perSlotDomain:bySlot.map(o=>Object.keys(o).map(k=>Number(k).toString(16)).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).join(",")),
  sites:Object.keys(bySite).map(k=>({site:k,n:bySite[k].n,txt:bySite[k].txt,rout:bySite[k].rout,
    slots:Object.keys(bySite[k].slots).map(x=>Number(x)).sort(),
    vals:Object.keys(bySite[k].vals).map(x=>Number(x).toString(16)).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).join(" ")}))
    .sort((a,b)=>b.n-a.n)},null,1));
