#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5d2 判据电池（范式照 p165/p166/p167/p168）：对 6 带 × 4 档运行流＋r2 复跑做单点突变，
逐格重跑 p5d2_summarize，按错误前缀断言红点落在哪条腿。
分类：BASE 基线绿／CAUGHT 红在声明判据／BLIND 声明盲区（P5e10 起＝两路口径：什么都不摘必须红在声明腿
      ∧ 摘掉声明腿必须转绿；两半都实测过才算"这条证据只剩一枚证人"说得住）／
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
 # P5e10：J4 新增"审计穷尽数⇄盘上 idiom 模块派生的 ROSTER_PAIRS"⇒ 文件里排在 S1 之前，这两格的实测红点
 # 自本批起落在 J4（旧钉 S1 见段 234 台账）。S1 自己的牙没被摘：cross_s1_checked_s1（摘掉 J4）仍红在 S1。
 ("s1_checked_shrink",   "RED", boot_field("teardown", "pause", 1, ["startAudit", "idiom", "checked"], 15), "J4", None),
 ("s1_checked_variance", "RED", boot_field("teardown", "bossinj", 2, ["startAudit", "idiom", "checked"], 999), "J4", None),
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
 # ---- P5e10 第二证人对（同一枚突变跑两遍：摘旧腿⇒新腿必须咬／摘新腿⇒旧腿必须咬）----
 #      旧口径＝单边（只跑摘腿那遍）⇒ 一枚格子可以两条腿都没牙也照样记成 BLIND；本轮 5 枚 BLIND 全填：
 #      新腿在 p5d2_summarize.js 里都是"两个此前无关系的字段之间的关系"（改名换 tag 不算第二证人）。
 ("cross_dw_depth_t",     "RED", m("doublewrap", "pause", lambda R: end(R, 1)["counters"]["g245"]["rawDepth"].__setitem__("3", 0)), "T", "PIN"),
 ("cross_dw_depth_pin",   "RED", m("doublewrap", "pause", lambda R: end(R, 1)["counters"]["g245"]["rawDepth"].__setitem__("3", 0)), "PIN", "T"),
 ("cross_a_sametable_r",  "RED", boot_field("no-teardown", "bossinj", 2, ["sameTable"], False), "R", "A"),
 ("cross_a_sametable_a",  "RED", boot_field("no-teardown", "bossinj", 2, ["sameTable"], False), "A", "R"),
 ("cross_s1_checked_j4",  "RED", boot_field("no-teardown", "pause", 1, ["startAudit", "idiom", "checked"], 15), "J4", "S1"),
 ("cross_s1_checked_s1",  "RED", boot_field("no-teardown", "pause", 1, ["startAudit", "idiom", "checked"], 15), "S1", "J4"),
 ("cross_k_owner_r",      "RED", install_row("no-teardown", "bossinj", 2, "n1ee25", "preIsLeftoverMine", False), "R", "K"),
 ("cross_k_owner_k",      "RED", install_row("no-teardown", "bossinj", 2, "n1ee25", "preIsLeftoverMine", False), "K", "R"),
 ("cross_e_r2_j4",        "RED", None, "J4", "E"),
 ("cross_e_r2_e",         "RED", None, "E", "J4"),
 # ---- BLIND：声明盲区（两路口径；本轮 d2 五枚全填⇒本段暂无格子，口径在 d3 那本仍在用）----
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
set_cell("cross_e_r2_j4", "RED", _e_r2_real, "J4", "E")   # 摘掉 E（整份 r2 文本比等）后，r2 的结构面仍被 J4 抓住
set_cell("cross_e_r2_e",  "RED", _e_r2_real, "E",  "J4")  # 反向：摘掉新腿 J4，旧腿 E 依旧咬得住

def _x_std(gate):
    """三档同量挪（teardown/no-teardown 各 +1、doublewrap +2）⇒ 守恒面与档间等式全不动，
    只剩"std 门到站 ⇄ p5b168 发布 fixed.gates"这条跨仪器对读会红。
    P5e10：doublewrap 那 +2 改成"两层各 +1"——P5e10 新加了"逐层枚数⇄teardown 到站"这条等式，
    全记在层 1 上会先撞它（那是本意之外的红，不是跨仪器对读的牙）。"""
    def f(c):
        for mode, delta, side in (("teardown", 1, "r1"), ("teardown", 1, "r2"),   # r2 同步挪＝E 复算腿不动
                                  ("no-teardown", 1, "r1"), ("doublewrap", 2, "r1")):
            p = c.path(mode, "bossinj", side); R = load(p)
            cc = end(R, 1)["counters"][gate]
            lv = sorted(cc["rawDepth"])
            for k in lv: cc["rawDepth"][k] += delta // len(lv)   # P5e10：逐层同挪（单层档 +1／双层档每层 +1）
            cc["arrivals"] += delta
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
    """doublewrap 到站直方里塞一枚永不到站的层号。P5e10 起红点归属＝T（新腿"doublewrap 逐层枚数⇄teardown 到站"
    在文件里排在 PIN 之前）⇒ 本格 expect 随实测改钉 T；PIN 的 depthKeysDW 自此是**第二**证人（同形格
    cross_dw_depth_pin 摘掉 T 仍红在 PIN＝那枚字面钉的牙仍在）。"""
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
set_cell("pin_dw_depthkey",   "RED", _pin_dw_depth, "T", None)   # P5e10 --measure 实测：新腿 T 先红（旧钉 PIN 见段 234）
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

