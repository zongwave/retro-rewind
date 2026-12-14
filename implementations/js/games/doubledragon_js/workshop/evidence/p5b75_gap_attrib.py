#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b75 分析器：C12 路由缺口的归属＝「扫描环读了、却没进 handler」的那批，是不是恰好「原值 bit7=0」的那批。

只答一条问题：**P5b74 留下的 `R−O` 缺口（四带 45/138/55/247，100% 落在 C12）由什么决定；
两条扫描链对 `$43,x` 的 bit7 是不是不同处理。**

口径：`R`＝扫描环读 `$43,x` 原值（C6 挂 ph$080b0／C12 挂 ph$18084，字段 `raw` 带 bit7）；
`O`＝handler 入口（开括号处，字段 `idx` 已被程序自己 `and #$7f` 掩掉 bit7）；
**配对＝同链事件子序列上的正向配对**：把某条链的 `R`/`O` 按全序 `s` 排成一条序列，
逐笔读——遇到 `R` 记为「待配对」，遇到 `O` 就与最近那笔 `R` 配对；
于是每条链的序列只可能有四种形状：`R→O`（路由）／`R` 后紧跟 `R`（该 `R` 没路由＝缺口）／
`O` 无前置 `R`（孤儿）／流尾 `R`。
本批刻意与 P5b74 再换一次算法角色：**分析器＝正向配对（不看写侧）**，
**证人＝反向配对＋按 `bisect` 段归属复算缺口段形态**（两条路径都不得依赖对方的中间结构）。
不答：bit7 是被谁写进去的、装载站触发条件、`$03c1,x` 的动态消费（本流没有那一族）、handler 内部行为。
用法: python3 evidence/p5b75_gap_attrib.py [runDir=/tmp/p70_run] [--json OUT] [--bands 0,1,2,3]
末行约定：不打印统计之外的自由文本；交叉核对失配一律以 `★违例` 开头（供电池与验收跑 grep）。"""
import json, os, sys
from collections import Counter, defaultdict

ARGS = sys.argv[1:]

def argval(name, dflt):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i + 1] if i + 1 < len(ARGS) else dflt
    return dflt

RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
BANDS = [int(x) for x in argval("--bands", os.environ.get("P75_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
JSON_OUT = argval("--json", None)
assert BANDS and all(0 <= b < 4 for b in BANDS), "--bands 只能是 0..3"

def fmt_hist(c, key=lambda x: (x == "0", int(x) if str(x).isdigit() else 10 ** 9)):
    return " ".join("%s:%d" % (k, c[k]) for k in sorted(c, key=key)) or "（空）"

def top3(counter):
    """确定性前 3 名：先按计数降序、再按值转字符串升序（沿用 P5b72 量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def load(b):
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8"))
    return E, P, P["from"]

def forward(seq):
    """正向配对：返回 (pair, gap, orphanO, tailR, slotMis, pairs=[(R,O)], nested)。

    首版把 nested 另写一趟 any(...) over seq ＝ O(pairs×seq)（全带 2.5min 全在这里）；
    seq 已按全序 s 排好，故「配对之间夹第三笔」等价于两者在 seq 里的下标差 > 1，一趟即可。"""
    pend, pendPos, pairs, gap, orphan, slotMis, nested = None, -1, [], 0, 0, 0, 0
    for pos, e in enumerate(seq):
        if e["t"] == "R":
            if pend is not None:
                gap += 1
            pend, pendPos = e, pos
        else:
            if pend is None:
                orphan += 1
            else:
                if pend["slot"] != e["slot"]:
                    slotMis += 1
                if pos - pendPos > 1:
                    nested += 1
                pairs.append((pend, e))
                pend, pendPos = None, -1
    tailR = 1 if pend is not None else 0
    return len(pairs), gap, orphan, tailR, slotMis, pairs, nested

