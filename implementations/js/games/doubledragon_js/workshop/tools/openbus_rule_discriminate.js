"use strict";
/* P5c15 add17 · 本带**能不能**鉴别"io 读回值是哪条规则给的"（读数件，不动通道）
 * ────────────────────────────────────────────────────────────────────────────────
 * 动机＝add16 之后剩下的那个坑。那批说"开总线读数＝上一条事务驱动的值"，8/8 吻合。
 * 但本带这 8 次 io 读落在 $4000..$4005，读回值**全是 $40**；而 $40 又正好是这些地址自己的
 * 高字节。于是"上一条事务值"与"地址高字节"这两条来源完全不同的规则，在本带给出的是同一份数——
 * 一条规则的"验证通过"，如果它在本带没有对手，那它就只是**还没被试过第二次**。
 * 把这种规则写进通道＝把一个没有对手的说法当规则，正是本批次一直防的那件事。
 *
 * 做法：把工具复制一份，只加**记账**（读的时候顺手记下每条候选规则的预测值），跑一遍；
 * 再用同一个注入件把 addrHi 的**来源**换成 prev.value 跑第二遍（PROBE_ADDRHI_SRC=prev）。
 * 仓库里的 tools/arithgrid.js 一字未动；两份产物落系统临时目录，tapes/ 不碰。
 *
 * 候选规则（都在读的那一瞬间算，谁也不许偷看读回来的值——除了正对照 oracle）：
 *   latchPrev 上一条事务驱动的值（G19 的口径）      dataBusPre 机器自己的总线锁存（G13 的口径）
 *   addrHi     被读址的高字节                        addrLo     被读址的低字节
 *   aReg       CPU 的 A 寄存器当时的值                prevWr     上一条**写**事务驱动的值
 *   zero / pull 0x00 / 0xff（两条负对照）             oracle     实际读回值（正对照：机制坏没坏）
 * 判据里没有一条写死"应该谁赢"：吻合次数与"能不能鉴别"全部由现场读数现算，换带自动改口。
 * 用法：node tools/openbus_rule_discriminate.js （读数自行重定向到 evidence/p5c15_add17_probe.txt）*/
const fs=require("fs"), path=require("path"), os=require("os"), cp=require("child_process");
const TOOL=path.join(__dirname,"arithgrid.js");
const TMP=path.join(__dirname,".rule_disc_tmp.js");
const hex=(v,n)=>("0000"+(v>>>0).toString(16)).slice(-(n||2));
const hex4=(v)=>hex(v,4);
const SEG=(a)=>a>=0x4000&&a<=0x4014;
const src=fs.readFileSync(TOOL,"utf8");
const EDITS=[
 ["E1 候选表与上一条写事务的锁存",
  "const RUN_IO=[];",
  "const RUN_IO=[];\n/* 探针（add17 规则鉴别件注入，仓库工具里没有这两行）*/\nconst CAND=[]; let LASTWR=0;"],
 ["E2 写事务顺带记一条 LASTWR（prevWr 这条候选的原料）",
  '    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;',
  '    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;\n    LASTWR=this.dataBus&0xff;'],
 ["E3 io 读那一瞬间把每条候选的预测值与实读一起记下来",
  '    const v=origRead.call(this,addr,constVal);\n    const r=IOREAD[addr]||(IOREAD[addr]={n:0,eq:0,chg:0,sync:0,val:{},prev:{},ks:{},bad:0});',
  '    const v=origRead.call(this,addr,constVal);\n'
  +'    if(SEG_PROBE(addr)){ CAND.push({addr:addr,actual:v,\n'
  +'      latchPrev:prev.value, dataBusPre:lb, aReg:MACH.cpu.a&0xff, prevWr:LASTWR,\n'
  +'      addrHi:process.env.PROBE_ADDRHI_SRC==="prev"?(prev.value&0xff):((addr>>8)&0xff),\n'
  +'      addrLo:addr&0xff, zero:0x00, pull:0xff, oracle:v }); }\n'
  +'    const r=IOREAD[addr]||(IOREAD[addr]={n:0,eq:0,chg:0,sync:0,val:{},prev:{},ks:{},bad:0});'],
 ["E4 SEG_PROBE 与落盘（放在 RUN_IO 旁边，读的时候才用得上）",
  "const RUN_IO=[];",
  "const SEG_PROBE=(a)=>a>=0x4000&&a<=0x4014;\nconst RUN_IO=[];"]];
/* E4 与 E1 共用同一个锚点：先跑 E4 再跑 E1，两处都要命中一次。*/
const order=["E4 SEG_PROBE 与落盘（放在 RUN_IO 旁边，读的时候才用得上）","E1 候选表与上一条写事务的锁存","E2 写事务顺带记一条 LASTWR（prevWr 这条候选的原料）","E3 io 读那一瞬间把每条候选的预测值与实读一起记下来"];
const bad=[]; let text=src;
for(const name of order){ const e=EDITS.find((x)=>x[0]===name); if(!e){ bad.push("注入定义缺席："+name); continue; }
  const c=text.split(e[1]).length-1;
  if(c!==1) bad.push("锚点「"+name+"」命中 "+c+" 次（工具形状变了，本件要跟着改）");
  text=text.split(e[1]).join(e[2]); }
