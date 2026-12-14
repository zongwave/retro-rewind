#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b83 独立判据：把领域线 L3 的 358 笔「两次被建模写入之间有别的写手」按写手站归属。

输入
  <src>/aw_tape_<band>.jsonl   tools/p83_anglewrites.js 产的事件流（[E] 入口／[X] 出口／
                               [W] $030F..$0316 总线写／[CONT][XABAND][INT][D][meta]）
  tapes/dd2_rowhandler_live_v1.jsonl  领域线判据行（t=="site"）——只当**行选择器＋外部证人**，
                               本脚本不重抄他的模型公式
  evidence/p83_roster.json     tools/p83_roster.js 产的 ph→交付层 idiom 例程归属（名字唯一出处）

带隔离：三带的流序号 s 各自从 0 起，模型值 cur／锚点 anchor／写手桶 ws 一律逐带重建
        （他的 L3 也是每带一个 Game::default()）；跨带共用任何一件都会造出假窗口。

五层证人 → 一个复算 → 一张归属表
  W1 条数    逐带「我的 int0 站数」＝他 head.bands[judged]，且逐带 k 直方逐项相同。
  W2 有序对齐 live 按 seq、我的 [X] 按 s，逐位 (frame,k) 相等；不等当场炸。
             ★不用 xsite 当指纹：他的 xsite 对非 k0 行也记 "rts@k0"，不是站点指纹（本批勘正）。
  W3 十字段   adv/st/sp/xtgt/head/p29/p2a/p2b/p2c/pg/saddr 逐位相等。
  W4 种植口径 解他 inp 的 x11/x12/f0f/cv6/cv7 ＝ 我的 x11/x12/f0f 与 ang[x11]/ang[x12]、cv[7]
             ⇒「角度单元＝$030F+x11」由两条独立通道对出来，不是读注释读出来的。
  W5 写面数   他 obs.face ＝ 我 [X].face 长度。
  L3 复算    cell=$030F+x11；模型值＝最近一次「本行会话内对 cell 的 [W]」post（**含同值写**：
             反向档 samevalapply 把总数推到 (571,419,34)，钉住方向）；noprior/match/mismatch
             三计数逐带命中他的 PER_TAPE 与 TOTAL＝两套实现圈出的行集合一致。
  值链闭合    不只 mismatch：任何有 prior 的行，(上次建模写, 本次入口) 区间内若有该 cell 的 [W]，
             最后一笔 post 必等于入口现场值 ⇒ 通道对全部有 prior 的行都闭合。
  归属        每笔 mismatch 列区间内全部 [W]；门槛① na（反解不出指令起始址）＝0；
             门槛② 空区间＝0；门槛③ 写手站必在 roster 内（UNOWNED＝0）；名字只从 roster 取。

变异钩子（env P83_MUT，逗号分隔；只为证明判据有牙，缺省档一律不启用）
  dropw 首笔中间写消失／droprow 删一条 live 行／swapframe 改一站帧号／angpoison 改现场 ang／
  cvpoison 只改我的 cv[7]／samevalapply 同值写不入模型／nastric 抹掉一笔 ip／nocvleg 摘 W4 腿／
  winopen 窗口下界含本次建模写本身／anchorX 锚点从写挪到出口／hix 窗口上界从入口挪到出口／farw 删一笔窗口外的 $0316 写／
  dupsame 删首个「同值折叠」mismatch 窗口里较早那笔同值写（NOGRIP 格，见证据文 §6）
