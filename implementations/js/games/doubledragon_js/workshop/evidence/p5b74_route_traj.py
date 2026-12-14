#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b74 分析器：路由索引（`$43..$49`）的轨迹 ＋ ★bit7 与索引低 7 位是否成对更新 ＋ 路由目标的函数性。

只答一条问题：**路由索引这一族的轨迹——一次装载被扫描环读几次、被 handler 入口吃几次；
装载不变期间「索引低 7 位」与「bit7」是否一起变；路由目标是否由（扫描链, 索引低 7 位）唯一决定。**

输入＝P5b70 已钉事件流（`<runDir>/b{N}.jsonl` ＋ `b{N}.json`），**不重跑机器**。
口径（与 P5b72/P5b73 逐条对齐，便于三批互校）：
  装载事件＝`V` 且 `fam=="i43"` 且非 RMW 回读（`rmwRead`）；
  路由读＝`R`（扫描环把 `$43,x` 原值读出，字段 `raw`）；handler 入口＝`O`（`idx`/`handler`/`tgt`/`chain`）；
  按事件全序 `s` 逐槽切段：第 i 段＝第 i 笔 i43 有效写（含）到下一笔同槽 i43 有效写（不含）；
  归属＝同槽 `s` 之前最近一笔该族有效写；**一律用全流切段**，发布窗（`f>=from`）只当分组维度。
本分析器刻意用**线性单遍扫描＋途中增量累加**（P5b73 分析器用 `bisect`，本批证人改用 `bisect`；
两批算法角色再对调一次，避免同一实现习惯把两批一起带进同一个坑）。
不答：装载站触发条件、bit7 的控制语义、handler 内部行为、派发闸门、玩法语义。
用法: python3 evidence/p5b74_route_traj.py [runDir=/tmp/p70_run] [--json OUT] [--bands 0,1,2,3]
"""
import json, os, sys
from collections import Counter, defaultdict

ARGS = sys.argv[1:]

def argv_num(name, dflt):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i + 1] if i + 1 < len(ARGS) else dflt
    return dflt

RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
BANDS = [int(x) for x in argv_num("--bands", os.environ.get("P74_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
JSON_OUT = argv_num("--json", None)
assert BANDS and all(0 <= b < 4 for b in BANDS), "--bands 只能是 0..3"

def kh(n):
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

def top3(counter):
    """确定性前 3 名：先按计数降序、再按值转字符串升序（量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def fmt_hist(c, key=lambda x: (x == "0", int(x) if str(x).isdigit() else 10 ** 9)):
    return " ".join("%s:%d" % (k, c[k]) for k in sorted(c, key=key)) or "（空）"

def gapk(n):
    if n is None:
        return "无O"
    return str(n) if n <= 3 else ("4-10" if n <= 10 else ("11-50" if n <= 50 else "51+"))

def load(b):
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8"))
    return E, P, P["from"]

