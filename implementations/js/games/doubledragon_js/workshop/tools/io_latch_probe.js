"use strict";
/* P5c15 add12 的对照探针：io 带读的**语义分组**由现场读数决定，不由源码印象决定。
 *
 * 为什么要这份件：add12 要往 G13 里写"$4000 读回的是总线锁存，不是 PPU 数据寄存器"。
 * 这句话的正反两面都得上机：$4000..$4014 这一组必须真是锁存透传（读回＝读前锁存、
 * 不改锁存、不触发 _syncPpu），而 $2007/$4015/$4016/$4017/$4020 这几组必须**不是**这样
 * ——否则"锁存"这个说法就只是把整段 io 糊成 open bus，跟它要替换的那句假说法同级。
 *
 * 两个方法上的要点（都是本探针自己绊过自己的地方）：
 *  ① 每个址在**每台锁存取值下各用一台新机器**：$4016/$4017 读会动 strobe 移位寄存器、
 *     $2007 读会动 PPU 内部锁存 ⇒ 共享一台机器会让前一次读污染后一次读数。
 *  ② 锁存摆**两个**取值（$5a／$37）各读一次：只看一个取值分不清"透传锁存"与"恒返回常数"。
 *     透传＝读回值随摆位一起变；这条也是 $4020 那一组的分辨办法——它的读回值恒等于锁存，
 *     所以"读后锁存没变"在那一组**不可分辨**（写回的正是同一个值），分辨只能靠 _syncPpu。
 * 断言不过即退出码 1。本件不产证据文本；证据文本＝本探针标准输出，
 * 由 evidence/p5c15_add12_probe.txt 原样存一份。*/
const path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const LATCHES=[0x5a,0x37];
/* 预期列的口径：
 *   值档 "latch"＝读回必须跟着摆位走（两个摆位各自等于自己 ⇒ 排除"恒返回常数"）；
 *   锁存档 "keep"＝读后 dataBus 仍＝摆位；"changed"＝必须不等于摆位；
 *   锁存档 "indistinguishable"＝透传值本身＝摆位，写回同一个值 ⇒ 这一列在这组没有信息量，
 *   显式写出来，免得下一批人把"keep"当成"这个读不更新外部总线"的证人（那种主张只有 $4015 有）。*/
const CASES=[
  {a:0x0040,组:"ram",            值档:null,锁存档:"changed",同步:0,
   说明:"addr<0x2000 ⇒ mem[addr&$7ff]（对照组：证明本探针没把 RAM 也算进 io 说法）"},
  {a:0x2000,组:"ppu-port",       值档:null,锁存档:"changed",同步:1,
   说明:"PPU 控制寄存器口 ⇒ 读它改锁存且触发 _syncPpu"},
  {a:0x2007,组:"ppu-data",       值档:null,锁存档:"changed",同步:1,
   说明:"★真正的 PPU 数据寄存器＝$2007，不是 $4000"},
  {a:0x4000,组:"latch",          值档:"latch",锁存档:"keep",同步:0,
   说明:"_regLoad 的 default:return this.dataBus（源码注释：APU registers are write-only）"},
  {a:0x4001,组:"latch",          值档:"latch",锁存档:"keep",同步:0,说明:"同组第二点（网格实际读到的址）"},
  {a:0x4005,组:"latch",          值档:"latch",锁存档:"keep",同步:0,说明:"同组第三点（网格实际读到的址）"},
  {a:0x4014,组:"latch",          值档:"latch",锁存档:"keep",同步:0,说明:"锁存段的上界（本段主张的右端点）"},
  {a:0x4015,组:"apustat",        值档:null,锁存档:"keep",同步:0,
   说明:"read() 里单列一支（注释：不更新外部数据总线）＝apu.readReg ⇒ 通道活动位｜bit5=dataBus&$20"
        +"（所以读回值里带锁存的一位）｜bit6/bit7 IRQ；但 read() 不把这个值写回外部锁存"
        +" ⇒ 全表只有这一组有「不更新外部总线」的证人"},
  {a:0x4016,组:"joypad",         值档:null,锁存档:"changed",同步:0,
   说明:"_regLoad case 0x4016＝(手柄串位&$1f)|(锁存&$e0) ⇒ 低 5 位是手柄、高 3 位是锁存"},
  {a:0x4017,组:"joypad",         值档:null,锁存档:"changed",同步:1,
   说明:"守卫里 addr===0x4017 是唯一被拉回 _syncPpu 的 io 址 ⇒ 不能并入锁存段"},
  {a:0x4020,组:"expansion",      值档:"latch",锁存档:"indistinguishable",同步:1,
   说明:"扩展区未映射⇒值透传锁存，但守卫放行它⇒触发 _syncPpu ⇒ 所以它也不在锁存段里"}
];
const hex=(n,w=2)=>n.toString(16).padStart(w,"0");
function probe(a,latch){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=4; m.mmc3.prg[1]=5; m.mmc3.reloadPrg();
  let syncs=0; const orig=m.bus._syncPpu;
  m.bus._syncPpu=function(x){ syncs++; return orig.call(this,x); };
  m.bus.dataBus=latch;
  const v=m.bus.read(a);
  return {v,after:m.bus.dataBus,syncs};
}
console.log("# P5c15 add12 对照探针 · io 带读的语义分组（锁存先摆 $"+LATCHES.map((l)=>hex(l)).join("/")
  +"，每个摆位一台新机器）");
