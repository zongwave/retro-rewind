"use strict";
/* P5c15 add19 · 给 prev vs addrHi 造一个能开庭审的现场（io_prev_disambiguate；通道一字未动）
 * ────────────────────────────────────────────────────────────────────────────────
 * add18 量过：自然回放的两盘带里 prev（上一条总线事务驱动在数据总线上的值）与 addrHi（本址高字节）
 * 分手 0 条，机理是绝对寻址 io 读的紧邻前一笔天然就是 pc−1 处那次取指、取回的又正是本址高字节——
 * 换观测带撞不出来。add18 结尾预注册：要审这两派只能换寻址方式或换事务次序，给了三个候选形状
 * ⑴ 写后立即读 ⑵ 变址跨页 ⑶ IRQ 插在取指与读之间。本件就是把这三个形状逐个摆出来试。
 *
 * 两族现场，分开记账（它们证的不是同一件事）：
 *  A 族＝总线级合成事务序：直接按顺序调 bus.read/bus.write，不经指令流。它回答参照实现的 io 读
 *    回路本身怎么写（来源有几条），不回答真程序能不能排到这个次序。
 *  B 族＝真 6502 指令流：程序写进 $6000 那页 SRAM，cpu.step() 逐条跑，事务序由 CPU 生成。
 *    它才回答形状⑴⑵⑶ 在真指令流里到底存不存在。
 *
 * ★边界（务必这样读，不许说过头）：两族量的都是**参照实现** boards/dd2/memory.js 的 io 读回路，
 *   不是真机硬件；通道的可验证范围本来就止于参照机。这句话不许说成『原始硬件如此』。
 *   本件不判定、不进闸门表、不碰通道、不写 tapes/，也不命名任何 R-*。
 *
 * 用法：node tools/io_prev_disambiguate.js > evidence/p5c15_add19_probe.txt
 *   stdout 逐字节可复现（计时与 rss 走 stderr）；每个现场一台新机器，互不挂钩。*/
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ROM=require(path.join(__dirname,"rom_image.js")).readRom(process.argv.slice(2));
const hex=(v,n)=>((("0".repeat(n||2))+((v>>>0).toString(16))).slice(-(n||2)));
const $2=(v)=>"$"+hex(v,2), $4=(v)=>"$"+hex(v,4);
const A=[],bad=[];
const ck=(c,m)=>{A.push({ok:!!c,msg:m});if(!c)bad.push(m);};
ck(hex(0x4000,4)==="4000"&&hex(0x5a,2)==="5a"&&hex(0,4)==="0000",
  "格式化自检：hex() 必须截到指定位宽（实测 hex(4000,4)="+hex(0x4000,4)+"，hex(5a,2)="+hex(0x5a,2)
  +"）＝第一版括号错位，pad 变成前缀，整张表的址都多印两个 0——本件第一版就是这么印出去的");

/* ── 参照实现的读回路：先给源码上三道锁，判读才对得上号 ───────────────────── */
const SRC=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
const GUARDS=[["APU 写只读口读回＝总线锁存",/default:\s*return this\.dataBus;/],
  ["PPU 写只读口读回＝openBus 锁存",/return ppu\.openBus;/],
  ["手柄口＝总线高 3 位 | 设备低 5 位",/case 0x4016: return \(this\._joyRead\(1\)&0x1f\)\|\(this\.dataBus&0xe0\);/]];
const i4015=SRC.indexOf("else if(addr===0x4015){");
const seg4015=i4015<0?"":SRC.slice(i4015,SRC.indexOf("} else {",i4015));
const OK4015=i4015>=0&&seg4015.length>0&&!/dataBus/.test(seg4015);

/* ── 一台干净机器＋总线事务记录仪 ─────────────────────────────────────────── */
function fresh(){
  const m=new Machine(Buffer.from(ROM));
  const bus=m.bus,cpu=m.cpu,tx=[];
  let prev=null;
  const oR=bus.read,oW=bus.write;
  bus.read=function(a,cv){
    const pc=cpu.pc,dbPre=bus.dataBus&0xff,obPre=bus.ppu.openBus&0xff,p=prev;
    const v=oR.call(this,a,cv);
    tx.push({k:"R",a:a&0xffff,pc:pc,prev:p,dbPre:dbPre,obPre:obPre,ret:v,dbPost:bus.dataBus&0xff});
    prev={k:"R",a:a&0xffff,v:bus.dataBus&0xff,ret:v};
    return v;};
  bus.write=function(a,v){
    const pc=cpu.pc,dbPre=bus.dataBus&0xff,p=prev;
    const r=oW.call(this,a,v);
    tx.push({k:"W",a:a&0xffff,pc:pc,prev:p,dbPre:dbPre,obPre:bus.ppu.openBus&0xff,ret:v,dbPost:bus.dataBus&0xff});
    prev={k:"W",a:a&0xffff,v:bus.dataBus&0xff,ret:v};
    return r;};
  return {m:m,bus:bus,cpu:cpu,tx:tx,last:()=>prev};
}
/* io 带 [$2000,$4017] 里参照实现的三种去处（分组是源码事实，不是猜的） */
const GROUPS=[
  {id:"FLOAT",why:"$4000..$4013 APU 写只读口：_regLoad 落到 default→return this.dataBus",
   addrs:[0x4000,0x4004,0x400b,0x4013]},
  {id:"PPUWO",why:"$2001/$2003/$2006 PPU 写只读口：case 0x1/0x3/0x6→return ppu.openBus",
   addrs:[0x2001,0x2003,0x2006]},
  {id:"PAD",why:"$4016/$4017 手柄口：读回＝(dataBus&$e0)|(设备&$1f)＝一半总线一半设备",
   addrs:[0x4016,0x4017]},
  {id:"DEV",why:"$2002 状态／$2004 OAM／$2007 数据／$4015 APU 状态：设备整个接管读回值",
   addrs:[0x2002,0x2004,0x2007,0x4015]}];

