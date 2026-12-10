#!/usr/bin/env python3
"""P5b35 hit_target_gate_b14b 四写站到达条件 独立复算层。
只吃 hg_*.jsonl（＋可选 P5b34 px_*.jsonl 互校），**不 import 任何 JS、不复用采集器判断**：
从 [HTP] 入口现场快照独立重放 [H3] 决策树，与观测的分支标志/事件序列/写站/出口逐条对拍。

硬校验清单（全部反例必须为 0）：
 C1  逐分支标志复算＝观测（HSD/H6F/…/HW1/HP1/…/HTEB/HTLB）；
 C2  每调事件标签序列＝复算序列（除 [INT]）；
 C3  写站多重集与 pre/post 值＝复算（含「敌侧才有 WB0」「玩家侧才有 WB2」两条排他律）；
 C4  出口唯一且＝复算出口（HS1/HS2/HS3）；HTQ 的 carry/low3/v04＝复算；
 C5  资格位装载组（PC→SKM→SK1→SO1→SK2→SO2）内部恒等：掩码式、常量按 X、$7F 短路⇒ORA 缺席、
     ORAW.post＝pre|A；
 C6  链条连续性：PC2/PC3→HTP→（WB*）→HTQ 的 $04 值链逐段衔接（窗口内 [INT] 单列，不作反例）；
 C7  HTP 之后第一个非 INT 事件＝HSD（侧别分岔是 span 第一条分支）；
 C8  （可选）与 P5b34 proxsite 挂钩互校：HTP/HTQ/WB*/SM* 的 (帧,槽,值) 多重集双向缺失 0。
口径：链内先后用事件流次序（idiom 外壳单 step 跑完 span，挂钩按调用顺序触发——P5b34 量具第二定案）；
     [INT] 计数不可当普查；分支标志＝指令执行前读取（采集器口径），复算按 6502 语义独立推。"""
import json, sys, collections

def load(p):
    with open(p) as f:
        return [json.loads(l) for l in f if l.strip()]

