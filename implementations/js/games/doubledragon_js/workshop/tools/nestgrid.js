"use strict";
/* P5c14 · dd2-nest-grid/v1 生成器：属性向量表**嵌套派发族**（k7/$AFC2、k8/$B019、k17/$B10F）
 * 的机器级分层差分——第十二条通道。
 *
 * 批次性质：机器级差分批次，**不是**取证批次。不命名 R-*，Game::tick() 不接线，
 * 领域 crate 零改动。
 *
 * 批次问题（P5c13 登记的结构观察，本批正面回答）：`jsr $AE66` 型嵌套派发**为什么能返回**，
 * 以及返回时把什么交还给调用者。三条子问题：
 *   ① 返回的**条件**是什么——是结构性的（每个嵌套子链都会回来）还是数据的（取决于子流内容）？
 *   ② 返回时**现场还剩什么**——栈是否平衡、$29:$2A 是否逐字节还原、返回址是否恰是那条 jsr 的 jsr+3？
 *   ③ 三员切给子链的**子流指针是怎么算出来的**——三员是三套不同的算法，不是一套。
 *
 * ★ 静态形状（现扫 ROM，不抄 idiom 文档；三员的差异全在这张表里）
 *   k7  $AFC2  偏移源＝ROM 表 $AFF5/$B007（按 $12<2 选腿，绝对变址读）；子指针＝**内联 16 位对**
 *   k8  $B019  偏移源＝ROM 表 $B04E/$B060（同上选腿）；  子指针＝主流址 **＋ 内联单字节**（相对）
 *   k17 $B10F  偏移源＝**无表**，Y＝2×$bf,$12＋2；      子指针＝**内联 16 位对**
 *   共同点：偏移索引都是 `$bf,X` 的**零页变址**（k7/k8 用 X＝$11，k17 用 X＝$12）⇒ X≥$41 回绕。
 *   adv：k7＝#$09（$AFF0）、k8＝#$05（$B049）都是 ROM 字面量；k17 **没有字面量**，
 *   它的 adv＝还原主流之后再 `ldy #$01 / lda ($29),Y` 从**主流第 1 字节**读出的数据。
 *
 * 停表口径（本通道与第十一条不同：必须穿过那条 jsr）
 *   允许执行范围＝连续段 $AE66..$B14B（派发头＋家族窗口＋推进尾＋两个 flag stub）。
 *   出口四类：`ret` 已见到自己的返回站且 PC 到达 $B139（＝本员自己的续流出口，adv 取此刻 A）；
 *   `chain` 预算内没回来（子链还在推进子流，只登记不预测）；`left` PC 离开允许段；`crash`。
 *   「自己的返回站」＝机器在 k0/$AE9D 那条 rts 上弹出的返回址恰等于本员 jsr+2，
 *   **不是**「PC 出现在返回站址」——嵌套深度不同也会路过同一个址。*/
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const T0=Date.now();
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const PRG=romBuf.subarray(16);
const STATUS0=0x24, SP0=0xfd, SEED0=0x5eed0b;
const RAM_LO=0x0000, RAM_N=0x800;
const NEST_LO=0xae66, NEST_HI=0xb14b;     /* 允许执行段：派发头..推进尾＋两个 stub */
const TBL=0xae79, TBL_N=18;
const K0=0xae9d;                          /* 表项 0＝单条 rts＝记录流唯一终止者 */
const STEP_BUDGET=520;
const OUT=arg("--out",path.join(W,"tapes/dd2_nest_grid_v1.jsonl"));
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>n.toString(16).padStart(4,"0");
const hex5=(n)=>"ph$"+hex(n,5);
const IN_RANGE=(pc)=>pc>=NEST_LO&&pc<NEST_HI;
const PG0=[4,5,14,15];
const pgOf=(pg,a)=>pg[(a-0x8000)>>13]*0x2000+(a&0x1FFF);

/* ── 指令表（与执行语义同源的那张 SPEC）────────────────────────────────────── */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
if(SPEC.length!==256) throw new Error("SPEC 项数应为 256，实为 "+SPEC.length);
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const MN=[],MD=[];
SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
const opcMn=(op)=>MN[op]||("???$"+hex(op)), opcMd=(op)=>MD[op]||"m", opcLen=(op)=>LEN[MD[op]]||1;
function decode(a){ const op=PRG[a],md=opcMd(op),len=opcLen(op);
  const o={a,op,mn:opcMn(op),md,len};
  if(md==="r")o.rel=(PRG[a+1]<<24)>>24;
  else if(md==="c")o.acc=1;
  else if(md==="i")o.imm=PRG[a+1];
  else if(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")o.zp=PRG[a+1];
  else o.addr=PRG[a+1]|(PRG[a+2]<<8);
  return o; }
const BRMN={bpl:1,bmi:1,bvc:1,bvs:1,bcc:1,bcs:1,bne:1,beq:1};
/* ── 表项普查＋逐表项走查：只用来立「谁能终止记录流」这条静态事实 ─────────────── */
const TBL_ENTRY=[],TBL_ENTRY2=[];
for(let k=0;k<TBL_N;k++){ TBL_ENTRY.push(PRG[TBL+2*k]|(PRG[TBL+2*k+1]<<8));
  TBL_ENTRY2.push(romBuf[16+TBL+2*k]|(romBuf[16+TBL+2*k+1]<<8)); }
const TBL_DOUBLE_BAD=TBL_ENTRY.filter((v,i)=>v!==TBL_ENTRY2[i]).length;
function walk(entry){
  const seen=new Set(),order=[],jsrs=[],rts=[],outJmp=[],branch=[];
  const st=[entry]; let bad=0;
  while(st.length){ let pc=st.pop();
    for(;;){ if(!IN_RANGE(pc)||pc>=0xb139){ outJmp.push(pc); break; }
      if(seen.has(pc)) break; seen.add(pc); order.push(pc);
      const o=decode(pc);
      if(o.mn==="jsr"){ jsrs.push(pc); if(o.addr>=0xae66&&o.addr<0xae9d) st.push(0); /* 出 span */
        pc+=o.len; continue; }
      if(o.mn==="rts"){ rts.push(pc); break; }
      if(o.mn==="jmp"){ if(o.addr>=0xb139||o.addr<NEST_LO){ outJmp.push(pc); break; }
        st.push(o.addr); break; }
      if(o.mn==="jmpi"){ outJmp.push(pc); break; }
      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff; branch.push(pc);
        if(IN_RANGE(t)&&t<0xb139) st.push(t); else bad++; pc+=o.len; continue; }
      pc+=o.len; } }
  return {pcs:order.sort((a,b)=>a-b),jsrs,rts,outJmp,branch,bad}; }
const WALK={}; for(let k=0;k<TBL_N;k++) WALK[k]=walk(TBL_ENTRY[k]);
const RTS_MEMBERS=[]; for(let k=0;k<TBL_N;k++) if(WALK[k].rts.length) RTS_MEMBERS.push(k);
/* 派发头 $AE66 的逐条解码——「返回条件」这条律的地址就在这七条里，不在任何 handler 里 */
const HEAD=[0xae66,0xae68,0xae6a,0xae6b,0xae6c,0xae71,0xae76].map(decode);
const HEAD_LAW=HEAD.map((o)=>o.mn).join(" ");
if(HEAD_LAW!=="ldy lda asl tay lda lda jmpi")
  throw new Error("派发头形状变了："+HEAD_LAW);
if(HEAD[2].md!=="c") throw new Error("$AE6A 不是累加器式 asl，位 7 的去向要重查");
if(HEAD[0].imm!==0) throw new Error("$AE66 不是 ldy #$00");
/* 128 项索引图：Y＝(行首字节<<1)，所以行首字节的位 7 被 asl 丢掉 ⇒ 索引＝行&$7F。
 * 表只有 18 项／36 B，索引 ≥18 的向量来自表后的**代码字节**（本通道把它们算作表外）。*/
const VEC128=[]; for(let i=0;i<128;i++) VEC128.push(PRG[TBL+2*i]|(PRG[TBL+2*i+1]<<8));
const VEC_HITS={}; VEC128.forEach((t,i)=>{ if(t===K0||t===0xafc2||t===0xb019||t===0xb10f)
  (VEC_HITS[t]=VEC_HITS[t]||[]).push(i); });
const VEC_OFFTABLE=VEC128.slice(TBL_N);
const VEC_OFF_LOW=VEC_OFFTABLE.filter((v)=>v<0x8000).length;
const VEC_OFF_INFAM=VEC_OFFTABLE.filter((v)=>v>=0xae9d&&v<0xb139).length;
/* 偏移表：四条 ROM 表，宣称各 18 B。 adjacency 检查是「18」这个长度的唯一证人——
 * 不查就只能从 Y 的取值范围反推，那是循环论证。*/
const OFF_TBL={k7lo:0xaff5,k7hi:0xb007,k8lo:0xb04e,k8hi:0xb060};
const OFF_BYTES={}; for(const [n,a] of Object.entries(OFF_TBL))
  OFF_BYTES[n]=[...PRG.slice(a,a+18)];
const OFF_ADJ=[[OFF_TBL.k7lo,OFF_TBL.k7hi],[OFF_TBL.k8lo,OFF_TBL.k8hi]]
  .filter(([lo,hi])=>hi-lo!==18).length;
