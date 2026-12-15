"use strict";
/* P5b89 θ 归属绑定采集器（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，
 * implementations/rust/** 零改动，golden／idiom／契约／已发表 tools／evidence 一字未动，
 * sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：**运动内核 `$9E38` 在入口那一刻读到的 θ（`$030F,槽`）是哪一笔写进去的**。
 *   取证线上一次把两侧各自做了，但没有连起来：
 *     P5b87 给了 θ 数组的**写事件流**（谁写的、写成多少、属哪条腿），但没有内核侧的读；
 *     P5b6/P5c1 给了内核的**数值律**（给定 θ/d 怎么算），但 θ 从哪一笔写来属 R-MOVE-2 范畴，没做。
 *   于是本批在同一次运行、同一个序号线里同时采四类事件，把「写 → 内核读 → 象限写回」连成一条：
 *     W  窗口 `$030F..$0315` 的总线写（写指令起始址由 pc 回溯 1..4 字节＋有效地址相等反解，
 *        口径同 domain_trace v4／P5b52；反解不出记 na 并计数，判据要求 0）
 *     L  θ 装载站 `ph$181bd`（`sta $030f,X`）执行前一刻的现场：槽＝X、θ＝A、y＝Y、`$E2,X` 整字节
 *     K  内核 `ph$09e38` 入口：槽＝`$19`、θ＝`$030F,槽`、d＝`$0316,槽`
 *     T  四臂体调用的四个坐标变换件（X+/$9F30、X−/$9F64、Y+/$9F4A、Y−/$9F7E）在 RTS 处的 Δ
 *        （入口钩＋RTS 钩＋栈含四臂 JSR 返回址，全部口径照抄 domain_trace v3，不另起炉灶）
 *   连接（归因）不在本工具里做，留给 `evidence/p89_theta_bind_check.py` 独立复算——
 *   工具只是记录器，判据才是分析器；两侧同一条序号线，谁也不能自证。
 *
 * 与已发表件的互校（★本批最强的外部证人）：本工具的 W 事件序列（`$030F..$0315`，去掉 na）
 *   必须与 P5b87 入库件 `evidence/p87_theta_channel_tape_<带>.jsonl` 的 rows **逐笔相等**
 *   （f/cell/ip/txt/pre/post 六字段，按发生序）。两套采集器（P5b83 总线钩 vs 本工具总线钩）
 *   若给出不同事件集，一定有一侧漏采或重采。
 *
 * 用法: node tools/p89_theta_bind.js --tape tape_advL4 --frames 11200 --out /tmp/p89/bind.jsonl
 *   变异开关（只给证据电池用，缺省全关）：
 *     --mv-dropw      丢一笔 W（按 s%37==0），本工具仍应自证 V1..V5 全绿 ⇒ 由判据抓
 *     --mv-lwrong     L 事件把 θ 记成 A+1（现场读错口径）
 *     --mv-knoslot    K 事件不做槽号范围守卫
 *     --mv-tunpaired  T 事件不要求栈含四臂返回址（把别的调用者混进来）
 *     --mv-dropt      整对 T 里丢一条（按 s%53==0）⇒ 必须被 V6 配对本闸门当场抓住
 *     --mv-nosite     关掉站点字节自检（换 ROM 镜像也照常跑＝静默降级）
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const N=parseInt(arg("--frames","11200"),10);
const TAPE=arg("--tape","tape_advL4");
const OUT=arg("--out",""); if(!OUT) throw new Error("--out required");
const tapePath=path.join(W,"tapes/"+TAPE+".json");
const tapeDoc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const tapeSha=crypto.createHash("sha256").update(fs.readFileSync(tapePath)).digest("hex");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus,P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).padStart(4,"0");
/* ── 本批格常量（全部逐字节自检；镜像/idiom 换了启动即抛，不许静默降级）────── */
const ANG_STO=0x030f, NSLOT=7, WLO=0x030f, WHI=0x0315, DIST=0x0316;
const LOAD_STA=0x181bd;                       /* typepos_table_81b7 的 sta $030f,X */
const KER=0x09e38;                            /* 运动内核入口 ldy $19 */
const ARMS=[[0x09f30,0x09f49,"X+"],[0x09f64,0x09f7d,"X-"],[0x09f4a,0x09f63,"Y+"],[0x09f7e,0x09f97,"Y-"]];
const tbl=(ph,n)=>Array.from({length:n},(_,i)=>P[ph+i]&0xff);
const T81EC=tbl(0x181ec,16), T8705=tbl(0x18705,16);
if(!MV("--mv-nosite")){
  const want=[[0x181b7,"ldy",0x042c],[0x181ba,"lda",0x81ec],[LOAD_STA,"sta",ANG_STO],
    [KER,"ldy",0x19]];
  for(const [ph,mn,eff] of want){ const d=SS.dec(ph);
    if(!(d&&d.mn===mn)) throw new Error("站点自检失败 "+hex5(ph)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    const got=(d&&((d.abs!==undefined&&d.abs!==null)?d.abs:d.zp));
    if(eff!==null&&got!==eff) throw new Error("站点操作数自检失败 "+hex5(ph)+" 期望 "+hex4(eff)+"，实为 "+((d&&d.text)||"?")); }
  for(const [ph,rts] of ARMS){ const a=SS.dec(ph), b=SS.dec(rts);
    if(!a||!b||b.mn!=="rts") throw new Error("变换件自检失败 "+hex5(ph)+"/"+hex5(rts)); }
  if(T8705.join()!==[0,3,7,0,5,4,6,0,1,2,8,0,0,0,0,0].join()) throw new Error("$8705 表自检失败");
  if(T81EC.slice(0,9).join()!==[0,0,32,64,96,128,160,192,224].join()) throw new Error("$81EC 表自检失败");
}
/* ── 事件流：全局单调序号线（口径同 v6：入桶那一刻领号）───────────────────── */
const EV=[]; let seq=0, frame=0, serialized=-1;
const push=(o)=>{ if(o.f<=serialized) throw new Error("事件落到已序列化帧 f"+o.f);
  EV.push(Object.assign({s:seq++},o)); };
/* ── 钩子（编译产物一条指令一个函数 ⇒ 入口钩＝首条指令、RTS 钩＝末条指令）──── */
const wrap=(ph,fn)=>{ const o=cpu.compiled[ph];
  if(!o) throw new Error("需要已证站点 "+hex5(ph)+"（idiom 未注册？）");
  cpu.compiled[ph]=(c)=>{ fn(c); return o(c); }; };
wrap(LOAD_STA,()=>{ const slot=cpu.x, e2=(slot>=0&&slot<NSLOT)?m[0x00e2+slot]:null;
  const th=MV("--mv-lwrong")?(cpu.a+1)&0xff:cpu.a;      /* 变异：把现场 A 记错一格 */
  push({t:"L",f:frame,slot,th,y:cpu.y,e2,nib:e2===null?null:(e2&0x0f)}); });
wrap(KER,()=>{ const s=m[0x19];
  if(!MV("--mv-knoslot")&&!(s>=0&&s<NSLOT)) return;
  push({t:"K",f:frame,slot:s,th:m[ANG_STO+(s&7)],d:m[DIST+(s&7)]}); });
/* T：口径照抄 domain_trace v3（栈含四臂 JSR 返回址才算本流；归桶＝RTS 帧） */
const x24=(k)=>m[0x80+k]*65536+m[0x77+k]*256+m[0xA4+k];
const y24=(k)=>m[0x9B+k]*65536+m[0x92+k]*256+m[0x89+k];
const ARMRET=new Set([0x9ecd,0x9ed0,0x9ed4,0x9ed7,0x9edb,0x9ede,0x9ee2,0x9ee5]);
const wordAt=(k)=>(m[0x100|((cpu.sp+2+k)&0xFF)]<<8)|m[0x100|((cpu.sp+1+k)&0xFF)];
const fromArm=()=>{ if(MV("--mv-tunpaired")) return true;
  for(let k=0;k<8;k++) if(ARMRET.has(wordAt(k))) return true; return false; };
let reentry=0, tDrop=0; const pend=new Map(); const pairCnt=new Map();
for(const [ph,rts,axis] of ARMS){
  wrap(ph,()=>{ const s=m[0x19]; if(!fromArm()) return;
    if(pend.has(axis)) reentry++;
    pend.set(axis,{f:frame,s,th:m[ANG_STO+s],d:m[DIST+s],x:x24(s),y:y24(s)}); });
  wrap(rts,()=>{ const p=pend.get(axis); if(!p) return; pend.delete(axis);
    if(MV("--mv-dropt")&&seq%53===0){ tDrop++; return; }   /* 变异：整对 T 缺一条 */
    push({t:"T",f:frame,slot:p.s,axis,th:p.th,d:p.d,
      dx:x24(p.s)-p.x,dy:y24(p.s)-p.y}); }); }
/* W：窗口总线写＋写指令起始址反解（形态决定 ea 算法，同 v4／P5b52） */
const WR=new Set(["sta","stx","sty","inc","dec"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue; return {ip,txt:d.txt||d.text,md:d.md}; } return null; };
let vna=0, wsrc=0, wDrop=0; const cntIp={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if((addr>=WLO&&addr<=WHI)||addr===DIST){
    wsrc++;
    const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
    if(addr===DIST){ if(!r)vna++; else cntIp[hex5(r.ip)]=(cntIp[hex5(r.ip)]||0)+1; }
    else if(!r){ vna++; push({t:"W",f:frame,cell:addr,ip:"na",txt:"na",pre:m[addr],post:value}); }
    else if(MV("--mv-dropw")&&seq%37===0){ wDrop++; }
    else { push({t:"W",f:frame,cell:addr,ip:hex5(r.ip),txt:r.txt,pre:m[addr],post:value});
      cntIp[hex5(r.ip)]=(cntIp[hex5(r.ip)]||0)+1; } }
  return ow(addr,value); };
/* pokes 走 m[a]=v 不经 bus.write ⇒ 单列一行 P，判据要求带内为 0（与 P5b87 同口径才可比）*/
let pokeWin=0;
/* ── 主循环（喂口径同 P5b84／P5b85：doc.frames→端口 1＋doc.pokes，不带 doc.resets）── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if((a>=WLO&&a<=WHI)||a===DIST) pokeWin++; m[a]=v; }
  ours.frame();
  serialized=f;                                     /* 帧末采样点之后＝该行已定，事件不得回灌 */
}
/* ── 工具侧闸门读数（V1..V6；任一非零⇒非零退出，不许"带病交付"）───────────── */
/* V6 配对口径（P5b6 §2 的「d==0 必不派发／d>0 必派发两轴」在同一序号线上的逐槽版本）：
 *   同一槽相邻两次 K 之间的 T 笔数必须恰为「前一次 K 的 d>0 ? 2 : 0」；
 *   计数按槽累加，每次 K 之后清零（首版漏了清零 ⇒ 累加值永远对不上 want，4979/6793 假红）。
 *   这条闸门把"别的调用者混进 T 流"（--mv-tunpaired）当场抓住，不必等下游判据。*/
