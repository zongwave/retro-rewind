"use strict";
/* P5b34 距离闸门的**语义与使能链** 动态层采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden／v3 契约／idiom；**不改 tools/loadsite.js／streamptr.js**，本文件独立）。
 *
 * 本量具只**记现场、不复算**：判定式的独立复算在 evidence/p5b34_recompute.py（两份实现互查）。
 * 挂点（全部来自本批静态层 tools/proxsite_static.js 的逐指令反汇编）：
 *   使能链  ph$0ad6b jsr $b14b（进 hit_target_gate 前）→ ph$0ad6e bcs（读返回后的 $04 与该门的 C）
 *           ph$0ad70 jsr $ad9b（进在场掩码前）→ 掩码两站 ph$0adae &=#$94 / ph$0adc3 &=#$62
 *   区域    ph$0b210 段0 入口（idiom 外壳）／ph$0b276 段1 入口（外壳）／ph$0b2d8 段2 入口／ph$0b33a 尾段入口
 *           三段"使能已通过"首条 ph$0b21a / ph$0b27c / ph$0b2de ⇒ 只有开闸才执行，用来分离"被调"与"被算"
 *   取补路  ph$0b344 绝对值子程入口＋入口栈顶 ⇒ 六条比较路里究竟是哪几条走了负数分支
 *   置位    ph$0b212 清 $05 ／ ph$0b266 bit0 ／ ph$0b2c8 bit1 ／ ph$0b32a bit2（pre/post）
 *   记录    六条记录写回 sta $03EE,X / sta $03E0,X（段0/1/2 各一对，段2 方向相反）
 *   出口    ph$0b340 clc ／ ph$0b342 sec ＋ 调用方 ph$0ad76 bcs 的 carry ＋ ph$0ad78 jsr $adc6（与 P5b33 同址互校）
 *   装载臂  ph$0adc6 入口 post 的 $23:$28 ⇒ 判定段2 的两个 A 轴是不是"上一次装载臂执行"的残留
 *   中断    prototype 上的 interruptSequence ⇒ 每个 NMI／IRQ／BRK 一条 [INT]（vector＋pc＋$1B），
 *           用来把"闸门调用窗口内的中断借用零页暂存"与"判定链自身改写"分开
 * 纪律：观测一律在 orig(c) **之前**取（post 字段一律带 p 号并单列口径）；静态清单≠运行清单；
 *      自检必须含"每层计数非零"（P5b33 教训：漏喂手柄会让整链零事件而挂钩自检仍全绿）。
 * 用法: node tools/proxsite.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/px.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* ── 挂点表（址＝phys；want＝该址应有的指令助记符）──────────────────────────── */
const SITE={
  0x0ad6b:["jsr","HT_pre 进 hit_target_gate_b14b 之前"],
  0x0ad6e:["bcs","HT_post hit_target_gate 返回后的 bcs"],
  0x0ad70:["jsr","PM 进 slot_presence_mask_apply 之前"],
  0x0ad73:["jsr","GT 距离闸门区域入口（jsr $b210）"],
  0x0ad76:["bcs","GB 调用方读闸门 carry"],
  0x0ad78:["jsr","CL 装载臂唯一入口（与 P5b33 同址互校）"],
  0x0b210:["lda","R0 段0 入口（外壳）"],
  0x0b21a:["lda","EN0 段0 使能已通过"],
  0x0b276:["lda","R1 段1 入口（外壳）"],
  0x0b27c:["lda","EN1 段1 使能已通过"],
  0x0b2d8:["lda","R2 段2 入口"],
  0x0b2de:["lda","EN2 段2 使能已通过"],
  0x0b33a:["lda","TL 尾段入口"],
  0x0b340:["clc","CX 出口 CLC（$05&7≠0 放行装载）"],
  0x0b342:["sec","CS 出口 SEC（三段全未命中）"],
  0x0b344:["lda","AB 绝对值子程入口（负数分支）"],
  0x0b212:["sta","W5C 清 $05"],
  0x0b266:["sta","W5B0 置 bit0"],
  0x0b2c8:["sta","W5B1 置 bit1（arm1 资格）"],
  0x0b32a:["sta","W5B2 置 bit2（arm2 资格）"],
  0x0b26f:["sta","RW0 段0 记 $03EE[$19]"], 0x0b273:["sta","RW0b 段0 记 $03E0[$19]"],
  0x0b2d1:["sta","RW1 段1 记 $03EE[$19]"], 0x0b2d5:["sta","RW1b 段1 记 $03E0[$19]"],
  0x0b333:["sta","RW2 段2 记 $03EE[$1A]"], 0x0b337:["sta","RW2b 段2 记 $03E0[$1A]"],
  0x0b14f:["sta","W4C hit_target_gate 入口清 $04 低三位"],
  0x0b1ab:["sta","W4B0 置 $04 bit0"], 0x0b1b9:["sta","W4B1 置 $04 bit1"],
  0x0b1e3:["sta","W4B2 置 $04 bit2"], 0x0b204:["sta","W4B1b 置 $04 bit1（敌侧尾）"],
  0x0adae:["sta","W4M19 在场掩码 $19 段 &=#$94"], 0x0adc3:["sta","W4M1A 在场掩码 $1A 段 &=#$62"],
  0x0b3e4:["sta","W4PT pair_table_ptr_gate &=#$cf"],
  0x0adc6:["ldx","AR 装载臂入口（取 post 的 $23:$28）"]};
