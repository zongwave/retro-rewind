"use strict";
/* P5b16 离带分析层：读 tools/state_trans.js 采到的 jsonl，把「一次状态转换到底写了什么」摊成表。
 * 五张主表分别回答：写手指令是谁([S1])、落点是 per-slot 数组还是标量([S2])、
 * 每个状态的字段签名([S3])、状态号有没有被存进某个字节([S5])、以及噪声怎么分层([S8])。
 * 静态闭包只用于「核心写手 / 抢占噪声」分层，不用于任何归属结论。
 * 用法: node tools/state_trans2.js /tmp/st.jsonl */
const fs=require("fs");
const SS=require("./selector_static.js");
const file=process.argv[2]||"/tmp/st.jsonl";
const recs=fs.readFileSync(file,"utf8").trim().split("\n").filter(Boolean).map(l=>JSON.parse(l));
const pad=(s,n)=>String(s).padEnd(n," "),p2=(s,n)=>String(s).padStart(n," "),
      hx=n=>"$"+n.toString(16), h4=n=>"$"+n.toString(16).padStart(4,"0");
const cnt=(mp,k,d)=>{ const v=(mp.get(k)||0)+d; mp.set(k,v); };
/* 窗口身份统一口径＝帧|链圈|入参 X；[S1]/[S3]/[S5] 共用（少了 lap 会把跨链圈的同帧同槽并成一个） */
const winKey=(t)=>t.f+"|"+t.lap+"|"+t.x;
const top=(mp,n)=>[...mp.entries()].sort((a,b)=>b[1]-a[1]).slice(0,n).map(([k,v])=>k+"×"+v).join(" ");
/* ── 静态调用闭包（从 ph$a370 起，线性走体＋JSR/JMP 跳转；仅用于分层）──────────── */
/* 本核 SPEC 的模式字母「a」＝绝对地址(3 字节)，paramlife 的 dec() 把它当累加器，
 * 所以 JSR/JMP 的目标在 SS.dec 里补成了 abs（selector_static 头注）——本函数一律用 d.abs。
 * 逻辑址→物理址：同一个 16K PRG 组里 $8000 侧是偶块、$A000 侧是奇块（p2log 同口径）。 */
const logToPh=(here,log)=>((here>>14)<<14)|((log>=0xa000)?0x2000:0)|(log&0x1fff);
function closure(entry){ const seen=new Set(), owners=new Set(), Q=[entry]; let nodes=0;
  while(Q.length&&nodes<60000){ const st=Q.shift(); if(seen.has(st))continue; seen.add(st); let ph=st;
    for(let k=0;k<1024;k++){ if(nodes++>60000)break; seen.add(ph); const d=SS.dec(ph); const r=SS.routineAt(ph);
      if(r) owners.add(r.name);
      const tgt=(d.abs!==undefined)?d.abs:d.target;
      if(d.mn==="jsr"){ if(tgt>=0x8000){ const q=logToPh(ph,tgt); if(q<SS.P.length) Q.push(q); } ph+=d.len; continue; }
      if(d.mn==="jmp"){ if(tgt>=0x8000){ ph=logToPh(ph,tgt); continue; } ph+=d.len; continue; }
      if(d.target!==undefined&&["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"].includes(d.mn)){
        const q=logToPh(ph,d.target); if(q<SS.P.length) Q.push(q); }   /* 条件分支也进闭包：
          $9F98 的 and #$7f/sta $43,X 支路只能靠 bne $9FB1 到达，不跟分支就会把它误判成噪声 */
      if(["rts","rti","brk","kil","jmpi"].includes(d.mn)) break;
      ph+=d.len; } }
  return {seen,owners}; }
