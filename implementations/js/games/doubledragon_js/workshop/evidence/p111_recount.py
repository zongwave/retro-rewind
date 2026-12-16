#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b111 独立复算（python 独立实现，与 JS 通道件零共享代码）：
  ① 重建 ROM＋md5 钉；六站形态由 ROM 字节现场推导（opcode 序列＋操作数字节，不抄 JS 结论）
  ② 写面：五站归属闭合＋chan 与基址相符＋RMW 两笔律（dummy 笔 v==pre，final 笔才判等式）
  ③ 值等式逐笔复算：rolPad／oraMerge／debRing($E2 组／$DC 组)／清块常量；dummy 笔回写等式
  ④ 协议影子复放：S 电平→移位指针 k→口 1 读位；窗口位算 E0==Σ b_k<<(7−k)⇒bit4==b3；
     另算帧末 bit4 ⇄ 当帧／次帧磁带位 3（调度层读到的是哪一帧的手）
  ⑤ bit4 方向律：装载站＝移位(新4＝旧3)、合并站＝只置、消抖环＝只清、清块＝只清
  ⑥ 计数恒等 ⇄ 流件 sum 行 ⇄ 入库通道件 station/sum 行
  ⑦ 答案钉：逐带（ev/evSha/站点 fin·dummy·flip/窗数/值域哈希/帧末 bit4 三档/喂位 k 直方）
