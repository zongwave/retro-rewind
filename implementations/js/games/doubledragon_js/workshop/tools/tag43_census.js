"use strict";
/* P5b66 取证（一）：`$43,x` handler 路由标签的写手普查与更新规则（四带；纯取证，零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，Rust 领域 crate 零改动，sabotage 零改动零 stage）。
 *
 * 为什么做这批：
 *  · P5b65 登记开放项 log$8520 anim_tag_848d（身份字节→$030F/$0316 的第一条静态链）带内未命中；
 *    冒烟实测该 handler 入口在四带 0 执行、派发时刻 `$43,x` 低 7 恒不为 $0C（入口向量 $80CA+$18）。
 *  · P5b64 交领域线口径里挂着「$43 的来源及更新规则」（R-MOVE-2 参数生命周期的路由侧）。
 * 本批回答：谁写 `$43,x`、写什么值、路由时刻读到的值与写流是否一致、tag $0C 带内出现与否。
 *
 * 三条独立观测通道（口径出处）：
 *  ① bus.write 普查：地址∈$43..$49 与 $c7..$cd 的每一次总线写（任何写手，含名册外）。
 *    写事件 PC=指令尾+1；起始 PC 按 ROM 镜像回解 STORE 操作码（口径＝P5b8 param，ROM 必须走
 *    rom_image 镜像——运行时 RAM 的 PRG 已被 erase 抹成 $FF）。已证归属＝起始 PC 落哪个已证 span。
 *  ② route 采样：slot_animator_jmpi_80ad 段内三点（ph$080b0 首读 raw ／ ph$080b7 决策读 raw7
 *    ／ ph$080c7 jmp ($0029) 落点），加扫描门 `$003C,x` 与 `inc $03c1,X` 支路执行数。
 *    表下标＝2×(raw7&$7F)（P5b9 $80B9 勘正）；落点另与 ROM 表复算两路对照。逐字节反汇编见通道②注释。
 *  ③ anim_tag 执行钩：span 入口 ph$0848d＋守卫两站＋两段写代表站（头写 ph$084a4、尾写 ph$0853a）
 *    全记执行次数；对照控制＝通道②计数必须 >0（证明钩机制本身有眼）。
 *
 * ★口径：
 *  · 站点键一律 phys（P5b42 教训）；写流全带从 f=0 记（回放一致性要 boot 起算），统计按发布窗。
 *  · 回放恒等（证人 B★）：route 时刻读到的 `$43,x` 值 == 该槽写流里最后一个 ≤seq 的写后值
 *    （无写则开机快照值）。seq＝bus.write 与 route 共享的单调事件序。
 *  · tag $0C：通道① 写侧（post&$7f==0x0C）与通道② 读侧（route 时 raw&$7f==0x0C）分别计数，
 *    两路必须同为 0（若读侧有而写侧没有＝名册/回解漏网，直接红）。
 *  · 观测超时/钩缺失＝启动即抛，不静默降级。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const TOTAL=NUM(arg("--frames",String(N0)));
const WINDOW=(TOTAL===N0)?"published":"wide";
const inWin=(f)=>f>=S0&&f<TOTAL;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
/* ROM 镜像（回解写指令起始 PC 用；★不许走 m[]） */
const prg=require("./rom_image.js").readRom([]).subarray(16);
/* 写形态表不手写：从 core/cpu/mos6502.js 的 SPEC 逐 opcode 反查（P5b46 口径，39 条＝37 基址族＋2 间址；
 * 手写旧表含 0x1c 假形态（SPEC 里是 nop $xxxx,X）且缺 0x9c/0x9e，本批改用推导表，差异逐条打印。 */
const MDLEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const WRMN={sta:1,stx:1,sty:1,inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const SPEC_TOK=(()=>{ const src=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
  const m=src.match(/const SPEC=`([\s\S]*?)`;/); if(!m) throw new Error("取不到 SPEC 表");
  const t=[m[1]].join(" ").split(/\s+/).filter(Boolean);
  if(t.length!==256) throw new Error("SPEC 条目 "+t.length+"≠256"); return t; })();
const STORE={}; const STORE_MD={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op], i=e.indexOf(","); const mn=e.slice(0,i), md=e.slice(i+1);
  if(!WRMN[mn.toLowerCase()]) continue; const ln=MDLEN[md];
  if(ln===undefined||ln<2) continue; STORE[op]=ln; STORE_MD[op]=md; }
const HAND={0x85:2,0x95:2,0x94:2,0x84:2,0x8c:3,0x8e:3,0x86:2,0x96:2,0x8d:3,0x9d:3,0x99:3,0x81:2,0x91:2,
            0xc6:2,0xd6:2,0xe6:2,0xf6:2,0xc4:2,0xd4:2,0xf4:2,0xce:3,0xde:3,0xee:3,0xfe:3,0x16:2,0x36:2,
            0x06:2,0x1e:3,0x3e:3,0x0e:3,0x1c:3};
