#!/usr/bin/env python3
"""P5b57 变异电池：对「路由索引账」（含尾索引 ⇔ 内核入口）喂进被破坏的数据，看哪些判据变红。
预期在下面写死之后才执行（口径同 P5b47/P5b50/P5b51/P5b52/P5b53/P5b54/P5b55）。
分类：BASE=基线全绿 / CAUGHT=指定判据变红 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
三条牙各自独立的注入域（＝判据读取域，P5b53/P5b54/P5b55 三次同错的教训）：
  dropK   只删「已被某笔含尾派发拥有」的内核          ⇒ C29（含尾派发必须有内核）
  orphanK 只把内核改挂到本帧与邻帧都没有派发的槽      ⇒ C31（内核必须有先行同槽派发）
  idxswap 只把「已拥有内核」的派发索引换成静态无尾索引 ⇒ C28（无尾索引不得拥有内核）
用法：python3 evidence/p5b57_battery.py <v6 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "trace7_index_ledger.js")
tape = sys.argv[1]
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
CASES = [
    ("base",         None,                             [],                                        "BASE",   [],      "基线：C28/C29/C31/C32 必须全绿"),
    ("pinBand0",     None, ["--pin", "evidence/p5b57_pin_band0.json"],                             "BASE",   [],      "带 0 索引账钉档复算必须全绿（钉档路径可用）"),
    ("dropK",        None, ["--mv-dropK", "6"],        "CAUGHT", ["C29"], "删 6 笔「已被含尾派发拥有」的内核 ⇒ 含尾派发必须拥有内核这条必须红"),
    ("orphanK",      None, ["--mv-orphanK", "6"],      "CAUGHT", ["C31"], "把 6 笔内核改挂到本帧与邻帧都没有派发的槽 ⇒ 内核必须有先行同槽派发这条必须红"),
    ("idxswap",      None, ["--mv-idxswap", "6"],      "CAUGHT", ["C28"], "把 6 笔「已拥有内核」的派发索引换成静态无尾索引 ⇒ 无尾索引不得拥有内核这条必须红"),
    ("pinWrongBand", None, ["--pin", "evidence/p5b57_pin_band1.json"],                             "THROW",  [],      "拿带 1 的索引账（from=0）跑带 0（from=3227）必须启动即抛，不许静默比较两个带的账"),
    ("v5tape",       "tapes/trace_play1_v5.jsonl",     [],                                        "THROW",  [],      "拿 v5 golden 当输入必须启动即抛：整份没有 @n 序号线＝契约不符"),
    ("badfile",      "__not_exist__.jsonl",            [],                                        "THROW",  [],      "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
]
tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
for name, inp, extra, want, want_red, why in CASES:
    cmd = [NODE, TOOL, inp if inp else tape] + extra + ["--label", name]
    p = subprocess.run(cmd, capture_output=True, text=True, cwd=WS)
    txt = p.stdout + p.stderr
    fail = []
    for line in txt.splitlines():
        if "结论行：FAIL=" in line:
            fail = json.loads(line.split("FAIL=", 1)[1].rstrip())
    if p.returncode != 0 and not fail:
        got = "THROW"
    elif fail:
        got = "CAUGHT"
    elif p.returncode == 0:
        got = "BASE" if want == "BASE" else "VACUOUS"
    else:
        got = "THROW"
    ok = (got == want)
    if want == "CAUGHT":
        ok = ok and any(f.startswith(w) for f in fail for w in want_red)
    tally[got] = tally.get(got, 0) + 1
    if not ok:
        tally["BAD"] += 1
    print(f"{name:12s} {got:8s} 预期={want}{(':'+'/'.join(want_red)) if want_red else ''}  理由={why}")
    print(f"            实测 FAIL={json.dumps(fail, ensure_ascii=False)[:170]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
