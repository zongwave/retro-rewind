"use strict";
/* P5b44 装载触发条件：什么命令序列走到 record_pair_fetch_92d5（纯取证，零规则落地：
 * 不命名 R-MOVE-2、候选派发模型措辞不动、不连 Game::tick()、零 Rust 改动、
 * golden／idiom／契约／通道四件一字未动）。
 *
 * P5b42/P5b43 闭合了 $0422/$0423 的**写入来源**，留下一问：这两个游标是"记录索引"，
 * 那么**谁在什么时候按游标去取记录**——record_pair_fetch_92d5（工作马：X=2*$0422 →
 * $29:$2A=TBL-992D,X；Y=2*$0423 → $2B:$2C=($29),Y:($29),Y+1）被谁调用、调用者当时
 * 手里拿的是哪个命令。四条独立证据链，各自立证人：
 *   链1 静态名册：`jsr $92d5`／`jsr $9039`／`jsr|jmp $8f18` 三类站点＝**对齐扫描**
 *        （只走已证例程 spans、逐条 SS.dec 前进 ⇒ 数据字节不会假命中）＋名册声明逐站比对
 *        ＋两个被调例程体逐字节自检＋$92d5 体内**无分支**＋静态派发向量表名册
 *        （TBL-8F6D 26 项／TBL-8FA5 2 项；op=$80/$81 走 ASL 后进位支 ⇒ X=0/2）
 *   链2 入口归属三重恒等：站点计数 ＝ 入口计数 ＝ 入口按栈上返回址还原出的 JSR 站分组计数；
 *        UNATTRIB 必须 0；每次入口记 cpu.physOf(逻辑 pc) 作 bank 证人
 *        （★P5b42 教训：逻辑址相同≠同一物理例程，$92d5 在 bank6 是 ph$192d5）
 *   链3 站点侧输入 ＋ 指针独立复算：站点执行时刻 X/A/$0422/$0423 快照（按站点聚合值域）；
 *        入口时刻按体内算法**独立复算** TBL-992D 表项、$29:$2A、($29),Y 两字节地址，
 *        再与体内两条 lda ($29),Y 的**实际观测地址**逐次比（复算≠观测才算证人）；
 *        ＋X 进出守恒（体用 txa/pha…pla/tax 保 X）＋$0422/$0423 写入史
 *   链4 派发层配对：script_cmd_dispatch_8f18 每次"激活"（入口→ph$18f6c 伪返回）钉住
 *        ①caller 返回址落在 17 个静态站点中哪一个（命令从哪条路径来）
 *        ②op=($2B),0→$0424 的读数（命令是什么）③该激活内嵌套几次装载
 *        ④jmpi 落点 ph 是否＝表值预测 ⑤尾跳 cmd_pack_spawn_8fa9 的接管记档
 *
 * ★口径四条
 *   ① `cpu.pc` 是**逻辑** PC，`cpu.compiled[]`／`SS.dec()`／`SS.P[]` 走**物理**址；
 *      比对一律显式换算，span 归属只认 phys。
 *   ② 站点 JSR 执行＝入口被执行，两者必须相等；入口多出来 ⇒ 名册外调用形态
 *      （jmp（$xx）／伪返回跳板等），UNATTRIB 就是这条证人。
 *   ③ span 归属会骗人：站点字节落在哪个例程 span ≠ 调用它的宿主语义，只报名册名。
 *   ④ `SS.dec(ph).text` 尾部会带后续字节的假操作数 ⇒ 一切字节判据只看 `.bytes`。
 *
 * ★刻意不宣称的：不证"命令→handler"的玩法语义（只钉 op 读数与落点）；不证别的带／盘／窗口
 *   （一条带里没出现的站点只说明"本带没走到"）；不证取回的记录指针被下游怎样使用
 *   （那是记录流链 P5b38/P5b40 的事）；链4 的"激活"是按 ph 配对的控制流区间，
 *   不是程序自己声明的作用域。
 *
 * 用法: node tools/loadtrigger_chain.js [--tape tape_play1] [--frames 6000] [--json f.jsonl] [--dump-pin]
 *   变异开关（只给电池用；★标〔摘〕的按 P5b42 规矩**不计入证据**）：
 *   --mv-entryret 入口返回址低字节 +1（造出入口归属漏配）
 *   --mv-ptrplus 指针复算把表项低字节 +1（造出"复算≠观测"）
 *   --mv-unalign 对齐扫描改成逐字节扫描（防线：数据字节假命中）
 *        ★实跑校准：本 ROM 的扫描域内没有任何字节序列被反汇编成指向这三个目标的
 *          jsr/jmp ⇒ 这一档与基线逐字节相同＝构造性空变异，只登记不计数
 *          （"对齐扫描"这条防线在本批没有证人，别把它写成已验证的性质）
 *   --mv-textbyte 站点字节自检改看 dec().text（验口径④有牙）
 *   --mv-actclose 派发激活在 op 读取处就闭合（造出错配与未闭合）
 *   --mv-nosite 装载站点计数不推进（造出三重恒等失配）
 *   --mv-nobank 关掉入口 bank 证人〔摘〕
 *   --mv-nosta X 守恒判据恒真〔摘〕
 *   --mv-nowrite 关掉 $0422/$0423 写入史采集〔摘〕
 *   --mv-wronly 写手反解只认 sta（造出 unres）
 *   --mv-nohandler 关掉 jmpi 落点比对〔摘〕
 *   --mv-noclosure 关掉"无激活的伪返回"证人〔摘〕
 *   --mv-badvec 向量表名册只数低表首项（造出名册数不符）
 *   --mv-stackpeer 栈槽同伴证人把激活入口槽位读数的低字节 +1（造出装载落在激活外的假警）
 *   --mv-badbody 把体自检里 ph$192eb 的期望字节写成 b929（造出体自检红）
 *   --mv-skipbody 抽掉体自检里的一条（验自检条数这条腿有牙）
 *   --mv-siteoff 静态声明名册整体挪一字节（验"名册声明"这条腿有牙）
 *   --mv-vec30 派发低表项数 26 改 30（造出向量表名册数不符）
 *   --mv-nocoincide 不跳过与例程入口同址的站点（验"一址一挂点"自检有牙）*/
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
const srt=(o)=>JSON.stringify(Object.keys(o).sort().reduce((k,v)=>{k[v]=o[v];return k;},{}));
const AD={a422:0x0422,a423:0x0423,a424:0x0424,p29:0x29,p2b:0x2b};
const P_FETCH=0x192d5, P_INIT=0x19039, P_DISP=0x18f18;
const BR=new Set(["bne","beq","bpl","bmi","bcc","bcs","bvc","bvs"]);
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const WRDYN=MV("--mv-wronly")?new Set(["sta"]):WR;
const BANK6OFF=0x10000;                 /* bank6：phys = log + 0x10000（本批表/例程全在 bank6）*/
const p6=(log)=>BANK6OFF+(log&0xffff);
const hostOf=(ph)=>{ if(ph<0||ph>=SS.P.length) return "(界外)";
  const r=SS.routineAt(ph); return r?r.name:"(span外)"; };
/* ── 链1 静态名册 ─────────────────────────────────────────────────────────── */
function scanSites(target){ const out=[];
  for(const r of SS.routines){ for(const [lo,hi] of r.spans){ let p=lo;
      while(p<hi){ const d=SS.dec(p); if(!d||d.len<=0){ p++; continue; }
        if((d.mn==="jsr"||d.mn==="jmp")&&d.abs===target)
          out.push({ph:p,spanOwner:r.name,mn:d.mn,bytes:d.bytes.replace(/\s+/g,"").toLowerCase(),len:d.len});
        p+=MV("--mv-unalign")?1:d.len; } } }
  return out.sort((a,b)=>a.ph-b.ph); }
const SITEOFF=MV("--mv-siteoff")?1:0;   /* 声明名册整体挪一字节（验"名册声明"这条腿有牙）*/
const DECL={ "92d5":{target:0x92d5,sites:[0x188f0,0x188c9,0x18a07,0x18a37,0x18b12,0x18f18].map((v)=>v+SITEOFF),mn:"jsr"},
  "9039":{target:0x9039,sites:[0x18fab,0x190bf,0x1914d],mn:"jsr"},
  "8f18":{target:0x8f18,sites:[0x18817,0x188c5,0x188ec,0x1893f,0x189f3,0x18b43,0x18bb8,0x18bc4,
    0x18be2,0x18c06,0x18c3c,0x18ce0,0x18e82,0x192cb,0x196bf,0x19740,0x1990c],mn:"any"} };
