"use strict";
/* P5b47 新增静态站的带内执行归属（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不连 Game::tick()、零 Rust 改动、golden／idiom／契约／通道四件一字未动）。
 *
 * P5b46 把 census() 的 F 表补全后，已证对齐名册在 12 个地址净增 51 站，并明写
 * 「名册变宽≠真执行过，51 条新站一条都没做动态归属」。本批对其中 6 个地址的 42 条新站
 * （$000E+1／$0029+9／$002A+12／$00F1+3／$0422+1／$0423+16）逐站回答：
 * 这条指令在本带**到底执行没有**、执行了几次、首帧在哪、写入值是否满足该形态的数值不变式。
 *
 * 四条独立证人，各自立账：
 *   链1 静态自检（与带无关）：42 站清单＝冻结快照 evidence/p5b46_census_snapshot.json 的
 *        new−old 差集在 6 个目标地址上取 inP=1|al=1 的全部条目；逐站 SS.dec 字节＝快照 opcode、
 *        助记符一致、寻址形态在已知表内（能算 ea）。名单不符＝启动即抛。
 *   链2 执行⇄总线恒等：站点钩（cpu.compiled[ph] 包裹，口径＝P5b12 认定的派发观测口径）计一次执行，
 *        总线观察者（bus.write 包裹）按「钩窗口内/外」分账；每站 总线写＝执行次数×形态因子
 *        （写形态 1；RMW 形态 2＝P5b45 实锤的 inc 双笔写）。因子逐带必须恒定。
 *   链3 数值不变式：INC post≡pre+1／DEC post≡pre−1／STA|STX|STY post≡对应寄存器（执行前读数）／
 *        LSR post≡pre>>1 且 C≡pre&1／ROL post≡(pre<<1|Cpre)&0xff／ROR post≡(pre>>1)|(Cpre<<7)。
 *        违例必须 0；违例样本入档。
 *   链4 内核比例证人：fixed_point_mul_dispatch 入口 ph$09e38、d≠0 支 ph$09e40（d=0 在 $9E3F 早返
 *        到不了）、新站 ph$09e91 rol $2a。声明「每次 d≠0 激活内 rol $2a 执行次数＝常数」——
 *        常数**不手写**：由本带读数导出，逐带必须为同一正整数（比值逐带恒等），否则红。
 *   链5 残留归属：目标 6 地址上「钩窗口外」的总线写逐笔回看 4 字节反解写手（口径同 P5b44），
 *        分类为 旧已证对齐名册／未证 spans（inP=0）／动态间址形态／未反解；判据＝未反解必须 0。
 *
 * ★口径五条
 *   ① 站点键一律物理址 ph；快照条目、dec、compiled 钩全走 phys（P5b42 教训：逻辑址相同≠同一物理例程）。
 *   ② 执行计数用 cpu.compiled[ph] 包裹；解释器计数器不作判据（P5b12 口径）。
 *   ③ 钩窗口＝orig(c) 调用期间；RMW 的两笔总线写都发生在窗口内 ⇒ 因子 2，不是重复计数。
 *   ④ 执行 0 次＝本带没走到，是**归属结论**不是失败；样本 0 的判据降 OBS 不占退出码。
 *   ⑤ 链4 的比值常数是**读数导出**，写死它就退化成同义反复（P5b44 --mv-vec30 教训）。
 *
 * ★刻意不宣称的：不证这 42 站在别的带／盘／窗口执行与否；不证 $0423 游标推进的玩法语义
 *   （「inc 执行过」≠「记录游标按此前进」，配对属记录流链 P5b44 范围）；不证 rol $2a 的比值
 *   常数来自循环体结构（那是静态阅读的事，本批只钉比值恒等）；不给任何站做派发／时机结论。
 *
 * 用法: node tools/stexec42_forensics.js [--tape tape_play1] [--frames 400] [--dump-pin]
 *   变异开关（只给电池用；★标〔摘〕的不计入证据）：
 *   --mv-dropexec   站点钩计数不推进（造出链2 恒等失配）
 *   --mv-zerofactor 总线恒等因子恒 1（RMW 站必失配）
 *   --mv-badval     数值不变式恒真〔摘〕（验电池有没有牙用：配套 --mv-sabpost 看真红）
 *   --mv-sabpost    ROL 不变式把进位读成执行后进位（构造真违例）
 *   --mv-nowrite    关掉总线观察者〔摘〕（链2/链5 一起失明，看退出码是否红）
 *   --mv-ratiorewrite 链4 比值写死 8（读数若≠8 红；验「常数不手写」这条腿）
 *   --mv-rolskip    rol$2a 只数奇数次（造出窗口分布多值，验 C4 有牙）
 *   --mv-badlist    声明名册整体挪一字节（验链1 名单腿有牙）
 *   --mv-noresid    残留分类不跑，未反解恒 0〔摘〕*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const N=parseInt(arg("--frames","400"),10);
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
let frame=0;
/* ── 链1 静态：冻结快照 ⇒ 42 站声明名册 ─────────────────────────────────── */
const SNAP=JSON.parse(fs.readFileSync(path.join(W,"evidence/p5b46_census_snapshot.json"),"utf8"));
if(!/已回改/.test(SNAP.state)||SNAP.expect!=="fixed")
  throw new Error("快照不是回改后口径：state="+SNAP.state+" expect="+SNAP.expect);
