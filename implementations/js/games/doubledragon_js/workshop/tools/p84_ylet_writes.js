"use strict";
/* P5b84 装载腿取证：`typepos_table_81b7` 的 `LDY $042C,X` 里那个 Y 从哪来（纯取证采集器，
 * 零规则落地；不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不改 Rust、不动 golden／idiom）。
 *
 * 本工具要回答的三问（口径逐字沿用 P5b40/P5b42/P5b83：写手按**地址窗口**钩，不按基址筛；
 * 写事件 PC 与**指令起始 PC** 分开记）：
 *   链1 到达名册：窗口 $042C..$0432 每一笔总线写反解出写手指令起始址＋寻址形态＋例程归属；
 *                ★同一字节可以属**不同数组**（`sta $42C,x` 与 `dec $430,x` 都能落 $0430）⇒
 *                数组归属只认写指令自己的形态，不认地址区间。
 *   链2 值侧来源：每个已登记站配一个静态来源模型，逐笔预测写入值（模型表 SRC 在启动时
 *                逐字节自检反汇编，自检不过启动即抛）。
 *   链3 读时刻咬合：`ph$181ba lda $81ec,Y` 那一刻的 Y 必须等于同槽 `$042C,x` 的最近写入值，
 *                且从那次写入到本次读之间该字节零改写（gap==0）。
 *   链4 入口归属：三处 `JSR $81b7`（ph$1816f／ph$18180／ph$18283）逐次记录槽号 X 与
 *                **实际进入的物理址＋bank**（JSR 写的是逻辑 $81b7，落在哪个物理段是动态事实；
 *                $81CA 那批的 bank 混淆教训不重犯）。
 * pokes 走 m[a]=v 不经 bus.write ⇒ 单列 chan="poke"（与 domain_trace 同口径）。
 * 用法: node tools/p84_ylet_writes.js --tape tape_advL4 --frames 11200 --json /tmp/p84/w_advl4.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const N=parseInt(arg("--frames","11200"),10);
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, P=SS.P;
const h2=(v)=>(v&0xff).toString(16).padStart(2,"0");
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const romByte=(log)=>{ const ph=cpu.physOf(log&0xffff);
  if(ph<0) return null; const cc=ours.bus.codeConst;
  if(cc&&cc[ph]>=0) return cc[ph]&0xff; return ph<P.length?(P[ph]&0xff):null; };
/* ── 本批四格常量＋装载例程五站（启动即逐字节自检）──────────────────────────── */
const YLO=0x042c, YHI=0x0432;             /* 窗口（$42C,x 的 x=0..6 ⇒ $042C..$0432）*/
const ANG_TBL=0x81ec, SFX_TBL=0x81fe, ANG_STO=0x030f, SFX_STO=0x0063;
const ENTRY=0x181b7;                       /* typepos_table_81b7 入口（phys）*/
const STA_ANG=0x181bd, LDBE=0x181c5, STA_SFX=0x181c7;
const CALLERS=[0x1816f,0x18180,0x18283];   /* 三处 JSR $81b7 的指令起始址 */
{ const want=[[ENTRY,"ldy",YLO],[0x181ba,"lda",ANG_TBL],[STA_ANG,"sta",ANG_STO],
    [0x181c0,"lda",SFX_TBL],[0x181c3,"cmp",null],[LDBE,"beq",null],[STA_SFX,"sta",SFX_STO]];
  for(const [ph,mn,abs] of want){ const d=SS.dec(ph);
    if(!(d&&d.mn===mn)) throw new Error("装载例程自检失败 "+hex5(ph)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    if(abs!==null){ const eff=(d.abs!==undefined&&d.abs!==null)?d.abs:d.zp;
      if(eff!==abs) throw new Error("装载例程操作数自检失败 "+hex5(ph)+" 期望 "+hex4(abs)+"，实为 "+((d&&d.text)||"?")); } }
  for(const ip of CALLERS){ const d=SS.dec(ip);
    if(!(d&&d.mn==="jsr"&&d.abs===0x81b7)) throw new Error("调用站自检失败 "+hex5(ip)+" 实为 "+((d&&d.text)||"?")); } }
/* ── 已登记写手站＋静态来源模型（首轮为空＝名册普查；补全后逐笔预测）────────── */
/* SRC[ip]={addr 期望落点(null=窗口内任意),kind,why, 以及各 kind 需要的自检字段} */
const SRC={
  0x186e9:{addr:0x042c,kind:"romYmask",tbl:0x8705,src:0x00e2,mask:0x0f,
    why:"slot_script_index_86df  ldx $3b / lda $E2,x / and #$0f / tay / lda $8705,y / sta $042C,x"},
  0x186f9:{addr:0x042e,kind:"swapC0",src:0x00e0,
    why:"同例程非早退腿  lda $E0,x / and #$c0 / asl / bcc / ora #$40 / sta $042E,x（高两位互换）"},
  0x18701:{addr:0x042e,kind:"andC0",src:0x00e0,
    why:"同例程 $63,x 负值早退腿  lda $E0,x / and #$c0 / sta $042E,x（不互换）"},
  0x184b3:{addr:0x0430,kind:"imm",val:0x05,
    why:"slot_selector_a_845c  lda #$5 / sta $0430,X"},
  0x1ee59:{addr:0x0432,kind:"immY",val:0x04,
    why:"attract_screen_init_ee28  ldy #$4 / sty $0432"},
  0x1820c:{addr:0x0430,kind:"rmwDec",why:"timer80_state_gate_8207  dec $0430,X（RMW 双腿）"},
  0x18232:{addr:0x0430,kind:"rmwDec",why:"timer40_state_gate_822d  dec $0430,X（RMW 双腿）"},
  0x18427:{addr:0x0432,kind:"rmwDec",why:"countdown_tick_8422  dec $0432,X（RMW 双腿）"},
  /* ★异 bank 站：逻辑形态与 ph$18427 一模一样，但物理段在 bank4。
     采集器与判据的名册必须对称——首版只判据登记了它，于是本工具按带报
     「未登记站写 4 笔（play_l12）／2 笔（2p）」，被验收跑第②步的 per-band unknown=0 门槛抓到。*/
  0x08a97:{addr:0x0432,kind:"rmwDec",why:"slot_service_main_8a5d  dec $0432,X（异 bank／RMW 双腿）"},
  0x1fd7b:{addr:null,kind:"fillA",why:"page4_fill_shift  sta ($4),Y（A 为填充值）"}};
/* 逐站自检：助记符＋落点＋（模型需要的）前置指令字节，自检不过启动即抛 */
{ const need={0x186e9:["sta",0x042c],0x186f9:["sta",0x042e],0x18701:["sta",0x042e],
    0x184b3:["sta",0x0430],0x1ee59:["sty",0x0432],0x1820c:["dec",0x0430],0x18232:["dec",0x0430],
    0x18427:["dec",0x0432],0x08a97:["dec",0x0432],0x1fd7b:["sta",null]};
  for(const ip of Object.keys(need).map((k)=>parseInt(k,10))){ const d=SS.dec(ip);
    const [mn,abs]=need[ip];
    if(!(d&&d.mn===mn)) throw new Error("写手站自检失败 "+hex5(ip)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    if(abs!==null){ const eff=(d.abs!==undefined&&d.abs!==null)?d.abs:d.zp;
      if(eff!==abs) throw new Error("写手站落点自检失败 "+hex5(ip)+" 期望 $"+abs.toString(16)+"，实为 "+((d&&d.text)||"?")); } }
  const chain=[[0x186df,"ldx",0x3b],[0x186e1,"lda",0x00e2],[0x186e3,"and",0x0f],[0x186e5,"tay",null],
    [0x186e6,"lda",0x8705],[0x184b1,"lda",0x05],[0x1ee57,"ldy",0x04],[0x186f0,"lda",0x00e0],
    [0x186f2,"and",0xc0],[0x186f4,"asl",null],[0x186f5,"bcc",null],[0x186f7,"ora",0x40],
    [0x186fd,"lda",0x00e0],[0x186ff,"and",0xc0]];
  for(const [ph,mn,imm] of chain){ const d=SS.dec(ph);
    if(!(d&&d.mn===mn)) throw new Error("模型前置自检失败 "+hex5(ph)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    if(imm!==null){ const v=(d.imm!==undefined&&d.imm!==null)?d.imm:((d.abs!==undefined&&d.abs!==null)?d.abs:d.zp);
      if(v!==imm) throw new Error("模型前置操作数自检失败 "+hex5(ph)+" 实为 "+((d&&d.text)||"?")); } }
  for(const ip of [0x1820c,0x18232,0x18427,0x08a97]){ const d=SS.dec(ip);
    if(!(d&&d.md==="A")) throw new Error("rmwDec 站必须是绝对变址 "+hex5(ip)+" md="+(d&&d.md)); } }
if(MV("--mv-src-selftest")) throw new Error("内部：变异钩子 --mv-src-selftest 用于电池");
const ST_KEYS=Object.keys(SRC).map((k)=>parseInt(k,10));
/* ── 帧／指令计数（确定性；不用解释器计数当派发判据，见 P5b12）──────────────── */
let frame=0, ic=0;
const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
/* ── 写手反解（回看 1..4 字节；含间接形态）──────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const IND=new Set(["J","K"]);
function resolveAt(ph,addr,x,y){ const look=MV("--mv-scan1")?1:4; const scan=(ip)=>{ const d=SS.dec(ip);
    if(!d||d.len<=0||!d.mn||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff]; const ptr=(lo|(hi<<8))&0xffff;
      ea=d.md==="J"?((ptr+y)&0xffff):((ptr+x)&0xffff); }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const idx=(d.md==="X"||d.md==="Z"||d.md==="A")?"X":(d.md==="Y"||d.md==="B"?"Y":(IND.has(d.md)?"IND":""));
    /* ★数组归属：只认「基址＋变址寄存器」这一对；$42C,x 是本批正主，其余一律 alias */
    const fam=(idx==="X"&&base===YLO)?"y42cX":(idx===""&&base>=YLO&&base<=YHI)?"scalar":
      (idx==="X"&&base>YLO&&base<=YHI+6)?"otherIdxX":"other";
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,idx,fam,ind:!!IND.has(d.md)}; };
  for(let l=1;l<=look;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
/* ── 事件流＋计数 ─────────────────────────────────────────────────────────── */
const logs=[]; let seq=0;
const writes=[],reads=[],calls=[],ents=[]; const lastW={},firstW={},wCntBy={};
let unres=0,pokeN=0,predBad=[],predN=0,predNA=0; const roster={},famCnt={},unknown=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const hookSoft=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ return 0; } cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr<YLO||addr>YHI) return ow(addr,value);
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null; wCntBy[addr]=(wCntBy[addr]||0)+1;
  const chan=!r?"unres":(r.ind?"indirect":(r.fam==="y42cX"?"own":(r.fam==="scalar"?"scalar":"alias")));
  if(!r) unres++;
  const inRoster=(ip!==null&&ST_KEYS.indexOf(ip)>=0&&!(MV("--mv-dropstation")&&ip===0x186e9));
  const ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  let pred=null,model=null;
  if(inRoster){ const S=SRC[ip]; model=S.kind;
    const cell=(d)=>m[(d+(cpu.x&0xff))&0xff];
    if(S.kind==="imm"){ pred=S.val; }
    else if(S.kind==="immY"){ pred=S.val; }
    else if(S.kind==="romYmask"){ pred=romByte((S.tbl+(cell(S.src)&S.mask)+(MV("--mv-yoff")?1:0))&0xffff); }
    else if(S.kind==="swapC0"){ const e0=cell(S.src);
      pred=MV("--mv-swapoff")?(e0&0xc0):(((e0&0x40)?0x80:0)|((e0&0x80)?0x40:0))&0xff; }
    else if(S.kind==="andC0"){ pred=(cell(S.src)&0xc0); }
    else if(S.kind==="rmwDec"){ pred=(value===m[addr]||MV("--mv-rmwoff"))?m[addr]:((m[addr]+0xff)&0xff); }
    else if(S.kind==="fillA"){ pred=cpu.a; }
    else if(S.kind==="romX"){ pred=romByte((S.tbl+cpu.x)&0xffff); }
    else if(S.kind==="romY"){ pred=romByte((S.tbl+cpu.y)&0xffff); }
    else if(S.kind==="copyCell"){ pred=m[S.addr]; }
    else if(S.kind==="cellAdd"){ pred=(m[S.addr]+(S.delta||0))&0xff; }
    if(pred===null||pred===undefined) predNA++; else predN++;
    if(pred!==null&&pred!==undefined&&pred!==value) predBad.push({f:frame,ic,ip:hex5(ip),v:value,pred}); }
  if(!inRoster&&!MV("--mv-nounk")) unknown.push({f:frame,ic,pc:hex5(ph),ip:ip===null?null:hex5(ip),
    txt:r?r.txt:"(未反解)",fam:r?r.fam:null,ownR,addr,v:value});
  const e={s:seq++,t:"W",f:frame,ic,addr,pre:m[addr],v:value,chan,
    pc:hex5(ph),ip:ip===null?null:hex5(ip),txt:r?r.txt:"(未反解)",
    base:r?("0x"+r.base.toString(16)):"",idx:r?r.idx:"",fam:r?r.fam:null,ownR,model,
    pred:(pred===undefined?null:pred),predOk:(pred!==null&&pred!==undefined&&pred===value)?1:0,
    slot:(addr-YLO),e2:m[(0x00e2+(cpu.x&0xff))&0xff],e0:m[(0x00e0+(cpu.x&0xff))&0xff],
    a:cpu.a,x:cpu.x,y:cpu.y};
  e.wseq=wCntBy[addr];
  writes.push(e); logs.push(e); lastW[addr]=e; if(!firstW[addr]) firstW[addr]=e;
  bump(famCnt,chan); if(ip!==null) bump(roster,hex5(ip)+" "+e.txt+" @"+(ownR||"?")+" ["+chan+"]");
  return ow(addr,value); };
