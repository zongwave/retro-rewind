"use strict";
/* P5c11 · dd2-rowinterp-grid/v1 生成器：记录行解释器三站的机器级分层差分——
 *  · rowinterp    ＝ sprite_attr_dispatch_patch 头部 ph$0ae21–ph$0ae35 ＋ 头B ph$0ae66–ph$0ae76
 *  · attrjmpi     ＝ attr_vector_jmpi 独立入口 ph$0ae66–ph$0ae76（$AE35 与四个外部站共用）
 *  · postdispatch ＝ 派发后补丁段 ph$0ae38–ph$0ae65 —— 全 PRG **无字面 jsr/jmp 站**，
 *                   只能由 jsr $AE66 压栈的返回址 #$AE38 经 handler 的 RTS 弹回进入
 * 在真 6502 解释器上逐点执行，产出机器级 golden。与 P5c1–P5c10 同一台参照机
 * （Machine＋完整 ROM 图，**不** enableCompiled）。三站都在 8KB block 5
 * ⇒ prg[0]=4、prg[1]=5，逻辑址＝phys（不换位）。
 *
 * 为什么值得单独一条通道（P5c10 留下的不判定正好在此接续）：
 *  ① P5c10 把「装载臂 jsr $AE21 出去到哪」登记为不判定 —— 本通道就是那一站；
 *  ② 发射格 $0E..$12（装载臂写的三连＋两槽号）是 $AE21 的输入，而行指针 $BA32 表、
 *     行首字节 ($29),0 与属性向量表 $AE79 的目标派发**从未在真 6502 上逐点执行过**；
 *  ③ 静态普查（G0b 现算）：jsr/jmp 目标＝$AE21 恰 2 站（都在装载臂体内）、＝$AE66 恰 5 站
 *     （span 内 1 ＋ 外部 4，含 $B144 续派发尾）、＝$AE38 **0 站** —— 返回机制由此从
 *     读码变成机器证人（G9）。
 *
 * 通道口径（三条都是「首次终止型离开」）：
 *  · 边界＝**第一次 jmpi $AE76 执行完**：派发目的址＝离开后 CPU 的 PC，与模型按表字节独立
 *    算出的目的址逐字符对拍；机器在此停下，**不执行目标 handler**。jmpi 目的址即使落回
 *    span 内（表项 0＝$AE9D 的纯 RTS 形状）也算离开——否则会把 handler 体算进本通道。
 *  · rts 出口＝span 内最后一条实际执行到的指令址 $AE65；弹的是预置返回址 $B400（span 外）。
 *  · 三站各自入口：$AE21 ／ $AE66 ／ $AE38。
 *
 * 两张表是 **ROM**，不是 RAM（本批自我纠错①，见 evidence §2）：$BA32 行指针表与
 * $AE79 属性向量表都被 CPU 以绝对址读取，往 RAM 窗种值 CPU 永远读不到。因此现场用
 * 「ROM 覆盖层」表达——每个点先把两段 ROM 还原成原文，再按点写覆盖字节，机器侧写进
 * bus.mem（MMC3 把 PRG 拷进 mem，读走 mem），模型侧写进同一个覆盖表 ⇒ 两边读同一份字节。
 *
 * 用法: node tools/rowinterp_grid.js [--out tapes/dd2_rowinterp_grid_v1.jsonl]
 *         [--live /tmp/p5c11/ri_*.jsonl] [--live-out tapes/dd2_rowinterp_live_v1.jsonl]
 * 没有 --quick：减层会换 golden，宁可慢，不给读数者一份名不副实的「主盘」。 */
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
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed0b, SP0=0xfd, STEP_BUDGET=200;
/* RAM 现场窗：零页＋镜像（$43,x／$4A,x 折回零页，栈在 $0100–$01FF）＋$0300–$03FF
 * ＋行窗 $0400–$04FF（$03C8,x／$03E7,x 绝对变址最远 $04E6，行指针也只允许落这里）。
 * 三窗互不重叠——上一稿 hi＝$0300–$04FF 与 row＝$0400–$04FF 重叠，模型的址解析只会命中
 * 先注册的那一个，行窗样式永远读不到（自我纠错②）。 */
const WINDOWS=[["lo",0x0000,0x0200],["hi",0x0300,0x0100],["row",0x0400,0x0100]];
const STACK=[0x0100,0x0200];
const PTAB=0xba32, TBL=0xae79;                 /* 行指针表／属性向量表，都在 ROM */
const ROMPATCH=[[PTAB,0x100],[TBL,0x100]];     /* 每点先还原原文的两段 ROM */
const OUT=arg("--out",path.join(W,"tapes/dd2_rowinterp_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_rowinterp_live_v1.jsonl"));
const LIVE=LIST("--live");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>n.toString(16).padStart(4,"0");
const h2=(n)=>(n&255).toString(16).padStart(2,"0");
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
  if(pc!==hi) throw new Error("span 尾对齐失败：线性反汇编走到 $"+pc.toString(16)
    +" ≠ $"+hi.toString(16));
  return ins; }
/* ── 三站常量 ───────────────────────────────────────────────────────────────── */
const DISP_PC=0xae76, RTS_PC=0xae65;
const R1_DEF={id:"rowinterp",name:"sprite_attr_dispatch_patch",entry:0xae21,lo:0xae21,hi:0xae9d,
  cells:"emit",cellNote:"目的单元＝发射格 $0E $0F $10 $11 $12 ＋行指针 $29:$2A",
  exitPc:{dispatch:DISP_PC}};
const R2_DEF={id:"attrjmpi",name:"attr_vector_jmpi",entry:0xae66,lo:0xae66,hi:0xae9d,
  cells:"attr",cellNote:"目的单元＝行指针 $29:$2A（只读证人）＋目的址寄存器 $2B:$2C",
  exitPc:{dispatch:DISP_PC}};
const R3_DEF={id:"postdispatch",name:"post_dispatch_patch",entry:0xae38,lo:0xae38,hi:0xae66,
  cells:"x4",cellNote:"目的单元＝$43,x／$4A,x／$03C8,x／$03E7,x（x＝$11 的读回值，逐点算址）",
  exitPc:{rtsPost:RTS_PC}};
const DEF={rowinterp:R1_DEF,attrjmpi:R2_DEF,postdispatch:R3_DEF};
const CLS={dispatch:"0",rtsPost:"1"};
const CLS_NAME={dispatch:"dispatch",rtsPost:"rts-post"};
/* 逐点目的单元：$43/$4A 是零页变址（折回 $00–$FF），$03C8/$03E7 是绝对变址（不折回）。 */
function cellAddrs(ru,x){
  if(ru==="rowinterp") return [0x0e,0x0f,0x10,0x11,0x12,0x29,0x2a];
  if(ru==="attrjmpi") return [0x29,0x2a,0x2b,0x2c];
  return [(0x43+x)&0xff,(0x4a+x)&0xff,(0x03c8+x)&0xffff,(0x03e7+x)&0xffff]; }
/* ── 现场 ⇒ 内存 ────────────────────────────────────────────────────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
/* 样式（pattern）：全部只依赖**已写入的标量**，读者可脱离生成脚本复算。
 *  rowPtr(i)   行指针表项 i＝$0E&$7F ⇒ 行指针，恒落行窗 $0400–$04FF
 *  rowPat(j)   行窗字节＝2·(j&$3F) ⇒ 属性表索引＝($29),0&$7F＝2·(j&$3F) ≤ $7E
 *  attrPat(j)  属性表项 j ⇒ 目的址＝表自身址＋2·索引（样式层的派发目的址因此可预测）
 *  idPat       恒等样式 mem[a]＝a&$FF（零页窗） */
const rowPtr=(i)=>0x0400+8*(i&0x1f);
const rowPat=(j)=>(2*(j&0x3f))&0xff;
const attrPat=(j)=>(TBL+2*(j&0x7f))&0xffff;
const split16=(v)=>[v&0xff,(v>>8)&0xff];
const F0F=(v0e)=>(v0e^0xa5)&0xff;          /* $0F＝$0E 的 xor 常数：两列永不相等 */
const F10=(y12)=>(y12^0x3c)&0xff;          /* $10＝$12 的 xor 常数：配对口径只依赖 $12 */
/* 种植单元槽：址一律由 resolveHead／resolveRow 解析（null＝不种）。*/
const CSLOTS=["c43","c4a","crow0","row1","row4","row5","cE7","cC1","zp29","zp2a"];
const CTX=(o)=>Object.assign({v0e:0,x11:0,y12:0,v04:0,v05:0,sp:SP0,ru:"rowinterp",
  c43:null,c4a:null,crow0:null,row1:null,row4:null,row5:null,cE7:null,cC1:null,ptReal:false,
  ptLo:null,ptHi:null,atLo:null,atHi:null,zp29:null,zp2a:null,
  idPat:false,rowPatOn:false,attrPatOn:false,fill:null,junk:JUNK_SEED,
  status:undefined,lo:null,hi:null,row:null,rs:null},o);
let pointTag=0;
/* 址解析器＝全工具唯一的址来源（applyCtx 种植、闸门预测、G7 允许写面都走它）。
 * 分两段：resolveHead 只依赖标量（决定行指针），resolveRow 需要"行首字节能不能预测"。
 * 预测不了的地方返回 null，绝不猜。 */
function resolveHead(ctx){
  const v0e=ctx.v0e&0xff, x=ctx.x11&0xff, y=ctx.y12&0xff;
  const pidx=v0e&0x7f;                    /* ASL 只吃 bit0..6 ⇒ 表内偏移 2·($0E&$7F) */
  const q=split16(rowPtr(pidx));
  const pLo=(ctx.ptLo===null||ctx.ptLo===undefined)?q[0]:ctx.ptLo&0xff;
  const pHi=(ctx.ptHi===null||ctx.ptHi===undefined)?q[1]:ctx.ptHi&0xff;
  const tabPtr=(pHi<<8)|pLo;              /* 头部写进 $29:$2A 的值（ROM 表项给出） */
  const ptReal=!!ctx.ptReal;               /* 实战带：行指针表读 ROM 真值，不覆盖 */
  if(ptReal){ const p=PTAB+2*pidx; return {ru:ctx.ru||"rowinterp",v0e,x,y,pidx,
      pLo:PRG[p],pHi:PRG[p+1],tabPtr:(PRG[p+1]<<8)|PRG[p],zpPtr:null,
      ptr:(ctx.ru==="attrjmpi")?(function(){
        if(ctx.zp29!==null&&ctx.zp29!==undefined&&ctx.zp2a!==null&&ctx.zp2a!==undefined)
          return ((ctx.zp2a&0xff)<<8)|(ctx.zp29&0xff);
        if(ctx.lo&&ctx.lo.length>0x2a&&ctx.lo[0x29]!==null&&ctx.lo[0x2a]!==null)
          return ((ctx.lo[0x2a]&0xff)<<8)|(ctx.lo[0x29]&0xff);
        return null; })():(((PRG[p+1]<<8)|PRG[p])),
      a43:(0x43+x)&0xff,a4a:(0x4a+x)&0xff,aC8:(0x03c8+x)&0xffff,aE7:(0x03e7+x)&0xffff}; }
  let zpPtr=null;                          /* attrjmpi 独立入口：$29:$2A 由现场直接给 */
  if(ctx.zp29!==null&&ctx.zp29!==undefined&&ctx.zp2a!==null&&ctx.zp2a!==undefined)
    zpPtr=((ctx.zp2a&0xff)<<8)|(ctx.zp29&0xff);
  else if(ctx.lo&&ctx.lo.length>0x2a&&ctx.lo[0x29]!==null&&ctx.lo[0x2a]!==null)
    zpPtr=((ctx.lo[0x2a]&0xff)<<8)|(ctx.lo[0x29]&0xff);
  return {ru:ctx.ru||"rowinterp",v0e,x,y,pidx,pLo,pHi,tabPtr,zpPtr,
    ptr:(ctx.ru==="attrjmpi")?zpPtr:tabPtr,
    a43:(0x43+x)&0xff,a4a:(0x4a+x)&0xff,aC8:(0x03c8+x)&0xffff,aE7:(0x03e7+x)&0xffff};
}
/* 现场某址的入口字节（只到"可预测"为止；垃圾现场返回 null） */
function effByte(ctx,h,addr,ov){
  if(addr in ov) return ov[addr];
  if(addr>=0x8000) return PRG[addr];
  for(const [k,lo,n] of WINDOWS){
    if(addr>=lo&&addr<lo+n){ const i=addr-lo, rec=ctx[k];
      if(rec) return (i<rec.length&&rec[i]!==null&&rec[i]!==undefined)?rec[i]&0xff:0;
      if(patFor(ctx,k)) return k==="row"?rowPat(i):(addr&0xff);
      return null; } }                       /* fill／垃圾：不预测
                                              */
  return null; }
