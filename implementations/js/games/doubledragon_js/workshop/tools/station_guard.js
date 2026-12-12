"use strict";
/* P5b43 未到达站的断点定位（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不连 Game::tick()、零 Rust 改动、golden／idiom／契约／通道四件一字未动）。
 *
 * P5b42 闭合了 `$0422`／`$0423` 的写入来源，但留下一张**未到达清单**（C5c）：四个已证写站
 * 在本带零执行。零执行不等于不存在，更不等于"条件不成立"——必须回答**断在哪一条分支上**。
 * 四条独立证据链，各自立证人、不许互相代证：
 *   链1 决策链结构：每站从入口到站点的路线逐条反汇编自检（分支字节＋例程归属＋分支两候选
 *        ＋站点必须是 sta 目标＋"边上无其它分支且恰好落到下一声明点"）
 *        ⇒ 只有结构成立，才允许写"站点到达 ⟺ 该路线每条分支都按所需方向通过"
 *   链2 走向读数：入口／每条分支／站点逐点计数＋taken/fall 分布（落点非两候选 ⇒ OTHER 必须 0）
 *        ＋断点处判定输入的现场快照（只说"断在哪条分支"不说"断在哪一位的什么值"是不够的）
 *   链3 门控字节写入史：断点所读字节带内被谁写、写了什么、关心的位曾否为 1
 *        ＋静态写手名册（口径＝已发表 tools/decayreach_static.js 的 census）＋表读数
 *   链4 定点干预：**决策之前**把门控位改成目标值，看站点是否到达（正反两向）
 *
 * ★口径三条（本批踩过的坑，写给下一个读者）
 *   ① `cpu.pc` 是**逻辑** PC，而 `cpu.compiled[]`／`SS.dec()`／`romByte()` 走**物理**址
 *      ⇒ 走向只能按逻辑比：taken ⟺ pc===(target&0xffff)，fall ⟺ pc===((lpc+len)&0xffff)。
 *      首版拿物理址比对，2057 个走向全误判（靠 OTHER≠0 才暴露）。
 *   ② 表读数**不得**在启动态取：`$959e`／`$94e4` 落在哪个物理 bank 取决于 MMC3 锁存，本批实测
 *      启动态 romByte($959e)=126、运行态=0。⇒ 偏移由**执行当下的 phys 证人**证出来（每个挂点取
 *      一次 cpu.physOf(逻辑 pc) 与本挂点物理址比对，按 16K 窗口记档）；无证人窗口不取静态值。
 *      ★本带证人是"窗口级"（来自 ph$1948f／ph$18e86 等挂点），不是"读表时刻级"——基线根本走不到
 *      读表指令，只有干预档产出读表时刻证人。两种证人不得混为一谈。
 *   ③ `census()` 的 `mn` 是**大写**（"STA"/"ROR"），动态反解用的 `SS.dec().mn` 是小写；首版
 *      census 名册因此全 0。两套词表各自核对，不得共用一个 Set。
 *
 * ★刻意不宣称的：不证这些站的玩法语义；不证"未到达"在别的带上也成立；不证 S4（mode4_gate_8e86）
 *   的宿主（入口是 far 表对、宿主表未证 ⇒ 只钉"入口零执行"这条负面读数）；干预档读数只证明
 *   "这一位在这条带上确实控制到达"，不外推成领域规则；干预跑会真的写 `$34`／`$0422`，之后
 *   所有帧的状态已被改变 ⇒ 干预档只读"到达／不到达"与走向，不读别的任何行为指标。
 *
 * 用法: node tools/station_guard.js [--tape tape_play1] [--frames 6000] [--json f.jsonl] [--dump-pin]
 *   干预档（一次只开一个＝单变量）：--poke-s1-entry（决策前 $34|=0x10）／--poke-s1-station（$34|=0x14）
 *   ／--poke-s2（决策前 $35|=0x40）／--poke-s3-hi（决策前 $0422=0x13＞表值）／--poke-s3-lo（=0x05＜表值）
   ／--poke-s3-eq（=0x0c＝表值，走 BEQ 跳过）；--poke-times K＝注入上限（缺省 1＝单发，0＝不限）
 *   变异开关（只给电池用；★标〔摘〕的按 P5b42 规矩**不计入证据**）：
 *   --mv-dir 走向恒记 taken ／ --mv-nostation 站点计数不推进〔摘〕／ --mv-breakpoint 断点取最后一条
 *   --mv-nobit 位"写后为 1"恒假 ／ --mv-escape 把 escape 侧当到达 ／ --mv-census1 名册只数已证对齐站
 *   --mv-drop-decl <ph> 从路线里删掉一个声明点（造出对象⇒验路径线性检查有牙）
 *   --mv-pathwalk 关掉路径线性检查〔摘〕／ --mv-wronly 写手反解只认 sta（造出 unres）
 *   --mv-nogate 关掉门控写入史采集〔摘〕／ --mv-badsta 站点自检期望写错（验加载自检有牙）
 *   --mv-pokeafter 注入点后移到决策之后（须与某个 --poke-* 同开；★非单变量，见 POKES.after 注释）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const N=parseInt(arg("--frames","6000"),10);
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const A={a34:0x34,a35:0x35,a3c:0x3c,a3d:0x3d,a432:0x0432,a433:0x0433,a63f:0x063f,
  a422:0x0422,a423:0x0423,af1:0xf1,ae0:0xe0,a435:0x0435,a434:0x0434};
const TBL_Y=0x94e4, TBL_CHAIN=0x959e;
const BR=new Set(["beq","bne","bcs","bcc","bmi","bpl","bvs","bvc"]);
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const WRC=new Set(["STA","STX","STY","INC","DEC","ASL","LSR","ROL","ROR"]);
const IND=new Set(["J","K"]);
const ESC=MV("--mv-escape");
const DROP=MV("--mv-drop-decl")?parseInt(arg("--mv-drop-decl","0"),16):null;
/* ── 路线表（每条路线＝一条到站点的直线链；S4 两条并联路线）──────────────────
   ★声明点必须**穷举**路线上的每一条分支：路径线性检查（链1）就是拿这条约束当证人，
     漏声明一个分支＝把"逐条与"写成假的。R3 的 ph$1f3fd（lda #$80 后 bne＝恒取，
     ph$1f3ff 是死壳）就是首版漏掉的那个。*/
