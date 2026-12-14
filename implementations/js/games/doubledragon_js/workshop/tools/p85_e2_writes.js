"use strict";
/* P5b85 状态字节 `$E2,x` 的写手账（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3，
 * 不接 Game::tick()，implementations/rust/** 零改动，golden／idiom／契约／已发表判据工具一字未动，
 * sabotage 区零改动零 stage）。
 *
 * 背景：P5b84 把 θ 的来路接到 `$E2,x&$0F→表$8705→$042C,x`，并明确把「`$E2,x` 自身的来源与
 *   状态机」留给本批（p5b84_load_leg.md §9 第 4 条）。HANDOFF 全文没有任何一批做过它的写手归属。
 * 静态层（tools/p85_e2_static.js）先给了两个必须先由动态裁决的事实：
 *   S1 读侧很密：bank12 的 handler 门成批 `lda $e2,X`（state4_bit5_gate_8187 等）；
 *   S2 写侧在**已证段内一条都不落在 `$E2,x` 的正主形态上**——可信表里基址 $e2 的写手只有
 *      五条标量 `inc $e2`（记录流／摄像机码，那是 $E2 的另一用途）与 bank15 OAM／手柄快照的
 *      `sty $e2,X`／`sta $e2`；另有 `sta $e0,X` 这类**基址 $e0 的变址写**，X≥2 时会落进 $E2..$E8。
 *   ⇒ 于是本批三问（三口径，各自可证伪，不许互相背书）：
 *   链1 到达名册：窗口 $00E2..$00E8 每一笔总线写反解出**指令起始址**＋寻址形态＋例程归属；
 *       ★数组归属只认写指令自己的形态（基址＋变址寄存器），不认地址区间（P5b84 §7 ⑩、P5b13 教训）。
 *       别名写（基址不是 $e2 却落进窗口）单列 chan=alias_*，不许并进正主计数。
 *   链2 值侧来源：每个登记站配静态来源模型逐笔预测写入值（SRC 首轮为空＝先出名册，次轮补模型）。
 *   链3 读时刻咬合：静态表 A 里那批 `lda $e2,X` 门在读取那一刻，读到的必须等于该槽最近一次
 *       写入值且中间零改写（gap==0）。读站由静态层给出，没有编译壳的按 miss 计数打印，不静默。
 * pokes 走 m[a]=v 不经 bus.write ⇒ 单列 chan="poke"。
 * 用法: node tools/p85_e2_writes.js --tape tape_advL4 --frames 11200 --json /tmp/p85/w.jsonl [--reads] */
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
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
/* ── 本批窗口＝一格一槽的状态字节（$E2,x，x=0..6）─────────────────────────── */
const E2=0x00e2, WLO=0x00e2, WHI=0x00e8, NSLOT=7;
/* ── 读站来自静态层（表 A 里基址 $e2 的读手）；逐字节自检，防止逻辑址串台 ──── */
const RSITES=(()=>{ const j=arg("--static","evidence/p85_e2_static.json");
  if(!fs.existsSync(j)) return [];
  const d=JSON.parse(fs.readFileSync(j,"utf8"));
  return d.reads.filter((r)=>r.base==="$e2"&&r.w!=="W3"&&(r.md==="X")).map((r)=>r.ph); })();
/* ── 链2 值来源模型：逐站来自反汇编，启动时逐字节自检（不符即抛，不许静默降级）──
 * 分两层，各说各的话，不许互相冒充：
 *   L2a 寄存器口径  STA/STX/STY 的值＝写指令执行那一刻的 A/X/Y 现场（imm 站还钉住立即数本身）；
 *   L2b 装填链     再往前一跳：该寄存器是由哪条 LDA/AND/OR/AND-imm 从哪块内存算出来的。
 * kind：
 *   imm V        前驱 LDA #V ⇒ 值恒等于 V（同时静态钉住立即数字节）
 *   fillA/fillX  值＝现场 A/X（写指令自己不动该寄存器）
 *   rmwAnd/OR/Eor M   单前驱 LDA abs + AND|OR|EOR #M + STA abs ⇒ 预测 m[addr] op M
 *   aluPath [{ip,op,val}]  同一 STA 有多条前驱装填路径（含 jmp 落进 STA 的情形），
 *                取「最近执行过」的那条；每条路径都靠站点钩记录执行序，不靠猜。
 *   yFromE0      两跳链：Y 来自更早一条 `lda $e0,X`（同一循环体内），在装填站记下当时的
 *                m[$e0+x]；写站要求「本循环体刚装填过」（pending 标记），否则计 capStale。
 *   padAlias     消抖别名写 `sta $e0,X`（X>=2 落进窗口）：值＝e0&(e0^dc)，取写前一刻内存。   */
