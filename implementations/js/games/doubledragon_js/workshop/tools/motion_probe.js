"use strict";
/* P5b3 运动写手/派发探杆(证据通道固化，/tmp 一次性探杆的合体版)。
 * P5b5 增 mode=bank：$0316,0 写入与 $9E38/四臂调用全带 bank 归属——
 *   每行含 指令尾 PC+1(写事件读数以 PC+1 记录！指令起始址=其前一条，如 W@ph$81d1 的
 *     STA 实在 ph$81ce)、log 址(同 disph p2log)、PRG bank(hex，16KB 口径=phys>>14，
 *     与文档 bank2/bank6 一致)、X 槽号、写前值、栈顶返回址(caller)。
 *   caller 口径：本机 push 先写后减，故栈顶两项=JSR 压入的原始值=JSR 指令末字节址
 *     (ret$81ed ⇔ ph$81eb 的 JSR，RTS 实续 $81ee)；栈顶恒为 ret$8067 表示写入发生在
 *     ph$08065 JSR $80AD(7 槽动画派发循环)链内、经向量尾跳进入 handler(无自身 JSR 帧)。
 * 教训注记: phys 同名逻辑址可为不同物理拷贝(bank6 $181CA≠bank4 $081CA)，
 *   静态 JSR 站点归属必以「调用时代码所在 bank」运行时解析，静态扫描必配本探杆。
 * mode=writer  : 记录 $77,x/$80,x 槽写入(帧/phys PC+1/写值)——PC+1 落站勘定教训。
 * mode=dispatch: 在已证 $9E38 定点乘派发壳外记录入参($030F 角/$0316 距/$BF/$6C)
 *                与出参($2B:$2C/$2F:$30 分量、$A4/$AD 亚像素累加、x16 前后)。
 * 用法: node tools/motion_probe.js --mode writer --frames 4000 --win 3210-3300,3950-4000
 *       node tools/motion_probe.js --mode dispatch --frames 4000 --win 3225-3245
 *       node tools/motion_probe.js --mode bank --frames 6000 --win 3100-3400,3900-4400

 *           [--hooks 0x081ca,0x181ca]  ($0316 写事+派发壳/四臂/追加入口的 bank 归属全带)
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
}else if(mode==="bank"){
  const cpu=ours.cpu;
  // 址口径与 tools/disph.js p2log 同源：slot=ph>>13，偶 slot→$8000 窗，奇 slot→$A000 窗。
  // bank 编号用仓库文档口径(16KB PRG bank = ph>>14)：phys$08xxx=bank2、phys$18xxx=bank6。
  const p2log=ph=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
  const bankOf=ph=>(ph>>14).toString(16);
  const caller=()=>"ret$"+(((m[0x100|((cpu.sp+2)&0xFF)]<<8)|m[0x100|((cpu.sp+1)&0xFF)]).toString(16));
  const bus=ours.bus,ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)&&addr===0x0316)
      logs.push(`f${frame} W$0316=${value.toString(16)} PC+=ph$${cpu.physOf(cpu.pc).toString(16)} log$${p2log(cpu.physOf(cpu.pc)).toString(16)} b${bankOf(cpu.physOf(cpu.pc))} X=${cpu.x} pre=${m[0x316].toString(16)} ${caller()}`);
    return ow(addr,value);
  };
  // 默认挂点=已证派发壳与四臂；--hooks <hex[,hex...]> 追加任意 phys 入口(同名异体分 bank 各挂一次)。
  const hooks=[[0x09e38,"D9E38"],[0x09ecb,"armAB"],[0x09ed2,"armAD"],[0x09ed9,"armCD"],[0x09ee0,"armCB"]];
  for(const h of arg("--hooks","").split(",").filter(Boolean)) hooks.push([parseInt(h,16),"h$"+parseInt(h,16).toString(16)]);
  for(const [ph,name] of hooks){
    const orig=ours.cpu.compiled[ph]; if(!orig){logs.push(`no shell ph$${ph.toString(16)}`);continue;}
    ours.cpu.compiled[ph]=(c)=>{
      if(inWin(frame)){const Y=m[0x19];
        logs.push(`f${frame} ${name} Y=${Y} X=${cpu.x} d=${m[0x0316+Y].toString(16)} th=${m[0x030f+Y].toString(16)} ${caller()}`);}
      return orig(c);
    };
  }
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
}else if(mode==="bank"){
  console.log("bank-trace lines:",logs.length);
  for(const L of logs) console.log(L);
}else{
  console.log("dispatch hits in windows:",logs.length);
  for(const L of logs) console.log("f",L.f,"Y",L.Y,"st",L.st.toString(16),"bf",L.bf,"dist",L.dist,"ang",L.ang.toString(16),
    "2B:2C",L.c2B.toString(16),"2F:30",L.c2F.toString(16),"a4",L.a4.toString(16),"ad",L.ad.toString(16),"x",L.x,"->",L.x1);
}
