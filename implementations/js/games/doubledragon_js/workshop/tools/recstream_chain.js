"use strict";
/* P5b41 `$BF,x` 之上的记录流（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不连 Game::tick()、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未动）。
 *
 * P5b40 把 `$BF,x` 自己讲完了（本带「开局设置、之后透传」，写入者 81% 是同址异视图），
 * 但只到「谁写了这个字节」为止。本批接上一批末登记的下一问，答**记录流**这四件事，
 * 四问各自立证人，不许互相代证：
 *   Q1 `$2B:$2C` 这对指针，在消费发生的那一刻，是带内哪一次写入给的？
 *      ——`$2B` 自有基址写站全 ROM 有 81 个、`$2C` 有 72 个（静态普查见证据正文 §S0），
 *        而且流程序派发器 ph$0ae66 也拿它当 jmp 目标 ⇒ **静态永远答不出这一问**，
 *        只能按总线地址钩住逐笔写入，再在消费时刻回看最近一次。
 *   Q2 那次写入的值是从哪张表取的？（两级：$0422→一级表→子表基址；$0423→子表项→记录指针）
 *   Q3 记录第 11 字节被读出来之后，落到 `$BF+2/$BF+3` 的值与槽号对不对得上？
 *   Q4 `$8240` 的下标空间由谁决定？（＝记录第 11 字节；再上游＝$0422/$0423 的选择，
 *        本批只到「$0422/$0423 是谁写的」这一层普查，语义不宣称）
 *
 * 观测分层（每层独立可反证）：
 *   [W] 总线写 $2B/$2C 逐笔（**按地址钩，不按写指令基址筛**）＋ $BF..$BF+6 逐笔（口径同 P5b40，
 *       用于对账与第三层）；写手指令反解 unres 必须 0
 *   [G] 装载例程 record_pair_fetch_92d5 的五级现场：$0422／X／一级表 ROM 字／$29:$2A／
 *       $0423／Y／子表 ROM 字／$2B:$2C，逐例复算「预测==CPU 实读」
 *   [E] cmd_init_9039 入口：X＋返回址（调用者指令起始 phys＋归属例程）＋入口时刻指针
 *   [R] 两个消费站 ph$19040（读记录第 10 字节→$0499）／ph$19047（读第 11 字节→$c1,X/$c2,X）：
 *       现场＋实读字节＋ROM 镜像交叉见证＋「这条指针由哪一次成对装载给出」
 *   [S] 写回站 ph$19049 `sta $c1,X`／ph$1904b `sta $c2,X`：写入值与槽号（$BF+2/$BF+3 视图）
 *   [L] 装载三连 `ldy $bf,X`→`lda $8240,Y`→`sta $0316,X`（口径同 P5b38/P5b40）：把最后一腿
 *       「记录第 11 字节→$BF,x→$8240[·]→d」接上
 *
 * 判据（每条配一条故意改错的变异，且变异要自检是否真改到被比较的值——P5b40 的空变异教训）：
 *   D1 $2B/$2C＋$BF 窗口的每一笔总线写都反解得出写手指令（unres=0）
 *   D2 每一次 [R] 消费的指针都由**一次相邻成对写入**完整给出：$2B 写与 $2C 写在写入序列上
 *      紧邻、观测到的指针逐字节等于那两笔写入的值、且写手属已刻画装载例程 ⇒ 否则计 UNATTRIB，必须 0
 *   D3 五级复算：X==2·$0422、Y==2·$0423、$29:$2A==一级表 ROM 字、$2B:$2C==子表 ROM 字（逐例）
 *   D4 记录住在 ROM：每次 [R] 读到的字节==ROM 镜像字节；一级表／子表／记录所在的
 *      $9900..$9FFF 区间带内总线写 0 笔（MMC3 口在 $8000/$8001，天然不在这个区间内）
 *   D5 消费→写回闭合：每个 [R]@ph$19047 之后紧邻的两条 STA 写入值都等于刚读到的字节，
 *      且槽号换算与 P5b40 的同址异视图一致（`$c1,X`＝$BF+2+X、`$c2,X`＝$BF+3+X）
 *   D6 全链：每个 [S] 之后同槽第一次 [L] 读到的 `$BF,x` 必须等于该 [S] 写入值，
 *      且写进 `$0316,x` 的 d == `$8240[该值]` == ROM 镜像字节
 *   D7 与已发表对账：$BF 写入 16＝own3/alias13/unres0、装载 759 次（P5b40 全带已发表，
 *      帧数不足 60000 时一律只印 OBS 不判等）；[E] 入口次数按帧数分档判定
 *      ★own/alias 划分逐字沿用 P5b40 口径：own＝写指令自身基址＝$bf（含 sta $bf,X），
 *        alias＝基址非 $bf 但有效地址落进窗口；不按"基址==落点"划分
 *   D8 下标不越界：一级表布局域（表尾＝第一个子表起点）与每组记录数（相邻子表起点差）
 *      构成定义域，观测到的 $0422/$0423 必须落在各自定义域内
 *
 * 用法: node tools/recstream_chain.js [--tape tape_play1] [--frames 6000] [--win 3227-6000]
 *      [--json /tmp/x.jsonl]
 *      变异开关（只给变异电池用）：--mv-ownonly（写手只按基址筛）--mv-byte1（记录字节 +1）
 *      --mv-l1shift（一级表项偏移一位）--mv-nowit（摘掉 D2 的指针值交叉见证）
 *      --mv-rd10（D5 比较对象换成第 10 字节）--mv-tblshift（$8240 镜像整体取反）
 *      --mv-subshift（子表读地址 +2）--mv-slotoff（写回槽号 +1）--mv-regswap（X↔Y 互换；本带空变异，仅登记）
 *      --mv-xoff／--mv-yoff（装载现场 X／Y 记成 +2：D3 的 X 腿与 Y 腿各自单独见红）
 *      --mv-nopairadj（摘掉成对紧邻要求）--mv-domain（D8 定义域打到 0）                        */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const SUBSH=MV("--mv-subshift")?2:0;   /* 子表读地址整体偏移：改的是预测侧读的字节，D3 必须看见 */
