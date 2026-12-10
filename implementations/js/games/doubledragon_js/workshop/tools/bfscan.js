"use strict";
/* P5b30 $bf,x 磁带扫描器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * P5b29 留下一层「静态有／动态零」：倒计时改写腿 ph$0994c 的表 $9963,Y（Y=$bf,x−$12）
 * 非零只有两项（$bf=0x14→0x6f=idx111、$bf=0x16→0x66=idx102），但两带里 $bf,x 只观测到
 * 0x00/0x02/0x06/0x0a/0x17，**表域 [0x12,0x1e] 一次没进过**（且 0x17 恰在表内、表值为 0）。
 * 本量具的任务只有一个：**在全部磁带上找 $bf,x 的真实值域**，并顺带记录
 *   ① $bf..$bf+6 的每一次总线写入（地址窗口钩，不依赖指令形态 ⇒ 别名/间接写也算，写手指令反解仅归属用）
 *   ② 路由现场（扫描环 ph$08065 之前）的 $bf 快照 —— 与 P5b29 的观测面同口径，可直接对照
 *   ③ 改写腿入口 ph$0994c 现场（$bf／Y／表值）与表改写 ph$09957 是否真执行
 *   ④ 倒计时 dec ph$09948 的执行数与「减到 0」次数
 *   ⑤ 改写腿两个去向 idx111/ph$09b2f、idx102/ph$09970 以及 idx108/ph$09a9e 的入口次数
 *   ⑥ 帧末七槽 $bf/$43/$55/$316/$3c 快照 ⇒ 值域、「有槽落倒计时类 l7∈[96,101]」的帧数、
 *      以及**同一帧同时**满足「l7∈[96,101]」与「$bf∈[0x12,0x1e]」的帧数（改写腿能起作用的先决条件）
 * 纪律：本量具只做**值域普查**，不做因果判断；写手反解失败（未反解）本身是「别名/间接写」的证据，单独计数。
 * 用法: node tools/bfscan.js --tape tape_play1 [--frames N] [--from F] [--json /tmp/x.jsonl] [--samples 24]
 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const FROM=NUM(arg("--from","0"));
const N=Math.min(parseInt(arg("--frames",String(tape.length)),10),tape.length);
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const NSLOT=7, ABF=0xbf, A3=0x43, A55=0x55, D316=0x0316, C3C=0x3c;
const SCAN_JS=0x08065, CD_DEC=0x09948, CD_LEG=0x0994c, CD_STA=0x09957, TBL=0x9963, TBL_Y0=0x12;
const RELAY={0x09b2f:"idx111/state75_relay_9b2f",0x09970:"idx102/state66_relay_9970",0x09a9e:"idx108/state72_table_9a9e"};
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const isCd=(v)=>l7(v)>=96&&l7(v)<=101;
const inTbl=(v)=>v>=0x12&&v<=0x1e;
const KEY5=(ph)=>"ph$"+ph.toString(16).padStart(5,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
/* ── 挂点自检 ─────────────────────────────────────────────────────────────── */
{ const chk=(ph,want)=>{ const d=SS.dec(ph);
    if(!(d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+KEY5(ph)+" 应为 "+want+"，实为 "+(d.text||"?")); };
  chk(SCAN_JS,"jsr"); chk(CD_DEC,"dec"); chk(CD_LEG,"lda"); chk(CD_STA,"sta");
  for(const k of Object.keys(RELAY)) chk(NUM(k),"lda"); }
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ MISS.push(KEY5(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const MISS=[]; let frame=0, lap=-1, ic=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
/* ── 统计容器 ─────────────────────────────────────────────────────────────── */
const MAXS=NUM(arg("--samples","24"));
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const WBF={},WBFALIAS={},wbfCnt={},wbfUnres={},wbfAlias={};const VALS={own:{},alias:{},unres:{}};
let wbfEv=0,wbfOwn=0,wbfAliasN=0,wbfUnresN=0;
/* 量具自检：帧末值相对上一帧变了、而本帧该格没有任何总线写事件 ⇒「静默变化」。
 * 已知合法来源只有复位/开机填充（memory.js ramPowerOn 把 $0000-$1FFF 整片填 0xff，
 * 不经过 bus.write）⇒ 帧末值域里出现 0xff 是**填充**不是写手，不能当成值来源。*/
let wrThisFrame=Array(NSLOT).fill(0); const prevEnd=new Array(NSLOT).fill(null);
const silent=[]; let silentN=0;
const SAMPLES=[]; const pushSample=(tag,obj)=>{ if(SAMPLES.filter((s)=>s.tag===tag).length<MAXS) SAMPLES.push({tag,...obj}); };
const BFEND={}, ROUTE={}, cdFrames=[]; let routeEv=0, cdFrameCnt=0, bothCnt=0;
let decCnt=0, decZero=0, legCnt=0, staCnt=0; const legRec=[], staRec=[];
const relayCnt={}; const relayRec=[];
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const idx=(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx}; }
  return null; }
/* ── ① $bf 窗口逐写 ───────────────────────────────────────────────────────── */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr<ABF||addr>=ABF+NSLOT) return ow(addr,value);
  const slot=addr-ABF, pre=m[addr], ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const ip=r?r.ip:null, own=!!(r&&r.base===ABF);
  wbfEv++
  /* 三条通道分别记值域：自有（写指令基址＝$bf）／别名（同址异变量：如 sta $0,X 且 X=$bf）／未反解。
   * 别名通道**必须记值域**——本批实测 tape_script 帧末 $bf 出现 0xff，而 13 条已证写站的候选常量集
   * 里没有 0xff；只按「基址＝$bf」判归属会把这条通道整个看不见（P5b29「静态清单≠运行清单」的新变体：
   * 「写站形态普查」按基址筛，天然漏掉变基址别名与间接写）。*/
  const cls=!r?"unres":(!own?"alias":"own");
  bump(VALS[cls],hx(value)); wrThisFrame[slot]=(wrThisFrame[slot]||0)+1;
  if(!r){ wbfUnresN++; bump(wbfUnres,"pc "+KEY5(ph)); }
  else if(!own){ wbfAliasN++; bump(wbfAlias,KEY5(ip)+" "+r.txt+" base"+hx(r.base));
    const A=WBFALIAS[KEY5(ip)]||(WBFALIAS[KEY5(ip)]={cnt:0,vals:{},firstF:frame,txt:r.txt,base:hx(r.base),slots:{}});
    A.cnt++; bump(A.vals,hx(value)); bump(A.slots,"s"+slot); }
  else { wbfOwn++; const k=KEY5(ip)+" "+r.txt; bump(wbfCnt,k);
    const W=WBF[k]||(WBF[k]={cnt:0,vals:{},firstF:frame,slots:{}});
    W.cnt++; bump(W.vals,hx(value)); bump(W.slots,"s"+slot); }
  if(inTbl(value)||value===0x14||value===0x16)
    pushSample("bfw",{f:frame,lap,slot,pre,v:value,ip:ip!==null?KEY5(ip):null,
      txt:r?r.txt:"(未反解)",own:own?1:0,ownR:ip!==null?((SS.routineAt(ip)||{}).name||null):null});
  return ow(addr,value); };
