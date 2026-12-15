"use strict";
/* P5b98 第 0 层返回址通道件裁剪器（零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、
 *  不接 Game::tick()、implementations/rust/** 零改动、golden／idiom／契约／已发表
 *  tools／evidence 一字未动、sabotage 区零改动零 stage）
 *
 * 输入：`tools/p98_dist7_rp_stream.js` 现产流（schema dd2-dist7-stream/v2；不入库）
 *       ＋**已入库**的 P5b97 通道件（schema dd2-dist7-channel/v1；只读）
 * 输出：`p98_dist7_rp_channel_<带>.jsonl`，schema dd2-dist7-channel/v2
 *   meta 行＋每笔距离单元写一行（t=w）＋每个内核入口一行（t=k，含 d=0 早退那 709 笔）
 *
 * 一条问题：P5b97 把每笔写归到写手站所在的**例程**，留下一句「谁调用该例程没有证人」。
 * 本批按站报 **例程头／ret 站／caller 集**（ret 站＝栈顶那个字的 `ret$xxxx@ph$yyyyy` 键，
 * `@ph$` 指造这一帧那条指令自己的 phys）。
 * ★返回址口径全部抄已发表 `tools/tag43_loadcaller.js`（P5b68），本文件不另造一套：
 *   JSR 压 JSR 址+2 ⇒ **JSR 逻辑址＝ra−2**；主证只取第 0 层，桥帧（JSR 进跳板造的人造帧）的
 *   真实调用者在第 1 层、第 1 层跑同一段档位判据；更深帧只登记不当证人
 *   （P5b10 血泪：错位一格读出假 ret$c206，而 ph$1c204 真实指令是 INY）。
 *   档位：`jsr`（ra−2 当前页操作码＝$20；再判 JSR 目标例程与写手例程的关系 sameRoutine／
 *   siteInTarget／targetInSite／toTrampoline／other）／`bridge`（ra−2 是 jmp／jmpi 且下一条正好 rts）／
 *   `jmpNoRts`／`bankDrift`（当前页不是 JSR、别的 8K 页在同一逻辑址是）／`noFrame`／`noRa`。
 *   中断把被抢占的 pc 压在栈顶时落 noFrame／影子不一致 ⇒ 单列，不当反证（P5b68 同一口径）。
 * 为什么静态档位可以放在裁剪器算：映射相关的反解（physOf）采集器已在**事件当场**做过并落成
 *   phRa／tgtPh／phRa1／tgtPh1，剩下的档位只依赖 ROM 静态字节。留到收尾再问映射会拿带末 bank
 *   反解，造出假「查无此边界」（P5b68 自查同一件事）。
 * 闸门（任一非零即非零退出，原因打印在 stdout）：
 *   V1  源流 schema／wRange／rpCaliber 是 v2 采集口径；rpTaken=wp+k；每条 w／k 都带 sp/ra/phRa
 *   V8  ★与已入库 P5b97 通道件逐行对拍：条数、事件序号序列、f/cell/slot/pre/post/ip（w）与
 *       f/ks/s/theta/d/dv（k）全部相等，且配对结论（verdict/wI/wPost/wIp）与本件独立复算相等
 *       ⇒「加了 rp 采集之后机器行为没变」由旧批入库读数背书，不靠本批自说自话
 *   V9  每条 w／k 都能定档，档位 ∈ 六档；jsr 档的键必须形如 ret$xxxx@ph$yyyyy
 *   V10 bridge 档必须能按第 1 层再定一档（定不出即违例，不静默）
 *   V11 真 JSR 帧的内核行，其 JSR 目标例程必须＝内核所在例程（否则这一帧解释不通）
 *   V12 通道③互证：ros=3（名册可钩且带内已跑）的 jsr 行必须有 JSR 执行记录（cN>0）；
 *       ros=1/2 却有记录＝记账反了，逐条违例；写手当场 X 与登记 X 不符逐条单列不当硬闸
 *   V13 影子栈三态只登记不硬闸（中断现场跟不到就承认跟不到）
 *   V14 ★第二条独立通道互证（ambient route，站位＝p96／p97 那条 `JMP ($0029)` 间接跳）：
 *       写手当场「同槽最近一次派发落点 handler 的例程」必须等于写手所在例程——栈通道说这一帧
 *       由扫描环 `JSR $80AD` 造，路由通道说这一拍正在派发包含该站的 handler，两条各问一头。
 *       整页填充站不经派发（开局填充），noRoute 单列不当反证。内核行同判：派发落点 handler 例程
 *       必须等于 caller JSR 所在例程（否则内核这一笔是从别的 handler 里走进来的，要单列）。
 * ★通道③的 X 比较在本批只登记，不当反证：P5b68 那条 $43 站能比是因为 X 就是索引寄存器；
 *   本批写手所在例程普遍在入口之后重设 X 装槽号，JSR 当场 X 与写当场 X 不等是常态
 *   （play1 879 笔写里 852 笔不等），把它当反证会把常态读成矛盾，见证据文 §4 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const FROM=arg("--from",""),P97F=arg("--p97",""),OUT=arg("--out","");
if(!FROM||!P97F||!OUT) throw new Error("必须给 --from <v2 现产流> --p97 <已入库 p97 通道件> --out <通道件>");
const P=SS.P, PRGM=P.length-1, DSLOTS=7;
const H4=(n)=>"$"+(Number(n)&0xffff).toString(16).padStart(4,"0");
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const RA4=(n)=>"ret$"+(Number(n)&0xffff).toString(16).padStart(4,"0");
const KER_PH=0x09e38;
const KER_ROUT=(SS.routineAt(KER_PH)||{}).name||null;
if(!KER_ROUT) throw new Error("内核入口 ph$09e38 不在任何已证例程体内＝V11 没有出处");
const decAt=(ph)=>{ try{ return SS.dec(ph); }catch(e){ return null; } };
const labSS=(ph)=>{ if(ph===undefined||ph===null||ph<0) return null; const r=SS.routineAt(ph); return r?r.name:null; };
const routHead=(name)=>{ const r=name?SS.routineByName.get(name):null; return r?H5(r.entry):null; };
const spansOf=(name)=>{ const r=name?SS.routineByName.get(name):null; return r?(r.spans||[]):[]; };
const inSpans=(ph,spans)=>spans.some(([lo,hi])=>ph>=lo&&ph<hi);
/* 已证指令边界（span 内线性反汇编）＋跳板例程名册（口径同 P5b68）*/
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ const d=decAt(a); if(!d||!(d.len>0)||d.len<1||d.len>4){ a++; continue; }
    if(!INSN.has(a)) INSN.set(a,d.len); a+=d.len; } }