function patFor(ctx,k){ return (k==="lo"||k==="hi")?ctx.idPat:ctx.rowPatOn; }
function resolveRow(ctx,h,ov){
  const ptr=h.ptr; let rb=null;
  if(ptr===null||ptr===undefined){
    if(ctx.crow0!==null&&ctx.crow0!==undefined)
      throw new Error("行指针不可预测（$29:$2A 未种）却要种行字节");
  } else if(ptr<0x0400||ptr>0x04fb){
    if(ctx.crow0!==null&&ctx.crow0!==undefined)
      throw new Error("行指针 $"+hex4(ptr)+" 不落行窗 ⇒ 行字节无法种植");
    rb=effByte(ctx,h,ptr,ov);               /* 实战带：行指针落在 ROM 记录域等 */
  } else {
    const roff=ptr-0x0400;
    if(ctx.crow0!==null&&ctx.crow0!==undefined) rb=ctx.crow0&0xff;
    else if(ctx.row) rb=(ctx.row.length>roff&&ctx.row[roff]!==null&&ctx.row[roff]!==undefined)
      ?ctx.row[roff]&0xff:0;
    else if(ctx.rowPatOn) rb=rowPat(roff);
    else rb=effByte(ctx,h,ptr,ov); }
  const aidx=rb===null?null:rb&0x7f;
  let aAddr=null,aLo=null,aHi=null;
  const planted=(ctx.atLo!==null&&ctx.atLo!==undefined)||(ctx.atHi!==null&&ctx.atHi!==undefined);
  if(planted||ctx.attrPatOn){
    if(aidx===null) throw new Error("要种／要样式化属性表项，但行首字节不可预测");
    aAddr=(TBL+2*aidx)&0xffff;
    const aq=split16(attrPat(aidx));
    aLo=(ctx.atLo===null||ctx.atLo===undefined)?aq[0]:ctx.atLo&0xff;
    aHi=(ctx.atHi===null||ctx.atHi===undefined)?aq[1]:ctx.atHi&0xff; }
  return {rb,aidx,aAddr,aLo,aHi};
}
function applyCtx(m,ctx){
  const mem=m.bus.mem;
  /* ⓪ ROM 覆盖区还原成原文 ⇒ 每点独立，杜绝"跑到第几点"残留在表里 */
  for(const [lo,n] of ROMPATCH) for(let i=0;i<n;i++) mem[lo+i]=PRG[lo+i];
  const ov=Object.create(null);
  const patchRom=(a,v)=>{ mem[a&0xffff]=v&0xff; ov[a&0xffff]=v&0xff; };
  const fillWin=(key,lo,n)=>{
    const rec=ctx[key];
    for(let i=0;i<n;i++){ const a=lo+i;
      if(rec&&i<rec.length){ mem[a]=(rec[i]===null||rec[i]===undefined)?0:rec[i]&0xff; continue; }
      if(rec){ mem[a]=0; continue; }   /* 记录窗短于窗宽：余下填 0，口径见 head.fillRule */
      if(patFor(ctx,key)){ mem[a]=key==="row"?rowPat(i):(a&0xff); continue; }
      if(ctx.fill!==null&&ctx.fill!==undefined){ mem[a]=ctx.fill&0xff; continue; }
      if(ctx.junk!==null&&ctx.junk!==undefined){
        if(!m.__rnd||m.__rndSeed!==ctx.junk||m.__rndPoint!==pointTag){
          m.__rnd=mulberry32(ctx.junk); m.__rndSeed=ctx.junk; m.__rndPoint=pointTag; }
        mem[a]=(m.__rnd()*256)|0; continue; }
      mem[a]=0; } };
  /* ① 三个 RAM 窗 */
  for(const [k,lo,n] of WINDOWS) fillWin(k,lo,n);
  /* ② 标量。**只有 CTX 里真有标量字段的那五格**用标量：$04 $05 $0E $11 $12。
   *    $0F/$10 不是 CTX 标量（没有字段），因此走 head.fillRule 的既定优先级
   *    "记录窗 ＞ 样式 ＞ fill ＞ junk"：带真实 lo 窗（实战带）⇒ 用记录字节；
   *    只有样式点才用 $0E/$12 的 xor 派生值（F0F/F10 存在的理由：避免恒等样式下
   *    与 $0E/$12 巧合相等掩盖列错位，并让成对对照层 G6／G8 两边同值）。
   *    本批最贵自我纠错⑤：初稿无条件写 F0F/F10，于是实战带把真实快照里的 $0F/$10
   *    覆写成派生值，却拿它去对拍真实观测的 o0f/o10 —— 七格里有两格被自己的种植
   *    覆写，判据按构造恒假（G11 310/310 全红），而参照机与模型在覆写后的字节上
   *    仍然一致 ⇒ G2 全绿。失配是判据失效，不是反例；先修判据，不动模型语义。
   *    $43+x 落在 $00–$42 的点会改写 $04/$05/$0E/$0F/$10 —— 那是"标量先写、种植单元后写"
   *    的既定口径；$43+x 永不落 $11/$12（要 x＝$43+$11−$100 无解），故 $11/$12 总是标量值。 */
  mem[0x04]=ctx.v04&0xff; mem[0x05]=ctx.v05&0xff;
  mem[0x0e]=ctx.v0e&0xff; mem[0x11]=ctx.x11&0xff; mem[0x12]=ctx.y12&0xff;
  /* recWin 与 fillWin 同语义：无记录窗 ⇒ null（交给样式）；有记录窗但该项为 null／
   * 窗短 ⇒ 0（head.fillRule），不回落成样式。 */
  const recWin=(a)=>{ const rec=ctx.lo; if(!rec) return null;
    return (a<rec.length&&rec[a]!==null&&rec[a]!==undefined)?rec[a]&0xff:0; };
  mem[0x0f]=recWin(0x0f)===null?F0F(ctx.v0e):recWin(0x0f);
  mem[0x10]=recWin(0x10)===null?F10(ctx.y12):recWin(0x10);
  const h=resolveHead(ctx);
  /* ③ ROM 覆盖：行指针表项（址只依赖 $0E；ptReal＝实战带读真值，不覆盖） */
  if(!ctx.ptReal){ patchRom(PTAB+2*h.pidx,h.pLo); patchRom(PTAB+2*h.pidx+1,h.pHi); }
  /* ④ 行首字节 ⇒ 属性表项覆盖 */
  const rw=resolveRow(ctx,h,ov);
  if(rw.aAddr!==null){ patchRom(rw.aAddr,rw.aLo); patchRom(rw.aAddr+1,rw.aHi); }
  /* ⑤ 种植单元（址全部来自 resolveHead） */
  const cslot=(k)=>{ switch(k){
    case "c43": return h.a43; case "c4a": return h.a4a;
    case "crow0": return h.ptr===null?null:h.ptr+0; case "row1": return h.ptr===null?null:h.ptr+1;
    case "row4": return h.ptr===null?null:h.ptr+4; case "row5": return h.ptr===null?null:h.ptr+5;
    case "cE7": return h.aE7; case "cC1": return (0x03c1+h.y)&0xffff;
    case "zp29": return 0x29; case "zp2a": return 0x2a; } return null; };
  for(const k of CSLOTS){ const v=ctx[k]; if(v===null||v===undefined) continue;
    const a=cslot(k); if(a===null) continue; mem[a&0xffff]=v&0xff; }
  /* ⑤b 预置返回址必须在 eff 快照之前写进栈：模型的 rts 弹的就是这份快照，
   *     与机器侧 execMachine 的同址预置幂等重叠（栈窗本就从写面中排除）。 */
  { const spE=ctx.sp&0xff;
    mem[0x0100+((spE+1)&0xff)]=RET&0xff; mem[0x0100+((spE+2)&0xff)]=(RET>>8)&0xff; }
  /* ⑥ 实战带 read-set：采集器登记的"本条路径实际读过的址⇒入口值"，最后覆盖 */
  if(ctx.rs) for(const pair of ctx.rs) mem[pair[0]&0xffff]=pair[1]&0xff;
  const eff={};
  for(const [k,lo,n] of WINDOWS){ const t=new Uint8Array(n);
    for(let i=0;i<n;i++) t[i]=mem[lo+i]; eff[k]=t; }
  eff.ov=ov; eff.v04=mem[0x04]; eff.v05=mem[0x05]; eff.v0e=mem[0x0e];
  eff.x11=mem[0x11]; eff.y12=mem[0x12]; eff.sp=ctx.sp&0xff;
  return eff;
}
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK;
  m.mmc3.reloadPrg(); return m; }
const MACH=newMachine();
/* ── 模型内存：三窗＋ROM 覆盖层（覆盖层优先，其余读 ROM 原文）──────────────── */
function modelMem(eff){
  const buf={}; for(const [k,lo,n] of WINDOWS) buf[k]=Uint8Array.from(eff[k]);
  const ov=eff.ov||{};
  const find=(a)=>{ for(const [k,lo,n] of WINDOWS) if(a>=lo&&a<lo+n) return {k,i:a-lo};
    return null; };
  const rdRom=(ph)=>{ ph&=0xffff; if(ph in ov) return ov[ph];
    if(ph<0x8000||ph>=0x10000) throw new Error("ROM 读越界 ph$"+hex4(ph));
    return PRG[ph]; };
  const rd=(a)=>{ a&=0xffff;
    if(a>=0x8000) return rdRom(a);
    const f=find(a); if(!f) throw new Error("模型读到窗口外 $"+hex4(a)); return buf[f.k][f.i]; };
  const w=new Set();
  const wr=(a,v)=>{ a&=0xffff; const f=find(a);
    if(!f) throw new Error("模型写到窗口外 $"+hex4(a)+"="+v);
    if(buf[f.k][f.i]!==v) w.add(a);          /* 写面＝末值≠入口值（与机器侧同口径） */
    buf[f.k][f.i]=v&0xff; };
  const cell=(a)=>{ a&=0xffff; const f=find(a);
    if(!f) throw new Error("目的单元在窗口外 $"+hex4(a)); return buf[f.k][f.i]; };
  return {buf,rd,wr,rdRom,cell,w};
}
/* ── 节点表：n＝该节点的指令条数；act＝该节点的内存决策序列（与指令序一一对应）──
 * 反汇编逐字节见 tools/disph.js 0ae21 0ae9d；G0 把本表与 ROM 字节逐条对拍。 */
const headA=(s)=>{ const p=PTAB+2*(s.rd(0x0e)&0x7f);
  s.wr(0x29,s.rdRom(p)); s.wr(0x2a,s.rdRom(p+1)); };
const headB=(s)=>{ const r=s.rd(s.cell(0x29)|(s.cell(0x2a)<<8));
  const t=(2*(r&0x7f))&0xff;                    /* ASL 折进 8 位 Y ⇒ 2·索引永不跨页 */
  s.wr(0x2b,s.rdRom(TBL+t)); s.wr(0x2c,s.rdRom(TBL+t+1)); };
const NBR="br", NSEQ="seq", NJSR="jsr", NJMPI="jmpi", NRTS="rts";
/* 模型里的 X 寄存器＝LDX 时锁存的值（后续写 $11 不影响它）；未锁存就用＝实现错误。 */
const gx=(s)=>{ if(s.st===undefined||s.st.x===null)
  throw new Error("模型在未执行 LDX $11 的节点上读取了 X 寄存器"); return s.st.x; };
const NODES_R1=[
 {a:0xae21,n:10,kind:NSEQ,next:0xae35,act:headA,
  why:"$29:$2A ← 行指针表[$BA32+2·($0E&$7F)]（ASL 折进 8 位 Y ⇒ 表内偏移≤$FE，bit7 无效）"},
 {a:0xae35,n:1,kind:NJSR,tgt:0xae66,
  why:"JSR $AE66：span 内转移（把返回址 #$AE37 压栈 ⇒ RTS 弹回 $AE38＝postdispatch 入口）"},
 {a:0xae66,n:8,kind:NSEQ,next:0xae76,act:headB,
  why:"$2B:$2C ← 属性向量表[$AE79+2·(($29),0&$7F)]（行首字节 bit7 被 ASL 丢掉）"},
 {a:0xae76,n:1,kind:NJMPI,cls:"dispatch",
  why:"JMPI ($002B)：通道边界＝首次 jmpi 执行完，派发目的址＝离开后 CPU 的 PC"},
 {a:0xae38,n:3,kind:NBR,mn:"bmi",taken:0xae65,next:0xae3e,
  test:(s)=>{ s.st.x=s.rd(0x11);
    return s.rd((0x43+s.st.x)&0xff)>=0x80; },
  why:"LDX $11（锁存 X 寄存器）／LDA $43,X／BMI：$43,x 负 ⇒ 直接 RTS（不补丁）"
    +"；此后 X 不再随 $11 的改写而变（见 $4A,x↔$11 写后读别名）"},
 {a:0xae3e,n:8,kind:NSEQ,next:0xae50,
  act:(s)=>{ const x=s.st.x=s.rd(0x11);   /* 第二条 LDX $11：与机器同址重载 */
    s.wr((0x03e7+x)&0xffff,(s.rd((0x03e7+x)&0xffff)+1)&0xff);
    s.wr((0x4a+x)&0xff,(s.rd((0x4a+x)&0xff)&0xfe)|0x40);
    s.wr((0x03c8+x)&0xffff,0x60); },
  why:"LDX $11（再次锁存）／INC $03E7,x／$4A,x＝($4A,x&$FE)|$40／$03C8,x＝#$60"
    +"；x=$C6 时 $4A,x 折回 $12、x=$C7 时折回 $11 ⇒ 补丁会改写标量本身，"
    +"但 X 寄存器不受影响，Y 要到 $AE5A 的 LDY $12 才重载改写后的 $12"},
 {a:0xae50,n:3,kind:NBR,mn:"bcc",taken:0xae65,next:0xae56,
  test:(s)=>s.rd((0x43+gx(s))&0xff)<0x14,
  why:"再读 $43,x（X 寄存器值；可能是刚被写过的单元）<$14 ⇒ RTS"},
 {a:0xae56,n:2,kind:NBR,mn:"bcs",taken:0xae65,next:0xae5a,
  test:(s)=>s.rd((0x43+gx(s))&0xff)>=0x17,
  why:"$43,x≥$17 ⇒ RTS（合起来＝只在 #$14≤$43,x<$17 续行）"},
 {a:0xae5a,n:4,kind:NBR,mn:"beq",taken:0xae65,next:0xae63,
  test:(s)=>{ const y=s.st.y=s.rd(0x12);   /* LDY $12：此刻可能已被 $4A,x↔$12 别名改写 */
    return (s.rd((0x03c1+y)&0xffff)&0x02)===0; },
  why:"LDY $12（重载改写后的标量）／LDA $03C1,Y／AND #$02：bit1 清 ⇒ RTS"},
 {a:0xae63,n:1,kind:NSEQ,next:0xae65,
  act:(s)=>{ const x=gx(s); s.wr((0x43+x)&0xff,(s.rd((0x43+x)&0xff)+1)&0xff); },
  why:"INC $43,x（x＝$11 的读回值）"},
 {a:0xae65,n:1,kind:NRTS,cls:"rtsPost",
  why:"RTS：弹入口栈顶＋1（网格＝预置 $B400；实战＝jsr $AE35 压的 #$AE37 ⇒ $AE38）"}];
const NODES_R1_HEAD=NODES_R1.slice(0,4);
const NODES_R2=[
 {a:0xae66,n:8,kind:NSEQ,next:0xae76,act:headB,
  why:"$2B:$2C ← 属性向量表[$AE79+2·(($29),0&$7F)]"},
 {a:0xae76,n:1,kind:NJMPI,cls:"dispatch",why:"JMPI ($002B)：通道边界"}];
const NODES_R3=NODES_R1.slice(4);
const NODES={rowinterp:NODES_R1_HEAD,attrjmpi:NODES_R2,postdispatch:NODES_R3};
/* ── G0 结构自检：节点表 ⟺ 反汇编 ──────────────────────────────────────────── */
/* 每个 ru 各自声明它覆盖的址段：rowinterp 只跑头部＋头B（首次 jmpi 即离开），
 * $AE38–$AE65 那段归 postdispatch —— 两段合起来正好铺满代码段 $AE21–$AE79。 */
const RANGES={rowinterp:[[0xae21,0xae38],[0xae66,0xae79]],attrjmpi:[[0xae66,0xae79]],
  postdispatch:[[0xae38,0xae66]]};