const ROUTES_ALL=[
 {id:"R1",station:0x194c8,addr:A.a422,own:"stage_advance_94a7",
  note:"链式推进 $0422←TBL-959E[$0422]（唯一入口＝上游门 ph$19493 BNE 冷支）",
  chain:[
   {ph:0x1948f,kind:"entry",own:"stage_flag_guard_948f",rd:["$34"],why:"上游门 stage_flag_guard_948f 入口 lda $34"},
   {ph:0x19493,kind:"branch",own:"stage_flag_guard_948f",need:"taken",esc:"fall",rd:["$34"],why:"$34 bit4 置位才进 $94a7（冷支）"},
   {ph:0x194aa,kind:"branch",need:"fall",esc:"taken",rd:["$063f"],why:"$063f bit7 置（负）才不跳 $94fd"},
   {ph:0x194b4,kind:"branch",need:"fall",esc:"taken",rd:["$f1"],why:"$f1<3 自环等待；≥3 才前进"},
   {ph:0x194ba,kind:"branch",need:"fall",esc:"taken",rd:["$34"],why:"$34 bit0 清零才不进 $94ce 比较支"},
   {ph:0x194c0,kind:"branch",need:"fall",esc:"taken",rd:["$34"],why:"$34 bit2 置位才不跳 $94fd"},
   {ph:0x194c2,kind:"pre",rd:["$0422"],why:"站点前 ldx $0422"},
   {ph:0x194c5,kind:"tbl",tbl:TBL_CHAIN,rd:["$0422"],why:"lda $959e,X＝读表时刻证人（基线到不了）"}]},
 {id:"R2",station:0x1f2f5,addr:A.a422,own:"attract_stream_init_f2e9",
  note:"链式推进 $0422←TBL-959E[$0422]（演示流初始化首步）",
  chain:[
   {ph:0x1f2e9,kind:"entry",rd:["$35"],why:"例程入口 lda $35"},
   {ph:0x1f2ed,kind:"branch",need:"fall",esc:"taken",rd:["$35"],why:"$35 bit6 置位才不 BEQ 早退 $f366"},
   {ph:0x1f2ef,kind:"pre",rd:["$0422"],why:"站点前 ldx $0422"},
   {ph:0x1f2f2,kind:"tbl",tbl:TBL_CHAIN,rd:["$0422"],why:"lda $959e,X＝读表时刻证人"}]},
 {id:"R3",station:0x1f468,addr:A.a422,own:"scene_init_seq_f3df",
  note:"表装载 $0422←TBL-94E4[$0435]（比较三分支：BEQ/BCC 跳过）",
  chain:[
   {ph:0x1f3df,kind:"entry",rd:["$35"],why:"例程入口 lda $35（ora #$20／sta $35 之后一路直落）"},
   {ph:0x1f3fd,kind:"branch",need:"taken",esc:"fall",rd:["A"],why:"lda #$80 ⇒ Z=0，bne 恒取；ph$1f3ff ldy #$0 是死壳"},
   {ph:0x1f450,kind:"branch",need:"fall",esc:"taken",rd:["$e0"],why:"等待环：$E0 bit4 清零则回环 ph$1f430"},
   {ph:0x1f454,kind:"branch",need:"fall",esc:"taken",rd:["A"],why:"lda #$80 后 BEQ＝死壳（恒不取，与 idiom 现注同）"},
   {ph:0x1f456,kind:"pre",rd:["$0435","$0422"],why:"ldy $0435／lda $0422＝站点前的装载段，也是 S3 注入点"},
   {ph:0x1f45c,kind:"branch",need:"fall",esc:"taken",rd:["$0422"],why:"$0422==0 则 BEQ 跳过整段比较"},
   {ph:0x1f461,kind:"branch",need:"fall",esc:"taken",rd:["$0422","$0435","TBL94E4"],why:"$0422==TBL-94E4[Y] 则 BEQ 跳过"},
   {ph:0x1f463,kind:"branch",need:"fall",esc:"taken",rd:["$0422","$0435","TBL94E4"],why:"$0422<TBL-94E4[Y] 则 BCC 跳过 ⇒ 站点只在 ＞ 时到"},
   {ph:0x1f465,kind:"tbl",tbl:TBL_Y,rd:["$0422","$0435"],why:"lda $94e4,Y＝读表时刻证人"}]},
 {id:"R4a",station:0x18ea9,addr:A.a423,own:"mode4_gate_8e86",
  note:"清零 sta $0423——路线 a：$34 bit7 置位侧",
  chain:[
   {ph:0x18e86,kind:"entry",rd:["$34"],why:"例程入口 lda $34"},
   {ph:0x18e88,kind:"branch",need:"fall",esc:"taken",rd:["$34"],why:"bit7 置（负）⇒ BPL 不跳，走 a 侧"},
   {ph:0x18e8e,kind:"branch",need:"taken",esc:"fall",rd:["$3c","$3d"],why:"$3c|$3d 非负 ⇒ 进 ph$18e94；负则 jsr $d140 RTS"},
   {ph:0x18e9a,kind:"branch",need:"fall",esc:"taken",rd:["$0432","$0433"],why:"$0432|$0433 为零 ⇒ BEQ 走 $8eb3 支"},
   {ph:0x18e9c,kind:"branch",need:"taken",esc:"fall",rd:["$0432","$0433"],why:"BNE ph$18ea7 ⇒ 站点唯一入口"}]},
 {id:"R4b",station:0x18ea9,addr:A.a423,own:"mode4_gate_8e86",
  note:"清零 sta $0423——路线 b：$34 bit7 清零侧",
  chain:[
   {ph:0x18e86,kind:"entry",rd:["$34"],why:"例程入口 lda $34"},
   {ph:0x18e88,kind:"branch",need:"taken",esc:"fall",rd:["$34"],why:"bit7 清（正）⇒ BPL 跳进 ph$18e9e，走 b 侧"},
   {ph:0x18ea0,kind:"branch",need:"fall",esc:"taken",rd:["$3c"],why:"$3c 负 ⇒ BMI 离站去 ph$18ed2"},
   {ph:0x18ea5,kind:"branch",need:"fall",esc:"taken",rd:["$0432"],why:"$0432 为零 ⇒ BEQ 走 $8eb3 支"}]
 }];
const ROUTES=ROUTES_ALL.map((R)=>{
  if(DROP===null) return R;
  const ch=R.chain.filter((c)=>c.ph!==DROP);
  return ch.length===R.chain.length?R:Object.assign({},R,{chain:ch,note:R.note+"〔已删声明点 "+hex5(DROP)+"〕"});
});
if(DROP!==null&&!ROUTES.some((R)=>R.chain.length!==ROUTES_ALL.find((X)=>X.id===R.id).chain.length))
  throw new Error("--mv-drop-decl 没删掉任何东西："+hex5(DROP)+" 不是任何路线的声明点");
/* ── 启动自检①：字节／归属／分支两候选／站点 sta 目标 ─────────────────────── */
const DEC={};
function need(ph,label){ const d=SS.dec(ph);
  if(!d||d.len<=0) throw new Error("不可反解 "+label+" "+hex5(ph));
  DEC[ph]=d; return d; }
