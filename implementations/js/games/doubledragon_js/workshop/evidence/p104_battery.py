#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b104 变异电池：读 tools/p104_bf_read_channel.js 的闸门到底有没有牙。
  基准格＝未突变流必须过；每格＝对 play1 v2 流（或合成件）施一处最小突变，
  期望通道件以**指定那道闸**红。判据：
    CAUGHT＝退出码≠0 且首行 FAIL 标签＝指定闸；VACUOUS＝退出码 0（白改）；BAD＝红在别的闸（错位承重）。
  另附 G6a 正对照：合成一份 p101 写件（多出一个带内不存在的 rmw 写站）⇒ 站级对偶必须红
  ——带内 rmw 读站=写站=0，自然腿上 G6a 空转，不声明它有牙，只由本对照证明闸本身可用。
用法: python3 evidence/p104_battery.py [--dir=…] [--stream=play1 的 v2 流]
stdout 里的输出目录一律遮罩成 DIR——BASE 行按字符截断，目录名长短会挪动截断点，
不遮罩则入库 stdout 依赖跑批目录（P5b104 验收 ④d 实测踩到后修正）。
"""
import argparse, copy, json, os, subprocess, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); WS = os.path.abspath(os.path.join(HERE, ".."))
SRC_DEFAULT = "/tmp/p104/A_bfread_tape_play1.jsonl"
P101 = os.path.join(WS, "evidence", "p101_bf_channel_tape_play1.jsonl")
ap = argparse.ArgumentParser(); ap.add_argument("--dir", default="/tmp/p104_batt")
ap.add_argument("--stream", default=SRC_DEFAULT)
args = ap.parse_args()
DR = os.path.abspath(args.dir); os.makedirs(DR, exist_ok=True)
if not os.path.exists(args.stream):
    raise SystemExit("FAIL 电池输入流读不到：" + args.stream + "（先跑 runs.sh ② 或用 --stream 指定）")
RAW = [json.loads(x) for x in open(args.stream, encoding="utf-8") if x.strip()]
CHT = os.path.join(WS, "tools", "p104_bf_read_channel.js")
def run(rows, p101=P101):
    src = os.path.join(DR, "mut.jsonl"); out = os.path.join(DR, "mut_out.jsonl")
    with open(src, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    p = subprocess.run(["node", CHT, "--from", src, "--out", out, "--p101", p101],
                       capture_output=True, text=True, cwd=WS)
    return p.returncode, (p.stdout + p.stderr).strip().splitlines()[0] if (p.stdout + p.stderr).strip() else ""
def rows_of(): return copy.deepcopy(RAW)   # 深拷：M10 改嵌套 nRole，浅拷会污染 RAW 让后格串味
def find(pred):
    for i, r in enumerate(RAW):
        if pred(r): return i
    return -1
# 各突变的落点（找不到＝电池自己坏，直接红）
I_LDA = find(lambda r: r.get("t") == "r" and r.get("mn") == "lda" and r.get("role") == "data")
I_STA = find(lambda r: r.get("t") == "r" and r.get("mn") == "sta")
assert min(I_LDA, I_STA) >= 0, "电池落点找不到"
def mut_ip_far(rs): rs[I_LDA]["ip"] = "ph$0ffff"
def mut_ip_null(rs): rs[I_LDA]["ip"] = None
def mut_cell_out(rs): rs[I_LDA]["cell"] = "$0316"
def mut_mn(rs): rs[I_LDA]["mn"] = "cmp"
def mut_role(rs): rs[I_LDA]["role"] = "cons"
def mut_val(rs): rs[I_LDA]["val"] = 15
def mut_drop(rs): del rs[I_LDA]
def mut_kl(rs): rs[I_LDA]["kl"] = rs[I_LDA]["kl"] + 1
def mut_rreads(rs): rs[-1]["rReads"] = rs[-1]["rReads"] + 1
def mut_nrole(rs): rs[-1]["nRole"]["data"] = rs[-1]["nRole"]["data"] + 1
CELLS = [("M1 ip→ph$0ffff（ip 不在已证指令边界）", mut_ip_far, "G3"),
         ("M2 ip→null（未归属读）", mut_ip_null, "G2"),
         ("M3 cell→$0316（窗口外格）", mut_cell_out, "G1"),
         ("M4 mn 篡改成 cmp（解码不符）", mut_mn, "G4"),
         ("M5 role→cons（序列角色不符）", mut_role, "G4"),
         ("M6 data 行 val→15（值不落 p101 写事件值线）", mut_val, "G6b"),
         ("M7 删一条 data 事件（序断裂＋rReads）", mut_drop, "G5"),
         ("M8 kl 长度 +1（序列长度不符）", mut_kl, "G4"),
         ("M9 sum.rReads +1（sum 自洽）", mut_rreads, "G5"),
         ("M10 sum.nRole.data +1（sum 自洽）", mut_nrole, "G5")]
rc, out = run(rows_of())
base_ok = (rc == 0)
print(("PASS" if base_ok else "FAIL") + " BASE 基准格（未突变流必须过）  " + out.replace(DR, "DIR")[:120])
caught = vacuous = bad = 0
for name, fn, want in CELLS:
    rs = rows_of(); fn(rs); rc, out = run(rs)
    tag = out.split("：")[0].replace("FAIL ", "") if out.startswith("FAIL") else ""
    if rc == 0: verdict = "VACUOUS"; vacuous += 1
    elif tag == want: verdict = "CAUGHT"; caught += 1
    else: verdict = "BAD(红在 " + (tag or "?") + ")"; bad += 1
    print("%-8s %-42s 期望 %s | %s" % (verdict, name, want, out[:96]))
# G6a 正对照：合成 p101 件——多一个带内不存在的 rmw 写站
fake = copy.deepcopy([json.loads(x) for x in open(P101, encoding="utf-8") if x.strip()])
wlast = max((x for x in fake if x.get("t") == "w"), key=lambda x: x["i"])
# 落点选 $00c0（三带零读者）＋一个不在读站集里的 ip：只动站级对偶，不动值线（否则会被 G6b 抢先）
fake.append(dict(wlast, t="w", i=wlast["i"] + 1, ip="ph$09999", mn="inc", cell="$00c0", slot=1,
                 pre=1, post=1, f=wlast["f"]))
fp = os.path.join(DR, "fake_p101.jsonl")
with open(fp, "w", encoding="utf-8") as f:
    for x in fake: f.write(json.dumps(x, ensure_ascii=False) + "\n")
rc, out = run(rows_of(), p101=fp)
tag = out.split("：")[0].replace("FAIL ", "") if out.startswith("FAIL") else ""
if rc == 0: verdict = "VACUOUS"; vacuous += 1
elif tag == "G6a": verdict = "CAUGHT"; caught += 1
else: verdict = "BAD(红在 " + (tag or "?") + ")"; bad += 1
print("%-8s %-42s 期望 %s | %s" % (verdict, "M11 合成 p101 件多一个 rmw 写站（站级对偶正对照）", "G6a", out[:96]))
tot = len(CELLS) + 2
print("电池格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d"
      % (tot, 1 if base_ok else 0, caught, vacuous, bad))
if not base_ok or vacuous or bad: raise SystemExit("FAIL 电池不过")
print("PASS 电池：基准过／10 道突变全落在指定闸／G6a 空转腿另有正对照")
