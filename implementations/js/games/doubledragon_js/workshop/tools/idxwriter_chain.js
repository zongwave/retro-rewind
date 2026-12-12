"use strict";
/* P5b42 `$0422`／`$0423` 上游归属（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不连 Game::tick()、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未动）。
 *
 * P5b41 把记录流讲到了「记录由 `$0422`／`$0423` 两级索引选出，本带恒 0/0」，但只给了静态名册
 * （`$0422` 五个已证写站／`$0423` 三个），没有回答**本带到底哪些站执行过、写入的值从哪来**。
 * 本批就是这一问，四条独立证据链（口径逐字沿用 P5b40/P5b41：写手按地址窗口钩，不按基址筛）：
 *   链1 到达名册：`$0422`／`$0423` 窗口每一笔总线写反解出写手指令，并判它是否属已证 8 站
 *   链2 值侧来源模型：每个已证站配一个静态来源模型（清零／链式推进／表装载），逐笔预测写入值
 *   链3 装载时刻咬合：`record_pair_fetch_92d5` 读 `$0422`／`$0423` 那一刻的值必须等于
 *        带内最近一次写入值，且该字节"最近写入→读"之间零改写
 *   链4 与 P5b41 对账：装载例数、`$0422`／`$0423` 值域、装载后写入数三项
 *
 * ★刻意不宣称的：不证 `$0422`／`$0423` 在玩法上是什么；不把"三个已证站全是清零"外推成
 *   「`$0423` 只会是 0」——线性反汇编另见 10 处落在未证区间的写形态，本批只用"unknown 写手必须 0"
 *   把**本带**的到达情况钉住，未证区间的站若真执行会立刻计入 unknown。
 *
 * 用法: node tools/idxwriter_chain.js [--tape tape_play1] [--frames 6000] [--json /tmp/x.jsonl]
 *   变异开关（只给电池用）：--mv-tbl1（链式推进表基址 +1）--mv-imm1（清零模型预测改成 1）
 *   --mv-tyoff（表装载模型 Y +1）--mv-first（装载时刻取首次写入而非最近）
 *   --mv-dropstation（把 ph$1880e 判成未登记站）--mv-class（分类标签打偏）
 *   --mv-nowit（值侧见证计数不推进）--mv-nounk（未登记站检测恒假）--mv-nounres（unres 检测摘掉）
 *   --mv-fillsig（同调用循环周期门打偏）--mv-fillpred（填充命中笔数预测 +1）
 *   --mv-scan1（写手反解只回看 1 条指令）--mv-label（分类标签后缀打偏）  */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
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
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const haddr=(a)=>"$"+(a&0xffff).toString(16).padStart(4,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const romByte=(log)=>{ const ph=cpu.physOf(log&0xffff);
  if(ph<0) return null; const cc=ours.bus.codeConst;
  if(cc&&cc[ph]>=0) return cc[ph]&0xff; return ph<SS.P.length?(SS.P[ph]&0xff):null; };
/* ── 已证 8 站＋静态来源模型（每条都在启动时自检反汇编字节）──────────────────── */
const A0422=0x0422, A0423=0x0423;
const CHAIN_TBL=0x959e, TBL_Y=0x94e4;
const SRC={
  0x1ed63:{addr:A0422,kind:"imm0", lda:0x1ed5a, why:"main_init_ed0d  lda #$0 后只跟 sta（A 不变）"},
  0x1ee33:{addr:A0422,kind:"imm0", lda:0x1ee31, why:"attract_screen_init_ee28  lda #$0 → sta $0422"},
  0x1880e:{addr:A0423,kind:"imm0", lda:0x1880c, why:"init_svc_8800  lda #$0 → sta $0423"},
  0x18ea9:{addr:A0423,kind:"imm0", lda:0x18ea7, why:"mode4_gate_8e86  lda #$0 → sta $0423"},
  0x1ee38:{addr:A0423,kind:"imm0", lda:0x1ee36, why:"attract_screen_init_ee28  lda #$0 → sta $0423"},
  0x194c8:{addr:A0422,kind:"chain",ldx:0x194c2, why:"stage_advance_94a7  ldx $0422 / lda $959e,X / sta $0422"},
  0x1f2f5:{addr:A0422,kind:"chain",ldx:0x1f2ef, why:"attract_stream_init_f2e9  同形链式推进"},
  0x1f468:{addr:A0422,kind:"tblY",              why:"scene_init_seq_f3df  lda $94e4,Y / sta $0422"}};
/* 通用填充站：不是领域例程，但确实往这两个字节里写 ⇒ 必须登记，否则"到达名册"会漏掉真正的写手 */
const FILL={0x1fd7b:{why:"page4_fill_shift  sta ($4),Y 通用页填充（A 为填充值，地址逐字节递减）"}};
const ST_KEYS=Object.keys(SRC).map((k)=>parseInt(k,10));
const FILL_KEYS=Object.keys(FILL).map((k)=>parseInt(k,10));
{ for(const ip of ST_KEYS){ const d=SS.dec(ip);
    if(!(d&&d.len>0&&d.mn==="sta"&&d.abs===SRC[ip].addr))
      throw new Error("站点自检失败 "+hex5(ip)+" 不是 sta "+hex2(SRC[ip].addr)+"，实为 "+((d&&d.text)||"?"));
    const r=SS.routineAt(ip); if(!r) throw new Error("站点没有例程归属 "+hex5(ip));
    if(SRC[ip].kind==="imm0"){ let p=SRC[ip].lda, seen=[];
      const d0=SS.dec(p);
      if(!(d0&&d0.mn==="lda"&&d0.md==="i"&&d0.bytes==="a9 00"))
        throw new Error("清零模型自检失败 "+hex5(p)+" 不是 lda #$00，实为 "+((d0&&d0.text)||"?"));
      p+=d0.len;
      while(p<ip){ const dd=SS.dec(p); if(!(dd&&dd.len>0)) throw new Error("清零模型路径不可解 "+hex5(p));
        if(dd.mn!=="sta") throw new Error("清零模型路径含改 A 的指令 "+hex5(p)+" "+dd.text);
        seen.push(dd.mn); p+=dd.len; }
      if(p!==ip) throw new Error("清零模型路径没走到站点 "+hex5(p)+"→"+hex5(ip)); }
    if(SRC[ip].kind==="chain"){ const dl=SS.dec(SRC[ip].ldx);
      if(!(dl&&dl.mn==="ldx"&&dl.abs===A0422)) throw new Error("链式站自检失败 "+hex5(SRC[ip].ldx)); } }
  const dg=SS.dec(0x192d7), dh=SS.dec(0x192e6);
  if(!(dg&&dg.mn==="lda"&&dg.abs===A0422)) throw new Error("装载站 $0422 自检失败");
  if(!(dh&&dh.mn==="lda"&&dh.abs===A0423)) throw new Error("装载站 $0423 自检失败"); }
/* ── lap＋指令计数（口径同 P5b41）──────────────────────────────────────────── */
let frame=0, lap=-1, ic=0;
const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oeBase) oeBase(); };
/* ── 链1 写手反解（按地址钩，不按基址筛；口径同 P5b40/P5b41）───────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const IND=new Set(["J","K"]);   /* J=($zp),Y  K=($zp,X) */
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip); let ind=false;
    if(!d||d.len<=0||!d.mn||!WR.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ /* 间接形态：用**当下内存**算有效地址（($4),Y 这类通用填充例程靠它落进本窗口）*/
      const lo=m[d.zp], hi=m[(d.zp+1)&0xff]; const ptr=(lo|(hi<<8))&0xffff;
      ea=d.md==="J" ? ((ptr+y)&0xffff) : ((ptr+x)&0xffff); ind=true; }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,ind:!!ind,
      idx:(d.md==="X"||d.md==="Z")?"X":(d.md==="Y"?"Y":(ind?"IND":""))}; };
  for(let l=1;l<=(MV("--mv-scan1")?1:4);l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
/* 链式推进站的"旧索引"由 ldx 站点给出（lda 不改 X ⇒ 到 sta 时 X 仍是旧值）*/
const lastX={};
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
for(const ip of ST_KEYS) if(SRC[ip].kind==="chain") hook(SRC[ip].ldx,(c,orig)=>{
  const before=m[A0422]; orig(c); lastX[ip]={x:c.x,old:before,f:frame,ic}; });
/* 填充例程每次调用的现场：起始页（sty $5 之前的 Y）＋填充值（pla 之后的 A）＋段数补数（tax 之后的 X）*/
hook(0x1fd70,(c,orig)=>{ callSeq++; curCall={f:frame,ic,seq:callSeq,page:c.y}; orig(c); });
hook(0x1fd77,(c,orig)=>{ if(!curCall||curCall.f!==frame) curCall={f:frame,ic,page:m[5]};
  curCall.a=c.a; curCall.x=c.x;
  /* 段数＝(256−X) mod 256，X=0 ⇒ 256 段；页号从 page 逐段 −1（回绕）⇒ 本窗口应命中的笔数可算 */
  const segs=(256-c.x)&0xff; const pages=segs===0?256:segs; let visits=0;
  for(let k=0;k<pages;k++) if((((curCall.page-k)&0xff))===0x04) visits++;
  curCall.pages=pages;   /* 每段经过页 $04 时命中 Y=0x23／0x22 两笔 */
  curCall.predHits=visits*2+(MV("--mv-fillpred")?1:0);
  lastCallSeq=curCall.seq; fillCalls.push(curCall); curCall=null; orig(c); });
hook(0x1fd7b,(c,orig)=>{ fillExec++; orig(c); });
/* ── 事件与累计计数 ──────────────────────────────────────────────────────── */
const logs=[]; let seq=0;
const writes=[]; const lastW={}; const wCntBy={}; let wTotal=0;
let unres=0, unknown=[], predBad=[], predN=0, predNA=0, pokeN=0;
let fillN=0, fillStep=0, fillFirst=0, fillExec=0;
const fillBad=[], fillOdd=[]; let lastFill=null;
/* 填充例程 ph$1fd6e..$1fd85 的循环结构（idiom doc＋本批反汇编 ph$1fd7b sta ($4),Y／dey／bne，
   段末 dec $5／inx／bne）：每段自高页向低页写满 256 字节，Y 序 0,255,254..1 ⇒
   同调用相邻两笔＝指令间隔 3、地址降 1、值相同。
   ★跨段那一腿（间隔 6、地址降 257、落点低字节恒 0）在本窗口**结构上不可能有样本**
     ——$0422/$0423 同页且低字节非 0 ⇒ 该腿不作判据（挂上去就是恒空腿），只在此说明 */
const fillCalls=[]; let curCall=null, callSeq=0, lastCallSeq=0;
const obsByCall=new Map();
const roster={}; const cls={};
let romWinWrites=0, tblWrites=0;
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=0x8000&&addr<0xa000) romWinWrites++;
  if(addr===CHAIN_TBL||((addr>=TBL_Y)&&addr<TBL_Y+0x20)) tblWrites++;
  if(addr!==A0422&&addr!==A0423) return ow(addr,value);
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null; wTotal++; wCntBy[addr]=(wCntBy[addr]||0)+1;
  const chan=!r?"unres":(r.ind?"indirect":((r.base===addr)?"own":"alias"));
  if(!r) unres++;
  const inRoster=(ip!==null&&ST_KEYS.indexOf(ip)>=0
    &&!(MV("--mv-dropstation")&&ip===0x1880e));
  const inFill=(ip!==null&&FILL_KEYS.indexOf(ip)>=0);
  const ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  /* 链2 值侧来源模型 */
  let pred=null, model=null, srcNote="";
  if(inFill){ model="fill"; pred=cpu.a; srcNote="A="+hex2(cpu.a)+" pre="+hex2(m[addr]); }
  else if(inRoster){ const S=SRC[ip]; model=S.kind;
    if(S.kind==="imm0") pred=MV("--mv-imm1")?1:0;
    else if(S.kind==="chain"){ const L=lastX[ip];
      pred=(L&&L.f===frame)?romByte((CHAIN_TBL+(MV("--mv-tbl1")?1:0)+L.x)&0xffff):null;
      srcNote="prevX="+hex2(L?L.x:255)+" old="+hex2(L?L.old:255); }
    else if(S.kind==="tblY") pred=romByte((TBL_Y+cpu.y+(MV("--mv-tyoff")?1:0))&0xffff);
    if(pred===null||pred===undefined) predNA++; else if(!MV("--mv-nowit")) predN++;
    if(pred!==null&&pred!==undefined&&pred!==value) predBad.push({f:frame,ic,ip:hex5(ip),v:value,pred}); }
  if(inFill){ fillN++;
    if(cpu.a!==value) fillBad.push({f:frame,ic,v:value,a:cpu.a});
    const prev=lastFill;
    if(!prev||prev.seq!==lastCallSeq) fillFirst++;
    else { const dIc=ic-prev.ic; const dA=(prev.addr-addr)&0xffff;
      const IC1=MV("--mv-fillsig")?6:3;                 /* 变异：段内循环周期门打偏 */
      if(dIc===IC1&&dA===1&&(prev.v===value)) fillStep++;
      else fillOdd.push({f:frame,ic,dIc,dA,prev:prev.addr,addr,prevV:prev.v,v:value}); }
    obsByCall.set(lastCallSeq,(obsByCall.get(lastCallSeq)||0)+1);
    lastFill={addr,v:value,ic,seq:lastCallSeq}; }
  if((!inRoster&&!inFill)&&!(MV("--mv-nounk"))) unknown.push({f:frame,ic,pc:hex5(ph),
    ip:ip===null?null:hex5(ip),txt:r?r.txt:"(未反解)",ownR,addr,v:value});
  const e={s:seq++,t:"W",f:frame,lap,ic,addr,pre:m[addr],v:value,chan,
    pc:hex5(ph),ip:ip===null?null:hex5(ip),txt:r?r.txt:"(未反解)",ownR,model,srcNote,
    pred:(pred===undefined?null:pred),predOk:(pred!==null&&pred!==undefined&&pred===value)?1:0};
  e.wseq=wCntBy[addr];            /* 该字节自己的写序号（装载时刻的"间隔"按它算）*/
  writes.push(e); logs.push(e);
  lastW[addr]=e; if(!firstW[addr]) firstW[addr]=e;
  if(ip!==null){ const lab=(model||"未证")+(MV("--mv-label")?"x":"");
    const key=hex5(ip)+" "+e.txt+" @"+(ownR||"?")+" ["+lab+"]";
    bump(roster,key); bump(cls,lab); }
  return ow(addr,value); };
