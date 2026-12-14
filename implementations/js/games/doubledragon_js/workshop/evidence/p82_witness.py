#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b82 证人：配对扫描环 object_scan_driver（log $0ad20）的独立复算。

输入（RUN 目录，由 evidence/p82_runs.sh 现产）：
  b{N}.jsonl    各带事件流（工具 --jsonl 现产，不入库，靠 checksums 的 input: 行钉住）
  dd2_dump.nes  rom_image --restore 的归档（本证人只拿它取类别表与两条读表指令的编码）
本文件**独立抄写**扫描环的三条可建模腿与游标生命周期，不吃工具的模型与判据：
  · 类别表 T[8] 从 ROM 字节里按两条读表指令的编码 b9 93 ad／dd 93 ad 定位，
    表基址＝编码址+0x47，前面一条必须是 rts($60)——不 import 任何常量；
  · D40 taken ⇔ v34 bit6（BIT 把 bit6 送 V，BVS 测 V）；D46 有效 ⇔ !D40 ∧ j==1；
    D52 taken ⇔ !D46 ∧ T[i]==T[j]；进未建模区 ⇔ !D46 ∧ !D52；
  · 括号的帧归属＝$0ad00 入口帧 cf；事件 f 是各自真实帧（延续 v3 教训）；
  · 样本 0＝本带没走到（归属结论），不判红；负面证据与结论同级打印。