const trampCache=new Map();
function isTramp(name){ if(trampCache.has(name)) return trampCache.get(name);
  let out=false; for(const [lo,hi] of spansOf(name)){ let a=lo,g=0;
    while(a<hi&&g++<4000){ const d=decAt(a); if(!d||!(d.len>0)) break;
      const mn=(d.mn||"").toLowerCase(); if(mn==="jmp"||mn==="jmpi"){ out=true; break; } a+=d.len; }
    if(out) break; }
  trampCache.set(name,out); return out; }
const logCands=(log)=>{ if(log<0x8000||log>=0xc000) return [];
  const off=log&0x1fff, out=[]; for(let b=0;b<(P.length>>13);b++) out.push(b*0x2000+off); return out; };
/* ── 档位判定（第 0 层与第 1 层共用；phRa 是采集器当场钉的 phys，其余静态）──────── */
function frameOf(ra,sitePh,phRa,tgtPh){
  if(!(Number.isInteger(ra)&&ra>=0x8002)||!(Number.isInteger(phRa)&&phRa>=0))
    return {ra,jsrPh:(Number.isInteger(phRa)?phRa:-1),kind:"noRa",sub:"none",key:"(noRa)",
      jsrLab:null,tgt:-1,tgtPh:-1,tgtLab:null,candN:0};
  const jsrLog=(ra-2)&0xffff;
  const op=P[phRa&PRGM]&0xff;
  const cands=logCands(jsrLog).filter((q)=>(P[q&PRGM]&0xff)===0x20).length;
  const base={ra,jsrLog,jsrPh:phRa,candN:cands,key:RA4(ra)+"@"+H5(phRa),jsrLab:labSS(phRa)};
  if(op===0x20){
    const tgt=P[(phRa+1)&PRGM]|(P[(phRa+2)&PRGM]<<8);
    const tgtLab=tgtPh>=0?labSS(tgtPh):null;
    const siteLab=labSS(sitePh), sS=spansOf(siteLab), tS=spansOf(tgtLab);
    let sub="other";
    if(siteLab&&tgtLab&&siteLab===tgtLab) sub="sameRoutine";
    else if(tS.length&&inSpans(phRa,tS)) sub="siteInTarget";
    else if(tgtPh>=0&&sS.length&&inSpans(tgtPh,sS)) sub="targetInSite";
    else if(tgtLab&&isTramp(tgtLab)) sub="toTrampoline";
    return {...base,kind:"jsr",sub,tgt,tgtPh,tgtLab}; }
  const d=decAt(phRa), mn=d?(d.mn||"").toLowerCase():null;
  if(mn==="jmp"||mn==="jmpi"){
    const nxt=phRa+(d.len||3), nd=decAt(nxt), nm=nd?(nd.mn||"").toLowerCase():null;
    const bridge=(nm==="rts");
    const tgt=(mn==="jmp"&&d.abs!==undefined)?d.abs:-1;
    return {...base,kind:bridge?"bridge":"jmpNoRts",sub:bridge?"rtsNext":"noRts",
      jmpMn:mn,nxtMn:nm,nxtPh:nxt,tgt,tgtPh:-1,tgtLab:null}; }
  if(cands) return {...base,kind:"bankDrift",sub:"otherPageJsr",tgt:-1,tgtPh:-1,tgtLab:null};
  return {...base,kind:"noFrame",sub:"none",tgt:-1,tgtPh:-1,tgtLab:null}; }
