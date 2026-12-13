"use strict";
/* P5b59 臂归属账：多臂写手站「这一次写的到底是哪一条臂、臂由什么决定」。
 * 只读 dd2-trace/v6 golden 的 rw 通道＋ROM 静态候选，不跑机器、不改任何已发表文件。
 * 与 P5b58 的分工：P5b58 记「哪个站写了索引」；本批记「同一个站为什么会写出不同的值」。
 * 口径要点
 *   · 站点助记符决定值来源寄存器：`sta $43,X` 取 A、`sty $43,X` 取 Y、`stx` 取 X。
 *     全部 219 个写 $43/$45/$3c/$6c 的已证站点里 sty 有 4 个（ph$184af/ph$1827a/ph$182aa/ph$182f1）。
 *     P5b58 的「值来源候选」列对这四个站取了 A，得到的 kind 与 alts 不可用（那四站在 P5b58 里
 *     全是 nopred，没有产生过预测 ⇒ 已发表读数不受影响），本批用正确寄存器重算并列勘正清单。
 *   · 臂候选＝`selector_static.feederOf(sitePh, reg).alts`，即该例程体内写指令之前所有
 *     `<lda|ldy> #imm` 的值集合（线性反汇编，不分控制流）。**候选不算证据**：只有观测值
 *     落在候选集内（C41）与比较链规则逐笔命中（C42）才是证据。
 *   · C42 的臂规则不是猜的，是从 ph$10368..ph$1037e 的字节读出来的比较链，工具启动时先
 *     自检这段字节；字节不符直接抛，不允许拿一条与 ROM 脱节的规则去比对。
 * 用法: node tools/armselect_ledger.js <v6 golden> [--label 名] [--from 帧]
 *       [--observe --pinout 档.json] [--pin 档.json] [--verbose] [--no-witness]
 *       [--mv-postout n] [--mv-rule n] [--mv-regfix ph$xxxx] [--mv-dropEv n]
 *   变异电池预期（跑之前写死在 evidence/p5b59_battery.py）：
 *     postout→C41(3)＋C43(2)＋C47钉值(3)；rule(带 2)→C42(1)＋C47钉值(2)，在带 0 上跑必须被取样守卫抛掉；
 *     regfix ph$184af→C44(1)＋C47钉值(2)；dropEv→只 C47钉值(3)；对 A 源站做 regfix 必须抛。
 *     C46 是计数打印行不是判据，钉值比对是 C47。 */
