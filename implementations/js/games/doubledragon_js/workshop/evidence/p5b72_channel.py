#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b72 两通道逐字段比对：分析器（线性扫描）vs 证人（bisect 独立切段）。

为什么单独立一个件：P5b71 第 34 条的教训是「证人自己算错时它照样全绿」，唯一的抓手就是
让两个独立实现逐字段对撞。本件把该比对从「人跑一次」升级成脚本步骤，并纳入变异电池射程。
用法: python3 evidence/p5b72_channel.py <分析器json> <钉档目录> [带=0,1,2,3]
末行打 `CHANviol= N`，N>0 则 exit 1。"""
import json, os, sys

AJP, PDIR = sys.argv[1], sys.argv[2]
BANDS = [int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else os.environ.get("P72_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
A = json.load(open(AJP, encoding="utf-8"))
viol = []
def cmpv(tag, x, y):
    if x != y: viol.append("%s 分析器=%s 证人=%s" % (tag, x, y))
for bi in BANDS:
    a = A[str(bi)] if str(bi) in A else A[bi]
    p = json.load(open(os.path.join(PDIR, "p5b72_pin_band%d.json" % bi), encoding="utf-8"))
    pa = p["abs"]
    cmpv("band%d nK" % bi, a["nK"], pa["nK"])
    cmpv("band%d kWin" % bi, a["kWin"], pa["kWin"])
    cmpv("band%d nDistW" % bi, a["nDistW"], pa["nDistW"])
    cmpv("band%d nDistWPub" % bi, a["nDistWPub"], pa["nDistWPub"])
    cmpv("band%d nSeg" % bi, a["nEp"], pa["nSeg"])
    cmpv("band%d nSegPos" % bi, a["nEpPos"], pa["nSegPos"])
    cmpv("band%d pre" % bi, a["prehistory"], pa["pre"])
    cmpv("band%d preDPos" % bi, a["prehistoryDPos"], pa["preDPos"])
    cmpv("band%d kOutN" % bi, a["kOutN"], pa["kOutN"])
    cmpv("band%d kOutDPos" % bi, a["kOutDPos"], pa["kOutDPos"])
    cmpv("band%d dBadAll" % bi, a["dBadAll"], pa["dBadAll"])
    cmpv("band%d decayCov" % bi, a["decayTotal"], pa["decayCov"])
    cmpv("band%d vSlots" % bi, a["vSlots"], p["vSlots"])
    cmpv("band%d kOutSlots" % bi, a["kOutSlots"], p["kOutSlots"])
    cmpv("band%d kOutReads" % bi, a["kOutReads"], p["kOutReads"])   # 两侧都已是 [[slot,d],n] 的列表
    cmpv("band%d segK" % bi, a["epKHist"], p["segK"])
    cmpv("band%d term" % bi, a["term"], p["term"])
    cmpv("band%d chainLen" % bi, {str(k): v for k, v in a["chainLen"].items()}, p["chainLen"])
    cmpv("band%d prepost" % bi, a["prepost"], p["prepost"])
    sa = sorted([[r["site"], r["n"], r["npos"], r["k0"], r["kmax"], r["kfsum"]] for r in a["sites"]])
    cmpv("band%d sites" % bi, sa, sorted([list(x) for x in p["sites"]]))
for v in viol[:20]: print("不符", v)
print("CHANviol= %d" % len(viol))
sys.exit(1 if viol else 0)
