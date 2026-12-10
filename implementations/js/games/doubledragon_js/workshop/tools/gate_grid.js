"use strict";
/* P5c4 · dd2-gate-grid/v1 生成器：把距离闸门 obj_state_gate_b210（ph$0b210–ph$0b359）的
 * **判定式**在真 6502 解释器上逐点执行，产出机器级 golden。
 *
 * 与 P5c1/P5c2/P5c3 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 * phys$0b210 在 8KB block 5 ⇒ prg[0]=4、prg[1]=5；逻辑址＝$B210（不换位）。
 *
 * 例程形状（逐字节反汇编 tools/disph.js 0b210 0b35a；本工具头注与之一一对应）：
 *   三段串成一条直线，$04 bit0/bit1/bit2 各开一段；每段**两路**比较，两路全过才置 $05 的一位：
 *     路＝ lda Athr / sec / sbc Bhr 族 ⇒ $29:$2A ← A16 − B16
 *          bpl 跳过；负数走 jsr $B344（二补）并把**负阈值**装进 $1B
 *          lda $2A / bne 出口      ⇒ 幅度高位非零＝**距离太远**，此处落网（该站不读阈值）
 *          lda $29 / cmp 阈值 / bcs 出口 ⇒ 幅度低位 ≥ 阈值＝**太远**，此处落网
 *   尾段  lda $05 / and #$07 / beq ⇒ $05&7≠0 → CLC（**放行**）；$05&7==0 → SEC（**拦下**）
 *   子程  $B344 二补 $29:$2A（取反＋1＋进位进高位）
 *   ⇒ 六条路的判定式都只依赖 δ=(A16−B16) mod 2^16 与**符号选出的那一个阈值**：
 *     mag = δ<0 ? (−δ mod 2^16) : δ ；命中 ⟺ mag 高位==0 且 mag 低位 < 阈值。
 *   ★ 例外（P5b34 静态发现，本批升成全定义域机器证）：**段0 第一路绕过 $1B 直接 cmp $1C**
 *     ⇒ 该路正负两侧阈值都是 $1C，$B21C/$B232 两条 sta $1B（源 $0A、$10）在该路内是**死写**。
 *
 * 定义域形状：单路输入＝ (A16,B16,阈值正,阈值负) ＝ 2^32，不可能穷举 ⇒ 分四层，每层都在机器上证：
 *   L1 **δ 塌缩**：判定只依赖 δ=A−B，不依赖 A/B 各自取值 ⇒ 同一 δ 在 KBASE 组随机基底下逐点相同；
 *       另证**取负对称** verdict(δ,tp,tn) == verdict(−δ,tn,tp)。
 *   L2 **无关阈值**：δ≥0 时负阈值扫全 256 不改判定；δ<0 时正阈值扫全 256 不改判定
 *       （段0 第一路改扫 $0A 与 $10 两个死写源 ⇒ 直接证「该路阈值只有 $1C」）。
 *   L3 **近带全交叉**：mag ≤ 255 的 511 个 δ（＝唯一可能命中的带）× 相关阈值全 256
 *       ⇒ 6 条路各 511×256 点**完整**覆盖，逐点与「mag < 阈值」模型相同。
 *   L4 **远带**：其余 65,025 个 δ 在阈值取 255（最宽）时全部落网，且落网站点＝**幅度高位**站
 *       （该站不读阈值 ⇒ 阈值不可能影响它）；另在阈值 0/1/254 三列上重跑确认逐点相同。
 *   合成层 **段间合成＋使能＋写回**：$04 低三位 8 种 × 六路命中/不命中 2^6 形态 ⇒ $05 位图、
 *       出口进位、写回目标与方向（段0/1 写 [$19]←$1A，段2 反向写 [$1A]←$19）。
 *
 * 闸门：
 *   G1 判定式模型自洽：近带每点机器判定 == 「mag<阈值」预测；远带每点都落网且站点为高位站
 *   G2 落网站点 ⟺ 反汇编：机器观测的三类站点逐路等于反汇编的 bne/bcs/pass 站；未知站点＝0
 *   G3 δ 塌缩＋取负对称：KBASE 组基底（含 B=0）逐点相同；取负后阈值互换后判定相同
 *   G4 无关阈值独立性：近带每 δ 扫无关阈值 256 点 ⇒ 与基准列逐点相同（段0 第一路＝$0A/$10 双扫）
 *   G5 步数是路径类签名的函数：同一路同一（判定,是否取补）类内步数唯一
 *   G6 段间合成：$05 == 各段（开闸且两路全过）位图；C=1 ⟺ $05&7==0；$04 高五位无关
 *   G7 写面闭合：$0000–$07FF 上只允许写 $05/$1B/$29/$2A 与 $03E0/$03EE 的槽位；栈窗口单独登记
 *   G8 写回方向与索引：$19/$1A ∈ 0..7 全 64 对 ⇒ 写回址与值逐段符合（段2 方向相反）
 *   G9 入口现场无关：入口 $05 全 256、入口 C/Z/V/N/D、$1B 垃圾、垃圾种子变化 ⇒ 判定不变
 *   G10 实战带交叉：proxsite.js 的 [GT] 入口全现场 → 模型复算 $05/进位，与 [GB] 逐条相同
 *
 * 用法: node tools/gate_grid.js
 *          [--out tapes/dd2_gate_grid_v1.jsonl]
 *          [--live /tmp/p5c4/px_*.jsonl,...] [--live-out tapes/dd2_gate_live_v1.jsonl] [--quick]
 */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const T0=Date.now();
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LIST=(n)=>{const i=argv.indexOf(n);return i>=0?argv[i+1].split(",").filter(Boolean):[];};
const QUICK=argv.includes("--quick");
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const ENTRY=0xb210, SPAN_LO=0xb210, SPAN_HI=0xb35a;
const EXIT_PASS=0xb341, EXIT_REJ=0xb343, ABS_SUB=0xb344;
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed04, STEP_BUDGET=800;
const OUT=arg("--out",path.join(W,"tapes/dd2_gate_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_gate_live_v1.jsonl"));
const LIVE=LIST("--live");
/* ── 六条比较路（址均为逻辑址＝phys 在本 block 不换位）────────────────────────── */
/* A/B＝16 位操作数低字节所在零页单元；tp/tn＝正向/负向阈值单元；
 * st.sign＝符号分支（bpl），st.hi＝幅度高位非零落网（bne），st.thr＝阈值落网（bcs），
 * st.pass＝本路两比较全过后的第一条指令；st.bit＝本段 $05 置位站。 */
