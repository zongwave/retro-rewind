"use strict";
/* P5b67 取证（一）：`$43,x` 低 7（handler 路由索引）**取值的生成形态**与**同槽 old→new 边图**
 * （纯取证，零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，Rust 领域 crate 零改动，
 *  sabotage 区零改动零 stage，golden／idiom／契约／采集器一字未动）。
 *
 * 边界（先写死，避免与已做工作重复）：
 *  · P5b51＝117 站静态名册＋11 个装载站（evidence/p5b51_static.json）；
 *  · P5b52＝bit7 侧向归属、位侧形态 pure/swap/same、装载块准入（守卫时刻 bit7==0）、Δ$03c1,x 模 256；
 *  · P5b66＝写手普查（101 站／UNPROVEN 0）＋派发映射＋N★ 跨批名册等值。
 *  本批**不再碰 bit7 侧与准入**，只回答 P5b66 §11 那一问：
 *    ① 四带在飞的那些低 7 取值，由哪些站、以什么**生成形态**装进来
 *      （立即数／变量搬运／表查／寄存器搬运／栈取／算术合成／RMW 自身／跨控制流不明）；
 *    ② 同槽 old→new 的**边图**长什么样，装载到**生效**（该槽下一次派发读到新值）隔几帧，
 *      有没有"装载了但此后再没被派发"的死装载。
 *
 * 三条通道：
 *  ① 写流＝bus.write 上捕 `$43..$49`（本批不含 `$c7` 族：P5b66 已给那族的量，本批只答取值来源）。
 *    写指令起始 PC 的回解口径与 P5b66 完全一致（已证 spans 指令边界图＋长度＋SPEC 写形态三件事
 *    同时成立；unres／ambig 必须为 0，否则本批读数作废）。
 *  ② 静态取值来源＝**每个站算一次**的有界回溯：从写指令起点沿指令边界逆向走，遇到
 *    span 头／jsr／rts／jmp／分支指令就**停住并如实登记"跨控制流不明"**，绝不跨过程边界猜。
 *    命中目标寄存器的生产者即定形：`lda #$xx`→立即数；`lda $zp`/`lda $abs`→变量搬运（记源址）；
 *    任何变址／间址形态→表查（记源址与形态）；`tax/txa/tya/tay`→寄存器搬运；`pla`→栈取；
 *    `adc/sbc/and/ora/eor/asl/lsr/rol/ror/inc/dec/clc…`→算术合成。
 *    ★自校验（不满足就红，不静默改标签）：被标成"立即数"的站，其**每一笔实际写后值必须等于那个立即数**。
 *  ③ 生效＝route 采样（站位＝P5b66 勘正后的 ph$080b0 首读／ph$080c7 落点），
 *    对每笔低 7 变化的写事件，找同槽**第一条 s ≥ 该写事件序号**的派发：
 *    延迟帧数＝派发帧−写帧；生效判定＝该派发的 raw7 低 7 是否等于写后值低 7。
 *
 * ★口径：站点键一律 phys；写流全带从 f=0 记（回放要 boot 起算），统计按发布窗；
 *  边图与延迟一律**只登记共现**，不给"谁导致谁"的因果结论（那是 P5b10/P5b12 干预板窗的事）。 */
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
const H2=(n)=>"$"+Number(n).toString(16).padStart(2,"0");
const BACKMAX=NUM(arg("--back","16"));
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);   // ★ROM 镜像（不许走 m[]）
const SS=require("./selector_static.js");
const MDLEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const WRMN={sta:1,stx:1,sty:1,inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const SPEC_TOK=(()=>{ const src=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
  const mm=src.match(/const SPEC=`([\s\S]*?)`;/); if(!mm) throw new Error("取不到 SPEC 表");
  const t=[mm[1]].join(" ").split(/\s+/).filter(Boolean);
  if(t.length!==256) throw new Error("SPEC 条目 "+t.length+"≠256"); return t; })();
const STORE={}; const STORE_MD={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op], i=e.indexOf(","); const mn=e.slice(0,i), md=e.slice(i+1);
  if(!WRMN[mn.toLowerCase()]) continue; const ln=MDLEN[md];
  if(ln===undefined||ln<2) continue; STORE[op]=ln; STORE_MD[op]=md; }
const idiomAll=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const routineOf=(ph)=>{ for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi)) return r.name; return null; };
/* 已证 spans 的指令边界图＋每条 span 的起点（回溯要在 span 内停住） */
const INSN=new Map(); const SPANS=[];
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ SPANS.push([lo,hi]); let a=lo, g=0;
  while(a<hi && g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; } if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
const spanHeadOf=(ph)=>{ let best=null;
  for(const [lo,hi] of SPANS) if(ph>=lo&&ph<hi&&(best===null||lo>best)) best=lo; return best; };
/* ── 通道②：静态取值来源（每站算一次；★有界回溯，不跨过程边界） ─────────────── */
const BRANCH=new Set(["bcc","bcs","beq","bmi","bne","bpl","bvc","bvs"]);
const ALU2=new Set(["adc","sbc","and","ora","eor"]);
const ALU1=new Set(["asl","lsr","rol","ror"]);
const REGOF={sta:"A",stx:"X",sty:"Y"};
/* 分类器 v2（★路径不敏感问题的正解）：
 * 线性回溯会撞上"分支后汇合"——最近的这条赋值只属于其中一条路径，另一条路径带着别的值走到同一个
 * STA 上（实测 ph$184af `sty $43,X` 的近邻是 `ldy #$45`，实际写后值还有 $33/$2d）。
 * 所以本层不挑一条生产者，而是**把回溯窗口内所有目标寄存器写者都收下来**，再判：
 *   · 只有一位、且不在任何前向分支的跳过区里 ⇒ 单路，可定形（立即数才允许做值自校验）；
 *   · 多位、或唯一那位落在某条前向分支的跳过区里 ⇒ **多路**，登记候选清单与造成歧义的分支，
 *     不挑一个看起来最顺眼的当结论。 */
