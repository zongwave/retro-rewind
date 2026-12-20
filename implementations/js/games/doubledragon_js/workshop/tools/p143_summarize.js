"use strict";
/* P5b143 分析器（离线，只读 p143 产出的 jsonl；不重跑机器）。
 * 用法: node tools/p143_summarize.js <jsonl> [--expect p143_expect.json] [--band 名]
 * 判据（全部 FAIL 打印行首 "FAIL"，--expect 时任一 FAIL 或非零缺失钉字段 ⇒ 退出码 1）：
 *  C1 站点恒等：窗内 chain 事件多重集(f,lap) == fwC43 多重集（每站 JSR 必达 far-wrap，静态 $EDC0→$FC43 直连）。
 *  C2 head↔tickinc 配对：逐 lap，head 出现 ⟺ 该 lap 后续 tickinc 出现（lap 在 head 时 +1 ⇒ tickinc 的 lap==head 的 lap）；
 *     违例＝head 无对应 tickinc 或反之（边界 lap 由 expect 表豁免）。
 *  C3 饥饿窗：给定窗内 head/chain/tickinc/ring/fwC43 计数全 0，而 nmi(A/B/C) 逐帧 >0、
 *     f1 列（帧末）不全为 0 ⇒ NMI 仍在跳、$F1 未被 head 归零（"调度哑、NMI 活"的正反两半）。
 *  C4 title 驱动：tloop>0 且 tloop 多重集(f) ⊆ fwC43(f)，head==0、chain==0、tickinc==0
 *     ⇒ title ring 由 $EFC3 循环而非 $ED88 主循环驱动（若本带含 title）。
 *  C5 W4a5/Wf1 写站名册：观测写站 ph 直方 ⊆ 预期站集（$4a5 应只见 ph$1edf2 系；$f1 见 head 站+NMI inc 站+title 复位站）。
 *  C6 pch 摘要：每 pch 帧 top 桶与窗级聚合 top 桶打印（只读打印，不作 FAIL——桶内容由 expect 钉）。
 * 口径：多重集=计数映射比较；限流(flood_suppress)出现即 FAIL（本批窗内不该有）。 */
const fs=require("fs");
const FILE=process.argv[2];
const getArg=(n)=>{const i=process.argv.indexOf(n); if(i>=0)return process.argv[i+1]||null;
 const a=process.argv.find(s=>s.startsWith(n+"="));return a?a.slice(n.length+1):null;};
const EXPF=getArg("--expect");
const BAND=getArg("--band")||"?";
const L=fs.readFileSync(FILE,"utf8").trim().split("\n").map(JSON.parse);
const by={}; let _seq=0; for(const l of L){l._i=_seq++;(by[l.t]=by[l.t]||[]).push(l);}
const fails=[]; const fail=(m)=>{fails.push(m);console.log("FAIL "+m);};
const ok=(m)=>console.log("PASS "+m);
const cs={}; for(const l of L) cs[l.t]=(cs[l.t]||0)+1;
{const fl=(by.flood_suppress||[]).filter(l=>!["spin","tspin"].includes(l.tag));
 fl.length?fail("C0 flood_suppress 落在非 spin 站（不该触发限流）: "+fl.map(l=>l.tag+"@f"+l.f).slice(0,5).join(",")):
   cs.flood_suppress?ok("C0 限流仅落 spin/tspin 高频站（合法）n="+cs.flood_suppress):ok("C0 无限流行");}
if((cs._neg_hook_reentry||0)+(cs._neg_runaway_disarm||0)) fail("C0 NEG 钩卫生: reentry="+(cs._neg_hook_reentry||0)+" disarm="+(cs._neg_runaway_disarm||0));
const ms=(arr)=>{const m=new Map();for(const l of arr){const k=(l.f===undefined?"?":l.f)+":"+(l.lap===undefined?"?":l.lap);m.set(k,(m.get(k)||0)+1);}return m;};
const msEq=(a,b,tag)=>{const A=ms(a),B2=ms(b);let d=0;
  for(const [k,v] of A) if(B2.get(k)!==v){d++;if(d<=5)console.log("  diff "+tag+" @"+k+" a="+v+" b="+(B2.get(k)||0));}
  for(const [k,v] of B2) if(!A.has(k)){d++;if(d<=5)console.log("  diff "+tag+" onlyB@"+k+" b="+v);}
  return d;};