/* ── 链3 装载时刻咬合（record_pair_fetch_92d5 两处 lda）───────────────────── */
const reads=[]; const firstW={};
const rdHook=(ph,addr)=>hook(ph,(c,orig)=>{
  const v=m[addr], lw=lastW[addr];
  const fw=firstW[addr];
  const use=MV("--mv-first")?(fw||lw):lw;
  const gap=use?(wCntBy[addr]-use.wseq):null;
  const e={s:seq++,t:"G",f:frame,lap,ic,addr,v,site:hex5(ph),
    lwF:use?use.f:null,lwIp:use?use.ip:null,lwOwn:use?use.ownR:null,lwV:use?use.v:null,
    gap,eq:(use?use.v===v:false)};
  reads.push(e); logs.push(e);   /* ★G 也进事件流：装载时刻证人必须能脱离 stdout 独立复核 */
  orig(c); });
rdHook(0x192d7,A0422); rdHook(0x192e6,A0423);
/* ── 主循环 ──────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk){ for(const [a,v] of pk){ if(a===A0422||a===A0423){ pokeN++;
        writes.push({s:seq++,t:"W",f,lap:-1,ic,addr:a,pre:m[a],v,chan:"poke",pc:"poke",ip:null,
          txt:"(磁带 poke)",ownR:null,model:null,srcNote:"",pred:null,predOk:0});
        const pe=writes[writes.length-1]; pe.wseq=(wCntBy[a]||0)+1; wCntBy[a]=pe.wseq;
        lastW[a]=pe; if(!firstW[a]) firstW[a]=pe; }
      m[a]=v; } }
  ours.frame(); }
/* ── 判据与报告（stdout 必须确定性）───────────────────────────────────────── */
const A=[]; const OBS=[]; const chk=(id,ok,msg)=>{ A.push({id,ok:!!ok,msg}); };
const full=(N>=60000);
const wBy=(a)=>writes.filter((e)=>e.addr===a);
console.log("== P5b42 `$0422`／`$0423` 上游归属（tape="+TAPE+" 帧 0.."+(N-1)+"）==");
console.log("[挂点自检] 已证 8 站反汇编＋清零模型路径（lda #$00 后只跟 sta）＋链式站 ldx $0422＋装载两站 全部通过");
console.log("[链1] 窗口写入 $0422="+wBy(A0422).length+" 笔／$0423="+wBy(A0423).length+" 笔"
  +"（own/alias/indirect/poke/unres＝"+writes.filter((e)=>e.chan==="own").length+"/"+writes.filter((e)=>e.chan==="alias").length
  +"/"+writes.filter((e)=>e.chan==="indirect").length+"/"+pokeN+"/"+unres
  +"）未登记写手写入="+unknown.length);
