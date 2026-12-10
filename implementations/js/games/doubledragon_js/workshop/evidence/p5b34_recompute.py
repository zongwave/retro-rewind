#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b34 距离闸门——**独立复算层**（与 JS 采集器 tools/proxsite.js 两份实现互查）。

本脚本只吃 jsonl 事件流，不 import 任何 JS，不复用采集器的任何判断：
  1) 从 [GT] 事件携带的零页快照出发，按 tools/proxsite_static.js [G2] 的逐字节判定式**重算**
     三段使能／六条 16 位比较／正负阈值切换／三段命中／尾段 C；
  2) 把重算结果与观测到的 [EN*]/[AB]/[W5*]/[RW*]/[CX]/[CS]/[GB]/[CL] 逐条对拍，反例逐条打印；
  3) 与 P5b33 的 ls_*.jsonl（另一套挂钩、同一批磁带）在 [GT]/[GB]/[CL] 三层逐帧互校。

**口径声明（两条，都吃过亏）**：
  1) 阈值**不能**读入口快照里的 $1B——$1B 是各路内部两段式装载的暂存，入口值只是残值；
  2) [R8] 的"装载残留"**不是恒等式**：挂钩在 idiom 外壳里按调用顺序触发，而外壳**一次 step 可跑完整条 span**
     ⇒ 同一次调用内部的事件顺序不代表指令顺序，[R*] 读到的 $1B 可能属于别的段（三帧直证见证据文档 §2.6）。
     真正的硬校验只有 [R1] 那六类＋与 P5b33 的逐帧互校。

判定式的机器语义（逐字节依据见静态层 [G2] 断言表）：
  diff = A − B（SEC 后两次 SBC ⇒ 16 位无借入口径），结果存 $29(lo):$2A(hi)；
  bpl 测的是**高字节 bit7** ⇒ 这是**按有符号 16 位解释的符号**（差 ≥ $8000 也走"负"支）；
  负支 jsr $b344 取二补，并把阈值从正向换成负向；
  命中 = 取补后高字节==0 且 低字节 < 阈值（bcs ⇒ lo ≥ 阈即失败）；
  段0 cmp1 例外：阈值恒取 $1C（正负两条 sta $1B 在该路内是死写）。
