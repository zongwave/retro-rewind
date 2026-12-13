#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b69 读数表：**只读入库钉档** b*.json（事件级 jsonl 不入库 ⇒ 表必须能从归档件复算，
   P5b67 勘正第 14 条／P5b68 勘正第 9 条同一课），产出证据文要用的五张表（只搬运，不产生新读数）。
  T0 括号闭合总账（四带）：两条链的钩计数链＋闭合性机器项 ⇒ 「一次 handler 执行窗口」是否真是可闭合括号
  T1 写事件家族 × 窗口归属（逐带）：fam 的 n／winLd／四类归属＋失配率 ⇒ 给 ambient 归属列划射程
  T2 站点 × 窗口归属（四带合并）：每站的写事件里有多少落在窗口内、多少压根不在任何窗口内
  T3 handler 路由组 × 参数家族（带 0 明细）：一个窗口内实际改了哪些运动参数（站点／前后值）
  T4 括号外读 handler 向量表的通道（四带，phys 口径）：三档归类，other 硬零、dummy 由 ROM 复算
口径提醒（与证人同表）：n＝全带写事件；win＝发布窗内写事件；winLd＝发布窗内**有效**装载（低 7 真变化或 RMW 读到旧值）；
  四类归属（handler_window.js:420-426 现算）：A_ambEq 窗口 handler＝ambient handler／B_ambNe 两者不同／
  C_windowSlotNe 窗口槽≠写槽／D_noWindow 写时没有任何在途窗口。
