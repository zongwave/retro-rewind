"use strict";
/* P5c15 · dd2-arith-grid/v1 生成器：属性向量表**算术/比较族**（k1/$AE9E、k2/$AEC0、
 * k3/$AEDA、k4/$AF2B）的机器级分层差分——第十三条通道。
 *
 * 批次性质：机器级差分批次，**不是**取证批次。不命名 R-*，Game::tick() 不接线，
 * 领域 crate 零改动（只新增机器级模块，按 P5c11..P5c14 先例）。
 *
 * 批次问题（三条，全部机器级）：
 *   ① 四员的算术/比较式到底是什么——操作数从哪一格来、写回哪一格；
 *   ② 写面（址＋值）能否逐点机器对拍；
 *   ③ adv 有几种来源（这一条会把 P5c13「adv 是每员一条 ROM 字面量」的适用范围再收紧）。
 *
 * ★ 四员的静态形状（现扫 ROM；细节与逐项自证见 tools/arithshape.js 与 evidence/p5c15_shape.txt）
 *   k1 $AE9E  d＝$041E,X − 流[Y]，**钳零**（无借位则取 0）；Y＝$bf,$12＋2（零页变址，会回绕）
 *             adv＝**流第 1 字节**（数据，不是字面量）
 *   k2 $AEC0  同一个钳零减式，d 的减数取**固定的流第 1 字节**；adv＝#$02
 *   k3 $AEDA  按 $4A,X 的位 7 分负腿／正腿；正腿按 ($43,X&$7F) 是否命中
 *             字面量集 {4C,44,18,0D} ∪ 带 [3,6) 决定写**流第 4 字节**还是走比较腿
 *             （$03E7,X 与 流第 1 字节 比大小 ⇒ Y＝2 或 3）；adv＝#$06
 *   k4 $AF2B  与 k3 同形（负腿 Y=7／成员腿 Y=6），else 腿多一段：
 *             Y＝2 或 4（同一句 $03E7,X 比大小）⇒ sty $2B ⇒ 再由
 *             bit7( $0063,$11 ^ $0063,$12 ^ 流第 0 字节 ) 决定要不要 `inc $2B`
 *             ⇒ 最终 Y∈{2,3,4,5}；adv＝#$08
 *   ⇒ 三种 adv 来源在**同一族内**并存：数据（k1）、字面量（k2/k3/k4，且四腿同值），
 *     而 P5c14 的 k17（还原主流后从流里读）是第四种。
 *
 * ★ 两套变址口径在本批同时出现，必须分开钉住（G14）
 *   零页变址（**回绕**）：$4A,X、$43,X（X＝$11）、$bf,X（k1，X＝$12）
 *   绝对变址（**不回绕**）：$041E,X、$03E7,X、$0063,X（X＝$11 或 $12）
 *   回绕能把 `$43,X` 的写回落到标量格自己（X=$CE ⇒ $11）、把 `$bf,X` 的索引落到 $00 页；
 *   不回绕能让 `$041E,X` 越出 page4 的本数组、`$0063,X` 够到栈页（X≥$9D）。
 *
 * ★ 三份实现，互不复用
 *   ① 参照机 boards/dd2/machine.js（真语义，只跑不改）
 *   ② 受限指令级模型（本文件 execModel：MODEL_OPS 里的操作码自己实现一遍，越界即抛）
 *      ★op 个数不写死在注释里（fix38：这里与另两处曾经三处都写 28，而实测静态用到 29、
 *      模型实现 30＝两个不同的量被同一个旧数字糊过去）。读数看 G0 注记与 golden head.coverDomain
 *   ③ **闭式律**（本文件 lawRoute：不走指令流，直接从现场算出腿、写面、adv、出口 X/Y/A）
 *   G2 判 ①⟺②，G3..G7 判 ①⟺③（③与②不同源，所以"两条独立实现都对"比"模型自己对自己"强）。
 *
 * 停表口径：允许段＝本员节点集（现扫，不含派发头／不含别的表项），PC 到 $B139 即出口，
 * adv＝此刻 A。体内无 jsr／无 rts／无 pha/pla（静态断言），所以栈是纯透传位。*/
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const PRG=romBuf.subarray(16);
const STATUS0=0x24, SP0=0xfd, SEED0=0x5eed0b;
const RAM_LO=0x0000, RAM_N=0x800;
/* ★镜像带（add10）：参照机 memory.js:67/102 对 addr<$2000 一律走 mem[addr&$7ff]
 * ⇒ $0800/$0a00…$1FFF 都是同一份 2KB RAM 的镜像，不是外设。读路径按这个译码；
 * 写路径的围栏仍留在 RAM_N——理由不写在注释里，由 G13 的机器证人钉住（全网格逐站
 * 存写址最大值必须 < RAM_N）。*/
const MIRROR_TOP=0x2000, MIRROR_MASK=0x7ff;
const mirAddr=(a)=>a<MIRROR_TOP?(a&MIRROR_MASK):a;
const TBL=0xae79, TBL_N=18, ADVANCE=0xb139;
const WIN_LO=0xae66, WIN_HI=0xb14b;         /* 家族窗：只用来做全窗勘误扫描 */
const STEP_BUDGET=140;
const OUT=arg("--out",path.join(W,"tapes/dd2_arith_grid_v1.jsonl"));
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const hex4=(n)=>n.toString(16).padStart(4,"0");
const PG0=[4,5,14,15];
const pgOf=(pg,a)=>pg[(a-0x8000)>>13]*0x2000+(a&0x1FFF);
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
if(SPEC.length!==256) throw new Error("SPEC 项数应为 256，实为 "+SPEC.length);
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const MN=[],MD=[]; SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
/* ★寻址模式字母表（本 SPEC；P5c15 的 fix4/fix5 事故就是把它读反了）
 *   i=立即数(2B)  c=累加器移位(1B)  m=隐含  I=($zp),X  J=($zp),Y
 *   z/$X/$Y=零页（**回绕**）  a/A/B=绝对（**不回绕**）  r=相对 */
const IMMEDIATE_MD=new Set(["i"]), NO_MEM=new Set(["i","c","m","r"]);
function decode(a){ const op=PRG[a],md=MD[op]||"m",len=LEN[md]||1;
  const o={a,op,mn:MN[op]||("???$"+hex(op)),md,len};
  if(md==="r")o.rel=(PRG[a+1]<<24)>>24;
  else if(md==="i")o.imm=PRG[a+1];
  else if(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J")o.zp=PRG[a+1];
  else if(md==="a"||md==="A"||md==="B")o.addr=PRG[a+1]|(PRG[a+2]<<8);
  return o; }
const BRMN={bpl:1,bmi:1,bvc:1,bvs:1,bcc:1,bcs:1,bne:1,beq:1};
function walk(entry){ const seen=new Set(),br=[],jmps=[];
  const st=[entry]; while(st.length){ let pc=st.pop();
    for(let guard=0;guard<400;guard++){
      if(pc>=ADVANCE||pc<WIN_LO){ break; }
      if(seen.has(pc)) break; seen.add(pc);
      const o=decode(pc);
      if(o.mn==="rts"||o.mn==="jmpi"||o.mn==="jsr"||!OFF_OK(o)) break;
      if(o.mn==="jmp"){ jmps.push({pc,t:o.addr}); if(o.addr!==ADVANCE) st.push(o.addr); break; }
      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff, f=(pc+2)&0xffff;
        br.push({pc,mn:o.mn,taken:t,fall:f}); st.push(f); st.push(t); break; }
      pc=(pc+o.len)&0xffff; } }
  return {pcs:[...seen].sort((a,b)=>a-b),br,jmps}; }
const OFF_OK=(o)=>["lda","ldx","ldy","sta","stx","sty","adc","sbc","and","ora","eor","cmp",
  "cpx","cpy","inc","dec","tay","tax","tay","clc","sec","cli","iny","dey","inx","dex","jmp",
  "beq","bne","bcc","bcs","bpl","bmi","bvs","bvc"].includes(o.mn);
/* ── 四员契约（入口／adv 种类／腿的出口站／成员判定字面量）──────────────────── */
const MEMBER_SPEC=[
  {k:1,entry:0xae9e,advKind:"stream1",advLit:null,legSite:null,clamped:0},
  {k:2,entry:0xaec0,advKind:"lit",advLit:0x02,legSite:null,clamped:1},
  {k:3,entry:0xaeda,advKind:"lit",advLit:0x06,legSite:0xaf07,clamped:0},
  {k:4,entry:0xaf2b,advKind:"lit",advLit:0x08,legSite:0xaf58,clamped:0}];
for(const m of MEMBER_SPEC){ const w=walk(m.entry);
  m.pcs=w.pcs; m.br=w.br; m.nodeSet=new Set(w.pcs);
  m.advSites=w.jmps.filter((j)=>j.t===ADVANCE).map((j)=>j.pc);
  const ops=new Set(w.pcs.map((pc)=>decode(pc).mn));
  for(const bad of ["jsr","rts","jmpi","pha","pla","php","plp","bit","txs","tsx","sed","cld"])
    if(ops.has(bad)) throw new Error("k"+m.k+" 体内出现 "+bad+"，本通道口径要重定");
  if(!w.jmps.length||w.jmps.some((j)=>j.t!==ADVANCE))
    throw new Error("k"+m.k+" 的 jmp 不全是 jmp $B139");
  m.ops=[...ops].sort(); }
const OPS_USED=[...new Set(MEMBER_SPEC.flatMap((m)=>m.ops))].sort();
/* adv 站点必须**紧邻** `jmp $B139`，且来源与契约一致（k1 从流读／其余 lda #imm） */
for(const m of MEMBER_SPEC){ for(const site of m.advSites){
    const prev=decode(m.pcs[m.pcs.indexOf(site)-1]);
    if(prev.a+prev.len!==site) throw new Error("k"+m.k+" adv 站 $"+hex4(site)+" 的上一条不紧邻");
    if(m.advKind==="lit"){ if(prev.mn!=="lda"||!IMMEDIATE_MD.has(prev.md)||prev.imm!==m.advLit)
        throw new Error("k"+m.k+" 的 adv 站来源不是 lda #$"+hex(m.advLit)+"，实为 "+prev.mn); }
    else { if(prev.mn!=="lda"||prev.md!=="J") throw new Error("k1 的 adv 站不是 lda ($29),Y");
      const ldy=decode(m.pcs[m.pcs.indexOf(site)-2]);
      if(ldy.mn!=="ldy"||ldy.imm!==1) throw new Error("k1 的 adv 站前两条不是 ldy #$01"); } } }
/* 成员判定：字面量序列在 k3/k4 必须逐条相同；带判定 [3,6) 由两条 cmp 给出 */
const MEMBERS_LIT=[]; { const seq=(k)=>MEMBER_SPEC.find((m)=>m.k===k).pcs
    .map((pc)=>decode(pc)).filter((o)=>o.mn==="cmp"&&IMMEDIATE_MD.has(o.md)).map((o)=>hex(o.imm));
  const a=seq(3),b=seq(4);
  if(!a.length||JSON.stringify(a)!==JSON.stringify(b))
    throw new Error("k3/k4 比较字面量序列不同源或为空："+JSON.stringify([a,b]));
  if(a.join()!==["4c","44","18","0d","03","06"].join())
    throw new Error("成员判定字面量集合变了："+a.join(" "));
  for(const s of a.slice(0,4)) MEMBERS_LIT.push(parseInt(s,16)); }
const MEMBER_SET=new Set(MEMBERS_LIT), BAND_LO=3, BAND_HI=6;  /* 带＝[3,6) */
const inMember=(v,w)=>MEMBER_SET.has(v)||
  (v>=((w&WRONG.bandLo)?BAND_LO-1:BAND_LO)&&v<=(w&WRONG.bandIncl?BAND_HI:BAND_HI-1));
/* 全家族窗勘误扫描：$0363 作数据操作数必须 0 处（P5c13 的引用面写法在此否证） */
let SCAN0363=0,SCAN0063=0,SCANZP63=0;
for(let a=WIN_LO;a<WIN_HI;a++){ const o=decode(a); if(NO_MEM.has(o.md)) continue;
  if(o.md==="a"||o.md==="A"||o.md==="B"){ if(o.addr===0x0363)SCAN0363++; if(o.addr===0x0063)SCAN0063++; }
  else if((o.md==="z"||o.md==="X"||o.md==="Y")&&o.zp===0x63) SCANZP63++; }
/* 表双读数＋分区（沿用 P5c13/P5c14 的静态自证口径） */
const TBL_ENTRY=[]; for(let k=0;k<TBL_N;k++) TBL_ENTRY.push(PRG[TBL+2*k]|(PRG[TBL+2*k+1]<<8));
const TBL_ENTRY2=[]; for(let k=0;k<TBL_N;k++)
  TBL_ENTRY2.push(romBuf[16+TBL+2*k]|(romBuf[16+TBL+2*k+1]<<8));
const TBL_DOUBLE_BAD=TBL_ENTRY.filter((v,i)=>v!==TBL_ENTRY2[i]).length;
const MEMBER_IDS=MEMBER_SPEC.map((m)=>m.k);
if(TBL_ENTRY[1]!==0xae9e||TBL_ENTRY[2]!==0xaec0||TBL_ENTRY[3]!==0xaeda||TBL_ENTRY[4]!==0xaf2b)
  throw new Error("表项 1..4 的入口与契约不符："+[1,2,3,4].map((k)=>hex4(TBL_ENTRY[k])).join(" "));
/* ── 现场：种植 ───────────────────────────────────────────────────────────────
 * 种植是有次序的覆写（后写盖先写），写序＝
 *   ① 窗填充（样式或 mulberry32(seed) 垃圾）
 *   ② 标量格 $11 $12 $29 $2A $2B $2C
 *   ③ 数组格 $bf,$12 ／ $43,$11 ／ $4A,$11 ／ $041E,$11 ／ $03E7,$11 ／ $0063,$11 ／ $0063,$12
 *      （址用**②之后回读**的 $11/$12 算——机器也是这么读的）
 *   ④ 流字节 8 格（址用**③之后回读**的 $29:$2A 算）
 * 于是别名能进网格而不是被口径预先排除：$43,$11 可以正好落在 $11/$29/$2B/$2C，
 * $bf,$12 可以回绕到 $00 页，$0063,$11 与 $0063,$12 可以撞成同一格（X11==X12）。*/
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);
  t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
const winPat=(i)=>(3*(i&0x55)+7)&0xff;
const FLAG={pat:1,cell:2,strm:4};
const CTX=(o)=>Object.assign({k:1,a:0,st:STATUS0,x:0,y:0,sp:SP0,x11:0x01,x12:0x02,
  f29:0x00,f2a:0x06,b2b:0x00,b2c:0x00,bfc:0x03,s43:0x05,s4a:0x00,m41:0x30,s3e:0x10,
  v6a:0x11,v6b:0x22,sb:[0x80,0x05,0x01,0x02,0x03,0x04,0x05,0x06],seed:SEED0,
  flag:FLAG.pat|FLAG.cell|FLAG.strm,pg:null},o);
/* add10：<$2000 整段都是 RAM（镜像后 &<MIRROR_MASK）；$2000–$7FFF 才是本通道的 io
 * （PPU/APU 寄存器与扩展区 open bus——参照机那边有 _syncPpu／open bus 真语义，
 *   本工具给不出可信值 ⇒ 那部分继续整点转观察）。*/
const rdKind=(a)=>a<MIRROR_TOP?"ram":(a>=0x8000?"rom":"io");
const romAt=(ctx,a)=>PRG[pgOf(ctx.pg||PG0,a)];
const readAbs=(ctx,ram,a)=>{ const kd=rdKind(a);
  if(kd==="ram")return ram[a&MIRROR_MASK]; if(kd==="rom")return romAt(ctx,a); return 0xcd; };
/* 数组格／流格的**址**：全部由现场回读的 $11/$12/$29:$2A 决定（不是由 ctx 决定）——
 * 这样机器与本工具算的是同一个址；ctx 只给值。*/
/* 两套变址口径的正解（G14 钉它）：$bf/$43/$4A 是**零页变址 ⇒ 回绕**；
 * $041E/$03E7/$0063 是**绝对变址 ⇒ 不回绕**。
 * 参数 w 只服务 G18「判据可证伪性」：absWrap＝把绝对变址错当成回绕，zpWide＝把零页变址
 * 错当成不回绕。w=0 是正解，其余取值是**故意的错法**，用来证明本通道抓得住这类错。*/
const WRONG={absWrap:1,zpWide:2,noClamp:4,bandIncl:8,bmiFlip:16,cmpFlip:32,
  bandLo:64,noMask:128,advIdx:256};
const cellsOf=(ram,X11,X12,w)=>{ w=w||0;
  const zp=(b,x)=>((w&WRONG.zpWide)?(b+x)&0xffff:(b+x)&0xff);
  const ab=(b,x)=>((w&WRONG.absWrap)?(b+x)&0xff:(b+x)&0xffff);
  return {zp11:0x11,zp12:0x12,zp29:0x29,zp2a:0x2a,zp2b:0x2b,zp2c:0x2c,
    bf:zp(0xbf,X12), s43:zp(0x43,X11), s4a:zp(0x4a,X11),
    m41:ab(0x041e,X11), s3e:ab(0x03e7,X11), v6a:ab(0x0063,X11), v6b:ab(0x0063,X12)}; };
const STREAM_N=8;
function plan(ctx){ const ram=Uint8Array.from(new Uint8Array(RAM_N));
  const out=[], intend=new Map();
  const put=(a,v,cls)=>{ out.push([a,v&0xff,cls]); intend.set(cls,[a,v&0xff]); };
  if(ctx.flag&FLAG.cell){ put(0x11,ctx.x11,"zp11"); put(0x12,ctx.x12,"zp12");
    put(0x29,ctx.f29,"zp29"); put(0x2a,ctx.f2a,"zp2a");
    put(0x2b,ctx.b2b,"zp2b"); put(0x2c,ctx.b2c,"zp2c"); }
  /* ② 之后回读 ⇒ 数组格的址跟着机器走 */
  for(const [a,v] of out) ram[a]=v;
  const X11=ram[0x11], X12=ram[0x12];
  if(ctx.flag&FLAG.cell){ const c=cellsOf(ram,X11,X12);
    put(c.bf,ctx.bfc,"bf"); put(c.s43,ctx.s43,"s43"); put(c.s4a,ctx.s4a,"s4a");
    put(c.m41,ctx.m41,"m41"); put(c.s3e,ctx.s3e,"s3e");
    put(c.v6a,ctx.v6a,"v6a"); put(c.v6b,ctx.v6b,"v6b"); }
  for(const [a,v] of out) ram[a]=v;
  const P=(ram[0x29]|(ram[0x2a]<<8))&0xffff;
  /* add10：流字节种在**镜像目标**上。只把读路径改成镜像而这里不动，$0800/$0a00 那些点
   * 读到的仍是窗纹填充——那等于"改了口径却没换证人"，判过了也不说明镜像寻址对。
   * 种在目标上还可能与标量格/数组格互撞（本带 P=$0800→$0000..$07、$0a00→$0200..$07，
   * 与 $11/$12/$29/$2A/$2B/$2C 与三个数组格都不撞）；真撞了由 clobbers 记成互撞点，
   * G13 要求镜像证人 clob＝0，不允许拿互撞点充当干净证人。*/
  if(ctx.flag&FLAG.strm) for(let y=0;y<STREAM_N;y++){ const a=mirAddr((P+y)&0xffff);
    if(a<RAM_N) put(a,ctx.sb[y],"st"+y); }
  return {out,intend,P,X11,X12}; }
function plant(ram,ctx){ const pl=plan(ctx), rnd=mulberry32(ctx.seed);
  for(let i=0;i<RAM_N;i++) ram[i]=(ctx.flag&FLAG.pat)?winPat(i):((rnd()*256)|0);
  for(const [a,v] of pl.out){ if(a>=RAM_N) continue; ram[a]=v; }
  return pl; }
/* 种植互撞登记：种植序里"我打算给 C 格的值"被**后面的种植**盖掉了多少格。
 * ★比较对象必须是**跑前**的种植快照：拿跑完的内存比，报的是"程序自己写了这格"
 *   （k1/k2 体内本来就要 sta $2B ⇒ 每条点都算覆写），那个是 G8 的写面，不是别名。
 *   这个字段是 G11 无关性矩阵的过滤器：互撞的点上"某一格的值变了"必然连带别的格，
 *   拿它判"死值"会假报警，所以这类点从决策码种数里摘出去，另由 G15 公开。*/
function clobbers(ctx,ram,pl){ const hit=[];
  for(const [cls,[a,v]] of pl.intend) if(a<RAM_N&&ram[a]!==v) hit.push(cls);
  return hit; }
/* ── 实现③：闭式律（不走指令流；与受限模型不同源）─────────────────────────────
 * 抛 IOFENCE＝这一点的流读落在 $0800-$7FFF（参照机那侧是扩展 RAM/open bus，
 * 不是本通道口径）⇒ 整点转观察。返回：腿／写回顺序／最终写面／adv／出口 A,X,Y／读集。*/
function lawRoute(ctx,ram,w){ w=w||0; const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  /* 入口指针/索引格按**这条路径真的读过**登记（逐条对反汇编，见 fix24 ①）：
   * k1 $ae9e ldx $12 ＋ $aeaa ldx $11；k2 $aec0 只有 ldx $11；
   * k3 $aeda 只有 ldx $11（尾段也无）；k4 只有 else 腿 $af7f 才 ldx $12。*/
  const reads=[];
  for(const a of [0x11,0x29,0x2a]) reads.push(a);
  if(m.k===1) reads.push(0x12);
  const P=(ram[0x29]|(ram[0x2a]<<8))&0xffff;
  const X11=ram[0x11], X12=ram[0x12], c=cellsOf(ram,X11,X12,w);
  const writes=[];
  const rdRam=(a)=>{ if(a>=MIRROR_TOP) throw new Error("IOFENCE 律读到 io 区 $"+hex4(a));
    return ram[a&MIRROR_MASK]; };   /* add10：镜像带按参照机译码读，不是 io */
  const st=(y)=>{ const a=(P+y)&0xffff;
    if(rdKind(a)==="io") throw new Error("IOFENCE 律读流字节 $"+hex4(a)+"(Y="+hex(y)+")");
    reads.push(a); return readAbs(ctx,ram,a); };
  const wr=(a,v)=>{ writes.push({ea:a,dv:v&0xff}); };
  let leg,y,adv,aOut,xOut=X11,yOut,tested=null,hitKind=null;
  if(m.clamped||m.advKind==="stream1"){        /* k1 / k2：同一个钳零减式 */
    let yIdx=1;
    if(m.k===1){ const cell=rdRam(c.bf); reads.push(c.bf); yIdx=(cell+2)&0xff; }
    const d=st(yIdx); wr(0x2b,d);
    const A=rdRam(c.m41); reads.push(c.m41);
    const out=((w&WRONG.noClamp)||(A>=d))?(A-d)&0xff:0; wr(c.m41,out);
    leg=((w&WRONG.noClamp)||(A>=d))?"noclamp":"clamp";
    adv=m.k===1?st((w&WRONG.advIdx)?0:1):m.advLit;   /* 正解＝流第 1 字节 */
    yOut=1; aOut=adv;
    return {leg,y:yIdx,writes,merged:merge(writes),adv,aOut,xOut,yOut,reads,
      yIdx,subtrahend:d,minuend:A,result:out}; }
  const sg=rdRam(c.s4a); reads.push(c.s4a);
  let s43v;
  if(sg&0x80){ leg="neg"; y=(m.k===3)?5:7; }
  else { s43v=rdRam(c.s43); reads.push(c.s43);
    tested=s43v;
    const testV=(w&WRONG.noMask)?s43v:(s43v&0x7f);   /* 正解＝先掩 bit7 */
    if(inMember(testV,w)){ leg="member"; y=(m.k===3)?4:6;
      hitKind=MEMBER_SET.has(testV)?"lit":"band"; }
    else { const c1=st(1); wr(0x2b,c1);
      const s3e=rdRam(c.s3e); reads.push(c.s3e);
      const lo=(w&WRONG.cmpFlip)?(s3e>=c1):(s3e<c1);
      leg=lo?"lt":"ge"; y=lo?2:(m.k===3?3:4);   /* bcc 命中＝保 Y=2；否则 k3 iny→3、k4 ldy#4 */
      if(m.k===4){ wr(0x2b,y); const c0=st(0); wr(0x2c,c0);
        reads.push(0x12);               /* $af7f ldx $12：只有 else 腿读它 */
        const xa=rdRam(c.v6a), xb=rdRam(c.v6b); reads.push(c.v6a,c.v6b);
        const xv=xa^xb^c0, negBit=(xv&0x80)?1:0; leg+=(negBit?"-neg":"-pos");
        if((negBit^(w&WRONG.bmiFlip?1:0))===0){ y=(y+1)&0xff; wr(0x2b,y); } } } }
  const dv=st(y); wr(c.s43,dv);
  adv=m.advLit; aOut=adv; yOut=y;
  return {leg,y,writes,merged:merge(writes),adv,aOut,xOut,yOut,reads,stateAddr:c.s43,
    stateW:dv,tested,hitKind}; }