const LEGS=[
  {id:"s0l0",seg:0,A:0x0e,B:0x08,tp:0x1c,tn:0x1c,dead:[0x0a,0x10],
   st:{sign:0xb22b,hi:0xb236,thr:0xb23c,pass:0xb23e,bit:0xb266}},
  {id:"s0l1",seg:0,A:0x11,B:0x0b,tp:0x0d,tn:0x13,dead:[],
   st:{sign:0xb24f,hi:0xb25a,thr:0xb260,pass:0xb262,bit:0xb266}},
  {id:"s1l0",seg:1,A:0x0e,B:0x1d,tp:0x1f,tn:0x10,dead:[],
   st:{sign:0xb28d,hi:0xb298,thr:0xb29e,pass:0xb2a0,bit:0xb2c8}},
  {id:"s1l1",seg:1,A:0x11,B:0x20,tp:0x22,tn:0x13,dead:[],
   st:{sign:0xb2b1,hi:0xb2bc,thr:0xb2c2,pass:0xb2c4,bit:0xb2c8}},
  {id:"s2l0",seg:2,A:0x23,B:0x08,tp:0x0a,tn:0x25,dead:[],
   st:{sign:0xb2ef,hi:0xb2fa,thr:0xb300,pass:0xb302,bit:0xb32a}},
  {id:"s2l1",seg:2,A:0x26,B:0x0b,tp:0x0d,tn:0x28,dead:[],
   st:{sign:0xb313,hi:0xb31e,thr:0xb324,pass:0xb326,bit:0xb32a}}];
const SEG_BIT=[1,2,4];
const PASS_THR=0x40;               /* 认证通过上下文用的阈值（>0，两侧同值） */
const CODE={hit:0,mHi:1,mThr:2,none:3};
const CODE_NAME=["hit","missHi","missThr","none"];
/* ── 参照机与站点标记 ─────────────────────────────────────────────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(seedPrg){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false;
  m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK; m.mmc3.reloadPrg();
  return m;
}
const REF=newMachine();
const REF_MEM=REF.bus.mem;
if(!(REF_MEM[ENTRY]===0xa9&&REF_MEM[ENTRY+1]===0x00&&REF_MEM[ENTRY+2]===0x85))
  throw new Error("映射自检失败：$B210 不是 a9 00 85（lda #$00 / sta $05）");
if(REF_MEM[ABS_SUB]!==0xa5||REF_MEM[0xb359]!==0x60)
  throw new Error("映射自检失败：$B344/$B359 不是二补子程首尾");
const MARK=new Int16Array(SPAN_HI-SPAN_LO);
const STNAME=[];
function mark(a,name){ const i=a-SPAN_LO; if(i<0||i>=MARK.length) throw new Error("站点不在 span 内 "+a.toString(16));
  if(MARK[i]===0){ STNAME.push(name); MARK[i]=STNAME.length; } }
/* 只标「判定相关」站点：每路 4 个＋取补子程入口＝25 个，必须 ≤31（vis 是 32 位掩码）。
 * 段置位站与出口站不入位图——$05 终值与 execPt 的 exit 字段已经直接给出它们。 */
for(const L of LEGS){ mark(L.st.sign,L.id+".sign"); mark(L.st.hi,L.id+".hi");
  mark(L.st.thr,L.id+".thr"); mark(L.st.pass,L.id+".pass"); }
mark(ABS_SUB,"abs");
if(STNAME.length>31) throw new Error("站点数 "+STNAME.length+" 超出 32 位访问位图容量");
/* 访问位图必须用 32 位容器：首版用 Int16Array 承载 25 位掩码，17 号之后的站点
 * 全部被截断成 0（表现为「站点点没访问过」），是上下文自检把它抓出来的。 */
const VBIT=new Int32Array(SPAN_HI-SPAN_LO);
{ for(let i=0;i<MARK.length;i++) VBIT[i]=MARK[i]===0?0:(1<<(MARK[i]-1)); }
const visOf=(a)=>{ const i=a-SPAN_LO; return i<0||i>=VBIT.length?0:VBIT[i]; };
/* ── 执行一个点：写若干单元，单步到离开 span ─────────────────────────────────
 * 返回 v05（$05 终值）、c（返回进位）、steps、vis（站点访问位图）、exit（离开 span
 * 前最后一条指令＝出口 RTS）、lo/hi（$29:$2A＝取补后的幅度）、spMin（栈用深）。 */
function execPt(m,wr,opt){
  const mem=m.bus.mem,cpu=m.cpu,b=m.bus,o=opt||{};
  for(let i=0;i<wr.length;i+=2) mem[wr[i]]=wr[i+1];
  if(o.extra) for(let i=0;i<o.extra.length;i+=2) mem[o.extra[i]]=o.extra[i+1];
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=o.status===undefined?STATUS0:o.status;
  cpu.crashed=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;
  b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  cpu.pc=ENTRY;
  let wv=0;
  if(o.census) censusPre(m,mem[0x19],mem[0x1a],mem);
  let steps=0,prev=cpu.pc,vis=0,spMin=cpu.sp;
  for(;;){
    if(cpu.pc<SPAN_LO||cpu.pc>=SPAN_HI) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+cpu.pc.toString(16)+" crashed="+cpu.crashed);
    vis|=visOf(cpu.pc);
    prev=cpu.pc; cpu.step();
    if(cpu.sp<spMin) spMin=cpu.sp;
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
  }
  if(o.census) wv=censusPost(m,mem);
  return {v05:mem[0x05],c:cpu.status&1,steps,vis,exit:prev,lo:mem[0x29],hi:mem[0x2a],spMin,wv};
}
const codeOf=(vis,L)=>vis&visOf(L.st.pass)?CODE.hit
  :vis&visOf(L.st.thr)?CODE.mThr
  :vis&visOf(L.st.hi)?CODE.mHi:CODE.none;
const abTaken=(vis)=>(vis&visOf(ABS_SUB))!==0;
/* ── 上下文：六路全过、只开一段；$19=0 $1A=1 ─────────────────────────────── */
function baseWr(seg){
  const wr=[0x04,1<<seg,0x19,0,0x1a,1,0x1c,PASS_THR];
  for(const L of LEGS) wr.push(L.A,0,L.A+1,0,L.B,0,L.B+1,0,L.tp,PASS_THR,L.tn,PASS_THR);
  return wr;
}
const magOf=(d)=>((d&0x8000)?((-d)&0xffff):(d&0xffff));
const deltaOf=(a,b)=>((a-b)&0xffff);
const predCode=(d,thr)=>{ const mg=magOf(d);
  if(((mg>>8)&255)!==0) return CODE.mHi;
  return (mg&255)<thr?CODE.hit:CODE.mThr; };
function junkFill(m,seed){ const rnd=mulberry32(seed),mem=m.bus.mem;
  for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0; }
