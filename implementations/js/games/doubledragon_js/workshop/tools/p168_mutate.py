#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b168 判据电池（范式照 p165/p166/p167）：对三带 × {fixed,legacy} 两条运行流＋两份探针输出做单点突变，
逐格重跑 p168_summarize，按错误前缀断言红点。
分类：BASE 基线绿／CAUGHT 红在声明判据／GREEN 正对照与声明盲区（须绿）／WRONGGATE 红在别的判据／
BAD 预期红却绿、预期绿却红／REGISTER 蕴含格（该腿被别的判据先抓住，如实登记红点归属，不冒充本腿有牙）。
纪律：期望红集合先 --measure 后钉（p5c85 教训），突变＝就地改值/等量挪移，不留半致状态；
     需要摘掉某条腿才见血的格，在 skip 里写明摘哪条（P168_SKIP），红点仍按实测登记。
用法：python3 tools/p168_mutate.py [--measure] [--out /tmp/.../p168_mutate.json]
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC_F = "/tmp/p168_v2/r1"; SRC_L = "/tmp/p168_v2/legacy1"
PB2 = "/tmp/p168_v2/probe_v2.txt"; PB3 = "/tmp/p168_v2/probe_v3.txt"
BANDS = ["pause", "over", "bossinj"]
TAGRE = re.compile(r"^(J4|S1|L1|L2|C|F|D|X|I|P1|PIN)\b")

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
def bb(t, b):
    for row in t["gatesByBoot"]:
        if row["b"] == b: return row
    raise KeyError("gatesByBoot 缺 boot "+str(b))