function g0(ru,nodes,ins){
  const covered=new Map();
  for(const d of nodes){ let pc=d.a;
    for(let k=0;k<d.n;k++){ if(ins.has(pc)===false)
      return "$"+hex(pc,5)+" 不是 span 内指令起始址（节点 $"+hex(d.a,5)+" 的第 "+k+" 条）";
      covered.set(pc,(covered.get(pc)||0)+1); pc+=ins.get(pc).len; }
    let p=d.a; for(let k=0;k<d.n-1;k++) p+=ins.get(p).len;
    const t=ins.get(p);
    if(d.kind===NBR){
      if(t.mn!==d.mn) return "$"+hex(d.a,5)+" 终止应为 "+d.mn+" 实为 "+t.mn;
      if(d.taken!==t.tgt) return "$"+hex(d.a,5)+" taken 应为 $"+hex(t.tgt,5)
        +" 模型写 $"+hex(d.taken,5);
      if(d.next!==p+t.len) return "$"+hex(d.a,5)+" next 应为 $"+hex(p+t.len,5);
    } else if(d.kind===NJSR){
      if(t.mn!=="jsr"||t.tgt!==d.tgt) return "$"+hex(d.a,5)+" 应以 jsr $"+hex(d.tgt,5)+" 终止";
    } else if(d.kind===NRTS){
      if(t.mn!=="rts") return "$"+hex(d.a,5)+" 应以 rts 终止，实为 "+t.mn;
    } else if(d.kind===NJMPI){
      if(t.mn!=="jmpi") return "$"+hex(d.a,5)+" 应以 jmpi 终止，实为 "+t.mn;
    } else {
      if(BRset.has(t.mn)||t.mn==="jmp"||t.mn==="rts"||t.mn==="jsr"||t.mn==="jmpi")
        return "$"+hex(d.a,5)+" 标成顺序段却以 "+t.mn+" 结束";
      if(d.next!==p+t.len) return "$"+hex(d.a,5)+" next 应为 $"+hex(p+t.len,5);
    } }
  const ranges=RANGES[ru]; let n=0;
  for(const [lo,hi] of ranges){ let pc=lo;
    while(pc<hi){ if(covered.get(pc)!==1) return "$"+hex(pc,5)+" 覆盖次数="+covered.get(pc);
      pc+=ins.get(pc).len; n++; } }
  for(const addr of covered.keys()){
    if(!ranges.some(([lo,hi])=>addr>=lo&&addr<hi))
      return "$"+hex(addr,5)+" 节点覆盖了声明范围之外的指令址"; }
  for(const d of nodes) for(const t of [d.taken,d.next])
    if(t!==undefined&&t!==null&&!nodes.some((e)=>e.a===t))
      return "$"+hex(d.a,5)+" 的转移目标 $"+hex(t,5)+" 不是节点起点";
  if(nodes.some((d)=>d.kind===NRTS)&&!nodes.some((d)=>d.a===0xae65))
    return "有 rts 节点却没有 $AE65 的出口定义";
  const seen=new Set();
  for(const d of nodes) if(d.kind===NBR) for(const t of [d.taken,d.next]) seen.add(t);
  for(const d of nodes) if(d.kind===NSEQ&&!d.next) return "$"+hex(d.a,5)+" 顺序段没有 next";
  return {instrs:n,branches:nodes.filter((d)=>d.kind===NBR).length};
}
/* 静态归属普查：全 PRG 的字面 jsr/jmp 目标＝三站入口 */
function callSites(target){ const out=[];
  for(let i=0;i<PRG.length-2;i++){ const op=PRG[i];
    if(op!==0x20&&op!==0x4c) continue; const t=PRG[i+1]|(PRG[i+2]<<8);
    if(t!==target) continue;
    out.push({site:hex5(i),mn:op===0x20?"jsr":"jmp",
      insideSpan:i>=0xae21&&i<0xae9d?1:0}); }
  return out; }
const SIG=[[[0x0ae21,[0xa6,0x12,0xa5,0x0e]],"$AE21 应是 a6 12 a5 0e（ldx $12 / lda $0e）"],
  [[0x0ae66,[0xa0,0x00,0xb1,0x29]],"$AE66 应是 a0 00 b1 29（ldy #0 / lda ($29),Y）"],
  [[0x0ae38,[0xa6,0x11,0xb5,0x43]],"$AE38 应是 a6 11 b5 43（ldx $11 / lda $43,X）"],
  [[0x0ae76,[0x6c,0x2b,0x00]],"$AE76 应是 6c 2b 00（jmpi ($002b)）"],
  [[0x0ae65,[0x60]],"$AE65 应是 60（rts）"],
  [[0x0ae35,[0x20,0x66,0xae]],"$AE35 应是 20 66 ae（jsr $ae66）"]];
for(const [[ph,bytes],msg] of SIG) for(let i=0;i<bytes.length;i++)
  if(PRG[ph+i]!==bytes[i]) throw new Error("映射自检失败："+msg+" 实为 "+hex(PRG[ph+i]));
/* 代码段 $AE21–$AE79 线性反汇编；$AE79 起是属性向量表的**数据**（先例 TBL-9383：表体在
 * span 内不另立台账），按指令解码会错位（表首 $9d $ae 被读成 3 字节 sta）⇒ 单独校验。 */
const INS=disasm(0xae21,0xae79);
if(PRG[0x0ae9d]!==0x60) throw new Error("映射自检失败：表项 0 的目的址 $AE9D 不是 rts");
/* 宽度自检：$AE79–$AE9D＝36 B＝18 项 ⇒ idiom 头注「18 项」成立。本批自我纠错③：初稿按
 * 20 项读取，把表尾之后 $AE9D 起的 handler 代码字节（60 a6＝rts／ldx $12）当成第 19/20 项。 */
if((0xae79-0xae21)!==0x58||(0xae9d-0xae79)!==36)
  throw new Error("表窗宽度自检失败："+hex(0xae9d-0xae79)+" B");
const G0={}; const RUT={};
for(const ru of Object.keys(DEF)){
  const r=g0(ru,NODES[ru],INS);
  if(typeof r==="string") throw new Error("G0 "+ru+"："+r);
  G0[ru]=r;
  RUT[ru]={def:DEF[ru],nodes:NODES[ru],nod:new Map(NODES[ru].map((d)=>[d.a,d])),g0:r,
    nidx:new Map(NODES[ru].map((d,i)=>[d.a,i]))}; }
/* ── 参照机执行 ─────────────────────────────────────────────────────────────── */
const stkAddr=(sp,off)=>0x0100+((sp+off)&0xff);
function execMachine(ru,m,ctx,opt){
  const def=DEF[ru], mem=m.bus.mem, cpu=m.cpu, o=opt||{};
  const eff=applyCtx(m,ctx);
  const snap={}; for(const [k,lo,n] of WINDOWS) snap[k]=Uint8Array.from(mem.subarray(lo,lo+n));
  const st=(ctx.status!==undefined&&ctx.status!==null)?ctx.status
    :(o.status===undefined?STATUS0:o.status);
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=ctx.sp&0xff;cpu.status=st;cpu.crashed=false;
  const sp0=ctx.sp&0xff;   /* 预置返回址已在 applyCtx ⑤b 写入（rs 之后不再覆盖） */
  const b=m.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0;
  cpu.pc=def.entry;
  const pcs=[]; let steps=0, prev=def.entry;
  for(;;){ const pc=cpu.pc;
    if(!(pc>=def.lo&&pc<def.hi)) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+hex(pc,5)+" crashed="+cpu.crashed);
    pcs.push(pc); cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
    prev=pc;
    if(pc===DISP_PC||pc===RTS_PC) break; }   /* 通道口径：首次 jmpi／rts 执行完即离开 */
  const exit=prev; let disp=null;
  if(exit===DISP_PC) disp=cpu.pc;
  else if(exit===RTS_PC){
    if(cpu.pc<def.lo||cpu.pc>=def.hi){ /* 正常：弹到 span 外 */ }
    else throw new Error("rts 落回 span 内 $"+hex(cpu.pc,5)+"（预置返回址必须落在 span 外）"); }
  else throw new Error("未知出口 pc=$"+hex(exit,5)+"（ru="+ru+"）");
  const wface=[];
  for(const [k,lo,n] of WINDOWS) for(let i=0;i<n;i++){ const a=lo+i;
    if(a>=STACK[0]&&a<STACK[1]) continue;      /* 栈窗单列排除，见 head.stackExcluded */
    if(mem[a]!==snap[k][i]) wface.push(a); }
  const spF=cpu.sp;
  const cells=cellAddrs(ru,eff.x11).map((a)=>mem[a&0xffff]);
  const popped=mem[stkAddr(sp0,1)]|(mem[stkAddr(sp0,2)]<<8);
  const top=(mem[stkAddr(spF,1)]|(mem[stkAddr(spF,2)]<<8));
  return {eff,steps,exit,disp,cells,wface,pcs,
    postTarget:exit===RTS_PC?((popped+1)&0xffff):null,
    stkEntry:[mem[stkAddr(sp0,1)],mem[stkAddr(sp0,2)]],
    postTop:(top+1)&0xffff,
    stkTop:[mem[stkAddr(spF,1)],mem[stkAddr(spF,2)]], spAfter:spF};
}
/* ── 模型执行：节点＝一个控制流决策，act 里一句一个内存决策 ─────────────────── */
function execModel(ru,eff){
  const RUT_=RUT[ru], s=modelMem(eff); s.st={x:null,y:null};
  const R=RUT_;
  let a=R.def.entry, steps=0, guard=0, cls=null, disp=null, postTarget=null; const visits=[];
  for(;;){ const d=R.nod.get(a);
    if(!d) throw new Error("模型落到非节点址 $"+hex(a,5)+"（ru="+ru+"）");
    if(++guard>64) throw new Error("模型节点环路");
    steps+=d.n; visits.push(d.a);
    if(d.act) d.act(s);
    if(d.kind===NSEQ){ a=d.next; continue; }
    if(d.kind===NJSR){ a=d.tgt; continue; }
    if(d.kind===NJMPI){ disp=s.cell(0x2b)|(s.cell(0x2c)<<8); cls=d.cls; break; }
    if(d.kind===NRTS){ const sp=eff.sp;
      postTarget=((s.rd(stkAddr(sp,1))|(s.rd(stkAddr(sp,2))<<8))+1)&0xffff;
      cls=d.cls; break; }
    a=d.test(s)?d.taken:d.next; }
  const cells=cellAddrs(ru,eff.x11).map((x)=>s.cell(x));
  return {cls,steps,cells,disp,postTarget,visits,
    face:[...s.w].sort((x,y)=>x-y)};
}
const codeOf=(ru,o)=>{
  const cls=CLS[o.cls];
  if(cls===undefined) throw new Error("未知类别 "+o.cls);
  let s=cls+hex(o.steps)+hex(o.disp===null?0:o.disp,4);
  for(const c of o.cells) s+=hex(c);
  return s; };
const CODE_W={rowinterp:1+2+4+14,attrjmpi:1+2+4+8,postdispatch:1+2+4+8};
/* ── 对拍容器 ───────────────────────────────────────────────────────────────── */
let totalExec=0, gridExec=0;
const fails=[];
const MCOV={},TRANS={},CLSCOV={},WFACE={},STEPS={};
for(const ru of Object.keys(RUT)){ MCOV[ru]=new Set(); TRANS[ru]=new Set();
  CLSCOV[ru]={}; WFACE[ru]=new Set(); STEPS[ru]={}; }
let LIVE_RUN=false;
function one(ru,ctx,opt){
  const R=RUT[ru], o=opt||{};
  pointTag++;
  const mm=execMachine(ru,MACH,ctx,o);
  const md=execModel(ru,mm.eff);
  if(!LIVE_RUN){
    gridExec++;
    for(const pc of mm.pcs) MCOV[ru].add(pc);
    for(let i=1;i<mm.pcs.length;i++) TRANS[ru].add(mm.pcs[i-1]+">"+mm.pcs[i]);
    CLSCOV[ru][md.cls]=(CLSCOV[ru][md.cls]||0)+1;
    STEPS[ru][mm.steps]=(STEPS[ru][mm.steps]||0)+1;
    for(const a of mm.wface) WFACE[ru].add(a); }
  const bad=[];
  if(md.cls!==clsOfMachine(R,mm.exit)) bad.push("cls");
  if(mm.steps!==md.steps) bad.push("steps");
  if(mm.cells.some((v,i)=>v!==md.cells[i])) bad.push("cells");
  if(mm.disp!==md.disp) bad.push("disp");
  if(mm.postTarget!==md.postTarget) bad.push("postTarget");
  if(mm.wface.join(",")!==md.face.join(",")) bad.push("wface");
  if(bad.length&&!LIVE_RUN&&fails.length<40) fails.push({ru,ctx:briefCtx(ctx),bad,
    m:codeOf(ru,{cls:clsOfMachine(R,mm.exit),steps:mm.steps,disp:mm.disp,cells:mm.cells}),
    d:codeOf(ru,md)});
  const code=codeOf(ru,{cls:md.cls,steps:mm.steps,disp:md.disp,cells:mm.cells});
  if(code.length!==CODE_W[ru]) throw new Error("码宽不符 "+ru+"："+code.length+"≠"+CODE_W[ru]);
  return {m:mm,d:md,bad,ctx,code,
    path:mm.pcs.map((pc)=>{ const i=R.nidx.get(pc); return i===undefined?"?":i; }).join("")};
}
const clsOfMachine=(R,exitPc)=>{ for(const k of Object.keys(R.def.exitPc))
  if(R.def.exitPc[k]===exitPc) return k; return null; };
const briefCtx=(c)=>({v0e:c.v0e,x11:c.x11,y12:c.y12,c43:c.c43,atLo:c.atLo,atHi:c.atHi,
  ptLo:c.ptLo,zp29:c.zp29,junk:c.junk,status:c.status,
  pat:[c.idPat,c.rowPatOn,c.attrPatOn].join("")});
/* ── 层容器 ─────────────────────────────────────────────────────────────────── */
const LAYERS=[];
function layer(id,opt){
  const L={id,ru:opt.ru,fixNote:opt.fixNote||"",sweep:opt.sweep||"",note:opt.note||"",
    path:!!opt.path,pts:[],codes:[],paths:[],faces:[],bad:0,n:0,cls:{},alias:0,
    stk:opt.stk?[]:null};
  LAYERS.push(L);
  L.add=(ctx,tag)=>{ const c2=Object.assign({},ctx,{ru:L.ru});
    const r=one(L.ru,c2,{});
    L.n++; L.pts.push(Object.assign({},c2,{tag:tag||null}));
    L.codes.push(r.code); L.faces.push(r.m.wface); if(L.path) L.paths.push(r.path);
    if(r.bad.length) L.bad++;
    L.cls[r.d.cls]=(L.cls[r.d.cls]||0)+1;
    if(L.stk) L.stk.push({stk:r.m.stkTop,postTop:r.m.postTop,
      stkEntry:r.m.stkEntry,postTarget:r.m.postTarget});
    if(opt.account&&opt.account(r)) L.alias++;
    return r; };
  return L;
}
const rng=(n,f)=>{ for(let i=0;i<n;i++) f(i); };
const STATUS16=[]; for(const k of [0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27])
  STATUS16.push(0x24|((k&1)?0x01:0)|((k&2)?0x02:0)|((k&8)?0x08:0)|((k&16)?0x10:0));
