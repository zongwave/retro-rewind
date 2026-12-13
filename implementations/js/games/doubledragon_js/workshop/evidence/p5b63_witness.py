#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b63 证人层：把"写侧台账／读侧对照／区间口径／复位口径／读侧槽轴"各自独立复算一遍。
判据 A 档名↔区间｜B 读侧每根入口↔已发表 p5b62｜C 写侧归属现算｜D 清账恒等（含窗口清单）
     ｜E 窗口×读侧不重叠（含 lo/mid 真读时刻）｜F 区间单调｜G 置位的区间归属｜H 复位口径
     ｜I 两窗对照｜J 边界外非空｜K 读侧槽轴覆盖。
纪律（同 P5b62 W1b）：**本批新立的每个统计都由事件流现算复算**，不拿工具打印的计数器自证。
输入是 runs.sh 的私有目录（$1，缺省 /tmp/p63_run）；缺任一件启动即抛，绝不另找旧产物顶包。
用法: python3 evidence/p5b63_witness.py [runDir]
"""
import json, os, re, sys
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p63_run"
BANDS = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0),
         ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
PROF_RANGE = {"core": (0x446, 0x44c), "adj": (0x446, 0x44f), "edge": (0x446, 0x458)}
# 守卫 lda $0446,X 的**真读时刻**只发生在 lo/mid 两根入口上（log$84c6／log$853c）；
# 另两根 log$8564／log$8587 静态不读 $446,X（p5b62 §表），仍计入"全部根"以作保守对照。
LO_MID_ROOTS = ("log$84c6", "log$853c")
# (档, 带, 窗) 表：runs.sh 与本层共用同一份命名规则，文件名不在第二处手写
RUNS = [("core", 0, "pub"), ("core", 1, "pub"), ("core", 2, "pub"), ("core", 3, "pub"),
        ("core", 0, "wide"), ("adj", 0, "wide"), ("adj", 2, "pub"), ("adj", 3, "pub"),
        ("edge", 0, "wide")]
def tag(p, b, w): return "led_%s%s" % (p, ("%dwide" % b) if w == "wide" else str(b))
fails = []
def need(p):
    if not os.path.isfile(p): raise SystemExit("证人输入缺失：%s ⇒ 先跑 bash evidence/p5b63_runs.sh" % p)
    return p
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def chk(c, m):
    if not c: fails.append(m)
def streams(t):
    return (json.load(open(need(os.path.join(RUN, t + ".json")), encoding="utf-8")),
            readl(need(os.path.join(RUN, t + ".jsonl"))))
def evkey(e):
    """跨档比较用的事件身份：剔除 s（事件序号是每个档自己的计数器，加宽档多捕获事件就会整体平移）。
    首版 F/G 直接 json.dumps 整个事件 ⇒ 带 0/带 2 出现『只有 s 不同』的假失配，本函数即该自纠。"""
    return json.dumps({k: v for k, v in e.items() if k != "s"}, ensure_ascii=False, sort_keys=True)
def recompute(W):
    """置位窗口／清零／残留清零：只从事件流算，与工具的钉互不相干"""
    up = dn = 0; opn = {}; wins = []
    for e in W:
        wasB7, isB7 = (e["pre"] >> 7) & 1, (e["post_v"] >> 7) & 1
        if not wasB7 and isB7:
            up += 1
            if e["addr"] in opn: return None, None, None, "同一字节两次置位无清零 @f%d $%x" % (e["f"], e["addr"])
            opn[e["addr"]] = e["f"]
        elif wasB7 and not isB7:
            dn += 1
            if e["addr"] in opn: wins.append((e["addr"], opn.pop(e["addr"]), e["f"]))
    return up, dn, wins, ("未闭合窗口 " + ",".join("$%x" % a for a in opn) if opn else None)
streams_cache = {}
for prof, b, w in RUNS:
    t = tag(prof, b, w)
    pin, rows = streams(t); streams_cache[t] = (pin, rows)
    W = [r for r in rows if r["t"] == "W"]; R = [r for r in rows if r["t"] == "R"]
    lo, hi = PROF_RANGE[prof]
    # A 档名与区间自洽（换档必须换名册，工具已 fail-closed，这里再核一遍标签）
    chk((pin["range"][0], pin["range"][1]) == (lo, hi),
        "%s A 区间 %s 与档名 %s 不合" % (t, [hex(x) for x in pin["range"]], prof))
    # B 读侧等值：发布窗每根入口计数 == 已发表件 p5b62_base_band$b.byRoot；
    #   放宽窗用 f>=S0 的子集核（同一条机器口径的两个观测窗）
    pub = json.load(open(os.path.join(WS, "evidence", "p5b62_base_band%d.json" % b), encoding="utf-8"))
    S0 = BANDS[b][2]
    Rsub = R if w == "pub" else [r for r in R if r["f"] >= S0]
    got = {}
    for r in Rsub: got[r["root"]] = got.get(r["root"], 0) + 1
    chk(got == pub["byRoot"], "%s B 读侧每根入口 %s 与已发表 %s 不合" % (t, got, pub["byRoot"]))
    chk(pin["readsSlotOut"] == 0, "%s B 有 %d 次根入口的 X 越出七槽扫描域（口径需重看）" % (t, pin["readsSlotOut"]))
    # C 写侧归属：指令起始必须在同名册里（从流现算）
    roster = json.load(open(need(os.path.join(RUN, "w446_static_%s.json" % prof)), encoding="utf-8"))
    RPH = set(s["ph"] for s in roster["stations"])
    miss = [e for e in W if int(e["ip"][3:], 16) not in RPH]
    chk(not miss, "%s C 有 %d 笔写入的指令起始不在名册：%s" % (t, len(miss), [e["ip"] for e in miss[:4]]))
    # D 清账恒等（现算 vs 钉）
    up, dn, wins, err = recompute(W)
    chk(err is None, "%s D %s" % (t, err))
    chk(up == pin["b7set"], "%s D 置位现算 %d 与钉 %d 不合" % (t, up, pin["b7set"]))
    chk(dn == pin["b7clr"], "%s D 清零现算 %d 与钉 %d 不合" % (t, dn, pin["b7clr"]))
    chk(len(wins) == pin["bit7windows"], "%s D 窗口现算 %d 与钉 %d 不合" % (t, len(wins), pin["bit7windows"]))
    orphan = dn - len(wins)
    chk(orphan >= 0, "%s D 清零比闭合窗口还少（窗口没闭合？）" % t)
    wl = sorted([(a, f0, f1) for a, f0, f1 in wins])
    pin_wl = sorted([(w["addr"], w["setF"], w["clrF"]) for w in pin.get("windowList", [])])
    chk(wl == pin_wl, "%s D 窗口清单现算 %s 与钉 %s 不合" % (t, wl, pin_wl))
    # E 窗口与读侧不重叠（守卫从没在门开时读到）
    inw = inw_lm = bad = 0
    inw_lm_f = []
    for addr, f0, f1 in wins:
        for r in R:
            if r["slot"] == addr - 0x446 and f0 <= r.f <= f1:
                inw += 1
                if not r["bit7"]: bad += 1
                if r["root"] in LO_MID_ROOTS:
                    inw_lm += 1; inw_lm_f.append((r["root"], r["f"]))
    chk(inw == pin["windowsWithReads"], "%s E 窗口内读数现算 %d 与钉 %d 不合" % (t, inw, pin["windowsWithReads"]))
    chk(bad == 0, "%s E 窗口内读到 bit7=0 共 %d 次（窗口定义被违例）" % (t, bad))
    chk(inw_lm <= inw, "%s E 窗口内 lo/mid 入口 %d 大于全部根入口 %d" % (t, inw_lm, inw))
    chk(inw_lm == pin.get("windowsWithLmReads"),
        "%s E 窗口内 lo/mid 入口现算 %d 与钉 %s 不合" % (t, inw_lm, pin.get("windowsWithLmReads")))
    chk(inw_lm == 0, "%s E 守卫真读时刻（lo/mid 两根）在 bit7 窗口内进入 %d 次：%s ⇒ 本批结论需改写"
        % (t, inw_lm, inw_lm_f[:4]))
    chk(sum(r["bit7"] for r in R) == pin["readsBit7"], "%s E 读侧 bit7 现算与钉不合" % t)
    chk(pin["openAtEnd"] == 0, "%s E 带尾仍有未闭合窗口 %d" % (t, pin["openAtEnd"]))
    print("%-14s %-9s win=%-9s 写%5d(现算%d) 置位%d 清零%d 残留清零%d 窗口%-2d 窗口内读%d(lo/mid %d) 读%-3d 读bit7=%d 归属漏%d"
          % (t, prof, pin["window"], pin["writes"], len(W), up, dn, orphan, len(wins), inw, inw_lm,
             len(Rsub), sum(r["bit7"] for r in Rsub), len(miss)))
# F 区间单调性：加宽档的事件流筛掉越界地址后，必须与窄档事件流逐字节相同
def wstream(t): return [r for r in streams_cache[t][1] if r["t"] == "W"]
for wide_t, narrow_t, cap in (("led_adj0wide", "led_core0wide", 0x44c),
                              ("led_edge0wide", "led_adj0wide", 0x44f)):
    f = [evkey(e) for e in wstream(wide_t) if e["addr"] <= cap]
    chk(f == [evkey(e) for e in wstream(narrow_t)],
        "F %s 按 addr<=$%x 筛后与 %s 不逐字节相同（两档不是同一口径的加宽）" % (wide_t, cap, narrow_t))
    print("F %-13s(=%d) 按 addr<=$%x 筛 == %-13s(=%d)：%s" % (wide_t, len(wstream(wide_t)), cap,
          narrow_t, len(wstream(narrow_t)), "逐字节相同" if f == [evkey(e) for e in wstream(narrow_t)] else "★不合"))
# G 置位的区间归属：core 档看到的置位事件流必须逐字节等于 adj 档落在 core 区间内的那一部分；
#   adj 多出来的置位必须落在 X∈[0,6] 读不到的字节（$044d 起＝第 8 槽），
#   否则 core 的"读到 bit7 全 0"就是被区间切出来的假结论。
for b in (2, 3):
    pc, _ = streams(tag("core", b, "pub")); pa, Wa = streams(tag("adj", b, "pub"))
    sets_core = [e for e in wstream(tag("core", b, "pub")) if not (e["pre"] & 0x80) and (e["post_v"] & 0x80)]
    sets_adj = [e for e in Wa if e["t"] == "W" and not (e["pre"] & 0x80) and (e["post_v"] & 0x80)]
    sets_in = [e for e in sets_adj if e["addr"] <= 0x44c]
    sets_out = [e for e in sets_adj if e["addr"] > 0x44c]
    chk([evkey(e) for e in sets_core] == [evkey(e) for e in sets_in],
        "G 带%d core 置位事件流与 adj 档区间内置位不逐字节相同" % b)
    chk(pc["b7set"] == len(sets_core) and pa["b7set"] == len(sets_adj),
        "G 带%d 置位现算 core %d/钉 %d、adj %d/钉 %d 不合" % (b, len(sets_core), pc["b7set"], len(sets_adj), pa["b7set"]))
    chk(all(e["addr"] - 0x446 >= 7 for e in sets_out),
        "G 带%d adj 有区间外置位却落在守卫可读字节上：%s ⇒ 区间口径不闭合" % (b, [(hex(e["addr"]), e["f"]) for e in sets_out]))
    print("G 带%d 置位：core=%d／adj=%d（多出 %d 次落在 $044d 起＝第 8 槽起，守卫 lda $0446,X 在 X∈[0,6] 读不到：%s）"
          "⇒ core 的零读数不是被区间切出来的" % (b, len(sets_core), len(sets_adj), len(sets_out),
          ",".join("$%x@f%d:%s" % (e["addr"], e["f"], e["ip"]) for e in sets_out) or "无"))
# H 复位口径
mem = open(os.path.join(WS, "boards", "dd2", "memory.js"), encoding="utf-8").read()
lines = [i + 1 for i, l in enumerate(mem.split("\n")) if re.search(r"fill\s*\(\s*0xff", l, re.I)]
chk(len(lines) >= 1, "H memory.js 找不到 reset 的 fill(0xff) 行＝复位口径没有出处")
for prof, b, w in RUNS:
    pin, _ = streams(tag(prof, b, w))
    chk(set(pin["bootSnap"].values()) == {255}, "H %s boot 快照不是全 0xFF：%s" % (tag(prof, b, w), set(pin["bootSnap"].values())))
    chk(any(str(lines[0]) + ":" in x for x in pin["resetFillLines"]),
        "H %s 登记的复位出处 %s 与本层独立 grep 的第 %d 行不合" % (tag(prof, b, w), pin["resetFillLines"], lines[0]))
print("H 复位口径：memory.js 第 %s 行 fill(0xff)；九个跑的 boot 快照全 0xFF ⇒ bit7 的初值不是原程序写手"
      % ",".join(str(x) for x in lines))
# I 两窗对照：发布窗事件流 == 放宽窗 f>=S0 子集（逐字节）
sub = [e for e in wstream("led_core0wide") if e["f"] >= BANDS[0][2]]
chk(json.dumps(sub, ensure_ascii=False) == json.dumps(wstream("led_core0"), ensure_ascii=False),
    "I 带0 发布窗事件流与放宽窗 f>=3227 子集不逐字节相同")
print("I 带0 两窗：放宽窗写 %d 笔（f<3227 共 %d 笔）／发布窗 %d 笔 ⇒ 发布窗内写入 %d"
      % (len(wstream("led_core0wide")), len(wstream("led_core0wide")) - len(sub), len(sub), len(sub)))
# J 边界外非空：edge 档必须严格多于 adj（名册不声称覆盖整张表）
n_edge = len(wstream("led_edge0wide")); n_adj = len(wstream("led_adj0wide"))
chk(n_edge > n_adj, "J edge 档写入 %d 不严格多于 adj 档 %d ⇒ 边界外非空这条没证人" % (n_edge, n_adj))
print("J 带0 放宽窗：adj($0446..$044f) 写 %d 笔，edge($0446..$0458) 写 %d 笔 ⇒ 区间外非空，本批名册只覆盖 core"
      % (n_adj, n_edge))
# K 读侧槽轴覆盖：四根入口的 X 在本批四带里取过哪些槽 ⇒ 界定"读到 bit7 全 0"到底覆盖谁
for b in (0, 1, 2, 3):
    t = tag("core", b, "pub"); pin, rows = streams_cache[t]
    slots = sorted({r["slot"] for r in rows if r["t"] == "R"})
    chk(slots == sorted(int(k) for k in pin["readsBySlot"]),
        "K %s 读侧槽轴现算 %s 与钉 %s 不合" % (t, slots, sorted(pin["readsBySlot"])))
    chk(slots == [0], "K %s 读侧槽轴扩到 %s ⇒ 『四根入口 X 恒 0』这条口径需改写" % (t, slots))
    lm = len([r for r in rows if r["t"] == "R" and r["root"] in LO_MID_ROOTS])
    print("K 带%d 读侧槽轴=%s（lo/mid 入口 %d 次，其余两根 %d 次）" % (b, slots, lm, len([r for r in rows if r["t"] == "R"]) - lm))
print("K 四条带的四根入口 X 恒为 0 ⇒ 本批『守卫读到 bit7 全 0』只覆盖槽 0（$0446）；"
      "带 2/3 的置位发生在槽 2/3/6，本批没有该槽的守卫读时刻（读站级取证＝下一批）")
print("证人 FAIL=%s" % (json.dumps(fails, ensure_ascii=False) if fails else "[]"))
sys.exit(1 if fails else 0)