def pick(text):
    """取第一条能被 TAGRE 认出的红行 ⇒ (tag, 首行)；认不出⇒ (None, 末行)。"""
    for line in text.splitlines():
        mm = TAGRE.match(line.strip().removeprefix("Error: "))
        if mm: return mm.group(1), line.strip()
    return None, (text.strip().splitlines()[-1] if text.strip() else "")

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--measure", action="store_true")
    ap.add_argument("--out", default="/tmp/p5d2/p5d2_mutate.json")
    ap.add_argument("--only", default="", help="只跑这些格子（逗号分隔）——用于两路口径复测")
    ap.add_argument("--no-skip", action="store_true", help="忽略 skip ⇒ 验\"摘掉那条腿之前本格确实红\""); a = ap.parse_args()
    res = []
    only=[x for x in a.only.split(",") if x]
    for name, role, mut, expect, skip in CELLS:
        if only and name not in only: continue
        if a.no_skip: skip=None
        tmp = tempfile.mkdtemp(prefix="p5d2mv_")
        try:
            c = Ctx(tmp); prep(tmp)
            if mut: mut(c)
            rc, text = run_summarize(c, skip=skip)
            tag, msg = pick(text)
            actual = "GREEN" if rc == 0 else (tag or "OTHER")
            head = msg[:200]
            actualA = msgA = ""
            if role == "BLIND":
                # 半边 A＝什么都不摘：必须红在声明的那枚腿（半边 B＝上面那遍 skip，必须转绿）
                rcA, textA = run_summarize(c, skip=None)
                tagA, msgA = pick(textA)
                actualA = "GREEN" if rcA == 0 else (tagA or "OTHER")
            if a.measure:
                rec = {"cell": name, "role": role, "expect": expect, "skip": skip, "rc": rc,
                       "actual": actual, "head": head}
                if role == "BLIND":
                    rec["no_skip_actual"] = actualA; rec["no_skip_head"] = msgA[:200]
                res.append(rec)
                print("%-24s %-6s skip=%-5s rc=%d actual=%-6s%s %s" % (name, role, skip, rc, actual,
                      (" no-skip=%s" % actualA) if role == "BLIND" else "", head[:110]))
            else:
                if role == "BLIND":
                    # 两半都过才判 BLIND；半边 A 绿＝"盲区"其实无人抓（假交底）；
                    # 半边 A 红在别处＝声明的腿写错；半边 B 仍红＝本格已有第二证人，须改分类（不许留在 BLIND）
                    if actualA == expect and actual == "GREEN": verdict = "BLIND"
                    elif actualA == "GREEN": verdict = "BAD"
                    else: verdict = "WRONGGATE"
                    head = ("两路口径 A(不摘)=%s B(摘 %s)=%s | %s" % (actualA, skip, actual,
                            (msgA if actualA not in ("GREEN", expect) else msg)))[:300]
                else:
                    want_green = role in ("BASE", "GREEN")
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
                    "BLIND＝两路口径（什么都不摘必须红在声明腿 ∧ 摘掉该腿必须转绿），两半都在 --measure 里跑过；"
                    "第二证人对（cross_*）＝同一枚突变跑两遍，摘旧腿红在新腿 ∧ 摘新腿红在旧腿，两半都实测才算两枚独立证人",
            "inputs": {"r1": {m + "_" + b: sha(os.path.join(SRC1, "%s_%s.jsonl" % (m, b))) for m in MODES for b in BANDS},
                       "r2": {m + "_" + b: sha(os.path.join(SRC2, "%s_%s.jsonl" % (m, b))) for m in ("control", "teardown") for b in BANDS}},
            "summarizeSha": sha(os.path.join(W, "tools", "p5d2_summarize.js")),
            "instrumentSha": sha(os.path.join(W, "tools", "p5d2_boot_lifecycle.js")),
            "installerSha": sha(os.path.join(W, "tools", "gate_installer.js"))}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p5d2-mutate/v1", "meta": meta, "cells": res, "tally": tally}, f, ensure_ascii=False, indent=1)
    if not a.measure and (tally.get("BAD") or tally.get("WRONGGATE")): sys.exit(1)

main()
