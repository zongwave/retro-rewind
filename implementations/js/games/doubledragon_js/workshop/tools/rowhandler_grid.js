"use strict";
/* P5c13 · dd2-rowhandler-grid/v1 生成器：属性向量表 handler 族（写入侧八员）的机器级分层差分。
 *
 * 批次性质：机器级差分批次（十条通道之第十一），**不是**取证批次。不命名 R-*，
 * Game::tick() 不接线，领域 crate 零改动。
 *
 * 这条通道填的是 P5c12 登记的第一条不判定——「派发落点之后的 handler 语义：机器停在
 * jmpi 之后」。P5c11 把 `$AE66` 的出口登记成不判定，P5c12 把它变成机器直证（1,695 跳的
 * 落点分布），本批再往下走一站：**落点处的 handler 自己**跑完之后把什么交给推进尾。
 * 于是记录流的三段首尾相接、没有缝：
 *   $AE66 jmpi 出口（P5c12）→ handler 体（本批）→ jmp $B139 带着 A＝adv（P5c12 的入口）
 *
 * ★ 结构事实（本批现扫 ROM 得出，不抄 idiom 文档）：**除表项 0 之外，17 个 handler 全部
 *   以 `jmp $B139` 离开**——它们不 rts、不 jmp 到别处。也就是说「一跳接一跳」不是调度器
 *   驱动的，而是每个 handler 自己跳回推进尾；记录流唯一的终止者是表项 0（`$AE9D` 单条
 *   `rts`），它把控制流交回 P5c11 的补丁尾 `$AE38`。
 * ★ 另一个结构事实：`jsr $AE66` 型嵌套派发（$afc2/$b019/$b10f）之所以能**返回**，正是因为
 *   嵌套那一跳多半落在表项 0 的空 handler 上，由它的 `rts` 弹回 jsr 的返回址。这条在本批
 *   只登记为结构观察（那三员含 jsr，属下一批的写入侧之外）。
 *
 * 本批取「**运动层写入侧八员**」k=0,5,6,12,13,14,15,16。判别式（可由 ROM 复算，见 G0）＝
 *   **不含任何 `jsr` 且它引用的绝对址只落在运动层四组数组 $0063/$0077/$0080/$030F**。
 * ★ 勘正：计划稿这里写的是「不含 jsr 的八个表项」，第一次跑就否证——**无 jsr 的有 12 项**，
 *   k1/k2 在 $041E,x 上做 adc/sbc，k3/k4 读 $4A,x 并在 $03E7,x/$0363,x 上跑 cmp 链，
 *   那是别的实体数组上的算术/比较族，语义与本批无关，整族留给下一批。
 * 选这一刀不是图省事：这八员正是**把值写进运动层那两个变量的记录流出口**——
 *   `$43,$11`／`$43,$12`（P5b9/P5b10 证的 handler 路由索引）与
 *   `$030F,$11`／`030F,$12`（P5b3 证的极坐标角度，`$9E38` 的 θ 输入）。
 * 其余十员按 jsr 目标分两批：嵌套派发族（jsr $AE66）与外呼族（jsr $BDFB／$C006）。
 *
 * 通道口径（**执行前**停在 jsr 之前；本批八员无 jsr，故口径实际不生效，写下备下一批复用）：
 *  · 出口两类：① 执行完 `jmp $B139`（xtgt＝$B139，**adv＝此刻的 A**＝交给推进尾的值）；
 *              ② 执行完 `rts`（表项 0；xtgt＝弹出返回址＋1）。
 *  · 停表条件＝PC 离开已证窗口 `$AE9D..$B139`。`$B139` 本身**不执行**（那是第十通道）。
 *  · k13 的 `jmp $B0B3` 落在 k12 的 span 内 ⇒ 跨表项续跑，仍在本窗口内 ⇒ 不是出口。
 *
 * 参照机＝与 P5c1–P5c12 同一台（Machine＋完整 ROM 图，**不** enableCompiled；P5c12 的
 * erase 教训：bus.mem 读 $8000+ 拿到的是被抹成 0xFF 的字节）。八员全在 8KB block 5 ⇒
 * 逻辑址＝phys（`pg=4,5,14,15` 时 flat＝逻辑址），这条前提钉成逐点断言。
 *
 * 用法: node tools/rowhandler_grid.js [--out tapes/dd2_rowhandler_grid_v1.jsonl]
 *        [--live /tmp/p5c13/rh_*.jsonl] [--live-out tapes/dd2_rowhandler_live_v1.jsonl] */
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
const STATUS0=0x24, SP0=0xfd, SEED0=0x5eed0b, STEP_BUDGET=40;
const RAM_LO=0x0000, RAM_N=0x800;
const FAM_LO=0xae9d, FAM_HI=0xb139;          /* handler 家族窗口；$B139 起是第十通道 */
const TBL=0xae79, TBL_N=18;                  /* 属性向量表（P5c11 已证 18 项／36 B） */
const OUT=arg("--out",path.join(W,"tapes/dd2_rowhandler_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_rowhandler_live_v1.jsonl"));
const LIVE=LIST("--live");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>n.toString(16).padStart(4,"0");
const hex5=(n)=>"ph$"+hex(n,5);
const IN_FAM=(pc)=>pc>=FAM_LO&&pc<FAM_HI;
const PG0=[4,5,14,15];
const pgOf=(pg,a)=>pg[(a-0x8000)>>13]*0x2000+(a&0x1FFF);

/* ── 指令表（与执行语义同源的 SPEC，只用来做静态节点表与自检）──────────────── */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
/* SPEC 行是**按操作码顺序**的空格分隔表：第 i 项＝操作码 i ⇒ 只能按序号登记。
 * （第一版按助记符建键，等于把「助记符→地址模式」当成一对一，`$2c` 与 `$6c` 都叫
 *  jmpi/jmp 一类的事会直接串味；改成按序号后未知操作码必然显式暴露。）*/
const MN=[],MD=[];
SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
const opcMn=(op)=>MN[op]||("???$"+hex(op)), opcMd=(op)=>MD[op]||"m", opcLen=(op)=>LEN[MD[op]]||1;
function decode(a){ const op=PRG[a],md=opcMd(op),len=opcLen(op);
  const o={a,op,mn:opcMn(op),md,len};
  if(md==="r")o.rel=(PRG[a+1]<<24)>>24;
  else if(md==="c"||md==="i")o.imm=PRG[a+1];
  else if(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")o.zp=PRG[a+1];
  /* 绝对寻址的操作数在**opcode 之后的两字节**：第一版写成 PRG[a]|PRG[a+1]<<8，把操作码
   * 本身当成了地址低字节 ⇒ 每条 jmp abs 都解成 $394c 之类，静态走查全线跑出窗口。
   * 这条在跑第一次时才炸出来，正是「读码核对不算验证」。*/
  else if(md==="a"||md==="A"||md==="B")o.addr=PRG[a+1]|(PRG[a+2]<<8);
  return o; }
/* ── 表项普查＋逐表项可达性走查 ────────────────────────────────────────────── */
const TBL_ENTRY=[]; for(let k=0;k<TBL_N;k++) TBL_ENTRY.push(PRG[TBL+2*k]|(PRG[TBL+2*k+1]<<8));
/* ★ 以**助记符**为键，不是以操作码为键。第一版写成 {0x10:"bpl",…}，于是 `o.mn in BRMN`
 * 对任何指令都是 false：静态走查把条件分支当落穿（分支腿根本没进节点表），
 * G1 的分支站计数同时变成 0——**一条判据空转的闸门全绿**，比反例更危险（P5c10 同族）。
 * 这是第二次跑才炸出来的：k3/k4 的 cmp 链整个没被走查到，绝对址少报了一组。*/
const BRMN={bpl:1,bmi:1,bvc:1,bvs:1,bcc:1,bcs:1,bne:1,beq:1};
function walk(entry){
  const seen=new Set(),order=[],jsrOut=new Set(),branchTo=new Set();let bad=0;
  const st=[entry];
  while(st.length){ let pc=st.pop();
    while(true){
      if(seen.has(pc))break;
      if(!IN_FAM(pc)){bad++;break;}
      seen.add(pc);order.push(pc);
      const o=decode(pc);
      if(o.mn==="rts")break;
      if(o.mn==="jmp"){ if(o.addr>=FAM_LO&&o.addr<FAM_HI){pc=o.addr;continue;}
        if(o.addr!==0xb139)bad++; break; }
      if(o.mn==="jsr"){ jsrOut.add(o.addr); break; }     /* 执行前停：jsr 目标不在本通道 */
      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff; branchTo.add(t);
        if(IN_FAM(t))st.push(t); else bad++; pc+=o.len; continue; }
      /* 其余＝落穿 */
      pc+=o.len;
    } }
  order.sort((x,y)=>x-y);
  return {entry,pcs:order,jsrOut:[...jsrOut].sort((a,b)=>a-b),
    branchTo:[...branchTo].sort((a,b)=>a-b),bad};
}
const WALK={}; for(let k=0;k<TBL_N;k++) WALK[k]=walk(TBL_ENTRY[k]);
/* 结构自检：除 k0 之外全部以 jmp $B139 离开；含 jsr 的表项必须落在后两批 */
const K_NOOP=0;
const NOJSR=[],NEST=[],FOREIGN=[];
for(let k=0;k<TBL_N;k++){ const w=WALK[k];
  if(w.bad) throw new Error("表项 "+k+" 的可达性走查跑出窗口：见 bad 计数");
  if(w.jsrOut.length){ (w.jsrOut.length===1&&w.jsrOut[0]===0xae66?NEST:FOREIGN).push(k); }
  else NOJSR.push(k); }
/* 每个表项引用的**绝对址**（操作数落在 $8000 以下；jmp/jsr 目标天然 ≥$8000 被排除）
 * 与**零页变址基址**。这两组数是从 ROM 现算的，不是抄 idiom 文档。*/
const absRefs=(k)=>[...new Set(WALK[k].pcs.map((p)=>{ const d=decode(p);
    return (d.md==="a"||d.md==="A"||d.md==="B")?d.addr:null; })
  .filter((x)=>x!==null&&x<0x8000))].sort((a,b)=>a-b);
const zpRefs=(k)=>[...new Set(WALK[k].pcs.map((p)=>{ const d=decode(p);
    return (d.md==="X"||d.md==="Y")?d.zp:null; })
  .filter((x)=>x!==null))].sort((a,b)=>a-b);
const ABSREF={},ZPREF={};
for(let k=0;k<TBL_N;k++){ ABSREF[k]=absRefs(k); ZPREF[k]=zpRefs(k); }
/* ★ 本批口径＝**运动层写入侧**：无 jsr **且**它碰的绝对址只落在运动层那四组数组里
 *   （$0063/$0077/$0080＝P5b3/P5b9 证的坐标整数投影，$030F＝极坐标角度）。
 * 这条不是拍脑袋的名单：计划稿原本写「无 jsr 的八个表项」，第一次跑就否证了——
 * 无 jsr 的其实有 **12** 项，k1/k2 读写 $041E,x、k3/k4 读写 $03E7,x/$0363,x 并读 $4A,x
 * （那是**别的实体数组**上的算术/比较族）。所以改成上面这条可由 ROM 复算的判别式，
 * 并把两族各自引用的址集一并登记进 head（下一批直接拿它挑范围）。*/
const MOTION_ABS=[0x0063,0x0077,0x0080,0x030f];
const inMotion=(k)=>ABSREF[k].every((a)=>MOTION_ABS.includes(a));
const PURE=NOJSR.filter(inMotion),ARITHFAM=NOJSR.filter((k)=>!inMotion(k));
const UNITS=PURE.map((k)=>({k,entry:TBL_ENTRY[k],
  pcs:WALK[k].pcs,branch:new Set(WALK[k].branchTo),
  rtsOnly:WALK[k].pcs.length===1&&decode(WALK[k].pcs[0]).mn==="rts"}));
/* 静态口径要求恰为这八个，多一个少一个都报错——否则「本批覆盖了哪些表项」会变成
 * 随 ROM 变化而悄悄漂移的说法。*/
const WANT=[0,5,6,12,13,14,15,16];
if(PURE.join(",")!==WANT.join(",")||ARITHFAM.join(",")!=="1,2,3,4"
   ||NOJSR.join(",")!=="0,1,2,3,4,5,6,12,13,14,15,16"
   ||NEST.join(",")!=="7,8,17"||FOREIGN.join(",")!=="9,10,11")
  throw new Error("表项分类与本批口径不符：write=["+PURE+"] arith=["+ARITHFAM
    +"] nojsr=["+NOJSR+"] nest=["+NEST+"] foreign=["+FOREIGN+"]");
if(K_NOOP!==0||!UNITS.find((u)=>u.rtsOnly)) throw new Error("表项 0 应为单条 rts 的终止者");
/* 家族窗口内「不属于本批八员」的指令数＝留给后两批的范围（写进 head 供读者核对覆盖）*/
const FAM_PCS=new Set(); for(let k=0;k<TBL_N;k++) WALK[k].pcs.forEach((p)=>FAM_PCS.add(p));
const SCOPE=new Set(); UNITS.forEach((u)=>u.pcs.forEach((p)=>SCOPE.add(p)));
const OUT_OF_SCOPE=[...FAM_PCS].filter((p)=>!SCOPE.has(p)).sort((a,b)=>a-b);
/* ── 现场 ⇒ 内存 ─────────────────────────────────────────────────────────────
 * 种植顺序是律的一部分，写进 head.plantOrder，读者照此重放：
 *   ① 窗填充（pat 样式 或 mulberry32(seed) 垃圾流）
 *   ② 标量格 $11 $12 $0F $29 $2A $2B $2C
 *   ③ 索引带十格（顺序固定，见 CV_SLOTS；后写覆盖先写）
 *   ④ 流字节 s0/s1/s2（落在 ptr+0/+1/+2；址在卡带窗时**不种**，见下）
 *   ⑤ 栈顶两字节
 * 顺序 ③/④ 在 ② 之后 ⇒ 索引带或流字节与标量格重合时**后种者胜**，于是
 * 「写 $43,$11 写的其实是 $11 自己」这类自指别名能进网格，而不是被现场口径预先排除。*/
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
const winPat=(i)=>(2*(i&0x3f))&0xff;      /* 索引带扫遍 0,2,…,$7E */
/* ★ 基址写成**数字**。第一版写成 "$0063" 再 parseInt(base,16)＝NaN ⇒ cvAddr 对每一格都
 * 返回 0，十格全部种到 $0000 互相覆盖，"索引带"其实一格都没种上：JUNK 层因此读到窗外
 * 垃圾（k16 的输出码 101 种），而 G2 机器⟺模型**仍然全绿**（两边读的是同一份错现场）。
 * 只有读集闭合这类"跨点必须不变"的判据把它暴露出来——单一口径的对拍抓不到共同的错。*/
const CV_SLOTS=[["v63x",0x0063,11],["v63y",0x0063,12],["v77x",0x0077,12],["v77y",0x0077,11],
  ["v80x",0x0080,12],["v80y",0x0080,11],["v0fx",0x030f,12],["v0fy",0x030f,11],
  ["v43x",0x0043,11],["v43y",0x0043,12]];
const cvAddr=(ctx,slot)=>{ const [,base,src]=slot;
  return (base+(ctx[src===11?"x11":"x12"]))&0xffff; };
/* 十格必须互不相同，且都能被整数解析——否则 cells 种植会静默塌成一格（上面那条事故
 * 的正面防线）。取一对哨兵索引来查，顺便把"哪格跟着 $11 走、哪格跟着 $12 走"钉住。*/
{ const probe={x11:0x11,x12:0x22}; const addrs=CV_SLOTS.map((sl)=>cvAddr(probe,sl));
  if(addrs.some((a)=>!Number.isInteger(a))) throw new Error("索引带址解析出非整数");
  if(new Set(addrs).size!==CV_SLOTS.length)
    throw new Error("索引带十格有重合（址 $"+addrs.map((a)=>hex4(a)).join(" $")+"）");
  /* 命名口径：v63x＝$0063 用 $11 变址、v63y＝$0063 用 $12 变址（十格＝五个数组 × 两个
   * 变址源，k5 的两次 eor 正好一格一次 ⇒ 两个源都在读集里，缺一个就会漏读）。*/
  if(addrs[0]!==0x0063+0x11||addrs[1]!==0x0063+0x22)
    throw new Error("索引带与 $11/$12 的配对反了");
  if(addrs.some((a)=>a>=RAM_N)) throw new Error("索引带某格落在 RAM 窗外，种植不到"); }
const FLAG={pat:1,cells:2,stream:4,stk:8};
const CTX=(o)=>Object.assign({k:0,a:0,st:STATUS0,x:0,y:0,sp:SP0,x11:0,x12:0,f0f:0,
  p29:0,p2a:0,p2b:0,p2c:0,seed:SEED0,flag:FLAG.pat,s0:0,s1:0,s2:0,cv:[],stk:null,pg:null},o);
