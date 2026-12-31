#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5d3 判据电池（范式照 p5d2_mutate）：对 6 带 × {control,teardown,inert,quiet} 运行流
＋ control/teardown 的 r2 复跑做单点突变，逐格重跑 p5d3_summarize，按错误前缀断言红点落腿。
腿序＝J4→B→D→A2→K→R→T→P→E→X→PIN（S 只登记不作判据）。
分类：BASE 基线绿／CAUGHT 红在声明判据／BLIND 声明盲区（摘掉该腿后本格必须绿＝如实交底）／
     REGISTER 蕴含格（该读数被更早的判据先抓住，如实登记红点归属，不冒充本腿有牙）／
     GREEN 正对照与不判字段（必须绿）／BAD 预期红却绿或预期绿却红／WRONGGATE 红在别的判据。
纪律：期望红集合先 --measure 实测后钉（p5c85 教训）；跨档/跨复跑等式不该红的突变一律多侧同步
     （teardown／control 的 r1 突变同步 r2，否则红点会掉到 E 复算腿上）；
     head 里的 mkdtemp 目录名归一化 ⇒ 本件复算口径＝归一后比（p5d2 增补⑨同款）。
用法：python3 tools/p5d3_mutate.py [--measure] [--out /tmp/.../p5d3_mutate.json]
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC1 = "/tmp/p5d3/r1"; SRC2 = "/tmp/p5d3/r2"; P5D2 = "/tmp/p5d2/r1"
LABELS = ["control", "teardown", "inert", "quiet"]
BANDS = ["pause", "over", "bossinj", "play_l4", "play_l6", "play_l8"]
TAGRE = re.compile(r"^(J4|B|D|A2|K|R|T|P|E|X|PIN)\b")
TMPRE = re.compile(r"/tmp/p5d3mv_[A-Za-z0-9_]+")

def norm(s):
    return TMPRE.sub("/tmp/<mkdtemp>", s or "")

def load(p):
    with open(p, encoding="utf-8") as f: return [json.loads(l) for l in f if l.strip()]
def save(p, R):
    with open(p, "w", encoding="utf-8") as f:
        for r in R: f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")

class Ctx:
    """mutator 的唯一入口：ed(label,band,fn,side) 就地改一份运行流。"""
    def __init__(self, root): self.root = root
    def path(self, label, band, side="r1"):
        return os.path.join(self.root, side, "%s_%s.jsonl" % (label, band))
    def ed(self, label, band, fn, side="r1"):
        p = self.path(label, band, side); R = load(p); fn(R); save(p, R)

def tail(R):
    for r in R:
        if r.get("t") == "tail": return r
    raise KeyError("无 tail")
def row(R, t, k=0): return [r for r in R if r.get("t") == t][k]
def end_row(R): return row(R, "end", 0)
def segends(R): return [r for r in R if r.get("t") == "segend"]
def sigs(R): return [r for r in R if r.get("t") == "sig"]

def fake_taint(ph="ph$14245", layers=1):
    return {"ph": ph, "name": "bogus", "layers": layers, "tags": {"ours:p5d3-bogus": layers}}

# ---------- 突变子 ----------
def m(label, band, fn, side="r1"):
    return lambda c: c.ed(label, band, fn, side)
def m_both(label, band, fn):
    """teardown／control 的 r1 突变同步到 r2 ⇒ E 复算腿不动，红点只会落在被检的判据上。"""
    def f(c):
        c.ed(label, band, fn, "r1")
        if os.path.exists(c.path(label, band, "r2")): c.ed(label, band, fn, "r2")
    return f
def set_tail(label, band, field, val, both=True):
    return (m_both if both else m)(label, band, lambda R: tail(R).__setitem__(field, val))
def row_field(label, band, t, k, path, val, both=True):
    def fn(R):
        o = row(R, t, k)
        for key in path[:-1]: o = o[key]
        o[path[-1]] = val
    return (m_both if both else m)(label, band, fn)
def bump_tail(label, band, gate, delta=1, both=True):
    def fn(R): tail(R)["totalArrivals"][gate] += delta
    return (m_both if both else m)(label, band, fn)
def bump_seg(label, band, k, gate, delta=1):
    """segend 到站＋tail 合计同挪 ⇒ T 的守恒面不动（只有 PIN 的钉认得出来）。"""
    def fn(R):
        segends(R)[k]["counters"][gate]["arrivals"] += delta
        tail(R)["totalArrivals"][gate] += delta
    return m_both(label, band, fn)