console.log("[链1 到达名册] "+Object.keys(roster).length+" 站");
Object.entries(roster).sort((a,b)=>b[1]-a[1]).forEach(([k,v])=>console.log("   "+k+"×"+v));
console.log("[链1 分类] "+JSON.stringify(cls));
console.log("[链3] 装载时刻读＝"+reads.length+" 次");
reads.forEach((e)=>console.log("   "+e.site+" f"+e.f+" "+haddr(e.addr)+"="+hex2(e.v)
  +" 最近写入=f"+e.lwF+" "+e.lwIp+" ["+(e.lwOwn||"?")+"] 值 "+(e.lwV===null?"?":hex2(e.lwV))
  +" 相等="+(e.eq?1:0)+" 该字节写入间隔="+e.gap));
console.log("[链4] 表区间带内总线写：$8000-$9FFF="+romWinWrites+" 笔，链表 $959e／$94e4 邻域="+tblWrites+" 笔");
if(writes.length) console.log("[值域] $0422 写入值="+JSON.stringify([...new Set(wBy(A0422).map((e)=>hex2(e.v)))].sort())
  +" 读取值域="+JSON.stringify([...new Set(reads.filter((e)=>e.addr===A0422).map((e)=>hex2(e.v)))].sort())
  +" 读 $0423="+JSON.stringify([...new Set(reads.filter((e)=>e.addr===A0423).map((e)=>hex2(e.v)))].sort()));
