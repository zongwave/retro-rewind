# -*- coding: utf-8 -*-
# P5e26 提案落地第③步：改过 tools/ci_js_battery.sh 之后，重钉**两本**现值钉台账里的电池行
#   evidence/p5e4b_json_pins.sha256  ← 门 game_xcheck_neg_json_pins 之外的那本"仪器现值钉"
#   evidence/p5d8b_checksums.txt     ← P5d8b 的冲突路径现值钉（basename 含 checksums ⇒ 它自己也是台账）
# 另三本历史台账（p5e1_play_l8 / p5d6_ci_battery / p5d6b_manifest / p5d6c_full_rerun）里的旧 sha
# **按设计不动**（它们是"过去那一刻的指纹"）⇒ 电池路径继续留在 cross_ledger_conflicts 名册里（EXP_CONFLICTS 不变）。
import io, subprocess, sys
W = sys.argv[1].rstrip("/")
rel = "tools/ci_js_battery.sh"
new = subprocess.run(["sha256sum", W + "/" + rel], capture_output=True, text=True).stdout.split()[0]
for led in ("evidence/p5e4b_json_pins.sha256", "evidence/p5d8b_checksums.txt"):
    f = W + "/" + led
    t = io.open(f, encoding="utf-8").read().splitlines(True)
    idx = [i for i, l in enumerate(t) if l.rstrip("\n").endswith(rel)]
    assert len(idx) == 1, (led, idx)
    i = idx[0]
    old = t[i].split()[0]
    t[i] = "%s  %s\n" % (new, rel)
    io.open(f, "w", encoding="utf-8").write("".join(t))
    print("REPIN %s line%d: %s -> %s" % (led, i + 1, old[:16], new[:16]))
