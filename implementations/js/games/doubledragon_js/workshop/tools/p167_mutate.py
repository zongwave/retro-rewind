#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b167 判据电池（范式照 p165/p166/p5c85）：对三带 × {fixed,legacy} 两条运行流＋两份探针输出做单点突变，
逐格重跑 p167_summarize，按错误前缀断言红点。
分类：BASE 基线绿／CAUGHT 红在声明判据／GREEN 正对照与声明盲区（须绿）／WRONGGATE 红在别的判据／BAD 预期红却绿、预期绿却红／
REGISTER 蕴含格（该腿被别的判据先抓住，如实登记红点归属，不冒充本腿有牙）。
纪律：期望红集合先 MEASURE 后钉（p5c85 教训），突变＝就地改值/等量挪移，不留半致状态。
用法：python3 tools/p167_mutate.py [--measure] [--out /tmp/.../p167_mutate.json]
"""
import argparse, copy, json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC_F = "/tmp/p167_v3/r1"; SRC_L = "/tmp/p167_v3/legacy1"
PB2 = "/tmp/p167_v3/probe_v2.txt"; PB3 = "/tmp/p167_v3/probe_v3.txt"
BANDS = ["pause", "over", "bossinj"]
TAGRE = re.compile(r"^(J4|G1|G2|G6|N1|N2|D1|D2|D3|P1|G-other)\b")  # D1 曾被误从 TAGRE 备选里删掉 ⇒ 一批 D1 红全报 OTHER（本批自纠第 3 条），已补回

def load(p):
    with open(p, encoding="utf-8") as f: return [json.loads(l) for l in f if l.strip()]
def save(p, rows):
    with open(p, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")
def tail(rows):
    for r in rows:
        if r.get("t") == "tail": return r
    raise KeyError("无 tail")
def rows_of(rows, t): return [r for r in rows if r.get("t") == t]
def idx(rows, t, k=0):
    n = -1
    for i, r in enumerate(rows):
        if r.get("t") == t:
            n += 1
            if n == k: return i
    raise KeyError(t + " 行不足")

# ---------- 突变子 ----------
def j4(field, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R[0][field] = "0" * 64 if field.endswith("Sha") else R[0][field]; save(D[side][band], R)
    return f
def j4_tail(field, delta=1, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); t[field] = t[field] + delta; save(D[side][band], R)
    return f
def j4_tail_str(field, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); tail(R)[field] = val; save(D[side][band], R)
    return f
def j4_meta(field, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R[0][field] = val; save(D[side][band], R)
    return f
def drop_row(t, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R.pop(idx(R, t)); save(D[side][band], R)
    return f
def bump_tail_int(field, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); tail(R)[field] += 1; save(D[side][band], R)
    return f
def bump_hist(hist, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); k = sorted(t[hist].keys())[0]; t[hist][k] += 1; save(D[side][band], R)
    return f
def bump_gate(gate, side="legacy", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)["gates"][gate] += 1; save(D[side][band], R)
    return f
def bump_byboot(b, field, side="fixed", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)["byBoot"][b][field] += 1; save(D[side][band], R)
    return f
def set_nested(val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); tail(R)["nested"] = {"g26d": val}; save(D[side][band], R)
    return f
def set_a_flag(side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R[idx(R, "a")]["nest"] = 1; save(D[side][band], R)
    return f
def set_install(which, boot, ph, val, side="fixed", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)[which][boot][ph] = val; save(D[side][band], R)
    return f
def set_field(t, path, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); r = R[idx(R, t)]
        cur = r
        for k in path[:-1]: cur = cur[k]
        cur[path[-1]] = val; save(D[side][band], R)
    return f
def g2_pair(side="fixed", band="bossinj"):
    """配平地加一对 a+u 行并同步 gates.na.nu.landHist.byBoot ⇒ G1 全绿，只剩 G2 的缺口判据会红。"""
    def f(D):
        R = load(D[side][band]); t = tail(R)
        a = copy.deepcopy(rows_of(R, "a")[0]); b = str(a["b"])
        u = {"t": "u", "f": a["f"], "b": a["b"], "why": "frameend", "pc": a["pc"], "land": a["land"],
             "w": a["w"], "sl": a["sl"], "x": a["x"], "a": a["a"], "gd": 0, "gi": 0, "pcB": None, "landB": None}
        R.insert(len(R) - 1, a); R.insert(len(R) - 1, u)
        t["na"] += 1; t["nu"] += 1; t["gates"]["g26d"] += 1; t["landHist"][a["land"]] += 1
        t["byBoot"][b]["na"] += 1; t["byBoot"][b]["nu"] += 1
        save(D[side][band], R)
    return f
def p_to_o(side="fixed", band="bossinj"):
    """把一笔 p 改成 o（配平 np/no 与 byBoot），并补一笔 u 保住 #a−#p==#u ⇒ 只剩 #o≠0 会红。"""
    def f(D):
        R = load(D[side][band]); i = idx(R, "p"); p = R[i]; b = str(p["b"])
        R[i] = {"t": "o", "f": p["f"], "b": p["b"], "i": p["i"], "w": 10, "gn": 0}
        u = {"t": "u", "f": p["f"], "b": p["b"], "why": "frameend", "pc": "826d", "land": "ph$14317",
             "w": 10, "sl": [10, 11, 14, 15], "x": "00", "a": "00", "gd": 0, "gi": 0, "pcB": None, "landB": None}
        R.insert(len(R) - 1, u)
        t = tail(R); t["np"] -= 1; t["no"] += 1; t["nu"] += 1
        t["byBoot"][b]["np"] -= 1; t["byBoot"][b]["no"] += 1; t["byBoot"][b]["nu"] += 1
        save(D[side][band], R)
    return f