/* 三员契约：jsr 站／返回站＝jsr+3／adv 站与 adv 来源 */
const MEMBERS=[
  {k:7,entry:0xafc2,jsr:0xafe7,idxSrc:0x11,off:"k7",sub:"pair",advLit:0x09,advKind:"lit"},
  {k:8,entry:0xb019,jsr:0xb040,idxSrc:0x11,off:"k8",sub:"rel",advLit:0x05,advKind:"lit"},
  {k:17,entry:0xb10f,jsr:0xb129,idxSrc:0x12,off:null,sub:"pair",advLit:null,advKind:"stream1"}];
for(const m of MEMBERS){ const d=decode(m.jsr);
  if(d.mn!=="jsr"||d.addr!==0xae66)
    throw new Error("表项 "+m.k+" 的 $"+hex4(m.jsr)+" 不是 jsr $AE66，实为 "+d.mn+" $"+hex4(d.addr));
  m.ret=m.jsr+3;
  const w=WALK[m.k];
  if(w.jsrs.length!==1) throw new Error("表项 "+m.k+" 体内 jsr 数应为 1，实为 "+w.jsrs.length);
  if(w.rts.length) throw new Error("表项 "+m.k+" 体内出现 rts——它会自己终止记录流，口径要重定");
  m.pcs=w.pcs; m.branch=w.branch; }
/* adv 来源直读 ROM（不经模型也不经机器）：字面量腿查 `lda #imm`，流读腿查 `ldy #1 / lda ($29),Y` */
{ const d7=decode(0xaff0),d8=decode(0xb049);
  if(d7.mn!=="lda"||d7.imm!==0x09) throw new Error("$AFF0 不是 lda #$09");
  if(d8.mn!=="lda"||d8.imm!==0x05) throw new Error("$B049 不是 lda #$05");
  const a=decode(0xb132),b=decode(0xb134);
  if(a.mn!=="ldy"||a.imm!==1||b.mn!=="lda"||b.md!=="J")
    throw new Error("$B132/$B134 不是 ldy #$01 / lda ($29),Y——k17 的 adv 来源要重查"); }
/* ── 现场：种植＋派生律 ───────────────────────────────────────────────────────
 * 种植写序（后写覆盖先写，写进 head.plantOrder）：
 *   ① 窗填充（样式或 mulberry32(seed) 垃圾）② 标量格 $11 $12 $0F $29 $2A $2B $2C
 *   ③ $bf 偏移索引格 ④ 内联流字节（主流址＋Y2 处，一或两格）⑤ 子流块（子指针处 4 格）
 *   ⑥ 栈顶两字节
 * ③/④/⑤ 排在标量格**之后** ⇒ `$bf,X` 回绕到 $29/$2A、内联格与指针同格这类**自指别名**
 * 能进网格，而不是被口径预先排除。*/
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
const winPat=(i)=>(2*(i&0x3f))&0xff;
const FLAG={pat:1,cells:2,inline:4,sub:8,stk:16};
const CTX=(o)=>Object.assign({k:7,a:0,st:STATUS0,x:0,y:0,sp:SP0,x11:0x01,x12:0x02,f0f:0x00,
  p29:0x00,p2a:0x04,p2b:0,p2c:0,seed:SEED0,flag:FLAG.pat,bf:0x03,il:0,ih:0,
  sr:0,sb:[0,0,0,0],stk:null,pg:null},o);
const rdKind=(a)=>a<RAM_N?"ram":(a>=0x8000?"rom":"io");
const romAt=(ctx,a)=>PRG[pgOf(ctx.pg||PG0,a)];
const readAbs=(ctx,ram,a)=>{ const kd=rdKind(a);
  if(kd==="ram")return ram[a]; if(kd==="rom")return romAt(ctx,a); return 0xcd; };
/* ★ 派生律＝三员各自的算法。它同时给种植器定位「该往哪几格种」，所以**不能**让它成为
 * 唯一口径：N8 拿机器在 $AE66/$AE6A 处**实际读到**的 $29:$2A 与行首字节对拍这条律，
 * live 侧再拿现场对一次。P5c13 的 CV_SLOTS 事故正是「两侧读同一份错现场」那条。*/
/* 派生律不是对任意现场都成立的，它有一句话的定义域：**律读到的每一格，此刻装的正是律
 * 假设的那个值**。种植本身是**有次序的覆写**（窗填充→标量格→$bf,X 索引格→内联格→子流块→
 * 栈），后写会盖掉先前为律准备好的格子，实测两例：
 *   ① k8／X=$6A：`ldy $bf,X` 回绕到 $29 并把它盖成 $03 ⇒ `lda ($29),Y` 的基址成了 $0403，
 *      子指针落到 $040F，而闭式律给 $0480；
 *   ② k17／il=$C0：子流块种在 $00C0..$00C3，正好盖掉索引格 $C1 ⇒ 机器读到的 cellV 是 0
 *      不是 3，偏移与内联址整条换轨。
 * 域外点整点转观察，且逐点记下是哪一句前置条件破的（G13）。**不**把律改成读种植后的现场
 * 去追机器：那等于让 N8 两侧读同一份现场，独立对拍就没了（P5c13 的 CV_SLOTS 教训）。*/
function derive(ctx){ const m=MEMBERS.find((x)=>x.k===ctx.k);
  const X=ctx[idxOf(m)];
  const cellAddr=(0xbf+X)&0xff;
  const cellV=(ctx.flag&FLAG.cells)?(ctx.bf&0xff):winPat(cellAddr);
  let y2;
  if(m.off===null) y2=((cellV<<1)&0xff)+2&0xff;
  else { const base=(ctx.x12<2)?OFF_TBL[m.off+"lo"]:OFF_TBL[m.off+"hi"];
    y2=PRG[base+cellV]; }
  const P=ctx.p29|(ctx.p2a<<8), iAddr=(P+y2)&0xffff, kd=rdKind(iAddr);
  let s=null,il=null,ih=null,ib=null;
  if(kd==="io") y2=y2; else if(m.sub==="pair"){ il=ctx.il&0xff; ih=ctx.ih&0xff; s=il|(ih<<8); }
  else { ib=ctx.il&0xff; s=(P+ib)&0xffff; }
  return {m,X,cellAddr,cellV,y2,P,iAddr,iKind:kd,il,ih,ib,s,
    sKind:s===null?"io":rdKind(s)}; }
const idxOf=(m)=>m.idxSrc===0x11?"x11":"x12";
/* 派生律的前置条件（种植完成后的现场上逐句检查）。名字进 head.law_domain 与闸门文本。*/
const CLAUSE_NAMES={zp11:"偏移索引的 X 源格 $11",zp12:"选腿格／k17 的索引源 $12",
  zp29:"流指针低字节 $29",zp2a:"流指针高字节 $2A",cell:"偏移索引格 $bf,X",
  il:"内联流字节低格",ih:"内联流字节高格（pair 式）",sub:"子流块四格（行首字节在内）"};
function lawClauses(ctx,ram,d){ const bad=new Set();
  const chk=(cond,name)=>{ if(!cond) bad.add(name); };
  chk(ram[0x11]===(ctx.x11&0xff),"zp11");
  chk(ram[0x12]===(ctx.x12&0xff),"zp12");
  chk(ram[0x29]===(ctx.p29&0xff),"zp29");
  chk(ram[0x2a]===(ctx.p2a&0xff),"zp2a");
  chk(ram[d.cellAddr]===d.cellV,"cell");
  if(ctx.flag&FLAG.inline&&d.iKind==="ram"){ chk(ram[d.iAddr]===(ctx.il&0xff),"il");
    if(d.m.sub==="pair"&&d.iAddr+1<RAM_N) chk(ram[d.iAddr+1]===(ctx.ih&0xff),"ih"); }
  if(ctx.flag&FLAG.sub&&d.sKind==="ram")
    ctx.sb.forEach((v,i)=>{ if(d.s+i<RAM_N) chk(ram[d.s+i]===(v&0xff),"sub"); });
  return [...bad]; }
function plan(ctx){ const d=derive(ctx), out=[];
  for(const [n,v] of [["11",ctx.x11],["12",ctx.x12],["0f",ctx.f0f],["29",ctx.p29],
    ["2a",ctx.p2a],["2b",ctx.p2b],["2c",ctx.p2c]])
    out.push([parseInt(n,16),v&0xff,"zp$"+n]);
  if(ctx.flag&FLAG.cells) out.push([d.cellAddr,ctx.bf&0xff,"bf$"+hex(d.cellAddr)]);
  if(ctx.flag&FLAG.inline&&d.iKind==="ram"){
    out.push([d.iAddr,d.m.sub==="pair"?(ctx.il&0xff):(ctx.il&0xff),"il"]);
    if(d.m.sub==="pair"&&d.iAddr+1<RAM_N) out.push([d.iAddr+1,ctx.ih&0xff,"ih"]); }
  if(ctx.flag&FLAG.sub&&d.sKind==="ram")
    ctx.sb.forEach((v,i)=>{ if(d.s+i<RAM_N) out.push([d.s+i,v&0xff,"sub"+i]); });
  if(ctx.flag&FLAG.stk){ const sp=ctx.sp&0xff;
    if(!ctx.stk) throw new Error("stk 位置位但没给栈字节");
    out.push([0x0100+((sp+1)&0xff),ctx.stk[0]&0xff,"stkLo"],
      [0x0100+((sp+2)&0xff),ctx.stk[1]&0xff,"stkHi"]); }
  return out; }
