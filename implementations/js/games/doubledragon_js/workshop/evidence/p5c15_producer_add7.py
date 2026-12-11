#!/usr/bin/env python3
"""P5c15 生产者新增 7 · G12 D=1 拒判／G13 io 域拆成因／G14 机器侧变址记账／G15 别名

四条闸门各回答一个独立问题，都**不新增领域规则**：

  G12 入口十进制位 D=1 时本通道拒判。这条守卫此前藏在 one() 的第一行＝只有"跑过网格的点"
      才算它被触发过；现在把守卫抽成 assertJudgable()，闸门直接调它（不走 one()，否则
      points/PTS/MCOV 会被污染）。守卫不能是空转：按 op 集合**现扫**出"体内有 adc/sbc"的
      成员，要求这些成员在 D=1 下参照机与受限模型（只会按二进制算）确实分家；反过来没
      adc/sbc 的成员必须**不分家**——这条是静态推断的机器反证检查。
  G13 io 观察点拆两种成因。$0800-$1FFF 在参照机里是 RAM 镜像（memory.js 的读路径与写路径
      都是 mem[addr&0x7ff]，本闸门按源码结构核这句话，不背结论）⇒ 这类点下一批可按 &$7ff
      精确建模消掉；$4000 那类是真寄存器/手柄区，只能留观察。两种成因不许混在一个"12 点"里。
  G14 变址口径的**机器侧**记账。此前 zpwrap/abswide 是 ctx 侧算出来的址；索引寄存器在路径上
      会变，所以那只是"我以为的址"。这里包一层 cpu.ea()：参照机每算一次有效址就记一条，
      逐条比对正解（零页回绕／绝对与间接不回绕）与错解（正好反过来），并按站点要求
      "区分证人"（该站至少有一次两种口径给出不同的 EA）。
  G15 别名。$43,$11 这类数组格的址本身由 $11/$12 决定 ⇒ 它可以正好落在标量格上。
      种植互撞必须真的进网格（否则"这一格的值变了"永远连带别的格，G11 的判据会被污染），
      并且 G9 的按址豁免通道必须有证人（aliasSkip 此前恒 0＝那条豁免从没走过）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))
def apply_edits():
    global src
    for old, new, n in EDITS:
        assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
    for old, new, n in EDITS: src = src.replace(old, new, n)

# ── ① 机器侧变址记账：包一层 cpu.ea()，只加记账，不改执行 ────────────────────
rep("""const MACH=newMachine();""",
"""const MACH=newMachine();
/* ── 机器侧变址记账（G14 的证人来源）───────────────────────────────────────────
 * 为什么不在 ctx 侧算址：索引寄存器在路径上会变（$43,x 读完还有 inx/txa 一类），ctx 侧算
 * 出来的是"我以为的址"。这里参照机每算一次有效址记一条：站点址 pc（ea 被调用时操作码刚吃过
 * ⇒ 操作码在 pc-1）、模式字母、指令自带的基址字节／零页指针、当时的 X/Y、机器返回的 EA。
 * 两套口径逐条比：正解＝零页变址回绕／绝对与间接不回绕；错解＝正好反过来。
 * ★EA_SELFBAD 只证明"记账归属正确"（pc-1 那条指令的操作码在本 SPEC 表里确实是这个模式字母）
 *   ＝对仪器自己的检查，不是对机器的语义主张；两件事在文档里不许混写。*/
