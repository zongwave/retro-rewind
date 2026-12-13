"use strict";
/* P5b61 动态层：四条 bcs 臂子程序的**入口快照 + 出口现场**采集（纯取证，零规则落地）。
 * 采什么（一次调用一条记录，全部为了能被分析层独立复算）：
 *   入口：调用方现场 A/X/Y/五旗、返回址（＝哪个臂站调进来的）、watch 名册的 RAM 快照；
 *   出口：从哪条 rts 返回、返回时 C/A/Z/N、内部每次 rts 的地址序列（＝叶子调用与返回腿）、
 *        watch 名册的**变化清单**（机器自己写了什么，与模型写的双向对拍）；
 *   旁证：调用窗口内 watch 地址上的"外来写"（IP 不在本族可达指令集里＝不是本族自己写的，
 *        例如 NMI 抢占改了现场 ⇒ 该次调用的入口快照不再充分）与 $8000+ 写（改 PRG 窗口＝ROM 读会变）。
 * ★快照的边界写清楚：这是"入口时刻"的一份拷贝，不是恒值。若外来写非零，分析层把该次调用
 *   降成"没有证人"，不许拿它去算一致率。
 * 挂点全部由 tools/armcond_sub_spec.js 的可达指令表推导＋逐条字节自检，两层不各写一份地址表。
 * 读操作数不许调 bus.read（会推周期与 APU＝改变机器）：直接取 mem 数组。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、golden／idiom／采集器一字未动。
 * 用法: node tools/armcond_sub_probe.js --band 0 --json /tmp/p61_probe0.jsonl [--pin /tmp/p61_pin0.json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDN=["play1","long","advance_p1","bot9"];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N,S0]=BANDS[bi]; const inWin=(f)=>f>=S0;
const SS=require("./selector_static.js");
const {SPEC,log2ph}=require("./armcond_sub_spec.js");
/* ── 名册（全部来自静态规格）＋逐条字节自检 ───────────────────────────────── */
const RECH=SPEC.reachable.filter((r)=>r.mn).map((r)=>({lg:parseInt(r.log.slice(4),16),ph:parseInt(r.ph.slice(3),16),
  mn:r.mn,len:r.len,op:r.op}));
const selfBad=[];
for(const r of RECH){ const ph=r.ph; if(ph<0||ph>=SS.P.length){ selfBad.push({at:H5(ph),why:"物理址越界"}); continue; }
  const d=SS.dec(ph);
  if(d.mn.toLowerCase()!==r.mn) selfBad.push({at:H5(ph),want:r.mn,got:d.mn}); }
if(selfBad.length) throw new Error("可达指令表与解码器不一致（规格与机器对不上＝不许继续）："
  +JSON.stringify(selfBad.slice(0,6)));
const ROOTS=SPEC.roots.map((r)=>parseInt(r.log.slice(4),16));
const ROOTPH=new Map(ROOTS.map((lg)=>[lg,log2ph(lg)]));
const RECPH=new Set(RECH.map((r)=>r.ph));
const RTSLG=new Set(RECH.filter((r)=>r.mn==="rts").map((r)=>r.lg));
/* 每根的"自己的 rts"＝落在该根归属段内的那些 rts */
const rootRts=new Map();
for(const lg of ROOTS){ const rn=SPEC.roots.find((r)=>parseInt(r.log.slice(4),16)===lg).name;
  const r=SS.routineByName.get(rn); const set=new Set();
  for(const q of RTSLG){ const ph=log2ph(q); if(r.spans.some(([lo,hi])=>ph>=lo&&ph<hi)) set.add(q); }
  if(!set.size) throw new Error("根例程没有自己的 rts 收口："+rn); rootRts.set(lg,set); }
/* 臂站：jsr 返回址 → 臂标签（静态层读回的五条） */
const ARMBYRET=new Map();
for(const a of SPEC.arms){ const jsr=parseInt(a.jsrLog.slice(4),16);
  ARMBYRET.set(((jsr-0x8000)+0x8000+3)&0xffff,a); }   /* jsr 压的返回址＝jsr+3（逻辑） */
