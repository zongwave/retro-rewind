#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b162 判据电池：对 p162_pause.jsonl 做单点值突变，逐格重跑 summarize。
约定（p5c82 教训）：突变＝就地改值，不是追加行——追加只撞形状门，量不到判据本身。
每格声明期望：RED（必须红，且红在该判据）／GREEN（必须绿：正对照或已声明盲区）。
RED 却绿＝MISS（判据没牙）；GREEN 却红＝BAD（判据过宽，误伤不该管的字段）。
"""
import json, os, re, shutil, subprocess, sys, tempfile

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))          # workshop/
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p162_out/p162_pause.jsonl"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/p162_out/p162_mutate.json"
BAND = "pause"

def rows_load():
    with open(SRC, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]

def tail_of(rows):
    for r in rows:
        if r.get("t") == "tail":
            return r

# ---- 突变函数：每个只动一处值 ----
def m_rxe_plus1(rows):
    tail_of(rows)["rxe"] += 1; return "L1"

def m_tape_sha(rows):
    m = rows[0]; m["tapeSha"] = "0" * 64; return "J4"

def m_land_drop(rows):                      # 少一笔落点记录
    t = tail_of(rows); t["land"][0]["n"] -= 1; return "L2"

def m_land_mn(rows):                        # 落点上一帧改成 jmp
    t = tail_of(rows); t["land"][0]["jsrMn"] = "jmp"; return "L2"

def m_land_into_ram(rows):                  # F2 弹栈口径错⇒返回址落进 RAM
    t = tail_of(rows)
    e = sorted(t["land"], key=lambda x: -x["n"])[0]
    e["phys"] = "ram$07e2"; e["ret"] = "$07e2"; return "L2"

def m_pred_second(rows):                    # 唯一前驱多出一站
    t = tail_of(rows); t["pred"] = [["ph$1484e", t["rxe"] - 5], ["ph$146fa", 5]]; return "L3"

def m_bus_drop(rows):                       # bus 第二台仪器少一笔
    t = tail_of(rows); t["busTramp"] -= 1; return "L3"

def m_port_shift(rows):                     # 总和对得上、单端口⇄单地址错位
    t = tail_of(rows)
    for i, (k, v) in enumerate(t["port"]):
        if v > 1: a = i
    b = next(i for i, (k, v) in enumerate(t["port"]) if i != a)
    t["port"][a] = [t["port"][a][0], t["port"][a][1] - 1]
    t["port"][b] = [t["port"][b][0], t["port"][b][1] + 1]; return "L4"

def m_port_truncated(rows):                 # 截断（只留前 8 端口）＝形状对、和不对
    t = tail_of(rows); t["port"] = t["port"][:8]; return "L4"

def m_addr_outside_apu(rows):               # 写地址挪出 APU 窗口
    t = tail_of(rows)
    t["trampW"] = [["4020" if k == "400f" else k, v] for k, v in t["trampW"]]; return "L4"

def m_instent_fabricated(rows):             # 伪造安装入口（Σ 不动）
    t = tail_of(rows)
    t["instEnt"] = [{"caller": "ph$140ff", "n": e["n"], "ctx": e["ctx"]}
                    if e["caller"] == "ph$14059" else e for e in t["instEnt"]]; return "L5"

def m_instret_offset(rows):                 # 安装落点 != caller+3
    t = tail_of(rows); t["instRet"][0]["landLog"] = "$8067"; return "L5"

def m_tail_target_moved(rows):              # 外部站 target 抹掉⇒被当成内部入口
    t = tail_of(rows)
    for e in t["tailEnt"]:
        if e["ctx"] and e["ctx"][0].get("target") == "$8834":
            e["ctx"][0]["target"] = None; break
    return "L6"

def m_tail_ext_not_in_rom(rows):            # 外部入口键改成 ROM 里没有的站
    t = tail_of(rows)
    for e in t["tailEnt"]:
        if e["ctx"] and e["ctx"][0].get("target") == "$8834":
            e["prev"] = "ph$14fff"; break
    return "L6"

def m_up_drop(rows):                        # 上级帧少一笔
    t = tail_of(rows); t["up"][0]["n"] -= 1; return "L7"

# ---- 绿控：这些字段本批「只登记不判」，动了不该红 ----
def g_frames(rows):                         # ctx 里的帧号
    t = tail_of(rows)
    for e in t["tailEnt"]:
        for c in e["ctx"]: c["f"] += 7
    return ""

def g_trampv(rows):                         # 写值直方（语义归属另批）
    t = tail_of(rows)
    t["trampV"] = [[k, v + 1] for k, v in t["trampV"]]; return ""

def g_instup(rows):                         # 安装例程的上一帧（解码垃圾）
    t = tail_of(rows)
    t["instUp"] = []; return ""

def g_append_rows(rows):                    # 已声明盲区：追加行不是值突变
    rows.append({"t": "note", "note": "appended"}); return ""

CELLS = [
    ("R1",  "RED",    m_rxe_plus1,          "rxe +1（换带/换机器/喂错输入的替身）"),
    ("R2",  "RED",    m_tape_sha,           "meta.tapeSha 换成假 sha"),
    ("R3",  "RED",    m_land_drop,          "落点少记一笔（Σland<rxe）"),
    ("R4",  "RED",    m_land_mn,            "落点上一帧不是 jsr"),
    ("R5",  "RED",    m_land_into_ram,      "F2 口径错：返回址落进 RAM"),
    ("R6",  "RED",    m_pred_second,        "唯一前驱多出一站"),
    ("R7",  "RED",    m_bus_drop,           "bus 侧笔数少一笔"),
    ("R8",  "RED",    m_port_shift,         "端口⇄总线单格错位（和不变）"),
    ("R9",  "RED",    m_port_truncated,     "端口直方截断（形状对、和不对）"),
    ("R10", "RED",    m_addr_outside_apu,   "写地址挪出 $4000..$400f"),
    ("R11", "RED",    m_instent_fabricated, "伪造安装入口 ph$140ff"),
    ("R12", "RED",    m_instret_offset,     "安装落点 != caller+3"),
    ("R13", "RED",    m_tail_target_moved,  "外部站 target 抹掉⇒冒充内部入口"),
    ("R14", "RED",    m_tail_ext_not_in_rom,"外部入口键不在 ROM 命中集"),
    ("R15", "RED",    m_up_drop,            "上级帧少一笔（Σup<rxe）"),
    ("G1",  "GREEN",  g_frames,             "正对照：只改 ctx 帧号"),
    ("G2",  "GREEN",  g_trampv,             "正对照：只改 trampV 写值直方"),
    ("G3",  "GREEN",  g_instup,             "正对照：清空 instUp（只登记项）"),
    ("B1",  "GREEN",  g_append_rows,        "已声明盲区：追加行不该被判据逮住"),
]

def run_cell(tmp, mutate):
    rows = rows_load()
    tag = mutate(rows)
    d = tempfile.mkdtemp(dir=tmp)
    with open(os.path.join(d, "p162_%s.jsonl" % BAND), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    p = subprocess.run(["node", "tools/p162_summarize.js", "--in", d,
                        "--out", os.path.join(d, "sum"), "--bands", BAND],
                       cwd=W, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    msg = (p.stdout + p.stderr).strip().replace("\n", " | ")
    err = re.search(r"^(J4|L[1-7])\b", msg) or re.search(r"\b(J4|L[1-7])\b", msg)
    # 红在哪条腿＝报错前缀；前缀取不到＝rc!=0 但说不出判据名，按 WRONGGATE 记
    # 绿格的 stdout 里有 "GATES ... L1=..." 一行，不能从中取判据名（会误记成 L1）
    got = (err.group(1) if err else "?") if p.returncode != 0 else ""
    return p.returncode, got, tag, msg[:220]

def main():
    base_rc, base_tag, base_msg = None, "", ""
    out, tmp = [], tempfile.mkdtemp()
    # BASE：不改任何东西
    rc, tag, want, msg = run_cell(tmp, lambda r: "")
    base = {"rc": rc, "gate": tag, "msg": msg}
    verdict = "GREEN" if rc == 0 else "BAD"
    out.append({"cell": "BASE", "expect": "GREEN", "verdict": verdict,
                "rc": rc, "gate": tag, "note": "不突变", "msg": msg})
    print("BASE expect=GREEN -> %s rc=%d %s" % (verdict, rc, msg[:90]))
    for cid, exp, fn, note in CELLS:
        rc, tag, want, msg = run_cell(tmp, fn)
        fired = rc != 0
        if exp == "RED":
            # 只有红在该判据上才算逮住；红在别的腿上＝WRONGGATE（说明两腿耦合）
            v = "MISS" if not fired else ("CAUGHT" if tag == want else "WRONGGATE")
        else:
            v = "GREEN" if not fired else "BAD"
        out.append({"cell": cid, "expect": exp, "want": want, "verdict": v, "rc": rc,
                    "gate": tag, "note": note, "msg": msg})
        print("%-4s expect=%-5s want=%-3s -> %-9s gate=%-3s %s"
              % (cid, exp, want or "-", v, tag, note))
    tally = {}
    for o in out: tally[o["verdict"]] = tally.get(o["verdict"], 0) + 1
    tally.setdefault("CAUGHT", 0); tally.setdefault("MISS", 0); tally.setdefault("WRONGGATE", 0)
    print("TALLY", json.dumps(tally, ensure_ascii=False))
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump({"schema": "dd2-p5b162-mut/v1", "band": BAND, "src": SRC,
                   "base": base, "cells": out, "tally": tally}, f,
                  ensure_ascii=False, indent=1)
    print("WROTE", OUT)
    bad = (tally.get("MISS", 0) + tally.get("BAD", 0) + tally.get("WRONGGATE", 0)
           + (0 if base["rc"] == 0 else 1))
    sys.exit(1 if bad else 0)

main()
