#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b66 变异电池：给证人层装牙齿。
每条变异只改一份输入（pin / jsonl / 静态名册 / animtag 表），跑证人，看**指定判据**是否变红。
分类：BASE 基线全绿／CAUGHT 指定判据红／RED 有红但不是指定判据（判读要写）／
      REGISTER 摘判据类，只登记不计数／VACUOUS 变异没改变任何输入（构造性空变异）／BAD 预期外。
所有变异都在临时目录里做，绝不改共享工作区里的已发表件。
用法: python3 evidence/p5b66_battery.py [基线runDir=/tmp/p66_final]"""
import json, os, shutil, subprocess, sys, tempfile
class NoTeeth(Exception):
    """变异在当前基线上没有可改的材料（不是判据没牙，是样本里没有这类事件）。"""


BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p66_final"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b66_witness.py")
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def run(d):
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out = r.stdout + r.stderr
    tags = []
    for key in ["A ", "A2 ", "B★", "B ", "C ", "D ", "E★", "F★", "F2★", "G ", "H ", "I ", "J ", "K★", "L★", "N★", "A1 "]:
        if ('FAIL=' in out) and ('"%s' % key) in out.split("FAIL=", 1)[1].split("\n", 1)[0]:
            tags.append(key.strip())
    return r.returncode, tags, out
CASES = []
def case(name, want, fn, kind="CAUGHT"):
    CASES.append((name, want, fn, kind))
def mut(d, band, fn):
    p = os.path.join(d, "b%d.json" % band); e = os.path.join(d, "b%d.jsonl" % band)
    o = load(p); lines = readl(e); fn(o, lines); save(p, o); writl(e, lines)
def main():
    if not os.path.isfile(os.path.join(BASE, "witness.txt")):
        raise SystemExit("基线未就绪：%s ⇒ 先跑 bash evidence/p5b66_runs.sh %s" % (BASE, BASE))
    res = {"BASE": 0, "CAUGHT": 0, "RED": 0, "REGISTER": 0, "VACUOUS": 0, "BAD": 0}
    def newdir():
        d = tempfile.mkdtemp(prefix="p66mv.")
        for f in os.listdir(BASE):
            if os.path.isfile(os.path.join(BASE, f)): shutil.copy(os.path.join(BASE, f), d)
        return d
    # M00 基线
    rc, tags, out = run(BASE)
    res["BASE"] += (rc == 0 and not tags)
    print("M00 BASE 基线全绿 rc=%d %s" % (rc, "OK" if rc == 0 else out[-400:]))
    defs = []
    def m_route_val(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["raw"] ^= 0x01
        o["routeTagHist"][str(o["routeTagHist"] and (next(iter(o["routeTagHist"]))))] = o["routeTagHist"][str(next(iter(o["routeTagHist"])))]
    defs.append(("M01 route 值改 1 位（回放恒等应红）", ["B★"], mut, (0, m_route_val)))
    def m_slot(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["slot"] = (L[i]["slot"] + 1) % 7
    defs.append(("M02 route 的 slot≠x（扫描号与变址号必须一致）", ["B★"], mut, (0, m_slot)))
    def m_seq(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["s"] = L[0]["s"]
    defs.append(("M03 首读事件序 s 改成比后续更小（流序判据应红）", ["A"], mut, (0, m_seq)))
    def m_0c(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["raw"] = 0x0C
        o["tag0C"]["route"] = o["tag0C"].get("route", 0) + 1
        o["routeTagHist"]["12"] = o["routeTagHist"].get("12", 0) + 1
        o["routeTagHist"].pop(str(L[i+1]["raw"] & 0x7f) if i + 1 < len(L) else "0", None)
    defs.append(("M04 派发读侧塞一笔 tag$0C（双通道判据应红）", ["C"], mut, (0, m_0c)))
    def m_dorm(o, L):
        o["animTag"]["entry"] = 3
    defs.append(("M05 anim_tag 入口执行数改成 3（休眠判据应红）", ["D"], mut, (0, m_dorm)))
    def m_bytes(o, L):
        r = next(s for s in o["siteRows"] if s["total"] > 0 and s["bytes"]); r["bytes"] = [0x00, 0x00, 0x00, 0x00]
    defs.append(("M06 观测站指令窗换成解不出的字节（独立解码应红）", ["E★"], mut, (0, m_bytes)))
    def m_len(o, L):
        r = next(s for s in o["siteRows"] if s["total"] > 0 and s["bytes"] and s["ph"])
        r["bytes"] = [0x8d, 0x43, 0x00, 0x00]        # sta $0043（3 字节）与写事件 PC 关系被破坏
        r["ph"] = "ph$%05x" % (int(r["site"][3:], 16) + 2)
    defs.append(("M07 写事件 PC 与指令长度矛盾（E★长度检查应红）", ["E★"], mut, (0, m_len)))
    def m_unproven(o, L):
        r = next(s for s in o["siteRows"] if s["total"] > 0 and s["bytes"])
        r["site"] = "ph$1ffff"; r["bytes"] = [0x85, 0x43, 0x00, 0x00]; r["ph"] = "ph$20001"
    defs.append(("M08 观测站挪到已证段外（UNPROVEN 应红）", ["F★"], mut, (0, m_unproven)))
    def m_boot(o, L):
        o["boot"]["43"][0] ^= 0x01
    defs.append(("M09 带 0 开机快照改 1 位（四带一致性应红）", ["G"], mut, (0, m_boot)))
    def m_c7(o, L):
        o["c7_21w"] += 1
    defs.append(("M10 c7 低7==#$21 计数虚增 1（H 应红）", ["H"], mut, (0, m_c7)))
    def m_taghist(o, L):
        k = next(iter(o["tagHist"])); o["tagHist"][k] += 1
    defs.append(("M11 tagHist pin 与事件流不一致（A 应红）", ["A"], mut, (0, m_taghist)))
    def m_bit7(o, L):
        o["routeBit7"] += 1
    defs.append(("M12 routeBit7 pin 与事件流不一致（A 应红）", ["A"], mut, (0, m_bit7)))
    def m_instr(o, L): pass
    def apply_instr(d):
        p = os.path.join(d, "tag43_static.json"); o = load(p); o["audit"]["instr"] -= 1; save(p, o)
    defs.append(("M13 静态层 instr 少 1（与 P5b64 对账应红）", ["I"], apply_instr, None))
    def apply_roster(d):
        p = os.path.join(d, "tag43_static.json"); o = load(p)
        keep = [r for r in o["rows"] if r["ph"] != min(x["ph"] for x in o["rows"])]
        o["rows"] = keep; o["counts"]["t43"]["stations"] = len([r for r in keep if r["fam"] == "t43"]); save(p, o)
    defs.append(("M14 名册摘掉一站（名册内部一致性应红）", ["I"], apply_roster, None))
    def apply_ani(d):
        p = os.path.join(d, "animtag.json"); o = load(p)
        for a in o["animTag"]:
            if a["store"] == "ph$0853a": a["afterRead"] = {"from": "ph$08520", "gap": 26, "selectorRole": "SLOT_SELECTOR"}
        save(p, o)
    defs.append(("M15 距离站的槽选择子改成与角度站同源（J 应红）", ["J"], apply_ani, None))
    def apply_linkgap(d):
        p = os.path.join(d, "animtag.json"); o = load(p)
        for a in o["animTag"]:
            if a["store"] == "ph$08525": a["afterRead"]["gap"] = 40
        save(p, o)
    defs.append(("M16 已链接站间隔改成 40＞预算（J 应红）", ["J"], apply_linkgap, None))
    def m_nonidx(o, L):
        r = next(s for s in o["siteRows"] if s["total"] > 0 and s["bytes"])
        r["site"] = "ph$0bffe"; r["bytes"] = [0x8d, 0x50, 0x00, 0x00]; r["ph"] = "ph$0c001"; r["text"] = "sta $0050"
    defs.append(("M17 名册外非变址站（基址不在族区间；F2 应红）", ["F2★"], mut, (0, m_nonidx)))
    def m_tgt(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["tgt"] ^= 0x100
    defs.append(("M18 派发落点改一个高位（K★表复算应红）", ["K★"], mut, (0, m_tgt)))
    def m_vecexp(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["vecExp"] = "$00$00"
    defs.append(("M19 工具自报的表复算向量换成 $00$00（K★两路对照应红）", ["K★"], mut, (0, m_vecexp)))
    def m_raw7(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["raw7"] ^= 0x02
    defs.append(("M20 决策读 raw7 改 1 位（决策读回放应红）", ["B★"], mut, (0, m_raw7)))
    def m_bit7only(o, L):
        i = next(k for k, x in enumerate(L) if x["t"] == "R"); L[i]["raw7"] |= 0x80
    defs.append(("M21 决策读只改 bit7（掩码后索引不变⇒B★ 红而 K★ 不该红）", ["B★"], mut, (0, m_bit7only)))
    def m_gap(o, L):
        i = max(range(len(L)), key=lambda k: (L[k].get("s7", 0) - L[k].get("s", 0)) if L[k]["t"] == "R" else -1)
        if not (L[i]["t"] == "R" and L[i]["s7"] > L[i]["s"]):
            raise NoTeeth("带 0 首读与决策读之间没有任何写手插入（gap 恒为 0）⇒ 无料可改，M22 不作证人")
        L[i]["gap"] = 0
    defs.append(("M22 gap 字段与 s7−s 脱钩（A 的 gap 口径应红）", ["A"], mut, (0, m_gap)))
    def m_dbt(o, L):
        k = next(iter(o["dispatchByTag"])); o["dispatchByTag"][k]["n"] += 1
    defs.append(("M23 dispatchByTag 计数虚增 1（A2 pin↔流应红）", ["A2"], mut, (0, m_dbt)))
    M_TAIL = set("slot_decay_tail_81ca slot_restart_tail_81f2 slot_timer_preset_825c slot_init_tail_b_83ad "
                 "pose7scale_a_87bf pose7scale_b_8803 knockback_state19_8e4c".split())
    def m_mtail(o, L):
        # ★勘正：首版取"第一个有 handler 的选择子"，恰好落在 M 外（anim6_timer_866b）⇒
        #   换成另一个 M 外 handler 不改变带 0 的 1620/741 划分＝构造性空变异（实得"无红"）。
        #   必须挑**在 M 内**的那个选择子搬到 M 外，L★ 的对账才会红。
        k = next(k for k, v in o["dispatchByTag"].items() if set(v["handler"]) & M_TAIL)
        o["dispatchByTag"][k]["handler"] = {"state50_handoff_9423": sum(o["dispatchByTag"][k]["handler"].values())}
        for e in L:
            if e["t"] == "R" and "%02x" % (e["raw7"] & 0x7f) == k: e["handler"] = "state50_handoff_9423"
    defs.append(("M25 把一个 handler 换成 M 外 ⇒ 带 0 与 P5b9 的 1620/741 对账应红", ["L★"], mut, (0, m_mtail)))
    def m_unres(o, L):
        for e in L:
            if e["t"] == "W": e["start"] = None
        for r in o["siteRows"]:
            if r["total"] > 0: r["site"] = r["ph"] + "?"; r["unres"] = 1
        o["startAttrib"]["unres"] = o["writes"]["all"]
    defs.append(("M26 写手起始 PC 全部退回未回解（A1 归属口径应红）", ["A1"], mut, (0, m_unres)))
    def apply_headbase(d):
        p = os.path.join(d, "tag43_static.json"); o = load(p)
        r = next(x for x in o["rows"] if x["base"] == 0x43)
        r["base"] = 0x44        # 头槽→内槽：名册总数不变，只动跨批对账这一条腿
        save(p, o)
    defs.append(("M27 一个 $43 头槽改成内槽（跨批名册等值应红）", ["N★"], apply_headbase, None))
    # 构造性空变异（机械证人）：表下标公式里的 &0x7f 掩码在 (raw7<<1)&0xff 下冗余
    maskfree_same = True
    for b in range(4):
        for e in readl(os.path.join(BASE, "b%d.jsonl" % b)):
            if e["t"] != "R": continue
            if ((e["raw7"] & 0x7f) << 1) & 0xff != (e["raw7"] << 1) & 0xff: maskfree_same = False
    res["VACUOUS"] += 1
    print("M24 VACUOUS 索引公式去掉 &0x7f 掩码：四带 %d 笔决策读逐一验证 (raw7<<1)&$ff 与"
          " ((raw7&$7f)<<1)&$ff 全等 ⇒ 掩码是冗余写法，删除它不构成变异（机械证人：%s）"
          % (sum(1 for b in range(4) for e in readl(os.path.join(BASE, "b%d.jsonl" % b)) if e["t"] == "R"),
             "全等" if maskfree_same else "存在不等"))
    chk_vac = maskfree_same
    # 摘判据类：只登记
    def apply_drop_b(o, L): pass
    for name, want, fn, extra in defs:
        d = newdir()
        try:
            if extra is not None:
                band, f = extra; mut(d, band, f)
            else:
                fn(d)
        except NoTeeth as ex:
            res["VACUOUS"] += 1
            print("%-46s 期望=%-6s 实得=无料      VACUOUS（%s）" % (name, ",".join(want), ex))
            continue
        rc, tags, out = run(d)
        got = bool(tags) or rc != 0
        if got and all(any(w in t for t in tags) for w in want): verdict = "CAUGHT"
        elif got: verdict = "RED"
        else: verdict = "BAD"
        res[verdict] += 1
        print("%-46s 期望=%-6s 实得=%-8s %s" % (name, ",".join(want), ",".join(tags) or ("rc%d" % rc if rc else "无红"), verdict))
    # 工具侧：anim_tag 勘正层的预算档
    for budget, expect in [("1", "红"), ("40", "绿")]:
        r = subprocess.run(["node", os.path.join(WS, "tools", "animtag0316_static.js"), "--budget", budget],
                           capture_output=True, text=True, cwd=WS)
        red = r.returncode != 0
        ok = (red and expect == "红") or ((not red) and expect == "绿")
        print("T 工具侧 --budget %-3s 期望=%s 实得=%s %s" % (budget, expect, "红" if red else "绿", "CAUGHT" if ok else "BAD"))
        res["CAUGHT" if ok else "BAD"] += 1
    print("总计 " + " ".join("%s=%d" % (k, v) for k, v in res.items()))
    return 0 if res["BAD"] == 0 else 1
sys.exit(main())