const shells={};
{ for(const k of Object.keys(SITE).map(Number)){ const [want,why]=SITE[k]; const d=SS.dec(k);
    if(!(d&&d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(k)+"（"+why+"）应为 "+want+
      "，实为 "+((d&&d.text)||"?")+"  字节="+[SS.P[k],SS.P[k+1],SS.P[k+2]].map((v)=>v.toString(16).padStart(2,"0")).join(" "));
    shells[hex5(k)]={want,why,bytes:[SS.P[k],SS.P[k+1]].map((v)=>v.toString(16).padStart(2,"0")).join(" "),
      shell:cpu.compiled[k]&&cpu.compiled[k].__idioShell?1:0}; } }
/* ── 挂钩与记录 ─────────────────────────────────────────────────────────────── */
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
/* 中断序列挂钩：step() 里 NMI／IRQ／BRK 都走 interruptSequence(vector)，
 * 这是唯一入口 ⇒ 记一条 [INT]（vector＋进入时的 pc 与 $1B/$04）。
 * 动机：复算层的"阈值口径"校验发现少数窗口里 $1B 在段间被改成别处装载的残值，
 * 需要一条独立通道把"模型内改写"与"中断例程借用同一零页单元"分开。 */
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,lap,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:cpu.pc.toString(16),v1b:m[0x1b],v04:m[0x04],
   irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const chain=(c,n)=>{ const out=[]; for(let l=0;l<n;l++){ const sp=c.sp&0xff;
    const r=(m[0x100|((sp+2+2*l)&0xff)]<<8)|m[0x100|((sp+1+2*l)&0xff)];
    if(!r){ out.push(null); continue; }
    const ph=cpu.physOf((r-2)&0xffff);
    out.push("$"+r.toString(16)+"@"+(ph>=0?hex5(ph):"ram")+"/"+((ph>=0&&SS.routineAt(ph)||{}).name||"?")); }
  return out; };
const arr=(base)=>[0,1,2,3,4,5,6,7].map((i)=>m[base+i]);
/* 事件装入器：t/s/f 是保留字段，业务字段撞名当场炸（本批首跑 lastAR 里的 t＝$23 缓存值
 * 把事件类型覆盖掉，[AR] 计数假零；靠"每层计数非零"自检抓到，故再加一道结构性护栏）*/
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t)+"（业务字段与 t/s/f 撞名）");
  logs.push(rec); return rec; };
/* 区域入口快照：整页 0x00–0x2F（判定式的全部操作数与阈值）＋八槽的四个数组 */
const snapFull=()=>({zp:Array.from(m.slice(0,0x30)),c3c1:arr(0x03c1),c3cc:arr(0x03cc),
  c3e0:arr(0x03e0),c3ee:arr(0x03ee),a43:arr(0x43),a63:arr(0x63)});
