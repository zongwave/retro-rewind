#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b76 干预实验证人：逐腿把「bit7 单变量翻转 ⇒ 路由翻转」拆成八条可独立证伪的判据。

射程（写在这里防止越界解读）：
  · 本件判的是**观测带 0（tape_play1 f3227-6000）内、C12 扫描链上、槽 0 上**四个定点干预的因果读数；
    外加一条「写入同值」的空腿作为「干预机械本身零副作用」的反证控制。
  · 事件流由 tools/p5b76_bit7_intervene.js 采集；基线腿必须先与 P5b70 入库钉档逐字节相同，
    否则「拷贝没改坏机器」不成立，本件所有读数一律作废（A 组判据）。
  · 干预腿的事件流**不是 golden**：它们与 p5b69/p5b75 的已发表钉档本来就不该吻合，
    本件把「跨批证人 metaDiff 非空」当作干预腿的身份标记来发表，而不是当失败。

同一性口径（四条排除，都是观察通道自己的记账，不是机器行为）：
  s        事件序号：插入/删除一笔会让后续全体移位
  ws       事件所属窗口的 s：同上
  consumed P5b70 的 pending.i43 消费标记：干预那一趟 RAM 现值≠登记 post ⇒ 少一次 "R"（文件头口径③）
  dseq     「最近一次 def」的 def 计数器读数：少执行一条指令就整体位移 1
  锚点 R 的 raw：这一项**必须**不同（正是要观测的东西），单独判，不当残差。