const SRC={
  /* 正主形态：`sty $e2,X`（现场 X=1..0 ⇒ 只覆盖 $E2/$E3 两格），Y 来自 ph$1fd93 `lda $e0,X` */
  0x1fd9c:{kind:"yFromE0",cap:0x1fd93},
  /* 标量腿：$E4..$E8 是另一套语义（PPU 遮罩镜像／复位序列），不是一格一槽 */
  0x1effc:{kind:"aluPath"},
  0x1fce7:{kind:"aluPath"},
  0x1f02b:{kind:"aluPath"},
  0x1cdbe:{kind:"rmwOra",val:0x18},
  0x1d86f:{kind:"aluPath"},
  0x1ff95:{kind:"imm",val:0x06},
  0x1ffa4:{kind:"fillX"},0x1ffa6:{kind:"fillX"},0x1ffa8:{kind:"fillX"},
  0x1ffaf:{kind:"imm",val:0xff},
  /* 标量腿补齐（第二轮）：首版这三站没进名册，全落 unknown（advL4 带 11385 笔）。
     按反汇编逐字节补模型，补完全带 unknown 必须归零——unknown 仍然是"意料之外"的口径，
     不许拿"另一套语义"当免检理由（P5b84 §7 ⑩：合并名册会遮单带缺口）。*/
  0x1dedd:{kind:"copyAbs",src:0x00d0,load:0x1deda},  /* lda $00d0 → sta $e7；唯一"入边" ph$1dedb 是 lda 尾字节的数据假码，共用同一条 lda */
  0x1df25:{kind:"sbcZp",imm:0xef,zp:0x2a,load:0x1df23}, /* lda #$ef; sec; sbc $2a → sta $e6；全段扫描无其它入边 */
  0x1c118:{kind:"rmwOra",val:0x18},        /* lda #$18; ora $e8 → sta $e8 */
  /* 别名腿 */
  0x1f679:{kind:"imm",val:0x00},
  0x1fde8:{kind:"padAlias"} };
/* 逐字节自检：名册每条必须与镜像里的实际指令吻合。
 * 反向对齐可能有多个解（数据/代码交界处），故收集 1..6 字节的全部对齐候选，
 * 要求「存在一条候选恰好就是期望指令」；一条都没有即抛。 */
const prevCands=(ip)=>{ const out=[];
  for(let k=1;k<=6;k++){ const d=SS.dec(ip-k); if(d&&d.len===k) out.push(d); } return out; };
/* ── 共享尾巴的入口推导（P5b85 §7 ④）：有些 STA 是好几个 helper 的公共尾，
 * 靠 `jmp $tail` / `bXX $tail` 落进来，A 是在各自的 helper 里算好的。
 * 这里不手写路径表：直接从镜像里把「以该 STA 为落点的 jmp/相对分支」全数扫出，
 * 每条入边取它前一条指令作为 A 的装填站；再加一条顺序落空（fallthrough）边。
 * 装填站若不是 and/ora/eor #imm 或 lda，就抛——宁可停下也不猜。            */