/* ── A 族：总线级合成事务序（事务由本件按顺序摆下去，不经指令流）────────────
 * 每个现场一台新机器；want＝这一笔必须真的落到总线上（落点自证，不是「看起来像」）。*/
const SETUPS=[
  {id:"cold",desc:"冷机零事务：没有任何前一笔，总线锁存与 PPU 锁存都在复位值",prep:()=>{},want:null},
  {id:"ram$0316=$5a",desc:"先读一次 RAM $0316=[$5a]：prev 是一条纯 RAM 读",
   prep:(p)=>{p.bus.mem[0x0316]=0x5a;p.bus.read(0x0316);},want:{k:"R",a:0x0316,v:0x5a,db:0x5a,ob:0x00}},
  {id:"wr$4011=$77",desc:"先写一次 APU 写口 $4011=[$77]：prev 是一条写事务（写当场驱动总线）",
   prep:(p)=>{p.bus.write(0x4011,0x77);},want:{k:"W",a:0x4011,v:0x77,db:0x77,ob:0x00}},
  {id:"ppu$2006=$9c",desc:"写 PPU 写口 $2006=[$9c]（put openBus）再读 RAM $0316=[$5a]：prev 与 openBus 分家",
   prep:(p)=>{p.bus.write(0x2006,0x9c);p.bus.mem[0x0316]=0x5a;p.bus.read(0x0316);},
   want:{k:"R",a:0x0316,v:0x5a,db:0x5a,ob:0x9c}},
  {id:"rd$4015",desc:"读 RAM $0316=[$5a] 之后再读 $4015（APU 状态口，内部应答）：看这笔读到底有没有驱动总线",
   prep:(p)=>{p.bus.mem[0x0316]=0x5a;p.bus.read(0x0316);p.bus.read(0x4015);},
   want:{k:"R",a:0x4015,v:0x5a,db:0x5a,ob:0x00,stale:true}},
  {id:"joyA$5a",desc:"读 RAM $0316=[$5a] 后两手柄按下 A：$4016/$4017 低 5 位该来自设备，高 3 位仍来自总线",
   prep:(p)=>{p.bus.mem[0x0316]=0x5a;p.bus.read(0x0316);p.bus.setButtons(1,0x01);p.bus.setButtons(2,0x01);},
   want:{k:"R",a:0x0316,v:0x5a,db:0x5a,ob:0x00}}];
function famA(){
  const rows=[],setupBad=[];
  for(const s of SETUPS)for(const g of GROUPS)for(const t of g.addrs){
    const p=fresh();
    s.prep(p);
    const nSetup=p.tx.length;
    const prev=p.last();
    const dbPre=p.bus.dataBus&0xff,obPre=p.bus.ppu.openBus&0xff;
    const v=p.bus.read(t);
    const sLast=nSetup>0?p.tx[nSetup-1]:null;
    const row={set:s.id,grp:g.id,addr:t,actual:v,prev:prev,dbPre:dbPre,obPre:obPre,
      dbPost:p.bus.dataBus&0xff,addrHi:(t>>8)&0xff,addrLo:t&0xff,nSetup:nSetup,
      setupLast:sLast,
      setupRet:sLast?sLast.ret:-1,
      setupDbUntouched:!!sLast&&sLast.k==="R"&&sLast.dbPost===sLast.dbPre};
    row.judge=!!prev&&prev.v!==row.addrHi;
    row.hitPrev=!!prev&&row.actual===prev.v;
    row.hitHi=row.actual===row.addrHi;
    row.hitOb=row.actual===row.obPre;
    rows.push(row);
    if(s.want){
      if(!prev||prev.k!==s.want.k||prev.a!==s.want.a||prev.v!==s.want.v)
        setupBad.push(s.id+"→"+$4(t)+"：现场没落到该落的那一笔（实测 prev="
          +(prev?prev.k+" "+$4(prev.a)+"=$"+hex(prev.v):"无")+"，期望 "
          +s.want.k+" "+$4(s.want.a)+"=$"+hex(s.want.v)+"）");
      if(dbPre!==s.want.db)
        setupBad.push(s.id+"→"+$4(t)+"：读前 dataBus 应为 $"+hex(s.want.db)+"，实测 $"+hex(dbPre));
      if(obPre!==s.want.ob)
        setupBad.push(s.id+"→"+$4(t)+"：读前 openBus 应为 $"+hex(s.want.ob)+"，实测 $"+hex(obPre));
      if(s.want.stale&&!(nSetup>0&&p.tx[nSetup-1].a===0x4015&&p.tx[nSetup-1].dbPost===p.tx[nSetup-1].dbPre))
        setupBad.push(s.id+"→"+$4(t)+"：$4015 那一笔应做到「有返回值但没驱动总线」，实测 db 被改成 $"
          +hex(nSetup>0?p.tx[nSetup-1].dbPost:0));
    }else if(prev) setupBad.push(s.id+"→"+$4(t)+"：cold 现场不该有任何前一笔，实测有 "+prev.k+" "+$4(prev.a));
  }
  return {rows:rows,setupBad:setupBad};
}

