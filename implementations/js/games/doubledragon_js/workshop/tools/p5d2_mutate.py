#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5d2 判据电池（范式照 p165/p166/p167/p168）：对 6 带 × 4 档运行流＋r2 复跑做单点突变，
逐格重跑 p5d2_summarize，按错误前缀断言红点落在哪条腿。
分类：BASE 基线绿／CAUGHT 红在声明判据／BLIND 声明盲区（摘掉该腿后本格必须绿＝如实交底）／
WRONGGATE 红在别的判据／BAD 预期红却绿、预期绿却红／REGISTER 蕴含格（该腿被别的判据先抓住，
如实登记红点归属，不冒充本腿有牙）。
纪律：期望红集合先 --measure 后钉（p5c85 教训）；突变＝就地改值/等量挪移，不留半致状态；
     需要摘掉某条腿才见血的格，在 skip 里写明摘哪条（P5D2_SKIP）。
用法：python3 tools/p5d2_mutate.py [--measure] [--out /tmp/.../p5d2_mutate.json]
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC1 = "/tmp/p5d2/r1"; SRC2 = "/tmp/p5d2/r2"
MODES = ["control", "teardown", "no-teardown", "doublewrap"]
BANDS = ["pause", "over", "bossinj", "play_l4", "play_l6", "play_l8"]
TAGRE = re.compile(r"^(J4|S1|A|B|D|K|R|G|T|P|E|X|DW|PIN)\b")
ID_PH = 0x14245              # g245（idiom 门）
NAT_PH = 0x1ee25             # n1ee25（非 idiom 扩门）

def load(p):
    with open(p, encoding="utf-8") as f: return [json.loads(l) for l in f if l.strip()]
def save(p, R):
    with open(p, "w", encoding="utf-8") as f:
        for r in R: f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")

class Ctx:
    """mutator 的唯一入口：ed(mode,band,fn) 就地改一份运行流。"""
    def __init__(self, root): self.root = root
    def path(self, mode, band, side="r1"): return os.path.join(self.root, side, "%s_%s.jsonl" % (mode, band))
    def ed(self, mode, band, fn, side="r1"):
        p = self.path(mode, band, side); R = load(p); fn(R); save(p, R)

def tail(R):
    for r in R:
        if r.get("t") == "tail": return r
    raise KeyError("无 tail")
def boots(R): return [r for r in R if r.get("t") == "boot"]
def ends(R): return [r for r in R if r.get("t") == "bootend"]
def boot(R, b): return [r for r in boots(R) if r["b"] == b][0]
def end(R, b): return [r for r in ends(R) if r["b"] == b][0]

def fake_taint(ph, layers=1):
    return {"ph": ph, "name": "bogus", "layers": layers, "tags": {"ours:p5d2-bogus": layers}}

# ---------- 突变子 ----------
def m(mode, band, fn):
    def f(c): c.ed(mode, band, fn)
    return f
def set_tail(mode, band, field, val):
    return m(mode, band, lambda R: tail(R).__setitem__(field, val))
def bump_tail(mode, band, field, gate, delta=1):
    def fn(R): tail(R)[field][gate] += delta
    return m(mode, band, fn)
def del_row(mode, band, t, k=0):
    def fn(R):
        rows = [r for r in R if r.get("t") == t]
        R.remove(rows[k])
    return m(mode, band, fn)
def boot_field(mode, band, b, path, val):
    def fn(R):
        o = boot(R, b)
        for k in path[:-1]: o = o[k]
        if val == "__DEL__": del o[path[-1]]
        else: o[path[-1]] = val
    return m(mode, band, fn)
def end_field(mode, band, b, path, val):
    def fn(R):
        o = end(R, b)
        for k in path[:-1]: o = o[k]
        if isinstance(val, tuple) and val[0] == "__MOVE__":
            src, n = val[1], val[2]
            o[src] = o.get(src, 0) - n; o[path[-1]] = o.get(path[-1], 0) + n
        elif val == "__DEL__": del o[path[-1]]
        else: o[path[-1]] = val
    return m(mode, band, fn)