const STA_BAD=MV("--mv-badsta");
for(const R of ROUTES){ for(const c of R.chain){ const d=need(c.ph,R.id);
    const r=SS.routineAt(c.ph); const wantOwn=c.own||R.own;
    if(!r||r.name!==wantOwn) throw new Error("声明点归属不符 "+hex5(c.ph)+" 期望 "+wantOwn
      +" 实为 "+((r&&r.name)||"?")+"（R 的 own 只覆盖站点，跨例程的声明点必须自带 own）");
    if(c.kind==="branch"){ if(!BR.has((d.mn||"").toLowerCase()))
        throw new Error("声明为分支但反汇编不是分支 "+hex5(c.ph)+" "+d.text);
      if(typeof d.target!=="number") throw new Error("分支没有目标 "+hex5(c.ph));
      const fall=c.ph+d.len;
      if(d.target===c.ph||d.target===fall) throw new Error("分支两候选异常 "+hex5(c.ph)+" "+d.text);
      if(!SS.dec(d.target)||SS.dec(d.target).len<=0) throw new Error("taken 落点不可反解 "+hex5(d.target));
      if(!SS.dec(fall)||SS.dec(fall).len<=0) throw new Error("fall 落点不可反解 "+hex5(fall));
      const needSide=ESC?c.esc:c.need, escSide=ESC?c.need:c.esc;
      if(needSide!=="taken"&&needSide!=="fall") throw new Error("分支缺 need "+hex5(c.ph));
      if(escSide!=="taken"&&escSide!=="fall") throw new Error("分支缺 esc "+hex5(c.ph));
      if(needSide===escSide) throw new Error("need 与 esc 不能同侧 "+hex5(c.ph)); }
    if(c.kind==="tbl"){ if(!(d.mn==="lda"&&typeof d.abs==="number"&&d.abs===c.tbl))
        throw new Error("读表站点自检失败 "+hex5(c.ph)+" 不是 lda "+hex4(c.tbl)+"，实为 "+d.text); } }
  const rs=SS.routineAt(R.station);
  if(!rs||rs.name!==R.own) throw new Error("站点归属不符 "+hex5(R.station)+" 期望 "+R.own+" 实为 "+((rs&&rs.name)||"?"));
  const ds=SS.dec(R.station);
  const wantSta=STA_BAD?0x1234:R.addr;
  if(!(ds&&ds.mn==="sta"&&ds.abs===wantSta))
    throw new Error("站点自检失败 "+hex5(R.station)+" 不是 sta "+hex4(wantSta)+"，实为 "+((ds&&ds.text)||"?")
      +(STA_BAD?"（--mv-badsta＝故意把期望写错，验自检有牙）":"")); }
/* ── 启动自检②：路径线性（链1）─────────────────────────────────────────────
   ★正确判据（首版写错，反常 15 条全是误判）：分支的**所需边落点** start 不等于下一声明点，
     中间本来就可以隔着若干条直线指令（例：ph$19493 taken→ph$194a7，而下一声明点是 ph$194aa，
     中间只有一条 lda $063f）。正确要求是三条：start ≤ to、start..to 之间无其它分支、
     逐条走恰好落到 to。非分支声明点（entry／pre／tbl）同理，start＝自身末址。*/
const pathBad=[]; const pathEdges=[];
for(const R of ROUTES){ const ch=R.chain;
  for(let i=0;i<ch.length;i++){ const c=ch[i]; const nx=ch[i+1]; const to=nx?nx.ph:R.station;
    let start; const tag=c.kind==="branch"?((ESC?c.esc:c.need)+"边"):c.kind;
    /* ★静态一侧**不得**截成 16 位：SS.dec() 的 target／ph 都是**物理**址（本例 0x194a7），
       而 `&0xffff` 是运行时比逻辑 PC 才需要的动作（口径①）。首版在这里也截了，
       于是静态走查从 0x094a7 起落进低区乱码，pathBad 一口气冒出 66,150 条假反常。*/
    if(c.kind==="branch"){ const d=DEC[c.ph];
      const side=ESC?c.esc:c.need;
      start=(side==="taken")?d.target:(c.ph+d.len); }
    else start=c.ph+DEC[c.ph].len;
    if(start>to){ pathBad.push({id:R.id,from:hex5(c.ph),edge:tag,why:"边落点 "+hex5(start)
        +" 越过下一声明点 "+hex5(to)+"（声明顺序与地址顺序不符）"}); continue; }
    let p=start, brk=false;
    while(p<to){ if(p===to) break; const d=SS.dec(p);
      if(!d||d.len<=0){ pathBad.push({id:R.id,ph:hex5(p),why:"不可反解"}); brk=true; break; }
      if(!MV("--mv-pathwalk")&&BR.has((d.mn||"").toLowerCase()))
        pathBad.push({id:R.id,ph:hex5(p),why:"边上另有分支 "+d.text+"（漏声明或声明顺序错）"});
      p+=d.len; }
    if(!brk&&p!==to) pathBad.push({id:R.id,ph:hex5(p),why:"走到 "+hex5(p)+" 没落到 "+hex5(to)});
    pathEdges.push({id:R.id,from:hex5(c.ph),edge:tag,to:hex5(to),gap:to-start}); } }
/* ── 启动自检③：干预注入点字节（盲干预＝没自检）─────────────────────────── */
{ const d1=SS.dec(0x19493), d2=SS.dec(0x1f2ed), d3=SS.dec(0x1f45c);
  if(!(d1&&d1.mn==="bne")) throw new Error("S1 决策点自检失败（应为 bne）");
  if(!(d2&&d2.mn==="beq")) throw new Error("S2 决策点自检失败（应为 beq）");
  if(!(d3&&d3.mn==="beq")) throw new Error("S3 决策点自检失败（应为 beq）");
  const d4=SS.dec(0x1f456), d5=SS.dec(0x1f45e);
  if(!(d4&&d4.mn==="ldy"&&d4.abs===A.a435))  /* abs 形态 */ throw new Error("S3 的 Y 装载自检失败（ldy $0435）");
  if(!(d5&&d5.mn==="cmp"&&d5.abs===TBL_Y)) throw new Error("S3 的比较对象自检失败（cmp $94e4,Y）");
  /* 注入点必须在决策**之前**：S1/S2 注在入口（lda 之后、and/beq 之前），S3 注在 ldy 之前——
     beq/bne 用的标志由前一条 and/lda 产生，注到分支自身挂点上等于注在决策之后（标志已定）。*/
  const i1=SS.dec(0x1948f), i2=SS.dec(0x1f2e9), eaOf=(d)=>(d&&typeof d.abs==="number"?d.abs:(d?d.zp:null));
  if(!(i1&&i1.mn==="lda"&&eaOf(i1)===A.a34)) throw new Error("S1 注入点自检失败（lda $34）");
  if(!(i2&&i2.mn==="lda"&&eaOf(i2)===A.a35)) throw new Error("S2 注入点自检失败（lda $35）"); }
/* ── phys↔log 证人＋静态表读数 ───────────────────────────────────────────── */
const BANKOFF={}, bankBad=[], tblDyn=[], tblMismatch=[];
const witness=(lpc,ph)=>{ const back=cpu.physOf(lpc&0xffff); const winL=((lpc&0xffff)>>13)<<13;
  if(back!==ph){ bankBad.push({log:hex4(lpc),挂点:hex5(ph),physOf给:hex5(back<0?0:back)}); return; }
  BANKOFF[winL]=BANKOFF[winL]===undefined?off0(ph,lpc):(BANKOFF[winL]===(ph-lpc)?BANKOFF[winL]:"不一致"); };
const off0=(ph,lpc)=>ph-lpc;
const staticByte=(log,idx)=>{ const winL=(((log&0xffff)>>13)<<13); const off=BANKOFF[winL];
  if(off===undefined||off==="不一致") return null;
  const i=off+((log&0xffff)+(idx||0)); return i<SS.P.length?(SS.P[i]&0xff):null; };
const romByte=(log)=>{ const ph=cpu.physOf(log&0xffff);
  if(ph<0) return null; const cc=ours.bus.codeConst;
  if(cc&&cc[ph]>=0) return cc[ph]&0xff; return ph<SS.P.length?(SS.P[ph]&0xff):null; };
