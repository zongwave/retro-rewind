"use strict";
/* P5c12 · dd2-advtail-grid/v1 生成器：推进尾 $B139 的机器级分层差分——
 *  · hop ＝ 一跳＝推进尾 ph$0b139–ph$0b146 ＋ 紧随其后的再派发头 ph$0ae66–ph$0ae76
 *           （$B139 全 PRG 恰 20 个字面 jmp 站；$AE66 是 P5c11 的第九通道，本通道从
 *            「尾跳回来」这一侧接上它，把 P5c11 登记为不判定的「jmpi 出去到哪」在这一
 *            侧变成机器直证）
 *  · st1/st2 ＝ $B147 CLC/RTS 与 $B149 SEC/RTS 两个桩：全 PRG 字面站＝**0**
 * 在真 6502 解释器上逐点执行，产出机器级 golden。与 P5c1–P5c11 同一台参照机
 * （Machine＋完整 ROM 图，**不** enableCompiled）。两站都在 8KB block 5 ⇒ 逻辑址＝phys。
 *
 * 为什么值得单独一条通道：
 *  ① 推进尾是记录行「一跳接一跳」的唯一推进者：20 个站点里 17 个的 adv 是站主码里的
 *     `lda #adv` 立即数，**3 个（$AEBD/$B0A8/$B136）的 adv 是从流里读出的字节**
 *     `lda ($29),Y` ⇒ adv 的取值域由记录内容决定，不能按「小常数」建模；
 *  ② 这一跳声明的读集只有 ($29, $2A, mem[推进后的指针], ROM)：把这条声明变成机器判据
 *     （H-UNREL／H-STACK 逐点换垃圾种子与栈内容，输出必须逐字节相同）；
 *  ③ $B147/$B149 两桩的全 PRG **字面 jmp/jsr 目标＝0**，但这不等于没入口：本批补扫
 *     相对分支入口站，$B149 恰有 3 条（$B16C beq／$B17B beq／$B18A bcc，全落在 P5c9
 *     已证的使能闸门 $B14B–$B20F 里），实战带里 $B149 执行 552 次、入口 from 读数与
 *     这三站相符；$B147 三种静态入口种类全为 0 且三个带执行 0 次 ⇒ 它才是死代码候选。
 *     "字面站 0 ⇒ 没执行"这条推断被动态否证（G14/G16）。
 *
 * 读集里"行首字节"可以落在卡带窗：实战带的流指针 $29:$2A 始终指向 $Bxxx（卡带），
 * 所以模型按现场记录的 MMC3 窗口映射 pg 去读 PRG 映像，参照机按同一映射 reloadPrg 后
 * 真读一次总线——两条路都得得出同一个字节（G13 的 head 判据）。采集器侧第一版拿
 * bus.mem 读 $8000+ 拿到的是被 enableCompiled(erase) 抹成 0xFF 的字节，于是"实战带
 * 94/210 行首字节≥18（表外）"整条结论是工具假象；修正后实战带表外派发＝0。
 *
 * 通道口径（一跳＝一次推进＋一次再派发）：
 *  · hop 出口＝**第一次 jmpi $AE76 执行完**：派发目的址＝离开后 CPU 的 PC；机器在此停下，
 *    不执行目标 handler（哪怕目的址落回本通道两个 span 之内）。
 *  · stub 出口＝rts 执行完，postTarget＝弹出返回址＋1。
 *  · hop 的 span 是**两个不连续区段** $B139–$B147 与 $AE66–$AE77。
 *  · 现场只声明**种植**（不是入口读数）：$29/$2A 由内存解析，模型与机器同样先读后用，
 *    于是 post 落回 $29/$2A 的自指别名可以进网格（H-ALIAS）。
 *
 * 用法: node tools/advtail_grid.js [--out tapes/dd2_advtail_grid_v1.jsonl]
 *        [--live /tmp/p5c12/at_*.jsonl] [--live-out tapes/dd2_advtail_live_v1.jsonl] */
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
const STATUS0=0x24, SP0=0xfd, SEED0=0x5eed0b, STEP_BUDGET=64;
const RAM_LO=0x0000, RAM_N=0x800;               /* 唯一 RAM 窗 $0000–$07FF */
const TAIL=0xb139, TAIL_HI=0xb147, DISP=0xae66, DISP_HI=0xae77, JMPI=0xae76;
const ST1=0xb147, ST1_HI=0xb149, ST2=0xb149, ST2_HI=0xb14b;
const TBL=0xae79, TBL_N=18;                      /* 属性向量表 18 项／36 B（P5c11 已证） */
const OUT=arg("--out",path.join(W,"tapes/dd2_advtail_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_advtail_live_v1.jsonl"));
const LIVE=LIST("--live");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>n.toString(16).padStart(4,"0");
const hex5=(n)=>"ph$"+hex(n,5);
const IN_HOP=(pc)=>(pc>=TAIL&&pc<TAIL_HI)||(pc>=DISP&&pc<DISP_HI);
const IN_ST1=(pc)=>pc>=ST1&&pc<ST1_HI, IN_ST2=(pc)=>pc>=ST2&&pc<ST2_HI;
const UNITS={hop:{entry:TAIL,span:IN_HOP,exit:JMPI},
  st1:{entry:ST1,span:IN_ST1,exit:null},st2:{entry:ST2,span:IN_ST2,exit:null}};
/* ── 两站逐字节自检 ─────────────────────────────────────────────────────────── */
const SIG=[[TAIL,[0x18,0x65,0x29,0x85,0x29,0xa5,0x2a,0x69,0x00,0x85,0x2a,0x4c,0x66,0xae]],
  [ST1,[0x18,0x60]],[ST2,[0x38,0x60]],
  [DISP,[0xa0,0x00,0xb1,0x29,0x0a,0xa8,0xb9,0x79,0xae,0x85,0x2b,0xb9,0x7a,0xae,0x85,0x2c,0x6c,0x2b,0x00]]];
for(const [ph,bytes] of SIG) for(let i=0;i<bytes.length;i++)
  if(PRG[ph+i]!==bytes[i]) throw new Error("映射自检失败 $"+hex4(ph)+"+"+i+" 应为 "+hex(bytes[i])
    +" 实为 "+hex(PRG[ph+i]));
/* ── 静态归属普查 ───────────────────────────────────────────────────────────── */
function callSites(target){ const out=[];
  for(let i=0;i<PRG.length-2;i++){ const op=PRG[i]; if(op!==0x20&&op!==0x4c) continue;
    if((PRG[i+1]|(PRG[i+2]<<8))!==target) continue;
    out.push({site:i,mn:op===0x20?"jsr":"jmp"}); }
  return out; }
const aSrc=(site)=>{ const op=PRG[site-2];
  if(op===0xa9) return {kind:"imm",imm:PRG[site-1]};
  if(op===0xb1&&PRG[site-1]===0x29) return {kind:"stream",imm:null};
  throw new Error("站点前一条指令自检失败 "+hex5(site)+" 前一条 op="+hex(op)); };
const SITES=callSites(0xb139).map((s)=>Object.assign({},s,aSrc(s.site)));
const S1S=callSites(0xb147), S2S=callSites(0xb149);
/* 相对分支入口站。有符号偏移只有 <<24>>24 才是符号扩展（<<8/<<16 在 JS 里是无符号的，
 * 于是 $DB 会被当成 +219 而不是 −37，第一版因此扫出 0 条、几乎把这条入口链整个漏掉）。*/
const BRL={0x10:"bpl",0x30:"bmi",0x50:"bvc",0x70:"bvs",0x90:"bcc",0xb0:"bcs",0xd0:"bne",0xf0:"beq"};
function branchSites(target){ const out=[];
  for(let i=0;i<PRG.length-1;i++){ const op=PRG[i]; if(!(op in BRL)) continue;
    const rel=(PRG[i+1]<<24)>>24;
    if(i+2+rel===target) out.push({site:i,mn:BRL[op]}); }
  return out; }
const GATE_LO=0xb14b, GATE_HI=0xb210;              /* P5c9 已证的使能闸门 span */
const S1B=branchSites(0xb147), S2B=branchSites(0xb149), TAILB=branchSites(0xb139);
if(S2B.length!==3||S1B.length!==0||TAILB.length!==0)
  throw new Error("相对分支入口站普查异常：$B139="+TAILB.length+" $B147="+S1B.length
    +" $B149="+S2B.length);
if(!S2B.every((x)=>x.site>=GATE_LO&&x.site<GATE_HI))
  throw new Error("双桩分支入口不在使能闸门 span 内：JSON "+JSON.stringify(S2B));
const STUB_FROM=new Set(S1B.concat(S2B).map((x)=>"ph$"+hex(x.site,5)));
const N_IMM=SITES.filter((s)=>s.kind==="imm").length, N_STR=SITES.length-N_IMM;
if(SITES.length!==20||N_IMM!==17||N_STR!==3)
  throw new Error("站点普查异常：jmp $B139＝"+SITES.length+"（imm "+N_IMM+"／stream "+N_STR+"）");
if(S1S.length!==0||S2S.length!==0)
  throw new Error("双桩字面站应为 0，实为 "+S1S.length+"/"+S2S.length);
