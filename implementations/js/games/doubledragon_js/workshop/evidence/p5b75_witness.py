#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b75 证人：C12 路由缺口归属的独立复算（与分析器换一条算法路径，防「证人自己算错照样全绿」）。

分析器＝**同链 R/O 子序列的正向配对**；本件＝**反向配对**＋**`bisect` 写段归属**，
两条路径都不得依赖对方的中间结构（一致与否由 p5b75_channel.py 逐字段对撞）。

判据（每条都有明确射程；报错串打裸标签＋`[带]`）：
  A 流自洽：文件序 `s` 非降序（★不查 sorted() 的非降序＝恒真，P5b74 量具自纠 60）；
    `O`/`R` 帧号沿 `s` 单调不减；`W`/`R`/`O` 子集内 `s` 互不相同（否则段归属歧义）。
  B ★反向配对形状：`pair+orphan==nO`、`pair+unmatchedR==nR`；
    `tailR` 用**独立定义**（链序列最后一笔是 `R`）而不是照抄分析器的 pend 存活；
    每笔未配对 `R` 必须「紧随另一笔同链 R」或「就是流尾」——否则缺口判定形状不自洽。
  C ★bit7 预测器（第二实现）：C12 逐笔「bit7==1 ⇔ 该笔被配对」违例 0；
    C6 对照＝bit7=0 的 C6 扫描读全部被配对、且 C6 未配对 `R` 恒 0。
  D ★缺口段形态（`bisect`）：每笔缺口 `R` 所属写段内 ⇒ 该段 `R` 恰为 `{C6:1, C12:1}`、
    该段 `O` 恰 1 笔且属于 C6、段内 `raw` 全同且 bit7=0、`O.idx == raw & 0x7F`。
  E 静态两条早退支路的值侧对应：`bit7=0 笔数 == wstat.bpl12Taken == wstat.earlyBpl == 缺口`；
    `beq 候选（bit7=1 且 idx7==0x7F）== wstat.beq12Taken == wstat.earlyBeq`（本带全为 0）。
  F ★idx7 两态表：`both+only0+only1 == idx7 键数`；两态明细的 bit7=0 列之和 == C12 缺口。
  G 发表数交叉（16 项，全部用本件自己的反向配对计数）。
  H 直方图恒等：每组分桶计数之和 == 它所统计的样本数。
  I 钉档对账：`P75_PINOUT=1` 只导出不判。
不答：bit7 由谁写入、装载站触发条件、`$03c1,x` 的动态消费、handler 内部行为。
用法: python3 evidence/p5b75_witness.py [runDir=/tmp/p70_run]（P75_BANDS 选带，P75_PINOUT=1 导钉档）"""
import bisect, json, os, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
PINOUT = os.environ.get("P75_PINOUT") == "1"
PINDIR = os.environ.get("P75_PINDIR", EV)
ACT = [int(x) for x in os.environ.get("P75_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P75_BANDS 只能是 0..3 的组合"
fails = []

def chk(cond, msg):
    if not cond:
        fails.append(msg)

def top3(counter):
    """确定性前 3 名，与分析器同规则（P5b72 量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def norm(o):
    return json.loads(json.dumps(o, ensure_ascii=False, sort_keys=True))

def b7(e):
    return (e["raw"] >> 7) & 1

def reverse(seq, sarr):
    """反向配对：pend 保存**最近一笔尚未配对的 O**；`R` 找它，找不到就是未配对。
    返回 dict。nested 用 `bisect` 数「两笔之间还夹着几笔同链事件」，与分析器的下标差不同算法。"""
    pend, pairs, unmatchedR, orphan, slotMis = None, [], 0, 0, 0
    for pos in range(len(seq) - 1, -1, -1):
        e = seq[pos]
        if e["t"] == "O":
            if pend is not None:
                orphan += 1           # 后面没有 R 来吃它
            pend = e
        else:
            if pend is None:
                unmatchedR += 1
            else:
                if pend["slot"] != e["slot"]:
                    slotMis += 1
                between = bisect.bisect_left(sarr, pend["s"]) - bisect.bisect_right(sarr, e["s"])
                pairs.append((e, pend, between))
                pend = None
    if pend is not None:
        orphan += 1
    tailR = 1 if seq and seq[-1]["t"] == "R" else 0     # 独立定义：不依赖 pend
    return {"pair": len(pairs), "pairs": pairs, "unmatchedR": unmatchedR, "gap": unmatchedR - tailR,
            "orphan": orphan, "tailR": tailR, "slotMis": slotMis,
            "nested": sum(1 for r, o, n in pairs if n > 0)}

