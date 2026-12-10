#!/usr/bin/python3
# -*- coding: utf-8 -*-
"""P5b33 装载站的触发条件——**动态次序校验层**（读 tools/loadsite.js 的 jsonl，零规则落地）。

静态层 tools/loadsite_static.js [E6] 给了三条可证伪预言，本层逐条核；另外核两条
"闸门窗口"归属（＝bit1/bit2 到底是门判定内置起还是跨帧状态）与一条臂语义恒等：

  [C1] 漏斗恒等：GT（走到最后一道门）→ GB（门后 bcs）→ CL（jsr $adc6 真执行）→
       E2（装载臂外壳入口）→ AR（臂写 $0E）→ EM（装载站入口）逐层计数，
       并核「GB carry=0 的次数 == CL 次数」「CL 次数 == E2 次数」两条恒等式。
  [C2] W5 清零站（ph$0b212）次数 == GT 次数（obj_state_gate_b210 每次入口清一次 $05）。
  [C3] **置位站归属**：bit1/bit2 两条写站（ph$0b2c8/ph$0b32a）的每次执行是否落在
       某条 GT 与其后紧邻 GB 之间＝门判定窗口内；窗口外的置位逐条打印＝反例。
  [C4] 臂资格恒等：CL 处的 bit1/bit2 与紧随其后的 AR 臂集合，逐条对静态门
       （bit1⇒arm1、bit2⇒arm2、两者皆 0⇒一次装载也不发生）。
  [C5] 次序链：同一次装载 GT<GB<CL<E2<AR 的事件序号严格递增（不要求连号，帧边界可打断连号）。
  [C6] 臂语义恒等：arm1 的 owner==$1a／pair==$19，arm2 反之（＝[E1] 的"两臂交叉"）。
  [C7] 槽对值域 ⊆ 静态 [E3] 的 22 对上三角。
  [C8] 命中现场：AR 写入的 l7(A) 落在含 op 0x0F 的 17 个表下标上时逐条打印（与 P5b32 互校）。

纪律：只读 jsonl，不新增挂钩、不改采集器、不改机器；不命名 R-MOVE-2、不连 Game::tick()。
用法: p5b33_ls_check.py [--cands 72,103,...] <jsonl...>
"""
import argparse, collections, json, sys

CAND_DEFAULT = "72,103,104,105,106,107,108,109,110,112,113,114,116,117,118,119,120"
CLR = "ph$0b212"      # obj_state_gate_b210 入口清 $05
S1 = "ph$0b2c8"       # proximity_hit_detect 置 bit1（arm1 资格）
S2 = "ph$0b32a"       # proximity_hit_detect 置 bit2（arm2 资格）
PAIRS_OK = set("%d->%d" % (a, b) for a in range(4) for b in range(a + 1, 8))


