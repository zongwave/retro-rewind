#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b107 独立复算（python 独立实现，与 JS 件零共享代码）：
  ① 重建 ROM＋md5 钉＋自带标准 6502 表（LEN 含 i=2，不用 selector_static 的 len 表）
  ② 逐站静态：装载指令/消费 cmp 立即数/分支助记符与目标全部现解 ⇄ p105 入库件 cls=cmp 行
  ③ 三分类独立重放：只吃 r/c 事件的 (ip,role,val,i)＋事件自带的 rx/ry——
     自己走一遍 lastRead/readMark，重算 kind(cont/oow/gap) 与 ea/oow（变址寄存器按 ROM 模式选）
  ④ 值线：cont 笔 v⇄rv 逐笔相等；cont 值直方图＝rd 值直方图＝p105 vals（三本账）
  ⑤ 落点复算：值×常量→腿（自带条件表 bcs:c／bcc:!c／bne:z／beq:z）⇄ B 事件 pred 多重集；
     pred⇄(z,cc) 逐笔；旗标域⊆{0,1,2,3}
  ⑥ 死腿：带内值域取不到判定常量 ⇒ 该腿带内不可达；与观测 tk/ntk=0 相互咬合（可达性算法＝按助记符问值域）
  ⑦ frMis：每笔同站上一帧必有 C 现场；跨帧数逐带钉
  ⑧ 答案钉：逐带 nSt/cN/rd/cont/oow/gap/tk/ntk/frMis＋越窗站＋死腿表
