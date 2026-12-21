#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b164 判据电池：对 p164_pause.jsonl 做单点值突变，逐格重跑 p164_summarize。
口径（p5c82/p163 教训）：突变＝就地改值，不是追加行；RED 必须红且红在声明的判据
（红在别的判据＝WRONGGATE＝两腿耦合）；GREEN 却红＝BAD（判据过宽）。"""
import json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))          # workshop/
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p163_out/p164_pause.jsonl"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/p163_out/p164_mutate.json"
BAND = "pause"
BOOT = "ph$1fd7d"; S01 = "ph$14164"; CLR = "ph$1471d"

def rows_load():
    with open(SRC, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]
def tail_of(rows):
    for r in rows:
        if r.get("t") == "tail": return r
def prod(rows, station):
    for e in tail_of(rows)["producer"]:
        if e["station"] == station: return e
    raise KeyError(station)

# ---- RED：每格只动一处，声明目标判据 ----
def m_tape_sha(rows):
    rows[0]["tapeSha"] = "0" * 64; return "J4"
def m_producer_sha(rows):
    rows[0]["producerSha"] = "0" * 64; return "J4"
def m_frames(rows):
    tail_of(rows)["frames"] += 1; return "J4"
def m_boots(rows):
    tail_of(rows)["boots"] += 1; return "J4"
def m_station_fake(rows):
    prod(rows, CLR)["station"] = "ram$07e0"; return "W1"     # 站点名解析不出 ph
def m_station_nostore(rows):
    prod(rows, BOOT)["station"] = "ph$1483e"; return "W1"    # 回推 6 字节内无存储类（lda/bne 区）
def m_cell_outside(rows):
    e = prod(rows, S01); v = e["cells"].pop("0734"); e["cells"]["0930"] = v; return "W1"  # sta $0730,x 够不到 $0930
def m_mirror_bad(rows):
    tail_of(rows)["mirrorBad"] = 1; return "W2"
def m_mirror_sum(rows):
    tail_of(rows)["mirrorOk"] -= 1; return "W2"
def m_n_drop(rows):
    prod(rows, S01)["n"] -= 1; return "W3"
def m_wmain_drop(rows):
    tail_of(rows)["writesMain"] -= 1; return "W3"
def m_nmain_drop(rows):
    prod(rows, S01)["nMain"] -= 1; return "W3"
def m_val_out_of_domain(rows):
    for k, vs in tail_of(rows)["cellv"]:
        if k == "0734": vs["ff"] = 1; return "W4"
    raise KeyError("0734")
def m_readv_nonzero(rows):
    t = tail_of(rows)
    for i, e in enumerate(t["readv"]):
        if e[0] == "x=02,v=01" and e[1] > 1:
            e[1] -= 1
            for g in t["readv"]:
                if g[0] == "x=02,v=00": g[1] += 1; break
            return "W5"
    raise KeyError("x=02,v=01")
def m_readv_shift(rows):
    t = tail_of(rows)
    for e in t["readv"]:
        if e[0] == "x=00,v=00" and e[1] > 1:
            e[1] -= 1
            for g in t["readv"]:
                if g[0] == "x=01,v=00": g[1] += 1; break
            return "W5"
    raise KeyError("x=00,v=00")
def m_readv_drop(rows):
    t = tail_of(rows)
    for i, e in enumerate(t["readv"]):
        if e[0] == "x=03,v=00" and e[1] > 1:
            t["readv"].pop(i); return "W5"
    raise KeyError("x=03,v=00")

# ---- GREEN：只登记字段与已声明盲区，动了不该红 ----
def g_ctx_frames(rows):
    for e in tail_of(rows)["producer"]:
        for c in e["ctx"]: c["f"] += 7
    return ""
def g_xs(rows):
    for e in tail_of(rows)["producer"]:
        e["xs"] = {k: v + 3 for k, v in e["xs"].items()}
    return ""
def g_vals(rows):
    for e in tail_of(rows)["producer"]:
        e["vals"] = {k: v + 1 for k, v in e["vals"].items()}
    return ""
def g_append(rows):
    rows.append({"t": "note", "note": "appended"}); return ""

CELLS = [
    ("R1",  "RED", m_tape_sha,        "meta.tapeSha 换假 sha"),
    ("R2",  "RED", m_producer_sha,    "meta.producerSha 换假 sha（仪器换件即红）"),
    ("R3",  "RED", m_frames,          "tail.frames +1（⇄meta.frames 失配）"),
    ("R4",  "RED", m_boots,           "tail.boots +1（≠resets+1）"),
    ("R5",  "RED", m_station_fake,    "站点换名 ram$07e0（解析不出 ph）"),
    ("R6",  "RED", m_station_nostore, "boot 站点挪到 ph$1483e（前 6 字节无存储类指令）"),
    ("R7",  "RED", m_cell_outside,    "sta $0730,x 的 cell 挪到 $0930（base+$FF 窗外）"),
    ("R8",  "RED", m_mirror_bad,      "mirrorBad=1（读到的≠最后写入）"),
    ("R9",  "RED", m_mirror_sum,      "mirrorOk −1（镜像和⇄gateReads 破）"),
    ("R10", "RED", m_n_drop,          "站点 n −1（Σn⇄writesMain+nb 破）"),
    ("R11", "RED", m_wmain_drop,      "writesMain −1（⇄ΣnMain 破）"),
    ("R12", "RED", m_nmain_drop,      "站点 nMain −1（⇄该站主窗 cells 和破）"),
    ("R13", "RED", m_val_out_of_domain, "主窗 0734 添写入值 $ff（值域 {00,01,81} 破）"),
    ("R14", "RED", m_readv_nonzero,   "非零读数挪成零（⇄p163 early 破，总数不动）"),
    ("R15", "RED", m_readv_shift,     "零读数在 x 间挪格（Σ与非零都不动，逐格分布⇄p163 破）"),
    ("R16", "RED", m_readv_drop,      "readv 删一条（Σreadv⇄p163 x<4 入口破）"),
    ("G1",  "GREEN", g_ctx_frames,    "正对照：只改 ctx 帧号（只登记）"),
    ("G2",  "GREEN", g_xs,            "正对照：只改 xs 直方（只登记）"),
    ("G3",  "GREEN", g_vals,          "正对照：只改 producer.vals（只登记）"),
    ("B1",  "GREEN", g_append,        "已声明盲区：追加行不该被判据逮住"),
]

def run_cell(tmp, mutate):
    rows = rows_load()
    tag = mutate(rows) if mutate else None
    d = tempfile.mkdtemp(dir=tmp)
    with open(os.path.join(d, "p164_%s.jsonl" % BAND), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    p = subprocess.run(["node", "tools/p164_summarize.js", "--in", d,
                        "--out", os.path.join(d, "sum"), "--bands", BAND],
                       cwd=W, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    msg = (p.stdout + p.stderr).strip().replace("\n", " | ")
    err = re.search(r"^(J4|W[1-5])\b", msg) or re.search(r"\b(J4|W[1-5])\b", msg)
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
    cells.append({"cell": "BASE", "expect": "GREEN", "verdict": base, "gate": got, "note": "不突变：全绿才继续"})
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
    doc = {"schema": "dd2-p5b164-battery/v1", "band": BAND, "source": os.path.basename(SRC),
           "cells": cells, "tally": tally}
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print("TALLY", tally, "->", OUT)
    return 0 if tally.get("MISS", 0) == 0 and tally.get("BAD", 0) == 0 and tally.get("WRONGGATE", 0) == 0 else 1

sys.exit(main())