const TARGETS=["$000E","$0029","$002A","$00F1","$0422","$0423"];
const DECL={"$000E":1,"$0029":9,"$002A":12,"$00F1":3,"$0422":1,"$0423":16};
const aligned=(arr)=>arr.filter((s)=>/\|inP=1\|al=1$/.test(s));
const phOf=(s)=>parseInt(s.slice(3,s.indexOf("|")),16);
const SELFERR=[];
const stations=[], oldAligned=new Map();
for(const a of TARGETS){
  const o=new Set(aligned(SNAP.snapshot.old[a]||[])), n=aligned(SNAP.snapshot.new[a]||[]);
  const add=n.filter((s)=>!o.has(s)).sort((x,y)=>phOf(x)-phOf(y));
  if(add.length!==DECL[a]+(MV("--mv-badlist")&&a==="$0422"?1:0))
    SELFERR.push(a+" 新增站 "+add.length+" 条／声明 "+DECL[a]+" 条");
  for(const s of (MV("--mv-badlist")&&a==="$0422"?add.slice(1):add)){
    const [p5,opTxt,mnTxt,host]=s.split("|"); const ph=phOf(s);
    const d=SS.dec(ph);
    if(!d||d.len<=0) { SELFERR.push(hex5(ph)+" dec 失败"); continue; }
    const got=d.bytes.replace(/\s+/g,"").toLowerCase();
    if(!got.startsWith(opTxt.toLowerCase().replace(/^0x/,"")))
      SELFERR.push(hex5(ph)+" 字节不符 快照="+opTxt+" 实读="+got);
    if(d.mn.toLowerCase()!==mnTxt.toLowerCase().split(" ")[0])
      SELFERR.push(hex5(ph)+" 助记符不符 快照="+mnTxt+" 实读="+d.mn);
    const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
    stations.push({ph,addrKey:a,op:opTxt,mn:d.mn.toLowerCase(),md:d.md,host,rmw:RMW.has(d.mn.toLowerCase()),len:d.len});
  }
  oldAligned.set(a,new Set(aligned(SNAP.snapshot.old[a]||[]).map(phOf)));
}
const eaOf=(st,c)=>{ const d=SS.dec(st.ph);
  if(d.md==="z") return d.zp; if(d.md==="X"||d.md==="Z") return (d.zp+c.x)&0xff;
  if(d.md==="Y") return (d.zp+c.y)&0xff; if(d.md==="a") return d.abs;
  if(d.md==="A") return (d.abs+c.x)&0xffff; if(d.md==="B") return (d.abs+c.y)&0xffff;
  throw new Error("未知寻址形态 "+hex5(st.ph)+" md="+d.md); };