def probe_edit(pb, path, val):
    def f(D):
        txt = open(D[pb], encoding="utf-8").read()
        obj = json.loads(txt[len("PROBE_PASS "):].strip())
        cur = obj
        for k in path[:-1]: cur = cur[k]
        cur[path[-1]] = val
        with open(D[pb], "w", encoding="utf-8") as fh:
            fh.write("PROBE_PASS " + json.dumps(obj, ensure_ascii=False) + "\n")
    return f
def delete_stream(side="legacy", band="pause"):
    def f(D): os.remove(D[side][band])
    return f

CELLS = [
 ("base",                 "BASE",     None,                                           None,  None),
 ("j4_tape_sha",          "RED",      j4("tapeSha"),                                  "J4",  None),
 ("j4_producer_sha",      "RED",      j4("producerSha"),                              "J4",  None),
 ("j4_static_sha",        "RED",      j4("staticSha"),                                "J4",  None),
 ("j4_p166_sha",          "RED",      j4("p5b166Sha"),                                "J4",  None),
 ("j4_frames",            "RED",      j4_tail("frames"),                              "J4",  None),
 ("j4_boots",             "RED",      j4_tail("boots"),                               "J4",  None),
 ("j4_band_label",        "RED",      j4_tail_str("band", "pauseX"),                  "J4",  None),
 ("j4_mode_meta",         "RED",      j4_meta("mode", "legacy-doublewrap"),           "J4",  None),
 ("j4_mode_tail",         "RED",      j4_tail_str("mode", "legacy-doublewrap"),       "J4",  None),
 ("j4_legacy_producer",   "RED",      j4("producerSha", "legacy", "pause"),           "J4",  None),
 ("j4_missing_stream",    "RED",      delete_stream(),                                "J4",  None),
 ("g1_drop_a",            "RED",      drop_row("a"),                                  "G1",  None),
 ("g1_na_plus",           "RED",      bump_tail_int("na"),                            "G1",  None),
 ("g1_drop_p",            "RED",      drop_row("p"),                                  "G1",  None),
 ("g1_nu_plus",           "RED",      bump_tail_int("nu"),                            "G1",  None),
 ("g1_byboot_sum",        "RED",      bump_byboot("1", "na", "fixed", "pause"),       "G1",  None),
 ("g1_landhist",          "RED",      bump_hist("landHist"),                          "G1",  None),
 ("g1_boot_rows",         "RED",      drop_row("boot", "fixed", "bossinj"),           "G1",  None),
 ("g2_gap_pair",          "RED",      g2_pair(),                                      "G2",  None),
 ("g2_orow",              "RED",      p_to_o(),                                       "G2",  None),
 ("n1_nested",            "RED",      set_nested(1),                                  "N1",  None),
 ("n1_aflag",             "RED",      set_a_flag(),                                   "N1",  None),
 ("n2_depth_native",      "RED",      set_install("installDepth", 1, "ph$1426d", 0),   "N2",  None),
 ("n2_depth_idiom",       "RED",      set_install("installDepth", 1, "ph$14317", 1),   "N2",  None),
 ("n2_chain_native",      "RED",      set_install("installChain", 1, "ph$1426d", 1, "legacy", "bossinj"), "N2", None),
 ("n2_chain_idiom",       "RED",      set_install("installChain", 1, "ph$14317", 2, "legacy", "bossinj"), "N2", None),
 ("d1_g317_sub_g1",       "REG",      bump_gate("g317"),                              "G1",  None),
 ("d1_nested",            "RED",      set_nested(1, "legacy", "bossinj"),             "D1",  None),
 ("d2_gnmi",              "RED",      bump_gate("gnmi"),                              "D2",  None),
 ("d2_d317",              "RED",      bump_hist("d317", "legacy", "over"),            "D2",  None),
 ("d3_idiom_inflate",     "RED",      bump_gate("g263"),                              "D3",  "D2"),
 ("d3_native_inflate",    "RED",      bump_gate("gnmi"),                              "D3",  "D2"),
 ("d3_corrected_girq",    "RED",      bump_gate("girq", "fixed", "bossinj"),          "D3",  None),
 ("g6_inedge",            "RED",      set_field("tail", ["inEdgeScan"], ["ph$1426d jmp A", "ph$0ffff jmp A"]), "G6", None),
 ("n2_chain_fixed",       "RED",      set_install("installChain", 0, "ph$1426d", 2, "fixed", "bossinj"), "N2", None),
 ("p1_fires",             "RED",      probe_edit("pb2", ["afterBoot2Install", "oneDispatch", "fires"], 1), "P1", None),
 ("p1_chain_v3",          "RED",      probe_edit("pb3", ["afterBoot2Install", "chain", "ph$1426d"], 2),    "P1", None),
 ("p1_leftover",          "RED",      probe_edit("pb2", ["boot2pre", "ph$1426d", "leftoverHook"], False),  "P1", None),
 ("p1_control",           "RED",      probe_edit("pb3", ["controlPristine", "fires"], 2),                  "P1", None),
 ("reg_legacy_g26d",      "REG",      bump_gate("g26d"),                              "G1",  None),
 ("reg_fixed_boot2na",    "REG",      bump_byboot("2", "na"),                         "G1",  None),
 ("reg_legacy_p2o",       "REG",      p_to_o("legacy", "bossinj"),                    "D1",  None),
 ("green_a_x",            "GREEN",    set_field("a", ["x"], "ff"),                    None,  None),
 ("green_a_a",            "GREEN",    set_field("a", ["a"], "00"),                    None,  None),
 ("green_a_sl",           "GREEN",    set_field("a", ["sl"], [0, 0, 0, 0]),           None,  None),
 ("green_p_pd",           "GREEN",    set_field("p", ["pd"], 9),                      None,  None),
 ("green_samples",        "GREEN",    lambda D: (lambda R: (tail(R).__setitem__("samples", {}), save(D["fixed"]["pause"], R)))(load(D["fixed"]["pause"])), None, None),
 ("green_meta_pokes",     "GREEN",    j4_meta("pokes", 7),                            None,  None),
]

