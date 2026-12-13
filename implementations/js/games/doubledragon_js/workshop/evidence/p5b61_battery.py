#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b61 变异电池：四条 bcs 臂子程序复算的对拍判据 C1..C7 到底有没有牙。
期望集合在跑之前写死在下面（每条变异附"为什么应当只红这几条"的理由）；
跑完要求实际 FAIL 集合与期望**精确相等**，不等记 BAD＝本批不成立。
分档：BASE 绿基线（含逐字节复算证人）／CAUGHT 被点名判据抓住／VACUOUS 无人认领
（按设计构造的空变异：被改的字段目前没有任何判据读取，如实登记并写进证据文）／
THROW 启动即抛（fail-closed 闸门）／BAD 与期望不符。
前置：先跑过 evidence/p5b61_runs.sh（取它动态层产物 $P61_LIFE_DIR/probe{0..3}.jsonl，
缺省 /tmp/p61_run；缺任何一条启动即抛，电池绝不另找一份旧产物充当基线输入）。
用法: python3 evidence/p5b61_battery.py
"""
import json, os, re, subprocess, sys, tempfile
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DD = os.path.dirname(WS)
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOLS = os.path.join(WS, "tools")
PRED = os.path.join(TOOLS, "armcond_sub_pred.js")
PROBE = os.path.join(TOOLS, "armcond_sub_probe.js")
TMP = tempfile.mkdtemp(prefix="p61bat_")
TAPE = {0: "tape_play1", 1: "tape_long", 2: "tape_advance_p1", 3: "tape_bot9"}
VOCAB = ["对拍失配", "模型无证人", "记录字段缺", "消费判定点形态不合",
         "进入对拍的调用为零", "X 越出 watch 宽", "快照被外来改写污染"]
LIFE = os.environ.get("P61_LIFE_DIR", "/tmp/p61_run")
def ev(b):
    """基线动态层产物＝runs.sh 的产物；路径只有一个来源，缺了就抛（不静默换旧件）"""
    p = os.path.join(LIFE, "probe%d.jsonl" % b)
    if not os.path.isfile(p):
        raise SystemExit("电池基线输入缺失：%s 不在场 ⇒ 先跑 bash evidence/p5b61_runs.sh"
                         "（或显式 P61_LIFE_DIR=<目录>）；不许拿别的旧 jsonl 顶包" % p)
    return p
def load(b):
    return [json.loads(x) for x in open(ev(b), encoding="utf-8").read().strip().split("\n") if x.strip()]
def dump(rows):
    p = os.path.join(TMP, "m_%d.jsonl" % (len(os.listdir(TMP))))
    with open(p, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    return p
def ids(fail):
    """FAIL 串 → 判据名：C1..C7 用前缀；其余用中文闸门名（数字一律抹掉，别让计数进比对）"""
    out = []
    for x in fail:
        m = re.match(r"^(C[1-7])\b", x)
        if m: out.append(m.group(1)); continue
        hit = [v for v in VOCAB if x.startswith(v)]
        out.append(max(hit, key=len) if hit else re.sub(r"\d+", "N", x)[:24])
    return sorted(set(out))
def run_pred(life, band, mut=None, label="x"):
    """mut=None ⇒ 直接跑分析层；mut=(脚本片段) ⇒ 先改内存里的静态规格再跑（ROM 一字未动）"""
    pin = os.path.join(TMP, "pin_%s.json" % label)
    runner = os.path.join(TMP, "run_%s.js" % label)
    head = ('"use strict";const path=require("path");const T=%s;\n' % json.dumps(TOOLS))
    if mut:
        head += ('const S=require(path.join(T,"armcond_sub_spec.js"));\n' + mut + "\n")
    head += ('process.argv=[process.argv[0],%s,"--band",%s,"--jsonl",%s,"--tape",%s,"--pinout",%s];\n'
             % (json.dumps(PRED), json.dumps(str(band)), json.dumps(life), json.dumps(TAPE[band]), json.dumps(pin)))
    head += 'require(path.join(T,"armcond_sub_pred.js"));\n'
    open(runner, "w", encoding="utf-8").write(head)
    p = subprocess.run([NODE, runner], capture_output=True, text=True)
    # 分析层正常出结论时退出码是 0（FAIL 只打印不改变退出码）；node 未捕获异常退出码＝1
    if p.returncode != 0:
        return None, " ".join(p.stderr.strip().splitlines()[-2:])[:200], pin
    fail = []
    for ln in p.stdout.splitlines():
        if ln.startswith("  FAIL="): fail = json.loads(ln.split("FAIL=", 1)[1])
    return ids(fail), p.stderr, pin
results = []
def note(kind, name, got, want, extra=""):
    ok = (got == want) if kind != "VACUOUS" else (got == [])
    results.append((kind, name, ok, got, want, extra))
def pick(rows, pred, n=1):
    out = [i for i, r in enumerate(rows) if pred(r)]
    if len(out) < n: raise SystemExit("电池靶子不足：需要 %d 条，只找到 %d 条（换带或换条件＝电池自己先失效）" % (n, len(out)))
    return out[:n]
def setfield(rows, i, path, val):
    cur = rows[i]
    for k in path[:-1]: cur = cur[k]
    cur[path[-1]] = val

# ── BASE ───────────────────────────────────────────────────────────────────
r0a = dump(load(0)); f0, _, pin0 = run_pred(r0a, 0, label="base0")
note("BASE", "band0 基线 FAIL 空", f0, [])
_, _, pin0b = run_pred(r0a, 0, label="base0b")
note("BASE", "band0 两次 pinout 逐字节相同", [open(pin0, "rb").read() == open(pin0b, "rb").read()], [True])
for b in (1, 2, 3):
    fb, _, _ = run_pred(dump(load(b)), b, label="base%d" % b)
    note("BASE", "band%d 基线 FAIL 空（降级只算环境事实）" % b, fb, [])

# ── CAUGHT（每条跑前写死期望）────────────────────────────────────────────────
rows = load(1)
# 1) 翻掉一次采纳的出口进位：只有 C1 读出口 C（C2 读 rts、C6 读 rts/$19，都不看 postC）
i = pick(rows, lambda r: r.get("t") == "C" and r.get("postC") == 1)[0]
x = load(1); setfield(x, i, ["postC"], 0)
note("CAUGHT", "c1_carry_flip（采纳那次出口进位 1→0）",
     run_pred(dump(x), 1, label="c1")[0], ["C1"], "f=%s root=%s" % (rows[i]["f"], rows[i]["root"]))
# 2) 把根收口换成别的根的收口：C2 直接读它；C6 发现这条腿既不是本根自然收口也不是本根采纳腿
x = load(0); i = pick(x, lambda r: r["root"] == "log$853c" and r["rts"] == "log$8563")[0]
setfield(x, i, ["rts"], "log$851b")
note("CAUGHT", "c2_rts_swap（mid 的收口写成 lo 的收口）",
     run_pred(dump(x), 0, label="c2")[0], ["C2", "C6"])
# 3) 删掉 leaf 里一条 id 闸收口：只有 C4 读 leaf 全序（owner 计数不变 ⇒ C6 不该红）
x = load(0); i = pick(x, lambda r: r["leaf"].count("log$863a") >= 2)[0]
j = x[i]["leaf"].index("log$863a"); x[i]["leaf"].pop(j)
note("CAUGHT", "c4_leaf_drop（删一条 log$863a）",
     run_pred(dump(x), 0, label="c4")[0], ["C4"])
# 4) 删一条写迹：只有 C5 读写迹
x = load(0); i = pick(x, lambda r: len(r.get("wtrace") or []) >= 2)[0]
x[i]["wtrace"].pop()
note("CAUGHT", "c5_write_drop（删最后一条写）",
     run_pred(dump(x), 0, label="c5")[0], ["C5"])
# 5) 自然收口那条的出口 $19 挪一格：C6 的 loop 腿等式（own==宽度 且 $19==上界）必红
x = load(0); i = pick(x, lambda r: r["root"] == "log$84c6" and r["postSide"]["$19"] == 7)[0]
setfield(x, i, ["postSide", "$19"], 6)
note("CAUGHT", "c6_loop_p19（自然收口出口 $19 7→6）",
     run_pred(dump(x), 0, label="c6a")[0], ["C6"])
# 6) 采纳腿的出口 $19 挪一格：adopt 等式 own==$19-起点+1 必红
x = load(1); i = pick(x, lambda r: r.get("postC") == 1 and r["postSide"]["$19"] == 3)[0]
setfield(x, i, ["postSide", "$19"], 2)
note("CAUGHT", "c6_adopt_p19（采纳腿出口 $19 3→2）",
     run_pred(dump(x), 1, label="c6b")[0], ["C6"])
# 7) 静态 sec/clc 分类整体反过来（只改内存里的规格；loopExit 的交叉证人已被本变异绕过）
#    ⇒ C7 必须抓到"模型在 pass 收口返回进位 0／在 reject 收口返回进位 1"
# 只翻 C7 读的那一份（rtsClass 标签）。★故意不动 loopExit：那条变异把"哪条收口算采纳腿"也搬走了，
# C6 的等式随之合法地破——首版就是这么写的，实测 got=[C6,C7]。那是变异越界，不是判据没牙。
SWAP = ('for(const k of Object.keys(S.SPEC.rtsClass)){const c=S.SPEC.rtsClass[k].cls;\n'
        '  S.SPEC.rtsClass[k].cls=c==="pass"?"reject":(c==="reject"?"pass":c);}\n')
note("CAUGHT", "c7_class_swap（sec/clc 分类整体翻转）",
     run_pred(dump(load(0)), 0, mut=SWAP, label="c7")[0], ["C7"])
# 8) 给每次调用都盖上"外来写"＝全部降级 ⇒ 只剩"没证人"这一条失败
x = load(0)
for r in x:
    if r.get("t") == "C": r["foreign"] = [{"a": "1b", "ip": "ph$1c680", "v": 1}]
note("CAUGHT", "drop_all_demoted（全部调用降级＝零证人）",
     run_pred(dump(x), 0, label="all")[0], ["进入对拍的调用为零"])

# ── VACUOUS（按设计的空变异：被改字段没有判据读取）────────────────────────────
x = load(0); i = pick(x, lambda r: r.get("postSide") and "$1c" in r["postSide"])[0]
setfield(x, i, ["postSide", "$1c"], (x[i]["postSide"]["$1c"] + 7) & 0xff)
note("VACUOUS", "postSide.$1c 被改（出口旁证除 $19 外无人读取）",
     run_pred(dump(x), 0, label="vac")[0], [],
     "出口旁证 postSide 里除 $19 以外没有任何判据读＝登记项，别把它写成已验证")
x = load(0); i = pick(x, lambda r: r.get("preSide") and "$1a" in r["preSide"])[0]
setfield(x, i, ["preSide", "$1a"], (x[i]["preSide"]["$1a"] + 3) & 0xff)
note("VACUOUS", "preSide.$1a 被改（入口旁证无人读取）",
     run_pred(dump(x), 0, label="vac2")[0], [], "同上")

# ── THROW（fail-closed 闸门）──────────────────────────────────────────────────
def expect_throw(name, code, band=0, life=None):
    p = run_pred(life or dump(load(0)), band, mut=code, label="thr%d" % len(results))
    ok = (p[0] is None) and p[1]
    results.append(("THROW", name, ok, "抛错" if ok else p[0], "启动即抛", (p[1] or "")[:120] if not ok else ""))
expect_throw("spec_bad_gate（静态 bad 非空＝分析层拒答）",
             'S.SPEC.bad.push({gate:"battery 注入"});\n')
expect_throw("loopexit_missing（缺根循环出口结构＝C6 没证人，拒答）",
             'S.SPEC.loopExit={};\n')
p = subprocess.run([NODE, PROBE, "--band", "9", "--json", os.path.join(TMP, "x.jsonl")],
                   capture_output=True, text=True)
results.append(("THROW", "probe 坏带号", p.returncode != 0 and "--band" in p.stderr,
                "抛错" if p.returncode != 0 else "没抛", "启动即抛", p.stderr.strip()[:120]))
p = subprocess.run([NODE, PRED, "--band", "0", "--jsonl", os.path.join(TMP, "nope.jsonl")],
                   capture_output=True, text=True)
results.append(("THROW", "pred 缺输入文件", p.returncode != 0,
                "抛错" if p.returncode != 0 else "没抛", "启动即抛", p.stderr.strip()[:120]))
# 快照截断：一条被污染的证人不能静默通过（弱断言：FAIL 必须非空；实际集合一并登记）
x = load(0); i = pick(x, lambda r: isinstance(r.get("snap"), str) and len(r["snap"]) > 40)[0]
x[i]["snap"] = x[i]["snap"][: len(x[i]["snap"]) - 8]
g, _, _ = run_pred(dump(x), 0, label="snap")
note("CAUGHT", "snap_truncate（快照被截短＝不能静默参与对拍）", [bool(g)], [True],
     "实际集合=" + json.dumps(g, ensure_ascii=False))
# 上一行只是弱断言（非空即过）。补强：必须**正是那道快照宽度闸门**抓的，不是别的判据顺手抓到
rows_s = load(0)
i = pick(rows_s, lambda r: isinstance(r.get("snap"), str) and len(r["snap"]) > 40)[0]
rows_s[i]["snap"] = rows_s[i]["snap"][: len(rows_s[i]["snap"]) - 8]
note("CAUGHT", "snap_truncate 抓它的就是宽度闸门（记录字段缺）",
     run_pred(dump(rows_s), 0, label="snap2")[0], ["记录字段缺"])

# ── 汇总 ───────────────────────────────────────────────────────────────────
KINDS = ["BASE", "CAUGHT", "VACUOUS", "THROW", "BAD"]
cnt = {k: 0 for k in KINDS}
print("P5b61 变异电池（判据有没有牙）")
for kind, name, ok, got, want, extra in results:
    k = kind if ok else "BAD"
    cnt[k] += 1
    print("  [%-7s] %-56s got=%s want=%s%s" % (k, name, json.dumps(got, ensure_ascii=False),
          json.dumps(want, ensure_ascii=False), ("  | " + extra) if extra else ""))
print("合计 BASE=%d CAUGHT=%d VACUOUS=%d THROW=%d BAD=%d" %
      (cnt["BASE"], cnt["CAUGHT"], cnt["VACUOUS"], cnt["THROW"], cnt["BAD"]))
import shutil; shutil.rmtree(TMP, ignore_errors=True)
sys.exit(1 if cnt["BAD"] else 0)