const SELFERR=[];
const SC={};
for(const k of Object.keys(DECL)){ const d=SS.dec(0)|0; void d;
  const scanned=scanSites(DECL[k].target); SC[k]=scanned;
  const got=scanned.map((s)=>s.ph), want=DECL[k].sites.slice().sort((x,y)=>x-y);
  if(got.length!==want.length||got.some((v,i)=>v!==want[i]))
    SELFERR.push("名册不符 "+k+" 静态="+got.map(hex5).join(",")+" 声明="+want.map(hex5).join(","));
  const lo=DECL[k].target&0xff, hi=(DECL[k].target>>8)&0xff;
  for(const s of scanned){ const wantBytes=(s.mn==="jsr"?"20":"4c")+lo.toString(16).padStart(2,"0")+hi.toString(16).padStart(2,"0");
    if(s.bytes!==wantBytes) SELFERR.push("站点字节不符 "+k+" "+hex5(s.ph)+" 实际="+s.bytes+" 期望="+wantBytes);
    if(MV("--mv-textbyte")){ const t=SS.dec(s.ph).text.toLowerCase();
      if(t.indexOf(s.mn+" $"+DECL[k].target.toString(16))<0) SELFERR.push("text 判据红 "+hex5(s.ph)+" text="+t); } } }
const BODY={ "92d5":[[0x192d5,"8a"],[0x192d6,"48"],[0x192d7,"ad2204"],[0x192da,"0a"],[0x192db,"aa"],
  [0x192dc,"bd2d99"],[0x192df,"8529"],[0x192e1,"bd2e99"],[0x192e4,"852a"],[0x192e6,"ad2304"],
  [0x192e9,"0a"],[0x192ea,"a8"],[0x192eb,"b129"],[0x192ed,"852b"],[0x192ef,"c8"],[0x192f0,"b129"],
  [0x192f2,"852c"],[0x192f4,"68"],[0x192f5,"aa"],[0x192f6,"60"]],
  "9039":[[0x19039,"a00a"],[0x1903b,"a940"],[0x1903d,"8d9804"],[0x19040,"b12b"],[0x19042,"8d9904"],
    [0x19045,"a00b"],[0x19047,"b12b"],[0x19049,"95c1"],[0x1904b,"95c2"],[0x1904d,"60"]] };
const FETCH_BRANCH=[]; let bodyChecked=0, bodyWant=0;
for(const k of Object.keys(BODY)) for(const [ph,wb] of BODY[k]){ bodyWant++;
  if(MV("--mv-skipbody")&&ph===0x192eb) continue;      /* 抽掉一条体自检（验自检条数有牙）*/
  const exp=(MV("--mv-badbody")&&ph===0x192eb)?"b929":wb; /* 把一条期望字节写错 */
  const d=SS.dec(ph);
  const got=d?d.bytes.replace(/\s+/g,"").toLowerCase():"?";
  if(got!==exp) SELFERR.push("体字节不符 "+k+" "+hex5(ph)+" 实际="+got+" 期望="+exp);
  if(d&&BR.has(d.mn)) FETCH_BRANCH.push(k+"@"+hex5(ph)+" "+d.mn);
  bodyChecked++; }
if(bodyChecked!==bodyWant) SELFERR.push("体自检实跑 "+bodyChecked+" 条／声明 "+bodyWant+" 条"
  +"（★声明的逐字节自检必须逐条真跑，抽掉一条就少一条证人）");
if(FETCH_BRANCH.length) SELFERR.push("92d5 体内出现分支："+FETCH_BRANCH.join(","));
/* 派发向量表名册（★首版把低表项数写成 26 是错的：把"$8fa5 起是高表"当成了空隙。
   ROM 实读＝一张连续的 30 槽表 $8f6d…$8fa8：槽 0-$1D，槽 28/29（$8fa5/$8fa7）＝$92c6/$92ce
   正是 ASL 进位支"高表 TBL-8FA5"的两项——同一张表的两个入口，不是两张表；
   首出表槽＝30（op=$1e 读到 $8fa9 的代码首两字节 a2 00 ⇒ 向量 $00a2，与 idiom 现注同）。*/
/* jsr $9039 的站落在哪些例程 span 内（★用 span 覆盖集，不用 routineAt 的"归属名"——
   本批实测 span 边界会把站点算到邻例程头上，见 ph$188c5 的 skip_tramp/rec_eq4 分歧）*/
const SPAN9039=new Set();
for(const st of SC["9039"]){ const r=SS.routineAt(st.ph); if(!r) continue;
  for(const [lo,hi] of r.spans) for(let p=lo;p<hi;p++) SPAN9039.add(p); }
/* 项数是**声明**，扫描必须与声明逐项相等（同站点名册那条腿）：
   低表 30 槽＝$8f6d…$8fa8（op 0x00–0x1D）；"高表"只是同一张表尾两槽 $8fa5/$8fa7，
   由 ASL(op) 的进位支进入（op=$80/$81 ⇒ X=0/2）。*/
const VECDECL={"8F6D":30,"8FA5":2};
const TBLDEF=[["8F6D",p6(0x8f6d),VECDECL["8F6D"]],["8FA5",p6(0x8fa5),VECDECL["8FA5"]]];
const VEC=[];
for(const [nm,base,cnt] of TBLDEF){ const c=MV("--mv-badvec")?1:(MV("--mv-vec30")&&nm==="8F6D"?30:cnt);
  if(c!==cnt) SELFERR.push("向量表 "+nm+" 扫描 "+c+" 项／声明 "+cnt+" 项");
  for(let i=0;i<c;i++){ const lo=SS.P[base+2*i]&0xff, hi=SS.P[base+2*i+1]&0xff;
    const log=(lo|(hi<<8))&0xffff, ph=p6(log);
    VEC.push({tbl:nm,idx:i,slot:(nm==="8F6D"?("op="+hex2(i)):"op="+hex2(0x80+i)),
      log:hex4(log),ph:hex5(ph),host:hostOf(ph),
      hasSite9039:SPAN9039.has(ph)}); } }
const VEC9039=VEC.filter((m)=>m.hasSite9039).map((m)=>m.tbl+"#"+m.idx+"→"+m.ph+"@"+m.host);
/* ── 挂点基础设施 ─────────────────────────────────────────────────────────── */
/* 复合挂点：同一物理址可挂多个观察者（后注册的成为最外层 ⇒ 计数类先跑）。
   ★本批实锤：jsr $92d5 的站点 ph$18f18 **同时**是 script_cmd_dispatch_8f18 的入口
     ——第一版"一个物理址只许一个挂点"的自检被这条真实重叠撞出（这正是它该有的作用）。*/
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
const hooksAt={}, coHooks=[], installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); if(coHooks.indexOf(ph)<0) coHooks.push(ph); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  const fns=hooksAt[ph]||[]; let cur=cpu.compiled[ph];
  if(!cur) throw new Error("挂点没有编译壳 "+hex5(ph));
  for(const fn of fns){ const nxt=cur; cur=(c)=>{ fn(c,nxt); }; }
  cpu.compiled[ph]=cur; };
let frame=0, ic=0; const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
function romByte(log){ const ph=cpu.physOf(log&0xffff); if(ph<0) return null;
  const cc=bus.codeConst; if(cc&&cc[ph]>=0) return cc[ph]&0xff; return ph<SS.P.length?(SS.P[ph]&0xff):null; }
/* 栈上第 k 个返回址（k＝0 取栈顶）。
 * ★本批踩出来的三条判读口径（首版全踩了一遍，见 §勘正）：
 * ① 本机的字节序（探针 ph$192d5 现场实测，非推断）：cpu.sp 报 0xf7 时
 *    sp+1=返回址低字节、sp+2=返回址高字节（sp+0 是 JSR 之前压的字节）
 *    ⇒ 第 k 层：低字节在 sp+1+2k，高字节在 sp+2+2k。
 *    首版写成 rl@m[sp+2]/rh@m[sp+3]（整体错一字节）⇒ sk.log 全是 $4888/$918b 一类的垃圾，
 *    而"caller 命中名册"这条腿因此整条失效（36/36 未归属）——判据红得正确，错在工具。
 * ② JSR 压的是"JSR+2"（本机口径）⇒ **JSR 指令自身的物理址＝physOf(retLog-2)**，
 *    physOf(retLog-1) 只是 jsr 的尾字节。首版拿 retLog-1 去比站点名册，
 *    于是 31+2+3 笔真调用全部读成"名册外"——站点归属必须一律用 log-2。
 * ③ idiom 壳把 ph$18f18 同时登记成 jsr $92d5 的**站点**和 script_cmd_dispatch_8f18 的**入口**
 *    ⇒ 同址双身份；派发例程的第一条指令就是这条 jsr，所以"站点 JSR 执行"＝"派发激活开始"，
 *    两者不是两条事件，是同一件事的两个名字。*/
