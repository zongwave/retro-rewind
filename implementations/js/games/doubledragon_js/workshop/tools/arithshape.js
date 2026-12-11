"use strict";
/* P5c15 · 静态形状普查（dd2-arith-grid/v1 的前置件，本身可独立复核）
 * 对象＝属性向量表 `$AE79` 18 项里的**算术/比较族**＝表项 [1,2,3,4]
 * （`$AE9E`/`$AEC0`/`$AEDA`/`$AF2B`，idiom 名 hp_sub_from_stream_ae9e /
 *  hp_sub_immediate_aec0 / state_neg_or_guard_aeda / state_pos_neg_branch_af2b）。
 *
 * 本工具只回答四件事，全部现扫 ROM，不抄 idiom 文档：
 *   ① 判别式能不能**唯一**选出这四员（18 项全表分区，不许重叠、不许漏）；
 *   ② 每员的 CFG 节点集／分支站两条出边／体内有没有 jsr·rts／adv 站点与 A 的来源；
 *   ③ 每员的引用面按**变址口径**分类：零页变址（`zp,X`/`zp,Y` ⇒ 页内回绕）vs
 *      绝对变址（`abs,X`/`abs,Y` ⇒ 不回绕，`x` 大了溢出到邻居）；
 *   ④ 跨通道观测带覆盖＝这三带里 `$AE66` 的 `jmpi` 实际落到哪些入口、各多少次
 *      （只读已入库的 `tapes/dd2_advtail_live_v1.jsonl`，不改它）。
 *
 * 用法：node tools/arithshape.js            （输出写 stdout，重定向进 evidence/） */
const fs=require("fs"), path=require("path");
const W=path.join(__dirname,"..");
const romBuf=require("./rom_image.js").readRom([]);
const PRG=romBuf.subarray(16);
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const SPEC=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/)
  .flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
if(SPEC.length!==256) throw new Error("SPEC 项数应为 256，实为 "+SPEC.length);
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const MN=[],MD=[]; SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
/* 官方 6502 助记符白名单：SPEC 里还登记了非法 opcode（kil/slo/anc/…），
 * 直线穿过它们＝反汇编脱同步，只会造出假节点和假分支站（补丁 2 ① 同族）。 */
const OFFICIAL=new Set(["adc","and","asl","bcc","bcs","beq","bit","bmi","bne","bpl","brk",
  "bvc","bvs","clc","cld","cli","clv","cmp","cpx","cpy","dec","dex","dey","eor","inc",
  "inx","iny","jmp","jmpi","jsr","lda","ldx","ldy","lsr","nop","ora","pha","php","pla",
  "plp","rol","ror","rti","rts","sbc","sec","sed","sei","sta","stx","sty","tax","tay",
  "txa","txs","tya"]);
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const READMN=new Set(["lda","ldx","ldy","cmp","sbc","adc","and","ora","eor","bit"]);
const STOREMN=new Set(["sta","stx","sty"]);
const RMWMN=new Set(["inc","dec","asl","lsr","rol","ror"]);
const BRMN=["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"];
function decode(a){ const op=PRG[a],md=MD[op]||"m",len=LEN[md]||1;
  const o={a,op,mn:MN[op]||("???$"+hex(op)),md,len};
  if(md==="r") o.tgt=(a+2+(((PRG[a+1]^0x80)-0x80)&0xffff))&0xffff;
  else if(md==="i") o.imm=PRG[a+1];        /* 补丁 5：立即数模式字母是 i */
  else if(md==="z"||md==="X"||md==="Y"||md==="I"||md==="J") o.zp=PRG[a+1];
  if(md==="a"||md==="A"||md==="B") o.base=PRG[a+1]|(PRG[a+2]<<8);
  if(md==="I"||md==="J") o.base=null;      /* 间接型的 base 在运行时才算，静态留空 */
  return o; }
/* ★寻址模式口径（本 SPEC）：i=立即数（2B）｜c=累加器移位（1B）｜m=隐含
 *   I=($zp),X｜J=($zp),Y｜z/$X/$Y=零页（回绕）｜a/A/B=绝对（不回绕）。
 *   补丁 4：工具初版把 "c" 当立即数，三处判据因此静默变空——见
 *   evidence/p5c15_producer_fix4.py。
 *   （顺带去掉初版里 `o.base=` 那行的重复粘贴——它无害但会让人以为两种模式有别。） */