/* ── 节点表（线性 span；路径字段用来钉「每条指令真被执行」）─────────────────── */
const LEN1=new Set([0x18,0x38,0x60,0x0a,0xa8,0xaa,0x8a,0x98,0xca,0xe8,0x1a]);
const LEN2=new Set([0x65,0x85,0xa5,0xa2,0xa0,0xb1,0x69,0x29,0xc9]);
const LEN3=new Set([0xb9,0x6c,0x4c,0x20]);
function nodesOf(lo,hi){ const out=[]; let pc=lo;
  while(pc<hi){ const op=PRG[pc];
    const len=LEN1.has(op)?1:LEN2.has(op)?2:LEN3.has(op)?3:null;
    if(len===null) throw new Error("节点表：未知操作码 "+hex(op)+" @ "+hex5(pc));
    out.push({a:pc,len,op}); pc+=len; }
  return out; }
const NODES={hop:nodesOf(TAIL,TAIL_HI).concat(nodesOf(DISP,DISP_HI)),
  st1:nodesOf(ST1,ST1_HI), st2:nodesOf(ST2,ST2_HI)};
if(NODES.hop.length!==16) throw new Error("hop 节点数应为 16，实为 "+NODES.hop.length);
const NODEIDX={}; for(const ru of Object.keys(NODES))
  NODEIDX[ru]=new Map(NODES[ru].map((d,i)=>[d.a,i]));
const FULLPATH={}; for(const ru of Object.keys(NODES))
  FULLPATH[ru]=NODES[ru].map((d,i)=>i.toString(16)).join("");
/* ── 现场 ⇒ 内存（样式只依赖已写入的标量，读者可脱离本脚本复算）─────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
const winPat=(i)=>(2*(i&0x3f))&0xff;      /* 指针在窗内扫 ⇒ 行首字节扫遍 0,2,…,$7E */
/* PG0＝本通道参照机默认映射（$8000 窗＝bank4、$A000 窗＝bank5、$C000/$E000＝14/15）。
 * 实战带把现场的 mmc3.prg 记成 pg 一起喂进来：flat＝pg[(a−$8000)>>13]*$2000+(a&$1FFF)。
 * 窗口 1＝$A000–$BFFF ⇒ $B139 的窗内偏移是 $1139（bank5 时 flat 恰好＝逻辑址）。*/
const PG0=[4,5,14,15];
const pgOf=(pg,a)=>pg[(a-0x8000)>>13]*0x2000+(a&0x1FFF);
const CTX=(...os)=>Object.assign({u:"hop",a:0,p29:null,p2a:null,st:STATUS0,sp:SP0,
  seed:SEED0,pat:false,head:null,haddr:null,ovl:null,stk:null,pg:null},...os);
/* 种植顺序固定：窗填充（样式或垃圾流）→ $29/$2A → 栈预置 → 行首字节 → ROM 表项覆盖。
 * $29/$2A 是**种植**而不是入口读数：模型与机器一样先读后用 ⇒ post 落回 $29/$2A 的
 * 自指别名（H-ALIAS）能进网格，而不是被现场口径预先排除。 */
function plant(ram,ctx,ov){
  const rnd=mulberry32(ctx.seed);
  for(let i=0;i<RAM_N;i++) ram[i]=ctx.pat?winPat(i):((rnd()*256)|0);
  if(ctx.p29!==null) ram[0x29]=ctx.p29&0xff;
  if(ctx.p2a!==null) ram[0x2a]=ctx.p2a&0xff;
  if(ctx.stk){ const sp=ctx.sp&0xff;
    ram[0x0100+((sp+1)&0xff)]=ctx.stk[0]&0xff; ram[0x0100+((sp+2)&0xff)]=ctx.stk[1]&0xff; }
  if(ctx.head!==null){ let ha=ctx.haddr;
    if(ha===null||ha===undefined){ const s=ram[0x29]+ctx.a;
      ha=(s&0xff)|(((ram[0x2a]+((s>>8)&1))&0xff)<<8); }
    if(ha>=RAM_N) throw new Error("种植址超出 RAM 窗 $"+hex4(ha));
    ram[ha]=ctx.head&0xff; }
  if(ctx.ovl){ ov[TBL+2*ctx.ovl.idx]=ctx.ovl.lo&0xff; ov[TBL+2*ctx.ovl.idx+1]=ctx.ovl.hi&0xff; }
}
/* ── 参照机 ─────────────────────────────────────────────────────────────────── */
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=4; m.mmc3.prg[1]=5;
  m.mmc3.reloadPrg(); return m; }
const MACH=newMachine();
const setPrg=(pg)=>{ const mm=MACH.mmc3; let ch=false;
  for(let i=0;i<pg.length&&i<mm.prg.length;i++) if(mm.prg[i]!==pg[i]){ mm.prg[i]=pg[i]; ch=true; }
  if(ch) mm.reloadPrg(); return ch; };
function execMachine(ctx,ram,ov){
  const U=UNITS[ctx.u], mem=MACH.bus.mem, cpu=MACH.cpu;
  const pg=ctx.pg||PG0, pgSave=pg.map((_,i)=>MACH.mmc3.prg[i]);
  setPrg(pg);                                       /* 换 bank 会重写 $8000+ 镜像 */
  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  for(const k of Object.keys(ov)) mem[+k&0xffff]=ov[k];
  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));
  cpu.a=ctx.a&0xff; cpu.x=0; cpu.y=0; cpu.sp=ctx.sp&0xff; cpu.status=ctx.st&0xff;
  cpu.crashed=false;
  const b=MACH.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false;
  b.irqFlags=0; b.cycles=0;
  cpu.pc=U.entry;
  const pcs=[]; let steps=0, prev=U.entry;
  for(;;){ const pc=cpu.pc;
    if(!U.span(pc)) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+hex4(cpu.pc)+" crashed="+cpu.crashed);
    pcs.push(pc); cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
    prev=pc;
    if(U.exit!==null&&pc===U.exit) break; }
  const exit=prev; let disp=null,postTarget=null;
  if(ctx.u==="hop"){ if(exit!==JMPI) throw new Error("hop 出口异常 pc="+hex5(exit)); disp=cpu.pc; }
  else { if(U.span(cpu.pc)) throw new Error("rts 落回 span 内 $"+hex4(cpu.pc));
    postTarget=cpu.pc; }
  const wface=[]; for(let i=0;i<RAM_N;i++) if(mem[RAM_LO+i]!==snap[i]) wface.push(RAM_LO+i);
  /* 出口现场必须在还原覆盖之前读：tlo/thi 走 mem，于是覆盖层天然生效 */
  const p29F=mem[0x29], p2aF=mem[0x2a], ptrF=p29F|(p2aF<<8), yF=cpu.y;
  const got={pc29:p29F,pc2a:p2aF,head:mem[ptrF&0xffff],
    tlo:mem[(TBL+yF)&0xffff],thi:mem[(TBL+1+yF)&0xffff],y:yF};
  for(const k of Object.keys(ov)) mem[+k&0xffff]=PRG[+k&0xffff];   /* 覆盖只活在这一跳里 */
  setPrg(pgSave);                                   /* 出口现场读完才还原映射 */
  return Object.assign({steps,disp,postTarget,exit,status:cpu.status,sp:cpu.sp,wface,pcs},got);
}
/* ── 模型：16 条指令的独立手转写（含 N/V/Z/C 逐位、写后读顺序）──────────────── */
function execModel(ctx,ram0,ov){
  const ram=Uint8Array.from(ram0);
  const pg=ctx.pg||PG0;
  const rdRam=(a)=>{ if(a>=RAM_N) throw new Error("模型读到 RAM 窗外 $"+hex4(a)
      +"（读集声明不闭合：post=$"+hex4(a)+" 超出 $0000–$07FF）"); return ram[a]; };
  const rdRom=(a)=>{ a&=0xffff;
    if(a<0x8000||a>=0x10000) throw new Error("模型读到 ROM 视口外 $"+hex4(a));
    const o=ov[a]; return o===undefined?PRG[pgOf(pg,a)]:o; };   /* 按窗口映射取卡带字节 */
  const F={A:ctx.a&0xff,y:0,c:0,v:0,z:0,n:0,other:ctx.st&0x3c};  /* 只留 I/D/B/U 不受影响 */
  F.c=ctx.st&1; F.v=(ctx.st>>6)&1; F.z=(ctx.st>>1)&1; F.n=(ctx.st>>7)&1;
  const st=()=>F.other|(F.v<<6)|(F.z<<1)|F.c|(F.n<<7);
  const SZ=(v)=>{ F.z=v?0:1; F.n=(v&0x80)?1:0; };
  const LDA=(v)=>{ F.A=v&0xff; SZ(F.A); };
  const ADC=(m)=>{ const s=F.A+m+F.c;
    F.v=((~(F.A^m)&(F.A^s))&0x80)?1:0; F.c=(s>0xff)?1:0; LDA(s&0xff); };
  const diff=()=>{ const o=[]; for(let i=0;i<RAM_N;i++) if(ram[i]!==ram0[i]) o.push(i); return o; };
  let steps=0;
  if(ctx.u==="hop"){
    F.c=0; steps++;                                   /* $B139 clc */
    ADC(rdRam(0x29)); steps++;                        /* $B13A adc $29 */
    const lo=F.A; ram[0x29]=lo; steps++;              /* $B13C sta $29 */
    LDA(rdRam(0x2a)); steps++;                        /* $B13E lda $2a */
    ADC(0x00); steps++;                               /* $B140 adc #$00 */
    const hi=F.A; ram[0x2a]=hi; steps++;              /* $B142 sta $2a */
    steps++;                                          /* $B144 jmp $AE66 */
    F.y=0; SZ(0); steps++;                            /* $AE66 ldy #$00 */
    const ptr=(lo|(hi<<8))&0xffff;
    /* 行首字节既可能在 RAM 窗（网格种植）也可能在卡带窗（实战带的流就在 ROM 里）*/
    const head=ptr<RAM_N?rdRam(ptr):rdRom(ptr);
    LDA(head); steps++;                              /* $AE68 lda ($29),Y */
    F.c=(F.A&0x80)?1:0; F.A=(F.A<<1)&0xff; SZ(F.A); steps++;  /* $AE6A asl */
    F.y=F.A; SZ(F.y); steps++;                        /* $AE6B tay */
    const tlo=rdRom((TBL+F.y)&0xffff); LDA(tlo); steps++;    /* $AE6C lda $AE79,Y */
    ram[0x2b]=F.A; steps++;                           /* $AE6F sta $2B */
    const thi=rdRom(((TBL+1)+F.y)&0xffff); LDA(thi); steps++;/* $AE71 lda $AE7A,Y */
    ram[0x2c]=F.A; steps++;                           /* $AE74 sta $2C */
    const disp=ram[0x2b]|(ram[0x2c]<<8); steps++;     /* $AE76 jmpi ($2B) */
    return {steps,disp,postTarget:null,pc29:lo,pc2a:hi,head,tlo,thi,
      status:st(),sp:ctx.sp&0xff,wface:diff()};
  }
  F.c=(ctx.u==="st2")?1:0; steps++;                   /* clc ／ sec */
  const sp=ctx.sp&0xff;
  const popped=rdRam(0x0100+((sp+1)&0xff))|(rdRam(0x0100+((sp+2)&0xff))<<8);
  steps++;                                            /* rts */
  return {steps,disp:null,postTarget:(popped+1)&0xffff,pc29:rdRam(0x29),pc2a:rdRam(0x2a),
    head:null,tlo:null,thi:null,status:st(),sp:(sp+2)&0xff,wface:diff()};
}
/* ── 码与现场的编码（读者按 head.enc 的字段宽度解析）────────────────────────── */
const FACE_MAX=4;
const CLS={hop:0,st1:1,st2:2};
const facePart=(o)=>"|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("");
const codeOf=(u,o)=>{
  if(o.wface.length>FACE_MAX) throw new Error("写面超出 "+FACE_MAX+" 址："+o.wface.join(","));
  let s=hex(CLS[u])+hex(o.steps)+hex(o.status)+hex(o.sp);
  if(u==="hop") s+=hex(o.pc29)+hex(o.pc2a)+hex(o.head)+hex(o.tlo)+hex(o.thi)+hex(o.disp,4);
  else s+=hex(o.postTarget,4);
  return s+facePart(o); };