const WATCH=SPEC.watch.list.map((s)=>parseInt(s.slice(1),16));
const WSET=new Set(WATCH);
const SIDE=[["$19",0x19],["$1a",0x1a],["$1b",0x1b],["$1c",0x1c],["$1d",0x1d],["$29",0x29],["$2a",0x2a]];
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[]; let seq=0, frame=0; const missHook=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H5(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
const snapHex=()=>{ let s=""; for(const a of WATCH) s+=(m[a]&0xff).toString(16).padStart(2,"0"); return s; };
/* 调用栈：NMI 可能让同一根重入 ⇒ 用 LIFO，不用"单份现场" */
const STACK=[]; let peakDepth=0, orphanRts=0, nestedRoot=0;
const stat={calls:0,byRoot:{},byArm:{},c1:0,c0:0,xOut:0,foreignW:0,mmcW:0,noRet:0,depth:0};
/* 入口钩 */
const ANYROOTRTS=new Set(); for(const set of rootRts.values()) for(const q of set) ANYROOTRTS.add(q);
for(const lg of ROOTS){ const ph=ROOTPH.get(lg);
  hook(ph,(c,orig)=>{ if(!inWin(frame)){ orig(c); return; }
    const rec={s:seq++,t:"C",f:frame,root:"log$"+lg.toString(16),slot:c.x,
      a:c.a,x:c.x,y:c.y,c:c.c,z:c.z,n:c.n,v:c.v,ret0:"log$"+retAt(0).toString(16),
      snap:snapHex(),leaf:[],preSide:{},depth:STACK.length+1};
    for(const [nm,a] of SIDE) rec.preSide[nm]=m[a];
    STACK.push(rec); if(STACK.length>peakDepth) peakDepth=STACK.length;
    if(c.x>7) rec.xOut=1;
    /* ★orig(c) 只执行**一条指令**：本例程剩下的部分在那之后才继续跑，
     *   所以入口钩里"跑完看看收口没有"是错的（首版就这么把每条调用当场误判成未收口）。
     *   收口只在下面 rootRts 钩里做；带尾没收口的记成 truncated。*/
    orig(c); }); }
/* rts 钩：所有可达 rts；栈顶＝当前这次调用的现场 */
for(const lg of RTSLG){ const ph=log2ph(lg);
  hook(ph,(c,orig)=>{ const top=STACK[STACK.length-1]; const inW=inWin(frame);
    if(inW&&top) top.leaf.push("log$"+lg.toString(16));
    else if(inW&&!top&&ANYROOTRTS.has(lg)) orphanRts++;   /* 根自己的收口却没调用现场＝入口钩漏了 */
    orig(c);
    if(!inW||!top||top.done) return;
    if(!rootRts.get(parseInt(top.root.slice(4),16)).has(lg)) return;
    /* 这根自己的收口＝出口现场 */
    top.done=1; top.rts="log$"+lg.toString(16);
    top.postC=c.c; top.postA=c.a; top.postZ=c.z; top.postN=c.n; top.postV=c.v; top.postY=c.y;
    const d=[]; for(let i=0;i<WATCH.length;i++){ const a=WATCH[i]; const v=m[a]&0xff;
      const pre=parseInt(top.snap.substr(i*2,2),16); if(v!==pre) d.push([a.toString(16),pre,v]); }
    top.delta=d; top.postSide={}; for(const [nm,a] of SIDE) top.postSide[nm]=m[a];
    STACK.pop();
    if(STACK.length){ STACK[STACK.length-1].nested=(STACK[STACK.length-1].nested||0)+1; nestedRoot++; }
    stat.calls++; stat.byRoot[top.root]=(stat.byRoot[top.root]||0)+1;
    stat.byArm[top.ret0]=(stat.byArm[top.ret0]||0)+1;
    if(top.postC) stat.c1++; else stat.c0++;
    if(top.xOut) stat.xOut++; if(top.nested) stat.nested=(stat.nested||0)+1;
    stat.foreignW+=(top.foreign&&top.foreign.length)||0; stat.mmcW+=top.mmc||0;
    logs.push(top); }); }
/* 外来写旁证：调用窗口内 watch 上的写，IP 不在本族可达指令集＝不是本族自己写的 */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(STACK.length&&inWin(frame)){ const top=STACK[STACK.length-1];
    if(addr>=0x8000){ top.mmc=(top.mmc||0)+1;
      /* 只登记地址分布（不解释语义）：$8000-$9FFF＝本族取码取表的那个窗口，
       * 落在这里的写才真的可能让"入口快照充分"失效；$A000+/$C000+ 另记一档。*/
      top.mmcAt||(top.mmcAt={}); const ka="$"+(addr&0xffff).toString(16).toUpperCase();
      top.mmcAt[ka]=(top.mmcAt[ka]||0)+1; }
    else if(addr<0x2000&&WSET.has(addr&0x7ff)){ const ph=cpu.physOf(cpu.pc);
      /* ★写迹记的是"本族可达指令集里那条指令发出的写"。RMW 发两条（回写原值＋写新值）。
       *   分析层拿它和解释器的写迹逐条对：净变化看不见 4→4 的写，也看不见
       *   "写对了值但不是模型说的那条指令写的"。 */
      if(RECPH.has(ph)) (top.wtrace||(top.wtrace=[])).push([(addr&0x7ff).toString(16),value&0xff,H5(ph)]);
      else (top.foreign||(top.foreign=[])).push({a:(addr&0x7ff).toString(16),ip:H5(ph),v:value}); } }
/* 统计外来写与 PRG 窗口写：非零＝入口快照不充分 */
  return ow(addr,value); };
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* 收尾：栈里没结算的记录（带尾截断）单独登记 */
for(const rec of STACK) if(!rec.done){ rec.t="C-truncated"; logs.push(rec); }
logs.sort((a,b)=>a.s-b.s);
fs.writeFileSync(arg("--json","/tmp/p61_probe.jsonl"),logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
if(missHook.length) throw new Error("挂点缺编译函数（这一层一次都不会执行＝没有证人）："+JSON.stringify(missHook));
/* sortk：递归按键排序，**数组保持数组**（首版把数组当字典排序，归档里全是 {"0":…} 假字典）*/
const sortk=(o)=>{ if(Array.isArray(o)) return o.map((x)=>sortk(x));
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort())
    r[k]=(o[k]&&typeof o[k]==="object")?sortk(o[k]):o[k]; return r; } return o; };