const SLOTOFF=MV("--mv-slotoff")?1:0;  /* 写回站槽号偏移：D5 与独立总线写通道 [W] 互咬时必须看见 */
/* ★X/Y 两条腿各自单独打偏。为什么不用"X↔Y 张冠李戴"：本带 $0422=$0423=0 ⇒ X==Y==0，
   任何置换都是空变异（电池自检会标 ★否）——与 P5b40 那条"邻居字节相同"的空变异同形。*/
const XOFF=MV("--mv-xoff")?2:0;        /* 装载现场 X 记成 X+2：D3 的 X 腿必须看见 */
const YOFF=MV("--mv-yoff")?2:0;        /* 装载现场 Y 记成 Y+2：D3 的 Y 腿必须看见 */
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const cc=ours.bus.codeConst;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const hex4=(v)=>"$"+(v&0xffff).toString(16).padStart(4,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
/* ROM 镜像字节：用**当前映射**把逻辑址换成 phys（跨 bank 镜像的坑：同名 log 址在不同 bank 内容不同）*/
const romByte=(log)=>{ const ph=cpu.physOf(log&0xffff);
  if(ph<0) return null; if(cc&&cc[ph]>=0) return cc[ph]&0xff;
  return ph<SS.P.length?(SS.P[ph]&0xff):null; };
const romWord=(log)=>{ const a=romByte(log),b=romByte((log+1)&0xffff);
  return (a===null||b===null)?null:(a|(b<<8)); };
/* ── 站点常量（每个都过挂点自检）────────────────────────────────────────────── */
const ZP2B=0x2b, ZP2C=0x2c, ZP29=0x29, ZP2A=0x2a;
const A0422=0x0422, A0423=0x0423, D316=0x0316, TBL=0x8240, ABF=0x00bf, NSLOT=7;
const FETCH="record_pair_fetch_92d5";
const F_A0422=0x192d7, F_PTRLO=0x192eb, F_ST2B=0x192ed, F_PTRHI=0x192f0, F_ST2C=0x192f2;
const L1_LOG=0x992d, L1_END_LOG=0x994b;         /* 一级表：表尾＝第一个子表起点（按布局定界）*/
const ENTRY=0x19039, RD10=0x19040, RD11=0x19047, ST1=0x19049, ST2=0x1904b;
const INIT_ROUTINE="cmd_init_9039";
const LDY_BF=0x081ff, LDA_TBL=0x08201, STA_316=0x08204;
{ const chk=(ph,mn,want,rn)=>{ const d=SS.dec(ph);
    if(!(d&&d.len>0&&d.mn===mn)) throw new Error("挂点自检失败 "+hex5(ph)+" 应为 "+want+"，实为 "+((d&&d.text)||"?"));
    const r=SS.routineAt(ph); if(rn&&(!r||r.name!==rn))
      throw new Error("挂点例程自检失败 "+hex5(ph)+" 属于 "+((r&&r.name)||"?")+"，应为 "+rn); };
  chk(F_A0422,"lda","lda $0422",FETCH); chk(F_PTRLO,"lda","lda ($29),Y",FETCH);
  chk(F_ST2B,"sta","sta $2b",FETCH);   chk(F_PTRHI,"lda","lda ($29),Y",FETCH);
  chk(F_ST2C,"sta","sta $2c",FETCH);
  chk(ENTRY,"ldy","ldy #$0a",INIT_ROUTINE); chk(RD10,"lda","lda ($2b),Y",INIT_ROUTINE);
  chk(RD11,"lda","lda ($2b),Y",INIT_ROUTINE);
  chk(ST1,"sta","sta $c1,X",INIT_ROUTINE); chk(ST2,"sta","sta $c2,X",INIT_ROUTINE);
  chk(LDY_BF,"ldy","ldy $bf,X","slot_restart_tail_81f2");
  chk(LDA_TBL,"lda","lda $8240,Y","slot_restart_tail_81f2");
  chk(STA_316,"sta","sta $0316,X","slot_restart_tail_81f2");
  const d0=SS.dec(F_ST2B), d1=SS.dec(F_ST2C);
  if(!(SS.P[F_ST2B]===0x85&&SS.P[F_ST2B+1]===ZP2B&&SS.P[F_ST2C]===0x85&&SS.P[F_ST2C+1]===ZP2C))
    throw new Error("装载站存储指令字节自检失败"); }
/* ── 定义域（D8）：一级表项数＝(表尾-表头)/2；每组记录数＝相邻子表起点差/2 ───────── */
const l1Phys=(i)=>0x18000+((L1_LOG&0x1fff)+2*i);
const L1_N=Math.floor((L1_END_LOG-L1_LOG)/2);
const L1W=[]; for(let i=0;i<L1_N;i++) L1W.push((SS.P[l1Phys(i)]|(SS.P[l1Phys(i)+1]<<8))&0xffff);
const groupLen=(gi)=>{ const nxt=(gi+1<L1_N)?L1W[gi+1]:null;
  return nxt===null?null:Math.floor((nxt-L1W[gi])/2); };
/* ── lap（tick 轴，口径同 P5b12/P5b40）＋ 指令计数 ───────────────────────────── */
let frame=0, lap=-1, ic=0;
const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oeBase) oeBase(); };
/* ── [W] 写手反解（按地址钩，不按基址筛）───────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip);
    if(!d||d.len<=0||!d.mn||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) return null;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const own=(d.md==="z"||d.md==="X"||d.md==="Z")?base:null;
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,own,idx:(d.md==="X"||d.md==="Z")?"X":(d.md==="Y"?"Y":"")}; };
  /* --mv-ownonly：只承认「写指令自身基址就落在被写地址上」的形态＝人为制造基址筛盲区 */
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip);
    if(!r) continue; if(MV("--mv-ownonly")&&r.own!==addr) continue; return r; }
  return null; }
