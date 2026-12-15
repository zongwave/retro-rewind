#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b88 独立判据：距离单元 `$0316`（槽 0）写事件入库件 `p88_dist_channel_<band>.jsonl` 的每一栏自己算一遍。

输入  <src>/p88_dist_channel_<band>.jsonl    tools/p88_dist_channel.js 产的通道件（入库件）
      <ws>/evidence/p83_roster.json          P5b83 的在盘写手名册（归属的唯一出处）
      <ws>/evidence/p5b83_checksums.txt      跨批源锚（源流 sha 必须在它的 input: 行里）
      <ws>/evidence/p5b87_checksums.txt      与 P5b87 共用的源流钉值（同一条现产流的两个视角）
      <src>/p87_theta_channel_<band>.jsonl   P5b87 的 θ 窗口通道件（跨件恒等式用）

★独立性口径
  「站 → 档位/装载腿/立即数」这张表在本文件里另写一份常量（SITES），不读通道件 meta.sites，
  也不采信工具自己那套 V1..V5 闸门与 stdout；验收跑第①步把这份常量与 ROM 现算逐字段比。
  ★分类只依据解码器的 `mn/md/abs/zp/imm` 字段：本核 `dec()` 把隐含寻址 ALU 的 `text`
  渲染成别的样子（`4A`＝LSR A 被印成 `lsr #$9d`），text 只能给人看，不能参与判定。

七层证人
  L0 结构   meta 在首行；schema/tape/frames 与带配置对；数据行数==meta.counts.rows；`s` 严格递增；
            `cell` 恒等于 $0316；`pre`/`post` 是 0..255；档位四族之和==行数；
            meta 必须声明 cellIsSlot0Distance 与「本流采不到槽 1..6」这条限制。
  L1 归属   每笔 `ip` 必须在名册里且 `rout`==名册名。
  L2 装载腿 每笔 `ip` 必须在判据自带站表里，且件里的 (cls,src) 与站表给的逐项相同
            （跨侧证人：装载腿归属不是工具一个人说的）；fill 档必须与 ph$1fd7b 一一对应。
  L3 可预测 站表判 imm 的档：post 必须等于站表里的立即数且等于件里 pred；
            站表判 self:LSR 的档：post 必须等于 pre>>1；fill 档只写 0。
            load 档**不预测**（装载腿读 ROM 表 $8240,Y，本流 [W] 行不带寄存器现场），
            只钉「本带 load 档的 post 取值集合」——这是射程，不是机制。
  L4 钉值   逐带钉：行数／档位直方／站直方／post 取值直方／可预测笔数／load 档取值直方／
            imm 站→立即数集合／站内站外。这几条就是领域侧可以引用的射程。
  L5 跨件   源流分解恒等式 P5b87.counts.Wsrc == P5b87.counts.rows + 本件行数；
            P5b87.counts.distExcl == 本件行数；两件的行号 s 集合互不相交。
  L6 源锚   本件 meta.srcSha256 必须同时命中 p5b83 与 p5b87 checksums 的 input: 行；
            meta.rosterSha256 必须等于在盘名册文件的实算 sha。

变异钩子（env P88_MUT；只证判据有牙，缺省档一律不启用）
  droprow／countspoison／seqback／ipoff／routpoison／srcpoison／clspoison／postpoison／
  cellout／predpoison／srcshaoff／rostershaoff／metapoison
  承重腿开关：nosrc（摘 L6 源锚）／nopin（摘 L4 钉值）／nocross（摘 L5 跨件）