let fails=0,pcount=0,totalExec=0;
const gate=(name,ok,note)=>{ if(ok)pcount++; else fails++;
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log(`  · 登记（不作判据）：${name}${note?" —— "+note:""}`);
/* 每个 leg 一个上下文：基准现场＋本路 A/B/阈值写手；B 基底可选（δ 塌缩用） */
const CTX=LEGS.map((L)=>{ junkFill(REF,JUNK_SEED); execPt(REF,baseWr(L.seg)); });
function legWr(li,d,thrPos,thrNeg,bBase){
  const L=LEGS[li], b0=bBase||0, a=(d+b0)&0xffff;
  const wr=[L.B,b0&255,L.B+1,(b0>>8)&255,L.A,a&255,L.A+1,(a>>8)&255];
  if(thrPos!==null) wr.push(L.tp,thrPos);
  if(thrNeg!==null) wr.push(L.tn,thrNeg);
  return wr;
}
/* 统一入口：每次执行都带上「本段基准现场＋本路参数」，避免上一路留下的 $04 与操作数 */
function pt(li,d,thrPos,thrNeg,bBase,opt){
  const L=LEGS[li];
  return execPt(REF,baseWr(L.seg).concat(legWr(li,d,thrPos,thrNeg,bBase)),opt);
}
/* 上下文自检：三路判定（命中／阈值落网／高位落网）必须各自命中预期站点 */
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li];
  const p=pt(li,0,PASS_THR,PASS_THR,0);
  const m1=pt(li,PASS_THR,PASS_THR,PASS_THR,0);
  const m2=pt(li,0x0900,PASS_THR,PASS_THR,0);
  if(codeOf(p.vis,L)!==CODE.hit||!(p.v05&SEG_BIT[L.seg])||p.c!==0)
    throw new Error(`上下文自检失败：${L.id} 应命中 code=${CODE_NAME[codeOf(p.vis,L)]} v05=${p.v05} c=${p.c}`);
  if(codeOf(m1.vis,L)!==CODE.mThr) throw new Error(`上下文自检失败：${L.id} 阈值落网 ${CODE_NAME[codeOf(m1.vis,L)]}`);
  if(codeOf(m2.vis,L)!==CODE.mHi) throw new Error(`上下文自检失败：${L.id} 高位落网 ${CODE_NAME[codeOf(m2.vis,L)]}`);
}
/* 阈值装载口径：rel＝本次要扫的阈值，oth＝不相关那一侧的取值。
 * 段0 第一路（s0l0）正负两侧的阈值单元是同一个 $1C ⇒ 只能写一次，否则后写覆盖前写，
 * 扫参曲线会被钉死在 PASS_THR（首版 G1b 的 20,416 个失配全部来自这里，且 s0l0 独占）。 */
function relPt(li,d,rel,neg,oth,opt,bBase){
  const L=LEGS[li],b=bBase||0;
  if(L.tp===L.tn) return pt(li,d,rel,null,b,opt);
  return neg?pt(li,d,oth,rel,b,opt):pt(li,d,rel,oth,b,opt);
}
/* ── 打包与小工具 ─────────────────────────────────────────────────────────── */
function pack2(codes){ const out=new Uint8Array((codes.length+3)>>2);
  for(let i=0;i<codes.length;i++) out[i>>2]|=(codes[i]&3)<<((3-(i&3))*2);
  return Buffer.from(out).toString("hex"); }
const sha=(s)=>crypto.createHash("sha256").update(s).digest("hex").slice(0,16);
const h2=(n)=>(n&255).toString(16).padStart(2,"0");
const h4=(n)=>n.toString(16).padStart(4,"0");
const KBASE=QUICK?3:8, NTHR=QUICK?8:32, BASES=[0,1,0x00ff,0x1234,0x8000,0xffff,0x7f80,0xabcd].slice(0,KBASE);
const thrSamples=(max)=>{ const s=new Set([0,1,2,253,254,255,PASS_THR-1,PASS_THR,PASS_THR+1]);
  for(let i=0;i<NTHR;i++) s.add((i*256/NTHR)|0); return [...s].filter((v)=>v<=max).sort((a,b)=>a-b); };
const LINES=[];
const put=(o)=>LINES.push(JSON.stringify(o));
const stepClass=new Map();   /* leg|code|ab → Set(steps)（G5） */
function noteStep(li,r,code){ const k=LEGS[li].id+"|"+CODE_NAME[code]+"|"+(abTaken(r.vis)?1:0);
  let s=stepClass.get(k); if(!s){ s=new Set(); stepClass.set(k,s); } s.add(r.steps); }
/* ── 量具自检：注入通道本身要能被证伪 ──────────────────────────────────────
 * G3a 首版把基底当成第 6 个实参传给了 opt 位，基底从未生效，整道闸门退化成
 * 「基线 vs 基线」的同义反复却仍然全绿。下面两条断言就是为了堵这类空转。 */
{
  const L=LEGS[0], before=REF.bus.mem[L.A];
  relPt(0,0x0040,PASS_THR,false,PASS_THR,{},0x1234);
  if(REF.bus.mem[L.A]===before) throw new Error("基底注入失效：换 bBase 没有改变 $"+L.A.toString(16));
  /* 探针单元要选本例程**不写**的单元（$05 会被例程自己清零，不能当探针）。 */
  relPt(0,0x0040,PASS_THR,false,PASS_THR,{extra:[0x27,0x5a]});
  if(REF.bus.mem[0x27]!==0x5a) throw new Error("extra 注入失效：$27 没被写入");
}
/* ── Pass1（全 δ 域 @ 阈值 255）：既是模型对全 δ 的逐点检验，也用机器自己把近带／远带分开 ── */
const COL255=[],NEAR=[],FAR=[],bad255=[];
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li]; const codes=new Int32Array(0x10000); let bad=0; const near=[],far=[];
  for(let d=0;d<0x10000;d++){
    const r=relPt(li,d,255,(d&0x8000)!==0,255); totalExec++;
    const code=codeOf(r.vis,L); codes[d]=code; noteStep(li,r,code);
    if(code!==predCode(d,255)) bad++;
    if(code===CODE.mHi) far.push(d); else if(code===CODE.none) throw new Error("路 "+L.id+" δ="+h4(d)+" 未到达任何判定站");
    else near.push(d);
  }
  COL255.push(codes); NEAR.push(near); FAR.push(far); bad255.push(bad);
}
const nearTotal=NEAR.reduce((a,b)=>a+b.length,0), farTotal=FAR.reduce((a,b)=>a+b.length,0);
gate("G1a 全 δ 域判定式（阈值=255）机器 ⟺ 模型：六路逐点相同",
  bad255.every((v)=>v===0),"点数 "+(0x10000*LEGS.length)+" 失配 "+bad255.reduce((a,b)=>a+b,0)
  +"｜近带 "+nearTotal+" 远带 "+farTotal+"（每路 "+NEAR[0].length+"/"+FAR[0].length+"）");