/* ── 挂点：计数／走向／判定输入快照／干预注入 ─────────────────────────────── */
let frame=0, ic=0; const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
const exec={}, dir={}, snap={}, stationHits=[], pokeLog=[], tblReads=[];
const rdVal=(name)=> name==="$34"?m[A.a34] : name==="$35"?m[A.a35] : name==="$3c"?m[A.a3c]
  : name==="$3d"?m[A.a3d] : name==="$0432"?m[A.a432] : name==="$0433"?m[A.a433]
  : name==="$063f"?m[A.a63f] : name==="$0422"?m[A.a422] : name==="$f1"?m[A.af1]
  : name==="$e0"?m[A.ae0] : name==="$0434"?m[A.a434] : name==="TBL94E4"?romByte((TBL_Y+m[A.a435])&0xffff)
  : name==="A"?null : ("?"+name);
const POKES={ "s1-entry":{ph:0x1948f,or:0x10,addr:A.a34,after:0x19493},
  "s1-station":{ph:0x1948f,or:0x14,addr:A.a34,after:0x19493},
  "s2":{ph:0x1f2e9,or:0x40,addr:A.a35,after:0x1f2ed},
  "s3-hi":{ph:0x1f456,set:0x13,addr:A.a422,after:0x1f45c},
  "s3-lo":{ph:0x1f456,set:0x05,addr:A.a422,after:0x1f45c},
  /* s3-eq＝把 $0422 设成**等于**表值 ⇒ 走 ph$1f461 的 BEQ 跳过、不到站。
     配上 hi（＞，到站）与 lo（＜，不到站），cmp/beq/bcc 三分支才算各有正反样本。*/
  "s3-eq":{ph:0x1f456,set:0x0c,addr:A.a422,after:0x1f45c} };
const pokeOn=["s1-entry","s1-station","s2","s3-hi","s3-lo","s3-eq"].filter((k)=>MV("--poke-"+k));
if(pokeOn.length>1) throw new Error("干预档一次只能开一个（单变量）："+pokeOn.join(","));
const POKEK=pokeOn.length?pokeOn[0]:null;
const POKE=POKEK?POKES[POKEK]:null;
if(MV("--mv-pokeafter")&&!POKE) throw new Error("--mv-pokeafter 必须与某个 --poke-* 同开才有意义");
const POKEPH=POKE?(MV("--mv-pokeafter")?POKE.after:POKE.ph):null;
if(POKE){ const hooked=ROUTES.some((R)=>R.chain.some((c)=>c.ph===POKEPH));
  if(!hooked) throw new Error("注入点没有挂点＝注入会静默失效："+hex5(POKEPH)
    +"（它必须是某条路线的声明点；--mv-pokeafter 时 after 也算）");
  const d=SS.dec(POKEPH); if(!d||d.len<=0) throw new Error("注入点不可反解 "+hex5(POKEPH)); }
/* 注入次数：★缺省只注入**一次**。首版每次进入都注入，结果上游门被反复打开、
   每次进入又按原码把 $f1 清零 ⇒ 等待环再也凑不满 3，自环保护跳了 2066 次——
   那不是"这一位控制到达"的证据，是干预自己造出的第二重扰动。单发注入才是单变量。*/
const POKETIMES=parseInt(arg("--poke-times","1"),10);
if(POKE&&!(POKETIMES>=0)) throw new Error("--poke-times 必须 ≥0（0＝不限次）");
const LOOPCAP=20000; let loopGuard=0;
for(const R of ROUTES){ for(const c of R.chain){ const ph=c.ph, d=DEC[ph];
  hook(ph,(cv,orig)=>{ exec[hex5(ph)]=(exec[hex5(ph)]||0)+1; witness(cv.pc,ph);
    if(POKE&&POKEPH===ph&&(POKETIMES===0||pokeLog.length<POKETIMES)){ const pre=m[POKE.addr];
      m[POKE.addr]=POKE.set!==undefined?POKE.set:(pre|POKE.or);
      pokeLog.push({f:frame,ic,ph:hex5(ph),addr:hex4(POKE.addr),pre,v:m[POKE.addr],
        mode:(POKE.set!==undefined?"set":"or"),when:(MV("--mv-pokeafter")?"决策后":"决策前")}); }
    const rds={}; for(const nm of (c.rd||[])) rds[nm]=rdVal(nm);
    (snap[hex5(ph)]=snap[hex5(ph)]||[]); if(snap[hex5(ph)].length<60) snap[hex5(ph)].push({f:frame,ic,rds});
    if(c.kind==="tbl"){ const idx=(c.tbl===TBL_Y)?m[A.a435]:cv.x; const ea=(c.tbl+idx)&0xffff;
      const dyn=m[ea], st=romByte(ea);
      tblReads.push({f:frame,ph:hex5(ph),tbl:hex4(c.tbl),idx,ea:hex4(ea),dyn,st,
        win:(BANKOFF[((c.tbl&0xffff)>>13)<<13]===undefined?"无":"有")});
      if(st!==null&&dyn!==st) tblMismatch.push({ph:hex5(ph),ea:hex4(ea),dyn,st}); }
    if(ph===0x194b4){ const t=(dir[hex5(ph)+" → taken"]||0);
      if(t>=LOOPCAP){ m[A.af1]=3; loopGuard++; } }
    if(c.kind==="branch"){ const lpc=cv.pc; orig(cv);
      const takenL=d.target&0xffff, fallL=(lpc+d.len)&0xffff;
      const k=(cv.pc===takenL)?"taken":(cv.pc===fallL?"fall":"OTHER:$"+cv.pc.toString(16));
      bump(dir,hex5(ph)+(MV("--mv-dir")?" → taken":" → "+k)); }
    else orig(cv);
    return; }); }
  hook(R.station,(cv,orig)=>{ const pre=m[R.addr];
    if(!MV("--mv-nostation")) stationHits.push({f:frame,ic,route:R.id,ph:hex5(R.station),addr:hex4(R.addr),pre,
      x:cv.x,a:cv.a});
    orig(cv); }); }
/* ── 链3 门控字节写入史（按地址钩；写手反解沿用 P5b42 口径含间址形态）──────── */
const WRDYN=MV("--mv-wronly")?new Set(["sta"]):WR;
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip); let ind=false;
    if(!d||d.len<=0||!d.mn||!WRDYN.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff]; const ptr=(lo|(hi<<8))&0xffff;
      ea=d.md==="J"?((ptr+y)&0xffff):((ptr+x)&0xffff); ind=true; }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    return {ip,txt:d.text,mn:d.mn,md:d.md,ind:!!ind}; };
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
const GATEBITS={ 0x34:[["bit4",0x10],["bit2",0x04],["bit0",0x01],["bit7",0x80]],
  0x35:[["bit6",0x40],["bit2",0x04]], 0x3c:[["bit7",0x80]], 0x3d:[["bit7",0x80]],
  0x0432:[["非零",0]], 0x0433:[["非零",0]], 0x063f:[["bit7",0x80]],
  0x0422:[["非零",0]], 0x0423:[["非零",0]],
  /* ★$f1＝等待环 ph$194b4 的放行条件（不是任何分支声明点读的字节，但没有它就说不清冷支走不走得通）；
     $0434＝ph$1f444「ora $f47d,X」的索引，是本带唯一可能把 $34 bit4 拧成 1 的形态。*/
  0xf1:[["非零",0]], 0x0434:[["非零",0]] };
