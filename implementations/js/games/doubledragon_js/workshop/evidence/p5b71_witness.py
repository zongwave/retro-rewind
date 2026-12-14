#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b71 证人：从 b*.jsonl 事件流独立复算 handler 生命周期读数（不 import 分析器、不信标签）。

判据（每条报错串以裸标签＋`[带]` 开头，供电池按 `[` 前缀机械归因；标签不带★）
  A  事件流自洽：非 X 事件的 s 全局唯一；类型合法；`win` 旗标恒等于「f≥from」现算；
     `ws` 与 `chain` 同生同灭；O 笔数＝X 笔数；T 笔数＝p5b70 kernel.tail9。
  B  括号栈重放：每条 X 必须弹回同 chain 同 idx 同槽的开括号（失配＝0）；X 落空＝0；
     流尾栈深＝0＝wstat.unclosedAtEnd＝meta.windows.unclosedAtEnd；span 现算＝X.f−O.f＝X.span；
     逐链 spanMax＝钉；跨发布窗开口（O 与 X 的 win 不同）＝0＝wstat.straddle。
  C  归窗包含性：`ws` 悬空＝0；ws＜事件 s；O.f ≤ 事件 f ≤ X.f；每窗内核入口 ≤1。
  D  跨批计数恒等（vs p5b70 发表数）：windows.total／kernel.win／writes.inWindow／kernel.tail9。
  E  消费重放：pending 机制独立重放（新写抢先＝O、内核吃 dist／d>0 时吃 ang＝K、
     R 事件 raw==post 才吃 i43＝R、收尾未消费＝PENDING）⇒ consumedTot 逐键相等且合计＝writes.valid；
     换人三桶（同窗／跨窗／旧写无窗）合计＝consumedTot 的 `|O` 合计。
  F  内核 d 恒等：每个窗内内核入口的 d＝同槽最近一笔 dist 有效写的 post（违例必须 0）；
     d 来源五类（self/sameH/otherH/outside/none）合计＝窗内内核入口数，none＝0。
  G  handler 分组恒等：Σ 组窗数＝windows.total；Σ 组含内核窗＝窗内内核入口；组键集合＝钉；
     逐组 (窗数,含内核窗,内核窗 d>0,装 dist 窗,装 ang 窗,五类来源) ＝钉表。
  H  装载站多重集：逐组逐族「站→笔数」＝钉表；逐组消费去向合计＝按归窗现算的消费分布（用证人
     自己的重放类别，不用工具标签）。
  I  钉档对账：逐带绝对读数＋每窗分布（内核／三族写作次数分布）与 evidence/p5b71_pin_band{N}.json
     逐字段相等（P71_PINOUT＝1 时只导出不判）。

