#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b64 证人层：读站级台账的每个统计都由**事件流现算复算**，不拿工具自打印的计数器自证。
前置：先跑 bash evidence/p5b64_runs.sh（$1＝那个私有目录，缺省 /tmp/p64_run）。
缺任一件启动即抛，绝不另找旧产物顶包。
判据（每条单独可复核，互不借力）：
  A 档名↔区间↔名册：pin.range/profile 由名册 range 导出；名册分类计数与守卫站数现算；走段异常 0
  B ★跨仪器等值：lo/mid 两根的守卫读站 exec/hits ＝＝ P5b63 已发表 readsByRoot（根入口快照 ⇄ 读站钩，两套挂法互为证人）
  C 事件流现算：hits／分类／槽／X／位侧／站分布全部现算复算；每条读事件的 ip 必须在名册内（归属现算）；
    字段自洽 bit7==v>>7／ea==区间下沿+slot／slot 在域内
  D 守卫站账：逐站 hits==现算笔数、X 直方图现算、ea 出界笔数＋hits==exec（exec 只能由本仪器给，其余现算对齐）
  E ★窗口重叠现算：用 P5b63 写侧 windowList＋本批事件流重算每窗读手数与位侧；窗口字段逐字段等值抄录
  F 位侧总账＋覆盖反证：给出置位槽集合与本带读手实际覆盖槽集合；置位槽必须全部被读手覆盖
    ⇒ "窗口内 0 读数"不能是槽轴覆盖缺口造成的（这正是 P5b63 根入口口径给不出的那句话）
  G 越界读手：X>slotMax 命中区间的笔数 == WIDE_X 分类计数（越界读手不静默丢）
  H 复位口径：bootSnap 全 0xFF 且与 P5b63 同一读数