pins = {}
for bi in ACT:
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8"))
    FROM = P["from"]
    mw, ws = P["meta"]["windows"], P["wstat"]
    W = [e for e in E if e["t"] == "V" and e["fam"] == "i43" and not e.get("rmwRead")]
    CH = {}
    for ch in ("C6", "C12"):
        seq = sorted([e for e in E if e["t"] in ("R", "O") and e["chain"] == ch], key=lambda x: x["s"])
        CH[ch] = {"seq": seq, "sarr": [e["s"] for e in seq],
                  "R": [e for e in seq if e["t"] == "R"], "O": [e for e in seq if e["t"] == "O"]}
        CH[ch]["m"] = reverse(CH[ch]["seq"], CH[ch]["sarr"])
    C12, C6 = CH["C12"], CH["C6"]
    # ── A 流自洽 ──
    chk(all(E[i]["s"] <= E[i + 1]["s"] for i in range(len(E) - 1)), "A.文件序 s 倒退[%d]" % bi)
    sub = [e["s"] for e in sorted(W + C6["seq"] + C12["seq"], key=lambda x: x["s"])]
    chk(len(set(sub)) == len(sub), "A.W/R/O 子集内有同 tick（段归属会歧义）[%d]" % bi)
    for ch in ("C6", "C12"):
        for tag in ("R", "O"):
            fs = [e["f"] for e in CH[ch][tag]]
            chk(all(fs[i] <= fs[i + 1] for i in range(len(fs) - 1)), "A.%s.%s 帧号沿 s 倒退[%d]" % (ch, tag, bi))
    # ── B 反向配对形状 ──
    for ch in ("C6", "C12"):
        m, seq = CH[ch]["m"], CH[ch]["seq"]
        chk(m["pair"] + m["orphan"] == len(CH[ch]["O"]), "B.%s pair+orphan %d != nO %d" % (ch, m["pair"] + m["orphan"], len(CH[ch]["O"])) + "[%d]" % bi)
        chk(m["pair"] + m["unmatchedR"] == len(CH[ch]["R"]), "B.%s pair+unmatchedR %d != nR %d" % (ch, m["pair"] + m["unmatchedR"], len(CH[ch]["R"])) + "[%d]" % bi)
        chk(m["slotMis"] == 0, "B.%s 配对两侧槽号不符 %d[%d]" % (ch, m["slotMis"], bi))
        chk(m["nested"] == 0, "B.%s 配对之间夹同链事件 %d[%d]" % (ch, m["nested"], bi))
        # 每笔未配对 R 只有两种合法下场：后面紧跟另一笔同链 R（被它顶掉＝缺口），或它就是流尾。
        pairedHere = set(r["s"] for r, o, n in m["pairs"])
        posOf = dict((e["s"], i) for i, e in enumerate(seq))
        bad = []
        for e in CH[ch]["R"]:
            if e["s"] in pairedHere:
                continue
            q = posOf[e["s"]]
            if q + 1 < len(seq) and seq[q + 1]["t"] != "R":
                bad.append((e["s"], e["slot"]))
        chk(not bad, "B.%s 有 R 后面紧跟 O 却没配上（形状不自洽）%s[%d]" % (ch, bad[:4], bi))
    # ── C ★bit7 预测器（第二实现） ──
    pairedS = set(r["s"] for r, o, n in C12["m"]["pairs"])
    pv = sum(1 for e in C12["R"] if (b7(e) == 1) != (e["s"] in pairedS))
    chk(pv == 0, "C.★C12 逐笔预测「bit7==1 ⇔ 被配对」违例 %d[%d]" % (pv, bi))
    chk(C6["m"]["gap"] == 0, "C.★对照链 C6 未配对 R %d != 0[%d]" % (C6["m"]["gap"], bi))
    c6b0 = [e for e in C6["R"] if not b7(e)]
    pairedS6 = set(r["s"] for r, o, n in C6["m"]["pairs"])      # 循环外建集合（写在条件里＝每笔重算一遍）
    chk(all(e["s"] in pairedS6 for e in c6b0),
        "C.C6 有 bit7=0 的扫描读没被配对（对照链不看 bit7）[%d]" % bi)
    # ── D ★缺口段形态（bisect） ──
    tb = defaultdict(list)
    for e in W:
        tb[e["slot"]].append(e)
    for sl in tb:
        tb[sl].sort(key=lambda x: x["s"])
    sst = dict((sl, [x["s"] for x in tb[sl]]) for sl in tb)

    def segof(e):
        if e["slot"] not in tb:
            return None
        i = bisect.bisect_left(sst[e["slot"]], e["s"]) - 1
        return None if i < 0 else (e["slot"], i)
    segR, segO = defaultdict(list), defaultdict(list)
    for ch in ("C6", "C12"):
        for e in CH[ch]["seq"]:
            k = segof(e)
            chk(k is not None, "D.%s 有事件无段可归[%d]" % (ch, bi))
            if k is not None:
                (segR if e["t"] == "R" else segO)[k].append(e)
    gapR = [e for e in C12["R"] if e["s"] not in pairedS and not (C12["m"]["tailR"] and e is C12["seq"][-1])]
    chk(len(gapR) == C12["m"]["gap"], "D.缺口样本 %d != 反向配对缺口 %d[%d]" % (len(gapR), C12["m"]["gap"], bi))
    formOK = rawSame = oIsC6 = idxEq = 0
    segForm, segSite = Counter(), Counter()
    for e in gapR:
        k = segof(e)
        rs, os_ = segR.get(k, []), segO.get(k, [])
        cc = Counter(x["chain"] for x in rs)
        segForm["%s|%s|%d" % (cc.get("C6", 0), cc.get("C12", 0), len(os_))] += 1
        if cc.get("C6", 0) == 1 and cc.get("C12", 0) == 1 and len(os_) == 1:
            formOK += 1
            if os_ and os_[0]["chain"] == "C6":
                oIsC6 += 1
        if len(set(x["raw"] for x in rs)) == 1 and not b7(e):
            rawSame += 1
        if os_ and os_[0]["idx"] == (e["raw"] & 0x7F):
            idxEq += 1
        segSite[tb[e["slot"]][k[1]]["site"]] += 1
    chk(formOK == len(gapR), "D.缺口段形态不合格 %d/%d[%d]" % (formOK, len(gapR), bi))
    chk(rawSame == len(gapR), "D.缺口段内 raw 不全同或 bit7 非 0：%d/%d[%d]" % (rawSame, len(gapR), bi))
    chk(oIsC6 == len(gapR), "D.缺口段里那笔 O 不是 C6：%d/%d[%d]" % (oIsC6, len(gapR), bi))
    chk(idxEq == len(gapR), "D.缺口段 O.idx != raw&0x7F：%d/%d[%d]" % (idxEq, len(gapR), bi))
    # ── E 分支层对应 ──
    b0 = [e for e in C12["R"] if not b7(e)]
    b1 = [e for e in C12["R"] if b7(e)]
    beq = [e for e in C12["R"] if b7(e) and (e["raw"] & 0x7F) == 0x7F]
    chk(len(b0) == ws["bpl12Taken"] == ws["earlyBpl"] == C12["m"]["gap"],
        "E.C12 bit7=0 %d / bpl12Taken %d / earlyBpl %d / 缺口 %d 不全等[%d]"
        % (len(b0), ws["bpl12Taken"], ws["earlyBpl"], C12["m"]["gap"], bi))
    chk(len(beq) == ws["beq12Taken"] == ws["earlyBeq"], "E.beq 候选 %d != beq12Taken/earlyBeq[%d]" % (len(beq), bi))
    # ── F idx7 两态表 ──
    per = defaultdict(lambda: [0, 0])
    for e in C12["R"]:
        per[e["raw"] & 0x7F][b7(e)] += 1
    both = sorted([ix for ix, v in per.items() if v[0] and v[1]])
    only0 = sorted([ix for ix, v in per.items() if v[0] and not v[1]])
    only1 = sorted([ix for ix, v in per.items() if v[1] and not v[0]])
    chk(len(both) + len(only0) + len(only1) == len(per), "F.两态表分组不全 %d+%d+%d != 键数 %d[%d]" % (len(both), len(only0), len(only1), len(per), bi))
    chk(sum(v[0] for v in per.values()) == C12["m"]["gap"], "F.idx7 表 bit7=0 列之和 %d != 缺口 %d[%d]" % (sum(v[0] for v in per.values()), C12["m"]["gap"], bi))
    chk(sum(v[1] for v in per.values()) == C12["m"]["pair"], "F.idx7 表 bit7=1 列之和 %d != 路由 %d[%d]" % (sum(v[1] for v in per.values()), C12["m"]["pair"], bi))
    # ── G 发表数交叉（用本件自己的计数） ──
    rows = [("C12 R == jsr12", len(C12["R"]), ws["jsr12"]), ("C12 R == rts12", len(C12["R"]), ws["rts12"]),
            ("C12 R == head12", len(C12["R"]), ws["head12"]), ("C12 R == post12", len(C12["R"]), ws["post12"]),
            ("C12 路由 == close12ok", C12["m"]["pair"], ws["close12ok"]),
            ("C12 路由 == meta.windows.c12", C12["m"]["pair"], mw["c12"]),
            ("C12 路由+缺口 == C12 R", C12["m"]["pair"] + C12["m"]["gap"], len(C12["R"])),
            ("C12 孤儿 O == 0", C12["m"]["orphan"], 0), ("C12 流尾 R == 0", C12["m"]["tailR"], 0),
            ("C6 R == close6", len(C6["R"]), ws["close6"]), ("C6 路由 == meta.windows.c6", C6["m"]["pair"], mw["c6"]),
            ("C6 孤儿 O == 0", C6["m"]["orphan"], 0), ("C6 流尾 R == 0", C6["m"]["tailR"], 0),
            ("两链路由之和 == meta.windows.total", C12["m"]["pair"] + C6["m"]["pair"], mw["total"]),
            ("O.idx 带 bit7 恒 0", sum(1 for e in C12["O"] + C6["O"] if e["idx"] & 0x80), 0),
            ("O 总笔数 == R 总数 − 缺口", len(C12["O"]) + len(C6["O"]), len(C12["R"]) + len(C6["R"]) - C12["m"]["gap"] - C6["m"]["gap"])]
    for n, a, bb in rows:
        chk(a == bb, "G.%s 证人=%s 发表=%s[%d]" % (n, a, bb, bi))
    # ── H 直方图恒等 ──
    gapSlot = Counter(str(e["slot"]) for e in gapR)
    gapRaw = Counter("0x%02x" % e["raw"] for e in gapR)
    ps12 = Counter(str(r["slot"]) for r, o, n in C12["m"]["pairs"])
    ps6 = Counter(str(r["slot"]) for r, o, n in C6["m"]["pairs"])
    fpair = Counter(str(o["f"] - r["f"]) for r, o, n in C12["m"]["pairs"])
    chk(sum(gapSlot.values()) == len(gapR), "H.gapSlot 分桶和 != 缺口数[%d]" % bi)
    chk(sum(gapRaw.values()) == len(gapR), "H.gapRaw 分桶和 != 缺口数[%d]" % bi)
    chk(sum(ps12.values()) == C12["m"]["pair"], "H.pairSlot12 分桶和 != 路由数[%d]" % bi)
    chk(sum(ps6.values()) == C6["m"]["pair"], "H.pairSlot6 分桶和 != 路由数[%d]" % bi)
    chk(sum(fpair.values()) == C12["m"]["pair"], "H.framePair 分桶和 != 路由数[%d]" % bi)
    chk(sum(segForm.values()) == len(gapR), "H.缺口段形态分桶和 != 缺口数[%d]" % bi)
    pins[bi] = {"band": bi, "from": FROM,
                "abs": {"nR12": len(C12["R"]), "nO12": len(C12["O"]), "pair12": C12["m"]["pair"], "gap12": C12["m"]["gap"],
                        "orphanO12": C12["m"]["orphan"], "tailR12": C12["m"]["tailR"], "slotMis12": C12["m"]["slotMis"],
                        "nested12": C12["m"]["nested"], "predViol12": pv,
                        "nR12bit7_0": len(b0), "nR12bit7_1": len(b1), "beqCand": len(beq),
                        "nR6": len(C6["R"]), "nO6": len(C6["O"]), "pair6": C6["m"]["pair"], "gap6": C6["m"]["gap"],
                        "orphanO6": C6["m"]["orphan"], "tailR6": C6["m"]["tailR"], "slotMis6": C6["m"]["slotMis"],
                        "nested6": C6["m"]["nested"], "nR6bit7_0routed": sum(1 for e in c6b0 if e["s"] in pairedS6),
                        "idx7Both": len(both), "idx7Only0": len(only0), "idx7Only1": len(only1),
                        "gapSegN": len(gapR), "gapSegFormOK": formOK, "gapSegRawSame": rawSame, "gapSegOisC6": oIsC6},
                "hists": {"gapSlot": sorted(gapSlot.items()), "gapRaw": sorted(gapRaw.items()),
                          "pairSlot12": sorted(ps12.items()), "pairSlot6": sorted(ps6.items())},
                "idx7Table": sorted([[ix, v[0], v[1]] for ix, v in per.items()]),
                "bothIdx7": list(both), "only0Idx7": list(only0),
                "framePair": sorted(fpair.items()),
                "gapSegForm": sorted(segForm.items()), "gapSegSiteTop3": top3(segSite),
                # 证人独有读数（分析器不做段归属 ⇒ 不参与两通道一致性判定）：缺口段的装载站分布。
                # 只有分布，没有语义——装载站归属与 bit7 的写手属下一批。
                "gapSegSiteAll": sorted(segSite.items(), key=lambda kv: (-kv[1], kv[0]))}

    if not PINOUT:
        ab = pins[bi]["abs"]
        print("  band %d 反向配对：C12 读 %d／路由 %d／缺口 %d／预测违例 %d；C6 读 %d／路由 %d／缺口 %d；"
              "缺口段形态合格 %d/%d；idx7 两态 %d 个"
              % (bi, ab["nR12"], ab["pair12"], ab["gap12"], ab["predViol12"], ab["nR6"], ab["pair6"], ab["gap6"],
                 ab["gapSegFormOK"], ab["gapSegN"], ab["idx7Both"]))

if PINOUT:
    if not os.path.isdir(PINDIR):
        os.makedirs(PINDIR)
    for bi in ACT:
        json.dump(norm(pins[bi]), open(os.path.join(PINDIR, "p5b75_pin_band%d.json" % bi), "w", encoding="utf-8"),
                  ensure_ascii=False, indent=1)
    print("P75_PINOUT=1：已导出 %d 份钉档 → %s" % (len(ACT), PINDIR))
else:
    tags = sorted(set(f.split(".")[0].split(" ")[0] for f in fails))
    for f in fails:
        print("  FAIL " + f)
    print("FAILtags= %s" % tags)
    print("FAIL= %s" % fails)
sys.exit(1 if fails else 0)