const ADDR={"$000E":0x000E,"$0029":0x0029,"$002A":0x002A,"$00F1":0x00F1,"$0422":0x0422,"$0423":0x0423};
for(const st of stations) st.addr=ADDR[st.addrKey], st.eaOK=true;
if(SELFERR.length) throw new Error("链1 静态自检失败：\n  "+SELFERR.join("\n  "));
/* ── 挂点基础设施（复合挂点，口径同 P5b44）─────────────────────────────── */
const hooksAt={}, installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph))return; installed.add(ph);
  const fns=hooksAt[ph]||[]; let cur=cpu.compiled[ph];
  for(const f of fns){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; };
/* ── 钉值表（口径＝P5b45/46：钉值是给已有读数上锁，不是改判据）───────────
   ★任何 --mv-* 在场 ⇒ C7 自动降 OBS：钉的是基线世界，变异跑不在钉值域内，
     这样电池里每条变异的主证人集合保持精确（伴随红不许混进判读）。 */
const ANYMV=argv.some((a)=>a.startsWith("--mv-"));
const PIN={
  "tape_play1|400":{"exec":{"ph$1e85f":115,"ph$1c9a5":1,"ph$1eb5e":378},"wIn":{"ph$1e85f":230,"ph$1c9a5":2,"ph$1eb5e":756},"first":{"ph$1e85f":20,"ph$1c9a5":7,"ph$1eb5e":22},"k":{"ent":0,"dnz":0,"rol":0,"winHist":{},"orphan":0},"elseByAddr":{"$0423":1,"$0422":2,"$0029":501,"$002a":499,"$000e":115,"$00f1":380}},
  "tape_long|6000":{"exec":{"ph$1e85f":8017,"ph$09e91":7696,"ph$1c9a5":43,"ph$1df15":19413,"ph$1df1e":2157,"ph$1eb5e":1463,"ph$1eb92":106,"ph$1ebf7":4215,"ph$188c2":1,"ph$18b40":1},"wIn":{"ph$1e85f":16034,"ph$09e91":15392,"ph$1c9a5":86,"ph$1df15":38826,"ph$1df1e":4314,"ph$1eb5e":2926,"ph$1eb92":212,"ph$1ebf7":8430,"ph$188c2":2,"ph$18b40":2},"first":{"ph$1e85f":20,"ph$09e91":1788,"ph$1c9a5":7,"ph$1df15":1784,"ph$1df1e":1784,"ph$1eb5e":22,"ph$1eb92":1435,"ph$1ebf7":1785,"ph$188c2":5797,"ph$18b40":5647},"k":{"ent":2042,"dnz":962,"rol":7696,"winHist":{"8":962},"orphan":0},"elseByAddr":{"$0423":3,"$0422":3,"$0029":158687,"$002a":105043,"$000e":3667,"$00f1":3683}},
  "tape_long|60000":{"exec":{"ph$1e85f":62017,"ph$09e91":9216,"ph$1c9a5":43,"ph$1df15":82053,"ph$1df1e":9117,"ph$1eb5e":1463,"ph$1eb92":106,"ph$1ebf7":58215,"ph$188c2":1,"ph$18b40":1},"wIn":{"ph$1e85f":124034,"ph$09e91":18432,"ph$1c9a5":86,"ph$1df15":164106,"ph$1df1e":18234,"ph$1eb5e":2926,"ph$1eb92":212,"ph$1ebf7":116430,"ph$188c2":2,"ph$18b40":2},"first":{"ph$1e85f":20,"ph$09e91":1788,"ph$1c9a5":7,"ph$1df15":1784,"ph$1df1e":1784,"ph$1eb5e":22,"ph$1eb92":1435,"ph$1ebf7":1785,"ph$188c2":5797,"ph$18b40":5647},"k":{"ent":6060,"dnz":1152,"rol":9216,"winHist":{"8":1152},"orphan":0},"elseByAddr":{"$0423":3,"$0422":3,"$0029":884256,"$002a":702292,"$000e":30667,"$00f1":30683}},
  "tape_advance_p1|12000":{"exec":{"ph$1e85f":13013,"ph$09e91":13072,"ph$1c9a5":106,"ph$1df15":30636,"ph$1df1e":3404,"ph$1eb5e":2943,"ph$1eb92":1575,"ph$1ebf7":7193,"ph$194e7":2,"ph$188c2":2,"ph$18b40":1},"wIn":{"ph$1e85f":26026,"ph$09e91":26144,"ph$1c9a5":212,"ph$1df15":61272,"ph$1df1e":6808,"ph$1eb5e":5886,"ph$1eb92":3150,"ph$1ebf7":14386,"ph$194e7":4,"ph$188c2":4,"ph$18b40":2},"first":{"ph$1e85f":20,"ph$09e91":3227,"ph$1c9a5":7,"ph$1df15":3224,"ph$1df1e":3224,"ph$1eb5e":22,"ph$1eb92":1435,"ph$1ebf7":3225,"ph$194e7":4418,"ph$188c2":6417,"ph$18b40":7487},"k":{"ent":3800,"dnz":1634,"rol":13072,"winHist":{"8":1634},"orphan":0},"elseByAddr":{"$0423":7,"$0422":4,"$0029":223281,"$002a":136672,"$000e":7934,"$00f1":7070}},
  "tape_bot9|12000":{"exec":{"ph$1e85f":11712,"ph$09e91":47568,"ph$1c9a5":69,"ph$1df15":85239,"ph$1df1e":9471,"ph$1eb5e":1476,"ph$1eb92":866,"ph$1ebf7":9470,"ph$188c2":1,"ph$1893c":1,"ph$18b40":2},"wIn":{"ph$1e85f":23424,"ph$09e91":95136,"ph$1c9a5":138,"ph$1df15":170478,"ph$1df1e":18942,"ph$1eb5e":2952,"ph$1eb92":1732,"ph$1ebf7":18940,"ph$188c2":2,"ph$1893c":2,"ph$18b40":4},"first":{"ph$1e85f":20,"ph$09e91":2532,"ph$1c9a5":7,"ph$1df15":2529,"ph$1df1e":2529,"ph$1eb5e":22,"ph$1eb92":340,"ph$1ebf7":2530,"ph$188c2":7166,"ph$1893c":7252,"ph$18b40":7034},"k":{"ent":7692,"dnz":5946,"rol":47568,"winHist":{"8":5946},"orphan":0},"elseByAddr":{"$0423":3,"$0422":3,"$0029":539341,"$002a":274666,"$000e":10858,"$00f1":6262}}};

