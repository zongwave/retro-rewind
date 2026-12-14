#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b81 证人：高槽支路定点干预的独立复算＋跨流对拍。

输入（RUN 目录，由 evidence/p5b81_runs.sh 现产）：
  b{N}.jsonl    基线（不带 --interv）        ivb{N}.jsonl  强制臂（--interv all）
  tvb0.jsonl    靶臂（--interv frames=f1,...）
本文件**独立抄写**两条控制流（高段体 hi()、低槽段 lo()），不吃工具的模型与判据：
任一边抄错 ⇒ W2／W4 立刻红。口径：
  · 括号的帧归属＝调用点 jsr 所在帧（cf）；括号内事件的 f 是各自真实帧（延续 v3 教训）；
  · 只按事件类型分组：ent/br/cmp/set/clr/exit/iv 才带括号号 s；drv/arr 的 s 是另一个计数器，不参与；
  · 观测侧独立导出 C：set 事件自带 pre/post ⇒ 「本趟有没有给低 3 位添过位」不经任何模型；
    ★这条只对 E20C／E20E（判零两腿）成立，E149 的 SEC 不看低 3 位，不参与该恒等；
  · 样本 0＝本带没走到（归属结论），不判红；★负面证据（腿没点着）与结论同级打印；
  · 反证 lo(st) 只回答「不翻位会怎样」，不与强制臂的观测比一致（本来就该不同）。