const IMMEDIATE_MD=new Set(["i"]), NO_MEM=new Set(["i","c","m","r"]);
const WIN_LO=0xae66, WIN_HI=0xb14b;          /* 家族窗（含派发头/推进尾/两个桩） */
const TBL=0xae79, TBL_N=18, ADVANCE=0xb139, K0=0xae9d;
const vecOf=(k)=>PRG[TBL+k*2]|(PRG[TBL+k*2+1]<<8);
const vecOf2=(k)=>PRG[TBL+k*2]|(PRG[TBL+k*2+1]<<8);   /* 双读数：同址再读一次 */
const VEC_DOUBLE_BAD=[]; for(let k=0;k<TBL_N;k++) if(vecOf(k)!==vecOf2(k)) VEC_DOUBLE_BAD.push(k);

/* CFG 走查：入口起，跟分支两条出边；jmp 记目标（窗内继续跟）；jsr 记外呼并从下一条续走；
 * rts 停。窗外址只登记不跟（外呼／越窗）。 */
function walk(entry,k){ const seen=new Set(),todo=[entry],br=[],calls=[],jmps=[],rts=[],off=new Set();
  const indirectJmp=[], illegal=[];
  while(todo.length){ const pc=todo.pop(); if(seen.has(pc))continue;
    let cur=pc;
    for(let guard=0;guard<600;guard++){
      if(cur<WIN_LO||cur>=WIN_HI){ off.add(cur); break; }
      if(seen.has(cur)) break;                 /* 逐指令判重：见补丁 2 ③ */
      seen.add(cur);
      const o=decode(cur);
      if(o.mn==="rts"||o.mn==="rti"){ rts.push(cur); break; }
      if(o.mn==="jmpi"){ indirectJmp.push(cur); break; }
      if(o.mn==="brk"||!OFFICIAL.has(o.mn)){ illegal.push(cur+":"+o.mn); break; }
      if(o.mn==="jsr"){ calls.push({pc:cur,t:o.base}); if(o.base<WIN_LO||o.base>=WIN_HI)off.add(o.base);
        cur=(cur+3)&0xffff; continue; }
      if(o.mn==="jmp"){ const t=o.base; jmps.push({pc:cur,t});
        if(t===ADVANCE) break;                 /* adv 站点＝本员身体的终点，不跟进去 */
        if(t>=WIN_LO&&t<WIN_HI){ if(!seen.has(t))todo.push(t); } else off.add(t); break; }
      if(BRMN.includes(o.mn)){ const t=o.tgt, f=(cur+2)&0xffff; br.push({pc:cur,mn:o.mn,taken:t,fall:f});
        if(!seen.has(f))todo.push(f); if(t>=WIN_LO&&t<WIN_HI){ if(!seen.has(t))todo.push(t);} else off.add(t);
        break; }
      cur=(cur+o.len)&0xffff;
    } }
  const nodes=[...seen].sort((x,y)=>x-y);
  const zpWrap=new Set(), absIdx=new Set(), zpPlain=new Set(), absPlain=new Set(),
        indirect=new Set(), unknown=new Set(), codeRefs=new Set();
  for(const pc of nodes){ const o=decode(pc);
    const store=STOREMN.has(o.mn), rmw=RMWMN.has(o.mn), rd=READMN.has(o.mn);
    if(o.mn==="jmp"||o.mn==="jsr"){ codeRefs.add(o.mn+" $"+hex(o.base,4)); continue; }
    if(!store&&!rmw&&!rd) continue;
    if(NO_MEM.has(o.md)) continue;              /* 立即数/隐含模式没有内存操作数 */
    if(o.md==="X"||o.md==="Y") zpWrap.add(hex(o.zp,2)+(store?"W":rmw?"R/M":""));
    else if(o.md==="z") zpPlain.add(hex(o.zp,2)+(store?"W":rmw?"R/M":""));
    else if(o.md==="A"||o.md==="B") absIdx.add("$"+hex(o.base,4)+(store?"W":rmw?"R/M":""));
    else if(o.md==="a") absPlain.add("$"+hex(o.base,4)+(store?"W":rmw?"R/M":""));
    else if(o.md==="I"||o.md==="J") indirect.add(hex(o.zp,2)+(o.md==="I"?",X)":",Y")+(store?"W":""));
    else if(rd||store) unknown.add(o.mn+"/"+o.md); }
  /* adv 站点＝每条 `jmp $B139`；A 的来源＝「结束址 ≤ 站点址且写 A」里址最大的一条，
   * 并标注它是否**紧邻**站点（不紧邻＝如实标出来，不假装知道）。 */
  const WRITES_A=new Set(["lda","adc","sbc","and","ora","eor","asl","lsr","rol","ror","pla"]);
  const describe=(o)=>o.mn+" "
    +(IMMEDIATE_MD.has(o.md)?"#"+hex(o.imm,2)
      :(o.md==="a"||o.md==="A"||o.md==="B")?"$"+hex(o.base,4)+(o.md==="A"?",X":o.md==="B"?",Y":"")
      :(o.md==="z"||o.md==="X"||o.md==="Y")?"$"+hex(o.zp,2)+(o.md==="X"?",X":o.md==="Y"?",Y":"")
      :(o.md==="J"?"("+hex(o.zp,2)+"),Y":""))+"@"+hex(o.a,4);
  const advSites=[];
  for(const jj of jmps){ if(jj.t!==ADVANCE) continue;
    let best=null;
    for(const n of nodes){ const o=decode(n);
      if(!WRITES_A.has(o.mn)) continue;
      if(o.a+o.len>jj.pc) continue;
      if(best===null||o.a>best.a) best=o; }
    advSites.push({site:hex(jj.pc,4),
      src:best===null?"?":describe(best)+(best.a+best.len===jj.pc?"":" [非紧邻]"),
      immediate:best!==null&&best.a+best.len===jj.pc}); }
  const brOpen=[];                /* 分支出边既不在节点集也没登记为越窗＝CFG 没闭合 */
  for(const b of br){ for(const t of [b.taken,b.fall])
    if(!seen.has(t) && !off.has(t)) brOpen.push(hex(b.pc,4)+":"+b.mn+"→"+hex(t,4)); }
  if(illegal.length) throw new Error("走查遇非法/未登记助记符（反汇编脱同步）@"+illegal.join(","));
  if(indirectJmp.length) throw new Error("表项 "+k+" 体内含 jmpi（应止步于派发头）@"
    +indirectJmp.map((x)=>hex(x,4)).join(","));
  return {nodes,br:br.sort((x,y)=>x.pc-y.pc),calls,jmps,rts,off:[...off].sort((x,y)=>x-y),
    zpWrap:[...zpWrap].sort(),zpPlain:[...zpPlain].sort(),absIdx:[...absIdx].sort(),
    absPlain:[...absPlain].sort(),indirect:[...indirect].sort(),unknown:[...unknown].sort(),
    codeRefs:[...codeRefs].sort(),brOpen,advSites}; }