function classify(start){
  const head=spanHeadOf(start);
  const d0=SS.dec(start); const mn0=(d0.mn||"").toLowerCase();
  const reg=REGOF[mn0];
  if(!reg){ const f=RMW_PRED[mn0];
    return {kind:"RMW 自身",src:mn0,note:"读改写＝值来自自身旧值",steps:0,stop:"rmw",cands:[],reg:null,
      self:true,rmwForm:true,root:H5(start),rootPc:start,chainPcs:[],chainPcsAsc:[],topPc:null,
      rootText:mn0,
      predSpec:f?{form:"rmw",mn:mn0}:null,predText:f?f.txt:null,low7stable:(f?f.low7stable(null):null),
      chain:[{pc:H5(start),label:mn0,kind:"RMW",inSkip:false,skipBy:null}]}; }
  const LOAD={A:"lda",X:"ldx",Y:"ldy"}[reg];
  const XFER={A:{tax:"X→A",txa:"X→A",tay:"Y→A",tya:"Y→A"},X:{tax:"A→X"},Y:{tay:"A→Y"}}[reg];
  const cands=[]; const skips=[]; let a=start, steps=0, stop="depth", note="";
  for(;;){
    const ln=INSN.get(a); if(!ln){ stop="border"; note="指令边界缺失"; break; }
    if(a-ln<head){ stop="spanhead"; note="到 span 头仍未穷尽"; break; }
    a=a-ln; steps++;
    if(steps>BACKMAX){ stop="depth"; note="回溯超 "+BACKMAX+" 条"; break; }
    let d; try{ d=SS.dec(a); }catch(e){ stop="dec"; note="解不出"; break; }
    const mn=(d.mn||"").toLowerCase();
    if(mn==="jsr"||mn==="rts"||mn==="jmp"||mn==="rti"){ stop=mn; note="遇 "+mn+"（不跨过程边界）"; break; }
    if(BRANCH.has(mn)){ const to=(typeof d.target==="number")?d.target:null;
      /* ★SS.dec 的 target 已是 phys 形态（实测 ph$1d147 bpl→119116=ph$1d14c、ph$080b2→32951=ph$80b7），
       *  旧版自算 (a+2+rel)&0xffff 既拿不到 d.rel、又会把 bank>0 折回 16 位，两处都是错的。 */
      if(to!==null&&to>a) skips.push({dir:"fwd",lo:a,hi:to,pc:a});
      else if(to!==null&&to<a) skips.push({dir:"back",lo:to,hi:a,pc:a});
      continue; }
    if(mn===LOAD){ cands.push({role:"load",pc:a,label:labelLoad(d,reg),kind:loadKind(d),imm:(d.md==="i"?d.imm:undefined),
        srcAddr:loadAddr(d),fam:loadFam(d),md:d.md,text:d.text}); continue; }
    if(XFER[mn]){ cands.push({role:"xfer",pc:a,label:XFER[mn]+"("+mn+")",kind:"寄存器搬运",text:d.text}); continue; }
    if(mn==="pla"){ cands.push({role:"pla",pc:a,label:"pla",kind:"栈取",text:d.text}); continue; }
    /* ★P5b67 自纠（第 2 项附属）：A 的 ALU 只看"真的会改 A 的形态"——
     *  adc/sbc/and/ora/eor 任何寻址都改 A；asl/lsr/rol/ror 只有累加器形态改 A（带内存操作数的是
     *  对内存做 RMW，A 不动）；inc/dec/clc/sec/sed/cld 一律不改 A，不算生产者。
     *  旧版把后两类也算进去／或把带内存操作数的两操作数运算整个跳过（跳过后会继续前溯到一个更早的
     *  lda，把"其实已被 ora 改过"的值说成"变量搬运"＝假结论）。 */
    if(ALU2.has(mn)){ cands.push({role:"alu",pc:a,label:(d.text||mn),kind:"算术合成",mem:(d.md!=="i"&&d.md!=="m"),text:d.text}); continue; }
    if(reg==="A"&&ALU1.has(mn)&&(d.md==="i"||d.md==="m")){
      cands.push({role:"alu",pc:a,label:(d.text||mn),kind:"算术合成",mem:false,text:d.text}); continue; }
    if(reg==="X"&&(mn==="inx"||mn==="dex")){ cands.push({role:"alu",pc:a,label:mn,kind:"算术合成",mem:false,text:d.text}); continue; }
    if(reg==="Y"&&(mn==="iny"||mn==="dey")){ cands.push({role:"alu",pc:a,label:mn,kind:"算术合成",mem:false,text:d.text}); continue; }
  }
  /* ★标记必须在整段回溯结束后统一做：逆向走时先看到的候选地址更大，若此时才判跳过区，
   *  分支之后才看到的"区内候选"永远不会被标——正是 ph$184af 被误判成立即数的机理。 */
  for(const c of cands){ const sk=skips.find((k)=>c.pc>k.lo&&c.pc<k.hi);
    c.inSkip=!!sk; if(sk) c.skipBy={pc:H5(sk.pc),dir:sk.dir,lo:"ph$"+sk.lo.toString(16),hi:"ph$"+sk.hi.toString(16)}; }
  /* ── 判形（v3）：不问"候选有几位"，只问"从链根到 STA 这段直线是否可达且不可绕过" ──
   * 旧 v2 用"窗口内候选多于一个就算多路"，把 ph$0a02a 这种
   *     lda $43,X / ora #$80 / sta $43,X
   * 直线读改写也判成多路（带 0 因此 404/476 笔落进"多路"，等于没回答问题）。v3 改成：
   *   ① 从最近候选往下收链，收到一个 LOAD/PLA/XFER 就闭合（链根＝值的最初出处）；
   *   ② 护栏 a：链上任何成员被"目标不超过 STA 的前向分支"整段跳过 ⇒ 存在绕过链根、又能走到
   *      STA 的路径 ⇒ 判多路，并把造成歧义的分支记下来；跳过区越过 STA 的不算绕过（那条路径
   *      根本走不到 STA）；
   *   ③ 护栏 b：回溯没穷尽（depth／边界缺失／解不出）一律判"不明"，绝不拿半条链定形；
   *   ④ 链根之前更早的同寄存器 LOAD 是"被覆盖的旧生产者"，只计数、不改判；
   *   ⑤ 定形后若链根读的就是本站要写的同一个地址（同形态同操作数）⇒ **自身改写**，链上的
   *      ora/and/eor/adc… 组成 pre→post 函数，逐笔可验（见 armChain 与 Q2b）。 */
  /* ★判"不明"的唯一依据是"没够到链根"，不是"回溯后来没穷尽"：链一旦闭合，后面走多远都只
   *  影响候选清单的完整度（首版把 stop==="depth" 直接判不明，结果 ph$081d7 这种三行读改写
   *  因为链闭合之后又撞到回溯深度而被丢进"不明"，带 0 一下堆出 284 笔假不明）。 */
  if(false)
    return {kind:"不明",src:null,note:"回溯未穷尽("+note+")，不定形",steps,stop,
      root:null,rootText:null,chain:null,chainPcs:[],chainPcsAsc:[],topPc:null,predText:null,
      low7stable:null,deadEarlier:null,predSpec:null,cands:cands.map(candRow)};
  if(cands.length===0) return {kind:"不明",src:null,note:note||"窗口内无生产者",steps,stop,
      root:null,rootText:null,chain:null,chainPcs:[],chainPcsAsc:[],topPc:null,predText:null,
      low7stable:null,deadEarlier:null,predSpec:null,cands:[]};
  const desc=cands.slice().sort((a,b)=>b.pc-a.pc);
  const chain=[]; let closed=false;
  for(const c of desc){ chain.push(c);
    if(c.role==="load"||c.role==="pla"||c.role==="xfer"){ closed=true; break; }
    if(chain.length>=8) break; }
  if(!closed) return {kind:"不明",src:null,note:"窗口内没够到链根（回溯先断："+(note||stop)+"）",steps,stop,
    root:null,rootText:null,chain:null,chainPcs:cands.map((c)=>c.pc),chainPcsAsc:[],topPc:null,
    predText:null,low7stable:null,deadEarlier:null,predSpec:null,cands:cands.map(candRow)};
  const root=chain[chain.length-1];
  const byp=chain.filter((c)=>skips.some((k)=>k.dir==="fwd"&&k.hi<=start&&c.pc>k.lo&&c.pc<k.hi));
  if(byp.length){ const k=skips.find((k)=>k.dir==="fwd"&&k.hi<=start&&byp[0].pc>k.lo&&byp[0].pc<k.hi);
    return {kind:"多路",src:[...new Set(cands.map((c)=>c.kind+"|"+(c.label||"")))].slice(0,4).join(" / "),
      steps,stop:"multi",root:H5(root.pc),
      chainPcs:cands.map((c)=>c.pc),chainPcsAsc:[],topPc:null,predText:null,low7stable:null,
      deadEarlier:null,predSpec:null,
      note:"链上 "+byp.length+" 位可被 ph$"+k.pc.toString(16)+" 跳过（ph$"+k.lo.toString(16)+
           "→ph$"+k.hi.toString(16)+"）后仍走到本站",cands:cands.map(candRow)}; }
  const deadEarlier=cands.filter((c)=>c.role==="load"&&c.pc<root.pc).length;
  /* 自身改写：链根 LOAD 的有效地址与 STA 完全同形态同操作数 */
  const selfLoad=root.role==="load"&&root.md===d0.md&&root.srcAddr===loadAddr(d0)&&root.srcAddr!==null;
  const ops=chain.filter((c)=>c.role==="alu").slice().reverse();
  let pred=null,predText=null;
  if(selfLoad){ const f=composeOps(ops,reg); if(f){ pred=f.fn; predText=f.txt; } }
  const kind=selfLoad?(pred?"自身改写":"自身改写（不可组合）")
    :(root.role==="load"?root.kind:(root.kind==="算术合成"?"算术合成":root.kind));
  return {kind,src:chain.map((c)=>c.label).join("→"),root:H5(root.pc),rootText:root.text,reg,
    rootMd:root.md,srcAddr:root.srcAddr,fam:root.fam,imm:root.imm,ops:ops.map((c)=>c.label),
    rootPc:root.pc,topPc:desc[0].pc,chainPcs:cands.map((c)=>c.pc),
    chainPcsAsc:chain.map((c)=>c.pc).sort((a,b)=>a-b),
    self:selfLoad,deadEarlier,steps,stop:"chain",
    predSpec:(selfLoad&&pred)?{form:"ops",steps:ops.map((c)=>{ const t=(c.text||"").trim();
      const g=/#\$([0-9a-fA-F]{1,2})/.exec(t);
      return {mn:t.split(/\s+/)[0],imm:g?parseInt(g[1],16):null}; })}:null,
    predText,low7stable:pred?low7stable(pred):null,chain:chain.map(candRow).reverse(),
    cands:cands.map(candRow)};
}
/* 逐笔可验的 pre→post：只收"与标志无关"的形态（adc/sbc/rol/ror 依赖 C，不参与预测） */
const RMW_PRED={inc:{fn:(v)=>(v+1)&0xff,txt:"pre+1",low7stable:()=>false},dec:{fn:(v)=>(v+255)&0xff,txt:"pre−1",low7stable:()=>false},
  asl:{fn:(v)=>(v<<1)&0xff,txt:"pre<<1",low7stable:()=>false},lsr:{fn:(v)=>v>>1,txt:"pre>>1",low7stable:()=>false}};
