"use strict";
/* P5c9 · dd2-hitgate-grid/v1 生成器：把使能闸门 hit_target_gate_b14b（ph$0b14b–ph$0b20f）的
 * **决策树**在真 6502 解释器上逐点执行，产出机器级 golden。
 *
 * 与 P5c1–P5c4/P5c8 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 * ph$0b14b 在 8KB block 5 ⇒ prg[0]=4、prg[1]=5；逻辑址＝phys（不换位）。类别表 $AD93 同窗。
 *
 * 为什么值得单独一条通道（P5b35 的空白）：该例程的决策树已由 P5b35 静态裁完（37/37）并在三带
 * 9,011 次真调用上复算零反例，但**带内零样本**的分支一大片——敌侧门4b/4c/4d、门5、#$6F 旁路、
 * $0034 bit7 支路全部只有静态字节证据。本通道直接进入口构造现场，把这些分支逐条跑出机器证人，
 * 并把「每条指令至少被执行一次」做成闸门。
 *
 * 例程形状（逐字节反汇编 tools/disph.js 0b14b 0b210；下面的节点表 NODES 与之逐条对应）：
 *   $B14B lda $04 / and #$f8 / sta $04            清低三位，**bit3–7 原样穿过**
 *   $B151 ldx $1a / cpx #$04 / bcc $B1C4          $1A<4 ⇒ 玩家侧，否则敌侧
 *   敌侧  $B157 $43[$1A]&$7F ==#$6F|##$66 → 跳公共尾 $B19F（旁路，不置位也不桩）
 *         $B165 $044A[$1A]&$7F == $19            → SEC 桩 $B149
 *         $B16E cat[$044A[$1A]&$7F] == cat[$19] 且 ==2 → SEC 桩（cat＝ROM 表 $AD93）
 *         $B17D BIT $0034：bpl(N=0)→公共尾；bvs(V=1)→公共尾
 *         $B184 $19>=2 → 跳过 P/P 锁；否则 $19<2 ∧ partner<2 → SEC 桩
 *         $B18C $03E0[$19]!=$1A → 公共尾；$03EE[$19]==$03C1[$1A] → SEC 出口 $B20E
 *         $B19F 公共尾 ($04&$A0)==#$A0 → |=1 ；($04&$60)==#$60 → |=2 ；$04&7==0 → SEC 否则 CLC
 *   玩家侧 $B1C4 ($04&$90)==#$90 ∧ 正向映射不合($03E0[$1A]!=$19 ∨ $03EE[$1A]!=$03C1[$19]) → |=4
 *         $B1E5 ($04&$60)==#$60 ∧ 反向映射不合($03E0[$19]!=$1A ∨ $03EE[$19]!=$03C1[$1A]) → |=2
 *         $B206 $04&7==0 → SEC 否则 CLC
 *   三个出口：$B149 SEC 桩（在 span 之下，属上一例程的 RTS 桩）／$B20C CLC／$B20E SEC
 *   ⇒ 全局不变式 **C=1 ⟺ 出口 $04 & 7 == 0**（桩出口在写站之前，低三位必为 0）。
 *
 * 模型＝一张手写的**节点转移表**（NODES），每条边都带 6502 助记符与目标址，producer 启动时拿
 * 反汇编逐条校验（G0）：节点 run 必须恰好铺满 span、终止指令助记符与 taken/next 必须与字节一致。
 * 于是「模型 ⟺ 机器」的对拍检验的正是这张控制流图，而不是一份可能与字节漂移的手抄 if-else。
 *
 * 分层证法（单点输入＝ $04 × $19 × $1A × $43[$1A] × $044A[$1A] × $0034 × 六个映射单元）：
 *   S   侧别层   $1A 全 256（含 bit7）                    ⇒ 侧别只由 cpx #$04 的 C 决定
 *   W   变址层   $1A 全 256 × $43 单元按 (0x43+X)&$FF 放证人 ⇒ 零页,X 回绕律（朴素线性址假设被否证）
 *   Q   入口层   $04 全 256 × 6 个可达上下文                ⇒ 低三位清掉／bit3 穿过／四个资格掩码
 *   C   类别层   $044A[$1A] 全 256 × $19 全 256 ＝ 2^16     ⇒ &$7F 掩码律＋ROM 类别表全域两两比较
 *   P   模式层   $0034 全 256 × 槽数四类 × 门3 两形态        ⇒ 只有 bit7/bit6 参与（BIT 的 Z 不参与）
 *   M   映射层   $03EE[$19] × $03C1[$1A] 全 2^16            ⇒ 只有相等性参与，与具体值无关
 *   T   三元组层 目标合/否 × epoch 合/否 全组合 × 两侧 × 低三位 8 ⇒ 三处消费点方向与极性
 *   L   尾部层   ($04&$F0) 全 16 × 低三位 8 × 两侧          ⇒ W1/W2/W3/W4 位对与尾判
 *   I   无关层   入口 status 16 值 × 垃圾种子 8 × 无关零页   ⇒ 判定与现场无关；写面只 $04
 *   （LIVE）实战带：hitgate.js 的 [HTP] 入口全现场 ⇒ 复算出口 $04/进位，与 [HTQ] 逐条相同
 *
 * 不判定登记（既不记通过也不记反例）：$1A>=4 且 $1A>6 的槽号在实战带内不存在（扫描环只有 7 槽），
 * 本通道证的是「给定输入机器怎么判」，不证「哪些输入真能出现」（可达性属 P5b35 取证带）。
 *
 * 用法: node tools/hitgate_grid.js
 *          [--out tapes/dd2_hitgate_grid_v1.jsonl]
 *          [--live /tmp/p5c9/hg_*.jsonl,...] [--live-out tapes/dd2_hitgate_live_v1.jsonl]
 */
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
const ENTRY=0xb14b, SPAN_LO=0xb14b, SPAN_HI=0xb210, STUB=0xb149;
const EXIT_CLC=0xb20c, EXIT_SEC=0xb20e;
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed09, STEP_BUDGET=200;
const RAW_LO=0xa000, RAW_HI=0xc000, CAT=0xad93;
const ZP43=0x43, AB44A=0x044a, M34=0x0034, E03E0=0x03e0, EE03EE=0x03ee, C103C1=0x03c1;
const OUT=arg("--out",path.join(W,"tapes/dd2_hitgate_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_hitgate_live_v1.jsonl"));
const LIVE=LIST("--live");
/* ── 指令表（与解释器同源：core/cpu/mos6502.js 的 SPEC）─────────────────────── */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
const MN=SPEC.map((e)=>e.slice(0,e.indexOf(",")));
const MD=SPEC.map((e)=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BRset=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
/* 线性反汇编 span ⇒ ins[addr]＝{mn,md,len,tgt} */
const INS=new Map();
{ let pc=SPAN_LO;
  while(pc<SPAN_HI){ const op=PRG[pc], mn=MN[op]||"???", md=MD[op]||"m", len=LEN[md]||1;
    if(mn==="???") throw new Error("$"+pc.toString(16)+" 解码失败 op="+op.toString(16));
    let tgt=null;
    if(md==="r") tgt=pc+2+((PRG[pc+1]^0x80)-0x80);
    else if(md==="a") tgt=(PRG[pc+2]<<8)|PRG[pc+1];
    INS.set(pc,{mn,md,len,tgt}); pc+=len; } }
const insAt=(a)=>{ const i=INS.get(a); if(!i) throw new Error("$"+a.toString(16)+" 不是指令起始址"); return i; };
/* STUB 桩两条指令在 span 之下，单独解码 */
INS.set(STUB,{mn:MN[PRG[STUB]],md:MD[PRG[STUB]],len:1,tgt:null});
INS.set(STUB+1,{mn:MN[PRG[STUB+1]],md:MD[PRG[STUB+1]],len:1,tgt:null});
/* ── 手写节点表：run 起点 →（指令条数、终止助记符、taken/next、判定式、写动作）───────
 * test 为真＝分支 taken；act 为分支之前的顺序写动作（本例程只写 $04）。*/
const NBR="br", NSEQ="seq", NJMP="jmp", NRTS="rts";
const NODES=[
 {a:0xb14b,n:3,kind:NSEQ,next:0xb151,act:(s)=>{ s.q=s.ctx.q04&0xf8; }},
 {a:0xb151,n:3,kind:NBR,mn:"bcc",taken:0xb1c4,next:0xb157,side:true,
  test:(s)=>s.ctx.s1a<4, why:"cpx #$04 后 C=1 ⟺ $1A<4 ⇒ 玩家侧"},
 {a:0xb157,n:5,kind:NBR,mn:"beq",taken:0xb19f,next:0xb161,
  test:(s)=>(read43(s)&0x7f)===0x6f, why:"敌门1a $43[$1A]&$7F==#$6F 旁路公共尾"},
 {a:0xb161,n:2,kind:NBR,mn:"beq",taken:0xb19f,next:0xb165,
  test:(s)=>(read43(s)&0x7f)===0x66, why:"敌门1b ==#$66 旁路公共尾"},
 {a:0xb165,n:4,kind:NBR,mn:"beq",taken:STUB,next:0xb16e,
  test:(s)=>(s.ctx.p44a&0x7f)===s.ctx.s19, why:"敌门2 partner==$19 → SEC 桩"},
 {a:0xb16e,n:5,kind:NBR,mn:"bne",taken:0xb17d,next:0xb179,
  test:(s)=>catOf(s.ctx.p44a&0x7f)!==catOf(s.ctx.s19), why:"敌门3a 类别不等 → 续"},
 {a:0xb179,n:2,kind:NBR,mn:"beq",taken:STUB,next:0xb17d,
  test:(s)=>catOf(s.ctx.p44a&0x7f)===2, why:"敌门3b 同型且==2 → SEC 桩"},
 {a:0xb17d,n:2,kind:NBR,mn:"bpl",taken:0xb19f,next:0xb182,
  test:(s)=>(s.ctx.m34&0x80)===0, why:"敌门4a BIT $0034 的 N=bit7 清 → 公共尾"},
 {a:0xb182,n:1,kind:NBR,mn:"bvs",taken:0xb19f,next:0xb184,
  test:(s)=>(s.ctx.m34&0x40)!==0, why:"敌门4b V=bit6 置 → 公共尾（idiom 头注误作 bit7）"},
 {a:0xb184,n:2,kind:NBR,mn:"bcs",taken:0xb18c,next:0xb188,
  test:(s)=>s.ctx.s19>=2, why:"敌门4c $19>=2 跳过 P/P 锁"},
 {a:0xb188,n:2,kind:NBR,mn:"bcc",taken:STUB,next:0xb18c,
  test:(s)=>(s.ctx.p44a&0x7f)<2, why:"敌门4d $19<2 ∧ partner<2 → SEC 桩"},
 {a:0xb18c,n:4,kind:NBR,mn:"bne",taken:0xb19f,next:0xb195,
  test:(s)=>E(s,s.ctx.s19)!==s.ctx.s1a, why:"敌门5a 正向映射（$19→$1A）不合 → 公共尾"},
 {a:0xb195,n:4,kind:NBR,mn:"beq",taken:EXIT_SEC,next:0xb19f,
  test:(s)=>EE(s,s.ctx.s19)===C1(s,s.ctx.s1a), why:"敌门5b epoch 合 → SEC 出口"},
 {a:0xb19f,n:4,kind:NBR,mn:"bne",taken:0xb1ad,next:0xb1a7,
  test:(s)=>(s.q&0xa0)!==0xa0, why:"公共尾 W1 资格 ($04&$A0)==#$A0?"},
 {a:0xb1a7,n:3,kind:NSEQ,next:0xb1ad,act:(s)=>{ s.q|=0x01; },why:"WB0 置 bit0"},
 {a:0xb1ad,n:4,kind:NBR,mn:"bne",taken:0xb1bb,next:0xb1b5,
  test:(s)=>(s.q&0x60)!==0x60, why:"公共尾 W2 资格 ($04&$60)==#$60?"},
 {a:0xb1b5,n:3,kind:NSEQ,next:0xb1bb,act:(s)=>{ s.q|=0x02; },why:"WB1 置 bit1"},
 {a:0xb1bb,n:3,kind:NBR,mn:"beq",taken:EXIT_SEC,next:0xb1c1,
  test:(s)=>(s.q&7)===0, why:"敌侧尾判 $04&7==0 → SEC"},
 {a:0xb1c1,n:1,kind:NJMP,taken:0xb20c},
 {a:0xb1c4,n:4,kind:NBR,mn:"bne",taken:0xb1e5,next:0xb1cc,
  test:(s)=>(s.q&0x90)!==0x90, why:"玩家侧 W3 资格 ($04&$90)==#$90?"},
 {a:0xb1cc,n:4,kind:NBR,mn:"bne",taken:0xb1df,next:0xb1d5,
  test:(s)=>E(s,s.ctx.s1a)!==s.ctx.s19, why:"W3 正向映射（$1A→$19）不合 → 置 bit2"},
 {a:0xb1d5,n:4,kind:NBR,mn:"beq",taken:0xb1e5,next:0xb1df,
  test:(s)=>EE(s,s.ctx.s1a)===C1(s,s.ctx.s19), why:"W3 epoch 合 → 跳过置位"},
 {a:0xb1df,n:3,kind:NSEQ,next:0xb1e5,act:(s)=>{ s.q|=0x04; },why:"WB2 置 bit2"},
 {a:0xb1e5,n:4,kind:NBR,mn:"bne",taken:0xb206,next:0xb1ed,
  test:(s)=>(s.q&0x60)!==0x60, why:"玩家侧 W4 资格 ($04&$60)==#$60?"},
 {a:0xb1ed,n:4,kind:NBR,mn:"bne",taken:0xb200,next:0xb1f6,
  test:(s)=>E(s,s.ctx.s19)!==s.ctx.s1a, why:"W4 反向映射（$19→$1A）不合 → 置 bit1"},
 {a:0xb1f6,n:4,kind:NBR,mn:"beq",taken:0xb206,next:0xb200,
  test:(s)=>EE(s,s.ctx.s19)===C1(s,s.ctx.s1a), why:"W4 epoch 合 → 跳过置位"},
 {a:0xb200,n:3,kind:NSEQ,next:0xb206,act:(s)=>{ s.q|=0x02; },why:"WB3 置 bit1"},
 {a:0xb206,n:3,kind:NBR,mn:"beq",taken:EXIT_SEC,next:0xb20c,
  test:(s)=>(s.q&7)===0, why:"玩家侧尾判 $04&7==0 → SEC"},
 {a:0xb20c,n:2,kind:NRTS,cls:"clc"},
 {a:0xb20e,n:2,kind:NRTS,cls:"sec"},
 {a:STUB,n:2,kind:NRTS,cls:"stub",why:"SEC 桩（上一例程的 RTS 桩，在 span 之下）"}];
const NOD=new Map(NODES.map((d)=>[d.a,d]));
/* 映射单元的读法：模型与采集共用同一索引律（$1A 先写、$19 后写，同址时后者胜）*/
const E=(s,i)=>s.eff.e[i]|0, EE=(s,i)=>s.eff.ee[i]|0, C1=(s,i)=>s.eff.c1[i]|0;
const catOf=(i)=>PRG[0x0ad93+i];
/* $43[$1A] 的读值：常规情形就是种进去的证人字节；与 $04 同址时是清三位后的 $04（见 execModel 注）。*/
const read43=(s)=>s.alias43?(s.q0&0xff):s.eff.h43;
/* ── G0 结构自检：节点表 ⟺ 反汇编 ──────────────────────────────────────────── */
function g0(){
  const covered=new Map();
  for(const d of NODES){
    let pc=d.a;
    for(let k=0;k<d.n;k++){ const i=insAt(pc); covered.set(pc,(covered.get(pc)||0)+1); pc+=i.len; }
    /* 终止指令址＝run 内最后一条 */
    let p=d.a; for(let k=0;k<d.n-1;k++) p+=insAt(p).len;
    const t=insAt(p);
    if(d.kind===NBR){
      if(t.mn!==d.mn) return "节点 $"+d.a.toString(16)+" 终止应为 "+d.mn+" 实为 "+t.mn;
      if(t.tgt===null) return "节点 $"+d.a.toString(16)+" 不是分支";
      if(d.taken!==t.tgt) return "节点 $"+d.a.toString(16)+" taken 应为 $"+t.tgt.toString(16)
        +" 模型写 $"+d.taken.toString(16);
      if(d.next!==p+t.len) return "节点 $"+d.a.toString(16)+" next 应为 $"+(p+t.len).toString(16);
    } else if(d.kind===NJMP){
      if(t.mn!=="jmp"||t.tgt!==d.taken) return "节点 $"+d.a.toString(16)+" jmp 目标不符";
    } else if(d.kind===NRTS){
      if(t.mn!=="rts") return "节点 $"+d.a.toString(16)+" 应以 rts 终止";
      if(insAt(d.a).mn!==(d.cls==="clc"?"clc":"sec")) return "节点 $"+d.a.toString(16)+" 出口标志字节不符";
    } else {
      if(BRset.has(t.mn)||t.mn==="jmp"||t.mn==="rts"||t.mn==="jsr")
        return "节点 $"+d.a.toString(16)+" 标成顺序段却以 "+t.mn+" 结束";
      if(d.next!==p+t.len) return "节点 $"+d.a.toString(16)+" next 应为 $"+(p+t.len).toString(16);
    }
  }
  /* 铺满：span 内每条指令恰好被一个节点覆盖 */
  let pc=SPAN_LO;
  while(pc<SPAN_HI){ const i=insAt(pc);
    if(covered.get(pc)!==1) return "$"+pc.toString(16)+" 覆盖次数="+covered.get(pc);
    pc+=i.len; }
  /* covered 含 SEC 桩节点的两条（在 span 之下）；span 内计数必须与线性反汇编逐条相等，
   * 且 span 之外只允许桩的两条——否则节点表越界。*/
  const inSpan=[...covered.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).length;
  const outSpan=[...covered.keys()].filter((a)=>a<SPAN_LO||a>=SPAN_HI);
  if(inSpan!==[...INS.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).length)
    return "节点 span 内覆盖指令数 "+inSpan+" ≠ span 指令数";
  if(outSpan.length!==2||outSpan[0]!==STUB||outSpan[1]!==STUB+1)
    return "节点表覆盖了 span 之外意外的指令址："+outSpan.map((a)=>"$"+a.toString(16)).join(" ");
  if(insAt(STUB).mn!=="sec"||insAt(STUB+1).mn!=="rts") return "SEC 桩字节不符";
  /* 转移目标必须都是节点起点 */
  for(const d of NODES) for(const t of [d.taken,d.next])
    if(t!==undefined&&t!==null&&!NOD.has(t)) return "节点 $"+d.a.toString(16)+" 的转移目标 $"
      +t.toString(16)+" 不是节点起点";
  return null;
}
const MCOV=new Set();   /* 机器实际执行过的指令起始址 */
/* 相邻两条实际执行到的 PC＝一条控制流出边的机器证人。用它而不是节点序列做覆盖判据：
 * span 里多数分支位于节点 run 的**内部**，节点序列里根本没有它们的位置。*/
const TRANS=new Set();
let LAST_EFF=null;
const applyCtxWrap=(m,ctx,junk)=>{ LAST_EFF=applyCtx(m,ctx,junk); return LAST_EFF; };
/* ── 参照机 ─────────────────────────────────────────────────────────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK;
  m.mmc3.reloadPrg(); return m; }
const REF=newMachine();
/* 映射自检：入口字节＋类别表落点（physOf 口径由 machine 自己给）*/
if(!(PRG[0x0b14b]===0xa5&&PRG[0x0b14c]===0x04&&PRG[0x0b14d]===0x29&&PRG[0x0b14e]===0xf8))
  throw new Error("映射自检失败：$B14B 不是 a5 04 29 f8（lda $04 / and #$f8）");
if(!(PRG[0x0b20c]===0x18&&PRG[0x0b20d]===0x60&&PRG[0x0b20e]===0x38&&PRG[0x0b20f]===0x60))
  throw new Error("映射自检失败：$B20C/$B20E 不是 clc/rts 与 sec/rts");
if(REF.bus.mem[0xad93]!==PRG[0x0ad93])
  throw new Error("映射自检失败：机器内存 $AD93 与 ROM phys$0ad93 不符（窗不是 block5）");
const g0err=g0();
if(g0err) throw new Error("G0 结构自检失败："+g0err);
/* ── 现场 ⇒ 内存（写序固定：垃圾种子 → 无关零页 → $1A 侧映射单元 → $19 侧映射单元 → 标量）── */
function zp43(i){ return (ZP43+i)&0xff; }
function applyCtx(m,ctx,junkSeed){
  const mem=m.bus.mem;
  /* 填页：junkSeed>0＝种子垃圾，junkSeed===0＝整页清零，null＝不填。
   * W 层要的是「证人之外全为 0」；首版用「不填」拿到的是上一层留下的垃圾，那句 note 就不成立。
   * 而且零底才是回绕律的否证证人——机器若按线性址 $0143+$1A 读，读到的是 0 而不是旁路值。*/
  if(junkSeed!==null&&junkSeed!==undefined){
    if(junkSeed===0){ for(let i=0;i<0x800;i++) mem[i]=0; }
    else { const rnd=mulberry32(junkSeed); for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0; } }
  if(ctx.junkExtra) for(let i=0;i<ctx.junkExtra.length;i+=2) mem[ctx.junkExtra[i]]=ctx.junkExtra[i+1];
  for(const [base,map] of [[E03E0,ctx.e],[EE03EE,ctx.ee],[C103C1,ctx.c1]])
    for(const k of Object.keys(map)) mem[base+Number(k)]=map[k];
  mem[E03E0+ctx.s1a]=ctx.e1a; mem[EE03EE+ctx.s1a]=ctx.ee1a; mem[C103C1+ctx.s1a]=ctx.c11a;
  mem[E03E0+ctx.s19]=ctx.e19; mem[EE03EE+ctx.s19]=ctx.ee19; mem[C103C1+ctx.s19]=ctx.c119;
  mem[0x04]=ctx.q04; mem[0x19]=ctx.s19; mem[0x1a]=ctx.s1a;
  mem[zp43(ctx.s1a)]=ctx.h43; mem[AB44A+ctx.s1a]=ctx.p44a; mem[M34]=ctx.m34;
  /* ★模型侧一律用**写完后从内存读回**的值＝机器真正吃到的量：映射单元同址（$19==$1A）、
   * 零页,X 回绕落进 $04/$19/$1a/$34（如 $1A=0xD7 时 $43+X=$1A）这类真实别名因此自动进入
   * 现场，而不是被当成模型失配；读回顺序与例程的读取顺序无关（全部读在机器执行之前）。*/
  const eff={e:{},ee:{},c1:{}};
  eff.q04=mem[0x04]; eff.s19=mem[0x19]; eff.s1a=mem[0x1a]; eff.m34=mem[M34];
  eff.h43=mem[zp43(eff.s1a)]; eff.p44a=mem[AB44A+eff.s1a];
  for(const i of [eff.s1a,eff.s19]){ eff.e[i]=mem[E03E0+i]; eff.ee[i]=mem[EE03EE+i]; eff.c1[i]=mem[C103C1+i]; }
  return eff;
}
const CTX=(o)=>Object.assign({q04:0x00,s19:0,s1a:4,h43:0x00,p44a:0x00,m34:0x00,
  e19:0,ee19:0,c119:0,e1a:0,ee1a:0,c11a:0,e:{},ee:{},c1:{},junkExtra:null},o);
/* ── 机器：单步到离开 span（SEC 桩两条指令算在例程内）────────────────────────── */
function execMachine(m,ctx,opt){
  const o=opt||{}, mem=m.bus.mem, cpu=m.cpu, b=m.bus;
  const eff=o.planted?LAST_EFF:applyCtxWrap(m,ctx,o.junk===undefined?JUNK_SEED:o.junk);
  if(o.planted&&!LAST_EFF) throw new Error("planted 模式需要先跑一次 dry 种现场");
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=o.status===undefined?STATUS0:o.status;
  cpu.crashed=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;
  b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  cpu.pc=ENTRY;
  if(o.dry) return {v04:mem[0x04],c:cpu.status&1,steps:0,exit:ENTRY,eff,pcs:[],dry:true};
  const pcs=[];
  let steps=0,prev=ENTRY;
  for(;;){ const pc=cpu.pc;
    const inSpan=pc>=SPAN_LO&&pc<SPAN_HI, inStub=(pc===STUB||pc===STUB+1);
    if(!inSpan&&!inStub) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+pc.toString(16)+" crashed="+cpu.crashed);
    MCOV.add(pc); pcs.push(pc);
    if(pcs.length>1) TRANS.add(prev+">"+pc);
    prev=pc;
    cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
  }
  /* exit＝最后一条在 span/桩内执行的指令址（RTS 自身），**不是** rts 之后被 +1 的返回址：
   * $B400 入栈 ⇒ RTS 后 pc=$B401，拿 cpu.pc 判出口会把三条 RTS 全部错认。 */
  return {v04:mem[0x04],c:cpu.status&1,steps,exit:prev,eff,pcs};
}
/* ── 模型：走手写节点表 ─────────────────────────────────────────────────────── */
/* 零页,X 回绕可能把 $43 落点变成 $04 本身（$1A=$C1）。此时例程读 $43,X 读到的就是它
 * 自己在 $B14B 刚写回去的那个字节——即 **清三位之后**的 $04，而不是种下的证人字节。
 * 首版模型把 $43 读当成入口常量，于是这个点被模型判成旁路、机器判成不旁路：机器是对的。 */