def install_row(mode, band, b, gate, field, val):
    def fn(R):
        row = [x for x in boot(R, b)["install"]["rows"] if x["gate"] == gate][0]
        row[field] = val
    return m(mode, band, fn)
def verify_row(mode, band, b, gate, field, val):
    def fn(R):
        row = [x for x in end(R, b)["verifyInstalled"] if x["gate"] == gate][0]
        row[field] = val
    return m(mode, band, fn)
def gate_field(mode, band, b, gate, path, val):
    return end_field(mode, band, b, ["counters", gate] + path, val)
def sync_arrivals(mode, band, gate, delta=1, b=1):
    """boot 到站＋rawDepth[1]＋tail 合计三处同挪＝D/T 的守恒面不动，只有跨档/跨仪器对读会红。"""
    def fn(R):
        c = end(R, b)["counters"][gate]
        c["arrivals"] += delta; c["rawDepth"]["1"] = c["rawDepth"].get("1", 0) + delta
        tail(R)["totalArrivals"][gate] += delta
    return m(mode, band, fn)
def taint_push(mode, band, b, where, ph=ID_PH, layers=1):
    def fn(R): boot(R, b)["startAudit"]["idiom"][where].append(fake_taint(ph, layers))
    return m(mode, band, fn)
def end_taint_push(mode, band, b, where, ph=ID_PH):
    def fn(R): end(R, b)[where]["taintGen"].append(fake_taint(ph))
    return m(mode, band, fn)
def all_modes(band, fn, side="r1"):
    def f(c):
        for mo in MODES: c.ed(mo, band, fn, side)
    return f

