#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b70 读数表：从 runDir 的 b{N}.json／b{N}.jsonl 机械生成证据文引用的全部表格。
表格一律现算，不手抄；缺哪带就跳哪带（只读 runDir 内实际存在的文件）。
用法: python3 evidence/p5b70_tables.py [runDir=/tmp/p70_run] > evidence/p5b70_tables.md"""
import json, os, sys
from collections import Counter, defaultdict
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
BANDS = [b for b in range(4) if os.path.isfile(os.path.join(RUN, "b%d.json" % b))]
P = {b: json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in BANDS}
E = {b: [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8").read().strip().split("\n") if x.strip()] for b in BANDS}
def cell(vals): return "/".join(str(v) for v in vals)
def H5(n): return "$%05x" % n if isinstance(n, int) else str(n)
def row(name, vals): print("| %-34s | %s |" % (name, " | ".join(str(v) for v in vals)))
print("## T0 总账（四带；每格＝带0/带1/带2/带3，缺带以空位表示）\n")
print("| 项目 | %s |" % " | ".join("带 %d（%s f=%d from=%d）" % (b, P[b]["tape"], P[b]["frames"], P[b]["from"]) for b in BANDS))
print("|---|%s|" % "|".join("---" for _ in BANDS))
def g(b, path, default="-"):
    o = P[b]
    for k in path.split("."):
        if not isinstance(o, dict) or k not in o: return default
        o = o[k]
    return o
for nm, path in [("括号闭合 total", "meta.windows.total"), ("括号 发布窗内", "meta.windows.win"),
                 ("C6 闭合(pla@08068)", "wstat.close6"), ("C12 jsr $8081", "wstat.jsr12"),
                 ("C12 开窗", "meta.windows.winC12"), ("内核入口 K", "kernel.entries"),
                 ("K d=0", "kernel.d0"), ("K d>0", "kernel.dpos"),
                 ("K 窗口内", "kernel.win"), ("K 窗口内 d=0", "kernel.winD0"),
                 ("K 窗口外", "kernel.noWin"), ("K 窗口外 d=0", "kernel.noWinD0"),
                 ("T9 尾入口", "kernel.tail9"), ("写总线事件", "writes.all"),
                 ("其中 RMW 回写读", "writes.rmwFirstWrite"), ("有效写", "writes.valid"),
                 ("有效写 发布窗内", "writes.win"), ("有效写 窗口内", "writes.inWindow")]:
    row(nm, [g(b, path) for b in BANDS])
print("\n## T1 值来源分类 × 参数家族（四带；只统计有效写，RMW 回写读已排除）\n")
print("| 家族 × 分类 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|%s|" % "|".join("---" for _ in BANDS))
keys = sorted({k for b in BANDS for k in P[b]["writes"]["byFamCls"]})
for k in keys: row(k, [P[b]["writes"]["byFamCls"].get(k, 0) for b in BANDS])
print("\n### T1b 写后流向（消费去向）× 家族（四带）\n")
print("| 家族 × 去向 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|%s|" % "|".join("---" for _ in BANDS))
keys = sorted({k for b in BANDS for k in P[b]["writes"]["consumedTot"]})
for k in keys: row(k, [P[b]["writes"]["consumedTot"].get(k, 0) for b in BANDS])
print("\n## T2 装载指令（def 站）× 家族（四带；键＝def 物理址＋指令文本；按四带合计降序取前 24）\n")
dagg = defaultdict(lambda: [0]*4); dn = {}
for b in BANDS:
    for e in E[b]:
        if e["t"] != "V" or e.get("rmwRead") or e.get("dph") is None: continue
        if e.get("cls") not in ("HIT_DEF", "MISS_DEF"): continue
        k = (H5(e["dph"]), e.get("dtxt") or "", e["fam"])
        dagg[k][BANDS.index(b)] += 1
        dn[k] = e.get("psrc") or ""
print("| def 站 | 指令 | 家族 | 预测口径 | %s | 合计 |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|---|---|---|%s|---|" % "|".join("---" for _ in BANDS))
for k, v in sorted(dagg.items(), key=lambda x: (-sum(x[1]), x[0]))[:24]:
    print("| %s | `%s` | %s | %s | %s | %d |" % (k[0], k[1], k[2], dn[k], " | ".join(str(x) for x in v), sum(v)))
print("\n## T3 站点表（带 %d 发布窗 winLd>0 全量；n=该站有效写四带合计的带 %d 单带值）\n" % (BANDS[0], BANDS[0]))
print("| 站点 | 指令 | 例程 | 家族 | n | win | winLd | 分类 | 消费 | 最近 def（top2） |")
print("|---|---|---|---|---|---|---|---|---|---|")
def top(d, n=99): return " ".join("%s:%d" % (a, c) for a, c in sorted(d.items(), key=lambda x: -x[1])[:n])
for S in P[BANDS[0]]["siteRows"]:
    print("| %s | `%s,%s` | %s | %s | %d | %d | %d | %s | %s | %s |" % (
        S["site"], S["mn"], S["md"], S.get("labSS") or "-", S["fam"], S["n"], S["win"], S["winLd"],
        top(S["cls"], 4), top(S["consumed"], 4), top(S["defTop"], 2)))
print("\n## T4 对照列与边界样本\n")
print("| 项目 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|%s|" % "|".join("---" for _ in BANDS))
row("dcand（最近 def 属宿主例程候选集）", [json.dumps(P[b]["dcandTot"], ensure_ascii=False) for b in BANDS])
row("入口例程钩（ok/shell/no）", ["%d/%d/%d" % (P[b]["entryHostStats"]["ok"], P[b]["entryHostStats"]["shell"], P[b]["entryHostStats"]["no"]) for b in BANDS])
row("def 执行数（三寄存器合计）", [P[b]["def"]["exec"] for b in BANDS])
row("def 自检违例 defBad（硬零）", [P[b]["def"]["bad"] for b in BANDS])
row("def 不可算（I/O 窗口读等）", [P[b]["def"]["unpred"] for b in BANDS])
row("ANOM 总数", [len(P[b]["ANOM"]) for b in BANDS])
row("NMI/IRQ 进入次数", [ "%d/%d" % (P[b]["intr"]["nmiEnter"], P[b]["intr"]["irqEnter"]) for b in BANDS])
print("\n### T4b HIT_ENTRY 弱证据样本（逐带，最多 6 笔）\n")
for b in BANDS:
    for s in P[b]["entrySamples"]:
        print("- 带 %d f=%d %s 站 %s slot=%s pre=%s→post=%s pv=%s def=%s" %
              (b, s["f"], s["fam"], s["site"], s["slot"], s["pre"], s["post"], s["pv"], (s.get("dd") or {}).get("own")))
print("\n### T4c RMW 站（内存读改写当作值来源的站；四带）\n")
r = defaultdict(lambda: [0]*4)
for b in BANDS:
    for e in E[b]:
        if e["t"] != "V" or not e.get("rmw") or e.get("rmwRead"): continue
        k = (e["site"], e["fam"], e["cls"]); r[k][BANDS.index(b)] += 1
print("| 站点 | 家族 | 分类 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|---|---|%s|" % "|".join("---" for _ in BANDS))
for k, v in sorted(r.items(), key=lambda x: (-sum(x[1]), x[0])):
    print("| %s | %s | %s | %s |" % (k[0], k[1], k[2], " | ".join(str(x) for x in v)))
print("\n### T4d 距离折半站（slot_decay_tail_81ca）逐带：写入值 vs pre 的折半关系\n")
for b in BANDS:
    hal = Counter()
    for e in E[b]:
        if e["t"] != "V" or e.get("rmwRead") or e.get("site") != "ph$081ce": continue
        hal["post==pre>>1"] += 1 if e["post"] == (e["pre"] >> 1) else 0
        hal["非零 pre"] += 1 if e["pre"] else 0
        hal["零→零"] += 1 if (e["pre"] == 0 and e["post"] == 0) else 0
        hal["总"] += 1
    print("- 带 %d：%s" % (b, dict(hal)))