const flagOf=(c)=>c.flag;
const streamAddr=(c)=>((c.p29|(c.p2a<<8))>>>0);
function plan(ctx){                                /* → 有序种植序列 [[addr,val,who]] */
  const out=[];
  const sc=[["11",ctx.x11],["12",ctx.x12],["0f",ctx.f0f],["29",ctx.p29],["2a",ctx.p2a],
    ["2b",ctx.p2b],["2c",ctx.p2c]];
  for(const [n,v] of sc) out.push([parseInt(n,16),v&0xff,"zp$"+n]);
  if(ctx.flag&FLAG.cells){
    if(ctx.cv.length!==CV_SLOTS.length)
      throw new Error("cells 位置数应为 "+CV_SLOTS.length+"，实为 "+ctx.cv.length);
    if(ctx.cvAt&&ctx.cvAt.length!==CV_SLOTS.length)
      throw new Error("cvAt 位置数应为 "+CV_SLOTS.length+"，实为 "+ctx.cvAt.length);
    /* 网格侧 ctx.cvAt 为空 ⇒ 走 cvAddr（golden 字节不变）；实战侧传**有效址**，
     * 因为 $43,x 是零页变址，x≥$BD 时 16 位址与有效址不是同一格。*/
    CV_SLOTS.forEach((slot,i)=>out.push([((ctx.cvAt?ctx.cvAt[i]:cvAddr(ctx,slot))&0xffff),
      ctx.cv[i]&0xff,slot[0]])); }
  if(ctx.flag&FLAG.stream){ const a=streamAddr(ctx);   /* 种三格：($29),Y 的 Y 取 0/1/2 */
    if(a+2>=RAM_N) throw new Error("流址 $"+hex4(a)+" 不在 RAM 窗，不能种植（卡带窗的流字节必须来自 ROM）");
    out.push([a,ctx.s0&0xff,"stream0"],[(a+1)&0xffff,ctx.s1&0xff,"stream1"],
      [(a+2)&0xffff,ctx.s2&0xff,"stream2"]); }
  if(ctx.flag&FLAG.stk){ const sp=ctx.sp&0xff;
    if(!ctx.stk) throw new Error("stk 位置位但没给栈字节");
    out.push([0x0100+((sp+1)&0xff),ctx.stk[0]&0xff,"stkLo"],
      [0x0100+((sp+2)&0xff),ctx.stk[1]&0xff,"stkHi"]); }
  return out; }
function plant(ram,ctx){
  const rnd=mulberry32(ctx.seed);
  for(let i=0;i<RAM_N;i++) ram[i]=(ctx.flag&FLAG.pat)?winPat(i):((rnd()*256)|0);
  for(const [a,v] of plan(ctx)){ if(a>=RAM_N)
      throw new Error("种植址超出 RAM 窗 $"+hex4(a)); ram[a]=v&0xff; } }
/* ── 参照机 ─────────────────────────────────────────────────────────────────── */
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=4; m.mmc3.prg[1]=5;
  m.mmc3.reloadPrg(); return m; }
const MACH=newMachine();
const setPrg=(pg)=>{ const mm=MACH.mmc3; let ch=false;
  for(let i=0;i<pg.length&&i<mm.prg.length;i++) if(mm.prg[i]!==pg[i]){mm.prg[i]=pg[i];ch=true;}
  if(ch) mm.reloadPrg(); return ch; };
/* 存写址／写入值由**执行完那一步之后的寄存器**算出：store 类指令自己不改 A/X/Y，
 * 所以步后读到的 X/Y/A 就是这次存写用的那三个（$9d/$99 的变址寄存器同理）。*/
function storeOf(pc,cpu){ const op=PRG[pc],d=decode(pc);
  switch(op){
    case 0x85: return {ea:d.zp,dv:cpu.a,mn:d.mn};                    /* sta zp   */
    case 0x95: return {ea:(d.zp+cpu.x)&0xff,dv:cpu.a,mn:d.mn};       /* sta zp,X */
    case 0x86: return {ea:d.zp,dv:cpu.x,mn:d.mn};                    /* stx zp   */
    case 0x94: return {ea:(d.zp+cpu.x)&0xff,dv:cpu.y,mn:d.mn};       /* sty zp,X */
    case 0x84: return {ea:d.zp,dv:cpu.y,mn:d.mn};                    /* sty zp   */
    case 0x96: return {ea:(d.zp+cpu.y)&0xff,dv:cpu.x,mn:d.mn};       /* stx zp,Y */
    case 0x8d: return {ea:d.addr,dv:cpu.a,mn:d.mn};                  /* sta abs  */
    case 0x9d: return {ea:(d.addr+cpu.x)&0xffff,dv:cpu.a,mn:d.mn};   /* sta abs,X*/
    case 0x99: return {ea:(d.addr+cpu.y)&0xffff,dv:cpu.a,mn:d.mn};   /* sta abs,Y*/
    default: return null; } }
const MAX_STORES=3;
const MERGED_MAX=2;
let storeMerge=0;                       /* 同址重复写被合并的点数（k14 的 $2B 双写证人）*/
function mergeStores(stores,count){ const m=new Map();
  for(const st of stores) m.set(st.ea,{ea:st.ea,dv:st.dv,mn:st.mn});
  const out=[...m.values()]; if(out.length>MERGED_MAX)
    throw new Error("合并后存写数超出 "+MERGED_MAX+"："+out.map((x)=>"$"+hex4(x.ea)).join(","));
  if(count&&out.length!==stores.length) storeMerge++;   /* 只数机器侧，免得同一事件计两遍 */
  return out; }
/* spanStop：按**本员自己的节点集**停表，而不是按窗口停表。只给实战侧的表项 0 用——
 * 它体内就一条 rts，弹回址落进窗口（嵌套派发落在含 jsr 的别员体内）时，按窗口停表会
 * 让机器接着跑进别人的体内（网格侧第⑩条自我纠错正是这件事），于是整站只能弃判。
 * 但表项 0 的「弹返回址」律与弹到哪儿无关，静态上它的 span 恰是一条指令，
 * 所以「跑完这一条就停」是有据的口径，不是为凑判定数放宽判据。*/
function execMachine(ctx,ram,entry,spanStop){
  const span=spanStop?new Set(SPAN_OF_K[ctx.k]):null;
  const mem=MACH.bus.mem,cpu=MACH.cpu;
  const pg=ctx.pg||PG0,pgSave=pg.map((_,i)=>MACH.mmc3.prg[i]);
  setPrg(pg);
  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));
  cpu.a=ctx.a&0xff; cpu.x=ctx.x&0xff; cpu.y=ctx.y&0xff; cpu.sp=ctx.sp&0xff;
  cpu.status=ctx.st&0xff;
  cpu.crashed=false;
  const b=MACH.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false;
  b.irqFlags=0; b.cycles=0;
  cpu.pc=entry;
  const pcs=[],stores=[]; let steps=0,prev=entry;
  for(;;){ const pc=cpu.pc;
    if(span?(!span.has(pc)):!IN_FAM(pc)) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+hex4(cpu.pc)+" crashed="+cpu.crashed);
    if(PRG[pc]===0x20)
      throw new Error("口径外的 jsr：pc=$"+hex4(pc)+" 目标 $"+hex4(((cpu.pc&0xffff)))
        +"——本批八员静态上不含 jsr，真跑到 jsr 只可能是控制流从别处流进了外员体内");
    pcs.push(pc); cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
    const so=storeOf(pc,cpu); if(so) stores.push(so);
    if(stores.length>MAX_STORES) throw new Error("存写数超出 "+MAX_STORES+"：$"+hex4(pc));
    prev=pc; }
  const exit=prev,xtgt=cpu.pc&0xffff;
  if(!span&&IN_FAM(xtgt))
    throw new Error("出口仍落在窗口内 $"+hex4(xtgt)+"（停表条件失效）");
  const wface=[]; for(let i=0;i<RAM_N;i++) if(mem[RAM_LO+i]!==snap[i]) wface.push(RAM_LO+i);
  const got={steps,exit,xtgt,adv:cpu.a,status:cpu.status,sp:cpu.sp,wface,pcs,stores,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c]};
  setPrg(pgSave);
  return got; }
/* ── 模型：八员逐条手转写（与参照机、与 Rust 侧各自独立）───────────────────────
 * 每条一行注释对应一条 6502 指令；标志位逐位算（N/V/Z/C 重算，I/D/B/U 透传）。
 * 读集只有 RAM 窗与卡带视口两处：rd() 之外任何越界读都直接 panic。*/
const CLS={}; UNITS.forEach((u,i)=>{CLS[u.k]=i;});
function execModel(ctx,ram0){
  const ram=Uint8Array.from(ram0), pg=ctx.pg||PG0;
  const rdRam=(a)=>{ if(a>=RAM_N) throw new Error("模型读到 RAM 窗外 $"+hex4(a)
      +"（读集声明不闭合）"); return ram[a]; };
  const rdRom=(a)=>{ a&=0xffff;
    if(a<0x8000||a>=0x10000) throw new Error("模型读到 ROM 视口外 $"+hex4(a));
    return PRG[pgOf(pg,a)]; };
  const rd=(a)=>((a>>>0)<RAM_N?rdRam(a>>>0):rdRom(a>>>0));
  const F={A:ctx.a&0xff,X:ctx.x&0xff,Y:ctx.y&0xff,C:ctx.st&1,V:(ctx.st>>6)&1,Z:(ctx.st>>1)&1,N:(ctx.st>>7)&1,
    other:ctx.st&0x3c};
  /* 参照机的 `get status` 写成 0x20|…（core/cpu/mos6502.js:65），也就是 **bit5 恒为 1**
   * ——这与真 6502 一致（U 位读出来永远是 1）。第一版模型按入口原值透传 bit5，于是所有
   * 入口 bit5=0 的点全部失配（512 点）。模型跟着机器走：出口一律置 bit5。*/
  const st=()=>(0x20|F.other|(F.V<<6)|(F.N<<7)|(F.Z<<1)|F.C)&0xff;
  const SZ=(v)=>{ F.Z=v?0:1; F.N=(v&0x80)?1:0; };
  const LDA=(v)=>{ F.A=v&0xff; SZ(F.A); };
  const LDX=(v)=>{ F.X=v&0xff; SZ(F.X); };
  const LDY=(v)=>{ F.Y=v&0xff; SZ(F.Y); };
  const EOR=(m)=>{ F.A^=m&0xff; SZ(F.A); };
  const ADC=(m)=>{ const s=F.A+(m&0xff)+F.C;
    F.V=((~(F.A^(m&0xff))&(F.A^s))&0x80)?1:0; F.C=(s>0xff)?1:0; F.A=s&0xff; SZ(F.A); };
  const SBC=(m)=>{ const n=(m&0xff)^0xff,s=F.A+n+F.C;      /* SBC＝ADC 补码，借位取反 */
    F.V=(((F.A^(m&0xff))&(F.A^s))&0x80)?1:0; F.C=(s>0xff)?1:0; F.A=s&0xff; SZ(F.A); };
  const INCY=()=>{ F.Y=(F.Y+1)&0xff; SZ(F.Y); };
  const stores=[]; const put=(ea,dv,mn)=>{ stores.push({ea:ea&0xffff,dv:dv&0xff,mn});
    ram[ea&0xffff]=dv&0xff; };
  let steps=0,xtgt=null;
  const zpX=(z)=>(z+F.X)&0xff, zpY=(z)=>(z+F.Y)&0xff;      /* 零页变址在页内回绕 */
  const ptr=()=>rdRam(0x29)|(rdRam(0x2a)<<8);
  switch(ctx.k){
    case 0: { const sp=ctx.sp&0xff;                       /* $AE9D rts */
      const popped=rdRam(0x0100+((sp+1)&0xff))|(rdRam(0x0100+((sp+2)&0xff))<<8);
      steps++; return done(ctx,ram,ram0,{steps,xtgt:(popped+1)&0xffff,adv:F.A,sp:(sp+2)&0xff,
        status:st(),stores}); }
    case 5: {
      LDY(0x00); steps++;                                 /* $AF97 ldy #$00 */
      LDA(rd(ptr())); steps++;                            /* $AF99 lda ($29),Y */
      LDY(0x01); steps++;                                 /* $AF9B ldy #$01 */
      LDX(rdRam(0x11)); steps++;                          /* $AF9D ldx $11 */
      EOR(rd((0x0063+F.X)&0xffff)); steps++;              /* $AF9F eor $0063,X */
      LDX(rdRam(0x12)); steps++;                          /* $AFA2 ldx $12 */
      EOR(rd((0x0063+F.X)&0xffff)); steps++;              /* $AFA4 eor $0063,X */
      steps++;                                            /* $AFA7 bmi +1 */
      if(!F.N){ INCY(); steps++; }                        /* $AFA9 iny：N=0 才执行，
                                                             取跳时这条**不执行** ⇒ 少一步 */
      LDA(rd((ptr()+F.Y)&0xffff)); steps++;               /* $AFAA lda ($29),Y */
      LDX(rdRam(0x11)); steps++;                          /* $AFAC ldx $11 */
      put(zpX(0x43),F.A,"sta zp,X"); steps++;             /* $AFAE sta $43,X */
      LDA(0x03); steps++;                                 /* $AFB0 lda #$03 */
      xtgt=0xb139; steps++; break; }                      /* $AFB2 jmp $B139 */
    case 6: {
      LDY(0x01); steps++;                                 /* $AFB5 ldy #$01 */
      LDA(rd((ptr()+F.Y)&0xffff)); steps++;               /* $AFB7 lda ($29),Y */
      LDX(rdRam(0x11)); steps++;                          /* $AFB9 ldx $11 */
      put(zpX(0x43),F.A,"sta zp,X"); steps++;             /* $AFBB sta $43,X */
      LDA(0x02); steps++;                                 /* $AFBD lda #$02 */
      xtgt=0xb139; steps++; break; }                      /* $AFBF jmp $B139 */
    case 12: {
      LDY(0x40); steps++;                                 /* $B0AB ldy #$40 */
      LDA(rdRam(0x0f)); steps++;                          /* $B0AD lda $0f */
      steps++;                                            /* $B0AF bpl（两条腿都执行它）*/
      if(F.N){ LDY(0xc0); steps++; }                      /* $B0B1 ldy #$c0：只有 N=1 落穿才执行 */
      break; }
    case 13: {
      LDY(0x40); steps++;                                 /* $B0BE ldy #$40 */
      LDA(rdRam(0x0f)); steps++;                          /* $B0C0 lda $0f */
      steps++;                                            /* $B0C2 bmi（两条腿都执行它）*/
      if(!F.N){ LDY(0xc0); steps++;                       /* $B0C4 ldy #$c0（正腿）*/
        steps++; }                                        /* $B0C6 jmp $B0B3 */
      break; }
    case 14: {
      LDX(rdRam(0x12)); steps++;                          /* $B0C9 ldx $12 */
      LDY(rdRam(0x11)); steps++;                          /* $B0CB ldy $11 */
      LDA(0x40); steps++;                                 /* $B0CD lda #$40 */
      put(0x2b,F.A,"sta zp"); steps++;                    /* $B0CF sta $2b */
      LDA(rd((0x0077+F.X)&0xffff)); steps++;              /* $B0D1 lda $0077,X */
      F.C=1; steps++;                                     /* $B0D4 sec */
      SBC(rd((0x0077+F.Y)&0xffff)); steps++;              /* $B0D5 sbc $0077,Y */
      LDA(rd((0x0080+F.X)&0xffff)); steps++;              /* $B0D8 lda $0080,X（不动 C/V）*/
      SBC(rd((0x0080+F.Y)&0xffff)); steps++;              /* $B0DB sbc $0080,Y（借位链）*/
      steps++;                                            /* $B0DE bcc：C=0（有借位）跳到 $B0E4 */
      if(F.C){ LDA(0xc0); steps++;                        /* $B0E0 无借位（C=1）才落穿 */
        put(0x2b,F.A,"sta zp"); steps++; }                /* $B0E2 sta $2b */
      LDA(rdRam(0x2b)); steps++;                          /* $B0E4 lda $2b（读回刚写的那格）*/
      put((0x030f+F.Y)&0xffff,F.A,"sta abs,Y"); steps++;  /* $B0E6 sta $030f,Y（Y＝入口 $11）*/
      LDA(0x01); steps++;                                 /* $B0E9 lda #$01 */
      xtgt=0xb139; steps++; break; }                      /* $B0EB jmp $B139 */
    case 15: {
      LDX(rdRam(0x12)); steps++;                          /* $B0EE ldx $12 */
      LDA(rdRam(zpX(0x43))); steps++;                     /* $B0F0 lda $43,X */
      steps++;                                            /* $B0F2 bpl：非负跳到 $B0FA */
      if(F.N){ LDY(0x01); steps++;                        /* $B0F4 ldy #$01（负腿）*/
        LDA(rd((ptr()+F.Y)&0xffff)); steps++;             /* $B0F6 lda ($29),Y */
        put(zpX(0x43),F.A,"sta zp,X"); steps++; }         /* $B0F8 sta $43,X */
      LDA(0x02); steps++;                                 /* $B0FA lda #$02 */
      xtgt=0xb139; steps++; break; }                      /* $B0FC jmp $B139 */
    case 16: {
      LDX(rdRam(0x12)); steps++;                          /* $B0FF ldx $12 */
      LDA(rd((0x030f+F.X)&0xffff)); steps++;              /* $B101 lda $030f,X */
      F.C=0; steps++;                                     /* $B104 clc */
      ADC(0x80); steps++;                                 /* $B105 adc #$80 */
      put((0x030f+F.X)&0xffff,F.A,"sta abs,X"); steps++;  /* $B107 sta $030f,X（同格读回再写）*/
      LDA(0x01); steps++;                                 /* $B10A lda #$01 */
      xtgt=0xb139; steps++; break; }                      /* $B10C jmp $B139 */
    default: throw new Error("模型没有表项 "+ctx.k+" 的转写");
  }
  /* 表项 12/13 汇合到 $B0B3 的公共尾：tya / ldx $11 / sta $030f,X / lda #$01 / jmp $B139。
   * 于是 k13 的执行序列**跨出它自己的表项 span**、走的是 k12 的尾——本通道把这条
   * 跨表项续跑当作窗口内的普通续跑（$B0B3 在已证窗口里），机器与模型同口径。*/
  if(ctx.k===12||ctx.k===13){
    LDA(F.Y); steps++;                                    /* $B0B3 tya */
    LDX(rdRam(0x11)); steps++;                            /* $B0B4 ldx $11 */
    put((0x030f+F.X)&0xffff,F.A,"sta abs,X"); steps++;    /* $B0B6 sta $030f,X */
    LDA(0x01); steps++;                                   /* $B0B9 lda #$01 */
    xtgt=0xb139; steps++;                                 /* $B0BB jmp $B139 */
  }
  return done(ctx,ram,ram0,{steps,xtgt,adv:F.A,sp:ctx.sp&0xff,status:st(),stores});
}
function done(ctx,ram,ram0,o){
  const wface=[]; for(let i=0;i<RAM_N;i++) if(ram[i]!==ram0[i]) wface.push(i);
  return Object.assign({p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],
    wface},o); }