def analyze(b):
    E, P, FROM = load(b)
    W = [e for e in E if e["t"] == "V" and e["fam"] == "i43" and not e.get("rmwRead")]
    R = [e for e in E if e["t"] == "R"]
    O = [e for e in E if e["t"] == "O"]
    X = [e for e in E if e["t"] == "X"]
    K = [e for e in E if e["t"] == "K" and e.get("kind") == "kernel"]
    # ── 线性单遍：按 s 升序走一遍，途中维护「该槽最近一笔有效写的 post」与「当前开放段」 ──
    stream = sorted(W + R + O, key=lambda x: x["s"])
    assert len(set(x["s"] for x in stream)) == len(stream), "事件全序 s 不唯一"
    segs = defaultdict(list)
    lastp, lastw = {}, {}
    pair2x2 = Counter()
    preO, preR = [], []
    identO_bad = identO_badRaw = identR_bad = 0
    oIdxHigh = rRawBit7 = 0
    hGapFirstO = Counter()
    keyTab = defaultdict(set)
    keyCnt = Counter()
    roChain = defaultdict(Counter)
    for e in stream:
        sl = e["slot"]
        if e["t"] == "V":
            idx7, bit7 = e["post"] & 0x7F, (e["post"] >> 7) & 1
            if sl in lastw:
                p7 = lastw[sl]["post"]
                pair2x2["bit7%s_idx7%s" % ("变" if ((p7 >> 7) & 1) != bit7 else "同",
                                           "变" if (p7 & 0x7F) != idx7 else "同")] += 1
            segs[sl].append({"slot": sl, "i": len(segs[sl]), "s": e["s"], "f": e["f"],
                             "win": 1 if e["f"] >= FROM else 0, "post": e["post"], "idx7": idx7,
                             "bit7": bit7, "site": e["site"], "nR": 0, "nO": 0,
                             "idx7set": set([idx7]), "bit7set": set([bit7]),
                             "keyset": set(), "handlerset": set(), "firstOf": None})
            lastw[sl], lastp[sl] = e, e["post"]
            continue
        lp = lastp.get(sl)
        roChain[e["chain"]][e["t"]] += 1
        if e["t"] == "R":
            if lp is not None and (lp & 0x7F) != (e["raw"] & 0x7F):
                identR_bad += 1
            if e["raw"] & 0x80:
                rRawBit7 += 1
        else:
            if lp is None:
                preO.append(e)
            else:
                if (lp & 0x7F) != e["idx"]:
                    identO_bad += 1
                if lp != e["idx"]:
                    identO_badRaw += 1
            if e["idx"] & 0x80:
                oIdxHigh += 1
            keyTab[(e["chain"], e["idx"])].add((e["handler"], e["tgt"]))
            keyCnt[(e["chain"], e["idx"])] += 1
        lst = segs.get(sl)
        if not lst:
            if e["t"] == "R":
                preR.append(e)
            continue
        sg = lst[-1]
        if e["t"] == "R":
            sg["nR"] += 1
        else:
            sg["nO"] += 1
            sg["keyset"].add((e["chain"], e["idx"]))
            sg["handlerset"].add(e["handler"])
            if sg["firstOf"] is None:
                sg["firstOf"] = e["f"]
                hGapFirstO[gapk(e["f"] - sg["f"])] += 1
    allseg = [sg for sl in sorted(segs) for sg in segs[sl]]
    # ── 直方图 ──
    hConsumeO_all = Counter(kh(sg["nO"]) for sg in allseg)
    hConsumeO_pub = Counter(kh(sg["nO"]) for sg in allseg if sg["win"])
    hConsumeO_pos = Counter(kh(sg["nO"]) for sg in allseg if sg["post"] & 0x7F)
    hConsumeR_all = Counter(kh(sg["nR"]) for sg in allseg)
    hIdle = Counter(kh(sg["nO"]) for sg in allseg if sg["nO"] == 0 and sg["nR"] > 0)
    hHand = Counter(str(len(sg["handlerset"])) for sg in allseg if sg["nO"])
    hKey = Counter(str(len(sg["keyset"])) for sg in allseg if sg["nO"])
    valsO = Counter(e["idx"] for e in O)
    valsW = Counter(e["post"] for e in W)
    # ── 站点表 ──
    bySite = defaultdict(list)
    for sg in allseg:
        bySite[sg["site"]].append(sg)
    nxt = Counter()
    for sl in sorted(segs):
        lst = segs[sl]
        for i in range(1, len(lst)):
            nxt[(lst[i - 1]["site"], lst[i]["site"])] += 1
    lab = {}
    for e in W:
        lab.setdefault(e["site"], (e.get("mn"), e.get("md"), e.get("labSS")))
    siteRows = []
    for site in sorted(bySite, key=lambda x: (-len(bySite[x]), x)):
        lst = bySite[site]
        nc = sum(sg["nO"] for sg in lst)
        siteRows.append({"site": site, "mn": lab[site][0], "md": lab[site][1], "labSS": lab[site][2],
                         "n": len(lst), "withO": sum(1 for sg in lst if sg["nO"]),
                         "mean": round(nc / float(len(lst)), 2), "max": max(sg["nO"] for sg in lst),
                         "vals": top3(Counter(sg["post"] for sg in lst)),
                         "bit7": sum(1 for sg in lst if sg["bit7"]),
                         "next": top3(Counter({k[1]: v for k, v in nxt.items() if k[0] == site}))})
    longest = sorted(allseg, key=lambda sg: (-sg["nO"], sg["slot"], sg["s"]))[:5]
    longest = [{"slot": sg["slot"], "site": sg["site"], "post": sg["post"], "nO": sg["nO"],
                "nR": sg["nR"], "f0": sg["f"], "nSite": len(bySite[sg["site"]])} for sg in longest]
    return dict(band=b, P=P, FROM=FROM, W=W, R=R, O=O, X=X, K=K, segs=segs, allseg=allseg,
                pair2x2=pair2x2, preO=preO, preR=preR, identO_bad=identO_bad, identO_badRaw=identO_badRaw,
                identR_bad=identR_bad, oIdxHigh=oIdxHigh, rRawBit7=rRawBit7, keyTab=keyTab, keyCnt=keyCnt,
                roChain=dict((k, dict(v)) for k, v in roChain.items()), hGapFirstO=hGapFirstO,
                hists=dict(hConsumeO_all=hConsumeO_all, hConsumeO_pub=hConsumeO_pub, hConsumeO_pos=hConsumeO_pos,
                           hConsumeR_all=hConsumeR_all, hIdle=hIdle,
                           hHand=hHand, hKey=hKey, valsO=valsO, valsW=valsW),
                siteRows=siteRows, longest=longest, nxt=nxt)