const merge=(ws)=>{ const mp=new Map(); for(const w of ws) mp.set(w.ea,w.dv);
  return [...mp.entries()].map(([ea,dv])=>({ea,dv})); };
/* ── 实现①：参照机 ─────────────────────────────────────────────────────────── */
function newMachine(){ const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false; m.mmc3.prgSel=0; m.mmc3.prg[0]=4; m.mmc3.prg[1]=5;
  m.mmc3.reloadPrg(); return m; }
const MACH=newMachine();
/* ── 机器侧 io 读记账（G13 的现场证人；add12）───────────────────────────────────
 * 为什么要现场记账而不是读源码：第九段那句"$4000 读 PPU 数据寄存器"当时也有源码依据，而且
 * 那条守卫（_dispatchLoad 里存在 return this._regLoad(addr)）**真的过了**——守卫为真不代表
 * 结论为真，因为 $4000 在 _regLoad 里走的是 default（总线锁存），不是 PPU 分支。
 * 本块只记机器事实，逐址聚合：读了几次、读回值是否＝读前锁存、读操作有没有改锁存、
 * 有没有触发 _syncPpu。范围取整个 io 带 [$2000,$4017]，这样"本通道到底读到过哪些 io 址"
 * 也是读数而不是推测。
 * ★透传 constVal：read(addr,constVal) 的第二个参数是 $8000 段的 PRG 常量口径，包一层若把它
 *   丢了，非 io 段读就换了语义（这会直接改 golden，不是小事）。*/
const IOREAD={}; let IOREAD_SYNC=0;
/* add15：逐次运行的 io 实读清单（G20 用它把"观察点 ↔ 机器实读 ↔ 模型预测"三样绑在一起）。
 * 与 IOREAD 的分工＝聚合与顺序两件事：IOREAD 逐址求和（G13/G19 用），RUN_IO 保运行内顺序
 * （G20 用）。每次 execMachine 开头清空 ⇒ 一行＝一次运行，这一点是闭合判据的前提。*/
const RUN_IO=[];
/* add14：上一条总线事务的账（G19 的证人来源）。为什么不直接读 dataBus——G13 已经在比
 * "读回值＝dataBus"，那还是拿被检对象自己的状态当依据；G19 换一个独立口径：挂钩按事务流
 * 复算一份，写事务、非 io 段读、io 段读各算一条，值取该事务**驱动到总线上的那个字节**。
 * ★值取**调用之后的 dataBus**，不取 read() 的返回值：memory.js 的 read() 在 $4015 那条分支上
 *   明确不写回外部锁存，两者在那个址上不同；取返回值＝把一次内部读当成"驱动过总线"。
 * ★早退分支也必须记账：非 io 段读（取指、零页、RAM 镜像）恰恰是绝大多数"上一条事务"，
 *   原样写 `return origRead.call(...)` 就是不记账，血缘从此没有上一条。
 * ★LASTCNT 是对仪器自己的检查：某一类为零＝挂钩是死的（CPU 换了引用方式／包装被删），
 *   那时"血缘"全是空谈 ⇒ G19 会红，不会绿着骗人。
 * ★仍要透传 constVal（见 add12 注记）：丢了它非 io 段读就换了语义，会直接改 golden。*/
const LASTTX={kind:"none",addr:0,value:0}; const LASTCNT={write:0,read:0}; let IO_K=null;
{ const b=MACH.bus, origRead=b.read, origSync=b._syncPpu, origWrite=b.write;
  b._syncPpu=function(addr){ IOREAD_SYNC++; return origSync.call(this,addr); };
  b.write=function(addr,value){ const v=origWrite.call(this,addr,value);
    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;
    return v; };
  b.read=function(addr,constVal){
    if(addr<0x2000||addr>0x4017){ const v=origRead.call(this,addr,constVal);
      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;
      return v; }
    const lb=this.dataBus, s0=IOREAD_SYNC;
    const prev={kind:LASTTX.kind,addr:LASTTX.addr,value:LASTTX.value};
    const v=origRead.call(this,addr,constVal);
    const r=IOREAD[addr]||(IOREAD[addr]={n:0,eq:0,chg:0,sync:0,val:{},prev:{},ks:{},bad:0});
    r.n++;
    if(v===lb){ r.eq++; }
    if(this.dataBus!==lb) r.chg++;
    if(IOREAD_SYNC>s0) r.sync++;
    r.val[hex(v)]=(r.val[hex(v)]||0)+1;
    const pk=prev.kind+"$"+hex4(prev.addr)+"="+hex(prev.value);
    RUN_IO.push({addr:addr,v:v,prev:pk});
    r.prev[pk]=(r.prev[pk]||0)+1;
    r.ks["k"+IO_K]=(r.ks["k"+IO_K]||0)+1;
    if(v!==prev.value) r.bad++;      /* ★比的是复算值；比 dataBus 的那一条是 G13 的 eq */
    LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;
    return v; }; }
/* ── 机器侧变址记账（G14 的证人来源）───────────────────────────────────────────
 * 为什么不在 ctx 侧算址：索引寄存器在路径上会变（$43,x 读完还有 inx/txa 一类），ctx 侧算
 * 出来的是"我以为的址"。这里参照机每算一次有效址记一条：站点址 pc（ea 被调用时操作码刚吃过
 * ⇒ 操作码在 pc-1）、模式字母、指令自带的基址字节／零页指针、当时的 X/Y、机器返回的 EA。
 * 两套口径逐条比：正解＝零页变址回绕／绝对与间接不回绕；错解＝正好反过来。
 * ★EA_SELFBAD 只证明"记账归属正确"（pc-1 那条指令的操作码在本 SPEC 表里确实是这个模式字母）
 *   ＝对仪器自己的检查，不是对机器的语义主张；两件事在文档里不许混写。*/
const EAW={}; let EA_K=0, EA_PRED_BAD=0, EA_SELFBAD=0, EA_TOT=0, EA_OTHER=0;
{ const cpu=MACH.cpu, origEa=cpu.ea;
  cpu.ea=function(md,w){ const pc=(this.pc-1)&0xffff, xr=this.x, yr=this.y;
    const r=origEa.call(this,md,w);
    const mem=MACH.bus.mem, o1=mem[pc+1], o2=mem[pc+2], opByte=mem[pc];
    if(MD[opByte]!==md) EA_SELFBAD++;
    EA_TOT++;
    let kind="other", base=null, idx=0, pred=r, wrong=null;
    if(md==="z"){ kind="zp"; base=o1; }
    else if(md==="X"||md==="Y"){ kind="zp"; base=o1; idx=(md==="X"?xr:yr);
      pred=(base+idx)&0xff; wrong=(base+idx)&0xffff; }
    else if(md==="a"){ kind="abs"; base=o1|(o2<<8); }
    else if(md==="A"||md==="B"){ kind="abs"; base=o1|(o2<<8); idx=(md==="A"?xr:yr);
      pred=(base+idx)&0xffff; wrong=(base+idx)&0xff; }
    else if(md==="I"||md==="J"){ kind="ind"; const z=o1, ptr=mem[z]|(mem[(z+1)&0xff]<<8);
      base=ptr; idx=(md==="I"?xr:yr); pred=(ptr+idx)&0xffff; wrong=(ptr+idx)&0xff; }
    else EA_OTHER++;
    if(pred!==r) EA_PRED_BAD++;
    const over=(wrong!==null)&&((base&0xff)+idx)>0xff;
    const g=EAW[EA_K+"@"+hex4(pc)]||(EAW[EA_K+"@"+hex4(pc)]={k:EA_K,pc,md,kind,
      mn:MN[opByte],n:0,dist:0,over:0,bmin:0xffff,bmax:0,imax:0});
    g.n++; if(pred===r&&wrong!==null&&wrong!==r) g.dist++; if(over) g.over++;
    if(base!==null){ if(base<g.bmin) g.bmin=base; if(base>g.bmax) g.bmax=base;
      if(idx>g.imax) g.imax=idx; }
    return r; }; }
let RUN_INT=false;
{ const proto=Object.getPrototypeOf(MACH.cpu), orig=proto.interruptSequence;
  proto.interruptSequence=function(v,b){ RUN_INT=true; return orig.call(this,v,b); }; }
const setPrg=(pg)=>{ const mm=MACH.mmc3; let ch=false;
  for(let i=0;i<pg.length&&i<mm.prg.length;i++) if(mm.prg[i]!==pg[i]){mm.prg[i]=pg[i];ch=true;}
  if(ch) mm.reloadPrg(); return ch; };
const STOREMN=new Set(["sta","stx","sty"]), RMWMN=new Set(["inc","dec","asl","lsr","rol","ror"]);
const SITE={}; for(const m of MEMBER_SPEC){ SITE[m.k]=new Map();
  for(const pc of m.pcs){ const o=decode(pc);
    if(STOREMN.has(o.mn)||RMWMN.has(o.mn))
      SITE[m.k].set(pc,{mn:o.mn,md:o.md,zp:o.zp,addr:o.addr,rmw:RMWMN.has(o.mn)}); } }
function eaOf(s,cpu){ switch(s.md){
  case "z":return s.zp; case "X":return (s.zp+cpu.x)&0xff; case "Y":return (s.zp+cpu.y)&0xff;
  case "a":return s.addr; case "A":return (s.addr+cpu.x)&0xffff; case "B":return (s.addr+cpu.y)&0xffff;
  default:throw new Error("存写形状未登记 "+s.mn+"/"+s.md); } }
const faceOf0=(base,mem)=>{ const out=[];
  for(let i=0;i<RAM_N;i++) if(i<0x100||i>=0x200) if(mem[i]!==base[i]) out.push(i);
  return out; };
const LEGSITE={1:{clamp:0xaeb4},2:{clamp:0xaed0},
  3:{neg:0xaee0,member:0xaf07,other:0xaf12},4:{neg:0xaf31,member:0xaf58,other:0xaf63}};
const legObs=(k,pcs)=>{ const S=new Set(pcs), out=[], L=LEGSITE[k];
  for(const name of Object.keys(L)) if(S.has(L[name])) out.push(name);
  return out.join("+")||"none"; };
/* ramPre＝外部已经种好的 RAM（扰动实验要带阴影，见 fix24/fix25）。
 * 只换「种」这一步：执行与取数路径与主网格完全同源，不许另写一份驱动。*/
function execMachine(ctx,ramPre){ const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const ram=ramPre?ramPre:Uint8Array.from(new Uint8Array(RAM_N));
  const pl=ramPre?plan(ctx):plant(ram,ctx);
  EA_K=ctx.k;                    /* 变址记账的归属（G14）*/
  IO_K=ctx.k;                    /* io 血缘记账的归属（G19，同一种形状）*/
  RUN_IO.length=0;               /* 一行＝一次运行（G20 的闭合判据靠它）*/
  const pg=ctx.pg||PG0, pgSave=pg.map((x,i)=>MACH.mmc3.prg[i]); setPrg(pg);
  const mem=MACH.bus.mem, cpu=MACH.cpu;
  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;
  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));
  const c=cellsOf(snap,snap[0x11],snap[0x12]);        /* 址一律用**跑前现场**算 */
  cpu.a=ctx.a&0xff; cpu.x=ctx.x&0xff; cpu.y=ctx.y&0xff; cpu.sp=ctx.sp&0xff;
  cpu.status=ctx.st&0xff; cpu.crashed=false;
  const b=MACH.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0; cpu.pc=m.entry;
  let steps=0,cls="budget",adv=null,xtgt=null; const pcs=[],stores=[];
  for(;;){ const pc=cpu.pc&0xffff;
    if(pc===ADVANCE){ cls="exit"; adv=cpu.a&0xff; xtgt=pc; break; }
    if(!m.nodeSet.has(pc)){ cls="left"; xtgt=pc; break; }
    if(cpu.crashed){ cls="crash"; xtgt=pc; break; }
    if(++steps>STEP_BUDGET){ cls="budget"; xtgt=pc; break; }
    pcs.push(pc); const site=SITE[m.k].get(pc);
    if(RUN_INT){ cls="intr"; break; }
    cpu.step();
    if(site){ const ea=eaOf(site,cpu);
      const dv=site.rmw?mem[ea]:(site.mn==="sta"?cpu.a:site.mn==="stx"?cpu.x:cpu.y);
      stores.push({ea,dv:dv&0xff}); } }
  setPrg(pgSave);
  const wface=faceOf0(snap,mem.subarray(RAM_LO,RAM_LO+RAM_N));
  const rb=(a)=>a<RAM_N?mem[a]:0xcd;
  return {cls,steps,adv:adv===null?(cpu.a&0xff):adv,xtgt,pcs,stores,merged:merge(stores),
    wface,status:cpu.status,sp:cpu.sp,aOut:cpu.a&0xff,xOut:cpu.x&0xff,yOut:cpu.y&0xff,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    r43:rb(c.s43),r4a:rb(c.s4a),r41e:rb(c.m41),r3e7:rb(c.s3e),
    r63a:rb(c.v6a),r63b:rb(c.v6b),r11:rb(0x11),r12:rb(0x12),
    legObs:legObs(m.k,pcs),spEntry:ctx.sp&0xff,intr:RUN_INT,
    clob:clobbers(ctx,snap,pl),cells:c}; }
/* ── 实现②：受限指令级模型（MODEL_OPS 内自己实现，越界即抛；个数见 head.coverDomain）──
 * 标志位布局与参照机一致：bit7 N／bit6 V／bit5 恒 1／bit4 b 影子／bit3 D／bit2 I／
 * **bit1 是 Z**／bit0 C（core/cpu/mos6502.js:65）。b/D/I 是体内没人写的透传位。
 * cmp 不碰 V；inc/iny 只碰 N,Z；adc/sbc 碰 N,V,Z,C（D=1 由 G12 拒判，不走十进制腿）。*/
const MODEL_OPS=new Set([0xa6,0xa4,0xa9,0xa0,0xa8,0xb5,0xbd,0xb1,0x85,0x95,0x9d,0x84,
  0x75,0xe5,0x29,0x45,0x5d,0xc5,0xc9,0xe6,0xc8,0x18,0x38,0x90,0xb0,0x10,0x30,0xf0,0xd0,0x4c]);
function execModel(ctx,ram0){ const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const ram=Uint8Array.from(ram0);
  const st={n:(ctx.st>>7)&1,v:(ctx.st>>6)&1,c:ctx.st&1,z:0,
    b:(ctx.st>>4)&1,d:(ctx.st>>3)&1,i:(ctx.st>>2)&1};
  let a=ctx.a&0xff,x=ctx.x&0xff,y=ctx.y&0xff,sp=ctx.sp&0xff,pc=m.entry,steps=0;
  const stores=[],tpath=[];
  const sz=(v)=>{v&=0xff;st.n=v>>7;st.z=v?0:1;return v;};
  /* add15：模型侧的**最小总线锁存**。只管一件事——"最后一次驱动总线的事务"，因为那正是 io 栅栏
   * 处要交出去的东西。次序照参照机记：取指（最后一个操作数字节）→ 间接读的指针低字节 → 指针高字节
   * → 目标读；写事务在 wr() 之后记。★它不是完整总线时序模型，除"栅栏处的上一条"以外不作任何主张。*/
  let lastTx={kind:"none",addr:0,v:0};
  const rdAbs=(at)=>{ if(at>=0x8000){ const v=romAt(ctx,at);
      lastTx={kind:"fetch",addr:at,v:v}; return v; }
    if(at>=MIRROR_TOP) throw Object.assign(new Error("IOFENCE 模型读到 io 区 $"+hex4(at)),
      {ioPred:{addr:at,v:lastTx.v,kind:lastTx.kind,tx:lastTx.addr}});
    const v=ram[at&MIRROR_MASK]; lastTx={kind:"read",addr:at,v:v}; return v; };
  const wr=(at,v)=>{ if(at>=RAM_N) throw new Error("IOFENCE 模型写进 io 区 $"+hex4(at));
    if(at<0x100||at>=0x200) stores.push({ea:at,dv:v&0xff}); ram[at]=v&0xff;
    lastTx={kind:"write",addr:at,v:v&0xff}; };   /* 写也算一条总线事务（add15）*/
  const br=(o)=>(pc+((o.rel<<24)>>24))&0xffff;
  for(;;){ if(pc===ADVANCE) break;
    if(!m.nodeSet.has(pc)) throw new Error("模型跑出本员节点集 $"+hex4(pc)
      +" 轨迹 "+tpath.slice(-24).join(" ")+" inp="+inpOf(ctx));
    if(steps>STEP_BUDGET) throw new Error("模型步数超 "+STEP_BUDGET+" 卡在 $"+hex4(pc)
      +" 轨迹 "+tpath.slice(-24).join(" ")+" inp="+inpOf(ctx));
    const o=decode(pc);
    lastTx={kind:"fetch",addr:(pc+o.len-1)&0xffff,v:romAt(ctx,(pc+o.len-1)&0xffff)};
    tpath.push(hex4(pc)); pc=(pc+o.len)&0xffff; steps++;
    if(!MODEL_OPS.has(o.op)) throw new Error("模型未转写的操作码 $"+hex(o.op)+"("+o.mn
      +") pc=$"+hex4(o.a)+" inp="+inpOf(ctx));
    switch(o.op){
      case 0xa6: x=sz(ram[o.zp]); break;                          /* ldx zp */
      case 0xa4: y=sz(ram[o.zp]); break;                          /* ldy zp */
      case 0xa9: a=sz(o.imm); break;                              /* lda # */
      case 0xa0: y=sz(o.imm); break;                              /* ldy # */
      case 0xa8: y=sz(a); break;                                  /* tay */
      case 0xb5: a=sz(ram[(o.zp+x)&0xff]); break;                 /* lda zp,X（回绕）*/
      case 0xbd: a=sz(rdAbs((o.addr+x)&0xffff)); break;           /* lda abs,X（不回绕）*/
      case 0xb1:{ const lo=ram[o.zp]; lastTx={kind:"read",addr:o.zp,v:lo};
        const hi=ram[(o.zp+1)&0xff]; lastTx={kind:"read",addr:(o.zp+1)&0xff,v:hi};
        const base=lo|(hi<<8);   /* lda (zp),Y：指针两格各读一次，次序＝低→高（add15 记账）*/
        a=sz(rdAbs((base+y)&0xffff)); break; }
      case 0x85: wr(o.zp,a); break;                               /* sta zp */
      case 0x95: wr((o.zp+x)&0xff,a); break;                      /* sta zp,X（回绕）*/
      case 0x9d: wr((o.addr+x)&0xffff,a); break;                  /* sta abs,X（不回绕）*/
      case 0x84: wr(o.zp,y); break;                               /* sty zp */
      case 0x75:{ const mm=ram[(o.zp+x)&0xff],t=a+mm+st.c;         /* adc zp,X */
        st.c=t>255?1:0; st.v=((~(a^mm)&(a^(t&0xff)))>>7)&1; a=sz(t); break; }
      case 0xe5:{ const mm=ram[o.zp],t=a+(~mm&0xff)+st.c;          /* sbc zp（与参照机同式）*/
        st.c=t>255?1:0; st.v=(((a^mm)&(a^(t&0xff)))>>7)&1; a=sz(t); break; }
      case 0x29:{ a=sz(a&o.imm); break; }                          /* and # */
      case 0x45:{ a=sz(a^ram[o.zp]); break; }                      /* eor zp（★异或，不是 and）*/
      case 0x5d:{ a=sz(a^rdAbs((o.addr+x)&0xffff)); break; }        /* eor abs,X */
      case 0xc5:{ const mm=ram[o.zp]; st.c=a>=mm?1:0; sz(a-mm); break; }   /* cmp zp */
      case 0xc9:{ const mm=o.imm; st.c=a>=mm?1:0; sz(a-mm); break; }       /* cmp #（不碰 V）*/
      case 0xe6:{ const nv=sz((ram[o.zp]+1)&0xff); ram[o.zp]=nv;   /* inc zp：只碰 N,Z */
        if(o.zp<0x100||o.zp>=0x200) stores.push({ea:o.zp,dv:nv}); break; }
      case 0xc8:{ y=sz((y+1)&0xff); break; }                       /* iny：只碰 N,Z */
      case 0x18: st.c=0; break;                                    /* clc */
      case 0x38: st.c=1; break;                                    /* sec */
      case 0x90: if(!st.c) pc=br(o); break;
      case 0xb0: if(st.c) pc=br(o); break;
      case 0x10: if(!st.n) pc=br(o); break;
      case 0x30: if(st.n) pc=br(o); break;
      case 0xf0: if(st.z) pc=br(o); break;
      case 0xd0: if(!st.z) pc=br(o); break;
      case 0x4c: pc=o.addr; break;
      default: throw new Error("不该到这里：$"+hex(o.op)); } }
  const wface=[]; for(let i=0;i<RAM_N;i++) if(i<0x100||i>=0x200) if(ram[i]!==ram0[i]) wface.push(i);
  const status=0x20|(st.n<<7)|(st.v<<6)|(st.b?0x10:0)|(st.d?8:0)|(st.i?4:0)|(st.z?2:0)|st.c;
  const snap=ram0, c=cellsOf(snap,snap[0x11],snap[0x12]);
  const rb=(at)=>at<RAM_N?ram[at]:0xcd;
  return {cls:"exit",steps,status,sp,aOut:a,xOut:x,yOut:y,adv:a&0xff,xtgt:ADVANCE,
    merged:merge(stores),stores,wface,tpath,
    p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],
    r43:rb(c.s43),r4a:rb(c.s4a),r41e:rb(c.m41),r3e7:rb(c.s3e),
    r63a:rb(c.v6a),r63b:rb(c.v6b),r11:rb(0x11),r12:rb(0x12),
    spEntry:ctx.sp&0xff,spEnd:sp}; }
/* ── 编码：inp（现场）／码（输出）─────────────────────────────────────────── */
const INP_FIELDS=[["k",2],["a",2],["st",2],["x",2],["y",2],["sp",2],["x11",2],["x12",2],
  ["f29",2],["f2a",2],["b2b",2],["b2c",2],["bfc",2],["s43",2],["s4a",2],["m41",2],["s3e",2],
  ["v6a",2],["v6b",2],["sb0",2],["sb1",2],["sb2",2],["sb3",2],["sb4",2],["sb5",2],["sb6",2],
  ["sb7",2],["seed",8],["flag",2],["pg0",2],["pg1",2],["pg2",2],["pg3",2]];
const INP_W=INP_FIELDS.reduce((n,f)=>n+f[1],0);
function inpOf(c){ return [hex(c.k),hex(c.a),hex(c.st),hex(c.x),hex(c.y),hex(c.sp),hex(c.x11),
  hex(c.x12),hex(c.f29),hex(c.f2a),hex(c.b2b),hex(c.b2c),hex(c.bfc),hex(c.s43),hex(c.s4a),
  hex(c.m41),hex(c.s3e),hex(c.v6a),hex(c.v6b),...c.sb.map((v)=>hex(v)),hex(c.seed,8),
  hex(c.flag),...(c.pg||PG0).map((v)=>hex(v))].join(""); }
if(INP_W!==inpOf(CTX()).length)
  throw new Error("inp 宽度自检失败："+inpOf(CTX()).length+"≠"+INP_W);
const CLS_CODE={exit:0,left:1,budget:2,crash:3,intr:4};
const CODE_FIELDS=[["cls",0,2],["steps",2,3],["status",5,2],["sp",7,2],["adv",9,2],
  ["aOut",11,2],["xOut",13,2],["yOut",15,2],["p29",17,2],["p2a",19,2],["p2b",21,2],["p2c",23,2],
  ["r43",25,2],["r4a",27,2],["r41e",29,2],["r3e7",31,2],["r63a",33,2],["r63b",35,2],
  ["r11",37,2],["r12",39,2],
  ["ea1",41,4],["dv1",45,2],["ea2",47,4],["dv2",51,2],["ea3",53,4],["dv3",57,2],
  ["ea4",59,4],["dv4",63,2],["face",65,17]];
const CODE_W=82;
{ let off=0; for(const [n,o,wd] of CODE_FIELDS){ if(o!==off)
      throw new Error("CODE_FIELDS 错位："+n+" 声明 "+o+" 应为 "+off); off=o+wd; }
  if(off!==CODE_W) throw new Error("CODE_FIELDS 总宽 "+off+"≠"+CODE_W); }