const PAT={idPat:true,rowPatOn:true,attrPatOn:true,junk:null};
/* ══ 头部＋派发链层（rowinterp）══════════════════════════════════════════════
 * 样式层的三件事：行指针＝rowPtr($0E&$7F)（恒落行窗）、行首字节＝rowPat(行内偏移)、
 * 属性表项＝attrPat(索引) ⇒ 每个点的派发目的址都能从层行字段独立复算（G3）。 */
{ const L=layer("A-ROWIDX",{ru:"rowinterp",sweep:"$0E",path:true,
    fixNote:"恒等样式（零页窗 mem[a]=a&$FF）＋行窗样式＋属性表样式，x=$11=0，$12=0",
    note:"行号全 256 值：$29:$2A＝$BA32+2·($0E&$7F)，ASL 只吃 bit0..6 ⇒ bit7 无效"});
  rng(256,(v)=>L.add(CTX(Object.assign({v0e:v},PAT)))); }
{ const L=layer("A-ROWLO",{ru:"rowinterp",sweep:"行首字节 crow0",path:true,
    fixNote:"行首字节直接种成扫描量；行指针＝rowPtr(0)＝$0400；属性表样式",
    note:"行首字节 0..127 ⇒ 属性表索引 0..127 全覆盖（含表尾之后的野派发带）"});
  rng(128,(v)=>L.add(CTX(Object.assign({crow0:v},PAT,{rowPatOn:false})))); }
{ const L=layer("A-ROWHI",{ru:"rowinterp",sweep:"行首字节 bit7 组",path:true,
    fixNote:"同 A-ROWLO，但只扫 bit7 置位的 128 个值",
    note:"ASL 把行首字节折进 8 位 Y ⇒ bit7 不改变任何输出（G6 用 128 对成对全等钉）"});
  rng(128,(v)=>L.add(CTX(Object.assign({crow0:128+v},PAT,{rowPatOn:false})),"hi"+hex(128+v))); }
{ const L=layer("A-ATTRLO",{ru:"rowinterp",sweep:"属性表字节 lo",path:true,
    fixNote:"行首字节=$01（索引 1）、表字节 hi 按样式",
    note:"派发目的址低字节＝表字节原样，不经任何运算（含把目的址种进 span 外的全带）"});
  rng(256,(v)=>L.add(CTX(Object.assign({crow0:1,atLo:v},PAT,{rowPatOn:false})))); }
{ const L=layer("A-ATTRHI",{ru:"rowinterp",sweep:"属性表字节 hi",path:true,
    fixNote:"行首字节=$01（索引 1）、表字节 lo 按样式",
    note:"派发目的址高字节＝表字节原样（hi=$00 ⇒ 目的址 $00xx，照样算离开）"});
  rng(256,(v)=>L.add(CTX(Object.assign({crow0:1,atHi:v},PAT,{rowPatOn:false})))); }
{ const L=layer("A-REAL",{ru:"rowinterp",sweep:"真实表项 idx",path:true,
    fixNote:"属性表**不覆盖**⇒读 ROM 真表；行首字节＝idx",
    note:"18 个真表项逐条在机器上派发：目的址＝ROM 字节的真值"});
  rng(18,(i)=>L.add(CTX(Object.assign({crow0:i},PAT,{rowPatOn:false,attrPatOn:false})),"t"+i)); }
{ const L=layer("A-INTERNAL",{ru:"rowinterp",sweep:"span 内／外目的址",path:true,
    fixNote:"行首字节=$01，表两字节种成目的址本身",
    note:"jmpi 落点即使在 span 内也按口径算离开（否则 handler 体会被算进本通道）"});
  for(const t of [0xae21,0xae38,0xae66,0xae76,0xae9d,0xae9e,0xb139,0x8000])
    L.add(CTX(Object.assign({crow0:1,atLo:t&0xff,atHi:(t>>8)&0xff},
      PAT,{rowPatOn:false,attrPatOn:false})),"d"+hex4(t)); }
{ const L=layer("A-STACK",{ru:"rowinterp",stk:true,stack:true,sweep:"jsr 返回址栈证人",
    fixNote:"表不覆盖⇒目的址＝表项 0＝$AE9D（纯 RTS 的 handler 形状）",
    note:"jsr $AE35 压回 #$AE37 ⇒ 栈顶两字节＋1＝$AE38＝postdispatch 入口；"
      +"$0E=0/1 两点的行首字节＝rowPat(0)/rowPat(8) ⇒ 派发目的址＝真表项 0／16"});
  for(const v of [0,1]) L.add(CTX(Object.assign({v0e:v},PAT,{attrPatOn:false})),"s"+v); }
{ const L=layer("A-PATOFF",{ru:"rowinterp",sweep:"样式关／开对照",path:true,
    fixNote:"同一现场，样式三开关的 2^3 组合＋$0E∈{$00,$41,$80}",
    note:"样式只改『哪一字节被种』，不改控制流：八组合的目的址都＝表字节给出的址"});
  for(const m of [0,1,2,3,4,5,6,7]) for(const v of [0x00,0x41,0x80])
    L.add(CTX(Object.assign({v0e:v,crow0:(m&4)?3:null,idPat:!!(m&1),rowPatOn:!!(m&2),
      attrPatOn:!!(m&4),junk:m&8?null:JUNK_SEED+7*m})),"m"+m+"e"+hex(v)); }
/* ══ attrjmpi 独立入口（$AE66）═══════════════════════════════════════════════
 * 独立入口的差别只有一个：$29:$2A 是现场给的，而不是头部从 $BA32 表里取的。 */
const BZ={zp29:0x00,zp2a:0x04};
{ const L=layer("B-ROWLO",{ru:"attrjmpi",sweep:"($29),0",path:true,
    fixNote:"$29:$2A＝$0400（行窗首字节）、属性表样式",
    note:"独立入口 $AE66（$AE35 与四个外部站共用）：只证派发律本身"});
  rng(128,(v)=>L.add(CTX(Object.assign({},BZ,{crow0:v},PAT,{rowPatOn:false})))); }
{ const L=layer("B-ATTRLO",{ru:"attrjmpi",sweep:"属性表字节 lo",path:true,
    fixNote:"($29),0=$01（索引 1）、表字节 hi 按样式",note:"同 A-ATTRLO 的独立入口形状"});
  rng(256,(v)=>L.add(CTX(Object.assign({},BZ,{crow0:1,atLo:v},PAT,
    {rowPatOn:false,attrPatOn:true})))); }
{ const L=layer("B-REAL",{ru:"attrjmpi",sweep:"真实表项 idx",path:true,
    fixNote:"表不覆盖⇒读 ROM 真表",note:"独立入口的 18 项真表逐条派发",tags:"idx"});
  rng(18,(i)=>L.add(CTX(Object.assign({},BZ,{crow0:i},PAT,
    {rowPatOn:false,attrPatOn:false})),"t"+i)); }
{ const L=layer("B-PTR",{ru:"attrjmpi",sweep:"行指针在行窗内的偏移",path:true,
    fixNote:"$29:$2A＝$0400＋k，行窗＝样式（行字节＝2·(k&$3F)）",
    note:"行指针平移 0..$FB：读的就是那一格，无对齐／掩码副作用"});
  for(let k=0;k<=0xfb;k+=1) if(k%4===0)
    L.add(CTX(Object.assign({zp29:k&0xff,zp2a:0x04},PAT))); }
/* ══ postdispatch 段（独立入口 $AE38，只能由栈返回进入）═════════════════════
 * 三件套判据：$43,x 符号 → 范围 #$14..#$16 → $03C1[$12] bit1。*/
{ const L=layer("C-43",{ru:"postdispatch",sweep:"$43,x",path:true,
    fixNote:"x=$11=$03、$03C1[$12]=$02（判据门放行）、恒等样式",
    note:"$43,x 全 256 值：负⇒只 RTS（零补丁）；#$14..#$16 才可能 INC"});
  rng(256,(v)=>L.add(CTX(Object.assign({c43:v},PAT)))); }
{ const L=layer("C-4A",{ru:"postdispatch",sweep:"$4A,x",path:true,
    fixNote:"$43,x=$20（过 BMI、不进 INC 判据）、恒等样式",
    note:"$4A,x＝($4A,x&$FE)|$40 的全 256 值证人（bit0 被清、bit6 被置）"});
  rng(256,(v)=>L.add(CTX(Object.assign({c4a:v,c43:0x20},PAT)))); }
{ const L=layer("C-C1",{ru:"postdispatch",sweep:"$03C1[$12]",path:true,
    fixNote:"$43,x=$15（判据门正中）、恒等样式",
    note:"只有 bit1 决定 INC $43,x；其余 7 位一律无关（8 对成对全等）"});
  rng(256,(v)=>L.add(CTX(Object.assign({cC1:v,c43:0x15},PAT)))); }
{ const L=layer("C-INC",{ru:"postdispatch",sweep:"$43,x×$03C1[$12] bit1",path:true,
    fixNote:"x=$03",note:"INC 判据的二维交叉（边界 $13/$14/$16/$17 全在带内）"});
  for(const v of [0x00,0x13,0x14,0x15,0x16,0x17,0x7f,0x80,0xfe,0xff]) for(const c1 of [0x02,0x00])
    L.add(CTX(Object.assign({c43:v,cC1:c1},PAT)),"v"+hex(v)+"c"+hex(c1)); }
{ const L=layer("C-X11",{ru:"postdispatch",sweep:"$11",path:true,
    fixNote:"$43,x=$15、$03C1[$12]=$02；恒等样式",
    note:"四个写点随 $11 全 256 值平移：$43/$4A 零页变址折回 $00–$FF，$03C8/$03E7 绝对变址最远 $04E6；"
      +"x∈{$E6,$E7} 时写点就是 $29/$2A"});
  rng(256,(v)=>L.add(CTX(Object.assign({x11:v,c43:0x15,cC1:0x02},PAT)))); }
{ const L=layer("C-RAW1",{ru:"postdispatch",sweep:"写后读别名：$03C8,x ↔ $03C1[$12]",path:true,
    fixNote:"$12＝x＋7 ⇒ $03C1[$12] 就是刚被 sta #$60 写过的那一格",
    note:"范围判据放行后读到的 bit1 是刚写进去的 #$60 bit1＝0 ⇒ 无论入口 $03C1 种什么都不 INC"
      +"（写后读别名把入口值彻底盖掉）"});
  for(const x of [0x03,0x10,0x40,0x80,0xbf,0xff]) for(const c1 of [0x00,0x02,0xff])
    for(const c43 of [0x15,0x14]) L.add(CTX(Object.assign({x11:x,y12:(x+7)&0xff,cC1:c1,c43:c43},
      PAT)),"x"+hex(x)+"c"+hex(c1)+"f"+hex(c43)); }
{ const L=layer("C-RAW2",{ru:"postdispatch",sweep:"写后读别名：$03E7,x ↔ $03C1[$12]",path:true,
    fixNote:"$12＝x＋$26 ⇒ $03C1[$12] 就是刚被 INC 写过的那一格",
    note:"bit1 读的是 INC 之后的值 ⇒ INC 判据取决于（入口值＋1）&2，不是入口值&2"
      +"（给出入口值&2 与结果相反的正例）"});
  for(const x of [0x03,0x20,0x7f]) for(const e7 of [0x00,0x01,0x02,0x03,0x0d,0xfe,0xff])
    L.add(CTX(Object.assign({x11:x,y12:(x+0x26)&0xff,cE7:e7,c43:0x15},PAT)),
      "x"+hex(x)+"e"+hex(e7)); }
/* ══ 无关性层 ══════════════════════════════════════════════════════════════ */
{ const L=layer("I-A",{ru:"rowinterp",sweep:"status×junkSeed",
    fixNote:"样式全关⇒三窗全垃圾＋ROM 表不覆盖；$0E=$03、x=$04",
    note:"无关性：同垃圾种子下 16 个入口 status 必同码；写面 ⊆ 该点允许址",
    account:(r)=>r.m.wface.every((a)=>(a>=STACK[0]&&a<STACK[1])||allowedFace("rowinterp",r.ctx).includes(a))});
  rng(128,(i)=>L.add(CTX({v0e:0x03,x11:0x04,junk:JUNK_SEED+(i%8)*7919,
    status:STATUS16[(i/8)|0]}),"st"+hex(STATUS16[(i/8)|0])+"j"+(i%8))); }
{ const L=layer("I-B",{ru:"attrjmpi",sweep:"status×junkSeed",
    fixNote:"垃圾现场；只种 $29:$2A＝$0400（否则行指针落到未初始化镜像⇒不可观测）",
    note:"无关性（attrjmpi）：status 16 × 垃圾 8",
    account:(r)=>r.m.wface.every((a)=>(a>=STACK[0]&&a<STACK[1])||allowedFace("attrjmpi",r.ctx).includes(a))});
  rng(128,(i)=>L.add(CTX({zp29:0x00,zp2a:0x04,x11:0x01,junk:JUNK_SEED+(i%8)*7919,
    status:STATUS16[(i/8)|0]}),"st"+hex(STATUS16[(i/8)|0])+"j"+(i%8))); }
/* 每站允许的写面（逐点算址；栈窗单列排除，见 head.stackExcluded）*/
function allowedFace(ru,ctx){
  const x=(ctx.x11===null||ctx.x11===undefined)?0:ctx.x11&0xff;
  if(ru==="rowinterp") return [0x29,0x2a,0x2b,0x2c];   /* span 含 jsr $AE66 的头B */
  if(ru==="attrjmpi") return [0x2b,0x2c];
  return [(0x43+x)&0xff,(0x4a+x)&0xff,(0x03c8+x)&0xffff,(0x03e7+x)&0xffff]; }
/* ── 层行的可重放编码 ─────────────────────────────────────────────────────────
 * 一条层行必须能**脱离生成脚本**被重放：fix（该层逐点不变的编码值）＋ swept（逐点变化的
 * 字段与宽度）＋ inp（定宽串接）⇒ 重建 ctx ⇒ 按 head.writeOrder 种内存 ⇒ 判定。
 * 数组字段（记录窗 lo/hi/row 与读集 rs）按「每元素 2 位十六进制、null＝减号」编码；
 * 网格层不接受长窗（G10 的往返自检会翻出宽度不够／键漏了）。 */
const CTX_KEYS=["v0e","x11","y12","v04","v05","sp","c43","c4a","crow0","row1","row4","row5",
  "cE7","cC1","ptReal","ptLo","ptHi","atLo","atHi","zp29","zp2a","idPat","rowPatOn","attrPatOn",
  "fill","junk","status","lo","hi","row","rs"];
const ENCW={v0e:2,x11:2,y12:2,v04:2,v05:2,sp:2,c43:2,c4a:2,crow0:2,row1:2,row4:2,row5:2,
  cE7:2,cC1:2,ptLo:2,ptHi:2,atLo:2,atHi:2,zp29:2,zp2a:2,fill:2,status:2,junk:8,
  idPat:1,rowPatOn:1,attrPatOn:1,ptReal:1};