WB_TAGS = {"WB0":1, "WB1":2, "WB2":4, "WB3":2}
def predict_call(h):
    """从 HTP 快照独立重放决策树。返回 (tags, flags, writes, exit_tag, carry, low3, post04_hi, why)。
    tags/flags 并行数组：tags=预测事件序（HTQ 除外），flags=每事件的应测标志 dict。"""
    v04 = h["v04"]; s19 = h["s19"]; s1a = h["s1a"]
    # 入口 ph$0b14f 的 and #$f8 只清低三位 ⇒ bit3 与 bit4–7 一样是**原样穿过的常驻位**：
    # 本例程既不读 bit3（门只用 $90/$60/$A0 与 #$7），也从不写它 ⇒ 复算必须把 bit3 一路带下去。
    keep = v04 & 0xF8
    tags, flags, writes = [], [], []
    why = None
    def push(t, **fl): tags.append(t); flags.append(fl)
    low3 = 0
    cur = keep  # 写站后的 $04（bit3–7 不变，低三位现用）
    push("HSD", c=1 if s1a >= 4 else 0)
    exit_tag = None
    if s1a < 4:
        push("HPI")
        # W3 臂：$04&$90==$90 且 ¬正向映射合
        z = 1 if (cur & 0x90) == 0x90 else 0
        push("HP2", z=z)
        if z:
            z1 = 1 if h["e1a"] == s19 else 0
            push("HL1", z=z1)
            if z1:
                z2 = 1 if h["ee1a"] == h["c1_19"] else 0
                push("HL2", z=z2)
                arrive = (z2 == 0)
            else:
                arrive = True
            if arrive:
                pre = cur; cur |= 4; low3 |= 4
                writes.append(("WB2", pre, cur)); push("WB2")
        # W4 臂：$04&$60==$60 且 ¬反向映射合
        z = 1 if (cur & 0x60) == 0x60 else 0
        push("HP1", z=z)
        if z:
            z1 = 1 if h["e19"] == s1a else 0
            push("HR1", z=z1)
            if z1:
                z2 = 1 if h["ee19"] == h["c1_1a"] else 0
                push("HR2", z=z2)
                arrive = (z2 == 0)
            else:
                arrive = True
            if arrive:
                pre = cur; cur |= 2; low3 |= 2
                writes.append(("WB3", pre, cur)); push("WB3")
        push("HTL", v04=cur)
        zb = 1 if low3 == 0 else 0
        push("HTLB", z=zb)
        exit_tag = "HS3" if zb else "HS2"
        why = "玩家侧尾判"
    else:
        p43 = h["a43a"] & 0x7F; p44 = h["p44a"] & 0x7F
        jump_tail = False
        z = 1 if p43 == 0x6F else 0
        push("H6F", z=z)
        if z: jump_tail = True  # beq $b19f：直接进公共尾（首版漏此路，会造成 C2/C4 假反例）
        if not z:
            z = 1 if p43 == 0x66 else 0
            push("H66", z=z)
            if z: jump_tail = True  # beq $b19f
            if not z:
                z = 1 if p44 == s19 else 0
                push("HGP", z=z)
                if z:
                    exit_tag = "HS1"; why = "HGP partner==$19"
                else:
                    z = 1 if h["catP"] == h["cat19"] else 0
                    push("HC1", z=z)
                    if z:
                        z2 = 1 if h["catP"] == 2 else 0
                        push("HC2", z=z2)
                        if z2:
                            exit_tag = "HS1"; why = "HC2 同类且==2"
                    if exit_tag is None:
                        n = (h["v34"] >> 7) & 1; v = (h["v34"] >> 6) & 1
                        push("HN3", n=n)
                        if n:
                            push("HV3", v=v)
                            if v:
                                jump_tail = True
                            else:
                                c = 1 if s19 >= 2 else 0
                                push("HX2", c=c)
                                if not c:
                                    cy = 1 if p44 >= 2 else 0
                                    push("HY2", c=cy)
                                    if not cy:
                                        exit_tag = "HS1"; why = "HY2 P/P 锁"
                                    else:
                                        jump_tail = False  # fall→HF1
                                else:
                                    pass  # bcs→HF1
                        else:
                            jump_tail = True
                        if exit_tag is None and not jump_tail:
                            z1 = 1 if h["e19"] == s1a else 0
                            push("HF1", z=z1)
                            arrive_tail = True
                            if z1:
                                z2 = 1 if h["ee19"] == h["c1_1a"] else 0
                                push("HF2", z=z2)
                                if z2:
                                    exit_tag = "HS3"; why = "HF2 正向映射合"; arrive_tail = False
                            if arrive_tail: jump_tail = True
        if exit_tag is None and jump_tail:
            push("HT0", v04=cur)
            z = 1 if (cur & 0xA0) == 0xA0 else 0
            push("HW1", z=z)
            if z:
                pre = cur; cur |= 1; low3 |= 1
                writes.append(("WB0", pre, cur)); push("WB0")
            z = 1 if (cur & 0x60) == 0x60 else 0
            push("HW2", z=z)
            if z:
                pre = cur; cur |= 2; low3 |= 2
                writes.append(("WB1", pre, cur)); push("WB1")
            push("HTE", v04=cur)
            zb = 1 if low3 == 0 else 0
            push("HTEB", z=zb)
            exit_tag = "HS3" if zb else "HS2"
            why = "敌侧尾判"
    if exit_tag:  # 出口挂钩是本次调用的最后一个事件（HTLB/HTEB 之后、HTQ 之前）
        tags.append(exit_tag); flags.append({})
    return tags, flags, writes, exit_tag, (1 if low3 == 0 else 0), low3, cur, why