/* 码宽与字段偏移按**字符**计（每个字节两字符）：hop 39、双桩 29 */
const CODEW={hop:39,st1:29,st2:29};
/* 码的字段偏移（读者与测试共用同一张表，写进 head.enc） */
const CODE_FIELDS={hop:[["cls",0,2],["steps",2,2],["status",4,2],["sp",6,2],["pc29",8,2],
    ["pc2a",10,2],["head",12,2],["tlo",14,2],["thi",16,2],["disp",18,4],["face",22,17]],
  st1:[["cls",0,2],["steps",2,2],["status",4,2],["sp",6,2],["postTarget",8,4],["face",12,17]],
  st2:[["cls",0,2],["steps",2,2],["status",4,2],["sp",6,2],["postTarget",8,4],["face",12,17]]};
const INP_FIELDS=[["u",2],["a",2],["p29",2],["p2a",2],["st",2],["sp",2],["seed",8],["flag",2],
  ["head",2],["ovlIdx",2],["ovlLo",2],["ovlHi",2],["stk0",2],["stk1",2],["haddr",4],
  ["pg0",2],["pg1",2],["pg2",2],["pg3",2]];
const INP_W=INP_FIELDS.reduce((n,f)=>n+f[1],0);
/* $29/$2A「未种植」必须用 flag 位（bit5/bit6）而不是拿 0xff 当哨兵：H-CROSS 与 H-WRAP
 * 本来就把 $29 扫到 $FF，哨兵与真值撞车 ⇒ 读者无法从 inp 复原现场。
 * 同理 ovlIdx 的 0xff 与 haddr 的 0xffff 之所以安全，是因为 18 项表与 $800 窗根本
 * 取不到那两个值——这一点写进 head.enc，读者可以据此自检。 */
const inpOf=(c)=>{ const flag=(c.pat?1:0)|(c.head!==null?2:0)|(c.ovl?4:0)|(c.stk?8:0)
    |((c.haddr!==null&&c.haddr!==undefined)?16:0)|(c.p29!==null?32:0)|(c.p2a!==null?64:0);
  return hex(CLS[c.u])+hex(c.a)+hex(c.p29===null?0:c.p29)+hex(c.p2a===null?0:c.p2a)
    +hex(c.st)+hex(c.sp)+hex(c.seed,8)+hex(flag)
    +hex(c.head===null?0:c.head)+hex(c.ovl?c.ovl.idx:0xff)+hex(c.ovl?c.ovl.lo:0)
    +hex(c.ovl?c.ovl.hi:0)+hex(c.stk?c.stk[0]:0)+hex(c.stk?c.stk[1]:0)
    +hex((c.haddr===null||c.haddr===undefined)?0xffff:c.haddr,4)
    +(c.pg||PG0).slice(0,4).map((v)=>hex(v)).join(""); };
/* ── 对拍容器 ───────────────────────────────────────────────────────────────── */
const fails=[]; let gridExec=0, LIVE_RUN=false;
const MCOV={}, PATHBAD={};
for(const ru of Object.keys(NODES)){ MCOV[ru]=new Set(); PATHBAD[ru]=0; }
const ALLOWED={hop:new Set([0x29,0x2a,0x2b,0x2c]),st1:new Set(),st2:new Set()};
let faceBad=0;
function one(ctx){
  const u=ctx.u;   /* 每点独立起垃圾流：不跨点续流（P5c10 教训） */
  if(ctx.st&0x08) throw new Error("入口 D=1 不判定（十进制模式未定义，见 §不登记）");
  const ov=Object.create(null);
  const ram=Uint8Array.from(new Uint8Array(RAM_N));
  plant(ram,ctx,ov);
  const mm=execMachine(ctx,ram,ov);
  const md=execModel(ctx,ram,ov);
  const cs=codeOf(u,mm), cd=codeOf(u,md);
  if(cd.length!==CODEW[u]) throw new Error("码宽不符 "+u+"："+cd.length+"≠"+CODEW[u]);
  if(!LIVE_RUN){
    gridExec++;
    for(const pc of mm.pcs) MCOV[u].add(pc);
    const path=mm.pcs.map((pc)=>{ const i=NODEIDX[u].get(pc); return i===undefined?"?":i.toString(16); }).join("");
    if(path!==FULLPATH[u]) PATHBAD[u]++;
    for(const a of mm.wface) if(!ALLOWED[u].has(a)) faceBad++;
    return {mm,md,code:cd,path,bad:cs!==cd?diffFields(u,cs,cd):[]};
  }
  return {mm,md,code:cd,path:"",bad:cs!==cd?diffFields(u,cs,cd):[]};
}
function diffFields(u,cs,cd){ const out=[];
  for(let i=0;i<Math.max(cs.length,cd.length);i++) if(cs[i]!==cd[i]) out.push(i);
  void u; return out; }