let lastAR=null, lastW4=null;
for(const ph of Object.keys(SITE).map(Number)){
  const tag=SITE[ph][1].split(" ")[0];
  switch(tag){
    case "W5C": case "W5B0": case "W5B1": case "W5B2":{        /* $05 写站：pre/post */
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x05];
        orig(c); if(!on) return;
        logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),pre,post:m[0x05],s19:m[0x19],s1a:m[0x1a],
          v04:m[0x04],c0:chain(c,1)[0]}); }); break; }
    case "W4C": case "W4B0": case "W4B1": case "W4B2": case "W4B1b": case "W4M19": case "W4M1A": case "W4PT":{
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x04];
        orig(c); if(!on) return;
        const rec={s:es,t:tag,f:frame,lap,ph:hex5(ph),pre,post:m[0x04],s19:m[0x19],s1a:m[0x1a],
          p19:m[0x03cc+m[0x19]],p1a:m[0x03cc+m[0x1a]]};
        lastW4=rec; logs.push(rec); }); break; }
    case "RW0": case "RW1": case "RW2": case "RW0b": case "RW1b": case "RW2b":{   /* 目标记录写回 */
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
        const X=c.x, A=c.a, Y=c.y, s19=m[0x19], s1a=m[0x1a];
        orig(c); if(!on) return;
        logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),X,A,Y,s19,s1a,
          v3c1s:m[0x03c1+Y],pre3ee:m[0x03ee+X],pre3e0:m[0x03e0+X],c0:chain(c,1)[0]}); }); break; }
    case "AB":{                                                  /* 绝对值子程：入口＋谁调的 */
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
        if(on) logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),d29:m[0x29],d2a:m[0x2a],
          v1b:m[0x1b],s19:m[0x19],s1a:m[0x1a],c0:chain(c,1)[0]});
        orig(c); }); break; }
    case "AR":{                                                  /* 装载臂入口（post 口径）*/
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const s19=m[0x19], s1a=m[0x1a];
        orig(c); if(!on) return;
        lastAR=push({s:es,t:"AR",f:frame,lap,ph:hex5(ph),s19,s1a,
          c23:m[0x23],c24:m[0x24],c25:m[0x25],c26:m[0x26],c27:m[0x27],c28:m[0x28],
          c0e:m[0x0e],c0f:m[0x0f],c10:m[0x10],c11:m[0x11],c12:m[0x12]},"AR"); }); break; }
    case "HT_pre":{
      hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v04:m[0x04],v05:m[0x05],
          s19:m[0x19],s1a:m[0x1a],p19:m[0x03cc+m[0x19]],p1a:m[0x03cc+m[0x1a]],
          e19:m[0x03e0+m[0x19]],ee19:m[0x03ee+m[0x19]],e1a:m[0x03e0+m[0x1a]],ee1a:m[0x03ee+m[0x1a]],
          a43s:m[0x43+m[0x19]],a43p:m[0x43+m[0x1a]],c0:chain(c,1)[0]});
        orig(c); }); break; }
    case "HT_post":{                                   /* hit_target_gate 的返回现场 */
      hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v04:m[0x04],v05:m[0x05],
          carry:c.c?1:0,s19:m[0x19],s1a:m[0x1a],e19:m[0x03e0+m[0x19]],ee19:m[0x03ee+m[0x19]],
          e1a:m[0x03e0+m[0x1a]],ee1a:m[0x03ee+m[0x1a]]});
        orig(c); }); break; }
    case "PM":{
      hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v04:m[0x04],v05:m[0x05],
          s19:m[0x19],s1a:m[0x1a],p19:m[0x03cc+m[0x19]],p1a:m[0x03cc+m[0x1a]]});
        orig(c); }); break; }
    case "GT":{                                                  /* 区域入口：全量现场 */
      hook(ph,(c,orig)=>{ if(inWin(frame)) push(Object.assign({s:seq++,t:tag,f:frame,lap,
          v04:m[0x04],v05:m[0x05],s19:m[0x19],s1a:m[0x1a],
          lastW4:lastW4&&lastW4.f===frame?lastW4.ph+" "+lastW4.pre+"→"+lastW4.post:null,
          lastAR:lastAR&&lastAR.f===frame?lastAR.s:null,
          lastARage:lastAR?frame-lastAR.f:null,c0:chain(c,1)[0]},snapFull()),tag);
        orig(c); }); break; }
    case "GB":{
      hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,carry:c.c?1:0,v05:m[0x05],
          s19:m[0x19],s1a:m[0x1a]});
        orig(c); }); break; }
    case "CL":{
      hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v05:m[0x05],
          bit1:(m[0x05]&2)?1:0,bit2:(m[0x05]&4)?1:0,s19:m[0x19],s1a:m[0x1a],
          lastAR:lastAR?frame-lastAR.f:null});
        orig(c); }); break; }
    case "R0": case "R1": case "R2": case "TL": case "EN0": case "EN1": case "EN2": case "CX": case "CS":{
      hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
        if(on) logs.push({s:es,t:tag,f:frame,lap,v04:m[0x04],v05:m[0x05],v1b:m[0x1b],s19:m[0x19],s1a:m[0x1a],
          carry:c.c?1:0});
        orig(c); }); break; }
    default: throw new Error("未分类挂点 "+tag);
  } }
