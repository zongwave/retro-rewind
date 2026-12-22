"use strict";
/* P5b167 汇总（schema dd2-p5b167/v2）：g26d(ph$1426d)→g317(ph$14317) 缺口归因＝两档同字节 A/B。
 * 输入＝三带 × {fixed,legacy} 两条运行流 ＋ 探针 tools/p167_probe_hookchain.js 的两档输出（--probe2/--probe3）。
 *  J4 来路：producer/static/tape/p5b166 sha⇄盘上件；frames/boots⇄resets；带标签与 mode 字段（两档各查）。
 *  G1 逐笔守恒（两档各跑，行级独立复算，不信任预聚合）：#a==na==gates.g26d ∧ landHist 行级⇄预聚合 ∧
 *     #p+#o==gates.g317 ∧ #a−#p==#u==nu ∧ byBoot 求和⇄tail ∧ boot 行数⇄boots−1。
 *  G2 ★fixed 档严格 1:1 逐带：gates.g26d==gates.g317 ∧ #u==0 ∧ #o==0。
 *  N1 再入：fixed 档 nested 恒空 ∧ a 行无 nest 标记；legacy 档 nested.g26d 逐带钉。
 *  N2 钩层结构（idiom/非 idiom 归类＝从 idiom 名册现算，不抄字面）：
 *     装前遗留层数 pre：boot1 全 0；boot≥2 非 idiom 门恒 1、idiom 入口门恒 0（＝applyIdioms 每 boot 重置回 shell）；
 *     装后我的层数 chain：fixed 档恒 1；legacy 档 boot1 全 1、boot≥2 非 idiom 门 2、idiom 入口门 1。
 *  D1 差额算术闭合（同字节两档互算）：legacy.g317==fixed.g317 ∧ legacy.gap==legacy.nu==legacy.nested.g26d==fixed.boot2.na
 *     ∧ legacy.g26d==fixed.g26d+fixed.boot2.na。
 *  D2 p166 出版物锚定（转写≠独立确认）：legacy.gates{g263,g26d,g317,gnmi}＋d317 ⇄ p5b166 发布值逐带逐格等
 *     ＝先钉住「legacy 档就是 p166 那台仪器的安装口径」，差额才是拿已发布数字算出来的。
 *  D3 勘正账逐带发布：corrected＝fixed.gates，inflate＝legacy−fixed；idiom 入口门 inflate==0（判据），
 *     非 idiom 门 inflate==该门 boot≥2 到站数（＝fixed.gatesByBoot 去掉首 boot 之和）。
 *  P1 探针腿（不跑带）：同一张表／boot2 不对称重置／一次派发 v2 档 2 笔＋自嵌套 1、v3 档 1 笔＋0、单层对照 1/0。
 *  G3/G3b 落点/槽0 直方逐带两档各钉。G6 静态可见入边＝单入边（jmpi/间址目标不在扫描面＝登记局限）。
 *  只登记不作判据：a 行 x/a/pc/sl 字段、p 行 pd 明细、samples 样本行、o 行现场、boot 行、girq 门（IRQ 只作交叠窗口分母）。
 * 用法：node p167_summarize.js --in DIR --legacy-in DIR --probe2 f --probe3 f [--out base] [--bands ..] [--dump-pin] [--mutate f] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p167_v3/r1"), IN2=arg("--legacy-in","/tmp/p167_v3/legacy1");
const PROBE2=arg("--probe2",""), PROBE3=arg("--probe3","");
const OUT=arg("--out","evidence/p5b167_dispatch_ingress");
const MUT=arg("--mutate",""), DUMPPIN=argv.includes("--dump-pin");
/* 摘判据开关（电池专用 REGISTER 格用）：P167_SKIP=D2 摘掉 p166 锚定腿，让 D3 膨胀账自己见血。 */
const SKIP=new Set((process.env.P167_SKIP||"").split(",").filter(Boolean));
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p167_dispatch_ingress.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const PROBE_TOOL=path.join(W,"tools","p167_probe_hookchain.js");
const P166=path.join(W,"evidence","p5b166_entry_paths.json");
const GATEPH={g263:0x14263,g26d:0x1426d,g317:0x14317,gnmi:0x1ec26,girq:0x1ec34};
const NAMES=Object.keys(GATEPH), hex5=b=>"ph$"+b.toString(16);
const IS_IDIOM={};   // 归类现算：idiom 名册里有没有这个 entryPhys
for(const mod of require(path.join(W,"..","idiom","index.js")))
  for(const rt of (mod.routines||[])) IS_IDIOM[rt.entryPhys]=true;