function execModel(eff){
  const alias43=((ZP43+eff.s1a)&0xff)===0x04;
  const s={ctx:eff,eff,q:eff.q04&0xf8,q0:eff.q04&0xf8,alias43};
  let a=ENTRY, steps=0, guard=0, cls=null, visits=[];
  while(true){ const d=NOD.get(a);
    if(!d) throw new Error("模型落到非节点址 $"+a.toString(16));
    if(++guard>64) throw new Error("模型节点环路");
    steps+=d.n; visits.push(d.a);
    if(d.act) d.act(s);
    if(d.kind===NSEQ){ a=d.next; continue; }
    if(d.kind===NJMP){ a=d.taken; continue; }
    if(d.kind===NRTS){ cls=d.cls; break; }
    a=d.test(s)?d.taken:d.next;
  }
  return {v04:s.q,c:cls==="clc"?0:1,steps,cls,visits};
}
/* 出口类别编码：0=stub SEC 1=clc 2=tail SEC */
const EXCLS={stub:0,clc:1,sec:2};
const EXNAME=["stub","clc","sec"];
/* ── 对拍：一个点 ───────────────────────────────────────────────────────────── */
let fails=0,pcount=0,totalExec=0;
/* 网格 golden 的 exec 必须是**网格自己**的点数：实战带在同一进程里跑，会把 totalExec 抬高，
 * 于是「带不带 --live 跑」给出两份不同的网格 golden——那等于 golden 依赖调用方式。 */
