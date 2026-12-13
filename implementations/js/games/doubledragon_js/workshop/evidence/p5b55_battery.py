#!/usr/bin/env python3
"""P5b55 变异电池：对 dd2-trace/v6 的事件序号线喂进被破坏的数据，看哪些判据变红。
预期在下面写死之后才执行（口径同 P5b47/P5b50/P5b51/P5b52/P5b53/P5b54）。
分类：BASE=基线全绿 / CAUGHT=指定判据变红 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
本批的两条独立牙＝rdval（只改派发读数 ⇒ 只有 C25 红）与 setval（只改「派发之后紧跟的置位改写」的 post
⇒ 只有 C26 红）。次序类变异（rdlate/kearly）会同时牵动多条判据，只指定主要证人，其余同红不写死。
用法：python3 evidence/p5b55_battery.py <v6 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "trace6_order.js")
tape = sys.argv[1]
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
CASES = [
    ("base",     None,                             [],                             "BASE",   [],      "基线：全部可证伪判据必须全绿"),
    ("dropord",  None, ["--mv-dropord", "5"],      "CAUGHT", ["C20"], "抹掉 5 条事件的序号线 ⇒ 采集自检（缺线／空洞／计数钉值）必须红，序号线不是可选装饰"),
    ("dupord",   None, ["--mv-dupord", "6"],       "CAUGHT", ["C20"], "把 6 条序号改成与前一条同值 ⇒ 重复序号与键内单调必须红"),
    ("dropW",    None, ["--mv-dropW", "4"],        "CAUGHT", ["C20"], "删 4 笔 we ⇒ 计数对已发表读数（we=879）必须红，漏事件瞒不过钉值"),
    ("rdlate",   None, ["--mv-rdlate", "8"],       "CAUGHT", ["C21"], "把 8 条派发读数挪到帧尾（序号互换，仍唯一无空洞）⇒ 派发永远早于本帧最后一次改写这条不变量必须红（C23/C25 同红不写死）"),
    ("kearly",   None, ["--mv-kearly", "8"],       "CAUGHT", ["C23"], "把 8 条内核调用与同槽最早那条派发互换 ⇒ 内核永远晚于派发必须红"),
    ("rdval",    None, ["--mv-rdval", "8"],        "CAUGHT", ["C25"], "★独立牙：只改 8 条「本帧同槽有改写」的派发读数（次序与笔数一字不动）⇒ 只有 C25（读数＝先行改写的 post）会红"),
    ("setval",   None, ["--mv-setval", "4"],       "CAUGHT", ["C26"], "★独立牙：只把 4 笔「派发之后紧跟的置 bit7 改写」的 post 去掉 bit7 ⇒ 只有 C26 会红"),
    ("v5tape",   "tapes/trace_play1_v5.jsonl",     [],                             "THROW",  [],      "拿 v5 golden 当输入必须启动即抛：整份没有 @n 序号线＝契约不符，不许静默跑成一堆 0 读数"),
    ("badfile",  "__not_exist__.jsonl",            [],                             "THROW",  [],      "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
    # ── 以下为 P5b56 追加的两条（只增行；前面 10 条用例与实测输出与 P5b55 归档逐字节相同）──
    ("pinBand0", None, ["--pin", "evidence/p5b56_pin_band0.json"], "BASE",  [], "用带 0 的分布钉档（含位侧字段）跑带 0 ⇒ 仍全绿＝分带钉档路径可用"),
    ("pinWrongBand", None, ["--pin", "evidence/p5b56_pin_band1.json"], "THROW", [], "拿带 1 的钉档跑带 0（from 不符）必须启动即抛，不许静默比较两个带的分布"),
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
    print(f"{name:10s} {got:8s} 预期={want}{(':'+'/'.join(want_red)) if want_red else ''}  理由={why}")
    print(f"            实测 FAIL={json.dumps(fail, ensure_ascii=False)[:170]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
