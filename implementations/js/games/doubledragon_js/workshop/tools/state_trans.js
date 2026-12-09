"use strict";
/* P5b16 状态转换例程的写入面（取证，零规则落地）。
 * 起因：P5b15 把 `$6C,x` 归给第二环（54/54 站点在 phys bank9）⇒「环1 侧的 per-slot 状态字节」
 * 反而没有着落。本批换问法：**状态号到底存在哪**。线索是 stateNN_* 这批例程的尾巴一律
 * `LDA #$NN / JSR $A370`（或 `JMP $9FBF`），而 $A370 把 A 当作**表 $A390 的下标**（ASL ASL TAY），
 * 全程没有把 A 存进任何字节。若带内**从未**有任何写入把状态号存进某个 per-slot 字节，
 * 那「状态」就不是一个字节，而是「选择子 $43,x ＋ 由 $A390[state] 指来的参数流」这组字段。
 * 口径：挂点**按指纹字节找 phys 副本**（本带 mmc3 逐帧换 bank，log→phys 多对一），
 * 事件顺序用流下标；窗口＝$A370 入口钩子 开、其 `LDX $19` 尾指令 关（SP 回落兜底）。
 * 采集与分析分离：本文件只采集＋打印量具自证；分析在 tools/state_trans2.js（离带，读 jsonl）。
 * 用法: node tools/state_trans.js --frames 6000 --win 3227-6000 --json /tmp/st.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.bus.cpu||ours.cpu, bus=ours.bus;
const logs=[],miss=[];
const h4s=(n)=>"$"+n.toString(16).padStart(4,"0");
/* ── ① 调度层 lap（口径同 P5b12–P5b15：cpu.onEnd）＋ ② 「正在执行的指令址」 ──────
 * onEnd 在半条指令**之后**触发，此时 cpu.pc 已经是**下一条**指令址。因此
 *   正在执行的那条指令 ＝ 上一次 onEnd 观察到的那个「下一条」。
 * 本批两次踩坑都在这一点上（详见证据文档 §2）：
 *   v1 首版在 bus.write 里现取 physOf(cpu.pc) ⇒ 右移一格，写指令文本全是乱码；
 *   v1 次版改成 onEnd 里 execPh=nextPh;nextPh=p ⇒ 仍然右移一格（写入发生在
 *   本条指令内部、本条指令的 onEnd 之前，那时 execPh 还停在**上一条**）。
 * v2 口径：atPh ＝ 上一次 onEnd 看到的 pc（＝本条指令址），写入瞬间直接取它。 */
let frame=0, lap=-1, atPh=-1, prevSp=-1;
let nmiEntries=0, inNmi=0, rtiSeen=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xFC43) lap++;
  atPh=cpu.physOf(cpu.pc);
  if(prevSp>=0){ const d=(cpu.sp-prevSp)&0xff;
    if(d===3){ rtiSeen++; if(inNmi>0) inNmi--; } }   /* 单条指令让 SP +3 只有 RTI */
  prevSp=cpu.sp; oe(); };
/* NMI 进入：machine 的 hijackNmi 只在 interruptSequence 内部被调用，返回真＝这次中断
 * 抢到了 NMI 向量（见 boards/dd2/machine.js:60 与 mos6502.js:128-138）⇒ 用它数 NMI 最准。 */
const oh=cpu.hijackNmi; cpu.hijackNmi=()=>{ const r=oh(); if(r){ nmiEntries++; inNmi++; } return r; };
/* ── 找 $A370 的 phys 副本：指纹 ASL A / ASL A / TAY / LDA $A390,Y ───────────── */
const SIG=[0x0a,0x0a,0xa8,0xb9,0x90,0xa3];
const ents=[];
for(let ph=0;ph+6<SS.P.length;ph++){ let ok=true;
  for(let k=0;k<6;k++) if(SS.P[ph+k]!==SIG[k]){ ok=false; break; }
  if(ok) ents.push(ph); }
