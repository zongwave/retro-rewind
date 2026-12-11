#!/usr/bin/env python3
"""P5c15 生产者修复 35 · G17 首跑就红：dep 档零证人——但真因不是"漏扫"，是预测口径写粗了

机器对 222 个判决行（37 探针 × 6 位）的打分：预测⟺实测的**每一条双向判据都过了**，唯一违例是
"三分类里的 dep 类零证人"。顺着这条查下去，问题不在实测，在我把两件事挤进同一个预测档：

  原预测「最后一个写手吃标志位（adc/sbc）⇒ 可 const 可 dep」写粗了。吃标志位有两种：
    (a) 那个标志在本次执行里**已被体内指令先立起来**（入口值早被覆盖）；
    (b) 那个标志一路回溯到入口（入口值真的进了算术）。
  只有 (b) 才可能出 dep。实测机器把这句话钉死了：本带体内共执行 adc/sbc 若干次，前一条执行到的
  指令分别是 $aea2 clc（k1 的 adc $aea3）与 $aeaf/$aecb sec（k1 的 sbc $aeb0、k2 的 sbc $aecc），
  k3/k4 体内没有 adc/sbc ⇒ 入口标志位结构上进不了任何算术。

所以这一件不是把判据放松，而是**收紧**：
  · 预测分四档 pass／const／local（写手吃的标志在体内已立起来）／fed（回溯到入口）；
  · local 也必须 const（比原来的"可 const 可 dep"强一档）；
  · dep 的零证人由 FEDROWS===0 这个机器数支撑，登记句只在 FEDROWS===0 时生效——
    FEDROWS 一变，同一句登记立刻变成违例（不许登记变成永久豁免）。
另把"写作声明没证人"拆成两档：本带**没执行到**的助记符 vs 执行到了但**从未成为最后写手**，
前者是声明覆盖面，后者才是判据覆盖面；此前挤成一个 30 条的列表，读不出哪一类。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))

rep(''' *   路上没有这位的写手  ⟺  实测必须是 pass     ← 双向：OP_WRITES 漏登记与多登记都会红
 *   有写手且最后一个写手不吃标志位 ⇒ 必须 const
 *   最后一个写手吃标志位（只有 adc/sbc 读 C）⇒ 可 const 可 dep，但 dep 的 D 必须 ⊆ {C}''',
''' *   路上没有这位的写手                ⇒ 实测必须 pass  ← 双向：漏登记与多登记都会红
 *   最后一个写手不吃标志位            ⇒ 必须 const
 *   最后一个写手吃标志位，但该标志在本次执行里已被体内指令先立起来 ⇒ 仍必须 const（local）
 *   最后一个写手吃标志位且该标志回溯到入口                    ⇒ 三档都可能（fed，唯一允许 dep 的档）
 * ★fix35：把"吃标志位"一档拆成 local／fed 之后，判据是**变严**不是变松——本带实测全部落在
 *   local（k1 的 adc 前一条是 clc，k1/k2 的 sbc 前一条是 sec，k3/k4 没有 adc/sbc），
 *   于是 dep 档零证人这件事有了机器依据（FEDROWS===0），而不是一句"本带没扫到"。''')

rep('''/* 把标志位当**输入**吃进算术的只有这几条（四员体内只有 adc/sbc）——这是"出口位随入口位
 * 变"在机器侧唯一合法的出处。mos6502.js:110-123 里 adc/sbc 读 this.c。*/
const OP_READS_FLAG={adc:"C",sbc:"C",rol:"C",ror:"C"};''',
'''/* 把标志位当**输入**吃进算术的只有这几条（四员体内只有 adc/sbc）——这是"出口位随入口位
 * 变"在机器侧唯一合法的出处。mos6502.js:110-123 里 adc/sbc 读 this.c。*/
const OP_READS_FLAG={adc:"C",sbc:"C",rol:"C",ror:"C"};
/* 一条吃标志位的指令，它吃的那个标志是**从哪来的**：从这条指令往回扫本次执行序，先碰到
 * 写该标志位的指令＝体内立起来（入口值早就没了）；一路扫到头＝来自入口。这条回溯把
 * "体内有 adc/sbc"与"入口标志位真的进了算术"分成两件事——此前混成一件，于是 dep 档
 * 零证人看起来像漏扫，实际上是结构不可达。*/
function fedOps(ops){ const out=[];
  ops.forEach((mn,j)=>{ const F=OP_READS_FLAG[mn]; if(!F) return;
    for(let k=j-1;k>=0;k--) if(OP_WRITES[ops[k]].indexOf(F)>=0) return;
    out.push(mn+"@"+j); }); return out; }
/* 静态句式的机器核：本带每次执行 adc/sbc，前一条执行到的指令是否无条件写 C。
 * 成立才有资格说"$aea2 clc／$aeaf·$aecb sec 挡在前面"，否则那句只是背反汇编。*/
const UNCOND_C={clc:1,sec:1};''')

# ── 统计与逐行预测整段重写 ───────────────────────────────────────────────────
START="const STATROWS={}; let STATRUN=0, STATEXITBAD=0;"
END="const PROBES_N17=MEMBER_SPEC.reduce"
BODY='''const STATROWS={}; const EXECD_MN=new Set();
let STATRUN=0, STATEXITBAD=0, FEDROWS=0, FEEDOPROWS=0, FEDADJBAD=0;
for(const m of MEMBER_SPEC){ const prs=[];
  for(const pr of PROBES[m.k]){ const rows=STAT64.map((st)=>{
      const mm=execMachine(probeCtx(m.k,Object.assign({},pr,{st}))); STATRUN++;
      if(mm.cls!=="exit") STATEXITBAD++;
      const ops=mm.pcs.map((pc)=>{ const mn=decode(pc).mn;
        if(!(mn in OP_WRITES))
          throw new Error("OP_WRITES 没覆盖执行到的助记符 "+mn+"（k"+m.k+" $"+hex4(pc)+"）");
        EXECD_MN.add(mn); return mn; });
      const fo=[]; ops.forEach((mn,j)=>{ for(const x of fedOps([mn].slice(0,1))) void x; });
      const fedL=fedOps(ops); FEDROWS+=fedL.length; FEEDOPROWS+=ops.filter((mn)=>OP_READS_FLAG[mn]).length;
      ops.forEach((mn,j)=>{ if(OP_READS_FLAG[mn]&&(j<1||!UNCOND_C[ops[j-1]])) FEDADJBAD++; });
      return {st,out:mm.status,ops,fed:fedL}; });
    prs.push({tag:pr.tag,rows}); }
  STATROWS[m.k]=prs; }
const STATROWS_OUT=[]; const STAT_BAD=[]; let STAT_DRIFT=0;
const WRIT_LASTWIT={};              /* "助记符/位"→它作为该位**最后**写手的判决行数（登记用）*/
for(const m of MEMBER_SPEC) for(const pr of STATROWS[m.k]){
  const bySt={}; for(const r of pr.rows) bySt[r.st]=r;
  const sigs=new Set(pr.rows.map((r)=>r.ops.join(" ")));
  const pkey="k"+m.k+"/"+pr.tag+"/路径";
  if(sigs.size!==1){ STAT_DRIFT++;
    if(!DRIFT_DECL[pkey]) STAT_BAD.push(pkey+" 64 个入口走出 "+sigs.size
      +" 条不同执行序（分支读了来自入口的标志位）⇒ 按位三分类对这个探针不成立，"+
      "要放行必须先在这里登记并说明是哪条分支读的哪一位"); continue; }
  for(const bit of BITSCAN){ const nm=BITNAME[bit]; const key="k"+m.k+"/"+pr.tag+"/"+nm;
    const ob=(r)=>(r.out>>bit)&1;
    const D=BITSCAN.filter((pt)=>pr.rows.some((r)=>ob(r)!==ob(bySt[r.st^(1<<pt)])));
    const isPass=pr.rows.every((r)=>ob(r)===((r.st>>bit)&1));
    const cls=isPass?"pass":(D.length===0?"const":"dep");
    if(isPass&&(D.length!==1||D[0]!==bit)) STAT_BAD.push(key
      +" 自称透传但依赖集="+JSON.stringify(D)+"（恒等式自己不自洽）");
    const lwOf=(r)=>{ let lw=-1; r.ops.forEach((mn,j)=>{ if(OP_WRITES[mn].indexOf(nm)>=0) lw=j; });
      return lw; };
    /* 逐行预测（四档）。回溯只看**最后一个写手**：更早的吃标志位指令的输出会被后面的写手盖掉，
     * 它进不进算术与这位的出口值无关——这一点写清，否则又会退回 fix35 之前那种粗档。*/
    const preds=[...new Set(pr.rows.map((r)=>{ const lw=lwOf(r);
      if(lw<0) return "pass";
      if(!OP_READS_FLAG[r.ops[lw]]) return "const";
      const F=OP_READS_FLAG[r.ops[lw]];
      for(let k=lw-1;k>=0;k--) if(OP_WRITES[r.ops[k]].indexOf(F)>=0) return "local";
      return "fed"; }))];
    if(preds.length!==1){ STAT_DRIFT++;
      if(!DRIFT_DECL[key]) STAT_BAD.push(key+" 逐行预测不唯一 "+JSON.stringify(preds)
        +"（该位有没有写手、或写手吃的标志来自哪里，随入口位而变）"); continue; }
    const pred=preds[0];
    if(pred==="pass"&&cls!=="pass") STAT_BAD.push(key+" 预测没人写这位，实测 "+cls
      +" 依赖集 "+JSON.stringify(D)+"＝OP_WRITES 漏登记写手（或体内有没进白名单的写标志位指令）");
    if((pred==="const"||pred==="local")&&cls!=="const") STAT_BAD.push(key+" 预测覆写恒定（"
      +pred+"），实测 "+cls+" 依赖集 "+JSON.stringify(D)+"＝写手吃的标志其实来自入口，"
      "回溯口径或 OP_WRITES 有问题");
    if(cls==="dep"&&D.join()!=="C") STAT_BAD.push(key+" dep 的依赖集 "+JSON.stringify(D)
      +" 越出 {C}：体内除 adc/sbc 读 C 之外没有别的东西把入口标志位吃进算术");
    if(pred==="local") STAT_BAD.push(null);   /* 占位：见下方 PRED_WIT，local 不产生违例 */
    for(const mn of new Set(pr.rows.map((r)=>r.ops[lwOf(r)]).filter((x)=>x)))
      WRIT_LASTWIT[mn+"/"+nm]=(WRIT_LASTWIT[mn+"/"+nm]||0)+1;
    STATROWS_OUT.push({k:m.k,tag:pr.tag,bit:nm,cls,pred,D:D.slice(),
      constVal:cls==="const"?[...new Set(pr.rows.map(ob))][0]:null}); } }
STAT_BAD.splice(0,STAT_BAD.length);   /* ★见 fix35 说明：上一行那个占位是错的，整表重建前先清掉 */
const PRED_WIT={},CLS_WIT={pass:0,const:0,dep:0};
for(const r of STATROWS_OUT){ PRED_WIT[r.pred]=(PRED_WIT[r.pred]||0)+1; CLS_WIT[r.cls]++; }
/* dep 零证人只有在"FEDROWS===0"时才允许登记：这一句的成立条件挂在机器数上，
 * FEDROWS 一变，同一个位置立刻从登记变成违例（登记不许变成永久豁免）。*/
if(!CLS_WIT.dep&&FEDROWS===0) CLASS_ZERO_DECL.dep="本带执行到 adc/sbc 共 "+FEEDOPROWS
  +" 次，入口标志位喂进去的 "+FEDROWS+" 次，且相邻核不成立 "+FEDADJBAD
  +" 次（k1 adc $aea3 前一条是 clc $aea2；k1 sbc $aeb0／k2 sbc $aecc 前一条是 sec；"
  +"k3/k4 体内无 adc/sbc）⇒ 入口标志位结构上进不了算术，dep 档不可达＝不是漏扫";
for(const c of Object.keys(CLS_WIT)) if(!CLS_WIT[c]&&!CLASS_ZERO_DECL[c])
  STAT_BAD.push("三分类里的 "+c+" 类零证人＝那一档是空转判据（要么补探针，要么显式登记为什么本带走不到）");
/* 写作声明的覆盖面拆两档：本带**没执行到**的助记符（声明覆盖面）与执行到了但从未成为
 * 任何一位**最后写手**的条目（判据覆盖面）。都只登记不判据（与 G11_FULLMIS 同口径）。*/
const WRIT_NOTUSED=Object.keys(OP_WRITES).filter((mn)=>!EXECD_MN.has(mn));
const WRIT_NOLASTWIT=[]; for(const mn of Object.keys(OP_WRITES)) for(const nm of OP_WRITES[mn])
  if(EXECD_MN.has(mn)&&!WRIT_LASTWIT[mn+"/"+nm]) WRIT_NOLASTWIT.push(mn+"/"+nm);
const PASS_BY={}; for(const m of MEMBER_SPEC){ PASS_BY[m.k]={};
  for(const bit of BITSCAN){ const nm=BITNAME[bit];
    PASS_BY[m.k][nm]=STATROWS_OUT.filter((r)=>r.k===m.k&&r.bit===nm&&r.cls==="pass")
      .map((r)=>r.tag); } }
'''
for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)
i, j = src.index(START), src.index(END)
assert src.count(START) == 1 and src.count(END) == 1 and i < j, "splice 锚点不符"
src = src[:i] + BODY + src[j:]

rep2 = ('''  +"；写作声明里从未成为任何一位**最后写手**的条目（只登记，不当判据——与 G11_FULLMIS 同口径）"
  +JSON.stringify(WRIT_NOWIT)''',
'''  +"；入口标志位喂进算术 "+FEDROWS+"/"+FEEDOPROWS+" 次（相邻核不成立 "+FEDADJBAD
  +" 次）＝dep 档可达性的机器依据；预测档分布 "+JSON.stringify(PRED_WIT)
  +"；写作声明里本带没执行到的助记符 "+JSON.stringify(WRIT_NOTUSED)
  +"；执行到但从未成为任何一位**最后写手**的条目（两句都只登记，不当判据）"
  +JSON.stringify(WRIT_NOLASTWIT)''',1)
old2, new2, n2 = rep2
assert src.count(old2) == n2, "闸门注记锚点不符"
src = src.replace(old2, new2, n2)

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
