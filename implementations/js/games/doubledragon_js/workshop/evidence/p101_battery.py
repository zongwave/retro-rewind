#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b101 变异电池：对 play1 的 v1 现产流注入单点变异，验通道件闸门咬得住。
  BASE  原样 → 通道件 rc=0
  M1    首笔 ip 改成 ph$0ffff（名册／边界外）        ⇒ 期望 FAIL G3
  M2    首笔 ip→null（未归属）                        ⇒ 期望 FAIL G2
  M3    首笔 cell→$0316（观察口范围外）               ⇒ 期望 FAIL G1
  M4    一笔 sta 的 post→post+1（寄存器互证破坏）     ⇒ 期望 FAIL G4
  M5    一笔 md=X 的 x→x+1（ea=(zp+X) 复算破坏）      ⇒ 期望 FAIL G4
用法: python3 evidence/p101_battery.py --dir=<RUN（含 A_tape_play1_f6000.jsonl）>
"""
import argparse, copy, json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
TOOL = os.path.join(WS, "tools", "p101_bf_channel.js")
STREAM = "A_bfstream_tape_play1_f6000.jsonl"

ap = argparse.ArgumentParser(); ap.add_argument("--dir", required=True)
D = os.path.abspath(ap.parse_args().dir)
src = os.path.join(D, STREAM)
if not os.path.exists(src): raise SystemExit("FAIL 电池缺输入 " + src)
ROWS = [json.loads(x) for x in open(src, encoding="utf-8") if x.strip()]

def run(rows):
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "s.jsonl")
        with open(f, "w", encoding="utf-8") as fh:
            for r in rows: fh.write(json.dumps(r, ensure_ascii=False) + "\n")
        p = subprocess.run(["node", TOOL, "--from", f, "--out", os.path.join(t, "o.jsonl")],
                           capture_output=True, text=True, cwd=WS)
    out = p.stdout + p.stderr
    if p.returncode == 0: return (0, out)
    m = re.search(r"FAIL (G\d)", out)
    return (m.group(1) if m else "BAD", out)

base_rc, base_out = run(ROWS)
base_ok = base_rc == 0 and "wrote" in base_out
MUT = []
def mut(name, gate, fn):
    rows = copy.deepcopy(ROWS)
    if not fn(rows): MUT.append((name, "VACUOUS", "注入前提不满足")); return
    rc, out = run(rows)
    if rc == gate: MUT.append((name, "CAUGHT", ""))
    elif rc == 0: MUT.append((name, "BASEPASS", "注入后没红"))
    elif rc == "BAD": MUT.append((name, "BAD", out.strip().splitlines()[0][:120]))
    else: MUT.append((name, "BAD", "红了但是 %s（期望 %s）" % (rc, gate)))

def m1(rows):
    r = rows[1]; r["ip"] = "ph$0ffff"; return True
def m2(rows):
    r = rows[1]; r["ip"] = None; return True
def m3(rows):
    r = rows[1]; r["cell"] = "$0316"; r["slot"] = 0x157; return True
def m4(rows):
    for r in rows[1:-1]:
        if r.get("mn") == "sta": r["post"] = (r["post"] + 1) & 0xff; return True
    return False
def m5(rows):
    for r in rows[1:-1]:
        if r.get("md") == "X": r["x"] = (r["x"] + 1) & 0xff; return True
    return False
mut("M1", "G3", m1); mut("M2", "G2", m2); mut("M3", "G1", m3); mut("M4", "G4", m4); mut("M5", "G4", m5)
caught = sum(1 for _, s, _ in MUT if s == "CAUGHT")
bad = sum(1 for _, s, _ in MUT if s in ("BAD", "BASEPASS"))
vac = sum(1 for _, s, _ in MUT if s == "VACUOUS")
for name, s, note in MUT: print("  %-3s %-8s %s" % (name, s, note))
print("格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d" % (1 + len(MUT), int(base_ok), caught, vac, bad))
sys.exit(0 if base_ok and caught == len(MUT) and vac == 0 and bad == 0 else 1)