def recompute_one(path, px=None):
    name = path.split("/")[-1]
    logs = sorted(load(path), key=lambda x: x["s"])
    cx = {k: 0 for k in ["C1","C2","C3","C4","C6","C7","C8"]}
    ex = []
    # 事件切调用
    calls = []
    i, n = 0, len(logs)
    cnt = {}
    for l in logs: cnt[l["t"]] = cnt.get(l["t"], 0) + 1
    k = 0
    while k < n:
        if logs[k]["t"] == "HTP":
            j = k + 1
            while j < n and logs[j]["t"] != "HTQ": j += 1
            if j >= n: break
            calls.append((logs[k], [e for e in logs[k+1:j]], logs[j]))
            k = j + 1
        else: k += 1
    ncall = 0; side_p = side_e = 0; niw = 0
    exit_hist = {}; why_hist = {}; arrival = {}
    for htp, evs, htq in calls:
        ncall += 1
        if htp["s1a"] < 4: side_p += 1
        else: side_e += 1
        tags, flags, writes, etag, carry, low3, post04, why = predict_call(htp)
        obs = [e for e in evs if e["t"] != "INT"]
        if any(e["t"] == "INT" for e in evs): niw += 1
        # C7：首事件＝HSD
        if not obs or obs[0]["t"] != "HSD":
            cx["C7"] += 1; ex.append(f"[C7] {name} f{htp['f']} s{htp['s19']}/{htp['s1a']} 首事件={obs[0]['t'] if obs else '无'}")
            continue
        obs_tags = [e["t"] for e in obs]
        # C2：标签序列
        if obs_tags != tags:
            cx["C2"] += 1
            if len(ex) < 400: ex.append(f"[C2] {name} f{htp['f']} s{htp['s19']}/{htp['s1a']} 观测={obs_tags} 复算={tags}")
        # C1：逐标志
        fi = {}
        for t in tags:
            fi.setdefault(t, 0)
        for e in obs:
            t = e["t"]
            idx = fi.get(t, 0)
            if t in tags:
                occ = [m for m, x in enumerate(tags) if x == t]
                ii = occ[idx] if idx < len(occ) else None
                if ii is not None:
                    fl = flags[ii]
                    for kk, vv in fl.items():
                        if e.get(kk) != vv:
                            cx["C1"] += 1
                            if len(ex) < 400: ex.append(f"[C1] {name} f{htp['f']} {t}.{kk} 观测={e.get(kk)} 复算={vv}")
            fi[t] = idx + 1
        # C3：写站多重集＋pre/post；排他律
        obs_w = [(e["t"], e["pre"], e["post"]) for e in obs if e["t"] in ("WB0","WB1","WB2","WB3")]
        if obs_w != writes:
            cx["C3"] += 1; ex.append(f"[C3] {name} f{htp['f']} s{htp['s19']}/{htp['s1a']} 写站 观测={obs_w} 复算={writes}")
        for t, _, _ in obs_w:
            arrival[t] = arrival.get(t, 0) + 1
            if (t == "WB0" and htp["s1a"] < 4) or (t == "WB2" and htp["s1a"] >= 4):
                cx["C3"] += 1; ex.append(f"[C3-排他] {name} f{htp['f']} {t} 侧别违例 s1a={htp['s1a']}")
        # C4：出口唯一与 HTQ 现场
        obs_exit = [e["t"] for e in obs if e["t"] in ("HS1","HS2","HS3")]
        if obs_exit != [etag]:
            cx["C4"] += 1; ex.append(f"[C4] {name} f{htp['f']} s{htp['s19']}/{htp['s1a']} 出口 观测={obs_exit} 复算=[{etag}]({why})")
        if (htq["carry"], htq["low3"], htq["v04"]) != (carry, low3, post04):
            cx["C4"] += 1; ex.append(f"[C4-HTQ] {name} f{htp['f']} 观测=({htq['carry']},{htq['low3']},0x{htq['v04']:x}) 复算=({carry},{low3},0x{post04:x})")
        exit_hist[obs_exit[0] if obs_exit else "?"] = exit_hist.get(obs_exit[0] if obs_exit else "?", 0) + 1
        why_hist[why] = why_hist.get(why, 0) + 1
        # C6：$04 链条（HTP→WB*→HTQ）
        cur = htp["v04"] & 0xF8
        for e in obs:
            if e["t"] in ("WB0","WB1","WB2","WB3"):
                if e["pre"] != cur:
                    cx["C6"] += 1; ex.append(f"[C6] {name} f{htp['f']} {e['t']}.pre=0x{e['pre']:x} 链上应=0x{cur:x}"
                        + ("（窗口内有 INT，登记不记反例）" if any(x['t']=='INT' for x in evs) else ""))
                cur = e["post"]
    # C5：资格位装载组
    pc = [l for l in logs if l["t"] in ("PC1","PC2","PC3")]
    by_s = {l["s"]: i for i, l in enumerate(logs)}
    grp_bounds = []
    for a in pc:
        ia = by_s[a["s"]]
        ib = n
        for j2 in range(ia+1, n):
            if logs[j2]["t"] in ("PC1","PC2","PC3","HTP"): ib = j2; break
        grp_bounds.append((ia, ib))
    ngrp = {"full":0,"noSO1":0,"noSO2":0,"zero":0}
    for ia, ib in grp_bounds:
        g = logs[ia:ib]
        skm = [x for x in g if x["t"] == "SKM"]
        if len(skm) != 1: cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5] {name} PC 组内 SKM 数≠1"); continue
        s0 = skm[0]
        mask = 0x3F if s0["s1c"] == 0 else 0xCF
        if (s0["pre"] & mask) != s0["post"]:
            cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-掩码] {name} f{s0['f']} pre=0x{s0['pre']:x} post=0x{s0['post']:x} 1C={s0['s1c']}")
        sk1 = [x for x in g if x["t"] == "SK1"]; so1 = [x for x in g if x["t"] == "SO1"]; so1w = [x for x in g if x["t"] == "SO1W"]
        sk2 = [x for x in g if x["t"] == "SK2"]; so2 = [x for x in g if x["t"] == "SO2"]; so2w = [x for x in g if x["t"] == "SO2W"]
        if not sk1: ngrp["zero"] += 1
        else:
            exp_so = (sk1[0]["z"] == 0)
            if exp_so == (len(so1) == 0): cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-短路1] {name} f{s0['f']} SK1.z={sk1[0]['z']} SO1 数={len(so1)}")
            if exp_so:
                ngrp["full"] += 1
                want_a = 0x40 if s0["s1c"] == 0 else 0x10
                if so1[0]["A"] != want_a or so1[0]["X"] != s0["s1c"]:
                    cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-常量1] {name} f{s0['f']} X={so1[0]['X']} A=0x{so1[0]['A']:x} 应 X={s0['s1c']} A=0x{want_a:x}")
                if len(so1w) != 1 or so1w[0]["post"] != (so1w[0]["pre"] | want_a):
                    cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-W1] {name} f{s0['f']} SO1W 恒等失配")
            else: ngrp["noSO1"] += 1
        if sk1:
            exp2 = (sk2[0]["z"] == 0) if sk2 else False
            if exp2 == (len(so2) == 0): cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-短路2] {name} f{s0['f']} SK2.z={sk2[0]['z'] if sk2 else '?'} SO2 数={len(so2)}")
            if exp2:
                want_a = 0x80 if s0["s1c"] == 0 else 0x20
                if so2[0]["A"] != want_a or so2[0]["X"] != s0["s1c"]:
                    cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-常量2] {name} f{s0['f']} X={so2[0]['X']} A=0x{so2[0]['A']:x} 应 X={s0['s1c']} A=0x{want_a:x}")
                if len(so2w) != 1 or so2w[0]["post"] != (so2w[0]["pre"] | want_a):
                    cx["C5"] = cx.get("C5",0)+1; ex.append(f"[C5-W2] {name} f{s0['f']} SO2W 恒等失配")
            else: ngrp["noSO2"] += 1
        # 链：SKM/SO*W→（PC2 时）→ HTP.v04
        last_post = so2w[0]["post"] if len(so2w) and (not sk2 or sk2[0]["z"] == 0) else (so1w[0]["post"] if len(so1w) and sk1 and sk1[0]["z"] == 0 else s0["post"])
        if ib < n and logs[ib]["t"] == "HTP":
            htp = logs[ib]
            if htp["v04"] != last_post:
                cx["C6"] += 1; ex.append(f"[C6-HTP] {name} f{htp['f']} HTP.v04=0x{htp['v04']:x} 装载链尾=0x{last_post:x}")
    out = {"tape": name, "calls": ncall, "side_player": side_p, "side_enemy": side_e,
           "exit": exit_hist, "why": why_hist, "arrival": arrival,
           "groups": {"PC": len(pc), **ngrp}, "int_in_win": niw, "cx": cx,
           "ev": logs, "nex": len(ex)}
    return out, ex