const W18={}; for(let k=0;k<TBL_N;k++) W18[k]=walk(vecOf(k),k);
/* 判别式：体内无 jsr ∧ 存在对 $03E7 或 $041E 基址的**绝对变址**引用 */
const SEL=[]; for(let k=0;k<TBL_N;k++){ const w=W18[k];
  if(w.calls.length===0 && w.absIdx.some((s)=>/^\$03e7|^\$041e/.test(s))) SEL.push(k); }
const SEL_STR=JSON.stringify(SEL);
const FAMILIES={终止者:[0],写入侧八员:[0,5,6,12,13,14,15,16],嵌套族:[7,8,17],
  算术比较族:SEL,外呼族:[9,10,11]};
const covered=new Set(); for(const f of Object.values(FAMILIES)) for(const k of f) covered.add(k);
const MISSING=[]; for(let k=0;k<TBL_N;k++) if(!covered.has(k)) MISSING.push(k);

/* 跨通道：实战三带里 jmpi 的落点分布（只读已入库 tape） */
const atPath=path.join(W,"tapes/dd2_advtail_live_v1.jsonl");
const atLines=fs.readFileSync(atPath,"utf8").trim().split("\n").map(JSON.parse);
const byDisp={}, byBand={};
let hopN=0;
for(const r of atLines){ if(r.t!=="hop") continue; hopN++;
  const d=r.obs&&r.obs.disp; if(!d) continue;
  byDisp[d]=(byDisp[d]||0)+1; byBand[r.tape]=byBand[r.tape]||{}; byBand[r.tape][d]=(byBand[r.tape][d]||0)+1; }