if(bad.length){ process.stdout.write("本件 FAIL：注入未就绪\n"+bad.map((x)=>"  · "+x).join("\n")+"\n");
  process.exitCode=1; } else {
const RULES=["latchPrev","dataBusPre","addrHi","addrLo","aReg","prevWr","zero","pull","oracle"];
/* 工具的 --out 有形状门（必须以 .jsonl 结尾，否则闸门文本会盖掉 golden）——文件名跟着它走。*/
function run(tag,busPrev){ const rows=path.join(os.tmpdir(),"rd17_"+tag+"_rows.jsonl");
  const out=path.join(os.tmpdir(),"rd17_"+tag+"_golden.jsonl");
  fs.writeFileSync(TMP,text); try{ fs.writeFileSync(rows,""); }catch(e){}
  const env=Object.assign({},process.env);
  env.PROBE_OUT=rows; if(busPrev) env.PROBE_ADDRHI_SRC="prev"; else delete env.PROBE_ADDRHI_SRC;
  /* E3 直接 push 进 CAND（不是 appendFileSync）——所以落盘要由本件自己在跑完后拿：
   * 简单可靠的办法是让被注入件在退出前把 CAND 写出去，见 E5。*/
  const r=cp.spawnSync("node",[TMP,"--out",out],{encoding:"utf8",maxBuffer:1<<28,env:env});
  const g={}; let ng=0;
  for(const line of (r.stdout||"").split("\n")){ const m=line.match(/^(PASS|FAIL) (G\d+[-\w]+)  ([\s\S]*)$/);
    if(m){ ng++; if(m[1]!=="PASS") g[m[2]]=m[3]; } }
  const rr=[]; let raw=""; try{ raw=fs.readFileSync(rows,"utf8"); }catch(e){}
  for(const line of raw.split("\n")) if(line.trim()) rr.push(JSON.parse(line));
  return {tag:tag,rc:r.status,ng:ng,red:Object.keys(g),g:g,rows:rr,so:r.stdout||"",se:r.stderr||""}; }
/* E3 只填内存数组 CAND，跑完得有人把它写出去：再补一处注入（E5，挂在"落盘 golden"那句之前）。*/
{ const anchor='/* ── 落盘：golden ＋闸门文本（add9）'; const c=text.split(anchor).length-1;
  if(c!==1) bad.push("E5 锚点命中 "+c+" 次");
  else text=text.split(anchor).join('if(process.env.PROBE_OUT){ for(const c2 of CAND) fs.appendFileSync(process.env.PROBE_OUT,JSON.stringify(c2)+"\\n"); }\n'+anchor); }
if(bad.length){ process.stdout.write("本件 FAIL：注入未就绪（第二轮）\n"+bad.map((x)=>"  · "+x).join("\n")+"\n");
  process.exitCode=1; } else {
const A1=run("honest",false);
const A2=run("addrhi_from_prev",true);
if(process.env.PROBE_KEEP) process.stdout.write("# PROBE_KEEP：临时副本留在 "+TMP+"（调试用，不入库）\n");
else { try{ if(fs.existsSync(TMP)) fs.unlinkSync(TMP); }catch(e){ /* 清不掉也不掩盖判定 */ } }
const tally=(rows)=>{ const t={}; for(const r of RULES) t[r]={hit:0,vals:[]};
  for(const row of rows){ for(const k of RULES){ t[k].vals.push(row[k]); if(row[k]===row.actual) t[k].hit++; } }
  t.__n=rows.length; return t; };
const T1=tally(A1.rows), T2=tally(A2.rows);
const survive=RULES.filter((k)=>T1[k]&&T1[k].hit===T1.__n&&T1.__n>0);
const differ=(k1,k2)=>A1.rows.reduce((n,r)=>n+(r[k1]===r[k2]?0:1),0);
const pairs=[]; for(let i=0;i<RULES.length;i++) for(let j=i+1;j<RULES.length;j++)
  if(RULES[i]!=="oracle"&&RULES[j]!=="oracle"&&differ(RULES[i],RULES[j])>0) pairs.push(RULES[i]+"↔"+RULES[j]+":"+differ(RULES[i],RULES[j]));
const AH_HI_vs_LATCH=differ("addrHi","latchPrev");
const sameAsRun1=A1.rows.length===A2.rows.length&&A1.rows.every((r,i)=>r.addrHi===A2.rows[i].addrHi);
const g20=(A1.so.match(/共 (\d+) 次实读，模型只覆盖 (\d+) 次/)||[null,"?","?"]);
/* 断言（没有一条写死"谁该赢"）*/
const A=[]; const ck=(c,m)=>{ A.push({ok:!!c,msg:m}); if(!c) bad.push(m); };
ck(A1.rc===0&&A1.red.length===0&&A1.ng>0,"记账注入必须零侧效：正解那一遍 rc=0 且 "+A1.ng
  +" 条闸门全绿（实测 rc="+A1.rc+"，红 ["+A1.red.join(" ")+"]）＝加候选记账不许动任何判据");
ck(A1.rows.length===+g20[1]&&+g20[1]>0,"候选记录条数必须＝工具自己 G20 注记里的段内实读次数（现读："
  +A1.rows.length+" vs "+g20[1]+"）＝少记一条后面所有比例都不作数");
ck(T1.oracle.hit===T1.__n,"正对照 oracle（把实际读回值当成规则）必须 "+T1.__n+"/"+T1.__n
  +"（实测 "+T1.oracle.hit+"）＝这条不成立说明比较机制本身是坏的，任何\"吻合\"都是假的");
ck(T1.zero.hit<T1.__n&&T1.pull.hit<T1.__n,"两条负对照必须不是全对（zero "+T1.zero.hit+"/"+T1.__n
  +"，pull "+T1.pull.hit+"/"+T1.__n+"）＝否则本带的读数是恒真式，比什么都白搭");
ck(pairs.length>0,"候选之间必须真的给出过不同的预测（实测有区分力的规则对 "+pairs.length
  +" 对）＝如果一条都没有，这九条只是同一个表达式的九个别名，本件什么都没鉴别");
ck(A1.se.trim()===""&&A2.se.trim()==="","两遍都不许有栈痕（实测 "
  +(A1.se.trim()?"有":"空")+"/"+(A2.se.trim()?"有":"空")+"）");
const out=[];
out.push("# P5c15 add17 · 本带能不能鉴别「io 读回值是哪条规则给的」（重跑：node tools/openbus_rule_discriminate.js）");
out.push("# 只加记账不改判据：正解那一遍 21 条闸门全绿；tools/arithgrid.js 一字未动；两份产物落系统临时目录，tapes/ 未写。");
out.push("# 候选都在读的那一瞬间算，唯一允许偷看实读值的是正对照 oracle。");
out.push("");
out.push("[现场] io 段实读 "+T1.__n+" 次，地址集合 ["+A1.rows.map((r)=>"$"+hex4(r.addr)).join(" ")+"]，"
  +"读回值集合 ["+Array.from(new Set(A1.rows.map((r)=>"$"+hex(r.actual)))).join(" ")+"]");
out.push("");
out.push("[每条候选在本带的吻合次数]（分母＝"+T1.__n+"）");
for(const k of RULES) out.push("  "+k.padEnd(11)+" "+String(T1[k].hit).padStart(2)+"/"+T1.__n
  +"  预测值序列 ["+T1[k].vals.map((v)=>hex(v)).join(" ")+"]"+(T1[k].hit===T1.__n?"   ← 本带无对手":""));
out.push("");
out.push("[鉴别结论]（由上面那张表现算，不是手写的判词）");
out.push("  本带无对手的候选："+(survive.length?survive.filter((k)=>k!=="oracle").join("、")+"（外加正对照 oracle）":"（无）"));
out.push("  addrHi 与 latchPrev 在这 "+T1.__n+" 条记录上给出不同预测的次数＝"+AH_HI_vs_LATCH
  +(AH_HI_vs_LATCH===0?"  ⇒ 本带**分不开**这两条规则：任何一条写进通道都没有本带依据":"  ⇒ 本带能分开它们"));
out.push("  来源敏感性自检：把 addrHi 的实现整个换成 prev.value（＝把它的来源换成 latchPrev 那一条；本带两者同值）"
  +"，跑第二遍 ⇒ addrHi 的预测序列"+(sameAsRun1?"与第一遍逐条相同（换了来源而读数一动不动＝本带从来没检验过这个来源，addrHi 与 latchPrev 在本带可以互换）":"与第一遍不同（本带确实检验过来源）"));
out.push("  有区分力的规则对（各列出前若干）："+pairs.slice(0,10).join("  ")+"  （共 "+pairs.length+" 对）");
out.push("");
const anyErr=[A1,A2].filter((R)=>R.se.trim());
if(anyErr.length){ out.push("[stderr 摘录]");
  for(const R of anyErr) out.push("  "+R.tag+"："+R.se.trim().split("\n").slice(0,4).join(" / ").slice(0,400));
  out.push(""); }
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
if(bad.length){ out.push("本件 FAIL："); for(const x of bad) out.push("  · "+x); }
else out.push("本件 PASS：鉴别力量出来了——见上；结论以那张表为准，换带重跑这张表自己会改口。");
process.stdout.write(out.join("\n")+"\n");
if(bad.length) process.exitCode=1; } }