用法: python3 evidence/p107_recount.py [--dir=/tmp/p107_acc] [--pinprint]
"""
import argparse, hashlib, json, os, subprocess, tempfile
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
LO,HI=0x00bf,0x00c5
# ⑧ 答案钉（首跑 --pinprint 现算回填；此后必须逐字命中）
PINS={
  "tape_fuzz_long":{"nSt": 26, "cN": 11612, "rd": 11398, "cont": 11398, "oow": 214, "gap": 0, "tk": 6145, "ntk": 5467, "frMis": 1, "oowSt": ["ph$0b3cd"], "dead": {"ph$08011": ["N"], "ph$08265": ["N"], "ph$0879a": ["N"], "ph$08a69": ["N"], "ph$08aa1": ["T"], "ph$08da9": ["N"], "ph$0b3cd": ["T"], "ph$10248": ["N"], "ph$106a3": ["N"], "ph$121e5": ["T"], "ph$1249f": ["N"], "ph$125d5": ["N"], "ph$1292f": ["N"], "ph$12f42": ["N"], "ph$13152": ["N"], "ph$132e8": ["T"], "ph$13551": ["N"], "ph$135f8": ["N"], "ph$13653": ["T"], "ph$1371a": ["N"], "ph$1373b": ["N"], "ph$1383c": ["N"], "ph$18fcc": ["N"], "ph$18fdf": ["N"], "ph$1abb0": ["T"]}},
  "tape_advL4":{"nSt": 28, "cN": 16085, "rd": 16085, "cont": 16085, "oow": 0, "gap": 0, "tk": 8423, "ntk": 7662, "frMis": 1, "oowSt": [], "dead": {"ph$08011": ["N"], "ph$08265": ["N"], "ph$0879a": ["N"], "ph$088c5": ["N"], "ph$088d5": ["T"], "ph$08a69": ["N"], "ph$08aa1": ["T"], "ph$08d55": ["N"], "ph$08da9": ["N"], "ph$0b3cd": ["T"], "ph$10248": ["N"], "ph$106a3": ["N"], "ph$121e5": ["T"], "ph$1249f": ["N"], "ph$125d5": ["N"], "ph$1292f": ["N"], "ph$13152": ["N"], "ph$132e8": ["T"], "ph$13551": ["N"], "ph$135f8": ["N"], "ph$13653": ["T"], "ph$1373b": ["N"], "ph$1383c": ["N"], "ph$18fcc": ["N"], "ph$18fdf": ["N"], "ph$1abb0": ["T"]}},
  "tape_play1":{"nSt": 23, "cN": 20829, "rd": 20659, "cont": 20659, "oow": 170, "gap": 0, "tk": 10124, "ntk": 10705, "frMis": 1, "oowSt": ["ph$0b3cd"], "dead": {"ph$08011": ["N"], "ph$08265": ["N"], "ph$08da9": ["N"], "ph$0b3cd": ["T"], "ph$10248": ["N"], "ph$106a3": ["N"], "ph$121e5": ["T"], "ph$1249f": ["N"], "ph$125d5": ["N"], "ph$1292f": ["N"], "ph$12f42": ["N"], "ph$13152": ["N"], "ph$132e8": ["T"], "ph$13551": ["N"], "ph$135f8": ["N"], "ph$13653": ["T"], "ph$1371a": ["N"], "ph$1373b": ["N"], "ph$1383c": ["N"], "ph$18fcc": ["N"], "ph$18fdf": ["N"], "ph$1abb0": ["T"]}},
}
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p107_acc")
ap.add_argument("--pinprint",action="store_true")
DR=os.path.abspath(ap.parse_args().dir)
def fail(m): raise SystemExit("FAIL "+m)
# ① ROM＋表
with tempfile.TemporaryDirectory() as t:
    o=os.path.join(t,"dd2.nes")
    r=subprocess.run(["node",os.path.join(WS,"tools","rom_image.js"),"--restore",o],capture_output=True,text=True,cwd=WS)
    if r.returncode!=0: fail("ROM 重建不出："+(r.stdout+r.stderr)[-200:])
    blob=open(o,"rb").read()
if hashlib.md5(blob).hexdigest()!=ROMMD5: fail("ROM md5 不符")
P=blob[16:]
spec=open(os.path.join(WS,"core","cpu","mos6502.js"),encoding="utf-8").read()
tok=spec.split("const SPEC=`")[1].split("`")[0].split()
if len(tok)!=256: fail("SPEC 条目 %d≠256"%len(tok))
MN=[e.split(",")[0] for e in tok]; MD=[e.split(",")[1] for e in tok]
LEN={"m":1,"c":1,"i":2,"z":2,"Y":2,"X":2,"I":2,"J":2,"a":3,"A":3,"B":3,"r":2}
IDX={"X":"rx","A":"rx","Y":"ry","B":"ry"}
COND={"beq":lambda z,c:z,"bne":lambda z,c:1-z,"bcs":lambda z,c:c,"bcc":lambda z,c:1-c}
def dec(ip):
    op=P[ip]; md=MD[op]
    if md not in LEN: fail("未知模式 %s @ph$%05x"%(md,ip))
    o=P[ip+1] if LEN[md]>=2 else 0; ab=((P[ip+2] if LEN[md]>=3 else 0)<<8)|o
    return {"mn":MN[op],"md":md,"len":LEN[md],"zp":o,"abs":ab,
            "imm":o if md=="i" else None,
            "tgt":(ip+2+(((o^0x80)-0x80)&0xffff)) if md=="r" else None}
def hx(n,w=5): return "ph$"+format(n,"0"+str(w)+"x")
tot_all={}
for tb in BANDS:
    st=os.path.join(DR,"A.%s.jsonl"%tb)
    if not os.path.exists(st): fail("缺流件 "+st)
    rows=[json.loads(l) for l in open(st,encoding="utf-8") if l.strip()]
    meta,su=rows[0],rows[-1]; R=rows[1:-1]
    if meta.get("schema")!="dd2-cmpbr-stream/v1" or meta.get("tape")!=tb: fail(tb+" meta 不符")
    if meta.get("romMd5")!=ROMMD5: fail(tb+" 流 romMd5 不符")
    if meta.get("missing"): fail(tb+" 挂点缺失 "+json.dumps(meta["missing"]))
    # ② 站表静态（p105 入库件为唯一名册来源）
    p105=[json.loads(l) for l in open(os.path.join(WS,"evidence","p105_bf_downstream_%s.jsonl"%tb),encoding="utf-8")]
    P105={}
    for r0 in p105:
        if r0.get("t")!="st" or r0.get("cls")!="cmp": continue
        if r0.get("xfer") is not None: fail(tb+" "+r0["ip"]+" xfer 非空")
        ip=int(r0["ip"][3:],16); d0=dec(ip)
        if (d0["mn"],d0["md"])!=(r0["mn"],r0["md"]): fail(tb+" "+r0["ip"]+" 装载解码失配")
        cph=ip+d0["len"]; dc=dec(cph)
        cmn,carg=r0["cons"].split(" ")
        if dc["mn"]!=cmn or dc["md"]!="i": fail(tb+" "+r0["ip"]+" 消费位解码失配")
        imm=int(carg[2:],16)
        if dc["imm"]!=imm: fail(tb+" "+r0["ip"]+" 立即数现解失配")
        bph=cph+dc["len"]; db=dec(bph)
        w_mn,w_tg=r0["branch"].split("→")
        if db["mn"]!=w_mn or db["md"]!="r": fail(tb+" "+r0["ip"]+" 分支位解码失配")
        if db["tgt"]!=int(w_tg[3:],16): fail(tb+" "+r0["ip"]+" 分支目标现算失配")
        base=(d0["zp"] if d0["md"] in ("z","X","Y") else d0["abs"])
        mask=(0xff if d0["md"] in ("z","X","Y") else 0xffff)
        P105[r0["ip"]]={"ip":ip,"mn":d0["mn"],"md":d0["md"],"cph":cph,"bph":bph,"imm":imm,"mnB":db["mn"],
                        "legT":db["tgt"],"legN":bph+2,"base":base,"mask":mask,"idx":IDX.get(d0["md"]),
                        "n":r0["n"],"vals":[[v,c] for v,c in r0["vals"]]}
    evs=[e for e in R if e["t"] in ("r","c","b")]
    sts=[e for e in R if e["t"]=="st"]
    if {s["ip"] for s in sts}!=set(P105): fail(tb+" 站集⇄p105 失配")
    if len(sts)!=len(P105): fail(tb+" st 行数≠站数")
    k=0
    for e in evs:
        k+=1
        if e["i"]!=k: fail(tb+" 事件序断裂 @第%d 笔"%k)
    # ③ 三分类独立重放＋④ 值线＋⑤ 落点
    S={ip:{"rd":0,"cN":0,"bN":0,"pair":0,"orph":0,"unclosed":0,"frMis":0,"cont":0,"oow":0,"gap":0,
           "tk":0,"ntk":0,"rdV":{},"cV":{},"rvV":{},"zc":set(),"dead":[],"frmis":[]} for ip in P105}
    lastRead=None; mark={}
    stack=[]
    for e in evs:
        if e["t"]=="r":
            if e["ip"] in P105 and e["role"]=="data":
                s=S[e["ip"]]; s["rd"]+=1; s["rdV"][e["val"]]=s["rdV"].get(e["val"],0)+1
            lastRead={"ip":e["ip"],"role":e["role"],"val":e["val"],"i":e["i"]}
            continue
        st=P105[e["ip"]]; s=S[e["ip"]]
        if e["t"]=="c":
            s["cN"]+=1; s["cV"][e["v"]]=s["cV"].get(e["v"],0)+1
            idx=e[st["idx"]] if st["idx"] else 0
            ea=(st["base"]+idx)&st["mask"]
            oow=1 if (ea<LO or ea>HI) else 0
            if e["ea"]!=ea: fail(tb+" "+e["ip"]+" ea 现算失配 i=%d 事件=%d 算=%d"%(e["i"],e["ea"],ea))
            if e["oow"]!=oow: fail(tb+" "+e["ip"]+" oow 失配 i=%d"%e["i"])
            cont=0 if oow else int(bool(lastRead and lastRead["ip"]==e["ip"] and lastRead["role"]=="data"
                                        and lastRead["i"]>mark.get(e["ip"],0)))
            if lastRead: mark[e["ip"]]=lastRead["i"]
            kind="cont" if cont else ("oow" if oow else "gap")
            if e["kind"]!=kind: fail(tb+" "+e["ip"]+" kind 现算失配 i=%d 事件=%s 算=%s"%(e["i"],e["kind"],kind))
            s[kind]+=1
            if kind=="cont":
                if e["rv"]!=e["v"]: fail(tb+" "+e["ip"]+" 装载值⇄读值失配 i=%d"%e["i"])
                s["rvV"][e["rv"]]=s["rvV"].get(e["rv"],0)+1
            elif e["rv"] is not None: fail(tb+" "+e["ip"]+" 非 cont 带 rv i=%d"%e["i"])
            stack.append({"ip":e["ip"],"f":e["f"],"v":e["v"]})
            continue
        # b 事件
        s["bN"]+=1
        z,cc=e["z"],e["cc"]
        if e["pred"]!=COND[st["mnB"]](z,cc): fail(tb+" "+e["ip"]+" pred⇄旗标失配 i=%d"%e["i"])
        if e["fl"]!=((z<<1)|cc): fail(tb+" "+e["ip"]+" 旗标打包失配 i=%d"%e["i"])
        if e["fl"] not in (0,1,2,3): fail(tb+" "+e["ip"]+" 旗标域越界 i=%d"%e["i"])
        s["zc"].add(e["fl"])
        if e["pred"]: s["tk"]+=1
        else: s["ntk"]+=1
        if stack and stack[-1]["ip"]==e["ip"]:
            t0=stack.pop(); s["pair"]+=1
            if t0["v"]!=e["lv"]: fail(tb+" "+e["ip"]+" C 值⇄B 现值失配 i=%d"%e["i"])
            if t0["f"]!=e["f"]:
                s["frMis"]+=1; s["frmis"].append([e["i"],e["f"]])
        else: s["orph"]+=1
    if stack: fail(tb+" 流尾未配对 C %d 笔"%len(stack))
    # 值⇄常量→腿 多重集（独立于 B 事件）＋死腿
    for ip,st in P105.items():
        s=S[ip]
        if s["bN"]!=s["cN"] or s["pair"]!=s["cN"] or s["orph"]!=0: fail(tb+" "+ip+" 腿不等 cN=%d bN=%d pair=%d orph=%d"%(s["cN"],s["bN"],s["pair"],s["orph"]))
        if s["cont"]!=s["rd"]: fail(tb+" "+ip+" cont≠rd cont=%d rd=%d"%(s["cont"],s["rd"]))
        if s["cont"]+s["oow"]+s["gap"]!=s["cN"]: fail(tb+" "+ip+" 三分类不等")
        if sorted(s["rdV"].items())!=sorted([tuple(x) for x in st["vals"]]): fail(tb+" "+ip+" 读值直方图⇄p105 失配")
        if sorted(s["rvV"].items())!=sorted(s["rdV"].items()): fail(tb+" "+ip+" cont 值直方图⇄rd 失配")
        tkv=sum(n for v,n in s["cV"].items() if COND[st["mnB"]](int(v==st["imm"]),int(v>=st["imm"])))
        if tkv!=s["tk"]: fail(tb+" "+ip+" 值×常量→腿 复算失配 算=%d 观测 tk=%d"%(tkv,s["tk"]))
        dom=sorted(s["cV"].keys())
        # 腿可达性＝带内值域里有没有取值能让分支真跳（taken⇔条件表，与观测计数无关）
        hitT=any(COND[st["mnB"]](int(v==st["imm"]),int(v>=st["imm"])) for v in dom)
        hitN=any(not COND[st["mnB"]](int(v==st["imm"]),int(v>=st["imm"])) for v in dom)
        for legname,hit,cnt in (("T",hitT,s["tk"]),("N",hitN,s["ntk"])):
            if not hit and cnt!=0: fail(tb+" "+ip+" 值域不含"+legname+"腿取值却有 "+str(cnt)+" 笔")
            if not hit: s["dead"].append(legname)
    # ⑦ frMis 现场
    for ip,st in P105.items():
        for (i,f) in S[ip]["frmis"]:
            if not any(e["t"]=="c" and e["ip"]==ip and e["f"]==f-1 for e in evs):
                fail(tb+" "+ip+" frMis i=%d 找不到同站上一帧 C 现场"%i)
    # 行⇄复算
    for row in sts:
        s=S[row["ip"]]
        for kjs,kpy in (("rd","rd"),("cN","cN"),("bN","bN"),("pair","pair"),("orph","orph"),("unclosed","unclosed"),
                        ("frMis","frMis"),("contN","cont"),("oowN","oow"),("gapN","gap"),
                        ("taken","tk"),("nTaken","ntk")):
            if row[kjs]!=s[kpy]: fail(tb+" "+row["ip"]+" 行."+kjs+" "+str(row[kjs])+" ≠ 复算 "+str(s[kpy]))
        if sorted([tuple(x) for x in row["rdV"]])!=sorted(s["rdV"].items()): fail(tb+" "+row["ip"]+" 行 rdV 失配")
        if sorted(row["zc"])!=sorted(s["zc"]): fail(tb+" "+row["ip"]+" 行旗标域失配")
    pins={"nSt":len(P105),"cN":sum(s["cN"] for s in S.values()),"rd":sum(s["rd"] for s in S.values()),
          "cont":sum(s["cont"] for s in S.values()),"oow":sum(s["oow"] for s in S.values()),
          "gap":sum(s["gap"] for s in S.values()),"tk":sum(s["tk"] for s in S.values()),
          "ntk":sum(s["ntk"] for s in S.values()),"frMis":sum(s["frMis"] for s in S.values()),
          "frMisEv":[[ip,i,f] for ip,s in S.items() for (i,f) in s["frmis"]],
          "oowSt":[ip for ip,s in sorted(S.items()) if s["oow"]],
          "oowBy":{ip:s["oow"] for ip,s in sorted(S.items()) if s["oow"]},
          "dead":{ip:S[ip]["dead"] for ip in sorted(P105) if S[ip]["dead"]}}
    if su["tot"]["cN"]!=pins["cN"] or su["tot"]["rd"]!=pins["rd"] or su["tot"]["cont"]!=pins["cont"]: fail(tb+" sum 行⇄复算失配")
    tot_all[tb]=pins
    if ap.parse_args().pinprint:
        print("PIN "+tb+" "+json.dumps({k:v for k,v in pins.items() if k not in ("frMisEv","dead","oowBy")},ensure_ascii=False))
        print("   越窗站 "+json.dumps(pins["oowBy"],ensure_ascii=False))
        print("   死腿   "+json.dumps(pins["dead"],ensure_ascii=False))
        continue
    pin=PINS.get(tb)
    if not pin: fail("PINS 缺带 "+tb+"（先 --pinprint 回填）")
    for kk,vv in pin.items():
        if kk in pins and pins[kk]!=vv: fail(tb+" 钉."+kk+" "+str(vv)+" ≠ 复算 "+str(pins[kk]))
    print("PASS %s 复算过：站=%d 三腿=%d/%d/%d cont=%d oow=%d gap=%d tk=%d ntk=%d frMis=%d"%(
        tb,pins["nSt"],pins["rd"],pins["cN"],pins["cN"],pins["cont"],pins["oow"],
        pins["gap"],pins["tk"],pins["ntk"],pins["frMis"]))
print(("PASS P5b107 独立复算三带全过（三分类/值线/落点/死腿/frMis/答案钉）") if not ap.parse_args().pinprint else "（pinprint 模式：只出现算值，不核钉）")