const COL_AT=[]; for(const [n,o,wd] of CODE_FIELDS) for(let i=0;i<wd;i++) COL_AT.push(n);
const FACE_SLOTS=4, MERGED_MAX=4;
let storeMerge=0, faceOverflow=0;
const obsFaceDigest=(w)=>{ let ax=0; for(const a of w) ax^=a;
  return "|OBS"+hex(w.length,4)+hex(ax,4)+"00000"; };
function codeOf(o,predicted){
  if(predicted&&o.wface.length>FACE_SLOTS){ faceOverflow++;
    throw new Error("预测点写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(",")); }
  const mp=new Map(); for(const s of o.merged) mp.set(s.ea,s.dv);
  const st=[...mp.entries()].map(([ea,dv])=>({ea,dv}));   /* ★values() 只有值，没有址 */
  if(st.length>MERGED_MAX) throw new Error("合并存写超出 "+MERGED_MAX+" 格");
  /* ★空槽填充必须与"有存写"的槽**等宽**（4hex 址＋2hex 值＝6）。此前写 "ffff"（4 字符）
   ⇒ 码长随存写槽数变化（76/78/80/82），CODE_FIELDS 的偏移表与 COL_AT 的列名从第一个
   缺失槽往后全部错位（fix37；P5c14 nestgrid.js:431 同段用的就是 6 字符）。*/
  const stx=[0,1,2,3].map((i)=>i<st.length?hex(st[i].ea,4)+hex(st[i].dv):"ffffff").join("");
  const face=predicted
    ?"|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("")
    :obsFaceDigest(o.wface);
  if(o.steps>0xfff) throw new Error("steps 超宽："+o.steps);
  const s=hex(CLS_CODE[o.cls])+hex(o.steps,3)+hex(o.status)+hex(o.sp)+hex(o.adv&0xff)
    +hex(o.aOut)+hex(o.xOut)+hex(o.yOut)+hex(o.p29)+hex(o.p2a)+hex(o.p2b)+hex(o.p2c)
    +hex(o.r43)+hex(o.r4a)+hex(o.r41e)+hex(o.r3e7)+hex(o.r63a)+hex(o.r63b)+hex(o.r11)+hex(o.r12)
    +stx+face;
  /* 宽度自检：CODE_FIELDS 只核过**声明**的偏移累加，从没核过这里**实际产出**的串长
   * ⇒ 填充抄短那阵子 14,188 个点全都安静地给出了短码（fix37）。这道检查的存在意义
   * 就是让"声明宽度"与"产出宽度"必须撞上，而不是留给下一批人去解析 golden 发现。*/
  if(s.length!==CODE_W) throw new Error("码长 "+s.length+"≠CODE_W "+CODE_W
    +"（列分布会错位，COL_AT 给出的差异列名不可信）");
  return s; }
/* ── 逐点判定 ─────────────────────────────────────────────────────────────── */
const fails=[],LAWBAD={clamp:0,member:0,streamIdx:0,xorsign:0,adv:0,face:0,route:0,
  domain:0,notExit:0};
const WIT={clamp:0,noclamp:0,lit:{},band:{},outside:0,leg:{},yset:{},xsign:{},
  zpwrap:0,abswide:0,alias:{},clob:{},v6distinct:0,v6same:0};
const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */
const IO_LINK=[];                 /* 同一个点的绑定行：机器实读序列＋模型侧预测（G20）*/
/* 镜像证人（add10）：P 落在镜像带且**进了判定域**的点。逐 (P,槽) 记一条，
 * 判定域＝模型与律都没抛 IOFENCE 且参照机出口类是 exit（one() 里只在 md/law 都在时加）。*/
const MIRROR_CASES=[];
/* 存写址的机器证人（add10b）：逐站记账（SITE 站点，站点覆盖全写面由 G8 判）里最大的那个
 * 总线址。写路径的围栏留在 RAM_N 这件事的全部依据就是它。*/
const WSTORE={max:0,at:"0000",n:0};
const OBS_WHY={}; const OBS_ALLOWED={io:1,intr:1};
const CLDIST={};                       /* 出口类分布：G10 与观察归属都读它 */
/* fix39：points＝**全部记录数**（判定＋观察），obsOnly 是其中属观察域的那部分
 * ⇒ 判定＝points−obsOnly。此前 points 只在判定点上累加（观察点在 return 前返回），
 * 而汇总行与 head.counts 又各减一次 obsOnly＝观察被减了两遍；golden 的 14200 条点行
 * ＝14196 判定＋4 观察，是产物自己揭出这句话不成立（fix37 同一发现方式）。
 * 下面那条 points===LAYER_POINTS.length 的硬自检是本段新加的，缺了它这两批都看不见。*/
let points=0,obsOnly=0,whyBad=0,storeFaceBad=0;
const MCOV={},BREDGE={},PATHBAD={};
for(const m of MEMBER_SPEC){ MCOV[m.k]=new Set(); BREDGE[m.k]=new Map(); PATHBAD[m.k]=0; }
const INC_SITE=0xaf88;                                  /* k4 的 `inc $2B` 站 */
const PTS=[];
const mmFacts=(mm)=>({cls:mm.cls,legObs:mm.legObs,merged:mm.merged,adv:mm.adv,
  aOut:mm.aOut,xOut:mm.xOut,yOut:mm.yOut,r41e:mm.r41e,r43:mm.r43,
  incExec:mm.pcs.includes(INC_SITE)});
/* 律 ⟺ 机器：一份判据，两处复用（one() 打分／G18 量故意错法）。 */
function lawChecks(m,law,f){ const bad={clamp:0,member:0,streamIdx:0,xorsign:0,adv:0,
  face:0,route:0};
  if(f.cls!=="exit") return bad;
  const hasLeg=(n)=>f.legObs.split("+").includes(n);
  if(m.clamped||m.advKind==="stream1"){
    if(law.result!==f.r41e) bad.clamp++;
    if(hasLeg("clamp")!==(law.leg==="clamp")) bad.clamp++; }
  else { const mv=f.merged.find((x)=>x.ea===law.stateAddr);
    if(!mv||mv.dv!==law.stateW) bad.streamIdx++;
    if(f.r43!==law.stateW) bad.streamIdx++;
    if(f.yOut!==law.y) bad.streamIdx++;
    if(hasLeg("member")!==(law.leg==="member")) bad.member++;
    if(hasLeg("neg")!==(law.leg==="neg")) bad.member++;
    if(m.k===4&&!hasLeg("neg")&&!hasLeg("member"))
      if(f.incExec!==(law.leg.endsWith("-pos"))) bad.xorsign++; }
  if(f.adv!==law.adv) bad.adv++;
  if(law.aOut!==f.aOut||law.xOut!==f.xOut||law.yOut!==f.yOut) bad.route++;
  const lm=[...law.merged].sort((a,b)=>a.ea-b.ea);
  const fm=[...f.merged].sort((a,b)=>a.ea-b.ea);
  if(lm.map((x)=>hex4(x.ea)+hex(x.dv)).join()!==fm.map((x)=>hex4(x.ea)+hex(x.dv)).join())
    bad.face++;
  return bad; }
/* 入口带十进制位＝本通道**拒判**：参照机在 D=1 下走十进制腿，受限模型只会按二进制算，
 * 两者本来就不是同一个函数，硬对拍只会对出假差异。守卫单独成函数，G12 才能直接量它
 * （走 one() 会把拒判点混进 points/PTS/MCOV，那等于用污染换一条通过）。*/
function assertJudgable(ctx){ if(ctx.st&0x08)
  throw new Error("入口 D=1 不判定（十进制模式未定义：参照机走十进制腿，模型只会按二进制算）"); }
function one(ctx){ assertJudgable(ctx);
  const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram,ctx);
  const mm=execMachine(ctx);
  for(const pc of mm.pcs){ MCOV[m.k].add(pc);
    if(!m.nodeSet.has(pc)) PATHBAD[m.k]++; }
  for(let i=0;i+1<mm.pcs.length;i++){ const o=decode(mm.pcs[i]);
    if(!(o.mn in BRMN)) continue;
    const taken=(mm.pcs[i+1]===((mm.pcs[i]+2+o.rel)&0xffff))?1:0;
    const key=hex(mm.pcs[i],4); const cur=BREDGE[m.k].get(key)||[0,0]; cur[taken]++;
    BREDGE[m.k].set(key,cur); }
  for(const c of mm.clob) WIT.clob[c]=(WIT.clob[c]||0)+1;
  for(const s of mm.stores){ WSTORE.n++;
    if(s.ea>WSTORE.max){ WSTORE.max=s.ea; WSTORE.at=hex4(s.ea); } }
  let md=null,law=null,why="predict";
  if(mm.intr){ why="intr"; OBS_WHY.intr=(OBS_WHY.intr||0)+1; }
  else {
    let lawIo=false,modelIo=false;
    try{ law=lawRoute(ctx,ram,0); }catch(e){ if(/^IOFENCE/.test(e.message)) lawIo=true; else throw e; }
    let mdIoPred=null;
    try{ md=execModel(ctx,ram); }catch(e){ if(/^IOFENCE/.test(e.message)){ modelIo=true;
        mdIoPred=e.ioPred||null; } else throw e; }   /* 栅栏照旧抛，预测只是顺带交出来 */
    if(lawIo!==modelIo) LAWBAD.domain++;              /* 两份独立实现连"能不能算"都要一致 */
    if(lawIo||modelIo){ why="io"; OBS_WHY.io=(OBS_WHY.io||0)+1; law=null; md=null;
      const PP=ram[0x29]|(ram[0x2a]<<8);
      IO_CASES.push({k:m.k,P:PP,cls:mm.cls});
      IO_LINK.push({k:m.k,P:PP,cls:mm.cls,both:lawIo&&modelIo,
        reads:RUN_IO.slice(),pred:mdIoPred}); } }
  CLDIST[mm.cls]=(CLDIST[mm.cls]||0)+1;
  const PFOR=ram[0x29]|(ram[0x2a]<<8);
  if(md&&law&&PFOR>=RAM_N&&PFOR<MIRROR_TOP)
    MIRROR_CASES.push({k:m.k,P:PFOR,clob:mm.clob.length});
  const cm=codeOf(mm,!!md);
  if(!md||!law){ if(md||law) throw new Error("模型与律的判定域不一致");
    obsOnly++; points++; if(!OBS_ALLOWED[why]) whyBad++;
    return {mm,md:null,law:null,cm,cd:null,why}; }   /* fix39：观察点也是一条记录 */
  const cd=codeOf(md,true), bad=[];
  for(let i=0;i<CODE_W;i++) if(cm[i]!==cd[i]) bad.push(i);
  if(cm!==cd) fails.push({k:m.k,inp:inpOf(ctx),cm,cd,bad});
  if(md.wface.map(hex4).join()!==mm.wface.map(hex4).join()) storeFaceBad++;
  if(mm.cls!=="exit") LAWBAD.notExit++;
  /* 闭式律 ⟺ 机器（第三份实现；址与值都由律自己算）
   * 比较逻辑抽进 lawChecks()，好让 G18 用**同一套**判据去量六种故意的错法，
   * 而不是另抄一遍——另抄一遍就会出现「正解过、错法也过」这种假可证伪。*/
  const f=mmFacts(mm);
  if(mm.cls==="exit"){ const v=lawChecks(m,law,f);
    for(const key of Object.keys(v)) LAWBAD[key]+=v[key];
    if(m.clamped||m.advKind==="stream1"){ if(law.leg==="clamp") WIT.clamp++; else WIT.noclamp++; }
    else { WIT.yset[m.k+":"+law.y]=(WIT.yset[m.k+":"+law.y]||0)+1;
      WIT.leg[m.k+":"+law.leg.split("-")[0]]=(WIT.leg[m.k+":"+law.leg.split("-")[0]]||0)+1;
      if(law.tested!==null&&law.hitKind==="lit"){ const key=hex(law.tested&0x7f);
        WIT.lit[key]=(WIT.lit[key]||0)+1; }
      else if(law.tested!==null&&law.hitKind==="band"){ const key=hex(law.tested&0x7f);
        WIT.band[key]=(WIT.band[key]||0)+1; }
      /* 带外证人：正腿里既不是字面量也不在带内。**不许**用"剩下的都是 outside"的减法——
       * 负腿的 tested 是 null，减法会把负腿混成带外证人。*/
      else if(law.tested!==null) WIT.outside++;
      if(m.k===4&&law.leg!=="neg"&&law.leg!=="member")
        WIT.xsign[law.leg]=(WIT.xsign[law.leg]||0)+1; } }
  /* 变址口径与别名证人（只对出口点算：这些址由现场算，未出口的现场不可信） */
  if(mm.cls==="exit"){ const X11=ram[0x11], X12=ram[0x12];
    if(m.k===1&&0xbf+X12>0xff) WIT.zpwrap++;
    if((m.k===3||m.k===4)&&(0x43+X11>0xff||0x4a+X11>0xff)) WIT.zpwrap++;
    if((m.k===1||m.k===2)&&0x041e+X11>=0x100) WIT.abswide++;
    if((m.k===3||m.k===4)&&0x03e7+X11>=0x100) WIT.abswide++;
    if(m.k===4&&0x0063+X11>=0x100) WIT.abswide++;
    if((m.k===3||m.k===4)&&(0x43+X11>0xff||0x4a+X11>0xff))
      WIT.alias[hex((0x43+X11)&0xff)]=(WIT.alias[hex((0x43+X11)&0xff)]||0)+1;
    if(m.k===4&&X11===X12) WIT.alias["v6a==v6b"]=(WIT.alias["v6a==v6b"]||0)+1;
    /* 反例方向：$0063,$11 与 $0063,$12 不是天生同一格——X11≠X12 时它们是两格。
     * 没有这一条，"别名能把两个操作数撞成同一格"就分不清是机器行为还是我种出来的。*/
    if(m.k===4){ if(mm.cells.v6a!==mm.cells.v6b) WIT.v6distinct++; else WIT.v6same++; } }
  PTS.push({k:m.k,ctx,f});
  points++;
  return {mm,md,law,cm,cd,bad,why}; }
/* 探针签名＝**决策类**输出。**故意不含** r 系/p 系透传观察列（见 add2 说明第三条），
 * 也不含任何"只是把入口值搬到出口"的列：它是 G11 无关性矩阵的数种数口径——
 * 82 列全码会把"某字段只搬动透传列"错判成活值（k3 不读 m41，但 r41e 列会变）。
 * 定义位置必须在层循环之前（const 不提升，写在后面会在层循环里撞 TDZ）。*/
const probeSig=(mm)=>[mm.cls,mm.steps,hex(mm.adv&0xff),hex(mm.aOut),hex(mm.xOut),hex(mm.yOut),
  hex(mm.status),mm.merged.map((x)=>hex4(x.ea)+"="+hex(x.dv)).join(" ")].join("|");
/* ── 层 ─────────────────────────────────────────────────────────────────────── */
const LAYERS=[],LAYER_POINTS=[];
/* 层的输出码集合只统计**预测点**；观察点另按原因归类公开（同 P5c14 口径）。 */
function layer(id){ LAYERS.push({id,pts:0,obs:0,codes:new Set(),decodes:new Set(),
    clobPts:0,advs:new Set(),why:{}});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx); cur.pts++;
    if(r.md){ cur.codes.add(r.cm); cur.advs.add(hex(r.mm.adv));
      /* 种植互撞的点上"改这一格"必然连带别的格 ⇒ 不进决策码种数（G15 单独公开它）*/
      if(r.mm.clob.length) cur.clobPts++;
      else cur.decodes.add(probeSig(r.mm)); }
    else { cur.obs++; cur.why[r.why]=(cur.why[r.why]||0)+1; }
    LAYER_POINTS.push(JSON.stringify({t:"p",layer:id,k:ctx.k,inp:inpOf(ctx),
      mcode:r.cm,rcode:r.cd,cls:r.mm.cls,why:r.why,leg:r.mm.legObs,
      steps:r.mm.steps,wfn:r.mm.wface.length,wf:r.mm.wface.map(hex4).join(","),
      path:r.mm.pcs.map((x)=>hex(x,4)).join(" ")}));
    return r; }; }
const F_ALL=FLAG.pat|FLAG.cell|FLAG.strm;
/* 每员一个 BASE 现场：让**else 腿**成为基准腿（k3/k4），这样 $03E7 比较、流字节
 * 装载、k4 的 xor 段都在基准路径上；负腿／成员腿由 S4A、S43 两条 256 扫覆盖。
 * 注意 X12=$02 ⇒ $bf,X 格=$C1，故意避开 $11/$12/$29/$2A/$2B/$2C，否则「BF 层对本员
 * 是死值」这条判据会因为别名而假报警。 */
const BASE={
  1:{k:1,x11:0x01,x12:0x02,f29:0x00,f2a:0x06,bfc:0x03,s43:0x00,s4a:0x00,m41:0x30,s3e:0x10,
     v6a:0x11,v6b:0x22,sb:[0x80,0x05,0x01,0x02,0x03,0x04,0x05,0x06]},
  2:{k:2,x11:0x01,x12:0x02,f29:0x00,f2a:0x06,bfc:0x03,s43:0x00,s4a:0x00,m41:0x30,s3e:0x10,
     v6a:0x11,v6b:0x22,sb:[0x80,0x05,0x01,0x02,0x03,0x04,0x05,0x06]},
  3:{k:3,x11:0x01,x12:0x02,f29:0x00,f2a:0x06,bfc:0x03,s43:0x01,s4a:0x00,m41:0x30,s3e:0x10,
     v6a:0x11,v6b:0x22,sb:[0x80,0x05,0x01,0x02,0x03,0x04,0x05,0x06]},
  4:{k:4,x11:0x01,x12:0x02,f29:0x00,f2a:0x06,bfc:0x03,s43:0x01,s4a:0x00,m41:0x30,s3e:0x10,
     v6a:0x11,v6b:0x22,sb:[0x80,0x05,0x01,0x02,0x03,0x04,0x05,0x06]}};
const BASEOF=(k,o)=>CTX(Object.assign({},BASE[k],o||{flag:F_ALL}));
const STAT64=[]; for(let i=0;i<64;i++)
  STAT64.push(0x20|((i&32)?0x80:0)|((i&16)?0x40:0)|((i&8)?0x10:0)|((i&4)?0x04:0)
    |((i&2)?0x02:0)|(i&1));
const SBV=[0x00,0x01,0x02,0x04,0x05,0x07,0x0f,0x10,0x11,0x20,0x40,0x7f,0x80,0xc0,0xfe,0xff];
const SW64=[...Array.from({length:32},(_,i)=>i),...Array.from({length:32},(_,i)=>0x80+i)];
const SPV=[0xfd,0x00,0x01,0x02,0x10,0x20,0x40,0x55,0x7f,0x80,0x99,0xaa,0xc0,0xe1,0xfe,0xff];
const XYV=[0x00,0x01,0x02,0x03,0x07,0x08,0x0f,0x10,0x20,0x3f,0x40,0x55,0x7f,0x80,0x81,0x8f,
  0x90,0xa0,0xb4,0xc0,0xc1,0xd0,0xe0,0xf0,0xf1,0xfb,0xfc,0xfd,0xfe,0xff];
const P2AV=[0x00,0x01,0x04,0x06,0x07,0x08,0x0a,0x40];
const PGV=[[4,5,14,15],[4,5,4,4],[4,5,5,15],[12,5,14,15]];
/* 别名靶：让 `$43,X` 的写回正好落在标量格／scratch 格上，或让 `$bf,X` 回绕到 $00 页 */
const ALIAS_X11=[0x00,0x01,0xbd,0xbe,0xc0,0xc9,0xca,0xce,0xd1,0xd7,0xe4,0xe8,0xf1,0xff];
const ALIAS_X12=[0x00,0x02,0x3f,0x40,0x41,0x4f,0x50,0x5f,0x63,0x7f,0x9d,0xc1,0xfe,0xff];
for(const m of MEMBER_SPEC){ const L=(id)=>layer(id+"@"+m.k); const B=(o)=>BASEOF(m.k,o);
  const f=L("ADV");   for(let a=0;a<256;a++) f(B({a}));
  const fx=L("XIN");  for(let x=0;x<256;x++) fx(B({x}));
  const fy=L("YIN");  for(let y=0;y<256;y++) fy(B({y}));
  const fxy=L("XY");  for(const x of XYV) for(const y of XYV) fxy(B({x,y}));
  const fs=L("SP");   for(const sp of SPV) fs(B({sp}));
  const fst=L("STAT");for(const st of STAT64) fst(B({st}));
  const f11=L("X11"); for(let v=0;v<256;v++) f11(B({x11:v}));
  const f12=L("X12"); for(let v=0;v<256;v++) f12(B({x12:v}));
  const fbf=L("BF");  for(const v of SW64) fbf(B({bfc:v}));
  const fm4=L("M41"); for(const v of SW64) fm4(B({m41:v}));
  const f43=L("S43"); for(let v=0;v<256;v++) f43(B({s43:v}));
  const f4a=L("S4A"); for(let v=0;v<256;v++) f4a(B({s4a:v}));
  const f3e=L("S3E"); for(const v of SW64) f3e(B({s3e:v}));
  /* 交叉层 S43X（add11）＝给 G14 的 $af0b／$af5c 两条无证人腿补证人。构造见
   * evidence/p5c15_producer_add11.py 的 docstring：X＝$11 装载，要越页就得 X≥$BD，而越页后
   * $43,X 与 $4a,X 两个回绕落点相差正好 7 ⇒ 把流块 P 摆到 $43,X 的落点上（P＝X−$BD），
   * sb[0] 给成员值、sb[7] 给 bit7=0，三条条件才同时成立。
   * 诚实边界：本层的点**没有**同格的非越页对照组——非越页一侧要求 $43+X≤$FF，那时落点
   * 落在不受控的 RAM 上，本工具的 ctx 给不出那个值。所以"越页/不越页"的对照来自同站的
   * 另一条腿与既有 399 点，不来自本层内部。*/
  if(m.k===3||m.k===4){ const fsx=L("S43X");
    for(const [x11v,carr] of [[0xfd,0x4c],[0xfe,0x44],[0xff,0x18],
                              [0xfd,0x0d],[0xfd,0x03],[0xfd,0x05]]){
      const sb=BASE[m.k].sb.slice(); sb[0]=carr; sb[7]=0x00;
      fsx(B({x11:x11v,f29:(x11v-0xbd)&0xff,f2a:0x00,sb})); } }

  const f6a=L("V6A"); for(const v of SW64) f6a(B({v6a:v}));
  const f6b=L("V6B"); for(const v of SW64) f6b(B({v6b:v}));
  /* 交互层：比较腿（$03E7,x vs 流[1]）× xor 极性（$0063,$11^$0063,$12^流[0]）。
   * 这两件事共用同一条 else 腿，单参数层扫不出交叉——G6 的两个极性证人靠这层补齐。*/
  if(m.k===4){ const fp2=L("POL");
    for(const s3ev of [0x00,0x04,0x05,0x10]) for(const v6av of [0x11,0x91])
      fp2(B({s3e:s3ev,v6a:v6av})); }
  for(let y=0;y<STREAM_N;y++){ const fsb=L("SB"+y);
    for(const v of SBV){ const sb=BASE[m.k].sb.slice(); sb[y]=v; fsb(B({sb})); } }
  const fp=L("P29");  for(let v=0;v<256;v++) fp(B({f29:v}));
  const fpa=L("P2A"); for(const v of P2AV) fpa(B({f2a:v}));
  const fa=L("ALIAS");for(const v of ALIAS_X11) fa(B({x11:v}));
  const fa2=L("ALIAS2");for(const v of ALIAS_X12) fa2(B({x12:v}));
  const fpg=L("PG");  for(const g of PGV){ if(g[1]!==5)
      throw new Error("PG 层会改变家族本体所在 bank，口径不成立");
    if(pgOf(g,m.entry)!==m.entry) throw new Error("PG 层入口映射不等于逻辑址");
    fpg(B({pg:g})); }
  const fj=L("JUNK"); for(let i=0;i<32;i++)
    fj(B({seed:SEED0+i*7919})); }
/* ── 探针机制：判据由**律**声明，参照机只当证人 ──────────────────────────────
 * G9 的读集闭合与 G17 的 status 透传都跑在这套探针上。探针不是随机点：
 * 每个探针把**一条腿**钉死（负腿／成员腿／lt／ge／钳零／不钳／各个流下标），
 * 于是"这条路径读了哪些格"是一个可反驳的命题，而不是全网格的统计平均。*/