/* ── 层容器 ─────────────────────────────────────────────────────────────────── */
const LAYERS=[];
function layer(id,opt){
  const L={id,unit:opt.unit,sweep:opt.sweep||"",fixNote:opt.fixNote||"",note:opt.note||"",
    pts:[],codes:[],paths:[],n:0,bad:0,cls:{}};
  LAYERS.push(L);
  L.add=(ctx,tag)=>{ const c2=CTX(ctx); const r=one(c2);
    L.n++; L.pts.push(inpOf(c2)+(tag?(":"+tag):"")); L.codes.push(r.code);
    if(r.bad.length) L.bad++;
    L.cls[r.code.slice(0,1)]=(L.cls[r.code.slice(0,1)]||0)+1;
    if(opt.path!==false) L.paths.push(r.path);
    if(r.bad.length&&!L.err&&fails.length<40) fails.push({id,n:L.n,inp:L.pts[L.pts.length-1],
      bad:r.bad,machine:r.mm,model:r.md});
    return r; };
  return L;
}
const rng=(n,f)=>{ for(let i=0;i<n;i++) f(i); };
const PAT={pat:true};
/* ══ 推进律层 ═══════════════════════════════════════════════════════════════ */
{ const L=layer("H-ADV",{unit:"hop",sweep:"A（adv 全 256 值）",
    fixNote:"$29:$2A＝$0480＋样式窗；post 扫过 $0480–$057F",
    note:"adv 全域：立即数站点给小常数，三个流读站点给记录内容 ⇒ 网格必须扫满 0–$FF"});
  rng(256,(v)=>L.add(CTX(Object.assign({a:v,p29:0x80,p2a:0x04},PAT)))); }
{ const L=layer("H-PRELO",{unit:"hop",sweep:"$29（入口指针低字节全 256 值）",
    fixNote:"A＝2、$2A＝$04＋样式窗",note:"post 低字节扫满，含跨页与不跨页两侧"});
  rng(256,(v)=>L.add(CTX(Object.assign({a:2,p29:v,p2a:0x04},PAT)))); }
{ const L=layer("H-CROSS",{unit:"hop",sweep:"$29 边界 × adv 边界",
    fixNote:"$2A＝$04＋样式窗",note:"6×8＝48 点：$29∈{0,1,$7E,$7F,$FE,$FF} × adv∈{0,1,2,3,$7F,$80,$FE,$FF}；G3 要求跨页与不跨页两侧都有证人"});
  for(const p of [0x00,0x01,0x7e,0x7f,0xfe,0xff])
    for(const a of [0x00,0x01,0x02,0x03,0x7f,0x80,0xfe,0xff])
      L.add(CTX(Object.assign({a,p29:p,p2a:0x04},PAT)),"p"+hex(p)+"a"+hex(a)); }
{ const L=layer("H-PREHI",{unit:"hop",sweep:"$2A（入口指针高字节 $00–$07）",
    fixNote:"$29＝$40＋样式窗",note:"高字节只吃低字节的进位：ADC #$00 之外没有任何来源"});
  const okPost=(a,p29,p2a)=>{ const s=a+p29;
    return (((p2a+((s>>8)&1))&0xff)<<8|(s&0xff))<RAM_N; };
  for(let h=0;h<8;h++) for(const a of [0x01,0x80,0xff]){
    if(!okPost(a,0x40,h)) continue;
    L.add(CTX(Object.assign({a,p29:0x40,p2a:h},PAT)),"h"+hex(h)+"a"+hex(a)); } }
{ const L=layer("H-WRAP",{unit:"hop",sweep:"16 位回绕带",
    fixNote:"样式窗；post 必须仍 ≤$07FF（超出 ⇒ 读集声明不闭合，直接炸）",
    note:"$07FF＋$01→$0800 之类会被窗外检查拦住，故本层只取 post 仍在窗内的组合；高字节溢出（$FF00＋$FF→$00FF）仍在窗内，是「无钳位」的证人"});
  const okPost2=(a,p29,p2a)=>{ const s=a+p29;
    return (((p2a+((s>>8)&1))&0xff)<<8|(s&0xff))<RAM_N; };
  for(const [p29,p2a] of [[0x00,0x07],[0xfe,0x07],[0x00,0xff],[0x00,0xf0],[0xff,0xff]])
    for(const a of [0x00,0x01,0x7f,0x80,0xfe,0xff]){
      if(!okPost2(a,p29,p2a)) continue;
      L.add(CTX(Object.assign({a,p29,p2a},PAT)),"p"+hex(p2a,2)+hex(p29)+"a"+hex(a)); } }
/* ══ 派发层 ═════════════════════════════════════════════════════════════════ */
{ const L=layer("H-HEAD",{unit:"hop",sweep:"行首字节 0–$7F（种到 post 处）",
    fixNote:"$29:$2A＝$0440、A＝0 ⇒ post＝$0440；垃圾窗＋单点种植",
    note:"索引＝(head<<1)&$FF ⇒ 18 项表只覆盖索引 0–35，其余读 ROM 代码字节（野派发带）"});
  rng(128,(v)=>L.add(CTX({head:v,p29:0x40,p2a:0x04,a:0}))); }
{ const L=layer("H-HEADHI",{unit:"hop",sweep:"行首字节 $80–$FF",
    fixNote:"同 H-HEAD，只差 bit7",note:"ASL 把行首字节折进 8 位 Y ⇒ bit7 不改变任何输出（G4 用 128 对成对全等钉）"});
  rng(128,(v)=>L.add(CTX({head:128+v,p29:0x40,p2a:0x04,a:0}),"hi"+hex(128+v))); }
{ const L=layer("H-2D",{unit:"hop",sweep:"adv × 行首字节（16×16）",
    fixNote:"$29:$2A＝$0440＋样式窗外垃圾窗",note:"推进与派发两个维度解耦：每个 adv 都配满 16 个行首字节"});
  for(const a of [0,1,2,3,5,8,0x40,0x7f,0x80,0xc0,0xfe,0xff,0x11,0x22,0x77,0x99])
    for(const h of [0,1,2,5,9,0x10,0x11,0x12,0x22,0x33,0x44,0x55,0x66,0x77,0xaa,0xff])
      L.add(CTX({a,head:h,p29:0x40,p2a:0x04}),"a"+hex(a)+"h"+hex(h)); }
{ const L=layer("H-OVL",{unit:"hop",sweep:"属性向量表 18 项全覆盖（ROM 覆盖层）",
    fixNote:"行首字节＝索引 ⇒ 逐项目的是 lo|hi<<8，两字节取**不对称**样式（lo=$10+i、hi=$80+i）",
    note:"钉表基址 $AE79、步长 2、小端序；覆盖层每点还原（机器侧写完立刻还原，模型侧独立读同一份覆盖）"});
  rng(TBL_N,(i)=>L.add(CTX({head:i,p29:0x40,p2a:0x04,a:0,ovl:{idx:i,lo:0x10+i,hi:0x80+i}}),"i"+hex(i))); }
{ const L=layer("H-ALIAS",{unit:"hop",sweep:"post 落回 $29/$2A 的自指别名",
    fixNote:"样式窗＋显式 $29/$2A 种植",
    note:"模型与机器同为「先写 $29/$2A 再读 post」⇒ 行首字节读到的就是刚写进去的那一格"});
  const AL=[[0x29,0x00,0x00],[0x27,0x00,0x02],[0x2a,0x00,0x00],[0x28,0x00,0x02],
            [0x29,0x00,0x01],[0x2b,0x00,0xff],[0x25,0x00,0x05],[0x00,0x00,0x29]];
  for(const [p29,p2a,a] of AL) L.add(CTX({a,p29,p2a},PAT),"p"+hex(p2a)+hex(p29)+"a"+hex(a));
  rng(8,(v)=>L.add(CTX({a:v,p29:0x29,p2a:0x00,head:3+v,haddr:0x29},PAT),"h29v"+hex(v))); }
/* ══ 无关性层 ═══════════════════════════════════════════════════════════════ */
{ const L=layer("H-UNREL",{unit:"hop",sweep:"垃圾流种子 128 值",
    fixNote:"$29:$2A＝$0440、A＝2、post 处行首字节固定种成 $09",
    note:"读集声明＝($29,$2A,mem[post],ROM)：窗外每个字节逐点重掷，输出必须逐字节相同"});
  rng(128,(v)=>L.add(CTX({a:2,p29:0x40,p2a:0x04,head:0x09,seed:SEED0+7919*v}))); }
{ const L=layer("H-STACK",{unit:"hop",sweep:"sp 与栈内容（垃圾流）",
    fixNote:"sp 取 8 个值 × 16 个垃圾种子；post 处行首字节固定种成 $02",
    note:"jmp／jmpi 都不压栈 ⇒ 写面永不含栈区，sp 必须原样出来"});
  for(const sp of [0xff,0xfe,0x80,0x40,0x02,0x01,0x00,0xfd])
    for(let v=0;v<16;v++) L.add(CTX({a:2,p29:0x40,p2a:0x04,head:0x02,sp,seed:SEED0+104729*v})); }
/* ══ 标志层 ═════════════════════════════════════════════════════════════════ */
/* 入口 status 只扫 **D=0** 的 16 个组合（C/Z/I/V 各两态）。
 * 本批实测踩到（记入证据 §6）：入口 status 的 D 位为 1 时，参照机对 $B13A 的 adc $29
 * 走**十进制**路径——入口 $29:$2A＝$04E0、A＝$20 时机器写回 $29＝$60，二进制模型写回
 * $00。真 6502 在 BCD 无效数（$E0）上的十进制模式本来就是未定义行为，参照机的实现
 * 不能当硬件证据 ⇒ D=1 整带不判定，不进网格、不进实战判据（实战现场带 D=1 者计入
 * skipDec 并登记）。 */
const STATUS16=[]; for(const k of [0,1,4,5,16,17,20,21,2,3,6,7,18,19,22,23])
  STATUS16.push(0x24|((k&1)?0x01:0)|((k&2)?0x02:0)|((k&4)?0x04:0)|((k&16)?0x10:0));
{ const L=layer("H-STATUS",{unit:"hop",sweep:"入口 status 16 组合（C/Z/D/I 各两态）",
    fixNote:"核心现场固定（A＝$20、$29＝$E0 ⇒ 低字节必进位）",
    note:"出口标志由跳内最后一条置标志指令 lda $AE7A,Y 决定，C 由 ADC #$00 决定 ⇒ 与入口 status 无关"});
  for(const st of STATUS16) L.add(CTX({a:0x20,p29:0xe0,p2a:0x04,st},PAT),"st"+hex(st)); }
{ const L=layer("S1-STATUS",{unit:"st1",sweep:"CLC 桩：入口 status × 栈上返回址",
    fixNote:"sp＝$FD；返回址取 $B400/$0000/$FFFF 三种（$FFFF 测＋1 回绕）",
    note:"全 PRG 字面站＝0；本层只造 C 标志行为的证人，不断言这两桩可达"});
  for(const st of STATUS16) for(const r of [[0x00,0xb4],[0x00,0x00],[0xff,0xff]])
    L.add(CTX({u:"st1",st,stk:r}),"r"+hex(r[1])+hex(r[0])); }
{ const L=layer("S2-STATUS",{unit:"st2",sweep:"SEC 桩：同 S1-STATUS",
    fixNote:"同 S1-STATUS",note:"G10 要求同 (status,返回址) 的两桩出口只在 bit0 上不同"});
  for(const st of STATUS16) for(const r of [[0x00,0xb4],[0x00,0x00],[0xff,0xff]])
    L.add(CTX({u:"st2",st,stk:r}),"r"+hex(r[1])+hex(r[0])); }
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const gateRes=[];
const gate=(name,ok,note,extra)=>gateRes.push(Object.assign({name,ok:!!ok,note},extra||{}));
const Ly=(id)=>LAYERS.find((l)=>l.id===id);
const hexAt=(inp,f)=>{ let o=0; for(const [n,w] of INP_FIELDS){ if(n===f)
    return parseInt(inp.substr(o,w),16); o+=w; } throw new Error("无字段 "+f); };