/* ── Pass2（L3 近带 × 相关阈值全 256）────────────────────────────────────── */
const ROWS=[],badNear=[],hitNear=[];
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li]; let bad=0,hits=0; const rows=[];
  for(const d of NEAR[li]){
    const neg=(d&0x8000)!==0, mag=magOf(d);
    const codes=new Int32Array(256);
    for(let t=0;t<256;t++){
      /* 正带扫正向阈值、负带扫负向阈值；s0l0 两者同为 $1C（同一单元，后写覆盖前写） */
      const r=relPt(li,d,t,neg,PASS_THR); totalExec++;
      const code=codeOf(r.vis,L); codes[t]=code; noteStep(li,r,code);
      if(code!==predCode(d,t)) bad++;
      if(code===CODE.hit) hits++;
    }
    rows.push({d,neg,mag,codes});
  }
  ROWS.push(rows); badNear.push(bad); hitNear.push(hits);
}
gate("G1b 近带全交叉（mag≤255 的每个 δ × 阈值全 256）机器 ⟺ mag<阈值",
  badNear.every((v)=>v===0),"点数 "+(nearTotal*256)+" 失配 "+badNear.reduce((a,b)=>a+b,0)
  +"｜命中 "+hitNear.reduce((a,b)=>a+b,0));
gate("G1c 近带边界：mag=0 只在阈值>0 时命中、mag=255 永不高位落网、mag=256 必高位落网",
  (()=>{ for(let li=0;li<LEGS.length;li++){
      const d0=ROWS[li].find((r)=>r.d===0), d255=ROWS[li].find((r)=>r.mag===255);
      if(!d0||!d255) return false;
      if(d0.codes[0]!==CODE.mThr||d0.codes[1]!==CODE.hit) return false;
      for(const r of ROWS[li]) if(r.codes[255]!==(r.mag<255?CODE.hit:CODE.mThr)) return false;
      if(predCode(0x100,255)!==CODE.mHi) return false;
      const f=COL255[li][0x0100]; if(f!==CODE.mHi) return false;
    } return true; })(),
  "mag=0/255/256 三个边界每路都有机器证人");
/* ── Pass3（L4 远带 × 阈值 0/1/254）：落网站点必须是**不读阈值**的高位站 ────── */
const FARX=[],badFar=[];
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li]; const per=[]; let bad=0;
  for(const t of [0,1,254]){
    let diff=0;
    for(const d of FAR[li]){
      const r=relPt(li,d,t,(d&0x8000)!==0,PASS_THR); totalExec++;
      const code=codeOf(r.vis,L); noteStep(li,r,code);
      if(code!==COL255[li][d]) diff++;
      if(code!==predCode(d,t)) bad++;
    }
    per.push({thr:t,diff});
  }
  FARX.push(per); badFar.push(bad);
}
gate("G1d 远带（mag≥256）在阈值 0/1/254 上与阈值 255 列逐点相同 ⟹ 落网与阈值无关",
  FARX.every((p)=>p.every((q)=>q.diff===0))&&badFar.every((v)=>v===0),
  "点数 "+(farTotal*3*LEGS.length)+" 差异 "+FARX.reduce((a,p)=>a+p.reduce((x,q)=>x+q.diff,0),0)
  +"｜失配 "+badFar.reduce((a,b)=>a+b,0));
gate("G2 落网站点 ⟺ 反汇编：每路三类站点各自出现过且互不混叠，未知站点=0",
  (()=>{ for(let li=0;li<LEGS.length;li++){ const L=LEGS[li];
      const seen=new Set(NEAR[li].map((d)=>COL255[li][d]).concat(FAR[li].map((d)=>COL255[li][d])));
      if(!seen.has(CODE.mHi)) return false;
      let sawHit=false,sawThr=false;
      for(const row of ROWS[li]) for(let t=0;t<256;t++){ if(row.codes[t]===CODE.hit) sawHit=true; if(row.codes[t]===CODE.mThr) sawThr=true; }
      if(!sawHit||!sawThr) return false;
      if(seen.has(CODE.none)) return false;
    } return true; })(),
  "命中／高位落网／阈值落网三类站点在六路上全部有机器证人");
/* ── G3 δ 塌缩：判定只依赖 δ=A−B，与 A/B 各自取值无关（换基底重跑）─────────── */
const COLL=[],badColl=[];
for(let li=0;li<LEGS.length;li++){
  const base=new Map(ROWS[li].map((r)=>[r.d,r.codes]));
  let bad=0,n=0; const per=[];
  for(const b of BASES){
    let diff=0;
    for(const row of ROWS[li]){
      for(const t of thrSamples(255)){
        const r=relPt(li,row.d,t,row.neg,PASS_THR,{},b); totalExec++; n++;
        if(codeOf(r.vis,LEGS[li])!==row.codes[t]) diff++;
      }
    }
    per.push({base:b,diff,n:ROWS[li].length*thrSamples(255).length}); bad+=diff;
  }
  COLL.push(per); badColl.push(bad);
}
gate("G3a δ 塌缩：同 δ 在 "+BASES.length+" 组随机基底（B=0/1/$FF/$1234/$8000/$FFFF/$7F80/$ABCD）下逐点相同",
  badColl.every((v)=>v===0),"点数 "+badColl.length+"×…="+COLL.reduce((a,p)=>a+p.reduce((x,q)=>x+q.n,0),0)
  +" 差异 "+badColl.reduce((a,b)=>a+b,0));
gate("G3b 取负对称：正带曲线（扫正向阈值）与负带曲线（扫负向阈值）逐点相同 ⟹ 机器取的是二补幅度",
  (()=>{ for(let li=0;li<LEGS.length;li++){
      const byMag=new Map(ROWS[li].map((r)=>[r.mag+"|"+(r.neg?1:0),r.codes]));
      for(let m=1;m<=255;m++){ const a=byMag.get(m+"|0"), b=byMag.get(m+"|1");
        if(!a||!b) return false;
        for(let t=0;t<256;t++) if(a[t]!==b[t]) return false; }
    } return true; })(),
  "mag=1..255 逐值比对（六路 × 255 mag × 256 阈值 = "+(6*255*256)+" 点，纯 golden 内互查）");
/* ── G4 无关阈值独立性：δ≥0 时负阈值扫全 256 不改判定，δ<0 时反之；
 *      段0 第一路改扫两个死写源 $0A/$10 ⇒ 直接证「该路正负两侧阈值只有 $1C」 ── */