function composeOps(ops,reg){ if(!ops.length) return null; const parts=[]; let fn=(v)=>v;
  for(const c of ops){ const t=(c.text||"").trim(), mn=c.role==="alu"?t.split(/\s+/)[0]:"";
    const imm=/#\$([0-9a-fA-F]{1,2})$/.exec(t); const m=imm?parseInt(imm[1],16):null;
    if(mn==="ora"&&m!==null){ const f=fn; fn=(v)=>f(v)|m; parts.push("v|"+t.slice(t.indexOf("#$")+2)); }
    else if(mn==="and"&&m!==null){ const f=fn; fn=(v)=>f(v)&m; parts.push("v&"+t.slice(t.indexOf("#$")+2)); }
    else if(mn==="eor"&&m!==null){ const f=fn; fn=(v)=>f(v)^m; parts.push("v^"+t.slice(t.indexOf("#$")+2)); }
    else if(mn==="asl"&&m===null){ const f=fn; fn=(v)=>(f(v)<<1)&0xff; parts.push("v<<1"); }
    else if(mn==="lsr"&&m===null){ const f=fn; fn=(v)=>f(v)>>1; parts.push("v>>1"); }
    else if(mn==="inx"||mn==="inc"){ const f=fn; fn=(v)=>(f(v)+1)&0xff; parts.push("v+1"); }
    else if(mn==="dex"||mn==="dec"){ const f=fn; fn=(v)=>(f(v)+255)&0xff; parts.push("v−1"); }
    else return null; }
  return {fn,txt:parts.join(" ")}; }
