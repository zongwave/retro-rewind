#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b73 两通道逐字段比对：分析器（`bisect` 二分＋事后分组）vs 证人（线性单遍扫描＋增量累加）。

为什么单独立一个件：P5b71 第 34 条的教训是「证人自己算错时它照样全绿」；P5b73 又添一条实据
——量具自纠 55：证人首版把「有 K 的 d 段槽」当成「dist 写手槽域」，正是这种字段对撞当场抓出的。
本件把该比对从「人跑一次」升级成脚本步骤，并纳入变异电池射程（判据标签 `X`）。
比对范围（每带 34 项）：绝对读数 16 项＋槽域 4 项＋族外索引读数＋11 组直方图＋每站七元组＋最长段。
用法: python3 evidence/p5b73_channel.py <分析器json> <钉档目录> [带=0,1,2,3]
末行打 `CHANviol= N`，N>0 则 exit 1。"""
import json, os, sys

AJP, PDIR = sys.argv[1], sys.argv[2]
BANDS = [int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else os.environ.get("P73_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
A = json.load(open(AJP, encoding="utf-8"))
viol = []

def cmpv(tag, x, y):
    if x != y:
        viol.append("%s 分析器=%s 证人=%s" % (tag, str(x)[:120], str(y)[:120]))

def pairs(o):
    """直方图统一成 [[str 键, 计数], ...] 排序形式（int 键／元组键都归一）。"""
    return sorted([[str(k), v] for k, v in o])

for bi in BANDS:
    a = A[str(bi)] if str(bi) in A else A[bi]
    p = json.load(open(os.path.join(PDIR, "p5b73_pin_band%d.json" % bi), encoding="utf-8"))
    pa = p["abs"]
    for k in ("nK", "kWin", "kNoWin", "nAngW", "nAngWPub", "nDistW", "nSeg", "nSegWithK",
              "badWin", "badNoWin", "uniqBadN", "preAN", "preDN", "backT", "backTpos", "nCells"):
        cmpv("band%d abs.%s" % (bi, k), a[k], pa.get(k))
    for k in ("aSlots", "dSlots", "kOutSlots"):
        cmpv("band%d slots.%s" % (bi, k), a[k], p["slots"].get(k))
    cmpv("band%d slots.preSlots" % bi, a["preSlots"], p["slots"].get("preSlots"))
    # 两边都已过 JSON 往返（元组→列表），逐项深比即可
    cmpv("band%d kOutReads" % bi, sorted(json.dumps(x, ensure_ascii=False, sort_keys=True) for x in a["kOutReads"]),
         sorted(json.dumps(x, ensure_ascii=False, sort_keys=True) for x in p["kOutReads"]))
    for k in ("hAll", "hPub", "hPos", "hIdle", "hThetaPerDseg", "hThetaPerDsegPos",
              "revT", "revTpos", "dperA", "angValsK", "angValsW"):
        cmpv("band%d hist.%s" % (bi, k), pairs(a[k]), pairs(p[k]))
    # 每站七元组：分析器是字典、证人是列表，显式映射后逐项比
    arows = [[r["site"], r["n"], r["withK"], r["mean"], r["max"],
              sorted([[str(k), v] for k, v in r["vals"]]),
              sorted([[str(k), v] for k, v in r["next"]])] for r in a["siteRows"]]
    prows = [[r[0], r[1], r[2], r[3], r[4],
              sorted([[str(k), v] for k, v in r[5]]),
              sorted([[str(k), v] for k, v in r[6]])] for r in p["siteRows"]]
    cmpv("band%d siteRows" % bi, arows, prows)
    alog = [[r["slot"], r["site"], r["val"], r["nk"], r["f0"], r["nSite"]] for r in a["longest"]]
    cmpv("band%d longest" % bi, alog, p["longest"])
print("比对字段数（每带）= 16 abs + 4 slots + 1 kOutReads + 11 hist + 2 站点/最长段 = 34")
for v in viol[:20]:
    print("  " + v)
print("CHANviol= %d" % len(viol))   # ★末行（量具自纠 57：首版计数行在明细之前，
                                    #   电池取 `split[1].strip()` 会把后面的明细一起吃进来）
sys.exit(1 if viol else 0)