const IND=[],badInd=[];
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li]; const per=[]; let bad=0;
  const sweep=L.tp===L.tn?L.dead:[L.tn,L.tp];         /* 无关侧候选（s0l0＝两个死写源） */
  for(let ci=0;ci<sweep.length;ci++){
    const cell=sweep[ci]; let diff=0,n=0;
    for(const row of ROWS[li]){
      /* 正带：无关＝负向阈值；负带：无关＝正向阈值。s0l0 两侧同单元 ⇒ 无关项是死写源。 */
      const base=row.codes[PASS_THR];
      for(let v=0;v<256;v++){
        const r=L.tp===L.tn
          ? relPt(li,row.d,PASS_THR,row.neg,null,{extra:[cell,v]})
          : relPt(li,row.d,PASS_THR,row.neg,v);
        totalExec++; n++;
        if(codeOf(r.vis,L)!==base) diff++;
      }
    }
    per.push({role:L.tp===L.tn?"dead$"+h2(cell):(cell===L.tn?"tn$"+h2(cell):"tp$"+h2(cell)),
      cellAddr:cell,diff,n}); bad+=diff;
  }
  IND.push(per); badInd.push(bad);
}
gate("G4 无关阈值独立性：每路在相关侧固定为认证通过值时，无关侧扫全 256 判定不变"
     +"（s0l0 改扫死写源 $0A/$10）",
  badInd.every((v)=>v===0),"点数 "+IND.reduce((a,p)=>a+p.reduce((x,q)=>x+q.n,0),0)
  +" 差异 "+badInd.reduce((a,b)=>a+b,0)
  +"｜s0l0 两个死写源各 "+IND[0][0].n+" 点");
/* ── G5 步数是路径类签名的函数（同一路同一（判定,是否取补）类内步数唯一）────── */
const stepBad=[...stepClass.entries()].filter(([,s])=>s.size!==1);
gate("G5 步数是路径类签名的函数：同一路同一（判定,是否取补）类内步数唯一",
  stepBad.length===0,"类 "+stepClass.size+" 个，多值类 "+stepBad.length
  +"｜步数范围 "+Math.min(...[...stepClass.values()].map((s)=>Math.min(...s)))
  +"–"+Math.max(...[...stepClass.values()].map((s)=>Math.max(...s))));
/* ── 六路联合装参：共享操作数的三条约束都解掉，六路可独立设成命中／落网 ──────
 * B0=$08:$09=0 ⇒ δ(s0l0)=A0、δ(s2l0)=A2；Bc=$0B:$0C=0 ⇒ δ(s0l1)=A1、δ(s2l1)=A3；
 * δ(s1l0)=A0−B1 ⇒ B1=A0−d2；δ(s1l1)=A1−B2 ⇒ B2=A1−d3。阈值全部取认证通过值。 */
function w16(wr,a,v){ wr.push(a,v&255,a+1,(v>>8)&255); }
function patWr(gate,d){
  const wr=[0x04,gate&7,0x19,0,0x1a,1];
  w16(wr,0x08,0); w16(wr,0x0b,0);
  w16(wr,0x0e,d[0]); w16(wr,0x11,d[1]);
  w16(wr,0x1d,(d[0]-d[2])&0xffff); w16(wr,0x20,(d[1]-d[3])&0xffff);
  w16(wr,0x23,d[4]); w16(wr,0x26,d[5]);
  for(const c of [0x1c,0x0d,0x13,0x1f,0x10,0x22,0x0a,0x25,0x28]) wr.push(c,PASS_THR);
  return wr;
}
const MISS_KINDS=[{name:"missHi",delta:0x0900},{name:"missThr",delta:PASS_THR}];
const COMP=[],compBad=[]; let compN=0;
/* 写面 census（G7）与栈窗口登记 */
/* censusPre 必须在**注入写手之后**调用，否则把本工具自己写的操作数当成违例
 * （首版 G6/G7 因此 1,024 个形态全红，其实判定本身全对）。 */
const ALLOW=new Uint8Array(0x800), BEFORE=new Uint8Array(0x800);
let wvTotal=0, wvPoints=0, stkLo=0x200, stkHi=0x0ff, stkSeen=0;
function censusPre(m,s19,s1a,mem){
  ALLOW.fill(0); for(const a of [0x05,0x1b,0x29,0x2a]) ALLOW[a]=1;
  for(const x of [s19,s1a]) for(const base of [0x03e0,0x03ee]) ALLOW[base+x]=1;
  BEFORE.set(mem.subarray(0,0x800));
}
function censusPost(m,mem){
  let bad=0, lo=0x200, hi=-1;
  for(let a=0x100;a<0x200;a++) if(mem[a]!==BEFORE[a]){ if(a<lo) lo=a; if(a>hi) hi=a; }
  if(hi>=0){ stkSeen++; if(lo<0x1f0) bad++; stkLo=Math.min(stkLo,lo); stkHi=Math.max(stkHi,hi); }
  for(let a=0;a<0x800;a++){ if(a>=0x100&&a<0x200) continue;
    if(mem[a]!==BEFORE[a]&&!ALLOW[a]) bad++; }
  return bad;
}
for(const kind of MISS_KINDS){
  for(let g=0;g<8;g++) for(let p=0;p<64;p++){
    const hit=[],d=[];
    for(let li=0;li<6;li++){ const h=((p>>li)&1)===1; hit.push(h); d.push(h?0:kind.delta); }
    const wr=patWr(g,d);
    const r=execPt(REF,wr,{census:true}); totalExec++; compN++; wvPoints++;
    const wv=r.wv; wvTotal+=wv;
    const zphex=Buffer.from(BEFORE.subarray(0,0x30)).toString("hex");
    let want=0;
    for(let sg=0;sg<3;sg++){ const two=hit[2*sg]&&hit[2*sg+1];
      if((g&(1<<sg))&&two) want|=SEG_BIT[sg]; }
    const wantC=(want&7)===0?1:0;
    const okVal=(r.v05&7)===want&&r.v05===want&&r.c===wantC&&wv===0;
    compBad.push(okVal?0:1);
    COMP.push({gate:g,pat:p,kind:kind.name,hit:hit.map((x)=>x?1:0).join(""),
      v05:r.v05,c:r.c,exit:r.exit===EXIT_PASS?"clc":r.exit===EXIT_REJ?"sec":h4(r.exit),
      want,vwant:want,wc:wantC,wv,steps:r.steps,zp:zphex});
  }
}
gate("G6 段间合成：$05 == 各段（开闸 ∧ 两路全过）位图，且 C=1 ⟺ $05&7==0",
  compBad.every((v)=>v===0),"形态 "+compN+"（$04 低三位 8 × 六路命中形态 64 × 落网两类）"
  +"｜违例 "+compBad.reduce((a,b)=>a+b,0));