def analyze(b):
    E, P, FROM = load(b)
    out = {"band": b, "FROM": FROM, "P": P}
    chains = {}
    for ch in ("C6", "C12"):
        R = sorted([e for e in E if e["t"] == "R" and e["chain"] == ch], key=lambda x: x["s"])
        O = sorted([e for e in E if e["t"] == "O" and e["chain"] == ch], key=lambda x: x["s"])
        seq = sorted(R + O, key=lambda x: x["s"])
        # 配对依赖同链 R/O 子序列的**严格**全序：两笔同 tick ⇒ 先后不可判 ⇒ 整条链的形状都不可信。
        ss = [e["s"] for e in seq]
        if len(set(ss)) != len(ss):
            dup = sorted([v for v in set(ss) if ss.count(v) > 1])[:5]
            raise SystemExit("启动即抛：%s 链内 R/O 有同 tick（配对形状不可判）%s" % (ch, dup))
        pair, gap, orphan, tail, slotMis, pairs, nested = forward(seq)
        chains[ch] = {"R": R, "O": O, "pair": pair, "gap": gap, "orphan": orphan,
                      "tail": tail, "slotMis": slotMis, "nested": nested, "pairs": pairs}
    A12, A6 = chains["C12"], chains["C6"]
    R12 = A12["R"]
    b0 = [e for e in R12 if not (e["raw"] >> 7) & 1]
    b1 = [e for e in R12 if (e["raw"] >> 7) & 1]
    beqCand = [e for e in R12 if (e["raw"] >> 7) & 1 and (e["raw"] & 0x7F) == 0x7F]
    # 事件级预测器：bit7=1 ⇒ 该 R 有配对 O；bit7=0 ⇒ 没有（逐笔，不是计数）
    pairedS = set(p[0]["s"] for p in A12["pairs"])   # 首版 any(r is p[0]) 是 O(n^2)（单带 21s→全带 2.5min）；s＝全序号，链内唯一，等价
    predViol = sum(1 for r, o in A12["pairs"] if not (r["raw"] >> 7) & 1) \
        + sum(1 for r in R12 if (r["raw"] >> 7) & 1 and r["s"] not in pairedS)
    # idx7 两态表：同一低 7 位是否既被 bit7=0 读过（不路由）又被 bit7=1 读过（路由）
    per = defaultdict(lambda: [0, 0])
    for e in R12:
        per[e["raw"] & 0x7F][(e["raw"] >> 7) & 1] += 1
    both = sorted([ix for ix, v in per.items() if v[0] and v[1]])
    only0 = sorted([ix for ix, v in per.items() if v[0] and not v[1]])
    only1 = sorted([ix for ix, v in per.items() if v[1] and not v[0]])
    # 缺口那批的形状（值侧读数，段归属留给证人独立复算）
    gapSlot = Counter(str(e["slot"]) for e in A12["R"] if not (e["raw"] >> 7) & 1)
    gapRaw = Counter("0x%02x" % e["raw"] for e in A12["R"] if not (e["raw"] >> 7) & 1)
    out.update(chains=chains, R12=R12, b0=b0, b1=b1, beqCand=beqCand, predViol=predViol,
               per=dict((k, v) for k, v in per.items()), both=both, only0=only0, only1=only1,
               gapSlot=gapSlot, gapRaw=gapRaw)
    return out

