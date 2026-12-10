"use strict";
/* P5c10 · dd2-postgate-grid/v1 生成器：把使能闸门 $B14B 的**下游两站**——在场否决
 * hit_target_gate 之后立刻执行的 slot_presence_mask_apply（ph$0ad9b–ph$0adc5）与装载臂
 * dual_slot_emit_stage（ph$0adc6–ph$0ae20）——在真 6502 解释器上逐点执行，产出机器级 golden。
 *
 * 与 P5c1–P5c9 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 * ph$0ad9b／ph$0adc6 都在 8KB block 5 ⇒ prg[0]=4、prg[1]=5；逻辑址＝phys（不换位）。
 *
 * 为什么值得单独一条通道（两条已登记的空白）：
 *  ① P5b34 §6.3「在场掩码在 advL4 无反例、2p/p12 各 8 次 ⇒ 需要覆盖其触发条件的观测带」——
 *     本批在 advL4 重跑采集器仍是 **腿执行 0/0**（[PE]=302 次入口，SM1/SM2 全 0），
 *     即这条否决腿在实战带里几乎从不开合，它的判据此前只有静态字节证据。
 *  ② P5b33 §8.8「idiom 头注写 $11=己方槽／$12=对方槽，与本批 [E1] 的字节口径不一致」——
 *     两臂把**哪一个槽**的三连装进 $0E..$10、$11/$12 又按什么顺序装，此前只有反汇编阅读。
 *  另外 idiom 头注（entities.js:228 slot_presence_mask_apply.doc）写「唯 $19>$01 才做」，
 *  字节方向恰好相反（bcc 于 lda #$01/cmp $19 之后，C=1 ⟺ $19≤1 ⇒ 掩蔽只发生在 $19≤1）。
 *  本批不据此改 idiom 文件，只把它做成**机器证人闸门**（G3）：$19 全 256 扫，掩蔽与否由机器给。
 *
 * 例程形状（逐字节反汇编 tools/disph.js 0ad9b 0ae21；NODES_P／NODES_S 与之逐条对应）：
 *   $AD9B lda #$01 / cmp $19 / bcc $ADB0            腿1 侧号门：$19≤1 才往下走
 *   $ADA1 ldx $19 / lda $03cc,X / cmp #$ff / beq $ADB0   腿1 哨兵门：单元==$FF 跳过
 *   $ADAA lda $04 / and #$94 / sta $04              腿1 写站
 *   $ADB0 lda #$01 / cmp $1a / bcc $ADC5            腿2 侧号门
 *   $ADB6 …同构… beq $ADC5                          腿2 哨兵门
 *   $ADBF lda $04 / and #$62 / sta $04              腿2 写站（读的是腿1 刚写过的那个字节）
 *   $ADC5 rts                                       唯一出口
 *   ⇒ 两条腿都执行时出口 $04 = 入口 & $94 & $62 = **0**（$94&$62==0，湮灭律）
 *   $ADC6 ldx $19 / $43,X→$23 / $0063,X→$24 / $030F,X→$25   头部甲：槽 $19 三连
 *   $ADD6 ldx $1a / $43,X→$26 / $0063,X→$27 / $030F,X→$28   头部乙：槽 $1A 三连
 *   $ADE6 lda $05 / and #$02 / beq $AE03            臂1 门（bit1）
 *   $ADEC $26→$0E $27→$0F $28→$10 $19→$11 $1A→$12 / jsr $AE21   臂1＝**读乙组三连**、$11←$19
 *   $AE03 lda $05 / and #$04 / beq $AE20            臂2 门（bit2）
 *   $AE09 $23→$0E $24→$0F $25→$10 $1A→$11 $19→$12 / jsr $AE21   臂2＝读甲组三连、$11←$1A
 *   $AE20 rts                                       两臂皆不走时的出口
 *   ⇒ 三种边界：臂1 jsr／臂2 jsr／RTS。本通道口径＝**首次离开 span**；callee（$AE21 记录行
 *     解释器）返回之后走第二条臂属于下一段，留给后续批次，不在本 golden 内。
 *
 * 分层证法见 LAYERS 注释；机器 ⟺ 模型的逐点比较量＝出口类别／步数／写面／**全部目的单元**，
 * 路径层另存节点访问串。模型不是 CPU：每个节点＝一个控制流决策，act 里一句一个内存决策，
 * 但**读写顺序与指令序一致**（写后读别名因此进入模型，而不是被当失配）。
 *
 * 不判定登记（既不记通过也不记反例）：$19/$1A>7 的槽号在实战带内不存在（扫描环只有 7 槽），
 * 本通道证「给定输入机器怎么写」，不证「哪些输入真能出现」（可达性属 P5b33/P5b34 取证带）；
 * callee（$AE21 及其后的记录行解释器）不在本通道视野；臂1 走 jsr 出口后走不走臂2 不判。
 *
 * 没有 --quick：减层会换 golden，宁可慢，不给读数者一份名不副实的「主盘」。
 * 用法: node tools/postgate_grid.js
 *          [--out tapes/dd2_postgate_grid_v1.jsonl]
 *          [--live /tmp/p5c10/pg_advl4.jsonl,...] [--live-out tapes/dd2_postgate_live_v1.jsonl] */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const T0=Date.now();
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LIST=(n)=>{const i=argv.indexOf(n);return i>=0?argv[i+1].split(",").filter(Boolean):[];};
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const PRG=romBuf.subarray(16);
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed0b, STEP_BUDGET=200;
/* 现场窗口：零页＋镜像（$43,X 回绕落 $00–$FF、$0063,X 绝对变址最远 $0162）与 $0300–$04FF
 * （$030F,X 最远 $040E、$03CC,X 最远 $04CB）。栈在 $0100–$01FF，写面判据单独排除。*/
const LO_LO=0x0000, LO_N=0x200, HI_LO=0x0300, HI_N=0x200;
const STACK=[0x0100,0x0200];
const OUT=arg("--out",path.join(W,"tapes/dd2_postgate_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_postgate_live_v1.jsonl"));
const LIVE=LIST("--live");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex5=(n)=>"ph$"+hex(n,5);
/* ── 指令表（与解释器同源：core/cpu/mos6502.js 的 SPEC）─────────────────────── */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
const MN=SPEC.map((e)=>e.slice(0,e.indexOf(",")));
const MD=SPEC.map((e)=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BRset=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
function disasm(lo,hi){ const ins=new Map(); let pc=lo;
  while(pc<hi){ const op=PRG[pc], mn=MN[op]||"???", md=MD[op]||"m", len=LEN[md]||1;
    if(mn==="???") throw new Error("$"+pc.toString(16)+" 解码失败 op="+op.toString(16));
    let tgt=null;
    if(md==="r") tgt=pc+2+((PRG[pc+1]^0x80)-0x80);
    else if(md==="a") tgt=(PRG[pc+2]<<8)|PRG[pc+1];
    ins.set(pc,{mn,md,len,tgt}); pc+=len; }
  if(pc!==hi) throw new Error("span 尾对齐失败：线性反汇编走到 $"+pc.toString(16)+" ≠ $"+hi.toString(16));
  return ins; }
/* ── 两条例程的常量 ─────────────────────────────────────────────────────────── */
const S_CELLS=[0x0e,0x0f,0x10,0x11,0x12,0x23,0x24,0x25,0x26,0x27,0x28];
const P_DEF={id:"presence",name:"slot_presence_mask_apply",entry:0xad9b,lo:0xad9b,hi:0xadc6,
  cells:[0x04],exitPc:{rts:0xadc5},
  cellNote:"写面只 $04",
  codeOf:(o)=>CLS_P[o.cls]+hex(o.steps)+hex(o.cells[0])};
const S_DEF={id:"stage",name:"dual_slot_emit_stage",entry:0xadc6,lo:0xadc6,hi:0xae21,
  cells:S_CELLS,exitPc:{arm1:0xae00,arm2:0xae1d,rts:0xae20},
  cellNote:"写面 ⊆ $0E–$12 ∪ $23–$28（jsr 的两次栈写单列排除）",
  codeOf:(o)=>CLS_S[o.cls]+hex(o.steps)+o.cells.map((v)=>hex(v)).join("")};
const CLS_P={rts:"0"}, CLS_S={arm1:"0",arm2:"1",rts:"2"};
const CLSP_NAME=["rts"], CLSS_NAME=["arm1-jsr","arm2-jsr","rts"];
/* ── 现场 ⇒ 内存 ────────────────────────────────────────────────────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
const CTX=(o)=>Object.assign({v04:0x00,v05:0x00,s19:0,s1a:1,cell19:null,cell1a:null,
  zpPat:false,w3Pat:false,extra:null,fill:null,lo:null,hi:null,junk:JUNK_SEED,status:undefined},o);
/* 写序固定：填窗（垃圾／恒等样式）→ 外部窗口（实战带现场）→ extra 证人 → 两个 $03CC 读点 → 标量。
 * $03CC 读点必须在槽号写完之后种（址＝$03CC＋槽号，槽号本身是输入）。*/
let pointTag=0;
function applyCtx(m,ctx){
  const mem=m.bus.mem;
  const fillWin=(lo,n)=>{ for(let i=0;i<n;i++){ const a=lo+i;
      if(ctx.lo&&a>=LO_LO&&a<LO_LO+LO_N){ mem[a]=ctx.lo[a-LO_LO]; continue; }
      if(ctx.hi&&a>=HI_LO&&a<HI_LO+HI_N){ mem[a]=ctx.hi[a-HI_LO]; continue; }
      if(ctx.zpPat||ctx.w3Pat) mem[a]=a&0xff;
      else if(ctx.fill!==null&&ctx.fill!==undefined) mem[a]=ctx.fill;
      /* 本批自我纠错⑤：垃圾流必须**每个点都从种子重新起流**。首版把生成器缓存在机器上、
       * 只在种子变化时重播种子，于是同一个种子的第 n 个点填的是流的第 n 段——现场依赖于
       * 「此前跑过多少个点」，逐点重放（读者按 golden 复现现场、Rust 侧独立判定）就不可能成立。*/
      else if(ctx.junk!==null&&ctx.junk!==undefined){
        if(!m.__rnd||m.__rndSeed!==ctx.junk||m.__rndPoint!==pointTag){
          m.__rnd=mulberry32(ctx.junk); m.__rndSeed=ctx.junk; m.__rndPoint=pointTag; }
        mem[a]=(m.__rnd()*256)|0; } } };
  fillWin(LO_LO,LO_N); fillWin(HI_LO,HI_N);
  if(ctx.extra) for(let i=0;i<ctx.extra.length;i+=2) mem[ctx.extra[i]&0xffff]=ctx.extra[i+1];
  if(ctx.cell19!==null) mem[(0x03cc+ctx.s19)&0xffff]=ctx.cell19;
  if(ctx.cell1a!==null) mem[(0x03cc+ctx.s1a)&0xffff]=ctx.cell1a;
  mem[0x04]=ctx.v04; mem[0x05]=ctx.v05; mem[0x19]=ctx.s19; mem[0x1a]=ctx.s1a;
  const eff={lo:new Uint8Array(LO_N),hi:new Uint8Array(HI_N)};
  for(let i=0;i<LO_N;i++) eff.lo[i]=mem[LO_LO+i];
  for(let i=0;i<HI_N;i++) eff.hi[i]=mem[HI_LO+i];
  eff.v04=mem[0x04]; eff.v05=mem[0x05]; eff.s19=mem[0x19]; eff.s1a=mem[0x1a];
  return eff;
}
const MACH=newMachine();
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK;
  m.mmc3.reloadPrg(); return m; }
