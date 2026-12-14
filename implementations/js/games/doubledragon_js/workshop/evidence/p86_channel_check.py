#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b86 独立判据：θ 装载通道入库件 `p86_load_channel_<band>.jsonl` 的每一栏自己算一遍。

输入  <src>/p86_load_channel_<band>.jsonl   tools/p86_load_channel.js 产的通道件（入库件）
      <ws>/evidence/p5b84_checksums.txt     跨件源锚（源流 sha 必须在它的 input: 行里）

★独立性口径
  表 `$81EC` 十六字节在**本文件里另写一份常量**，不读通道件的 romTbl81ec；两边不符即红。
  工具自己那套 V1..V5 闸门一律不采信：本判据从通道件的行重算，不看不采工具的 stdout。

六层证人
  L0 结构   meta 必在首行；schema/tape/frames 与带配置对；数据行数==meta.counts.rows==counts.D；
            `s` 严格递增；`ic` 非减（装载次序与指令序同向＝没有跨序拼装）。
  L1 表律   每笔 theta==ROM 侧表 $81EC 的第 y 项==romTheta；y∈0..15；
            通道件自带表必须与判据常量逐字节相同（跨侧证人）。
  L2 配对   rseq 全局唯一；oseq==rseq；lwV==y（读到的 y 就是该格最近一笔写的值）；
            写手站 lwIp 必须是名册里那一站（带内唯一）。
  L3 落格   cell==$030F+slot；slot∈0..6。
  L4 钉值   三带笔数必须等于 P5b84 的 [D] 钉值 1935/1454/1030；槽覆盖、θ=0 两档计数、
            y 域、θ 取值集合逐带钉死（这几条就是领域侧能引用的射程）。
  L5 源锚   通道件 meta 的 srcSha256 必须出现在 p5b84_checksums.txt 的 input: 行里
            （＝裁剪的输入与 P5b84 钉住的那条流是同一条）。

变异钩子（env P86_MUT；只证判据有牙，缺省档一律不启用）
  droprow 真删一笔（验 L0 行数）／icback 把一笔 ic 改小（验 L0 单调）／
  thetapoison 改一笔 theta（验 L1）／ypoison 改一笔 y（验 L1）／
  tblpoison 改通道件自带表一项（验 L1 跨侧）／
  lwvpoison 改一笔 lwV（验 L2）／oseypoison 改一笔 oseq（验 L2）／
  duprseq 把一笔 rseq 改成前一笔的（验 L2 唯一）／
  cellpoison 改一笔 cell（验 L3）／slotpoison 把 slot 改成 7（验 L3）／
  countspoison 改 meta.counts.rows（验 L0）／srcshaoff 改 meta.srcSha256（验 L5）
  承重腿开关：notheta（摘 L1 表律）／nopin（摘 L4 钉值）／nosrc（摘 L5 源锚）