def prep(tmp):
    D = {"fixed": {}, "legacy": {}, }
    for sub, key in (("fixed", "fixed"), ("legacy", "legacy")):
        os.makedirs(os.path.join(tmp, sub), exist_ok=True)
        for b in BANDS:
            src = os.path.join(SRC_F if sub == "fixed" else SRC_L, "p167_%s.jsonl" % b)
            dst = os.path.join(tmp, sub, "p167_%s.jsonl" % b); shutil.copy(src, dst); D[key][b] = dst
    for nm, src in (("pb2", PB2), ("pb3", PB3)):
        dst = os.path.join(tmp, nm + ".txt"); shutil.copy(src, dst); D[nm] = dst
    return D

def run_summarize(D, bands=None, skip=None):
    cmd = ["node", os.path.join(W, "tools", "p167_summarize.js"), "--in", os.path.dirname(D["fixed"]["pause"]),
           "--legacy-in", os.path.dirname(D["legacy"]["pause"]), "--probe2", D["pb2"], "--probe3", D["pb3"],
           "--mutate", os.path.join(D["tmp"], "mv.json")]
    if bands: cmd += ["--bands", bands]
    env = dict(os.environ)
    if skip: env["P167_SKIP"] = skip
    p = subprocess.run(cmd, cwd=W, capture_output=True, text=True, env=env, timeout=900)
    return p.returncode, (p.stdout + p.stderr)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--measure", action="store_true")
    ap.add_argument("--out", default="/tmp/p167_v3/p167_mutate.json"); a = ap.parse_args()
    res = []
    for name, role, mut, expect, skip in CELLS:
        tmp = tempfile.mkdtemp(prefix="p167mv_")
        try:
            D = prep(tmp); D["tmp"] = tmp
            if mut: mut(D)
            rc, text = run_summarize(D, skip=skip)
            tag = None; msg = ""
            for line in text.splitlines():
                m = TAGRE.match(line.strip().removeprefix("Error: "))
                if m: tag = m.group(1); msg = line.strip(); break
            if rc == 0 and role == "THROW": tag = "THROW?"
            actual = "GREEN" if rc == 0 else (tag or "OTHER")
            if a.measure:
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc, "actual": actual,
                            "head": (msg or (text.strip().splitlines()[-1] if text.strip() else ""))[:200]})
                print("%-22s %-6s skip=%-4s rc=%d actual=%s %s" % (name, role, skip, rc, actual,
                      (text.strip().splitlines()[-1][:120] if text.strip() else "")))
            else:
                ok = (actual == "GREEN") if role in ("BASE", "GREEN") else (actual == expect)
                if actual == "GREEN" and ok:
                    verdict = "BASE" if role == "BASE" else "GREEN"
                elif ok:
                    verdict = "REGISTER" if role == "REG" else "CAUGHT"
                elif actual == "GREEN":
                    verdict = "BAD"
                else:
                    verdict = "WRONGGATE"
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "verdict": verdict})
                print("%-22s %-6s skip=%-4s expect=%-9s actual=%-9s %s" % (name, role, skip, expect, actual, verdict))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    tally = {}
    for r in res:
        k = r.get("verdict", "MEASURED"); tally[k] = tally.get(k, 0) + 1
    print("TALLY", json.dumps(tally, ensure_ascii=False))
    sha = lambda p: __import__("hashlib").sha256(open(p, "rb").read()).hexdigest()
    meta = {"measuredFirst": True,
            "note": "期望红集合先 --measure 实测后钉；REGISTER=该腿被别的判据先抓住（如实登记红点归属，不冒充本腿有牙）",
            "inputs": {"fixed": {b: sha(os.path.join(SRC_F, "p167_%s.jsonl" % b)) for b in BANDS},
                       "legacy": {b: sha(os.path.join(SRC_L, "p167_%s.jsonl" % b)) for b in BANDS},
                       "probe2": sha(PB2), "probe3": sha(PB3)},
            "summarizeSha": sha(os.path.join(W, "tools", "p167_summarize.js")),
            "instrumentSha": sha(os.path.join(W, "tools", "p167_dispatch_ingress.js"))}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p167-mutate/v2", "meta": meta, "cells": res, "tally": tally}, f, ensure_ascii=False, indent=1)
    if not a.measure and (tally.get("BAD") or tally.get("WRONGGATE")): sys.exit(1)

main()