/* ── 读源流 ─────────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
function fail(v,msg){ console.log("FAIL "+v+"："+(msg||[]).join("\n  ")); process.exit(2); }
if(rows.length<3) fail("V1",["源流行数不足"]);
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-dist7-stream/v2") fail("V1",["源流 schema 不是 dd2-dist7-stream/v2："+meta.schema]);
if(!meta.rpCaliber||meta.rpCaliber.indexOf("ra\u22122")<0) fail("V1",["源流没带 rp 口径行（ra\u22122 记法）"]);
if(!(Array.isArray(meta.wRange)&&meta.wRange[0]==="$0316"&&meta.wRange[1]==="$031c")) fail("V1",["源流 wRange 不是 $0316..$031c"]);
const WR=rows.filter((r)=>r.t==="w"), KK=rows.filter((r)=>r.t==="k");
const sumRow=rows[rows.length-1];
if(sumRow&&sumRow.t==="sum"){
  if(sumRow.wWrites!==WR.length) fail("V1",["源流 sum.wWrites="+sumRow.wWrites+" ≠ 实际 w 行 "+WR.length]);
  if(sumRow.kernels!==KK.length) fail("V1",["源流 sum.kernels="+sumRow.kernels+" ≠ 实际 k 行 "+KK.length]);
  if(sumRow.rpTaken!==WR.length+KK.length) fail("V1",["源流 rpTaken="+sumRow.rpTaken+" ≠ w+k="+(WR.length+KK.length)]);
  if(sumRow.rpW!==WR.length||sumRow.rpK!==KK.length) fail("V1",["rpW／rpK 与行数分家"]); }
{ let prev=0; for(const r of rows){ if(r.t==="meta"||r.t==="sum") continue;
    if(!(Number.isInteger(r.i)&&r.i>prev)) fail("V1",["事件序号不递增：i="+r.i]); prev=r.i; } }
for(const r of WR.concat(KK))
  if(!Number.isInteger(r.ra)||!Number.isInteger(r.sp)||!Number.isInteger(r.phRa)||!Number.isInteger(r.phRa1))
    fail("V1",["i="+r.i+" 的 rp 字段不齐（sp/ra/phRa/phRa1）"]);
/* ── V8 与已入库 P5b97 通道件逐行对拍 ───────────────────────────────────────── */
const p97raw=fs.readFileSync(P97F);
const p97sha=crypto.createHash("sha256").update(p97raw).digest("hex");
const p97all=p97raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const M97=p97all[0];
if(M97.schema!=="dd2-dist7-channel/v1") fail("V8",["对照件 schema 不是 dd2-dist7-channel/v1："+M97.schema]);
if(M97.tape!==meta.tape) fail("V8",["对照件带名 "+M97.tape+" ≠ 源流 "+meta.tape]);
const W97=p97all.filter((r)=>r.t==="w"), K97=p97all.filter((r)=>r.t==="k");
const bad8=[];
if(W97.length!==WR.length) bad8.push("写行数 v1="+W97.length+" ≠ v2 "+WR.length);
if(K97.length!==KK.length) bad8.push("内核行数 v1="+K97.length+" ≠ v2 "+KK.length);
const zip=(a,b,keys,tag)=>{ const n=Math.min(a.length,b.length);
  for(let q=0;q<n;q++){ for(const k of keys)
    if(JSON.stringify(a[q][k])!==JSON.stringify(b[q][k]))
      bad8.push(tag+" 第 "+q+" 行 "+k+"：v1="+JSON.stringify(a[q][k])+" v2="+JSON.stringify(b[q][k])
        +"（i="+a[q].i+"/"+b[q].i+"）");
    if(bad8.length>6) return; } };
