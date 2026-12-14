#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b73 证人：用**线性单遍扫描**独立复算 θ 轨迹与 θ×d 配对的全部读数，并与入库钉档逐字段对账。

与分析器刻意用不同算法（分析器＝按槽排序＋`bisect` 二分定位归属段、事后分组统计；
证人＝把 `V/K` 合成一条按 `s` 升序的事件流，一次扫描推进每槽的「当前段」游标，
θ×d 交叉统计在扫描途中增量累加，不做事后分组）。任何一处实现差异都会表现成字段不符，
而不是两边同时错。判据（标签串一律以判据字母开头，量具自纠 46）：
  A 流自洽：`s` 唯一（`X` 的 `s` 允许与非 X 重合）、事件类型合法、`K.kind` 合法、
    内核入口笔数==发表 `kernel.entries`；
  B 窗位一致：`K.ws` 若非空必须指向一条真实存在且同槽的 `O` 开括号；
    窗内／窗外内核笔数必须等于发表 `kernel.win`／`kernel.noWin`；
  C 切段复算：θ 段数＝ang 有效写笔数；有同槽 ang 写的内核入口不得出现无段可归；
  D ★θ 恒等（射程＝ang 写手槽域）：`K.ang == 所属段的装载值`，窗内／窗外违例都必须为 0；
    同一段内所有 K 的 `ang` 必须唯一；
  E 域边界：无 θ 段可归的索引集合 == 越出 ang 写手域的索引集合；ang 写手槽域 == dist 写手槽域；
    d 侧无段可归的索引集合与 θ 侧相同（对照 P5b72 的 prehistory）；
  F θ 装载站分组恒等：Σ 分组段数 == 段数；分组段数多重集 == ang 写站多重集；
  G ★θ×d 交叉双算法：每 d 段内不同 θ 值数直方图、θ 相邻变化次数直方图、回跳（A→B→A）段数，
    由扫描途中增量累加独立复算（分析器走事后分组），两边必须逐值相等（比对走 I 钉档）；
  H 直方图恒等：Σ θ 段次数桶 == θ 段数；Σ 桶×次数 == 有 θ 段可归的内核笔数；
    Σ(每 θ 段不同 d 值数桶) == 有 K 的 θ 段数；
  I 钉档对账：绝对读数＋槽域＋族外索引读数＋各类直方图＋每站七元组＋最长段逐字段相等
    （`P73_PINOUT=1` 只导出不判）。
报错串打裸标签＋`[带]`，末尾打 `FAILtags=`／`FAIL=`，有失败则 exit 1。
用法: python3 evidence/p5b73_witness.py [runDir=/tmp/p70_run]（P73_BANDS 选带，P73_PINOUT=1 导钉档）"""
import json, os, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
PINOUT = os.environ.get("P73_PINOUT") == "1"
PINDIR = os.environ.get("P73_PINDIR", EV)
ACT = [int(x) for x in os.environ.get("P73_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P73_BANDS 只能是 0..3 的组合"
RANK = {"X": 0, "O": 1, "V": 2, "K": 3, "R": 4, "T": 5}
fails = []

def chk(cond, msg):
    if not cond:
        fails.append(msg)

def kh(n):
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

def top3(counter):
    """确定性前 3 名，与分析器同规则（量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def norm(o):
    """JSON 往返规范化（量具自纠 44）：int 键→str、元组→列表。"""
    return json.loads(json.dumps(o, ensure_ascii=False, default=str))

def okey(e):
    return (e["s"], RANK.get(e["t"], 9))