def del_row(label, band, t, k=0, both=False):
    def fn(R): R.remove([r for r in R if r.get("t") == t][k])
    return (m_both if both else m)(label, band, fn)

# ---------- 多侧同步的整格突变 ----------
def _e_r2_real(c):
    """r2 复跑流单点漂移（tail.frames +1）⇒ 只剩 E 复算腿会红。"""
    p = c.path("control", "pause", "r2"); R = load(p); tail(R)["frames"] += 1; save(p, R)
def _bump_last_fp_cyc(label, band, delta=1000):
    def fn(R):
        last = segends(R)[-1]
        last["fp"]["cyc"] = int(last["fp"]["cyc"]) + delta
    return fn
def _x_inert_seg0(c):
    """X 判据 1＝p5d2 bootend b=1 ⇄ 本批 inert/control 的 segend s=0（同帧未挂钩快照）。
    只动 inert 首段 fp ⇒ P（比末态）不动，只有 X 会红。"""
    def fn(R):
        segs = segends(R); segs[0]["fp"]["cyc"] = int(segs[0]["fp"]["cyc"]) + 1000
    m("inert", "bossinj", fn)(c)
def _x_lastfp(c):
    """X 判据 2（pause＝p5d2 boots=1，整条轨迹同源）＝p5d2 末 bootend ⇄ quiet/inert 末段。
    quiet／inert／control／teardown 四档末段 fp.cyc 同改同值（control/teardown 同步 r2）
    ⇒ P 的逐段等式与 E 的复算都不动，只剩 X 的跨仪器末态对读会红。"""
    for lab in ("quiet", "inert"):
        c.ed(lab, "pause", _bump_last_fp_cyc(lab, "pause"))
    for lab in ("control", "teardown"):
        m_both(lab, "pause", _bump_last_fp_cyc(lab, "pause"))(c)
def _t_segsum(c):
    """只挪 segend 到站、不挪 tail 合计 ⇒ Σ段≠tail 合计（E 已由双侧同步挡在外面）。"""
    m_both("teardown", "pause", lambda R: segends(R)[0]["counters"]["g245"].__setitem__(
        "arrivals", segends(R)[0]["counters"]["g245"]["arrivals"] + 1))(c)