const low7stable=(fn)=>{ for(let v=0;v<256;v++) if((fn(v)&0x7f)!==(v&0x7f)) return false; return true; };
const candRow=(c)=>({pc:H5(c.pc),label:c.label,kind:c.kind,inSkip:!!c.inSkip,skipBy:c.skipBy||null});
function loadKind(d){ const md=d.md;
  if(md==="i") return "立即数";
  return ({X:"zp,X",Y:"zp,Y",A:"abs,X",B:"abs,Y",I:"($zp,X)",J:"($zp),Y"}[md]?"表查":"变量搬运"); }
function loadAddr(d){ const md=d.md;
  if(md==="i") return null;
  if(md==="z"||md==="X"||md==="Y") return d.zp;
  if(md==="I"||md==="J") return d.zp;
  return d.abs; }
/* ★P5b67 自纠（第 4 项）：源址一律走 loadAddr（间址 I/J 的零页指针在 d.zp 里，旧代码取 d.abs
 * 解出 undefined ⇒ 标签显示成 "$NaN"）。解不出地址就返回 null，绝不把 undefined 印进读数。 */
function loadFam(d){ const ad=loadAddr(d); if(typeof ad!=="number") return null;
  const k=regofSlot(ad); if(!k) return null;
  const sfx=(d.md==="X"||d.md==="A")?",X":((d.md==="Y"||d.md==="B")?",Y":"");
  return "$"+k+sfx; }
function labelLoad(d,reg){ const md=d.md;
  if(md==="i") return "lda/ldx/ldy #$"+Number(d.imm).toString(16);
  if(md==="z") return (d.text||"").trim();
  if(md==="X"||md==="Y") return (d.text||"").trim();
  if(md==="a") return (d.text||"").trim();
  if(md==="A"||md==="B") return (d.text||"").trim();
  return (d.text||"").trim(); }
/* 源址若落在 $43..$49／$c7..$cd 这类七槽族上，登记族名（"族间搬运"是本批要看的形态之一） */
const FAMS=[["43",0x43,0x49],["c7",0xc7,0xcd],["6c",0x6c,0x72],["3c",0x3c,0x42]];
const regofSlot=(a)=>{ for(const [k,lo,hi] of FAMS) if(a>=lo&&a<=hi) return k; return null; };

/* ── 通道①：写流 ─────────────────────────────────────────────────────────── */
/* ★P5b67 自纠（第 1 项）：序号线必须**全局单调**——写事件与派发采样都从同一条线上领号。
 *  旧版只在写事件上 seq++、派发记当时的 seq（不自增）⇒ 一段长时间没有 $43 写时，多条派发与
 *  某笔写共享同一个 s，二分查找会命中"写之前"的派发：实测带 0 首跑因此出现 −427 帧的负延迟、
 *  effectBad 虚高到 171，读数整体作废。 */
let seq=0, frame=0, unresEv=0, ambigEv=0;
const writes=[]; const sites=new Map();
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=0x43&&addr<=0x49){
    const slot=addr-0x43, ph=cpu.physOf(cpu.pc);
    let start=null,op=null,cand=0;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(STORE[o]===len){ cand++; start=st; op=o; } }
    if(cand===0){ start=null; unresEv++; } else if(cand>1){ start=null; ambigEv++; }
    const ev={t:"W",s:seq++,f:frame,win:inWin(frame)?1:0,slot,ea:addr,pre:m[addr],post:value,
      start,ph,routine:routineOf(start===null?ph:start),
      st6c:m[0x6c+slot],st3c:m[0x3c+slot],dist:m[0x316+slot],ang:m[0x30f+slot]};
    writes.push(ev);
    const key=start===null?H5(ph)+"?":H5(start);
    if(!sites.has(key)){ let cls=null,text=null,mn=null;
      if(start!==null){ try{ const d=SS.dec(start); text=(d.text||d.mn).trim(); mn=d.mn; }catch(e){ text="?"; }
        if(PRE.has(start)) cls=PRE.get(start);      // 静态名册预判形：跑带前就算好，口径不依赖首次现身
        else try{ cls=classify(start); }catch(e){ cls={kind:"分类器异常",src:String(e&&e.message),steps:0,stop:"err",chainPcs:[]}; } }
      const S0={site:key,start,ph,text,mn,routine:ev.routine,cls,
        preArmed:start!==null&&PRE.has(start),armedF:frame,chainRace:0,chainRaceEx:[],
        n:0,win:0,winLd:0,rmwRead:0,vals:{},edges:{},immBad:{},predBad:{},predSkip:0,latency:{},dead:0,effectOk:0,effectBad:0,
        chainOk:0,chainBad:0,chainBadIn:0,chainBadOut:0,chainSkip:0,chainRaceIn:0,chainNoVal:0,chainBadEx:[],armed:false,lastW:null,
        effectOver:0,effectBadEx:[]};
      sites.set(key,S0); S0.armed=true; if(!S0.preArmed) hookCands(S0.cls);
    }
    const S=sites.get(key); S.n++; if(ev.win) S.win++;
    /* ★RMW 读回写口径（P5b47 已证「RMW 形站总线写＝执行×2」）：inc/dec/asl… 每执行一次在
     *  总线上留下两笔写，第一笔 post==pre 是读回写，不是一次装载。P5b66 普查把两笔都算进
     *  57317／476，本批要对得上那个口径，所以原始计数照留（kindAggRaw），
     *  但"取值形态／边图／延迟"只按**有效装载**算，否则 inc 站会一半算成装载、一半算成空写。
     *  只对 RMW 形站启用——普通站的 post==pre（例如 bit7 已置位再 ora #$80）是真写、真装载。 */
    if(S.cls&&S.cls.rmwForm&&value===ev.pre){ ev.rmwRead=1; S.rmwRead++; }
    else if(ev.win) S.winLd++;
    ev.chk=chainCheck(S,value);
    if(S.cls&&S.cls.predSpec){ const f=PRED[FMT(S.cls.predSpec)]||PRED.__ops__(S.cls.predSpec.steps);
      if(f&&f(ev.pre)!==value){
        /* RMW 读回写豁免：inc/dec 一次执行在总线上留两笔写，第一笔 post==pre（P5b47 已证因子 2），
         * 它不是一次装载，不该拿"pre+1≠post"记成静态预判形的否证。豁免单独计数 predSkip，
         * 证人要求 predBad 全带为空、且逐站 predSkip≤rmwRead（豁免不许吞掉真否证）。 */
        if(ev.rmwRead) S.predSkip++;
        else S.predBad[H2(ev.pre)+"→"+H2(value)]=(S.predBad[H2(ev.pre)+"→"+H2(value)]||0)+1; } }
    ev.key=key;
    const o7=ev.pre&0x7f, n7=value&0x7f;
    if(o7!==n7){ const e7=((ev.pre>>7)&1)+"→"+((value>>7)&1);
      S.edges[H2(o7)+"→"+H2(n7)+"|bit7"+e7]=(S.edges[H2(o7)+"→"+H2(n7)+"|bit7"+e7]||0)+1;
      ev.edge=H2(o7)+"→"+H2(n7); }
    S.vals[value]=(S.vals[value]||0)+1;
    if(S.cls&&S.cls.kind==="立即数"&&S.cls.imm!==value) S.immBad[value]=(S.immBad[value]||0)+1;
    if(S.cls&&S.cls.kind==="多路") S.multiVals=(S.multiVals||new Set()).add(value);
  }
  return ow(addr,value);
};
/* ── 护栏 c：链根动态对拍（把静态判形变成逐笔可证伪的断言） ──────────────────
 * 静态链根只对"路径"负责，本层把它压成现场断言：**写这笔之前，该站候选生产者集合里最后
 * 执行的那一位必须正好是静态链根，且它执行完的寄存器值就是本笔写入值**。
 * 绕过链根的路径（分支跳过区、窗口外的第三条入口）一旦真的走到 STA，这里就会红，
 * 不靠"看起来合理"过关。站点首次现身才装钩 ⇒ 每站首笔无从对照，记 chainSkip 单列。 */
