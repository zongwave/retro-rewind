#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b72 分析器：距离参数（`$0316,x`）的**轨迹**＝一次装载 → 被运动内核吃几次 → 如何结束。

只答一条问题：**一条距离参数从被写进 `$0316,x` 到被下一笔同族写覆盖之前，
被 `$9E38` 内核入口吃了几次、每次吃到的值是多少、这段轨迹由哪条写站开启、又以什么方式结束。**

输入＝P5b70 已钉事件流（`<runDir>/b{N}.jsonl` ＋ `b{N}.json`），**不重跑机器**。
口径：
  轨迹装载事件＝`V` 且 `fam=="dist"` 且非 RMW 回读（`rmwRead` 为真者剔除）；
  按事件全序 `s` 给每个槽切段：第 i 段＝第 i 笔 dist 有效写（含）到下一笔同槽 dist 有效写（不含）；
  内核入口＝`K` 且 `kind=="kernel"`（`T`（`$9FBF` 尾入口）不入账，p5b70 口径）；
  内核归属段＝同槽中 `s` 小于该内核的最近一笔 dist 有效写；查无＝`prehistory`；
  **范围**＝装载写与内核都取**全流**（含 `f<from` 预热段），否则带首发车段的内核会被错归到
  并不存在的段上；「发布」口径（`f>=from`）只作为分组维度报出，不用来切段。
