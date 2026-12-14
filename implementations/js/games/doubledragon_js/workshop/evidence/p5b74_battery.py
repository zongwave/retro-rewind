#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b74 变异电池：把路由索引轨迹量具的每条判据逐个打掉，确认它真的有牙。

射程：**只跑带 0**（带 1/2/3 的覆盖靠全量验收跑，不靠电池）。
标签：`A`–`I` 证人判据；`P` 分析器与 p5b70 发表数的交叉核对失配；`X` 两通道件不一致；`I` 证人钉档与入库件不符。
裁决：BASE 未变异全绿／CAUGHT 红在指定集合／MISSED 该红却全绿／BAD 红在别处／
      THROW 必须启动即抛／VACUOUS 变异没真正改到输入。
★三条来自前批的教训已经吸收进代码：
  ① 量具自纠 56：变异一律自己落盘，VACUOUS 用**目录内逐文件 sha256 快照**判（只看 jsonl/json
     会把「只改分析器导出件」的 M14 误判成没改）；自产导出件的用例登记在 SKIP_AN，
     verdict 不再重跑分析器，否则重新生成的导出件会把篡改覆盖掉。
  ② 钉档腿不看退出码：证人即便在 PINOUT 模式下也会因判据 FAIL 而非零退出，
     拿退出码判成败会把一堆本该 CAUGHT 的用例误判成 BAD。
  ③ want 一律按**首跑实测归因**填写并写进用例名：一条变异常常连带惊动发表数锚
     （改一条入口的 idx ⇒ 「不同 idx 数」发表数也跟着变），那是事实而不是我预期的判据。
  ④ ★`I`（证人钉档与入库件逐字节不符）是**弱判据**：任何读数变化都会改钉档，所以它出现在
     几乎所有改到事件的用例里。钉档独有的牙只在 `M18`（改站点名：没有任何 A–H/P 判据 judges
     站点名 ⇒ 只有钉档能抓）。`M19` 是 `I` 的反向对照：只改发表数不改事件流 ⇒ `I` 不红。
  ⑤ ★两通道定义分叉（M12/M13 上 `X` 红的真实原因）：分析器的「段内 handler 数」直接数段内
     出现过的 handler 名，证人则是先取该段所有 `(链,idx)` 键、再经键表展开成 handler 名。
     函数性成立时两个定义重合（基线带 CHANviol=0），函数性被破坏时两者按各自定义分叉。
     ⇒ 这给了 `X` 牙，但也说明**基线带上 X 与 H 腿共享同一个前提**（函数性），不是两条完全
     独立的证据；两通道的射程声明因此要加这一句。
