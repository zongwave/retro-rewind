"use strict";
/* P5b46 写形态表（`decayreach_static.census()` 的 `F`）回改的影响面量化（纯静态，零机器启动）
 *
 * 来路：P5b45 发现已发表 `census()` 的 `F` 表缺 opcode（那批顺手量化了 `$0432/$0433/$0434/$0435`
 * 与 `$0034/$0035/$003c/$003d/$063f` 九个地址），并把"回改 F 表＋重录受影响钉值"留给本批。
 * 本工具只做**审计与验收**，不改 `F` 表本身（表的回改落在 `decayreach_static.js`）：它负责回答三个问题——
 *   [Q1] 正确的写形态集合是什么？⇒ 不手写清单，直接由**本仓库自己的 6502 反汇编表**
 *        （`core/cpu/mos6502.js` 的 `SPEC`，经 `paramlife_static.dec`）逐 opcode 推导；
 *   [Q2] 回改会影响哪些已发表的数？⇒ 穷举 `census()` 的全部已发表调用点及其地址，逐地址给
 *        旧/新站点集合与三种口径的计数（全量／已证且对齐／再按 station_guard 的 WRC 词表筛）；
 *   [Q3] 旧表里有没有**错的**条目（不只是"缺"）？⇒ 逐条核对 `F` 的 `mn`/`md` 与解码器是否一致。
 * 口径纪律：
 *   ① 两侧表都从**源文件里的 `F` 字面量解析**得到，不手抄数字：
 *        `FLIVE` ＝当前文件的表；`FOLD` ＝基线表（`--baseline-src`，回改后须喂回改前的源，
 *        取法＝`git show HEAD:…/tools/decayreach_static.js`）。未喂基线时基线退化成当前表，
 *        新旧对照变空集 ⇒ 受影响面判据 C6 降为 OBS，不占退出码。
 *      并且每次运行都拿 `decayreach_static.census()` 的真实输出做**逐地址等式核对**
 *      （复刻保真证人 C4），并据"当前表 ≡ 解码器推导表？"打印当前文件处于回改前还是回改后。
 *   ①b 判据状态由 `--expect` 显式声明（fixed／unfixed），工具核对声明与实测是否一致——
 *      声明写在命令行上，跑错一侧会直接红，不会靠读输出猜。
 *   ② 等式核对只比站点身份字段（物理址＋opcode＋寻址形态＋归属＋对齐），不比 `src`
 *      （值来源归属由另一个模块 `callerparam_static` 给，本批不动它，也不替它背书）。
 *   ③ 交叉验证的对照数**不手抄**：直接解析已交付证据文件 `evidence/p5b45_main_a.txt`。
 * 纪律：零规则落地——不命名 R-MOVE-2、不接 `Game::tick()`、不改 Rust、不动 golden/idiom/契约/通道；
 *   本工具运行期间不写任何已发表文件（只在 `--dump-snapshot` 时写指定的快照档）。
 */
const fs=require("fs"),path=require("path");
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const P=SS.P;
const WRC=new Set(["STA","STX","STY","INC","DEC","ASL","LSR","ROL","ROR"]);
const MV=(f)=>process.argv.indexOf(f)>=0;
/* 开关取值两种写法都收：`--expect unfixed` 与 `--expect=unfixed`。
 * 首版只认空格分隔那种，`--expect=unfixed` 会被静默忽略、退化成默认值 fixed，
 * 于是"回改前"那一档自证跑出了 C1 红——又一个判据读不到声明的例子。*/
const ARGV=(f,d)=>{ const a=process.argv; const i=a.indexOf(f); if(i>=0) return a[i+1];
  const pfx=f+"="; for(const x of a) if(x.startsWith(pfx)) return x.slice(pfx.length); return d; };
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).toUpperCase().padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const LOG=(ph)=>((((ph>>13)&1)?0xA000:0x8000)+(ph&0x1FFF));
/* 解码器现场：反汇编表按字节取值，需要一个放操作数的落点。
 * 用 PRG 末尾 4 字节做 scratch，**每次解码立刻还原**——`census()` 要扫全 PRG，
 * 残留一个合成字节就可能凭空多出一条站点，所以还原属于口径而不是洁癖。*/