const CLASSES=["zp11","zp12","zp29","zp2a","zp2b","zp2c","bf","s43","s4a","m41","s3e",
  "v6a","v6b","st0","st1","st2","st3","st4","st5","st6","st7"];
/* 类名 → CTX 字段名。种植按类登记（plan 里的 intend），扰动按同一张表反查字段，
 * 两者必须同源，否则"我以为改的是这一格"与"机器读到的这一格"会分家（见 fix12）。*/
const PERT_FIELD={zp11:"x11",zp12:"x12",zp29:"f29",zp2a:"f2a",zp2b:"b2b",zp2c:"b2c",
  bf:"bfc",s43:"s43",s4a:"s4a",m41:"m41",s3e:"s3e",v6a:"v6a",v6b:"v6b"};
/* 每员**读集契约**（律侧声明；机器只当证人）：cells 与流下标两套分别立，
 * 因为流下标由腿决定（k3 读 {1,2,3,4,5}，k4 多一个 流[0] 与 6/7 ⇒ {0..7} 全体）。
 * 这条契约是 k3 与 k4 "同形但不等价"最省事的判别面：k3 从不读流第 0 字节。*/
const READABLE={
  1:{cells:["zp11","zp12","zp29","zp2a","bf","m41"],st:[0,1,2,3,4,5,6,7]},
  2:{cells:["zp11","zp29","zp2a","m41"],st:[1]},
  3:{cells:["zp11","zp29","zp2a","s4a","s43","s3e"],st:[1,2,3,4,5]},
  /* k4 的 zp12 是 $af7f `ldx $12`——读来当 $0063,X 的 X 用。契约首版漏登记，
   * 由 G9 的三方对表（律读∧机器证实，契约说没读）抓出来，按机器改契约。*/
  4:{cells:["zp11","zp12","zp29","zp2a","s4a","s43","s3e","v6a","v6b"],st:[0,1,2,3,4,5,6,7]}};
/* 探针集：每条腿一个，外加"钳零／不钳"与"inc／不 inc"两个极性。
 * 注意 k4 的四条 else 腿探针必须**同时**给 sb0——xor 式是 流[0]^$0063,$11^$0063,$12，
 * 只改 v6a 也能翻极性，但那样 st0 就永远是 dead，G9 的 st 覆盖会假报警。*/
const PROBES={
  1:[{tag:"y0",bfc:0xfe},{tag:"y1",bfc:0xff},{tag:"y2",bfc:0x00},{tag:"y3",bfc:0x01},
     {tag:"y4",bfc:0x02},{tag:"y5",bfc:0x03},{tag:"y6",bfc:0x04},{tag:"y7",bfc:0x05},
     {tag:"clamp",bfc:0x03,m41:0x02},{tag:"noclamp",bfc:0x03,m41:0x40},
     {tag:"wrap12",x12:0x50},{tag:"alias11",x12:0x52}],   /* $bf,$12=$bf+$52→$11 */
  2:[{tag:"noclamp",m41:0x30},{tag:"clamp",m41:0x01},
     {tag:"alias11",x11:0xce}],                             /* $43,$11=$43+$ce→$11 */
  3:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x4c},{tag:"band",s43:0x05},
     {tag:"lt",s43:0x01,s3e:0x00},{tag:"ge",s43:0x01,s3e:0x10},
     {tag:"band6",s43:0x06},{tag:"band2",s43:0x02},{tag:"mask7f",s43:0xcc},
     {tag:"wrap11",x11:0xc9},{tag:"alias11",x11:0xce}],   /* 同上：零页变址回绕进 $11 */
  4:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x44},{tag:"band",s43:0x03},
     {tag:"lt-inc",s43:0x01,s3e:0x00,sb0:0x80},{tag:"lt-ninc",s43:0x01,s3e:0x00,sb0:0x02},
     {tag:"ge-inc",s43:0x01,s3e:0x10,sb0:0x80},{tag:"ge-ninc",s43:0x01,s3e:0x10,sb0:0x02},
     {tag:"band6",s43:0x06},{tag:"band2",s43:0x02},{tag:"mask7f",s43:0xcc},
     {tag:"wrap11",x11:0xc9},{tag:"alias11",x11:0xce}]};
const probeCtx=(k,over)=>{ const o=Object.assign({},BASE[k],over||{});
  o.k=k; o.flag=F_ALL; if(o.sb0!==undefined){ o.sb=o.sb.slice(); o.sb[0]=o.sb0; delete o.sb0; }
  return CTX(o); };
function probePoint(k,over){ const ctx=probeCtx(k,over);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); const pl=plant(ram,ctx);
  const law=lawRoute(ctx,ram,0), mm=execMachine(ctx);
  return {ctx,ram,pl,law,mm,sig:probeSig(mm)}; }
/* 探针矩阵：逐探针 × 逐类。同址类别豁免（扰动的是同一格，vary/dead 都不成立）。*/
/* 扰动集。"读过"＝至少一种有反应；"没读"＝三种都无反应。
 * 单一扰动不够——钉腿的探针里扰动经常保持那位不变（fix23）。
 * 指针/索引类另用大步长：阴影落点必须与基流块不重叠（fix24 ②）。*/
const STD_DELTAS=[["xor5a",(v)=>v^0x5a],["plus1",(v)=>(v+1)&0xff],["xor80",(v)=>v^0x80]];
const PTR_DELTAS=[["xor5a",(v)=>v^0x5a],["plus10",(v)=>(v+0x10)&0xff],["xor80",(v)=>v^0x80]];
const PTR_CLASSES=new Set(["zp29","zp12"]);
const deltasOf=(cls)=>PTR_CLASSES.has(cls)?PTR_DELTAS:STD_DELTAS;
/* 阴影种植：把"扰动后的址会落到哪里"填成**与基值不同**的内容。
 * 没有它，$29/$12 在这套"种植跟着址走"的口径下内容不可观测（fix24 ②）。
 * 阴影只按**基线**算址，且必须落在基线读不到的地方——后者由 shadowBaseBad 自检。*/
function shadowPlant(ram,base,cls,mk){
  if(cls==="zp29"){ for(const [,fn] of PTR_DELTAS){
      const P=((fn(base.f29))|(base.f2a<<8))&0xffff;
      /* add10：扰动必须打在**读路径真正会读的那个格**上（镜像目标），否则打在没人读的
       * $0800 上，G9 会拿"没反应"判成"律读错了"——那是我自己造的假违例。*/
      for(let y=0;y<STREAM_N;y++){ const a=mirAddr((P+y)&0xffff);
        if(a<RAM_N) ram[a]=base.sb[y]^0xa5; } } }
  else if(cls==="zp12"){
      /* 同一个索引格在两家驱动**不同寻址**：k1 是 $bf,X 零页变址，
       * k4 是 $af7f ldx $12 之后的 $0063,X 绝对变址 ⇒ 阴影按成员分开种。*/
      for(const [,fn] of PTR_DELTAS){
        if(mk===1) ram[(0xbf+fn(base.x12))&0xff]=base.bfc^0xa5;
        if(mk===4) ram[(0x0063+fn(base.x12))&0xffff]=base.v6b^0xa5; } } }
function perturbedSig(base,cls,fn){ const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});
  if(cls.startsWith("st")) c2.sb[+cls.slice(2)]=fn(c2.sb[+cls.slice(2)]);
  else c2[PERT_FIELD[cls]]=fn(c2[PERT_FIELD[cls]]);
  const ram2=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram2,c2);
  shadowPlant(ram2,base.ctx,cls,base.ctx.k);
  return probeSig(execMachine(c2,ram2)); }
const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,shadowBaseBad:0,
  aliasSkipPer:{},deadBadList:[],inertList:[],perProbe:[]};
const READSEEN={}; const READLAW={};
for(const m of MEMBER_SPEC){ const seen=READSEEN[m.k]=new Set();
  const lawCls=READLAW[m.k]=new Set();
  for(const pr of PROBES[m.k]){ const base=probePoint(m.k,pr);
    const rdSet=new Set(base.law.reads);
    const addrOf=(cls)=>{ const e=base.pl.intend.get(cls); return e?e[0]:null; };
    const byAddr=new Map();
    for(const cls of CLASSES){ const a=addrOf(cls); if(a===null) continue;
      if(!byAddr.has(a)) byAddr.set(a,[]); byAddr.get(a).push(cls); }
    let pv=0,pd=0,pi=0;
    for(const cls of CLASSES){ const a=addrOf(cls);
      if(a===null||a>=RAM_N){ PERTSTAT.unplanted++; continue; }
      if((byAddr.get(a)||[]).length>1){ PERTSTAT.aliasSkip++;
        PERTSTAT.aliasSkipPer[m.k]=(PERTSTAT.aliasSkipPer[m.k]||0)+1; continue; }
      const want=rdSet.has(a);
      if(want) lawCls.add(cls);
      /* 扰动写在**基现场**上：值就是机器将要读到的值（fix12 立的口径）*/
      let effects=0;
      if(PTR_CLASSES.has(cls)){        /* 自检：阴影本身不许改变基线（种在基线读不到的址）*/
        const ramS=Uint8Array.from(new Uint8Array(RAM_N)); plant(ramS,base.ctx);
        shadowPlant(ramS,base.ctx,cls,base.ctx.k);
        if(probeSig(execMachine(base.ctx,ramS))!==base.sig) PERTSTAT.shadowBaseBad++; }
      for(const [dname,fn] of deltasOf(cls)){
        if(perturbedSig(base,cls,fn)!==base.sig) effects++;
        PERTSTAT.runs++; }
      if(!want&&effects>0){ PERTSTAT.deadBad++;
        PERTSTAT.deadBadList.push("k"+m.k+"/"+pr.tag+"/"+cls+"("+effects+"/3)"); }
      else if(!want) { PERTSTAT.deadOk++; pd++; }
      else if(effects>0){ seen.add(cls); pv++; }
      else { PERTSTAT.inert++; pi++;
        PERTSTAT.inertList.push("k"+m.k+"/"+pr.tag+"/"+cls); }
      }
    PERTSTAT.perProbe.push({k:m.k,tag:pr.tag,leg:base.law.leg,cls:base.mm.cls,
      vary:pv,dead:pd,inert:pi}); } }
/* (c) 三方对表：手写契约 ⟺ 律自己的读集 ⟺ 机器证实的读集。
 * 三个都不许有差额：契约是"我以为这四位各读什么"，律是"我写出来的读集"，
 * 机器是"扰动实验看到的读集"。任何两个相同、第三个不同，都说明还有一处没对齐。*/
const READ_CONTRACT={}; const READ_CONTRACT_BAD=[];
for(const m of MEMBER_SPEC){ const want=READABLE[m.k].cells.concat(
    READABLE[m.k].st.map((y)=>"st"+y)).sort();
  const law=[...READLAW[m.k]].sort(); const seen=[...READSEEN[m.k]].sort();
  const diff=(a,b)=>a.filter((x)=>!b.includes(x));
  READ_CONTRACT[m.k]={want,law,seen,
    law_minus_want:diff(law,want),want_minus_law:diff(want,law),
    seen_minus_law:diff(seen,law),law_minus_seen:diff(law,seen)};
  const c=READ_CONTRACT[m.k];
  for(const key of ["law_minus_want","want_minus_law","seen_minus_law","law_minus_seen"])
    if(c[key].length) READ_CONTRACT_BAD.push("k"+m.k+" "+key+"["+c[key].join(",")+"]"); }
/* ── G17 status 位分类（本批重做）：逐(探针×位) 三分类 ＋ 写作集双向预测 ────────
 * 旧块的两处硬伤（登记，不遮掩）：
 *   ① 算完没有闸门读它 ⇒ "status 位透传"这句话从没被判过一次（判据没接线＝判据不存在）；
 *   ② 声明 PASSTHRU_DECL 按**成员**登记透传集，把 C 列进 k3/k4：实测 C 只在 neg 探针
 *     （那条腿体内根本没有 cmp——cmp 在参照机里写 N/Z/C，core/cpu/mos6502.js:125）上透传，
 *     成员级聚合里 C 既非全透传也非全覆写 ⇒ 接上闸门就会红。它一直安静躺着，正是因为 ①。
 *     教训＝透传是**逐(探针×位)**的性质，不是成员的性质。
 * 三分类口径。同一探针把除这一位以外的输入全钉死 ⇒ 出口位必是入口各位的函数，于是三类穷尽：
 *   pass  ＝64 行出口位恒等入口位（这位在这条路上根本没人写）
 *   const ＝出口位对所有入口位都不变（体内把它覆写成定值）
 *   dep   ＝其余；dep 必须把"到底随哪一位变"的依赖集 D 算出来登记——受别的入口位驱动
 *            与受它自己驱动是两件事，不许只登记"变了"。
 * 预测侧＝第二份口径，不看实测：OP_WRITES 逐条对着参照机抄，再按该探针 64 行**各自实际
 * 走过的指令序列**算：
 *   路上没有这位的写手                ⇒ 实测必须 pass  ← 双向：漏登记与多登记都会红
 *   最后一个写手不吃标志位            ⇒ 必须 const
 *   最后一个写手吃标志位，但该标志在本次执行里已被体内指令先立起来 ⇒ 仍必须 const（local）
 *   最后一个写手吃标志位且该标志回溯到入口                    ⇒ 三档都可能（fed，唯一允许 dep 的档）
 * ★fix35：把"吃标志位"一档拆成 local／fed 之后，判据是**变严**不是变松——本带实测全部落在
 *   local（k1 的 adc 前一条是 clc，k1/k2 的 sbc 前一条是 sec，k3/k4 没有 adc/sbc），
 *   于是 dep 档零证人这件事有了机器依据（FEDROWS===0），而不是一句"本带没扫到"。
 * 另有两条现场检查：入口位还能决定**走哪条路**（分支读标志位）⇒ 逐探针比 64 行的执行序
 * 签名、逐位比逐行预测；不一致即 pathDrift，声明默认空集，出现即红、悬空也红。*/
const BITNAME={7:"N",6:"V",4:"b",2:"I",1:"Z",0:"C"};
const BITSCAN=[7,6,4,2,1,0];
/* 不可观测位必须点名，不能靠"没扫"蒙过去：*/
const BIT_BLIND={5:"入口位恒置 1（STAT64 也恒 1）⇒ 这一位上透传与覆写不可分辨",
  3:"D=1 由 G12 在入口拒判 ⇒ 本扫描的 64 个入口里根本没有 D=1 点"};
/* 写作声明：逐条对着 core/cpu/mos6502.js 抄——adc/sbc:110-123 写 N,V,Z,C **且读 C**；
 * cmp:125 写 N,Z,C；nz() 系（lda/ldx/ldy/and/ora/eor/inc/dec）只写 N,Z；clc/sec 写 C；
 * cli/sei 写 I；sta/stx/sty/分支/jmp/纯转移不碰标志。按助记符登记在本通道是安全的：
 * ASL/ROL 这类"寄存器形式与内存形式行为不同"的助记符根本不在四员体内。
 * ★这份表说的是"这类指令会碰哪几位"，不是实测摘要：碰没碰到由上面的双向判据打分。*/
const OP_WRITES={lda:"NZ",ldx:"NZ",ldy:"NZ",and:"NZ",eor:"NZ",ora:"NZ",inc:"NZ",dec:"NZ",
  cmp:"NZC",adc:"NVZC",sbc:"NVZC",sec:"C",clc:"C",sei:"I",cli:"I",bit:"NZV",
  sta:"",stx:"",sty:"",bpl:"",bmi:"",bvc:"",bvs:"",bcc:"",bcs:"",beq:"",bne:"",
  tay:"",tax:"",txa:"",tya:"",iny:"",dey:"",inx:"",dex:"",jmp:""};
/* 把标志位当**输入**吃进算术的只有这几条（四员体内只有 adc/sbc）——这是"出口位随入口位
 * 变"在机器侧唯一合法的出处。mos6502.js:110-123 里 adc/sbc 读 this.c。*/
const OP_READS_FLAG={adc:"C",sbc:"C",rol:"C",ror:"C"};
/* 一条吃标志位的指令，它吃的那个标志是**从哪来的**：从这条指令往回扫本次执行序，先碰到
 * 写该标志位的指令＝体内立起来（入口值早就没了）；一路扫到头＝来自入口。这条回溯把
 * "体内有 adc/sbc"与"入口标志位真的进了算术"分成两件事——此前混成一件，于是 dep 档
 * 零证人看起来像漏扫，实际上是结构不可达。*/
function fedOps(ops){ const out=[];
  ops.forEach((mn,j)=>{ const F=OP_READS_FLAG[mn]; if(!F) return;
    for(let k=j-1;k>=0;k--) if(OP_WRITES[ops[k]].indexOf(F)>=0) return;
    out.push(mn+"@"+j); }); return out; }
/* 静态句式的机器核：本带每次执行 adc/sbc，前一条执行到的指令是否无条件写 C。
 * 成立才有资格说"$aea2 clc／$aeaf·$aecb sec 挡在前面"，否则那句只是背反汇编。*/
const UNCOND_C={clc:1,sec:1};
/* 逐行预测用的路径漂移声明（默认空集＝本带每条探针的 64 个入口必须走同一条路）*/
const DRIFT_DECL={};
/* 三分类里某一类零证人的登记（应空：三类都必须有证人，否则那一档是空转判据）*/
const CLASS_ZERO_DECL={};
const STATROWS={}; const EXECD_MN=new Set();
let STATRUN=0, STATEXITBAD=0, FEDROWS=0, FEEDOPROWS=0, FEDADJBAD=0;
for(const m of MEMBER_SPEC){ const prs=[];
  for(const pr of PROBES[m.k]){ const rows=STAT64.map((st)=>{
      const mm=execMachine(probeCtx(m.k,Object.assign({},pr,{st}))); STATRUN++;
      if(mm.cls!=="exit") STATEXITBAD++;
      const ops=mm.pcs.map((pc)=>{ const mn=decode(pc).mn;
        if(!(mn in OP_WRITES))
          throw new Error("OP_WRITES 没覆盖执行到的助记符 "+mn+"（k"+m.k+" $"+hex4(pc)+"）");
        EXECD_MN.add(mn); return mn; });
      const fedL=fedOps(ops); FEDROWS+=fedL.length; FEEDOPROWS+=ops.filter((mn)=>OP_READS_FLAG[mn]).length;
      ops.forEach((mn,j)=>{ if(OP_READS_FLAG[mn]&&(j<1||!UNCOND_C[ops[j-1]])) FEDADJBAD++; });
      return {st,out:mm.status,ops,fed:fedL}; });
    prs.push({tag:pr.tag,rows}); }
  STATROWS[m.k]=prs; }
const STATROWS_OUT=[]; const STAT_BAD=[]; let STAT_DRIFT=0;
const WRIT_LASTWIT={};              /* "助记符/位"→它作为该位**最后**写手的判决行数（登记用）*/
for(const m of MEMBER_SPEC) for(const pr of STATROWS[m.k]){
  const bySt={}; for(const r of pr.rows) bySt[r.st]=r;
  const sigs=new Set(pr.rows.map((r)=>r.ops.join(" ")));
  const pkey="k"+m.k+"/"+pr.tag+"/路径";
  if(sigs.size!==1){ STAT_DRIFT++;
    if(!DRIFT_DECL[pkey]) STAT_BAD.push(pkey+" 64 个入口走出 "+sigs.size
      +" 条不同执行序（分支读了来自入口的标志位）⇒ 按位三分类对这个探针不成立，"+
      "要放行必须先在这里登记并说明是哪条分支读的哪一位"); continue; }
  for(const bit of BITSCAN){ const nm=BITNAME[bit]; const key="k"+m.k+"/"+pr.tag+"/"+nm;
    const ob=(r)=>(r.out>>bit)&1;
    const D=BITSCAN.filter((pt)=>pr.rows.some((r)=>ob(r)!==ob(bySt[r.st^(1<<pt)])));
    const isPass=pr.rows.every((r)=>ob(r)===((r.st>>bit)&1));
    const cls=isPass?"pass":(D.length===0?"const":"dep");
    if(isPass&&(D.length!==1||D[0]!==bit)) STAT_BAD.push(key
      +" 自称透传但依赖集="+JSON.stringify(D)+"（恒等式自己不自洽）");
    const lwOf=(r)=>{ let lw=-1; r.ops.forEach((mn,j)=>{ if(OP_WRITES[mn].indexOf(nm)>=0) lw=j; });
      return lw; };
    /* 逐行预测（四档）。回溯只看**最后一个写手**：更早的吃标志位指令的输出会被后面的写手盖掉，
     * 它进不进算术与这位的出口值无关——这一点写清，否则又会退回 fix35 之前那种粗档。*/
    const preds=[...new Set(pr.rows.map((r)=>{ const lw=lwOf(r);
      if(lw<0) return "pass";
      if(!OP_READS_FLAG[r.ops[lw]]) return "const";
      const F=OP_READS_FLAG[r.ops[lw]];
      for(let k=lw-1;k>=0;k--) if(OP_WRITES[r.ops[k]].indexOf(F)>=0) return "local";
      return "fed"; }))];
    if(preds.length!==1){ STAT_DRIFT++;
      if(!DRIFT_DECL[key]) STAT_BAD.push(key+" 逐行预测不唯一 "+JSON.stringify(preds)
        +"（该位有没有写手、或写手吃的标志来自哪里，随入口位而变）"); continue; }
    const pred=preds[0];
    if(pred==="pass"&&cls!=="pass") STAT_BAD.push(key+" 预测没人写这位，实测 "+cls
      +" 依赖集 "+JSON.stringify(D)+"＝OP_WRITES 漏登记写手（或体内有没进白名单的写标志位指令）");
    if((pred==="const"||pred==="local")&&cls!=="const") STAT_BAD.push(key+" 预测覆写恒定（"
      +pred+"），实测 "+cls+" 依赖集 "+JSON.stringify(D)+"＝写手吃的标志其实来自入口，"
      +"回溯口径或 OP_WRITES 有问题");
    if(cls==="dep"&&D.join()!=="C") STAT_BAD.push(key+" dep 的依赖集 "+JSON.stringify(D)
      +" 越出 {C}：体内除 adc/sbc 读 C 之外没有别的东西把入口标志位吃进算术");
    for(const mn of new Set(pr.rows.map((r)=>r.ops[lwOf(r)]).filter((x)=>x)))
      WRIT_LASTWIT[mn+"/"+nm]=(WRIT_LASTWIT[mn+"/"+nm]||0)+1;
    STATROWS_OUT.push({k:m.k,tag:pr.tag,bit:nm,cls,pred,D:D.slice(),
      constVal:cls==="const"?[...new Set(pr.rows.map(ob))][0]:null}); } }
/* fix36：此处原有 STAT_BAD.splice(0,STAT_BAD.length)（fix35 自造）已删除。
 * 它会把前面所有已累积违例清空，而 G17 的判据就是这张表为空 ⇒ 判据被自己作废。
 * STAT_BAD 从这里继续累积后面的"零证人"检查，中途不清空。*/
const PRED_WIT={},CLS_WIT={pass:0,const:0,dep:0};
for(const r of STATROWS_OUT){ PRED_WIT[r.pred]=(PRED_WIT[r.pred]||0)+1; CLS_WIT[r.cls]++; }
/* dep 零证人只有在"FEDROWS===0"时才允许登记：这一句的成立条件挂在机器数上，
 * FEDROWS 一变，同一个位置立刻从登记变成违例（登记不许变成永久豁免）。*/
if(!CLS_WIT.dep&&FEDROWS===0) CLASS_ZERO_DECL.dep="本带执行到 adc/sbc 共 "+FEEDOPROWS
  +" 次，入口标志位喂进去的 "+FEDROWS+" 次，且相邻核不成立 "+FEDADJBAD
  +" 次（k1 adc $aea3 前一条是 clc $aea2；k1 sbc $aeb0／k2 sbc $aecc 前一条是 sec；"
  +"k3/k4 体内无 adc/sbc）⇒ 入口标志位结构上进不了算术，dep 档不可达＝不是漏扫";
for(const c of Object.keys(CLS_WIT)) if(!CLS_WIT[c]&&!CLASS_ZERO_DECL[c])
  STAT_BAD.push("三分类里的 "+c+" 类零证人＝那一档是空转判据（要么补探针，要么显式登记为什么本带走不到）");
/* 写作声明的覆盖面拆两档：本带**没执行到**的助记符（声明覆盖面）与执行到了但从未成为
 * 任何一位**最后写手**的条目（判据覆盖面）。都只登记不判据（与 G11_FULLMIS 同口径）。*/
const WRIT_NOTUSED=Object.keys(OP_WRITES).filter((mn)=>!EXECD_MN.has(mn));
const WRIT_NOLASTWIT=[]; for(const mn of Object.keys(OP_WRITES)) for(const nm of OP_WRITES[mn])
  if(EXECD_MN.has(mn)&&!WRIT_LASTWIT[mn+"/"+nm]) WRIT_NOLASTWIT.push(mn+"/"+nm);