function stackRet(k){ const sp=cpu.sp;
  const rl=m[0x100|((sp+1+2*k)&0xff)], rh=m[0x100|((sp+2+2*k)&0xff)];
  let log=((rh<<8)|rl)&0xffff;
  if(MV("--mv-entryret")&&k===0) log=(log&0xff00)|(((log&0xff)+1)&0xff);
  return {log, ph:cpu.physOf((log-1)&0xffff), jsrPh:cpu.physOf((log-2)&0xffff)}; }
function retAddr(){ return stackRet(0); }
/* ── 共享状态 ─────────────────────────────────────────────────────────────── */
const siteCnt={}, E=[], OBSLIST=[], unattrib=[], bankWit={}, obsRead=[], xRestore=[];
const actList=[], actStack=[], orphanOp=[], orphanRtr=[], takeover=[], peerBadList=[];
let dispDepth=0;   /* 未闭合的派发层数（只作读数：装载是否发生在派发内部）*/
const lastW={}, wCnt={}, wSite={}, wVals={}, wUnres={};
let seq=0;
/* ── 链4 派发层（先声明，装载入口要往激活上记嵌套）───────────────────────── */
function atDisp(c,orig){ const ra=retAddr(); dispDepth++;
  const sp0=cpu.sp;
  const a={seq:++seq,t:"ACT",f:frame,ic,callerLog:hex4(ra.log),callerLogNum:ra.log&0xffff,
    callerPh:hex5(ra.ph),
    callerSite:hex5(ra.jsrPh),callerOwn:hostOf(ra.jsrPh),
    slotLo:0x100|((sp0+1)&0xff),slotHi:0x100|((sp0+2)&0xff),
    in17:SC["8f18"].some((s)=>s.ph===ra.jsrPh)?1:0,
    a422:hex2(m[AD.a422]),a423:hex2(m[AD.a423]),ptr29pre:hex4(m[AD.p29]|(m[AD.p29+1]<<8)),
    op:null,vec:null,handlerPh:null,handlerOwn:null,vecMatch:null,nest:0,
    fetchSeqs:[],nestInit:0,rt:0,closed:null,tail:null};
  actStack.push(a); actList.push(a); orig(c); }
function atOp(c,orig){ orig(c);
  const a=actStack[actStack.length-1];
  if(!a){ orphanOp.push({f:frame,op:hex2(m[AD.a424])}); return; }
  a.op=hex2(m[AD.a424]);
  if(MV("--mv-actclose")){ a.closed="op侧(变异)"; actStack.pop(); } }
/* ph$18f63 现场：lda #$8f/pha、lda #$6b/pha 压出伪返回 ph$8f6b，再 jmpi $0029。
 * 表址不是 $29:$2A——$29:$2A 装的**就是**表项值（lda TBL,X/sta $29 是搬运）。
 * ⇒ 独立复算只能从 op 重走一遍体内算法：idx=ASL(op)&0xff、进位侧走 TBL-8FA5 否则 TBL-8F6D，
 *   表字节走 romByte（★读 m[] 拿到的是 erased 后的 0xFF）。
 * 三层对照：表项预测 pred ＝ 跳转操作数 zp($29:$2A) ＝ 实际落点 got。*/
function atJmpi(c,orig){ const op=m[AD.a424]&0xff, idx=(op<<1)&0xff, up=(op&0x80)!==0;
  const base=up?0x8fa5:0x8f6d, tbl=(base+idx)&0xffff;
  const lo=romByte(tbl), hi=romByte((tbl+1)&0xffff);
  const pred=(lo===null||hi===null)?null:((lo|(hi<<8))&0xffff);
  const zp=m[AD.p29]|(m[AD.p29+1]<<8);
  const a=actStack[actStack.length-1];
  if(a) a.vec={side:up?"TBL-8FA5":"TBL-8F6D", op:hex2(op), idx:idx>>1, tbl:hex4(tbl),
    pred:pred===null?"无证":hex4(pred), predPh:pred===null?"无证":hex5(p6(pred)),
    zp:hex4(zp), zpMatch:(pred===null?null:(zp===pred?1:0)),
    inRoster:VEC.some((v)=>v.tbl===(up?"8FA5":"8F6D")&&v.idx===(idx>>1))?1:0};
  orig(c);
  const gotLog=cpu.pc&0xffff, gotPh=cpu.physOf(gotLog);
  if(a){ a.handlerPh=hex5(gotPh); a.handlerOwn=hostOf(gotPh); a.vec.got=hex4(gotLog);
    a.vecMatch=(pred===null||MV("--mv-nohandler"))?null:((pred===gotLog&&zp===pred)?1:0); } }
function atRtr(c,orig){ const a=actStack[actStack.length-1];
  if(a){ a.rt++; a.closed=a.closed||"rtr"; a.nestAfter=nestCount(); if(!MV("--mv-actclose")){ actStack.pop(); dispDepth--; } }
  else { dispDepth=0; if(!MV("--mv-noclosure")) orphanRtr.push({f:frame}); }
  orig(c); }
function nestCount(){ return E.filter((e)=>e.t==="F").length; }
function atTail(c,orig){ const a=actStack[actStack.length-1];
  if(a&&a.tail===null){ a.tail="8fa9"; takeover.push({f:frame,act:a.seq,caller:a.callerPh}); }
  orig(c); }
hookAt(P_DISP,atDisp);
hookAt(p6(0x8f45),atOp);
hookAt(p6(0x8f69),atJmpi);
hookAt(p6(0x8f6c),atRtr);
hookAt(p6(0x8fa9),atTail);
/* ── 链2／链3 装载例程入口 ＋ 体内观测 ───────────────────────────────────── */
function atRoutine(ph,log,tag,sites,extra){ return (c,orig)=>{ const ra=retAddr();
    const dExp=dispDepth;
    const isDispSite=(tag==="F")?(ra.jsrPh===P_DISP):false;
    const inR=isDispSite?1:(sites.some((st)=>st.ph===ra.jsrPh)?1:0);
    const e={seq:++seq,t:tag,f:frame,ic,ph:hex5(ph),bank:hex5(cpu.physOf(log)),
      x:c.x&0xff,a:c.a&0xff,retLog:hex4(ra.log),retPh:hex5(ra.ph),retOwn:hostOf(ra.ph),
      jsrPh:hex5(ra.jsrPh),jsrOwn:hostOf(ra.jsrPh),inR,
      shell:isDispSite?1:0,depthExp:dExp};
    if(!inR) unattrib.push({t:tag,f:frame,retLog:hex4(ra.log),jsrPh:hex5(ra.jsrPh),
      own:hostOf(ra.jsrPh)});
    if(!MV("--mv-nobank")) bump(bankWit,tag+"@"+e.bank);
    const act=actStack[actStack.length-1];
    if(extra) extra(c,e,act);
    /* 栈槽同伴证人：本次入口若挂在一个激活上，则**激活入口那一刻快照的返回址槽位**
       （绝对地址，不随后续 push/pop 移动）到此刻必须还写着同一个 callerLog
       ⇒ 证明这条装载真的落在该激活的栈帧里，而不是配对配错了。*/
    if(act){ const lo=m[act.slotLo], hi=m[act.slotHi];
      let plog=((hi<<8)|lo)&0xffff;
      if(MV("--mv-stackpeer")) plog=(plog&0xff00)|(((plog&0xff)+1)&0xff);
      /* ★首版这里写 parseInt(act.callerLog,16)，而 callerLog 带 "$" 前缀 ⇒ 恒 NaN ⇒ 证人恒红。
         读数与判据不得共用一份带前缀的字符串，比较一律用数值字段。*/
      e.peer=(plog&0xffff)===(act.callerLogNum&0xffff)?1:0;
      if(e.peer===0) peerBadList.push({t:tag,f:frame,seq:e.seq,act:act.seq,
        expect:act.callerLog,got:hex4(plog)}); }
    e.inAct=act?1:0;
    if(act&&tag==="F"){ act.nest++; act.fetchSeqs.push(e.seq); }
    if(act&&tag==="I") act.nestInit++;
    if(act&&tag==="F"&&isDispSite) act.nestDisp=(act.nestDisp||0)+1;
    E.push(e); orig(c); }; }
function fExtra(c,e,act){ const a422=m[AD.a422], a423=m[AD.a423];
  e.a422=hex2(a422); e.a423=hex2(a423);
  e.act=act?act.seq:null;
  const tl=(0x992d+((a422<<1)&0xff))&0xffff;
  let lo=SS.P[p6(tl)]&0xff; const hi=SS.P[p6(tl)+1]&0xff;
  if(MV("--mv-ptrplus")) lo=(lo+1)&0xff;
  const ptr=(lo|(hi<<8))&0xffff, y=(a423<<1)&0xff;
  e.tblLog=hex4(tl); e.tblBytes=hex2(lo)+","+hex2(hi);
  e.ptrPred=hex4(ptr); e.yPred=hex2(y);
  e.effPred=hex4((ptr+y)&0xffff); e.effPred1=hex4((ptr+y+1)&0xffff);
  e.w422=lastW[AD.a422]||"(无)"; e.w423=lastW[AD.a423]||"(无)"; }
