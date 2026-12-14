#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b72 证人：**独立实现**复算「距离参数轨迹」的全部读数，并与入库钉档逐字段对账。

与分析器刻意用不同算法（分析器：事件流线性扫描推进每槽指针；证人：按槽排序＋`bisect`
二分定位归属段），任何一处实现差异都会表现成字段不符，而不是两边同时错。
判据：
  A 流自洽：`s` 唯一（`X` 的 `s` 允许与非 X 事件重合）、事件类型合法、`K.kind` 合法；
  B 窗位一致：`K.ws` 若非空，必须指向一个由 `O` 开过、且 `chain/idx/slot` 与该 K 同槽的窗；
    窗内 K 笔数必须等于 p5b70 发表数 `kernel.win`；
  C 切段复算：段数＝同槽 dist 有效写笔数；每个内核入口用 `bisect` 定位所属段；
    「有同槽族内写」的内核入口必须全部有段；
  D ★d 恒等（射程＝族内索引）：`K.d == 所属段的装载值`，违例必须为 0（窗内／窗外／发布分别算）；
    同一段内所有 K 的 `d` 必须唯一；
  E 域边界：无段可归的内核索引集合 == 越出距离族写手域的索引集合，且与 dist 写槽域不相交；
  F 装载站分组恒等：Σ 分组笔数 == 段数；分组笔数多重集 == 装载站写手多重集；
  G 折半链复算：链长直方图／`pre→post` 形态矩阵独立重放，链覆盖笔数 == 折半站笔数；
  H 结束方式恒等：同站自环＋换站＋带尾 == 段数，且「带尾未覆盖」段数 == 有距离写手的槽数；
    直方图：Σ 桶 == 段数，Σ 桶×次数 == 有段内核笔数；
  I 钉档对账：绝对读数＋每站五元组＋折半形态＋族外索引 d 读数＋段 K 数分布逐字段相等
    （`P72_PINOUT=1` 只导出不判）。