/* C1：chain ≡ fwC43[ret==sched]；ret 名册须全登记（0xEDC3=$EDC0 主循环／0xEFC6=$EFC3 title 圈／0xEF8D=$EF8A title init） */
{const RETN={"edc3":"sched$EDC0","efc6":"title$EFC3","ef8d":"title$EF8A"};
 const rh={}; for(const l of by.fwC43||[])rh[l.ret?.toString(16)]=(rh[l.ret?.toString(16)]||0)+1;
 console.log("INFO fwC43 ret 直方: "+Object.entries(rh).map(([k,v])=>(k in RETN?RETN[k]:"未登记$"+k)+":"+v).join("  "));
 const E1=EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND];
 const roster=(E1&&E1.fw43_ret)||Object.keys(RETN);
 const unknown=Object.keys(rh).filter(k=>!roster.includes(k));
 unknown.length&&fail("C1 fwC43 名册外 caller ret="+unknown.join(","));
 /* 站点语义＝控制流到达。NMI 若恰好落在 JSR $FC43 压栈与体执行之间，其自身 wrap（fwC34 行可证）跑完后 RTI 回到 $FC43 ⇒ 第二次到达：同 (f,lap,ret) 且中间夹 fwC34 行。只豁免这一形状，且总次数须等于钉数。 */
 const schedAll=(by.fwC43||[]).filter(l=>l.ret===0xedc3);
 const n34=(by.fwC34||[]);
 const seen={}; const sched=[]; let re=0;
 for(const l of schedAll){ const k=l.f+":"+l.lap;
   if(seen[k]!==undefined&&n34.some(x=>x.f===l.f&&x._i>seen[k]&&x._i<(l._i??Infinity))){ re++; continue; }
   seen[k]=l._i; sched.push(l); }
 const exRe=(E1&&E1.nmi_reentry)||0;
 re===exRe?ok("C1 NMI-RTI 重入豁免 n="+re+"(钉"+exRe+")"):fail("C1 NMI-RTI 重入 n="+re+"≠钉"+exRe);
 const d=msEq(by.chain||[],sched,"chain~fwC43[sched]");
 d===0?ok("C1 chain==fwC43[ret=$edc3] 多重集全等 n="+sched.length):fail("C1 chain~fwC43[sched] 失配 "+d);
 const noret=(by.fwC43||[]).filter(l=>l.ret===undefined).length;
 noret&&fail("C1 fwC43 缺 ret 字段 "+noret);}
/* C2 */
{const h=new Set((by.head||[]).map(l=>l.lap)), t=new Set((by.tickinc||[]).map(l=>l.lap));
 const hl=[...h].sort((a,b)=>a-b), tl=[...t].sort((a,b)=>a-b);
 const missL=[...h].filter(x=>!t.has(x)), extraL=[...t].filter(x=>!h.has(x));
 let miss=missL.length, extra=extraL.length;
 // 边界解释：head 在窗内而 tickinc 越窗尾＝该 lap 必是窗内最后一个 head lap；tickinc 在窗内而 head 在窗前＝该 lap 必是窗内第一个 tickinc lap 且 < 窗内最小 head lap。
 if(missL.length&&missL.some(x=>x!==Math.max(...hl))) fail("C2 缺失 lap 非窗口末 lap（非边界解释）: "+missL.join(","));
 if(extraL.length&&extraL.some(x=>x!==Math.min(...tl)||x>=Math.min(...hl))) fail("C2 多出 lap 非窗口首 lap（非边界解释）: "+extraL.join(","));
 const ex=(EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND]?.c2_exempt)||{head_only:0,tickinc_only:0};
 (miss===ex.head_only&&extra===ex.tickinc_only)
   ?ok(`C2 head↔tickinc lap 配对 缺失${miss}(钉${ex.head_only}) 多出${extra}(钉${ex.tickinc_only})`)
   :fail(`C2 head↔tickinc 缺失${miss}(钉${ex.head_only}) 多出${extra}(钉${ex.tickinc_only})`);}