def crosscheck(A):
    """与分析器算法无关的独立锚：p5b70 已发表计数。返回 [(名, 我的值, 发表值, 是否一致)]"""
    P, O, R, W, K = A["P"], A["O"], A["R"], A["W"], A["K"]
    mw, ws, wf, ct = P["meta"]["windows"], P["wstat"], P["writes"]["byFamCls"], P["writes"]["consumedTot"]
    i43pub = sum(v for k, v in wf.items() if k.startswith("i43|"))
    i43cons = sum(v for k, v in ct.items() if k.startswith("i43|"))
    rows = [("handler 入口 O == meta.windows.total", len(O), mw["total"]),
            ("O(C6) == wstat.close6", sum(1 for e in O if e["chain"] == "C6"), ws["close6"]),
            ("O(C12) == wstat.close12ok", sum(1 for e in O if e["chain"] == "C12"), ws["close12ok"]),
            ("不同 idx 数(C6) == meta.windows.distinctIdx6", len(set(e["idx"] for e in O if e["chain"] == "C6")), mw["distinctIdx6"]),
            ("不同 idx 数(C12) == meta.windows.distinctIdx12", len(set(e["idx"] for e in O if e["chain"] == "C12")), mw["distinctIdx12"]),
            ("R−O == wstat.earlyBpl", len(R) - len(O), ws["earlyBpl"]),
            ("i43 有效写 == writes.byFamCls 的 i43|* 全类求和", len(W), i43pub),
            ("i43 有效写 == writes.consumedTot 的 i43|* 全类求和", len(W), i43cons),
            ("O 窗内 == meta.windows.win", sum(1 for e in O if e["win"]), mw["win"]),
            ("出口 X == 入口 O", len(A["X"]), len(O)),
            ("内核入口 K == kernel.entries（同流锚）", len(K), P["kernel"]["entries"])]
    return [(n, a, bb, a == bb) for n, a, bb in rows]