const BRMN={0x10:"bpl",0x30:"bmi",0x50:"bvc",0x70:"bvs",0x90:"bcc",0xb0:"bcs",0xd0:"bne",0xf0:"beq"};
const ADEF=new Set(["lda","and","ora","eor","adc","sbc","asl","lsr","rol","ror","pla"]);
function deriveTailPaths(staPh){
  /* 入边两类：① 顺序落空（前一条指令直接落进本 STA）；② 以本 STA 为落点的 jmp/相对分支。
     每条入边记「控制流到达 STA 之前最后执行的那条指令」的地址 edgeSite：
     fall ⇒ edgeSite＝STA 自己（装填站就是 STA 的前一条）；jmp/bXX ⇒ edgeSite＝跳转站。
     ★地址一律在 phys 空间判定，不用 p2log：selector_static 的 p2log 是 boot 期映射，
       运行期同一物理段可能映到 $8000/$A000/$C000/$E000 任一窗口（ph$1fd96 那段的 p2log
       给 $BD96，运行时却在 $E000 窗口被执行）——按逻辑址比会整批漏边。
       相对分支：dec 已把 target 解成 phys，直接比 phys。
       绝对 jmp/jsr：操作数是逻辑址，四个窗口挨个试映射，能映回本 STA 才算边；
       这同时就是"该 bank 映在哪个窗口时才可达"的条件，天然排除了别的 bank 的同名逻辑址。
     逐字节扫必有数据假命中：要求 dec 出来就是同一条 jmp/分支、目标吻合、
     且源站落在已证例程名册内；不满足者计 dataHit（打印可核对，不静默丢弃）。*/
  const edges=[]; let dataHit=0;
  edges.push({site:staPh,via:"fall"});
  const segLo=(staPh>>13)<<13, segHi=segLo+(1<<13), WB=[0x8000,0xa000,0xc000,0xe000];
  const absHitsSeg=(abs)=>WB.some((w)=>segLo+(((abs-w)&0x1fff)>>>0)===staPh);
  for(let a=segLo;a<segHi-3;a++){
    const raw4c=(SS.P[a]===0x4c)&&absHitsSeg((SS.P[a+1]|(SS.P[a+2]<<8))&0xffff);
    const rawBr=BRMN[SS.P[a]]!==undefined;
    if(!raw4c&&!rawBr) continue;                 /* 字节形状压根不像跳转 */
    let mn=null;
    const d0=SS.dec(a);
    if(raw4c&&d0&&d0.mn==="jmp"&&d0.md==="a") mn="jmp";
    else if(rawBr&&d0&&BRMN[d0.op]&&d0.target===staPh) mn=d0.mn;
    if(!mn||!SS.routineAt(a)){ dataHit++; continue; }   /* 假命中／名册外：记账不用，打印可核对 */
    edges.push({site:a,via:mn}); }
  const out=[];
  for(const e of edges){ const cands=prevCands(e.site).filter((d)=>ADEF.has(d.mn));
    const d=cands[0];
    if(!d) throw new Error("入口推导失败 边 "+hex5(e.site)+" (→"+hex5(staPh)+
      " 经 "+e.via+") 之前找不到装填 A 的指令；反向候选 "+
      (prevCands(e.site).map((x)=>x.text).join(" / ")||"无"));
    if(out.some((q)=>q.ip===d.ph&&q.viaSite===e.site)) continue;
    out.push({ip:d.ph,op:d.mn,val:d.imm,md:d.md,zp:d.zp,abs:d.abs,
      via:e.via,viaSite:e.site}); }
  if(!out.length) throw new Error("入口推导失败：站 "+hex5(staPh)+" 一条入边都没扫到");
  out.dataHit=dataHit; return out; }
const TAILS=[0x1fce7,0x1f02b,0x1d86f,0x1effc];
for(const ph of TAILS){ if(!SRC[ph]) throw new Error("共享尾名册缺站 "+hex5(ph));
  SRC[ph].path=deriveTailPaths(ph); }