const GKEYS=Object.keys(GATEBITS).map((k)=>parseInt(k,10));
const gw={}, gwSite={}, gwBit={}, gwUnres={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(!MV("--mv-nogate")&&GKEYS.indexOf(addr)>=0){
    gw[addr]=(gw[addr]||0)+1;
    const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
    const ip=r?r.ip:null;
    const own=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
    const key=hex4(addr)+" | "+hex5(ip===null?ph:ip)+" "+(r?r.txt:"(未反解)")+" @"+(own||"?")+(r&&r.ind?"[间接]":"");
    bump(gwSite,key);
    if(!r) gwUnres[addr]=(gwUnres[addr]||0)+1;
    for(const pair of GATEBITS[addr]){ const nm=pair[0], mask=pair[1];
      const hit=mask===0?(value!==0):((value&mask)!==0);
      const kk=hex4(addr)+" "+nm;
      gwBit[kk]=gwBit[kk]||{one:0,zero:0};
      const eff=MV("--mv-nobit")?false:hit;
      if(eff) gwBit[kk].one++; else gwBit[kk].zero++; }
    gw[addr+"|last"]={f:frame,v:value}; }
  return ow(addr,value); };
/* ── 主循环 ──────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── 静态写手名册（口径＝已发表 census；★mn 大写，见头部口径③）───────────── */
const censusRoster={}, censusProv={};
for(const addr of GKEYS){ const cs=DR.census(addr);
  const keep=MV("--mv-census1")?cs.filter((s)=>s.inProven&&s.aligned):cs;
  censusRoster[hex4(addr)]=keep.filter((s)=>WRC.has(s.mn)).length;
  censusProv[hex4(addr)]=cs.filter((s)=>s.inProven&&s.aligned).length; }
/* ── 断点定位（链序上第一条异常＝断点；两类语义不同，不得混写）─────────────
     exec===0            ⇒ "未执行@ph$…"（断在该点**之前**；入口则写"入口零执行@ph$…"）
     exec>0 且所需方向 0 ⇒ "未满足@ph$…"（到了这条分支，但那位从没成过）
   ★首版只看分支、把"未执行"也写成"条件从未满足"，等于用结果解释原因。*/
const kindOf=(c)=>{ const h=hex5(c.ph), ex=exec[h]||0;
  if(ex===0) return c.kind==="entry"?("入口零执行@"+h):("未执行@"+h);
  if(c.kind!=="branch") return null;
  const side=ESC?c.esc:c.need;
  const want=(dir[h+" → "+side]||0);
  return want===0?("未满足@"+h):null; };
const BRK={};
for(const R of ROUTES){ let hit=null;
  for(const c of R.chain){ const k=kindOf(c); if(k){ hit={kind:k,ph:hex5(c.ph),why:c.why,
      exec:exec[hex5(c.ph)]||0,rds:(snap[hex5(c.ph)]||[])[0]}; break; } }
  if(!hit){ const rows=R.chain.filter((c)=>c.kind==="branch"); let last=null;
    for(const c of rows){ const side=ESC?c.esc:c.need; if((dir[hex5(c.ph)+" → "+side]||0)===0)
      last={kind:"未满足@"+hex5(c.ph),ph:hex5(c.ph),why:c.why,exec:exec[hex5(c.ph)]||0,
        rds:(snap[hex5(c.ph)]||[])[0]}; }
    hit=last?Object.assign({},last,{kind:last.kind+"（末条）"}):{kind:"无断点",ph:"",why:"所有分支都出现过所需方向"}; }
  if(MV("--mv-breakpoint")){ const rows=R.chain.filter((c)=>c.kind==="branch"); let last=null;
    for(const c of rows){ const side=ESC?c.esc:c.need; const ex=exec[hex5(c.ph)]||0;
      const bad=ex===0?("未执行@"+hex5(c.ph)):((dir[hex5(c.ph)+" → "+side]||0)===0?("未满足@"+hex5(c.ph)):null);
      if(bad) last={kind:bad+"（末条）",ph:hex5(c.ph),why:c.why,exec:ex,rds:(snap[hex5(c.ph)]||[])[0]}; }
    if(last) hit=last; }
  BRK[R.id]=hit; }
const arrived={}; for(const h of stationHits) arrived[h.route]=(arrived[h.route]||0)+1;
const firstFrame={}; for(const h of stationHits) if(firstFrame[h.route]===undefined) firstFrame[h.route]=h.f;
const srt=(o)=>JSON.stringify(Object.keys(o).sort().reduce((k,v)=>{k[v]=o[v];return k;},{}));
/* ── 钉值表（--dump-pin 产出；full／main 两档各自钉住，smoke 只打 OBS）──── */
const PIN={
 full:{"brk": {"R1": "未满足@ph$19493", "R2": "未满足@ph$1f2ed", "R3": "未满足@ph$1f45c", "R4a": "入口零执行@ph$18e86", "R4b": "入口零执行@ph$18e86"}, "dir": {"ph$19493": [0, 14536], "ph$194aa": [0, 0], "ph$194b4": [0, 0], "ph$194ba": [0, 0], "ph$194c0": [0, 0], "ph$1f2ed": [2, 0], "ph$1f3fd": [2, 0], "ph$1f450": [1273, 2], "ph$1f454": [0, 2], "ph$1f45c": [2, 0], "ph$1f461": [0, 0], "ph$1f463": [0, 0], "ph$18e88": [0, 0], "ph$18e8e": [0, 0], "ph$18e9a": [0, 0], "ph$18e9c": [0, 0], "ph$18ea0": [0, 0], "ph$18ea5": [0, 0]}, "bit": {"$0034 bit0": [0, 2676], "$0034 bit2": [0, 2676], "$0034 bit4": [0, 2676], "$0034 bit7": [0, 2676], "$0035 bit2": [0, 1780], "$0035 bit6": [0, 1780], "$003c bit7": [5, 8], "$003d bit7": [0, 4], "$00f1 非零": [88258, 62484], "$0422 非零": [0, 4], "$0423 非零": [0, 5], "$0432 非零": [9, 2], "$0433 非零": [0, 3], "$0434 非零": [0, 2], "$063f bit7": [18, 16]}, "census": {"$0034": 33, "$0035": 25, "$003c": 68, "$003d": 7, "$00f1": 27, "$0422": 6, "$0423": 19, "$0432": 8, "$0433": 2, "$0434": 3, "$063f": 15}, "writes": {"$0034": 2676, "$0035": 1780, "$003c": 13, "$003d": 4, "$00f1": 150742, "$0422": 4, "$0423": 5, "$0432": 11, "$0433": 3, "$0434": 2, "$063f": 34}, "unres": {"$0034": 0, "$0035": 0, "$003c": 0, "$003d": 0, "$00f1": 0, "$0422": 0, "$0423": 0, "$0432": 0, "$0433": 0, "$0434": 0, "$063f": 0}, "tbl": {"y": "0x01", "a422": "0x00", "a423": "0x00", "t94e4": "0x0c", "t959e": "0x00"}, "arrive": 0, "loopGuard": 0},
 main:{"brk": {"R1": "未满足@ph$19493", "R2": "未满足@ph$1f2ed", "R3": "未满足@ph$1f45c", "R4a": "入口零执行@ph$18e86", "R4b": "入口零执行@ph$18e86"}, "dir": {"ph$19493": [0, 788], "ph$194aa": [0, 0], "ph$194b4": [0, 0], "ph$194ba": [0, 0], "ph$194c0": [0, 0], "ph$1f2ed": [1, 0], "ph$1f3fd": [1, 0], "ph$1f450": [1265, 1], "ph$1f454": [0, 1], "ph$1f45c": [1, 0], "ph$1f461": [0, 0], "ph$1f463": [0, 0], "ph$18e88": [0, 0], "ph$18e8e": [0, 0], "ph$18e9a": [0, 0], "ph$18e9c": [0, 0], "ph$18ea0": [0, 0], "ph$18ea5": [0, 0]}, "bit": {"$0034 bit0": [0, 2536], "$0034 bit2": [0, 2536], "$0034 bit4": [0, 2536], "$0034 bit7": [0, 2536], "$0035 bit2": [0, 12], "$0035 bit6": [0, 12], "$003c bit7": [1, 3], "$003d bit7": [0, 3], "$00f1 非零": [7524, 8239], "$0422 非零": [0, 3], "$0423 非零": [0, 3], "$0432 非零": [1, 1], "$0433 非零": [0, 2], "$0434 非零": [0, 2], "$063f bit7": [10, 9]}, "census": {"$0034": 33, "$0035": 25, "$003c": 68, "$003d": 7, "$00f1": 27, "$0422": 6, "$0423": 19, "$0432": 8, "$0433": 2, "$0434": 3, "$063f": 15}, "writes": {"$0034": 2536, "$0035": 12, "$003c": 4, "$003d": 3, "$00f1": 15763, "$0422": 3, "$0423": 3, "$0432": 2, "$0433": 2, "$0434": 2, "$063f": 19}, "unres": {"$0034": 0, "$0035": 0, "$003c": 0, "$003d": 0, "$00f1": 0, "$0422": 0, "$0423": 0, "$0432": 0, "$0433": 0, "$0434": 0, "$063f": 0}, "tbl": {"y": "0x01", "a422": "0x00", "a423": "0x00", "t94e4": "0x0c", "t959e": "0x00"}, "arrive": 0, "loopGuard": 0}};