用法: python3 evidence/p5b34_recompute.py /tmp/p5b34/px_advl4.jsonl [...] [--p5b33 /tmp/p5b33/ls_advl4.jsonl ...]
"""
import json, sys, collections

SEG = {  # 段号 → (使能位, 两条比较路)
  # 路＝(名, A_lo, A_hi, B_lo, B_hi, 正向阈值源, 负向阈值源)；阈值源＝**调用入口时刻**的零页单元，
  # 因为每路都在路内用 lda <源>/sta $1B 把阈值装进 $1B 再 cmp $1B ⇒ 复算不能读入口快照里的 $1B
  # （那是上一次装载的残留；本脚本首版正是这样读，194/302/1037 条反例由此而来，见 §勘误）。
  # 唯一例外＝段0 cmp1：判定读 $1C 而非 $1B（该路两条 sta $1B 是死写），thr_fixed 给出这个常量单元。
  0: (0x1, [("cmp1", 0x0E, 0x0F, 0x08, 0x09, 0x1C, 0x10, 0x1C),
            ("cmp2", 0x11, 0x12, 0x0B, 0x0C, 0x0D, 0x13, None)]),
  1: (0x2, [("cmp1", 0x0E, 0x0F, 0x1D, 0x1E, 0x1F, 0x10, None),
            ("cmp2", 0x11, 0x12, 0x20, 0x21, 0x22, 0x13, None)]),
  2: (0x4, [("cmp_a", 0x23, 0x24, 0x08, 0x09, 0x0A, 0x25, None),
            ("cmp_b", 0x26, 0x27, 0x0B, 0x0C, 0x0D, 0x28, None)]),
}
# 段0 cmp1 的阈值单元是 $1C 而不是 $1B（静态层 [G2] 结论④）；其余各路都读 $1B
ABS_SITES = {0x0b22d: (0, "cmp1"), 0x0b251: (0, "cmp2"), 0x0b28f: (1, "cmp1"),
             0x0b2b3: (1, "cmp2"), 0x0b2f1: (2, "cmp_a"), 0x0b315: (2, "cmp_b")}
EN_TAG = {0: "EN0", 1: "EN1", 2: "EN2"}


def diff16(zp, alo, ahi, blo, bhi):
    """复算一条 16 位差值：SEC/SBC/SBC ⇒ (A−B) mod $10000；bpl 测高字节 bit7＝有符号解释。"""
    A = zp[alo] | (zp[ahi] << 8)
    B = zp[blo] | (zp[bhi] << 8)
    raw = (A - B) & 0xFFFF
    neg = bool((raw >> 15) & 1)
    return A, B, raw, neg, (((~raw + 1) & 0xFFFF) if neg else raw)


def recompute(gt):
    """从一次调用的入口快照复算整条判定链（含 $1B 的两段式装载时序）。"""
    zp = gt["zp"]
    out = {"en": {}, "hit": {}, "cmp": {}, "abs": {}, "v05": 0, "rec": [], "stage": [], "r1b": {}}
    for seg, (bit, paths) in sorted(SEG.items()):
        en = bool(zp[0x04] & bit)
        out["en"][seg] = en
        hit = False
        if en:
            hit = True
            for (which, alo, ahi, blo, bhi, tp, tn, fixed) in paths:
                A, B, raw, neg, mag = diff16(zp, alo, ahi, blo, bhi)
                thr_cell = fixed if fixed is not None else (tn if neg else tp)
                thr = zp[thr_cell]
                h = (mag >> 8) == 0 and (mag & 0xFF) < thr
                tname = "$1C(恒)" if fixed is not None else ("$%02X(%s)" % (thr_cell, "负" if neg else "正"))
                out["cmp"]["%d.%s" % (seg, which)] = dict(
                    A=A, B=B, neg=neg, raw=raw, mag=mag, thr=thr, tcell=tname, hit=h)
                if neg:
                    out["abs"]["%d.%s" % (seg, which)] = raw
                # 阈值装载时序：cmp1 的两条 sta $1B 即使在段0 cmp1 也是**真写**（写进去没人读）
                out["stage"].append((seg, which, "pos", zp[tp]))
                if neg:
                    out["stage"].append((seg, which, "neg", zp[tn]))
                if not h:
                    hit = False
                    break                      # 第一路不过 ⇒ 第二路根本不执行
        out["hit"][seg] = hit
        if hit:
            out["v05"] |= bit
            if seg in (0, 1):
                out["rec"].append((seg, zp[0x19], zp[0x1A]))
            else:
                out["rec"].append((seg, zp[0x1A], zp[0x19]))   # 段2 方向相反
    # [R*] 挂钩在段入口第一条指令（执行前），此刻的 $1B＝**上一段**最后一条阈值装载的残值
    # （段0 之前没有装载 ⇒ 等于入口快照值）。这条恒等式把"$1B 是两段式装载的暂存单元"
    # 与观测的 [R*].v1b 直接对上，是阈值口径的独立校验。
    running = zp[0x1B]
    for seg in (0, 1, 2):
        out["r1b"][seg] = running
        for (sg, which, side, v) in out["stage"]:
            if sg == seg:
                running = v
    out["C"] = 1 if (out["v05"] & 7) == 0 else 0
    return out

def load(path):
    ev = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                ev.append(json.loads(line))
    ev.sort(key=lambda e: e.get("s", 0))
    return ev


def segment_calls(ev):
    """按 [GT] 切调用：一次调用＝GT 之后到下一个 GT 之前（或流尾）的事件。"""
    calls, cur = [], None
    for e in ev:
        if e["t"] == "GT":
            if cur:
                calls.append(cur)
            cur = {"GT": e, "ev": []}
        elif cur is not None:
            cur["ev"].append(e)
    if cur:
        calls.append(cur)
    return calls


def analyze(path, out):
    ev = load(path)
    W = out.write
    calls = segment_calls(ev)
    bytag = collections.Counter(e["t"] for e in ev)
    W("=" * 108 + "\n")
    W("## %s  事件 %d 条，[GT] 调用 %d 次\n" % (path, len(ev), len(calls)))
    if not calls:
        W("  ⚠ 无 [GT] 事件（采集失效或该带未进玩法），本节跳过\n")
        return None
    W("  观测逐层计数＝%s\n" % json.dumps({k: bytag[k] for k in sorted(bytag)}, ensure_ascii=False))
    bad = collections.defaultdict(list)
    n_hit = 0
    diff_en = diff_abs = diff_bits = diff_C = diff_rec = diff_thr = 0
    residue = collections.Counter()
    thr1c = collections.Counter()
    s19 = collections.Counter()
    fresh = collections.Counter()
    lastAR = None
    seg_en = collections.Counter()
    seg_hit = collections.Counter()
    cmp_hit = collections.Counter()
    cmp_run = collections.Counter()
    abs_by_path = collections.Counter()
    v05dist = collections.Counter()
    for call in calls:
        gt = call["GT"]
        zp = gt["zp"]
        thr1c[zp[0x1C]] += 1
        s19["%d→%d" % (zp[0x19], zp[0x1A])] += 1
        r = recompute(gt)
        obs = collections.defaultdict(list)
        for e in call["ev"]:
            obs[e["t"]].append(e)
            if e["t"] == "AR":
                lastAR = e
        # ⓪a 阈值口径·硬校验：[AB] 入口的 $2A:$29 ＝ 复算出的**取补前** 16 位差值。
        win_int = len(obs["INT"])
        # ⓪b 装载残留·普查（不是恒等式）：[R*] 挂钩读到的 $1B 通常＝上一段最后一条阈值装载，
        #    但 $1B 是几十个例程共用的 scratch，且 idiom 外壳**一次 step 可跑完整条 span**
        #    ⇒ 挂钩读到的现场可能属于别的 span（本批实测见 [R8] 与 §勘误），只作分布登记。
        prev_load = zp[0x1B]
        seg_last = {}
        for (sg, which, side, v) in r["stage"]:
            seg_last[sg] = v
        for seg, tag in ((0, "R0"), (1, "R1"), (2, "R2")):
            for e in obs[tag]:
                pred = zp[0x1B] if seg == 0 else seg_last.get(seg - 1, zp[0x1B])
                if e["v1b"] == pred:
                    residue["%s 符合链上装载" % tag] += 1
                elif win_int:
                    residue["%s 不符·窗口内有INT" % tag] += 1
                else:
                    residue["%s 不符·非INT窗口" % tag] += 1
                    bad["装载残留(非INT窗口)"].append((gt["f"], gt["s"], tag, "链上预测$1B=%s" % pred,
                                                      "观测=%d" % e["v1b"], "入口$1B=%d" % zp[0x1B]))
            prev_load = seg_last.get(seg, prev_load)
        for e in obs["AB"]:
            site = e.get("c0") or ""
            ph = site.split("@")[1].split("/")[0] if "@" in site else "?"
            key = ABS_SITES.get(int(ph.replace("ph$", "0x0"), 16) if ph.startswith("ph$") else -1)
            kk = "%d.%s" % key if key else "?"
            if kk in r["abs"] and (e["d29"] | (e["d2a"] << 8)) != r["abs"][kk]:
                diff_thr += 1
                bad["阈值口径"].append((gt["f"], gt["s"], "AB@" + kk, "预测raw=%04X" % r["abs"][kk],
                                        "观测=%02X%02X" % (e["d2a"], e["d29"])))
        # ① 使能：静态预测 [EN*] 只在开闸时执行
        for seg in (0, 1, 2):
            want = 1 if r["en"][seg] else 0
            got = len(obs[EN_TAG[seg]])
            seg_en["段%d 开闸" % seg if want else "段%d 关闭" % seg] += 1
            if got != want:
                diff_en += 1
                bad["使能"].append((gt["f"], gt["s"], seg, "预测开闸=%d" % want, "观测 EN 计数=%d" % got, "04=%02X" % zp[0x04]))
        # ② 取补子程：哪几条比较路走了负支（含调用站归属）
        want_abs = sorted(r["abs"])
        got_abs = []
        for e in obs["AB"]:
            site = e.get("c0") or ""
            ph = site.split("@")[1].split("/")[0] if "@" in site else "?"
            key = ABS_SITES.get(int(ph.replace("ph$", "0x0"), 16) if ph.startswith("ph$") else -1)
            got_abs.append("%s.%s" % (key[0], key[1]) if key else "未归属:" + ph)
            abs_by_path[ph] += 1
        want_abs_c = collections.Counter(want_abs)
        got_abs_c = collections.Counter(got_abs)
        if want_abs_c != got_abs_c:
            diff_abs += 1
            bad["取补路"].append((gt["f"], gt["s"], "预测="+str(dict(want_abs_c)), "观测="+str(dict(got_abs_c))))
        for k in want_abs_c:
            abs_by_path[k] += 0
        # ③ 命中位：预测的 $05 与观测的置位站事件
        got_bits = {"bit0": len(obs["W5B0"]), "bit1": len(obs["W5B1"]), "bit2": len(obs["W5B2"])}
        want_bits = {"bit0": 1 if r["v05"] & 1 else 0, "bit1": 1 if r["v05"] & 2 else 0,
                     "bit2": 1 if r["v05"] & 4 else 0}
        v05dist["预测$05&7=%d 观测bit=%d%d%d" % (r["v05"] & 7, want_bits["bit2"], want_bits["bit1"], want_bits["bit0"])] += 1
        if got_bits != want_bits:
            diff_bits += 1
            bad["命中位"].append((gt["f"], gt["s"], "预测="+str(want_bits), "观测="+str(got_bits),
                                  "入口04=%02X 05=%02X" % (zp[0x04], zp[0x05])))
        # ④ 出口方向：预测 C 与观测 CLC/SEC，再与调用方 [GB] 的 carry 三方对拍
        cx, cs = len(obs["CX"]), len(obs["CS"])
        gb = [e for e in obs["GB"] if e["s"] > gt["s"]]
        gb_c = gb[0]["carry"] if gb else None
        obs_C = 1 if cs else (0 if cx else None)
        if obs_C is None or gb_c is None or obs_C != r["C"] or gb_c != r["C"]:
            diff_C += 1
            bad["出口C"].append((gt["f"], gt["s"], "预测C=%d" % r["C"], "区出口 CLC/SEC=%d/%d" % (cx, cs),
                                 "调用方[GB]carry=%s" % gb_c))
        # ⑤ 记录写回：命中段的 $03E0/$03EE 目标记录
        got_rec = [(0, e["X"], e["s1a"]) for e in obs["RW0"]] + [(1, e["X"], e["s1a"]) for e in obs["RW1"]] + \
                  [(2, e["X"], e["s19"]) for e in obs["RW2"]]
        want_rec = [(s, x, y) for (s, x, y) in r["rec"]]
        if sorted(got_rec) != sorted(want_rec):
            diff_rec += 1
            bad["记录写回"].append((gt["f"], gt["s"], "预测="+str(sorted(want_rec)), "观测="+str(sorted(got_rec))))
        # ⑥ 装载臂缓存新鲜度（段2 的两个 A 轴与 $0E:$0F 是否来自本槽对的上一次装载）
        if lastAR:
            same = (lastAR["s19"] == zp[0x19] and lastAR["s1a"] == zp[0x1A])
            eq6 = all(lastAR[k] == zp[c] for k, c in [("c23",0x23),("c24",0x24),("c25",0x25),
                                                      ("c26", 0x26), ("c27", 0x27), ("c28", 0x28)])
            fresh[("同槽对" if same else "异槽对") + "/" + ("六单元一致" if eq6 else "六单元已被改写")] += 1
        else:
            fresh["本帧之前无装载臂记录"] += 1
        if r["v05"] & 7:
            n_hit += 1
        for seg in (0, 1, 2):
            if r["hit"][seg]:
                seg_hit["段%d" % seg] += 1
        for k, v in r["cmp"].items():
            cmp_run[k] += 1
            if v["hit"]:
                cmp_hit[k] += 1
    W("\n  [R1] 复算 vs 观测 反例计数：取补入口现场 %d ／ 使能 %d ／ 取补路 %d ／ 命中位 %d ／ 出口 C %d ／ 记录写回 %d\n"
      %(diff_thr, diff_en, diff_abs, diff_bits, diff_C, diff_rec))
    for k, rows in bad.items():
        W("      ✗ %s 反例 %d 条，前 5 条：\n" % (k, len(rows)))
        for row in rows[:5]:
            W("        "+json.dumps(row, ensure_ascii=False, default=str)+"\n")
    W("  [R2] 段级：开闸分布＝%s ｜ 命中分布＝%s ｜ 至少一段命中＝%d 次\n"
      % (dict(seg_en), dict(seg_hit), n_hit))
    W("  [R3] 六条比较路：执行数／命中数＝%s\n" % json.dumps(
        {k: "%d/%d" % (cmp_hit[k], cmp_run[k]) for k in ["0.cmp1", "0.cmp2", "1.cmp1", "1.cmp2", "2.cmp_a", "2.cmp_b"] if cmp_run[k]},
        ensure_ascii=False))
    W("  [R4] 取补子程按调用站计数＝%s\n" % json.dumps(dict(abs_by_path), ensure_ascii=False))
    W("  [R5] 阈值 $1C（段0 cmp1 用）入口分布＝%s ｜ 槽对 ($19→$1A) top＝%s\n"
      % (dict(thr1c), dict(list(s19.most_common(8)))))
    W("  [R6] 装载臂缓存新鲜度（$23:$28 与最近一次 [AR] post 的关系）＝%s\n" % dict(fresh))
    W("  [R7] $05 预测分布＝%s\n" % json.dumps(dict(v05dist), ensure_ascii=False))
    W("  [R8] 装载残留普查（[R*] 挂钩的 $1B vs 链上装载预测；**不是恒等式**，见文件头口径声明）＝%s\n"
      % json.dumps(dict(residue), ensure_ascii=False))
    return dict(path=path, n_gt=len(calls), n_hit=n_hit, ev=ev, bad=sum(len(v) for v in bad.values()))


def cross_p5b33(results, others, out):
    W = out.write
    W("\n" + "=" * 108 + "\n## 与 P5b33 的 ls_*.jsonl（另一套挂钩、同一批磁带）逐帧互校 [GT]/[GB]/[CL]\n")
    import os
    pairs = []
    for r, o in zip(results, others):
        base = lambda p: os.path.basename(p).replace("px_", "").replace("ls_", "").replace(".jsonl", "")
        pairs.append((base(r["path"]), base(o), r, o))
    for name, oname, r, o in pairs:
        ev1, ev2 = r["ev"], load(o)
        g1 = [(e["f"], e["s19"], e["s1a"]) for e in ev1 if e["t"] == "GT"]
        g2 = [(e["f"], e["s19"], e["s1a"]) for e in ev2 if e["t"] == "GT"]
        b1 = sorted((e["f"], e["carry"]) for e in ev1 if e["t"] == "GB")
        b2 = sorted((e["f"], e["carry"]) for e in ev2 if e["t"] == "GB")
        c1 = sorted((e["f"], e["s19"], e["s1a"]) for e in ev1 if e["t"] == "CL")
        c2 = sorted((e["f"], e["s19"], e["s1a"]) for e in ev2 if e["t"] == "CL")
        W("  [%s vs %s] [GT] %d/%d %s ｜ [GB] 多重集 %s ｜ [CL] %d/%d %s ｜ 复算至少一段命中=%d（应等于 [CL]）%s\n"
          % (name, oname, len(g1), len(g2), "一致" if sorted(g1) == sorted(g2) else "**失配 %d**" % (len(set(g1) ^ set(g2))),
             "一致" if collections.Counter(b1) == collections.Counter(b2) else "**失配**",
             len(c1), len(c2), "一致" if collections.Counter(c1) == collections.Counter(c2) else "**失配**",
             r["n_hit"], "PASS" if r["n_hit"] == len(c1) else "**FAIL**"))


def main():
    args = sys.argv[1:]
    paths, others = [], []
    mode = "main"
    for a in args:
        if a == "--p5b33":
            mode = "other"
            continue
        (others if mode == "other" else paths).append(a)
    results = []
    for p in paths:
        results.append(analyze(p, sys.stdout))
    results = [r for r in results if r]
    if others and results:
        cross_p5b33(results, others, sys.stdout)


main()