const BYTECHK={ /* ip → 期望的前驱指令（助记符＋寻址＋基址／立即数）*/
  0x1fd9c:[{mn:"sta",md:"X",zp:0xe0}],
  0x1effc:[{mn:"eor",md:"i",imm:0x08}],
  0x1fce7:[{mn:"and",md:"i",imm:0xe7}],
  0x1f02b:[{mn:"and",md:"i",imm:0xe7}],
  0x1cdbe:[{mn:"ora",md:"i",imm:0x18}],
  0x1d86f:[{mn:"and",md:"i",imm:0xf9}],
  0x1ff95:[{mn:"lda",md:"i",imm:0x06}],
  0x1ffa4:[{mn:"bne"}],0x1ffa6:[{mn:"stx",md:"z",zp:0xe7}],0x1ffa8:[{mn:"stx",md:"z",zp:0xe6}],
  0x1ffaf:[{mn:"lda",md:"i",imm:0xff}],
  0x1f679:[{mn:"lda",md:"i",imm:0x00}],
  0x1fde8:[{mn:"and",md:"X",zp:0xe0}],
  /* 第二轮补的三条标量腿：连中间站一起钉（sec 与 #imm 决定 sbc 的进位，不钉住就不能预言）*/
  0x1dedd:[{mn:"lda",md:"a",abs:0x00d0}],
  0x1df25:[{mn:"sbc",md:"z",zp:0x2a}],
  0x1df23:[{mn:"sec"}],
  0x1df22:[{mn:"lda",md:"i",imm:0xef}],
  0x1c118:[{mn:"ora",md:"z",zp:0xe8}],
  0x1c116:[{mn:"lda",md:"i",imm:0x18}] };
for(const k of Object.keys(BYTECHK)){ const ip=Number(k), qs=BYTECHK[k];
  const cands=prevCands(ip);
  for(const q of qs){ const hit=cands.find((d)=>d.mn===q.mn&&(q.md===undefined||d.md===q.md)
      &&(q.zp===undefined||d.zp===q.zp)&&(q.imm===undefined||d.imm===q.imm)
      &&(q.abs===undefined||d.abs===q.abs));
    if(!hit) throw new Error("名册自检失败 "+hex5(ip)+" 期望 "+JSON.stringify(q)+
      "；反向候选 "+(cands.map((d)=>d.text).join(" / ")||"无")); } }
/* 装填路径站自身的字节自检：路径每条必须是「期望的那条 #imm 指令」，
   且它的前驱必须是 `lda $e8`（值链的第一跳就在这条 lda 上）*/
/* 推导出的每条路径都必须成立「lda abs → ALU #imm → 落到该尾」这一值链；
   逐条按真字节校验，任一不符即抛（这张表是推导的产物，不是手抄的）。        */
for(const ph of TAILS){ for(const q of SRC[ph].path){ const self=SS.dec(q.ip);
  if(!self||self.mn!==q.op) throw new Error("路径站自检失败 "+hex5(q.ip));
  if(q.op!=="lda"&&self.md!=="i") throw new Error("路径站自检失败 "+hex5(q.ip)+" 不是 #imm 形态");
  const p1=prevCands(q.ip).find((d)=>d.mn==="lda"&&d.md!=="i");
  if(!p1) throw new Error("路径站自检失败 "+hex5(q.ip)+" 找不到装载 A 的前驱（lda abs）"); } }
/* 装填路径的每条 ip 必须是合法指令（站点钩在下方逐个硬挂，缺壳即抛）*/
for(const k of Object.keys(SRC)){ const S=SRC[k];
  if(S.kind==="aluPath") for(const q of S.path){ const d=SS.dec(q.ip);
    if(!d||!d.mn) throw new Error("装填路径非法码 "+hex5(q.ip)); } }
