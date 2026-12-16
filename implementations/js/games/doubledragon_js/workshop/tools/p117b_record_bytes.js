"use strict";
/* P5b117b 现产流（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 一条问题：p117 把 ($03A9:$03AA) 按六步长展开得到的 tag（$0f/$ba）与实测派发域 {0,1,2,3} 不符——怀疑 ($03A9:$03AA) 与 ($03AB:$03AC) 是两条不同的流。
 *   本件在 (a) 状态描述子基址 ($03A9:$03AA) 与 (b) 检索命中记录指针 ($03AB:$03AC) 两个时刻，
 *   就地把当前映射下的字节窗口原样取下来（不猜 bank），按地址去重，供静态核字段偏移。
 * 口径：bus.write 挂钩；`ip`＝指令起始 PC；值一律 hex；pokes 不经 bus.write。
 * 用法: node tools/p117b_record_bytes.js --tape tape_play1 --frames 6000 --out /tmp/p117/b_play1.json
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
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
const WINN=12;
const snap=(addr)=>{const o=[];for(let k=0;k<WINN;k++)o.push((m[(addr+k)&0xffff]&0xff).toString(16).padStart(2,"0"));return o.join(" ");};
const seen={search:{},block:{}}; const firstEp={search:{},block:{}};
let frame=0, ep=0, pendingSearch=null;
const owa=bus.write.bind(bus);
bus.write=function(addr,value){
  const a=addr&0xffff;
  if(a===0x03ac){ const lo=m[0x03ab]&0xffff; const ptr=(lo|(value<<8))&0xffff;
    const key="$"+ptr.toString(16).padStart(4,"0");
    if(!(key in seen.block)) { seen.block[key]={ptr,bytes:snap(ptr),rec0tag:m[ptr]&0xff,mode:m[0x0422]&0xff,st:m[0x0359+(cpu.x&0xff)]&0xff};
      firstEp.block[key]={f:frame,ep,x:cpu.x&0xff}; }
    if(!(key in firstEp.block)) firstEp.block[key]={f:frame,ep,x:cpu.x&0xff};
    ep++;
  } else if(a===0x03aa){ const ptr=((m[0x03a9]&0xff)|(value<<8))&0xffff;
    const key="$"+ptr.toString(16).padStart(4,"0");
    if(!(key in seen.search)) { seen.search[key]={ptr,bytes:snap(ptr),mode:m[0x0422]&0xff,st:m[0x0359+(cpu.x&0xff)]&0xff};
      firstEp.search[key]={f:frame,ep,x:cpu.x&0xff}; }
  }
  return owa(addr,value);
};
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(;frame<budget;frame++){
  if(frame<full) bus.setButtons(1,(doc.frames[frame]|0));
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
const out={tape:TAPE,srcSha,frames:budget,windowBytes:WINN,
  searchAddrs:Object.keys(seen.search).length,blockAddrs:Object.keys(seen.block).length,
  search:seen.search,searchFirst:firstEp.search,block:seen.block,blockFirst:firstEp.block};
fs.writeFileSync(OUT,JSON.stringify(out));
const rec0={}, modes={};
for(const k in seen.block){const t=seen.block[k].rec0tag;rec0[t.toString(16).padStart(2,"0")]=(rec0[t.toString(16).padStart(2,"0")]||0)+1;
  modes["m"+seen.block[k].mode.toString(16).padStart(2,"0")]=(modes["m"+seen.block[k].mode.toString(16).padStart(2,"0")]||0)+1;}
const bit7=Object.keys(seen.block).filter(k=>(seen.block[k].rec0tag&0x80)).length;
console.log(JSON.stringify({tape:TAPE,srcSha,frames:budget,searchAddrs:out.searchAddrs,blockAddrs:out.blockAddrs,
  bytes:fs.statSync(OUT).size,rec0tagDomain:Object.keys(rec0).sort(),rec0tagHist:rec0,blockBit7:bit7,blockModeHist:modes},null,1));
