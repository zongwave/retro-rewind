"use strict";
/* P5b145 分析器（离线，只读 p145 产出的 jsonl；不重跑机器）。
 * 用法: node tools/p145_summarize.js <jsonl> --expect evidence/p5b145_expect.json --band 名 [--cross 对照件jsonl]
 * 判据（FAIL 行首 "FAIL"；--expect 时任一 FAIL ⇒ 退出码 1）：
 *  C0 卫生：flood_suppress 零行；nmiIn 零行（向量入口 $FF60 无 onEnd 到达行＝观测口径否定证人）；
 *     fcdOut 中 prev=="fce1"（自环 bne 落穿＝真 spin 走 VBlank 链出）必须 0——窗内 spin 全走快出。
 *  C1 spin 配对与栈手术：窗内 fcdIn 与 quickRts 逐对（文件序）：fcdIn.ret==stk 解码返回址
 *     （PCL@m[sp+2],PCH@m[sp+3]，A@m[sp+1] 与 a 列对）；quickRts.pulled+1==fcdIn.ret（rts 语义）；
 *     (f,ret,a,pulled,恢复ec,spx) 与钉逐字段全等。
 *  C2 快出道门票：pQuick 全行 prev=="ff6c"（$FF6C bvc taken）且 ec==0——spin 期间 $EC 自清为 0
 *     本身就是快出道门票（BVC＝V=0 分支）；pB7c 全行 prev=="ff62"；两者计数钉死。
 *  C3 $EC 写手名册：窗内 wEc ph:v 直方逐值钉＋ph 集合＝钉集（FCD8 自清 / FF83 快出恢复 /
 *     FB2A arm40 / EED2 armC0；ph＝store 提交后 PC＝指令起始+2）。
 *  C4 NMI-ON/OFF 名册：窗内 nmiOn/nmiOff (f,ret) 行序逐字段钉（ret 即调用点+3）。
 *  C5 $FCE3 直入假阳性：窗内 fcdOut prev 直方钉＋prev ⊆ {9507,d875}（直入站 ee84/ef87 带内未观测＝
 *     否定观察，不写"不可能"）。
 *  C6 泵层存活：wE9 ph:v 直方逐值钉（$2000 镜像 strobe 口径）；hand/d6d0/loop0 计数与 arm40/armC0 帧列钉。
 *  C7 带口径：band 行 tape/win/frames/resetFrames 钉；窗内 frame 行数钉；窗内类型直方双向全等。
 *  C8 跨带牙（--cross）：NMI 链侧 12 类型剥帧号后多重集与对照件全等＋fcdOut prev 多重集全等。
 *     fcdOut/wE9/pB7c 不参与跨带同一（依赖帧距与玩法时序），显式排除。 */
const fs=require("fs");
const FILE=process.argv[2];
const getArg=(n)=>{const i=process.argv.indexOf(n); if(i>=0)return process.argv[i+1]||null;
 const a=process.argv.find(s=>s.startsWith(n+"="));return a?a.slice(n.length+1):null;};
const EXPF=getArg("--expect"); const BAND=getArg("--band")||"?"; const CROSS=getArg("--cross");
if(!EXPF) throw new Error("必须 --expect（无钉不跑，防裸跑自证）");
const EXP=JSON.parse(fs.readFileSync(EXPF,"utf8"));
const E=EXP.bands?.[BAND]; if(!E) throw new Error("expect 无带 "+BAND);
const L=fs.readFileSync(FILE,"utf8").trim().split("\n").map(JSON.parse);
const by={};for(const l of L)(by[l.t]=by[l.t]||[]).push(l);
const inw=(l)=>("f" in l)&&l.f>=E.win[0]&&l.f<E.win[1];
const W=(t)=>(by[t]||[]).filter(inw);
const fails=[];const fail=(m)=>{fails.push(m);console.log("FAIL "+m);};
const ok=(m)=>console.log("PASS "+m);
const sk=(o)=>JSON.stringify(Object.fromEntries(Object.entries(o).sort((a,b)=>a[0]<b[0]?-1:1)));
const hist=(a)=>a.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
const hx=(s,i)=>parseInt(s.substr(i*2,2),16);
/* C0 */
{const fl=by.flood_suppress||[];
 fl.length?fail(`C0 flood_suppress ${fl.length} 行`):ok("C0 无限流行");
 const ni=by.nmiIn||[];
 ni.length?fail(`C0 nmiIn ${ni.length} 行——向量入口出现 onEnd 到达行，观测口径变了`):ok("C0 nmiIn 零行（向量入口否定证人）");
 const fce=W("fcdOut").filter(l=>l.prev==="fce1");
 fce.length?fail(`C0 fcdOut fce1 落穿 ${fce.length} 行——存在 spin 走 VBlank 链出口`):ok("C0 无 fce1 落穿（spin 全走快出）");}
