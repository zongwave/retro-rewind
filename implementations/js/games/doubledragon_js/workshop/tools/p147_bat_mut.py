#!/usr/bin/env python3
"""P5b147 电池变异器：python3 p147_bat_mut.py <in.jsonl> <out.jsonl> <mut>"""
import json,sys
inp,outp,mut=sys.argv[1],sys.argv[2],sys.argv[3]
L=[json.loads(x) for x in open(inp) if x.strip()]
def w():
    with open(outp,"w") as f:
        for l in L: f.write(json.dumps(l,ensure_ascii=False)+"\n")
n=lambda k:int(k.split(":")[1])
if mut=="base": pass
elif mut=="inc_post":
    for l in L:
        if l.get("t","").startswith("w_inc"): l["post"]=(l["post"]+1)&0xff; break
elif mut=="sta_post":
    for l in L:
        if l.get("t","").startswith("w_sta@ph$1f0d7"): l["post"]=(l["post"]+1)&0xff; break
elif mut=="writer_ph":
    t=[x for x in L if x.get("t")=="tail"][0]
    for c in t["census"]:
        if c["ph"]=="1edf2": c["ph"]="2edf2"; break
elif mut=="writer_n":
    t=[x for x in L if x.get("t")=="tail"][0]
    for c in t["census"]:
        if c["ph"]=="1edf2": c["n"]*=2; break
elif mut=="drop_bootfill":
    t=[x for x in L if x.get("t")=="tail"][0]
    t["census"]=[c for c in t["census"] if c["ph"]!="1fd7d"]
elif mut=="zero_tickinc":
    t=[x for x in L if x.get("t")=="tail"][0]
    t["siteArrivals"].pop("site:126447",None)
elif mut=="tape_name":
    t=[x for x in L if x.get("t")=="tail"][0]; t["tape"]="tape_forged.json"
elif mut=="dec_delta":
    t=[x for x in L if x.get("t")=="tail"][0]
    for c in t["census"]:
        if c.get("deltas",{}).get("255"): c["deltas"]["254"]=c["deltas"].pop("255"); break
elif mut=="pinfail_add":
    t=[x for x in L if x.get("t")=="tail"][0]
    t.setdefault("pinfail",{})["pinfail:deadbeef"]={"n":1,"bankHist":{"ffff":1},"first":[]}
elif mut=="benign":
    L.append({"t":"benign_note","v":"reordering must not fail"})
else: raise SystemExit("mut? "+mut)
w()