# ---------- 电池 ----------
# (cell, role, mut, expect_tag, skip_leg)
CELLS = [
 ("base", "BASE", None, None, None),
 # ---- J4 来路 ----
 ("j4_producer_sha",   "RED", set_tail("teardown", "pause", "producerSha", "0" * 64),   "J4", None),
 ("j4_res_events",     "RED", set_tail("teardown", "pause", "resEvents", [9999]),        "J4", None),
 ("j4_gate_rename",    "RED", m_both("teardown", "pause", lambda R: tail(R)["gateNames"].__setitem__(
                                    0, dict(tail(R)["gateNames"][0], n="g999"))),        "J4", None),
 ("j4_segend_rows",    "RED", del_row("teardown", "play_l4", "segend", -1),             "J4", None),
 ("j4_inert_sigcount", "RED", set_tail("inert", "pause", "sigCount", 2),                "J4", None),
 # ---- B 复位事实 ----
 ("b_sp",              "RED", m_both("teardown", "pause", lambda R: sigs(R)[1].__setitem__("sp", "fe")), "B", None),
 ("b_del_sig",         "RED", del_row("teardown", "pause", "sig", 1, both=True),        "B", None),
 ("b_consume_frame",   "RED", m_both("teardown", "pause", lambda R: sigs(R)[1].__setitem__(
                                    "f", sigs(R)[1]["f"] + 1)),                           "B", None),
 ("b_inert_api",       "RED", row_field("inert", "pause", "resinj", 0, ["api"], "cpu.resetPending"), "B", None),
 ("b_pc_vec",          "RED", m_both("teardown", "pause", lambda R: sigs(R)[1].__setitem__("pc", "ph$ff84")), "B", None),
 # ---- D depth（P1-b 主证）----
 ("d_rawdepth_2",      "RED", row_field("teardown", "pause", "segend", 0, ["counters", "g245", "rawDepth"], {"2": 2663}), "D", None),
 ("d_nested",          "RED", row_field("teardown", "pause", "segend", 0, ["counters", "g245", "nested"], 3), "D", None),
 ("d_origkind",        "RED", row_field("teardown", "pause", "segend", 0, ["counters", "g245", "origKind"], {"hooked": 2663}), "D", None),
 ("d_control_arrivals","RED", row_field("control", "pause", "segend", 0, ["counters", "g245", "arrivals"], 5), "D", None),
 # ---- A2 不换实例 ----
 ("a2_sametable_false","RED", row_field("teardown", "bossinj", "segend", 0, ["sameTable"], False), "A2", None),
 # ---- K 审计 ----
 ("k_control_hooked",  "RED", row_field("control", "pause", "segend", 0, ["table", "hooked"], 1),  "K", None),
 ("k_td_hooked_19",    "RED", row_field("teardown", "pause", "runstart", 0, ["table", "hooked"], 19), "K", None),
 ("k_taint",           "RED", m_both("teardown", "pause", lambda R: segends(R)[0]["idiom"]["taintGen"].append(fake_taint())), "K", None),
 # ---- R 拆钩 ----
 ("r_uninstall_row",   "RED", m_both("teardown", "pause", lambda R: end_row(R)["uninstall"].__setitem__(
                                    0, dict(end_row(R)["uninstall"][0], layersAfter=1))),  "R", None),
 ("r_after_uninstall", "RED", row_field("teardown", "pause", "end", 0, ["tableAfterUninstall", "hooked"], 1), "R", None),
 # ---- T 守恒 ----
 ("t_quiet_nonzero",   "RED", bump_tail("quiet", "pause", "g245", 1),                    "T", None),
 ("t_segsum_vs_tail",  "RED", _t_segsum,                                                 "T", None),
 # ---- P 指纹 ----
 ("p_td_fp",           "RED", row_field("teardown", "pause", "segend", 0, ["fp", "pc"], "ph$0000"), "P", None),
 ("p_inert_fp",        "RED", row_field("inert", "pause", "segend", -1, ["fp", "cyc"], 1), "P", None),
 # ---- E 复算 ----
 ("e_r2_drift",        "RED", _e_r2_real,                                                "E", None),
 # ---- X 跨仪器（quiet 末态 ⇄ p5d2 control 末 boot fp）----
 ("x_inert_seg0_fp",   "RED", _x_inert_seg0,                                             "X", None),
 ("x_lastfp_all4",     "RED", _x_lastfp,                                                 "X", None),
 # ---- PIN 实测钉 ----
 ("pin_arr_td_g245",   "RED", bump_seg("teardown", "pause", 0, "g245", 1),               "PIN", None),
 ("pin_arr_td_gnmi",   "RED", bump_seg("teardown", "play_l6", 0, "gnmi", 1),             "PIN", None),
 # ---- REGISTER：蕴含格（红点归属如实登记）----
 ("reg_pin_gnmi_vs_t", "REG",  bump_tail("teardown", "pause", "gnmi", 1),                 "T", None),
 # ---- BLIND：声明盲区（摘掉指定腿后本格必须绿）----
 ("blind_a2_only",     "BLIND", row_field("teardown", "bossinj", "segend", 0, ["sameTable"], False), None, "A2"),
 ("blind_j4_sha_only", "BLIND", set_tail("teardown", "pause", "producerSha", "0" * 64),  None, "J4"),
 ("blind_t_quiet_only","BLIND", bump_tail("quiet", "pause", "g245", 1),                   None, "T"),
 ("blind_x_only",      "BLIND", _x_lastfp,                                                None, "X"),
 ("blind_pin_only",    "BLIND", bump_seg("teardown", "pause", 0, "g245", 1),              None, "PIN"),
 # ---- P5e1：play_l8 专项（新带自带证人，不是"多跑一份"）----
 ("b_sp_l8",             "RED", m_both("teardown", "play_l8", lambda R: sigs(R)[1].__setitem__("sp", "fe")), "B", None),
 ("a2_sametable_false_l8", "RED", row_field("teardown", "play_l8", "segend", 0, ["sameTable"], False), "A2", None),
 ("pin_arr_td_g245_l8",  "RED", bump_seg("teardown", "play_l8", 0, "g245", 1),                  "PIN", None),
 # ---- GREEN：正对照／不判字段（必须绿）----
 ("green_prg",         "GREEN", row_field("inert", "pause", "segend", 0, ["prg"], "12,13,2,3,4,5"), None, None),
 ("green_end_verify",  "GREEN", m("inert", "pause", lambda R: end_row(R)["verifyInstalled"].__setitem__(
                                    0, dict(end_row(R)["verifyInstalled"][0], layers=99))), None, None),
 ("green_tail_extra",  "GREEN", m("inert", "pause", lambda R: tail(R).__setitem__("bogusField", 7)), None, None),
 ("green_xdiv_only",   "GREEN", lambda c: [c.ed(l, "bossinj", _bump_last_fp_cyc(l, "bossinj"))
                                    for l in ("quiet", "inert")], None, None),
]