const EAW={}; let EA_K=0, EA_PRED_BAD=0, EA_SELFBAD=0, EA_TOT=0, EA_OTHER=0;
{ const cpu=MACH.cpu, origEa=cpu.ea;
  cpu.ea=function(md,w){ const pc=(this.pc-1)&0xffff, xr=this.x, yr=this.y;
    const r=origEa.call(this,md,w);
    const mem=MACH.bus.mem, o1=mem[pc+1], o2=mem[pc+2], opByte=mem[pc];
    if(MD[opByte]!==md) EA_SELFBAD++;
    EA_TOT++;
    let kind="other", base=null, idx=0, pred=r, wrong=null;
    if(md==="z"){ kind="zp"; base=o1; }
    else if(md==="X"||md==="Y"){ kind="zp"; base=o1; idx=(md==="X"?xr:yr);
      pred=(base+idx)&0xff; wrong=(base+idx)&0xffff; }
    else if(md==="a"){ kind="abs"; base=o1|(o2<<8); }
    else if(md==="A"||md==="B"){ kind="abs"; base=o1|(o2<<8); idx=(md==="A"?xr:yr);
      pred=(base+idx)&0xffff; wrong=(base+idx)&0xff; }
    else if(md==="I"||md==="J"){ kind="ind"; const z=o1, ptr=mem[z]|(mem[(z+1)&0xff]<<8);
      base=ptr; idx=(md==="I"?xr:yr); pred=(ptr+idx)&0xffff; wrong=(ptr+idx)&0xff; }
    else EA_OTHER++;
    if(pred!==r) EA_PRED_BAD++;
    const over=(wrong!==null)&&((base&0xff)+idx)>0xff;
    const g=EAW[EA_K+"@"+hex4(pc)]||(EAW[EA_K+"@"+hex4(pc)]={k:EA_K,pc,md,kind,
      mn:MN[opByte],n:0,dist:0,over:0,bmin:0xffff,bmax:0,imax:0});
    g.n++; if(pred===r&&wrong!==null&&wrong!==r) g.dist++; if(over) g.over++;
    if(base!==null){ if(base<g.bmin) g.bmin=base; if(base>g.bmax) g.bmax=base;
      if(idx>g.imax) g.imax=idx; }
    return r; }; }""")

# execMachine 里挂上"这一轮是谁"，记账才归得到成员
rep("""  const pg=ctx.pg||PG0, pgSave=pg.map((x,i)=>MACH.mmc3.prg[i]); setPrg(pg);""",
    """  EA_K=ctx.k;                    /* 变址记账的归属（G14）*/
  const pg=ctx.pg||PG0, pgSave=pg.map((x,i)=>MACH.mmc3.prg[i]); setPrg(pg);""")

# ── ② io 案例登记表 ＋ 别名证人计数器 ────────────────────────────────────────
rep("""  zpwrap:0,abswide:0,alias:{},clob:{}};""",
    """  zpwrap:0,abswide:0,alias:{},clob:{},v6distinct:0,v6same:0};