# ───────────────────────── [C8] 与 P5b34 proxsite 挂钩互校 ─────────────────────────
# 两套挂钩、同一批磁带、同一窗口（win=0-N 完全相同）：hit_target_gate 的入口/返回/四写站/
# 在场掩码在两边都挂了点，事件键多重集应双向缺失 0。对不上先分清「哪套量具挂了别的窗口口径」。
PAIRS = [("HTP", "HT_pre"), ("HTQ", "HT_post"), ("WB0", "W4B0"), ("WB1", "W4B1"),
         ("WB2", "W4B2"), ("WB3", "W4B1b"), ("SM1", "W4M19"), ("SM2", "W4M1A")]
def ckey(t, e):
    if t in ("HTP", "HT_pre"):
        return (e["f"], e["s19"], e["s1a"], e["v04"])
    if t in ("HTQ", "HT_post"):
        return (e["f"], e["carry"], e["v04"])
    return (e["f"], e["s19"], e["s1a"], e["pre"], e["post"])
def cross_p5b34(results, pxs, W):
    import os
    W("\n" + "=" * 100 + "\n## [C8] 与 P5b34 proxsite 挂钩（另一套挂钩、同磁带同窗口）互校\n")
    base = lambda p, pre: os.path.basename(p).replace(pre, "").replace(".jsonl", "")
    byname = {base(p, "px_"): p for p in pxs}
    total_miss = 0
    for r in results:
        nm = base(r["tape"], "hg_")
        if nm not in byname:
            W("  [%s] 无对应 px 盘，跳过\n" % nm); continue
        ev1 = r["ev"]; ev2 = load(byname[nm])
        cols = []
        for t1, t2 in PAIRS:
            c1 = collections.Counter(ckey(t1, e) for e in ev1 if e["t"] == t1)
            c2 = collections.Counter(ckey(t2, e) for e in ev2 if e["t"] == t2)
            miss = sum((c1 - c2).values()) + sum((c2 - c1).values())
            total_miss += miss
            cols.append("%s/%s %d/%d %s" % (t1, t2, sum(c1.values()), sum(c2.values()),
                          "一致" if miss == 0 else "**缺失 %d**" % miss))
        W("  [%s] %s\n" % (nm, " ｜ ".join(cols)))
    W("  [C8 合计双向缺失＝%d]%s\n" % (total_miss, " PASS" if total_miss == 0 else " **FAIL**"))
    return total_miss