/* ── 编码（读者按 head.enc 的字段宽度解析；八员共用同一条码，宽度一致）───────── */
const INP_FIELDS=[["k",2],["a",2],["st",2],["x",2],["y",2],["sp",2],["x11",2],["x12",2],["f0f",2],["p29",2],
  ["p2a",2],["p2b",2],["p2c",2],["seed",8],["flag",2],["s0",2],["s1",2],
  ["cv0",2],["cv1",2],["cv2",2],["cv3",2],["cv4",2],["cv5",2],["cv6",2],["cv7",2],["cv8",2],
  ["cv9",2],["s2",2],["stk0",2],["stk1",2],["pg0",2],["pg1",2],["pg2",2],["pg3",2]];
const INP_W=INP_FIELDS.reduce((n,f)=>n+f[1],0);
function inpOf(c){ const cv=CV_SLOTS.map((s,i)=>hex((c.flag&FLAG.cells)?(c.cv[i]&0xff):0));
  return [hex(c.k),hex(c.a),hex(c.st),hex(c.x),hex(c.y),hex(c.sp),hex(c.x11),hex(c.x12),hex(c.f0f),hex(c.p29),
    hex(c.p2a),hex(c.p2b),hex(c.p2c),hex(c.seed,8),hex(c.flag),hex(c.s0),hex(c.s1)]
    .concat(cv).concat([hex(c.s2),hex(c.stk?c.stk[0]:0),hex(c.stk?c.stk[1]:0),
      ...(c.pg||PG0).slice(0,4).map((v)=>hex(v))]).join(""); }
/* 注意比的是 **.length**：写成 INP_W!==inpOf(CTX()) 会拿数字跟字符串比，恒真报错，
 * 而报错文本里两个数长得一模一样（74≠74）——自查语句自己也得能被读懂。*/
if(INP_W!==inpOf(CTX()).length)
  throw new Error("inp 宽度自检失败："+inpOf(CTX()).length+"≠"+INP_W);
const CODE_FIELDS=[["cls",0,2],["steps",2,2],["status",4,2],["sp",6,2],["adv",8,2],["xtgt",10,4],
  ["p29",14,2],["p2a",16,2],["p2b",18,2],["p2c",20,2],["ea1",22,4],["dv1",26,2],
  ["ea2",28,4],["dv2",32,2],["face",34,13]];   /* dv2 曾在表里写成 30：ea2 是 4 字符不是 2 */
const CODE_W=34+13;
/* 字段表自检：偏移必须首尾相接且覆盖到 CODE_W（宽度写错会让读者按错位解析，
 * 而两侧都用同一张表时**对拍仍然全绿**——这是 P5c12「键格式不统一使判据恒假」的同族）*/
{ let off=0;
  for(const [n,o,w] of CODE_FIELDS){ if(o!==off)
      throw new Error("CODE_FIELDS 错位："+n+" 声明偏移 "+o+"，应为 "+off); off=o+w; }
  if(off!==CODE_W) throw new Error("CODE_FIELDS 总宽 "+off+"≠CODE_W "+CODE_W); }
const FACE_SLOTS=3;
function codeOf(o,count){
  if(o.wface.length>FACE_SLOTS)
    throw new Error("写面超出 "+FACE_SLOTS+" 址："+o.wface.join(","));
  o.stores=mergeStores(o.stores,count);
  const st=[0,1].map((i)=>i<o.stores.length
    ?hex(o.stores[i].ea,4)+hex(o.stores[i].dv):"ffffffff".slice(0,4)+"ff");
  const face="|"+[0,1,2].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("");
  return hex(CLS[o.k])+hex(o.steps)+hex(o.status)+hex(o.sp)+hex(o.adv)+hex(o.xtgt,4)
    +hex(o.p29)+hex(o.p2a)+hex(o.p2b)+hex(o.p2c)+st.join("")+face; }
/* ── 对拍容器 ───────────────────────────────────────────────────────────────── */
const fails=[]; let gridExec=0, LIVE_RUN=false;
let LIVE_SUM=null, LIVE_ROWS=[];
const MCOV={},PATHBAD={},BREDGE={},ADVBAD={};
for(const u of UNITS){ MCOV[u.k]=new Set(); PATHBAD[u.k]=0; BREDGE[u.k]=new Map(); ADVBAD[u.k]=0; }
const NODEIDX={}; for(const u of UNITS) NODEIDX[u.k]=new Map(u.pcs.map((p,i)=>[p,i]));
let faceBad=0, storeBad=0;
/* 每员的静态 adv 字面量：`jmp $B139` 前一条必须是 `lda #adv`（k0 除外，它 rts）。
 * 这是**独立于模型与机器**的第三条读数，G3 拿它对 adv。*/
const ADV_STATIC={},ADV_SITE={};
for(const u of UNITS){ if(u.rtsOnly){ ADV_STATIC[u.k]=null; continue; }
  /* 不是「地址序最大那条」，而是**该员可达节点集里唯一一条 jmp $B139**。第一版按地址序取
   * 最后一条，k13 就崩了：它按地址序的最后一条是 `jmp $B0B3`（跳进 k12 的公共尾），
   * 真正带 adv 的那条在 $B0BB，与 k12 共用。顺带钉「每员恰有一条」——多于一条说明该员
   * 有两个续流出口，本通道「一跳一个 adv」的口径就不成立。*/
  const js=u.pcs.filter((p)=>{ const d=decode(p); return d.mn==="jmp"&&d.addr===0xb139; });
  if(js.length!==1)
    throw new Error("表项 "+u.k+" 的 jmp $B139 站数应为 1，实为 "+js.length
      +"（"+js.map((a)=>hex(a,4)).join(",")+"）");
  ADV_SITE[u.k]=js[0];
  const pd=decode(js[0]-2);
  /* 立即数在这张 SPEC 里是模式 **i**（2 字节）；模式 c 是无操作数的累加器式
   * （asl/rol/lsr/ror $4a 那一族，1 字节）。写成 c 会让自检永远不通过。*/
  if(pd.mn!=="lda"||pd.md!=="i")
    throw new Error("表项 "+u.k+" 的 jmp 前一条不是 lda #imm，实为 "+pd.mn+"/"+pd.md);
  ADV_STATIC[u.k]=pd.imm; }
const SPAN_OF_K={}; UNITS.forEach((u)=>{ SPAN_OF_K[u.k]=u.pcs; });
function one(ctx,opt){
  const spanStop=!!(opt&&opt.spanStop), k=ctx.k;
  if(ctx.st&0x08) throw new Error("入口 D=1 不判定（十进制模式下 ADC/SBC 未定义，见证据 §不判定）");
  const ram=Uint8Array.from(new Uint8Array(RAM_N));
  plant(ram,ctx);
  const entry=TBL_ENTRY[k];
  const mm=execMachine(ctx,ram,entry,spanStop);
  const md=execModel(ctx,ram);
  const rawStoreDiff=mm.stores.length!==md.stores.length;
  /* count=!LIVE_RUN：mergeStores 的计数只属于网格侧。若 live 也计数，G13 注记里的
   * storeMerge 会随 --live 变化 ⇒ 同一份网格 golden 有两个版本（P5c12 的 golden 稳定性红线）。*/
  const cm=codeOf(Object.assign({k},mm),!LIVE_RUN),cd=codeOf(Object.assign({k},md));
  if(cd.length!==CODE_W) throw new Error("码宽不符 k="+k+"："+cd.length+"≠"+CODE_W);
  /* 机器侧的节点路径自检：执行的每条指令都必须在已证节点表里 */
  let path="";
  for(const pc of mm.pcs){ const i=NODEIDX[k].get(pc);
    if(i===undefined){ PATHBAD[k]++; path+="?"; } else path+=i.toString(16); }
  if(!LIVE_RUN){
    gridExec++;
    for(const pc of mm.pcs) MCOV[k].add(pc);
    /* 分支两条出边的证人：相邻两条实际执行 PC 判 taken／落穿 */
    for(let i=0;i+1<mm.pcs.length;i++){ const o=decode(mm.pcs[i]);
      if(!(o.mn in BRMN)) continue;
      const taken=(mm.pcs[i+1]===((mm.pcs[i]+2+o.rel)&0xffff))?1:0;
      const key=hex5(mm.pcs[i]); const cur=BREDGE[k].get(key)||[0,0];
      cur[taken]++; BREDGE[k].set(key,cur); }
    for(const a of mm.wface) if(a>=RAM_N) faceBad++;
    if(rawStoreDiff) storeBad++;
    if(cm!==cd) fails.push({k,inp:inpOf(ctx),cm,cd,bad:diffChars(cm,cd),
      mm:{steps:mm.steps,xtgt:mm.xtgt,adv:mm.adv,status:mm.status},
      md:{steps:md.steps,xtgt:md.xtgt,adv:md.adv,status:md.status}});
    if(ADV_STATIC[k]!==null&&mm.adv!==ADV_STATIC[k]) ADVBAD[k]++;
    return {mm,md,code:cd,mcode:cm,path,bad:cm!==cd?diffChars(cm,cd):[]}; }
  return {mm,md,code:cd,mcode:cm,path:"",bad:cm!==cd?diffChars(cm,cd):[]}; }
function diffChars(a,b){ const out=[];
  for(let i=0;i<Math.max(a.length,b.length);i++) if(a[i]!==b[i]) out.push(i); return out; }
const BASE=(k,o)=>CTX(Object.assign({k,a:0,st:STATUS0,x:0,y:0,sp:SP0,x11:0x01,x12:0x02,f0f:0x00,
  p29:0x00,p2a:0x04,p2b:0x00,p2c:0x00,flag:FLAG.pat,s0:0,s1:0,cv:[],stk:null},o||{}));
/* 索引带十格的「样式值」：读者可用 winPat(址) 独立复算（址由标量派生，见 head.cvSlots）*/
const cvPat=(c)=>CV_SLOTS.map((s)=>winPat(cvAddr(c,s)));
/* ── 层容器 ─────────────────────────────────────────────────────────────────── */
const LAYERS=[];
function layer(id,opt){
  const K=opt.k;
  /* keyDrop：算"输出只剩几种"时要从码里投影掉的字段。STACK 层必须投影 sp——sp 是**被扫的
   * 入口量**，也是出口读数，不投影的话 256 个入口必然给 256 种输出码，判据按构造恒假
   * （第一版正是这样，"反例 7"里 7=七员全灭）。投影之后另有一条 sp 逐点等入口的正判据。*/
  const KD=new Set(opt.keyDrop||[]);
  const key=(code)=>CODE_FIELDS.filter((f)=>!KD.has(f[0]))
    .map((f)=>code.substr(f[1],f[2])).join("");
  const L={id,k:K,sweep:opt.sweep||"",fixNote:opt.fixNote||"",note:opt.note||"",
    keyDrop:[...KD],pts:[],codes:[],mcodes:[],paths:[],n:0,bad:0,exit:{},kindN:0,
    chkBad:0,chkWit:0,chkEx:[]};
  LAYERS.push(L);
  const seen=new Set();
  L.add=(over,tag)=>{ const c2=BASE(K,over||{}); const r=one(c2);
    L.n++; L.pts.push(inpOf(c2)+(tag?(":"+tag):"")); L.codes.push(r.code);
    L.mcodes.push(r.mcode);            /* codes＝模型编码，mcodes＝机器编码：闸门一律吃后者 */
    if(r.bad.length) L.bad++;
    const rk=key(r.mcode);
    if(!seen.has(rk)){ seen.add(rk); L.kindN++; }
    const xg=r.code.substr(CODE_FIELDS.find((f)=>f[0]==="xtgt")[1],4);
    L.exit[xg]=(L.exit[xg]||0)+1;
    if(opt.path!==false) L.paths.push(r.path);
    return r; };
  /* chk 只吃 (inp,code) 两个入库字段 ⇒ 判据可以被读者原样重跑 */
  L.chk=(f)=>{ for(let i=0;i<L.n;i++)
      if(f(pt(L,i),L.codes[i],i)===false){ L.chkBad++;
        if(L.chkEx.length<3) L.chkEx.push(L.pts[i]); }
      else L.chkWit++; };
  return L;
}
const rng=(n,f)=>{ for(let i=0;i<n;i++) f(i); };
/* 索引带的「反样式值」：winPat 再异或 $5A。若直接用 winPat，cells 种进去的值和窗填充
 * 本来就会有的值相同 ⇒ cells 白种，「读的是索引带」与「读的是垃圾窗」在输出上不可分辨。*/
const cvAlt=(c)=>CV_SLOTS.map((s)=>(winPat(cvAddr(c,s))^0x5a)&0xff);
const withCv=(k,o)=>{ const pre=BASE(k,Object.assign({flag:FLAG.pat|FLAG.cells},o||{}));
  return Object.assign({flag:FLAG.pat|FLAG.cells},o||{},{cv:cvAlt(pre)}); };
/* 入口 status 的可扫描域＝D=0 **且 bit5=1**。两个排除都不是随手画的：D=1 时十进制模式在
 * 无效 BCD 上未定义；bit5 在参照机与真机上都恒读 1，入口给 0 会被规范化掉（⇒ 判据无法
 * 区分"透传"与"被改写"，扫它没有信息量）。所以是 64 个而不是 128 个。*/
const ST128=[]; for(let v=0;v<256;v++) if(!(v&0x08)&&(v&0x20)) ST128.push(v);
if(ST128.length!==64) throw new Error("status 可扫描域应为 64，实为 "+ST128.length);
const RETS=[[0x37,0xae],[0x38,0xae],[0x00,0x00],[0xff,0xff],[0x00,0xb0],[0x03,0xae],
  [0x20,0xb4],[0xad,0x6d],[0x01,0x00],[0x00,0x80],[0x66,0xae],[0xb3,0xb0],
  [0x39,0xb1],[0xd1,0xfc],[0x4e,0xed],[0x0a,0x80]];
/* ★ 返回址的**落点**分两类，这是跑出来的不是想出来的：rts 弹回址＋1 若落回已证窗口
 * $AE9D–$B139 之内，机器就**接着跑另一员的体内**（实测 $00B0→$B001 一口气跑了 33 步、
 * 还替别人往 $29:$2A 写了指针；$B0B3→$B0B4＝直接落进 k12/k13 的公共尾）。
 * 「一个点＝一个表项体」的口径在这两例上不成立 ⇒ 它们不进判据层，改成静态登记
 * （哪几个返回址会落回窗口、落在谁的体内），留给嵌套派发族那一批正面处理。
 * $B0B3 这一例其实正是「jsr $AE66 型嵌套派发为什么能返回」的另一半，本轮只登记不判。*/
const retPost=(r)=>((r[0]|(r[1]<<8))+1)&0xffff;
const RETS_IN=RETS.filter((r)=>IN_FAM(retPost(r)));
const RETS_OUT=RETS.filter((r)=>!IN_FAM(retPost(r)));
if(!RETS_IN.length||RETS_OUT.length!==RETS.length-2)
  throw new Error("返回址分流与本批观测不符：in="+RETS_IN.map((r)=>hex4(retPost(r)))
    +" out="+RETS_OUT.length+"/"+RETS.length);