/* ── 采集容器 ───────────────────────────────────────────────────────────── */
const ST=new Map(); // ph -> {exec,wIn,first,samples,invBad,invEx[],trans{}}
for(const st of stations) ST.set(st.ph,{st,exec:0,wIn:0,first:null,samples:[],invBad:0,invEx:[],trans:{}});
let hookDepth=0, hookPh=-1;
const WADDRS=new Set(Object.values(ADDR));
const wElse={}, wElseByAddr={}, residUnres=[], residCls={};
/* ── 链2/3 站点钩 ───────────────────────────────────────────────────────── */
for(const st of stations){
  hookAt(st.ph,(c,orig)=>{
    const r=ST.get(st.ph), pre=m[eaOf(st,c)], cpre=c.status&1;
    hookDepth++; const savedPh=hookPh; hookPh=st.ph;
    orig(c);
    hookPh=savedPh; hookDepth--;
    if(!MV("--mv-dropexec")) r.exec++;
    if(r.first===null) r.first=frame;
    const post=m[eaOf(st,c)];
    const trans=hex2(pre)+"->"+hex2(post);
    if(Object.keys(r.trans).length<64||r.trans[trans]) bump(r.trans,trans);
    else r.trans["*"]=(r.trans["*"]||0)+1;
    if(r.samples.length<3) r.samples.push({f:frame,pre:hex2(pre),post:hex2(post)});
    let bad=false;
    if(st.mn==="inc") bad=post!==((pre+1)&0xff);
    else if(st.mn==="dec") bad=post!==((pre+255)&0xff);
    else if(st.mn==="sta") bad=post!==c.a;
    else if(st.mn==="stx") bad=post!==c.x;
    else if(st.mn==="sty") bad=post!==c.y;
    else if(st.mn==="lsr") bad=post!==(pre>>1)||((c.status&1)!==(pre&1));
    else if(st.mn==="rol"){ const want=MV("--mv-sabpost")?(((pre<<1)&0xff)|(c.status&1)):(((pre<<1)&0xff)|cpre); bad=post!==(want&0xff); }
    else if(st.mn==="ror"){ const want=MV("--mv-sabpost")?((pre>>1)|((c.status&1)<<7)):((pre>>1)|(cpre<<7)); bad=post!==(want&0xff); }
    if(bad&&!MV("--mv-badval")){ r.invBad++; if(r.invEx.length<3) r.invEx.push({f:frame,pre:hex2(pre),post:hex2(post),preC:cpre}); }
  });
}
/* ── 链2 总线观察者／链5 残留反解 ───────────────────────────────────────── */
const BR=new Set(["bne","beq","bpl","bmi","bcc","bcs","bvc","bvs"]);
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip);
    if(!d||d.len<=0||!d.mn||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(d.md==="J"||d.md==="K"){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff];
      const p2=(lo|(hi<<8))&0xffff; ea=d.md==="J"?((p2+y)&0xffff):((p2+x)&0xffff); }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    return {ip,txt:d.text,mn:d.mn}; };
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(WADDRS.has(addr)&&!MV("--mv-nowrite")){
    if(hookDepth>0){ const r=ST.get(hookPh); if(r) r.wIn++; }
    else{ const ph=cpu.physOf(cpu.pc);
      const key=hex4(addr)+"|"+hex5(ph<0?cpu.pc:ph);
      bump(wElse,key); bump(wElseByAddr,hex4(addr));
      const r=MV("--mv-noresid")?{ip:ph,txt:"(未跑分类)"}:resolveAt(ph,addr,cpu.x,cpu.y);
      let cls="(未反解)";
      if(MV("--mv-noresid")) cls="(摘)";
      else if(r){ const inOld=[...oldAligned.values()].some((s)=>s.has(r.ip));
        cls=r.ip===ph?"钩外直写(站点钩在场却未计?)":"回看命中";
        if(inOld) cls="旧已证对齐名册";
        else cls="名册外写手@"+hex5(r.ip)+" "+r.txt; }
      else{ const d=SS.dec(ph); if(d&&/lda|ldx|ldy|jsr|rti|rts|pha|pla|cmp|bit/.test(d.mn||"")) cls="(写时 pc 非写指令=中断/编译边界?)"; }
      if(cls==="(未反解)"){ if(residUnres.length<10) residUnres.push({f:frame,addr:hex4(addr),ph:hex5(ph<0?cpu.pc:ph),
        dec:(()=>{const d=SS.dec(ph<0?cpu.pc:ph);return d?d.text:"?";})()}); }
      bump(residCls,hex4(addr)+" "+cls);
      void BR; }
  }
  return ow(addr,value); };