/* ── 主循环（磁带注入口径＝直接写 RAM，同 loadsite.js；手柄必须喂）───────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/proxsite.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总（自检必须含"每层计数非零"）────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
L("# P5b34 距离闸门 动态层  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# 挂点性质（shell＝idiom 整例程外壳；外壳内部逐指令派发 ⇒ 区内挂点仍会命中）："+JSON.stringify(shells));
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 采集失效，本批结论作废）");
const ORDER=["HT_pre","HT_post","PM","GT","R0","EN0","R1","EN1","R2","EN2","TL","AB","CX","CS","GB","CL","AR"];
const W5T=["W5C","W5B0","W5B1","W5B2"], W4T=["W4C","W4B0","W4B1","W4B2","W4B1b","W4M19","W4M1A","W4PT"],
  RWT=["RW0","RW0b","RW1","RW1b","RW2","RW2b"];
const c0={}; for(const t of ORDER.concat(W5T,W4T,RWT)) c0[t]=cnt(t);
for(const t of ORDER) L("  ["+t+"] "+SITE[Object.keys(SITE).map(Number).find((k)=>SITE[k][1].split(" ")[0]===t)][1]+" ＝ "+c0[t]+(c0[t]?"":"  ← **零事件**"));
L("  [W5] $05 写站 ＝ "+W5T.map((t)=>t+"="+c0[t]).join(" "));
L("  [W4] $04 写站 ＝ "+W4T.map((t)=>t+"="+c0[t]).join(" "));
L("  [RW] 记录写回 ＝ "+RWT.map((t)=>t+"="+c0[t]).join(" "));
const z=ORDER.filter((t)=>!c0[t]);
L("  ⇒ 零事件层＝"+(z.length?"**"+z.join(" ")+"**（须先区分『采集失效』与『本带真无样本』：看上游写站计数是否同时为零）":"无（自检通过）"));
L("");
L("## [Q1] 漏斗：门被调 × 使能通过 × 置位 × 出口方向");
const gt=logs.filter((l)=>l.t==="GT"), gb=logs.filter((l)=>l.t==="GB");
L("  [GT] 区域入口="+gt.length+" ｜ [R0]/[R1]/[R2]/[TL] 三个段入口与尾段入口＝"+
  [c0.R0,c0.R1,c0.R2,c0.TL].join("/")+"（静态预测四者相等：三段是同一次调用的直线三段）");
L("  使能通过率：段0 [EN0]/[GT]＝"+(gt.length?(c0.EN0/gt.length*100).toFixed(1):"—")+"%"+
  " ｜ 段1 "+(gt.length?(c0.EN1/gt.length*100).toFixed(1):"—")+"%"+
  " ｜ 段2 "+(gt.length?(c0.EN2/gt.length*100).toFixed(1):"—")+"%");
L("  [AB] 取补子程被调="+c0.AB+"（六条比较路里走了负数分支的次数）");
L("  [W5] 置位：bit0="+c0.W5B0+" bit1="+c0.W5B1+" bit2="+c0.W5B2+" ｜ 出口 CLC="+c0.CX+" SEC="+c0.CS);
L("  [GB] 调用方 carry：放行(0)="+gb.filter((l)=>l.carry===0).length+" 跳过(1)="+gb.filter((l)=>l.carry===1).length+
  " ｜ [CL] 装载入口真执行="+c0.CL+"（与 P5b33 同址口径互校）");
L("");
L("## [Q2] $04 在使能链上的三段式变化（入口值→掩码后值）");
const hist={}; for(const l of gt){ const k=String(l.v04); hist[k]=(hist[k]||0)+1; }
L("  [GT] 区域入口时刻 $04 值分布＝"+JSON.stringify(hist));
/* [PM]→[GT] 按事件序号配对（同一调用内 PM 紧接 GT），不用 O(n²) 的 find */
const sorted=logs.slice().sort((a,b)=>a.s-b.s), h2={};
for(let i=0;i<sorted.length;i++){ const a=sorted[i]; if(a.t!=="PM") continue;
  let b=null; for(let k=i+1;k<sorted.length;k++){ if(sorted[k].t==="GT"){ b=sorted[k]; break; } if(sorted[k].t==="HT_pre") break; }
  const key=(b===null?"(无后继 GT)":a.v04+"→"+b.v04); h2[key]=(h2[key]||0)+1; }