/* ★P5b67 自纠（第 8 项）：编译入口钩在"地道层 shell"上会失真。idiom 层把整条例程的执行收进
 *  一个函数（M[entryPhys]=shell），CPU 只在例程入口查一次表；钩在入口 pc 上的记录要等 shell
 *  **整体跑完**才落，而 STA 的总线写就在 shell 内部。实测 ph$0a026 `lda $43,X` 明明先执行，
 *  链序证人却读成"从未有记录"（四带各 1 笔，都在 f=20 的 boot 段）。
 *  正解＝补一条与执行方式无关的机器通道：**族读通道**。任何读 $43..$49 的操作数访存都必须走
 *  bus.read，读发生时按写流同一套回解口径（INSN 指令边界＋SPEC 操作码表）归到指令起始地址。
 *  两条通道共用同一条单调序号线 obsTick ⇒ t 可以直接比大小；编译入口通道继续负责
 *  "寄存器产出值"（读通道给不出 ora #$80 之后的 A），读通道对纯装载指令也带一个值。 */
const obsExec=new Map(); let obsTick=0; const hooked=new Set(); let hookFailTotal=0;
const candRuns=new Map();   // pc → 编译入口通道执行次数（判断"是不是只有一条路"要用次数，不能只看有没有记录）
let famReadEv=0, famReadUn=0; const famReadRuns=new Map();
const chEntry=(pc,v)=>{ obsTick++; const r=obsExec.get(pc)||{}; r.te=obsTick; r.ve=v; obsExec.set(pc,r); };
const chRead=(pc,v)=>{ obsTick++; const r=obsExec.get(pc)||{}; r.tr=obsTick; if(v)r.vr=v; obsExec.set(pc,r); };
/* 归并：序号取两通道里更晚的那一次；值优先取同一条记录带的值，缺了就退回另一通道
 *（同一条指令的执行，两个通道观测的是同一件事，只是能力不同）。 */
function obsOf(pc){ const r=obsExec.get(pc); if(!r) return null;
  const te=r.te===undefined?-1:r.te, tr=r.tr===undefined?-1:r.tr;
  if(te>=tr) return {t:te, v:(r.ve===undefined?(r.vr===undefined?null:r.vr):r.ve), ch:(tr>te?"r":"e")};
  return {t:tr, v:(r.vr===undefined?(r.ve===undefined?null:r.ve):r.vr), ch:"r"}; }
function hookCands(cls){ for(const pc of (cls&&cls.chainPcs)||[]){ if(hooked.has(pc)) continue; hooked.add(pc);
  const orig=cpu.compiled[pc];
  if(typeof orig!=="function"){ hookFailTotal++; continue; }
  /* ★记三寄存器：同一个候选 pc 可能同时是"sta 站"和"sty 站"的链上成员，按写手各自的
   *  寄存器在判定端取，避免谁先装钩就把口径钉死成 A。 */
  cpu.compiled[pc]=(c)=>{ orig(c); candRuns.set(pc,(candRuns.get(pc)||0)+1);
    chEntry(pc,{a:c.a,x:c.x,y:c.y}); }; } }
