#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b96 派发决策通道件判据（独立于采集器与裁剪器：只读通道件＋本文件自带常量）

口径来源（全部是已发表件，本批不新增规则）：
  · 扫描门三段  ⇒ 门通 = bit7 置位且 bit5 清零（P5b10／P5b94）
  ·  静态 caller 唯一 ph$08065 ⇒ 门通笔数必须逐拍逐槽等于派发笔数（P5b9／P5b95）
  · 路由索引 = raw & $7F、落点 = 表[$80CA + 2×索引]（P5b9 勘正：单条 ASL ⇒ ×2）
  · 内核 $9E38 内部 d==0 早退；d>0 走四臂之一并各写两笔坐标（P5b6／P5b95）
  · 已发表计数：P5b9（play1 窗 f>=3227 路由 1620／M 外 741／七站逐项）、
    P5b12（execK=1623、T=1822）、P5b95（fuzz_long K=715 T=972；advL4 K=1461 T=2620）

★帧口径（本批判据的第一条前置）：通道件一行的 `f`＝该拍该槽**扫描门读**所在视频帧（决策帧），
  一行有**五个**帧号：`f` 门读（决策帧）／`df` 派发站／`rf` 路由标签读／`jf` 间接跳／`kf` 运动内核。
  机器是协作式的：`frame()` 跑到 VBlank 即返回，剩下的指令在下一次调用里续跑⇒同一条派发链可以在任意
  两个挂点之间被帧边界切开。四段差值直方图钉在每带常量 `dfs/rfs/jfs/kfs`，跨帧决策行数钉成 `str`，
  形状（不减＋每段 ≤1）由 L6.frameOrder／L6.frameRange 钉。与 P5b95 现产流对拍内核事件必须用 `kf`
  （X95）：拿 `f` 比会整批偏 1 帧——这是本批第一版判据红 4 条的根因，不是采集钩扰动了帧边界。