const BOOL=new Set(["idPat","rowPatOn","attrPatOn","ptReal"]);
const ARR_KEYS=new Set(["lo","hi","row","rs"]);
const encVal=(k,v)=>{
  if(ARR_KEYS.has(k)){ if(v===null||v===undefined) return null;
    if(!Array.isArray(v)) throw new Error("字段 "+k+" 不是数组");
    if(k==="rs") return v.map((pr)=>hex(pr[0],4)+hex(pr[1])).join("");
    return v.map((e)=>e===null||e===undefined?"-":hex(e)).join(""); }
  if(typeof v==="boolean") return v?"1":"0";
  if(v===null||v===undefined) return "-".repeat(ENCW[k]);
  if(k==="junk") return (v>>>0).toString(16).padStart(8,"0");
  if(!(v>=0&&v<=255)) throw new Error("字段 "+k+" 超出一字节："+k+"="+v);
  return hex(v); };
const decVal=(k,t)=>{
  if(ARR_KEYS.has(k)){ if(/^-+$/.test(t)&&k!=="rs") return null;
    if(k==="rs"){ if(t==="") return null; const out=[];
      for(let i=0;i<t.length;i+=6) out.push([parseInt(t.slice(i,i+4),16),parseInt(t.slice(i+4,i+6),16)]);
      return out; }
    const out=[]; for(let i=0;i<t.length;i+=2) out.push(t[i]==="-"?null:parseInt(t.substr(i,2),16));
    return out; }
  if(BOOL.has(k)) return t==="1";
  if(/^-+$/.test(t)) return null;
  if(k==="junk") return parseInt(t,16);
  return parseInt(t,16); };
const encOf=(k,v)=>{ const e=encVal(k,v);
  return e===null?"-".repeat(ARR_KEYS.has(k)?0:ENCW[k]):e; };
function layerEnc(L){
  const fix={}, swept=[], base=CTX({});
  const sig=(q,k)=>JSON.stringify(encOf(k,q[k]===undefined?base[k]:q[k]));
  for(const k of CTX_KEYS){
    let same=true; for(const q of L.pts) if(sig(q,k)!==sig(L.pts[0],k)){ same=false; break; }
    if(same){ fix[k]=encOf(k,L.pts[0][k]===undefined?base[k]:L.pts[0][k]); continue; }
    let w=ARR_KEYS.has(k)?0:ENCW[k];
    if(ARR_KEYS.has(k)){ let mx=0;
      for(const q of L.pts){ const e=encVal(k,q[k]); if(e&&e.length>mx) mx=e.length; }
      if(mx===0) continue;
      if(mx>64) throw new Error("层 "+L.id+" 的数组字段 "+k+" 长 "+mx+" hex ⇒ 网格层不接受种植窗");
      w=mx; }
    swept.push({f:k,w}); }
  const inp=L.pts.map((q)=>swept.map((f)=>{
      const v=q[f.f]===undefined?base[f.f]:q[f.f];
      let e=encVal(f.f,v); if(e===null) e="-".repeat(f.w);
      if(ARR_KEYS.has(f.f)&&e.length<f.w) e=e+"-".repeat(f.w-e.length);
      if(e.length!==f.w) throw new Error("层 "+L.id+" 字段 "+f.f+" 宽度不符："+e.length+"≠"+f.w);
      return e; }).join("")).join("");
  return {fix,swept,inp};
}
for(const L of LAYERS) L.enc=layerEnc(L);
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const LINES=[];
const put=(o)=>LINES.push(JSON.stringify(o));
const gateRes=[];
const gate=(name,ok,note)=>{ gateRes.push({name,ok:ok?1:0});
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log("  · 登记（不作判据）："+name+(note?" —— "+note:""));
const LY=new Map(LAYERS.map((l)=>[l.id,l]));
const dispOf=(c)=>parseInt(c.slice(3,7),16);
const clsOf=(c)=>c.slice(0,1);
const romTbl=(idx)=>PRG[TBL+2*idx]|(PRG[TBL+2*idx+1]<<8);   /* PRG 口径＝物理址原样索引（与 postgate_grid 同） */
const ROM18=[]; for(let i=0;i<18;i++) ROM18.push(romTbl(i));
/* G0 结构＋静态归属 */
{ const cs1=callSites(0xae21), cs2=callSites(0xae66), cs3=callSites(0xae38);
  const ok1=cs1.length===2&&cs1.every((s)=>s.mn==="jsr"
    &&(s.site==="ph$0ae00"||s.site==="ph$0ae1d"));
  const ok2=cs2.length===5&&cs2.filter((s)=>s.insideSpan).length===1
    &&cs2.some((s)=>s.site==="ph$0ae35"&&s.mn==="jsr")
    &&cs2.filter((s)=>!s.insideSpan).every((s)=>["ph$0afe7","ph$0b040","ph$0b129","ph$0b144"].includes(s.site))
    &&["ph$0afe7","ph$0b040","ph$0b129"].every((z)=>cs2.some((s)=>s.site===z&&s.mn==="jsr"))
    &&cs2.some((s)=>s.site==="ph$0b144"&&s.mn==="jmp");
  gate("G0 结构自检：三节点表逐条铺满各自声明的址段，分支 taken/next ＝ ROM 字节、"
    +"转移目标必须是节点起点",true,
    "rowinterp "+G0.rowinterp.instrs+" 条/"+G0.rowinterp.branches+" 分支，attrjmpi "
      +G0.attrjmpi.instrs+"/"+G0.attrjmpi.branches+"，postdispatch "+G0.postdispatch.instrs
      +"/"+G0.postdispatch.branches);
  gate("G0b 静态归属：$AE21 恰 2 站（都在装载臂体内 jsr）；$AE66 恰 5 站（span 内 1＋外部 4，"
    +"含 $B144 续派发尾）；$AE38 **0 站** ⇒ postdispatch 只能由栈返回进入",
    ok1&&ok2&&cs3.length===0,
    "$AE21 ← "+cs1.map((s)=>s.site).join(" ")+" ｜ $AE66 ← "+cs2.map((s)=>s.site).join(" ")
      +" ｜ $AE38 ← "+(cs3.length?cs3.map((s)=>s.site).join(" "):"无字面站"));
  reg("属性向量表 $AE79–$AE9C 在 span 内，按先例 TBL-9383 不另立台账；宽度自检＝36 B＝"
    +ROM18.length+" 项 ⇒ idiom 头注『18 项』成立（本批初稿误读成 20 项，被宽度自检翻出）"); }
/* G1 覆盖 */
{ const wantInstrs=(ru)=>{ const m=new Map();
    for(const [lo,hi] of RANGES[ru]){ let pc=lo;
      while(pc<hi){ const t=INS.get(pc); if(!t) throw new Error("址段越出反汇编表 $"+hex(pc,5));
        m.set(pc,t); pc+=t.len; } } return m; };
  const cov=(ru)=>{ const w=wantInstrs(ru); let miss=[],extra=[];
    for(const pc of w.keys()) if(!MCOV[ru].has(pc)) miss.push(hex(pc,5));
    for(const pc of MCOV[ru]) if(!w.has(pc)) extra.push(hex(pc,5));
    return {n:w.size,miss:miss.sort(),extra:extra.sort()}; };
  const c1=cov("rowinterp"),c2=cov("attrjmpi"),c3=cov("postdispatch");
  const edgeMiss=[];
  for(const ru of Object.keys(RUT)) for(const d of RUT[ru].nodes) if(d.kind===NBR)
    for(const t of [d.taken,d.next])
      if(![...TRANS[ru]].some((e)=>e.endsWith(">"+t))) edgeMiss.push(ru+":"+hex(d.a,5)+"→"+hex(t,5));
  const clsOK=(ru,keys)=>keys.every((k)=>(CLSCOV[ru][k]||0)>0);
  gate("G1a 每条声明的指令都被机器真执行过（三站各自址段，机器观测 PC 集＝声明指令集）",
    c1.miss.length+c1.extra.length+c2.miss.length+c2.extra.length
      +c3.miss.length+c3.extra.length===0,
    "rowinterp "+MCOV.rowinterp.size+"/"+c1.n+"，attrjmpi "+MCOV.attrjmpi.size+"/"+c2.n
      +"，postdispatch "+MCOV.postdispatch.size+"/"+c3.n
      +"；缺 "+[...c1.miss,...c2.miss,...c3.miss].slice(0,6).join(" ")
      +" 多 "+[...c1.extra,...c2.extra,...c3.extra].slice(0,6).join(" "));
  gate("G1b 每条分支的两条出边各有机器证人",edgeMiss.length===0,
    "出边证人缺 "+edgeMiss.length+(edgeMiss.length?"："+edgeMiss.slice(0,8).join(" "):""));
  gate("G1c 出口类别都有证人：rowinterp／attrjmpi＝dispatch，postdispatch＝rts-post",
    clsOK("rowinterp",["dispatch"])&&clsOK("attrjmpi",["dispatch"])
      &&clsOK("postdispatch",["rtsPost"]),
    Object.keys(CLSCOV).map((ru)=>ru+" "+JSON.stringify(CLSCOV[ru])).join(" ｜ ")); }
/* G2 逐点机器 ⟺ 模型 */
{ const bad=LAYERS.map((l)=>[l.id,l.n,l.bad]).filter((x)=>x[2]>0);
  gate("G2 逐点机器 ⟺ 模型（类别／步数／目的单元／派发目的址／rts 弹址／写面 六项全等）",
    bad.length===0,"共 "+gridExec+" 点；失配层 "+(bad.length?JSON.stringify(bad.slice(0,6)):"0")
      +(fails.length?" 首条失配＝"+JSON.stringify(fails[0]):"")); }
/* G3 派发律（独立复述：只用层行字段＋ROM 表字节，不走 resolveHead/resolveRow） */
{ let bad=[],pts=0,skipped=0,internal=0,wild=0; const why=[];
  for(const L of LAYERS){ if(L.ru==="postdispatch") continue;
    for(let i=0;i<L.n;i++){ const p=L.pts[i], c=L.codes[i];
      if(clsOf(c)!==CLS.dispatch) continue;
      const styled=(p.crow0!==null&&p.crow0!==undefined)||p.rowPatOn;
      if(!styled){ skipped++; continue; }
      let lo,hi;
      if(L.ru==="attrjmpi"){
        if(p.zp29===null||p.zp29===undefined||p.zp2a===null||p.zp2a===undefined)
          { if(p.lo===null||p.lo===undefined){ skipped++; continue; }
            lo=p.lo[0x29]; hi=p.lo[0x2a]; }
        else { lo=p.zp29; hi=p.zp2a; } }
      else if(p.ptLo!==null&&p.ptLo!==undefined&&p.ptHi!==null&&p.ptHi!==undefined)
        { lo=p.ptLo; hi=p.ptHi; }
      else { const q=split16(rowPtr(p.v0e&0x7f)); lo=q[0]; hi=q[1]; }
      const ptr=((hi&0xff)<<8)|(lo&0xff);
      let rb;
      if(p.crow0!==null&&p.crow0!==undefined) rb=p.crow0&0xff;
      else if(p.rowPatOn){ if(ptr<0x0400||ptr>0x04ff){ skipped++; continue; } rb=rowPat(ptr-0x0400); }
      else { skipped++; continue; }
      pts++;
      const idx=rb&0x7f;
      if(((2*idx)&0xff)!==2*idx){ bad.push(L.id+"#"+i+" ASL 跨页"); continue; }
      let tl,th;
      if(p.atLo!==null&&p.atLo!==undefined&&p.atHi!==null&&p.atHi!==undefined){ tl=p.atLo; th=p.atHi; }
      else if(p.atLo!==null&&p.atLo!==undefined){ tl=p.atLo; th=split16(attrPat(idx))[1]; }
      else if(p.atHi!==null&&p.atHi!==undefined){ tl=split16(attrPat(idx))[0]; th=p.atHi; }
      else if(p.attrPatOn){ const q=split16(attrPat(idx)); tl=q[0]; th=q[1]; }
      else { tl=romTbl(idx)&0xff; th=(romTbl(idx)>>8)&0xff; }
      const want=((th&0xff)<<8)|(tl&0xff);
      if(dispOf(c)!==want) bad.push(L.id+"#"+i+" rb="+hex(rb)+" 期望$"+hex4(want)
        +" 实得$"+hex4(dispOf(c)));
      if(dispOf(c)>=0xae21&&dispOf(c)<0xae9d) internal++;
      if(idx>=18) wild++; } }
  gate("G3 派发律：目的址＝$AE79 表[2·(($29),0&$7F)] 两字节；行指针＝$BA32+2·($0E&$7F)（独立入口"
    +"＝$29:$2A 原值）；两次 ASL 都折进 8 位 ⇒ 表内偏移 2·索引≤$FE 永不跨页、行首字节 bit7 无效",
    bad.length===0,"判定 "+pts+" 点（跳过不可预测 "+skipped+"），反例 "+bad.length
      +(bad.length?"："+bad.slice(0,5).join(" "):""));
  reg("目的址落回 span 内的点＝"+internal+"（表字节被种成 span 内址或真表本来如此）：按通道口径仍算离开");
  reg("行首字节可达索引 0..127 ⇒ 索引 18..127 读进表尾之后的 handler 代码字节（野派发带）"
    +"，本批判定 "+wild+" 点：只钉地址律，可达性属取证带"); }
/* ── G4～G10：真表、字节律、成对全等、写面、无关性、栈证人、round-trip ────────
 * 与 G3 同一立场：这些闸门是**独立复述**（只用层行字段与 ROM 字节复算），
 * 不复用 G2 的模型执行结果；判据失效比反例更危险，凡是预测不了的点一律计入
 * skipped 并打印，不允许静默跳过。 */
/* G4 真表 18 项：A-REAL／B-REAL 逐条派发目的址＝ROM 表字节原值 */
{ const seen=new Set(); const bad=[];
  for(const id of ["A-REAL","B-REAL"]){ const L=LY.get(id);
    for(let i=0;i<L.n;i++){ const idx=i;
      const want=ROM18[idx], got=dispOf(L.codes[i]);
      if(got!==want) bad.push(id+"#t"+idx+" 期望$"+hex4(want)+" 实得$"+hex4(got));
      if((L.pts[i].crow0&0x7f)!==idx) bad.push(id+"#t"+idx+" crow0≠idx");
      seen.add(want); } }
  gate("G4 真表：ROM 属性向量表 $AE79 的 18 项在两入口各逐条派发一次，"
    +"目的址＝表两字节原值（两入口 36 点全对）",bad.length===0&&LY.get("A-REAL").n===18
    &&LY.get("B-REAL").n===18,"反例 "+bad.length+(bad.length?"："+bad.slice(0,4).join(" "):""));
  reg("18 项目 互不相同＝"+(seen.size===18?"是（"+seen.size+" 个）":"否（"+seen.size+" 个）")
    +"；表项 0＝$"+hex4(ROM18[0])+"＝$AE9D（p2 自检：该址起首字节＝$60 RTS 的形状）；"
    +"索引 18..127 读的是表尾之后的 handler 代码字节 ⇒ 只钉地址律，可达性属取证带"); }
/* G5 postdispatch 字节律（独立复述：只看层行字段复算四个目的单元的末值） */
function pEntry(ctx,a){
  a&=0xffff;
  if(ctx.rs){ for(let i=ctx.rs.length-1;i>=0;i--)
    if((ctx.rs[i][0]&0xffff)===a) return ctx.rs[i][1]&0xff; }
  const h=resolveHead(ctx);
  const cslot=(k)=>{ switch(k){
    case "c43": return h.a43; case "c4a": return h.a4a;
    case "crow0": return h.ptr===null?null:h.ptr+0; case "row1": return h.ptr===null?null:h.ptr+1;
    case "row4": return h.ptr===null?null:h.ptr+4; case "row5": return h.ptr===null?null:h.ptr+5;
    case "cE7": return h.aE7; case "cC1": return (0x03c1+ctx.y12)&0xffff;
    case "zp29": return 0x29; case "zp2a": return 0x2a; } return null; };
  for(const k of [...CSLOTS].reverse()){ if(ctx[k]===null||ctx[k]===undefined) continue;
    if(cslot(k)===a) return ctx[k]&0xff; }
  /* 与 applyCtx ② 同口径：$0F/$10 只有在**没有记录窗**时才是 xor 派生样式，
   * 带记录窗时落到下面的窗查找（记录窗优先），否则本函数会与 applyCtx 分叉。 */
  const scal={0x04:ctx.v04,0x05:ctx.v05,0x0e:ctx.v0e,0x11:ctx.x11,0x12:ctx.y12};
  if(scal[a]!==undefined&&scal[a]!==null) return scal[a]&0xff;
  if((a===0x0f||a===0x10)&&!ctx.lo) return (a===0x0f?F0F(ctx.v0e):F10(ctx.y12))&0xff;
  for(const [k,lo,n] of WINDOWS){ if(a>=lo&&a<lo+n){ const i=a-lo, rec=ctx[k];
    if(rec) return (i<rec.length&&rec[i]!==null&&rec[i]!==undefined)?rec[i]&0xff:0;
    if(patFor(ctx,k)) return k==="row"?rowPat(i):(a&0xff);
    if(ctx.fill!==null&&ctx.fill!==undefined) return ctx.fill&0xff;
    return null; } }
  return null; }
{ let bad=[],pts=0,skipped=0,inc=0,noInc=0,bit7=0,raw1=0,raw2=0,x11a=0,x12a=0;
  for(const L of LAYERS){ if(L.ru!=="postdispatch") continue;
    for(let i=0;i<L.n;i++){ const p=L.pts[i];
      /* 有效 X/Y＝种植覆写之后的 $11/$12 末值（c43/c4a 折回标量槽时 ctx 值会被顶掉；
       * 本工具自己的种植次序也进判据，见 pEntry 与 applyCtx 的逐条对齐） */
      const x=pEntry(p,0x11), y=pEntry(p,0x12);
      if(x===null||y===null){ skipped++; continue; }
      const a43=(0x43+x)&0xff,a4a=(0x4a+x)&0xff,aC8=(0x3c8+x)&0xffff,aE7=(0x3e7+x)&0xffff;
      const e43=pEntry(p,a43),e4a=pEntry(p,a4a),eC8=pEntry(p,aC8),eE7=pEntry(p,aE7);
      if(e43===null||e4a===null||eC8===null||eE7===null){ skipped++; continue; }
      let w43=e43,w4a=e4a,wC8=eC8,wE7=eE7,rv=null;
      if((e43&0x80)===0){
        wE7=(eE7+1)&0xff; w4a=(e4a&0xfe)|0x40; wC8=0x60;
        const y2=(a4a===0x12)?(((y&0xfe)|0x40)&0xff):y;
        const aC1=(0x03c1+y2)&0xffff;
        if(aC8===aC1){ rv=0x60; raw1++; }
        else if(aE7===aC1){ rv=(eE7+1)&0xff; raw2++; }
        else rv=pEntry(p,aC1);
        if(rv===null){ skipped++; continue; }
        if(e43>=0x14&&e43<0x17&&(rv&0x02)){ w43=(e43+1)&0xff; inc++; } else noInc++;
      } else bit7++;
      if(a4a===0x11)x11a++; if(a4a===0x12)x12a++;
      const c=L.codes[i];
      const got=[0,1,2,3].map((j)=>parseInt(c.slice(7+2*j,9+2*j),16));
      if(got[0]!==w43||got[1]!==w4a||got[2]!==wC8||got[3]!==wE7)
        bad.push(L.id+"#"+i+" x="+hex(x)+" 期望"+hex(w43)+" "+hex(w4a)+" "+hex(wC8)+" "+hex(wE7)
          +" 实得"+got.map((g)=>hex(g)).join(" "));
      pts++; } }
  gate("G5 postdispatch 字节律：入口 $43,x 置位 ⇒ 四单元零改动；否则 $03E7,x+1、"
    +"$4A,x=($4A,x&$FE)|$40、$03C8,x=#$60，且仅 #$14≤$43,x<$17 且**读回**的 $03C1[$12] bit1 才 INC $43,x"
    +"（读回按写后读别名取 #$60 或 INC 后的 $03E7,x）",bad.length===0,
    "判定 "+pts+" 点（跳过 "+skipped+"）：bit7 早退 "+bit7+"／INC "+inc+"／不 INC "+noInc
    +"／RAW1 别名 "+raw1+"／RAW2 别名 "+raw2+"｜反例 "+bad.length
    +(bad.length?"："+bad.slice(0,4).join(" "):""));
  reg("标量回绕别名证人：$4A,x 折回 $11（改写 X 标量但 X 寄存器不变）"+x11a+" 点、"
    +"折回 $12（$AE5A 的 LDY 会重载改写后的值）"+x12a+" 点——C-X11 的 x=$C7 就是"
    +"机器与初稿模型唯一的分叉点，模型已按 6502 寄存器锁存语义修正"); }
/* G6 行首字节 bit7 成对全等：A-ROWLO(v) ⟺ A-ROWHI(128+v) 共 128 对 */
{ const A=LY.get("A-ROWLO"), B=LY.get("A-ROWHI"); let bad=[];
  for(let v=0;v<128;v++) if(A.codes[v]!==B.codes[v])
    bad.push("v="+hex(v)+"："+A.codes[v]+" ≠ "+B.codes[v]);
  gate("G6 行首字节 bit7 无效：同 (v | v+$80) 的 128 对现场，六项观测码逐对全等",
    A.n===128&&B.n===128&&bad.length===0,"反例 "+bad.length
    +(bad.length?"："+bad.slice(0,3).join(" "):"")); }
/* G7 写面闭合：任何一点的写面 ⊆ 该站允许址 ∪ 栈窗 */
{ let bad=[],pts=0,unk=0;
  const allowOf=(ru,p)=>{
    if(ru==="rowinterp") return [0x29,0x2a,0x2b,0x2c];   /* 头A＋头B（jsr $AE66 也在 span 内） */
    if(ru==="attrjmpi") return [0x2b,0x2c];
    const x=pEntry(p,0x11); if(x===null) return null;
    return [(0x43+x)&0xff,(0x4a+x)&0xff,(0x03c8+x)&0xffff,(0x03e7+x)&0xffff]; };
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ pts++;
    const allow=allowOf(L.ru,L.pts[i]);
    if(allow===null){ unk++; continue; }
    for(const a of L.faces[i])
      if(!((a>=STACK[0]&&a<STACK[1])||allow.includes(a)))
        bad.push(L.id+"#"+i+" 写面 $"+hex4(a)+" ∉ 允许集");
    if(bad.length>6) break; }
  gate("G7 写面闭合：全部 "+pts+" 点的写面 ⊆ 允许写面 ∪ 栈窗 $0100–$01FF"
    +"（rowinterp=$29:$2A:$2B:$2C／attrjmpi=$2B:$2C／postdispatch=以有效 $11 末值算址的四个变址单元"
    +"——种植覆写标量时允许集随有效 X 平移，见 C-X11 x=$CE）",
    bad.length===0,"反例 "+bad.length+"／写面不可预测 "+unk
    +(bad.length?"："+bad.slice(0,4).join(" "):"")); }