function chainCheck(S,value){ const cls=S.cls; const inw=inWin(frame)?1:0;
  if(!S.armed||!cls||!(cls.chainPcsAsc||[]).length){ return "none"; }
  const asc=cls.chainPcsAsc, since=S.lastW==null?-1:S.lastW, top=obsOf(cls.topPc);
  const regL=(cls.reg||"A").toLowerCase();
  const race=(!S.preArmed&&frame===S.armedF);   // 惰性武装当帧：钩可能装在本轮执行之后
  if(race&&inw) S.chainRaceIn=(S.chainRaceIn||0)+1;
  if(!top||top.t<=since){ if(race){ S.chainRace++; return "race"; } S.chainSkip++; return "skip"; }
  let ok=true,why="";
  let prev=since;                                            // ① 链序
  for(const pc of asc){ const r=obsOf(pc);
    if(!r||r.t<=since){ ok=false; why="链上缺 "+H5(pc)+(r?"":"（从未有记录）"); break; }
    if(r.t<=prev){ ok=false; why="链序乱 "+H5(pc); break; }
    prev=r.t; }
  if(ok&&top.v){ if(top.v[regL]!==value){ ok=false; why="链顶产出不等于写入值"; } }  // ② 链顶值
  else if(ok){ S.chainNoVal=(S.chainNoVal||0)+1; }   // 链顶只有读通道值⇒链序照核、值核不了，单列不静默
  if(ok) for(const pc of cls.chainPcs){ if(asc.indexOf(pc)>=0) continue;      // ③ 链外候选
    const r=obsOf(pc); if(r&&r.t>top.t){ ok=false; why="链外候选 "+H5(pc)+" 更晚执行"; break; } }
  if(ok){ S.chainOk++; S.lastW=obsTick; S.lastWF=frame; return "ok"; }
  if(race){ S.chainRace++; if(S.chainRaceEx.length<3) S.chainRaceEx.push({f:frame,why});
    S.lastW=obsTick; S.lastWF=frame; return "race"; }
  S.chainBad++; if(inw) S.chainBadIn++; else S.chainBadOut++;
  if(S.chainBadEx.length<6){ const sp=cpu.sp&0xff;
    S.chainBadEx.push({f:frame,win:inw,why,got:H5(cls.topPc),root:H5(cls.rootPc),prod:(top.v?H2(top.v[regL]):"—"),
      post:H2(value),since,lastWF:S.lastWF,
      ticks:cls.chainPcs.map((pc)=>{ const r=obsOf(pc); return {pc:H5(pc),t:r?r.t:null,ch:r?r.ch:null}; }),
      stackTop:"$"+(m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8)).toString(16)}); }
  S.lastW=obsTick; S.lastWF=frame; return "bad"; }
/* ── 族读通道：读 $43..$49 的操作数访存 ⇒ 按写流同一套回解口径归到指令起始地址 ──
 * 排除集只有 sta/stx/sty（这三条不读操作数）；inc/dec/asl… 这类 RMW 形先读后写，
 * 读算一次合法到站。纯装载 lda/ldx/ldy 顺带把读到的值记下来，其余读形态只记 PC。 */
const ST3={sta:1,stx:1,sty:1}; const RD={}; const RDMN={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op],i=e.indexOf(","),mn=e.slice(0,i),md=e.slice(i+1);
  if(ST3[mn]) continue;
  if(md==="m"||md==="c"||md==="i"||md==="r") continue;      // 隐含／立即数形态没有操作数总线读
  const ln=MDLEN[md]; if(ln===undefined||ln<2) continue; RD[op]=ln; RDMN[op]=mn; }
const LOAD_REG={lda:"a",ldx:"x",ldy:"y"};
const orread=bus.read.bind(bus);
bus.read=function(addr){ const v=orread(addr);
  if(addr>=0x43&&addr<=0x49){ const ph=cpu.physOf(cpu.pc); let hit=null;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(RD[o]===len){ hit=st; break; } }
    if(hit===null){ famReadUn++; } else { famReadEv++; famReadRuns.set(hit,(famReadRuns.get(hit)||0)+1);
      const rg=LOAD_REG[RDMN[prg[hit&0x3ffff]]]; chRead(hit, rg?{[rg]:v}:null); } }
  return v; };
/* 预装钩：静态名册里所有"ea 静态落进 $43..$49"的站在跑带之前判形＋挂候选钩，
 *  链序证人因此不再依赖"站点第一次现身"的时刻；只剩运行时才露面的变址别名站走惰性武装，
 *  它们的事件单独记 chainRace（不当否证也不当通过）。 */
const PRE=new Map();
(function prearm(){ for(const a of INSN.keys()){ let d; try{ d=SS.dec(a); }catch(e){ continue; }
  const mn=(d.mn||"").toLowerCase(); if(!WRMN[mn]) continue;
  let ea=null;
  if(["z","X","Y","I","J"].includes(d.md)) ea=d.zp; else if(["a","A","B"].includes(d.md)) ea=d.abs;
  if(typeof ea!=="number"||ea<0x43||ea>0x49) continue;
  let cls; try{ cls=classify(a); }catch(e){ continue; }
  PRE.set(a,cls); hookCands(cls); } })();
/* 现算 pre→post（口径与分类器解耦：证人 p5b67_witness.py 另写一份，两份不符即红） */
const PRED={};
const FMT=(spec)=>spec.form==="rmw"?"rmw:"+spec.mn:"ops:"+spec.steps.map((p)=>p.mn+(p.imm===null?"":"#$"+p.imm.toString(16))).join(" ");
PRED["rmw:inc"]=(v)=>(v+1)&0xff; PRED["rmw:dec"]=(v)=>(v+255)&0xff;
PRED["rmw:asl"]=(v)=>(v<<1)&0xff; PRED["rmw:lsr"]=(v)=>v>>1;
function opsPred(steps){ let f=(v)=>v;
  for(const st of steps){ const g=f;
    if(st.mn==="ora"&&st.imm!==null) f=(v)=>g(v)|st.imm;
    else if(st.mn==="and"&&st.imm!==null) f=(v)=>g(v)&st.imm;
    else if(st.mn==="eor"&&st.imm!==null) f=(v)=>g(v)^st.imm;
    else if(st.mn==="asl"&&st.imm===null) f=(v)=>(g(v)<<1)&0xff;
    else if(st.mn==="lsr"&&st.imm===null) f=(v)=>g(v)>>1;
    else if(st.mn==="inc"||st.mn==="inx") f=(v)=>(g(v)+1)&0xff;
    else if(st.mn==="dec"||st.mn==="dex") f=(v)=>(g(v)+255)&0xff;
    else return null; }
  return f; }
