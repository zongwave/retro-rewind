"use strict";
/* P5b146 分析器（离线，只读 p146 产出的 jsonl；不重跑机器）。
 * 用法: node tools/p146_summarize.js <jsonl> --expect evidence/p5b146_expect.json --band 名 [--cross 对照件jsonl]
 * 判据（FAIL 行首 "FAIL"；--expect 时任一 FAIL ⇒ 退出码 1）：
 *  C0 卫生：flood_suppress 零行；nmiIn 零行（$FF60 向量入口无 onEnd 到达行＝观测口径否定证人）；
 *     fcdOut via=="fall"（自环 bne $fce1 落穿＝spin 真走 VBlank 链出）必须 0——窗内 spin 全走快出。
 *  C1 spin 上游归属（本批核心）：窗内每个 spin 站行（全 ROM 静态 JSR $FCD0 名册 15 站）
 *     在文件序上紧邻下一行必须是 fcdIn 且 ret==站址+3；每个 fcdIn 紧邻前一行必须是名册内 spin 站
 *     且 ret 相等 ⇒ 窗内不存在"名册外来源的 spin 入口"。恒等式 count(站)==count(fcdIn ret==站+3) 逐站；
 *     归属链 (f,site,ret,cmd,fc,fd,ff,ec) 与钉逐字段全等；15 站窗内计数（含 0）钉。
 *  C2 LD 归属：ld20 行 ret ⊆ 静态 JSR $CD20 名册 4 站+1 ＝{c0ae,ef45,f1ee,fb20}、
 *     prev ⊆ {c0ab,ef42,f1eb,fb1d}；(f,prev,ret,cmd,fc,fd,ff,ec) 行序逐字段钉；
 *     每次 LD 走两次 spin ⇒ |s_cd26 − s_cdb7| ≤ 1 且 s_cd26 ≥ ld20（窗尾可截断第二次，故用 ≥）。
 *  C3 等待尾 $FCE3：fcdOut prev ∈ {fce1}∪{9507,d875,ee84,ef87}，名册外即红；
 *     直呼计数恒等 ∑count(t_*) == count(fcdOut via=="direct")；行序 (f,prev,via,ec,d1) 钉。
 *     ★d1 列在 via=="direct" 行＝距最近一次 fcdIn 的帧距（spin 快出逃逸后 SPIN 未清）＝不是本次等待时长。
 *  C4 命令语境：窗内上下文行 cmd（$422）值直方钉；wCmd (f,v,pre,ph) 钉；wCur (a,v,ph) 直方钉。
 *  C5 带口径：band 行 tape/win/frames/resetFrames 钉；窗内 frame 行数钉；窗内类型直方双向全等。
 *  C6 跨带牙（--cross）：spin 归属／LD／等待尾三侧剥帧号后多重集全等；
 *     比较字段含 (cmd,fc,fd)＝命令寄存器与命令游标，**排除 $ff**（素材页游标，两带实测不等＝带相关，显式登记）。 */
const fs=require("fs");
const FILE=process.argv[2];
const getArg=(n)=>{const i=process.argv.indexOf(n); if(i>=0)return process.argv[i+1]||null;
 const a=process.argv.find(s=>s.startsWith(n+"="));return a?a.slice(n.length+1):null;};
const EXPF=getArg("--expect"); const BAND=getArg("--band")||"?"; const CROSS=getArg("--cross");
if(!EXPF) throw new Error("必须 --expect（无钉不跑，防裸跑自证）");
const EXP=JSON.parse(fs.readFileSync(EXPF,"utf8"));
const E=EXP.bands?.[BAND]; if(!E) throw new Error("expect 无带 "+BAND);
const L=fs.readFileSync(FILE,"utf8").trim().split("\n").map(JSON.parse);
/* 只取窗内行并按文件序保留索引（相邻性判据依赖文件序，不能先分桶） */
const rows=L.map((l,i)=>({l,i})).filter(({l})=>!("f" in l)||(l.f>=E.win[0]&&l.f<E.win[1]))
            .filter(({l})=>l.t!=="band"&&l.t!=="tail");
const W=(t)=>rows.filter(({l})=>l.t===t).map(({l})=>l);
const by={};for(const l of L)(by[l.t]=by[l.t]||[]).push(l);
const fails=[];const fail=(m)=>{fails.push(m);console.log("FAIL "+m);};
const ok=(m)=>console.log("PASS "+m);
/* P5b148：原为浅排序（只排顶层键），钉件里嵌着一行一条记录时，内层键序仍被算进断言——
   exp_canon 格实测：只把 expect 件按键名重排（语义不变）就令 C4 wCmd 假红。改成递归排序。 */