/* G8 无关性：I-A／I-B 同垃圾种子下 16 个入口 status 同码（判据自带判别力自检） */
{ let bad=[],groups=0,distinctBad=[];
  for(const id of ["I-A","I-B"]){ const L=LY.get(id); const g=new Map();
    for(let i=0;i<L.n;i++){ const t=String(L.pts[i].tag||""); const j=t.slice(t.indexOf("j")+1);
      if(!g.has(j)) g.set(j,new Set()); g.get(j).add(L.codes[i]); }
    for(const [j,set] of g){ groups++; if(set.size!==1)
      bad.push(id+" 种子"+j+" 出现 "+set.size+" 个不同码");
      const all=L.pts.filter((q,i2)=>String(q.tag||"").endsWith("j"+j)).length;
      if(all!==16) distinctBad.push(id+" 种子"+j+" 只有 "+all+" 点"); } }
  gate("G8 无关性：同垃圾种子下 16 个入口 status ⇒ 同一观测码（每组确实含 16 个点，"
    +"判据不空转）",bad.length===0&&distinctBad.length===0,
    "组数 "+groups+"（每组 16 点）；反例 "+bad.length
    +(bad.length?"："+bad.slice(0,3).join(" "):"")); }
/* G9 栈证人：A-STACK 的 jsr 压栈 ⇒ 栈顶两字节＝#$AE37，栈顶＋1＝$AE38＝postdispatch 入口 */
{ const L=LY.get("A-STACK"); const bad=[];
  for(let i=0;i<L.n;i++){ const e=L.stk[i];
    if(!(e.stk[0]===0x37&&e.stk[1]===0xae)) bad.push("#"+i+" 栈顶="+JSON.stringify(e.stk));
    if(e.postTop!==0xae38) bad.push("#"+i+" 栈顶+1=$"+hex4(e.postTop));
    const idx=rowPat(rowPtr(L.pts[i].v0e&0x7f)-0x400)&0x7f;
    if(dispOf(L.codes[i])!==ROM18[idx])
      bad.push("#"+i+" 目的址=$"+hex4(dispOf(L.codes[i]))+"≠真表项"+idx+"=$"+hex4(ROM18[idx]));
    if(!(e.stkEntry[0]===0x00&&e.stkEntry[1]===0xb4)) bad.push("#"+i+" 预置返回址≠$B400"); }
  gate("G9 栈证人：jsr $AE35 压回 #$AE37 ⇒ 执行完 span 后栈顶两字节＝[37 AE]、栈顶＋1＝$AE38"
    +"（＝postdispatch 入口；预置返回址 $B400 已被 jsr 顶掉）；两点的派发目的址＝真表项 0＝$AE9D",
    L.n===2&&bad.length===0,"反例 "+bad.length+(bad.length?"："+bad.join(" "):""));
  reg("$AE65 的 RTS 弹的是『入口栈顶＋1』：网格预置＝$B401，实战＝jsr $AE35 压的 #$AE37 ⇒ $AE38；"
    +"『写后 PC』与『指令起始 PC』两种址在本通道同时出现（参见 $9F41/$9F49 先例）"); }
/* G10 层行 round-trip：fix＋swept＋inp 解码后逐字段重编码＝原 inp（golden 可脱离生成脚本重放） */
{ const bad=[]; let rows=0;
  for(const L of LAYERS){ const off=[]; let acc=0;
    for(const f of L.enc.swept){ off.push(acc); acc+=f.w; }
    for(let i=0;i<L.n;i++){ rows++; const line=L.enc.inp.slice(i*acc,(i+1)*acc);
      if(line.length!==acc) bad.push(L.id+"#"+i+" 行长"+line.length+"≠"+acc);
      let re="";
      for(let j=0;j<L.enc.swept.length;j++){ const f=L.enc.swept[j];
        const t=line.slice(off[j],off[j]+f.w);
        const v=decVal(f.f,t); re+=encOf(f.f,v); }
      if(re!==line) bad.push(L.id+"#"+i+" 重编码不符："+line+" → "+re);
      for(const k of CTX_KEYS){ const raw=(L.enc.fix[k]!==undefined)?L.enc.fix[k]
        :(function(){ const j=L.enc.swept.findIndex((f)=>f.f===k);
          return j<0?null:line.slice(off[j],off[j]+L.enc.swept[j].w); })();
        if(raw===null) continue;
        const v=decVal(k,raw), q=L.pts[i];
        const orig=encOf(k,q[k]===undefined?CTX({})[k]:q[k]);
        const rt=encOf(k,v);
        if(ARR_KEYS.has(k)?rt!==orig.replace(/-+$/,"")&&rt!==orig:rt!==orig)
          bad.push(L.id+"#"+i+" 字段 "+k+" 往返不符："+orig+" → "+rt); } } }
  gate("G10 层行 round-trip：head.layers 的 fix／swept／inp 逐行解码再编码 ＝ 原行，"
    +"且每个 CTX 字段单独往返全等",bad.length===0,"共 "+rows+" 行；反例 "+bad.length
    +(bad.length?"："+bad.slice(0,4).join(" "):"")); }
/* ── 实战带（--live）：tools/rowinterp.js 的 [E1]/[T]/[E2]/[DJ]/[E3]/[X3]/[INT] ──
 * 三条通道各自独立判定，全部走 one()（与网格同一参照机＋同一模型＋同一寄存器锁存语义）：
 *  · rowinterp：[E1] 入口现场（三窗原样）⇒ 重跑 ⟺ [T] 的派发目的址与 $0E..$12/$29:$2A；
 *  · attrjmpi：只取 external 的 [E2]（internal 的现场已被上一条覆盖）⇒ ⟺ [DJ] 的 cpu.pc 与四格；
 *  · postdispatch：[E3] 入口现场 ⇒ ⟺ [X3] 的四个目的单元末值与 RTS 弹回址（postPc）。
 * 排除并登记：入口→出口窗口内有 [INT]；现场行指针/读落三窗之外（模型读到窗外必抛 ⇒ 计不计）。
 * attrjmpi 的四个外部站（ph$0afe7/0b040/0b129/0b144）在编译模式下由 cpu.compiled 挂钩真实计数：
 * 计数为 0 是「本带真无样本」还是「该站不可达」属取证问题，本工具只登记不判。 */
