#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b63 变异电池：写侧台账／读侧对照／区间口径的判据有没有牙。
期望（含"为什么只该动这些数"）跑前写死；实跑与期望不合记 BAD＝本批不成立。
分档 BASE（基线现算与对照全绿）／THROW（按期望抛）／RED（证人判据按期望变红）
     ／CAUGHT（统计按预测改变）／VACUOUS（构造性空变异）／BAD（判据没牙或期望表不合）。
前置：先跑 bash evidence/p5b63_runs.sh（$1＝那个私有目录，缺省 /tmp/p63_run）；
缺任一件启动即抛，绝不另找旧产物顶包。
用法: python3 evidence/p5b63_battery.py [runDir]
"""
import json, os, subprocess, sys, tempfile
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = os.environ.get("NODE", "/home/ft/.nvm/versions/node/v22.23.2/bin/node")
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p63_run"
LED = os.path.join(WS, "tools", "w446_ledger.js")
STAT = os.path.join(WS, "tools", "w446_static.js")
TMP = tempfile.mkdtemp(prefix="p63bat_")
def need(p):
    if not os.path.isfile(p): raise SystemExit("电池基线输入缺失：%s ⇒ 先跑 bash evidence/p5b63_runs.sh" % p)
    return p
def need_dir(d):
    if not os.path.isdir(d): raise SystemExit("电池基线目录缺失：%s ⇒ 先跑 bash evidence/p5b63_runs.sh" % d)
    return d
def pin_of(t): return json.load(open(need(os.path.join(RUN, t + ".json")), encoding="utf-8"))
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def rows_of(t): return readl(need(os.path.join(RUN, t + ".jsonl")))
def Wrows(t): return [r for r in rows_of(t) if r["t"] == "W"]
def Rrows(t): return [r for r in rows_of(t) if r["t"] == "R"]
def roster_copy(prof, mut=None, name=None):
    d = json.load(open(need(os.path.join(RUN, "w446_static_%s.json" % prof)), encoding="utf-8"))
    if mut: mut(d)
    p = os.path.join(TMP, name or ("roster_%s.json" % prof))
    json.dump(d, open(p, "w", encoding="utf-8"), ensure_ascii=False)
    return p
def static_roster(lo, hi, name):
    p = os.path.join(TMP, name)
    subprocess.run([NODE, STAT, "--lo", hex(lo), "--hi", hex(hi), "--json", p,
                    "--md", p + ".md"], check=True, capture_output=True, text=True, cwd=WS)
    return p
def ledger(extra, roster, tag):
    r = subprocess.run([NODE, LED] + extra + ["--roster", roster,
                       "--jsonl", os.path.join(TMP, tag + ".jsonl"),
                       "--pin", os.path.join(TMP, tag + ".json")],
                       capture_output=True, text=True, cwd=WS)
    return r.returncode, (r.stdout + r.stderr)
BASE = pin_of("led_core0")
res = []
def say(case, cls, why, got=""):
    res.append(cls); print("%-22s %-8s %s %s" % (case, cls, why, got))
# BASE：现算（不跑机器）——发布窗内零写入＋读侧 bit7 全 0，是本批的核心断言
b7r = sum(r["bit7"] for r in Rrows("led_core0"))
if (BASE["writes"], BASE["reads"], b7r, BASE["bit7windows"]) == (0, 28, 0, 0):
    say("BASE_core_b0", "BASE", "发布窗写 0／读 28／读 bit7 0／窗口 0（与已发表 calls=28 同轴）")
else:
    say("BASE_core_b0", "BAD", "基线读数就不是 (0,28,0,0)",
        str((BASE["writes"], BASE["reads"], b7r, BASE["bit7windows"])))
def drop_station(addr_ph):
    def m(d):
        before = len(d["stations"])
        d["stations"] = [s for s in d["stations"] if s["ph"] != addr_ph]
        if len(d["stations"]) == before: raise SystemExit("名册里没有站 %s＝变异没打到靶子" % addr_ph)
    return m
# 名册侧的牙在哪一层：★台账的写手归属来自自建反解（按 ROM 现解码），不是查名册表，
#   所以"名册少一站"不会让台账抛——它会（也必须）让证人 C 现算的归属漏变红。
#   首版把这两条期望成台账抛（THROW），实跑 rc=0 记 BAD：那是期望表把保证安错了层，
#   不是量具没牙。现改成证人层 RED，并加一条不 mutate 的对照（同目录软链、原名册）必须全绿。
WIT = os.path.join(WS, "evidence", "p5b63_witness.py")
def witness_dir(name, prof=None, mut=None):
    """给证人搭一个私有目录：事件流/名册全部软链过来（只读复用，绝不把变异写回 $RUN），
    需要变异时先把那一个软链 unlink 再落真文件。"""
    d = os.path.join(TMP, name); os.makedirs(d, exist_ok=True)
    if not os.path.isdir(need_dir(RUN)): raise SystemExit("电池基线目录缺失：%s" % RUN)
    for fn in sorted(os.listdir(RUN)):
        if fn.startswith(("led_", "w446_static_")):
            os.symlink(os.path.abspath(os.path.join(RUN, fn)), os.path.join(d, fn))
    if prof:
        tgt = os.path.join(d, "w446_static_%s.json" % prof); os.unlink(tgt)
        doc = json.load(open(need(os.path.join(RUN, "w446_static_%s.json" % prof)), encoding="utf-8"))
        mut(doc)
        json.dump(doc, open(tgt, "w", encoding="utf-8"), ensure_ascii=False)
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True, cwd=WS)
    return r.returncode, r.stdout + r.stderr
rc, out = witness_dir("witness_control")
say("BASE_witness_control", "BASE" if rc == 0 else "BAD",
    "同目录软链＋原名册：证人全绿 ⇒ 下面两条变红是变异造成的，不是环境或路径造成的")
for case, ph in (("RED_drop_alias", 0x1fd7b), ("RED_drop_abs", 0x195d0)):
    rc, out = witness_dir(case, "core", drop_station(ph))
    hit = ("C 有" in out) and ("不在名册" in out) and ("ph$%x" % ph in out)
    say(case, "RED" if rc != 0 and hit else "BAD",
        "名册删掉 ph$%x ⇒ 证人 C 现算归属漏必须变红（写手归属由事件流现算，不靠名册自证）" % ph,
        "" if hit else "★没红到位：rc=%d %s" % (rc, out.strip().splitlines()[-1:]))
rc, out = ledger(["--band", "0", "--from", "0"],
                 roster_copy("core", lambda d: d["stations"].__setitem__(0, dict(d["stations"][0], text="sta $04ff")), "m3.json"), "THROW_bad_text")
say("THROW_bad_text", "THROW" if rc != 0 and "名册与 ROM 解码不一致" in out else "BAD",
    "名册文本与 ROM 不合 ⇒ 启动即抛（名册与 ROM 版本脱节不能悄悄跑）")
rc, out = ledger(["--band", "0", "--hi", "0x44f"], need(os.path.join(RUN, "w446_static_core.json")), "THROW_prof_mismatch")
say("THROW_prof_mismatch", "THROW" if rc != 0 and "名册区间" in out else "BAD",
    "core 名册配 adj 区间 ⇒ 抛（不同档不许混用同一份名册）")
# CAUGHT×3：统计必须按预测改变，且改变量可由事件流现算解释
c0w = Wrows("led_core0wide")
for fcut in (3200, 0):
    exp = len([e for e in c0w if e["f"] >= fcut])
    rc, out = ledger(["--band", "0", "--from", str(fcut)], need(os.path.join(RUN, "w446_static_core.json")), "CAUGHT_win%d" % fcut)
    p = json.load(open(os.path.join(TMP, "CAUGHT_win%d.json" % fcut), encoding="utf-8"))
    ok = rc == 0 and p["writes"] == exp and exp != BASE["writes"]
    say("CAUGHT_window%d" % fcut, "CAUGHT" if ok else "BAD",
        "观测窗从 f=3227 挪到 f=%d：写 0→%d（现算子集 %d）⇒ 0 不是量具看不见" % (fcut, p["writes"], exp)
        + ("【首版用 f=4500＝往后挪，在空写窗上写数只可能不减不增⇒构造性空变异，"
           "换成往前挪才有牙】" if fcut == 0 else ""))
# CAUGHT：把区间下沿切到 $044a，带 2 的置位数必须掉下来
b2 = pin_of("led_core2")
lo44a = static_roster(0x446, 0x44a, "roster_44a.json")
rc, out = ledger(["--band", "2", "--hi", "0x44a", "--lo", "0x446"], lo44a, "CAUGHT_cut44a")
p = json.load(open(os.path.join(TMP, "CAUGHT_cut44a.json"), encoding="utf-8")) if rc == 0 else None
ok = rc == 0 and p["b7set"] < b2["b7set"]
say("CAUGHT_cut_044a", "CAUGHT" if ok else "BAD",
    "区间上沿从 $044c 切到 $044a：带 2 置位 %d→%s（$044c 上有置位站，切掉就必须少）"
    % (b2["b7set"], p["b7set"] if p else "抛了"))
# VACUOUS：发布窗本来就是空写，把下沿抬到 $0447 不该动任何读数
lo447 = static_roster(0x447, 0x44c, "roster_447.json")
rc, out = ledger(["--band", "0", "--lo", "0x447", "--hi", "0x44c"], lo447, "VACU_lo447")
p = json.load(open(os.path.join(TMP, "VACU_lo447.json"), encoding="utf-8")) if rc == 0 else None
ok = rc == 0 and (p["writes"], p["reads"], p["readsBit7"]) == (BASE["writes"], BASE["reads"], BASE["readsBit7"])
say("VACUOUS_lo_0447", "VACUOUS" if ok else "BAD",
    "空写窗内抬下沿：写/读/读 bit7 全不变 ⇒ 本批的 0 读数不是靠区间凑出来的")
tot = {k: res.count(k) for k in ("BASE", "THROW", "RED", "CAUGHT", "VACUOUS", "BAD")}
print("电池合计 BASE=%d THROW=%d RED=%d CAUGHT=%d VACUOUS=%d BAD=%d"
      % (tot["BASE"], tot["THROW"], tot["RED"], tot["CAUGHT"], tot["VACUOUS"], tot["BAD"]))
sys.exit(1 if tot["BAD"] else 0)