本判据不证明：门通与路由之间的因果（那是 P5b10 的 L3 干预射程）、参数生命周期（R-MOVE-2）、
状态转换（R-MOVE-3）、以及任何玩法结论。
"""
import argparse,json,os,re,sys,collections

VEC = "$81ca,$81f2,$825c,$8287,$82db,$82f3,$8343,$8370,$83ad,$83eb,$8418,$8445,$848d,$8542,$85a0,$85c2,$85f9,$861f,$866b,$8693,$86b2,$86d7,$86fa,$871d,$8740,$876b,$87bf,$8803,$8838,$886d,$889d,$88ff,$8932,$896c,$89a6,$89e0,$8a06,$8a51,$8a5d,$8b31,$8b89,$8bdf,$8bfe,$8c49,$8c63,$8c86,$8cfa,$8d0e,$8d24,$8d49,$8d80,$8d91,$8dc2,$8dee,$8e14,$8e32,$8e4c,$8e6d,$8e90,$8ed5,$8ed8,$8f05,$8f51,$8f72,$8fd6,$8feb,$9004,$90aa,$90c1,$9129,$9170,$9182,$91c4,$91fa,$921f,$9247,$925b,$92c4,$9321,$9385,$9423,$94a7,$9518,$95a1,$9617,$9659,$96df,$978a,$97cb,$97fb,$9823,$985d,$9878,$9896,$98c0,$98f3,$9933,$9933,$9933,$9933,$9933,$9933,$9970,$99c3,$99eb,$9a02,$9a31,$9a7d,$9a9e,$9aed,$9b12,$9b2f,$9b6b,$9b9b,$9bf2,$9c20,$9c7f,$9cec,$9d0d,$9d2b,$9d46,$9d9b,$9d9b,$9d9b,$9d9b,$9d9c,$9db5,$9dbb".split(",")
ARMPAT = {"arm0":"x+,y+","arm1":"x+,y-","arm2":"x-,y-","arm3":"x-,y+"}
# 每带常量：M 集／门字节取值／内核读到的 d 直方／臂直方／总计数／帧口径直方（全是这条带上钉住的读数）
BAND = {
 "tape_fuzz_long": dict(budget=2600, ticks=655, rows=4585, kernels=715, T=972,
   m=[0,1,2,8,19,27,34,53], gate={0:3006,1:8,128:655,129:828,160:88},
   kd={0:229,1:11,2:148,3:16,4:97,5:214},
   arms={"arm0":18,"arm1":142,"arm2":92,"arm3":234},
   rbk={"10":717,"11":620,"00":51,"01":95},
   dfs={0:1479,1:4}, rfs={0:1475,1:8}, jfs={0:1465,1:18}, kfs={0:692,1:23}, str=28),
 "tape_advL4": dict(budget=4200, ticks=950, rows=6650, kernels=1461, T=2620,
   m=[0,1,2,26,27,30,31,56], gate={0:4384,1:9,128:950,129:1247,160:60},
   kd={0:151,1:10,2:442,3:42,4:466,5:332,7:18},
   arms={"arm0":235,"arm1":467,"arm2":154,"arm3":454},
   rbk={"10":651,"11":1317,"00":85,"01":144},
   dfs={0:2192,1:5}, rfs={0:2189,1:8}, jfs={0:2181,1:16}, kfs={0:1434,1:27}, str=31),
 "tape_play1": dict(budget=6000, ticks=903, rows=6321, kernels=1623, T=1822,
   m=[0,1,2,8,26,27,56], gate={0:3842,128:903,129:1576},
   kd={0:712,1:32,2:532,3:112,4:122,5:113},
   arms={"arm0":34,"arm1":426,"arm2":67,"arm3":384},
   rbk={"10":788,"11":1454,"00":68,"01":169},
   dfs={0:2472,1:7}, rfs={0:2467,1:12}, jfs={0:2458,1:21}, kfs={0:1588,1:35}, str=43),
}
# 已发表窗（P5b9/P5b11/P5b12 用的是 f>=3227 这一窗）
WIN = dict(tape="tape_play1", f0=3227, ticks=787, rows=5509, routes=2361, inm=1620,
           nonm=741, kernels=1620, T=1822, pre_kernels=3,
           per_idx={0:721,1:612,2:113,8:20,26:42,27:48,56:64})
NAME_RE = re.compile(r"^[a-z][a-z0-9_]*$")

def r_ok(r):
    return isinstance(r.get("kf"),int)

def frames(r):
    """一行上实际存在的帧号，按控制流顺序：门读→派发→路由读→间接跳→内核。"""
    out=[r["f"]]
    if r["h"] is not None:
        for k2 in ("df","rf","jf"):
            if isinstance(r.get(k2),int): out.append(r[k2])
    if r["k"] is not None and isinstance(r.get("kf"),int): out.append(r["kf"])
    return out

def same_frame(r):
    """这一行的链没有被帧边界切开过（所有实际存在的帧号都等于门读帧）。"""
    return all(v==r["f"] for v in frames(r))

def mono(r):
    fs=frames(r)
    return all(b>=a for a,b in zip(fs,fs[1:]))

def span1(r):
    fs=frames(r)
    return all(b-a<=1 for a,b in zip(fs,fs[1:]))

FAILS=[]
def ok(tag,msg): print("  [OK]   %s %s" % (tag,msg))
def bad(tag,msg): FAILS.append(tag+" "+msg); print("  [FAIL] %s %s" % (tag,msg))
def eq(tag,got,exp,extra=""):
    if got==exp: ok(tag,"=%s %s"%(got,extra))
    else: bad(tag,"期望 %s 实为 %s %s"%(exp,got,extra))

def load(p):
    L=[json.loads(x) for x in open(p,encoding="utf-8") if x.strip()]
    if not L or L[0].get("t")!="meta": raise SystemExit("通道件缺 meta："+p)
    if L[0].get("schema")!="dd2-dispatch-decision/v1": raise SystemExit("schema 不对："+p)
    return L[0],[r for r in L[1:] if r.get("t")=="s"]

def check_band(band,meta,rows):
    C=BAND[band]
    print("== 带 %s（预算 %d）=="%(band,C["budget"]))
    # L0 结构：一拍七行、槽序 0..6、tk 非降
    eq("L0.rows",len(rows),C["rows"],"行数")
    eq("L0.metaRows",meta["counts"]["rows"],len(rows),"meta 与行数")
    eq("L0.ticks",len(set(r["tk"] for r in rows)),C["ticks"],"拍数")
    cyc=0; prev=None; prevtk=-1
    for r in rows:
        if r["tk"]<prevtk: cyc+=1; break
        prevtk=r["tk"]
    eq("L0.tkMonotone",cyc,0,"tk 倒退次数")
    byt=collections.OrderedDict()
    for r in rows: byt.setdefault(r["tk"],[]).append(r)
    bad7=[t for t,v in byt.items() if len(v)!=7 or [x["sl"] for x in v]!=[0,1,2,3,4,5,6]]
    eq("L0.slotCycle",len(bad7),0,"槽序不是 0..6 或不是七行的拍数")
    # L1 门解码
    m1=[r for r in rows if r["b7"]!=((r["g"]>>7)&1) or r["b5"]!=((r["g"]>>5)&1)
                    or r["p"]!=(1 if (r["b7"] and not r["b5"]) else 0)]
    eq("L1.gateDecode",len(m1),0,"门字节与 b7/b5/pass 不等的行数")
    # L2 门通⇄路由
    m2=[r for r in rows if (r["p"]==1)!=(r["h"] is not None)]
    eq("L2.passRoute",len(m2),0,"门通与有没有路由不等价的行数")
    m2b=[r for r in rows if r["p"]==0 and any(r[k] is not None for k in ("raw","ix","rb7","hn","k","kd","ka","kn","ts"))]
    eq("L2.blockedNull",len(m2b),0,"被挡行上还挂着下游字段（说明联结串了行）")
    eq("L2.sum",sum(r["p"] for r in rows),meta["counts"]["gatePass"],"Σpass 与 meta 门通")
    # L3 路由解码
    m3=[r for r in rows if r["h"] is not None and (r["ix"]!=(r["raw"]&0x7f) or r["rb7"]!=((r["raw"]>>7)&1))]
    eq("L3.idxDecode",len(m3),0,"索引/bit7 与 raw 不等的行数")
    m3b=[r for r in rows if r["h"] is not None and VEC[r["ix"]]!=r["h"]]
    eq("L3.romVector",len(m3b),0,"落点不等于 ROM 表项的行数")
    m3c=[r for r in rows if r["h"] is not None and
         (not isinstance(r["hn"],str) or r["hn"]=="(未证)" or not NAME_RE.match(r["hn"]))]
    eq("L3.routineName",len(m3c),0,"handler 没有例程名／名字是未证占位／形状不合法")
    # L4 内核
    m4=[r for r in rows if (r["ix"] in C["m"])!=(r["k"] is not None)]
    eq("L4.Mkernel",len(m4),0,"M 集与有没有内核不等价的行数")
    m4b=[r for r in rows if r["k"] is not None and r["kd"]==0 and (r["ka"] is not None or r["kn"]!=0)]
    eq("L4.dZero",len(m4b),0,"d==0 的内核出现了臂或坐标写回")
    m4c=[r for r in rows if r["k"] is not None and r["kd"] and
         (r["ka"] not in ARMPAT or r["kn"]!=2 or r["ts"]!=ARMPAT[r["ka"]])]
    eq("L4.dLive",len(m4c),0,"d>0 的内核臂/写回数/符号对不齐")
    seq=[r["k"] for r in rows if r["k"] is not None]
    eq("L4.kOrdinal",len([1 for a,b in zip(seq,seq[1:]) if b<=a]),0,"内核序号不是严格递增")
    eq("L4.kernels",len(seq),C["kernels"],"内核行数")
    # L5 取值域常量
    eq("L5.gateDomain",dict(collections.Counter(r["g"] for r in rows)),C["gate"],"门字节取值直方")
    eq("L5.kdHist",dict(collections.Counter(r["kd"] for r in rows if r["kd"] is not None)),
       C["kd"],"内核读到的 d 直方")
    eq("L5.armHist",dict(collections.Counter(r["ka"] for r in rows if r["ka"])),
       C["arms"],"四臂直方")
    eq("L5.mSet",sorted(set(r["ix"] for r in rows if r["k"] is not None)),C["m"],"M 集（由内核归属反查）")
    eq("L5.T",sum(r["kn"] for r in rows if r["kn"] is not None),C["T"],"坐标写回件次数")
    eq("L5.rb7xKernel",{("%d%d"%k):v for k,v in collections.Counter(
         ((r["rb7"] or 0) if r["rb7"] is not None else -1, r["k"] is not None)
         for r in rows if r["h"] is not None).items()},C["rbk"],
       "路由标签 bit7 × 有没有内核 的列联表（bit7 不决定内核＝登记读数）")
    # L6 帧格：一次决策里五个帧号（门读 f／派发 df／路由读 rf／间接跳 jf／内核 kf）的差值直方与形状
    # 机理＝协作式机器：frame() 跑到 VBlank 即返回，剩下的指令在下一次调用里续跑⇒链可在挂点间被切开
    rt=[r for r in rows if r["h"] is not None]
    eq("L6.dfs",dict(collections.Counter(r["df"]-r["f"] for r in rt)),C["dfs"],"派发站帧减门读帧的直方")
    eq("L6.rfs",dict(collections.Counter(r["rf"]-r["f"] for r in rt)),C["rfs"],"路由标签读帧减门读帧的直方")
    eq("L6.jfs",dict(collections.Counter(r["jf"]-r["f"] for r in rt)),C["jfs"],"间接跳帧减门读帧的直方")
    eq("L6.kfs",dict(collections.Counter(r["kf"]-r["f"] for r in rows if r["k"] is not None)),
       C["kfs"],"内核帧减门读帧的直方（跨工具对拍按这个口径）")
    nstr=len([r for r in rt if not same_frame(r)])
    eq("L6.straddle",nstr,C["str"],"跨帧决策行数（该链至少被帧边界切开过一次）")
    eq("L6.metaStraddle",meta["counts"].get("frameStraddle"),nstr,
       "meta 的跨帧决策数与件内现算是否同数")
    eq("L6.frameOrder",len([r for r in rt if not mono(r)]),0,"帧格出现倒退的行数（f≤df≤rf≤jf≤kf）")
    eq("L6.frameRange",len([r for r in rt if not span1(r)]),0,"帧格某段差 >1 的行数（本批只允许切一刀）")
    eq("L6.kfOnlyOnKernel",len([r for r in rows if r["k"] is None and r["kf"] is not None]),0,
       "没有内核的行上还挂着内核帧")
    eq("L6.kfMonotone",len([1 for a,b in zip(rows,rows[1:])
        if r_ok(a) and r_ok(b) and a["tk"]==b["tk"] and a["sl"]<b["sl"] and b["kf"]<a["kf"]]),0,
       "同拍内按槽序推进时内核帧倒退的次数")
    return rows

def check_window(rows):
    print("== 已发表窗（%s f>=%d）=="%(WIN["tape"],WIN["f0"]))
    w=[r for r in rows if r["f"]>=WIN["f0"]]
    pre=[r for r in rows if r["f"]<WIN["f0"]]
    eq("W.rows",len(w),WIN["rows"],"窗内行数")
    eq("W.ticks",len(set(r["tk"] for r in w)),WIN["ticks"],"窗内拍数（P5b11 的链入口数）")
    rt=[r for r in w if r["h"] is not None]
    eq("W.routes",len(rt),WIN["routes"],"窗内路由")
    inm=[r for r in rt if r["ix"] in WIN["per_idx"]]
    eq("W.inM",len(inm),WIN["inm"],"窗内 M 内路由（P5b9 主证）")
    eq("W.nonM",len(rt)-len(inm),WIN["nonm"],"窗内 M 外路由（P5b9 负对照）")
    eq("W.kernels",len([r for r in w if r["k"] is not None]),WIN["kernels"],"窗内内核")
    eq("W.T",sum(r["kn"] for r in w if r["kn"] is not None),WIN["T"],"窗内坐标写回件（P5b12 的 1822）")
    eq("W.preKernels",len([r for r in pre if r["k"] is not None]),WIN["pre_kernels"],
       "窗前的内核数（全带 1623 与窗内 1620 的差额归属）")
    eq("W.kernelsKf",len([r for r in rows if r["k"] is not None and r["kf"]>=WIN["f0"]]),WIN["kernels"],
       "同一窗改用内核帧框出的内核数（这条带上两种口径同数＝窗边界不落在跨帧拍上）")
    eq("W.perIdx",dict(collections.Counter(r["ix"] for r in inm)),WIN["per_idx"],"七站逐项路由数")
    eq("W.nonMkernel",len([r for r in rt if r["ix"] not in WIN["per_idx"] and r["k"] is not None]),0,
       "M 外路由出现内核（P5b9 的误报口径）")

def check_p95(band,rows,p95dir,p95pass):
    f=os.path.join(p95dir,"%s_base_%s_f%d.jsonl"%(p95pass,band,BAND[band]["budget"]))
    if not os.path.isfile(f): raise SystemExit("跨工具证人缺文件："+f)
    L=[json.loads(x) for x in open(f,encoding="utf-8") if x.strip()]
    K=[e for e in L if e.get("t")=="k"]
    a=collections.Counter((r["kf"],r["sl"],r["kd"]) for r in rows if r["k"] is not None)
    b=collections.Counter((e["f"],e["s"],e["d"]) for e in K)
    print("== 跨工具证人（P5b95 采集器现产流；内核帧口径 kf）带 %s =="%band)
    eq("X95.count",sum(b.values()),len(K),"P5b95 流内核数")
    eq("X95.missInMine",sum((b-a).values()),0,"P5b95 有而通道件没有（漏报）")
    eq("X95.missInTheirs",sum((a-b).values()),0,"通道件有而 P5b95 没有（误报）")
    eq("X95.straddle",sum(1 for r in rows if r["k"] is not None and r["kf"]!=r["f"]),
       BAND[band]["kfs"].get(1,0),"跨帧内核数（这些就是拿 f 对拍会整批偏 1 的那些）")
    eq("X95.countRows",len([r for r in rows if r["k"] is not None]),len(K),"两工具内核条数相等")

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--dir",required=True); ap.add_argument("--pass",dest="pass_",default="A")
    ap.add_argument("--p95dir",default=""); ap.add_argument("--p95pass",default="A")
    a=ap.parse_args()
    store={}
    for band in BAND:
        p=os.path.join(a.dir,"%s_dispatch_channel_%s.jsonl"%(a.pass_,band))
        if not os.path.isfile(p): raise SystemExit("缺通道件："+p)
        meta,rows=load(p); store[band]=check_band(band,meta,rows)
        if band==WIN["tape"]: check_window(rows)
    # 跨带稳定性登记（只登记读数，不外推）：三带共有的 M 前缀
    common=set.intersection(*[set(BAND[b]["m"]) for b in BAND])
    eq("C.commonM",sorted(common),[0,1,2,27],"三带 M 集的交（只登记这条带的稳定性读数，不构成规则）")
    if a.p95dir:
        for band in ("tape_fuzz_long","tape_advL4"): check_p95(band,store[band],a.p95dir,a.p95pass)
    else:
        bad("X95.ran","没给 --p95dir＝跨工具证人这条腿没跑")
    print("总计 FAIL=%d"%len(FAILS))
    for f in FAILS[:12]: print("   ",f)
    return 1 if FAILS else 0
sys.exit(main())