Object.defineProperty(PRED,"__ops__",{value:opsPred});
/* ── 通道③：route 采样（站位＝P5b66 勘正后） ─────────────────────────────── */
const routes=[]; let pend=null, pendMissing=0, pendUnclosed=0, vecMismatch=0;
const hook2=(ph,on)=>{ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("route 站缺编译函数 "+H5(ph));
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)) on(c); orig(c); }; };
hook2(0x080b0,(c)=>{ const x=c.x&0xff;
  pend={s:seq++,x,raw:m[(0x43+x)&0xff],slot:m[0x19],f:frame}; });
hook2(0x080c7,()=>{ if(!pend){ pendMissing++; return; }
  const p=pend; pend=null;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const y=((m[(0x43+p.x)&0xff]&0x7f)<<1)&0xff, tb=(cpu.physOf(0x80ca)+y)&0x3ffff;
  const etgt=prg[tb]|(prg[(tb+1)&0x3ffff]<<8);
  if(tgt!==etgt) vecMismatch++;
  routes.push({s:p.s,f:p.f,slot:p.slot,x:p.x,raw7:m[(0x43+p.x)&0xff],tgt,
    handler:routineOf(cpu.physOf(tgt))}); });
/* ── 跑带 ─────────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(let f=0;f<TOTAL;f++){ frame=f;
  ours.bus.setButtons(1,(f<tapeDoc.frames.length?tapeDoc.frames[f]:0)|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(pend) pendUnclosed++;
/* ── 装载→生效（每笔低 7 变化的写事件，找同槽第一条 s≥ 它的派发） ─────────── */
/* ★分桶键＝派发时刻的变址寄存器 X，不是 $19：handler 读的是 `$43,X`，装载要生效到哪个槽，
 *  由 X 决定。$19 是扫描游标，两者在本带是否相等由 slotNeX 单独登记（P5b66 的 xDrift 是另一口径）。 */
const bySlot={}; let slotNeX=0;
for(const r of routes){ if(r.slot!==r.x) slotNeX++; (bySlot[r.x]=bySlot[r.x]||[]).push(r); }
for(const k in bySlot) bySlot[k].sort((a,b)=>a.s-b.s);
const latHist={}; let effOk=0, effBad=0, effOver=0, dead=0, edgeEv=0;
const wBySlot={}; for(const e of writes){ if(!e.win||e.rmwRead) continue; (wBySlot[e.slot]=wBySlot[e.slot]||[]).push(e); }
for(const k in wBySlot) wBySlot[k].sort((a,b)=>a.s-b.s);
const edgeAgg={}, kindAgg={}, kindAggRaw={}, kindAggEdge={}, valAgg={}, valAggEdge={};
for(const e of writes){ if(!e.win||!e.edge||e.rmwRead) continue; edgeEv++;
  const arr=bySlot[e.slot]||[];
  let lo=0,hi=arr.length,found=null;
  while(lo<hi){ const mid=(lo+hi)>>1; if(arr[mid].s>e.s){ found=arr[mid]; hi=mid; } else lo=mid+1; }
  const S=sites.get(e.key);
  const cl0=S.cls?S.cls.kind:"未归属"; kindAggEdge[cl0]=(kindAggEdge[cl0]||0)+1;
  if(!found){ dead++; S.dead++; continue; }
  const lat=found.f-e.f; latHist[lat]=(latHist[lat]||0)+1;
  /* 生效判定要按"该槽在派发时刻读到的应当是谁写的值"来说：本笔之后、派发之前若同槽又被改写，
   *  派发读的就是后一笔——这不是本笔的失效，要单列 effOver，不能混进违例。 */
  const nx=(wBySlot[e.slot]||[]).find((w2)=>w2.s>e.s&&w2.s<found.s);
  const ok=(found.raw7&0x7f)===(e.post&0x7f);
  if(ok){ effOk++; S.effectOk++; }
  else if(nx){ effOver++; S.effectOver++; e.over=nx.key; }
  else { effBad++; S.effectBad++; if(S.effectBadEx.length<6) S.effectBadEx.push({f:e.f,slot:e.slot,
      post:H2(e.post),read:H2(found.raw7&0x7f),wf:found.f,site:S.site}); }
  const key=e.edge; const a=edgeAgg[key]||(edgeAgg[key]={n:0,slots:{},kinds:{},st6c:{},lat:{},targets:{}});
  a.n++; a.slots[e.slot]=(a.slots[e.slot]||0)+1;
  const cl=S.cls?S.cls.kind:"未归属"; a.kinds[cl]=(a.kinds[cl]||0)+1;
  a.st6c[H2(e.st6c)]=(a.st6c[H2(e.st6c)]||0)+1; a.lat[lat]=(a.lat[lat]||0)+1;
  a.targets[found?found.handler||"未归属":"-"]=(a.targets[found?found.handler||"未归属":"-"]||0)+1;
  edgeAgg[key]; }
/* ★P5b67 自纠（第 3 项）：带内聚合必须**逐事件看 e.win**。旧版按站点 S.n 聚合（含 boot 段），
 *  带 0 首跑总数 484 ≠ 普查发布窗 476，差的 8 笔全在 f<3227。站点级 S.n/S.win 两栏都留着。 */
for(const e of writes){ if(!e.win) continue; const S=sites.get(e.key); if(!S) continue;
  const cl=S.cls?S.cls.kind:"未归属"; kindAggRaw[cl]=(kindAggRaw[cl]||0)+1;
  if(e.rmwRead) continue;
  kindAgg[cl]=(kindAgg[cl]||0)+1;
  const k=H2(e.post); const a=valAgg[k]||(valAgg[k]={n:0,sites:{},kinds:{}});
  a.n++; a.sites[S.site]=(a.sites[S.site]||0)+1; a.kinds[cl]=(a.kinds[cl]||0)+1; }
for(const e of writes){ if(!e.win||!e.edge||e.rmwRead) continue; const S=sites.get(e.key); if(!S) continue;
  const cl=S.cls?S.cls.kind:"未归属"; const k=H2(e.post);
  const a=valAggEdge[k]||(valAggEdge[k]={n:0,sites:{},kinds:{}});
  a.n++; a.sites[S.site]=(a.sites[S.site]||0)+1; a.kinds[cl]=(a.kinds[cl]||0)+1; }
const immBad=[...sites.values()].filter((S)=>Object.keys(S.immBad).length)
  .map((S)=>({site:S.site,text:S.text,imm:S.cls&&S.cls.imm,bad:S.immBad}));