用法: python3 evidence/p5b74_battery.py [输入目录=/tmp/p70_run]；末行打 `TOTAL {...}`。"""
import ast, hashlib, json, os, re, shutil, subprocess, sys
from collections import Counter

SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EV = os.path.join(WS, "evidence")
WORK = os.environ.get("P74_BATDIR", "/tmp/p74_bat")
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
    """跑分析器＋证人＋两通道＋钉档比对 ⇒ (标签集合, 是否抛错, 明细, 抛错摘要)。"""
    tags, det, tg_pin = set(), [], False
    if not skip_an:
        rc, out, err = sh('%s evidence/p5b74_route_traj.py "%s" --bands %d --json "%s/agg.json"' % (PY, d, BAND, d))
        if rc != 0:
            return tags, True, det, (err or out)[-400:]
        for ln in out.splitlines():
            if "★违例" in ln:
                tags.add("P")
                det.append("P:" + ln.strip()[:110])
    rc2, out2, err2 = sh('%s evidence/p5b74_witness.py "%s"' % (PY, d), env={"P74_BANDS": str(BAND)})
    m = re.search(r"^FAILtags= (.*)$", out2, re.M)
    if not m:
        return tags, True, det, (err2 or out2)[-400:]
    for t in ast.literal_eval(m.group(1)):
        tags.add(t)
    fm = re.search(r"^FAIL= (.*)$", out2, re.M)
    if fm:
        for f in ast.literal_eval(fm.group(1))[:3]:
            det.append(str(f)[:110])
    rc3, out3, err3 = sh('%s evidence/p5b74_witness.py "%s"' % (PY, d),
                         env={"P74_BANDS": str(BAND), "P74_PINOUT": "1", "P74_PINDIR": d})
    pinf = os.path.join(d, "p5b74_pin_band%d.json" % BAND)
    if not os.path.exists(pinf):
        return tags, True, det, (err3 or out3)[-400:]
    tg_pin = open(pinf, "rb").read() != open(os.path.join(EV, "p5b74_pin_band0.json"), "rb").read()
    if tg_pin:
        tags.add("I")
        det.append("I:证人钉档与入库件逐字节不符")
    rc4, out4, err4 = sh('%s evidence/p5b74_channel.py "%s/agg.json" "%s" %d' % (PY, d, d, BAND))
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

def own_map(E):
    """(槽, 段号) -> 该段名下入口笔数。挑「名下有入口」的装载用：
    否则删掉/改掉的是一段没人消费的装载，恒等腿确实无从可红（M06b 就是这个对照）。"""
    import bisect
    Ws = sorted([e for e in E if e["t"] == "V" and e["fam"] == "i43" and not e.get("rmwRead")], key=lambda x: x["s"])
    bysl = {}
    for e in Ws:
        bysl.setdefault(e["slot"], []).append(e)
    ss = dict((k, [x["s"] for x in v]) for k, v in bysl.items())
    cnt = {}
    for e in E:
        if e["t"] != "O":
            continue
        lst = bysl.get(e["slot"])
        if not lst:
            continue
        o = bisect.bisect_left(ss[e["slot"]], e["s"]) - 1
        if o >= 0:
            cnt[(e["slot"], o)] = cnt.get((e["slot"], o), 0) + 1
    tickhas = {}
    for e in E:
        tickhas.setdefault(e["s"], set()).add(e["t"])
    return bysl, cnt, tickhas

def rich_write(bysl, cnt, tickhas):
    """挑一笔「名下有入口」且**同 tick 组里没有 X**的装载。
    后半个条件是量具自纠 64：首版取排序后第一个 rich 站，恰好落在 (0,2) 段——
    那笔装载与一笔 X 同 tick（X 的伴笔），删掉它以后那个 X 变成「流中无伴」，
    于是 A 腿（同 tick 组形态）先红，把「恒等腿该抓装载删除」这条主线挤掉了。
    排除同 tick 含 X 的候选，变异就只惊动与装载归属有关的判据。"""
    for k in sorted([k for k in cnt if cnt[k] > 0]):
        if k[1] == 0:
            continue                     # 首笔装载：删掉会让整段入口失去归属，与 M06b 的对照职责重叠
        lst = bysl[k[0]]
        if ((lst[k[1]]["post"] ^ lst[k[1] - 1]["post"]) & 0x7F) == 0:
            continue                     # 前后同值：删掉后入口改归的仍是同一个 7 位索引 ⇒ 恒等腿无从可红
        if "X" not in tickhas.get(lst[k[1]]["s"], ()):
            return lst[k[1]]
    raise SystemExit("找不到同 tick 不含 X 的 rich 装载")

def m_oidsx(E):
    i = pick(E, "O", chain="C6"); E[i]["idx"] = (E[i]["idx"] + 1) & 0x7F
def m_oidsb7(E):
    i = pick(E, "O", chain="C6"); E[i]["idx"] |= 0x80
def m_rraw(E):
    i = pick(E, "R", chain="C6"); E[i]["raw"] = (E[i]["raw"] + 1) & 0xFF
def m_oslot(E):
    i = pick(E, "O", chain="C6"); E[i]["slot"] = 4
def m_delO(E):
    E.pop(pick(E, "O", chain="C6"))
def m_delV(E):
    bysl, cnt, th = own_map(E); E.remove(rich_write(bysl, cnt, th))
def m_delV0(E):
    E.pop(pick(E, "V", fam="i43"))   # 量具自纠 63：pick 返回下标，必须 pop 不能 remove
def m_vidx7(E):
    bysl, cnt, th = own_map(E)
    e = rich_write(bysl, cnt, th)
    e["post"] = (e["post"] & 0x80) | ((e["post"] + 1) & 0x7F)
def m_xback(E):
    # 量具自纠 66：首版只把 X 的 s 减 1，但前一笔的 s 恰好就是 s-1（相邻 tick），
    # 改完仍然非降序 ⇒ 变异自己没牙（实测 MISSED）。改成前一笔 s 减一，倒退是构造性保证的。
    for i in range(1, len(E)):
        if E[i]["t"] == "X" and E[i - 1]["s"] > 0:
            E[i]["s"] = E[i - 1]["s"] - 1
            return
    raise SystemExit("找不到可改的出口事件")
def m_sdup(E):
    iv = pick(E, "V", fam="i43")
    for j in range(iv + 1, len(E)):
        if E[j]["t"] in ("V", "R", "O"):
            E[j]["s"] = E[iv]["s"]
            return
    raise SystemExit("装载后面没有 W/R/O 事件")
def m_sback(E):
    i = pick(E, "R"); E[i]["s"] = E[i]["s"] - 1000
def m_xx(E):
    grp = {}
    for i, e in enumerate(E):
        grp.setdefault(e["s"], []).append(i)
    cands = sorted([k for k, v in grp.items() if len(v) == 2 and sorted(E[i]["t"] for i in v) == ["R", "X"]])
    j = grp[cands[0]][0]
    E.insert(j, dict(E[j], t="X", how="fake"))
def m_chain(E):
    i = pick(E, "O", chain="C12"); E[i]["chain"] = "C6"
def m_multi(E):
    idxs = {}
    for i, e in enumerate(E):
        if e["t"] == "O" and e["chain"] == "C6":
            idxs.setdefault(e["idx"], []).append(i)
    ix = sorted([k for k, v in idxs.items() if len(v) > 1])[0]
    E[idxs[ix][1]]["handler"] = E[idxs[ix][1]]["handler"] + "_x"
def m_delR(E):
    E.pop(pick(E, "R", chain="C12"))
def m_vslot(E):
    i = pick(E, "V", fam="i43"); E[i]["slot"] = 9
def m_ofback(E):
    Os = [i for i, e in enumerate(E) if e["t"] == "O"]
    for k in range(1, len(Os)):
        i, h = Os[k], Os[k - 1]
        if E[h]["f"] > 0:
            E[i]["f"] = E[h]["f"] - 1
            return
    raise SystemExit("找不到能造成帧号倒退的入口")
def m_site(E):
    i = pick(E, "V", fam="i43")
    E[i]["site"] = E[i]["site"].replace("ph$", "ph$0")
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
    rc, out, err = sh('%s evidence/p5b74_route_traj.py "%s" --bands %d --json "%s/agg.json"' % (PY, d, BAND, d))
    assert rc == 0, (err or out)[-300:]
    p = os.path.join(d, "agg.json")
    A = json.load(open(p, encoding="utf-8"))
    A[str(BAND)]["abs"]["nO"] += 3
    json.dump(A, open(p, "w", encoding="utf-8"), ensure_ascii=False)

NAMES = {
    "M01": "一条 C6 入口的 idx 改成另一个 7 位值（连带「不同 idx 数」发表数锚）",
    "M02": "一条入口的 idx 被写成带 bit7（掩码后仍等于装载值 ⇒ 只有 bit7 子判据能抓）",
    "M03": "一条扫描环读值 +1（只打 R 腿恒等，别的腿不知道 R.raw 的存在）",
    "M04": "一条入口改到别的槽（该槽装载值不同 ⇒ 恒等腿）",
    "M05": "删一条入口（只有发表数交叉核对与 G 腿知道总数）",
    "M06": "删一笔「名下有入口、前一笔索引低 7 位不同、同 tick 无 X」的装载（入口改归到别的 7 位值 ⇒ 恒等腿＋发表数＋钉档三处齐红；三个选站条件各见 rich_write/own_map 注释）",
    "M06b": "删整条流第一笔装载（它名下没有入口、且是首笔 ⇒ 恒等腿与段归属腿确实无从可红，只有计数腿红＝对 M06 的显式对照）",
    "M07": "一笔「名下有入口」的装载索引低 7 位 +1（bit7 保留 ⇒ 该段入口恒等必红）",
    "M08": "一条出口的 s 改小 1（文件序 s 倒退；分析器的子集守卫不该被惊动）",
    "M09": "让紧随装载的 W/R/O 与装载同 tick（归属歧义 ⇒ 分析器必须启动即抛）",
    "M10": "一条 R 的 s 倒退 1000（改到全部装载之前 ⇒ 无段可归＋段内 R 之和红；A 红是「往回流里挪事件」的构造性副作用，不是独立判据）",
    "M11": "在已有 {R,X} 的 tick 上再插一笔 X（同 tick 组必须恰为两笔）",
    "M12": "一条 C12 入口的链改成 C6（两链计数＋函数性＋段内 handler 分布＋钉档红；X 红的原因见本文件 docstring 教训 ⑤「两通道定义分叉」）",
    "M13": "让同一 (链,idx) 出现第二个 handler 名（函数性＋段内分布＋分析器自查＋钉档红；X 同 M12）",
    "M14": "单独改分析器导出件的一个绝对读数（两通道件独有牙；本例不评 P 腿）",
    "M15": "删一条 C12 扫描环读值（R−O == earlyBpl；同时让它配对的出口变成流中无伴 X）",
    "M16": "一笔装载写到槽 9（写手槽域必须 ⊆ 0..6）",
    "M17": "把一条入口的帧号改到比前一条更小（帧号沿 s 单调不减）",
    "M18": "改一笔装载的站点名（没有判据 judges 站点名 ⇒ 只有钉档有牙＝钉档的独立价值）",
    "M19": "篡改 b0.json 的发表总数（发表数交叉核对必须红；★钉档不红＝钉值只由事件流导出，本例没动流 ⇒ I 并非无差别全红）",
    "M20": "事件流第 6 行截断成坏 JSON（两件必须启动即抛）",
}
CASES = [   # want 一律取第二跑实测归因（docstring 教训 ③）；归因变化已写进 NAMES
    ("M01", lambda d: mutate_jsonl(d, m_oidsx), {"B", "G", "I", "P"}),
    ("M02", lambda d: mutate_jsonl(d, m_oidsb7), {"B", "G", "I", "P"}),
    ("M03", lambda d: mutate_jsonl(d, m_rraw), {"B", "I"}),
    ("M04", lambda d: mutate_jsonl(d, m_oslot), {"B", "I"}),
    ("M05", lambda d: mutate_jsonl(d, m_delO), {"G", "I", "P"}),
    ("M06", lambda d: mutate_jsonl(d, m_delV), {"B", "G", "I", "P"}),
    ("M06b", lambda d: mutate_jsonl(d, m_delV0), {"G", "I", "P"}),
    ("M07", lambda d: mutate_jsonl(d, m_vidx7), {"B", "I"}),
    ("M08", lambda d: mutate_jsonl(d, m_xback), {"A"}),
    ("M09", lambda d: mutate_jsonl(d, m_sdup), set()),
    ("M10", lambda d: mutate_jsonl(d, m_sback), {"A", "B", "C", "I"}),
    ("M11", lambda d: mutate_jsonl(d, m_xx), {"A", "G", "I", "P"}),
    ("M12", lambda d: mutate_jsonl(d, m_chain), {"F", "G", "H", "I", "P", "X"}),
    ("M13", lambda d: mutate_jsonl(d, m_multi), {"F", "H", "I", "P", "X"}),
    ("M14", lambda d: patch_agg(d), {"X"}),
    ("M15", lambda d: mutate_jsonl(d, m_delR), {"A", "G", "I", "P"}),
    ("M16", lambda d: mutate_jsonl(d, m_vslot), {"E", "I"}),
    ("M17", lambda d: mutate_jsonl(d, m_ofback), {"A", "I"}),
    ("M18", lambda d: mutate_jsonl(d, m_site), {"I"}),
    ("M19", m_jsonbad, {"G", "P"}),
    ("M20", m_trunc, set()),
]
SKIP_AN = {"M14"}          # 自产导出件 ⇒ verdict 不重跑分析器（否则篡改会被重新生成的文件覆盖）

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