const fs=require("fs");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const hex2=(n)=>n.toString(16).padStart(2,"0");
const VALOPT=new Set(["--label","--from","--pin","--pinout","--mv-postout","--mv-rule","--mv-regfix","--mv-dropEv"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: armselect_ledger.js <v6 golden jsonl> [--label 名]");
const LABEL=arg("--label",file);
const FROM=NUM(arg("--from","3227"));
const FIRST=argv.includes("--observe");
const PININ=arg("--pin",null), PINOUT=arg("--pinout",null);
const PIN=PININ?JSON.parse(fs.readFileSync(PININ,"utf8")):null;
if(PININ&&!FIRST&&PIN.from!==FROM) throw new Error(`钉档口径不符：--pin 记的 from=${PIN.from}，本次 --from=${FROM}`);
const out=(s)=>console.log(s); const FAIL=[], OBS=[];
const RErw=/^I([0-6]):(ph\$[0-9a-f]{5}|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/;
const KEYF=["mev","rd","we","rw"];
let rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF) if(r[k]===undefined) throw new Error("不是 dd2-trace/v6 golden：f"+r.f+" 缺键 "+k);
if(!rows.some(r=>String(r.mev||"").split(";").some(t=>/@[0-9]+$/.test(t))))
  throw new Error("不是 v6：整份没有 @n 序号线（v5 及更早没有全局单调序号）");
const rw=[];
for(const r of rows) for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RErw.exec(t); if(!m) throw new Error("rw 解析失败: "+t);
  rw.push({f:r.f,slot:+m[1],w:m[2],pre:parseInt(m[3],16),post:parseInt(m[4],16),ord:+m[5],
           st:parseInt(String(r.st).substr(+m[1]*2,2),16)}); }
if(!rw.length) throw new Error("rw 通道为空");
const clsOf=(pre,post)=>{ const b=(x)=>(x&0x80)?1:0;
  if(!b(pre)&&b(post)) return "set"; if(b(pre)&&!b(post)) return "clr"; return pre===post?"same":"swap"; };
/* ── [W] 输入保真证人（对已发表读数；在变异之前算）── */
if(!argv.includes("--no-witness")){
  if(/trace_play1_v6\.jsonl$/.test(file)){ if(rw.length!==500) throw new Error(`[W] rw 总数 ${rw.length} ≠ 已发表 500（P5b54/P5b58）`);
    if(FROM===3227){ const w={}; let n=0;
      for(const e of rw){ if(e.f<3227)continue; const c=clsOf(e.pre,e.post); w[c]=(w[c]||0)+1; n++; }
      const PUB={set:233,clr:231,same:6,swap:6};
      if(n!==476||Object.keys(PUB).some(k=>(w[k]||0)!==PUB[k]))
        throw new Error(`[W] 窗口 f>=3227 四分类 ${JSON.stringify(w)} n=${n} ≠ 已发表 {set:233,clr:231,same:6,swap:6} n=476（P5b54/P5b58）`);
      out(`[W] 输入保真证人通过：rw 500／窗口 f>=3227 四分类 ${JSON.stringify(w)} n=476 与已发表逐数相同`); }
    else OBS.push("[W] 带 0 但 from≠3227：窗口四分类无已发表对照"); }
  else OBS.push("[W] 非交付带：四分类无已发表对照数，本次读数为新增"); }
/* ── 站点表：助记符 ⇒ 值来源寄存器（本批的核心修正）── */
const SITE=new Map();
for(const s of SS.allSites){ const d=SS.dec(s.ip);
  SITE.set(s.ip,{mn:d.mn,reg:d.mn==="sta"?"A":d.mn==="sty"?"Y":d.mn==="stx"?"X":null,base:s.base,txt:d.text}); }
const MNFIX=new Map();                                  // 变异档用：假装某站是别的助记符
const phOf=(w)=>w==="na"?-1:parseInt(w.slice(3),16);
const siteOf=(w)=>{ const ph=phOf(w); if(ph<0)return null; const s=SITE.get(ph)||{mn:"未归属",reg:null,txt:"?"};
  const fx=MNFIX.get(ph); return fx?{...s,mn:fx,reg:fx==="sta"?"A":fx==="sty"?"Y":null}:s; };
const nameOf=(w)=>{ const ph=phOf(w); if(ph<0)return w; const r=SS.routineAt(ph); return r?r.name:"未归属"; };
const fc=new Map();
const feedOf=(w,reg)=>{ const ph=phOf(w); if(ph<0)return null;
  const k=ph+"|"+reg; if(!fc.has(k)) fc.set(k, SS.feederOf(ph,reg)); return fc.get(k); };
/* ── C42 的臂规则：从 ROM 字节读出的比较链（自检不过直接抛）── */
const RULE_SITE=0x1037e;
const ruleChk=()=>{ const want=[[0x10368,"lda","X",["zp",0x43]],[0x1036a,"and","i",["imm",0x7f]],[0x1036c,"cmp","i",["imm",0x6a]],
    [0x1036e,"beq","r",null],[0x10370,"cmp","i",["imm",0x6b]],[0x10372,"bne","r",null],[0x10374,"lda","i",["imm",0x65]],[0x10376,"bne","r",null],
    [0x10378,"lda","i",["imm",0x6b]],[0x1037a,"bne","r",null],[0x1037c,"lda","i",["imm",0x6a]],[0x1037e,"sta","X",["zp",0x43]]];
  for(const [ph,mn,md,opd] of want){ const d=SS.dec(ph);
    if(d.mn!==mn) throw new Error(`C42 臂规则自检失败：ph$${ph.toString(16)} 期望 ${mn} 实得 ${d.mn}`);
    if(d.md!==md) throw new Error(`C42 臂规则自检失败：ph$${ph.toString(16)} 期望寻址 ${md} 实得 ${d.md}`);
    if(opd){ const fk=opd[0], fv=opd[1];
      if(d[fk]!==fv) throw new Error(`C42 臂规则自检失败：ph$${ph.toString(16)} 期望 ${fk}=#${hex2(fv)} 实得 ${d[fk]===undefined?"字段缺失":"#"+hex2(d[fk])}`); } }
  for(let pc=0x10368;pc<RULE_SITE;){ const d=SS.dec(pc);
    if(d.mn==="sta") throw new Error(`C42 前提破坏：ph$${pc.toString(16)} 在读与写之间还有一笔 sta`); pc+=d.len; }
  for(const pr of [[0x1036e,0x10378],[0x10372,0x1037c],[0x10376,0x1037e],[0x1037a,0x1037e]]){ const b=SS.dec(pr[0]);
    if(b.target!==pr[1]) throw new Error(`C42 臂规则自检失败：ph$${pr[0].toString(16)} 分支目标期望 ph$${pr[1].toString(16)} 实得 ${b.target===undefined?"无目标":"ph$"+b.target.toString(16)}`); } };
ruleChk();
/* v=pre&$7f；===$6a→$6b；===$6b→$65；否则走 ph$1037c 的 lda #$6a */
const armRule=(pre)=>{ const v=pre&0x7f; return v===0x6a?0x6b:v===0x6b?0x65:0x6a; };
/* ── 变异注入（写入 rw 事件对象本体；取样域＝判据读取域）── */
const mv={postout:NUM(arg("--mv-postout","0")),rule:NUM(arg("--mv-rule","0")),dropEv:NUM(arg("--mv-dropEv","0"))};
const regfix=arg("--mv-regfix",null); const used={postout:0,rule:0,dropEv:0};
if(regfix){ const ph=parseInt(String(regfix).replace(/^ph\$/,""),16);
  if(!SITE.has(ph)) throw new Error(`变异 regfix：ph$${ph.toString(16)} 不在写 $43/$45/$3c/$6c 的站点表里`);
  if((SITE.get(ph).reg)==="A") throw new Error(`变异 regfix：ph$${ph.toString(16)} 本来就是 A 源，改了不会动 C44`);
  MNFIX.set(ph,"sta"); }
if(mv.postout){ let n=0;                     // C41 读的样本＝CONST 站且有臂候选的写入
  for(const e of rw){ if(used.postout>=mv.postout)break; const s=siteOf(e.w); if(!s||s.reg!=="A")continue;
    const f=feedOf(e.w,"A"); if(!f||f.kind!=="CONST"||!(f.alts||[]).length)continue;
    const bad=f.alts.map(v=>(v^0x40)&0xff).find(v=>!f.alts.includes(v)); if(bad===undefined)continue;
    e.post=bad; used.postout++; } }
if(mv.rule){ let n=0;                        // C42 读的样本＝ph$1037e 的写入
  for(const e of rw){ if(used.rule>=mv.rule)break; if(phOf(e.w)!==RULE_SITE)continue;
    e.post=(armRule(e.pre)^0x01)&0xff; used.rule++; } }
if(mv.dropEv){ let n=0;
  for(let i=rw.length-1;i>=0&&used.dropEv<mv.dropEv;i--){ if(phOf(rw[i].w)<0)continue; rw.splice(i,1); used.dropEv++; } }
for(const k of Object.keys(mv)) if(mv[k]&&used[k]!==mv[k]) throw new Error(`变异 ${k} 要求 ${mv[k]} 次，实际只注入 ${used[k]} 次＝取样域不够`);
/* ── 逐站账 ── */
const st=new Map();
for(const e of rw){ const w=e.w; if(!st.has(w)) st.set(w,{n:0,posts:new Map(),cls:{set:0,clr:0,same:0,swap:0},
    armBySt:new Map(),preMap:new Map(),site:null,feedA:null,feedR:null});
  const o=st.get(w); o.n++; o.posts.set(e.post,(o.posts.get(e.post)||0)+1); o.cls[clsOf(e.pre,e.post)]++;
  const key=(e.st&0x80)+"|"+hex2(e.st); if(!o.armBySt.has(key)) o.armBySt.set(key,new Set()); o.armBySt.get(key).add(e.post);
  if(!o.preMap.has(e.pre)) o.preMap.set(e.pre,new Set()); o.preMap.get(e.pre).add(e.post); }
for(const [w,o] of st){ o.site=siteOf(w);
  o.feedA=o.site&&o.site.reg?feedOf(w,"A"):null;
  o.feedR=o.site&&o.site.reg?feedOf(w,o.site.reg):null; }
/* ── C41 臂覆盖：CONST 类站的观测值必须落在该寄存器的臂候选集里 ── */
let c41=0,noAlt=0; const c41ex=[];
for(const e of rw){ const s=siteOf(e.w); if(!s||!s.reg)continue; const f=feedOf(e.w,s.reg);
  if(!f||f.kind!=="CONST")continue; const alts=f.alts||[];
  if(!alts.length){ noAlt++; if(noAlt<=3) OBS.push(`CONST 但臂候选为空：${e.w}(${nameOf(e.w)})`); continue; }
  if(!alts.includes(e.post)){ c41++; if(c41ex.length<8) c41ex.push(`${e.w}(${nameOf(e.w)}) f${e.f}s${e.slot} ${hex2(e.pre)}>${hex2(e.post)} 不在 ${s.reg}-alts[${alts.map(hex2).sort().join(",")}]`); } }
if(c41) FAIL.push(`C41(${c41})`);
/* ── C42 比较链臂规则逐笔命中 ── */
let c42=0,rHit=0,rTot=0; const c42ex=[];
for(const e of rw){ if(phOf(e.w)!==RULE_SITE)continue; rTot++; const p=armRule(e.pre);
  if(p===e.post) rHit++; else { c42++; if(c42ex.length<6) c42ex.push(`f${e.f}s${e.slot} pre=${hex2(e.pre)} 规则→${hex2(p)} 实测→${hex2(e.post)}`); } }
if(c42) FAIL.push(`C42(${c42})`); else if(!rTot) OBS.push("C42 ph$1037e 本带 0 笔 ⇒ 只作 OBS（规则在带 2 有 9 笔证人）");
/* ── C43 臂激活集合 ＋ 静态臂总数 ── */
const actArm={}, statArm={};
for(const [w,o] of st){ if(!o.feedR||o.feedR.kind!=="CONST")continue;
  actArm[w]=[...o.posts.keys()].map(hex2).sort();
  statArm[w]=(o.feedR.alts||[]).length; }
let c43=0; const c43ex=[];
if(PIN&&PIN.actArm){ const keys=new Set([...Object.keys(PIN.actArm),...Object.keys(actArm)]);
  for(const w of keys) if(JSON.stringify(PIN.actArm[w]||null)!==JSON.stringify(actArm[w]||null)){ c43++; if(c43ex.length<6) c43ex.push(w); } }
if(c43) FAIL.push(`C43(${c43})`);
/* ── C44 寄存器勘正清单：按 A 分类与按正确寄存器分类不一致的站 ── */
const regDiff={};
for(const [w,o] of st){ if(!o.feedA||!o.feedR)continue;
  const a=o.feedA, r=o.feedR;
  if(a.kind!==r.kind||(a.alts||[]).join()!==(r.alts||[]).join())
    regDiff[w]=`${o.site.mn} A:${a.kind}[${(a.alts||[]).map(hex2).sort().join(",")}] ${o.site.reg}:${r.kind}[${(r.alts||[]).map(hex2).sort().join(",")}]`; }
let c44=0; const c44ex=[];
if(PIN&&PIN.regDiff){ const keys=new Set([...Object.keys(PIN.regDiff),...Object.keys(regDiff)]);
  for(const w of keys) if((PIN.regDiff[w]||"")!==(regDiff[w]||"")){ c44++; if(c44ex.length<5) c44ex.push(w); } }
if(c44) FAIL.push(`C44(${c44})`);
/* ── C45 观察量：多臂站上「同一个槽状态会不会写出不同臂」 ── */
const multiArm={}, stAmbig={};
for(const [w,o] of st){ if(o.posts.size<2)continue; multiArm[w]=o.posts.size;
  const ambig=[...o.armBySt.entries()].filter(([,s])=>s.size>1);
  stAmbig[w]={arms:o.posts.size,stGroups:o.armBySt.size,ambig:ambig.length,
    ex:ambig.slice(0,3).map(([k,s])=>`st[${k.split("|")[1]}]→${[...s].map(hex2).sort().join("/")}`)}; }
/* ── C46 总量钉值 ── */
const kindCnt={}; for(const [,o] of st){ const k=(o.feedR&&o.feedR.kind)||"无站点"; kindCnt[k]=(kindCnt[k]||0)+o.n; }
const fnGrp=[...st.values()].reduce((a,o)=>a+o.preMap.size,0);
const fnBad=[...st.values()].reduce((a,o)=>a+[...o.preMap.values()].filter(s=>s.size>1).length,0);
const pinout={label:LABEL,file:file,from:FROM,rwN:rw.length,stations:Object.fromEntries([...st.entries()].map(([w,o])=>[w,o.n])),
  sitesNoAttrib:st.has("na")?st.get("na").n:0,c41:c41,noAlt:noAlt,rHit:rHit,rTot:rTot,
  actArm:actArm,statArm:statArm,regDiff:regDiff,multiArm:multiArm,stAmbig:stAmbig,
  kindCnt:kindCnt,fnGrp:fnGrp,fnBad:fnBad,
  armTot:Object.values(statArm).reduce((a,b)=>a+b,0),armAct:Object.values(actArm).reduce((a,b)=>a+b.length,0)};
if(PINOUT) fs.writeFileSync(PINOUT,JSON.stringify(pinout,null,1));
/* ── 输出 ── */
out(`[${LABEL}] 帧=${rows.length} rw=${rw.length} 写手站=${st.size} 未归属站点=${pinout.sitesNoAttrib}`);
out(`[C41 臂覆盖] CONST 类写入的观测值不在臂候选集 ${c41} 笔；CONST 但候选为空 ${noAlt} 笔`+(c41ex.length?"\n    "+c41ex.join("\n    "):""));
out(`[C42 比较链臂规则 ph$1037e] 样本 ${rTot}，命中 ${rHit}，未命中 ${c42}`+(c42ex.length?"\n    "+c42ex.join("\n    "):""));
out(`[C43 臂激活] CONST 站 ${Object.keys(actArm).length} 个，静态臂合计 ${pinout.armTot}，已激活 ${pinout.armAct}；与钉档不符 ${c43}`+(c43ex.length?"（"+c43ex.join(" ")+"）":""));
out(`[C44 寄存器勘正] A 分类≠正确寄存器分类的站 ${Object.keys(regDiff).length}；与钉档不符 ${c44}`);
for(const [w,d] of Object.entries(regDiff)) out(`    ${w} ${d}  n=${st.get(w).n} ${nameOf(w)}`);
out(`[C45 多臂观察] 多臂站 ${Object.keys(multiArm).length} 个：`+Object.entries(multiArm).sort((a,b)=>b[1]-a[1]).map(([w,n])=>w+"×"+n).join(" "));
for(const [w,o] of Object.entries(stAmbig)) out(`    ${w}(${nameOf(w)}) 臂 ${o.arms} 个／st 组 ${o.stGroups} 个／同 st 多臂组 ${o.ambig}${o.ex.length?"  例 "+o.ex.join(" ; "):""}`);
out(`[C46 计数] kind 分布 ${Object.entries(kindCnt).sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"="+v).join(" ")}；(站,pre) 组 ${fnGrp}，同 (站,pre) 不同 post 的组 ${fnBad}`);
out(`[逐站账] 站 n 助记符 值来源(正确寄存器) 臂候选 观测post ${argv.includes("--verbose")?"":""}`);
for(const [w,o] of [...st.entries()].sort((a,b)=>b[1].n-a[1].n)){
  const f=o.feedR; const arms=f&&f.alts?`[${f.alts.map(hex2).sort().join(",")}]`:"";
  out(`  ${w} n=${String(o.n).padStart(4)} ${o.site?o.site.mn:"na"} ${(f&&f.kind)||"-"}${f&&f.alts&&f.alts.length>1?"(多臂"+f.alts.length+")":""} 臂${arms} post ${[...o.posts.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>hex2(k)+"×"+v).join(" ")}  ${nameOf(w)}`); }
if(PIN){ let d=0; const dex=[],chk=(k,a,b)=>{ if(JSON.stringify(a)!==JSON.stringify(b)){ d++; dex.push(`${k}: 钉 ${JSON.stringify(b)} 本次 ${JSON.stringify(a)}`); } };
  chk("rwN",pinout.rwN,PIN.rwN); chk("stations",pinout.stations,PIN.stations);
  chk("noAlt",pinout.noAlt,PIN.noAlt); chk("rHit",pinout.rHit+"/"+pinout.rTot,PIN.rHit+"/"+PIN.rTot);
  chk("armTot",pinout.armTot+"/"+pinout.armAct,PIN.armTot+"/"+PIN.armAct);
  chk("kindCnt",pinout.kindCnt,PIN.kindCnt); chk("fn",pinout.fnGrp+"/"+pinout.fnBad,PIN.fnGrp+"/"+PIN.fnBad);
  chk("multiArm",pinout.multiArm,PIN.multiArm); chk("stAmbig",pinout.stAmbig,PIN.stAmbig);
  chk("sitesNoAttrib",pinout.sitesNoAttrib,PIN.sitesNoAttrib);
  if(d){ FAIL.push(`C47钉值(${d})`); out(dex.slice(0,10).join("\n")); } }
if(OBS.length) out("[OBS] "+[...new Set(OBS)].join(" | "));
out(`FAIL=${JSON.stringify(FAIL)}`);
process.exit(FAIL.length?1:0);