const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */""")
rep("""    if(lawIo||modelIo){ why="io"; OBS_WHY.io=(OBS_WHY.io||0)+1; law=null; md=null; } }""",
    """    if(lawIo||modelIo){ why="io"; OBS_WHY.io=(OBS_WHY.io||0)+1; law=null; md=null;
      IO_CASES.push({k:m.k,P:ram[0x29]|(ram[0x2a]<<8),cls:mm.cls}); } }""")
rep("""    if(m.k===4&&X11===X12) WIT.alias["v6a==v6b"]=(WIT.alias["v6a==v6b"]||0)+1; }""",
    """    if(m.k===4&&X11===X12) WIT.alias["v6a==v6b"]=(WIT.alias["v6a==v6b"]||0)+1;
    /* 反例方向：$0063,$11 与 $0063,$12 不是天生同一格——X11≠X12 时它们是两格。
     * 没有这一条，"别名能把两个操作数撞成同一格"就分不清是机器行为还是我种出来的。*/
    if(m.k===4){ if(mm.cells.v6a!==mm.cells.v6b) WIT.v6distinct++; else WIT.v6same++; } }""")

# ── ③ G12 守卫抽取 ────────────────────────────────────────────────────────────
rep("""function one(ctx){ if(ctx.st&0x08) throw new Error("入口 D=1 不判定（十进制模式未定义）");""",
    """/* 入口带十进制位＝本通道**拒判**：参照机在 D=1 下走十进制腿，受限模型只会按二进制算，
 * 两者本来就不是同一个函数，硬对拍只会对出假差异。守卫单独成函数，G12 才能直接量它
 * （走 one() 会把拒判点混进 points/PTS/MCOV，那等于用污染换一条通过）。*/
function assertJudgable(ctx){ if(ctx.st&0x08)
  throw new Error("入口 D=1 不判定（十进制模式未定义：参照机走十进制腿，模型只会按二进制算）"); }
function one(ctx){ assertJudgable(ctx);""")

# ── ④ G15 的四根别名探针（每员一根，撞的都是标量格 $11）────────────────────────
rep("""     {tag:"wrap12",x12:0x50}],""",
    """     {tag:"wrap12",x12:0x50},{tag:"alias11",x12:0x52}],   /* $bf,$12=$bf+$52→$11 */""")
rep("""  2:[{tag:"noclamp",m41:0x30},{tag:"clamp",m41:0x01}],""",
    """  2:[{tag:"noclamp",m41:0x30},{tag:"clamp",m41:0x01},
     {tag:"alias11",x11:0xce}],                             /* $43,$11=$43+$ce→$11 */""")
rep("""     {tag:"wrap11",x11:0xc9}],""",
    """     {tag:"wrap11",x11:0xc9},{tag:"alias11",x11:0xce}],   /* 同上：零页变址回绕进 $11 */""")
rep("""     {tag:"wrap11",x11:0xc9}]};""",
    """     {tag:"wrap11",x11:0xc9},{tag:"alias11",x11:0xce}]};""")
# 豁免计数按成员登记（G15 要的是"每个成员都真的走过豁免"，不是一个总数）
rep("""      if((byAddr.get(a)||[]).length>1){ PERTSTAT.aliasSkip++; continue; }""",
    """      if((byAddr.get(a)||[]).length>1){ PERTSTAT.aliasSkip++;
        PERTSTAT.aliasSkipPer[m.k]=(PERTSTAT.aliasSkipPer[m.k]||0)+1; continue; }""")
rep("""const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,shadowBaseBad:0,
  deadBadList:[],inertList:[],perProbe:[]};""",
    """const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,shadowBaseBad:0,
  aliasSkipPer:{},deadBadList:[],inertList:[],perProbe:[]};""")

# ── ⑤ 四条闸门（插在 G18 之前）───────────────────────────────────────────────
rep("""/* ── G18 判据可证伪性 ─""",
"""/* ── G12 入口 D=1 拒判 ───────────────────────────────────────────────────────
 * 三段判据：守卫必须真的抛／网格的入口域里根本没有 D=1／守卫不是空转。
 * 第三段用**现扫**的 op 集合而不是手抄名单：D 只在 adc/sbc 上有效，所以
 * "体内没有 adc/sbc 的成员"在 D=1 下必须与二进制模型给同一个结果——给了不同结果就说明
 * 我对 D 的理解或对 op 的扫描有一处是假的。反向也要判：现扫说有 adc/sbc 的成员如果
 * 全员都不分家，那条守卫就成了无证据的空转，同样红。*/
const D_SENSITIVE={};
for(const m of MEMBER_SPEC) D_SENSITIVE[m.k]=(m.ops.includes("adc")||m.ops.includes("sbc"));
const dCode=(o)=>[o.cls,o.steps,hex(o.status),hex(o.sp),hex(o.adv&0xff),hex(o.aOut),
  hex(o.xOut),hex(o.yOut),o.merged.map((x)=>hex4(x.ea)+hex(x.dv)).join(" ")].join("|");
