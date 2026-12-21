#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b165 判据电池：对 p165_pause.jsonl 做单点值突变，逐格重跑 p165_summarize。
口径（p5c82/p163/p164 教训）：突变＝就地改值，不是追加行；RED 必须红且红在声明的判据
（红在别的判据＝WRONGGATE＝两腿耦合）；GREEN 却红＝BAD（判据过宽）。
每次写 jsonl 都盖递增时间戳（cargo 式 mtime 坑的 node 版防线）。"""
import json, os, re, shutil, subprocess, sys, tempfile, time

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))          # workshop/
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p163_out/p165_pause.jsonl"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/p163_out/p165_mutate.json"
BAND = "pause"; SET = "ph$14164"; LWR = "ph$146d8"; RAIS = "ph$1471d"; INIT = "ph$14183"; BOOT = "ph$1fd7d"

def rows_load():
    with open(SRC, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]
def tail_of(rows):
    for r in rows:
        if r.get("t") == "tail": return r
def find_ev(rows, site, pred=lambda k: True):
    for e in tail_of(rows)["events"]:
        if e["k"].startswith(site + "|") and pred(e["k"]): return e
    raise KeyError(site)
def setk(rows, e, newk): rows_tail = tail_of(rows); rows_tail["events"][rows_tail["events"].index(e)]["k"] = newk

# ---- RED ----
def m_tape_sha(rows):    rows[0]["tapeSha"] = "0"*64; return "J4"
def m_producer_sha(rows):rows[0]["producerSha"] = "0"*64; return "J4"
def m_frames(rows):      tail_of(rows)["frames"] += 1; return "J4"
def m_boots(rows):       tail_of(rows)["boots"] += 1; return "J4"
def m_band_label(rows):  tail_of(rows)["band"] = "pauseX"; return "J4"   # meta.band 不动
def m_d_to1(rows):
    e = find_ev(rows, SET, lambda k: "|d=-|" in k)
    e["k"] = e["k"].replace("|d=-|", "|d=1|", 1); return "U1"            # f1 复算不落块内
def m_d_todash(rows):
    e = find_ev(rows, LWR, lambda k: "|d=1|" in k)
    e["k"] = e["k"].replace("|d=1|", "|d=-|", 1); return "U1"            # f1 明明落块内
def m_bytes(rows):
    e = find_ev(rows, LWR, lambda k: "20 d0 86" in k)
    e["k"] = e["k"].replace("20 d0 86", "20 d0 87", 1); return "U1"      # 字节≠ROM 图像
def m_target(rows):
    e = find_ev(rows, LWR, lambda k: "→86d0|" in k)
    e["k"] = e["k"].replace("→86d0|", "→86df|", 1); return "U1"          # landing 复算出块
def m_raise_pv(rows):
    e = find_ev(rows, RAIS, lambda k: True)
    m = re.search(r"pv=([0-9a-f]{2})→([0-9a-f]{2})", e["k"])
    e["k"] = e["k"].replace(m.group(0), "pv=%s→%s" % (m.group(2), m.group(2)), 1); return "U2"  # prev==val
def m_lawbadn(rows):     tail_of(rows)["lawBadN"] = 1; return "U2"
def m_lawbadlist(rows):
    tail_of(rows)["lawBad"].append({"f": 1, "b": 1, "st": SET, "cell": "0734", "prev": "01", "val": "01"}); return "U2"
def m_n_drop(rows):
    e = find_ev(rows, LWR, lambda k: e_ok(k)); 
    e["n"] -= 1; return "U3"
def e_ok(k): return True
def m_x_init(rows):
    e = find_ev(rows, INIT, lambda k: "|X=15|" in k)
    e["k"] = e["k"].replace("|X=15|", "|X=16|", 1); return "U3"          # X 直方⇄p164 破
def m_x_boot(rows):
    e = find_ev(rows, BOOT, lambda k: "|X=fa|" in k)
    e["k"] = e["k"].replace("|X=fa|", "|X=fb|", 1); return "U3"

# ---- GREEN / 声明盲区 ----
def g_ctx(rows):
    for e in tail_of(rows)["events"]:
        for c in e["ctx"]: c["f"] += 3
    return ""
def g_bandlabel(rows):
    rows[0]["band"] = "pz"; tail_of(rows)["band"] = "pz"; return ""
def b_append(rows): rows.append({"t": "note", "note": "appended"}); return ""
def b_evs(rows): tail_of(rows)["evs"] += 1; return ""                    # evs 是仪器自报计数，summarize 不核 Σn==evs

CELLS = [
    ("R1",  "RED", m_tape_sha,      "meta.tapeSha 换假 sha"),
    ("R2",  "RED", m_producer_sha,  "meta.producerSha 换假 sha（仪器换件即红）"),
    ("R3",  "RED", m_frames,        "tail.frames +1（⇄meta.frames 失配）"),
    ("R4",  "RED", m_boots,         "tail.boots +1（≠resets+1）"),
    ("R5",  "RED", m_band_label,    "tail.band 改名（≠meta.band）"),
    ("R6",  "RED", m_d_to1,         "set 站无 jsr 帧事件谎称 d=1（f1 复算不落块内）"),
    ("R7",  "RED", m_d_todash,      "lower 站块内 jsr 谎称 d=-（f1 复算明明落块内）"),
    ("R8",  "RED", m_bytes,         "f1 字节 20 d0 86→20 d0 87（≠ROM 图像）"),
    ("R9",  "RED", m_target,        "f1 目标 86d0→86df（landing 复算出块）"),
    ("R10", "RED", m_raise_pv,      "raise 站 prev 改成与 val 同值（位升律违例）"),
    ("R11", "RED", m_lawbadn,       "lawBadN=1"),
    ("R12", "RED", m_lawbadlist,    "lawBad 添一条（非空即红）"),
    ("R13", "RED", m_n_drop,        "lower 站某事件 n−1（站和⇄p164 nMain 破）"),
    ("R14", "RED", m_x_init,        "initfill X=15 挪成 16（X 直方⇄p164 破）"),
    ("R15", "RED", m_x_boot,        "bootfill X=fa 挪成 fb（X 直方缺格）"),
    ("G1",  "GREEN", g_ctx,         "正对照：只改 ctx 帧号（不承重）"),
    ("G2",  "GREEN", g_bandlabel,   "正对照：meta+tail 带标签一起改名（一致性判据不误伤）"),
    ("B1",  "GREEN", b_append,      "已声明盲区：追加行不该被判据逮住"),
    ("B2",  "GREEN", b_evs,         "已声明盲区：tail.evs 是仪器自报计数，summarize 不核 Σn==evs"),
]

def run_cell(tmp, mutate):
    rows = rows_load()
    tag = mutate(rows) if mutate else None
    d = tempfile.mkdtemp(dir=tmp)
    fp = os.path.join(d, "p165_%s.jsonl" % BAND)
    with open(fp, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    ts = time.time() + 3600; os.utime(fp, (ts, ts))     # 递增时间戳防陈旧缓存
    p = subprocess.run(["node", "tools/p165_summarize.js", "--in", d,
                        "--out", os.path.join(d, "sum"), "--bands", BAND],
                       cwd=W, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    msg = (p.stdout + p.stderr).strip().replace("\n", " | ")
    err = re.search(r"^(J4|U[1-4])\b", msg) or re.search(r"\b(J4|U[1-4])\b", msg)
    got = err.group(1) if err else None
    return p.returncode, got, tag, msg

def verdict(expect, rc, got, want):
    if expect == "RED":
        if rc == 0: return "MISS"
        if want and got != want: return "WRONGGATE"
        return "CAUGHT"
    return "GREEN" if rc == 0 else "BAD"

def main():
    cells = []; tally = {}
    with tempfile.TemporaryDirectory() as tmp:
        rc, got, tag, msg = run_cell(tmp, None)
        cells.append({"cell": "BASE", "expect": "GREEN", "verdict": "GREEN" if rc == 0 else "BAD", "note": msg[:160]})
        tally["BASE"] = 1
        for name, expect, fn, note in CELLS:
            rc, got, tag, msg = run_cell(tmp, fn)
            v = verdict(expect, rc, got, tag)
            cells.append({"cell": name, "expect": expect, "want": tag, "verdict": v, "gate": got, "note": note})
            tally[v] = tally.get(v, 0) + 1
            print("%s %s→%s want=%s got=%s %s" % (name, expect, v, tag, got, note))
    doc = {"schema": "dd2-p5b165-battery/v1", "src": os.path.basename(SRC), "band": BAND,
           "tally": tally, "cells": cells}
    with open(OUT, "w", encoding="utf-8") as f: json.dump(doc, f, ensure_ascii=False, indent=1)
    print("TALLY", tally, "WROTE", OUT)
    if tally.get("MISS") or tally.get("WRONGGATE") or tally.get("BAD"): sys.exit(1)

if __name__ == "__main__": main()