/* C1 每笔写入都反解出写手指令 */
const unresList=writes.filter((e)=>e.chan==="unres");
const badUn=MV("--mv-nounres")?[]:unresList;
chk("C1 窗口每笔总线写都反解得出写手指令",writes.length>0&&badUn.length===0,
  "写入="+writes.length+" unres="+badUn.length
  +(badUn.length?" 前 3 例="+badUn.slice(0,3).map((e)=>"f"+e.f+" "+e.pc+" 写 "+hex2(e.v)).join(" | "):"")
  +(writes.length?"":"　★样本=0 ⇒ 本条是空判据"));
/* C2 每笔写入的写手都落在已证 8 站内 */
chk("C2 每笔写入的写手都属登记写手（已证 8 站＋已登记填充站之外必须 0）",writes.length>0&&unknown.length===0,
  "写入="+writes.length+" 未登记写手写入="+unknown.length
  +(unknown.length?" 前 3 例="+unknown.slice(0,3).map((e)=>"f"+e.f+" "+(e.ip||e.pc)+" "+e.txt
    +" @"+(e.ownR||"?")+" 写 "+haddr(e.addr)+"="+hex2(e.v)).join(" | "):"")
  +"　★这条＝「本带到达情况」，不外推成全 ROM 结论"+(writes.length?"":"　★样本=0 ⇒ 本条是空判据"));
