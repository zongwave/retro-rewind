#!/usr/bin/env python3
"""P5b59 变异电池：对「多臂写手站的臂归属账」喂进被破坏的数据。
口径同 P5b47…P5b58：预期在下面写死之后才执行，跑完只做核对，不许事后追认；
比较用**精确集合相等**（sorted(fail)==sorted(want_red)）。
分类：BASE=基线全绿／CAUGHT=实测 FAIL 与预期逐条相同／VACUOUS=构造性空变异（判据无牙，登记）
      ／THROW=启动即抛／BAD=预期与实测不符
★所有变异档一律带 --pin：C43（臂激活集合）与 C47（钉值）是钉档比对型判据，不喂钉档就永远不红
  ＝P5b58 第六例教训（「注入域必须等于判据读取域」的第六种形态）在本批的第一件事。
★取样域：C42 的样本只有带 2 有（9 笔）⇒ rule 变异必须在带 2 上跑；带 0 上没有 ph$1037e 的写入，
  取样守卫会抛，这条列成 THROW 档，不许静默判绿。
用法：python3 evidence/p5b59_battery.py <带 0 v6 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "armselect_ledger.js")
tape = sys.argv[1]
B2 = "/tmp/p56_b2_r1.jsonl"
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
P0 = ["--pin", "evidence/p5b59_pin_band0.json"]
P2 = ["--from", "0", "--pin", "evidence/p5b59_pin_band2.json"]
CASES = [
 ("base", tape, None, [], "BASE", [], "基线：C41/C42/C43/C44/C47 必须全绿（带 0，C42 样本 0 记 OBS）"),
 ("pinBand0", tape, None, P0, "BASE", [], "带 0 钉档复算必须全绿＝钉档路径可用"),
 ("postout3", tape, None, P0 + ["--mv-postout", "3"], "CAUGHT", ["C41(3)", "C43(2)", "C47钉值(3)"],
  "把 3 笔 CONST 臂站（取样顺序取到 ph$1ef62 两笔＋ph$192fd 一笔）的 post 改成不在臂候选集的值 ⇒ "
  "C41 按笔红 3；C43 按站红 2（1ef62 两笔全改 ⇒ 它的 distinct-post 整组换掉；192fd 只改一笔 ⇒ 多出一个 post）；"
  "C47 三个钉字段动（armTot 的已激活 24→25、multiArm 多出 192fd、stAmbig 多出 192fd）"),
 ("rule1band2", B2, "band2mv", P2 + ["--mv-rule", "1"], "CAUGHT", ["C42(1)", "C47钉值(2)"],
  "把带 2 的 ph$1037e 第一笔 post 按 armRule 翻 1 ⇒ C42 命中 9→8 未命中 1；"
  "C47 两个钉字段动（rHit 9/9→8/9、fn 的「同 (站,pre) 不同 post」组 9→10）；"
  "1037e 的 distinct-post 仍是三值 ⇒ C43 不该动"),
 ("rule1band0", tape, None, P0 + ["--mv-rule", "1"], "THROW", [],
  "带 0 没有 ph$1037e 的写入 ⇒ 取样守卫必须抛「取样域不够」，不许静默判绿"),
 ("regfix184af", tape, None, P0 + ["--mv-regfix", "ph$184af"], "CAUGHT", ["C44(1)", "C47钉值(2)"],
  "假装 ph$184af 是 sta（按 A 取臂）⇒ 它的 A 臂候选变空 ⇒ regDiff 里这一项消失 ⇒ C44 与钉档差 1；"
  "C47 两个钉字段动（noAlt 0→11、armTot 的静态臂合计 76→67）；"
  "这一档就是本批寄存器勘正的证人：不修寄存器，C41 会把一个正常站读成 11 笔「候选为空」"),
 ("dropEv3", tape, None, P0 + ["--mv-dropEv", "3"], "CAUGHT", ["C47钉值(3)"],
  "删 3 笔写入 ⇒ 只有总量钉值该红（rwN 500→497、stations 三个站少 1、kindCnt 的 CONST/SELF_OP 少 1）；"
  "C41/C43/C44 都不动：删掉的三笔没带走任何候选外的值，也没让任何站的 distinct-post 集合变小（actArm／multiArm 是集合口径不是计数口径，被删的站各自还剩 6～153 笔同值写入）⇒ 删事件这类变异只有 C47 的计数钉值是牙"),
 ("regfixAlreadyA", tape, None, P0 + ["--mv-regfix", "ph$0a02a"], "THROW", [],
  "对本来就是 A 源的站做 regfix 必须抛＝守卫自己也要有证人，否则「regfix 能红 C44」可能是靠改错站凑出来的"),
 ("pinWrongBand", tape, None, ["--pin", "evidence/p5b59_pin_band1.json"], "THROW", [],
  "拿带 1 钉档（from=0）跑带 0（from=3227）必须启动即抛，不许静默比两个带的账"),
 ("v5tape", "tapes/trace_play1_v5.jsonl", None, [], "THROW", [],
  "拿 v5 golden 当输入必须启动即抛：整份没有 @n 序号线＝契约不符"),
 ("badfile", "__not_exist__.jsonl", None, [], "THROW", [], "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
]
tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
for name, inp, band, extra, want, want_red, why in CASES:
    cmd = [NODE, TOOL, inp] + (extra or [])
    if band: cmd += ["--label", band]
    p = subprocess.run(cmd, capture_output=True, text=True, cwd=WS)
    txt = p.stdout + p.stderr
    fail = []
    for line in txt.splitlines():
        if line.startswith("FAIL="):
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
        ok = ok and sorted(fail) == sorted(want_red)
    tally[got] = tally.get(got, 0) + 1
    if not ok:
        tally["BAD"] += 1
    print(f"{name:14s} {got:8s} 预期={want}{(':'+json.dumps(want_red, ensure_ascii=False)) if want_red else ''}  理由={why}")
    print(f"               实测 FAIL={json.dumps(fail, ensure_ascii=False)[:170]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=实测 FAIL 与预期逐条相同／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