def dump(A):
    hs = A["hists"]
    return {"band": A["band"], "from": A["FROM"],
            "abs": {"nW": len(A["W"]), "nR": len(A["R"]), "nO": len(A["O"]), "nX": len(A["X"]), "nK": len(A["K"]),
                    "nSeg": len(A["allseg"]), "nSegWithO": sum(1 for s in A["allseg"] if s["nO"]),
                    "nSegWithR": sum(1 for s in A["allseg"] if s["nR"]),
                    "identO_bad": A["identO_bad"], "identO_badRaw": A["identO_badRaw"], "identR_bad": A["identR_bad"],
                    "oIdxHigh": A["oIdxHigh"], "rRawBit7": A["rRawBit7"],
                    "preON": len(A["preO"]), "preRN": len(A["preR"]),
                    "keyN": len(A["keyTab"]), "keyMultiN": sum(1 for v in A["keyTab"].values() if len(v) > 1),
                    "handlerN": len(set(e["handler"] for e in A["O"])), "roGap": len(A["R"]) - len(A["O"])},
            "slots": {"wSlots": sorted(A["segs"]),
                      "oSlots": sorted(set(e["slot"] for e in A["O"])), "rSlots": sorted(set(e["slot"] for e in A["R"])),
                      "preOSlots": sorted(set(e["slot"] for e in A["preO"])), "preRSlots": sorted(set(e["slot"] for e in A["preR"]))},
            "keyTable": sorted([[ch, ix, h, tg, A["keyCnt"][(ch, ix)]] for (ch, ix), vs in A["keyTab"].items()
                                for (h, tg) in vs]),
            "pair2x2": sorted(A["pair2x2"].items()),
            "hists": dict((k, sorted(v.items())) for k, v in hs.items()),
            "gap": sorted(A["hGapFirstO"].items()),
            "roChain": sorted([[c, t, n] for c, d in A["roChain"].items() for t, n in d.items()]),
            "siteRows": [[r["site"], r["n"], r["withO"], r["mean"], r["max"], r["vals"], r["bit7"], r["next"]]
                         for r in A["siteRows"]],
            "longest": [[r["slot"], r["site"], r["post"], r["nO"], r["nR"], r["f0"], r["nSite"]] for r in A["longest"]]}