function plant(ram,ctx){ const rnd=mulberry32(ctx.seed);
  for(let i=0;i<RAM_N;i++) ram[i]=(ctx.flag&FLAG.pat)?winPat(i):((rnd()*256)|0);
  for(const [a,v] of plan(ctx)){ if(a>=RAM_N) throw new Error("种植址超出 RAM 窗 $"+hex4(a));
    ram[a]=v&0xff; } }
/* ── 参照机 ─────────────────────────────────────────────────────────────────── */
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=4; m.mmc3.prg[1]=5;
  m.mmc3.reloadPrg(); return m; }
const MACH=newMachine();
/* 中断检测：跑一条长链时 PPU 会把 NMI/IRQ 挂到 cpu.pendingNmi/pendingIrq 上，服务程序的
 * 路径与 RAM 写入都不是本通道口径（P5c13「站内落中断的站整站不判」同族）。钩在
 * interruptSequence 上，落中断的点整点转观察、只统计。*/
let RUN_INT=false;
/* 净压栈深度：参照机每**指令**采一次 sp、模型每**字节**采一次，入口 sp 小的时候要跨 $00
 * 回绕，两种数值最小值都不是「最深点」。改成两边各自数净压栈深度（push+1/pull-1），
 * minSp＝入口-最大深度，回绕下仍然成立。*/
let RUN_TRACK=false,RUN_DEPTH=0,RUN_MAXDEPTH=0;
{ const proto=Object.getPrototypeOf(MACH.cpu);
  const op=proto.push,ol=proto.pull,orig=proto.interruptSequence;
  proto.push=function(v){ const r=op.call(this,v);
    if(RUN_TRACK){ RUN_DEPTH++; if(RUN_DEPTH>RUN_MAXDEPTH) RUN_MAXDEPTH=RUN_DEPTH; } return r; };
  proto.pull=function(){ const r=ol.call(this); if(RUN_TRACK) RUN_DEPTH--; return r; };
  proto.interruptSequence=function(vector,isBrk){ RUN_INT=true; return orig.call(this,vector,isBrk); }; }
const setPrg=(pg)=>{ const mm=MACH.mmc3; let ch=false;
  for(let i=0;i<pg.length&&i<mm.prg.length;i++) if(mm.prg[i]!==pg[i]){mm.prg[i]=pg[i];ch=true;}
  if(ch) mm.reloadPrg(); return ch; };
const STOREOP={0x85:"z",0x95:"X",0x86:"z",0x94:"X",0x84:"z",0x96:"Y",0x8d:"a",0x9d:"A",0x99:"B"};
function storeOf(pc,cpu){ const op=PRG[pc],d=decode(pc),m2=STOREOP[op];
  if(!m2) return null;
  let ea;
  if(m2==="z")ea=d.zp; else if(m2==="X")ea=(d.zp+cpu.x)&0xff; else if(m2==="Y")ea=(d.zp+cpu.y)&0xff;
  else if(m2==="a")ea=d.addr; else if(m2==="A")ea=(d.addr+cpu.x)&0xffff;
  else ea=(d.addr+cpu.y)&0xffff;
  return {ea,dv:cpu.a&0xff,mn:d.mn}; }
function faceOf0(base,mem){ const out=[];
  for(let i=0;i<RAM_N;i++) if(i<0x100||i>=0x200) if(mem[i]!==base[i]) out.push(i);
  return out; }
/* 跑一个点：穿过本员那条 jsr，直到自己的续流出口／离开允许段／预算用尽。 */
function execMachine(ctx){
  const m=MEMBERS.find((x)=>x.k===ctx.k);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram,ctx);
  const pg=ctx.pg||PG0, pgSave=pg.map((_,i)=>MACH.mmc3.prg[i]); setPrg(pg);
  const mem=MACH.bus.mem,cpu=MACH.cpu;
  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;   /* 不把上一点的挂起带进来 */
  RUN_TRACK=true; RUN_DEPTH=0; RUN_MAXDEPTH=0;
  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));
  /* 入口现场从**种植后的 RAM** 读，不从 ctx 抄：别名格盖上 $29/$2A 时，ctx.p29 不是机器
   * 真正拿去 pha/还原的那个值，N9 会因此假报警。*/
  const en29=mem[0x29],en2a=mem[0x2a];
  cpu.a=ctx.a&0xff; cpu.x=ctx.x&0xff; cpu.y=ctx.y&0xff; cpu.sp=ctx.sp&0xff;
  cpu.status=ctx.st&0xff; cpu.crashed=false;
  const b=MACH.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0; cpu.pc=m.entry;
  let steps=0,cls="budget",adv=null,xtgt=null,hops=0;   /* 最深点见 RUN_MAXDEPTH，不逐指令采 sp */
  let sObs=null,rowObs=null,retSp=null,retP=null,returned=false;
  const pcs=[],stores=[];
  for(;;){ const pc=cpu.pc&0xffff;
    if(!IN_RANGE(pc)){ cls="left"; xtgt=pc; break; }
    if(pc===0xb139){ if(returned){ cls="ret"; adv=cpu.a; xtgt=pc; break; }
      if(++steps>STEP_BUDGET){ cls="budget"; xtgt=pc; break; }
      hops++; pcs.push(pc); cpu.step();
      continue; }
    if(++steps>STEP_BUDGET){ cls="budget"; xtgt=pc; break; }
    if(cpu.crashed){ cls="crash"; xtgt=pc; break; }
    /* 两处**机器侧独立读数**：进派发头那一刻的 $29:$2A（＝切过去的子流指针），
     * 以及 `asl` 之前那一刻的 A（＝子流行首字节）。N8 用它们对拍派生律。*/
    if(pc===0xae66&&sObs===null) sObs=mem[0x29]|(mem[0x2a]<<8);
    if(pc===0xae6a&&rowObs===null) rowObs=cpu.a;
    if(pc===K0){ const lo=mem[0x100+((cpu.sp+1)&0xff)],hi=mem[0x100+((cpu.sp+2)&0xff)];
      if(!returned&&(lo|(hi<<8))+1===m.ret) returned=true; }
    if(pc===m.ret&&returned&&retSp===null){ retSp=cpu.sp; retP=mem[0x29]|(mem[0x2a]<<8); }
    pcs.push(pc);
    const so=storeOf(pc,cpu);
    cpu.step();
    if(so) stores.push(so); }
  setPrg(pgSave); RUN_TRACK=false;
  const wface=faceOf0(snap,mem.subarray(RAM_LO,RAM_LO+RAM_N));
  return {cls,steps,adv:adv===null?(cpu.a&0xff):adv,xtgt,hops,returned,
    minSp:(ctx.sp-RUN_MAXDEPTH)&0xff,maxDepth:RUN_MAXDEPTH,
    sObs,rowObs,s:sObs===null?0xffff:sObs,row:rowObs===null?0xff:rowObs,
    retSp,retP,pcs,stores,wface,
    status:cpu.status,sp:cpu.sp,a:cpu.a,x:cpu.x,y:cpu.y,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:en29,pEntry2a:en2a,spEntry:ctx.sp&0xff,intr:RUN_INT}; }

/* ── 模型：受限指令级转写（与参照机、与 Rust 侧各自独立）───────────────────────
 * 不是复用参照机，也不是「按观测填字段」：这十九个操作码的语义、标志位重算、栈的
 * 进出、`asl` 丢掉位 7 之后如何变成向量索引，全部在这里**自己实现一遍**。
 * 可判定的前提是「子流行首字节满足 (row&$7F)==0」——不满足就整点不预测（class chain
 * 那类只登记），因为子链里会跑进别人的体内，预测它等于把第十一条通道再加一遍。*/
/* 报错现场标签：把「哪一点＋派生律给出的子流指针／行首字节」一并写进文本，
 * 否则「跑出允许段 $9d00」这种话既不能复现也不能定位。*/
const ctxTag=(ctx,d,ram0)=>" inp="+inpOf(ctx)+" 子指针$"+hex4(d.s)+"(kind="+d.sKind+")"
  +" 行首=$"+hex(d.s===null?0xff:readAbs(ctx,ram0,d.s))
  +" y2=$"+hex(d.y2)+" 内联址$"+hex4(d.iAddr)+"(kind="+d.iKind+")";