# ---------- 电池 ----------
# (cell, role, mut, expect_tag, skip_leg)
CELLS = [
 ("base", "BASE", None, None, None),
 # ---- J4 来路 ----
 ("j4_producer_sha",     "RED", set_tail("teardown", "pause", "producerSha", "0" * 64),        "J4", None),
 ("j4_installer_sha",    "RED", set_tail("teardown", "pause", "installerSha", "0" * 64),       "J4", None),
 ("j4_static_sha",       "RED", set_tail("teardown", "pause", "staticSha", "0" * 64),          "J4", None),
 ("j4_tape_sha",         "RED", set_tail("teardown", "pause", "tapeSha", "0" * 64),            "J4", None),
 ("j4_frames",           "RED", set_tail("teardown", "pause", "frames", 3601),                 "J4", None),
 ("j4_band_label",       "RED", set_tail("teardown", "pause", "band", "bogus"),                "J4", None),
 ("j4_mode_label",       "RED", set_tail("no-teardown", "pause", "mode", "teardown"),          "J4", None),
 ("j4_gate_family",      "RED", set_tail("teardown", "pause", "gates", "std"),                 "J4", None),
 ("j4_boots_minus",      "RED", set_tail("teardown", "bossinj", "boots", 1),                   "J4", None),
 ("j4_gate_rename",      "RED", m("teardown", "pause", lambda R: tail(R)["gateNames"].__setitem__(0,
                                    dict(tail(R)["gateNames"][0], n="g999"))),                  "J4", None),
 ("j4_gate_ph",          "RED", m("teardown", "pause", lambda R: tail(R)["gateNames"].__setitem__(0,
                                    dict(tail(R)["gateNames"][0], ph="ph$14244"))),             "J4", None),
 ("j4_drop_bootend",     "RED", del_row("teardown", "bossinj", "bootend", 1),                   "J4", None),
 ("j4_boot_seq",         "RED", boot_field("teardown", "bossinj", 2, ["b"], 1),                 "J4", None),
 ("j4_tape_swap",        "RED", set_tail("teardown", "pause", "tape", "tapes/tape_gameover.json"), "J4", None),
 # ---- S1 名册 ----
 ("s1_membership_flip",  "RED", m("teardown", "pause", lambda R: tail(R)["gateNames"].__setitem__(2,
                                    dict(tail(R)["gateNames"][2], idiomEntry=True))),           "S1", None),
 ("s1_checked_shrink",   "RED", boot_field("teardown", "pause", 1, ["startAudit", "idiom", "checked"], 15), "S1", None),
 ("s1_checked_variance", "RED", boot_field("teardown", "bossinj", 2, ["startAudit", "idiom", "checked"], 999), "S1", None),
 # ---- A 同表 ----
 ("a_sametable_false",   "RED", boot_field("teardown", "bossinj", 2, ["sameTable"], False),      "A", None),
 ("a_sametable_boot1",   "RED", boot_field("teardown", "pause", 1, ["sameTable"], True),         "A", None),
 # ---- B boot 数 ----
 ("b_resets_seen",       "RED", boot_field("teardown", "bossinj", 2, ["resetsSeen"], 0),         "B", None),
 ("b_boots_expect",      "RED", m("teardown", "pause", lambda R: (tail(R).__setitem__("boots", 2),
                                    tail(R)["resetFrames"].append(1234))),                       "B", None),
 # ---- D depth（P0-a 主证）----
 ("d_postlayers_2",      "RED", install_row("teardown", "pause", 1, "g245", "postLayers", 2),    "D", None),
 ("d_entrynotmine",      "RED", install_row("teardown", "pause", 1, "g245", "entryIsMine", False), "D", None),
 ("d_verify_layers",     "RED", verify_row("teardown", "pause", 1, "gnmi", "layers", 2),         "D", None),
 ("d_verify_notmine",    "RED", verify_row("teardown", "pause", 1, "gnmi", "entryIsMine", False), "D", None),
 ("d_rawdepth_level2",   "RED", gate_field("teardown", "pause", 1, "g245", ["rawDepth"],
                                    {"2": 2663}),                                                "D", None),
 ("d_nested_seen",       "RED", gate_field("teardown", "pause", 1, "g245", ["nested"], 3),       "D", None),
 ("d_origkind_hooked",   "RED", gate_field("teardown", "pause", 1, "g245", ["origKind"],
                                    {"hooked": 2663}),                                           "D", None),
 ("d_control_arrivals",  "RED", gate_field("control", "pause", 1, "g245", ["arrivals"], 5),      "D", None),
 # ---- K 遗留 ----
 ("k_teardown_pre1",     "RED", install_row("teardown", "bossinj", 2, "g245", "preLayers", 1),   "K", None),
 ("k_nt_boot1_pre1",     "RED", install_row("no-teardown", "bossinj", 1, "n1ee25", "preLayers", 1), "K", None),
 ("k_nt_boot2_pre0",     "RED", install_row("no-teardown", "bossinj", 2, "n1ee25", "preLayers", 0), "K", None),
 ("k_leftover_owner",    "RED", install_row("no-teardown", "bossinj", 2, "n1ee25", "preIsLeftoverMine", False), "K", None),
 ("k_foreign_hook",      "RED", install_row("teardown", "pause", 1, "g245", "preForeign", 1),    "K", None),
 # ---- R 全表残留 ----
 ("r_start_hooked",      "RED", boot_field("teardown", "pause", 1, ["startAudit", "table", "hooked"], 1), "R", None),
 ("r_install_hooked",    "RED", boot_field("teardown", "pause", 1, ["install", "table", "hooked"], 19),   "R", None),
 ("r_afterrun_hooked",   "RED", end_field("teardown", "pause", 1, ["tableAfterRun", "hooked"], 19),       "R", None),
 ("r_uninstall_left",    "RED", end_field("teardown", "pause", 1, ["tableAfterUninstall", "hooked"], 1),  "R", None),
 ("r_uninstall_layer",   "RED", m("teardown", "pause", lambda R: end(R, 1)["uninstall"].__setitem__(0,
                                    dict(end(R, 1)["uninstall"][0], layersAfter=1))),            "R", None),
 ("r_nt_count_20",       "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "table", "hooked"], 20), "R", None),
 ("r_nt_tags_foreign",   "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "table", "tags"],
                                    {"foreign:x": 9}),                                           "R", None),
 ("r_dw_install",        "RED", boot_field("doublewrap", "pause", 1, ["install", "table", "hooked"], 19),  "R", None),
 # ---- G idiom 生命周期（P1-a）----
 ("g_td_taint_gen",      "RED", taint_push("teardown", "bossinj", 1, "taintGen"),                "G", None),
 ("g_td_repair",         "RED", boot_field("teardown", "bossinj", 1, ["startAudit", "repaired"],
                                    [{"ph": ID_PH, "where": "mod.gen"}]),                        "G", None),
 ("g_nt_boot1_taint",    "RED", taint_push("no-teardown", "bossinj", 1, "taintGen"),             "G", None),
 ("g_nt_boot2_clean",    "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "idiom", "taintGen"], []), "G", None),
 ("g_nt_site_native",    "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "idiom", "taintGen"],
                                    [fake_taint(NAT_PH)]),                                       "G", None),
 ("g_nt_orig_clean",     "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "idiom", "taintOrig"], []), "G", None),
 ("g_nt_repair_left",    "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "idiomAfterRepair", "taintGen"],
                                    [fake_taint(ID_PH)]),                                        "G", None),
 ("g_nt_repair_count",   "RED", boot_field("no-teardown", "bossinj", 2, ["startAudit", "repaired"],
                                    [{"ph": ID_PH, "where": "mod.gen"}]),                        "G", None),
 ("g_afterrun_taint",    "RED", end_taint_push("teardown", "bossinj", 1, "idiomAfterRun"),       "G", None),
 ("g_uninstall_taint",   "RED", end_taint_push("teardown", "bossinj", 1, "idiomAfterUninstall"), "G", None),
  ("g_dw_taint_layers1",        "RED", boot_field("doublewrap", "bossinj", 2, ["startAudit", "idiom", "taintGen"],
                                    [fake_taint(ID_PH, 1)]),                                     "G", None),
 ("g_dw_persist_gone",   "RED", end_field("doublewrap", "bossinj", 2, ["idiomAfterRun", "taintGen"], []),  "G", None),
 # ---- T 守恒 ----
  ("t_sum_vs_tail",       "RED", bump_tail("teardown", "bossinj", "totalArrivals", "g245", 1),     "T", None),
 ("t_nt_vs_td",          "RED", sync_arrivals("no-teardown", "bossinj", "g245", 1, 1),           "T", None),
 ("t_dw_not_double",     "RED", sync_arrivals("doublewrap", "bossinj", "g245", 1, 1),            "T", None),
 ("t_rawdepth_sum",      "RED", gate_field("teardown", "pause", 1, "g245", ["rawDepth"], {"1": 2662}), "T", None),
 # ---- P 扰动 ----
 ("p_fp_cyc",            "RED", end_field("teardown", "bossinj", 2, ["fp", "cyc"], 1),           "P", None),
 ("p_fp_pc",             "RED", end_field("no-teardown", "pause", 1, ["fp", "pc"], "ph$0000"),   "P", None),
 ("p_fp_ramfb",          "RED", end_field("doublewrap", "over", 1, ["fp", "ramFbSha"], "0" * 64), "P", None),
 # ---- E 复算 ----
 ("e_r2_drift",          "RED", m("teardown", "pause", lambda R: None, ) ,                      "E", None),
 ("e_r2_missing",        "RED", None,                                                           "E", None),
 # ---- X 跨仪器对读 ----
 ("x_std_g245",          "RED", None,                                                           "X", None),
 ("x_std_gnmi",          "RED", None,                                                           "X", None),
 # ---- DW 负对照 ----
 ("dw_layers1",          "RED", verify_row("doublewrap", "pause", 1, "g245", "layers", 1),      "DW", None),
 ("dw_no_level2",        "RED", gate_field("doublewrap", "pause", 1, "g245", ["rawDepth"], {"1": 5326}), "DW", None),
 ("dw_nested0",          "RED", gate_field("doublewrap", "pause", 1, "g245", ["nested"], 0),    "DW", None),
 ("dw_origkind_clean",   "RED", gate_field("doublewrap", "pause", 1, "g245", ["origKind"], {"pristine": 5326}), "DW", None),
 ("dw_pre_layers",       "RED", install_row("doublewrap", "bossinj", 2, "n1ee25", "preLayers", 0), "DW", None),
 # ---- PIN ----
 ("pin_fp_lastboot",     "RED", None,                                                           "PIN", None),
 ("pin_dw_depthkey",     "RED", None,                                                           "PIN", None),
 ("pin_boots_play_l6",   "RED", None,                                                           "PIN", None),
 # ---- REGISTER：蕴含格（红点归属如实登记，不冒充本腿有牙）----
 ("reg_cross_vs_k",      "REG",  install_row("no-teardown", "bossinj", 2, "n1ee25", "preLayers", 0), "K", None),
 ("reg_pin_count_vs_r",  "REG",  boot_field("no-teardown", "bossinj", 2, ["startAudit", "table", "hooked"], 10), "R", None),
 ("reg_pin_dw_vs_t",     "REG",  bump_tail("doublewrap", "bossinj", "totalArrivals", "g245", 1),  "T", None),
 ("reg_pin_taint_vs_g",  "REG",  boot_field("no-teardown", "bossinj", 2, ["startAudit", "idiom", "taintGen"],
                                    [fake_taint(ID_PH)] + [fake_taint(0x1ea7b)]),                 "G", None),
  ("reg_p_vs_pin",        "REG",  m("control", "pause", lambda R: end(R, 1)["fp"].__setitem__("odd", 1 - end(R, 1)["fp"]["odd"])), "P", None),
 ("reg_d_vs_t",          "REG",  gate_field("teardown", "pause", 1, "g245", ["arrivals"], 27517),  "T", None),
 # ---- BLIND：声明盲区（摘掉指定腿后本格必须绿＝该证据只剩这一条腿）----
 ("blind_dw_depth_pin",  "BLIND", m("doublewrap", "pause", lambda R: end(R, 1)["counters"]["g245"]["rawDepth"].__setitem__("3", 0)), None, "PIN"),
  ("blind_a_only",        "BLIND", boot_field("no-teardown", "bossinj", 2, ["sameTable"], False),   None, "A"),
  ("blind_s1_only",       "BLIND", boot_field("no-teardown", "pause", 1, ["startAudit", "idiom", "checked"], 15), None, "S1"),
 ("blind_k_owner_only",  "BLIND", install_row("no-teardown", "bossinj", 2, "n1ee25", "preIsLeftoverMine", False), None, "K"),
 ("blind_e_r2_only",     "BLIND", None,                                                          None, "E"),
 # ---- P5e1：play_l8 专项（新带自带证人，不是"多跑一份"）----
 ("k_teardown_pre1_l8",  "RED", install_row("teardown", "play_l8", 1, "g245", "preLayers", 1),   "K", None),
 ("dw_nested0_l8",       "RED", gate_field("doublewrap", "play_l8", 1, "g245", ["nested"], 0),   "DW", None),
 ("pin_boots_play_l8",   "RED", None,                                                           "PIN", None),
 # ---- GREEN：正对照与不判字段（必须绿；r1 单档改动会撞 E 腿 ⇒ 只动非 r2 档）----
 ("green_extra_field",   "GREEN", m("doublewrap", "pause", lambda R: tail(R).__setitem__("bogusField", 7)), None, None),
 ("green_gate_kind",     "GREEN", m("doublewrap", "pause", lambda R: tail(R)["gateNames"].__setitem__(0,
                                    dict(tail(R)["gateNames"][0], kind="whatever"))),            None, None),
 ("green_taint_tags",    "GREEN", boot_field("doublewrap", "bossinj", 2, ["startAudit", "idiom", "taintGen", 0, "tags"],
                                    {"ours:p5d2-doublewrap": 2}),                                None, None),
 ("green_dw_origkind_extra", "GREEN", gate_field("doublewrap", "pause", 1, "g245", ["origKind", "bogus"], 0), None, None),
 ("green_first_hooked_key", "GREEN", boot_field("doublewrap", "bossinj", 2, ["startAudit", "table", "firstHookedKeys"], []), None, None),
]