/* ── B 族：真 6502 指令流（程序写进 $6000 那页 SRAM，cpu.step() 逐条跑）────────
 * 装载走 bus.mem 直写（与磁带 poke 同一口径：装载本身不算总线事务），装载后逐字节读回核过。
 * 字节是实测过的：0xBD＝abs,X（0xB9 是 abs,Y，第一版抄错，跨页根本没发生）；
 * B5 的步数必须给到 3——只跑 1 步压根进不了中断，形状⑶会被误当成实测。*/
const PROGS=[
  {id:"B1-绝对寻址 io 读（形状⑴的对照）",
   note:"LDA #$77 / STA $4004 / LDA $4004：写完紧接着的那笔不是 io 读，而是下一条指令的取指",
   bytes:[0xA9,0x77,0x8D,0x04,0x40,0xAD,0x04,0x40],steps:3,irq:0,poke:[],probe:0x4004},
  {id:"B2-abs,X 跨页进 $4006",
   note:"LDA #$9C / STA $2006（put openBus=$9C）/ LDX #$0B / LDA $3FFB,X：$3FFB+$0B 跨页，先做同页 dummy 读 $3F06",
   bytes:[0xA9,0x9C,0x8D,0x06,0x20,0xA2,0x0B,0xBD,0xFB,0x3F],steps:4,irq:0,poke:[],probe:0x4006},
  {id:"B3-(zp),y 跨页进 $4006",
   note:"指针 $20:$21=$3F:$F6，LDY #$10 → 真址 $4006；跨页的 dummy 落在 $3F00|(a&$FF)＝$3F06（PPU 镜像口）",
   bytes:[0xA9,0x9C,0x8D,0x06,0x20,0xA0,0x10,0xB1,0x20],steps:4,irq:0,
   poke:[[0x0020,0xF6],[0x0021,0x3F]],probe:0x4006},
  {id:"B4-abs,X 跨页进 PPU 状态口",
   note:"LDX #$08 / LDA $1FFA,X：dummy 落在 $1F02（＝$0702 的 RAM 镜像，装载写 $5A），真址 $2002＝PPU 状态口（设备应答）",
   bytes:[0xA9,0x9C,0x8D,0x06,0x20,0xA2,0x08,0xBD,0xFA,0x1F],steps:4,irq:0,
   poke:[[0x0702,0x5A]],probe:0x2002},
  {id:"B5-IRQ 挂在边界（形状⑶能不能造）",
   note:"IRQ 线拉着且 i=0 时跑 LDA $4004：中断在指令边界响应，取指与 io 读之间插不进事务（步数给到 3，否则压根进不了中断）",
   bytes:[0xAD,0x04,0x40],steps:3,irq:1,poke:[],probe:0x4004}];
function famB(){
  const runs=[];
  for(const pr of PROGS){
    const p=fresh();const bus=p.bus,cpu=p.cpu;
    const P=0x6000;
    for(const q of pr.poke) bus.mem[q[0]]=q[1];
    for(let i=0;i<pr.bytes.length;i++) bus.mem[P+i]=pr.bytes[i];
    const loadOk=pr.bytes.every((v,i)=>bus.mem[P+i]===v)&&pr.poke.every((q)=>bus.mem[q[0]]===q[1]);
    cpu.resetPending=false;cpu.pendingIrq=false;cpu.pendingNmi=false;
    cpu.pc=P;cpu.sp=0xfd;cpu.status=0x24;cpu.d=0;cpu.i=pr.irq?0:1;
    if(pr.irq) bus.requestMapperIrq();
    const base=p.tx.length;
    for(let i=0;i<pr.steps;i++) cpu.step();
    const seg=p.tx.slice(base);
    const ioSeg=seg.filter((r)=>r.k==="R"&&r.a>=0x2000&&r.a<=0x4017);
    runs.push({pr:pr,p:p,seg:seg,ioSeg:ioSeg,loadOk:loadOk,
      crashed:cpu.crashed,pcEnd:cpu.pc,aEnd:cpu.a,
      probeRows:ioSeg.filter((r)=>r.a===pr.probe),
      irqTaken:cpu.pc!==P+pr.bytes.length,
      vecRow:seg.find((r)=>r.k==="R"&&r.a>=0xFFFA)});
  }
  return runs;
}
const FA=famA();
const FB=famB();

/* ── 判定表：谁预测中了实读值（三条候选来源现算，不写死任何数） ─────────────── */
function tally(rows){
  const t={n:0,noPrev:0,judge:0,prev:0,hi:0,ob:0,none:0,noneRows:[]};
  for(const r of rows){
    if(!r.prev){t.noPrev++;continue;}
    t.n++;
    const hp=r.actual===r.prev.v,hh=r.actual===r.addrHi,ho=r.actual===r.obPre;
    if(hp)t.prev++; if(hh)t.hi++; if(ho)t.ob++;
    if(r.prev.v!==r.addrHi){t.judge++;
      if(!hp&&!hh){t.none++;t.noneRows.push(r);}}
  }
  return t;
}
function famBJudge(runs){
  const rows=[];
  for(const R of runs) for(const r of R.ioSeg){
    if(!r.prev) continue;
    const fetch=r.prev.k==="R"&&r.prev.a===((r.pc-1)&0xffff);
    rows.push({tag:R.pr.id,addr:r.a,pc:r.pc,actual:r.ret,prev:r.prev,
      addrHi:(r.a>>8)&0xff,addrLo:r.a&0xff,obPre:r.obPre,
      judge:r.prev.v!==((r.a>>8)&0xff),prevIsFetch:fetch,
      prevIsDummy:!fetch&&r.prev.k==="R"&&r.prev.a!==r.a&&(r.prev.a&0xff)===(r.a&0xff)});
  }
  return rows;
}
const FBJ=famBJudge(FB);
const TA={}; for(const g of GROUPS) TA[g.id]=tally(FA.rows.filter((r)=>r.grp===g.id&&r.set!=="cold"));
const TALL=tally(FA.rows.filter((r)=>r.set!=="cold"));
const TB=tally(FBJ);
const fetchPrev=FBJ.filter((r)=>r.prevIsFetch);
const dummyPrev=FBJ.filter((r)=>r.prevIsDummy);
const writePrev=FBJ.filter((r)=>r.prev.k==="W");