const pairSeen=new Map(); let vpair=0, vpairD0=0;
for(const e of EV){ if(e.t!=="K"&&e.t!=="T") continue;
  const s=e.slot;
  if(e.t==="K"){ if(pairSeen.has(s)){ const want=pairSeen.get(s)>0?2:0;
      if(pairCnt.get(s)!==want){ vpair++; if(pairCnt.get(s)===0&&want===2) vpairD0++; } }
    pairSeen.set(s,e.d); pairCnt.set(s,0);
  } else pairCnt.set(s,(pairCnt.get(s)||0)+1); }

const n=(t)=>EV.filter((e)=>e.t===t).length;
let vLoad=0; for(const e of EV) if(e.t==="L"){ if(T81EC[e.y]!==e.th||T8705[e.nib]!==e.y) vLoad++; }
const V={na:vna,load:vLoad,reentry,wDrop,pokeWin,pair:vpair,pairLostD0:vpairD0,tDrop,wSrc:wsrc,
  rowsW:n("W"),rowsL:n("L"),rowsK:n("K"),rowsT:n("T")};
const meta={t:"meta",schema:"dd2-theta-bind/v1",tape:TAPE,tapeSha256:tapeSha,frames:N,
  wRangeLo:WLO.toString(16),wRangeHi:WHI.toString(16),distExcluded:DIST.toString(16),
  angStore:hex4(ANG_STO),loadIp:hex5(LOAD_STA),kernelIp:hex5(KER),
  arms:ARMS.map((a)=>hex4(a[0])+"/"+hex4(a[1])+"/"+a[2]),
  romTbl81ec:T81EC,romTbl8705:T8705,nslot:NSLOT,gates:V};