def crosscheck(A):
    """与分析器算法无关的独立锚：p5b70 已发表计数（括号层／分支层），返回 [(名,我的值,发表值,一致)]。"""
    P, C12, C6 = A["P"], A["chains"]["C12"], A["chains"]["C6"]
    mw, ws = P["meta"]["windows"], P["wstat"]
    rows = [
        ("C12 扫描读 R == wstat.jsr12（$8081 jsr 次数）", len(C12["R"]), ws["jsr12"]),
        ("C12 扫描读 R == wstat.rts12（$80a3 rts 次数）", len(C12["R"]), ws["rts12"]),
        ("C12 扫描读 R == wstat.head12", len(C12["R"]), ws["head12"]),
        ("C12 扫描读 R == wstat.post12", len(C12["R"]), ws["post12"]),
        ("★C12 缺口 == wstat.bpl12Taken（$8086 bpl taken 次数）", C12["gap"], ws["bpl12Taken"]),
        ("★C12 缺口 == wstat.earlyBpl（rts 定类为 bpl 早退）", C12["gap"], ws["earlyBpl"]),
        ("★值层：C12 R 里 bit7=0 的笔数 == wstat.bpl12Taken", len(A["b0"]), ws["bpl12Taken"]),
        ("C12 路由 == wstat.close12ok", C12["pair"], ws["close12ok"]),
        ("C12 路由 == meta.windows.c12", C12["pair"], mw["c12"]),
        ("C12 路由＋缺口 == C12 扫描读", C12["pair"] + C12["gap"], len(C12["R"])),
        ("beq 候选（bit7=1 且 idx7==0x7F）== wstat.beq12Taken", len(A["beqCand"]), ws["beq12Taken"]),
        ("beq 候选 == wstat.earlyBeq", len(A["beqCand"]), ws["earlyBeq"]),
        ("C6 扫描读 R == wstat.close6", len(C6["R"]), ws["close6"]),
        ("C6 路由 == meta.windows.c6", C6["pair"], mw["c6"]),
        ("★C6 缺口必须为 0（对照链不看 bit7）", C6["gap"], 0),
        ("两链路由之和 == meta.windows.total", C12["pair"] + C6["pair"], mw["total"])]
    return [(n, a, bb, a == bb) for n, a, bb in rows]

def dump(A):
    C12, C6 = A["chains"]["C12"], A["chains"]["C6"]
    return {"band": A["band"], "from": A["FROM"],
            "abs": {"nR12": len(C12["R"]), "nO12": len(C12["O"]), "pair12": C12["pair"], "gap12": C12["gap"],
                    "orphanO12": C12["orphan"], "tailR12": C12["tail"], "slotMis12": C12["slotMis"],
                    "nested12": C12["nested"], "predViol12": A["predViol"],
                    "nR12bit7_0": len(A["b0"]), "nR12bit7_1": len(A["b1"]), "beqCand": len(A["beqCand"]),
                    "nR6": len(C6["R"]), "nO6": len(C6["O"]), "pair6": C6["pair"], "gap6": C6["gap"],
                    "orphanO6": C6["orphan"], "tailR6": C6["tail"], "slotMis6": C6["slotMis"],
                    "nested6": C6["nested"], "nR6bit7_0routed": sum(1 for e in C6["R"] if not (e["raw"] >> 7) & 1),
                    "idx7Both": len(A["both"]), "idx7Only0": len(A["only0"]), "idx7Only1": len(A["only1"])},
            "hists": {"gapSlot": sorted(A["gapSlot"].items()), "gapRaw": sorted(A["gapRaw"].items()),
                      "pairSlot12": sorted(Counter(str(e["slot"]) for e, o in C12["pairs"]).items()),
                      "pairSlot6": sorted(Counter(str(e["slot"]) for e, o in C6["pairs"]).items())},
            "idx7Table": sorted([[ix, v[0], v[1]] for ix, v in A["per"].items()]),
            "bothIdx7": list(A["both"]), "only0Idx7": list(A["only0"]),
            "framePair": sorted(Counter(str(o["f"] - e["f"]) for e, o in C12["pairs"]).items())}