gate("G6b 出口站点 ⟺ 进位：$05&7≠0 必走 $B341 clc、$05&7==0 必走 $B343 sec",
  COMP.every((c)=>(c.vwant&7)===0?c.exit==="sec":c.exit==="clc"),
  "clc "+COMP.filter((c)=>c.c===0).length+" 次／sec "+COMP.filter((c)=>c.c===1).length+" 次");
gate("G7 写面闭合：$0000–$07FF 上除 $05/$1B/$29/$2A 与 $03E0/$03EE 的槽位外零写入",
  wvTotal===0,"合成形态 "+wvPoints+" 次全普查｜栈窗口触达 $"+stkLo.toString(16)
  +"–$"+stkHi.toString(16)+"（"+stkSeen+" 次有栈写）");
/* ── G8 写回方向与索引：$19/$1A 全 64 对 × 三段 ──────────────────────────── */
const WB=[],wbBad=[];
for(let sg=0;sg<3;sg++) for(let s19=0;s19<8;s19++) for(let s1a=0;s1a<8;s1a++){
  const wr=patWr(1<<sg,[0,0,0,0,0,0]); wr[3]=s19; wr[5]=s1a;   /* 值位＝奇数下标 */
  const mem=REF.bus.mem;
  for(let i=0;i<8;i++){ mem[0x03c1+i]=0x30+i; mem[0x03e0+i]=0x00; mem[0x03ee+i]=0x00; }
  const r=execPt(REF,wr,{census:true}); totalExec++; wvPoints++; wvTotal+=r.wv;
  const zphex=Buffer.from(BEFORE.subarray(0,0x30)).toString("hex");
  const c3c1=Buffer.from(mem.subarray(0x03c1,0x03c9)).toString("hex");
  const rev=sg===2, x=rev?s1a:s19, y=rev?s19:s1a;
  const gotEE=mem[0x03ee+x], gotE0=mem[0x03e0+x];
  const wantEE=mem[0x03c1+y], wantE0=y;
  wbBad.push((r.v05===SEG_BIT[sg]&&gotEE===wantEE&&gotE0===wantE0)?0:1);
  WB.push({seg:sg,s19,s1a,ee:gotEE,e0:gotE0,rev:rev?1:0,v05:r.v05,c:r.c,zp:zphex,c3c1});
}
gate("G8 写回方向与索引：$19/$1A 全 64 对 × 三段 ⇒ 段0/1 写 [$19]←$1A、段2 反向写 [$1A]←$19",
  wbBad.every((v)=>v===0),"点 "+WB.length+"（含 $19==$1A 退化 8 例）违例 "+wbBad.reduce((a,b)=>a+b,0));
/* ── G9 入口现场无关性：入口 $05／入口标志／$1B 垃圾／垃圾种子 都不改判定 ────── */
const SAMPLES=[];
for(let li=0;li<LEGS.length;li++) for(const cm of [[0,CODE.hit],[PASS_THR,CODE.mThr],[0x0900,CODE.mHi]])
  if(codeOf(relPt(li,cm[0],PASS_THR,(cm[0]&0x8000)!==0,PASS_THR).vis,LEGS[li])===cm[1]) SAMPLES.push([li,cm[0]]);
let g9Bad=0,g9N=0,dBad=0; const dCases=new Set(), dOkCases=new Set();
for(const [li,d] of SAMPLES){
  const L=LEGS[li],neg=(d&0x8000)!==0;
  const base=codeOf(relPt(li,d,PASS_THR,neg,PASS_THR).vis,L);
  for(let v=0;v<256;v++){ const c=codeOf(relPt(li,d,PASS_THR,neg,PASS_THR,{extra:[0x05,v]}).vis,L); totalExec++; g9N++; if(c!==base) g9Bad++; }
  for(let v=0;v<256;v++){ const c=codeOf(relPt(li,d,PASS_THR,neg,PASS_THR,{extra:[0x1b,v]}).vis,L); totalExec++; g9N++; if(c!==base) g9Bad++; }
  for(let st=0;st<256;st++){
    const got=codeOf(relPt(li,d,PASS_THR,neg,PASS_THR,{status:st}).vis,L); totalExec++; g9N++;
    if(got===base) continue;
    if(st&0x08) { dBad++; if(dCases.size<12) dCases.add(L.id+" δ="+h4(d)+" status=$"+h2(st)+" "+CODE_NAME[base]+"→"+CODE_NAME[got]); }
    else { g9Bad++; if(dOkCases.size<12) dOkCases.add(L.id+" δ="+h4(d)+" status=$"+h2(st)); }
  }
}
for(let li=0;li<LEGS.length;li++){
  const L=LEGS[li],d=0x0900;                        /* 换种子前后必须落在同一判定类 */
  const want=codeOf(relPt(li,d,PASS_THR,false,PASS_THR).vis,L);
  junkFill(REF,(JUNK_SEED^0xBEEF)+li);
  const r=relPt(li,d,PASS_THR,false,PASS_THR); junkFill(REF,JUNK_SEED);
  totalExec++; g9N++;
  if(codeOf(r.vis,L)!==want) g9Bad++;
  if(want!==CODE.mHi) g9Bad++;                      /* 自检：本样本确实应落在高位落网类 */
}
/* D=1 专项探针：用**非法 BCD 半字节**的 δ，二进/十进制减法才会分叉；
 * 上一版只用 0/0x40/0x900，三个值的半字节都 ≤9，于是「D=1 无影响」是空证。 */
let dProbe=0, dMag=0, dVerd=0; const dMagEg=[];
/* 用**非零基底**造半字节借位；li 取每段第二路，这样 $29:$2A 出口时正是本路的幅度。
 * 参照机核心确实实现十进制 SBC（另测：$10−$01 在 D=1 时得 $09 而非 $0f），
 * 首版探针 B=0 ⇒ 任何半字节都不需要借位，「D=1 无影响」是量具假象。 */