zip(W97,WR,["i","f","cell","slot","pre","post","ip"],"V8 写行");
zip(K97,KK,["i","f","s","theta","d","dv"],"V8 内核行");
for(let q=0;q<Math.min(K97.length,KK.length);q++)      // ks 由裁剪器编号（源流没有）⇒ 恒等腿单列
  if(K97[q].ks!==q+1) bad8.push("V8 内核行 第 "+q+" 行 ks 恒等不成立：v1 ks="+K97[q].ks+" 本件编号="+(q+1));
if(bad8.length) fail("V8",bad8);
if(bad8.length) fail("V8",bad8);
/* ── 逐事件出件（配对腿独立复算，再与 V8 对照件的结论逐条比）─────────────────── */
const lastWrites=[[],[],[],[],[],[],[]];
const kindW={},kindK={},relW={},relK={},shHist={n:0,q:0,e:0};
const siteTab={},kcallTab={},missTab={},ex=[];
const chanStat={jsr:0,rec:0,miss:0,xBad:0,rosOther:0};
const lastRoute=new Map();
const FILL_SITE="ph$1fd7b";            // 整页填充站：开局填充，不经 handler 派发（V14 除名）
const routeStat={ok:0,ne:0,miss:0,noRoute:0},kRouteStat={ok:0,ne:0,miss:0},kRoutePairs={};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const out=[];
let nW=0,nK=0,ksSeq=0,v10Bad=0,v11Bad=0,v11Miss=0,v12Bad=0,pairOk=0,pairBad=0,pairNone=0,pairDis=0;
for(const r of rows){
  if(r.t==="j"){ lastRoute.set(r.slot,{i:r.i,f:r.f,tgt:r.tgt,idx:r.idx,raw:r.raw}); continue; }
  if(r.t!=="w"&&r.t!=="k") continue;
  const isW=r.t==="w";
  let wI=null,wPost=null,wIp=null,verdict=null;   // 配对结论（内核行才赋值，出件时两条分支共用）
  const sitePh=isW?parseInt(r.ip.slice(3),16):KER_PH;
  const F=frameOf(r.ra,sitePh,r.phRa,r.tgtPh);
  let F1=null,key=F.key;
  if(F.kind==="bridge"){ F1=frameOf(r.ra1,sitePh,r.phRa1,r.tgtPh1);
    key=F1.key+"+bridge@"+H5(F.jsrPh);
    if(F1.kind==="noRa"||F1.kind==="noFrame"){ v10Bad++;
      if(ex.length<12) ex.push({why:"bridgeL1",i:r.i,f:r.f,t:isW?"w":"k",key,l1:F1.kind}); } }
  if(F.kind==="noFrame"||F.kind==="noRa"||F.kind==="bankDrift"||F.kind==="jmpNoRts")
    bump(missTab,F.kind+":"+(labSS(sitePh)||"?"));
  if(F.kind==="jsr"){ chanStat.jsr++;
    if(!(RA4(r.ra)+"@ph$"+Number(r.phRa).toString(16).padStart(5,"0")===F.key))
      fail("V9",["i="+r.i+" 的键与 ra／phRa 不同形："+F.key]);
    if(r.ros===3){ chanStat.rec++;
      if(r.cN<=0){ chanStat.miss++; v12Bad++;
        if(ex.length<12) ex.push({why:"chanMiss",i:r.i,f:r.f,t:isW?"w":"k",key,ros:r.ros}); } }
    else { chanStat.rosOther++;
      if(r.cN>0) fail("V12",["i="+r.i+" ros="+r.ros+"（名册未跑或挂不上钩）却有 JSR 执行记录 cN="+r.cN]); }
    if(r.cX>=0&&r.cX!==r.x){ chanStat.xBad++;
      if(ex.length<12) ex.push({why:"xBad",i:r.i,f:r.f,t:isW?"w":"k",key,chanX:r.cX,x:r.x}); } }
  bump(shHist,r.sh);
  const rout=labSS(sitePh), rHead=routHead(rout);
  if(isW){ nW++; bump(kindW,F.kind); bump(relW,F.kind+":"+(F.sub||"-"));
    const lo=lastWrites[r.slot];
    if(!siteTab[r.ip]) siteTab[r.ip]={ip:r.ip,rout,routHead:rHead,n:0,rets:{},kinds:{},rel:{},
      shEq:0,shNe:0,shNil:0,chanJsr:0,chanRec:0,chanMiss:0,xBad:0,slots:{},vals:{}};
    const S=siteTab[r.ip]; S.n++;
    bump(S.rets,key); bump(S.kinds,F.kind); bump(S.rel,F.kind+":"+(F.sub||"-"));
    if(r.sh==="eq")S.shEq++; else if(r.sh==="ne")S.shNe++; else S.shNil++;
    if(F.kind==="jsr"){ S.chanJsr++; if(r.cN>0)S.chanRec++; else S.chanMiss++;
      if(r.cX>=0&&r.cX!==r.x)S.xBad++; }
    S.slots[r.slot]=(S.slots[r.slot]||0)+1; S.vals[r.post]=(S.vals[r.post]||0)+1;
    lastWrites[r.slot].push({i:r.i,post:r.post,ip:r.ip}); }
  else { nK++; ksSeq++; bump(kindK,F.kind); bump(relK,F.kind+":"+(F.sub||"-"));
    const lo=lastWrites[r.s];
    if(!lo.length) verdict="none"; else { const lw=lo[lo.length-1];
      wI=lw.i; wPost=lw.post; wIp=lw.ip; verdict=(lw.post===r.d)?"ok":"bad"; }
    if(verdict==="ok")pairOk++; else if(verdict==="bad")pairBad++; else pairNone++;
    const q=nK-1;
    if(K97[q]&&(K97[q].verdict!==verdict||K97[q].wI!==wI||K97[q].wPost!==wPost||K97[q].wIp!==wIp)){
      pairDis++; if(pairDis<=3) bad8.push("V8 内核行 第 "+q+" 行 配对结论与 v1 不等：v1="+
        [K97[q].verdict,K97[q].wI,K97[q].wPost,K97[q].wIp]+" v2="+[verdict,wI,wPost,wIp]); }
    if(F.kind!=="jsr"){ v11Miss++;
      if(ex.length<12) ex.push({why:"kNotJsr",i:r.i,f:r.f,ks:ksSeq,kind:F.kind,key,ra:RA4(r.ra),sp:r.sp,d:r.d}); }
    else if(F.tgtLab!==KER_ROUT){ v11Bad++;
      if(ex.length<12) ex.push({why:"kTgtRout",i:r.i,f:r.f,ks:ksSeq,key,tgtLab:F.tgtLab,tgtPh:F.tgtPh}); }
    if(!kcallTab[key]) kcallTab[key]={key,kind:F1?("bridge+"+F1.kind):F.kind,sub:F.sub||null,
      jsrPh:F.jsrPh>=0?H5(F.jsrPh):null,jsrLog:F.jsrLog!==undefined?H4(F.jsrLog):null,
      jsrLab:F.jsrLab||null,tgtPh:F.tgtPh>=0?H5(F.tgtPh):null,tgtLab:F.tgtLab||null,
      l1key:F1?F1.key:null,l1kind:F1?F1.kind:null,l1Rout:F1?F1.jsrLab:null,
      callerRout:labSS(F.jsrPh),routHead:routHead(labSS(F.jsrPh)),
      n:0,slots:{},dHist:{},d0:0,ksFirst:ksSeq,ksLast:ksSeq,chanRec:0,shEq:0,shNe:0,shNil:0,hdl:{}};
    const C=kcallTab[key]; C.n++; C.ksLast=ksSeq;
    C.slots[r.s]=(C.slots[r.s]||0)+1; bump(C.dHist,r.d); if(r.d===0)C.d0++;
    if(F.kind==="jsr"&&r.cN>0)C.chanRec++;
    if(r.sh==="eq")C.shEq++; else if(r.sh==="ne")C.shNe++; else C.shNil++;
    const rt=lastRoute.get(r.s); if(rt) bump(C.hdl,H4(rt.tgt)); }
  const rt0=lastRoute.get(isW?r.slot:r.s)||null;
  const rtRout=rt0?labSS(rt0.tgt):null;      // 向量表落点在 $8000-$9FFF 直映射窗：phys＝log（P5b57 口径）
  if(isW){ if(r.ip===FILL_SITE) routeStat.noRoute++;
    else if(!rt0){ routeStat.miss++; if(ex.length<12) ex.push({why:"routeMiss",i:r.i,f:r.f,site:r.ip,slot:r.slot}); }
    else if(rtRout!==rout){ routeStat.ne++;
      if(ex.length<12) ex.push({why:"routeNe",i:r.i,f:r.f,site:r.ip,slot:r.slot,rout,hdl:H4(rt0.tgt),hdlRout:rtRout}); }
    else routeStat.ok++; }
  else { if(!rt0){ kRouteStat.miss++; if(ex.length<12) ex.push({why:"kRouteMiss",i:r.i,f:r.f,ks:ksSeq,s:r.s}); }
    else if(rtRout!==labSS(F.jsrPh)){ kRouteStat.ne++;
      bump(kRoutePairs,(labSS(F.jsrPh)||"?")+"→"+(rtRout||"?")); }
    else { kRouteStat.ok++; bump(kRoutePairs,(labSS(F.jsrPh)||"?")+"→"+(rtRout||"?")); } }
  if(isW) out.push({t:"w",i:r.i,f:r.f,cell:r.cell,slot:r.slot,pre:r.pre,post:r.post,ip:r.ip,
      rout,routHead,route:{tgt:rt0?H4(rt0.tgt):null,rout:rtRout,i:rt0?rt0.i:null},sp:r.sp,ra:RA4(r.ra),ra1:RA4(r.ra1),key,kind:F.kind,sub:F.sub||null,
      jsrPh:F.jsrPh>=0?H5(F.jsrPh):null,jsrLab:F.jsrLab||null,l1:F1?{key:F1.key,kind:F1.kind,sub:F1.sub,
        jsrPh:F1.jsrPh>=0?H5(F1.jsrPh):null,jsrLab:F1.jsrLab||null}:null,
      tgtPh:F.tgtPh>=0?H5(F.tgtPh):null,tgtLab:F.tgtLab||null,
      cN:r.cN,cX:r.cX,x:r.x,ros:r.ros,sh:r.sh});
  else { const rt=rt0;
    out.push({t:"k",i:r.i,ks:ksSeq,f:r.f,kf:r.f,s:r.s,theta:r.theta,d:r.d,dv:r.dv,
      wI,wPost,wIp,verdict,sp:r.sp,ra:RA4(r.ra),ra1:RA4(r.ra1),key,kind:F.kind,sub:F.sub||null,
      jsrPh:F.jsrPh>=0?H5(F.jsrPh):null,jsrLab:F.jsrLab||null,l1:F1?{key:F1.key,kind:F1.kind,sub:F1.sub,
        jsrPh:F1.jsrPh>=0?H5(F1.jsrPh):null,jsrLab:F1.jsrLab||null}:null,
      tgtPh:F.tgtPh>=0?H5(F.tgtPh):null,tgtLab:F.tgtLab||null,
      cN:r.cN,cX:r.cX,x:r.x,ros:r.ros,sh:r.sh,hdl:rt?H4(rt.tgt):null,hdlRout:rtRout,hdlI:rt?rt.i:null}); } }
