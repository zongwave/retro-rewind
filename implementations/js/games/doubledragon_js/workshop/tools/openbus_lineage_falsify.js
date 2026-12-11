"use strict";
/* P5c15 add14 · G19-io-openbus-lineage 的反向验证件（对照组必须是能跑的东西，不是转述）
 * ────────────────────────────────────────────────────────────────────────────────
 * 为什么要单独一个件：清单第⑪条——"对照组不许由生产者 docstring 转述，必须是能重跑、
 * 断言不过非零退出的入库件"（add12 的 io_latch_probe.js 是同一形状）。
 * 做法：把 tools/arithgrid.js 复制一份，按错法改**一处**，跑它，逐条断言
 *   ① 退出码非零；② stdout 里有 `FAIL G19-io-openbus-lineage`；③ 把 G19 注记里的"违例"原文抓出来
 *      印在本件输出里——只说"红了"不算证据，得说清**因为什么红**。
 * ★ 其中 offByOne 这一行是本件存在的全部理由：错法只改血缘复算，G13 的 eq 记账碰不到，
 *   于是 G13 必须**仍然 PASS** 而 G19 红 ⇒ 证明两条通道确实不是一条。这一条不成立本件非零退出。
 * ★ 临时件必须落在 tools/ 目录里：arithgrid.js 按 __dirname 定位 workshop 根，放 /tmp 找不到 ROM。
 *   两个产物（golden／闸门文本）一律 --out 到 os.tmpdir()，不碰仓库里的 tapes/。
 * 用法：node tools/openbus_lineage_falsify.js      （读数自行重定向到 evidence/p5c15_add14_falsify.txt）*/
const fs=require("fs"), path=require("path"), os=require("os"), cp=require("child_process");
const TOOL=path.join(__dirname,"arithgrid.js");
const TMP=path.join(__dirname,".ol_falsify_tmp.js");
const G19="G19-io-openbus-lineage", G13="G13-io-domain", G20="G20-io-lineage-model-side";
/* 每行两个清单：mustFail＝这条错法必须点名的闸门；mustPass＝这些闸门必须照旧绿。
 * 两边都查，才分得清"抓得住"与"整条通道一起崩"——后者不算证人（baseline 行就是这条的对照）。*/
const src=fs.readFileSync(TOOL,"utf8");
const WRONG={
  baseline:{note:"正解（不改一处）：本件先证明跑法本身不产生红",edits:[],mustFail:[],mustPass:[G13,G19,G20]},
  offByOne:{note:"血缘复算故意差一：把上一条事务的值 +1 再比（G13 的 eq 记账看不见这一处）",
    edits:[["    if(v!==prev.value) r.bad++;","    if(v!==((prev.value+1)&0xff)) r.bad++;"]],
    mustFail:[G19],mustPass:[G13,G20]},
  deadWriteHook:{note:"write 包装只转发不记账＝写事务从事务流里消失（挂钩半死）",
    edits:[['    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;\n',""]],mustFail:[G19],mustPass:[G13,G20]},
  noEarlyReturnAccount:{note:"把早退分支改回 add14 之前的原样：非 io 段读不记账",
    edits:[['    if(addr<0x2000||addr>0x4017){ const v=origRead.call(this,addr,constVal);\n      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;\n      return v; }',
      '    if(addr<0x2000||addr>0x4017) return origRead.call(this,addr,constVal);']],
    mustFail:[G19],mustPass:[G13,G20]},
  nonIoNoAccount:{note:"非 io 段读与写都只计数不记事务（LASTTX 只剩 io 读自己）＝上一条事务退化成前一次 io 读",
    edits:[['      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;',
      '      LASTCNT.read++;'],
      ['    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;',
      '    LASTCNT.write++;']],mustFail:[G19],mustPass:[G13,G20]},
  noAttribution:{note:"撤掉归属赋值（IO_K 永不设）＝血缘证人全归 knull",
    edits:[["  IO_K=ctx.k;","  /* 错法：不归属 */"]],mustFail:[G19],mustPass:[G13,G20]},
  modelLatchLow:{note:"模型侧锁存故意停在指针**低**字节上（机器那条其实是高字节 $2A）＝模型以为的上一条事务不是机器的那个",
    edits:[['        const hi=ram[(o.zp+1)&0xff]; lastTx={kind:"read",addr:(o.zp+1)&0xff,v:hi};',
      '        const hi=ram[(o.zp+1)&0xff]; lastTx={kind:"read",addr:o.zp,v:lo};']],
    mustFail:[G20],mustPass:[G13,G19]},
  runIoNoReset:{note:"逐次运行清单不清零＝绑定表把别人那次的 io 读也算进本行",
    edits:[["  RUN_IO.length=0;",""]],mustFail:[G20],mustPass:[G13,G19]} };
