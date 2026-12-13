#!/usr/bin/env python3
"""P5b58 变异电池：对「索引选择账」（谁写 $43,x、写成什么、写完有没有被读到）喂进被破坏的数据。
预期在下面写死之后才执行（口径同 P5b47…P5b57）。
分类：BASE=基线全绿 / CAUGHT=实测 FAIL 与预期逐条相同 / VACUOUS=构造性空变异（判据无牙，登记）
      / THROW=启动即抛 / BAD=预期与实测不符
★本电池用**精确集合相等**而不是「包含指定判据」：共红在跑之前已写死（下表理由列），
  跑完只做核对，不许事后追认。C40 是总量钉值档，任何改变 rw／rd 结构的变异都会动它。
★所有变异档一律带 --pin：C36／C38／C40 是钉档比对型判据，不喂钉档就永远不会红。
  电池首版漏了 --pin ⇒ 三条牙实测 VACUOUS（＝本分类口径第一次真的抓到东西）；
  这是「注入域必须等于判据读取域」的第六种形态：判据读钉档，电池档位却没给钉档。
用法：python3 evidence/p5b58_battery.py <v6 golden jsonl>"""
import json, subprocess, sys, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL = os.path.join(WS, "tools", "idxselect_ledger.js")
tape = sys.argv[1]
if not os.path.exists(tape):
    print("BAD: 输入不存在", tape); sys.exit(2)
CASES = [
 ("base", None, [], "BASE", [], "基线：C34/C35/C36/C37/C38/C39/C40 必须全绿"),
 ("pinBand0", None, ["--pin", "evidence/p5b58_pin_band0.json"], "BASE", [], "带 0 钉档复算必须全绿（钉档路径可用）"),
 ("rdchg", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-rdchg", "3"], "CAUGHT", ["C34(3)"],
  "把 3 笔有先行 rw 的派发读数改 0x40 ⇒ 「区间内读数必须逐字节等于前一笔 rw 的 post」必须红；只有 C34"),
 ("bitflip", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-bitflip", "1"], "CAUGHT", ["C36(1)"],
  "把 ph$09fb3（值来源不可预测的站）一笔写的 pre bit7 翻掉 ⇒ 该站类集合必须红；只有 C36"),
 ("selfop", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-selfop", "3"], "CAUGHT", ["C37(3)", "C40钉值(3)"],
  "把 3 笔 SELF_OP 站的 pre 低 7 位翻 1 ⇒ 逐笔预测必须红；连带 C40 的 choose／chooseN／tailChoose（数据形状决定，见工具头注）"),
 ("tailchg", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-tailchg", "3"], "CAUGHT", ["C38(1)", "C40钉值(3)"],
  "把 3 笔写而不派且原本不含尾的写入落到低 7 位=0（idx0 含尾）⇒ 含尾索引写手集合必须红；连带 C40"),
 ("dropRw", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-dropRw", "3"], "CAUGHT", ["C40钉值(7)"],
  "删 3 笔写而不派且不含尾的写入 ⇒ 总量钉值必须红；C34（后面没有读数）／C36（同类还有样本）／C38（不含尾）都不该动"),
 ("idx37", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-idx37", "2"], "CAUGHT", ["C34(2)", "C39(2)"],
  "把 2 笔派发读数改成 37 ⇒ C39 的后续归属键必须出现新项；读数被改必然连带 C34"),
 ("prefixchg", None, ["--pin", "evidence/p5b58_pin_band0.json", "--mv-prefixchg", "1"], "THROW", [],
  "C35 的样本＝首笔 rw 之前的 rd，交付带该样本＝0 ⇒ 构造性空变异必须被取样守卫抛掉，不许静默判绿"),
 ("pinWrongBand", None, ["--pin", "evidence/p5b58_pin_band1.json"], "THROW", [],
  "拿带 1 钉档（from=0）跑带 0（from=3227）必须启动即抛，不许静默比两个带的账"),
 ("v5tape", "tapes/trace_play1_v5.jsonl", [], "THROW", [], "拿 v5 golden 当输入必须启动即抛：整份没有 @n 序号线＝契约不符"),
 ("badfile", "__not_exist__.jsonl", [], "THROW", [], "拿不存在的 jsonl 必须启动即抛，不能静默出一堆 PASS"),
]
tally = {"BASE": 0, "CAUGHT": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
for name, inp, extra, want, want_red, why in CASES:
    cmd = [NODE, TOOL, inp if inp else tape] + extra + ["--label", name]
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
    print(f"{name:12s} {got:8s} 预期={want}{(':'+json.dumps(want_red, ensure_ascii=False)) if want_red else ''}  理由={why}")
    print(f"            实测 FAIL={json.dumps(fail, ensure_ascii=False)[:170]} rc={p.returncode}")
print("电池合计：" + json.dumps(tally, ensure_ascii=False))
print("分类口径：CAUGHT=实测 FAIL 与预期逐条相同／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