const fld=(code,f,u)=>{ for(const [n,off,w] of CODE_FIELDS[u]) if(n===f)
    return parseInt(code.substr(off,w),16);
  throw new Error("码 "+u+" 无字段 "+f); };
const pt=(L,i)=>L.pts[i].split(":")[0];
/* 无关性判据的键：被扫字段本来就该变（H-STACK 扫 sp）、入口 status 里 I/D/B/U 原样
 * 透传（只有 N/V/Z/C 是这一跳算出来的）⇒ 比较前先抹掉这些位，否则判据把设计当成反例。 */
const keyOf=(code,u,opt)=>{ opt=opt||{}; let c=code;
  for(const f of (opt.drop||[])){ for(const [n,off,w] of CODE_FIELDS[u])
    if(n===f) c=c.slice(0,off)+"--".repeat(w)+c.slice(off+w); }
  if(opt.statusNvzc!==undefined){ for(const [n,off,w] of CODE_FIELDS[u]) if(n==="status"){
    const keep=parseInt(c.substr(off,w),16)&opt.statusNvzc;
    c=c.slice(0,off)+hex(keep)+c.slice(off+w); } }
  return c; };
const kindsOf=(id,opt)=>{ const L=Ly(id);
  return [L.n,new Set(L.codes.map((c)=>keyOf(c,L.unit,opt))).size]; };
/* G0 静态归属（普查在文件头现算，异常直接炸；这里只把结论登记成闸门行） */
gate("G0-static",SITES.length===20&&N_IMM===17&&N_STR===3&&S1S.length===0&&S2S.length===0,
  "字面 jmp/jsr 目标普查：$B139＝"+SITES.length+" 站（立即数 "+N_IMM+"／流读 "+N_STR
  +"）、$B147＝0 站、$B149＝0 站",
  {sites:SITES.length,imm:N_IMM,stream:N_STR,stubSites:S1S.length+S2S.length});
/* G1 机器覆盖：每条指令真被执行＋路径必须等于全序列 */
{ let okg=true; const note=[];
  for(const ru of Object.keys(NODES)){
    if(MCOV[ru].size!==NODES[ru].length) okg=false;
    if(PATHBAD[ru]!==0) okg=false;
    note.push(ru+" "+MCOV[ru].size+"/"+NODES[ru].length+" 指令、路径失配 "+PATHBAD[ru]); }
  gate("G1-machine-coverage",okg,"逐条指令真执行＋机器节点路径等于全序列："+note.join("；"),
    {cov:Object.fromEntries(Object.keys(NODES).map((r)=>[r,MCOV[r].size])),
     pathBad:Object.fromEntries(Object.keys(NODES).map((r)=>[r,PATHBAD[r]]))}); }
/* G2 机器 vs 模型 */
{ let bad=0,n=0; for(const L of LAYERS){ bad+=L.bad; n+=L.n; }
  gate("G2-machine-vs-model",bad===0,"逐点比较（类别／步数／出口标志／sp／post 指针／行首字节"
    +"/表两字节／派发目的址／写面）：判定 "+n+" 点，失配 "+bad+" 点",{points:n,bad}); }
/* G3 推进律（独立于模型：只从现场的 pre＋A 复算） */
{ let bad=0,cross=0,noncross=0,wrap=0,n=0;
  for(const L of LAYERS){ if(L.unit!=="hop"||L.id==="H-ALIAS") continue;
    for(let i=0;i<L.n;i++){ const inp=pt(L,i);
      const a=hexAt(inp,"a"),p29=hexAt(inp,"p29"),p2a=hexAt(inp,"p2a");
      const s=a+p29, lo=s&0xff, hi=(p2a+((s>>8)&1))&0xff;
      n++;
      if(s>0xff) cross++; else noncross++;
      if((p2a+((s>>8)&1))>0xff) wrap++;
      if(fld(L.codes[i],"pc29","hop")!==lo||fld(L.codes[i],"pc2a","hop")!==hi) bad++; } }
  gate("G3-advance-law",bad===0&&cross>0&&noncross>0&&wrap>0,
    "post＝pre＋adv（CLC 起步；高字节只吃低字节的进位，16 位溢出无钳位）：判定 "+n
    +" 点，失配 "+bad+"，跨页证人 "+cross+"，不跨页证人 "+noncross+"，高字节溢出证人 "+wrap,
    {points:n,bad,cross,noncross,wrap}); }
/* G4 行首字节 bit7：只留下 ASL 置的那一位 C */
{ const A=Ly("H-HEAD"),B=Ly("H-HEADHI"); let same=0,diff=0;
  /* 行首字节自身是这一跳的输出之一；ASL 把 bit7 送进 C，而 $AE6A 之后没有任何指令再动 C
     ⇒ 唯一 surviving 的影响是出口 status 的 bit0。比较时抹掉这两处，其余必须逐字符相同。 */
  const k=(c)=>{ let x=keyOf(c,"hop",{drop:["head"]});
    const st=parseInt(x.substr(4,2),16)&0xfe; return x.slice(0,4)+hex(st)+x.slice(6); };
  for(let i=0;i<A.n;i++) if(k(A.codes[i])===k(B.codes[i])) same++; else diff++;
  let cBad=0,cN=0;
  for(const L of LAYERS){ if(L.unit!=="hop") continue;
    for(const c of L.codes){ const h=fld(c,"head","hop");
      cN++; if(((fld(c,"status","hop")&1)!==0)!==((h&0x80)!==0)) cBad++; } }
  gate("G4-head-bit7",diff===0&&same===128&&cBad===0&&cN>0,
    "除行首字节自身与出口 C 之外没有任何输出依赖 bit7：成对全等 "+same+"/128，反例 "+diff
    +"；另钉「出口 C＝行首字节 bit7（$AE6A asl 之后再没人动 C）」判定 "+cN+" 点反例 "+cBad,
    {pairs:same,diff,cPoints:cN,cBad}); }
/* G5 野派发带 */
{ let wild=0,inTbl=0,outTbl=0,n=0;
  for(const L of LAYERS){ if(L.unit!=="hop") continue;
    for(let i=0;i<L.n;i++){ const h=fld(L.codes[i],"head","hop"); n++;
      if(h>=TBL_N) wild++;
      const d=fld(L.codes[i],"disp","hop");
      if(d>=TBL&&d<TBL+2*TBL_N) inTbl++; else outTbl++; } }
  gate("G5-out-of-table",wild>0&&outTbl>0,
    "行首字节 ≥"+TBL_N+" 时索引落到 "+(2*TBL_N)+" 字节表之外、读 ROM 代码字节：野现场 "+wild
    +"/"+n+"，目的址落在表内 "+inTbl+"／落在表外 "+outTbl,{wild,points:n,inTbl,outTbl}); }
/* G6 读集闭合 */
{ const [n1,k1]=kindsOf("H-UNREL"), [n2,k2]=kindsOf("H-STACK",{drop:["sp"]});
  gate("G6-read-set-closure",k1===1&&k2===1&&n1>0&&n2>0,
    "读集闭合：H-UNREL 换 "+n1+" 份垃圾流只剩 "+k1+" 种输出；H-STACK 换 sp＋栈内容 "+n2
    +" 份只剩 "+k2+" 种输出（比较时抹掉本层故意扫的 sp）",{unrel:n1,unrelKinds:k1,stack:n2,stackKinds:k2}); }
/* G7 写面闭合 */
gate("G7-write-face",faceBad===0,"写面必须落在允许集内（hop＝{$29,$2A,$2B,$2C}，双桩＝∅）："
  +"窗外写点 "+faceBad,{faceBad});
/* G8 表项字节序 */
{ const L=Ly("H-OVL"); let okg=true;
  for(let i=0;i<L.n;i++){ const inp=pt(L,i);
    const want=(hexAt(inp,"ovlLo")|(hexAt(inp,"ovlHi")<<8))&0xffff;
    if(fld(L.codes[i],"disp","hop")!==want) okg=false; }
  gate("G8-table-endianness",okg&&L.n===TBL_N,"18 项全覆盖：派发目的址＝lo|(hi<<8)，基址 $AE79"
    +"、步长 2 ⇒ 小端；判定 "+L.n+" 点",{points:L.n,ok:okg}); }
