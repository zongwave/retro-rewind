"use strict";
/* P5b144 分析器（离线，只读 p144/p144b 产出的 jsonl；不重跑机器）。
 * 用法: node tools/p144_summarize.js <jsonl> --expect evidence/p5b144_expect.json --band 名 [--cross 主件jsonl]
 * 判据（FAIL 行首 "FAIL"；--expect 时任一 FAIL ⇒ 退出码 1；counts 双向对账＝类型或多出或缺失都红）：
 *  C0 卫生：flood_suppress 只许 tag=spin；_neg_* 行出现即红。
 *  C1 饥饿窗（main 档）：窗内调度层（head/chain/tickinc/ring/fwC43/loop/K/spin/pump/W4a5）全 0；
 *     泵层存活读数逐值钉死（hand/wait1/d6d0/exit/loop0/ivec/ifrag/fwC20/W063f/W0422/Wf1@1fb3f）；
 *     frame 行数＝窗长，f1≠0 帧数逐值钉。
 *  C2 稳态泵口径（main 档）：全件 pump 行数＝钉值（三带全 0＝稳态不再入 $FAAA；发起者另证于 $FAB0 命令序列）。
 *  C3 $63F bit7 转移名册：置位转移（pre 无 bit7→post 有）写站 ⊆ 钉集；清零转移 ⊆ 钉集（post-PC 口径）。
 *  C4 $422 写站名册：W0422 行 ph ⊆ 钉集；pre/post 多重集逐值钉（INC 双写值链的口径证人）。
 *  C5 Wf1 ph 直方图逐值钉（含预算圈 1fb3f 计数）。
 *  C6 钉计数：counts 与观测类型直方双向全等。
 *  C7 b 档蹦床裁决：land 全 pc=="9513" 且条数＝exitRts 条数＝钉；ramrun/Wram 出现即红；tail.WRAMN=0；
 *     ram12 全 ff；d0exit 行与钉逐字段全等；fev≡旧值链（fev[i]==a[i-1]）；闩锁边判据 (a&$d0)⇒((e0|e1)&$d0)==a。
 *  C8 交叉牙（b 档 +--cross）：共有站 {wait1,hand,d6d0,exit,loop0,ivec,ifrag} 逐类型帧多重集与主件全等。
 *  C9 boss 档：tail.boots＝钉；boot 行 f＝钉；wait1＝钉且 hand＝0。 */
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
const cs={};for(const l of L)cs[l.t]=(cs[l.t]||0)+1;
const fails=[];const fail=(m)=>{fails.push(m);console.log("FAIL "+m);};
const ok=(m)=>console.log("PASS "+m);
const inw=(l)=>l.f>=E.win[0]&&l.f<E.win[1];
const sk=(o)=>JSON.stringify(Object.fromEntries(Object.entries(o).sort((a,b)=>a[0]<b[0]?-1:1)));
/* P5b149：C7 的 d0exit 比较两侧由不同代码产生（钉件＝mkexpect 写盘顺序；投影＝本件 map 字面量顺序），
   键序不是我要断言的东西；直出 JSON.stringify 比＝把两边的发射顺序都钉进去了（exp_canon 实测假红）。
   sk() 的两处用法是扁平直方（键->计数），键序不影响，故本批不动它。 */
const canon=(v)=>Array.isArray(v)?("["+v.map(canon).join(",")+"]")
  :(v&&typeof v==="object")?("{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+canon(v[k])).join(",")+"}")
  :JSON.stringify(v);
/* C0 */
{const fl=by.flood_suppress||[];const bad=fl.filter(l=>l.tag!=="spin");
 bad.length?fail("C0 flood_suppress 非 spin 站 "+bad.slice(0,3).map(l=>l.tag).join(",")):ok("C0 限流仅 spin n="+fl.length);
 const negs=Object.keys(cs).filter(k=>k.startsWith("_neg_"));
 negs.length?fail("C0 NEG 行 "+JSON.stringify(negs)):ok("C0 无 NEG 行");}