/* ── 链4 内核比例证人 ───────────────────────────────────────────────────── */
const K_ENT=0x09e38, K_DNZ=0x09e40, K_ROL=0x09e91;
let kEnt=0,kDnz=0,kRol=0,rolInWin=0,rolOrphan=0,winOpen=false,rolSeen=0;
const kWinHist={};
hookAt(K_ENT,(c,orig)=>{ kEnt++;
  if(winOpen){ bump(kWinHist,String(rolInWin)); winOpen=false; }
  orig(c); });
let kWinNo=0;
hookAt(K_DNZ,(c,orig)=>{ kDnz++; winOpen=true; rolInWin=0; kWinNo++; orig(c); });
hookAt(K_ROL,(c,orig)=>{ kRol++; rolSeen++;
  const cnt=MV("--mv-rolskip")?((kWinNo&1)?1:0):1;
  if(winOpen) rolInWin+=cnt; else rolOrphan+=cnt;
  orig(c); });
for(const ph of new Set([...stations.map((s)=>s.ph),K_ENT,K_DNZ,K_ROL])) install(ph);
/* ── 主循环 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
if(winOpen){ bump(kWinHist,String(rolInWin)); winOpen=false; }
/* ── 判据 ───────────────────────────────────────────────────────────────── */
const A2=[];
const chk=(id,ok,msg,empty)=>{ A2.push({id,ok:empty?null:!!ok,msg,empty:!!empty}); };
/* C1 名单/字节自检（装载期已抛过，这里复述规模） */
chk("C1 名册与字节自检",SELFERR.length===0,
  "站="+stations.length+"/42；六地址声明 "+TARGETS.map((a)=>a+"+"+stations.filter((s)=>s.addrKey===a).length).join(" "));
