#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b100 变异电池：对 play1 的 v3 现产流注入单点变异，验通道件闸门确实咬得住。
  BASE  原样流 → 通道件 rc=0（基准：不注入就该过）
  M1    首笔 tx 环里 ph$08265 读数 v→15（支路照旧走 $826d）⇒ 期望 FAIL T4
  M2    首笔 tx 环里删 ph$08263 行（段内没有 ldy 定义）        ⇒ 期望 FAIL T3
  M3    首笔 tx 环里 ph$08263 的 y 改成 入口 y+1（$a026 踩 Y）  ⇒ 期望 FAIL T5
  M4    首笔 tx 写行 post→6（与已入库 p99 件失配）              ⇒ 期望 FAIL T2
  M5    首笔 tx 环里 E 行 a1e→0x82（$43,X bit7=1 还出现写）     ⇒ 期望 FAIL T6
注入前核原值（改不动＝VACUOUS）；工具崩在未认领闸门＝BAD。
用法: python3 evidence/p100_battery.py --dir=<RUN 目录（含 A_tape_play1_f6000.jsonl）>
"""
import argparse, copy, json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
TOOL = os.path.join(WS, "tools", "p100_tx_y_channel.js")
P99 = os.path.join(WS, "evidence", "p99_dist7_val_channel_tape_play1.jsonl")
STREAM = "A_tape_play1_f6000.jsonl"
WPH = "ph$0826e"

ap = argparse.ArgumentParser(); ap.add_argument("--dir", required=True)
D = os.path.abspath(ap.parse_args().dir)
src = os.path.join(D, STREAM)
if not os.path.exists(src): raise SystemExit("FAIL 电池缺输入 " + src)
ROWS = [json.loads(x) for x in open(src, encoding="utf-8") if x.strip()]

def first_tx():
    for q, r in enumerate(ROWS):
        if r.get("t") == "w" and r.get("ip") == WPH: return q
    raise SystemExit("FAIL 电池流里没有 tx 写")

Q = first_tx()
def ring_find(row, pred):
    for q, x in enumerate(row["tr"]):
        if pred(x): return x
    return None

def run(stream_rows, tag):
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "s.jsonl")
        with open(f, "w", encoding="utf-8") as fh:
            for r in stream_rows: fh.write(json.dumps(r, ensure_ascii=False) + "\n")
        p = subprocess.run(["node", TOOL, "--from", f, "--p99", P99, "--out", os.path.join(t, "o.jsonl")],
                           capture_output=True, text=True, cwd=WS)
    out = (p.stdout + p.stderr)
    if p.returncode == 0: return (0, out)
    m = re.search(r"FAIL (T\d)", out)
    return (m.group(1) if m else "BAD", out)

base_rc, base_out = run(ROWS, "BASE")
base_ok = base_rc == 0 and "wrote" in base_out
MUT = []
def mut(name, gate, fn):
    rows = copy.deepcopy(ROWS); r = dict(rows[Q]); r["tr"] = copy.deepcopy(rows[Q]["tr"])
    if not fn(r): MUT.append((name, "VACUOUS", "注入点原值不满足前提")); rows = None
    else:
        rows[Q] = r
        rc, out = run(rows, name)
        if rc == 0: MUT.append((name, "BASEPASS", "注入后闸门没红"))
        elif rc == gate: MUT.append((name, "CAUGHT", ""))
        elif rc == "BAD": MUT.append((name, "BAD", out.strip().splitlines()[0][:120]))
        else: MUT.append((name, "BAD", "红了但闸门是 %s（期望 %s）" % (rc, gate)))

def m1(r):
    x = ring_find(r, lambda q: q.get("p") == "ph$08265")
    if not x or x["v"] == 15: return False
    x["v"] = 15; return True
def m2(r):
    i = [q for q, x in enumerate(r["tr"]) if x.get("p") == "ph$08263"]
    if not i or i[-1] >= len(r["tr"]) - 1: return False
    r["tr"].pop(i[-1]); return True
def m3(r):
    E = [x for x in r["tr"] if x.get("E") and x.get("r") == "slot_timer_preset_825c"]
    x = ring_find(r, lambda q: q.get("p") == "ph$08263")
    if not E or not x or x["y"] != E[-1]["y"]: return False
    x["y"] = E[-1]["y"] + 1; return True
def m4(r):
    if r.get("post", 5) == 6: return False
    r["post"] = 6; return True
def m5(r):
    E = [x for x in r["tr"] if x.get("E") and x.get("r") == "slot_timer_preset_825c"]
    if not E or (E[-1].get("a1e", E[-1]["a"]) & 0x80): return False
    E[-1]["a1e"] = 0x82; return True

mut("M1", "T4", m1); mut("M2", "T3", m2); mut("M3", "T5", m3); mut("M4", "T2", m4); mut("M5", "T6", m5)
caught = sum(1 for _, s, _ in MUT if s == "CAUGHT")
bad = sum(1 for _, s, _ in MUT if s in ("BAD", "BASEPASS"))
vac = sum(1 for _, s, _ in MUT if s == "VACUOUS")
for name, s, note in MUT: print("  %-3s %-8s %s" % (name, s, note))
print("格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d" % (1 + len(MUT), int(base_ok), caught, vac, bad))
sys.exit(0 if base_ok and caught == len(MUT) and vac == 0 and bad == 0 else 1)
