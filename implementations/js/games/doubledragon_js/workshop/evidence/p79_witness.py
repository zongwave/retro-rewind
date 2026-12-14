#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b79 证人：只吃 tools/hitgate_carry.js 落的 jsonl（事件流＝执行序），
用**本文件独立抄写的控制流**复算 hit_target_gate_b14b 每趟的走向序列、置位集合、
出口腿、返回进位 C、以及 $0004 的读／写笔数；不吃工具算好的判据。
口径：
  · 控制流在本文件独立重写一遍（与工具各抄一次，任一边抄错 ⇒ W2/W3/W4 立刻红）；
  · 括号的帧归属＝调用点 jsr 所在帧（cf），括号内事件的 f 是各自真实帧；
  · 数值自洽走"观测侧"一条独立路：set 事件的 pre/post 直接给出 RAM 实际内容，
    于是 C 可以由"本趟实际置了哪几位"独立导出，不依赖工具的模型；
  · 样本 0＝本带没走到（归属结论），不判红。
用法：python3 evidence/p79_witness.py <RUN目录> [--pin 钉档] [--pindump 输出] [--bands 0,1,2,3]"""
import json,os,sys,collections
RUN=os.path.abspath(sys.argv[1] if len(sys.argv)>1 else ".")
def opt(n,d=None): return sys.argv[sys.argv.index(n)+1] if n in sys.argv else d
PINP=opt("--pin"); PDUMP=opt("--pindump")
BANDS=[int(x) for x in (opt("--bands","0,1,2,3")).split(",")]
PH=lambda n:"ph$%05x"%n
# ── 独立名册（本批反汇编的独立副本；抄错＝W1/W2 红）───────────────────────
CLR,CLRPOST=PH(0x0b14f),PH(0x0b151)
SETBIT={PH(0x0b1ab):1,PH(0x0b1b9):2,PH(0x0b1e3):4,PH(0x0b204):2}   # 站点→本趟置上的位掩码
EXITPH={"E149":PH(0x0b14a),"E20C":PH(0x0b20d),"E20E":PH(0x0b20f)}
EXITC={"E149":1,"E20C":0,"E20E":1}
CALLSITE,CALLBCS=PH(0x0ad6b),PH(0x0ad6e)
BPL80,INC1A=PH(0x0ad80),PH(0x0ad82)
E82=[PH(0x0ad46),PH(0x0ad52),PH(0x0ad5b),PH(0x0ad60),PH(0x0ad69),CALLBCS,PH(0x0ad76)]
CHAIN=[PH(0x0ad70),PH(0x0ad73),PH(0x0ad78),PH(0x0ad7b),PH(0x0ad7d),BPL80]
CMP_GATE={"C19A":("e3e0_19","s1a"),"C1DA":("e3e0_1a","s19"),"C1FB":("e3e0_19","s1a")}
FAIL=[];OBS=[];TBL=[]
def ck(i,ok,msg,empty=False):
    if empty: OBS.append(i+"（样本 0＝本带没走到）"); return
    if not ok: FAIL.append(i)
    print(("PASS " if ok else "FAIL ")+i+"  "+msg)
def load(b):
    ev=[]
    with open(os.path.join(RUN,"b%d.jsonl"%b),encoding="utf-8") as f:
        for ln in f:
            ln=ln.strip()
            if ln: ev.append(json.loads(ln))
    return ev
def predict(st):
    """独立复算：返回 (走向序列, 置位站序列, 出口腿, C, $0004 读笔, $0004 写笔)。"""
    p=[];sets=[];lo=0;nR=1
    v4=st["v4"]; s19=st["s19"]; s1a=st["s1a"]
    def setSeg():
        nonlocal lo,nR
        nR+=1
        if (v4&0xa0)!=0xa0: p.append("B1A51")
        else:
            p.append("B1A50"); lo|=1; sets.append(PH(0x0b1ab)); nR+=1
        nR+=1
        if (v4&0x60)!=0x60: p.append("B1B31")
        else:
            p.append("B1B30"); lo|=2; sets.append(PH(0x0b1b9)); nR+=1
        nR+=1
        z=((lo&7)==0); p.append("B1BF1" if z else "B1BF0")
        return ("E20E" if z else "E20C"),(1 if z else 0)
    if s1a<4:
        p.append("B1551"); nR+=1
        if (v4&0x90)!=0x90: p.append("B1CA1")
        else:
            p.append("B1CA0")
            if st["e3e0_1a"]!=s19: p.append("B1D31"); lo|=4; sets.append(PH(0x0b1e3)); nR+=1
            else:
                match=(st["e3ee_1a"]==st["c3c1_19"]); p.append("B1D30")
                p.append("B1DD1" if match else "B1DD0")
                if not match: lo|=4; sets.append(PH(0x0b1e3)); nR+=1
        nR+=1
        if (v4&0x60)!=0x60: p.append("B1EB1")
        else:
            p.append("B1EB0")
            if st["e3e0_19"]!=s1a: p.append("B1F41"); lo|=2; sets.append(PH(0x0b204)); nR+=1
            else:
                match=(st["e3ee_19"]==st["c3c1_1a"]); p.append("B1F40")
                p.append("B1FE1" if match else "B1FE0")
                if not match: lo|=2; sets.append(PH(0x0b204)); nR+=1
        nR+=1
        z=((lo&7)==0); p.append("B20A1" if z else "B20A0")
        return p,sets,("E20E" if z else "E20C"),(1 if z else 0),nR,1+len(sets)
    p.append("B1550")
    i43=st["i43"]&0x7f; t=st["t044a"]&0x7f
    if i43==0x6f: p.append("B15F1"); e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
    p.append("B15F0")
    if i43==0x66: p.append("B1631"); e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
    p.append("B1630")
    if t==s19: p.append("B16C1"); return p,sets,"E149",1,nR,1
    p.append("B16C0")
    if st["tabY"]!=st["tabX"]: p.append("B1771")
    else:
        p.append("B1770")
        if st["tabY"]==2: p.append("B17B1"); return p,sets,"E149",1,nR,1
        p.append("B17B0")
    if (st["v34"]&0x80)==0: p.append("B1801"); e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
    p.append("B1800")
    if (st["v34"]&0x40)!=0: p.append("B1821"); e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
    p.append("B1820")
    if s19>=2: p.append("B1861")
    else:
        p.append("B1860")
        if t<2: p.append("B18A1"); return p,sets,"E149",1,nR,1
        p.append("B18A0")
    if st["e3e0_19"]!=s1a: p.append("B1931"); e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
    p.append("B1930")
    if st["e3ee_19"]==st["c3c1_1a"]: p.append("B19D1"); return p,sets,"E20E",1,nR,1
    p.append("B19D0")
    e,c=setSeg(); return p,sets,e,c,nR,1+len(sets)
def band(b):
    ev=load(b); d=collections.Counter()
    ent={};brs=collections.defaultdict(list);sets=collections.defaultdict(list)
    clrs=collections.defaultdict(list);cmps=collections.defaultdict(list);ext={}
    bcs={};drvT=collections.Counter();drvN=collections.Counter();arr=collections.Counter()
    order=[]
    for e in ev:
        t=e["t"]
        if t=="ent": ent[e["s"]]=e; order.append(e["s"]); d["ent"]+=1
        elif t=="br": brs[e["s"]].append(e["id"]+("1" if e["taken"] else "0")); d["br"]+=1
        elif t=="set": sets[e["s"]].append(e); d["set"]+=1
        elif t=="clr": clrs[e["s"]].append(e); d["clr"]+=1
        elif t=="cmp": cmps[e["s"]].append(e); d["cmp"]+=1
        elif t=="exit": ext[e["s"]]=e; d["exit"]+=1
        elif t=="bcs":
            d["bcs"]+=1
            if e["s"]>=0: bcs[e["s"]]=e
            if e["taken"]: drvT[CALLBCS]+=1
            else: drvN[CALLBCS]+=1
        elif t=="drv":
            (drvT if e["taken"] else drvN)[e["ph"]]+=1
        elif t=="arr": arr[e["ph"]]+=1
    tag="band%d"%b
    # W1 括号配对
    orphan_s=[s for s in list(brs)+list(sets)+list(clrs)+list(cmps) if s not in ent]
    no_exit=[s for s in ent if s not in ext]; extra_exit=[s for s in ext if s not in ent]
    dup=[s for s in order if order.count(s)!=1]
    ck(tag+" W1 事件流括号配对（ent≡exit，事件都有主人，无重复 s）",
       not orphan_s and not no_exit and not extra_exit and not dup,
       "ent %d／exit %d／无主人的 s %d／有 ent 没 exit %d／重复 s %d"%(len(ent),len(ext),len(set(orphan_s)),len(no_exit),len(set(dup))))
    # W2..W5 逐趟复算
    badP=[];badS=[];badE=[];badRW=[];badNum=[];badClr=[];badCmp=[];badBcs=[]
    lo_from_obs=collections.Counter(); match_hit=0; legHit=collections.Counter()
    for s in order:
        st=ent[s]; ex=ext.get(s)
        if ex is None: continue
        mP,mS,mE,mC,mR,mW=predict(st)
        oP=brs.get(s,[]); oS=[e["ph"] for e in sets.get(s,[])]
        if oP!=mP and len(badP)<4: badP.append("s%d 观测 %s ≠ 复算 %s"%(s," ".join(oP)," ".join(mP)))
        if oS!=mS and len(badS)<4: badS.append("s%d 观测 %s ≠ 复算 %s"%(s,oS,mS))
        if (ex["id"]!=mE or ex["c"]!=mC or ex.get("ph")!=EXITPH[mE]) and len(badE)<4:
            badE.append("s%d 观测 %s/%s@%s ≠ 复算 %s/%s@%s"%(s,ex["id"],ex["c"],ex.get("ph"),mE,mC,EXITPH[mE]))
        bp=sum((ex.get("byPost") or {}).values())
        if (ex["nR"]!=mR or ex["nW"]!=mW or bp!=mW or ex["nW"]!=1+len(oS)) and len(badRW)<4:
            badRW.append("s%d 总线 读%s 写%s(ΣbyPost %s，STA %d 笔) ≠ 复算 读%s 写%s"%(s,ex["nR"],ex["nW"],bp,len(oS),mR,mW))
        # 纯观测侧的 C：由 set 事件的 pre/post 导出本趟实际置上的位
        lo=0; prev=None; num_bad=[]
        for e in sets[s]:
            m=SETBIT[e["ph"]]
            if (e["post"]&0xff)!=((e["pre"]|m)&0xff): num_bad.append("s%d %s pre%s|掩码%s≠post%s"%(s,e["ph"],e["pre"],m,e["post"]))
            lo|=m
        cl=clrs.get(s,[])
        # ★清位三项断言归 W7（首版把它们塞进 W6 的 num_bad，W7 只读 len(badClr)＝永远绿＝没牙）
        if len(cl)!=1: badClr.append("s%d 清位后现场取样 %d 笔≠1"%(s,len(cl)))
        else:
            if (cl[0]["post"]&7)!=0: badClr.append("s%d 清位后低 3 位=%s≠0"%(s,cl[0]["post"]&7))
            if ex.get("v4post")!=cl[0]["post"]: badClr.append("s%d 出口 v4post %s≠清位现场 %s"%(s,ex.get("v4post"),cl[0]["post"]))
        if lo!=0:
            last=sets[s][-1]
            if (last["post"]&7)!=lo: num_bad.append("s%d 末笔 STA post&7=%s≠本趟位集合 %s"%(s,last["post"]&7,lo))
        if (lo==0)!=(ex["c"]==1): num_bad.append("s%d 观测位集合 %s 与出口 C=%s 不自洽"%(s,lo,ex["c"]))
        if (ex["lo"]!=lo): num_bad.append("s%d 工具记的 lo=%s≠观测位集合 %s"%(s,ex["lo"],lo))
        if num_bad and len(badNum)<4: badNum.append("；".join(num_bad))
        lo_from_obs[str(lo)]+=1
        if mE=="E149": legHit[ent[s]["s1a"]>=4 and "高槽早退" or "低槽早退"]+=1
        if ex["id"]=="E20E" and "B19D1" in mP: match_hit+=1
        for e in cmps.get(s,[]):
            key,_gate=CMP_GATE[e["id"]]
            if e["a"]!=e["v3ee"]: badCmp.append("s%d %s A=%s≠$03ee 读数 %s"%(s,e["id"],e["a"],e["v3ee"]))
            if e["a"]!=st[{"C19A":"e3ee_19","C1DA":"e3ee_1a","C1FB":"e3ee_19"}[e["id"]]] and len(badCmp)<4:
                badCmp.append("s%d %s 执行现场 A=%s≠入口快照 %s"%(s,e["id"],e["a"],st[{"C19A":"e3ee_19","C1DA":"e3ee_1a","C1FB":"e3ee_19"}[e["id"]]]))
            if e["val"]!=st[{"C19A":"c3c1_1a","C1DA":"c3c1_19","C1FB":"c3c1_1a"}[e["id"]]] and len(badCmp)<4:
                badCmp.append("s%d %s 被比较值=%s≠入口快照 %s"%(s,e["id"],e["val"],st[{"C19A":"c3c1_1a","C1DA":"c3c1_19","C1FB":"c3c1_1a"}[e["id"]]]))
            if e["v3e0"]!=st[key] and len(badCmp)<4: badCmp.append("s%d %s 闸门值 %s≠入口快照 %s"%(s,e["id"],e["v3e0"],st[key]))
            if e["a"]==e["val"]: match_hit+=0
        bb=bcs.get(s)
        if bb is None:
            if len(badBcs)<4: badBcs.append("s%d 收口后等不到 bcs"%s)
        elif bb["c"]!=ex["c"] or bb["taken"]!=(1 if ex["c"]==1 else 0):
            if len(badBcs)<4: badBcs.append("s%d 出口 C=%s 与 bcs c=%s taken=%s 不符"%(s,ex["c"],bb["c"],bb["taken"]))
    ck(tag+" W2 逐笔走向复算（本文件独立控制流≡事件流）",not badP,"%d 趟不符 %d%s"%(len(ent),len(badP),("　"+"／".join(badP)) if badP else ""),len(ent)==0)
    ck(tag+" W3 置位站序列复算",not badS,"%d 趟不符 %d%s"%(len(ent),len(badS),("　"+"／".join(badS)) if badS else ""),len(ent)==0)
    ck(tag+" W4 出口腿与进位 C 复算",not badE,"出口分布 %s／不符 %d%s"%(json.dumps(collections.Counter(e["id"] for e in ext.values()),ensure_ascii=False),len(badE),("　"+"／".join(badE)) if badE else ""),len(ext)==0)
    ck(tag+" W5 总线读写笔数复算（含 ΣbyPost≡STA 数＋1）",not badRW,"不符 %d%s"% (len(badRW),("　"+"／".join(badRW)) if badRW else ""),len(ent)==0)
    ck(tag+" W6 观测侧 C 自洽（set 的 pre/post 直接给出 RAM 内容⇒C 不经模型）",not badNum,
       "本趟位集合直方 %s／违例 %d%s"%(json.dumps(dict(sorted(lo_from_obs.items())),ensure_ascii=False),len(badNum),("　"+"／".join(badNum)) if badNum else ""),len(ent)==0)
    ck(tag+" W7 入口清位（每趟恰一次、清位后低 3 位全零、出口 v4post 同一读数）",not badClr,
       "违例 %d（clr 事件 %d 笔／STA 写站 %d 笔）%s"%(len(badClr),d["clr"],d["set"],
       ("　"+"／".join(badClr[:3])) if badClr else ""),len(ent)==0)
    ck(tag+" W8 比较现场复算（A≡$03ee 读数、被比较值≡入口 $03c1 快照、闸门值≡入口 $03e0）",not badCmp,
       "比较读 %d 笔，不符 %d%s；匹配（A＝被比较值）%d 笔"%(d["cmp"],len(badCmp),("　"+"／".join(badCmp[:3])) if badCmp else "",sum(1 for s in order for e in cmps.get(s,[]) if e["a"]==e["val"])),d["cmp"]==0)
    ck(tag+" W9 出口 C≡调用点 bcs（按括号 s 配对）",not badBcs,
       "配对 %d 笔／不符 %d／无 bcs 的收口 %d"%(len(bcs),len(badBcs),len([s for s in ent if s not in bcs])),len(ent)==0)
    # W10 消费侧
    want=0
    for ph in E82: want+=drvT[ph]
    want+=drvN[BPL80]
    ck(tag+" W10 $0ad82 到达≡Σ入边 taken＋bpl 落穿",arr[INC1A]==want,
       "到达 %d vs 预测 %d（入边 %s；bpl 不跳 %d）"%(arr[INC1A],want,
       " ".join("%s:%d"%(ph.replace("ph$","$"),drvT[ph]) for ph in E82),drvN[BPL80]),arr[INC1A]==0)
    bad=[]
    if arr[PH(0x0ad70)]!=drvN[CALLBCS]: bad.append("$0ad70 %d≠bcs 不跳 %d"%(arr[PH(0x0ad70)],drvN[CALLBCS]))
    for a,bb in zip(CHAIN,CHAIN[1:]):
        # ★$0ad80 是分支站：只发 drv（taken/不跳），不发 arr ⇒ 链尾改用「bpl 执行数＝taken＋不跳」
        if bb==BPL80:
            ex80=drvT[BPL80]+drvN[BPL80]
            if arr[a]!=ex80: bad.append("%s %d≠bpl($0ad80) 执行 %d（taken %d＋不跳 %d）"%(a,arr[a],ex80,drvT[BPL80],drvN[BPL80]))
            continue
        if arr[a]!=arr[bb] and bb!=PH(0x0ad78): bad.append("%s %d≠%s %d"%(a,arr[a],bb,arr[bb]))
    if arr[PH(0x0ad78)]!=arr[PH(0x0ad73)]-drvT[PH(0x0ad76)]: bad.append("$0ad78 %d≠$0ad73−taken($0ad76)"%arr[PH(0x0ad78)])
    ck(tag+" W11 C=0 链逐站对齐",not bad,"bcs 不跳 %d／链上到达 %s／bpl($0ad80) 执行 %d＝taken %d＋不跳 %d"%(drvN[CALLBCS],
          " ".join("%s:%d"%(x.replace("ph$","$"),arr[x]) for x in CHAIN if x!=BPL80),
          drvT[BPL80]+drvN[BPL80],drvT[BPL80],drvN[BPL80]),
       arr[PH(0x0ad70)]==0 and drvN[CALLBCS]==0)
    # ★Counter.update 是"相加"不是"赋值"：把已经在计数里的 cmp/bcs 再塞进 update 会让读数翻倍
    #   （band0 比较读 37→74、bcs 532→1064）。已在循环里数过的字段一律不再进 update。
    d.update({"badP":len(badP),"badS":len(badS),"badE":len(badE),"badRW":len(badRW),"badNum":len(badNum),
              "badCmp":len(badCmp),"badBcs":len(badBcs),
              "match":sum(1 for s in order for e in cmps.get(s,[]) if e["a"]==e["val"]),
              "highSeg":sum(1 for s in order if ent[s]["s1a"]>=4),"arr82":arr[INC1A],"drvT82":want})
    # ★Counter.update 会把值当数字相加 ⇒ dict 型字段（位集合直方／早退腿）只能直接赋值
    d["loHist"]=dict(sorted(lo_from_obs.items())); d["early"]=dict(legHit)
    TBL.append((tag,d))
    return d
for b in BANDS:
    print("\n== band%d（tape 事件流复算）=="%b); band(b)
print("\n== 跨带合并 ==")
tot=collections.Counter(); merge_lo=collections.Counter(); merge_early=collections.Counter()
for tag,d in TBL:
    # ★数字字段与 dict 字段分开合并（"early" 是腿直方 dict，混进数字累加会 TypeError）
    for k in ("ent","exit","br","set","clr","cmp","bcs","match","highSeg","arr82","drvT82"): tot[k]+=d[k]
    for k,v in d["loHist"].items(): merge_lo[k]=merge_lo.get(k,0)+v
    for k,v in d["early"].items(): merge_early[k]=merge_early.get(k,0)+v
    print("  %s ent %d／STA 写 %d／比较读 %d／bcs %d／高槽支路 %d／匹配 %d／位集合 %s"
          %(tag,d["ent"],d["set"],d["cmp"],d["bcs"],d["highSeg"],d["match"],json.dumps(d["loHist"],ensure_ascii=False)))
ck("合并 逐趟复算四带全绿",sum(d["badP"]+d["badS"]+d["badE"]+d["badRW"]+d["badNum"]+d["badCmp"]+d["badBcs"] for _,d in TBL)==0,
   "四带 ent %d 趟，路径／置位／出口／读写／数值／比较／bcs 七类违例全 0"%tot["ent"])
ck("合并 比较匹配腿四带全零（★负面证据，非失败）",tot["match"]==0,
   "四带比较读 %d 笔里 A＝被比较值（⇒匹配腿）%d 笔＝正向腿无对照"%(tot["cmp"],tot["match"]),tot["cmp"]==0)
ck("合并 高槽支路（$1a≥4）四带样本（0＝整段静态推理无动态对照）",True,
   "高槽支路入口 %d 趟／早退腿命中 %s"%(tot["highSeg"],json.dumps(dict(sorted(merge_early.items())),ensure_ascii=False)))
PIN={"bands":{t:{k:(dict(v) if isinstance(v,collections.Counter) else v) for k,v in d.items() if k in
      ("ent","exit","br","set","clr","cmp","bcs","match","highSeg","arr82","drvT82","badP","badS","badE","badRW","badNum","badCmp","badBcs","loHist","early")}
      for t,d in TBL},
     "total":{k:tot[k] for k in sorted(tot)},"loHist":dict(sorted(merge_lo.items()))}
PINN=json.loads(json.dumps(PIN,ensure_ascii=False,sort_keys=True))
ck("钉档形状自洽（往返稳定）",PINN==PIN,"钉档字段经 json 往返逐字段相同（全数字键会在这里红，不留到对账）")
PIN=PINN
if PDUMP: open(PDUMP,"w",encoding="utf-8").write(json.dumps(PIN,ensure_ascii=False,indent=1,sort_keys=True)+"\n")
if PINP:
    want=json.load(open(PINP,encoding="utf-8"))
    ck("钉档零漂移",want==PIN,"与 %s 逐字段相等"%PINP if want==PIN else "与钉档不符（先看哪一带的计数变了）")
print("OBS= "+json.dumps(OBS,ensure_ascii=False))
print("FAILtags= "+json.dumps(FAIL,ensure_ascii=False))
sys.exit(1 if FAIL else 0)