def set_cell(name, role, mut, expect, skip):
    i=[n for n,c in enumerate(CELLS) if c[0]==name][0]; CELLS[i]=(name, role, mut, expect, skip)

def _e_r2_real(c):
    """r2 复跑流单点漂移（boot1 帧号 +1）⇒ 只剩 E 复算腿会红。"""
    p = c.path("teardown", "pause", "r2"); R = load(p); R[0]["f"] = R[0]["f"] + 1; save(p, R)
def _e_r2_missing(c):
    os.remove(c.path("teardown", "pause", "r2"))
set_cell("e_r2_drift",   "RED", _e_r2_real,    "E",   None)
set_cell("e_r2_missing", "RED", _e_r2_missing, "E",   None)
set_cell("blind_e_r2_only", "BLIND", _e_r2_real, None, "E")

def _x_std(gate):
    """三档同量挪（teardown/no-teardown 各 +1、doublewrap +2）⇒ 守恒面与档间等式全不动，
    只剩"std 门到站 ⇄ p5b168 发布 fixed.gates"这条跨仪器对读会红。"""
    def f(c):
        for mode, delta, side in (("teardown", 1, "r1"), ("teardown", 1, "r2"),   # r2 同步挪＝E 复算腿不动
                                  ("no-teardown", 1, "r1"), ("doublewrap", 2, "r1")):
            p = c.path(mode, "bossinj", side); R = load(p)
            cc = end(R, 1)["counters"][gate]
            cc["arrivals"] += delta; cc["rawDepth"]["1"] += delta
            tail(R)["totalArrivals"][gate] += delta
            save(p, R)
    return f