const SPS=[0xff,0xfe,0xfd,0x80,0x40,0x02,0x01,0x00];
const VALS16=[0x00,0x01,0x02,0x03,0x40,0x55,0x7e,0x7f,0x80,0x81,0xaa,0xc0,0xcc,0xfe,0xff,0x33];
/* 别名候选索引值：zp 变址回绕到标量格／绝对变址够到栈页／$030F,X 够到 $0400+ */
const ALIAS_ZP=[0xcc,0xcd,0xce,0xe6,0xe7];        /* $43+X 回绕 → $0F/$12/$11/$29/$2A */
const ALIAS_STACK=[0x89,0x8a,0x9d,0x9e,0xfe,0xff];/* $0063/$0077/$0080+X 够到 $0100+ */
const ALIAS_HI=[0xf1,0xf2,0xfe,0xff];             /* $030F+X 够到 $0400+ */
const ALIAS={5:{x11:ALIAS_ZP.concat(ALIAS_STACK),x12:ALIAS_ZP.concat(ALIAS_STACK)},
  6:{x11:ALIAS_ZP},12:{x11:ALIAS_HI},13:{x11:ALIAS_HI},
  14:{x11:ALIAS_STACK.concat(ALIAS_HI),x12:ALIAS_STACK},15:{x12:ALIAS_ZP},
  16:{x12:ALIAS_HI},0:{x11:[],x12:[]}};
/* 带零页回绕候选索引的表项（**派生**自 ALIAS，不硬编码）：G11 用它把「该员没有 zp 别名
 * 证人」显式登记成 0，而不是让计数器里悄悄少一项。*/
const hasZpAlias=(k)=>{ const A=ALIAS[k]||{};
  return [A.x11||[],A.x12||[]].some((L)=>L.some((v)=>ALIAS_ZP.includes(v))); };
const ALIAS_ZP_KEYS=UNITS.filter((u)=>hasZpAlias(u.k)).map((u)=>u.k);
/* 恰是 k5/k6/k15：八员里只有它们碰零页变址 $43,x（k14 全是绝对变址，压根没有回绕这回事——
 * 第一版把 14 也写进期望，正好被这条自检挡住，说明期望值也得由 ROM 说话）。*/
if(ALIAS_ZP_KEYS.join(",")!=="5,6,15")
  throw new Error("零页回绕候选员集合漂移："+ALIAS_ZP_KEYS.join(",")+"（应为 5,6,15）");
/* ── 每员四件：入口 A 无关性／status 全域／栈无关性／读集闭合 ────────────────── */
for(const u of UNITS){ const k=u.k, tag0=u.rtsOnly;
  { const L=layer("K"+k+"-ADV",{k,sweep:"入口 A 全 256 值",
      fixNote:"核心现场：$11=$01 $12=$02 $0F=$00 指针=$0400 样式窗",
      note:tag0?"表项 0 只有 rts ⇒ adv 必等于入口 A（透传证人，不是无关性）"
        :"每条腿的出口前都以 lda #adv 结尾 ⇒ 整个输出码与入口 A 无关（G7）"});
    rng(256,(v)=>L.add({a:v},"a"+hex(v))); }
  { const L=layer("K"+k+"-STAT",{k,sweep:"入口 status 全 64 个（D=0 且 bit5=1）取值",
      fixNote:"核心现场同上；D=1 整带不判定（十进制模式在无效 BCD 上未定义）；bit5=1 是"
        +"参照机 get status 的硬置位，入口 0 会被规范化掉 ⇒ 扫它没有信息量，同样排除",
      note:"实扫＝C/Z/B/I/V/N 各两态（不是「C/Z/D/I 各两态」，P5c12 勘误同族）；"
        +"I/D/B 与无算术员的 C/V 必须原样出来，bit5 恒 1（G10）"});
    for(const st of ST128) L.add({st},"st"+hex(st)); }
  { const L=layer("K"+k+"-STACK",{k,keyDrop:["sp"],
      sweep:"sp 全 256 值（栈顶两字节固定种成 $AE37）",
      fixNote:"$11=$01 $12=$02 ⇒ 读址不触栈页，sp 与读集无关这条前提在本层成立",
      note:tag0?"rts 弹 $0101+sp:$0102+sp ⇒ 出口＝弹出＋1、sp+2（G9）"
        :"本层八员都不压栈不弹栈 ⇒ 整码与 sp 无关；注意这**不**覆盖 x≥$89 时读址落进栈页"
        +"的情形，那部分由 ALIAS 层扫"});
    rng(256,(v)=>L.add({sp:v,flag:FLAG.pat|FLAG.stk,stk:RETS[0]},"sp"+hex(v))); }
  { const L=layer("K"+k+"-JUNK",{k,sweep:"垃圾流种子 128 值（cells+stream+stk 全种）",
      fixNote:"十个索引格／流两字节／栈两字节全部显式给出 ⇒ 只有窗填充随种子变",
      note:"读集闭合：窗外每个字节逐点重掷，输出码必须 128 点只剩 1 种（G8）"});
    rng(128,(v)=>L.add(withCv(k,{seed:SEED0+7919*v,s0:0x5c,s1:0xa3,sp:0xfd,
      flag:FLAG.cells|FLAG.stream|FLAG.stk,stk:RETS[0]}),"s"+hex(v,4))); }
}
/* ── 各员专用层 ─────────────────────────────────────────────────────────────── */
const CVI={v63x:0,v63y:1,v77x:2,v77y:3,v80x:4,v80y:5,v0fx:6,v0fy:7,v43x:8,v43y:9};
const withCvSlot=(k,o,set)=>{ const b=withCv(k,o); const cv=b.cv.slice();
  for(const i of Object.keys(set)) cv[CVI[i]]=set[i]&0xff;
  return Object.assign(b,{cv}); };
{ const L=layer("K0-PAIRS",{k:0,sweep:"栈上返回址 16 组 × sp 8 值",
    fixNote:"返回址含 $AE37（弹回 $AE38＝记录行解释器的补丁尾）、$FFFF（＋1 回绕到 $0000）、"
      +"$0000、$8000 等边界；弹回址落回窗口内的两例（$00B0→$B001、$B0B3→$B0B4）**不在本层**"
      +"——那已经不是表项 0 一个体，见 head.consts.k0ReturnInside",
    note:"表项 0 是记录流唯一的终止者：它把控制流交回补丁尾，其余 17 员一律 jmp $B139 续流"});
  for(const r of RETS_OUT) for(const sp of SPS)
    L.add({sp,flag:FLAG.pat|FLAG.stk,stk:r},"r"+hex(r[1])+hex(r[0])+"s"+hex(sp)); }
{ const L=layer("K5-X11",{k:5,sweep:"$11 全 256 值（索引带反样式）",
    fixNote:"$12=$02、指针=$0400、cells 反样式",
    note:"$11 同时决定 eor $0063,X 与 sta $43,X 的落点 ⇒ 读点与写点一起扫"});
  rng(256,(v)=>L.add(withCv(5,{x11:v}),"x11"+hex(v))); }
{ const L=layer("K5-X12",{k:5,sweep:"$12 全 256 值（索引带反样式）",
    fixNote:"$11=$01",note:"$12 只出现在第二条 eor $0063,X（k15/k16 的 $12 侧同理）"});
  rng(256,(v)=>L.add(withCv(5,{x12:v}),"x12"+hex(v))); }
{ const L=layer("K5-063",{k:5,sweep:"$11 × $12（16×16）",
    fixNote:"两个变址寄存器一起扫 ⇒ 两个 eor 源可同日变化（异或可抵消，故不能只扫单边）",
    note:"两次 eor 的源址由不同标量决定；单腿扫会漏掉「两次都换址」的组合"});
  for(const a of VALS16) for(const b of VALS16)
    L.add(withCv(5,{x11:a,x12:b}),"x11"+hex(a)+"x12"+hex(b)); }
{ const L=layer("K5-STR",{k:5,sweep:"流指针 $29:$2A 低字节 128 值（stream 三格）",
    fixNote:"$2A=$04；s0/s1/s2 固定 ⇒ 只换读址不换读值",
    note:"($29),Y 的 Y∈{0,1,2} ⇒ 一条腿读 ptr+0 与 ptr+1，另一条读 ptr+0 与 ptr+2"});
  rng(128,(v)=>L.add(withCv(5,{p29:v*2,p2a:0x04,flag:FLAG.pat|FLAG.cells|FLAG.stream,
    s0:0x5c,s1:0xa3,s2:0x17}),"p"+hex(v*2))); }
{ const L=layer("K5-SIGN",{k:5,sweep:"v63x（$0063+$11 那格）全 256 值",
    fixNote:"其余九格走反样式；v63y 固定 ⇒ 两次 eor 的结果随 v63x 双射变化，必过正负两侧",
    note:"$AFA7 的 bmi 是 k5 唯一的分支：取跳＝Y 停在 $01（读 ptr+1），落穿＝iny 后 Y=$02"
      +"（读 ptr+2）⇒ 两腿的**读点**不同，缺一条腿就等于没验过一半的读集（G1）"});
  rng(256,(v)=>L.add(withCvSlot(5,{},{v63x:v}),"s"+hex(v))); }
{ const L=layer("K6-X11",{k:6,sweep:"$11 全 256 值",fixNote:"指针=$0400＋反样式索引带",
    note:"sta $43,X 是零页变址 ⇒ 落点只在 $00–$FF 内回绕，永不进 $0100+"});
  rng(256,(v)=>L.add(withCv(6,{x11:v}),"x11"+hex(v))); }
{ const L=layer("K6-STR",{k:6,sweep:"流指针低字节 128 值",fixNote:"Y＝$01 固定",
    note:"写入值＝读到的那一格 ⇒ 本层同时钉读址与写入值"});
  rng(128,(v)=>L.add(withCv(6,{p29:v*2,p2a:0x04,flag:FLAG.pat|FLAG.cells|FLAG.stream,
    s0:0x5c,s1:0xa3,s2:0x17}),"p"+hex(v*2))); }
{ const L=layer("K12-X11",{k:12,sweep:"$11 全 256 值",fixNote:"$0F=$00＋反样式索引带",
    note:"公共尾的 sta $030f,X 用 $11 ⇒ 落点随 $11 扫遍 $030F–$040E"});
  rng(256,(v)=>L.add(withCv(12,{x11:v}),"x11"+hex(v))); }
{ const L=layer("K12-F0F",{k:12,sweep:"$0F 全 256 值",fixNote:"$11=$01",
    note:"写入值只取 $40/$C0 两值，判据＝$0F 的 bit7（G5）"});
  rng(256,(v)=>L.add({f0f:v},"f"+hex(v))); }
{ const L=layer("K13-X11",{k:13,sweep:"$11 全 256 值",fixNote:"$0F=$00＋反样式索引带",
    note:"k13 与 k12 只差那条分支的极性；执行序列都汇到 $B0B3 的公共尾"});
  rng(256,(v)=>L.add(withCv(13,{x11:v}),"x11"+hex(v))); }
{ const L=layer("K13-F0F",{k:13,sweep:"$0F 全 256 值",fixNote:"$11=$01",
    note:"与 K12-F0F 逐点配成镜像：同 $0F 下 k12 取 $40 时 k13 必取 $C0（G5 双向）"});
  rng(256,(v)=>L.add({f0f:v},"f"+hex(v))); }
{ const L=layer("K14-X11",{k:14,sweep:"$11 全 256 值",fixNote:"$12=$02＋反样式索引带",
    note:"Y＝$11 ⇒ 被减数侧、减数侧、以及 $030f,Y 的落点三处一起变"});
  rng(256,(v)=>L.add(withCv(14,{x11:v}),"x11"+hex(v))); }
{ const L=layer("K14-X12",{k:14,sweep:"$12 全 256 值",fixNote:"$11=$01＋反样式索引带",
    note:"X＝$12 只动被减数侧与高位侧"});
  rng(256,(v)=>L.add(withCv(14,{x12:v}),"x12"+hex(v))); }
{ const L=layer("K14-CMP",{k:14,sweep:"低字节对 v77x×v77y（16×16）",
    fixNote:"高位对固定（v80x/v80y 走反样式）⇒ 借位只由低字节比较决定",
    note:"跨槽对照：同一对低字节分别放在 X 侧与 Y 侧，看借位是否翻转（G6 的一维证据）"});
  for(const a of VALS16) for(const b of VALS16)
    L.add(withCvSlot(14,{},{v77x:a,v77y:b}),"lo"+hex(a)+hex(b)); }
{ const L=layer("K14-HI",{k:14,sweep:"高字节对 v80x×v80y（16×16）",
    fixNote:"低字节对固定 ⇒ 低字节不产生借位，高位比较单独裁决",
    note:"补 G6 的第二级：C 出口来自第二条 sbc，不是第一条"});
  for(const a of VALS16) for(const b of VALS16)
    L.add(withCv(14,{},{v80x:a,v80y:b}),"hi"+hex(a)+hex(b)); }
{ const L=layer("K15-X12",{k:15,sweep:"$12 全 256 值",fixNote:"指针=$0400＋反样式索引带",
    note:"lda/sta $43,X 都用 $12 ⇒ 读改写同格；bit7 决定要不要用流里的新值覆盖"});
  rng(256,(v)=>L.add(withCv(15,{x12:v}),"x12"+hex(v))); }
{ const L=layer("K15-STR",{k:15,sweep:"流指针低字节 128 值",
    fixNote:"只在 $43,x 为负时($80–$FF)才读流 ⇒ 本层须与索引带配合才有流证人",
    note:"v43y 走反样式，取与 $80 相交的值域让两条腿都出证人"});
  rng(128,(v)=>L.add(withCv(15,{p29:v*2,p2a:0x04,flag:FLAG.pat|FLAG.cells|FLAG.stream,
    s0:0x5c,s1:0xa3,s2:0x17}),"p"+hex(v*2))); }
{ const L=layer("K16-X12",{k:16,sweep:"$12 全 256 值",fixNote:"反样式索引带",
    note:"sta $030f,X 与 lda $030f,X 同址 ⇒ 读改写，写入值＝读到的＋$80"});
  rng(256,(v)=>L.add(withCv(16,{x12:v}),"x12"+hex(v))); }
{ const L=layer("K16-030F",{k:16,sweep:"v0fx（$030F+$12 那格）全 256 值",
    fixNote:"其余索引带走反样式",
    note:"adc #$80 无进位链 ⇒ 写入值＝(读值+$80)&$FF，读者可独立复算（G4）"});
  rng(256,(v)=>L.add(withCvSlot(16,{},{v0fx:v}),"v"+hex(v))); }
/* ── 别名层：变址回绕/越带，全部带反样式索引带 ───────────────────────────────── */
for(const u of UNITS){ const k=u.k, A=ALIAS[k]||{};
  A.x11=A.x11||[]; A.x12=A.x12||[];      /* 只有一侧有回绕候选的表项（k12/k13 只有 x11）*/
  if(!A.x11.length&&!A.x12.length) continue;
  const L=layer("K"+k+"-ALIAS",{k,sweep:"变址回绕与越带索引值（$43+X 回绕到 $0F/$11/$12/$29/$2A"
      +"；$0063/$0077/$0080+X 够到栈页；$030F+X 够到 $0400+）",
    fixNote:"反样式索引带 ⇒ 别名格的值与窗填充不同，写没写进标量能从输出码看出来",
    note:"只有 $43,x 是零页变址（页内回绕），其余三个数组是绝对变址（可越到栈页）；"
      +"写面只记「变了」的址 ⇒ 必须另有 ea/dv 才能看见「写入值恰好等于旧值」"});
  for(const v of A.x11) L.add(withCv(k,{x11:v}),"a11"+hex(v));
  for(const v of A.x12) L.add(withCv(k,{x12:v}),"a12"+hex(v)); }
/* ── 每员入口 X／入口 Y 无关性层 ──────────────────────────────────────────────
 * 这八员**没有一条指令在装载 X/Y 之前读它们**（每条腿都先 `ldx $11`/`ldx $12`/`ldy $11`）。
 * 工具早期版本把入口 X/Y 写死成 0——那时「入口 X/Y 是死值」是工具的默认值，不是律。
 * 现在把它变成被扫出来的判据（G14），八员全含，表项 0 也算（rts 不读 X/Y）。*/
for(const u of UNITS){ const k=u.k;
  { const L=layer("K"+k+"-X",{k,sweep:"入口 X 全 256 值",
      fixNote:"反样式索引带＋$11=$01 $12=$02 ⇒ 变址落点不随入口 X 变",
      note:"八员的 X 一律先由 ldx $11/$12 覆盖 ⇒ 整码与入口 X 无关（G14）"});
    rng(256,(v)=>L.add(withCv(k,{x:v}),"x"+hex(v))); }
  { const L=layer("K"+k+"-Y",{k,sweep:"入口 Y 全 256 值",
      fixNote:"反样式索引带＋$11=$01 $12=$02",
      note:"k12/k13 的 Y 由 ldy #$40/#$c0 覆盖、k14 的 Y 由 ldy $11 覆盖、k15 的 Y 由 ldy #$01"
        +"覆盖 ⇒ 整码与入口 Y 无关（G14）"});
    rng(256,(v)=>L.add(withCv(k,{y:v}),"y"+hex(v))); } }