"""
import json,sys,os,collections

SRC=os.environ.get("P83_SRC","/tmp/p83")
WS=os.environ.get("P83_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
LIVE=os.environ.get("P83_LIVE",os.path.join(WS,"tapes","dd2_rowhandler_live_v1.jsonl"))
ROSTER=os.environ.get("P83_ROSTER",os.path.join(WS,"evidence","p83_roster.json"))
MUT=set((os.environ.get("P83_MUT") or "").split(","))-{""}
BANDS=["tape_advL4","tape_play_l12","tape_2p"]
# 外部证人①：领域线 L3 常数（implementations/rust/crates/games/double-dragon-ii/tests/model_vs_trace.rs）
PER_TAPE={"tape_advL4":(54,49,6),"tape_play_l12":(176,99,6),"tape_2p":(419,210,5)}
TOTAL=(649,358,17)
# 外部证人②：live head.bands 的 E/judged/intStations（采集器自己数出来的）
BANDED={"tape_advL4":(109,109,0),"tape_play_l12":(283,281,2),"tape_2p":(634,634,0)}
fails=[]
def say(s): print(s)
def fail(s):
    fails.append(s); say("  x FAIL "+s)

live=[json.loads(l) for l in open(LIVE,encoding="utf-8") if l.strip()]
head=[r for r in live if r.get("t")=="head"][0]
INPF=head["enc"]["inpFields"]
def dec(inp):
    o={};p=0
    for nm,w in INPF: o[nm]=int(inp[p:p+w],16); p+=w
    assert p==len(inp),"inp 宽度对不上"
    return o
by=collections.defaultdict(list)
for r in live:
    if r.get("t")=="site": by[r["tape"]].append(r)
if "droprow" in MUT: by[BANDS[0]]=by[BANDS[0]][1:]
hb={b["name"]:b for b in head["bands"]}
roster=None
if os.path.exists(ROSTER): roster=json.load(open(ROSTER,encoding="utf-8"))
else: say("  ! roster 缺文件 %s —— 名字一栏全空，UNOWNED 门槛必红"%ROSTER)

say("== P5b83 $030F 写手归属判据  P83_MUT=%s（三带事件流见 P83_SRC）"%(sorted(MUT) or "无",))   # 头部不印运行目录＝归档要跨运行目录逐字节可比
site=collections.Counter();routine=collections.Counter();lastsite=collections.Counter()
insess=collections.Counter();chain=collections.Counter();kh_all=collections.Counter()
kh12=collections.Counter();apply_stat=collections.Counter();per_count={}
na=0;nWall=0;multiAll=0;nWmis=0;multiMis=0;nopen=0;unowned=set();firstdrop=False;firstna=False;firstdup=False
grand=[0,0,0]
for tape in BANDS:
    path="%s/aw_%s.jsonl"%(SRC,tape)
    if not os.path.exists(path): fail("%s 事件流缺文件 %s"%(tape,path));continue
    ev=[json.loads(l) for l in open(path,encoding="utf-8") if l.strip()]
    E={e["s"]:e for e in ev if e["t"]=="E"}
    W=[e for e in ev if e["t"]=="W"]
    Xall=[e for e in ev if e["t"]=="X"]
    X=sorted([e for e in Xall if e.get("int",0)==0],key=lambda x:x["s"])
    if "farw" in MUT:
        far=[w for w in W if w["slot"]==7 and w["sess"] is None]
        if not far: fail("farw 找不到窗口外的 $0316 写")
        else: W=[w for w in W if w is not far[0]]
    R=sorted(by[tape],key=lambda r:r["seq"])
    b=hb[tape]
    # 证人 W1
    if (b["E"],b["judged"],b["intStations"])!=BANDED[tape]:
        fail("%s head.bands %s != 入库常数 %s"%(tape,(b["E"],b["judged"],b["intStations"]),BANDED[tape]))
    if len(X)!=b["judged"]: fail("%s 我的 int0 站数 %d != 他 judged %d"%(tape,len(X),b["judged"]))
    if len(R)!=len(X): fail("%s live 行数 %d != 我的 int0 站数 %d（对齐前提破）"%(tape,len(R),len(X)))
    kh_r=collections.Counter(r["k"] for r in R);kh_x=collections.Counter(x["k"] for x in X)
    if kh_r!=kh_x: fail("%s 逐带 k 直方不同 %s vs %s"%(tape,dict(kh_r),dict(kh_x)))
    for k2,v in kh_x.items(): kh_all[k2]+=v
    say("-- %s  live=%d 我的int0=%d（全X=%d 中断站=%d）k直方=%s"%(
        tape,len(R),len(X),len(Xall),len(Xall)-len(X),dict(sorted(kh_x.items()))))
    # 证人 W2..W5：逐位
    mm=collections.Counter();pair=[]
    for i,(r,x) in enumerate(zip(R,X)):
        o=r["obs"];e=E[x["es"]]
        if "swapframe" in MUT and i==3: x=dict(x,f=x["f"]+1)
        if "angpoison" in MUT and i==5:
            e=dict(e,ang=list(e["ang"]));e["ang"][e["x11"]]=e["ang"][e["x11"]]^0x40
        if "cvpoison" in MUT and i==5:
            e=dict(e,cv=list(e["cv"]));e["cv"][7]=e["cv"][7]^0x40
        if r["frame"]!=x["f"]: mm["frame"]+=1
        if r["k"]!=x["k"]: mm["k"]+=1
        if o["adv"]!=x["x_adv"]: mm["adv"]+=1
        if int(o["st"],16)!=x["x_st"]: mm["st"]+=1
        if int(o["sp"],16)!=x["x_sp"]: mm["sp"]+=1
        if int(o["xtgt"],16)!=x["xtgt"]: mm["xtgt"]+=1
        if o["head"]!=x["head"]: mm["head"]+=1
        for f in ("p29","p2a","p2b","p2c"):
            if o[f]!=x["x_"+f]: mm[f]+=1
        if o["pg"]!=",".join(str(p) for p in x["pg"]): mm["pg"]+=1
        if int(o["saddr"],16)!=x["saddr"]: mm["saddr"]+=1
        ctx=dec(r["inp"])
        if ctx["x11"]!=e["x11"]: mm["inp.x11"]+=1
        if ctx["x12"]!=e["x12"]: mm["inp.x12"]+=1
        if ctx["f0f"]!=e["f0f"]: mm["f0f"]+=1
        if "nocvleg" not in MUT:
            if ctx["cv7"]!=e["ang"][e["x11"]]: mm["inp.cv7_vs_ang[x11]"]+=1
            if ctx["cv6"]!=e["ang"][e["x12"]]: mm["inp.cv6_vs_ang[x12]"]+=1
            if ctx["cv7"]!=e["cv"][7]: mm["inp.cv7_vs_myCV7"]+=1
        if o["face"]!=len(x["face"]): mm["face"]+=1
        pair.append((r,x,e))
    if mm: fail("%s 逐位证人失配 %s（对齐不成立）"%(tape,dict(mm)))
    # 逐带独立的桶与模型状态
    ins=collections.defaultdict(list);ws=collections.defaultdict(list)
    for w in sorted(W,key=lambda e:e["s"]):
        ws[w["slot"]].append(w)
        if w["sess"]: ins[w["sess"]["es"]].append(w)
    cur={};anchor={};recs=[]
    for (r,x,e) in pair:
        s11=e["x11"];mach=e["ang"][s11]
        if s11>=7: fail("%s f%s 判据行 x11=%s 越出七槽（领域边界）"%(tape,e["f"],s11))
        kind="noprior" if s11 not in cur else ("match" if cur[s11]==mach else "mismatch")
        recs.append((kind,x,e,s11,mach,anchor.get(s11)))
        mine=[w for w in ins.get(x["es"],[]) if w["slot"]==s11]
        if x["k"] in (12,13):
            kh12["k%d"%x["k"]]+=1
            if not mine: apply_stat["k12/k13 会话未写本格"]+=1
        for w in mine:
            if w["post"]==w["pre"]:
                apply_stat["站内同值写(post==pre)"]+=1
                if "samevalapply" in MUT: continue
            cur[s11]=w["post"]
            anchor[s11]=x["s"] if "anchorX" in MUT else w["s"]
            apply_stat["入模型笔数"]+=1
    t=[sum(1 for q in recs if q[0]=="match"),sum(1 for q in recs if q[0]=="mismatch"),
       sum(1 for q in recs if q[0]=="noprior")]
    per_count[tape]=tuple(t)
    say("   %s L3 三计数=%s  他 PER_TAPE=%s  %s（有 prior 行=%d）"%(
        tape,tuple(t),PER_TAPE[tape],"同" if tuple(t)==PER_TAPE[tape] else "≠",t[0]+t[1]))
    if tuple(t)!=PER_TAPE[tape]: fail("%s 三计数 %s != %s"%(tape,tuple(t),PER_TAPE[tape]))
    grand=[grand[i]+t[i] for i in range(3)]
    chain["有 prior 行"]+=t[0]+t[1]
    # 值链闭合＋mismatch 归属
    for (kind,x,e,s11,mach,lo) in recs:
        if kind=="noprior": continue
        hi=e["s"] if "hix" not in MUT else x["s"]
        hits=[w for w in ws[s11] if (lo<=w["s"] if "winopen" in MUT else lo<w["s"]) and w["s"]<hi]
        if kind=="mismatch" and "dupsame" in MUT and not firstdup and len(hits)>1 and hits[0]["post"]==hits[-1]["post"]:
            hits=hits[1:];firstdup=True   # 同值折叠：删掉窗口里较早那笔同值写
        if kind=="mismatch" and "nastric" in MUT and not firstna and hits:
            hits=[dict(hits[0],ip=None)]+hits[1:];firstna=True
        if kind=="mismatch" and "dropw" in MUT and not firstdrop and hits:
            hits=hits[1:];firstdrop=True
        if kind=="mismatch": chain["mismatch 行"]+=1
        else:
            chain["match 行"]+=1
            if not hits: chain["match 行 窗口无中间写"]+=1;continue
        if not hits:
            if kind=="mismatch":
                nopen+=1
                fail("%s f%s 槽%s mismatch 但区间 (%s,%s) 查不到任何写＝通道有洞"%(tape,e["f"],s11,lo,hi))
            continue
        nWall+=len(hits)
        if len(hits)>1: multiAll+=1
        if kind=="mismatch":
            nWmis+=len(hits)
            if len(hits)>1: multiMis+=1
        if hits[-1]["post"]==mach: chain["最后一笔 post==现场值"]+=1
        else: fail("%s f%s 槽%s(%s) 区间最后一笔 post=%s != 现场值 %s＝值链未闭合"%(
            tape,e["f"],s11,kind,hits[-1]["post"],mach))
        if kind!="mismatch": continue
        for w in hits:
            if w["ip"] is None:
                na+=1;site["na@"+w["ph"]]+=1;continue
            site["%s %s"%(w["ip"],w["txt"] or "")]+=1
            insess["站外" if not w["sess"] else "站内k%s"%w["sess"]["k"]]+=1
            if roster is None or w["ip"] not in roster: unowned.add(w["ip"])
            else: routine[roster[w["ip"]]["name"]]+=1
        lastsite["%s %s"%(hits[-1]["ip"],hits[-1]["txt"] or "")]+=1
say("-- 判据行 k 分布=%s（k14/k16 三带 0 样本 ⇒ $12 侧支路不启用有证人）"%dict(sorted(kh_all.items())))
say("-- k12/k13 行数=%s  参数入账=%s"%(dict(sorted(kh12.items())),dict(apply_stat)))
say("-- 总三计数=%s（入库 %s）"%(tuple(grand),TOTAL))
if tuple(grand)!=TOTAL: fail("总三计数 %s != %s"%(tuple(grand),TOTAL))
say("-- 值链闭合面=%s"%dict(chain))
say("-- 窗口总量：有写的窗口（match+mismatch）共 %d 笔写、多笔窗口 %d；其中 match 行窗口有写 %d 笔"
    "（match 行 %d，其中窗口干净 %d）"%(
        nWall,multiAll,nWall-nWmis,chain["match 行"],chain["match 行 窗口无中间写"]))
say("-- mismatch 归属：358 行区间内写=%d 笔（多笔窗口 %d）站外/站内=%s  na=%d  空区间=%d"%(
    nWmis,multiMis,dict(insess),na,nopen))
say("   写手站直方（ip 助记符 -> 笔数）")
for k2,v in site.most_common(): say("     %-32s %d"%(k2,v))
say("   决定现场值的最后一笔写手直方")
for k2,v in lastsite.most_common(): say("     %-32s %d"%(k2,v))
say("   写手例程直方（名字取自交付层 idiom 名册）")
for k2,v in routine.most_common(): say("     %-32s %d"%(k2,v))
if na: fail("na 写手 %d 笔＝归属未闭合"%na)
if nopen: fail("空区间 mismatch %d 行"%nopen)
if unowned: fail("roster 未覆盖写手站 %s"%sorted(unowned))
out=dict(schema="dd2-p83-attribution/v1",per_tape=per_count,total=grand,
         n_mismatch=chain["mismatch 行"],n_window_writes_all=nWall,n_multi_window_all=multiAll,
         n_mismatch_writes=nWmis,n_mismatch_multi_window=multiMis,na=na,
         chain=dict(chain),writers=site.most_common(),routines=routine.most_common(),
         last_writers=lastsite.most_common(),k_hist=dict(sorted(kh_all.items())),
         k12_13=dict(sorted(kh12.items())),apply_stat=dict(apply_stat),mut=sorted(MUT))
say("");say("JSON "+json.dumps(out,ensure_ascii=False,sort_keys=True))
say("FAILtags="+json.dumps(sorted(set(fails)),ensure_ascii=False))
sys.exit(1 if fails else 0)