set_cell("x_std_g245", "RED", _x_std("g245"), "X", None)
set_cell("x_std_gnmi", "RED", _x_std("gnmi"), "X", None)

def _pin_fp(c):
    """四档末 boot fp 同改（P 腿等式不红）＋r2 同步（E 腿不红）⇒ 只剩 PIN 的 fpLastBoot 会红。"""
    for mode in MODES:
        R = load(c.path(mode, "pause")); end(R, 1)["fp"]["frameBufSha"] = "f" * 64; save(c.path(mode, "pause"), R)
    for mode in ("control", "teardown"):
        p = c.path(mode, "pause", "r2"); R = load(p); end(R, 1)["fp"]["frameBufSha"] = "f" * 64; save(p, R)
def _pin_dw_depth(c):
    """doublewrap 到站直方里塞一枚永不到站的层号：只有 PIN 的 depthKeysDW 认得出来。"""
    R = load(c.path("doublewrap", "pause")); end(R, 1)["counters"]["gnmi"]["rawDepth"]["9"] = 0
    save(c.path("doublewrap", "pause"), R)
def _pin_boots(c):
    """play_l6 末次 reset 整体摘掉（boot 行＋bootend 行＋boots＋resetFrames 四处同摘）⇒ 只剩 PIN 的 boots 会红。"""
    for mode in MODES:
        p = c.path(mode, "play_l6"); R = load(p)
        R.remove(ends(R)[-1]); R.remove(boots(R)[-1])
        t = tail(R); t["boots"] -= 1; t["resetFrames"].pop()
        save(p, R)
