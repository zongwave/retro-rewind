#!/usr/bin/env python3
"""P5c15 生产者新增 8 · G17 逐(探针×位) 重做 ＋ G16 跨通道表读法

两件都不是"再加一条统计"，而是把两条**从没判过/判错了**的口径接上判据。

G17（重做，旧块是已知缺陷）
  旧块（BITNAME/PASSTHRU_DECL/STATCLASS/STAT_MIXED/STAT_READS 那一段）有两处硬伤：
    ① 算完没有任何闸门读它——闸门表里根本没有 G17 这一条 ⇒ "status 位透传"这句话从
      写下来那天起一次都没被判过。判据没接线＝判据不存在。
    ② 声明按**成员**登记透传集，把 C 列进 k3/k4 的透传集。实测 C 只在 neg 探针上透传
      （neg 腿体内根本没有 cmp；cmp 在本参照机里写 N/Z/C，mos6502.js:125），成员级聚合
      里 C 既不是全透传也不是全覆写 ⇒ 旧块一旦接上闸门就会红。它一直安静躺着，正是
      因为 ①。教训＝透传是**逐(探针×位)**的性质，不是成员的性质。
  新口径：同一探针把除这一位以外的输入全钉死 ⇒ 出口位必是入口各位的函数，于是
    pass（出口位恒等入口位）／const（对所有入口位都不变＝被覆写成定值）／
    dep（其余，且必须把"到底随哪一位变"的依赖集 D 算出来登记）三类穷尽。
  预测侧是第二份口径，不看实测：OP_WRITES 逐条对着参照机抄，再按该探针 64 行**各自
  实际走过的指令序列**算——路上没有写手 ⟺ 实测必须 pass（双向：漏登记与多登记都红）；
  最后一个写手不吃标志位 ⇒ 必须 const；只有 adc/sbc 把入口 C 吃进算术 ⇒ dep 的 D 必须 ⊆ {C}。
  另立两条现场检查：入口位还能决定**走哪条路**（分支读标志位）⇒ 执行序签名与逐行预测
  都必须 64 行一致，不一致即 pathDrift，默认空集、出现即红。

G16（跨通道）
  本通道全部四员的入口都来自"静态读 $AE79 双字节表项"这一件事（PRG[址] 直读）。此前它
  只有静态自证（表双读数、与采集器 meta 对拍），没有实战反证。实战带
  dd2-advtail-live/v1 的每条 hop 有两个**互相独立的机器侧读数**：obs.head 是机器从流首
  字节读到的那个字节（tools/advtail.js:159 readByte(ha)），obs.disp 是 jmpi ($2B) 之后
  cpu.pc 的实际落点（tools/advtail.js:175）。派发头 $AE66 的口径是 lda ($29),Y → asl
  （丢 bit7）→ tay → lda $AE79,Y ⇒ 表下标＝head&$7F。判据＝ENT[head&$7F] === disp 逐跳。
  两处容易自己骗自己的地方写进代码注释：
    ① k0 的表下标是 0，判缺席**必须显式比 undefined/用 indexOf<0**——探索脚本第一版写成
      !ENT[k]，把 644 次 k0 观测（表项 $AE9D＝终止者）整批当成"落点不在表里"；
    ② 方向只有 obs.disp 集合 ⊆ 现扫表项值集合，反向本来就不该成立（18 项表里没跑过的
      项＝观测带覆盖不足）；且本带必须有**表外**落点证人，否则这条包含判据是空转。
  本批四员 k1 的 0 次同样只判观测带覆盖不足（与 P5c14 的 $B043 口径一致），缺席用集合
  恒等声明：换带后 k1 一旦出现，声明会红，逼下一批改。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()

NEW17 = '''/* ── G17 status 位分类（本批重做）：逐(探针×位) 三分类 ＋ 写作集双向预测 ────────
 * 旧块的两处硬伤（登记，不遮掩）：
 *   ① 算完没有闸门读它 ⇒ "status 位透传"这句话从没被判过一次（判据没接线＝判据不存在）；
 *   ② 声明 PASSTHRU_DECL 按**成员**登记透传集，把 C 列进 k3/k4：实测 C 只在 neg 探针
 *     （那条腿体内根本没有 cmp——cmp 在参照机里写 N/Z/C，core/cpu/mos6502.js:125）上透传，
 *     成员级聚合里 C 既非全透传也非全覆写 ⇒ 接上闸门就会红。它一直安静躺着，正是因为 ①。
 *     教训＝透传是**逐(探针×位)**的性质，不是成员的性质。
 * 三分类口径。同一探针把除这一位以外的输入全钉死 ⇒ 出口位必是入口各位的函数，于是三类穷尽：
 *   pass  ＝64 行出口位恒等入口位（这位在这条路上根本没人写）
 *   const ＝出口位对所有入口位都不变（体内把它覆写成定值）
 *   dep   ＝其余；dep 必须把"到底随哪一位变"的依赖集 D 算出来登记——受别的入口位驱动
 *            与受它自己驱动是两件事，不许只登记"变了"。
 * 预测侧＝第二份口径，不看实测：OP_WRITES 逐条对着参照机抄，再按该探针 64 行**各自实际
 * 走过的指令序列**算：
 *   路上没有这位的写手  ⟺  实测必须是 pass     ← 双向：OP_WRITES 漏登记与多登记都会红
 *   有写手且最后一个写手不吃标志位 ⇒ 必须 const
 *   最后一个写手吃标志位（只有 adc/sbc 读 C）⇒ 可 const 可 dep，但 dep 的 D 必须 ⊆ {C}
 * 另有两条现场检查：入口位还能决定**走哪条路**（分支读标志位）⇒ 逐探针比 64 行的执行序
 * 签名、逐位比逐行预测；不一致即 pathDrift，声明默认空集，出现即红、悬空也红。*/
const BITNAME={7:"N",6:"V",4:"b",2:"I",1:"Z",0:"C"};
const BITSCAN=[7,6,4,2,1,0];
/* 不可观测位必须点名，不能靠"没扫"蒙过去：*/
const BIT_BLIND={5:"入口位恒置 1（STAT64 也恒 1）⇒ 这一位上透传与覆写不可分辨",
  3:"D=1 由 G12 在入口拒判 ⇒ 本扫描的 64 个入口里根本没有 D=1 点"};
/* 写作声明：逐条对着 core/cpu/mos6502.js 抄——adc/sbc:110-123 写 N,V,Z,C **且读 C**；
 * cmp:125 写 N,Z,C；nz() 系（lda/ldx/ldy/and/ora/eor/inc/dec）只写 N,Z；clc/sec 写 C；
 * cli/sei 写 I；sta/stx/sty/分支/jmp/纯转移不碰标志。按助记符登记在本通道是安全的：
 * ASL/ROL 这类"寄存器形式与内存形式行为不同"的助记符根本不在四员体内。
 * ★这份表说的是"这类指令会碰哪几位"，不是实测摘要：碰没碰到由上面的双向判据打分。*/
const OP_WRITES={lda:"NZ",ldx:"NZ",ldy:"NZ",and:"NZ",eor:"NZ",ora:"NZ",inc:"NZ",dec:"NZ",
  cmp:"NZC",adc:"NVZC",sbc:"NVZC",sec:"C",clc:"C",sei:"I",cli:"I",bit:"NZV",
  sta:"",stx:"",sty:"",bpl:"",bmi:"",bvc:"",bvs:"",bcc:"",bcs:"",beq:"",bne:"",
  tay:"",tax:"",txa:"",tya:"",iny:"",dey:"",inx:"",dex:"",jmp:""};
/* 把标志位当**输入**吃进算术的只有这几条（四员体内只有 adc/sbc）——这是"出口位随入口位
 * 变"在机器侧唯一合法的出处。mos6502.js:110-123 里 adc/sbc 读 this.c。*/
const OP_READS_FLAG={adc:"C",sbc:"C",rol:"C",ror:"C"};
/* 逐行预测用的路径漂移声明（默认空集＝本带每条探针的 64 个入口必须走同一条路）*/
const DRIFT_DECL={};
/* 三分类里某一类零证人的登记（应空：三类都必须有证人，否则那一档是空转判据）*/
const CLASS_ZERO_DECL={};
const STATROWS={}; let STATRUN=0, STATEXITBAD=0;
for(const m of MEMBER_SPEC){ const prs=[];
  for(const pr of PROBES[m.k]){ const rows=STAT64.map((st)=>{
      const mm=execMachine(probeCtx(m.k,Object.assign({},pr,{st}))); STATRUN++;
      if(mm.cls!=="exit") STATEXITBAD++;
      return {st,out:mm.status,ops:mm.pcs.map((pc)=>{ const mn=decode(pc).mn;
        if(!(mn in OP_WRITES))
          throw new Error("OP_WRITES 没覆盖执行到的助记符 "+mn+"（k"+m.k+" $"+hex4(pc)+"）");
        return mn; })}; });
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
    const preds=[...new Set(pr.rows.map((r)=>{ const lw=lwOf(r);
      if(lw<0) return "pass";
      for(let j=0;j<=lw;j++) if(OP_READS_FLAG[r.ops[j]]) return "open";
      return "const"; }))];
    if(preds.length!==1){ STAT_DRIFT++;
      if(!DRIFT_DECL[key]) STAT_BAD.push(key+" 逐行预测不唯一 "+JSON.stringify(preds)
        +"（该位有没有写手随入口位而变）"); continue; }
    const pred=preds[0];
    if(pred==="pass"&&cls!=="pass") STAT_BAD.push(key+" 预测没人写这位，实测 "+cls
      +" 依赖集 "+JSON.stringify(D)+"＝OP_WRITES 漏登记写手（或体内有没进白名单的写标志位指令）");
    if(pred==="const"&&cls!=="const") STAT_BAD.push(key+" 预测覆写恒定，实测 "+cls
      +" 依赖集 "+JSON.stringify(D)+"＝那位写手的输出其实吃了入口标志位，OP_READS_FLAG 少登记");
    if(pred==="open"&&cls==="pass") STAT_BAD.push(key
      +" 预测有写手且写手吃标志位，实测却透传＝OP_WRITES 多登记");
    if(cls==="dep"&&D.join()!=="C") STAT_BAD.push(key+" dep 的依赖集 "+JSON.stringify(D)
      +" 越出 {C}：体内除 adc/sbc 读 C 之外没有别的东西把入口标志位吃进算术");
    for(const mn of new Set(pr.rows.map((r)=>r.ops[lwOf(r)]).filter((x)=>x)))
      WRIT_LASTWIT[mn+"/"+nm]=(WRIT_LASTWIT[mn+"/"+nm]||0)+1;
    STATROWS_OUT.push({k:m.k,tag:pr.tag,bit:nm,cls,pred,D:D.slice(),
      constVal:cls==="const"?[...new Set(pr.rows.map(ob))][0]:null}); } }
const CLS_WIT={pass:0,const:0,dep:0};
for(const r of STATROWS_OUT) CLS_WIT[r.cls]++;
for(const c of Object.keys(CLS_WIT)) if(!CLS_WIT[c]&&!CLASS_ZERO_DECL[c])
  STAT_BAD.push("三分类里的 "+c+" 类零证人＝那一档是空转判据（要么补探针，要么显式登记为什么本带走不到）");
/* 写作声明的证人覆盖：只登记不判据（与 G11_FULLMIS 同口径——登记 ≠ 判据，两件事不许混写）*/
const WRIT_NOWIT=[]; for(const mn of Object.keys(OP_WRITES)) for(const nm of OP_WRITES[mn])
  if(!WRIT_LASTWIT[mn+"/"+nm]) WRIT_NOWIT.push(mn+"/"+nm);
const PASS_BY={}; for(const m of MEMBER_SPEC){ PASS_BY[m.k]={};
  for(const bit of BITSCAN){ const nm=BITNAME[bit];
    PASS_BY[m.k][nm]=STATROWS_OUT.filter((r)=>r.k===m.k&&r.bit===nm&&r.cls==="pass")
      .map((r)=>r.tag); } }
const PROBES_N17=MEMBER_SPEC.reduce((a,m)=>a+PROBES[m.k].length,0);
'''

NEWGATES = '''/* ── G16 跨通道：本通道的表读法有没有实战侧的反证 ────────────────────────────
 * 本批四员的入口全部来自"静态读 $AE79 双字节表项"（PRG[址] 直读）。此前只有静态自证
 * （表双读数／与采集器 meta 对拍），没有实战反证。实战带 dd2-advtail-live/v1 的每条 hop
 * 有两个**互相独立**的机器侧读数：obs.head＝机器从流首字节读到的那个字节
 * （tools/advtail.js:159 readByte(ha)），obs.disp＝jmpi ($2B) 之后 cpu.pc 的实际落点
 * （tools/advtail.js:175）。派发头 $AE66 的口径＝lda ($29),Y → asl（丢 bit7）→ tay →
 * lda $AE79,Y ⇒ 表下标＝head&$7F。判据＝ENT[head&$7F] === disp，逐跳。
 * ★方向只有 obs.disp 集合 ⊆ 现扫表项值集合；反向本来就不该成立（没跑过的表项＝观测带
 *   覆盖不足）。本带必须有**表外**落点证人，否则这条包含判据是空转。
 * ★判缺席必须显式比下标，不能用 !ENT[k]：k0 的下标是 0（表项 $AE9D＝终止者，本带 644 次），
 *   探索脚本第一版就是这么写的，把那 644 次整批当成"落点越出表外"。*/
const DISP_ABSENT={1:"实战三带里 k1/$AE9E 一次没跑过——按 P5c14 的 $B043 口径只判观测带"+
  "覆盖不足，不判「k1 不执行」；声明用集合恒等，换带后 k1 一旦出现这条会红"};
const XBAD=[]; const XV={dispBad:0,dispBadEx:[]};
let xHop=0,xBit7=0,xWild=0,xNoDisp=0; const byDisp=new Map(); const bandOf={};
{ const atLines=fs.readFileSync(path.join(W,"tapes/dd2_advtail_live_v1.jsonl"),"utf8")
    .trim().split("\\n").map(JSON.parse);
  const atHead=atLines.find((l)=>l.t==="head");
  if(!atHead||atHead.schema!=="dd2-advtail-live/v1")
    throw new Error("跨通道输入不是 dd2-advtail-live/v1："+String(atHead&&atHead.schema));
  if(atHead.romMd5!==ROM_MD5) XBAD.push("实战带 ROM md5 "+atHead.romMd5+" ≠ 本工具 "
    +ROM_MD5+" ⇒ 两个通道读的不是同一张卡，跨通道比较根本不成立");
  const entStr=TBL_ENTRY.map((v)=>hex4(v));
  const dupEnt=entStr.length-new Set(entStr).size;
  if(dupEnt) XBAD.push("表项值有重复 "+dupEnt+" 处 ⇒ 落点反推表下标不唯一，head→disp 判据失去意义");
  for(const h of atLines){ if(h.t!=="hop") continue;
    if(!h.obs||typeof h.obs.disp!=="string"||!Number.isInteger(h.obs.head)){ xNoDisp++; continue; }
    xHop++; const d=h.obs.disp,H=h.obs.head;
    byDisp.set(d,(byDisp.get(d)||0)+1);
    (bandOf[h.tape]=bandOf[h.tape]||{})[d]=(bandOf[h.tape][d]||0)+1;
    if(H&0x80) xBit7++;
    const k=H&0x7f, want=k<TBL_N?entStr[k]:null;
    if(want===null){ xWild++; continue; }
    if(want!==d){ XV.dispBad++;
      if(XV.dispBadEx.length<6) XV.dispBadEx.push(h.tape+" f"+h.frame+" head="+hex(H)
        +" 预测 $"+want+" 实测 $"+d); } }
  if(xNoDisp) XBAD.push("hop 行缺 obs.disp/obs.head "+xNoDisp+" 条");
  const offTbl=[...byDisp.keys()].filter((d)=>entStr.indexOf(d)<0);
  if(offTbl.length) XBAD.push("实战落点越出本工具现扫的 18 项表 "+JSON.stringify(offTbl.slice(0,6))
    +"（head&$7F 越表的野派发 "+xWild+" 次——真出现要另立声明，不许混进这里）");
  const fam=new Set(MEMBER_IDS.map((k)=>entStr[k]));
  const famN=[...byDisp.entries()].filter(([d])=>fam.has(d)).reduce((a,e)=>a+e[1],0);
  if(!(xHop-famN>0)) XBAD.push("本带没有一个表外（别的表项）落点 ⇒ 「disp 集合 ⊆ 表项值集合」是空转");
  for(const m of MEMBER_SPEC) XV["k"+m.k]=byDisp.get(entStr[m.k])||0;
  for(const k of MEMBER_IDS) if(!XV["k"+k]&&!DISP_ABSENT[k])
    XBAD.push("k"+k+" 在本带 0 次却没有缺席声明（换带请把声明补上，别让它静悄悄通过）");
  for(const k of Object.keys(DISP_ABSENT)) if(XV["k"+k])
    XBAD.push("k"+k+" 的缺席声明已过时：本带实测 "+XV["k"+k]+" 次");
  gate("G16-cross-tbl-live",
    XBAD.length===0&&XV.dispBad===0&&xHop>0&&xWild===0,
    "跨通道（只读已入库 tapes/dd2_advtail_live_v1.jsonl，hop "+xHop+" 条，ROM md5 与本机一致 "
    +ROM_MD5+"）：本工具静态读的 $AE79 表（18 项，值唯一）对上实战逐跳的两个独立机器读数"+
    " obs.head（流首字节）与 obs.disp（jmpi 后 cpu.pc）——ENT[head&$7F]===$disp 不符 "+XV.dispBad
    +" 次 "+JSON.stringify(XV.dispBadEx)+"；落点种数 "+byDisp.size+"/18，逐落点 "
    +[...byDisp.entries()].sort((a,b)=>b[1]-a[1]).map(([d,n])=>"$"+d+"(k"+entStr.indexOf(d)+")="+n).join(" ")
    +"；本批四员 "+MEMBER_IDS.map((k)=>"k"+k+"="+XV["k"+k]).join(" ")
    +"（逐带 "+MEMBER_SPEC.map((m)=>"k"+m.k+"{"+Object.keys(bandOf).map((t)=>t.replace("at_","")+":"+(bandOf[t][TBL_ENTRY[m.k]===undefined?"":hex4(TBL_ENTRY[m.k])]||0)).join(" ")+"}").join(" ")+
    "）；表外落点 "+(xHop-famN)+" 次＝集合包含判据的反空转证人；head bit7 置位 "+xBit7
    +" 次（本带 0 证人⇒asl 丢位 7 只能由 P5c14 的网格带负责，本闸门不主张）；越表野派发 "+xWild
    +"；缺席声明 "+JSON.stringify(DISP_ABSENT)+"；违例 "+XBAD.length+" "+JSON.stringify(XBAD));
}
'''

ANCH_START = "/* ── G17 status 位透传："
ANCH_END = "/* ── 闸门 ─"
ANCH_G18 = "/* ── G18 判据可证伪性 ─"

# 第一趟：只验锚点
for a in (ANCH_START, ANCH_END, ANCH_G18):
    assert src.count(a) == 1, ("锚点命中 %d 次（应 1）：%s" % (src.count(a), a))
i, j, g = src.index(ANCH_START), src.index(ANCH_END), src.index(ANCH_G18)
assert i < j < g, "锚点次序不符"
# 第二趟：统一替换
src = src[:i] + NEW17 + src[j:g] + NEWGATES + src[g:]

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
