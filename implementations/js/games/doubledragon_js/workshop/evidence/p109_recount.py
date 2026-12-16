#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b110 独立复算（python 独立实现，与 JS 通道零共享代码）：
  ① 重建 ROM＋md5 钉；层图案期望常数全部由 ROM 字节现场推导（不硬编码结果）
  ② 每站每事件：sp 恒等＋栈窗口逐字节图案（JSR 压回址＝site+2 逻辑址；PHA 序由门站字节定）
  ③ chimera 正对照：按 p108 rd16 公式（st[1]|st[2]<<8）从流原始栈字节现算 (sp,r1) 多重集 ⇄ p108 st 行逐字
     （相等＝p108 两站行读的是错位的 chimera 窗；真返回址在 st[3+] 层，另算 r2V/r3V 钉住）
  ④ 门咬合：每站每计数 Σ+tail＝gateTot（全 10 计数，比通道件只查子集更严）＋a1d3 四门相等
     ＋交错律（x=0⇒gate≥1；gate=0⇒前击 x=0；x=1∧gate=1⇒前击 x=1；gate>1⇒x=0）＋cmd 链每击 delta=1
  ⑤ 交叉复算 ⇄ 入库通道件 st 行（cN/vSp/vLayer/morph/gTot/gateTot 逐字）
  ⑥ 答案钉：逐带（ev/evSha/cN/viol/morph/bank 值域/ysave,xsave 值域/r2V,r3V 哈希/gateTot/tail）
