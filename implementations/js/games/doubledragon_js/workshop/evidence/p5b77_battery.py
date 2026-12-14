#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b77 证人变异电池：往**跨带**干预读数里注入已知缺陷，看 p5b77_witness 的红是否**恰好**落在指定判据上。
用法: python3 evidence/p5b77_battery.py <RUN_DIR> [--probe]   # --probe＝只打印实测归因（want 先跑空期望再回填）
构造纪律（沿用 P5b44/P5b73/P5b75/P5b76）：
  · 每条变异只改一处；每个用例一个独立目录（其余文件全部 symlink，只把被改的那件落成实档）；
    **每轮强制重挂 symlink**（上一轮的改写会落成实档留在用例目录里，复用它＝拿被污染过的输入做变异）。
  · 不改 /tmp/p77 原件；用例目录不删（沙箱禁 rm），跑完打印路径供人复核。
  · want 先用 --probe 取实测红集合再回填，不凭想象写期望；期望为空的用例必须写明为什么是构造性空变异。
本批相对 P5b76 新增的两条牙（对应本批新增/修正的判据）：
  · M20_precond：把 to1 腿 mutlog 的 pre 改成 bit7=1 ⇒ 打 B.precond 的方向条件
    （本件首版正是把这条方向条件抄反才让三条 to0 腿判红；没有这条变异，抄反可能悄悄活下来）。
  · M19_coverage：让某一带缺一条 to1 腿 ⇒ 打 J.batch 的"两方向 × 三带全覆盖"。
    注：J.batch 的**符号模式**部分与 D/E 组天然重叠（D/E 本身按方向断言），
    这里只用 M19 证它有独立的覆盖面之牙；重叠部分不算它的独立证人。
