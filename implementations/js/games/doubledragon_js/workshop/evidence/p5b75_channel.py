#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b75 两通道逐字段比对：分析器（正向配对）vs 证人（反向配对＋`bisect` 段归属）。

★射程必须写清（沿用 P5b73 §11／P5b74 的口径）：本件只比「两个实现之间是否一致」，
**不比「与真实机器是否一致」**。流变异一般会让两侧一起跟着变 ⇒ 本件不红
（那种变异只有钉档与分析器的发表数交叉核对能抓）；本件只对「某一侧算错」
或「某一侧的导出件被单独改动」有牙。
比对项按实际执行的比较逐条计数后打印（不把字段数写死，避免与代码脱节）。
分析器有、钉档没有的字段算失配（防「证人少导出一个字段」静默漏比）。
用法: python3 evidence/p5b75_channel.py <分析器json> <钉档目录> [带=0,1,2,3]
末行打 `CHANviol= N`（末行约定＝P5b74 量具自纠 57），N>0 则 exit 1。"""
import json, os, sys

AJP, PDIR = sys.argv[1], sys.argv[2]
BANDS = [int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else os.environ.get("P75_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
A = json.load(open(AJP, encoding="utf-8"))
viol, ncmp, groups, extras = [], 0, {}, set()

def cmpv(tag, x, y, grp):
    global ncmp
    ncmp += 1
    groups[grp] = groups.get(grp, 0) + 1
    if x != y:
        viol.append("%s 分析器=%s 证人=%s" % (tag, str(x)[:150], str(y)[:150]))

def pairs(o):
    return sorted([[str(k), v] for k, v in o])

for bi in BANDS:
    a = A[str(bi)]
    p = json.load(open(os.path.join(PDIR, "p5b75_pin_band%d.json" % bi), encoding="utf-8"))
    for k in sorted(a["abs"]):
        if k not in p["abs"]:
            cmpv("band%d abs.%s" % (bi, k), a["abs"][k], "<钉档缺该字段>", "abs")
        else:
            cmpv("band%d abs.%s" % (bi, k), a["abs"][k], p["abs"][k], "abs")
    for k in sorted(a["hists"]):
        if k not in p["hists"]:
            cmpv("band%d hist.%s" % (bi, k), pairs(a["hists"][k]), "<钉档缺该字段>", "hist")
        else:
            cmpv("band%d hist.%s" % (bi, k), pairs(a["hists"][k]), pairs(p["hists"][k]), "hist")
    for k in ("idx7Table", "bothIdx7", "only0Idx7", "framePair"):
        if k not in p:
            cmpv("band%d %s" % (bi, k), json.dumps(a[k], sort_keys=True), "<钉档缺该字段>", "table")
        else:
            cmpv("band%d %s" % (bi, k), json.dumps(a[k], sort_keys=True), json.dumps(p[k], sort_keys=True), "table")
    cmpv("band%d from" % bi, a["from"], p["from"], "meta")
    # 证人独有的段侧读数：只登记条数，不参与一致性判定（打印在末尾）
    for k in sorted(set(p["abs"]) - set(a["abs"])):
        extras.add(k)
    for k in sorted(set(p) - set(a) - {"band", "from"}):
        extras.add(k)
print("比对项合计 %d 项（%d 带）；每组 %s" % (ncmp, len(BANDS), " ".join("%s=%d" % (k, v) for k, v in sorted(groups.items()))))
for v in viol[:20]:
    print("  " + v)
print("证人独有字段（不参与判定）%d 个：%s" % (len(extras), " ".join(sorted(extras))))
print("CHANviol= %d" % len(viol))
sys.exit(1 if viol else 0)