const logs=[]; let seq=0;
/* $2B/$2C 写入序列：只留最近 4 条＋累计计数（D2 要的是"最近一次"与"是否相邻"）*/
let wCnt=0, lastB=null, lastC=null, pair=null, pairN=0, wStat={own:0,alias:0,unres:0};
const pairStations={}; const wStations={};
function noteW(addr,v){ const ph=cpu.physOf(cpu.pc);
  const r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null, ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  const chan=!r?"unres":((r.base===addr&&r.idx==="")?"own":"alias");
  wCnt++;
  const e={f:frame,lap,ic,seq:wCnt,addr,pc:hex5(ph),ip:ip===null?null:hex5(ip),
    txt:r?r.txt:"(未反解)",ownR,chan,v};
  if(chan==="unres") wStat.unres++; else if(chan==="own") wStat.own++; else wStat.alias++;
  bump(wStations,(ip===null?("pc "+hex5(ph)):hex5(ip)+" "+e.txt)+" @"+(ownR||"?"));
  const rec={f:frame,ic,seq:e.seq,ip:e.ip,txt:e.txt,ownR,chan,v};
  if(addr===ZP2B) lastB=rec; else lastC=rec;
  /* 成对装载＝$2B 写与 $2C 写在写入序列上紧邻（中间没有任何 $2B/$2C 写入）*/
  /* 成对＝两笔写在写入序列上紧邻；--mv-nopairadj 摘掉紧邻要求 */
  if(addr===ZP2C&&lastB&&lastC&&(lastC.seq===lastB.seq+1||MV("--mv-nopairadj"))){
    pair={f:frame,lap,ic,b:lastB,c:lastC,seq:wCnt}; pairN++;
    bump(pairStations,(lastB.ip||"?")+"→"+(lastC.ip||"?")+" @"+(lastB.ownR||"?")); }
  return e; }
/* $BF..$BF+6 写入（口径同 P5b40，用于对账与 [S] 的独立通道）*/
const bfW=[]; const bfChan={own:0,alias:0,unres:0,poke:0};
let romWinWrites=0, tbl9900Writes=0; const tbl9900Writers={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=0x8000&&addr<0xa000) romWinWrites++;
  if(addr>=0x9900&&addr<=0x9fff){ tbl9900Writes++;
    bump(tbl9900Writers,hex5(cpu.physOf(cpu.pc))+" "+((SS.routineAt(cpu.physOf(cpu.pc))||{}).name||"?")); }
  if(addr===ZP2B||addr===ZP2C){ noteW(addr,value); return ow(addr,value); }
  if(addr<ABF||addr>=ABF+NSLOT) return ow(addr,value);
  const slot=addr-ABF, ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  /* ★通道口径沿用 P5b40 已发表定义（tools/bfvalue_chain.js）：own＝"写指令自身基址＝$bf"，
     含 sta $bf,X；不是"基址==落点且无索引"。两种定义在本带上差一笔（f3209 的 sta $bf,X
     slot0 在 P5b40 口径下算 own、在本量具初版里算 alias），总数/装载/unres 全等，
     属定义差异而非数据冲突；此处向已发表口径对齐，以免同一指标出现两个数。 */
  const own=!!(r&&r.base===ABF);
  const chan=!r?"unres":(!own?"alias":"own");
  if(chan==="own") bfChan.own++; else if(chan==="alias") bfChan.alias++; else bfChan.unres++;
  bfW.push({s:seq++,t:"W",f:frame,lap,ic,slot,addr,pre:m[addr],v:value,
    ip:r?hex5(r.ip):null,txt:r?r.txt:"(未反解)",chan,
    ownR:r?((SS.routineAt(r.ip)||{}).name||null):null,x:cpu.x,y:cpu.y});
  return ow(addr,value); };
