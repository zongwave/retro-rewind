#!/usr/bin/env python3
"""P5b54 变异电池：对 dd2-trace/v5 的 $43,x 写事件通道喂进被破坏的数据，看哪些判据变红。
预期在下面写死之后才执行（口径同 P5b47/P5b50/P5b51/P5b52/P5b53）。
分类：BASE=基线全绿 / CAUGHT=指定判据变红 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
本批的关键一条＝stale：P5b53 里它是 VACUOUS（rt 无独立证人），本批必须变成 CAUGHT。
用法：python3 evidence/p5b54_battery.py <v5 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "trace5_check.js")
tape = sys.argv[1]
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
CASES = [
    ("base",      [],                                        "BASE",    [],        "基线：全部可证伪判据必须全绿"),
    ("dropI",     ["--mv-dropI", "6"],                       "CAUGHT",  ["C9"],    "丢掉窗口内前 6 笔 $43,x 写事件 ⇒ 帧末 rt 改变必须有写事件这条腿要红（链式恒等同红，不写死）"),
    ("flipI",     ["--mv-flipI", "4"],                       "CAUGHT",  ["C9"],    "把 4 笔写事件的 post 翻 1 位 ⇒ 末笔 post＝帧末 rt 的闭合要红"),
    ("rtchg",     ["--mv-rtchg", "6"],                       "CAUGHT",  ["C9"],    "只改帧末 rt（写事件不动）⇒ 说明 rt 现在有独立证人，改坏它一定被抓"),
    ("stale",     ["--mv-stale", "40"],                      "CAUGHT",  ["C9"],    "★P5b53 里这条是 VACUOUS（rt 无证人）；本批把帧末 rt 改成上一行值必须被抓＝本批的落地证人"),
    ("prechgI",   ["--mv-prechgI", "4"],                     "CAUGHT",  ["C10"],   "只改 4 笔的 pre（笔数与 post 都不动）⇒ 只有链式恒等这条腿会红，证明 C10 独立于 C11/C12"),
    ("naI",       ["--mv-naI", "3"],                         "CAUGHT",  ["C0"],    "把 3 笔写手改成 na ⇒ 采集自检必须红，反解失败不许混进归属"),
    ("siteSwap",  ["--mv-siteSwap", "5"],                    "CAUGHT",  ["C11"],   "把 5 笔名册外站冒充成名册内置位站 ⇒ 名册内外归属与站点全表恒等必须红"),
    ("dropall",   ["--mv-dropall"],                          "CAUGHT",  ["C11"],   "通道全清空 ⇒ 对钉档的总笔数恒等必须红（空集不算通过）"),
    ("pinOther",  ["--pin", "evidence/p5b52_pin_b1_r1.json"],"THROW",   [],        "拿别带的钉档必须启动即抛：口径自检（band/tape/frames/S0）不许静默比较"),
    ("badfile",   ["__not_exist__.jsonl"],                   "THROW",   [],        "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
]
tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
for name, extra, want, want_red, why in CASES:
    cmd = [NODE, TOOL] + ([tape] if name != "badfile" else [extra[0]])
    if name != "badfile":
        cmd += extra
    cmd += ["--from", "3227", "--label", name]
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
    print(f"            实测 FAIL={json.dumps(fail, ensure_ascii=False)[:150]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