const sk=(v)=>Array.isArray(v)?("["+v.map(sk).join(",")+"]")
  :(v&&typeof v==="object")?("{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+sk(v[k])).join(",")+"}")
  :JSON.stringify(v);
const hist=(a)=>a.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
const SPIN=["s_cd26","s_cdb7","s_e214","s_ed2b","s_ee96","s_ef37","s_ef90","s_f076","s_f0b5",
            "s_f2be","s_f32c","s_f417","s_f48d","s_f5b0","s_f5c5"];
const TAIL=["t_9507","t_d875","t_ee84","t_ef87"];
const isSpin=(t)=>SPIN.includes(t), isTail=(t)=>TAIL.includes(t);
const siteLog=(t)=>parseInt(t.slice(2),16);
/* 序列（spin 站与 fcdIn 交错，按文件序） */
const seq=rows.filter(({l})=>isSpin(l.t)||l.t==="fcdIn").map(({l})=>l);
/* C0 */
{const fl=by.flood_suppress||[];
 fl.length?fail(`C0 flood_suppress ${fl.length} 行`):ok("C0 无限流行");
 const ni=by.nmiIn||[];
 ni.length?fail(`C0 nmiIn ${ni.length} 行——向量入口出现 onEnd 到达行，观测口径变了`):ok("C0 nmiIn 零行（向量入口否定证人）");
 const fall=W("fcdOut").filter(l=>l.via==="fall");
 fall.length?fail(`C0 fcdOut fall 落穿 ${fall.length} 行——存在 spin 走 VBlank 链出口`):ok("C0 无 fce1 落穿（spin 全走快出）");}
/* C1 */
{let orphan=0,dangling=0;
 for(let k=0;k<seq.length;k++){const a=seq[k];
  if(isSpin(a.t)){ const b=seq[k+1];
   if(!b||b.t!=="fcdIn"||b.ret!==((siteLog(a.t)+3)&0xffff)){dangling++;
     fail(`C1 spin 站 ${a.t}@f${a.f} 之后紧邻不是 fcdIn(ret=${(siteLog(a.t)+3).toString(16)})`);} }
  else { const p=seq[k-1];
   if(!p||!isSpin(p.t)||p.ret!==a.ret||p.f!==a.f){orphan++;
     fail(`C1 spin 入口 f${a.f} ret=${(a.ret||0).toString(16)} 无名册内来源（名册外入口或跨帧错配）`);} } }
 if(!orphan&&!dangling){
  const chain=seq.filter(l=>isSpin(l.t)).map(l=>({f:l.f,site:l.t,ret:l.ret,cmd:l.cmd,fc:l.fc,fd:l.fd,ff:l.ff,ec:l.ec}));
  if(chain.length!==E.spinChain.length) fail(`C1 归属链长 ${chain.length} ≠钉 ${E.spinChain.length}`);
  else { let bad=0; for(let i=0;i<E.spinChain.length;i++)
      if(sk(chain[i])!==sk(E.spinChain[i])){bad++;fail(`C1 归属#${i} ${sk(chain[i])} 期望 ${sk(E.spinChain[i])}`);}
    bad||ok(`C1 spin 上游归属 ${chain.length} 笔逐字段全等（相邻性＋ret 双钉，名册外入口 0）`); }
  const gotCnt=hist(seq.filter(l=>isSpin(l.t)).map(l=>l.t));
  const wantCnt=Object.assign({},Object.fromEntries(SPIN.map(t=>[t,0])),E.spinSiteCounts);
  for(const t of SPIN) if((gotCnt[t]||0)!==wantCnt[t])
    fail(`C1 站点计数 ${t}=${gotCnt[t]||0} ≠钉 ${wantCnt[t]}`);
  const fIn=W("fcdIn");
  for(const c of E.spinIdentity||[]) { const a=gotCnt[c.site]||0,f=fIn.filter(l=>l.ret===c.ret).length;
    if(a!==f) fail(`C1 站点闭合恒等式 ${c.site}(${a}) ≠ fcdIn(ret=$${c.ret.toString(16)})(${f})`); }
  if((E.spinIdentity||[]).length) ok(`C1 站点闭合恒等式 ${E.spinIdentity.length} 条全中（15 站计数 ⇄ spin 入口 ret 一一对应）`);
  if(Object.keys(gotCnt).some(t=>!SPIN.includes(t))) fail("C1 出现名册外站点标签");
 }
 {const c26=seq.filter(l=>l.t==="s_cd26").length,c7=seq.filter(l=>l.t==="s_cdb7").length;
  if(!(Math.abs(c26-c7)<=1&&c26>=W("ld20").length)) fail(`C1 LD 双 spin 结构 s_cd26=${c26} s_cdb7=${c7} ld20=${W("ld20").length}`);}
}
/* C2 */
{const LD=new Set([0xc0ae,0xef45,0xf1ee,0xfb20]), PV=new Set(["c0ab","ef42","f1eb","fb1d"]);
 const r=W("ld20");
 let bad=0;
 for(const l of r){ if(!LD.has(l.ret)){bad++;fail(`C2 ld20 ret=${(l.ret||0).toString(16)} 不在静态 JSR $CD20 名册+1`);}
   if(!PV.has(l.prev)){bad++;fail(`C2 ld20 prev=${l.prev} 不在静态 JSR $CD20 名册`);} }
 if(r.length!==E.ld20.length) fail(`C2 ld20 行数 ${r.length} ≠钉 ${E.ld20.length}`);
 else for(let i=0;i<E.ld20.length;i++) if(sk(r[i])!==sk(E.ld20[i])){bad++;fail(`C2 ld20#${i} ${sk(r[i])} 期望 ${sk(E.ld20[i])}`);}
 bad||ok(`C2 LD 调用者名册闭合（${r.length} 行，ret/prev 双限）`);}
