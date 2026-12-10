"use strict";
/* P5c10 使能位下游两站（在场否决 ph$0ad9b ＋ 装载臂 ph$0adc6）实战带采集器
 * （纯取证采集，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom）。
 *
 * 只**记现场、不复算**：机器级对拍与复算在 tools/postgate_grid.js（参照机）里做。
 * 挂点（全部经 tools/selector_static.js 的 dec() 自检助记符，与 disph.js 逐字节一致）：
 *   ph$0ad9b [PE] 在场否决入口：$04/$19/$1A ＋两个 $03CC,X 读点的实际读值（X 由入口槽号给）
 *   ph$0ad73 [PX] 在场否决返回站（jsr $ad9b @ph$0ad70 的返回址）：出口 $04 ＋两腿是否执行（SM1/SM2 直证）
 *   ph$0adae/ph$0adc3 [SM1][SM2] 两条掩码腿的写站（pre/post $04）
 *   ph$0adc6 [SE] 装载臂入口：$05/$19/$1A ＋**零页整页**＋**$0300–$04FF**（$43,X 回绕与 $030F,X
 *          绝对变址都要能原样重放，故落两个窗口而不是落六个读数）＋$0E..$12/$23..$28 pre
 *   ph$0ae00/ph$0ae1d/ph$0ae20 [X1][X2][XR] 首次离开 span 的三种边界（臂1 jsr／臂2 jsr／两臂皆不走 RTS）；
 *          一次调用只记**第一次**离开（离开之后 callee 返回、走第二条臂属于下一段，不在本通道口径内）
 *   中断  interruptSequence 唯一入口 ⇒ [INT]（同 P5b35/P5c9 口径，落在调用窗口内的点**不计入判据**）
 * 纪律：观测一律在 orig(c) 之前取（post 字段单列）；静态清单≠运行清单；零计数先区分采集失效与本带无样本。
 * 用法: node tools/postgate.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/p5c10/pg_advl4.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const win=(lo,n)=>{const o=new Array(n); for(let i=0;i<n;i++) o[i]=m[lo+i]; return o;};
/* ── 挂点表 ─────────────────────────────────────────────────────────────────── */
const SITE={
  0x0ad9b:["lda","PE 在场否决入口（ph$0ad9b lda #$01）"],
  0x0ad73:["jsr","PX 在场否决返回站＝jsr $ad9b @ph$0ad70 的返回址（下一条是 jsr $b210）"],
  0x0adae:["sta","SM1 腿1 写站 $04 &= #$94"],
  0x0adc3:["sta","SM2 腿2 写站 $04 &= #$62"],
  0x0adc6:["ldx","SE 装载臂入口（ph$0adc6 ldx $19）"],
  0x0ae00:["jsr","X1 臂1 离开 span（jsr $ae21）"],
  0x0ae1d:["jsr","X2 臂2 离开 span（jsr $ae21）"],
  0x0ae20:["rts","XR 两臂皆不走 ⇒ 例程 RTS"],
  0x0ad7b:["ldy","SX 装载臂返回站（jsr $adc6 @ph$0ad78 之后，只用于配对自检）"]};
const shells={};
{ for(const k of Object.keys(SITE).map(Number)){ const [want,why]=SITE[k]; const d=SS.dec(k);
    if(!(d&&d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(k)+"（"+why+"）应为 "+want+
      "，实为 "+((d&&d.text)||"?")+"  字节="+[SS.P[k],SS.P[k+1],SS.P[k+2]].map((v)=>hex(v)).join(" "));
    shells[hex5(k)]={want,why,shell:cpu.compiled[k]&&cpu.compiled[k].__idioShell?1:0}; } }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,lap,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:cpu.pc.toString(16),v04:m[0x04],s19:m[0x19],s1a:m[0x1a],
    irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t));
  logs.push(rec); return rec; };
/* 一次调用的「首次离开 span」闩：入口置位、首次离开清零；callee 返回后走第二条臂属于下一段。*/
let openStage=false, openPres=false;
/* ── 在场否决 ph$0ad9b ──────────────────────────────────────────────────────── */
hook(0x0ad9b,(c,orig)=>{ if(inWin(frame)){ openPres=true;
    const s19=m[0x19], s1a=m[0x1a];
    push({s:seq++,t:"PE",f:frame,lap,v04:m[0x04],s19,s1a,
      p19:m[(((0x03cc+s19)&0xffff))],p1a:m[(0x03cc+s1a)&0xffff]},"PE"); }
  orig(c); });
for(const [ph,tag] of [[0x0adae,"SM1"],[0x0adc3,"SM2"]])
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x04], X=c.x;
    orig(c); if(!on) return;
    logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),pre,post:m[0x04],X,s19:m[0x19],s1a:m[0x1a]}); });
hook(0x0ad73,(c,orig)=>{ if(inWin(frame)) push({s:seq++,t:"PX",f:frame,lap,v04:m[0x04],
    s19:m[0x19],s1a:m[0x1a],paired:openPres?1:0},"PX");
  openPres=false; orig(c); });
/* ── 装载臂 ph$0adc6 ────────────────────────────────────────────────────────── */
hook(0x0adc6,(c,orig)=>{ if(inWin(frame)){ openStage=true;
    push({s:seq++,t:"SE",f:frame,lap,v04:m[0x04],v05:m[0x05],s19:m[0x19],s1a:m[0x1a],
      zp:win(0x00,0x100),w3:win(0x0300,0x200),
      pre0e:win(0x0e,5),pre23:win(0x23,6)},"SE"); }
  orig(c); });