/* ── 断言（每条都当场重算；读数一律现取，没有一条写死） ────────────────────── */
for(const g of GUARDS) ck(g[1].test(SRC),"源码结构守卫："+g[0]
  +"（boards/dd2/memory.js 里那条分支还在）＝下面三组的分组与判读全靠这三条分支的形状；"
  +"它改了而本件没察觉，这张表就成了旧实现的成绩单");
ck(OK4015,"源码结构守卫：$4015 的读返回值不上外部总线（实测 "+(i4015<0?"找不到该分支":"分支体 "+seg4015.length
  +" 字符，出现 dataBus 赋值："+/dataBus/.test(seg4015))+"）＝「上一条事务的值」与「总线上还剩什么」在 $4015 上会分开，"
  +"rd$4015 那个现场的全部意义都在它身上");
ck(FA.setupBad.length===0,"A 族现场落点自证：每一次 prev 都必须正是我们摆下去的那一笔（实测 "+FA.setupBad.length
  +" 处不对"+(FA.setupBad.length?"；前 3 条："+FA.setupBad.slice(0,3).join(" | "):"")
  +"）＝现场没落地，表里的 prev 就只是别人的事务，整张表作废");
const invA=FA.rows.filter((r)=>r.prev&&r.prev.v!==r.dbPre);
ck(invA.length===0,"总线可见不变量：每条 A 族记录的 prev 值必须＝读前 dataBus（实测 "+invA.length+" 条例外"
  +(invA.length?"；首例 "+invA[0].set+"→"+$4(invA[0].addr)+" prev="+$2(invA[0].prev.v)+" dbPre="+$2(invA[0].dbPre):"")
  +"）＝「上一条事务的值」只能取总线上留下的那个值；取成交口的返回值，rd$4015 那一行会自己打脸");
const stale4015=FA.rows.filter((r)=>r.set==="rd$4015");
ck(stale4015.length>0&&stale4015.every((r)=>r.setupDbUntouched&&r.setupRet>=0&&r.prev&&r.prev.a===0x4015),
  "动态证据（不只是源码形状）：rd$4015 现场里 $4015 那一笔必须做到「有返回值、但读前读后 dataBus 同值」"
  +"（实测 "+stale4015.filter((r)=>r.setupDbUntouched).length+"/"+stale4015.length+" 条满足）"
  +"＝否则下面「prev 在 $4015 之后仍是 $5a」这条读数就没有依据");
ck(TALL.judge>0,"A 族必须有 prev≠addrHi 的样本（实测 "+TALL.judge+"/"+TALL.n
  +" 条）＝一条都没有，这个现场就没有开庭资格，本件白跑");
const floatRows=FA.rows.filter((r)=>r.grp==="FLOAT");
const floatBad=floatRows.filter((r)=>r.actual!==r.dbPre);
ck(floatBad.length===0,"FLOAT 组（APU 写只读口）每一条实读都必须＝读前 dataBus（实测 "+floatBad.length+"/"+floatRows.length
  +" 条例外"+(floatBad.length?"；首例 "+$4(floatBad[0].addr)+" 实读 "+$2(floatBad[0].actual)+" dataBus "+$2(floatBad[0].dbPre):"")
  +"）＝这条是「$40xx 浮空口读回总线锁存」的全部内涵");
const floatLose=floatRows.filter((r)=>r.judge&&r.hitHi&&!r.hitPrev);
ck(floatLose.length===0,"FLOAT 组的分手样本里 addrHi 一次都不许赢（实测 "+floatLose.length+" 条"
  +(floatLose.length?"；首例 "+$4(floatLose[0].addr)+" 实读 "+$2(floatLose[0].actual):"")
  +"）＝「本件把 prev 判成 A 族唯一来源」这句判读就靠这条撑着");
const ppuRows=FA.rows.filter((r)=>r.grp==="PPUWO");
const ppuBad=ppuRows.filter((r)=>r.actual!==r.obPre);
ck(ppuBad.length===0,"PPUWO 组每一条实读都必须＝ppu.openBus（实测 "+ppuBad.length+"/"+ppuRows.length
  +" 条例外"+(ppuBad.length?"；首例 "+$4(ppuBad[0].addr)+" 实读 "+$2(ppuBad[0].actual)+" openBus "+$2(ppuBad[0].obPre):"")
  +"）＝这是第三个来源存在的直接证据；不成立就是那条分支没走到，本件关于第三来源的说法作废");
const ppuSep=ppuRows.filter((r)=>r.prev&&r.actual!==r.prev.v);
ck(ppuSep.length>0,"PPUWO 组里必须至少有一条 prev 输掉的样本（实测 "+ppuSep.length+"/"+ppuRows.length
  +" 条）＝一条都没有，PPU 写口的读数就还能被 prev 单独解释，第三来源没被证成");
