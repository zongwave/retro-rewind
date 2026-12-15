"use strict";
/* P5b97 现产流（派生自 P5b96 派发决策流）：扫描门读 → 派发站 → 路由标签读 → 向量表落点 → 运动内核 → 象限臂 → 坐标写回件，另加距离单元写事件
 * （纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 区零改动零 stage）
 *
 * 一条问题：把「谁发起一次运动事件」的每一层决策现场落成可入库的通道件原料——
 *   L 扫描门（`$805A LDA $003C,Y`，Y＝槽）      → 该槽这一拍进不进扫描
 *   D 派发站（`$80AD STA $19`，A＝槽）          → 扫描通过后进哪个槽的 handler
 *   R 路由标签（`$80B7 LDA $43,X`）             → 用哪一项向量
 *   J 间接跳（`$80C7 JMP ($0029)`）             → 实际进入的 handler 入口
 *   K 运动内核（`$9E38 LDY $19`）               → 目标槽现场 θ/d
 *   A 象限臂（`$9ECB/$9ED2/$9ED9/$9EE0`）        → 两轴各取加或减
 *   T 坐标写回件（`$9F30/$9F4A/$9F64/$9F7E`）     → 这次内核真正写了几笔坐标
 * 观测通道＝`cpu.compiled[ph]` 执行钩（P5b12 定的运动层派发口径）；钩在指令**执行前**运行，
 * 所有"将要被读到的值"一律在 orig() 之前从内存取，不依赖 orig() 之后的现场（编译块可以很长）。
 * P5b97 距离单元全七槽写事件流：在 P5b96 那条派发决策流上**只加一条 [W] 通道**。
 * ★派生纪律：15 个执行钩、帧号/事件序号/拍号口径、编译钩 install 顺序**一字未动**；
 *   本文件相对 tools/p96_dispatch_stream.js 的全部差异＝
 *     (a) 文件头与 schema 换名（dd2-dist7-stream/v1）；
 *     (b) 新增 bus.write 观察口：落点 ∈ $0316..$031C（距离单元全七槽）→ 推 [W] 行；
 *     (c) meta 增 wRange／sum 增 w 计数与「内核读到的 d ⇄ 同槽最后一笔写」配对小结。
 *   为什么从 p96 派生而不从 p83 派生：p83 的会话钩挂的是 $AE9D 那族 row handler，
 *   对本批无关（P5b83 实战带 879 笔写全部 sess=out）；而本批的判据要问的是
 *   「内核入口读到的 d 是不是同槽最后一笔写进去的值」，这需要 **W 与 K 共用同一条事件序号**，
 *   只有同一条流里才有严格先后（按帧号打平会造出假反例，见证据文 §5 第 1 条）。
 * 零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、implementations/rust/** 零改动、
 *   golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 区零改动零 stage。
 * 用法: node tools/p97_dist7_writes.js --selfcheck
 *       node tools/p97_dist7_writes.js --tape tape_fuzz_long --frames 2600 --out /tmp/p97/A.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── 挂点与字节形态（逐点核字节；漂移即作废）───────────────────────────────── */
const SITE={gate:0x0805a,disp:0x080ad,tagr:0x080b7,veclo:0x080bb,vechi:0x080c0,jmpi:0x080c7,
            ker:0x09e38,arm0:0x09ecb,arm1:0x09ed2,arm2:0x09ed9,arm3:0x09ee0,
            xp:0x09f30,yp:0x09f4a,xm:0x09f64,ym:0x09f7e};
const WANT={
  gate:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
  disp:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===0x19,
  tagr:(d)=>d.mn==="lda"&&d.md==="X"&&d.zp===0x43,
  veclo:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x80ca,
  vechi:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x80cb,
  jmpi:(d)=>d.mn==="jmpi"&&d.md==="a"&&d.abs===0x29,
  ker:(d)=>d.mn==="ldy"&&d.md==="z"&&d.zp===0x19,
  arm0:(d)=>d.mn==="jsr"&&d.abs===0x09f30,
  arm1:(d)=>d.mn==="jsr"&&d.abs===0x09f30,
  arm2:(d)=>d.mn==="jsr"&&d.abs===0x09f64,
  arm3:(d)=>d.mn==="jsr"&&d.abs===0x09f64,
  xp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  yp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089,
  xm:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  ym:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089};
for(const k of Object.keys(SITE)){ const d=SS.dec(SITE[k]);
  if(!d||!WANT[k](d)) throw new Error("挂点 "+k+" "+hex5(SITE[k])+" 字节形态变了，实为 "+
    (d?d.text:"解不动")+"＝ROM 或反汇编表变了，本批读数作废"); }
/* 扫描门三段（`$805A LDA` / `$805D BPL $806A` / `$805F AND #$20` / `$8061 BNE $806A`）
 * 与「门通 ⇒ JSR $80AD」的静态形状：这一段变了，pass 的算法就得重推 ⇒ 自检钉死 */