/* C3 值侧来源模型逐笔命中＋见证计数钉住 */
const badCls=MV("--mv-class")?Object.keys(cls).filter((k)=>k!=="未证").slice(0,1):[];
chk("C3 值侧来源模型：每笔写入值==该站模型预测（清零／链式推进／表装载），且见证计数不得空转",
  writes.length>0&&predBad.length===0&&predNA===0&&predN===writes.filter((e)=>e.model&&e.model!=="fill").length&&!badCls.length,
  "写入="+writes.length+" 领域站可判定="+predN+"（另有填充写入="+fillN+"，归 C8 不在此口径） 模型缺位="+predNA+" 预测≠观测="+predBad.length
  +(predBad.length?" 前 3 例="+predBad.slice(0,3).map((e)=>"f"+e.f+" "+e.ip+" 预测"+hex2(e.pred)+" 实写"+hex2(e.v)).join(" | "):"")
  +(badCls.length?" 分类打偏="+badCls.join(","):"")+(writes.length?"":"　★样本=0 ⇒ 本条是空判据"));
/* C4 装载时刻值==带内最近一次写入值，且该字节写入间隔=1（就是紧邻的上一次）*/
const badEq=reads.filter((e)=>!e.eq), badGap=reads.filter((e)=>e.gap!==0);
chk("C4 装载时刻读到的 $0422/$0423 等于带内最近一次写入值，且该字节『最近写入→读』之间零改写",
  reads.length>0&&badEq.length===0&&badGap.length===0,
  "读事件="+reads.length+" 与最近写入不符="+badEq.length+" 间隔≠0="+badGap.length
  +(badEq.length?" 前 3 例="+badEq.slice(0,3).map((e)=>"f"+e.f+" "+haddr(e.addr)+" 读"+hex2(e.v)
    +" 最近写入"+(e.lwV===null?"?":hex2(e.lwV))).join(" | "):"")
  +(reads.length?"":"　★样本=0 ⇒ 本条是空判据"));