用法：python3 evidence/p81_witness.py <RUN目录> [--pin 钉档] [--pindump 输出] [--bands 0,1,2,3]"""
import json,os,sys,collections
RUN=os.path.abspath(sys.argv[1] if len(sys.argv)>1 else ".")
def opt(n,d=None): return sys.argv[sys.argv.index(n)+1] if n in sys.argv else d
PINP=opt("--pin"); PDUMP=opt("--pindump")
BANDS=[int(x) for x in (opt("--bands","0,1,2,3")).split(",")]
PH=lambda n:"ph$%05x"%n
BIT0PH=PH(0x0b1ab)
SETBIT={PH(0x0b1ab):1,PH(0x0b1b9):2,PH(0x0b1e3):4,PH(0x0b204):2}   # 站点→本趟置上的位掩码
HI_EXITS=("E149","E20C","E20E")
ZERO_EXITS=("E20C","E20E")          # 只有这两条腿的 C 由「低 3 位是否为空」决定
FAIL=[];OBS=[];PIN={"bands":{}}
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
            if ln: out.append((ln,json.loads(ln)))
    return out
# ── 独立抄写的两条控制流（入口现场 st 一律来自 ent 事件字段）────────────────
def _setSeg(st,p,sets):
    v4=st["v4"]; acc=[0]
    if (v4&0xa0)!=0xa0: p.append("B1A51")
    else:
        p.append("B1A50"); acc[0]|=1; sets.append(PH(0x0b1ab))
    if (v4&0x60)!=0x60: p.append("B1B31")
    else:
        p.append("B1B30"); acc[0]|=2; sets.append(PH(0x0b1b9))
    z=((acc[0]&7)==0); p.append("B1BF1" if z else "B1BF0")
    return {"path":p,"sets":sets,"exit":("E20E" if z else "E20C"),"c":(1 if z else 0),
            "nR":4+len(sets),"nW":1+len(sets),"early":None,"match":False,"seg":"置位段"}
def _early(p,exitid,early):
    p2=list(p); return {"path":p2,"sets":[],"exit":exitid,"c":1,"nR":1,"nW":1,
                        "early":early,"match":False,"seg":None}
def hi(st):
    """高槽段（$1a>=4 那条支路＋共享置位尾段）。nR＝$0004 数据读笔数（lda $0004 次数）。"""
    p=[];sets=[]
    p.append("B1550")
    i43=st["i43"]&0x7f
    if i43==0x6f: p.append("B15F1"); return _setSeg(st,p,sets)
    p.append("B15F0")
    if i43==0x66: p.append("B1631"); return _setSeg(st,p,sets)
    p.append("B1630")
    t=st["t044a"]&0x7f
    if t==st["s19"]:
        p.append("B16C1"); return _early(p,"E149","leg1")
    p.append("B16C0")
    if st["tabY"]!=st["tabX"]: p.append("B1771")
    else:
        p.append("B1770")
        if st["tabY"]==2:
            p.append("B17B1"); return _early(p,"E149","leg2")
        p.append("B17B0")
    if (st["v34"]&0x80)==0: p.append("B1801"); return _setSeg(st,p,sets)
    p.append("B1800")
    if (st["v34"]&0x40)!=0: p.append("B1821"); return _setSeg(st,p,sets)
    p.append("B1820")
    if st["s19"]>=2: p.append("B1861")
    else:
        p.append("B1860")
        if t<2:
            p.append("B18A1"); return _early(p,"E149","leg3")
        p.append("B18A0")
    if st["e3e0_19"]!=st["s1a"]: p.append("B1931"); return _setSeg(st,p,sets)
    p.append("B1930")
    if st["e3ee_19"]==st["c3c1_1a"]:
        p.append("B19D1")
        r=_early(p,"E20E",None); r["match"]=True; r["seg"]="匹配腿"; return r
    p.append("B19D0")
    return _setSeg(st,p,sets)
def lo(st):
    """低槽段（$1a<4）：反证用——同一入口现场若不翻位会走哪条腿。"""
    p=[];sets=[];acc=[0];v4=st["v4"]
    p.append("B1551"); nR=2
    if (v4&0x90)!=0x90: p.append("B1CA1")
    else:
        p.append("B1CA0")
        if st["e3e0_1a"]!=st["s19"]: p.append("B1D31"); acc[0]|=4; sets.append(PH(0x0b1e3))
        else:
            p.append("B1D30")
            if st["e3ee_1a"]==st["c3c1_19"]: p.append("B1DD1")
            else: p.append("B1DD0"); acc[0]|=4; sets.append(PH(0x0b1e3))
    nR+=1
    if (v4&0x60)!=0x60: p.append("B1EB1")
    else:
        p.append("B1EB0")
        if st["e3e0_19"]!=st["s1a"]: p.append("B1F41"); acc[0]|=2; sets.append(PH(0x0b204))
        else:
            p.append("B1F40")
            if st["e3ee_19"]==st["c3c1_1a"]: p.append("B1FE1")
            else: p.append("B1FE0"); acc[0]|=2; sets.append(PH(0x0b204))
    nR+=1
    z=((acc[0]&7)==0); p.append("B20A1" if z else "B20A0")
    return {"path":p,"sets":sets,"exit":("E20E" if z else "E20C"),"c":(1 if z else 0),
            "nR":nR,"nW":1+len(sets),"early":None,"match":False,"seg":"低槽段"}
# ── 括号重组（只认带括号号的那几类事件）───────────────────────────────────
BRACKET_T=("ent","br","cmp","set","clr","exit","iv")
def brackets(lines):
    bk={}; order=[]
    for raw,e in lines:
        t=e.get("t")
        if t not in BRACKET_T: continue
        s=e["s"]
        b=bk.get(s)
        if b is None:
            b=bk[s]={"s":s,"ent":None,"exit":None,"iv":None,
                     "br":[],"cmp":[],"set":[],"clr":[],"raw":[]}
            order.append(s)
        if t in ("ent","exit","iv"):
            if b[t] is not None: b.setdefault("dup",[]).append(t)
            b[t]=e
        else:
            b[t].append(e)
        b["raw"].append(raw)
    return bk,order
def obs(b): return [e["id"]+("1" if e["taken"] else "0") for e in b["br"]]
def obsSets(b): return [e["ph"] for e in b["set"]]
def baseBrMap(lines):
    d={}
    for _,e in lines:
        if e.get("t")=="br": d.setdefault(e["s"],[]).append(e["id"]+("1" if e["taken"] else "0"))
    return d
def replay(b,m):
    """b＝重组出的括号；m＝本文件独立模型的输出；返回违例列表（空＝全同）。"""
    bad=[]
    if b["ent"] is None: return ["缺 ent"]
    if b["exit"] is None: return ["缺 exit（括号未闭合）"]
    if dup:=b.get("dup"): bad.append("同类事件重复入账 "+str(dup))
    if obs(b)!=m["path"]: bad.append("路径 "+",".join(obs(b))+"≠模型 "+",".join(m["path"]))
    if obsSets(b)!=m["sets"]: bad.append("置位站 "+str(obsSets(b))+"≠模型 "+str(m["sets"]))
    if b["exit"]["id"]!=m["exit"]: bad.append("出口 "+str(b["exit"]["id"])+"≠模型 "+str(m["exit"]))
    if b["exit"]["c"]!=m["c"]: bad.append("出口 C "+str(b["exit"]["c"])+"≠模型 "+str(m["c"]))
    if b["exit"]["id"] not in HI_EXITS: bad.append("出口不在高段三出口内")
    if len(b["clr"])!=1: bad.append("入口清位事件 "+str(len(b["clr"]))+"≠1")
    elif (b["clr"][0]["post"]&7)!=0: bad.append("清位后低 3 位不为零 post="+str(b["clr"][0]["post"]))
    bits=0
    for e in b["set"]:
        bit=SETBIT.get(e["ph"])
        if bit is None: bad.append("未知置位站 "+str(e["ph"])); continue
        if e["post"]!=(e["pre"]|bit): bad.append("置位站 "+e["ph"]+" post≠pre|bit")
        if (e["post"]&~bit)!=(e["pre"]&~bit): bad.append("置位站 "+e["ph"]+" 顺手改了别的位")
        bits|=bit|(e["post"]&7)
    if b["exit"]["id"] in ZERO_EXITS:
        if ((bits&7)!=0)==(b["exit"]["c"]==1):
            bad.append("C 与「本趟有没有添过低 3 位」不自洽 bits="+str(bits&7)+" C="+str(b["exit"]["c"]))
    return bad
def ivstream(path):
    lines=load(path); bk,order=brackets(lines)
    ivs=[e for _,e in lines if e.get("t")=="iv"]
    return lines,bk,order,ivs
def bandpair(bi):
    b_lines,b_bk,b_order,b_ivs=ivstream(os.path.join(RUN,"b%d.jsonl"%bi))
    i_lines,i_bk,i_order,i_ivs=ivstream(os.path.join(RUN,"ivb%d.jsonl"%bi))
    print("\n== band%d 基线 %d 行／强制臂 %d 行；括号 %d／%d；iv 事件 %d =="
          %(bi,len(b_lines),len(i_lines),len(b_order),len(i_order),len(i_ivs)))
    natHi=sum(1 for x in b_bk.values() if x["ent"] and x["ent"]["s1a"]>=4)
    ck("W0 基线流不含 iv 事件＋天然高段（$1a>=4）仍为 0",
       len(b_ivs)==0 and natHi==0,"基线 iv %d／s1a>=4 括号 %d"%(len(b_ivs),natHi))
    withiv=[s for s in i_order if i_bk[s]["iv"]]
    noEnt=sum(1 for s in withiv if not (i_bk[s]["ent"] and i_bk[s]["exit"]))
    noHead=sum(1 for s in withiv if obs(i_bk[s])[:1]!=["B1550"])
    ck("W1 iv 事件≡带 iv 的括号≡每笔收到 ent/exit 且观测首笔＝B1550",
       len(withiv)==len(i_ivs) and noEnt==0 and noHead==0,
       "iv %d／带 iv 括号 %d／缺 ent 或 exit %d／首笔非 B1550 %d"%(len(i_ivs),len(withiv),noEnt,noHead),
       len(i_ivs)==0)
    bad2=[]
    for s in withiv:
        b=i_bk[s]; bd=replay(b,hi(b["ent"]))
        if bd: bad2.append("s%d %s"%(s,"／".join(bd)))
    ck("W2 每个强制趟逐笔复放（路径／置位站／出口／C／入口清位／set 的 pre-post 自洽）≡独立高段模型",
       len(bad2)==0,"%d 笔违例 %d（%s）"%(len(withiv),len(bad2),"；".join(bad2[:2]) or "无"),len(withiv)==0)
    bad3=[r for r in i_ivs if not (r["preC"]==0 and r["postC"]==1 and r["restC"]==0
            and (r["postStatus"]^r["preStatus"])==1 and r["restStatus"]==r["preStatus"]
            and r["dirty"]==0 and r["forged"]==1 and r["restored"]==1)]
    sample="" if not bad3 else "s%d "%bad3[0]["s"]+json.dumps({k:bad3[0][k] for k in
        ("preC","postC","restC","preStatus","postStatus","restStatus","dirty","forged","restored")})
    ck("W3 翻位现场恒等：preC=0→postC=1→restC=0／postStatus 只 bit0 不同／restStatus≡preStatus／dirty=0",
       len(bad3)==0,"%d 笔违例 %d（%s）"%(len(i_ivs),len(bad3),sample or "无"),len(i_ivs)==0)
    same=0;difExit=0;difSets=0;skipNoPair=0
    for s in withiv:
        b=i_bk[s]
        if not (b["ent"] and b["exit"]): skipNoPair+=1; continue   # 缺 ent/exit 由 W1 判红，这里不能解引用
        m=lo(b["ent"])
        if m["path"]==obs(b) and m["exit"]==b["exit"]["id"] and m["sets"]==obsSets(b): same+=1
        if m["exit"]!=b["exit"]["id"] or m["c"]!=b["exit"]["c"]: difExit+=1
        if m["sets"]!=obsSets(b): difSets+=1
    ck("W4 反证（低槽段模型）与强制观测不同＝干预确有后果",same==0,
       "%d 笔里「反证与观测完全相同」%d／出口或 C 不同 %d／置位集合不同 %d／缺 ent 或 exit 跳过 %d"
       %(len(withiv),same,difExit,difSets,skipNoPair),
       len(withiv)==0)
    seq=[];bad5=[]
    for _,e in i_lines:
        t=e.get("t")
        if t=="ent": seq.append(("e",e["s"]))
        elif t=="exit": seq.append(("x",e["s"]))
    cur=None
    for a,s in seq:
        if a=="e":
            if cur is not None: bad5.append("s%d 未闭合又进 s%d（嵌套）"%(cur,s))
            cur=s
        else:
            if cur is None: bad5.append("s%d 的 exit 没有 ent"%s)
            elif cur!=s: bad5.append("exit s%d≠打开的 s%d"%(s,cur))
            else: cur=None
    if cur is not None: bad5.append("流尾 s%d 未闭合"%cur)
    ck("W5 括号平衡：ent/exit 严格交替、无嵌套、无孤儿",len(bad5)==0,
       "违例 %d（%s）"%(len(bad5),"／".join(bad5[:3]) or "无"))
    ivbk=[i_bk[s] for s in withiv]
    def exid(b): return (b["exit"]["id"]+"/"+str(b["exit"]["c"])) if b["exit"] else "noExit"
    def entf(b,k): return b["ent"][k] if b["ent"] else "noEnt"
    print("     强制趟出口："+json.dumps(hist([exid(b) for b in ivbk])))
    print("     强制趟分支走向合计："+json.dumps(hist([x for b in ivbk for x in obs(b)])))
    print("     强制趟置位站合计："+json.dumps(hist([e["ph"] for b in ivbk for e in b["set"]],"s"))
          +"　★bit0 站 "+BIT0PH+" 命中 "+str(sum(1 for b in ivbk for e in b["set"] if e["ph"]==BIT0PH))+" 笔")
    segc=collections.Counter()
    for b in ivbk:
        if not b["ent"]: continue
        m=hi(b["ent"]); segc[str(m["early"] or ("match" if m["match"] else "seg"))]+=1
    print("     模型侧段落："+json.dumps(dict(segc))
          +"　★匹配腿 B19D 命中 "+str(sum(1 for b in ivbk if "B19D1" in obs(b)))
          +"／走到过 B19D 这一判 "+str(sum(1 for b in ivbk if any(x in ("B19D0","B19D1") for x in obs(b))))+" 笔")
    print("     $1a 直方："+json.dumps(hist([entf(b,"s1a") for b in ivbk],"a"))
          +"  $19 直方："+json.dumps(hist([entf(b,"s19") for b in ivbk],"b")))
    # W1b 反向牙：基线天然高段为 0 ⇒ 强制臂里任何一笔"观测首笔＝B1550"的括号都必须带 iv 标记
    headNoIv=[s2 for s2 in i_order if i_bk[s2]["ent"] and obs(i_bk[s2])[:1]==["B1550"] and not i_bk[s2]["iv"]]
    ck("W1b 反向牙：观测首笔＝B1550 的括号全部带 iv 标记（天然高段为 0⇒落穿高段必来自干预）",
       len(headNoIv)==0,"首笔 B1550 却没 iv 标记的括号 %d（s=%s）"%(len(headNoIv),headNoIv[:5]),len(withiv)==0)
    PIN["bands"][str(bi)]={"ivEvents":len(i_ivs),"bracketsIv":len(withiv),"w1bBad":len(headNoIv),"w2bad":len(bad2),
      "w3bad":len(bad3),"w4sameAsCounterfactual":same,"w5bad":len(bad5),
      "exitHist":hist([exid(b) for b in ivbk]),
      "legHist":hist([x for b in ivbk for x in obs(b)]),
      "setHist":hist([e["ph"] for b in ivbk for e in b["set"]],"s"),
      "bit0":sum(1 for b in ivbk for e in b["set"] if e["ph"]==BIT0PH),
      "matchLeg":sum(1 for b in ivbk if "B19D1" in obs(b)),
      "sawLeg":sum(1 for b in ivbk if any(x in ("B19D0","B19D1") for x in obs(b))),
      "aHist":hist([entf(b,"s1a") for b in ivbk],"a"),
      "bHist":hist([entf(b,"s19") for b in ivbk],"b"),
      "baseBrackets":len(b_order),"baseIv":len(b_ivs),"naturalHi":natHi}
    return b_lines
def targetarm(bi,b_lines):
    t_lines,t_bk,t_order,t_ivs=ivstream(os.path.join(RUN,"tvb%d.jsonl"%bi))
    bb_map=baseBrMap(b_lines)
    tf=[e["f"] for e in t_ivs]
    print("\n== band%d 靶臂：目标帧 %s，实际 iv 事件 %d 笔 =="%(bi,tf,len(t_ivs)))
    if not t_ivs:
        ck("W6 靶臂至少产生一笔干预",False,"目标帧 %s 但 iv=0"%tf); return
    k=next(idx for idx,(_,e) in enumerate(t_lines) if e.get("t")=="iv")
    n=min(k,len(b_lines)); iv0=t_ivs[0]
    # [P5b81 量具自纠] 干预钩在 ph$0b155 决策点上，iv 事件行排在 orig 之后 ⇒ 被干预的那一笔 B155
    # 走向行本身落在"首个 iv 之前"的前缀里。所以 W6a 的正确判据不是逐字节全同，而是
    # 「前缀唯一差异＝被干预的那一笔 B155，且只差 taken/c 两个字段」。
    def br155(e): return e.get("t")=="br" and e.get("id")=="B155" and e.get("s")==iv0["s"]
    def dfields(i):
        a,b=t_lines[i][1],b_lines[i][1]
        return sorted(kk for kk in (set(a)|set(b)) if a.get(kk)!=b.get(kk))
    diffs=[i for i in range(n) if t_lines[i][1]!=b_lines[i][1]]
    allowed=[i for i in diffs if br155(t_lines[i][1]) and br155(b_lines[i][1])]
    fieldbad=[(i,dfields(i)) for i in allowed if set(dfields(i))-{"taken","c"}]
    other=[i for i in diffs if i not in allowed]
    pre_same=(len(allowed)==1 and not other and not fieldbad)
    ck("W6a 靶臂前缀≡基线，唯一差异＝被干预那一笔 B155 走向行（到首个 iv 之前共 "+str(n)+" 行）",pre_same,
       "首个 iv 在第 %d 行；前 %d 行差异 %d（允许 %d／越界 %d／字段越界 %s）"
       %(k,n,len(diffs),len(allowed),len(other),fieldbad[:2] or "无"),n==0)
    if not pre_same:
        for j in range(min(len(t_lines),len(b_lines))):
            if t_lines[j][1]!=b_lines[j][1] and j not in allowed:
                print("     首处越界差异 第%d 行\n       靶臂 %s\n       基线 %s"%(j,t_lines[j][0],b_lines[j][0])); break
    iv=t_ivs[0]; s=iv["s"]; tb=t_bk[s]
    bb=bb_map.get(s)
    ck("W6b 同一括号：基线在此走 B1551（跳低槽段），靶臂走 B1550（落穿高段）",
       bb is not None and bb[:1]==["B1551"] and obs(tb)[:1]==["B1550"],
       "基线该括号 %s／靶臂 %s"%(bb,obs(tb)[:1]))
    entbase=None
    for _,e in b_lines:
        if e.get("t")=="ent" and e["s"]==s: entbase=e; break
    ck("W6c 该括号入口现场 ent 与基线逐字段相同＝单变量（只有分支方向不同）",
       entbase is not None and json.dumps(entbase,sort_keys=True)==json.dumps(tb["ent"],sort_keys=True),
       "ent 比较 "+("全同" if (entbase and json.dumps(entbase,sort_keys=True)==json.dumps(tb["ent"],sort_keys=True)) else "不同"))
    bad=replay(tb,hi(tb["ent"]))
    ck("W6d 靶臂该括号逐笔≡独立高段模型",len(bad)==0,"／".join(bad) or "全同")
    ml=lo(tb["ent"])
    print("     反证（同现场低段模型）出口 "+ml["exit"]+"/C="+str(ml["c"])+" 路径 "+",".join(ml["path"]))
    print("     强制观测         出口 "+tb["exit"]["id"]+"/C="+str(tb["exit"]["c"])+" 路径 "+",".join(obs(tb)))
    PIN["bands"][str(bi)]["target"]={"frames":tf,"prefixLines":n,"prefixSame":pre_same,
      "prefixDiff":len(diffs),"prefixAllowed":len(allowed),"prefixOther":len(other),"prefixFieldBad":len(fieldbad),
      "baseBrB155":bb[:1] if bb else None,"entSame":bool(entbase and json.dumps(entbase,sort_keys=True)==json.dumps(tb["ent"],sort_keys=True)),
      "w6dbad":len(bad),"cfExit":ml["exit"]+"/"+str(ml["c"]),"obsExit":tb["exit"]["id"]+"/"+str(tb["exit"]["c"])}
kept={}
for bi in BANDS:
    kept[bi]=bandpair(bi)
if os.path.exists(os.path.join(RUN,"tvb0.jsonl")): targetarm(0,kept[0])
print("\n== 跨带合并 ==")
BB=PIN["bands"]
print("  iv 事件合计 "+str(sum(BB[b]["ivEvents"] for b in BB)))
print("  bit0 站 "+BIT0PH+" 命中合计 "+str(sum(BB[b]["bit0"] for b in BB)))
print("  匹配腿 B19D 命中合计 "+str(sum(BB[b]["matchLeg"] for b in BB))
      +"／走到过 B19D 判 "+str(sum(BB[b]["sawLeg"] for b in BB)))
print("  天然高段（基线 $1a>=4）合计 "+str(sum(BB[b]["naturalHi"] for b in BB))+"＝0 时高段只有强制样本")
print("OBS= "+json.dumps(OBS,ensure_ascii=False))
print("FAILtags= "+json.dumps(FAIL,ensure_ascii=False))
if PDUMP: open(PDUMP,"w",encoding="utf-8").write(json.dumps(PIN,ensure_ascii=False,indent=1,sort_keys=True)+"\n")
if PINP:
    want=json.load(open(PINP,encoding="utf-8"))
    if json.dumps(want,sort_keys=True)!=json.dumps(PIN,sort_keys=True):
        print("FAIL 读数钉档漂移"); sys.exit(1)
    print("PASS 钉档零漂移")
sys.exit(1 if FAIL else 0)
