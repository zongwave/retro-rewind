#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b94 判据：扫描门字节 `$003C..$0042` 全写手账——独立复算，不参与采集，不跑机器。
输入＝tools/p94_gate3c_ledger.js 的原始事件流；一个 (带,帧预算) 一组，组内恰一条 base，
其余是 ctrl（写回原值的机制对照）与 int（真翻一位）。

十二条判据，每条单独可红；★失败分支必须自带原因读数（"没读到东西的 0"与"读到且干净的 0"
长得一样）。账目类判据(C2/C3/C5/C6/C7)都是"判据自己从事件重算一遍，再与采集器登记的对比"，
所以采集器的汇总代码写错也抓得住；C4 是第三条独立通道（按声明寻址模式重算 ea）。

  C1  名册与声明   schema／range／fields／hooked=rosterN+extra／声明别名族逐字段对上／
                   inRoster·inExtra 标志与站表自洽／跑满预算／boot 清块 7 笔 0xff→0x00 覆盖七槽
  C2  账目闭合     Σ站.n == Σ站.bus == 事件数 == sum.events == sum.resolved；
                   busTotal == events+unresolved；★unresolved 必须 0
  C3  双通道       每个 n>0 站 compiled==1 且 n == hit×factor == pred；Σhit×factor == 事件数；
                   hit<=exec；n==0 但 exec>0 的站只报数（数据区假形未编译的登记在 notCompiled）
  C4  独立 ea 复算 按事件自带 ob+md 与 x/y 重算 ea（z/X/Y/a/A/B 六形态）；J/I 两形态记
                   "不可独立复算"并计数上报（不静默）；重算值必须等于记的 ea 且落在区间内
  C5  位转移自洽   每站 Σb5==n、Σb7==n；由事件重算的转移矩阵 == 站表 trans（含 transN）
  C6  逐字节时间链 由事件重建每个字节的 pre/post 链（违例只允许"干预造成的那一条"）；
                   firstByByte／lastByByte 与重算逐字段相等
  C7  写手集合     bit5／bit7 的置位与清位站集合由事件重算 == sum 登记的（跨站归属一致性）
  C8  干预自洽     int：异或恰 0x20、方向与 op 一致、addr==0x3C+slot、i==声明 at、
                   落地帧<预算；postWindow 由事件重算 == 登记；base：iv 必须为空；
                   ctrl：flipped=0 且事件序列与同组 base 逐条相同（机制中性）
  C9  跨带一致     两带 bit5 置/清、bit7 置/清、bit5 落点字节、rosterOut、unhosted、
                   boot 清块笔数必须两带相等（换带不换机制）
  C10 带身份       现算 tapes/<带>.json 的 sha256 == meta.srcSha256；meta 的带/预算/模式/op/槽/序号
                   与文件名一致；组内 srcSha 一致
  C11 跨批证人     用写手账重建的字节时间线解释 P5b93 已发表工具(base 流)里每一次门读的 v，
                   失配必须 0（同帧有写的读另记为"帧内不定序"，不静默）；int 档再核 p94 与 p93
                   两侧的干预点读数逐字段相同，且干预落地之后该槽门读值都能由时间线解释

用法: python3 evidence/p94_ledger_check.py --dir=/tmp/p94_acc --pass=A [--tapes=tapes]
       [--p93dir=/tmp/p93_acc] [--p93pass=A] [--out=报告]