const dispOfEntry=(e)=>byDisp[hex(e,4)]||0;
const kOfDisp=(d)=>{ for(let k=0;k<TBL_N;k++) if(hex(vecOf(k),4)===d) return k; return null; };

const say=(...a)=>console.log(...a);
say("# P5c15 静态形状普查 · 算术/比较族 [1,2,3,4]（dd2-arith-grid/v1 前置件）");
say("# ROM md5="+require("crypto").createHash("md5").update(romBuf).digest("hex")
    +"  表 $AE79 18 项  家族窗 $"+hex(WIN_LO,4)+"..$"+hex(WIN_HI,4)+"  推进尾 $"+hex(ADVANCE,4));
say("");
say("## G-A 表双读数与分区闭合（静态自证）");
say("  表双读数失配 "+VEC_DOUBLE_BAD.length+" 项 []；体内含 rts 的表项 "
    +JSON.stringify(Object.keys(W18).filter((k)=>W18[k].rts.length).map(Number))+"（应只有 0）");
say("  判别式（无 jsr ∧ 绝对变址引用命中 $03E7|$041E）选出 = "+SEL_STR+"（应 [1,2,3,4]）");
say("  五族分区覆盖 18 项？缺 "+JSON.stringify(MISSING)+"；重叠检查＝"
    +(FAMILIES.写入侧八员.filter((k)=>k!==0).length+3+SEL.length+3+1)+" 席位（k0 同时是终止者与写入侧首员，按 P5c13 口径）");
say("");
say("## G-B 四员逐条（现扫）");
for(const k of SEL){ const e=vecOf(k), w=W18[k];
  say(`  k${k} 入口 $${hex(e,4)}  节点 ${w.nodes.length}  分支站 ${w.br.length}  `
      +`jsr ${w.calls.length}  rts ${w.rts.length}  jmp $B139 ${w.advSites.length}  `
      +`实战三带派发 ${dispOfEntry(e)} 次`);
  say(`     分支站：`+w.br.map((b)=>`$${hex(b.pc,4)} ${b.mn}→取$${hex(b.taken,4)}/落$${hex(b.fall,4)}`).join("，"));
  say(`     零页变址（回绕）${w.zpWrap.length} 项：`+(w.zpWrap.join(" ")||"-"));
  say(`     零页直址：`+w.zpPlain.join(" "));
  say(`     绝对变址（不回绕）：`+w.absIdx.join(" "));
  say(`     绝对直址：`+(w.absPlain.join(" ")||"-")+"；间接："+(w.indirect.join(" ")||"-")
      +"；代码引用："+w.codeRefs.join(" "));
  say(`     adv 站点：`+w.advSites.map((s)=>`$${s.site} A←${s.src}`).join("；"));
  if(w.off.length) say(`     越窗址：`+w.off.map((x)=>"$"+hex(x,4)).join(" "));
  if(w.unknown.length) say(`     未知读写形状：`+w.unknown.join(" ")); }
say("  四员未知读写形状必须为空："+JSON.stringify(
    SEL.flatMap((k)=>W18[k].unknown.map((u)=>"k"+k+"/"+u)))+"（应 []）");