const devRows=FA.rows.filter((r)=>r.grp==="DEV");
const devSep=devRows.filter((r)=>r.prev&&r.actual!==r.prev.v);
ck(devSep.length>0,"DEV 组必须至少有一条 prev 输掉的样本（实测 "+devSep.length+"/"+devRows.length
  +" 条）＝设备在应答的址上 prev 必须输，否则与 add18 在长带上看到的「$2002/$4016 反例」对不上号");
const padRows=FA.rows.filter((r)=>r.grp==="PAD"&&r.prev);
const padHiBad=padRows.filter((r)=>(r.actual&0xe0)!==(r.prev.v&0xe0));
ck(padHiBad.length===0,"PAD 组（$4016/$4017）每条记录的高 3 位都必须来自总线锁存：(实读&$e0)===(prev 驱动值&$e0)"
  +"（实测 "+padHiBad.length+"/"+padRows.length+" 条例外"+(padHiBad.length?"；首例 "+$4(padHiBad[0].addr)
    +" 实读 "+$2(padHiBad[0].actual)+" prev "+$2(padHiBad[0].prev.v):"")+"）＝手柄口是半总线半设备，这条锁住总线那一半");
ck(padRows.filter((r)=>r.set==="joyA$5a").every((r)=>(r.actual&0x1f)===0x01)
  &&padRows.filter((r)=>r.set!=="joyA$5a").every((r)=>(r.actual&0x1f)===0),
  "PAD 组的低 5 位必须整半边来自设备而不是总线：按 A 的现场（joyA$5a）里实读低 5 位必须＝$01（A 位）"
  +"；并且每条记录的实读低 5 位都不许等于总线锁存（prev 驱动值）的低 5 位（实测不等 "
  +padRows.filter((r)=>(r.actual&0x1f)!==(r.prev.v&0x1f)).length+"/"+padRows.length
  +" 条；按 A 组实读 "+padRows.filter((r)=>r.set==="joyA$5a").map((r)=>$2(r.actual)).join(" ")
  +"，未按键组实读 "+padRows.filter((r)=>r.set!=="joyA$5a").map((r)=>$2(r.actual)).join(" ")
  +"）＝只有这个正反对照成立，才能说手柄口是「高 3 位总线＋低 5 位设备」；"
  +"若实读低 5 位跟总线锁存的低 5 位一致，本组就只测到总线那一半");
ck(padRows.some((r)=>r.hitHi&&!r.hitPrev),"PAD 组必须出现 addrHi 赢、prev 输的样本（实测 "
  +padRows.filter((r)=>r.hitHi&&!r.hitPrev).length+"/"+padRows.length
  +" 条）＝这正是手柄口的陷阱：$40xx 的址高字节本来就是 $40，与总线锁存的高 3 位天然同值，看着像 addrHi 预测准");
ck(padRows.some((r)=>!r.hitPrev&&!r.hitHi),"PAD 组必须出现两条候选都不中的样本（实测 "
  +padRows.filter((r)=>!r.hitPrev&&!r.hitHi).length+"/"+padRows.length
  +" 条）＝设备把低 5 位改了以后，单写 prev 或单写 addrHi 都会输");
const b5=FB.find((R)=>R.pr.id.indexOf("B5")===0);
ck(FB.every((R)=>R.loadOk),"B 族装载自检：程序字节与摆值必须真的落进 bus.mem（实测 "
  +FB.length+" 段全部落位，未落位 "+FB.filter((R)=>!R.loadOk).length
  +" 段）＝程序没进内存，CPU 跑的是别的东西，整段事务序都不算数");
ck(FB.every((R)=>!R.crashed),"B 族 CPU 不许崩（实测 "+FB.filter((R)=>!R.crashed).length+"/"+FB.length
  +" 段没崩；crashed 的段："+(FB.filter((R)=>R.crashed).map((R)=>R.pr.id).join(" ")||"无")
  +"）＝崩在中间的事务序不能用来裁决形状存在与否");
for(const R of FB) ck(R.probeRows.length>=1,"["+R.pr.id+"] 现场必须真的读到探针址 "+$4(R.pr.probe)
  +"（实测 io 带内读 "+(R.ioSeg.length?R.ioSeg.map((r)=>$4(r.a)).join(" "):"一笔没有")
  +"）＝没读到探针址，这段程序就没有裁判资格（第一版栽在步数不够：形状压根没发生，却被当成实测）");
ck(FBJ.length>0&&TB.judge>0,"B 族（真指令流）也必须拿到 prev≠addrHi 的样本（实测 io 读 "+FBJ.length
  +" 条，其中分手 "+TB.judge+" 条）＝跨页形状没造出来，B 族就只剩 B1 那种结构对照");
const judgeB=FBJ.filter((r)=>r.judge);
ck(judgeB.length>0&&judgeB.every((r)=>!r.prevIsFetch),"B 族分手样本的 prev 不许是 pc−1 处取指（实测 "
  +judgeB.filter((r)=>r.prevIsFetch).length+"/"+judgeB.length+" 条是）＝取指取的就是操作数高字节，它天生分手不了这两派");
ck(judgeB.length>0&&judgeB.every((r)=>r.prevIsDummy)&&judgeB.length===dummyPrev.length,
  "B 族分手样本必须全部是跨页那次同页 dummy 读造成的（实测分手 "+judgeB.length+" 条，按「非取指且同低字节不同址」"
  +"认出的 dummy 读 "+dummyPrev.length+" 条，其中不是 dummy 造成的分手 "
  +judgeB.filter((r)=>!r.prevIsDummy).length+" 条）＝认不出 dummy 读，就只能说分手发生了而说不出它是谁造成的；"
  +"判读里那句「全部分手都由跨页 dummy 造成」全靠这条");