const ALL=[["pause","tapes/tape_pause.json",3600],["over","tapes/tape_gameover.json",20300],["bossinj","evidence/p5b113_tape_bossinj_s3.json",60000]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const p166=JSON.parse(fs.readFileSync(P166,"utf8"));
/* 测后钉：null＝未钉（缺省跑抛，--dump-pin 打印建议值）。other＝legacy 档 o 行数（声明为 0 的判据位）。 */
const PINKEYS=["fixedGates","fixedByBoot","fixedNested","fixedDepth","fixedChain","fixedLand","fixedSlot","fixedPairGd","fixedPairGi",
  "legacyGates","legacyByBoot","legacyNested","legacyDepth","legacyChain","legacyLand","legacySlot",
  "legacyUnpairWhy","legacyUnpairPc","legacyUnpairGd","legacyUnpairGi","legacyFirstU","legacyLastU","inflate"];
// PIN 由 --dump-pin 实测回填（工具＝/tmp/p167_v3/r1 与 legacy1，两跑逐字节相同 cmp 过；probe_v2/probe_v3）
/* 未填哨兵勘正：null 是合法实测值（legacyFirstU/legacyLastU 在无 u 行的带上就是 null），
 * 不能兼任"未填"标记，否则那两格永远填不上＝假红。改用不可能出现的字符串。 */
const UNPIN="__UNPINNED__";
const PIN={
 "pause": {
  "other": 0,
  "fixedGates": {
   "g263": 2663,
   "g26d": 1188,
   "g317": 1188,
   "gnmi": 5695,
   "girq": 2274
  },
  "fixedByBoot": {
   "1": {
    "na": 1188,
    "np": 1188,
    "no": 0,
    "nu": 0
   }
  },
  "fixedNested": {},
  "fixedDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   }
  ],
  "fixedChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   }
  ],
  "fixedLand": {
   "ph$14317": 1188
  },
  "fixedSlot": {
   "10": 1188
  },
  "fixedPairGd": {
   "gdEq0": 1188
  },
  "fixedPairGi": {
   "giEq0": 1188
  },
  "legacyGates": {
   "g263": 2663,
   "g26d": 1188,
   "g317": 1188,
   "gnmi": 5695,
   "girq": 2274
  },
  "legacyByBoot": {
   "1": {
    "na": 1188,
    "np": 1188,
    "no": 0,
    "nu": 0
   }
  },
  "legacyNested": {},
  "legacyDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   }
  ],
  "legacyChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   }
  ],
  "legacyLand": {
   "ph$14317": 1188
  },
  "legacySlot": {
   "10": 1188
  },
  "legacyUnpairWhy": {},
  "legacyUnpairPc": {},
  "legacyUnpairGd": {},
  "legacyUnpairGi": {},
  "legacyFirstU": null,
  "legacyLastU": null,
  "inflate": {
   "g263": 0,
   "g26d": 0,
   "g317": 0,
   "gnmi": 0,
   "girq": 0
  }
 },
 "over": {
  "other": 0,
  "fixedGates": {
   "g263": 26495,
   "g26d": 14084,
   "g317": 14084,
   "gnmi": 37395,
   "girq": 17274
  },
  "fixedByBoot": {
   "1": {
    "na": 14084,
    "np": 14084,
    "no": 0,
    "nu": 0
   }
  },
  "fixedNested": {},
  "fixedDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   }
  ],
  "fixedChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   }
  ],
  "fixedLand": {
   "ph$14317": 14084
  },
  "fixedSlot": {
   "10": 14084
  },
  "fixedPairGd": {
   "gdEq0": 14084
  },
  "fixedPairGi": {
   "giEq0": 14084
  },
  "legacyGates": {
   "g263": 26495,
   "g26d": 14084,
   "g317": 14084,
   "gnmi": 37395,
   "girq": 17274
  },
  "legacyByBoot": {
   "1": {
    "na": 14084,
    "np": 14084,
    "no": 0,
    "nu": 0
   }
  },
  "legacyNested": {},
  "legacyDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   }
  ],
  "legacyChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   }
  ],
  "legacyLand": {
   "ph$14317": 14084
  },
  "legacySlot": {
   "10": 14084
  },
  "legacyUnpairWhy": {},
  "legacyUnpairPc": {},
  "legacyUnpairGd": {},
  "legacyUnpairGi": {},
  "legacyFirstU": null,
  "legacyLastU": null,
  "inflate": {
   "g263": 0,
   "g26d": 0,
   "g317": 0,
   "gnmi": 0,
   "girq": 0
  }
 },
 "bossinj": {
  "other": 0,
  "fixedGates": {
   "g263": 49822,
   "g26d": 22146,
   "g317": 22146,
   "gnmi": 111263,
   "girq": 51738
  },
  "fixedByBoot": {
   "1": {
    "na": 12040,
    "np": 12040,
    "no": 0,
    "nu": 0
   },
   "2": {
    "na": 10106,
    "np": 10106,
    "no": 0,
    "nu": 0
   }
  },
  "fixedNested": {},
  "fixedDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   },
   {
    "b": 2,
    "ph$14263": 0,
    "ph$1426d": 1,
    "ph$14317": 0,
    "ph$1ec26": 1,
    "ph$1ec34": 0
   }
  ],
  "fixedChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   },
   {
    "b": 2,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   }
  ],
  "fixedLand": {
   "ph$14317": 22146
  },
  "fixedSlot": {
   "10": 22146
  },
  "fixedPairGd": {
   "gdEq0": 22146
  },
  "fixedPairGi": {
   "giEq0": 22146
  },
  "legacyGates": {
   "g263": 49822,
   "g26d": 32252,
   "g317": 22146,
   "gnmi": 160116,
   "girq": 51738
  },
  "legacyByBoot": {
   "1": {
    "na": 12040,
    "np": 12040,
    "no": 0,
    "nu": 0
   },
   "2": {
    "na": 20212,
    "np": 10106,
    "no": 0,
    "nu": 10106
   }
  },
  "legacyNested": {
   "g26d": 10106
  },
  "legacyDepth": [
   {
    "b": 1,
    "ph$14263": 0,
    "ph$1426d": 0,
    "ph$14317": 0,
    "ph$1ec26": 0,
    "ph$1ec34": 0
   },
   {
    "b": 2,
    "ph$14263": 0,
    "ph$1426d": 1,
    "ph$14317": 0,
    "ph$1ec26": 1,
    "ph$1ec34": 0
   }
  ],
  "legacyChain": [
   {
    "b": 1,
    "ph$14263": 1,
    "ph$1426d": 1,
    "ph$14317": 1,
    "ph$1ec26": 1,
    "ph$1ec34": 1
   },
   {
    "b": 2,
    "ph$14263": 1,
    "ph$1426d": 2,
    "ph$14317": 1,
    "ph$1ec26": 2,
    "ph$1ec34": 1
   }
  ],
  "legacyLand": {
   "ph$14317": 32252
  },
  "legacySlot": {
   "10": 32252
  },
  "legacyUnpairWhy": {
   "superseded": 10106
  },
  "legacyUnpairPc": {
   "826d": 10106
  },
  "legacyUnpairGd": {
   "gdEq0": 10106
  },
  "legacyUnpairGi": {
   "giEq0": 10106
  },
  "legacyFirstU": 34236,
  "legacyLastU": 59978,
  "inflate": {
   "g263": 0,
   "g26d": 10106,
   "g317": 0,
   "gnmi": 48853,
   "girq": 0
  }
 }
};
const normH=o=>{ const out={}; for(const k in (o||{})) out[k]=o[k];
  return JSON.stringify(Object.keys(out).sort().map(k=>[k,typeof out[k]==="object"&&out[k]!==null?normH(out[k]):out[k]])); };