let LIVESTAT={on:false};
let GRID_GATES=null;
const sh=(arr)=>crypto.createHash("sha256").update(Buffer.from(arr)).digest("hex").slice(0,16);
function live(){
  if(!LIVE.length) return;
  LIVE_RUN=true;
  const recs=[],tapes=[];
  for(const f of LIVE){
    const name=f.split("/").pop().replace(/^ri_/,"").replace(/\.jsonl$/,"");
    const rows=fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map((l)=>JSON.parse(l));
    const byT=(...ts)=>rows.filter((r)=>ts.includes(r.t)).sort((a,b)=>a.s-b.s);
    const e1=byT("E1"),tt=byT("T"),e2=byT("E2"),dj=byT("DJ"),e3=byT("E3"),x3=byT("X3"),
      intr=byT("INT").map((r)=>r.s).sort((a,b)=>a-b);
    const after=(arr,s)=>{ let lo=0,hi=arr.length-1,res=null;
      while(lo<=hi){ const mid=(lo+hi)>>1; if(arr[mid].s>s){ res=arr[mid]; hi=mid-1; } else lo=mid+1; }
      return res; };
    const intIn=(a,b)=>{ let lo=0,hi=intr.length-1;
      while(lo<=hi){ const mid=(lo+hi)>>1,v=intr[mid];
        if(v<=a) lo=mid+1; else if(v>=b) hi=mid-1; else return true; } return false; };
    const T={name,e1:e1.length,t:tt.length,e2:e2.length,e2ext:0,dj:dj.length,e3:e3.length,
      x3:x3.length,int:intr.length,
      r1:0,r1BadDisp:0,r1BadCells:0,r1BadModel:0,r1BadWin:0,r1Int:0,r1Out:0,r1Open:0,
      r1Uniq:0,r1Conflict:0,
      r2:0,r2BadDisp:0,r2BadCells:0,r2BadModel:0,r2BadWin:0,r2Int:0,r2Out:0,r2Open:0,
      r2Uniq:0,r2Conflict:0,
      r3:0,r3BadCells:0,r3BadPc:0,r3BadModel:0,r3BadWin:0,r3Int:0,r3Out:0,r3Open:0,
      r3Uniq:0,r3Conflict:0};
    const ctxWin=(a,ru,rs)=>CTX({v0e:a.v0e,x11:a.x11,y12:a.y12,v04:a.v04,v05:a.v05,sp:a.sp,
      lo:Uint8Array.from(a.lo),hi:Uint8Array.from(a.hi),row:Uint8Array.from(a.row),
      ptReal:true,junk:null,fill:null,idPat:false,rowPatOn:false,attrPatOn:false,ru,rs:rs||null});
    /* 采集器快照自洽证人：CTX 的五个标量字段必须等于同一 instant 捕获的 lo 窗字节。
     * 它不是被验证的规则本身（那是采集器契约），但一旦分叉，下面三条判据的入口现场
     * 就同时带着两份互相矛盾的入口字节 ⇒ 先在这里失败，不要让矛盾流进对拍。 */
    const winBad=(a)=>{ if(!a.lo) return false;
      return [[0x04,"v04"],[0x05,"v05"],[0x0e,"v0e"],[0x11,"x11"],[0x12,"y12"]]
        .some(([k,f])=>(a.lo[k]&0xff)!==(a[f]&0xff)); };
    const uniq={rowinterp:new Map(),attrjmpi:new Map(),postdispatch:new Map()};
    const bump=(mp,a,ru,extra)=>{ const key=[hex(a.v0e),hex(a.x11),hex(a.y12),hex(a.v04),
        hex(a.v05),hex(a.sp),sh(a.lo),sh(a.hi),sh(a.row)].join("/")+
        (a.stk?"/"+a.stk.map((v)=>hex(v)).join(""):"");
      const got=mp.get(key);
      if(got){ got.n++; if(got.sig!==extra.sig) got.conflict=(got.conflict||0)+1; }
      else mp.set(key,Object.assign({key,n:1,ru,tape:name,sig:extra.sig,
        v0e:a.v0e,x11:a.x11,y12:a.y12,v04:a.v04,v05:a.v05,sp:a.sp,
        lo:Buffer.from(a.lo).toString("hex"),hi:Buffer.from(a.hi).toString("hex"),
        row:Buffer.from(a.row).toString("hex")},extra)); };
    /* rowinterp：[E1] ⇒ [T] */
    for(const a of e1){ const b=after(tt,a.s);
      if(!b){ T.r1Open++; continue; }
      if(intIn(a.s,b.s)){ T.r1Int++; continue; }
      if(winBad(a)) T.r1BadWin++;
      let r; try{ r=one("rowinterp",ctxWin(a,"rowinterp"),{}); }
      catch(e){ T.r1Out++; continue; }
      T.r1++;
      if(r.m.disp!==b.disp) T.r1BadDisp++;
      const obs=[b.o0e,b.o0f,b.o10,b.o11,b.o12,b.o29,b.o2a];
      if(r.m.cells.some((v,i)=>v!==obs[i])) T.r1BadCells++;
      if(r.bad.length) T.r1BadModel++;
      bump(uniq.rowinterp,a,"rowinterp",{sig:"d"+hex4(r.m.disp)+"/"+obs.map((v)=>hex(v)).join(""),
        disp:hex4(b.disp),mDisp:hex4(r.m.disp),obs:obs.map((v)=>hex(v)).join(""),
        cells:r.m.cells.map((v)=>hex(v)).join(""),steps:r.m.steps}); }
    /* attrjmpi 独立入口：external [E2] ⇒ [DJ] */
    const ext=e2.filter((a)=>!a.internal); T.e2ext=ext.length;
    for(const a of ext){ const b=after(dj,a.s);
      if(!b){ T.r2Open++; continue; }
      if(intIn(a.s,b.s)){ T.r2Int++; continue; }
      if(winBad(a)) T.r2BadWin++;
      let r; try{ r=one("attrjmpi",ctxWin(a,"attrjmpi"),{}); }
      catch(e){ T.r2Out++; continue; }
      T.r2++;
      if(r.m.disp!==b.disp) T.r2BadDisp++;
      const obs=[b.o29,b.o2a,b.o2b,b.o2c];
      if(r.m.cells.some((v,i)=>v!==obs[i])) T.r2BadCells++;
      if(r.bad.length) T.r2BadModel++;
      bump(uniq.attrjmpi,a,"attrjmpi",{sig:"d"+hex4(r.m.disp)+"/"+obs.map((v)=>hex(v)).join(""),
        disp:hex4(b.disp),mDisp:hex4(r.m.disp),obs:obs.map((v)=>hex(v)).join(""),
        cells:r.m.cells.map((v)=>hex(v)).join(""),steps:r.m.steps}); }
    /* postdispatch：[E3] ⇒ [X3]（栈返回址用 rs 种回，postTarget＝弹址＋1 ⟺ 观测 postPc） */
    for(const a of e3){ const b=after(x3,a.s);
      if(!b){ T.r3Open++; continue; }
      if(intIn(a.s,b.s)){ T.r3Int++; continue; }
      if(winBad(a)) T.r3BadWin++;
      const sp=a.sp&0xff;
      const rs=[[0x0100+((sp+1)&0xff),a.stk[0]],[0x0100+((sp+2)&0xff),a.stk[1]]];
      let r; try{ r=one("postdispatch",ctxWin(a,"postdispatch",rs),{}); }
      catch(e){ T.r3Out++; continue; }
      T.r3++;
      const obs=[b.c43,b.c4a,b.cC8,b.cE7];
      if(r.m.cells.some((v,i)=>v!==obs[i])) T.r3BadCells++;
      if((r.m.postTarget&0xffff)!==b.postPc) T.r3BadPc++;
      if(r.bad.length) T.r3BadModel++;
      bump(uniq.postdispatch,a,"postdispatch",{sig:"p"+hex4(r.m.postTarget)+"/"+obs.map((v)=>hex(v)).join(""),
        postPc:hex4(b.postPc),mPost:hex4(r.m.postTarget),obs:obs.map((v)=>hex(v)).join(""),
        cells:r.m.cells.map((v)=>hex(v)).join(""),steps:r.m.steps,x:b.x,
        stk:a.stk}); }
    for(const ru of ["rowinterp","attrjmpi","postdispatch"]){ const m=uniq[ru];
      T[ru==="rowinterp"?"r1Uniq":ru==="attrjmpi"?"r2Uniq":"r3Uniq"]=m.size;
      T[ru==="rowinterp"?"r1Conflict":ru==="attrjmpi"?"r2Conflict":"r3Conflict"]
        =[...m.values()].reduce((s,v)=>s+(v.conflict||0),0);
      for(const v of m.values()) recs.push(v); }
    tapes.push(T);
  }
  const okR1=tapes.every((t)=>t.r1BadDisp===0&&t.r1BadCells===0&&t.r1BadModel===0
    &&t.r1BadWin===0&&t.r1Conflict===0);
  const okR2=tapes.every((t)=>t.r2BadDisp===0&&t.r2BadCells===0&&t.r2BadModel===0
    &&t.r2BadWin===0&&t.r2Conflict===0);
  const okR3=tapes.every((t)=>t.r3BadCells===0&&t.r3BadPc===0&&t.r3BadModel===0
    &&t.r3BadWin===0&&t.r3Conflict===0);
  const nm=tapes.map((t)=>t.name).join(" ");
  /* 首版把这一行的数字做成"列出的计数之和"，于是把 r1 与 r1Uniq 相加 ⇒ 31 次调用印成
   *   「判定 62」，读起来像调用数翻倍。数字改成判定调用数，其余计数照原样列在括号里。 */
  const fmt=(t,ks)=>t.name+" 判定 "+t[ks[0]]+" 次调用（"+ks.map((k)=>k+"="+t[k]).join(" ")+"）";
  gate("G11 实战带 rowinterp：["+nm+"] 的 [E1] 入口现场 ⇒ 参照机重跑＋模型复算 ⟺ [T] 的派发目的址"
    +"与 $0E..$12/$29:$2A 七格",okR1,
    tapes.map((t)=>fmt(t,["r1","r1BadDisp","r1BadCells","r1BadModel","r1BadWin","r1Uniq","r1Conflict"])).join(" ｜ ")
    +"｜不计：中断窗 "+tapes.reduce((a,t)=>a+t.r1Int,0)+"／窗外 "+tapes.reduce((a,t)=>a+t.r1Out,0)
    +"／未闭合 "+tapes.reduce((a,t)=>a+t.r1Open,0));
  gate("G12 实战带 attrjmpi（独立入口）：external [E2]（internal 的现场由上一条覆盖，不重复判）"
    +" ⇒ 复算 ⟺ [DJ] 的派发目的址与 $29:$2A:$2B:$2C；外部站带内触发次数原样登记",okR2,
    tapes.map((t)=>fmt(t,["r2","r2BadDisp","r2BadCells","r2BadModel","r2BadWin","r2Uniq","r2Conflict"])).join(" ｜ ")
    +"｜外部 [E2] 总数 "+tapes.reduce((a,t)=>a+t.e2ext,0)+"（0＝本带无外部样本，属取证问题不属本判据）");
  gate("G13 实战带 postdispatch：[E3] 入口现场（栈返回址以 rs 种回）⇒ 复算 ⟺ [X3] 的四个目的单元"
    +"末值与 RTS 弹回址 postPc（实战弹的是装载臂 jsr 的原始返回址 ⇒ postPc＝E3 栈顶＋1；"
    +"$AE38 是入口：handler 的 RTS 弹 jsr $AE35 压的 #$AE37 才到达这里）",okR3,
    tapes.map((t)=>fmt(t,["r3","r3BadCells","r3BadPc","r3BadModel","r3BadWin","r3Uniq","r3Conflict"])).join(" ｜ ")
    +"｜不计：中断窗 "+tapes.reduce((a,t)=>a+t.r3Int,0)+"／窗外 "+tapes.reduce((a,t)=>a+t.r3Out,0)
    +"／未闭合 "+tapes.reduce((a,t)=>a+t.r3Open,0));
  { const ratio=(ru)=>{ const rs=recs.filter((r)=>r.ru===ru);
      return rs.reduce((a,r)=>a+r.n,0)+"/"+rs.length; };
    reg("去重判据的判别力（判定调用数／去重现场数）—— rowinterp "+ratio("rowinterp")
      +" ｜ attrjmpi "+ratio("attrjmpi")+" ｜ postdispatch "+ratio("postdispatch")
      +"：三个比值都＝1 ⇒ 本批三带里**没有一个现场出现过第二次**，所以 r*Conflict=0 没有证人，"
      +"它只保证『同一现场若给出两种判定一定会被记下来』，不证明这条判据抓到过东西"); }
  LIVE_RUN=false;
  LIVESTAT={on:true,tapes,recs,ok:okR1&&okR2&&okR3};
}
/* ── 落盘 ───────────────────────────────────────────────────────────────────── */
const nodesRow=(d)=>({a:"$"+hex4(d.a),n:d.n,kind:d.kind,mn:d.mn||null,
  taken:d.taken===undefined?null:"$"+hex4(d.taken),next:d.next===undefined?null:"$"+hex4(d.next),
  why:d.why||null});
function routRow(ru){ const def=DEF[ru];
  return {name:def.name,entry:"$"+hex4(def.entry),
    span:["$"+hex4(def.lo),"$"+hex4(def.hi)],ranges:RANGES[ru].map(([a,b])=>["ph$"+hex(a,5),"ph$"+hex(b,5)]),
    cells:cellAddrs(ru,0x00).map((a)=>"$"+hex4(a).slice(2)),cellAddrsNote:def.cellNote,
    exit:Object.fromEntries(Object.entries(def.exitPc).map(([k,v])=>[k,"$"+hex4(v)])),
    codeWidth:CODE_W[ru]}; }