def L(s=""):
    print(s, flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cands", default=CAND_DEFAULT)
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    cands = set(int(v) for v in a.cands.split(","))
    tot = collections.Counter()
    bad = collections.Counter()
    hits = []
    for fn in a.files:
        ev = []
        for line in open(fn, encoding="utf-8"):
            line = line.strip()
            if line:
                ev.append(json.loads(line))
        ev.sort(key=lambda e: e["s"])
        by = collections.defaultdict(list)
        for e in ev:
            by[e["t"]].append(e)
        gt, gb, cl, e2, ar, em = (by["GT"], by["GB"], by["CL"], by["E2"], by["AR"], by["EM"])
        w5 = by["W5"]
        gb0 = [e for e in gb if e["carry"] == 0]
        L("## ── %s  事件=%d GT=%d GB=%d(carry0=%d) CL=%d E2=%d AR=%d EM=%d W5=%d" %
          (fn.split("/")[-1], len(ev), len(gt), len(gb), len(gb0), len(cl), len(e2), len(ar), len(em), len(w5)))
        for k, v in [("GT", len(gt)), ("GB", len(gb)), ("GB0", len(gb0)), ("CL", len(cl)),
                     ("E2", len(e2)), ("AR", len(ar)), ("EM", len(em))]:
            tot[k] += v
        # [C1] 两条恒等式
        tot["C1.gb0_ne_cl"] += len(gb0) - len(cl) if len(gb0) != len(cl) else 0
        if len(gb0) != len(cl):
            L("   ✗ [C1] GB(carry=0)=%d 与 CL=%d 不等 ⇒ 门后那条 bcs 与 jsr $adc6 之间另有分支" % (len(gb0), len(cl)))
            bad["gb0_ne_cl"] += 1
        else:
            L("   ✓ [C1] GB(carry=0)=%d == CL=%d（门放行一次＝装载臂被 jsr 一次）" % (len(gb0), len(cl)))
        tot["C1.cl_ne_e2"] += 1 if len(cl) != len(e2) else 0
        L("   %s [C1] CL=%d == E2=%d（装载臂外壳入口次数＝真调用次数 ⇒ 旧 jsonl 里 c0=ph$0ae00/"
          "ph$0ae1d 是外壳返回点口径，不是超采）" % ("✓" if len(cl) == len(e2) else "✗", len(cl), len(e2)))
        # [C2] 清零站 == GT
        nclr = len([e for e in w5 if e["ph"] == CLR])
        tot["clr"] += nclr
        L("   %s [C2] $05 清零站 %s 执行=%d，GT（门被调）=%d %s" %
          ("✓" if nclr == len(gt) else "✗", CLR, nclr, len(gt),
           "（每次门入口清一次）" if nclr == len(gt) else "⇒ 差值＝门在清零前就返回的入口数"))
        # [C3] 置位站是否都落在 GT..GB 窗口内
        wins = []
        gi = 0
        for g in gt:
            nxt = [x for x in gb if x["s"] > g["s"]]
            if nxt:
                wins.append((g["s"], nxt[0]["s"]))
        inside = collections.Counter()
        outside = []
        for e in w5:
            if e["ph"] not in (S1, S2):
                continue
            inside[e["ph"]] += 1
            if not any(lo < e["s"] < hi for lo, hi in wins):
                outside.append(e)
        tot["set_bit1"] += inside[S1]
        tot["set_bit2"] += inside[S2]
        tot["set_outside"] += len(outside)
        L("   %s [C3] 门判定窗口内置位＝bit1 %d 次／bit2 %d 次；窗口外置位=%d（窗口=%d 个）" %
          ("✓" if not outside else "✗", inside[S1], inside[S2], len(outside), len(wins)))
        for e in outside[:6]:
            L("      ✗ 窗口外置位 f%s %s pre=0x%x post=0x%x s=%s" %
              (e["f"], e["ph"], e["pre"], e["post"], e["s"]))
        # [C4] CL 处 bit → 紧随 AR 的臂集合
        armok = armmiss = armextra = 0
        for e in cl:
            want = set()
            if e["bit1"]:
                want.add(1)
            if e["bit2"]:
                want.add(2)
            # 归属窗口＝本条 CL 到"下一条 GT 或下一条 CL"之间（帧边界可以打断两臂，
            # 但不能打断同一次入口的事件流；旧口径按同帧筛把 f12113 那样跨帧的第二臂漏成反例）
            nxtb = [x["s"] for x in gt + cl if x["s"] > e["s"]]
            hi = min(nxtb) if nxtb else 1 << 60
            nxt = [x for x in ar if e["s"] < x["s"] < hi]
            got = set(x["arm"] for x in nxt)
            if not want and not got:
                continue
            if got == want:
                armok += 1
            elif want - got:
                armmiss += 1
                L("      ✗ [C4] f%s CL bit1=%d bit2=%d 期望臂 %s，实得 %s（臂没跑＝$05 在 jsr 与臂之间被改写？）" %
                  (e["f"], e["bit1"], e["bit2"], sorted(want), sorted(got)))
            else:
                armextra += 1
                L("      ✗ [C4] f%s CL bit1=%d bit2=%d 实得多出的臂 %s" % (e["f"], e["bit1"], e["bit2"], sorted(got - want)))
        tot["C4.ok"] += armok
        tot["C4.bad"] += armmiss + armextra
        L("   %s [C4] 臂资格恒等：CL 的 bit 组合与紧随臂集合一致=%d，反例=%d" %
          ("✓" if not armmiss and not armextra else "✗", armok, armmiss + armextra))
        # [C5] 次序链（用配对后的序号）
        order_bad = 0
        for e in cl:
            g = [x for x in gb if x["s"] < e["s"]]
            c = [x for x in ar if x["s"] > e["s"]]
            if not g or not c:
                continue
            gg = max(g, key=lambda x: x["s"])
            gtg = [x for x in gt if x["s"] < gg["s"]]
            e2s = [x for x in e2 if gg["s"] < x["s"] < c[0]["s"]]
            if not gtg or not e2s or not (gtg[-1]["s"] < gg["s"] < e2s[0]["s"] < c[0]["s"]):
                order_bad += 1
        tot["C5.bad"] += order_bad
        L("   %s [C5] 次序链 GT<GB<CL<E2<AR 反例=%d（帧边界可打断连号，不打断次序）" %
          ("✓" if not order_bad else "✗", order_bad))
        # [C6] 臂语义恒等（两臂交叉）
        c6ok = c6bad = 0
        for e in ar:
            pr = [x for x in cl if x["s"] < e["s"]]
            if not pr:
                continue
            p = max(pr, key=lambda x: x["s"])
            # 同 [C4]：臂的 sta 可以落在下一帧，故不按同帧筛，只要求中间没有下一条 GT/CL
            if any(x["s"] > p["s"] and x["s"] < e["s"] for x in gt + cl):
                continue
            wo, wp = (p["s1a"], p["s19"]) if e["arm"] == 1 else (p["s19"], p["s1a"])
            if e["owner"] == wo and e["pair"] == wp:
                c6ok += 1
            else:
                c6bad += 1
                if c6bad <= 4:
                    L("      ✗ [C6] f%s arm%d owner=%s(pair=%s) 期望 %s/%s" %
                      (e["f"], e["arm"], e["owner"], e["pair"], wo, wp))
        tot["C6.ok"] += c6ok
        tot["C6.bad"] += c6bad
        L("   %s [C6] 两臂交叉恒等（arm1 属主=$1a／arm2 属主=$19）成立=%d 反例=%d" %
          ("✓" if not c6bad else "✗", c6ok, c6bad))
        # [C7] 槽对值域
        pset = collections.Counter("%d->%d" % (e["s19"], e["s1a"]) for e in cl)
        off = {k: v for k, v in pset.items() if k not in PAIRS_OK}
        tot["C7.off"] += len(off)
        L("   %s [C7] CL 槽对值域=%s 越界=%s（静态 [E3] 预测 22 对上三角）" %
          ("✓" if not off else "✗", dict(sorted(pset.items())), dict(sorted(off.items()))))
        # [C8] 命中现场
        for e in ar:
            if e["l7"] in cands:
                hits.append((fn.split("/")[-1], e))
    L("")
    L("## ★ 合计（%d 盘）" % len(a.files))
    L("   [C1] 漏斗合计 GT=%d GB=%d(carry0=%d) CL=%d E2=%d AR=%d EM=%d；"
      "GB0≠CL 的盘=%d，CL≠E2 的盘=%d" %
      (tot["GT"], tot["GB"], tot["GB0"], tot["CL"], tot["E2"], tot["AR"], tot["EM"],
       tot["C1.gb0_ne_cl"], tot["C1.cl_ne_e2"]))
    L("   [C2] $05 清零站合计=%d（与 GT 同量即每次门入口清一次）" % tot["clr"])
    L("   [C3] 门窗口内置位 bit1=%d bit2=%d ｜ 窗口外置位=%d（0 ⇒ bit1/bit2 是门判定内置起，不是跨帧状态）" %
      (tot["set_bit1"], tot["set_bit2"], tot["set_outside"]))
    L("   [C4] 臂资格恒等 成立=%d 反例=%d ｜ [C5] 次序链反例=%d ｜ [C6] 两臂交叉 成立=%d 反例=%d ｜ [C7] 越界槽对=%d" %
      (tot["C4.ok"], tot["C4.bad"], tot["C5.bad"], tot["C6.ok"], tot["C6.bad"], tot["C7.off"]))
    L("   [C8] 命中含 op0F 下标的装载=%d 次（与 P5b32 的 6 次／23 盘互校，本层盘带不同故可不等）" % len(hits))
    for fn, e in hits:
        L("      %s f%s/lap%s arm%d owner=%s pair=%s l7=%d $0E %s->%s" %
          (fn, e["f"], e["lap"], e["arm"], e["owner"], e["pair"], e["l7"],
           hex(e["e0pre"]), hex(e["e0post"])))


main()
