"use strict";
/* P5b116 现产流（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 *
 * 一条问题（承 P5b115 §④）：状态单元 $0359/$035A 的值若来自 $1D，只能走六个"脚本操作数"写站
 *   （读 zp $1A）等动态源。本批问：**谁往 zp $1A/$1C 里写值、写过什么值、$1D 有没有在那里出现过**，
 *   并把"状态格的值 == 最近一次 $1A 写入"这条承载关系逐笔核一遍（承载≠因果，只是值传递核对）。
 * 通道＝`bus.write` 观察口（与 P5b83／P5b87／P5b97／P5b115 同口径）：
 *   · 站点＝写指令**执行后** PC 回看 1..4 字节按寻址形态复算 ea（post-x/post-y）；`ip` 才是指令起始 PC
 *   · 复算不出＝`ip:null`（na 单列，禁止把"没解出"当"没发生"）
 *   · pokes 走 `m[a]=v` 不经 `bus.write` ⇒ 种植写入不进本通道
 * 值一律按 **hex** 打印（P5b115 台账曾把 perSlotDomain 误记成十进制，见本批 §勘正）。
 * 用法: node tools/p116_operand_source.js --selfcheck
 *       node tools/p116_operand_source.js --tape tape_play1 --frames 6000 --from 0 --out /tmp/p116/A.jsonl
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
const A1A=0x001a, A1C=0x001c, SLO=0x0359, SHI=0x035f;
const WR=new Set(["sta","stx","sty","inc","dec"]);
/* 读 zp $1A 后直接写状态格的六站（P5b115 §④） */
const SCRIPT_SITES=new Set([0x10132,0x1019e,0x101cc,0x10270,0x102c9,0x102e3]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };

if(SELF){
  const ws=[],rs=[];
  for(let ip=0;ip<P.length-1;ip++){ const d=SS.dec(ip); if(!d) continue;
    if(WR.has(d.mn)){ const t=(d.md==="z")?d.zp:null;
      if(t===A1A) ws.push({ip,txt:d.text,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); }
    if(d.mn==="lda"){ const t=(d.md==="z")?d.zp:(d.md==="a")?d.abs:null;
      if(t===A1A) rs.push({ip,txt:d.text,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); } }
  console.log("PASS 静态自检：`sta $1a` 直接寻址写站 n="+ws.length
    +"｜`lda $1a` 直接寻址读站 n="+rs.length
    +"（间址/变址族不在本枚举口径内，由动态 ip:null 兜底）");
  const D=arg("--dump"); if(D){ const L=ws.map(x=>"W "+hex5(x.ip)+"  "+x.txt.padEnd(18)+"["+x.rout+"]")
      .concat([""]).concat(rs.map(x=>"R "+hex5(x.ip)+"  "+x.txt.padEnd(18)+"["+x.rout+"]"));
    fs.writeFileSync(D,L.join("\n")+"\n"); console.log("  --dump 落盘 "+D); }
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
let lastA=null; const PAIR=[];
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr===A1A||addr===A1C||addr>=SLO&&addr<=SHI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      const rg=(addr===A1A)?"A1A":(addr===A1C)?"A1C":"S";
      const ev={i:++seq,f:frame,rg,cell:hex4(addr),pre:m[addr]&0xff,post:value&0xff,
        ip:r?hex5(r.ip):null,mn:r?r.mn:null,txt:r?r.txt:null,
        rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,pc:hex4(cpu.pc),ph:hex5(ph),
        x:cpu.x&0xff,y:cpu.y&0xff,a:cpu.a&0xff};
      if(rg==="S"){ const ipn=r?r.ip:-1;
        ev.a1a=lastA?{ip:lastA.ip,val:lastA.post,seq:lastA.i,f:lastA.f}:null; }
      EV.push(ev);
      if(rg==="A1A") lastA={i:ev.i,f:frame,ip:r?r.ip:null,post:value&0xff};
    }
    return owr(addr,value); }; }
const pokesSeen=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(;frame<budget;frame++){
  if(frame<full) bus.setButtons(1,(doc.frames[frame]|0));
  const pk=pokesSeen.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
fs.writeFileSync(OUT,EV.map((e)=>JSON.stringify(e)).join("\n")+(EV.length?"\n":""));
/* ── 汇总（值一律 hex）── */
const dom=(o)=>Object.keys(o).map(k=>Number(k).toString(16)).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).join(" ");
const grp=(rows)=>{const g={};for(const e of rows){const k=e.ip||"(na)";const s=g[k]=g[k]||{n:0,txt:e.txt,rout:e.rout,vals:{}};
  s.n++; s.vals[e.post]=(s.vals[e.post]||0)+1;} return Object.keys(g).map(k=>({site:k,n:g[k].n,txt:g[k].txt,
  rout:g[k].rout,vals:dom(g[k].vals)})).sort((a,b)=>b.n-a.n);};
const A=EV.filter(e=>e.rg==="A1A"), C=EV.filter(e=>e.rg==="A1C"), S=EV.filter(e=>e.rg==="S");
const scr=S.filter((e)=>e.ip&&SCRIPT_SITES.has(parseInt(e.ip.slice(3),16)));
const eq=scr.filter((e)=>e.a1a&&e.a1a.val===e.post).length;
const gaps=scr.filter((e)=>e.a1a).map((e)=>e.i-e.a1a.seq);
console.log(JSON.stringify({tape:path.basename(tp),srcSha,frames:budget,from:FROM,
  rows:EV.length,naRows:EV.filter(e=>e.ip===null).length,
  A1A:{rows:A.length,na:A.filter(e=>e.ip===null).length,hits1d:A.filter(e=>e.post===0x1d).length,
       domain:dom(A.reduce((o,e)=>(o[e.post]=1,o),{})),sites:grp(A)},
  A1C:{rows:C.length,na:C.filter(e=>e.ip===null).length,hits1d:C.filter(e=>e.post===0x1d).length,
       domain:dom(C.reduce((o,e)=>(o[e.post]=1,o),{})),sites:grp(C)},
  S:{rows:S.length,na:S.filter(e=>e.ip===null).length,hits1d:S.filter(e=>e.post===0x1d).length,
     domain:dom(S.reduce((o,e)=>(o[e.post]=1,o),{})),sites:grp(S)},
  pairing:{scriptSiteWrites:scr.length,valueEqLastA1A:eq,noPriorA1A:scr.filter(e=>!e.a1a).length,
    gapMin:gaps.length?Math.min(...gaps):null,gapMax:gaps.length?Math.max(...gaps):null,
    lastSiteOfEq:[...new Set(scr.filter((e)=>e.a1a&&e.a1a.val===e.post).map((e)=>e.a1a.ip))].sort()}},null,1));