const ST_KEYS=Object.keys(SRC).map((k)=>parseInt(k,10));
let frame=0, ic=0;
const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
/* ── 写手反解（回看 1..4 字节；含间接形态）────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const IND=new Set(["J","K"]);
function resolveAt(ph,addr,x,y){ const look=MV("--mv-scan1")?1:4;
  const scan=(ip)=>{ const d=SS.dec(ip);
    if(!d||d.len<=0||!d.mn||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff]; const ptr=(lo|(hi<<8))&0xffff;
      ea=d.md==="J"?((ptr+y)&0xffff):((ptr+x)&0xffff); }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const idx=(d.md==="X"||d.md==="Z"||d.md==="A")?"X":(d.md==="Y"||d.md==="B")?"Y":(IND.has(d.md)?"IND":"");
    /* ★数组归属只认「基址＋变址寄存器」这一对 */
    const fam=(idx==="X"&&base===E2)?"e2idxX":(idx===""&&base>=WLO&&base<=WHI)?"scalar":
      (idx==="X"&&base>=0x00e0&&base<0x00f0)?"aliasIdxX":"other";
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,idx,fam,ind:!!IND.has(d.md)}; };
  for(let l=1;l<=look;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
/* ── 装填时刻证人 [L]：内存源腿的值是在「装填站」那一刻从内存取的。
 *    写时刻快照 sd0/s2a/se0x 可能因中途改写而失真（advL4 带实测 3/2676 笔 own 写
 *    的写时刻 $e0 已变：消抖回写 `sta $e0,X` 在 X=0/1 时落在窗外，本流看不见它，
 *    于是装填值与写时刻快照分叉）⇒ 判据必须拿装填时刻的独立事件复算。*/
const emitL=(ip,kx,val)=>{ if(MV("--mv-nocap")) return;
  logs.push({s:seq++,t:"L",f:frame,ic,ip:hex5(ip),kx,val}); };
const logs=[]; let seq=0;
const wCntBy2={};
const capY={}, capPend={}, aluSeen={}, lastTailTick={};
let aluTick=0, capN=0, capStale=0, noFreshPath=0;
const writes=[],reads=[]; const lastW={},wCntBy={},roster={},famCnt={},unknown=[],aliasSite={};
let unres=0,predBad=0,predN=0;
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph)); cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const hookSoft=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ return 0; } cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr<WLO||addr>WHI) return ow(addr,value);
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null; wCntBy[addr]=(wCntBy[addr]||0)+1;
  const chan=!r?"unres":(r.ind?"indirect":(r.fam==="e2idxX"?"own":(r.fam==="scalar"?"scalar":"alias")));
  if(!r) unres++;
  const inRoster=(ip!==null&&ST_KEYS.indexOf(ip)>=0);
  const ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  let pred=null,model=null;
  if(inRoster){ const S=SRC[ip]; model=S.kind;
    if(S.kind==="imm") pred=S.val;
    else if(S.kind==="fillA") pred=cpu.a;
    else if(S.kind==="fillX") pred=cpu.x;
    else if(S.kind==="rmwAnd") pred=m[addr]&S.val;
    else if(S.kind==="rmwOra") pred=m[addr]|S.val;
    else if(S.kind==="rmwEor") pred=m[addr]^S.val;
    else if(S.kind==="aluPath"){ const pick=S.path.slice()
        .sort((a,b)=>((aluSeen[b.ip]||0)-(aluSeen[a.ip]||0)))[0];
      if(!aluSeen[pick.ip]) noFreshPath++;
      else{ if(aluSeen[pick.ip]<=lastTailTick[addr]) noFreshPath++; }
      lastTailTick[addr]=aluSeen[pick.ip];
      const base=m[addr];
      pred=pick.op==="ora"?(base|pick.val):pick.op==="and"?(base&pick.val):
           pick.op==="eor"?(base^pick.val):
           pick.op==="lda"?(pick.md==="i"?pick.val:m[(pick.md==="a"?pick.abs:pick.zp)&0xffff]):null; }
    else if(S.kind==="yFromE0"){ const sl=(addr-WLO)&0xff;
      pred=capY[sl]; if(!capPend[sl]) capStale++; }
    else if(S.kind==="padAlias"){ const e0=m[(0xe0+cpu.x)&0xff], dc=m[(0xdc+cpu.x)&0xff];
      pred=e0&(e0^dc); }
    else if(S.kind==="copyAbs") pred=m[S.src&0xffff];
    else if(S.kind==="sbcZp") pred=(S.imm-m[S.zp&0xff])&0xff;
    else if(S.kind==="none") pred=null;
    if(pred!==null&&pred!==undefined){ predN++; if(pred!==value) predBad++; }
    if(S.kind==="yFromE0") capPend[cpu.x&0xff]=false; }
  if(!inRoster&&!MV("--mv-nounk")) unknown.push({f:frame,ic,pc:hex5(ph),ip:ip===null?null:hex5(ip),
    txt:r?r.txt:"(未反解)",fam:r?r.fam:null,ownR,addr,v:value});
  const sl=addr-WLO;
  const e={s:seq++,t:"W",f:frame,ic,addr,pre:m[addr],v:value,chan,
    pc:hex5(ph),ip:ip===null?null:hex5(ip),txt:r?r.txt:"(未反解)",
    base:r?("0x"+r.base.toString(16)):"",idx:r?r.idx:"",fam:r?r.fam:null,ownR,model,
    pred:(pred===undefined?null:pred),predOk:(pred!==null&&pred!==undefined&&pred===value)?1:0,
    slot:sl, x:cpu.x, y:cpu.y, a:cpu.a,
    /* 写时刻源字节现场快照（独立证人：判据据此复算，不采信上面的 pred 字段）。
       sd0/s2a＝两条标量腿的内存源；se0x/sdcx＝消抖循环的 $e0/$dc 对（写时刻口径，
       与装填时刻是否一致由判据单独裁决，不在这里默认相等）。*/
    sd0:m[0x00d0], s2a:m[0x002a], se0x:m[(0xe0+cpu.x)&0xff], sdcx:m[(0xdc+cpu.x)&0xff],
    slotX:(r&&r.idx==="X")?(((r.base+cpu.x)&0xff)-WLO):-1, kx:(r&&r.idx==="X")?(cpu.x&0xff):-1,
    /* 发起方候选：栈顶两项＝最近一次 JSR 的返回址-1（当场读，不复算）*/
    ret:hex5(cpu.physOf(((m[(cpu.sp+1)&0xff]|(m[(cpu.sp+2)&0xff]<<8))-1)&0xffff)),
    bitsSet:(m[addr]&~value)&0xff, bitsClr:(~m[addr]&value)&0xff};
  e.wseq=wCntBy[addr]; e.capStale=capStale;
  if(chan==="alias") bump(aliasSite,(e.ip||"(未反解)")+" "+e.txt+" @"+(ownR||"?"));
  writes.push(e); logs.push(e); lastW[addr]=e;
  bump(famCnt,chan); if(ip!==null) bump(roster,hex5(ip)+" "+e.txt+" @"+(ownR||"?")+" ["+chan+"]");
  return ow(addr,value); };