if(bad8.length) fail("V8",bad8);
if(v11Bad) fail("V11",["真 JSR 帧的内核行有 "+v11Bad+" 条其 JSR 目标例程不是 "+KER_ROUT+"（前几条见采集日志）"]);
if(v12Bad) fail("V12",["ros=3 却无 JSR 执行记录 "+v12Bad+" 条"]);
if(v10Bad) fail("V10",["bridge 档第 1 层定不出档位 "+v10Bad+" 条"]);
if(routeStat.ne||routeStat.miss) fail("V14",["写手的派发落点例程与写手例程不符 "+routeStat.ne+" 条／无派发记录 "+routeStat.miss+" 条"]);
/* 内核行只登记配对（不当硬闸）：caller JSR 常住在**共享尾**例程里（handler −JSR→ 共享尾 −JSR→ 内核），
 * 所以「派发落点例程 ≠ caller 例程」是结构常态而不是矛盾；真正有读数的是一对配对的分布，
 * 它说出「哪个 handler 经哪条尾走进内核」，已登记进 meta.rp.kRoutePairs。 */
/* 写入≠生效：从未喂到任何内核入口的写行（口径＝某笔写是某次内核入口的同槽最后写 ⇒ 喂到） */
{ const fed=new Set(); for(const r of out) if(r.t==="k"&&r.wI!==null) fed.add(r.wI);
  var unfed=WR.filter((r)=>!fed.has(r.i)).length; }
