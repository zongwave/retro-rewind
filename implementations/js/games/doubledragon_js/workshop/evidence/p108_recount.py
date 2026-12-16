#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b108 独立复算（python 独立实现，与 JS 通道零共享代码）：
  ① 重建 ROM＋md5 钉＋自带标准 6502 表（LEN 含 i=2；不用 selector_static 的 len 表）
  ② 逐站静态：装载/消费/立即数/分支目标现解 ⇄ 流 st 行 ⇄ p105 件 cls=cmp 行
  ③ 第 0 层分类独立重放：只吃事件自带 (r1,r1p,pc,shimLast)——窗判定、phys 块⇄逻辑窗一致性、
     ph(r1p-3) 现解、段表归属（自带窄段胜出算法）全部现算，不读件里的分类
  ④ JSR 目标⇄本站例程入口现算（ok/noentry/bad 三类）
  ⑤ 跳板互校：wrap 类例程名⇄meta.shims 逻辑址⇄事件 shimLast 逐笔
  ⑥ 恒等：每站分类和＝事件数＝站行 cN＝Σ站；spV/rx/r1V 和＝cN
  ⑦ 答案钉：逐带（站数/事件/各类计数/目标三类/跳板两计/调用点表哈希/事件流哈希）
用法: python3 evidence/p108_recount.py [--dir=/tmp/p108_acc] [--pinprint]
"""
import argparse, hashlib, json, os, subprocess, tempfile
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
PINS={  # ⑦ 答案钉（首跑 --pinprint 现算回填；此后必须逐字命中）
  "tape_fuzz_long":{"badmap": 0, "below8k": 1979, "csHash": "83e91e8ab8d8e108", "ev": 11612, "evSha": "a26a7fa8978412e7", "iowin": 0, "jsr": 7030, "mapmis": 0, "nSt": 26, "nomap": 0, "notjsr": 0, "shimMis": 1127, "shimOk": 651, "stkwin": 825, "tgtEnc": 0, "tgtNarrow": 1812, "tgtNoRout": 5074, "tgtOther": 144, "undec": 0, "wrap": 1778},
  "tape_advL4":{"badmap": 0, "below8k": 1475, "csHash": "95b684ef5a896da2", "ev": 16085, "evSha": "3615a94a8f3025a9", "iowin": 0, "jsr": 10508, "mapmis": 0, "nSt": 28, "nomap": 0, "notjsr": 0, "shimMis": 1922, "shimOk": 936, "stkwin": 1244, "tgtEnc": 0, "tgtNarrow": 2519, "tgtNoRout": 7807, "tgtOther": 182, "undec": 0, "wrap": 2858},
  "tape_play1":{"badmap": 0, "below8k": 3243, "csHash": "c5506f6544907807", "ev": 20829, "evSha": "308fcf4f9e82d621", "iowin": 0, "jsr": 12978, "mapmis": 0, "nSt": 23, "nomap": 0, "notjsr": 0, "shimMis": 2145, "shimOk": 887, "stkwin": 1576, "tgtEnc": 0, "tgtNarrow": 2961, "tgtNoRout": 10001, "tgtOther": 16, "undec": 0, "wrap": 3032},
}
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p108_acc")
ap.add_argument("--pinprint",action="store_true")
DR=os.path.abspath(ap.parse_args().dir)
def fail(m): raise SystemExit("FAIL "+m)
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
def dec(ip):
    if ip<0 or ip>=len(P): return {"mn":None,"md":None,"len":1,"abs":0,"tgt":None}
    op=P[ip]; md=MD[op]
    if md not in LEN: return {"mn":"undec","md":"undec","len":1,"abs":0,"tgt":None}
    o=P[ip+1] if LEN[md]>=2 else 0; ab=((P[ip+2] if LEN[md]>=3 else 0)<<8)|o
    return {"mn":MN[op],"md":md,"len":LEN[md],"zp":o,"abs":ab,"imm":o if md=="i" else None,
            "tgt":(ip+2+(((o^0x80)-0x80)&0xffff)) if md=="r" else None}
def hx(n,w=5): return "ph$"+format(n,"0"+str(w)+"x")
def spans_of(name): return [tuple(x) for n,e,sp in RT if n==name for x in sp]
def tgt_phys(r1p,tgt):
    bank=(r1p>>14)&3; par=1 if (tgt&0x2000) else 0
    return ((bank*2+par)<<13)|(tgt&0x1fff)
def p2log(ph): return (0xA000+(ph&0x1FFF)) if ((ph>>13)&1) else (0x8000+(ph&0x1FFF))
tot_all={}
for tb in BANDS:
    st=os.path.join(DR,"A.%s.jsonl"%tb)
    if not os.path.exists(st): fail("缺流件 "+st)
    rows=[json.loads(x) for x in open(st,encoding="utf-8") if x.strip()]
    meta=rows[0]
    if meta.get("schema")!="dd2-cmpup/v1" or meta.get("tape")!=tb: fail(tb+" 流 meta 不符")
    if meta["romMd5"]!=ROMMD5: fail(tb+" 流 romMd5 不符")
    # p105 件
    p105=[json.loads(x) for x in open(os.path.join(WS,"evidence","p105_bf_downstream_%s.jsonl"%tb),encoding="utf-8") if x.strip()]
    cmp105={r["ip"]:r for r in p105 if r.get("t")=="st" and r.get("cls")=="cmp"}
    if hashlib.sha256(open(os.path.join(WS,"evidence","p105_bf_downstream_%s.jsonl"%tb),"rb").read()).hexdigest()!=meta["p105srcSha"]:
        fail(tb+" p105 sha ≠ 流 meta")
    RT=[(x[0],x[1],[tuple(y) for y in x[2]]) for x in [r["tbl"] for r in rows if r.get("t")=="rout"][0]]
    if len(RT)!=meta["nRout"]: fail(tb+" 段表行数不符")
    def own(ph):
        best=None
        for name,entry,spans in RT:
            for lo,hi in spans:
                if ph>=lo and ph<hi and (best is None or (hi-lo)<best[2]): best=(name,entry,hi-lo,spans)
        return best
    ev=[r for r in rows if r.get("t")=="c"]; stn={r["ip"]:r for r in rows if r.get("t")=="st"}
    if set(stn)!=set(cmp105): fail(tb+" 站集 ⇄p105 不等")
    i=0
    for e in ev:
        i+=1
        if e["i"]!=i: fail(tb+" 事件序号断档")
    cls={}; cs={}; tg={"narrow":0,"enc":0,"other":0,"norout":0}; sk=[0,0]
    percs={}
    for e in ev:
        ip=e["ip"]; srow=stn[ip]; r1=e["r1"]; r1p=e.get("r1p")
        if 0x100<=r1<0x200: c="stkwin"
        elif r1<0x8000: c="below8k"
        elif 0xc000<=r1<=0xdfff: c="iowin"
        elif r1p is None: c="nomap"
        else:
            blk=(r1p>>13)&7; lgw=7 if r1>=0xe000 else (1 if (r1&0x2000) else 0)
            rt=((blk==7) and ((r1p&0x1fff)==(r1&0x1fff))) if lgw==7 else (p2log(r1p)==r1)
            okc=(blk==7) if lgw==7 else ((blk&1)==(lgw&1) and blk<6)
            if not rt: c="mapmis"
            elif not okc: c="badmap"
            elif r1>=0xe000:
                o=own(r1p-2); c="wrap-unowned" if o is None else "wrap:"+o[0]
                if o is not None:
                    sm=None
                    for sh in meta["shims"]:
                        if sh["rout"]==o[0]: sm=sh["lg"]
                    sk[0 if sm==e.get("shimLast") else 1]+=1
            else:
                d=dec(r1p-2)
                if d["mn"]=="undec" or d["mn"] is None: c="undec"
                elif d["mn"]!="jsr": c="notjsr:"+d["mn"]
                else:
                    c="jsr"
                    tgt=d["abs"]&0xffff; tph=tgt_phys(r1p,tgt); stph=int(ip[3:],16)
                    o2=own(stph)
                    if o2 is None: fail(tb+" "+ip+" 无段归属")
                    k=hx(r1p-2)+"→"+"$"+format(tgt,"04x")+"@"+(own(tph)[0] if own(tph) else "-")
                    percs.setdefault(ip,{}); percs[ip][k]=percs[ip].get(k,0)+1
                    narrow=any(lo<=tph<hi for lo,hi in o2[3]) if False else any(lo<=tph<hi for lo,hi in spans_of(o2[0]))
                    enc=any(lo==tph and stph<hi for name2,e2,spans in RT for lo,hi in spans)
                    if narrow: tg["narrow"]+=1
                    elif enc: tg["enc"]+=1
                    elif own(tph) is not None: tg["other"]+=1
                    else: tg["norout"]+=1
        cls[ip]=cls.get(ip,{}); cls[ip][c]=cls[ip].get(c,0)+1
    # ⑥ 恒等
    for ip,srow in stn.items():
        n=sum(cls.get(ip,{}).values())
        if n!=srow["cN"]: fail("%s %s 分类和 %d ≠ cN %d"%(tb,ip,n,srow["cN"]))
        if n!=sum(1 for e in ev if e["ip"]==ip): fail("%s %s 分类和 ≠ 事件行"%(tb,ip))
    tot=sum(srow["cN"] for srow in stn.values())
    if tot!=sum(sum(v.values()) for v in cls.values()): fail(tb+" 总和不闭")
    csall={}
    for ip,d in percs.items():
        for k,v in d.items(): csall[ip+"|"+k]=v
    csh=hashlib.sha256(json.dumps(csall,sort_keys=True).encode()).hexdigest()[:16]
    evsh=hashlib.sha256(("\n".join(json.dumps(e,ensure_ascii=False,separators=(",",":")) for e in [r for r in rows if r.get("t")=="c"])).encode()).hexdigest()[:16]
    flat={}
    for d in cls.values():
        for k,v in d.items(): flat[k]=flat.get(k,0)+v
    jsr=flat.get("jsr",0); wrap=sum(v for k,v in flat.items() if k.startswith("wrap"))
    notj=sum(v for k,v in flat.items() if k.startswith("notjsr"))
    pin={"nSt":len(stn),"ev":tot,"jsr":jsr,"wrap":wrap,"notjsr":notj,
         "stkwin":flat.get("stkwin",0),"below8k":flat.get("below8k",0),"iowin":flat.get("iowin",0),
         "nomap":flat.get("nomap",0),"mapmis":flat.get("mapmis",0),
         "undec":flat.get("undec",0),"badmap":flat.get("badmap",0),
         "tgtNarrow":tg["narrow"],"tgtEnc":tg["enc"],"tgtOther":tg["other"],"tgtNoRout":tg["norout"],
         "shimOk":sk[0],"shimMis":sk[1],"csHash":csh,"evSha":evsh}
    tot_all[tb]=pin
    if ap.parse_args().pinprint: print("PIN",tb,json.dumps(pin,ensure_ascii=False,sort_keys=True))
    else:
        if tb not in PINS: fail(tb+" 无答案钉（先 --pinprint 回填）")
        if PINS[tb]!=pin: fail(tb+" 答案钉失配：现算 "+json.dumps(pin,sort_keys=True)+" ≠ 钉 "+json.dumps(PINS[tb],sort_keys=True))
        print("PASS %s 复算过：站 %d 事件 %d jsr %d wrap %d 非码 %d/%d 目标 窄/宽/异/无 %d/%d/%d/%d 跳板同异 %d/%d"%(
            tb,pin["nSt"],pin["ev"],jsr,wrap,pin["stkwin"],pin["below8k"],
            tg["narrow"],tg["enc"],tg["other"],tg["norout"],sk[0],sk[1]))
if not ap.parse_args().pinprint: print("PASS P5b108 独立复算三带全过")