/* ── 链2 配套钩：装填站记 Y 的来路；分支型 ALU 站记「最近执行」序 ───────────── */
for(const k of Object.keys(SRC)){ const S=SRC[k];
  if(S.kind==="yFromE0"){ const cap=(c)=>{ const kx=c.x&0xff;     /* 配对键＝X，不是格口号 */
      capY[kx]=m[(0xe0+kx)&0xff]; capPend[kx]=true; capN++; };
    if(!hookSoft(S.cap,(c,orig)=>{ cap(c); emitL(S.cap,c.x&0xff,capY[c.x&0xff]); orig(c); }))
      throw new Error("装填站没有编译壳 "+hex5(S.cap)); }
  if(S.load){ const ip=S.load;                              /* 内存源腿的装填时刻证人 */
    const rd=(S.kind==="copyAbs")?(()=>m[S.src&0xffff]):(()=>m[S.zp&0xff]);
    if(!hookSoft(ip,(c,orig)=>{ emitL(ip,-1,rd()); orig(c); }))
      throw new Error("装填站没有编译壳(load) "+hex5(ip)); }
  if(S.kind==="aluPath") for(const q of S.path){ const ip=q.ip;
    if(!hookSoft(ip,(c,orig)=>{ aluSeen[ip]=++aluTick;
      wCntBy2[hex5(ip)]=(wCntBy2[hex5(ip)]||0)+1; orig(c); }))
      throw new Error("ALU 前驱站没有编译壳 "+hex5(ip)); } }