/* G9 自指别名 */
{ const L=Ly("H-ALIAS"); let bad=0,selfLo=0,selfHi=0,other=0;
  for(let i=0;i<L.n;i++){ const inp=pt(L,i);
    const flag=hexAt(inp,"flag"), a=hexAt(inp,"a");
    let p29=hexAt(inp,"p29"),p2a=hexAt(inp,"p2a");
    const plantHead=hexAt(inp,"head"), ha=hexAt(inp,"haddr"), hasHead=(flag&2)!==0;
    if(hasHead&&ha===0x0029) p29=plantHead;      /* 种植址就是指针本身 ⇒ 入口 $29 被改写 */
    if(hasHead&&ha===0x002a) p2a=plantHead;
    const s=a+p29, lo=s&0xff, hi=(p2a+((s>>8)&1))&0xff, ptr=(lo|(hi<<8))&0xffff;
    const h=fld(L.codes[i],"head","hop");
    let want;
    if(ptr===0x29){ want=lo; selfLo++; }
    else if(ptr===0x2a){ want=hi; selfHi++; }
    else { want=(hasHead&&ha===(ptr&0x7ff))?plantHead:winPat(ptr&0x7ff); other++; }
    if(h!==want) bad++; }
  gate("G9-alias-selfread",bad===0&&selfLo>0&&selfHi>0,
    "post 落回 $29/$2A 时读到的是刚写进去的那一格：自指 $29 证人 "+selfLo
    +"、自指 $2A 证人 "+selfHi+"、普通 "+other+"，失配 "+bad,{bad,selfLo,selfHi,other}); }
/* G10 双桩标志行为 */
{ const A=Ly("S1-STATUS"),B=Ly("S2-STATUS"); let okg=true,pairs=0;
  for(let i=0;i<A.n;i++){ const ca=A.codes[i],cb=B.codes[i];
    const sa=fld(ca,"status","st1"), sb=fld(cb,"status","st2");
    if((sa&1)!==0||(sb&1)!==1) okg=false;
    if(fld(ca,"steps","st1")!==fld(cb,"steps","st2")) okg=false;             /* 步数 */
    if(fld(ca,"sp","st1")!==fld(cb,"sp","st2")) okg=false;                   /* sp */
    if(fld(ca,"postTarget","st1")!==fld(cb,"postTarget","st2")) okg=false;   /* 弹回址 */
    if(ca.slice(12)!==cb.slice(12)) okg=false;                               /* 写面 */
    pairs++; }
  gate("G10-stub-carry",okg&&pairs===A.n,"$B147 出口 C=0、$B149 出口 C=1，其余字段（步数／sp"
    +"／弹出返回址＋1／写面）逐字节相同：配对 "+pairs+"/"+A.n,{pairs,points:A.n,ok:okg}); }
/* G11 出口标志与入口无关 */
{ const [n1,k1]=kindsOf("H-STATUS",{statusNvzc:0xc3});
  gate("G11-exit-status",k1===1&&n1===16,"入口 status 16 组合下，这一跳算出来的 N/V/Z/C 全同（I/D/B/U 原样透传，"
    +"比较时只留 N/V/Z/C）：只剩 "+k1+" 种，判定 "+n1+" 点",{points:n1,kinds:k1}); }
/* G16 双桩入口站的静态闭合：字面 jmp/jsr 三种目标全为 0；相对分支入口站 $B149＝3 站、
 * 全在使能闸门 span 内；$B139 与 $B147＝0 站；再把"逻辑址＝flat 址"这一自指前提钉成
 * 断言（bankOk 与 raw 视口都依赖它），以及码宽/字段表与码串长度互校。*/
{ const inGate=S2B.every((x)=>x.site>=GATE_LO&&x.site<GATE_HI);
  const raw=branchSites(0xb139).length===0&&branchSites(0xb147).length===0;
  gate("G16-stub-entry-sites",S2B.length===3&&inGate&&S1B.length===0&&raw
      &&pgOf(PG0,TAIL)===TAIL&&pgOf(PG0,DISP)===DISP,
    "入口站闭合：$B149 相对分支入口＝"+S2B.map((x)=>"$"+hex(x.site,4)+" "+x.mn).join("、")
    +"（全在使能闸门 $"+hex(GATE_LO,4)+"–$"+hex(GATE_HI,4)+" 内）；$B147 相对分支入口＝0；"
    +"两者字面 jmp/jsr 均＝0；pg 映射恒等自检 flat("+"$"+hex(TAIL,4)+")==$"+hex(TAIL,4)+" 成立"
    +"（⇒ 实战带 pg="+PG0.join(",")+" 时参照机与卡带视口同址）",
    {b149Branch:S2B.map((x)=>hex(x.site,5)+":"+x.mn),b147Branch:S1B.length,
     tailBranch:TAILB.length,literalSites:S1S.length+S2S.length,pgIdentity:true}); }
let GRID_GATES=null;
GRID_GATES={names:gateRes.map((g)=>g.name),pass:gateRes.filter((g)=>g.ok).length,
  fail:gateRes.filter((g)=>!g.ok).length,rows:gateRes.slice()};
/* ── 实战带对拍（P5c12 采集器产物）─────────────────────────────────────────
 * 三条通道同时比：参照机重跑 ⟺ 模型复算 ⟺ 现场观测。
 * 现场只喂**输入**（A／$29／$2A／入口 status／现场 MMC3 窗口映射 pg），不种行首字节：
 * 行首字节由 post 址＋pg 从卡带里读出来，所以它和 post／disp／status／步数一样是被预测的量。
 * 失配按 post → head → disp → status 的次序归因，不把后几样算成独立反例。
 * 第一版把观测到的行首字节种进 RAM 再比观测值——那条判据按构造恒真，等于没判。
 * 网格侧另有 H-HEAD/H-HEADHI/H-2D/H-OVL 负责行首字节的机器判据（种植在那里是合法的，
 * 因为网格点是构造现场，不是被复算的观测）。
 * 入口 status 用采集器记的 stIn（不是常数）：出口 N/V/Z/C 是这一跳算出来的、
 * I/D/B/U 原样透传，用假入口会让 G13 的 status 判据失去意义。 */
const liveRows=[]; const LIVE_SUM={tapes:[],hop:0,skipInt:0,skipDec:0,skipRam:0,skipMid:0,skipBank:0,postOut:0,
  mmBad:0,postBad:0,headBad:0,headJudged:0,dispBad:0,stBad:0,stepsBad:0,
  stubExec:0,stubJudged:0,stubSkip:0,stubMmBad:0,stubExitBad:0,stubCBad:0,stubSpBad:0,
  stubFromBad:0,stubFromRti:0,stubSeen:{},
  immSites:0,streamSites:0,immBad:0,siteSeen:{},advSeen:{}};
/* 模型侧的 post 纯由现场算术决定（不碰内存），所以能在跑机器/模型之前先按址区间分流：
 * RAM 窗＝采集器没记 RAM 快照 ⇒ 不计入判据（skipRam）；$8000+＝可按 pg 复算（判据）；
 * 两窗之间＝无法复算（skipMid）。实战带三条通道实测 post 全落 $Bxxx ⇒ 前两者均为 0，
 * 这是**观测结果**，不是先验假设。 */
const modelPost=(c)=>{ const s=c.a+c.p29;
  return (((c.p2a+((s>>8)&1))&0xff)<<8)|(s&0xff); };
