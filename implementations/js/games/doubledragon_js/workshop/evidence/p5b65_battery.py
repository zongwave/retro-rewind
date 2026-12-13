#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b65 变异电池：消费形态这条链（静态名册／动态执行流／证人判据）的牙口检查。
期望（含"为什么只该动这些数"）跑前写死；实跑与期望不合记 BAD＝本批不成立。缺省期望 BASE2/THROW3/RED4/CAUGHT2/VACUOUS2。
分档 BASE／THROW（按期望抛）／RED（证人判据按期望变红）／CAUGHT（统计按预测改变且改变量可现算解释）
     ／VACUOUS（构造性空变异，登记不装牙）／BAD。
前置：先跑 bash evidence/p5b65_runs.sh（$1＝那个私有目录，缺省 /tmp/p65_run）；缺任一件启动即抛。
用法: python3 evidence/p5b65_battery.py [runDir]
"""
import io, json, os, subprocess, sys, tempfile
from collections import Counter
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = os.environ.get("NODE", "/home/ft/.nvm/versions/node/v22.23.2/bin/node")
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p65_run"
TR_TOOL = os.path.join(WS, "tools", "c446_trace.js")
WIT = os.path.join(WS, "evidence", "p5b65_witness.py")
TMP = tempfile.mkdtemp(prefix="p65bat_")
FILES = ("c446_forms.json",) + tuple("%s_b%d%s" % (k, b, x) for k in ("tr",) for b in range(4) for x in (".json", ".jsonl")) \
        + tuple("aux_b%d.json" % b for b in range(4)) + tuple("ev_b%d.jsonl" % b for b in range(4))
def need(p):
    if not os.path.isfile(p): raise SystemExit("电池基线输入缺失：%s ⇒ 先跑 bash evidence/p5b65_runs.sh" % p)
    return p
def pin_of(b): return json.load(open(need(os.path.join(RUN, "tr_b%d.json" % b)), encoding="utf-8"))
def rows(p):
    return [json.loads(x) for x in open(need(p), encoding="utf-8").read().strip().split("\n") if x.strip()]
def copy_mut(name, mut):
    """把基线目录里的一份产物拷到 TMP 并就地变异（证人/工具改读 TMP 的那份）。"""
    doc = json.load(open(need(os.path.join(RUN, name)), encoding="utf-8"))
    mut(doc)
    p = os.path.join(TMP, "m_" + name)
    json.dump(doc, open(p, "w", encoding="utf-8"), ensure_ascii=False)
    return p
def trace_run(b, extra, tag):
    r = subprocess.run([NODE, TR_TOOL, "--band", str(b)] + extra
                       + ["--evjsonl", os.path.join(TMP, tag + "_ev.jsonl"),
                          "--jsonl", os.path.join(TMP, tag + ".jsonl"),
                          "--pin", os.path.join(TMP, tag + ".json")],
                       capture_output=True, text=True, cwd=WS)
    return r.returncode, (r.stdout + r.stderr)
def recompute_ctrl(pin, evp):
    cnt, ctrl, b7 = Counter(), set(), set()
    for e in rows(evp):
        k = e["ip"] + ":" + e["text"] + "@" + e["routine"]
        cnt[k] += 1
        if e["bit7"]: b7.add(e["s"])
        elif cnt[k] % pin["sample0"] == 0: ctrl.add(e["s"])
    return len(b7), len(ctrl)
res = []
def say(case, cls, why, got=""):
    res.append(cls); print("%-26s %-8s %s %s" % (case, cls, why, got))
def witness_dir(name, mutfile=None):
    """证人私有目录：其余产物软链复用，只把 mutfile=(基线名, 变异函数) 那份换成变异件。"""
    d = os.path.join(TMP, name); os.makedirs(d, exist_ok=True)
    for fn in FILES:
        if mutfile and fn == mutfile[0]: continue
        os.symlink(os.path.abspath(need(os.path.join(RUN, fn))), os.path.join(d, fn))
    if mutfile:
        doc = json.load(open(need(os.path.join(RUN, mutfile[0])), encoding="utf-8"))
        mutfile[1](doc)
        json.dump(doc, open(os.path.join(d, mutfile[0]), "w", encoding="utf-8"), ensure_ascii=False)
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True, cwd=WS)
    return r.returncode, r.stdout + r.stderr
# ── BASE ────────────────────────────────────────────────────────────────────
B2, E2, V2 = pin_of(2), rows(os.path.join(RUN, "tr_b2.jsonl")), rows(os.path.join(RUN, "ev_b2.jsonl"))
b7c, ctrlc = recompute_ctrl(B2, os.path.join(RUN, "ev_b2.jsonl"))
wev = B2.get("writeEvents") or []
trans = Counter("%d→%d" % ((e["pre"] >> 7) & 1, (e["post_v"] >> 7) & 1) for e in wev)
if (B2["hits"], B2["hitsBit7"], B2["tracesB7"], B2["tracesCtrl"], B2["traces"]) == (len(V2), b7c, b7c, ctrlc, len(E2)) \
   and B2["hitsBit7"] > 0 and B2["truncated"] == sum(t.get("cut", 0) for t in E2) \
   and set(trans) <= {"0→0", "0→1", "1→0", "1→1"} and len(wev) > 0:
    say("BASE_core_b2", "BASE", "带 2 读 %d／位侧 %d／对照 %d／封口 %d 全部与事件流现算相符＋写事件 %d 笔位侧四类穷举"
        % (B2["hits"], B2["hitsBit7"], B2["tracesCtrl"], B2["truncated"], len(wev)))
else:
    say("BASE_core_b2", "BAD", "基线形状就对不上现算", str((B2["hits"], b7c, B2["tracesB7"], ctrlc, B2["traces"], len(E2), dict(trans))))
rc, out = witness_dir("witness_control")
say("BASE_witness_control", "BASE" if rc == 0 else "BAD",
    "同目录软链＋原产物：证人全绿 ⇒ 下面几条变红是变异造成的，不是环境或路径造成的")
# ── THROW：口径参数不合 ⇒ 启动即抛（不消耗跑带时间）────────────────────────
rc, out = trace_run(2, ["--trace", "0"], "THROW_trace0")
say("THROW_trace0", "THROW" if rc != 0 and "--trace 需" in out else "BAD", "预算 0 条指令 ⇒ 抛（trace 长度必须有界）")
rc, out = trace_run(9, [], "THROW_band9")
say("THROW_band9", "THROW" if rc != 0 and "--band 需" in out else "BAD", "带号越界 ⇒ 抛")
rc, out = trace_run(0, ["--wpin", os.path.join(WS, "evidence", "p5b63_ledger_core_b1_pin.json")], "THROW_wpin")
say("THROW_wpin_band", "THROW" if rc != 0 and "窗口钉档与本跑口径不合" in out else "BAD",
    "带 0 的读侧配带 1 的写侧窗口钉档 ⇒ 抛（读写两条链的带/档名/窗必须同源）")
# ── RED：证人判据必须按期望变红 ─────────────────────────────────────────────
def tamper_a(doc):
    doc["tr"][0][1] = (doc["tr"][0][1] + 1) & 0xFF     # 首条指令的 A 改一笔
src = None
for i, t in enumerate(E2):
    if t["ev"]["text"].startswith("lda ") and t["tr"] and t["tr"][0][0] == int(t["ev"]["ip"][3:], 16) + t["ev"].get("len", 3):
        src = i; break
def mut_jsonl(fn):
    def m(doc): pass
    return m
def red_from_jsonl(name, edit, tag, want):
    """改 jsonl 的一条记录：证人必须从执行流现算里抓到。"""
    rows_ = json.loads(json.dumps(E2))
    edit(rows_)
    d = os.path.join(TMP, name); os.makedirs(d, exist_ok=True)
    for fn in FILES:
        if fn == "tr_b2.jsonl": continue
        os.symlink(os.path.abspath(need(os.path.join(RUN, fn))), os.path.join(d, fn))
    with open(os.path.join(d, "tr_b2.jsonl"), "w", encoding="utf-8") as f:
        f.write("\n".join(json.dumps(x, ensure_ascii=False) for x in rows_) + "\n")
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True, cwd=WS)
    hit = want in (r.stdout + r.stderr)
    say(tag, "RED" if r.returncode != 0 and hit else "BAD",
        "%s ⇒ 证人 %s 必须红" % (tag.split("_", 1)[1], want),
        "" if hit else "★没红到位：rc=%d %s" % (r.returncode, (r.stdout + r.stderr).strip().splitlines()[-2:]))
red_from_jsonl("RED_E", lambda rs: rs[0]["tr"].__setitem__(0, [rs[0]["tr"][0][0], (rs[0]["tr"][0][1] + 1) & 0xFF] + rs[0]["tr"][0][2:]),
               "RED_traceA_bump", "E★")
red_from_jsonl("RED_C", lambda rs: rs.append(dict(rs[0], kind="ctrl", ev=dict(rs[0]["ev"], s=max(x["ev"]["s"] for x in rs) + 999))),
               "RED_trace_ghost", "C★")
# 首版拿 writeEvents[0]（0→0 整字节 sta）当靶子：J 对整字节写恒放行＋K 窗口链只消费位侧
# 翻转事件 ⇒ 证人合理地不红＝构造性空变异（见 VACUOUS_write_quiet）。RED 改指进窗口链的首笔。
def b2_open_idx():
    for i, e in enumerate(wev):
        if not ((e["pre"] >> 7) & 1) and ((e["post_v"] >> 7) & 1):
            if any(wev[j]["ea"] == e["ea"] and ((wev[j]["pre"] >> 7) & 1) and not ((wev[j]["post_v"] >> 7) & 1)
                   for j in range(i + 1, len(wev))):
                return i
    raise SystemExit("带 2 没有开口且随后闭口的 0→1 写事件＝基线形状变了")
oi = b2_open_idx()
def mut_setv(doc):
    doc["writeEvents"][oi]["post_v"] = (doc["writeEvents"][oi]["post_v"] ^ 0x40)  # 位 7 不动，只翻 setV 的位 6
rc, out = witness_dir("witness_setv", ("tr_b2.json", mut_setv))
hit = "K★" in out
say("RED_write_postv_setv", "RED" if rc != 0 and hit else "BAD",
    "把带 2 首笔开口（f%d %s，随后有闭口）写事件的写后值翻位 6 ⇒ setV 进现算六元组，证人 K★ 必须红"
    % (wev[oi]["f"], wev[oi]["ip"]),
    "" if hit else "★没红到位：rc=%d %s" % (rc, out.strip().splitlines()[-2:]))
def mut_quiet(doc):
    doc["writeEvents"][0]["post_v"] = (doc["writeEvents"][0]["post_v"] ^ 0x40)
rc, out = witness_dir("witness_quiet", ("tr_b2.json", mut_quiet))
q0 = wev[0]
quiet = rc == 0 and "FAIL=[]" in out and not ((q0["pre"] >> 7) & 1) and not ((q0["post_v"] >> 7) & 1) \
        and q0["text"].split()[0] in ("sta", "stx", "sty")
say("VACUOUS_write_quiet", "VACUOUS" if quiet else ("BAD" if rc == 0 else "BAD"),
    "首笔写事件 f%d %s `%s` 位侧 0→0：J 对整字节写恒放行＋K 窗口链只消费位侧翻转事件 ⇒ 值层不设判据"
    "（自纠 7 把值层降为登记的边界，登记为构造性空变异，不是判据缺牙）" % (q0["f"], q0["ip"], q0["text"]),
    "" if quiet else "★形状不合预期：rc=%d %s" % (rc, out.strip().splitlines()[-2:]))
TARGET = (0x13745, 0x13743, "BRANCH")
in_roster = any(f["pc"] == TARGET[1] and f["tag"] == TARGET[2]
                for s in json.load(open(need(os.path.join(RUN, "c446_forms.json")), encoding="utf-8"))["stations"]
                if s["ph"] == TARGET[0] for f in s["forms"])
hit_tr = any(t["ev"]["ip"] == "ph$%05x" % TARGET[0] and any(r[0] == TARGET[1] for r in t["tr"]) for r in [E2] for t in r)
if not (in_roster and hit_tr):
    say("RED_I_roster_cut", "BAD", "靶子（ph$13745 的 ph$13743 BRANCH）不在名册或没被执行到＝基线形状变了")
else:
    def cut_form(doc):
        for s in doc["stations"]:
            if s["ph"] == TARGET[0]:
                s["forms"] = [f for f in s["forms"] if not (f.get("pc") == TARGET[1] and f.get("tag") == TARGET[2])]
    rc, out = witness_dir("witness_I", ("c446_forms.json", cut_form))
    hit = "I★" in out
    say("RED_I_roster_cut", "RED" if rc != 0 and hit else "BAD",
        "静态名册删掉 ph$13745 在 ph$13743 的 BRANCH 形态 ⇒ 证人 I★（实现形态⊆名册）必须漏（含比逐 pc 逐 tag）",
        "" if hit else "★没红到位：rc=%d %s" % (rc, out.strip().splitlines()[-2:]))
# ── CAUGHT：统计按预测改变，且改变量能由事件流现算解释 ──────────────────────
rc, out = trace_run(2, ["--sample0", "32"], "CAUGHT_s0")
if rc != 0:
    say("CAUGHT_sample0_32", "BAD", "变异跑本身失败：" + out.strip().splitlines()[-1:])
else:
    p = json.load(open(os.path.join(TMP, "CAUGHT_s0.json"), encoding="utf-8"))
    nb, nc = recompute_ctrl(p, os.path.join(TMP, "CAUGHT_s0_ev.jsonl"))
    ok = p["sample0"] == 32 and p["tracesCtrl"] == nc and nc > B2["tracesCtrl"] and p["tracesB7"] == B2["tracesB7"] \
        and p["hits"] == B2["hits"]
    say("CAUGHT_sample0_32", "CAUGHT" if ok else "BAD",
        "对照采样步长 64→32：读笔不变（%d）、位侧 trace 不变（%d）、对照 %d→%s 且与那跑自己的事件流现算相符"
        % (B2["hits"], B2["tracesB7"], B2["tracesCtrl"], p["tracesCtrl"]))
rc, out = trace_run(0, ["--from", "0"], "CAUGHT_from")
if rc != 0:
    say("CAUGHT_from0", "BAD", "变异跑本身失败：" + out.strip().splitlines()[-1:])
else:
    p = json.load(open(os.path.join(TMP, "CAUGHT_from.json"), encoding="utf-8"))
    wide = rows(os.path.join(TMP, "CAUGHT_from_ev.jsonl"))
    b0 = pin_of(0)
    sub = [e for e in wide if e["f"] >= b0["from"]]
    pub0 = rows(os.path.join(RUN, "ev_b0.jsonl"))
    # s 是随窗口起点平移的全局序号（放宽窗多出 f<3227 的前 14 笔）：事件身份比较去 s，另证平移恒定。
    strip = lambda es: [{k: v for k, v in e.items() if k != "s"} for e in es]
    shift = {a["s"] - b["s"] for a, b in zip(sub, pub0)}
    same = (len(sub) == len(pub0) and len(shift) == 1
            and json.dumps(strip(sub), ensure_ascii=False) == json.dumps(strip(pub0), ensure_ascii=False))
    ok = rc == 0 and p["hits"] > b0["hits"] and same
    say("CAUGHT_from0", "CAUGHT" if ok else "BAD",
        "带 0 观测窗从 f=%d 挪到 f=0：读 %d→%d（放宽窗去掉 f<%d 那段后与发布窗事件流逐条相同，"
        "全局序号 s 恒定平移 %s） ⇒ 带 0 位侧 0 笔不是量具看不见"
        % (b0["from"], b0["hits"], p["hits"], b0["from"], shift.pop() if len(shift) == 1 else shift))
# ── VACUOUS：只动人读 md 的档位，钉档与事件流必须一动不动 ───────────────────
rc, out = trace_run(2, ["--per", "3", "--tracemd", os.path.join(TMP, "VACU.md")], "VACU_per")
if rc != 0:
    say("VACUOUS_per_md", "BAD", "变异跑本身失败：" + out.strip().splitlines()[-1:])
else:
    same_pin = open(os.path.join(TMP, "VACU_per.json"), encoding="utf-8").read() == \
               open(need(os.path.join(RUN, "tr_b2.json")), encoding="utf-8").read()
    same_tr = open(os.path.join(TMP, "VACU_per.jsonl"), encoding="utf-8").read() == \
              open(need(os.path.join(RUN, "tr_b2.jsonl")), encoding="utf-8").read()
    md_diff = os.path.getsize(os.path.join(TMP, "VACU.md")) != \
              os.path.getsize(os.path.join(RUN, "tr_b2.md")) if os.path.isfile(os.path.join(RUN, "tr_b2.md")) else True
    say("VACUOUS_per_md", "VACUOUS" if (same_pin and same_tr) else "BAD",
        "--per 64→3 只改人读 md 的每站取样条数：钉档与执行流逐字节不变（登记为构造性空变异，"
        "本批判据不依赖它；md 尺寸是否随之变：%s）" % ("变" if md_diff else "没变"))
tot = {k: res.count(k) for k in ("BASE", "THROW", "RED", "CAUGHT", "VACUOUS", "BAD")}
print("电池合计 BASE=%d THROW=%d RED=%d CAUGHT=%d VACUOUS=%d BAD=%d"
      % (tot["BASE"], tot["THROW"], tot["RED"], tot["CAUGHT"], tot["VACUOUS"], tot["BAD"]))
sys.exit(1 if tot["BAD"] else 0)