/* 干预档钉值（main 窗口）：每档钉「到站多重集＋注入次数＋自环保护计数」。
   ★单发注入（--poke-times 1，缺省）才是单变量；--poke-times 0 是**反例档**，另用
   "<档>@times0" 这个键钉住（钉住它 ≠ 把它当证据，而是让这个"重入会自造第二重扰动"的说法可复算）。
   注入次数与 loopGuard 一起钉：注入没生效（inj=0）或等待环改由保护推进（loop>0）都会先在这里红，
   而不是变成一条"到站也变了、但说不清为什么变了"的读数。
   ★首帧（first）也钉：电池实测 --mv-pokeafter（注入点后移到分支之后）到站**次数不变**、只把首帧从
   f3246 挪到 f3232 ⇒ 只钉多重集的 C9 对"干预时机"整类变异没有牙。*/
const PINPOKE={"s1-entry": {"arrive": {}, "first": {}, "inj": 1, "loop": 2066}, "s1-station": {"arrive": {"R1": 1}, "first": {"R1": 3246}, "inj": 1, "loop": 0}, "s2": {"arrive": {"R2": 1}, "first": {"R2": 1416}, "inj": 1, "loop": 0}, "s3-hi": {"arrive": {"R3": 1}, "first": {"R3": 2700}, "inj": 1, "loop": 0}, "s3-lo": {"arrive": {}, "first": {}, "inj": 1, "loop": 0}, "s3-eq": {"arrive": {}, "first": {}, "inj": 1, "loop": 0}, "s1-station@times0": {"arrive": {"R1": 73}, "first": {"R1": 3246}, "inj": 730, "loop": 142, "note": "反例档＝每次进入都注入：反复重开上游门＋每次把 $f1 清零 ⇒ 自造第二重扰动（自环保护 142 次），只登记不当中性证据"}};
const PK=POKEK?POKEK+(POKETIMES===0?"@times0":""):null;
const DUMP=MV("--dump-pin");
/* ── 报告（stdout 必须确定性：所有对象遍历先排序）───────────────────────── */
const A2=[]; const OBS=[]; const chk=(id,ok,msg)=>{ A2.push({id,ok:!!ok,msg}); };
const full=(N>=60000); const win=full?"full":(N>=6000?"main":"smoke");
/* ★PIN 只有 full／main 两个键：smoke 档取不到键 ⇒ 必须显式归成"未钉"，
   首版直接读 PIN[win] 在 smoke 档拿到 undefined，`.dir` 当场炸（这比误判成"钉值不符"好一点，
   但会让人以为判据跑过了）。*/
const pin=(win==="full"||win==="main")?(PIN[win]||null):null;
const other=Object.keys(dir).filter((k)=>k.indexOf("OTHER")>=0).reduce((a,k)=>a+dir[k],0);
const dirPinObj={}, brkPinObj={};
for(const R of ROUTES) for(const c of R.chain) if(c.kind==="branch")
  dirPinObj[hex5(c.ph)]=[dir[hex5(c.ph)+" → taken"]||0,dir[hex5(c.ph)+" → fall"]||0];
for(const k of Object.keys(BRK).sort()) brkPinObj[k]=BRK[k]?BRK[k].kind:"（无）";
const runY=m[A.a435];
const obsPin={brk:brkPinObj,dir:dirPinObj,bit:Object.keys(gwBit).sort().reduce((o,k)=>{o[k]=[gwBit[k].one,gwBit[k].zero];return o;},{}),
  census:censusRoster,writes:GKEYS.slice().sort((x,y)=>x-y).reduce((o,a)=>{o[hex4(a)]=gw[a]||0;return o;},{}),
  unres:GKEYS.slice().sort((x,y)=>x-y).reduce((o,a)=>{o[hex4(a)]=gwUnres[a]||0;return o;},{}),
  tbl:{y:hex2(runY),a422:hex2(m[A.a422]),a423:hex2(m[A.a423]),
    t94e4:(()=>{const v=staticByte(TBL_Y,runY);return v===null?"无证":hex2(v);})(),
    t959e:(()=>{const v=staticByte(TBL_CHAIN,m[A.a422]);return v===null?"无证":hex2(v);})()},
  arrive:stationHits.length,loopGuard:loopGuard};
console.log("== P5b43 未到达站的断点定位（tape="+TAPE+" 帧 0.."+(N-1)+" 档="+win
  +(POKEK?" 干预="+POKEK+(MV("--mv-pokeafter")?"(注入点后移)":""):"")+"）==");
console.log("[自检] 路线 "+ROUTES.length+" 条／声明点 "+ROUTES.reduce((a,R)=>a+R.chain.length,0)
  +"：字节＋例程归属＋分支两候选＋站点 sta 目标＋路径线性＋干预注入点字节 全部通过");
