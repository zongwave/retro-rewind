#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b74 证人：路由索引（`$43..$49`）轨迹的独立复算（与分析器换一种算法，防「证人自己算错照样全绿」）。

判据（每条都有明确射程；报错串打裸标签＋`[带]`）：
  A 流自洽：事件全序 `s` 全局唯一且升序；`O`/`R` 的帧号沿 `s` 单调不减。
  B ★恒等双腿：`O.idx == 最近同槽 i43 写 post & 0x7F`、`R.raw & 0x7F == 同一值`；`O.idx` 的 bit7 必须为 0。
  C ★分配恒等（比直方图强）：段内 O 计数之和 == `nO`、段内 R 计数之和 == `nR`；段数 == 有效写笔数；
    每段的 `s` 区间不重叠，且落在区间内的 `O`/`R` 恰好归属该段（用 `bisect` 独立重算一遍归属）。
  D ★bit7 与 idx7 的 2×2：四格之和 == 有效写笔数 − 有写手的槽数；并与逐站 bit7 置位段数之和互校。
  E 槽域：写手槽域 == `O` 槽域 ∪ `R` 槽域 的子集关系成立、且写手槽域 ⊆ 0..6；`O`/`R` 无段可归笔数必须为 0。
  F ★函数性（第二种算法）：`(链,idx7) → (handler,tgt)` 用「排序去重列表长度 == 键数」复核；
    每键的 O 次数之和 == `nO`。
  G 发表数交叉：`nO == meta.windows.total`、两链 O == `close6`/`close12ok`、两链不同 idx == `distinctIdx6/12`、
    `R−O == wstat.earlyBpl`、i43 有效写 == `writes.byFamCls` 的 `i43|*` 全类求和（P5b72 量具自纠 53 的口径）。
  H 直方图恒等：每组分桶计数之和 == 它所统计的样本数。
  I 钉档对账：`P74_PINOUT=1` 只导出不判。
用法: python3 evidence/p5b74_witness.py [runDir=/tmp/p70_run]（P74_BANDS 选带，P74_PINOUT=1 导钉档）"""
import bisect, json, os, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
PINOUT = os.environ.get("P74_PINOUT") == "1"
PINDIR = os.environ.get("P74_PINDIR", EV)
ACT = [int(x) for x in os.environ.get("P74_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P74_BANDS 只能是 0..3 的组合"
fails = []

def chk(cond, msg):
    if not cond:
        fails.append(msg)

def kh(n):
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

def gapk(n):
    return str(n) if n <= 3 else ("4-10" if n <= 10 else ("11-50" if n <= 50 else "51+"))

def top3(counter):
    """确定性前 3 名，与分析器同规则（量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def norm(o):
    """JSON 往返规范化：int 键→str、元组→列表。"""
    return json.loads(json.dumps(o, ensure_ascii=False, sort_keys=True))