/* ── [G] 装载例程五级现场 ─────────────────────────────────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
const fetches=[]; let curF=null, fetchAbort=0, fetchLoHits=0;
hook(F_A0422,(c,orig)=>{ const a22=m[A0422]; orig(c);
  if(curF){ fetchAbort++; }
  curF={s:seq++,t:"G",f:frame,lap,ic,a0422:a22,a22After:c.a}; });
hook(F_PTRLO,(c,orig)=>{ if(!curF||curF.f!==frame){ fetchAbort++;
    curF={s:seq++,t:"G",f:frame,lap,ic,a0422:m[A0422],a22After:null,note:"入口现场缺（异常路径）"}; }
  const x=c.x&0xff, y=c.y&0xff, p29=m[ZP29]|(m[ZP2A]<<8);
  fetchLoHits++; orig(c);
  curF.x=MV("--mv-regswap")?(c.y&0xff):((x+XOFF)&0xff);
  curF.y=(y+YOFF)&0xff; curF.a0423=m[A0423];
  curF.p29=p29; curF.p29Ph=cpu.physOf(p29);
  curF.l1Idx=Math.floor((x/2)); curF.l1Log=(L1_LOG+2*x)&0xffff;
  curF.l1Pred=MV("--mv-l1shift")?romWord((L1_LOG+2*(x+2))&0xffff):romWord(curF.l1Log);
  curF.lo=c.a;
  curF.srcLoLog=(p29+y+SUBSH)&0xffff; curF.srcLoPh=cpu.physOf(curF.srcLoLog);
  curF.subPred=romByte(curF.srcLoLog); });
hook(F_ST2B,(c,orig)=>{ orig(c); if(!curF||curF.f!==frame) return;
  curF.lo2=m[ZP2B]; curF.loOk=(curF.lo2===curF.lo); });
hook(F_PTRHI,(c,orig)=>{ const y=c.y&0xff; orig(c); if(!curF||curF.f!==frame) return;
  curF.hi=c.a; curF.srcHiLog=(curF.p29+y+SUBSH)&0xffff; curF.srcHiPh=cpu.physOf(curF.srcHiLog);
  curF.subPredHi=romByte(curF.srcHiLog); });
hook(F_ST2C,(c,orig)=>{ orig(c); if(!curF||curF.f!==frame) return;
  const p=m[ZP2B]|(m[ZP2C]<<8);
  curF.ptr=p; curF.ptrOk=(p===(((curF.lo2===undefined?255:curF.lo2))|(c.a<<8)));
  curF.subWordPred=(curF.subPred===null||curF.subPredHi===null)?null:((curF.subPred|curF.subPredHi<<8)&0xffff);
  curF.recLo=(curF.subPred===null)?null:curF.subPred;
  fetches.push(curF); curF=null; });
/* ── [E] 入口 ＋ [R] 消费 ＋ [S] 写回 ─────────────────────────────────────── */
const entries=[], reads=[], writesBack=[];
hook(ENTRY,(c,orig)=>{ const sp=cpu.sp;
  const rl=m[0x100|((sp+1)&0xff)], rh=m[0x100|((sp+2)&0xff)];
  const retLog=((rh<<8)|rl)&0xffff, retPh=cpu.physOf((retLog-1)&0xffff);
  entries.push({s:seq++,t:"E",f:frame,lap,ic,x:c.x,retLog,retPh:hex5(retPh),
    retOwn:(SS.routineAt(retPh)||{}).name||"(未归属)",
    ptr:m[ZP2B]|(m[ZP2C]<<8),pairSeq:pair?pair.seq:null,pairF:pair?pair.f:null,pairIp:pair?(pair.b.ip||"?"):null,pairOwn:pair?(pair.b.ownR||"?"):null});
  orig(c); });
let curR11=null; let curR10=null;
for(const [ph,which] of [[RD10,10],[RD11,11]]) hook(ph,(c,orig)=>{
  const ptr=m[ZP2B]|(m[ZP2C]<<8), y=c.y&0xff, eff=(ptr+y)&0xffff;
  const own=(pair&&pair.b.ownR===FETCH&&pair.c.ownR===FETCH);
  const witness=!MV("--mv-nowit")&&(pair?((ptr&0xff)===pair.b.v&&((ptr>>8)===pair.c.v)):false);
  orig(c);
  const gotRaw=MV("--mv-byte1")?((c.a+1)&0xff):c.a;   /* 变异打在源头：D4 镜像见证与 D5 写回比较都要看见 */
  const e={s:seq++,t:"R",f:frame,lap,ic,site:hex5(ph),which,x:c.x&0xff,y,ptr,eff,
    effPh:cpu.physOf(eff),got:gotRaw,gotRaw,
    rom:romByte(eff),pairSeq:pair?pair.seq:null,pairF:pair?pair.f:null,
    pairIp:pair?(pair.b.ip||"?")+"/"+(pair.c.ip||"?"):null,pairOwn:pair?(pair.b.ownR||"?"):null,
    own:own?1:0,wit:witness?1:0,gap:wCnt-(pair?pair.seq:wCnt)};
  e.romOk=(e.rom!==null&&e.rom===e.gotRaw)?1:0;
  reads.push(e); if(which===11) curR11=e; else curR10=e; });