/* C5 到达名册整张清单钉住（分类集合＋逐站清单，按帧数分档）*/
const PIN={   /* 首跑留空＝只印 OBS；填好后逐字判等。档位：full=60000 帧／main=6000 帧／smoke=其余（不钉）*/
  full:{ "ph$1880e sta $0423 @init_svc_8800 [imm0]":2,
         "ph$1ed63 sta $0422 @main_init_ed0d [imm0]":1,
         "ph$1ee33 sta $0422 @attract_screen_init_ee28 [imm0]":2,
         "ph$1ee38 sta $0423 @attract_screen_init_ee28 [imm0]":2,
         "ph$1fd7b sta ($4),Y @page4_fill_shift [fill]":2 },
  main:{ "ph$1880e sta $0423 @init_svc_8800 [imm0]":1,
         "ph$1ed63 sta $0422 @main_init_ed0d [imm0]":1,
         "ph$1ee33 sta $0422 @attract_screen_init_ee28 [imm0]":1,
         "ph$1ee38 sta $0423 @attract_screen_init_ee28 [imm0]":1,
         "ph$1fd7b sta ($4),Y @page4_fill_shift [fill]":2 } };
/* 未到达站（登记了但本带零写入）：名册里不出现不等于不存在，必须显式钉住清单 */
const PINNA={ /* 本带未到达的登记站：两条链式推进站＋表装载站＋mode4 清零站 ⇒ 它们的模型腿零样本 */
  full:["ph$18ea9","ph$194c8","ph$1f2f5","ph$1f468"],
  main:["ph$18ea9","ph$194c8","ph$1f2f5","ph$1f468"] };