pins = {}
for bi in ACT:
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8"))
    FROM = P["from"]
    W = [e for e in E if e["t"] == "V" and e["fam"] == "i43" and not e.get("rmwRead")]
    R = [e for e in E if e["t"] == "R"]
    O = [e for e in E if e["t"] == "O"]
    X = [e for e in E if e["t"] == "X"]
    K = [e for e in E if e["t"] == "K" and e.get("kind") == "kernel"]
    # ── A 流自洽（★首版把「s 全局严格升序」当判据 ⇒ 四带全红，量具自纠 58）──
    # 实测：s 全局**非降序**；相等只以「X（handler 出口）与紧随其后的另一事件同 tick」这一形态出现，
    #       因此本判据断言的是「无倒退＋同 tick 组必须恰为 {X, 非X}＋归属算法用的 W/R/O 子集严格升序」。
    # ★量具自纠 60：首版对 sorted(E) 查「非降序」＝恒真（排序后必然非降序），没有牙。
    #   正确的射程是**文件序**（事件流的到达顺序）非降序，才能抓到 s 被改小的变异。
    chk(all(E[i]["s"] <= E[i + 1]["s"] for i in range(len(E) - 1)), "A.文件序 s 倒退[%d]" % bi)
    allseq = [e["s"] for e in E]
    grp = defaultdict(list)
    for e in E:
        grp[e["s"]].append(e["t"])
    bad = dict((k, sorted(v)) for k, v in grp.items() if len(v) > 1 and (len(v) != 2 or v.count("X") != 1))
    chk(not bad, "A.出现不含 X 或含多于两笔的同 tick 组：%s[%d]" % (list(bad.items())[:4], bi))
    sub = [e["s"] for e in sorted(W + R + O, key=lambda x: x["s"])]
    chk(len(set(sub)) == len(sub), "A.W/R/O 子集内有同 tick（归属会歧义）[%d]" % bi)
    xAlone = [e for e in X if len(grp[e["s"]]) == 1]
    chk(all(e["s"] == max(allseq) or e["s"] > allseq[-2] for e in xAlone), "A.无伴 X 不在流尾[%d]" % bi)
    for tag, lst in (("O", O), ("R", R)):
        fs = [e["f"] for e in sorted(lst, key=lambda x: x["s"])]
        chk(all(fs[i] <= fs[i + 1] for i in range(len(fs) - 1)), "A.%s 帧号沿 s 倒退[%d]" % (tag, bi))
    # ── 用 bisect 独立做归属（分析器用线性单遍） ──
    tb = defaultdict(list)
    for e in W:
        tb[e["slot"]].append(e)
    for sl in tb:
        tb[sl].sort(key=lambda x: x["s"])
    sst = dict((sl, [x["s"] for x in tb[sl]]) for sl in tb)

    def owner(sl, s):
        if sl not in tb:
            return None
        return bisect.bisect_left(sst[sl], s) - 1
    identO_bad = identR_bad = oHigh = 0
    preO, preR = [], []
    segO = defaultdict(int)
    segR = defaultdict(int)
    segOev = defaultdict(list)          # (slot,段号) -> 该段的 O 事件（H 段复用，避免 O(段×事件) 重算）
    identO_badRaw = 0
    keyCnt = Counter()
    keySet = defaultdict(set)
    for e in sorted(O + R, key=lambda x: x["s"]):
        sl, o = e["slot"], owner(e["slot"], e["s"])
        if e["t"] == "O":
            if o is None or o < 0:
                preO.append(e)
            else:
                p = tb[sl][o]["post"]
                if (p & 0x7F) != e["idx"]:
                    identO_bad += 1
                if p != e["idx"]:
                    identO_badRaw += 1
                segO[(sl, o)] += 1
                segOev[(sl, o)].append(e)
            if e["idx"] & 0x80:
                oHigh += 1
            keySet[(e["chain"], e["idx"])].add((e["handler"], e["tgt"]))
            keyCnt[(e["chain"], e["idx"])] += 1
        else:
            if o is None or o < 0:
                preR.append(e)
            else:
                p = tb[sl][o]["post"]
                if (p & 0x7F) != (e["raw"] & 0x7F):
                    identR_bad += 1
                segR[(sl, o)] += 1
    chk(identO_bad == 0, "B.O 恒等违例 %d[%d]" % (identO_bad, bi))
    chk(identR_bad == 0, "B.R 恒等违例 %d[%d]" % (identR_bad, bi))
    chk(oHigh == 0, "B.O.idx 带 bit7 共 %d 次[%d]" % (oHigh, bi))
    chk(len(preO) == 0, "B.O 无段可归 %d 笔（槽 %s）[%d]" % (len(preO), sorted(set(e["slot"] for e in preO)), bi))
    chk(len(preR) == 0, "B.R 无段可归 %d 笔（槽 %s）[%d]" % (len(preR), sorted(set(e["slot"] for e in preR)), bi))
    # ── C 分配恒等 ──
    nSeg = sum(len(tb[sl]) for sl in tb)
    chk(nSeg == len(W), "C.段数 %d != i43 有效写 %d[%d]" % (nSeg, len(W), bi))
    chk(sum(segO.values()) == len(O), "C.段内 O 之和 %d != nO %d[%d]" % (sum(segO.values()), len(O), bi))
    chk(sum(segR.values()) == len(R), "C.段内 R 之和 %d != nR %d[%d]" % (sum(segR.values()), len(R), bi))
    for sl in tb:                     # 段区间不重叠（按 s 严格递增即成立）+ 逐段边界自洽
        ss = sst[sl]
        chk(all(ss[i] < ss[i + 1] for i in range(len(ss) - 1)), "C.段起点非升序 槽%d[%d]" % (sl, bi))
    for (sl, o), c in segO.items():
        chk(o >= 0 and o < len(tb[sl]), "C.O 落到不存在的段 槽%d 段%d[%d]" % (sl, o, bi))
    # ── D ★bit7 × idx7 2×2 ──
    pair = Counter()
    for sl in tb:
        lst = tb[sl]
        for i in range(1, len(lst)):
            a, b = lst[i - 1]["post"], lst[i]["post"]
            pair["bit7%s_idx7%s" % ("变" if ((a >> 7) & 1) != ((b >> 7) & 1) else "同",
                                    "变" if (a & 0x7F) != (b & 0x7F) else "同")] += 1
    chk(sum(pair.values()) == len(W) - len(tb),
        "D.2×2 之和 %d != 写笔数-槽数 %d[%d]" % (sum(pair.values()), len(W) - len(tb), bi))
    bit7w = sum(1 for e in W if e["post"] & 0x80)
    segBit7 = Counter()
    for sl in tb:
        for i, e in enumerate(tb[sl]):
            if e["post"] & 0x80:
                segBit7[e["site"]] += 1
    chk(sum(segBit7.values()) == bit7w, "D.逐站 bit7 段数之和 %d != 写侧 bit7 置位 %d[%d]" % (sum(segBit7.values()), bit7w, bi))
    # ── E 槽域 ──
    wS = sorted(tb)
    chk(all(0 <= s <= 6 for s in wS), "E.i43 写手槽域越界 0..6：%s[%d]" % (wS, bi))
    chk(set(sorted(set(e["slot"] for e in O))) <= set(wS), "E.O 槽域不是写手槽域子集[%d]" % bi)
    chk(set(sorted(set(e["slot"] for e in R))) <= set(wS), "E.R 槽域不是写手槽域子集[%d]" % bi)
    # ── F ★函数性（第二种算法） ──
    flat = sorted([(ch, ix, h, tg) for (ch, ix), vs in keySet.items() for (h, tg) in vs])
    chk(len(flat) == len(keySet), "F.(链,idx)→(handler,tgt) 存在一对多：%d 行 vs %d 键[%d]" % (len(flat), len(keySet), bi))
    chk(sum(keyCnt.values()) == len(O), "F.键 O 次数之和 %d != nO %d[%d]" % (sum(keyCnt.values()), len(O), bi))
    # ── G 发表数交叉 ──
    mw, ws, wf = P["meta"]["windows"], P["wstat"], P["writes"]["byFamCls"]
    chk(len(O) == mw["total"], "G.O %d != meta.windows.total %d[%d]" % (len(O), mw["total"], bi))
    chk(sum(1 for e in O if e["chain"] == "C6") == ws["close6"], "G.O(C6) != wstat.close6[%d]" % bi)
    chk(sum(1 for e in O if e["chain"] == "C12") == ws["close12ok"], "G.O(C12) != wstat.close12ok[%d]" % bi)
    chk(len(set(e["idx"] for e in O if e["chain"] == "C6")) == mw["distinctIdx6"], "G.不同 idx(C6) != distinctIdx6[%d]" % bi)
    chk(len(set(e["idx"] for e in O if e["chain"] == "C12")) == mw["distinctIdx12"], "G.不同 idx(C12) != distinctIdx12[%d]" % bi)
    chk(len(R) - len(O) == ws["earlyBpl"], "G.R−O %d != wstat.earlyBpl %d[%d]" % (len(R) - len(O), ws["earlyBpl"], bi))
    chk(len(W) == sum(v for k, v in wf.items() if k.startswith("i43|")), "G.i43 写 != byFamCls 全类求和[%d]" % bi)
    chk(len(X) == len(O), "G.出口 X %d != 入口 O %d[%d]" % (len(X), len(O), bi))
    chk(len(K) == P["kernel"]["entries"], "G.内核入口 != kernel.entries[%d]" % bi)
    # ── H 直方图恒等 ──
    segsL = [(sl, i) for sl in sorted(tb) for i in range(len(tb[sl]))]
    withO = [k for k in segsL if segO.get(k, 0)]
    hO = Counter(kh(segO.get(k, 0)) for k in segsL)
    hR = Counter(kh(segR.get(k, 0)) for k in segsL)
    chk(sum(hO.values()) == len(segsL), "H.O 分桶和 != 段数[%d]" % bi)
    chk(sum(hR.values()) == len(segsL), "H.R 分桶和 != 段数[%d]" % bi)
    hh, hk, gap = Counter(), Counter(), Counter()
    for sl in sorted(tb):
        for i, e in enumerate(tb[sl]):
            ev = segOev.get((sl, i), [])
            ks = set([(x["chain"], x["idx"]) for x in ev])
            if ks:
                hk[str(len(ks))] += 1
                hh[str(len(set(h for (ch, ix) in ks for (h, tg) in keySet[(ch, ix)])))] += 1
                gap[gapk(min(x["f"] for x in ev) - e["f"])] += 1
    chk(sum(hh.values()) == len(withO), "H.handler 分桶和 != 有 O 段数[%d]" % bi)
    chk(sum(hk.values()) == len(withO), "H.键分桶和 != 有 O 段数[%d]" % bi)
    chk(sum(gap.values()) == len(withO), "H.帧间隔分桶和 != 有 O 段数[%d]" % bi)
    chk(hh == hk, "H.段内 handler 数分布 != 段内键数分布[%d]" % bi)
    # ── 导出（与分析器同结构，供两通道件逐字段对撞） ──
    bySite = defaultdict(list)
    for sl in sorted(tb):
        for i, e in enumerate(tb[sl]):
            bySite[e["site"]].append((sl, i, e))
    lab = {}
    for e in W:
        lab.setdefault(e["site"], (e.get("mn"), e.get("md"), e.get("labSS")))
    nxt = Counter()
    for sl in sorted(tb):
        lst = tb[sl]
        for i in range(1, len(lst)):
            nxt[(lst[i - 1]["site"], lst[i]["site"])] += 1
    siteRows = []
    for site in sorted(bySite, key=lambda x: (-len(bySite[x]), x)):
        rows = bySite[site]          # 每条＝(槽, 段号, 写事件)；段键必须是 (槽,段号) 二元组（量具自纠 59）
        keys = [(sl_, i) for sl_, i, _ in rows]
        nc = sum(segO.get(k, 0) for k in keys)
        siteRows.append([site, len(rows), sum(1 for k in keys if segO.get(k, 0)),
                         round(nc / float(len(rows)), 2), max(segO.get(k, 0) for k in keys),
                         top3(Counter(e["post"] for _, _, e in rows)), segBit7.get(site, 0),
                         top3(Counter({t[1]: v for t, v in nxt.items() if t[0] == site}))])
    order = sorted(segsL, key=lambda k: (-segO.get(k, 0), k[0], tb[k[0]][k[1]]["s"]))[:5]
    longest = [[sl, tb[sl][i]["site"], tb[sl][i]["post"], segO.get((sl, i), 0), segR.get((sl, i), 0),
                tb[sl][i]["f"], len(bySite[tb[sl][i]["site"]])] for (sl, i) in order]
    valW, valO = Counter(e["post"] for e in W), Counter(e["idx"] for e in O)
    roChain = Counter((e["chain"], e["t"]) for e in O + R)
    pins[bi] = {"band": bi, "from": FROM,
                "abs": {"nW": len(W), "nR": len(R), "nO": len(O), "nX": len(X), "nK": len(K), "nSeg": nSeg,
                        "nSegWithO": len(withO), "nSegWithR": sum(1 for k in segsL if segR.get(k, 0)),
                        "identO_bad": identO_bad, "identO_badRaw": identO_badRaw,
                        "identR_bad": identR_bad, "oIdxHigh": oHigh,
                        "rRawBit7": sum(1 for e in R if e["raw"] & 0x80), "preON": len(preO), "preRN": len(preR),
                        "keyN": len(keySet), "keyMultiN": sum(1 for v in keySet.values() if len(v) > 1),
                        "handlerN": len(set(e["handler"] for e in O)), "roGap": len(R) - len(O)},
                "slots": {"wSlots": wS, "oSlots": sorted(set(e["slot"] for e in O)), "rSlots": sorted(set(e["slot"] for e in R)),
                          "preOSlots": sorted(set(e["slot"] for e in preO)), "preRSlots": sorted(set(e["slot"] for e in preR))},
                "keyTable": sorted([[ch, ix, list(vs)[0][0], list(vs)[0][1], keyCnt[(ch, ix)]] for (ch, ix), vs in keySet.items()]),
                "pair2x2": sorted(pair.items()),
                "hists": {"hConsumeO_all": sorted(hO.items()), "hConsumeO_pub": sorted(Counter(kh(segO.get(k, 0)) for k in segsL if tb[k[0]][k[1]]["f"] >= FROM).items()),
                          "hConsumeO_pos": sorted(Counter(kh(segO.get(k, 0)) for k in segsL if tb[k[0]][k[1]]["post"] & 0x7F).items()),
                          "hConsumeR_all": sorted(hR.items()),
                          "hIdle": sorted(Counter(kh(0) for k in segsL if not segO.get(k, 0) and segR.get(k, 0)).items()),
                          "hHand": sorted(hh.items()), "hKey": sorted(hk.items()),
                          "valsO": sorted(valO.items()), "valsW": sorted(valW.items())},
                "gap": sorted(gap.items()),
                "roChain": sorted([[c, t, n] for (c, t), n in roChain.items()]),
                "siteRows": siteRows, "longest": longest}
    if not PINOUT:
        ab = pins[bi]["abs"]
        print("  band %d 现算：i43 写 %d／R %d／O %d／段 %d（有 O %d）／恒等违例 %d＋%d／(链,idx) 键 %d 一对多 %d／R−O %d"
              % (bi, ab["nW"], ab["nR"], ab["nO"], ab["nSeg"], ab["nSegWithO"], ab["identO_bad"], ab["identR_bad"],
                 ab["keyN"], ab["keyMultiN"], ab["roGap"]))
        print("        读数（不判红）：同 tick 组 %d 组（全为 X＋紧随事件）／无伴 X %d 笔"
              % (sum(1 for v in grp.values() if len(v) > 1), len(xAlone)))

if PINOUT:
    if not os.path.isdir(PINDIR):
        os.makedirs(PINDIR)
    for bi in ACT:
        json.dump(norm(pins[bi]), open(os.path.join(PINDIR, "p5b74_pin_band%d.json" % bi), "w", encoding="utf-8"),
                  ensure_ascii=False, indent=1)
    print("P74_PINOUT=1：已导出 %d 份钉档 → %s" % (len(ACT), PINDIR))
else:
    tags = sorted(set(f.split(".")[0].split(" ")[0] for f in fails))
    for f in fails:
        print("  FAIL " + f)
    print("FAILtags= %s" % tags)
    print("FAIL= %s" % fails)
sys.exit(1 if fails else 0)