/* ── 链3 读时刻咬合：ph$181ba lda $81ec,Y（此刻 LDY $042C,X 已执行完）──────── */
const rdSelf=new Map();   /* 同槽读次数（供「读读之间值不变」证人）*/
const openR=new Map();    /* 槽号→在途的 [R]：D 落地腿据此判「本次落地属哪一次读」 */
hook(0x181ba,(c,orig)=>{
  const slot=c.x, cell=(YLO+slot)&0xffff, lw=lastW[cell];
  const gap=lw?(wCntBy[cell]-lw.wseq):null;
  const yv=c.y, romv=romByte((ANG_TBL+yv)&0xffff), cur=m[cell];
  const e={s:seq++,t:"R",f:frame,ic,slot,cell,site:hex5(0x181ba),y:yv,romv,cur,
    lwF:lw?lw.f:null,lwIp:lw?lw.ip:null,lwOwn:lw?lw.ownR:null,lwV:lw?lw.v:null,
    gap:(lw?(wCntBy[cell]-lw.wseq+(MV("--mv-readgap")?1:0)):null),
    yEqCell:(yv===cur)?1:0,yEqLw:(lw?yv===lw.v:false)?1:0,
    bank:hex5(cpu.physOf(0x81b7))};
  reads.push(e); logs.push(e);
  openR.set(slot,e);
  rdSelf.set(cell,(rdSelf.get(cell)||0)+1);
  orig(c); });