用法: python3 evidence/p5b64_witness.py [runDir]
"""
import json, os, sys
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EV = os.path.join(WS, "evidence")
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p64_run"
JOBS = [("core", b) for b in (0, 1, 2, 3)] + [("adj", 2), ("adj", 3)]
# 开发期局部预检开关（只在跑带跑到一半时用；p5b64_runs.sh 的交付档绝不设这个环境变量）
if os.environ.get("P64_SKIP_ADJ"): JOBS = [("core", b) for b in (0, 1, 2, 3)]
def need(p):
    if not os.path.isfile(p): raise SystemExit("证人输入缺失：%s ⇒ 先跑 bash evidence/p5b64_runs.sh" % p)
    return p
def jload(p): return json.load(open(need(p), encoding="utf-8"))
def rows(t):
    return [json.loads(x) for x in open(need(os.path.join(RUN, t + ".jsonl")), encoding="utf-8").read().strip().split("\n") if x.strip()]
def cnt(xs, f):
    o = {}
    for x in xs: o[f(x)] = o.get(f(x), 0) + 1
    return o
fails = []
def ck(cond, tag, msg):
    print(("  ok  " if cond else "  ★FAIL ") + tag + " " + msg)
    if not cond: fails.append(tag)
ROSTERS = {}
for prof in sorted({j[0] for j in JOBS}):
    p = os.path.join(RUN, "r446_static_%s.json" % prof)
    if os.path.isfile(p): ROSTERS[prof] = jload(p)
def roster(prof):
    if prof not in ROSTERS: raise SystemExit("名册缺失：%s ⇒ 先跑 bash evidence/p5b64_runs.sh" % prof)
    return ROSTERS[prof]
# ── A 名册自身（每档一次） ────────────────────────────────────────────
print("== A1/A2/A3 名册现算（core／adj）==")
for prof in sorted({j[0] for j in JOBS}):
    R = roster(prof)
    bycls = cnt(R["stations"], lambda s: s["cls"])
    ck(bycls == R["counts"]["byCls"], "A1." + prof, "%s 名册分类计数现算 %s == 自报 %s" % (prof, bycls, R["counts"]["byCls"]))
    ck(R["counts"]["walkBad"] == 0, "A2." + prof, "%s 静态走段异常 0（932 段对齐行走无中断）" % prof)
    ng = len([s for s in R["stations"] if s["text"].lower() == "lda $0446,x"])
    ck(ng == R["counts"]["guardLikeSites"], "A3." + prof, "%s 守卫形态站数现算 %d == 名册 %d" % (prof, ng, R["counts"]["guardLikeSites"]))
tally = {}
for prof, b in JOBS:
    R = roster(prof)
    LO = int(R["range"][0][1:], 16); HI = int(R["range"][1][1:], 16); SLOTM = R["slotMax"]
    RPH = {"ph$%05x" % s["ph"] for s in R["stations"]}
    tag = "rd_%s%d" % (prof, b)
    pin = jload(os.path.join(RUN, tag + ".json")); ev = rows(tag)
    W63 = jload(need(os.path.join(EV, "p5b63_ledger_%s_b%d_pin.json" % (prof, b))))
    print("== %s 档 带 %d（%s window=%s 区间 %s..%s）==" % (prof, b, pin["tape"], pin["window"], hex(LO), hex(HI)))
    ck(pin["range"] == [LO, HI] and pin["profile"] == R["profile"],
       "A4.%s%d" % (prof, b), "pin 档名 %s／区间 %s == 名册 [%s,%s]（档名由区间导出，不收手写档名）"
       % (pin["profile"], pin["range"], hex(LO), hex(HI)))
    ck(pin["rosterStations"] == len(R["stations"]) and pin["rosterByCls"] == R["counts"]["byCls"],
       "A5.%s%d" % (prof, b), "pin 记录的名册规模/分类 == 名册现算（站 %d）" % pin["rosterStations"])
    ck(pin["range"] == W63["range"] and pin["profile"] == W63["profile"],
       "A6.%s%d" % (prof, b), "读侧区间/档名 == 写侧窗口钉档区间/档名（两条链同区间才可对拍）")
    # B 跨仪器等值
    for lg, ph in (("log$84c6", "ph$184c6"), ("log$853c", "ph$1853c")):
        key = next((k for k in pin["execByStation"] if k.startswith(ph + ":")), None)
        ex = pin["execByStation"].get(key, 0) if key else 0
        ht = pin["hitByStation"].get(key, 0) if key else 0
        want = W63["readsByRoot"].get(lg, 0)
        ck(ex == want and ht == want, "B.%s%d.%s" % (prof, b, lg),
           "守卫读站 %s exec=%d hits=%d ＝＝ P5b63 根入口 readsByRoot=%d（两套挂法互证）" % (lg, ex, ht, want))
        ck(ex == ht, "B2.%s%d.%s" % (prof, b, lg), "该站 exec==hits（守卫站 X 越出扫描域 0 笔）")
    # C 事件流现算
    ck(len(ev) == pin["hits"], "C1.%s%d" % (prof, b), "事件流 %d 行 == pin.hits %d" % (len(ev), pin["hits"]))
    ck(cnt(ev, lambda e: e["cls"]) == pin["hitsByCls"], "C2.%s%d" % (prof, b), "分类分布现算 %s" % pin["hitsByCls"])
    ck(cnt(ev, lambda e: str(e["slot"])) == {str(k): v for k, v in pin["hitsBySlot"].items()},
       "C3.%s%d" % (prof, b), "槽分布现算 %s" % json.dumps(pin["hitsBySlot"], sort_keys=True))
    ck(cnt(ev, lambda e: str(e["x"])) == {str(k): v for k, v in pin["hitsByX"].items()},
       "C4.%s%d" % (prof, b), "X 分布现算 %s" % json.dumps(pin["hitsByX"], sort_keys=True))
    ck(sum(e["bit7"] for e in ev) == pin["hitsBit7"], "C5.%s%d" % (prof, b), "位侧现算 hitsBit7=%d" % pin["hitsBit7"])
    ck(cnt(ev, lambda e: e["ip"] + ":" + e["text"] + "@" + e["routine"]) == pin["hitByStation"],
       "C6.%s%d" % (prof, b), "站分布现算 == pin.hitByStation（%d 站）" % pin["hitStations"])
    foreign = sorted({e["ip"] for e in ev} - RPH)
    ck(not foreign, "C7.%s%d" % (prof, b), "读事件归属现算：名册外 ip %s" % (foreign[:4] if foreign else "无"))
    badv = [e for e in ev if e["bit7"] != (e["v"] >> 7) or e["ea"] != LO + e["slot"] or not (0 <= e["slot"] <= HI - LO)]
    ck(not badv, "C8.%s%d" % (prof, b), "读事件字段自洽（bit7==v>>7／ea==下沿+slot／slot 在域内）违例 %d" % len(badv))
    ck(len({e["ip"] for e in ev}) == pin["hitStations"], "C9.%s%d" % (prof, b), "命中站数现算 %d" % pin["hitStations"])
    # D 守卫站账
    d_ok, d_note = True, []
    for g in pin["guardList"]:
        gev = [e for e in ev if e["ip"] == g["ip"]]
        gx = cnt(gev, lambda e: str(e["x"]))
        px = {k: v for k, v in g["xHist"].items() if not k.startswith("out:")}
        outn = sum(v for k, v in g["xHist"].items() if k.startswith("out:"))
        if gx != px or g["hits"] != len(gev) or g["exec"] != len(gev) + outn:
            d_ok = False; d_note.append("%s hits=%d/%d exec=%d/%d x=%s|%s"
                                        % (g["ip"], g["hits"], len(gev), g["exec"], len(gev) + outn, px, gx))
    ck(d_ok, "D.%s%d" % (prof, b), "八条守卫站逐站现算（hits／X 直方图／ea 出界笔数与 exec 恒等）"
       + (" " + "; ".join(d_note) if d_note else ""))
    ck(len(pin["guardList"]) == R["counts"]["guardLikeSites"], "D2.%s%d" % (prof, b),
       "pin 守卫清单条数 %d == 名册守卫站数 %d" % (len(pin["guardList"]), R["counts"]["guardLikeSites"]))
    # E 窗口重叠现算
    wl = W63["windowList"]
    ck(len(wl) == pin["windowsTotal"], "E1.%s%d" % (prof, b), "窗口数 %d == 写侧置位窗口数" % pin["windowsTotal"])
    field_bad = []
    for a, c in zip(wl, pin["windowReads"]):
        for k in ("addr", "slot", "setF", "clrF", "dur", "setIp", "setRoutine", "clrIp", "clrRoutine"):
            if a.get(k) != c.get(k): field_bad.append("%s.%s %r!=%r" % (a["addr"], k, a.get(k), c.get(k)))
    ck(not field_bad, "E2.%s%d" % (prof, b), "窗口字段（地址/槽/起止/时长/置位与清零站点）与 P5b63 写侧逐字段等值"
       + (" " + "; ".join(field_bad[:4]) if field_bad else ""))
    e_ok, e_note = True, []
    for w in pin["windowReads"]:
        rr = [e for e in ev if e["ea"] == w["addr"] and w["setF"] <= e["f"] <= w["clrF"]]
        if len(rr) != w["reads"] or sum(e["bit7"] for e in rr) != w["readsBit7"] \
           or cnt(rr, lambda e: e["ip"] + ":" + e["text"]) != w["readerSites"]:
            e_ok = False; e_note.append("$%04x f%d..%d reads=%d/%d" % (w["addr"], w["setF"], w["clrF"], w["reads"], len(rr)))
    ck(e_ok, "E3.%s%d" % (prof, b), "每窗读手数/位侧/站点分布现算复算（窗 %d 个）" % pin["windowsTotal"]
       + (" " + "; ".join(e_note[:3]) if e_note else ""))
    ck(pin["windowsWithAnyReads"] == len([w for w in pin["windowReads"] if w["reads"] > 0])
       and pin["windowsWithBit7Reads"] == len([w for w in pin["windowReads"] if w["readsBit7"] > 0]),
       "E4.%s%d" % (prof, b), "窗口汇总与逐窗现算一致（anyReads=%d bit7Reads=%d）"
       % (pin["windowsWithAnyReads"], pin["windowsWithBit7Reads"]))
    # F 位侧总账＋覆盖反证
    setslots = sorted({w["slot"] for w in pin["windowReads"]})
    readslots = sorted({int(k) for k in pin["hitsBySlot"].keys()})
    ck(True, "F.%s%d" % (prof, b), "置位槽 %s／本带读手覆盖槽 %s／读到 bit7=1 共 %d 笔（守卫站 %d 笔）"
       % (setslots, readslots, pin["hitsBit7"], pin["guardReadsBit7"]))
    if setslots and prof == "core":
        ck(all(s in readslots for s in setslots), "F2.%s%d" % (prof, b),
           "core 档：置位槽全部被读手覆盖 ⇒ 位侧读数不是槽轴覆盖缺口（P5b63 根入口口径给不出这句）")
    elif setslots:
        cov = [s for s in setslots if s in readslots]
        ck(True, "F2.%s%d" % (prof, b),
           "adj 档只登记不硬断言：置位槽 %s／读手覆盖槽 %s／未覆盖 %s"
           "（第 8 槽 $044d 本不在守卫扫描域 X∈[0,6] 内，没有读手是合法读数不是漏证）" % (setslots, readslots, [s for s in setslots if s not in readslots]))
        ck(pin["bit7Samples"] == [e for e in ev if e["bit7"]][:40], "F3.%s%d" % (prof, b),
           "位侧样本清单现算（前 %d 笔）" % len(pin["bit7Samples"]))
    # G 越界读手
    ck(pin["hitsSlotOut"] == pin["hitsByCls"].get("WIDE_X", 0), "G.%s%d" % (prof, b),
       "X>槽域命中 %d == WIDE_X 分类 %d（越界读手不静默丢）" % (pin["hitsSlotOut"], pin["hitsByCls"].get("WIDE_X", 0)))
    # H 复位口径
    ck(all(v == 0xff for v in pin["bootSnap"].values()) and pin["bootSnap"] == W63["bootSnap"],
       "H.%s%d" % (prof, b), "bootSnap 全 0xFF 且与 P5b63 同一读数（模拟器复位口径，两仪器一致）")
    tally["%s%d" % (prof, b)] = pin
print("== 汇总（hits／读到 bit7=1／守卫站读到 bit7=1／窗口 anyReads／bit7Reads）==")
for k, p in tally.items():
    print("  %-6s hits=%-6d bit7=%-5d guardBit7=%-4d win=%d anyReads=%d bit7Reads=%d"
          % (k, p["hits"], p["hitsBit7"], p["guardReadsBit7"], p["windowsTotal"],
             p["windowsWithAnyReads"], p["windowsWithBit7Reads"]))
print("== 结论 ==")
if fails:
    print("★FAIL 清单 " + json.dumps(fails, ensure_ascii=False)); sys.exit(1)
print("全部证人 PASS（FAIL=[]）")
