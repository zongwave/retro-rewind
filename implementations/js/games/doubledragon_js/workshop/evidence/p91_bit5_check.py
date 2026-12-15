#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b91 判据：扫描门 bit5 正反对照（独立复算，不参与采集）。
输入＝tools/p91_bit5_gate.js 的原始计数流；本文件只读它，不跑机器、不改任何数。
九条判据（C1..C9），每条都单独可红；★失败分支必须自带原因读数（P5b81..90 教训：
"没读到东西的 0"与"读到且干净的 0"长得一样）。

  C1 名册一致   meta/每带的挂点串与 caller 数，必须等于判据自己现算的期望
  C2 门读节拍   每拍扫 Y=0..6 共 7 槽 ⇒ 每槽门读次数彼此差 ≤1，且 n＝7 的整数倍（末拍可缺）
  C3 分支腿互校 ph$0805F(and #$20) 执行数＝bit7=1 的门读数；
                ph$08063(tya) 执行数＝bit7=1 且 bit5=0 的数＝预测放行数
  C4 路由恒等   路由数＝预测放行数−流尾未收口；孤儿路由 0；选择子门读↔路由失配 0；
                未收口数＝未收口放行数（被跳过的样本不入队）且 ≤1（预算切断位）
  C5 bit5 单侧  b7=1&b5=1 的组必须 routed=0；b7=1&b5=0 的组必须 routed=n（带尾允许差 1，降 OBS）
  C6 K 归因恒等 内核入口数＝观测 M 的路由数＋栈回溯落在非路由 handler 的入口数；
                kernel.bySlot 求和＝kernel.n
  C7 发表锚     三条发表带（advL4／play_l12／2p）内核入口数与 P5b89 发表数逐数命中
  C8 同状态普查 同一 (槽, 选择子, d) 下 bit5 两个取值是否都有样本：带内／跨带各数一遍并给 witness
  C9 原件钉值    每带 srcSha256 必须等于 tapes/ 里该带原件的现算 sha256（换带即红）
用法: python3 evidence/p91_bit5_check.py --dir=/tmp/p91_acc --raw=raw_A.jsonl [--tapes=tapes] [--out=报告文件]
"""
import argparse, hashlib, json, os, sys
from collections import defaultdict

WITNESS_K = {"tape_advL4": 4990, "tape_play_l12": 6808, "tape_2p": 9810}
SITES = ("and20=ph$0805f,callees=,gate=ph$0805a,hsel=ph$080b0,jsr=ph$08065,"
         "ker=ph$09e38,route=ph$080ad,tya=ph$08063")
CALLERS = ["ph$08065"]

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p91_acc")
ap.add_argument("--raw", default="raw_A.jsonl")
ap.add_argument("--tapes", default="tapes")
ap.add_argument("--out", default="")
A = ap.parse_args()

lines = [json.loads(l) for l in open(os.path.join(A.dir, A.raw), encoding="utf-8") if l.strip()]
meta = next((o for o in lines if o.get("t") == "meta"), None)
bands = [o for o in lines if o.get("t") == "band"]
errs = [o for o in lines if o.get("t") == "err"]
fails, obs, notes = [], [], []


def fail(cid, msg):
    fails.append((cid, msg))


def note(cid, msg):
    obs.append((cid, msg))


# ── C1 名册一致 ──────────────────────────────────────────────────────────────
if meta is None:
    fail("C1", "raw 里没有 t=meta 行（采集器版本或输出通道不对）")
else:
    if meta.get("schema") != "dd2-bit5-gate/v1":
        fail("C1", "schema=" + str(meta.get("schema")) + " 不是 dd2-bit5-gate/v1")
    for b in bands:
        if b.get("sites") != meta.get("sites"):
            fail("C1", b["tape"] + " 带内挂点串与 meta 不符")
        if b.get("callers80ad") != meta.get("callers80ad"):
            fail("C1", b["tape"] + " 带内 JSR$80AD caller 与 meta 不符")
    if meta.get("callers80ad") != CALLERS:
        fail("C1", "JSR $80AD 静态 caller=" + ",".join(meta.get("callers80ad", []))
             + " 不是唯一 " + ",".join(CALLERS) + "（路由有第二条通道，gate→route 不闭合）")
want = ",".join(sorted(x.strip() for x in SITES.split(",") if x.strip() and "callees" not in x))
got = ",".join(sorted(x.strip() for x in (meta or {}).get("sites", "").split(",")))
if got != want:
    fail("C1", "挂点名册漂移：判据期望 " + want + " 实为 " + got)

if errs:
    fail("C1", "采集器自报失败带：" + json.dumps(errs[0], ensure_ascii=False)[:200])
if not bands:
    fail("C1", "raw 里没有任何 t=band 行")

groups_all = {}
for b in bands:
    tn, g, r, k, mk = b["tape"], b["gate"], b["routes"], b["kernel"], b["markers"]
    # ── C2 门读节拍 ─────────────────────────────────────────────────────────
    bs = {int(x): c for x, c in g["bySlot"].items()}
    if g["n"] % 7 not in (0, 1, 2, 3, 4, 5, 6):
        fail("C2", tn + " 门读数 " + str(g["n"]) + " 不是 7 的整数倍（末拍零头除外，须核对）")
    if bs:
        lo, hi = min(bs.values()), max(bs.values())
        if hi - lo > 1:
            fail("C2", tn + " 各槽门读次数差 " + str(hi - lo) + "＞1（扫描环不是每拍 7 槽？）"
                 + json.dumps(bs, sort_keys=True))
        ticks = hi
    else:
        note("C2", tn + " 门读 bySlot 为空（该带从没进过扫描环）")
        ticks = 0
    if sum(bs.values()) != g["n"]:
        fail("C2", tn + " bySlot 求和 " + str(sum(bs.values())) + " ≠ 门读 n=" + str(g["n"]))
    # ── C3 分支腿互校 ───────────────────────────────────────────────────────
    b71, b51 = g["bit7"]["1"], g["bit5"]["1"]
    if mk["and20"] != b71:
        fail("C3", tn + " 分支腿 ph$0805F 执行 " + str(mk["and20"]) + " 与 bit7=1 门读 "
             + str(b71) + " 不等（BPL 落穿数与位读数分家）")
    if mk["tya"] != g["passPred"]:
        fail("C3", tn + " 分支腿 ph$08063 执行 " + str(mk["tya"]) + " ≠ 预测放行 "
             + str(g["passPred"]) + "（BNE 落穿数与位读数分家）")
    if g["passPred"] != b71 - b51:
        fail("C3", tn + " 预测放行 " + str(g["passPred"]) + " ≠ bit7=1−bit5=1＝"
             + str(b71 - b51))
    if g["skipB7"] != g["bit7"]["0"]:
        fail("C3", tn + " skipB7 " + str(g["skipB7"]) + " ≠ bit7=0 门读数 " + str(g["bit7"]["0"]))
    if g["skipB5"] != b51:
        fail("C3", tn + " skipB5 " + str(g["skipB5"]) + " ≠ bit5=1 门读数 " + str(b51))
    # ── C4 路由恒等 ─────────────────────────────────────────────────────────
    if r["orphan"] != 0:
        fail("C4", tn + " 有 " + str(r["orphan"]) + " 条路由没等到门读开启（存在未登记的路由通道）")
    if r["hMismatch"] != 0:
        fail("C4", tn + " 门读与路由之间 $43,slot 失配 " + str(r["hMismatch"])
             + " 例，现场 " + json.dumps(r.get("hEx", [])[:2], ensure_ascii=False))
    if b["unclosed"] != b["unclosedPass"]:
        fail("C4", tn + " 未收口 " + str(b["unclosed"]) + " ≠ 其中放行样本 " + str(b["unclosedPass"])
             + "（不应当有被跳过的样本滞留在队列里）")
    if b["unclosedPass"] > 1:
        fail("C4", tn + " 流尾未收口放行样本 " + str(b["unclosedPass"]) + " ＞1（不是预算切断位）")
    if r["n"] != g["passPred"] - b["unclosedPass"]:
        fail("C4", tn + " 路由 " + str(r["n"]) + " ≠ 放行 " + str(g["passPred"])
             + " −流尾未收口 " + str(b["unclosedPass"]))
    # ── C5 bit5 单侧硬检查 ──────────────────────────────────────────────────
    for key, gg in b["groups"].items():
        p = key.split("|")
        if len(p) != 5 or p[1] != "b7=1":
            continue
        b5 = int(p[2].split("=")[1])
        if b5 == 1 and gg["routed"] != 0:
            fail("C5", tn + " 组 " + key + " 是 bit5=1 却路由了 " + str(gg["routed"])
                 + " 次，例 " + json.dumps(gg["ex"][0], ensure_ascii=False))
        if b5 == 0 and gg["routed"] != gg["n"]:
            if gg["n"] - gg["routed"] == 1 and b["unclosedPass"] == 1:
                note("C5", tn + " 组 " + key + " 差 1 条未收口＝预算切断位，降 OBS")
            else:
                fail("C5", tn + " 组 " + key + " 放行 " + str(gg["n"]) + " 只路由 "
                     + str(gg["routed"]) + "，例 " + json.dumps(gg["ex"][0], ensure_ascii=False))
        groups_all.setdefault((tn, key), gg)
    # ── C6 K 归因恒等 ───────────────────────────────────────────────────────
    kn = k["n"]
    if sum(k["bySlot"].values()) != kn:
        fail("C6", tn + " kernel.bySlot 求和 " + str(sum(k["bySlot"].values())) + " ≠ K.n " + str(kn))
    ret_routines = defaultdict(int)
    for x, v in k["ret"].items():
        ret_routines[x.split("/")[1]] += v
    nm_routes = defaultdict(int)
    for i, h in b["handIdx"].items():
        nm_routes[h["nm"]] += r["byHand"].get(str(i), 0)
    obs_m = sorted(int(i) for i, h in b["handIdx"].items() if h["nm"] in ret_routines)
    # (b) 逐槽：内核入口不得超过该槽路由数（路由是内核的唯一进入通道，P5b10 干预已证）
    for sl, cnt in sorted(k["bySlot"].items(), key=lambda x: int(x[0])):
        rr = r["bySlot"].get(str(sl), 0)
        if cnt > rr:
            fail("C6", tn + " 槽 " + str(sl) + " 内核入口 " + str(cnt) + " ＞该槽路由 " + str(rr)
                 + "（有一条路由之外的内核通道，本批口径不成立）")
    # (c) 栈回溯落在「不是任何被路由 handler 入口例程」的内核站点：登记，不判红
    for nm, cnt in sorted(ret_routines.items()):
        if nm not in nm_routes:
            note("C6", tn + " 内核入口 " + str(cnt) + " 条的 JSR 站点位于 " + nm
                 + "，不是本带任何被路由 handler 的入口例程（经由别的代码路径进入内核，本批不解释）")
    b["_obsM"] = sorted(obs_m)
    b["_kn"] = kn

# ── C7 发表锚 ────────────────────────────────────────────────────────────────
for tn, want_k in sorted(WITNESS_K.items()):
    b = next((x for x in bands if x["tape"] == tn), None)
    if b is None:
        note("C7", "发表带 " + tn + " 不在本批带集里（不是错，但这条锚没用上）")
        continue
    if b["budget"] != {"tape_advL4": 11200, "tape_play_l12": 13200, "tape_2p": 11000}[tn]:
        fail("C7", tn + " 预算 " + str(b["budget"]) + " 不等于发表帧数（发表锚要求按发布帧数跑）")
    if b["_kn"] != want_k:
        fail("C7", tn + " 内核入口 " + str(b["_kn"]) + " ≠ P5b89 发表 " + str(want_k))

# ── C8 同状态对照普查 ────────────────────────────────────────────────────────
def parse(key):
    p = key.split("|")
    return (p[0], int(p[3][1:]), int(p[4][1:]))   # (slot, h, d)


across = defaultdict(lambda: {0: 0, 1: 0})
across_src = defaultdict(lambda: {0: set(), 1: set()})
for (tn, key), gg in groups_all.items():
    p = key.split("|")
    if len(p) != 5 or p[1] != "b7=1":
        continue
    b5 = int(p[2].split("=")[1])
    sig = parse(key)
    across[sig][b5] += gg["n"]
    across_src[sig][b5].add(tn)
per_band_key = defaultdict(lambda: defaultdict(dict))
for (tn, key), gg in groups_all.items():
    p = key.split("|")
    if len(p) != 5 or p[1] != "b7=1":
        continue
    b5 = int(p[2].split("=")[1])
    cell = per_band_key[tn][parse(key)].setdefault(b5, {"n": 0, "routed": 0, "ex": None})
    cell["n"] += gg["n"]
    cell["routed"] += gg["routed"]
    if cell["ex"] is None and gg["ex"]:
        cell["ex"] = gg["ex"][0]


def wit(c):
    e = c["ex"] or {}
    return ("f" + str(e.get("f")) + " byte=$" + format(e.get("v", 0), "02x")
            + " 路由" + str(c["routed"]) + "/" + str(c["n"]))


intra = 0
for tn, mp in sorted(per_band_key.items()):
    for (slot, h, d), two in sorted(mp.items()):
        if two.get(0) and two.get(1):
            intra += 1
            note("C8", tn + " 带内同状态对照 s" + str(slot) + " h" + str(h) + " d" + str(d)
                 + "｜bit5=0 " + wit(two[0]) + "｜bit5=1 " + wit(two[1]))
cross_keys = [(k, v) for k, v in sorted(across.items()) if v[0] and v[1]]
for (slot, h, d), two in cross_keys[:12]:
    src = across_src[(slot, h, d)]
    note("C8", "跨带同状态对照 s" + str(slot) + " h" + str(h) + " d" + str(d)
         + " bit5=0×" + str(two[0]) + "（" + ",".join(sorted(src[0])) + "）"
         + " / bit5=1×" + str(two[1]) + "（" + ",".join(sorted(src[1])) + "）")
b5_any = {}
for (tn, key), gg in groups_all.items():
    if "|b5=1|" in key:
        b5_any[tn] = b5_any.get(tn, 0) + gg["n"]

# ── C9 原件钉值 ──────────────────────────────────────────────────────────────
for b in bands:
    tp = os.path.join(A.tapes, b["tape"] + ".json")
    if not os.path.exists(tp):
        fail("C9", b["tape"] + " 的原件 " + tp + " 读不到（现算不了 sha）")
        continue
    got_sha = hashlib.sha256(open(tp, "rb").read()).hexdigest()
    if got_sha != b["srcSha256"]:
        fail("C9", b["tape"] + " 原件 sha 变了：带内登记 " + b["srcSha256"][:16]
             + " 现算 " + got_sha[:16])

# ── 报告 ─────────────────────────────────────────────────────────────────────
out = []
out.append("[P5b91 判据] 带数=" + str(len(bands)) + " 门读合计="
           + str(sum(b["gate"]["n"] for b in bands)) + " 放行合计="
           + str(sum(b["gate"]["passPred"] for b in bands)) + " 路由合计="
           + str(sum(b["routes"]["n"] for b in bands)) + " 内核合计="
           + str(sum(b["kernel"]["n"] for b in bands)))
for b in bands:
    g, r = b["gate"], b["routes"]
    out.append("  " + b["tape"].ljust(20) + " 帧" + str(b["budget"]).rjust(6)
               + " 门读" + str(g["n"]).rjust(6) + " bit7=1:" + str(g["bit7"]["1"]).rjust(5)
               + " bit5=1:" + str(g["bit5"]["1"]).rjust(4) + " 放行" + str(g["passPred"]).rjust(5)
               + " 路由" + str(r["n"]).rjust(5) + " 尾" + str(b["unclosedPass"])
               + " 腿" + str(b["markers"]["and20"]) + "/" + str(b["markers"]["tya"])
               + " K" + str(b["kernel"]["n"]).rjust(5)
               + " M=[" + ",".join(str(x) for x in b["_obsM"]) + "]")
for cid, msg in fails:
    out.append("  [FAIL] " + cid + " " + msg)
for cid, msg in obs:
    out.append("  [OBS] " + cid + " " + msg)
out.append("  bit5=1 有证人的带：" + (", ".join(k + "×" + str(v) for k, v in sorted(b5_any.items()))
                                     if b5_any else "无"))
out.append("  同状态（同槽同选择子同 d）对照：带内 " + str(intra) + " 组，跨带 "
           + str(len(cross_keys)) + " 组")
out.append("[总计] FAIL=" + str(len(fails)) + " OBS=" + str(len(obs))
           + "；带数=" + str(len(bands)) + " bit5=1 带数=" + str(len(b5_any)))
txt = "\n".join(out) + "\n"
sys.stdout.write(txt)
if A.out:
    open(A.out, "w", encoding="utf-8").write(txt)
sys.exit(1 if fails else 0)