const storeDiff=[...new Set([...Object.keys(HAND),...Object.keys(STORE)].map(Number))]
  .filter((o)=>HAND[o]!==STORE[o]).map((o)=>(HAND[o]?"旧"+o.toString(16)+"(len"+HAND[o]+")":"")
    +(STORE[o]?(HAND[o]?"+":"")+"新"+o.toString(16)+"(len"+STORE[o]+","+STORE_MD[o]+")":"")).join(" ");
const idiomAll=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const routineOf=(ph)=>{ for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi)) return r.name; return null; };
/* ── 通道①：bus.write 普查（$43..$49 与 $c7..$cd，全带从 f=0） ─────────────── */
const RANGE=[["t43",0x43,0x49],["c7",0xc7,0xcd]];
const rangeOf=(a)=>{ for(const [k,lo,hi] of RANGE) if(a>=lo&&a<=hi) return {k,slot:a-lo}; return null; };
const SS=require("./selector_static.js");
/* 写指令起始 PC 不靠"回看几字节像不像写形态"猜：先用已证 spans 的**指令边界图**
 * （与 tools/tag43_static.js 同一条走查：从 span 头顺走，dec 失败则 a++），
 * 起始 PC 必须是图上的边界且长度相符、opcode 在 SPEC 写形态表内，三件事同时成立才算归属。
 * 理由（本轮实测）：`lda #$4e`／`sta $43,X` 相邻时，回看 3 字节会撞上 0x4e(lsr abs) 的假形态，
 * 把 ph$185e6 的 `sta $43,X` 误记成 ph$185e5 的 `lsr $4395`（带 3 三笔，被 E★ea 复算抓到）。 */
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo, g=0;
  while(a<hi && g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4) { a++; continue; } if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
let seq=0, frame=0, unresEv=0, ambigEv=0;
const writes=[]; const writeSites=new Map();
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const r=rangeOf(addr);
  if(r){ const ph=cpu.physOf(cpu.pc); let start=null,op=null,cand=0;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(STORE[o]===len){ cand++; start=st; op=o; } }
    if(cand===0){ start=null; unresEv++; } else if(cand>1){ start=null; ambigEv++; }
    const ev={t:"W",s:seq++,f:frame,win:inWin(frame)?1:0,rg:r.k,slot:r.slot,ea:addr,pre:m[addr],post:value,
      ph,start,op,md:start===null?null:(STORE_MD[prg[start&0x3ffff]]||null),
      unres:cand===0?1:(cand>1?2:0),routine:routineOf(start===null?ph:start),x:cpu.x&0xff,y:cpu.y&0xff};
    writes.push(ev);
    const key=start===null?H5(ph)+"?":H5(start);
    if(!writeSites.has(key)) writeSites.set(key,{start,ph,op,site:key,routine:ev.routine,unres:ev.unres,text:null,
      mn:null,vals:{},trans:{},slots:{},wins:0,total:0});
    const ws=writeSites.get(key); ws.total++; if(ev.win) ws.wins++;
    ws.vals[ev.post]=(ws.vals[ev.post]||0)+1;
    const tr=((ev.pre>>7)&1)+"→"+((ev.post>>7)&1); ws.trans[tr]=(ws.trans[tr]||0)+1;
    ws.slots[ev.slot]=(ws.slots[ev.slot]||0)+1;
    if(!ws.text&&start!==null){ try{ const d=SS.dec(start); ws.text=(d.text||d.mn).trim(); ws.mn=d.mn; }catch(e){ ws.text="?"; } } }
  return ow(addr,value);
};
/* ── 通道②：route 采样＝同一段内三点（P5b66 量具自纠：逐字节重解 ph$080a7..ph$080c9） ──
 * 首版只在 ph$080b0 采一次并称它是"决策时刻的选择子"；上一稿改两点时又把决策点写成
 * ph$080ac，还顺手写了 "ph$080ac lda $043,X ／ ph$080b0 ldx $80ca,y"——两处都不成立。
 * ROM 镜像逐字节（prg[0x080a7..]，与本工具回解写手用的是同一份镜像）：
 *   080a7 90 c8     bcc $8071          slot_scan_8058 尾（span [0x08058,0x080ad)）
 *   080a9 20 a9 a2  jsr $a2a9
 *   080ac 60        rts                ← 上一条例程的返回，与 $43 无关（首版误当决策点）
 *   080ad 85 19     sta $19            ← slot_animator_jmpi_80ad 入口（记槽号）
 *   080af aa        tax
 *   080b0 b5 43     lda $43,X          ← 第一次读选择子＝raw
 *   080b2 30 03     bmi $80b7          ← bit7 置位则跳过下一条
 *   080b4 fe c1 03  inc $03c1,X        ← 仅 bit7=0 走到（本批只登记执行数，不作结论）
 *   080b7 b5 43     lda $43,X          ← 决策读＝raw7：紧随 asl a→tay→查 $80CA,Y
 *   080b9 0a        asl a  ／  080ba a8 tay        ⇒ 表下标 = 2×(raw7&$7F)（P5b9 已证）
 *   080bb b9 ca 80  lda $80ca,Y ／ 080be 85 29 sta $29
 *   080c0 b9 cb 80  lda $80cb,Y ／ 080c3 85 2a sta $2a
 *   080c5 a6 19     ldx $19
 *   080c7 6c 29 00  jmp ($0029)        ← 真正的派发落点
 * ⇒ 一条 route 记录三个观测点：raw@ph$080b0（首读，与 B★ 写流回放同口径）、
 *   raw7@ph$080b7（决策读，决定路由）、落点@ph$080c7（jmp 的操作数 $29:$2A）。
 *   gap＝两点之间的 `$43..$49`／`$c7..$cd` 总线写笔数（seq 只在写事件上前进）；gap=0 才是
 *   "同一时刻"。raw≠raw7 ⇒ 两点之间确有写手（含 NMI 抢占窗口），单独计数并留样本。
 * 派发落点两路对照：实际 $29:$2A 与 ROM 表复算 prg[$80CA+2×(raw7&$7f)]，
 *   两路必须相同（vecMismatch=0）；另记 handler=routineOf(落点 phys)，未归属计数单列。 */