/* C1 */
{const fi=W("fcdIn"), qr=W("quickRts");
 if(fi.length!==E.spins.length||qr.length!==E.spins.length){fail(`C1 配对数 fcdIn=${fi.length} quickRts=${qr.length} ≠钉 ${E.spins.length}`);}
 else{let bad=0;
  for(let i=0;i<E.spins.length;i++){const a=fi[i],b=qr[i],p=E.spins[i];
   const dec=(((hx(a.stk,3)<<8)|hx(a.stk,2))+1)&0xffff; const A=hx(a.stk,1);
   const got={f:a.f,ret:a.ret,a:a.a,pulled:b.pulled,ec:b.ec,spx:b.spx};
   const good=dec===a.ret&&A===a.a&&((b.pulled+1)&0xffff)===a.ret&&b.f>=a.f&&sk(got)===sk(p);
   if(!good){bad++;fail(`C1 spin#${i} ${sk(got)} 期望 ${sk(p)}（stk解码=$${dec.toString(16)} A=${A}）`);}}
  bad?0:ok(`C1 spin 配对 ${E.spins.length} 对全等（ret==stk 解码==pulled+1）`);}}
/* C2 */
{const pq=W("pQuick"), pb=W("pB7c");
 const e1=pq.every(l=>l.prev==="ff6c"&&l.ec===0);
 e1?ok(`C2 pQuick ${pq.length} 行 prev=ff6c 且 ec=0（自清门票）`):fail(`C2 pQuick 违例 ${pq.filter(l=>!(l.prev==="ff6c"&&l.ec===0)).length} 行`);
 const e2=pb.every(l=>l.prev==="ff62");
 e2?ok(`C2 pB7c ${pb.length} 行 prev=ff62`):fail("C2 pB7c 有 prev≠ff62");
 pq.length===E.pQuickCount&&pb.length===E.pB7cCount?ok(`C2 计数 pQuick=${pq.length} pB7c=${pb.length}`):fail(`C2 计数 pQuick=${pq.length}/${E.pQuickCount} pB7c=${pb.length}/${E.pB7cCount}`);}
/* C3 */
{const wec=W("wEc"); const h=hist(wec.map(l=>l.ph+":"+l.v));
 sk(h)===sk(E.wEc)?ok(`C3 wEc 直方 ${wec.length} 笔钉中`):fail("C3 wEc 直方漂移 got="+sk(h)+" exp="+sk(E.wEc));
 const phs=[...new Set(wec.map(l=>l.ph.toString(16)))].sort();
 sk(phs)===sk(E.wEcRoster)?ok("C3 wEc ph 名册闭合 "+phs.join(",")):fail("C3 wEc ph 名册外 "+sk(phs));}
/* C4 */
{for(const t of ["nmiOn","nmiOff"]){const got=W(t).map(l=>[l.f,l.ret]);
 sk(got)===sk(E[t])?ok(`C4 ${t} ${got.length} 行名册全等`):fail(`C4 ${t} 漂移 got=${sk(got)} exp=${sk(E[t])}`);}}