function iExtra(c,e){ e.ptr2b=hex4(m[AD.p2b]|(m[AD.p2b+1]<<8)); }
hookAt(P_FETCH,atRoutine(P_FETCH,0x92d5,"F",SC["92d5"],fExtra));
hookAt(P_INIT,atRoutine(P_INIT,0x9039,"I",SC["9039"],iExtra));
/* 体内两条 lda ($29),Y 的**实际观测**（复算的对照面）＋出口 X 守恒 */
function obsReadAt(ph,which){ hookAt(ph,(c,orig)=>{ const ptr=m[AD.p29]|(m[AD.p29+1]<<8), y=c.y&0xff;
    const eff=(ptr+y)&0xffff, e=E[E.length-1];
    obsRead.push({t:which,f:frame,seq:(e&&e.t==="F")?e.seq:null,ptr:hex4(ptr),y:hex2(y),
      eff:hex4(eff),ph:hex5(cpu.physOf(eff)),
      rom:(cpu.physOf(eff)>=0?(romByte(eff)===null?"无证":hex2(romByte(eff))):"界外")});
    orig(c); }); }
obsReadAt(p6(0x92eb),"eff0");
obsReadAt(p6(0x92f0),"eff1");
hookAt(p6(0x92f6),(c,orig)=>{ const pre=c.x&0xff; orig(c);
  const e=E[E.length-1]; if(!e||e.t!=="F") return;
  const ok=MV("--mv-nosta")?true:((c.x&0xff)===pre);
  xRestore.push({seq:e.seq,preX:hex2(pre),postX:hex2(c.x&0xff),ok:ok?1:0}); });
/* 站点侧执行时刻的输入快照（站点＝JSR 指令本身；orig 之后 PC 已进被调例程）*/
const COINCIDE={};
for(const s of SC["92d5"]){ const kk=hex5(s.ph);
  if(!MV("--mv-nocoincide")&&(s.ph===P_FETCH||s.ph===P_INIT||s.ph===P_DISP)){ COINCIDE[kk]=s.ph===P_DISP?"disp":"92d5"; continue; }
  hookAt(s.ph,(c,orig)=>{
    if(MV("--mv-nosite")){ orig(c); return; }
    bump(siteCnt,"92d5|"+hex5(s.ph));
    const act=actStack[actStack.length-1];
    E.push({seq:++seq,t:"S92d5",f:frame,ic,site:hex5(s.ph),owner:hostOf(s.ph),x:c.x&0xff,a:c.a&0xff,
      a422:hex2(m[AD.a422]),a423:hex2(m[AD.a423]),act:act?act.seq:null,depthExp:dispDepth});
    orig(c); }); }
for(const s of SC["9039"]){ if(s.ph===P_FETCH||s.ph===P_INIT||s.ph===P_DISP){ COINCIDE[hex5(s.ph)]="init"; continue; }
  hookAt(s.ph,(c,orig)=>{ bump(siteCnt,"9039|"+hex5(s.ph));
    E.push({seq:++seq,t:"S9039",f:frame,ic,site:hex5(s.ph),owner:hostOf(s.ph),x:c.x&0xff,a:c.a&0xff,
      a422:hex2(m[AD.a422]),a423:hex2(m[AD.a423]),act:(actStack[actStack.length-1]||{}).seq||null});
    orig(c); }); }
for(const s of SC["8f18"]){ if(s.ph===P_DISP||s.ph===P_DISP-1){ COINCIDE[hex5(s.ph)]="act"; continue; }
  hookAt(s.ph,(c,orig)=>{ bump(siteCnt,"8f18|"+hex5(s.ph));
    E.push({seq:++seq,t:"S8f18",f:frame,ic,site:hex5(s.ph),owner:hostOf(s.ph),x:c.x&0xff,a:c.a&0xff,
      a422:hex2(m[AD.a422]),a423:hex2(m[AD.a423]),act:(actStack[actStack.length-1]||{}).seq||null});
    orig(c); }); }
for(const ph of coHooks) install(ph);
/* ── 链3 $0422/$0423 写入史（口径同 P5b42：按地址钩＋回看 4 条含间址形态）─── */
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip);
    if(!d||d.len<=0||!d.mn||!WRDYN.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(d.md==="J"||d.md==="K"){ const lo2=m[d.zp], hi2=m[(d.zp+1)&0xff];
      const p2=(lo2|(hi2<<8))&0xffff; ea=d.md==="J"?((p2+y)&0xffff):((p2+x)&0xffff); }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; };
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ if(!MV("--mv-nowrite")&&(addr===AD.a422||addr===AD.a423)){
    const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
    const ip=r?r.ip:ph, key=hex4(addr)+" | "+hex5(ip)+" "+(r?r.txt:"(未反解)")+" @"+hostOf(ip);
    bump(wSite,key); bump(wCnt,hex4(addr));
    (wVals[hex4(addr)]=wVals[hex4(addr)]||{}); bump(wVals[hex4(addr)],hex2(value));
    if(!r) bump(wUnres,hex4(addr));
    lastW[addr]=hex5(ip)+" "+(r?r.txt:"(未反解)"); }
  return ow(addr,value); };
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── 判据 ─────────────────────────────────────────────────────────────────── */
const A2=[];
/* 空判据＝这一带里没有可核样本：判据本身没牙，不许混进 PASS/FAIL
   （否则"这一带没走到"会被读成"已验证"，退出码也会把设计内空带与真失配混在一起）。*/
const chk=(id,ok,msg,empty)=>{ A2.push({id,ok:empty?null:!!ok,msg,empty:!!empty}); };
const entOf=(t)=>E.filter((e)=>e.t===t);
const EF=entOf("F"), EI=entOf("I");
/* ★站点命中与入口计数不是同一个量：jsr $92d5 的 ph$18f18 **同时**是派发例程入口，
   从那里进壳有两条路（外层 jsr $8f18 落穿 ⇒ 栈顶还是外层返回址；站点 JSR 自己执行 ⇒ 没有这条）。
   所以这一站的"命中"＝派发入口侧计数，其余站才是"JSR 执行一次＝入口一次"的直读。*/
const Fdisp=EF.filter((e)=>e.shell===1).length, Fplain=EF.length-Fdisp;
const siteSum2=(k)=>SC[k].reduce((a,s)=>a+(COINCIDE[hex5(s.ph)]===undefined?(siteCnt[k+"|"+hex5(s.ph)]||0):0),0);
const cF=siteSum2("92d5"), cI=siteSum2("9039");
const shellDist=EF.reduce((o,e)=>{const k=(e.shell?"派发口":"普通站")+" depth="+e.depthExp;o[k]=(o[k]||0)+1;return o;},{});
/* ★首版把「depthExp≥1 且非派发口」也算反例，那是把一条未证的假设写进判据：
   handler 内部的普通站点装载本来就应当发生在派发层里。真正的反例只有一种——
   jsr 站就在 ph$18f18（派发入口自身），却没有任何激活在场。*/
const shellBad=EF.filter((e)=>e.shell===1&&(e.depthExp<1||e.inAct!==1)).length;
const peerBad=peerBadList.length;
const entryByJsr=EF.reduce((o,e)=>{o[e.jsrPh]=(o[e.jsrPh]||0)+1;return o;},{});
chk("C1 静态名册＋体自检",SELFERR.length===0,
  "站点 92d5="+SC["92d5"].length+"/9039="+SC["9039"].length+"/8f18="+SC["8f18"].length
  +"；体自检实跑 "+bodyChecked+"/"+bodyWant+" 条；体内分支="+FETCH_BRANCH.length
  +"；向量表 "+VECDECL["8F6D"]+"+"+VECDECL["8FA5"]+" 项（后 2 项与低表槽 28/29 同址）"
  +(SELFERR.length?" ★"+SELFERR.slice(0,3).join(" ; "):""));
chk("C2 装载入口恒等（普通站点侧）",Fplain===cF&&unattrib.filter((u)=>u.t==="F").length===0,
  "非派发口站点合计="+cF+" 非派发口入口="+Fplain+"（入口总="+EF.length+" 派发口="+Fdisp+"）"
  +" 未归属="+unattrib.filter((u)=>u.t==="F").length+(cF===0&&Fplain===0?"（★空判据＝本带无普通站点装载）":""),
  cF===0&&Fplain===0);
chk("C2b 派发口装载＝派发激活",Fdisp===actList.length&&shellBad===0&&peerBad===0
  &&actList.every((a)=>(a.nestDisp||0)===1),
  "派发口入口="+Fdisp+" 派发激活="+actList.length+" 在场性反例="+shellBad
  +" 栈槽同伴证人反例="+peerBad+" 单次激活内派发口装载次数≠1 的激活="
  +actList.filter((a)=>(a.nestDisp||0)!==1).length
  +" 层位读数="+srt(shellDist)+"（★派发例程第一条指令就是 jsr $92d5 ⇒ 一次激活恰好一次派发口装载）"
  +(actList.length===0&&Fdisp===0?"（★空判据＝本带无派发激活）":""),
  actList.length===0&&Fdisp===0);