set_cell("pin_fp_lastboot",   "RED", _pin_fp,       "PIN", None)
set_cell("pin_dw_depthkey",   "RED", _pin_dw_depth, "PIN", None)
set_cell("pin_boots_play_l6",   "REG", _pin_boots,    "B",   None)  # 实测先被 B 腿抓住⇒本腿只剩"读数被钉住"这一层牙

def _pin_boots_l8(c):
    """P5e1：play_l8 末次 reset 整体摘掉（同 _pin_boots 机理，换带）⇒ 只剩 PIN 的 boots 认得出来。"""
    for mode in MODES:
        p = c.path(mode, "play_l8"); R = load(p)
        R.remove(ends(R)[-1]); R.remove(boots(R)[-1])
        t = tail(R); t["boots"] -= 1; t["resetFrames"].pop()
        save(p, R)
set_cell("pin_boots_play_l8",   "REG", _pin_boots_l8, "B",   None)  # 2026-12-31 --measure 实测：先被 B 腿抓住（boots 3≠4），与 play_l6 同形⇒如实登记红点归属，不冒充 PIN 有牙

def prep(tmp):
    for side in ("r1", "r2"):
        shutil.copytree(SRC1 if side == "r1" else SRC2, os.path.join(tmp, side))
    return Ctx(tmp)

