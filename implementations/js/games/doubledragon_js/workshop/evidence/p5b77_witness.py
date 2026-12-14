#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b77 证人（跨带推广）：把 P5b76 的八族判据在带 1/2/3 上各判一遍，再加一条只属于"跨带"这个命题的牙。

与已入库的 evidence/p5b76_witness.py 的关系（P5b76 那件被 p5b76_checksums.txt 钉住 ⇒ 不回改，本件是平移不是编辑）：
  判据族 1:1 平移（A 拷贝保真／A.meta69／B 现场／C 前缀全等／D 路由本体／E 计数器恒等／F 窗口体兄弟签名／
  G 残差三段＋K/T 纯 θ／H 同帧其余槽／I 空腿逐字节），**语义一字不改**；差异只有三处：
    ① A.copy 的钉档标签由 `b0.*` 改成 `b{带}.*`（本批判的是带 1/2/3，不是带 0）；
    ② 一个 RUN 目录里放三条带 12 份产物 ⇒ 文件名带带号前缀（b1_base.jsonl／b1_V25.jsonl／…）；
    ③ 新增 **J.batch**：三带 × 三腿的结论**符号模式**必须一致
       （to1 ⇒ 窗口 +1 且 `winOpen12` +1 且 `earlyBpl` −1；to0 全部反号；空腿 ⇒ 全零且 jsonl 与基线同哈希；
        任何一带任何一腿出现"干预帧之前有残差"直接算模式违例）。
       这条是"跨带"这个新命题自己的牙——缺了它，本件只是把三次单带读数并排打印，
       任何一带真翻转反了方向也照样"每带各自全绿"。

同一性排除与 P5b76 完全相同（观察通道记账，不是机器行为）：`s`／`ws`／`consumed`／`dseq`；
锚点 R 的 `raw` **必须**不同（正是要观测的东西），单独判 B.rseq.leg，不计入残差。

干预腿的流**不是 golden**：与 p5b69/p5b70 已发表钉档本来就不该吻合，本件把"跨批证人 metaDiff 非空"
当作干预腿的身份标记发表，不当失败。

用法: python3 evidence/p5b77_witness.py <RUN_DIR> [--bands 1,2,3]
             [--pin evidence/p5b77_pin_legs.json] [--pindump 输出]