for(const [ph,off,view] of [[ST1,2,"$c1,X"],[ST2,3,"$c2,X"]]) hook(ph,(c,orig)=>{
  const x=c.x&0xff, a=c.a;
  const o2=off+SLOTOFF, zp=(ABF+o2+x)&0xff, slot=(ABF+o2+x)-ABF;  /* $c1,X＝$BF+2+X、$c2,X＝$BF+3+X */
  const pre=m[zp]; orig(c);
  writesBack.push({s:seq++,t:"S",f:frame,lap,ic,site:hex5(ph),view,off:o2,x,slot,
    zp:zp.toString(16).padStart(2,"0"),pre,v:m[zp],want:a,
    /* --mv-rd10：把写回侧的比较对象换成"记录第 10 字节"那次读取（D5 必须看见差别）*/
    rSeq:(MV("--mv-rd10")&&curR10?curR10.s:(curR11?curR11.s:null)),
    rGot:(MV("--mv-rd10")&&curR10?curR10.got:(curR11?curR11.got:null)),
    rPtr:curR11?curR11.ptr:null,rSite:curR11?curR11.site:null}); });
/* ── [L] 装载三连（口径同 P5b38/P5b40；本批只用于接最后一腿）────────────────── */
const loads=[]; let curL=null;
hook(LDY_BF,(c,orig)=>{ const X=c.x&0xff; orig(c); if(!inWin(frame)) return;
  curL={s:seq++,t:"L",f:frame,lap,ic,slot:X,bf:m[ABF+X],y:c.y,yOk:(c.y===m[ABF+X])}; });
hook(LDA_TBL,(c,orig)=>{ orig(c); if(!curL||curL.f!==frame||curL.slot!==(c.x&0xff)) return;
  const bf=curL.bf;
  curL.tbl=c.a;  const romT=romByte((TBL+curL.y)&0xffff);
  curL.tblRom=MV("--mv-tblshift")?((~(romT===null?0:romT))&0xff):romT; });
hook(STA_316,(c,orig)=>{ orig(c); if(!curL||curL.f!==frame||curL.slot!==(c.x&0xff)) return;
  curL.d=m[D316+curL.slot]; loads.push(curL); curL=null; });
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk){ for(const [a,v] of pk){
      if(a===ZP2B||a===ZP2C){ wCnt++; const e={f,ic,seq:wCnt,addr:a,pc:"poke",ip:"poke",
          txt:"(磁带 poke)",ownR:null,chan:"poke",v};
        if(a===ZP2B) lastB=e; else lastC=e;
        if(a===ZP2C&&lastB&&lastC&&lastC.seq===lastB.seq+1){ pair={f,lap:-1,ic,b:lastB,c:lastC,seq:wCnt}; pairN++; } }
      if(a>=ABF&&a<ABF+NSLOT){ bfChan.poke++;
        bfW.push({s:seq++,t:"W",f,lap:-1,ic,slot:a-ABF,addr:a,pre:m[a],v,ip:"poke",
          txt:"(磁带 poke)",chan:"poke",ownR:null}); }
      m[a]=v; } }
  ours.frame(); }
/* ── 判据与报告（stdout 必须确定性：不印时间、不印绝对路径）─────────────────── */
/* ★口径：记录流的消费站只在开局初始化那一帧跑（本带 f3209），本来就早于播放窗 3227——
 * 判据一律按**全跑事件**，窗口只用于 [L] 装载侧（与 P5b40 可比）。
 * 首版拿 inWin 切 [R]/[G]，把唯一的证人切成了 0 样本，D2 当场以"空判据"红给自己看。*/
const inWinR=reads;
const R11=reads.filter((e)=>e.which===11), R10=reads.filter((e)=>e.which===10);
const inWinG=fetches;
const ownR=reads.filter((e)=>e.own===1&&e.wit===1);
const unattrib=reads.filter((e)=>!(e.own===1&&e.wit===1));
const winNote="　※[L] 装载侧只统计窗 "+S0+".."+(S1-1)+"（与 P5b40 同口径）＝"+loads.length+" 条";
const dom=(arr,k)=>JSON.stringify(arr.reduce((o,e)=>{o[k(e)]=(o[k(e)]||0)+1;return o;},{}));
console.log("== P5b41 `$BF,x` 之上的记录流（tape="+TAPE+" 帧 0.."+(N-1)+"，消费侧窗 "+S0+".."+(S1-1)+"）==");
console.log("[挂点自检] 装载例程 "+FETCH+" 五站＋"+INIT_ROUTINE+" 入口/两读站/两写回站＋装载三连 全部通过");
console.log("[S0 静态普查] $2B 自有基址写站（全 ROM，形态普查口径同 P5b30）见证据正文 ⇒ 本批不改静态文件，只登记：");
console.log("            一级表 log "+hex4(L1_LOG)+" 布局域＝"+L1_N+" 项（表尾＝第一个子表起点 "+hex4(L1_END_LOG)+"）"
  +"　各项（ROM 现读）="+L1W.map((w)=>hex4(w)).join(" "));