console.log("[链1 路径线性] 边 "+pathEdges.length+" 条，反常 "+pathBad.length+" 条"
  +(DUMP?" 明细="+JSON.stringify(pathEdges):""));
pathBad.slice(0,8).forEach((b)=>console.log("   ★"+JSON.stringify(b)));
for(const R of ROUTES){ const hit=arrived[R.id]||0;
  console.log("["+R.id+"] "+R.note+"　站点="+hex5(R.station)+" "+hex4(R.addr)+"　到站="+hit);
  for(const c of R.chain){ const h=hex5(c.ph); const ex=exec[h]||0;
    let extra="";
    if(c.kind==="branch"){ const side=ESC?c.esc:c.need;
      extra="taken="+(dir[h+" → taken"]||0)+" fall="+(dir[h+" → fall"]||0)+" 需要="+side
        +(((dir[h+" → "+side]||0)>0)?" ✔出现":" ✗从未出现"); }
    console.log("   "+h+" x"+String(ex).padStart(5)+"  "+(DEC[c.ph]&&DEC[c.ph].text||"?").padEnd(20)
      +"["+c.kind+"] "+extra+"　"+c.why); }
  const b=BRK[R.id];
  if(b&&b.kind!=="无断点") console.log("   ★断点＝"+b.kind+"（x"+b.exec+"）："+b.why
    +"　判定输入="+(b.rds?JSON.stringify(b.rds):"（该点无读数登记）"));
  else console.log("   ★"+((b&&b.why)||"无断点")); }
console.log("[链2 走向] 落点非两候选（OTHER）＝"+other);
console.log("[链3 门控位] 写后为 1／为 0 逐位读数：");
Object.keys(gwBit).sort().forEach((kk)=>console.log("   "+kk.padEnd(14)+" one="+gwBit[kk].one
  +" zero="+gwBit[kk].zero));
GKEYS.slice().sort((x,y)=>x-y).forEach((a)=>console.log("   "+hex4(a)+" 带内写入="+(gw[a]||0)
  +" 笔 反解不出写手="+(gwUnres[a]||0)+" 最近一笔="+(gw[a+"|last"]?("f"+gw[a+"|last"].f+" 写 "+hex2(gw[a+"|last"].v)):"（无）")));
console.log("[链3 写手站点名册]");
Object.keys(gwSite).sort().forEach((k)=>console.log("   "+k+" ×"+gwSite[k]));
console.log("[链3 静态名册（census 全形态／已证对齐）] 全="+JSON.stringify(censusRoster)
  +" 已证对齐="+JSON.stringify(censusProv)
  +"　★census 只数「指令里直接出现该地址」的形态，不含 ($4),Y 一类间址别名（P5b42 已证那种写手不在名册里）");
const showB=(v)=>v===null?"（该 16K 窗口本带无运行时 phys 证人 ⇒ 不取静态值）":hex2(v);
const s1=staticByte(TBL_Y,runY), s2v=staticByte(TBL_CHAIN,m[A.a422]);
const d1v=romByte((TBL_Y+runY)&0xffff), d2v=romByte((TBL_CHAIN+m[A.a422])&0xffff);
console.log("[链3 表读数] 窗口级证人偏移＝"+JSON.stringify(Object.keys(BANKOFF).sort().reduce((o,k)=>{o[hex4(k)]=BANKOFF[k];return o;},{}))
  +"  静态：TBL-94E4["+hex2(runY)+"]="+showB(s1)+"  TBL-959E["+hex2(m[A.a422])+"]="+showB(s2v));
console.log("[链3 表读数] 运行末（cpu.physOf 当下锁存）：TBL-94E4["+hex2(runY)+"]="+hex2(d1v)
  +"  TBL-959E["+hex2(m[A.a422])+"]="+hex2(d2v)
  +"　两路一致="+((s1===null||s1===d1v)&&(s2v===null||s2v===d2v)?"是（无证一侧不参与判等）":"否 ★")
  +"　$0422="+hex2(m[A.a422])+" $0423="+hex2(m[A.a423])+" $0435="+hex2(runY));
console.log("[链3 读表时刻证人] 共 "+tblReads.length+" 例（基线应为 0：站点到不了就读不到表）"
  +(tblReads.length?"  bus.mem↔ROM 镜像失配="+tblMismatch.length+"　"+tblReads.slice(0,6).map((t)=>t.ph+" "+t.ea+" 读 "+hex2(t.dyn)+"（表"+t.tbl+"["+hex2(t.idx)+"]，窗口"+t.win+"）").join(" | "):""));
console.log("[链3 phys 证人] 挂点数="+Object.keys(exec).length+" 失配="+bankBad.length
  +(bankBad.length?" ★"+JSON.stringify(bankBad.slice(0,4)):"")
  +"　★窗口级证人≠读表时刻证人：基线走不到读表指令，静态表读数靠的是同窗口内别的挂点");
if(pokeLog.length) console.log("[链4 干预] 注入 "+pokeLog.length+" 次（上限 "+(POKETIMES===0?"不限":POKETIMES)+"）档="+POKEK+" 注入点="+hex5(POKEPH)
  +"　"+pokeLog.slice(0,3).map((p)=>"f"+p.f+" "+p.ph+" "+p.addr+" "+hex2(p.pre)+"→"+p.mode+"→"+hex2(p.v)+"@"+p.when).join(" | "));
if(stationHits.length) console.log("[链4 到站明细] 共 "+stationHits.length+" 次　"
  +stationHits.slice(0,8).map((h)=>h.route+" f"+h.f+" "+h.ph+" "+h.addr+" 写前"+hex2(h.pre)+"→写后"+hex2(h.a)).join(" | "));
console.log("[保护] $f1 自环强制跳出="+loopGuard+" 次（上限 "+LOOPCAP+"；基线必须 0，非 0 ⇒ 干预跑里那个等待环不再由正常执行流推进）");
/* ── 判据 ───────────────────────────────────────────────────────────────── */
chk("C1 每条声明分支的落点必须落在 taken／fall 两候选之内（口径自检：cpu.pc 是逻辑 PC）",
  other===0,"OTHER="+other);
chk("C2 每条路线的每条边必须逐条走到下一声明点且边上无其它分支（否则「站点⟺逐条与」这句不成立）",
  pathBad.length===0&&pathEdges.length>0,"边="+pathEdges.length+" 反常="+pathBad.length
  +(pathBad.length?" 前 3 例="+pathBad.slice(0,3).map((b)=>b.id+" "+(b.from||b.ph)+" "+b.why).join(" | "):""));
if(POKEK) OBS.push("C3 OBS：干预档 "+POKEK+" 下不判等（干预就是要改到达），到站="+stationHits.length
  +" 逐路线="+JSON.stringify(Object.keys(arrived).sort().reduce((o,k)=>{o[k]=arrived[k];return o;},{})));
else chk("C3 基线四站到站次数必须全 0（与 P5b42 C5c「未到达清单」逐项对账）",
  stationHits.length===0,"到站合计="+stationHits.length+" 逐路线="
  +JSON.stringify(Object.keys(arrived).sort().reduce((o,k)=>{o[k]=arrived[k];return o;},{}))
  +"（P5b42 未到达＝ph$18ea9／ph$194c8／ph$1f2f5／ph$1f468）");
