"use strict";
/* P5c15 add16 · 代价测量：让实现②在 io 栅栏处按开总线读数续跑，究竟要付什么
 * ────────────────────────────────────────────────────────────────────────────────
 * 为什么这一批是"量代价"而不是"接上"：add15 把缺口切成两半之后，下一批候选写的是
 *   "要么让 execModel 在 io 栅栏后继续走下去、要么把『②只到栅栏』明写成通道边界——
 *    两者都要先动 LAWBAD.domain 这条判定域一致性不变量＝通道语义变更，得单独一批说清代价再动"。
 * 本批就是那"单独一批"，但它**只量不动**：tools/arithgrid.js 一字未改——本件把工具复制一份、
 * 在临时副本上改五处、跑三遍，于是"付什么代价"成为读数，不是推测。
 *
 * 临时副本上的五处改动（仓库里的工具不受影响）：
 *   M0 加一个探针对象与一个"出口现场摘取"函数（只记账，不加判据）；
 *   M1 模型的 io 栅栏不再抛 IOFENCE，改成按**开总线读数**（＝上一条事务驱动到总线上的那个字节）
 *      返回并续跑，并把锁存推成这条 io 读本身（与机器侧 add14 挂钩同一口径）；
 *   M2 每次模型运行清空探针（与 RUN_IO 同一种清零纪律）；
 *   M3 one() 里"模型续跑失败"（未转写操作码／跑出节点集／步数超预算）改成照记不崩——
 *      否则一台机器一崩，后面所有点连读数都没有；另把探针的第一条 io 读数按 G20 期待的
 *      形状（kind/tx/v）交给 mdIoPred，好让 G20 的注记照旧说话。
 *      ★这一处是**探针对自己的放宽**，不是对通道的建议；
 *   M4/M5 绑定行外加探针读数（M5 必须在 one() 把 md 置 null **之前**摘一份出口现场——
 *      先看一眼 one() 就知道：io 分支里 law=null; md=null; 跑在 IO_LINK.push 前面，
 *      不提前摘就永远只能拿到 null）。
 * 没动的东西＝本批的边界：判定域、82 列编码、golden、G1..G20 的判据表达式一律原样。
 *
 * 三遍跑与断言：
 *   baseline（不改一处）  ：必须全绿＝跑法本身不产生红，否则后面的红都不作数；
 *   beyond（M0..M5）      ：量四件事——
 *      ① 模型能否把机器那几次 io 读**整条**复算出来（地址与值都核，不只是首读）；
 *      ② 续跑之后模型到没到出口、到了又与机器差在哪几列；
 *      ③ 判定域一致性不变量究竟红在哪些闸门（★预言＝G2 与 G20 两处；不红说明我对这条
 *         不变量的理解是错的，本件就该失败）；
 *      ④ 末行「观察=」有没有因为②单独越过栅栏而掉下来（★预言＝纹丝不动：一条判定要两份
 *         实现同时给出出口码，③ 那半没跟上，②单方面走下去不产生判定点）。
 *   control（beyond＋PROBE_BUS=zero）：故意把开总线读数写成 0。若它与 beyond 给出同一份读数，
 *      说明本件的比较是空的 ⇒ 失败。
 * 基线覆盖次数不写死：从 baseline 那遍 stdout 的 G20 注记里现读（"共 N 次实读，模型只覆盖 M 次"）。
 * 用法：node tools/io_fence_beyond_probe.js   （读数自行重定向到 evidence/p5c15_add16_probe.txt）
 *       PROBE_KEEP=1 可把临时副本留在 tools/ 里调试（不入库）。*/
const fs=require("fs"), path=require("path"), os=require("os"), cp=require("child_process");
const TOOL=path.join(__dirname,"arithgrid.js");
/* 临时件必须落在 tools/ 里：arithgrid.js 按 __dirname 定位 workshop 根，放 /tmp 找不到 ROM。*/
const TMP=path.join(__dirname,".fence_beyond_tmp.js");
const hex=(v,n)=>("0000"+(v>>>0).toString(16)).slice(-(n||2));
const hex4=(v)=>hex(v,4);
const SEG=(a)=>a>=0x4000&&a<=0x4014;
const src=fs.readFileSync(TOOL,"utf8");