/* ── 链4 入口与调用站归属 ─────────────────────────────────────────────────── */
let hookMiss=[];
for(const ip of CALLERS){ const okh=hookSoft(ip,(c,orig)=>{
    const ph=cpu.physOf(0x81b7);
    const e={s:seq++,t:"C",f:frame,ic,site:hex5(ip),slot:c.x,
      tgtPhys:hex5(ph),tgtLog:hex4(0x81b7),bank:ph>>13,
      tgtRoutine:(SS.routineAt(ph)||{}).name||null};
    calls.push(e); logs.push(e); orig(c); });
  if(!okh) hookMiss.push(hex5(ip)); }
{ const okh=hookSoft(ENTRY,(c,orig)=>{ const ph=cpu.physOf(0x81b7);
    const e={s:seq++,t:"E",f:frame,ic,slot:c.x,tgtPhys:hex5(ph),bank:ph>>13};
    ents.push(e); logs.push(e); orig(c); });
  if(!okh) hookMiss.push(hex5(ENTRY)); }
/* ── 装载落地腿 [D]：STA $030F,x 之后读回该格（把「查表值确实进了角度单元」闭成一环）── */
const lands=[];
{ const okd=hookSoft(0x181c0,(c,orig)=>{ const slot=c.x, cell=(ANG_STO+slot)&0xffff;
    /* rseq＝全局最后一笔 [R]（判据 L4 用它钉「两套配对法指同一次读」）；
       oseq＝同槽在途那笔 [R]（本批带内两者恒等，一旦出现不等就是两槽交叠读，须另开口径）*/
    const lr=reads.length?reads[reads.length-1]:null;
    const e={s:seq++,t:"D",f:frame,ic,slot,cell,v:m[cell],
      romv:lr?lr.romv:null,y:lr?lr.y:null,
      rseq:lr?(lr.s+(MV("--mv-rseqoff")?1:0)):null,rframe:lr?lr.f:null,
      oseq:(openR.get(slot)||{s:null}).s};
    lands.push(e); logs.push(e); openR.delete(slot); orig(c); });
  if(!okd) hookMiss.push(hex5(0x181c0)); }
