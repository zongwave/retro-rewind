#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b97 距离单元全七槽写手账判据（独立于采集器与裁剪器：只读通道件＋已入库的 P5b96 通道件＋本文件常量）

要回答的问题：内核 $9E38 入口读到的距离参数 d，在**全七槽** $0316..$031C 上能不能逐笔说出
「是哪一笔写写进去的」。P5b88 的写手账 cell 恒等于 $0316（只看槽 0），槽 1..6 从未被观测，
所以那条账解释不了内核读到的 d=5（三带 659 次）与 d=7（advL4 18 次）。

口径来源（全部是已发表件，本批不新增规则）：
  · 向量表 $80CA 128 项 ×2B、索引 2×(raw&$7F)、目标落在 $8000-$9FFF 直映射窗（P5b9 勘正／P5b57）
  · 例程归属＝`SS.routineAt(站址).name == SS.routineAt(向量表项).name` 的同一条例程
    （口径同 trace7_index_ledger / motionTailOf；站址→例程→向量落点例程）
  · 名册＝evidence/p83_roster.json（只读联结；在册站的名字必须与例程名相等）
  · 内核入口 d==0 早退、d>0 走一臂写两笔（P5b6／P5b95／P5b96）
  · 已发表窗 play1 f>=3227：内核 1620、窗前 3（P5b9／P5b12／P5b96）

★配对口径（本批判据的第一条前置）：写事件与内核事件放在**同一条事件序号 `i`** 上比先后。
  按帧号打平会造出假反例——ph$083b9 的写与内核可以落在同一帧（电池 W-framematch 那格钉住这条）。
★跨工具腿（X96）：内核序列 (序号, 槽, 内核帧 kf, d) 与已入库的 P5b96 通道件逐位相等。
  这条腿同时反证「本批新加的 bus.write 观察口与 x/y 落字段没有扰动执行」。

本批不证明：装载这个值的玩法语义（为什么是 5、为什么是 3）；不命名 R-MOVE-2／R-MOVE-3；
  $0325,x 第三参数数组只登记不解释；d=8（$826b 那条 ldy #$08 路径）静态存在但三带未观测，不外推；
  不证明派发条件（那是候选派发模型的射程）、不证明状态转换、不接 Game::tick()。
