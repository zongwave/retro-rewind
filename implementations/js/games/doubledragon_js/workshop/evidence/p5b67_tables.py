#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b67 读数表：从 run 目录现算，产出证据文要用的三张表（只搬运，不产生新读数）。
  T1 生成形态分布（原始写事件／有效装载／低 7 真变化三口径 × 四带）
  T2 站点表（四带合并；站｜例程｜指令｜形态｜链根｜低 7 能否改变｜装｜低7变化｜生效三分｜死装载｜链序）
  T3 装载→生效延迟直方图（四带）
用法: python3 evidence/p5b67_tables.py [runDir=/tmp/p67_run] [T2 行数=999]"""
import json, os, sys
from collections import Counter, defaultdict
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p67_run"
LIM = int(sys.argv[2]) if len(sys.argv) > 2 else 999
P = [json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in range(4)]
EV = [{str(x): 0 for x in []} for _ in range(4)]
EVS = []
for b in range(4):
    EVS.append([json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8").read().strip().split("\n") if x.strip()])
def g(d, k): return (d or {}).get(k, 0)
KINDS = ["立即数", "表查", "变量搬运", "寄存器搬运", "栈取", "算术合成", "自身改写", "自身改写（不可组合）",
         "RMW 自身", "多路", "不明", "分类器异常", "未归属"]
edge_by_site = Counter()
for b in range(4):
    for e in EVS[b]:
        if e["t"] == "W" and e["win"] and e.get("edge") and not e.get("rmwRead"): edge_by_site[e["site"]] += 1
print("## T1 生成形态分布（每格＝带0/带1/带2/带3 的原始写事件；末两列＝四带有效装载／低 7 真变化合计）")
print("形态 | 原始写事件（带0/1/2/3） | 有效装载合计 | 低7真变化合计")
TA = [0] * 4; TE = 0; TR = 0
for k in KINDS:
    raw = [g(P[b]["kindAggRaw"], k) for b in range(4)]
    ld = [g(P[b]["kindAgg"], k) for b in range(4)]
    ed = [g(P[b]["kindAggEdge"], k) for b in range(4)]
    if not any(raw) and not any(ld): continue
    TR += sum(raw); TA.append(sum(ld)); TE += sum(ed)
    print("%s | %s | %d | %d" % (k, "/".join(str(x) for x in raw), sum(ld), sum(ed)))
print("合计 | %d | %d | %d" % (sum(g(P[b]["writes"], "win") for b in range(4)), sum(g(P[b]["writes"], "winLd") for b in range(4)), TE))
print()
print("## T2 站点表（四带合并，按有效装载笔数降序）")
print("站 | 例程 | 写手指令 | 形态 | 链根 | 低 7 能否改变 | 装 | 低7变化 | 生效/被覆盖/硬违例 | 死装载 | 链序 ok/bad/skip/race")
S = {}
for b in range(4):
    for r in P[b]["siteRows"]:
        d = S.setdefault(r["site"], dict(routine=r["routine"], text=r["text"], kind=r["kind"], root=r.get("root"),
                                         rootText=r.get("rootText"), low7=r.get("low7stable"), ld=0, ed=0,
                                         ok=0, ov=0, bd=0, dead=0, cok=0, cbad=0, cskip=0, crace=0, bands=[]))
        d["ld"] += r["winLd"]; d["ok"] += r["effectOk"]; d["ov"] += r.get("effectOver", 0); d["bd"] += r["effectBad"]
        d["dead"] += r["dead"]; d["cok"] += r["chainOk"]; d["cbad"] += r["chainBad"]
        d["cskip"] += r["chainSkip"]; d["crace"] += r.get("chainRace", 0)
        if r["winLd"]: d["bands"].append(b)
        if r.get("kind") != d["kind"]: d["kind"] = d["kind"] + "≠" + str(r["kind"])
for s, d in S.items(): d["ed"] = edge_by_site.get(s, 0)
print("|---|---|---|---|---|---|---|---|---|---|---|")
for s, d in sorted(S.items(), key=lambda kv: (-kv[1]["ld"], kv[0]))[:LIM]:
    if not d["ld"]: continue
    l7 = {True: "否", False: "能", None: "未算"}[d["low7"]]
    print("| %s | %s | %s | %s | %s %s | %s | %d | %d | %d/%d/%d | %d | %d/%d/%d/%d |"
          % (s, d["routine"], d["text"], d["kind"], d["root"] or "—", d["rootText"] or "", l7, d["ld"], d["ed"],
             d["ok"], d["ov"], d["bd"], d["dead"], d["cok"], d["cbad"], d["cskip"], d["crace"]))
print()
print("## T3 装载→生效延迟（帧:笔数；死装载单列）")
for b in range(4):
    lat = {int(k): v for k, v in P[b]["latency"].items()}
    print("- 带%d %s（窗 %s）：低 7 变化 %d 笔，死装载 %d，生效 %d／被覆盖 %d／硬违例 %d；延迟 %s"
          % (b, P[b]["tape"], P[b]["window"], P[b]["edges"]["events"], P[b]["edges"]["deadLatency"],
             P[b]["edges"]["effectOk"], P[b]["edges"]["effectOver"], P[b]["edges"]["effectBad"],
             " ".join("%d:%d" % (k, lat[k]) for k in sorted(lat))))