"""
import json,os,sys,collections
SRC=os.environ.get("P86_SRC","/tmp/p86")
WS=os.environ.get("P86_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
MUT=set((os.environ.get("P86_MUT") or "").split(","))-{""}
_bd=os.environ.get("P86_BANDS")
BANDS=([(n.split(":")[0]) for n in _bd.split(",") if n] if _bd
       else ["tape_advL4","tape_play_l12","tape_2p"])
FRAMES={"tape_advL4":11200,"tape_play_l12":13200,"tape_2p":11000}
SCHEMA="dd2-load-channel/v1"
# 判据自带的 ROM 表（$81EC，phys ph$181ec，bank12）：与 tools/p86_load_channel.js 各写一遍
T81EC=[0,0,32,64,96,128,160,192,224,0,0,64,64,64,0,192]
ANG_STO=0x030f; NSLOT=7
LW_SITE="ph$186e9"          # `sta $042C,x @slot_script_index_86df`＝带内唯一的 y 写手站
PIN_ROWS={"tape_advL4":1935,"tape_play_l12":1454,"tape_2p":1030}   # ＝P5b84 的 [D] 钉值
PIN_SLOTS={"tape_advL4":[0],"tape_play_l12":[0],"tape_2p":[0,1]}
PIN_Z={"tape_advL4":(0,205),"tape_play_l12":(0,81),"tape_2p":(656,0)}   # (y==0 直写, y!=0 且表项 0)
PIN_YDOM={"tape_advL4":[1,2,3,4,5,6,7,8],"tape_play_l12":[1,2,3,4,5,6,7,8],"tape_2p":[0,3,7]}
PIN_THETA={"tape_advL4":[0,32,64,96,128,160,192,224],
           "tape_play_l12":[0,32,64,96,128,160,192,224],"tape_2p":[0,64,192]}
CSFILE=os.path.join(WS,"evidence","p5b84_checksums.txt")
fails=[];obs=[]
def chk(cond,msg):
    (obs if cond else fails).append(("PASS " if cond else "FAIL ")+msg)
    return bool(cond)
def load(band):
    fp=os.path.join(SRC,"p86_load_channel_%s.jsonl"%band)
    rows=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    meta=rows[0]; data=rows[1:]
    if "droprow" in MUT: data=data[:3]+data[4:]
    if "countspoison" in MUT: meta=dict(meta); meta["counts"]["rows"]-=1
    if "srcshaoff" in MUT: meta=dict(meta); meta["srcSha256"]="0"*64
    for i,e in enumerate(data):
        if "thetapoison" in MUT and i==7: e=dict(e); e["theta"]=(e["theta"]^0x01)&0xff
        if "ypoison" in MUT and i==11: e=dict(e); e["y"]=(e["y"]+1)&0x0f
        if "lwvpoison" in MUT and i==13: e=dict(e); e["lwV"]=(e["lwV"]^0x20)&0xff
        if "oseypoison" in MUT and i==17: e=dict(e); e["oseq"]=e["oseq"]+1
        if "cellpoison" in MUT and i==19: e=dict(e); e["cell"]=e["cell"]+1
        if "slotpoison" in MUT and i==23: e=dict(e); e["slot"]=7
        if "icback" in MUT and i==29: e=dict(e); e["ic"]=data[0]["ic"]-1   # 退回到全件之前；只减 1000 会被装载间隔（>1000 条指令）吃掉
        if "duprseq" in MUT and i==31 and i>0: e=dict(e); e["rseq"]=data[i-1]["rseq"]
        data[i]=e
    if "tblpoison" in MUT:
        meta=dict(meta); t=list(meta["romTbl81ec"]); t[5]=(t[5]+1)&0xff; meta["romTbl81ec"]=t
    return meta,data
csin=""
if os.path.exists(CSFILE):
    csin="".join(l for l in open(CSFILE,encoding="utf-8") if l.startswith("input:"))
per={}
for band in BANDS:
    tag=band; meta,data=load(band)
    # L0
    chk(meta.get("t")=="meta" and meta.get("schema")==SCHEMA,"[%s] L0 meta 首行且 schema=%s"%(tag,SCHEMA))
    chk(meta.get("tape")==band,"[%s] L0 meta.tape==%s"%(tag,band))
    chk(meta.get("frames")==FRAMES[band],"[%s] L0 meta.frames==%d"%(tag,FRAMES[band]))
    chk(len(data)==meta["counts"]["rows"]==meta["counts"]["D"],
        "[%s] L0 数据行数==meta.counts.rows==counts.D（%d/%d/%d）"%(tag,len(data),meta["counts"]["rows"],meta["counts"]["D"]))
    chk(all(data[i]["s"]<data[i+1]["s"] for i in range(len(data)-1)),"[%s] L0 s 严格递增"%tag)
    chk(all(data[i]["ic"]<=data[i+1]["ic"] for i in range(len(data)-1)),"[%s] L0 ic 非减（%d..%d）"%(tag,data[0]["ic"],data[-1]["ic"]))
    # L1
    badT=[e for e in data if e["theta"]!=T81EC[e["y"]] or e["romTheta"]!=e["theta"]]
    badY=[e for e in data if not (0<=e["y"]<=15)]
    if "notheta" not in MUT:
        chk(not badT,"[%s] L1 theta == 判据自带 ROM 表[$81EC].y == romTheta（不符 %d／%d 笔）"%(tag,len(badT),len(data)))
    else: obs.append("[OBS] [%s] L1 表律已摘（notheta）：不符 %d 不判"%(tag,len(badT)))
    chk(not badY,"[%s] L1 y∈0..15（越界 %d）"%(tag,len(badY)))
    chk(meta["romTbl81ec"]==T81EC,"[%s] L1 通道件自带表==判据常量（跨侧证人）"%tag)
    # L2
    rs=collections.Counter(e["rseq"] for e in data)
    chk(len(rs)==len(data),"[%s] L2 rseq 全局唯一（重复 %d）"%(tag,len(data)-len(rs)))
    chk(all(e["oseq"]==e["rseq"] for e in data),"[%s] L2 每笔 oseq==rseq（同槽在途读＝全局最后一笔读）"%tag)
    chk(all(e["lwV"]==e["y"] for e in data),"[%s] L2 lwV==y（读到的就是该格最近一笔写）"%tag)
    sites=collections.Counter(e["lwIp"] for e in data)
    chk(list(sites.keys())==[LW_SITE],"[%s] L2 y 写手站带内唯一==%s（实为 %s）"%(tag,LW_SITE,dict(sites)))
    # L3
    chk(all(e["cell"]==ANG_STO+e["slot"] for e in data),"[%s] L3 cell==$030F+slot（不符 %d）"%(tag,sum(1 for e in data if e["cell"]!=ANG_STO+e["slot"])))
    chk(all(0<=e["slot"]<NSLOT for e in data),"[%s] L3 slot∈0..6（越界 %d）"%(tag,sum(1 for e in data if not 0<=e["slot"]<NSLOT)))
    # L4
    slots=sorted(set(e["slot"] for e in data)); ydom=sorted(set(e["y"] for e in data))
    th=sorted(set(e["theta"] for e in data))
    z0=sum(1 for e in data if e["theta"]==0 and e["y"]==0)
    z1=sum(1 for e in data if e["theta"]==0 and e["y"]!=0)
    if "nopin" not in MUT:
        chk(len(data)==PIN_ROWS[band],"[%s] L4 笔数==P5b84 的 [D] 钉值 %d（实 %d）"%(tag,PIN_ROWS[band],len(data)))
        chk(slots==PIN_SLOTS[band],"[%s] L4 槽覆盖==%s（实 %s）"%(tag,PIN_SLOTS[band],slots))
        chk((z0,z1)==PIN_Z[band],"[%s] L4 θ=0 两档==%s（实 (%d,%d)）"%(tag,PIN_Z[band],z0,z1))
        chk(ydom==PIN_YDOM[band],"[%s] L4 y 取值域==%s（实 %s）"%(tag,PIN_YDOM[band],ydom))
        chk(th==PIN_THETA[band],"[%s] L4 θ 取值集合==%s（实 %s）"%(tag,PIN_THETA[band],th))
    else:
        obs.append("[OBS] [%s] L4 钉值腿已摘（nopin）：笔数 %d／槽 %s／θ=0 两档 (%d,%d)"%(tag,len(data),slots,z0,z1))
    # L5
    sha=meta.get("srcSha256","")
    if "nosrc" not in MUT:
        chk(bool(csin) and sha in csin,"[%s] L5 源流 sha 在 p5b84_checksums.txt 的 input: 行里（%s…）"%(tag,sha[:12]))
    else: obs.append("[OBS] [%s] L5 源锚已摘（nosrc）：sha %s 不判"%(tag,sha[:12]))
    per[band]={"rows":len(data),"slots":slots,"y":ydom,"theta":th,"z":[z0,z1],"f":data[0]["f"],"l":data[-1]["f"]}
print("── 汇总 ──")
for b,d in per.items(): print("  %s %s"%(b,json.dumps(d,sort_keys=True)))
for line in obs: print(line)
for line in fails: print(line)
print("[结论] FAIL=%d"%len(fails))
sys.exit(1 if fails else 0)
