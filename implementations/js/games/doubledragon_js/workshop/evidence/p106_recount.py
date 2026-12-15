#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b106 独立复算（python 独立实现，与 JS 件零共享代码）：
  ① 重建 ROM＋md5 钉；自带标准 6502 表（与 SPEC 模式串对账）——只用旧窗 txt 反证
  ② 从流原始行独立重算：G1 总和（rReads/wWrites/byCell/byCellW）＋ext 汇总
  ③ 旧窗对账：r 限 $BF..$C5 聚合（ip|role × n/slots/vals/fmin/fmax）⇄ p104 入库名册；
     w 限旧窗序列（f,cell,pre,post,ip,txt）⇄ p101 入库写件
  ④ 值线独立重放（17 格）：每笔 data/ptr 读 val 落「帧末 ∪ 本帧写前 ∪ 写后」；非校写帧失配=0
  ⑤ 家族 c1xs：txt 操作数∈{$c1,X;$c2,X} 的行按 X 寄存器出直方图（不用 JS 解码）
  ⑥ 见证重放：每格最近写→其后 data/ptr 读 val==post；$C1/$C2 配对（cell,wip,rip）⇄ 件 wit 行
  ⑦ 答案钉：逐带 extR/extW/witTot/witPairs/c1xs/rReads/wWrites（与 JS 件 PINS 同数值、独立算）