ck(writePrev.length===0,"形状⑴在真指令流里必须造不出来：B 族 io 读的紧邻前一笔不许是写事务（实测 "
  +writePrev.length+" 条是）＝写之后 CPU 必然先取下一条指令，写值早被取指覆盖；"
  +"这条如果哪天不再是 0，说明核的取指口径变了，「写后立即读」要重新开庭");
ck(!!b5&&!!b5.vecRow&&b5.irqTaken,"形状⑶的现场必须真的发生过：B5 要真的被中断劫走并取过中断向量（实测劫走="
  +(b5?b5.irqTaken :"无")+"、取向量址="+(b5&&b5.vecRow?$4(b5.vecRow.a):"无")
  +"）＝第一版只给 1 步，压根没进中断，把「没发生」当成了「不存在」");
if(b5&&b5.vecRow){
  const ioIdx=b5.seg.indexOf(b5.probeRows[0]),vecIdx=b5.seg.indexOf(b5.vecRow);
  ck(ioIdx>=0&&ioIdx<vecIdx,"形状⑶（IRQ 插在取指与 io 读之间）实测：io 读 $4004 落在事务序第 "+ioIdx
    +" 笔，取中断向量落在第 "+vecIdx+" 笔＝中断在指令边界响应，插不进取指与 io 读之间；"
    +"这条不成立就得重写「io 读的前一笔只有取指或跨页 dummy 两种」这句话"); }
ck(floatRows.filter((r)=>r.set==="cold").every((r)=>r.actual===0),"cold 现场（零事务）的 FLOAT 实读必须还是 $00（实测 "
  +floatRows.filter((r)=>r.set==="cold").map((r)=>$4(r.addr)+"="+$2(r.actual)).join(" ")
  +"）＝冷机总线锁存初值不是 0 的话，前面所有「读回＝锁存」的读数都要重算");
ck(TALL.prev<TALL.n&&TALL.hi<TALL.n,"两条候选规则都不许全对（prev "+TALL.prev+"/"+TALL.n+"，addrHi "
  +TALL.hi+"/"+TALL.n+"）＝全对说明这张表在任何情形下都宣布同一个人赢，那它没有裁判资格");

/* ── 读数 ───────────────────────────────────────────────────────────────────── */
const out=[];
out.push("# P5c15 add19 · 给 prev vs addrHi 造一个能开庭审的现场（重跑：node tools/io_prev_disambiguate.js）");
out.push("# 现场全部由本件当场摆出来：A 族＝总线级合成事务序（不经指令流）；B 族＝真 6502 指令流（程序在 $6000 SRAM，cpu.step() 逐条跑）。");
out.push("# ★边界：两族量的都是参照实现 boards/dd2/memory.js 的 io 读回路，不是真机硬件；通道的可验证范围本来就止于参照机。");
out.push("# 通道、golden、闸门文本一字未动；本件不判定、不进闸门表、不命名 R-*、不写 tapes/。");
out.push("");
out.push("[源码结构守卫]（判读只在这几条分支还长成这样时成立）");
for(const g of GUARDS) out.push("  "+(g[1].test(SRC)?"在  ":"缺席 ")+g[0]);
out.push("  "+(OK4015?"在  ":"缺席 ")+"$4015 的读返回值不上外部总线（分支体 "+seg4015.replace(/\s+/g," ").trim().length
  +" 字符，出现 dataBus 赋值："+/dataBus/.test(seg4015)+"）");
out.push("");
out.push("[A 族·现场落点]（每行一台新机器；prev 必须正是我们摆下去的那一笔，不是「看起来像」）");
for(const s of SETUPS){
  const rs=FA.rows.filter((r)=>r.set===s.id),p0=rs[0];
  const nBad=FA.setupBad.filter((x)=>x.indexOf(s.id+"→")===0).length;
  out.push("  "+s.id+"  "+s.desc);
  out.push("    落点：prev="+(p0.prev?p0.prev.k+" "+$4(p0.prev.a)+" 驱动总线 "+$2(p0.prev.v):"（无前一笔）")
    +"  读前 dataBus="+$2(p0.dbPre)+"  读前 openBus="+$2(p0.obPre)
    +"（现场事务 "+p0.nSetup+" 笔；自检 "+(nBad?"不过 "+nBad+" 条":"过")+"）");
  if(p0.set==="rd$4015") out.push("    $4015 那一笔：返回 "+$2(p0.setupRet)+"，读前 dataBus "
    +$2(p0.setupLast.dbPre)+"，读后 dataBus "+$2(p0.setupLast.dbPost)
    +"（"+(p0.setupDbUntouched?"没驱动总线":"驱动了总线")+"）"); }
out.push("");
out.push("[A 族·读数表]（组／址／现场／实读／prev／址高字节／openBus／谁预测中）");
for(const g of GROUPS){
  out.push("  ─ "+g.id+"："+g.why);
  for(const r of FA.rows.filter((x)=>x.grp===g.id)){
    const who=[]; if(r.hitPrev)who.push("prev"); if(r.hitHi)who.push("addrHi"); if(r.hitOb)who.push("openBus");
    out.push("    "+$4(r.addr)+"  "+r.set+"  实读 "+$2(r.actual)
      +"  prev "+(r.prev?$2(r.prev.v)+"("+r.prev.k+")":"  —  ")
      +"  hi "+$2(r.addrHi)+"  ob "+$2(r.obPre)
      +"  → "+(who.length?who.join("+"):"两条候选都不中")+(r.judge?"   [分手样本]":"")); } }
