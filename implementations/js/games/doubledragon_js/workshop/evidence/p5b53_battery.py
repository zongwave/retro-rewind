#!/usr/bin/env python3
"""P5b53 变异电池：对 dd2-trace/v4 分析层喂进被破坏的数据，看哪些判据变红。
预期在下面写死之后才执行（口径同 P5b47/P5b50/P5b51/P5b52）。
分类：BASE=基线全绿 / CAUGHT=指定判据变红 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
用法：python3 evidence/p5b53_battery.py <v4 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "trace4_check.js")
tape = sys.argv[1]
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
CASES = [
    ("base",      [],                              "BASE",    [],        "基线：全部可证伪判据必须全绿"),
    ("dropR",     ["--mv-dropR", "5"],             "CAUGHT",  ["C2"],    "丢掉前 5 条派发事件 ⇒ 窗口内 rd 总数／槽位侧 bit7 分布与 P5b52 已发表钉值必须对不上"),
    ("dropW",     ["--mv-dropW", "4"],             "CAUGHT",  ["C1"],    "丢掉前 4 笔写事件 ⇒ 逐站名册恒等必须破（写手名册是 P5b8 已发表的）"),
    ("flipW",     ["--mv-flipW", "6"],             "CAUGHT",  ["C3"],    "把 6 笔写事件的 post 高位置 1 ⇒ 帧末值与本帧末笔写事件必须对不上"),
    ("dropC",     ["--mv-dropC", "40"],            "CAUGHT",  ["C1"],    "抹掉前 40 行的写事件 ⇒ 名册恒等破（那 40 行含 f4 开机填充 7 槽）"),
    ("na",        ["--mv-na", "3"],                "CAUGHT",  ["C0"],    "把 3 笔写手改成 na ⇒ 采集自检必须红，不能让反解失败混进归属"),
    ("prechg",    ["--mv-prechg", "4"],            "CAUGHT",  ["C7"],    "只改 4 笔事件的 pre（笔数与 post 都不动）⇒ 只有链式恒等这条腿会红，证明 C7 真有牙且独立于 C1"),
    ("stale",     ["--mv-stale", "30"],            "VACUOUS", [],        "把前 30 行的帧末 rt 改成上一行值：v4 没给 $43,x 写事件流⇒rt 没有独立证人，本批登记为无牙（证据文 §6）"),
    ("distflip",  ["--mv-distflip", "6"],          "CAUGHT",  ["C3"],    "把第 1..6 行槽 0 的帧末 dist 翻 1 位 ⇒ 帧末⇄写事件闭合必须红（反向腿）"),
    ("dropall",   ["--mv-dropall"],                "CAUGHT",  ["C1"],    "三条通道全清空 ⇒ 名册恒等必须红（空集不能被当成通过；采集侧零事件另有 C0 兜）"),
    ("badfile",   ["__not_exist__.jsonl"],         "THROW",   [],        "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
]
tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
for name, extra, want, want_red, why in CASES:
    cmd = [NODE, TOOL] + ([tape] if name != "badfile" else [extra[0]])
    if name != "badfile":
        cmd += extra
    cmd += ["--from", "3227", "--label", name]
    p = subprocess.run(cmd, capture_output=True, text=True)
    txt = p.stdout + p.stderr
    fail = []
    for line in txt.splitlines():
        if "结论行：FAIL=" in line:
            fail = json.loads(line.split("FAIL=", 1)[1].rstrip())
    if p.returncode == 2 and "用法" in txt or (p.returncode != 0 and not fail and "Error" in txt):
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
    print(f"            实测 FAIL={json.dumps(fail, ensure_ascii=False)[:150]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