用法：python3 evidence/p82_witness.py <RUN目录> [--bands 0,1,2,3]"""
import json,os,sys,collections
RUN=os.path.abspath(sys.argv[1] if len(sys.argv)>1 else ".")
def opt(n,d=None): return sys.argv[sys.argv.index(n)+1] if n in sys.argv else d
BANDS=[int(x) for x in (opt("--bands","0,1,2,3")).split(",")]
PH=lambda n:"ph$%05x"%n
KPH=PH(0x0ad6b)                     # jsr $b14b
GLO_RET=0x0ad6d; WRAP_RET=0xfc7f
PAIRIDS=["D40","D46","D52","D5B","D60","D69","D6E","D76","D80","D88"]
UNMOD=["D5B","D60","D69","D6E","D76","D80"]   # D88＝每对必过的尾部，不算进入未建模区
DECIDERS=["D46","D52","D5B","D60","D69","D6E","D76"]
FAIL=[];OBS=[]
def ck(i,ok,msg,empty=False):
    if empty: OBS.append(i+"（样本 0＝本带没走到）"); return
    if not ok: FAIL.append(i)
    print(("PASS " if ok else "FAIL ")+i+"  "+msg)
def hist(xs,pfx="k"):
    h=collections.OrderedDict()
    for x in xs: h[pfx+str(x)]=h.get(pfx+str(x),0)+1
    return h
def load(path):
    out=[]
    with open(path,encoding="utf-8") as f:
        for ln in f:
            ln=ln.strip()
            if ln: out.append(json.loads(ln))
    return out
# ── 类别表：从 ROM 字节独立定位（两条读表指令编码＋前置 rts 自检）──────────
def table_from_nes(nes):
    img=open(nes,"rb").read()
    off=16+(16 if (img[6]&4) else 0)          # NES 头 16B（有 trainer 再 +16）
    prg=img[off:off+img[4]*16384]
    pat=bytes([0xb9,0x93,0xad,0xdd,0x93,0xad])   # lda $ad93,Y / cmp $ad93,X 背靠背
    hits=[i for i in range(len(prg)-6) if prg[i:i+6]==pat]
    if len(hits)!=1: raise SystemExit("W0 读表指令编码在 PRG 里命中 %d 处（期望 1）"%len(hits))
    base=hits[0]+0x47                             # $0ad4c→$0ad93 距离
    if prg[base-1]!=0x60: raise SystemExit("W0 表基址前一字节不是 rts($60)")
    return base,list(prg[base:base+8])
# ── 每带主流程 ────────────────────────────────────────────────────────────
for bi in BANDS:
    ev=load(os.path.join(RUN,"b%d.jsonl"%bi))
    TBASE,T=table_from_nes(os.path.join(RUN,"dd2_dump.nes"))
    wraps=[e for e in ev if e["t"]=="wrap"]; calls=[e for e in ev if e["t"]=="call"]
    ends={e["c"]:e for e in ev if e["t"]=="callend"}
    glos=[e for e in ev if e["t"]=="glo" and e["ret"]==GLO_RET]
    kern=[e for e in ev if e["t"]=="arr" and e["ph"]==KPH]
    pairs=[e for e in ev if e["t"]=="pair"]; rounds=[e for e in ev if e["t"]=="round"]
    dentry=[e for e in ev if e["t"]=="dentry"]
    brs=[e for e in ev if e["t"]=="br"]
    cursors=[e for e in ev if e["t"]=="cursor"]
    print("── 带 %d：wrap %d／call %d／外圈 %d／槽对 %d／内核 %d／glo %d"%(
        bi,len(wraps),len(calls),len(rounds),len(pairs),len(kern),len(glos)))
    print("     W0 类别表独立定位：PRG 偏移 0x%x ⇒ T=[%s]（读表编码 b9 93 ad dd 93 ad 全库唯一＋表前一字节 rts 自检）"
          %(TBASE,", ".join(str(x) for x in T)))
    ck("W1 发起面：wrap≡call 且每趟栈上返回址≡$fc7f（16 位逻辑）",
       len(wraps)==len(calls) and all(c["ret"]==WRAP_RET for c in calls),
       "wrap %d vs call %d；返回址不符 %d"%(len(wraps),len(calls),sum(1 for c in calls if c["ret"]!=WRAP_RET)),len(calls)==0)
    # W2 括号结构
    rs=collections.defaultdict(list)
    for e in rounds: rs[e["c"]].append(e["i"])
    bad=[c for c in rs if rs[c]!=[0,1,2,3]]
    d92=[c for c in ends if ends[c]["rts"]=="d92"]; d09=[c for c in ends if ends[c]["rts"]=="d09"]
    ck("W2 括号恒等：每趟外圈序列≡[0,1,2,3] 且恰好一个 callend（d92 出口）",
       len(calls)==len(ends) and not bad and len(d92)==len(calls),
       "括号 %d／收口 %d（d92 %d／d09 %d）／序列不符 %d"%(len(calls),len(ends),len(d92),len(d09),len(bad)),len(calls)==0)
    ck("W2b 环入口≡放行趟：dentry≡call−早退 d09",len(dentry)+len(d09)==len(calls),
       "dentry %d＋d09 %d vs call %d"%(len(dentry),len(d09),len(calls)),len(calls)==0)
    # W3 前三腿模型（独立复算）
    legbad=[];tabbad=[]
    byp={}
    for e in brs:
        if e.get("p") is not None: byp.setdefault((e["c"],e["r"],e["p"]),[]).append(e)
    for p in pairs:
        i,j=p["i"],p["j"]
        if p["tabI"]!=T[i] or p["tabJ"]!=T[j]: tabbad.append((i,j))
        d40=bool(p["v34"]&0x40); d46=(not d40) and j==1; d52=(not d46) and T[i]==T[j]
        seq=[b["id"]+("1" if b["taken"] else "0") for b in byp.get((p["c"],p["r"],p["p"]),[]) if b["id"] in PAIRIDS]
        got={s[:3]:(s[3]=="1") for s in seq}
        why=[]
        if got.get("D40") is not None and got["D40"]!=d40: why.append("D40")
        if d40:
            if "D46" in got: why.append("D40 已跳仍见 D46")
        else:
            if got.get("D46") is None: why.append("缺 D46")
            elif got["D46"]!=d46: why.append("D46")
            if d46:
                if "D52" in got: why.append("D46 已跳仍见 D52")
            else:
                if got.get("D52") is None: why.append("缺 D52")
                elif got["D52"]!=d52: why.append("D52")
        ent_exp=(not d46) and (not d52)
        if why and len(legbad)<6: legbad.append("%d,%d|%s"%(i,j,"/".join(why)))
        p["_mdl_ent"]=ent_exp
    # 未建模区进入观测（arr 通道：五站＋KCALL＋两尾站）
    arrset=collections.defaultdict(set)
    for a in (e for e in ev if e["t"]=="arr"):
        if a.get("p") is not None: arrset[(a["c"],a["r"],a["p"])].add(a["ph"])
    ENT_PH=set(PH(x) for x in (0x0ad58,0x0ad5d,0x0ad66,0x0ad6b,0x0ad70,0x0ad73,0x0ad78))
    entbad=[ ]
    for p in pairs:
        obs=bool(arrset.get((p["c"],p["r"],p["p"]),set()) & ENT_PH) or any(s[:3] in UNMOD for s in
              [b["id"]+("1" if b["taken"] else "0") for b in byp.get((p["c"],p["r"],p["p"]),[])])
        if obs!=p["_mdl_ent"] and len(entbad)<6: entbad.append("%d,%d 模型 %s 观测 %s"%(p["i"],p["j"],p["_mdl_ent"],obs))
    ck("W3 前三腿逐对复算（T 从 ROM 独立取；D40 只看 bit6）＋运行期读表≡静态表",
       not legbad and not tabbad and not entbad,
       "槽对 %d：模型违例 %d%s／表违例 %d／未建模区进入不符 %d"%(len(pairs),len(legbad),
       str(legbad[:3]) if legbad else "",len(tabbad),len(entbad)),len(pairs)==0)
    # W4 决定腿：每对恰一条（前三腿 taken 或 D5B..D80 taken 或 D88）
    dec=[];d88bad=[]
    for p in pairs:
        bs=byp.get((p["c"],p["r"],p["p"]),[])
        seq_all=[b["id"] for b in bs]
        taken=[b["id"] for b in bs if b["taken"] and (b["id"] in DECIDERS or b["id"]=="D80")]  # 真跳才算决定腿
        n=len(taken) if taken else (1 if "D88" in seq_all else 0)  # 无决定腿时 D88（跳或落穿）兜底
        dec.append((p,n,taken))
        if not taken and "D80" not in seq_all and "D88" not in seq_all: d88bad.append((p["i"],p["j"],seq_all))
    nbad=[x for x in dec if x[1]!=1]
    ck("W4 每对恰好一条决定腿（taken∈{D46,D52,D5B,D60,D69,D6E,D76,D80}，无则 D88 兜底）＋D80 之外每对必路过 D88",
       not nbad and not d88bad,
       "槽对 %d／非一条 %d %s／缺 D88 且非 D80 %d"%(len(pairs),len(nbad),str(nbad[:2]),len(d88bad)),len(pairs)==0)
    # W5 游标生命周期（post 值逐笔复算）
    cb=collections.defaultdict(lambda:{"sta":0,"ix19":0,"stx":0,"ix1a":0})
    cbad=[]
    for e in cursors:
        k=cb[e["c"]]
        if e["ph"]==PH(0x0ad22): k["sta"]+=1; e["exp"]=0
        elif e["ph"]==PH(0x0ad8a): k["ix19"]+=1; e["exp"]=(e["pre"]+1)&0xff
        elif e["ph"]==PH(0x0ad29): k["stx"]+=1; e["exp"]=None
        else: k["ix1a"]+=1; e["exp"]=(e["pre"]+1)&0xff
        if e.get("exp") is not None and e["post"]!=e["exp"]: cbad.append(e["ph"])
    # inc $1a ≡ 槽对 − D80 作废（括号级）；inc $19/sta 括号级计数
    pairc=collections.Counter(p_["c"] for p_ in pairs)
    d80c=collections.Counter()
    for e in brs:
        if e["id"]=="D80" and e["taken"] and e.get("p") is not None: d80c[e["c"]]+=1
    # ★复杂度自纠：这三处原先各自对 rounds 做一遍线性扫（括号数×外圈数＝大带上界 9×10^7 次），
    #   W7 更是 brs×pairs（带 3 ≈ 2×10^10，十分钟不返回）。全部改成先建表再查表。
    roundc=collections.Counter(r["c"] for r in rounds)
    idt=[c for c in cb if not(cb[c]["sta"]==1 and cb[c]["ix19"]==roundc[c]
          and cb[c]["stx"]==roundc[c] and cb[c]["ix1a"]==pairc[c]-d80c[c])]
    ck("W5 游标生命周期：pre/post 递推≡±1 且 inc $1a≡槽对−D80作废／sta $19 每趟 1／inc $19、stx $1a 每圈 1",
       not cbad and not idt,
       "游标 %d 笔：值违例 %d／括号恒等不符 %d"%(len(cursors),len(cbad),len(idt)),len(cursors)==0)
    # W6 内核三通道：arr ≡ glo ≡ kern 槽对；(s19,s1a) 逐笔≡对头
    kset=set(a.get("p") for a in kern)          # ★集合查表（原来是 pairs×kern 的 any(...)）
    kp=[p_ for p_ in pairs if p_["p"] in kset]
    mism=[(g,(p2["i"],p2["j"])) for g,p2 in zip(glos,kp) if (g["s19"],g["s1a"])!=(p2["i"],p2["j"])]
    ck("W6 内核三通道：arr@0ad6b ≡ glo(ret=$ad6d) ≡ 标记槽对；入口快照 (s19,s1a)≡对头 (i,j)",
       len(kern)==len(glos)==len(kp) and not mism,
       "arr %d／glo %d／对 %d；快照≠对头 %d"%(len(kern),len(glos),len(kp),len(mism)),len(kern)==0)
    j4=[p_ for p_ in kp if p_["j"]>=4]
    ck("W6b 抵达内核的槽对对头全部 j<4",not j4,"kern %d 中 j>=4 共 %d"%(len(kp),len(j4)),len(kp)==0)
    # W7 负面证据：j>=4 从不抵达内核（本带全量）
    j4all=[p_ for p_ in pairs if p_["j"]>=4]
    hit4=[p_ for p_ in j4all if p_["p"] in kset]
    j4ids=set(p_["p"] for p_ in j4all)          # ★W7 决定腿直方：原来每笔 br 再扫一遍 pairs
    ck("W7 ★j>=4 的槽对本带从不抵达 $b14b（负面证人）",not hit4,
       "j>=4 槽对 %d：抵达内核 %d；决定腿分布 %s"%(len(j4all),len(hit4),
       json.dumps(hist([b["id"] for b in brs if b.get("p") is not None and b["taken"]
                        and b["p"] in j4ids and b["id"] in DECIDERS]),ensure_ascii=False)),
       len(j4all)==0)
    # W8 登记：i=1 外圈是否进入内圈（P5b79 1,x 对头来源）
    i1=[p_ for p_ in pairs if p_["i"]==1]
    OBS.append("W8 带%d 登记：i=1 槽对 %d 对（i=1 外圈%s）"%(bi,len(i1),"进入过内圈" if i1 else "从未进入内圈（各圈被作废外圈腿拦下）"))
    g1=set((p_["i"],p_["j"]) for p_ in kp)
    print("     kern 对头集合 %s"%("|".join(sorted("%d,%d"%x for x in g1)) or "（空）"))
print("TOTAL","FAIL=%d"%len(FAIL),"OBS=%d"%len(OBS))
# ★机器可读行必须无条件打印（量具自纠：首版只在非空时打印 ⇒「全绿」与「判据压根没输出」在上层
#   grep 眼里一模一样，电池把 rc=0 的全绿证人当成崩溃；与 P5b40「没读到的 0 与读干净的 0 长得一样」同源）
print("FAILtags= "+json.dumps(FAIL,ensure_ascii=False))
print("OBS= "+json.dumps(OBS,ensure_ascii=False))
sys.exit(1 if FAIL else 0)
