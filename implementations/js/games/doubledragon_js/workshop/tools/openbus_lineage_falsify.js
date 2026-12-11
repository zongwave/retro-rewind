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
const G19="G19-io-openbus-lineage", G13="G13-io-domain";
const src=fs.readFileSync(TOOL,"utf8");
const WRONG={
  baseline:{note:"正解（不改一处）：本件先证明跑法本身不产生红",edits:[],expectG13:true},
  offByOne:{note:"血缘复算故意差一：把上一条事务的值 +1 再比（G13 的 eq 记账看不见这一处）",
    edits:[["    if(v!==prev.value) r.bad++;","    if(v!==((prev.value+1)&0xff)) r.bad++;"]],expectG13:true},
  deadWriteHook:{note:"write 包装只转发不记账＝写事务从事务流里消失（挂钩半死）",
    edits:[['    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;\n',""]],expectG13:null},
  noEarlyReturnAccount:{note:"把早退分支改回 add14 之前的原样：非 io 段读不记账",
    edits:[['    if(addr<0x2000||addr>0x4017){ const v=origRead.call(this,addr,constVal);\n      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;\n      return v; }',
      '    if(addr<0x2000||addr>0x4017) return origRead.call(this,addr,constVal);']],expectG13:null},
  nonIoNoAccount:{note:"非 io 段读与写都只计数不记事务（LASTTX 只剩 io 读自己）＝上一条事务退化成前一次 io 读",
    edits:[['      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;',
      '      LASTCNT.read++;'],
      ['    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;',
      '    LASTCNT.write++;']],expectG13:null},
  noAttribution:{note:"撤掉归属赋值（IO_K 永不设）＝血缘证人全归 knull",
    edits:[["  IO_K=ctx.k;","  /* 错法：不归属 */"]],expectG13:null} };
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
  const g19=grab(so,G19), g13=grab(so,G13);
  const why=g19?(g19.note.match(/违例 \d+ \[[^\]]*\]/g)||[]).join(" ; "):"";
  rows.push({name,note:W.note,rc:r.status,g19:g19?g19.ok:"缺席",g13:g13?g13.ok:"缺席",why});
  if(name==="baseline"){ if(r.status!==0) bad.push("baseline 退出码="+r.status+"（跑法本身有问题，后面的红都不作数）");
    if(!g19||g19.ok!==true) bad.push("baseline 的 G19 不是 PASS＝正解本来就不绿，谈何反向验证");
    if(!g13||g13.ok!==true) bad.push("baseline 的 G13 不是 PASS＝同上"); }
  else { if(r.status===0) bad.push(name+"：注入错法之后退出码仍是 0＝G19 抓不住这种错法");
    if(!g19||g19.ok!==false) bad.push(name+"：stdout 里没有 FAIL "+G19+"（或该条根本缺席）");
    if(name==="offByOne"&&(!g13||g13.ok!==true))
      bad.push("offByOne：G13 也跟着红了＝两条通道其实是一条，本件的核心断言不成立"); }
  if(se.trim()) rows[rows.length-1].stderr=se.trim().slice(0,300); }
try{ if(fs.existsSync(TMP)) fs.unlinkSync(TMP); }catch(e){ /* 清不掉也不掩盖判定 */ }
process.stdout.write("# P5c15 add14 · G19-io-openbus-lineage 反向验证读数（node tools/openbus_lineage_falsify.js 原样输出）\n"
  +"# 判据：baseline 必须全绿；每一种错法都必须 rc≠0 且点名 "+G19
  +"；★offByOne 这一行额外要求 "+G13+" 仍 PASS——这就是\"G13 的 dataBus 口径\"与\n"
  +"#   \"G19 的事务流复算口径\"不是一条通道的证人。临时件与本件产物都在系统临时目录，仓库 tapes/ 未被写入。\n");
for(const r of rows){ process.stdout.write("\n["+r.name+"] "+r.note
  +"\n  rc="+r.rc+"  "+G19+"="+(r.g19===true?"PASS":r.g19===false?"FAIL":r.g19)
  +"  "+G13+"="+(r.g13===true?"PASS":r.g13===false?"FAIL":r.g13)
  +"\n  G19 注记里的违例原文："+(r.why||"（无）")+"\n"
  +(r.stderr?"  stderr："+r.stderr+"\n":"")); }
if(bad.length){ process.stdout.write("\n本件 FAIL：\n"+bad.map((x)=>"  · "+x).join("\n")+"\n");
  process.exitCode=1; }
else process.stdout.write("\n本件 PASS：正解全绿，注入的错法各行都被 G19 抓住并点名，"
  +"其中 offByOne 只有 G19 红而 "+G13+" 全绿。\n");