/* ── 临时副本的五处改动（锚点命中数不是 1 就停，别拿没改到的副本当读数）────────*/
const EDITS=[
 ["M0 探针对象与出口现场摘取",
  "const RUN_IO=[];",
  'const RUN_IO=[];\n/* 探针（add16 代价测量件注入，仓库工具里没有这段）*/\nconst moduleProbe={io:[],err:null};\nfunction probePick(o){ return o?{cls:o.cls,steps:o.steps,status:o.status,sp:o.sp,adv:o.adv&0xff,aOut:o.aOut,xOut:o.xOut,yOut:o.yOut,wface:o.wface.map(hex4).join(","),merged:o.merged.map((s)=>hex4(s.ea)+hex(s.dv)).join(" ")}:null; }'],
 ["M1 模型 io 栅栏改成开总线读数并续跑",
  '    if(at>=MIRROR_TOP) throw Object.assign(new Error("IOFENCE 模型读到 io 区 $"+hex4(at)),\n      {ioPred:{addr:at,v:lastTx.v,kind:lastTx.kind,tx:lastTx.addr}});',
  '    if(at>=MIRROR_TOP){ const bv=process.env.PROBE_BUS==="zero"?0:lastTx.v;\n      moduleProbe.io.push({addr:at,v:bv,latchKind:lastTx.kind,latchAddr:lastTx.addr});\n      lastTx={kind:"read",addr:at,v:bv}; return bv; }'],
 ["M2 每次模型运行清空探针",
  "  const stores=[],tpath=[];",
  "  const stores=[],tpath=[]; moduleProbe.io.length=0; moduleProbe.err=null;"],
 ["M3 续跑失败照记不崩＋把首条 io 读数按 ioPred 形状交出去",
  '    let mdIoPred=null;\n    try{ md=execModel(ctx,ram); }catch(e){ if(/^IOFENCE/.test(e.message)){ modelIo=true;\n        mdIoPred=e.ioPred||null; } else throw e; }   /* 栅栏照旧抛，预测只是顺带交出来 */',
  '    let mdIoPred=null;\n    try{ md=execModel(ctx,ram); }catch(e){ if(/^IOFENCE/.test(e.message)){ modelIo=true;\n        mdIoPred=e.ioPred||null; } else { moduleProbe.err=e.message.slice(0,180); } }\n    if(!mdIoPred&&moduleProbe.io.length){ const q=moduleProbe.io[0];\n      mdIoPred={addr:q.addr,v:q.v,kind:q.latchKind,tx:q.latchAddr}; }'],
 ["M5 在 md 被置 null 之前摘一份出口现场",
  '    if(lawIo||modelIo){ why="io"; OBS_WHY.io=(OBS_WHY.io||0)+1; law=null; md=null;\n      const PP=ram[0x29]|(ram[0x2a]<<8);',
  '    if(lawIo||modelIo){ why="io"; OBS_WHY.io=(OBS_WHY.io||0)+1; const probeMd=md; law=null; md=null;\n      const PP=ram[0x29]|(ram[0x2a]<<8);'],
 ["M4 绑定行外加探针读数并落文件",
  "      IO_LINK.push({k:m.k,P:PP,cls:mm.cls,both:lawIo&&modelIo,\n        reads:RUN_IO.slice(),pred:mdIoPred}); } }",
  '      IO_LINK.push({k:m.k,P:PP,cls:mm.cls,both:lawIo&&modelIo,\n        reads:RUN_IO.slice(),pred:mdIoPred});\n      if(process.env.PROBE_OUT) fs.appendFileSync(process.env.PROBE_OUT,\n        JSON.stringify({k:m.k,P:hex4(PP),cls:mm.cls,reads:RUN_IO.slice(),lawIo:lawIo,modelIo:modelIo,\n          err:moduleProbe.err,mdio:moduleProbe.io.slice(),mmo:probePick(mm),mdo:probePick(probeMd)})+"\\n"); } }']];