"""
import json,sys,os,hashlib,collections

DROP=("s","ws","consumed","dseq")
HERE=os.path.dirname(os.path.abspath(__file__))
def jl(p): return [json.loads(l) for l in open(p,encoding="utf-8")]
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
def canon(e,drop_extra=()):
    return json.dumps({k:v for k,v in e.items() if k not in DROP and k not in drop_extra},
                      sort_keys=True,ensure_ascii=False)
hx=lambda v:"-" if v is None else "0x%02x"%v
def ms(A): return collections.Counter(A)
def sig_v(e): return (e["t"],e["fam"],e["slot"],e["site"],e["mn"],e["md"])

def evaluate(RUN,bands=(1,2,3),W=None):
    W=W or os.path.abspath(os.path.join(HERE,".."))
    SPEC=json.load(open(os.path.join(HERE,"p5b77_legs.json"),encoding="utf-8"))
    want={}
    with open(os.path.join(W,"evidence","p5b75_checksums.txt"),encoding="utf-8") as f:
        for ln in f:
            if ln.startswith("input:"):
                _,h,p=ln.split(); want[os.path.basename(p)]=h
    fails=[]; out=[]; pins={}; pat=[]
    def chk(ok,tag,msg=""):
        if not ok: fails.append(tag+("("+msg+")" if msg else ""))
        return ok
    for band in bands:
        BL="b%d_base"%band
        base=jl(os.path.join(RUN,BL+".jsonl"))
        bjson=json.load(open(os.path.join(RUN,BL+".json"),encoding="utf-8"))
        # ── A 拷贝保真（本批新增的带 ⇒ 必须先证明拷贝没改坏那一带的机器）──
        for f_,tag in ((".jsonl","b%d.jsonl"%band),(".json","b%d.json"%band)):
            p=os.path.join(RUN,BL+f_)
            chk(sha(p)==want[tag],"A.copy.%d.%s"%(band,tag),
                "got %s want %s"%(sha(p)[:12],want[tag][:12]))
        chk(not bjson["metaDiff"],"A.meta69.%d"%band,json.dumps(bjson["metaDiff"],ensure_ascii=False))
        out.append("带 %d A 拷贝保真：基线腿两件 sha256 %s（与 P5b70/P5b75 同一份钉档）；p5b69 跨批证人 diff %s"%(
            band,"全 SAME" if not [x for x in fails if x.startswith("A.copy.%d."%band)] else "★失配",
            "空" if not bjson["metaDiff"] else "非空"))
        keytab={}
        for e in base:
            if e["t"]=="O": keytab.setdefault((e["chain"],e["idx"]),(e["handler"],e["tgt"]))
        O=[e for e in base if e["t"]=="O"]; 
        Vsib=collections.defaultdict(list)
        for e in base:
            if e["t"]=="V" and not e["rmwRead"] and e.get("ws") is not None: Vsib[e["ws"]].append(e)
        def sibling_sig(chain,idx):
            sigs=[tuple(sorted(sig_v(e) for e in Vsib.get(o["s"],[])))
                  for o in O if o["chain"]==chain and o["idx"]==idx]
            u=set(sigs)
            return (sigs[0] if len(u)==1 else None), len(sigs), len(u)
        for spec in SPEC[str(band)]:
            name=spec["name"]; f=spec["f"]; slot=spec["slot"]; mode=spec["mode"]
            tagp="%d·%s"%(band,name)
            LP=os.path.join(RUN,"b%d_%s.jsonl"%(band,name)); LJ=os.path.join(RUN,"b%d_%s.json"%(band,name))
            MJ=os.path.join(RUN,"b%d_%s.mut.json"%(band,name))
            if not os.path.exists(LP): out.append("!! 缺腿 "+tagp); fails.append("A.leg."+tagp); continue
            leg=jl(LP); ljson=json.load(open(LJ,encoding="utf-8")); mut=json.load(open(MJ,encoding="utf-8"))
            P=mut.get("poke") or {}
            chk(mut.get("spec")=={"f":f,"slot":slot,"mode":mode},"B.spec."+tagp,json.dumps(mut.get("spec")))
            chk(bool(P),"B.hit."+tagp,"mutlog 没 poke ⇒ 采集器没到站")
            if not P: continue
            chk(P["f"]==f and P["slot"]==slot,"B.at."+tagp,json.dumps({k:P[k] for k in ("f","slot")}))
            want_post=(P["pre"]|0x80)&0xff if mode=="to1" else P["pre"]&0x7f
            chk(P["post"]==want_post,"B.value."+tagp,"pre=0x%02x post=0x%02x"%(P["pre"],P["post"]))
            inert=1 if P["pre"]==P["post"] else 0
            chk(P["inert"]==inert,"B.inertflag."+tagp)
            # 与 p5b76 第 95/96 行逐字同形。本件首版多写了一条方向相反的守卫（把"to0 腿"要求成 bit7=0）
            # ⇒ 三条 to0 实体腿当场判红；这条自纠登记在证据文 §量具自纠。
            chk(mode=="to0" or (P["pre"]&0x80)==0,"B.precond."+tagp,"to1 腿必须选 bit7=0 的基线读")
            chk(mode=="to1" or (P["pre"]&0x80)!=0 or inert,"B.precond."+tagp,"to0 腿必须选 bit7=1 的基线读")
            R=P.get("restore") or {}
            chk(bool(R),"B.restore."+tagp)
            chk(R.get("cur")==P["post"],"B.clobber."+tagp,"还原点现值 0x%s != 干预写入 0x%s"%(hx(R.get("cur")),hx(P["post"])))
            chk(R.get("restorePh")=="ph$18086","B.restoreph."+tagp,R.get("restorePh","-"))
            chk(R.get("clobber")==(1 if R.get("cur")!=P["post"] else 0),"B.clobberflag."+tagp,
                "mutlog 自报 clobber=%s 与现场 cur=0x%s/post=0x%s 不自洽"%(R.get("clobber"),hx(R.get("cur")),hx(P["post"])))
            chk(R.get("intrInside")==0,"B.nmi."+tagp,"poke 窗口内进了 %s 次中断"%R.get("intrInside"))
            aB=[e for e in base if e["s"]==P["rEventS"] and e["t"]=="R"]
            aL=[e for e in leg  if e["s"]==P["rEventS"] and e["t"]=="R"]
            chk(len(aB)==1 and aB[0]["chain"]=="C12" and aB[0]["raw"]==P["pre"],"B.rseq.base."+tagp,json.dumps(aB[:1]))
            chk(len(aL)==1 and aL[0]["raw"]==P["post"],"B.rseq.leg."+tagp,
                "干预腿同一 s 的 R 必须记翻位后的值（口径①）: "+json.dumps(aL[:1]))
            pB=[(e["s"],canon(e)) for e in base if e["s"]<P["rEventS"]]
            pL=[(e["s"],canon(e)) for e in leg  if e["s"]<P["rEventS"]]
            chk(pB==pL,"C.prefix."+tagp,"poke 之前的流出现差异 ⇒ 不是单变量")
            idx=P["pre"]&0x7f
            oB=[e for e in base if e["t"]=="O" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
            oL=[e for e in leg  if e["t"]=="O" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
            xB=[e for e in base if e["t"]=="X" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
            xL=[e for e in leg  if e["t"]=="X" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
            expB,expL=(1,0) if mode=="to0" else (0,1)
            if inert: expB=expL=len(oB)
            chk(len(oB)==expB and len(oL)==expL,"D.route."+tagp,
                "窗口数 基线 %d→干预 %d（期望 %d→%d）"%(len(oB),len(oL),expB,expL))
            chk(len(xB)==expB and len(xL)==expL,"D.close."+tagp,"闭合事件数 基线 %d→干预 %d"%(len(xB),len(xL)))
            w=oL[0] if (mode=="to1" and oL) else (oB[0] if (mode=="to0" and oB) else None)
            if w is not None:
                chk(w["idx"]==idx,"D.idx."+tagp,"窗口 idx %s != 基线低 7 位 %s"%(w["idx"],idx))
                chk((w["handler"],w["tgt"])==keytab.get(("C12",idx)),"D.key."+tagp,
                    "窗口目标 %s 与基线 (C12,%d) 键表 %s 不符"%(w["handler"],idx,keytab.get(("C12",idx))))
            chk(ljson["meta"]["windows"]["unclosedAtEnd"]==0,"D.unclosed."+tagp)
            wb,wl=bjson["wstat"],ljson["wstat"]; mb=ljson["meta"]["windows"]
            dl=lambda a,b,k:int(b.get(k,0))-int(a.get(k,0))
            sg=0 if inert else (1 if mode=="to1" else -1)
            rows=[("winOpen12",sg),("close12ok",sg),("earlyBpl",-sg),("bpl12Taken",-sg),
                  ("jsr12",0),("head12",0),("rts12",0),("post12",0),("closeNoMatch12",0),("rtsNoCtx",0)]
            bad=["%s %+d(期望%+d)"%(k,dl(wb,wl,k),e) for k,e in rows if dl(wb,wl,k)!=e]
            chk(not bad,"E.wstat."+tagp," ".join(bad))
            mw=bjson["meta"]["windows"]
            bad=["windows.%s %+d(期望%+d)"%(k,dl(mw,mb,k),e) for k,e in
                 (("c12",sg),("total",sg),("c6",0),("winC12",sg),("win",sg)) if dl(mw,mb,k)!=e]
            chk(not bad,"E.meta."+tagp," ".join(bad))
            vsB=ms([sig_v(e) for e in base if e["t"]=="V" and not e["rmwRead"] and e.get("ws") in {o["s"] for o in oB}])
            vsL=ms([sig_v(e) for e in leg  if e["t"]=="V" and not e["rmwRead"] and e.get("ws") in {o["s"] for o in oL}])
            sib,n,kinds=sibling_sig("C12",idx)
            chk(n>0 and kinds==1,"F.sibling."+tagp,
                "键 (C12,%d) 的 %d 个兄弟窗口有 %d 种窗口体签名 ⇒ 无先验预测可用"%(idx,n,kinds))
            pred=ms(sib) if sib is not None else ms([])
            inner=(vsL-vsB) if mode=="to1" else (vsB-vsL)
            # 兄弟签名预测只适用于**有窗口的一侧**：空腿两侧都没有窗口 ⇒ 窗口体差必须是空集。
            # （p5b76 的带 0 空腿恰好落在窗口体本就为空的键 (C12,25) 上，这个缺陷没露头；
            #   本批带 2 的空腿落在 ang 键 (C12,18) 上才把它逼出来。）
            if inert:
                chk(inner==ms([]),"F.inner."+tagp,"空腿两侧都没有窗口，却出现窗口体差 %s"%dict(inner))
            else:
                chk(inner==pred,"F.inner."+tagp,"窗口体差 %s != 兄弟签名 %s"%(dict(inner),dict(pred)))
            rem=ms([canon(e,("raw",) if e["t"]=="R" and e["s"]==P["rEventS"] else ()) for e in base])
            add=ms([canon(e,("raw",) if e["t"]=="R" and e["s"]==P["rEventS"] else ()) for e in leg])
            minus=rem-add; plus=add-rem
            minus-=ms([canon(e) for e in base if e["t"]=="R" and e["s"]==P["rEventS"]])
            plus-=ms([canon(e) for e in leg  if e["t"]=="R" and e["s"]==P["rEventS"]])
            fo=lambda c: json.loads(c)["f"]
            before=[c for c in minus+plus if fo(c)<f]
            samewf=[c for c in minus+plus if fo(c)==f]
            after=[c for c in minus+plus if fo(c)>f]
            chk(not before,"G.before."+tagp,"%d 笔差异出现在干预帧之前"%len(before))
            keyf=lambda e: json.dumps({k:v for k,v in e.items() if k!="ang"},sort_keys=True)
            ktm=[json.loads(c) for c in minus if json.loads(c)["t"] in ("K","T")]
            ktp=[json.loads(c) for c in plus  if json.loads(c)["t"] in ("K","T")]
            cm=ms([keyf(e) for e in ktm]); cp=ms([keyf(e) for e in ktp])
            gm=collections.defaultdict(list); gp=collections.defaultdict(list)
            for e in ktm: gm[keyf(e)].append(e["ang"])
            for e in ktp: gp[keyf(e)].append(e["ang"])
            ktang=sorted({(json.loads(k)["f"],json.loads(k)["slot"],tuple(sorted(a)),
                           tuple(sorted(gp.get(k,[])))) for k,a in gm.items()} |
                         {(json.loads(k)["f"],json.loads(k)["slot"],tuple(sorted(gm.get(k,[]))),
                           tuple(sorted(a))) for k,a in gp.items() if k not in gm})
            chk(cm==cp,"G.ktshape."+tagp,"K/T 次生差异按去 θ 键不配对：基线侧 %d 腿侧 %d"%(sum(cm.values()),sum(cp.values())))
            chk(all(len(a)==len(b) and list(a)!=list(b) for _,_,a,b in ktang),"G.kttheta."+tagp,
                "θ 成对里出现笔数不等或两侧同值："+json.dumps(ktang))
            chk(all(f>P["f"] for f,_,_,_ in ktang),"G.ktframe."+tagp,"θ 变化出现在干预帧之前/同帧")
            col=[]
            for t in range(7):
                if t==slot: continue
                for ch in ("C12","C6"):
                    for tt in ("R","O"):
                        nB=sum(1 for e in base if e["t"]==tt and e.get("chain")==ch and e["f"]==f and e["slot"]==t)
                        nL=sum(1 for e in leg  if e["t"]==tt and e.get("chain")==ch and e["f"]==f and e["slot"]==t)
                        if nB!=nL: col.append("%s%s s%d %d->%d"%(tt,ch,t,nB,nL))
            chk(not col,"H.collateral."+tagp," ".join(col))
            same_sha=None
            if inert:
                same_sha=(open(os.path.join(RUN,BL+".jsonl"),"rb").read()==open(LP,"rb").read())
                chk(same_sha,"I.inert."+tagp,"写入同值的腿事件流不逐字节相同 ⇒ 干预机械本身有副作用")
                chk(sha(os.path.join(RUN,BL+".jsonl"))==sha(LP),"I.inertsha."+tagp,
                    "空腿与基线的 jsonl sha256 不同（哈希级形式）")
            pat.append((band,name,mode,inert,len(oL)-len(oB),dl(wb,wl,"winOpen12"),dl(wb,wl,"earlyBpl"),
                        len(before),sum((vsL-vsB).values())-sum((vsB-vsL).values())))
            pins[tagp]={"band":band,"poke":{"f":f,"slot":slot,"mode":mode,"pre":P["pre"],"post":P["post"],
                        "rEventS":P["rEventS"],"clobber":R.get("clobber"),"intrInside":R.get("intrInside")},
                        "route":{"base":len(oB),"leg":len(oL),"idx":idx,
                                 "handler":(w or {}).get("handler"),"tgt":(w or {}).get("tgt")},
                        "inner":{"base":sorted(vsB.items()),"leg":sorted(vsL.items()),"pred":sorted(pred.items()),
                                 "siblings":n,"kinds":kinds},
                        "resid":{"before":len(before),"same_frame":len(samewf),"after":len(after),
                                 "kt_theta_pairs":[[q,s2,list(t1),list(t2)] for q,s2,t1,t2 in ktang]},
                        "wstat_delta":{k:dl(wb,wl,k) for k,_ in rows},
                        "meta_delta":{k:dl(mw,mb,k) for k in ("c12","c6","total")},
                        "meta69_nonempty":bool(ljson["metaDiff"]),
                        "stream_sha":sha(LP),"inert_stream_same":same_sha}
            out.append("  %-10s f%-5d s%d %-3s 读 raw 0x%02x→0x%02x  窗口 %d→%d %-24s 窗口体 V %+d  "
                       "残差 前%d/同帧%d/后%d  θ 对 %d  meta69%s"%(
                tagp,f,slot,mode,P["pre"],P["post"],len(oB),len(oL),(w or {}).get("handler") or "-",
                sum((vsL-vsB).values())-sum((vsB-vsL).values()),len(before),len(samewf),len(after),
                len(ktang),"非空" if ljson["metaDiff"] else "空"))
    # ── J.batch：跨带符号模式（本批唯一的新命题，自己得有牙）───────────────────
    want_pat={"to1":(1,1,-1),"to0":(-1,-1,1)}
    bad=[]
    for band,name,mode,inert,dr,dw,de,before,inner in pat:
        if inert:
            if (dr,dw,de)!=(0,0,0): bad.append("%d·%s 空腿计数非零"%(band,name))
        elif (dr,dw,de)!=want_pat[mode]:
            bad.append("%d·%s %s 模式 (%+d,%+d,%+d) ≠ 期望 %s"%(band,name,mode,dr,dw,de,want_pat[mode]))
        if before: bad.append("%d·%s 干预帧之前有 %d 笔残差"%(band,name,before))
    for mode in ("to1","to0"):          # 覆盖率：两个方向都必须三带各有实体腿，否则"跨带"是空话
        have={b for b,_n,m,i,_d1,_d2,_d3,_b4,_i5 in pat if m==mode and i==0}
        if have!={1,2,3}: bad.append("%s 腿覆盖带 %s ≠ {1,2,3}"%(mode,sorted(have)))
    chk(not bad,"J.batch"," ".join(bad))
    out.append("J.batch 跨带符号模式：to1 ⇒ 窗口/winOpen12 +1 且 earlyBpl −1、to0 反号、空腿全零；"
               "三带 × 两种方向全覆盖 ⇒ %s"%("PASS" if not [x for x in fails if x.startswith("J.batch")] else "FAIL"))
    return fails,out,pins

if __name__=="__main__":
    RUN=sys.argv[1]
    bands=(1,2,3)
    if "--bands" in sys.argv: bands=tuple(int(x) for x in sys.argv[sys.argv.index("--bands")+1].split(","))
    pin=None; dump=None
    if "--pin" in sys.argv: pin=json.load(open(sys.argv[sys.argv.index("--pin")+1],encoding="utf-8"))
    if "--pindump" in sys.argv: dump=sys.argv[sys.argv.index("--pindump")+1]
    fails,out,pins=evaluate(RUN,bands=bands)
    if pin is not None:
        for name,p in pins.items():
            if json.dumps(pin.get(name),sort_keys=True,ensure_ascii=False)!=json.dumps(p,sort_keys=True,ensure_ascii=False):
                fails.append("PIN.drift."+name)
    print("\n".join(out))
    if dump: json.dump(pins,open(dump,"w",encoding="utf-8"),ensure_ascii=False,indent=1,sort_keys=True)
    print("FAILtags=",sorted(set(fails)))
    print("FAIL=",len(fails))
    sys.exit(1 if fails else 0)