function execModel(ctx,ram0){
  const d=derive(ctx);
  if(d.iKind==="io"||d.sKind==="io") return null;
  const row=readAbs(ctx,ram0,d.s);
  if((row&0x7f)!==0) return null;                 /* 子链不会立刻回来：整点不预测 */
  const ram=Uint8Array.from(ram0);
  const m=MEMBERS.find((x)=>x.k===ctx.k);
  /* 参照机的 status 布局：bit7 N／bit6 V／bit5 恒 1／bit4 b 影子／bit3 D／bit2 I／
   * **bit1 是 Z**／bit0 C（core/cpu/mos6502.js:65）。b 是复位后永不写的影子位，
   * 只能从入口透传；bit5 由 get status 硬置，入口值**不**透传。*/
  const st={n:(ctx.st>>7)&1,v:(ctx.st>>6)&1,c:ctx.st&1,z:0,
    b:(ctx.st>>4)&1,d:(ctx.st>>3)&1,i:(ctx.st>>2)&1};
  let a=ctx.a&0xff,x=ctx.x&0xff,y=ctx.y&0xff,sp=ctx.sp&0xff,pc=m.entry,steps=0;
  let retSp=null,retP=null,depth=0,maxDepth=0;
  const stores=[],tpath=[];
  const sz=(v)=>{v&=0xff;st.n=v>>7;st.z=v?0:1;return v;};
  /* 本通道只对「整条路径都留在 RAM 窗∪卡带视口内」的点立数值判据：碰到 $0800-$7FFF
   * （参照机那侧是 expansion RAM／open bus，不是本通道口径）就抛 IOFENCE，整点转观察。*/
  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=RAM_N) throw new Error("IOFENCE 模型读到 io 区 $"+hex4(at));
    return ram[at]; };
  const wr=(at,v)=>{ if(at>=RAM_N) throw new Error("IOFENCE 模型写进 io 区 $"+hex4(at));
    if(at<0x100||at>=0x200) stores.push({ea:at,dv:v&0xff});
    ram[at]=v&0xff; };
  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff;
    depth++; if(depth>maxDepth) maxDepth=depth; };
  const pull=()=>{ sp=(sp+1)&0xff; depth--; return ram[0x100|sp]; };
  const br=(o)=>(pc+((o.rel<<24)>>24))&0xffff;
  for(;;){
    if(pc===0xb139) break;                        /* 本员自己的续流入口：adv 取此刻 A */
    if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc)+ctxTag(ctx,d,ram0)+" 轨迹 "
      +tpath.slice(-26).join(" "));
    if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc)+ctxTag(ctx,d,ram0)+" 轨迹 "
      +tpath.slice(-26).join(" "));
    const o=decode(pc); tpath.push(hex4(pc)); pc=(pc+o.len)&0xffff; steps++;
    switch(o.op){
      case 0xa6: x=sz(ram[o.zp]); break;                       /* ldx zp    */
      case 0xa4: y=sz(ram[o.zp]); break;                       /* ldy zp    */
      case 0xa5: a=sz(ram[o.zp]); break;                       /* lda zp    */
      case 0xb5: a=sz(ram[(o.zp+x)&0xff]); break;              /* lda zp,X  */
      case 0xb4: y=sz(ram[(o.zp+x)&0xff]); break;              /* ldy zp,X  */
      case 0xa9: a=sz(o.imm); break;                           /* lda #     */
      case 0xa0: y=sz(o.imm); break;                           /* ldy #     */
      case 0xa8: y=sz(a); break;                               /* tay       */
      case 0xaa: x=sz(a); break;                               /* tax       */
      case 0x18: st.c=0; break;                                /* clc       */
      case 0x38: st.c=1; break;                                /* sec       */
      case 0xc8: y=(y+1)&0xff; st.n=y>>7; st.z=y?0:1; break;   /* iny（不碰 C）*/
      case 0x0a:{ const c=a>>7; a=(a<<1)&0xff; st.c=c; sz(a); break; }   /* asl A */
      case 0xc9:{ const m2=o.imm; st.c=a>=m2?1:0; sz((a-m2)&0xff); break; }
        /* cmp # 不碰 V——参照机 core/cpu/mos6502.js:122 与真 6502 一致。
         * 模型第一版顺手算了 V，STAT 层因此只出 8 个码、46 点出现假失配。*/
      case 0x65: case 0x69:{ const m2=o.md==="z"?ram[o.zp]:o.imm,r=a+m2+st.c;
        st.v=((~(a^m2)&(a^r))>>7)&1; st.c=r>0xff?1:0; a=sz(r); break; }   /* adc     */
      case 0x48: push(a); break;                               /* pha       */
      case 0x68: a=sz(pull()); break;                          /* pla       */
      case 0x85: wr(o.zp,a); break;                            /* sta zp    */
      case 0x95: wr((o.zp+x)&0xff,a); break;                   /* sta zp,X  */
      case 0x84: wr(o.zp,y); break;                            /* sty zp    */
      case 0xb1:{ const base=ram[o.zp]|(ram[(o.zp+1)&0xff]<<8); a=sz(rdAbs((base+y)&0xffff)); break; }
      case 0xb9: a=sz(rdAbs((o.addr+y)&0xffff)); break;        /* lda abs,Y */
      case 0xbd: a=sz(rdAbs((o.addr+x)&0xffff)); break;        /* lda abs,X */
      case 0x9d: wr((o.addr+x)&0xffff,a); break;               /* sta abs,X */
      case 0x99: wr((o.addr+y)&0xffff,a); break;               /* sta abs,Y */
      case 0x90: if(!st.c) pc=br(o); break;                    /* bcc       */
      case 0xb0: if(st.c) pc=br(o); break;                     /* bcs       */
      case 0x4c: pc=o.addr; break;                             /* jmp abs   */
      case 0x6c:{ const ptr=o.addr;                       /* jmpi abs（模式 a，不是零页！）*/
        const lo=ram[ptr&0x7fff];
        const hi=ram[((ptr&0xff00)|((ptr+1)&0xff))&0x7fff];   /* $xxFF 时高字节留在本页面 */
        pc=lo|(hi<<8); break; }
      case 0x20:{ const ret=(pc-1)&0xffff;                      /* 此刻 pc 已跳过整条 jsr */
        push(ret>>8); push(ret&0xff); pc=o.addr; break; }       /* jsr abs   */
      case 0x60:{ const lo=pull(),hi=pull(); pc=((lo|(hi<<8))+1)&0xffff; break; }  /* rts */
      default: throw new Error("模型未转写的操作码 $"+hex(o.op)+"（"+o.mn+"）pc=$"+hex4(pc)); }
    if(pc===m.ret&&retSp===null){ retSp=sp; retP=ram[0x29]|(ram[0x2a]<<8); } }
  const wface=[]; for(let i=0;i<RAM_N;i++) if(i<0x100||i>=0x200) if(ram[i]!==ram0[i]) wface.push(i);
  const status=0x20|(st.n<<7)|(st.v<<6)|(st.b?0x10:0)|(st.d?8:0)|(st.i?4:0)|(st.z?2:0)|st.c;
  return {cls:"ret",steps,status,sp,adv:a&0xff,xtgt:0xb139,hops:0,
    p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],
    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,tpath,minSp:(ctx.sp-maxDepth)&0xff,maxDepth,
    pEntry29:ram0[0x29],pEntry2a:ram0[0x2a],spEntry:ctx.sp&0xff}; }
/* ── 编码 ───────────────────────────────────────────────────────────────────── */
const INP_FIELDS=[["k",2],["a",2],["st",2],["x",2],["y",2],["sp",2],["x11",2],["x12",2],["f0f",2],
  ["p29",2],["p2a",2],["p2b",2],["p2c",2],["seed",8],["flag",2],["bf",2],["il",2],["ih",2],
  ["sb0",2],["sb1",2],["sb2",2],["sb3",2],["stk0",2],["stk1",2],["pg0",2],["pg1",2],["pg2",2],["pg3",2]];
const INP_W=INP_FIELDS.reduce((n,f)=>n+f[1],0);
function inpOf(c){ return [hex(c.k),hex(c.a),hex(c.st),hex(c.x),hex(c.y),hex(c.sp),hex(c.x11),
  hex(c.x12),hex(c.f0f),hex(c.p29),hex(c.p2a),hex(c.p2b),hex(c.p2c),hex(c.seed,8),hex(c.flag),
  hex(c.bf),hex(c.il),hex(c.ih),hex(c.sb[0]),hex(c.sb[1]),hex(c.sb[2]),hex(c.sb[3]),
  hex(c.stk?c.stk[0]:0),hex(c.stk?c.stk[1]:0),...(c.pg||PG0).slice(0,4).map((v)=>hex(v))].join(""); }
if(INP_W!==inpOf(CTX()).length)
  throw new Error("inp 宽度自检失败："+inpOf(CTX()).length+"≠"+INP_W+"（注意比 .length，不是比字符串）");
const CLS_CODE={ret:0,chain:1,left:2,budget:3,crash:4};
const CODE_FIELDS=[["cls",0,2],["steps",2,3],["status",5,2],["sp",7,2],["adv",9,2],["xtgt",11,4],
  ["p29",15,2],["p2a",17,2],["p2b",19,2],["p2c",21,2],["hops",23,3],["minSp",26,2],
  ["s",28,4],["row",32,2],["retSp",34,2],["retP",36,4],
  ["ea1",40,4],["dv1",44,2],["ea2",46,4],["dv2",50,2],["ea3",52,4],["dv3",56,2],
  ["ea4",58,4],["dv4",62,2],["face",64,17]];
const CODE_W=81;
{ let off=0;
  for(const [n,o,w] of CODE_FIELDS){ if(o!==off)
      throw new Error("CODE_FIELDS 错位："+n+" 声明偏移 "+o+"，应为 "+off); off=o+w; }
  if(off!==CODE_W) throw new Error("CODE_FIELDS 总宽 "+off+"≠CODE_W "+CODE_W); }
const FACE_SLOTS=4, MERGED_MAX=4;
let storeMerge=0, storeTrunc=0;
function mergeStores(stores,count){ const m2=new Map();
  for(const s of stores) m2.set(s.ea,{ea:s.ea,dv:s.dv});
  const out=[...m2.values()];
  if(out.length>MERGED_MAX){ if(count) storeTrunc++; return {list:[],trunc:true}; }
  if(count&&out.length!==stores.length) storeMerge++;
  return {list:out,trunc:false}; }
/* 写面摘要的**两套字母**（head.enc 里同步声明）：
 *   预测点＝"|"+四个 4 位址。ret 类体内只可能写 $29/$2A/$2B/$2C 四格 ⇒ 超出＝真信号，照抛。
 *   观察点＝"|OBS"+点数 4 位+址异或 4 位+"00000"（子链在别人体内跑，写面可以任意大；
 *            完整写面不在码里，在点行的 wf 字段）。
 * 两套字母互斥（"OBS" 不是十六进制）⇒ 码串本身就能分辨这一点是被预测的还是只登记的。*/
