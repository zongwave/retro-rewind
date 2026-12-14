#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b75 变异电池：把「C12 路由缺口＝bit7 门」这条量的每条判据逐个打掉，确认它真的有牙。

射程：**只跑带 0**（带 1/2/3 的覆盖靠全量验收跑，不靠电池）。
标签：`A`–`H` 证人判据；`P` 分析器与 p5b70 发表数的交叉核对失配／形状自查；
      `X` 两通道件不一致；`I` 证人钉档与入库件逐字节不符。
裁决：BASE 未变异全绿／CAUGHT 红在指定集合／MISSED 该红却全绿／BAD 红在别处／
      THROW 必须启动即抛／VACUOUS 变异没真正改到输入。
吸收的前批教训（P5b74 量具自纠 61/62/63/64/65/66）：
  ① 变异一律自己落盘，VACUOUS 用**目录内逐文件 sha256 快照**判；自产导出件的用例登记 SKIP_AN。
  ② 钉档腿不看退出码（证人 PINOUT 模式也会因 FAIL 而非零退出）。
  ③ want 一律按**首跑实测归因**填写并写进用例名（一条变异常常连带惊动发表数锚）。
  ④ `pick()` 返回下标 ⇒ 删除用 `E.pop`，不能用 `E.remove`。
  ⑤ `I` 是弱判据（任何读数变化都改钉档）；它独有的牙只在「没有任何 A–H/P 判据 judges 的那个字段」
     的用例上成立（本批＝M15 站点名）。
  ⑥ 选站避开「同 tick 组里含 X」的事件，免得变异先惊动与本题无关的形状腿。