/* ── 链3 读时刻咬合：静态表 A 的 `lda $e2,X` 门 ───────────────────────────── */
let rdHooked=0, rdMiss=0, rdN=0, rdStale=0, rdMismatch=0, rdNowrite=0; const rdRoster={}; const rdSlot={};
if(!MV("--no-reads")) for(const ph of RSITES){
  if(!hookSoft(ph,(c,orig)=>{ const sl=(c.x&0xff); const cell=(E2+sl)&0xffff, lw=lastW[cell];
    const gap=lw?(wCntBy[cell]-lw.wseq):null; const cur=m[cell];
    const e={s:seq++,t:"R",f:frame,ic,slot:sl,cell,site:hex5(ph),cur,
      own:(SS.routineAt(ph)||{}).name||null,
      lastW:lw?lw.ip:null,lastV:lw?lw.v:null,lastF:lw?lw.f:null,gap,
      txt:(SS.dec(ph)||{}).text||"?"};
    rdN++; bump(rdSlot,e.slot);
    if(!lw) rdNowrite++;                            /* 该格自开机起没有任何写手（读的是复位/异义值）*/
    else{ if(gap!==0) rdStale++; }                  /* 有写手但读之前又变过 ⇒ 读到的不是最近一笔 */
    if(lw&&lw.v!==cur) rdMismatch++;
    bump(rdRoster,hex5(ph)+" @"+(e.own||"?"));
    if(!MV("--mv-dropread")) logs.push(e);
    orig(c); })){ rdMiss++; } else rdHooked++; }
/* ── 主循环（帧切片口径与 P5b84 一致）────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  /* ★喂口径（P5b85 §7 ①）：与 add16..add22／P5b84 一致＝doc.frames→端口 1＋doc.pokes，不带 doc.resets。
     首版漏喂手柄＋pokes 形态取错（doc.pokes[].writes 是 [[addr,val],…] 数组，不是 {addr,value}），
     结果整带停在吸引画面、bank12 handler 区一次都没执行——那是量具假阴性，不是游戏事实。*/
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){
    if(a>=WLO&&a<=WHI&&!(MV("--mv-nopoke"))){
      const e={s:seq++,t:"W",f,ic,addr:a,pre:m[a],v,chan:"poke",
        pc:"poke",ip:"poke",txt:"poke",fam:"poke",slot:a-WLO,wseq:(wCntBy[a]=(wCntBy[a]||0)+1)-1};
      logs.push(e); writes.push(e); lastW[a]=e; bump(famCnt,"poke"); }
    m[a]=v; }
  ours.frame();
}
const meta={t:"meta",schema:"dd2-e2-writes/v2",tape:TAPE,frames:N,win:[WLO,WHI],
  nslot:NSLOT,readSites:RSITES.slice().sort((a,b)=>a-b).map(hex5),
  tailSites:TAILS.slice().sort((a,b)=>a-b).map(hex5)};
fs.writeFileSync(arg("--json","/tmp/p85_e2.jsonl"),
  [JSON.stringify(meta)].concat(logs.map((e)=>JSON.stringify(e))).join("\n")+"\n");
/* ── 名册落盘（runs.sh 用「现产 vs 入库」逐字节对拍）：只含站点级事实，
 *    逐站计数随带子走 ⇒ 一名册一档；不含帧号，重复运行必须逐字节同。      */