/* C3 */
{const PMAP={fce1:null,"9507":"t_9507",d875:"t_d875",ee84:"t_ee84",ef87:"t_ef87"};
 const out=W("fcdOut"); let bad=0;
 for(const l of out) if(!(l.prev in PMAP)){bad++;fail(`C3 fcdOut prev=${l.prev} 名册外`);}
 const direct=out.filter(l=>l.via==="direct").length;
 const tn=TAIL.reduce((s,t)=>s+W(t).length,0);
 if(direct!==tn){bad++;fail(`C3 直呼恒等 ∑t_*(${tn}) ≠ fcdOut direct(${direct})`);}
 if(out.length!==E.fcdOut.length) fail(`C3 fcdOut 行数 ${out.length} ≠钉 ${E.fcdOut.length}`);
 else for(let i=0;i<E.fcdOut.length;i++) if(sk(out[i])!==sk(E.fcdOut[i])){bad++;fail(`C3 fcdOut#${i} ${sk(out[i])} 期望 ${sk(E.fcdOut[i])}`);}
 const tl=[].concat(...TAIL.map(t=>W(t).map(l=>({t,...l}))));
 if(tl.length!==E.waitTail.length) fail(`C3 等待尾直呼行数 ${tl.length} ≠钉 ${E.waitTail.length}`);
 else for(let i=0;i<E.waitTail.length;i++) if(sk(tl[i])!==sk(E.waitTail[i])){bad++;fail(`C3 等待尾#${i} ${sk(tl[i])} 期望 ${sk(E.waitTail[i])}`);}
 bad||ok(`C3 等待尾 $FCE3 直呼名册＋direct 恒等（直呼 ${tn}＝direct ${direct}）`);}
/* C4 */
{const ctx=[].concat(...SPIN.map(t=>W(t)),...TAIL.map(t=>W(t)),W("ld20"));
 const ch=hist(ctx.map(l=>l.cmd)); const want=E.cmdCtxHist;
 if(sk(ch)!==sk(want)) fail(`C4 上下文 cmd 直方 ${sk(ch)} ≠钉 ${sk(want)}`);
 else ok("C4 命令寄存器 $422 直方钉中：窗内上下文恒 "+Object.keys(ch).map(k=>"$"+(+k).toString(16)).join(","));
 const wc=W("wCmd").map(({f,v,pre,ph})=>({f,v,pre,ph}));
 if(sk(wc)!==sk(E.wCmd)) fail(`C4 wCmd 漂移 ${sk(wc)} ≠ ${sk(E.wCmd)}`);
 const cur=hist(W("wCur").map(l=>l.a+":"+l.v)); const curPh=hist(W("wCur").map(l=>String(l.ph)));
 if(sk(cur)!==sk(E.wCurValHist)) fail(`C4 wCur (a,v) 直方漂移`);
 if(sk(curPh)!==sk(E.wCurPhHist)) fail(`C4 wCur ph 直方漂移`);
 (wc.length===E.wCmd.length&&sk(cur)===sk(E.wCurValHist)&&sk(curPh)===sk(E.wCurPhHist))
   &&ok(`C4 命令语境 census 钉中（wCmd ${wc.length}／wCur ${W("wCur").length} 笔）`);}