/* C1 */
if(E.class==="main"&&E.starve_win){const [a,b]=E.starve_win;const w=(l)=>l.f>=a&&l.f<b;
 const silent=E.starve.silent.filter(t=>((by[t]||[]).filter(w).length)!==0);
 silent.length?fail(`C1 饥饿窗[${a},${b}) 调度层非零 `+silent.map(t=>t+"="+by[t].filter(w).length).join(",")):ok(`C1 饥饿窗[${a},${b}) 调度层全 0（${E.starve.silent.length} 站）`);
 for(const [t,pin] of Object.entries(E.starve.alive)){let got;
  if(t==="Wf1_f1")got=(by.Wf1||[]).filter(l=>w(l)&&l.ph===0x1fb3f).length;
  else got=(by[t]||[]).filter(w).length;
  got===pin?ok(`C1 泵层 ${t}=${pin}`):fail(`C1 泵层 ${t} 期望 ${pin} 实得 ${got}`);}
 const fr=(by.frame||[]).filter(w);
 fr.length===E.starve.frames?ok("C1 窗内 frame 行="+fr.length):fail(`C1 窗内 frame 行 ${fr.length}≠${E.starve.frames}`);
 const f1nz=fr.filter(l=>l.f1!==0).length;
 f1nz===E.starve.f1nz?ok("C1 f1≠0 帧="+f1nz):fail(`C1 f1≠0 帧 ${f1nz}≠${E.starve.f1nz}`);}
else if(E.class==="main") ok("C1 无饥饿窗登记（跳过）");
/* C2 */
if(E.class==="main"){const got=cs.pump||0;got===(E.pump??0)?ok("C2 pump="+got):fail(`C2 pump ${got}≠${E.pump??0}`);}
/* C3 */
if(E.w063f_set||E.w063f_clr){const w063=by.W063f||[];
 const set=[...new Set(w063.filter(l=>!(l.pre&0x80)&&(l.post&0x80)).map(l=>"ph$"+l.ph.toString(16)))];
 const clr=[...new Set(w063.filter(l=>(l.pre&0x80)&&!(l.post&0x80)).map(l=>"ph$"+l.ph.toString(16)))];
 const badS=set.filter(s=>!(E.w063f_set||[]).includes(s));
 const badC=clr.filter(s=>!(E.w063f_clr||[]).includes(s));
 (!badS.length&&!badC.length)?ok("C3 bit7 置="+ (set.join(",")||"(无)")+" 清="+(clr.join(",")||"(无)")+" 名册闭合"):fail("C3 名册外 置="+badS+" 清="+badC);}
/* C4 */
if(E.w0422_ph){const w=by.W0422||[];
 const bad=[...new Set(w.map(l=>"ph$"+l.ph.toString(16)))].filter(s=>!E.w0422_ph.includes(s));
 bad.length?fail("C4 W0422 名册外 "+bad.join(",")):ok("C4 W0422 名册闭合 n="+w.length);
 const ms=(k)=>{const m={};for(const l of w)m[l[k]]=(m[l[k]]||0)+1;return m;};
 for(const k of ["pre","post"]) if(E["w0422_"+k]){const g=ms(k),p=E["w0422_"+k];
  sk(g)===sk(p)?ok("C4 W0422 "+k+" 多重集全等"):fail("C4 W0422 "+k+" "+sk(g)+"≠"+sk(p));}}
/* C5 */
if(E.wf1_hist){const h={};for(const l of by.Wf1||[]){const k="ph$"+l.ph.toString(16);h[k]=(h[k]||0)+1;}
 sk(h)===sk(E.wf1_hist)?ok("C5 Wf1 直方全等 n="+(by.Wf1||[]).length):fail("C5 Wf1 "+sk(h)+"≠"+sk(E.wf1_hist));}
/* C6 */
{const p=E.counts||{};const ks=new Set([...Object.keys(p),...Object.keys(cs)]);
 let bad=0;for(const k of ks){const g=cs[k]||0,e=p[k]??null;
  if(e===null){fail(`C6 类型多出 ${k}=${g}`);bad++;}
  else if(g!==e){fail(`C6 计数 ${k} 期望 ${e} 实得 ${g}`);bad++;}}
 !bad&&ok("C6 钉计数双向全等 类型="+Object.keys(p).length);}