const rows=[]; const bad=[];
function grab(stdout,id){ const m=stdout.match(new RegExp("(PASS|FAIL) "+id.replace(/[-]/g,"\\$&")
  +"  (.*)")); return m?{ok:m[1]==="PASS",note:m[2]}:null; }
for(const name of Object.keys(WRONG)){ const W=WRONG[name];
  let text=src;
  for(const [o,nw] of W.edits){ const c=text.split(o).length-1;
    if(c!==1){ bad.push(name+"：错法锚点命中 "+c+" 次（工具形状变了，本件要跟着改）"+o.slice(0,60)); }
    text=text.split(o).join(nw); }
  if(bad.length) break;
  fs.writeFileSync(TMP,text);
  const out=path.join(os.tmpdir(),"ol_falsify_"+name+".jsonl");
  const r=cp.spawnSync("node",[TMP,"--out",out],{encoding:"utf8",maxBuffer:1<<28});
  const so=r.stdout||"", se=r.stderr||"";
  const got={}; for(const id of [G13,G19,G20]){ const g=grab(so,id); got[id]=g?g.ok:"缺席"; }
  const named=(W.mustFail.slice().concat(W.mustPass)).map((id)=>{ const g=grab(so,id);
    return {id:id,ok:g?g.ok:false,note:g?g.note:""}; });
  const why=named.filter((x)=>!x.ok).map((x)=>x.id+" 违例原文："+
    ((x.note.match(/违例 \d+ \[[^\]]*\]/g)||[]).join(" ; ")||"（该条缺席）")).join(" ｜ ");
  rows.push({name,note:W.note,rc:r.status,got:got,why:why});
  if(name==="baseline"&&r.status!==0)
    bad.push("baseline 退出码="+r.status+"（跑法本身有问题，后面所有红都不作数）");
  for(const id of W.mustPass) if(name!=="baseline"&&got[id]!==true)
    bad.push(name+"：应当照旧 PASS 的 "+id+" 变成 "+got[id]
      +"＝错法串味／整条通道一起崩，这一行不算任何闸门的证人");
  for(const id of W.mustFail){ if(r.status===0) bad.push(name+"：注入错法之后退出码仍是 0");
    if(got[id]!==false) bad.push(name+"：stdout 里没有 FAIL "+id+"（值="+got[id]+"）＝这条闸门抓不住该错法"); }
  if(se.trim()) rows[rows.length-1].stderr=se.trim().slice(0,300); }
try{ if(fs.existsSync(TMP)) fs.unlinkSync(TMP); }catch(e){ /* 清不掉也不掩盖判定 */ }
process.stdout.write("# P5c15 add14/add15 · io 开总线血缘（G19）与模型侧总线锁存（G20）的反向验证读数"
  +"（重跑：node tools/openbus_lineage_falsify.js）\n"
  +"# 判据：baseline 必须全绿；每一行都必须 rc≠0 并点名**它自己那一个**闸门，其余闸门照旧 PASS"
  +"（串味＝整条通道一起崩，那一行不算任何闸门的证人）。\n"
  +"# ★offByOne：只把 G19 的复算改成 prev.value+1 ⇒ "+G13+" 仍 PASS 而 "+G19+" 红"
  +"＝\"G13 比 dataBus\"与\"G19 比事务流复算\"不是一条通道。\n"
  +"# ★modelLatchLow／runIoNoReset（add15 给 "+G20+" 加的）：前者让模型侧锁存停在指针低字节上"
  +"（机器那条其实是高字节），后者让逐次清单不清零（绑定表把别人那次的 io 读算进本行）⇒ 两行都只红 G20。\n"
  +"# 临时件与本件产物都在系统临时目录，仓库 tapes/ 未被写入。\n");
for(const r of rows){ process.stdout.write("\n["+r.name+"] "+r.note
  +"\n  rc="+r.rc+"  G13="+(r.got[G13]===true?"PASS":r.got[G13]===false?"FAIL":r.got[G13])
  +"  G19="+(r.got[G19]===true?"PASS":r.got[G19]===false?"FAIL":r.got[G19])
  +"  G20="+(r.got[G20]===true?"PASS":r.got[G20]===false?"FAIL":r.got[G20])
  +"\n  红的闸门把违例原文印在这里："+(r.why||"（无）")+"\n"
  +(r.stderr?"  stderr："+r.stderr+"\n":"")); }
if(bad.length){ process.stdout.write("\n本件 FAIL：\n"+bad.map((x)=>"  · "+x).join("\n")+"\n");
  process.exitCode=1; }
else process.stdout.write("\n本件 PASS：正解全绿；每一行错法都只红它自己那一个闸门并被点名，"
  +"其余闸门照旧 PASS（offByOne 只有 G19 红、modelLatchLow 与 runIoNoReset 只有 G20 红）。\n");