/* ── 模型：一句一个内存决策，读写顺序与指令序一致 ──────────────────────────── */
function modelMem(eff){ const lo=Uint8Array.from(eff.lo), hi=Uint8Array.from(eff.hi); const w=new Set();
  const rd=(a)=>{ a&=0xffff;
    if(a<LO_N) return lo[a];
    if(a>=HI_LO&&a<HI_LO+HI_N) return hi[a-HI_LO];
    throw new Error("模型读到窗口外 $"+a.toString(16)); };
  const wr=(a,v)=>{ a&=0xffff;
    if(a<LO_N){ if(lo[a]!==v) w.add(a); lo[a]=v; return; }
    if(a>=HI_LO&&a<HI_LO+HI_N){ if(hi[a-HI_LO]!==v) w.add(a); hi[a-HI_LO]=v; return; }
    throw new Error("模型写到窗口外 $"+a.toString(16)); };
  return {lo,hi,rd,wr,w}; }
const NBR="br", NSEQ="seq", NJSR="jsr", NRTS="rts";
/* 节点表：n＝run 内指令条数；act＝该节点的内存决策序列（与指令序一一对应）*/
const NODES_P=[
 {a:0xad9b,n:3,kind:NBR,mn:"bcc",taken:0xadb0,next:0xada1,
  test:(s)=>s.rd(0x19)>1,why:"腿1 侧号门 lda #$01/cmp $19：bcc taken ⟺ 1<$19 ⇒ $19≤1 才往下走"},
 {a:0xada1,n:4,kind:NBR,mn:"beq",taken:0xadb0,next:0xadaa,
  test:(s)=>s.rd((0x03cc+s.rd(0x19))&0xffff)===0xff,why:"腿1 哨兵门 $03CC[$19]==#$FF 跳过"},
 {a:0xadaa,n:3,kind:NSEQ,next:0xadb0,act:(s)=>{ s.wr(0x04,s.rd(0x04)&0x94); },why:"腿1 写站 $04 &= #$94"},
 {a:0xadb0,n:3,kind:NBR,mn:"bcc",taken:0xadc5,next:0xadb6,
  test:(s)=>s.rd(0x1a)>1,why:"腿2 侧号门（同构）"},
 {a:0xadb6,n:4,kind:NBR,mn:"beq",taken:0xadc5,next:0xadbf,
  test:(s)=>s.rd((0x03cc+s.rd(0x1a))&0xffff)===0xff,why:"腿2 哨兵门 $03CC[$1A]==#$FF 跳过"},
 {a:0xadbf,n:3,kind:NSEQ,next:0xadc5,act:(s)=>{ s.wr(0x04,s.rd(0x04)&0x62); },
  why:"腿2 写站 $04 &= #$62（读的是腿1 刚写回的那个字节）"},
 {a:0xadc5,n:1,kind:NRTS,cls:"rts"}];
const headAct=(slotCell,d0)=>(s)=>{ const X=s.rd(slotCell);
  s.wr(d0+0,s.rd((0x43+X)&0xff)); s.wr(d0+1,s.rd((0x0063+X)&0xffff)); s.wr(d0+2,s.rd((0x030f+X)&0xffff)); };
const armAct=(t)=>(s)=>{ s.wr(0x0e,s.rd(t[0])); s.wr(0x0f,s.rd(t[1])); s.wr(0x10,s.rd(t[2]));
  s.wr(0x11,s.rd(t[3])); s.wr(0x12,s.rd(t[4])); };
const NODES_S=[
 {a:0xadc6,n:7,kind:NSEQ,next:0xadd6,act:headAct(0x19,0x23),why:"头部甲：槽 $19 的 $43/$0063/$030F 三连 → $23:$25"},
 {a:0xadd6,n:7,kind:NSEQ,next:0xade6,act:headAct(0x1a,0x26),why:"头部乙：槽 $1A 三连 → $26:$28（$43,X 可回绕读回甲组刚写的单元）"},
 {a:0xade6,n:3,kind:NBR,mn:"beq",taken:0xae03,next:0xadec,
  test:(s)=>(s.rd(0x05)&0x02)===0,why:"臂1 门：$05 bit1 清 ⇒ 跳过臂1"},
 {a:0xadec,n:11,kind:NJSR,tgt:0xae21,cls:"arm1",act:armAct([0x26,0x27,0x28,0x19,0x1a]),
  why:"臂1：$26/$27/$28→$0E/$0F/$10，$19→$11，$1A→$12，jsr $AE21"},
 {a:0xae03,n:3,kind:NBR,mn:"beq",taken:0xae20,next:0xae09,
  test:(s)=>(s.rd(0x05)&0x04)===0,why:"臂2 门：$05 bit2 清 ⇒ 跳过臂2"},
 {a:0xae09,n:11,kind:NJSR,tgt:0xae21,cls:"arm2",act:armAct([0x23,0x24,0x25,0x1a,0x19]),
  why:"臂2：$23/$24/$25→$0E/$0F/$10，$1A→$11，$19→$12，jsr $AE21"},
 {a:0xae20,n:1,kind:NRTS,cls:"rts"}];
/* ── G0 结构自检：节点表 ⟺ 反汇编 ──────────────────────────────────────────── */
function g0(def,nodes,ins){
  const covered=new Map();
  for(const d of nodes){ let pc=d.a;
    for(let k=0;k<d.n;k++){ if(ins.has(pc)===false) return "$"+hex(pc,5)+" 不是 span 内指令起始址";
      covered.set(pc,(covered.get(pc)||0)+1); pc+=ins.get(pc).len; }
    let p=d.a; for(let k=0;k<d.n-1;k++) p+=ins.get(p).len;
    const t=ins.get(p);
    if(d.kind===NBR){
      if(t.mn!==d.mn) return "$"+hex(d.a,5)+" 终止应为 "+d.mn+" 实为 "+t.mn;
      if(d.taken!==t.tgt) return "$"+hex(d.a,5)+" taken 应为 $"+hex(t.tgt,5)+" 模型写 $"+hex(d.taken,5);
      if(d.next!==p+t.len) return "$"+hex(d.a,5)+" next 应为 $"+hex(p+t.len,5);
    } else if(d.kind===NJSR){
      if(t.mn!=="jsr"||t.tgt!==d.tgt) return "$"+hex(d.a,5)+" 应以 jsr $"+hex(d.tgt,5)+" 终止";
    } else if(d.kind===NRTS){
      if(t.mn!=="rts") return "$"+hex(d.a,5)+" 应以 rts 终止";
    } else {
      if(BRset.has(t.mn)||t.mn==="jmp"||t.mn==="rts"||t.mn==="jsr")
        return "$"+hex(d.a,5)+" 标成顺序段却以 "+t.mn+" 结束";
      if(d.next!==p+t.len) return "$"+hex(d.a,5)+" next 应为 $"+hex(p+t.len,5);
    } }
  let pc=def.lo, n=0;
  while(pc<def.hi){ if(covered.get(pc)!==1) return "$"+hex(pc,5)+" 覆盖次数="+covered.get(pc);
    pc+=ins.get(pc).len; n++; }
  if(covered.size!==n) return "节点表覆盖了 span 之外的指令址（"+covered.size+" ≠ "+n+"）";
  for(const d of nodes) for(const t of [d.taken,d.next])
    if(t!==undefined&&t!==null&&!nodes.some((e)=>e.a===t))
      return "$"+hex(d.a,5)+" 的转移目标 $"+hex(t,5)+" 不是节点起点";
  return {instrs:n,branches:nodes.filter((d)=>d.kind===NBR).length};
}
/* ── 参照机执行 ─────────────────────────────────────────────────────────────── */
if(!(PRG[0x0ad9b]===0xa9&&PRG[0x0ad9c]===0x01&&PRG[0x0ad9d]===0xc5&&PRG[0x0ad9e]===0x19))
  throw new Error("映射自检失败：$AD9B 不是 a9 01 c5 19（lda #$01 / cmp $19）");
if(!(PRG[0x0adc6]===0xa6&&PRG[0x0adc7]===0x19&&PRG[0x0adc8]===0xb5&&PRG[0x0adc9]===0x43))
  throw new Error("映射自检失败：$ADC6 不是 a6 19 b5 43（ldx $19 / lda $43,X）");
if(!(PRG[0x0ae20]===0x60)) throw new Error("映射自检失败：$AE20 不是 rts");
const INS_P=disasm(P_DEF.lo,P_DEF.hi), INS_S=disasm(S_DEF.lo,S_DEF.hi);
const G0P=g0(P_DEF,NODES_P,INS_P), G0S=g0(S_DEF,NODES_S,INS_S);
const NOD_P=new Map(NODES_P.map((d)=>[d.a,d])), NOD_S=new Map(NODES_S.map((d)=>[d.a,d]));
/* 静态归属自检：全 PRG 字面 jsr/jmp 目标＝这两条例程入口的站，逐站报**站点自身** 16KB 窗 */
function callSites(target){ const out=[];
  for(let i=0;i<PRG.length-2;i++){ const op=PRG[i];
    if(op!==0x20&&op!==0x4c) continue; const t=PRG[i+1]|(PRG[i+2]<<8);
    if(t!==target) continue;
    const winBase=i-(i&0x3fff), hostLog=winBase+(t&0x3fff);
    out.push({site:"ph$"+hex(i,5),mn:op===0x20?"jsr":"jmp",hostLog:"$"+hex(hostLog,4),
      sameWindow:(i&0x3fff)>=(0x8000&0x3fff)?null:null}); }
  return out; }