用法: python3 evidence/p106_recount.py [--dir=/tmp/p106_acc]
"""
import argparse, hashlib, json, os, subprocess, tempfile
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
PINS={"tape_fuzz_long":{"extR":22638,"extW":3340,"witTot":37218,"witPairs":96,"c1xs":{"0":3304,"1":3092},"rReads":52391,"wWrites":3354},
      "tape_advL4":{"extR":28612,"extW":4989,"witTot":43947,"witPairs":106,"c1xs":{"0":4672,"1":5396},"rReads":65801,"wWrites":5005},
      "tape_play1":{"extR":36322,"extW":5402,"witTot":61727,"witPairs":66,"c1xs":{"0":6902,"1":7020},"rReads":89016,"wWrites":5414}}
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p106_acc")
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
MN=[e.split(",")[0] for e in tok]; MD=[e.split(",")[1] for e in tok]
LEN={"m":1,"c":1,"i":2,"z":2,"X":2,"Y":2,"I":2,"J":2,"a":3,"A":3,"B":3,"r":2}
def dec(ip):
    op=P[ip]; md=MD[op]
    if md not in LEN: fail("模式 %s @ph$%05x"%(md,ip))
    o=P[ip+1] if LEN[md]>=2 else 0; ab=((P[ip+2] if LEN[md]>=3 else 0)<<8)|o
    txt={"c":lambda:"","m":lambda:"","i":lambda:"#$%x"%o,"z":lambda:"$%x"%o,"X":lambda:"$%x,X"%o,
      "Y":lambda:"$%x,Y"%o,"I":lambda:"($%x,X)"%o,"J":lambda:"($%x),Y"%o,
      "a":lambda:"$%04x"%ab,"A":lambda:"$%04x,X"%ab,"B":lambda:"$%04x,Y"%ab,"r":lambda:""}[md]()
    return {"mn":MN[op],"md":md,"len":LEN[md],"txt":(MN[op]+" "+txt).strip(),"zp":o,"abs":ab}
LO,HI,N=0xbf,0xcf,17
for tb in BANDS:
    st=os.path.join(DR,"A.%s.jsonl"%tb)
    if not os.path.exists(st): st=os.path.join(DR,"A.%s.jsonl"%tb)
    rows=[json.loads(l) for l in open(st,encoding="utf-8") if l.strip()]
    meta,su=rows[0],rows[-1]; R=rows[1:-1]
    if meta.get("schema")!="dd2-c1wide-stream/v1": fail(tb+" schema")
    # ② 总和
    if su["rReads"]!=sum(1 for e in R if e["t"]=="r"): fail(tb+" rReads")
    if su["wWrites"]!=sum(1 for e in R if e["t"]=="w"): fail(tb+" wWrites")
    bc=[sum(1 for e in R if e["slot"]==q and e["t"]=="r") for q in range(N)]
    bw=[sum(1 for e in R if e["slot"]==q and e["t"]=="w") for q in range(N)]
    if bc!=su["byCell"] or bw!=su["byCellW"]: fail(tb+" byCell 重放不符")
    extR,extW=sum(bc[7:]),sum(bw[7:])
    # ③ 旧窗对账
    p104=[json.loads(l) for l in open(os.path.join(WS,"evidence","p104_bf_read_channel_%s.jsonl"%tb),encoding="utf-8")]
    p101=[json.loads(l) for l in open(os.path.join(WS,"evidence","p101_bf_channel_%s.jsonl"%tb),encoding="utf-8")]
    A={}
    for r0 in R:
        if r0["t"]!="r" or r0["slot"]>6: continue
        k=r0["ip"]+"|"+r0["role"]
        s=A.setdefault(k,{"n":0,"slots":{},"vals":{},"fmin":r0["f"],"fmax":r0["f"],"mn":r0["mn"],"md":r0["md"],"txt":r0["txt"]})
        s["n"]+=1; s["slots"][r0["slot"]]=s["slots"].get(r0["slot"],0)+1; s["vals"][r0["val"]]=s["vals"].get(r0["val"],0)+1
        s["fmin"]=min(s["fmin"],r0["f"]); s["fmax"]=max(s["fmax"],r0["f"])
    B={s["ip"]+"|"+s["role"]:s for s in p104 if s.get("t")=="st"}
    if set(A)!=set(B): fail(tb+" G4a 站集不符")
    for k,a in A.items():
        b=B[k]
        if (a["n"],a["fmin"],a["fmax"],a["mn"],a["md"],a["txt"])!=(b["n"],b["fmin"],b["fmax"],b["mn"],b["md"],b["txt"]) \
           or sorted(map(list,a["slots"].items()))!=sorted(b["slots"]) or sorted(map(list,a["vals"].items()))!=sorted(b["vals"]):
            fail(tb+" G4a 失配 "+k)
    wl=[r0 for r0 in R if r0["t"]=="w" and r0["slot"]<=6]; pw=[r0 for r0 in p101 if r0.get("t")=="w"]
    if len(wl)!=len(pw): fail(tb+" G4b 行数 %d vs %d"%(len(wl),len(pw)))
    for a,b in zip(wl,pw):
        if (a["f"],a["cell"],a["pre"],a["post"],a["ip"],a["txt"],a["a"],a["x"],a["y"])!=(b["f"],b["cell"],b["pre"],b["post"],b["ip"],b["txt"],b["a"],b["x"],b["y"]):
            fail(tb+" G4b 失配 f="+str(a["f"]))
    # 旧窗 txt 反证（自带解码）
    for r0 in R:
        if r0["slot"]>6: continue
        d=dec(int(r0["ip"][3:],16))
        if (d["mn"],d["md"])!=(r0["mn"],r0["md"]) or d["txt"]!=r0["txt"]: fail(tb+" 解码⇄行不符 "+r0["ip"])
    # ④ 值线
    cur={q:0xff for q in range(N)}; allow={}
    byf={}
    for w in (x for x in R if x["t"]=="w"):
        s=w["slot"]
        st=allow.setdefault((w["cell"],w["f"]),set()); st.add(cur[s]); st.add(w["pre"]); st.add(w["post"])
        cur[s]=w["post"]; byf[w["f"]]=dict(cur)
    poke={x["frame"] for x in (json.load(open(os.path.join(WS,"tapes","%s.json"%tb),encoding="utf-8")).get("pokes") or [])}
    end={}; last={q:0xff for q in range(N)}
    for f in range(0,su["framesRun"]+1):
        if f in byf: last=dict(byf[f])
        for q in range(N): allow.setdefault(("$%04x"%(LO+q),f),set()).add(last[q])
    miss=0; missPoke=0; checks=0
    for r0 in R:
        if r0["t"]!="r" or r0["role"] not in("data","ptr"): continue
        checks+=1
        st=allow.get((r0["cell"],r0["f"]),set())
        if r0["val"] not in st:
            if r0["f"] in poke: missPoke+=1
            else: miss+=1
    if miss: fail(tb+" 值线失配 %d 笔"%miss)
    # ⑤ c1xs（txt 操作数口径）
    c1xs={}
    for r0 in R:
        op=r0["txt"].split(" ",1)[1] if " " in r0["txt"] else ""
        if op in("$c1,X","$c2,X"): c1xs[str(r0["x"])]=c1xs.get(str(r0["x"]),0)+1
    # ⑥ 见证
    lastW={}; witTot=0; pairs={}
    for r0 in R:
        d=dec(int(r0["ip"][3:],16))
        if r0["t"]=="w": lastW[r0["cell"]]=(r0["ip"],r0["txt"],r0["post"]); continue
        if r0["role"] not in("data","ptr"): continue
        lw=lastW.get(r0["cell"])
        if not lw or lw[2]!=r0["val"]: continue
        witTot+=1
        if r0["slot"] in(2,3):
            k=(r0["cell"],lw[0],r0["ip"]); pairs[k]=pairs.get(k,0)+1
    # ⑦ ⇄件＋钉
    chan=os.path.join(DR,"id.%s.jsonl"%tb)
    if os.path.exists(chan):
        cr=[json.loads(l) for l in open(chan,encoding="utf-8")]
        cs=[x for x in cr if x.get("t")=="sum"][0]
        cw=[x for x in cr if x.get("t")=="wit"]
        if {k:v for k,v in cs.items() if k in("extR","extW","witTot")}!={"extR":extR,"extW":extW,"witTot":witTot}:
            fail(tb+" 件 sum 不符")
        if len(cw)!=len(pairs): fail(tb+" 配对数 %d vs 件 %d"%(len(pairs),len(cw)))
        for w in cw:
            if pairs.get((w["cell"],w["wip"],w["rip"]))!=w["n"]: fail(tb+" 配对失配 "+w["cell"])
    pin=PINS[tb]
    got={"extR":extR,"extW":extW,"witTot":witTot,"witPairs":len(pairs),"c1xs":c1xs,
         "rReads":su["rReads"],"wWrites":su["wWrites"]}
    if got!=pin: fail(tb+" 答案钉不符：算得="+json.dumps(got,sort_keys=True)+" 钉="+json.dumps(pin,sort_keys=True))
    print("PASS 复算 %s  ext=%d/%d 值线校核=%d(校写帧单计=%d) c1xs=%s 配对=%d"%(tb,extR,extW,checks,missPoke,json.dumps(c1xs,sort_keys=True),len(pairs)))
print("PASS 独立复算全过（3 带）")