const hdr={t:"meta",schema:"dd2-dist7-channel/v2",tape:meta.tape,budget:meta.budget,
  srcSchema:meta.schema,srcSha256:srcSha,rpCaliber:meta.rpCaliber,
  join:{file:path.basename(P97F),sha256:p97sha,rowsW:W97.length,rowsK:K97.length,
    keysW:["i","f","cell","slot","pre","post","ip"],keysK:["i","f","s","theta","d","dv"],ksNote:"ks 由裁剪器按行序编号，另跑恒等腿 ks==行序+1",
    keysPair:["verdict","wI","wPost","wIp"]},
  kernel:{ph:H5(KER_PH),rout:KER_ROUT},
  counts:{w:nW,k:nK,kOk:pairOk,kBad:pairBad,kNone:pairNone,pairDis,unfedWrites:unfed,
    kNonJsr:v11Miss,kTgtBad:v11Bad,bridgeNoL1:v10Bad},
  rp:{kindW,kindK,relW,relK,shadow:shHist,
    chan:{jsr:chanStat.jsr,rec:chanStat.rec,miss:chanStat.miss,xNe:chanStat.xBad,rosOther:chanStat.rosOther,
      xNote:"X 比较只登记：写手所在例程普遍在 JSR 之后重设 X 装槽号（见文件头）"},
    route:routeStat,kRoute:kRouteStat,kRoutePairs,
    srcRoster:sumRow.rpRoster,srcShadow:sumRow.rpShadow,rpNil:sumRow.rpNil,missTab,examples:ex},
  sites:siteTab,kcallers:kcallTab};