const SCR=P.length-4;
const decOp=(op)=>{ const save=[P[SCR],P[SCR+1],P[SCR+2],P[SCR+3]];
  P[SCR]=op; P[SCR+1]=0; P[SCR+2]=0; let d; try{ d=SS.dec(SCR); }finally{ save.forEach((v,i)=>{P[SCR+i]=v;}); }
  return d; };
const isMemWrite=(d)=>WRC.has(String(d.mn).toUpperCase())&&d.md!=="c";
/* 解码器寻址码 → census 的 md 词表（"a"=abs "A"=abs,X "B"=abs,Y "z"=zp "X"=zp,X "Y"=zp,Y "I"=(zp,X) "J"=(zp),Y）*/
const MD_OF={a:"abs",A:"absX",B:"absY",z:"zp",X:"zpX",Y:"zpY",I:"(zp,X)",J:"(zp),Y"};

/* ── [S1] 已发表 F 表的机械审计 ───────────────────────────────────────────── */
const DRFILE=path.join(__dirname,"decayreach_static.js");
/* 表从**源文件的字面量**解析，两处各解析各的：
 *   FLIVE ＝当前文件里的表（回改后就是新表）；
 *   FOLD  ＝基线文件里的表。基线默认＝当前文件（＝还没回改时，两者相同），
 *           回改之后必须用 `--baseline-src <回改前的源文件>` 把旧表喂进来——
 *           旧表从 `git show HEAD:tools/decayreach_static.js` 取，**不手抄**。*/