const obsFaceDigest=(w)=>{ let ax=0;
  for(const a of w) ax^=a;
  return "|OBS"+hex(w.length,4)+hex(ax,4)+"00000"; };
function codeOf(o,count,predicted){
  if(predicted&&o.wface.length>FACE_SLOTS)
    throw new Error("预测点写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(","));
  const mg=mergeStores(o.stores||[],count), st=mg.list;
  const stx=[0,1,2,3].map((i)=>i<st.length?hex(st[i].ea,4)+hex(st[i].dv):"ffffff").join("");
  const face=predicted
    ?"|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("")
    :obsFaceDigest(o.wface);
  if(o.steps>0xfff) throw new Error("steps 超出 3 位："+o.steps);
  if(o.hops>0xfff) throw new Error("hops 超出 3 位："+o.hops);
  return hex(CLS_CODE[o.cls])+o.steps.toString(16).padStart(3,"0")+hex(o.status)+hex(o.sp)
    +hex(o.adv&0xff)+hex(o.xtgt,4)+hex(o.p29)+hex(o.p2a)+hex(o.p2b)+hex(o.p2c)
    +o.hops.toString(16).padStart(3,"0")+hex(o.minSp)+hex(o.s,4)+hex(o.row)
    +hex(o.retSp===null?0xff:o.retSp)+hex(o.retP===null?0xffff:o.retP,4)
    +stx+face; }
/* ── 逐点容器＋判据 ─────────────────────────────────────────────────────────── */
const fails=[],LAWBAD={n8:0,n9:0,n10:0,n11:0,n12:0,n13:0,n14:0};
let points=0,obsOnly=0,storeFaceBad=0,ioFence=0,ioFenceLast="";
let domainPts=0,domainRetPts=0,whyBad=0;
/* 多跳返回的账：子链走了 hops 次推进尾才弹回来时，返回站处的 $29:$2A 是被子链推进过的指针。
 * 这里只登记 hops 分布与 (retP-sObs) 的差值分布，不做判据——推进量属于子链那一批表项。*/
const MULTIHOP={},MULTIHOP_DELTA={};
/* 多跳 ret 点的路径必然经过**别的表项体内**。这些节点不算「越出本员已证节点表」（那是
 * 一跳点的判据），但另立一条正向律：越表节点必须全部落在家族节点并集（18 个表项走查
 * ∪ 头/尾/stub/k0 共用段）之内——多跳是走在家族内部，不是跑到随机 ROM。*/
let SUBPATH=0,SUBPATH_BAD=0; const SUBPATH_NODES=new Set();
const DOMAIN_CLAUSE={},OBS_WHY={};
const OBS_ALLOWED={domain:1,io:1,row:1,fence:1,int:1};   /* 观察点的五种有归属原因 */
const MCOV={},BREDGE={},PATHBAD={};
for(const m of MEMBERS){ MCOV[m.k]=new Set(); BREDGE[m.k]=new Map(); PATHBAD[m.k]=0; }
/* 派发头段／推进尾段／两个 flag stub／k0 ——这四段不在任何单个表项的 walk 里，但三员的
 * ret 点一定会经过。单独走一遍并入节点表，否则 G10 会把共用段的路径全算成「越表」。*/
const SPAN_NODES=new Set([K0]);
function walkSpan(start,pred){ let pc=start;
  for(let guard=0;guard<64;guard++){ const o=decode(pc); SPAN_NODES.add(pc);
    if(pred(o)) return; pc=(pc+o.len)&0xffff; }
  throw new Error("walkSpan 没收口：$"+hex4(start)); }
walkSpan(0xae66,(o)=>o.mn==="jmpi");
walkSpan(0xb139,(o)=>o.mn==="jmp"&&o.addr===0xae66);
walkSpan(0xb147,(o)=>o.mn==="rts");
walkSpan(0xb149,(o)=>o.mn==="rts");
const NODEIDX={}; for(const m of MEMBERS)
  NODEIDX[m.k]=new Map(m.pcs.concat([...SPAN_NODES]).map((p,i)=>[p,i]));
const FAMILY_NODES=new Set(SPAN_NODES);
for(let k=0;k<TBL_N;k++) for(const pc of WALK[k].pcs) FAMILY_NODES.add(pc);
/* 栈律的**唯一**算式（写成一处的理由是「两处各写一遍就会有一处写错」）。
 * 三员体内都是 pha 三条、jsr 前 pla 回一条 ⇒ 进 jsr 时净压两字节：
 *   返回站 sp＝入口-2 ；minSp＝入口-4（jsr 再压两字节，此刻最深）；出口 sp＝入口。
 * 工具第一版把两者都写成 入口-4 ⇒ 6,589 个 ret 点全红；机器读数（入口 $FD、返回站 $FB、
 * 最深 $F9）才是这条的证人。*/
const retSpWant=(spEntry)=>(spEntry-2)&0xff;
const minSpWant=(spEntry)=>(spEntry-4)&0xff;
/* adv 的期望值，两条腿共用：字面量腿直接取 ROM 立即数；k17 取**还原主流之后**的
 * 主流第 1 字节（(p29)|(p2a<<8) ＋ 1，越窗时读 ROM 视口）。*/
/* k17 的 adv＝还原主流之后主流的第 1 字节：入口指针要从种植现场读（别名盖上 $29 时
 * ctx.p29 不是还原回去的那个址）。*/
const advWant=(ctx,ram,m)=>m.advKind==="lit"?m.advLit
  :readAbs(ctx,ram,((ram[0x29]|(ram[0x2a]<<8))+1)&0xffff);
function diffChars(a,b){ const out=[];
  for(let i=0;i<Math.max(a.length,b.length);i++) if(a[i]!==b[i]) out.push(i); return out; }
function one(ctx,opt){
  if(ctx.st&0x08) throw new Error("入口 D=1 不判定（十进制模式未定义，见证据 §不判定）");
  const m=MEMBERS.find((x)=>x.k===ctx.k);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram,ctx);
  const mm=execMachine(ctx);
  const d=derive(ctx); const rowM=readAbs(ctx,ram,d.s);
  /* io 沾边的点（内联格／子指针／k17 的 adv 源有一格落在 $0800-$7FFF）只登记不判数值：
   * readAbs() 对那一段给的是 0xcd 占位，拿占位去比机器的 open-bus 读数只会造出假失配。*/
  const ioFree=d.iKind!=="io"&&d.sKind!=="io"
    &&rdKind(((ram[0x29]|(ram[0x2a]<<8))+1)&0xffff)!=="io";
  /* 定义域＝io-free ∧ 前置条件全过。域外点不预测也不判律：模型「要不要预测」这一步本身要
   * 看子流行首字节，而域外点上律给出的子流址并不是机器用的那个址——若改用机器在 $AE6A 的
   * 读数来决定预不预测，就是两侧读同一份现场。⇒ 整点转观察，只统计不打分。*/
  const clauses=lawClauses(ctx,ram,d), lawDomain=ioFree&&clauses.length===0;
  const intFree=!mm.intr, judgeable=lawDomain&&intFree;
  if(clauses.length){ domainPts++; if(mm.cls==="ret") domainRetPts++;
    for(const c of clauses) DOMAIN_CLAUSE[c]=(DOMAIN_CLAUSE[c]||0)+1; }
  /* N8：派生律 vs 机器在派发头处的两路实际读数（定义域内每个点都判，四类出口都判）*/
  if(lawDomain&&mm.sObs!==null&&(mm.sObs!==d.s||mm.rowObs!==rowM)) LAWBAD.n8++;
  let md=null,cm="",cd="",bad=[],why="predict";
  if(clauses.length) why="domain";
  else if(!intFree) why="int";
  else if(!ioFree) why="io";
  else try{ md=execModel(ctx,ram); if(!md) why="row"; }
  catch(e){ if(/不预测/.test(e.message)){ md=null; why="row"; }
    else if(/^IOFENCE/.test(e.message)){ md=null; why="fence"; ioFence++; ioFenceLast=e.message; }
    else throw e; }
  if(!md){ OBS_WHY[why]=(OBS_WHY[why]||0)+1; if(!OBS_ALLOWED[why]) whyBad++; }
  if(md){ cm=codeOf(mm,false,true); cd=codeOf(md,false,true); bad=diffChars(cm,cd);
    if(cd.length!==CODE_W) throw new Error("码宽不符 k="+m.k+"："+cd.length+"≠"+CODE_W);
    if(mm.cls!=="ret") LAWBAD.n13++;                     /* 预测会回来，机器却没回来 */
    /* 结构律只在「机器确实回到了自己的返回站」的点上成立：left/budget/crash 那三类现场
     * 根本没走到还原，拿它们判 N9..N12 是判据自己造反例。*/
    if(mm.cls==="ret"){
      if(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a) LAWBAD.n9++;
      if(mm.retSp!==retSpWant(mm.spEntry)||mm.minSp!==minSpWant(mm.spEntry)
        ||mm.sp!==mm.spEntry) LAWBAD.n10++;
      /* 一跳返回（hops==0）才谈得上「返回站处 $29:$2A 仍是子流指针」：多跳回来时它是
       * 被子链的推进尾推过的指针（见 MULTIHOP 登记）。*/
      if(mm.hops!==0) LAWBAD.n11++;
      else if(mm.retP!==mm.sObs||mm.xtgt!==0xb139) LAWBAD.n11++;
      if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }
    if(cd!==cm) LAWBAD.n14++;
    if(md.wface.map(hex4).join()!==mm.wface.map(hex4).join()) storeFaceBad++;
    if(cd!==cm){ const first=bad[0]; fails.push({k:m.k,layer:opt&&opt.layer,inp:inpOf(ctx),cm,cd,bad}); }
  } else { obsOnly++; cm=codeOf(mm,false,false);
    /* 模型说的是「行首非零 ⇒ 一跳回不来」：只有**一跳**就回来才是反例。hops>0 的弹回是
     * 子链推进若干次之后走到 k0（实测 SUBROW 27 点全为 hops=1，retP-sObs=+1/+2/+3），
     * 与本律不冲突，也不由本通道预测——改由 G15 登记。*/
    if(judgeable&&mm.cls==="ret"&&mm.hops===0) LAWBAD.n13++;
    if(judgeable&&mm.cls==="ret"
      &&(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a)) LAWBAD.n9++;
    if(judgeable&&mm.cls==="ret"&&(mm.retSp!==retSpWant(mm.spEntry)
      ||mm.minSp!==minSpWant(mm.spEntry)||mm.sp!==mm.spEntry)) LAWBAD.n10++;
    if(judgeable&&mm.cls==="ret"&&mm.hops===0
      &&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(mm.cls==="ret"&&mm.hops>0){ MULTIHOP[mm.hops]=(MULTIHOP[mm.hops]||0)+1;
      const dl=hex4(((mm.retP===null?0:mm.retP)-(mm.sObs===null?0:mm.sObs))&0xffff);
      MULTIHOP_DELTA[dl]=(MULTIHOP_DELTA[dl]||0)+1; }
    if(judgeable&&ioFree&&mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }
  /* N13 的反向：机器判 ret  ⇔  行首字节 (row&$7F)==0 */
  /* 返回条件的**一跳版本**（本模型的预测域）：行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回。
   * 行首非零不意味着不回来——那只是子链要多跳，回来与否取决于整条子流何时走到 k0，
   * 那是子链各员自己的事（SUBROW 层 27 点就是这么被机器纠正的）。*/
  if(judgeable&&mm.cls==="ret"&&mm.hops===0&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(judgeable&&((rowM&0x7f)===0)&&!(mm.cls==="ret"&&mm.hops===0)&&mm.sObs!==null) LAWBAD.n13++;
  /* 节点覆盖对所有出口类都算（机器真跑过就算覆盖）；「路径越出已证节点表」只对 ret 点判：
   * chain 点本来就会走进别的表项体内，那不是在打本员的体。*/
  for(const pc of mm.pcs){ const i=NODEIDX[m.k].get(pc);
    if(i===undefined){
      if(mm.cls==="ret"&&mm.hops===0) PATHBAD[m.k]++;
      else if(mm.cls==="ret"){ SUBPATH++; SUBPATH_NODES.add(hex4(pc));
        if(!FAMILY_NODES.has(pc)) SUBPATH_BAD++; } }
    else MCOV[m.k].add(pc); }
  for(let i=0;i+1<mm.pcs.length;i++){ const o=decode(mm.pcs[i]);
    if(!(o.mn in BRMN)) continue;
    const taken=(mm.pcs[i+1]===((mm.pcs[i]+2+o.rel)&0xffff))?1:0;
    const key=hex5(mm.pcs[i]); const cur=BREDGE[m.k].get(key)||[0,0]; cur[taken]++;
    BREDGE[m.k].set(key,cur); }
  points++;
  return {mm,md,cm,cd,bad,why,clauses}; }
const LAYERS=[],LAYER_POINTS=[];
/* 层的输出码集合**只统计预测点**：观察点走摘要字母，摘要会把两个不同现场折成同一个码，
 * 那种点上的「输出码只有 1 种」是摘要的算术不是律。观察点另按原因归类公开。*/
function layer(id,opt){ LAYERS.push({id,pts:0,obs:0,codes:new Set(),why:{}});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++;
    if(r.md) cur.codes.add(r.cm);
    else { cur.obs++; cur.why[r.why]=(cur.why[r.why]||0)+1; }
    LAYER_POINTS.push(JSON.stringify({t:"p",layer:id,k:ctx.k,inp:inpOf(ctx),
      mcode:r.cm,rcode:r.md?r.cd:null,cls:r.mm.cls,hops:r.mm.hops,steps:r.mm.steps,
      wfn:r.mm.wface.length,wf:r.mm.wface.map(hex4).join(",")}));
    return r; }; }
/* ── 层 ─────────────────────────────────────────────────────────────────────── */
const F_ALL=FLAG.pat|FLAG.cells|FLAG.inline|FLAG.sub;
const BASEOF=(k,o)=>CTX(Object.assign({k,a:0,st:STATUS0,x:0,y:0,sp:SP0,x11:0x01,x12:0x02,
  p29:0x00,p2a:0x04,bf:0x03,il:0x80,ih:0x06,sb:[0x00,0,0,0],flag:F_ALL,stk:null},o||{}));
const STAT64=[]; for(let i=0;i<64;i++)
  STAT64.push(0x20|((i&32)?0x80:0)|((i&16)?0x40:0)|((i&8)?0x10:0)|((i&4)?0x04:0)
    |((i&2)?0x02:0)|(i&1));
const ILV=[0x00,0x40,0x80,0xc0,0xfe,0xff], IHV=[0x00,0x01,0x04,0x07,0x08,0x80,0xa0,0xff];
const ROWV=[0x00,0x80,0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,
  0x0f,0x10,0x11,0x12,0x13,0x20,0x7f,0xff];
const PGV=[[4,5,14,15],[4,5,4,4],[4,5,5,15],[12,5,14,15]];
const ALIAS_TGT=[0x0f,0x11,0x12,0x29,0x2a];
const layerOf=(m,id)=>layer(id+"@"+m.k);
for(const m of MEMBERS){
  const L=(id)=>layerOf(m,id);
  const f=L("ADV");      for(let a=0;a<256;a++) f(BASEOF(m.k,{a}));
  const s=L("STAT");     for(const st of STAT64) s(BASEOF(m.k,{st}));
  const p=L("SP");       for(let sp=0;sp<256;sp++)
    p(BASEOF(m.k,{sp,flag:F_ALL|FLAG.stk,stk:[0x37,0xae]}));
  const lx=L("XIN");     for(let x=0;x<256;x++) lx(BASEOF(m.k,{x}));
  const ly=L("YIN");     for(let y=0;y<256;y++) ly(BASEOF(m.k,{y}));
  const l11=L("X11");    for(let v=0;v<256;v++) l11(BASEOF(m.k,{x11:v}));
  const l12=L("X12");    for(let v=0;v<256;v++) l12(BASEOF(m.k,{x12:v}));
  const bf=L("BF");      for(let v=0;v<256;v++) bf(BASEOF(m.k,{bf:v}));
  const sr=L("SUBROW");  for(const v of ROWV) sr(BASEOF(m.k,{sb:[v,0,0,0]}));
  const il=L("ILHI");    for(const lo of ILV) for(const hi of IHV) il(BASEOF(m.k,{il:lo,ih:hi}));
  const p29=L("P29");    for(let v=0;v<256;v++) p29(BASEOF(m.k,{p29:v}));
  /* 自指：子流指针恰好等于主流址——派发头会重读同一个行首字节，链永不回来 */
  const sf=L("SELF");
  if(m.sub==="pair") sf(BASEOF(m.k,{il:0x00,ih:0x04}));
  else sf(BASEOF(m.k,{il:0x00}));
  const jn=L("JUNK");    for(let i=0;i<32;i++)
    jn(BASEOF(m.k,{flag:FLAG.cells|FLAG.inline|FLAG.sub,seed:0x5eed0b+i*7919}));
  const al=L("ALIAS");   const key=m.idxSrc===0x11?"x11":"x12";
  for(const t of ALIAS_TGT.concat([0x40,0x41])){ const o={};
    o[key]=(t-0xbf)&0xff; al(BASEOF(m.k,o)); }
  const pg=L("PG");      for(const g of PGV){ if(g[1]!==5)
      throw new Error("PG 层会改变家族本体所在 bank，口径不成立");
    if(pgOf(g,MEMBERS[0].entry)!==MEMBERS[0].entry)
      throw new Error("PG 层入口映射不等于逻辑址"); pg(BASEOF(m.k,{pg:g})); } }
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const G=[]; const gate=(id,ok,note)=>{ G.push({id,ok,note}); return ok; };
/* G0 静态普查：双读数／唯一终止者／四个索引命中／偏移表邻接＝「18」的唯一证人 */
gate("G0-static-census",TBL_DOUBLE_BAD===0&&RTS_MEMBERS.length===1&&RTS_MEMBERS[0]===0
  &&OFF_ADJ===0&&Object.keys(VEC_HITS).length===4,
  "表双读数失配 "+TBL_DOUBLE_BAD+"／体内含 rts 的表项 ["+RTS_MEMBERS.join(",")+"]（应只有 0）"
  +"／偏移表邻接失配 "+OFF_ADJ+"／索引图命中组 "+Object.keys(VEC_HITS).length+"（应 4）");
gate("G0b-index-map",
  (VEC_HITS[K0]||[]).join()==="0"&&(VEC_HITS[0xafc2]||[]).join()==="7"
  &&(VEC_HITS[0xb019]||[]).join()==="8"&&(VEC_HITS[0xb10f]||[]).join()==="17",
  "128 项索引图里 k0/k7/k8/k17 的命中下标 = "+JSON.stringify(VEC_HITS)
  +"；表外 110 项里 "+VEC_OFF_LOW+" 个 < $8000、"+VEC_OFF_INFAM+" 个落回家族窗");
/* G1 节点覆盖＋分支两条出边 */
{ let miss=[],edgeMiss=[];
  for(const m of MEMBERS){ for(const pc of m.pcs) if(!MCOV[m.k].has(pc)) miss.push(hex4(pc));
    for(const pc of m.branch){ const e=BREDGE[m.k].get(hex5(pc))||[0,0];
      if(!e[0]||!e[1]) edgeMiss.push(hex4(pc)+":"+e.join("/")); } }
  gate("G1-machine-coverage",miss.length===0&&edgeMiss.length===0,
    "未被参照机执行的节点 "+miss.length+" ["+miss.slice(0,8).join(" ")+"]；"
    +"缺出边的分支站 "+edgeMiss.length+" ["+edgeMiss.slice(0,6).join(" ")+"]"); }
gate("G2-machine-vs-model",fails.length===0,
  "逐点机器⟺模型："+(points-obsOnly)+" 点判定，失配 "+fails.length+"；观察点 "+obsOnly
  +"（其中路径触及 $0800-$7FFF 而整点不判 "+ioFence+" 点，最后一条 "+ioFenceLast
  +"；律定义域外 "+domainPts+" 点不判，其中机器仍返回 "+domainRetPts+" 点）");
gate("G3-derivation-law",LAWBAD.n8===0,"子流指针/行首字节 派生⟺机器读数 失配 "+LAWBAD.n8);
gate("G4-restore-law",LAWBAD.n9===0,"$29:$2A 还原为入口值 违例 "+LAWBAD.n9);
gate("G5-stack-law",LAWBAD.n10===0,
  "栈平衡（返回站 sp＝入口-2／minSp＝入口-4／出口 sp＝入口）违例 "+LAWBAD.n10);
gate("G6-returnsite-law",LAWBAD.n11===0,"返回时 $29:$2A 仍是子流指针且出口＝$B139 违例 "+LAWBAD.n11);
gate("G7-adv-law",LAWBAD.n12===0,"adv 律（k7=#$09 k8=#$05 k17＝还原后主流第 1 字节）违例 "+LAWBAD.n12);
gate("G8-return-condition",LAWBAD.n13===0,
  "一跳版「子流行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回(hops==0)」双向违例 "+LAWBAD.n13
  +"；多跳弹回另计（见 G15）");
gate("G9-store-face",LAWBAD.n14===0&&storeFaceBad===0,
  "写面/存写表：码内失配 "+LAWBAD.n14+"，写面差异点 "+storeFaceBad+"，同址合并 "+storeMerge
  +" 点，观察点存写截断 "+storeTrunc);
gate("G10-path-in-table",Object.values(PATHBAD).reduce((a,b)=>a+b,0)===0,
  "一跳 ret 点的路径越出「本员节点 ∪ 共用段」：三员分别 "
  +MEMBERS.map((m)=>PATHBAD[m.k]).join("/")
  +"（多跳 ret 点的越表节点读数 "+SUBPATH+" 个，另由 G15 判正向律）");
/* G15 多跳弹回的账：hops 分布＋(返回站指针 − 子指针) 差值分布公开；判的正向律只有一条
 * ——多跳点经过的越表节点必须全部在家族节点并集内。差值本身**不设判据**：推进量是子链
 * 各员交给推进尾的 adv，本通道没有对那一批表项立过语义，写判据就是拿未证的东西背书。*/
gate("G15-multihop",SUBPATH_BAD===0,
  "多跳弹回 "+Object.values(MULTIHOP).reduce((a,b)=>a+b,0)+" 点，hops 分布 "
  +JSON.stringify(MULTIHOP)+"，（返回站 $29:$2A − 子指针）分布 "+JSON.stringify(MULTIHOP_DELTA)
  +"；越表节点读数 "+SUBPATH+"（去重 "+SUBPATH_NODES.size+" 址），其中不在家族并集内的 "
  +SUBPATH_BAD+"（并集 "+FAMILY_NODES.size+" 址）");
/* G11 无关性：按层的输出码种数立律（不是「跑了很多点」，是「这些点必须同码」）*/
{ const byId={}; for(const l of LAYERS) byId[l.id]=l;
  const need=(id,n,why)=>{ const l=byId[id]; if(!l) throw new Error("层缺失 "+id);
    return {id,codes:l.codes.size,want:n,pts:l.pts,why}; };
  const chk=[
    ...MEMBERS.map((m)=>need("XIN@"+m.k,1,"入口 X 是死值")),
    ...MEMBERS.map((m)=>need("YIN@"+m.k,1,"入口 Y 是死值")),
    ...MEMBERS.map((m)=>need("ADV@"+m.k,1,"入口 A 是死值（adv 不来自入口 A）")),
    /* 入口 status 的六位（N V b I Z C；D 不在扫描位里，由 G12 单独拒判）在出口上剩几位，
     * 由体内有没有写那位的那条指令决定，不是「未读位一律透传」：
     *   N/Z/C 三员体内都被 lda/tay/cmp 重算 ⇒ 不透传；
     *   V 只有 k7 体内没有 adc/asl ⇒ k7 透传 V，k8 有一条 adc #$00、k17 有一条 adc #$02 ⇒ 不透传；
     *   b/I 三员体内都没有 php/plp/brk/rti ⇒ 全透传。
     * ⇒ 码种数 k7=2^3=8（V b I）、k8=k17=2^2=4（b I）。*/
    need("STAT@7",8,"透传 V b I（体内无 adc/asl 写 V，无 php/plp）"),
    need("STAT@8",4,"只透传 b I（体内 $B03C adc #$00 改写 V）"),
    need("STAT@17",4,"只透传 b I（体内 $B11B adc #$02 改写 V）"),
    {id:"X11@17",codes:byId["X11@17"].codes.size,want:1,pts:256,why:"k17 不读 $11（它按 $12 取偏移）"},
    {id:"X11@7",codes:byId["X11@7"].codes.size,want:null,pts:256,why:"k7 按 $11 取偏移索引"},
    {id:"X12@7",codes:byId["X12@7"].codes.size,want:2,pts:256,why:"k7 的 $12 只用于选腿"},
    {id:"X12@8",codes:byId["X12@8"].codes.size,want:2,pts:256,why:"k8 的 $12 只用于选腿"},
    {id:"ILHI@8",codes:byId["ILHI@8"].codes.size,want:6,pts:48,why:"k8 的内联是**单字节**，高字节无作用"}];
  let bad=[],lines=[];
  for(const c of chk){ const l=byId[c.id];
    const whyTxt=Object.keys(l.why).map((w)=>w+":"+l.why[w]).join(",")||"-";
    const noWhy=Object.keys(l.why).filter((w)=>!OBS_ALLOWED[w]);
    /* 立律的层：码数只对**预测点**成立；观察点允许存在（域外／io／row≠0／IOFENCE），但必须
     * 每一类都叫得出名字——说不上为什么就不可判的点，就是判据自己的洞。*/
    if(c.want!==null&&noWhy.length) bad.push(c.id+"(观察原因无归属 "+noWhy.join(",")+")");
    if(c.want!==null&&c.codes!==c.want) bad.push(c.id+"("+c.codes+"≠"+c.want+")");
    lines.push(c.id+"="+c.codes+(c.want===null?"（只登记不判）":"（应 "+c.want+"）")
      +"[pred="+(l.pts-l.obs)+"/obs="+l.obs+" "+whyTxt+"]["+c.why+"]"); }
  gate("G11-irrelevance",bad.length===0,"输出码种数违例 "+bad.join(",")+"  ||  "+lines.join(" | ")); }
/* G12 D=1 拒判：构造性检查——判据自己得能被触发 */
let dref=0; try{ one(BASEOF(7,{st:0x28})); }catch(e){ dref=1; }
gate("G12-d-flag-rejected",dref===1,"入口 D=1 被拒绝打分（否则十进制模式下参照机与模型都未定义）");
/* G13 定义域闸门：域外点必须逐点归到某一句前置条件上，且只准出现声明过的那八句。
 * 「种植没把要种的种上」这类共同错误（P5c13 的 CV_SLOTS）在这里会表现为某一句的计数爆掉。*/
{ const unknown=Object.keys(DOMAIN_CLAUSE).filter((c)=>!(c in CLAUSE_NAMES));
  gate("G13-law-domain",unknown.length===0&&whyBad===0,
    "定义域外 "+domainPts+" 点，前置条件分布 "+JSON.stringify(DOMAIN_CLAUSE)
    +"（未声明的条件 "+unknown.join(",")+"）；观察原因无归属 "+whyBad
    +"；观察原因合计 "+JSON.stringify(OBS_WHY)); }
/* G16 跨通道：读 P5c13 那条通道**已入库**的 live tape（只读，不改它、不从它取现场）。
 * 归属仍归那条通道（它是实战事件的采集者），本通道只用它验一件事：
 * k0 弹回去向的**集合**是否恰好＝{直接派发的出口站} ∪ {三员返回站}。*/
const CROSS_SRC=arg("--cross",path.join(W,"tapes","dd2_rowhandler_live_v1.jsonl"));
const K0_DIRECT="ae38";                     /* k0 被直接派发时 rts 弹回的地方（扫描环侧）*/
const RETURN_SITES={}; for(const m of MEMBERS) RETURN_SITES[hex4(m.ret)]=m.k;
let crossN=0,crossBad=[],crossCnt={};
if(fs.existsSync(CROSS_SRC)){
  for(const line of fs.readFileSync(CROSS_SRC,"utf8").split("\n")){
    if(!line.trim()) continue; let o=null; try{ o=JSON.parse(line); }catch(e){ continue; }
    if(!o||o.t!=="site"||o.k!==0) continue;
    const v=o.obs&&o.obs.xtgt; if(v===undefined||v===null) continue;
    crossN++; crossCnt[v]=(crossCnt[v]||0)+1;
    if(v!==K0_DIRECT&&!(v in RETURN_SITES)) crossBad.push(hex5(v)); }
  gate("G16-cross-channel",crossN>0&&crossBad.length===0,
    "实战 k0 弹回 "+crossN+" 次，去向 "+JSON.stringify(crossCnt)
    +"（应只落在 "+K0_DIRECT+"＝直接派发 ∪ 三员返回站 "
    +Object.keys(RETURN_SITES).map((a)=>a+"(k"+RETURN_SITES[a]+")").join("/")
    +"）；集合外去向 "+crossBad.length+" 个 ["+crossBad.slice(0,6).join(" ")+"]"
    +"；来源 "+CROSS_SRC.replace(W+"/","")); }
else gate("G16-cross-channel",false,"跨通道输入缺失 "+CROSS_SRC.replace(W+"/","")
  +"（该文件是已入库的 P5c13 产物；缺它这条闸门无从判，不许默默跳过）");
/* ── 输出 ───────────────────────────────────────────────────────────────────── */
const head={t:"head",schema:"dd2-nest-grid/v1",rom_md5:ROM_MD5,budget:STEP_BUDGET,
  range:[hex4(NEST_LO),hex4(NEST_HI)],tbl:hex4(TBL),tbl_n:TBL_N,k0:hex4(K0),
  head_law:HEAD_LAW,rts_members:RTS_MEMBERS,
  vec_hits:Object.fromEntries(Object.entries(VEC_HITS).map(([a,v])=>[hex4(+a),v])),
  vec_offtable:{n:VEC_OFFTABLE.length,low_ram:VEC_OFF_LOW,in_family:VEC_OFF_INFAM},
  off_tables:Object.fromEntries(Object.entries(OFF_TBL).map(([n,a])=>[n,{addr:hex4(a),bytes:OFF_BYTES[n]}])),
  off_adj_bad:OFF_ADJ,
  members:MEMBERS.map((m)=>({k:m.k,entry:hex4(m.entry),jsr:hex4(m.jsr),ret:hex4(m.ret),
    idxSrc:hex(m.idxSrc,2),offSrc:m.off,subLaw:m.sub,advKind:m.advKind,
    advLit:m.advLit===null?null:hex(m.advLit,2),
    nodes:m.pcs.length,branches:m.branch.map(hex4)})),
  plantOrder:["窗填充 pat/mulberry32","zp$11 $12 $0F $29 $2A $2B $2C","bf 偏移索引格",
    "内联流字节（主流址＋Y2；pair 两格 / rel 一格）","子流块四格（子指针处）","栈顶两字节"],
  plantNote:"后写覆盖先写 ⇒ $bf,X 回绕到 $29/$2A、内联格与指针同格这类自指别名能进网格",
  enc:{inp:INP_FIELDS,code:CODE_FIELDS,inp_w:INP_W,code_w:CODE_W,
    face_slots:FACE_SLOTS,merged_max:MERGED_MAX,
    face_alpha:"预测点 \"|\"+4×4 位址（超出 4 格＝抛）；观察点 \"|OBS\"+count4+xor4+\"00000\"；两套字母互斥",
    cls:{ret:0,chain:1,left:2,budget:3,crash:4},
    advColumn:"ret 类＝交给推进尾的 adv；chain/left/budget/crash 类＝停表瞬间的 A（只登记）",
    sentinel:"ea=ffff＝该槽没有存写（dv 无哨兵，写入值可以是 $FF）；s=ffff／row=ff／retSp=ff／retP=ffff＝这一点没走到派发头或没回到自己的返回站"},
  multihop:{returns:MULTIHOP,ret_minus_sub_pointer:MULTIHOP_DELTA,
    offmember_node_reads:SUBPATH,offmember_nodes:[...SUBPATH_NODES].sort(),
    offfamily_node_reads:SUBPATH_BAD,family_node_union:FAMILY_NODES.size,
    note:"hops>0 的弹回＝子链走了 hops 次推进尾才到 k0；返回站处 $29:$2A＝子指针＋子链推进量"},
  laws:{return_condition:"一跳版：子流行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回（hops==0）；"
      +"行首非零只意味着子链要多跳，回来与否看整条子流何时走到 k0（表项 0 是唯一含 rts 的）",
    balance:"返回站 sp＝入口-2（体内 pha 三条、jsr 前 pla 回一条 ⇒ 净压两字节）；"
      +"minSp＝入口-4（jsr 再压两字节）；出口 sp＝入口",
    restore:"还原发生在返回站**之后**：返回站处 $29:$2A 仍是子流指针，出口处已还原为主流原值",
    adv:"k7=#$09（$AFF0）k8=#$05（$B049）都是 ROM 字面量；k17 无字面量，adv＝还原后的主流第 1 字节",
    subptr:{k7:"子指针＝主流址＋Y2 处的内联 16 位对（Y2 来自 ROM 表 $AFF5/$B007，按 $12<2 选腿）",
      k8:"子指针＝主流址＋内联单字节（相对；Y2 来自 ROM 表 $B04E/$B060）",
      k17:"子指针＝主流址＋(2×$bf,$12＋2) 处的内联 16 位对（无偏移表）"},
    law_domain:"派生律只在八句前置条件全过（见 law_domain.clause_names）时描述机器行为；"
      +"域外点整点转观察（模型不预测、N8/N13 不判），结构律 N9/N10/N11/N12 照判",
    index_cell:"三员的偏移索引都是 $bf,X 的**零页变址**（X＝$11／k17 用 $12）⇒ X≥$41 页内回绕"},
  law_domain:{points:domainPts,machine_returned:domainRetPts,clauses:DOMAIN_CLAUSE,
    clause_names:CLAUSE_NAMES,obs_why:OBS_WHY,
    precondition:"律读到的每一格装的正是律假设的那个值；种植是有次序的覆写，后写可盖掉前写",
    note:"域外点＝机器在做「以现场为准的指针算术」，闭式律不描述它 ⇒ 整点转观察，不打分"},
  cross_channel:{src:CROSS_SRC.replace(W+"/",""),k0_return_reads:crossN,
    outside_return_sites:crossBad,direct_exit:K0_DIRECT,
    return_sites:Object.fromEntries(Object.entries(RETURN_SITES).map(([a,k])=>[a,"k"+k])),
    note:"去向**集合**是跨通道判据；次数属那条通道的观测带（$B043＝k8 三带 0 次，不判「k8 不嵌套」）"},
  gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,
  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes_pred:l.codes.size,
    obs_why:l.why}))};