def prep(tmp):
    for side in ("r1", "r2"):
        shutil.copytree(SRC1 if side == "r1" else SRC2, os.path.join(tmp, side))
    return Ctx(tmp)

def run_summarize(c, skip=None):
    cmd = ["node", os.path.join(W, "tools", "p5d3_summarize.js"), "--in", os.path.join(c.root, "r1"),
           "--r2", os.path.join(c.root, "r2"), "--p5d2", P5D2, "--mutate", os.path.join(c.root, "mv.json")]
    env = dict(os.environ)
    if skip: env["P5D3_SKIP"] = skip
    p = subprocess.run(cmd, cwd=W, capture_output=True, text=True, env=env, timeout=1800)
    return p.returncode, (p.stdout + p.stderr)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--measure", action="store_true")
    ap.add_argument("--out", default="/tmp/p5d3/p5d3_mutate.json"); a = ap.parse_args()
    res = []
    for name, role, mut, expect, skip in CELLS:
        tmp = tempfile.mkdtemp(prefix="p5d3mv_")
        try:
            c = Ctx(tmp); prep(tmp)
            if mut: mut(c)
            rc, text = run_summarize(c, skip=skip)
            tag = None; msg = ""
            for line in text.splitlines():
                mm = TAGRE.match(line.strip().removeprefix("Error: "))
                if mm: tag = mm.group(1); msg = line.strip(); break
            actual = "GREEN" if rc == 0 else (tag or "OTHER")
            head = norm(msg or (text.strip().splitlines()[-1] if text.strip() else ""))[:200]
            if a.measure:
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "head": head})
                print("%-20s %-6s skip=%-4s rc=%d actual=%-6s %s" % (name, role, skip, rc, actual, head[:100]))
            else:
                want_green = role in ("BASE", "GREEN", "BLIND")
                ok = (actual == "GREEN") if want_green else (actual == expect)
                if ok:
                    verdict = {"BASE": "BASE", "GREEN": "GREEN", "BLIND": "BLIND",
                               "REG": "REGISTER"}.get(role, "CAUGHT")
                else:
                    verdict = "BAD" if actual == "GREEN" else "WRONGGATE"
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "verdict": verdict, "head": head})
                print("%-20s %-6s skip=%-4s expect=%-6s actual=%-6s %s" % (name, role, skip, expect, actual, verdict))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    tally = {}
    for r in res: tally[r.get("verdict", "MEASURED")] = tally.get(r.get("verdict", "MEASURED"), 0) + 1
    print("TALLY", json.dumps(tally, ensure_ascii=False))
    sha = lambda p: __import__("hashlib").sha256(open(p, "rb").read()).hexdigest()
    meta = {"measuredFirst": True,
            "note": "期望红集合先 --measure 实测后钉；REGISTER＝该读数被更早的判据先抓住（如实登记红点归属，不冒充本腿有牙）；"
                    "BLIND＝摘掉声明的判据后本格转绿＝交底盲区；head 里的 mkdtemp 目录名已归一化（复算口径＝归一后比）",
            "headNormalization": "/tmp/p5d3mv_<rand> -> /tmp/<mkdtemp>",
            "inputs": {"r1": {l + "_" + b: sha(os.path.join(SRC1, "%s_%s.jsonl" % (l, b))) for l in LABELS for b in BANDS},
                       "r2": {l + "_" + b: sha(os.path.join(SRC2, "%s_%s.jsonl" % (l, b))) for l in ("control", "teardown") for b in BANDS}},
            "summarizeSha": sha(os.path.join(W, "tools", "p5d3_summarize.js")),
            "instrumentSha": sha(os.path.join(W, "tools", "p5d3_res_pin.js")),
            "installerSha": sha(os.path.join(W, "tools", "gate_installer.js")),
            "staticSha": sha(os.path.join(W, "tools", "paramlife_static.js"))}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p5d3-mutate/v1", "meta": meta, "cells": res, "tally": tally}, f, ensure_ascii=False, indent=1)
    if not a.measure and (tally.get("BAD") or tally.get("WRONGGATE")): sys.exit(1)

main()
