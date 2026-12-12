#!/usr/bin/env python3
"""P5b52 变异电池：对分析层喂进被破坏的数据，看哪些判据变红。
预期在下面写死后才执行（口径同 P5b47/P5b50）。
分类：BASE=基线全绿 / CAUGHT=指定判据变红 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
用法：python3 evidence/p5b52_battery.py <基线.jsonl> [--has-wrap]"""
import json, subprocess, sys, os
WS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "bit43_life2.js")
tape = sys.argv[1]
has_wrap = "--has-wrap" in sys.argv
CASES = [
    # (名, 附加参数, 预期类, 预期变红的判据前缀, 理由)
    ("base",        [],                         "BASE",     [],            "基线：全部可证伪判据必须全绿"),
    ("dropY",       ["--mv-dropY", "1"],        "CAUGHT",   ["C1"],        "删掉名册站的部分位侧执行 ⇒ 总线仍有该站写、Y 层少执行 ⇒ 逐站恒等必须破（不能只降 OBS）"),
    ("dropBOut",    ["--mv-dropBOut", "1"],     "CAUGHT",   ["C2"],        "删掉名册外别名写手的总线写 ⇒ 派发读数对不上最近写手 ⇒ 写手完备性证人必须破"),
    ("bitflip",     ["--mv-bitflip", "7"],      "CAUGHT",   ["C2"],        "把部分总线写的 bit7 翻掉 ⇒ 派发读数恒等必须破"),
    ("dbitflip",    ["--mv-dbitflip", "9"],     "CAUGHT",   ["C5"],        "把部分派发时刻的 bit7 翻掉 ⇒ Δ$03c1,x 恒等必须破（装载侧 C3 是否同时破随命中位置而定，不写死）"),
    ("keepknown",   ["--mv-keepknown", "1"],    "CAUGHT",   ["C3"],        "把 ph$087b9 这条已证例外当普通站 ⇒ C3 必须红 7 笔（证明那条豁免有内容）"),
    ("chgother",    ["--mv-chgother", "11"],    "CAUGHT",   ["C0"],        "把部分 Y 事件的 chg 改成非法值 ⇒ 采集自检必须红，不能让非法形态混进分类"),
    ("dropop",      ["--mv-dropop", "1"],       "CAUGHT",   ["C8"],        "摘掉位算子查找 ⇒ pure 站全部报「找不到位算子」，证明 C8 那条腿真的有牙"),
    ("dropS",       ["--mv-dropS", "1"],        "VACUOUS",  [],            "摘掉装载层：C3 只降 OBS 不判红（没有装载样本不是矛盾），空层归采集侧零事件自检管 ⇒ 登记为无牙"),
    ("dropall",     ["--mv-dropall"],           "VACUOUS",  [],            "各判据对空集都是真 ⇒ 空带全绿＝采集侧自检的职责，不在分析层"),
]
if has_wrap:
    CASES.append(("nowrap", ["--mv-nowrap", "1"], "CAUGHT", ["C5"],
                  "去掉按模 256 的回绕规则 ⇒ 带内 255→0 的回绕必须被报成违例（这条带确有回绕样本）"))
else:
    CASES.append(("nowrap", ["--mv-nowrap", "1"], "VACUOUS", [],
                  "同一条回绕腿在这条带上是构造性空变异：该带没有 255→0 样本（带 0/1 实测无回绕）⇒ 登记，牙在带 2/3"))
CASES.append(("badfile", ["__no_such_file__"], "THROW", [], "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"))

def run(extra, use_tape=True):
    argv = [NODE, TOOL] + ([tape, "--label", "bat"] if use_tape else []) + extra
    p = subprocess.run(argv, capture_output=True, text=True)
    out = p.stdout + p.stderr
    fail = []
    for line in out.splitlines():
        if "结论行：" in line:
            seg = line.split("结论行：")[1]
            if "FAIL=[" in seg:
                inner = seg.split("FAIL=[")[1].split("]")[0]
                fail = [x.strip().strip('"') for x in inner.split(",")] if inner else []
    return p.returncode, fail, out

tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
bad = 0
for name, extra, want, ids, why in CASES:
    if "__no_such_file__" in extra:
        # 首版把不存在的文件**追加**在真 tape 后面，而分析层按「第一个存在的路径」取档，
        # 于是拿真 tape 跑了一遍全绿 ⇒ 这一条假报成 BAD。坏输入必须整条命令只有坏输入。
        rc, fail, out = run([os.path.join(WS, "evidence", "__no_such_file__.jsonl")], use_tape=False)
    else:
        rc, fail, out = run(extra)
    got = "THROW" if rc != 0 and not fail and "Error" in out else ("BASE" if want == "BASE" and rc == 0 and not fail else
          ("CAUGHT" if rc == 1 and fail else ("VACUOUS" if rc == 0 and not fail else "THROW")))
    ok = (got == want)
    if want == "CAUGHT":
        ok = ok and all(any(f.startswith(i) for f in fail) for i in ids)
    if want == "THROW":
        ok = rc != 0
    cls = "BAD" if not ok else want
    tally[cls] += 1
    if not ok:
        bad += 1
    print(f"{name:11s} {cls:8s} 预期={want}{'|'+'/'.join(ids) if ids else ''}  理由={why}")
    print(f"{'':11s} 实测 FAIL={json.dumps(fail, ensure_ascii=False)} rc={rc}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if bad else 0)