L("  [PM] 掩码前→[GT] 掩码后 的 $04 变化 top＝"+JSON.stringify(Object.entries(h2).sort((a,b)=>b[1]-a[1]).slice(0,10)));
L("  [GT] $04 低三位分布＝"+JSON.stringify(gt.reduce((o,l)=>{const k="bit0="+((l.v04&1)?1:0)+" bit1="+((l.v04&2)?1:0)+" bit2="+((l.v04&4)?1:0);o[k]=(o[k]||0)+1;return o;},{})));
L("");
L("## [Q3] 阈值分派：[GT] 入口时刻 $1C（静态预测＝扫描环 ph$0ad62 写的 6）");
const q3={}; for(const l of gt) q3["$1C="+l.zp[0x1c]]=(q3["$1C="+l.zp[0x1c]]||0)+1;
L("  "+JSON.stringify(q3));
L("");
L("## [Q4] 装载臂缓存的新鲜度（段2 的两个 A 轴 $23:$25/$26:$28 是否本槽对的数据）");
L("  （逐条判定「$23:$28 是否来自本槽对上一次的装载」在 Python 复算层做，这里只给帧差分布）");
const ag={}; for(const l of gt) ag[l.lastARage===null?"无":"Δf"+Math.min(9,l.lastARage)]=(ag[l.lastARage===null?"无":"Δf"+Math.min(9,l.lastARage)]||0)+1;
L("  [GT] 距最近一次 [AR] 的帧差（≥9 合并）＝"+JSON.stringify(ag));
L("");
L("## [Q5] 目标记录 $03E0/$03EE 的现状（闸门读它、也写它）");
const c1={},c2={}; for(const l of gt){ for(let i=0;i<8;i++){ c1[l.c3e0[i]]=(c1[l.c3e0[i]]||0)+1; c2[l.c3ee[i]]=(c2[l.c3ee[i]]||0)+1; } }
L("  [GT] 八槽 $03E0 值分布＝"+JSON.stringify(c1));
L("  [GT] 八槽 $03EE 值分布＝"+JSON.stringify(c2));
L("  [HT_pre] 槽对 ($19,$1A) 的 $03E0/$03EE 现值组合 top＝"+
  JSON.stringify(logs.filter((l)=>l.t==="HT_pre").reduce((o,l)=>{const k=l.e19+"/"+l.ee19+"|"+l.e1a+"/"+l.ee1a;o[k]=(o[k]||0)+1;return o;},{}) ));
L("");
L("## [Q6] 中断与判定窗口的重叠（[INT]＝NMI／IRQ／BRK 序列入口，唯一通道 interruptSequence）");
const ints=logs.filter((l)=>l.t==="INT");
const vhist={}; for(const l of ints) vhist[l.vector]=(vhist[l.vector]||0)+1;
L("  [INT] 总数＝"+ints.length+" ｜ 按向量＝"+JSON.stringify(vhist)+
  " ｜ 按进入时物理 pc top＝"+JSON.stringify(Object.entries(ints.reduce((o,l)=>{o[l.pc+"/"+l.pclog]=(o[l.pc+"/"+l.pclog]||0)+1;return o;},{})).sort((a,b)=>b[1]-a[1]).slice(0,6)));
/* 闸门调用窗口（GT→GB）内的中断：这些中断例程可以借用判定链的零页暂存（$1B 等） */
const srt=logs.slice().sort((a,b)=>a.s-b.s);
let inw=false, hitw=0; const winv={};
for(const l of srt){ if(l.t==="GT") inw=true; if(l.t==="GB"){ inw=false; continue; }
  if(inw&&l.t==="INT"){ hitw++; winv[l.vector+"/"+l.pclog]=(winv[l.vector+"/"+l.pclog]||0)+1; } }
L("  落在 [GT]→[GB] 窗口内的中断＝"+hitw+" 次（占 [GT] 的 "+(gt.length?(hitw/gt.length*100).toFixed(1):"—")+"%）｜ 形态＝"+JSON.stringify(winv));
L("  这些窗口内中断会把零页暂存（含 $1B）改成中断例程自己的残值 ⇒ 复算层的阈值口径校验须按窗口分流");
L("");
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
