#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b87 独立判据：θ 数组写事件流入库件 `p87_theta_channel_<band>.jsonl` 的每一栏自己算一遍。

输入  <src>/p87_theta_channel_<band>.jsonl      tools/p87_theta_channel.js 产的通道件（入库件）
      <ws>/evidence/p83_roster.json             P5b83 的在盘写手名册（归属的唯一出处）
      <ws>/evidence/p5b83_checksums.txt         跨件源锚（源流 sha 必须在它的 input: 行里）
      <ws>/evidence/p86_load_channel_*.jsonl    P5b86 的 θ 装载通道件（跨工具证人用）

★独立性口径
  ROM 表 `$81EC` 与「站 → 基址/leg」两张表在**本文件里各另写一份常量**，不读通道件 meta 的
  romTbl81ec，也不用工具算出的 leg；验收跑第①步把这两份常量与 ROM 现算逐字段比（镜像换了即红）。
  工具自己那套 V1..V5 闸门一律不采信：本判据从通道件的行重算，不看不采工具的 stdout。

七层证人
  L0 结构   meta 在首行；schema/tape/frames 与带配置对；数据行数==meta.counts.rows；
            `s` 严格递增；`cell∈$030F..$0315`；`pre`/`post` 是 0..255；leg 三分之和==行数。
  L1 归属   每笔 `ip` 必须在名册里且 `rout`==名册名；`ip` 必须在判据自带站表里，
            站表给的 (基址,leg) 必须与件里的 `base`/`leg` 相同（跨侧证人：归属不是工具一个人说的）。
  L2 基址   `ix==cell-base`；`base` 只能取站表里那三族之一；
            ★跨 leg 同址证人——$0311/$0312 两格同时被 ang 腿（base $030F,X=2/3）与
            obj 腿（base $0311,X=0/1）写，逐带逐格笔数钉死（＝「cell 不是槽」的正面证人）。
  L3 值域   ang 腿每笔 post 必须落在 ROM 表 `$81EC` 的值域内（违例 0）；
            obj 腿取值集合逐带钉死且必须含 `$81EC` 值域**之外**的值（⇒ 两条腿不是一套编码）；
            fill 腿只写 0（boot 期整页填充）。
  L4 钉值   逐带钉：行数／排除的 $0316 笔数／leg 三分／站数／ang 与 obj 的落点直方／
            装载站 ph$181bd 笔数／站内站外计数。这几条就是领域侧可以引用的射程。
  L5 跨件   ph$181bd 的逐笔 (cell,post) 序列必须与 P5b86 装载通道件逐笔全等；
            帧号逐笔差的分布逐带钉死（advL4 恰好 2 笔差 1，另两带 0）——
            两套采集器（bus.write 钩 vs 装载站钩）跨 VBlank 的帧归属差在这里显形。
  L6 源锚   通道件 meta 的 srcSha256 必须在 p5b83_checksums.txt 的 input: 行里；
            meta.rosterSha256 必须等于在盘名册文件的实算 sha。

变异钩子（env P87_MUT；只证判据有牙，缺省档一律不启用）
  droprow／countspoison／seqback／ipoff／routpoison／legpoison／basepoison／
  ixpoison／cellout／postpoison／srcshaoff／rostershaoff／distpin（把一笔 ang 的 leg 改成 obj，
  验 L2 落点直方钉值）
  承重腿开关：nosrc（摘 L6 源锚）／nopin（摘 L4 钉值）／noleg（摘 L2 跨 leg 证人）／
  nocross（摘 L5 跨件）