const routes=[]; let pend=null, pendOverwrite=0, pendMissing=0, vecMismatch=0, inc03c1=0;
let pendUnclosed=0;
const hook2=(ph,on)=>{ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("route 站缺编译函数 "+H5(ph));
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)) on(c); orig(c); }; };
hook2(0x080b0,(c)=>{ if(pend) pendOverwrite++;
  const x=c.x&0xff;
  pend={s:seq,x,raw:m[(0x43+x)&0xff],scan:m[(0x3c+x)&0xff],slot:m[0x19],f:frame}; });
hook2(0x080b4,()=>{ inc03c1++; });
hook2(0x080b7,(c)=>{ if(!pend){ pendMissing++; return; }
  const x=c.x&0xff; pend.raw7=m[(0x43+x)&0xff]; pend.s7=seq;
  if(x!==pend.x) pend.xDrift=1; });
hook2(0x080c7,()=>{ if(!pend){ pendMissing++; return; }
  const p=pend; pend=null;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const y=(p.raw7<<1)&0xff, tb=(cpu.physOf(0x80ca)+y)&0x3ffff;
  const elo=prg[tb], ehi=prg[(tb+1)&0x3ffff], etgt=elo|(ehi<<8);
  const tph=cpu.physOf(tgt);
  if(tgt!==etgt) vecMismatch++;
  routes.push({t:"R",s:p.s,s7:p.s7,f:p.f,slot:p.slot,x:p.x,raw:p.raw,raw7:p.raw7,
    scan:p.scan,gap:p.s7-p.s,xDrift:p.xDrift?1:0,
    vec:"$"+lo.toString(16).padStart(2,"0")+"$"+hi.toString(16).padStart(2,"0"),
    vecExp:"$"+elo.toString(16).padStart(2,"0")+"$"+ehi.toString(16).padStart(2,"0"),
    tgt, tgtPh:H5(tph), handler:routineOf(tph)}); });
/* ── 通道③：anim_tag_848d span 执行钩＋控制 ──────────────────────────────── */
const AG={"entry":0x0848d,"gate_bmi":0x0848f,"g2_bit7":0x084d1,"g3_c7_21":0x084d9,"g4_55":0x084dd,
  "d_head":0x084a4,"tail_head":0x084c9,"d_dist":0x0853a};