const parseF=(file)=>{ const s=fs.readFileSync(file,"utf8");
  const m=s.match(/\nconst F=\{([\s\S]*?)\};/);
  if(!m) throw new Error("解析不到 F 字面量："+file+"（改版了吗？）");
  const o={}; for(const mm of m[1].matchAll(/0x([0-9a-fA-F]{2}):\["(\w+)","([^"]+)"\]/g))
    o[parseInt(mm[1],16)]={mn:mm[2],md:mm[3]};
  return o; };
const FLIVE=parseF(DRFILE);
/* 变异开关一律**前置到审计之前**落到表上：挂在审计／扫描之后改的表不会被任何判据看到，
 * 那正是 P5b44 记过的构造性空变异（变异开关指向的字节必须在判据读取之前改变）。*/
const MUTS=[];
if(MV("--mv-add1c")){ FLIVE[0x1c]={mn:"INC",md:"absX"};
  MUTS.push("--mv-add1c：把旧表里那条假形态 0x1c（解码器＝nop $xxxx,X）塞回当前表"); }
const MISLABEL=ARGV("--mv-mislabel",null);
if(MISLABEL!==null){ const op=parseInt(MISLABEL,16);
  if(!FLIVE[op]) throw new Error("--mv-mislabel "+MISLABEL+"：当前表里没有这个 opcode，改不动");
  FLIVE[op]={mn:"STA",md:"abs"};
  MUTS.push("--mv-mislabel：把 "+hex2(op)+" 的声明改成 STA abs（mn/md 与解码器不符，但匹配地址不变）"); }
const FLIVEKEYS=Object.keys(FLIVE).map(Number).sort((a,b)=>a-b);
const BASESRC=MV("--mv-nobaseline")?DRFILE:ARGV("--baseline-src",DRFILE);
let FOLD=BASESRC===DRFILE?FLIVE:parseF(BASESRC);
if(MV("--mv-nobaseline")){ FOLD=FLIVE; MUTS.push("--mv-nobaseline：忽略 --baseline-src，把基线退化成当前表（验收 C6 的 OBS 降级）"); }
if(MUTS.length) L("[变异] 已落到表上（先于 [S1] 审计）："+MUTS.join("　"));
const FOLDKEYS=Object.keys(FOLD).map(Number).sort((a,b)=>a-b);
const EXPECT=ARGV("--expect","fixed");   /* fixed＝表已与解码器对齐；unfixed＝回改前那一版 */
if(EXPECT!=="fixed"&&EXPECT!=="unfixed") throw new Error("--expect 只能是 fixed／unfixed，收到 "+EXPECT);
const DECODED={}; for(let op=0;op<256;op++){ const d=decOp(op); if(isMemWrite(d)) DECODED[op]={mn:String(d.mn).toUpperCase(),md:MD_OF[d.md]||("解码器码"+d.md),len:d.len}; }
const DECKEYS=Object.keys(DECODED).map(Number).sort((a,b)=>a-b);
const CLS={吻合:[],非内存写:[],标签错:[],缺失:[]};
for(const op of FLIVEKEYS){ const e=FLIVE[op], d=decOp(op);
  if(d.md==="c"||!WRC.has(String(d.mn).toUpperCase())){ CLS.非内存写.push({op,mn:String(d.mn).toUpperCase(),md:d.md,len:d.len,
      why:"解码器＝"+d.mn+" "+d.md+"（len "+d.len+"，解码器寻址码 c＝累加器／m＝隐含）＝不写内存；F 里这条"
      +(d.len>1?"会被当成 "+d.len+" 字节指令扫描＝假形态，真的会往站点清单里塞东西":"长度 1、取不到基址，永不出站＝死条目")}); continue; }
  const want={mn:String(d.mn).toUpperCase(),md:MD_OF[d.md]};
  if(e.mn===want.mn&&e.md===want.md) CLS.吻合.push({op,...want});
  else CLS.标签错.push({op,claim:e.mn+" "+e.md,real:d.mn+" "+d.md+(want.md?("（应记作 "+want.mn+" "+want.md+"）"):"")+" len "+d.len}); }
for(const op of DECKEYS) if(!FLIVE[op]) CLS.缺失.push({op,...DECODED[op]});   /* 审计对象＝当前表 */
L("== P5b46 写形态表回改的影响面量化 ==");
L("[S1] 当前文件 F 表逐条审计（opcode 语义取自本仓库 core/cpu/mos6502.js 的 SPEC，不手写清单）");
L("   当前表条目 "+FLIVEKEYS.length+" 条（基线表 "+FOLDKEYS.length+" 条）；解码器认定的写形态 opcode（WRC 词族且非累加器形）"+DECKEYS.length+" 条");
L("   分类（对象＝当前表 "+FLIVEKEYS.length+" 条）：吻合 "+CLS.吻合.length+"／非写指令条目 "+CLS.非内存写.length+"／标签错 "+CLS.标签错.length+"／缺失 "+CLS.缺失.length);
for(const e of CLS.标签错) L("     ★标签错 "+hex2(e.op)+"  F 记作 "+e.claim+"，解码器＝"+e.real);
for(const e of CLS.非内存写) L("     ★非写指令条目 "+hex2(e.op)+"  F 记作 "+FLIVE[e.op].mn+" "+FLIVE[e.op].md+"，"+e.why);
for(const e of CLS.缺失) L("     缺失 "+hex2(e.op)+"  "+e.mn+" "+e.md);
if(BASESRC!==DRFILE) L("   基线表来自 "+ARGV("--baseline-src",DRFILE)+"（"+FOLDKEYS.length+" 条）　当前文件表 "+FLIVEKEYS.length+" 条");
else L("   ★未给 --baseline-src ⇒ 基线＝当前文件，[S3] 的新旧对照会退化成空集（回改后必须喂基线，见 C6）");
/* 非写指令条目里，真正**会出站**的那些（2/3 字节寻址）＝假形态来源 */
const FAKE=CLS.非内存写.filter((e)=>e.len>1);
/* ── [S2] 建议表＝解码器推导；并与 P5b45 独立写的 WF 表逐 opcode 对比 ───────── */
const P45=path.join(__dirname,"idx434_forensics.js");
const WF={};
for(const m of fs.readFileSync(P45,"utf8").matchAll(/0x([0-9a-fA-F]{2}):\["(\w+)","([^"]+)"\]/g))
  WF[parseInt(m[1],16)]=m[2]+" "+m[3];
const WFKEYS=Object.keys(WF).map(Number).sort((a,b)=>a-b);
const onlyDec=DECKEYS.filter((o)=>!WF[o]), onlyWF=WFKEYS.filter((o)=>!DECODED[o]);
const mdMismatch=WFKEYS.filter((o)=>DECODED[o]&&(DECODED[o].mn+" "+DECODED[o].md)!==WF[o]);
L("[S2] 建议表（＝解码器推导的 "+DECKEYS.length+" 项）与 P5b45 独立写的 WF 表（"+WFKEYS.length+" 项）对比");
L("   只在解码器侧="+onlyDec.map(hex2).join(",")+"　只在 WF 侧="+onlyWF.map(hex2).join(",")+"　mn/md 不符="+mdMismatch.map(hex2).join(","));
const SUGGEST={}; for(const op of DECKEYS) SUGGEST[op]=DECODED[op];
/* 变异：建议表摘掉一个 opcode ⇒ 只应打到交叉验证 C3（它比的是新表侧读数）。
 * 必须在这里摘：[S3] 新列与 [S5] 新表侧都在这之后跑，摘晚了判据看不到。*/
const dropOp=ARGV("--mv-dropop",null);
if(dropOp!==null){ const op=parseInt(dropOp,16);
  if(!SUGGEST[op]) throw new Error("--mv-dropop "+dropOp+"：建议表里没有这个 opcode，改不动");
  delete SUGGEST[op];
  MUTS.push("--mv-dropop "+dropOp+"：建议表摘掉 "+hex2(op));
  L("[变异] 建议表摘掉 "+hex2(op)+"（该 opcode 的站点将从 [S3] 新列与 [S5] 新表侧一起消失）"); }
/* ── 站点扫描（本地复刻 census 的匹配部分；等式核对见 S6）──────────────────── */
const alignedOf=(r)=>{ const s=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d&&d.len>0)) break; s.add(p); p+=d.len; } } return s; };
const ALIGNC=new Map();
const alignedCached=(r)=>{ if(!ALIGNC.has(r.name)) ALIGNC.set(r.name,alignedOf(r)); return ALIGNC.get(r.name); };
function sitesWith(TBL,base){ const out=[];
  for(let i=0;i+2<P.length;i++){ const f=TBL[P[i]]; if(!f) continue;
    const md=f.md; let b=null;
    if(md==="abs"||md==="absX"||md==="absY") b=P[i+1]|(P[i+2]<<8);
    else if(md==="zp"||md==="zpX"||md==="zpY"||md==="(zp,X)"||md==="(zp),Y") b=P[i+1];
    if(b===null||b!==base) continue;
    const r=SS.routineAt(i); const inP=!!r&&r.spans.some(([lo,hi])=>i>=lo&&i<hi);
    const al=inP&&alignedCached(r).has(i);
    out.push({ph:i,op:P[i],mn:f.mn,md,log:LOG(i),routine:inP?r.name:null,inProven:inP,aligned:al,
      indirect:md.startsWith("("),txt:inP&&al?SS.dec(i).text:"(不可反解/未对齐)"}); }
  return out.sort((x,y)=>x.ph-y.ph); }