/* 第二张表腿（OBS）：$81FE,y != $FF 时 STA $63,x */
{ const okh=hookSoft(STA_SFX,(c,orig)=>{ const e={s:seq++,t:"S",f:frame,ic,slot:c.x,v:c.a};
    logs.push(e); orig(c); });
  if(!okh) hookMiss.push(hex5(STA_SFX)); }
/* ── 中断序列 [I]：只作 OBS。★它**不能**当跨帧配对的证人——帧边界是主循环的轮次边界，
      NMI 常在下一轮进入后才取（实测 R@ic…727 → D@ic…729 → I@ic…730）；
      带内 vector 恒 fffe，且 pendingNmi 在入口已清 ⇒ nmi 字段恒 0，不作证据。
      跨帧配对的证人改由下面的 [B] 帧边界切段事件承担。*/
const ints=[]; const bounds=[];
{ const proto=Object.getPrototypeOf(cpu), prev=proto.interruptSequence;
  proto.interruptSequence=function(vector){
    const e={s:seq++,t:"I",f:frame,ic,vector:vector.toString(16),pc:hex5(cpu.physOf(cpu.pc)),
      irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0};
    ints.push(e); logs.push(e); return prev.call(this,vector); }; }
/* ── 门读：两处 `LDY $042C,x` 之后的分支（$042C,x 是否非零决定要不要走装载例程）──── */
const gates=[]; const GATE=[[0x18169,"beq",0x18172],[0x18179,"bne",0x18180]];
for(const [ph,mn,tgt] of GATE){ const okg=hookSoft(ph,(c,orig)=>{
    const slot=c.x, cell=(YLO+slot)&0xffff, lw=lastW[cell], yv=c.y;
    const pcBefore=cpu.pc; orig(c);
    /* ★cpu.pc 在编译态分支后不更新（首版据此判 taken ⇒ 1947 次全 false 的假证人）；
        taken 交给路径钩子 [N] 让判据自己推，这里只留 --mv-gateflip 作为电池的假证人开关 */
    const e={s:seq++,t:"G",f:frame,ic,site:hex5(ph),mn,slot,cell,y:yv,
      taken:MV("--mv-gateflip")?1:0,lwIp:lw?lw.ip:null,lwV:lw?lw.v:null,lwF:lw?lw.f:null,
      gap:lw?(wCntBy[cell]-lw.wseq):null};
    gates.push(e); logs.push(e); });
  if(!okg) hookMiss.push(hex5(ph)); }