/* C5 */
{const fo=W("fcdOut"); const h=hist(fo.map(l=>l.prev));
 sk(h)===sk(E.fcdOutPrev)?ok(`C5 fcdOut prev 直方 ${fo.length} 行钉中（直入假阳性）`):fail("C5 fcdOut prev 漂移 "+sk(h));
 const bad=fo.filter(l=>!(E.fcdOutRoster||[]).includes(l.prev));
 bad.length?fail("C5 fcdOut 名册外 prev "+bad.map(l=>l.prev).join(",")):ok("C5 fcdOut prev ⊆ 直入名册");}
/* C6 */
{const w9=W("wE9"); const h=hist(w9.map(l=>l.ph+":"+l.v));
 sk(h)===sk(E.wE9)?ok(`C6 wE9 直方 ${w9.length} 笔钉中`):fail("C6 wE9 直方漂移 got="+sk(h)+" exp="+sk(E.wE9));
 for(const [t,pin] of [["hand",E.hand],["d6d0",E.d6d0],["loop0",E.loop0]])
  W(t).length===pin?ok(`C6 ${t}=${pin}`):fail(`C6 ${t} ${W(t).length}≠${pin}`);
 sk(W("arm40").map(l=>l.f))===sk(E.arm40Frames)&&sk(W("armC0").map(l=>l.f))===sk(E.armC0Frames)
  ?ok("C6 arm40/armC0 帧列钉中"):fail(`C6 arm 帧列漂移 a40=${sk(W("arm40").map(l=>l.f))} aC0=${sk(W("armC0").map(l=>l.f))}`);}
/* C7 */
{const bd=(by.band||[])[0];
 if(!bd)fail("C7 无 band 行"); else{
  const want={tape:E.tape,win:E.win,frames:E.runFrames,resetFrames:E.resetFrames};
  const got={tape:bd.tape,win:bd.win,frames:bd.frames,resetFrames:bd.resetFrames};
  sk(got)===sk(want)?ok("C7 band 行钉中"):fail("C7 band 行漂移 "+sk(got));}
 const fr=W("frame");
 fr.length===E.frames?ok("C7 窗内 frame 行="+fr.length):fail(`C7 窗内 frame 行 ${fr.length}≠${E.frames}`);
 const csW={};for(const l of L)if(inw(l))csW[l.t]=(csW[l.t]||0)+1;
 sk(csW)===sk(E.typeHist)?ok("C7 窗内类型直方双向全等"):fail("C7 类型直方漂移 got="+sk(csW)+" exp="+sk(E.typeHist));}
/* C8 */
if(CROSS){const M=fs.readFileSync(CROSS,"utf8").trim().split("\n").map(JSON.parse);
 const EB=EXP.bands[EXP.crossOf[BAND]]||{win:[-1,-1]};
 const inwB=(l)=>("f" in l)&&l.f>=EB.win[0]&&l.f<EB.win[1];
 const mby={};for(const l of M)(mby[l.t]=mby[l.t]||[]).push(l);
 const strip=(l)=>{const {t,f,...o}=l;return sk(o);};
 let bad=0;
 for(const t of EXP.crossTypes){
  const ha=hist(W(t).map(strip)); const hb=hist((mby[t]||[]).filter(inwB).map(strip));
  sk(ha)!==sk(hb)&&(bad++,fail(`C8 跨带 ${t} 多重集不等`));}
 const pa=hist(W("fcdOut").map(l=>l.prev)); const pb2=hist((mby.fcdOut||[]).filter(inwB).map(l=>l.prev));
 sk(pa)!==sk(pb2)&&(bad++,fail("C8 跨带 fcdOut prev 不等"));
 bad?0:ok(`C8 跨带 NMI 链侧 ${EXP.crossTypes.length} 类型剥帧号多重集全等`);}
else if(EXP.requireCross) fail("C8 缺 --cross");
process.exit(fails.length?1:0);