const DROWS=[]; const DBAD=[]; { let thrown=0, probes=0;
  for(const m of MEMBER_SPEC){ let split=0; const ex=[];
    for(const pr of PROBES[m.k]){ const base=probeCtx(m.k,pr); probes++;
      let rej=false;
      try{ assertJudgable(Object.assign({},base,{st:base.st|0x08})); }catch(e){ rej=true; }
      if(rej) thrown++; else DBAD.push("k"+m.k+"/"+pr.tag+" 入口 D=1 没被拒判");
      const c2=Object.assign({},base,{st:base.st|0x08});
      const ram=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram,c2);
      const mmr=execMachine(c2); let mdr=null;
      try{ mdr=execModel(c2,ram); }catch(e){ if(!/^IOFENCE/.test(e.message)) throw e; }
      if(mdr&&dCode(mmr)!==dCode(mdr)){ split++;
        if(ex.length<3) ex.push(pr.tag+"{机 a="+hex(mmr.aOut)+" st="+hex(mmr.status)
          +" 模 a="+hex(mdr.aOut)+" st="+hex(mdr.status)+"}"); } }
    DROWS.push({k:m.k,probes:PROBES[m.k].length,split,sensitive:D_SENSITIVE[m.k],ex:ex});
    if(D_SENSITIVE[m.k]&&split===0) DBAD.push("k"+m.k+" 现扫有 adc/sbc 但 D=1 下机器与模型"
      +"一处都不分家（守卫＝空转，或 op 扫描是假的）");
    if(!D_SENSITIVE[m.k]&&split>0) DBAD.push("k"+m.k+" 体内没有 adc/sbc 却在 D=1 下分家 "
      +split+" 处（D 不该影响它——要么静态扫描漏了写 D 的路径，要么分家另有来源）"); }
  if(thrown!==probes) DBAD.push("D=1 拒判 "+thrown+"/"+probes+"（守卫必须逐探针都抛）");
  if(STATUS0&0x08) DBAD.push("STATUS0 自带 D 位＝全网格都在拒判域里");
  const statD=STAT64.filter((s)=>s&0x08).length;
  if(statD) DBAD.push("STAT64 扫到 D 位 "+statD+" 个＝主网格自己造了拒判点");
  gate("G12-decimal-reject",DBAD.length===0,
    "入口 D=1 拒判：守卫 "+thrown+"/"+probes+" 根探针全部直接抛（走 assertJudgable，不走 one()"+
    "，拒判点不进 points/PTS/MCOV）；STATUS0="+hex(STATUS0)+" 不含 D、STAT64 六十四点里含 D "
    +statD+" 个（主网格的入口域根本没造 D=1 点）；空转检查＝按 op 现扫的十进制敏感成员 "
    +Object.entries(D_SENSITIVE).filter(([,v])=>v).map(([k])=>"k"+k).join(",")
    +"，这些成员在 D=1 下参照机（十进制腿）⟺受限模型（只会二进制）必须分家，没 adc/sbc 的"+
    "成员必须不分家："
    +DROWS.map((r)=>"k"+r.k+(r.sensitive?"*":"")+" "+r.split+"/"+r.probes
      +(r.ex.length?"["+r.ex.join(" ")+"]":"")).join(" ")
    +"（*=现扫含 adc/sbc；不带星的是守卫在本带上的空转档，仍须保留：一旦别的腿引入 adc/sbc，"+
    "上面的反向判据会红）；违例 "+DBAD.length+" "+JSON.stringify(DBAD)); }
/* ── G13 io 观察点：拆两种成因 ────────────────────────────────────────────────
 * "12 个观察点全归 io"这句话太粗。$0800-$1FFF 在参照机里是 **RAM 镜像**
 * （boards/dd2/memory.js 的总线读路径与写路径都是 mem[addr&0x7ff]，本闸门按源码结构核这句
 * 话而不是背结论），这类点下一批可按 &$7ff 精确建模消掉；$4000 那类是真寄存器/手柄区，
 * 只能留观察。两种成因的处置不同，所以不许继续挤在一个数字里。*/