console.log("[窗口] 总线写 $2B/$2C＝"+(wStat.own+wStat.alias+wStat.unres)+" 笔（own "+wStat.own
  +"／alias "+wStat.alias+"／unres "+wStat.unres+"）成对装载事件＝"+pairN
  +"　按站="+Object.entries(pairStations).sort((a,b)=>b[1]-a[1]).slice(0,6).map(([k,v])=>k+"×"+v).join("  "));
console.log("[窗口] 总线写 $bf..$bf+"+(NSLOT-1)+"＝"+bfW.length+"（own "+bfChan.own
  +"／alias "+bfChan.alias+"／unres "+bfChan.unres+"／poke "+bfChan.poke+"）");
console.log("[装载] "+FETCH+" 走完五站＝"+fetches.length+"（窗内 "+inWinG.length
  +"）`lda ($29),Y` 命中＝"+fetchLoHits+" 入口现场异常（跨帧/抢占）＝"+fetchAbort);
console.log("[入口] "+INIT_ROUTINE+" 入口＝"+entries.length+" 次　按调用者="
  +JSON.stringify(entries.reduce((o,e)=>{o[e.retOwn+"@"+e.retPh]=(o[e.retOwn+"@"+e.retPh]||0)+1;return o;},{})));
entries.forEach((e)=>console.log("  f"+e.f+" X="+e.x+" 返回址="+hex4(e.retLog)+"@"+e.retPh+" ["+e.retOwn
  +"] 入口时 $2B:$2C="+hex4(e.ptr)+"　成对装载=f"+(e.pairF===null?"?":e.pairF)+" seq"+e.pairSeq
  +" @"+e.pairIp+" ["+(e.pairOwn||"?")+"]"))
console.log("── [G] 装载五级现场（逐例复算；本批 "+fetches.length+" 例，全列）──");
fetches.forEach((e)=>console.log("  f"+e.f+" $0422="+hex2(e.a0422)+"→X="+e.x+" 一级表 "+hex4(e.l1Log)
  +" 预测"+(e.l1Pred===null?"不可读":hex4(e.l1Pred))+" 实装 $29:$2A="+hex4(e.p29)+"(ph "+e.p29Ph+")"
  +"　$0423="+hex2(e.a0423)+"→Y="+e.y+" 子表 "+hex4(e.srcLoLog)+"(ph "+e.srcLoPh+") 预测"+hex2(e.subPred)
  +"+"+hex2(e.subPredHi)+" 实装 $2B:$2C="+hex4(e.ptr)+" 低字节两读一致="+((e.loOk===undefined)?"?":(e.loOk?1:0))));
console.log("── [R] 消费站逐例（指针归属＋ROM 交叉见证）──");
reads.forEach((e)=>console.log("  "+e.site+"（第 "+e.which+" 字节）f"+e.f+" X="+e.x+" Y="+e.y
  +" $2B:$2C="+hex4(e.ptr)+"→读 "+hex4(e.eff)+"(ph "+e.effPh+") 实读 "+hex2(e.got)
  +" ROM 镜像 "+(e.rom===null?"不可读":hex2(e.rom))+" 一致="+e.romOk
  +"　归属成对装载=f"+e.pairF+" "+e.pairIp+" @"+e.pairOwn+" 写手已刻画="+e.own
  +" 值侧见证="+e.wit+" 装载后写入数="+e.gap));
console.log("── [S] 写回站逐例（值与槽号）──");
writesBack.forEach((e)=>console.log("  "+e.site+" "+e.view+" f"+e.f+" X="+e.x+"→slot"+e.slot
  +" 写 "+e.zp.toString(16).padStart(2,"0")+"："+hex2(e.pre)+"→"+hex2(e.v)
  +" 期望="+hex2(e.want)+" 来自 [R]@"+e.rSite+" seq"+e.rSeq+" 值 "+hex2(e.rGot)));
console.log("[消费合计] 窗内 [R]＝"+inWinR.length+"（第10字节 "+R10.length+"／第11字节 "+R11.length
  +"）指针值域="+dom(inWinR,(e)=>hex4(e.ptr))+" 实读值域（第11字节）="+dom(R11,(e)=>hex2(e.got)));
console.log("[写回合计] [S]＝"+writesBack.length+" 按站槽号="
  +JSON.stringify(writesBack.reduce((o,e)=>{o[e.site+"→slot"+e.slot]=(o[e.site+"→slot"+e.slot]||0)+1;return o;},{})));
console.log("[装载合计] 窗内 [L]＝"+loads.length+" 按槽="
  +JSON.stringify(loads.reduce((o,e)=>{o["slot"+e.slot]=(o["slot"+e.slot]||0)+1;return o;},{}))
  +" $BF,x 值域="+dom(loads,(e)=>hex2(e.bf))+" 写入 d 值域="+dom(loads,(e)=>hex2(e.d)));
console.log("[登记] 带内对 $8000-$9FFF 总线写="+romWinWrites+" 笔（含 MMC3 口，正常机器行为）；"
  +"表区间 $9900..$9FFF 写="+tbl9900Writes+" 笔（写手="
  +Object.entries(tbl9900Writers).sort((a,b)=>b[1]-a[1]).slice(0,4).map(([k,v])=>k+"×"+v).join("  ")+")");