const CL=closure(0xa370);
const inCore=(w)=>CL.seen.has(w.ph);
/* ── 写手指令的寻址形态：base＋索引寄存器，用于 per-slot/标量判定 ─────────────── */
const IDXREG={X:"x",Y:"y",A:"x",B:"y"};   /* 模式字母 A＝abs,X  B＝abs,Y */
const STORE=new Set(["sta","stx","sty","sax","sha","dec","inc","asl","lsr","rol","ror"]);
function form(w){ const d=SS.dec(w.ph); const base=(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:d.abs;
  return {d,base,idx:IDXREG[d.md]||null,mode:d.md}; }
const rows=[]; let nField=0,nStack=0,nNmiW=0;
for(const t of recs) for(const w of t.w){ if(w.stk){nStack++;continue;} nField++; if(w.nmi)nNmiW++;
  const f=form(w); rows.push({t,w,f,core:inCore(w)}); }
console.log("# P5b16 离带分析　输入="+file+"　窗口="+recs.length+"　总线写="+(nField+nStack)
  +"（字段 "+nField+"／硬件栈 "+nStack+"）　闭包指令数="+CL.seen.size+" 闭包例程数="+CL.owners.size);
/* ── [S1] 写手指令归并（字段面，含噪声，先看清都有谁）───────────────────────── */
console.log("## [S1] 字段面按写手指令形态归并（core＝在 $A370 静态调用闭包内）");
{ const g=new Map();
  for(const r of rows){ const k=r.w.txt+"  ["+r.w.own+"]"; let e=g.get(k);
    if(!e){ e={n:0,core:0,nmi:0,addrs:new Map(),vals:new Map(),wins:new Set(),stk:0}; g.set(k,e); }
    e.n++; if(r.core)e.core++; if(r.w.nmi)e.nmi++; e.wins.add(winKey(r.t));
    cnt(e.addrs,hx(r.w.a),1); cnt(e.vals,r.w.post.toString(16),1); }
  for(const [k,e] of [...g.entries()].sort((a,b)=>b[1].n-a[1].n).slice(0,40))
    console.log("  "+pad(k,34)+" n="+p2(e.n,5)+" core="+p2(e.core,5)+" nmi~="+p2(e.nmi,4)
      +" 窗口="+p2(e.wins.size,4)+" 落点="+[...e.addrs.entries()].sort((a,b)=>b[1]-a[1]).slice(0,4).map(([a,v])=>a+"×"+v).join(" ")
      +" 值="+[...e.vals.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6).map(([v,c])=>v).join(",")); }
/* ── [S2] per-slot 数组 vs 标量：落点地址 == 基址＋索引寄存器？ ────────────────── */
console.log("## [S2] 落点身份：每条写手指令的 落点-基址 是否等于写入瞬间的索引寄存器（core 写手）");
{ const g=new Map(); let viol=0;
  for(const r of rows){ if(!r.core) continue; const f=r.f;
    if(!STORE.has(f.d.mn)) continue;
    const off=r.w.a-(f.base||0); const exp=f.idx?r.w[f.idx]:0;
    if(off!==exp){ viol++; if(viol<=8) console.log("   违例 f"+r.t.f+" "+"ph$"+r.w.ph.toString(16)+" "+r.w.txt
      +" 落点="+hx(r.w.a)+" 基址="+(f.base===undefined?"?":hx(f.base))+" off="+off+" 期望="+(f.idx?r.w[f.idx]+"("+f.idx+")":"0")); }
    const key=f.d.mn+" "+(f.idx?("$"+(f.base||0).toString(16)+","+f.idx.toUpperCase()):((f.d.md==="a"||f.d.md==="z")?"$"+(f.base||0).toString(16):f.d.text));
    let e=g.get(key); if(!e){ e={n:0,per:0,slot:new Set(),vals:new Map(),mode:f.d.md,base:f.base,idx:f.idx,own:new Set()}; g.set(key,e); }
    e.n++; if(off===(f.idx?r.w[f.idx]:0)) e.per++; e.slot.add(off); cnt(e.vals,r.w.post.toString(16),1); e.own.add(r.w.own); }
  console.log("  寻址判定违例="+viol+"（非 0 ⇒ 本表的数组身份不可信）");
  for(const [k,e] of [...g.entries()].sort((a,b)=>b[1].n-a[1].n)){
    const kind=!e.idx?"标量(零页/绝对，无索引)":(e.per===e.n?"per-slot(base+"+e.idx.toUpperCase()+")":"per-slot? 混合");
    console.log("  "+pad(k,22)+kind.padEnd(24)+" n="+p2(e.n,5)+" 命中="+p2(e.per,5)
      +" 索引值集合={"+[...e.slot].sort((a,b)=>a-b).join(",")+"} 值分布="+top(e.vals,7)
      +"  属主="+[...e.own].join(",")); } }
/* ── [S2b] 同一批字节被两套索引寄存器写：索引值是否都等于环1 槽号 $19 ───────── */
console.log("## [S2b] 索引一致性：写手指令的 落点-基址 与 环1 槽号 $19 / 窗口入参 X 是否同值");
{ const g=new Map();
  for(const r of rows){ if(!r.core) continue; const f=r.f; if(!f.idx) continue;
    const off=r.w.a-(f.base||0); const key=(f.base===undefined?"?":hx(f.base))+" <- "+f.d.mn+","+f.idx.toUpperCase();
    let e=g.get(key); if(!e){ e={n:0,eqX:0,eq19:0,eqXY:0}; g.set(key,e); }
    e.n++; if(off===r.t.x)e.eqX++; if(off===r.t.s19)e.eq19++; if(r.w[f.idx]===r.t.s19)e.eqXY++; }
  for(const [k,e] of [...g.entries()].sort((a,b)=>b[1].n-a[1].n))
    console.log("  "+pad(k,26)+" n="+p2(e.n,5)+"  落点-基址==窗口X: "+e.eqX+"/"+e.n
      +"   落点-基址==$19: "+e.eq19+"/"+e.n+"   写入瞬间索引寄存器==$19: "+e.eqXY+"/"+e.n); }
/* ── [S3] 状态号 → 字段签名（core 写手，按基址数组）────────────────────────── */
console.log("## [S3] 状态号→写入签名（core 写手；数组按基址归并，标量单列）");
{ const by=new Map();
  for(const r of rows){ if(!r.core) continue; const f=r.f; const key=f.idx?("$"+(f.base||0).toString(16)+",X".replace("X",f.idx.toUpperCase())):hx(f.base||0);
    let s=by.get(r.t.st); if(!s){ s={n:0,f:new Map(),wins:new Set(),adv:0}; by.set(r.t.st,s); }
    if(!s.wins.has(winKey(r.t))) { s.wins.add(winKey(r.t));
      if(r.t.w.some(w=>w.a===0x55+(r.t.x)&&w.mn==="sta")) s.adv++; }
    let e=s.f.get(key); if(!e){ e={n:0,v:new Map()}; s.f.set(key,e); } e.n++; cnt(e.v,r.w.post.toString(16),1); }
  let allW=new Set(),advW=new Set(),tailW=new Set(),clampW=new Set();
  for(const t of recs){ const k=winKey(t); allW.add(k);
    if(t.w.some(w=>w.a===0x55+t.x&&!w.stk&&w.mn==="sta")) advW.add(k);
    if(t.w.some(w=>w.txt==="sta $c7,X"&&!w.stk)) tailW.add(k);
    if(t.w.some(w=>w.txt==="sta $00c7,Y"&&!w.stk)) clampW.add(k); }
  console.log("  合计：窗口="+allW.size+"　流推进(sta $55,X 装载)="+advW.size+"/"+allW.size
    +"　$C7 clamp($00c7,Y，$9DE5)="+clampW.size+"/"+allW.size
    +"　流尾 $C7,X 装载(与流推进同步)="+tailW.size+"/"+allW.size);
  for(const [st,s] of [...by.entries()].sort((a,b)=>b[1].n-a[1].n)){
    console.log("  st="+pad(hx(st),6)+" 窗口="+s.wins.size+"　其中推进了参数流的(写进 $55,X)="+s.adv);
    for(const [k,e] of [...s.f.entries()].sort((a,b)=>b[1].n-a[1].n))
      console.log("      "+pad(k,10)+" 写="+p2(e.n,5)+" 值="+top(e.v,8)); } }
/* ── [S4] $29:$2C 是否恒等于表 $A390[4·st] ────────────────────────────────── */
console.log("## [S4] 参数流指针核对（idiom 口径：$29:$2A＝流程序基址，$2B:$2C＝计时表）：$29:$2A / $2B:$2C 是否 == 表 $A390 的第 4·st 项");
{ let hit=0,miss=0,seen=new Map();
  for(const t of recs){ const w29=t.w.find(w=>w.a===0x29&&!w.stk), w2a=t.w.find(w=>w.a===0x2a&&!w.stk),
        w2b=t.w.find(w=>w.a===0x2b&&!w.stk), w2c=t.w.find(w=>w.a===0x2c&&!w.stk);
    if(!w29||!w2a||!w2b||!w2c){ miss++; continue; }
    const base=0xa390+4*t.st, ptr1=w29.post|(w2a.post<<8), ptr2=w2b.post|(w2c.post<<8),
          ref1=SS.P[base]|(SS.P[base+1]<<8), ref2=SS.P[base+2]|(SS.P[base+3]<<8);
    if(ptr1===ref1&&ptr2===ref2) hit++; else { miss++;
        if(miss<=5) console.log("   反例 f"+t.f+" st="+hx(t.st)+" 实测 "+h4(ptr1)+" "+h4(ptr2)+" 表 "+h4(ref1)+" "+h4(ref2)); }
    cnt(seen,hx(t.st)+" → "+h4(ptr1)+" / "+h4(ptr2),1); }
  console.log("  命中="+hit+" 反例/缺写="+miss);
  for(const [k,v] of [...seen.entries()].sort((a,b)=>b[1]-a[1])) console.log("    "+pad(k,30)+v+" 次");
  console.log("  表 $A390 体（0x68 字节，4 字节/状态号；lo,hi=流指针 参数1 参数2）");
  console.log("  （idiom/statesvc.js 已登记 TBL-$A390 为 64 项 4 字节；本批动态只用到 4 项）");
  for(let st=0;st<0x40;st++){ const b=0xa390+4*st;
    console.log("    st="+pad(hx(st),5)+"  "+[...SS.P.subarray(b,b+4)].map(x=>x.toString(16).padStart(2,"0")).join(" ")
      +"   指针="+h4(SS.P[b]|(SS.P[b+1]<<8))+"  参数="+hx(SS.P[b+2])+","+hx(SS.P[b+3])); } }
/* ── [S5] 状态号有没有被存进任何字节 ─────────────────────────────────────── */
console.log("## [S5] 状态号本身有没有被写进某个字节（core 字段写，post==st）");
{ const coreRows=rows.filter(r=>r.core); let any=0;
  const g=new Map(), perSlot=new Map(), denomW=new Map();
  for(const r of coreRows){ if(!r.f.idx) continue;
    const k=(r.f.base===undefined?"?":hx(r.f.base))+","+r.f.idx.toUpperCase()+" <- "+r.w.txt;
    if(!denomW.has(k)) denomW.set(k,new Set()); denomW.get(k).add(winKey(r.t)); }
  for(const r of coreRows){ if(r.w.post!==r.t.st) continue; const f=r.f; any++;
    cnt(g,hx(r.w.a)+" <- "+r.w.txt,1);
    if(f.idx) cnt(perSlot,(f.base===undefined?"?":hx(r.f.base))+","+f.idx.toUpperCase()+" <- "+r.w.txt,1); }
  console.log("  值等于状态号的 core 字段写="+any+" 例，占 core 字段写 "+coreRows.length
    +" 的 "+(100*any/coreRows.length).toFixed(1)+"%");
  for(const [k,v] of [...g.entries()].sort((a,b)=>b[1]-a[1]).slice(0,12)) console.log("    "+pad(k,34)+v);
  console.log("  「命中窗口 / 该形态覆盖窗口」——状态真存在某个字节里，这个比值应当是 1：");
  for(const [k,v] of [...perSlot.entries()].sort((a,b)=>b[1]-a[1])){
    const dw=(denomW.get(k)||new Set()).size;
    const hw=recs.filter(t=>t.w.some(w=>{ if(!inCore(w)||w.stk||w.post!==t.st) return false;
      const f=form(w); if(!f.idx) return false;
      return (f.base===undefined?"?":hx(f.base))+","+f.idx.toUpperCase()+" <- "+w.txt===k; })).length;
    console.log("    "+pad(k,34)+pad(v+" 例",10)+" 命中窗口="+p2(hw,4)+" / 覆盖窗口="+p2(dw,4)
      +" ＝ "+(hw/dw).toFixed(2)); }
  let z=0; for(const t of recs){ if(t.st===0) continue; if(t.w.some(w=>!w.stk&&inCore(w)&&w.post===t.st)) z++; }
  console.log("  按窗口计：st!=0 的窗口里存在「写入值==本窗口状态号」的="+z+" / "
    +recs.filter(t=>t.st!==0).length+"　⇒ 没有任何字节在每次换态时接收状态号");
  console.log("  特别检验 $43,x：post==st 且 落点==$43+X 的写入="
    +recs.reduce((a,t)=>a+t.w.filter(w=>w.a===0x43+t.x&&w.post===t.st).length,0)+" 例");
  console.log("  口径注：本带状态号只有 4 个取值（$0/$3/$15/$19），值相等很容易撞——判据用上面的比值，不用值相等。"); }
/* ── [S6] 反证检验与选择子变化明细 ─────────────────────────────────────── */
console.log("## [S6] P5b15 归属的反证检验＋选择子低 7 位变化明细");
{ const fa=new Map(),fa2=new Map(); for(const r of rows) cnt(r.core?fa:fa2,hx(r.w.a),1);
    const cn=(mp,a)=>(mp.get(a)||0);
    console.log("  （core 写手 / 闭包外噪声 分列）");
  console.log("  字段面出现次数  $6C core="+cn(fa,"$6c")+"/噪声 "+cn(fa2,"$6c")
    +"　$6A core="+cn(fa,"$6a")+"/噪声 "+cn(fa2,"$6a")
    +"　$43 core="+cn(fa,"$43")+"/噪声 "+cn(fa2,"$43")
    +"　$19 core="+cn(fa,"$19")+"/噪声 "+cn(fa2,"$19")+"（环1 槽号，core 必须为 0）"
    +"　$3B core="+cn(fa,"$3b")+"/噪声 "+cn(fa2,"$3b")
    +"　$0316 core="+cn(fa,"$316")+"  $030F core="+cn(fa,"$30f"));
  let ch=0; const ex=[];
  for(const t of recs){ if((t.selpre&0x7f)===(t.sel&0x7f)) continue; ch++;
    if(ex.length<8) ex.push("f"+t.f+" lap"+t.lap+" st="+hx(t.st)+" X="+t.x+" "+t.selpre+"→"+t.sel
      +" 写手="+(t.w.filter(w=>w.a===0x43+t.x&&!w.stk).map(w=>w.txt+"@ph$"+w.ph.toString(16)+"["+w.own+"]").join("+")||"窗口外")); }
  console.log("  选择子低 7 位在窗口内变化="+ch+" / "+recs.length+"（不变="+(recs.length-ch)+"）");
  for(const e of ex) console.log("    "+e); }
/* ── [S7] 调用面 ─────────────────────────────────────────────────────── */
console.log("## [S7] 请求方（栈上返回址）× 状态号");
{ const g=new Map();
  for(const t of recs){ const nm=(SS.routineAt(t.rap)||{}).name||("ph$"+t.rap.toString(16));
    const nm2=(SS.routineAt(t.ra2p)||{}).name||("ph$"+t.ra2p.toString(16));
    cnt(g,hx(t.st)+"  ra="+h4(t.ra)+"["+nm+"]  ra2="+h4(t.ra2)+"["+nm2+"]",1); }
  for(const [k,v] of [...g.entries()].sort((a,b)=>b[1]-a[1])) console.log("  "+pad(k,86)+v);
  const cs=new Map();
  for(const t of recs) for(const w of t.w) if(w.stk&&w.mn==="jsr"){ const d=SS.dec(w.ph);
    cnt(cs,w.txt+" → "+h4(d.abs!==undefined?d.abs:d.target)+"  ["+w.own+"]",1); }
  console.log("  窗口内的 JSR 调用（按硬件栈写还原，给控制流复核）：");
  for(const [k,v] of [...cs.entries()].sort((a,b)=>b[1]-a[1]).slice(0,12)) console.log("    "+pad(k,60)+v); }
/* ── [S8] 噪声分层：静态闭包 × 属主域 × inNmi 计数（三判据对账）───────────── */
console.log("## [S8] 噪声分层：写手是否在 $A370 调用闭包内 × 属主域 × inNmi 计数（旁证）");
{ const domOf=(w)=>{ const r=w.own?SS.routineByName.get(w.own):null; return r?r.domain:"<未归属>"; };
  const g=new Map();
  for(const r of rows){ cnt(g,"core="+(r.core?1:0)+" 属主域="+domOf(r.w),1); }
  console.log("  字段写 × 闭包 × 属主域："+top(g,12));
  const nout=new Map(); for(const r of rows) if(!r.core) cnt(nout,domOf(r.w)+" "+(r.w.own||"?"),1);
  console.log("  闭包外写手的属主（＝NMI/PPU 抢占噪声；全是 ppu/interrupts/sprites/camera 域 ⇒ 闭包判据自洽）："
    +top(nout,10));
  let mix=0; for(const r of rows) if(r.core&&(r.w.own?SS.routineByName.get(r.w.own):null)
      &&["interrupts","ppu","sprites","camera"].includes(SS.routineByName.get(r.w.own).domain)) mix++;
  console.log("  闭包内却属 NMI/PPU 域的写="+mix+"（应为 0，非 0 说明闭包过宽）");
  const ag=recs.filter(t=>(t.nmiIn>0?1:0)===t.nmiChain).length;
  console.log("  上下文判据对账：活栈帧落在 interrupts 属主的窗口="+recs.filter(t=>t.nmiChain).length+"/"+recs.length
    +"；inNmi 计数>0 的窗口="+recs.filter(t=>t.nmiIn>0).length+"/"+recs.length+"；两者一致="+ag+"/"+recs.length);
  console.log("  ⇒ 上下文以**活栈帧**为准（结构判据）；inNmi 计数只作旁证，它靠「SP+3 ＝ RTI」配对，"
    +"2000 帧探针里 NMI 进入 1907 次 / RTI 只认出 1852 次，漏配会把计数卡在正数上（见 §2 勘误）。"); }
/* ── [S9] 窗口口径自检 ─────────────────────────────────────────────── */
console.log("## [S9] 窗口闭合口径自检");
{ const how=new Map(); for(const t of recs) cnt(how,t.how||"未闭合",1);
  console.log("  闭合方式="+top(how,4));
  console.log("  $A370 尾两条指令（SP 兜底早关一条会不会丢写）：");
  for(let ph=0xa387;ph<0xa390;){ const d=SS.dec(ph); console.log("    ph$"+ph.toString(16)+"  "+d.text.trim()); ph+=d.len; }
  const nmiCut=recs.reduce((a,t)=>a+t.w.filter(w=>!w.stk&&!["sta","stx","sty","dec","inc","asl","lsr","rol","ror","jsr","pha","php"].includes(w.mn)).length,0);
  console.log("  字段面里非写类指令归属的写="+nmiCut+" 例（应为中断在指令边界抢入时压栈的那几条）"); }
/* ── [S11] 参数流游标 $5C,X 的推进形态（core 写手）─────────────────────── */
console.log("## [S11] 游标 $5C,X 与倒计时 $55,X 的推进形态");
{ const cur=new Map(), cd=new Map();
  for(const r of rows){ if(!r.core) continue; const f=r.f; if(f.base===0x5c)
      cnt(cur,r.w.pre+"→"+r.w.post+" ("+(f.d.mn)+")",1);
    if(f.base===0x55&&f.d.mn!=="dec") cnt(cd,r.w.pre+"→"+r.w.post+" ("+f.d.mn+")",1); }
  console.log("  $5C,X 写入前后值（前 12）："+top(cur,12));
  console.log("  $55,X 装载写入前后值（dec 之外，前 10）："+top(cd,10));
  let decNeg=0,decTot=0; for(const r of rows){ if(!r.core) continue; const f=r.f;
    if(f.base===0x55&&f.d.mn==="dec"){ decTot++; if((r.w.post&0x80)&&!(r.w.pre&0x80)) decNeg++; } }
  console.log("  $55,X 的 DEC：总线写="+decTot+"（每次执行两条）　其中「由非负翻成负」(post 置 bit7 且 pre 未置)="+decNeg); }
/* ── [S10] 静态普查：调用 $A370 / $9FBF 的站点与状态号（不依赖本带）───────── */
console.log("## [S10] 静态普查：调用 $A370 / $9FBF 的站点与状态号（全 PRG 平面，不依赖本带）");
{ const DEF=new Set(["lda","ldy","ldx","tya","txa","tax","tay","pla","iny","dey","inx","dex"]);
  const sites=[];
  for(let i=0;i+2<SS.P.length;i++){ const op=SS.P[i];
    const isA=(op===0x20&&SS.P[i+1]===0x70&&SS.P[i+2]===0xa3);
    const isF=(op===0x20&&SS.P[i+1]===0xbf&&SS.P[i+2]===0x9f);
    const isJ=(op===0x4c&&SS.P[i+1]===0xbf&&SS.P[i+2]===0x9f);
    if(!isA&&!isF&&!isJ) continue;
    /* A 的来源只能正向定址：反向逐字节猜不自定界。取所有「正向着陆恰好落在站点上」的起点，
     * 各起点对最后一条 A 定义指令给同一个答案才算可靠，否则记 ambiguous。 */
    let src=null,amb=0,cands=0;
    for(const back of [1,2,3,4,5,6,7,8,10,12,16,20,24,32]){ const st0=i-back; if(st0<0) continue;
      let ph=st0,last=null,ok=false;
      for(let k=0;k<64;k++){ if(ph===i){ ok=true; break; } if(ph>i) break;
        const dd=SS.dec(ph); if(["rts","rti","brk","kil"].includes(dd.mn)) break;
        if(DEF.has(dd.mn)) last=dd; ph+=dd.len; }
      if(!ok||!last) continue;
      cands++; const s2=(last.mn==="lda"&&last.md==="i")?("lda #"+hx(last.imm)):last.text.trim();
      if(src===null) src=s2; else if(s2!==src) amb++;
      if(cands>=3) break; }
    const m=src&&src.match(/^lda #\$(\w+)$/);
    sites.push({ph:i,kind:isA?"jsr $a370":(op===0x4c?"jmp $9fbf":"jsr $9fbf"),
      st:m?parseInt(m[1],16):null,src:src||"?",amb,own:(SS.routineAt(i)||{}).name||null}); }
  const g=new Map(); for(const s of sites) cnt(g,(s.st===null?"A 来源非立即数":hx(s.st)),1);
  console.log("  站点总数="+sites.length+"（含同名异体多副本）　状态号分布="+top(g,20));
  const inband=new Map(); for(const t of recs) cnt(inband,hx(t.st),1);
  console.log("  带内出现的状态号="+top(inband,8)+"　⇒ 静态可见但带内未出现的状态号是幸存者偏差项");
  const badA=sites.filter(s=>s.amb).length;
  console.log("  多起点对齐不一致（A 来源不可判）的站点="+badA);
  console.log("  站点明细（ph／log／kind／A 来源／属主）：");
  for(const s of sites) console.log("    "+"ph$"+pad(s.ph.toString(16),8)+pad(s.kind,12)
    +pad("log="+h4(SS.p2log(s.ph)),13)+pad(s.src,20)+(s.amb?("【对齐分歧 "+s.amb+"】"):"  ")+s.own);
  { let mm=0,cc=0; for(const s of sites){ const m2=(s.own||"").match(/state([0-9a-f]{1,2})_/i);
      if(!m2||s.st===null) continue; cc++; if(parseInt(m2[1],16)!==s.st) mm++; }
    console.log("  已证例程名里的「stateNN」与站点实际状态号对不上的="+mm+"/"+cc
      +"　⇒ 例程名里的 stateNN 不是状态号，别拿名字当参数读"); }
  console.log("  带内实际命中的入口副本（来自采集窗口 ph 分布）："
    +top(new Map(recs.reduce((a,t)=>{cnt(a,"ph$"+t.ph.toString(16),1);return a;},new Map())),6)); }