用法: python3 evidence/p111_recount.py [--dir=/tmp/p111v] [--pinprint]
"""
import argparse, hashlib, json, os, subprocess, tempfile, collections
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]
FRAMES={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
PINS={'tape_fuzz_long': {'ev': 48213, 'evSha': '343f758d536d868b', 'W': 23455, 'final': 13031, 'dummy': 10424, 'R1': 10424, 'R2': 10424, 'S': 2607, 'sHigh': 1303, 'sLow': 1303, 'sInit': 1, 'C': 1303, 'windows': 1303, 'winFull': 1303, 'winLen': '35ca20393ec31532', 'kFe': 'd0cbd86b99745c33', 'kFeN': {'0': 1303, '1': 1303, '2': 1303, '3': 1303, '4': 1303, '5': 1303, '6': 1303, '7': 1303}, 'fin_by_site': {'1f679': 1, '1fd9a': 1303, '1fe00': 10424, '1fe16': 1303}, 'flip_by_site': {'1f679': 1, '1fd9a': 351, '1fe00': 1869}, 'flip4': 2221, 'b4b3': 1303, 'b4t3': 1303, 'domN': 250, 'domH': '07437f8c5501cd92', 'endBit4': {'none': 2, 'ok': 1903, 'bad': 695, 'stale': 344, 'win': 351, 'winIsRing': 351, 'ringclrFrames': 351, 'winFrames': 1303}}, 'tape_advL4': {'ev': 117588, 'evSha': '0a4df0181957aa4a', 'W': 57205, 'final': 31781, 'dummy': 25424, 'R1': 25424, 'R2': 25424, 'S': 6357, 'sHigh': 3178, 'sLow': 3178, 'sInit': 1, 'C': 3178, 'windows': 3178, 'winFull': 3178, 'winLen': 'bcb94f6c9b8f64f2', 'kFe': 'b2c36c9da9d1cbee', 'kFeN': {'0': 3178, '1': 3178, '2': 3178, '3': 3178, '4': 3178, '5': 3178, '6': 3178, '7': 3178}, 'fin_by_site': {'1f679': 1, '1fd9a': 3178, '1fe00': 25424, '1fe16': 3178}, 'flip_by_site': {'1f679': 1, '1fd9a': 6, '1fe00': 662}, 'flip4': 669, 'b4b3': 3178, 'b4t3': 3178, 'domN': 57, 'domH': '256fc09107144540', 'endBit4': {'none': 2, 'ok': 4181, 'bad': 17, 'win': 6, 'winIsRing': 6, 'stale': 11, 'ringclrFrames': 6, 'winFrames': 3178}}, 'tape_play1': {'ev': 164097, 'evSha': 'ee628e340994e5a2', 'W': 79831, 'final': 44351, 'dummy': 35480, 'R1': 35480, 'R2': 35480, 'S': 8871, 'sHigh': 4435, 'sLow': 4435, 'sInit': 1, 'C': 4435, 'windows': 4435, 'winFull': 4435, 'winLen': '98624f42f550e955', 'kFe': '1c11b3e4ad6fae47', 'kFeN': {'0': 4435, '1': 4435, '2': 4435, '3': 4435, '4': 4435, '5': 4435, '6': 4435, '7': 4435}, 'fin_by_site': {'1f679': 1, '1fd9a': 4435, '1fe00': 35480, '1fe16': 4435}, 'flip_by_site': {'1f679': 1, '1fd9a': 18, '1fe00': 142}, 'flip4': 161, 'b4b3': 4435, 'b4t3': 4435, 'domN': 36, 'domH': '47f21dc9cea341e6', 'endBit4': {'none': 2, 'ok': 5945, 'bad': 53, 'win': 18, 'winIsRing': 18, 'stale': 35, 'ringclrFrames': 18, 'winFrames': 4435}}}
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p111v")
ap.add_argument("--pinprint",action="store_true")
DR=os.path.abspath(ap.parse_args().dir)
def fail(m): raise SystemExit("FAIL "+m)
# ── ① ROM 现场推导 ────────────────────────────────────────────────────────
with tempfile.TemporaryDirectory() as t:
    o=os.path.join(t,"dd2.nes")
    r=subprocess.run(["node",os.path.join(WS,"tools","rom_image.js"),"--restore",o],capture_output=True,text=True,cwd=WS)
    if r.returncode!=0: fail("ROM 重建不出："+(r.stdout+r.stderr)[-200:])
    blob=open(o,"rb").read()
if hashlib.md5(blob).hexdigest()!=ROMMD5: fail("ROM md5 不符")
P=blob[16:]
def bchk(ph,bs,tag):
    for k,b in enumerate(bs):
        if P[ph+k]!=b: fail("ROM 字节漂移[%s] ph$%05x+%d=%02x≠%02x"%(tag,ph,k,P[ph+k],b))
def hx(ph): return "ph$%05x"%ph
# 环体十二步：lda $4016 / lsr / rol $e0 / lsr / rol $4 / lda $4017 / lsr / rol $e1 / lsr / rol $5 / dex / bne −22
LOOP=0x1fdfc
bchk(LOOP,[0xad,0x16,0x40,0x4a,0x26,0xe0,0x4a,0x26,0x04,0xad,0x17,0x40,0x4a,0x26,0xe1,0x4a,0x26,0x05,0xca,0xd0],"环体")
rel=P[LOOP+20]-256 if P[LOOP+20]>127 else P[LOOP+20]
if rel+LOOP+21!=LOOP: fail("环体回边目标 ph$%05x 不是环体头"%(rel+LOOP+21))
ROL=hx(LOOP+4)                       # rol $e0
ST0,ST1=0x1fdf3,0x1fdf7
bchk(0x1fdf0,[0xa6,0xe5,0xe8,0x8e,0x16,0x40,0xca,0x8e,0x16,0x40,0xa2,0x08],"锁存段")
# 锁存脉冲＝(m[$E5]+1) 写 $4016 → m[$E5] 写 $4016：脉宽由 $E5 定，带内 m[$E5]＝0 ⇒ 恰好一次下降沿
MERGE=hx(0x1fe16); bchk(0x1fe12,[0xa5,0x04,0x05,0xe0,0x85,0xe0],"合并站")
RING=hx(0x1fd9a);  bchk(0x1fd93,[0xb5,0xe0,0xa8,0x55,0xe2,0x35,0xe0,0x95,0xe0,0x94,0xe2,0xca,0x10],"消抖环")
DEAD=hx(0x1fde8);  bchk(0x1fde1,[0xb5,0xe0,0xa8,0x55,0xdc,0x35,0xe0,0x95,0xe0,0x94,0xdc,0xca,0x10],"死支环")
# 两环只差回写表基址（$E2 组／$DC 组）＋各自的 bpl 回边目标
for _tgt,_base in [(0x1fd9f,0x1fd93),(0x1fded,0x1fde1)]:
    _rel=P[_tgt+1]-256 if P[_tgt+1]>127 else P[_tgt+1]
    if _rel+_tgt+2!=_base: fail("环回边 ph$%05x 不指回环头"%_tgt)
CLEAR=hx(0x1f679); bchk(0x1f675,[0xa2,0x07,0xa9,0x00,0x9d,0xdc,0x00,0xca,0x10,0xfa,0x60],"清块环")
rel=P[0x1f67e]-256 if P[0x1f67e]>127 else P[0x1f67e]
if rel+0x1f67d+2!=0x1f679: fail("清块环回边不指回写手")
CLR_X0,CLR_VAL=P[0x1f676],P[0x1f678]
SINIT=hx(0x1ffaa); bchk(0x1ffa8,[0x86,0xe5,0x8e,0x16,0x40],"复位清 $4016")
if CLR_X0!=7 or CLR_VAL!=0: fail("清块常量异常")
ROSTER={ROL:"rolPad",MERGE:"oraMerge",RING:"debRing_e2",DEAD:"debRing_dc",CLEAR:"clearAlias"}
STROBE_HI,STROBE_LO,STROBE_INIT=hx(ST0),hx(ST1),SINIT
print("PASS ① ROM 六站字节现场推导：环体@%s rol=%s 锁存=%s+%s 复位清=%s 合并=%s 消抖=%s 死支=%s 清块=%s(X0=%d,常量=%d)"
      %(hx(LOOP),ROL,STROBE_HI,STROBE_LO,SINIT,MERGE,RING,DEAD,CLEAR,CLR_X0,CLR_VAL))
class Cnt(collections.Counter):
    def __getattr__(self,k):
        return 0 if k.startswith("_") else self[k]
    def __setattr__(self,k,v): self[k]=v
def mshash(c): return hashlib.md5(json.dumps(sorted(c.items()),sort_keys=True).encode()).hexdigest()[:16]
# ── 逐带复算 ─────────────────────────────────────────────────────────────
tape_cache={}
def tape_of(tb):
    if tb not in tape_cache:
        tape_cache[tb]=json.load(open(os.path.join(WS,"tapes",tb+".json"),encoding="utf-8"))["frames"]
    return tape_cache[tb]
def wcheck(w,bitfn):
    # window settlement: (rebuilt==observed, bit4==b3, bit4==tape bit3); short window -> None
    if w is None or len(w["b"])<8: return None
    b=w["b"]; exp=0
    for i in range(8): exp|=((b[i]&1)<<(7-i))&0xff
    return (exp==w["e0"], ((w["e0"]>>4)&1)==b[3], ((w["e0"]>>4)&1)==bitfn(w["f"],3))

RESULT={}
for tb in BANDS:
    fp=os.path.join(DR,"A.%s.jsonl"%tb)
    if not os.path.exists(fp): fail("缺流件 "+fp)
    rows=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    meta,sumr,evs=rows[0],rows[-1],rows[1:-1]
    tape=tape_of(tb)
    bit=lambda f,k: ((tape[f]>>k)&1) if f<len(tape) else None
    if meta.get("romMd5")!=ROMMD5: fail(tb+" 流件 romMd5 不符")
    for key,want in [("rol",ROL),("merge",MERGE),("ring",RING),("dead",DEAD),("loop",hx(LOOP)),("clearAlias" if "clearAlias" in meta.get("clear",{}) else "alias",CLEAR)]:
        if meta["sites"].get(key,meta.get("clear",{}).get("alias"))!=want: fail(tb+" 站点不符 "+key)
    g=collections.Counter(); cnt=Cnt(); st=collections.Counter(); flip=collections.Counter()
    dom=set(); winlen=collections.Counter(); kfe=collections.Counter()
    # ② 归属＋③ 等式＋⑤ 方向
    held=None; kk=0; curK=None; win=None
    winfr=set(); ringclr=set()   # 锁存窗所在帧／消抖环清掉 bit4 的帧
    wins=0; winFull=0; winBad=0; b4b3=0; b4b3bad=0; b4t3=0; b4t3bad=0
    e0carry=None; fend=[]            # 帧末 bit4 三档
    for e in evs:
        t=e.get("t")
        if t=="S":
            cnt.S+=1; v=e["v"]&1
            if e["ip"]==STROBE_HI: cnt.sHigh+=1
            elif e["ip"]==STROBE_LO: cnt.sLow+=1
            elif e["ip"]==STROBE_INIT: cnt.sInit+=1
            else: g["S站未归"]+=1
            if held==1 and v==0:
                winfr.add(e["f"])
                kk=0
                if win is not None:
                    if len(win["b"])>=8: winFull+=1
                    else: g["窗未满8"]+=1
                    winlen[len(win["b"])]+=1
                win={"b":[],"pre":None,"e0":None,"f":e["f"]}; wins+=1
            held=v; continue
        if t=="C": cnt.C+=1; continue
        if t=="R":
            if e["port"]==1:
                cnt.R1+=1
                k=None if (held is None or held==1) else kk
                if held is not None and held!=1 and kk<8: kk+=1
                exp=(None if held is None else (bit(e["f"],0) if held==1 else (1 if (k is None or k>=8) else bit(e["f"],k))))
                if exp is not None and e["bit"]!=exp: g["读位失配"]+=1
                e["_k"]=k
            else:
                cnt.R2+=1
                if e["bit"]!=0 or e.get("rv")!=0x40: g["口2非释放"]+=1
            continue
        if t!="W": continue
        cnt.W+=1
        if e.get("chan")=="poke": cnt.poke+=1; continue
        ip=e.get("ip")
        if ip not in ROSTER: g["写手未归"]+=1; continue
        nm=ROSTER[ip]
        if e.get("phase")=="dummy":
            cnt.dummy+=1
            if e["v"]!=e["pre"]: g["RMW回写不等"]+=1
            continue
        cnt.final+=1; st[ip]+=1; dom.add(e["pre"]); dom.add(e["v"])
        pre,v=e["pre"],e["v"]
        if nm=="rolPad":
            cnt.rolF+=1
            if e["pad"] is not None and (((pre<<1)|e["pad"])&0xff)!=v: g["rolPad 等式破"]+=1
            if win is not None:
                if win["pre"] is None: win["pre"]=pre
                if len(win["b"])<16: win["b"].append(e["pad"])
                win["e0"]=v
        elif nm=="oraMerge":
            cnt.mergeF+=1
            if (pre|e["s4"])!=v: g["合并等式破"]+=1
            if e["s4"]!=0: g["合并站 $04 非零"]+=1
        elif nm in ("debRing_e2","debRing_dc"):
            rb=e["srx"] if nm=="debRing_e2" else e["sdc"]
            if (pre&(pre^rb))!=v: g["消抖等式破"]+=1
        elif nm=="clearAlias":
            cnt.clearF+=1
            if v!=CLR_VAL or e["x"]!=(0xe0-0xdc): g["清块别名异常"]+=1
        if (pre^v)&0x10:
            cnt.flip4+=1; flip[ip]+=1
            p4,v4=(pre>>4)&1,(v>>4)&1
            if ip==RING and ((pre>>4)&1)==1 and ((v>>4)&1)==0: ringclr.add(e["f"])
            if nm=="rolPad":
                if v4!=((pre>>3)&1): g["移位方向律破"]+=1
            elif nm=="oraMerge":
                if not (p4==0 and v4==1): g["合并方向律破"]+=1
            elif nm in ("debRing_e2","debRing_dc","clearAlias"):
                if not (p4==1 and v4==0): g["清零方向律破"]+=1
        e0carry=(v,e["f"])
    if win is not None and len(win["b"])>=8: winFull+=1
    # ④ 窗口位算
    held=None; win=None
    for e in evs:
        t=e.get("t")
        if t=="S":
            v=e["v"]&1
            if held==1 and v==0:
                r=wcheck(win,bit)
                if r:
                    if not r[0]: winBad+=1
                    if r[1]: b4b3+=1
                    else: b4b3bad+=1
                    if r[2]: b4t3+=1
                    else: b4t3bad+=1
                win={"b":[],"e0":None,"f":e["f"]}
            held=v; continue
        if t=="W" and e.get("ip")==ROL and e.get("phase")=="final" and win is not None:
            if len(win["b"])<16: win["b"].append(e["pad"])
            win["e0"]=e["v"]
    # 帧末 bit4 ⇄ 磁带位 3（当帧／次帧）
    r=wcheck(win,bit)
    if r:
        if not r[0]: winBad+=1
        if r[1]: b4b3+=1
        else: b4b3bad+=1
        if r[2]: b4t3+=1
        else: b4t3bad+=1
    last={}
    for e in evs:
        if e.get("t")=="W" and e.get("phase")=="final" and e.get("chan")!="poke": last[e["f"]]=e["v"]
    cur=None; end4=collections.Counter()
    for f in range(FRAMES[tb]):
        if f in last: cur=last[f]
        b=(cur>>4)&1 if cur is not None else None
        end4["none" if b is None else ("ok" if b==bit(f,3) else "bad")]+=1
        if b is not None and b!=bit(f,3):
            end4["win" if f in winfr else "stale"]+=1
            if f in winfr: end4["winNotRing" if f not in ringclr else "winIsRing"]+=1
    # 喂位 k 直方（rol final 紧跟的口 1 读）
    curK=None
    for e in evs:
        if e.get("t")=="R" and e.get("port")==1: curK=e.get("_k")
        if e.get("t")=="W" and e.get("ip")==ROL and e.get("phase")=="final": kfe[str(curK)]+=1
    idents={"C8_R1":cnt.C*8-cnt.R1,"R1_R2":cnt.R1-cnt.R2,"R1_rolF":cnt.R1-cnt.rolF,
      "sHi_win":cnt.sHigh-wins,"sLo_win":cnt.sLow-wins,"sHi_C":cnt.sHigh-cnt.C,
      "S_parts":cnt.S-(cnt.sHigh+cnt.sLow+cnt.sInit),
      "sumW":sumr["W"]-cnt.W,"sumR":sumr["R"]-(cnt.R1+cnt.R2),"sumS":sumr["S"]-cnt.S,"sumC":sumr["C"]-cnt.C}
    for k,vv in idents.items():
        if vv!=0: fail(tb+" 恒等 "+k+"="+str(vv))
    if sum(g.values())!=0: fail(tb+" 复算违例 "+str(dict(g)))
    mf=set(f for f in range(FRAMES[tb]) if last.get(f) is not None and ((last[f]>>4)&1)!=bit(f,3) and f in winfr)
    if mf!=ringclr: fail(tb+" 帧末有窗失配帧集不等于消抖环清 bit4 帧集（差 %d）"%len(mf^ringclr))
    end4["ringclrFrames"]=len(ringclr); end4["winFrames"]=len(winfr)
    if winBad or b4b3bad or b4t3bad: fail(tb+" 位算失配 winBad=%d b4b3bad=%d b4t3bad=%d"%(winBad,b4b3bad,b4t3bad))
    RESULT[tb]={"ev":sumr["ev"],"evSha":sumr["evSha"],"W":cnt.W,"final":cnt.final,"dummy":cnt.dummy,
      "R1":cnt.R1,"R2":cnt.R2,"S":cnt.S,"sHigh":cnt.sHigh,"sLow":cnt.sLow,"sInit":cnt.sInit,"C":cnt.C,
      "windows":wins,"winFull":winFull,"winLen":mshash(winlen),"kFe":mshash(kfe),"kFeN":dict(kfe),
      "fin_by_site":{k.split("$")[1]:v for k,v in sorted(st.items())},
      "flip_by_site":{k.split("$")[1]:v for k,v in sorted(flip.items())},
      "flip4":cnt.flip4,"b4b3":b4b3,"b4t3":b4t3,"domN":len(dom),"domH":mshash({("0x%02x"%d):1 for d in dom}),
      "endBit4":dict(end4)}
    print("PASS ②-⑥ %-16s W=%d final=%d dummy=%d R1=%d R2=%d S=%d(hi%d/lo%d/init%d) C=%d 窗=%d(满8 %d) flip4=%d bit4==b3 %d/%d bit4==磁带3 %d/%d 值域 %d 个"%(
      tb,cnt.W,cnt.final,cnt.dummy,cnt.R1,cnt.R2,cnt.S,cnt.sHigh,cnt.sLow,cnt.sInit,cnt.C,wins,winFull,cnt.flip4,b4b3,b4b3+b4b3bad,b4t3,b4t3+b4t3bad,len(dom)))
# ── ⑥′ 与入库通道件互校 ───────────────────────────────────────────────────
for tb in BANDS:
    cf=os.path.join(WS,"evidence","p111_e0_channel_%s.jsonl"%tb)
    if not os.path.exists(cf): fail("缺入库通道件 "+cf)
    cs=[json.loads(l) for l in open(cf,encoding="utf-8") if l.strip()]
    srow=cs[-1]; R=RESULT[tb]
    if srow["counters"]["windows"]!=R["windows"]: fail(tb+" 通道件窗数不符")
    if srow["counters"]["flip4"]!=R["flip4"]: fail(tb+" 通道件翻转数不符")
    for row in cs:
        if row.get("t")!="station": continue
        ip=row["key"].split()[0].split("$")[1]
        if row["fin"]!=R["fin_by_site"].get(ip): fail(tb+" 通道件站终笔不符 "+ip)
    if srow["tape3AtBit4"]["bad"]!=0 or srow["tape3EndOfWindow"]["bad"]!=0: fail(tb+" 通道件位算有失配")
print("PASS ⑥′ 三带 ⇄ 入库通道件互校（窗数／翻转数／逐站终笔）")
print(json.dumps(RESULT,ensure_ascii=False,indent=1))
if ap.parse_args().pinprint:
    print("# —— 贴进 PINS ——"); print("PINS="+repr(RESULT))
if PINS:
    for tb in BANDS:
        if tb not in PINS: fail("钉缺带 "+tb)
        for k,v in PINS[tb].items():
            if RESULT[tb].get(k)!=v: fail(tb+" 钉不符 "+k+" 钉="+repr(v)+" 实="+repr(RESULT[tb].get(k)))
    print("PASS ⑦ 答案钉三带逐项命中（%d 项）"%sum(len(v) for v in PINS.values()))