out.push("");
out.push("[A 族·判决计数]（分母＝有前一笔的记录数；cold 现场单独列，不计入）");
out.push("  址组      条数  分手(prev≠hi)  prev 中  addrHi 中  openBus 中  两条都不中");
for(const g of GROUPS){ const t=TA[g.id];
  out.push("  "+g.id.padEnd(8)+"  "+String(t.n).padStart(4)+"  "+String(t.judge).padStart(13)
    +"  "+String(t.prev).padStart(6)+"  "+String(t.hi).padStart(8)+"  "+String(t.ob).padStart(9)
    +"  "+String(t.none).padStart(9)); }
out.push("  合计    "+String(TALL.n).padStart(4)+"  "+String(TALL.judge).padStart(13)
  +"  "+String(TALL.prev).padStart(6)+"  "+String(TALL.hi).padStart(8)+"  "+String(TALL.ob).padStart(9)
  +"  "+String(TALL.none).padStart(9));
out.push("  cold 现场（零事务）另计 "+FA.rows.filter((r)=>r.set==="cold").length
  +" 条：FLOAT 组实读 "+floatRows.filter((r)=>r.set==="cold").map((r)=>$2(r.actual)).join(" ")
  +"（＝总线上线前的锁存初值）");
out.push("");
out.push("[A 族·分手样本点名]（prev≠addrHi 的每一条，谁赢）");
for(const r of FA.rows.filter((x)=>x.judge)){
  const who=r.hitPrev&&r.hitHi?"两派碰巧同值":r.hitPrev?"prev 赢，addrHi 输":r.hitHi?"addrHi 赢，prev 输":"两条都不中";
  out.push("  "+$4(r.addr)+"  "+r.grp+"  "+r.set+"  实读 "+$2(r.actual)+"  prev "+$2(r.prev.v)
    +"  hi "+$2(r.addrHi)+"  openBus "+$2(r.obPre)+"  ⇒ "+who); }
out.push("");
out.push("[B 族·真指令流读数]（程序在 $6000，cpu.step() 逐条跑；事务序由 CPU 生成，不是本件排的）");
for(const R of FB){
  out.push("  ─ "+R.pr.id);
  out.push("    "+R.pr.note);
  out.push("    程序字节 "+R.pr.bytes.map((v)=>hex(v,2)).join(" ")
    +(R.pr.poke.length?"  装载 "+R.pr.poke.map((q)=>$4(q[0])+"="+$2(q[1])).join(" "):"")
    +"／跑 "+R.pr.steps+" 步");
  out.push("    事务序 "+R.seg.length+" 笔／io 带内读 "+R.ioSeg.length+" 笔／装载自检 "+(R.loadOk?"过":"不过")
    +"／crashed="+R.crashed+"／跑完 pc="+$4(R.pcEnd)+" a="+$2(R.aEnd)
    +(R.irqTaken?"（被中断劫走）":""));
  for(const r of R.seg){
    const inIo=r.a>=0x2000&&r.a<=0x4017;
    out.push("      "+r.k+" "+$4(r.a)+(r.k==="R"?"="+$2(r.ret)+" (总线 "+$2(r.dbPost)+")":"  (总线 "+$2(r.dbPost)+")")
      +"  pc="+$4(r.pc)+(inIo?"   ← io 带内":"")
      +(r.prev?"   前一笔 "+r.prev.k+" "+$4(r.prev.a)+" 驱动 "+$2(r.prev.v):"")); } }
out.push("");
out.push("[B 族·io 读的来源判定]（每条 io 读现算：prev／址高字节／openBus 谁等于实读；prev 的来历按取指与跨页 dummy 分别标出）");
for(const r of FBJ){
  const who=[]; if(r.actual===r.prev.v)who.push("prev"); if(r.actual===r.addrHi)who.push("addrHi");
  if(r.actual===r.obPre)who.push("openBus");
  out.push("  "+r.tag.slice(0,2)+"  读 "+$4(r.addr)+" 实读 "+$2(r.actual)+"  prev "+$4(r.prev.a)+"→"
    +$2(r.prev.v)+(r.prevIsFetch?"(取指)":r.prevIsDummy?"(跨页同页 dummy)":"(其它)")
    +"  hi "+$2(r.addrHi)+"  ob "+$2(r.obPre)
    +"  → "+(who.length?who.join("+"):"两条候选都不中")+(r.judge?"   [分手样本]":"")); }
out.push("");
out.push("[B 族·判决计数]");
out.push("  io 读 "+FBJ.length+" 条；prev 是 pc−1 处取指 "+fetchPrev.length+" 条；prev 是跨页同页 dummy 读 "
  +dummyPrev.length+" 条；prev 是写事务 "+writePrev.length+" 条；prev≠addrHi（分手样本）"+TB.judge+" 条");
out.push("  prev 中 "+TB.prev+"/"+TB.n+"  addrHi 中 "+TB.hi+"/"+TB.n+"  openBus 中 "+TB.ob+"/"+TB.n
  +"  两条都不中 "+TB.none+"/"+TB.n);