"""
import argparse, collections, glob, hashlib, json, os, re, sys

SCHEMA = "dd2-gate3c-ledger/v1"
TOOL = "tools/p94_gate3c_ledger.js"
LO, HI = 0x3C, 0x42
EXTRA_PH = "ph$1d7fb"
EXTRA_TXT = "sta $0,X"
EXTRA_HOST = "zp_clear_dd_dead_d7f7"
FIELDS = "w{f,ph,wpc,ea,slot,x,y,pre,post,mn,md,ob,rmw,host,inRoster,inExtra}"
BOOT_CLEAR = 7            # boot 清块对本区间应落 7 笔
NORECALC = ("J", "I")     # 间接寻址：ea 依赖运行时内存，判据不独立复算（只计数上报）

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p94_acc")
ap.add_argument("--pass", dest="passname", default="A")
ap.add_argument("--tapes", default="tapes")
ap.add_argument("--p93dir", default="")
ap.add_argument("--p93pass", default="")   # 跨批证人流的档位前缀；缺省＝与本档同前缀
ap.add_argument("--out", default="")
A = ap.parse_args()

P93PASS = A.p93pass or A.passname   # P5b93 采集器没有 A/B 两档概念：C11 两侧配对时用同一个前缀


def case_of(name):
    """报告里的案例身份：去掉档位前缀（A_/B_），两档 stdout 才能逐字节比。"""
    return re.sub(r"^[A-Za-z]+_", "", name, count=1)

fails, obs, rep = [], [], []


def fail(cid, msg):
    fails.append((cid, msg))


def note(cid, msg):
    obs.append((cid, msg))


def short(o, n=150):
    return json.dumps(o, ensure_ascii=False, sort_keys=True)[:n]


def h5(n):
    return "ph$%05x" % n


def h2(v):
    return "0x%02x" % (v & 0xff)


NAME = re.compile(r"^[A-Za-z]_(base|ctrl|int)_(?:(setb5|clrb5)_)?(.+)_f(\d+)(?:_s(\d+)a(\d+))?\.jsonl$")


def load(fp):
    lines = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
    meta = next((o for o in lines if o.get("t") == "meta"), None)
    summ = next((o for o in lines if o.get("t") == "sum"), None)
    ev = [o for o in lines if o.get("t") == "w"]
    return {"file": os.path.basename(fp), "meta": meta, "sum": summ, "ev": ev}


def ea_recalc(e):
    """通道C：判据按事件自带的寻址模式与操作数独立重算 ea。"""
    md, ob, x, y = e["md"], e["ob"], e["x"], e["y"]
    if md == "z":
        return ob & 0xff
    if md == "X":
        return (ob + x) & 0xff
    if md == "Y":
        return (ob + y) & 0xff
    if md == "a":
        return ob & 0xffff
    if md == "A":
        return (ob + x) & 0xffff
    if md == "B":
        return (ob + y) & 0xffff
    return None


def iv_norm(o):
    """两侧干预现场的归一读数：p94 记 slot，p93 记 s，其余字段同名。"""
    return {"f": o["f"], "slot": o.get("slot", o.get("s")), "i": o["i"],
            "before": o["before"], "after": o["after"], "op": o["op"]}


def timeline(ev, iv):
    """字节 → 该字节被写后的取值时间线 [(frame, post)]；boot/干预都算进去。"""
    init, tl = {}, {}
    for e in ev:
        init.setdefault(e["ea"], e["pre"])
        tl.setdefault(e["ea"], []).append((e["f"], e["post"]))
    if iv and iv.get("flipped", 1):
        a = iv["addr"]
        init.setdefault(a, iv["before"])
        tl[a] = [t for t in tl.get(a, []) if t[0] < iv["f"]] \
            + [(iv["f"], iv["after"])] \
            + [t for t in tl.get(a, []) if t[0] > iv["f"]]
    return init, tl


def read_value(init, tl, byte, f, iv):
    """帧 f 之前该字节应为何值；同帧另有写时另给候选集（帧内次序不确定）。"""
    pre = [v for (ff, v) in tl.get(byte, []) if ff < f]
    if pre:
        base = pre[-1]
    elif byte in init:
        base = init[byte]
    else:
        return None, []
    same = [v for (ff, v) in tl.get(byte, []) if ff == f]
    if iv and iv.get("flipped", 1) and iv["addr"] == byte and iv["f"] == f:
        same = same + [iv["after"]]
    return base, same


files = sorted(glob.glob(os.path.join(A.dir, A.passname + "_*.jsonl")))
if not files:
    sys.stderr.write("目录 " + A.dir + " 里没有 " + A.passname + "_*.jsonl（一条流都没读到）\n")
    sys.exit(2)

runs = []
for fp in files:
    try:
        r = load(fp)
    except Exception as e:
        sys.stderr.write("读不动 " + fp + "：" + repr(e) + "\n")
        sys.exit(2)
    if r["meta"] is None or r["sum"] is None:
        fail("C1", os.path.basename(fp) + " 缺 t=meta 或 t=sum 行（采集器版本不对）")
        continue
    r["site"] = {p["ph"]: p for p in r["sum"].get("perSite", [])}
    runs.append(r)

groups = collections.OrderedDict()
for r in runs:
    mt = r["meta"]
    m = NAME.match(r["file"])
    if m:
        r["name"] = {"mode": m.group(1), "op": m.group(2), "tape": m.group(3),
                     "budget": int(m.group(4)),
                     "slot": int(m.group(5)) if m.group(5) is not None else None,
                     "at": int(m.group(6)) if m.group(6) is not None else None}
    else:
        r["name"] = None
        fail("C10", r["file"] + " 文件名不合 <档>_<模式>_<op?>_<带>_f<预算>[_s<槽>a<序号>].jsonl")
    groups.setdefault(str(mt.get("tape")) + "|" + str(mt.get("budget")), []).append(r)

# ── C1 名册与声明 ────────────────────────────────────────────────────────────
for r in runs:
    mt, sm, tag = r["meta"], r["sum"], r["file"]
    if mt.get("schema") != SCHEMA:
        fail("C1", tag + " schema=" + str(mt.get("schema")) + " 不是 " + SCHEMA)
    if mt.get("tool") != TOOL:
        fail("C1", tag + " 采集器=" + str(mt.get("tool")) + " 不是 " + TOOL)
    if (mt.get("rangeLo"), mt.get("rangeHi")) != (LO, HI):
        fail("C1", tag + " 区间=" + str((mt.get("rangeLo"), mt.get("rangeHi")))
             + " 不是 (0x3c,0x42)")
    if mt.get("fields") != FIELDS:
        fail("C1", tag + " 事件字段串漂移：期望 " + FIELDS + " 实为 " + str(mt.get("fields")))
    if mt.get("extra") != [EXTRA_PH]:
        fail("C1", tag + " 声明别名族=" + short(mt.get("extra")) + " 应为 [" + EXTRA_PH + "]")
    if mt.get("hooked") != (mt.get("rosterN") or 0) + len(mt.get("extra") or []):
        fail("C1", tag + " hooked=" + str(mt.get("hooked")) + " ≠ rosterN+extra="
             + str((mt.get("rosterN") or 0) + len(mt.get("extra") or [])) + "（钩装漏或重复）")
    if sm.get("framesRun") != mt.get("budget"):
        fail("C1", tag + " 实跑帧 " + str(sm.get("framesRun")) + " ≠ 预算 " + str(mt.get("budget")))
    if sm.get("rosterN") != mt.get("rosterN"):
        fail("C1", tag + " sum.rosterN=" + str(sm.get("rosterN")) + " ≠ meta.rosterN="
             + str(mt.get("rosterN")))
    if sm.get("notCompiled", 0) >= mt.get("rosterN", 0):
        fail("C1", tag + " 未编译站 " + str(sm.get("notCompiled")) + " ≥ 名册 "
             + str(mt.get("rosterN")) + "（通道B 基本没跑，双通道恒等失去意义）")
    for ph, p in r["site"].items():
        if p["inExtra"]:
            if ph != EXTRA_PH or p["txt"] != EXTRA_TXT or p["host"] != EXTRA_HOST:
                fail("C1", tag + " 标成别名族的站=" + ph + " " + p["txt"] + " host=" + p["host"]
                     + " 与声明（" + EXTRA_PH + " " + EXTRA_TXT + " host=" + EXTRA_HOST + "）不符")
        if p["inExtra"] and p["inRoster"]:
            fail("C1", tag + " " + ph + " 同时算名册内与别名族（口径重叠）")
        if not p["inExtra"] and not p["inRoster"] and p["n"] > 0:
            fail("C1", tag + " " + ph + " n=" + str(p["n"]) + " 既不在名册也不在声明族（名册外新站）")
    if EXTRA_PH in r["site"]:
        pe = r["site"][EXTRA_PH]
        if pe["inExtra"] != 1 or pe["inRoster"] != 0:
            fail("C1", tag + " 别名族站 " + EXTRA_PH + " 归属标志 inRoster/inExtra="
                 + str((pe["inRoster"], pe["inExtra"])) + " 应为 (0,1)（数据相关变址，静态名册抓不到）")
    for e in r["ev"]:
        p = r["site"].get(h5(e["ph"]))
        if p is None:
            fail("C1", tag + " 事件站 " + h5(e["ph"]) + " 不在站表里")
            continue
        if (e["inRoster"], e["inExtra"]) != (p["inRoster"], p["inExtra"]):
            fail("C1", tag + " " + h5(e["ph"]) + " 事件标志 inRoster/inExtra="
                 + str((e["inRoster"], e["inExtra"])) + " 与站表 "
                 + str((p["inRoster"], p["inExtra"])) + " 不符")
    if sm.get("rosterOut"):
        fail("C1", tag + " 名册外新站=" + short(sm["rosterOut"]) + "（静态名册覆盖不住动态写手）")
    if sm.get("unhosted"):
        fail("C1", tag + " 无宿主归属的写手站=" + short(sm["unhosted"]))
    bc = r["site"].get(EXTRA_PH)
    if bc is None:
        fail("C1", tag + " 找不到 boot 清块站 " + EXTRA_PH + "（复位清零页这条腿没跑）")
    else:
        if bc["n"] != BOOT_CLEAR:
            fail("C1", tag + " boot 清块对本区间落 " + str(bc["n"]) + " 笔，应为 " + str(BOOT_CLEAR))
        bad = [k for k, v in bc["trans"].items() if v != BOOT_CLEAR and k != "0xff->0x00"]
        if bad or sum(bc["trans"].values()) != BOOT_CLEAR:
            fail("C1", tag + " boot 清块转移=" + short(bc["trans"]) + " 不是 7 笔 0xff->0x00")
        if len(bc["slots"]) != HI - LO + 1:
            fail("C1", tag + " boot 清块只覆盖 " + str(len(bc["slots"])) + " 个槽字节，应为 7")

# ── C2 账目闭合 ──────────────────────────────────────────────────────────────
for r in runs:
    sm, tag = r["sum"], r["file"]
    sn = sum(p["n"] for p in sm["perSite"])
    sb = sum(p["bus"] for p in sm["perSite"])
    if not (sn == sb == len(r["ev"]) == sm["events"] == sm["resolved"]):
        fail("C2", tag + " 账目不闭合 Σ站.n=" + str(sn) + " Σ站.bus=" + str(sb) + " 事件="
             + str(len(r["ev"])) + " events=" + str(sm["events"]) + " resolved=" + str(sm["resolved"]))
    if sm["busTotal"] != sm["events"] + sm["unresolved"]:
        fail("C2", tag + " busTotal=" + str(sm["busTotal"]) + " ≠ events+unresolved="
             + str(sm["events"] + sm["unresolved"]))
    if sm["unresolved"] != 0:
        fail("C2", tag + " 未反解写入 " + str(sm["unresolved"]) + " 笔（有写手没能归属到指令起始 PC）："
             + short(sm.get("unresEx", []), 200))
    if sm["sitesActive"] != len([p for p in sm["perSite"] if p["n"] > 0]):
        fail("C2", tag + " sitesActive=" + str(sm["sitesActive"]) + " ≠ 站表里 n>0 的站数")

# ── C3 双通道恒等 ────────────────────────────────────────────────────────────
for r in runs:
    sm, tag = r["sum"], r["file"]
    tot = 0
    for p in sm["perSite"]:
        if p["n"] == 0:
            if p["exec"] > 0:
                note("C3", tag + " 站 " + p["ph"] + " 执行 " + str(p["exec"])
                     + " 次但 ea 从没落进区间（只报数）")
            continue
        tot += p["hit"] * p["factor"]
        if p["compiled"] != 1:
            fail("C3", tag + " 站 " + p["ph"] + " n=" + str(p["n"]) + " 但 compiled=0（通道B 没跑过）")
        if p["factor"] != (2 if p["rmw"] else 1):
            fail("C3", tag + " 站 " + p["ph"] + " factor=" + str(p["factor"])
                 + " 与形态 " + p["mn"] + " 不符（RMW=2／存储=1）")
        if p["n"] != p["pred"] or p["pred"] != p["hit"] * p["factor"]:
            fail("C3", tag + " 站 " + p["ph"] + " 通道A n=" + str(p["n"]) + " 通道B pred="
                 + str(p["pred"]) + "=hit " + str(p["hit"]) + "×factor " + str(p["factor"]) + " 不等")
        if p["hit"] > p["exec"]:
            fail("C3", tag + " 站 " + p["ph"] + " 命中 " + str(p["hit"]) + " > 执行 " + str(p["exec"]))
    if tot != len(r["ev"]):
        fail("C3", tag + " Σ通道B=" + str(tot) + " ≠ 通道A 事件数 " + str(len(r["ev"])))

# ── C4 独立 ea 复算 ─────────────────────────────────────────────────────────
for r in runs:
    tag, nnr = r["file"], 0
    for e in r["ev"]:
        if e["md"] in NORECALC:
            nnr += 1
            continue
        got = ea_recalc(e)
        if got != e["ea"]:
            fail("C4", tag + " 帧" + str(e["f"]) + " " + h5(e["ph"]) + " " + e["mn"] + " md="
                 + e["md"] + " ob=" + hex(e["ob"]) + " x=" + hex(e["x"]) + " y=" + hex(e["y"])
                 + " 重算 ea=" + hex(got if got is not None else -1) + " ≠ 记的 " + hex(e["ea"]))
        if not (LO <= e["ea"] <= HI):
            fail("C4", tag + " " + h5(e["ph"]) + " 记的 ea=" + hex(e["ea"]) + " 不在区间内")
        if e["slot"] != e["ea"] - LO:
            fail("C4", tag + " 帧" + str(e["f"]) + " " + h5(e["ph"]) + " slot=" + str(e["slot"])
                 + " 与 ea=" + hex(e["ea"]) + " 不是同一字节（slot 应＝ea-0x3C）")
    if nnr:
        note("C4", tag + " 间接寻址（" + "/".join(NORECALC) + "）事件 " + str(nnr)
             + " 条：ea 依赖运行时内存，判据不独立复算，只由通道A＋通道B 互校")

# ── C5 位转移自洽 ────────────────────────────────────────────────────────────
for r in runs:
    tag = r["file"]
    agg = collections.defaultdict(lambda: collections.Counter())
    for e in r["ev"]:
        agg[h5(e["ph"])]["b7%d%d" % ((e["pre"] >> 7) & 1, (e["post"] >> 7) & 1)] += 1
        agg[h5(e["ph"])]["b5%d%d" % ((e["pre"] >> 5) & 1, (e["post"] >> 5) & 1)] += 1
        agg[h5(e["ph"])]["tr"] += 1
        agg[h5(e["ph"])][h2(e["pre"]) + "->" + h2(e["post"])] += 1
    for ph, p in r["site"].items():
        if p["n"] == 0:
            continue
        a = agg[ph]
        if sum(int(v) for v in p["b5"].values()) != p["n"] or sum(int(v) for v in p["b7"].values()) != p["n"]:
            fail("C5", tag + " " + ph + " Σb5=" + str(sum(p["b5"].values())) + " Σb7="
                 + str(sum(p["b7"].values())) + " ≠ n=" + str(p["n"]))
        for k, v in p["b5"].items():
            if a["b5" + k] != v:
                fail("C5", tag + " " + ph + " bit5 转移 " + k + " 登记 " + str(v)
                     + " 重算 " + str(a[k + "_b5"]))
        for k, v in p["b7"].items():
            if a["b7" + k] != v:
                fail("C5", tag + " " + ph + " bit7 转移 " + k + " 登记 " + str(v)
                     + " 重算 " + str(a[k + "_b7"]))
        mine = {k: c for k, c in a.items() if "->" in k and not k.startswith("b5")
                and not k.startswith("b7") and k != "tr"}
        if mine != p["trans"] or p["transN"] != len(p["trans"]):
            fail("C5", tag + " " + ph + " 值转移矩阵重算 " + short(mine, 160) + " ≠ 登记 "
                 + short(p["trans"], 160) + "（transN=" + str(p["transN"]) + "）")

# ── C6 逐字节时间链 ─────────────────────────────────────────────────────────
for r in runs:
    tag, sm = r["file"], r["sum"]
    iv = sm.get("iv")
    last, first, lastph = {}, {}, {}
    viol = []
    for e in r["ev"]:
        k = h2(e["ea"])
        if k not in first:
            first[k] = {"f": e["f"], "ph": h5(e["ph"]), "pre": h2(e["pre"])}
        if k in last and last[k] != e["pre"]:
            viol.append({"f": e["f"], "ea": k, "want": h2(last[k]), "got": h2(e["pre"])})
        last[k] = e["post"]
        lastph[k] = {"ph": h5(e["ph"]), "f": e["f"], "pre": h2(e["pre"]), "post": h2(e["post"])}
    expl, bad = 0, []
    for v in viol:
        ok = (iv and iv.get("flipped", 1) and v["ea"] == h2(iv["addr"]) and v["f"] > iv["f"]
              and v["want"] == h2(iv["before"]) and v["got"] == h2(iv["after"]))
        if ok:
            expl += 1
        else:
            bad.append(v)
    if bad:
        fail("C6", tag + " 时间链断裂 " + str(len(bad)) + " 处（不是干预能解释的那种）：" + short(bad[:3]))
    if len(viol) != sm["chainBad"] or sm["chainBad"] != expl:
        fail("C6", tag + " 链断裂重算 " + str(len(viol)) + " 登记 " + str(sm["chainBad"])
             + " 其中能由干预解释 " + str(expl) + "（应全等）")
    if sm["chainBadEx"] and short(sm["chainBadEx"], 300) != short(viol[:len(sm["chainBadEx"])], 300):
        fail("C6", tag + " 登记的链断裂样例 " + short(sm["chainBadEx"], 200) + " 与重算 "
             + short(viol[:len(sm["chainBadEx"])], 200) + " 不符")
    if first != sm["firstByByte"]:
        d = {k: (first.get(k), sm["firstByByte"].get(k)) for k in set(first) | set(sm["firstByByte"])
             if first.get(k) != sm["firstByByte"].get(k)}
        fail("C6", tag + " firstByByte 与重算不符：" + short(d, 240))
    if lastph != sm["lastByByte"]:
        d = {k: (lastph.get(k), sm["lastByByte"].get(k)) for k in set(lastph) | set(sm["lastByByte"])
             if lastph.get(k) != sm["lastByByte"].get(k)}
        fail("C6", tag + " lastByByte 与重算不符：" + short(d, 240))
    miss = [h2(b) for b in range(LO, HI + 1) if h2(b) not in first]
    if miss:
        fail("C6", tag + " 区间内有字节整带没被写过：" + ",".join(miss) + "（写手账对全区间不成立）")

# ── C7 写手集合 ──────────────────────────────────────────────────────────────
for r in runs:
    tag = r["file"]
    st = collections.defaultdict(lambda: {"b5s": set(), "b5c": set(), "b7s": set(), "b7c": set()})
    for e in r["ev"]:
        k = h5(e["ph"])
        if ((e["pre"] >> 5) & 1, (e["post"] >> 5) & 1) == (0, 1):
            st[tag]["b5s"].add(k)
        if ((e["pre"] >> 5) & 1, (e["post"] >> 5) & 1) == (1, 0):
            st[tag]["b5c"].add(k)
        if ((e["pre"] >> 7) & 1, (e["post"] >> 7) & 1) == (0, 1):
            st[tag]["b7s"].add(k)
        if ((e["pre"] >> 7) & 1, (e["post"] >> 7) & 1) == (1, 0):
            st[tag]["b7c"].add(k)
    a = st[tag]
    r["wset"] = a
    for nm, mine, reg in (("bit5.set", a["b5s"], [s.split(" ")[0] for s in r["sum"]["bit5"]["set"]]),
                          ("bit5.clear", a["b5c"], [s.split(" ")[0] for s in r["sum"]["bit5"]["clear"]]),
                          ("bit7.set", a["b7s"], [s.split(" ")[0] for s in r["sum"]["bit7"]["set"]]),
                          ("bit7.clear", a["b7c"], [s.split(" ")[0] for s in r["sum"]["bit7"]["clear"]])):
        if mine != set(reg):
            fail("C7", tag + " " + nm + " 事件重算 " + ",".join(sorted(mine) ) + " ≠ 登记 "
                 + ",".join(sorted(set(reg))))
    # bit5 动过的字节：boot 清块（0xff→0x00）会一位不差地把七个字节全清一遍，另算一条读数
    r["b5bytesBoot"] = sorted({h2(e["ea"]) for e in r["ev"]
                               if ((e["pre"] >> 5) & 1) != ((e["post"] >> 5) & 1)})
    r["b5bytes"] = sorted({h2(e["ea"]) for e in r["ev"] if ((e["pre"] >> 5) & 1) != ((e["post"] >> 5) & 1)
                           and h5(e["ph"]) != EXTRA_PH})

# ── C8 干预自洽＋机制中性 ───────────────────────────────────────────────────
for key, grp in groups.items():
    base = [r for r in grp if r["meta"]["mode"] == "base"]
    if len(base) != 1:
        fail("C8", key + " 组内 base 条数=" + str(len(base)) + "（必须恰有一条，中性与时间线都要用它）")
        continue
    B = base[0]
    for r in grp:
        mt, sm, tag = r["meta"], r["sum"], r["file"]
        iv = sm.get("iv")
        if mt["mode"] == "base":
            if iv is not None or sm.get("postWindowWritesToIVByte"):
                fail("C8", tag + " base 档不该有干预记录：iv=" + short(iv) + " postWindow="
                     + short(sm.get("postWindowWritesToIVByte")))
            continue
        if iv is None:
            fail("C8", tag + " " + mt["mode"] + " 档 iv 为空＝干预没落地（落点或门读序号错）")
            continue
        if iv["addr"] != LO + iv["slot"] or iv["slot"] != mt["slot"] or iv["i"] != mt["at"]:
            fail("C8", tag + " 干预现场 " + short(iv) + " 与声明 slot=" + str(mt["slot"])
                 + " at=" + str(mt["at"]) + " 不符（addr 应为 0x3C+slot）")
        if iv["f"] >= mt["budget"]:
            fail("C8", tag + " 干预落地帧 " + str(iv["f"]) + " ≥ 预算 " + str(mt["budget"]) + "（没跑到）")
        if iv["op"] != mt["op"]:
            fail("C8", tag + " iv.op=" + str(iv["op"]) + " ≠ meta.op=" + str(mt["op"]))
        if mt["mode"] == "int":
            if iv["before"] ^ iv["after"] != 0x20:
                fail("C8", tag + " 干预前后 " + h2(iv["before"]) + "→" + h2(iv["after"])
                     + " 异的不是 bit5")
            want = (0, 1) if mt["op"] == "setb5" else (1, 0)
            if ((iv["before"] >> 5) & 1, (iv["after"] >> 5) & 1) != want:
                fail("C8", tag + " 干预方向 " + str(((iv["before"] >> 5) & 1, (iv["after"] >> 5) & 1))
                     + " 与 op=" + mt["op"] + " 不符")
            if iv.get("flipped", 1) != 1:
                fail("C8", tag + " int 档 flipped=" + str(iv.get("flipped")) + "（真干预必须落地）")
        else:
            if iv["before"] != iv["after"] or iv.get("flipped", 0) != 0 or iv.get("degen") != 1:
                fail("C8", tag + " ctrl 档应写回原值：iv=" + short(iv))
            if [dict(e) for e in r["ev"]] != [dict(e) for e in B["ev"]]:
                fail("C8", tag + " ctrl 事件序列与同组 base 不同（挂探针本身就动了机器）")
            if {k: v for k, v in sm.items() if k not in ("mode", "op", "slot", "at", "iv")} \
                    != {k: v for k, v in B["sum"].items() if k not in ("mode", "op", "slot", "at", "iv")}:
                fail("C8", tag + " ctrl 汇总与同组 base 不同（中性对照失败）")
        pw = collections.Counter()
        for e in r["ev"]:
            if e["f"] > iv["f"] and e["ea"] == iv["addr"]:
                pw[h5(e["ph"])] += 1
        if dict(pw) != sm.get("postWindowWritesToIVByte", {}):
            fail("C8", tag + " 干预落地后该字节写手重算 " + short(dict(pw)) + " ≠ 登记 "
                 + short(sm.get("postWindowWritesToIVByte")))

# ── C9 跨带一致 ─────────────────────────────────────────────────────────────
def wkey(r, nm):
    return frozenset(r["wset"][nm])


glist = [(k, [r for r in v if r["meta"]["mode"] == "base"]) for k, v in groups.items()]
glist = [(k, v[0]) for k, v in glist if v]
if len(glist) >= 2:
    for nm in ("b5s", "b5c", "b7s", "b7c"):
        vals = {k: wkey(r, nm) for k, r in glist}
        if len(set(vals.values())) != 1:
            fail("C9", nm + " 写手集合跨带不等：" + "; ".join(k + "=" + ",".join(sorted(v))
                                                              for k, v in vals.items()))
    for nm, lab in (("b5bytes", "运行期 bit5 落点字节"), ("b5bytesBoot", "含 boot 清块的 bit5 落点字节")):
        vals = {k: tuple(r[nm]) for k, r in glist}
        if len(set(vals.values())) != 1:
            fail("C9", lab + "跨带不等：" + short(vals))
    vals = {k: (len(r["sum"]["rosterOut"]), len(r["sum"]["unhosted"]),
                r["site"][EXTRA_PH]["n"] if EXTRA_PH in r["site"] else -1) for k, r in glist}
    if len(set(vals.values())) != 1:
        fail("C9", "名册外新站数／无宿主站数／boot 清块笔数跨带不等：" + short(vals))
    rep.append("  C9 跨带一致：" + "、".join(k for k, _ in glist)
               + " 的 bit5 置/清=" + ",".join(sorted(wkey(glist[0][1], "b5s")))
               + "/" + ",".join(sorted(wkey(glist[0][1], "b5c")))
               + " bit7 置/清=" + ",".join(sorted(wkey(glist[0][1], "b7s")))
               + "/" + ",".join(sorted(wkey(glist[0][1], "b7c")))
               + " 运行期 bit5 落点字节=" + ",".join(glist[0][1]["b5bytes"])
               + "（含 boot 清块则=" + ",".join(glist[0][1]["b5bytesBoot"]) + "）各带相同")
else:
    fail("C9", "只有 " + str(len(glist)) + " 个带做了 base，跨带一致性没对照（跑名册缺带）")

# ── C10 带身份 ──────────────────────────────────────────────────────────────
sha_cache = {}
for r in runs:
    mt, tag = r["meta"], r["file"]
    tp = os.path.join(A.tapes, str(mt.get("tape")) + ".json")
    if not os.path.exists(tp):
        fail("C10", tag + " 读不到带原件 " + tp + "（带身份无从核对）")
        continue
    if tp not in sha_cache:
        sha_cache[tp] = hashlib.sha256(open(tp, "rb").read()).hexdigest()
    if sha_cache[tp] != mt.get("srcSha256"):
        fail("C10", tag + " 带原件现算 sha=" + sha_cache[tp][:16] + "… ≠ 登记 "
             + str(mt.get("srcSha256"))[:16] + "…（换带＝换读数）")
    n = r.get("name")
    if n:
        exp = (n["mode"], "-" if n["mode"] == "base" else n["op"], n["tape"], n["budget"],
               n["slot"] if n["mode"] != "base" else None,
               n["at"] if n["mode"] != "base" else None)
        got = (mt.get("mode"), mt.get("op"), mt.get("tape"), mt.get("budget"),
               mt.get("slot") if mt.get("mode") != "base" else None,
               mt.get("at") if mt.get("mode") != "base" else None)
        if exp != got:
            fail("C10", tag + " 文件名给 " + short(exp) + " 流内 meta 给 " + short(got)
                 + "（名册与读数分家）")

# ── C11 跨批证人（P5b93 的门读）─────────────────────────────────────────────
if A.p93dir:
    P93 = "dd2-bit5-motion/v1"
    for key, grp in groups.items():
        tape, budget = key.split("|")
        p93base = os.path.join(A.p93dir, P93PASS + "_base_" + tape + "_f" + budget + ".jsonl")
        B = [r for r in grp if r["meta"]["mode"] == "base"]
        if not os.path.exists(p93base):
            fail("C11", key + " 找不到 P5b93 的 base 流 " + p93base + "（跨批证人缺席）")
            continue
        g93 = [json.loads(l) for l in open(p93base, encoding="utf-8") if l.strip()]
        if next((o for o in g93 if o.get("t") == "meta"), {}).get("schema") != P93:
            fail("C11", p93base + " 不是 " + P93 + " 流")
            continue
        mt93 = next(o for o in g93 if o.get("t") == "meta")
        if int(mt93.get("budget", -1)) != int(budget):
            fail("C11", p93base + " 预算 " + str(mt93.get("budget")) + " ≠ " + budget)
        gate = [o for o in g93 if o.get("t") == "g"]
        init, tl = timeline(B[0]["ev"], None)
        ok = amb = bad = 0
        badex = []
        for o in gate:
            base_v, same = read_value(init, tl, LO + o["s"], o["f"], None)
            if base_v is None:
                bad += 1
                if len(badex) < 3:
                    badex.append({"s": o["s"], "f": o["f"], "why": "该字节写手账里没有初值"})
                continue
            if o["v"] == base_v:
                ok += 1
            elif o["v"] in same:
                amb += 1
            else:
                bad += 1
                if len(badex) < 3:
                    badex.append({"s": o["s"], "f": o["f"], "v": h2(o["v"]),
                                  "帧前": h2(base_v), "同帧": [h2(x) for x in same]})
        if bad:
            fail("C11", tape + " 写手账解释不了 P5b93 的门读 " + str(bad) + "/" + str(len(gate))
                 + " 条：" + short(badex))
        rep.append("  ★C11 " + tape + " 门读 " + str(len(gate)) + " 条：帧前值命中 " + str(ok)
                   + " 同帧有写（帧内次序不定）命中 " + str(amb) + " 失配 0")
        for r in grp:
            if r["meta"]["mode"] != "int":
                continue          # ctrl 的 iv 天然与同点 int 不同（它写回原值），不参与跨批干预对照
            mt = r["meta"]
            f93 = os.path.join(A.p93dir, P93PASS + "_int_" + str(mt["op"]) + "_" + tape
                               + "_f" + budget + "_s" + str(mt["slot"]) + "a" + str(mt["at"]) + ".jsonl")
            if not os.path.exists(f93):
                note("C11", r["file"] + " 在 " + A.p93dir + " 找不到同点 P5b93 int 流（跨批干预对照缺席）")
                continue
            a93 = [json.loads(l) for l in open(f93, encoding="utf-8") if l.strip()]
            iv93 = next(o for o in a93 if o.get("t") == "sum")["iv"]
            iv = r["sum"]["iv"]
            mine = iv_norm(iv)
            theirs = iv_norm(iv93)
            if mine != theirs:
                fail("C11", r["file"] + " 干预现场与 P5b93 不同：p94 " + short(mine) + " p93 "
                     + short(theirs))
            init2, tl2 = timeline(r["ev"], iv)
            ok2 = amb2 = bad2 = 0
            badex2 = []
            for o in a93:
                if o.get("t") != "g" or o["s"] != iv["slot"] or o["f"] < iv["f"]:
                    continue
                bv, same = read_value(init2, tl2, LO + o["s"], o["f"], iv)
                if bv is None:
                    bad2 += 1
                elif o["v"] == bv:
                    ok2 += 1
                elif o["v"] in same:
                    amb2 += 1
                else:
                    bad2 += 1
                    if len(badex2) < 3:
                        badex2.append({"f": o["f"], "v": h2(o["v"]), "帧前": h2(bv),
                                       "同帧": [h2(x) for x in same]})
            if bad2:
                fail("C11", r["file"] + " 干预之后的该槽门读有 " + str(bad2) + " 条写手账解释不了："
                     + short(badex2))
            rep.append("      C11 " + case_of(r["file"]) + " 干预 f" + str(iv["f"]) + " 之后该槽门读 "
                       + str(ok2 + amb2 + bad2) + " 条（帧前值 " + str(ok2) + " 同帧 " + str(amb2)
                       + "）；干预落地后该字节还有人写 "
                       + str(sum(r["sum"]["postWindowWritesToIVByte"].values())) + " 笔")
else:
    fail("C11", "没给 --p93dir＝跨批证人整条缺席（写手账必须能解释已发表的门读读数）")

txt = ["[P5b94 判据] 流数=" + str(len(runs)) + " 组数=" + str(len(groups))] + rep + \
      ["  [FAIL] " + c + " " + m for c, m in fails] + \
      ["  [OBS] " + c + " " + m for c, m in obs] + \
      ["[总计] FAIL=" + str(len(fails)) + " OBS=" + str(len(obs)) + " 流数=" + str(len(runs))
       + " 组数=" + str(len(groups))]
out = "\n".join(txt) + "\n"
sys.stdout.write(out)
if A.out:
    open(A.out, "w", encoding="utf-8").write(out)
sys.exit(1 if fails else 0)