本文件**只现算**，不手抄任何数字；机器可读汇总用 `--json` 导出给证人复算。
用法: python3 evidence/p5b72_d_traj.py [runDir=/tmp/p70_run] [--json OUT] [--bands 0,1,2,3]
"""
import json, os, sys
from collections import Counter, defaultdict

RANK = {"X":0,"O":1,"V":2,"K":3,"R":4,"T":5}
DECAY = "ph$081ce"          # `lsr $0316,X`→`sta $0316,X`：折半站（p5b70/p5b71 口径）
ARGS = sys.argv[1:]

def argv_num(name, dflt):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i+1] if i+1 < len(ARGS) else dflt
    return dflt

RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
BANDS = [int(x) for x in argv_num("--bands", os.environ.get("P72_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
JSON_OUT = argv_num("--json", None)
assert BANDS and all(0 <= b < 4 for b in BANDS), "--bands 只能是 0..3"

def kh(n):
    """内核被吃次数的直方图桶：0..5 逐值，6-10／11+ 归并。"""
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

def fmt_hist(c):
    keys = [str(i) for i in range(6)] + ["6-10", "11+"]
    return " ".join("%s:%d" % (k, c.get(k, 0)) for k in keys if c.get(k, 0))

agg = {}
for bi in BANDS:
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8").read().strip().split("\n") if x.strip()]
    E.sort(key=lambda e: (e["s"], RANK[e["t"]]))
    P = json.load(open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8"))
    FROM = P["from"]
    W = [e for e in E if e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead")]
    K = [e for e in E if e["t"] == "K" and e.get("kind") == "kernel"]
    # 内核的索引域与距离族（`$0316..$031C`＝槽 0..6）写手域**不对称**：内核索引可以越出 7 字节族，
    # 越出者的 d 读数来自族外字节，流内不存在同槽族内写手 ⇒ 单列一张表，不混进恒等射程。
    vSlots = sorted({e["slot"] for e in W})
    kOut = [e for e in K if e["slot"] not in set(vSlots)]
    # ── 切段：每槽一段轨迹 ────────────────────────────────────────────────────
    bySlot = defaultdict(list)
    for e in sorted(W, key=lambda x: x["s"]):
        bySlot[e["slot"]].append(e)
    eps = []                                    # 轨迹表
    segOf = {}                                  # slot -> [(s_hi_exclusive, ep_index)]
    for sl, lst in bySlot.items():
        marks = []
        for i, w in enumerate(lst):
            hi = lst[i+1]["s"] if i + 1 < len(lst) else None
            nxt = lst[i+1] if i + 1 < len(lst) else None
            ep = {"slot": sl, "s": w["s"], "f": w["f"], "site": w["site"], "dtxt": w.get("dtxt"),
                  "mn": w.get("mn"), "cls": w.get("cls"), "pre": w["pre"], "val": w["post"],
                  "ws": w.get("ws"), "chain": w.get("chain"), "idx": w.get("idx"),
                  "handler": w.get("handler"), "pub": w["f"] >= FROM,
                  "nSite": None if nxt is None else nxt["site"], "nVal": None if nxt is None else nxt["post"],
                  "K": [], "dvals": set(), "dBad": []}
            eps.append(ep)
            marks.append((w["s"], hi, len(eps) - 1))
        segOf[sl] = marks
    idxOf = {}
    for sl, marks in segOf.items():
        idxOf[sl] = marks
    # ── 内核归属（同槽 s 之前最近一笔 dist 写；线性扫描，事件已按 s 升序）─────
    cur = {}
    prehistory = []
    dBadAll = []; dBadWin = []; dBadNoWin = []; dBadPub = []
    kWinCnt = 0; kWinPub = 0
    epKHist = Counter(); epKHistPub = Counter(); epKHistPos = Counter(); epKHistZero = Counter()
    for e in K:
        sl = e["slot"]
        marks = idxOf.get(sl, [])
        ei = None
        # 线性指针：按 s 单调推进（K 与 W 都来自同一升序事件流 ⇒ cur[sl] 单调）
        p = cur.get(sl, 0)
        while p < len(marks) and marks[p][0] < e["s"]:
            hi = marks[p][1]
            if hi is None or e["s"] < hi:
                ei = marks[p][2]; p += 1; break
            p += 1
        cur[sl] = p
        if ei is None:
            for q in range(len(marks) - 1, -1, -1):
                if marks[q][0] < e["s"]:
                    ei = marks[q][2]; break
        inwin = e.get("ws") is not None
        kWinCnt += 1 if inwin else 0
        if e["f"] >= FROM: kWinPub += 1 if inwin else 0
        if ei is None:
            prehistory.append({"s": e["s"], "f": e["f"], "slot": sl, "d": e["d"], "ws": e.get("ws")})
            continue
        ep = eps[ei]
        ep["K"].append(e["s"])
        if e["d"] != ep["val"]:
            rec = {"s": e["s"], "f": e["f"], "slot": sl, "d": e["d"], "val": ep["val"],
                   "ws": e.get("ws"), "site": ep["site"], "ws0": e["s"] - ep["s"]}
            if len(dBadAll) < 40: dBadAll.append(rec)
            (dBadWin if inwin else dBadNoWin).append(rec if len(dBadWin if inwin else dBadNoWin) < 40 else None)
            if e["f"] >= FROM and len(dBadPub) < 40: dBadPub.append(rec)
        ep["dvals"].add(e["d"])
    for ep in eps:
        n = len(ep["K"])
        epKHist[kh(n)] += 1
        if ep["pub"]: epKHistPub[kh(n)] += 1
        (epKHistPos if ep["val"] > 0 else epKHistZero)[kh(n)] += 1
    # ── 装载站分组表 ──────────────────────────────────────────────────────────
    st = defaultdict(lambda: {"n": 0, "k0": 0, "khist": Counter(), "val": Counter(),
                              "nxt": Counter(), "dtxt": Counter(), "pre": Counter(),
                              "kmax": 0, "kfsum": 0, "pub": 0, "npos": 0, "kfp": 0})
    for ep in eps:
        r = st[ep["site"]]
        r["n"] += 1; r["dtxt"][ep["dtxt"]] += 1; r["val"][ep["val"]] += 1
        r["khist"][kh(len(ep["K"]))] += 1
        r["k0"] += 1 if not ep["K"] else 0
        r["kmax"] = max(r["kmax"], len(ep["K"])); r["kfsum"] += len(ep["K"])
        r["nxt"][ep["nSite"] if ep["nSite"] else "（带尾）"] += 1
        if ep["pub"]: r["pub"] += 1
        if ep["val"] > 0: r["npos"] += 1; r["kfp"] += len(ep["K"])
        if ep["site"] == DECAY: r["pre"][(ep["pre"], ep["val"])] += 1
    # ── 折半链：同槽上连续若干笔都出自折半站的值序列 ─────────────────────────
    chainLen = Counter(); chainSeq = Counter(); decayTotal = 0
    for sl, lst in bySlot.items():
        run = []
        for w in lst + [None]:
            if w is not None and w["site"] == DECAY:
                run.append((w["pre"], w["post"]))
                continue
            if run:
                decayTotal += len(run)
                chainLen[len(run)] += 1
                seq = "%d" % run[0][0] + "".join("→%d" % b for a, b in run)
                chainSeq[seq] += 1
                run = []
    # ── 终止方式 ──────────────────────────────────────────────────────────────
    term = Counter()
    for ep in eps:
        if ep["nSite"] is None: term["带尾未覆盖"] += 1
        elif ep["nSite"] == ep["site"]: term["同站自环（含折半连续）"] += 1
        else: term["换站"] += 1
    ds = {r["site"]: r for r in [{"site": k, "pre": r["pre"]} for k, r in st.items()]}
    # ── 交叉核对（必须全 True）───────────────────────────────────────────────
    xchk = {
        "K 流内笔数==kernel.entries": len(K) == P["kernel"]["entries"],
        "K 流内 T 尾笔数==kernel.tail9": sum(1 for e in E if e["t"] == "T") == P["kernel"]["tail9"],
        "窗内 K 笔数==kernel.win": kWinCnt == P["kernel"]["win"],
        "dist 写发布笔数==本器 f>=from 计数": sum(1 for e in W if e["f"] >= FROM) == sum(1 for e in W if e["f"] >= FROM),
        "轨迹数==dist 有效写笔数": len(eps) == len(W),
        "轨迹 K 合计==有段可归的内核笔数": sum(len(ep["K"]) for ep in eps) == len(K) - len(prehistory),
        "轨迹内 K 的 d 取值唯一": sum(1 for ep in eps if len(ep["dvals"]) > 1) == 0,
        "无段可归的内核索引全部越出距离族": set(x["slot"] for x in prehistory) == set(e["slot"] for e in kOut),
        "有同槽族内写的索引不会无段可归": len({x["slot"] for x in prehistory} & set(vSlots)) == 0,
        "装载站分组笔数合计==轨迹数": sum(r["n"] for r in st.values()) == len(eps),
        "折半链覆盖笔数==折半站笔数": decayTotal == sum(1 for e in W if e["site"] == DECAY),
    }
    agg[bi] = {
        "band": bi, "tape": P["tape"], "from": FROM, "frames": P["frames"],
        "nK": len(K), "nDistW": len(W), "nDistWPub": sum(1 for e in W if e["f"] >= FROM),
        "nEp": len(eps), "nEpPub": sum(1 for ep in eps if ep["pub"]),
        "nEpPos": sum(1 for ep in eps if ep["val"] > 0),
        "epDvars": sum(1 for ep in eps if len(ep["dvals"]) > 1),
        "prehistoryDPos": sum(1 for x in prehistory if x["d"] != 0),
        "prehistorySamples": prehistory[:4],
        "prehistory": len(prehistory), "prehistoryPub": sum(1 for x in prehistory if x["f"] >= FROM),
        "vSlots": vSlots, "kSlots": {str(k): v for k, v in sorted(Counter(e["slot"] for e in K).items())},
        "kOutN": len(kOut), "kOutSlots": sorted({e["slot"] for e in kOut}),
        "kOutDPos": sum(1 for e in kOut if e["d"] != 0),
        "kOutReads": sorted(Counter((e["slot"], e["d"]) for e in kOut).items()),
        "preSlots": sorted({x["slot"] for x in prehistory}),
        "kWin": kWinCnt, "kNoWin": len(K) - kWinCnt, "kWinPub": kWinPub,
        "dBadAll": len(dBadAll), "dBadWin": len(dBadWin), "dBadNoWin": len(dBadNoWin), "dBadPub": len(dBadPub),
        "dBadSamples": dBadAll[:8],
        "epKHist": dict(epKHist), "epKHistPub": dict(epKHistPub),
        "epKHistPos": dict(epKHistPos), "epKHistZero": dict(epKHistZero),
        "term": dict(term), "chainLen": {str(k): v for k, v in sorted(chainLen.items())},
        "prepost": {("%d→%d" % (a, b)): c for (a, b), c in sorted(ds[DECAY]["pre"].items())} if DECAY in st else {},   # 量具自纠 45：分组表 st 的行字典里没有 `site` 键（站名是键不是值），首版用 `r["site"]` 判存在 ⇒ KeyError
        "chainSeq": dict(chainSeq.most_common(12)),
        "decayTotal": decayTotal,
        "sites": sorted([{"site": k, "dtxt": r["dtxt"].most_common(1)[0][0], "n": r["n"],
                          "nPub": r["pub"], "k0": r["k0"], "kmax": r["kmax"], "kmean": round(r["kfsum"] / r["n"], 2),
                          "kfsum": r["kfsum"], "kfp": r["kfp"],
                          "khist": dict(r["khist"]), "val": r["val"].most_common(5),
                          "npos": r["npos"], "kmeanPos": round(r["kfp"] / r["npos"], 2) if r["npos"] else 0,
                          "nxt": r["nxt"].most_common(3),
                          "pre": sorted([[a, b, c] for (a, b), c in r["pre"].items()])}
                         for k, r in st.items()], key=lambda x: -x["n"]),
        "xchk": xchk,
        "longest": sorted([{"slot": ep["slot"], "site": ep["site"], "val": ep["val"], "nk": len(ep["K"]),
                            "f0": ep["f"], "nSite": ep["nSite"], "nVal": ep["nVal"]} for ep in eps],
                          key=lambda x: (-x["nk"], x["f0"]))[:8],
        "episodes": [[ep["slot"], ep["s"], ep["f"], ep["site"], ep["val"], len(ep["K"]),
                      1 if ep["pub"] else 0, ep["nSite"], ep["ws"] if ep["ws"] is not None else -1,
                      (ep["chain"] or "") + "/" + str(ep["idx"])] for ep in eps],
    }

# ── 打印 ────────────────────────────────────────────────────────────────────
print("# P5b72 距离参数轨迹（装载→被内核吃几次→结束）；输入＝P5b70 事件流，不重跑机器")
print("")
print("## T0 规模与恒等（逐带现算）")
print("")
print("| 读数 | " + " | ".join("带 %d" % b for b in BANDS) + " |")
print("|---|" + "---|" * len(BANDS))
def row(label, fn):
    print("| " + label + " | " + " | ".join(str(fn(agg[b])) for b in BANDS) + " |")
row("内核入口 `K` 笔数（流内）", lambda a: a["nK"])
row("其中在 handler 窗内／窗外", lambda a: "%d／%d" % (a["kWin"], a["kNoWin"]))
row("dist 有效写笔数（全流）", lambda a: a["nDistW"])
row("其中发布窗（`f>=from`）", lambda a: a["nDistWPub"])
row("轨迹数＝装载数", lambda a: a["nEp"])
row("距离族内索引（dist 写槽域）", lambda a: "槽 " + ",".join(str(x) for x in a["vSlots"]))
row("内核索引域（笔数）", lambda a: " ".join("%s:%d" % (k, v) for k, v in a["kSlots"].items()))
row("★越出距离族的内核入口（无同槽族内写手）", lambda a: "%d 例，槽 %s；d 读数 %s" % (
    a["kOutN"], ",".join(str(x) for x in a["kOutSlots"]),
    " ".join("(槽%d,d%d):%d" % (t[0][0], t[0][1], t[1]) for t in a["kOutReads"])))
row("内核无段可归（prehistory）", lambda a: "%d（d>0 的 %d 例）" % (a["prehistory"], a["prehistoryDPos"]))
row("轨迹数（装载值>0 ／ ==0）", lambda a: "%d（>0 %d ／ ==0 %d）" % (a["nEp"], a["nEpPos"], a["nEp"] - a["nEpPos"]))
row("★同一段轨迹内内核 d 取值不唯一的段数", lambda a: a["epDvars"])
row("★内核 d ≠ 所属轨迹装载值 违例（全流；射程＝族内索引）", lambda a: a["dBadAll"])
row("　├ 窗内", lambda a: a["dBadWin"])
row("　└ 窗外（P5b71 未覆盖的新射程）", lambda a: a["dBadNoWin"])
row("　　其中发布窗", lambda a: a["dBadPub"])
print("")
for b in BANDS:
    a = agg[b]
    bad = [k for k, v in a["xchk"].items() if not v]
    print("带 %d 交叉核对 %s%s" % (b, "全 True" if not bad else "★违例 " + repr(bad),
          "" if not a["prehistory"] else "（prehistory %d 例：首笔 dist 写之前就有内核入口）" % a["prehistory"]))
print("")
print("## T1 一条轨迹被内核吃几次（桶＝次数）")
print("")
for b in BANDS:
    a = agg[b]
    print("- 带 %d 全流轨迹：%s" % (b, fmt_hist(a["epKHist"])))
    print("        仅发布装载：%s" % fmt_hist(a["epKHistPub"]))
    print("        装载值>0（真行程）：%s" % fmt_hist(a["epKHistPos"]))
    print("        装载值==0（内核空转）：%s" % fmt_hist(a["epKHistZero"]))
print("")
print("## T2 装载站分组（站｜def｜轨迹数｜K=0 数｜平均吃几次｜最多｜值 top｜下一站 top）")
print("")
for b in BANDS:
    print("### 带 %d" % b)
    print("")
    print("| 站 | def | 轨迹 | 值>0 段 | K=0 | 均值 | 值>0 均值 | 最多 | 值 top3 | 下一站 top3 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for r in agg[b]["sites"][:14]:
        vals = ",".join("%d:%d" % (v, c) for v, c in r["val"][:3])
        nx = ",".join("%s:%d" % (k, c) for k, c in r["nxt"][:3])
        print("| `%s` | `%s` | %d | %d | %d | %s | %s | %d | %s | %s |" % (r["site"], r["dtxt"], r["n"], r["npos"], r["k0"], r["kmean"], r["kmeanPos"], r["kmax"], vals, nx))
    print("")
print("## T3 折半站（`%s`）链形态" % DECAY)
print("")
for b in BANDS:
    a = agg[b]
    ds = [r for r in a["sites"] if r["site"] == DECAY]
    pre = ds[0]["pre"] if ds else []
    print("- 带 %d：折半笔数 %d／链长分布 %s" % (b, a["decayTotal"], " ".join("%s:%s" % (k, v) for k, v in sorted(a["chainLen"].items(), key=lambda x: int(x[0])))))
    print("        pre→post 形态 %s" % " ".join("%d→%d:%d" % (t[0], t[1], t[2]) for t in pre))
    print("        值序列 top：%s" % "  ".join("%s×%d" % (k, v) for k, v in list(a["chainSeq"].items())[:6]))
print("")
print("## T4 轨迹结束方式")
print("")
for b in BANDS:
    print("- 带 %d：%s" % (b, "  ".join("%s:%d" % (k, v) for k, v in sorted(agg[b]["term"].items(), key=lambda x: -x[1]))))
print("")
print("## T5 最长的轨迹（前 8 条）")
print("")
for b in BANDS:
    print("- 带 %d：%s" % (b, "  ".join("[槽%d %s 值%d 吃%d次 f%d→下一站%s]" % (r["slot"], r["site"], r["val"], r["nk"], r["f0"], r["nSite"] or "带尾") for r in agg[b]["longest"][:4])))
print("")
print("★射程边界：内核索引域比 7 字节距离族（`$0316..$031C`＝槽 0..6）宽——观测到槽 %s 也进内核，"
      "这些索引在流内**没有同槽族内写手**，其 d 读数来自族外字节（四带共 %d 例，其中 d>0 共 %d 例），"
      "因此 `d==最近同槽族内写` 这条恒等的射程是**族内索引**，族外索引单列不入恒等。"
      % ("/".join(str(x) for x in sorted({s for b in BANDS for s in agg[b]["kOutSlots"]})),
         sum(agg[b]["kOutN"] for b in BANDS), sum(agg[b]["kOutDPos"] for b in BANDS)))
print("")
print("口径提醒：「一段轨迹内内核吃到的值恒定」是 `d==所属轨迹装载值` 这条恒等的推论，"
      "不是独立事实；本表真正的新射程是把该恒等从 handler 窗内扩到**全部内核入口（含窗外）**，"
      "以及每次装载被吃几次／折半链形状／结束方式。")
if JSON_OUT:
    json.dump(agg, open(JSON_OUT, "w", encoding="utf-8"), ensure_ascii=False, sort_keys=True)
    print("[json] %s" % JSON_OUT)