"""
import json,os,sys,collections,hashlib
SRC=os.environ.get("P88_SRC") or os.path.join(os.path.dirname(os.path.abspath(__file__)))
WS=os.environ.get("P88_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
MUT=set((os.environ.get("P88_MUT") or "").split(","))-{""}
_bd=os.environ.get("P88_BANDS")
BANDS=([n.split(":")[0] for n in _bd.split(",") if n] if _bd
       else ["tape_advL4","tape_play_l12","tape_2p"])
FRAMES={"tape_advL4":11200,"tape_play_l12":13200,"tape_2p":11000}
SCHEMA="dd2-dist-write-channel/v1"
CELL=0x0316
FILL_IP="ph$1fd7b"                 # page4_fill_shift 的 sta ($4),Y
CLS_OK={"imm","self:LSR","load","fill"}
# 站 → (档位, 装载腿指令址, 立即数)。由 ROM 现取生成，验收①步与 ROM 现算逐字段比。
SITES={
    "ph$081ce": ("self:LSR", "ph$081ca", None),   # slot_decay_tail_81ca
    "ph$08204": ("load", "ph$08201", None),   # slot_restart_tail_81f2
    "ph$0837c": ("imm", "ph$0837a", 2),   # anim_init3_8370
    "ph$0839d": ("imm", "ph$0839b", 0),   # slot_timer_clear_8397
    "ph$08628": ("imm", "ph$08626", 0),   # anim_opp_mark_861f
    "ph$08674": ("imm", "ph$08672", 0),   # anim6_timer_866b
    "ph$086bb": ("imm", "ph$086b9", 0),   # anim7_timer_86b2
    "ph$086e0": ("imm", "ph$086de", 0),   # anim8_timer_86d7
    "ph$08703": ("imm", "ph$08701", 0),   # anim7_relay18_86fa
    "ph$08726": ("imm", "ph$08724", 0),   # anim8_relay18_871d
    "ph$08749": ("imm", "ph$08747", 0),   # anim9_hold_8740
    "ph$08774": ("imm", "ph$08772", 0),   # state26_gate_876b
    "ph$087ce": ("imm", "ph$087cc", 2),   # pose7scale_a_87bf
    "ph$08812": ("imm", "ph$08810", 3),   # pose7scale_b_8803
    "ph$08c94": ("imm", "ph$08c92", 0),   # slot_stream_arm_8c86
    "ph$08d52": ("imm", "ph$08d50", 0),   # state13_flip_8d49
    "ph$08d9d": ("imm", "ph$08d9b", 0),   # state15_init_8d91
    "ph$09336": ("imm", "ph$09334", 0),   # state28_partnerlock_9321
    "ph$1fd7b": ("fill", None, None),   # page4_fill_shift
}
# 逐带钉值：行数／档位／站直方／post 直方／可预测数／load 档取值／imm 站→值集合／站内站外
PINS={
    "tape_advL4": {
        "rows": 302, "cls": {"self:LSR": 117, "imm": 94, "load": 90, "fill": 1},
        "site": {"ph$081ce": 117, "ph$08204": 90, "ph$08d9d": 38, "ph$08c94": 32, "ph$086e0": 6, "ph$09336": 3, "ph$08749": 2, "ph$08812": 2, "ph$08774": 2, "ph$08674": 2, "ph$086bb": 2, "ph$1fd7b": 1, "ph$08d52": 1, "ph$08726": 1, "ph$08703": 1, "ph$0837c": 1, "ph$0839d": 1},
        "post": {"0": 180, "1": 6, "2": 24, "3": 2, "4": 90}, "pred": 211,
        "nsite": 17, "sess": {"out": 302},
        "loadpost": {"4": 90}, "immval": [["ph$0837c", 2], ["ph$0839d", 0], ["ph$08674", 0], ["ph$086bb", 0], ["ph$086e0", 0], ["ph$08703", 0], ["ph$08726", 0], ["ph$08749", 0], ["ph$08774", 0], ["ph$08812", 3], ["ph$08c94", 0], ["ph$08d52", 0], ["ph$08d9d", 0], ["ph$09336", 0]]
    },
    "tape_play_l12": {
        "rows": 649, "cls": {"self:LSR": 283, "imm": 211, "load": 154, "fill": 1},
        "site": {"ph$081ce": 283, "ph$08204": 154, "ph$08c94": 58, "ph$08d9d": 50, "ph$08749": 21, "ph$08726": 14, "ph$08774": 10, "ph$086bb": 9, "ph$08674": 8, "ph$086e0": 8, "ph$08703": 7, "ph$087ce": 5, "ph$08812": 5, "ph$09336": 4, "ph$08d52": 4, "ph$08628": 4, "ph$0837c": 2, "ph$0839d": 2, "ph$1fd7b": 1},
        "post": {"0": 395, "1": 33, "2": 62, "3": 5, "4": 154}, "pred": 494,
        "nsite": 19, "sess": {"out": 649},
        "loadpost": {"4": 154}, "immval": [["ph$0837c", 2], ["ph$0839d", 0], ["ph$08628", 0], ["ph$08674", 0], ["ph$086bb", 0], ["ph$086e0", 0], ["ph$08703", 0], ["ph$08726", 0], ["ph$08749", 0], ["ph$08774", 0], ["ph$087ce", 2], ["ph$08812", 3], ["ph$08c94", 0], ["ph$08d52", 0], ["ph$08d9d", 0], ["ph$09336", 0]]
    },
    "tape_2p": {
        "rows": 1235, "cls": {"self:LSR": 977, "imm": 230, "load": 27, "fill": 1},
        "site": {"ph$081ce": 977, "ph$08774": 51, "ph$08674": 50, "ph$08749": 30, "ph$08204": 27, "ph$087ce": 26, "ph$08812": 25, "ph$08703": 17, "ph$08726": 13, "ph$086e0": 10, "ph$086bb": 4, "ph$08d9d": 3, "ph$1fd7b": 1, "ph$08c94": 1},
        "post": {"0": 1140, "1": 8, "2": 35, "3": 25, "4": 27}, "pred": 1207,
        "nsite": 14, "sess": {"out": 1235},
        "loadpost": {"4": 27}, "immval": [["ph$08674", 0], ["ph$086bb", 0], ["ph$086e0", 0], ["ph$08703", 0], ["ph$08726", 0], ["ph$08749", 0], ["ph$08774", 0], ["ph$087ce", 2], ["ph$08812", 3], ["ph$08c94", 0], ["ph$08d9d", 0]]
    },
}
ROSTER=os.path.join(WS,"evidence","p83_roster.json")
CS83=os.path.join(WS,"evidence","p5b83_checksums.txt")
CS87=os.path.join(WS,"evidence","p5b87_checksums.txt")
roster=json.load(open(ROSTER,encoding="utf-8")) if os.path.exists(ROSTER) else {}
rosterSha=hashlib.sha256(open(ROSTER,"rb").read()).hexdigest() if os.path.exists(ROSTER) else ""
def inlines(fp):
    if not os.path.exists(fp): return ""
    return "".join(l for l in open(fp,encoding="utf-8") if l.startswith("input:"))
CS83IN=inlines(CS83); CS87IN=inlines(CS87)
RESULTS=[]; FAIL=0
def rep(tag,band,ok,msg,hard=True):
    global FAIL
    if not ok and hard: FAIL+=1
    # 读数格式与 P5b81..87 同形：「[带] L<层> 文案」，跨批 grep 的读者不必记两套列序
    RESULTS.append(((("["+band+"] "+tag+" ") if band else (tag+" "))+msg, ok, hard))
def immset(rows):
    return sorted([[a,b] for a,b in {(r["ip"],r["pred"]) for r in rows if r["cls"]=="imm"}])
def load(band):
    fp=os.path.join(SRC,"p88_dist_channel_%s.jsonl"%band)
    if not os.path.exists(fp): rep("L0",band,False,"找不到通道件 "+fp); return None,None
    rows=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    if not rows or rows[0].get("t")!="meta": rep("L0",band,False,"首行不是 meta"); return None,None
    return rows[0], rows[1:]
def apply_mut(rows,meta):
    if "droprow" in MUT and rows: rows=rows[:-1]
    if "countspoison" in MUT:
        meta=dict(meta); meta["counts"]=dict(meta["counts"]); meta["counts"]["rows"]=meta["counts"]["rows"]+1
    if "seqback" in MUT and len(rows)>2: rows[2]["s"]=rows[1]["s"]
    if "ipoff" in MUT and rows: rows[0]["ip"]="ph$7ffff"
    if "routpoison" in MUT and rows: rows[0]["rout"]="bogus_routine"
    if "srcpoison" in MUT:
        for r in rows:
            if r["cls"]=="imm": r["src"]="ph$0ff00"; break
    if "clspoison" in MUT:
        for r in rows:
            if r["cls"]=="imm": r["cls"]="load"; break
    if "postpoison" in MUT:
        for r in rows:
            if r["cls"]=="self:LSR": r["post"]=(r["post"]+1)&0xff; break
    if "predpoison" in MUT:
        for r in rows:
            if r["cls"]=="imm": r["pred"]=(r["pred"]+1)&0xff; break
    if "cellout" in MUT and rows: rows[0]["cell"]=0x0399
    if "metapoison" in MUT: meta=dict(meta); meta["cellIsSlot0Distance"]=False
    if "srcshaoff" in MUT: meta=dict(meta); meta["srcSha256"]="0"*64
    if "rostershaoff" in MUT: meta=dict(meta); meta["rosterSha256"]="8"*64
    return rows,meta
for band in BANDS:
    meta,rows=load(band)
    if rows is None: continue
    if not meta.get("tape"): meta["tape"]=band
    if not meta.get("frames"): meta["frames"]=FRAMES.get(band)
    rows,meta=apply_mut(rows,meta)
    pin=PINS.get(band)
    # ── L0 结构 ──
    rep("L0",band,meta.get("schema")==SCHEMA,"meta 首行且 schema="+SCHEMA)
    rep("L0",band,meta.get("tape")==band and meta.get("frames")==FRAMES.get(band),
        "meta.tape/frames=="+band+"/"+str(FRAMES.get(band))+"（实 "+str(meta.get("tape"))+"/"+str(meta.get("frames"))+"）")
    rep("L0",band,len(rows)==meta.get("counts",{}).get("rows"),
        "数据行数==meta.counts.rows（"+str(len(rows))+"/"+str(meta.get("counts",{}).get("rows"))+"）")
    last=-1; seqbad=0
    for r in rows:
        if not (r["s"]>last): seqbad+=1
        last=r["s"]
    rep("L0",band,seqbad==0,"s 严格递增（违例 "+str(seqbad)+"）")
    rep("L0",band,all(r["cell"]==CELL for r in rows),
        "cell 恒等于 $0316（越界 "+str(sum(1 for r in rows if r["cell"]!=CELL))+"）")
    rep("L0",band,all(isinstance(r["pre"],int) and 0<=r["pre"]<=255 and isinstance(r["post"],int) and 0<=r["post"]<=255 for r in rows),
        "pre/post 都是 0..255")
    cls=collections.Counter(r["cls"] for r in rows)
    rep("L0",band,set(cls)<=CLS_OK and sum(cls.values())==len(rows),"档位四族完备（实 "+json.dumps(dict(cls))+"）")
    rep("L0",band,bool(meta.get("cellIsSlot0Distance")) and "槽 1..6" in str(meta.get("slotWidthNote","")),
        "meta 声明 cell 是槽 0 的距离单元且本流采不到槽 1..6")
    # ── L1 归属 ──
    unk=sum(1 for r in rows if r["ip"] not in roster)
    rep("L1",band,unk==0,"每笔 ip 都在 p83 名册里（名册外 "+str(unk)+"）")
    badr=sum(1 for r in rows if r["ip"] in roster and r["rout"]!=roster[r["ip"]]["name"])
    rep("L1",band,badr==0,"rout==名册名（不符 "+str(badr)+"）")
    # ── L2 装载腿 ──
    miss={r["ip"] for r in rows if r["ip"] not in SITES}
    rep("L2",band,not miss,"每笔 ip 都在判据自带站表里（缺 "+str(len(miss))+"）")
    badc=sum(1 for r in rows if r["ip"] in SITES and (r["cls"],r["src"])!=(SITES[r["ip"]][0],SITES[r["ip"]][1]))
    rep("L2",band,badc==0,"站表给的 (档位,装载腿)==件里的 (cls,src)（不符 "+str(badc)+"）")
    rep("L2",band,all(r["cls"]=="fill" for r in rows if r["ip"]==FILL_IP) and
        all(r["ip"]==FILL_IP for r in rows if r["cls"]=="fill"),"fill 档与 "+FILL_IP+" 一一对应")
    # ── L3 可预测档 ──
    badimm=[r for r in rows if r["cls"]=="imm" and (r["ip"] not in SITES or r["post"]!=SITES[r["ip"]][2] or r["pred"]!=SITES[r["ip"]][2])]
    rep("L3",band,not badimm,"imm 档 post==站表立即数 且 ==件里 pred（失配 "+str(len(badimm))+"）")
    badlsr=[r for r in rows if r["cls"]=="self:LSR" and r["post"]!=(r["pre"]>>1)]
    rep("L3",band,not badlsr,"self:LSR 档 post==pre>>1（失配 "+str(len(badlsr))+"）")
    rep("L3",band,all(r["post"]==0 for r in rows if r["cls"]=="fill"),
        "fill 档只写 0（实 "+str(sorted({r["post"] for r in rows if r["cls"]=="fill"}))+"）")
    rep("L3",band,True,"load 档不预测（装载腿读 ROM 表 $8240,Y，[W] 行不带寄存器现场）；本带取值集合=="
        +str(sorted({r["post"] for r in rows if r["cls"]=="load"})),hard=False)
    # ── L4 钉值 ──
    if pin and "nopin" not in MUT:
        rep("L4",band,len(rows)==pin["rows"],"笔数=="+str(pin["rows"])+"（实 "+str(len(rows))+"）")
        rep("L4",band,dict(cls)==pin["cls"],"档位直方=="+json.dumps(pin["cls"])+"（实 "+json.dumps(dict(cls))+"）")
        rep("L4",band,dict(collections.Counter(r["ip"] for r in rows))==pin["site"],
            "站直方=="+str(pin["nsite"])+" 站且逐项相同")
        rep("L4",band,{str(k):v for k,v in collections.Counter(r["post"] for r in rows).items()}==pin["post"],
            "post 取值直方=="+json.dumps(pin["post"]))
        rep("L4",band,sum(1 for r in rows if r["pred"] is not None)==pin["pred"],"可预测笔数=="+str(pin["pred"]))
        rep("L4",band,{str(k):v for k,v in collections.Counter(r["post"] for r in rows if r["cls"]=="load").items()}==pin["loadpost"],
            "load 档取值直方=="+json.dumps(pin["loadpost"]))
        rep("L4",band,immset(rows)==pin["immval"],"imm 站→立即数集合=="+str(len(pin["immval"]))+" 项且逐项相同")
        rep("L4",band,dict(collections.Counter(r["sess"] for r in rows))==pin["sess"],"站内/站外=="+json.dumps(pin["sess"]))
    else:
        rep("L4",band,True,"（nopin／缺 pin：本步摘除）",hard=False)
    # ── L5 跨件 ──
    if "nocross" in MUT:
        rep("L5",band,True,"（nocross：本步摘除）",hard=False)
    else:
        fp87=os.path.join(SRC,"p87_theta_channel_%s.jsonl"%band)
        if not os.path.exists(fp87):
            rep("L5",band,False,"找不到 P5b87 件 "+fp87+"＝跨件恒等式没法算")
        else:
            r87=[json.loads(l) for l in open(fp87,encoding="utf-8") if l.strip()]
            m87=r87[0]; c87=m87.get("counts",{})
            rep("L5",band,c87.get("Wsrc")==c87.get("rows")+len(rows),
                "源流分解恒等式 Wsrc("+str(c87.get("Wsrc"))+")==θ 窗口("+str(c87.get("rows"))+")+$0316("+str(len(rows))+")")
            rep("L5",band,c87.get("distExcl")==len(rows),
                "P5b87 的 distExcl("+str(c87.get("distExcl"))+")==本件行数("+str(len(rows))+")")
            s87={x["s"] for x in r87[1:]}; s88={x["s"] for x in rows}
            rep("L5",band,not (s87&s88),"两件的行号 s 互不相交（交集 "+str(len(s87&s88))+"）")
    # ── L6 源锚 ──
    if "nosrc" in MUT:
        rep("L6",band,True,"（nosrc：本步摘除）",hard=False)
    else:
        sh=meta.get("srcSha256","")
        rep("L6",band,sh in CS83IN,"源流 sha 在 p5b83_checksums.txt 的 input: 行里（"+sh[:12]+"…）")
        rep("L6",band,sh in CS87IN,"源流 sha 在 p5b87_checksums.txt 的 input: 行里（"+sh[:12]+"…）")
        rep("L6",band,meta.get("rosterSha256")==rosterSha,
            "名册 sha==在盘 p83_roster.json 实算（"+str(meta.get("rosterSha256",""))[:12]+"…）")
print("── 汇总 ──")
for band in BANDS:
    fp=os.path.join(SRC,"p88_dist_channel_%s.jsonl"%band)
    if not os.path.exists(fp): continue
    rr=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    m=rr[0]
    print("  "+band+" "+json.dumps({"rows":len(rr)-1,
        "cls":dict(collections.Counter(x["cls"] for x in rr[1:])),
        "post":{str(k):v for k,v in sorted(collections.Counter(x["post"] for x in rr[1:]).items())},
        "frames":m.get("frames")},sort_keys=True))
for msg,ok,hard in RESULTS:
    print(("PASS " if ok else ("NOTE " if not hard else "FAIL "))+msg)
print("[结论] FAIL=%d"%FAIL)
sys.exit(1 if FAIL else 0)