/* ── ② 路由现场 $bf 快照（与 P5b29 同观测面）＋ ③④⑤ 指令挂点 ─────────────── */
hook(SCAN_JS,(c,orig)=>{ const Y=c.y; routeEv++;
  if(Y<NSLOT){ const bf=m[ABF+Y], s=m[A3+Y]; bump(ROUTE,hx(bf));
    if(isCd(s)&&inTbl(bf)) bothCnt++; }
  orig(c); });
hook(CD_DEC,(c,orig)=>{ orig(c); decCnt++; if(m[A55+(c.x&0xff)]===0){ decZero++;
    pushSample("dec0",{f:frame,lap,slot:c.x&0xff,vbf:m[ABF+(c.x&0xff)]}); } });
hook(CD_LEG,(c,orig)=>{ const X=c.x&0xff, bf=m[ABF+X], Y=(bf-TBL_Y0)&0xff; orig(c); legCnt++;
  const tv=(TBL+Y)<0x10000?SS.P[TBL+Y]:null; legRec.push({f:frame,lap,slot:X,bf,y:Y,tbl:tv});
  if(tv) pushSample("legnz",{f:frame,lap,slot:X,bf,y:Y,tbl:tv,v43:m[A3+X]}); });
hook(CD_STA,(c,orig)=>{ const X=c.x&0xff, pre=m[A3+X]; orig(c); staCnt++;
  staRec.push({f:frame,lap,slot:X,pre,post:m[A3+X],l7pre:l7(pre),l7post:l7(m[A3+X]),vbf:m[ABF+X]}); });
for(const k of Object.keys(RELAY)){ const ph=NUM(k);
  hook(ph,(c,orig)=>{ const X=c.x&0xff, s=m[A3+X]; relayCnt[RELAY[ph]]=(relayCnt[RELAY[ph]]||0)+1;
    if(relayRec.filter((r)=>r.tag===RELAY[ph]).length<MAXS)
      relayRec.push({tag:RELAY[ph],f:frame,lap,slot:X,v43:s,l7:l7(s),b7:b7(s),vbf:m[ABF+X],v55:m[A55+X],v316:m[D316+X]});
    orig(c); }); }