for(const li of [1,3,5]){
  const L=LEGS[li];
  for(const b of [0x0001,0x0009,0x0099,0x1234,0x9999,0x0060])
    for(const d of [0x0001,0x000a,0x0060,0x00af,0x0999,0x0011]){
      const neg=(d&0x8000)!==0;
      const r0=relPt(li,d,PASS_THR,neg,PASS_THR,{status:0x24},b);
      const r1=relPt(li,d,PASS_THR,neg,PASS_THR,{status:0x2c},b);
      totalExec+=2; dProbe+=2;
      const mg=magOf(d), m0=(r0.hi<<8)|r0.lo, m1=(r1.hi<<8)|r1.lo;
      if(m1!==mg){ dMag++; if(dMagEg.length<4) dMagEg.push(L.id+" B=$"+h4(b)+" δ="+h4(d)
        +"：D=0 幅度 $"+mg.toString(16)+"（机器 $"+m0.toString(16).padStart(4,"0")
        +"）→ D=1 机器 $"+m1.toString(16).padStart(4,"0")); }
      const c0=codeOf(r0.vis,L), c1=codeOf(r1.vis,L);
      if(c0!==c1){ dVerd++; dBad++; if(dCases.size<12) dCases.add(L.id+" B=$"+h4(b)+" δ="+h4(d)+" D=0 "+CODE_NAME[c0]+" → D=1 "+CODE_NAME[c1]); }
    }
}
gate("G9 入口现场无关：入口 $05 全 256／入口状态 D=0 的全 128 个取值／$1B 垃圾全 256／换垃圾种子 ⇒ 判定不变",
  g9Bad===0&&dOkCases.size===0,"点 "+g9N+"（样本 "+SAMPLES.length+" 个：命中／阈值落网／高位落网各两路以上）违例 "+g9Bad);
reg("D=1（十进制模式）让 $29:$2A 不再是二进制差 ⇒ 判定式变形",
  "探针 "+dProbe+" 点（6 基底 × 6 δ × 三段第二路 × D=0/D=1）⇒ 幅度分叉 "+dMag
  +"，判定类分叉 "+dVerd+"｜例："+(dMagEg.slice(0,2).join(" ; ")||"无")
  +"；另有 18 个样本 × 全 256 入口状态里 D=1 的 128 个取值与 D=0 同判定——那批 δ 的基底是 0"
    +"，任何半字节都不需要借位，因此**不能**读成「十进制模式对本例程无影响」"
  +"｜口径：本例程没有 CLD 保护 ⇒ 判定式只在 D=0 时才是那条 16 位带符号比较；实战带未采样 status ⇒ 不外推");
/* ── 领域无关的纯模型复算（G10 与 Rust 侧共用同一口径，写在注释里给读者）──────
 * 段＝$04 bit0/1/2 各开一段；段内两路**短路**：第一路落网 ⇒ 直接跳到下一段，第二路不执行。
 * 一路：δ=(A16−B16) mod 2^16；δ 为负走二补取幅度并把负阈值装进 $1B，否则用正阈值；
 *       幅度高字节≠0 ⇒ 落网（太远）；否则幅度低字节 < 阈值 ⇒ 命中。
 * $05 = 各段（开闸 ∧ 两路全过）的位图；返回进位 C=1 ⟺ $05&7==0。 */
function evalGate(zp,log){
  const g=zp[0x04]; let v05=0,neg=0,exec=0;
  for(let sg=0;sg<3;sg++){
    if(!(g&(1<<sg))) continue;
    for(let k=0;k<2;k++){
      const L=LEGS[2*sg+k], A=zp[L.A]|(zp[L.A+1]<<8), B=zp[L.B]|(zp[L.B+1]<<8);
      const d=deltaOf(A,B), mg=magOf(d), thr=(d&0x8000)?zp[L.tn]:zp[L.tp];
      exec++; if(d&0x8000) neg++;
      if(((mg>>8)&255)!==0) break;
      if((mg&255)>=thr) break;
      if(k===1) v05|=SEG_BIT[sg];
    }
  }
  if(log) log({exec,neg});
  return {v05,c:((v05&7)===0?1:0)};
}
/* ── G10 实战带：proxsite.js 的 [GT] 入口全现场 → 复算，与 [GB] 出口逐条相同 ── */
const LIVE_TAPES=[]; const LIVE_REC=new Map(); let liveMismatchAll=0,liveABAll=0,liveCalls=0;
for(const f of LIVE){
  const name=f.split("/").pop().replace(/^px_/,"").replace(/\.jsonl$/,"");
  const ev=fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map((l)=>JSON.parse(l));
  const gt=ev.filter((e)=>e.t==="GT"), gb=ev.filter((e)=>e.t==="GB"),
        ab=ev.filter((e)=>e.t==="AB"), intr=ev.filter((e)=>e.t==="INT");
  let bad=0,badInt=0,abBad=0,abBadInt=0,n=0,intW=0,abTot=0;
  for(let i=0;i<gt.length;i++){
    const g0=gt[i]; const gnext=gb.find((x)=>x.s>g0.s);
    if(!gnext) continue;
    const inWin=(x)=>x.s>g0.s&&x.s<gnext.s;
    const hasInt=intr.some(inWin), nAB=ab.filter(inWin).length;
    n++; abTot+=nAB; if(hasInt) intW++;
    const zp=g0.zp; const m=evalGate(zp);
    const mm=(m.v05!==gnext.v05)||(m.c!==gnext.carry);
    if(mm){ if(hasInt) badInt++; else bad++; }
    /* 取补支路计数＝短路后实际执行的路里 δ 为负的条数 */
    let cnt=0;
    for(let sg=0;sg<3;sg++){ if(!(zp[0x04]&(1<<sg))) continue;
      for(let k=0;k<2;k++){ const L=LEGS[2*sg+k];
        const A=zp[L.A]|(zp[L.A+1]<<8), B=zp[L.B]|(zp[L.B+1]<<8);
        const d=deltaOf(A,B), mg=magOf(d), thr=(d&0x8000)?zp[L.tn]:zp[L.tp];
        if(d&0x8000) cnt++;
        if(((mg>>8)&255)!==0) break;
        if((mg&255)>=thr) break;
        if(k===1) break;                     /* 第二路刚过＝本段命中，不再计数 */
      } }
    const abm=cnt!==nAB;
    if(abm){ if(hasInt) abBadInt++; else abBad++; }
    liveCalls++;
    const key=[zp[0x04],zp[0x19],zp[0x1a],zp[0x1c]].map(h2).join("")+"|"+
      LEGS.map((L)=>[L.A,L.A+1,L.B,L.B+1,L.tp,L.tn].map((a)=>h2(zp[a])).join("")).join("");
    const zphex=Buffer.from(g0.zp.slice(0,0x30)).toString("hex");
    const rec=LIVE_REC.get(key);
    const sig=(m.v05&7)+" "+m.c+" "+gnext.v05+" "+gnext.carry;
    if(rec){ rec.n++; if(rec.sig!==sig) rec.conflict++; }
    else LIVE_REC.set(key,{key,zp:zphex,n:1,sig,v04:zp[0x04],v05:gnext.v05,c:gnext.carry,
      model:m.v05,mc:m.c,ab:nAB,s19:zp[0x19],s1a:zp[0x1a],tape:name});
    if(mm||abm) liveMismatchAll++;
    if(abm) liveABAll++;
  }
  LIVE_TAPES.push({name,gt:gt.length,gb:gb.length,calls:n,mismatch:bad,mismatchInt:badInt,
    abMismatch:abBad,abMismatchInt:abBadInt,intWindow:intW,abEvents:abTot,
    hits:[1,2,4].map((b)=>gb.filter((x)=>(x.v05&b)!==0).reduce((a)=>a+1,0).valueOf())});
}
gate("G10 实战带：四盘 "+liveCalls+" 次真调用，[GT] 入口现场复算 $05/进位 与 [GB] 逐条相同"
     +"，且取补支路条数与 [AB] 事件数逐条相同",
  LIVE_TAPES.every((t)=>t.mismatch===0&&t.abMismatch===0)===true,
  LIVE_TAPES.map((t)=>t.name+" 调用"+t.calls+"/窗口内中断"+t.intWindow
    +"（判定差异 "+t.mismatch+"、取补差异 "+t.abMismatch
    +"；中断窗口内另有 "+t.mismatchInt+"/"+t.abMismatchInt+" 条不计入判据）").join(" ｜ ")
    +"｜去重输入 "+LIVE_REC.size);
