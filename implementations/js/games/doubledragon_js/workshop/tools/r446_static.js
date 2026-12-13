"use strict";
/* P5b64 静态层（一）：`$0446..$044c`（七槽表）的**读形态名册**。
 * 为什么单独做一层（而不是沿用 P5b63 的写名册）：P5b63 的读侧口径是**根入口级**
 * （四条分类根函数入口快照），实测四带 579 次入口的 X 恒等于 0 ⇒ 只覆盖槽 0。
 * 要回答"bit7 窗口打开时到底有没有读手读到 1"，必须把口径升到**读站级**：
 * 逐条静态读站＋逐站钩子（cpu.compiled[ph] 逐地址函数，实测 131073 键）。
 * ★编译模式下 bus.read 看不见指令取数（实测 1200 帧只命中 7 次，全是 init 的
 *   ph$1fd7d 读-改-写），所以读侧只能靠逐站钩子＋执行前算有效地址，不能挂总线。
 * 分类与写名册同式：EXACT（绝对）／INDEX_SLOT（绝对,X 或 ,Y 且位移域 X∈[0,slotmax] 可命中）
 *   ／WIDE_X（要 X>slotmax 才命中）／ALIAS（(zp),Y 之类，目标运行期定）。
 * 口径写死：读形态＝从 RAM 取值参与运算的助记符（含 RMW，它先读后写）。
 * 名册每条带 `md`/`abs`/`zp`＝动态层据此在执行前算有效地址（地址不在第二处手写）。
 * 纪律：不改已发表件；不命名 R-MOVE-2／R-MOVE-3；不连 Game::tick()。
 * 用法: node tools/r446_static.js [--lo 0x446] [--hi 0x44c] [--slotmax 6]
 *        [--json evidence/p5b64_r446_static_core.json] [--md evidence/p5b64_r446_static_core.md] */
const path=require("path"),fs=require("fs");
const WD=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const LO=NUM(arg("--lo","0x446")), HI=NUM(arg("--hi","0x44c")), SLOTM=NUM(arg("--slotmax","6"));
const H4=(n)=>n.toString(16).padStart(4,"0");
const PROFILE={"0446..044c":"core","0446..044f":"adj","0446..0458":"edge"}[H4(LO)+".."+H4(HI)]
  ||("custom:"+H4(LO)+".."+H4(HI));