/* C2 执行⇄总线恒等：每站 wIn＝exec×因子 */
const fMul=(st)=>MV("--mv-zerofactor")?1:(st.rmw?2:1);
const c2bad=[]; let c2samples=0;
for(const st of stations){ const r=ST.get(st.ph);
  if(r.exec===0&&r.wIn===0) continue; c2samples++;
  const want=r.exec*fMul(st);
  if(r.wIn!==want) c2bad.push(hex5(st.ph)+" exec="+r.exec+" 因子="+fMul(st)+" 窗口内写="+r.wIn); }
const totExec=stations.reduce((a,st)=>a+ST.get(st.ph).exec,0);
chk("C2 执行⇄总线恒等（钩窗口内）",c2samples>0&&c2bad.length===0,
  "总执行="+totExec+" 有样本站="+c2samples+"/"+stations.length+" 失配站="+c2bad.length
  +(c2bad.length?" ★"+c2bad.slice(0,4).join(" ; "):"")
  +"（因子：写形态 1／RMW 2＝inc 双笔写 P5b45 口径）",c2samples===0);
/* C3 数值不变式 */
const c3bad=[];
for(const st of stations){ const r=ST.get(st.ph); if(r.exec>0&&r.invBad>0)
  c3bad.push(hex5(st.ph)+" "+r.invBad+"/"+r.exec+" "+JSON.stringify(r.invEx[0]||{})); }
chk("C3 数值不变式",c3bad.length===0,
  "违例站="+c3bad.length+(c3bad.length?" ★"+c3bad.slice(0,3).join(" ; "):"")
  +"（INC/DEC/STA/STX/STY/LSR/ROL/ROR 逐形态；LSR 含 C≡pre&1，ROL/ROR 用执行前进位）");
/* C4 内核比值常数（不手写；逐带导出，只判整除与样本存在） */
const winKinds=Object.keys(kWinHist);
const windows=winKinds.reduce((a,k)=>a+kWinHist[k],0);
chk("C4 内核 rol:激活 逐窗口恒等",winKinds.length===1&&Number(winKinds[0])>=1&&rolOrphan===0
    &&(!MV("--mv-ratiorewrite")||Number(winKinds[0])===8),
  "入口="+kEnt+" d≠0激活="+kDnz+"（早返="+(kEnt-kDnz)+"） rol$2a="+kRol
  +" 窗口分布="+srt(kWinHist)+" 窗外孤rol="+rolOrphan
  +(MV("--mv-ratiorewrite")?"〔写死 8〕":"（常数由读数导出，不手写）")
  +(windows===0?"（★空判据＝本带无内核激活）":""),windows===0);
/* C5 残留归属：钩外写的分类账＋未反解必须 0 */
const unres=MV("--mv-noresid")?0:residUnres.length;
chk("C5 钩外写残留全归属",MV("--mv-noresid")?false:unres===0,
  "钩外写合计="+Object.values(wElseByAddr).reduce((a,v)=>a+v,0)+" 分类账="+srt(residCls)
  +" 未反解样本="+residUnres.length+(MV("--mv-noresid")?"〔摘〕":""),
  Object.values(wElseByAddr).reduce((a,v)=>a+v,0)===0);