const ROSTER=arg("--roster",null);
if(ROSTER){ const srcTable={};
  for(const k of Object.keys(SRC).map(Number).sort((a,b)=>a-b)){ const S=SRC[k];
    srcTable[hex5(k)]={kind:S.kind,val:S.val===undefined?null:S.val,
      cap:S.cap===undefined?null:hex5(S.cap),src:S.src===undefined?null:hex5(S.src),
      zp:S.zp===undefined?null:S.zp,imm:S.imm===undefined?null:S.imm,
      path:S.path?S.path.map((q)=>({op:q.op,md:q.md,val:q.val===undefined?null:q.val,
        ip:hex5(q.ip),via:q.via,viaSite:hex5(q.viaSite)})):null,
      dataHit:S.path?(S.path.dataHit||0):null}; }
  const rd={}; for(const [k,v] of Object.entries(rdRoster).sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))) rd[k]=v;
  const rs={}; for(const [k,v] of Object.entries(roster).sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))) rs[k]=v;
  const al={}; for(const [k,v] of Object.entries(aliasSite).sort()) al[k]=v;
  fs.writeFileSync(ROSTER,JSON.stringify({
    schema:"dd2-e2-roster/v1",tape:TAPE,frames:N,window:[WLO,WHI],
    staticFile:path.basename(arg("--static","evidence/p85_e2_static.json")),
    readSites:RSITES.slice().sort(),writeRoster:rs,famCnt,aliasSites:al,
    readRoster:rd,readSlot:rdSlot,srcTable,
    loadSites:(()=>Object.keys(SRC).map(Number).filter((k)=>SRC[k].load).sort((a,b)=>a-b).map(hex5))(),
    aluLoadHits:(()=>{ const o={}; for(const k of Object.keys(aluSeen2()).sort()) o[k]=aluSeen2()[k]; return o; })(),
    unknown:unknown.map((u)=>({pc:u.pc,ip:u.ip,txt:u.txt,addr:u.addr,ownR:u.ownR}))},null,1)+"\n"); }
function aluSeen2(){ return wCntBy2; }
const sum={schema:"dd2-e2-writes/v2",tape:TAPE,frames:N,window:[WLO,WHI],
  W:writes.length,unres,pokeN:famCnt.poke||0,rosterN:Object.keys(roster).length,
  unknownN:unknown.length,predN,predBad,capN,capStale,noFreshPath,
  rdSites:RSITES.length,rdHooked,rdMiss,rdN,rdStale,rdMismatch,rdNowrite,
  fam:famCnt};
console.log(JSON.stringify(sum));
console.log("fam="+JSON.stringify(famCnt));
console.log("别名写站点（基址非 $e2 却落进窗口）="+JSON.stringify(aliasSite));
console.log("── 写手名册 ──");
for(const [k,v] of Object.entries(roster).sort((a,b)=>b[1]-a[1])) console.log("  "+String(v).padStart(6)+"  "+k);
console.log("[值链] 装填捕获 "+capN+" 笔／陈旧捕获 "+capStale+"／尾前无新装填 "+noFreshPath
  +"／预测 "+predN+" 笔，不符 "+predBad);
console.log("[尾] 共享尾入口推导：");
for(const ph of TAILS){ const P2=SRC[ph].path;
  console.log("   "+hex5(ph)+" 入边 "+P2.length+" 条（名册外假命中 "+(P2.dataHit||0)+"）"+
    P2.map((q)=>q.via+"@"+hex5(q.viaSite)+"←"+q.op+(q.md==="i"?"#"+q.val.toString(16):" "+hex5(q.ip))
      +(wCntBy2[hex5(q.ip)]?("×"+wCntBy2[hex5(q.ip)]):"")).join("  ")); }
console.log("[读] 事件 "+rdN+" 次；无写手可读 "+rdNowrite+"／读前有改写 "+rdStale
  +"／值不符 "+rdMismatch+"；按槽 "+Object.entries(rdSlot).sort((a,b)=>a[0]-b[0]).map(([k,v])=>"s"+k+":"+v).join(" "));
console.log("── 读站名册 ──");
for(const [k,v] of Object.entries(rdRoster).sort((a,b)=>b[1]-a[1])) console.log("  "+String(v).padStart(6)+"  "+k);
console.log("[闭合] unknown="+unknown.length+"（必须为 0）unres="+unres
  +" predBad="+predBad+" capStale="+capStale+" noFreshPath="+noFreshPath
  +" rdNowrite="+rdNowrite+" rdStale="+rdStale+" rdMismatch="+rdMismatch);
if(unknown.length&&!MV("--mv-nounk")){ console.log("── 未登记站（前 20）──");
  for(const u of unknown.slice(0,20)) console.log("  f"+u.f+" "+u.pc+" ip="+u.ip+" "+u.txt+" @"+(u.ownR||"?")
    +" addr=$"+u.addr.toString(16)+" v=0x"+u.v.toString(16)); }
