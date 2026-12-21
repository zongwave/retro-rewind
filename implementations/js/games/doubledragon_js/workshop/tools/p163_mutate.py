#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b163 判据电池：对 p163_pause.jsonl 做单点值突变，逐格重跑 p163_summarize。
口径（p5c82/p162 教训）：突变＝就地改值，不是追加行；RED 必须红且红在声明的判据
（红在别的判据＝WRONGGATE＝两腿耦合）；GREEN 却红＝BAD（判据过宽）。"""
import json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))          # workshop/
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p163_out/p163_pause.jsonl"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/p163_out/p163_mutate.json"
BAND = "pause"
BLOCK = "ph$14837"; BOOT = "ph$1fd7d"

def rows_load():
    with open(SRC, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]
def tail_of(rows):
    for r in rows:
        if r.get("t") == "tail": return r

# ---- RED：每格只动一处，声明目标判据 ----
def m_tape_sha(rows):
    rows[0]["tapeSha"] = "0" * 64; return "J4"
def m_bytecheck(rows):
    for bc in rows[0]["block"]["bytecheck"]:
        if bc["ph"] == "ph$1483e": bc["bytes"] = "d0 12"; return "J4"   # bne 偏移改动
    return "J4"
def m_frames(rows):
    t = tail_of(rows); t["frames"] += 1; return "J4"
def m_entries(rows):
    tail_of(rows)["entries"] += 1; return "E1"
def m_path_drop(rows):
    t = tail_of(rows); t["path"][0][1] -= 1; return "E1"
def m_pathmismatch(rows):
    tail_of(rows)["pathMismatch"] = 1; return "E2"
def m_gatezero_early(rows):
    tail_of(rows)["gateZeroButEarly"] = 1; return "E2"
def m_orphan(rows):
    tail_of(rows)["orphans"] = 1; return "E2"
def m_pending_end(rows):
    tail_of(rows)["pendingAtEnd"] = 1; return "E2"
def m_xge4_early(rows):
    tail_of(rows)["xGe4Early"] = 1; return "E2"
def m_tramp_drop(rows):
    tail_of(rows)["trampExec"] -= 1; return "E3"
def m_swap_kind(rows):
    # 整批把 337 笔 $8834/early 挪成 output：划分恒等与直方总和都不动，只有回归钉能逮
    t = tail_of(rows); n = None
    for e in t["path"]:
        if e[0] == "$8834/early": n = e[1]; e[0] = "$8834/output"; break
    t["early"] -= n; t["output"] += n; return "E3"
def m_blockwr_drop(rows):
    for e in tail_of(rows)["producer"]:
        if e["station"] == BLOCK: e["n"] -= 1; return "E4"
    return "E4"
def m_stain_drop(rows):
    tail_of(rows)["staInWindow"] -= 1; return "E4"
def m_cell_outside(rows):
    for e in tail_of(rows)["producer"]:
        if e["station"] == BLOCK:
            v = e["cells"].pop("07ce"); e["cells"]["07ff"] = v; return "E4"
    return "E4"
def m_boot_cells(rows):
    for e in tail_of(rows)["producer"]:
        if e["station"] == BOOT: e["cells"].pop("07de"); return "E4"
    return "E4"
def m_station_fake(rows):
    for e in tail_of(rows)["producer"]:
        if e["station"] == "ph$14428": e["station"] = "ram$07e0"; return "E4"
    return "E4"
def m_port_drop(rows):
    for e in tail_of(rows)["port"]:
        if e[1] > 1: e[1] -= 1; break
    return "E5"
def m_outval_drop(rows):
    for e in tail_of(rows)["outval"]:
        if e[1] > 1: e[1] -= 1; break
    return "E5"

# ---- GREEN：只登记字段与已声明盲区，动了不该红 ----
def g_ctx_frames(rows):
    for e in tail_of(rows)["entry"]:
        for c in e["ctx"]: c["f"] += 7
    return ""
def g_prod_vals(rows):
    for e in tail_of(rows)["producer"]:
        e["vals"] = {k: v + 1 for k, v in e["vals"].items()}
    return ""
def g_ya(rows):
    t = tail_of(rows); t["ya"] = [[k, v + 3] for k, v in t["ya"]]
    return ""
def g_append(rows):
    rows.append({"t": "note", "note": "appended"}); return ""

CELLS = [
    ("R1",  "RED", m_tape_sha,      "meta.tapeSha 换假 sha"),
    ("R2",  "RED", m_bytecheck,     "块体字节自检：bne 偏移 d0 11→d0 12"),
    ("R3",  "RED", m_frames,        "tail.frames +1（帧数⇄meta 失配）"),
    ("R4",  "RED", m_entries,       "entries +1（划分恒等破）"),
    ("R5",  "RED", m_path_drop,     "path 直方少一笔（Σpath<entries）"),
    ("R6",  "RED", m_pathmismatch,  "逐笔路径预测违例改 1"),
    ("R7",  "RED", m_gatezero_early,"闸门为零却早返改 1（预测律反例）"),
    ("R8",  "RED", m_orphan,        "孤儿出口改 1（出口无进入）"),
    ("R9",  "RED", m_pending_end,   "收尾悬挂改 1（进入未闭合）"),
    ("R10", "RED", m_xge4_early,    "X≥4 却早返改 1（支路律反例）"),
    ("R11", "RED", m_tramp_drop,    "蹦床独立计数 −1（output==trampExec 破）"),
    ("R12", "RED", m_swap_kind,     "337 笔 early↔output 互换：E1 全绿，E3 回归钉必须独自逮住"),
    ("R13", "RED", m_blockwr_drop,  "块体 STA 站笔数 −1（⇄staInWindow 失配）"),
    ("R14", "RED", m_stain_drop,    "staInWindow −1（in+out==entries 破）"),
    ("R15", "RED", m_cell_outside,  "块体 cell 挪出 $07CE..$07DE 窗外"),
    ("R16", "RED", m_boot_cells,    "boot 站 17 格减成 16 格"),
    ("R17", "RED", m_station_fake,  "写手站名换成回推不到 ROM 起始的 ram$07e0"),
    ("R18", "RED", m_port_drop,     "端口直方少一笔（Σport<output）"),
    ("R19", "RED", m_outval_drop,   "写值直方少一笔（Σoutval<output）"),
    ("G1",  "GREEN", g_ctx_frames,  "正对照：只改 ctx 帧号"),
    ("G2",  "GREEN", g_prod_vals,   "正对照：只改 producer.vals 值直方（只登记）"),
    ("G3",  "GREEN", g_ya,          "正对照：只改 ya 直方（判定用的是 staInWindow 计数器）"),
    ("B1",  "GREEN", g_append,      "已声明盲区：追加行不该被判据逮住"),
]

def run_cell(tmp, mutate):
    rows = rows_load()
    tag = mutate(rows) if mutate else None
    d = tempfile.mkdtemp(dir=tmp)
    with open(os.path.join(d, "p163_%s.jsonl" % BAND), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    p = subprocess.run(["node", "tools/p163_summarize.js", "--in", d,
                        "--out", os.path.join(d, "sum"), "--bands", BAND],
                       cwd=W, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    msg = (p.stdout + p.stderr).strip().replace("\n", " | ")
    err = re.search(r"^(J4|E[1-5])\b", msg) or re.search(r"\b(J4|E[1-5])\b", msg)
    got = err.group(1) if err else None
    return p.returncode, got, tag, msg

def verdict(expect, rc, got, want):
    if expect == "RED":
        if rc == 0: return "MISS"
        if want and got != want: return "WRONGGATE"
        return "CAUGHT"
    return "GREEN" if rc == 0 else "BAD"

def main():
    tmp = tempfile.mkdtemp()
    cells, tally = [], {}
    rc, got, _, msg = run_cell(tmp, None)
    base = "GREEN" if rc == 0 else "BAD"
    cells.append({"cell": "BASE", "expect": "GREEN", "verdict": base, "gate": got, "note": "不突变"[:0] or "不突变：全绿才继续"})
    tally[base] = tally.get(base, 0) + 1
    if base != "GREEN":
        print("BASE 红，先修基准：" + msg[:400]); print(json.dumps({"tally": tally})); return 1
    for cid, expect, fn, note in CELLS:
        rc, got, want, msg = run_cell(tmp, fn)
        v = verdict(expect, rc, got, want)
        tally[v] = tally.get(v, 0) + 1
        cells.append({"cell": cid, "expect": expect, "want": want or None, "verdict": v,
                      "gate": got, "note": note, "msg": msg[:240] if v in ("MISS", "WRONGGATE", "BAD") else None})
        print("%-4s %-5s want=%-4s got=%-4s %s  %s" % (cid, expect, want or "-", got or "-", v, note))
    shutil.rmtree(tmp, ignore_errors=True)
    doc = {"schema": "dd2-p5b163-battery/v1", "band": BAND, "source": os.path.basename(SRC),
           "cells": cells, "tally": tally}
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print("TALLY", tally, "->", OUT)
    return 0 if tally.get("MISS", 0) == 0 and tally.get("BAD", 0) == 0 and tally.get("WRONGGATE", 0) == 0 else 1

sys.exit(main())