const gateShape=[(d)=>d.mn==="bpl",(d)=>d.mn==="and"&&d.md==="i"&&d.imm===0x20,(d)=>d.mn==="bne"];
{ let ip=SITE.gate; const dd=SS.dec(ip); if(!dd) throw new Error("扫描门入口解不动"); ip+=dd.len;
  for(const want of gateShape){ const d=SS.dec(ip);
    if(!d||!want(d)) throw new Error("扫描门形状变了：期望 "+hex5(ip)+" 为 "+
      (d?d.text:"解不动")); ip+=d.len; } }
const JSR_AD=(()=>{ const out=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===SITE.disp) out.push(hex5(ip)); } return out; })();
if(JSR_AD.length!==1||JSR_AD[0]!==hex5(0x08065))
  throw new Error("JSR $80AD 的静态 caller 不是唯一 ph$08065："+JSR_AD.join(","));
/* 向量表基址与项数（128 项 × 2B，P5b9/P5b57 口径）：表体逐项目标必须落 ROM 的 $8000-$9FFF 窗口 */
const VTB=0x80ca, VTN=128;
const VEC=[]; for(let i=0;i<VTN;i++) VEC.push(P[VTB+2*i]|(P[VTB+2*i+1]<<8));
if(VEC.some((t)=>t<0x8000||t>0x9fff)) throw new Error("向量表有项落在 $8000-$9FFF 之外＝表基址或表长变了");
/* 签名唯一（全 PRG 线性扫描，禁止逻辑址挂钩）*/
const sigOf=(ip)=>{ const a=[]; for(let i=0;i<8;i++) a.push(P[ip+i]); return a.join(","); };
const DUP=[];
for(const k of Object.keys(SITE)){ const s=sigOf(SITE[k]),hits=[];
  for(let q=0;q<P.length-8;q++) if(sigOf(q)===s) hits.push(hex5(q));
  if(hits.length!==1) DUP.push(k+"@"+hex5(SITE[k])+" 副本="+hits.join(",")); }
if(DUP.length) throw new Error("挂点签名不唯一：\n  "+DUP.join("\n  "));
if(SELF){ console.log("PASS 静态自检：挂点 "+Object.keys(SITE).length+" 个逐点核字节＋扫描门三段形状"
  +"＋JSR $80AD caller 唯一 ph$08065＋向量表 "+VTN+" 项目标全在 $8000-$9FFF"
  +"＋签名 "+Object.keys(SITE).length+"/"+Object.keys(SITE).length+" 全库唯一");
  console.log("  sites="+Object.keys(SITE).map((k)=>k+"="+hex5(SITE[k])).join(",")
    +" vecTable="+hex4(VTB)+"+"+VTN+"*2");
  process.exit(0); }
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
/* ── 钩子（全部先注册，最后统一 install）─────────────────────────────────── */
const hooksAt={},installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  const base=cpu.compiled[ph]; if(typeof base!=="function") return false;
  let cur=base; for(const f of (hooksAt[ph]||[])){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; return true; };
const COUNT={}, bump=(k)=>{ COUNT[k]=(COUNT[k]||0)+1; };
let frame=0,tk=-1,seq=0,nDisp=0,nK=0;
const cur={gateSlot:-1,gateVal:undefined,dispSlot:-1,tagrSlot:-1,tagRaw:-1,tagIdx:-1,handler:-1,kI:-1};
const EV=[];
const push=(o)=>{ o.i=++seq; o.f=frame; o.tk=tk; EV.push(o); };
/* L 扫描门：钩在 `LDA $003C,Y` 执行前——Y＝槽，取"将被读到的那个字节" */
hookAt(SITE.gate,(c,orig)=>{ const y=c.y&0xff, gv=m[0x003c+y]&0xff;
  if(y===0) tk++;
  cur.gateSlot=y; cur.gateVal=gv;
  push({t:"g",slot:y,gate:gv,b7:(gv>>7)&1,b5:(gv>>5)&1,pass:((gv&0x80)&&!(gv&0x20))?1:0});
  bump("gate"); return orig(c); });
/* D 派发站：钩在 `STA $19` 执行前——A＝扫描环压进来的槽号 */
hookAt(SITE.disp,(c,orig)=>{ const a=c.a&0xff;
  nDisp++; cur.dispSlot=a;
  push({t:"d",slot:a,gateOfScan:(cur.gateSlot===a&&cur.gateVal!==undefined)?cur.gateVal:null,
        gateSlot:cur.gateSlot});
  bump("disp"); return orig(c); });