const keyOf=(s)=>hex5(s.ph)+"|"+hex2(s.op)+"|"+s.mn+" "+s.md+"|"+(s.routine||"未归属")+"|inP="+(s.inProven?1:0)+"|al="+(s.aligned?1:0);
/* ── [S3] 受影响地址（＝census() 全部已发表调用点，逐条注来路）─────────────── */
const ADDRS=[
 [0x43,"decayreach_static [W2]/[W2c]/[W5]（census(A3) 三处）"],
 [0x55,"decayreach_static [W3]（census(A55)）"],
 [0x4a,"decayreach_static [W3]（census(A4A)）"],
 [0xbf,"decayreach_static [W3] ＋ bfreach_static:98（census(ABF)）"],
 [0xc7,"decayreach_static [W3]（census(AC7)）"],
 [0x29,"streamptr_static:115（$29 指针低位）"],
 [0x2a,"streamptr_static:115（$2A 指针高位）"],
 [0x0e,"streamptr_static:219"],
 [0x34,"station_guard GATEBITS ＋ idx434_forensics EXTRA"],
 [0x35,"station_guard GATEBITS ＋ idx434_forensics EXTRA"],
 [0x3c,"station_guard GATEBITS ＋ idx434_forensics EXTRA"],
 [0x3d,"station_guard GATEBITS ＋ idx434_forensics EXTRA"],
 [0xf1,"station_guard GATEBITS（等待环放行条件）"],
 [0x422,"station_guard GATEBITS（记录游标低位）"],
 [0x423,"station_guard GATEBITS（记录游标高位）"],
 [0x432,"station_guard GATEBITS ＋ idx434_forensics KEYS"],
 [0x433,"station_guard GATEBITS ＋ idx434_forensics KEYS"],
 [0x434,"station_guard GATEBITS ＋ idx434_forensics KEYS"],
 [0x435,"idx434_forensics KEYS"],
 [0x63f,"station_guard GATEBITS ＋ idx434_forensics EXTRA"]];