const PASS_BY={}; for(const m of MEMBER_SPEC){ PASS_BY[m.k]={};
  for(const bit of BITSCAN){ const nm=BITNAME[bit];
    PASS_BY[m.k][nm]=STATROWS_OUT.filter((r)=>r.k===m.k&&r.bit===nm&&r.cls==="pass")
      .map((r)=>r.tag); } }
const PROBES_N17=MEMBER_SPEC.reduce((a,m)=>a+PROBES[m.k].length,0);
/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const G=[]; const gate=(id,ok,note)=>{ G.push({id,ok,note}); return ok; };
/* G0 静态自证。判别式**在本工具里重新算一遍**（不是抄 arithshape 的结论）：
 * 本工具的 walk 遇到 jsr 就停（jsr 那条指令本身进节点集），
 * arithshape 的 walk 越过 jsr 续走——两版对"体内有没有 jsr"必须给同一个答案，
 * 否则四员的立论就只有一份证据。 */
const DISC=[]; for(let k=0;k<TBL_N;k++){ const w=walk(TBL_ENTRY[k]);
  let hasJsr=false; const refs=new Set();
  for(const pc of w.pcs){ const o=decode(pc); if(o.mn==="jsr") hasJsr=true;
    if((o.md==="A"||o.md==="B")&&(o.addr===0x03e7||o.addr===0x041e)) refs.add(hex4(o.addr)); }
  DISC.push({k,nodes:w.pcs.length,hasJsr,rts:w.pcs.some((pc)=>decode(pc).mn==="rts"),
    refs:[...refs].sort(),hit:!hasJsr&&refs.size>0}); }
const DISC_SEL=DISC.filter((d)=>d.hit).map((d)=>d.k);
/* 覆盖域＝已入库 tools/arithshape.js 对本族四员现扫的集合（p5c15_shape.txt），不是本批新约。
 * 它是"受限模型与闭式律的覆盖域"：用到的 op 必须全在域内，否则 G2/G3..G8 的"全覆盖"不成立。
 * ★两个量别混（fix38）：WHITELIST＝静态用到的 op；MODEL_OPS＝模型实现到的 op（超集，
 *   多出来的那些在本带没有证人，所以它**不能**当"全覆盖"的凭据）。读数在 G0 与 head.coverDomain。*/
const WHITELIST=new Set(("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"
  +" c5 c8 c9 e5 e6 f0").split(" "));   /* ★括号：split 绑得比 + 紧（见 fix19）*/
const OPS_OUTSIDE=OPS_USED.filter((mn)=>!OFF_OK({mn}));
/* ★白名单是**操作码**集合：直接从节点集收 op，不经助记符反查（一个助记符多个 op）*/
const OPS_USED_OP=[...new Set(MEMBER_SPEC.flatMap((m)=>m.pcs.map((pc)=>PRG[pc])))].sort((a,b)=>a-b);
const OPS_OUTSIDE_OP=OPS_USED_OP.filter((op)=>!WHITELIST.has(hex(op)));
gate("G0-static-census",
  TBL_DOUBLE_BAD===0&&DISC_SEL.join()===MEMBER_IDS.join()&&SCAN0363===0&&SCAN0063===4
  &&SCANZP63===0&&OPS_OUTSIDE.length===0&&OPS_OUTSIDE_OP.length===0
  &&MEMBERS_LIT.join()==="76,68,24,13",
  "表双读数失配 "+TBL_DOUBLE_BAD+"；判别式（体内无 jsr ∧ 绝对变址引用命中 $03E7|$041E）"+
  "本工具重算选出 ["+DISC_SEL.join()+"]（应 ["+MEMBER_IDS.join()+"]，与已入库 arithshape 同读数）"+
  "；全家族窗 $0363 作数据操作数 "+SCAN0363+" 处（应 0＝P5c13 那条引用面写法在此否证）"+
  "／$0063 "+SCAN0063+" 处（应 4）／零页 $63 "+SCANZP63+" 处（应 0）；"+
  "四员用到的助记符越出本通道 OFF_OK 白名单 "+OPS_OUTSIDE.length+" 个 ["+OPS_OUTSIDE.join(" ")+"]"+
  "，用到的 "+OPS_USED_OP.length+" 个操作码里越出覆盖域（域内 "+WHITELIST.size+" 个）"
  +OPS_OUTSIDE_OP.length+" 个 ["
  +OPS_OUTSIDE_OP.map((op)=>"$"+hex(op)).join(" ")+"]；成员判定字面量 "+MEMBERS_LIT.join(","));
/* G1 节点覆盖双向＋分支两条出边：静态说有的节点，机器必须真走过；
 * 机器走过的节点，静态必须登记过（否则节点集不是轨迹的包络）。*/
{ let unvisited=[],offPath=[],edgeMiss=[];
  for(const m of MEMBER_SPEC){ for(const pc of m.pcs) if(!MCOV[m.k].has(pc)) unvisited.push("k"+m.k+" "+hex4(pc));
    for(const pc of MCOV[m.k]) if(!m.nodeSet.has(pc)) offPath.push("k"+m.k+" "+hex4(pc));
    for(const b of m.br){ const e=BREDGE[m.k].get(hex(b.pc,4))||[0,0];
      if(!e[0]||!e[1]) edgeMiss.push("k"+m.k+" "+hex4(b.pc)+":"+b.mn+"["+e.join("/")+"]"); } }
  gate("G1-machine-coverage",unvisited.length===0&&offPath.length===0&&edgeMiss.length===0,
    "静态节点未被机器走过 "+unvisited.length+" ["+unvisited.slice(0,8).join(" ")+"]；"+
    "机器走过但静态未登记 "+offPath.length+" ["+offPath.slice(0,6).join(" ")+"]；"+
    "缺一条出边的分支站 "+edgeMiss.length+" ["+edgeMiss.slice(0,8).join(" ")+"]"+
    "（分支站合计 "+MEMBER_SPEC.reduce((a,m)=>a+m.br.length,0)+" 个）"); }
gate("G2-machine-vs-model",fails.length===0&&LAWBAD.domain===0,
  "逐点参照机⟺受限模型（"+CODE_W+" 列逐字符）："+(points-obsOnly)+" 点判定，失配 "+fails.length+
  "；观察点 "+obsOnly+"（归属分布 "+JSON.stringify(OBS_WHY)+"，无归属 "+whyBad+
  "）；两份独立实现连『能不能算』都不一致的点 "+LAWBAD.domain
  +"（add10b 起这个数计入本闸门条件：此前只打印不判＝把登记当判据引用）");
gate("G3-clamp-sub-law",LAWBAD.clamp===0&&WIT.clamp>0&&WIT.noclamp>0,
  "钳零减式（$041E,x − 流字节：无借位保值、有借位取 0）：违例 "+LAWBAD.clamp+
  "，证人 钳零 "+WIT.clamp+"／不钳 "+WIT.noclamp+"（两腿都必须有证人，缺一腿＝只验了一半）");
gate("G4-member-set-law",LAWBAD.member===0&&Object.keys(WIT.lit).length===4
  &&Object.keys(WIT.band).length===3&&WIT.outside>0,
  "成员判定律（($43,x&$7F) ∈ 字面量集{4C,44,18,0D} ∪ 带[3,6)）：违例 "+LAWBAD.member+
  "；字面量证人 "+JSON.stringify(WIT.lit)+"（应四个字面量各有）；带内证人 "+JSON.stringify(WIT.band)+
  "（应 3/4/5 三个）；带外证人 "+WIT.outside+"（必须 >0，否则带边界从未被否定过）");
/* Y 取值**集合**逐成员相等（不是数个数：凑数一样的组合分布也能过计数判据）。
 * 每个值来自哪条腿是死的：neg→k3:5/k4:7，member→k3:4/k4:6，
 * else 的 lt/ge 与 inc/不inc → 2/3/4/5。 */
const YSET_WANT={3:["3:2","3:3","3:4","3:5"],4:["4:2","4:3","4:4","4:5","4:6","4:7"]};
const yKeys=Object.keys(WIT.yset).sort(); const yWant=[].concat(...Object.values(YSET_WANT)).sort();
const yMissing=yWant.filter((x)=>!WIT.yset[x]); const yExtra=yKeys.filter((x)=>!yWant.includes(x));
gate("G5-stream-index-law",LAWBAD.streamIdx===0&&yMissing.length===0&&yExtra.length===0,
  "流字节索引律（写回值＝流第 Y 字节，Y 由腿定）：违例 "+LAWBAD.streamIdx+
  "；Y 键集合缺 "+yMissing.length+" ["+yMissing.join(" ")+"] 多 "+yExtra.length+
  " ["+yExtra.join(" ")+"]（要 ["+yWant.join(" ")+"]）；实际证人 "+JSON.stringify(WIT.yset));
const XS_WANT=["ge-neg","ge-pos","lt-neg","lt-pos"];
const xsMissing=XS_WANT.filter((x)=>!(WIT.xsign[x]>0));
gate("G6-xor-sign-law",LAWBAD.xorsign===0&&xsMissing.length===0,
  "k4 的 xor-符号律（bit7( 流[0] ^ $0063,$11 ^ $0063,$12 ) 决定要不要 inc $2B ⇒ Y=3/5 或 2/4）："+
  "违例 "+LAWBAD.xorsign+"；缺证人的 腿×极性 组合 "+xsMissing.length+" ["+xsMissing.join(" ")+
  "]；实际证人 "+JSON.stringify(WIT.xsign)+
  "（$"+hex4(INC_SITE)+" 执行 ⟺ 腿以 -pos 结尾，双向都要有证人）");
gate("G7-adv-source-law",LAWBAD.adv===0,
  "adv 来源律（k1＝流第 1 字节＝**数据**；k2/k3/k4＝ROM 字面量 #$02/#$06/#$08 且四腿同值）："+
  "违例 "+LAWBAD.adv+"；k1 的 adv 种数判据见 G11 的 SB1@1 层");
gate("G8-store-face",LAWBAD.face===0&&storeFaceBad===0&&faceOverflow===0,
  "写面闭合：律算的存写表 ⟺ 机器逐点，违例 "+LAWBAD.face+"；模型与机器写面不一致 "+storeFaceBad+
  " 点；预测点写面超出 "+FACE_SLOTS+" 格 "+faceOverflow+" 点（超出＝抛，不静默截断）");
/* G9 三条方向（fix23 立的设计，fix24/fix26 补齐口径）：
 *   (a) 漏读方向：律在本探针没读的格 ⇒ 三种扰动必须全无反应；
 *   (b) 类级正向＋(c) 三方对表：READABLE 契约 ⟺ 律的读集 ⟺ 机器证实的读集；
 *   外加阴影自检（阴影不许改变基线签名）。
 * inert（读了但这条腿把它丢弃）只公开不判死——它是腿语义的正面证据。*/
gate("G9-read-set-closure",
  PERTSTAT.deadBad===0&&PERTSTAT.shadowBaseBad===0&&READ_CONTRACT_BAD.length===0,
  "读集闭合：扰动 "+PERTSTAT.runs+" 次（探针 "+PROBES[1].length+"/"+PROBES[2].length+"/"+
  PROBES[3].length+"/"+PROBES[4].length+" 根 × 每类 "+STD_DELTAS.length+"/"+PTR_DELTAS.length+" 种扰动）；"
  +"(a) 漏读违例 "+PERTSTAT.deadBad+" ["+PERTSTAT.deadBadList.slice(0,8).join(" ")+"]；"
  +"负例（律说没读、三种扰动全无反应）"+PERTSTAT.deadOk+
  "；inert（律读了，但这三种扰动没跨过这条腿的判定边界，或该值在这条腿上被丢弃——两种都登记，不合并叙述）"+PERTSTAT.inert+" 例，样例 ["
  +PERTSTAT.inertList.slice(0,10).join(" ")+"]；同址别名豁免 "+PERTSTAT.aliasSkip+
  "；未种进 RAM 豁免 "+PERTSTAT.unplanted+"；阴影污染基线 "+PERTSTAT.shadowBaseBad+
  "；(b)(c) 三方对表违例 "+READ_CONTRACT_BAD.length+" "+JSON.stringify(READ_CONTRACT_BAD));
gate("G10-path-closure",Object.values(PATHBAD).reduce((a,b)=>a+b,0)===0&&LAWBAD.notExit===0,
  "路径不出体：判定域内出口类不是 exit 的点 "+LAWBAD.notExit+
  "；机器节点越出本员节点集 "+Object.values(PATHBAD).reduce((a,b)=>a+b,0)+
  "；出口类分布 "+JSON.stringify(CLDIST));

/* ── G11 无关性码种数矩阵（决策码口径）──────────────────────────────────────
 * ★"这一格只 1 种"≠"这一员从不读它"：层只从**基准腿**扫，腿相关字段（k4 的 SB3/SB5、
 *   k3 的 SB2/SB4/SB5）在别的腿上照读——完整读集看 G9。本闸门判的是
 *   "在基准腿上改这个格的值，决策变不变"，与 G9 的"这条腿读没读"是两条独立口径。*/
const LAYER_CLASS={X11:"zp11",X12:"zp12",BF:"bf",M41:"m41",S43:"s43",S4A:"s4a",S3E:"s3e",
  V6A:"v6a",V6B:"v6b",P29:"zp29",P2A:"zp2a",SB0:"st0",SB1:"st1",SB2:"st2",SB3:"st3",
  SB4:"st4",SB5:"st5",SB6:"st6",SB7:"st7"};
/* 声明表：1＝死值／"vary"＝参与决策／数字＝精确种数（机制写死才敢写死）／null＝只登记。
 * 数字档的机制：SB0@4＝$2C←流[0]；SB1@1＝adv←流[1]；SB1@2、SB1@3＝$2B←流[1]；
 * SB3@3、SB4@4＝写回值←流[Y]；SB5@1＝$2B←减数＝流[5]。SB1@4 只有 2 种＝cmp 之后
 * `sty $2B` 把那个值盖掉了，只剩比大小的结果活下来——k3/k4 同族而数字不同，就是这里。*/
const G11_DECL={
  ADV:{1:1,2:1,3:1,4:1}, XIN:{1:1,2:1,3:1,4:1}, YIN:{1:1,2:1,3:1,4:1},
  XY:{1:1,2:1,3:1,4:1}, SP:{1:1,2:1,3:1,4:1}, JUNK:{1:1,2:1,3:1,4:1},
  PG:{1:1,2:1,3:1,4:1}, STAT:{1:4,2:4,3:8,4:8},
  X11:{1:"vary",2:"vary",3:"vary",4:"vary"}, X12:{1:1,2:1,3:1,4:1},
  BF:{1:"vary",2:1,3:1,4:1}, M41:{1:"vary",2:"vary",3:1,4:1},
  S43:{1:1,2:1,3:"vary",4:"vary"}, S4A:{1:1,2:1,3:"vary",4:"vary"},
  S3E:{1:1,2:1,3:"vary",4:"vary"}, V6A:{1:1,2:1,3:1,4:"vary"},
  V6B:{1:1,2:1,3:1,4:"vary"}, POL:{4:4},
  SB0:{1:1,2:1,3:1,4:16}, SB1:{1:16,2:16,3:16,4:"vary"},
  SB2:{1:1,2:1,3:1,4:1}, SB3:{1:1,2:1,3:16,4:1},
  SB4:{1:1,2:1,3:1,4:16}, SB5:{1:16,2:1,3:1,4:1},
  SB6:{1:1,2:1,3:1,4:1}, SB7:{1:1,2:1,3:1,4:1},
  P29:{1:1,2:1,3:1,4:1}, P2A:{1:1,2:1,3:1,4:1},
  /* S43X 是**多变量交叉层**（一次同时动 x11/f29/sb0/sb7），单格归因不成立 ⇒ 不进
   * LAYER_CLASS，在声明表里登记成 null＝只登记不判据（G11 的读集交叉判据跳过它）。*/
  S43X:{3:null,4:null},
  ALIAS:{1:"vary",2:"vary",3:"vary",4:"vary"}, ALIAS2:{1:1,2:1,3:1,4:1}};
/* 基准腿上"这员读了哪些格"由**律自己**说（G9 用的是机器证实的读集，两份口径不同源）。*/
const BASEREAD={};
for(const m of MEMBER_SPEC){ const ctx=BASEOF(m.k);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); const pl=plant(ram,ctx);
  const law=lawRoute(ctx,ram,0); const rs=new Set(law.reads); const rc=new Set();
  for(const [cls,e] of pl.intend) if(rs.has(e[0])) rc.add(cls);
  BASEREAD[m.k]={reads:[...rc].sort(),leg:law.leg,y:law.y}; }
/* 阴影盲区：读了，但决策码只 1 种——**种植跟着址走**，改指针等于把整块值一起搬走，
 * 主网格这种"改值"根本改不到它真正看的那格。要判这类格活不活只有 G9 的阴影种植。*/
const CARRIED={1:["zp12","zp29","zp2a"],2:["zp29","zp2a"],3:["zp29","zp2a"],
  4:["zp12","zp29","zp2a"]};
const G11_ROWS=[],G11_BAD=[]; let G11_FULLMIS=0; let P2A_SUM="";
{ const by={};
  for(const l of LAYERS){ const at=l.id.lastIndexOf("@");
    const base=l.id.slice(0,at), k=+l.id.slice(at+1); (by[base]=by[base]||{})[k]=l; }
  for(const lay of Object.keys(by).sort()){ const decl=G11_DECL[lay];
    if(!decl){ G11_BAD.push("层 "+lay+" 没进声明表（新增层必须同时登记预期，否则等于没判）");
      continue; }
    for(const k of Object.keys(by[lay]).map(Number).sort()){ const l=by[lay][k], d=decl[k];
      if(d===undefined){ G11_BAD.push(lay+"@k"+k+" 声明表里没有这个成员"); continue; }
      let okg=false;
      if(d===null) okg=true;
      else if(d===1) okg=(l.decodes.size===1);
      else if(d==="vary") okg=(l.decodes.size>1);
      else okg=(l.decodes.size===d);
      if(!okg) G11_BAD.push(lay+"@k"+k+" 声明 "+JSON.stringify(d)+" 实测决策码 "
        +l.decodes.size+" 种（全码 "+l.codes.size+"）");
      if(l.codes.size>1&&l.decodes.size===1) G11_FULLMIS++;
      G11_ROWS.push({layer:lay,k,dec:l.decodes.size,full:l.codes.size,clob:l.clobPts,
        pts:l.pts,obs:l.obs,decl:d,ok:okg});
      const cls=LAYER_CLASS[lay];
      if(cls){ const read=BASEREAD[k].reads.includes(cls);
        if(l.decodes.size>1&&!read) G11_BAD.push(lay+"@k"+k+" 决策码 "+l.decodes.size+
          " 种但律说基准腿不读 "+cls+"（律的读集漏读，或有第三条路径）");
        if(l.decodes.size===1&&read&&!CARRIED[k].includes(cls))
          G11_BAD.push(lay+"@k"+k+" 律说基准腿读了 "+cls+" 但决策码只 1 种，"+
            "又不在阴影盲区声明里（律的读集虚胖）"); } } }
  P2A_SUM=Object.keys(by["P2A"]||{}).sort().map((k)=>"k"+k+" pts="+by["P2A"][k].pts
    +" obs="+by["P2A"][k].obs+" 决策码="+by["P2A"][k].decodes.size).join("；");
  for(const m of MEMBER_SPEC){ const live=[];
    for(const lay of Object.keys(LAYER_CLASS)){ const l=(by[lay]||{})[m.k];
      if(!l) continue;
      if(BASEREAD[m.k].reads.includes(LAYER_CLASS[lay])&&l.decodes.size===1)
        live.push(LAYER_CLASS[lay]); }
    const want=CARRIED[m.k].slice().sort();
    if(want.join()!==live.sort().join()) G11_BAD.push("k"+m.k+" 阴影盲区集合实测["
      +live.sort().join()+"] ≠ 声明["+want.join()+"]"); } }
gate("G11-independence-matrix",G11_BAD.length===0,
  "无关性矩阵（口径＝决策码种数，不是 82 列全码）：层×成员 "+G11_ROWS.length+
  " 格，违例 "+G11_BAD.length+" "+JSON.stringify(G11_BAD.slice(0,8))+
  "；若按全码数种数会把 "+G11_FULLMIS+" 格死值判成活值（例 M41@k3 全码 64 种／决策码 1 种）"+
  "；读数 "+G11_ROWS.map((r)=>r.layer+"@k"+r.k+"="+(r.decl===null?"reg":JSON.stringify(r.decl))
    +"/"+r.dec+(r.clob?("+c"+r.clob):"")).join(" ")+
  "；基准腿读集（律侧）"+JSON.stringify(BASEREAD)+"；阴影盲区声明 "+JSON.stringify(CARRIED)
  +"；P2A 层读数（add10 之后镜像点也进判定域，zp2a 的盲区声明现在连镜像带一起覆盖）"
  +P2A_SUM+"＝决策码仍 1 种，因为**种植跟着址走**：改 $2A 等于把整块流字节连地址一起搬，"
  +"改不到律真正看的那格（要判它活不活只有 G9 的阴影种植）");
/* ── G12 入口 D=1 拒判 ───────────────────────────────────────────────────────
 * 三段判据：守卫必须真的抛／网格的入口域里根本没有 D=1／守卫不是空转。
 * 第三段用**现扫**的 op 集合而不是手抄名单：D 只在 adc/sbc 上有效，所以
 * "体内没有 adc/sbc 的成员"在 D=1 下必须与二进制模型给同一个结果——给了不同结果就说明
 * 我对 D 的理解或对 op 的扫描有一处是假的。反向也要判：现扫说有 adc/sbc 的成员如果
 * 全员都不分家，那条守卫就成了无证据的空转，同样红。*/
const D_SENSITIVE={};
for(const m of MEMBER_SPEC) D_SENSITIVE[m.k]=(m.ops.includes("adc")||m.ops.includes("sbc"));
/* dCode 拆成字段表：样例只打印**真的不同的那几列**及两边取值。首版直接打印 aOut/status，
 * 而 k2/alias11 那处分家不在这些列上 ⇒ 样例两行数字一模一样，看着像"没分家"（fix29 同族）。*/
const D_FIELDS=[["cls",(o)=>o.cls],["steps",(o)=>String(o.steps)],["status",(o)=>hex(o.status)],
  ["sp",(o)=>hex(o.sp)],["adv",(o)=>hex(o.adv&0xff)],["aOut",(o)=>hex(o.aOut)],
  ["xOut",(o)=>hex(o.xOut)],["yOut",(o)=>hex(o.yOut)],
  ["merged",(o)=>o.merged.map((x)=>hex4(x.ea)+hex(x.dv)).join(" ")]];
const dCode=(o)=>D_FIELDS.map(([,f])=>f(o)).join("|");
const dDiff=(a,b)=>D_FIELDS.filter(([,f])=>f(a)!==f(b)).map(([n,f])=>n+" 机"+f(a)+" 模"+f(b));
const DROWS=[]; const DBAD=[]; { let thrown=0, probes=0;
  for(const m of MEMBER_SPEC){ let split=0; const ex=[];
    for(const pr of PROBES[m.k]){ const base=probeCtx(m.k,pr); probes++;
      let rej=false;
      try{ assertJudgable(Object.assign({},base,{st:base.st|0x08})); }catch(e){ rej=true; }
      if(rej) thrown++; else DBAD.push("k"+m.k+"/"+pr.tag+" 入口 D=1 没被拒判");
      const c2=Object.assign({},base,{st:base.st|0x08});
      const ram=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram,c2);
      const mmr=execMachine(c2); let mdr=null;
      try{ mdr=execModel(c2,ram); }catch(e){ if(!/^IOFENCE/.test(e.message)) throw e; }
      if(mdr&&dCode(mmr)!==dCode(mdr)){ split++;
        if(ex.length<3) ex.push(pr.tag+"{"+dDiff(mmr,mdr).join("，")+"}"); } }
    DROWS.push({k:m.k,probes:PROBES[m.k].length,split,sensitive:D_SENSITIVE[m.k],ex:ex});
    if(D_SENSITIVE[m.k]&&split===0) DBAD.push("k"+m.k+" 现扫有 adc/sbc 但 D=1 下机器与模型"
      +"一处都不分家（守卫＝空转，或 op 扫描是假的）");
    if(!D_SENSITIVE[m.k]&&split>0) DBAD.push("k"+m.k+" 体内没有 adc/sbc 却在 D=1 下分家 "
      +split+" 处（D 不该影响它——要么静态扫描漏了写 D 的路径，要么分家另有来源）"); }
  if(thrown!==probes) DBAD.push("D=1 拒判 "+thrown+"/"+probes+"（守卫必须逐探针都抛）");
  if(STATUS0&0x08) DBAD.push("STATUS0 自带 D 位＝全网格都在拒判域里");
  const statD=STAT64.filter((s)=>s&0x08).length;
  if(statD) DBAD.push("STAT64 扫到 D 位 "+statD+" 个＝主网格自己造了拒判点");
  gate("G12-decimal-reject",DBAD.length===0,
    "入口 D=1 拒判：守卫 "+thrown+"/"+probes+" 根探针全部直接抛（走 assertJudgable，不走 one()"+
    "，拒判点不进 points/PTS/MCOV）；STATUS0="+hex(STATUS0)+" 不含 D、STAT64 六十四点里含 D "
    +statD+" 个（主网格的入口域根本没造 D=1 点）；空转检查＝按 op 现扫的十进制敏感成员 "
    +Object.entries(D_SENSITIVE).filter(([,v])=>v).map(([k])=>"k"+k).join(",")
    +"，这些成员在 D=1 下参照机（十进制腿）⟺受限模型（只会二进制）必须分家，没 adc/sbc 的"+
    "成员必须不分家："
    +DROWS.map((r)=>"k"+r.k+(r.sensitive?"*":"")+" "+r.split+"/"+r.probes
      +(r.ex.length?"["+r.ex.join(" ")+"]":"")).join(" ")
    +"（*=现扫含 adc/sbc；不带星的是守卫在本带上的空转档，仍须保留：一旦别的腿引入 adc/sbc，"+
    "上面的反向判据会红）；违例 "+DBAD.length+" "+JSON.stringify(DBAD)); }