/* ── 闸门基座 ───────────────────────────────────────────────────────────────── */
const gateRes=[];
const gate=(name,ok,note,extra)=>gateRes.push(Object.assign({name,ok:!!ok,note},extra||{}));
const Ly=(id)=>LAYERS.find((l)=>l.id===id);
const pt=(L,i)=>L.pts[i].split(":")[0];
const hexAt=(inp,f)=>{ let o=0; for(const [n,w] of INP_FIELDS){ if(n===f)
      return parseInt(inp.substr(o,w),16); o+=w; } throw new Error("无 inp 字段 "+f); };
const cfOff=(f)=>{ const e=CODE_FIELDS.find((x)=>x[0]===f); if(!e)
    throw new Error("无码字段 "+f); return e; };
const fld=(code,f)=>{ const e=cfOff(f); return parseInt(code.substr(e[1],e[2]),16); };
const eaOf=(code,i)=>{ const v=parseInt(code.substr(cfOff("ea"+i)[1],4),16);
  return v===0xffff?null:v; };
/* dv **没有哨兵**：写入值本身就可以是 $FF，用 ff 当「这一路没有存写」的记号会让
 * 「写入 $FF」和「没有存写」在编码上不可分辨（第一版就这样，跑一次就被 G4 的示例
 * 打印炸出来）。「这一路有没有存写」只看 ea 的 ffff——ea 落在 $0000–$07FF 窗口内，
 * 取不到 $FFFF，所以 ea 的哨兵是安全的。*/
const dvOf=(code,i)=>parseInt(code.substr(cfOff("dv"+i)[1],2),16);
const faceOf=(code)=>{ const s=code.substr(cfOff("face")[1]+1,12);
  return [0,1,2].map((i)=>parseInt(s.substr(i*4,4),16)).filter((a)=>a!==0xffff); };
const storesOf=(code)=>{ const out=[]; for(const i of [1,2]){ const e=eaOf(code,i);
  if(e!==null) out.push({ea:e,dv:dvOf(code,i)}); } return out; };
/* 由 inp 独立重放种植现场：G4/G5/G6 用它复算「入口某一格的值」——既不调用 execModel，
 * 也不采信机器读数，所以这三道闸门是**第三条读数**而不是模型的复读。*/
function ctxFrom(inp){ const g=(f)=>hexAt(inp,f); const flag=g("flag");
  return CTX({k:g("k"),a:g("a"),st:g("st"),x:g("x"),y:g("y"),sp:g("sp"),x11:g("x11"),x12:g("x12"),f0f:g("f0f"),
    p29:g("p29"),p2a:g("p2a"),p2b:g("p2b"),p2c:g("p2c"),seed:g("seed"),flag,
    s0:g("s0"),s1:g("s1"),s2:g("s2"),
    cv:[0,1,2,3,4,5,6,7,8,9].map((i)=>g("cv"+i)),
    stk:(flag&FLAG.stk)?[g("stk0"),g("stk1")]:null,
    pg:[g("pg0"),g("pg1"),g("pg2"),g("pg3")]}); }
function plantFrom(inp){ const ram=new Uint8Array(RAM_N); plant(ram,ctxFrom(inp)); return ram; }
const rdF=(r,a)=>{ if(a>=RAM_N) throw new Error("闸门复算读到 RAM 窗外 $"+hex4(a)
    +"（网格现场越界，判据不能替它兜底）"); return r[a]; };
const zp11=(r)=>r[0x11], zp12=(r)=>r[0x12];
const noBorrow16=(r)=>{ const X=zp12(r),Y=zp11(r);
  const a=(rdF(r,(0x0077+X)&0xffff)|rdF(r,(0x0080+X)&0xffff)<<8)>>>0;
  const b=(rdF(r,(0x0077+Y)&0xffff)|rdF(r,(0x0080+Y)&0xffff)<<8)>>>0;
  return a>=b; };                                /* sec 之后 SBC＝无进位减法：≥ 则无借位 */
/* 每员的存写法：整条列表（址＋写入值，按首次出现序）都由 inp 独立算出 */
const LAW={
  0:()=>[],
  5:(r)=>{ const ptr=rdF(r,0x29)|(rdF(r,0x2a)<<8);
    const a=rdF(r,ptr)^rdF(r,(0x0063+zp11(r))&0xffff)^rdF(r,(0x0063+zp12(r))&0xffff);
    const y=1+((a&0x80)?0:1);                   /* bmi 取跳 ⇒ Y 停在 1；落穿 iny ⇒ Y=2 */
    return [{ea:(0x43+zp11(r))&0xff,dv:rdF(r,(ptr+y)&0xffff)}]; },
  6:(r)=>{ const ptr=rdF(r,0x29)|(rdF(r,0x2a)<<8);
    return [{ea:(0x43+zp11(r))&0xff,dv:rdF(r,(ptr+1)&0xffff)}]; },
  12:(r)=>[{ea:(0x030f+zp11(r))&0xffff,
    dv:(rdF(r,0x0f)&0x80)?0xc0:0x40}],
  13:(r)=>[{ea:(0x030f+zp11(r))&0xffff,
    dv:(rdF(r,0x0f)&0x80)?0x40:0xc0}],
  14:(r)=>{ const v=noBorrow16(r)?0xc0:0x40;
    return [{ea:0x2b,dv:v},{ea:(0x030f+zp11(r))&0xffff,dv:v}]; },
  15:(r)=>{ const ea=(0x43+zp12(r))&0xff;
    if(!(rdF(r,ea)&0x80)) return [];            /* bpl 取跳 ⇒ 整条例程一条存写都没有 */
    const ptr=rdF(r,0x29)|(rdF(r,0x2a)<<8);
    return [{ea,dv:rdF(r,(ptr+1)&0xffff)}]; },
  16:(r)=>{ const ea=(0x030f+zp12(r))&0xffff;
    return [{ea,dv:(rdF(r,ea)+0x80)&0xff}]; } };
const eqStores=(a,b)=>a.length===b.length&&a.every((x,i)=>x.ea===b[i].ea&&x.dv===b[i].dv);
/* ══ G0 静态普查 ═══════════════════════════════════════════════════════════ */
{ const shared=[];
  for(let a=0;a<UNITS.length;a++) for(let b=a+1;b<UNITS.length;b++){
    const S=new Set(UNITS[a].pcs);
    const hit=UNITS[b].pcs.filter((p)=>S.has(p));
    if(hit.length) shared.push({pair:[UNITS[a].k,UNITS[b].k],n:hit.length,
      at:hit.map((p)=>hex(p,4))}); }
  const onlyTail=shared.length===1&&shared[0].pair.join(",")==="12,13";
  const lit2={}; let litBad=0;
  for(const u of UNITS){ if(u.rtsOnly) continue; const last=u.pcs[u.pcs.length-1];
    lit2[u.k]=romBuf[16+ADV_SITE[u.k]-1];        /* 第二读数：原缓冲＋偏移 1 */
    if(lit2[u.k]!==ADV_STATIC[u.k]) litBad++; }
  const ent2={}; let entBad=0;
  for(let k=0;k<TBL_N;k++){ const v=romBuf[16+TBL+2*k]|(romBuf[16+TBL+2*k+1]<<8);
    ent2[k]=hex(v,4); if(v!==TBL_ENTRY[k]) entBad++; }
  gate("G0-static-census",onlyTail&&litBad===0&&entBad===0&&UNITS.length===8
      &&UNITS.filter((u)=>u.rtsOnly).map((u)=>u.k).join(",")==="0",
    "静态普查：表 $"+hex(TBL,4)+" "+TBL_N+" 项（双读数失配 "+entBad+"）；无 jsr 的有 "
      +NOJSR.length+" 员＝["+NOJSR+"]，其中运动层写入侧（绝对址只碰 $0063/$0077/$0080/$030F"
      +"）＝本批八员["+PURE+"]，算术/比较族（碰 $041E/$03E7/$0363 或 $4A,x）＝["+ARITHFAM
      +"]留后一批；嵌套派发族＝["+NEST+"]、外呼族＝["+FOREIGN+"]；只有表项 0 以 rts 离开，"
      +"其余 17 员一律 jmp $B139；本批八员节点集两两只在 k12/k13 的公共尾 $B0B3–$B0BB 相交"
      +"（相交组 "+shared.length+"）；adv 字面量＝"+JSON.stringify(ADV_STATIC)
      +"（romBuf 第二读数失配 "+litBad+"）",
    {entries:TBL_ENTRY.map((v)=>hex(v,4)),entriesSecondRead:ent2,write:PURE,arith:ARITHFAM,
     nojsr:NOJSR,nest:NEST,
     foreign:FOREIGN,
     advStatic:Object.keys(ADV_STATIC).map((k)=>"k"+k+"="+(ADV_STATIC[k]===null
       ?"null":hex(ADV_STATIC[k])+"@$"+hex(ADV_SITE[k],4))),shared,nodeCount:UNITS.map((u)=>"k"+u.k+":"+u.pcs.length),
     outOfScope:OUT_OF_SCOPE.length}); }
/* ══ G1 机器覆盖＋分支双边 ═════════════════════════════════════════════════ */
{ const covMiss=[],edgeMiss=[],brs={};
  for(const u of UNITS){ if(MCOV[u.k].size!==u.pcs.length)
      covMiss.push("k"+u.k+":"+MCOV[u.k].size+"/"+u.pcs.length);
    const sites=u.pcs.filter((pc)=>opcMn(PRG[pc]) in BRMN); brs["k"+u.k]=sites.map((p)=>hex(p,4));
    for(const pc of sites){ const e=BREDGE[u.k].get(hex5(pc))||[0,0];
      if(!e[0]||!e[1]) edgeMiss.push(hex5(pc)+" 落穿"+e[0]+"/取跳"+e[1]); } }
  const edgeTot=UNITS.reduce((n,u)=>n+u.pcs.filter((pc)=>opcMn(PRG[pc]) in BRMN).length,0);
  gate("G1-machine-coverage",covMiss.length===0&&edgeMiss.length===0&&gridExec>0,
    "机器覆盖：八员节点表 "+UNITS.reduce((n,u)=>n+u.pcs.length,0)+" 条指令全部被参照机真执行"
      +"（缺 "+(covMiss.length?covMiss.join("、"):"0")+"）；分支站 "+edgeTot+" 个，每个的两条出边"
      +"（取跳／落穿）各有证人（缺 "+(edgeMiss.length?edgeMiss.join("、"):"0")+"）；逐点比对 "
      +gridExec+" 点",
    {covMiss,edgeMiss,branchSites:brs,edgeTotal:edgeTot,points:gridExec}); }
/* ══ G2 逐点机器⟺模型 ══════════════════════════════════════════════════════ */
{ const mismatch=LAYERS.reduce((n,L)=>n+L.bad,0);
  const pathBad=Object.values(PATHBAD).reduce((a,b)=>a+b,0);
  const widthOk=LAYERS.every((L)=>L.codes.every((c)=>c.length===CODE_W));
  gate("G2-machine-vs-model",fails.length===0&&mismatch===0&&pathBad===0&&widthOk&&gridExec>0,
    "逐点机器⟺模型：比对 "+gridExec+" 点、失配 "+mismatch+"；机器节点路径越表 "+pathBad
      +"；码宽逐点互校 "+CODE_W+" 字符＝"+widthOk+"（含 adv／status／sp／xtgt／$29..$2C 读回"
      +"／两对存写 ea+dv／三位写面）；原始存写条数差 "+storeBad+" 点（合并前比，否则 k14 的"
      +"「$2B 写两次」与「写一次」不可分辨）",
    {points:gridExec,mismatch,fails:fails.length,pathBad,widthOk,width:CODE_W,storeBad,
     storeMerge}); }
/* ══ G3 adv⟺ROM 字面量（第三条读数）═══════════════════════════════════════ */
{ const advBad=Object.values(ADVBAD).reduce((a,b)=>a+b,0);
  const wit={}; for(const L of LAYERS) if(L.k!==0) wit["k"+L.k]=(wit["k"+L.k]||0)+L.n;
  const seen=UNITS.filter((u)=>u.k!==0).filter((u)=>(wit["k"+u.k]||0)>0).length;
  const L0=Ly("K0-ADV"); let k0bad=0;
  for(let i=0;i<L0.n;i++) if(fld(L0.mcodes[i],"adv")!==hexAt(pt(L0,i),"a")) k0bad++;
  gate("G3-adv-literal",advBad===0&&seen===UNITS.length-1&&k0bad===0,
    "adv 对 ROM 字面量：k≠0 的每个点出口 adv 必须等于 `jmp $B139` 前那条 lda #imm 的立即数"
      +"（失配 "+advBad+"），七员全部有证人（"+seen+"/7）；表项 0 反过来钉 adv＝入口 A 透传"
      +"（K0-ADV "+L0.n+" 点失配 "+k0bad+"）——这条与机器、模型都无关，直接读 ROM",
    {advBad,advWitnessed:seen+"/7",k0PassThroughBad:k0bad,k0Points:L0.n,
     advBadPer:Object.keys(ADVBAD).map((k)=>"k"+k+"="+ADVBAD[k])}); }
/* ══ G4 存写址与写入值按 inp 独立复算 ══════════════════════════════════════ */
{ let bad=0,n=0; const per={},ex=[];
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ const inp=pt(L,i),code=L.mcodes[i];
    const k=hexAt(inp,"k"); n++;
    const want=LAW[k](plantFrom(inp)); const got=storesOf(code);
    per["k"+k]=(per["k"+k]||0)+(eqStores(got,want)?1:0);
    if(!eqStores(got,want)){ bad++;
      if(ex.length<4) ex.push({inp,want:want.map((x)=>"$"+hex4(x.ea)+"<=$"+hex(x.dv)),
        got:got.map((x)=>"$"+hex4(x.ea)+"<=$"+hex(x.dv))}); } }
  gate("G4-store-law",bad===0&&n===gridExec,
    "存写独立复算：全部 "+n+" 点的**整条存写列表**（址序列＋写入值序列，含「一条都没有」）"
      +"由 inp 重放的种植现场按各员公式算出，与机器记录的 ea/dv 全等，失配 "+bad
      +"；这条不经过模型，写错的址或值会被直接抓到（例：$43,x 当绝对变址、$030F,x 当零页变址"
      +"、k5 的 Y 取错腿、k15 非负腿误记一条存写）",
    {points:n,bad,perUnit:per,ex}); }
/* ══ G5 k12/k13 的符号写入值律（含两员互为镜像）═══════════════════════════ */
{ let bad=0,n=0; const seenV={};
  for(const L of LAYERS) if(L.k===12||L.k===13) for(let i=0;i<L.n;i++){
    const inp=pt(L,i),code=L.mcodes[i],k=hexAt(inp,"k");
    const st=storesOf(code); n++;
    const r=plantFrom(inp), hi=(rdF(r,0x0f)&0x80)!==0;
    const want=k===12?(hi?0xc0:0x40):(hi?0x40:0xc0);
    if(st.length!==1||st[0].dv!==want) bad++;
    else seenV["k"+k+":"+(st[0].dv===0xc0?"C0":"40")]=(seenV["k"+k+":"+(st[0].dv===0xc0?"C0":"40")]||0)+1; }
  const A=Ly("K12-F0F"),B=Ly("K13-F0F"); let mir=0,mirBad=0,pairs=0;
  for(let i=0;i<A.n;i++){ const a=fld(A.mcodes[i],"dv1"),b=fld(B.mcodes[i],"dv1");
    if(hexAt(pt(A,i),"f0f")!==hexAt(pt(B,i),"f0f")) throw new Error("K12/K13-F0F 未逐点对齐");
    pairs++; if(((a^b)&0x80)!==0&&a!==b&&[0x40,0xc0].includes(a)&&[0x40,0xc0].includes(b)) mir++;
    else mirBad++; }
  const four=["k12:C0","k12:40","k13:C0","k13:40"].filter((x)=>seenV[x]>0).length;
  gate("G5-sign-value",bad===0&&mirBad===0&&pairs===256&&four===4,
    "符号写入值：$030F,x 只可能被写成 $40 或 $C0，取值＝$0F 的 bit7（k12 正腿 $40／负腿 $C0，"
      +"k13 相反）——判定 "+n+" 点失配 "+bad+"，四种组合各有证人（"+four+"/4）；同 $0F 下 "
      +"K12-F0F 与 K13-F0F 逐点互为镜像 "+mir+"/"+pairs+"，反例 "+mirBad
      +"（idiom 名 facing_store_pos／facing_store_neg 到这一层才是机器事实，语义仍不命名）",
    {points:n,bad,mirrorOk:mir,mirrorPairs:pairs,mirrorBad:mirBad,legs:seenV}); }