const wrcOf=(list)=>list.filter((s)=>WRC.has(s.mn));
const cnt3=(list)=>[list.length,list.filter((s)=>s.inProven&&s.aligned).length,
  list.filter((s)=>s.inProven&&s.aligned&&WRC.has(s.mn)).length].join("/");
L("[S3] 逐地址影响面（口径＝站点数：全量／已证且对齐／再按 WRC 筛）");
L("   旧列＝基线表的站点集合；新列＝解码器推导表（＝建议表）的站点集合；当前表是否已换成建议表由 [S6]/C1 单独判");
const DIFFS={}, SNAP={before:{},after:{}};
for(const [base,why] of ADDRS){
  /* ★新列取 SUGGEST（＝解码器推导表），不取 FLIVE：本工具要回答的是"正确的表相对基线表会多圈出
   *   哪些站"，而"当前文件是不是已经换成那张正确的表"是 [S6]/C1 的问题。取 FLIVE 会让同一份影响面
   *   清单在回改前后长得不一样（回改前退化成空集），也就丢掉"两份档案的 [S3] 必须逐字节相同"这条
   *   自洽证人。回改之后 FLIVE≡SUGGEST（C1 就是这条等式），两列取值同义。*/
  const ob=sitesWith(FOLD,base), na=sitesWith(SUGGEST,base);
  const os=new Set(ob.map(keyOf)), ns=new Set(na.map(keyOf));
  const added=na.filter((s)=>!os.has(keyOf(s))), removed=ob.filter((s)=>!ns.has(keyOf(s)));
  DIFFS[base]={ob,na,added,removed};
  SNAP.before[hex4(base)]=ob.map(keyOf); SNAP.after[hex4(base)]=na.map(keyOf);
  const paAdd=added.filter((s)=>s.inProven&&s.aligned).length, paDel=removed.filter((s)=>s.inProven&&s.aligned).length;
  DIFFS[base].pa={add:paAdd,del:paDel};
  L("   "+hex4(base)+"  旧 "+cnt3(ob)+"  →  新 "+cnt3(na)+"  （新增 "+added.length+"／移除 "+removed.length
    +"；其中已证对齐 ＋"+paAdd+"／－"+paDel+(paAdd||paDel?"　★影响已发表名册":"　只动未归属桶＝不影响任何已发表名册")
    +"）  来路："+why);
  for(const s of added) L("        ＋ "+keyOf(s)+"  "+s.txt);
  for(const s of removed) L("        － "+keyOf(s)+"  "+s.txt); }
/* ── [S4] 0x1c 假站点专项：旧表把 nop abs,X 记成 INC absX，隐患规模 ───────── */
const baseSet=new Set(ADDRS.map(([b])=>b));
const false1c={}; let nopAX=0, nopAXzp=0;
for(let i=0;i+2<P.length;i++){ if(P[i]!==0x1c) continue; nopAX++;
  const v=P[i+1]|(P[i+2]<<8); if(v<0x100) nopAXzp++;
  if(baseSet.has(v)) { (false1c[hex4(v)]=false1c[hex4(v)]||[]).push(hex5(i)+" log"+hex4(LOG(i))); } }