const win=full?"full":(N>=6000?"main":"smoke");
const rosterKey=Object.entries(roster).sort().map(([k,v])=>k+"×"+v).join("  ");
const pin=(win==="full"?PIN.full:(win==="main"?PIN.main:{}));
if(Object.keys(pin).length===0) OBS.push("C5 OBS：本档（"+win+"）名册未钉＝"+(rosterKey||"（空）"));
else { const want=Object.entries(pin).sort().map(([k,v])=>k+"×"+v).join("  ");
  chk("C5 到达名册整张清单钉住（档位 "+win+"）",rosterKey===want,"本跑="+rosterKey+"\n      钉住="+want); }
const arrived=new Set(Object.keys(roster).map((k)=>k.split(" ")[0]));
const notArrived=ST_KEYS.map((ip)=>hex5(ip)).filter((h)=>!arrived.has(h)).sort();
const pinNA=(win==="full"?PINNA.full:(win==="main"?PINNA.main:null));
if(pinNA===null) OBS.push("C5c OBS：本档（"+win+"）未到达清单未钉＝"+(notArrived.join(",")||"（全到达）"));
else chk("C5c 未到达站清单逐字钉住（登记但未执行的站，不得当成不存在，也不得悄悄换站）",
  notArrived.join(",")===pinNA.join(","),
  "未到达="+notArrived.join(",")+"　钉住="+pinNA.join(",")
  +"　（这些站的模型腿本带零样本 ⇒ C3 对它们只是「没被考验」，不是「已验证」）");
chk("C5b 分类计数与名册自洽（各站分类求和==非 poke 写入笔数，且分类标签只能是三种领域模型／fill／未证）",
  writes.length>0&&Object.values(cls).reduce((a,b)=>a+b,0)===writes.length-pokeN
  &&Object.keys(cls).every((k)=>["imm0","chain","tblY","fill","未证"].indexOf(k)>=0),
  "分类="+JSON.stringify(cls)+" 非 poke 写入="+(writes.length-pokeN)+" 非法标签="
  +Object.keys(cls).filter((k)=>["imm0","chain","tblY","fill","未证"].indexOf(k)<0).join(","));
/* C6 与 P5b41 对账 */
const expL=full?2:1;
const rd22=reads.filter((e)=>e.addr===A0422), rd23=reads.filter((e)=>e.addr===A0423);
chk("C6 与 P5b41 对账：装载时刻 $0422 读事件数与值域、装载后写入数",
  rd22.length===expL&&rd23.length===expL&&rd22.every((e)=>e.v===0)&&rd23.every((e)=>e.v===0),
  "$0422 读="+rd22.length+"（应="+expL+"）值域="+JSON.stringify([...new Set(rd22.map((e)=>e.v))])
  +"　$0423 读="+rd23.length+" 值域="+JSON.stringify([...new Set(rd23.map((e)=>e.v))])
  +"（P5b41 全带＝2 例、值域 [0]；主窗＝1 例）");
/* C7 链式推进站逐例复算（本带可能零样本 ⇒ 明写）*/
const chainW=writes.filter((e)=>e.model==="chain");
if(chainW.length>0) chk("C7 链式推进站逐例复算：写入值==ROM $959e[旧 $0422]",
  chainW.every((e)=>e.predOk===1),
  "链式写入="+chainW.length+" 复算不符="+chainW.filter((e)=>!e.predOk).length
  +" 逐例="+chainW.slice(0,6).map((e)=>"f"+e.f+" "+e.srcNote+"→写"+hex2(e.v)).join(" | "));