/* ══ G6 k14 的 16 位借位律（含 $2B 读回恒等）══════════════════════════════ */
{ let bad=0,n=0,legHi=0,legLo=0,idBad=0,cBad=0;
  for(const L of LAYERS) if(L.k===14) for(let i=0;i<L.n;i++){
    const inp=pt(L,i),code=L.mcodes[i]; n++;
    const r=plantFrom(inp), nb=noBorrow16(r); const want=nb?0xc0:0x40;
    if(nb) legHi++; else legLo++;
    const st=storesOf(code);
    if(st.length!==2||st[0].dv!==want||st[1].dv!==want) bad++;
    if(fld(code,"p2b")!==want) idBad++;         /* $B0E4 的 lda $2b 读回＝刚写进去的那格 */
    if((fld(code,"status")&1)!==(nb?1:0)) cBad++;
  }
  gate("G6-borrow-law",bad===0&&idBad===0&&cBad===0&&legHi>0&&legLo>0,
    "k14 借位律：$2B 写入值与 $030F,Y 写入值都等于「$0080:$0077 的 X 侧 − 同构 Y 侧」这条"
      +" 16 位无进位减法（sec 之后两条 sbc）的无借位标志：无借位→$C0、有借位→$40；判定 "
      +n+" 点，失配 "+bad+"，$2B 读回恒等失配 "+idBad+"，出口 C 失配 "+cBad
      +"；借位/无借位两腿证人 "+legLo+"/"+legHi+"（bcc 的 C=0 才跳过 $C0 写入，方向由机器裁决）",
    {points:n,bad,readBackBad:idBad,exitCarryBad:cBad,legBorrow:legLo,legNoBorrow:legHi}); }
/* ══ G7 入口 A 无关性（k0 反过来是透传）═══════════════════════════════════ */
{ let bad=0,n=0; const per={};
  for(const L of LAYERS) if(L.id.endsWith("-ADV")&&L.k!==0){
    n+=L.n; per["k"+L.k]=L.kindN; if(L.kindN!==1) bad+=L.n; }
  const L0=Ly("K0-ADV"); let k0bad=0;
  for(let i=0;i<L0.n;i++){ const inp=pt(L0,i);
    if(fld(L0.mcodes[i],"adv")!==hexAt(inp,"a")) k0bad++; }
  gate("G7-entry-a-irrelevant",bad===0&&k0bad===0&&n===256*(UNITS.length-1),
    "入口 A 无关性：七员各扫满 256 个入口 A，输出码只剩 1 种（每员种类数 "
      +JSON.stringify(per)+"），判定 "+n+" 点反例 "+bad+"；表项 0 相反——它只有 rts，adv 必须"
      +"逐点等于入口 A（"+L0.n+" 点反例 "+k0bad+"），所以「adv 与入口 A 无关」这条对表项 0 "
      +"**不成立**，两件事不能混着写",
    {points:n,bad,perUnit:per,k0Points:L0.n,k0Bad:k0bad}); }
/* ══ G8 读集闭合（垃圾窗逐点重掷，输出不变）═══════════════════════════════ */
{ const per={}; let bad=0;
  for(const L of LAYERS) if(L.id.endsWith("-JUNK")){ per["k"+L.k]=L.kindN;
    if(L.kindN!==1) bad++; }
  gate("G8-read-set-closure",bad===0&&Object.keys(per).length===UNITS.length,
    "读集闭合：八员的 JUNK 层各 128 份垃圾窗（种子逐点变）+ 十个索引格／三格流字节／两格"
      +"栈字节全部显式给出 ⇒ 若读集声明有遗漏，某些字节会漏进输出；实测每员输出码只剩 1 种"
      +"（"+JSON.stringify(per)+"），不合的 "+bad+" 员",
    {perUnit:per,badUnits:bad,seedsPer:128}); }
/* ══ G9 栈：sp 无关性 与 k0 的弹栈律 ══════════════════════════════════════ */
{ let bad=0,n=0,spPassBad=0; const per={};
  for(const L of LAYERS) if(L.id.endsWith("-STACK")&&L.k!==0){
    per["k"+L.k]=L.kindN; n+=L.n; if(L.kindN!==1) bad++;
    for(let i=0;i<L.n;i++) if(fld(L.mcodes[i],"sp")!==hexAt(pt(L,i),"sp")) spPassBad++; }
  const L0=Ly("K0-STACK"), P0=Ly("K0-PAIRS"); let popBad=0,spBad=0,popOk=0,wrap=0;
  for(const L of [L0,P0]) for(let i=0;i<L.n;i++){ const inp=pt(L,i),code=L.mcodes[i];
    const r=plantFrom(inp), sp=hexAt(inp,"sp");
    const popped=(r[0x0100+((sp+1)&0xff)]|(r[0x0100+((sp+2)&0xff)]<<8))>>>0;
    if(fld(code,"xtgt")!==((popped+1)&0xffff)) popBad++; else popOk++;
    if(fld(code,"sp")!==((sp+2)&0xff)) spBad++;
    if(((popped+1)&0xffff)<popped) wrap++; }
  gate("G9-stack",bad===0&&popBad===0&&spBad===0&&spPassBad===0,
    "栈：七员的 STACK 层各 256 个 sp，**投影掉 sp 字段后**输出码只剩 1 种（"
      +JSON.stringify(per)+"，反例 "+bad+"），且出口 sp 逐点等于入口 sp（不压不弹，反例 "
      +spPassBad+"）——这条只在**读址不触栈页**的定义域内成立，x≥$89 的部分由 ALIAS 层单独扫；"
      +"表项 0 反过来逐点钉「出口＝弹出＋1、sp+2」，K0-STACK "+L0.n+" 点＋K0-PAIRS "+P0.n
      +" 点，弹出失配 "+popBad+"、sp 失配 "+spBad+"，其中 $FFFF→$0000 回绕证人 "+wrap+" 点",
    {spPoints:n,spBad:bad,perUnit:per,spPassthroughBad:spPassBad,
     k0PopBad:popBad,k0SpBad:spBad,k0Judged:popOk,wrap}); }
/* ══ G10 标志透传律 ═══════════════════════════════════════════════════════ */
{ const NOARITH=[5,6,12,13,15];
  let otherBad=0,n=0,cvBad=0,cvN=0; const perOther={},perCv={};
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ const inp=pt(L,i),code=L.mcodes[i];
    const st=hexAt(inp,"st"), out=fld(code,"status"); n++;
    if((out&0x3c)!==(st&0x3c)){ otherBad++; perOther["k"+hexAt(inp,"k")]=(perOther["k"+hexAt(inp,"k")]||0)+1; }
    if(NOARITH.includes(hexAt(inp,"k"))){ cvN++;
      if((out&1)!==(st&1)||(out&0x40)!==(st&0x40)){ cvBad++;
        perCv["k"+hexAt(inp,"k")]=(perCv["k"+hexAt(inp,"k")]||0)+1; } } }
  gate("G10-flag-passthrough",otherBad===0&&cvBad===0&&n===gridExec,
    "标志透传：全部 "+n+" 点出口 status 的 I/D/B/U（&$3C）逐点等于入口（反例 "+otherBad+"）；"
      +"不含 ADC/SBC/SEC/CLC 的五员（k5/k6/k12/k13/k15）连 C 与 V 也必须原样出来（判定 "
      +cvN+" 点反例 "+cvBad+"）——k14/k16 恰好是那两条算术指令的持有者，C/V 由它们重算，"
      +"所以这条律的适用范围必须写清（k14 的出口 C 由 G6 单独钉）",
    {points:n,otherBad,otherPer:perOther,cvPoints:cvN,cvBad,cvPer:perCv}); }
/* ══ G11 别名证人 ═════════════════════════════════════════════════════════ */
{ /* 「写回标量格自己」只可能落在**这五个标量格**上。第一版按 ea≤$2C 认，于是把 k14 合法
   * 写 $2B 的 2,256 个点全算成别名证人——别名律的证人计数被无关点淹没，看着热闹其实空转。*/
  const SCALAR_CELLS=[0x0f,0x11,0x12,0x29,0x2a];
  const zpW={},hiW={},stackRead={};
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ const code=L.mcodes[i],k=hexAt(pt(L,i),"k");
    for(const st of storesOf(code)){ if(SCALAR_CELLS.includes(st.ea)) zpW["k"+k]=(zpW["k"+k]||0)+1;
      if(st.ea>=0x400) hiW["k"+k]=(hiW["k"+k]||0)+1; } }
  for(const k of ALIAS_ZP_KEYS) if(!zpW["k"+k]) zpW["k"+k]=0;
  const zpNeed=[5,6,15],hiNeed=[12,13,14,16];
  const missZp=zpNeed.filter((k)=>!(zpW["k"+k]>0)),missHi=hiNeed.filter((k)=>!(hiW["k"+k]>0));
  gate("G11-alias-witness",missZp.length===0&&missHi.length===0&&storeMerge>0,
    "别名证人：$43,x 是零页变址 ⇒ 候选索引 "+ALIAS_ZP.map((x)=>"$"+hex(x)+"→$"+hex((0x43+x)&0xff)).join(" ")
      +"（zp 写回标量格的点数 "+JSON.stringify(zpW)+"，只认 $0F/$11/$12/$29/$2A 这五个标量格，"
      +"k14 合法写 $2B 不算别名）；$030F,x 是绝对变址 ⇒ x≥$F1 时越到 "
      +"$0400+（hi 写证人 "+JSON.stringify(hiW)+"）；同址重复写被合并的点数 "+storeMerge
      +"（k14 的 $2B 双写）。缺证人：zp "+(missZp.join(",")||"无")+"／hi "+(missHi.join(",")||"无"),
    {zpWriters:zpW,hiWriters:hiW,missZp,missHi,storeMerge}); }
/* ══ G12 表项⇒入口（静态表 vs 机器实际首指令）════════════════════════════ */
{ const per={}; let bad=0,n=0;
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ const k=hexAt(pt(L,i),"k");
    const entry=romBuf[16+TBL+2*k]|(romBuf[16+TBL+2*k+1]<<8);   /* 独立再读一次表 */
    const want=NODEIDX[k].get(entry);
    n++; if(want===undefined||L.paths[i][0]!==want.toString(16)) bad++;
    per["k"+k]="节点"+want+"＝$"+hex(entry,4); }
  gate("G12-entry-node",bad===0&&n===gridExec,
    "表项⇒入口：全部 "+n+" 点机器实际执行的**第一条**指令都等于 $"+hex(TBL,4)+"+"+(2)+"k 读出的"
      +"入口（双读数：表从 romBuf 原缓冲再解一次，机器侧看节点路径首字符），反例 "+bad+"；"
      +"逐员映射 "+JSON.stringify(per),
    {points:n,bad,perUnit:per}); }
/* ══ G13 写面闭合 ═════════════════════════════════════════════════════════ */
{ let orphan=0,n=0; const per={};
  for(const L of LAYERS) for(let i=0;i<L.n;i++){ const code=L.mcodes[i]; n++;
    const ea=new Set(storesOf(code).map((x)=>x.ea));
    for(const a of faceOf(code)) if(!ea.has(a)){ orphan++;
      per["k"+hexAt(pt(L,i),"k")]=(per["k"+hexAt(pt(L,i),"k")]||0)+1; } }
  gate("G13-write-face",orphan===0&&faceBad===0&&n===gridExec,
    "写面闭合：参照机在 $0000–$07FF 窗内 diff 出来的每一个变化址都必须有对应的存写指令"
      +"解释（无主写点 "+orphan+"，窗外写点 "+faceBad+"，判定 "+n+" 点）——写面是「变了」的址"
      +"，存写是「写了」的址，两个口径独立算再对齐，反过来说「写入值恰好等于旧值」只能靠"
      +" ea/dv 看见（storeMerge="+storeMerge+" 点存在同址重复写）",
    {points:n,orphan,orphanPer:per,faceBad}); }
/* ══ G14 入口 X/Y 无关性 ═══════════════════════════════════════════════════ */
{ let bad=0,n=0; const perX={},perY={},sizeMiss=[];
  for(const u of UNITS){ const LX=Ly("K"+u.k+"-X"),LY2=Ly("K"+u.k+"-Y");
    if(!LX||!LY2) throw new Error("缺表项 "+u.k+" 的入口 X/Y 层（判据不能空转）");
    n+=LX.n+LY2.n; perX["k"+u.k]=LX.kindN; perY["k"+u.k]=LY2.kindN;
    if(LX.kindN!==1) bad+=LX.n;
    if(LY2.kindN!==1) bad+=LY2.n;
    if(LX.n!==256||LY2.n!==256) sizeMiss.push("k"+u.k+":"+LX.n+"/"+LY2.n); }
  /* 判据不是按构造恒真：每层真的换了 256 次入口寄存器（inp 的 x/y 字段逐点变），
   * 若有一条腿在装载前读了 X 或 Y，输出码必然分裂成多种。反证由 sizeMiss 与
   * inp 字段逐点互校（下面这段就是互校，不是装饰）。*/
  let inpVarBad=0;
  for(const u of UNITS){ for(const suf of ["-X","-Y"]){ const L=Ly("K"+u.k+suf);
    const fldn=suf==="-X"?"x":"y"; const seen=new Set();
    for(let i=0;i<L.n;i++){ const v=hexAt(pt(L,i),fldn); seen.add(v);
      const want=suf==="-X"?i:i; if(v!==want) inpVarBad++; }
    if(seen.size!==256) throw new Error(L.id+" 的入口"+fldn.toUpperCase()+" 没扫满 256 个值"); } }
  gate("G14-entry-xy-irrelevant",bad===0&&sizeMiss.length===0&&inpVarBad===0
      &&n===512*UNITS.length,
    "入口 X/Y 无关性：八员各扫满 256 个入口 X 与 256 个入口 Y（共 "+n+" 点，输入侧取值逐点"
      +"互校失配 "+inpVarBad+"），输出码每层只剩 1 种（X 侧 "+JSON.stringify(perX)+"／Y 侧 "
      +JSON.stringify(perY)+"，反例 "+bad+"）；八员**全部**如此，含表项 0（rts 不读 X/Y）"
      +"——每条腿都在用变址之前先 ldx/ldy $11 或 $12，入口寄存器根本没人读。注意这条是"
      +"被扫出来的律：工具第一版把 X/Y 写死 0，那时它是工具默认值而非结论（证据 §自我纠错）",
    {points:n,bad,perX,perY,sizeMiss,inpVarBad}); }
let GRID_GATES=null;
GRID_GATES={names:gateRes.map((g)=>g.name),pass:gateRes.filter((g)=>g.ok).length,
  fail:gateRes.filter((g)=>!g.ok).length,rows:gateRes.slice()};
/* ══ 实战带（live）：把采集器记下的真实现场重种回参照机与模型 ═════════════════
 * 采集器 tools/rowhandler.js 只记现场不复算；本段把现场**重种**成一份内存，喂给
 * 参照机与模型各跑一次，再与该站自己记的出口读数对齐。三层判据：
 *   ① 机器 ⇄ 模型：同一份重种现场，两条实现必须给同一条码（mcode/code）；
 *   ② 模型 ⇄ 观测：出口 adv／xtgt／status／sp／$29..$2C ＋行首字节对上现场读数；
 *   ③ 预测存写 ⇄ 观测写面：模型声明的 (址,值) 与现场 diff 出的 (址,旧值,新值) 是
 *      两个独立口径——「写入值恰好等于旧值」不会出现在差集里，只能靠声明看见。
 * 跨通道另挂第十通道 dd2-advtail-live/v1 的 hop 行：入口侧按 (帧,目的址) 桶配对，
 * 出口侧按「本站的 jmp $B139 站点 ＋ 那一跳入口的 A」配对。*/
const AT=arg("--at",path.join(W,"tapes/dd2_advtail_live_v1.jsonl"));
const TAPE_ALIAS={tape_advL4:"at_advl4",tape_play_l12:"at_p12",tape_2p:"at_2p"};
/* 有效址：$43,x 是零页变址（页内回绕），其余四组是绝对变址（16 位址）。
 * 采集器按有效址读字节，网格必须按**同一套址**种植，否则两侧各算一套。*/
const cvEff=(c,slot)=>{ const i=(slot[2]===11?c.x11:c.x12)&0xff;
  return slot[1]===0x0043?((slot[1]+i)&0xff):((slot[1]+i)&0xffff); };