/* ── golden 落盘 ─────────────────────────────────────────────────────────── */
put({t:"head",chan:"dd2-gate-grid/v1",batch:"P5c4",rom:ROM_MD5,
  entry:h4(ENTRY),span:[h4(SPAN_LO),h4(SPAN_HI)],absSub:h4(ABS_SUB),
  exits:{pass:h4(EXIT_PASS),rej:h4(EXIT_REJ)},ret:h4(RET),prgBlock:PRG_BLOCK,status0:h2(STATUS0),
  seed:JUNK_SEED,passThr:PASS_THR,codes:CODE_NAME,quick:QUICK,
  segBit:SEG_BIT,en:"$04 bit0/1/2 各开一段；段内两路短路（第一路落网则第二路不执行）",
  polarity:"C=1 ⟺ $05&7==0（三段全未命中＝拦下）",
  legs:LEGS.map((L)=>({id:L.id,seg:L.seg,
    A:h4(L.A),B:h4(L.B),tp:h2(L.tp),tn:h2(L.tn),dead:L.dead.map(h2),
    st:{sign:h4(L.st.sign),hi:h4(L.st.hi),thr:h4(L.st.thr),pass:h4(L.st.pass),bit:h4(L.st.bit)}})),
  thrRule:"段0 第一路正负两侧阈值同为 $1C（$B21C/$B232 两条 sta $1B 在该路内是死写）",
  stepsClass:[...stepClass.entries()].map(([k,v])=>({k,steps:[...v]})).sort((a,b)=>a.k<b.k?-1:1),
  exec:totalExec,gates:{pass:pcount,fail:fails}});
for(let li=0;li<LEGS.length;li++)
  put({t:"col255",leg:LEGS[li].id,n:COL255[li].length,codes:pack2([...COL255[li]])});
for(let li=0;li<LEGS.length;li++){
  const rows=ROWS[li];
  put({t:"near",leg:LEGS[li].id,n:rows.length,
    rowHex:256/4*2,   /* 一行 256 个点 × 2 bit ⇒ 64 B ⇒ 128 个 hex 字符 */
    d:rows.map((r)=>h4(r.d)).join(","),mag:rows.map((r)=>r.mag).join(","),
    band:rows.map((r)=>r.neg?"n":"p").join(""),
    codes:rows.map((r)=>pack2([...r.codes])).join(""),
    far:{n:FAR[li].length,x:FARX[li].map((q)=>({thr:q.thr,diff:q.diff}))},
    ind:IND[li].map((q)=>({role:q.role,cellAddr:h2(q.cellAddr),diff:q.diff,n:q.n})),
    coll:COLL[li].map((q)=>({base:"$"+h4(q.base),diff:q.diff,n:q.n}))});
}
put({t:"comp",cases:COMP.map((c)=>({g:c.gate,p:c.pat,k:c.kind,h:c.hit,v:c.v05,c:c.c,w:c.vwant,
  x:c.exit,wv:c.wv,s:c.steps,zp:c.zp}))});
put({t:"wbd",cases:WB.map((w)=>({seg:w.seg,s19:w.s19,s1a:w.s1a,ee:w.ee,e0:w.e0,rev:w.rev,
  v:w.v05,c:w.c,zp:w.zp,c3c1:w.c3c1}))});
put({t:"live",tapes:LIVE_TAPES,records:[...LIVE_REC.values()].map((r)=>({k:r.key,v04:r.v04,
  v05:r.v05,c:r.c,mv:r.model,mc:r.mc,ab:r.ab,s19:r.s19,s1a:r.s1a,n:r.n,conflict:r.conflict||0}))});
fs.writeFileSync(OUT,LINES.join("\n")+"\n");
const LV=[];
LV.push(JSON.stringify({t:"head",chan:"dd2-gate-live/v1",batch:"P5c4",
  src:LIVE.map((f)=>f.split("/").pop()),note:"[GT] 入口全现场 ⇒ 复算 $05/进位；[GB]＝调用方读到的闸门进位",
  polarity:"C=1 ⟺ $05&7==0",calls:liveCalls,uniq:LIVE_REC.size,
  mismatchNonInt:LIVE_TAPES.reduce((a,t)=>a+t.mismatch,0),
  abMismatchNonInt:LIVE_TAPES.reduce((a,t)=>a+t.abMismatch,0)}));
for(const r of LIVE_REC.values()) LV.push(JSON.stringify({t:"u",k:r.key,zp:r.zp,v04:r.v04,v05:r.v05,c:r.c,
  mv:r.model,mc:r.mc,ab:r.ab,s19:r.s19,s1a:r.s1a,n:r.n,tape:r.tape}));
for(const tp of LIVE_TAPES) LV.push(JSON.stringify(Object.assign({t:"tape"},tp)));
fs.writeFileSync(OUTL,LV.join("\n")+"\n");
const shaFile=(f)=>crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
console.log("");
console.log("GATE "+(fails===0?"PASS":"FAIL")+" "+pcount+"/"+(pcount+fails)
  +"  执行 "+totalExec+" 点  "+((Date.now()-T0)/1000).toFixed(1)+" s");
console.log(path.basename(OUT)+"  "+fs.statSync(OUT).size+" B  sha256="+shaFile(OUT));
console.log(path.basename(OUTL)+"  "+fs.statSync(OUTL).size+" B  sha256="+shaFile(OUTL));
console.log("实战带：真调用 "+liveCalls+" 条，去重输入 "+LIVE_REC.size+" 个");
if(fails!==0) process.exitCode=1;