/* ── 门后路径 [N]：分支目标站与落穿站各一个到站钩；判据取「G 之后第一个到站」推 taken ── */
const paths=[]; const PATHS=[[0x1816b,"f169"],[0x18172,"t169"],[0x1817b,"f179"],[0x18180,"t179"]];
for(const [ph,tag] of PATHS){ const okp=hookSoft(ph,(c,orig)=>{
    const e={s:seq++,t:"N",f:frame,ic,tag,slot:c.x,gate:(tag.endsWith("69")?"18169":"18179"),
      flip:MV("--mv-pathflip")?1:0};
    paths.push(e); logs.push(e); orig(c); });
  if(!okp) hookMiss.push(hex5(ph)); }
/* ── 装载站 slot_script_index_86df 的发起方：栈顶返址＋当下 $43,x（跳表索引）────── */
const loads=[]; const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
{ const okl=hookSoft(0x186df,(c,orig)=>{ const slot=c.x;
    const ret=(MV("--mv-calleroff")?retAt(1):retAt(0))+1, jsrSitePhys=cpu.physOf(((ret-3)&0xffff));
    const e={s:seq++,t:"K",f:frame,ic,slot,retLog:hex4(ret).slice(1),
      jsrSite:hex5(jsrSitePhys),jsrRoutine:(SS.routineAt(jsrSitePhys)||{}).name||null,
      handler:(m[(0x43+(slot&0xff))&0xff]),e2:(m[(0xe2+(slot&0xff))&0xff])};
    loads.push(e); logs.push(e); orig(c); });
  if(!okl) hookMiss.push(hex5(0x186df)); }