function live(){
  const S={site:0,judged:0,skipInt:0,skipDec:0,skipCont:0,skipMid:0,skipConflict:0,
    cvAddrBad:0,cvEffNe16:0,stackPage:0,mmBad:0,k0InWindow:0,advBad:0,xtgtBad:0,stBad:0,spBad:0,ptrBad:0,
    attrJudged:0,attrBad:0,headJudged:0,headBad:0,headSkipRam:0,faceSites:0,faceUnexplained:0,
    faceValBad:0,facePreBad:0,storeUnobserved:0,storeOut:0,mergeLive:0,sameEscape:0,
    faceMmBad:0,perK:{},tapes:[],
    xEntries:0,xHopRows:0,xHopBuckets:0,xHopSame:0,xHopWin:0,xHopViol:0,xHopViolEx:[],
    xStation:0,xStationBad:0,xStationMiss:0,xNoHopEntries:0,xNoHopJsr:0};
  const rows=[];
  const atRows=fs.readFileSync(AT,"utf8").split("\n").filter((l)=>l.trim())
    .map((l)=>JSON.parse(l));
  const atHead=atRows.find((r)=>r.t==="head");
  if(!atHead||atHead.schema!=="dd2-advtail-live/v1")
    throw new Error("跨通道输入不是 dd2-advtail-live/v1："+String(atHead&&atHead.schema));
  const HOP={}; for(const r of atRows) if(r.t==="hop")(HOP[r.tape]=HOP[r.tape]||[]).push(r);
  LIVE_RUN=true;
  for(const f of LIVE){
    const recs=fs.readFileSync(f,"utf8").split("\n").filter((l)=>l.trim())
      .map((l)=>JSON.parse(l));
    const meta=recs[0];
    if(meta.t!=="meta"||meta.schema!=="dd2-rowhandler-live-src/v1")
      throw new Error("采集器第一行必须是 meta（tape/frames/win/八员入口/十格名）："+f);
    if(meta.cvSlots.join(",")!==CV_SLOTS.map((s)=>s[0]).join(","))
      throw new Error("采集器与网格的十格顺序/命名不符："+meta.cvSlots.join(","));
    for(const en of meta.entries)
      if(hex4(TBL_ENTRY[en.k])!==en.entry)
        throw new Error("采集器表项 "+en.k+" 入口 $"+en.entry
          +" ≠ ROM 表项 $"+hex4(TBL_ENTRY[en.k])+"（两侧读的必须同一张表）");
    const name=meta.tape,atName=TAPE_ALIAS[name];
    if(!atName||!HOP[atName]) throw new Error("跨通道缺 tape "+String(name)+" 的 hop 行");
    const hops=HOP[atName];
    const E=new Map(),XS=[],JSRF=[];
    for(const r of recs.slice(1)){ if(r.t==="E")E.set(r.s,r);
      else if(r.t==="X")XS.push(r);
      else if(r.t==="D"&&r.fromOk==="jsr")JSRF.push(r.f); }
    const sum={name,at:atName,frames:meta.frames,win:meta.win,E:E.size,X:XS.length,
      judged:0,skipInt:0,skipDec:0,skipCont:0,skipMid:0,skipConflict:0,mmBad:0,
      intStations:XS.filter((r)=>r.int>0).length,
      advSeen:{},headSeen:{},xEntries:E.size,
      xHopRows:hops.filter((h)=>TBL_ENTRY.some((a)=>hex4(a)===h.obs.disp)).length};
    S.xEntries+=E.size; S.xHopRows+=sum.xHopRows;
    /* 只数本批八员：其余表项（算术族/嵌套族/外呼族）的 hop 不属本通道，计入会让
     * 桶数虚增（第一版就是拿全 18 项建桶，160 个桶里大半是别员的派发）。*/
    const EFAM={}; UNITS.forEach((u)=>{ EFAM[hex4(u.entry)]=u.k; });
    const ef={},hf={};
    for(const e of E.values()){ const key=e.f+"|"+e.k; ef[key]=(ef[key]||0)+1; }
    for(const h of hops){ const k=EFAM[h.obs.disp]; if(k===undefined) continue;
      const key=h.frame+"|"+k; hf[key]=(hf[key]||0)+1; }
    const jf={}; for(const fr of JSRF) jf[fr]=(jf[fr]||0)+1;
    sum.xHopRows=Object.keys(hf).reduce((n,key)=>n+hf[key],0);
    for(const r of XS){
      const e=E.get(r.es); if(!e) throw new Error("X 站找不到配对 E 站：es="+r.es+" k="+r.k);
      if(e.k!==r.k) throw new Error("E/X 表项号不符 es="+r.es);
      S.site++;
      if(e.k===0&&r.xtgtInFam) S.k0InWindow++;
      const per=S.perK[e.k]=S.perK[e.k]||{E:0,judged:0,skip:{},adv:{},xtgt:{}};
      per.E++;
      const skip=(why)=>{ S["skip"+why]++; sum["skip"+why]++;
        per.skip[why]=(per.skip[why]||0)+1; };
      if(r.int>0){ skip("Int"); continue; }
      if((e.st&0x08)!==0){ skip("Dec"); continue; }
      if(e.saddr>=RAM_N&&e.saddr<0x8000){ skip("Mid"); continue; }
      const c=CTX({k:e.k,a:e.a,st:e.st,x:e.x,y:e.y,sp:e.sp,x11:e.x11,x12:e.x12,f0f:e.f0f,
        p29:e.p29,p2a:e.p2a,p2b:e.p2b,p2c:e.p2c,seed:SEED0,
        flag:FLAG.pat|FLAG.cells|(e.saddr<RAM_N?FLAG.stream:0)|(e.k===0?FLAG.stk:0),
        s0:e.s0,s1:e.s1,s2:e.s2,cv:e.cv.slice(),
        cvAt:CV_SLOTS.map((sl)=>cvEff(e,sl)),
        stk:e.k===0?[e.stkLo,e.stkHi]:null,pg:e.pg.slice()});
      CV_SLOTS.forEach((sl,i)=>{ if(hex4(cvEff(c,sl))!==e.cvAddr[i]) S.cvAddrBad++;
        if(cvEff(c,sl)!==cvAddr(c,sl)) S.cvEffNe16++; });
      if(e.x11>=0x89||e.x12>=0x89) S.stackPage++;
      { const seen=new Map(); let cf=0;
        const put=(a,v)=>{ if(a===undefined||a>=0x10000) return;
          if(seen.has(a)&&seen.get(a)!==v) cf++; else seen.set(a,v); };
        put(0x11,e.x11);put(0x12,e.x12);put(0x0f,e.f0f);put(0x29,e.p29);put(0x2a,e.p2a);
        put(0x2b,e.p2b);put(0x2c,e.p2c);
        CV_SLOTS.forEach((sl,i)=>put(cvEff(c,sl),e.cv[i]&0xff));
        if(e.saddr<RAM_N){ put(e.saddr,e.s0);put((e.saddr+1)&0xffff,e.s1);
          put((e.saddr+2)&0xffff,e.s2); }
        if(e.k===0){ put(0x0100+((e.sp+1)&0xff),e.stkLo);
          put(0x0100+((e.sp+2)&0xff),e.stkHi); }
        if(cf){ skip("Conflict"); continue; } }
      const ramX=Uint8Array.from(new Uint8Array(RAM_N)); plant(ramX,c);
      const sm=storeMerge; const res=one(c,{spanStop:e.k===0});
      storeMerge=sm;                       /* live 站点不污染网格侧的合并计数 */
      S.judged++; sum.judged++;
      const md=res.md,mm=res.mm;
      if(res.bad.length){ S.mmBad++; sum.mmBad++; }
      S.attrJudged++; if(e.head!==e.k) S.attrBad++;
      if(md.adv!==r.x_adv) S.advBad++;
      if(md.xtgt!==r.xtgt) S.xtgtBad++;
      if((md.status&0xff)!==r.x_st) S.stBad++;
      if((md.sp&0xff)!==r.x_sp) S.spBad++;
      if(md.p29!==r.x_p29||md.p2a!==r.x_p2a||md.p2b!==r.x_p2b||md.p2c!==r.x_p2c){ S.ptrBad++; }
      if(e.saddr>=0x8000){ S.headJudged++;      /* 卡带窗：行首字节是被预测量 */
        if(PRG[pgOf(c.pg,e.saddr)]!==e.head) S.headBad++; }
      else S.headSkipRam++;                     /* RAM 窗：它是种植输入，没有预测力 */
      const pred=new Map(); let rawStores=0;
      for(const st of md.stores){ rawStores++;
        if(st.ea>=RAM_N){ S.storeOut++; continue; }
        pred.set(st.ea,st.dv); }
      if(pred.size!==rawStores) S.mergeLive++;
      const faceHas=new Set(r.face.map((x)=>x[0]));
      for(const [a,pre,post] of r.face){
        if(!pred.has(a)){ S.faceUnexplained++; continue; }
        if(pred.get(a)!==post) S.faceValBad++;
        if(ramX[a]!==pre) S.facePreBad++; }
      let sameEscape=0;
      for(const [a,dv] of pred) if(!faceHas.has(a)){
        if(ramX[a]!==dv) S.storeUnobserved++; else sameEscape++; }
      S.sameEscape+=sameEscape;
      /* 参照机侧的写面（在重种现场上 diff 出来的）与现场 diff 出的写面也必须同一套址 */
      const mmFace=mm.wface.slice().sort((a,b)=>a-b);
      if(mmFace.join(",")!==r.face.map((x)=>x[0]).sort((a,b)=>a-b).join(",")) S.faceMmBad++;
      if(r.face.length) S.faceSites++;
      sum.advSeen[hex(r.x_adv)]=(sum.advSeen[hex(r.x_adv)]||0)+1;
      sum.headSeen[e.head]=(sum.headSeen[e.head]||0)+1;
      per.judged++; per.adv[hex(r.x_adv)]=(per.adv[hex(r.x_adv)]||0)+1;
      per.xtgt[hex4(r.xtgt)]=(per.xtgt[hex4(r.xtgt)]||0)+1;
      rows.push(Object.assign({t:"site",tape:name,frame:e.f,seq:r.s,es:r.es,k:e.k,
        entry:hex4(TBL_ENTRY[e.k]),xsite:r.xsite||("rts@k0"),int:r.int||0},
        {inp:inpOf(c),code:res.code,mcode:res.mcode,
         obs:{adv:r.x_adv,xtgt:hex4(r.xtgt),st:hex(r.x_st),sp:hex(r.x_sp),p29:r.x_p29,
           p2a:r.x_p2a,p2b:r.x_p2b,p2c:r.x_p2c,head:e.head,saddr:hex4(e.saddr),
           pg:e.pg.join(","),face:r.face.length,stores:pred.size}}));
    }
    for(const key of new Set([...Object.keys(ef),...Object.keys(hf)])){
      const want=ef[key]||0,have=hf[key]||0; S.xHopBuckets++;
      if(have>=want){ S.xHopSame++; continue; }
      const parts=key.split("|"),fr=parseInt(parts[0],10),kk=parts[1];
      const hn=[-1,0,1].reduce((n,d)=>n+(hf[(fr+d)+"|"+kk]||0),0);
      const jn=[-1,0,1].reduce((n,d)=>n+(jf[fr+d]||0),0);
      if(want<=hn+jn){ S.xHopWin++; S.xNoHopEntries+=want-have; S.xNoHopJsr+=want-have; }
      else { S.xHopViol++;
        if(S.xHopViolEx.length<4) S.xHopViolEx.push({name,key,want,have,hn,jn}); } }
    /* 跨通道②：出口侧。本站的 `jmp $B139` 出口站必须出现在 hop 流里，且那一跳入口的
     * A 等于本站出口的 adv——adv 至此有**四条**独立读数：静态字面量、参照机、模型、
     * 另一台采集器在另一个进程里的读数。*/
    for(const r of XS){ if(r.k===0) continue;
      const site="ph$0"+r.exit;
      const cand=hops.filter((h)=>h.frame===r.f||h.frame===r.f+1).filter((h)=>h.site===site);
      S.xStation++;
      if(!cand.length){ S.xStationMiss++; continue; }
      if(!cand.some((h)=>h.obs.A===r.x_adv)) S.xStationBad++; }
    S.tapes.push(sum); }
  LIVE_RUN=false;
  gate("G15-live-machine-vs-model",S.mmBad===0&&S.judged>0,
    "实战现场重种后喂参照机与模型：判定 "+S.judged+" 站（中断站内不计 "+S.skipInt
    +"、入口 D=1 不判定 "+S.skipDec+"、表项 0 弹回窗口内的 "+S.k0InWindow
    +" 站改按「本员节点集」停表后一并判定"
    +"、($29) 落 $0800–$7FFF 不计 "+S.skipMid+"、同址声明冲突不计 "+S.skipConflict
    +"），机器⇄模型失配 "+S.mmBad+"；采集器与网格的十格有效址互校失配 "+S.cvAddrBad
    +"（零页回绕使有效址≠16 位址的格数 "+S.cvEffNe16+"）",
    {sites:S.site,judged:S.judged,bad:S.mmBad,skipInt:S.skipInt,skipDec:S.skipDec,
     skipCont:S.skipCont,k0InWindow:S.k0InWindow,skipMid:S.skipMid,
     skipConflict:S.skipConflict,
     cvAddrBad:S.cvAddrBad,cvEffNe16:S.cvEffNe16,stackPage:S.stackPage});
  gate("G16-live-observed",S.advBad===0&&S.xtgtBad===0&&S.stBad===0&&S.spBad===0
      &&S.ptrBad===0&&S.attrBad===0&&S.attrJudged>0,
    "模型 ⇄ 现场观测：adv "+S.advBad+"／xtgt "+S.xtgtBad+"／status "+S.stBad+"／sp "+S.spBad
    +"／$29..$2C "+S.ptrBad+"（判定 "+S.judged+" 站）；归属另有一条独立读数——入口现场从"
    +"($29),0 现读的行首字节 head 与挂钩所属表项相符 "+S.attrJudged+"/"+S.attrJudged
    +"（不符 "+S.attrBad+"）",
    {advBad:S.advBad,xtgtBad:S.xtgtBad,stBad:S.stBad,spBad:S.spBad,ptrBad:S.ptrBad,
     attrJudged:S.attrJudged,attrBad:S.attrBad});
  gate("G17-live-write-face",S.faceUnexplained===0&&S.faceValBad===0&&S.facePreBad===0
      &&S.storeUnobserved===0&&S.storeOut===0&&S.faceSites>0&&S.faceMmBad===0,
    "预测存写 ⇄ 观测写面（两个独立口径对齐，判定 "+S.judged+" 站，其中写面非空 "
    +S.faceSites+" 站）：现场 diff 出的变化址里没有存写解释的＝"+S.faceUnexplained
    +"；有存写但新值不符＝"+S.faceValBad+"；重种现场的旧值与原机不符＝"+S.facePreBad
    +"（这条同时是「照现场重种一份内存」合法性的判据）；模型声明了存写但差集里没有 ⇒ "
    +"必须能由「写入值恰好等于旧值」解释，解释不了的＝"+S.storeUnobserved
    +"；存写越出 RAM 窗＝"+S.storeOut+"；同址重复写在 live 侧出现 "+S.mergeLive+" 站",
    +"；参照机在重种现场上 diff 出的写面与现场 diff 出的写面不同一套址的站＝"+S.faceMmBad
    +"；「写入值恰好等于旧值」这条豁免真正被用到的次数＝"+S.sameEscape
    +"（用得越多，说明差集口径对这一族的判别力越弱，必须写出来而不是藏进零反例）",
    {faceSites:S.faceSites,faceUnexplained:S.faceUnexplained,faceValBad:S.faceValBad,
     facePreBad:S.facePreBad,storeUnobserved:S.storeUnobserved,storeOut:S.storeOut,
     mergeLive:S.mergeLive,sameEscape:S.sameEscape,faceMmBad:S.faceMmBad});
  gate("G18-live-head-cartridge",S.headBad===0&&S.headJudged>0,
    "行首字节由卡带现读：三带的 ($29) 全部落在 $8000+ ⇒ 行首字节在实战侧**不是种植输入**"
    +"，模型按现场 pg 映射从 PRG 视口读出来与采集器读数对拍，判定 "+S.headJudged
    +" 站、不符 "+S.headBad+"；($29) 落 RAM 窗的站点没有（"+S.headSkipRam
    +"）⇒ RAM 流格种植路径在实战带无证人（只登记，不宣称验过）",
    {headJudged:S.headJudged,headBad:S.headBad,headSkipRam:S.headSkipRam});
  gate("G19-live-per-unit-coverage",S.judged>0&&Object.keys(S.perK).length>0,
    "逐员判定数（零计数＝本带没有那种现场，不是采集失效；上游 [E] 计数见采集器 [Q1]）＝"
    +JSON.stringify(Object.keys(S.perK).sort((a,b)=>a-b).reduce((o,k)=>{
      o["k"+k]={E:S.perK[k].E,judged:S.perK[k].judged,skip:S.perK[k].skip};return o;},{}))
    +"；本批八员里 k14/k16 三带 0 次、k5 只在 advl4、k15 只在 advl4+p12 ⇒ 这三条是**观测带"
    +"覆盖**问题，不是通道缺陷，也不构成「该员不会发生」的结论",
    {perK:Object.keys(S.perK).map((k)=>"k"+k+":"+S.perK[k].judged+"/"+S.perK[k].E),
     zeroUnits:[0,5,6,12,13,14,15,16].filter((k)=>!S.perK[k]||!S.perK[k].judged)});
  gate("G20-live-cross-channel",S.xHopViol===0&&S.xStationBad===0&&S.xStationMiss===0
      &&S.xStation>0&&S.xHopSame>0,
    "跨通道互证（第十通道 dd2-advtail-live/v1 的 "+S.xHopRows+" 条 hop 行 ⇄ 本通道 "
    +S.xEntries+" 条入口）：入口侧按 (帧,表项) 桶配对，"+S.xHopBuckets+" 个桶里同帧即足 "
    +S.xHopSame+"、要靠 ±1 帧＋jsr 型 $AE66 才闭合 "+S.xHopWin
    +"、闭合不了 "+S.xHopViol+"；出口侧每一站的 jmp $B139 站点都要在 hop 流里出现且那一跳"
    +"入口的 A 等于本站 adv：判定 "+S.xStation+" 站、站点缺失 "+S.xStationMiss
    +"、A 不符 "+S.xStationBad+"。口径边界：jsr 型 $AE66（嵌套派发落在含 jsr 的别员体内）"
    +"不产生 hop ⇒ 那 "+S.xNoHopEntries+" 条入口没有 hop 证人，全部由 jsr 型 [D] 记录解释"
    +"（"+S.xNoHopJsr+"），但 jsr 型 [D] 的额度远大于这个缺口 ⇒ 这条只证明「没有出现归不了"
    +"位的入口」，不证明那几条的原因就是嵌套派发",
    {hopBuckets:S.xHopBuckets,hopSame:S.xHopSame,hopWin:S.xHopWin,hopViol:S.xHopViol,
     hopViolEx:S.xHopViolEx,stationJudged:S.xStation,stationMiss:S.xStationMiss,
     stationBad:S.xStationBad,noHopEntries:S.xNoHopEntries,noHopJsr:S.xNoHopJsr});
  LIVE_SUM=S; LIVE_ROWS=rows;
}
/* 实战闸门挂在网格闸门**冻结之后**：`--live` 不允许改动网格 golden 的任何字节。*/
if(LIVE.length) live();