L("[S4] 旧表里那条 0x1c（解码器＝nop $xxxx,X，非写指令）在审计地址集上产生的站点（这一项读的是错标签的后果规模，与当前表是否已删它无关）");
const n1c=Object.keys(false1c).reduce((a,k)=>a+false1c[k].length,0);
L("   审计地址集命中 "+n1c+" 条"+(n1c?"："+JSON.stringify(false1c):"＝这个错标签目前没有在审计地址上产生假站点（隐患未兑现，不等于无害）"));
L("   全 ROM `0x1c` 出现 "+nopAX+" 次，其中操作数落在零页（<0x100，zp 形态也能匹配到）的 "+nopAXzp+" 次");
/* ── [S5] 交叉验证：新表必须复现已交付的 P5b45 读数（解析证据文件，不手抄）── */
const P45OUT=path.join(__dirname,"..","evidence","p5b45_main_a.txt");
const t45=fs.readFileSync(P45OUT,"utf8");
const roster45={};
for(const m of t45.matchAll(/^\s+\$(04\d\d) 名册 (\d+) 站（[^）]*）\s+(.*)$/mg))
  roster45["$"+m[1].toUpperCase()]={n:+m[2],set:m[3].trim()};
const ediff45={};
for(const m of t45.matchAll(/^\s+\$00([0-9a-f]{2}) 完整形态=(\d+) census=(\d+) 差集=/mg)) ediff45["$00"+m[1].toUpperCase()]=[+m[2],+m[3]];
for(const m of t45.matchAll(/^\s+\$06(3f) 完整形态=(\d+) census=(\d+) 差集=/mg)) ediff45["$06"+m[1].toUpperCase()]=[+m[2],+m[3]];
L("[S5] 交叉验证（对照数取自已交付 evidence/p5b45_main_a.txt 的 [S1]/[S5] 行）");
const X5=[];
const pa=(TBL,base)=>sitesWith(TBL,base).filter((s)=>s.inProven&&s.aligned);
/* ★口径对位（首版这里错配过一次，见 §判读勘正）：P5b45 的「名册 N 站」「完整形态=N」「census=N」
 *   三个数**都是「已证 spans 且指令边界对齐」口径**，不是全量形态命中数——它那三个数分别来自
 *   fullRoster().filter(inProven&&aligned) 与 census().filter(inProven&&aligned)，
 *   所以对照必须落在本工具的第二个数上，拿全量数去比会凭空多出未归属那一堆。*/
for(const k of Object.keys(roster45)){ const base=parseInt(k.slice(1),16);
  const setNow=pa(SUGGEST,base).map((s)=>hex5(s.ph)+" "+s.mn+" "+s.md).sort().join(" ; ");
  const set45=(roster45[k].set||"").split(" ; ").map((x)=>x.replace(/ @.*$/,"").trim()).filter(Boolean).sort().join(" ; ");
  const ok=setNow===set45; X5.push({k:k+" 集合",p45:roster45[k].n,mine:pa(SUGGEST,base).length,ok});
  L("   "+k+"  P5b45 名册="+roster45[k].n+" 站　新表已证对齐="+pa(SUGGEST,base).length+" 站"
    +(ok?"  ✓ 且逐站（物理址＋mn＋md）全等":"  ★不符")); 
  if(!ok){ L("        P5b45 侧="+set45); L("        新表侧="+setNow); } }
for(const k of Object.keys(ediff45)){ const base=parseInt(k.slice(1),16);
  const [f45,c45]=ediff45[k], nf=pa(SUGGEST,base).length, no=pa(FOLD,base).length;
  X5.push({k:k+" full",p45:f45,mine:nf,ok:nf===f45}); X5.push({k:k+" census",p45:c45,mine:no,ok:no===c45});
  L("   "+k+"  完整形态 P5b45="+f45+" 新表已证对齐="+nf+(nf===f45?"  ✓":"  ★不符")
    +"　census P5b45="+c45+" 旧表已证对齐="+no+(no===c45?"  ✓":"  ★不符")); }