const BANK=0x2000;
const RAW_LINE=JSON.stringify({t:"raw",lo:"0",hi:hex(PRG.length,5),bank:BANK,
  note:"整张 PRG "+PRG.length+" 字节＝"+(PRG.length/BANK)+" 个 "+hex(BANK,4)
    +"B bank，按 bank 址列出：bank b 在 off b*"+hex(BANK,4)+"；逻辑址 a 在 pg 下读 "
    +"PRG[pg[(a-$8000)>>13]*"+hex(BANK,4)+"+(a&$1FFF)]（与本工具 pgOf 同式，"
    +"pg="+PG0.join(",")+" 只是其中一种映射）。"
    +"上一版只列 $8000–$FFFF，等价于只给 bank 4/5：pg="+PG0.join(",")+" 下窗口 2/3 的"
    +"真身是 bank 14/15（off $1c000/$1e000），不在那段里，于是 ILHI 层把子流指针送进 "
    +"$FExx/$FFxx 的 12 个点，读者按那段重跑时会落在自己看不见的字节上，而机器读得到、"
    +"也照样判了（(row&$7F)!=0 ⇒ 观察）。读者的盲区不是机器的盲区 ⇒ 整张入库。"
    +"读者据此可独立重解派发头 $AE66、$"+hex(TBL,4)+" 表、四张偏移表与各员反汇编",
  hex:(function(){ const h=[]; for(let a=0;a<PRG.length;a++) h.push(hex(PRG[a]));
    return h.join(""); })()});
fs.writeFileSync(OUT,JSON.stringify(head)+"\n"+RAW_LINE+"\n"+LAYER_POINTS.join("\n")+"\n");
fs.writeFileSync(OUT.replace(/\.jsonl$/, ".gate.txt"),
  G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n")+"\n"
  +"points="+points+" mismatch="+fails.length+" obsOnly="+obsOnly+"\n");
console.log(G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n"));
console.log("points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly
  +" storeMerge="+storeMerge+" storeTrunc="+storeTrunc
  +" fails="+fails.length+" 用时 "+(Date.now()-T0)+"ms");
if(fails.length){ for(const f of fails.slice(0,6))
    console.log("FAIL k="+f.k+" layer="+f.layer+" inp="+f.inp+"\n  机器 "+f.cm+"\n  模型 "+f.cd
      +"\n  差异位 "+f.bad.slice(0,14).join(","));
  process.exitCode=1; }
if(G.some((g)=>!g.ok)) process.exitCode=1;