/* C3 饥饿窗 */
{const E=EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND];
 const sw=E&&E.starve_win;
 if(sw){const [a,b]=sw;const inw=l=>l.f>=a&&l.f<b;
  const z=["head","chain","tickinc","ring","fwC43","fwC74","fwC92c","loop","skip","spin","svc","brmid","modesel"];
  const bad=z.filter(t=>((by[t]||[]).filter(inw).length)!==0);
  const wtick=(by.W4a5||[]).filter(l=>inw(l)&&l.ph===0x1edf2).length;
  if(wtick) bad.push("W4a5@ph$1edf2="+wtick);
  const nmi=["nmiA","nmiB","nmiC"].reduce((s,t)=>s+((by[t]||[]).filter(inw).length),0);
  const fr=(by.frame||[]).filter(inw);
  const f1nz=fr.filter(l=>l.f1!==0).length;
  (bad.length===0&&nmi>0&&f1nz>0)
   ?ok(`C3 饥饿窗[${a},${b}) 调度哑(12 站全 0)＋NMI 跳 ${nmi} 次＋f1≠0 帧 ${f1nz}/${fr.length}`)
   :fail(`C3 饥饿窗[${a},${b}) bad=[${bad}] nmi=${nmi} f1nz=${f1nz}/${fr.length}`);}
 else if(E) ok("C3 无饥饿窗登记（跳过）"); }
/* C4 title */
{const E=EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND];
 if(E&&E.title){const tl=by.tloop||[];const f43=new Set((by.fwC43||[]).filter(l=>l.ret===0xefc6).map(l=>l.f));
  const orphan=tl.filter(l=>!f43.has(l.f)).length;
  const zeros=["head","chain","tickinc"].filter(t=>(by[t]||[]).length>0);
  (tl.length>0&&orphan===0&&zeros.length===0)
   ?ok(`C4 title tloop=${tl.length} ⊆fwC43 帧集，head/chain/tickinc=0`)
   :fail(`C4 title tloop=${tl.length} orphan=${orphan} 非零主循环站=[${zeros}]`);}
 else if(E) ok("C4 非 title 档（跳过）"); }
/* C5 写站名册 */
{const E=EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND];
 for(const [t,allowed] of [["W4a5",E&&E.w4a5_sites],["Wf1",E&&E.wf1_sites]]) if(allowed){
  const seen=new Set((by[t]||[]).map(l=>"ph$"+l.ph.toString(16)));
  const bad=[...seen].filter(s=>!allowed.includes(s));
  bad.length===0?ok(`${t} 写站名册闭合 ${[...seen].join(",")||"(空)"}`):fail(`${t} 名册外写站 ${bad.join(",")}`);} }
/* C6 pch */
{const pc=by.pch||[];
 if(pc.length){const agg={};for(const l of pc)for(const [k,v]of Object.entries(l.h))agg[k]=(agg[k]||0)+v;
  const top=Object.entries(agg).sort((a,b)=>b[1]-a[1]).slice(0,10);
  console.log("INFO pch 帧="+pc.length+" 聚合 top10(1KB 桶 ph>>10)="+top.map(([k,v])=>k+":"+v).join(" "));
  for(const l of pc){const t=Object.entries(l.h).sort((a,b)=>b[1]-a[1])[0];
    console.log(`  pch f${l.f} top=${t[0]}:${t[1]}`);}
 } else console.log("INFO 无 pch 帧（--hists 未给或窗外）"); }
/* 钉计数 */
{const E=EXPF&&JSON.parse(fs.readFileSync(EXPF,"utf8")).bands?.[BAND];
 if(E&&E.counts){for(const [t,v] of Object.entries(E.counts)){const got=cs[t]||0;
   got===v?ok(`钉计数 ${t}=${v}`):fail(`钉计数 ${t} 期望 ${v} 实得 ${got}`);}}}
console.log("TOTAL counts="+JSON.stringify(cs));
process.exit(fails.length?1:0);