if(POKEK&&win!=="main") throw new Error("干预档只允许 main 窗口（PINPOKE 钉值只在 main 档）：当前 "+win+"）"==="x"?"当前档="+win:"当前档="+win);
if(POKEK){ const p=(win==="main"&&PINPOKE[PK])?PINPOKE[PK]:null;
  if(!p) OBS.push("C9 OBS：干预档 "+PK+" 未钉值，到站="+JSON.stringify(Object.keys(arrived).sort().reduce((o,k)=>{o[k]=arrived[k];return o;},{}))
    +" 逐站走向="+JSON.stringify(dirPinObj));
  else {
    const mine=srt(arrived), want=srt(p.arrive||{});
    const mineF=srt(firstFrame), wantF=p.first===undefined?null:srt(p.first);
    chk("C9 干预档 "+PK+" 的到站多重集"+(wantF===null?"":"与到站首帧")+"必须等于钉值（★首帧也钉：注入点后移这类变异不改次数、只改发生在哪一帧）",
      mine===want&&(wantF===null||mineF===wantF),
      "本跑="+mine+(wantF===null?"":" 首帧="+mineF)+" 钉值="+want+(wantF===null?"":" 首帧="+wantF));
    if(p.inj!==undefined) chk("C9b 干预档 "+PK+" 的注入次数与自环保护计数必须等于钉值（注入没生效／等待环改由保护推进 ⇒ 先在这里红，不留到到达读数里猜原因）",
      pokeLog.length===p.inj&&loopGuard===p.loop,"注入="+pokeLog.length+"/"+p.inj+" loopGuard="+loopGuard+"/"+p.loop); } }
else { const mineD=JSON.stringify(dirPinObj);
  if(pin===null) OBS.push("C3b OBS：本档（"+win+"）走向未钉＝"+mineD);
  else { const wantD=JSON.stringify(pin.dir);
    chk("C3b 基线走向读数逐点钉住（断点定位用到的每条分支计数都不得漂）",mineD===wantD,
      "本跑="+mineD+(mineD===wantD?"":"　钉值="+wantD)); } }
if(POKEK) OBS.push("C4 OBS：干预档 "+POKEK+" 下不判基线断点钉，本跑＝"+JSON.stringify(brkPinObj));
else if(pin===null) OBS.push("C4 OBS：本档（"+win+"）断点未钉＝"+JSON.stringify(brkPinObj));
else { const mine=JSON.stringify(brkPinObj), want=JSON.stringify(pin.brk);
  chk("C4 断点定位逐路线钉住（档位 "+win+"；两类语义「未执行／未满足」不得混写）",mine===want,"本跑="+mine+"　钉值="+want); }
if(POKEK) OBS.push("C5 OBS：干预档 "+POKEK+" 下不判基线门控位钉，本跑＝"+JSON.stringify(obsPin.bit));
else if(pin===null) OBS.push("C5 OBS：本档（"+win+"）门控位读数未钉＝"+JSON.stringify(obsPin.bit));
else { const mine=JSON.stringify(obsPin.bit), want=JSON.stringify(pin.bit);
  chk("C5 门控位「写后为 1／为 0」逐位逐笔钉住（$34 bit4／$35 bit6 从未为 1 这句靠它，不靠推断）",
    mine===want,"本跑="+mine+(mine===want?"":"　钉值="+want)); }
if(POKEK) OBS.push("C6 OBS：干预档 "+POKEK+" 下不判基线写入钉，本跑写入="+JSON.stringify(obsPin.writes)+" unres="+JSON.stringify(obsPin.unres));
else if(pin===null) OBS.push("C6 OBS：本档（"+win+"）写入笔数/unres 未钉＝写入="+JSON.stringify(obsPin.writes)+" unres="+JSON.stringify(obsPin.unres));
else { const mine=JSON.stringify(obsPin.writes)+"|"+JSON.stringify(obsPin.unres),
    want=JSON.stringify(pin.writes)+"|"+JSON.stringify(pin.unres);
  chk("C6 门控字节带内写入笔数与「反解不出写手」计数钉住（unres 必须 0，否则链3 有未刻画写手）",
    mine===want&&Object.values(obsPin.unres).every((v)=>v===0),"本跑="+mine+(mine===want?"":"　钉值="+want)); }
if(POKEK) OBS.push("C7 OBS：干预档 "+POKEK+" 下不判基线表读数钉，本跑＝"+JSON.stringify(obsPin.tbl)
    +" 读表时刻证人="+tblReads.length+" 例（bus.mem↔ROM 镜像失配="+tblMismatch.length+"）");
else if(pin===null) OBS.push("C7 OBS：本档（"+win+"）表读数未钉＝"+JSON.stringify(obsPin.tbl));
else { const mine=JSON.stringify(obsPin.tbl), want=JSON.stringify(pin.tbl);
  chk("C7 表读数与 phys 证人钉住（窗口级证人存在＋bank 失配 0＋两路读数一致＋表值未漂）",
    mine===want&&bankBad.length===0&&Object.keys(BANKOFF).length>0,"本跑="+mine+" 失配="+bankBad.length
    +(mine===want?"":"　钉值="+want)); }
if(pin===null) OBS.push("C8 OBS：本档（"+win+"）静态名册未钉＝"+JSON.stringify(censusRoster));
else { const mine=JSON.stringify(censusRoster), want=JSON.stringify(pin.census);
  chk("C8 静态写手名册逐字节钉住（census 口径＝decayreach_static，mn 大写词表）",
    mine===want,"本跑="+mine+(mine===want?"":"　钉值="+want)); }
chk("C10 $f1 自环保护在基线必须 0 次（非 0 ⇒ 本报告里有被人工干预救回来的路径）",
  POKEK?true:loopGuard===0,"loopGuard="+loopGuard+(POKEK?"（干预档只登记不判等）":""));
console.log("── 判据 ──");
for(const a of A2) console.log("["+a.id+"] "+(a.ok?"PASS":"FAIL")+"　"+a.msg);
for(const o of OBS) console.log("[OBS] "+o);
const bad=A2.filter((a)=>!a.ok);
console.log("[总计] "+(A2.length-bad.length)+"/"+A2.length+" PASS"+(bad.length?"　失败="+bad.map((a)=>a.id).join(" | "):""));
if(DUMP){ console.log("── PIN（贴进 PIN."+win+"）──");
  console.log(JSON.stringify(obsPin,null,0)); }
const jp=arg("--json",""); if(jp){ const ev=[];
  for(const h of stationHits) ev.push(Object.assign({t:"S"},h));
  for(const p of pokeLog) ev.push(Object.assign({t:"P"},p));
  for(const t of tblReads) ev.push(Object.assign({t:"T"},t));
  for(const k of Object.keys(BRK).sort()) if(BRK[k]) ev.push({t:"B",route:k,kind:BRK[k].kind,ph:BRK[k].ph,exec:BRK[k].exec,rds:BRK[k].rds});
  fs.writeFileSync(jp,ev.map((e)=>JSON.stringify(e)).join("\n")+"\n"); }
process.exit(bad.length?1:0);