/* C6 旧名册计数复核（与带无关的名单规模） */
chk("C6 旧已证对齐名册规模",TARGETS.every((a)=>oldAligned.get(a).size>0||a==="$0423"),
  TARGETS.map((a)=>a+" 旧="+oldAligned.get(a).size).join(" "));
/* C7 钉值对拍 */
const pinKey=TAPE+"|"+N;
if(ANYMV) chk("C7 钉值对拍",true,"变异开关在场，跳过钉比对（钉的是基线世界）",true);
else if(!PIN[pinKey]) chk("C7 钉值对拍",true,"未钉带 "+pinKey+"（新带先 --dump-pin 采集再填表）",true);
else{ const got={exec:{},wIn:{},first:{}};   // 钉值只记非零/非 null 项，比较端同规则化简
  for(const st of stations){ const h=hex5(st.ph);
    if(ST.get(st.ph).exec) got.exec[h]=ST.get(st.ph).exec;
    if(ST.get(st.ph).wIn) got.wIn[h]=ST.get(st.ph).wIn;
    if(ST.get(st.ph).first!==null) got.first[h]=ST.get(st.ph).first; }
  got.k={ent:kEnt,dnz:kDnz,rol:kRol,winHist:kWinHist,orphan:rolOrphan};
  got.elseByAddr=wElseByAddr;
  const want=PIN[pinKey];
  const diff=[];
  for(const sec of ["exec","wIn","first","k","elseByAddr"]){
    const a=JSON.stringify(want[sec]),b=JSON.stringify(got[sec]);
    if(a!==b) diff.push(sec+" 钉="+a+" 实="+b); }
  chk("C7 钉值对拍",diff.length===0,"带="+pinKey+" 失配段="+diff.length
    +(diff.length?" ★"+diff.slice(0,2).join(" ; "):"")); }
/* 打印 */
console.log("# stexec42 带="+TAPE+" 帧="+N);
console.log("[S1] 站点归属表（exec／首帧／窗口内总线写／值形态）");
for(const st of stations){ const r=ST.get(st.ph);
  console.log("  "+hex5(st.ph)+" "+st.op+" "+st.mn.padEnd(3)+" "+st.addrKey+" "+st.host+
    " | exec="+r.exec+" first="+(r.first===null?"-":"f"+r.first)+
    " wIn="+r.wIn+"(x"+fMul(st)+")"+
    (r.exec>0?" trans="+srt(r.trans):"")+
    (r.invBad?" ★invBad="+r.invBad:""));
  if(r.samples.length) console.log("      samples="+JSON.stringify(r.samples)); }
console.log("[S2] 钩外写分类："+srt(residCls));
console.log("[S3] 内核：入口="+kEnt+" d≠0="+kDnz+"（早返="+(kEnt-kDnz)+"） rol$2a="+kRol+
  " 窗口分布="+srt(kWinHist)+" 窗外孤rol="+rolOrphan);
console.log("[S4] 判据：");
let fails=0,obs=0;
for(const a of A2){ const tag=a.empty?"[OBS]":(a.ok?"[PASS]":"[FAIL]");
  if(!a.empty&&!a.ok) fails++; if(a.empty) obs++;
  console.log("  "+tag+" "+a.id+" — "+a.msg); }
console.log("[S5] 总计 PASS="+(A2.filter((x)=>!x.empty&&x.ok).length)+" FAIL="+fails+" OBS="+obs+"（OBS 不参与退出码）");
if(arg("--dump-pin",null)!==null){
  const pin={exec:{},wIn:{},first:{}};
  for(const st of stations){ pin.exec[hex5(st.ph)]=ST.get(st.ph).exec;
    pin.wIn[hex5(st.ph)]=ST.get(st.ph).wIn; pin.first[hex5(st.ph)]=ST.get(st.ph).first; }
  pin.k={ent:kEnt,dnz:kDnz,rol:kRol,winHist:kWinHist,orphan:rolOrphan};
  pin.elseByAddr=wElseByAddr;
  console.log("PIN["+TAPE+"|"+N+"]="+JSON.stringify(pin)); }
process.exit(fails?1:0);