if(!ents.length) throw new Error("找不到 $A370 指纹副本");
const CLOSEOFF=0x1d;   /* ph+0x1d = LDX $19（尾） */
let open=null;
for(const ph of ents){ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled",ph:ph.toString(16)}); continue; }
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)){
      const sp=c.sp, ra=m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8);
      const ra2=m[0x100+((sp+3)&0xff)]|(m[0x100+((sp+4)&0xff)]<<8);
      /* 活栈帧走查（结构判据，不依赖 RTI 探测）：从入口 SP 往上取 12 个返回址，
       * 逐个映射到已证例程；只要有一帧落在 interrupts 属主里，这条转换就整个跑在 NMI 服务期内。
       * 为什么不用 inNmi 计数：hijackNmi 计数与「SP+3 ＝ RTI」配对在 2000 帧里差 55 次
       * （1907 vs 1852），漏配会让 inNmi 卡在正数上 ⇒ 计数只能当旁证，不能当判据。 */
      const chain=[]; let nmiChain=0;
      for(let k=1;k<=24;k++){ const idx=(c.sp+k)&0xff; if((c.sp+k)&0x100) break;
        const ra=m[0x100+idx]|(m[0x100+((idx+1)&0xff)]<<8); if(ra<0x8000) continue;
        const r=SS.routineAt(cpu.physOf(ra)); if(!r) continue;
        chain.push(h4s(ra)+":"+r.name); if(chain.length>=12) break; }
      for(const f2 of chain){ const nm=f2.split(":")[1]; const rr=SS.routineByName.get(nm);
        if(rr&&rr.domain==="interrupts"){ nmiChain=1; break; } }
      open={t:"T",f:frame,lap,ph,st:c.a,x:c.x,y:c.y,tick0:ticks,sp,ra,rap:cpu.physOf(ra),ra2,ra2p:cpu.physOf(ra2),
            s19:m[0x19],s3b:m[0x3b],sel:m[0x43+c.x],selpre:m[0x43+c.x],
            nmi0:nmiEntries,nmiIn:inNmi,chain,nmiChain,w:[],deeper:0}; }
    orig(c); };
  const cl=ph+CLOSEOFF, o2=cpu.compiled[cl];
  /* 尾指令是 **LDX $19 零页变体 A6 19**（长度 2），不是 AE 19 00 —— 本仓 dec() 打印成
   * 「ldx $19」两种形态 alike，凭打印猜 opcode 会挂错点（本批首跑就是因此 0 条记录）。 */
  if(!(SS.P[cl]===0xa6&&SS.P[cl+1]===0x19)){ miss.push({neg:"close_not_ldx19zp",ph:cl.toString(16),
    bytes:[...SS.P.subarray(cl,cl+3)].map(b=>b.toString(16)).join(" ")}); continue; }
  if(!o2){ miss.push({neg:"no_compiled_close",ph:cl.toString(16)}); continue; }
  cpu.compiled[cl]=(c)=>{ if(open){ open.sel=m[0x43+open.x]; open.how="ldx19"; open.ntick=ticks-open.tick0; logs.push(open); open=null; } o2(c); }; }
/* 窗口只由**尾指令 `LDX $19` 的执行**关闭。
 * v1 的「SP 回落到入口值」兜底看着无害，实际**每条转换都在第一个被调例程的 RTS 上提前关闭**
 * （$A370 体是直线代码：LDX $19 之前有两个 JSR，第一个 $9F98 的 RTS 一执行完 SP 就回到入口值）
 * ⇒ v1 的写入面根本看不见第二个被调例程 $9DE5(flag_mirror_clamp，写 $00c7,Y)——
 * 「SP 回落 ＝ 本例程返回」这个等式在直线代码里根本不成立，v1 把它当成了闭合判据。
 * $A370 没有提前返回（体内无反跳分支，静态可见），所以尾指令钩子必然命中；SP 回落只留作
 * 看门狗（ ticks 超阈值仍未闭合 ⇒ 单独记 how=timeout 并打印，不当正常口径用）。 */
let ticks=0, timeouts=0;
const oeClose=cpu.onEnd;
cpu.onEnd=()=>{ ticks++; if(open){ if(cpu.sp<open.sp) open.deeper=1;
    if(ticks-open.tick0>20000){ timeouts++; open.sel=m[0x43+open.x]; open.how="timeout";
      open.ntick=ticks-open.tick0; logs.push(open); open=null; } }
  oeClose(); };