const agExec={};
for(const [k,ph] of Object.entries(AG)){ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("anim_tag 站缺编译函数 "+k+" "+H5(ph));
  agExec[k]=0;
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)) agExec[k]++; orig(c); }; }
/* ── 开机快照（f=0 步进前）与跑带 ────────────────────────────────────────── */
const boot={}; for(const [,lo,hi] of RANGE){ boot[lo.toString(16)]=[]; for(let a=lo;a<=hi;a++) boot[lo.toString(16)].push(m[a]); }
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(let f=0;f<TOTAL;f++){ frame=f;
  ours.bus.setButtons(1,(f<tapeDoc.frames.length?tapeDoc.frames[f]:0)|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(pend) pendUnclosed++;
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const winW=writes.filter((e)=>e.win);
const tagHist={},tag0C={w:0,r:0};
for(const e of winW){ if(e.rg!=="t43") continue; const t=e.post&0x7f; tagHist[t]=(tagHist[t]||0)+1; if(t===0x0c) tag0C.w++; }
const routeTagHist={}; let route0c=0, routeBit7=0, routeBit7dec=0, handlerNull=0;
const dispatchByTag={}, routeGapHist={};
for(const r of routes){ const t=r.raw&0x7f; routeTagHist[t]=(routeTagHist[t]||0)+1;
  if(t===0x0c) route0c++; if(r.raw&0x80) routeBit7++; if(r.raw7&0x80) routeBit7dec++;
  routeGapHist[r.gap]=(routeGapHist[r.gap]||0)+1;
  const k=(r.raw7&0x7f).toString(16).padStart(2,"0");
  const d=dispatchByTag[k]||(dispatchByTag[k]={n:0,tgtPh:{},handler:{}});
  d.n++; d.tgtPh[r.tgtPh]=(d.tgtPh[r.tgtPh]||0)+1;
  if(r.handler) d.handler[r.handler]=(d.handler[r.handler]||0)+1; else handlerNull++; }
const c7hist={}; let c7_21=0;
for(const e of winW){ if(e.rg!=="c7") continue; const v=e.post&0x7f; c7hist[v]=(c7hist[v]||0)+1; if(v===0x21) c7_21++; }
const unproven=[...writeSites.values()].filter((s)=>s.total>0&&!s.routine).map((s)=>s.site);
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,seqMax:seq,boot,
  writes:{all:writes.length,win:winW.length,sites:writeSites.size},
  storeForms:Object.keys(STORE).length,storeFormsDiff:storeDiff,
  startAttrib:{insn:INSN.size,unres:unresEv,ambig:ambigEv},
  routeSample:{routes:routes.length, same:routes.filter((r)=>r.raw===r.raw7).length,
    diff:routes.filter((r)=>r.raw!==r.raw7).length, gap0:routeGapHist[0]||0, gapHist:routeGapHist,
    xDrift:routes.filter((r)=>r.xDrift).length,
    pendOverwrite,pendMissing,pendUnclosed,vecMismatch,inc03c1,handlerNull},
  byRange:{t43:winW.filter((e)=>e.rg==="t43").length,c7:winW.filter((e)=>e.rg==="c7").length},
  tagHist,tag0C:{...tag0C,route:route0c},routes:routes.length,routeBit7,routeTagHist,
  c7hist,c7_21w:c7_21,routesPer:{},routeBit7dec,dispatchByTag,
  animTag:{...agExec,control:routes.length>0},
  siteRows:[...writeSites.values()].sort((a,b)=>b.total-a.total).map((s)=>({site:s.site,ph:s.ph?H5(s.ph):null,
    routine:s.routine,text:s.text,mn:s.mn,total:s.total,win:s.wins,vals:s.vals,trans:s.trans,slots:s.slots,
    bytes:(s.start===null)?null:Array.from(prg.subarray(s.start,s.start+4))}))};
const routePer={}; for(const r of routes) routePer[r.slot]=(routePer[r.slot]||0)+1;
pin.routesPer=routePer;
const outJ=arg("--json",""), outL=arg("--jsonl","");
if(outJ){ fs.writeFileSync(outJ,JSON.stringify(pin,null,1)); console.log("  GEN→",outJ); }
if(outL){ fs.writeFileSync(outL,writes.map((e)=>JSON.stringify(e)).join("\n")+"\n"+routes.map((e)=>JSON.stringify(e)).join("\n")+"\n");
  console.log("  GEN→",outL); }
console.log("写形态表＝SPEC 反查 "+Object.keys(STORE).length+" 条（旧手写表 "+Object.keys(HAND).length+
  " 条，差异："+(storeDiff||"无")+"）");
console.log("CENSUS band="+bi+" tape="+TAPE+" window="+WINDOW+" writes(all/win)="+writes.length+"/"+winW.length+
  " sites="+writeSites.size+" routes="+routes.length
    +" 三点(首读=决策/不同/中间无写)="+pin.routeSample.same+"/"+pin.routeSample.diff+"/"+pin.routeSample.gap0
    +" 起始PC归属(边界图/未回解/多解)="+INSN.size+"/"+unresEv+"/"+ambigEv
    +" vecMis="+vecMismatch+" pendOW="+pendOverwrite+"/"+pendMissing+"/"+pendUnclosed+" inc03c1="+inc03c1
    +" handlerNull="+handlerNull+" route0c="+route0c+" write0c="+tag0C.w+
  " c7_21w="+c7_21+" unproven="+unproven.length+" animTag="+JSON.stringify(agExec));
if(unproven.length) console.log("  UNPROVEN 写站："+unproven.join(","));
