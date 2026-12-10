#!/usr/bin/python3
# -*- coding: utf-8 -*-
"""P5b33 装载站的触发条件——**只用 P5b32 已落盘的 jsonl** 做分析层（零新采集、零规则落地）。

本批问一句：5,018 次装载里只有 6 次命中含 op 0x0F 的下标，为什么？
P5b31 已证「表下标＝记录属主槽在装载臂入口那一刻的 $43 快照」，所以这句话等价于
「装载那一刻，被索引的那个槽几乎从不同时持有那 17 个 park 候选值」。本层把这句话拆开数：

  [H1] 事件链配对恒等：AR → L0 → L → D(kth=1) 是不是严格相邻（s 连号）；E2 为什么比 AR 少
  [H1b] **E2 的字段口径**：e0/s11/s12/q43 到底是入口现场还是例程执行后现场（对照 AR 的 pre/post）
  [H2] 臂 × $05 的 bit1/bit2 交叉表（相关性层，不当下结论）
  [H3] 下标来源恒等：L.idx == l7(臂写入 $0E 的那个 A)，逐条核；另数「快照≠当下 $43[owner]」
  [H4] 装载下标分布 × 属主槽分布 × 命中含 op0F 下标（与 P5b32 的 5,018／6 互相印证）
  [H5] 同一候选值的两种在场：装载现场（owner 槽被索引）vs 路由现场（[S] 里 b7=1 的槽）——
       「候选值在带内出现了多少次」与「其中多少次正好落在被索引的那个槽上」
  [H6] 命中装载的完整现场（E2/AR/L0/L/D/O/OG/W 串联 + 该槽该帧的 [S] 路由现场）
  [H7] 装载间隔（Δ帧／Δ逻辑 tick）分布——装载是不是节拍事件
  [H8] 装载站的调用者站归属（L0.c0）与 AR 的 owner/pair 槽号分布
  [H9] $05 在装载臂入口的取值分布

纪律：本层只数现成事件，**不新增挂钩、不改采集器、不改机器**；口径与 P5b31/P5b32 完全相同。
用法: p5b33_loadsite.py [--cands 72,103,...] [--hits] <jsonl...>
"""
import argparse, collections, json, sys

CAND_DEFAULT = "72,103,104,105,106,107,108,109,110,112,113,114,116,117,118,119,120"
l7 = lambda v: v & 0x7F
b7 = lambda v: 1 if (v & 0x80) else 0

def L(s=""):
    print(s)

class Agg:
    def __init__(self):
        self.reset("AGG")
    def reset(self, name):
        self.name = name
        self.n = collections.Counter()
        self.pair = collections.Counter()          # 链配对
        self.armbits = collections.Counter()       # (arm,bit1,bit2)
        self.v5 = collections.Counter()
        self.armset = collections.Counter()
        self.cand_slots = collections.Counter()
        self.armowner = collections.Counter()
        self.e2n = 0
        self.idx = collections.Counter()
        self.owner = collections.Counter()
        self.ownerslot_load = collections.Counter()
        self.hitidx = collections.Counter()
        self.cand_owner_slot_present = 0           # 装载现场有候选值的次数
        self.cand_other_slot_present = 0
        self.route_cand = collections.Counter()
        self.route_slots = collections.Counter()
        self.owner_pre_S = collections.Counter()    # [S] b7=1 且 l7∈候选
        self.callers = collections.Counter()
        self.caller_arm = collections.Counter()
        self.caller_hit = collections.Counter()
        self.caller_seen = {}
        self.armed = 0
        self.interval_f = collections.Counter()
        self.interval_lap = collections.Counter()
        self.miss = collections.Counter()
        self.hits = []
        self.e2post = collections.Counter()
        self.e2pre = collections.Counter()          # AR 的前序 E2 口径（同帧/跨帧/无前序）
        self.e2dup = collections.Counter()          # 同一次入口内同一条 sta $0E 执行两次
        self.e2callers = collections.Counter()      # 谁调装载臂入口（E2.c0）
        self.e2caller_arm = collections.Counter()   # 调用者 × 该入口真跑的臂集合
        self.e2caller_v5 = collections.Counter()    # 调用者 × $05 取值
        self.last_frame = None
        self.last_lap = None