CKEYS = ["C1", "C2", "C3", "C4", "C5", "C6", "C7"]
def report(path, pxs):
    out, ex = recompute_one(path)
    W = print
    W("\n" + "=" * 100)
    W("## 盘 %s：HT 调用 %d（玩家侧 %d ／ 敌侧 %d）｜ 窗口内 [INT] 的调用 %d\n"
      % (out["tape"], out["calls"], out["side_player"], out["side_enemy"], out["int_in_win"]))
    W("  出口直方＝%s\n" % json.dumps(out["exit"], ensure_ascii=False))
    W("  出口归因＝%s\n" % json.dumps(out["why"], ensure_ascii=False))
    W("  写站到达＝%s\n" % json.dumps(out["arrival"], ensure_ascii=False))
    W("  资格组（PC 组数 / full / noSO1 / noSO2 / zero）＝%s\n" % json.dumps(out["groups"], ensure_ascii=False))
    W("  反例计数 %s ＝ %s ｜ 明细登记 %d 条\n"
      % ("/".join(CKEYS), " ".join("%s=%d" % (k, out["cx"].get(k, 0)) for k in CKEYS), out["nex"]))
    for row in ex[:60]:
        W("    " + row + "\n")
    if len(ex) > 60:
        W("    …（其余 %d 条从略）\n" % (len(ex) - 60))
    return out

def main():
    args = sys.argv[1:]
    paths, pxs, mode = [], [], "main"
    for a in args:
        if a == "--p5b34":
            mode = "px"; continue
        (pxs if mode == "px" else paths).append(a)
    results = [report(p, pxs) for p in paths]
    tot = {k: sum(r["cx"].get(k, 0) for r in results) for k in CKEYS}
    print("\n" + "=" * 100)
    print("## 总计：调用 %d（玩家侧 %d ／ 敌侧 %d）"
          % (sum(r["calls"] for r in results), sum(r["side_player"] for r in results),
             sum(r["side_enemy"] for r in results)))
    print("## 六类硬校验反例：%s" % " ".join("%s=%d" % (k, tot[k]) for k in CKEYS))
    c8 = cross_p5b34(results, pxs, sys.stdout.write) if pxs else 0
    allok = sum(tot.values()) == 0 and c8 == 0
    print("## 裁决：%s（%s）" % ("全部反例为零 ⇒ 四写站到达条件复算闭合"
          if allok else "存在反例 ⇒ 先分清量具 bug 还是规则缺口",
          "PASS" if allok else "FAIL"))
    return 0 if allok else 1

if __name__ == "__main__":
    sys.exit(main())