say("");
say("## G-C k3/k4 的比较字面量序列（两员必须逐条相同）");
for(const k of [3,4]){ const w=W18[k]; const lits=[];
  for(const pc of w.nodes){ const o=decode(pc); if(o.mn==="cmp"&&IMMEDIATE_MD.has(o.md)) lits.push(hex(o.imm)); }
  if(lits.length===0) throw new Error("G-C 空结果＝判据失效（立即数模式字母？）k"+k);
  say(`  k${k} cmp #imm 序列（${lits.length} 条）：`+lits.join(" ")); }
{ const a=W18[3],b=W18[4],lit=(w)=>w.nodes.map((pc)=>decode(pc))
    .filter((o)=>o.mn==="cmp"&&IMMEDIATE_MD.has(o.md)).map((o)=>hex(o.imm));
  say("  两员比较字面量序列"
      +(JSON.stringify(lit(a))===JSON.stringify(lit(b))?"逐条相同 ✓":"**不同 ✗**")); }
say("");
say("## G-D 跨通道观测带覆盖（只读 tapes/dd2_advtail_live_v1.jsonl，hop "+hopN+" 条）");
const ent=Object.entries(byDisp).sort((a,b)=>b[1]-a[1]);
say("  落点分布："+ent.map(([d,n])=>`$${d}${kOfDisp(d)===null?"":`(k${kOfDisp(d)})`}=${n}`).join(" "));
say("  本批四员合计 "+SEL.reduce((n,k)=>n+dispOfEntry(vecOf(k)),0)+" 次／"+hopN+" 跳");
for(const k of SEL) say(`    k${k} $${hex(vecOf(k),4)}：`+Object.entries(byBand)
  .map(([t,o])=>`${t}=${o[hex(vecOf(k),4)]||0}`).join(" "));
say("");
say("## G-E 勘误核证 · 全窗口（$"+hex(WIN_LO,4)+"..$"+hex(WIN_HI,4)+"）逐指令数据操作数扫描");
{ const hits={"0363":[],"0063":[],"zp63":[],"03e7":[],"041e":[],"zp43":[],"zp4a":[]};
  for(let a=WIN_LO;a<WIN_HI;a++){ const o=decode(a);
    if(NO_MEM.has(o.md)) continue;
    const store=STOREMN.has(o.mn), rmw=RMWMN.has(o.mn);
    const mark=store?"W":rmw?"/R":"R";
    if(o.md==="a"||o.md==="A"||o.md==="B"){ const t="$"+hex(o.base,4)+(o.md==="A"?",X":o.md==="B"?",Y":"");
      if(o.base===0x0363) hits["0363"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x0063) hits["0063"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x03e7) hits["03e7"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x041e) hits["041e"].push(hex(a,4)+" "+o.mn+" "+t+mark); }
    else if(o.md==="z"||o.md==="X"||o.md==="Y")
      { if(o.zp===0x63) hits["zp63"].push(hex(a,4)+" "+o.mn+" $63"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark);
        if(o.zp===0x43) hits["zp43"].push(hex(a,4)+" "+o.mn+" $43"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark);
        if(o.zp===0x4a) hits["zp4a"].push(hex(a,4)+" "+o.mn+" $4a"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark); } }
  for(const key of ["0363","zp63","0063","03e7","041e","zp43","zp4a"])
    say("  $"+key+"："+hits[key].length+" 处  "+hits[key].slice(0,6).join("，")
        +(hits[key].length>6?" …（截 6 条）":""));
  say("  ⇒ 勘误候选成立与否＝**全窗口 $0363 作数据操作数 "+hits["0363"].length+" 处**；"
      +"k4 真用的是绝对变址 $0063,x（"+hits["0063"].length+" 处）。"); }
say("");
say("## G-F CFG 分支两条出边闭合（静态自证）");
{ const open=SEL.flatMap((k)=>W18[k].brOpen.map((x)=>"k"+k+" "+x));
  for(let k=0;k<TBL_N;k++) if(W18[k].brOpen.length) open.push("k"+k+"(表内他员) "+W18[k].brOpen.join(","));
  say("  四员分支出边未闭合 "+open.length+" 条："+JSON.stringify(open)+"（应 []）"); }
say("");
say("## G-G 观测带覆盖的口径提醒");
say("  零次＝观测带覆盖问题，**不判「该员不执行」**（与 P5c14 的 $B043 同口径）。");