/* 判据 */
const A=[]; const OBS=[]; const chk=(id,ok,msg)=>{ A.push({id,ok:!!ok,msg}); };
chk("D1 $2B/$2C＋$BF 窗口每笔总线写都反解得出写手",wStat.unres===0&&bfChan.unres===0,
  "$2B/$2C unres="+wStat.unres+" $BF unres="+bfChan.unres
  +"（$2B/$2C 总笔="+(wStat.own+wStat.alias+wStat.unres)+" $BF 总笔="+bfW.length
  +"，通道 own/alias/poke＝"+bfChan.own+"/"+bfChan.alias+"/"+bfChan.poke+"）");
chk("D2 每一次消费的指针都由一次相邻成对装载完整给出（写手已刻画＋值侧逐字节见证）",
  inWinR.length>0&&unattrib.length===0,
  "窗内消费="+inWinR.length+" 已归属="+ownR.length+" UNATTRIB="+unattrib.length
  +(unattrib.length?" 前 4 例="+unattrib.slice(0,4).map((e)=>"f"+e.f+" "+e.site+" 写手已刻画="
    +e.own+" 值侧见证="+e.wit+" 装载后写入数="+e.gap+" @"+e.pairOwn).join(" | "):"")
  +"　装载后到读之间的 $2B/$2C 写入数 max="+inWinR.reduce((a,e)=>Math.max(a,e.gap),0)
  +"（这条＝「指针内容完全由那一次装载解释」，不是只数样本）"+(inWinR.length?"":"　★样本=0 ⇒ 本条是空判据"));
{ const badX=fetches.filter((e)=>e.x!==((e.a0422<<1)&0xff));
  const badY=fetches.filter((e)=>e.y!==((e.a0423<<1)&0xff));
  const bad29=fetches.filter((e)=>e.l1Pred!==null&&e.l1Pred!==e.p29);
  const badPtr=fetches.filter((e)=>e.subWordPred!==null&&e.subWordPred!==e.ptr);
  const badLo=fetches.filter((e)=>e.loOk===false);
  chk("D3 五级复算 X=2·$0422 / Y=2·$0423 / $29:$2A==一级表 ROM 字 / $2B:$2C==子表 ROM 字",
    fetches.length>0&&badX.length===0&&badY.length===0&&bad29.length===0&&badPtr.length===0
    &&badLo.length===0&&fetchAbort===0,
    "例数="+fetches.length+" X 失配="+badX.length+" Y 失配="+badY.length
    +" 一级表失配="+bad29.length+" 子表失配="+badPtr.length+" 低字节两读不一致="+badLo.length
    +" 入口现场异常="+fetchAbort
    +(bad29.length?" 例 f"+bad29[0].f+" 预测"+hex4(bad29[0].l1Pred)+" 实装"+hex4(bad29[0].p29):"")
    +(badPtr.length?" 例 f"+badPtr[0].f+" 预测"+hex4(badPtr[0].subWordPred)+" 实装"+hex4(badPtr[0].ptr):"")+(fetches.length?"":"　★样本=0 ⇒ 本条是空判据"));}
{ const badRom=reads.filter((e)=>e.romOk!==1);
  chk("D4 记录住在 ROM：每次实读==ROM 镜像字节，且表区间带内零总线写",
    reads.length>0&&badRom.length===0&&tbl9900Writes===0,
    "读事件="+reads.length+" 镜像不一致="+badRom.length
    +" 表区间 $9900..$9FFF 写="+tbl9900Writes
    +(badRom.length?" 例 f"+badRom[0].f+" "+badRom[0].site+" 实读"+hex2(badRom[0].gotRaw)
      +" 镜像"+(badRom[0].rom===null?"不可读":hex2(badRom[0].rom)):"")+(reads.length?"":"　★样本=0 ⇒ 本条是空判据")); }
{ const badVal=writesBack.filter((e)=>e.v!==e.rGot||e.want!==e.rGot);
  /* 勘误：首版写 parseInt(e.site,16)（e.site 是 "ph$19049"）＝NaN ⇒ 恒判失配。
     槽号偏移必须由事件自带的 off 判，站号比对用 hex5 字符串。*/
  const badSlot=writesBack.filter((e)=>e.slot!==e.x+e.off||e.zp!==(ABF+e.off+e.x).toString(16).padStart(2,"0")
      ||e.site!==(e.off===2?hex5(ST1):hex5(ST2)));
  const RD11_HEX=hex5(RD11);
  const badSeq=writesBack.filter((e)=>e.rSite!==RD11_HEX);
  /* 独立证人：[S] 来自"指令站点"钩子、[W] 来自"总线地址窗"钩子，两条通道必须逐笔咬上。
     没这条，槽号或落点地址算错在 D5 内部自洽、看不出来。*/
  const badXW=writesBack.filter((e)=>!bfW.some((w)=>w.f===e.f&&w.slot===e.slot&&w.v===e.v));
  chk("D5 写回闭合：两条 STA 写入值==刚读到的第 11 字节，槽号换算＝$c1,X→+2 / $c2,X→+3",
    writesBack.length>0&&badVal.length===0&&badSlot.length===0&&badSeq.length===0
    &&badXW.length===0,
    "写回="+writesBack.length+" 值失配="+badVal.length+" 槽号失配="+badSlot.length
    +" 上游读站非 ph$19047 的="+badSeq.length+" 与总线写窗 [W] 咬不合="+badXW.length
    +(badVal.length?" 例 f"+badVal[0].f+" 写"+hex2(badVal[0].v)+" 期望"+hex2(badVal[0].want)
      +" [R]值"+hex2(badVal[0].rGot):"")+(writesBack.length?"":"　★样本=0 ⇒ 本条是空判据"));}
{ const chain=[]; let miss=0, dBad=0;
  for(const S of writesBack){ let hit=null;
    for(const L of loads){ if(L.slot!==S.slot) continue; if(L.f<S.f) continue; hit=L; break; }
    if(!hit){ miss++; continue; }
    if(hit.bf!==S.v){ chain.push("f"+S.f+" slot"+S.slot+" 写"+hex2(S.v)+" 但首次装载读到 "+hex2(hit.bf)); }
    else if(hit.d!==hit.tblRom){ dBad++; } }
  chk("D6 全链：写回的字节→该槽首次装载读到的 $BF,x 相同→d==$8240[该值]==ROM 镜像",
    writesBack.length>0&&miss===0&&dBad===0&&chain.length===0,
    "写回="+writesBack.length+" 找不到后续装载="+miss+" 值不一致="+chain.length
    +" d!=表镜像="+dBad+(chain.length?" 前 3 条="+chain.slice(0,3).join(" | "):"")+(writesBack.length?"":"　★样本=0 ⇒ 本条是空判据")); }
{ const full=(N>=60000);
  const expBF=full?[16,3,13,0,759]:null;
  const got=[bfW.length,bfChan.own,bfChan.alias,bfChan.unres,loads.length];
  if(full) chk("D7 与已发表对账（P5b40 全带：$BF 写 16＝own3/alias13/unres0；装载 759）",
    String(got)===String(expBF), "本跑="+String(got)+" 已发表="+String(expBF));
  else OBS.push("D7 OBS：帧数="+N+"<60000 ⇒ 只登记 $BF 写="+String(got)+"，不与 P5b40 全带数判等");
  const expE=(N>=60000)?2:1;
  if(N>=60000) chk("D7b 入口次数（全带两轮 init＝f3209 与 f52149）",entries.length===2,
    "入口="+entries.length+" 帧列表="+entries.map((e)=>"f"+e.f).join(","));
  else OBS.push("D7b OBS：本跑帧="+N+" ⇒ 入口="+entries.length+"（预期随帧数变化，不判等）"); }
{ const gi=inWinG.length?inWinG.map((e)=>e.a0422):fetches.map((e)=>e.a0422);
  const gsrc=fetches;
  const badG=gsrc.filter((e)=>e.a0422>=L1_N);
  const badI=gsrc.filter((e)=>{ const n=groupLen(e.a0422); return n!==null&&e.a0423>=n; });
  const LIM=MV("--mv-domain")?0:L1_N;   /* 定义域打到 0：检测器必须立刻喊（"改成 8"在本带是空变异）*/
  const badG2=gsrc.filter((e)=>e.a0422>=LIM);
  chk("D8 下标不越界：$0422<一级表布局域("+LIM+")，$0423<该组记录数（相邻子表起点差/2）",
    gsrc.length>0&&badG2.length===0&&badI.length===0,
    "例数="+gsrc.length+" $0422 值域="+JSON.stringify([...new Set(gsrc.map((e)=>e.a0422))].sort((a,b)=>a-b))
    +"（定义域 "+LIM+"）$0423 值域="
    +JSON.stringify([...new Set(gsrc.map((e)=>e.a0423))].sort((a,b)=>a-b))
    +" 越界(一级)="+badG2.length+" 越界(组内)="+badI.length
    +"　各组合="+JSON.stringify(gsrc.reduce((o,e)=>{o["$0422="+e.a0422+",组内="+e.a0423]
      =(o["$0422="+e.a0422+",组内="+e.a0423]||0)+1;return o;},{}))+(gsrc.length?"":"　★样本=0 ⇒ 本条是空判据")); }
console.log("── 判据 ──");
for(const a of A) console.log("["+a.id+"] "+(a.ok?"PASS":"FAIL")+"　"+a.msg);
for(const o of OBS) console.log("[OBS] "+o);
const bad=A.filter((a)=>!a.ok);
console.log("[总计] "+(A.length-bad.length)+"/"+A.length+" PASS"+(bad.length?"　失败="+bad.map((a)=>a.id).join(" | "):""));
if(arg("--json","")!==""){ fs.writeFileSync(arg("--json"),
  [...fetches,...entries,...reads,...writesBack,...bfW,...loads].sort((a,b)=>a.s-b.s)
    .map((e)=>JSON.stringify(e)).join("\n")+"\n");
  console.log("[json] 写出 "+arg("--json")+" 事件="+[fetches,entries,reads,writesBack,bfW,loads]
    .reduce((a,b)=>a+b.length,0)); }
if(bad.length) process.exitCode=1;