/* ── ⑥ 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
const evJson=[]; const wantJson=arg("--json",null);
for(let f=FROM;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  const qbf=[],q43=[]; for(let i=0;i<NSLOT;i++){ qbf.push(m[ABF+i]); q43.push(m[A3+i]); }
  for(const v of qbf) bump(BFEND,hx(v));
  for(let i=0;i<NSLOT;i++){ if(prevEnd[i]!==null&&prevEnd[i]!==qbf[i]&&!wrThisFrame[i]){ silentN++;
      if(silent.length<10) silent.push({f:frame,slot:i,from:hx(prevEnd[i]),to:hx(qbf[i])}); }
    prevEnd[i]=qbf[i]; }
  wrThisFrame=Array(NSLOT).fill(0);
  const anyCd=q43.some(isCd), anyTbl=qbf.some(inTbl);
  if(anyCd){ cdFrameCnt++; if(cdFrames.length<8) cdFrames.push({f:frame,q43:q43.slice(),qbf:qbf.slice()}); }
  if(anyCd&&anyTbl) bothCnt++;
  if(wantJson&&(anyCd||anyTbl)) evJson.push({f:frame,lap,qbf,q43,q55:Array.from({length:NSLOT},(_,i)=>m[A55+i]),
    q316:Array.from({length:NSLOT},(_,i)=>m[D316+i])}); }
if(wantJson) fs.writeFileSync(wantJson,evJson.map((l)=>JSON.stringify(l)).join("\n")+(evJson.length?"\n":""));
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const srt=(o)=>Object.entries(o).sort((a,b)=>b[1]-a[1]);
console.log("### bfscan tape="+TAPE+" frames="+N+" from="+FROM+"（tape 全长 "+tape.length+"，pokes "+pokes.size+"）");
console.log("  挂钩缺失="+MISS.length+(MISS.length?" "+JSON.stringify(MISS):""));
console.log("  [BF 写] $bf..$bf+5 总线写="+wbfEv+"（基址=$bf 的自有写入 "+wbfOwn+"／别名或同址异变量 "+wbfAliasN+
  "／未反解 "+wbfUnresN+"）  自有写手站数="+Object.keys(wbfCnt).length);
console.log("  [BF 写] 分站计数（自有：写指令基址＝$bf）="+JSON.stringify(srt(wbfCnt)));
console.log("  [BF 写] 值域按通道 自有="+JSON.stringify(srt(VALS.own))+"  别名="+JSON.stringify(srt(VALS.alias))+
  "  未反解="+JSON.stringify(srt(VALS.unres)));
if(Object.keys(WBFALIAS).length) console.log("  [BF 写] 别名站明细（址／指令／基址／值分布）="+JSON.stringify(WBFALIAS));
if(Object.keys(wbfAlias).length) console.log("  [BF 写] 自有站明细（站／值分布／落槽）="+JSON.stringify(
    Object.fromEntries(Object.entries(WBF).sort((x,y)=>y[1].cnt-x[1].cnt)
      .map(([k,v])=>[k,{cnt:v.cnt,vals:Object.fromEntries(Object.entries(v.vals).sort((a2,b2)=>b2[1]-a2[1])),
        firstF:v.firstF,slots:v.slots}]))));
console.log("  [BF 写] 别名／同址异变量="+JSON.stringify(srt(wbfAlias)));
if(Object.keys(wbfUnres).length) console.log("  [BF 写] 未反解（按 PC）="+JSON.stringify(srt(wbfUnres)));
console.log("  [静默变化] 帧末值变了但本帧该格无总线写事件="+silentN+
  "（合法来源＝复位/开机 ramPowerOn 把 $0000-$1FFF 填 0xff，不经 bus.write）"+(silent.length?" "+JSON.stringify(silent):""));
console.log("  [路由现场 $bf] 采样="+routeEv+" 值域="+JSON.stringify(srt(ROUTE)));
console.log("  [帧末 $bf] 值域="+JSON.stringify(srt(BFEND)));
console.log("  [倒计时类] 有槽 l7($43)∈[96,101] 的帧="+cdFrameCnt+"/"+(N-FROM)+
  "  同帧「倒计时类 ∧ $bf∈[0x12,0x1e]」计数（路由现场＋帧末两口径合计）="+bothCnt);
console.log("  [改写腿] 入口 ph$0994c="+legCnt+"  表改写 ph$09957="+staCnt+"  （差＝表值 0 被 beq 跳过）"+
  "   [倒计时 dec ph$09948] 执行="+decCnt+" 其中减到 0="+decZero);
console.log("  [去向] handler 入口次数="+JSON.stringify(relayCnt));
console.log("  [样本] 表域／0x14／0x16 写入="+JSON.stringify(SAMPLES));
if(legRec.length) console.log("  [样本] 改写腿入口前 "+Math.min(12,legRec.length)+" 条="+JSON.stringify(legRec.slice(0,12)));
if(staRec.length) console.log("  [样本] 表改写 sta="+JSON.stringify(staRec.slice(0,12)));
if(relayRec.length) console.log("  [样本] 去向入口="+JSON.stringify(relayRec.slice(0,12)));
if(cdFrames.length) console.log("  [样本] 倒计时类帧前 "+cdFrames.length+" 条="+JSON.stringify(cdFrames));