const stageExit=(ph,tag)=>hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame)&&openStage;
    if(on) openStage=false;
    if(on) logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),v05:m[0x05],s19:m[0x19],s1a:m[0x1a],
      out0e:win(0x0e,5),out23:win(0x23,6),out11:m[0x11],out12:m[0x12]});
    orig(c); });
stageExit(0x0ae00,"X1"); stageExit(0x0ae1d,"X2"); stageExit(0x0ae20,"XR");
hook(0x0ad7b,(c,orig)=>{ if(inWin(frame)) push({s:seq++,t:"SX",f:frame,lap,v05:m[0x05],
    out0e:win(0x0e,5),out23:win(0x23,6),open:openStage?1:0},"SX"); orig(c); });
/* ── 主循环 ─────────────────────────────────────────────────────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/postgate.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ───────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
L("# P5c10 使能位下游两站 实战带采集  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# 挂钩外壳标记＝"+JSON.stringify(shells));
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
L("  [PE] 在场否决入口＝"+cnt("PE")+"  [PX] 返回站＝"+cnt("PX")+"  [SM1]/[SM2] 腿写站＝"
  +cnt("SM1")+"/"+cnt("SM2")+"  配对（PX.paired=1）＝"+logs.filter((l)=>l.t==="PX"&&l.paired).length);
L("  [SE] 装载臂入口＝"+cnt("SE")+"  [X1]/[X2]/[XR] 首次离开 span＝"+cnt("X1")+"/"+cnt("X2")+"/"+cnt("XR")
  +"  [SX] 返回站＝"+cnt("SX")+"  未闭合调用（SX.open=1）＝"+logs.filter((l)=>l.t==="SX"&&l.open).length);
L("  [INT]＝"+cnt("INT"));
L("");
L("## [Q1] 在场否决：腿执行分布与「双腿互 annihilate」证人");
const pe=logs.filter((l)=>l.t==="PE"), px=logs.filter((l)=>l.t==="PX");
const legs=new Map(); /* 按 PE 序号配 SM1/SM2：用 s 区间 */
const sm=(tag)=>logs.filter((l)=>l.t===tag);
{ const byPE=new Map(); for(const l of pe) byPE.set(l.s,{l1:0,l2:0});
  const pseqs=pe.map((l)=>l.s).sort((a,b)=>a-b);
  const findPE=(s)=>{ let lo=0,hi=pseqs.length-1,res=-1; while(lo<=hi){ const mid=(lo+hi)>>1;
      if(pseqs[mid]<=s){ res=pseqs[mid]; lo=mid+1; } else hi=mid-1; } return res; };
  for(const t of ["SM1","SM2"]) for(const l of sm(t)){ const k=findPE(l.s); if(k>=0) byPE.get(k)[t==="SM1"?"l1":"l2"]++; }
  const hist={}; for(const v of byPE.values()){ const k="legs"+v.l1+v.l2; hist[k]=(hist[k]||0)+1; }
  L("  腿执行次数组合（l1l2）＝"+JSON.stringify(hist));
  const ann=pe.map((l,i)=>({e:l,x:px[i]})).filter((o)=>o.e&&o.x&&o.e.s19<=1&&o.e.s1a<=1
    &&o.e.p19!==0xff&&o.e.p1a!==0xff);
  L("  双腿都适用的入口现场＝"+ann.length+
    " ｜ 其中出口 $04==0 的＝"+ann.filter((o)=>o.x.v04===0).length+
    "（$94&$62==0 ⇒ 两条腿都执行时 $04 必为 0）");
  const side={}; for(const l of pe){ const k="s19="+l.s19+",s1a="+l.s1a; side[k]=(side[k]||0)+1; }
  L("  入口槽对分布＝"+JSON.stringify(side));
  const v04={}; for(const l of pe) v04["0x"+hex(l.v04)]=(v04["0x"+hex(l.v04)]||0)+1;
  L("  入口 $04 分布＝"+JSON.stringify(v04)); }
L("");
L("## [Q2] 装载臂：$05 分布、边界种类与臂选择");
const se=logs.filter((l)=>l.t==="SE");
{ const h5={}; for(const l of se) h5["0x"+hex(l.v05)]=(h5["0x"+hex(l.v05)]||0)+1;
  L("  入口 $05 分布＝"+JSON.stringify(h5)+"（bit1⇒臂1、bit2⇒臂2；本通道只观测**首次**离开）");
  const nxt=new Map(); const sseqs=se.map((l)=>l.s); let j=0;
  const ex=logs.filter((l)=>l.t==="X1"||l.t==="X2"||l.t==="XR").sort((a,b)=>a.s-b.s);
  const kindByV05={};
  for(const e of ex){ while(j<sseqs.length-1&&sseqs[j+1]<e.s) j++;
    const l=se[j]; if(!l||e.s<l.s) continue; const k="v05=0x"+hex(l.v05);
    kindByV05[k]=kindByV05[k]||{}; kindByV05[k][e.t]=(kindByV05[k][e.t]||0)+1; }
  L("  $05 × 首次离开种类＝"+JSON.stringify(kindByV05));
  const slot={}; for(const l of se){ const k="s19="+l.s19+",s1a="+l.s1a; slot[k]=(slot[k]||0)+1; }
  L("  入口槽对分布＝"+JSON.stringify(slot)); }
L("");
L("## [Q3] 中断窗口与调用窗口重叠");
{ const srt=logs.slice().sort((a,b)=>a.s-b.s);
  const spanOf=(a,b)=>{ let inw=false,hit=0; for(const l of srt){ if(l.t===a) inw=true;
      else if(l.t===b) inw=false; else if(inw&&l.t==="INT") hit++; } return hit; };
  L("  PE→PX 窗口内 INT＝"+spanOf("PE","PX")+" ｜ SE→SX 窗口内 INT＝"+spanOf("SE","SX")); }
L("");
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