报错串打裸标签＋`[带]`，末尾打 `FAILtags=`／`FAIL=`，有失败则 exit 1。
用法: python3 evidence/p5b72_witness.py [runDir=/tmp/p70_run]（P72_BANDS 选带，P72_PINOUT=1 导钉档）"""
import bisect, json, os, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
PINOUT = os.environ.get("P72_PINOUT") == "1"
ACT = [int(x) for x in os.environ.get("P72_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P72_BANDS 只能是 0..3 的组合"
DECAY = "ph$081ce"
fails = []
def chk(cond, msg):
    if not cond: fails.append(msg)

def kh(n):
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

pins = {}
for bi in ACT:
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % bi), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % bi), encoding="utf-8"))
    FROM = P["from"]
    # ── A ────────────────────────────────────────────────────────────────────
    seenS = {}
    for e in E:
        if e["t"] not in ("V", "K", "O", "X", "R", "T"):
            chk(False, "A[%d] 未知事件类型 %s@%s" % (bi, e["t"], e.get("s")))
        if e["t"] == "X": continue
        if e["s"] in seenS:
            chk(False, "A[%d] s=%s 重复（%s 与 %s）" % (bi, e["s"], seenS[e["s"]], e["t"]))
        seenS[e["s"]] = e["t"]
    K = [e for e in E if e["t"] == "K"]
    chk(all(e.get("kind") in ("kernel", "tail9") for e in K), "A[%d] K.kind 有非法值（标签串必须以判据字母开头，否则 FAILtags 抽出的标签是变量名）" % bi)
    Kern = [e for e in K if e.get("kind") == "kernel"]
    W = [e for e in E if e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead")]
    chk(len([e for e in E if e["t"] == "V" and not e.get("rmwRead")]) <= P["writes"]["valid"],
        "A[%d] 非回读写笔数 %d 大于发表 writes.valid=%d" % (bi, len([e for e in E if e["t"] == "V" and not e.get("rmwRead")]), P["writes"]["valid"]))
    chk(len(Kern) == P["kernel"]["entries"], "A[%d] 内核入口 %d != kernel.entries %d" % (bi, len(Kern), P["kernel"]["entries"]))
    chk(len(W) <= P["writes"]["valid"], "A[%d] dist 有效写 %d > writes.valid %d" % (bi, len(W), P["writes"]["valid"]))
    # ── B：独立重放括号栈，验 K.ws 指向真实同槽窗 ─────────────────────────────
    wins = {}; stack = []
    for e in sorted(E, key=lambda x: (x["s"], {"X": 0, "O": 1, "V": 2, "K": 3, "R": 4, "T": 5}[x["t"]])):
        if e["t"] == "O":
            wins[e["s"]] = (e["chain"], e["idx"], e["slot"]); stack.append(e["s"])
        elif e["t"] == "X" and stack:
            stack.pop()
    nWin = len(wins)
    chk(nWin == P["meta"]["windows"]["total"], "B[%d] 窗数 %d != meta.windows.total %d" % (bi, nWin, P["meta"]["windows"]["total"]))
    badWs = [e for e in Kern if e.get("ws") is not None and (e["ws"] not in wins or wins[e["ws"]][2] != e["slot"])]
    chk(not badWs, "B[%d] %d 例内核入口的 ws 指向不存在或不同槽的窗（首例 %s）" % (bi, len(badWs), badWs[:1]))
    kWin = sum(1 for e in Kern if e.get("ws") is not None)
    chk(kWin == P["kernel"]["win"], "B[%d] 窗内内核入口 %d != kernel.win %d" % (bi, kWin, P["kernel"]["win"]))
    # ── C：按槽排序＋bisect 切段 ──────────────────────────────────────────────
    bySlot = defaultdict(list)
    for e in W:
        bySlot[e["slot"]].append((e["s"], e["post"], e["site"], e["f"], e["pre"], 1 if e["f"] >= FROM else 0, e.get("ws")))
    # 量具自纠 43：首版按 `bySlot.items()` 的插入顺序铺平段表、却按「槽号升序」算段偏移 base
    #             ⇒ 槽 1 的段偏移落到槽 0 的段上，D 腿整片假红（证人自己算错，不是分析器的错）。
    #             改成段表就按槽分桶存（segsBySlot[sl][j]），归属只在本槽内定位，不再有跨槽偏移。
    segsBySlot = {}
    for sl, lst in bySlot.items():
        lst.sort()
        segsBySlot[sl] = [{"slot": sl, "s": w[0], "val": w[1], "site": w[2], "f": w[3], "pre": w[4],
                           "pub": w[5], "ws": w[6], "nSite": lst[i+1][2] if i + 1 < len(lst) else None,
                           "K": []} for i, w in enumerate(lst)]
    segs = [g for sl in sorted(segsBySlot) for g in segsBySlot[sl]]
    keys = {sl: [x[0] for x in lst] for sl, lst in bySlot.items()}
    pre = []; dBad = {"all": 0, "win": 0, "nowin": 0, "pub": 0}; dBadFirst = []
    vSlots = set(bySlot)
    for e in sorted(Kern, key=lambda x: x["s"]):
        sl = e["slot"]
        arr = keys.get(sl, [])
        j = bisect.bisect_left(arr, e["s"]) - 1
        if j < 0:
            pre.append({"s": e["s"], "f": e["f"], "slot": sl, "d": e["d"]}); continue
        g = segsBySlot[sl][j]
        g["K"].append(e["s"])
        if e["d"] != g["val"]:
            dBad["all"] += 1
            dBad["win" if e.get("ws") is not None else "nowin"] += 1
            if e["f"] >= FROM: dBad["pub"] += 1
            if len(dBadFirst) < 3: dBadFirst.append((e["s"], sl, e["d"], g["val"]))
    chk(dBad["all"] == 0, "D[%d] 内核 d != 所属段装载值 %d 例 %s" % (bi, dBad["all"], dBadFirst))
    chk(sum(len(g["K"]) for g in segs) == len(Kern) - len(pre), "C[%d] 段内 K 合计 != 有段内核笔数" % bi)
    dv = defaultdict(set)
    for e in Kern:
        sl = e["slot"]; arr = keys.get(sl, [])
        j = bisect.bisect_left(arr, e["s"]) - 1
        if j >= 0: dv[(sl, segsBySlot[sl][j]["s"])].add(e["d"])
    chk(all(len(v) <= 1 for v in dv.values()), "D[%d] 有段内 d 取值不唯一" % bi)
    # ── E 域边界 ──────────────────────────────────────────────────────────────
    kOut = [e for e in Kern if e["slot"] not in vSlots]
    chk({x["slot"] for x in pre} == {e["slot"] for e in kOut}, "E[%d] 无段索引集 %s != 越出索引集 %s" % (bi, sorted({x["slot"] for x in pre}), sorted({e["slot"] for e in kOut})))
    chk(not ({x["slot"] for x in pre} & vSlots), "E[%d] 无段索引里有族内槽" % bi)
    # ── F 装载站分组 ──────────────────────────────────────────────────────────
    st = defaultdict(lambda: [0, 0, 0, 0, 0])   # n, npos, k0, kmax, kfsum
    for g in segs:
        r = st[g["site"]]; r[0] += 1; r[1] += 1 if g["val"] > 0 else 0
        r[2] += 1 if not g["K"] else 0; r[3] = max(r[3], len(g["K"])); r[4] += len(g["K"])
    chk(sum(r[0] for r in st.values()) == len(segs), "F[%d] 分组笔数合计 != 段数" % bi)
    siteMult = Counter(e["site"] for e in W)
    chk(all(st[k][0] == v for k, v in siteMult.items()) and len(st) == len(siteMult), "F[%d] 分组笔数与装载站多重集不符" % bi)
    # ── G 折半链 ──────────────────────────────────────────────────────────────
    chainLen = Counter(); chainSeq = Counter(); decayCov = 0; prepost = Counter()
    for sl, lst in bySlot.items():
        run = []
        for w in lst + [None]:
            if w is not None and w[2] == DECAY:
                run.append((w[4], w[1])); continue
            if run:
                decayCov += len(run); chainLen[len(run)] += 1
                chainSeq["%d" % run[0][0] + "".join("→%d" % b for a, b in run)] += 1
                for a, b in run: prepost["%d→%d" % (a, b)] += 1
                run = []
    chk(decayCov == siteMult.get(DECAY, 0), "G[%d] 折半链覆盖 %d != 折半站笔数 %d" % (bi, decayCov, siteMult.get(DECAY, 0)))
    pp2 = Counter(("%d→%d" % (e["pre"], e["post"])) for e in W if e["site"] == DECAY)
    chk(dict(prepost) == dict(pp2), "G[%d] pre→post 矩阵两条独立算法不符 %s vs %s" % (bi, sorted(prepost.items()), sorted(pp2.items())))
    # ── H 结束方式与直方图 ────────────────────────────────────────────────────
    term = Counter()
    for g in segs:
        term["带尾未覆盖" if g["nSite"] is None else ("同站自环（含折半连续）" if g["nSite"] == g["site"] else "换站")] += 1
    chk(sum(term.values()) == len(segs), "H[%d] 结束方式合计 != 段数" % bi)
    chk(term.get("带尾未覆盖", 0) == len(bySlot), "H[%d] 带尾未覆盖 %d != 有距离写手的槽数 %d" % (bi, term.get("带尾未覆盖", 0), len(bySlot)))
    hist = Counter(kh(len(g["K"])) for g in segs)
    exact = Counter(len(g["K"]) for g in segs)
    chk(sum(hist.values()) == len(segs), "H[%d] 段 K 数直方图 Σ != 段数" % bi)
    chk(sum(k * v for k, v in exact.items()) == len(Kern) - len(pre),
        "H[%d] Σ(段内 K 数)=%d != 有段内核笔数=%d" % (bi, sum(k * v for k, v in exact.items()), len(Kern) - len(pre)))
    # ── I 钉档 ────────────────────────────────────────────────────────────────
    pin = {"band": bi, "tape": P["tape"], "from": FROM,
           "abs": {"nK": len(Kern), "kWin": kWin, "nDistW": len(W),
                   "nDistWPub": sum(1 for e in W if e["f"] >= FROM), "nSeg": len(segs),
                   "nSegPos": sum(1 for g in segs if g["val"] > 0), "pre": len(pre),
                   "preDPos": sum(1 for x in pre if x["d"] != 0), "kOutN": len(kOut),
                   "kOutDPos": sum(1 for e in kOut if e["d"] != 0), "dBadAll": dBad["all"],
                   "decayCov": decayCov, "nSlots": len(bySlot)},
           "vSlots": sorted(vSlots), "kOutSlots": sorted({e["slot"] for e in kOut}),
           # 量具自纠 44：钉档要经 JSON 往返——元组会变列表、int 键会变字符串键，
           #             首版把 `dict(Counter[int])` 与 `list[((slot,d),n)]` 直接写盘 ⇒ 重读后永不行等，
           #             四带 I 腿全红（假红，不是数据变了）。落盘前先规范成 str 键＋纯列表。
           "kOutReads": sorted([[list(k), v] for k, v in Counter((e["slot"], e["d"]) for e in kOut).items()]),
           "segK": dict(hist), "term": dict(term), "chainLen": {str(k): v for k, v in chainLen.items()},
           "prepost": dict(sorted(prepost.items())),
           "sites": sorted([[k] + v for k, v in st.items()], key=lambda x: x[0])}
    pins[bi] = pin

if PINOUT:
    # 导出目录用显式环境变量，缺省才落 argv[1]——P5b71 第 41 条的教训：输入目录与输出目录是两个参数
    PDIR = os.environ.get("P72_PINDIR", RUN)
    for bi in ACT:
        with open(os.path.join(PDIR, "p5b72_pin_band%d.json" % bi), "w", encoding="utf-8") as f:
            json.dump(pins[bi], f, ensure_ascii=False, sort_keys=True)
    print("P72_PINOUT=1：已导出 %d 份钉档 → %s" % (len(ACT), PDIR))
else:
    for bi in ACT:
        pf = os.path.join(EV, "p5b72_pin_band%d.json" % bi)
        if not os.path.exists(pf):
            chk(False, "I[%d] 缺入库钉档 %s" % (bi, os.path.basename(pf))); continue
        ref = json.load(open(pf, encoding="utf-8"))
        for k in ("abs", "vSlots", "kOutSlots", "kOutReads", "segK", "term", "chainLen", "prepost", "sites"):
            if ref.get(k) != pins[bi][k]:
                chk(False, "I[%d] 钉档字段 %s 不符" % (bi, k))
print("证人读数（独立 bisect 切段＋独立括号栈＋独立折半链重放）；fails=%d" % len(fails))
for bi in ACT:
    p = pins[bi]
    print("  band %d 现算：内核入口 %d（窗内 %d）／dist 有效写 %d／段 %d（值>0 %d）／无段 %d（d>0 %d）／族外索引 %d（d>0 %d）／带尾段 %d｜D 违例 %d"
          % (bi, p["abs"]["nK"], p["abs"]["kWin"], p["abs"]["nDistW"], p["abs"]["nSeg"], p["abs"]["nSegPos"],
             p["abs"]["pre"], p["abs"]["preDPos"], p["abs"]["kOutN"], p["abs"]["kOutDPos"],
             p["term"].get("带尾未覆盖", 0), p["abs"]["dBadAll"]))
print("FAILtags= %s" % sorted({m.split("[")[0] for m in fails}))
print("FAIL= %s" % fails[:20])
sys.exit(1 if fails else 0)