const SS=require("./selector_static.js");
const P=SS.P;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const L4=(n)=>"log$"+Number(n).toString(16).padStart(4,"0");
const BANK=(ph)=>(ph>>13);
/* 读形态：这些助记符会把目标字节的值取进运算（RMW 也算，它先读后写） */
const READ=new Set(["lda","ldx","ldy","cmp","cpx","cpy","bit","adc","sbc","and","ora","eor",
  "inc","dec","asl","lsr","rol","ror"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const INDIRECT_MD=new Set(["J","j","K","k","I"]);
const rows=[]; let walkBad=0, instrs=0, spans=0;
for(const r of SS.routines){ for(const [lo,hi] of r.spans){ spans++; let ph=lo;
  while(ph<hi&&ph<P.length){ let d; try{ d=SS.dec(ph); }catch(e){ walkBad++; break; }
    if(!(d.len>0)){ walkBad++; break; }
    instrs++;
    const mn=(d.mn||"").toLowerCase();
    if(READ.has(mn)){
      let cls=null,tgts=[],note="";
      if(d.md==="a"||d.md==="aa"){ const t=d.abs;
        if(t!==undefined&&t>=LO&&t<=HI){ cls="EXACT"; tgts=[t]; } }
      else if(d.md==="A"||d.md==="aax"||d.md==="aay"){ const b=d.abs;
        if(b!==undefined){ const idx=(d.md==="aay")?"Y":"X"; const inSlot=[],inWide=[];
          for(let x=0;x<256;x++){ const t=(b+x)&0xffff; if(t>=LO&&t<=HI){ (x<=SLOTM?inSlot:inWide).push(t); } }
          if(inSlot.length){ cls="INDEX_SLOT"; tgts=[...new Set(inSlot)]; note="变址寄存器 "+idx; }
          else if(inWide.length){ cls="WIDE_X"; tgts=[...new Set(inWide)];
            note="需 "+idx+">"+SLOTM+" 才命中（槽域外）"; } } }
      else if(INDIRECT_MD.has(d.md)){ cls="ALIAS"; const pz=P[ph+1]; tgts=[];
        note="指针 $"+pz.toString(16).padStart(2,"0")+":$"+((pz+1)&0xff).toString(16).padStart(2,"0")+"（目标运行期定）"; }
      if(cls){ const d2=SS.dec(ph);
        rows.push({ph,log:L4(ph),bank:BANK(ph),mn,len:d.len,text:d.text,cls,rmw:RMW.has(mn),md:d.md,abs:d.abs,zp:d.zp,
          tgt:tgts.map((t)=>"$"+t.toString(16).padStart(4,"0")),note,
          routine:r.name,domain:r.domain,selfBad:(d2.text!==d.text?("复解码不一致:"+d2.text):undefined)}); } }
    ph+=d.len; } } }
rows.sort((a,b)=>a.ph-b.ph);
const byCls={}; for(const r of rows) byCls[r.cls]=(byCls[r.cls]||0)+1;
const byRoutine={}; for(const r of rows) byRoutine[r.routine]=(byRoutine[r.routine]||0)+1;
const guardSites=rows.filter((r)=>/lda \$0446,X/.test(r.text));
const out={profile:PROFILE,range:["$"+LO.toString(16),"$"+HI.toString(16)],slotMax:SLOTM,
  counts:{spans,instrs,stations:rows.length,byCls,walkBad,rmwStations:rows.filter((r)=>r.rmw).length,
    guardLikeSites:guardSites.length},
  guardSites:guardSites.map((r)=>({ph:H5(r.ph),log:r.log,text:r.text,routine:r.routine,cls:r.cls})),
  byRoutine,stations:rows.map((r)=>({...r})),
  note:{readMechanism:"编译模式下 bus.read 看不见指令取数 ⇒ 读侧只能逐站钩 cpu.compiled[ph]＋执行前算 ea",
    busReadProbe:"1200 帧 tape_play1：bus.read 命中 $0446..$044c 共 7 次，全部 ph$1fd7d（init 读-改-写）"}};
fs.writeFileSync(arg("--json",path.join(WD,"evidence/p5b64_r446_static_core.json")),JSON.stringify(out,null,1));
const md=[]; md.push("# P5b64 静态层：$"+LO.toString(16)+"..$"+HI.toString(16)+" 读形态名册（对齐行走＋bank 归属）\n");
md.push("\n口径：区间 "+out.range.join("..")+"，槽域 X∈[0,"+SLOTM+"]；已证例程 "+SS.routines.length+" 个 / "+spans+" 段 / 对齐指令 "+instrs+" 条；RMW 也算读（先读后写）。\n");
md.push("\n| 站 | log | bank | 指令 | 类 | RMW | 目标 | 例程 |\n|---|---|---|---|---|---|---|---|\n");
for(const r of rows) md.push("| "+H5(r.ph)+" | "+r.log+" | "+r.bank+" | `"+r.text+"` | "+r.cls+" | "+(r.rmw?"是":"")
  +" | "+(r.tgt.length?r.tgt.join(" "):"运行期")+" | "+r.routine+" |\n");
md.push("\n分类计数 "+JSON.stringify(byCls)+"；走段异常中断 "+walkBad+" 次；守卫形态 `lda $0446,X` 站 "+guardSites.length+" 条。\n");
fs.writeFileSync(arg("--md",path.join(WD,"evidence/p5b64_r446_static_core.md")),md.join(""));
console.log(JSON.stringify(out.counts));
console.log("guardSites="+guardSites.map((g)=>g.ph+"/"+g.routine).join(" "));
console.log("stations="+rows.length);