用法: python3 evidence/p109_recount.py [--dir=/tmp/p109v] [--pinprint]
"""
import argparse, hashlib, json, os, subprocess, tempfile
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
PINS={"tape_fuzz_long": {"ph$121e5": {"cN": 825, "vSp": 0, "vPat": 0, "morph": 2, "banks": ["0x06:825"], "r2Vh": "99ccefb60699b946", "r3Vh": "ab39714b0f3d65a8", "gSumGate": 417, "tail": {"stub": 123, "gate": 123, "sweep": 123, "shim": 123, "rec": 247, "jsr108": 435, "ring": 1487, "delta": 218, "nestA": 133}, "yset": ["0x1f:296", "0x34:529"], "xset": ["0x01:825"]}, "ph$1e923": {"cN": 1979, "vSp": 0, "vPat": 0, "morph": 1, "banks": ["0x06:1979"], "r2Vh": "94fd52168da5e12e", "r3Vh": "127d228c7b7b89b3", "gSumGate": 1979, "tail": {"stub": 1, "gate": 1, "sweep": 1, "shim": 1, "ring": 1}}, "ev": 2804, "evSha": "e9262de4c3da4de7", "gateTot": {"stub": 540, "gate": 540, "sweep": 540, "shim": 540, "rec": 1231, "jsr108": 3041, "ring": 10415, "delta": 1979, "nestA": 769, "nestD": 0}}, "tape_advL4": {"ph$121e5": {"cN": 1244, "vSp": 0, "vPat": 0, "morph": 2, "banks": ["0x06:1244"], "r2Vh": "ff33d6a199504c44", "r3Vh": "775a9c70020876bf", "gSumGate": 835, "tail": {}, "yset": ["0x1f:138", "0x34:1106"], "xset": ["0x01:1244"]}, "ph$1e923": {"cN": 1475, "vSp": 0, "vPat": 0, "morph": 1, "banks": ["0x06:1475"], "r2Vh": "39252160c7b1ef9e", "r3Vh": "928d81f28d33c00a", "gSumGate": 1475, "tail": {"stub": 1, "gate": 1, "sweep": 1, "shim": 1, "jsr108": 2, "ring": 8, "nestA": 1}}, "ev": 2719, "evSha": "3a15a50d2882e0c6", "gateTot": {"stub": 835, "gate": 835, "sweep": 835, "shim": 835, "rec": 950, "jsr108": 2138, "ring": 7229, "delta": 1475, "nestA": 456, "nestD": 19}}, "tape_play1": {"ph$121e5": {"cN": 1576, "vSp": 0, "vPat": 0, "morph": 2, "banks": ["0x06:1576"], "r2Vh": "9f4e549ba215b408", "r3Vh": "f1ed3ff0cc4f1a5c", "gSumGate": 788, "tail": {"rec": 200, "jsr108": 600, "ring": 1800, "delta": 600}, "yset": ["0x1f:694", "0x34:882"], "xset": ["0x01:1576"]}, "ph$1e923": {"cN": 3243, "vSp": 0, "vPat": 0, "morph": 1, "banks": ["0x06:3243"], "r2Vh": "c93f2a1b0b8e4065", "r3Vh": "96344ae732a4e766", "gSumGate": 3243, "tail": {"ring": 1}}, "ev": 4819, "evSha": "8fa1ec809b5746f8", "gateTot": {"stub": 788, "gate": 788, "sweep": 788, "shim": 788, "rec": 1503, "jsr108": 4245, "ring": 15276, "delta": 3243, "nestA": 1168, "nestD": 0}}}
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p109v")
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
def lg(ph): return (0xE000+(ph&0x1FFF)) if ph>=0x1C000 else ((0xA000+(ph&0x1FFF)) if ((ph>>13)&1) else (0x8000+(ph&0x1FFF)))
def jsrRet(ph):
    if P[ph]!=0x20: fail("ROM 现算：ph$%05x 不是 JSR"%ph)
    return lg(ph)+2
def bchk(ph,bs):
    for k,b in enumerate(bs):
        if P[ph+k]!=b: fail("ROM 字节漂移 ph$%05x+%d=%02x≠%02x"%(ph,k,P[ph+k],b))
# 门站字节（PHA 序／bank 压栈／保存值推导）——图案期望由这些现场推导，不抄结果
bchk(0x121c8,[0x8a,0x48,0x98,0x48])                 # txa pha / tya pha ⇒ st[1]=Ysave, st[2]=Xsave
bchk(0x1fc52,[0xad,0xff,0xbf,0x48]); bchk(0x1e7a2,[0xad,0xff,0xbf,0x48])  # lda $bfff; pha ⇒ bank 压栈
bchk(0x1e871,[0xa0]); bchk(0x1e877,[0xc8])          # 环 LDY #imm … INY
bchk(0x1e90f,[0xc8,0x98,0x48])                      # 处理器 INY/TYA/PHA ⇒ 保存值＝imm+2
SAVE=P[0x1e872]+2
E1,E2,E3=jsrRet(0x1fc5b),jsrRet(0x18048),jsrRet(0x1edc3)   # 121e5 真返回址三层
C1,C2=jsrRet(0x1e85c),jsrRet(0x1ed8c)                      # 1e923 真返回址两层
def lo(v): return v&0xff
def hi(v): return (v>>8)&0xff
def pat_a1d3(st):  # sp=$F6
    return (st[3]==lo(E1) and st[4]==hi(E1) and st[6]==lo(E2) and st[7]==hi(E2)
            and st[8]==lo(E3) and st[9]==hi(E3) and all(b==0xff for b in st[10:16]))
def pat_cmd(st):   # sp=$F9
    return (st[1]==SAVE and st[2]==lo(C1) and st[3]==hi(C1)
            and st[5]==lo(C2) and st[6]==hi(C2) and all(b==0xff for b in st[7:16]))
EXP={"ph$121e5":{"sp":0xF6,"pat":pat_a1d3,"bank":5,
      "lay":lambda st:{"ysave":st[1],"xsave":st[2],"ret1":lg(0x1fc5b),"bank":st[5],"ret2":lg(0x18048),"ret3":lg(0x1edc3)}},
     "ph$1e923":{"sp":0xF9,"pat":pat_cmd,"bank":4,
      "lay":lambda st:{"save":st[1],"ret1":lg(0x1e85c),"bank":st[4],"ret2":lg(0x1ed8c)}}}
def mshash(counter): return hashlib.md5(json.dumps(sorted(counter.items()),sort_keys=True).encode()).hexdigest()[:16]
def eqmap(a,b):
    A=dict(a); B=dict(b)
    return len(A)==len(B) and all(B.get(k)==v for k,v in A.items())
GAUGES=["stub","gate","sweep","shim","rec","jsr108","ring","delta","nestA","nestD"]
ans={}
for tb in BANDS:
    stf=os.path.join(DR,"A.%s.jsonl"%tb)
    if not os.path.exists(stf): fail("缺流件 "+stf)
    rows=[json.loads(x) for x in open(stf,encoding="utf-8") if x.strip()]
    meta=rows[0]; last=rows[-1]
    if meta.get("schema")!="dd2-noncall/v1" or meta.get("tape")!=tb: fail(tb+" 流 meta 不符")
    if meta["romMd5"]!=ROMMD5: fail(tb+" 流 romMd5 不符")
    if last.get("t")!="sum": fail(tb+" 流缺 sum 行")
    ev=[r for r in rows if r.get("t")=="c"]
    if last["ev"]!=len(ev): fail(tb+" sum.ev≠事件数")
    tail=last.get("tail",{})
    # p108 入库件（chimera 正对照基准）
    p108=[json.loads(x) for x in open(os.path.join(WS,"evidence","p108_cmpup_channel_%s.jsonl"%tb),encoding="utf-8") if x.strip()]
    p108m=[r for r in p108 if r.get("t")=="meta"][0]
    if p108m["budget"]!=meta["budget"] or p108m["pokeN"]!=meta["pokeN"]: fail(tb+" budget/pokeN ⇄p108 失配")
    p108st={r["ip"]:r for r in p108 if r.get("t")=="st" and r["ip"] in EXP}
    if set(p108st)!=set(EXP): fail(tb+" p108 两站行不齐")
    # 入库通道件（交叉复算基准）
    chan=[json.loads(x) for x in open(os.path.join(WS,"evidence","p109_noncall_channel_%s.jsonl"%tb),encoding="utf-8") if x.strip()]
    chanm=[r for r in chan if r.get("t")=="meta"][0]
    chanst={r["ip"]:r for r in chan if r.get("t")=="st"}
    if chanm["gateTot"]!=meta["gateTot"]: fail(tb+" gateTot ⇄通道件失配")
    A={}
    for ip in sorted(EXP):
        evs=[e for e in ev if e["ip"]==ip]
        if p108st[ip]["cN"]!=len(evs): fail(tb+" "+ip+" cN ⇄p108 失配")
        spV={}; r1V={}; r2V={}; r3V={}; lays={}; banks={}; yset=set(); xset=set()
        gsum={q:0 for q in GAUGES}; vSp=0; vPat=0; prev=None
        for e in evs:
            stk=e["stk"]
            if len(stk)!=16: fail(tb+" "+ip+" 栈宽")
            if e["sp"]!=EXP[ip]["sp"]: vSp+=1
            if not EXP[ip]["pat"](stk): vPat+=1
            r1=stk[1]|(stk[2]<<8); r2=stk[3]|(stk[4]<<8); r3=stk[5]|(stk[6]<<8)
            spV[e["sp"]]=spV.get(e["sp"],0)+1
            r1V[r1]=r1V.get(r1,0)+1; r2V[r2]=r2V.get(r2,0)+1; r3V[r3]=r3V.get(r3,0)+1
            k=json.dumps(EXP[ip]["lay"](stk),sort_keys=True); lays[k]=lays.get(k,0)+1
            banks[stk[EXP[ip]["bank"]]]=banks.get(stk[EXP[ip]["bank"]],0)+1
            if ip=="ph$121e5":
                yset.add(stk[1]); xset.add(stk[2])
                for q in GAUGES: gsum[q]+=e["g"][q]
                g=e["g"]["gate"]
                if g>1 and e["x"]!=0: fail(tb+" 交错律 gate>1 落 x=1 @f%d"%e["f"])
                if e["x"]==0 and g<1: fail(tb+" 交错律 x=0 无新环 @f%d"%e["f"])
                if g==0 and not (prev and prev["x"]==0): fail(tb+" 交错律同环二击 @f%d"%e["f"])
                if e["x"]==1 and g==1 and prev and prev["x"]==0: fail(tb+" 交错律 x=1 新环前击 x=0 @f%d"%e["f"])
                prev=e
            else:
                if e["g"]["delta"]!=1: fail(tb+" cmd 击 delta=%d @f%d"%(e["g"]["delta"],e["f"]))
                for q in GAUGES: gsum[q]+=e["g"][q]
        # chimera 正对照 ⇄ p108
        if not eqmap(spV.items(),map(tuple,p108st[ip]["spV"])): fail(tb+" "+ip+" spV ⇄p108 chimera 失配")
        if not eqmap(r1V.items(),map(tuple,p108st[ip]["r1V"])): fail(tb+" "+ip+" r1V ⇄p108 chimera 失配")
        # 全 10 计数 Σ+tail＝gateTot（比通道件子集更严）＋四门相等
        tl=tail.get(ip,{})
        for q in GAUGES:
            if gsum[q]+tl.get(q,0)!=meta["gateTot"][q]: fail(tb+" "+ip+" "+q+" Σ%d+tail%d≠%d"%(gsum[q],tl.get(q,0),meta["gateTot"][q]))
        for q in ["gate","sweep","shim"]:
            if meta["gateTot"][q]!=meta["gateTot"]["stub"]: fail(tb+" 四门不等@"+q)
        # 交叉 ⇄ 入库通道件
        cs=chanst[ip]
        if (cs["cN"],cs["vSp"],cs["vLayer"],cs["morph"])!=(len(evs),vSp,vPat,len(lays)): fail(tb+" "+ip+" ⇄通道件答案失配")
        if cs["gTot"]!=gsum: fail(tb+" "+ip+" gTot ⇄通道件失配")
        A[ip]={"cN":len(evs),"vSp":vSp,"vPat":vPat,"morph":len(lays),
               "banks":sorted("0x%02x:%d"%(k,v) for k,v in banks.items()),
               "r2Vh":mshash(r2V),"r3Vh":mshash(r3V),"gSumGate":gsum["gate"] if ip=="ph$121e5" else gsum["delta"],
               "tail":{q:v for q,v in tl.items() if v}}
        if ip=="ph$121e5":
            A[ip]["yset"]=sorted("0x%02x:%d"%(y,sum(1 for e in evs if e["stk"][1]==y)) for y in yset)
            A[ip]["xset"]=sorted("0x%02x:%d"%(x,sum(1 for e in evs if e["stk"][2]==x)) for x in xset)
    A["ev"]=len(ev); A["evSha"]=last["evSha"][:16]; A["gateTot"]=meta["gateTot"]
    ans[tb]=A
    print("OK %s ev=%d evSha=%s"%(tb,len(ev),last["evSha"][:16]))
if ap.parse_args().pinprint:
    print(json.dumps({"PINS":ans},ensure_ascii=False,indent=1))
else:
    if not PINS: fail("PINS 未回填")
    for tb in BANDS:
        if PINS.get(tb)!=ans[tb]:
            d={k:(PINS[tb].get(k),ans[tb][k]) for k in ans[tb] if PINS[tb].get(k)!=ans[tb][k]}
            fail(tb+" 答案钉失配 "+json.dumps(d,ensure_ascii=False)[:400])
    print("答案钉三带逐字命中")