out.push("");
out.push("[判读]（每条都由上面几张表现算，与本件的断言一一对应；没有一句写死）");
out.push("  ① A 族（总线级事务序）能不能开庭：能——prev≠addrHi 共 "+TALL.judge+"/"+TALL.n
  +" 条。FLOAT 组（APU 写只读口）prev 中 "+TA.FLOAT.prev+"/"+TA.FLOAT.n+"、addrHi 中 "+TA.FLOAT.hi+"/"+TA.FLOAT.n
  +"，分手样本里 addrHi 赢 "+floatLose.length+" 条＝总线锁存这一条在写只读口上全胜。");
out.push("  ② 但 prev 不是唯一来源：PPU 写只读口 "+ppuRows.length+" 条全部读回 openBus 锁存（其中 prev 输 "
  +ppuSep.length+" 条）；DEV 组 "+devSep.length+"/"+devRows.length+" 条 prev 输（设备整个接管应答）；"
  +"$4015 那一笔返回 "+$2(FA.rows.filter((r)=>r.set==="rd$4015")[0].setupRet)+" 却没驱动总线（读前读后 dataBus 同为 "
  +$2(FA.rows.filter((r)=>r.set==="rd$4015")[0].dbPre)+"）＝应答根本不上总线；"
  +"PAD 组是混合口：高 3 位来自总线锁存、低 5 位来自设备（正反对照＝按 A 的现场实读 "
  +padRows.filter((r)=>r.set==="joyA$5a").map((r)=>$2(r.actual)).join(" ")
  +"、未按键的现场实读 "+padRows.filter((r)=>r.set!=="joyA$5a").map((r)=>$2(r.actual)).join(" ")
  +"，而这些现场总线锁存的低 5 位是 "+padRows.map((r)=>$2(r.prev.v&0x1f)).join(" ")
  +"，实读低 5 位与它不一致的有 "+padRows.filter((r)=>(r.actual&0x1f)!==(r.prev.v&0x1f)).length+"/"+padRows.length+" 条），"
  +"本组 addrHi 赢而 prev 输 "
  +padRows.filter((r)=>r.hitHi&&!r.hitPrev).length+"/"+padRows.length+" 条、两条都不中 "
  +padRows.filter((r)=>!r.hitPrev&&!r.hitHi).length+"/"+padRows.length
  +" 条。所以参照实现在 io 带上执行的是「总线锁存／设备应答／openBus 锁存」三选一再加手柄口的按位混合，单写 prev 或单写 addrHi 都会漏。");
out.push("  ③ 真指令流（B 族）里 prev 与 addrHi 分手 "+TB.judge+"/"+FBJ.length+" 条，全部由跨页变址的那笔同页 dummy 读造成"
  +"（prev 是取指的 "+fetchPrev.length+" 条一条都没分手，与 add18 长带 100.0% 那条实测同向）。");
out.push("  ④ 三个候选形状只有 ⑵ 存在：形状⑵＝跨页同页 dummy 读，B 族实拿 "+dummyPrev.length+" 条；"
  +"形状⑴（写后立即读）在真指令流里造不出——io 读的紧邻前一笔是写事务的共 "+writePrev.length
  +" 条，因为写完 CPU 必然先取下一条指令，写值早被取指覆盖（A 族的 wr$4011 现场能摆出这个次序，但那是合成事务序，不是程序能排出的次序）；"
  +"形状⑶（IRQ 插在取指与 io 读之间）也造不出——B5 里 io 读 $4004 落在第 "
  +(b5?b5.seg.indexOf(b5.probeRows[0]):"-")+" 笔、取中断向量落在第 "+(b5&&b5.vecRow?b5.seg.indexOf(b5.vecRow):"-")
  +" 笔，中断在指令边界响应。add18 结尾预注册的三个形状到此全部有裁决。");
out.push("  ⑤ 对通道的意思：prev 与 addrHi 不是同一句话的两种写法（本件给出分手现场，且分手要靠寻址方式而不是换观测带），"
  +"但参照实现的 io 读回值本来就不止一个来源，add17/add18 的读数都只在没有设备应答、没被 PPU 写口锁存、不是手柄口的址上等价。"
  +"通道维持 add18 定的边界（②只到 io 栅栏），本件不改动它、不接任何规则。");
out.push("");
/* 输出格式自检：$$ 是 $2/$4 又叠了一层 $（本任务线反复栽过），undefined/NaN/[object 是没取到值。
 * 放在最后跑，所以它红的时候不再写「本件 PASS」，而是把坏行原文列出来。*/
const fmtBad=out.filter((l)=>/\$\$|undefined|NaN|\[object /.test(l));
if(fmtBad.length){
  out.push("★输出格式自检 FAIL：下面 "+fmtBad.length
    +" 行里出现 $$／undefined／NaN／[object （$2、$4 自己已经带 $，再叠一层就成了 $$4000；"
    +"后三种是某个值压根没取到）：");
  for(const l of fmtBad.slice(0,6)) out.push("  · "+l.slice(0,170));
  bad.push("输出格式自检：整份输出不许有 $$／undefined／NaN／[object （实测 "+fmtBad.length+" 行）");
  out.push(""); }
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
if(bad.length){ out.push("本件 FAIL："); for(const x of bad) out.push("  · "+x); }
else out.push("本件 PASS：现场落点、来源判定、分手样本、三个形状的裁决都由上面几张表现算；通道、golden、闸门文本一字未动。");
process.stdout.write(out.join("\n")+"\n");
process.stderr.write("[计时] A 族 "+FA.rows.length+" 个现场 + B 族 "+FB.length
  +" 段程序  退出时 rss "+(process.memoryUsage().rss/1048576).toFixed(0)+"MB"
  +"（计时与 rss 不进 stdout：stdout 要逐字节可复现）\n");
if(bad.length) process.exit(1);
