#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b66 文档表格生成：从 run 目录的 pin 现算两张 markdown 表（写手表／派发表）。
只做排版与汇总，不引入新读数；数字与 evidence/p5b66_witness.py 读的是同一批 pin/jsonl。
用法: python3 evidence/p5b66_tables.py [runDir] | tee /tmp/p66_tables.md"""
import json, os, sys
from collections import Counter
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p66_run"
P = [json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in range(4)]

# ── 表一：观测写手站（谁写／写什么／位侧／带分布） ────────────────────────────
agg = {}
for b, p in enumerate(P):
    for s in p["siteRows"]:
        if s["total"] <= 0: continue
        a = agg.setdefault(s["site"], dict(routine=s["routine"], text=s["text"], ph=s["ph"],
                                           tot=[0] * 4, vals=Counter(), trans=Counter()))
        a["tot"][b] += s["total"]
        # ★勘正：pin 里 vals 的键是 JSON 十进制字符串（Counter 的 int 键被序列化成 "10"＝十进制 10），
        #   首版按 int(k,16) 解析 ⇒ 显示成 0x10；只有 ≥$0a 的写后值会错，且错得很像合法字节。
        for k, c in s["vals"].items(): a["vals"][int(k) if isinstance(k, str) else k] += c
        for k, c in s["trans"].items(): a["trans"][k] += c
print("| 站（起始 PC） | 例程 | 指令 | 总笔 | 带0 | 带1 | 带2 | 带3 | 写后值 top3 | 位侧 top2 |")
print("|---|---|---|---|---|---|---|---|---|---|")
for k, a in sorted(agg.items(), key=lambda kv: -sum(kv[1]["tot"])):
    vals = " ".join("`%02x`×%d" % (v, c) for v, c in a["vals"].most_common(3))
    tr = " ".join("%s:%d" % (t, c) for t, c in a["trans"].most_common(2))
    print("| %s | %s | `%s` | %d | %d | %d | %d | %d | %s | %s |"
          % (k, a["routine"] or "**未归属**", (a["text"] or "?"), sum(a["tot"]),
             *a["tot"], vals, tr))
print()
print("观测写手站合计 %d 站；未归属（已证段外）%d 站"
      % (len(agg), sum(1 for a in agg.values() if not a["routine"])))

# ── 表二：派发映射（选择子低 7 → 落点 → handler） ─────────────────────────────
d2 = {}
for b, p in enumerate(P):
    for k, v in p["dispatchByTag"].items():
        e = d2.setdefault(k, dict(n=0, tgt=set(), h=Counter(), per=[0] * 4))
        e["n"] += v["n"]; e["tgt"] |= set(v["tgtPh"]); e["per"][b] += v["n"]
        for h, c in v["handler"].items(): e["h"][h] += c
print("| 选择子低7 | 总笔 | 带0 | 带1 | 带2 | 带3 | 落点 | handler（是否含运动尾） |")
print("|---|---|---|---|---|---|---|---|")
for k, e in sorted(d2.items(), key=lambda kv: -kv[1]["n"]):
    h = "、".join("%s×%d" % (x, c) for x, c in e["h"].most_common()) or "**落点未归属**"
    print("| `$%s` | %d | %d | %d | %d | %d | %s | %s |"
          % (k, e["n"], *e["per"], "、".join(sorted(e["tgt"])), h))
print()
print("派发选择子取值 %d 个，总派发 %d 笔；落点数 %d，落点未归属 %d 个选择子"
      % (len(d2), sum(e["n"] for e in d2.values()),
         len({t for e in d2.values() for t in e["tgt"]}),
         sum(1 for e in d2.values() if not e["h"])))