function live(){
  LIVE_RUN=true;
  /* 站点键一律用采集器写进记录里的形状（"ph$0b136"）：一边 hex() 一边带前缀会让
   * immOf 查不到 ⇒ 立即数站点"不符"计数变成 1411/1411，判据自己恒假。*/
  const siteKey=(x)=>"ph$"+hex(x,5);
  const immOf={}; for(const s of SITES) if(s.kind==="imm") immOf[siteKey(s.site)]=s.imm;
  for(const f of LIVE){
    const name=path.basename(f).replace(/\.jsonl$/,"");
    const recs=fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map((l)=>JSON.parse(l));
    const sum={name,recs:recs.length,T:0,H:0,S1:0,S2:0,INT:0,judged:0,skipInt:0,
      skipDec:0,skipRam:0,skipMid:0,skipBank:0,postBad:0,stubJudged:0};
    for(const r of recs){
      /* [T] 是推进尾入口事件，采集器在补上 from/site/js 之前就把它复制入库了，
       * 所以站点归属只能从 [H]（完整跳）取——[T] 在这里只当上游计数证人用。*/
      if(r.t==="T"){ sum.T++; continue; }
      if(r.t==="INT"){ sum.INT++; continue; }
      if(r.t==="S1"||r.t==="S2"){                       /* 双桩实战现场：见 [G17] */
        sum[r.t]++; LIVE_SUM.stubExec++;
        const u=r.t==="S1"?"st1":"st2";
        LIVE_SUM.stubSeen[u]=(LIVE_SUM.stubSeen[u]||0)+1;   /* 键＝st1/st2，与闸门同源 */
        /* 入口归属：from 必须是 [G16] 那三条静态分支站之一；唯一合法例外是 rti——
         * 中断正好插在"分支落到桩"与"桩执行"之间时，hist 的上一条是 rti 而不是分支，
         * 返回址仍是桩入口，所以程序流归属仍是那三条分支之一（单列计数，不混进不符）。*/
        if(r.fromOk==="rti") LIVE_SUM.stubFromRti++;
        else if(!STUB_FROM.has(r.from)) LIVE_SUM.stubFromBad++;
        if(!Array.isArray(r.ret)||r.ret.length!==2||!Number.isInteger(r.sp)
           ||!Number.isInteger(r.st)||(r.st&8)!==0){ LIVE_SUM.stubSkip++; continue; }
        const sc=CTX({u,a:r.a,st:r.st,sp:r.sp,stk:r.ret,seed:SEED0});
        const sr=one(sc); LIVE_SUM.stubJudged++; sum.stubJudged++;
        if(sr.bad.length) LIVE_SUM.stubMmBad++;
        if(sr.md.postTarget!==r.exit) LIVE_SUM.stubExitBad++;
        if((sr.md.status&1)!==(u==="st2"?1:0)) LIVE_SUM.stubCBad++;
        if(sr.mm.sp!==sr.md.sp) LIVE_SUM.stubSpBad++;
        liveRows.push(Object.assign({t:u,tape:name,frame:r.f,seq:r.s,from:r.from,fromOk:r.fromOk},
          {inp:inpOf(sc),code:sr.code,mcode:codeOf(u,sr.mm),
           obs:{sp:r.sp,st:hex(r.st),ret:hex(r.ret[0])+hex(r.ret[1]),exit:hex(r.exit,4)}}));
        continue; }
      if(r.t!=="H"){ continue; }
      sum.H++;
      if(r.int){ sum.skipInt++; LIVE_SUM.skipInt++; continue; }
      /* 入口 D=1 ⇒ 十进制模式无口径，整带不判定（与网格侧同一规则，见 §不判定） */
      if((r.stIn&8)!==0){ sum.skipDec=(sum.skipDec||0)+1; LIVE_SUM.skipDec++; continue; }
      if(!Number.isInteger(r.p29)||!Number.isInteger(r.p2a))
        throw new Error("实战记录缺入口指针字段 "+f+" seq="+r.s);
      if(!Array.isArray(r.pg)||r.pg.length<4||!Number.isInteger(r.head))
        throw new Error("实战记录缺窗口映射或行首字节字段 "+f+" seq="+r.s
          +"（采集器需带 pg/bankOk/head 的 ROM 读口径）");
      /* 模型的读集按址区间分三路：RAM 窗＝需要现场 RAM 快照（采集器没记 ⇒ 不计入判据）；
       * $8000+＝按 pg 读卡带（判据）；$0800–$7FFF＝既不在 RAM 窗也不在卡带窗，无法复算。*/
      const post=modelPost({a:r.A,p29:r.p29,p2a:r.p2a});
      if(post<RAM_N){ sum.skipRam++; LIVE_SUM.skipRam++; continue; }
      if(post<0x8000||post>=0x10000){ sum.skipMid++; LIVE_SUM.skipMid++; continue; }
      if(r.bankOk!==1){ sum.skipBank++; LIVE_SUM.skipBank++; continue; }
      const c=CTX({a:r.A,p29:r.p29,p2a:r.p2a,st:r.stIn,pg:r.pg,seed:SEED0});
      const res=one(c);
      LIVE_SUM.hop++; sum.judged++;
      LIVE_SUM.siteSeen[r.site]=(LIVE_SUM.siteSeen[r.site]||0)+1;
      LIVE_SUM.immSites+=(r.kind==="imm")?1:0;
      LIVE_SUM.streamSites+=(r.kind==="stream")?1:0;
      if(r.kind==="imm"&&r.A!==immOf[r.site]) LIVE_SUM.immBad++;
      LIVE_SUM.advSeen[r.A]=(LIVE_SUM.advSeen[r.A]||0)+1;
      const mm=res.mm, md=res.md;
      if(mm.steps!==md.steps) LIVE_SUM.stepsBad++;
      if(res.bad.length){ LIVE_SUM.mmBad++; continue; }
      if(md.pc29!==r.d29||md.pc2a!==r.d2a){ LIVE_SUM.postBad++; sum.postBad++; continue; }
      /* 行首字节在实战侧**不再是种植输入**：它由 post 址＋pg 映射从卡带里读出来，
       * 于是"给定 adv 与流指针，下一行首字节是什么"重新变成被预测的量（headBad）。
       * 上一版把它种进 RAM 再比观测值，判据按构造恒真——那才是真缺陷。*/
      LIVE_SUM.headJudged++;
      if(md.head!==r.head){ LIVE_SUM.headBad++; continue; }
      if(md.disp!==r.disp) LIVE_SUM.dispBad++;
      if((md.status&0xff)!==r.st) LIVE_SUM.stBad++;
      liveRows.push(Object.assign({t:"hop",tape:name,frame:r.f,seq:r.s,site:r.site,
        kind:r.kind,int:r.int||0},
        {inp:inpOf(c),code:res.code,mcode:codeOf("hop",mm),
         obs:{p29:r.p29,p2a:r.p2a,A:r.A,haddr:r.haddr,head:r.head,pg:r.pg.join(","),
           d29:r.d29,d2a:r.d2a,disp:hex(r.disp,4),st:hex(r.st)}}));
    }
    LIVE_SUM.tapes.push(sum); }
  LIVE_RUN=false;
  gate("G12-live-machine-vs-model",LIVE_SUM.mmBad===0&&LIVE_SUM.hop>0,
    "实战带现场喂给参照机与模型：判定 "+LIVE_SUM.hop+" 跳（跳内中断不计 "+LIVE_SUM.skipInt
    +"、入口 D=1 不判定 "+LIVE_SUM.skipDec+"、post 落 RAM 窗不计 "+LIVE_SUM.skipRam
    +"（采集器不记 RAM 快照）、post 落两个窗之外 "+LIVE_SUM.skipMid
    +"、span 码页不由 pg[1] 选中不计 "+LIVE_SUM.skipBank
    +"），机器⇄模型失配 "+LIVE_SUM.mmBad,
    {judged:LIVE_SUM.hop,bad:LIVE_SUM.mmBad,skipInt:LIVE_SUM.skipInt,skipDec:LIVE_SUM.skipDec,
     skipRam:LIVE_SUM.skipRam,skipMid:LIVE_SUM.skipMid,skipBank:LIVE_SUM.skipBank});
  gate("G13-live-observed",LIVE_SUM.postBad===0&&LIVE_SUM.dispBad===0
      &&LIVE_SUM.stBad===0&&LIVE_SUM.stepsBad===0&&LIVE_SUM.headBad===0&&LIVE_SUM.headJudged>0,
    "模型 ⇄ 现场观测（归因次序 post→head→disp→status）：post 指针 "+LIVE_SUM.postBad
    +"、行首字节 "+LIVE_SUM.headBad+"/"+LIVE_SUM.headJudged
    +"（行首字节由 post 址＋现场 pg 映射从卡带读出，不再是种植输入 ⇒ 它是被预测的量）、"
    +"派发目的址 "+LIVE_SUM.dispBad+"、出口 status "+LIVE_SUM.stBad+"、步数 "
    +LIVE_SUM.stepsBad,
    {postBad:LIVE_SUM.postBad,headBad:LIVE_SUM.headBad,headJudged:LIVE_SUM.headJudged,
     dispBad:LIVE_SUM.dispBad,stBad:LIVE_SUM.stBad,stepsBad:LIVE_SUM.stepsBad});
  gate("G14-live-stub-entry-closure",LIVE_SUM.stubFromBad===0&&LIVE_SUM.stubExec>0
      &&LIVE_SUM.stubSeen.st2>0&&LIVE_SUM.stubSeen.st1===undefined,
    "$B147/$B149 双桩：字面 jmp/jsr 站＝0 但**不是**没入口——实战执行 $B149 "
    +LIVE_SUM.stubSeen.st2+" 次、$B147 "+(LIVE_SUM.stubSeen.st1||0)
    +" 次；入口 from 读数落在 [G16] 那三条分支站之外的＝"+LIVE_SUM.stubFromBad
    +"，另有 "+LIVE_SUM.stubFromRti+" 例 from=rti（中断正好插在分支落到桩与桩执行之间，"
    +"返回址仍是桩入口，程序流归属不变，故单列不混进不符）；$B147 三种静态入口种类全 0 "
    +"且三带 0 次执行 ⇒ 死代码候选（「死」的口径＝已证静态入口种类＋本批观测带，不下死代码结论）",
    {stubExec:LIVE_SUM.stubExec,stubSeen:LIVE_SUM.stubSeen,fromBad:LIVE_SUM.stubFromBad,
     fromRti:LIVE_SUM.stubFromRti});
  gate("G17-live-stub-replay",LIVE_SUM.stubJudged>0&&LIVE_SUM.stubMmBad===0
      &&LIVE_SUM.stubExitBad===0&&LIVE_SUM.stubCBad===0&&LIVE_SUM.stubSpBad===0,
    "双桩实战现场逐条喂参照机＋模型（种栈上返回址，不种别的）：判定 "+LIVE_SUM.stubJudged
    +" 例（缺字段或入口 D=1 不计 "+LIVE_SUM.stubSkip
    +"），机器⇄模型失配 "+LIVE_SUM.stubMmBad+"、rts 出口≠现场观测 "+LIVE_SUM.stubExitBad
    +"、出口 C 不等于桩种类（$B147⇒0／$B149⇒1）"+LIVE_SUM.stubCBad
    +"、sp 两路不符 "+LIVE_SUM.stubSpBad,
    {stubJudged:LIVE_SUM.stubJudged,stubSkip:LIVE_SUM.stubSkip,
     stubMmBad:LIVE_SUM.stubMmBad,stubExitBad:LIVE_SUM.stubExitBad,
     stubCBad:LIVE_SUM.stubCBad,stubSpBad:LIVE_SUM.stubSpBad});
  { const seen=Object.keys(LIVE_SUM.siteSeen).length;
    const stSeen=SITES.filter((s)=>LIVE_SUM.siteSeen[siteKey(s.site)]).length;
    gate("G15-live-site-coverage",LIVE_SUM.immBad===0&&stSeen>0,
      "站点⇒adv 现场配对：立即数站点判定 "+LIVE_SUM.immSites+" 次（不符 "+LIVE_SUM.immBad
      +"）、流读站点判定 "+LIVE_SUM.streamSites+" 次；带内出现的站点 "+stSeen+"/"
      +SITES.length+"（缺的是本带没有的现场，不是采集失效 ⇒ 上游 [T] 计数见采集器 [Q0]）",
      {immJudged:LIVE_SUM.immSites,immBad:LIVE_SUM.immBad,streamJudged:LIVE_SUM.streamSites,
       siteSeen:stSeen,siteTotal:SITES.length,tEntrySeen:seen}); } }
