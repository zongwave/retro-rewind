#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b166 判据电池：对 p166_pause.jsonl 做单点值突变，逐格重跑 p166_summarize。
纪律同 p165/p5c82：就地改值非追加行；RED 须红在声明判据（否则 WRONGGATE）；GREEN 红＝BAD；
每写盖递增时间戳。判据前缀 ^(J4|V[0-7])。"""
import json, os, re, shutil, subprocess, sys, tempfile, time

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p163_out/p166_pause.jsonl"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/p163_out/p166_mutate.json"
BAND = "pause"; CLR = "ph$1450d"; SET = "ph$14164"

def rows_load():
    with open(SRC, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]
def tail_of(rows):
    for r in rows:
        if r.get("t") == "tail": return r
def find_ev(rows, site, pred=lambda k: True):
    for e in tail_of(rows)["events"]:
        if e["k"].startswith(site + "|") and pred(e["k"]): return e
    raise KeyError(site + " 无事件")

# ---- RED ----
def m_tape_sha(rows):    rows[0]["tapeSha"] = "0"*64; return "J4"
def m_producer_sha(rows):rows[0]["producerSha"] = "0"*64; return "J4"
def m_frames(rows):      tail_of(rows)["frames"] += 1; return "J4"
def m_boots(rows):       tail_of(rows)["boots"] += 1; return "J4"
def m_band_label(rows):  tail_of(rows)["band"] = "pauseX"; return "J4"
def m_depmiss_site(rows):
    for r in rows:
        if r.get("t") == "depmiss": r["site"] = "ph$0734"; return "J4"
    raise RuntimeError("pause 带无 depmiss 行，本格失效＝需换带或作废")
def m_g503(rows):        tail_of(rows)["gates"]["g503"] += 1; return "V1"
def m_d19(rows):         tail_of(rows)["d317"]["19"] += 1; return "V2"
def shift_fr(rows, site, old_f, new_f):
    # 事件键与 perSite 预聚合同步挪移＝V0 自洽不逮，逼 V4 逐带钉自己逮
    e = find_ev(rows, site, lambda k: ("|fr=" + old_f) in k)
    e["k"] = e["k"].replace("|fr=" + old_f, "|fr=" + new_f, 1)
    ps = tail_of(rows)["perSite"][site]["fr"]
    ps[new_f] = ps.get(new_f, 0) + e["n"]; ps[old_f] -= e["n"]
    if ps[old_f] == 0: del ps[old_f]
def m_fr_clear(rows):
    shift_fr(rows, CLR, "ph$14232", "ph$14233"); return "V4"
def m_fr_set(rows):
    shift_fr(rows, SET, "ph$1fc2c", "ph$1fc2d"); return "V4"
def m_depcnt_clr(rows):  tail_of(rows)["depCnt"][CLR]["g503"] -= 1; return "V5"
def m_depcnt_set(rows):  tail_of(rows)["depCnt"][SET]["g116"] += 1; return "V5"
def m_depmiss_cnt(rows): tail_of(rows)["depMiss"] = {SET: 0}; return "V5"   # 修仪器后 pause 真值=1 行=1，置 1＝no-op
def m_g317(rows):        tail_of(rows)["gates"]["g317"] += 1; return "V6"
def m_g263(rows):        tail_of(rows)["gates"]["g263"] += 1; return "V6"
def m_d317_other(rows):  tail_of(rows)["d317"]["1"] = tail_of(rows)["d317"].get("1", 0) + 1; return "V6"
def m_x_set(rows):
    e = find_ev(rows, SET, lambda k: "|X=07|" in k)
    e["k"] = e["k"].replace("|X=07|", "|X=08|", 1); return "V7"
def m_n_drop(rows):
    e = find_ev(rows, CLR, lambda k: True); e["n"] -= 1; return "V0"
def m_evs(rows):         tail_of(rows)["evs"] += 1; return "V0"

# ---- GREEN / 正对照 / 声明盲区 ----
def g_ctx(rows):
    for e in tail_of(rows)["events"]:
        for c in e["ctx"]: c["f"] += 3
    return ""
def g_bandlabel(rows):
    rows[0]["band"] = "pz"; tail_of(rows)["band"] = "pz"; return ""
def g_par(rows):
    e = find_ev(rows, SET, lambda k: "|par=0|" in k)
    e["k"] = e["k"].replace("|par=0|", "|par=1|", 1); return ""        # par 只登记
def g_gnmi(rows):        tail_of(rows)["gates"]["gnmi"] += 7; return ""  # gnmi 只登记
def b_append(rows): rows.append({"t": "note", "note": "appended"}); return ""
def b_g245_pair(rows):
    tail_of(rows)["gates"]["g245"] += 1; tail_of(rows)["gates"]["g263"] += 1; return ""  # 等式判据对同涨不敏感
def b_chain_together(rows):
    t = tail_of(rows); t["d317"]["1"] = t["d317"].get("1", 0) + 1
    t["gates"]["g317"] += 1; t["gates"]["g26d"] += 1; return ""  # 链路同涨＝V6 盲区（19 格之外无对家）
def b_dep_shift(rows):
    t = tail_of(rows); t["depCnt"][SET]["g116"] -= 1
    t["depMiss"] = dict(t.get("depMiss") or {}); t["depMiss"][SET] = (t["depMiss"].get(SET, 0)) + 1
    rows.append({"t": "depmiss", "site": SET, "f": 1, "b": 1})     # 行数与计数同动＝V5 等价挪移盲区
    return ""

CELLS = [
 ("R1","RED",m_tape_sha,"meta.tapeSha 假 sha"),
 ("R2","RED",m_producer_sha,"meta.producerSha 假 sha"),
 ("R3","RED",m_frames,"tail.frames+1 ≠ meta.frames"),
 ("R4","RED",m_boots,"tail.boots+1 ≠ resets+1"),
 ("R5","RED",m_band_label,"tail.band 改名 ≠ meta.band"),
 ("R6","RED",m_depmiss_site,"depmiss 行站点越白名单"),
 ("R7","RED",m_g503,"gates.g503+1（V1 ⇄p164 破）"),
 ("R8","RED",m_d19,"d317[19]+1（V2 ⇄p165 破）"),
 ("R9","RED",m_fr_clear,"clear 事件 fr 挪 ph$14233＋预聚合同步（V0 不逮，V4 逐带钉逮）"),
 ("R10","RED",m_fr_set,"set 事件 fr 挪格＋预聚合同步（V0 不逮，V4 逐带钉逮）"),
 ("R11","RED",m_depcnt_clr,"depCnt clear.g503−1（V5 全量在途破）"),
 ("R12","RED",m_depcnt_set,"depCnt set.g116+1（V5 余额式破）"),
 ("R13","RED",m_depmiss_cnt,"depMiss 计数置 0 而行数=1（V5 互核破）"),
 ("R14","RED",m_g317,"g317+1（V6 g26d==g317 破）"),
 ("R15","RED",m_g263,"g263+1（V6 g245==g263 破）"),
 ("R16","RED",m_d317_other,"d317[1]+1（V6 Σd317==g317 破＝19 格之外有牙）"),
 ("R17","RED",m_x_set,"set X=07→08（V7 X 直方⇄p164 破）"),
 ("R18","RED",m_n_drop,"clear 事件 n−1（V0 Σ⇄evs⇄p164 破）"),
 ("R19","RED",m_evs,"tail.evs+1（V0 破）"),
 ("G1","GREEN",g_ctx,"正对照：ctx 帧号不承重"),
 ("G2","GREEN",g_bandlabel,"正对照：meta+tail 标签同改名不误伤"),
 ("G3","GREEN",g_par,"登记字段：par 翻动不逮"),
 ("G4","GREEN",g_gnmi,"登记字段：gnmi 不逮"),
 ("B1","GREEN",b_append,"声明盲区：追加行不逮"),
 ("B2","GREEN",b_g245_pair,"声明盲区：g245==g263 对同涨不敏感"),
 ("B3","GREEN",b_chain_together,"声明盲区：链路三列同涨 V6 不敏感（19 格有 p165 对家，其余格无）"),
 ("B4","GREEN",b_dep_shift,"声明盲区：depCnt/depMiss 等价挪移 V5 不敏感（行数同动）"),
]

def run_cell(tmp, mutate):
    rows = rows_load()
    tag = mutate(rows) if mutate else None
    d = tempfile.mkdtemp(dir=tmp)
    fp = os.path.join(d, "p166_%s.jsonl" % BAND)
    with open(fp, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    ts = time.time() + 3600; os.utime(fp, (ts, ts))
    p = subprocess.run(["node", "tools/p166_summarize.js", "--in", d,
                        "--out", os.path.join(d, "sum"), "--bands", BAND],
                       cwd=W, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    msg = (p.stdout + p.stderr).strip().replace("\n", " | ")
    err = re.search(r"^(J4|V[0-7])\b", msg) or re.search(r"\b(J4|V[0-7])\b", msg)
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
        tally["BASE"] = 1 if rc == 0 else 0
        tally["BASE_" + ("GREEN" if rc == 0 else "BAD")] = 1
        for name, expect, fn, note in CELLS:
            rc, got, tag, msg = run_cell(tmp, fn)
            v = verdict(expect, rc, got, tag)
            cells.append({"cell": name, "expect": expect, "want": tag, "verdict": v, "gate": got,
                          "note": note, "msg": msg[:200]})
            tally[v] = tally.get(v, 0) + 1
            print("%s %s→%s want=%s got=%s %s" % (name, expect, v, tag, got, note))
    doc = {"schema": "dd2-p5b166-battery/v1", "src": os.path.basename(SRC), "band": BAND,
           "tally": tally, "cells": cells}
    with open(OUT, "w", encoding="utf-8") as f: json.dump(doc, f, ensure_ascii=False, indent=1)
    print("TALLY", tally, "WROTE", OUT)
    if tally.get("MISS") or tally.get("WRONGGATE") or tally.get("BAD"): sys.exit(1)

if __name__ == "__main__": main()