/* ── 主循环 ──────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk){ for(const [a,v] of pk){ if(a>=YLO&&a<=YHI){ pokeN++;
        const pe={s:seq++,t:"W",f,ic,addr:a,pre:m[a],v,chan:"poke",pc:"poke",ip:null,txt:"(磁带 poke)",
          base:"",idx:"",fam:null,ownR:null,model:null,pred:null,predOk:0,slot:a-YLO};
        wCntBy[a]=(wCntBy[a]||0)+1; pe.wseq=wCntBy[a];
        writes.push(pe); logs.push(pe); lastW[a]=pe; if(!firstW[a]) firstW[a]=pe; }
      m[a]=v; } }
  ours.frame();
  /* ★帧边界证人：ours.frame() 返回时仍有在途 [R] ⇒ 例程被帧边界切两段。
     NMI 常在下一轮进入后才取（本批 f=5452→5453 那例：R@ic=…727 / D@ic=…729 / I@ic=…730），
     所以「跨帧配对」的证人只能是这个边界本身，不能要求中断事件夹在 R 与 D 之间。*/
  if(openR.size&&!MV("--mv-dropb")){
    const e={s:seq++,t:"B",f:frame,nf:frame+1,ic,pc:hex5(cpu.physOf(cpu.pc)),
      open:[...openR.entries()].map(([sl,re])=>({slot:sl,rseq:re.s,rframe:re.f})).sort((a,b)=>a.slot-b.slot)};
    bounds.push(e); logs.push(e); } }
/* ── 报告（stdout 必须确定性）─────────────────────────────────────────────── */
const cnt=(arr,k)=>{ const o={}; for(const e of arr) bump(o,e[k]); return o; };
const fmt=(o)=>Object.keys(o).sort().map((k)=>k+":"+o[k]).join(" ");
console.log("== P5b84 装载腿 `$042C,x` 采集  tape="+TAPE+" frames="+N+" 窗口 "+hex4(YLO)+".."+hex4(YHI)+" ==");
console.log("[自检] 装载例程 7 条指令＋三处 JSR $81b7 字节全部通过；已登记写手站="+ST_KEYS.length);
console.log("[链1] 窗口写 "+writes.length+" 笔 "+fmt(famCnt)+" unres="+unres+" 未登记站写="+(MV("--mv-nounk")?0:unknown.length));
console.log("[链1] 每格笔数 "+fmt(cnt(writes.filter((e)=>e.chan!=="poke"),"addr")));
console.log("[链1] 名册（站×形态）：");
for(const k of Object.keys(roster).sort()) console.log("   "+k+" = "+roster[k]);
console.log("[链2] 值侧模型：可预测 "+predN+" 笔／不可预测 "+predNA+" 笔／预测不符 "+predBad.length);
console.log("[链3] 读事件 "+reads.length+" 次；y==现场 "+reads.filter((e)=>e.yEqCell).length
  +"／y==最近写入值 "+reads.filter((e)=>e.yEqLw).length
  +"／gap==0 "+reads.filter((e)=>e.gap===0).length
  +"／无写手可读 "+reads.filter((e)=>e.lwIp===null).length);
console.log("[链3] 读到的 $81EC,y 值分布 "+fmt(cnt(reads,"romv")));
console.log("[链4] 调用事件 "+calls.length+" 次；按站 "+fmt(cnt(calls,"site"))
  +"；按物理入口 "+fmt(cnt(calls,"tgtPhys"))+"（bank 分布 "+fmt(cnt(calls,"bank"))+"）");
