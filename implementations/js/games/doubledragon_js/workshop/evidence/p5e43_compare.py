#!/usr/bin/env python3
# P5e43 · 比对器：A/B 两条腿的逐帧画面序列、逐帧状态序列、poke 台账、boot 台账
import json, glob, os, sys
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p5e43/out"
rows, bad = [], []
files = sorted(glob.glob(os.path.join(OUT, "A__*.json")))
for fa in files:
    name = os.path.basename(fa)[3:-5]
    fb = os.path.join(OUT, "B__" + name + ".json")
    if not os.path.exists(fb):
        bad.append((name, "MISSING_B")); continue
    A = json.load(open(fa)); B = json.load(open(fb))
    same_v = A["videoSeqSha256"] == B["videoSeqSha256"]
    same_s = A["stateSeqSha256"] == B["stateSeqSha256"]
    same_n = A["framesHashed"] == B["framesHashed"]
    same_l = A["pokeLedger"] == B["pokeLedger"]
    same_w = A["writesApplied"] == B["writesApplied"] == A["writesExpected"]
    bootsA = [x["routines"] for x in A["boots"]]; bootsB = [x["routines"] for x in B["boots"]]
    bootsFrameOk = [x["atFrame"] for x in A["boots"]] == [x["atFrame"] for x in B["boots"]]
    smpOk = A["samples"] == B["samples"]
    v = "SAME" if (same_v and same_s and same_n and same_l and same_w and bootsFrameOk and smpOk) else "DIFF"
    if v == "DIFF":
        why = []
        if not same_v: why.append("video")
        if not same_s: why.append("state")
        if not same_n: why.append("frames %s/%s" % (A["framesHashed"], B["framesHashed"]))
        if not same_l: why.append("pokeLedger")
        if not same_w: why.append("writes %s/%s/%s" % (A["writesApplied"], B["writesApplied"], A["writesExpected"]))
        if not bootsFrameOk: why.append("bootFrames")
        if not smpOk: why.append("samples")
        bad.append((name, ",".join(why)))
    rows.append(dict(tape=name, frames=A["framesHashed"], framesB=B["framesHashed"],
        req=A["framesRequested"], segs=A["segments"], boots=len(A["boots"]),
        writes=A["writesApplied"], exp=A["writesExpected"],
        routinesA="%s/%s" % (bootsA[0] if bootsA else "-", bootsA[-1] if bootsA else "-"),
        routinesB="%s/%s" % (bootsB[0] if bootsB else "-", bootsB[-1] if bootsB else "-"),
        video=A["videoSeqSha256"][:16], state=A["stateSeqSha256"][:16],
        videoB=B["videoSeqSha256"][:16], stateB=B["stateSeqSha256"][:16],
        smp=len(A["samples"]), smpEq=smpOk, errA=A["errCount"], errB=B["errCount"],
        deadA=A["dead"], deadB=B["dead"], wildA=A["wild"], wildB=B["wild"],
        notesA=A["notes"], notesB=B["notes"], physA=A["physHits"], physB=B["physHits"],
        verdict=v))
tot = sum(r["frames"] for r in rows)
print("tapes_compared=%d frames_per_leg=%d verdicts_SAME=%d" % (len(rows), tot, sum(1 for r in rows if r["verdict"] == "SAME")))
for r in rows:
    print("%-40s f=%-7d/%-7d segs=%-2d boots=%-2d w=%-3d/%-3d smp=%-4d smpEq=%s routA=%-8s routB=%-8s vid=%s/%s st=%s/%s %s" % (
        r["tape"], r["frames"], r["framesB"], r["segs"], r["boots"], r["writes"], r["exp"], r["smp"],
        "Y" if r["smpEq"] else "N", r["routinesA"], r["routinesB"], r["video"], r["videoB"],
        r["state"], r["stateB"], r["verdict"]))
print("TAPE_PAIRS=%d FRAMES_PER_LEG=%d VERDICT=%s" % (len(rows), tot, "ALL_SAME" if not bad and len(rows) else "CHECK"))
if bad:
    print("=== DIFF ===")
    for n, w in bad: print("  %s : %s" % (n, w))
with open(os.path.join(OUT, "summary_rows.json"), "w") as fh:
    json.dump({"rows": rows, "bad": bad, "frames_per_leg": tot}, fh)