用法: python3 evidence/p5b69_tables.py [runDir=/tmp/p69_run] [T3 行数=999]"""
import json, os, sys
from collections import Counter, defaultdict
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p69_run"
LIM = int(sys.argv[2]) if len(sys.argv) > 2 else 999
P = [json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in range(4)]
CLS = ["C6_ambEq", "C12_ambEq", "C6_ambNe", "C12_ambNe", "C6_windowSlotNe", "C12_windowSlotNe", "none_D_noWindow", "none_A_noAmb6"]
def get(d, *ks):
    for k in ks:
        d = d.get(k) if isinstance(d, dict) else None
        if d is None: return 0
    return d
def per(fn): return "/".join(str(fn(b)) for b in range(4))

# ── T0 括号闭合总账 ─────────────────────────────────────────────────────────
print("## T0 括号闭合总账（四带；每格＝带0/带1/带2/带3）")
print("口径：C6 链＝`jsr $80ad`→`jmpi ($29)` 开→`pla $8068` 闭；C12 链＝`jsr $8081`→`jmpi` 开→`rts $180a3` 闭。")
print("「窗口」只统计两条链的开括号，与写事件无关；闭合性项全 0 才允许把窗口当括号用。")
print("")
print("| 项 | 四带读数 |")
print("|---|---|")
rows = [
  ("C6 扫描环读 `$003c,x`", lambda b: P[b]["wstat"]["scan6"]),
  ("C6 bit7 放行（进分派）", lambda b: P[b]["wstat"]["gate6b7"]),
  ("C6 bit5 阻挡", lambda b: P[b]["wstat"]["gate6b5"]),
  ("C6 `jsr $80ad`", lambda b: P[b]["wstat"]["jsr6"]),
  ("C6 开括号＝开窗", lambda b: P[b]["wstat"]["winOpen6"]),
  ("C6 `pla` 闭合", lambda b: P[b]["wstat"]["close6"]),
  ("C12 `jsr $8081`", lambda b: P[b]["wstat"]["jsr12"]),
  ("C12 `bpl` 早退", lambda b: P[b]["wstat"]["bpl12Taken"]),
  ("C12 `beq` 早退", lambda b: P[b]["wstat"]["beq12Taken"]),
  ("C12 开括号＝开窗", lambda b: P[b]["wstat"]["winOpen12"]),
  ("C12 `rts` 闭合（含 handlerReturn）", lambda b: "%s(其中 handlerReturn %s)" % (P[b]["wstat"]["rts12"], P[b]["wstat"]["close12ok"])),
  ("窗口总数（两链合计）", lambda b: P[b]["windows"]["total"]),
  ("窗口总数（发布窗内）", lambda b: P[b]["windows"]["win"]),
  ("★未闭合（带末在途）", lambda b: P[b]["windows"]["unclosedAtEnd"]),
  ("★跨发布窗开口 straddle", lambda b: P[b]["wstat"]["straddle"]),
  ("★嵌套深度 max（C6／C12）", lambda b: "%d／%d" % (P[b]["wstat"]["depthMax6"], P[b]["wstat"]["depthMax12"])),
  ("★混层 nestMixed", lambda b: P[b]["wstat"]["nestMixed"]),
  ("窗口跨度 max 帧（C6／C12）", lambda b: "%d／%d" % (P[b]["windows"]["spanMax6"], P[b]["windows"]["spanMax12"])),
  ("向量捕获被中断劈开（C6／C12）＝表读通道被灌入别的数据读", lambda b: "%s／%s" % (P[b]["vec"]["intr6"], P[b]["vec"]["intr12"])),
  ("NMI 进过窗口：Σ 逐窗口中断笔数／含≥1 笔中断的窗口数", lambda b: "%s／%s" % (P[b]["intr"]["intrInsideWin"], P[b]["windows"]["nmiInside"])),
  ("C6 开括号栈顶返回址≠`$8067`", lambda b: P[b]["wstat"]["raNot67"]),
  ("别名开/闭括号（三条合计）", lambda b: P[b]["wstat"]["aliasOpen6"] + P[b]["wstat"]["aliasOpen12"] + P[b]["wstat"]["aliasClose6"] + P[b]["wstat"]["aliasRts12"]),
  ("C6 闭合栈深／栈顶槽号不符（`spBad6`／`slotBad6`）", lambda b: "%s／%s" % (P[b]["wstat"]["spBad6"], P[b]["wstat"]["slotBad6"])),
  ("C12 开括号人造帧不符（`bridgeBad12`）", lambda b: P[b]["wstat"]["bridgeBad12"]),
  ("C12 定类未解释／无上下文（`earlyUnexplained`／`rtsNoCtx`）", lambda b: "%s／%s" % (P[b]["wstat"]["earlyUnexplained"], P[b]["wstat"]["rtsNoCtx"])),
  ("★计数恒等差（`rts`−`jsr`／`jsr`−(`bpl`+`beq`+开窗)）", lambda b: "%s／%s" % (P[b]["wstat"]["rts12"]-P[b]["wstat"]["jsr12"], P[b]["wstat"]["jsr12"]-(P[b]["wstat"]["bpl12Taken"]+P[b]["wstat"]["beq12Taken"]+P[b]["wstat"]["winOpen12"]))),
  ("ANOM 条数", lambda b: len(P[b]["ANOM"])),
]
for name, fn in rows:
    print("| %s | %s |" % (name, per(fn)))
print()

# ── T1 家族 × 窗口归属 ──────────────────────────────────────────────────────
FAMS = sorted({f for b in range(4) for f in P[b]["writes"]["byFam"]})
CLS_USED = [c for c in CLS if any(c in get(P[b]["writes"], "byFam", f, "byClsChain") for b in range(4) for f in FAMS)]
print("## T1 写事件家族 × 窗口归属（每格＝带0/带1/带2/带3）")
print("地址族：`i43`＝`$43..$49`（handler 路由索引）／`ang`＝`$030F..$0315`（角度）／`dist`＝`$0316..$031C`（距离）。")
print("失配率＝（`*ambNe`＋`*_noWindow`＋`*windowSlotNe`）÷ **该族发布窗内写事件**（分子分母同口径，"
      "分母不是 `winLd`：`winLd` 只数有效装载，会把同一批分成两套账）。"
      "读法＝该族 ambient 列里有多少笔不能当窗口归属读。")
print("")
print("| 家族 | 项 | 四带读数 |")
print("|---|---|---|")
for f in FAMS:
    print("| `%s` | 写事件 n | %s |" % (f, per(lambda b, f=f: get(P[b]["writes"], "byFam", f, "n"))))
    print("| | 发布窗内有效装载 winLd | %s |" % per(lambda b, f=f: get(P[b]["writes"], "byFam", f, "winLd")))
    for c in CLS_USED:
        vals = [get(P[b]["writes"], "byFam", f, "byClsChain", c) for b in range(4)]
        if not any(vals): continue
        print("| | %s | %s |" % (c, "/".join(str(v) for v in vals)))
    nw = [get(P[b]["writes"], "byFam", f, "byClsChain", "none_D_noWindow") for b in range(4)]
    print("| | 其中『根本不在任何括号内』（`none_D_noWindow`） | %s |" % "/".join(str(v) for v in nw))
    mis = []
    for b in range(4):
        d = get(P[b]["writes"], "byFam", f, "byClsChain")
        base = sum(d.values())
        m = sum(v for k, v in d.items() if not k.endswith("_ambEq"))
        mis.append("—（窗内 0 笔）" if not base else "%d/%d＝%.1f%%" % (m, base, 100.0 * m / base))
    print("| | **失配率**（分母＝该族发布窗内写事件） | %s |" % " ／ ".join(mis))
tot = []
for b in range(4):
    n = sum(v["n"] for v in P[b]["writes"]["byFam"].values())
    tot.append(n)
print("")
print("全体写事件（三族合计，含发布窗外）：%s" % "/".join(str(x) for x in tot))
print("窗口归属口径下的 ambient 帧差直方图（开括号帧−ambient 帧，只许 0/1 帧）见证人 E★ 行与归档 `p5b69_gate_full.txt`。")
print()

# ── T2 站点 × 窗口归属 ──────────────────────────────────────────────────────
G = defaultdict(lambda: dict(lab="", mn="", rmw=False, n=0, winLd=0, inWin6=0, inWin12=0, noWin=0, low7=0, per=[]))
for b in range(4):
    for r in P[b]["siteTot"]:
        g = G[r["site"]]
        g["lab"] = r["lab67"] or r["labSS"] or "—"; g["mn"] = r["mn"] or "?"; g["rmw"] = g["rmw"] or bool(r["rmwForm"])
        for k in ("n", "winLd", "inWin6", "inWin12", "noWin", "low7"): g[k] += r[k]
        g["per"].append((r["n"], r["inWin6"] + r["inWin12"], r["noWin"]))
print("## T2 站点 × 窗口归属（四带合并；按「不在任何窗口内」降序）")
print("`窗口内`＝`inWin6+inWin12`（该写的时刻有在途窗口且同槽）；`窗外`＝`noWin`（写时没有任何在途窗口）。")
print("")
print("| 站 | 例程 | 写手指令 | n | 有效装载 | 窗口内 | 窗外 | 低 7 真变化 | 逐带 n/窗内/窗外 |")
print("|---|---|---|---|---|---|---|---|---|")
for s, g in sorted(G.items(), key=lambda kv: (-kv[1]["noWin"], -kv[1]["n"], kv[0])):
    print("| %s | %s | %s%s | %d | %d | %d | %d | %d | %s |" % (
        s, g["lab"], g["mn"] + ("（RMW 形）" if g["rmw"] else ""), "",
        g["n"], g["winLd"], g["inWin6"] + g["inWin12"], g["noWin"], g["low7"],
        " ".join("%d/%d/%d" % t for t in g["per"])))
print()

# ── T3 handler 路由组 × 参数家族（带 0）──────────────────────────────────────
print("## T3 handler 路由组 × 运动参数家族（**只带 0**，发布窗内；`组`＝链＋`$43,x` 索引）")
print("`窗口数`＝该组开括号数；每组列出窗口内实际发生的写：站／前后值分布（`$前>$后`）／落点槽。")
print("")
for r in P[0]["grpRows"][:LIM]:
    print("### 组 `%s` → `%s`（窗口 %d）" % (r["gk"], r["handler"], r["wins"]))
    for fam, d in sorted(r["fams"].items(), key=lambda kv: -kv[1]["win"]):
        sites = ", ".join(sorted(d["sites"].keys()))
        ks = sorted(d["sites"].keys())   # ★该族窗内一笔写都没有时 sites 是空表（组只开窗不写这一族）
        pp = " ".join("%s×%d" % (k, v) for k, v in sorted(d["sites"][ks[0]]["prePost"].items(), key=lambda x: -x[1])[:6]) if ks else "（窗内无该族写）"
        slots = " ".join("s%s:%d" % (k, v) for k, v in sorted(d["slots"].items(), key=lambda x: -x[1]))
        print("- `%s` 窗内 %d 笔｜站 %s｜主站前后值 %s｜槽 %s" % (fam, d["win"], sites, pp, slots))
print()

# ── T4 括号外读 handler 向量表 ───────────────────────────────────────────────
print("## T4 括号外读 handler 向量表的通道（phys 口径，键＝读者逻辑址→被读逻辑址，逐格带档位）")
print(u"这些读发生在两条链的捕获括号**之外**。每格按档位归类：`dummyBr`＝相对跳转跨页时本核多发的丢弃读"
      u"（被读址可由 ROM 字节算出）；`dummyY`＝`lda abs,Y` 跨页丢弃读（pc−3 处＝`b9`）；"
      u"`other`＝两者都不像 ⇒ 由证人 F 硬零。丢弃读**不读表项**，值被丢掉，因此它们不构成「分派器之外还有人在读表」。")
print("")
print("| 链 | 读者→被读 | 档位 | 四带合计 | 逐带 |")
print("|---|---|---|---|---|")
for key, name in (("outRows6", u"C6 表（`ph$080ca` 起）"), ("outRows12", u"C12 表（`ph$180a4` 起）")):
    agg = Counter(); byband = defaultdict(dict)
    for b in range(4):
        for k, r in P[b]["vec"][key].items():
            agg[(k, r["kind"])] += r["n"]; byband[k][b] = r["n"]
    for k in sorted(agg, key=lambda x: -agg[x]):
        print("| %s | `%s` | `%s` | %d | %s |" % (name, k[0], k[1], agg[k],
              "/".join(str(byband[k[0]].get(b, 0)) for b in range(4))))
    tot = sum(agg.values())
    print("| %s | **合计** | other %d／dummy %d | %d | %s |" % (
        name, sum(v for (kk, kd), v in agg.items() if kd == "other"),
        sum(v for (kk, kd), v in agg.items() if kd != "other"), tot,
        per(lambda b, k=key: sum(r["n"] for r in P[b]["vec"][k].values()))))
print()
print(u"档位小计（`other` 四带必须全零＝F 的硬零裁决；`dummy*` 全部由证人 K 用 ROM 实字节逐格复算）：")
print("| 链 | other | dummyBr | dummyY | 合计 |")
print("|---|---|---|---|---|")
for key, name in (("outRows6", "C6"), ("outRows12", "C12")):
    c = Counter()
    for b in range(4):
        for k, r in P[b]["vec"][key].items(): c[r["kind"]] += r["n"]
    print("| %s | %d | %d | %d | %d |" % (name, c["other"], c["dummyBr"], c["dummyY"], sum(c.values())))
print()
print("逻辑址旧口径（会把别的 bank 同逻辑址的数据读算进来，不参与任何判据）：")
print("| 链 | 四带笔数 |")
print("|---|---|")
print("| C6 | %s |" % per(lambda b: P[b]["vec"]["outLog6"]))
print("| C12 | %s |" % per(lambda b: P[b]["vec"]["outLog12"]))