/* ── [S6] 等式核对：本地复刻 vs 已发表 census() 真实输出 ───────────────────── */
const EQ=(TBL)=>{ const bad=[]; for(const [base] of ADDRS){ const mine=sitesWith(TBL,base).map(keyOf).join("\n");
  const real=DR.census(base).map((s)=>keyOf({...s,op:P[s.ph]})).join("\n"); if(mine!==real) bad.push(hex4(base)); } return bad; };
const badLive=EQ(FLIVE), badOld=EQ(FOLD);
const keyset=(T)=>Object.keys(T).map(Number).sort((a,b)=>a-b).map((o)=>hex2(o)+":"+T[o].mn+" "+T[o].md).join(" ");
const ALIGNED=keyset(FLIVE)===keyset(SUGGEST);
L("[S6] 等式核对（本地复刻的站点集合 ≡ 已发表 decayreach_static.census() 的真实输出；只比站点身份字段）");
L("   当前表复刻 vs 真实 census() 不符的地址="+JSON.stringify(badLive)+"　（这一侧是复刻保真证人＝C4，必须为零）");
L("   基线表复刻 vs 真实 census() 不符的地址数="+badOld.length+JSON.stringify(badOld)
  +"　（已回改时这里不为零是预期：只说明基线表确实与当前表不同，不是判据）");
/* ★首版这里的"状态"是拿等式核对反推的（旧侧零失配＋新侧非零 ⇒ 回改前）。回改动作一落地，
 *   旧表就从活文件里重新解析出来 ⇒ 自己和自己比，状态立刻退化成"两可"，三格里两格判绿。
 *   这是量具的设计缺陷，不是发现。状态改成正面判据：当前表的键集与 mn/md 声明是否 ≡ 解码器推导表；
 *   等式核对只承担"复刻忠实性"这一半，旧表那一半交给 --baseline-src 与 P5b45 读数对照。*/
const STATE=ALIGNED?"已回改（当前 F 的键集与 mn/md 声明 ≡ 解码器推导表）":"未回改（当前 F 与解码器推导表不同）";
L("   ⇒ 当前 decayreach_static.js 的字节＝"+STATE);
/* ── 快照（供回改前后各存一份，逐地址站点集合）────────────────────────────── */
const snapPath=ARGV("--dump-snapshot",null);
if(snapPath){ fs.writeFileSync(snapPath,JSON.stringify({state:STATE,expect:EXPECT,decoded:DECKEYS.length,
    fLive:FLIVEKEYS.map(hex2),fOld:FOLDKEYS.map(hex2),suggest:Object.keys(SUGGEST).map(hex2),
    baselineSrc:BASESRC===DRFILE?null:path.relative(__dirname,BASESRC),
    snapshot:{old:SNAP.before,new:SNAP.after}},null,1));
  L("[快照] 已写 "+snapPath); }
/* ── 判据 ── */
const A2=[],OBS=[]; const chk=(id,ok,msg)=>A2.push({id,ok:!!ok,msg});
const clean=CLS.标签错.length===0&&CLS.非内存写.length===0&&CLS.缺失.length===0;
const cover=CLS.吻合.length+CLS.非内存写.length+CLS.标签错.length===FLIVEKEYS.length;
chk("C1 声明的表状态与实测一致（fixed ⇔ 标签错=0 且 非写条目=0 且 缺失=0；unfixed ⇔ 至少一项非零；两种情形都要求四分类无遗漏）",
  cover&&(EXPECT==="fixed"?clean:!clean),
  "声明＝"+EXPECT+"　实测 吻合="+CLS.吻合.length+" 非写条目="+CLS.非内存写.length+" 标签错="+CLS.标签错.length
  +" 缺失="+CLS.缺失.length+"／当前表 "+FLIVEKEYS.length+" 条；四分类合计="+(CLS.吻合.length+CLS.非内存写.length+CLS.标签错.length));