/* ── G13 io 域：镜像进判定域之后还剩什么不能判（add10b 重写）────────────────────
 * 本批改的是**处置**不是说法。此前 12 个观察点里 8 个是 $0800/$0a00：它们在参照机里
 * 根本不是外设——read() 的 `if(addr<0x2000) value=this.dataBus=this.mem[addr&0x7ff]`
 * 排在 io 派发**之前**就返回，与 write() 同式 ⇒ 那是同一份 2KB RAM 的镜像。add10 把
 * 读路径按 &$7ff 建模之后这 8 点进了判定域，于是本闸门的判据换成三条：
 *   (a) 观察域里**不许**再有 $0800–$1FFF 的点（读路径的镜像译码若被改回去，这里立刻红）；
 *   (b) 镜像证人条数＝成员数 × P2AV 里落在镜像带的高字节数，且每个 (成员,P) 恰好一条、
 *       种植互撞 clob 必须＝0——镜像目标落在 $0000..$07 与 $0200..$07，离零页和 scratch
 *       只隔几格，撞了格的点不能当"镜像寻址已验证"的证人；
 *   (c) 剩下的观察点必须**全部**是 io-reg（$4000–$7FFF），并逐点公开 P。
 * ★剩下那点属**口径边界**而不是没查——但本闸门原先给的理由是**错的**，add12 勘正：
 *   原写"$4000 经 _dispatchLoad→_regLoad 读 PPU 数据寄存器，值由 PPU 现场决定"。这句错得隐蔽：
 *   它有源码依据（_dispatchLoad 把 $2000..$4017 交给 _regLoad），G13 那条守卫也真的过了——
 *   ★**守卫为真不代表结论为真**：_regLoad 的 PPU 分支条件是 addr<0x4000，函数里根本没有
 *   case 0x4000，$4000 落到最后的 default:return this.dataBus（源码注释："APU registers are
 *   write-only"）。真正的 PPU 数据寄存器是 $2007，本通道一次也没读到过（读数见闸门文本）。
 *   现场实测：这段址读回的就是**读之前的 CPU 数据总线锁存值**，读操作既不改锁存也不触发
 *   _syncPpu（read() 的守卫 addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017) 把
 *   $4000..$4016 整段排除）。
 *   ★适用域＝_regLoad 落到 default 的那一段 **$4000..$4014**（add12b：本闸门的现场判据原先
 *   只压 $4000 一个址，那是把整条主张拴在最 convenient 的一个点上）：$4015 有自己的那条 case
 *   （apu.readReg：bit5 取 dataBus&$20，但 read() 不把读回值写回外部锁存）、$4016/$4017 是手柄
 *   移位寄存器（(串位&$1f)|(锁存&$e0)，且 $4017 触发 _syncPpu）、$2000..$3FFF 走 PPU 分支
 *   ——三组都不并入，并进来＝把"锁存"当成整段 io 的说法（跟 add12 换掉的那句假说法同级）。
 *   分组依据不是对源码的推理，是 tools/io_latch_probe.js 的现场读数（读数存
 *   evidence/p5c15_add12_probe.txt，断言不过该件非零退出）。
 *   ★另一处容易读错的口径：下面 G13 文案里"逐点 k*:$4000"的那个 $4000 是**流基址 P**
 *   （$29:$2A），实际 io 读落在 **P+Y**（Y 由腿定）⇒ **观察点个数与 io 读次数不是一个量**。
 *   两个数都由现场记账打印（点数与读次数分别来自 IO_CASES.length 与 IOREAD 逐址求和），
 *   本注释不写死读数——写死过一次的地方，换带之后就会变成第二句假话。
 *   ⇒ 这 4 点留观察的**真正原因**＝open-bus 锁存是"上一条总线事务"的值，要判它得把这条历史
 *   同时喂进实现②（受限模型）与实现③（闭式律）——82 列里没有"上一条总线事务"这一列。
 *   ★这是候选不是既有能力：只改 rdKind 把它当 RAM 判＝假判，本闸门不接受。
 *   本闸门的 io 说法现在有两层来源：源码形状守卫（下面四条，形状一变即红）＋现场记账一致性
 *   （$4000 每次读都必须"读回＝读前锁存、不改锁存、不同步 PPU"，违反即红）。
 *   ★对照组的可复现件＝tools/io_latch_probe.js，读数原样存 evidence/p5c15_add12_probe.txt
 *   （每址每摆位一台新机器，锁存摆 $5a/$37 两个取值）：$4015 是 APU 状态（bit5 取 dataBus&$20，
 *   但 read() 不写回外部锁存）、$4016/$4017 是 (手柄串位&$1f)|(锁存&$e0) 且 $4017 触发 _syncPpu、
 *   $2000/$2007 是 PPU 口（改锁存＋同步）、$4020 值透传但触发 _syncPpu
 *   ⇒ "锁存"这个说法**不覆盖整段 io**，它只覆盖 _regLoad 落到 default 的那一段。
 * ★纠正一条我差点写进证据的说法：$0800 的读**不触发** _syncPpu——memory.js:86 那句在
 * else 分支里（addr≥$2000 才走得到），镜像分支在它之前就返回了。本通道不建模 PPU/APU
 * 时序，这一点对所有 RAM 读列一视同仁，不是镜像点新引入的盲区。
 * ★写路径的围栏仍留在 RAM_N，但这句话不再靠注释撑着：逐站记账的存写址最大值由 WSTORE
 * 记（站点覆盖全写面由 G8 判）。写一旦进镜像带，参照机照写而模型按围栏抛 IOFENCE ⇒
 * 两份实现的判定域分家（LAWBAD.domain，add10b 起计入 G2 条件），WSTORE 则是正面证人，
 * 不必只能从分家反推。*/