const IOROWS=[]; const IBAD=[];
{ const memLines=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
  const seg=(a,b)=>{ const i=memLines.indexOf(a), j=memLines.indexOf(b);
    return (i>=0&&j>i)?memLines.slice(i,j):null; };
  const rd=seg("read(addr,constVal){","write(addr,value){");
  const wr=seg("write(addr,value){","_syncPpu(addr){");
  if(!rd||!wr) IBAD.push("memory.js 的总线读/写函数体定位失败＝镜像说法没有来源");
  else { if(rd.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线读路径没有 mem[addr&0x7ff]");
    if(wr.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线写路径没有 mem[addr&0x7ff]"); } }
{ const cause=(P)=>P>=0x4000?"io-reg":(P<0x1000?"io-mirror":"io-other");
  const perK={}; const byCause={};
  for(const c of IO_CASES){ const cz=cause(c.P); byCause[cz]=(byCause[cz]||0)+1;
    const t=(perK[c.k]=perK[c.k]||{}); t[cz]=(t[cz]||0)+1;
    IOROWS.push({k:c.k,P:hex4(c.P),cls:c.cls,cause:cz});
    if(cz==="io-other") IBAD.push("第三种 io 成因未声明 k"+c.k+" P=$"+hex4(c.P));
    /* 镜像档必须**真的能精确建模**：镜像目标 &0x7ff 要落在本通道的 RAM 窗口内 */
    if(cz==="io-mirror"&&((c.P&0x7ff)+STREAM_N)>=RAM_N)
      IBAD.push("io-mirror 的镜像目标越出 RAM 窗口 k"+c.k+" P=$"+hex4(c.P));
    if(cz==="io-reg"&&c.P<0x4000) IBAD.push("io-reg 却不在寄存器区 P=$"+hex4(c.P)); }
  for(const m of MEMBER_SPEC){ const t=perK[m.k]||{};
    if((t["io-mirror"]||0)!==2||(t["io-reg"]||0)!==1)
      IBAD.push("k"+m.k+" io 成因分布 "+JSON.stringify(t)+"（应 io-mirror 2／io-reg 1）"); }
  if(IO_CASES.length!==12) IBAD.push("io 点数 "+IO_CASES.length+"（应 12）");
  if(whyBad) IBAD.push("无归属观察 "+whyBad+" 个");
  for(const l of LAYERS) if(l.why.io&&/^P2A@/.test(l.id)===false)
    IBAD.push("层 "+l.id+" 冒出 io 观察 "+l.why.io+"（io 只该来自指针高位那一层）");
  for(const key of Object.keys(OBS_WHY))
    if(key!=="io") IBAD.push("观察原因 "+key+"="+OBS_WHY[key]+" 未经本闸门归类"); }
gate("G13-io-domain",IBAD.length===0,
  "io 域拆成因：观察点 "+IO_CASES.length+" 个，成因分布 "+JSON.stringify(
    IOROWS.reduce((a,r)=>{ a[r.cause]=(a[r.cause]||0)+1; return a; },{}))
  +"；io-mirror＝$0800/$0a00（参照机 mem[addr&0x7ff] 的 RAM 镜像，下一批可按 &$7ff 精确建模"+
  "消掉）；io-reg＝$4000（真寄存器/手柄区，只能留观察）；镜像说法的源码核＝memory.js 总线读"+
  "路径与写路径各有 mem[addr&0x7ff]；逐点 "+IOROWS.map((r)=>"k"+r.k+":$"+r.P).join(" ")
  +"；层归属＝全部落在 P2A 层；违例 "+IBAD.length+" "+JSON.stringify(IBAD));
/* ── G14 两套变址口径的机器侧证人 ─────────────────────────────────────────────
 * 与 G18 的分工：G18 量的是"律写错会不会被抓"（律侧可证伪）；G14 量的是"机器本身按哪套
 * 口径走"（机器侧口径）。两者互相引用但不互为证据。
 * 站点级判据用**区分证人**：该站至少要有一次两种口径给出不同 EA，否则这个站从没否定过任何
 * 一套口径——n 再大也只是重复。没有证人的站点必须显式登记，且登记用集合恒等：将来观测带
 * 里出现了证人，这条会红，逼下一批改声明，不许写成永久豁免。*/
const EA_STATIC={};
for(const m of MEMBER_SPEC){ const t={};
  for(const pc of m.pcs){ const o=decode(pc);
    if(["X","Y","A","B","I","J"].includes(o.md)) t[hex4(pc)]={md:o.md,mn:o.mn}; }
  EA_STATIC[m.k]=t; }
/* 无证人登记：这两站是**成员腿上的 sta $43,x**——本带这条腿的 X 最大 $81，base $43 加上
 * 之后仍不越页 ⇒ 回绕与不回绕给同一个 EA。同一站点在另一条腿上有证人（over=1），所以这
 * **不是几何不可能**，而是本观测带没覆盖 ⇒ 换观测带候选（见证据文档 §10）。*/
const EA_NOWIT={"3@0xaf0b":"成员腿 sta $43,x：本带该腿 X≤$81，未越页（另一腿 over=1）",
                "4@0xaf5c":"成员腿 sta $43,x：同上"};
const EAROWS=[]; const EABAD=[];
{ const rec={};
  for(const key of Object.keys(EAW)){ const g=EAW[key];
    if(!["X","Y","A","B","I","J"].includes(g.md)) continue;
    rec[g.k+"@"+hex4(g.pc)]=g; }
  const keys=new Set([...Object.keys(rec)]);
  for(const m of MEMBER_SPEC) for(const pcs of Object.keys(EA_STATIC[m.k])){
    const key=m.k+"@"+pcs;
    if(!keys.has(key)){ EABAD.push("静态变址站 "+key+" "+EA_STATIC[m.k][pcs].mn
      +" 机器侧没记账（记账漏站，或 G1 的节点覆盖另有出入）"); continue; }
    const g=rec[key];
    if(g.md!==EA_STATIC[m.k][pcs].md) EABAD.push(key+" 模式字母不符：机器 "+g.md
      +" 静态 "+EA_STATIC[m.k][pcs].md);
    keys.delete(key); }
  for(const key of keys) EABAD.push("机器侧记账到未登记的变址站 "+key);
  for(const key of Object.keys(rec).sort()){ const g=rec[key];
    const decl=EA_NOWIT[key]||null;
    if(!decl&&g.dist===0) EABAD.push(key+" "+g.mn+" 没有区分证人（n="+g.n
      +" 次执行里两套口径从未给出不同 EA）");
    if(decl&&g.dist>0) EABAD.push(key+" 无证人声明已过时：现在区分证人 "+g.dist+" 条");
    EAROWS.push({key,md:g.md,kind:g.kind,mn:g.mn,n:g.n,dist:g.dist,over:g.over,
      bmin:g.bmin,bmax:g.bmax,imax:g.imax,decl:decl}); } }
gate("G14-indexing-convention",
  EA_PRED_BAD===0&&EA_SELFBAD===0&&EABAD.length===0&&EAROWS.length>0,
  "变址口径的机器侧记账：cpu.ea() 被调 "+EA_TOT+" 次全部记账（越出四类形状 "+EA_OTHER
  +" 次，应 0）；正解逐条失配 "+EA_PRED_BAD+"（零页回绕／绝对与间接不回绕）；记账归属自证"+
  "（pc-1 那条指令的操作码在本 SPEC 表里的模式字母＝ea() 收到的字母）失配 "+EA_SELFBAD
  +"——这一条只证明仪器记账归对了站，不是对机器的语义主张；站点集合恒等：静态解码的变址站"+
  " ⟺ 机器侧记账站，双向差额见违例；站点级判据＝区分证人>0（该站至少一次两套口径给出不同"+
  " EA），无证人必须显式登记 "+JSON.stringify(EA_NOWIT)+"；读数 "
  +EAROWS.map((r)=>r.key+"."+r.md+"/"+r.kind+" n="+r.n+" dist="+r.dist+" over="+r.over
    +" base="+hex4(r.bmin)+".."+hex4(r.bmax)+" imax="+hex(r.imax)).join(" ")
  +"；与 G18 的分工＝G18 是律侧（absWrap/zpWide 两种错法必须被抓住），本闸门是机器侧"+
  "（机器本身按声明的口径走）；另 ctx 侧址统计 WIT.zpwrap="+WIT.zpwrap+" WIT.abswide="
  +WIT.abswide+"（单位是**点**）与本闸门的 over（单位是**执行次数**）不是同一个量，不许混用"+
  "；违例 "+EABAD.length+" "+JSON.stringify(EABAD));
/* ── G15 别名：数组格的址本身由数据决定 ──────────────────────────────────────
 * $43,$11／$bf,$12 这类格的址由 $11/$12 的内容算出来 ⇒ 它能正好落在标量格 $11/$29/$2B 上，
 * 也能让 $0063,$11 与 $0063,$12 撞成同一格。这件事必须**真的发生在网格里**：
 *   (a) 每员都要有种植互撞点（fix29 之后 clob 才真是互撞，此前那个字段报的是程序写面）；
 *   (b) 别名要同时有正例（撞成同一格）和反例（X11≠X12 时确实是两格），否则"撞格"分不清
 *       是机器行为还是我种出来的；
 *   (c) G9 的按址豁免通道必须有证人且逐成员都有——aliasSkip 此前恒 0，那条豁免从没走过，
 *       等于"同址类别不参与扰动判据"这句话没有证人。加了别名探针还要复验 G9 的三方对表
 *       仍然零差额（豁免不许变成漏读或虚胖的藏身处）。*/
const ALROWS=[]; const ALBAD=[];
{ const byK={};
  for(const l of LAYERS){ const at=l.id.lastIndexOf("@"); const k=+l.id.slice(at+1);
    const t=(byK[k]=byK[k]||{clob:0,pts:0,layers:[]});
    t.clob+=l.clobPts; t.pts+=l.pts; if(l.clobPts) t.layers.push(l.id+"="+l.clobPts); }
  for(const m of MEMBER_SPEC){ const t=byK[m.k]||{clob:0,pts:0,layers:[]};
    if(!(t.clob>0)) ALBAD.push("k"+m.k+" 没有一个种植互撞点（别名根本没进网格）");
    const skip=PERTSTAT.aliasSkipPer[m.k]||0;
    if(!(skip>0)) ALBAD.push("k"+m.k+" 没走过 G9 的按址豁免（同址不参与扰动判据这句话无证人）");
    ALROWS.push({k:m.k,clob:t.clob,pts:t.pts,layers:t.layers.slice(0,6),skip}); }
  if(!PERTSTAT.aliasSkip) ALBAD.push("aliasSkip 总数 0");
  if(READ_CONTRACT_BAD.length) ALBAD.push("加了别名探针后三方对表出现差额 "
    +JSON.stringify(READ_CONTRACT_BAD));
  if(PERTSTAT.deadBad) ALBAD.push("加了别名探针后漏读违例 "+PERTSTAT.deadBad);
  if(!Object.keys(WIT.alias).length) ALBAD.push("WIT.alias 空＝没有撞格证人");
  if(!(WIT.alias["v6a==v6b"]>0)) ALBAD.push("k4 没有 X11==X12 使 $0063,$11==$0063,$12 的证人");
  if(!(WIT.v6distinct>0)) ALBAD.push("没有 X11≠X12 的反例（撞格可能是种植造出来的）"); }
gate("G15-alias-collision",ALBAD.length===0,
  "别名：种植互撞点（fix29 后才算得对）"+ALROWS.map((r)=>"k"+r.k+" "+r.clob+"/"+r.pts
    +"点 豁免"+r.skip+" 主要层["+r.layers.join(",")+"]").join("；")
  +"；被盖类分布 "+JSON.stringify(WIT.clob)+"；撞格证人 WIT.alias="
  +JSON.stringify(WIT.alias)+"；反例＝X11≠X12 时 $0063 两格分开 "+WIT.v6distinct
  +" 点（同一格 "+WIT.v6same+" 点）；G9 的按址豁免总数 "+PERTSTAT.aliasSkip
  +"（此前恒 0＝那条豁免没证人）；加探针后三方对表差额 "+READ_CONTRACT_BAD.length
  +"、漏读违例 "+PERTSTAT.deadBad+"；违例 "+ALBAD.length+" "+JSON.stringify(ALBAD));
/* ── G18 判据可证伪性 ─""")
apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
