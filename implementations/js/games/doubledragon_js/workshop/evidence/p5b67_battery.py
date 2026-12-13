#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b67 变异电池：给"取值形态／装载生效／链序"三层判据装牙齿。
每条变异只改一份输入（pin 或 jsonl），跑证人，看指定判据是否变红。
分类：BASE 基线全绿／CAUGHT 指定判据红／RED 有红但不是指定判据（判读要写）／
      REGISTER 摘判据类，只登记不计数／VACUOUS 变异没改变任何输入／BAD 预期外。
所有变异都在临时目录里做，绝不改共享工作区的已发表件。
★两条 P5b66 立的规矩照用：新增判据必须同时进 run() 的判据键表；判据读数现算，不硬编码结论。
用法: python3 evidence/p5b67_battery.py [基线runDir=/tmp/p67_run]"""
import json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p67_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b67_witness.py")
KEYS = ["A", "B★", "C★", "D★", "E★", "F★", "G★", "H", "I★", "J"]   # ★一律 strip 后的短标签
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def run(d):
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out = r.stdout + r.stderr; tags = []
    if "FAIL=" in out:
        tail = out.split("FAIL=", 1)[1].split("\n", 1)[0]
        for k in KEYS:
            if '"%s' % k in tail: tags.append(k.strip())
    return r.returncode, tags, out
def mut(d, band, fn):
    """band=-1 ⇒ 四带同改。有些判据的读数是四带聚合的（SITE 逐带覆盖、总量取四带合计），
       只改一带会被别的带的干净值顶掉，变异就打不到地方（M18 首版就这么空转了一轮）。"""
    bands = range(4) if band < 0 else [band]
    for bb in bands:
        p = os.path.join(d, "b%d.json" % bb); e = os.path.join(d, "b%d.jsonl" % bb)
        o = load(p); L = readl(e); fn(o, L, bb); save(p, o); writl(e, L)
def pick_site(o, kinds, band):
    """按形态挑一个有样本的站；没有样本就抛 NoTeeth（避免构造性空变异）。"""
    for r in o["siteRows"]:
        if r["win"] > 0 and str(r["kind"]) in kinds: return r
    raise NoTeeth("带%d 没有 %s 形态的站" % (band, kinds))
class NoTeeth(Exception): pass
def ev_of(L, site, pred=lambda e: True):
    return [e for e in L if e["t"] == "W" and e["site"] == site and e["win"] and pred(e)]

CASES = []
# M01 立即数站写入值被改掉 bit7（低 7 不动 ⇒ 只有 C★ 该红）
def m_imm(o, L, b):
    r = pick_site(o, {"立即数"}, b); E = ev_of(L, r["site"])
    if not E: raise NoTeeth("带%d 立即数站 %s 没有窗内样本" % (b, r["site"]))
    E[0]["post"] ^= 0x80
CASES.append(("M01 立即数站某笔 post 翻掉 bit7（值自校验应红，低 7 直方图不该动）", ["C★"], 0, m_imm))
# M02 自身改写站写入值改掉 bit7（低 7 不动 ⇒ I★ 不该红）
def m_self(o, L, b):
    r = pick_site(o, {"自身改写"}, b); E = ev_of(L, r["site"])
    if not E: raise NoTeeth("带%d 自身改写站没有样本" % b)
    E[0]["post"] ^= 0x80
CASES.append(("M02 自身改写站某笔 post 翻掉 bit7（pre→post 现算应红）", ["D★"], 0, m_self))
# M03 抹掉一笔 RMW 读回写标记 ⇒ 因子 2 恒等与逐笔 pre→post 双双该红
def m_rmwmark(o, L, b):
    E = [e for e in L if e["t"] == "W" and e.get("rmwRead")]
    if not E: raise NoTeeth("带%d 没有 RMW 读回写" % b)
    E[0]["rmwRead"] = 0
CASES.append(("M03 抹掉一笔 RMW 读回写标记（因子 2 恒等应红）", ["E★"], 0, m_rmwmark))
# M04 读回写改成"真的改了值"
def m_rmwval(o, L, b):
    E = [e for e in L if e["t"] == "W" and e.get("rmwRead")]
    if not E: raise NoTeeth("带%d 没有 RMW 读回写" % b)
    E[0]["post"] = (E[0]["post"] + 1) & 0xff
CASES.append(("M04 读回写那笔改成改了值（读回写必须 post==pre 应红；低 7 直方图同红属预期）", ["E★", "I★"], 0, m_rmwval))
# M05 删掉"派发前同槽又被改写"的那笔 ⇒ 失配失去证人 ⇒ G★ 该红
def m_over(o, L, b):
    W = sorted([e for e in L if e["t"] == "W" and e["win"] and not e.get("rmwRead")], key=lambda e: e["s"])
    R = {}
    for e in L:
        if e["t"] == "R": R.setdefault(e["x"], []).append(e)
    for e in W:
        if not e.get("edge"): continue
        cand = [x for x in R.get(e["slot"], []) if x["s"] > e["s"]]
        if not cand: continue
        nx = [x for x in W if x["slot"] == e["slot"] and e["s"] < x["s"] < cand[0]["s"]]
        if nx and (cand[0]["raw7"] & 0x7f) != (e["post"] & 0x7f):
            L.remove(nx[-1]); return
    raise NoTeeth("带%d 没有「派发前同槽又被改写」的样本" % b)
CASES.append(("M05 删掉「派发前同槽又被改写」那笔（生效失配失去证人，G★ 应红；事件计数与直方图同红属预期）",
               ["A", "F★", "G★", "I★"], 0, m_over))
# M06 改一条派发的变址寄存器 X ⇒ 分桶错位
def m_x(o, L, b):
    # 首版随便挑 R[3]：那是 boot 段派发，本带窗内低 7 变化的生效证人都落在发布窗里，
    # 改它不会被任何一笔边用到 ⇒ 变异空转。现在专挑「某笔边的第一条后续派发」这一条。
    W = sorted([e for e in L if e["t"] == "W" and e["win"] and e.get("edge") and not e.get("rmwRead")],
               key=lambda e: e["s"])
    byx = {}
    for e in L:
        if e["t"] == "R": byx.setdefault(e["x"], []).append(e)
    for e in W:
        cand = [x for x in byx.get(e["slot"], []) if x["s"] > e["s"]]
        if cand:
            cand[0]["x"] = (cand[0]["x"] + 1) % 7
            return
    raise NoTeeth("带%d 没有一条派发被低 7 变化当成生效证人" % b)
CASES.append(("M06 改一条派发的 X（分桶键错位，边图三分应红）", ["F★"], 0, m_x))
# M07 事件序打乱
def m_seq(o, L, b):
    L[5]["s"], L[6]["s"] = L[6]["s"], L[5]["s"]
CASES.append(("M07 相邻两条事件交换 s（全局序号线判据应红）", ["A"], 0, m_seq))
# M08 pin 的回解计数被改
def m_unres(o, L, b): o["startAttrib"]["unres"] = 1
CASES.append(("M08 pin 声称有 1 笔起始 PC 未回解（A 应红）", ["A"], 0, m_unres))
# M09 低 7 稳定性标签被改
def m_low7(o, L, b):
    r = pick_site(o, {"自身改写"}, b)
    if r.get("low7stable") is None: raise NoTeeth("带%d 该站没算低 7 稳定性" % b)
    r["low7stable"] = not r["low7stable"]
CASES.append(("M09 把自身改写站的低 7 稳定性翻面（256 值全域现算应红）", ["D★"], 0, m_low7))
# M10 窗内链序否证被塞进总量
def m_badin(o, L, b): o["chain"]["badIn"] = 1
CASES.append(("M10 chain.badIn 改成 1（链序总量的双向对账应红）", ["J"], 0, m_badin))
# M11 摘掉站的形态标签 ⇒ 该站脱离值自校验（登记：C★／D★ 认 kind 才查）
def m_unkind(o, L, b):
    r = pick_site(o, {"立即数", "自身改写"}, b); r["kind"] = "未归属"
CASES.append(("M11 摘掉一个站的形态标签（脱检 ⇒ 只登记，说明值自校验按 kind 取站）", [], 0, m_unkind, "REGISTER"))
# M12 造一对「账上自洽」的窗内链序否证（站点行与总量同改）⇒ 双向对账骗得过，
#   但 J 还有一条「发布窗内否证必须为 0」的绝对零 ⇒ 应红。
#   （旧版目标「抹掉窗外否证」已无样本：通道④装好后四带窗外否证全零，样本不足不算牙。）
def m_jfake(o, L, b):
    r = next((x for x in o["siteRows"] if x.get("chainOk")), None)
    if not r: raise NoTeeth("带%d 没有带链序证人的站" % b)
    r["chainBadIn"] = 1; r["chainBad"] = (r.get("chainBad") or 0) + 1
    r["chainBadEx"] = [{"f": 0, "win": 1, "why": "变异伪造", "got": r["site"], "root": r["site"]}]
    o["chain"]["badIn"] = o["chain"].get("badIn", 0) + 1
    o["chain"]["bad"] = o["chain"].get("bad", 0) + 1
CASES.append(("M12 造一对账上自洽的窗内链序否证（双向对账骗得过，绝对零应红）", ["J"], -1, m_jfake))
# M13 构造性空变异
def m_none(o, L, b): pass
CASES.append(("M13 什么都不改（应被 VACUOUS 探测器抓到）", [], 0, m_none, "VACUOUS"))
# M14 站点挪到名册外（伪装成另一条已证段内的写站）
def m_site(o, L, b):
    r = pick_site(o, {"立即数"}, b)
    old = r["site"]
    r["site"] = "ph$0fff0"; r["bytes"] = [0x8d, 0x43, 0x00, 0x00]; r["ph"] = "ph$0fff3"
    for e in L:
        if e["t"] == "W" and e["site"] == old: e["site"] = "ph$0fff0"; e["ph"] = 0x0fff3
CASES.append(("M14 把一个观测站挪到静态名册外（UNPROVEN 与越名册理由核应红）", ["H"], 0, m_site))

# M15 静态预判形否证被塞进站点行（C★ 的预判形分支应红）
def m_predbad(o, L, b):
    r = next((x for x in o["siteRows"] if x.get("predText")), None)
    if not r: raise NoTeeth("带%d 没有带静态预判形的站" % b)
    r.setdefault("predBad", {})["$00→$7f"] = 1
CASES.append(("M15 给带静态预判形的站塞一笔否证（C★ 预判形分支应红）", ["C★"], 0, m_predbad))
# M16 读回写豁免超过该站 rmwRead（豁免窗口吞真否证 ⇒ C★ 应红）
def m_predskip(o, L, b):
    r = next((x for x in o["siteRows"] if (x.get("rmwRead") or 0) > 0), None)
    if not r: raise NoTeeth("带%d 没有 RMW 读回写样本" % b)
    r["predSkip"] = (r.get("predSkip") or 0) + r["rmwRead"]
CASES.append(("M16 读回写豁免量超过该站 rmwRead（豁免窗口上限应红）", ["C★"], 0, m_predskip))

# M17 族读通道清零（与执行方式无关的那条通道没牙 ⇒ J 应红）
def m_famread(o, L, b): o["chain"]["famRead"] = 0
CASES.append(("M17 族读通道读数改成 0（与执行方式无关的那条通道没牙 ⇒ J 应红）", ["J"], 0, m_famread))
# M18 把"只有 P5b66 名册覆盖"的站改成静态基址＝$43 ⇒ H 的理由核应红（真缺口不许顶名）
def m_base43(o, L, b):
    r = next((x for x in o["siteRows"] if x.get("bytes") and x["bytes"][1] not in (0x43, 0x00)
              and x.get("mn") == "sta" and x["win"] > 0), None)
    if not r: raise NoTeeth("带%d 没有基址在 $43 之外的 sta 站" % b)
    r["bytes"][1] = 0x43; r["text"] = "sta $43,X"
CASES.append(("M18 把越 p5b51 名册的站改成静态基址＝$43（H 的理由核应红：那是名册真缺口）", ["H"], -1, m_base43))

def main():
    if not os.path.isfile(os.path.join(BASE, "witness.txt")):
        raise SystemExit("基线未就绪：%s ⇒ 先跑 bash evidence/p5b67_runs.sh %s" % (BASE, BASE))
    res = {"BASE": 0, "CAUGHT": 0, "RED": 0, "REGISTER": 0, "VACUOUS": 0, "BAD": 0}
    def newdir():
        d = tempfile.mkdtemp(prefix="p67mv.")
        for f in os.listdir(BASE):
            if os.path.isfile(os.path.join(BASE, f)): shutil.copy(os.path.join(BASE, f), d)
        return d
    rc, tags, out = run(BASE)
    res["BASE"] += (rc == 0 and not tags)
    print("M00 BASE 基线全绿 rc=%d %s" % (rc, "OK" if rc == 0 else out[-600:]))
    for c in CASES:
        name, want, band, fn = c[0], c[1], c[2], c[3]
        kind = c[4] if len(c) > 4 else "CAUGHT"
        d = newdir()
        try:
            bands = range(4) if band < 0 else [band]
            src = {}
            for bb in bands:
                src["b%d.json" % bb] = load(os.path.join(d, "b%d.json" % bb))
                src["b%d.jsonl" % bb] = readl(os.path.join(d, "b%d.jsonl" % bb))
            mut(d, band, fn)
            # ★比解析后的内容，不比原始字节：pin 以 indent=1 写出，json.dump 重排一定让字节不等，
            #   首版因此把「什么都不改」的 M13 当成有改动放过（判据标签也一并规范化后再比）。
            same = True
            for f, before in src.items():
                now = load(os.path.join(d, f)) if f.endswith(".json") else readl(os.path.join(d, f))
                if now != before: same = False; break
            if same:
                res["VACUOUS" if kind == "VACUOUS" else "BAD"] += 1
                print("%s [%s] 变异没有改变任何输入（构造性空变异）" % (name, "OK" if kind == "VACUOUS" else "BAD"))
                continue
            rc2, t2, out2 = run(d)
        except NoTeeth as ex:
            res["BAD"] += 1
            print("%s [BAD] 样本不足：%s" % (name, ex)); continue
        except Exception as ex:
            res["BAD"] += 1
            print("%s [BAD] 变异装配失败：%s" % (name, ex)); continue
        if kind == "REGISTER":
            res["REGISTER"] += 1
            print("%s [REGISTER] 变异后 rc=%d 判据=%s（登记，不计 CAUGHT）" % (name, rc2, t2))
        elif set(want) and set(t2) == set(want):
            res["CAUGHT"] += 1; print("%s [CAUGHT] 红在指定判据 %s" % (name, t2))
        elif set(t2) - set(want):
            res["RED"] += 1; print("%s [RED] 指定 %s，实际 %s ⇒ 判读：%s" % (name, want, t2, out2.split("FAIL=", 1)[1][:180] if "FAIL=" in out2 else ""))
        else:
            res["BAD"] += 1; print("%s [BAD] rc=%d 判据=%s（既没全中也不是超集）" % (name, rc2, t2))
    print("统计：BASE=%d CAUGHT=%d RED=%d REGISTER=%d VACUOUS=%d BAD=%d"
          % (res["BASE"], res["CAUGHT"], res["RED"], res["REGISTER"], res["VACUOUS"], res["BAD"]))
    return 0 if res["BAD"] == 0 else 1
sys.exit(main())