def flush_e2(A, e2, arms, cands):
    """一个装载臂入口（[E2]＝ph$0adc6）跑到下一个入口之间，真跑了哪几条臂；
       另数该入口现场里 park 候选值住在哪些槽上（**E2 的 q43 是例程执行后口径**，见 [H1b]）。"""
    if e2 is None:
        return
    A.armset["0x%02x(bit1=%d,bit2=%d) -> arms %s" %
             (e2.get("v5", 0), e2.get("bit1", 0), e2.get("bit2", 0), "+".join(sorted(arms)) or "无")] += 1
    q = e2.get("q43")
    if q:
        who = [str(i) for i, v in enumerate(q) if l7(v) in cands and b7(v) == 1]
        A.cand_slots["+".join(who) if who else "无候选值"] += 1
        A.armowner[(("+".join(sorted(arms)) or "无"), str(e2.get("s12")))] += 1
    ec = (e2.get("c0") or {}).get("ph") or "?"
    A.e2caller_arm[ec + " × " + str((e2.get("c0") or {}).get("own") or "?") +
                   " -> arms " + ("+".join(sorted(arms)) or "无")] += 1


def scan(path, A, cands, want_hits):
    ev = collections.Counter()
    pend = {}       # 同帧内的 AR/L0 暂存（s 连号配对用）
    prev_s = {}
    seen_frame = None
    s_by_slot = {}
    last_ar = None
    last_e2 = None
    arms_in_e2 = set()
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if '"t":' not in line:
                continue
            o = json.loads(line)
            t = o.get("t")
            ev[t] += 1
            if t == "E2":
                A.v5[o.get("v5")] += 1
                ec = (o.get("c0") or {}).get("ph") or "?"
                eo = (o.get("c0") or {}).get("own") or "?"
                A.e2callers[ec + " × " + eo] += 1
                A.e2caller_v5[ec + " × $" + "%02x" % (o.get("v5") or 0)] += 1
                flush_e2(A, last_e2, arms_in_e2, cands)
                arms_in_e2 = set()
                last_e2 = o
            elif t == "AR":
                e2 = last_e2
                key = (o.get("arm"), None if e2 is None else e2.get("bit1"),
                       None if e2 is None else e2.get("bit2"))
                if str(o.get("arm")) in arms_in_e2:
                    A.e2dup["arm%s 在同一次 E2 入口内第二次执行同一条 sta $0E"
                           "（＝存在落进例程中部的静态外落点）" % o.get("arm")] += 1
                arms_in_e2.add(str(o.get("arm")))
                if e2 is not None and e2.get("f") == o.get("f") and e2.get("s") < o.get("s"):
                    A.armbits["arm%s bit1=%s bit2=%s" % key] += 1
                    A.e2pre["同帧前置 E2（正常）"] += 1
                else:
                    A.armbits["arm%s 无同帧前置E2(帧边界落在入口与 sta 之间，口径见 [H2c])"
                              % o.get("arm")] += 1
                    if e2 is None:
                        A.e2pre["流首：本盘该 AR 之前一条 E2 都没有"] += 1
                    elif e2.get("lap") == o.get("lap"):
                        A.e2pre["跨帧但同一逻辑 tick（Δ帧=%d，事件序号相邻=%d）"
                                % (o.get("f") - e2.get("f"), 1 if o.get("s") == e2.get("s") + 1 else 0)] += 1
                    else:
                        A.e2pre["跨帧且跨逻辑 tick（Δlap=%s）" % (o.get("lap") - e2.get("lap"))] += 1
                if not o.get("aEqSnap"):
                    A.miss["arm_A_ne_snapshot"] += 1
                if not o.get("snapEqNow"):
                    A.miss["snapshot_ne_now43"] += 1
                # [H1b] E2 的 e0/s12 是入口现场还是例程后现场
                if e2 is not None and e2.get("f") == o.get("f"):
                    if o.get("e0post") == e2.get("e0"):
                        A.e2post["E2.e0==AR.e0post(=例程后)"] += 1
                    if o.get("e0pre") == e2.get("e0"):
                        A.e2post["E2.e0==AR.e0pre(=入口)"] += 1
                    A.e2post["E2.s12==AR.owner" if e2.get("s12") == o.get("owner") else "E2.s12!=AR.owner"] += 1
                prev_s["AR"] = o.get("s")
                last_ar = o
                A.owner[o.get("owner")] += 1
            elif t == "L0":
                ca = (o.get("c0") or {}).get("ph") or "?"
                A.callers[ca + " × " + str((o.get("c0") or {}).get("own") or "?")] += 1
                A.pair["L0.s==AR.s+1" if "AR" in prev_s and o.get("s") == prev_s["AR"] + 1 else "L0 紧跟的上一条不是 AR"] += 1
                if last_ar is not None and last_ar.get("s") == o.get("s") - 1:
                    A.caller_arm[ca + " × arm" + str(last_ar.get("arm"))] += 1
                    A.armed = A.armed
                A.last_caller = ca
                A.caller_seen[o.get("s")] = ca
                prev_s["L0"] = o.get("s")
            elif t == "L":
                A.pair["L.s==L0.s+1" if "L0" in prev_s and o.get("s") == prev_s["L0"] + 1 else "L 紧跟的上一条不是 L0"] += 1
                idx = o.get("idx")
                A.idx[idx] += 1
                ar = last_ar
                if ar is not None and ar.get("f") == o.get("f"):
                    A.pair["L.idx==l7(臂写入的 A)" if l7(ar.get("a", -1)) == idx else "L.idx!=臂写入 A"] += 1
                    A.pair["L.e0==AR.e0post" if o.get("e0") == ar.get("e0post") else "L.e0!=AR.e0post"] += 1
                    A.ownerslot_load[ar.get("owner")] += 1
                    so = s_by_slot.get(ar.get("owner")) if ar.get("f") == o.get("f") else None
                    A.owner_pre_S[("无同帧[S]" if so is None else
                                   ("b7=%d 候选=%d" % (so.get("b7", 0), 1 if l7(so.get("v43", 0)) in cands else 0)))] += 1
                    if so is not None and (so.get("v43") != ar.get("snap")):
                        A.miss["owner 的 [S] 现场 v43 != 臂快照 snap"] += 1
                if o.get("s") in getattr(A, "caller_seen", {}):
                    A.caller_hit[A.caller_seen[o["s"]] + (" 命中含op0F下标" if idx in cands else " 未命中")] += 1
                if idx in cands:
                    A.hitidx[idx] += 1
                    if want_hits and ar is not None:
                        hit = {"file": path.split("/")[-1], "frame": o.get("f"), "lap": o.get("lap"),
                           "idx": idx, "owner": ar.get("owner"), "arm": ar.get("arm"),
                           "pair": ar.get("pair"), "s11": o.get("s11"), "s12": o.get("s12"),
                           "rec": o.get("reclog")}
                    if last_e2 is not None and last_e2.get("f") == o.get("f"):
                        hit["v5"] = last_e2.get("v5"); hit["s19"] = last_e2.get("s19")
                        hit["s1a"] = last_e2.get("s1a")
                        hit["ecaller"] = ((last_e2.get("c0") or {}).get("ph") or "?") + " × " + \
                                         str((last_e2.get("c0") or {}).get("own") or "?")
                    A.hits.append(hit)
                # 装载间隔
                f = o.get("f")
                if A.last_frame is not None:
                    A.interval_f[f - A.last_frame] += 1
                    lp = o.get("lap", -1); ll = A.last_lap
                    A.interval_lap[(lp - ll) if (lp is not None and ll is not None and lp >= 0 and ll >= 0) else "na"] += 1
                A.last_frame = f; A.last_lap = o.get("lap")
                prev_s["L"] = o.get("s")
            elif t == "S":
                if o.get("f") != seen_frame:
                    seen_frame = o.get("f"); s_by_slot = {}
                s_by_slot[o.get("slot")] = o
                if o.get("b7") == 1 and l7(o.get("v43", 0)) in cands:
                    A.route_cand[l7(o.get("v43"))] += 1
                    A.route_slots[o.get("slot")] += 1
                prev_s.pop("AR", None); prev_s.pop("L0", None)
            elif t == "D" and o.get("kth") == 1:
                A.pair["D(kth=1) 与上一条 L 的 s 差＝%d" % (o.get("s") - prev_s["L"]) if "L" in prev_s else "kth=1 的 D 之前没有 L"] += 1
                prev_s.pop("L", None)
                if o.get("c0") and (o["c0"].get("ph") or "") == "ph$0ae35":
                    A.n["D_k1_from_ae35"] += 1
            elif t in ("O", "OG", "W"):
                A.n[t] += 1
    flush_e2(A, last_e2, arms_in_e2, cands)
    A.n["E2"] = ev.get("E2", 0)
    return ev

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cands", default=CAND_DEFAULT)
    ap.add_argument("--hits", action="store_true")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    cands = set(int(x) for x in a.cands.split(","))
    A = Agg()
    per = []
    for p in a.files:
        sub = Agg()
        ev = scan(p, sub, cands, True)
        sub.n["frames"] = ev.get("F", 0)
        sub.n["L"] = ev.get("L", 0)
        per.append((p.split("/")[-1], sub, ev))
        for k, v in sub.__dict__.items():
            if k in ("name", "last_frame", "last_lap", "caller_seen"):
                continue
            if isinstance(v, collections.Counter):
                A.__dict__[k].update(v)
            elif isinstance(v, list):
                A.hits.extend(v)
            elif isinstance(v, int):
                A.__dict__[k] += v
    L("# P5b33 装载站触发条件——现有 23 份 jsonl 的分析层（零新采集；口径同 P5b31/P5b32）")
    L("# 候选下标（含 op0F 的 17 个表下标）＝%s" % sorted(cands))
    L("")
    for nm, s, ev in per:
        L("## ── %s  帧=%d  E2=%d AR=%d L0=%d L=%d D=%d" %
          (nm, ev.get("F", 0), ev.get("E2", 0), ev.get("AR", 0), ev.get("L0", 0), ev.get("L", 0), ev.get("D", 0)))
        L("   [H4] 装载 idx 值域＝%s ｜ 命中含 op0F 下标＝%s ｜ L 合计=%d" %
          (sorted(s.idx), dict(s.hitidx), sum(s.idx.values())))
        if s.pair:
            L("   [H1] 链配对＝%s" % dict(s.pair))
        if s.miss:
            L("   [H3] 失配＝%s" % dict(s.miss))
        if s.callers:
            L("   [H8] 装载站调用者（L0.c0）＝%s ｜ 调用者×臂＝%s" % (dict(s.callers), dict(sorted(s.caller_arm.items()))))
        if s.interval_f:
            top = sorted(s.interval_f.items(), key=lambda kv: -kv[1])[:8]
            L("   [H7] 相邻装载 Δ帧 top＝%s ｜ Δtick＝%s" % (top, sorted(s.interval_lap.items(), key=lambda kv: -kv[1])[:6]))
        L("")
    L("## ★ 合计（%d 盘）" % len(per))
    L("   [H4] 装载总数=%d ｜ idx 值域=%s" % (sum(A.idx.values()), sorted(A.idx)))
    L("        命中含 op0F 下标=%d 次（%s）｜命中盘数=%d" %
      (sum(A.hitidx.values()), dict(A.hitidx), len({h["file"] for h in A.hits})))
    L("   [H1b] E2 字段口径＝%s" % dict(A.e2post))
    L("   [H2] 臂 × $05 bit1/bit2 交叉＝%s" % dict(sorted(A.armbits.items())))
    L("   [H2\'] 一个装载臂入口（E2）里真跑了哪几条臂 × $05＝%s" % dict(sorted(A.armset.items())))
    L("   [H2c] AR 的前序 [E2] 口径合计＝%s" % dict(sorted(A.e2pre.items())))
    L("   [H2d] 同一次入口内同一条 sta $0E 重复执行＝%s" % (dict(sorted(A.e2dup.items())) or "0（无重复）"))
    L("   [H10] 装载臂入口的调用者（E2.c0）合计＝%s" % dict(sorted(A.e2callers.items())))
    L("   [H10] 调用者 × 该入口真跑的臂集合＝%s" % dict(sorted(A.e2caller_arm.items())))
    L("   [H12] 调用者 × $05 取值（top12）＝%s" % sorted(A.e2caller_v5.items(), key=lambda kv: -kv[1])[:12])
    L("   [H5b] 装载现场（E2 的 q43，注意是**例程执行后**口径）里 park 候选值所在的槽号组合＝%s" % dict(sorted(A.cand_slots.items(), key=lambda kv: -kv[1])))
    L("   [H5d] 装载时刻**该槽最近一次路由现场 [S]**（同帧回溯，决策前口径）× 是否候选＝%s" % dict(sorted(A.owner_pre_S.items())))
    L("   [H5e] 候选值在路由现场按**槽号**分布（谁在 park）＝%s" % dict(sorted(A.route_slots.items())))
    L("   [H5c] 臂集合 × 该入口现场的属主槽 s12＝%s" % dict(sorted(A.armowner.items())))
    L("   [H9] $05 在装载臂入口的取值分布＝%s" % {"0x%02x" % k if isinstance(k, int) else k: v for k, v in A.v5.most_common(12)})
    L("   [H8] 属主槽分布（AR.owner）＝%s ｜ 装载时刻属主槽（与 L 配对）＝%s" % (dict(sorted(A.owner.items())), dict(sorted(A.ownerslot_load.items()))))
    L("   [H5] 候选值在装载现场被索引的次数=%d ｜ 候选值在路由现场 [S](b7=1) 出现的次数=%d（逐个=%s）" %
      (sum(A.hitidx.values()), sum(A.route_cand.values()), {k: A.route_cand[k] for k in sorted(A.route_cand)}))
    L("   [H1] 链配对合计＝%s" % dict(A.pair))
    L("   [H3] 合计失配＝%s" % dict(A.miss))
    L("   [H8] 调用者合计（L0.c0）＝%s" % dict(A.callers))
    L("   [H8] 调用者 × 臂＝%s" % dict(sorted(A.caller_arm.items())))
    L("   [H8] 调用者 × 是否命中含 op0F 下标＝%s" % dict(sorted(A.caller_hit.items())))
    L("   [H7] 相邻装载 Δ帧合计分布（top12）＝%s" % sorted(A.interval_f.items(), key=lambda kv: -kv[1])[:12])
    L("   [H7] Δ逻辑 tick 合计＝%s" % sorted(A.interval_lap.items(), key=lambda kv: str(kv[0]))[:12])
    if A.hits:
        L("   [H6] 命中装载的完整现场：")
        for h in A.hits:
            L("        %s f%s/lap%s arm%s owner=%s pair=%s idx=%s s11=%s s12=%s 记录=%s ｜上游 调用者=%s $05=%s $19=%s $1a=%s" %
              (h["file"], h["frame"], h["lap"], h["arm"], h["owner"], h["pair"], h["idx"], h["s11"], h["s12"], h["rec"],
               h.get("ecaller", "（无同帧 E2）"),
               ("0x%02x" % h["v5"]) if h.get("v5") is not None else "?",
               h.get("s19", "?"), h.get("s1a", "?")))

if __name__ == "__main__":
    main()