/* ── 落盘 ───────────────────────────────────────────────────────────────────── */
const NOT_JUDGED=[
  "谁将现场推到这些 handler 上（装载段／扫描环归属＝P5b33/P5b34 取证带）",
  "$43,x／$030F,x 写入值的领域含义（路由索引与极坐标角度由别的通道取证，本通道只钉机器事实）",
  "含 jsr 的十员（嵌套派发族 "+JSON.stringify(NEST)+"／外呼族 "+JSON.stringify(FOREIGN)+"）不在本通道",
  "出口之后（jmp $B139 起）＝第十通道，本通道把 $B139 当窗口外",
  "入口 D=1 一律不判定（十进制模式下 ADC/SBC 在无效 BCD 上未定义）",
  "实战现场里 x≥$89 使绝对变址落进栈页的 RAM 快照不可复算 ⇒ 按窗口分流不计入判据",
  "表项 1/2/3/4（算术族）与内部入口 $AEEB/$AF63 不在本通道"];
function writeTape(){
  const out=[];
  out.push(JSON.stringify({t:"head",schema:"dd2-rowhandler-grid/v1",romMd5:ROM_MD5,
    tbl:{addr:hex(TBL,4),n:TBL_N,secondRead:"表由 romBuf 原缓冲偏移 16 再解一次（G0）"},
    window:[hex(FAM_LO,4),hex(FAM_HI,4)],
    windowNote:"停表条件＝PC 离开本窗口；$B139 起属第十通道，本通道不执行它。"
      +"k13 的 jmp $B0B3 落进 k12 的 span＝窗口内公共尾续跑，不是出口。",
    plantOrder:["窗填充（winPat 样式 或 mulberry32(seed) 垃圾流）","标量格 $11 $12 $0F $29 $2A $2B $2C",
      "索引带十格（见 cvSlots 顺序）","流字节 s0/s1/s2＝($29),Y 的 Y=0/1/2 三格","栈顶两字节"],
    plantNote:"后写覆盖先写 ⇒ 索引带／流字节与标量格重合时**后种者胜**，"
      +"于是「写 $43,x 写的其实是标量自己」这类自指别名能进网格（G11）。",
    cvSlots:CV_SLOTS.map((c)=>({slot:c[0],base:"$"+hex(c[1],4),from:c[2]===11?"$11":"$12",
      addrAt_11_22:"$"+hex(cvAddr({x11:0x11,x12:0x22},c),4)})),
    units:UNITS.map((u)=>({k:u.k,entry:hex(u.entry,4),
      advSite:u.rtsOnly?null:hex(ADV_SITE[u.k],4),
      span:[hex(u.pcs[0],4),hex(u.pcs[u.pcs.length-1],4)],instrs:u.pcs.length,
      rtsOnly:!!u.rtsOnly,advStatic:ADV_STATIC[u.k]===null?null:hex(ADV_STATIC[u.k]),
      exits:u.rtsOnly?"rts":"jmp $B139"})),
    nodes:UNITS.map((u)=>({k:u.k,addrs:u.pcs.map((a)=>hex(a,4))})),
    families:{write:PURE,arith:ARITHFAM,nojsr:NOJSR,nest:NEST,foreign:FOREIGN,
      motionAbs:MOTION_ABS.map((a)=>"$"+hex(a,4)),
      rule:"本批＝无 jsr 且绝对址引用 ⊆ 运动层四组数组；算术/比较族（$041E/$03E7/$0363/x）"
        +"与含 jsr 的两族各留一批",
      absRefs:Object.keys(ABSREF).map((k)=>"k"+k+"="+ABSREF[k].map((a)=>"$"+hex(a,4)).join("|")),
      zpIdxRefs:Object.keys(ZPREF).map((k)=>"k"+k+"="+ZPREF[k].map((a)=>"$"+hex(a)).join("|")),
      jsrTargets:[1,2,3,4,7,8,9,10,11,17].filter((k)=>WALK[k].jsrOut.length)
        .map((k)=>"k"+k+"→"+WALK[k].jsrOut.map((a)=>a===0xae66?"$AE66":"$"+hex(a,4)).join("/"))},
    enc:{inpW:INP_W,inpFields:INP_FIELDS,codeW:CODE_W,codeFields:CODE_FIELDS,
      flagBits:["pat(1)","cells(2)","stream(4)","stk(8)"],
      pg:"pg0..pg3＝四个 8K 窗口的 MMC3 bank 号；flat(a)=pg[(a-$8000)>>13]*$2000+(a&$1FFF)"
        +"；网格侧恒为 PG0，实战侧＝现场读数",
      sentinels:{ea:"ffff＝该员这一路没有存写（ea 只可能落在 $0000–$07FF，取不到 ffff）",
        "dv":"无哨兵：写入值本身可以是 ff，故只由 ea 判有无",face:"ffff＝写面槽位为空",
        faceLead:"face 首字符是分隔符 |，其后 3×hex4"},
      codes:"codes＝模型编码；mcodes＝参照机编码；**闸门一律吃 mcodes**（P5c12 教训：闸门吃"
        +"模型编码时，模型与判据一起错也会全绿）",
      paths:"paths＝机器实际执行序列的节点序号（每条已执行指令一个 hex 字符，越表记 ?）"},
    consts:{status0:hex(STATUS0),sp0:hex(SP0),seed0:hex(SEED0,8),pg0:PG0.join(","),
      winPat:"ram[i]=2*(i&0x3f)",cvAlt:"索引带反样式＝winPat(址)^$5A（直接用 winPat 会让 cells 白种）",
      mulberry32:"JS 原文：t=t+imul(a^a>>>7,61|a)^t，第二个 imul 用**种子 a**不是 t",
      faceSlots:FACE_SLOTS,maxStores:MAX_STORES,mergedMax:MERGED_MAX,
      k0ReturnInside:RETS_IN.map((r)=>"$"+hex(r[0])+hex(r[1])
        +"→弹回$"+hex4(retPost(r))+(IN_FAM(retPost(r))?"（落进窗口内→续跑别员，不进判据层）":"")),
      k0ReturnJudged:RETS_OUT.length+"/16",
      stepBudget:STEP_BUDGET,advStatic:Object.keys(ADV_STATIC)
        .map((k)=>"k"+k+"="+(ADV_STATIC[k]===null?"null":hex(ADV_STATIC[k]))),
      outOfScope:OUT_OF_SCOPE.map((a)=>hex(a,4)),notJudged:NOT_JUDGED},
    layers:LAYERS.map((L)=>({id:L.id,k:L.k,n:L.n,sweep:L.sweep,fixNote:L.fixNote,note:L.note,
      codeW:CODE_W,inpW:INP_W,path:true})),
    gates:{scope:"grid",names:GRID_GATES.names,pass:GRID_GATES.pass,fail:GRID_GATES.fail}}));
  out.push(JSON.stringify({t:"raw",lo:"8000",hi:"10000",
    note:"卡带视口 $8000–$FFFF 按 flat 址＝逻辑址列出（只在 pg="+PG0.join(",")+" 时成立）；"
      +"读者可据此独立重解 $"+hex(TBL,4)+" 表与各员反汇编",
    hex:(function(){ let s=""; for(let a=0x8000;a<0x10000;a++) s+=hex(PRG[a]); return s; })()}));
  for(const L of LAYERS)
    out.push(JSON.stringify({t:"layer",id:L.id,k:L.k,n:L.n,sweep:L.sweep,fixNote:L.fixNote,
      note:L.note,inp:L.pts,codes:L.codes,mcodes:L.mcodes,paths:L.paths}));
  /* 只写冻结过的网格闸门行：挂上 --live 后 gateRes 会长出实战闸门，若这里跟着 gateRes 走，
   * 同一份网格 golden 会随 --live 变化。*/
  for(const g of GRID_GATES.rows) if(g.name) out.push(JSON.stringify(Object.assign({t:"gate",
    scope:"grid"},g)));
  fs.writeFileSync(OUT,out.join("\n")+"\n");
}
function writeLive(){
  const out=[];
  const gl=gateRes.slice(GRID_GATES.names.length);
  out.push(JSON.stringify({t:"head",schema:"dd2-rowhandler-live/v1",romMd5:ROM_MD5,kind:"live",
    srcTapes:LIVE_SUM.tapes.map((s2)=>s2.name),atTape:AT.replace(W+"/",""),
    atSchema:"dd2-advtail-live/v1",window:[hex(FAM_LO,4),hex(FAM_HI,4)],
    units:UNITS.map((u)=>({k:u.k,entry:hex(u.entry,4),
      exit:u.rtsOnly?"rts":hex(ADV_SITE[u.k],4),advStatic:ADV_STATIC[u.k]===null
        ?null:hex(ADV_STATIC[u.k])})),
    cvEffRule:"$43,x＝零页变址（页内回绕，x≥$BD 时有效址≠16 位址）；$0063/$0077/$0080/"
      +"$030F,x＝绝对变址。采集器按有效址读，本通道按**同一套有效址**种。",
    headCaliber:"($29) 落在 $8000+ ⇒ 行首字节按现场 pg 映射从 PRG 视口读出（被预测量）；"
      +"落在 RAM 窗 ⇒ 它是种植输入（没有预测力，单列计数不判）。",
    enc:{inpW:INP_W,inpFields:INP_FIELDS,codeW:CODE_W,codeFields:CODE_FIELDS},
    skipCalibers:["int>0＝站内落中断：两帧之间的 RAM 差集会掺进中断服务程序的写入",
      "入口 D=1＝十进制模式无口径",
      "表项 0 的 rts 弹回窗口内**照判**：改按本员节点集（它 span 恰一条 rts）停表，只跑那"
      +"一条；弹回窗口外仍按窗口停表",
      "($29) 落 $0800–$7FFF＝既不在 RAM 窗也不在卡带窗，两路都读不到",
      "同一址被两处声明成不同值＝种植顺序不能替现场做主"],
    notJudged:NOT_JUDGED,
    notJudgedLive:["实战带没有的员（k14/k16 三带 0 次，k5 只在 advl4，k15 只在 advl4+p12）"
      +"是观测带覆盖问题，既不判「该员不会发生」也不判通道失效",
      "($29) 三带全在卡带窗 ⇒ RAM 流格种植路径在实战带无证人",
      "jsr 型 $AE66 的额度大于缺 hop 证人的入口数 ⇒ 跨通道那条只闭合计数，不给那几条定原因",
      "中断站点的写面掺中断服务程序 ⇒ 整站不判（不是只丢写面字段）"],
    bands:LIVE_SUM.tapes,sum:LIVE_SUM,
    gates:{scope:"live",names:gl.map((g)=>g.name),pass:gl.filter((g)=>g.ok).length,
      fail:gl.filter((g)=>!g.ok).length}}));
  for(const r of LIVE_ROWS) out.push(JSON.stringify(r));
  for(const g of gl) if(g.name)
    out.push(JSON.stringify(Object.assign({t:"gate",scope:"live"},g)));
  fs.writeFileSync(OUTL,out.join("\n")+"\n");
}
/* ── 控制台汇总 ─────────────────────────────────────────────────────────────── */
const LOG=(s="")=>console.log(s);
LOG("# P5c13 属性向量 handler 族机器级分层差分  grid="+OUT.replace(W+"/","")
  +(LIVE.length?"  live="+OUTL.replace(W+"/",""):"")+"  用时 "+((Date.now()-T0)/1000).toFixed(1)+"s");
LOG("# ROM md5="+ROM_MD5+"  表 $"+hex(TBL,4)+" "+TBL_N+" 项  窗口 $"
  +hex(FAM_LO,4)+"–$"+hex(FAM_HI,4)+"  运动层写入侧八员=["+PURE+"]  算术/比较族=["+ARITHFAM
  +"]  嵌套族=["+NEST
  +"]  外呼族=["+FOREIGN+"]  窗口内未覆盖指令 "+OUT_OF_SCOPE.length+" 条");
LOG("");
LOG("## 层（网格共 "+gridExec+" 点，层数 "+LAYERS.length+"）");
for(const x of LAYERS) LOG("  "+x.id.padEnd(12)+" n="+String(x.n).padStart(5)
  +"  bad="+String(x.bad).padStart(3)+"  出口="+JSON.stringify(x.exit)+"  "+x.sweep);
LOG("");
LOG("## 闸门：网格 "+GRID_GATES.pass+"/"+GRID_GATES.names.length
  +(LIVE.length?"，实战 "+gateRes.slice(GRID_GATES.names.length).filter((g)=>g.ok).length
    +"/"+(gateRes.length-GRID_GATES.names.length):""));
for(const g of gateRes) LOG("  ["+(g.ok?"PASS":"FAIL")+"] "+g.name.padEnd(26)+" "+g.note);
if(fails.length){ LOG(""); LOG("## ⚠ 机器⇄模型失配样本（最多 40 条）");
  for(const f of fails.slice(0,40)) LOG("  "+JSON.stringify(f)); }
if(LIVE.length&&LIVE_SUM){ LOG(""); LOG("## 实战带（重种现场）");
  for(const s2 of LIVE_SUM.tapes) LOG("  "+s2.name.padEnd(14)+" [E]="+String(s2.E).padStart(4)
    +" [X]="+String(s2.X).padStart(4)+" 判定="+String(s2.judged).padStart(4)
    +" 中断站内不计="+s2.skipInt+" D=1="+s2.skipDec
    +" 窗间流址="+s2.skipMid+" 声明冲突="+s2.skipConflict+" 机器⇄模型失配="+s2.mmBad
    +"  adv="+JSON.stringify(s2.advSeen));
  LOG("  逐员＝"+JSON.stringify(Object.keys(LIVE_SUM.perK).sort((a,b)=>a-b)
    .reduce((o,k)=>{o["k"+k]=LIVE_SUM.perK[k].judged;return o;},{})));
  LOG("  跨通道＝入口 "+LIVE_SUM.xEntries+"／hop "+LIVE_SUM.xHopRows
    +"，桶同帧即足 "+LIVE_SUM.xHopSame+"/"+LIVE_SUM.xHopBuckets
    +"，闭合不了 "+LIVE_SUM.xHopViol+"，出口站配对 "+LIVE_SUM.xStation
    +"（缺站 "+LIVE_SUM.xStationMiss+"／A 不符 "+LIVE_SUM.xStationBad+"）");
  LOG("  写面口径＝无解释写点 "+LIVE_SUM.faceUnexplained+" 值不符 "+LIVE_SUM.faceValBad
    +" 旧值不符 "+LIVE_SUM.facePreBad+" 存写无观测 "+LIVE_SUM.storeUnobserved
    +"；行首字节（卡带现读）判定 "+LIVE_SUM.headJudged+" 不符 "+LIVE_SUM.headBad);}
LOG("");
LOG("## 结论："+(gateRes.every((g)=>g.ok)?"GATE PASS":"GATE FAIL")
  +"  grid points="+gridExec+" mismatch="+LAYERS.reduce((n,x)=>n+x.bad,0)
  +" faceBad="+faceBad+" storeBad="+storeBad+" storeMerge="+storeMerge
  +" pathBad="+Object.values(PATHBAD).reduce((a,b)=>a+b,0)
  +" 用时"+((Date.now()-T0)/1000).toFixed(1)+"s");
writeTape();
if(LIVE.length) writeLive();
LOG("# 已写 "+OUT.replace(W+"/","")
  +(LIVE.length?" 与 "+OUTL.replace(W+"/",""):""));
