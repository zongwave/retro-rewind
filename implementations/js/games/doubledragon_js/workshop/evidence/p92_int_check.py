#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b92 判据：扫描门 `$003C,x` bit5 定点干预（独立复算，不参与采集，不跑机器）。
输入＝tools/p92_bit5_intervene.js 的原始事件流；一个 (带,帧预算) 一组，组内必须恰有一条
base，其余是 ctrl（写回原值的机制对照）与 int（真翻一位）。

十条判据，每条单独可红；★失败分支必须自带原因读数（P5b81..91 教训：
"没读到东西的 0"与"读到且干净的 0"长得一样）。

  C1 名册与自检   schema／挂点串／JSR$80AD 唯一 caller 与判据现算期望一致；
                  每组恰一条 base；每个 ctrl/int 都能配到同 (带,预算) 的 base；跑满预算
  C2 单变量起点   int 流与 base 流逐条比到首个差异，首差异必须正是 meta 声明的那一次门读
  C3 只动一位     门读回读值异或恰为 0x20、方向与 op 一致、degen=0、applied=1、落点＝声明落点
  C4 当拍路由翻转 tk_int 上路由集合＝base 集合按预测增／删被干预槽一条；同拍同槽不得重复路由
  C5 同拍其余槽   tk_int 上除被干预槽以外的门读／路由／内核记录逐条相同
  C6 K 跟随句柄   用 base 自己的「句柄→同拍内核」二分表预测被翻的那条路由带不带内核；
                  表对该句柄混合时只记 OBS 不下结论（不拿未闭合的静态 M 当预言）
  C7 机制中性     ctrl 流（钩子照挂、原值写回原处）必须与 base 流逐条相同、汇总计数逐字段相同
  C8 现场单一性   tk_int 的状态指纹与 base 只差被干预那一位（掩码后逐字符相同）；
                  并给出其后首个掩码仍发散的拍与其后的路由／内核差异笔数（发散范围，只报数）
  C9 原件钉值     每条流的 srcSha256 必须等于 tapes/ 里原件的现算 sha256，且组内一致
  C10 三腿互校    每条流：and20＝bit7=1 门读数、tya＝jsr＝预测放行数、路由数＝预测放行数、
                  门读数＝7×拍数、每槽门读数＝拍数；int 相对 base 的 Δ 三条腿必须相等