else OBS.push("C7 OBS：本带链式推进站零样本 ⇒ 不判等（不得读成『链式推进不存在』）");
/* C8 已登记填充站三条同钉：① 每笔值==当下 A；② 循环签名自洽（首笔＋段内续笔＋跨段笔==总笔数，反常=0）；
   ③ 按每次调用的（起始页,段数）预测本窗口应命中笔数，逐调用求和==观测笔数 */
const fillW22=wBy(A0422).filter((e)=>e.model==="fill").length;
const fillW23=wBy(A0423).filter((e)=>e.model==="fill").length;
const predHits=fillCalls.reduce((a,c)=>a+c.predHits,0);
let obsHits=0; obsByCall.forEach((v)=>{ obsHits+=v; });
const hitBad=fillCalls.filter((c)=>(obsByCall.get(c.seq)||0)!==c.predHits);
const stray=[...obsByCall.keys()].filter((k)=>!fillCalls.some((c)=>c.seq===k));
const fillSigOk=(fillFirst+fillStep+fillOdd.length===fillN);
chk("C8 已登记填充站：逐笔值==当下 A ＋ 同调用循环签名自洽（轮首+轮内续笔+反常==总笔数、反常=0）＋ 逐调用预测命中笔数==观测",
  fillN>0&&fillBad.length===0&&fillOdd.length===0&&fillSigOk&&hitBad.length===0&&!stray.length
  &&obsHits===fillN&&fillExec>=fillN,
  "落窗口="+fillN+" 笔（$0422="+fillW22+"／$0423="+fillW23+"，按调用分组求和="+obsHits
  +"）该 STA 全站执行="+fillExec+" 笔"
  +"｜同调用签名 轮首="+fillFirst+" 轮内续笔(间隔3,地址−1)="+fillStep+" 反常="+fillOdd.length
  +"｜调用="+fillCalls.length+" 预测命中合计="+predHits+" 预测≠观测的调用="+hitBad.length
  +" 无归属调用="+stray.length+" 值≠A="+fillBad.length
  +" 逐调用="+JSON.stringify(fillCalls.map((c)=>"f"+c.f+" 页"+hex2(c.page)+" 段"+c.pages+" A="+hex2(c.a)
    +" 预测"+c.predHits+"/实"+(obsByCall.get(c.seq)||0)))
  +(hitBad.length?" 命中不符="+hitBad.map((c)=>"f"+c.f+" 预测"+c.predHits+" 实"+(obsByCall.get(c.seq)||0)).join(","):"")
  +(stray.length?" 无归属="+stray.join(","):"")
  +(fillBad.length?" 前 3 例="+fillBad.slice(0,3).map((e)=>"f"+e.f+" 写"+hex2(e.v)+" A="+hex2(e.a)).join(" | "):"")
  +(fillOdd.length?" 反常前 3 例="+fillOdd.slice(0,3).map((e)=>"f"+e.f+" dIc="+e.dIc+" 地址−"+e.dA+" "+haddr(e.prev)+"→"+haddr(e.addr)).join(" | "):"")
  +(fillN?"":"　★样本=0 ⇒ 本条是空判据"));
console.log("── 判据 ──");
for(const a of A) console.log("["+a.id+"] "+(a.ok?"PASS":"FAIL")+"　"+a.msg);
for(const o of OBS) console.log("[OBS] "+o);
const bad=A.filter((a)=>!a.ok);
console.log("[总计] "+(A.length-bad.length)+"/"+A.length+" PASS"+(bad.length?"　失败="+bad.map((a)=>a.id).join(" | "):""));
const jp=arg("--json",""); if(jp) fs.writeFileSync(jp,logs.map((e)=>JSON.stringify(e)).join("\n")+"\n");
process.exit(bad.length?1:0);
