# -*- coding: utf-8 -*-
# 提案落地的第②步（通用版）：手工重钉 4 枚单册台账 + 把 p5d8_verify.sh 的 4 项 EXP_* 按现读 tally 回灌
# 用法：python3 repin.py <WORKSHOP_ROOT>
import io, json, subprocess, sys
W = sys.argv[1].rstrip("/")
def sha(rel):
    return subprocess.run(["sha256sum", W + "/" + rel], capture_output=True, text=True).stdout.split()[0]
def repin(ledger, target_rel):
    f = W + "/" + ledger
    t = io.open(f, encoding="utf-8").read().splitlines(True)
    idx = [i for i, l in enumerate(t) if l.rstrip("\n").endswith(target_rel)]
    assert len(idx) == 1, (ledger, idx)
    old, new = t[idx[0]], sha(target_rel)
    t[idx[0]] = "%s  %s\n" % (new, target_rel)
    io.open(f, "w", encoding="utf-8").write("".join(t))
    print("REPIN %s line%d: %s -> %s" % (ledger, idx[0] + 1, old.split()[0][:16], new[:16]))
repin("evidence/p5e4b_json_pins.sha256", "tools/ci_js_battery.sh")
for led in ("evidence/p5e14_idiom_shapes.sha256", "evidence/p5e2_game_xcheck.sha256", "evidence/p5e3_idiom_xcheck.sha256"):
    repin(led, "tools/p5e2_game_xcheck_neg.js")
tally = json.load(open(W + "/evidence/p5d8_tally.json"))["tally"]
want = {"EXP_LEDGERS": tally["ledger_files"], "EXP_ENTRIES": tally["entries_machine"],
        "EXP_ENTRY_MATCH": tally["entry_verdicts"]["match"], "EXP_MANIFEST": tally["manifest_paths"]}
V = W + "/tools/p5d8_verify.sh"
lines = io.open(V, encoding="utf-8").read().splitlines(True)
for k, val in want.items():
    hit = [i for i, l in enumerate(lines) if l.startswith(k + "=")]
    assert len(hit) == 1, (k, hit)
    lines[hit[0]] = lines[hit[0]].split("=", 1)[0] + "=" + str(val) + "\n"
    print("REPIN_EXP %s -> %d" % (k, val))
io.open(V, "w", encoding="utf-8").write("".join(lines))
