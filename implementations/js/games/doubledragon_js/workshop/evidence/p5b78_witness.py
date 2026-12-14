#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b78 证人：从**事件流**独立复算 $03c1,x 读侧的全部命题。
口径：
  · 只吃 tools/c03c1_reads.js 落的 jsonl（事件流＝执行序）与 json 里的总线计数（另一条通道），
    **不吃工具自己算好的判据**；名册在本文件独立抄一份，与事件流对账（抄错 ⇒ W1 立刻红）。
  · 所有账本一律**单趟时间序**（按事件序号 s 走），不许先建最终账本再回头解释历史读数——
    本件首版就是这么写的，于是把 179/14/490 笔读数判成「来源未归属」（假红），
    修成单趟之后四带 100% 归到「最近记录」。教训写进证据文 §7。
  · 事件流只在观测窗口内，所以**窗口起点之前的历史不可见**：账本没有种子的读数单列
    「窗口起点前已记录」一类（只在 from>0 的带允许出现），不算失败也不算归属。
用法：python3 evidence/p5b78_witness.py <RUN目录> [--pin 钉档] [--pindump 输出] [--bands 0,1,2,3]"""
import json,os,sys,collections
RUN=os.path.abspath(sys.argv[1] if len(sys.argv)>1 else ".")
def opt(n,d=None):
    return sys.argv[sys.argv.index(n)+1] if n in sys.argv else d
PINP=opt("--pin"); PDUMP=opt("--pindump")
BANDS=[int(x) for x in (opt("--bands","0,1,2,3")).split(",")]
# ── 名册（独立副本；与工具声明同源于 P5b78 反汇编，抄错＝W1 红）────────────────
RD_SITES={"R1":0x08c9f,"R2":0x08f5a,"R3":0x0ae5c,"R4":0x0b19a,"R5":0x0b1da,"R6":0x0b1fb,
          "R7":0x0b2cc,"R8":0x0b32e,"R9":0x0b26a}
BR_OF={"R1":(0x08ca4,"beq","bit"),"R2":(0x08f5f,"bne","bit"),"R3":(0x0ae61,"beq","bit"),
       "R4":(0x0b19d,"beq","cmp"),"R5":(0x0b1dd,"beq","cmp"),"R6":(0x0b1fe,"beq","cmp")}
CMP_IDS=("R4","R5","R6")
GATE_OF={"R4":0x0b193,"R5":0x0b1d3,"R6":0x0b1f4}          # 比较读的前置闸门（$03E0,Y 与另一槽号比较）
REC_RD={"R7":(0x0b2cc,0x0b2d1,0x0b2d5),"R8":(0x0b32e,0x0b333,0x0b337),"R9":0x0b26a}
REC_3EE=(0x0b2d1,0x0b333,0x0b26f); REC_3E0=(0x0b2d5,0x0b337,0x0b273)
WR_SITES={"W1":0x080b4,"W2":0x098d8}; MS_SITE=0x1fd7b
PH=lambda n:"ph$%05x"%n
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
    with open(os.path.join(RUN,"b%d.json"%b),encoding="utf-8") as f:
        meta=json.load(f)
    ev.sort(key=lambda e:e["s"])
    assert all(ev[i]["s"]<ev[i+1]["s"] for i in range(len(ev)-1)),"事件序号不单调"
    return ev,meta
PINS={}
for b in BANDS:
    ev,meta=load(b); tag="带%d"%b; FROM=meta["from"]
    rd=[e for e in ev if e["t"]=="rd"]; br=[e for e in ev if e["t"]=="br"]
    cs=[e for e in ev if e["t"]=="cs"]; wr=[e for e in ev if e["t"]=="wr"]
    ms=[e for e in ev if e["t"]=="ms"]; msin=[e for e in ms if e.get("inwin")==1]
    print("── %s tape=%s frames=%s from=%s 事件=%d"%(tag,meta["tape"],meta["frames"],FROM,len(ev)))
    # W1 事件流站点必须全部在名册内（工具改钩点／名册抄错都会在这里露）
    seen=set(e["ph"] for e in ev)
    allow=set(PH(v) for v in list(RD_SITES.values())+list(WR_SITES.values())+[MS_SITE])
    allow|=set(PH(v[0]) for v in BR_OF.values())
    allow|=set(PH(k) for k in REC_3EE+REC_3E0)
    allow|=set(PH(v) for v in GATE_OF.values())
    allow|=set(PH(k) for k in (0x08ca6,0x08f61,0x08f64,0x0ae63,0x0b19f,0x0b1df,0x0b200,0x1b1ca))
    unknown=sorted(seen-allow)
    ck(tag+" W1 事件流站点全在名册内",not unknown,"名册外站点 "+",".join(unknown) if unknown else "站点 %d 种全部在册"%len(seen))
    # W2 总线恒等（json 总线计数 vs 事件流重算）
    bus=meta["pin"]["bus"]; wantR=len(rd)+2*len(wr)+len(msin); wantW=2*len(wr)+len(msin)
    ck(tag+" W2 总线恒等（两通道）",bus["rd"]==wantR and bus["wr"]==wantW,
       "总线读 %d vs 事件重算 %d；总线写 %d vs %d（读站 %d／inc %d／窗口内填充 %d）"
       %(bus["rd"],wantR,bus["wr"],wantW,len(rd),len(wr),len(msin)))
    # W3 索引⊆0..6
    bad=collections.defaultdict(set)
    for e in rd:
        if e["idx"]>6: bad[e["id"]].add(e["idx"])
    ck(tag+" W3 读站索引⊆0..6",not bad,
       "；".join("%s 越界 %s"%(k,sorted(v)) for k,v in bad.items()) if bad
       else "；".join("%s=%s"%(k,sorted(set(e["idx"] for e in rd if e["id"]==k))) for k in RD_SITES if any(e["id"]==k for e in rd)) or "无样本")
    # W4 闭包恒等（后果站到达 vs 全部静态入边实测）
    def brt(ph): return sum(1 for e in br if e["ph"]==PH(ph) and e["taken"]==1)
    def brn(ph): return sum(1 for e in br if e["ph"]==PH(ph) and e["taken"]==0)
    def cs_at(ph): return sum(1 for e in cs if e["ph"]==PH(ph))
    for rid,leg,inb in (("R1",0x08ca6,[("n",0x08ca4)]),("R2",0x08f61,[("n",0x08f5f)]),
                        ("R3",0x0ae63,[("n",0x0ae61)]),("R6",0x0b200,[("t",0x0b1f4),("n",0x0b1fe)]),
                        ("R5",0x0b1df,[("t",0x0b1d3),("n",0x0b1dd),("j",0x1b1ca)]),
                        ("R4",0x0b19f,[("t",0x0b15f),("t",0x0b163),("t",0x0b180),("t",0x0b182),("t",0x0b193),("n",0x0b19d)])):
        got=cs_at(leg); pred=0
        for kind,ph in inb:
            pred+= cs_at(ph) if kind=="j" else (brt(ph) if kind=="t" else brn(ph))
        ck(tag+" W4 %s 后果站 %s 到达＝入边合计"%(rid,PH(leg)),got==pred,
           "后果站 %d＝入边 %d"%(got,pred),got==0 and pred==0)
    # W5 谓词多重集恒等
    for rid,(bph,bmn,kind) in BR_OF.items():
        rs=[e for e in rd if e["id"]==rid]
        if kind=="bit": tset=sum(1 for e in rs if ((e["val"]&2)!=0)==(bmn=="bne"))
        else:           tset=sum(1 for e in rs if (e["a"]==e["val"])==(bmn=="beq"))
        t=brt(bph); n=brn(bph)
        ck(tag+" W5 %s 谓词多重集＝走向多重集"%rid,tset==t and len(rs)-tset==n,
           "谓词真 %d/假 %d vs 跳 %d/不跳 %d"%(tset,len(rs)-tset,t,n),len(rs)==0)
    # W6 每槽值账本（单趟）
    led={}; badp=[]; badn=[]; badr=[]
    # W7b 记录账本（单趟，与 W6 同一条时间线）
    l3ee={}; l3e0={}; hist=collections.defaultdict(set); cls=collections.Counter(); badv=[]
    delta=collections.Counter(); nmatch=0
    # W10 记录站值流配对
    last={}; trip=0; tripbad=[]; crossf=0
    CSREC3EE={PH(k):("3ee",None) for k in REC_3EE}; CSREC3E0={PH(k):("3e0",None) for k in REC_3E0}
    RECOF={PH(0x0b2d1):"R7",PH(0x0b333):"R8",PH(0x0b26f):"R9"}
    for e in ev:
        if e["t"]=="ms":
            # ★量具自纠：ms 的 ea 是全址（$03c1），rd/wr 的 ea 是掩码址（$c1）⇒ 一律按低 8 位入账
            if e.get("inwin")==1: led[e["ea"]&0xff]=e["val"]
            ea=e["ea"]
            if 0x03e0<=ea<=0x03e6: l3e0[ea-0x03e0]=e["val"]
            elif 0x03ee<=ea<=0x03f4:
                l3ee[ea-0x03ee]=e["val"]; hist[ea-0x03ee].add(e["val"])
        elif e["t"]=="wr":
            if e["ea"] in led and led[e["ea"]]!=e["pre"] and len(badp)<3:
                badp.append("f%d $%02x 账本%d≠pre%d"%(e["f"],e["ea"],led[e["ea"]],e["pre"]))
            if (e["pre"]+1)&0xff!=e["post"] and len(badn)<3:
                badn.append("f%d $%02x %d→%d"%(e["f"],e["ea"],e["pre"],e["post"]))
            led[e["ea"]]=e["post"]
        elif e["t"]=="cs":
            if e["ph"] in CSREC3EE:
                k=e["x"]; l3ee[k]=e["a"]; hist[k].add(e["a"])
            elif e["ph"] in CSREC3E0:
                l3e0[e["x"]]=e["y"]
            rid=RECOF.get(e["ph"])
            if rid:
                r=last.get(rid)
                if r is None: tripbad.append("f%d %s 无读可配"%(e["f"],rid))
                else:
                    trip+=1
                    if r["val"]!=e["a"] or r["y"]!=e["y"]:
                        tripbad.append("f%d %s 读数%d/A%d 源槽%d/%d"%(e["f"],rid,r["val"],e["a"],r["y"],e["y"]))
                    if r["f"]!=e["f"]: crossf+=1
        elif e["t"]=="rd":
            if e["ea"] in led and led[e["ea"]]!=e["val"] and len(badr)<3:
                badr.append("f%d $%04x 账本%d≠读数%d"%(e["f"],e["ea"],led[e["ea"]],e["val"]))
            if e["id"] in ("R7","R8","R9"): last[e["id"]]=e
            if e["id"] in CMP_IDS:
                y=e["y"]
                if e["a"]!=e["v3ee"] and len(badv)<3: badv.append("f%d A=%d≠$03EE,%d=%d"%(e["f"],e["a"],y,e["v3ee"]))
                cur=l3ee.get(y,None)
                if cur is None: cls["窗口起点前已记录"]+=1
                elif cur==e["a"]: cls["最近记录"]+=1
                elif e["a"] in hist.get(y,set()): cls["更早记录"]+=1
                else: cls["未归属"]+=1
                d=(e["val"]-e["a"])&0xff; delta[d]+=1
                if e["a"]==e["val"]: nmatch+=1
    ck(tag+" W6 每槽值账本⇄读侧现场",not badp and not badn and not badr,
       "写事件 %d（窗口内填充 %d＋inc %d）；pre 不符 %d／inc 数值不符 %d／读数不符 %d%s"
       %(len(msin)+len(wr),len(msin),len(wr),len(badp),len(badn),len(badr),
         (" 例:"+" ".join(badr or badp or badn)) if (badp or badn or badr) else ""))
    ncmp=sum(1 for e in rd if e["id"] in CMP_IDS)
    ck(tag+" W7 比较侧现场自洽（A＝$03EE,Y 直读）",not badv,"不符 %d"%len(badv)+(" 例:"+" ".join(badv) if badv else ""),ncmp==0)
    # W7b 比较侧来源闭合：更早记录／未归属必须 0；「窗口起点前已记录」只允许出现在 from>0 的带
    ck(tag+" W7b 比较侧来源闭合",cls["更早记录"]==0 and cls["未归属"]==0 and (FROM>0 or cls["窗口起点前已记录"]==0),
       " ".join("%s=%d"%(k,v) for k,v in sorted(cls.items()))
       +("  ← from=%d＝窗口起点之前不可见（不是失败，也不是归属）"%FROM if FROM and cls["窗口起点前已记录"] else ""),ncmp==0)
    ck(tag+" W7c 记录站覆盖面（页填充把 $03E0/$03EE 一并清零）",
       (not ms) or (all(any(e["ea"]==0x03ee+k for e in ms) for k in range(7))
                    and all(any(e["ea"]==0x03e0+k for e in ms) for k in range(7))
                    and all(e["val"]==0 for e in ms if 0x03e0<=e["ea"]<=0x03f4)),
       "填充事件 %d 笔；$03E0..$03E6 与 $03EE..$03F4 覆盖 %s；值全 0＝%s"
       %(len(ms),"7+7 全" if ms else "-","是" if ms else "-"),not ms)
    ck(tag+" W8 比较现场：记录槽号 $03E0,Y＝被比较槽号 idx",
       not [e for e in rd if e["id"] in CMP_IDS and e["v3e0"]!=e["idx"]],
       "比较读 %d 笔，$03E0,Y≠idx %d 笔"%(ncmp,len([e for e in rd if e["id"] in CMP_IDS and e["v3e0"]!=e["idx"]])),ncmp==0)
    for rid,gph in GATE_OF.items():
        n=sum(1 for e in rd if e["id"]==rid)
        ck(tag+" W9 %s 比较读＝闸门 %s 不跳笔"%(rid,PH(gph)),
           n==brn(gph),"读 %d vs 不跳 %d/跳 %d"%(n,brn(gph),brt(gph)),n==0 and brn(gph)==0)
    ck(tag+" W10 记录站值流（读数原样进 $03EE,x／源槽号进 $03E0,x）",not tripbad,
       "配对 %d 笔（跨帧对 %d／不符 %d）"%(trip,crossf,len(tripbad))+(" 例:"+" ".join(tripbad[:3]) if tripbad else ""),trip==0)
    TBL.append((tag,{"rd":len(rd),"br":len(br),"cs":len(cs),"wr":len(wr),"ms":len(ms),"msin":len(msin),
        "bus_rd":bus["rd"],"bus_wr":bus["wr"],"cmp_rd":ncmp,"cmp_match":nmatch,
        "cls":dict(sorted(cls.items())),"delta0":delta[0],
        "delta_top":{str(k):v for k,v in sorted(delta.items(),key=lambda kv:(-kv[1],kv[0]))[:6]},
        "trip":trip,"trip_cross":crossf,"per_site":dict(sorted(collections.Counter(e["id"] for e in rd).items())),
        "ledger_final":{("0x%04x"%k):v for k,v in sorted(led.items(),key=lambda x:str(x[0]))},
        "l3ee":{("0x%02x"%k):v for k,v in sorted(l3ee.items())},
        "l3e0":{("0x%02x"%k):v for k,v in sorted(l3e0.items())}}))
print("\n== 跨带合并 ==")
tot=collections.Counter()
for tag,d in TBL:
    for k in ("rd","wr","ms","msin","bus_rd","bus_wr","cmp_rd","cmp_match","trip"): tot[k]+=d[k]
    print("  %s 读站 %d／inc %d／填充 %d(窗口 %d)／总线读 %d 写 %d／比较读 %d 匹配 %d／记录配对 %d"
          %(tag,d["rd"],d["wr"],d["ms"],d["msin"],d["bus_rd"],d["bus_wr"],d["cmp_rd"],d["cmp_match"],d["trip"]))
ck("合并 总线恒等四带合计",tot["bus_rd"]==tot["rd"]+2*tot["wr"]+tot["msin"] and tot["bus_wr"]==2*tot["wr"]+tot["msin"],
   "读 %d＝%d+2×%d+%d；写 %d＝2×%d+%d"%(tot["bus_rd"],tot["rd"],tot["wr"],tot["msin"],tot["bus_wr"],tot["wr"],tot["msin"]))
ck("合并 比较匹配腿四带全零（★负面证据，非失败）",tot["cmp_match"]==0,
   "四带比较读 %d 笔里 A＝读数（⇒beq 跳）%d 笔＝正向腿无对照"%(tot["cmp_rd"],tot["cmp_match"]),tot["cmp_rd"]==0)
PIN={"bands":{t:d for t,d in TBL},"total":dict(tot)}
# ★钉档必须对 JSON 往返稳定：int 键会被 json 转成 str ⇒ 内存里的 PIN 与钉档文件永远不可能相等。
#   本批首版 delta_top 用 int 键（差值 mod 256 的直方），--pin 档因此无条件假红；
#   修法=键在建表时就 str 化，并加这条"形状自洽"守卫把该形状变成会红的判据（量具自纠第 10 条）。
PINN=json.loads(json.dumps(PIN,ensure_ascii=False,sort_keys=True))
ck("钉档形状自洽（往返稳定）",PINN==PIN,
   "钉档字段经 json 往返逐字段相同（int 键会在往返中变成 str ⇒ 在这里红，不留到对账才发现）")
PIN=PINN
if PDUMP: open(PDUMP,"w",encoding="utf-8").write(json.dumps(PIN,ensure_ascii=False,indent=1,sort_keys=True)+"\n")
if PINP:
    want=json.load(open(PINP,encoding="utf-8"))
    ck("钉档零漂移",want==PIN,"与 %s 逐字段相等"%PINP if want==PIN else "与钉档不符（先看哪一带的计数变了）")
print("OBS= "+json.dumps(OBS,ensure_ascii=False))
print("FAILtags= "+json.dumps(FAIL,ensure_ascii=False))
sys.exit(1 if FAIL else 0)