"""
import json,os,sys,collections,hashlib
SRC=os.environ.get("P87_SRC") or os.path.join(os.path.dirname(os.path.abspath(__file__)))
WS=os.environ.get("P87_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
MUT=set((os.environ.get("P87_MUT") or "").split(","))-{""}
_bd=os.environ.get("P87_BANDS")
BANDS=([(n.split(":")[0]) for n in _bd.split(",") if n] if _bd
       else ["tape_advL4","tape_play_l12","tape_2p"])
FRAMES={"tape_advL4":11200,"tape_play_l12":13200,"tape_2p":11000}
SCHEMA="dd2-theta-write-channel/v1"
ANG=0x030f; OBJ=0x0311; DIST=0x0316; HI=0x0315
LOAD_IP="ph$181bd"                       # typepos_table_81b7 的 sta $030f,X
T81EC=[0,0,32,64,96,128,160,192,224,0,0,64,64,64,0,192]   # phys ph$181ec（bank12），与工具各写一遍
TBLSET=set(T81EC)
SITES={
    "ph$09093": (783, "ang"),
    "ph$09491": (783, "ang"),
    "ph$09499": (783, "ang"),
    "ph$0950c": (783, "ang"),
    "ph$09920": (783, "ang"),
    "ph$0a01c": (783, "ang"),
    "ph$0a275": (783, "ang"),
    "ph$0b0b6": (783, "ang"),
    "ph$102bb": (783, "ang"),
    "ph$129b9": (785, "obj"),
    "ph$129c0": (785, "obj"),
    "ph$129de": (785, "obj"),
    "ph$129ec": (785, "obj"),
    "ph$129f3": (785, "obj"),
    "ph$12a42": (785, "obj"),
    "ph$12a49": (785, "obj"),
    "ph$12aec": (785, "obj"),
    "ph$12e29": (785, "obj"),
    "ph$1309e": (785, "obj"),
    "ph$130a5": (785, "obj"),
    "ph$131c8": (785, "obj"),
    "ph$131cf": (785, "obj"),
    "ph$131dd": (785, "obj"),
    "ph$131e4": (785, "obj"),
    "ph$1321f": (785, "obj"),
    "ph$13232": (785, "obj"),
    "ph$1323e": (785, "obj"),
    "ph$1324a": (785, "obj"),
    "ph$13256": (785, "obj"),
    "ph$137ac": (785, "obj"),
    "ph$13862": (785, "obj"),
    "ph$13869": (785, "obj"),
    "ph$181bd": (783, "ang"),
    "ph$1fd7b": (4, "fill"),
}
ROSTER=os.path.join(WS,"evidence","p83_roster.json")
CSFILE=os.path.join(WS,"evidence","p5b83_checksums.txt")
PIN_ROWS={"tape_advL4":3550,"tape_play_l12":3710,"tape_2p":2742}
PIN_DIST={"tape_advL4":302,"tape_play_l12":649,"tape_2p":1235}
PIN_LEGS={"tape_advL4":{"ang":1972,"obj":1571,"fill":7},
          "tape_play_l12":{"ang":1584,"obj":2119,"fill":7},
          "tape_2p":{"ang":1276,"obj":1459,"fill":7}}
PIN_NSITES={"tape_advL4":28,"tape_play_l12":27,"tape_2p":13}
PIN_ANGCELL={"tape_advL4":{783:1947,785:17,786:6,787:2},
             "tape_play_l12":{783:1500,785:22,786:33,787:13,788:14,789:2},
             "tape_2p":{783:761,784:461,785:34,786:20}}
PIN_OBJCELL={"tape_advL4":{785:623,786:948},
             "tape_play_l12":{785:1141,786:978},
             "tape_2p":{785:783,786:676}}
PIN_FILLCELL={b:{c:1 for c in range(ANG,HI+1)} for b in BANDS}
PIN_ANGVAL={"tape_advL4":[0,32,64,96,128,160,192,224],
            "tape_play_l12":[0,32,64,96,128,160,192,224],
            "tape_2p":[0,64,192]}
PIN_OBJOFF={"tape_advL4":[80,176,208],"tape_play_l12":[176,208],"tape_2p":[80,176,208]}   # obj 腿出 $81EC 值域的那几个值
PIN_OBJVAL={"tape_advL4":[0,32,64,80,96,128,160,176,192,208,224],
            "tape_play_l12":[0,64,128,160,176,192,208,224],
            "tape_2p":[0,64,80,96,160,176,192,208,224]}
PIN_LOAD={b:{"tape_advL4":1935,"tape_play_l12":1454,"tape_2p":1030}[b] for b in BANDS}  # ＝P5b86 的 rows
PIN_SESS={"tape_advL4":{"out":3519,"k12":27,"k13":4},
          "tape_play_l12":{"out":3624,"k12":68,"k13":18},
          "tape_2p":{"out":2548,"k12":192,"k13":2}}
# 与 P5b86 装载件逐笔比时的帧号差分布（键＝差值，值＝笔数）：两套采集器的帧归属口径差在这里显形
PIN_FDIFF={"tape_advL4":{0:1933,-1:2},"tape_play_l12":{0:1454},"tape_2p":{0:1030}}
fails=[];obs=[]
def chk(cond,msg):
    (obs if cond else fails).append(("PASS " if cond else "FAIL ")+msg)
    return bool(cond)
def load(band):
    fp=os.path.join(SRC,"p87_theta_channel_%s.jsonl"%band)
    rows=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    meta=rows[0]; data=rows[1:]
    if "droprow" in MUT: data=data[:3]+data[4:]
    if "countspoison" in MUT: meta=dict(meta); meta["counts"]["rows"]-=1
    if "srcshaoff" in MUT: meta=dict(meta); meta["srcSha256"]="0"*64
    if "rostershaoff" in MUT: meta=dict(meta); meta["rosterSha256"]="f"*64
    for i,e in enumerate(data):
        if "seqback" in MUT and i==29: e=dict(e); e["s"]=data[0]["s"]-1
        if "ipoff" in MUT and i==33: e=dict(e); e["ip"]="ph$7ffff"
        if "routpoison" in MUT and i==37: e=dict(e); e["rout"]="bogus_routine"
        if "legpoison" in MUT and i==41: e=dict(e); e["leg"]="other"
        if "basepoison" in MUT and i==45: e=dict(e); e["base"]=0x0400
        if "ixpoison" in MUT and i==49: e=dict(e); e["ix"]=e["ix"]+1
        if "cellout" in MUT and i==53: e=dict(e); e["cell"]=0x0320
        if "postpoison" in MUT and e["ip"]==LOAD_IP: e=dict(e); e["post"]=0x50   # 表外的值
        if "distpin" in MUT and i==57: e=dict(e); e["leg"]="obj"   # 只改 leg：站表腿＋L4 落点钉值两条独立腿都该咬
        data[i]=e
    return meta,data
roster=json.load(open(ROSTER,encoding="utf-8")) if os.path.exists(ROSTER) else {}
rosterSha=hashlib.sha256(open(ROSTER,"rb").read()).hexdigest() if os.path.exists(ROSTER) else ""
csin="".join(l for l in open(CSFILE,encoding="utf-8") if l.startswith("input:")) if os.path.exists(CSFILE) else ""
p86={}
for band in BANDS:
    fp=os.path.join(WS,"evidence","p86_load_channel_%s.jsonl"%band)
    if os.path.exists(fp):
        p86[band]=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()][1:]
per={}
for band in BANDS:
    tag=band; meta,data=load(band)
    # ── L0 结构 ──────────────────────────────────────────────────────────────
    chk(meta.get("t")=="meta" and meta.get("schema")==SCHEMA,"[%s] L0 meta 首行且 schema=%s"%(tag,SCHEMA))
    chk(meta.get("tape")==band and meta.get("frames")==FRAMES[band],
        "[%s] L0 meta.tape/frames==%s/%d（实 %s/%s）"%(tag,band,FRAMES[band],meta.get("tape"),meta.get("frames")))
    chk(len(data)==meta["counts"]["rows"],
        "[%s] L0 数据行数==meta.counts.rows（%d/%d）"%(tag,len(data),meta["counts"]["rows"]))
    chk(all(data[i]["s"]<data[i+1]["s"] for i in range(len(data)-1)),"[%s] L0 s 严格递增"%tag)
    outwin=[e for e in data if not (ANG<=e["cell"]<=HI)]
    chk(not outwin,"[%s] L0 cell∈$030F..$0315（越界 %d）"%(tag,len(outwin)))
    chk(all(isinstance(e["pre"],int) and 0<=e["pre"]<=255 and isinstance(e["post"],int) and 0<=e["post"]<=255 for e in data),
        "[%s] L0 pre/post 都是 0..255（违例 %d）"%(tag,sum(1 for e in data if not(0<=e["pre"]<=255 and 0<=e["post"]<=255))))
    legs=collections.Counter(e["leg"] for e in data)
    chk(sum(legs.values())==len(data) and set(legs)<= {"ang","obj","fill"},
        "[%s] L0 leg 三分完备（实 %s）"%(tag,dict(legs)))
    chk(meta.get("cellIsAddressNotSlot") is True,"[%s] L0 meta 明确声明 cell 是字节地址不是槽号"%tag)
    # ── L1 归属 ──────────────────────────────────────────────────────────────
    notr=[e for e in data if e["ip"] not in roster]
    chk(not notr,"[%s] L1 每笔 ip 都在 p83 名册里（名册外 %d）"%(tag,len(notr)))
    badname=[e for e in data if e["ip"] in roster and roster[e["ip"]]["name"]!=e["rout"]]
    chk(not badname,"[%s] L1 rout==名册名（不符 %d）"%(tag,len(badname)))
    nosite=[e for e in data if e["ip"] not in SITES]
    chk(not nosite,"[%s] L1 每笔 ip 都在判据自带站表里（缺 %d）"%(tag,len(nosite)))
    mism=[e for e in data if e["ip"] in SITES and (SITES[e["ip"]][0]!=e["base"] or SITES[e["ip"]][1]!=e["leg"])]
    chk(not mism,"[%s] L1 站表给的 (基址,leg)==件里的 base/leg（不符 %d）"%(tag,len(mism)))
    chk(sorted(set(e["ip"] for e in data))==sorted(set(e["ip"] for e in data if e["ip"] in roster)),
        "[%s] L1 站集合不因归属缺失而变形"%tag)
    # ── L2 基址与跨 leg 同址 ─────────────────────────────────────────────────
    badi=[e for e in data if e["base"] is not None and e["base"]!=4 and e["ix"]!=e["cell"]-e["base"]]
    chk(not badi,"[%s] L2 ix==cell-base（不符 %d）"%(tag,len(badi)))
    badbase=sorted(set(e["base"] for e in data if e["base"] not in (ANG,OBJ,4)))
    chk(not badbase,"[%s] L2 base 只取 $030F/$0311/间址三族（越界 %s）"%(tag,badbase))
    cellleg=collections.defaultdict(collections.Counter)
    for e in data:
        if e["leg"] in ("ang","obj"): cellleg[e["cell"]][e["leg"]]+=1
    # ★跨 leg 只算 ang/obj：fill 是 boot 期整页填充，七格各一笔，把它的格算进来＝人人都"碰撞"，证人作废
    cross=sorted(c for c in cellleg if len(cellleg[c])>1)
    if "noleg" not in MUT:
        chk(cross==[0x0311,0x0312],"[%s] L2 同址跨 leg 的格子==['0x311', '0x312']（实 %s）"%(tag,[hex(c) for c in cross]))
        for c in (0x0311,0x0312):
            chk(cellleg[c]["ang"]==PIN_ANGCELL[band].get(c,0) and cellleg[c]["obj"]==PIN_OBJCELL[band].get(c,0),
                "[%s] L2 格 %s 的 ang/obj 笔数==(%d,%d)（实 (%d,%d)）"
                %(tag,hex(c),PIN_ANGCELL[band].get(c,0),PIN_OBJCELL[band].get(c,0),cellleg[c]["ang"],cellleg[c]["obj"]))
    else:
        obs.append("[OBS] [%s] L2 跨 leg 证人已摘（noleg）：同址格 %s"%(tag,[hex(c) for c in cross]))
    # ── L3 值域 ──────────────────────────────────────────────────────────────
    off=[e for e in data if e["leg"]=="ang" and e["post"] not in TBLSET]
    chk(not off,"[%s] L3 ang 腿 post 全在 ROM 表 $81EC 值域内（出表 %d）"%(tag,len(off)))
    objv=sorted(set(e["post"] for e in data if e["leg"]=="obj"))
    offv=sorted(v for v in objv if v not in TBLSET)
    chk(offv==PIN_OBJOFF[band],
        "[%s] L3 obj 腿在 $81EC 值域**外**的取值==%s（实 %s）⇒ 两条腿不是一套编码（违例 %d）"
        %(tag,PIN_OBJOFF[band],offv,0 if offv==PIN_OBJOFF[band] else 1))
    fillv=sorted(set(e["post"] for e in data if e["leg"]=="fill"))
    chk(fillv in ([0],[]),"[%s] L3 fill 腿只写 0（实 %s）"%(tag,fillv))
    angv=sorted(set(e["post"] for e in data if e["leg"]=="ang"))
    chk(angv==PIN_ANGVAL[band],"[%s] L3 ang 腿取值集合==%s（实 %s）"%(tag,PIN_ANGVAL[band],angv))
    chk(objv==PIN_OBJVAL[band],"[%s] L3 obj 腿取值集合==%s（实 %s）"%(tag,PIN_OBJVAL[band],objv))
    # ── L4 钉值 ──────────────────────────────────────────────────────────────
    sess=collections.Counter(e["sess"] for e in data)
    acell={c:n for c,n in sorted(collections.Counter(e["cell"] for e in data if e["leg"]=="ang").items())}
    ocell={c:n for c,n in sorted(collections.Counter(e["cell"] for e in data if e["leg"]=="obj").items())}
    fcell={c:n for c,n in sorted(collections.Counter(e["cell"] for e in data if e["leg"]=="fill").items())}
    loadn=sum(1 for e in data if e["ip"]==LOAD_IP)
    if "nopin" not in MUT:
        chk(len(data)==PIN_ROWS[band],"[%s] L4 笔数==%d（实 %d）"%(tag,PIN_ROWS[band],len(data)))
        chk(meta["counts"]["distExcl"]==PIN_DIST[band],
            "[%s] L4 排除的 $0316 笔数==%d（实 %s）"%(tag,PIN_DIST[band],meta["counts"]["distExcl"]))
        chk(dict(legs)==PIN_LEGS[band],"[%s] L4 leg 三分==%s（实 %s）"%(tag,PIN_LEGS[band],dict(legs)))
        chk(len(set(e["ip"] for e in data))==PIN_NSITES[band],
            "[%s] L4 写手站数==%d（实 %d）"%(tag,PIN_NSITES[band],len(set(e["ip"] for e in data))))
        chk(acell==PIN_ANGCELL[band],"[%s] L4 ang 腿落点直方==%s（实 %s）"%(tag,PIN_ANGCELL[band],acell))
        chk(ocell==PIN_OBJCELL[band],"[%s] L4 obj 腿落点直方==%s（实 %s）"%(tag,PIN_OBJCELL[band],ocell))
        chk(fcell==PIN_FILLCELL[band],"[%s] L4 fill 腿落点直方==每格 1 笔共 7 格（实 %s）"%(tag,fcell))
        chk(loadn==PIN_LOAD[band],"[%s] L4 装载站 %s 笔数==%d（实 %d）"%(tag,LOAD_IP,PIN_LOAD[band],loadn))
        chk(dict(sess)==PIN_SESS[band],"[%s] L4 站内/站外==%s（实 %s）"%(tag,PIN_SESS[band],dict(sess)))
    else:
        obs.append("[OBS] [%s] L4 钉值腿已摘（nopin）：笔数 %d／leg %s／装载站 %d"%(tag,len(data),dict(legs),loadn))
    # ── L5 跨件（与 P5b86 装载件）────────────────────────────────────────────
    mine=[e for e in data if e["ip"]==LOAD_IP]
    ref=p86.get(band,[])
    if "nocross" not in MUT:
        chk(len(mine)==len(ref)==PIN_LOAD[band],
            "[%s] L5 装载站笔数==P5b86 件行数==%d（实 %d/%d）"%(tag,PIN_LOAD[band],len(mine),len(ref)))
        seqA=[(e["cell"],e["post"]) for e in mine]
        seqB=[(r["cell"],r["theta"]) for r in ref]
        chk(seqA==seqB,"[%s] L5 逐笔 (cell,post) 序列与 P5b86 件全等（不符 %d）"%(tag,sum(1 for a,b in zip(seqA,seqB) if a!=b)))
        fd=collections.Counter(a["f"]-b["f"] for a,b in zip(mine,ref))
        chk(dict(fd)==PIN_FDIFF[band],"[%s] L5 帧号差分布==%s（实 %s）"%(tag,PIN_FDIFF[band],dict(fd)))
    else:
        obs.append("[OBS] [%s] L5 跨件腿已摘（nocross）：装载站 %d 笔 vs P5b86 %d 行"%(tag,len(mine),len(ref)))
    # ── L6 源锚 ──────────────────────────────────────────────────────────────
    sha=meta.get("srcSha256","")
    if "nosrc" not in MUT:
        chk(bool(csin) and sha in csin,"[%s] L6 源流 sha 在 p5b83_checksums.txt 的 input: 行里（%s…）"%(tag,sha[:12]))
        chk(meta.get("rosterSha256")==rosterSha,
            "[%s] L6 名册 sha==在盘 p83_roster.json 实算（%s…）"%(tag,rosterSha[:12]))
    else:
        obs.append("[OBS] [%s] L6 源锚已摘（nosrc）：sha %s 不判"%(tag,sha[:12]))
    per[band]={"rows":len(data),"dist":meta["counts"]["distExcl"],"legs":dict(legs),"sites":len(set(e["ip"] for e in data)),
               "angval":angv,"objval":objv,"f":[data[0]["f"],data[-1]["f"]]}
print("── 汇总 ──")
for b,d in per.items(): print("  %s %s"%(b,json.dumps(d,sort_keys=True)))
for line in obs: print(line)
for line in fails: print(line)
print("[结论] FAIL=%d"%len(fails))
sys.exit(1 if fails else 0)
