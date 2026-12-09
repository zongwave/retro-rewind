"use strict";
/* P5b3 运动写手/派发探杆(证据通道固化，/tmp 一次性探杆的合体版)。
 * mode=writer  : 记录 $77,x/$80,x 槽写入(帧/phys PC+1/写值)——PC+1 落站勘定教训。
 * mode=dispatch: 在已证 $9E38 定点乘派发壳外记录入参($030F 角/$0316 距/$BF/$6C)
 *                与出参($2B:$2C/$2F:$30 分量、$A4/$AD 亚像素累加、x16 前后)。
 * 用法: node tools/motion_probe.js --mode writer --frames 4000 --win 3210-3300,3950-4000
 *       node tools/motion_probe.js --mode dispatch --frames 4000 --win 3225-3245
 * 注: $2B..$30 是瞬态 zp 单元格，dispatch 出参只在紧邻窗口可信(非管线帧可被覆写)。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const mode=arg("--mode","writer");
const N=parseInt(arg("--frames","4000"),10);
const WIN=arg("--win","3210-3300").split(",").map(s=>s.split("-").map(v=>parseInt(v,10)));
const inWin=f=>WIN.some(([a,b])=>f>=a&&f<b);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require("../../idiom/index.js"),erase:true});
const m=ours.bus.mem;
let frame=0; const logs=[];
if(mode==="writer"){
  const bus=ours.bus, origWrite=bus.write.bind(bus);
  const ADDRS=arg("--addrs","77,80").split(",").map(v=>parseInt(v,16));
  bus.write=function(addr,value){
    if(inWin(frame)&&ADDRS.includes(addr))
      logs.push({f:frame,addr,v:value,phys:ours.cpu.physOf(ours.cpu.pc)});  // PC=指令尾+1
    return origWrite(addr,value);
  };
}else if(mode==="dispatch"){
  const ph=0x09e38, orig=ours.cpu.compiled[ph];
  if(!orig)throw new Error("no shell at $9E38");
  ours.cpu.compiled[ph]=(c)=>{
    const Y=m[0x19];
    const pre=inWin(frame)?{f:frame,Y,st:m[0x6C+Y],bf:m[0xBF+Y],dist:m[0x0316+Y],ang:m[0x030f+Y],
      x:m[0x77+Y]|(m[0x80+Y]<<8)}:null;
    orig(c);
    if(pre)logs.push({...pre,c2B:m[0x2B]|(m[0x2C]<<8),c2F:m[0x2F]|(m[0x30]<<8),
      a4:m[0xA4+Y],ad:m[0xAD+Y],x1:m[0x77+Y]|(m[0x80+Y]<<8)});
  };
}else throw new Error("unknown --mode");
for(let f=0;f<N;f++){frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();}
if(mode==="writer"){
  const bySite=new Map();
  for(const L of logs){const k="ph$"+L.phys.toString(16);
    const e=bySite.get(k)||{n:0,frames:[],vals:[]};e.n++;e.frames.push(L.f);e.vals.push(L.v);bySite.set(k,e);}
  console.log("total writes:",logs.length,"| writer sites:",bySite.size);
  for(const [k,e] of [...bySite.entries()].sort((a,b)=>b[1].n-a[1].n))
    console.log(k,"writes:",e.n,"frames:",e.frames.slice(0,14).join(","),"vals:",e.vals.slice(0,14).map(v=>v.toString(16)).join(","));
}else{
  console.log("dispatch hits in windows:",logs.length);
  for(const L of logs) console.log("f",L.f,"Y",L.Y,"st",L.st.toString(16),"bf",L.bf,"dist",L.dist,"ang",L.ang.toString(16),
    "2B:2C",L.c2B.toString(16),"2F:30",L.c2F.toString(16),"a4",L.a4.toString(16),"ad",L.ad.toString(16),"x",L.x,"->",L.x1);
}