/* C7 */
if(E.class==="b"){const land=by.land||[];
 const off=land.filter(l=>l.pc!==E.land_all);
 (land.length===(E.land??land.length)&&!off.length&&land.length===(by.exitRts||[]).length)
  ?ok(`C7 land ${land.length} 全 @`+E.land_all+" 与 exitRts 等数")
  :fail(`C7 land n=${land.length}(钉${E.land}) 偏=${off.length} exitRts=${(by.exitRts||[]).length}`);
 (by.ramrun||[]).length?fail("C7 ramrun 出现 "+(by.ramrun||[]).length):ok("C7 无 ramrun（RAM 区无执行）");
 (by.Wram||[]).length?fail("C7 Wram 出现 "+(by.Wram||[]).length):ok("C7 无 Wram（$1200-$13FF 窗内无写）");
 const tl=L.find(l=>l.t==="tail"); (tl&&tl.WRAMN===0)?ok("C7 tail.WRAMN=0"):fail("C7 tail.WRAMN="+(tl&&tl.WRAMN));
 const r=by.ram12||[]; (r.length===1&&/^f{1024}$/.test(r[0].d))?ok("C7 ram12 全 ff"):fail("C7 ram12 n="+r.length);
 const d0=by.d0exit||[];
 const pin=canon(E.d0exit||[]), got=canon(d0.map(l=>({f:l.f,fev:l.fev,a:l.a,e0:l.e0,e1:l.e1,fdd:l.fdd,cmd:l.cmd})));
 if(!(E.d0exit&&E.d0exit.length)) fail("C7 d0exit 无钉值集（空钉不放行＝P5b149 补的牙）");
 else got===pin?ok("C7 d0exit 逐字段全等 n="+d0.length+"（键序不参与断言）"):fail("C7 d0exit "+got+"≠"+pin);
 let chain=0;for(let i=1;i<d0.length;i++)if(d0[i].fev!==d0[i-1].a)chain++;
 chain===0?ok("C7 fev≡上一笔 a（到达时 $FE 为旧值）"):fail("C7 fev 链断 "+chain);
 const latch=d0.filter(l=>(l.a&0xd0)!==0&&(((l.e0|l.e1)&0xd0)!==l.a));
 latch.length?fail("C7 闩锁边违例 "+JSON.stringify(latch)):ok("C7 闩锁边判据成立（非闩锁笔数="+(d0.filter(l=>(l.a&0xd0)===0).length)+"）");}
/* C8 */
/* P5b150：class b 带声明了 E.cross 却没传 --cross＝七个交叉判据整段不跑且不出一行＝缺参静默跳过；
   与 C7 空钉牙同族，改为报红。main 带不受影响（E.cross 未声明，不进本支）。 */
if(E.class==="b"&&E.cross&&!CROSS)fail("C8 交叉牙未执行：带 "+BAND+" 声明 E.cross="+E.cross+" 但缺 --cross（缺参不放行＝P5b150 补的牙）");
else if(E.class==="b"&&CROSS&&E.cross){const M=fs.readFileSync(CROSS,"utf8").trim().split("\n").map(JSON.parse);
 const mb={};for(const l of M)(mb[l.t]=mb[l.t]||[]).push(l);
 for(const t of ["wait1","hand","d6d0","exit","loop0","ivec","ifrag"]){
  const A=(by[t]||[]).map(l=>l.f).sort((x,y)=>x-y).join(","), B=(mb[t]||[]).map(l=>l.f).sort((x,y)=>x-y).join(",");
  A===B?ok("C8 交叉 "+t+" n="+A.split(",").filter(Boolean).length):fail("C8 交叉 "+t+" 失配");}}
/* C9 */
if(E.class==="boss"){const tl=L.find(l=>l.t==="tail");
 tl&&tl.boots===E.boots?ok("C9 boots="+E.boots):fail("C9 boots="+(tl&&tl.boots));
 const bt=by.boot||[];(bt.length===1&&bt[0].f===E.boot_frame)?ok("C9 boot 行 f="+E.boot_frame):fail("C9 boot 行 "+JSON.stringify(bt.map(l=>l.f)));
 ((by.hand||[]).length===0&&(by.wait1||[]).length>0)?ok("C9 wait1>0 且 hand=0"):fail("C9 hand="+(by.hand||[]).length+" wait1="+(by.wait1||[]).length);}
console.log("TOTAL counts="+JSON.stringify(cs));
process.exit(fails.length?1:0);
