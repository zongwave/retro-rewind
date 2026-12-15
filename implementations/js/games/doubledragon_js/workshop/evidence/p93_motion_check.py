#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b93 判据：bit5 定点干预 × 坐标写回（位移输出）——独立复算，不参与采集，不跑机器。
输入＝tools/p93_bit5_motion.js 的原始事件流；一个 (带,帧预算) 一组，组内恰一条 base，
其余是 ctrl（写回原值的机制对照）与 int（真翻一位）。

十二条判据，每条单独可红；★失败分支必须自带原因读数（"没读到东西的 0"与"读到且干净的 0"
长得一样）。C2/C3/C4/C5/C6/C7/C8/C9/C10 承 p92（同一把刀的观测面不同），新增 C11/C12。

  C1  名册与自检   schema／15 挂点串／4 条变换件体串／JSR$80AD 唯一 caller 与现算期望一致；
                   每组恰一条 base；跑满预算；T 配对通道自检（reentry=0 unclosed=0
                   slotMismatch=0 且 Δ＝乘积恒等 bad=0）——配对漏收口时后面的读数全部作废
  C2  单变量起点   int 与 base 逐条比到首个差异，首差异＝meta 声明的那一次门读
  C3  只动一位     异或恰为 0x20、方向与 op 一致、degen=0、applied=1、落点＝声明落点、放行位随位翻转
  C4  当拍路由翻转 tk0 路由集合＝base 集合按预测增／删被干预槽一条；同拍同槽不重复；其余槽路由不动
  C5  同拍其余槽   tk0 上除被干预槽以外的 g/r/k/**T** 记录逐条相同（别的槽不能被这次干预牵动）
  C6  K 跟随句柄   base 自己的「句柄→同拍内核」二分表预测被翻那条路由带不带内核；混合只记 OBS
  C7  机制中性     ctrl 流必须与 base 流逐条相同、汇总逐字段相同、degen=真
  C8  现场单一性   tk0 状态指纹抹掉被干预位后与 base 相同；★24 位坐标快照在 tk0 及以前逐槽相同，
                   并给出其后首个分岔拍与逐槽分岔拍（只报数不归因）
  C9  原件钉值     每条流登记的带 sha == tapes/ 原件现算 sha，组内一致
  C10 三腿互校     每条流 and20／tya／jsr／路由／门读＝7×拍数／每槽门读＝拍数；int 的 Δ 三腿相等
  C11 ★位移输出    setb5：base 当拍该槽内核 d>0 且有 Δ≠0 的写回 ⇒ int 侧内核与写回一起消失；
                   clrb5：int 侧新内核入口 d=0 ⇒ 不得有写回，d>0 ⇒ 必须有写回（R-MOVE-1 的 d=0 早退）；
                   全带必要条件：每条 arm T 的同 (拍,槽) 都有 d>0 的内核入口
  C12 ★Δ＝乘积恒等 每条流每个 arm T：Δ(24 位带符号) ＝ ±内核算出的 16 位乘积（X 用 $30:$2F、
                   Y 用 $2C:$2B）；前后三字节重组等于 x0/x1／y0/y1；本轴动、另一轴不动

用法: python3 evidence/p93_motion_check.py --dir=/tmp/p93_acc --pass=A [--tapes=tapes] [--out=报告]
"""
import argparse, glob, hashlib, json, os, re, sys

SITES = ("and20=ph$0805f,gate=ph$0805a,hsel=ph$080b0,jsr=ph$08065,ker=ph$09e38,"
         "route=ph$080ad,tya=ph$08063,xm=ph$09f64,xmr=ph$09f7d,xp=ph$09f30,xpr=ph$09f49,"
         "ym=ph$09f7e,ymr=ph$09f97,yp=ph$09f4a,ypr=ph$09f63")
TBODIES = ("xp=ph$09f30/rtsph$09f49,xm=ph$09f64/rtsph$09f7d,"
           "yp=ph$09f4a/rtsph$09f63,ym=ph$09f7e/rtsph$09f97")
CALLERS = ["ph$08065"]
SCHEMA = "dd2-bit5-motion/v1"
EVKIND = ("g", "r", "c", "k", "T")

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p93_acc")
ap.add_argument("--pass", dest="passname", default="A")
ap.add_argument("--tapes", default="tapes")
ap.add_argument("--out", default="")
A = ap.parse_args()

fails, obs, rep = [], [], []


def fail(cid, msg):
    fails.append((cid, msg))


def note(cid, msg):
    obs.append((cid, msg))


def lbl(fp):
    """报告标签剥掉 A_/B_ 档前缀：两跑判据报告必须逐字节可比（P5b92 首版假红教训）。"""
    return re.sub(r"^[A-Za-z]_", "", fp)


def short(o, n=170):
    return json.dumps(o, ensure_ascii=False, sort_keys=True)[:n]


def load(fp):
    lines = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
    meta = next((o for o in lines if o.get("t") == "meta"), None)
    summ = next((o for o in lines if o.get("t") == "sum"), None)
    ev = [o for o in lines if o.get("t") in EVKIND]
    return {"file": os.path.basename(fp), "meta": meta, "sum": summ, "ev": ev}


def mask_bit5(st, slot):
    idx = slot * 2
    hi = int(st[idx], 16) & ~0x2
    return st[:idx] + format(hi, "x") + st[idx + 1:]


def canon(o, slot):
    if o.get("t") == "c":
        o = dict(o)
        o["st"] = mask_bit5(o["st"], slot)
    return o


def at(ev, kind, tk, slot=None):
    return [o for o in ev if o["t"] == kind and o["tk"] == tk and (slot is None or o["s"] == slot)]


def co_slot(co, slot):
    return co[slot * 12:slot * 12 + 12]


def tick_map(ev):
    m = {}
    for o in ev:
        if o["t"] == "c":
            m[o["tk"]] = o
    return m


def axis_of(o):
    return o["ax"][0], (1 if o["ax"].endswith("+") else -1)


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
    runs.append(r)

# ── C1 名册与自检 ────────────────────────────────────────────────────────────
for r in runs:
    mt, sm = r["meta"], r["sum"]
    if mt.get("schema") != SCHEMA:
        fail("C1", lbl(r["file"]) + " schema=" + str(mt.get("schema")) + " 不是 " + SCHEMA)
    if mt.get("sites") != SITES:
        fail("C1", lbl(r["file"]) + " 挂点名册漂移：期望 " + SITES + " 实为 " + str(mt.get("sites")))
    if mt.get("tbodies") != TBODIES:
        fail("C1", lbl(r["file"]) + " 变换件体串漂移：期望 " + TBODIES + " 实为 " + str(mt.get("tbodies")))
    if mt.get("callers80ad") != CALLERS:
        fail("C1", lbl(r["file"]) + " JSR $80AD 静态 caller=" + ",".join(mt.get("callers80ad", []))
             + " 不是唯一 " + ",".join(CALLERS) + "（路由有第二条通道，门→路由不闭合）")
    if sm.get("framesRun") != mt.get("budget"):
        fail("C1", lbl(r["file"]) + " 实跑帧数 " + str(sm.get("framesRun")) + " ≠ 预算 "
             + str(mt.get("budget")) + "（中途掉帧，前缀比对失去可比性）")
    if mt.get("framesFull", 0) < mt.get("budget", 0):
        fail("C1", lbl(r["file"]) + " 预算 " + str(mt.get("budget")) + " 大于带长 "
             + str(mt.get("framesFull")))
    TS = sm.get("transform", {})
    for k, why in (("reentry", "同一变换件未收口又进第二次＝pending 被覆盖，配对通道不可信"),
                   ("unclosed", "跑完仍有未收口 pending＝RTS 钩没配对"),
                   ("slotMismatch", "$19 的槽号与体的变址寄存器 Y 不同源")):
        if TS.get(k, 0) != 0:
            fail("C1", lbl(r["file"]) + " transform." + k + "=" + str(TS.get(k)) + "（" + why + "）")
    if TS.get("prodBad", 0) != 0:
        fail("C1", lbl(r["file"]) + " 采集侧 Δ≠乘积 计数 " + str(TS["prodBad"])
             + "（C12 会逐事件复算；采集与判据同时红＝体的算术读错了）")

groups = {}
for r in runs:
    key = (r["meta"]["tape"], r["meta"]["budget"])
    groups.setdefault(key, {"base": [], "ctrl": [], "int": []})
    m = r["meta"]["mode"]
    if m in groups[key]:
        groups[key][m].append(r)
    else:
        fail("C1", lbl(r["file"]) + " mode=" + str(m) + " 不认识")
for key, g in sorted(groups.items()):
    if len(g["base"]) != 1:
        fail("C1", str(key) + " 组内 base 条数=" + str(len(g["base"])) + "（必须恰有一条）")
    for kind in ("ctrl", "int"):
        if not g[kind]:
            note("C1", str(key) + " 组内没有 " + kind + " 跑（这组的 " + kind + " 腿没用上）")

# ── C9 原件钉值 ──────────────────────────────────────────────────────────────
sha_cache = {}
for key, g in sorted(groups.items()):
    tp = os.path.join(A.tapes, key[0] + ".json")
    if not os.path.exists(tp):
        fail("C9", key[0] + " 的原件 " + tp + " 读不到（现算不了 sha）")
        continue
    want = sha_cache.get(tp) or hashlib.sha256(open(tp, "rb").read()).hexdigest()
    sha_cache[tp] = want
    for kind in ("base", "ctrl", "int"):
        for r in g[kind]:
            if r["meta"].get("srcSha256") != want:
                fail("C9", lbl(r["file"]) + " 登记的带 sha " + str(r["meta"].get("srcSha256"))[:16]
                     + " ≠ 现算 " + want[:16] + "（换带＝换读数）")

# ── C10 三腿互校（每条流各自成立）＋ C11 全带必要条件 ＋ C12 Δ 恒等 ─────────
for r in runs:
    sm, tn = r["sum"], r["meta"]["tape"]
    G, MK, RS, KS, TS = sm["gate"], sm["markers"], sm["routes"], sm["kernel"], sm["transform"]
    tag = tn + "/" + lbl(r["file"])
    if MK["and20"] != G["bit7"]["1"]:
        fail("C10", tag + " 分支腿 ph$0805F 执行 " + str(MK["and20"]) + " ≠ bit7=1 门读 "
             + str(G["bit7"]["1"]) + "（BPL 落穿数与位读数分家）")
    if MK["tya"] != G["passPred"] or MK["jsr"] != G["passPred"]:
        fail("C10", tag + " 分支腿 tya/jsr " + str(MK["tya"]) + "/" + str(MK["jsr"])
             + " ≠ 预测放行 " + str(G["passPred"]) + "（BNE 落穿、JSR 与位读数分家）")
    if RS["n"] != G["passPred"]:
        fail("C10", tag + " 路由 " + str(RS["n"]) + " ≠ 预测放行 " + str(G["passPred"])
             + "（放行没走到路由，或路由有旁路）")
    if G["n"] != 7 * sm["ticks"]:
        fail("C10", tag + " 门读 " + str(G["n"]) + " ≠ 7×拍数 " + str(sm["ticks"]))
    if G["yOut"] != 0:
        fail("C10", tag + " 有 " + str(G["yOut"]) + " 次门读 Y 越出 0..6（挂点被别的代码走到）")
    bad = {s: c for s, c in G["bySlot"].items() if c != sm["ticks"]}
    if bad:
        fail("C10", tag + " 每槽门读数不都等于拍数 " + str(sm["ticks"]) + "："
             + json.dumps(bad, sort_keys=True))
    if TS["n"] != TS["arm"] + TS["nonArm"]:
        fail("C10", tag + " 变换件入口 " + str(TS["n"]) + " ≠ arm+nonArm "
             + str(TS["arm"]) + "+" + str(TS["nonArm"]))
    # C12 全带逐事件：Δ＝±乘积、三字节重组、本轴动另一轴不动
    nbad = []
    for o in r["ev"]:
        if o["t"] != "T" or not o["arm"]:
            continue
        ax, sign = axis_of(o)
        p16 = ((o["p30"] << 8) | o["p2f"]) if ax == "X" else ((o["p2c"] << 8) | o["p2b"])
        exp = (sign * p16) & 0xFFFFFF
        dv = o["dx"] if ax == "X" else o["dy"]
        oth = o["y1"] - o["y0"] if ax == "X" else o["x1"] - o["x0"]
        b_re = o["b0"] + 256 * o["b1"] + 65536 * o["b2"]
        a_re = o["a0"] + 256 * o["a1"] + 65536 * o["a2"]
        pre, post = (o["x0"], o["x1"]) if ax == "X" else (o["y0"], o["y1"])
        why = []
        if dv != exp:
            why.append("Δ=" + str(dv) + " ≠ ±乘积 " + str(exp))
        if oth != 0:
            why.append("另一轴动了 " + str(oth))
        if b_re != pre or a_re != post:
            why.append("三字节重组 " + str(b_re) + "→" + str(a_re) + " 与 x/y 快照 "
                       + str(pre) + "→" + str(post) + " 不符")
        if why:
            nbad.append("tk" + str(o["tk"]) + " s" + str(o["s"]) + " " + o["ax"] + "："
                        + "；".join(why))
    if nbad:
        fail("C12", tag + " 有 " + str(len(nbad)) + " 次写回不满足 Δ＝±乘积：先 3 条："
             + " ｜ ".join(nbad[:3]))
    # C11 的全带必要条件：arm T ⇒ 同 (拍,槽) 有 d>0 的内核入口
    kmap = {}
    for o in r["ev"]:
        if o["t"] == "k":
            kmap[(o["tk"], o["s"])] = o
    orphan = [o for o in r["ev"] if o["t"] == "T" and o["arm"]
              and not (kmap.get((o["tk"], o["s"])) and kmap[(o["tk"], o["s"])]["d"] > 0)]
    if orphan:
        fail("C11", tag + " 有 " + str(len(orphan)) + " 次写回找不到同拍同槽 d>0 的内核入口"
             "（写回不是从运动内核来的）：先 " + short(orphan[:2], 120))
    n_k_d = sum(1 for o in r["ev"] if o["t"] == "k" and o["d"] > 0)
    rep.append("  " + tn + "/" + lbl(r["file"]) + " mode=" + str(r["meta"]["mode"])
               + " 拍" + str(sm["ticks"]) + " 路由" + str(RS["n"]) + " 内核" + str(KS["n"])
               + "(d>0 " + str(n_k_d) + ") 变换件入口" + str(TS["n"]) + "(arm " + str(TS["arm"])
               + "/非 arm " + str(TS["nonArm"]) + ") 收口" + str(TS["n"] - TS["unclosed"])
               + " Δ≠0 " + str(TS["dNonzero"]) + " Δ=0 " + str(TS["dZero"]))

# ── 逐组：base 对 ctrl / int ─────────────────────────────────────────────────
n_hit_k = n_hit_t = 0
for key, g in sorted(groups.items()):
    if not g["base"]:
        continue
    tn, budget = key
    base = g["base"][0]
    bsum, bev = base["sum"], base["ev"]
    bk = set((o["tk"], o["s"]) for o in bev if o["t"] == "k")
    htab = {}
    for o in bev:
        if o["t"] == "r":
            cell = htab.setdefault(o["h"], [0, 0])
            cell[0] += 1
            if (o["tk"], o["s"]) in bk:
                cell[1] += 1
    mb, zero, mixed = [], [], []
    for h, (n, kk) in sorted(htab.items()):
        (mb if kk == n else zero if kk == 0 else mixed).append(h if kk in (0, n) else (h, kk, n))
    rep.append("  " + tn + " f" + str(budget) + " base 句柄→同拍内核二分表：100% ["
               + ",".join(str(x) for x in mb) + "]｜0% [" + ",".join(str(x) for x in zero)
               + "]｜混合（不预测） " + (",".join(str(x[0]) + ":" + str(x[1]) + "/" + str(x[2])
                                                 for x in mixed) or "无"))

    for c in g["ctrl"]:
        dif = next((i for i in range(min(len(bev), len(c["ev"])))
                    if json.dumps(bev[i], sort_keys=True) != json.dumps(c["ev"][i], sort_keys=True)),
                   None)
        if dif is None and len(bev) != len(c["ev"]):
            dif = min(len(bev), len(c["ev"]))
        if dif is not None:
            fail("C7", tn + " ctrl " + lbl(c["file"]) + " 第 " + str(dif) + " 条事件就与 base 分家："
                 + short(c["ev"][dif] if dif < len(c["ev"]) else {"缺": "事件更少"})
                 + "｜base 侧 " + short(bev[dif] if dif < len(bev) else {"缺": "事件更少"}))
        else:
            rep.append("    ctrl " + lbl(c["file"]) + "：钩子照挂＋原值写回原处 → " + str(len(c["ev"]))
                       + " 条事件（含 T）与 base 逐条相同＝机制中性")
        for f in ("gate", "markers", "routes", "kernel", "transform"):
            if json.dumps(c["sum"][f], sort_keys=True) != json.dumps(bsum[f], sort_keys=True):
                fail("C7", tn + " ctrl " + lbl(c["file"]) + " 汇总 " + f + " 与 base 不等：ctrl "
                     + short(c["sum"][f]) + "｜base " + short(bsum[f]))
        if c["sum"].get("degen") is not True:
            fail("C7", tn + " ctrl " + lbl(c["file"]) + " 的 degen≠真（写回原值本该是空写；applied="
                 + str(c["sum"].get("applied")) + "）")

    for it in g["int"]:
        isum, iev = it["sum"], it["ev"]
        iv = isum.get("iv") or {}
        op = it["meta"]["op"]
        tag = tn + " int[" + op + " s" + str(it["meta"]["slot"]) + "a" + str(it["meta"]["at"]) + "]"
        if not isum.get("applied"):
            fail("C3", tag + " 没落地（该槽门读总数 "
                 + str(isum["gate"]["bySlot"].get(str(it["meta"]["slot"]), 0))
                 + " 条，没到 --at " + str(it["meta"]["at"]) + "）＝空干预不得蒙过")
            continue
        if iv.get("s") != it["meta"]["slot"] or iv.get("i") != it["meta"]["at"]:
            fail("C3", tag + " 落点读数 " + short(iv) + " 与 meta 声明不符")
            continue
        tk0, slot = iv["tk"], iv["s"]
        dif = next((i for i in range(min(len(bev), len(iev)))
                    if json.dumps(canon(bev[i], slot), sort_keys=True)
                    != json.dumps(canon(iev[i], slot), sort_keys=True)), None)
        if dif is None:
            fail("C2", tag + " 整条流与 base 逐条相同（写了位却没有任何后果＝没有可观察内容）")
            continue
        bb, ii = bev[dif], iev[dif]
        if not (bb.get("t") == "g" and ii.get("t") == "g" and bb.get("s") == slot
                and ii.get("s") == slot and ii.get("i") == iv["i"] and bb.get("i") == iv["i"]
                and ii.get("tk") == tk0):
            fail("C2", tag + " 首个差异不是声明的那一次门读（第 " + str(dif) + " 条）：int "
                 + short(ii) + "｜base " + short(bb))
            continue
        rep.append("    " + tag + "：前 " + str(dif) + " 条与 base 逐条相同；首差异＝tk" + str(tk0)
                   + " f" + str(iv.get("f")) + " s" + str(slot) + " 第 " + str(iv["i"])
                   + " 次门读 $" + format(bb["v"], "02x") + "→$" + format(ii["v"], "02x"))
        if (bb["v"] ^ ii["v"]) != 0x20:
            fail("C3", tag + " 门读回读值差的不止 bit5：base $" + format(bb["v"], "02x")
                 + " int $" + format(ii["v"], "02x"))
        exp = {"clrb5": (1, 0), "setb5": (0, 1)}.get(op)
        if exp and (((bb["v"] >> 5) & 1), ((ii["v"] >> 5) & 1)) != exp:
            fail("C3", tag + " 方向反了：op=" + op + " 期望 bit5 " + str(exp[0]) + "→"
                 + str(exp[1]) + "，实为 " + str((bb["v"] >> 5) & 1) + "→" + str((ii["v"] >> 5) & 1))
        if isum.get("degen"):
            fail("C3", tag + " degen=真（写前写后同值＝这拍没翻到位）")
        if bb["p"] != 1 - ii["p"]:
            fail("C3", tag + " 放行位没随 bit5 翻转：base p=" + str(bb["p"]) + " int p=" + str(ii["p"]))
        br, irr = at(bev, "r", tk0), at(iev, "r", tk0)
        dup = [s for s in set(o["s"] for o in irr) if len([o for o in irr if o["s"] == s]) > 1]
        if dup:
            fail("C4", tag + " tk" + str(tk0) + " 同槽重复路由：槽 " + ",".join(str(x) for x in dup))
        got = [o for o in irr if o["s"] == slot]
        if op == "clrb5":
            if len(got) != 1:
                fail("C4", tag + " clrb5 后 tk" + str(tk0) + " 没出现被干预槽的路由（实得 "
                     + str(len(got)) + "）｜base " + short(br) + "｜int " + short(irr))
            elif got[0]["h"] != bb["h"]:
                fail("C4", tag + " 新路由句柄与门读时刻 $43,slot 不符：路由 " + str(got[0]["h"])
                     + " 门读 " + str(bb["h"]))
        elif got:
            fail("C4", tag + " setb5 后 tk" + str(tk0) + " 仍出现被干预槽的路由：" + short(got[0]))
        if [o for o in irr if o["s"] != slot] != [o for o in br if o["s"] != slot]:
            fail("C4", tag + " tk" + str(tk0) + " 其余槽路由被牵动：int "
                 + short([o for o in irr if o["s"] != slot]) + "｜base "
                 + short([o for o in br if o["s"] != slot]))
        for kind in ("g", "r", "k", "T"):
            bm = [o for o in bev if o["t"] == kind and o["tk"] == tk0 and o["s"] != slot]
            im = [o for o in iev if o["t"] == kind and o["tk"] == tk0 and o["s"] != slot]
            if json.dumps(bm, sort_keys=True) != json.dumps(im, sort_keys=True):
                fail("C5", tag + " tk" + str(tk0) + " 其余槽 " + kind + " 记录不等：int "
                     + short(im) + "｜base " + short(bm))
        # C6 句柄表预测内核
        h_new = bb["h"] & 0x7f
        cell = htab.get(h_new)
        ik_now = at(iev, "k", tk0, slot)
        bk_now = at(bev, "k", tk0, slot)
        if not cell:
            note("C6", tag + " 句柄 h" + str(h_new) + " 在 base 里没路由过，没预测根据（int 侧该拍内核 "
                 + str(len(ik_now)) + " 条）")
        else:
            n_all, n_k = cell
            pred = 1 if n_k == n_all else (0 if n_k == 0 else None)
            if pred is None:
                note("C6", tag + " base 句柄表对 h" + str(h_new) + " 混合（" + str(n_k) + "/"
                     + str(n_all) + "），不预测内核")
            else:
                seen = len(ik_now) if op == "clrb5" else len(bk_now)
                who = "int 新路由" if op == "clrb5" else "base 被删路由"
                if seen != pred:
                    fail("C6", tag + " base 句柄表 h" + str(h_new) + " " + str(n_k) + "/" + str(n_all)
                         + " ⇒ 预测内核 " + str(pred) + " 条，实测 " + who + " " + str(seen) + " 条")
                else:
                    n_hit_k += 1
                    rep.append("      C6 " + tag + "：句柄表 h" + str(h_new) + " " + str(n_k) + "/"
                               + str(n_all) + " ⇒ 预测内核 " + str(pred) + "，" + who + " 实测 "
                               + str(seen) + "（命中）")
        # C8 现场单一性＋24 位坐标快照
        bst = tick_map(bev).get(tk0)
        ist = tick_map(iev).get(tk0)
        if bst is None or ist is None:
            fail("C8", tag + " tk" + str(tk0) + " 缺拍首记录")
        else:
            if bst["st"] == ist["st"]:
                rep.append("      C8 " + tag + "：决策拍现场逐字符相同（干预点在指纹采样之后）")
            elif mask_bit5(bst["st"], slot) == mask_bit5(ist["st"], slot):
                rep.append("      C8 " + tag + "：决策拍现场抹掉被干预位后逐字符相同")
            else:
                fail("C8", tag + " tk" + str(tk0) + " 决策拍现场除被干预位以外还有差别：int "
                     + ist["st"] + "｜base " + bst["st"])
            bmap, imap = tick_map(bev), tick_map(iev)
            pre_bad = [t for t in sorted(bmap) if t <= tk0 and t in imap and bmap[t]["co"] != imap[t]["co"]]
            if pre_bad:
                fail("C8", tag + " 决策拍及以前的 24 位坐标快照已分岔（拍 "
                     + ",".join(str(x) for x in pre_bad[:4]) + "）＝干预点之前的坐标状态被动过")
            else:
                rep.append("      C8 " + tag + "：tk0≤" + str(tk0) + " 的七槽 24 位坐标快照与 base 逐槽相同")
            first = None
            for t in sorted(bmap):
                if t <= tk0 or t not in imap:
                    continue
                if bmap[t]["co"] != imap[t]["co"]:
                    first = t
                    break
            per = []
            if first is not None:
                for s in range(7):
                    ft = next((t for t in sorted(bmap)
                               if t > tk0 and t in imap and co_slot(bmap[t]["co"], s) != co_slot(imap[t]["co"], s)), None)
                    if ft is not None:
                        per.append("s" + str(s) + "@tk" + str(ft))
                note("C8", tag + " 坐标快照首个分岔拍 tk" + str(first) + "（f" + str(bmap[first]["f"])
                     + "）；逐槽首分岔 " + " ".join(per) + "｜全带 Δ路由 "
                     + str(sum(1 for o in iev if o["t"] == "r") - sum(1 for o in bev if o["t"] == "r"))
                     + " Δ内核 " + str(isum["kernel"]["n"] - bsum["kernel"]["n"]) + " Δ写回 "
                     + str(isum["transform"]["n"] - bsum["transform"]["n"])
                     + "（超出当拍一条的差额＝机器自己走岔，本批不归因）")
            else:
                note("C8", tag + " 到带尾坐标快照都没分岔（这次干预没留下坐标后果，需看 C11）")
        # ★C11 当拍位移输出对照
        bt = [o for o in at(bev, "T", tk0, slot) if o["arm"]]
        itt = [o for o in at(iev, "T", tk0, slot) if o["arm"]]
        bk0, ik0 = at(bev, "k", tk0, slot), at(iev, "k", tk0, slot)
        if op == "setb5":
            if len(bk0) != 1 or bk0[0]["d"] <= 0:
                fail("C11", tag + " 案例不合格：base 当拍该槽内核入口 " + short(bk0)
                     + "（需要恰一条且 d>0，否则位移本来就不会发生）")
            else:
                nz = [o for o in bt if o["delta"] != 0]
                if not nz:
                    fail("C11", tag + " 案例不合格：base 当拍该槽没有 Δ≠0 的写回（arm T "
                         + str(len(bt)) + " 条全为零位移）＝挡掉的东西没有位移内容")
                elif itt:
                    fail("C11", tag + " setb5 挡住路由后当拍仍有写回 " + str(len(itt))
                         + " 条：" + short(itt[:2], 120))
                elif ik0:
                    fail("C11", tag + " setb5 挡住路由后当拍仍有内核入口：" + short(ik0, 120))
                else:
                    n_hit_t += 1
                    rep.append("      ★C11 " + tag + "：base 当拍内核 d=" + str(bk0[0]["d"])
                               + " 写回 " + str(len(bt)) + " 次（Δ=" + ",".join(str(o["delta"])
                               for o in bt) + "；θ=" + ",".join(format(o["th"], "02x") for o in bt)
                               + "；轴向 " + ",".join(o["ax"] for o in bt) + "）→ int 侧路由／内核／写回全部消失"
                               "＝翻这一位挡掉的是 " + str(len(nz)) + " 次真位移")
        else:
            if bt:
                fail("C11", tag + " clrb5 案例的 base 侧当拍本就有写回：" + short(bt[:2], 120)
                     + "（这一向要的是「原来没运动、放行后有」）")
            if not ik0:
                note("C11", tag + " clrb5 放行后当拍仍没有内核入口（路由到了但不含运动尾）")
            elif ik0[0]["d"] == 0:
                if itt:
                    fail("C11", tag + " 内核入口 d=0 却出现写回 " + str(len(itt))
                         + " 条（与 R-MOVE-1 的 d=0 早退矛盾）：" + short(itt[:2], 120))
                else:
                    rep.append("      C11 " + tag + "：clrb5 放行后当拍出现内核入口但 d=0 ⇒ 无写回"
                               "（这一向没造出位移；与 base 句柄表给出的 d 分布一致）")
            else:
                if not itt:
                    fail("C11", tag + " clrb5 放行后内核 d=" + str(ik0[0]["d"]) + " 却没有写回")
                else:
                    n_hit_t += 1
                    rep.append("      ★C11 " + tag + "：clrb5 放行后当拍新出现内核 d=" + str(ik0[0]["d"])
                               + " 与写回 " + str(len(itt)) + " 次（Δ=" + ",".join(str(o["delta"])
                               for o in itt) + "）＝翻这一位造出了真位移")
        dpass = isum["gate"]["passPred"] - bsum["gate"]["passPred"]
        for nm, v in (("tya", isum["markers"]["tya"] - bsum["markers"]["tya"]),
                      ("jsr", isum["markers"]["jsr"] - bsum["markers"]["jsr"]),
                      ("routes", isum["routes"]["n"] - bsum["routes"]["n"])):
            if v != dpass:
                fail("C10", tag + " Δ" + nm + "=" + str(v) + " ≠ Δ预测放行=" + str(dpass))
        rep.append("      Δ 全带：门读 " + str(isum["gate"]["n"] - bsum["gate"]["n"]) + " 放行 "
                   + str(dpass) + " 路由 " + str(isum["routes"]["n"] - bsum["routes"]["n"])
                   + " 内核 " + str(isum["kernel"]["n"] - bsum["kernel"]["n"]) + " 写回 "
                   + str(isum["transform"]["n"] - bsum["transform"]["n"]) + " 拍数 "
                   + str(isum["ticks"] - bsum["ticks"])
                   + ("（Δ拍数≠0＝时间轴被动过，当拍不可比）" if isum["ticks"] != bsum["ticks"] else ""))

txt = ["[P5b93 判据] 流数=" + str(len(runs)) + " 组数=" + str(len(groups))
       + " 内核预测命中=" + str(n_hit_k) + " 位移输出命中=" + str(n_hit_t)] + rep + \
      ["  [FAIL] " + c + " " + m for c, m in fails] + \
      ["  [OBS] " + c + " " + m for c, m in obs] + \
      ["[总计] FAIL=" + str(len(fails)) + " OBS=" + str(len(obs)) + " 流数=" + str(len(runs))
       + " 组数=" + str(len(groups))]
out = "\n".join(txt) + "\n"
sys.stdout.write(out)
if A.out:
    open(A.out, "w", encoding="utf-8").write(out)
sys.exit(1 if fails else 0)