print("# P5b74 路由索引（`$43..$49`）的轨迹＝一次装载 → 被扫描环读几次 → 被 handler 入口吃几次；★bit7 与低 7 位是否成对更新")
print("")
print("输入＝P5b70 已钉事件流；口径：装载＝`V`∧`fam==i43`∧非 `rmwRead`；路由读＝`R.raw`；handler 入口＝`O.idx`；全流切段，发布窗只当分组。")
AGG = {}
KEYROWS = {}
for bi in BANDS:
    A = analyze(bi)
    hs = A["hists"]
    print("\n---\n## 带 %d（%s，from=%d，帧数 %d）" % (bi, A["P"]["tape"], A["FROM"], A["P"]["frames"]))
    bad = [r for r in crosscheck(A) if not r[3]]
    print("\n**交叉核对 p5b70 发表数：全 %s（%d 项）**" % ("True" if not bad else "★有失配", len(crosscheck(A))))
    for n, a, bb, ok in crosscheck(A):
        if not ok:
            print("- ★违例 %s：分析器=%s 发表=%s" % (n, a, bb))
    ab = dump(A)["abs"]
    print("\n**U0 绝对读数**：i43 有效写 %d ／ 路由读 R %d ／ handler 入口 O %d ／ 出口 X %d ／ 内核入口 K %d"
          % (ab["nW"], ab["nR"], ab["nO"], ab["nX"], ab["nK"]))
    print("- 段数 %d（有 O %d／有 R %d）；R−O＝%d" % (ab["nSeg"], ab["nSegWithO"], ab["nSegWithR"], ab["roGap"]))
    print("- ★恒等 `O.idx == 最近同槽 i43 写 post & 0x7F`：**违例 %d**（未掩码违例 %d，全部由 bit7 造成）"
          % (ab["identO_bad"], ab["identO_badRaw"]))
    print("- ★恒等 `R.raw & 0x7F == 最近同槽 i43 写 post & 0x7F`：**违例 %d**" % ab["identR_bad"])
    print("- `O.idx` 带 bit7 的次数 %d（应为 0）；`R.raw` bit7 置位 %d/%d＝%.1f%%"
          % (ab["oIdxHigh"], ab["rRawBit7"], ab["nR"], 100.0 * ab["rRawBit7"] / max(1, ab["nR"])))
    print("- 写手槽域 %s ／ O 槽域 %s ／ R 槽域 %s；无段可归 O %d（槽 %s）／R %d（槽 %s）"
          % (dump(A)["slots"]["wSlots"], dump(A)["slots"]["oSlots"], dump(A)["slots"]["rSlots"],
             ab["preON"], dump(A)["slots"]["preOSlots"], ab["preRN"], dump(A)["slots"]["preRSlots"]))
    print("- ★`(链,索引低 7 位) → (handler,tgt)` 键数 %d，**一对多键数 %d**；不同 handler 数 %d"
          % (ab["keyN"], ab["keyMultiN"], ab["handlerN"]))
    if ab["keyMultiN"]:
        print("  ★违例：存在一对多键 %s" % [k for k, v in A["keyTab"].items() if len(v) > 1][:5])
    print("- 各链 R/O： %s" % " ".join("%s:R=%d O=%d" % (c, A["roChain"][c].get("R", 0), A["roChain"][c].get("O", 0))
                                    for c in sorted(A["roChain"])))
    print("\n**U1 一次装载被吃几次（段→计数分桶）**")
    print("- 被 handler 入口 O 吃：全流 `%s`；发布窗 `%s`；仅数 `idx7>0` 的段 `%s`"
          % (fmt_hist(hs["hConsumeO_all"]), fmt_hist(hs["hConsumeO_pub"]), fmt_hist(hs["hConsumeO_pos"])))
    print("- 被扫描环 R 吃：`%s`；只被读没被路由（`nO==0∧nR>0`）：`%s`"
          % (fmt_hist(hs["hConsumeR_all"]), fmt_hist(hs["hIdle"])))
    print("- 〔不作事实〕「同一段内 `idx7`／`bit7` 恒定」是切段定义的推论，不列为发现；两半是否成对更新见 U3 的 2×2。")
    print("- 同一段内不同 handler 数（只数有 O 的段）：`%s`；同一段内不同 `(链,idx7)` 键数：`%s`"
          % (fmt_hist(hs["hHand"]), fmt_hist(hs["hKey"])))
    print("- 装载→首次同槽 O 的帧间隔：`%s`" % fmt_hist(A["hGapFirstO"]))
    print("\n**U2 ★路由目标的函数性**（同一 `(链,idx7)` 是否恒给同一 handler 与同一入口地址）")
    per = defaultdict(list)
    for ch, ix, h, tg, n in dump(A)["keyTable"]:
        per[ch].append((ix, h, n, tg))
    for ch in sorted(per):
        rows = sorted(per[ch])
        print("- %s：键 %d 个；O 次数 top3 %s" % (ch, len(rows), " ".join("%s:%d" % (kv[0], kv[1]) for kv in top3(Counter({ix: n for ix, h, n, tg in rows})))))
        for ix, h, n, tg in rows[:6]:
            print("  - idx7=%-3d → `%s` tgt=$%04x，O 次数 %d" % (ix, h, tg, n))
        if len(rows) > 6:
            print("  - …（其余 %d 键见 `--json` 导出）" % (len(rows) - 6))
    rev = defaultdict(set)
    for (ch, ix), vs in A["keyTab"].items():
        for (h, tg) in vs:
            rev[h].add((ch, ix))
    multi = dict((h, sorted(v)) for h, v in rev.items() if len(v) > 1)
    print("- 反向多对一（同一 handler 被多个 `(链,idx7)` 命中）：%d 个：%s"
          % (len(multi), " ".join("`%s`←%s" % (h, "+".join("%s:%d" % c for c in v)) for h, v in sorted(multi.items())[:6])))
    print("\n**U3 ★bit7 与索引低 7 位是否成对更新**（同槽相邻两笔 i43 有效写的 2×2）")
    print("- %s" % fmt_hist(A["pair2x2"], key=lambda x: x))
    print("- 装载值（post 全字节）取值 %d 种；O 侧 `idx7` 取值 %d 种；装载值 top6：`%s`"
          % (len(hs["valsW"]), len(hs["valsO"]), " ".join("%d:%d" % kv for kv in top3(hs["valsW"]))))
    print("\n**U4 装载站分组**（段数／有 O 段／均值／最多／值 top3／bit7 置位段数／下一站 top3）")
    print("")
    print("| 站 | def | 段 | 有O | 均值 | 最多 | 值 top3 | bit7 | 下一站 top3 |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in A["siteRows"][:12]:
        print("| `%s` | `%s %s`/`%s` | %d | %d | %s | %d | %s | %d | %s |"
              % (r["site"], r["mn"] or "", r["md"] or "", (r["labSS"] or "")[:28], r["n"], r["withO"],
                 r["mean"], r["max"], " ".join("%d:%d" % kv for kv in r["vals"]), r["bit7"],
                 " ".join("%s:%d" % kv for kv in r["next"])))
    if len(A["siteRows"]) > 12:
        print("| …其余 %d 站见 `--json` | | | | | | | | |" % (len(A["siteRows"]) - 12))
    print("\n**U5 最长段（一次装载被路由吃得最多的 5 段）**")
    for r in A["longest"]:
        print("- 槽%d `%s` post=%d（idx7=%d bit7=%d）：O %d 次／R %d 次，起于 f%d，该站共 %d 段"
              % (r["slot"], r["site"], r["post"], r["post"] & 0x7F, (r["post"] >> 7) & 1,
                 r["nO"], r["nR"], r["f0"], r["nSite"]))
    AGG[str(bi)] = dump(A)
    KEYROWS[bi] = dump(A)["keyTable"]

# ── U6 跨带并集：只在多带同时分析时打印（电池只跑带 0，不受影响）──
# ★这批的头号主张「路由＝(链,索引低 7 位) 的查表函数」如果只在单带内成立，
#   完全可能只是「一张带恰好没遇到第二个 handler」。跨带并集把这条主张的强度换到
#   四条独立录像带的联合观测上：同一键在不同带里必须给出同一个 handler 与同一入口地址。
CROSS = None
if len(BANDS) > 1:
    perBand = {}
    for bi in BANDS:
        m = {}
        for ch, ix, h, tg, n in KEYROWS[bi]:
            m.setdefault((ch, ix), set()).add((h, tg))
        perBand[bi] = m
    keysAll = set()
    for bi in BANDS:
        keysAll |= set(perBand[bi])
    multiCross = sorted([k for k in keysAll if len(set().union(*[perBand[b].get(k, set()) for b in BANDS])) > 1])
    shared = sorted([k for k in keysAll if all(k in perBand[b] for b in BANDS)])
    pair = sorted([[("%d-%d" % (a, b)), len([k for k in keysAll if k in perBand[a] and k in perBand[b]])]
                   for ia, a in enumerate(BANDS) for b in BANDS[ia + 1:]])
    hUnion = sorted(set(h for b in BANDS for (_, _, h, _, _) in KEYROWS[b]))
    revAll = {}
    for b in BANDS:
        for ch, ix, h, tg, n in KEYROWS[b]:
            revAll.setdefault(h, set()).add((ch, ix))
    CROSS = {"bands": list(BANDS), "unionKeys": len(keysAll), "unionMulti": len(multiCross),
             "multiKeys": [list(k) for k in multiCross],
             "sharedAll": len(shared), "pairShared": pair,
             "handlerUnion": len(hUnion), "revMultiUnion": len([h for h, v in revAll.items() if len(v) > 1]),
             "perBandKeys": [[b, len(perBand[b])] for b in BANDS]}
    print("\n**U6 ★跨带并集（路由表的联合观测；带 %s）**" % ",".join(str(b) for b in BANDS))
    print("- 各带键数 %s；并集键数 **%d**；★跨带一对多键数 **%d**%s"
          % (" ".join("%d:%d" % (b, len(perBand[b])) for b in BANDS), len(keysAll), len(multiCross),
             "" if not multiCross else "：%s" % multiCross[:5]))
    print("- 四带共有键 %d；两两共有 %s；handler 名并集 %d；反向多对一（跨带）%d"
          % (len(shared), " ".join("%s:%d" % (a, n) for a, n in pair), len(hUnion),
             len([h for h, v in revAll.items() if len(v) > 1])))
    print("- 读法：跨带一对多＝0 ⇒ 「同一 (链,索引低 7 位) 恒给同一 handler 与同一入口地址」在四条独立带的联合上成立；"
          "但**它不覆盖任何一条带没走到的键**，键空间在此四带之外是否仍是这张表，本批不证明。")
if CROSS:
    AGG["crossband"] = CROSS

if JSON_OUT:
    json.dump(AGG, open(JSON_OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("\n[json] 已写出 %s" % JSON_OUT)