/* C5 */
{const b=L.find(l=>l.t==="band")||{};
 if(b.tape!==E.tape||b.win.join()!==E.win.join()||b.frames!==E.frames||b.resetFrames.join()!==E.resetFrames.join())
  fail(`C5 band 行漂移 ${sk(b)}`);
 else ok("C5 带口径钉中");
 const fr=W("frame"); if(fr.length!==E.frameRows) fail(`C5 窗内 frame 行 ${fr.length} ≠钉 ${E.frameRows}`);
 const gt=hist(rows.map(({l})=>l.t)), wt=E.typeHist;
 const keys=new Set([...Object.keys(gt),...Object.keys(wt)]);
 const diff=[...keys].filter(k=>(gt[k]||0)!==(wt[k]||0));
 if(diff.length) fail(`C5 窗内类型直方漂移 ${diff.map(k=>`${k}:得${gt[k]||0}/钉${wt[k]||0}`).join(" ")}`);
 else ok("C5 窗内类型直方双向全等");}
/* C6 */
if(CROSS){const X=fs.readFileSync(CROSS,"utf8").trim().split("\n").map(JSON.parse);
 const xBand=X.find(l=>l.t==="band")||{};
 const xName=Object.keys(EXP.bands).find(n=>n!==BAND&&EXP.bands[n].tape===xBand.tape&&EXP.bands[n].win.join()===String(xBand.win));
 if(!xName) throw new Error("--cross 件的 band 行(tape/win)对不上 expect 里任何其他带：勿拿第三条带当对照");
 const xE=EXP.bands[xName];
 if(xBand.frames!==xE.frames||String(xBand.resetFrames)!==String(xE.resetFrames))
   throw new Error("--cross 件带口径与 expect["+xName+"] 不符（frames/resetFrames）：换了跑法就别当对照");
 const XR=X.map((l,i)=>({l,i})).filter(({l})=>!("f" in l)||(l.f>=xE.win[0]&&l.f<xE.win[1]))
          .filter(({l})=>l.t!=="band"&&l.t!=="tail");
 const XW=(t)=>XR.filter(({l})=>l.t===t).map(({l})=>l);
 const strip=(arr,keys)=>arr.map(l=>keys.map(k=>l[k]===undefined?"":String(l[k])).join("|")).sort();
 const cmp=(name,aKeys,bArr,aArr)=>{const A=strip(aArr,aKeys),B=strip(bArr,aKeys);
   const k="字段="+aKeys.join(",");
   if(A.join("\n")!==B.join("\n")) fail(`C6 跨带 ${name} 多重集不等（本带 ${A.length}／对带 ${B.length}）`);
   else ok(`C6 跨带 ${name} 剥帧号多重集全等（${A.length} 笔，${k}）`);};
 const selfSpin=seq.filter(l=>isSpin(l.t));
 const xSpin=XR.filter(({l})=>isSpin(l.t)).map(({l})=>l);
 cmp("spin 归属",["t","ret","cmd","fc","fd"],xSpin,selfSpin);
 cmp("LD",["prev","ret","cmd","fc","fd"],XW("ld20"),W("ld20"));
 cmp("等待尾直呼",["t","ret","cmd","fc","fd"],[].concat(...TAIL.map(t=>XW(t))),[].concat(...TAIL.map(t=>W(t))));
 cmp("等待尾入口",["prev","via","ec"],XW("fcdOut"),W("fcdOut"));
 const xa=hist(XW("fcdIn").map(l=>l.ret)), xb=hist(W("fcdIn").map(l=>l.ret));
 if(sk(xa)!==sk(xb)) fail(`C6 跨带 fcdIn ret 直方不等 ${sk(xa)} vs ${sk(xb)}`);
 else ok("C6 跨带 fcdIn ret 直方全等");
 /* 反空转：$ff 确实参与排除——若两带 $ff 也全等，说明这条排除是无凭据的宽松，登记为提示 */
 const fa=strip(selfSpin,["ff"]), fb=strip(xSpin,["ff"]);
 console.log((fa.join("\n")===fb.join("\n")?"NOTE":"PASS")+" C6 $ff 列跨带"+(fa.join("\n")===fb.join("\n")?"全等（本批排除属保守，非必需）":"不等（排除有凭据）"));}
console.log(fails.length?`== ${BAND} FAIL ${fails.length} ==`:`== ${BAND} 全绿 ==`);
process.exit(fails.length?1:0);
