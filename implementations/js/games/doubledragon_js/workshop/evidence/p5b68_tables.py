#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b68 读数表：**只读入库钉档** b*.json（事件级 jsonl 不入库 ⇒ 表必须能从归档件复算，
   这是 P5b67 勘正第 14 条的口径），产出证据文要用的五张表（只搬运，不产生新读数）。
  T0 帧种类总账（发布窗内有效装载：pin.relWin／pin.relLow7）
  T1 帧种类 × 站点（全带有效装载：Σ siteRows[].callers[].n；站级元信息取 siteRows）
  T2 站点 × 直接调用者（siteRows[].callers：n＝全带有效装载，win／low7＝发布窗内）
  T3 `ph$184af`（P5b67 留下的「窗口外第三路径」站）逐带 × 调用者
  T4 人造帧（RTS 桥）：逐带笔数与落点站集合取 pin.bridge，
     机理行（桥指令 phys／操作码／栈上 ra／下一条指令／第 1 层）取 pin.ex.bridge 样本；
     「全部 307 笔同形」的证据是证人 B★／E★ 的逐笔解码（归档在 p5b68_gate_full.txt），不是本表。
口径提醒：n＝全带有效装载（含发布窗外），win／low7＝发布窗内 —— 与证人 G 核的是同一张表。
用法: python3 evidence/p5b68_tables.py [runDir=/tmp/p68_run3] [T2 行数=999]"""
import json, os, sys
from collections import Counter, defaultdict
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p68_run3"
LIM = int(sys.argv[2]) if len(sys.argv) > 2 else 999
P = [json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in range(4)]
def H5(n): return "ph$%05x" % n
def H4(v): return "$%04x" % v if isinstance(v, int) and v >= 0 else "—"
def top(dic, k, fmt):
    return " ".join(fmt(v, n) for v, n in sorted(dic.items(), key=lambda x: -x[1])[:k])

# ── T0 帧种类总账（发布窗内有效装载）────────────────────────────────────────
KINDS = sorted({k for b in range(4) for k in P[b]["relWin"]})
print("## T0 帧种类总账（每格＝带0/带1/带2/带3 的**发布窗内**有效装载笔数；口径＝pin.relWin）")
print("帧种类 | 四带分布 | 合计 | 其中低 7 真变化")
for k in KINDS:
    per = [P[b]["relWin"].get(k, 0) for b in range(4)]
    e7 = sum(P[b]["relLow7"].get(k, 0) for b in range(4))
    print("| %s | %s | %d | %d |" % (k, "/".join(str(x) for x in per), sum(per), e7))
tw = sum(sum(P[b]["relWin"].values()) for b in range(4))
tl = sum(sum(P[b]["relLow7"].values()) for b in range(4))
print("| **合计** | %s | %d | %d |" % ("/".join(str(sum(P[b]["relWin"].values())) for b in range(4)), tw, tl))
print()

# ── T1 帧种类 × 站点（全带有效装载）────────────────────────────────────────
S1 = defaultdict(Counter); META = {}; RAW = Counter(); LD = Counter()
for b in range(4):
    for r in P[b]["siteRows"]:
        META.setdefault(r["site"], r)
        RAW[r["site"]] += r["n"]; LD[r["site"]] += r["winLd"]
        for c in r["callers"]: S1[r["site"]][c["rel"]] += c["n"]
print("## T1 帧种类 × 站点（**全带**有效装载，四带合并；Σ调用者＝该站有效装载）")
print("| 站 | 例程 | 写手指令 | %s | 合计 | 站级原始写事件四带合计 |" % " | ".join(KINDS))
print("|---|---|---|" + "---|" * (len(KINDS) + 3))
for s, c in sorted(S1.items(), key=lambda kv: (-sum(kv[1].values()), kv[0])):
    m = META.get(s, {})
    print("| %s | %s | %s %s | %s | %d | %d |"
          % (s, m.get("lab67") or m.get("labSS") or "—", m.get("mn", "?"),
             "(RMW 形)" if m.get("rmwForm") else "",
             " | ".join(str(c.get(k, 0)) for k in KINDS), sum(c.values()), RAW[s]))
print()

# ── T2 站点 × 直接调用者 ───────────────────────────────────────────────────
rows = []
for b in range(4):
    pass
G = defaultdict(lambda: dict(n=0, win=0, low7=0, rel="", tgt="", vals=Counter(), slots=Counter(), hdl=Counter()))
for b in range(4):
    for r in P[b]["siteRows"]:
        for c in r["callers"]:
            d = G[(r["site"], c["key"])]
            d["n"] += c["n"]; d["win"] += c["win"]; d["low7"] += c["low7"]; d["rel"] = c["rel"]
            d["tgt"] = c.get("tgtLab") or H4(c.get("tgt"))
            for k, v in c["vals"].items(): d["vals"][int(k)] += v
            for k, v in c["slots"].items(): d["slots"][int(k)] += v
            for k, v in c["hdl"].items(): d["hdl"][k] += v
print("## T2 站点 × 直接调用者（四带合并，按全带有效装载降序；win／low7 为发布窗内）")
print("| 站 | 直接调用者键 | 帧种类 | 目标例程 | n(全带) | win | low7 | 写入值（≤5 种） | 槽分布 | 装载时刻 ambient handler |")
print("|---|---|---|---|---|---|---|---|---|---|")
for (s, k), d in sorted(G.items(), key=lambda kv: (-kv[1]["n"], kv[0]))[:LIM]:
    print("| %s | `%s` | %s | %s | %d | %d | %d | %s | %s | %s |"
          % (s, k, d["rel"], d["tgt"], d["n"], d["win"], d["low7"],
             top(d["vals"], 5, lambda v, n: "%d×%d" % (v, n)),
             " ".join("s%d:%d" % (sl, n) for sl, n in sorted(d["slots"].items())),
             top(d["hdl"], 2, lambda h, n: "%s:%d" % (h, n))))
print("（表内 %d 行／全表 %d 行；装载时刻的 ambient handler 取自该笔装载登记的「同槽最近一次派发」，"
      "不是本批新算的因果归属）" % (min(LIM, len(G)), len(G)))
print()

# ── T3 ph$184af 逐带 × 调用者 ─────────────────────────────────────────────
print("## T3 `ph$184af` 逐带 × 直接调用者（P5b67 §4.5「两个候选生产者各执行 0 次、装载 233 次」的第三路径）")
print("| 带 | 直接调用者键 | 帧种类 | 目标例程 | 第 1 层 | n(全带) | win | 窗内低7变化 | 写入值 | 通道③有无记录 |")
print("|---|---|---|---|---|---|---|---|---|---|")
n3 = 0
for b in range(4):
    for r in P[b]["siteRows"]:
        if r["site"] != "ph$184af": continue
        for c in r["callers"]:
            n3 += 1
            print("| 带%d | `%s` | %s | %s | %s | %d | %d | %d | %s | %s |"
                  % (b, c["key"], c["rel"], c.get("tgtLab") or H4(c.get("tgt")), c.get("f1key") or "—",
                     c["n"], c["win"], c["low7"], top(c["vals"], 8, lambda v, n: "%s×%d" % (v, n)),
                     "有 %d／无 %d" % (c["chanRec"], c["chanNone"])))
if not n3: print("| — | 本批未观测到 ph$184af 装载 | | | | | | | | |")
print()

# ── T4 人造帧（RTS 桥）────────────────────────────────────────────────────
print("## T4 人造帧（RTS 桥）专表")
print("| 带 | 桥指令 phys | 操作码 | 栈上 ra | ra−2 逻辑址 | 下一条指令 | 第 1 层调用者 | 落点站 | 桥笔数 | 其中低 7 变化 |")
print("|---|---|---|---|---|---|---|---|---|---|")
def HX(t): return int(str(t).lstrip("$"), 16)
for b in range(4):
    br = P[b]["bridge"]; sm = (P[b]["ex"].get("bridge") or [{}])[0]
    ra = HX(sm["ra"]) if sm.get("ra") else -1
    f1 = sm.get("f1") or {}
    print("| 带%d | %s | %s | %s | %s | %s | %s | %s | %d | %d |"
          % (b, sm.get("cur") or "—", sm.get("curOp") or "—", sm.get("ra") or "—", H4((ra - 2) & 0xffff),
             "下一条指令 ph$180a3＝rts（证据文 §4.1 逐字节）",
             "%s（形态 %s）" % (f1.get("key") or "—", f1.get("kind") or "—"),
             " ".join(br.get("sites") or []) or "—", br.get("n", 0), br.get("low7", 0)))
print("逐带第 1 层形态（pin.bridge.f1Kind）：" +
      "／".join("带%d %s" % (b, json.dumps(P[b]["bridge"]["f1Kind"], ensure_ascii=False)) for b in range(4)))
print()
for b in range(4):
    print("- 带%d %s %s：JSR 通道 jsr 帧 %d／有独立记录 %d／无记录 %d（其中可挂钩却无记录 %d；shell 档 %d）；"
          "名册 JSR 边界 %d 站（可挂钩 %d／入口 shell 跳过 %d），本带执行过的 JSR 站 %d 个共执行 %d 次；"
          "影子栈 eq %d／ne %d／nil %d（RTS 弹空 %d 次 ⇒ 只登记）"
          % (b, P[b]["tape"], P[b]["window"], P[b]["chan"]["jsrFrames"], P[b]["chan"]["rec"],
             P[b]["chan"]["none"], P[b]["chan"]["noneHookable"], P[b]["chan"]["noneShell"],
             P[b]["staticRoster"]["jsrBound"], P[b]["staticRoster"]["jsrHookOk"],
             P[b]["staticRoster"]["jsrSkipShell"], P[b]["staticRoster"]["jsrWithRuns"],
             P[b]["staticRoster"]["jsrRuns"], P[b]["shadow"]["eq"], P[b]["shadow"]["ne"],
             P[b]["shadow"]["nil"], P[b]["shadow"]["popEmpty"]))