/* 环境旁证汇总（不解释语义，只登记分布）：外来写的 IP 与目标地址、$8000+ 写的地址 */
const envFacts={foreignIp:{},foreignAt:{},mmcAt:{}};
for(const l of logs){ if(l.t!=="C") continue;
  for(const w of (l.foreign||[])){ envFacts.foreignIp[w.ip]=(envFacts.foreignIp[w.ip]||0)+1;
    envFacts.foreignAt["$"+w.a]=(envFacts.foreignAt["$"+w.a]||0)+1; }
  for(const k of Object.keys(l.mmcAt||{})) envFacts.mmcAt[k]=(envFacts.mmcAt[k]||0)+l.mmcAt[k]; }
const pin={band:bi,tape:TAPE,frames:N,S0,envFacts,stat:{...stat,peakDepth,nestedRoot,orphanRts,
    hooks:{roots:ROOTS.length,rtss:RTSLG.size,watch:WATCH.length}},
  byRoot:stat.byRoot,byArm:stat.byArm,
  armLabel:SPEC.arms.map((a)=>({jsr:a.jsrLog,target:a.jsrTarget,idx:a.idx})),
  leafHist:{}};
for(const l of logs) if(l.t==="C") pin.leafHist[l.leaf.length|0]=(pin.leafHist[l.leaf.length|0]||0)+1;
if(arg("--pin",null)) fs.writeFileSync(arg("--pin"),JSON.stringify(sortk({band:pin.band,tape:pin.tape,
  frames:pin.frames,S0:pin.S0,stat:pin.stat,byRoot:pin.byRoot,byArm:pin.byArm,armLabel:pin.armLabel,
  envFacts:pin.envFacts}),null,1)+"\n");
console.log("band="+bi+"("+BANDN[bi]+") tape="+TAPE+" frames="+N+" 窗口 f>="+S0);
console.log("  名册：根 "+ROOTS.length+" 可达指令 "+RECH.length+" rts "+RTSLG.size+" watch "+WATCH.length+
  "  缺壳钩 "+missHook.length);
console.log("  调用="+stat.calls+"  按根="+JSON.stringify(stat.byRoot));
console.log("  按臂(返回址)="+JSON.stringify(stat.byArm));
console.log("  C=1(采纳)="+stat.c1+"  C=0="+stat.c0+"  X 越出 watch 宽="+stat.xOut+
  "  未收口="+stat.noRet+"  峰值栈深="+peakDepth+"  重入="+nestedRoot);
console.log("  外来写="+stat.foreignW+"  窗口内 $8000+ 写="+stat.mmcW+
  "  （非零＝入口快照不充分，相关调用在分析层降为无证人）");
console.log("  旁证分布（只登记不解释）：外来写 IP="+JSON.stringify(sortk(envFacts.foreignIp)));
console.log("    外来写目标="+JSON.stringify(sortk(envFacts.foreignAt))+
  "  $8000+ 写地址="+JSON.stringify(sortk(envFacts.mmcAt)));
if(stat.calls===0) throw new Error("本带零调用＝采集失效（不是证据）");