def run_summarize(c, skip=None):
    cmd = ["node", os.path.join(W, "tools", "p5d2_summarize.js"), "--in", os.path.join(c.root, "r1"),
           "--r2", os.path.join(c.root, "r2"), "--mutate", os.path.join(c.root, "mv.json")]
    env = dict(os.environ)
    if skip: env["P5D2_SKIP"] = skip
    p = subprocess.run(cmd, cwd=W, capture_output=True, text=True, env=env, timeout=1800)
    return p.returncode, (p.stdout + p.stderr)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--measure", action="store_true")
    ap.add_argument("--out", default="/tmp/p5d2/p5d2_mutate.json"); a = ap.parse_args()
    res = []
    for name, role, mut, expect, skip in CELLS:
        tmp = tempfile.mkdtemp(prefix="p5d2mv_")
        try:
            c = Ctx(tmp); prep(tmp)
            if mut: mut(c)
            rc, text = run_summarize(c, skip=skip)
            tag = None; msg = ""
            for line in text.splitlines():
                mm = TAGRE.match(line.strip().removeprefix("Error: "))
                if mm: tag = mm.group(1); msg = line.strip(); break
            actual = "GREEN" if rc == 0 else (tag or "OTHER")
            head = (msg or (text.strip().splitlines()[-1] if text.strip() else ""))[:200]
            if a.measure:
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "head": head})
                print("%-24s %-6s skip=%-5s rc=%d actual=%-6s %s" % (name, role, skip, rc, actual, head[:110]))
            else:
                want_green = role in ("BASE", "GREEN", "BLIND")
                ok = (actual == "GREEN") if want_green else (actual == expect)
                if ok and actual == "GREEN": verdict = role if role != "GREEN" else "GREEN"
                elif ok: verdict = "REGISTER" if role == "REG" else "CAUGHT"
                elif actual == "GREEN": verdict = "BAD"
                else: verdict = "WRONGGATE"
                res.append({"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                            "actual": actual, "verdict": verdict, "head": head})
                print("%-24s %-6s skip=%-5s expect=%-6s actual=%-6s %s" % (name, role, skip, expect, actual, verdict))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    tally = {}
    for r in res: tally[r.get("verdict", "MEASURED")] = tally.get(r.get("verdict", "MEASURED"), 0) + 1
    print("TALLY", json.dumps(tally, ensure_ascii=False))
    sha = lambda p: __import__("hashlib").sha256(open(p, "rb").read()).hexdigest()
    meta = {"measuredFirst": True,
            "note": "期望红集合先 --measure 实测后钉；REGISTER＝该腿被别的判据先抓住（如实登记红点归属，不冒充本腿有牙）；"
                    "BLIND＝摘掉声明的判据后本格转绿＝交底盲区",
            "inputs": {"r1": {m + "_" + b: sha(os.path.join(SRC1, "%s_%s.jsonl" % (m, b))) for m in MODES for b in BANDS},
                       "r2": {m + "_" + b: sha(os.path.join(SRC2, "%s_%s.jsonl" % (m, b))) for m in ("control", "teardown") for b in BANDS}},
            "summarizeSha": sha(os.path.join(W, "tools", "p5d2_summarize.js")),
            "instrumentSha": sha(os.path.join(W, "tools", "p5d2_boot_lifecycle.js")),
            "installerSha": sha(os.path.join(W, "tools", "gate_installer.js"))}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p5d2-mutate/v1", "meta": meta, "cells": res, "tally": tally}, f, ensure_ascii=False, indent=1)
    if not a.measure and (tally.get("BAD") or tally.get("WRONGGATE")): sys.exit(1)

main()