function execMachine(def,nodes,ins,m,ctx,opt){
  const o=opt||{}, mem=m.bus.mem, cpu=m.cpu;
  const eff=applyCtx(m,ctx);
  const snapLo=Uint8Array.from(mem.subarray(LO_LO,LO_LO+LO_N));
  const snapHi=Uint8Array.from(mem.subarray(HI_LO,HI_LO+HI_N));
  /* status 的来源优先级：ctx.status（层里逐点扫的无关性维度）→ opt.status → STATUS0。
   * 本批自我纠错④：首版只认 opt.status，于是 P-I/S-I 里写的 16 个 status **从未落到 CPU 上**，
   * 「status 无关性」那条判据是空的（判据自己失效而全绿，比反例更危险）。*/
  const st=(ctx.status!==undefined&&ctx.status!==null)?ctx.status
    :(o.status===undefined?STATUS0:o.status);
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=st;
  cpu.crashed=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;
  const b=m.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  cpu.pc=def.entry;
  const pcs=[]; let steps=0,prev=def.entry;
  for(;;){ const pc=cpu.pc;
    if(!(pc>=def.lo&&pc<def.hi)) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+hex(pc,5)+" crashed="+cpu.crashed);
    pcs.push(pc); cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
    if(steps>1) void prev; prev=pc;
  }
  const wface=[];
  for(let i=0;i<LO_N;i++){ const a=LO_LO+i;
    if(a>=STACK[0]&&a<STACK[1]) continue;
    if(mem[a]!==snapLo[i]) wface.push(a); }
  for(let i=0;i<HI_N;i++){ const a=HI_LO+i;
    if(mem[a]!==snapHi[i]) wface.push(a); }
  return {eff,steps,exit:prev,cells:def.cells.map((a)=>mem[a]),wface,pcs};
}
function execModel(def,nodes,eff){
  const s=modelMem(eff); let a=def.entry, steps=0, guard=0, cls=null; const visits=[];
  while(true){ const d=nodes.get(a);
    if(!d) throw new Error("模型落到非节点址 $"+hex(a,5));
    if(++guard>64) throw new Error("模型节点环路");
    steps+=d.n; visits.push(d.a);
    if(d.act) d.act(s);
    if(d.kind===NSEQ){ a=d.next; continue; }
    if(d.kind===NJSR){ cls=d.cls; break; }
    if(d.kind===NRTS){ cls=d.cls; break; }
    a=d.test(s)?d.taken:d.next; }
  const cells=[]; for(const c of def.cells) cells.push(c<LO_N?s.lo[c]:s.hi[c-HI_LO]);
  void visits;
  return {cls,steps,cells,wface:[...s.w].sort((x,y)=>x-y),visits};
}
const RUT={presence:{def:P_DEF,nodes:NODES_P,ins:INS_P,nod:NOD_P,g0:G0P},
           stage:{def:S_DEF,nodes:NODES_S,ins:INS_S,nod:NOD_S,g0:G0S}};
/* ── 对拍容器 ───────────────────────────────────────────────────────────────── */
let totalExec=0, gridExec=0;
const fails=[];
const MCOV={presence:new Set(),stage:new Set()};
const TRANS={presence:new Set(),stage:new Set()};
const CLSCOV={presence:{},stage:{}};
const ALIAS={presence:{readAfterWrite:0,wrap:0,sameSlot:0},stage:{readAfterWrite:0,wrap:0,sameSlot:0}};
const H={};
const WFACE={presence:new Set(),stage:new Set()};
const NIDX={presence:new Map(NODES_P.map((d,i)=>[d.a,i])),stage:new Map(NODES_S.map((d,i)=>[d.a,i]))};
let LIVE_RUN=false;
function one(ru,ctx,opt){
  const R=RUT[ru], o=opt||{};
  pointTag++;
  const mm=execMachine(R.def,R.nodes,R.ins,MACH,ctx,o);
  const md=execModel(R.def,R.nod,mm.eff);
  /* 实时带复用同一个 one()，但**不得**污染网格计数与覆盖集合：
   * 否则「带不带 --live 跑」会给出两份不同的网格 golden，golden 就依赖调用方式了。*/
  if(!LIVE_RUN){
    totalExec++; gridExec++;
    for(const pc of mm.pcs) MCOV[ru].add(pc);
    for(let i=1;i<mm.pcs.length;i++) TRANS[ru].add(mm.pcs[i-1]+">"+mm.pcs[i]);
    CLSCOV[ru][md.cls]=(CLSCOV[ru][md.cls]||0)+1;
    for(const a of mm.wface) if(!(a>=STACK[0]&&a<STACK[1])) WFACE[ru].add(a);
  }
  const bad=[];
  if(mm.exit!==R.def.exitPc[md.cls]) bad.push("exit");
  if(mm.steps!==md.steps) bad.push("steps");
  if(mm.cells.some((v,i)=>v!==md.cells[i])) bad.push("cells");
  const mw=mm.wface.join(","), dw=md.wface.join(",");
  if(mw!==dw) bad.push("wface");
  if(bad.length&&!LIVE_RUN&&fails.length<40) fails.push({ru,ctx:briefCtx(ctx),bad,m:R.def.codeOf(
    {cls:clsOfMachine(R,mm.exit),steps:mm.steps,cells:mm.cells}),d:R.def.codeOf(md)});
  return {m:mm,d:md,bad,ctx,
    code:R.def.codeOf({cls:md.cls,steps:mm.steps,cells:mm.cells}),
    path:mm.pcs.map((pc)=>NIDX[ru].get(pc)).join("")};
}
/* 机器侧出口类别：出口址＝span 内最后一条实际执行的指令址（RTS 之后 pc 已被 +1，不可用）*/
function clsOfMachine(R,exitPc){ for(const k of Object.keys(R.def.exitPc))
  if(R.def.exitPc[k]===exitPc) return k; return null; }
const briefCtx=(c)=>({v04:c.v04,v05:c.v05,s19:c.s19,s1a:c.s1a,cell19:c.cell19,cell1a:c.cell1a,
  extra:c.extra?c.extra.length:0,junk:c.junk,status:c.status});
/* ── 层容器 ─────────────────────────────────────────────────────────────────── */
const LAYERS=[];
function layer(id,opt){
  const L={id,ru:opt.ru,fix:opt.fix,fixNote:opt.fixNote||"",sweep:opt.sweep||"",
    path:!!opt.path,note:opt.note||"",pts:[],codes:[],paths:[],bad:0,n:0,cls:{},alias:0};
  LAYERS.push(L);
  L.add=(ctx,tag)=>{ const r=one(L.ru,ctx,opt.exec||{});
    L.n++; L.pts.push(Object.assign({},ctx,{tag:tag||null}));
    L.codes.push(r.code); if(L.path) L.paths.push(r.path);
    if(r.bad.length){ L.bad++; }
    L.cls[r.d.cls]=(L.cls[r.d.cls]||0)+1;
    if(opt.account) L.alias+=opt.account(r)?1:0;
    return r; };
  return L;
}
const rng=(n,f)=>{ for(let i=0;i<n;i++) f(i); };
/* status 无关性用的 16 个入口 status＝base #$24 加 N/V/D/B 四个标志位的全部组合
 * （首版这里写了 16 个元素但只有 11 个不同值，且 junk 写成 6221065+i*7919 让**每个点**的种子都不同，
 * 于是「8 组垃圾」的 tag 与实际输入不符——见 G10 注释自我纠错③）*/
const STATUS16=[]; for(const k of [0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27])
  STATUS16.push(0x24|((k&1)?0x01:0)|((k&2)?0x02:0)|((k&8)?0x08:0)|((k&16)?0x10:0));
/* ══ presence 层 ═════════════════════════════════════════════════════════════ */
{ const L=layer("P-V19",{ru:"presence",sweep:"$19",fixNote:"$1A=2 且两个 $03CC 读点=0、$04=#$FF",
    note:"腿1 侧号门方向（机器裁决 idiom 头注「唯 $19>$01 才做」之争）",path:true});
  rng(256,(v)=>L.add(CTX({v04:0xff,s19:v,s1a:2,cell19:0,cell1a:0}))); }
{ const L=layer("P-V1A",{ru:"presence",sweep:"$1A",fixNote:"$19=2 且两个 $03CC 读点=0、$04=#$FF",
    note:"腿2 侧号门（同构）",path:true});
  rng(256,(v)=>L.add(CTX({v04:0xff,s19:2,s1a:v,cell19:0,cell1a:0}))); }
{ const L=layer("P-S19",{ru:"presence",sweep:"$03CC[$19]",fixNote:"$19=1（侧号门必过）、$1A=2、$04=#$FF",
    note:"腿1 哨兵门：只有 ==#$FF 才跳过",path:true});
  rng(256,(v)=>L.add(CTX({v04:0xff,s19:1,s1a:2,cell19:v,cell1a:0}))); }
{ const L=layer("P-S1A",{ru:"presence",sweep:"$03CC[$1A]",fixNote:"$1A=1（侧号门必过）、$19=2、$04=#$FF",
    note:"腿2 哨兵门",path:true});
  rng(256,(v)=>L.add(CTX({v04:0xff,s19:2,s1a:1,cell19:0,cell1a:v}))); }
{ const L=layer("P-M",{ru:"presence",sweep:"$04",fix:"四组腿配置 A 双腿/B 只腿1/C 只腿2/D 都不",
    fixNote:"配置＝(s19,s1a,cell19,cell1a)：A=(0,1,0,0) B=(0,2,0,0) C=(2,1,0,0) D=(2,3,0,0)",
    note:"掩码律＋双腿湮灭（A 组出口必为 0，因 $94&$62==0）",path:true});
  const CFG=[["A",0,1],["B",0,2],["C",2,1],["D",2,3]];
  for(const [tag,s19,s1a] of CFG) rng(256,(v)=>L.add(CTX({v04:v,s19,s1a,cell19:0,cell1a:0}),tag)); }