console.log("# ROM md5="+ROM_MD5+"  读法＝bus.read(addr)（不带 constVal，与网格 io 观察点同一条路径）");
const bad=[];
for(const c of CASES){
  const rs=LATCHES.map((l)=>probe(c.a,l));
  const cells=rs.map((r,i)=>"摆"+hex(LATCHES[i])+"→读回"+hex(r.v)
    +(r.after===LATCHES[i]?"(锁存未改)":"(锁存改"+hex(r.after)+")")+"/sync"+r.syncs);
  console.log("$"+hex(c.a,4)+" 组="+c.组.padEnd(10)+" "+cells.join("  ")+"   "+c.说明);
  rs.forEach((r,i)=>{ const l=LATCHES[i];
    if(c.值档==="latch"&&r.v!==l) bad.push("$"+hex(c.a,4)+" 摆"+hex(l)+" 读回 "+hex(r.v)
      +"≠摆位 ⇒「透传锁存」不成立（更像常数或别的来源）");
    if(c.锁存档==="keep"&&r.after!==l) bad.push("$"+hex(c.a,4)+" 摆"+hex(l)+" 读后锁存 "+hex(r.after)
      +"＝这个读改了外部总线，不该进「锁存保持」那一组");
    if(c.锁存档==="changed"&&r.after===l) bad.push("$"+hex(c.a,4)+" 摆"+hex(l)
      +" 读后锁存没变 ⇒ 这一组不该登记成 changed（换成两个摆位后这条才有分辨力）");
    if(r.syncs!==c.同步) bad.push("$"+hex(c.a,4)+" 摆"+hex(l)+" _syncPpu "+r.syncs+" 次，预期 "+c.同步); });
  if(c.值档==="latch"&&rs[0].v===rs[1].v) bad.push("$"+hex(c.a,4)
    +" 两个摆位读回同一个值 ⇒ 「透传锁存」这个说法没有证人（值不随摆位变）");
}
const LG=CASES.filter((c)=>c.组==="latch").map((c)=>c.a).sort((x,y)=>x-y);
if(LG[0]!==0x4000||LG[LG.length-1]!==0x4014)
  bad.push("锁存段的址集合不是从 $4000 到 $4014："+LG.map((a)=>"$"+hex(a,4)).join(","));
if(bad.length){ console.log("VIOLATIONS "+bad.length); for(const b of bad) console.log("  - "+b); process.exitCode=1; }
else console.log("断言全过：锁存段＝$4000..$4014（读回随摆位走、不改外部锁存、不触发 _syncPpu）；"
  +"$4015 不更新外部总线、$4016/$4017 是手柄位（低 5 位手柄｜高 3 位锁存，$4017 还触发 _syncPpu）、"
  +"$2000/$2007 是 PPU 口（改锁存＋同步）、$4020 值透传但触发 _syncPpu"
  +" ⇒ 这四组都不许并入锁存段说法；真正的 PPU 数据寄存器＝$2007");