"""
import argparse,json,os,sys,collections

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))

# 每带常量：全是这条带上钉住的读数（换带或换预算＝换读数，全部要重算）
BAND = {
 "tape_fuzz_long": dict(budget=2600, srcSha="70ea12907463aa43", w=322, k=715, ok=715, cls={"fill":7,"imm":47,"load":34,"self:LSR":230,"xfer:tya":4}, sites={"ph$081ce":{"n":230,"cls":"self:LSR","hidx":[0],"rout":"slot_decay_tail_81ca","ro":1,"vals":{"0":213,"1":11,"2":6},"slots":{"0":163,"2":48,"3":19}},"ph$08204":{"n":34,"cls":"load","hidx":[1],"rout":"slot_restart_tail_81f2","ro":1,"vals":{"2":23,"4":11},"slots":{"0":11,"2":16,"3":7}},"ph$0826e":{"n":4,"cls":"xfer:tya","hidx":[2],"rout":"slot_timer_preset_825c","ro":0,"vals":{"5":4},"slots":{"2":2,"3":2}},"ph$0834f":{"n":3,"cls":"imm","hidx":[6],"rout":"slot_init_tail_a_8343","ro":0,"vals":{"0":3},"slots":{"0":3}},"ph$083b9":{"n":3,"cls":"imm","hidx":[8],"rout":"slot_init_tail_b_83ad","ro":0,"vals":{"4":3},"slots":{"0":3}},"ph$08674":{"n":5,"cls":"imm","hidx":[18],"rout":"anim6_timer_866b","ro":1,"vals":{"0":5},"slots":{"0":5}},"ph$086bb":{"n":2,"cls":"imm","hidx":[20],"rout":"anim7_timer_86b2","ro":1,"vals":{"0":2},"slots":{"0":1,"3":1}},"ph$086e0":{"n":4,"cls":"imm","hidx":[21],"rout":"anim8_timer_86d7","ro":1,"vals":{"0":4},"slots":{"0":2,"2":2}},"ph$08774":{"n":3,"cls":"imm","hidx":[25],"rout":"state26_gate_876b","ro":1,"vals":{"0":3},"slots":{"2":1,"3":2}},"ph$08812":{"n":1,"cls":"imm","hidx":[27],"rout":"pose7scale_b_8803","ro":1,"vals":{"3":1},"slots":{"3":1}},"ph$089b5":{"n":2,"cls":"imm","hidx":[34],"rout":"pose7_timer_c_89a6","ro":0,"vals":{"5":2},"slots":{"2":1,"3":1}},"ph$08c94":{"n":12,"cls":"imm","hidx":[45],"rout":"slot_stream_arm_8c86","ro":1,"vals":{"0":12},"slots":{"0":6,"2":5,"3":1}},"ph$08d9d":{"n":10,"cls":"imm","hidx":[51],"rout":"state15_init_8d91","ro":1,"vals":{"0":10},"slots":{"0":10}},"ph$09250":{"n":2,"cls":"imm","hidx":[75],"rout":"state06_watch_9247","ro":0,"vals":{"0":2},"slots":{"2":2}}}, fills={"ph$1fd7b":{"n":7,"vals":{"0":7},"slots":{"0":1,"1":1,"2":1,"3":1,"4":1,"5":1,"6":1}}}, bySlot=[205,1,78,35,1,1,1], bySlotPost=[{"0":179,"1":6,"2":6,"4":14},{"0":1},{"0":57,"1":2,"2":16,"5":3},{"0":21,"1":3,"2":7,"3":1,"5":3},{"0":1},{"0":1},{"0":1}], kd={"0":229,"1":11,"2":148,"3":16,"4":97,"5":214}, wPosts={"0":261,"1":11,"2":29,"3":1,"4":14,"5":6}, slotsTouched=[0,1,2,3,4,5,6], reuseBySlot=[21,0,32,100,0,0,0], tyaDomain=[5], loadLeg="$8240,Y"),
 "tape_advL4": dict(budget=4200, srcSha="971242d91e18fc9c", w=311, k=1461, ok=1461, cls={"fill":7,"imm":59,"load":61,"self:LSR":166,"xfer:tya":18}, sites={"ph$081ce":{"n":166,"cls":"self:LSR","hidx":[0],"rout":"slot_decay_tail_81ca","ro":1,"vals":{"0":151,"1":10,"2":5},"slots":{"0":41,"2":69,"3":56}},"ph$08204":{"n":61,"cls":"load","hidx":[1],"rout":"slot_restart_tail_81f2","ro":1,"vals":{"2":33,"4":28},"slots":{"0":28,"2":14,"3":19}},"ph$0826e":{"n":18,"cls":"xfer:tya","hidx":[2],"rout":"slot_timer_preset_825c","ro":0,"vals":{"5":18},"slots":{"2":4,"3":14}},"ph$08674":{"n":2,"cls":"imm","hidx":[18],"rout":"anim6_timer_866b","ro":1,"vals":{"0":2},"slots":{"0":1,"3":1}},"ph$086bb":{"n":3,"cls":"imm","hidx":[20],"rout":"anim7_timer_86b2","ro":1,"vals":{"0":3},"slots":{"2":3}},"ph$086e0":{"n":5,"cls":"imm","hidx":[21],"rout":"anim8_timer_86d7","ro":1,"vals":{"0":5},"slots":{"0":3,"2":2}},"ph$08703":{"n":1,"cls":"imm","hidx":[22],"rout":"anim7_relay18_86fa","ro":1,"vals":{"0":1},"slots":{"3":1}},"ph$08726":{"n":3,"cls":"imm","hidx":[23],"rout":"anim8_relay18_871d","ro":1,"vals":{"0":3},"slots":{"0":1,"2":2}},"ph$08749":{"n":4,"cls":"imm","hidx":[24],"rout":"anim9_hold_8740","ro":1,"vals":{"0":4},"slots":{"0":1,"2":2,"3":1}},"ph$08774":{"n":5,"cls":"imm","hidx":[25],"rout":"state26_gate_876b","ro":1,"vals":{"0":5},"slots":{"0":1,"2":2,"3":2}},"ph$087ce":{"n":1,"cls":"imm","hidx":[26],"rout":"pose7scale_a_87bf","ro":1,"vals":{"2":1},"slots":{"3":1}},"ph$08812":{"n":2,"cls":"imm","hidx":[27],"rout":"pose7scale_b_8803","ro":1,"vals":{"3":2},"slots":{"0":1,"3":1}},"ph$088ac":{"n":1,"cls":"imm","hidx":[30],"rout":"pose7_bfstate_889d","ro":0,"vals":{"7":1},"slots":{"2":1}},"ph$0890e":{"n":1,"cls":"imm","hidx":[31],"rout":"pose7_refresh2_88ff","ro":0,"vals":{"2":1},"slots":{"2":1}},"ph$08c94":{"n":15,"cls":"imm","hidx":[45],"rout":"slot_stream_arm_8c86","ro":1,"vals":{"0":15},"slots":{"0":11,"2":4}},"ph$08d52":{"n":1,"cls":"imm","hidx":[49],"rout":"state13_flip_8d49","ro":1,"vals":{"0":1},"slots":{"0":1}},"ph$08d9d":{"n":13,"cls":"imm","hidx":[51],"rout":"state15_init_8d91","ro":1,"vals":{"0":13},"slots":{"0":13}},"ph$08e5a":{"n":1,"cls":"imm","hidx":[56],"rout":"knockback_state19_8e4c","ro":0,"vals":{"3":1},"slots":{"3":1}},"ph$09336":{"n":1,"cls":"imm","hidx":[78],"rout":"state28_partnerlock_9321","ro":1,"vals":{"0":1},"slots":{"0":1}}}, fills={"ph$1fd7b":{"n":7,"vals":{"0":7},"slots":{"0":1,"1":1,"2":1,"3":1,"4":1,"5":1,"6":1}}}, bySlot=[104,1,105,98,1,1,1], bySlotPost=[{"0":67,"1":3,"2":5,"3":1,"4":28},{"0":1},{"0":82,"1":3,"2":15,"5":4,"7":1},{"0":58,"1":4,"2":20,"3":2,"5":14},{"0":1},{"0":1},{"0":1}], kd={"0":151,"1":10,"2":442,"3":42,"4":466,"5":332,"7":18}, wPosts={"0":211,"1":10,"2":40,"3":3,"4":28,"5":18,"7":1}, slotsTouched=[0,1,2,3,4,5,6], reuseBySlot=[87,0,80,107,0,0,0], tyaDomain=[5], loadLeg="$8240,Y"),
 "tape_play1": dict(budget=6000, srcSha="9878d085552767d5", w=879, k=1623, ok=1623, cls={"fill":7,"imm":69,"load":69,"self:LSR":724,"xfer:tya":10}, sites={"ph$081ce":{"n":724,"cls":"self:LSR","hidx":[0],"rout":"slot_decay_tail_81ca","ro":1,"vals":{"0":692,"1":32},"slots":{"0":169,"2":322,"3":233}},"ph$08204":{"n":69,"cls":"load","hidx":[1],"rout":"slot_restart_tail_81f2","ro":1,"vals":{"2":56,"4":13},"slots":{"0":13,"2":26,"3":30}},"ph$0826e":{"n":10,"cls":"xfer:tya","hidx":[2],"rout":"slot_timer_preset_825c","ro":0,"vals":{"5":10},"slots":{"2":6,"3":4}},"ph$083b9":{"n":1,"cls":"imm","hidx":[8],"rout":"slot_init_tail_b_83ad","ro":0,"vals":{"4":1},"slots":{"0":1}},"ph$083db":{"n":1,"cls":"imm","hidx":[8],"rout":"slot_init_tail_b_83ad","ro":0,"vals":{"0":1},"slots":{"0":1}},"ph$08674":{"n":12,"cls":"imm","hidx":[18],"rout":"anim6_timer_866b","ro":1,"vals":{"0":12},"slots":{"0":8,"2":4}},"ph$086bb":{"n":3,"cls":"imm","hidx":[20],"rout":"anim7_timer_86b2","ro":1,"vals":{"0":3},"slots":{"0":2,"2":1}},"ph$086e0":{"n":3,"cls":"imm","hidx":[21],"rout":"anim8_timer_86d7","ro":1,"vals":{"0":3},"slots":{"0":2,"3":1}},"ph$08703":{"n":3,"cls":"imm","hidx":[22],"rout":"anim7_relay18_86fa","ro":1,"vals":{"0":3},"slots":{"0":2,"3":1}},"ph$08726":{"n":3,"cls":"imm","hidx":[23],"rout":"anim8_relay18_871d","ro":1,"vals":{"0":3},"slots":{"0":3}},"ph$08749":{"n":6,"cls":"imm","hidx":[24],"rout":"anim9_hold_8740","ro":1,"vals":{"0":6},"slots":{"0":5,"3":1}},"ph$08774":{"n":7,"cls":"imm","hidx":[25],"rout":"state26_gate_876b","ro":1,"vals":{"0":7},"slots":{"0":7}},"ph$087ce":{"n":4,"cls":"imm","hidx":[26],"rout":"pose7scale_a_87bf","ro":1,"vals":{"2":4},"slots":{"0":4}},"ph$08812":{"n":3,"cls":"imm","hidx":[27],"rout":"pose7scale_b_8803","ro":1,"vals":{"3":3},"slots":{"0":3}},"ph$08c94":{"n":13,"cls":"imm","hidx":[45],"rout":"slot_stream_arm_8c86","ro":1,"vals":{"0":13},"slots":{"0":6,"2":3,"3":4}},"ph$08d9d":{"n":5,"cls":"imm","hidx":[51],"rout":"state15_init_8d91","ro":1,"vals":{"0":5},"slots":{"0":5}},"ph$08e5a":{"n":4,"cls":"imm","hidx":[56],"rout":"knockback_state19_8e4c","ro":0,"vals":{"3":4},"slots":{"2":4}},"ph$09250":{"n":1,"cls":"imm","hidx":[75],"rout":"state06_watch_9247","ro":0,"vals":{"0":1},"slots":{"2":1}}}, fills={"ph$1fd7b":{"n":7,"vals":{"0":7},"slots":{"0":1,"1":1,"2":1,"3":1,"4":1,"5":1,"6":1}}}, bySlot=[232,1,368,275,1,1,1], bySlotPost=[{"0":211,"2":4,"3":3,"4":14},{"0":1},{"0":317,"1":15,"2":26,"3":4,"5":6},{"0":224,"1":17,"2":30,"5":4},{"0":1},{"0":1},{"0":1}], kd={"0":712,"1":32,"2":532,"3":112,"4":122,"5":113}, wPosts={"0":756,"1":32,"2":60,"3":7,"4":14,"5":10}, slotsTouched=[0,1,2,3,4,5,6], reuseBySlot=[20,0,32,37,0,0,0], tyaDomain=[5], loadLeg="$8240,Y", win={"f0":3227,"w":869,"wsites":18,"k":1620,"kd":{"0":709,"1":32,"2":532,"3":112,"4":122,"5":113},"preK":3,"wSlots":{"0":230,"2":366,"3":273}}),
}

ROSTER = dict(sha="89bec24a51020367", entries=52)   # evidence/p83_roster.json（只读联结）
SITE_SET = ["ph$081ce","ph$08204","ph$0826e","ph$0834f","ph$083b9","ph$083db","ph$08674","ph$086bb","ph$086e0","ph$08703","ph$08726","ph$08749","ph$08774","ph$087ce","ph$08812","ph$088ac","ph$0890e","ph$089b5","ph$08c94","ph$08d52","ph$08d9d","ph$08e5a","ph$09250","ph$09336","ph$1fd7b"]   # 三带写手站并集（含整页填充站）
OBS_D = [0,1,2,3,4,5,7]   # 三带内核 d 取值并集；8 静态可能但未观测＝不进账
LOAD_TABLE = dict(base="$8240", n=20, bytes=[4,4,2,2,2,2,2,2,2,2,2,2,4,2,2,2,2,4,2,2], vals=[2,4])
TYA_SITE = dict(ip="ph$0826e", leg="ph$0826d", ldy=[5, 8])   # ph$0826b 那条 ldy #$08 三带未观测
# ★勘正：每带常量里的 tyaDomain 是**这条带上观察到的写入值集合**（三带都只有 5），不是 ROM 侧 ldy #imm 证人值域 [5,8]；
#   早先抄成 [5,8,160] 是把证人值域当成观察值域，160 还是已废弃的逐字节滑窗证人泄漏进来的操作数。
FILL_SITE = "ph$1fd7b"   # page4_fill_shift：sta ($4),Y 整页填充，一次写满七槽
SITE_KEYS = sorted("ip rout hidx handler cls leg legRom inRoster n vals slots predBad note".split(" "))

FAILS=[]
def ok(tag,msg): print("  [OK]   %s %s" % (tag,msg))
def bad(tag,msg): FAILS.append(tag+" "+msg); print("  [FAIL] %s %s" % (tag,msg))
def eq(tag,got,exp,extra=""):
    if got==exp: ok(tag,"=%s %s"%(got,extra))
    else: bad(tag,"期望 %s 实为 %s %s"%(exp,got,extra))
def norm(o):
    return dict(sorted(((str(k),v) for k,v in o.items()),key=lambda x:x[0]))

def load(p):
    L=[json.loads(x) for x in open(p,encoding="utf-8") if x.strip()]
    if not L or L[0].get("t")!="meta": raise SystemExit("通道件缺 meta："+p)
    if L[0].get("schema")!="dd2-dist7-channel/v1": raise SystemExit("schema 不对："+p)
    ev=[r for r in L[1:] if r.get("t") in ("w","k")]
    if len(ev)!=len(L)-1: raise SystemExit("通道件里有未知行型："+p)
    return L[0],ev

def proj(tab,fill=False):
    """把通道件 meta 的站表投影到常量登记的字段集（键集另有 L1.siteKeys 钉住，加字段要连着改判据）。"""
    keys=("n","cls","hidx","rout","ro","vals","slots") if not fill else ("n","vals","slots")
    out={}
    for ip,st in tab.items():
        d={}
        for k in keys:
            d[k]=(1 if st["inRoster"] else 0) if k=="ro" else st[k]
            if k in ("vals","slots"): d[k]=norm(d[k])
        out[ip]=d
    return out

def pub_kernels(band):
    """已入库的 P5b96 通道件：按行序取内核，编成 (序号, 槽, 内核帧 kf, d)。"""
    f=os.path.join(WS,"evidence","p96_dispatch_channel_%s.jsonl"%band)
    if not os.path.isfile(f): raise SystemExit("缺已入库的 P5b96 通道件："+f+"（X96 那条腿没有证人）")
    L=[json.loads(x) for x in open(f,encoding="utf-8") if x.strip()]
    return [(i+1,r["sl"],r["kf"],r["kd"])
            for i,r in enumerate([x for x in L[1:] if x.get("t")=="s" and x.get("k") is not None])]

def check_band(band,meta,ev):
    C=BAND[band]
    W=[r for r in ev if r["t"]=="w"]; K=[r for r in ev if r["t"]=="k"]
    print("== 带 %s（预算 %d）=="%(band,C["budget"]))
    # ── L0 结构 ────────────────────────────────────────────────────────────────
    eq("L0.srcSchema",meta["srcSchema"],"dd2-dist7-stream/v1","源流 schema")
    eq("L0.window",(meta["window"]["lo"],meta["window"]["hi"],meta["window"]["slots"]),
       ("$0316","$031c",7),"观测窗口")
    eq("L0.srcSha",meta["srcSha256"][:16],C["srcSha"],"源流带的 sha 前缀（换带＝换读数）")
    eq("L0.roster",meta["rosterSha256"][:16],ROSTER["sha"],"名册 sha 前缀")
    eq("L0.rosterN",meta["rosterEntries"],ROSTER["entries"],"名册条目数")
    eq("L0.wRows",len(W),C["w"],"写行数与 meta/常量")
    eq("L0.kRows",len(K),C["k"],"内核行数与 meta/常量")
    eq("L0.metaW",(meta["counts"]["w"],meta["counts"]["k"]),(C["w"],C["k"]),"meta 计数与常量")
    ids=[r["i"] for r in ev]
    eq("L0.iMonotone",len([1 for a,b in zip(ids,ids[1:]) if b<=a]),0,"事件序号不递增的对数（按件内行序）")
    eq("L0.ksOrdinal",[r["ks"] for r in K],list(range(1,len(K)+1)),"内核序号连续 1..K")
    eq("L0.cellSlot",len([r for r in W if int(r["cell"][1:],16)!=0x0316+r["slot"]]),0,"落点不等于 $0316+槽号")
    eq("L0.bytes",len([r for r in W if not all(isinstance(r[x],int) and 0<=r[x]<=255 for x in ("pre","post"))]),0,"pre/post 不是字节")
    eq("L0.slotRange",len([r for r in W if not(0<=r["slot"]<7)]),0,"写手落点槽号越界")
    eq("L0.ipShape",len([r for r in W if not(isinstance(r["ip"],str) and r["ip"].startswith("ph$") and len(r["ip"])==8)]),0,"写指令起始址形状不合 ph$xxxxx")
    eq("L0.kSlotRange",len([r for r in K if not(0<=r["s"]<7)]),0,"内核目标槽越界")
    # ── L1 站表（装载腿） ──────────────────────────────────────────────────────
    eq("L1.siteKeys",sorted(set(k for v in meta["sites"].values() for k in v)),SITE_KEYS,"站表字段键集（加字段要连着改判据）")
    eq("L1.siteTab",proj(meta["sites"]),norm(C["sites"]),"写手站表（笔数/档/向量索引/例程/册内在否/取值/落点槽）")
    eq("L1.fillTab",proj(meta["fills"],True),norm(C["fills"]),"整页填充站表")
    eq("L1.siteSum",sum(s["n"] for s in meta["sites"].values())+sum(s["n"] for s in meta["fills"].values()),
       C["w"],"Σ各站笔数与总写数（不靠恒零）")
    eq("L1.siteFromRows",len(set(r["ip"] for r in W)),len(meta["sites"])+len(meta["fills"]),"站表站数 ⇄ 行内现算站数")
    eq("L1.clsHist",norm(meta["classes"]),norm(C["cls"]),"档位直方")
    eq("L1.clsSum",sum(meta["classes"].values()),C["w"],"Σ档位计数与总写数")
    eq("L1.siteSet",sorted(set(meta["sites"])|set(meta["fills"])),sorted(set(C["sites"])|set(C["fills"])),"本站带站址集合")
    eq("L1.rosterMix",[sum(1 for s in meta["sites"].values() if s["inRoster"]),
                       sum(1 for s in meta["sites"].values() if not s["inRoster"])],
       [sum(1 for s in C["sites"].values() if s["ro"]),sum(1 for s in C["sites"].values() if not s["ro"])],"在册站数／新站数")
    eq("L1.newSites",sorted([k for k,v in meta["sites"].items() if not v["inRoster"]]),
       sorted([k for k,v in C["sites"].items() if not v["ro"]]),"未入名册的新站清单")
    # ── L2 逐槽 ────────────────────────────────────────────────────────────────
    eq("L2.bySlot",meta["bySlotWrites"],C["bySlot"],"逐槽写次数")
    eq("L2.bySlotSum",sum(meta["bySlotWrites"]),C["w"],"Σ逐槽写次数与总写数")
    eq("L2.bySlotRows",[len([r for r in W if r["slot"]==q]) for q in range(7)],meta["bySlotWrites"],"逐槽次数现算 ⇄ meta")
    eq("L2.bySlotPost",norm({str(q):norm(v) for q,v in enumerate(meta["bySlotPost"])}),
       norm({str(q):norm(v) for q,v in enumerate(C["bySlotPost"])}),"逐槽写入值直方")
    eq("L2.bySlotPostSelf",[sum(v.values()) for v in meta["bySlotPost"]],meta["bySlotWrites"],"逐槽直方之和⇄逐槽次数")
    eq("L2.slotsTouched",sorted(set(r["slot"] for r in W)),C["slotsTouched"],"被写过的槽（七槽全中＝窗口没漏槽）")
    eq("L2.wPostHist",norm(dict(collections.Counter(r["post"] for r in W))),norm(C["wPosts"]),"全带写入值直方")
    # ── L3 配对（同一事件序号上的先后） ────────────────────────────────────────
    vh={"ok":0,"bad":0,"none":0}
    for r in K: vh[r["verdict"]]+=1
    eq("L3.pairVerdict",vh,{"ok":C["ok"],"bad":C["k"]-C["ok"],"none":0},"内核配对结论直方（三格都打，缺项不靠恒零）")
    eq("L3.wPostEqD",len([r for r in K if r["verdict"]=="ok" and r["wPost"]!=r["d"]]),0,"配上的那笔写 post ≠ 内核读到的 d")
    eq("L3.wBeforeK",len([r for r in K if r["wI"] is None or not(r["wI"]<r["i"])]),0,"内核没有一笔在前的写可指")
    known=set(meta["sites"])|set(meta["fills"])
    eq("L3.wIpKnown",len([r for r in K if r["wIp"] not in known]),0,"内核指到的写手站不在站表里")
    eq("L3.wSlotMatch",len([r for r in K if next((x for x in W if x["i"]==r["wI"]),{}).get("slot")!=r["s"]]),0,
       "内核指回的那笔写不在同一个槽上")
    eq("L3.dInWriteDomain",sorted(set(r["d"] for r in K)-set(r["post"] for r in W)),[],"内核读到过没被写过的取值")
    eq("L3.reuseBySlot",reuse_by_slot(K,W),C["reuseBySlot"],
       "逐槽复用峰值（一笔写可以喂多次内核：d 不动时内核每拍重算同一个位移）")
    last=[-1]*7; mono=0
    for r in K:
        if r["wI"] is None: continue
        if r["wI"]<last[r["s"]]: mono+=1
        last[r["s"]]=r["wI"]
    eq("L3.pairMonotone",mono,0,"同槽内核指回的写在事件序上倒退（配对逻辑破了）")
    # ── L4 装载腿可复算性 ──────────────────────────────────────────────────────
    eq("L4.loadLeg",sorted(set(s["legRom"] or "" for s in meta["sites"].values() if s["cls"]=="load")),[C["loadLeg"]],"ROM 表读腿")
    ld=[r for r in W if r["cls"]=="load"]
    eq("L4.loadPred",len([r for r in ld if r["pred"]!=r["post"]]),0,"ROM 表读腿逐笔预测 ⇄ 观察 post")
    eq("L4.loadDomain",sorted(set(r["post"] for r in ld) & set(LOAD_TABLE["vals"])),
       sorted(set(r["post"] for r in ld)),"ROM 表读腿取值 ⊆ 表 "+LOAD_TABLE["base"]+" 值集")
    im=[r for r in W if r["cls"]=="imm"]
    eq("L4.immPred",len([r for r in im if r["pred"]!=r["post"]]),0,"立即数腿逐笔预测 ⇄ 观察 post")
    sf=[r for r in W if r["cls"].startswith("self:")]
    eq("L4.selfPred",len([r for r in sf if r["pred"]!=r["post"]]),0,"自读运算腿逐笔预测 ⇄ 观察 post")
    eq("L4.selfIsLsr",sorted(set(r["cls"] for r in sf)),["self:LSR"],"自读腿只有折半这一条（$81CA 尾）")
    ty=[r for r in W if r["cls"]=="xfer:tya"]
    eq("L4.tyaSite",sorted(set(r["ip"] for r in ty)),[TYA_SITE["ip"]],"tya 腿只允许那一条站")
    eq("L4.tyaLeg",sorted(set(r["leg"] for r in ty)),[TYA_SITE["leg"]],"tya 腿的装载指令址")
    eq("L4.tyaPredNull",len([r for r in ty if r["pred"] is not None]),0,"tya 档没有 A 腿可复算（不该出现预测值）")
    eq("L4.tyaDomain",sorted(set(r["post"] for r in ty)),C["tyaDomain"],"tya 腿观察值域")
    eq("L4.tyaInRom",len([r for r in ty if r["post"] not in TYA_SITE["ldy"]]),0,"tya 腿观察值越出 ROM 的 ldy #imm 值域")
    eq("L4.tyaDomainRows",len([r for r in ty if sorted(r.get("tyaDomain") or [])!=TYA_SITE["ldy"]]),0,
       "tya 行的 ROM 值域证人逐笔都应是 [5,8]")
    fl=[r for r in W if r["cls"]=="fill"]
    eq("L4.fillSite",sorted(set(r["ip"] for r in fl)),[FILL_SITE],"整页填充站址")
    eq("L4.fillPred",len([r for r in fl if r["pred"] is not None or r["post"]!=0]),0,"填充档预测恒空且写 0")
    eq("L4.fillSlots",sorted(set(r["slot"] for r in fl)),[0,1,2,3,4,5,6],"填充档一次写满七槽")
    eq("L4.unexplained",len([r for r in W if r["pred"] is None and r["cls"] not in ("xfer:tya","fill")]),0,"没有装载腿又不可复算的写（账没闭合）")
    # ── L5 内核 ────────────────────────────────────────────────────────────────
    eq("L5.kdHist",norm(dict(collections.Counter(r["d"] for r in K))),norm(C["kd"]),"内核读到的 d 直方")
    eq("L5.kfMonotone",len([1 for a,b in zip(K,K[1:]) if b["kf"]<a["kf"]]),0,"内核帧按内核序倒退")
    eq("L5.kfEqF",len([r for r in K if r["kf"]!=r["f"]]),0,"件内 kf 与 f 同源（采集器落的就是内核事件帧）")
    eq("L5.obsDSet",sorted(set(r["d"] for r in K)),[d for d in OBS_D if d in set(r["d"] for r in K)],"本站带 d 取值集合")
    return W,K

def reuse_by_slot(K,W):
    per=[collections.Counter() for _ in range(7)]
    for r in K:
        if r["wI"] is not None: per[r["s"]][r["wI"]]+=1
    return [max(v.values()) if v else 0 for v in per]

def check_window(W,K):
    C=BAND["tape_play1"]["win"]
    print("== 已发表窗（tape_play1 f>=%d）=="%C["f0"])
    w=[r for r in W if r["f"]>=C["f0"]]; k=[r for r in K if r["kf"]>=C["f0"]]
    eq("W.writes",len(w),C["w"],"窗内写笔数")
    eq("W.sites",len(set(r["ip"] for r in w)),C["wsites"],"窗内写手站数")
    eq("W.kernels",len(k),C["k"],"窗内内核数（P5b12 的 1620，按 kf 框）")
    eq("W.preKernels",len([r for r in K if r["kf"]<C["f0"]]),C["preK"],"窗前内核数（全带与窗内的差额归属）")
    eq("W.kd",norm(dict(collections.Counter(r["d"] for r in k))),norm(C["kd"]),"窗内 d 直方")
    eq("W.slots",norm(dict(collections.Counter(r["slot"] for r in w))),norm(C["wSlots"]),"窗内逐槽写次数")
    eq("W.pairOk",len([r for r in k if r["verdict"]=="ok"]),len(k),"窗内配对全 ok")

def check_x96(band,K):
    pub=pub_kernels(band)
    mine=[(r["ks"],r["s"],r["kf"],r["d"]) for r in K]
    ca=collections.Counter(mine); cb=collections.Counter(pub)
    print("== 跨工具证人（已入库 P5b96 通道件；(内核序号,槽,kf,d) 序列）带 %s =="%band)
    eq("X96.count",len(pub),len(mine),"两条流内核条数")
    eq("X96.seqEqual",mine==pub,True,"逐位相等（序号＋槽＋内核帧＋d）")
    eq("X96.missInMine",sum((cb-ca).values()),0,"P5b96 有而本件没有（漏报）")
    eq("X96.missInTheirs",sum((ca-cb).values()),0,"本件有而 P5b96 没有（误报）")

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--dir",required=True); ap.add_argument("--pass",dest="pass_",default="A")
    ap.add_argument("--nox96",action="store_true")
    a=ap.parse_args()
    store={}
    for band in BAND:
        p=os.path.join(a.dir,"%s_dist7_channel_%s.jsonl"%(a.pass_,band))
        if not os.path.isfile(p): raise SystemExit("缺通道件："+p)
        meta,ev=load(p); store[band]=check_band(band,meta,ev)
        if band=="tape_play1": check_window(*store[band])
        if not a.nox96: check_x96(band,store[band][1])
    if a.nox96: bad("X96.ran","--nox96＝跨工具证人这条腿没跑")
    # 跨带登记（只登记读数，不外推）
    allsites=set(); alld=set()
    for b in BAND:
        for r in store[b][0]: allsites.add(r["ip"])
        for r in store[b][1]: alld.add(r["d"])
    eq("C.siteUnion",sorted(allsites),SITE_SET,"三带写手站并集（含整页填充站）")
    eq("C.dUnion",sorted(alld),OBS_D,"三带内核 d 取值并集（8 静态可能但未观测＝不进账）")
    eq("C.fillEveryBand",[len(set(r["ip"] for r in store[b][0] if r["cls"]=="fill")) for b in BAND],
       [1,1,1],"每带都恰一条整页填充站")
    print("总计 FAIL=%d"%len(FAILS))
    for f in FAILS[:12]: print("   ",f)
    return 1 if FAILS else 0
sys.exit(main())