/* P-A＝**读点定位层**（本批自我纠错①：首版把这里做成「恒等样式下只有 $19=#$33 读到 #$FF」
 * 的别名带扫描，并让 G6 用「读到 #$FF ⇒ 跳过」预测全部 64 个点。那是闸门自己的预测错——
 * 腿门只允许槽号 ≤1，X≥$14 的绝对变址别名带**根本在可达域外**，机器在 $19>1 时连哨兵门都不执行，
 * 出口自然也不掩蔽，于是 61/64 被当成反例。掩蔽与否这个观测器在 $19>1 上没有任何判别力。
 * 现在改成差分证人：窗内铺 #$00、只把 #$FF 种在一个候选地址上，看**哪一种种法**能让该腿跳过。
 * 观测域＝腿门允许的槽号 ∈{0,1}；候选地址＝$03CC+槽＋偏移 −3..+3，外加两个假说的地址
 * （零页镜像 $00CC+槽、高字节平移 $04CC+槽）。种在真读点上必须跳过，种在别处必须不跳过。*/
{ const L=layer("P-A",{ru:"presence",sweep:"腿号×槽号×种址偏移",
    fixNote:"两窗铺 #$00、$04=#$FF、只种一个 #$FF；腿门 ⇒ 观测域只有槽号 0/1（$19>1 时哨兵门根本不执行）",
    note:"读点定位：只有种在 $03CC+槽 上该腿才跳过；±1/±2/±3 与零页镜像／高字节平移两个假说址都不改判",
    path:true});
  for(const leg of [1,2]) for(const slot of [0,1])
    /* 双极性差分：a＝窗内铺 #$00、只把 #$FF 种在候选址上 ⇒ **只有**种中读点该腿才跳过；
     *              b＝窗内铺 #$FF、只把 #$00 种在候选址上 ⇒ **只有**种中读点该腿才不跳过。
     * 两个方向都在同一个址上翻转 ⇒ 读点被钉死，而不是「某个不相干的量碰巧变了」。*/
    for(const pol of ["a","b"]){
    const cfg=leg===1?{s19:slot,s1a:2}:{s19:2,s1a:slot};
    const pfill=pol==="a"?0x00:0xff, pval=pol==="a"?0xff:0x00;
    for(const off of [0,-1,1,-2,2,-3,3])
      L.add(CTX(Object.assign({v04:0xff,junk:null,fill:pfill,
        extra:[(0x03cc+slot+off)&0xffff,pval]},cfg)),"l"+leg+"s"+slot+pol+"o"+(off<0?"m"+(-off):"p"+off));
    for(const [nm,base] of [["zp",0x00cc],["hi",0x04cc]])
      L.add(CTX(Object.assign({v04:0xff,junk:null,fill:pfill,
        extra:[base+slot,pval]},cfg)),"l"+leg+"s"+slot+pol+nm);
  } }
{ const L=layer("P-Q",{ru:"presence",sweep:"$19==$1A",fixNote:"同一单元：cell19=cell1a=0、$04=#$FF",
    note:"同槽退化：两腿读同一个单元；$19≤1 时两腿都执行 ⇒ 出口 0",path:true});
  rng(256,(v)=>L.add(CTX({v04:0xff,s19:v,s1a:v,cell19:0,cell1a:0}))); }
{ const L=layer("P-I",{ru:"presence",sweep:"status×junkSeed",fixNote:"$04=#$5a、$19=0、$1A=1（双腿都执行）",
    note:"无关性：入口 status 16 值 × 垃圾种子 8 组 ⇒ 出口不变；写面只 $04",
    account:(r)=>r.m.wface.length===1&&r.m.wface[0]===0x04});
  rng(128,(i)=>L.add(CTX({v04:0x5a,s19:0,s1a:1,cell19:0,cell1a:0,junk:JUNK_SEED+(i%8)*7919,
    status:STATUS16[(i/8)|0]}),"st"+hex(STATUS16[(i/8)|0])+"j"+(i%8))); }
/* ══ stage 层 ═══════════════════════════════════════════════════════════════ */
{ const L=layer("S-H19",{ru:"stage",sweep:"$19",fixNote:"$1A=1、$05=0（两臂都不走 ⇒ RTS 出口）、零页与 $0300 窗铺恒等样式",
    note:"头部甲：$43,X 回绕＋$0063,X／$030F,X 绝对变址在全部 X 上的读点",path:true});
  rng(256,(v)=>L.add(CTX({s19:v,s1a:1,v05:0,zpPat:true,w3Pat:true,junk:null}))); }
{ const L=layer("S-H1A",{ru:"stage",sweep:"$1A",fixNote:"$19=1、$05=0、恒等样式",
    note:"头部乙：同构；$X≥#$E0 时 $43,X 回绕读回甲组刚写的 $23:$28",path:true});
  rng(256,(v)=>L.add(CTX({s19:1,s1a:v,v05:0,zpPat:true,w3Pat:true,junk:null}))); }
{ const L=layer("S-E",{ru:"stage",sweep:"$05",fixNote:"$19=0、$1A=1、两槽三连=各不相同证人、$04=#$66",
    note:"臂选择律：出口种类 ⟺ bit1?臂1 : bit2?臂2 : RTS；bit0/bit3–7 无关",path:true,
    account:(r)=>r.code.slice(0,1)});
  const ex=[]; for(let i=0;i<8;i++) ex.push(0x23+i,0xa0+i,0x24+i,0xb0+i,0x25+i,0xc0+i,
    0x26+i,0xd0+i,0x27+i,0xe0+i,0x28+i,0xf0+i);
  rng(256,(v)=>L.add(CTX({s19:0,s1a:1,v05:v,v04:0x66,extra:ex}))); }
{ const L=layer("S-D",{ru:"stage",sweep:"$19×$1A",fixNote:"$05=#$02（臂1）、恒等样式",
    note:"臂1 映射律全指数域：$0E..$10＝槽 $1A 三连、$11=$19、$12=$1A（含回绕与写后读别名点）",path:true,
    account:(r)=>((0x43+r.m.eff.s1a)&0xff)>=0x23&&((0x43+r.m.eff.s1a)&0xff)<=0x28?1:0});
  rng(256,(a)=>rng(256,(b)=>L.add(CTX({s19:a,s1a:b,v05:2,zpPat:true,w3Pat:true,junk:null})))); }
{ const L=layer("S-R",{ru:"stage",sweep:"$19×$1A",fixNote:"$05=#$04（臂2）、恒等样式",
    note:"臂2 映射律全指数域：$0E..$10＝槽 $19 三连、$11=$1A、$12=$19",path:true});
  rng(256,(a)=>rng(256,(b)=>L.add(CTX({s19:a,s1a:b,v05:4,zpPat:true,w3Pat:true,junk:null})))); }
{ const L=layer("S-W",{ru:"stage",sweep:"$19×$1A×$05",fixNote:"$19,#$E0–#$E5 与 $1A,#$DE–#$E7 交叉（$43+X 落进 $23:$28）",
    note:"写后读别名：头部乙的 $43,X 读回头部甲刚写的单元；臂的 $26/$27 读到的可能是别名读的结果",
    path:true});
  const cfg=[]; for(let a=0xe0;a<=0xe5;a++) for(let b=0xde;b<=0xe7;b++) for(const v of [0,2,4]) cfg.push([a,b,v]);
  for(const [a,b,v] of cfg) L.add(CTX({s19:a,s1a:b,v05:v,zpPat:true,w3Pat:true,junk:null})); }
{ const L=layer("S-I",{ru:"stage",sweep:"status×junkSeed",fixNote:"$19=0、$1A=1、$05=#$02（臂1）",
    note:"无关性：status 16 × 垃圾种子 8 ⇒ 目的单元不变；写面 ⊆ $0E–$12 ∪ $23–$28（＋jsr 栈写）",
    account:(r)=>r.m.wface.filter((a)=>!(a>=STACK[0]&&a<STACK[1])).every((a)=>
      (a>=0x0e&&a<=0x12)||(a>=0x23&&a<=0x28))});
  rng(128,(i)=>L.add(CTX({s19:0,s1a:1,v05:2,junk:JUNK_SEED+(i%8)*7919,status:STATUS16[(i/8)|0]}),
    "st"+hex(STATUS16[(i/8)|0])+"j"+(i%8))); }
/* ── 层行的可重放编码 ─────────────────────────────────────────────────────────
 * 一条层行必须能**脱离生成脚本**被重放：读者拿到 fix（该层里逐点不变的 ctx 键）
 * 加上 inp（逐点变化的键，定宽十六进制串接）就能重建每一个点的 ctx，再走同一个
 * 「种内存 ⇒ 读回 ⇒ 判定」。所以这里不写「读者应该知道…」，只写读者真能读到的东西。
 * 宽度表：标量 2 位十六进制（null＝"–"，表示「不种这个单元」）；junk 种子 8 位；
 * extra 只允许恰好一对 [addr,val]（6 位）或整层恒定。G11 对每一点做 decode(encode(p))
 * ⟺ p 的往返自检，宽度不够／键漏了／恒定判断错了都会在这里翻出来。*/
const CTX_KEYS=["v04","v05","s19","s1a","cell19","cell1a","zpPat","w3Pat","fill","junk","extra","status"];
const ENCW={v04:2,v05:2,s19:2,s1a:2,cell19:2,cell1a:2,fill:2,status:2,junk:8};
const encVal=(k,v)=>{
  if(k==="extra"){ if(v===null||v===undefined||v.length===0) return null;
    if(v.length!==2) throw new Error("extra 不是一对 [addr,val]，层行编码拒绝："+JSON.stringify(v));
    return hex(v[0],4)+hex(v[1]); }
  if(typeof v==="boolean") return v?"1":"0";
  if(v===null||v===undefined) return "-".repeat(ENCW[k]);
  if(k==="junk") return (v>>>0).toString(16).padStart(8,"0");
  if(!(v>=0&&v<=255)) throw new Error("字段 "+k+" 超出一字节："+v);
  return hex(v); };
const decVal=(k,t)=>{
  if(k==="extra"){ if(/^-+$/.test(t)) return null;
    return [parseInt(t.slice(0,4),16),parseInt(t.slice(4,6),16)]; }
  if(k==="zpPat"||k==="w3Pat") return t==="1";
  if(/^-+$/.test(t)) return null;
  if(k==="junk") return parseInt(t,16);
  return parseInt(t,16); };