# ---------- 突变子 ----------
def j4(field, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R[0][field] = "0" * 64 if field.endswith("Sha") else R[0][field]; save(D[side][band], R)
    return f
def j4_meta(field, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); R[0][field] = val; save(D[side][band], R)
    return f
def j4_meta_del(field, key, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); del R[0][field][key]; save(D[side][band], R)
    return f
def tail_bump(field, delta=1, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); t[field] = t[field] + delta; save(D[side][band], R)
    return f
def tail_set(field, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); tail(R)[field] = val; save(D[side][band], R)
    return f
def bump_gate(gate, delta=1, side="legacy", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)["gates"][gate] += delta; save(D[side][band], R)
    return f
def bump_gate_sync(gate, delta=1, boot=2, side="fixed", band="bossinj"):
    """gates＋gatesByBoot[boot]＋rawDepth[1]＋origKind.pristine 四处同挪＝C/F 守恒与结构面不动，只剩语义腿会红。"""
    def f(D):
        R = load(D[side][band]); t = tail(R)
        t["gates"][gate] += delta; bb(t, boot)[gate] = bb(t, boot).get(gate, 0) + delta
        rd = t["rawDepth"].setdefault(gate, {}); rd["1"] = rd.get("1", 0) + delta
        ok = t["origKind"].setdefault(gate, {}); ok["pristine"] = ok.get("pristine", 0) + delta
        save(D[side][band], R)
    return f
def bump_byboot(gate, boot=2, delta=1, side="fixed", band="bossinj"):
    def f(D):
        R = load(D[side][band]); bb(tail(R), boot)[gate] += delta; save(D[side][band], R)
    return f
def bump_rawdep(gate, lvl, delta=1, side="fixed", band="bossinj"):
    def f(D):
        R = load(D[side][band]); t = tail(R); rd = t["rawDepth"][gate]
        k = str(lvl); rd[k] = rd.get(k, 0) + delta; save(D[side][band], R)
    return f
def move_rawdep(gate, src=2, dst=1, delta=1, side="legacy", band="bossinj"):
    def f(D):
        R = load(D[side][band]); rd = tail(R)["rawDepth"][gate]
        rd[str(src)] -= delta; rd[str(dst)] = rd.get(str(dst), 0) + delta
        if rd[str(src)] == 0: del rd[str(src)]
        save(D[side][band], R)
    return f
def set_origkind(gate, key, val, side="legacy", band="bossinj"):
    def f(D):
        R = load(D[side][band]); t = tail(R); t["origKind"][gate][key] = val; save(D[side][band], R)
    return f
def move_origkind(gate, src="hooked", dst="pristine", delta=1, side="legacy", band="bossinj"):
    """origKind 内部挪一枚到站归属＝总数不动，只有 origKind⇄GC 差的恒等会红。"""
    def f(D):
        R = load(D[side][band]); ok = tail(R)["origKind"][gate]
        ok[src] -= delta; ok[dst] = ok.get(dst, 0) + delta
        if ok[src] == 0: del ok[src]
        save(D[side][band], R)
    return f
def set_nested(gate, val, side="legacy", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)["nested"][gate] = val; save(D[side][band], R)
    return f
def set_install(which, boot, ph, val, side="fixed", band="bossinj"):
    def f(D):
        R = load(D[side][band]); tail(R)[which][boot - 1][ph] = val; save(D[side][band], R)
    return f
def bump_hist(hist, side="legacy", band="over"):
    def f(D):
        R = load(D[side][band]); t = tail(R); k = sorted(t[hist].keys())[0]
        t[hist][k] = dict(t[hist][k]) if isinstance(t[hist][k], dict) else t[hist][k]
        if isinstance(t[hist][k], dict):
            kk = sorted(t[hist][k].keys())[0]; t[hist][k][kk] += 1
        else: t[hist][k] += 1
        save(D[side][band], R)
    return f
def bump_d317(side="legacy", band="over"):
    def f(D):
        R = load(D[side][band]); t = tail(R); k = sorted(t["d317"].keys())[0]; t["d317"][k] += 1
        save(D[side][band], R)
    return f
def bump_persite(field="n", side="legacy", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); st = sorted(t["perSite"].keys())[0]
        t["perSite"][st][field] += 1; save(D[side][band], R)
    return f
def bump_persite_fr(side="legacy", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); st = sorted(t["perSite"].keys())[0]
        fr = sorted(t["perSite"][st]["fr"].keys())[0]; t["perSite"][st]["fr"][fr] += 1
        save(D[side][band], R)
    return f
def rename_persite_site(side="legacy", band="pause"):
    def f(D):
        R = load(D[side][band]); t = tail(R); st = sorted(t["perSite"].keys())[0]
        ps = t["perSite"]; ps["ph$7ffff"] = ps.pop(st); save(D[side][band], R)
    return f
def bump_event_n(side="fixed", band="pause", bump_tail=True, bump_persite_too=True):
    def f(D):
        R = load(D[side][band]); t = tail(R); e = t["events"][0]; e["n"] += 1
        if bump_tail: t["evs"] += 1
        if bump_persite_too:
            P = e["k"].split("|"); st = P[0]; t["perSite"][st]["n"] += 1
            fr = P[4][3:]; t["perSite"][st]["fr"][fr] = t["perSite"][st]["fr"].get(fr, 0) + 1
            par = P[3][4:]; t["perSite"][st]["par"][par] = t["perSite"][st]["par"].get(par, 0) + 1
        save(D[side][band], R)
    return f
def drop_depmiss_row(side="legacy", band="pause"):
    def f(D):
        R = load(D[side][band]); R.pop(idx(R, "depmiss")); save(D[side][band], R)
    return f
def poison_depmiss_site(side="legacy", band="pause"):
    def f(D):
        R = load(D[side][band]); R[idx(R, "depmiss")]["site"] = "ph$1abcde"; save(D[side][band], R)
    return f
def set_field(t, path, val, side="fixed", band="pause"):
    def f(D):
        R = load(D[side][band]); r = R[idx(R, t)]
        cur = r
        for k in path[:-1]: cur = cur[k]
        cur[path[-1]] = val; save(D[side][band], R)
    return f
def delete_stream(side="legacy", band="bossinj"):
    def f(D): os.remove(D[side][band])
    return f
def probe_edit(pb, path, val):
    def f(D):
        txt = open(D[pb], encoding="utf-8").read()
        obj = json.loads(txt[len("PROBE_PASS "):].strip())
        cur = obj
        for k in path[:-1]: cur = cur[k]
        if val == "__DEL__": del cur[path[-1]]
        else: cur[path[-1]] = val
        with open(D[pb], "w", encoding="utf-8") as fh:
            fh.write("PROBE_PASS " + json.dumps(obj, ensure_ascii=False) + "\n")
    return f
def delete_probe(pb):
    def f(D): os.remove(D[pb])
    return f

CELLS = [
 ("base",                  "BASE",  None,                                              None,   None),
 # ---- J4 来路 ----
 ("j4_tape_sha",           "RED",   j4("tapeSha"),                                     "J4",   None),
 ("j4_producer_sha",       "RED",   j4("producerSha"),                                 "J4",   None),
 ("j4_static_sha",         "RED",   j4("staticSha"),                                   "J4",   None),
 ("j4_p166_sha",           "RED",   j4("p5b166Sha"),                                   "J4",   None),
 ("j4_p167_sha",           "RED",   j4("p5b167Sha"),                                   "J4",   None),
 ("j4_frames",             "RED",   tail_bump("frames"),                               "J4",   None),
 ("j4_boots",              "RED",   tail_bump("boots"),                                "J4",   None),
 ("j4_band_label",         "RED",   tail_set("band", "pauseX"),                        "J4",   None),
 ("j4_mode_meta",          "RED",   j4_meta("mode", "legacy-doublewrap"),              "J4",   None),
 ("j4_mode_tail",          "RED",   tail_set("mode", "legacy-doublewrap"),             "J4",   None),
 ("j4_legacy_producer",    "RED",   j4("producerSha", "legacy", "pause"),              "J4",   None),
 ("j4_missing_stream",     "RED",   delete_stream(),                                   "J4",   None),
 ("j4_depmiss_site",       "RED",   poison_depmiss_site(),                             "J4",   None),
 # ---- S1 静态名册 ----
 ("s1_gateclass_flip",     "RED",   j4_meta("gateClass", {"ph$14245":"idiom-entry","ph$14263":"idiom-entry",
                                 "ph$1426d":"native","ph$14317":"idiom-entry","ph$14503":"idiom-entry",
                                 "ph$14110":"idiom-entry","ph$14116":"idiom-entry","ph$1ec26":"native"}), "S1", None),
 ("s1_gate_routine",       "RED",   j4_meta("gateRoutine", {"ph$14245":"bogus_routine","ph$14263":"player_stream_fetch",
                                 "ph$1426d":None,"ph$14317":"script_dispatch_jmpi_8317","ph$14503":"slot_flag20_reset_8503",
                                 "ph$14110":None,"ph$14116":"spawn_record_init_8116","ph$1ec26":None}), "S1", None),
 ("s1_roster_missing",     "RED",   j4_meta_del("gateClass", "ph$1ec26"),              "S1",   None),
 # ---- L1 p166 读数面复算 ----
 ("l1_evs",                "RED",   tail_bump("evs", 1, "legacy", "pause"),            "L1",   None),
 ("l1_persite_n",          "RED",   bump_persite("n"),                                 "L1",   None),
 ("l1_persite_fr",         "RED",   bump_persite_fr(),                                 "L1",   None),
 ("l1_persite_site",       "RED",   rename_persite_site(),                             "L1",   None),
 ("l1_dep_cnt",            "RED",   bump_hist("depCnt"),                               "L1",   None),
 ("l1_dep_miss",           "RED",   bump_hist("depMiss"),                              "L1",   None),
 ("l1_d317",               "RED",   bump_d317(),                                       "L1",   None),
 ("l1_depmiss_rows",       "RED",   drop_depmiss_row(),                                "L1",   None),
 # ---- L2 p166 gates 锚定 ----
 ("l2_legacy_g110",        "RED",   bump_gate_sync("g110", 1, 2, "legacy", "bossinj"),   "L2",   None),
 ("l2_legacy_g503",        "RED",   bump_gate_sync("g503", 1, 2, "legacy", "bossinj"),   "L2",   None),
 ("l2_legacy_g245",        "RED",   bump_gate_sync("g245", 1, 1, "legacy", "over"),      "L2",   None),
 # ---- C 守恒 ----
 ("c_byboot_sum",          "RED",   bump_byboot("g110"),                               "C",    None),
 ("c_rawdepth_sum",        "RED",   bump_rawdep("g110", 1),                            "C",    None),
 ("c_byboot_row",          "RED",   lambda D: (lambda R: (tail(R)["gatesByBoot"].pop(), save(D["fixed"]["bossinj"], R)))(load(D["fixed"]["bossinj"])), "C", None),
 # ---- F 结构 ----
 ("f_fixed_chain",         "RED",   set_install("installChain", 2, "ph$14110", 2),     "F",    None),
 ("f_fixed_depth",         "RED",   set_install("installDepth", 2, "ph$14110", 0),     "F",    None),
 ("f_legacy_depth",        "RED",   set_install("installDepth", 2, "ph$14110", 0, "legacy", "bossinj"), "F", None),
 ("f_legacy_chain",        "RED",   set_install("installChain", 2, "ph$14110", 1, "legacy", "bossinj"), "F", None),
 ("f_fixed_nested",        "RED",   set_nested("g110", 1, "fixed", "bossinj"),         "F",    None),
 ("f_fixed_rawdep_l2",     "RED",   move_rawdep("g110", 1, 2, 1, "fixed", "bossinj"),  "F",    None),
 ("f_fixed_orig_hooked",   "RED",   move_origkind("g110", "pristine", "hooked", 1, "fixed", "bossinj"), "F", None),
 # ---- D 算术 ----
 ("d_fixed_g110_sync",     "RED",   bump_gate_sync("g110"),                            "D",    None),
 ("d_boot1_shift",         "RED",   bump_gate_sync("g110", 1, 1),                      "D",    None),
 ("d_legacy_gate_plus",    "RED",   bump_gate_sync("g110", 1, 2, "legacy", "bossinj"),   "D",    "L2"),
 ("d_idiom_inflate",       "RED",   bump_gate_sync("g503", 1, 2, "legacy", "bossinj"),   "D",    "L2"),
 ("d_nested",              "RED",   set_nested("g110", 999999),                        "D",    None),
 ("d_rawdep_witness",      "RED",   move_rawdep("g110", 2, 1),                         "D",    None),
 ("d_rawdep_l2_zero",      "RED",   move_rawdep("gnmi", 2, 1),                         "D",    None),
 ("d_orig_hooked_minus",   "RED",   move_origkind("g110", "hooked", "pristine", 1),     "D",    None),
 ("d_orig_pristine_minus", "RED",   set_origkind("gnmi", "pristine", 111262),           "D",    None),
 ("d_orig_idiom_hooked",   "RED",   move_origkind("g503", "pristine", "hooked", 1),     "D",    None),
 # ---- X 与 p167 交叉对读 ----
 ("x_g263_both",           "RED",   None,                                              "X",    "L2"),
 ("x_gnmi_both",           "RED",   None,                                              "X",    "L2"),
 # ---- I 零触动 ----
 ("i_fixed_d317",          "RED",   bump_d317("fixed", "over"),                        "I",    None),
 ("i_events_pair",         "RED",   bump_event_n("fixed", "pause"),                    "I",    None),
 ("i_boots1_gates",        "RED",   bump_gate_sync("g245", 1, 1, "fixed", "pause"),   "I",    None),
 # ---- P1 探针腿 ----
 ("p1_fires",              "RED",   probe_edit("pb2", ["afterBoot2Install","dispatch","g110","fires"], 1), "P1", None),
 ("p1_chain_v3",           "RED",   probe_edit("pb3", ["afterBoot2Install","chain","ph$14110"], 2),        "P1", None),
 ("p1_leftover",           "RED",   probe_edit("pb2", ["boot2pre","ph$14110","leftoverHook"], False),      "P1", None),
 ("p1_control",            "RED",   probe_edit("pb3", ["controlPristine","g110","fires"], 2),              "P1", None),
 ("p1_drop_dispatch_leg",  "RED",   probe_edit("pb2", ["afterBoot2Install","dispatch","g110"], "__DEL__"),  "P1", None),
 ("p1_style",              "RED",   probe_edit("pb3", ["style"], "v2"),                "P1",   None),
 ("p1_idiom_class",        "RED",   probe_edit("pb2", ["boot2pre","ph$14245","idiomEntry"], False),        "P1", None),
 ("p1_missing_probe",      "RED",   delete_probe("pb3"),                               "P1",   None),
 # ---- REGISTER：蕴含格（红点归属如实登记，不冒充本腿有牙）----
 ("reg_legacy_byboot",     "REG",   bump_byboot("g110", 2, 1, "legacy", "bossinj"),    "C",    None),
 ("reg_fixed_gate_only",   "REG",   bump_gate("g110", 1, "fixed", "bossinj"),          "C",    None),
 ("reg_nest_leg_removed",  "REG",   set_nested("g110", 999999),                        "PIN",  "NEST"),
 ("reg_orig_leg_removed",  "REG",   move_origkind("g110", "hooked", "pristine", 1),     "PIN",  "ORIG"),
 ("reg_orig_prist_removed","REG",   set_origkind("gnmi", "pristine", 111262),           "PIN",  "ORIG"),
 ("reg_x_removed",         "REG",   bump_gate_sync("g263", 1, 1),                      "D",    "X"),
 ("reg_i_after_d",         "REG",   bump_gate("g245", 1, "fixed", "pause"),            "C",    None),
 # ---- GREEN：正对照＋声明盲区（必须绿）----
 ("green_depmiss_ctx",     "GREEN", set_field("depmiss", ["g","g317"], 424242, "legacy", "pause"),  None, None),
 ("green_events_ctx_g",    "GREEN", lambda D: (lambda R: (tail(R)["events"][0]["ctx"][0]["g"].__setitem__("g317", 424242), save(D["legacy"]["pause"], R)))(load(D["legacy"]["pause"])), None, None),
 ("green_meta_pokes",      "GREEN", j4_meta("pokes", 7),                               None, None),
 ("green_probe_taint",     "GREEN", probe_edit("pb2", ["genTaint"], {}),               None, None),
 ("green_probe_boot1",     "GREEN", probe_edit("pb2", ["boot1","tableIsomorphic"], False),          None, None),
]

def _x_both(gate, boot):
    """两档 gates＋gatesByBoot[boot]＋rawDepth[1] 同挪＝C/F/D 全绿，只剩 X 的 p167 对读会红。"""
    def f(D):
        for side in ("fixed", "legacy"):
            for band in BANDS:
                R = load(D[side][band]); t = tail(R)
                if gate not in t["gates"]: save(D[side][band], R); continue
                b = t["boots"] if boot == "last" else boot
                t["gates"][gate] += 1
                bb(t, b)[gate] = bb(t, b).get(gate, 0) + 1
                rd = t["rawDepth"].setdefault(gate, {}); rd["1"] = rd.get("1", 0) + 1
                ok = t["origKind"].setdefault(gate, {}); ok["pristine"] = ok.get("pristine", 0) + 1
                save(D[side][band], R)
    return f
CELLS[CELLS.index(("x_g263_both", "RED", None, "X", "L2"))] = ("x_g263_both", "RED", _x_both("g263", 1), "X", "L2")
CELLS[CELLS.index(("x_gnmi_both", "RED", None, "X", "L2"))] = ("x_gnmi_both", "RED", _x_both("gnmi", 1), "X", "L2")

def prep(tmp):
    D = {"fixed": {}, "legacy": {}}
    for sub in ("fixed", "legacy"):
        os.makedirs(os.path.join(tmp, sub), exist_ok=True)
        for b in BANDS:
            src = os.path.join(SRC_F if sub == "fixed" else SRC_L, "p168_%s.jsonl" % b)
            dst = os.path.join(tmp, sub, "p168_%s.jsonl" % b); shutil.copy(src, dst); D[sub][b] = dst
    for nm, src in (("pb2", PB2), ("pb3", PB3)):
        dst = os.path.join(tmp, nm + ".txt"); shutil.copy(src, dst); D[nm] = dst
    return D

def run_summarize(D, skip=None):
    cmd = ["node", os.path.join(W, "tools", "p168_summarize.js"), "--in", os.path.dirname(D["fixed"]["pause"]),
           "--legacy-in", os.path.dirname(D["legacy"]["pause"]), "--probe2", D["pb2"], "--probe3", D["pb3"],
           "--mutate", os.path.join(D["tmp"], "mv.json")]
    env = dict(os.environ)
    if skip: env["P168_SKIP"] = skip
    p = subprocess.run(cmd, cwd=W, capture_output=True, text=True, env=env, timeout=900)
    return p.returncode, (p.stdout + p.stderr)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--measure", action="store_true")
    ap.add_argument("--out", default="/tmp/p168_v2/p168_mutate.json"); a = ap.parse_args()
    res = []
    for name, role, mut, expect, skip in CELLS:
        tmp = tempfile.mkdtemp(prefix="p168mv_")
        try:
            D = prep(tmp); D["tmp"] = tmp
            if mut: mut(D)
            rc, text = run_summarize(D, skip=skip)
            tag = None; msg = ""
            for line in text.splitlines():
                m = TAGRE.match(line.strip().removeprefix("Error: "))
                if m: tag = m.group(1); msg = line.strip(); break
            actual = "GREEN" if rc == 0 else (tag or "OTHER")
            if a.measure:
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "head": (msg or (text.strip().splitlines()[-1] if text.strip() else ""))[:200]})
                print("%-22s %-6s skip=%-5s rc=%d actual=%s %s" % (name, role, skip, rc, actual,
                      (msg or (text.strip().splitlines()[-1][:110] if text.strip() else ""))))
            else:
                ok = (actual == "GREEN") if role in ("BASE", "GREEN") else (actual == expect)
                if ok and actual == "GREEN": verdict = "BASE" if role == "BASE" else "GREEN"
                elif ok: verdict = "REGISTER" if role == "REG" else "CAUGHT"
                elif actual == "GREEN": verdict = "BAD"
                else: verdict = "WRONGGATE"
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "verdict": verdict, "head": msg[:200]})
                print("%-22s %-6s skip=%-5s expect=%-5s actual=%-5s %s" % (name, role, skip, expect, actual, verdict))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    tally = {}
    for r in res: tally[r.get("verdict", "MEASURED")] = tally.get(r.get("verdict", "MEASURED"), 0) + 1
    print("TALLY", json.dumps(tally, ensure_ascii=False))
    sha = lambda p: __import__("hashlib").sha256(open(p, "rb").read()).hexdigest()
    meta = {"measuredFirst": True,
            "note": "期望红集合先 --measure 实测后钉；REGISTER=该腿被别的判据先抓住（如实登记红点归属，不冒充本腿有牙）",
            "inputs": {"fixed": {b: sha(os.path.join(SRC_F, "p168_%s.jsonl" % b)) for b in BANDS},
                       "legacy": {b: sha(os.path.join(SRC_L, "p168_%s.jsonl" % b)) for b in BANDS},
                       "probe2": sha(PB2), "probe3": sha(PB3)},
            "summarizeSha": sha(os.path.join(W, "tools", "p168_summarize.js")),
            "instrumentSha": sha(os.path.join(W, "tools", "p168_gate_family.js")),
            "probeToolSha": sha(os.path.join(W, "tools", "p168_probe_hookchain.js"))}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p168-mutate/v1", "meta": meta, "cells": res, "tally": tally}, f, ensure_ascii=False, indent=1)
    if not a.measure and (tally.get("BAD") or tally.get("WRONGGATE")): sys.exit(1)

main()