console.log("[链4] 入口事件 "+ents.length+" 次；按物理入口 "+fmt(cnt(ents,"tgtPhys")));
console.log("[门读] "+gates.length+" 次；按站 "+fmt(cnt(gates,"site"))
  +"；taken "+fmt(cnt(gates,"taken"))+"／其中 y==最近写入 "+gates.filter((e)=>e.lwV===e.y).length
  +"／gap==0 "+gates.filter((e)=>e.gap===0).length);
{ const takenOf=(e)=>{ const want=(e.site==="ph$18169")?["t169","f169"]:["t179","f179"];
    const cand=paths.filter((x)=>x.gate===e.site.slice(3)&&x.slot===e.slot&&x.f===e.f&&x.s>e.s)
      .sort((a,b)=>a.s-b.s);
    if(!cand.length) return "none"; const first=cand[0];
    if(first.tag!==want[0]&&first.tag!==want[1]) return "other";
    return (first.tag===want[0])?"taken":"fall"; };
  const tk={}; for(const g of gates) bump(tk,takenOf(g));
  console.log("[门后路径] "+paths.length+" 条；判据推得 "+fmt(tk)
    +"／语义应为 y==0→"+ "t169 与 f179、y!=0→t179 与 f169"
    +"；违例 "+gates.filter((g)=>{const t=takenOf(g); const w=(g.site==="ph$18169")?(g.y===0?"taken":"fall"):(g.y!==0?"taken":"fall"); return t!==w;}).length); }
console.log("[门读] y 值分布 "+fmt(cnt(gates,"y")));
console.log("[装载站] 入口 "+loads.length+" 次；发起方 "+fmt(cnt(loads,"jsrSite"))
  +"；发起例程 "+fmt(cnt(loads,"jsrRoutine"))+"；当时 $43,x 分布 "+fmt(cnt(loads,"handler")));
console.log("[装载落地] "+lands.length+" 次；跨帧配对 "+lands.filter((e)=>e.rframe!==e.f).length
  +"／落格值==查表值 "+lands.filter((e)=>e.v===e.romv).length
  +"／中断事件 "+ints.length+" 条（NMI "+ints.filter((e)=>e.nmi).length+"）");
console.log("[表] $8705(16)="+[...Array(16).keys()].map((i)=>P[0x18705+i].toString(16).padStart(2,"0")).join(" ")
  +"  $81EC(16)="+[...Array(16).keys()].map((i)=>P[0x181ec+i].toString(16).padStart(2,"0")).join(" "));
console.log("[OBS] STA $63,x（第二张表非哨兵腿）"+logs.filter((e)=>e.t==="S").length+" 次");
console.log("[B] 帧边界切段证人 "+bounds.length+" 条；中断事件 "+ints.length+" 条");
console.log("[OBS] 每格读次数 "+fmt([...rdSelf.entries()].map(([a])=>a).reduce((o,a)=>{o["0x"+a.toString(16)]=rdSelf.get(a);return o;},{})));
if(hookMiss.length) console.log("[NEG] 无编译壳的挂点（不计为证据）："+hookMiss.join(" "));
const tblAt=(a,n)=>[...Array(n).keys()].map((i)=>P[a+i]);
const meta={t:"meta",schema:"dd2-ylet-writes/v3",tape:TAPE,frames:N,win:[YLO,YHI],
  tbl8705:tblAt(0x18705,16),tbl81ec:tblAt(0x181ec,16),tbl81fe:tblAt(0x181fe,16),
  entry:hex5(ENTRY),callers:CALLERS.map((c)=>hex5(c)),
  counts:{W:writes.length,R:reads.length,C:calls.length,E:ents.length,
    poke:pokeN,unres:unres,unknown:(MV("--mv-nounk")?0:unknown.length),stations:Object.keys(roster).length,
    B:bounds.length,I:ints.length},
  shaSrc:{}};
logs.unshift(meta);
fs.writeFileSync(arg("--json","/tmp/p84_events.jsonl"),logs.map((e)=>JSON.stringify(e)).join("\n")+"\n");
console.log("[写出] 事件流 "+logs.length+" 行 → "+arg("--json","/tmp/p84_events.jsonl"));