"""
import json,sys,os,hashlib,collections

DROP=("s","ws","consumed","dseq")
LEGS=[  # 名称, 帧, 槽, 模式, 选站依据（全部取自 P5b70 已钉基线流，不凭空挑帧）
 ("U_land",3760,0,"to0","基线该趟 raw=0x99(bit7=1)→路由到 rts_lander_82f4；翻成 0x19"),
 ("V_land",3758,0,"to1","基线该趟 raw=0x19(bit7=0)=缺口；翻成 0x99；与 U_land 只差一帧、低 7 位同为 25"),
 ("U_ang", 3360,0,"to0","基线该趟 raw=0x92→typepos_jsr_stub_8283（窗口内恰一笔 ang 写）"),
 ("V_ang", 3797,0,"to1","基线该趟 raw=0x12=缺口，低 7 位 18 的键在基线有 54 次路由样本"),
 ("N_inert",3758,0,"to0","空腿：基线该趟本就 bit7=0 ⇒ 写入同值 ⇒ 全流必须逐字节不变"),
]
H5=lambda v:"ph$%05x"%v if isinstance(v,int) else v
def canon(e,drop_extra=()):
    d={k:v for k,v in e.items() if k not in DROP and k not in drop_extra}
    return json.dumps(d,sort_keys=True,ensure_ascii=False)
def loadjl(p): return [json.loads(l) for l in open(p,encoding="utf-8")]
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
hx=lambda v:"-" if v is None else "0x%02x"%v
def ms(A): return collections.Counter(A)
def sig_v(e): return (e["t"],e["fam"],e["slot"],e["site"],e["mn"],e["md"])

def evaluate(RUN,pinout=None,W=""):
    fails=[]; out=[]; pins={}
    def chk(ok,tag,msg=""):
        if not ok: fails.append(tag+("("+msg+")" if msg else ""))
        return ok
    base=loadjl(os.path.join(RUN,"baseline.jsonl"))
    bjson=json.load(open(os.path.join(RUN,"baseline.json"),encoding="utf-8"))
    # ── A 拷贝保真：基线腿必须逐字节复现 P5b70 入库钉档 ─────────────────────────
    want={}
    with open(os.path.join(W,"evidence","p5b75_checksums.txt"),encoding="utf-8") as f:
        for ln in f:
            if ln.startswith("input:"):
                _,h,p=ln.split(); want[os.path.basename(p)]=h
    for f,tag in (("baseline.jsonl","b0.jsonl"),("baseline.json","b0.json")):
        p=os.path.join(RUN,f)
        chk(sha(p)==want[tag],"A.copy."+tag,"got %s want %s"%(sha(p)[:12],want[tag][:12]))
    out.append("A 拷贝保真：基线 jsonl/json 与 P5b70 钉档 %s"%
               ("两件 sha256 全 SAME（干预读数才有地基）"
                if not [x for x in fails if x.startswith("A.copy")] else "★失配 ⇒ 本批全部读数作废"))
    # 基线自身：p5b69 跨批证人必须仍然吻合（证明本件读的确实是那条流）
    chk(not bjson["metaDiff"],"A.meta69",json.dumps(bjson["metaDiff"],ensure_ascii=False))
    # ── 从基线导出的两样东西：路由键表 + 兄弟窗口的窗口体签名 ───────────────────
    keytab={}
    for e in base:
        if e["t"]=="O": keytab.setdefault((e["chain"],e["idx"]),(e["handler"],e["tgt"]))
    O=[e for e in base if e["t"]=="O"]; X=[e for e in base if e["t"]=="X"]
    Vsib=collections.defaultdict(list)
    for e in base:
        if e["t"]=="V" and not e["rmwRead"] and e.get("ws") is not None: Vsib[e["ws"]].append(e)
    def sibling_sig(chain,idx):
        sigs=[]
        for o in O:
            if o["chain"]==chain and o["idx"]==idx: sigs.append(tuple(sorted(sig_v(e) for e in Vsib.get(o["s"],[]))))
        u=set(sigs)
        return (sigs[0] if len(u)==1 else None), len(sigs), len(u)
    R12=[e for e in base if e["t"]=="R" and e["chain"]=="C12"]
    for name,f,slot,mode,note in LEGS:
        LP=os.path.join(RUN,name+".jsonl"); LJ=os.path.join(RUN,name+".json")
        MJ=os.path.join(RUN,name+".mut.json")
        if not os.path.exists(LP): out.append("!! 缺腿 "+name); fails.append("A.leg."+name); continue
        leg=loadjl(LP); ljson=json.load(open(LJ,encoding="utf-8")); mut=json.load(open(MJ,encoding="utf-8"))
        P=mut.get("poke") or {}
        # ── B 干预现场 ──
        chk(mut.get("spec")=={"f":f,"slot":slot,"mode":mode},"B.spec."+name,json.dumps(mut.get("spec")))
        chk(bool(P),"B.hit."+name,"mutlog 没 poke ⇒ 采集器没到站"); 
        if not P: continue
        chk(P["f"]==f and P["slot"]==slot,"B.at."+name,json.dumps({k:P[k] for k in ("f","slot")}))
        want_post=(P["pre"]|0x80)&0xff if mode=="to1" else P["pre"]&0x7f
        chk(P["post"]==want_post,"B.value."+name,"pre=0x%02x post=0x%02x"%(P["pre"],P["post"]))
        inert=1 if P["pre"]==P["post"] else 0
        chk(P["inert"]==inert,"B.inertflag."+name)
        chk(mode=="to0" or (P["pre"]&0x80)==0,"B.precond."+name,"to1 腿必须选 bit7=0 的基线读")
        chk(mode=="to1" or (P["pre"]&0x80)!=0 or inert,"B.precond."+name,"to0 腿必须选 bit7=1 的基线读")
        R=P.get("restore") or {}
        chk(bool(R),"B.restore."+name)
        chk(R.get("cur")==P["post"],"B.clobber."+name,"还原点现值 0x%02x != 干预写入 0x%02x"%(R.get("cur",-1),P["post"]))
        chk(R.get("restorePh")=="ph$18086","B.restoreph."+name,R.get("restorePh","-"))
        chk(R.get("clobber")==(1 if R.get("cur")!=P["post"] else 0),"B.clobberflag."+name,
            "mutlog 自报 clobber=%s 与现场读数 cur=0x%s/post=0x%s 不自洽"%(
                R.get("clobber"),hx(R.get("cur")),hx(P["post"])))
        chk(R.get("intrInside")==0,"B.nmi."+name,"poke 窗口内进了 %s 次中断 ⇒ 单变量性不成立"%R.get("intrInside"))
        aB=[e for e in base if e["s"]==P["rEventS"] and e["t"]=="R"]
        aL=[e for e in leg if e["s"]==P["rEventS"] and e["t"]=="R"]
        chk(len(aB)==1 and aB[0]["t"]=="R" and aB[0]["chain"]=="C12" and aB[0]["raw"]==P["pre"],
            "B.rseq.base."+name,json.dumps(aB[:1]))
        chk(len(aL)==1 and aL[0]["t"]=="R" and aL[0]["raw"]==P["post"],
            "B.rseq.leg."+name,"干预腿同一 s 的 R 必须记翻位后的值（口径①）: "+json.dumps(aL[:1]))
        # ── C 前缀全等（s<rEventS 一段，连 s 一起比）──
        pB=[(e["s"],canon(e)) for e in base if e["s"]<P["rEventS"]]
        pL=[(e["s"],canon(e)) for e in leg if e["s"]<P["rEventS"]]
        chk(pB==pL,"C.prefix."+name,"poke 之前的流出现差异 ⇒ 不是单变量")
        # ── D 路由本体 ──
        idx=P["pre"]&0x7f
        oB=[e for e in base if e["t"]=="O" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
        oL=[e for e in leg if e["t"]=="O" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
        xB=[e for e in base if e["t"]=="X" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
        xL=[e for e in leg if e["t"]=="X" and e["chain"]=="C12" and e["f"]==f and e["slot"]==slot]
        expB,expL=(1,0) if mode=="to0" else (0,1)
        if inert: expB=expL=len(oB)
        chk(len(oB)==expB and len(oL)==expL,"D.route."+name,"窗口数 基线 %d→干预 %d（期望 %d→%d）"%(len(oB),len(oL),expB,expL))
        chk(len(xB)==expB and len(xL)==expL,"D.close."+name,"闭合事件数 基线 %d→干预 %d"%(len(xB),len(xL)))
        w=oL[0] if (mode=="to1" and oL) else (oB[0] if (mode=="to0" and oB) else None)
        if w is not None:
            chk(w["idx"]==idx,"D.idx."+name,"窗口 idx %s != 基线低 7 位 %s"%(w["idx"],idx))
            chk((w["handler"],w["tgt"])==keytab.get(("C12",idx)),"D.key."+name,
                "窗口目标 %s 与基线 (C12,%d) 键表 %s 不符"%(w["handler"],idx,keytab.get(("C12",idx))))
        chk(ljson["meta"]["windows"]["unclosedAtEnd"]==0,"D.unclosed."+name)
        # ── E 计数器恒等（与事件差分完全无关的第二条腿）──
        wb,wl=bjson["wstat"],ljson["wstat"]; mb=bjson["meta"]["windows"],ljson["meta"]["windows"]
        d=lambda a,b,k:int(b.get(k,0))-int(a.get(k,0))
        sg=0 if inert else (1 if mode=="to1" else -1)
        rows=[("winOpen12",sg),("close12ok",sg),("earlyBpl",-sg),("bpl12Taken",-sg),
              ("jsr12",0),("head12",0),("rts12",0),("post12",0),("closeNoMatch12",0),("rtsNoCtx",0)]
        bad=[("%s %+d(期望%+d)"%(k,d(wb,wl,k),e)) for k,e in rows if d(wb,wl,k)!=e]
        chk(not bad,"E.wstat."+name," ".join(bad))
        bad=[("windows.%s %+d(期望%+d)"%(k,d(mb[0],mb[1],k),e)) for k,e in
             (("c12",sg),("total",sg),("c6",0),("winC12",sg),("win",sg)) if d(mb[0],mb[1],k)!=e]
        chk(not bad,"E.meta."+name," ".join(bad))
        # ── F 窗口体：新增/消失的那笔 V 写必须等于兄弟窗口的签名 ──
        vsB=ms([sig_v(e) for e in base if e["t"]=="V" and not e["rmwRead"] and e.get("ws") in {o["s"] for o in oB}])
        vsL=ms([sig_v(e) for e in leg if e["t"]=="V" and not e["rmwRead"] and e.get("ws") in {o["s"] for o in oL}])
        sib,n,kinds=sibling_sig("C12",idx)
        chk(n>0 and kinds==1,"F.sibling."+name,"键 (C12,%d) 的 %d 个兄弟窗口有 %d 种窗口体签名 ⇒ 无先验预测可用"%(idx,n,kinds))
        pred=ms(sib) if sib is not None else ms([])
        inner = (vsL-vsB) if mode=="to1" else (vsB-vsL)
        chk(inner==pred,"F.inner."+name,"窗口体差 %s != 兄弟签名 %s"%(dict(inner),dict(pred)))
        # ── G 残差：排除口径四项后，全流多重集差 ──
        rem=ms([canon(e,("raw",) if e["t"]=="R" and e["s"]==P["rEventS"] else ()) for e in base])
        add=ms([canon(e,("raw",) if e["t"]=="R" and e["s"]==P["rEventS"] else ()) for e in leg])
        minus=rem-add; plus=add-rem
        minus-=ms([canon(e) for e in base if e["t"]=="R" and e["s"]==P["rEventS"]])
        plus-=ms([canon(e) for e in leg if e["t"]=="R" and e["s"]==P["rEventS"]])
        def frame_of(c): return json.loads(c)["f"]
        before=[c for c in minus+plus if frame_of(c)<f]
        samewf=[c for c in minus+plus if frame_of(c)==f]
        after=[c for c in minus+plus if frame_of(c)>f]
        chk(not before,"G.before."+name,"%d 笔差异出现在干预帧之前 ⇒ 单变量性彻底不成立"%len(before))
        keyf=lambda e: json.dumps({k:v for k,v in e.items() if k!="ang"},sort_keys=True)
        ktm=[json.loads(c) for c in minus if json.loads(c)["t"] in ("K","T")]
        ktp=[json.loads(c) for c in plus if json.loads(c)["t"] in ("K","T")]
        cm=ms([keyf(e) for e in ktm]); cp=ms([keyf(e) for e in ktp])
        gm=collections.defaultdict(list); gp=collections.defaultdict(list)
        for e in ktm: gm[keyf(e)].append(e["ang"])
        for e in ktp: gp[keyf(e)].append(e["ang"])
        ktang=sorted({(json.loads(k)["f"],json.loads(k)["slot"],tuple(sorted(a)),
                       tuple(sorted(gp.get(k,[])))) for k,a in gm.items()} |
                     {(json.loads(k)["f"],json.loads(k)["slot"],tuple(sorted(gm.get(k,[]))),
                       tuple(sorted(a))) for k,a in gp.items() if k not in gm})
        # 判据：K/T 的次生差异**全部**只由 θ 字段造成（非 θ 键两侧笔数逐键相等），且每对两侧 d 相同
        chk(cm==cp,"G.ktshape."+name,"K/T 次生差异 基线侧 %d 腿侧 %d 按去 θ 键不配对 ⇒ 不是纯 θ 变化"%(sum(cm.values()),sum(cp.values())))
        chk(all(len(a)==len(b) and list(a)!=list(b) for _,_,a,b in ktang),"G.kttheta."+name,
            "θ 成对里出现笔数不等或两侧同值："+json.dumps(ktang))
        chk(all(f>P["f"] for f,_,_,_ in ktang),"G.ktframe."+name,"θ 变化出现在干预帧之前/同帧")
        # ── H 同帧其余槽未被牵连 ──
        col=[]
        for t in (0,1,2,3,4,5,6):
            if t==slot: continue
            for ch in ("C12","C6"):
                for tt in ("R","O"):
                    nB=sum(1 for e in base if e["t"]==tt and e.get("chain")==ch and e["f"]==f and e["slot"]==t)
                    nL=sum(1 for e in leg if e["t"]==tt and e.get("chain")==ch and e["f"]==f and e["slot"]==t)
                    if nB!=nL: col.append("%s%s s%d %d->%d"%(tt,ch,t,nB,nL))
        chk(not col,"H.collateral."+name," ".join(col))
        # ── 空腿：全流逐字节 ──
        if inert:
            chk(open(os.path.join(RUN,"baseline.jsonl"),"rb").read()==open(LP,"rb").read(),
                "I.inert."+name,"写入同值的腿事件流不逐字节相同 ⇒ 干预机械本身有副作用")
        pins[name]={"poke":{"f":f,"slot":slot,"mode":mode,"pre":P["pre"],"post":P["post"],
                            "rEventS":P["rEventS"],"clobber":R.get("clobber"),"intrInside":R.get("intrInside")},
                    "route":{"base":len(oB),"leg":len(oL),"idx":idx,
                             "handler":(w or {}).get("handler"),"tgt":(w or {}).get("tgt")},
                    "inner":{"base":sorted(vsB.items()),"leg":sorted(vsL.items()),"pred":sorted(pred.items()),
                             "siblings":n,"kinds":kinds},
                    "resid":{"before":len(before),"same_frame":len(samewf),"after":len(after),
                             "kt_theta_pairs":[[q,s2,list(t1),list(t2)] for q,s2,t1,t2 in ktang]},
                    "wstat_delta":{k:d(wb,wl,k) for k,_ in rows},
                    "meta_delta":{k:d(mb[0],mb[1],k) for k,_ in (("c12",0),("c6",0),("total",0))},
                    "meta69_nonempty":bool(ljson["metaDiff"]),
                    "stream_sha":sha(LP)}
        out.append("  %-8s f%d s%d %s  读 raw 0x%02x→0x%02x  窗口 %d→%d %s  窗口体 V %+d  "
                   "残差 前%d/同帧%d/后%d  θ 对 %d  meta69%s"%(
            name,f,slot,mode,P["pre"],P["post"],len(oB),len(oL),(w or {}).get("handler") or "-",
            (sum((vsL-vsB).values())-sum((vsB-vsL).values())),len(before),len(samewf),len(after),
            len(ktang),"非空" if ljson["metaDiff"] else "空"))
    return fails,out,pins

if __name__=="__main__":
    RUN=sys.argv[1]; W=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
    pin=None; dump=None
    if "--pin" in sys.argv: pin=json.load(open(sys.argv[sys.argv.index("--pin")+1],encoding="utf-8"))
    if "--pindump" in sys.argv: dump=sys.argv[sys.argv.index("--pindump")+1]
    fails,out,pins=evaluate(RUN,W=W)
    if pin is not None:
        for name,p in pins.items():
            if json.dumps(pin.get(name),sort_keys=True,ensure_ascii=False)!=json.dumps(p,sort_keys=True,ensure_ascii=False):
                fails.append("PIN.drift."+name)
    print("\n".join(out))
    if dump: json.dump(pins,open(dump,"w",encoding="utf-8"),ensure_ascii=False,indent=1,sort_keys=True)
    print("FAILtags=",sorted(set(fails)))
    print("FAIL=",len(fails))
    sys.exit(1 if fails else 0)