/* ── 写入面：窗口内所有内部 RAM（<$0800）的总线写；$0100-$01FF 是硬件栈，单独打标 ──
 * v1 用 addr<0x600 且没区分栈页：SP 常年在 $01F5 附近 ⇒ `JSR $9F98` 推回来的返回址
 * 被当成「疑似 per-slot 流指针 $1F4:$1F5」读进表里（v1 误判，见 §2）。
 * 同时放宽到 <$0800：$0728/$0730/$07BF/$07C8 这批 per-slot 字段在 $07xx，v1 的窗口看不见。 */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ if(open&&addr<0x800&&inWin(frame)){ const ph=atPh;
    const r=ph>=0?SS.routineAt(ph):null; const d=ph>=0?SS.dec(ph):null;
    open.w.push({a:addr,pre:m[addr],post:value,ph,nmi:inNmi>0?1:0,
      stk:(addr>=0x100&&addr<0x200)?1:0,x:cpu.x,y:cpu.y,
      txt:d?d.text.trim():null,mn:d?d.mn:null,own:r?r.name:null}); }
  return ow(addr,value); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
const out=arg("--json","/tmp/st.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
/* ── 量具自证（分析在 state_trans2.js）─────────────────────────────────────── */
const pad=(s,n)=>String(s).padEnd(n," "),p2=(s,n)=>String(s).padStart(n," ");
console.log("# P5b16 采集器：状态转换 $A370 写入面　指纹副本="+ents.map(p=>"ph$"+p.toString(16)).join(",")
  +" 缺编译壳="+JSON.stringify(miss)+"　转换次数="+logs.length+"（帧窗 "+S0+".."+(S1-1)+"）");
console.log("## [C1] 量具自证：写入瞬间的指令必须是写类指令（口径 v2＝上一次 onEnd 看到的 pc）");
const WRITERS=new Set(["sta","stx","sty","sax","sha","tas","sxg","dec","inc","asl","lsr","rol","ror","jsr","pha","php"]);
const bad=new Map(); let nW=0,nStack=0,nNmi=0;
for(const t of logs) for(const w of t.w){ nW++; if(w.stk)nStack++; if(w.nmi)nNmi++;
  if(WRITERS.has(w.mn)) continue;
  const k=(w.mn||"<undec>")+" @"+"ph$"+(w.ph>>>0).toString(16)+(w.stk?"  [硬件栈]":"  [字段]");
  bad.set(k,(bad.get(k)||0)+1); }
console.log("  总线写总数="+nW+"  其中硬件栈($0100-$01ff)="+nStack+"  发生在 NMI 服务期内="+nNmi
  +"　非写类指令归属="+[...bad.values()].reduce((a,b)=>a+b,0)+" 例");
if(bad.size) for(const [k,v] of [...bad.entries()].slice(0,10)) console.log("    反例 "+pad(k,22)+v);
console.log("## [C2] 窗口闭合口径");
const how=new Map(); for(const t of logs) how.set(t.how,(how.get(t.how)||0)+1);
console.log("  闭合方式="+[...how.entries()].map(([k,v])=>k+"×"+v).join(" ")
  +"　NMI 进入总数="+nmiEntries+"  RTI 总数="+rtiSeen+"  看门狗超时="+timeouts);
{ const nt=logs.map(l=>l.ntick||0).sort((a,b)=>a-b);
  console.log("  单窗口跨度（onEnd 拍数）：min="+nt[0]+" 中位="+nt[nt.length>>1]+" max="+nt[nt.length-1]); }
const wn=logs.map(t=>t.w.filter(w=>!w.stk).length).sort((a,b)=>a-b);
console.log("  单窗口字段写条数：min="+wn[0]+" 中位="+wn[wn.length>>1]+" max="+wn[wn.length-1]
  +" 合计="+wn.reduce((a,b)=>a+b,0));
{ const byChain=logs.map(t=>t.nmiChain).reduce((a,b)=>a+b,0), byCnt=logs.map(t=>t.nmiIn>0?1:0).reduce((a,b)=>a+b,0);
  let agree=0; for(const t of logs) if((t.nmiIn>0?1:0)===t.nmiChain) agree++;
  console.log("  窗口上下文两种判据：活栈帧落在 interrupts 属主＝"+byChain+"/"+logs.length
    +"；inNmi 计数>0＝"+byCnt+"/"+logs.length+"；两判据一致＝"+agree+"/"+logs.length);
  const ch=new Map(); for(const t of logs){ const k=(t.chain||[]).slice(0,3).join(" < ");
    ch.set(k,(ch.get(k)||0)+1); }
  console.log("  活栈帧前三帧（top 6）：");
  for(const [k,v] of [...ch.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6)) console.log("    "+v+"×  "+k); }
console.log("  入参 X vs $19（环1 槽号）：X==$19 的窗口="+logs.filter(t=>t.x===t.s19).length
  +" / "+logs.length+"　$3B==$19 的窗口="+logs.filter(t=>t.s3b===t.s19).length);