print("# P5b75 C12 路由缺口归属＝bit7 门（正向配对口径）")
print("")
print("输入＝P5b70 已钉事件流；`R`＝扫描环读 `$43,x` 原值（带 bit7），`O`＝handler 入口（程序自己 `and #$7f` 后的值）。")
AGG = {}
for bi in BANDS:
    A = analyze(bi)
    C12, C6 = A["chains"]["C12"], A["chains"]["C6"]
    print("\n---\n## 带 %d（%s，from=%d，帧数 %d）" % (bi, A["P"]["tape"], A["FROM"], A["P"]["frames"]))
    bad = [r for r in crosscheck(A) if not r[3]]
    print("\n**交叉核对 p5b70 发表数（括号层＋分支层）：全 %s（%d 项）**" % ("True" if not bad else "★有失配", len(crosscheck(A))))
    for n, a, bb, ok in crosscheck(A):
        if not ok:
            print("- ★违例 %s：分析器=%s 发表=%s" % (n, a, bb))
    print("\n**G0 正向配对形状（同链 R/O 子序列）**")
    print("- C12：扫描读 %d／路由 `R→O` %d／缺口 `R→R` %d／孤儿 O %d／流尾 R %d／配对两侧槽号不符 %d／配对之间夹同链事件 %d"
          % (len(C12["R"]), C12["pair"], C12["gap"], C12["orphan"], C12["tail"], C12["slotMis"], C12["nested"]))
    print("- C6 ：扫描读 %d／路由 `R→O` %d／缺口 %d／孤儿 O %d／流尾 R %d／槽号不符 %d／夹事件 %d"
          % (len(C6["R"]), C6["pair"], C6["gap"], C6["orphan"], C6["tail"], C6["slotMis"], C6["nested"]))
    for ch, c in (("C12", C12), ("C6", C6)):
        for tag, v in (("orphanO", c["orphan"]), ("tailR", c["tail"]), ("slotMis", c["slotMis"]), ("nested", c["nested"])):
            if v:
                print("- ★违例 %s %s != 0：%d" % (ch, tag, v))
    print("\n**G1 ★缺口＝bit7=0（逐笔预测器，不是计数相等）**")
    print("- C12 扫描读按原值 bit7 分桶：bit7=0 `%d`／bit7=1 `%d`；缺口 `%d`；路由 `%d`"
          % (len(A["b0"]), len(A["b1"]), C12["gap"], C12["pair"]))
    print("- ★逐笔预测「bit7=1⇒该笔有配对 O；bit7=0⇒没有」违例 **%d**（样本 %d 笔）" % (A["predViol"], len(C12["R"])))
    if A["predViol"]:
        print("- ★违例 预测器不成立：%d 笔" % A["predViol"])
    print("- beq 支路候选（bit7=1 且 idx7==0x7F，被 `$808a cmp #$7f` 拦下的那种）出现 %d 笔" % len(A["beqCand"]))
    print("- C6 对照：bit7=0 的扫描读 %d 笔**全部照常路由**（C6 缺口 %d）" % (dump(A)["abs"]["nR6bit7_0routed"], C6["gap"]))
    print("\n**G2 ★同一低 7 位在 C12 上两种命运（对 P5b74 §4 的定义域勘正）**")
    print("- 既被 bit7=0 读过（不路由）又被 bit7=1 读过（路由）的 idx7：**%d 个** `%s`" % (len(A["both"]), A["both"]))
    print("- 只以 bit7=1 出现（只见过路由）%d 个；只以 bit7=0 出现（从 C12 从不路由）%d 个 `%s`"
          % (len(A["only1"]), len(A["only0"]), A["only0"]))
    print("- idx7 两态明细（idx7 : bit7=0 笔数 / bit7=1 笔数）top：%s"
          % " ".join("%d:%d/%d" % (ix, v[0], v[1]) for ix, v in sorted(A["per"].items())[:8]))
    print("\n**G3 缺口那批的形状（值侧）**")
    print("- 槽分布 `%s`；原值分布 `%s`" % (fmt_hist(A["gapSlot"], key=lambda x: int(x)), fmt_hist(A["gapRaw"])))
    print("- 路由配对的 O 帧−R 帧 分布（C12）：`%s`" % fmt_hist(Counter(str(o["f"] - e["f"]) for e, o in C12["pairs"])))
    print("- C6 路由配对槽分布 `%s`；C12 路由配对槽分布 `%s`"
          % (fmt_hist(Counter(str(e["slot"]) for e, o in C6["pairs"]), key=lambda x: int(x)),
             fmt_hist(Counter(str(e["slot"]) for e, o in C12["pairs"]), key=lambda x: int(x))))
    AGG[str(bi)] = dump(A)

if JSON_OUT:
    json.dump(AGG, open(JSON_OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("\n[json] 已写出 %s" % JSON_OUT)