const bad=[]; let text=src;
for(const [name,o,nw] of EDITS){ const c=text.split(o).length-1;
  if(c!==1) bad.push("锚点「"+name+"」命中 "+c+" 次（工具形状变了，本件要跟着改）");
  text=text.split(o).join(nw); }
if(bad.length){ process.stdout.write("本件 FAIL：注入未就绪\n"+bad.map((x)=>"  · "+x).join("\n")+"\n");
  process.exitCode=1; } else {
/* ── 三遍跑 ────────────────────────────────────────────────────────────────────*/
function gates(so){ const g={}; const order=[];
  for(const line of so.split("\n")){ const m=line.match(/^(PASS|FAIL) (G\d+[-\w]+)  ([\s\S]*)$/);
    if(m){ g[m[2]]={ok:m[1]==="PASS",note:m[3]}; order.push(m[2]); } }
  return {g:g,order:order}; }
const summaryOf=(so)=>(so.trim().split("\n").filter((x)=>/^points=/.test(x)).pop()||"（没找到汇总行）");
const colOf=(s,name)=>{ const m=s.match(new RegExp(name+"=(\\d+)")); return m?m[1]:"?"; };
function run(tag,mutated,bus){ const rows=path.join(os.tmpdir(),"fb16_"+tag+"_rows.jsonl");
  const out=path.join(os.tmpdir(),"fb16_"+tag+".jsonl");
  fs.writeFileSync(TMP,mutated?text:src);
  try{ fs.writeFileSync(rows,""); }catch(e){ /* 清不掉会让旧读数冒充新的 */ }
  const env=Object.assign({},process.env); env.PROBE_OUT=rows;
  if(bus) env.PROBE_BUS=bus; else delete env.PROBE_BUS;
  const r=cp.spawnSync("node",[TMP,"--out",out],{encoding:"utf8",maxBuffer:1<<28,env:env});
  const rr=[]; let raw=""; try{ raw=fs.readFileSync(rows,"utf8"); }catch(e){ raw=""; }
  for(const line of raw.split("\n")) if(line.trim()) rr.push(JSON.parse(line));
  const G=gates(r.stdout||"");
  return {tag:tag,rc:r.status,so:r.stdout||"",se:r.stderr||"",rows:rr,g:G.g,order:G.order,
    sum:summaryOf(r.stdout||"")}; }
const B=run("baseline",false,null);
const X=run("beyond",true,null);
const C=run("control",true,"zero");
if(process.env.PROBE_KEEP) process.stdout.write("# PROBE_KEEP：临时副本留在 "+TMP+"（调试用，不入库）\n");
else { try{ if(fs.existsSync(TMP)) fs.unlinkSync(TMP); }catch(e){ /* 清不掉也不掩盖判定 */ } }

/* ── 逐行对照 ──────────────────────────────────────────────────────────────────*/
const FIELDS=["cls","steps","status","sp","adv","aOut","xOut","yOut","merged","wface"];
const seq=(xs)=>xs.map((x)=>"$"+hex4(x.addr)+"="+hex(x.v)).join(" ");
function cmp(r){ const seg=r.reads.filter((x)=>SEG(x.addr)), mio=r.mdio.filter((x)=>SEG(x.addr));
  const len=seg.length===mio.length;
  const addrEq=len&&seg.every((x,i)=>x.addr===mio[i].addr);
  const valEq=len&&seg.every((x,i)=>x.v===mio[i].v);
  const diff=r.mdo?FIELDS.filter((k)=>String(r.mmo[k])!==String(r.mdo[k])):null;
  return {P:r.P,nSeg:seg.length,nMd:mio.length,seg:seq(seg),md:seq(mio),
    mmo:r.mmo,mdo:r.mdo,
    addrEq:!!addrEq,valEq:!!valEq,seqEq:!!(addrEq&&valEq),fullIo:r.mdio.length,err:r.err,
    latch:r.mdio.map((x)=>x.latchKind+"$"+hex4(x.latchAddr)).join(" "),
    reached:!!r.mdo,diff:diff,lawIo:r.lawIo,modelIo:r.modelIo}; }
const XB=X.rows.map(cmp), CB=C.rows.map(cmp);
const whyRed=(g)=>((g.note.match(/违例 \d+ [\s\S]{0,260}/g)||[]).join(" ; ")||g.note.slice(0,260));
const sumSeg=(a)=>a.reduce((n,r)=>n+r.nSeg,0), sumMd=(a)=>a.reduce((n,r)=>n+r.nMd,0);
/* 基线覆盖次数不写死：从 baseline 那遍 G20 注记现读 */
const bg=B.g["G20-io-lineage-model-side"];
const baseCov=bg?(bg.note.match(/共 (\d+) 次实读，模型只覆盖 (\d+) 次/)||[null,"?","?"]):["?","?","?"];

/* ── 断言 ──────────────────────────────────────────────────────────────────────*/
const redBase=B.order.filter((id)=>!B.g[id].ok), redX=X.order.filter((id)=>!X.g[id].ok);
const redC=C.order.filter((id)=>!C.g[id].ok);
const A=[]; const ck=(cond,msg)=>{ A.push({ok:!!cond,msg:msg}); if(!cond) bad.push(msg); };
ck(B.rc===0&&redBase.length===0&&B.order.length>0,"baseline 必须 rc=0 且全绿（实测 rc="+B.rc
  +"，闸门 "+B.order.length+" 条，红 "+redBase.length+" 条）＝跑法本身不产生红，否则后面所有红都不作数");
ck(X.order.length===B.order.length&&/^points=/m.test(X.so)&&!X.se.trim()
  &&C.order.length===B.order.length&&/^points=/m.test(C.so)&&!C.se.trim(),
  "beyond/control 必须跑到末尾：闸门条数与汇总行都在、stderr 无栈痕（实测闸门 "
  +X.order.length+"/"+B.order.length+"、"+C.order.length+"/"+B.order.length
  +"，stderr "+(X.se.trim()?"有":"空")+"/"+(C.se.trim()?"有":"空")
  +"）；★rc=1 不算崩——那是『闸门红』的权威退出码，正是本件要量的代价；崩才是问题");
ck(X.rows.length>0&&X.rows.length===C.rows.length,"三遍的绑定行数对得上（beyond "+X.rows.length
  +" 行 / control "+C.rows.length+" 行；0 行＝io 观察点没进绑定表，本件什么都没量到）");
ck(/^(\d+)$/.test(colOf(X.sum,"观察"))&&+colOf(X.sum,"观察")===X.rows.length,
  "探针行数＝末行观察点数（"+X.rows.length+" vs \""+colOf(X.sum,"观察")+"\"）＝量到的是同一批点，"
  +"不是另找了一批好量的；汇总行缺失时这一条必须红，不许恒真");
ck(X.rows.some((r)=>r.mdio.length>0),"beyond 至少有一次模型侧 io 读数（全零＝模型在第一次 io 读之前就断了，整件空转）");
ck(sumSeg(XB)===sumMd(XB)&&sumSeg(XB)>0,"闭合：模型侧段内 io 读次数必须＝机器段内 io 读次数（模型 "
  +sumMd(XB)+" vs 机器 "+sumSeg(XB)+"）＝少算是没覆盖，**多算也是不一致**，不算覆盖得更好");
ck(sumMd(XB)>+baseCov[2],"覆盖次数必须真超过基线那条『共 "+baseCov[1]+" 次实读，模型只覆盖 "
  +baseCov[2]+" 次』（实测 "+sumMd(XB)+"）＝否则『接上②』连自己声称的那件事都没做到");
ck(XB.every((r)=>r.seqEq),"整条复算（址＋值逐次）必须逐点吻合（实测 "+XB.filter((r)=>r.seqEq).length
  +"/"+XB.length+"）＝本件唯一能支持『开总线读数＝上一条事务值』这条规则的读数");
ck(XB.some((r)=>r.reached)||XB.every((r)=>r.err),"要么真有模型跑到出口的样本（"+XB.filter((r)=>r.reached).length
  +" 个），要么每一行都写明中断原因＝不许出现『既没到出口也没说为什么没到』这种第三种情况");
ck(X.g["G2-machine-vs-model"]&&X.g["G2-machine-vs-model"].ok===false,
  "预言③a：判定域一致性必须让 G2-machine-vs-model 红（②越过栅栏、③照旧停＝lawIo≠modelIo）；没红＝我对这条不变量的理解是错的");
ck(X.g["G20-io-lineage-model-side"]&&X.g["G20-io-lineage-model-side"].ok===false,
  "预言③b：G20-io-lineage-model-side 必须红（绑定行的 both 不再是「law 与 model 同时 IOFENCE」）");
ck(colOf(B.sum,"观察")===colOf(X.sum,"观察")&&colOf(X.sum,"观察")!=="?",
  "预言④：末行「观察=」不该因为②单独越栅栏而掉下来（一条判定要两份实现同时给出口码，③那半没跟上）——实测 baseline 观察="+colOf(B.sum,"观察")+" → beyond 观察="+colOf(X.sum,"观察"));
ck(colOf(B.sum,"points")===colOf(X.sum,"points")&&colOf(B.sum,"判定")===colOf(X.sum,"判定"),
  "点数与判定点数也不该动（实测 points "+colOf(B.sum,"points")+"→"+colOf(X.sum,"points")
  +"，判定 "+colOf(B.sum,"判定")+"→"+colOf(X.sum,"判定")+"）＝本件不搬观察点，只量代价");
ck(XB.some((r,i)=>r.seqEq&&!CB[i].seqEq),"对照必须分得清两种开总线规则：存在某一行 beyond 整条吻合而 control（读数写 0）不吻合"
  +"（实测 beyond 整条吻合 "+XB.filter((r)=>r.seqEq).length+"/"+XB.length
  +"，control "+CB.filter((r)=>r.seqEq).length+"/"+CB.length+"）＝否则本件的比较是空的");

/* ── 读数 ──────────────────────────────────────────────────────────────────────*/
const out=[];
out.push("# P5c15 add16 · 「让实现②越过 io 栅栏按开总线读数续跑」的代价读数（重跑：node tools/io_fence_beyond_probe.js）");
out.push("# 本件不改 tools/arithgrid.js：复制副本→改五处（M0 记账／M1 栅栏改开总线并续跑／M2 探针清零／M3 续跑失败照记不崩＋首读按 ioPred 形状交出去／M5 在置 null 前摘出口现场／M4 绑定行外加读数）→跑三遍。");
out.push("# 仓库里的判定域、82 列编码、golden、G1..G20 判据一字未动；两份产物与探针行都落系统临时目录，tapes/ 未被写入。");
out.push("# ★这一批只回答「接上②要付什么」，不回答「那 4 点判没判」——观察列若掉下来，说明本件的注入搬动了判定域，那才是问题。");
out.push("");
out.push("[跑法对照]");
for(const R of [B,X,C]) out.push("  "+R.tag.padEnd(9)+" rc="+R.rc+"  闸门红 "+R.order.filter((id)=>!R.g[id].ok).length
  +"/"+R.order.length+"  探针行 "+R.rows.length+"  "+R.sum);
out.push("");
out.push("[代价①] 让②单独越过栅栏，闸门红集合的变化＝判定域一致性不变量的代价：");
out.push("  baseline 红："+(redBase.length?redBase.join(" "):"（无，"+B.order.length+" 条全绿）"));
out.push("  beyond    红："+(redX.length?redX.join(" "):"（无，"+X.order.length+" 条全绿）")
  +"   新增红："+(redX.filter((id)=>redBase.indexOf(id)<0).join(" ")||"（无）"));
for(const id of redX.filter((x)=>redBase.indexOf(x)<0)) out.push("    · "+id+" 违例原文："+whyRed(X.g[id]));
out.push("  control   红 "+redC.length+" 条 ["+redC.join(" ")+"]（错法另有自己的红法，只作对照不作代价）");
out.push("");
out.push("[代价②] 每个 io 观察点：机器整条 io 读 ⟷ 模型续跑后的整条 io 读（地址与值逐次核）");
out.push("  基线口径（从 baseline 那遍 G20 注记现读，不写死）：共 "+baseCov[1]+" 次实读，模型只覆盖 "
  +baseCov[2]+" 次＝栅栏抛在第一次 io 读上，一次运行只交出首读的预测。");
for(let i=0;i<XB.length;i++){ const r=XB[i], c=CB[i];
  out.push("  k"+X.rows[i].k+" P=$"+r.P+" 机器实读"+r.nSeg+"["+r.seg+"]");
  out.push("      模型（开总线＝上一条事务值）"+(r.err?"续跑中断":(r.reached?"跑到出口":"没到出口也没记原因"))
    +" 段内 io "+r.nMd+"["+r.md+"] 址"+(r.addrEq?"全对":"有差")+" 值"+(r.valEq?"全对":"有差")
    +" 整条"+(r.seqEq?"吻合":"不吻合")+"  锁存来源 "+(r.latch||"（无）")
    +"  io 带整段模型读了 "+r.fullIo+" 次（机器 "+X.rows[i].reads.length+" 次）");
  if(r.err) out.push("      续跑中断原因："+r.err);
  if(r.reached) out.push("      出口现场对比（模型 vs 机器）："+(r.diff.length
    ?"差 "+r.diff.length+" 列 ["+r.diff.map((k)=>k+" 机器"+r.mmo[k]+" ≠ 模型"+r.mdo[k]).join(" | ")+"]"
    :"十列全同（出口类/步数/状态/栈/入口值/三寄存器/存写表/写面）——差别只在「谁给了出口码」"));
  out.push("      control（开总线读数故意写 0）段内 io "+c.nMd+"["+c.md+"] 整条"+(c.seqEq?"吻合":"不吻合")
    +(c.err?" 中断:"+c.err.slice(0,140):"")); }
out.push("");
out.push("[代价③] 覆盖次数汇总：机器段内 io 读 "+sumSeg(XB)+" 次；模型侧 beyond "+sumMd(XB)
  +" 次 / control "+sumMd(CB)+" 次；整条吻合的点数 beyond "+XB.filter((r)=>r.seqEq).length+"/"+XB.length
  +"，control "+CB.filter((r)=>r.seqEq).length+"/"+CB.length
  +"；跑到出口的点数 beyond "+XB.filter((r)=>r.reached).length+"/"+XB.length);
out.push("  读法：模型侧次数**多于**机器段内次数＝模型多算了 io 读（多算也是不一致，不是覆盖得更好）；");
out.push("        次数相同但整条不吻合＝址或值有一样算错，得回到指令流里找。");
out.push("");
const anyErr=[B,X,C].filter((R)=>R.se.trim());
if(anyErr.length){ out.push("[stderr 摘录]");
  for(const R of anyErr) out.push("  "+R.tag+"："+R.se.trim().split("\n").slice(0,3).join(" / ").slice(0,300));
  out.push(""); }
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
if(bad.length){ out.push("本件 FAIL："); for(const x of bad) out.push("  · "+x); }
else out.push("本件 PASS：代价量出来了（见上面三段）；tools/arithgrid.js 与 golden 逐字节未动（本件只读不写它）。");
process.stdout.write(out.join("\n")+"\n");
if(bad.length) process.exitCode=1; }