/* R 路由标签：钩在 `LDA $43,X` 执行前——X＝槽 */
hookAt(SITE.tagr,(c,orig)=>{ const x=c.x&0xff, raw=m[0x43+x]&0xff;
  cur.tagrSlot=x; cur.tagRaw=raw; cur.tagIdx=raw&0x7f;
  push({t:"r",slot:x,raw,idx:raw&0x7f,b7:(raw>>7)&1});
  bump("tagr"); return orig(c); });
/* 向量低字节 STA $29 之后、高字节钩子之前：$29 已是实际读到的低字节 */
hookAt(SITE.vechi,(c,orig)=>{ cur.vecLo=m[0x29]&0xff; bump("vechi"); return orig(c); });
/* J 间接跳：钩在 `JMP ($0029)` 执行前——$29:$2A＝实际落点 */
hookAt(SITE.jmpi,(c,orig)=>{ const lo=m[0x29]&0xff, hi=m[0x2a]&0xff, tgt=lo|(hi<<8);
  cur.handler=tgt;
  push({t:"j",slot:cur.tagrSlot,idx:cur.tagIdx,raw:cur.tagRaw,lo,hi,tgt,
        exp:VEC[cur.tagIdx],vecMatch:VEC[cur.tagIdx]===tgt?1:0,vecLoMatch:VEC[cur.tagIdx]===lo?1:0});
  bump("jmpi"); return orig(c); });
/* K 运动内核：钩在 `LDY $19` 执行前——$19 就是将被载入 Y 的目标槽 */
hookAt(SITE.ker,(c,orig)=>{ const s=m[0x19]&0xff; nK++; cur.kI=nK;
  push({t:"k",i:nK,s,theta:m[0x030f+s]&0xff,d:m[0x0316+s]&0xff,
        dv:[0,1,2,3,4,5,6].map((q)=>m[0x0316+q]&0xff)});
  bump("ker"); return orig(c); });
/* A 象限臂 */
for(const [key,ph,ax,sg] of [["arm0",SITE.arm0,"x","+"],["arm1",SITE.arm1,"x","+"],
                             ["arm2",SITE.arm2,"x","-"],["arm3",SITE.arm3,"x","-"]]){
  hookAt(ph,(c,orig)=>{ const y=c.y&0xff;
    push({t:"a",arm:key,k:cur.kI,slot:y,theta:m[0x030f+y]&0xff,d:m[0x0316+y]&0xff,first:ax+sg});
    bump(key); return orig(c); }); }
/* T 坐标写回件（件头）*/
for(const [key,ph,ax,sg] of [["xp",SITE.xp,"x","+"],["yp",SITE.yp,"y","+"],
                             ["xm",SITE.xm,"x","-"],["ym",SITE.ym,"y","-"]]){
  hookAt(ph,(c,orig)=>{ const y=c.y&0xff;
    push({t:"T",site:key,ax,sg,k:cur.kI,slot:y,theta:m[0x030f+y]&0xff,d:m[0x0316+y]&0xff});
    bump("T_"+key); return orig(c); }); }
/* ── [W] 距离单元 $0316..$031C 写事件（P5b97 新增；ea 复算与 na 口径抄 P5b83／domain_trace v4）──
 * 写事件 PC ≠ 写指令起始 PC：post-PC 回看 1..4 字节＋按写指令自己的寻址形态复算 ea，
 * 复算不出＝na 单列计数（禁止把「没解出」当成「没发生」）。pokes 走 m[a]=v 不经 bus.write，
 * 所以种植写入天然不进本通道（与 P5b83 同口径）。 */
const WLO=0x0316, WHI=0x031c;
const WR=new Set(["sta","stx","sty","inc","dec"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; } return null; };
let wN=0,wNa=0,wBySlot=new Array(7).fill(0),wVal={};
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=WLO&&addr<=WHI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      wN++; if(!r)wNa++; wBySlot[addr-WLO]++;
      wVal[hex4(addr)+":"+(value&0xff)]=(wVal[hex4(addr)+":"+(value&0xff)]||0)+1;
      /* x/y 一起落：装载腿若是 ROM 表读（lda $8240,Y 型），裁剪器要用索引寄存器复算取值 */
      push({t:"w",cell:hex4(addr),slot:addr-WLO,pre:m[addr]&0xff,post:value&0xff,
            ip:r?hex5(r.ip):null,mn:r?r.mn:null,md:r?r.md:null,txt:r?r.txt:null,
            pc:hex4(cpu.pc),ph:hex5(ph),x:cpu.x&0xff,y:cpu.y&0xff}); }
    return owr(addr,value); }; }
