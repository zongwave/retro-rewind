#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b74 两通道逐字段比对：分析器（线性单遍扫描）vs 证人（`bisect` 二分归属）。

★射程必须写清（沿用 P5b73 §11 的口径）：本件只比「两个实现之间是否一致」，
**不比「与真实机器是否一致」**。流变异一般会让两个实现一起跟着变 ⇒ 不红 `X`
（那种变异只有钉档判据 `I` 与分析器的发表数交叉核对能抓）；
`X` 只对「某一侧算错」或「某一侧的导出件被单独改动」有牙。
比对项按实际执行的比较逐条计数后打印（不把字段数写死，避免与代码脱节）。
用法: python3 evidence/p5b74_channel.py <分析器json> <钉档目录> [带=0,1,2,3]
末行打 `CHANviol= N`（★末行约定＝量具自纠 57），N>0 则 exit 1。"""
import json, os, sys

AJP, PDIR = sys.argv[1], sys.argv[2]
BANDS = [int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else os.environ.get("P74_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
A = json.load(open(AJP, encoding="utf-8"))
viol, ncmp, groups = [], 0, {}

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
    p = json.load(open(os.path.join(PDIR, "p5b74_pin_band%d.json" % bi), encoding="utf-8"))
    for k in sorted(a["abs"]):
        cmpv("band%d abs.%s" % (bi, k), a["abs"][k], p["abs"].get(k), "abs")
    for k in sorted(a["slots"]):
        cmpv("band%d slots.%s" % (bi, k), a["slots"][k], p["slots"].get(k), "slots")
    for k in sorted(a["hists"]):
        cmpv("band%d hist.%s" % (bi, k), pairs(a["hists"][k]), pairs(p["hists"].get(k)), "hist")
    cmpv("band%d keyTable" % bi, sorted(map(str, a["keyTable"])), sorted(map(str, p["keyTable"])), "table")
    cmpv("band%d pair2x2" % bi, pairs(a["pair2x2"]), pairs(p["pair2x2"]), "table")
    cmpv("band%d gap" % bi, pairs(a["gap"]), pairs(p["gap"]), "table")
    cmpv("band%d roChain" % bi, sorted(map(str, a["roChain"])), sorted(map(str, p["roChain"])), "table")
    cmpv("band%d siteRows" % bi, json.dumps(a["siteRows"], ensure_ascii=False, sort_keys=True),
         json.dumps(p["siteRows"], ensure_ascii=False, sort_keys=True), "site")
    cmpv("band%d longest" % bi, json.dumps(a["longest"], sort_keys=True),
         json.dumps(p["longest"], sort_keys=True), "site")
# ── 跨带并集：分析器的 U6 读数 vs 从**钉档的逐带键表**独立重算（同一件事的第二条算法路径）──
if "crossband" in A:
    bands = A["crossband"]["bands"]
    perBand = {}
    for bi in bands:
        m = {}
        for ch, ix, h, tg, n in json.load(open(os.path.join(PDIR, "p5b74_pin_band%d.json" % bi), encoding="utf-8"))["keyTable"]:
            m.setdefault((ch, ix), set()).add((h, tg))
        perBand[bi] = m
    keysAll = set()
    for bi in bands:
        keysAll |= set(perBand[bi])
    reU = {"bands": bands, "unionKeys": len(keysAll),
           "unionMulti": len([k for k in keysAll if len(set().union(*[perBand[b].get(k, set()) for b in bands])) > 1]),
           "sharedAll": len([k for k in keysAll if all(k in perBand[b] for b in bands)]),
           "perBandKeys": [[b, len(perBand[b])] for b in bands]}
    for k in sorted(reU):
        cmpv("cross %s" % k, A["crossband"].get(k), reU[k], "cross")

ncross = groups.get("cross", 0)
per = (ncmp - ncross) // max(1, len(BANDS))
print("比对项合计 %d 项＝带内 %d 项×%d 带 ＋ 跨带 %d 项；带内每组 %d 项：%s"
      % (ncmp, per, len(BANDS), ncross, per,
         " ".join("%s=%d" % (k, v // max(1, len(BANDS))) for k, v in sorted(groups.items()) if k != "cross")))
print("跨带比对项另计 %d 项（组 cross）" % groups.get("cross", 0))
for v in viol[:20]:
    print("  " + v)
print("CHANviol= %d" % len(viol))
sys.exit(1 if viol else 0)