采集器守卫（非法 --mut 规格／选站没到站＝THROW 两条）在 P5b76 已打过，本批工具**一字未改**
（sha 见 evidence/p5b76_checksums.txt），故不重复跑（M23_nomiss 要整跑一条 12000 帧带）。
"""
import json,os,sys,subprocess,collections,importlib.util
RUN=os.path.abspath(sys.argv[1]); PROBE="--probe" in sys.argv
ONLY=None
if "--only" in sys.argv: ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(","))
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
spec=importlib.util.spec_from_file_location("wit77",os.path.join(HERE,"p5b77_witness.py"))
wit=importlib.util.module_from_spec(spec); spec.loader.exec_module(wit)
FILES=[]
for b in (1,2,3):
    FILES+=["b%d_base.jsonl"%b,"b%d_base.json"%b]
    for n in (("V25","U25","N_inert") if b!=2 else ("V18","U18","N_inert")):
        FILES+=["b%d_%s.jsonl"%(b,n),"b%d_%s.json"%(b,n),"b%d_%s.mut.json"%(b,n)]
def jl(d,f): return [json.loads(x) for x in open(os.path.join(d,f),encoding="utf-8")]
def wr(d,f,obj):
    p=os.path.join(d,f)
    if os.path.lexists(p): os.remove(p)
    with open(p,"w",encoding="utf-8") as fh: fh.write("\n".join(json.dumps(o,ensure_ascii=False,sort_keys=True) for o in obj)+"\n")
def wrj(d,f,o):
    p=os.path.join(d,f)
    if os.path.lexists(p): os.remove(p)
    json.dump(o,open(p,"w",encoding="utf-8"),ensure_ascii=False,indent=1)
def touch(d,f,fn):
    A=jl(d,f); hit=0
    for e in A:
        if fn(e): hit+=1; break
    assert hit==1,"选事件条件命中 %d 次（应为 1）"%hit
    wr(d,f,A); return A
def clone(case,drop=None):
    d="/tmp/p77_batt/%s"%case; os.makedirs(d,exist_ok=True)
    for f in FILES:
        t=os.path.join(d,f)
        if os.path.lexists(t): os.remove(t)
        if drop and f in drop: continue          # 故意缺一腿：模拟"这一带没跑这个方向"
        os.symlink(os.path.join(RUN,f),t)
    return d
CASES=[]   # (name, kind, fn, want, note, vac, drop)
def case(name,kind,fn,want,note,vac=False): CASES.append((name,kind,fn,sorted(want),note,vac,None))

def m_addwin(d):     # 把基线那笔窗口塞回 to0 腿（伪造"路由还在"）
    b=[e for e in jl(d,"b1_base.jsonl") if e["t"]=="O" and e["chain"]=="C12" and e["f"]==2272 and e["slot"]==1]
    assert len(b)==1; A=jl(d,"b1_U25.jsonl"); A.append(dict(b[0],s=999991)); wr(d,"b1_U25.jsonl",A)
def m_delwin(d):
    A=[e for e in jl(d,"b1_V25.jsonl") if not (e["t"]=="O" and e["chain"]=="C12" and e["f"]==2270 and e["slot"]==1)]
    assert len(A)==len(jl(d,"b1_V25.jsonl"))-1; wr(d,"b1_V25.jsonl",A)
def m_handler(d):
    def fn(e):
        if e["t"]=="O" and e["chain"]=="C12" and e["f"]==2270 and e["slot"]==1: e["handler"]="bogus_handler_ffff"; return True
    return touch(d,"b1_V25.jsonl",fn)
def m_idx(d):
    def fn(e):
        if e["t"]=="O" and e["chain"]=="C12" and e["f"]==2270 and e["slot"]==1: e["idx"]=24; return True
    return touch(d,"b1_V25.jsonl",fn)
def m_prefix(d):
    def fn(e):
        if e["t"]=="R" and e["f"]==2000: e["raw"]=(e["raw"]+1)&0xff; return True
    return touch(d,"b1_U25.jsonl",fn)
def m_wstat(d):
    j=json.load(open(os.path.join(d,"b1_U25.json"),encoding="utf-8")); j["wstat"]["close12ok"]-=1; wrj(d,"b1_U25.json",j)
def m_meta(d):
    j=json.load(open(os.path.join(d,"b1_V25.json"),encoding="utf-8")); j["meta"]["windows"]["c6"]+=1; wrj(d,"b1_V25.json",j)
def m_clobber(d):
    j=json.load(open(os.path.join(d,"b1_U25.mut.json"),encoding="utf-8")); j["poke"]["restore"]["clobber"]=1; wrj(d,"b1_U25.mut.json",j)
def m_cur(d):
    j=json.load(open(os.path.join(d,"b1_V25.mut.json"),encoding="utf-8"))
    j["poke"]["restore"]["cur"]=(j["poke"]["restore"]["cur"]+1)&0xff; wrj(d,"b1_V25.mut.json",j)
def m_nmi(d):
    j=json.load(open(os.path.join(d,"b1_U25.mut.json"),encoding="utf-8")); j["poke"]["restore"]["intrInside"]=1; wrj(d,"b1_U25.mut.json",j)
def m_norest(d):
    j=json.load(open(os.path.join(d,"b1_U25.mut.json"),encoding="utf-8")); j["poke"].pop("restore"); wrj(d,"b1_U25.mut.json",j)
def m_delinner(d):   # 带 2 to1 腿窗口体里那笔 ang 写（兄弟签名预测的目标）
    A=jl(d,"b2_V18.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="V" and e["site"]=="ph$181bd" and e["f"]==7220]
    assert len(k)==1, "ang 写命中 %d 笔"%len(k)
    wr(d,"b2_V18.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_siteswap(d):
    def fn(e):
        if e["t"]=="V" and e["site"]=="ph$181bd" and e["f"]==7220: e["site"]="ph$181c0"; return True
    return touch(d,"b2_V18.jsonl",fn)
def m_slotk(d):      # 带 2 的次生 K 差异从"纯 θ"变成"换槽"
    A=jl(d,"b2_V18.jsonl")
    # V18 的次生 K 在**干预帧之后第一帧** f7221（θ 64→0，见 witness 的 kt_theta_pairs）
    k=[i for i,e in enumerate(A) if e["t"]=="K" and e["f"]==7221 and e["slot"]==0 and e["ang"]==0]
    assert len(k)>=1, "没找到候选 K"
    e=dict(A[k[0]]); e["slot"]=1; A[k[0]]=e; wr(d,"b2_V18.jsonl",A)
def m_inertbyte(d):  # 带 2 空腿（窗口体本就非空的那一族）里改一笔 ⇒ 空腿不再逐字节相同
    A=jl(d,"b2_N_inert.jsonl")
    k=[i for i,e in enumerate(A) if e["t"]=="V" and e["f"]==7222 and e["fam"]=="ang"]
    assert len(k)>=1, "没找到空腿里的 ang 写"
    e=dict(A[k[0]]); e["post"]=(e["post"]+1)&0xff; A[k[0]]=e; wr(d,"b2_N_inert.jsonl",A)
def m_anchorrow(d):  # 锚点 R 记的不是翻位后的值（口径①被破）
    p=json.load(open(os.path.join(d,"b1_U25.mut.json"),encoding="utf-8"))["poke"]["rEventS"]
    def fn(e):
        if e["t"]=="R" and e["s"]==p: e["raw"]=0x5a; return True
    return touch(d,"b1_U25.jsonl",fn)
def m_precond(d):    # to1 腿的基线读被写成 bit7=1 ⇒ 方向条件必须拦下
    j=json.load(open(os.path.join(d,"b1_V25.mut.json"),encoding="utf-8"))
    j["poke"]["pre"]=j["poke"]["pre"]|0x80; wrj(d,"b1_V25.mut.json",j)
def m_vacuous(d):
    def fn(e):
        if e["t"]=="V" and e["f"]==7222 and e["fam"]=="ang": e["consumed"]="Z"; return True
    return touch(d,"b2_V18.jsonl",fn)
def m_acopy(d):      # 带 3 基线腿被动过 ⇒ 拷贝保真不成立，该带全部读数作废
    def fn(e):
        if e["t"]=="R" and e["f"]==3000: e["raw"]=(e["raw"]+1)&0xff; return True
    return touch(d,"b3_base.jsonl",fn)

def cov(case_name,drop,want,note):     # 只靠 clone(drop=…) 制造缺腿，不改任何文件
    CASES.append((case_name,"plain",lambda d: d,sorted(want),note,False,drop))

case("M01_forge_win","stream",m_addwin,["D.route.1·U25","J.batch"],"把基线那笔 C12 窗口塞回 to0 腿 ⇒ 伪造路由仍在")
case("M02_drop_win","stream",m_delwin,["D.route.1·V25","J.batch"],"删掉 to1 腿新增的窗口 ⇒ 路由没翻转")
case("M03_handler","stream",m_handler,["D.key.1·V25"],"新增窗口指向假 handler ⇒ 键表比对失配")
case("M04_idx7","stream",m_idx,["D.idx.1·V25"],"新增窗口 idx7 与基线低 7 位不符")
case("M05_prefix","stream",m_prefix,["C.prefix.1·U25","G.before.1·U25","J.batch"],"poke 之前的流被改 ⇒ 单变量性根本不该成立")
case("M06_wstat","json",m_wstat,["E.wstat.1·U25"],"分支层计数与路由层不再同向")
case("M07_meta","json",m_meta,["E.meta.1·V25"],"窗口汇总 c6 与干预无关却动了")
case("M08_clobber","mut",m_clobber,["B.clobberflag.1·U25"],"mutlog 自报 clobber 与现场读数不自洽")
case("M08b_cur","mut",m_cur,["B.clobber.1·V25","B.clobberflag.1·V25"],"还原点现值被机器改过＝真 clobber")
case("M09_nmi","mut",m_nmi,["B.nmi.1·U25"],"poke 窗口内进了中断 ⇒ 单变量性存疑")
case("M10_norestore","mut",m_norest,["B.clobber.1·U25","B.clobberflag.1·U25","B.nmi.1·U25","B.restore.1·U25","B.restoreph.1·U25"],"mutlog 没有还原现场")
case("M11_delinner","stream",m_delinner,["F.inner.2·V18"],"带 2 新增窗口体里那笔 ang 写被删（兄弟签名预测落空）")
case("M12_site","stream",m_siteswap,["F.inner.2·V18"],"带 2 新增窗口体写的站点被换（兄弟签名逐字节比对失配）")
case("M13_slot","stream",m_slotk,["G.ktshape.2·V18","G.kttheta.2·V18"],"带 2 次生 K 差异从纯 θ 变成换槽；G 族两条同红＝次生 K 既不再满足纯 θ 差分也不再满足形状对偶")
case("M14_inert","stream",m_inertbyte,["I.inert.2·N_inert","I.inertsha.2·N_inert"],"带 2 写入同值的空腿却出现差异")
case("M15_anchorraw","stream",m_anchorrow,["B.rseq.leg.1·U25"],"锚点 R 记的不是翻位后的值（口径①被破）")
case("M20_precond","mut",m_precond,["B.inertflag.1·V25","B.precond.1·V25","B.rseq.base.1·V25","D.close.1·V25","D.route.1·V25","E.meta.1·V25","E.wstat.1·V25","I.inert.1·V25","I.inertsha.1·V25","J.batch"],"to1 腿的基线读写成 bit7=1 ⇒ 方向条件必须拦（本件首版栽在这条上）。主证人是 B.precond；其余 9 条连带红＝pre 这一个读数同时被 inert 判定／基线 R 交叉核对／路由与计数断言消费，改交叉字段必然多族同红（登记在此，免得将来把连带红误读成判据串味）")
case("M16_vacuous","stream",m_vacuous,[],"只改 consumed＝本证人有意排除的口径。VACUOUS 理由＝consumed 在 DROP 同一性排除表里（观察通道记账，不是机器行为），本证人按口径看不见它 ⇒ 构造性空变异而非漏牙；consumed 的语义另有 P5b47/P5b70 的量具负责",True)
case("M21_acopy","stream",m_acopy,["A.copy.3.b3.jsonl","C.prefix.3·N_inert","C.prefix.3·U25","C.prefix.3·V25","G.before.3·N_inert","G.before.3·U25","G.before.3·V25","I.inert.3·N_inert","I.inertsha.3·N_inert","J.batch"],"带 3 基线腿被动过 ⇒ 拷贝保真失配，该带读数整体作废。主证人是 A.copy.3；其余＝基线腿被改后该带所有以基线为参照的族必然同红（拷贝保真是该带读数的地基）")
cov("M19_coverage",["b3_V25.jsonl","b3_V25.json","b3_V25.mut.json"],["A.leg.3·V25","J.batch"],
    "带 3 缺一条 to1 腿 ⇒ J.batch 的覆盖面必须红（不是只报缺腿）。实测除 J.batch 外还红 A.leg.3·V25（缺腿本身）⇒ 覆盖面之牙与缺腿检测各自独立")


tot=collections.Counter(); rows=[]
for name,kind,fn,want,note,vac,drop in CASES:
    if ONLY and name not in ONLY: continue
    d=clone(name,drop=drop); fn(d)
    fails,_,_=wit.evaluate(d,bands=(1,2,3),W=W)
    got=sorted({x.split("(")[0] for x in fails})
    if vac: status="VACUOUS" if not got else "BAD"
    elif not got and not want: status="BASE"
    elif got==want: status="CAUGHT"
    elif got and not want: status="MISSED"
    else: status="BAD"
    rows.append((name,status,got,note)); tot[status]+=1
    if PROBE: print("%-16s %-8s got=%s" % (name,status,got))
if not PROBE:
    for name,status,got,note in rows:
        if status!="CAUGHT": print("  %-16s %-8s %s"%(name,status,got))
print("TOTAL",dict(tot))
print("电池红在判据集合≠指定集合的条目数=",sum(1 for n,s,g,_ in rows if s in ("MISSED","BAD")))