fs.writeFileSync(OUT,[JSON.stringify(meta)].concat(EV.map((e)=>JSON.stringify(e))).join("\n")+"\n");
/* ── 站点计数快照（不含帧号；两名册对拍用；重复运行必须逐字节同）──────────── */
const RN=arg("--roster",null);
if(RN) fs.writeFileSync(RN,JSON.stringify({tape:TAPE,ipCnt:cntIp},null,1)+"\n");
console.log("[带] "+TAPE+"  帧="+N+"  W="+V.rowsW+"  L="+V.rowsL+"  K="+V.rowsK+"  T="+V.rowsT);
console.log("[闸门] V1 na="+V.na+"  V2 装载站表律违例="+V.load+"  V3 T 重入="+V.reentry
  +"  V4 丢弃 W="+V.wDrop+"  V5 poke 落窗="+V.pokeWin+"  V6 配对违例="+V.pair+"(其中整对丢失 "+V.pairLostD0+")"
  +"  V7 丢弃 T="+V.tDrop);
console.log("[计数] 窗口写源(含 $0316)="+V.wSrc+"  其中 $0316="+(V.wSrc-V.rowsW-V.na+0));
const bad=(V.na!==0||V.load!==0||V.reentry!==0||V.pair!==0);
console.log(bad?"[闸门] FAIL":"[闸门] PASS");
process.exit(bad?3:0);