if(LIVE.length) live();
/* ── 落盘 ───────────────────────────────────────────────────────────────────── */
function writeTape(){
  const out=[];
  out.push(JSON.stringify({t:"head",schema:"dd2-advtail-grid/v1",romMd5:ROM_MD5,
    units:Object.keys(UNITS).map((u)=>({u,entry:hex(UNITS[u].entry,4),
      span:u==="hop"?[[hex(TAIL,4),hex(TAIL_HI,4)],[hex(DISP,4),hex(DISP_HI,4)]]
        :(u==="st1"?[[hex(ST1,4),hex(ST1_HI,4)]]:[[hex(ST2,4),hex(ST2_HI,4)]]),
      exit:UNITS[u].exit===null?null:hex(UNITS[u].exit,4),instrs:NODES[u].length})),
    nodes:Object.keys(NODES).map((u)=>({u,addrs:NODES[u].map((d)=>hex(d.a,4)),
      fullpath:FULLPATH[u]})),
    sites:SITES.map((s)=>({site:hex(s.site,5),mn:s.mn,kind:s.kind,
      imm:s.imm===null?null:hex(s.imm),src:hex(s.site-2,5)})),
    stubSites:{b147:S1S.length,b149:S2S.length,
      b147Branch:S1B.map((x)=>hex(x.site,5)),b149Branch:S2B.map((x)=>hex(x.site,5)+":"+x.mn),
      b139Branch:TAILB.map((x)=>hex(x.site,5)),gateSpan:[hex(GATE_LO,4),hex(GATE_HI,4)]},
    tbl:{addr:hex(TBL,4),n:TBL_N},window:["0000","0800"],
    enc:{inpW:INP_W,inpFields:INP_FIELDS,codeW:CODEW,codeFields:CODE_FIELDS,
      flagBits:["pat","headPlanted","ovl","stk","haddrExplicit","p29Planted","p2aPlanted"],
      pg:"pg0..pg3＝四个 8K 窗口的 MMC3 bank 号；flat(a)=pg[(a-$8000)>>13]*$2000+(a&$1FFF)"
        +"；网格侧恒为 PG0，实战侧＝现场读数",
      sentinels:{ovlIdx:"ff＝无覆盖（表只有 "+TBL_N+" 项，取不到 ff）",
        haddr:"ffff＝未显式给出（$800 窗取不到 ffff）",
        p29p2a:"看 flag bit5/bit6，不看值——$FF 是 H-CROSS/H-WRAP 扫到的真值"}},
    consts:{status0:hex(STATUS0),sp0:hex(SP0),seed0:hex(SEED0,8),pg0:PG0.join(","),
      rawNote:"raw 视口按 flat 址=a 逻辑址列出，只在 pg="+PG0.join(",")+" 时成立（PG0 恒等映射）",
      winPat:"ram[i]=2*(i&0x3f)",mulberry32:"JS 原文：第二个 imul 用种子 a，不是 t"},
    layers:LAYERS.map((L)=>({id:L.id,unit:L.unit,n:L.n,sweep:L.sweep,fixNote:L.fixNote,
      note:L.note,codesW:CODEW[L.unit],inpW:INP_W,path:L.unit==="hop"?true:true})),
    gates:{scope:"grid",names:GRID_GATES.names,pass:GRID_GATES.pass,
      fail:GRID_GATES.fail}}));
  out.push(JSON.stringify({t:"raw",lo:"8000",hi:"10000",
    hex:(function(){ let s=""; for(let a=0x8000;a<0x10000;a++) s+=hex(PRG[a]); return s; })()}));
  for(const L of LAYERS)
    out.push(JSON.stringify({t:"layer",id:L.id,unit:L.unit,n:L.n,sweep:L.sweep,
      fixNote:L.fixNote,note:L.note,inp:L.pts,codes:L.codes,paths:L.paths}));
  /* 只写冻结过的网格闸门行：挂上 --live 之后 gateRes 会长出实战闸门，
   * 若这里跟着 gateRes 走，同一份网格 golden 会随 --live 变化（第一版正是这样）。*/
  for(const g of GRID_GATES.rows) if(g.name) out.push(JSON.stringify(Object.assign({t:"gate",
    scope:"grid"},g)));
  fs.writeFileSync(OUT,out.join("\n")+"\n");
}
function writeLive(){
  const out=[];
  out.push(JSON.stringify({t:"head",schema:"dd2-advtail-live/v1",romMd5:ROM_MD5,
    kind:"live",srcTapes:LIVE_SUM.tapes.map((s)=>s.name),
    enc:{inpW:INP_W,inpFields:INP_FIELDS,codeW:CODEW,codeFields:CODE_FIELDS},
    bands:LIVE_SUM.tapes,sum:LIVE_SUM,
    gates:{scope:"live",names:gateRes.slice(GRID_GATES.names.length).map((g)=>g.name),
      pass:gateRes.slice(GRID_GATES.names.length).filter((g)=>g.ok).length,
      fail:gateRes.slice(GRID_GATES.names.length).filter((g)=>!g.ok).length}}));
  for(const r of liveRows) out.push(JSON.stringify(r));
  for(const g of gateRes.slice(GRID_GATES.names.length))
    if(g.name) out.push(JSON.stringify(Object.assign({t:"gate",scope:"live"},g)));
  fs.writeFileSync(OUTL,out.join("\n")+"\n");
}
writeTape();
if(LIVE.length) writeLive();
/* ── 控制台汇总 ─────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
L("# P5c12 推进尾 $B139 机器级分层差分  grid="+OUT.replace(W+"/","")
  +(LIVE.length?"  live="+OUTL.replace(W+"/",""):"")
  +"  用时 "+((Date.now()-T0)/1000).toFixed(1)+"s");
L("# ROM md5="+ROM_MD5+"  静态站点：jmp $B139＝"+SITES.length+"（imm "+N_IMM
  +"／stream "+N_STR+"）  $B147/$B149＝0 站");
L("");
L("## 层（网格共 "+gridExec+" 点）");
for(const x of LAYERS) L("  "+x.id.padEnd(11)+" n="+String(x.n).padStart(5)
  +"  bad="+x.bad+"  出口类别="+JSON.stringify(x.cls)+"  "+x.sweep);
L("");
L("## 闸门：网格 "+GRID_GATES.pass+"/"+GRID_GATES.names.length
  +(LIVE.length?"，实战 "+gateRes.slice(GRID_GATES.names.length).filter((g)=>g.ok).length
    +"/"+(gateRes.length-GRID_GATES.names.length):""));
for(const g of gateRes) L("  ["+(g.ok?"PASS":"FAIL")+"] "+g.name.padEnd(26)+" "+g.note);
if(fails.length){ L(""); L("## ⚠ 失配样本（最多 40 条）");
  for(const f of fails.slice(0,40)) L("  "+JSON.stringify(f)); }
if(LIVE.length){ L(""); L("## 实战带");
  for(const s of LIVE_SUM.tapes) L("  "+s.name+"  记录="+s.recs+" [T]="+s.T+" [H]="+s.H
    +" 判定="+s.judged+" 中断不计="+s.skipInt+" RAM窗post不计="+s.skipRam
    +" 窗间不计="+s.skipMid+" 码页不符不计="+s.skipBank
    +" 双桩判定="+s.stubJudged
    +" D=1 不判定="+s.skipDec+" post 失配="+s.postBad);
  L("  adv 现场分布＝"+JSON.stringify(LIVE_SUM.advSeen));
  L("  站点现场计数＝"+JSON.stringify(LIVE_SUM.siteSeen)); }
L("");
L("## 结论："+(gateRes.every((g)=>g.ok)?"GATE PASS":"GATE FAIL")
  +"  grid points="+gridExec+" mismatch="+LAYERS.reduce((n,x)=>n+x.bad,0)
  +" faceBad="+faceBad+" pathBad="+Object.values(PATHBAD).reduce((a,b)=>a+b,0)
  +(LIVE.length?"  live points="+LIVE_SUM.hop+" mmBad="+LIVE_SUM.mmBad
    +" postBad="+LIVE_SUM.postBad+" dispBad="+LIVE_SUM.dispBad
    +" headBad="+LIVE_SUM.headBad+" stBad="+LIVE_SUM.stBad:""));