用法: python3 evidence/p92_int_check.py --dir=/tmp/p92_acc --pass=A [--tapes=tapes] [--out=报告文件]
"""
import argparse, glob, hashlib, json, os, re, sys

SITES = ("and20=ph$0805f,gate=ph$0805a,hsel=ph$080b0,jsr=ph$08065,"
         "ker=ph$09e38,route=ph$080ad,tya=ph$08063")
CALLERS = ["ph$08065"]
SCHEMA = "dd2-bit5-intervene/v1"
SIG_BYTE0 = 0x3c          # 状态指纹第一个字节对应的零页地址（$003C,0）
SIG_LEN = 39              # $3c..$4a(15) + $6c..$73(8) + $19 + $e0 + $30f..$31c(14)

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p92_acc")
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
    """报告里的流标签剥掉 A_/B_ 档前缀：两跑判据报告必须逐字节可比（P5b92 首版把带前缀的
    文件名直接印进 PASS 路径，第④步「两档 stdout 逐字节」自己假红）。"""
    return re.sub(r"^[A-Za-z]_", "", fp)


def short(o, n=170):
    return json.dumps(o, ensure_ascii=False, sort_keys=True)[:n]


def load(fp):
    lines = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
    meta = next((o for o in lines if o.get("t") == "meta"), None)
    summ = next((o for o in lines if o.get("t") == "sum"), None)
    ev = [o for o in lines if o.get("t") in ("g", "r", "c", "k")]
    return {"file": os.path.basename(fp), "meta": meta, "sum": summ, "ev": ev}


def canon(o, slot):
    """比对用的记录形态：状态指纹先抹掉被干预那一位。
    被干预槽＝0 时，拍首指纹（采在干预写之后）本身就带这一位，
    不抹的话「首个差异」会变成指纹而不是门读记录，C2 会把合法干预读成落点错位。"""
    if o.get("t") == "c":
        o = dict(o)
        o["st"] = mask_bit5(o["st"], slot)
    return o


def grp_routes(ev, tk=None):
    out = {}
    for o in ev:
        if o["t"] != "r" or (tk is not None and o["tk"] != tk):
            continue
        out.setdefault(o["tk"], []).append(o)
    return out


def tick_map(ev, kind):
    m = {}
    for o in ev:
        if o["t"] == kind:
            m.setdefault(o["tk"], []).append(o)
    return m


def mask_bit5(st, slot):
    """把状态指纹里 $003C,slot 的 bit5 抹成 0（十六串里第 slot 字节的高半字节 bit1）。"""
    idx = (slot - 0) * 2                    # 指纹首字节＝$003C,0；slot 0..6 连续
    hi = int(st[idx], 16)
    hi &= ~0x2
    return st[:idx] + format(hi, "x") + st[idx + 1:]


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
    mt = r["meta"]
    if mt.get("schema") != SCHEMA:
        fail("C1", lbl(r["file"]) + " schema=" + str(mt.get("schema")) + " 不是 " + SCHEMA)
    if mt.get("sites") != SITES:
        fail("C1", lbl(r["file"]) + " 挂点名册漂移：判据期望 " + SITES + " 实为 " + str(mt.get("sites")))
    if mt.get("callers80ad") != CALLERS:
        fail("C1", lbl(r["file"]) + " JSR $80AD 静态 caller=" + ",".join(mt.get("callers80ad", []))
             + " 不是唯一 " + ",".join(CALLERS) + "（路由存在第二条通道，门→路由不闭合）")
    sm = r["sum"]
    if sm.get("framesRun") != mt.get("budget"):
        fail("C1", lbl(r["file"]) + " 实跑帧数 " + str(sm.get("framesRun")) + " ≠ 预算 "
             + str(mt.get("budget")) + "（中途掉帧，前缀比对失去可比性）")
    if mt.get("framesFull", 0) < mt.get("budget", 0):
        fail("C1", lbl(r["file"]) + " 预算 " + str(mt.get("budget")) + " 大于带长 "
             + str(mt.get("framesFull")))

groups = {}
for r in runs:
    key = (r["meta"]["tape"], r["meta"]["budget"])
    groups.setdefault(key, {"base": [], "ctrl": [], "int": []})
    m = r["meta"]["mode"]
    if m == "base":
        groups[key]["base"].append(r)
    elif m == "ctrl":
        groups[key]["ctrl"].append(r)
    elif m == "int":
        groups[key]["int"].append(r)
    else:
        fail("C1", lbl(r["file"]) + " mode=" + str(m) + " 不认识")
for key, g in sorted(groups.items()):
    if len(g["base"]) != 1:
        fail("C1", str(key) + " 组内 base 条数=" + str(len(g["base"])) + "（必须恰有一条）")
    if not g["base"]:
        continue
    for kind in ("ctrl", "int"):
        if not g[kind]:
            note("C1", str(key) + " 组内没有 " + kind + " 跑（这组的 " + kind + " 腿没用上）")

# ── C9 原件钉值 ──────────────────────────────────────────────────────────────
sha_cache = {}
for key, g in sorted(groups.items()):
    tape = key[0]
    tp = os.path.join(A.tapes, tape + ".json")
    if not os.path.exists(tp):
        fail("C9", tape + " 的原件 " + tp + " 读不到（现算不了 sha）")
        continue
    want = sha_cache.get(tp) or hashlib.sha256(open(tp, "rb").read()).hexdigest()
    sha_cache[tp] = want
    for kind in ("base", "ctrl", "int"):
        for r in g[kind]:
            if r["meta"].get("srcSha256") != want:
                fail("C9", lbl(r["file"]) + " 登记的带 sha " + str(r["meta"].get("srcSha256"))[:16]
                     + " ≠ 现算 " + want[:16] + "（换带＝换读数）")

# ── C10 三腿互校（每条流各自成立）────────────────────────────────────────────
for r in runs:
    sm, tn = r["sum"], r["meta"]["tape"]
    G, MK, RS = sm["gate"], sm["markers"], sm["routes"]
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
        fail("C10", tag + " 门读 " + str(G["n"]) + " ≠ 7×拍数 " + str(sm["ticks"])
             + "（扫描环不是每拍 7 槽整）")
    if G["yOut"] != 0:
        fail("C10", tag + " 有 " + str(G["yOut"]) + " 次门读 Y 越出 0..6（挂点被别的代码走到）")
    bad = {s: c for s, c in G["bySlot"].items() if c != sm["ticks"]}
    if bad:
        fail("C10", tag + " 每槽门读数不都等于拍数 " + str(sm["ticks"]) + "："
             + json.dumps(bad, sort_keys=True))
    if sum(G["bySlot"].values()) != G["n"]:
        fail("C10", tag + " bySlot 求和 " + str(sum(G["bySlot"].values())) + " ≠ 门读 " + str(G["n"]))

# ── 逐组：base 对 ctrl / int ─────────────────────────────────────────────────
n_flip_ok = 0
for key, g in sorted(groups.items()):
    if not g["base"]:
        continue
    tn, budget = key
    base = g["base"][0]
    bsum, bev = base["sum"], base["ev"]
    # base 的「句柄→同拍内核」二分表（C6 的预言来自 base 自己的观测，不来自静态 M）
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
        if kk == n:
            mb.append(h)
        elif kk == 0:
            zero.append(h)
        else:
            mixed.append((h, kk, n))
    rep.append("  " + tn + " f" + str(budget) + " 拍" + str(bsum["ticks"]) + " 门读"
               + str(bsum["gate"]["n"]) + " bit7=1:" + str(bsum["gate"]["bit7"]["1"])
               + " bit5=1:" + str(bsum["gate"]["bit5"]["1"]) + " 放行" + str(bsum["gate"]["passPred"])
               + " 路由" + str(bsum["routes"]["n"]) + " 内核" + str(bsum["kernel"]["n"]))
    rep.append("    base 句柄→同拍内核二分表：100% 带内核 [" + ",".join(str(x) for x in mb)
               + "]｜0% 带内核 [" + ",".join(str(x) for x in zero) + "]｜混合（不下结论） "
               + (",".join(str(x[0]) + ":" + str(x[1]) + "/" + str(x[2]) for x in mixed) or "无"))

    # ── C7 ctrl 机制中性 ────────────────────────────────────────────────────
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
            rep.append("    ctrl " + lbl(c["file"]) + "：钩子照挂＋原值写回原处 → "
                       + str(len(c["ev"])) + " 条事件与 base 逐条相同（机制中性）")
        for f in ("gate", "markers", "routes", "kernel"):
            if json.dumps(c["sum"][f], sort_keys=True) != json.dumps(bsum[f], sort_keys=True):
                fail("C7", tn + " ctrl " + lbl(c["file"]) + " 汇总 " + f + " 与 base 不等：ctrl "
                     + short(c["sum"][f]) + "｜base " + short(bsum[f]))
        if c["sum"].get("degen") is not True:
            fail("C7", tn + " ctrl " + lbl(c["file"]) + " 的 degen≠真（写回原值本该是空写；"
                 "applied=" + str(c["sum"].get("applied")) + "）")

    # ── C2/C3/C4/C5/C6/C8 每个 int ──────────────────────────────────────────
    for it in g["int"]:
        isum, iev = it["sum"], it["ev"]
        iv = isum.get("iv") or {}
        tag = tn + " int[" + str(it["meta"]["op"]) + " s" + str(it["meta"]["slot"]) \
            + "a" + str(it["meta"]["at"]) + "]"
        # C3 前置：干预必须真落地且落在声明位置
        if not isum.get("applied"):
            fail("C3", tag + " 没落地（该槽门读总数 "
                 + str(isum["gate"]["bySlot"].get(str(it["meta"]["slot"]), 0))
                 + " 条，没到 --at " + str(it["meta"]["at"]) + "）＝空干预不得蒙过")
            continue
        if iv.get("s") != it["meta"]["slot"] or iv.get("i") != it["meta"]["at"]:
            fail("C3", tag + " 落点读数 " + short(iv) + " 与 meta 声明不符")
            continue
        tk0 = iv["tk"]
        # C2 单变量起点
        slot = iv["s"]
        dif = next((i for i in range(min(len(bev), len(iev)))
                    if json.dumps(canon(bev[i], slot), sort_keys=True)
                    != json.dumps(canon(iev[i], slot), sort_keys=True)), None)
        if dif is None:
            fail("C2", tag + " 整条流与 base 逐条相同（写了位却没有任何后果＝这次干预没有可观察内容）")
            continue
        bb, ii = bev[dif], iev[dif]
        if not (bb.get("t") == "g" and ii.get("t") == "g" and bb.get("s") == slot
                and ii.get("s") == slot and ii.get("i") == iv["i"] and bb.get("i") == iv["i"]
                and ii.get("tk") == tk0):
            fail("C2", tag + " 首个差异不是声明的那一次门读（第 " + str(dif) + " 条）：int "
                 + short(ii) + "｜base " + short(bb))
            continue
        rep.append("    " + tag + "：前 " + str(dif) + " 条事件与 base 逐条相同；首差异＝tk"
                   + str(tk0) + " f" + str(iv.get("f")) + " s" + str(slot) + " 第 "
                   + str(iv["i"]) + " 次门读 读回 $" + format(bb["v"], "02x") + "→$"
                   + format(ii["v"], "02x"))
        # C3 只动一位
        if (bb["v"] ^ ii["v"]) != 0x20:
            fail("C3", tag + " 门读回读值差的不止 bit5：base $" + format(bb["v"], "02x")
                 + " int $" + format(ii["v"], "02x") + " 异或 $"
                 + format(bb["v"] ^ ii["v"], "02x"))
        b5b, b5i = (bb["v"] >> 5) & 1, (ii["v"] >> 5) & 1
        exp = {"clrb5": (1, 0), "setb5": (0, 1)}.get(it["meta"]["op"])
        if exp and (b5b, b5i) != exp:
            fail("C3", tag + " 方向反了：op=" + str(it["meta"]["op"]) + " 期望 bit5 "
                 + str(exp[0]) + "→" + str(exp[1]) + "，实为 " + str(b5b) + "→" + str(b5i)
                 + "（这一拍本来就没有可翻的样本）")
        if isum.get("degen"):
            fail("C3", tag + " degen=真（写前写后同值＝这拍没翻到位）")
        if bb["p"] != 1 - ii["p"]:
            fail("C3", tag + " 放行位没随 bit5 翻转：base p=" + str(bb["p"]) + " int p="
                 + str(ii["p"]))
        # C4 当拍路由集合
        br = [o for o in bev if o["t"] == "r" and o["tk"] == tk0]
        irr = [o for o in iev if o["t"] == "r" and o["tk"] == tk0]
        dup = [s for s, c in ((s, [o for o in irr if o["s"] == s]) for s in set(o["s"] for o in irr))
               if len(c) > 1]
        if dup:
            fail("C4", tag + " tk" + str(tk0) + " 上同槽重复路由（每拍每槽只该被读一次）：槽 "
                 + ",".join(str(x) for x in dup))
        want = [o for o in br if o["s"] != slot]
        if it["meta"]["op"] == "clrb5":
            got = [o for o in irr if o["s"] == slot]
            if len(got) != 1:
                fail("C4", tag + " clrb5 之后 tk" + str(tk0) + " 没出现被干预槽的路由（实得 "
                     + str(len(got)) + " 条）｜base 该拍路由 " + short(br) + "｜int " + short(irr))
            elif got[0]["h"] != bb["h"]:
                fail("C4", tag + " 新路由的句柄与门读时刻的 $43,slot 不符：路由 h="
                     + str(got[0]["h"]) + " 门读 h=" + str(bb["h"]))
        else:
            got = [o for o in irr if o["s"] == slot]
            if got:
                fail("C4", tag + " setb5 之后 tk" + str(tk0) + " 仍出现被干预槽的路由："
                     + short(got[0]))
        if [o for o in irr if o["s"] != slot] != want:
            fail("C4", tag + " tk" + str(tk0) + " 其余槽路由被牵动：int "
                 + short([o for o in irr if o["s"] != slot]) + "｜base " + short(want))
        # C5 同拍其余槽记录
        for kind in ("g", "r", "k"):
            bmore = [o for o in bev if o["t"] == kind and o["tk"] == tk0 and o["s"] != slot]
            imore = [o for o in iev if o["t"] == kind and o["tk"] == tk0 and o["s"] != slot]
            if json.dumps(bmore, sort_keys=True) != json.dumps(imore, sort_keys=True):
                fail("C5", tag + " tk" + str(tk0) + " 其余槽的 " + kind + " 记录不等：int "
                     + short(imore) + "｜base " + short(bmore))
        # C6 K 跟随句柄
        h_new = bb["h"] & 0x7f
        cell = htab.get(h_new)
        ik_now = [o for o in iev if o["t"] == "k" and o["tk"] == tk0 and o["s"] == slot]
        bk_now = [o for o in bev if o["t"] == "k" and o["tk"] == tk0 and o["s"] == slot]
        if not cell:
            note("C6", tag + " 句柄 h" + str(h_new) + " 在 base 里从没路由过，没有预测根据"
                 "（观测：int 侧该拍内核 " + str(len(ik_now)) + " 条）")
        else:
            n_all, n_k = cell
            pred = 1 if n_k == n_all else (0 if n_k == 0 else None)
            if pred is None:
                note("C6", tag + " base 句柄表对 h" + str(h_new) + " 是混合的（"
                     + str(n_k) + "/" + str(n_all) + "），本批不预测内核")
            else:
                seen_i = len(ik_now) if it["meta"]["op"] == "clrb5" else len(bk_now)
                who = "int 新路由" if it["meta"]["op"] == "clrb5" else "base 被删路由"
                if seen_i != pred:
                    fail("C6", tag + " base 句柄表说 h" + str(h_new) + " " + str(n_k) + "/"
                         + str(n_all) + " ⇒ 预测该拍内核 " + str(pred) + " 条，实测 "
                         + who + " 带内核 " + str(seen_i) + " 条")
                else:
                    n_flip_ok += 1
                    rep.append("      C6 " + tag + "：base 句柄表 h" + str(h_new) + " "
                               + str(n_k) + "/" + str(n_all) + " ⇒ 预测内核 " + str(pred)
                               + " 条，" + who + " 实测 " + str(seen_i) + " 条（命中）")
        # C8 现场单一性＋发散范围
        bst = next((o for o in bev if o["t"] == "c" and o["tk"] == tk0), None)
        ist = next((o for o in iev if o["t"] == "c" and o["tk"] == tk0), None)
        if bst is None or ist is None:
            fail("C8", tag + " tk" + str(tk0) + " 缺状态指纹记录（拍首没读到 slot0 门读？）")
        else:
            if bst["st"] == ist["st"]:
                same = "决策拍现场逐字符相同（干预在 slot0 之后，指纹采在干预之前）"
            elif mask_bit5(bst["st"], slot) == mask_bit5(ist["st"], slot):
                same = "决策拍现场抹掉被干预那一位后逐字符相同"
            else:
                fail("C8", tag + " tk" + str(tk0) + " 决策拍现场除被干预位以外还有差别：int "
                     + ist["st"] + "｜base " + bst["st"])
                same = ""
            if same:
                rep.append("      C8 " + tag + "：" + same)
            bmap, imap = tick_map(bev, "c"), tick_map(iev, "c")
            first = None
            for t in range(tk0 + 1, min(bsum["ticks"], isum["ticks"])):
                if t not in bmap or t not in imap:
                    break
                if mask_bit5(bmap[t][0]["st"], slot) != mask_bit5(imap[t][0]["st"], slot):
                    first = t
                    break
            dr = (sum(1 for o in iev if o["t"] == "r")
                  - sum(1 for o in bev if o["t"] == "r"))
            dk = isum["kernel"]["n"] - bsum["kernel"]["n"]
            if first is None:
                note("C8", tag + " 掩掉被干预位后，tk" + str(tk0) + " 之后直到带尾现场指纹不再发散"
                     "（带内未再发散；这只覆盖指纹覆盖的 39 字节零页）")
            else:
                note("C8", tag + " 掩码后首个现场发散拍 tk" + str(first) + "（f"
                     + str(bmap[first][0]["f"]) + "）＝干预拍的下一拍起机器自己走岔；"
                     "全带 Δ路由 " + str(dr) + " Δ内核 " + str(dk) + "（超出当拍一条的差额＝"
                     "handler 自己随后的状态写，本批不归因）")
        # C10 的 Δ 三腿
        dpass = isum["gate"]["passPred"] - bsum["gate"]["passPred"]
        for nm, v in (("tya", isum["markers"]["tya"] - bsum["markers"]["tya"]),
                      ("jsr", isum["markers"]["jsr"] - bsum["markers"]["jsr"]),
                      ("routes", isum["routes"]["n"] - bsum["routes"]["n"])):
            if v != dpass:
                fail("C10", tag + " Δ" + nm + "=" + str(v) + " ≠ Δ预测放行=" + str(dpass)
                     + "（位读数与分支腿/路由分家）")
        rep.append("      Δ 全带：门读 " + str(isum["gate"]["n"] - bsum["gate"]["n"])
                   + " bit5=1 " + str(isum["gate"]["bit5"]["1"] - bsum["gate"]["bit5"]["1"])
                   + " 放行 " + str(dpass) + " 路由 " + str(isum["routes"]["n"] - bsum["routes"]["n"])
                   + " 内核 " + str(dk) + " 拍数 " + str(isum["ticks"] - bsum["ticks"]))

txt = ["[P5b92 判据] 流数=" + str(len(runs)) + " 组数=" + str(len(groups)) + " 翻转命中 C6="
       + str(n_flip_ok)] + rep + \
      ["  [FAIL] " + c + " " + m for c, m in fails] + \
      ["  [OBS] " + c + " " + m for c, m in obs] + \
      ["[总计] FAIL=" + str(len(fails)) + " OBS=" + str(len(obs)) + " 流数=" + str(len(runs))
       + " 组数=" + str(len(groups))]
out = "\n".join(txt) + "\n"
sys.stdout.write(out)
if A.out:
    open(A.out, "w", encoding="utf-8").write(out)
sys.exit(1 if fails else 0)
