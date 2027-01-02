# -*- coding: utf-8 -*-
# P5e26：只回灌 tools/p5d8_verify.sh 的 4 项 EXP_*（台账数变了才动）
# 与 ../p5e25_8legs/repin.py 的区别：本脚本**不碰**四枚单册台账（p5e4b_json_pins.sha256 等），
# 因为本批没有改 ci_js_battery.sh / p5e2_game_xcheck_neg.js 那两件被钉文件 ⇒ 动它们＝越界。
import io, json, sys
W = sys.argv[1].rstrip("/")
tally = json.load(open(W + "/evidence/p5d8_tally.json"))["tally"]
want = {"EXP_LEDGERS": tally["ledger_files"], "EXP_ENTRIES": tally["entries_machine"],
        "EXP_ENTRY_MATCH": tally["entry_verdicts"]["match"], "EXP_MANIFEST": tally["manifest_paths"]}
V = W + "/tools/p5d8_verify.sh"
lines = io.open(V, encoding="utf-8").read().splitlines(True)
changed = 0
for k, val in want.items():
    hit = [i for i, l in enumerate(lines) if l.startswith(k + "=")]
    assert len(hit) == 1, (k, hit)
    i = hit[0]
    old = lines[i].split("=", 1)[1].split("#")[0].strip()
    suffix = lines[i].split("=", 1)[1]
    keep = suffix[len(old):]          # 保留行尾注释
    newline = k + "=" + str(val) + keep
    if not newline.endswith("\n"):
        newline += "\n"
    if old != str(val):
        changed += 1
        print("REPIN_EXP %s: %s -> %s" % (k, old, val))
    lines[i] = newline
io.open(V, "w", encoding="utf-8").write("".join(lines))
print("REPIN_EXP done changed=%d of %d（其余 7 项 EXP_* 一字未动）" % (changed, len(want)))