const IOROWS=[]; const MROWS=[]; const IBAD=[];
const MIRROR_P2AV=P2AV.filter((v)=>((v<<8)>=RAM_N)&&((v<<8)<MIRROR_TOP));
const perMirrorP={};
{ const memLines=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
  const seg=(a,b)=>{ const i=memLines.indexOf(a), j=memLines.indexOf(b);
    return (i>=0&&j>i)?memLines.slice(i,j):null; };
  const rd=seg("read(addr,constVal){","write(addr,value){");
  const wr=seg("write(addr,value){","_syncPpu(addr){");
  const dl=seg("_dispatchLoad(addr){","_dispatchWrite(addr,value){");
  if(!rd||!wr||!dl) IBAD.push("memory.js 的总线读/写/派发函数体定位失败＝本闸门的说法没有来源");
  else { if(rd.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线读路径没有 mem[addr&0x7ff]");
    if(wr.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线写路径没有 mem[addr&0x7ff]");
    /* 镜像分支必须排在 io 派发**之前**，否则"$0800 是 RAM"在参照机里不成立 */
    const mi=rd.indexOf("if(addr<0x2000){"), di=rd.indexOf("_dispatchLoad");
    if(!(mi>=0&&di>mi)) IBAD.push("读路径的 addr<0x2000 分支不在 _dispatchLoad 之前＝镜像说法不成立");
    /* io-reg 留观察的依据：$2000..$4017 整段交给寄存器读，不是 open bus */
    if(dl.indexOf("return this._regLoad(addr)")<0)
      IBAD.push("_dispatchLoad 里没有 _regLoad＝io-reg 只能留观察这句话没有来源");
    /* ★add12：上面那条为真**不足以**说"$4000 读的是 PPU 寄存器"——第九段就是这么错的。
     *   下面把 $4000 的真实路径逐条钉住：形状一变，本闸门的说法就没有来源（而不是继续绿着）。*/
    const rl=seg("_regLoad(addr){","_regWrite(addr,value){");
    if(!rl) IBAD.push("_regLoad 函数体定位失败＝$4000 的 io 说法无从核");
    else { if(rl.indexOf("if(addr<0x4000){")<0)
        IBAD.push("_regLoad 的 PPU 分支条件不再是 addr<0x4000＝\"$4000 不走 PPU 分支\"这句失效");
      if(rl.indexOf("case 0x4000")>=0)
        IBAD.push("_regLoad 里出现了 case 0x4000＝$4000 有了真寄存器语义，open bus 说法要重写");
      if(rl.indexOf("default: return this.dataBus;")<0)
        IBAD.push("_regLoad 的 default 不再返回 this.dataBus＝\"读 $4000＝总线锁存\"没有来源"); }
    if(rd.indexOf("if(addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)) this._syncPpu(addr);")<0)
      IBAD.push("read() 里 _syncPpu 的守卫形状变了＝\"读 $4000 不触发 _syncPpu\"要重核");
    /* 现场一致性：源码形状对了还得机器真的这么走。
     * ★适用域（add12b）＝_regLoad 落到 default 的那一段 $4000..$4014，不是整段 io：
     *   $4015 有自己的 case（apu.readReg）且 read() 不写回外部锁存、$4016/$4017 是手柄移位
     *   寄存器（$4017 还触发 _syncPpu）、$2000..$3FFF 走 PPU 分支——这三组**不该**满足下面
     *   三条；把它们并进来＝把"锁存"当成整段 io。分组依据＝io_latch_probe.js 的现场读数。*/
    let inSeg=0;
    for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
      if(a<0x4000||a>0x4014) continue;
      inSeg+=r.n; const tag="$"+hex4(a);
      if(r.eq!==r.n) IBAD.push(tag+" 读回值不等于读前总线锁存 "+(r.n-r.eq)+"/"+r.n
        +" 次＝open bus 说法与机器不符");
      if(r.chg) IBAD.push(tag+" 的读操作改了总线锁存 "+r.chg+"/"+r.n+" 次");
      if(r.sync) IBAD.push(tag+" 的读触发了 _syncPpu "+r.sync+"/"+r.n+" 次＝不该同步 PPU"); }
    if(!inSeg) IBAD.push("整张网格在 $4000..$4014 一次都没读到＝io 观察点的记账口径变了"
      +"（add12 前这条只压 $4000 单址；现在要整段为空才红，单址缺席不算违例）") } }
{ const perK={}; const byCause={};
  for(const c of IO_CASES){
    if(c.P>=RAM_N&&c.P<MIRROR_TOP) IBAD.push("镜像点又回到观察域（读路径的 &$7ff 译码被改回去了？）"
      +" k"+c.k+" P=$"+hex4(c.P));
    const cz=c.P>=0x4000?"io-reg":"io-other";
    byCause[cz]=(byCause[cz]||0)+1;
    const t=(perK[c.k]=perK[c.k]||{}); t[cz]=(t[cz]||0)+1;
    IOROWS.push({k:c.k,P:hex4(c.P),cls:c.cls,cause:cz});
    if(cz==="io-other") IBAD.push("第三种 io 成因未声明 k"+c.k+" P=$"+hex4(c.P)); }
  /* (c) 观察域剩下的必须全是 io-reg */
  if(IOROWS.length!==(byCause["io-reg"]||0))
    IBAD.push("观察域里除了 io-reg 还有别的成因 "+JSON.stringify(byCause));
  for(const m of MEMBER_SPEC){ const t=perK[m.k]||{};
    if((t["io-reg"]||0)!==1) IBAD.push("k"+m.k+" 观察点分布 "+JSON.stringify(t)+"（应只剩 io-reg 1 个）"); }
  if(IO_CASES.length!==MEMBER_SPEC.length)
    IBAD.push("io 观察点 "+IO_CASES.length+" 个（应＝成员数 "+MEMBER_SPEC.length+"，每员一个 $4000）");
  for(const l of LAYERS){
    if(l.why.io&&/^P2A@/.test(l.id)===false)
      IBAD.push("层 "+l.id+" 冒出 io 观察 "+l.why.io+"（io 只该来自指针高位那一层）");
    if(/^P2A@/.test(l.id)&&l.obs!==1)
      IBAD.push("层 "+l.id+" 观察点 "+l.obs+"（镜像点进判定域后应只剩 $4000 那 1 个）"); }
  /* (b) 镜像证人 */
  const perMK={};
  for(const c of MIRROR_CASES){ const kk="k"+c.k+"@$"+hex4(c.P);
    perMK[kk]=(perMK[kk]||0)+1; perMirrorP[hex4(c.P)]=(perMirrorP[hex4(c.P)]||0)+1;
    if(c.clob) IBAD.push("镜像证人带种植互撞，不能当镜像寻址的证人 "+kk+" clob="+c.clob);
    if(!MIRROR_P2AV.includes(c.P>>8))
      IBAD.push("镜像证人的 P=$"+hex4(c.P)+" 不来自指针高位层（P2AV 落镜像带的是 "
        +MIRROR_P2AV.map((v)=>hex(v)).join(",")+"）");
    if(((c.P&0x7ff)+STREAM_N)>=RAM_N) IBAD.push("镜像目标越出本通道 RAM 窗口 "+kk);
    MROWS.push({k:c.k,P:hex4(c.P),mirror:hex4(c.P&0x7ff),clob:c.clob}); }
  const wantN=MEMBER_SPEC.length*MIRROR_P2AV.length;
  if(MIRROR_CASES.length!==wantN) IBAD.push("镜像证人 "+MIRROR_CASES.length+" 条（应 "+wantN
    +"＝成员 "+MEMBER_SPEC.length+" × P2AV 落在镜像带的高字节 "+MIRROR_P2AV.length+" 个）");
  const want=new Set();
  for(const m of MEMBER_SPEC) for(const v of MIRROR_P2AV) want.add("k"+m.k+"@$"+hex4(v<<8));
  for(const kk of Object.keys(perMK)) if(!want.has(kk)) IBAD.push("多出的镜像证人 "+kk);
  for(const kk of want) if(!perMK[kk]) IBAD.push("缺镜像证人 "+kk);
  if(WSTORE.max>=RAM_N) IBAD.push("存写落进镜像/io 区：全网格逐站存写址最大 $"+hex4(WSTORE.max)
    +" ≥ RAM_N $"+hex4(RAM_N)+" ⇒ 写路径也必须按 &$7ff 译码，围栏不能再留在 RAM_N");
  if(whyBad) IBAD.push("无归属观察 "+whyBad+" 个");
  for(const key of Object.keys(OBS_WHY))
    if(key!=="io") IBAD.push("观察原因 "+key+"="+OBS_WHY[key]+" 未经本闸门归类"); }
/* add12b：现场读数按**适用域**聚合（$4000..$4014），不按 $4000 单址——G13 的"逐点 k*:$4000"
 * 里那个 $4000 是流基址 P（$29:$2A），实际 io 读落在 P+Y，只看 $4000 会把这段里大多数读漏掉。
 * IOTOT＝整个 io 带 [$2000,$4017] 的读次数；IOCL.n＝其中落在锁存段的那一截。两个数分开印。*/
const IOCL={n:0,eq:0,chg:0,sync:0,val:{}};
for(const key of Object.keys(IOREAD)){ const a=Number(key);
  if(a<0x4000||a>0x4014) continue; const r=IOREAD[key];
  IOCL.n+=r.n; IOCL.eq+=r.eq; IOCL.chg+=r.chg; IOCL.sync+=r.sync;
  for(const vv of Object.keys(r.val)) IOCL.val[vv]=(IOCL.val[vv]||0)+r.val[vv]; }
const IOTOT=Object.keys(IOREAD).reduce((s2,k)=>s2+IOREAD[k].n,0);
gate("G13-io-domain",IBAD.length===0,
  "io 域（add10b：镜像已搬进判定域）：观察点 "+IO_CASES.length+" 个，成因分布 "+JSON.stringify(
    IOROWS.reduce((a,r)=>{ a[r.cause]=(a[r.cause]||0)+1; return a; },{}))
  +"；逐点 "+IOROWS.map((r)=>"k"+r.k+":$"+r.P).join(" ")
  +"＝io-reg：★add12 勘正，$4000 **不是** PPU 数据寄存器（那是 $2007，本通道读到过 "+
  (IOREAD[0x2007]!==undefined?"1":"0")+" 次）：_regLoad 的 PPU 分支条件是 addr<0x4000 且没有"+
  " case 0x4000，$4000 落到 default:return this.dataBus（APU 寄存器只写）⇒ 锁存说法的适用域"+
  "＝$4000..$4014（add12b：$4015 有自己的 case 且 read() 不写回外部锁存、$4016/$4017 是手柄位"+
  "且 $4017 触发 _syncPpu、$2000..$3FFF 走 PPU 分支，三组都不并入）⇒ 现场记账这一段共 "+IOCL.n
  +" 次读（其中 $4000 单独 "+((IOREAD[0x4000]||{n:0}).n)+" 次）：读回值＝读前总线锁存 "
  +IOCL.eq+"/"+IOCL.n+" 次、读操作改锁存 "+IOCL.chg+" 次、触发 _syncPpu "+IOCL.sync
  +" 次（read() 的守卫把 $4000..$4016 整段排除）；读到的值 "+JSON.stringify(IOCL.val)
  +"；★点数与读次数不是一个量：上面 "+IO_CASES.length+" 个观察点里的 $4000 是**流基址 P**（$29:$2A）"
  +"，实际 io 读落在 P+Y（Y 由腿定）；io 带 [$2000,$4017] 读总计 "+IOTOT+" 次，逐址＝"
  +Object.keys(IOREAD).sort((p,q)=>p-q).map((a)=>"$"+hex4(Number(a))+"×"+IOREAD[a].n+"次").join(" ")
  +" ⇒ 留观察的真正原因＝open-bus 锁存是\"上一条总线事务\"的值，判它要同时改实现②与实现③"+
  "（82 列没有这一列），不是 PPU 不可知；只改 rdKind 当 RAM 判＝假判，本闸门不接受"
  +"；镜像证人 "+MIRROR_CASES.length+" 条（成员 "+MEMBER_SPEC.length+" × P2AV 落镜像带的高字节 "
  +MIRROR_P2AV.length+" 个＝["+MIRROR_P2AV.map((v)=>hex(v)).join(",")+"]），逐 P 分布 "
  +JSON.stringify(perMirrorP)+"，逐条 "+MROWS.map((r)=>"k"+r.k+":$"+r.P+"→&$7ff=$"+r.mirror
    +"/clob"+r.clob).join(" ")+"（clob 全 0＝镜像目标没撞标量格，才配当证人）"
  +"；写围栏的机器证人＝逐站存写址最大 $"+hex4(WSTORE.max)+"（< RAM_N $"+hex4(RAM_N)
  +" ⇒ 写路径不需要镜像译码；站点覆盖全写面由 G8 判）"
  +"；镜像说法的源码核＝memory.js read() 的 addr<0x2000 分支排在 _dispatchLoad 之前 ＋ "
  +"write() 同式 ＋ _dispatchLoad 里 $2000..$4017 走 _regLoad"
  +"；违例 "+IBAD.length+" "+JSON.stringify(IBAD));
/* ── G14 两套变址口径的机器侧证人 ─────────────────────────────────────────────
 * 与 G18 的分工：G18 量的是"律写错会不会被抓"（律侧可证伪）；G14 量的是"机器本身按哪套
 * 口径走"（机器侧口径）。两者互相引用但不互为证据。
 * 站点级判据用**区分证人**：该站至少要有一次两种口径给出不同 EA，否则这个站从没否定过任何
 * 一套口径——n 再大也只是重复。没有证人的站点必须显式登记，且登记用集合恒等：将来观测带
 * 里出现了证人，这条会红，逼下一批改声明，不许写成永久豁免。*/
const EA_STATIC={};
for(const m of MEMBER_SPEC){ const t={};
  for(const pc of m.pcs){ const o=decode(pc);
    if(["X","Y","A","B","I","J"].includes(o.md)) t[hex4(pc)]={md:o.md,mn:o.mn}; }
  EA_STATIC[m.k]=t; }
/* 无证人登记＝空集。这两站（k3 $af0b／k4 $af5c＝成员判定通过后那条 sta $43,x）此前登记的是
 * 一句诚实的覆盖不足："本带这条腿的 X 上界不够，$43+X 从不越页 ⇒ 两套口径给同一个 EA"——
 * **不是几何不可能，只是没观测到**。add11 的交叉层 S43X 把 X 推到越页一侧、并把流块本体摆在
 * $43,X 的回绕落点上（构造见该层注释与 add11 生产者；静态字节逐条核见 evidence/p5c15_add11.txt），
 * 两站的区分证人都不再是零 ⇒ 登记随之撤销。
 * ★随撤销勘正旧登记里一句抄错的因果（形状＝把"同形"读成"同站"）：原文写"同一站的另一条腿
 *   over=1"。逐字节反汇编（tools/disph.js，与执行语义共用 core/cpu/mos6502.js 那张 SPEC 表）显示
 *   $af0b 只能从成员判定到达（cmp #$4c/#$44/#$18/#$0d 命中 beq，或 cmp #$03 的 bcc 与 cmp #$06 的
 *   bcs 都不成立而落穿），它自己没有第二条腿；读数里那个 over=1 属于**另一个站** $aee4——它是
 *   $aedc lda $4a,X 的 bpl **不落穿**（bit7=1）那条路上的同形 sta $43,X。两件事被旧登记写成一件。
 * ★撤销的**方式**才是本件要留名的地方：不是我发现旧声明过时之后手工删掉，而是 add11 跑完 G14
 *   先自己红了"无证人声明已过时"两条。那条判据（下面 if(decl&&g.dist>0)）与登记同时存在才有意义：
 *   登记一旦过时必然变成违例，所以它永远只是"当前观测带的豁免"，不是永久豁免。
 * ★登记为空 ≠ 这两条声明侧判据有证人——闸门文本把这个数机器打出来（命中站点 0 条）。零证人就明写
 *   零证人，不许因为代码还写着就当成守卫已验证；换带必然再出现登记站，故保留。当前观测带里一直
 *   生效的只有 if(!decl&&g.dist===0)：任何站既没登记又没证人 ⇒ 立刻红。*/
const EA_NOWIT={};
const EAROWS=[]; const EABAD=[];
{ const rec={};
  for(const key of Object.keys(EAW)){ const g=EAW[key];
    if(!["X","Y","A","B","I","J"].includes(g.md)) continue;
    rec[g.k+"@"+hex4(g.pc)]=g; }
  const keys=new Set([...Object.keys(rec)]);
  for(const m of MEMBER_SPEC) for(const pcs of Object.keys(EA_STATIC[m.k])){
    const key=m.k+"@"+pcs;
    if(!keys.has(key)){ EABAD.push("静态变址站 "+key+" "+EA_STATIC[m.k][pcs].mn
      +" 机器侧没记账（记账漏站，或 G1 的节点覆盖另有出入）"); continue; }
    const g=rec[key];
    if(g.md!==EA_STATIC[m.k][pcs].md) EABAD.push(key+" 模式字母不符：机器 "+g.md
      +" 静态 "+EA_STATIC[m.k][pcs].md);
    keys.delete(key); }
  for(const key of keys) EABAD.push("机器侧记账到未登记的变址站 "+key);
  for(const key of Object.keys(rec).sort()){ const g=rec[key];
    const decl=EA_NOWIT[key]||null;
    if(!decl&&g.dist===0) EABAD.push(key+" "+g.mn+" 没有区分证人（n="+g.n
      +" 次执行里两套口径从未给出不同 EA）");
    if(decl&&g.dist>0) EABAD.push(key+" 无证人声明已过时：现在区分证人 "+g.dist+" 条");
    /* ★查表用 rec（循环前填好），不能用 EAROWS：EAROWS 是本循环逐条 push 的，
     *   轮到声明站点自己时它还没进表 ⇒ 会把唯一该豁免的两条判成悬空（fix30 就是这么错的）。*/
    if(decl&&!rec[key]) EABAD.push("无证人声明 "+key+" 是悬空豁免（机器侧没这个站）");
    EAROWS.push({key,md:g.md,kind:g.kind,mn:g.mn,n:g.n,dist:g.dist,over:g.over,
      bmin:g.bmin,bmax:g.bmax,imax:g.imax,decl:decl}); } }
gate("G14-indexing-convention",
  EA_PRED_BAD===0&&EA_SELFBAD===0&&EABAD.length===0&&EAROWS.length>0,
  "变址口径的机器侧记账：cpu.ea() 被调 "+EA_TOT+" 次全部记账（越出四类形状 "+EA_OTHER
  +" 次，应 0）；正解逐条失配 "+EA_PRED_BAD+"（零页回绕／绝对与间接不回绕）；记账归属自证"+
  "（pc-1 那条指令的操作码在本 SPEC 表里的模式字母＝ea() 收到的字母）失配 "+EA_SELFBAD
  +"——这一条只证明仪器记账归对了站，不是对机器的语义主张；站点集合恒等：静态解码的变址站"+
  " ⟺ 机器侧记账站，双向差额见违例；站点级判据＝区分证人>0（该站至少一次两套口径给出不同"+
  " EA），无证人必须显式登记（当前登记 "+JSON.stringify(EA_NOWIT)+"，其中命中站点 "+
  EAROWS.filter((r)=>r.decl).length+" 条＝声明侧两条判据（声明过时即红／悬空豁免即红）此刻"+
  "的证人条数：登记为空时这两条恒不触发，此处明写零证人，不许把还写着的代码当成已验证的守卫；"+
  "一直生效的是未登记且无证人即红这一条）；读数 "
  +EAROWS.map((r)=>r.key+"."+r.md+"/"+r.kind+" n="+r.n+" dist="+r.dist+" over="+r.over
    +" base="+hex4(r.bmin)+".."+hex4(r.bmax)+" imax="+hex(r.imax)).join(" ")
  +"；与 G18 的分工＝G18 是律侧（absWrap/zpWide 两种错法必须被抓住），本闸门是机器侧"+
  "（机器本身按声明的口径走）；另 ctx 侧址统计 WIT.zpwrap="+WIT.zpwrap+" WIT.abswide="
  +WIT.abswide+"（单位是**点**）与本闸门的 over（单位是**执行次数**）不是同一个量，不许混用"+
  "；违例 "+EABAD.length+" "+JSON.stringify(EABAD));
/* ── G15 别名：数组格的址本身由数据决定 ──────────────────────────────────────
 * $43,$11／$bf,$12 这类格的址由 $11/$12 的内容算出来 ⇒ 它能正好落在标量格 $11/$29/$2B 上，
 * 也能让 $0063,$11 与 $0063,$12 撞成同一格。这件事必须**真的发生在网格里**：
 *   (a) 每员都要有种植互撞点（fix29 之后 clob 才真是互撞，此前那个字段报的是程序写面）；
 *   (b) 别名要同时有正例（撞成同一格）和反例（X11≠X12 时确实是两格），否则"撞格"分不清
 *       是机器行为还是我种出来的；
 *   (c) G9 的按址豁免通道必须有证人且逐成员都有——aliasSkip 此前恒 0，那条豁免从没走过，
 *       等于"同址类别不参与扰动判据"这句话没有证人。加了别名探针还要复验 G9 的三方对表
 *       仍然零差额（豁免不许变成漏读或虚胖的藏身处）。*/
const ALROWS=[]; const ALBAD=[];
{ const byK={};
  for(const l of LAYERS){ const at=l.id.lastIndexOf("@"); const k=+l.id.slice(at+1);
    const t=(byK[k]=byK[k]||{clob:0,pts:0,layers:[]});
    t.clob+=l.clobPts; t.pts+=l.pts; if(l.clobPts) t.layers.push(l.id+"="+l.clobPts); }
  for(const m of MEMBER_SPEC){ const t=byK[m.k]||{clob:0,pts:0,layers:[]};
    if(!(t.clob>0)) ALBAD.push("k"+m.k+" 没有一个种植互撞点（别名根本没进网格）");
    const skip=PERTSTAT.aliasSkipPer[m.k]||0;
    if(!(skip>0)) ALBAD.push("k"+m.k+" 没走过 G9 的按址豁免（同址不参与扰动判据这句话无证人）");
    ALROWS.push({k:m.k,clob:t.clob,pts:t.pts,layers:t.layers.slice(0,6),skip}); }
  if(!PERTSTAT.aliasSkip) ALBAD.push("aliasSkip 总数 0");
  if(READ_CONTRACT_BAD.length) ALBAD.push("加了别名探针后三方对表出现差额 "
    +JSON.stringify(READ_CONTRACT_BAD));
  if(PERTSTAT.deadBad) ALBAD.push("加了别名探针后漏读违例 "+PERTSTAT.deadBad);
  if(!Object.keys(WIT.alias).length) ALBAD.push("WIT.alias 空＝没有撞格证人");
  if(!(WIT.alias["v6a==v6b"]>0)) ALBAD.push("k4 没有 X11==X12 使 $0063,$11==$0063,$12 的证人");
  if(!(WIT.v6distinct>0)) ALBAD.push("没有 X11≠X12 的反例（撞格可能是种植造出来的）"); }
gate("G15-alias-collision",ALBAD.length===0,
  "别名：种植互撞点（fix29 后才算得对）"+ALROWS.map((r)=>"k"+r.k+" "+r.clob+"/"+r.pts
    +"点 豁免"+r.skip+" 主要层["+r.layers.join(",")+"]").join("；")
  +"；被盖类分布 "+JSON.stringify(WIT.clob)+"；撞格证人 WIT.alias="
  +JSON.stringify(WIT.alias)+"；反例＝X11≠X12 时 $0063 两格分开 "+WIT.v6distinct
  +" 点（同一格 "+WIT.v6same+" 点）；G9 的按址豁免总数 "+PERTSTAT.aliasSkip
  +"（此前恒 0＝那条豁免没证人）；加探针后三方对表差额 "+READ_CONTRACT_BAD.length
  +"、漏读违例 "+PERTSTAT.deadBad+"；违例 "+ALBAD.length+" "+JSON.stringify(ALBAD));
/* ── G16 跨通道：本通道的表读法有没有实战侧的反证 ────────────────────────────
 * 本批四员的入口全部来自"静态读 $AE79 双字节表项"（PRG[址] 直读）。此前只有静态自证
 * （表双读数／与采集器 meta 对拍），没有实战反证。实战带 dd2-advtail-live/v1 的每条 hop
 * 有两个**互相独立**的机器侧读数：obs.head＝机器从流首字节读到的那个字节
 * （tools/advtail.js:159 readByte(ha)），obs.disp＝jmpi ($2B) 之后 cpu.pc 的实际落点
 * （tools/advtail.js:175）。派发头 $AE66 的口径＝lda ($29),Y → asl（丢 bit7）→ tay →
 * lda $AE79,Y ⇒ 表下标＝head&$7F。判据＝ENT[head&$7F] === disp，逐跳。
 * ★方向只有 obs.disp 集合 ⊆ 现扫表项值集合；反向本来就不该成立（没跑过的表项＝观测带
 *   覆盖不足）。本带必须有**表外**落点证人，否则这条包含判据是空转。
 * ★判缺席必须显式比下标，不能用 !ENT[k]：k0 的下标是 0（表项 $AE9D＝终止者，本带 644 次），
 *   探索脚本第一版就是这么写的，把那 644 次整批当成"落点越出表外"。*/
const DISP_ABSENT={1:"实战三带里 k1/$AE9E 一次没跑过——按 P5c14 的 $B043 口径只判观测带"+
  "覆盖不足，不判「k1 不执行」；声明用集合恒等，换带后 k1 一旦出现这条会红"};
const XBAD=[]; const XV={dispBad:0,dispBadEx:[]};
let xHop=0,xBit7=0,xWild=0,xNoDisp=0; const byDisp=new Map(); const bandOf={};
{ const atLines=fs.readFileSync(path.join(W,"tapes/dd2_advtail_live_v1.jsonl"),"utf8")
    .trim().split("\n").map(JSON.parse);
  const atHead=atLines.find((l)=>l.t==="head");
  if(!atHead||atHead.schema!=="dd2-advtail-live/v1")
    throw new Error("跨通道输入不是 dd2-advtail-live/v1："+String(atHead&&atHead.schema));
  if(atHead.romMd5!==ROM_MD5) XBAD.push("实战带 ROM md5 "+atHead.romMd5+" ≠ 本工具 "
    +ROM_MD5+" ⇒ 两个通道读的不是同一张卡，跨通道比较根本不成立");
  const entStr=TBL_ENTRY.map((v)=>hex4(v));
  const dupEnt=entStr.length-new Set(entStr).size;
  if(dupEnt) XBAD.push("表项值有重复 "+dupEnt+" 处 ⇒ 落点反推表下标不唯一，head→disp 判据失去意义");
  for(const h of atLines){ if(h.t!=="hop") continue;
    if(!h.obs||typeof h.obs.disp!=="string"||!Number.isInteger(h.obs.head)){ xNoDisp++; continue; }
    xHop++; const d=h.obs.disp,H=h.obs.head;
    byDisp.set(d,(byDisp.get(d)||0)+1);
    (bandOf[h.tape]=bandOf[h.tape]||{})[d]=(bandOf[h.tape][d]||0)+1;
    if(H&0x80) xBit7++;
    const k=H&0x7f, want=k<TBL_N?entStr[k]:null;
    if(want===null){ xWild++; continue; }
    if(want!==d){ XV.dispBad++;
      if(XV.dispBadEx.length<6) XV.dispBadEx.push(h.tape+" f"+h.frame+" head="+hex(H)
        +" 预测 $"+want+" 实测 $"+d); } }
  if(xNoDisp) XBAD.push("hop 行缺 obs.disp/obs.head "+xNoDisp+" 条");
  const offTbl=[...byDisp.keys()].filter((d)=>entStr.indexOf(d)<0);
  if(offTbl.length) XBAD.push("实战落点越出本工具现扫的 18 项表 "+JSON.stringify(offTbl.slice(0,6))
    +"（head&$7F 越表的野派发 "+xWild+" 次——真出现要另立声明，不许混进这里）");
  const fam=new Set(MEMBER_IDS.map((k)=>entStr[k]));
  const famN=[...byDisp.entries()].filter(([d])=>fam.has(d)).reduce((a,e)=>a+e[1],0);
  if(!(xHop-famN>0)) XBAD.push("本带没有一个表外（别的表项）落点 ⇒ 「disp 集合 ⊆ 表项值集合」是空转");
  for(const m of MEMBER_SPEC) XV["k"+m.k]=byDisp.get(entStr[m.k])||0;
  for(const k of MEMBER_IDS) if(!XV["k"+k]&&!DISP_ABSENT[k])
    XBAD.push("k"+k+" 在本带 0 次却没有缺席声明（换带请把声明补上，别让它静悄悄通过）");
  for(const k of Object.keys(DISP_ABSENT)) if(XV["k"+k])
    XBAD.push("k"+k+" 的缺席声明已过时：本带实测 "+XV["k"+k]+" 次");
  gate("G16-cross-tbl-live",
    XBAD.length===0&&XV.dispBad===0&&xHop>0&&xWild===0,
    "跨通道（只读已入库 tapes/dd2_advtail_live_v1.jsonl，hop "+xHop+" 条，ROM md5 与本机一致 "
    +ROM_MD5+"）：本工具静态读的 $AE79 表（18 项，值唯一）对上实战逐跳的两个独立机器读数"+
    " obs.head（流首字节）与 obs.disp（jmpi 后 cpu.pc）——ENT[head&$7F]===$disp 不符 "+XV.dispBad
    +" 次 "+JSON.stringify(XV.dispBadEx)+"；落点种数 "+byDisp.size+"/18，逐落点 "
    +[...byDisp.entries()].sort((a,b)=>b[1]-a[1]).map(([d,n])=>"$"+d+"(k"+entStr.indexOf(d)+")="+n).join(" ")
    +"；本批四员 "+MEMBER_IDS.map((k)=>"k"+k+"="+XV["k"+k]).join(" ")
    +"（逐带 "+MEMBER_SPEC.map((m)=>"k"+m.k+"{"+Object.keys(bandOf).map((t)=>t.replace("at_","")+":"+(bandOf[t][TBL_ENTRY[m.k]===undefined?"":hex4(TBL_ENTRY[m.k])]||0)).join(" ")+"}").join(" ")+
    "）；表外落点 "+(xHop-famN)+" 次＝集合包含判据的反空转证人；head bit7 置位 "+xBit7
    +" 次（本带 0 证人⇒asl 丢位 7 只能由 P5c14 的网格带负责，本闸门不主张）；越表野派发 "+xWild
    +"；缺席声明 "+JSON.stringify(DISP_ABSENT)+"；违例 "+XBAD.length+" "+JSON.stringify(XBAD));
}
/* ★fix32：这条闸门是 add8 漏接的。add8 重做了 G17 的计算侧却没写 gate()，
 * 于是"status 位分类"又一次成了算完就丢的死数据——与它正要修的旧缺陷同族。
 * 三条反空转判据：判决行数＝探针数×位数（缺一格就红）／三分类每类都要有证人
 * （零证人的档必须显式登记）／机器出口类必须全是 exit（否则扫的不是完整路径）。*/
gate("G17-status-bit-classes",
  STAT_BAD.length===0&&STATEXITBAD===0&&STATRUN>0
  &&STATROWS_OUT.length===PROBES_N17*BITSCAN.length,
  "status 位分类（逐(探针×位)，不是逐成员——旧 PASSTHRU_DECL 按成员登记把 C 误列进 k3/k4）："+
  "机器跑 "+STATRUN+" 次，出口类不是 exit 的 "+STATEXITBAD+" 次（应 0）；判决行 "+STATROWS_OUT.length
  +"＝探针 "+PROBES_N17+" × 位 "+BITSCAN.length+"；三分类证人 pass="+CLS_WIT.pass+" const="
  +CLS_WIT.const+" dep="+CLS_WIT.dep+"（零证人的档必须登记，现登记 "+JSON.stringify(CLASS_ZERO_DECL)
  +"）；pathDrift "+STAT_DRIFT+" 声明 "+JSON.stringify(DRIFT_DECL)
  +"（默认空集＝每条探针的 64 个入口必须走同一条路）；不可观测位点名 "+JSON.stringify(BIT_BLIND)
  +"；透传读数（逐员逐位列探针 tag，整员透传才写全部N）"+MEMBER_SPEC.map((m)=>"k"+m.k+"{"
    +BITSCAN.map((b)=>BITNAME[b]).filter((nm)=>PASS_BY[m.k][nm].length)
    .map((nm)=>nm+"@"+(PASS_BY[m.k][nm].length===PROBES[m.k].length?"全部"+PROBES[m.k].length
      :PASS_BY[m.k][nm].join(","))).join(" ")+"}").join(" ")
  +"；dep 明细（依赖集只允许 {C}，体内只有 adc/sbc 把入口标志位吃进算术）"
  +JSON.stringify(STATROWS_OUT.filter((r)=>r.cls==="dep").map((r)=>"k"+r.k+"/"+r.tag+"/"+r.bit
    +"←"+r.D.join("+")))   /* dep 行只印依赖集：constVal 是 const 档专属字段（fix26/fix30 同族）*/
  +"；const 定值分布 "+JSON.stringify(BITSCAN.map((b)=>{ const vs=new Set();
    for(const r of STATROWS_OUT) if(r.cls==="const"&&r.bit===BITNAME[b]) vs.add(r.constVal);
    return BITNAME[b]+"{"+[...vs].join("|")+"}"; }).join(" "))
  +"；入口标志位喂进算术 "+FEDROWS+"/"+FEEDOPROWS+" 次（相邻核不成立 "+FEDADJBAD
  +" 次）＝dep 档可达性的机器依据；预测档分布 "+JSON.stringify(PRED_WIT)
  +"；写作声明里本带没执行到的助记符 "+JSON.stringify(WRIT_NOTUSED)
  +"；执行到但从未成为任何一位**最后写手**的条目（两句都只登记，不当判据）"
  +JSON.stringify(WRIT_NOLASTWIT)
  +"；违例 "+STAT_BAD.length+" "+JSON.stringify(STAT_BAD.slice(0,8)));
/* ── G18 判据可证伪性 ──────────────────────────────────────────────────────────
 * 正解过不是证据，"写错了会被抓住"才是。探针机器事实只跑一遍（PCACHE），九个错法共用。*/
const PCACHE={}; for(const m of MEMBER_SPEC)
  PCACHE[m.k]=PROBES[m.k].map((pr)=>({pr,base:probePoint(m.k,pr)}));
const WRONG_NOTE={absWrap:"绝对变址当成零页回绕（$041E,x／$03E7,x／$0063,x 少一个字节页）",
  zpWide:"零页变址当成不回绕（$bf,x／$43,x／$4a,x 跑到 $0100 以上）",
  noClamp:"钳零减式改成真减（A<d 时不再取 0）",
  bandIncl:"成员带上界 [3,6) 写成闭区间 [3,6]",
  bandLo:"成员带下界 3 写成 2",
  bmiFlip:"k4 的 xor bit7 取反（inc $2B 的极性接反）",
  cmpFlip:"$03E7,x 与流[1] 的大小比较取反（bcc⇄bcs）",
  noMask:"成员判定忘记 & $7F（bit7 被当成值的一部分）",
  advIdx:"k1 的 adv 取流第 0 字节（差一错；正解＝流第 1 字节）"};
/* 适用范围＝这条错法在**源码里**只可能改到哪些成员（lawRoute 读该标志的分支在哪一员体内）。
 * ② 判据检验的正是这份声明：漏登记（错法其实影响 k2）与多登记（标志其实没人读）都会红。*/
const WRONG_APPLIES={absWrap:[1,2,3,4],zpWide:[1,3,4],noClamp:[1,2],bandIncl:[3,4],
  bandLo:[3,4],bmiFlip:[4],cmpFlip:[3,4],noMask:[3,4],advIdx:[1]};
const FALSIFY={}; const FALSIFY_MISS=[]; const FALSIFY_LEAK=[]; let FALSIFY_ZERO=0;
const lawViol=(ctx,ram,m,w,mm)=>{ let v;
  try{ v=lawChecks(m,lawRoute(ctx,ram,w),mmFacts(mm)); }
  catch(e){ if(!/^IOFENCE/.test(e.message)) throw e;
    return {n:1,cols:"iofence",io:true}; }      /* 错法声称读 io＝与机器读到的 RAM 不一致 */
  const n=Object.values(v).reduce((a,b)=>a+b,0);
  return {n,cols:Object.entries(v).filter((x)=>x[1]).map((x)=>x[0]+":"+x[1]).join(" "),io:false}; };
for(const wname of Object.keys(WRONG)){ const w=WRONG[wname]; const per={};
  for(const m of MEMBER_SPEC){ let caught=0,io=0; const ex=[];
    for(const ent of PCACHE[m.k]){ const r=lawViol(ent.base.ctx,ent.base.ram,m,w,ent.base.mm);
      if(r.io) io++;
      if(r.n>0){ caught++; if(ex.length<3) ex.push(ent.pr.tag+"["+r.cols+"]"); } }
    per[m.k]={probes:PCACHE[m.k].length,caught,io,examples:ex}; }
  FALSIFY[wname]=per;
  for(const mk of WRONG_APPLIES[wname])
    if(!per[mk].caught) FALSIFY_MISS.push(wname+"@k"+mk+"(0/"+per[mk].probes+")");
  for(const mk of [1,2,3,4]) if(!WRONG_APPLIES[wname].includes(mk)&&per[mk].caught)
    FALSIFY_LEAK.push(wname+"@k"+mk+"("+per[mk].caught+"/"+per[mk].probes+")"); }
for(const m of MEMBER_SPEC) for(const ent of PCACHE[m.k])
  FALSIFY_ZERO+=lawViol(ent.base.ctx,ent.base.ram,m,0,ent.base.mm).n;
const PROBE_N=Object.keys(PROBES).reduce((a,k)=>a+PROBES[k].length,0);
gate("G18-law-falsifiability",
  FALSIFY_MISS.length===0&&FALSIFY_LEAK.length===0&&FALSIFY_ZERO===0,
  "判据可证伪性：九种故意的错法 × "+PROBE_N+" 根探针，判据与 one() 同源（lawChecks 一份，不另抄）；"
  +"抓住的探针数/该员探针数 "+Object.entries(FALSIFY).map(([n,per])=>" "+n+"{"
    +Object.entries(per).map(([k,v])=>"k"+k+":"+v.caught+"/"+v.probes+(v.io?"(io"+v.io+")":"")).join(" ")+"}").join("")
  +"；① 声明范围内一处都没抓住 "+FALSIFY_MISS.length+" "+JSON.stringify(FALSIFY_MISS)
  +"；② 声明范围外串味 "+FALSIFY_LEAK.length+" "+JSON.stringify(FALSIFY_LEAK)
  +"（串味＝错法改到了别处，适用范围声明是假的）；③ 正解违例 "+FALSIFY_ZERO
  +"。错法含义 "+JSON.stringify(WRONG_NOTE)
  +"；抓到的样例 "+JSON.stringify(Object.fromEntries(Object.entries(FALSIFY)
    .map(([n,per])=>[n,Object.entries(per).filter(([,v])=>v.examples.length)
      .map(([k,v])=>"k"+k+" "+v.examples.join(" "))]))));

/* ── G19 io 开总线的**血缘**：读回值＝上一条总线事务的值（add14）───────────────────
 * G13 绿了不等于这句话有依据。G13 的 io 现场判据比的是"读回值＝机器自己的 dataBus"＝拿被检
 * 对象自己的状态当依据；本闸门换一个独立口径——挂钩按事务流复算（见上面 io 挂钩的注记），
 * io 段读之前先取快照，读回来跟快照里复算的值比。
 * ★两条通道不是一条：把复算故意写成 prev.value+1，G13 仍全绿而本闸门红。这不是设想——
 *   tools/openbus_lineage_falsify.js 是入库可复现件（每种错法各起一台机器跑完，断言不过非零退出），
 *   读数原样存 evidence/p5c15_add14_falsify.txt。
 * ★四条判据各挡一种空转：① 复算＝读回；② 归属键集合恒等（恰为 k1..k4、求和＝段内读次数＝
 *   fix39 那两条计数路径必须撞上）；③ 挂钩两类计数都不为零（仪器自己是不是死的）；
 *   ④ 至少一条证人的上一条事务落在 io 带之外——挡的是"事务流里其实只剩 io 读自己"这种退化：那种
 *     "上一条"只是前一次 io 读，跟"上一条总线事务"不是一回事，光看①未必看得见。反向验证的
 *     nonIoNoAccount 一行是这条的证人（每行红的原因由 G19 注记自己印，本注释不复述哪条触发）。
 * ★边界，不许顺嘴说过头：本闸门证的是**血缘关系**，不是把 io 观察点搬进判定域——那 4 点仍然
 *   不判（末行"观察="一列没变），要判仍得把这条历史同时喂进实现②与实现③（82 列没有这一列）。*/
const LNBAD=[]; const LNSEG={n:0,bad:0}; const LNPREV={}; const LNKIND={}; const LNK={};
for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
  if(a<0x4000||a>0x4014) continue;
  LNSEG.n+=r.n; LNSEG.bad+=r.bad;
  for(const p of Object.keys(r.prev)){ const c=r.prev[p]; LNPREV[p]=(LNPREV[p]||0)+c;
    const kd=p.slice(0,p.indexOf("$")); LNKIND[kd]=(LNKIND[kd]||0)+c; }
  for(const kk of Object.keys(r.ks)) LNK[kk]=(LNK[kk]||0)+r.ks[kk]; }
if(!LNSEG.n) LNBAD.push("$4000..$4014 一次都没读到＝一条血缘证人也没有：本闸门空转（缺席不能当判据）");
if(LNSEG.bad) LNBAD.push("事务流复算的上一条总线事务值与实际读回值不符 "+LNSEG.bad+"/"+LNSEG.n
  +" 次＝\"读回值＝上一条总线事务的值\"这句话与机器不符");