chk("C3 9039 入口三重恒等",EI.length===cI&&EI.every((e)=>e.inR===1)&&unattrib.filter((u)=>u.t==="I").length===0,
  "站点合计="+cI+" 入口="+EI.length+" 命中="+EI.filter((e)=>e.inR===1).length
  +" 未归属="+unattrib.filter((u)=>u.t==="I").length+(cI===0&&EI.length===0?"（★空判据＝本带无 9039 入口）":""),
  cI===0&&EI.length===0);
const banksF=Object.keys(bankWit).filter((k)=>k.startsWith("F@"));
const banksI=Object.keys(bankWit).filter((k)=>k.startsWith("I@"));
chk("C4 bank 证人单一",banksF.length<=1&&banksI.length<=1,
  "读数="+srt(bankWit)+"（同一逻辑址若落在两个物理 bank ⇒ 这里先红，不许按逻辑址合并例程）");
const bySeq={}; obsRead.forEach((o)=>{ (bySeq[o.seq]=bySeq[o.seq]||[]).push(o); });
let ptrChecked=0, ptrBad=0; const ptrBadEx=[];
for(const e of EF){ const o=bySeq[e.seq]||[]; const o0=o.find((z)=>z.t==="eff0"), o1=o.find((z)=>z.t==="eff1");
  if(!o0||!o1) continue; ptrChecked++;
  if(o0.eff!==e.effPred||o1.eff!==e.effPred1||o0.ptr!==e.ptrPred){ ptrBad++;
    if(ptrBadEx.length<4) ptrBadEx.push({seq:e.seq,复算:e.ptrPred+"/"+e.effPred+"/"+e.effPred1,
      观测:o0.ptr+"/"+o0.eff+"/"+o1.eff}); } }
chk("C5 指针独立复算＝体内观测",ptrChecked>0&&ptrBad===0,
  "可核样例="+ptrChecked+" 失配="+ptrBad+(ptrChecked===0?"（★空判据＝本带零装载）":""),ptrChecked===0);
const xBad=xRestore.filter((r)=>r.ok===0).length;
chk("C6 X 进出守恒",xRestore.length===EF.length&&xBad===0,
  "入口="+EF.length+" 出口登记="+xRestore.length+" 不守恒="+xBad+(EF.length===0?"（★空判据＝本带零装载）":""),
  EF.length===0);
chk("C7 派发激活闭合",actStack.length===0&&orphanOp.length===0&&orphanRtr.length===0,
  "激活="+actList.length+" 未闭合="+actStack.length+" 无激活的 op 读数="+orphanOp.length
  +" 无激活的伪返回="+orphanRtr.length+" 尾跳接管="+takeover.length
  +(actList.length===0?"（★空判据＝本带无派发激活）":""),actList.length===0);
const vecBad=actList.filter((a)=>a.vecMatch===0);
const vecChk=actList.filter((a)=>a.vecMatch!==null).length;
chk("C8 handler 落点＝表值预测",vecBad.length===0,
  "可核激活="+vecChk+" 失配="+vecBad.length+(vecChk===0?"（★空判据＝本带无 jmpi 落点样本）":""),vecChk===0);
chk("C9 $0422/$0423 写手全反解",Object.keys(wUnres).reduce((a,k)=>a+wUnres[k],0)===0,
  "写入笔数="+srt(wCnt)+" 反解不出="+srt(wUnres)+(Object.keys(wCnt).length===0?"（★空判据＝本带零写入）":""),
  Object.keys(wCnt).length===0);
/* ── 读数装配（一切对象遍历先排序 ⇒ stdout 确定性）──────────────────────── */
const g=(o,k,d)=>(o[k]===undefined?d:o[k]);
const op17=E.filter((e)=>e.t==="S8f18").reduce((o,e)=>{o[e.site]=(o[e.site]||0)+1;return o;},{});
const firstBySite={};
for(const e of EF){ const k=e.shell?"派发口 ph$18f18":e.jsrPh; if(firstBySite[k]===undefined) firstBySite[k]=e.f; }
const rd={
  siteCnt:siteCnt,
  fetchE:EF.length, fetchDisp:Fdisp, fetchPlain:Fplain, initE:EI.length, disp17:SC["8f18"].reduce((o,s)=>{o[hex5(s.ph)]=s.ph===P_DISP||s.ph===P_DISP-1?actList.length:g(op17,hex5(s.ph),0);return o;},{}),
  callers:EF.reduce((o,e)=>{const k=(e.shell?"派发口@":"")+e.jsrPh+"@"+e.jsrOwn;o[k]=(o[k]||0)+1;return o;},{}),
  pairs:EF.reduce((o,e)=>{const k=e.a422+"/"+e.a423;o[k]=(o[k]||0)+1;return o;},{}),
  callerPairs:EF.reduce((o,e)=>{const k=(e.shell?"派发口":e.jsrPh)+" "+e.a422+"/"+e.a423;o[k]=(o[k]||0)+1;return o;},{}),
  firstFrames:firstBySite,
  siteVals:(()=>{ const o={};
    for(const e of E.filter((z)=>z.t==="S92d5")){ o[e.site]=o[e.site]||{src:"站点快照",n:0,x:{},a422:{},a423:{},jsrExec:0};
      o[e.site].n++; bump(o[e.site].x,e.x); bump(o[e.site].a422,e.a422); bump(o[e.site].a423,e.a423);
      o[e.site].jsrExec=entryByJsr[e.site]||0; }
    return o; })(),
  initCallers:EI.reduce((o,e)=>{const k=e.retPh+"@"+e.retOwn;o[k]=(o[k]||0)+1;return o;},{}),
  acts:actList.length,
  vecOutside:actList.filter((a)=>a.vec&&a.vec.inRoster===0)
    .reduce((o,a)=>{o[a.vec.side+" op="+a.vec.op+" idx="+a.vec.idx]=(o[a.vec.side+" op="+a.vec.op+" idx="+a.vec.idx]||0)+1;return o;},{}),
  actRows:actList.map((a)=>({f:a.f,caller:a.callerSite+"@"+a.callerOwn,in17:a.in17,op:a.op,
    nest:a.nest,nestInit:a.nestInit,nestDisp:a.nestDisp||0,handler:a.handlerPh+"@"+a.handlerOwn,
    vecMatch:a.vecMatch,vecInRoster:a.vec?a.vec.inRoster:null,closed:a.closed,tail:a.tail})),
  actPair:actList.reduce((o,a)=>{const k=a.callerSite+" op="+(a.op||"未读到")+" → "+(a.handlerPh||"?");
    o[k]=(o[k]||0)+1;return o;},{}),
  writers:wSite, vals:Object.keys(wVals).sort().reduce((o,k)=>{o[k]=wVals[k];return o;},{}),
  vec:VEC.map((v)=>v.tbl+"#"+v.idx+" "+v.slot+" → "+v.log+" "+v.ph+" 宿主="+v.host+(v.hasSite9039?" ⟨9039站宿主⟩":"")),
  vec9039:VEC9039,
  takeover:takeover.length, orphanOp:orphanOp.length, orphanRtr:orphanRtr.length,
  unattrib:unattrib.length, ptrChecked:ptrChecked, ptrBad:ptrBad, shellBad:shellBad, shellDist:shellDist, peerBad:peerBad,
  xBad:xBad, banks:bankWit,
  nestDist:actList.reduce((o,a)=>{o["nest="+(a.nest||0)]=(o["nest="+(a.nest||0)]||0)+1;return o;},{}),
  opDist:actList.reduce((o,a)=>{o["op="+(a.op||"未读到")]=(o["op="+(a.op||"未读到")]||0)+1;return o;},{}),
  writerOfFetch:EF.reduce((o,e)=>{o["422←"+e.w422]=(o["422←"+e.w422]||0)+1;
    o["423←"+e.w423]=(o["423←"+e.w423]||0)+1;return o;},{})};