function layerEnc(L){
  const fix={}, swept=[];
  const raw=(q,k)=>q[k]===undefined?CTX({})[k]:q[k];
  for(const k of CTX_KEYS){
    if(k==="lo"||k==="hi") continue;
    const sig=(q)=>JSON.stringify(raw(q,k));
    let same=true; for(const q of L.pts) if(sig(q)!==sig(L.pts[0])){ same=false; break; }
    if(same) fix[k]=raw(L.pts[0],k);
    else { if(ENCW[k]===undefined&&k!=="extra")
        throw new Error("层 "+L.id+" 的字段 "+k+" 逐点变化但没有宽度表 ⇒ 不能落盘");
      if(k==="extra"){ for(const q of L.pts) encVal("extra",q.extra);
        fix.extraPairs=true; }
      swept.push({f:k,w:k==="extra"?6:ENCW[k]}); } }
  if(L.pts.some((q)=>q.lo!==null&&q.lo!==undefined)||L.pts.some((q)=>q.hi!==null&&q.hi!==undefined))
    throw new Error("层 "+L.id+" 带外部窗口现场，网格层行不接受");
  const inp=L.pts.map((q)=>swept.map((f)=>{ const v=q[f.f]===undefined?CTX({})[f.f]:q[f.f];
      const e=encVal(f.f,v); if(e===null) return "-".repeat(f.w);
      if(e.length!==f.w) throw new Error("层 "+L.id+" 字段 "+f.f+" 宽度不符"); return e; }).join("")).join("");
  return {fix,swept,inp};
}
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const LINES=[];
const put=(o)=>LINES.push(JSON.stringify(o));
const gateRes=[];
const gate=(name,ok,note)=>{ gateRes.push({name,ok:ok?1:0}); console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log("  · 登记（不作判据）："+name+(note?" —— "+note:""));
const LY=new Map(LAYERS.map((l)=>[l.id,l]));
const code=(L,i)=>L.codes[i];
const console_hdr=()=>{ console.log("# P5c10 dd2-postgate-grid/v1 使能闸门下游两站机器级分层差分");
  console.log("# ROM md5="+ROM_MD5+" prgBlock="+PRG_BLOCK+" status0=0x"+hex(STATUS0)+
    " retAddr=$"+hex(RET,4)+" 网格点数="+gridExec+" 用时="+((Date.now()-T0)/1000).toFixed(1)+"s"); };
/* G0 结构＋静态归属 */
{ const csP=callSites(0x0ad9b), csS=callSites(0x0adc6);
  const okP=csP.length===1&&csP[0].mn==="jsr"&&csP[0].hostLog==="$ad9b";
  const okS=csS.length===1&&csS[0].mn==="jsr"&&csS[0].hostLog==="$adc6";
  gate("G0 结构自检：两节点表逐条铺满 span 且分支 taken/next ＝字节",
    G0P&&G0S, "presence "+G0P.instrs+" 条/"+G0P.branches+" 分支，stage "+G0S.instrs+" 条/"+G0S.branches+" 分支");
  gate("G0b 静态归属：全 PRG 字面 jsr/jmp 目标＝入口，各恰一站",okP&&okS,
    "$AD9B ← "+JSON.stringify(csP)+" ｜ $ADC6 ← "+JSON.stringify(csS));
  reg("字面站按**站点自身 16KB 窗**换算落点（log 址≠phys）；跨窗站不能凭逻辑址相同认定同一例程"); }
/* G1 覆盖 */
{ const covOK=(ru)=>{ const R=RUT[ru]; return MCOV[ru].size===R.g0.instrs; };
  const edgeMiss=[];
  for(const ru of ["presence","stage"]) for(const d of RUT[ru].nodes) if(d.kind===NBR)
    for(const t of [d.taken,d.next]) if(![...TRANS[ru]].some((e)=>e.endsWith(">"+t))) edgeMiss.push(hex(d.a,5)+"→"+hex(t,5));
  gate("G1a 每条指令至少被机器执行一次",covOK("presence")&&covOK("stage"),
    "presence "+MCOV.presence.size+"/"+G0P.instrs+"，stage "+MCOV.stage.size+"/"+G0S.instrs);
  gate("G1b 每条分支两条出边各有机器证人",edgeMiss.length===0,
    "分支 "+(G0P.branches+G0S.branches)+" 条、出边 "+2*(G0P.branches+G0S.branches)+
    " 条，缺 "+edgeMiss.length+(edgeMiss.length?"："+edgeMiss.join(" "):""));
  gate("G1c 三种 stage 出口与 presence 唯一出口都有证人",
    (CLSCOV.stage.arm1||0)>0&&(CLSCOV.stage.arm2||0)>0&&(CLSCOV.stage.rts||0)>0&&(CLSCOV.presence.rts||0)>0,
    JSON.stringify(CLSCOV)); }
/* G2 逐点机器 ⟺ 模型 */
{ const bad=LAYERS.map((l)=>[l.id,l.n,l.bad]).filter((x)=>x[2]>0);
  gate("G2 逐点机器 ⟺ 模型（出口址／步数／全部目的单元／写面 四项全等）",
    bad.length===0,"共 "+gridExec+" 点；失配层 "+(bad.length?JSON.stringify(bad.slice(0,6)):"0")
      +(fails.length?" 首条失配＝"+JSON.stringify(fails[0]):"")); }
/* G3 侧号门方向 */
{ const L=LY.get("P-V19"), L2=LY.get("P-V1A");
  const bad1=[],bad2=[];
  for(let i=0;i<256;i++){ const masked=code(L,i).slice(3)==="94"; if(masked!==(i<=1)) bad1.push(hex(i));
    const masked2=code(L2,i).slice(3)==="62"; if(masked2!==(i<=1)) bad2.push(hex(i)); }
  gate("G3 侧号门方向由机器裁决：两条腿都只在槽号 ≤1 时掩蔽",
    bad1.length===0&&bad2.length===0,
    "$19 层反例 "+bad1.length+"、$1A 层反例 "+bad2.length+
    "；掩蔽掩码 #$94/#$62 各自独立成立（与 idiom 头注「唯 $19>$01 才做」相反 ⇒ 只登记不改文件）"); }
/* G4 哨兵门 */
{ const chk=(id,mask)=>{ const L=LY.get(id); const bad=[];
    for(let i=0;i<256;i++){ const v=code(L,i).slice(3); const masked=v===hex(mask);
      if(masked!==(i!==0xff)) bad.push(hex(i)); } return bad; };
  const b1=chk("P-S19",0x94), b2=chk("P-S1A",0x62);
  gate("G4 哨兵门：$03CC[槽]==#$FF ⇒ 该腿跳过，其余 255 个值都掩蔽",b1.length===0&&b2.length===0,
    "两腿各全 256 扫，反例 "+b1.length+"/"+b2.length); }
/* G5 湮灭 */
{ const L=LY.get("P-M"); const bad={A:[],B:[],C:[],D:[]};
  for(let i=0;i<L.n;i++){ const tag=L.pts[i].tag, v=L.pts[i].v04, out=parseInt(code(L,i).slice(3),16);
    const want=tag==="A"?0:tag==="B"?(v&0x94):tag==="C"?(v&0x62):v;
    if(out!==want) bad[tag].push(hex(v)); }
  const A=L.pts.map((p,i)=>[p,code(L,i)]).filter(([p])=>p.tag==="A");
  gate("G5 双腿湮灭：两腿都执行时出口 $04 恒为 0（$94&$62==0），单腿＝各自的与律，都不执行＝原样穿过",
    bad.A.length+bad.B.length+bad.C.length+bad.D.length===0,
    "A/B/C/D 各 256 点全量；A 组 256 点出口全 0（反例 "+bad.A.length+"）");
  reg("实战带内双腿同执行的样本（advL4 [PE]=302 腿执行 0/0）仍需其它带 ⇒ 可达性属取证带"); }
/* G6 读点定位（双极性差分证人）*/
{ const L=LY.get("P-A"); const bad=[],hit=[]; let miss=0;
  for(let i=0;i<L.n;i++){ const tag=L.pts[i].tag, out=code(L,i).slice(3);
    const mask=hex(tag.startsWith("l1")?0x94:0x62);
    if(out!==mask&&out!=="ff") { bad.push(tag+"→"+out); continue; }
    const skip=out==="ff", atRead=/op0$/.test(tag);
    const want=tag.charAt(4)==="a"?atRead:!atRead; /* a：种中才跳过；b：种中才不跳过 */
    if(skip===want){ if(atRead) hit.push(tag); else miss++; } else bad.push(tag+"→"+out); }
  gate("G6 读点定位律：哨兵门读的确实是 $03CC+槽——双极性差分下只有这一个址能翻转该腿（±1..±3、"
    +"零页镜像 $00CC+槽、高字节平移 $04CC+槽 各种法都不翻转）",
    bad.length===0&&hit.length===8&&miss===64,
    "两腿×槽 0/1×双极性×9 种址＝"+L.n+" 点；种中读点并翻转 "+hit.join(" ")+"，种在别处不翻转 "+miss
      +" 点，反例 "+bad.length+(bad.length?"："+bad.slice(0,6).join(" "):""));
  reg("腿门先于哨兵门：b 极性下另一槽的单元也是 #$FF，但侧号 >1 的腿从不读它（出口按该腿该做的掩蔽变化）");
  reg("绝对变址在 X≥$14 之后落进 $03C1/$03E0/$03E7/$03EE 代码带——腿门只放行槽号 ≤1，"
      +"那条带里的读值在本通道**没有观测器**（$19>1 时机器连哨兵门都不执行），故只钉地址律不赋语义"); }
/* G7 臂选择律 */
{ const L=LY.get("S-E"); const bad=[];
  for(let i=0;i<L.n;i++){ const v=L.pts[i].v05, cls=code(L,i)[0];
    const want=(v&2)?CLS_S.arm1:((v&4)?CLS_S.arm2:CLS_S.rts); if(cls!==want) bad.push(hex(v)); }
  const k={}; for(const c of L.codes) k[c[0]]=(k[c[0]]||0)+1;
  gate("G7 臂选择律：出口种类 ⟺ bit1?臂1 : bit2?臂2 : RTS；$05 的 bit0/bit3–7 一律无关",
    bad.length===0&&Object.keys(k).length===3,"$05 全 256 扫，反例 "+bad.length+"；种类分布＝"+JSON.stringify(k)); }
/* G8 映射律＋别名证人 */
{ const cntAlias=(id,arm)=>{ const L=LY.get(id); let n=0,seen=new Set();
    for(let i=0;i<L.n;i++){ const s1a=L.pts[i].s1a, s19=L.pts[i].s19;
      const l2=((0x43+s1a)&0xff)>=0x23&&((0x43+s1a)&0xff)<=0x28;
      const l1=((0x43+s19)&0xff)>=0x23&&((0x43+s19)&0xff)<=0x28;
      if(l1||l2){ n++; seen.add(hex(l1?s19:s1a)); } } return {n,vals:[...seen]}; };
  const aD=cntAlias("S-D"), aR=cntAlias("S-R");
  const pos=(id,armOf)=>{ const L=LY.get(id); let ok=0,bad=0,scalWitness=0;
    for(let i=0;i<L.n;i++){ const p=L.pts[i], c=L.codes[i].slice(3);
      const out=c.slice(0,10), cells=c.slice(10);
      const g=(k)=>parseInt(cells.substr(k*2,2),16);
      const o=(k)=>parseInt(out.substr(k*2,2),16);
      /* 恒等样式 ⇒ 非别名时 $43+X 读到 ((0x43+X)&0xff)、$0063+X 读到 ((0x63+X)&0xff)、$030F+X 读到 ((0x0F+X)&0xff)。
       * 本批自我纠错②：首版漏了零页里被 ctx 标量**改写**的四个单元 $04/$05/$19/$1A——恒等样式在它们身上
       * 不成立，$43+X 折回这四个址时读到的是标量本身。于是 X∈{$C1,$C2,$D6,$D7} 这四个 X（各配 256 个
       * 另一槽号 ≈ 1024 点，扣掉 wrap 排除后 999 点）被闸门自己的预测当成反例。补上标量覆盖之后，
       * 这四个 X 反而变成「$43,X 折回标量单元」的正证人（与 P5c9 的 $1A=#$C1 同类）。*/
      const SCAL={0x04:"v04",0x05:"v05",0x19:"s19",0x1a:"s1a"};
      const exp=(X,p)=>{ const a=(0x43+X)&0xff, k=SCAL[a];
        return [ k?p[SCAL[a]]:a, (0x63+X)&0xff, (0x0f+X)&0xff ]; };
      const src=armOf(p), e=exp(src,p);
      if(SCAL[(0x43+src)&0xff]) scalWitness++;
      /* 只有零页变址 $43,X 会回绕进 $23:$28；$0063,X 与 $030F,X 是绝对变址，不可能折回零页 */
      const wrap=(X)=>((0x43+X)&0xff)>=0x23&&((0x43+X)&0xff)<=0x28;
      if(wrap(src)||wrap(p.s19)||wrap(p.s1a)) continue;
      if(o(0)===e[0]&&o(1)===e[1]&&o(2)===e[2]&&o(3)===(id==="S-D"?p.s19:p.s1a)&&o(4)===(id==="S-D"?p.s1a:p.s19)) ok++;
      else bad++; }
    return {ok,bad,scalWitness}; };
  const pD=pos("S-D",(p)=>p.s1a), pR=pos("S-R",(p)=>p.s19);
  gate("G8a 臂1 装载的是**槽 $1A** 的三连（$11←$19、$12←$1A）：非别名点全部命中字节口径预测",
    pD.bad===0,pD.ok+" 点正例、反例 "+pD.bad);
  gate("G8b 臂2 装载的是**槽 $19** 的三连（$11←$1A、$12←$19）：非别名点全部命中字节口径预测",
    pR.bad===0,pR.ok+" 点正例、反例 "+pR.bad);
  gate("G8c 写后读别名有机器证人：$43,X 回绕落进 $23:$28 的点在两臂里都存在且与模型一致",
    aD.n>0&&aR.n>0,"S-D 别名点 "+aD.n+"（X 值 "+aD.vals.join(",")+"），S-R "+aR.n+" 点");
  const w=LY.get("S-W");
  gate("G8d 写后读别名层（$19=#$E0–#$E5 × $1A=#$DE–#$E7 × $05∈{0,2,4}）逐点机器 ⟺ 模型",
    w.bad===0,w.n+" 点，失配 "+w.bad); }
/* G9 写面 */
{ const allowP=new Set([0x04]);
  const allowS=new Set([0x0e,0x0f,0x10,0x11,0x12,0x23,0x24,0x25,0x26,0x27,0x28]);
  const overP=[...WFACE.presence].filter((a)=>!allowP.has(a));
  const overS=[...WFACE.stage].filter((a)=>!allowS.has(a));
  gate("G9 写面：全部网格点的机器写面并集不越声明集合（栈写已单列排除）",
    overP.length===0&&overS.length===0,
    "presence 写面并集＝"+[...WFACE.presence].map((a)=>"$"+hex(a)).join(" ")+"；stage＝"+
    [...WFACE.stage].map((a)=>"$"+hex(a)).join(" ")); }
/* G10 无关性 */
/* 本批自我纠错③：首版把「16 个 status × 8 个垃圾种子」的出口码混在一个集合里比 size==1。
 * 垃圾种子**本来就会**改输出——stage 的三连是从内存里装的，装的就是垃圾字节；把「垃圾无关」
 * 当成判据等于要求例程不做它做的事。无关性只该对 status 断言：同一垃圾下 16 个 status 必同码。
 * 垃圾维度只留两条：①八个种子确实给出八个不同输出（覆盖，登记）②每点写面 ⊆ 声明集合（判据）。*/
{ const grp=(id)=>{ const L=LY.get(id), g=new Map();
    for(let i=0;i<L.n;i++){ const k=L.pts[i].tag.replace(/^st[0-9a-f]{2}/,"");
      if(!g.has(k)) g.set(k,new Set()); g.get(k).add(L.codes[i]); }
    return {L,g,mix:new Set(L.codes)}; };
  const P=grp("P-I"), S=grp("S-I");
  const split=(o)=>{ let g1=0,bad=0; const ev=[];
    for(const [k,v] of o.g){ if(v.size===1){ g1++; continue; } bad++;
      for(let i=0;i<o.L.n;i++) if(o.L.pts[i].tag.replace(/^st[0-9a-f]{2}/,"")===k)
        ev.push(o.L.pts[i].tag+"="+o.L.codes[i]); }
    return {g1,bad,ev:ev.slice(0,16)}; };
  const sP=split(P), sS=split(S);
  gate("G10 无关性：同一垃圾种子下 16 个入口 status 给出同一出口码（status 一律无关），"
    +"且每点写面都落在声明集合内",
    sP.bad===0&&sS.bad===0&&P.g.size===8&&S.g.size===8
      &&P.L.alias===P.L.n&&S.L.alias===S.L.n
      &&P.L.n===128&&S.L.n===128,
    "presence：8 组垃圾各 16 status 同码（组 "+sP.g1+"/8，反例 "+sP.bad+"），出口码并集 "+P.mix.size
      +" 种（垃圾种子之间本就应不同 ⇒ 只登记）；stage：组 "+sS.g1+"/8，反例 "+sS.bad
      +"，出口码并集 "+S.mix.size+" 种；写面子集 128/128 与 "+S.L.alias+"/"+S.L.n
      +(sS.bad?"；失配组内 (tag=完整出口码) "+sS.ev.join(" "):"")
      +(sP.bad?"；presence 失配组内 "+sP.ev.join(" "):""));
  reg("垃圾种子维度的输出差异＝装载律把窗内字节原样搬进 $0E..$10 的结果，不是无关性反例；"
      +"status 维度里 D/B 等模式位与 break 位都在 16 值内扫过"); }
for(const L of LAYERS) L.enc=layerEnc(L);
/* G11 层行自描述 ⟺ 点集（round-trip）：逐点 decode(encode(ctx)) 必须与生成时的 ctx 全等。
 * 这一条不重跑机器，只保证「读者按 golden 重建的现场」与「生产者当时种的现场」是同一个东西。*/
{ let bad=0, pts=0; const why=[];
  for(const L of LAYERS){ pts+=L.n;
    const E=L.enc; const per=E.swept.reduce((a,f)=>a+f.w,0);
    if(E.inp.length!==per*L.n){ bad++; why.push(L.id+" inp 长度"); continue; }
    for(let i=0;i<L.n;i++){ const slice=E.inp.substr(i*per,per); const o={};
      let c=0; for(const f of E.swept){ o[f.f]=decVal(f.f,slice.substr(c,f.w)); c+=f.w; }
      const rebuilt=Object.assign({},L.pts[i],o); delete rebuilt.tag;
      const want=Object.assign({},L.pts[i]); delete want.tag;
      for(const k of Object.keys(want)){ if(!CTX_KEYS.includes(k)) continue;
        if(JSON.stringify(rebuilt[k])!==JSON.stringify(want[k])){ bad++;
          if(why.length<6) why.push(L.id+"#"+i+" "+k); break; } } } }
  gate("G11 层行自描述 ⟺ 点集：逐点 decode(encode(ctx)) 与生成现场全等（"
    +"读者可脱离生成脚本重放）",bad===0,pts+" 点、层 "+LAYERS.length
    +"；失配 "+bad+(why.length?"："+why.join(" "):"")); }

/* ── 实战带（可选）：postgate.js 的 [PE]/[SE] 入口现场 ⇒ 参照机重跑＋模型复算 ⟺ 观测出口 ──
 * 口径：
 *  · presence：[PE] 现场（$04/$19/$1A ＋两个 $03CC 读点的入口读值）⇒ 复算出口 $04，
 *    与 [PX] 观测相同；两条腿是否执行＝模型访问串含 $ADAA/$ADBF，与 [SM1]/[SM2] 直证配对。
 *  · stage：[SE] 现场（$05/$19/$1A ＋零页整页＋$0300–$04FF）⇒ 复算首次离开种类与 11 个目的单元，
 *    与 [X1]/[X2]/[XR] 观测相同。出口钩在 jsr $AE21 **之前**取现场，故 callee（记录行解释器）
 *    里落中断不影响本次判定 ⇒ 排除窗口＝入口→**出口事件**，不是入口→返回站。
 *  · 排除并登记：入口→出口窗口内有 [INT]；$0063+$19（或 $1A）> $FF ⇒ 读落在采集窗外。
 *  · [SE].pre0e/pre23 与采集到的 zp 同址必须一致（采集器工具自检，不一致 ⇒ 该带不进判据）。*/
let LIVESTAT={on:false};
/* 网格 head 的闸门快照必须在挂实战带**之前**冻结：否则 gates 随命令行是否带 --live 变化，
 * 同一份网格会因为调用方式不同而落出两份 golden（P5c9 冻结 head.exec/gates 是同一条教训）。
 * 实战带那两条闸门的读数记在 live golden 自己的 head 里。*/
let GRID_GATES=null;
function live(){
  if(!LIVE.length) return;
  LIVE_RUN=true;
  const recs=[],tapes=[];
  for(const f of LIVE){
    const name=f.split("/").pop().replace(/^pg_/,"").replace(/\.jsonl$/,"");
    const rows=fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map((l)=>JSON.parse(l));
    const byT=(...ts)=>rows.filter((r)=>ts.includes(r.t));
    const pe=byT("PE"), px=byT("PX"), sm=byT("SM1","SM2"), se=byT("SE"),
      ex=byT("X1","X2","XR").sort((a,b)=>a.s-b.s),
      intr=byT("INT").map((r)=>r.s).sort((a,b)=>a-b);
    const after=(arr,s)=>{ let lo=0,hi=arr.length-1,res=null;      /* 首个 s>给定 的行 */
      while(lo<=hi){ const mid=(lo+hi)>>1; if(arr[mid].s>s){ res=arr[mid]; hi=mid-1; } else lo=mid+1; } return res; };
    const intIn=(a,b)=>{ let lo=0,hi=intr.length-1;
      while(lo<=hi){ const mid=(lo+hi)>>1,v=intr[mid];
        if(v<=a) lo=mid+1; else if(v>=b) hi=mid-1; else return true; } return false; };
    const has=(arr,a,b)=>{ const r=after(arr,a); return r&&r.s<b; };
    const T={name,pe:pe.length,px:px.length,se:se.length,x1:0,x2:0,xr:0,int:intr.length,
      pCalls:0,pBadOut:0,pBadLeg:0,pBadModel:0,pInt:0,sCalls:0,sBadCls:0,sBadCells:0,
      sBadModel:0,sInt:0,sOut:0,sSelf:0,pUniq:0,sUniq:0,pConflict:0,sConflict:0};
    for(const e of ex) T[e.t==="X1"?"x1":e.t==="X2"?"x2":"xr"]++;
    const uniqP=new Map(), uniqS=new Map();
    /* presence */
    for(const a of pe){
      const b=after(px,a.s);
      if(!b||!b.paired){ continue; }
      if(intIn(a.s,b.s)){ T.pInt++; continue; }
      const r=one("presence",CTX({v04:a.v04,s19:a.s19,s1a:a.s1a,cell19:a.p19,cell1a:a.p1a,
        fill:0,junk:null}),{});
      T.pCalls++;
      const legM1=r.d.visits.includes(0xadaa)?1:0, legM2=r.d.visits.includes(0xadbf)?1:0;
      const legO1=has(sm.filter((l)=>l.t==="SM1"),a.s,b.s)?1:0,
            legO2=has(sm.filter((l)=>l.t==="SM2"),a.s,b.s)?1:0;
      if(r.m.cells[0]!==b.v04) T.pBadOut++;
      if(legM1!==legO1||legM2!==legO2) T.pBadLeg++;
      if(r.bad.length) T.pBadModel++;
      const key=[a.v04,a.s19,a.s1a,a.p19,a.p1a].map((x)=>hex(x)).join("");
      const sig=r.m.cells[0]+"/"+b.v04+"/"+legM1+legM2+"/"+legO1+legO2;
      const got=uniqP.get(key);
      if(got){ got.n++; if(got.sig!==sig) got.conflict++; }
      else uniqP.set(key,{key,n:1,sig,ru:"presence",v04:a.v04,s19:a.s19,s1a:a.s1a,cell19:a.p19,
        cell1a:a.p1a,out:b.v04,legs:legO1+""+legO2,mout:r.m.cells[0],mlegs:legM1+""+legM2,
        steps:r.m.steps,cls:r.d.cls,tape:name});
    }
    /* stage */
    for(const a of se){
      const b=after(ex,a.s);
      if(!b) continue;
      if(intIn(a.s,b.s)){ T.sInt++; continue; }
      if(0x0063+a.s19>0xff||0x0063+a.s1a>0xff){ T.sOut++; continue; }
      let self=0;
      for(let i=0;i<5;i++) if(a.zp[0x0e+i]!==a.pre0e[i]) self++;
      for(let i=0;i<6;i++) if(a.zp[0x23+i]!==a.pre23[i]) self++;
      if(self){ T.sSelf++; }
      const lo=Uint8Array.from(a.zp.concat(new Array(LO_N-a.zp.length).fill(0)).slice(0,LO_N));
      const hi=Uint8Array.from(a.w3);
      const r=one("stage",CTX({v04:a.v04,v05:a.v05,s19:a.s19,s1a:a.s1a,lo,hi,junk:null,fill:null,
        cell19:null,cell1a:null}),{});
      T.sCalls++;
      const clsObs=b.t==="X1"?"arm1":b.t==="X2"?"arm2":"rts";
      const obs=b.out0e.concat(b.out23);
      if(r.d.cls!==clsObs) T.sBadCls++;
      if(r.m.cells.some((v,i)=>v!==obs[i])) T.sBadCells++;
      if(r.bad.length) T.sBadModel++;
      const g=(base,x)=>[m_readAt(a,0x43+x),m_readAt(a,0x63+x),m_readAt(a,0x30f+x)];
      const key=[a.v05,a.s19,a.s1a,...g(a.s19),...g(a.s1a),...a.pre0e,...a.pre23]
        .map((x)=>hex(x&255)).join("");
      const sig=r.d.cls+"/"+clsObs+"/"+r.m.cells.map((v)=>hex(v)).join("")+"/"+obs.map((v)=>hex(v)).join("");
      const got=uniqS.get(key);
      if(got){ got.n++; if(got.sig!==sig) got.conflict++; }
      /* uniq 行带**完整两窗**（zp=$0000–$01FF，w3=$0300–$04FF）：装载段读 $43,X/$0063,X/$030F,X，
       * 出口未写的格保留入口值 ⇒ 只有窗口原样入库，读者（Rust 侧）才能不依赖采集器复算。
       * presence 的 uniq 行不需要窗口：它的现场由五个标量完全决定（其余内存按 fill=0）。*/
      else uniqS.set(key,{key,n:1,sig,ru:"stage",v04:a.v04,v05:a.v05,s19:a.s19,s1a:a.s1a,
        cls:r.d.cls,obsCls:clsObs,cells:r.m.cells.map((v)=>hex(v)).join(""),
        obsCells:obs.map((v)=>hex(v)).join(""),steps:r.m.steps,tape:name,
        zp:Buffer.from(lo).toString("hex"),w3:Buffer.from(hi).toString("hex")});
    }
    T.pUniq=uniqP.size; T.sUniq=uniqS.size;
    T.pConflict=[...uniqP.values()].reduce((a,v)=>a+(v.conflict||0),0);
    T.sConflict=[...uniqS.values()].reduce((a,v)=>a+(v.conflict||0),0);
    tapes.push(T);
    for(const v of uniqP.values()) recs.push(v);
    for(const v of uniqS.values()) recs.push(v);
  }
  const okP=tapes.every((t)=>t.pBadOut===0&&t.pBadLeg===0&&t.pBadModel===0&&t.pConflict===0);
  const okS=tapes.every((t)=>t.sBadCls===0&&t.sBadCells===0&&t.sBadModel===0&&t.sConflict===0);
  gate("G12 实战带 presence：["+tapes.map((t)=>t.name).join(" ")+"] 的 [PE] 入口现场 ⇒ 参照机重跑＋"
    +"模型复算 ⟺ [PX] 出口 $04，且两条腿的执行与否 ⟺ [SM1]/[SM2] 直证",
    okP,tapes.map((t)=>t.name+" 判定 "+t.pCalls+"（出口差异 "+t.pBadOut+"、腿差异 "+t.pBadLeg
      +"、模型差异 "+t.pBadModel+"、去重点 "+t.pUniq+" 现场冲突 "+t.pConflict
      +"、中断窗口内不计 "+t.pInt+"）").join(" ｜ "));
  gate("G13 实战带 stage：["+tapes.map((t)=>t.name).join(" ")+"] 的 [SE] 入口现场 ⇒ 参照机重跑＋模型复算"
    +" ⟺ [X1]/[X2]/[XR] 的首次离开种类与 11 个目的单元",
    okS&&tapes.every((t)=>t.sSelf===0),
    tapes.map((t)=>t.name+" 判定 "+t.sCalls+"（种类差异 "+t.sBadCls+"、单元差异 "+t.sBadCells
      +"、模型差异 "+t.sBadModel+"、去重点 "+t.sUniq+" 现场冲突 "+t.sConflict
      +"、中断窗口不计 "+t.sInt+"、读落采集窗外不计 "+t.sOut+"、pre 自检失配 "+t.sSelf+"）").join(" ｜ "));
  LIVE_RUN=false;
  LIVESTAT={on:true,tapes,recs,ok:okP&&okS};
}
/* 采集窗口内读一个地址（$00–$FF 与 $0300–$04FF 之外 ⇒ 记 0，只用于去重键）*/
function m_readAt(rec,addr){
  if(addr<0x100) return rec.zp[addr];
  if(addr>=0x300&&addr<0x500) return rec.w3[addr-0x300];
  return 0;
}
/* ── 落盘 ───────────────────────────────────────────────────────────────────── */
const hex4=(n)=>n.toString(16).padStart(4,"0");
const h2=(n)=>(n&255).toString(16).padStart(2,"0");
const nodesRow=(d)=>({a:"$"+hex4(d.a),n:d.n,kind:d.kind,mn:d.mn||null,
  taken:d.taken===undefined?null:"$"+hex4(d.taken),next:d.next===undefined?null:"$"+hex4(d.next),
  why:d.why||null});
function writeTape(){
  const gp=gateRes.filter((g)=>g.ok).length, gf=gateRes.length-gp;
  put({t:"head",chan:"dd2-postgate-grid/v1",batch:"P5c10",contract:"dd2-postgate-grid/v1",
    rom:ROM_MD5,prgBlock:PRG_BLOCK,status0:h2(STATUS0),junkSeed:JUNK_SEED,ret:hex4(RET),
    stepsBudget:STEP_BUDGET,
    rout:{presence:{name:P_DEF.name,entry:"$"+hex4(P_DEF.entry),span:["$"+hex4(P_DEF.lo),"$"+hex4(P_DEF.hi)],
        cells:P_DEF.cells.map((a)=>"$"+h2(a)),exit:{rts:"$"+hex4(P_DEF.exitPc.rts)},note:P_DEF.cellNote},
      stage:{name:S_DEF.name,entry:"$"+hex4(S_DEF.entry),span:["$"+hex4(S_DEF.lo),"$"+hex4(S_DEF.hi)],
        cells:S_CELLS.map((a)=>"$"+h2(a)),
        exit:{arm1:"$"+hex4(S_DEF.exitPc.arm1),arm2:"$"+hex4(S_DEF.exitPc.arm2),rts:"$"+hex4(S_DEF.exitPc.rts)},
        note:S_DEF.cellNote}},
    windows:{lo:[hex4(LO_LO),hex4(LO_LO+LO_N)],hi:[hex4(HI_LO),hex4(HI_LO+HI_N)]},
    stackExcluded:[hex4(STACK[0]),hex4(STACK[1])],
    inputs:{v04:"$04",v05:"$05",s19:"$19",s1a:"$1A",cell19:"$03CC+$19",cell1a:"$03CC+$1A",
      zpPat:"零页恒等样式 mem[a]=a&$FF",w3Pat:"$0300–$04FF 恒等样式",fill:"整窗填一个字节",
      junk:"mulberry32(junkSeed) 垃圾",extra:"[addr,val,…] 证人种字",status:"入口 status（默认 #$24）"},
    fillRule:"垃圾填充＝mulberry32(junk 种子)，**每个点都从种子重新起流**，先 $0000–$01FF "
      +"（每字节）再 $0300–$04FF；恒等样式＝mem[a]=a&$FF；fill＝整窗一个字节。三者互斥，"
      +"优先级 ctx.lo/hi ＞ 恒等样式 ＞ fill ＞ junk",
    writeOrder:["填两窗（垃圾／恒等样式／ctx.lo・hi）","extra 证人","$03CC+$19","$03CC+$1A",
      "$04","$05","$19","$1A"],
    readback:"模型输入＝种完之后从内存读回的值（$43,X 回绕的写后读别名因此自动进入现场）",
    exitRule:"出口类别＝span 内最后一条实际执行到的指令址；jsr $AE21 也算离开（本通道口径＝**首次**离开 span）",
    codeRule:"presence 码宽 5＝类别(0)+步数(2hex)+$04(2hex)；stage 码宽 25＝类别(0=臂1 1=臂2 2=RTS)"
      +"+步数(2hex)+$0E $0F $10 $11 $12 $23 $24 $25 $26 $27 $28 各 2hex",
    annulRule:"腿1 掩 #$94、腿2 掩 #$62，两腿都执行 ⇒ 出口 $04 = 入口 & #$94 & #$62 = **0**（湮灭律，G5）",
    sideGateRule:"腿门 lda #$01/cmp $19/bcc ⇒ 只有槽号 ≤1 才掩蔽（与 idiom 头注「唯 $19>$01 才做」方向相反；"
      +"本通道由机器裁决 G3，不改 idiom 文件）",
    aliasNote:"只有零页变址 $43,X 会回绕进 $23:$28 与标量单元 $04/$05/$19/$1A；$0063,X／$030F,X／$03CC,X "
      +"是绝对变址不回绕。X∈#$E0–#$E5 时头部乙读回头部甲刚写的单元（写后读），模型按指令序读，G8c/G8d 给证人",
    semanticNote:"可达域只有槽号 ≤7（实战带内 $19∈0..3、$1A∈1..7）；本通道证「给定输入机器怎么写」，"
      +"不证「哪些输入真能出现」（可达性属 P5b33/P5b34 取证带）。callee $AE21 及其后的记录行解释器不在本通道。",
    notJudged:["X≥$14 的绝对变址别名带在本通道没有观测器（腿门只放行槽号 ≤1）⇒ 只钉地址律不赋语义",
      "臂1 走 jsr 出口后是否再走臂2 不判（口径＝首次离开 span）",
      "callee $AE21／记录行解释器不在本通道视野",
      "实战带 advL4 内两条腿执行 0 次 ⇒ 双腿湮灭的可达性由其它带或网格承担"],
    nodesP:NODES_P.map(nodesRow),nodesS:NODES_S.map(nodesRow),
    fixEncoding:"fix 里 extra 是原样的 [addr,val,…] 数组（该层逐点相同）；null＝不种；"
      +"布尔原样；其余一字节整数",
    replay:"层行＝fix ⊕ fields 定宽串接的 inp ⇒ 重建 ctx ⇒ 按 writeOrder 种内存 ⇒ 读回 ⇒ "
      +"判定 ⇒ 与 codes 串逐字符相同；宽度 v04/v05/s19/s1a/cell19/cell1a/fill/status 各 2 hex、"
      +"junk 8 hex、extra（一对 addr,val）6 hex；整字段全为减号＝该单元不种",
    layers:LAYERS.map((L)=>({id:L.id,ru:L.ru,n:L.n,path:L.path,sweep:L.sweep,fixNote:L.fixNote,
      note:L.note,tags:L.pts.some((p)=>p.tag!==null),cls:L.cls,alias:L.alias||0,bad:L.bad,
      fields:L.enc.swept,fix:L.enc.fix})),
    counts:{points:gridExec,instrsPresence:G0P.instrs,instrsStage:G0S.instrs,
      machinePresence:MCOV.presence.size,machineStage:MCOV.stage.size,
      transPresence:TRANS.presence.size,transStage:TRANS.stage.size},
    gates:{scope:"grid",names:GRID_GATES.names,pass:GRID_GATES.pass,fail:GRID_GATES.fail,
      note:"本行只记网格闸门，与命令行是否带 --live 无关；实战带闸门（G12/G13）记在 live golden 的 head.gates"}});
  put({t:"raw",lo:"ph$"+hex(0x0ad70,5),hi:"ph$"+hex(0x0ae21,5),
    note:"扫描环调用站 ph$0ad70/ph$0ad73/ph$0ad78 ＋两 span 连续一段",
    hex:Buffer.from(PRG.subarray(0x0ad70,0x0ae21)).toString("hex")});
  for(const L of LAYERS){
    const E=L.enc;
    const o={t:"layer",id:L.id,ru:L.ru,n:L.n,path:L.path,fix:E.fix,fields:E.swept,
      inp:E.inp,codes:L.codes.join("")};
    if(L.path) o.paths=L.paths.join(",");
    if(L.pts.some((p)=>p.tag!==null)) o.tags=L.pts.map((p)=>p.tag===null?"":p.tag).join(",");
    put(o);
  }
  const cov=[]; for(const ru of ["presence","stage"]) for(const a of MCOV[ru])
    cov.push({ru,a:"ph$"+hex(a,5)});
  cov.sort((x,y)=>x.ru===y.ru?(x.a<y.a?-1:1):(x.ru<y.ru?-1:1));
  put({t:"cov",n:cov.length,rows:cov});
  fs.writeFileSync(OUT,LINES.join("\n")+"\n");
}
function writeLive(){
  if(!LIVESTAT.on) return;
  const LV=[];
  LV.push(JSON.stringify({t:"head",chan:"dd2-postgate-live/v1",batch:"P5c10",rom:ROM_MD5,
    src:"tools/postgate.js 产出的 [PE]/[PX]/[SM1]/[SM2]/[SE]/[X1]/[X2]/[XR]/[INT]",
    note:"入口现场 ⇒ 参照机重跑＋模型复算 ⟺ 观测出口；排除窗口＝入口→**出口事件**（stage 的出口钩在 "
      +"jsr $AE21 之前取现场，故 callee 内落中断不影响本次判定），窗口内有 [INT] ⇒ 不计并登记",
    exclude:["入口→出口窗口内有 [INT]","$0063+$19 或 $0063+$1A > $FF（读落在采集窗外）"],
    dedupKey:{presence:"$04/$19/$1A/$03CC[$19]/$03CC[$1A]",
      stage:"$05/$19/$1A＋两槽三连实际读值＋$0E..$12 入口值＋$23..$28 入口值"},
    replayFields:{presence:"v04/s19/s1a/cell19/cell1a ⇒ 五标量完全决定现场（其余内存填 0）",
      stage:"v04/v05/s19/s1a＋zp（$0000–$01FF）＋w3（$0300–$04FF）两窗原样 ⇒ 读者可脱离采集器复算；"
        +"去重键只比三连读值与入口格，故同键两次的完整窗口差异由 conflict 计数兜底（本批全 0）"},
    pCalls:LIVESTAT.tapes.reduce((a,t)=>a+t.pCalls,0),
    sCalls:LIVESTAT.tapes.reduce((a,t)=>a+t.sCalls,0),
    uniq:LIVESTAT.recs.length,
    mismatch:{pOut:LIVESTAT.tapes.reduce((a,t)=>a+t.pBadOut,0),
      pLeg:LIVESTAT.tapes.reduce((a,t)=>a+t.pBadLeg,0),
      sCls:LIVESTAT.tapes.reduce((a,t)=>a+t.sBadCls,0),
      sCells:LIVESTAT.tapes.reduce((a,t)=>a+t.sBadCells,0),
      model:LIVESTAT.tapes.reduce((a,t)=>a+t.pBadModel+t.sBadModel,0),
      conflict:LIVESTAT.tapes.reduce((a,t)=>a+t.pConflict+t.sConflict,0)},
    notCounted:{pInt:LIVESTAT.tapes.reduce((a,t)=>a+t.pInt,0),
      sInt:LIVESTAT.tapes.reduce((a,t)=>a+t.sInt,0),
      sOut:LIVESTAT.tapes.reduce((a,t)=>a+t.sOut,0)},
    gates:{scope:"live",names:gateRes.slice(GRID_GATES.names.length).map((g)=>g.name),
      pass:gateRes.slice(GRID_GATES.names.length).filter((g)=>g.ok).length,
      fail:gateRes.slice(GRID_GATES.names.length).filter((g)=>!g.ok).length}}));
  for(const r of LIVESTAT.recs) LV.push(JSON.stringify(Object.assign({t:"u"},r)));
  for(const t of LIVESTAT.tapes) LV.push(JSON.stringify(Object.assign({t:"tape"},t)));
  fs.writeFileSync(OUTL,LV.join("\n")+"\n");
}
/* ── 收尾 ───────────────────────────────────────────────────────────────────── */
GRID_GATES={names:gateRes.map((g)=>g.name),pass:gateRes.filter((g)=>g.ok).length,
  fail:gateRes.filter((g)=>!g.ok).length};
live();
writeTape();
writeLive();
{ const shaFile=(f)=>crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
  const gp=gateRes.filter((g)=>g.ok).length, gf=gateRes.length-gp;
  console.log("");
  console.log("GATE "+(gf===0?"PASS":"FAIL")+" "+gp+"/"+gateRes.length+"  网格 "+gridExec
    +" 点  实战 "+(LIVESTAT.on?LIVESTAT.tapes.reduce((a,t)=>a+t.pCalls+t.sCalls,0)+" 次调用":"未挂 --live")
    +"  用时 "+((Date.now()-T0)/1000).toFixed(1)+" s");
  console.log(path.basename(OUT)+"  "+fs.statSync(OUT).size+" B  sha256="+shaFile(OUT));
  if(LIVESTAT.on) console.log(path.basename(OUTL)+"  "+fs.statSync(OUTL).size+" B  sha256="+shaFile(OUTL));
  if(gf!==0) process.exitCode=1; }