pins = {}
for bi in ACT:
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8")
         .read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8"))
    FROM = P["from"]
    # ── A 流自洽 ─────────────────────────────────────────────────────────────
    seenS = {}
    for e in E:
        if e["t"] not in ("V", "K", "O", "X", "R", "T"):
            chk(False, "A[%d] 未知事件类型 %s@%s" % (bi, e["t"], e.get("s")))
        if e["t"] == "X":
            continue
        if e["s"] in seenS:
            chk(False, "A[%d] s=%s 重复（%s 与 %s）" % (bi, e["s"], seenS[e["s"]], e["t"]))
        seenS[e["s"]] = e["t"]
    Kern = [e for e in E if e["t"] == "K" and e.get("kind") == "kernel"]
    chk(all(e.get("kind") in ("kernel", "tail9") for e in E if e["t"] == "K"),
        "A[%d] K.kind 有非法值" % bi)
    chk(len(Kern) == P["kernel"]["entries"],
        "A[%d] 内核入口 %d != 发表 kernel.entries=%d" % (bi, len(Kern), P["kernel"]["entries"]))
    angByS = dict((e["s"], e["ang"]) for e in Kern)
    dByS = dict((e["s"], e["d"]) for e in Kern)
    # ── B 窗位一致 ───────────────────────────────────────────────────────────
    oAt = {}
    for e in E:
        if e["t"] == "O":
            oAt[e["s"]] = e
    winK = [e for e in Kern if e.get("ws") is not None]
    for e in winK:
        o = oAt.get(e["ws"])
        if o is None:
            chk(False, "B[%d] K s=%s 的 ws=%s 找不到开括号事件" % (bi, e["s"], e["ws"]))
        elif o["slot"] != e["slot"]:
            chk(False, "B[%d] K s=%s 的窗槽 %s != 内核槽 %s" % (bi, e["s"], o["slot"], e["slot"]))
    kWin = len(winK)
    chk(kWin == P["kernel"]["win"], "B[%d] 窗内内核 %d != 发表 kernel.win=%d" % (bi, kWin, P["kernel"]["win"]))
    chk(len(Kern) - kWin == P["kernel"]["noWin"],
        "B[%d] 窗外内核 %d != 发表 kernel.noWin=%d" % (bi, len(Kern) - kWin, P["kernel"]["noWin"]))
    # ── C/D/E/G 线性单遍扫描 ─────────────────────────────────────────────────
    curA = {}                       # slot -> 当前 θ 段号
    curD = {}                       # slot -> 当前 d 段号
    segs = defaultdict(list)        # slot -> [θ 段]
    dstate = {}                     # (slot, d 段号) -> 增量状态
    preA = []
    preD = []
    badWin = badNoWin = withSegK = nAngW = nDistW = 0
    angValsK = Counter()
    angValsW = Counter()
    aSites = Counter()
    dWSlots = set()          # dist 写手槽域（量具自纠 55：首版误把「有 K 的 d 段槽」当写手域，
                             #   两通道件当场抓出——θ 侧写手域 0..6 对上了 0,2,3 这种残缺集合）
    for e in sorted(E, key=okey):
        t = e["t"]
        if t == "V" and not e.get("rmwRead") and e.get("fam") in ("ang", "dist"):
            sl = e["slot"]
            if e["fam"] == "ang":
                nAngW += 1
                angValsW[e["post"]] += 1
                aSites[e["site"]] += 1
                segs[sl].append({"slot": sl, "i": len(segs[sl]), "s": e["s"], "f": e["f"],
                                 "site": e["site"], "dtxt": e.get("dtxt"), "val": e["post"],
                                 "pub": e["f"] >= FROM, "K": [], "dvals": set(),
                                 "n": 0, "pos": False})
                curA[sl] = len(segs[sl]) - 1
            else:
                nDistW += 1
                dWSlots.add(sl)
                curD[sl] = curD.get(sl, -1) + 1
        elif t == "K" and e.get("kind") == "kernel":
            sl = e["slot"]
            angValsK[e["ang"]] += 1
            ia = curA.get(sl)
            ib = curD.get(sl)
            if ia is None:
                preA.append({"slot": sl, "s": e["s"], "f": e["f"], "ang": e["ang"], "d": e["d"]})
            else:
                withSegK += 1
                sg = segs[sl][ia]
                sg["K"].append(e["s"])
                sg["n"] += 1
                sg["dvals"].add(e["d"])
                if e["d"] > 0:
                    sg["pos"] = True
                if e["ang"] != sg["val"]:
                    if e.get("ws") is None:
                        badNoWin += 1
                    else:
                        badWin += 1
            if ib is None:
                preD.append({"slot": sl, "s": e["s"], "f": e["f"], "ang": e["ang"], "d": e["d"]})
            else:
                key = (sl, ib)
                st = dstate.get(key)
                if st is None:
                    st = dstate[key] = {"set": set(), "prev": None, "prev2": None,
                                        "ch": 0, "bk": 0, "d": e["d"], "f": e["f"], "n": 0}
                st["set"].add(e["ang"])
                st["n"] += 1
                if st["prev"] is not None and e["ang"] != st["prev"]:
                    st["ch"] += 1
                    if st["prev2"] is not None and e["ang"] == st["prev2"]:
                        st["bk"] += 1
                st["prev2"] = st["prev"]
                st["prev"] = e["ang"]
    aSlots = sorted(segs)
    dSlots = sorted(dWSlots)          # 写手域按写事件算，不按有 K 的段算
    allSegs = [sg for sl in aSlots for sg in segs[sl]]
    kOut = [e for e in Kern if e["slot"] not in set(aSlots)]
    chk(len(allSegs) == nAngW, "C[%d] θ 段数 %d != ang 有效写 %d" % (bi, len(allSegs), nAngW))
    chk(len({x["slot"] for x in preA} & set(aSlots)) == 0,
        "C[%d] 有 ang 写手的槽却出现无段可归的内核（%s）" % (bi, sorted({x["slot"] for x in preA} & set(aSlots))))
    chk(badWin == 0 and badNoWin == 0,
        "D[%d] θ 恒等违例 窗内%d 窗外%d" % (bi, badWin, badNoWin))
    uniqBad = [sg for sg in allSegs if len(set(angByS[s] for s in sg["K"])) > 1]
    chk(len(uniqBad) == 0, "D[%d] 同一段 θ 内取值不唯一的段数 %d" % (bi, len(uniqBad)))
    chk(set(x["slot"] for x in preA) == set(e["slot"] for e in kOut),
        "E[%d] 无 θ 段可归的索引集 %s != 越出 ang 写手域的索引集 %s"
        % (bi, sorted({x["slot"] for x in preA}), sorted({e["slot"] for e in kOut})))
    chk(aSlots == dSlots, "E[%d] ang 写手槽域 %s != dist 写手槽域 %s" % (bi, aSlots, dSlots))
    chk(set(x["slot"] for x in preD) == set(x["slot"] for x in preA),
        "E[%d] d 侧无段索引集 %s != θ 侧 %s" % (bi, sorted({x["slot"] for x in preD}), sorted({x["slot"] for x in preA})))
    # ── F 分组恒等 ────────────────────────────────────────────────────────────
    siteSeg = Counter(sg["site"] for sg in allSegs)
    chk(sum(siteSeg.values()) == len(allSegs),
        "F[%d] Σ分组段数 %d != 段数 %d" % (bi, sum(siteSeg.values()), len(allSegs)))
    chk(sorted(siteSeg.items()) == sorted(aSites.items()),
        "F[%d] 分组段数多重集 != ang 写站多重集" % bi)
    # ── G θ×d 交叉（增量）── H 直方图恒等 ─────────────────────────────────────
    hT = Counter(); hTpos = Counter(); revT = Counter(); revTpos = Counter()
    backT = backTpos = 0
    for st in dstate.values():
        uv = len(st["set"])
        hT[uv] += 1
        revT[kh(st["ch"])] += 1
        if st["bk"]:
            backT += 1
        if st["d"] > 0:
            hTpos[uv] += 1
            revTpos[kh(st["ch"])] += 1
            if st["bk"]:
                backTpos += 1
    dperA = Counter(kh(len(sg["dvals"])) for sg in allSegs if sg["n"])
    hAll = Counter(kh(sg["n"]) for sg in allSegs)
    hPub = Counter(kh(sg["n"]) for sg in allSegs if sg["pub"])
    hPos = Counter(); hIdle = Counter()
    for sg in allSegs:
        (hPos if sg["pos"] else hIdle)[kh(sg["n"])] += 1
    chk(sum(hAll.values()) == len(allSegs), "H[%d] Σ次数桶 %d != 段数 %d" % (bi, sum(hAll.values()), len(allSegs)))
    tot = sum((int(k.split("-")[0]) if k != "11+" else 11) * v for k, v in hAll.items())
    chk(tot <= withSegK and (tot == withSegK if not any(k == "11+" for k in hAll) else True),
        "H[%d] Σ桶×次数 %d 与有 θ 段可归的内核笔数 %d 不一致（合并桶只应减少计数）" % (bi, tot, withSegK))
    nWithK = sum(1 for sg in allSegs if sg["n"])
    chk(sum(dperA.values()) == nWithK,
        "H[%d] Σ(每 θ 段不同 d 值数桶) %d != 有 K 的 θ 段数 %d" % (bi, sum(dperA.values()), nWithK))
    # ── 站点行 / 最长段 / (θ,d) 组合 ─────────────────────────────────────────
    bySite = defaultdict(list)
    for sg in allSegs:
        bySite[sg["site"]].append(sg)
    siteRows = []
    for site, lst in sorted(bySite.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        nk = [x["n"] for x in lst]
        nxt = Counter()
        for x in lst:
            later = segs[x["slot"]][x["i"] + 1] if x["i"] + 1 < len(segs[x["slot"]]) else None
            nxt[later["site"] if later else "（带尾）"] += 1
        siteRows.append([site, len(lst), sum(1 for x in lst if x["n"]),
                         round(sum(nk) / float(len(nk)), 2), max(nk),
                         top3(Counter(x["val"] for x in lst)), top3(nxt)])
    def nsiteOf(sg):
        later = segs[sg["slot"]][sg["i"] + 1] if sg["i"] + 1 < len(segs[sg["slot"]]) else None
        return later["site"] if later else None
    longest = sorted([[sg["slot"], sg["site"], sg["val"], sg["n"], sg["f"], nsiteOf(sg)] for sg in allSegs],
                     key=lambda r: (-r[3], r[4]))[:8]
    cells = Counter((angByS[s], dByS[s]) for sg in allSegs for s in sg["K"])
    pins[bi] = {"band": bi,
                "abs": {"nK": len(Kern), "kWin": kWin, "kNoWin": len(Kern) - kWin,
                        "nAngW": nAngW, "nAngWPub": sum(1 for sg in allSegs if sg["pub"]),
                        "nDistW": nDistW, "nSeg": len(allSegs), "nSegWithK": nWithK,
                        "badWin": badWin, "badNoWin": badNoWin, "uniqBadN": len(uniqBad),
                        "preAN": len(preA), "preDN": len(preD), "withSegK": withSegK,
                        "backT": backT, "backTpos": backTpos, "nCells": len(cells)},
                "slots": {"aSlots": aSlots, "dSlots": dSlots,
                          "kOutSlots": sorted({e["slot"] for e in kOut}),
                          "preSlots": sorted({x["slot"] for x in preA})},
                "kOutReads": sorted(Counter((e["slot"], e["ang"], e["d"]) for e in kOut).items()),
                "hAll": sorted(hAll.items()), "hPub": sorted(hPub.items()),
                "hPos": sorted(hPos.items()), "hIdle": sorted(hIdle.items()),
                "hThetaPerDseg": sorted((str(k), v) for k, v in hT.items()),
                "hThetaPerDsegPos": sorted((str(k), v) for k, v in hTpos.items()),
                "revT": sorted(revT.items()), "revTpos": sorted(revTpos.items()),
                "dperA": sorted(dperA.items()),
                "angValsK": sorted(angValsK.items()), "angValsW": sorted(angValsW.items()),
                "siteRows": siteRows, "longest": longest}
    if not PINOUT:
        print("  band %d 现算：内核入口 %d（窗内 %d）／θ 写 %d／θ 段 %d（有 K %d）／θ 恒等违例 %d＋%d"
              "／无段 %d（槽 %s）／回跳段 %d／(θ,d) 组合 %d"
              % (bi, len(Kern), kWin, nAngW, len(allSegs),
                 sum(1 for sg in allSegs if sg["n"]), badWin, badNoWin, len(preA),
                 ",".join(str(x) for x in sorted(set(y["slot"] for y in preA))), backT, len(cells)))

if PINOUT:
    if not os.path.isdir(PINDIR):
        os.makedirs(PINDIR)
    for bi in ACT:
        json.dump(norm(pins[bi]), open(os.path.join(PINDIR, "p5b73_pin_band%d.json" % bi), "w", encoding="utf-8"),
                  ensure_ascii=False, indent=1)
    print("P73_PINOUT=1：已导出 %d 份钉档 → %s" % (len(ACT), PINDIR))
else:
    for bi in ACT:
        P = json.load(open(os.path.join(EV, "p5b73_pin_band%d.json" % bi), encoding="utf-8"))
        a = norm(pins[bi])
        b2 = norm(P)
        for k in sorted(set(list(a.keys()) + list(b2.keys()))):
            if k == "band":
                continue
            if a.get(k) != b2.get(k):
                chk(False, "I[%d] 钉档字段 %s 不符（现算=%s 钉档=%s）"
                    % (bi, k, str(a.get(k))[:160], str(b2.get(k))[:160]))
tags = sorted(set(m.split("[")[0] for m in fails))
print("FAILtags= %s" % tags)
print("FAIL= %s" % fails)
sys.exit(1 if fails else 0)