function writeTape(){
  put({t:"head",chan:"dd2-rowinterp-grid/v1",batch:"P5c11",contract:"dd2-rowinterp-grid/v1",
    rom:ROM_MD5,prgBlock:PRG_BLOCK,status0:h2(STATUS0),junkSeed:JUNK_SEED,ret:hex4(RET),
    stepsBudget:STEP_BUDGET,
    rout:{rowinterp:routRow("rowinterp"),attrjmpi:routRow("attrjmpi"),
      postdispatch:routRow("postdispatch")},
    windows:{lo:[hex4(0x0000),hex4(0x0200)],hi:[hex4(0x0300),hex4(0x0400)],
      row:[hex4(0x0400),hex4(0x0500)],
      note:"三窗互不重叠（自我纠错②：初稿 hi 与 row 重叠 ⇒ 模型 find() 只命中先注册者）"},
    stackExcluded:[hex4(STACK[0]),hex4(STACK[1])],
    romPatch:[{addr:hex4(PTAB),n:256,what:"行指针表 $BA32–（头部以绝对址读取）"},
      {addr:hex4(TBL),n:256,what:"属性向量表 $AE79–$AE9C＋表尾 handler 字节"}],
    romPatchRule:"两张表是 **ROM 不是 RAM**（自我纠错①：初稿往 RAM 窗 $05C0/$0600 种值，"
      +"CPU 以绝对址 $BA32/$AE79 读取，永远读不到 ⇒ 机器/模型必然分叉）。每个点先把两段各 "
      +"0x100 B 从 PRG 还原成原文，再按点写覆盖字节：机器写 bus.mem（MMC3 已把 PRG 拷进 mem），"
      +"模型走 eff.ov ⇒ 两边读同一份字节。",
    patterns:{rowPtr:"rowPtr(i)=$0400+8·(i&$1F)，i=$0E&$7F ⇒ 行指针恒落行窗",
      rowPat:"rowPat(j)=2·(j&$3F) ⇒ 行窗样式，属性表索引≤$7E",
      attrPat:"attrPat(j)=$AE79+2·(j&$7F) ⇒ 样式层的派发目的址＝表自身址＋偏移（可独立预测）",
      idPat:"零页窗恒等样式 mem[a]=a&$FF"},
    fillRule:"垃圾＝mulberry32(junk 种子)，**每点从种子重新起流**；记录窗 ＞ 样式 ＞ fill ＞ junk；"
      +"记录窗短于窗宽 ⇒ 余下填 0",
    writeOrder:["⓪ 两段 ROM 还原原文","① 三个 RAM 窗（记录/样式/fill/junk）","② 标量 $04 $05 $0E $11 $12（CTX 里有标量字段的五格）。$0F/$10 没有标量字段 ⇒ 走 "
      +"fillRule 的既定优先级：带 lo 记录窗（实战带）用记录字节，只有样式点才用 "
      +"$0F=$0E^$A5、$10=$12^$3C 的派生值（派生值只为避免恒等样式下的巧合相等，不能覆盖真实快照）","③ ROM 覆盖：行指针表第 $0E&$7F 项",
      "④ ROM 覆盖：属性表第 (行首字节&$7F) 项","⑤ 种植单元 c43 c4a crow0 row1 row4 row5 cE7 cC1 zp29 zp2a",
      "⑤b 栈内预置返回址 $B400（在 eff 快照之前 ⇒ 模型 rts 弹的就是这份）","⑥ 实战带 rs 最后覆盖"],
    plantCells:"c43→(0x43+$11)&$FF｜c4a→(0x4a+$11)&$FF｜crow0/row1/row4/row5→行指针+0/+1/+4/+5｜"
      +"cE7→0x3e7+$11｜cC1→(0x3c1+$12)&$FFFF｜zp29/zp2a→$29/$2A（址全部由 resolveHead 解析，预测不了就抛）",
    exitRule:"rowinterp／attrjmpi 出口＝首次 jmpi $AE76 执行完，派发目的址＝离开后 cpu.pc"
      +"（**不执行**目的 handler；目的址落回 span 内也算离开）；postdispatch 出口＝rts $AE65，"
      +"弹『入口栈顶＋1』（网格＝预置 $B400⇒$B401；实战＝jsr $AE35 压的 #$AE37⇒$AE38＝postdispatch 入口）。"
      +"『写后 PC』与『指令起始 PC』两种址要同时注明（$9F41/$9F49 先例）",
    codeRule:"码＝类别(1hex：0=dispatch 1=rts-post)＋步数(2hex)＋派发目的址(4hex，无派发=0000)"
      +"＋目的单元末值各 2hex；码宽 rowinterp=21（1+2+4+7×2）、attrjmpi=15（1+2+4+4×2）、postdispatch=15（自我纠错⑥：本行初稿写 13，与 rout.codeWidth 和落盘 codes 的实测宽度 15 不符）",
    aliasNote:"写后读别名两条：$12＝x+7 时 $03C1[$12] 就是刚被 sta #$60 写过的格（读到 bit1=0 ⇒ 不 INC）；"
      +"$12＝x+$26 时读的是 INC 后的 $03E7,x（判据取决于（入口值＋1）&2）。"
      +"标量回绕：$4A,x 在 x=#$C6/#$C7 折回 $12/$11——6502 的 X 寄存器由 ldx $11 锁存、此后写 $11 不影响它，"
      +"但 $AE5A 的 LDY $12 会重载改写后的 $12（模型按寄存器锁存建模，C-X11 的 x=$C7 是唯一分叉证人）",
    semanticNote:"本通道证「给定现场机器怎么派发/怎么写」，不证「哪些现场真能出现」；可达性属取证带。"
      +"jmpi 的目的 handler（记录行解释器本体）不在本通道；派发之后的 handler 行为各自另账。",
    notJudged:["目的 handler 体不执行（口径＝首次离开 jmpi）⇒ 18 项表各自的语义不判",
      "索引 18..127 的野派发带（行首字节 bit6 恒 0 时不可达，可达性未证）只钉地址律",
      "$0F/$10 xor 派生值是**本工具的现场构造**，不宣称与实战值域一致",
      "attrjmpi 外部四站（ph$0afe7/0b040/0b129/0b144）的调用方归属与可达性不在本通道",
      "postdispatch 之后 $43,x/$4A,x/$03C8,x/$03E7,x 五个发射格的领域含义未证 ⇒ 整条通道不命名 R-*"],
    realTable:{addr:hex4(TBL),bytes:36,entries:18,
      values:ROM18.map((v)=>hex4(v)),rts0:ROM18[0]===0xae9d?1:0,
      note:"表宽自检 36 B＝18 项（自我纠错③：初稿误读 20 项，被宽度自检翻出）；表项 0＝$AE9D 起首 $60 RTS"},
    nodes:{rowinterp:NODES_R1_HEAD.map(nodesRow),attrjmpi:NODES_R2.map(nodesRow),
      postdispatch:NODES_R3.map(nodesRow),
      note:"rowinterp 表含 jsr $AE66 之后的头B＋jmpi 两节点（与 attrjmpi 表共享同址节点）；"
        +"postdispatch 表＝NODES_R1 第 5 条起的同一批节点对象"},
    fixEncoding:"fix/swept/inp 三层编码：非数组字段定宽 hex，数组字段（lo/hi/row）每元素 2 hex、"
      +"null＝减号；整字段全减号＝该窗不种；junk 8 hex；G10 逐字段往返自检",
    replay:"层行＝fix ⊕ swept 定宽串接的 inp ⇒ 重建 ctx ⇒ 按 writeOrder 种内存 ⇒ 判定 ⇒ "
      +"与 codes 串逐字符相同；读者不需要生成脚本",
    layers:LAYERS.map((L)=>({id:L.id,ru:L.ru,n:L.n,path:L.path,sweep:L.sweep,fixNote:L.fixNote,
      note:L.note,tags:L.pts.some((p)=>p.tag!==null),cls:L.cls,bad:L.bad,
      fields:L.enc.swept,fix:L.enc.fix})),
    counts:{points:gridExec,layers:LAYERS.length,
      machine:Object.fromEntries(Object.keys(RUT).map((ru)=>[ru,MCOV[ru].size])),
      instrs:Object.fromEntries(Object.keys(G0).map((ru)=>[ru,G0[ru].instrs])),
      trans:Object.fromEntries(Object.keys(RUT).map((ru)=>[ru,TRANS[ru].size]))},
    gates:{scope:"grid",names:GRID_GATES.names,pass:GRID_GATES.pass,fail:GRID_GATES.fail,
      note:"本行只记网格闸门，与是否带 --live 无关；实战带闸门（G11–G13）记在 live golden"}});
  /* 一段 raw ＝ **整个 $8000–$FFFF 逻辑 ROM 视口**（自我纠错⑦：初稿只记两小段 $AE21–$AE9D
   * 与 $BA32–$BA42，而模型与参照机都读到过记录之外的字节：属性表索引 18..127 的野派发读
   * $AE79+$FE＝$AF78 之后，实战 ptReal 的行指针更落在 $BB2B／$BC49 这类地方 —— 于是脱离
   * ROM 镜像的读者（Rust／Python）根本复算不了这些点）。本通道跑在 block 5，逻辑址＝phys
   * 不换位，rdRom 对 $8000–$FFFF 一律读这一份视口 ⇒ 一个 8 KB 的 raw 让 golden 自足。
   * head.romPatch 的两段覆盖区、三站代码、真表 18 项都在这个视口内，读者可自查。 */
  put({t:"raw",lo:"ph$"+hex(0x8000,5),hi:"ph$"+hex(0x10000,5),
    note:"block5 的逻辑 ROM 视口 $8000–$FFFF（逻辑址＝phys）：三站代码 $AE21–$AE79、属性向量"
      +"表 $AE79–$AE9C（18 项，表项 0＝$AE9D 起首 $60 RTS）、行指针表 $BA32 起、以及行指针落"
      +"进 ROM 的字节与索引 18..127 的野派发字节。凡 $8000 以上的读都取这份视口 ⇒ 读者不必有"
      +" ROM 镜像",
    hex:Buffer.from(PRG.subarray(0x8000,0x10000)).toString("hex")});
  for(const L of LAYERS){
    const E=L.enc;
    const o={t:"layer",id:L.id,ru:L.ru,n:L.n,path:L.path,fix:E.fix,fields:E.swept,
      inp:E.inp,codes:L.codes.join("")};
    if(L.path) o.paths=L.paths.join(",");
    if(L.pts.some((p)=>p.tag!==null)) o.tags=L.pts.map((p)=>p.tag===null?"":p.tag).join(",");
    put(o); }
  const cov=[]; for(const ru of Object.keys(RUT)) for(const a of MCOV[ru])
    cov.push({ru,a:"ph$"+hex(a,5)});
  cov.sort((x,y)=>x.ru===y.ru?(x.a<y.a?-1:1):(x.ru<y.ru?-1:1));
  put({t:"cov",n:cov.length,rows:cov});
  fs.writeFileSync(OUT,LINES.join("\n")+"\n"); }
function writeLive(){
  if(!LIVESTAT.on) return;
  const LV=[];
  LV.push(JSON.stringify({t:"head",chan:"dd2-rowinterp-live/v1",batch:"P5c11",rom:ROM_MD5,
    src:"tools/rowinterp.js 的 [E1]/[T]/[E2]/[DJ]/[E3]/[X3]/[INT]",
    note:"三条通道独立判定：入口现场（三窗原样）⇒ 参照机重跑＋模型复算 ⟺ 出口观测；"
      +"postdispatch 的栈返回址以 rs 种回（⑤b 预置在 rs 之前，实战址覆盖预置值）",
    exclude:["入口→出口事件窗口内有 [INT]","行指针/读集落三窗之外（模型读到窗外必抛 ⇒ 计不计）",
      "attrjmpi 只判 external [E2]：internal 的现场已被 rowinterp 通道覆盖，不重复计"],
    dedupKey:"$0E/$11/$12/$04/$05/sp＋三窗哈希（postdispatch 另加栈顶两字节）",
    scalarWindowCrossCheck:"每条实战现场的五个标量字段（$04 $05 $0E $11 $12）必须等于同一 instant "
      +"捕获的 lo 窗字节，不等 ⇒ 计入 mismatch.scalWin 并让对应闸门失败（采集器快照自洽证人）",
    replayFields:"uniq 行带三窗原样 hex ⇒ 读者可脱离采集器复算（含 $4A,x↔$11/$12 回绕证人）；"
      +"postdispatch 行另带 stk＝入口栈顶两字节（装载臂 jsr 压的原始返回址，工具按 rs 种回，"
      +"rts 弹它＋1 ⇒ 读者不必猜）",
    calls:{rowinterp:LIVESTAT.tapes.reduce((a,t)=>a+t.r1,0),
      attrjmpi:LIVESTAT.tapes.reduce((a,t)=>a+t.r2,0),
      postdispatch:LIVESTAT.tapes.reduce((a,t)=>a+t.r3,0),
      attrjmpiExternal:LIVESTAT.tapes.reduce((a,t)=>a+t.e2ext,0)},
    uniq:LIVESTAT.recs.length,
    mismatch:{r1Disp:LIVESTAT.tapes.reduce((a,t)=>a+t.r1BadDisp,0),
      r1Cells:LIVESTAT.tapes.reduce((a,t)=>a+t.r1BadCells,0),
      r2Disp:LIVESTAT.tapes.reduce((a,t)=>a+t.r2BadDisp,0),
      r2Cells:LIVESTAT.tapes.reduce((a,t)=>a+t.r2BadCells,0),
      r3Cells:LIVESTAT.tapes.reduce((a,t)=>a+t.r3BadCells,0),
      r3Pc:LIVESTAT.tapes.reduce((a,t)=>a+t.r3BadPc,0),
      scalWin:LIVESTAT.tapes.reduce((a,t)=>a+t.r1BadWin+t.r2BadWin+t.r3BadWin,0),
      model:LIVESTAT.tapes.reduce((a,t)=>a+t.r1BadModel+t.r2BadModel+t.r3BadModel,0),
      conflict:LIVESTAT.tapes.reduce((a,t)=>a+t.r1Conflict+t.r2Conflict+t.r3Conflict,0)},
    notCounted:{r1Int:LIVESTAT.tapes.reduce((a,t)=>a+t.r1Int,0),
      r1Out:LIVESTAT.tapes.reduce((a,t)=>a+t.r1Out,0),
      r1Open:LIVESTAT.tapes.reduce((a,t)=>a+t.r1Open,0),
      r2Int:LIVESTAT.tapes.reduce((a,t)=>a+t.r2Int,0),
      r2Out:LIVESTAT.tapes.reduce((a,t)=>a+t.r2Out,0),
      r2Open:LIVESTAT.tapes.reduce((a,t)=>a+t.r2Open,0),
      r3Int:LIVESTAT.tapes.reduce((a,t)=>a+t.r3Int,0),
      r3Out:LIVESTAT.tapes.reduce((a,t)=>a+t.r3Out,0),
      r3Open:LIVESTAT.tapes.reduce((a,t)=>a+t.r3Open,0)},
    gates:{scope:"live",names:gateRes.slice(GRID_GATES.names.length).map((g)=>g.name),
      pass:gateRes.slice(GRID_GATES.names.length).filter((g)=>g.ok).length,
      fail:gateRes.slice(GRID_GATES.names.length).filter((g)=>!g.ok).length}}));
  for(const r of LIVESTAT.recs) LV.push(JSON.stringify(Object.assign({t:"u"},r)));
  for(const t of LIVESTAT.tapes) LV.push(JSON.stringify(Object.assign({t:"tape"},t)));
  fs.writeFileSync(OUTL,LV.join("\n")+"\n"); }
/* ── 收尾 ───────────────────────────────────────────────────────────────────── */
GRID_GATES={names:gateRes.map((g)=>g.name),pass:gateRes.filter((g)=>g.ok).length,
  fail:gateRes.filter((g)=>!g.ok).length};
live();
writeTape();
writeLive();
{ const gp=gateRes.filter((g)=>g.ok).length, gf=gateRes.length-gp;
  console.log("");
  console.log("GATE "+(gf===0?"PASS":"FAIL")+" "+gp+"/"+gateRes.length+"  网格 "+gridExec
    +" 点  实战 "+(LIVESTAT.on?["r1","r2","r3"].reduce((a,k)=>
      a+LIVESTAT.tapes.reduce((s,t)=>s+t[k],0),0)+" 次调用":"未挂 --live"));
  console.log("golden="+OUT+"  live="+(LIVESTAT.on?OUTL:"（无）"));
  if(gf>0) process.exitCode=1; }