/* ── 钉值 ─────────────────────────────────────────────────────────────────── */
const PIN={
  /* 由 --dump-pin 产出后逐档填死（工具字节冻结件）：改读数＝改工具字节，必须重录全部档。*/
  "tape_play1|400":{"siteCnt":{},"fetchE":0,"fetchDisp":0,"fetchPlain":0,"initE":0,"disp17":{"ph$18817":0,"ph$188c5":0,"ph$188ec":0,"ph$1893f":0,"ph$189f3":0,"ph$18b43":0,"ph$18bb8":0,"ph$18bc4":0,"ph$18be2":0,"ph$18c06":0,"ph$18c3c":0,"ph$18ce0":0,"ph$18e82":0,"ph$192cb":0,"ph$196bf":0,"ph$19740":0,"ph$1990c":0},"callers":{},"pairs":{},"firstFrames":{},"initCallers":{},"acts":0,"actPair":{},"vecOutside":{},"writers":{"$0423 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1ed63 sta $0422 @main_init_ed0d":1},"vals":{"$0422":{"0x00":2},"$0423":{"0x00":1}},"nestDist":{},"opDist":{},"takeover":0,"orphanOp":0,"orphanRtr":0,"unattrib":0,"ptrChecked":0,"ptrBad":0,"xBad":0,"banks":{},"vec9039":["8F6D#0→ph$18fa9@cmd_pack_spawn_8fa9","8F6D#3→ph$190bd@cmd_boot_chain_90bd","8F6D#9→ph$1914b@cmd_full_spawn_914b"],"writerOfFetch":{},"shellDist":{},"shellBad":0,"peerBad":0,"actRows":[],"callerPairs":{}},
  "tape_long|6000":{"siteCnt":{"8f18|ph$18817":1,"9039|ph$18fab":1,"92d5|ph$18b12":2,"8f18|ph$18b43":1,"8f18|ph$188c5":1,"92d5|ph$188f0":31},"fetchE":36,"fetchDisp":3,"fetchPlain":33,"initE":1,"disp17":{"ph$18817":1,"ph$188c5":1,"ph$188ec":0,"ph$1893f":0,"ph$189f3":0,"ph$18b43":1,"ph$18bb8":0,"ph$18bc4":0,"ph$18be2":0,"ph$18c06":0,"ph$18c3c":0,"ph$18ce0":0,"ph$18e82":0,"ph$192cb":0,"ph$196bf":0,"ph$19740":0,"ph$1990c":0},"callers":{"派发口@ph$18f18@script_cmd_dispatch_8f18":3,"ph$18b12@slot_rec_load_8b12":2,"ph$188f0@script_flag_dispatch_88f0":31},"pairs":{"0x00/0x00":3,"0x00/0x01":1,"0x00/0x02":32},"firstFrames":{"派发口 ph$18f18":1769,"ph$18b12":3243,"ph$188f0":5799},"initCallers":{"ph$18fac@cmd_pack_spawn_8fa9":1},"acts":3,"actPair":{"ph$18817 op=0x00 → ph$18fa9":1,"ph$18b43 op=0x01 → ph$19086":1,"ph$188c5 op=0x07 → ph$190bc":1},"vecOutside":{},"writers":{"$0423 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1ed63 sta $0422 @main_init_ed0d":1,"$0422 | ph$1ee33 sta $0422 @attract_screen_init_ee28":1,"$0423 | ph$1ee38 sta $0423 @attract_screen_init_ee28":1,"$0423 | ph$1880e sta $0423 @init_svc_8800":1,"$0423 | ph$18b40 inc $0423 @stage_slot_svc_8b25":2,"$0423 | ph$188c2 inc $0423 @skip_tramp_88c2":2},"vals":{"$0422":{"0x00":3},"$0423":{"0x00":4,"0x01":2,"0x02":1}},"nestDist":{"nest=1":3},"opDist":{"op=0x00":1,"op=0x01":1,"op=0x07":1},"takeover":1,"orphanOp":0,"orphanRtr":0,"unattrib":0,"ptrChecked":36,"ptrBad":0,"xBad":0,"banks":{"F@ph$192d5":36,"I@ph$19039":1},"vec9039":["8F6D#0→ph$18fa9@cmd_pack_spawn_8fa9","8F6D#3→ph$190bd@cmd_boot_chain_90bd","8F6D#9→ph$1914b@cmd_full_spawn_914b"],"writerOfFetch":{"422←ph$1ee33 sta $0422":36,"423←ph$1880e sta $0423":3,"423←ph$18b40 inc $0423":1,"423←ph$188c2 inc $0423":32},"shellDist":{"派发口 depth=1":3,"普通站 depth=0":33},"shellBad":0,"peerBad":0,"actRows":[{"f":1769,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":5647,"caller":"ph$18b43@stage_slot_svc_8b25","in17":1,"op":"0x01","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$19086@cmd_stage_reset_9086","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":5797,"caller":"ph$188c5@skip_tramp_88c2","in17":1,"op":"0x07","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$190bc@cmd_rts_90bc","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null}],"callerPairs":{"派发口 0x00/0x00":1,"ph$18b12 0x00/0x00":2,"派发口 0x00/0x01":1,"派发口 0x00/0x02":1,"ph$188f0 0x00/0x02":31}},
  "tape_long|60000":{"siteCnt":{"8f18|ph$18817":1,"9039|ph$18fab":1,"92d5|ph$18b12":2,"8f18|ph$18b43":1,"8f18|ph$188c5":1,"92d5|ph$188f0":3511},"fetchE":3516,"fetchDisp":3,"fetchPlain":3513,"initE":1,"disp17":{"ph$18817":1,"ph$188c5":1,"ph$188ec":0,"ph$1893f":0,"ph$189f3":0,"ph$18b43":1,"ph$18bb8":0,"ph$18bc4":0,"ph$18be2":0,"ph$18c06":0,"ph$18c3c":0,"ph$18ce0":0,"ph$18e82":0,"ph$192cb":0,"ph$196bf":0,"ph$19740":0,"ph$1990c":0},"callers":{"派发口@ph$18f18@script_cmd_dispatch_8f18":3,"ph$18b12@slot_rec_load_8b12":2,"ph$188f0@script_flag_dispatch_88f0":3511},"pairs":{"0x00/0x00":3,"0x00/0x01":1,"0x00/0x02":3512},"firstFrames":{"派发口 ph$18f18":1769,"ph$18b12":3243,"ph$188f0":5799},"initCallers":{"ph$18fac@cmd_pack_spawn_8fa9":1},"acts":3,"actPair":{"ph$18817 op=0x00 → ph$18fa9":1,"ph$18b43 op=0x01 → ph$19086":1,"ph$188c5 op=0x07 → ph$190bc":1},"vecOutside":{},"writers":{"$0423 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1ed63 sta $0422 @main_init_ed0d":1,"$0422 | ph$1ee33 sta $0422 @attract_screen_init_ee28":1,"$0423 | ph$1ee38 sta $0423 @attract_screen_init_ee28":1,"$0423 | ph$1880e sta $0423 @init_svc_8800":1,"$0423 | ph$18b40 inc $0423 @stage_slot_svc_8b25":2,"$0423 | ph$188c2 inc $0423 @skip_tramp_88c2":2},"vals":{"$0422":{"0x00":3},"$0423":{"0x00":4,"0x01":2,"0x02":1}},"nestDist":{"nest=1":3},"opDist":{"op=0x00":1,"op=0x01":1,"op=0x07":1},"takeover":1,"orphanOp":0,"orphanRtr":0,"unattrib":0,"ptrChecked":3516,"ptrBad":0,"xBad":0,"banks":{"F@ph$192d5":3516,"I@ph$19039":1},"vec9039":["8F6D#0→ph$18fa9@cmd_pack_spawn_8fa9","8F6D#3→ph$190bd@cmd_boot_chain_90bd","8F6D#9→ph$1914b@cmd_full_spawn_914b"],"writerOfFetch":{"422←ph$1ee33 sta $0422":3516,"423←ph$1880e sta $0423":3,"423←ph$18b40 inc $0423":1,"423←ph$188c2 inc $0423":3512},"shellDist":{"派发口 depth=1":3,"普通站 depth=0":3513},"shellBad":0,"peerBad":0,"actRows":[{"f":1769,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":5647,"caller":"ph$18b43@stage_slot_svc_8b25","in17":1,"op":"0x01","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$19086@cmd_stage_reset_9086","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":5797,"caller":"ph$188c5@skip_tramp_88c2","in17":1,"op":"0x07","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$190bc@cmd_rts_90bc","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null}],"callerPairs":{"派发口 0x00/0x00":1,"ph$18b12 0x00/0x00":2,"派发口 0x00/0x01":1,"派发口 0x00/0x02":1,"ph$188f0 0x00/0x02":3511}},
  "tape_advance_p1|12000":{"siteCnt":{"8f18|ph$18817":4,"9039|ph$18fab":3,"8f18|ph$188c5":2,"9039|ph$1914d":2,"92d5|ph$18a07":6,"92d5|ph$18a37":3,"8f18|ph$18b43":1},"fetchE":16,"fetchDisp":7,"fetchPlain":9,"initE":5,"disp17":{"ph$18817":4,"ph$188c5":2,"ph$188ec":0,"ph$1893f":0,"ph$189f3":0,"ph$18b43":1,"ph$18bb8":0,"ph$18bc4":0,"ph$18be2":0,"ph$18c06":0,"ph$18c3c":0,"ph$18ce0":0,"ph$18e82":0,"ph$192cb":0,"ph$196bf":0,"ph$19740":0,"ph$1990c":0},"callers":{"派发口@ph$18f18@script_cmd_dispatch_8f18":7,"ph$18a07@mode34_89f7":6,"ph$18a37@mode34_89f7":3},"pairs":{"0x00/0x00":2,"0x01/0x00":1,"0x02/0x00":1,"0x02/0x01":1,"0x02/0x02":6,"0x02/0x03":5},"firstFrames":{"派发口 ph$18f18":3209,"ph$18a07":6421,"ph$18a37":6435},"initCallers":{"ph$18fac@cmd_pack_spawn_8fa9":3,"ph$1914e@cmd_full_spawn_914b":2},"acts":7,"actPair":{"ph$18817 op=0x00 → ph$18fa9":3,"ph$18817 op=0x1b → ph$192c0":1,"ph$188c5 op=0x16 → ph$1924c":1,"ph$188c5 op=0x09 → ph$1914b":1,"ph$18b43 op=0x09 → ph$1914b":1},"vecOutside":{},"writers":{"$0423 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1ed63 sta $0422 @main_init_ed0d":1,"$0422 | ph$1ee33 sta $0422 @attract_screen_init_ee28":2,"$0423 | ph$1ee38 sta $0423 @attract_screen_init_ee28":2,"$0423 | ph$1880e sta $0423 @init_svc_8800":4,"$0422 | ph$194e7 inc $0422 @stage_advance_94a7":4,"$0423 | ph$188c2 inc $0423 @skip_tramp_88c2":4,"$0423 | ph$18b40 inc $0423 @stage_slot_svc_8b25":2},"vals":{"$0422":{"0x00":5,"0x01":2,"0x02":1},"$0423":{"0x00":8,"0x01":2,"0x02":2,"0x03":1}},"nestDist":{"nest=1":7},"opDist":{"op=0x00":3,"op=0x1b":1,"op=0x16":1,"op=0x09":2},"takeover":3,"orphanOp":0,"orphanRtr":0,"unattrib":0,"ptrChecked":16,"ptrBad":0,"xBad":0,"banks":{"F@ph$192d5":16,"I@ph$19039":5},"vec9039":["8F6D#0→ph$18fa9@cmd_pack_spawn_8fa9","8F6D#3→ph$190bd@cmd_boot_chain_90bd","8F6D#9→ph$1914b@cmd_full_spawn_914b"],"writerOfFetch":{"422←ph$1ee33 sta $0422":2,"423←ph$1880e sta $0423":4,"422←ph$194e7 inc $0422":14,"423←ph$188c2 inc $0423":7,"423←ph$18b40 inc $0423":5},"shellDist":{"派发口 depth=1":7,"普通站 depth=0":9},"shellBad":0,"peerBad":0,"actRows":[{"f":3209,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":4809,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":6409,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x1b","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$192c0@cmd_flaga5_40_92c0","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":6417,"caller":"ph$188c5@skip_tramp_88c2","in17":1,"op":"0x16","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$1924c@cmd_snd_ind_924c","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":6419,"caller":"ph$188c5@skip_tramp_88c2","in17":1,"op":"0x09","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$1914b@cmd_full_spawn_914b","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":7487,"caller":"ph$18b43@stage_slot_svc_8b25","in17":1,"op":"0x09","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$1914b@cmd_full_spawn_914b","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":11350,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"}],"callerPairs":{"派发口 0x00/0x00":2,"派发口 0x01/0x00":1,"派发口 0x02/0x00":1,"派发口 0x02/0x01":1,"派发口 0x02/0x02":1,"ph$18a07 0x02/0x02":4,"ph$18a37 0x02/0x02":1,"派发口 0x02/0x03":1,"ph$18a07 0x02/0x03":2,"ph$18a37 0x02/0x03":2}},
  "tape_bot9|12000":{"siteCnt":{"8f18|ph$18817":1,"9039|ph$18fab":2,"92d5|ph$18b12":2,"8f18|ph$18b43":2,"8f18|ph$188c5":1,"92d5|ph$188f0":43,"8f18|ph$1893f":1},"fetchE":50,"fetchDisp":5,"fetchPlain":45,"initE":2,"disp17":{"ph$18817":1,"ph$188c5":1,"ph$188ec":0,"ph$1893f":1,"ph$189f3":0,"ph$18b43":2,"ph$18bb8":0,"ph$18bc4":0,"ph$18be2":0,"ph$18c06":0,"ph$18c3c":0,"ph$18ce0":0,"ph$18e82":0,"ph$192cb":0,"ph$196bf":0,"ph$19740":0,"ph$1990c":0},"callers":{"派发口@ph$18f18@script_cmd_dispatch_8f18":5,"ph$18b12@slot_rec_load_8b12":2,"ph$188f0@script_flag_dispatch_88f0":43},"pairs":{"0x00/0x00":2,"0x00/0x01":1,"0x00/0x02":44,"0x00/0x03":2,"0x00/0x04":1},"firstFrames":{"派发口 ph$18f18":2514,"ph$18b12":4246,"ph$188f0":7168},"initCallers":{"ph$18fac@cmd_pack_spawn_8fa9":2},"acts":5,"actPair":{"ph$18817 op=0x00 → ph$18fa9":1,"ph$18b43 op=0x01 → ph$19086":2,"ph$188c5 op=0x07 → ph$190bc":1,"ph$1893f op=0x00 → ph$18fa9":1},"vecOutside":{},"writers":{"$0423 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1fd7b sta ($4),Y @page4_fill_shift":1,"$0422 | ph$1ed63 sta $0422 @main_init_ed0d":1,"$0422 | ph$1ee33 sta $0422 @attract_screen_init_ee28":1,"$0423 | ph$1ee38 sta $0423 @attract_screen_init_ee28":1,"$0423 | ph$1880e sta $0423 @init_svc_8800":1,"$0423 | ph$18b40 inc $0423 @stage_slot_svc_8b25":4,"$0423 | ph$188c2 inc $0423 @skip_tramp_88c2":2,"$0423 | ph$1893c inc $0423 @script_flag_dispatch_88f0":2},"vals":{"$0422":{"0x00":3},"$0423":{"0x00":4,"0x01":2,"0x02":2,"0x03":2,"0x04":1}},"nestDist":{"nest=1":5},"opDist":{"op=0x00":2,"op=0x01":2,"op=0x07":1},"takeover":2,"orphanOp":0,"orphanRtr":0,"unattrib":0,"ptrChecked":50,"ptrBad":0,"xBad":0,"banks":{"F@ph$192d5":50,"I@ph$19039":2},"vec9039":["8F6D#0→ph$18fa9@cmd_pack_spawn_8fa9","8F6D#3→ph$190bd@cmd_boot_chain_90bd","8F6D#9→ph$1914b@cmd_full_spawn_914b"],"writerOfFetch":{"422←ph$1ee33 sta $0422":50,"423←ph$1880e sta $0423":2,"423←ph$18b40 inc $0423":2,"423←ph$188c2 inc $0423":44,"423←ph$1893c inc $0423":2},"shellDist":{"派发口 depth=1":5,"普通站 depth=0":45},"shellBad":0,"peerBad":0,"actRows":[{"f":2514,"caller":"ph$18817@init_svc_8800","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":7034,"caller":"ph$18b43@stage_slot_svc_8b25","in17":1,"op":"0x01","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$19086@cmd_stage_reset_9086","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":7166,"caller":"ph$188c5@skip_tramp_88c2","in17":1,"op":"0x07","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$190bc@cmd_rts_90bc","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null},{"f":7252,"caller":"ph$1893f@script_flag_dispatch_88f0","in17":1,"op":"0x00","nest":1,"nestInit":1,"nestDisp":1,"handler":"ph$18fa9@cmd_pack_spawn_8fa9","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":"8fa9"},{"f":11940,"caller":"ph$18b43@stage_slot_svc_8b25","in17":1,"op":"0x01","nest":1,"nestInit":0,"nestDisp":1,"handler":"ph$19086@cmd_stage_reset_9086","vecMatch":1,"vecInRoster":1,"closed":"rtr","tail":null}],"callerPairs":{"派发口 0x00/0x00":1,"ph$18b12 0x00/0x00":1,"派发口 0x00/0x01":1,"派发口 0x00/0x02":1,"ph$188f0 0x00/0x02":43,"派发口 0x00/0x03":1,"ph$18b12 0x00/0x03":1,"派发口 0x00/0x04":1}},
};
const exactKey=TAPE+"|"+N, thrKey=(N>=60000?"full":(N>=6000?"main":"smoke"));
const pin=PIN[exactKey]!==undefined?PIN[exactKey]:(PIN[thrKey]!==undefined?PIN[thrKey]:null);
const pinned=pin!==null;
const PINKEYS=["siteCnt","fetchE","fetchDisp","fetchPlain","initE","disp17","callers","pairs","firstFrames","initCallers",
  "acts","actPair","vecOutside","writers","vals","nestDist","opDist","takeover","orphanOp","orphanRtr",
  "unattrib","ptrChecked","ptrBad","xBad","banks","vec9039","writerOfFetch","shellDist","shellBad","peerBad","actRows","callerPairs"];
const rdPin=PINKEYS.reduce((o,k)=>{o[k]=rd[k];return o;},{});
const DUMP=MV("--dump-pin");
if(DUMP) console.log("PIN["+exactKey+"]="+JSON.stringify(rdPin));
/* ── 报告 ─────────────────────────────────────────────────────────────────── */
console.log("== P5b44 装载触发条件（tape="+TAPE+" 帧 0.."+(N-1)+" 钉键="+(pinned?(PIN[exactKey]!==undefined?exactKey:thrKey):"未钉")+"）==");
console.log("[链1 静态名册] jsr $92d5="+SC["92d5"].length+" 站／jsr $9039="+SC["9039"].length+" 站／jsr|jmp $8f18="+SC["8f18"].length
  +" 站；record_pair_fetch_92d5 体 "+BODY["92d5"].length+" 条逐字节合＋体内分支 0；cmd_init_9039 体 "+BODY["9039"].length+" 条合");
for(const k of ["92d5","9039"]) for(const s of SC[k]){ const key=hex5(s.ph), coin=COINCIDE[key];
  const hit=coin==="disp"?Fdisp:(coin==="init"?EI.length:g(siteCnt,k+"|"+key,0));
  console.log("   ["+k+"] 站点 "+key+" "+s.bytes+" span归属="+s.spanOwner+" 带内命中="+hit
    +(coin==="disp"?"（该站点同时是派发例程入口 ⇒ 命中取派发侧）":(coin?"（同址入口）":""))
    +(firstBySite[key]!==undefined?" 首中=f"+firstBySite[key]:" 首中=（本带无）")); }
console.log("   [8f18] 派发站点带内命中（17 站，命令从哪条路径进派发）：");
Object.keys(rd.disp17).sort().forEach((k)=>console.log("      "+k+" span归属="+hostOf(parseInt(k.slice(3),16))
  +" 命中="+rd.disp17[k]));
console.log("[链1 向量表] TBL-8F6D 连续 30 槽 op=0x00..0x1d（X=ASL(op) 不进位支）；"
  +"所谓高表 TBL-8FA5 就是这张表的尾两槽 $8fa5/$8fa7（ASL 进位支，op=$80/$81）：");
rd.vec.forEach((v)=>console.log("   "+v));
console.log("   ⟨9039 站宿主⟩＝该向量的 handler span 里含 jsr $9039 站："+(rd.vec9039.join(", ")||"（无）"));
console.log("[链2 入口归属] 装载入口的 JSR 站（jsrPh＝栈上返回址再退一字节＝JSR 指令自身）：");
Object.keys(rd.callers).sort().forEach((k)=>{ const kk=k.indexOf("派发口@")===0?"派发口 ph$18f18":k.split("@")[0];
  console.log("   "+k+" ×"+rd.callers[k]+" 首次="+(rd.firstFrames[kk]!==undefined?("f"+rd.firstFrames[kk]):"?")); });
console.log("[链2b 派发口装载] jsr 站＝ph$18f18 的入口="+Fdisp+"／普通站点侧="+Fplain+"；层位读数="+srt(shellDist)
  +" 在场性反例="+shellBad+" 栈槽同伴证人反例="+peerBad
  +"（★派发例程第一条指令即 jsr $92d5 ⇒ 这一站没有独立的\"站点 JSR 执行\"事件，只有派发侧）");
console.log("[链3 装载输入] 入口时刻 $0422/$0423 读数分布："+srt(rd.pairs));
console.log("[链3 站点侧值域] （站点＝JSR 指令本身；X 由体内 txa/pha 保，出口守恒见 C6）");
Object.keys(rd.siteVals).sort().forEach((k)=>console.log("   "+k+" 站点快照="+rd.siteVals[k].n+" 次（入口按 jsr 站归属="
  +rd.siteVals[k].jsrExec+"）X="+srt(rd.siteVals[k].x)
  +" $0422="+srt(rd.siteVals[k].a422)+" $0423="+srt(rd.siteVals[k].a423)));
console.log("[链3 指针复算] 可核样例="+ptrChecked+"（复算＝入口时刻按体内算法独立算 TBL-992D→$29:$2A→($29),Y；观测＝体内两条 lda ($29),Y 的实际地址）失配="+ptrBad);
EF.slice(0,6).forEach((e)=>console.log("   #"+e.seq+" f"+e.f+" $0422="+e.a422+" $0423="+e.a423
  +" 表@"+e.tblLog+"="+e.tblBytes+" → 复算 ptr="+e.ptrPred+" eff="+e.effPred+"/"+e.effPred1
  +"｜观测 "+JSON.stringify((bySeq[e.seq]||[]).map((o)=>o.eff))
  +" 游标最近写手 422←"+e.w422+" 423←"+e.w423));
console.log("[链3 写手名册] $0422/$0423 写入站点：");
Object.keys(rd.writers).sort().forEach((k)=>console.log("   "+k+" ×"+rd.writers[k]));
console.log("[链3 写手值域] "+srt(rd.vals));
console.log("[链4 派发激活] 共 "+rd.acts+" 次；op 分布="+srt(rd.opDist)+"；单次激活内装载次数分布="+srt(rd.nestDist)
  +"；尾跳接管 8fa9="+rd.takeover+"；无激活 op="+rd.orphanOp+"；无激活伪返回="+rd.orphanRtr);
console.log("[链4 表外 op] （声明＝30 槽 op 0x00..0x1d；落在名册外＝op≥$1e 读到 $8fa9 起的代码字节，登记不判红）："
  +(Object.keys(rd.vecOutside).length?srt(rd.vecOutside):"（本带无）"));
Object.keys(rd.actPair).sort().forEach((k)=>console.log("   "+k+" ×"+rd.actPair[k]));
actList.slice(0,30).forEach((a)=>console.log("   #"+a.seq+" f"+a.f+" caller="+a.callerSite+"("+a.callerOwn
  +",17站内="+(a.in17?"是":"否")+") $0422="+a.a422+" $0423="+a.a423+" op="+a.op
  +" 装载嵌套="+a.nest+" 9039嵌套="+a.nestInit+" 派发嵌套="+(a.nestDisp||0)
  +" 表="+JSON.stringify(a.vec)+" 落点="+(a.handlerPh||"?")+"("+(a.handlerOwn||"?")+")"
  +" 匹配="+a.vecMatch+" 名册内="+(a.vec?(a.vec.inRoster?"是":"★否（表外 op）"):"?")
  +" 闭合="+a.closed+(a.tail?" 尾跳="+a.tail:"")));
console.log("[链4 9039 入口归属] "+(Object.keys(rd.initCallers).length===0?"（本带无 9039 入口）":Object.keys(rd.initCallers).sort().map((k)=>k+" ×"+rd.initCallers[k]).join("　")));
A2.forEach((a)=>console.log((a.empty?"[OBS] ":(a.ok?"[PASS] ":"[FAIL] "))+a.id+"："+a.msg));
if(pinned){ let bad=0; for(const k of PINKEYS){ const a=JSON.stringify(pin[k]), b=JSON.stringify(rdPin[k]);
    if(a!==b){ bad++; console.log("[FAIL] C10 钉值不符 "+k+" 钉="+a+" 实="+b); } }
  console.log((bad?"[FAIL] ":"[PASS] ")+"C10 钉值对拍（键="+(PIN[exactKey]!==undefined?exactKey:thrKey)+"）："+(bad?bad+" 项不符":"全 "+PINKEYS.length+" 项一致"));
  A2.push({id:"C10",ok:bad===0,msg:"",empty:false}); }
else console.log("[OBS] C10 未钉档＝只出读数（键 "+exactKey+" 不在 PIN 表；补充档只出读数，不参与 PASS/FAIL）");
console.log("[总计] "+A2.filter((a)=>a.ok===true).length+"/"+A2.filter((a)=>a.ok!==null).length+" PASS"
  +"（另有 "+A2.filter((a)=>a.empty).length+" 条空判据 OBS＝本带无可核样本，不参与 PASS/FAIL）");
if(arg("--json")){ const jf=arg("--json");
  fs.writeFileSync(jf, E.map((e)=>JSON.stringify(e)).concat(actList.map((a)=>JSON.stringify(Object.assign({t:"ACT"},a))))
    .join("\n")+"\n"); }
process.exit(A2.every((a)=>a.ok!==false)?0:1);