纪律：全部读数从事件流现算；p5b70 发表数只从 runDir 的 b{N}.json 读；
钉档只在 P71_PINOUT=1 时导出，缺省档必须能对上入库钉档。
用法: python3 evidence/p5b71_witness.py [runDir=/tmp/p70_run]（P71_BANDS 选带，P71_PINOUT=1 导钉档）"""
import json, os, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
PINOUT = os.environ.get("P71_PINOUT") == "1"
ACT = [int(x) for x in os.environ.get("P71_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P71_BANDS 只能是 0..3 的组合"
FAMS = ("i43", "ang", "dist")
SRCK = ("self", "sameH", "otherH", "outside", "none")
fails = []; notes = []
def chk(cond, msg):
    if not cond: fails.append(msg)

ORD = {"X":0,"O":1,"V":2,"K":3,"R":4,"T":5}
pins = {}
for bi in ACT:
    with open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8") as f: P = json.load(f)
    with open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8") as f:
        E = [json.loads(x) for x in f if x.strip()]
    E.sort(key=lambda e: (e["s"], ORD[e["t"]]))
    FROM = int(P["from"])
    # ── A：流自洽 ───────────────────────────────────────────────────────────────
    uniq = {}
    dup = 0
    for e in E:
        if e["t"] not in ORD: chk(False, "A[%d] 出现未知事件类型 %s" % (bi, e["t"]))
        if e["t"] == "X": continue
        if e["s"] in uniq: dup += 1
        uniq[e["s"]] = e
    chk(dup == 0, "A[%d] 非 X 事件的 s 重复 %d 处" % (bi, dup))
    flagBad = sum(1 for e in E if int(e.get("win", 0)) != (1 if int(e["f"]) >= FROM else 0))
    chk(flagBad == 0, "A[%d] win 旗标与 f≥from 现算不符 %d 笔" % (bi, flagBad))
    wsChainBad = 0; badKind = 0
    for e in E:
        if e["t"] in ("V", "K"):
            if (e.get("ws") is not None) != bool(e.get("chain")): wsChainBad += 1
        if e["t"] in ("K", "T") and e.get("kind") not in ("kernel", "tail9"): badKind += 1
    chk(wsChainBad == 0, "A[%d] ws 与 chain 不同生同灭 %d 笔" % (bi, wsChainBad))
    chk(badKind == 0, "A[%d] K/T 的 kind 非法 %d 笔" % (bi, badKind))
    nO = sum(1 for e in E if e["t"] == "O"); nX = sum(1 for e in E if e["t"] == "X")
    nT9 = sum(1 for e in E if e["t"] == "T")
    chk(nO == nX, "A[%d] 开闭括号笔数不等 O=%d X=%d" % (bi, nO, nX))
    chk(nT9 == P["kernel"]["tail9"], "A[%d] T 笔数 %d ≠ p5b70 kernel.tail9 %d" % (bi, nT9, P["kernel"]["tail9"]))
    # ── E：pending 独立重放（先算，G/H 用证人自己的类别）───────────────────────────
    pend = {}; clsOf = {}
    for e in E:
        t = e["t"]
        if t == "V" and not e.get("rmwRead"):
            key = (e["fam"], e["slot"]); p = pend.get(key)
            if p is not None: clsOf[p["s"]] = p["c"] or "O"      # 被新写抢先＝O
            pend[key] = {"fam": e["fam"], "c": None, "s": e["s"], "post": e["post"]}
        elif t == "K" and e["kind"] == "kernel":
            p = pend.get(("dist", e["slot"]))
            if p is not None and p["c"] is None: p["c"] = "K"
            if e["d"] > 0:
                p = pend.get(("ang", e["slot"]))
                if p is not None and p["c"] is None: p["c"] = "K"
        elif t == "R":
            p = pend.get(("i43", e["slot"]))
            if p is not None and p["c"] is None and e["raw"] == p["post"]: p["c"] = "R"
    for p in pend.values(): clsOf[p["s"]] = p["c"] or "PENDING"   # 收尾：已消费取类别，否则 PENDING
    tally2 = Counter()
    for e in E:
        if e["t"] == "V" and not e.get("rmwRead"):
            tally2[e["fam"] + "|" + clsOf.get(e["s"], "PENDING")] += 1
    pub = P["writes"]["consumedTot"]
    diff = {k: (tally2.get(k, 0), pub.get(k, 0)) for k in set(tally2) | set(pub) if tally2.get(k, 0) != pub.get(k, 0)}
    chk(not diff, "E[%d] 消费重放与发表 consumedTot 不符 %s" % (bi, diff))
    chk(sum(tally2.values()) == P["writes"]["valid"],
        "E[%d] 重放合计 %d ≠ writes.valid %d" % (bi, sum(tally2.values()), P["writes"]["valid"]))
    # 工具标签 vs 证人重放类别（逐笔）
    lblBad = sum(1 for e in E if e["t"] == "V" and not e.get("rmwRead")
                 and (e.get("consumed") or "PENDING") != clsOf.get(e["s"], "PENDING"))
    chk(lblBad == 0, "E[%d] consumed 标签与证人重放类别不符 %d 笔" % (bi, lblBad))
    # ── B：括号栈重放 ＋ C：归窗包含性 ─────────────────────────────────────────────
    W = {}; stack = []; keyBad = 0; orphanX = 0; spanBad = 0; straddle = 0
    spanMax = {"C6": 0, "C12": 0}
    for e in E:
        t = e["t"]
        if t == "O":
            W[e["s"]] = {"f": e["f"], "chain": e["chain"], "idx": e["idx"], "slot": e["slot"],
                         "handler": e.get("handler"), "win": e.get("win"),
                         "cf": None, "V": [], "K": [], "src": None, "srcSite": None}
            stack.append(e["s"])
        elif t == "X":
            if not stack: orphanX += 1; continue
            w = W[stack.pop()]
            if (w["chain"], w["idx"], w["slot"]) != (e["chain"], e["idx"], e["slot"]): keyBad += 1
            sp = int(e["f"]) - int(w["f"])
            if sp != e.get("span"): spanBad += 1
            w["cf"] = e["f"]
            if w["chain"] in spanMax: spanMax[w["chain"]] = max(spanMax[w["chain"]], sp)
            if w["win"] != e.get("win"): straddle += 1
        else:
            wsx = e.get("ws")
            if t in ("V", "K", "T") and wsx is not None:
                w = W.get(wsx)
                if w is None: chk(False, "C[%d] %s 的 ws=%s 找不到开括号" % (bi, t, wsx)); continue
                if e["s"] <= wsx: chk(False, "C[%d] %s 的事件序 s=%s ≤ ws=%s" % (bi, t, e["s"], wsx))
                if t == "V" and not e.get("rmwRead"): w["V"].append(e)
                elif t == "K" and e["kind"] == "kernel": w["K"].append(e)
    chk(keyBad == 0, "B[%d] X 弹回的链/idx/槽失配 %d 笔" % (bi, keyBad))
    chk(orphanX == 0, "B[%d] 无开括号可弹的 X %d 笔" % (bi, orphanX))
    chk(len(stack) == 0, "B[%d] 流尾未闭合 %d" % (bi, len(stack)))
    chk(len(stack) == P["wstat"]["unclosedAtEnd"] == P["meta"]["windows"]["unclosedAtEnd"],
        "B[%d] 流尾栈深与发表 unclosedAtEnd 不符 %d/%s/%s"
        % (bi, len(stack), P["wstat"]["unclosedAtEnd"], P["meta"]["windows"]["unclosedAtEnd"]))
    chk(spanBad == 0, "B[%d] span 现算与事件 span 不符 %d 窗" % (bi, spanBad))
    chk(spanMax["C6"] == P["meta"]["windows"]["spanMax6"],
        "B[%d] C6 spanMax 现算 %d ≠ 发表 %d" % (bi, spanMax["C6"], P["meta"]["windows"]["spanMax6"]))
    chk(spanMax["C12"] == P["meta"]["windows"]["spanMax12"],
        "B[%d] C12 spanMax 现算 %d ≠ 发表 %d" % (bi, spanMax["C12"], P["meta"]["windows"]["spanMax12"]))
    chk(straddle == 0, "B[%d] 跨发布窗开口 %d 窗（发表 wstat.straddle=%d）" % (bi, straddle, P["wstat"]["straddle"]))
    # 包含性复查（量具自纠 35：事件在循环里出现时闭括号还没到，cf 未知 ⇒ 当时查等于没查）
    outFrame = 0
    for w in W.values():
        for e in w["V"] + w["K"]:
            hi = int(w["cf"]) if w["cf"] is not None else 10 ** 9
            if not (int(w["f"]) <= int(e["f"]) <= hi): outFrame += 1
    chk(outFrame == 0, "C[%d] 有 %d 笔归窗事件的帧落在所属窗之外" % (bi, outFrame))
    multiK = sum(1 for w in W.values() if len(w["K"]) > 1)
    chk(multiK == 0, "C[%d] 有 %d 个窗的内核入口 >1" % (bi, multiK))
    # ── F：内核 d 恒等＋来源五类 ──────────────────────────────────────────────────
    lastD = {}; ksrc = Counter(); dBad = []; noneSrc = 0; Kwin = 0
    for e in E:
        if e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead"):
            lastD[e["slot"]] = e; continue
        if e["t"] != "K" or e["kind"] != "kernel" or e.get("ws") is None: continue
        w = W.get(e["ws"])
        if w is None: continue
        Kwin += 1
        p = lastD.get(e["slot"])
        if p is None: src = "none"; noneSrc += 1
        elif p.get("ws") == e["ws"]: src = "self"      # 量具自纠 34：W 表不带 ws 键，误用 w.get("ws") 恒 None
        elif p.get("ws") is None: src = "outside"
        else:
            pw = W.get(p["ws"])
            src = "sameH" if (pw is not None and (pw["chain"], pw["idx"], pw["handler"])
                              == (w["chain"], w["idx"], w["handler"])) else "otherH"
        ksrc[src] += 1
        w["src"] = src; w["srcSite"] = p["site"] if p is not None else None
        if p is not None and p["post"] != e["d"]:
            dBad.append({"f": e["f"], "slot": e["slot"], "kernelD": e["d"], "prevPost": p["post"],
                         "site": p["site"], "chain": w["chain"], "idx": w["idx"], "handler": w["handler"]})
    chk(not dBad, "F[%d] 内核 d ≠ 同槽最近 dist 写 post，共 %d 例，首例 %s" % (bi, len(dBad), dBad[:1]))
    chk(noneSrc == 0, "F[%d] 有 %d 个内核窗查不到 dist 来源" % (bi, noneSrc))
    chk(sum(ksrc.values()) == Kwin, "F[%d] 五类来源合计 %d ≠ 窗内内核入口 %d" % (bi, sum(ksrc.values()), Kwin))
    # ── D：跨批计数恒等 ───────────────────────────────────────────────────────────
    chk(len(W) == P["meta"]["windows"]["total"],
        "D[%d] 窗数 %d ≠ p5b70 meta.windows.total %d" % (bi, len(W), P["meta"]["windows"]["total"]))
    chk(Kwin == P["kernel"]["win"], "D[%d] 窗内内核 %d ≠ p5b70 kernel.win %d" % (bi, Kwin, P["kernel"]["win"]))
    Vin = sum(len(w["V"]) for w in W.values())
    VinPub = sum(1 for w in W.values() for e in w["V"] if int(e.get("win", 0)))
    chk(VinPub == P["writes"]["inWindow"],
        "D[%d] 窗内写作（发布窗）%d ≠ p5b70 writes.inWindow %d" % (bi, VinPub, P["writes"]["inWindow"]))
    # ── 换人三桶 ──────────────────────────────────────────────────────────────────
    lastW = {}; osplit = Counter()
    for e in E:
        if e["t"] != "V" or e.get("rmwRead"): continue
        key = (e["fam"], e["slot"]); p = lastW.get(key)
        if p is not None and (p.get("consumed") or "PENDING") == "O":
            kind = "旧写无窗" if p.get("ws") is None else (
                "同窗" if (e.get("ws") is not None and p["ws"] == e["ws"]) else "跨窗")
            osplit[e["fam"] + "|" + kind] += 1
        lastW[key] = e
    refO = sum(v for k, v in pub.items() if k.endswith("|O"))
    chk(sum(osplit.values()) == refO, "E[%d] 换人三桶合计 %d ≠ consumedTot 的 |O 合计 %d"
        % (bi, sum(osplit.values()), refO))
    # ── G/H：handler 分组表 ───────────────────────────────────────────────────────
    Hg = defaultdict(lambda: {"win":0,"winK":0,"winKpos":0,"ldD":0,"ldA":0,
                              "src":Counter(),"site":{f:Counter() for f in FAMS},
                              "cons":{f:Counter() for f in FAMS}})
    winCons = {f:Counter() for f in FAMS}
    for wsx, w in W.items():
        S = Hg[(w["chain"], w["idx"], w["handler"])]
        S["win"] += 1
        for e in w["K"]:
            S["winK"] += 1
            if e["d"] > 0: S["winKpos"] += 1
            S["src"][w["src"]] += 1
        for e in w["V"]:
            f = e["fam"]
            S["site"][f][e["site"]] += 1
            c = clsOf.get(e["s"], "PENDING")
            S["cons"][f][c] += 1
            winCons[f][c] += 1
        if any(e["fam"] == "dist" for e in w["V"]): S["ldD"] += 1
        if any(e["fam"] == "ang" for e in w["V"]): S["ldA"] += 1
    chk(sum(S["win"] for S in Hg.values()) == len(W),
        "G[%d] Σ 组窗数 %d ≠ 窗数 %d" % (bi, sum(S["win"] for S in Hg.values()), len(W)))
    chk(sum(S["winK"] for S in Hg.values()) == Kwin,
        "G[%d] Σ 组含内核窗 %d ≠ 窗内内核 %d" % (bi, sum(S["winK"] for S in Hg.values()), Kwin))
    for f in FAMS:
        tot = Counter()
        for S in Hg.values(): tot.update(S["cons"][f])
        chk(tot == winCons[f], "H[%d] %s 组级消费分布 Σ ≠ 按归窗现算 %s" % (bi, f, dict(winCons[f])))
    chk(sum(sum(S["cons"][f].values()) for S in Hg.values() for f in FAMS) == Vin,
        "H[%d] Σ 组级消费笔数 %d ≠ 窗内写作 %d"
        % (bi, sum(sum(S["cons"][f].values()) for S in Hg.values() for f in FAMS), Vin))
    # 每窗分布
    kPerWin = dict(sorted(Counter(len(w["K"]) for w in W.values()).items()))
    vPerWin = {}
    for f in FAMS:
        vPerWin[f] = dict(sorted(Counter(sum(1 for e in w["V"] if e["fam"] == f) for w in W.values()).items()))
    absRow = {"band": bi, "tape": P["tape"], "from": FROM, "windows": len(W), "O": nO, "X": nX, "T9": nT9,
              "winWithV": sum(1 for w in W.values() if w["V"]),
              "winWithK": sum(1 for w in W.values() if w["K"]),
              "winQuiet": sum(1 for w in W.values() if not w["V"] and not w["K"]),
              "Vwin": Vin, "VwinPub": VinPub, "Kwin": Kwin,
              "KwinPub": sum(1 for w in W.values() for e in w["K"] if int(e.get("win", 0))),
              "dupI43": sum(v for k, v in vPerWin["i43"].items() if k > 1),
              "dupAng": sum(v for k, v in vPerWin["ang"].items() if k > 1),
              "dupDist": sum(v for k, v in vPerWin["dist"].items() if k > 1),
              "multiK": multiK, "groups": len(Hg),
              "groupsK": sum(1 for S in Hg.values() if S["winK"]),
              "ksrc": {k: ksrc.get(k, 0) for k in SRCK},
              "osplit": dict(sorted(osplit.items()))}
    handRow = sorted([[c, i, h, S["win"], S["winK"], S["winKpos"], S["ldD"], S["ldA"],
                       [S["src"].get(k, 0) for k in SRCK],
                       sorted(S["site"]["dist"].items()), sorted(S["site"]["ang"].items()),
                       sorted(S["site"]["i43"].items()),
                       {f: dict(sorted(S["cons"][f].items())) for f in FAMS}]
                      for (c, i, h), S in Hg.items()])
    pin = {"band": bi, "abs": absRow, "kPerWin": kPerWin, "vPerWin": vPerWin, "handlers": handRow}
    notes.append("band %d 现算：窗 %d／含内核窗 %d／窗内写作 %d（发布 %d）／组 %d（含内核尾 %d）"
                 "／内核 d 违例 %d／消费重放 %d 键／三桶 %d｜E 重放＝发表"
                 % (bi, len(W), Kwin, Vin, VinPub, len(Hg), sum(1 for S in Hg.values() if S["winK"]),
                    len(dBad), len(tally2), sum(osplit.values())))
    pins[bi] = pin

# ── I：钉档对账／导出 ──────────────────────────────────────────────────────────
if PINOUT:
    for bi in ACT:
        with open(os.path.join(RUN, "p5b71_pin_band%d.json" % bi), "w", encoding="utf-8") as f:
            json.dump(pins[bi], f, ensure_ascii=False, sort_keys=True)
    print("P71_PINOUT=1：已导出 %d 份钉档 → %s" % (len(ACT), RUN))
else:
    for bi in ACT:
        pf = os.path.join(EV, "p5b71_pin_band%d.json" % bi)
        if not os.path.exists(pf):
            chk(False, "I[%d] 缺入库钉档 %s" % (bi, os.path.basename(pf))); continue
        with open(pf, encoding="utf-8") as f: ref = json.load(f)
        now = json.loads(json.dumps(pins[bi], sort_keys=True))
        for k in ("abs", "kPerWin", "vPerWin"):
            if ref.get(k) != now[k]:
                a = ref.get(k) or {}; b = now.get(k) or {}
                d = {kk: (a.get(kk), b.get(kk)) for kk in set(a) | set(b) if a.get(kk) != b.get(kk)}
                chk(False, "I[%d] %s 钉值漂移 %s" % (bi, k, dict(list(d.items())[:6])))
        ha = {tuple(r[:3]): r for r in ref["handlers"]}
        hb = {tuple(r[:3]): r for r in now["handlers"]}
        chk(sorted(ha) == sorted(hb),
            "I[%d] handler 组键集合漂移 只钉档 %s 只现算 %s"
            % (bi, sorted(set(ha) - set(hb))[:4], sorted(set(hb) - set(ha))[:4]))
        drs = [k for k in hb if k in ha and ha[k] != hb[k]]
        chk(not drs, "I[%d] %d 组 handler 逐字段漂移，首例 %s"
            % (bi, len(drs), [(list(k), ha.get(k), hb.get(k)) for k in drs[:1]]))
print("证人读数（消费重放＝证人自己走一遍 pending 机制，不采信工具标签）；fails=%d" % len(fails))
for n in notes: print("  " + n)
tagc = Counter(m.split("[", 1)[0].split(" ", 1)[0] for m in fails)
print("FAILtags=", dict(tagc))
if fails:
    with open(os.path.join(RUN, "witness_fails.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(fails) + "\n")
print("FAIL=", fails[:20] if fails else "[]")
sys.exit(1 if fails else 0)
