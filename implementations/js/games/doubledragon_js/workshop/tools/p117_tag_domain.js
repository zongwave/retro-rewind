"use strict";
/* P5b117 现产流（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 *
 * 一条问题（承 P5b116 §6/§7）：状态号 $0359,x 在静态上是描述子表 read16($8B21+2*$0422) 的 **5 字节/状态** 索引，
 *   而写进 $0359,x 的值来自上一轮 ph$107c4 的 $1A（＝记录块第 5 字节 rec+4，见 P5b117 §③）——两者是同一个编号空间。于是
 *   **"$1D 能否成为状态号" ＝ "可达记录块里会不会出现 rec+4==$1D 的记录"**（不是 tag==$1D）。本批量两件事：
 *     (a) 带内 **tag 域**（zp $1E 的写入，按站归因）；
 *     (b) **(状态号 → 检索流基址 $03A9:$03AA)** 的对应；正对照公式（复算见 tools/p117c_static_control.js）
 *        基址 == read16( read16($8B21+2*$0422) + 5*$0359,x )   ——基址是"取出来的字"，不是描述子地址本身
 * 通道＝`bus.write`（与 P5b83／P5b115／P5b116 同口径）；站点＝写后 PC 回看复算 ea；`ip` 才是指令起始 PC；值一律 hex。
 * 用法: node tools/p117_tag_domain.js --tape tape_play1 --frames 6000 --out /tmp/p117/e_play1.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const WR=new Set(["sta","stx","sty","inc","dec"]);
const CELLS={"001e":"TAG","03a9":"BASE_LO","03aa":"BASE_HI","03ab":"REC_LO","03ac":"REC_HI"};
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
if(!HAS("--tape")||!HAS("--frames")||!HAS("--out")) throw new Error("必须给 --tape --frames N --out 文件");
const TAPE=arg("--tape"), FRAMES=parseInt(arg("--frames"),10), OUT=arg("--out");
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
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    const key=(addr&0xffff).toString(16).padStart(4,"0");
    if(CELLS[key]){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y), x=cpu.x&0xff;
      EV.push({i:++seq,f:frame,rg:CELLS[key],pre:m[addr]&0xff,post:value&0xff,
        ip:r?hex5(r.ip):null,txt:r?r.txt:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
        ph:hex5(ph),x,y:cpu.y&0xff,a:cpu.a&0xff,
        st:m[0x0359+x]&0xff, mode:m[0x0422]&0xff});
    }
    return owr(addr,value); }; }
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(;frame<budget;frame++){
  if(frame<full) bus.setButtons(1,(doc.frames[frame]|0));
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
fs.writeFileSync(OUT,EV.map((e)=>JSON.stringify(e)).join("\n")+(EV.length?"\n":""));
/* ── 汇总（hex）── */
const by={};
for(const e of EV){ const g=by[e.rg]=by[e.rg]||{n:0,vals:{},sites:{},pairs:{}};
  g.n++; g.vals[e.post]=(g.vals[e.post]||0)+1;
  const k=(e.ip||"(na)")+" ["+e.rout+"]"; g.sites[k]=(g.sites[k]||0)+1;
  if(e.rg==="BASE_LO"||e.rg==="BASE_HI") g.pairs["st"+e.st.toString(16)+"|mode"+e.mode.toString(16)]=(g.pairs["st"+e.st.toString(16)+"|mode"+e.mode.toString(16)]||0)+1; }
const dom=(o)=>Object.keys(o).map(k=>Number(k).toString(16)).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).join(" ");
const out={tape:require("path").basename(tp),srcSha,frames:budget,rows:EV.length,
  naRows:EV.filter(e=>e.ip===null).length,domain:{},sites:{},stateModePairs:{},hits1d:{},tag1d:null};
for(const k of Object.keys(by)){ out.domain[k]=dom(by[k].vals);
  out.sites[k]=Object.keys(by[k].sites).map(s=>s+" n="+by[k].sites[s]).sort((a,b)=>(+a.split("n=")[1])-(+b.split("n=")[1])).reverse().slice(0,8);
  out.hits1d[k]=Object.keys(by[k].vals).filter(x=>Number(x)===0x1d).length?by[k].vals[0x1d]:0;
  if(k==="BASE_LO"||k==="BASE_HI") out.stateModePairs[k]=Object.keys(by[k].pairs).sort(); }
/* 状态号→基址 的逐对读数（用 BASE_LO/HI 相邻两笔拼）*/
const pairs={}; let pending=null;
for(const e of EV){ if(e.rg==="BASE_LO") pending=e;
  else if(e.rg==="BASE_HI"&&pending&&pending.i===e.i-1){ const k="st"+pending.st.toString(16)+"_mode"+pending.mode.toString(16);
    pairs[k]=pairs[k]||{base:hex4(pending.post|(e.post<<8)),n:0}; pairs[k].n++; pending=null; } }
out.baseByState=pairs;
console.log(JSON.stringify(out,null,1));