function rowsDepth(rows,key){ return rows.map(row=>{ const o={b:row.b};
  for(const n of NAMES){ const ph=hex5(GATEPH[n]); if(!(ph in row)) throw new Error(key+" 缺门 "+ph); o[hex5(GATEPH[n])]=row[ph]; } return o; }); }
function load(dir,band,tapeArg,FRAMES,modeTag){
  const fp=path.join(dir,"p167_"+band+".jsonl");
  if(!fs.existsSync(fp)) throw new Error("J4 缺运行流 "+fp);
  const R=read(fp), meta=R[0], tail=R.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  if(meta.producer!=="tools/p167_dispatch_ingress.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band+" "+dir);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band+" "+dir);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band+" "+dir);
  if(meta.p5b166Sha!==sha(P166)) throw new Error("J4 p5b166Sha 失配 "+band+" "+dir);
  if(meta.mode!==modeTag) throw new Error("J4 mode="+meta.mode+"≠"+modeTag+" "+band+" "+dir);
  if(tail.mode!==modeTag) throw new Error("J4 tail.mode 错位 "+band+" "+dir);
  if(tail.band!==meta.band||tail.band!==band) throw new Error("J4 带标签错位 "+band);
  if(tail.frames!==meta.frames||tail.frames!==FRAMES) throw new Error("J4 帧数错位 "+band);
  if(tail.boots!==meta.resets.length+1) throw new Error("J4 boots≠resets+1 "+band);
  const A=R.filter(r=>r.t==="a"), P=R.filter(r=>r.t==="p"), O=R.filter(r=>r.t==="o"), U=R.filter(r=>r.t==="u");
  const landHist={},slotHist={};
  for(const r of A){ landHist[r.land]=(landHist[r.land]||0)+1;
    const w=(r.w===null||r.w===undefined)?"null":String(r.w); slotHist[w]=(slotHist[w]||0)+1; }
  if(A.length!==tail.na||A.length!==tail.gates.g26d) throw new Error("G1 #a≠na/g26d "+band+" "+dir+" "+A.length+"/"+tail.na+"/"+tail.gates.g26d);
  if(P.length+O.length!==tail.gates.g317) throw new Error("G1 #p+#o≠g317 "+band+" "+dir);
  if(U.length!==tail.nu) throw new Error("G1 #u≠nu "+band+" "+dir);
  if(A.length-P.length!==U.length) throw new Error("G1 配对守恒 #a−#p≠#u "+band+" "+dir+" "+(A.length-P.length)+"≠"+U.length);
  if(normH(landHist)!==normH(tail.landHist)) throw new Error("G1 landHist 行级≠预聚合 "+band+" "+dir);
  let nestA=0; for(const r of A) if(r.nest) nestA++;
  if(modeTag==="fixed"&&nestA!==0) throw new Error("N1 fixed 档 a 行出现 nest 标记 "+band+" "+nestA);
  const bootRows=R.filter(r=>r.t==="boot").length;
  if(bootRows!==tail.boots-1) throw new Error("G1 boot 行数≠boots−1 "+band+" "+dir);
  const bb=tail.byBoot||{}; let s={na:0,np:0,no:0,nu:0};
  for(const k in bb){ for(const f of ["na","np","no","nu"]) s[f]+=bb[k][f]; }
  if(s.na!==tail.na||s.np!==tail.np||s.no!==tail.no||s.nu!==tail.nu) throw new Error("G1 byBoot 求和≠tail 总计 "+band+" "+dir);
  if(JSON.stringify(tail.inEdgeScan)!==JSON.stringify(["ph$1426d jmp A"])) throw new Error("G6 静态入边≠单入边 "+band+" "+dir+" "+JSON.stringify(tail.inEdgeScan));
  /* N2 钩层结构（归类现算） */
  const depth=rowsDepth(tail.installDepth,"installDepth"), chain=rowsDepth(tail.installChain,"installChain");
  if(depth.length!==tail.boots||chain.length!==tail.boots) throw new Error("N2 层数行数≠boots "+band+" "+dir);
  for(let i=0;i<depth.length;i++){ const d=depth[i],ch=chain[i];
    if(d.b!==i+1||ch.b!==i+1) throw new Error("N2 层数行 boot 序号错位 "+band+" "+dir);
    for(const n of NAMES){ const ph=hex5(GATEPH[n]), idi=!!IS_IDIOM[GATEPH[n]];
      const expPre=(i===0||idi)?0:1;
      if(d[ph]!==expPre) throw new Error("N2 装前遗留层数不符 "+band+" "+dir+" boot"+d.b+" "+ph+"="+d[ph]+" 预期 "+expPre);
      const expChain=(modeTag==="fixed"||i===0||idi)?1:2;
      if(ch[ph]!==expChain) throw new Error("N2 装后我的层数不符 "+band+" "+dir+" boot"+ch.b+" "+ph+"="+ch[ph]+" 预期 "+expChain); } }
  return {rows:R,meta,tail,na:A.length,np:P.length,no:O.length,nu:U.length,landHist,slotHist,nestA,depth,chain,
    gap:tail.gates.g26d-tail.gates.g317};
}
/* 探针腿 P1 */
function probe(file,style,wantChainNonIdiom,wantFires,wantNested){
  if(!file||!fs.existsSync(file)) throw new Error("P1 缺探针输出 "+(file||"(未给 --probe)"));
  const txt=fs.readFileSync(file,"utf8");
  if(!txt.startsWith("PROBE_PASS ")) throw new Error("P1 探针输出不是 PROBE_PASS "+file);
  const p=JSON.parse(txt.slice("PROBE_PASS ".length).trim());
  if(p.style!==style) throw new Error("P1 style="+p.style+"≠"+style);
  if(p.sameCompiledTable!==true) throw new Error("P1 A 腿：两次 boot 不是同一张 compiled 表");
  for(const n of NAMES){ const ph=hex5(GATEPH[n]), idi=!!IS_IDIOM[GATEPH[n]], e=p.boot2pre[ph];
    if(!e) throw new Error("P1 探针缺门 "+ph);
    if(e.idiomEntry!==idi) throw new Error("P1 idiom 归类⇄名册不符 "+ph+" 探针 "+e.idiomEntry+" 名册 "+idi);
    if(e.leftoverHook!==(idi?false:true)) throw new Error("P1 遗留钩件身份不符 "+ph+" "+JSON.stringify(e));
    if(e.layers!==(idi?0:1)) throw new Error("P1 boot2 装前层数不符 "+ph+" "+e.layers); }
  for(const n of NAMES){ const ph=hex5(GATEPH[n]), idi=!!IS_IDIOM[GATEPH[n]];
    const want=idi?1:wantChainNonIdiom;
    if(p.afterBoot2Install.chain[ph]!==want) throw new Error("P1 装后层数不符 "+ph+"="+p.afterBoot2Install.chain[ph]+" 预期 "+want+" style="+style); }
  if(p.afterBoot2Install.oneDispatch.fires!==wantFires||p.afterBoot2Install.oneDispatch.nested!==wantNested)
    throw new Error("P1 一次派发读数不符 style="+style+" "+JSON.stringify(p.afterBoot2Install.oneDispatch)+
      " 预期 fires="+wantFires+"/nested="+wantNested);
  if(p.controlPristine.fires!==1||p.controlPristine.nested!==0) throw new Error("P1 单层对照读数不符 "+JSON.stringify(p.controlPristine));
  return {style,file,fileSha:sha(file),parsed:p};
}
const PR2=probe(PROBE2,"v2",2,2,1), PR3=probe(PROBE3,"v3",1,1,0);
const B={},MD=[],PROPOSED={};
for(const [band,tapeArg,FRAMES] of BANDS){
  const F=load(IN,band,tapeArg,FRAMES,"fixed");
  const L=load(IN2,band,tapeArg,FRAMES,"legacy-doublewrap");
  if(F.gap!==0) throw new Error("G2 fixed 档缺口≠0 "+band+" "+F.gap);
  if(F.nu!==0||F.no!==0) throw new Error("G2 fixed 档 #u/#o≠0 "+band+" "+F.nu+"/"+F.no);
  if(Object.keys(F.tail.nested||{}).length!==0) throw new Error("N1 fixed 档 nested 非空 "+band+" "+JSON.stringify(F.tail.nested));
  const b2=(F.tail.byBoot||{})["2"]||{na:0};
  if(L.tail.gates.g317!==F.tail.gates.g317) throw new Error("D1 legacy.g317≠fixed.g317 "+band+" "+L.tail.gates.g317+"≠"+F.tail.gates.g317);
  if(L.gap!==L.nu) throw new Error("D1 legacy 缺口≠#u "+band+" "+L.gap+"≠"+L.nu);
  if(L.gap!==b2.na) throw new Error("D1 legacy 缺口≠fixed boot2.na "+band+" "+L.gap+"≠"+b2.na);
  if(L.tail.gates.g26d!==F.tail.gates.g26d+b2.na) throw new Error("D1 legacy.g26d≠fixed.g26d+boot2.na "+band+" "+L.tail.gates.g26d);
  if(L.nu!==b2.na) throw new Error("D1 legacy.nu≠boot2.na "+band+" "+L.nu+"≠"+b2.na);
  if(((L.tail.nested||{}).g26d||0)!==b2.na) throw new Error("D1 legacy.nested.g26d≠boot2.na "+band);
  const G6_=p166.bands[band].gates;
  if(!SKIP.has("D2")){
    for(const k of ["g263","g26d","g317","gnmi"]) if(L.tail.gates[k]!==G6_[k]) throw new Error("D2 legacy.gates."+k+"⇄p5b166 失配 "+band+" "+L.tail.gates[k]+"≠"+G6_[k]);
    if(normH(L.tail.d317)!==normH(p166.bands[band].d317)) throw new Error("D2 d317⇄p5b166 失配 "+band);
  }
  if(L.no!==PIN[band].other) throw new Error("G-other legacy o 行数≠钉 "+band+" "+L.no+"≠"+PIN[band].other);
  const corrected={},inflate={};
  for(const n of NAMES){ corrected[n]=F.tail.gates[n]; inflate[n]=L.tail.gates[n]-F.tail.gates[n];
    let post=0; for(const row of (F.tail.gatesByBoot||[])) if(row.b>=2) post+=row[n]||0;
    if(IS_IDIOM[GATEPH[n]]){ if(inflate[n]!==0) throw new Error("D3 idiom 入口门出现膨胀 "+band+" "+n+"="+inflate[n]); }
    else if(inflate[n]!==post) throw new Error("D3 非 idiom 门膨胀≠boot≥2 到站数 "+band+" "+n+" "+inflate[n]+"≠"+post); }
  const meas={ fixedGates:F.tail.gates, fixedByBoot:F.tail.byBoot, fixedNested:F.tail.nested,
    fixedDepth:F.depth, fixedChain:F.chain, fixedLand:F.landHist, fixedSlot:F.slotHist,
    fixedPairGd:F.tail.pairGd||{}, fixedPairGi:F.tail.pairGi||{},
    legacyGates:L.tail.gates, legacyByBoot:L.tail.byBoot, legacyNested:L.tail.nested,
    legacyDepth:L.depth, legacyChain:L.chain, legacyLand:L.landHist, legacySlot:L.slotHist,
    legacyUnpairWhy:L.tail.unpairWhy||{}, legacyUnpairPc:L.tail.unpairPc||{},
    legacyUnpairGd:L.tail.unpairGd||{}, legacyUnpairGi:L.tail.unpairGi||{},
    legacyFirstU:L.tail.firstU, legacyLastU:L.tail.lastU, inflate };
  PROPOSED[band]=meas;
  if(DUMPPIN) continue;
  for(const k of PINKEYS) if(PIN[band][k]===UNPIN) throw new Error("PIN 未填 "+band+"."+k);
  for(const k of PINKEYS){ const v=meas[k];
    if(typeof v==="number"){ if(v!==PIN[band][k]) throw new Error("钉失配 "+band+"."+k+" 实测 "+v+"≠钉 "+PIN[band][k]); }
    else if(normH(v)!==normH(PIN[band][k])) throw new Error("钉失配 "+band+"."+k+" 实测 "+normH(v)+"≠钉 "+normH(PIN[band][k])); }
  B[band]={frames:F.tail.frames,boots:F.tail.boots,
    fixed:{gates:F.tail.gates,gatesByBoot:F.tail.gatesByBoot,gap:F.gap,na:F.na,np:F.np,no:F.no,nu:F.nu,
      byBoot:F.tail.byBoot,nested:F.tail.nested,installDepth:F.depth,installChain:F.chain,
      landHist:F.landHist,slotHist:F.slotHist,pairGd:F.tail.pairGd,pairGi:F.tail.pairGi},
    legacy:{gates:L.tail.gates,gap:L.gap,na:L.na,np:L.np,no:L.no,nu:L.nu,byBoot:L.tail.byBoot,nested:L.tail.nested,
      installDepth:L.depth,installChain:L.chain,unpairWhy:L.tail.unpairWhy,unpairPc:L.tail.unpairPc,
      unpairGd:L.tail.unpairGd,unpairGi:L.tail.unpairGi,firstU:L.tail.firstU,lastU:L.tail.lastU,
      boot2RealNa:b2.na,landHist:L.landHist,slotHist:L.slotHist},
    corrected,inflate,p166Gates:G6_,samples:F.tail.samples||{}};
  MD.push(`| ${band} | ${F.tail.frames} | ${F.tail.boots} | ${F.tail.gates.g26d}/${F.tail.gates.g317} | ${F.gap} | ${L.tail.gates.g26d}/${L.tail.gates.g317} | ${L.gap} | ${b2.na} | ${((L.tail.nested||{}).g26d||0)} | ${L.chain.length>=2?L.chain[1]["ph$1426d"]:1} |`);
}
if(DUMPPIN){ console.log(JSON.stringify(PROPOSED,null,1)); process.exit(0); }
const doc={schema:"dd2-p5b167/v2",generatedBy:"tools/p167_summarize.js",toolSha:sha(__filename),
  instrumentSha:sha(TOOL),staticSha:sha(STATIC),probeToolSha:sha(PROBE_TOOL),p5b166Sha:sha(P166),
  idiomRosterSha:sha(path.join(W,"..","idiom","index.js")),
  gateClass:Object.fromEntries(NAMES.map(n=>[hex5(GATEPH[n]),IS_IDIOM[GATEPH[n]]?"idiom-entry":"native"])),
  note:"fixed＝每 boot 解链到首轮原件再装（幂等单层，装后层数≠1 启动即抛）；legacy-doublewrap＝逐字复现 p166/P5b167-v2 的 base=cpu.compiled[ph] 安装口径。缺口只存在于 legacy 档＝仪器侧二次计数。",
  probe:{v2:{style:PR2.style,fileSha:PR2.fileSha,readings:PR2.parsed},v3:{style:PR3.style,fileSha:PR3.fileSha,readings:PR3.parsed}},
  pins:PIN,bands:B};
if(MUT){ fs.writeFileSync(MUT,JSON.stringify(doc,null,1)); console.log("MUT_OUT ok"); process.exit(0); }
fs.writeFileSync(OUT+".json",JSON.stringify(doc,null,1)+"\n");
const md=["# P5b167 派发器入口缺口逐笔归因（schema dd2-p5b167/v2）","",
 "同一份仪器字节跑两档：`fixed`＝每 boot 把表项解链到首轮原件再装钩（幂等恒单层，装完数自己层数≠1 启动即抛）；",
 "`legacy-doublewrap`＝逐字复现 p166／P5b167-v2 的安装口径 `base=cpu.compiled[ph]`（boot≥2 时 base 就是自家上一轮钩件）。","",
 "| 带 | 帧 | boots | fixed g26d/g317 | fixed 缺口 | legacy g26d/g317 | legacy 缺口 | boot2 真到站(fixed) | legacy nested.g26d | legacy boot2 装后层数(ph$1426d) |",
 "|---|---|---|---|---|---|---|---|---|---|",...MD,"",
 "## 结论",
 "- **机器侧**：g26d→g317 在 pause/over/bossinj 三带都是严格 1:1（含 bossinj 跨 boot）：fixed 档 `g26d==g317`、`#u==0`、`#o==0` 逐带绿（G2）。",
 "- **仪器侧**：p166⑤ 与本仪器 v2 的 10106 差额＝自家钩件在第二个 boot 起被套第二层。机理三腿（tools/p167_probe_hookchain.js，不跑带）：",
 "  A 两次 boot 的 `cpu.compiled` 是同一张对象（`enableCompiled` 里 `require(genPath)` 的模块缓存表）；",
 "  B boot2 时 applyIdioms 把 idiom 入口（ph$14263/ph$14317/ph$1ec34）表项重置回 shell，非 idiom 入口（**ph$1426d/ph$1ec26**）表项**身份等于**首轮钩件＝遗留；",
 "  C 按 v2 口径装完后一次派发（`step()` 的编译档派发就是 `fn(this)`）计数 +2 且钩件自嵌套 1 次；v3 口径 +1 且 0；单层对照 1/0。",
 "- **算术闭合**（D1，同字节两档互算）：`legacy 缺口 == legacy #u == legacy nested.g26d == fixed boot2 真到站数`，且 `legacy.g26d == fixed.g26d + boot2 真到站数`。",
 "- **锚定**（D2）：legacy 档 gates{g263,g26d,g317,gnmi}＋d317 与 p5b166 发布值逐带逐格相等＝先证实「legacy 档就是那台仪器的口径」，再拿发布数字算差额（转写≠独立确认）。",
 "- **勘正账**（D3，逐带发布 corrected＝fixed.gates、inflate＝legacy−fixed）：idiom 入口门 inflate 恒 0；非 idiom 门 inflate＝该门 boot≥2 的到站数。",
 "  bossinj 带（boots=2）受影响的是 g26d 与 **gnmi** 两个门 ⇒ p5b166 件里这两个门的 bossinj 数含二次计数，`corrected` 为校正值；其余两带 boots=1，两档读数逐字相同，p166 数字不受影响。",
 "- **措辞勘正**：p166⑤「bossinj 带 g26d−g317=10106 ⇒ 派发器入边不止 ph$1426d 一路」作废——静态单入边（G6：字节形扫描恰 1 条）与动态严格 1:1（G2）同向，那半句本就是差额的推测措辞，动态侧相反。","",
 "## 判据",
 "J4 sha 族（producer/static/tape/p5b166）＋带标签＋帧数＋boots⇄resets＋mode 字段（两档各查）；",
 "G1 行级守恒（#a==na==g26d ∧ landHist 行级⇄预聚合 ∧ #p+#o==g317 ∧ #a−#p==#u ∧ byBoot 求和⇄tail ∧ boot 行数⇄boots−1）；",
 "G2 fixed 严格 1:1 逐带；N1 fixed nested 恒空＋a 行无 nest 标记（legacy 档 nested.g26d 逐带钉）；",
 "N2 钩层结构：装前遗留层数 boot1 全 0、boot≥2 非 idiom 门 1／idiom 门 0；装后我的层数 fixed 恒 1、legacy boot≥2 非 idiom 门 2（归类由 idiom 名册现算，不抄字面）；",
 "D1 差额算术闭合；D2 p166 出版物锚定；D3 膨胀量账（idiom 门恒 0，非 idiom 门＝boot≥2 到站数）；",
 "P1 探针腿（同一张表／boot2 不对称重置／一次派发 2 笔+自嵌套 1 vs 1 笔+0，单层对照 1/0，探针内建 idiom 归类⇄名册核对）；",
 "G3/G3b 落点/槽0 直方逐带两档各钉；G6 静态可见入边＝单入边（字节形口径，jmpi／间址目标不在扫描面＝登记局限）。","",
 "## 只登记不作判据（声明盲区）",
 "a 行 x/a/pc/sl 字段、p 行 pd 明细、samples 样本行、o 行现场、boot 行、girq 门（IRQ 只作交叠窗口分母，本批不对 IRQ 下结论）。"];
fs.writeFileSync(OUT+".md",md.join("\n")+"\n");
console.log("SUMMARIZE ok bands="+Object.keys(B).join(","));