let notCompiled=[],compileMiss=[];
for(const k of Object.keys(SITE)){ const ok=install(SITE[k]); if(!ok){ compileMiss.push(k+"@"+hex5(SITE[k])); } }
if(compileMiss.length) throw new Error("挂点没进编译产物（口径失效，禁止静默降级）：\n  "+compileMiss.join("\n  "));
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const cnt=(t)=>EV.filter((e)=>e.t===t).length;
const gEv=EV.filter((e)=>e.t==="g"), dEv=EV.filter((e)=>e.t==="d");
/* 门通笔数⇄派发笔数（静态唯一 caller ⇒ 必须恒等）*/
let gatePass=dEv.length===0?0:gEv.filter((e)=>e.pass).length;
/* 每拍每组：7 槽门读 ⇒ 槽号序列必须 0..6 */
let slotCycleBad=0; { let exp=0;
  for(const e of gEv){ if(e.slot!==exp){ slotCycleBad++; exp=e.slot; } exp=(exp+1)%7; } }
/* 内核窗口：T/臂 归属到窗口内的 K；d==0 的窗口必须 0 笔 T */
const kEv=EV.filter((e)=>e.t==="k");
const win={n0:0,n0bad:0,two:0,other:0,armMismatch:0,vecBad:0};
{ const nextI=kEv.map((k,i)=>(i+1<kEv.length?kEv[i+1].i-1:seq));
  kEv.forEach((k,i)=>{ const lo=k.i,hi=nextI[i];
    const Ts=EV.filter((e)=>e.t==="T"&&e.i>lo&&e.i<=hi);
    const As=EV.filter((e)=>e.t==="a"&&e.i>lo&&e.i<=hi);
    if(k.d===0){ win.n0++; if(Ts.length||As.length){ win.n0bad++; } }
    else { if(Ts.length===2) win.two++; else win.other++; }
    if(As.length===1){ const pat={arm0:["x+","y+"],arm1:["x+","y-"],arm2:["x-","y-"],arm3:["x-","y+"]}[As[0].arm];
      const got=Ts.map((e)=>e.ax+e.sg); if(pat&&got.join(",")!==pat.join(",")) win.armMismatch++; }
    else if(k.d>0) win.armMismatch++; }); }
const jEv=EV.filter((e)=>e.t==="j");
win.vecBad=jEv.filter((e)=>!e.vecMatch).length;
const sum={t:"sum",budget,framesRun:frame,ticks:tk+1,
  gateReads:cnt("g"),gatePass,dispatches:dEv.length,tagReads:cnt("r"),jmpi:jEv.length,
  kernels:kEv.length,kD0:kEv.filter((e)=>e.d===0).length,kDpos:kEv.filter((e)=>e.d>0).length,
  arms:{arm0:COUNT.arm0||0,arm1:COUNT.arm1||0,arm2:COUNT.arm2||0,arm3:COUNT.arm3||0},
  T:Object.keys(COUNT).filter((k)=>k.startsWith("T_")).reduce((o,k)=>(o[k.slice(2)]=COUNT[k],o),{}),
  Tev:cnt("T"),slotCycleBad,win,
  wWrites:wN,wNa,wBySlot,
  /* 内核读到的 d ⇄ 同槽最后一笔写（同一条事件序号上的严格先后；无写手＝nowrite 单列） */
  ...(()=>{ const byS=[[],[],[],[],[],[],[]]; let pair=0,bad=0,none=0;
      for(const e of EV){ if(e.t==="w"){ byS[e.slot].push(e); }
        else if(e.t==="k"){ const lo=byS[e.s].filter((q)=>q.i<e.i);
          if(!lo.length){ none++; } else if(lo[lo.length-1].post===e.d){ pair++; } else { bad++; } } }
      return {pairOk:pair,pairBad:bad,pairNone:none}; })(),
  handlersActive:[...new Set(jEv.map((e)=>hex4(e.tgt)))].length,
  handlers:jEv.reduce((o,e)=>{ const h=hex4(e.tgt); o[h]=(o[h]||0)+1; return o; },{}),
  counts:COUNT};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-dist7-stream/v1",tape:TAPE,srcSha,
  budget,fullFrames:full,sites:Object.keys(SITE).reduce((o,k)=>(o[k]=hex5(SITE[k]),o),{}),
  vecTable:hex4(VTB),vecN:VTN,wRange:[hex4(WLO),hex4(WHI)]}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 拍="+(tk+1)+" 门读="+sum.gateReads+" 门通="+sum.gatePass
  +" 派发="+sum.dispatches+" 路由读="+sum.tagReads+" 间接跳="+sum.jmpi
  +" 内核="+sum.kernels+"(d0="+sum.kD0+") 臂="+(sum.arms.arm0+sum.arms.arm1+sum.arms.arm2+sum.arms.arm3)
  +" T="+sum.Tev+" 窗内异常="+JSON.stringify(sum.win)+" 槽序异常="+sum.slotCycleBad
  +" 距离写="+sum.wWrites+"(na="+sum.wNa+") 配对 ok/bad/none="+sum.pairOk+"/"+sum.pairBad+"/"+sum.pairNone);