chk("C2 建议表与 P5b45 独立写的 WF 表集合相同（两侧都不是手抄：一侧由解码器推导，一侧来自已交付工具字节）",
  onlyDec.length===0&&onlyWF.length===0&&mdMismatch.length===0,
  "只在解码器侧="+onlyDec.length+" 只在 WF 侧="+onlyWF.length+" mn/md 不符="+mdMismatch.length);
if(MV("--mv-nop45")) OBS.push("C3 由 --mv-nop45 摘掉（只登记，不计入证据）：本次运行不核对 P5b45 已交付读数");
else chk("C3 当前表复现 P5b45 已交付读数（四个索引字节＝逐站集合全等；六个门控字节＝已证对齐口径的计数相等；census 侧对基线表）",
  X5.length>=9&&X5.every((x)=>x.ok), X5.filter((x)=>!x.ok).map((x)=>x.k+"(p45="+x.p45+" 本工具="+x.mine+")").join(" | ")||"共 "+X5.length+" 项全等");
chk("C4 复刻保真：当前表的本地复刻 ≡ 已发表 decayreach_static.census() 真实输出（逐地址零失配）",
  badLive.length===0,"不符地址="+JSON.stringify(badLive)+"（当前表 "+FLIVEKEYS.length+" 条；状态＝"+STATE+"）");
const noTxt=Object.keys(DIFFS).reduce((a,b)=>a+DIFFS[b].added.concat(DIFFS[b].removed).filter((s)=>!s.txt).length,0);
chk("C5 差集逐条都有 opcode 与解码文本（未归属／未对齐者显式标注，不拿空串冒充）",noTxt===0,"缺文本="+noTxt);
const touched=ADDRS.filter(([b])=>DIFFS[b].pa.add||DIFFS[b].pa.del).map(([b])=>hex4(b));
L("[S7] 受影响面总结：已发表名册会变的地址＝"+(touched.join(" ")||"（空）")+"；其余地址只动「未归属／未对齐」那一桶");
const c6msg="地址 "+ADDRS.length+" 个，其中名册变化 "+touched.length+" 个";
if(BASESRC===DRFILE) OBS.push("C6 未生效：没给 --baseline-src（或给了 --mv-nobaseline）⇒ 基线退化成当前表，受影响面必然空集 ⇒ 降 OBS 不占退出码（"+c6msg+"）");
else chk("C6 受影响面清单非空且逐地址已注来路（每个地址都写着它属于哪个已发表调用点）",
  ADDRS.every(([,w])=>!!w)&&touched.length>0,c6msg);
/* C7：被解码器判为非写指令的条目＝假形态来源；它们在审计地址集上产生的站点必须为零。
 * 回改前实测 8 条（0x1c）；--mv-add1c 把它塞回来，就是让这条判据变红的证人。*/
const FAKETBL={}; for(const e of FAKE) FAKETBL[e.op]=FLIVE[e.op];
const fakeHits=[]; for(const [base] of ADDRS) for(const s of sitesWith(FAKETBL,base)) fakeHits.push(hex4(base)+"@"+hex5(s.ph)+" "+s.mn+" "+s.md);
L("[S8] 假形态专项：非写指令条目（"+(FAKE.map((e)=>hex2(e.op)).join(",")||"无")+"）在 "+ADDRS.length+" 个审计地址上产生的站点="+fakeHits.length
  +(fakeHits.length?"："+fakeHits.join("　"):""));
chk("C7 假形态站点为零（被解码器判为非写指令的条目，在审计地址集上不产生任何站点）",
  fakeHits.length===0,"假站点="+fakeHits.length+"／非写条目 "+(FAKE.map((e)=>hex2(e.op)).join(",")||"无"));
for(const o of OBS) L("[OBS] "+o);
for(const a of A2) L("["+(a.ok?"PASS":"FAIL")+"] "+a.id+"　"+a.msg);
const bad=A2.filter((a)=>!a.ok);
L("[总计] "+(A2.length-bad.length)+"/"+A2.length+" PASS（另有 "+OBS.length+" 条 OBS）");
process.exit(bad.length?1:0);