fs.writeFileSync(OUT,[JSON.stringify(hdr)].concat(out.map((x)=>JSON.stringify(x))).join("\n")+"\n");
console.log("wrote "+OUT+"  写="+nW+" 内核="+nK+"(ok="+pairOk+"/bad="+pairBad+"/none="+pairNone
  +"/结论与 v1 不符="+pairDis+") 未喂到内核的写="+unfed
  +" 写档位="+JSON.stringify(kindW)+" 内核档位="+JSON.stringify(kindK)
  +" 内核非真 JSR 帧="+v11Miss
  +" 写站="+Object.keys(siteTab).length+"(ret 站 "+Object.values(siteTab).reduce((a,S)=>a+Object.keys(S.rets).length,0)
  +") 内核 caller="+Object.keys(kcallTab).length
  +" 通道③ 有记录/缺/X不等(只登记)/名册未跑="+chanStat.rec+"/"+chanStat.miss+"/"+chanStat.xBad+"/"+chanStat.rosOther
  +" 派发互证 写="+routeStat.ok+"/"+(routeStat.ok+routeStat.ne+routeStat.miss)+"(填充除名 "+routeStat.noRoute
  +") 内核="+kRouteStat.ok+"/"+(kRouteStat.ok+kRouteStat.ne+kRouteStat.miss)
  +" 影子="+JSON.stringify(shHist));