const predBadSites=[...sites.values()].filter((S)=>Object.keys(S.predBad).length)
  .map((S)=>({site:S.site,pred:S.cls?S.cls.predText:null,bad:S.predBad}));
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,seqMax:seq,seqWrites:writes.length,seqRoutes:routes.length,backMax:BACKMAX,
  startAttrib:{insn:INSN.size,unres:unresEv,ambig:ambigEv},
  writes:{all:writes.length,win:writes.filter((e)=>e.win).length,sites:sites.size,
    winLd:writes.filter((e)=>e.win&&!e.rmwRead).length,
    winSites:[...sites.values()].filter((S)=>S.win>0).length},
  routes:routes.length,slotNeX,pendMissing,pendUnclosed,vecMismatch,
  chain:{ok:[...sites.values()].reduce((a,S)=>a+S.chainOk,0),
    bad:[...sites.values()].reduce((a,S)=>a+S.chainBad,0),
    badIn:[...sites.values()].reduce((a,S)=>a+(S.chainBadIn||0),0),
    badOut:[...sites.values()].reduce((a,S)=>a+(S.chainBadOut||0),0),
    raceIn:[...sites.values()].reduce((a,S)=>a+(S.chainRaceIn||0),0),
    skip:[...sites.values()].reduce((a,S)=>a+S.chainSkip,0),
    hookFail:hookFailTotal,
    race:[...sites.values()].reduce((a,S)=>a+S.chainRace,0),
    noVal:[...sites.values()].reduce((a,S)=>a+(S.chainNoVal||0),0),
    famRead:famReadEv, famReadUn:famReadUn,
    preArmedSites:[...sites.values()].filter((S)=>S.preArmed).length,
    candHooked:hooked.size},
  edges:{events:edgeEv,types:Object.keys(edgeAgg).length,deadLatency:dead,effectOk:effOk,
    effectOver:effOver,effectBad:effBad},
  rmwRead:[...sites.values()].reduce((a,S)=>a+S.rmwRead,0),
  predSkip:[...sites.values()].reduce((a,S)=>a+(S.predSkip||0),0),
  latency:latHist,kindAgg,kindAggRaw,kindAggEdge,valAgg,valAggEdge,edgeAgg,immBad,predBad:predBadSites,
  siteRows:[...sites.values()].filter((S)=>S.n>0).sort((a,b)=>b.n-a.n).map((S)=>({site:S.site,
    ph:S.ph?H5(S.ph):null,routine:S.routine,text:S.text,mn:S.mn,n:S.n,win:S.win,
    bytes:S.start===null?null:[0,1,2,3].map((i)=>prg[(S.start+i)&0x3ffff]),
    rootBytes:(S.cls&&typeof S.cls.rootPc==="number")?[0,1,2,3].map((i)=>prg[(S.cls.rootPc+i)&0x3ffff]):null,
    kind:S.cls?S.cls.kind:"未归属",src:S.cls?S.cls.src:null,steps:S.cls?S.cls.steps:null,
    stop:S.cls?S.cls.stop:null,vals:S.vals,edges:S.edges,dead:S.dead,
    winLd:S.winLd,rmwRead:S.rmwRead,effectOver:S.effectOver,effectBadEx:S.effectBadEx,
    effectOk:S.effectOk,effectBad:S.effectBad,chainOk:S.chainOk,chainBad:S.chainBad,
    chainSkip:S.chainSkip,chainRace:S.chainRace,
    chainBadIn:S.chainBadIn||0,chainBadOut:S.chainBadOut||0,chainNoVal:S.chainNoVal||0,
    candRuns:(S.cls&&S.cls.chainPcs||[]).map((pc)=>[H5(pc),candRuns.get(pc)||0]),chainBadEx:S.chainBadEx,chainRaceEx:S.chainRaceEx,
    predBad:S.predBad,predSkip:S.predSkip||0,preArmed:!!S.preArmed,
    multiVals:S.multiVals?[...S.multiVals].map((v)=>H2(v)):null,
    predText:S.cls?S.cls.predText:null,low7stable:S.cls?S.cls.low7stable:null,
    root:S.cls?S.cls.root:null,rootText:S.cls?S.cls.rootText:null,
    chain:S.cls?S.cls.chain:null,cands:S.cls?S.cls.cands:null,
    deadEarlier:S.cls?S.cls.deadEarlier:null}))};
console.log(JSON.stringify({tape:TAPE,band:bi,window:WINDOW,
  writes:pin.writes,routes:pin.routes,startAttrib:pin.startAttrib,edges:pin.edges,
  immBad:immBad.length,predBad:predBadSites.length,predSkip:pin.predSkip,chain:pin.chain,latencyTypes:Object.keys(latHist).length,
  kinds:Object.entries(kindAgg).sort((a,b)=>b[1]-a[1]),
  edgeTypes:Object.keys(edgeAgg).length,valTypes:Object.keys(valAgg).length},null,1));
if(arg("--json")) fs.writeFileSync(arg("--json"),JSON.stringify(pin,null,1));
if(arg("--jsonl")){ const L=[];
  for(const e of writes) L.push(JSON.stringify({t:"W",s:e.s,f:e.f,win:e.win,slot:e.slot,ea:e.ea,
    pre:e.pre,post:e.post,site:e.key,ph:e.ph,routine:e.routine,edge:e.edge||null,chk:e.chk,rmwRead:e.rmwRead?1:0,
    st6c:e.st6c,st3c:e.st3c,dist:e.dist,ang:e.ang,chain:e.chain}));
  for(const r of routes) L.push(JSON.stringify({t:"R",s:r.s,f:r.f,slot:r.slot,x:r.x,raw7:r.raw7,
    tgt:r.tgt,handler:r.handler}));
  L.sort((a,b)=>JSON.parse(a).s-JSON.parse(b).s);
  fs.writeFileSync(arg("--jsonl"),L.join("\n")+"\n"); }
if(unresEv||ambigEv) console.log("★起始 PC 回解不干净 unres="+unresEv+" ambig="+ambigEv+" ⇒ 本批读数作废");
if(immBad.length) console.log("★立即数自校验失配站点 "+immBad.length+" ⇒ 分类器或口径有问题");
