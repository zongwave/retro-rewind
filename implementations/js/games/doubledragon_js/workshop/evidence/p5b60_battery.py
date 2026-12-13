#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b60 变异电池：判据有没有牙，用"改坏证据看谁变红"来回答。
期望集合在跑之前写死在下面 EXPECT 里；跑完要求每条变异档的实际 FAIL 判据集合与期望**精确相等**。
分档：BASE 绿基线（含逐字节复算证人）／CAUGHT 被点名判据抓住／VACUOUS 无人认领（如实登记，不算通过也不算失败）／
THROW 启动即抛（名册自检类）／BAD 与期望不符＝本批不成立。
前置：先跑过 runs.sh（/tmp/p5b60_life{0..3}.jsonl 与 /tmp/p5b60_pin{0..3}.json 在场）。
用法: python3 evidence/p5b60_battery.py
"""
import json, os, subprocess, sys, tempfile, shutil, copy, collections
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
PRED = os.path.join(WS, "tools", "armcond_sty_pred.js")
LIFE = os.path.join(WS, "tools", "armcond_sty_life.js")
SNAP = os.path.join(WS, "evidence", "p5b60_static.json")
TMP = tempfile.mkdtemp(prefix="p5b60bat_")
def ev(b): return "/tmp/p5b60_life%d.jsonl" % b
def load(b):
    return [json.loads(x) for x in open(ev(b), encoding="utf-8").read().strip().split("\n") if x.strip()]
def dump(path, rows):
    with open(path, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
def run_pred(life, snap=SNAP, label="x"):
    pin = os.path.join(TMP, "pin_%s.json" % label)
    p = subprocess.run([NODE, PRED, "--life", life, "--label", label, "--snap", snap, "--pinout", pin],
                       capture_output=True, text=True)
    if p.returncode not in (0, 1):
        return None, p.stderr.strip().splitlines()[-1:] , pin
    fail = []
    for ln in p.stdout.splitlines():
        if ln.startswith("label="):
            fail = json.loads(ln.split("FAIL=", 1)[1].split(" OBS=", 1)[0])
    return sorted(set(x.split(":", 1)[0] for x in fail)), p.stderr, pin
def ids(fail): return sorted(set(x.split(":", 1)[0] for x in fail))
results = []
def note(kind, name, got, want, extra=""):
    ok = (got == want)
    if kind == "VACUOUS": ok = (got == [])
    results.append((kind, name, ok, got, want, extra))
# ── BASE：两条绿基线＋逐字节复算证人 ────────────────────────────────────────
b1a = os.path.join(TMP, "b1a.jsonl"); dump(b1a, load(1))
f1, _, pin1 = run_pred(b1a, label="base1")
f1b, _, pin1b = run_pred(b1a, label="base1")
note("BASE", "band1 基线全绿", f1, [])
same = open(pin1, "rb").read() == open(pin1b, "rb").read()
note("BASE", "band1 复算两次 pinout 逐字节相同", [same], [True])
# 挑靶子（跑前写死期望，靶子本身按名册规则选，选中即断言样本数>0）
rows1 = load(1)
B = [r for r in rows1 if r.get("t") == "B"]
S = [r for r in rows1 if r.get("t") == "S"]
snap = json.load(open(SNAP, encoding="utf-8"))
rec, unsup = {}, {}
for st in snap["sites"]:
    for e in st["entries"]:
        for row in e["guards"] + e["arms"]:
            k = "ph$" + format(row["ph"], "x")
            sk = row.get("srcKind") or (row.get("src") or {}).get("kind")
            if row["recipe"]["ok"] and not row["recipe"].get("fold"): rec.setdefault(k, row["recipe"])
            if sk == "jsr": unsup.setdefault(k, row)
# ★靶子选取规则（跑前写死；两条都必须"纸面上可证明被判据读到的那一位一定翻"）
#   T_nload ＝ 配方恰好是**单条 a_load** 且分支判 N（bmi/bpl）的那类分支：
#     · 变异 A 只把这条事件为配方读到的那个 mem 的 bit7 翻掉 ⇒ N 一定翻 ⇒ 复算走向一定翻；
#       C2 读 l.n/l.z/l.c、C1/C5 读 S/W 事件，都不读 obs ⇒ 预期只红 C3。
#     · 变异 B 把这条分支的静态配方整条换成 a_imm #imm（imm 由"该分支带 1 实测走向同质"
#       反推，使强制 N 落在实测 N 的反面）⇒ 复算与实测一定矛盾 ⇒ 预期只红 C3。
#   ★首版这两条都在这里空掉（构造性空变异，登记进证据文 §自纠）：
#     A 首版取 sorted(obs.keys())[0]，恰好是配方入口伪键 entry_a——它没有 mem、也不被 a_load
#       读，改了等于没改＝"注入域必须等于判据读取域"这条老错第 N 次兑现；
#     B 首版改 bcc ph$1829a 配方里的 `and #$c0 → #$ff`，and 只动 N/Z，而那条分支只判 C
#       ⇒ 复算走向一字不动。
nload = {}
for st in snap["sites"]:
    for e in st["entries"]:
        for row in e["guards"] + e["arms"]:
            rc = row["recipe"]; ops = rc.get("ops") or []
            if (rc.get("ok") and not rc.get("fold") and len(ops) == 1 and ops[0]["op"] == "a_load"
                    and row.get("flag") == "N" and row.get("mn") in ("bmi", "bpl")):
                nload.setdefault("ph$" + format(row["ph"], "x"), row)
def obs_key_of(r, row):
    """该事件为这条单算子 a_load 配方读到的那个键：必须在 keys 里、mem 非空、同调用只读一笔。"""
    k = (row["recipe"].get("keys") or ["entry_a"])[0]
    if k == "entry_a": return None
    o = (r.get("obs") or {}).get(k)
    if not o or o.get("mem") is None: return None
    if ((r.get("nObs") or {}).get(k) or 0) > 1: return None
    return k
def first_idx(pred):
    for i, r in enumerate(rows1):
        if pred(r): return i
    return -1
i_rec = first_idx(lambda r: r.get("t") == "B" and r["br"] in rec and r["obs"])
i_jsr = first_idx(lambda r: r.get("t") == "B" and r["br"] in unsup)
i_s = first_idx(lambda r: r.get("t") == "S" and r.get("ldy"))
i_nload = first_idx(lambda r: r.get("t") == "B" and r["br"] in nload and obs_key_of(r, nload[r["br"]]))
assert min(i_rec, i_jsr, i_s, i_nload) >= 0, "靶子样本为 0＝电池失去证人"
BR_N = rows1[i_nload]["br"]; ROW_N = nload[BR_N]
takenN = [(r.get("taken") == 1) for r in rows1 if r.get("t") == "B" and r["br"] == BR_N]
assert len(set(takenN)) == 1, "T_nload 分支带 1 实测走向不同质＝变异 B 失去可证明性"
measN = takenN[0] if ROW_N["mn"] == "bmi" else (not takenN[0])      # 实测 N（由同质走向反推）
IMM_N = 0x80 if not measN else 0x00                                 # 强制掰到反面
assert ((IMM_N >> 7) & 1) != (1 if measN else 0), "变异 B 的立即数没能把 N 掰反"
print("靶子 T_nload=%s mn=%s 带1样本=%d 实测N=%d 变异B 立即数=#$%02x" % (
    BR_N, ROW_N["mn"], len(takenN), 1 if measN else 0, IMM_N))
# ── CAUGHT ───────────────────────────────────────────────────────────────
def mutated(name, fn, want, band=1):
    rows = load(band); i = fn(rows)
    p = os.path.join(TMP, name + ".jsonl"); dump(p, rows)
    got, err, _ = run_pred(p, label=name)
    note("CAUGHT", name + " @" + name_loc(i, rows1), got, want, (err or "").strip()[:120])
def name_loc(i, rows):
    r = rows[i] if i >= 0 else None
    return (r.get("br") or r.get("site") or "?") if r else "?"
def m_ldy(rows):
    i = [k for k, r in enumerate(rows) if r.get("t") == "S" and r.get("ldy")][0]
    rows[i]["ldy"]["imm"] = (rows[i]["ldy"]["imm"] + 1) & 0xff
    return i
def m_taken(rows):
    i = [k for k, r in enumerate(rows) if k == i_rec][0]
    rows[i]["taken"] = 1 - rows[i]["taken"]
    rows[i]["side"] = "fall" if rows[i]["side"] == "taken" else "taken"
    return i
def m_obs(rows):
    i = i_nload; k = obs_key_of(rows[i], ROW_N)
    rows[i]["obs"][k]["mem"] = (rows[i]["obs"][k]["mem"] ^ 0x80) & 0xff   # 只翻 bit7＝只翻 N
    rows[i]["_k"] = k
    return i
def m_post(rows):
    i = i_s; rows[i]["post"] = (rows[i]["post"] ^ 0x0f) & 0xff; return i
def m_carry(rows):
    i = i_jsr; rows[i]["c"] = 1 - rows[i]["c"]; return i
mutated("c1_ldy_imm", m_ldy, ["C1"])
mutated("c2_taken_flip", m_taken, ["C2", "C3"])
mutated("c3_obs_bit7", m_obs, ["C3"])
mutated("c5_post_flip", m_post, ["C1", "C5"])
mutated("c4_carry_flip", m_carry, ["C2", "C4"])
# 静态配方改坏（变异 B）：把 T_nload 那条分支的配方 a_load 整条换成 a_imm #IMM_N，
# keys 一起清空（a_imm 不读现场）。N 被掰到实测的反面 ⇒ 该分支全部样本的复算走向都矛盾。
def mutate_snap(path_out):
    sn = copy.deepcopy(snap); hit = []
    for st in sn["sites"]:
        for e in st["entries"]:
            for row in e["guards"] + e["arms"]:
                if row["ph"] == int(BR_N[3:], 16):
                    row["recipe"]["ops"] = [{"entry": False, "op": "a_imm", "ph": None,
                                             "reg": None, "v": IMM_N}]
                    row["recipe"]["keys"] = []
                    row["recipe"]["srcKind"] = "inline_imm"
                    hit.append(1)
    assert hit, "静态名册里没找到 T_nload 那条分支"
    json.dump(sn, open(path_out, "w", encoding="utf-8"), ensure_ascii=False)
bad_snap = os.path.join(TMP, "snap_bad.json"); mutate_snap(bad_snap)
got, err, _ = run_pred(b1a, snap=bad_snap, label="r_recipe_aimm")
note("CAUGHT", "r_recipe_aimm(%s a_load→a_imm #$%02x) @静态名册" % (BR_N, IMM_N), got, ["C3"])
# ── VACUOUS：没有任何判据读这个字段（如实登记＝不假装通过）────────────────
def m_ef(rows):
    i = i_s; rows[i]["eF"] = (rows[i].get("eF") or 0) + 1
    rows[i]["nObs"] = {"__unused__": 99}
    return i
rows = load(1); m_ef(rows); p = os.path.join(TMP, "v_ef.jsonl"); dump(p, rows)
got, _, _ = run_pred(p, label="v_ef")
note("VACUOUS", "v_ef(改 eF/nObs 这类无人读取的字段)", got, [])
# ── THROW：名册自检／缺输入 ──────────────────────────────────────────────
bad2 = copy.deepcopy(snap); bad2["sites"][0]["routine"] = "no_such_routine"
bp = os.path.join(TMP, "snap_wrong_routine.json"); json.dump(bad2, open(bp, "w", encoding="utf-8"), ensure_ascii=False)
p = subprocess.run([NODE, LIFE, "--band", "0", "--snap", bp, "--json", os.path.join(TMP, "x.jsonl")],
                   capture_output=True, text=True)
note("THROW", "t_life_snap(站点例程名对不上)", [p.returncode != 0 and "自检失败" in p.stderr], [True])
p = subprocess.run([NODE, PRED, "--life", os.path.join(TMP, "nope.jsonl")], capture_output=True, text=True)
note("THROW", "t_pred_missing_life", [p.returncode != 0], [True])
p = subprocess.run([NODE, LIFE, "--band", "9", "--json", os.path.join(TMP, "x.jsonl")],
                   capture_output=True, text=True)
note("THROW", "t_life_band9", [p.returncode != 0 and "--band" in p.stderr], [True])
# ── 汇总 ─────────────────────────────────────────────────────────────────
CNT = collections.Counter()
for kind, name, ok, got, want, extra in results:
    k = kind if ok else ("BAD" if kind != "VACUOUS" else "VACUOUS_UNEXPECTED")
    CNT[k] += 1
    print("%-9s %-44s 实际=%s 期望=%s %s" % (k, name, json.dumps(got), json.dumps(want), extra))
print("电池结果 BASE%d CAUGHT%d VACUOUS%d THROW%d BAD%d" % (
    CNT["BASE"], CNT["CAUGHT"], CNT["VACUOUS"], CNT["THROW"], CNT["BAD"] + CNT["VACUOUS_UNEXPECTED"]))
shutil.rmtree(TMP, ignore_errors=True)
sys.exit(1 if (CNT["BAD"] or CNT["VACUOUS_UNEXPECTED"]) else 0)
