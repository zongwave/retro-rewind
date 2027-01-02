#!/usr/bin/env python3
# P5e41 compare：逐带比对 A 腿（committed bundle）/B 腿（tip 再生 bundle）的逐帧画面+状态 digest
import json, glob, os, sys
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p5e41/out"
rows = []
keys = ["framesHashed", "videoSeqSha256", "stateSeqSha256", "errCount", "dead", "wild",
        "framesEl", "physHits", "steps"]
files = sorted(f for f in glob.glob(OUT + "/*.json") if not f.endswith(".log"))
pairs = {}
for f in files:
    b = os.path.basename(f)
    leg, name = b[:-5].split("__", 1)
    pairs.setdefault(name, {})[leg] = f
tot_fr = 0
bad = []
print("%-34s %10s  %-16s  %-16s  %s" % ("tape", "frames", "videoSeq(16)", "stateSeq(16)", "verdict"))
for name in sorted(pairs):
    d = pairs[name]
    if "A" not in d or "B" not in d:
        print("%-34s  MISSING leg %s" % (name, list(d))); bad.append(name); continue
    a = json.load(open(d["A"])); b = json.load(open(d["B"]))
    diff = [k for k in keys if a.get(k) != b.get(k)]
    # physHits 口径不同属预期（两套实现入口计数不同）⇒ 单列，不判红
    hard = [k for k in diff if k != "physHits"]
    same_smp = a.get("samples") == b.get("samples")
    if not hard and same_smp:
        v = "SAME"
    else:
        v = "DIFF:" + ",".join(hard) + ("" if same_smp else "+samples")
        bad.append(name)
    tot_fr += a.get("framesHashed", 0)
    print("%-34s %10d  %-16s  %-16s  %s  (physHits A=%s B=%s)" % (
        name, a.get("framesHashed", 0), a["videoSeqSha256"][:16], a["stateSeqSha256"][:16],
        v, a.get("physHits"), b.get("physHits")))
    if hard:
        print("   A:", json.dumps({k: a.get(k) for k in diff}, ensure_ascii=False)[:400])
        print("   B:", json.dumps({k: b.get(k) for k in diff}, ensure_ascii=False)[:400])
print("\nTAPE_PAIRS=%d  FRAMES_PER_LEG=%d  VERDICT=%s" % (
    len(pairs), tot_fr, "ALL_SAME" if not bad else "PROBLEM:" + ",".join(bad)))
# 汇总口径
for leg in "AB":
    rs = [json.load(open(f))["boot"]["routines"] for n in pairs for l, f in pairs[n].items() if l == leg]
    if rs:
        print("leg %s idiom routines = %s" % (leg, sorted(set(rs))))