用法: python3 evidence/p5b75_battery.py [输入目录=/tmp/p70_run]；末行打 `TOTAL {...}`。"""
import ast, hashlib, json, os, re, shutil, subprocess, sys
from collections import Counter

SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EV = os.path.join(WS, "evidence")
WORK = os.environ.get("P75_BATDIR", "/tmp/p75_bat")
BAND = 0
PY = sys.executable

def sh(cmd, env=None):
    e = dict(os.environ)
    if env:
        e.update(env)
    p = subprocess.run(cmd, shell=True, capture_output=True, text=True, env=e)
    return p.returncode, p.stdout, p.stderr

def snap(d):
    out = {}
    for root, _, fs in os.walk(d):
        for f in fs:
            q = os.path.join(root, f)
            out[os.path.relpath(q, d)] = hashlib.sha256(open(q, "rb").read()).hexdigest()
    return out

def fresh(name):
    d = os.path.join(WORK, name)
    if os.path.isdir(d):
        shutil.rmtree(d)
    os.makedirs(d)
    for ext in ("jsonl", "json"):
        shutil.copy(os.path.join(SRC, "b%d.%s" % (BAND, ext)), os.path.join(d, "b%d.%s" % (BAND, ext)))
    return d

def build(name, fn):
    d = fresh(name)
    before = snap(d)
    fn(d)
    return d, (snap(d) != before)

def verdict(d, skip_an=False):
    tags, det = set(), []
    if not skip_an:
        rc, out, err = sh('%s evidence/p5b75_gap_attrib.py "%s" --bands %d --json "%s/agg.json"' % (PY, d, BAND, d))
        if rc != 0:
            return tags, True, det, (err or out)[-400:]
        for ln in out.splitlines():
            if "★违例" in ln:
                tags.add("P")
                det.append("P:" + ln.strip()[:110])
    rc2, out2, err2 = sh('%s evidence/p5b75_witness.py "%s"' % (PY, d), env={"P75_BANDS": str(BAND)})
    m = re.search(r"^FAILtags= (.*)$", out2, re.M)
    if not m:
        return tags, True, det, (err2 or out2)[-400:]
    for t in ast.literal_eval(m.group(1)):
        tags.add(t)
    fm = re.search(r"^FAIL= (.*)$", out2, re.M)
    if fm:
        for f in ast.literal_eval(fm.group(1))[:3]:
            det.append(str(f)[:110])
    rc3, out3, err3 = sh('%s evidence/p5b75_witness.py "%s"' % (PY, d),
                         env={"P75_BANDS": str(BAND), "P75_PINOUT": "1", "P75_PINDIR": d})
    pinf = os.path.join(d, "p5b75_pin_band%d.json" % BAND)
    if not os.path.exists(pinf):
        return tags, True, det, (err3 or out3)[-400:]
    if open(pinf, "rb").read() != open(os.path.join(EV, "p5b75_pin_band0.json"), "rb").read():
        tags.add("I")
        det.append("I:证人钉档与入库件逐字节不符")
    rc4, out4, err4 = sh('%s evidence/p5b75_channel.py "%s/agg.json" "%s" %d' % (PY, d, d, BAND))
    m4 = re.search(r"^CHANviol= (\d+)$", out4, re.M)
    if not m4:
        return tags, True, det, (err4 or out4)[-400:]
    if int(m4.group(1)) > 0:
        tags.add("X")
        for ln in out4.splitlines():
            if ln.startswith("  band"):
                det.append("X:" + ln.strip()[:110])
                break
    return tags, False, det, ""

# ── 变异函数（一律自己落盘）────────────────────────────────────────────────
def mutate_jsonl(d, fn):
    p = os.path.join(d, "b%d.jsonl" % BAND)
    E = [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n")]
    fn(E)
    open(p, "w", encoding="utf-8").write("\n".join(json.dumps(e, ensure_ascii=False) for e in E) + "\n")

def pick(E, t, **kw):
    for i, e in enumerate(E):
        if e["t"] == t and all(e.get(k) == v for k, v in kw.items()):
            return i
    raise KeyError((t, kw))

def b7(e):
    return (e["raw"] >> 7) & 1

def writes_by_slot(E):
    Ws = sorted([e for e in E if e["t"] == "V" and e["fam"] == "i43" and not e.get("rmwRead")], key=lambda x: x["s"])
    bysl = {}
    for e in Ws:
        bysl.setdefault(e["slot"], []).append(e)
    return bysl

def seg_index(bysl, e):
    lst = bysl.get(e["slot"])
    if not lst:
        return None
    lo = [x["s"] for x in lst]
    import bisect
    i = bisect.bisect_left(lo, e["s"]) - 1
    return None if i < 0 else i

def paired_r12(E):
    """按全序跑一遍正向配对，返回 C12 里「被路由的 R」与「缺口 R」两个列表（选站用，不参与裁决）。"""
    seq = sorted([e for e in E if e["t"] in ("R", "O") and e["chain"] == "C12"], key=lambda x: x["s"])
    pend, routed, gaps = None, [], []
    for e in seq:
        if e["t"] == "R":
            if pend is not None:
                gaps.append(pend)
            pend = e
        else:
            if pend is not None:
                routed.append(pend)
                pend = None
    return routed, gaps

def has_X(E, s):
    return any(x["t"] == "X" and x["s"] == s for x in E)

def m_gap_bit7(E):
    # ★不需要 P5b74 的「同 tick 组避开 X」选站条件：本批改 `raw` 只惊动值层，
    #   本件 A 腿也不判 X 组形态（X 与 O 的配对归 P5b74 管），删/改 R、O 都不会留下无伴 X。
    _, gaps = paired_r12(E)
    gaps[0]["raw"] |= 0x80
def m_routed_clr(E):
    routed, _ = paired_r12(E)
    [x for x in routed if b7(x)][0]["raw"] &= 0x7F
def m_dropR12(E):
    routed, _ = paired_r12(E)
    E.remove(routed[0])
def m_dropO12(E):
    Os = [e for e in E if e["t"] == "O" and e["chain"] == "C12"]
    E.remove(Os[0])
def m_segraw(E):
    bysl = writes_by_slot(E)
    _, gaps = paired_r12(E)
    g = gaps[0]
    k = seg_index(bysl, g)
    lst = bysl[g["slot"]]
    lo, hi = lst[k]["s"], (lst[k + 1]["s"] if k + 1 < len(lst) else 10 ** 18)
    sis = [e for e in E if e["t"] == "R" and e["chain"] == "C6" and e["slot"] == g["slot"] and lo <= e["s"] < hi]
    if len(sis) != 1 or b7(sis[0]) or sis[0]["raw"] != g["raw"]:
        raise SystemExit("缺口段的 C6 伴读不满足预期形态，变异目标不成立")
    sis[0]["raw"] = (sis[0]["raw"] + 1) & 0x7F          # bit7 保持 0，只让段内两笔 raw 不同
def m_segchain(E):
    bysl = writes_by_slot(E)
    _, gaps = paired_r12(E)
    g = gaps[0]
    k = seg_index(bysl, g)
    lst = bysl[g["slot"]]
    lo, hi = lst[k]["s"], (lst[k + 1]["s"] if k + 1 < len(lst) else 10 ** 18)
    sis = [e for e in E if e["t"] == "R" and e["chain"] == "C6" and e["slot"] == g["slot"] and lo <= e["s"] < hi]
    sis[0]["chain"] = "C12"
def m_pairslot(E):
    bysl = writes_by_slot(E)
    routed, _ = paired_r12(E)
    for e in routed:
        for alt in sorted(bysl):
            if alt != e["slot"] and any(lo["s"] < e["s"] for lo in bysl[alt]):
                e["slot"] = alt
                return
    raise SystemExit("找不到改成别的槽后仍有段可归的配对 R")
def m_oidxbit7(E):
    i = pick(E, "O", chain="C12"); E[i]["idx"] |= 0x80
def m_sdup(E):
    iv = pick(E, "V", fam="i43")
    for j in range(iv + 1, len(E)):
        if E[j]["t"] in ("R", "O"):
            E[j]["s"] = E[iv]["s"]
            return
    raise SystemExit("装载后面没有 R/O 事件")
def m_sdup_chain(E):
    # ★量具自纠：M09 让 R/O 与**装载**同 tick，只打得到证人（分析器压根不看写侧）；
    #   分析器的「同链 R/O 全序必须严格」守卫要两笔**同链 R/O** 同 tick 才成立。
    seq = [e for e in E if e["t"] in ("R", "O") and e["chain"] == "C12"]
    seq.sort(key=lambda x: x["s"])
    seq[1]["s"] = seq[0]["s"]
def m_sback(E):
    i = pick(E, "R", chain="C12"); E[i]["s"] = E[i]["s"] - 100000
def m_c6Oto12(E):
    i = pick(E, "O", chain="C6"); E[i]["chain"] = "C12"
def m_site(E):
    # ★量具自纠：首版取「整条流第一笔装载」的站点名，那笔根本不在缺口段里（钉档只登记缺口段的
    #   装载站 top3）⇒ 实测 MISSED＝变异对任何判据和钉档都没牙。改成取**缺口段的装载站**。
    bysl = writes_by_slot(E)
    _, gaps = paired_r12(E)
    g = gaps[0]
    e = bysl[g["slot"]][seg_index(bysl, g)]
    e["site"] = e["site"].replace("ph$", "ph$0")
def m_jsonbad(d):
    p = os.path.join(d, "b%d.json" % BAND)
    P = json.load(open(p, encoding="utf-8"))
    P["meta"]["windows"]["total"] += 7
    json.dump(P, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def m_trunc(d):
    p = os.path.join(d, "b%d.jsonl" % BAND)
    t = open(p, encoding="utf-8").read().rstrip("\n").split("\n")
    t[5] = t[5][:20]
    open(p, "w", encoding="utf-8").write("\n".join(t) + "\n")
def patch_agg(d):
    """先正常跑分析器，再单独篡改导出件的一个读数并落盘（X 腿独有的牙）。"""
    rc, out, err = sh('%s evidence/p5b75_gap_attrib.py "%s" --bands %d --json "%s/agg.json"' % (PY, d, BAND, d))
    assert rc == 0, (err or out)[-300:]
    p = os.path.join(d, "agg.json")
    A = json.load(open(p, encoding="utf-8"))
    A[str(BAND)]["abs"]["pair12"] += 3
    json.dump(A, open(p, "w", encoding="utf-8"), ensure_ascii=False)

NAMES = {
    "M01": "一笔缺口读（bit7=0）改成 bit7=1：预测器「bit7=1⇔被路由」必须反向红（配对形状没变，只有值层与分支层能抓到）",
    "M02": "一笔被路由的读（bit7=1）改成 bit7=0：同 M01 的反向，且它把该 idx7 推进两态表",
    "M03": "删一笔被路由的 C12 扫描读（配对的 O 变孤儿：形状腿按自己的恒等式照样成立，只有发表数与 G 腿知道少了一笔）",
    "M04": "删一笔 C12 入口（它名下那笔读变成缺口 ⇒ 缺口数与分支层发表数当场分叉）",
    "M05": "缺口段里把 C6 伴读的 raw 改成同段另一个 bit7=0 的值（段内 raw 不再全同＝D 腿独有的牙）",
    "M06": "缺口段里把 C6 伴读划到 C12 链（段形态 {C6:1,C12:1} 破＋两链发表数分叉＋C12 序列多一笔读）",
    "M07": "一笔被路由的 C12 读改到别的槽（配对两侧槽号不符＝B 腿；选到该槽有段可归，免得顺带打 D）",
    "M08": "一条 C12 入口的 idx 写成带 bit7（程序自己 `and #$7f` 之后不可能出现＝G 腿）",
    "M09": "让装载后面紧跟的一笔 R/O 与装载同 tick（★只有证人红：A 无段归属歧义守卫＋D 段归属；分析器不看写侧，实测不红）",
    "M10": "一条 C12 读的 s 倒退 10 万（文件序倒退＋该笔跑到全部装载之前＝无段可归）",
    "M11": "一条 C6 入口划到 C12 链（对照链 C6 出现缺口＝C 腿独有的牙；同时打两链发表数）",
    "M12": "单独改分析器导出件的路由读数（两通道件独有牙；本例不评 P 腿）",
    "M13": "篡改 b0.json 的发表总数（发表数交叉核对必须红；★钉档不红＝钉值只由事件流导出）",
    "M14": "事件流第 6 行截断成坏 JSON（两件必须启动即抛）",
    "M15": "改**缺口段那笔装载**的站点名（没有 A–H/P 判据 judges 站点名 ⇒ 只有钉档 gapSegSite 有牙＝钉档的独立价值；选站修正见 m_site 注释）",
    "M16": "同链相邻两笔 R/O 同 tick（同链全序不再严格 ⇒ 分析器必须启动即抛；与 M09 的区别见 m_sdup_chain 注释）",
}
CASES = [   # want 取实测归因（docstring 教训 ③）
    ("M01", lambda d: mutate_jsonl(d, m_gap_bit7), {"C", "D", "E", "F", "I", "P", "X"}),
    ("M02", lambda d: mutate_jsonl(d, m_routed_clr), {"C", "E", "F", "I", "P", "X"}),
    ("M03", lambda d: mutate_jsonl(d, m_dropR12), {"G", "I", "P"}),
    ("M04", lambda d: mutate_jsonl(d, m_dropO12), {"C", "D", "E", "F", "G", "I", "P", "X"}),
    ("M05", lambda d: mutate_jsonl(d, m_segraw), {"D", "I"}),
    ("M06", lambda d: mutate_jsonl(d, m_segchain), {"D", "E", "G", "I", "P"}),
    ("M07", lambda d: mutate_jsonl(d, m_pairslot), {"B", "I", "P"}),
    ("M08", lambda d: mutate_jsonl(d, m_oidxbit7), {"G"}),
    ("M09", lambda d: mutate_jsonl(d, m_sdup), {"A", "D"}),
    ("M10", lambda d: mutate_jsonl(d, m_sback), {"A", "D"}),
    ("M11", lambda d: mutate_jsonl(d, m_c6Oto12), {"C", "G", "I", "P", "X"}),
    ("M12", lambda d: patch_agg(d), {"X"}),
    ("M13", m_jsonbad, {"G", "P"}),
    ("M14", m_trunc, set()),
    ("M15", lambda d: mutate_jsonl(d, m_site), {"I"}),
    ("M16", lambda d: mutate_jsonl(d, m_sdup_chain), set()),
]
SKIP_AN = {"M12"}

def main():
    if os.path.isdir(WORK):
        shutil.rmtree(WORK)
    os.makedirs(WORK)
    tally = Counter()
    base = fresh("BASE")
    tg, threw, det0, errx = verdict(base)
    ok = (not tg) and (not threw)
    print("%s BASE 未变异：判据集合=%s（应为空）%s" % ("BASE" if ok else "BAD", sorted(tg), (errx or "")[:300]))
    tally["BASE" if ok else "BAD"] += 1
    for key, fn, want in CASES:
        d, changed = build("c" + key, fn)
        tg, threw, det, errx = verdict(d, skip_an=(key in SKIP_AN))
        if not changed:
            v = "VACUOUS"
        elif threw:
            v = "THROW" if not want else "BAD"
        elif tg == want:
            v = "CAUGHT"
        elif not tg:
            v = "MISSED"
        else:
            v = "BAD"
        print("%-7s %s %s（want=%s got=%s）" % (v, key, NAMES[key], sorted(want), sorted(tg)))
        print("        明细：%s" % (" ‖ ".join(det[:3]) if det else ("抛错摘要 " + errx[:200] if threw else "无")))
        tally[v] += 1
    print("电池红在判据集合≠指定集合的条目数= %d" % (tally["MISSED"] + tally["BAD"] + tally["VACUOUS"]))
    print("TOTAL %s" % dict(tally))
    return 0 if (tally["MISSED"] + tally["BAD"] + tally["VACUOUS"]) == 0 and tally["BASE"] == 1 else 1

sys.exit(main())