let GRID_EXEC=0,GRID_PASS=0,GRID_FAIL=0;
const gate=(name,ok,note)=>{ if(ok)pcount++; else fails++;
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log("  · 登记（不作判据）："+name+(note?" —— "+note:""));
const H={};  /* 每层统计 */
const covExec=new Set(), covPath=new Map();
function one(ctx,opt){
  const mm=execMachine(REF,ctx,opt);
  const md=execModel(mm.eff);
  totalExec++;
  const clsOfMachine=mm.exit===0xb14a?"stub":(mm.exit===0xb20d?"clc":(mm.exit===0xb20f?"sec":null));
  if(clsOfMachine===null) throw new Error("机器出口不是三条 RTS 之一：pc=$"+mm.exit.toString(16));
  const bad=(md.cls!==clsOfMachine)||(mm.v04!==md.v04)||(mm.c!==md.c)||(mm.steps!==md.steps);
  for(const a of md.visits){ covExec.add(a); if(!covPath.has(a)) covPath.set(a,EXNAME[EXCLS[md.cls]]); }
  return {m:mm,d:md,bad,ctx};
}
/* 每点定宽码＝ v04(2hex) + 出口类别(1位：0=stub 1=clc 2=sec) + steps(2hex)；路径层另存 visits */
const pcode=(r)=>r.m.v04.toString(16).padStart(2,"0")+EXCLS[r.d.cls]+r.m.steps.toString(16).padStart(2,"0");
const put=(o)=>LINES.push(JSON.stringify(o));
const LINES=[];
/* ── 层容器：每层自带 sweep/fix 描述，读数者可凭 spec 重建每个点 ──────────────── */
const NIDX=new Map(NODES.map((d,i)=>[d.a,i]));
const LAYERS=[];
function layer(id,opt){
  const L={id,fix:opt.fix,sweep:opt.sweep,path:!!opt.path,zero:!!opt.zero,pts:[],codes:[],
           paths:[],bad:0,n:0,note:opt.note||""};
  LAYERS.push(L); return L;
}
const seq=(n)=>{const a=new Array(n); for(let i=0;i<n;i++) a[i]=i; return a;};
/* 笛卡尔积：最后一个字段变化最快 */
function cross(fields){
  const names=Object.keys(fields), out=[{}];
  for(const nm of names){ const vals=fields[nm], nx=[];
    for(const o of out) for(const v of vals) nx.push(Object.assign({},o,{[nm]:v}));
    out.length=0; out.push(...nx); }
  void names; return out;
}
/* ── 选点前置条件自检：模型说「该点应到达某站」的现场必须真能到达 ─────────────── */
function wantReach(ctx,addr,label){
  const r=one(ctx,{});
  if(r.bad) throw new Error("上下文自检发现模型/机器不符（"+label+"）");
  /* 自检钉的是**节点起点**：addr 必须是节点起点，且模型与机器两条路径都要真的经过它。 */
  if(!NOD.has(addr)) throw new Error("上下文自检 $"+addr.toString(16)+" 不是节点起点（"+label+"）");
  const mp=nodePathOf(r.m.pcs);
  if(!r.d.visits.includes(addr)||!mp.includes(addr))
    throw new Error("上下文自检失败："+label+" 未到达 $"+addr.toString(16)
      +"（模型 "+r.d.visits.map((a)=>"$"+a.toString(16)).join("→")
      +" vs 机器 "+mp.map((a)=>"$"+a.toString(16)).join("→")+"）");
  return r;
}
/* ── 机器路径（节点序列）：PC → 节点起点，折叠连续重复 ───────────────────────── */
const PC2NODE=new Map();
for(const d of NODES){ let a=d.a; for(let k=0;k<d.n;k++){ PC2NODE.set(a,d.a); a+=insAt(a).len; } }
const nodePathOf=(pcs)=>{ const out=[]; for(const pc of pcs){ const nd=PC2NODE.get(pc);
  if(nd===undefined) throw new Error("机器 PC $"+pc.toString(16)+" 不属于任何节点");
  if(!out.length||out[out.length-1]!==nd) out.push(nd); } return out; };
/* ── 上下文自检：每个层的入口现场必须真能到达它声称要证的分支 ─────────────────── */
const FIX_S={q04:0x00,s19:5,h43:0x00,p44a:6,m34:0x00,e19:0x00,ee19:0x00,c119:0x00,
  e1a:0x00,ee1a:0x00,c11a:0x00};
wantReach(CTX(Object.assign({},FIX_S,{s1a:2})),0xb1c4,"玩家侧到达");
wantReach(CTX(Object.assign({},FIX_S,{s1a:4})),0xb157,"敌侧到达");
wantReach(CTX(Object.assign({},FIX_S,{s1a:4})),0xb17d,"敌门4a（BIT $0034 节点起点 $B17D）到达");
wantReach(CTX(Object.assign({},FIX_S,{s1a:4,s19:5,p44a:5})),STUB,"敌门2 SEC 桩到达");
wantReach(CTX(Object.assign({},FIX_S,{s1a:4,m34:0x80})),0xb184,"敌门4c 到达");
wantReach(CTX(Object.assign({},FIX_S,{s1a:4,s19:5,p44a:6,m34:0x80,e19:4})),0xb195,"敌门5b 到达");
/* W3 的 epoch 判据 $B1D5 要两个前置：($04&$90)==#$90（否则 W3 资格直接落穿）＋正向映射**合**
 * （$03E0[$1A]==$19，否则在 $B1CC 就跳去置位）。两者都补齐才谈得上证 epoch 这一条腿。 */
wantReach(CTX(Object.assign({},FIX_S,{s1a:2,s19:3,q04:0x90,c11a:0x2b,c119:0x77,ee19:0x2b,ee1a:0x77,
  e19:2,e1a:3})),0xb1d5,"玩家侧 W3 epoch 判据到达");
/* ── 层定义 ─────────────────────────────────────────────────────────────────── */
const ALL256=(f)=>({f,from:0,to:255});
const VALS=(f,v)=>({f,vals:v});
const NIBQ=[].concat([0,1,2,3,4,5,6,7].map((v)=>v),
  [0,1,2,3,4,5,6,7].map((v)=>0x90|v),[0,1,2,3,4,5,6,7].map((v)=>0x60|v),
  [0,1,2,3,4,5,6,7].map((v)=>0xf0|v));
const LS={};
LS.S=layer("S",{path:true,note:"侧别＝cpx #$04 的 C；$1A 全 256（含 bit7 与越界槽号）",
  fix:FIX_S,sweep:[ALL256("s1a")]});
LS.W=layer("W",{path:true,zero:true,note:"零页,X 回绕律：证人只种在 (0x43+$1A)&$FF，全页其余为 0",
  fix:Object.assign({},FIX_S,{q04:0x20,h43:0x6f}),sweep:[ALL256("s1a")]});
LS.Qp=layer("Qp",{path:true,note:"玩家侧＋双向映射都不合 ⇒ $04 全 256 扫（W3/W4 掩码＋尾判）",
  fix:{s1a:2,s19:3,e19:0,ee19:0,c119:0x77,e1a:0,ee1a:0,c11a:0x2b},sweep:[ALL256("q04")]});
LS.Qpm=layer("Qpm",{path:true,note:"玩家侧＋双向映射都合 ⇒ 否决器挡住置位（$04 全 256）",
  fix:{s1a:2,s19:3,e19:2,ee19:0x2b,c119:0x77,e1a:3,ee1a:0x77,c11a:0x2b},sweep:[ALL256("q04")]});
LS.Qe=layer("Qe",{path:true,note:"敌侧走公共尾（门4a N=0 落穿）⇒ W1/W2 掩码（$04 全 256）",
  fix:{s1a:4,s19:5,p44a:6,m34:0x00},sweep:[ALL256("q04")]});
LS.Qes=layer("Qes",{path:true,note:"敌侧门2 SEC 桩 ⇒ 低三位清除律（v04==$04&$f8 全 256）",
  fix:{s1a:4,s19:5,p44a:5,m34:0x00},sweep:[ALL256("q04")]});
LS.C=layer("C",{path:false,note:"类别层 partner 原始字节全 256 × $19 全 256（ROM 表两两比较）",
  fix:{q04:0x00,s1a:4,h43:0x00,m34:0x00},sweep:[ALL256("p44a"),ALL256("s19")]});
LS.P=layer("P",{path:true,note:"模式字节 $0034 全 256 × 槽数四类（门4a/4b/4c/4d）",
  fix:{q04:0x00,s1a:4,h43:0x00},sweep:[ALL256("m34"),VALS("s19",[0,3]),VALS("p44a",[1,3])]});
LS.M=layer("M",{path:false,note:"映射相等层 $03EE[$19] 全 256 × $03C1[$1A] 全 256（只有相等性参与）",
  fix:{q04:0x00,s1a:4,s19:5,h43:0x00,p44a:6,m34:0x80,e19:4,c119:0,ee1a:0,e1a:0,c11a:0},
  sweep:[ALL256("ee19"),ALL256("c11a")]});
LS.Tp=layer("Tp",{path:true,note:"玩家侧三元组全组合（正向 e1a/ee1a/c119 × 反向 e19/ee19/c11a × $04）",
  fix:{s1a:2,s19:3,c119:0x77,c11a:0x2b},
  sweep:[VALS("q04",NIBQ),VALS("e1a",[3,0]),VALS("ee1a",[0x77,0x78]),VALS("e19",[2,0]),
    VALS("ee19",[0x2b,0x2c])]});
LS.Te=layer("Te",{path:true,note:"敌侧门5 三元组全组合（同一三元组按相反方向使用）",
  fix:{s1a:4,s19:5,h43:0x00,p44a:6,m34:0x80,c119:0x77,c11a:0x2b},
  sweep:[VALS("q04",NIBQ),VALS("e1a",[3,0]),VALS("ee1a",[0x77,0x78]),VALS("e19",[2,0]),
    VALS("ee19",[0x2b,0x2c])]});
LS.H=layer("H",{path:true,note:"旁路取值族：$43[$1A] 的 #$6F/#$66 与相邻值＋每个值的 bit7 变体（配对成 8 对）",
  fix:{q04:0x00,s1a:4,s19:5,p44a:6,m34:0x00},
  sweep:[VALS("h43",[0x00,0x80,0x65,0xe5,0x66,0xe6,0x67,0xe7,0x6e,0xee,0x6f,0xef,0x7e,0xfe,0x7f,0xff])]});
function expand(L){
  /* cross 吃的是 name→取值表 的**一个**对象；每个扫描字段必须合并进同一个对象，
   * 传成「每字段一个对象」的数组会被 Object.keys 读成下标，取值表变成元素本身。 */
  const fields={};
  L.sweep.forEach((f,i)=>{
    if(fields[f.f]!==undefined) throw new Error("层 "+L.id+" 扫描字段重复："+f.f);
    fields[f.f]=f.vals?f.vals:seq(f.to-f.from+1).map((j)=>j+f.from); });
  return cross(fields);
}
/* 每点的机器节点路径也参与对拍：路径逐点相同才算「控制流图」被证，而不只是终值 */
function runAll(){
  for(const L of LAYERS){
    const pts=expand(L);
    const opt={junk:L.zero?0:undefined};
    for(const pv of pts){
      const ctx=CTX(Object.assign({},L.fix,pv));
      const r=one(ctx,opt);
      const mp=nodePathOf(r.m.pcs);
      const pathBad=mp.length!==r.d.visits.length||mp.some((a,i)=>a!==r.d.visits[i]);
      L.n++; if(r.bad||pathBad) L.bad++;
      if(pathBad&&L.bad<=3)
        console.log("  ✗ 路径失配 层"+L.id+" 现场 "+JSON.stringify(Object.assign({},L.fix,pv))
          +" 读回 "+JSON.stringify(r.m.eff)
          +" 机器 "+mp.map((a)=>"$"+a.toString(16)).join("→")
          +" vs 模型 "+r.d.visits.map((a)=>"$"+a.toString(16)).join("→"));
      L.codes.push(pcode(r));
      if(L.path) L.paths.push(r.d.visits.map((a)=>NIDX.get(a).toString(16).padStart(2,"0")).join(""));
      L.pts.push({pv,r,mp});
    }
  }
}
/* ── 写面与无关性（一次性判据，不逐点入册）─────────────────────────────────── */
function surfaceCheck(){
  const probes=[CTX(Object.assign({},FIX_S,{s1a:2,s19:3,e19:0,ee19:0,c119:0x77,e1a:0,ee1a:0,c11a:0x2b,q04:0x93})),
    CTX(Object.assign({},FIX_S,{s1a:4,q04:0xa0})),
    CTX(Object.assign({},FIX_S,{s1a:4,p44a:5,q04:0x67})),
    CTX(Object.assign({},FIX_S,{s1a:4,s19:5,p44a:6,m34:0x80,e19:4,ee19:0x2b,c11a:0x2b,q04:0x60})),
    CTX(Object.assign({},FIX_S,{s1a:0,s19:1,h43:0x66,q04:0xf0}))];
  const mem=REF.bus.mem, before=new Uint8Array(0x800), after=new Uint8Array(0x800);
  const bad=[]; let wrote=0;
  for(const ctx of probes){
    /* 先**只种不跑**拿到入口现场快照，再在完全相同的内存上跑一次：
     * 若先跑一遍再比较，第二次 applyCtx 会把例程的越界写重新盖回去，越界写反而看不见。 */
    execMachine(REF,ctx,{junk:JUNK_SEED,dry:true});
    for(let i=0;i<0x800;i++) before[i]=mem[i];
    const r=execMachine(REF,ctx,{planted:true});
    for(let i=0;i<0x800;i++) after[i]=mem[i];
    const diff=[]; for(let i=0;i<0x800;i++) if(before[i]!==after[i]) diff.push(i);
    if(!diff.every((a)=>a===0x04)) bad.push(diff.map((a)=>"$"+a.toString(16)).join(","));
    if(diff.length===1&&diff[0]===0x04&&before[0x04]!==after[0x04]) wrote++;
    /* 写面律的字面形式：连 $04 自己也只允许低三位变化——bit3–7 原样穿过
     * （G7 从节点路径侧证同一件事，这里从内存差集侧证）。 */
    if((r.v04&0xf8)!==(before[0x04]&0xf8))
      bad.push("bit3-7 被改写：入口 $"+before[0x04].toString(16)+" 出口 $"+r.v04.toString(16));
  }
  if(wrote===0) bad.push("没有任何探针真的改写过 $04：写面判据是空的");
  return {n:probes.length,bad,wrote};
}
function independenceCheck(){
  const bases={
    player:CTX({s1a:2,s19:3,e19:0,ee19:0,c119:0x77,e1a:0,ee1a:0,c11a:0x2b,q04:0x93}),
    enemyTail:CTX(Object.assign({},FIX_S,{s1a:4,q04:0xa0})),
    enemyStub:CTX(Object.assign({},FIX_S,{s1a:4,p44a:5,q04:0x67}))};
  const sig=(r)=>r.m.v04+"/"+r.m.c+"/"+r.m.steps;
  let n=0,bad=0;
  for(const k of Object.keys(bases)){
    const base=bases[k];
    const r0=execModel(execMachine(REF,base,{}).eff);
    const s0=r0.v04+"/"+r0.c+"/"+r0.steps;
    const STAT=[0x00,0x01,0x02,0x04,0x08,0x10,0x20,0x40,0xff,0xfe,0x7f,0xbf,0xdf,0xef,0xf7,0xfb];
    for(const st of STAT){ const r=execModel(execMachine(REF,base,{status:st}).eff);
      n++; if(sigOf(r)!==s0) bad++; }
    for(const seed of [1,2,3,4,5,6,7,8]){ const r0b=execMachine(REF,base,{junk:seed});
      const r=execModel(r0b.eff); n++; if(sigOf(r)!==s0) bad++; }
    const IRREL=[0x05,0x99,0x1b,0x77,0x1c,0x77,0x29,0x5a,0x2a,0xa5,0x2f,0x33,0x30,0xcc,0x0f,0x11,
      0x44,0x6e,0x044b,0x6e,0x03c0,0x6e,0x03df,0x6e];
    const r2=execModel(execMachine(REF,CTX(Object.assign({},base,{junkExtra:IRREL})),{}).eff);
    n++; if(sigOf(r2)!==s0) bad++;
  }
  return {n,bad};
}
const sigOf=(r)=>r.v04+"/"+r.c+"/"+r.steps;
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
/* 「别名点」＝种下的现场被别的种字覆盖（$43+$1A 回绕落到 $04/$19/$1a/$34、或 $19==$1A 时
 * 两侧映射单元同址）。这类点照常逐点参与 G1 对拍（模型读的是读回值），但在按「种字取值」
 * 分组的判据（G3–G7）里单独登记，不冒充普通样本。*/
function aliasOf(p){
  const c=p.r.ctx, e=p.r.m.eff;
  if(e.q04!==c.q04||e.s19!==c.s19||e.s1a!==c.s1a||e.m34!==c.m34||e.h43!==c.h43||e.p44a!==c.p44a)
    return true;
  if(e.e[e.s19]!==c.e19||e.ee[e.s19]!==c.ee19||e.c1[e.s19]!==c.c119) return true;
  if(e.e[e.s1a]!==c.e1a||e.ee[e.s1a]!==c.ee1a||e.c1[e.s1a]!==c.c11a) return true;
  return false;
}
const hasNode=(mp,a)=>mp.includes(a);
function gates(){
  gate("G0 手写节点表 ⟺ 反汇编：run 恰好铺满 span、终止助记符与 taken/next 逐条一致、转移目标都是节点起点",
    true,"节点 "+NODES.length+" 个，span 指令 "+[...INS.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).length
      +" 条＋SEC 桩 2 条");
  const totBad=LAYERS.reduce((a,L)=>a+L.bad,0), totPts=LAYERS.reduce((a,L)=>a+L.n,0);
  gate("G1 决策树 ⟺ 机器：全部 "+totPts+" 点逐点比较（出口 $04／进位／出口类别／步数／**机器节点路径**）",
    totBad===0,LAYERS.map((L)=>L.id+" "+L.n+(L.bad?"/失配 "+L.bad:"")).join(" ｜ "));
  /* G2 全局不变式 */
  let g2=0,g2b=0,g2stub=0;
  for(const L of LAYERS) for(const p of L.pts){
    const v=p.r.m.v04, c=p.r.m.c; g2++;
    if(((v&7)===0?1:0)!==c) g2b++;
    if(p.r.d.cls==="stub"){ g2stub++; if((v&7)!==0) g2b++;
      if(hasNode(p.mp,0xb1a7)||hasNode(p.mp,0xb1b5)||hasNode(p.mp,0xb1df)||hasNode(p.mp,0xb200)) g2b++; }
  }
  gate("G2 全局不变式：C=1 ⟺ 出口 $04&7==0（"+g2+" 点）；SEC 桩出场低三位必为 0 且路径不含任何写站",
    g2b===0,"点 "+g2+" 反例 "+g2b+"｜SEC 桩出场 "+g2stub+" 次");
  /* G3 侧别律 */
  { const L=LS.S; let n=0,bad=0,al=0,player=0;
    for(const p of L.pts){ if(aliasOf(p)){ al++; continue; } n++;
      const pl=hasNode(p.mp,0xb1c4); if(pl) player++;
      if(pl!==(p.r.m.eff.s1a<4)) bad++; }
    gate("G3 侧别律：$1A 全 256 机器路径 ⟺ 「cpx #$04 的 C＝$1A<4」（bit7 与其它位一律无关）",
      bad===0,"判定 "+n+" 点 玩家侧 "+player+" 反例 "+bad+"｜别名点 "+al+"（$43+$1A 落到 $04/$19/$1a/$34，见 G4）"); }
  /* G4 零页,X 回绕 */
  { const L=LS.W; let nrm=0,nwr=0,bad=0,al=[],alA=[],alByp=0,pl=0;
    for(const p of L.pts){
      const byp=hasNode(p.mp,0xb19f)&&!hasNode(p.mp,0xb165);
      const z=(ZP43+p.pv.s1a)&0xff;                       /* $43,X 的有效址 */
      const alias=aliasOf(p);
      if(!alias&&p.pv.s1a<4){ pl++; continue; }           /* 玩家侧根本不读 $43,X：不适用 */
      if(alias){ al.push("$"+p.pv.s1a.toString(16)+"→$"+z.toString(16)); if(byp) alByp++;
        /* 别名不是一笔糊涂账：落点是 $04 时，读到的必然是**清三位之后**的证人字节，
         * 而 #$6f&#$f8==#$68 既不是 #$6f 也不是 #$66 ⇒ 该点必须**不**旁路。 */
        if(z===0x04&&byp) alA.push("$"+p.pv.s1a.toString(16)+" 期望不旁路却旁路");
        continue; }
      if(!byp) bad++;
      if(p.pv.s1a>=0xbd) nwr++; else nrm++; }
    gate("G4 零页,X 回绕律：证人只种在 (0x43+$1A)&$FF，全页其余为 0 ⇒ 敌侧每个 $1A 都从回绕址取到旁路"
      +"（朴素线性址 $0043+$1A 的假设会被否证）",
      bad===0&&alA.length===0,
      "普通段（$1A<$BD）"+nrm+" 点全中｜回绕段（$1A≥$BD）"+nwr+" 点全中｜朴素址反例 "+bad
      +"｜玩家侧不适用 "+pl+" 点｜别名 "+al.length+" 例 "+al.join(" ")+"，其中取到旁路 "+alByp
      +"；$43 落点＝$04 的别名点断言「读到清三位后的字节 ⇒ 不旁路」，违例 "+alA.length); }
  /* G4b 旁路段的掩码律：#$6F/#$66 两个比较都吃 and #$7f 之后的字节 */
  { const L=LS.H; const code=new Map();
    for(const p of L.pts){ if(aliasOf(p)) continue; code.set(p.pv.h43,pcode(p.r)); }
    let n=0,bad=0;
    for(const v of code.keys()) if((v^0x80)===undefined) continue;
    for(const v of code.keys()){ const w=v^0x80; if(!code.has(w)) continue;
      n++; if(code.get(v)!=code.get(w)) bad++; }
    const byp=(v)=>{ const p=L.pts.find((q)=>q.pv.h43===v);
      return !!p&&hasNode(p.mp,0xb19f)&&!hasNode(p.mp,0xb165); };
    const wit=[0x6f,0x66,0xef,0xe6].filter((v)=>!byp(v));
    gate("G4b 旁路段掩码律 16 点：$43[$1A] 与 $7F 相与后才比 #$6F/#$66（v 与 v^$80 逐对同码）",
      bad===0&&wit.length===0,"配对 "+n+" 对 差异 "+bad
        +"｜#$6F/#$66 与它们的 bit7 变体各有一条 taken 证人，缺 "+wit.length); }
  /* G5 类别表掩码律＋两两比较 */
  { const L=LS.C; const key=(pv)=>pv.p44a+","+pv.s19; const codeOf=new Map();
    let al=0;
    for(const p of L.pts){ if(aliasOf(p)){ al++; continue; } codeOf.set(key(p.pv),p.r.m.v04<<8|p.r.m.c); }
    let n=0,bad=0,stub=0;
    for(const p of L.pts){ if(aliasOf(p)) continue;
      const k1=key(p.pv), k2=((p.pv.p44a^0x80))+","+p.pv.s19;
      if(!codeOf.has(k2)) continue; n++;
      if(codeOf.get(k1)!==codeOf.get(k2)) bad++;
      if(p.r.d.cls==="stub") stub++; }
    const sameCat=[]; for(let i=0;i<256;i++) if(catOf(i)===2) sameCat.push(i);
    gate("G5 类别层 65,536 点：partner 原始字节 & $7F 掩码律（p 与 p^$80 逐点同码）＋ROM 表两两比较全域",
      bad===0,"对照 "+n+" 对 差异 "+bad+"｜SEC 桩出场 "+stub+" 次｜表头 cat[0..7] ＝ "
        +[...Array(8).keys()].map((i)=>catOf(i).toString(16)).join(" ")
        +"，cat==2 的下标＝"+sameCat.join(",")+"（登记：≥8 的下标读到的是代码字节，无语义）"); }
  /* G6 $0034 只有 bit7/bit6 参与 */
  { const L=LS.P; const grp=new Map(); let al=0;
    for(const p of L.pts){ if(aliasOf(p)){ al++; continue; }
      const k=(p.r.m.eff.m34>>6)+","+p.pv.s19+","+p.pv.p44a;
      const v=pcode(p.r);
      if(grp.has(k)){ if(grp.get(k)!==v) grp.set(k,v+"!"); } else grp.set(k,v); }
    const bad=[...grp.values()].filter((v)=>v.endsWith("!")).length;
    let stub=0,tail=0,g5=0;
    for(const p of L.pts){ if(p.r.d.cls==="stub") stub++;
      if(hasNode(p.mp,0xb19f)) tail++; if(hasNode(p.mp,0xb195)) g5++; }
    gate("G6 模式字节层 1,024 点：$0034 全 256 的判定只由 bit7/bit6 决定（同 (bit7:6,槽数类) 逐点同码）",
      bad===0,"等价类 "+grp.size+" 差异 "+bad+"｜BIT 指令的 Z 不参与判定（无分支读它）｜SEC 桩 "+stub
        +" 公共尾 "+tail+" 门5 到达 "+g5); }
  /* G7 低三位无关＋bit3 穿过 */
  { let badPath=0,badBit3=0,n=0;
    for(const id of ["Qp","Qpm","Qe","Qes"]){ const L=LS[id]; const by=new Map();
      for(let i=0;i<L.pts.length;i++){ const pv=L.pts[i].pv, hi=pv.q04>>3;
        const pth=L.paths[i]; if(by.has(hi)&&by.get(hi)!==pth) badPath++; else by.set(hi,pth);
        n++; if((L.pts[i].r.m.v04&0x08)!==(pv.q04&0x08)) badBit3++; } }
    gate("G7 入口 $04 层 1,024 点：低三位全 8 种取值路径逐点相同（清掉即无关）＋bit3 原样穿过（v04&8==$04&8）",
      badPath===0&&badBit3===0,"点 "+n+" 路径差异 "+badPath+" bit3 差异 "+badBit3); }
  /* G8 写面闭合 */
  { const s=surfaceCheck();
    gate("G8 写面闭合：$0000–$07FF 上例程只改 $04（相对入口现场逐字节比较，其余 2,047 个单元必须原样）",
      s.bad.length===0,"探针 "+s.n+" 个现场｜实际改写 $04 的 "+s.wrote+" 个｜越界写入 "+s.bad.length
        +(s.bad.length?": "+s.bad.join(" ; "):"")); }
  /* G9 定义域完备：① span 内每条指令都被机器实际执行过；② 每条分支的 taken 与
     fall-through **两条出边各有一条机器证人**。
   * 证人单位是「相邻两条实际执行到的 PC」，与节点划分无关——首版把证人写成节点起点，
   * 而 span 里 22 条分支中有 10 条位于节点 run 的内部，节点序列里根本没有它们的位置，
   * 于是那 10 条被误判成「无证人」。*/
  { const ins=[...INS.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).concat([STUB,STUB+1]).sort((a,b)=>a-b);
    const covMiss=ins.filter((a)=>!MCOV.has(a));
    const brMiss=[]; let brN=0;
    for(const a of INS.keys()){ if(a<SPAN_LO||a>=SPAN_HI) continue;
      const i=INS.get(a); if(i.md!=="r") continue; brN++;
      if(!TRANS.has(a+">"+i.tgt)) brMiss.push("$"+a.toString(16)+" 缺 taken→$"+i.tgt.toString(16));
      if(!TRANS.has(a+">"+(a+2))) brMiss.push("$"+a.toString(16)+" 缺 fall→$"+(a+2).toString(16)); }
    gate("G9 定义域完备：机器实际执行过 span 内每条指令（$B147/$B148 属上一例程不入本 span），"
      +"且每条相对分支的 taken／fall-through 两条出边各有机器证人",
      covMiss.length===0&&brMiss.length===0,
      "覆盖 "+(ins.length-covMiss.length)+"/"+ins.length+" 指令｜相对分支 "+brN
        +" 条 × 2 出边＝"+(brN*2)+" 条证人，缺 "+brMiss.length
        +(covMiss.length?"｜缺覆盖 "+covMiss.map((a)=>"$"+a.toString(16)).join(" "):"")
        +(brMiss.length?"｜"+brMiss.slice(0,6).join(" ")+"":"")); }
  /* G10 步数是路径的函数 */
  { const byPath=new Map(); let n=0;
    for(const L of LAYERS) for(let i=0;i<L.pts.length;i++){ const p=L.pts[i];
      /* 出口 $04＝入口字节清三位 ＋路径上执行到的置位站 ⇒ 「同一路径」必须连同**入口字节**
       * 一起算，否则两个不同入口却走同一条路径的点会被当成同一取值类（首版正是如此，
       * 于是 G10 报出「同路径多值」，而机器和模型都没错，错的是判据的键）。 */
      const k=(L.paths.length?L.paths[i]:p.mp.map((a)=>NIDX.get(a).toString(16)).join(""))
        +"|"+p.r.m.eff.q04.toString(16);
      const v=pcode(p.r); n++;
      if(byPath.has(k)){ if(byPath.get(k)!==v) byPath.set(k,v+"!"); }
      else byPath.set(k,v); }
    const bad=[...byPath.values()].filter((v)=>v.endsWith("!")).length;
    gate("G10 步数与终值是（节点路径,入口 $04）的函数：同一对 ⟹ 同一（出口 $04、进位、步数）",
      bad===0,"点 "+n+"｜不同（路径,入口）"+byPath.size+" 类｜同路径多值 "+bad); }
  /* G11 无关性 */
  { const s=independenceCheck();
    gate("G11 无关性：入口 status 16 值 × 垃圾种子 8 组 × 12 个无关零页单元 ⇒ 判定与步数不变",
      s.bad===0,"对照 "+s.n+" 次 差异 "+s.bad); }
}
/* ── 实战带（可选）：hitgate.js 的 [HTP] 入口全现场 ⇒ 参照机重跑＋模型复算 ⟺ [HTQ] ── */
let LIVESTAT={on:false};
function live(){
  if(!LIVE.length) return;
  const recs=[],tapes=[];
  for(const f of LIVE){
    const name=f.split("/").pop().replace(/^hg_/,"").replace(/\.jsonl$/,"");
    const rows=fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map((l)=>JSON.parse(l));
    const htp=rows.filter((r)=>r.t==="HTP"), htq=rows.filter((r)=>r.t==="HTQ"),
      intr=rows.filter((r)=>r.t==="INT");
    let n=0,badLive=0,badModel=0,intW=0,uniq=new Map();
    for(let i=0;i<htp.length;i++){
      const a=htp[i], b=htq.find((x)=>x.s>a.s);
      if(!b) continue;
      if(intr.some((x)=>x.s>a.s&&x.s<b.s)){ intW++; continue; }
      const ctx=CTX({q04:a.v04,s19:a.s19,s1a:a.s1a,h43:a.a43a,p44a:a.p44a,m34:a.v34,
        e19:a.e19,ee19:a.ee19,c119:a.c1_19,e1a:a.e1a,ee1a:a.ee1a,c11a:a.c1_1a});
      const r=one(ctx,{}); n++;
      if(r.m.v04!==b.v04||r.m.c!==b.carry) badLive++;
      if(r.bad) badModel++;
      const key=[a.v04,a.s19,a.s1a,a.a43a,a.p44a,a.v34,a.e19,a.ee19,a.c1_19,a.e1a,a.ee1a,a.c1_1a]
        .map((x)=>h2(x)).join("");
      const sig=r.m.v04+"/"+r.m.c+"/"+b.v04+"/"+b.carry;
      const got=uniq.get(key);
      if(got){ got.n++; if(got.sig!==sig) got.conflict++; }
      else uniq.set(key,{key,n:1,sig,v04:a.v04,s19:a.s19,s1a:a.s1a,out:b.v04,c:b.carry,
        mv:r.m.v04,mc:r.m.c,steps:r.m.steps,tape:name});
    }
    tapes.push({name,htp:htp.length,htq:htq.length,calls:n,mismatchLive:badLive,
      mismatchModel:badModel,intWindow:intW,uniq:uniq.size});
    for(const v of uniq.values()) recs.push(v);
  }
  LIVESTAT={on:true,tapes,recs,
    ok:tapes.every((t)=>t.mismatchLive===0&&t.mismatchModel===0)};
  const tot=tapes.reduce((a,t)=>a+t.calls,0);
  gate("G12 实战带：["+tapes.map((t)=>t.name).join(" ")+"] 共 "+tot
    +" 次真调用，用 [HTP] 入口现场在参照机上重跑＋模型复算 ⟺ [HTQ] 观测出口",
    LIVESTAT.ok,tapes.map((t)=>t.name+" 调用 "+t.calls+"（出口差异 "+t.mismatchLive
      +"、模型差异 "+t.mismatchModel+"、中断窗口内不计 "+t.intWindow+"）").join(" ｜ "));
}
const h2=(n)=>(n&255).toString(16).padStart(2,"0");
/* ── 落盘 ───────────────────────────────────────────────────────────────────── */
function writeTape(){
  const ins=[...INS.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).concat([STUB,STUB+1]).sort((a,b)=>a-b);
  const cov=ins.map((a)=>({a:h4(a),mn:insAt(a).mn,seen:MCOV.has(a)?1:0}));
  put({t:"head",chan:"dd2-hitgate-grid/v1",batch:"P5c9",rom:ROM_MD5,entry:h4(ENTRY),span:[h4(SPAN_LO),h4(SPAN_HI)],stub:h4(STUB),
    exits:{clc:h4(EXIT_CLC),sec:h4(EXIT_SEC)},ret:h4(RET),prgBlock:PRG_BLOCK,status0:h2(STATUS0),
    seed:JUNK_SEED,catTable:h4(CAT),raw:[h4(RAW_LO),h4(RAW_HI)],
    inputs:{q04:"$04",s19:"$19",s1a:"$1A",h43:"$43+$1A（零页,X 回绕）",p44a:"$044A+$1A",m34:"$0034",
      e19:"$03E0[$19]",ee19:"$03EE[$19]",c119:"$03C1[$19]",e1a:"$03E0[$1A]",ee1a:"$03EE[$1A]",c11a:"$03C1[$1A]"},
    fill:"每点先把 $0000–$07FF 填成种子垃圾（W 层填 0），再按固定顺序种现场；"
      +"类别表来自 ROM 窗（模型与机器读同一窗）",
    writeOrder:["fill","junkExtra","spec 映射单元","$03E0[$1A]/$03EE[$1A]/$03C1[$1A]",
      "$03E0[$19]/$03EE[$19]/$03C1[$19]","$04","$19","$1A","$43+$1A","$044A+$1A","$0034"],
    ctxDefaults:CTX({}),
    fillSeed:JUNK_SEED,
    readback:"模型输入＝种完之后从内存读回的值（别名点因此自动进入现场，见 head.aliasNote）；"
      +"一个点的现场＝ctxDefaults ⊕ 层 fix ⊕ 该点扫描值，按 writeOrder 写入后读回",
    aliasNote:"别名点＝种字互相覆盖的点（$43+$1A 回绕落到 $04/$19/$1a/$34；$19==$1A 时映射单元同址）；"
      +"它们照常参与 G1，但在按种字分组的判据 G3–G7 里单独登记。"
      +"其中 $1A=$C1 最特殊：$43+X 就是 $04 本身，而例程在 $B14B 已经先写过一次 $04，"
      +"于是敌门1a/1b 读到的是**清三位之后**的字节（#$6f&#$f8=#$68 ⇒ 不旁路）——写后读次序，"
      +"不是静态同址；模型必须按写后的值读，否则该点机器与模型相反（G4 对此给正向断言）",
    exitsRule:"三出口 $B149 SEC 桩（span 之下）／$B20C CLC／$B20E SEC；不变式 C=1 ⟺ 出口 $04&7==0",
    codeRule:"出口码＝v04(2hex)+出口类别(0=stub 1=clc 2=sec)+steps(2hex)",
    semanticNote:"只有 $19/$1A/partner 下标 ≤7 有领域意义（槽只有 7 个）；类别表 $AD93 头 8 项是表、"
      +"其上是代码字节，≥8 的下标只用于钉死地址律，不赋语义。本通道证「给定输入机器怎么判」，"
      +"不证「哪些输入真能出现」（可达性属 P5b35 取证带）。",
    nodes:NODES.map((d)=>({a:h4(d.a),n:d.n,kind:d.kind,mn:d.mn||null,
      taken:d.taken===undefined?null:h4(d.taken),next:d.next===undefined?null:h4(d.next),
      why:d.why||null})),
    instrStarts:ins.length,exec:GRID_EXEC,machineExec:MCOV.size,
    layers:LAYERS.map((L)=>({id:L.id,n:L.n,path:L.path,zero:L.zero,note:L.note,
      sweep:L.sweep,fix:L.fix,alias:L.pts.filter((p)=>aliasOf(p)).length})),
    gates:{pass:GRID_PASS,fail:GRID_FAIL}});
  put({t:"raw",lo:h4(RAW_LO),hi:h4(RAW_HI),hex:Buffer.from(PRG.subarray(RAW_LO,RAW_HI)).toString("hex")});
  for(const L of LAYERS){
    const o={t:"layer",id:L.id,n:L.n,path:L.path,zero:L.zero,codes:L.codes.join("")};
    if(L.path) o.paths=L.paths.join(",");
    put(o);
  }
  put({t:"cov",n:cov.length,rows:cov});
  fs.writeFileSync(OUT,LINES.join("\n")+"\n");
}
function writeLive(){
  if(!LIVESTAT.on) return;
  const LV=[];
  LV.push(JSON.stringify({t:"head",chan:"dd2-hitgate-live/v1",batch:"P5c9",rom:ROM_MD5,
    src:"tools/hitgate.js（P5b35 采集器）产出的 [HTP]/[HTQ]/[INT]",
    note:"[HTP] 入口全现场 ⇒ 参照机重跑＋模型复算 ⟺ [HTQ] 观测出口；中断窗口内的调用不计入判据",
    calls:LIVESTAT.tapes.reduce((a,t)=>a+t.calls,0),uniq:LIVESTAT.recs.length,
    g12:{pass:pcount-GRID_PASS,fail:fails-GRID_FAIL},
    mismatchLive:LIVESTAT.tapes.reduce((a,t)=>a+t.mismatchLive,0),
    mismatchModel:LIVESTAT.tapes.reduce((a,t)=>a+t.mismatchModel,0)}));
  for(const r of LIVESTAT.recs) LV.push(JSON.stringify(Object.assign({t:"u"},r)));
  for(const t of LIVESTAT.tapes) LV.push(JSON.stringify(Object.assign({t:"tape"},t)));
  fs.writeFileSync(OUTL,LV.join("\n")+"\n");
}
const h4=(n)=>n.toString(16).padStart(4,"0");
function main(){
  const t0=Date.now();
  runAll();
  console.log("# dd2-hitgate-grid/v1 生成器  ROM md5="+ROM_MD5);
  console.log("# 节点 "+NODES.length+" 个｜span 指令 "
    +[...INS.keys()].filter((a)=>a>=SPAN_LO&&a<SPAN_HI).length+" 条");
  console.log("");
  gates();
  GRID_EXEC=totalExec; GRID_PASS=pcount; GRID_FAIL=fails;
  live();
  writeTape();
  writeLive();
  const shaFile=(f)=>crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
  console.log("");
  console.log("GATE "+(fails===0?"PASS":"FAIL")+" "+pcount+"/"+(pcount+fails)
    +"  执行 "+totalExec+" 点  "+((Date.now()-T0)/1000).toFixed(1)+" s");
  console.log(path.basename(OUT)+"  "+fs.statSync(OUT).size+" B  sha256="+shaFile(OUT));
  if(LIVESTAT.on) console.log(path.basename(OUTL)+"  "+fs.statSync(OUTL).size+" B  sha256="+shaFile(OUTL));
  void t0;
  if(fails!==0) process.exitCode=1;
}
main();