if(LNPREV["none$0000=00"]) LNBAD.push("有 "+LNPREV["none$0000=00"]
  +" 条 io 读之前事务流还是空的（kind=none）＝没有上一条事务可谈，复算无从谈起");
{ let outBand=0;
  for(const p of Object.keys(LNPREV)){ const kd=p.slice(0,p.indexOf("$"));
    if(kd==="none") continue;   /* ★none 不是事务（上面另有一条专门挡它），拿它凑"带外证人"＝假过门 */
    const a=parseInt(p.slice(p.indexOf("$")+1,p.indexOf("=")),16);
    if(!(a>=0x4000&&a<=0x4017)) outBand+=LNPREV[p]; }
  if(!outBand) LNBAD.push("没有一条血缘证人的上一条事务落在 io 带之外＝事务流里只剩 io 读自己"
    +"（取指／零页／镜像读／写全没记账，那种『上一条』只是前一次 io 读，不是上一条总线事务）"); }
if(!LASTCNT.read||!LASTCNT.write) LNBAD.push("事务流挂钩有一类是死的：read 记 "+LASTCNT.read
  +" 条、write 记 "+LASTCNT.write+" 条（任一类为零＝包装被删或 CPU 换了引用方式，血缘全是空谈）");
{ const want=["k1","k2","k3","k4"];
  for(const kk of Object.keys(LNK)) if(!want.includes(kk))
    LNBAD.push("血缘证人归属出现非成员键 "+kk+"＝IO_K 没归上（归属挂钩漏了某条执行路径）");
  for(const kk of want) if(!LNK[kk])
    LNBAD.push("成员 "+kk+" 在 $4000..$4014 一条血缘证人也没有＝本闸门对它空转");
  const lnSum=Object.keys(LNK).reduce((s2,kk)=>s2+LNK[kk],0);
  if(lnSum!==LNSEG.n) LNBAD.push("归属求和 "+lnSum+" ≠ 段内读次数 "+LNSEG.n
    +"＝两条计数路径分家（有一条读没归上，或被归了两次）"); }
{ const rsrc=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
  if(rsrc.indexOf("else if(addr===0x4015){")<0)
    LNBAD.push("memory.js 的 $4015 分支形状变了＝\"值要取调用后的 dataBus、不能取 read() 返回值\""
      +"这条记账依据要重核"); }
/* ★"本带血缘单一"这句话由分布现算：分布不再是那一项，句子自动不再印——读数不写死。*/
const LN_SOLO=(Object.keys(LNPREV).length===1&&LNPREV["read$002a=40"]===LNSEG.n);
gate("G19-io-openbus-lineage",LNBAD.length===0,
  "io 开总线的血缘（add14）：挂钩按事务流复算\"上一条总线事务的值\"（写事务在 write() 之后记，"
  +"非 io 段读在早退分支里也记——那才是绝大多数上一条事务），$4000..$4014 每次读先取快照再比："
  +"复算值＝实际读回值 "+(LNSEG.n-LNSEG.bad)+"/"+LNSEG.n+" 次；挂钩自计事务条数 "
  +JSON.stringify(LASTCNT)+"（任一类为零即红＝先怀疑仪器而不是相信结论）"
  +"；上一条事务分布 "+JSON.stringify(LNPREV)+"，按事务种类 "+JSON.stringify(LNKIND)
  +"，按成员归属 "+JSON.stringify(LNK)+"（判据＝归属键集合恰为 k1..k4，且求和＝段内读次数）"
  +(LN_SOLO?"；本带血缘单一（这句由上面那项分布现算，分布一变即不再印）：每条 io 读的上一条事务"
    +"都是同一条零页读，也就是产生这个 io 址的那条间接读刚把流指针 $29:$2A 的高字节搬上总线"
    +"⇒ 读回来的那个字节是**指针高字节**，不是任何外设驱动的值；本闸门不写死这个地址与值":"")
  +"；★与 G13 的分工：G13 比\"读回值＝机器自己的 dataBus\"（被检对象自己的状态），本闸门比事务流"
  +"复算（独立口径）——故意把复算写成 prev.value+1 时 G13 仍全绿而本闸门红；错法清单的可复现件"
  +"＝tools/openbus_lineage_falsify.js，读数＝evidence/p5c15_add14_falsify.txt（本注记不复述读数）"
  +"；★边界：本闸门只证血缘，不搬观察点——那 4 点仍不判（末行 观察= 一列未变），要判仍得把这条"
  +"历史同时喂进实现②与实现③（82 列没有\"上一条总线事务\"这一列）"
  +"；违例 "+LNBAD.length+" "+JSON.stringify(LNBAD));

/* ── G20 观察点 ↔ 机器实读 ↔ 模型侧总线锁存（add15）──────────────────────────────
 * G19 只回答了"机器那边的血缘对不对"。本闸门回答下一个问题：**这条血缘模型侧能不能自己算出来**。
 * 量完的结果是把上一批那句"判它要喂进②与③"切成两半（细节见 execModel 里 lastTx 的注记）：
 *   ② 受限模型能算——最小总线锁存在栅栏处交出"上一条事务"，机器在同一次运行的**首次** io 读上
 *      逐点同意；但栅栏之后它照旧停住（判定域一致性由 LAWBAD.domain 与 one() 那句 throw 守着，
 *      本批一字未动），所以它交不出第二次 io 读的预测，也交不出整点出口码。
 *   ③ 闭式律不能算——lawRoute 不走指令流，没有"总线历史"这个输入；82 列里也没有这一列。
 *      硬把本带那一项分布写成一条律＝把观测带当规则，本闸门不接受。
 * 三条判据＝① 每个观察点都至少有一次 $4000..$4014 实读且各点之和＝G19 段内读次数（闭合）；
 * ② 预测全部命中机器且覆盖点数＝观察点数（少一个＝模型认不出那条 io 是哪条指令做的，宁可红）；
 * ③ 绑定表行数＝IO_CASES＝OBS_WHY.io，且每行都是 law 与 model **同时** IOFENCE（判定域没被搬动）。
 * ★反向验证＝tools/openbus_lineage_falsify.js 的 modelLatchLow／runIoNoReset 两行，各自只红本闸门。*/
const IO2BAD=[]; const IO2ROWS=[]; let IO2SEG=0, IO2PRED=0, IO2HIT=0, IO2READS=0;
const LNTXKIND={};
for(const row of IO_LINK){
  const seg=row.reads.filter((x)=>x.addr>=0x4000&&x.addr<=0x4014);
  IO2READS+=row.reads.length; IO2SEG+=seg.length;
  if(!seg.length) IO2BAD.push("观察点 k"+row.k+" P=$"+hex4(row.P)+" 一次 $4000..$4014 的机器实读都没有"
    +"＝观察点的成因说法与机器事实脱钩（这点的 io 归属要重写）");
  let hit=null;
  if(row.pred){ IO2PRED++; LNTXKIND[row.pred.kind]=(LNTXKIND[row.pred.kind]||0)+1;
    hit=!!(seg.length&&seg[0].v===row.pred.v); if(hit) IO2HIT++;
    if(!hit) IO2BAD.push("模型预测 k"+row.k+" 给 $"+hex(row.pred.v)+"（来自 "+row.pred.kind+" $"
      +hex4(row.pred.tx)+"），机器实读是 "+(seg.length?"$"+hex(seg[0].v):"无")
      +"＝模型以为的上一条事务不是机器的那个"); }
  else IO2BAD.push("观察点 k"+row.k+" P=$"+hex4(row.P)+" 没拿到模型侧预测＝模型认不出这条 io 读是哪条"
    +"指令做的（访问次序要补进 lastTx，或者把这条明确降级成不预测并登记）");
  if(!row.both) IO2BAD.push("观察点 k"+row.k+" 不是 law 与 model 同时 IOFENCE＝判定域被搬动了"
    +"（本批声明：观察点一字未动）");
  IO2ROWS.push({k:row.k,P:hex4(row.P),cls:row.cls,n:seg.length,
    reads:seg.map((x)=>"$"+hex4(x.addr)+"="+hex(x.v)).join(" "),
    pred:row.pred?(row.pred.kind+"$"+hex4(row.pred.tx)+"="+hex(row.pred.v)):"none",
    hit:hit}); }
if(IO2SEG!==LNSEG.n) IO2BAD.push("观察点 io 实读合计 "+IO2SEG+" ≠ G19 段内读次数 "+LNSEG.n
    +"＝有 io 读不属于任何观察点，或者观察点这边少记了一笔（闭合判据：两边必须是同一批读）");
if(IO_LINK.length!==IO_CASES.length)
  IO2BAD.push("绑定表 "+IO_LINK.length+" 行 ≠ 观察点 "+IO_CASES.length+" 个＝有一笔观察没进表，表自己在漏");
if(IO_CASES.length!==(OBS_WHY.io||0))
  IO2BAD.push("观察点 "+IO_CASES.length+" 个 ≠ io 归属计数 "+(OBS_WHY.io||0)
    +"＝观察原因的口径分家（fix39 同族：两条计数路径必须撞上）");
gate("G20-io-lineage-model-side",IO2BAD.length===0,
  "观察点 ↔ 机器实读 ↔ 模型锁存（add15）：绑定 "+IO_LINK.length+" 行，逐行 "
  +IO2ROWS.map((r)=>"k"+r.k+":$"+r.P+" 实读"+r.n+"["+r.reads+"] 模型"+r.pred
    +(r.hit===null?"(无预测)":(r.hit?"(命中首读)":"(不命中)"))).join(" ")
  +"；★实读合计 "+IO2SEG+" 次必须＝G19 段内读次数 "+LNSEG.n+"（观察点与机器事实闭合：谁也不许多一笔"
  +"或少一笔；io 带整段 [$2000,$4017] 实读 "+IO2READS+" 次一并公开）"
  +"；模型侧 "+IO2HIT+"/"+IO2PRED+" 命中机器首读，上一条事务种类 "+JSON.stringify(LNTXKIND)
  +"；★覆盖率是判据，但覆盖**次数**不是全部：模型在栅栏处停住，所以一次运行有几次 io 读它就只交"
  +"出第一次的预测——本带 "+IO_LINK.length+" 个点共 "+IO2SEG+" 次实读，模型只覆盖 "+IO2PRED+" 次，"
  +"剩下那半与「闭式律没有总线历史输入」这一半一起＝那 4 点仍不判的确切原因，两半都不许说成已完成"
  +"；★判定域一字未动：观察 "+obsOnly+" 点（io 归属 "+(OBS_WHY.io||0)+"），每行都是 law 与 model"
  +" 同时 IOFENCE；本闸门不搬观察点，只把缺口切成两个可验收的子问题"
  +"；违例 "+IO2BAD.length+" "+JSON.stringify(IO2BAD));

/* ── 落盘：golden ＋闸门文本（add9）─────────────────────────────────────────
 * 三行型与 P5c14 tools/nestgrid.js 一致：head（自描述口径）＋ raw（ROM 视口）＋ 点行。
 * 闸门文本与 stdout 用**同一个字符串** GTEXT，不是两份实现——于是"重定向 stdout 得到的
 * 文件"与工具写的 .gate.txt 必然逐字节相同，这句话本身就成了可跑的自检（add9 跑过两遍 cmp）。*/
/* 两条计数路径必须撞上：one() 的逐点累加 ⟺ 层循环落盘的点行数。差一个观察数就是
 * fix39 修的那个形状，所以这里不判"看起来合理"，直接抛。*/
if(points!==LAYER_POINTS.length) throw new Error("计数分家：points="+points
  +" ≠ 点行数 "+LAYER_POINTS.length+"（有一条 one() 没落成点行，或累加漏了某条返回路径）");
/* ★末行那两个量必须分开说。`fails` 只是 **G2 的点级失配**，不是"闸门红了几条"——这个形状是
 * add12b 做反向验证时看清楚的：注入假读之后 G13 已经 FAIL、退出码也是 1，可 stdout 的最后一行
 * 照样印 `fails=0`，而人（和日志）最后看的就是这一行。⇒ ① 列名改成 `点失配=`（说清它属于谁）；
 * ② 补一列 `闸门=P/T PASS`，红的条目把 id 直接列出来；③ 登记表自身上自检：id 一旦重复，一条
 * FAIL 会被同名的另一条盖掉——那是比漏判更糟的形状，因为它让"我看到全绿"这句话失去意义。*/
const GIDS=new Set(G.map((g)=>g.id));
if(G.length===0||GIDS.size!==G.length)
  throw new Error("闸门登记表有问题：条数 "+G.length+"，唯一 id "+GIDS.size
    +"（id 重复＝一条 FAIL 会被同名的另一条盖掉，汇总数与退出码都不再可信）");
const GPASS=G.filter((g)=>g.ok).length;
const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n")+"\n"
  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly
  +" 点行="+LAYER_POINTS.length+" 点失配="+fails.length
  +" 闸门="+GPASS+"/"+G.length+" PASS"
  +(GPASS===G.length?"":"　红： "+G.filter((g)=>!g.ok).map((g)=>g.id).join(" ")
    +"（点失配＝G2 的点级失配，与闸门红不红是两个量；权威判据是本列与退出码）")+"\n";
const GOUT=OUT.replace(/\.jsonl$/,".gate.txt");
if(GOUT===OUT) throw new Error("--out 必须以 .jsonl 结尾，否则闸门文本会覆盖 golden："+OUT);
const RAW_LINE=JSON.stringify({t:"raw",lo:"0",hi:hex(PRG.length,5),bank:0x2000,
  note:"整张 PRG "+PRG.length+" 字节＝"+(PRG.length/0x2000)+" 个 $2000 bank，按 bank 址列出："
    +"bank b 在 off b*$2000；逻辑址 a 在 pg 下读 PRG[pg[(a-$8000)>>13]*$2000+(a&$1FFF)]"
    +"（与本工具 pgOf 同式；pg="+PG0.join(",")+" 只是其中一种映射）。整张入库而不是只给 "
    +"$8000–$FFFF：P29/P2A 层把 $29:$2A 送进 $0000–$7FFF，PG 层把窗口 2/3 换成 bank 4/5 或 15，"
    +"流字节读落在哪个 bank 由现场决定；只给高位段会让一部分字节成为读者的盲区，而机器读得到、"
    +"也照样判了（P5c14 raw 段同一判据）。读者据此可独立重解派发头 $AE66、$"+hex(TBL,4)
    +" 表 18 项与四员反汇编，不必有 ROM 镜像",
  hex:Buffer.from(PRG).toString("hex")});
const head={t:"head",chan:"dd2-arith-grid/v1",batch:"P5c15",contract:"dd2-arith-grid/v1",
  rom:ROM_MD5,pg0:PG0,bank:0x2000,status0:hex(STATUS0),sp0:hex(SP0),seed0:hex(SEED0,8),
  stepsBudget:STEP_BUDGET,ramWin:hex(RAM_LO,4)+".."+hex(RAM_LO+RAM_N-1,4),
  familyWin:hex4(WIN_LO)+"-"+hex4(WIN_HI),advance:hex4(ADVANCE),streamN:STREAM_N,
  src:"tools/arithgrid.js（本文件）；静态形状前置件 tools/arithshape.js＋evidence/p5c15_shape.txt",
  impl:{reference:"boards/dd2/machine.js（真语义参照机，只跑不改）",
    model:"execModel：受限指令级模型，MODEL_OPS 内自己实现一遍，越界即抛",
    law:"lawRoute：闭式律，不走指令流，从现场直接算腿／写面／adv／出口 A,X,Y",
    compared:"G2 判 参照机⟺模型（"+CODE_W+" 列逐字符）；G3..G8 判 参照机⟺闭式律（与模型不同源）；"
      +"G18 用 one() 里同一份 lawChecks 量九种故意的错法＝判据不另抄"},
  coverDomain:{whitelist_ops:WHITELIST.size,used_ops:OPS_USED_OP.length,
    model_ops:MODEL_OPS.size,
    note:"三个数不是同一张表：whitelist＝静态用到的 op（G0 判用到的必须全在域内）；"
      +"model＝受限模型实现到的 op（超集，多出来的那些在本带没有证人）"},
  members:MEMBER_SPEC.map((m)=>({k:m.k,entry:hex4(m.entry),nodes_static:m.nodeSet.size,
    nodes_machine:MCOV[m.k].size,path_bad:PATHBAD[m.k],branch_sites:BREDGE[m.k].size,
    adv_kind:m.advKind,adv_lit:m.advLit===null?null:hex(m.advLit),
    adv_sites:m.advSites.map((a)=>hex4(a)),clamped:m.clamped,ops:m.ops})),
  tbl:{addr:hex4(TBL),entries:TBL_N,double_read_bad:TBL_DOUBLE_BAD,
    values:TBL_ENTRY.map((v)=>hex4(v)),
    members:Object.fromEntries(MEMBER_SPEC.map((m)=>["k"+m.k,hex4(m.entry)]))},
  memberLaw:{literal_set:MEMBERS_LIT.map((v)=>hex(v)),band:[BAND_LO,BAND_HI],
    band_note:"带＝[3,6) 左闭右开；G18 的 bandIncl／bandLo 两种错法从两侧各钉一次"},
  indexing:{zp_wrap:["$4a,x","$43,x","$bf,x"],abs_no_wrap:["$041e,x","$03e7,x","$0063,x"],
    machine_witness:"G14＝机器侧 cpu.ea() 记账，逐条比正解与两种错解",
    law_witness:"G18＝律侧 absWrap／zpWide 错法必须被抓住",
    unit_warning:"G14 的 over 单位是**执行次数**，ctx 侧 WIT.zpwrap/abswide 单位是**点**，不是同一个量"},
  plant:{order:["① 全 RAM 先铺窗纹 winPat(i)=(3*(i&$55)+7)&$FF（flag.pat 关闭时按 seed 走 mulberry32）",
      "② 标量格 $11 $12 $29 $2A $2B $2C",
      "③ 回读 X11=$11、X12=$12 ⇒ cellsOf 算数组格址 ⇒ 种 bf/s43/s4a/m41/s3e/v6a/v6b",
      "④ 回读 P=$29:$2A ⇒ 种流字节 P+0..P+7（址落 RAM 窗内才种）"],
    address_rule:"址一律由现场回读的 $11/$12/$29:$2A 决定，不由 ctx 决定 ⇒ 机器与本工具算同一个址",
    alias_consequence:"后种覆盖先种 ⇒ $43,x 回绕到 $11/$12、$bf,x 回绕到 $00 页这类自指别名进得了网格"
      +"（G15 负责正例与反例，G11 把这些点从决策码种数里摘出去）"},
  exit_rule:"入口＝本员表项入口址；PC 到 $B139 ⇒ cls=exit 且 adv＝此刻 A；PC 越出本员节点集 ⇒ left；"
    +"步数超 "+STEP_BUDGET+" ⇒ budget；参照机 crash／NMI 介入 ⇒ crash／intr。"
    +"后几类整点转观察（模型与律都不预测，观察归属必须落在 OBS_ALLOWED 里，否则计 whyBad）",
  enc:{inp:INP_FIELDS,inp_w:INP_W,code:CODE_FIELDS,code_w:CODE_W,cls_code:CLS_CODE,
    face_slots:FACE_SLOTS,merged_max:MERGED_MAX,
    face_alpha:"预测点 \"|\"+4×4hex 址（超出 4 格＝抛）；观察点 \"|OBS\"+count4+xor4+\"00000\"，"
      +"两套字母互斥（OBS 只可能来自观察点）",
    sentinel:"ea=ffff＝该槽没有存写（dv 无哨兵：写入值本身可以是 $FF）"},
  probe:{per_member:Object.fromEntries(MEMBER_SPEC.map((m)=>["k"+m.k,PROBES[m.k].map((q)=>q.tag)])),
    status_bits:BITSCAN.map((b)=>BITNAME[b]),blind:BIT_BLIND,
    perturbation:"一格三种（xor $5a／+1／xor $80）——单一扰动判不出『读过』",
    readable_contract:READABLE},
  counts:{points:points,judged:points-obsOnly,obs:obsOnly,mismatch:fails.length,
    exit_class:CLDIST,obs_why:OBS_WHY,law_bad:LAWBAD,layers:LAYERS.length,
    gold_point_lines:LAYER_POINTS.length},
  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes_full:l.codes.size,
    codes_decision:l.decodes.size,clobbered:l.clobPts,advs:[...l.advs],obs_why:l.why})),
  notJudged:["只判『给定现场机器怎么算怎么写』，不判『哪些现场真能出现』（可达性属取证带）",
    "四员之外的表项（k0 与 k5..k17）不在本通道；派发头 $AE66 的表读法由 G16 跨通道核对，体不执行",
    "adv 只钉『交给推进尾的值是什么、从哪来』；$B139 之后推进尾做什么不判",
    "status 两位不可观测：bit5 入口恒 1（透传与覆写不可分辨）／bit3＝D 由 G12 在入口拒判",
    "io 观察点不打分（add10 起 $0800–$1FFF 已按 &$7ff 当 RAM 镜像进判定域；剩下的 4 点是 $4000："
    +"参照机 _regLoad 的 PPU 分支条件是 addr<0x4000 且整个函数没有 case 0x4000，$4000 落到"
    +"最后的 default:return this.dataBus ⇒ 读到的是 CPU 数据总线锁存（上一条总线事务的值），"
    +"本通道 82 列没有这一列＝口径边界；★add12 勘正：本条目原先写的是'读 PPU 数据寄存器'，"
    +"那是误读——PPU 数据寄存器是 $2007，本通道读到 0 次，读 $4000 连 _syncPpu 都不触发；"
    +"★add12b 收紧两处口径：锁存说法的适用域＝$4000..$4014（$4015 有自己的 case、$4016/$4017 是"
    +"手柄位且 $4017 触发 _syncPpu、$2000..$3FFF 走 PPU 分支，三组都不并入），而'逐点 k*:$4000'"
    +"里的 $4000 是流基址 P（$29:$2A）、实际 io 读落在 P+Y ⇒ 观察点数与 io 读次数不是一个量，"
    +"两个数都由现场记账打印）；★add14：\"上一条总线事务的值\"这句血缘说法另有独立口径的机器证人"
    +"＝G19-io-openbus-lineage（分布与边界都写在那条注记里，本条目只留指针不复述读数）；"
    +"★add15 把'判它要喂进实现②与实现③'这句话量成了两个可验收的子问题（②能算出栅栏处的上一条"
    +"事务但栅栏后停住；③根本没有总线历史这个输入）＝G20-io-lineage-model-side，读数在那条注记里",
    "参照机 mos6502.js:122 二进制 sbc 的 V 式未取反＝该 SPEC 既有 quirk，本通道按参照机钉死，"
    +"不『顺手修正』成真 6502",
    "不命名 R-*；Game::tick() 不接线；领域 crate 零改动——本通道是机器级差分，不是领域重建"],
  replay:"点行＝{t:\"p\",layer,k,inp,mcode,rcode,cls,why,leg,steps,wfn,wf,path}；inp 长恒 "
    +INP_W+"（head.enc.inp 依次定宽），mcode/rcode 长恒 "+CODE_W+"（head.enc.code 依次定宽；"
    +"码长由 codeOf 末行的宽度自检钉住，不等于就抛，不会有短码混进本文件）"
    +"⇒ 重建 ctx ⇒ 按 head.plant 次序种内存 ⇒ 参照机跑到 head.exit_rule ⇒ 出口码与 mcode "
    +"逐字符相同；rcode 缺＝该点属观察域（why 给归属）。path 是给路径类闸门（G1/G10）用的"
    +"原始轨迹，读者不必信汇总数",
  gates:G,points:points,mismatch:fails.length,obs_only:obsOnly};
fs.writeFileSync(OUT,JSON.stringify(head)+"\n"+RAW_LINE+"\n"+LAYER_POINTS.join("\n")+"\n");
fs.writeFileSync(GOUT,GTEXT);
process.stdout.write(GTEXT);
if(G.some((g)=>!g.ok)) process.exitCode=1;
if(fails.length){ const grp={}; for(const f of fails){ const cols=[...new Set(f.bad.map((i)=>COL_AT[i]))].join("+");
    grp[cols]=(grp[cols]||0)+1; }
  process.stdout.write("\n失配按差异列归类："+Object.entries(grp).sort((a,b)=>b[1]-a[1])
    .map(([c,n])=>c+"×"+n).join("  ")+"\n");
  for(const f of fails.slice(0,4))
    process.stdout.write("FAIL k="+f.k+" inp="+f.inp+"\n  机器 "+f.cm+"\n  模型 "+f.cd
      +"\n  差异列 "+[...new Set(f.bad.map((i)=>COL_AT[i]))].join(",")+"\n"); }
